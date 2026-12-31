"""새 1층의 산골 마을. 사용자가 준 두 스캔 모형에서 벽, 문, 살림, 나무를 떼어 집과 비계와 산을 짓는다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/village.py -- \\
    elderbloom_hollow.glb glb_abandoned_mountain_surrounded_village_blend.glb game/assets/scans/village.glb

- 뒤의 모형에는 그림이 없어 앞의 모형의 나무와 돌 그림을 실제 크기로 다시 입힌다.
- 그림 한 쌍은 색(× 그늘, 알파는 오린 자국)과 겉(R, G는 법선, B는 거칠기)이다. 게임의 그림 배열이 sRGB라 겉도 sRGB로 적어 둔다.
- 길이는 m, 위는 +y, 원점은 발밑의 가운데다. 널길(VilDeck, VilRow)은 원점이 윗면의 가운데고 길은 +x다.
- 마당의 진창길은 lane(z)가 정한다.
- 마을도 성도 버려진 지 오래다. 회벽이 떨어진 자리는 `ruin`이 그림에 새기고, 습기와 때는 `weather`가 정점 색으로 곱한다.
- 땅과 산과 바위(EARTH)의 정점 색은 빨강이 진흙, 초록이 맨바위(1)에서 마른 풀(0)까지다.
"""

import json
import math
import struct
import sys
import tempfile
from pathlib import Path

import bpy
import numpy as np
import OpenImageIO as oiio

SIZE = 1024
TAU = math.tau
rng = np.random.default_rng(7)


# --- 큰 GLB에서 고른 것만 읽는다 -------------------------------------------------

class Source:
    def __init__(self, path):
        self.file = open(path, "rb")
        self.file.read(12)
        size, _ = struct.unpack("<I4s", self.file.read(8))
        self.gltf = json.loads(self.file.read(size))
        self.file.read(8)
        self.base = self.file.tell()
        # 이름이 같은 재질이 여럿이고 그림이 빠진 것도 있다
        self.materials = {m["name"]: m for m in self.gltf["materials"] if "baseColorTexture" in m.get("pbrMetallicRoughness", {})}

    def view(self, index, start=0):
        v = self.gltf["bufferViews"][index]
        self.file.seek(self.base + v.get("byteOffset", 0) + start)
        return self.file.read(v["byteLength"] - start), v.get("byteStride", 0)

    def array(self, index):
        a = self.gltf["accessors"][index]
        kind = np.dtype({5126: "<f4", 5125: "<u4", 5123: "<u2", 5121: "u1"}[a["componentType"]])
        wide = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
        data, stride = self.view(a["bufferView"], a.get("byteOffset", 0))
        out = np.ndarray((a["count"], wide), kind, data, 0, (stride or kind.itemsize * wide, kind.itemsize))
        return out / np.iinfo(kind).max if a.get("normalized") else out.copy()

    def mesh(self, name, scale=1.0, skip=(), sheet=None):
        """이름이 맞는 첫 메시. `sheet`는 그림 대신 쓸 UV의 번호다."""
        mesh = next(m for m in self.gltf["meshes"] if m["name"].startswith(name))
        parts = []
        for p in mesh["primitives"]:
            m = self.gltf["materials"][p["material"]]
            if any(s in m["name"] for s in skip):
                continue
            picture = m["pbrMetallicRoughness"].get("baseColorTexture", {})
            index = self.array(p["indices"])[:, 0].astype(int).reshape(-1, 3)
            coord = picture.get("texCoord", 0) if sheet is None else sheet
            uv = self.array(p["attributes"][f"TEXCOORD_{coord}"]).astype(float)
            if sheet is None and (move := picture.get("extensions", {}).get("KHR_texture_transform")):
                uv = uv * move.get("scale", [1, 1]) + move.get("offset", [0, 0])
            slot, cell = PLACE.get(m["name"]) or next((v for k, v in ALDER.items() if k in m["name"]), ("Oak", None))
            if cell is not None:
                uv = (np.clip(uv, 0.004, 0.996) + (cell % 2, cell // 2)) / 2
            parts.append(Mesh(self.array(p["attributes"]["POSITION"])[index] * scale, self.array(p["attributes"]["NORMAL"])[index], uv[index], SLOTS.index(slot)))
        return join(parts)

    def picture(self, texture):
        data, _ = self.view(self.gltf["images"][self.gltf["textures"][texture["index"]]["source"]]["bufferView"])
        with tempfile.NamedTemporaryFile(suffix=".png") as f:
            f.write(data)
            f.flush()
            plain = oiio.ImageSpec()
            plain["oiio:UnassociatedAlpha"] = 1  # 색에 알파를 곱하지 않은 채로 읽는다
            image = oiio.ImageBuf(f.name, 0, 0, plain)
            pixels = image.get_pixels(oiio.FLOAT)
        if pixels.shape[0] < SIZE:  # 한 점짜리는 온 면이 같은 값이다
            pixels = np.broadcast_to(pixels[:1, :1], (SIZE, SIZE, pixels.shape[2]))
        while pixels.shape[0] > SIZE:
            pixels = halve(pixels)
        return pixels

    def surface(self, name):
        """그림 한 쌍: 색과 알파, 법선의 xy와 거칠기. 모두 0..1이고 색만 sRGB다."""
        m = self.materials[name]
        pbr = m["pbrMetallicRoughness"]
        base = self.picture(pbr["baseColorTexture"])
        base = np.dstack([base[..., :3], base[..., 3] if base.shape[2] > 3 and m.get("alphaMode") == "MASK" else np.ones(base.shape[:2])])
        if "occlusionTexture" in m:
            shade = self.picture(m["occlusionTexture"])[..., :1]
            if np.ptp(shade) > 0:  # 비어서 까만 그늘 그림이 섞여 있다
                if m.get("alphaMode") == "MASK":  # 잎의 그늘 그림은 가지를 숯처럼 까맣게 만든다
                    shade = 0.6 + 0.4 * shade
                base[..., :3] = encode(decode(base[..., :3]) * shade)
        skin = self.picture(m["normalTexture"])[..., :3].copy()
        rough = pbr.get("metallicRoughnessTexture")
        skin[..., 2] = self.picture(rough)[..., 1] if rough else 0.75
        return base, skin


def halve(p):
    if p.shape[2] == 4:  # 투명한 데의 색이 섞이지 않게 알파로 무겁게 잰다
        weight = p[..., 3:] + 1e-4
        p = np.dstack([p[..., :3] * weight, weight])
    p = (p[::2, ::2] + p[1::2, ::2] + p[::2, 1::2] + p[1::2, 1::2]) / 4
    if p.shape[2] == 4:
        p = np.dstack([p[..., :3] / p[..., 3:], p[..., 3:] - 1e-4])
    return p


def encode(x):
    return np.where(x <= 0.0031308, x * 12.92, 1.055 * np.maximum(x, 1e-9) ** (1 / 2.4) - 0.055)


def decode(x):
    return np.where(x <= 0.04045, x / 12.92, ((x + 0.055) / 1.055) ** 2.4)


# --- 삼각형 더미. 모서리마다 자리, 법선, UV를 따로 들고 있어 자르고 옮기기 쉽다 ----

class Mesh:
    def __init__(self, p, n, u, m, c=None):
        self.p, self.n, self.u = (np.asarray(a, float) for a in (p, n, u))
        self.m = np.broadcast_to(m, len(self.p)).copy()
        self.c = np.ones_like(self.p) if c is None else np.asarray(c, float)

    def __getitem__(self, keep):
        return Mesh(self.p[keep], self.n[keep], self.u[keep], self.m[keep], self.c[keep])

    def tint(self, *rgb):
        """그림에 곱할 색을 덧곱한다."""
        return Mesh(self.p, self.n, self.u, self.m, self.c * (rgb if len(rgb) == 3 else rgb * 3))

    def turn(self, matrix, move=(0, 0, 0)):
        """3×3 행렬로 돌리고 늘인 뒤 옮긴다. 뒤집는 행렬이면 감긴 차례도 뒤집는다."""
        matrix = np.asarray(matrix, float)
        n = self.n @ np.linalg.inv(matrix)
        n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-12)
        out = Mesh(self.p @ matrix.T + move, n, self.u, self.m, self.c)
        if np.linalg.det(matrix) < 0:
            out.p, out.n, out.u, out.c = out.p[:, ::-1], out.n[:, ::-1], out.u[:, ::-1], out.c[:, ::-1]
        return out

    def scale(self, x, y=None, z=None):
        return self.turn(np.diag([x, x if y is None else y, x if z is None else z]))

    def move(self, x, y, z):
        return self.turn(np.eye(3), (x, y, z))

    def spin(self, degrees, axis="y"):
        return self.turn(rotation(degrees, axis))

    def bounds(self):
        return self.p.reshape(-1, 3).min(0), self.p.reshape(-1, 3).max(0)

    def foot(self):
        """발밑의 가운데를 원점으로 옮긴다."""
        lo, hi = self.bounds()
        return self.move(-(lo[0] + hi[0]) / 2, -lo[1], -(lo[2] + hi[2]) / 2)

    def clip(self, normal, distance):
        """normal·p <= distance인 쪽만 남긴다."""
        side = self.p @ np.asarray(normal, float) - distance
        inside = side <= 1e-9
        count = inside.sum(1)
        parts = [self[count == 3]]
        for some in (1, 2):
            pick = count == some
            if not pick.any():
                continue
            # 홀로 다른 모서리를 맨 앞으로 돌린다
            first = np.argmax(inside[pick] == (some == 1), axis=1)
            order = (first[:, None] + np.arange(3)) % 3
            rows = np.arange(len(first))[:, None]
            s = side[pick][rows, order]
            data = np.concatenate([self.p, self.n, self.u, self.c], 2)[pick][rows, order]
            ab = data[:, 0] + (data[:, 1] - data[:, 0]) * (s[:, 0] / (s[:, 0] - s[:, 1]))[:, None]
            ac = data[:, 0] + (data[:, 2] - data[:, 0]) * (s[:, 0] / (s[:, 0] - s[:, 2]))[:, None]
            fans = [(data[:, 0], ab, ac)] if some == 1 else [(ab, data[:, 1], data[:, 2]), (ab, data[:, 2], ac)]
            for fan in fans:
                t = np.stack(fan, 1)
                n = t[..., 3:6] / np.maximum(np.linalg.norm(t[..., 3:6], axis=2, keepdims=True), 1e-12)
                parts.append(Mesh(t[..., :3], n, t[..., 6:8], self.m[pick], t[..., 8:]))
        return join(parts)

    def crop(self, x0, x1, y0, y1):
        return self.clip((-1, 0, 0), -x0).clip((1, 0, 0), x1).clip((0, -1, 0), -y0).clip((0, 1, 0), y1)


def join(parts):
    parts = [p for p in parts if len(p.p)]
    return Mesh(*(np.concatenate([getattr(p, k) for p in parts]) for k in "pnumc"))


def rotation(degrees, axis="y"):
    s, c = math.sin(math.radians(degrees)), math.cos(math.radians(degrees))
    return np.array({"x": [[1, 0, 0], [0, c, -s], [0, s, c]], "y": [[c, 0, s], [0, 1, 0], [-s, 0, c]], "z": [[c, -s, 0], [s, c, 0], [0, 0, 1]]}[axis])


def weld(mesh):
    points, index = np.unique(np.round(mesh.p.reshape(-1, 3), 5), axis=0, return_inverse=True)
    index = index.reshape(-1, 3)
    solid = (index[:, 0] != index[:, 1]) & (index[:, 1] != index[:, 2]) & (index[:, 2] != index[:, 0])
    return points, index[solid], mesh[solid]


def smooth(mesh, angle=40, target=None):
    """블렌더로 삼각형을 `target`까지 줄이고, `angle`도보다 완만한 모서리만 둥글게 비춘다."""
    points, index, mesh = weld(mesh)
    data = bpy.data.meshes.new("work")
    data.from_pydata(points.tolist(), [], index.tolist())
    uv = data.uv_layers.new(name="uv")
    uv.data.foreach_set("uv", mesh.u.astype("f4").ravel())
    for s in range(len(SLOTS) + 1):
        data.materials.append(None)
    data.polygons.foreach_set("material_index", mesh.m.astype("i4"))
    data.polygons.foreach_set("use_smooth", np.ones(len(index), bool))
    data.update()
    thing = bpy.data.objects.new("work", data)
    bpy.context.collection.objects.link(thing)
    if target and target < len(index):
        thin = thing.modifiers.new("thin", "DECIMATE")
        thin.ratio = target / len(index)
        thin.use_collapse_triangulate = True
        bpy.context.view_layer.update()
        fresh = bpy.data.meshes.new_from_object(thing.evaluated_get(bpy.context.evaluated_depsgraph_get()))
        thing.data = fresh
        bpy.data.meshes.remove(data)
        data = fresh
    data.set_sharp_from_angle(angle=math.radians(angle))
    count = len(data.polygons)
    assert count * 3 == len(data.loops)
    co = np.empty(len(data.vertices) * 3, "f4")
    data.vertices.foreach_get("co", co)
    corner = np.empty(count * 3, "i4")
    data.loops.foreach_get("vertex_index", corner)
    n = np.empty(count * 9, "f4")
    data.corner_normals.foreach_get("vector", n)
    u = np.empty(count * 6, "f4")
    data.uv_layers[0].data.foreach_get("uv", u)
    m = np.empty(count, "i4")
    data.polygons.foreach_get("material_index", m)
    bpy.data.objects.remove(thing)
    bpy.data.meshes.remove(data)
    # 줄이지 않았으면 세모의 차례가 그대로라 색도 그대로 옮긴다
    return Mesh(co.reshape(-1, 3)[corner].reshape(-1, 3, 3), n.reshape(-1, 3, 3), u.reshape(-1, 3, 2), m, mesh.c if len(mesh.p) == count else None)


def pieces(mesh):
    """서로 떨어진 덩어리의 번호를 삼각형마다 매긴다."""
    points, index = np.unique(np.round(mesh.p.reshape(-1, 3), 4), axis=0, return_inverse=True)
    index = index.reshape(-1, 3)
    label = np.arange(len(points))
    while True:
        low = label[index].min(1)
        new = label.copy()
        for k in range(3):
            np.minimum.at(new, index[:, k], low)
        new = new[new]
        if (new == label).all():
            return np.unique(label[index[:, 0]], return_inverse=True)[1]
        label = new


# 나무 그림 한 장의 실제 크기(폭, 결 길이)
GRAIN = {"Oak": (1.17, 2.5), "Dark": (0.66, 0.60), "Iron": (0.45, 0.45)}


def wood(mesh, slot="Oak", axis=None, split=False):
    """결이 긴 축을 따라가게 나무 그림을 실제 크기로 여섯 면에 입힌다. `split`이면 덩어리마다 축을 따로 잰다."""
    if split:
        label = pieces(mesh)
        return join([wood(mesh[label == k], slot) for k in range(label.max() + 1)])
    p = mesh.p
    if axis is None:
        flat = p.reshape(-1, 3) - p.reshape(-1, 3).mean(0)
        turn = np.linalg.eigh(flat.T @ flat)[1][:, ::-1]  # 긴 축이 맨 앞
    else:
        turn = np.roll(np.eye(3), -"xyz".index(axis), 1)
    local = p @ turn
    face = np.abs(np.cross(local[:, 1] - local[:, 0], local[:, 2] - local[:, 0]))
    face[:, 0] *= 0.8  # 비스듬한 마구리는 옆면으로 친다
    main = face.argmax(1)
    wide, long = GRAIN[slot]
    shift = rng.random((3, 2))
    u = np.empty((len(p), 3, 2))
    for k, (a, b) in enumerate(((1, 2), (2, 0), (1, 0))):
        pick = main == k
        u[pick] = np.stack([local[pick][..., a] / wide, local[pick][..., b] / long], 2) + shift[k]
    return Mesh(p, mesh.n, u, SLOTS.index(slot))


def fit(mesh, slot, box):
    """그림의 네모 `box`(u0, v0, u1, v1) 안에 들도록 여섯 면을 편다. 타일이 아닌 그림에 쓴다."""
    lo, hi = mesh.bounds()
    span = np.maximum(hi - lo, 1e-6)
    main = np.abs(np.cross(mesh.p[:, 1] - mesh.p[:, 0], mesh.p[:, 2] - mesh.p[:, 0])).argmax(1)
    at = (mesh.p - lo) / span
    u = np.empty((len(at), 3, 2))
    for k, (a, b) in enumerate(((2, 1), (0, 2), (0, 1))):
        pick = main == k
        u[pick] = at[pick][..., [a, b]]
    return Mesh(mesh.p, mesh.n, u * (box[2] - box[0], box[3] - box[1]) + box[:2], SLOTS.index(slot))


def quads(points, faces, slot="Oak", uv=None):
    """점과 네모(세모)로 짠다. 법선은 면마다 곧다."""
    points = np.asarray(points, float)
    tri = np.array([t for f in faces for t in ([f[:3]] if len(f) == 3 else [(f[0], f[1], f[2]), (f[0], f[2], f[3])])])
    p = points[tri]
    n = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
    u = np.asarray(uv, float)[tri] if uv is not None else np.zeros((len(p), 3, 2))
    return Mesh(p, np.repeat(n[:, None], 3, 1), u, SLOTS.index(slot))


def block(w, h, d, slot="Oak"):
    """원점이 가운데인 반듯한 토막."""
    x, y, z = w / 2, h / 2, d / 2
    points = [(-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z)]
    m = quads(points, [(4, 5, 6, 7), (1, 0, 3, 2), (5, 1, 2, 6), (0, 4, 7, 3), (3, 7, 6, 2), (0, 1, 5, 4)], slot)
    return wood(m, slot, "xyz"[int(np.argmax((w, h, d)))])


def basis(along, up=(0, 1, 0)):
    """along이 y축이 되고 up이 되도록 z축에 가깝게 서는 회전."""
    y = np.asarray(along, float) / np.linalg.norm(along)
    x = np.cross(y, up)
    if np.linalg.norm(x) < 1e-6:
        x = np.cross(y, (0, 0, 1))
    x /= np.linalg.norm(x)
    return np.stack([x, y, np.cross(x, y)], 1)


def beam(a, b, w=0.2, h=0.2, slot="Oak", up=(0, 1, 0), detail=0):
    """스캔한 헌 들보를 a에서 b까지 늘여 놓는다. w는 폭, h는 up 쪽 두께다. detail은 삼각형 수의 단계다."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    length = np.linalg.norm(b - a)
    m = BEAMS[detail].scale(w * rng.choice([-1, 1]), length, h * rng.choice([-1, 1]))
    if rng.random() < 0.5:
        m = m.turn(np.diag([1, -1, 1]), (0, length, 0))
    return wood(m, slot, "y").turn(basis(b - a, up), a)


def sweep(path, w, h, slot, closed=False):
    """길 path를 따라 네모 단면(안쪽으로 w, z로 h)을 민다. 홍예 테와 굴렁쇠에 쓴다. 길은 xy 평면에 있다."""
    path = np.asarray(path, float)
    n = len(path)
    ahead = np.roll(path, -1, 0) - np.roll(path, 1, 0) if closed else np.gradient(path, axis=0)
    side = np.stack([-ahead[:, 1], ahead[:, 0]], 1)
    side /= np.linalg.norm(side, axis=1, keepdims=True)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(np.vstack([path, path[:1]]), axis=0), axis=1))])
    corner = [(0, 0), (w, 0), (w, h), (0, h)]
    parts = []
    wide, long = GRAIN.get(slot, (1, 1))
    for k in range(4):
        (s0, z0), (s1, z1) = corner[k], corner[(k + 1) % 4]
        points, uv, faces = [], [], []
        for i in range(n + closed):
            j = i % n
            for t, (s, z) in enumerate(((s0, z0), (s1, z1))):
                points.append((*(path[j] + side[j] * s), z))
                uv.append((0.37 * k + t * (abs(s1 - s0) + abs(z1 - z0)) / wide, run[i] / long))
        for i in range(n + closed - 1):
            faces.append((2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2))
        parts.append(quads(points, faces, slot, uv))
    out = join(parts)
    middle = (np.append(path[0], 0) + np.append(path[0] + side[0] * w, h)) / 2
    if ((out.p[:, :].mean(1)[0] - middle) * out.n[0, 0]).sum() < 0:
        out = Mesh(out.p[:, ::-1], -out.n[:, ::-1], out.u[:, ::-1], out.m)
    return smooth(out, 40)


# --- 버려진 세월 -----------------------------------------------------------------

def refine(mesh, size):
    """모서리가 모두 `size`보다 짧아질 때까지 가장 긴 모서리를 반으로 가른다. 얼룩을 정점 색으로 칠할 만큼 촘촘해진다."""
    done = []
    timber = [SLOTS.index(k) for k in ("Oak", "Dark", "Iron")]
    while len(mesh.p):
        edge = np.linalg.norm(np.roll(mesh.p, -1, 1) - mesh.p, axis=2)
        long = edge.max(1) > size * (1 + 2 * np.isin(mesh.m, timber))  # 들보는 이미 잘게 뜬 것이라 성기게 가른다
        done.append(mesh[~long])
        mesh = mesh[long]
        order = (edge[long].argmax(1)[:, None] + np.arange(3)) % 3
        rows = np.arange(len(order))[:, None]
        data = np.concatenate([mesh.p, mesh.n, mesh.u, mesh.c], 2)[rows, order]
        mid = (data[:, 0] + data[:, 1]) / 2
        both = np.concatenate([np.stack([data[:, 0], mid, data[:, 2]], 1), np.stack([mid, data[:, 1], data[:, 2]], 1)])
        n = both[..., 3:6] / np.maximum(np.linalg.norm(both[..., 3:6], axis=2, keepdims=True), 1e-12)
        mesh = Mesh(both[..., :3], n, both[..., 6:8], np.tile(mesh.m, 2), both[..., 8:])
    return join(done)


def weather(mesh, eave=None, damp=0.9, green=1.0, seed=0, foot=0.0):
    """때, 땅에서 올라온 습기, 처마 밑의 흘러내린 자국, 윗면의 이끼를 정점 색으로 곱한다."""
    x, y, z = np.moveaxis(mesh.p, 2, 0)
    y = y - foot
    up = mesh.n[..., 1]
    along, over = x + z, y + 0.37 * (x - z)
    wide = noise(along * 0.45 + 11, over * 0.45, seed + 1)
    fine = noise(along * 2.1, over * 2.1 + 5, seed + 2)
    tone = np.clip(0.80 + 0.17 * wide + 0.12 * fine, 0.4, 1)[..., None] * np.ones(3)
    blend = lambda k, rgb: tone * (1 + (np.array(rgb) - 1) * k[..., None])
    wall = 1 - ease(0.25, 0.6, np.abs(up))
    if damp:
        rise = damp * (1 + 0.55 * wide + 0.35 * noise(along * 1.3, np.zeros_like(y), seed + 3))
        tone = blend((1 - ease(rise * 0.25, rise * 1.25 + 0.05, y)) * (0.35 + 0.65 * wall) * 0.95, (0.42, 0.44, 0.33))
    if eave:
        run = noise(along * 4.3, y * 0.25, seed + 4)
        tone = blend(ease(eave - 1.5 - 0.9 * run, eave + 0.1, y) * wall * (y < eave + 0.6) * (0.55 + 0.35 * run), (0.42, 0.39, 0.34))
    wet = ease(0.0, 0.55, 0.6 * noise(along * 0.8, over * 0.8 + 31, seed + 5) + 0.6 * fine + 0.12) * ease(0.35, 0.8, up)
    tone = blend(np.clip(wet * green, 0, 1) * 0.8, (0.62, 0.78, 0.30))
    return Mesh(mesh.p, mesh.n, mesh.u, mesh.m, mesh.c * tone)


def settle(mesh, height, amount=0.035, seed=50):
    """땅이 꺼져 집이 뒤틀린다. 어디서도 `amount`를 넘게 옮기지 않는다."""
    x, y, z = np.moveaxis(mesh.p, 2, 0)
    k = amount * np.clip(y / height, 0, 1)
    move = np.stack([noise(y * 0.35 + 3, z * 0.2, seed), noise(x * 0.3, z * 0.3, seed + 1) * 0.6, noise(x * 0.2 + 7, y * 0.35, seed + 2)], 2) * k[..., None]
    return Mesh(mesh.p + move, mesh.n, mesh.u, mesh.m, mesh.c)


def chunk(w, h, d, slot="Rubble"):
    """모가 닳은 막돌 하나. 가운데가 원점이다."""
    m = block(w, h, d)
    points, index = np.unique(np.round(m.p.reshape(-1, 3), 6), axis=0, return_inverse=True)
    points = points * rng.uniform(0.72, 1.0, points.shape)
    p = points[index.reshape(-1, 3)]
    n = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
    n = np.repeat((n / np.linalg.norm(n, axis=1, keepdims=True))[:, None], 3, 1)
    a, b = rng.uniform(0, 0.75, 2)
    return fit(Mesh(p, n, m.u, m.m), slot, (a, b, a + 0.14, b + 0.09)).tint(rng.uniform(0.6, 1.0))


def tumble(m):
    return m.spin(rng.uniform(0, 360)).spin(rng.uniform(-35, 35), "x").spin(rng.uniform(-35, 35), "z")


def heap(count, radius, high, slot="Rubble", size=(0.14, 0.38)):
    """허물어져 쌓인 돌무더기. 가운데가 높다."""
    out = []
    for k in range(count):
        r, q = radius * rng.random() ** 0.6, rng.uniform(0, TAU)
        w = rng.uniform(*size) * (1.15 - 0.5 * r / radius)
        y = high * (1 - r / radius) * rng.random() ** 0.5 + w * 0.2
        out.append(tumble(chunk(w, w * rng.uniform(0.5, 0.8), w * rng.uniform(0.6, 1.0), slot)).move(r * math.cos(q), y, r * math.sin(q)))
    return join(out)


def tuft(count, high, r, slot="Field", tone=(1.0, 0.96, 0.80), thin=1.0):
    """마른 풀 한 포기. 잎마다 모양이 있어 알파 없이도 오려 보인다."""
    points, uv, faces, shades = [], [], [], []
    for k in range(count):
        q, lean, h = rng.uniform(0, TAU), rng.uniform(0.1, 0.55), high * rng.uniform(0.5, 1.0)
        a = rng.uniform(0, TAU)
        root = np.array((math.cos(a), 0, math.sin(a))) * r * rng.random()
        out = np.array((math.cos(q), 0, math.sin(q)))
        wide = np.cross(out, (0, 1, 0)) * rng.uniform(0.0035, 0.007) * (1 + high) * thin
        u, first = rng.uniform(0.03, 0.17), len(points)
        for t, w in ((0, 1.0), (0.5, 0.8), (1, 0)):
            at = root + (0, h * t * (1 - 0.25 * lean * t), 0) + out * lean * h * t * t
            for side_ in ((-1, 1) if w else (0,)):
                points.append(at + wide * side_ * w)
                uv.append((u + 0.006 * side_, 0.34 + 0.12 * t))
        faces += [(first, first + 1, first + 3, first + 2), (first + 2, first + 3, first + 4)]
        shades += [rng.uniform(0.55, 1.0)] * 3
    m = quads(points, faces, slot, uv)
    m.n[:] = m.n * 0.35 + (0, 0.9, 0)
    m.n /= np.linalg.norm(m.n, axis=2, keepdims=True)
    return Mesh(m.p, m.n, m.u, m.m, np.array(shades)[:, None, None] * tone * np.ones((len(m.p), 3, 1)))


def clump(spots, count, high):
    """성기게 모여 난 마른 잔디."""
    out = []
    for k in range(spots):
        q, r = rng.uniform(0, TAU), 0.5 * rng.random() ** 0.6
        out.append(tuft(count, high * rng.uniform(0.6, 1.0), 0.09, tone=(0.74, 0.70, 0.56), thin=0.55).move(r * math.cos(q), 0, r * math.sin(q)))
    return join(out)


IVY = ((0.258, 0.40, 0.386, 0.62), (0.573, 0.40, 0.707, 0.62), (0.543, 0.605, 0.647, 0.805), (0.152, 0.73, 0.282, 0.935))


def ivy(wide, high, stems=7, leaves=300, thick=0.02, hang=False):
    """벽을 타는 덩굴. 벽면의 자리이고 밑의 가운데가 원점이다. `hang`이면 위에서 늘어진다. 잎은 잎 그림의 속만 쓰므로 알파가 없어도 된다."""
    out, spots = [], []
    for k in range(stems):
        x = wide * rng.uniform(-0.28, 0.28)
        reach = high * rng.uniform(0.45, 1.0)
        steps = max(4, round(reach / 0.30))
        drift = rng.uniform(-1, 1) * wide * 0.35 / steps
        path = []
        for i in range(steps + 1):
            y = reach * i / steps
            path.append((x, high - y if hang else y, 0.012))
            x = float(np.clip(x + drift + rng.normal(0, 0.075), -wide / 2, wide / 2))
        path = np.array(path)
        for i in range(steps):
            r = 0.014 * (1 - 0.7 * i / steps)
            out.append(beamlet(path[i], path[i + 1], r).tint(0.5))
        spots.append(path)
    points, uv, faces, shades = [], [], [], []
    for k in range(leaves // 5):  # 한 떨기에 열 잎쯤이 기와처럼 겹친다
        path = spots[k % stems]
        k0 = rng.integers(len(path) - 1)
        middle = path[k0] + (path[k0 + 1] - path[k0]) * rng.random() + (rng.normal(0, 0.05), 0, 0)
        dead = rng.random() < 0.38
        for _ in range(10):
            at = middle + (rng.normal(0, 0.065), rng.normal(0, 0.065), 0)
            size = rng.uniform(0.05, 0.10)
            turn = rotation(rng.normal(180, 30), "z")
            tilt = rotation(rng.uniform(-34, -4), "x") @ rotation(rng.uniform(-24, 24), "y")
            u0, v0, u1, v1 = IVY[rng.integers(4)]
            first = len(points)
            lift = rng.uniform(0.010, 0.010 + thick)
            for a, b, z in ((0, 0, 0), (-0.42, 0.36, 0.10), (0, 1, 0), (0.42, 0.36, 0.10)):
                points.append(tilt @ (turn @ (np.array((a, b, 0)) * size)) + (at[0], max(at[1], 0.12), max(at[2] + lift, 0.012)))
                uv.append(((u0 + (0.5 + a * 0.86) * (u1 - u0)) / 2, (v1 + (v0 - v1) * (0.07 + 0.84 * b)) / 2))
            faces += [(first, first + 2, first + 1), (first, first + 3, first + 2)]
            shades += [np.array((0.88, 0.60, 0.40) if dead or rng.random() < 0.1 else (0.70, 0.80, 0.62)) * rng.uniform(0.6, 1.0)] * 2
    m = quads(points, faces, "Plants", uv)
    m.n[m.n[..., 2] < 0] *= -1
    back = np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0])[:, 2] < 0
    for k in "pu":
        getattr(m, k)[back] = getattr(m, k)[back][:, ::-1]
    m.c = np.repeat(np.array(shades)[:, None], 3, 1)
    m.p[..., 2] = np.maximum(m.p[..., 2], 0.008)
    m.p[..., 1] = np.maximum(m.p[..., 1], 0.0)
    return join(out + [m])


def beamlet(a, b, r, slot="Bark"):
    """세모난 가는 줄기."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    m = quads([(r * math.cos(TAU * i / 3), y, r * math.sin(TAU * i / 3)) for y in (0, 1) for i in range(3)], [(i, i + 3, (i + 1) % 3 + 3, (i + 1) % 3) for i in range(3)], slot, [(0.1 * i, y * np.linalg.norm(b - a)) for y in (0, 1) for i in range(3)])
    m.n = m.p * (1, 0, 1) / r
    return m.scale(1, np.linalg.norm(b - a), 1).turn(basis(b - a, (0.01, 0.02, 1)), a)


def neglect(w, d, spots, gaps=()):
    """집의 둘레에 자란 것: `spots`는 덩굴의 (면의 각도, x, 폭, 높이), `gaps`는 풀이 없는 (각도, x0, x1)이다."""
    out = []
    face = lambda a: (d / 2, w) if a in (0, 180) else (w / 2, d)
    for a, x, wide, high in spots:
        out.append(side(ivy(wide, high, max(4, round(wide * 4.5)), round(50 * wide * high ** 0.8)).move(x, 0, 0.075), a, face(a)[0]))
    for a in (0, 90, 180, 270):
        reach, long = face(a)
        for x in np.arange(-long / 2, long / 2, 0.42):
            x += rng.uniform(-0.2, 0.2)
            if rng.random() < 0.72 and not any(a == g and x0 < x < x1 for g, x0, x1 in gaps):
                out.append(side(tuft(int(rng.integers(5, 10)), rng.uniform(0.2, 0.75), 0.13).move(x, 0, rng.uniform(0.12, 0.28)), a, reach))
    return out


# --- 벽과 지붕 -------------------------------------------------------------------

def side(mesh, degrees, out):
    """벽면의 자리(x는 밖에서 본 오른쪽, z는 바깥)를 건물의 한 면으로 옮긴다. 0은 +z, 90은 +x다."""
    return mesh.move(0, 0, out).spin(degrees)


def panel(name, x, y, w, h, crop=None, flip=False):
    """벽 조각 하나를 왼쪽 아래 (x, y)에서 w × h로 놓는다. crop은 조각에서 쓸 네모(x0, x1, y0, y1)다."""
    m, wide = WALLS[name]
    m = join([m] + broken(m, name))
    x0, x1, y0, y1 = crop or (0, wide, 0, 2)
    m = m.crop(x0, x1, y0, y1).move(-x0, -y0, 0).scale(w / (x1 - x0), h / (y1 - y0), 1)
    return (m.turn(np.diag([-1, 1, 1]), (w, 0, 0)) if flip else m).move(x, y, 0)


def row(names, x, y, w, h):
    """조각을 왼쪽부터 이어 폭 w를 채운다. 이름 앞의 -는 좌우를 뒤집는다는 뜻이다.

    같은 벽이 거듭되면 덜 헐린 것과 많이 헐린 것(B)을 번갈아 쓰고 조금씩 달리 오려, 같은 얼룩이 마주 보지 않는다."""
    total = sum(WALLS[n.lstrip("-")][1] for n in names)
    out, worn = [], {}
    for n in names:
        name, crop = n.lstrip("-"), None
        wide = WALLS[name][1] * w / total
        if name in ("Plain", "Frame"):
            worn[name] = not worn.get(name, rng.random() < 0.5)
            a, b, c, d = rng.uniform(0, 0.2, 4)
            crop = (a, 2 - b, c, 2 - d)
            name += "B" * worn[name]
        out.append(panel(name, x, y, wide, h, crop, n[0] == "-"))
        x += wide
    return join(out)


def planks(x, y, w, h):
    """돌쩌귀가 없는 헛간 널. 놓을 때마다 다른 데를 오린다."""
    a, b = rng.uniform(1.62, 1.82), rng.uniform(0.25, 0.55)
    return panel("BigDoor", x, y, w, h, (a, a + 0.56, b, b + 1.2), rng.random() < 0.5)


def lost(mesh, gaps):
    """널이 빠진 자리 (x0, x1, y0, y1)을 도려낸다."""
    for x0, x1, y0, y1 in gaps:
        middle = mesh.crop(x0, x1, -9, 99)
        mesh = join([mesh.clip((1, 0, 0), x0), mesh.clip((-1, 0, 0), -x1), middle.clip((0, 1, 0), y0), middle.clip((0, -1, 0), -y1)])
    return mesh


# 그림에서 덧문과 문짝이 놓인 네모(u0, v0, u1, v1)
LEAVES = {"Pair": ((0.05, 0.69, 0.31, 0.99), (0.35, 0.69, 0.61, 0.99)), "Tall": ((0.65, 0.60, 0.99, 1.0),), "Wide": ((0.03, 0.03, 0.33, 0.28), (0.36, 0.03, 0.63, 0.28)), "Door": ((0.655, 0.20, 0.93, 0.88),)}


def broken(m, name):
    """벽 조각의 덧문은 떨어져 매달리고 문은 널로 막힌다. 덧댈 것을 돌려준다."""
    out = []
    if FLUSH:
        return out
    for u0, v0, u1, v1 in LEAVES.get(name, ()):
        at = m.u.mean(1) % 1
        pick = (at[:, 0] > u0) & (at[:, 0] < u1) & (at[:, 1] > v0) & (at[:, 1] < v1) & (np.abs(m.n[:, 0, 2]) > 0.6)
        fate = rng.random()
        if not pick.any():
            continue
        lo, hi = m[pick].bounds()
        w, h, z = hi[0] - lo[0], hi[1] - lo[1], hi[2]
        if name == "Door":  # 비스듬히 박은 널 셋
            for y in (0.28, 0.52, 0.74):
                lean = rng.uniform(-0.09, 0.09)
                out.append(beam((lo[0] - 0.10, lo[1] + h * y - lean, z + 0.03), (hi[0] + 0.10, lo[1] + h * y + lean, z + 0.035), 0.03, rng.uniform(0.13, 0.18), "Dark" if y > 0.6 else "Oak"))
            continue
        if fate < 0.40:
            continue  # 닫힌 채 삭았다
        # 덧문이 사라진 창은 속이 검다
        hole = quads([(lo[0], lo[1], z + 0.012), (hi[0], lo[1], z + 0.012), (hi[0], hi[1], z + 0.012), (lo[0], hi[1], z + 0.012)], [(0, 1, 2, 3)], "Dark", [(0, 0), (1, 0), (1, 1), (0, 1)]).tint(0.035)
        out.append(hole)
        out += [lathing(a, b, 0.045, 0.06, "Dark") for a, b in (((lo[0] - 0.02, lo[1], z + 0.02), (hi[0] + 0.02, lo[1], z + 0.02)), ((lo[0] - 0.02, hi[1], z + 0.02), (hi[0] + 0.02, hi[1], z + 0.02)))]
        if fate < 0.80:  # 돌쩌귀 하나에 매달린 덧문
            hand = rng.choice([-1, 1])
            wide = w * 0.52
            leaf = join([wood(block(wide / 4 - 0.008, h * rng.uniform(0.86, 1.0), 0.022, "Oak"), "Dark", "y").move(wide * (k - 1.5) / 4, -h / 2, 0) for k in range(4) if k != 1 or rng.random() < 0.7]
                        + [block(wide, 0.06, 0.02, "Oak").move(0, -h * y, 0.02) for y in (0.2, 0.75)])
            out.append(leaf.move(-hand * wide / 2, 0, 0).spin(-hand * rng.uniform(9, 24), "z").move((lo[0] if hand < 0 else hi[0]) - hand * 0.02, hi[1] - 0.01, z + 0.05))
        else:  # 널로 막다 만 창
            for y in (0.3, 0.72):
                lean = rng.uniform(-0.07, 0.07)
                out.append(beam((lo[0] - 0.06, lo[1] + h * y - lean, z + 0.04), (hi[0] + 0.06, lo[1] + h * y + lean, z + 0.04), 0.025, 0.12, "Dark"))
    return out


def plinth(w, h, door=None):
    """이끼 낀 돌담을 낮게 눌러 벽 밑에 두른다. door(왼쪽, 오른쪽)는 문이 서서 비우는 데다."""
    if door:
        left, right = door
        return join([plinth(left + w / 2, h).move((left - w / 2) / 2, 0, 0), plinth(w / 2 - right, h).move((right + w / 2) / 2, 0, 0)])
    n = max(1, round(w / 3.1))
    out = [FOOTING.scale(w / n / 3.1 * rng.choice([-1, 1]), h, 1).move(-w / 2 + w / n * (k + 0.5), 0, 0) for k in range(n)]
    return join(out)


def around(width, depth, make):
    """네 면에 make(각도, 면의 폭)이 만든 벽을 두른다."""
    return [side(m, a, out) for a, w, out in ((0, width, depth / 2), (90, depth, width / 2), (180, width, depth / 2), (270, depth, width / 2)) if (m := make(a, w)) is not None]


def corners(width, depth, low, high, size=0.24, slot="Oak"):
    at = 0.06 - size / 2
    lean = lambda: rng.uniform(-0.035, 0.035)  # 기둥은 저마다 조금씩 기울었다
    return [beam((x * (width / 2 + at) + lean(), low, z * (depth / 2 + at) + lean()), (x * (width / 2 + at) + lean(), high, z * (depth / 2 + at) + lean()), size, size, slot, (0, 0, 1), 1) for x in (-1, 1) for z in (-1, 1)]


def band(width, depth, y, h=0.18, slot="Oak"):
    """층이 만나는 데를 두른 들보. 벽에서 5cm 나온다."""
    x, z, t = width / 2 - 0.02, depth / 2 - 0.02, 0.14
    ends = [((-x, y, z), (x, y, z)), ((-x, y, -z), (x, y, -z)), ((x, y, -z), (x, y, z)), ((-x, y, -z), (-x, y, z))]
    return [beam(a, b, t, h, slot) for a, b in ends]


# 지붕 그림 한 장은 2m다. 줄의 아랫단이 그림에서 놓인 높이에 맞춰 진짜 단을 만든다
ROOFING = {"Slate": ((0.062, 0.228, 0.387, 0.540, 0.715, 0.897), 0.32, 0.030, 0.0), "Tile": ((0.055, 0.190, 0.350, 0.495, 0.637, 0.778, 0.915), 2 / 36, 0.026, 0.028)}


def slope(kind, width, long, holes=(), worn=0.55):
    """지붕의 한 비탈. x는 용마루를 따라 가운데가 0, y는 비탈에서 솟은 높이, z는 용마루에서 내려온 길이다. 평균 높이가 0이다.

    `holes`는 뚫린 데의 (x, z, 반지름)이고, `worn`보다 잡음이 큰 데에서는 겉장만 빠져 밑의 널이 보인다."""
    rows, step, lip, wave = ROOFING[kind]
    shift = rows[-1] - long / 2  # 처마 끝이 한 줄의 아랫단에 오게 한다
    edges = sorted({max(0.0, min(long, (k + r - shift) * 2)) for k in range(-20, 20) for r in rows if -0.3 < (k + r - shift) * 2 <= long + 1e-6} | {0.0, long})
    n = max(1, round(width / step))
    x = np.linspace(-width / 2, width / 2, n + 1)
    drift = rng.random() * 0.9
    crest = wave * np.cos(TAU * 9 * (x / 2 + round(drift * 9) / 9 - 0.065))
    seed = int(rng.integers(1 << 30))
    points, uv, faces, shades = [], [], [], []
    group = 1 if kind == "Slate" else 4  # 기와 한 장은 네 칸이다
    middle = (x[:-1] + x[1:]) / 2
    for d0, d1 in zip(edges, edges[1:]):
        if d1 - d0 < 0.03:
            continue
        rough = 0.004 * rng.standard_normal(n + 1)
        ragged = (0.010 if d1 < long else 0.022) * rng.standard_normal(n + 1) * (kind == "Slate")
        d = np.full(n, (d0 + d1) / 2)
        lot = np.repeat(rng.random(n // group + 1), group)[:n]
        some = noise(middle * 1.3 + 7, d * 1.3, seed)
        off = opened(middle, d, holes, 1.18) | (lot < 0.015) | (some > worn) & (lot < 0.7)
        slip = np.repeat(np.where((rng.random(n // group + 1) < 0.06), rng.uniform(0.02, 0.07, n // group + 1), 0), group)[:n]  # 못이 삭아 미끄러진 장
        shade = np.repeat(rng.uniform(0.62, 1.0, n // group + 1), group)[:n]
        for i in np.flatnonzero(~off):
            first = len(points)
            for down0, h in ((d0 - 0.09 * (d0 > 0), -lip / 2 - 0.012 * (d0 > 0)), (d1, lip / 2), (d1 - 0.004, -lip / 2 - 0.02)):
                for j in (i, i + 1):
                    down = down0 + (ragged[j] + slip[i]) * (down0 > d0)
                    points.append((x[j], crest[j] + rough[j] * (kind == "Slate") + h, down))
                    uv.append((x[j] / 2 + round(drift * 9) / 9, (down - slip[i] * (down0 > d0)) / 2 + shift + (h < 0) * (down0 > d0) * 0.012))
            faces += [(first, first + 2, first + 3, first + 1), (first + 2, first + 4, first + 5, first + 3)]
            shades += [shade[i]] * 4
            # 옆이 빠진 장은 두께가 드러난다
            for j, near in ((0, i - 1), (1, i + 1)):
                if near < 0 or near >= n or off[near] or slip[i] or slip[near]:
                    top, low = points[first + j], points[first + 2 + j]
                    points += [top, low, (low[0], low[1] - 0.03, low[2]), (top[0], top[1] - 0.03, top[2])]
                    uv += [uv[first + j], uv[first + 2 + j]] * 2
                    q = len(points) - 4
                    faces.append((q, q + 1, q + 2, q + 3) if j == 0 else (q + 3, q + 2, q + 1, q))
                    shades += [shade[i] * 0.5] * 2
    out = quads(points, faces, kind, uv)
    up = out.n[:, 0, 1] > 0.5
    # 겉의 법선은 이웃한 장과 이어 둥글게 비춘다
    if kind == "Tile":
        bend = wave * TAU * 9 / 2 * np.sin(TAU * 9 * (out.p[..., 0] / 2 + round(drift * 9) / 9 - 0.065))
        n3 = np.stack([bend, np.ones_like(bend), np.zeros_like(bend)], 2)
        out.n[up] = (n3 / np.linalg.norm(n3, axis=2, keepdims=True))[up]
    out.c *= np.array(shades)[:, None, None]
    return out


def opened(x, d, holes, grow=1.0):
    """비탈의 자리가 뚫린 데의 들쭉날쭉한 테 안인지."""
    x, d = np.asarray(x, float), np.asarray(d, float)
    out = np.zeros(np.broadcast(x, d).shape, bool)
    for a, b, r in holes:
        out |= np.hypot(x - a, d - b) < r * (grow + 0.28 * noise(x * 2.7 + a, d * 2.7 + b, 40))
    return out


def lathing(a, b, w, h, slot="Oak"):
    """들보의 스캔을 쓰기엔 작은 각재."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    return block(w, np.linalg.norm(b - a), h, slot).turn(basis(b - a), (a + b) / 2)


def boards(width, long, holes, slot="Dark"):
    """지붕 밑의 널. 뚫린 데에서는 부러져 끊기고, 그 자리에 서까래와 가로대가 드러난다."""
    out = []
    pitch, piece = 0.32, 0.36
    many, count = max(1, round(long / pitch)), max(1, round(width / piece))
    x = np.linspace(-width / 2, width / 2, count + 1)
    for k in range(many):
        d0, d1 = max(long * k / many - 0.008, 0), long * (k + 1) / many + 0.008  # 이웃한 널이 겹쳐 빛이 새지 않는다
        whole = ~opened((x[:-1] + x[1:]) / 2, np.full(count, (d0 + d1) / 2), holes)
        start = None
        for i in range(count + 1):
            if i < count and whole[i]:
                start = i if start is None else start
            elif start is not None:
                a, b = x[start] - (0.10 * rng.random() if start else 0), x[i] + (0.14 * rng.random() if i < count else 0)
                plank = quads([(a, -0.044, d0), (b, -0.044, d0), (b, -0.044, d1), (a, -0.044, d1), (a, -0.10, d0), (b, -0.10, d0), (b, -0.10, d1), (a, -0.10, d1)], [(3, 2, 1, 0), (4, 5, 6, 7)] + ([(1, 2, 6, 5)] if i < count else []) + ([(3, 0, 4, 7)] if start else []))
                out.append(wood(plank, slot, "x").move(0, -0.004 * (k % 2), 0).tint(rng.uniform(0.45, 0.75)))
                start = None
    for a, b, r in holes:
        for d in np.arange(b - 1.3 * r, b + 1.3 * r, 0.34):  # 가로대
            if 0.05 < d < long - 0.05 and rng.random() < 0.75:
                x0, x1 = max(a - 1.35 * r, -width / 2), min(a + 1.35 * r, width / 2)
                cut = rng.uniform(0.45, 0.8) if rng.random() < 0.4 else 1
                out.append(lathing((x0, -0.12, d), (x0 + (x1 - x0) * cut, -0.12 - 0.12 * (1 - cut), d + rng.uniform(-0.05, 0.05)), 0.05, 0.035, "Oak").tint(0.7))
        for at in np.arange(a - r, a + r + 0.1, 0.55):  # 서까래
            if abs(at) < width / 2 - 0.05:
                d0, d1 = max(b - 1.5 * r, 0.02), min(b + 1.5 * r, long - 0.12)
                out.append(beam((at, -0.19, d0), (at + rng.uniform(-0.04, 0.04), -0.19 - rng.uniform(0, 0.05), d1), 0.09, 0.12, "Oak").tint(0.62))
    return out


def stray(kind, thick=0.018):
    """떨어져 나온 슬레이트나 기와 한 장."""
    w, l = (rng.uniform(0.18, 0.30), rng.uniform(0.26, 0.40)) if kind == "Slate" else (0.20, 0.33)
    m = block(w, thick, l)
    box = (0.225, 0.105, 0.325, 0.215) if kind == "Slate" else (0.075, 0.215, 0.125, 0.33)
    return fit(m, kind, box).tint(rng.uniform(0.6, 1.0))


def fall(rise, run):
    """비탈의 자리를 세상으로 옮기는 행렬: 용마루에서 +z로 run만큼 가며 rise만큼 내려간다."""
    d = math.hypot(rise, run)
    return np.array([[1, 0, 0], [0, run / d, -rise / d], [0, rise / d, run / d]])


EAVE = 0.12  # 벽 끝에서 지붕 윗면까지


def gable(kind, length, depth, eave, ridge, over=0.42, verge=0.32, holes=((), ()), lined=True, sag=0.065):
    """용마루가 x를 따라 가는 박공지붕. 윗면은 y = ridge - |z| × 기울기 이고 벽 위에서 eave + EAVE를 지난다.

    용마루의 가운데는 `sag`만큼 처졌다. `holes`는 +z 비탈과 -z 비탈의 뚫린 데다(-z 비탈의 x는 뒤집힌다)."""
    run = depth / 2
    tilt = (ridge - eave - EAVE) / run
    reach = run + over
    long = reach * math.hypot(1, tilt)
    wide = length + 2 * verge
    out = []
    for turn, open_ in zip((0, 180), holes):
        half = [slope(kind, wide, long, open_)] + boards(wide, long, open_)
        half.append(beam((-wide / 2, -0.115, long - 0.05), (wide / 2, -0.115, long - 0.05), 0.05, 0.10, "Dark"))
        for x in np.linspace(-length / 2 + 0.3, length / 2 - 0.3, max(2, round(length / 0.8))):
            if rng.random() < 0.9:
                half.append(block(0.09, 0.12, over * 1.35 + 0.2, "Dark").move(x, -0.17, long - 0.10 - over * 0.675))
        # 박공 끝의 널
        for x in (-wide / 2, wide / 2):
            half.append(beam((x, -0.075, -0.05), (x, -0.075, long + 0.03), 0.07, 0.24))
        # 미끄러져 걸린 장과 처마에 쌓인 장
        for k in range(round(wide * 1.6)):
            x, d = rng.uniform(-wide / 2 + 0.2, wide / 2 - 0.2), long * rng.random() ** 0.6
            if d < long - 0.15 and not opened(x, d, open_, 1.3):
                half.append(stray(kind).spin(rng.uniform(-40, 40)).spin(rng.uniform(1, 5), "x").move(x, 0.03 + (kind == "Tile") * 0.02, d))
        # 골에 뿌리내린 마른 풀
        for k in range(round(wide * 0.8)):
            x, d = rng.uniform(-wide / 2 + 0.2, wide / 2 - 0.2), rng.choice([0.05, long - 0.12, long * rng.random()])
            if not opened(x, d, open_, 1.4):
                half.append(tuft(5, rng.uniform(0.12, 0.32), 0.10).turn(fall(tilt, 1).T).move(x, 0.0, d))
        out += [m.turn(fall(tilt, 1)).move(0, ridge, 0).spin(turn) for m in half]
    if lined:  # 뚫린 데로 보이는 다락의 어두운 속
        a, b = length / 2 - 0.12, run - 0.1
        dim = quads([(-a, eave - 0.02, -b), (a, eave - 0.02, -b), (a, eave - 0.02, b), (-a, eave - 0.02, b), (-a, ridge - 0.25, 0), (a, ridge - 0.25, 0)], [(3, 2, 1, 0), (0, 4, 3), (2, 5, 1)])
        out.append(wood(dim, "Dark", "x").tint(0.13))
    # 용마루: 짧은 덮개를 겹쳐 잇는다. 더러는 빠졌다
    n = round(wide / 0.42)
    for k in range(n):
        if rng.random() < 0.13:
            continue
        x0, x1 = -wide / 2 + wide * k / n - 0.03, -wide / 2 + wide * (k + 1) / n + 0.02
        s = 0.20 / math.hypot(1, tilt)
        ring = [(-s, -s * tilt), (-s * 0.35, -s * 0.35 * tilt * 0.7 + 0.03), (s * 0.35, -s * 0.35 * tilt * 0.7 + 0.03), (s, -s * tilt)]
        points = [(x, y + lift, z) for x, lift in ((x0, 0.012), (x1, 0.034)) for z, y in ring] + [(x1, y, z) for z, y in ring]
        u = rng.random()
        uv = [(u + z * 1.2 + 0.06, v) for v in (0.24, 0.375) for z, _ in ring] + [(u + z * 1.2 + 0.06, 0.39) for z, _ in ring]
        cap = smooth(quads(points, [(i, i + 1, i + 5, i + 4) for i in range(3)] + [(i + 4, i + 5, i + 9, i + 8) for i in range(3)], "Slate", uv), 60)
        out.append(cap.tint(rng.uniform(0.6, 1)).move(-(x0 + x1) / 2, 0, 0).spin(rng.normal(0, 3)).spin(rng.normal(0, 1.2), "z").move((x0 + x1) / 2, ridge + 0.02, 0))
    out = join(out)
    out.p[..., 1] -= sag * np.cos(np.pi * np.clip(out.p[..., 0] / wide, -0.5, 0.5)) ** 2 * ease(eave - 0.5, ridge, out.p[..., 1])
    return out


def under(mesh, depth, eave, ridge, gap=0.09):
    """박공벽을 지붕 밑면에 맞춰 자른다. mesh는 벽면의 자리다."""
    run = depth / 2
    tilt = (ridge - eave - EAVE) / run
    d = math.hypot(1, tilt)
    for s in (-1, 1):
        mesh = mesh.clip((s * tilt / d, 1 / d, 0), ridge / d - gap)
    return mesh


def arch(half, spring, rise, n=14):
    """왼쪽 아래에서 오른쪽 아래로 도는 홍예의 길."""
    return [(-half, 0.0)] + [(-half * math.cos(math.pi * i / n), spring + rise * math.sin(math.pi * i / n)) for i in range(n + 1)] + [(half, 0.0)]


def shutter(half, height, slot="Oak"):
    """널 덧문을 닫은 홍예창. 벽면의 자리고 밑의 가운데가 원점이다."""
    path = arch(half, height - half, half)
    points = [(x, y, 0.03) for x, y in path] + [(0, height * 0.45, 0.03)]
    last = len(path)
    uv = [((0.425 + 0.33 * (x + half) / (2 * half)), 0.91 - 0.43 * y / height) for x, y, _ in points]
    out = [quads(points, [(last, i + 1, i) for i in range(last - 1)] + [(last, 0, last - 1)], "BigDoor", uv)]
    out.append(sweep(path, 0.13, 0.11, slot))
    out.append(beam((-half - 0.22, -0.05, 0.05), (half + 0.22, -0.05, 0.05), 0.16, 0.14, slot))
    for y in (0.22, 0.62):
        out.append(block(2 * half - 0.04, 0.07, 0.03, "Iron").move(0, height * y, 0.05))
    return join(out)


def gate(w, h):
    """돌 홍예를 두른 큰 문(건물에 붙는 앞면)."""
    return GATE.scale(w / 3.1, h / 3.1, 1)


def cross_beams(depth, eave, ridge):
    """박공벽의 겉에 댄 들보: 도리, 가운데 기둥, 비스듬한 두 가새."""
    tilt = (ridge - eave - EAVE) / (depth / 2)
    top = lambda x: ridge - abs(x) * tilt - 0.2
    mid = eave + (ridge - eave) * 0.45
    x = (ridge - 0.2 - mid) / tilt
    out = [beam((-depth / 2, eave, 0.0), (depth / 2, eave, 0.0), 0.14, 0.24), beam((-x, mid, 0.0), (x, mid, 0.0), 0.12, 0.2),
           beam((0, eave, 0.0), (0, top(0), 0.0), 0.2, 0.12, up=(0, 0, 1))]
    for s in (-1, 1):
        a = depth * 0.27
        out.append(beam((s * a, eave, 0.0), (s * a, min(top(a), mid), 0.0), 0.16, 0.12, up=(0, 0, 1)))
    return join(out)


def house():
    w, d, eave, ridge, foot, floor = 7.0, 5.5, 4.6, 7.6, 0.34, 2.45
    lower = {0: ["Pair", "Door", "Frame"], 90: ["Frame", "Tall", "Wide"], 180: ["Wide", "Plain", "-Pair"], 270: ["Plain", "-Frame", "Tall"]}
    upper = {0: ["Frame", "Tall", "Wide", "-Frame"], 90: ["Tall", "Frame", "Plain"], 180: ["-Frame", "Pair", "Frame"], 270: ["Frame", "Wide", "Tall"]}
    out = around(w, d, lambda a, n: join([row(lower[a], -n / 2, foot, n, floor - foot), row(upper[a], -n / 2, floor, n, eave - floor)]))
    out += around(w, d, lambda a, n: plinth(n + 0.12, foot + 0.02))
    out += corners(w, d, foot - 0.05, eave) + band(w, d, floor) + band(w, d, foot + 0.05, 0.16) + band(w, d, eave - 0.06, 0.2)
    for a in (90, 270):
        m, wide = WALLS["Gable"]
        out.append(side(under(m.scale(5.7 / wide, 3.12 / 2.6, 1).move(0, eave, 0), d, eave, ridge), a, w / 2))
        out.append(side(beam((-d / 2, eave + 0.02, 0.02), (d / 2, eave + 0.02, 0.02), 0.12, 0.2), a, w / 2))
    # 문 앞의 돌 디딤
    out.append(side(fit(FOOTING.scale(0.42, 0.2, 1.2), "Stone", (0.1, 0.1, 0.5, 0.3)).move(0.52, 0, 0.3), 0, d / 2))
    roof = gable("Slate", w, d, eave, ridge, holes=(((-2.75, 1.15, 0.62), (2.95, 3.0, 0.42)), ((-2.7, 3.4, 0.55),)))
    out = join([refine(settle(join(out), ridge), 0.85), settle(roof, ridge)])
    return weather(join([out] + neglect(w, d, ((90, -1.2, 2.6, 5.2), (0, 2.6, 1.6, 3.0), (180, -1.6, 3.0, 4.2)), ((0, -0.2, 1.3),))), eave, seed=100)


def barn():
    w, d, eave, ridge, foot = 9.0, 6.0, 3.4, 6.4, 0.4
    plank = (1.62, 2.38, 0.25, 1.75)  # 돌쩌귀가 없는 널만 있는 데

    def wall(a, n):
        parts = []
        if a in (0, 180):  # 가운데에 큰 문
            parts += [panel("BigDoor", -1.95, 0.05, 3.9, 2.75), row(["Frame"], -4.5, foot, 2.55, eave - foot), row(["-Frame"], 1.95, foot, 2.55, eave - foot)]
            parts += [panel("BigDoor", -1.95 + 0.78 * k, 2.8, 0.78, eave - 2.8, (plank[0], plank[1], 1.0, 1.55), k % 2 == 1) for k in range(5)]
            parts += [beam((-1.95, 0, 0.02), (-1.95, eave, 0.02), 0.22, 0.16, up=(0, 0, 1)), beam((1.95, 0, 0.02), (1.95, eave, 0.02), 0.22, 0.16, up=(0, 0, 1)), beam((-2.1, 2.82, 0.03), (2.1, 2.82, 0.03), 0.16, 0.2)]
            parts += [plinth(2.6, foot).move(s * 3.25, 0, 0) for s in (-1, 1)]
        else:
            many = 8
            gaps = ((-2.3, -2.1, foot, 1.9), (1.2, 1.37, 1.75, eave)) if a == 90 else ((-0.6, -0.42, 1.9, eave), (0.55, 0.77, foot, 1.5), (2.1, 2.27, 1.4, eave))
            parts.append(lost(join([planks(-3 + 0.75 * k, foot + 1.42 * j, 0.75, 1.42 + (j == 1) * 0.2) for k in range(many) for j in range(2)]), gaps))
            parts += [quads([(x0 - 0.45, y0 - 0.2, -0.16), (x1 + 0.45, y0 - 0.2, -0.16), (x1 + 0.45, y1 + 0.2, -0.16), (x0 - 0.45, y1 + 0.2, -0.16)], [(0, 1, 2, 3)], "Dark", [(0, 0), (0.3, 0), (0.3, 1), (0, 1)]).tint(0.04) for x0, x1, y0, y1 in gaps]
            parts += [plinth(n + 0.1, foot), beam((-3, foot + 1.42, 0.02), (3, foot + 1.42, 0.02), 0.1, 0.16)]
            tops = join([planks(-3 + 0.75 * k, eave + 1.5 * j, 0.75, 1.5) for k in range(many) for j in range(2)])
            parts += [under(tops, d, eave, ridge), cross_beams(d, eave, ridge)]
            if a == 90:  # 건초를 들이는 다락문
                parts.append(panel("BigDoor", -0.5, eave + 0.2, 1.0, 1.2, plank).move(0, 0, 0.1))
                parts += [beam((x, eave + 0.1, 0.1), (x, eave + 1.5, 0.1), 0.12, 0.1, up=(0, 0, 1)) for x in (-0.54, 0.54)]
                parts += [block(0.9, 0.07, 0.03, "Iron").move(0, y, 0.15) for y in (eave + 0.45, eave + 1.15)]
                parts.append(beam((0, ridge - 0.45, -0.2), (0, ridge - 0.4, 0.95), 0.16, 0.18))
        return join(parts)

    out = around(w, d, wall) + corners(w, d, foot - 0.1, eave, 0.28) + band(w, d, eave - 0.07, 0.2)
    out += [side(beam((-1.7, 1.0, 0.16), (1.5, 1.75, 0.16), 0.045, 0.2), a, d / 2) for a in (0, 180)] + [side(beam((-1.5, 1.95, 0.20), (1.75, 1.35, 0.20), 0.04, 0.17, "Dark"), 0, d / 2)]
    roof = gable("Tile", w, d, eave, ridge, holes=(((3.55, 1.4, 0.75), (-3.9, 3.2, 0.5)), ((3.6, 3.6, 0.65),)))
    out = join([refine(settle(join(out), ridge), 0.85), settle(roof, ridge)])
    return weather(join([out] + neglect(w, d, ((0, 3.4, 1.8, 3.0), (270, 1.0, 2.4, 3.6), (180, -3.3, 2.0, 2.8)), ((0, -2.1, 2.1), (180, -2.1, 2.1)))), eave, seed=200)


def cottage():
    w, d, eave, ridge, foot = 6.0, 5.0, 2.6, 5.2, 0.4
    walls = {0: ["Tall", "Door", "Pair"], 90: ["Frame", "Plain", "Tall"], 180: ["Wide", "Frame", "Plain"], 270: ["Pair", "-Frame"]}
    out = around(w, d, lambda a, n: join([row(walls[a], -n / 2, foot, n, eave - foot), plinth(n + 0.12, foot + 0.02)]))
    out += corners(w, d, foot - 0.05, eave) + band(w, d, eave - 0.07, 0.2) + band(w, d, foot + 0.05, 0.15)
    for a in (90, 270):
        m, wide = WALLS["Gable"]
        out.append(side(under(m.scale(5.2 / wide * (1 if a == 90 else -1), 2.75 / 2.6, 1).move(0, eave, 0), d, eave, ridge), a, w / 2))
        out.append(side(beam((-d / 2, eave + 0.02, 0.02), (d / 2, eave + 0.02, 0.02), 0.12, 0.2), a, w / 2))
    out.append(side(fit(FOOTING.scale(0.42, 0.25, 1.2), "Stone", (0.1, 0.4, 0.5, 0.6)).move(-0.96, 0, 0.3), 0, d / 2))
    # 돌 굴뚝
    stack = [FOOTING.scale(0.30, 0.55, 1.35).spin(90 * (k % 2)).move(1.7, 3.2 + 0.52 * k, -0.95) for k in range(5)]
    # 앞의 왼쪽 모퉁이가 무너졌다: 벽과 기둥과 지붕의 끝을 들쭉날쭉 도려낸다
    x0, z0 = -w / 2, d / 2
    roof = gable("Slate", w, d, eave, ridge, holes=(((-2.95, 3.35, 1.02),), ((-2.55, 1.3, 0.5),)))
    walls = settle(join(out), ridge)
    near = np.hypot(walls.p[..., 0] - x0, walls.p[..., 2] - z0).min(1) < 2.2
    edge = np.hypot(roof.p[..., 0] - x0, roof.p[..., 2] - z0).min(1) < 1.8
    out = join([refine(walls[~near], 0.85), refine(refine(walls[near], 0.4), 0.2), refine(settle(roof[edge], ridge), 0.2), settle(roof[~edge], ridge)])
    middle = out.p.mean(1)
    x, y, z = middle.T
    gap = lambda x, y, z: 0.12 + 0.60 * y + 0.22 * noise((x - z) * 2.3 + 40, y * 2.3, 61)
    slates = np.isin(out.m, [SLOTS.index("Slate"), SLOTS.index("Dark")]) & (y > 2.0)
    out = out[(np.hypot(x - x0, z - z0) > gap(x, y, z)) | slates]
    # 속: 막돌 안벽과 흙바닥
    a, b = w / 2 - 0.24, d / 2 - 0.24
    inner = quads([(-a, 0.03, -b), (a, 0.03, -b), (a, 0.03, b), (-a, 0.03, b), (-a, eave, -b), (a, eave, -b), (a, eave, b), (-a, eave, b)], [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (3, 2, 1, 0)], "Rubble", [(0, 0)] * 8)
    inner.u = np.stack([(inner.p[..., 0] + inner.p[..., 2]) / 3.3, np.where(np.abs(inner.n[..., 1]) > 0.5, inner.p[..., 0], -inner.p[..., 1]) / 3.3], 2)
    inner = refine(inner, 0.25)
    middle = inner.p.mean(1)
    inner = inner[(np.hypot(middle[:, 0] - x0, middle[:, 2] - z0) > gap(*middle.T)) | (middle[:, 1] < 0.1)].tint(0.42, 0.40, 0.37)
    rim = []
    for along in (0, 1):  # 끊긴 벽의 두께를 막돌로 메운다
        for y in np.arange(0.12, eave - 0.05, 0.15):
            for deep in (0.03, 0.17):
                r = gap(np.array(x0), np.array(y), np.array(z0)) + rng.uniform(0.0, 0.16)
                at = (x0 + r, y, z0 - deep) if along else (x0 + deep, y, z0 - r)
                rim.append(chunk(rng.uniform(0.2, 0.34), 0.17, 0.2).spin(90 * (1 - along) + rng.uniform(-14, 14)).move(*at))
    fallen = heap(75, 1.15, 0.62).move(x0 + 0.25, 0, z0 - 0.15)
    planks = [beam((x0 + 0.9, 0.10, z0 + 0.35), (x0 + 0.15, 1.7, z0 - 1.0), 0.16, 0.18), beam((x0 - 0.45, 0.12, z0 - 1.1), (x0 + 1.35, 0.62, z0 - 0.2), 0.14, 0.16), beam((x0 + 0.1, 0.2, z0 + 0.5), (x0 + 1.2, 0.95, z0 - 0.9), 0.05, 0.2, "Dark")]
    tiles = [tumble(stray("Slate")).move(x0 + rng.uniform(-0.6, 1.2), rng.uniform(0.08, 0.5), z0 + rng.uniform(-1.1, 0.55)) for k in range(18)]
    out = weather(join([out] + rim + [fallen] + planks + tiles + neglect(w, d, ((90, 0.6, 2.2, 2.6), (180, 1.2, 2.4, 2.9)), ((0, -3.2, -0.3),))), eave, seed=300)
    return join([out, inner, weather(refine(join(stack), 0.4), seed=310, damp=0)])


def stable():
    w, d, eave, ridge = 10.0, 4.0, 2.6, 4.4

    def wall(a, n):
        if a == 0:
            return None
        count = round(n / 0.8)
        whole = join([planks(-n / 2 + n / count * k, 0.3, n / count, eave - 0.3) for k in range(count)])
        gaps = {90: ((-1.1, -0.92, 0.3, 1.5),), 180: ((-3.75, -3.55, 0.3, 2.6), (-0.9, -0.73, 1.4, 2.6), (3.95, 4.12, 0.3, 1.4)), 270: ((0.7, 0.87, 1.4, 2.6),)}[a]
        parts = [lost(whole, gaps)]
        parts += [plinth(n + 0.1, 0.34), beam((-n / 2, 1.45, 0.03), (n / 2, 1.45, 0.03), 0.09, 0.16)]
        tops = [] if a == 180 else [under(join([planks(-n / 2 + n / count * k, eave, n / count, 1.9) for k in range(count)]), d, eave, ridge)]
        # 앞이 트여 안쪽도 보인다. 같은 널을 돌려 안벽으로 세운다
        inside = join(parts[:1] + tops).spin(180).move(0, 0, -0.12)
        return join(parts + tops + [inside] + ([cross_beams(d, eave, ridge)] if tops else []))

    out = around(w, d, wall) + corners(w, d, 0, eave, 0.26)
    z = d / 2 - 0.09
    out += [beam((-w / 2, eave - 0.1, z), (w / 2, eave - 0.1, z), 0.2, 0.24, detail=1), beam((-w / 2, eave - 0.1, -z), (w / 2, eave - 0.1, -z), 0.18, 0.2)]
    for x in (-2.5, 0, 2.5):
        out.append(beam((x, 0, z), (x, eave, z), 0.24, 0.24, up=(0, 0, 1), detail=1))
        out.append(beam((x, eave - 0.05, -z), (x, eave - 0.05, z), 0.16, 0.2))
    for x, s in ((-4.8, 1), (-2.5, -1), (-2.5, 1), (0, -1), (0, 1), (2.5, -1), (2.5, 1), (4.8, -1)):
        out.append(beam((x, eave - 0.95, z), (x + s * 0.75, eave - 0.12, z), 0.12, 0.14))
    for x in (-2.5, 2.5):  # 칸막이
        out += [beam((x, y, -z), (x, y + 0.03, 0.4), 0.06, 0.24, "Dark") for y in (0.45, 0.8, 1.15)]
        out.append(beam((x, 0, 0.4), (x, 1.4, 0.4), 0.16, 0.16, up=(0, 0, 1)))
    roof = gable("Tile", w, d, eave, ridge, holes=(((-4.2, 1.2, 0.62),), ((-3.9, 1.7, 0.8), (4.3, 2.2, 0.45))), lined=False)
    # 한쪽 칸에 쏟아진 지붕
    fallen = [beam((3.2, 0.1, 1.2), (4.4, 2.2, -1.0), 0.13, 0.15), beam((4.5, 0.08, 1.5), (3.5, 1.2, -0.8), 0.1, 0.12, "Dark")] + [tumble(stray("Tile")).move(rng.uniform(2.9, 4.6), rng.uniform(0.05, 0.25), rng.uniform(-1.2, 1.3)) for k in range(20)]
    out = join([refine(settle(join(out), ridge), 0.85), settle(roof, ridge)])
    return weather(join([out] + fallen + neglect(w, d, ((180, 2.4, 3.2, 2.5), (90, 0.2, 1.8, 2.4)), ((0, -4.4, -2.9), (0, -0.4, 1.0)))), eave, seed=400)


def church():
    # 용마루가 z를 따라 가므로 x를 따라 지어 마지막에 돌린다
    w, d, eave, ridge, foot = 15.0, 7.0, 5.0, 10.0, 0.6
    high = (eave - foot) / 2

    def wall(a, n):
        parts = [plinth(n + 0.16, foot + 0.04, (-1.45, 1.45) if a == 90 else None).scale(1, 1, 1.15)]
        if a in (0, 180):
            low = ["Plain", "Frame", "-Plain", "Frame", "Plain", "-Frame", "Plain"]
            parts += [row(low, -n / 2, foot, n, high), row([m.lstrip("-") if m[0] == "-" else "-" + m for m in low[1:] + low[:1]], -n / 2, foot + high, n, high)]
            for x in (-5.3, -1.77, 1.77, 5.3):
                parts.append(shutter(0.5, 2.9).move(x, 1.35, 0.02))
            for x in (-3.54, 0, 3.54):  # 버팀벽
                parts += [PIER.scale(0.21, 0.95 + 0.1 * (3 - k), 1.55 - 0.26 * k).move(x, 0.88 * k, 0.12) for k in range(4)]
        else:
            parts += [row(["Plain", "Frame", "Frame", "-Plain"], -n / 2, foot, n, high), row(["Frame", "Plain", "-Plain", "-Frame"], -n / 2, foot + high, n, high)]
            tops = join([row(["Plain", "Frame", "Frame", "-Plain"], -n / 2, eave, n, 2.4), row(["Plain", "-Frame", "Frame", "Plain"], -n / 2, eave + 2.4, n, 2.6)])
            parts += [under(tops, d, eave, ridge), cross_beams(d, eave, ridge)]
            if a == 90:
                parts += [gate(3.1, 3.5).move(0, 0.02, 0.12), shutter(0.62, 2.1).move(0, eave + 0.3, 0.09)]
            else:
                parts += [shutter(0.55, 2.7).move(x, 1.5, 0.02) for x in (-1.6, 1.6)]
        return join(parts)

    out = around(w, d, wall) + corners(w, d, foot - 0.1, eave, 0.32) + band(w, d, foot + high, 0.18) + band(w, d, eave - 0.08, 0.24)
    out += [side(beam((-1.25, 1.15, 0.30), (1.3, 1.5, 0.30), 0.05, 0.22), 90, w / 2), side(beam((-1.3, 2.05, 0.30), (1.2, 1.8, 0.30), 0.045, 0.2, "Dark"), 90, w / 2)]
    roof = gable("Slate", w, d, eave, ridge, 0.5, 0.42, holes=(((-6.1, 1.6, 0.95), (5.9, 4.4, 0.6)), ((-6.2, 5.1, 0.65), (6.0, 4.6, 0.7))), sag=0.045)
    out = join([refine(settle(join(out), ridge), 0.85), settle(roof, ridge)])
    return weather(join([out] + neglect(w, d, ((0, -4.4, 2.6, 4.6), (90, 2.5, 1.8, 6.0), (180, 0.9, 3.2, 4.4), (180, 6.4, 1.8, 3.0)), ((90, -1.7, 1.7),))), eave, seed=500).spin(-90)


def plaster(w, h):
    """회반죽 벽 한 장. 그림은 2.6m마다 되풀이된다."""
    s = rng.random(2)
    points = [(-w / 2, 0, 0), (w / 2, 0, 0), (w / 2, h, 0), (-w / 2, h, 0)]
    return quads(points, [(0, 1, 2, 3)], "Plaster", [(x / 2.6 + s[0], -y / 2.6 + s[1]) for x, y, _ in points])


def tower():
    w, floor, eave, top, foot = 4.4, 17.0, 20.5, 25.0, 1.0
    n = 8
    high = (floor - foot) / n
    out = []
    for a in (0, 90, 180, 270):
        door = (-0.95, 0.95) if a == 0 else None
        parts = [plinth(w + 0.2, foot * 0.55, door).scale(1, 1, 1.25), plinth(w + 0.12, foot * 0.55, door).move(0, foot * 0.5, 0)]
        for k in range(n):
            y = foot + high * k
            pool = [["Plain", "Frame"], ["Frame", "-Plain"], ["-Frame", "Plain"]]
            if k not in (1, 3, 6):  # 홍예창이 없는 층
                pool = [["Wide", "Plain"], ["Tall", "Frame", "Tall"], ["Plain", "-Wide"], ["Tall", "Plain", "-Frame"], ["Frame", "Wide"]]
            names = pool[(k * 2 + a // 90 * 3) % len(pool)]
            parts.append(row(names, -w / 2, y, w, high))
            if k in (3, 6) or (k == 1 and a != 0):
                parts.append(shutter(0.34, 1.35).move((-1) ** (k + a // 90) * 1.05, y + 0.3, 0.03))
        parts.append(beam((0, 2.6 if a == 0 else foot, 0), (0, floor, 0), 0.17, 0.1, up=(0, 0, 1)))
        if a == 0:
            parts.append(gate(2.1, 2.7).move(0, 0.02, 0.14))
        # 종루의 홍예 벽: 기둥 둘과 홍예 위의 삼각
        path = arch(1.5, 1.75, 1.15, 16)
        h = eave - floor
        for z, flip in ((0, 1), (-0.36, -1)):
            points = [(x, y, z) for x, y in path] + [(x, h, z) for x, _ in path] + [(-w / 2, 0, z), (-w / 2, h, z), (w / 2, 0, z), (w / 2, h, z)]
            c = len(path)
            faces = [(i, i + 1, c + i + 1, c + i) for i in range(1, c - 2)] + [(2 * c, 0, c, 2 * c + 1), (c - 1, 2 * c + 2, 2 * c + 3, 2 * c - 1)]
            parts.append(quads(points, [f[::flip] for f in faces], "Plaster", [(x / 2.6, -y / 2.6) for x, y, _ in points]))
        lip = quads([(x, y, z) for x, y in path for z in (0, -0.36)], [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(len(path) - 1)], "Plaster", [(0.45 + z / 2.6, 0.2 + i / 9) for i in range(len(path)) for z in (0, 0.36)])
        parts += [smooth(lip, 50), sweep(path, 0.17, 0.06, "Oak").move(0, 0, -0.01)]
        bell = join(parts[-4:]).move(0, floor, 0)
        out.append(side(join(parts[:-4] + [bell]), a, w / 2))
    for y in (foot + 0.05, foot + 2 * high, foot + 4 * high, foot + 6 * high, floor - 0.1, eave - 0.05):
        out += band(w, w, y, 0.22)
    out += corners(w, w, foot - 0.1, floor, 0.32) + corners(w, w, floor, eave, 0.32)
    # 종루의 널바닥. 윗면이 꼭 floor다
    for k in range(10):
        x = -2.2 + 0.44 * (k + 0.5)
        out.append(beam((x, floor - 0.05, -2.18), (x, floor - 0.05, 2.18), 0.435, 0.1, "Oak"))
    out.append(wood(quads([(-2.2, floor - 0.07, 2.2), (2.2, floor - 0.07, 2.2), (2.2, floor - 0.07, -2.2), (-2.2, floor - 0.07, -2.2)], [(0, 1, 2, 3)]), "Dark", "x"))
    # 종을 매달 들보
    out += [beam((-2.1, eave - 0.35, 0), (2.1, eave - 0.35, 0), 0.24, 0.26, detail=1)]
    # 네 비탈의 뾰족지붕
    run, rise = w / 2 + 0.38, top - eave
    long = math.hypot(run, rise)
    out.append(quads([(-run, eave, -run), (run, eave, -run), (run, eave, run), (-run, eave, run)], [(0, 1, 2, 3)], "Dark", [(0, 0), (5, 0), (5, 5), (0, 5)]))
    for a in (0, 90, 180, 270):
        s = join([slope("Slate", 2 * run, long, worn=0.30), wood(quads([(-run, -0.05, 0), (-run, -0.05, long), (run, -0.05, long), (run, -0.05, 0)], [(0, 1, 2, 3)]), "Dark", "x").tint(0.6)])
        for k in (-1, 1):
            s = s.clip((k * long, 0, -run), 0)
        out.append(s.turn(fall(rise, run)).move(0, top, 0).spin(a))
        out += [tuft(9, rng.uniform(0.2, 0.4), 0.12).move(rng.uniform(-run, run) * 0.8, eave + 0.05, run - 0.05).spin(a), ]
        out.append(beam((run + 0.02, eave - 0.05, run + 0.02), (0.02, top + 0.03, 0.02), 0.16, 0.12, "Dark", (1, 0, 1)).spin(a))
        out.append(side(beam((-run, eave - 0.03, 0), (run, eave - 0.03, 0), 0.08, 0.16, "Dark"), a, run))
    out.append(beam((0, top - 0.3, 0), (0.09, top + 0.5, 0.03), 0.12, 0.12, "Dark"))
    out += [side(beam((-0.95, 1.0, 0.33), (0.9, 1.3, 0.33), 0.05, 0.2), 0, w / 2), side(beam((-0.9, 1.75, 0.33), (0.95, 1.55, 0.33), 0.045, 0.18, "Dark"), 0, w / 2)]
    out = weather(refine(join(out), 1.3), floor, damp=1.8, seed=600)
    high = out.p[..., 1] > floor  # 종루의 벽은 지붕의 처마 밑에서 따로 얼룩진다
    out.c[high] *= (0.60 + 0.40 * ease(0.15, 1.6, eave - out.p[high][:, 1]))[:, None]
    grown = neglect(w, w, ((0, 1.55, 1.2, 5.5), (90, 0.4, 2.6, 9.0), (180, -0.8, 2.0, 6.5), (270, 1.0, 1.8, 11.5)), ((0, -1.2, 1.2),))
    # 종루는 무너져 내리고 귀기둥의 밑동만 남았다. 벽과 지붕이 있으면 카메라가 그 속을 지난다
    stubs = [beam((x * 2.05, floor, z * 2.05), (x * 2.05 + lean, floor + tall, z * 2.05 - lean), 0.3, 0.3) for x, z, tall, lean in ((-1, -1, 1.25, 0.05), (1, -1, 0.45, 0.0), (-1, 1, 0.35, 0.02), (1, 1, 0.8, -0.04))]
    return join([join([out, weather(join(grown), seed=610, damp=0.4)]).clip((0, 1, 0), floor + 0.15), weather(join(stubs), seed=611, damp=0.4)])


FLUSH = False  # 벽을 타는 집은 면이 반듯해야 해서 덧문을 떼지 않는다


def wall_house():
    global FLUSH
    FLUSH = True
    w, h, t, foot = 5.0, 9.0, 1.0, 0.5
    high = (h - 0.12 - foot) / 4
    faces = {0: (["Frame", "Tall", "Plain"], ["Plain", "-Frame", "Tall"], ["-Frame", "Wide"], ["Tall", "Plain", "Frame"]), 180: (["Wide", "Frame"], ["Tall", "-Frame", "Plain"], ["Plain", "Frame", "Tall"], ["-Frame", "Plain"])}
    out = []
    for a, rows in faces.items():
        parts = [plinth(w + 0.06, foot + 0.04).scale(1, 1, 0.62)] + [row(names, -w / 2, foot + high * k, w, high) for k, names in enumerate(rows)]
        for k in range(1, 8):  # 디딜 들보 끝. 벽에서 12cm를 넘지 않는다
            for x in (-1.75, -0.35, 1.05) if k % 2 else (-1.05, 0.35, 1.75):
                parts.append(block(0.2, 0.17, 0.2, "Dark").move(x + 0.05 * (k % 3), 1.2 * k - 0.085, 0.02))
        out.append(side(join(parts), a, t / 2))
    for a in (90, 270):
        parts = [plinth(t, foot + 0.04).scale(1, 1, 0.62)] + [panel("Plain", -t / 2, foot + high * k, t, high, (0.5, 1.4, 0, 2), k % 2 == 1) for k in range(4)]
        out.append(side(join(parts), a, w / 2))
    for k in range(1, 4):
        out += band(w, t, foot + high * k, 0.16)
    out += corners(w, t, foot - 0.1, h - 0.1, 0.24)
    out += [beam((-w / 2 - 0.05, h - 0.06, z), (w / 2 + 0.05, h - 0.06, z), 0.37, 0.12) for z in (-0.36, 0, 0.36)]
    FLUSH = False
    return weather(refine(join(out), 0.6), h - 0.1, seed=700)


# --- 비계와 널길 ----------------------------------------------------------------

ROAD, STEP = 16.5, math.radians(4.5)


def tread(half, count, over):
    """둥근 길의 9도짜리 한 토막. 헌 널이 길을 가로질러 부챗살로 놓인다. 윗면은 y = 0이다."""
    out = []
    for k in range(count):
        a, b = -half - rng.uniform(0, over), half + rng.uniform(0, over)
        m = wood(BEAMS[1].scale(1 / count * 2 - 0.012, b - a, 0.10), "Oak" if k % 4 != 2 else "Dark", "y")
        # 널의 폭을 길의 부챗살에 맞춘다
        x, y, z = np.moveaxis(m.p, 2, 0)
        along = y + a
        middle = -1 + (2 * k + 1) / count
        p = np.stack([(middle + x) * (ROAD + along) * math.tan(STEP), z - 0.055 - rng.uniform(0, 0.006), along], 2)
        out.append(smooth(Mesh(p[:, ::-1], m.n, m.u[:, ::-1], m.m), 50))
        for z in (-half * 0.62, half * 0.62):  # 널못
            for s in (-0.3, 0.3):
                out.append(block(0.035, 0.012, 0.035, "Iron").move((middle + s / count) * (ROAD + z) * math.tan(STEP), -0.002, z))
    for z in (-half * 0.62, half * 0.62):
        long = (ROAD + z) * math.tan(STEP) + 0.1
        out.append(log((-long, -0.215, z), (long, -0.215, z), 0.11))
    return out


def log(a, b, r, slot="Dark", detail=1):
    """울퉁불퉁한 통나무. 울타리 기둥의 스캔을 늘인다."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    long = np.linalg.norm(b - a)
    m = LOGS[detail].scale(r * 2, long, r * 2).spin(rng.uniform(0, 360))
    return wood(m, slot, "y").turn(basis(b - a, (0, 0, 1)), a)


def twist(path, r, turns=9.0, sides=6):
    """꼰 밧줄. 단면이 세 가닥으로 볼록하고 길을 따라 돈다."""
    path = np.asarray(path, float)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    ahead = np.gradient(path, axis=0)
    points, uv, faces = [], [], []
    for i, (p, d) in enumerate(zip(path, ahead)):
        frame = basis(d, (0.01, 1, 0.02))
        for j in range(sides + 1):
            q = TAU * j / sides
            k = r * (1 + 0.16 * math.cos(3 * (q + run[i] * turns)))
            points.append(p + frame[:, 0] * math.cos(q) * k + frame[:, 2] * math.sin(q) * k)
            uv.append((0.2 + 0.14 * j / sides, run[i] * 0.6))
    for i in range(len(path) - 1):
        for j in range(sides):
            a = i * (sides + 1) + j
            faces.append((a, a + sides + 1, a + sides + 2, a + 1))
    m = smooth(quads(points, faces, "Bark", uv), 80)
    out = np.einsum("ij,ij->i", m.p.mean(1) - np.array([path[np.argmin(np.linalg.norm(path - c, axis=1))] for c in m.p.mean(1)]), m.n[:, 0])
    return m if np.median(out) > 0 else Mesh(m.p[:, ::-1], -m.n[:, ::-1], m.u[:, ::-1], m.m)


def deck():
    return join(tread(2.4, 8, 0.16) + [log((0.05, -0.40, -2.75), (-0.04, -0.40, 2.85), 0.13, "Oak")])


def narrow():
    out = tread(1.12, 8, 0.08)
    for z in (-1.05, 1.05):
        long = (ROAD + z) * math.tan(STEP) + 0.02
        out.append(twist([(x, 0.03 + 0.012 * math.cos(x * 5), z) for x in np.linspace(-long, long, 25)], 0.05))
    return join(out)


def bucket():
    out = [beam((-1.3 + 0.26 * (k + 0.5), -0.06, -1.3), (-1.3 + 0.26 * (k + 0.5), -0.06, 1.3), 0.255, 0.12, "Oak" if k % 3 else "Dark", detail=1) for k in range(10)]
    out += [beam((-1.3, -0.2, z), (1.3, -0.2, z), 0.2, 0.17, "Dark", detail=1) for z in (-0.95, 0, 0.95)]
    for z in (-1.0, 1.0):  # 쇠띠와 쇠못
        out.append(block(2.64, 0.016, 0.11, "Iron").move(0, 0.0, z))
        out += [block(0.02, 0.32, 0.11, "Iron").move(x, -0.15, z) for x in (-1.315, 1.315)]
        out += [block(0.045, 0.03, 0.045, "Iron").move(-1.17 + 0.26 * k, 0.008, z) for k in range(10)]
    for x in (-1.2, 1.2):  # 밧줄을 거는 고리
        for z in (-1.2, 1.2):
            ring = [(0.10 * math.cos(q), 0.10 * math.sin(q)) for q in np.linspace(0, TAU, 13)[:-1]]
            out.append(sweep(ring, 0.03, 0.03, "Iron", True).move(x, 0.10, z))
    return join(out)


def plate():
    disc = join([beam((-1.1 + 0.275 * (k + 0.5), 0.05, -1.12), (-1.1 + 0.275 * (k + 0.5), 0.05, 1.12), 0.272, 0.1, "Dark" if k % 3 == 1 else "Oak", detail=1) for k in range(8)])
    for k in range(24):
        q = TAU * k / 24
        disc = disc.clip((math.cos(q), 0, math.sin(q)), 1.04)
    ring = [(1.04 * math.cos(q), 1.04 * math.sin(q)) for q in np.linspace(0, TAU, 49)[:-1]]
    rim = sweep([(x, y) for x, y in ring][::-1], 0.06, 0.12, "Iron", True).spin(-90, "x")
    bars = [block(1.74, 0.02, 0.12, "Iron").move(0, 0.103, z) for z in (-0.55, 0.55)]
    return join([disc, rim] + bars).foot()


def rope(path, r, closed=False):
    """세 가닥을 꼰 밧줄. 꼭짓점이 가닥을 따라 돌아 골이 또렷하고, `closed`면 이음매 없이 맞물린다."""
    path = np.asarray([*path, path[0]] if closed else path, float)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    count = max(6, round(run[-1] / r * 0.65))
    at = np.linspace(0, run[-1], count + 1)
    path = np.stack([np.interp(at, run, path[:, k]) for k in range(3)], 1)
    ahead = np.gradient(path, axis=0)
    if closed:
        ahead[0] = ahead[-1] = path[1] - path[-2]
    ahead /= np.linalg.norm(ahead, axis=1, keepdims=True)
    side_ = basis(ahead[0], (0.01, 1, 0.02))[:, 0]
    frames = []
    for d in ahead:  # 길을 따라 비틀림 없이 옮긴다
        side_ = side_ - d * (side_ @ d)
        side_ /= np.linalg.norm(side_)
        frames.append((side_, np.cross(d, side_)))
    spin = TAU * run[-1] / (10 * r)
    if closed:
        gap = math.atan2(frames[-1][0] @ frames[0][1], frames[-1][0] @ frames[0][0])
        spin = round((spin + gap) / (TAU / 3)) * TAU / 3 - gap
    strand = ((0, 0.66, 0.36), (0.10, 0.97, 0.92), (0.233, 0.97, 1.0)) if r > 0.035 else ((0, 0.70, 0.45), (0.167, 1.0, 1.0))
    shape = [(TAU * (k / 3 + a), b, c) for k in range(3) for a, b, c in strand]
    shape.append((TAU, *shape[0][1:]))
    points, uv, shades, faces = [], [], [], []
    for i, (p, (u, v)) in enumerate(zip(path, frames)):
        worn = 0.88 + 0.12 * math.sin(at[i] * 5.1 + 1.7 * math.sin(at[i] * 2.3))
        for j, (q, k, c) in enumerate(shape):
            q += spin * i / count
            points.append(p + (u * math.cos(q) + v * math.sin(q)) * r * k)
            uv.append((0.15 + 0.6 * r * TAU * j / (len(shape) - 1), at[i] * 1.1))
            shades.append(np.array((1.0, 1.0, 0.98)) * c * worn)
    n = len(shape)
    for i in range(count):
        faces += [(i * n + j + 1, (i + 1) * n + j + 1, (i + 1) * n + j, i * n + j) for j in range(n - 1)]
    m = quads(points, faces, "Bark", uv)
    tri = np.array([t for f in faces for t in ((f[0], f[1], f[2]), (f[0], f[2], f[3]))])
    m.c = np.array(shades)[tri]
    if not closed:  # 잘린 끝
        for i, face in ((0, (2, 1, 0)), (count, (0, 1, 2))):
            ring = [points[i * n + j] for j in range(n - 1)]
            cap = quads(ring + [path[i]], [tuple((j, (j + 1) % (n - 1), n - 1)[k] for k in face) for j in range(n - 1)], "Bark", [(0.2, 0.2)] * n).tint(0.6)
            m = join([m, cap])
    return smooth(m, 180)


def curve(points, count=40):
    """점들을 지나는 매끈한 길."""
    p = np.array(points, float)
    p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    t = np.linspace(0, len(points) - 1 - 1e-6, count)
    i, f = t.astype(int), (t % 1)[:, None]
    a, b, c, d = p[i], p[i + 1], p[i + 2], p[i + 3]
    return b + 0.5 * f * (c - a + f * (2 * a - 5 * b + 4 * c - d + f * (3 * (b - c) + d - a)))


def girdle(x, y, corner=0.5):
    """모가 둥근 네모를 한 바퀴 도는 길의 (x, y). `corner`가 작을수록 모나다."""
    q = np.linspace(0, TAU, 49)[:-1]
    return [(x * np.sign(c) * abs(c) ** corner, y * np.sign(s) * abs(s) ** corner) for c, s in zip(np.cos(q), np.sin(q))]


def hoop(r, wide=0.03):
    """xy 평면에 선 쇠고리."""
    return sweep([(r * math.cos(q), r * math.sin(q)) for q in np.linspace(0, TAU, 21)[:-1]], wide, wide, "Iron", True).move(0, 0, -wide / 2)


def worn_stone(w, h, d, seed, round_=0.05, dish=0.0, size=0.1):
    """정으로 다듬은 뒤 모서리가 닳은 돌. 윗면은 가운데가 `dish`만큼 팼다."""
    m = refine(fit(block(w, h, d), "Stone", (0, 0, 1, 1)), size)
    half = np.array([w, h, d]) / 2
    x, y, z = np.moveaxis(m.p, 2, 0)
    bite = round_ * (1 + 0.9 * noise(x * 2.3 + y, z * 2.3 - y, seed))[..., None]
    core = np.clip(m.p, bite - half, half - bite)
    out = m.p - core
    p = core + out * np.minimum(1, bite / np.maximum(np.linalg.norm(out, axis=2, keepdims=True), 1e-9))
    rough = 0.016 * noise(x * 6 + 2 * y, z * 6 - 2 * y, seed + 1) + 0.010 * noise(x * 15 - 3 * y, z * 15 + 4 * y, seed + 2)
    p *= 1 - (0.010 + np.abs(rough))[..., None] / np.maximum(half, 0.3)
    top = ease(0.3, 0.95, y / half[1])
    p[..., 1] -= top * (dish * (1 - (x / half[0]) ** 2) * (1 - (z / half[2]) ** 2) + np.abs(rough))
    m = smooth(Mesh(p, m.n, m.u, m.m), 45)
    # 금 간 데와 파인 데가 어둡고, 누런 회벽 그림을 잿빛 돌로 식힌다
    vein = np.abs(noise(x * 1.1 + 0.7 * y, z * 1.1 + 0.9 * y, seed + 3))
    tone = (0.70 + 0.30 * ease(0.0, 0.09, vein)) * (0.92 + 0.16 * noise(x * 3 + y, z * 3 + y, seed + 4))
    m.c = m.c * tone[..., None] * (0.60, 0.66, 0.74)
    return m


def sling():
    """밧줄에 매단 디딤돌. +x가 걷는 쪽이고, 줄은 바깥쪽(+z) 한가운데 위의 고리로 모인다."""
    top, x, z, eye = 0.10, 1.19, 1.49, 0.80
    out = [fit(worn_stone(2.3, 0.14, 2.9, 900, 0.025, 0.03, 0.17), "Plain", (0.27, 0.30, 0.65, 0.83)).move(0, top - 0.064, 0)]
    out += [block(2.5, 0.16, 0.12, "Iron").move(0, 0.08, s * z) for s in (-1, 1)] + [block(0.12, 0.158, 2.88, "Iron").move(s * x, 0.079, 0) for s in (-1, 1)]
    stud = lambda *at: block(0.045, 0.03, 0.045, "Iron").spin(17).move(*at)
    for s in (-0.6, 0.6):  # 돌을 누르는 쇠띠
        out.append(block(0.10, 0.02, 2.9, "Iron").move(s, top + 0.002, 0))
        out += [stud(s, top + 0.02, e) for e in (-1.3, -0.45, 0.45, 1.3)]
    for s in (-1, 1):
        for e in (-1, 1):
            # 귀를 감싼 쇠와 못
            out += [block(0.36, 0.012, 0.13, "Iron").move(s * 1.075, 0.164, e * z), block(0.36, 0.13, 0.012, "Iron").move(s * 1.075, 0.08, e * 1.555), block(0.012, 0.13, 0.36, "Iron").move(s * 1.255, 0.08, e * 1.375)]
            out += [stud(s * 0.95, 0.172, e * z), block(0.04, 0.04, 0.025, "Iron").move(s * 0.95, 0.08, e * 1.565)]
            out.append(hoop(0.10, 0.034).move(s * x, 0.245, e * z))
            for k in range(3):  # 줄을 테에 동여맨 자리
                out.append(rope([(s * x + a, 0.115 + b, e * (z - 0.34 - 0.050 * k) + 0.02 * a) for a, b in girdle(0.082, 0.138, 0.45)], 0.024, True))
        # 고리 밑에서 두 줄을 한데 묶는다
        tie = basis((s * 0.39, 0.18, 0), (0, 0, 1))
        for k in range(4):
            middle = np.array((s * (0.20 + 0.034 * k), eye - 0.128 - 0.016 * k, z + 0.0165))
            out.append(rope([middle + tie[:, 0] * a + tie[:, 2] * b for a, b in girdle(0.054, 0.090, 0.7)], 0.019, True))
    # 먼 귀의 줄은 테를 따라와 가까운 귀의 고리를 지나고, 가까운 귀의 줄과 함께 위의 고리를 꿰어 반대쪽으로 넘어간다
    far = [(x, 0.235, -z - 0.04), (x, 0.205, -z + 0.25), (x, 0.20, 0), (x, 0.205, z - 0.22), (x - 0.02, 0.255, z - 0.02), (x - 0.16, 0.325, z + 0.045), (0.55, 0.525, z + 0.055), (0.16, eye - 0.105, z + 0.055), (0, eye - 0.045, z + 0.055)]
    near = [(x + 0.04, 0.235, z - 0.01), (x - 0.12, 0.27, z - 0.03), (0.55, 0.50, z - 0.02), (0.16, eye - 0.115, z - 0.022), (0, eye - 0.045, z - 0.022)]
    for half in (far, near):
        out.append(rope(curve(half + [(-a, b, c) for a, b, c in half[-2::-1]], 120), 0.036))
    out.append(hoop(0.13, 0.042).spin(75).move(0, eye, z + 0.0165))
    return join(out)


def load():
    """밧줄 그물에 담은 다듬은 돌. 쇠고리의 꼭대기가 1.35다."""
    w, h, d, r = 1.06, 0.88, 0.94, 0.035
    out = [fit(worn_stone(w, h, d, 910, 0.075, 0, 0.14), "Plain", (0.28, 0.34, 0.475, 0.82)).move(0, h / 2 + 0.06, 0)]
    roof = h + 0.06
    for turn, half in ((0, w / 2), (90, d / 2)):
        for off in (-0.22, 0.24):  # 돌 밑을 돌아 고리로 모이는 네 가닥
            a = half + 0.018
            half_path = [(0.035, 1.225, off * 0.10), (0.10, 1.12, off * 0.22), (a - 0.12, roof + 0.045, off * 0.86), (a - 0.03, roof - 0.01, off * 0.95), (a, roof - 0.12, off), (a, 0.5, off * 1.03), (a, 0.17, off), (a - 0.035, 0.07, off), (a - 0.14, 0.036, off)]
            path = [(-px, y, z) for px, y, z in half_path] + half_path[::-1]
            out.append(rope(curve(path, 110) @ rotation(turn).T, r))
    for high, lean in ((0.33, 0.010), (0.66, -0.014)):
        out.append(rope([(x, high + lean * math.sin(3 * x + 2 * z), z) for x, z in girdle(w / 2 + 0.045, d / 2 + 0.045, 0.40)], r * 0.86, True))
    out += [rope([(x, 1.105 + 0.042 * k, z) for x, z in girdle(0.098 - 0.012 * k, 0.098 - 0.012 * k, 1)], 0.022, True) for k in range(3)]
    out.append(hoop(0.085, 0.034).move(0, 1.265, 0))
    return join(out)


def gear():
    """비계공의 연장: 밧줄 두 사리와 발에 차는 쇠발톱 두 벌. 매단 윗가운데가 원점이다."""
    out = [log((-0.35, -0.045, 0), (0.35, -0.04, 0.01), 0.032, "Oak", 1)]
    for x, tilt in ((-0.115, -3), (0.115, 4)):
        for k, high in enumerate((0.262, 0.288, 0.275, 0.250)):  # 위가 오므라든 사리
            wide = 0.115 + 0.012 * (k % 2)
            q = np.linspace(0, TAU, 49)[:-1]
            open_ = 0.30 + 0.70 * ((1 - np.cos(q)) / 2) ** 0.7
            ring = np.stack([wide * np.sin(q) * open_, 0.012 - high * (1 - np.cos(q)), (k - 1.5) * 0.042 * (0.8 + 0.3 * (1 - np.cos(q)))], 1)
            out.append(rope(ring, 0.022, True).spin(tilt, "z").move(x, 0, 0))
        for k in range(3):
            out.append(rope([(a, -0.115 - 0.031 * k, b) for a, b in girdle(0.078 + 0.004 * k, 0.090, 0.6)], 0.016, True).spin(tilt, "z").move(x, 0, 0))
    for x, turn, tilt, z in ((-0.315, -62, 3, -0.01), (-0.275, -84, -2, -0.055), (0.27, -112, -3, -0.005), (0.315, -96, 2, -0.055)):
        # 곧은 정강이쇠가 밑에서 굽어 발을 받치고, 굽은 데 위에 뾰족한 발톱이 박혔다
        shank = curve([(0, -0.105), (0, -0.30), (0, -0.62), (0.012, -0.70), (0.045, -0.745), (0.09, -0.755), (0.125, -0.735)], 14)
        spike = quads([(0, -0.60, -0.012), (0, -0.60, 0.012), (0, -0.655, 0.012), (0, -0.655, -0.012), (-0.028, -0.625, 0.008), (-0.028, -0.625, -0.008), (-0.050, -0.715, 0)], [(0, 1, 4, 5), (1, 2, 4), (0, 5, 3), (4, 2, 6), (2, 3, 6), (3, 5, 6), (5, 4, 6)], "Iron")
        parts = [sweep(shank, 0.012, 0.030, "Iron").move(0, 0, -0.015), block(0.014, 0.016, 0.034, "Iron").spin(-50, "z").move(0.122, -0.731, 0), block(0.018, 0.045, 0.034, "Iron").move(0.006, -0.108, 0), wood(spike, "Iron", "y"), block(0.020, 0.07, 0.036, "Iron").move(0.004, -0.63, 0)]
        for y, droop in ((-0.27, 16), (-0.53, 22)):  # 정강이와 발목에 매는 가죽끈
            strap = sweep(girdle(0.050, 0.036, 0.8)[::3], 0.005, 0.030, "Dark", True).spin(90, "x").move(0.045, 0, 0).spin(-droop, "z")
            parts += [strap.move(-0.006, y, 0), block(0.010, 0.040, 0.040, "Iron").move(-0.012, y - 0.012, 0)]
        parts.append(rope([(0, -0.062 + b, a) for a, b in girdle(0.040, 0.052, 0.9)], 0.008, True))
        out.append(join(parts).spin(tilt, "z").spin(turn).move(x, 0, z))
    return join(out).move(0, -0.034, 0)


def ladder():
    out = [log((x, 0, 0), (x * 0.9, 4, 0), 0.055, "Dark") for x in (-0.28, 0.28)]
    out += [log((-0.33, y, 0.01), (0.33, y + rng.uniform(-0.02, 0.02), 0.01), 0.03, "Oak", 0) for y in np.arange(0.3, 3.95, 0.33)]
    return join(out)


# --- 살림과 나무 ----------------------------------------------------------------

def well(a):
    wall = smooth(a.mesh("S_Old_Stone_Well"), 60, 3500)
    roof = smooth(a.mesh("S_Japanese_Wooden_Well_Roof", 1.21), 50, 5000)
    q = np.linspace(0, TAU, 25)[:-1]
    water = quads([(0.95 * math.cos(t), 0.42, 0.95 * math.sin(t)) for t in q[::-1]] + [(0, 0.42, 0)], [(i, (i + 1) % 24, 24) for i in range(24)], "Yard")
    return join([wall, roof.move(0, -0.02, 0), fit(water, "Yard", (0.80, 0.85, 0.90, 0.95))]).foot()


def hydrangea():
    """꽃송이는 그림의 둥근 송이를 볼록한 접시에, 잎은 휜 세모 부채에 입힌다."""
    heads = ((0.122, 0.165, 0.100), (0.147, 0.437, 0.100), (0.452, 0.855, 0.098))
    leaves = ((0.258, 0.40, 0.386, 0.62), (0.573, 0.40, 0.707, 0.62), (0.781, 0.03, 0.90, 0.20), (0.543, 0.605, 0.647, 0.805), (0.152, 0.73, 0.282, 0.935))
    cell = lambda u, v: (u / 2, v / 2)
    out = []
    for k in range(7):
        q, r = 2.4 * k, 0.08 + 0.062 * k
        size, high = rng.uniform(0.12, 0.165), 0.62 - 0.30 * (r / 0.5) ** 2 + rng.uniform(-0.04, 0.04)
        cu, cv, cr = heads[k % 3]
        points, uv, faces = [(0, 0.75, 0)], [cell(cu, cv)], []
        for ring, (s, y) in enumerate(((0.6, 0.062), (1.0, -0.045))):
            for i in range(9):
                t = TAU * i / 9
                points.append((s * math.cos(t), y / 0.14, s * math.sin(t)))
                uv.append(cell(cu + cr * s * math.cos(t), cv + cr * s * math.sin(t)))
        for i in range(9):
            j = (i + 1) % 9
            faces += [(0, 1 + j, 1 + i), (1 + i, 1 + j, 10 + j, 10 + i)]
        m = quads(np.array(points) * size, faces, "Plants", uv)
        lean = rotation(math.degrees(-q), "y") @ rotation(-r * 80, "z") @ rotation(math.degrees(q), "y")
        out.append(smooth(m, 90).turn(lean, (r * math.cos(q), high, r * math.sin(q))))
        foot = np.array((0.25 * r * math.cos(q), 0, 0.25 * r * math.sin(q)))
        out.append(stick(foot, (r * math.cos(q), high, r * math.sin(q)), 0.008, cell(0.264, 0.2)))
    for k in range(44):
        q, high = 2.4 * k + rng.uniform(-0.3, 0.3), 0.08 + 0.46 * rng.random()
        r, long = 0.05 + 0.24 * rng.random(), rng.uniform(0.20, 0.30)
        u0, v0, u1, v1 = leaves[k % 5]
        points, uv, faces = [], [], []
        for i in range(4):
            t = i / 3
            for s in (-0.5, 0, 0.5):
                points.append((s * long * 0.62, abs(s) * 0.10 * long + (0.28 * t - 0.55 * t * t) * long, t * long))
                uv.append(cell(u0 + (s + 0.5) * (u1 - u0), v1 + (v0 - v1) * t))
        for i in range(3):
            for j in range(2):
                a = 3 * i + j
                faces.append((a, a + 3, a + 4, a + 1))
        m = smooth(quads(points, faces, "Plants", uv), 90).spin(math.degrees(math.pi / 2 - q))
        out.append(m.move(r * math.cos(q), high, r * math.sin(q)))
    return join(out)


def stick(a, b, r, at):
    m = quads([(r * math.cos(TAU * i / 3), y, r * math.sin(TAU * i / 3)) for y in (0, 1) for i in range(3)], [(i, i + 3, (i + 1) % 3 + 3, (i + 1) % 3) for i in range(3)], "Plants", [at] * 6)
    d = np.asarray(b, float) - a
    return m.scale(1, np.linalg.norm(d), 1).turn(basis(d), a)


def lupin(mesh, target):
    """꽃잎은 모두 남기고 줄기와 잎을 키가 큰 것부터 채워 삼각형을 줄인다."""
    flower = mesh.u[..., 1].mean(1) > 0.66 / 2
    label = pieces(mesh)
    size = [np.ptp(mesh.p[label == k].reshape(-1, 3), axis=0)[1] for k in range(label.max() + 1)]
    keep = flower.copy()
    for k in np.argsort(size)[::-1]:
        more = keep | (label == k)
        if more.sum() <= target:
            keep = more
    return mesh[keep]


# --- 땅과 산 --------------------------------------------------------------------

def lane(z):
    """마을을 z로 가로지르는 진창길의 가운데 x. 반폭은 1.6m이고 원점에서 반지름 7m까지는 마당이다."""
    return 2.6 * np.sin(z / 7.5) + 0.9 * np.sin(z / 3.1 + 1.0)


def noise(x, y, seed=0):
    """부드러운 값 잡음, -1..1."""
    table = np.random.default_rng(seed).uniform(-1, 1, (64, 64))
    i, j = np.floor(x).astype(int), np.floor(y).astype(int)
    f, g = x - i, y - j
    f, g = f * f * (3 - 2 * f), g * g * (3 - 2 * g)
    at = lambda a, b: table[a % 64, b % 64]
    return (at(i, j) * (1 - f) + at(i + 1, j) * f) * (1 - g) + (at(i, j + 1) * (1 - f) + at(i + 1, j + 1) * f) * g


def ease(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


JOINT = math.radians(24)  # 온 골짜기의 바위가 함께 갈라진 방향


def hew(x, y, z, bed, seed):
    """바위의 겉이 앞으로 나온 길이. 두께 `bed`의 기운 켜마다 단단함이 다르고, 켜는 두 방향의 절리를 따라 모난 덩이로 쪼개졌다."""
    table = np.random.default_rng(seed).random((64, 64))
    s = (y + 0.13 * x - 0.08 * z) / bed + 0.7 * noise(x / bed / 9, z / bed / 9, seed) + 0.22 * noise(x / bed / 2.2, z / bed / 2.2, seed + 1)
    k = np.floor(s).astype(int)
    f = s - k
    a, b = x * math.cos(JOINT) + z * math.sin(JOINT), z * math.cos(JOINT) - x * math.sin(JOINT)
    i = np.floor(a / bed / 1.9 + 5 * table[k % 64, 0]).astype(int)
    j = np.floor(b / bed / 1.5 + 5 * table[k % 64, 1]).astype(int)
    return bed * (0.55 * table[k % 64, 2] + 0.55 * table[(i * 7 + k * 13) % 64, (j * 11 + k * 5) % 64] - 0.30 * (1 - ease(0, 0.18, f)))


def drape(height, start, reach, spokes, rings, weight=None, dense=900):
    """높이 함수를 고리 × 살의 격자로 뜬다. 고리는 살을 따라 잰 길이로 나누어 낭떠러지에도 점이 고루 놓인다. 닫힌 격자의 x, y, z를 준다."""
    q = TAU * np.arange(spokes) / spokes
    c, s = np.cos(q), np.sin(q)
    r = np.repeat(start + (reach - start) * np.linspace(0, 1, dense)[:, None], spokes, 1)
    y = height(r * c, r * s)
    step = np.hypot(np.diff(r, axis=0), np.diff(y, axis=0))
    if weight is not None:
        step = step * weight(y)[1:]
    run = np.vstack([np.zeros((1, spokes)), np.cumsum(step, 0)])
    run /= run[-1]
    run = sum(np.roll(run, k, 1) for k in range(-4, 5)) / 9  # 이웃한 살의 고리가 어긋나지 않게 한다
    r = np.stack([np.interp(np.linspace(0, 1, rings + 1), run[:, k], r[:, k]) for k in range(spokes)], 1)
    return r * c, height(r * c, r * s), r * s


def carve(x, y, z, beds, target, amount=1.0, angle=26):
    """뜬 땅의 가파른 데를 켜와 절리로 깎고, 평평한 데부터 삼각형을 줄인다."""
    n = np.zeros((*x.shape, 3))
    p = np.stack([x, y, z], 2)
    along = np.gradient(p, axis=0)
    across = (np.roll(p, -1, 1) - np.roll(p, 1, 1)) / 2
    n = np.cross(across, along)
    n *= np.sign(n[..., 1:2] + 1e-12)
    n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-12)
    for _ in range(6):  # 큰 면이 앞뒤로 움직이게 법선을 고른다
        n = (n + np.roll(n, 1, 1) + np.roll(n, -1, 1) + np.concatenate([n[:1], n[:-1]]) + np.concatenate([n[1:], n[-1:]])) / 5
    push = sum(hew(x, y, z, bed, seed) - 0.4 * bed for bed, seed in beds) * amount * ease(0.25, 0.75, np.hypot(n[..., 0], n[..., 2]))
    flat = np.hypot(n[..., 0], n[..., 2]) + 1e-9
    m = grid(x + n[..., 0] / flat * push, y, z + n[..., 2] / flat * push, p[..., [0, 2]], 0 * p, True, "ridge")
    return smooth(m, angle, target)


RIM = 0.80  # 골짜기의 바닥과 산의 발치가 만나는 데의 맨바위


def bare_(m, grass):
    """바위의 정점 색. `grass`는 0..1의 마른 풀이다."""
    m.c = np.stack([0 * grass, 1 - grass, 0 * grass], 2)
    return m


def ground():
    rings, spokes = 84, 144
    r = 44 * (np.arange(rings + 1) / rings) ** 0.95
    q = TAU * np.arange(spokes) / spokes
    x, z = np.outer(r, np.cos(q)), np.outer(r, np.sin(q))
    off = np.abs(x - lane(z))
    lane_near = 1 - ease(1.2, 2.3, off + 0.35 * noise(x * 0.8, z * 0.8, 3))
    yard = 1 - ease(5.8, 7.6, np.hypot(x, z) + 0.7 * noise(x * 0.6 + 9, z * 0.6, 4))
    mud = np.maximum(lane_near, yard)
    far = ease(8, 30, np.hypot(x, z)) * (1 - ease(33, 40, np.hypot(x, z)))
    bump = (0.06 * noise(x * 0.35, z * 0.35, 1) + 0.03 * noise(x * 1.1, z * 1.1, 2)) * (1 - ease(34, 40, np.hypot(x, z)))
    wild = 0.42 * noise(x * 0.11 + 5, z * 0.11, 5) + 0.14 * noise(x * 0.3, z * 0.3, 6)
    rut = -0.07 * np.exp(-((off - 0.7) / 0.2) ** 2) * lane_near * (1 - 0.6 * yard) * (0.7 + 0.3 * noise(x * 0.5, z * 0.5, 8))
    y = bump * (1 - 0.6 * yard) + wild * far * (1 - 0.85 * lane_near) + rut - 0.02 * mud - 0.12 * ease(39, 44, np.hypot(x, z))
    # 쓰지 않은 길: 바퀴 자국 사이와 마당 여기저기에 풀이 돌아왔다
    back = np.maximum((1 - ease(0.15, 0.42, off)) * (1 - yard), ease(0.05, 0.45, noise(x * 0.45 + 3, z * 0.45, 9) + 0.35 * noise(x * 1.3, z * 1.3, 10)))
    mud = mud * (1 - 0.72 * back)
    bare = np.clip(0.5 + 0.28 * noise(x * 0.22, z * 0.22, 11) + 0.18 * noise(x * 0.8, z * 0.8, 12) + 0.35 * ease(34, 44, np.hypot(x, z)), 0, 1)
    bare += (RIM - bare) * ease(33, 39.5, np.hypot(x, z) + 2.5 * noise(x * 0.25, z * 0.25, 13))
    land = grid(x, y, z, np.stack([x, z], 2) / 4, np.stack([mud, bare, 0 * bare], 2), True, "ground")
    # 산에서 굴러와 박힌 돌. 걷는 데(반지름 30)에는 없다
    dice = np.random.default_rng(14)
    stones = []
    for _ in range(90):
        q, r = dice.uniform(0, TAU), 39.5 - 9 * dice.random() ** 1.7
        at, w = np.array((r * math.cos(q), r * math.sin(q))), 0.22 + 1.1 * dice.random() ** 3
        if abs(at[0] - lane(at[1])) > 2.6:
            k = np.argmin(np.hypot(x - at[0], z - at[1]))
            stones.append(slab((w, w * dice.uniform(0.5, 0.8), w * dice.uniform(0.6, 1.0)), int(dice.integers(1 << 30)), 2, 8).spin(dice.uniform(0, 360)).spin(dice.uniform(-25, 25), "x").move(at[0], y.ravel()[k] + 0.06 * w, at[1]))
    stones = smooth(join(stones), 30)
    return join([land, bare_(stones, np.zeros(stones.p.shape[:2]))])


def erode(y, up, base, cell, steps=24, power=0.40, cut=0.045, steep=1.55):
    """물이 깎은 땅. 비탈마다 물이 모이는 넓이를 재어 많이 흐르는 데를 깊이 판다(FastScape의 셈법). `base`는 물이 빠지는 바닥이라 그대로다."""
    n = y.shape[0]
    y = y.copy()
    base = base.ravel()
    steps_ = np.array([(i, j) for i in (-1, 0, 1) for j in (-1, 0, 1) if i or j])
    away = np.hypot(*steps_.T) * cell
    index = np.arange(n * n)
    for _ in range(steps):
        y += up
        wide = np.pad(y, 1, constant_values=9e9)
        drop = np.stack([(y - wide[1 + i:n + 1 + i, 1 + j:n + 1 + j]) / d for (i, j), d in zip(steps_, away)])
        best = drop.argmax(0).ravel()
        to = index + steps_[best, 0] * n + steps_[best, 1]
        sink = (drop.max(0).ravel() <= 0) | base
        to = np.where(sink, index, to)
        order = np.argsort(y.ravel(), kind="stable")
        water, flow, down = np.full(n * n, cell * cell).tolist(), to.tolist(), order.tolist()
        for i in reversed(down):
            if flow[i] != i:
                water[flow[i]] += water[i]
        k = (cut * np.asarray(water) ** power / away[best] * 60).tolist()
        h, reach = y.ravel().tolist(), (away[best] * steep).tolist()
        for i in down:
            j = flow[i]
            if j != i:
                h[i] = min((h[i] + k[i] * h[j]) / (1 + k[i]), h[j] + reach[i])
        y = np.asarray(h).reshape(n, n)
    return y


def ridges(b):
    """산으로 둘러싸인 마을의 땅을 안쪽 반지름 1, 바깥 2.6의 고리로 펴고, 원본의 봉우리에 낭떠러지와 턱과 골을 새긴다."""
    p = b.mesh("Landscape").p.reshape(-1, 3)
    x, z = p[:, 0].round().astype(int), p[:, 2].round().astype(int)
    land = np.zeros((379, 631))
    land[z, x] = p[:, 1]
    land = land / 255
    spokes, rings, sectors = 84, 82, 8  # 원본을 읽는 격자
    q = TAU * np.arange(spokes * sectors + 1) / (spokes * sectors)
    centre = np.array([300.0, 190.0])

    def height(px, pz):
        px, pz = np.clip(px, 5, 624), np.clip(pz, 4, 373)
        i, j = np.floor(px).astype(int), np.floor(pz).astype(int)
        f, g = px - i, pz - j
        return (land[j, i] * (1 - f) + land[j, i + 1] * f) * (1 - g) + (land[j + 1, i] * (1 - f) + land[j + 1, i + 1] * f) * g

    c, s = np.cos(q), np.sin(q)
    c[-1], s[-1] = c[0], s[0]
    with np.errstate(divide="ignore"):
        edge = np.minimum(np.where(c > 0, (624 - centre[0]) / np.abs(c), (centre[0] - 5) / np.abs(c)), np.where(s > 0, (373 - centre[1]) / np.abs(s), (centre[1] - 4) / np.abs(s)))
    # 골짜기 바닥이 끝나는 데
    walk = np.linspace(0, 1, 200)
    floor = np.array([next((t for t in walk if height(centre[0] + c[k] * edge[k] * t, centre[1] + s[k] * edge[k] * t) > 0.05), 0.5) for k in range(len(q))])
    around_ = lambda a: np.concatenate([a[:-1]] * 3)

    def blur(a, wide):
        kernel = np.hanning(wide) / np.hanning(wide).sum()
        a = np.convolve(around_(a), kernel, "same")[len(q) - 1:2 * len(q) - 1]
        a[-1] = a[0]
        return a
    floor, edge = blur(floor, 57), blur(edge, 57)
    t = np.linspace(0, 1, rings + 1)[:, None] ** 1.25
    span = floor * edge + (edge * 0.985 - floor * edge) * t
    h = height(centre[0] + c * span, centre[1] + s * span)
    # 낮은 데도 하늘이 트이지 않게 산마루를 들어 올린다
    crest = h[: int(rings * 0.9)].max(0)
    h = h * blur(np.maximum(1, 0.80 / crest), 33)
    r = 1 + 1.6 * t
    ax, az = r * c, r * s

    # 반듯한 격자에 옮겨 물로 깎는다. 안팎의 바닥으로 물이 빠지므로 산마루가 고리를 따라 저절로 이어진다
    n, half = 420, 2.75
    gx, gz = np.meshgrid(np.linspace(-half, half, n), np.linspace(-half, half, n))
    far = np.hypot(gx, gz)
    turn = (np.arctan2(gz, gx) % TAU) / TAU * spokes * sectors
    i = np.clip((far - 1) / 1.6, 0, 1) * rings
    peaks = h[np.round(i).astype(int), np.round(turn).astype(int)]
    peaks = np.where((far > 1.02) & (far < 2.66), peaks * ease(1.0, 1.22, far) * (1 - ease(2.35, 2.66, far)), 0)
    # 산마루에서 골짜기로 내려오는 긴 버팀벽
    way = turn / (spokes * sectors) * TAU + 0.10 * noise(gx * 3.1, gz * 3.1, 26)
    spur = (1 - np.abs(noise(np.cos(way) * 5.2 + 20, np.sin(way) * 5.2 + 20, 27))) ** 2 + 0.6 * (1 - np.abs(noise(np.cos(way) * 13 + 20, np.sin(way) * 13 + 20, 28))) ** 2
    rough = 0.24 * (spur - 0.9) + 0.10 * noise(gx * 4.1, gz * 4.1, 20) + 0.05 * noise(gx * 9.7, gz * 9.7, 21)
    rough *= ease(1.1, 1.5, far)
    flat = (far < 1.03) | (far > 2.66)
    mass = np.where(flat, 0, np.maximum(peaks + rough, 0.01))
    land = erode(mass, np.where(flat, 0, 0.016 + 0.050 * peaks), flat, 2 * half / (n - 1))
    # 물골만 남기면 산이 빗살이 된다. 깎이기 전의 큰 덩이를 섞고 잔 골을 뭉갠다
    land = 0.78 * land + 0.22 * mass * land.max() / mass.max()
    for _ in range(3):
        wide = np.pad(land, 1, mode="edge")
        land = (wide[1:-1, 1:-1] * 4 + wide[2:, 1:-1] + wide[:-2, 1:-1] + wide[1:-1, 2:] + wide[1:-1, :-2]) / 8

    def ground_(px, pz):
        fx, fz = (np.clip((a + half) / (2 * half) * (n - 1), 0, n - 1.001) for a in (px, pz))
        i, j = fz.astype(int), fx.astype(int)
        f, g = fz - i, fx - j
        return (land[i, j] * (1 - f) + land[i + 1, j] * f) * (1 - g) + (land[i, j + 1] * (1 - f) + land[i + 1, j + 1] * f) * g
    # 물이 깎아 낮아진 만큼 원본의 산마루 높이로 되올린다. 넓게 보아야 골이 바늘로 솟지 않는다
    widest = lambda a, k: np.maximum.reduce([np.roll(a[:-1], i) for i in range(-k, k + 1)])[np.arange(len(q)) % (len(q) - 1)]
    lift = blur(np.clip(widest(h.max(0), 6), 0.90, 1.15) / widest(ground_(ax, az).max(0), 16), 65)
    land = land * lift[np.round(turn).astype(int)]
    # 낮은 데를 들어 올리되, 이웃까지 넓게 들어야 바늘처럼 솟지 않는다
    lack = np.maximum(1, 0.84 / ground_(ax, az).max(0))
    land = land * blur(widest(lack, 12), 25)[np.round(turn).astype(int)]

    def mountain(px, pz):
        """바위산과 그 발치의 너덜. 안쪽 끝은 골짜기 바닥 밑으로 들어간다."""
        far, way = np.hypot(px, pz), np.arctan2(pz, px)
        y = ground_(px, pz)
        y = np.where(y > 1.0, 1 + 0.42 * np.tanh((y - 1) / 0.42), y)
        y = y + ease(0.05, 0.3, y) * (0.05 * noise(px * 8, pz * 8, 29) + 0.03 * noise(px * 19, pz * 19, 36))
        bed = (y + 0.13 * px - 0.08 * pz) / 0.17 + 0.8 * noise(px * 2, pz * 2, 37)  # 굳은 켜는 낭떠러지, 무른 켜는 턱이 된다
        f = bed - np.floor(bed)
        y = y + 0.17 * 0.60 * ease(0.08, 0.25, y) * (1 - 0.7 * ease(0.8, 1.1, y)) * (np.clip((f - 0.42) / 0.50, 0, 1) - f)
        fan = 0.040 + 0.045 * noise(np.cos(way) * 6 + 9, np.sin(way) * 6 + 9, 30) + 0.030 * noise(np.cos(way) * 17 + 9, np.sin(way) * 17 + 9, 31)
        foot = 1.0 + 0.045 * noise(np.cos(way) * 4 + 30, np.sin(way) * 4 + 30, 32) + 0.015 * noise(np.cos(way) * 15 + 30, np.sin(way) * 15 + 30, 33)
        scree = np.clip((far - foot) * 0.62, -0.02, np.maximum(fan, 0.01)) + 0.004 * noise(px * 60, pz * 60, 34) * ease(foot, foot + 0.03, far)
        return np.maximum(scree, y - 0.02) * (1 - ease(2.35, 2.6, far)) - 0.02 * ease(2.5, 2.6, far)

    def front(y):  # 산마루 너머는 보이지 않아 성기게 뜬다
        return np.where(np.arange(len(y))[:, None] <= y.argmax(0) + 25, 1.0, 0.30)
    x, y, z = drape(mountain, 0.93, 2.6, 1440, 190, front)
    hide = np.arange(len(y))[:, None] > y.argmax(0) + 12
    whole = carve(x, y, z, ((0.170, 41), (0.052, 42)), 92000, np.where(hide, 0.12, 0.70) * ease(0.06, 0.16, y) * (1 - 0.5 * ease(0.75, 1.0, y / y.max(0))), 38)
    px, py, pz = np.moveaxis(whole.p, 2, 0)
    far = np.hypot(px, pz)
    # 바위가 아닌 데는 완만하고 움푹한 턱과 너덜의 발치뿐이다
    shelf = 0.6 * ease(0.74, 0.93, whole.n[..., 1]) * ease(-0.15, 0.35, noise(px * 5, pz * 5, 43)) * (1 - ease(0.45, 0.75, py))
    bare_(whole, np.maximum(shelf * ease(0.10, 0.2, py), (1 - RIM) * (1 - ease(0.02, 0.10, py)) * (1 - ease(1.05, 1.2, far))))
    # 너덜에 쌓인 바윗돌
    dice = np.random.default_rng(35)
    stones = []
    for _ in range(200):
        q, r, w = dice.uniform(0, TAU), 0.97 + 0.17 * dice.random(), 0.006 + 0.036 * dice.random() ** 3
        at = np.array((r * math.cos(q), r * math.sin(q)))
        stones.append(slab((w, w * dice.uniform(0.5, 0.8), w * dice.uniform(0.6, 1.0)), int(dice.integers(1 << 30)), 2, 8).spin(dice.uniform(0, 360)).spin(dice.uniform(-25, 25), "x").move(at[0], float(mountain(*at)) + 0.1 * w, at[1]))
    stones = smooth(join(stones), 30)
    whole = join([whole, bare_(stones, np.zeros(stones.p.shape[:2]))])
    middle = whole.p.mean(1)
    sector = ((np.arctan2(middle[:, 2], middle[:, 0]) % TAU) / TAU * sectors).astype(int)
    return [whole[sector == k] for k in range(sectors)]


def slab(size, seed, n=7, cuts=16):
    """절리를 따라 쪼개진 바윗덩이. 상자를 아무 데로나 난 면으로 잘라 내어 모서리가 선다. 가운데가 원점이다."""
    dice = np.random.default_rng(seed)
    a, b = np.meshgrid(np.linspace(-1, 1, n + 1), np.linspace(-1, 1, n + 1), indexing="ij")
    one = np.ones_like(a)
    sheets = [np.stack(k, 2) for k in ((a, b, one), (b, a, -one), (one, a, b), (-one, b, a), (b, one, a), (a, -one, b))]
    way = np.concatenate([np.stack([p[:-1, :-1], p[1:, :-1], p[1:, 1:], p[:-1, :-1], p[1:, 1:], p[:-1, 1:]], 2).reshape(-1, 3, 3) for p in sheets])
    way /= np.linalg.norm(way, axis=2, keepdims=True)
    axis = np.concatenate([np.eye(3), -np.eye(3)]) + dice.normal(0, 0.09, (6, 3))
    more = dice.normal(0, 1, (cuts, 3))
    planes = np.concatenate([axis / np.linalg.norm(axis, axis=1, keepdims=True), more / np.linalg.norm(more, axis=1, keepdims=True)])
    deep = np.concatenate([np.ones(6), dice.uniform(0.98, 1.45, cuts)])
    r = (deep / np.maximum(way @ planes.T, 1e-3)).min(2)
    p = way * r[..., None]
    p = (p + sum(k * noise(p[..., :1] * f + p[..., 2:] * f * 0.73 + seed % 40, p[..., 1:2] * f - p[..., 2:] * f * 0.63, 7) for f, k in ((3, 0.03), (7, 0.035), (17, 0.018)))) * np.asarray(size) / 2
    normal = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
    normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-12)
    return Mesh(p, np.repeat(normal[:, None], 3, 1), p[..., [0, 2]] / 4, len(SLOTS))


def outcrop(parts, seed):
    """덩이들을 모으고, 평평한 윗면에만 마른 풀을 둔다."""
    m = join(parts)
    return bare_(m, 0.55 * ease(0.86, 0.97, m.n[..., 1]) * ease(-0.1, 0.4, noise(m.p[..., 0] * 0.7, m.p[..., 2] * 0.7, seed)))


def crag(high, wide, seed, columns_=6):
    """홀로 선 바위. 같은 절리로 갈라진 기둥들이 붙어 섰고 가운데가 가장 높다. 밑은 땅속 1.6m까지 들어간다."""
    dice = np.random.default_rng(seed)
    posts = []
    for k in range(columns_):
        q = k * 2.4 + dice.uniform(-0.3, 0.3)
        far = wide * 0.29 * (k / columns_) ** 0.5
        top = high * (1 if k == 0 else dice.uniform(0.80, 0.95) * (1 - 0.70 * k / columns_))
        posts.append((far * math.cos(q), far * math.sin(q), top, *(wide * dice.uniform(0.09, 0.17, 2)), *dice.normal(0, 0.22, 2)))

    def height(x, z):
        warp = 0.045 * wide * noise(x / wide * 5, z / wide * 5, seed + 1)
        out = 0.10 * high - 0.55 * np.maximum(0, np.hypot(x, z) + 2 * warp - 0.30 * wide)  # 발치의 너덜
        for px, pz, top, w, d, lean, tip in posts:
            dx, dz = x - px, z - pz
            a, b = dx * math.cos(JOINT) + dz * math.sin(JOINT) + warp, dz * math.cos(JOINT) - dx * math.sin(JOINT) + warp
            side_ = np.maximum(np.maximum(np.abs(a) - w, np.abs(b) - d), 0.75 * (np.abs(a) + np.abs(b)) - 0.62 * (w + d))
            out = np.maximum(out, top + lean * a + tip * b - 0.12 * high * ease(-0.5 * w, 0, side_) - 5.5 * np.maximum(side_, 0) + 0.02 * high * noise(x * 1.1, z * 1.1, seed + 2))
        return np.maximum(out - 2.2 * ease(0.45 * wide, 0.52 * wide, np.hypot(x, z)), -1.6)
    m = carve(*drape(height, 0.0, wide * 0.52, 420, 170), ((high * 0.16, seed + 3), (high * 0.042, seed + 4)), 7400, 1.0, 32)
    parts = []
    for k in range(9):  # 굴러 내린 덩이
        q, w = dice.uniform(0, TAU), wide * dice.uniform(0.04, 0.13)
        parts.append(slab((w, w * 0.7, w * 0.9), int(dice.integers(1 << 30)), 4, 12).spin(dice.uniform(0, 360)).spin(dice.uniform(-20, 20), "x").move(wide * 0.44 * math.cos(q), w * 0.18, wide * 0.44 * math.sin(q)))
    return outcrop([m.scale(1, high / m.bounds()[1][1], 1), smooth(join(parts), 26)], seed)


def boulder():
    return outcrop([smooth(join([slab((2.2, 1.9, 1.9), 91, 14, 22).move(0, 0.60, 0), slab((0.8, 0.6, 0.7), 92, 6, 12).spin(30).move(1.15, 0.12, 0.5)]), 26, 1500)], 93)


def grid(x, y, z, uv, paint, closed, name):
    """고리 × 살의 격자. 법선은 온 격자에서 재어 이웃한 토막이 이어진다."""
    p = np.stack([x, y, z], 2)
    if closed:
        p, uv, paint = (np.concatenate([a, a[:, :1]], 1) for a in (p, uv, paint))
    n = np.zeros_like(p)
    a, b, c, d = p[:-1, :-1], p[1:, :-1], p[1:, 1:], p[:-1, 1:]
    t1, t2 = np.cross(c - a, b - a), np.cross(d - a, c - a)
    for (i, j), t in (((0, 0), t1 + t2), ((1, 0), t1), ((1, 1), t1 + t2), ((0, 1), t2)):
        n[i:n.shape[0] - 1 + i, j:n.shape[1] - 1 + j] += t
    n[:, 0] = n[:, -1] = n[:, 0] + n[:, -1]
    if name == "ground":
        n[0] = n[0].sum(0)
    n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-12)
    rows, cols = p.shape[0] - 1, p.shape[1] - 1
    i, j = np.meshgrid(np.arange(rows), np.arange(cols), indexing="ij")
    pick = lambda q: np.stack([np.stack([q[i, j], q[i + 1, j + 1], q[i + 1, j]], 2), np.stack([q[i, j], q[i, j + 1], q[i + 1, j + 1]], 2)], 2).reshape(rows * cols * 2, 3, *q.shape[2:])
    return Mesh(pick(p), pick(n), pick(uv), len(SLOTS), pick(paint))


# --- 산 위의 버려진 성 ------------------------------------------------------------

CLEAR = (0.02, 0.02, 0.05, 0.05)  # 불빛이 쓰는, 회벽 그림의 얼룩 없는 네모
COURSE, STONE = 0.56, 0.72  # 성벽 한 칸의 높이와 폭
DECK = 5.0  # 다 지은 뒤 이만큼 내려 원점을 마당 가까이에 둔다


def ring(cx, cz, r, sides=0, turn=0.0):
    """둥글거나(sides 0) 각진 탑의 테. 칸마다 자리와 바깥 방향을 준다. 바깥에서 볼 때 왼쪽에서 오른쪽으로 돈다."""
    if not sides:
        n = max(10, round(TAU * r / STONE))
        q = -TAU * np.arange(n + 1) / n
        way = np.stack([np.cos(q), np.sin(q)], 1)
        return way * r + (cx, cz), way
    corner = [np.array((math.cos(-TAU * k / sides + turn), math.sin(-TAU * k / sides + turn))) * r + (cx, cz) for k in range(sides + 1)]
    return line(*corner)


def line(*corner):
    """꺾인 길을 칸으로 나눈다. 꺾인 데의 바깥 방향은 두 벽의 사이다."""
    corner = [np.asarray(c, float) for c in corner]
    points, ways = [], []
    shut = np.allclose(corner[0], corner[-1])
    out = []
    for a, b in zip(corner, corner[1:]):
        d = (b - a) / np.linalg.norm(b - a)
        out.append(np.array((-d[1], d[0])))
    for k, (a, b) in enumerate(zip(corner, corner[1:])):
        n = max(1, round(np.linalg.norm(b - a) / STONE))
        for i in range(n):
            points.append(a + (b - a) * i / n)
            before = out[k - 1] if i == 0 and (k or shut) else out[k]
            w = before + out[k]
            ways.append(w / (w @ out[k]))
    points.append(corner[-1])
    ways.append(ways[0] if shut else out[-1])
    return np.array(points), np.array(ways)


def masonry(path, base, solid, thick=0.9, taper=0.0, seed=0, inside=4, ground=None):
    """칸마다 채우고 비운 돌벽. `solid[칸, 단]`은 0 빈 데, 1 돌, 2 어두운 창이다. 드러난 면만 만들고 안쪽은 꼭대기의 `inside`단만 만든다.

    `ground`는 다른 벽 위에 얹은 벽의 땅 높이다. 없으면 땅에 선 벽이라 맨 아랫단을 땅속으로 늘인다."""
    points, ways = path
    solid = np.asarray(solid)
    n, rows = solid.shape
    assert len(points) == n + 1
    shut = np.allclose(points[0], points[-1])
    dice = np.random.default_rng(seed)
    jitter = dice.normal(0, 0.035, (n + 1, rows + 1, 2))
    lift = dice.normal(0, 0.05, (n + 1, rows + 1))
    lift[:, 0] = -2.2 if ground is None else 0
    if ground is not None:
        jitter[:, 0] = 0
    if shut:
        jitter[-1], lift[-1] = jitter[0], lift[0]
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(points, axis=0), axis=1))])

    def at(i, j, deep):
        w = points[i] + ways[i] * (jitter[i, j, 0] - taper * j * COURSE - deep)
        return (w[0], base + j * COURSE + lift[i, j], w[1])
    p, uv, shade = [], [], []
    tile = 3.0
    shift = dice.random((rows // 3 + 1, 2))  # 세 단마다 그림을 옮겨 같은 돌이 줄지어 보이지 않게 한다

    def face(quad, flat, tone):
        p.extend(quad)
        uv.extend(shift[j // 3] + (a / tile, -b / tile) for a, b in flat)
        shade.append(tone)
    full = lambda i, j: 0 <= j < rows and (0 <= i < n or shut) and solid[i % n, j] > 0
    last = np.array([max([j for j in range(rows) if solid[i, j]], default=-1) for i in range(n)])
    near = np.array([min(last[(i + k) % n] if shut else last[np.clip(i + k, 0, n - 1)] for k in range(-3, 4)) for i in range(n)])
    for i in range(n):
        u0, u1 = run[i], run[i + 1]
        for j in range(rows):
            if not solid[i, j]:
                continue
            y0, y1 = j * COURSE + (0 if j else lift[i, 0]), (j + 1) * COURSE
            window = solid[i, j] == 2
            deep = 0.42 if window else 0
            face([at(i, j, deep), at(i + 1, j, deep), at(i + 1, j + 1, deep), at(i, j + 1, deep)], [(u0, y0), (u1, y0), (u1, y1), (u0, y1)], 0.03 if window else dice.uniform(0.74, 1.0))
            if window:  # 창의 옆면
                for a, b in ((i, 1), (i + 1, -1)):
                    if solid[(i - b) % n, j] != 2:
                        quad = [at(a, j, 0), at(a, j, deep), at(a, j + 1, deep), at(a, j + 1, 0)]
                        face(quad[::b], [(0, y0), (deep, y0), (deep, y1), (0, y1)], 0.45)
                if solid[i, j - 1] != 2:
                    face([at(i, j, 0), at(i + 1, j, 0), at(i + 1, j, deep), at(i, j, deep)], [(u0, 0), (u1, 0), (u1, deep), (u0, deep)], 0.7)
                if j + 1 < rows and solid[i, j + 1] != 2:
                    face([at(i, j + 1, deep), at(i + 1, j + 1, deep), at(i + 1, j + 1, 0), at(i, j + 1, 0)], [(u0, 0), (u1, 0), (u1, deep), (u0, deep)], 0.3)
            if j > near[i] - inside:
                face([at(i + 1, j, thick), at(i, j, thick), at(i, j + 1, thick), at(i + 1, j + 1, thick)], [(u1, y0), (u0, y0), (u0, y1), (u1, y1)], 0.55)
            if not full(i, j + 1):
                face([at(i, j + 1, 0), at(i + 1, j + 1, 0), at(i + 1, j + 1, thick), at(i, j + 1, thick)], [(u0, 0), (u1, 0), (u1, thick), (u0, thick)], 0.8)
            if j and not full(i, j - 1):
                face([at(i, j, thick), at(i + 1, j, thick), at(i + 1, j, 0), at(i, j, 0)], [(u0, 0), (u1, 0), (u1, thick), (u0, thick)], 0.35)
            if not full(i - 1, j):
                face([at(i, j, thick), at(i, j, 0), at(i, j + 1, 0), at(i, j + 1, thick)], [(0, y0), (thick, y0), (thick, y1), (0, y1)], 0.65)
            if not full(i + 1, j):
                face([at(i + 1, j, 0), at(i + 1, j, thick), at(i + 1, j + 1, thick), at(i + 1, j + 1, 0)], [(0, y0), (thick, y0), (thick, y1), (0, y1)], 0.65)
    m = quads(p, [(k, k + 1, k + 2, k + 3) for k in range(0, len(p), 4)], "Rubble", uv)
    m.c *= np.repeat(shade, 2)[:, None, None]
    # 둥근 벽은 둥글게, 모난 데는 모나게
    out = smooth(m, 28)
    # 빗물 자국과 이끼
    x, y, z = np.moveaxis(out.p, 2, 0)
    top = base + rows * COURSE
    streak = ease(0.0, 0.7, noise((x - z) * 1.1 + seed, y * 0.10, seed + 60) + 0.25) * ease(base, top, y)
    foot = base if ground is None else ground
    low = 1 - ease(foot, foot + 3.5, y + 1.2 * noise(x * 0.5, z * 0.5, seed + 61))
    patch = 0.78 + 0.22 * noise((x + z) * 0.33, y * 0.33, seed + 62)
    out.c *= (patch * (1 - 0.42 * streak))[..., None]
    out.c *= 1 + (np.array((0.62, 0.70, 0.46)) - 1) * np.maximum(low * 0.8, ease(0.4, 0.9, out.n[..., 1]) * 0.7)[..., None]
    return out


def corbels(path, y, there, out, steps=2):
    """내쌓은 단을 받치는 돌. `there`인 칸마다 하나씩 `out`만큼 나온 단의 밑에 물린다."""
    points, ways = path
    parts = []
    for i in np.flatnonzero(there):
        at, way = (points[i] + points[i + 1]) / 2, ways[i] / np.linalg.norm(ways[i])
        for deep, down in ((out / 2 + 0.05, 0.17), (out * 0.8 + 0.05, 0.47))[:steps]:  # 아래로 갈수록 짧다
            spot = at - way * deep
            parts.append(chunk(0.40, 0.34, out + 0.25 if down < 0.3 else out * 0.6 + 0.25).spin(math.degrees(math.atan2(way[0], way[1]))).move(spot[0], y - down + 0.07, spot[1]).tint(0.85))
    return parts


def tops(n, high, seed, ruin=2.0, teeth=True, lean=None):
    """성벽의 칸마다 남은 단의 수. 흉벽의 이는 셋에 하나꼴로 빠졌고 `ruin`단만큼 들쭉날쭉 무너졌다."""
    dice = np.random.default_rng(seed)
    k = np.arange(n)
    q = TAU * k / n
    fall = np.maximum(0, noise(np.cos(q) * 1.9 + 9, np.sin(q) * 1.9 + 9, seed) + 0.6 * noise(np.cos(q) * 5 + 9, np.sin(q) * 5 + 9, seed + 1) + 0.1) * ruin
    if lean is not None:  # 비스듬히 잘려 나갔다
        fall = fall + lean * (0.5 + 0.5 * np.cos(q - dice.uniform(0, TAU)))
    out = np.floor(high - fall).astype(int)
    if teeth:
        whole = fall < 1.0
        out += np.where(whole & (k % 4 < 2) & (dice.random(n) < 0.8), 2, 0)
    return np.maximum(out, 2)


def columns(top, windows=()):
    """칸마다의 높이로 채운 벽. `windows`는 (칸, 아랫단, 윗단, 2 창 / 0 뚫린 데)다."""
    out = (np.arange(max(top))[None] < np.asarray(top)[:, None]).astype(int)
    for i, a, b, kind in windows:
        i %= len(out)
        if out[i, a:b + 2].all():
            out[i, a:b] = kind
    return out


def spire(cx, cz, r, y, high, seed, keep=0.5, tip=(0, 0)):
    """살이 드러난 원뿔 지붕. 겉은 `keep`만큼 남았다."""
    dice = np.random.default_rng(seed)
    n, rows = 14, 9
    out = []
    at = lambda k, v, lift=0.0: (cx + tip[0] * v * v + (r * (1 - v) + lift) * math.cos(-TAU * k / n), y + high * v, cz + tip[1] * v * v + (r * (1 - v) + lift) * math.sin(-TAU * k / n))
    for k in range(n):
        for j in range(rows):
            a, b = j / rows, (j + 1) / rows
            if noise(np.array(math.cos(TAU * k / n) * 1.7 + 5), np.array(math.sin(TAU * k / n) * 1.7 + j * 0.33), seed) + dice.uniform(-0.2, 0.2) < keep * 2 - 1:
                m = quads([at(k, a, 0.10), at(k + 1, a, 0.10), at(k + 1, b, 0.02), at(k, b, 0.02)], [(0, 1, 2, 3), (3, 2, 1, 0)], "Slate", [(k * 0.45, 1 - a * high / 3), (k * 0.45 + 0.45, 1 - a * high / 3), (k * 0.45 + 0.45, 1 - b * high / 3), (k * 0.45, 1 - b * high / 3)])
                out.append(m.tint(dice.uniform(0.6, 0.95)))
    for k in range(0, n, 1):
        out.append(bar(at(k, 0, -0.05), at(k, dice.uniform(0.75, 1) if dice.random() < 0.8 else 0.45, -0.05), 0.14).tint(0.6))
    for j in (2, 4, 6):
        out += [bar(at(k, j / rows, -0.05), at(k + 1, j / rows, -0.05), 0.09).tint(0.6) for k in range(n) if dice.random() < 0.8]
    return join(out)


def bar(a, b, w, slot="Dark"):
    """네모난 막대. 멀리서 볼 비계에 쓴다."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    return block(w, np.linalg.norm(b - a), w, slot).turn(basis(b - a, (0.03, 0.01, 1)), (a + b) / 2)


def scaffold(cx, cz, half, low, high, seed):
    """탑을 두른 썩은 비계. 기둥과 띳장과 가새가 군데군데 빠지고 널이 늘어졌다."""
    dice = np.random.default_rng(seed)
    out = []
    lift = 2.5
    spots = [(x * half, z * half) for x, z in ((-1, -1), (-0.33, -1), (0.33, -1), (1, -1), (1, -0.33), (1, 0.33), (1, 1), (0.33, 1), (-0.33, 1), (-1, 1), (-1, 0.33), (-1, -0.33))]
    tall = [high + dice.uniform(-4.5, 0.6) for _ in spots]
    sway = lambda k, y: np.array((cx + spots[k % 12][0] + 0.22 * math.sin(y * 0.5 + k), y, cz + spots[k % 12][1] + 0.22 * math.cos(y * 0.43 + 2 * k)))
    for k in range(12):
        for y in np.arange(low, tall[k], lift):
            out.append(bar(sway(k, y), sway(k, min(y + lift, tall[k])), 0.17, "Oak"))
        for y in np.arange(low + 1.6, high + 1, lift):
            if y > min(tall[k], tall[(k + 1) % 12]):
                continue
            droop = 0
            if dice.random() < 0.86:
                droop = -dice.uniform(0.5, 1.5) if dice.random() < 0.12 else 0
                out.append(bar(sway(k, y), sway(k + 1, y) + (0, droop, 0), 0.13))
            if dice.random() < 0.42 and y + lift < tall[k]:
                out.append(bar(sway(k, y), sway(k + 1, y + lift), 0.09))
            if dice.random() < 0.72:  # 발판
                a, b = sway(k, y + 0.12), sway(k + 1, y + 0.12) + (0, droop, 0)
                inward = np.array((cx - (a[0] + b[0]) / 2, 0, cz - (a[2] + b[2]) / 2))
                inward /= np.linalg.norm(inward)
                for j in range(3):
                    if dice.random() < 0.75:
                        out.append(beamed(a + inward * (0.12 + 0.36 * j), b + inward * (0.12 + 0.36 * j), 0.32, 0.07))
    return join(out).tint(0.75)


def beamed(a, b, w, h, slot="Oak"):
    a, b = np.asarray(a, float), np.asarray(b, float)
    long = np.linalg.norm(b - a) * rng.uniform(0.8, 1.1)
    return block(w, long, h, slot).turn(basis(b - a, (0, 1, 0)), (a + b) / 2)


def castle():
    """마을 위의 성. 돌은 VilCastle, 불빛은 VilCastleLights, 선 바위는 VilCastleCrag다. 원점은 바위 밑의 가운데고 앞은 +z다."""
    out, lights = [], []
    build = lambda path, base, top, windows=(), **more: out.append(masonry(path, base, columns(top, windows), seed=len(out) * 7 + 5, **more))
    count = lambda path: len(path[0]) - 1

    def tower(cx, cz, r, base, rows, seed, sides=0, turn=0.0, ruin=2.0, lean=None, crown=True, slits=5, taper=0.012):
        path = ring(cx, cz, r, sides, turn)
        n = count(path)
        dice = np.random.default_rng(seed)
        top = tops(n, rows, seed, ruin, not crown, lean)
        holes = [(int(dice.integers(n)), a, a + 3, 2) for a in np.linspace(6, rows - 6, slits).astype(int)]
        build(path, base, top, holes, taper=taper)
        if crown:  # 내쌓은 흉벽
            wide = ring(cx, cz, r - taper * rows * COURSE + 0.42, sides, turn)
            m = count(wide)
            y = base + (rows - 3) * COURSE
            crest = tops(m, 5, seed + 3, ruin + 1.2, True, lean)
            crest = np.where((lean is not None) & (crest < 4), 0, crest)
            solid = columns(np.maximum(crest, 1))
            solid[crest < 3] = 0
            out.append(masonry(wide, y, solid, thick=1.1, seed=seed + 90, ground=base))
            out.extend(corbels(wide, y, crest >= 3, 0.42))
        return base + rows * COURSE

    # 둘레의 탑들. 저마다 다르게 무너졌다
    y = tower(12.5, 8.5, 3.1, 4.5, 21, 11, slits=3)
    out.append(spire(12.5, 8.5, 3.1, y - 0.2, 6.2, 12, 0.62, (0.5, -0.3)))
    tower(15.0, -5.5, 2.7, 5.5, 25, 13, lean=9, ruin=3, crown=False, slits=3)
    tower(-13.5, 6.5, 3.4, 4.0, 14, 15, lean=7, ruin=3, crown=False, slits=2)
    y = tower(-12.5, -7.0, 2.3, 6.0, 33, 17, slits=5, ruin=1.2)
    out.append(spire(-12.5, -7.0, 2.6, y - 0.2, 6.6, 18, 0.80, (-0.7, 0.4)))
    tower(-3.4, 13.2, 1.9, 3.5, 19, 19, slits=2, ruin=2.4)
    tower(3.4, 13.2, 1.9, 3.5, 16, 21, slits=2, lean=5, ruin=2.4, crown=False)
    # 잇는 성벽. 두 군데는 크게 터졌다
    for k, (a, b, base, rows, ruin) in enumerate((((-5.0, 12.6), (-10.8, 8.4), 4.0, 12, 3), ((10.2, 10.3), (5.0, 12.6), 4.0, 12, 3), ((14.8, -3.2), (13.0, 5.8), 5.0, 13, 8), ((-14.0, 3.4), (-13.2, -5.0), 5.0, 12, 4), ((-11.0, -8.6), (0, -13.5), 7.0, 11, 5), ((0, -13.5), (13.2, -7.4), 7.0, 12, 7))):
        path = line(b, a)
        n = count(path)
        build(path, base, tops(n, rows, 31 + k, ruin * 1.5), [(int(i), 5, 7, 2) for i in range(2, n - 1, 5)], thick=1.2, inside=30)
    # 문루: 두 탑 사이의 벽에 뚫린 큰 문
    path = line((-2.1, 13.6), (2.1, 13.6))
    n = count(path)
    solid = columns(tops(n, 15, 41, 2))
    half = n / 2
    for i in range(n):
        reach = abs(i + 0.5 - half)
        solid[i, 2: 2 + (0 if reach > 1.6 else 7 if reach < 0.8 else 6)] = 2
    out.append(masonry(path, 3.8, solid, thick=1.6, seed=43))
    # 지붕이 내려앉은 큰 방: 두 박공벽과 서까래의 등뼈
    x0, x1, z0, z1, base = -10.5, -4.2, 0.2, 8.6, 6.5
    for k, z in enumerate((z1, z0)):
        path = line((x0, z), (x1, z)) if k == 0 else line((x1, z), (x0, z))
        n = count(path)
        i = np.arange(n) + 0.5
        top = np.floor(9 + 9.5 * (1 - np.abs(i / n * 2 - 1)) - (k == 0) * np.maximum(0, 3.5 * (i / n - 0.62) * 4) + (i % 2 > 1) * 0.6).astype(int)
        solid = columns(top, [(n // 2 - 1, 5, 12, 0), (n // 2, 5, 13, 0), (1, 4, 7, 2), (n - 2, 4, 7, 2)])
        out.append(masonry(path, base, solid, seed=51 + k, inside=30))
    for k, x in enumerate((x0, x1)):
        path = line((x, z0), (x, z1)) if k == 0 else line((x, z1), (x, z0))
        n = count(path)
        build(path, base, tops(n, 8, 55 + k, 3, False), [(i, 3, 6, 2) for i in range(2, n - 1, 3)], inside=30)
    peak, wall = base + 18 * COURSE, base + 8.6 * COURSE
    middle = (x0 + x1) / 2
    for k, z in enumerate(np.linspace(z0 + 0.8, z1 - 0.8, 8)):
        for s, x in ((0, x0), (1, x1)):
            cut = (1, 1, 0.55, 1, 0.35, 1, 0.8, 0.5)[(k + 3 * s) % 8]
            out.append(bar((x, wall, z), (x + (middle - x) * cut, wall + (peak - wall) * cut - 0.1, z + 0.1 * s), 0.26, "Oak").tint(0.6))
    out.append(bar((middle, peak - 0.1, z0), (middle + 0.1, peak - 0.5, z0 + 5.4), 0.28, "Oak").tint(0.6))
    for s, x in ((0, x0), (1, x1)):  # 남은 지붕 한 자락
        tilt = lambda v, z: (x + (middle - x) * v, wall + (peak - wall) * v + 0.16, z)
        for i in range(7):
            for j in range(6):
                z = z0 + 0.3 + 1.0 * i
                if noise(np.array(i * 0.5 + 9 * s), np.array(j * 0.5), 57) + 0.35 - 0.12 * i > 0:
                    quad = [tilt(j / 6, z), tilt(j / 6, z + 1), tilt((j + 1) / 6, z + 1), tilt((j + 1) / 6, z)]
                    out.append(quads(quad, [(0, 1, 2, 3), (3, 2, 1, 0)], "Slate", [(i / 2, 1 - j / 3), (i / 2 + 0.5, 1 - j / 3), (i / 2 + 0.5, 1 - j / 3 - 0.33), (i / 2, 1 - j / 3 - 0.33)]).tint(0.55 + 0.08 * ((i * 3 + j) % 5)))

    # 짓다 만 큰 탑: 팔각 몸통이 두 번 물러서며 오르고, 꼭대기의 두 갈비가 만나기 직전에 멈췄다
    cx, cz, turn = 2.5, -4.0, TAU / 16
    y = 7.5
    for k, (r, rows, taper) in enumerate(((5.4, 13, 0.02), (4.7, 16, 0.015), (4.1, 11, 0.0))):
        path = ring(cx, cz, r, 8, turn)
        n = count(path)
        top = np.full(n, rows) if k < 2 else tops(n, rows, 71, 3.6, False)
        face = n // 8
        windows = [(face * j + face // 2, a, a + (4 if k else 3), 2) for j in range(8) for a in ((4,) if k == 0 else (3, 9) if k == 1 else (3,)) if (j + k + a) % 3]
        build(path, y, top, windows, taper=taper, inside=5 if k == 2 else 1, ground=7.5 if k else None)
        if k < 2:  # 물러선 턱의 띠
            belt = ring(cx, cz, r - taper * rows * COURSE + 0.28, 8, turn)
            out.append(masonry(belt, y + (rows - 1) * COURSE, np.ones((count(belt), 1), int), thick=1.3, seed=80 + k, ground=7.5))
            out.extend(corbels(belt, y + (rows - 1) * COURSE, np.ones(count(belt), bool), 0.28, 1))
        for j in range(0, 8):  # 모서리의 버팀기둥
            q = turn - TAU * j / 8
            way = np.array((math.cos(q), math.sin(q)))
            low, high = way * (r + 0.35), way * (r - 0.35)
            tall = rows * COURSE * (1 if k < 2 else 0.55 + 0.4 * ((j * 5) % 7) / 7)
            post = [chunk(0.95, 0.80, 0.95).tint(0.9).spin(math.degrees(-q)).move(cx + p[0], y + h, cz + p[1]) for h in np.arange(0.35, tall, 0.72) for p in [low + (high - low) * h / (rows * COURSE)]]
            out += post
        y += rows * COURSE
    crown = y - 1.2
    span, rise = 3.6, 6.1
    # 두 갈비의 홍예. 머릿돌 하나가 비었다
    stones = 19
    for a in range(stones):
        if a == stones // 2:
            continue
        q0, q1 = math.pi * a / stones, math.pi * (a + 1) / stones
        q = (q0 + q1) / 2
        p0, p1 = (np.array((-math.cos(t) * span, math.sin(t) * rise)) for t in (q0, q1))
        thick = 1.15 - 0.35 * math.sin(q)
        m = chunk(thick, np.linalg.norm(p1 - p0) * 1.16, 1.15 - 0.3 * math.sin(q)).tint(0.95)
        ahead = p1 - p0
        m = m.turn(basis((ahead[0], ahead[1], 0), (0, 0, 1)), ((p0 + p1)[0] / 2, (p0 + p1)[1] / 2, 0))
        out.append(m.spin(22).move(cx, crown, cz))
    for s, many in ((1, 6), (-1, 4)):  # 엇갈린 갈비는 밑동만 섰다
        for a in range(many):
            q = math.pi * (a + 0.5) / stones
            out.append(chunk(0.95, 1.05, 0.95).spin(math.degrees(q) * -0.8 * s, "x").move(0, math.sin(q) * rise, s * math.cos(q) * span).spin(22).move(cx, crown, cz))
    out.append(scaffold(cx, cz, 6.3, 8.0, crown + 2.7, 73))
    # 머릿돌을 끝내 올리지 못한 기중기
    mast = np.array((cx - 3.1, crown - 1.0, cz + 2.6))
    head = mast + (0.3, 5.4, 0)
    jib = head + (3.4, 1.0, -2.4)
    out += [bar(mast, head, 0.26, "Oak").tint(0.6), bar(mast + (0, 2.6, 0), jib, 0.20, "Oak").tint(0.6), bar(head, jib, 0.05), bar(jib, jib - (0, 2.6, 0), 0.05)]
    # 끊어진 구름다리: 가는 탑과 큰 탑 사이
    for a, b, keep in (((-10.4, 17.2, -6.7), (-2.6, 17.6, -4.6), 4), ((-2.6, 17.6, -4.6), (-10.4, 17.2, -6.7), 3)):
        a, b = np.asarray(a), np.asarray(b)
        for k in range(keep):
            t = (k + 0.5) / 11
            at = a + (b - a) * t
            deep = 2.2 - 1.7 * math.sin(math.pi * min(t, 0.5))
            out.append(chunk(0.95, deep, 1.7).spin(-15).move(at[0], at[1] - deep / 2, at[2]))
    # 무너져 내린 돌
    for x, z, y, count_, r in ((9.0, 12.5, 4.0, 60, 2.6), (14.8, 1.0, 5.2, 70, 2.6), (-14.5, 8.5, 3.6, 55, 2.6), (6.5, -11.0, 6.8, 40, 2.2), (1.0, 6.0, 7.0, 40, 2.6), (0, 16.0, 3.0, 30, 2.2)):
        out.append(heap(count_, r, 1.6, size=(0.5, 1.25)).move(x, y, z).tint(0.75))
    whole = join(out)
    # 불빛 둘: 가는 탑의 높은 창과 큰 탑의 낮은 창. 창의 어두운 면 바로 앞이다
    dark = whole[(whole.c.max((1, 2)) < 0.035) & (whole.m == SLOTS.index("Rubble"))]
    for spot in ((-12.5, 19.5, -4.7), (2.5, 18.0, 0.8)):
        middle = dark.p.mean(1)
        facing_ = np.where(dark.n[:, 0, 2] > 0.75, 0, 50)
        k = np.argmin(np.linalg.norm(middle - spot, axis=1) + facing_)
        n, at = dark.n[k, 0], middle[k]
        right = np.cross((0, 1, 0), n)
        right /= np.linalg.norm(right)
        c = at + n * 0.06
        lights.append(quads([c - right * 0.2 - (0, 0.42, 0), c + right * 0.2 - (0, 0.42, 0), c + right * 0.2 + (0, 0.42, 0), c - right * 0.2 + (0, 0.42, 0)], [(0, 1, 2, 3)], "Plaster", [(CLEAR[0], CLEAR[3]), (CLEAR[2], CLEAR[3]), (CLEAR[2], CLEAR[1]), CLEAR[:2]]))
    return whole.move(0, -DECK, 0), join(lights).move(0, -DECK, 0), castle_rock()


def castle_rock():
    """성이 선 바위. 위는 뒤로 갈수록 높은 마당이고, 그 끝이 한 장으로 꺾여 켜와 절리로 갈라진 낭떠러지가 y = -20.8까지 내려간다. 산에 박아 세운다."""
    def height(x, z):
        far, q = np.hypot(x, z), np.arctan2(z, x)
        deck = 2.4 - 0.22 * np.clip(z, -14, 16) * ease(3, 14, np.abs(z)) + 0.30 * noise(x * 0.3, z * 0.3, 81)
        rim = 19.3 * (1 + 0.025 * np.cos(2 * q + 1) + 0.02 * np.cos(3 * q + 2)) + 0.8 * noise(np.cos(q) * 5 + 9, np.sin(q) * 5 + 9, 82) + 0.5 * noise(x * 0.7, z * 0.7, 83)
        out = far - rim
        wide = 1 + 0.45 * noise(np.cos(q) * 4 + 30, np.sin(q) * 4 + 30, 84)  # 턱의 폭은 자리마다 다르다
        return np.maximum(-20.8, deck - np.interp(out / wide, (-0.6, 0, 0.9, 2.0, 2.9, 4.1, 5.2, 6.0), (0, 0.4, 7.0, 8.0, 14.0, 15.2, 22.0, 24.0)))
    return outcrop([carve(*drape(height, 0.0, 23.6, 720, 210), ((2.9, 85), (0.95, 86)), 18000, 1.0, 32)], 87)


# --- 그림 ------------------------------------------------------------------------

SLOTS = ["Plaster", "Pair", "Tall", "Wide", "Plain", "Door", "BigDoor", "Gable", "Gate", "Frame", "Oak", "Dark", "Iron", "Slate", "Tile", "Stone", "Well", "WellRoof", "House", "Yard", "Grave", "Field", "Bark", "Leaves", "Grass", "Plants", "PlainB", "FrameB", "Rubble"]
M = "MI_Medieval_Modular_"
# 원본 재질 → (그림, 넷으로 나눈 칸)
PLACE = {"MI_tkokecnya": ("Plaster", None), M + "Wall_udsreafdw_2K": ("Pair", None), M + "Wall_uewiaiqdw_2K": ("Tall", None), M + "Wall_uewibaydw_2K": ("Wide", None), M + "Wall_udsrededw_2K": ("Plain", None),
         M + "Door_ueoqaewdw_2K": ("Door", None), M + "Door_ueoqceudw_2K": ("BigDoor", None), M + "Gable_udsreiudw_2K": ("Gable", None), "MI_Modular_Building_Door_xd4ffcpdw_2K": ("Gate", None), M + "Corner_Wall_ueoidegdw_2K": ("Frame", None),
         "MI_Weathered_Wood_Slate_Roof_sjelciga_2K": ("Slate", None), "MI_Roof_Tiles_tlmmdikg_2K": ("Tile", None), "MI_Mossy_Stone_Wall_ukhgdfyga_2K": ("Stone", None), "MI_Old_Stone_Well_ufhoagrfa_4K": ("Well", None), "MI_Japanese_Wooden_Well_Roof_ui2jbif_4K": ("WellRoof", None),
         "MI_Wooden_Barrel_uc2ichvqx_2K": ("House", 0), "MI_Old_Wooden_Carafe_udzjebtfa_2K": ("House", 1), "MI_Old_Wooden_Trough_ugrxdbsfa_2K": ("House", 2), "MI_Old_Wooden_Bench_uchpfjefa_2K": ("House", 3),
         "MI_Old_Wooden_Bench_udlufetqx_2K": ("Yard", 0), "MI_Wooden_Wheel_ugciag2ga_2K": ("Yard", 1), "MI_Blacksmith_Anvil_uckmegpfa_2K": ("Yard", 2), "MI_Old_Metal_Pot_ufljdc2fa_2K": ("Yard", 3),
         "MI_Campfire_uenpfeifa_2K": ("Grave", 0), "MI_Chopped_Wood_Pile_rlCaz_2K": ("Grave", 1), "MI_Old_Gravestone_wjuvdfeqx_2K": ("Grave", 2), "MI_Mossy_Gravestone_wjuvdeuqx_2K": ("Grave", 3),
         "MI_Round_Hay_Bale_rlCay_2K": ("Field", 0), "MI_Modular_Fence_ufflaitdw_2K": ("Field", 1), "MI_BlackAlder_Trunk_02": ("Field", 2), "MI_Burnt_Firewood_Pack_udyjbjxva_2K": ("Field", 3),
         "MI_BlackAlder_Tileable": ("Bark", None), "MI_BlackAlder_TwoSided": ("Leaves", None),
         "MI_BlackAlder_Sapling_TwoSided_SM_BlackAlder_Sapling_01": ("Grass", 3),
         "MI_vgztealha": ("Plants", 0), "flower_02_04_Mat_flower_02_04": ("Plants", 1), "flower_05_05_Mat_flower_05_05": ("Plants", 2)}
# 오리나무들은 저마다 뭉개진 그림을 구워 갖고 있어, 첫 UV로 원래의 잎과 껍질 그림을 함께 쓴다
ALDER = {"_Tileable": ("Bark", None), "_TwoSided": ("Leaves", None), "_Trunk": ("Field", 2)}
CUT = ("Leaves", "Grass", "Plants")


def tileable(p, box):
    """그림의 네모에서 끝과 끝을 섞어 이어 붙는 그림을 만든다."""
    u0, v0, u1, v1 = (int(v * SIZE) for v in box)
    crop = p[v0:v1, u0:u1]
    for axis in (0, 1):
        n = crop.shape[axis]
        w = n // 6
        crop = np.moveaxis(crop, axis, 0)
        t = np.linspace(0, 1, w).reshape(-1, 1, 1)
        t = t * t * (3 - 2 * t)
        crop = np.concatenate([crop[n - w:] * (1 - t) + crop[:w] * t, crop[w:n - w]])
        crop = np.moveaxis(crop, 0, axis)
    # 1024로 늘인다
    for axis in (0, 1):
        n = crop.shape[axis]
        at = np.arange(SIZE) * n / SIZE
        i = at.astype(int)
        f = (at - i).reshape((-1, 1, 1) if axis == 0 else (1, -1, 1))
        crop = np.take(crop, i, axis) * (1 - f) + np.take(crop, (i + 1) % n, axis) * f
    return crop


def quilt(p, color=False):
    """성벽 그림에서 뭉개지지 않은 네 조각을 부드럽게 겹쳐 끝과 끝이 이어지는 한 장으로 엮는다. 한 장이 3.3m쯤이다."""
    patches = ((48, 768, 492, 1008), (604, 750, 985, 1012), (52, 30, 402, 285), (728, 455, 1004, 700))
    cols, rows, wide, high = 3, 4, 420, 300
    total, weight = np.zeros((SIZE, SIZE, p.shape[2])), np.zeros((SIZE, SIZE, 1))
    ramp = lambda n, w: ease(0, w, np.minimum(np.arange(n), np.arange(n)[::-1]) + 0.5)
    mask = (ramp(high, 34)[:, None] * ramp(wide, 60)[None])[..., None] + 1e-6
    for r in range(rows):
        for c in range(cols):
            x0, y0, x1, y1 = patches[(0, 1, 3, 2, 0, 1, 1, 3, 0, 1, 2, 0)[r * cols + c]]
            i = np.linspace(y0, y1 - 1, high).astype(int)
            j = np.linspace(x0, x1 - 1, wide).astype(int)
            at = (np.arange(high) + r * SIZE // rows) % SIZE
            to = (np.arange(wide) + c * SIZE // cols + 97 * r) % SIZE
            total[at[:, None], to] += p[i[:, None], j] * mask
            weight[at[:, None], to] += mask
    p = total / weight
    if color:  # 허옇게 뭉친 데가 3m마다 되풀이되어 보이지 않게 고르고 누른다
        light = p[..., :3] @ (0.3, 0.59, 0.11)
        p[..., :3] *= (np.clip(light.mean() / soften(light, 16), 0.5, 1.4) ** 0.7)[..., None]
        light = p[..., :3] @ (0.3, 0.59, 0.11)
        top = light.mean() * 1.3
        p[..., :3] *= (np.where(light > top, top + 0.2 * (light - top), light) / np.maximum(light, 1e-6))[..., None]
    return p


def bleed(p):
    """투명한 데에 가까운 잎의 색을 번지게 한다. 비워 두면 먼 잎의 가장자리가 검어진다."""
    alpha = p[..., 3:]
    levels = [np.dstack([p[..., :3] * (alpha > 0.5), alpha > 0.5])]
    while levels[-1].shape[0] > 1:
        a = levels[-1]
        levels.append((a[::2, ::2] + a[1::2, ::2] + a[::2, 1::2] + a[1::2, 1::2]) / 4)
    fill = levels[-1][..., :3] / np.maximum(levels[-1][..., 3:], 1e-6)
    for a in levels[-2::-1]:
        fill = fill.repeat(2, 0).repeat(2, 1)
        w = np.minimum(a[..., 3:] * 4, 1)
        fill = fill * (1 - w) + a[..., :3] / np.maximum(a[..., 3:], 1e-6) * w
    return np.dstack([np.where(alpha > 0.5, p[..., :3], fill), alpha])


def weave(f, seed, tall=1):
    """끝과 끝이 이어지는 잡음 한 장, -1..1. 가로로 f칸, 세로로 f × tall칸이다."""
    g = max(1, round(f * tall))
    table = np.random.default_rng(seed).uniform(-1, 1, (g, f))
    x, y = np.arange(SIZE) * f / SIZE, np.arange(SIZE) * g / SIZE
    i, j = x.astype(int), y.astype(int)
    u, v = (ease(0, 1, t) for t in (x - i, y - j))
    top = table[j][:, i] * (1 - u) + table[j][:, (i + 1) % f] * u
    low = table[(j + 1) % g][:, i] * (1 - u) + table[(j + 1) % g][:, (i + 1) % f] * u
    return top * (1 - v[:, None]) + low * v[:, None]


def cloud(f, seed, octaves=6):
    return sum(weave(f * 2 ** k, seed + k) * 0.55 ** k for k in range(octaves)) / 1.9


def soften(p, r):
    """반지름 r픽셀의 가우스 흐림."""
    k = np.fft.fftfreq(SIZE)
    g = np.exp(-2 * (math.pi * r) ** 2 * (k[:, None] ** 2 + k[: SIZE // 2 + 1][None] ** 2))
    return np.fft.irfft2(np.fft.rfft2(p) * g, (SIZE, SIZE))


def fade(base, keep, by):
    """채도를 keep만큼만 남기고 by를 곱한다."""
    grey = (base[..., :3] @ (0.3, 0.59, 0.11))[..., None]
    base[..., :3] = np.clip((grey + (base[..., :3] - grey) * keep) * by, 0, 1)


def laths(out, seed):
    """회반죽 밑의 욋가지: 가로로 박은 쪼갠 널과 그 사이의 어둠."""
    base, skin = out["Dark"]
    v = (np.arange(SIZE)[:, None] * 26 / SIZE + 0.10 * weave(5, seed)) % 1
    at = ((np.arange(SIZE)[:, None] * 26 / SIZE + 0.10 * weave(5, seed)).astype(int) * 131 + np.arange(SIZE)[None]) % SIZE
    wood_ = np.rot90(base)[np.arange(SIZE)[:, None], at]
    bump = np.rot90(skin)[np.arange(SIZE)[:, None], at].copy()
    slat = ease(0.0, 0.10, v) * (1 - ease(0.62, 0.72, v))
    bump[..., 0] = 0.5
    bump[..., 1] = 0.5 + 0.38 * ((v < 0.14).astype(float) - ((v > 0.56) & (v < 0.72)))
    bump[..., 2] = 0.9
    color = wood_[..., :3] * (0.85, 0.82, 0.76) * (0.10 + 0.95 * slat)[..., None]
    return color, bump


def ruin(base, skin, under, seed, lost, tile=2):
    """흰 회벽을 수십 년 묵힌다: 때와 금과 흘러내린 자국을 얹고, `lost`만큼 떨어져 나간 자리에 `under`를 드러낸다. 나무는 잿빛으로 바랜다."""
    base, skin = base.copy(), skin.copy()
    rgb = base[..., :3]
    light = rgb @ (0.3, 0.59, 0.11)
    chroma = rgb.max(2) - rgb.min(2)
    white = soften(ease(0.40, 0.55, light) * (1 - ease(0.10, 0.20, chroma)), 2.5)
    solid = ease(0.45, 0.75, white)
    # 바랜 나무
    old = rgb.copy()
    grey = light[..., None]
    old = (grey + (old - grey) * 0.55) * (0.80 + 0.20 * cloud(6, seed + 40))[..., None] * (0.86, 0.86, 0.84)
    # 때 묻은 회반죽
    dirt = cloud(3, seed)
    run = 0.6 * weave(44, seed + 11, 0.12) + 0.4 * weave(90, seed + 12, 0.08)
    grime = np.clip(0.42 + 0.55 * dirt + 0.35 * run * ease(-0.3, 0.5, dirt), 0, 1)[..., None]
    wall = rgb * ((0.76, 0.735, 0.68) + grime * (np.array((0.40, 0.375, 0.32)) - (0.76, 0.735, 0.68)))
    wall *= (1 + 0.10 * cloud(24, seed + 20, 4))[..., None]
    # 잔금
    def line_(field, wide):  # 0을 지나는 데에서 몇 픽셀 안인지
        slope_ = np.hypot(*np.gradient(field))
        return 1 - ease(wide * 0.4, wide, np.abs(field) / np.maximum(slope_, 1e-3))
    thin = np.maximum(line_(cloud(3, seed + 60, 6), 1.9), line_(cloud(5, seed + 70, 6), 1.3)) * ease(-0.05, 0.3, cloud(3, seed + 80, 2))
    wall *= (1 - 0.6 * thin)[..., None]
    # 떨어져 나간 데. 잿빛 겉칠이 먼저 벗겨지고 속의 누런 흙이 테를 두른다
    field = cloud(3, seed + 90, 7)
    level = np.quantile(field[solid > 0.5], 1 - lost) if (solid > 0.5).any() else 9
    coat = ease(level - 0.115, level - 0.10, field) * solid
    gone = ease(level - 0.008, level + 0.008, field) * solid
    wall = wall * (1 - coat[..., None]) + coat[..., None] * (0.315, 0.278, 0.225) * (1 + 0.45 * cloud(30, seed + 21, 4))[..., None]
    color, bump = under
    if tile != 1:
        at = (np.arange(SIZE) * tile) % SIZE
        color, bump = halve_free(color, tile)[at][:, at], halve_free(bump, tile)[at][:, at]
    lip = soften(1 - gone, 7)
    drop = np.clip(1.25 * np.roll(soften(1 - gone, 5), 9, 0) + 0.7 * lip, 0, 1)  # 위쪽 테의 그늘
    deep = color * (1 - 0.72 * drop)[..., None]
    wall = wall * (1 - gone[..., None]) + deep * gone[..., None]
    base[..., :3] = np.clip(old * (1 - solid[..., None]) + wall * solid[..., None], 0, 1)
    # 겉의 굴곡: 떨어진 테와 벗겨진 테가 두께를 갖는다
    height = soften(1 - gone, 1.3) * 5.0 + soften(1 - coat, 1.0) * 1.5 - thin * 1.2
    dx, dy = (np.roll(height, -1, k) - np.roll(height, 1, k) for k in (1, 0))
    skin = skin * (1 - gone[..., None]) + bump[..., :3] * gone[..., None]
    skin[..., 0] = np.clip(skin[..., 0] - dx * 0.20, 0.06, 0.94)
    skin[..., 1] = np.clip(skin[..., 1] + dy * 0.20, 0.06, 0.94)
    skin[..., 2] = np.clip(np.maximum(skin[..., 2], 0.82 * solid), 0, 1)
    return base, skin


def standing(slot):
    """그림의 점마다 벽에서 아래인 쪽: 0 그림의 아래, 1 왼쪽, 2 위, 3 오른쪽. 그만큼 왼쪽으로 90도씩 돌리면 바로 선다."""
    m = WALLS[slot][0]
    m = m[m.n[:, 0, 2] > 0.6]
    e, d = m.p[:, 1:, :2] - m.p[:, :1, :2], m.u[:, 1:] - m.u[:, :1]
    area = e[:, 0, 0] * e[:, 1, 1] - e[:, 1, 0] * e[:, 0, 1]
    up = (d[:, 1] * e[:, 0, :1] - d[:, 0] * e[:, 1, :1]) * np.sign(area)[:, None]  # 벽에서 오를 때 그림에서 가는 쪽
    way = np.where(np.abs(up[:, 0]) > np.abs(up[:, 1]), np.where(up[:, 0] > 0, 1, 3), np.where(up[:, 1] > 0, 2, 0))
    out = np.full((SIZE, SIZE), np.bincount(way, np.abs(area), 4).argmax())
    for k, t in zip(way, m.u * SIZE):
        (x0, y0), (x1, y1) = np.clip(np.floor(t.min(0) - 2), 0, SIZE).astype(int), np.clip(np.ceil(t.max(0) + 2), 0, SIZE).astype(int)
        y, x = np.mgrid[y0:y1, x0:x1] + 0.5
        side_ = np.stack([(b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) for a, b in zip(t, np.roll(t, -1, 0))])
        out[y0:y1, x0:x1][(side_ >= -2).all(0) | (side_ <= 2).all(0)] = k
    return out


def rolled(base, skin, k):
    """그림 한 쌍을 왼쪽으로 90도씩 k번 돌린다. 법선도 함께 돈다."""
    base, skin = np.rot90(base, k).copy(), np.rot90(skin, k).copy()
    for _ in range(k % 4):
        skin[..., 0], skin[..., 1] = 1 - skin[..., 1], skin[..., 0].copy()
    return base, skin


def halve_free(p, tile):
    """되풀이해 줄여 읽기 전에 그만큼 흐린다."""
    return np.dstack([soften(p[..., k], 0.45 * tile) for k in range(p.shape[2])])


# 때와 햇볕에 바랜 살림: 원본 재질의 이름 → (남길 채도, 곱할 색)
FADED = {"MI_Chopped_Wood_Pile": (0.35, (0.50, 0.49, 0.46)), "MI_Round_Hay_Bale": (0.28, (0.56, 0.55, 0.50)), "MI_Old_Wooden_Trough": (0.30, (0.55, 0.55, 0.52)), "MI_Old_Wooden_Carafe": (0.45, (0.66, 0.66, 0.63)), "MI_Old_Wooden_Bench_uch": (0.45, (0.70, 0.70, 0.67)),
         "MI_Campfire": (0.35, (0.62, 0.62, 0.62)), "MI_Wooden_Wheel": (0.5, (0.72, 0.71, 0.68)), "MI_Japanese_Wooden_Well_Roof": (0.42, (0.80, 0.82, 0.80)), "MI_Roof_Tiles": (0.55, (0.86, 0.86, 0.84)), "MI_Weathered_Wood_Slate": (0.8, (0.92, 0.92, 0.90)),
         "MI_Modular_Building_Door": (0.5, (0.78, 0.78, 0.75)), M + "Door_ueoqceudw": (0.6, (0.9, 0.9, 0.9)), "MI_Wooden_Barrel": (0.6, (0.95, 0.95, 0.93)),
         "MI_vgztealha": (0.55, (0.72, 0.70, 0.58)), "flower_02": (0.5, (0.72, 0.68, 0.60)), "MI_BlackAlder_TwoSided": (0.45, (1.05, 0.90, 0.62)), "MI_BlackAlder_Sapling": (0.5, (0.95, 0.84, 0.60)), "flower_05": (0.6, (0.8, 0.78, 0.7))}


def surfaces(a):
    """그림의 쌍을 모두 만든다."""
    out = {}
    for name, (slot, cell) in PLACE.items():
        base, skin = a.surface(name)
        if name in ("MI_Modular_Fence_ufflaitdw_2K", "MI_Old_Gravestone_wjuvdfeqx_2K"):  # 바닥 가까이의 붉은색은 위험의 표시라 뺀다
            grey = base[..., :3] @ (0.3, 0.59, 0.11)
            base[..., :3] = grey[..., None] * (1.10, 0.98, 0.82) * 0.75 + base[..., :3] * 0.12
        if name.startswith("MI_Old_Stone_Well"):  # 이 마을의 돌은 잿빛이다
            grey = base[..., :3] @ (0.3, 0.59, 0.11)
            base[..., :3] = (base[..., :3] * 0.4 + grey[..., None] * 0.6 * (1.0, 0.98, 0.93)) * 0.8
        if name.startswith("MI_Modular_Building_Door"):
            base[..., :3] *= 0.75
        if name.startswith((M + "W", M + "D", M + "C", M + "G", "MI_tkokecnya")):  # 흰 벽이 저녁 빛에 하얗게 날아가지 않게 한다
            base[..., :3] *= 0.80
        if name.endswith("Corner_Wall_ueoidegdw_2K"):  # 눈에 띄는 얼룩 하나가 벽마다 되풀이되어 옆의 회반죽으로 덮는다
            x, y = np.ogrid[-1:1:99j, -1:1:80j]
            soft = ease(0, 0.25, 1 - np.maximum(np.abs(x), np.abs(y)))[..., None]
            for p in (base, skin):
                p[456:555, 268:348] = p[456:555, 268:348] * (1 - soft) + p[456:555, 170:250] * soft
        if name.endswith(("udsreafdw_2K", "uewiaiqdw_2K")):  # 덧문의 주황빛을 가라앉힌다
            grey = (base[..., :3] @ (0.3, 0.59, 0.11))[..., None]
            base[..., :3] = grey + (base[..., :3] - grey) * 0.6
        if name == "MI_vgztealha":  # 수국은 마른 채 매달렸다. 잎은 덩굴도 쓰므로 꽃의 파란 데만 바랜다
            dry = ease(-0.02, 0.10, base[..., 2] - base[..., 1])[..., None]
            grey = (base[..., :3] @ (0.3, 0.59, 0.11))[..., None]
            base[..., :3] = base[..., :3] * (1 - dry) + (base[..., :3] * 0.1 + grey * 0.9) * (0.95, 0.76, 0.56) * dry
        for key, (keep, by) in FADED.items():
            if name.startswith(key):
                fade(base, keep, by)
        if slot in CUT:
            base = bleed(base)
        if "Alder" in name or slot == "Plants":  # 껍질과 잎은 번들거리지 않는다
            skin[..., 2] = np.maximum(skin[..., 2], 0.88)
        if cell is None:
            out[slot] = (base, skin)
            continue
        sheet = out.setdefault(slot, (np.ones((SIZE, SIZE, 4)) * (0.3, 0.3, 0.25, 0 if slot in CUT else 1), np.ones((SIZE, SIZE, 3)) * (0.5, 0.5, 0.8)))
        half = SIZE // 2
        x, y = cell % 2 * half, cell // 2 * half
        sheet[0][y:y + half, x:x + half] = halve(base)
        sheet[1][y:y + half, x:x + half] = halve(skin)
    for slot, name, box, tone in (("Oak", "MI_Worn_Wooden_Beam_tgmsdc0fa_2K", (0.01, 0.0, 0.48, 1.0), (0.56, 0.58, 0.60)), ("Dark", "MI_Wooden_Bollard_tlttae1fa_2K", (0.02, 0.02, 0.54, 0.60), (0.95, 0.97, 1.0)),
                                  ("Iron", "MI_Blacksmith_Anvil_uckmegpfa_2K", (0.05, 0.05, 0.30, 0.25), (0.8, 0.8, 0.8))):
        base, skin = a.surface(name)
        base[..., :3] *= tone
        if slot == "Iron":  # 늘여 쓰는 그림이라 굴곡을 눌러야 나무껍질로 보이지 않는다
            skin = 0.35 * skin + 0.65 * np.array((0.5, 0.5, 0.55))
        fade(base, 0.55, 1.0)
        out[slot] = (tileable(base, box), tileable(skin, box))
    # 성벽과 드러난 막돌. 붉은 돌은 잿빛으로 누른다
    base, skin = a.surface("MI_Castle_Wall_sctv3_2K")
    fade(base, 0.38, (0.98, 0.98, 0.96))
    out["Rubble"] = (quilt(base, True), quilt(skin))
    rubble = tuple(p[..., :3] for p in out["Rubble"])
    lath = laths(out, 5)
    # 회벽: (떨어져 나간 몫, 밑의 것, 밑의 것을 되풀이하는 수)
    fresh = {k: out[k] for k in ("Plain", "Frame")}
    for k, (slot, share, under, tile) in enumerate((("Pair", 0.24, rubble, 1), ("Tall", 0.20, lath, 1), ("Wide", 0.22, rubble, 1), ("Plain", 0.17, rubble, 1), ("Door", 0.18, rubble, 1), ("Gable", 0.20, lath, 1), ("Frame", 0.22, lath, 1), ("PlainB", 0.42, rubble, 1), ("FrameB", 0.46, rubble, 1))):
        base, skin = fresh[slot[:-1]] if slot.endswith("B") else out[slot]
        way = standing(slot)
        done = [p.copy() for p in (base, skin)]
        for turn in np.unique(way):
            for p, q in zip(done, rolled(*ruin(*rolled(base, skin, turn), under, 300 + 17 * k, share, tile), -turn)):
                p[way == turn] = q[way == turn]
        out[slot] = tuple(done)
    # 등불의 유리가 쓰는 네모는 맑게 둔다
    base, skin = out["Plaster"]
    y, x = np.mgrid[:SIZE, :SIZE] / SIZE
    clean = (1 - ease(0.022, 0.034, np.maximum(np.abs(x - 0.035), np.abs(y - 0.035))))[..., None]
    old, bump = ruin(base, skin, rubble, 901, 0.20, 1)
    out["Plaster"] = (base * clean + old * (1 - clean), skin * clean + bump * (1 - clean))
    assert sorted(out) == sorted(SLOTS)
    return out


def picture_bytes(p, alpha, quality):
    with tempfile.TemporaryDirectory() as d:
        path = f"{d}/a.{'png' if alpha else 'jpg'}"
        p = np.clip(p, 0, 1)[..., :4 if alpha else 3]
        spec = oiio.ImageSpec(SIZE, SIZE, p.shape[2], oiio.UINT8)
        spec["compression"] = "zip:9" if alpha else f"jpeg:{quality}"
        spec["oiio:UnassociatedAlpha"] = 1
        spec["jpeg:subsampling"] = "4:4:4"
        image = oiio.ImageOutput.create(path)
        assert image.open(path, spec), oiio.geterror()
        assert image.write_image(p.astype("f4"))
        image.close()
        return Path(path).read_bytes()


def write(path, meshes, sheets):
    blob, views, accessors = bytearray(), [], []

    def view(data, target=None):
        blob.extend(b"\0" * (-len(blob) % 4))
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(data)} | ({"target": target} if target else {}))
        blob.extend(data)
        return len(views) - 1

    def accessor(a, kind, code, target, **more):
        accessors.append({"bufferView": view(a.tobytes(), target), "componentType": code, "count": len(a), "type": kind} | more)
        return len(accessors) - 1

    out = {"asset": {"version": "2.0", "generator": "village.py"}, "scene": 0, "meshes": [], "nodes": [], "materials": [], "textures": [], "images": []}
    for slot in SLOTS:
        if slot not in sheets:  # 함께 실리는 다른 GLB의 그림을 이름으로 빌린다
            out["materials"].append({"name": slot, "pbrMetallicRoughness": {"metallicFactor": 0}})
            continue
        base, skin = sheets[slot]
        cut = slot in CUT
        for name, data, alpha in ((slot, base, cut), (slot + "Skin", encode(np.clip(skin, 0, 1)), False)):
            out["textures"].append({"source": len(out["images"])})
            out["images"].append({"name": name, "mimeType": "image/png" if alpha else "image/jpeg", "bufferView": view(picture_bytes(data, alpha, 54 if name.endswith("Skin") else 74))})
        k = len(out["textures"]) - 2
        out["materials"].append({"name": slot, "pbrMetallicRoughness": {"baseColorTexture": {"index": k}, "metallicFactor": 0}, "normalTexture": {"index": k + 1}} | ({"alphaMode": "MASK", "alphaCutoff": 0.333, "doubleSided": True} if cut else {}))
    out["materials"].append({"name": "Earth", "pbrMetallicRoughness": {"metallicFactor": 0}})
    for name, mesh in meshes.items():
        # 넓이가 없는 세모는 법선도 없다
        area = np.linalg.norm(np.cross(mesh.p[:, 1] - mesh.p[:, 0], mesh.p[:, 2] - mesh.p[:, 0]), axis=1)
        keep = area > 1e-9
        mesh = mesh[keep]
        length = np.linalg.norm(mesh.n, axis=2, keepdims=True)
        face = np.cross(mesh.p[:, 1] - mesh.p[:, 0], mesh.p[:, 2] - mesh.p[:, 0])[:, None]
        mesh.n = np.where(length > 0.5, mesh.n / np.maximum(length, 1e-9), face / np.maximum(np.linalg.norm(face, axis=2, keepdims=True), 1e-12))
        primitives = []
        for m in np.unique(mesh.m):
            pick = mesh.m == m
            shade = np.round(np.clip(mesh.c[pick], 0, 1) * 63) * 4 + 3 * (mesh.c[pick] > 0.99)  # 이웃한 정점이 합쳐지게 성기게 나눈다
            corner = np.concatenate([mesh.p[pick], mesh.n[pick], mesh.u[pick], shade], 2).reshape(-1, 11).astype("f4")
            unique, index = np.unique(np.round(corner, 5), axis=0, return_inverse=True)
            unique[:, 3:6] /= np.linalg.norm(unique[:, 3:6], axis=1, keepdims=True)
            attributes = {"POSITION": accessor(unique[:, :3], "VEC3", 5126, 34962, min=unique[:, :3].min(0).tolist(), max=unique[:, :3].max(0).tolist()),
                          "NORMAL": accessor(unique[:, 3:6], "VEC3", 5126, 34962), "TEXCOORD_0": accessor(unique[:, 6:8], "VEC2", 5126, 34962)}
            paint = np.full((len(unique), 4), 255, "u1")
            paint[:, :3] = np.clip(unique[:, 8:11], 0, 255)
            attributes["COLOR_0"] = accessor(paint, "VEC4", 5121, 34962, normalized=True)
            small = len(unique) < 65536
            primitives.append({"attributes": attributes, "indices": accessor(index.reshape(-1).astype("<u2" if small else "<u4"), "SCALAR", 5123 if small else 5125, 34963), "material": int(m)})
        out["nodes"].append({"name": name, "mesh": len(out["meshes"])})
        out["meshes"].append({"name": name, "primitives": primitives})
    out |= {"scenes": [{"nodes": list(range(len(out["nodes"])))}], "bufferViews": views, "accessors": accessors, "buffers": [{"byteLength": len(blob) + -len(blob) % 4}]}
    blob.extend(b"\0" * (-len(blob) % 4))
    head = json.dumps(out, separators=(",", ":")).encode()
    head += b" " * (-len(head) % 4)
    Path(path).write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(head) + len(blob)) + struct.pack("<I4s", len(head), b"JSON") + head + struct.pack("<I4s", len(blob), b"BIN\0") + blob)


def build(a, b):
    global WALLS, FOOTING, PIER, GATE, BEAMS, LOGS
    scan = "S_Medieval_Modular_"
    corner = a.mesh(scan + "Corner_Wall_ueoidegdw")
    # 모서리 벽의 두 면을 펴서 2 × 2의 반듯한 벽으로 만든다
    near = corner.p.mean(1)
    front = corner[(near[:, 2] > -0.2) & (near[:, 0] > 0.0)].crop(0, 1, 0, 2)
    left = corner[(near[:, 0] < 0.2) & (near[:, 2] < 0.0)].spin(90).crop(-1, 0, 0, 2)
    WALLS = {"Pair": (smooth(a.mesh(scan + "Wall_udsreafdw"), 50, 700), 3), "Tall": (smooth(a.mesh(scan + "Wall_uewiaiqdw"), 50, 450), 1), "Wide": (smooth(a.mesh(scan + "Wall_uewibaydw"), 50, 550), 2), "Plain": (a.mesh(scan + "Wall_udsrededw"), 2),
             "Door": (smooth(a.mesh(scan + "Door_ueoqaewdw"), 50, 1000), 1.5), "BigDoor": (smooth(a.mesh(scan + "Door_ueoqceudw"), 50, 480), 3), "Gable": (smooth(a.mesh(scan + "Gable_udsreiudw"), 50, 800).move(0.02, 0, 0), 4.3), "Frame": (join([left, front]).move(1, 0, 0), 2)}
    WALLS["Plain"] = (smooth(WALLS["Plain"][0], 50, 340), 2)
    WALLS["Frame"] = (smooth(WALLS["Frame"][0], 50, 440), 2)
    for name in ("Plain", "Frame"):
        m = WALLS[name][0]
        WALLS[name + "B"] = (Mesh(m.p, m.n, m.u, SLOTS.index(name + "B")), 2)
    stone = a.mesh("S_Mossy_Stone_Wall")
    FOOTING = smooth(stone, 60, 420).scale(1, 1 / 0.86, 0.75)
    lo, hi = FOOTING.bounds()
    FOOTING = FOOTING.scale(3.1 / (hi[0] - lo[0]), 1, 1)
    PIER = smooth(FOOTING, 60, 110)
    FOOTING = smooth(FOOTING, 60, 190)
    GATE = a.mesh("S_Modular_Building_Door").move(-1.55, 0, 0)

    def unit(m):
        m = m.foot()
        lo, hi = m.bounds()
        return m.scale(*(1 / (hi - lo)))
    raw = a.mesh("S_Worn_Wooden_Beam")
    BEAMS = [unit(smooth(raw, 50, 76)), unit(smooth(raw, 50, 180)), unit(raw)]
    pole = a.mesh("S_Modular_Fence_ufflaitdw_lod3_Var1")
    LOGS = [unit(smooth(pole, 60, 80)), unit(smooth(pole, 60, 260)), unit(smooth(pole, 60, 900))]
    A = lambda name, scale=1.0, target=None, **more: (lambda m: smooth(m, 60, target) if target and target < len(m.p) else m)(a.mesh(name, scale, **more)).foot()
    B = lambda name, scale, target: smooth(b.mesh(name, scale), 45, target)
    out = {"VilHouse": house(), "VilBarn": barn(), "VilCottage": cottage(), "VilStable": stable(), "VilChurch": church(), "VilTower": tower(), "VilWallHouse": wall_house()}
    out |= {"VilDeck": deck(), "VilRow": narrow(), "VilBucket": bucket(), "VilPlate": plate(), "VilLadder": ladder(),
            "VilPost": beam((0, 0, 0), (0, 4, 0), 0.24, 0.24, up=(0, 0, 1), detail=2), "VilBrace": log((0, 0, 0), (0, 4, 0), 0.075, detail=2)}
    out["VilStairs"] = wood(B("merdiven.002", 0.01, 5000), "Oak", split=True).foot()
    rail = b.mesh("merdiven2.001", 0.01)
    label = pieces(rail)
    # 마루의 모퉁이 난간에서 곧은 한쪽만 쓴다
    rail = join([rail[label == k] for k in range(label.max() + 1) if rail.p[label == k][..., 2].max() < -0.35])
    out["VilRail"] = wood(smooth(rail, 45, 2600).scale(1.4), "Oak", split=True).foot()
    crank = B("S_Old_Well_Crank", 0.01, 4200)
    out["VilCrank"] = wood(crank, "Dark", split=True).foot()
    out |= {"VilStoneWall": A("S_Mossy_Stone_Wall"), "VilWell": well(a), "VilBarrel": A("S_Wooden_Barrel", 1.65, 2600), "VilCarafe": A("S_Old_Wooden_Carafe", 1.6), "VilTrough": A("S_Old_Wooden_Trough", 1, 4000).spin(90), "VilBench": A("S_Old_Wooden_Bench_uchp", 1, 2500).spin(90),
            "VilSettle": A("S_Old_Wooden_Bench_udlu", 1, 4500), "VilHay": A("S_Round_Hay_Bale", 1, 2600), "VilAnvil": A("S_Blacksmith_Anvil", 1.4, 4500), "VilPot": A("S_Old_Metal_Pot", 2.9, 3000), "VilWoodpile": A("S_Chopped_Wood_Pile", 1.1, 3600),
            "VilGrave": A("S_Old_Gravestone", 0.8), "VilCross": A("S_Mossy_Gravestone", 1.5), "VilFence": A("S_Modular_Fence_ufflaitdw_lod3_Var2", 1, 2600)}
    fire = [a.mesh("S_Burnt_Firewood", 4).move(0, 0.16, 0).spin(12, "z").move(0.02, 0, z).spin(q) for z, q in ((0.12, 0), (0.12, 120), (0.1, 240))]
    out["VilCampfire"] = join([A("S_Campfire", 1.2, 3000)] + [smooth(m, 60, 600) for m in fire])
    out["VilWheel"] = A("S_Wooden_Wheel", 1, 4500).spin(90, "x").foot()
    # 담 끝: 스캔의 막힌 두 끝을 맞붙여 짧은 기둥을 만든다
    out["VilStoneEnd"] = join([stone.crop(-2, -1.12, -1, 2).move(1.14, 0, 0), stone.crop(1.12, 2, -1, 2).move(-1.14, 0, 0)]).scale(0.85, 1.1, 1.15).foot()
    out["VilArch"] = GATE.move(0, 0, 0.075)
    out["VilLogs"] = wood(smooth(b.mesh("ahır", 0.01), 50, 5000), "Dark", split=True).foot()
    shrine = smooth(b.mesh("vcyraiyga_tier_2", 0.012), 45, 5000)
    lid = shrine.p[..., 1].mean(1) > 0.54
    out["VilShrine"] = join([wood(shrine[lid], "Dark", "x"), wood(shrine[~lid], "Oak", "y")]).foot()
    lamp = b.mesh("street_lamp_3", 0.008)
    middle = lamp.p.mean(1)
    # 갓 밑의 넓은 여덟 면이 유리다
    glass = (middle[:, 1] > 1.974) & (middle[:, 1] < 2.179) & (np.abs(lamp.n[:, 0, 1]) < 0.4) & (np.linalg.norm(np.cross(lamp.p[:, 1] - lamp.p[:, 0], lamp.p[:, 2] - lamp.p[:, 0]), axis=1) > 0.008)
    assert glass.sum() == 16
    low, high = (np.unique(np.round(lamp.p[glass].reshape(-1, 3)[np.abs(lamp.p[glass].reshape(-1, 3)[:, 1] - y) < 0.002], 4), axis=0) for y in (1.974, 2.179))
    bars = [block(0.009, np.linalg.norm(t - f), 0.009, "Iron").turn(basis(t - f, (f[0], 0, f[2])), (f + t) / 2) for f in low for t in [high[np.argmin(np.linalg.norm(high[:, [0, 2]] / 0.107 - f[[0, 2]] / 0.063, axis=1))]]]
    out["VilLamp"] = join([wood(lamp[~glass], "Iron", "y")] + bars)
    out["VilLampGlass"] = fit(lamp[glass], "Plaster", CLEAR)
    out["VilMound"] = smooth(b.mesh("S_Mossy_Mounds", 0.01), 60)
    out["VilRocks"] = smooth(b.mesh("xjijdiz_tier_2", 0.01), 60)
    for name in ("VilMound", "VilRocks"):
        out[name] = fit(out[name].foot(), "Stone", (0.02, 0.02, 0.98, 0.98))
    tree = lambda name, scale: a.mesh(name, scale, skip=("Decoration",), sheet=0)
    out["VilTree"] = tree("SM_BlackAlder_Forest_05_PP", 0.9)
    out["VilTreeB"] = tree("SM_BlackAlder_Forest_04_PP", 0.69)
    # 병든 나무라 잎이 셋에 하나는 졌다
    for seed, name in enumerate(("VilTree", "VilTreeB")):
        m = out[name]
        leaf = m.m == SLOTS.index("Leaves")
        label = pieces(m[leaf])
        out[name] = join([m[~leaf], m[leaf][np.random.default_rng(seed).random(label.max() + 1)[label] < 0.66]])
    out |= {"VilSapling": A("SM_BlackAlder_Sapling_01", 2.0), "VilGrassA": clump(16, 9, 0.36), "VilGrassB": clump(7, 8, 0.30), "VilGrassC": clump(11, 9, 0.32),
            "VilHydrangea": hydrangea(), "VilLupin": lupin(A("flower_02_04", 1.6), 800), "VilDaisy": A("flower_05_05", 1.8)}
    age(out)
    out |= {"VilDeadTree": dead_tree(tree("SM_BlackAlder_Forest_04_PP", 0.78)), "VilWeeds": weeds(), "VilIvy": ivy(1.5, 2.0, 7, 420), "VilStoneWallB": tumbled(out["VilStoneWall"]), "VilStoneHeap": weather(heap(70, 0.95, 0.55, "Stone").foot(), damp=0.3, seed=800), "VilFenceB": rotten_fence()}
    out |= {f"VilRidge{k}": m for k, m in enumerate(ridges(b))}
    out |= {"VilCrag0": crag(13.5, 13.0, 90, 8), "VilCrag1": crag(9.5, 12.0, 95, 7), "VilCrag2": crag(6.2, 11.0, 97, 7), "VilBoulder": boulder()}
    out["VilCastle"], out["VilCastleLights"], out["VilCastleCrag"] = castle()
    out["VilGround"] = ground()
    # 뒤에 더한 것은 제 주사위를 따로 굴린다. 앞의 모형과 그림이 한 점도 달라지지 않는다.
    global rng
    kept, rng = rng, np.random.default_rng(900)
    for seed, (name, m) in enumerate((("VilSling", sling()), ("VilLoad", load()), ("VilGear", gear()))):
        out[name] = weather(refine(m, 0.3), damp=0, green=0.35, seed=2000 + 10 * seed)
    rng = kept
    del out["VilPlate"]  # 이제 쓰지 않지만, 짓지 않으면 뒤의 주사위가 밀린다
    return out


def age(out):
    """살림마다 때를 입히고 부순다. 집은 지을 때 이미 묵혔고, 널길은 디디는 윗면이 그대로다."""
    done = ("VilHouse", "VilBarn", "VilCottage", "VilStable", "VilChurch", "VilTower", "VilWallHouse", "VilLampGlass")
    out["VilBarrel"] = split_barrel(out["VilBarrel"])
    out["VilWheel"] = spokeless(out["VilWheel"])
    out["VilGrave"] = out["VilGrave"].spin(6.5, "z").spin(-4, "x").move(0, -0.03, 0)
    out["VilCross"] = out["VilCross"].spin(-7.5, "z").spin(5, "x").move(0, -0.04, 0)
    out["VilFence"] = out["VilFence"].spin(1.5, "z").spin(4, "x").foot()
    out["VilHay"] = slumped(out["VilHay"])
    for seed, (name, m) in enumerate(out.items()):
        if name in done:
            continue
        leafy = name.startswith(("VilTree", "VilSapling", "VilGrass", "VilHydrangea", "VilLupin", "VilDaisy"))
        if leafy:
            tone_ = 0.72 + 0.28 * noise((m.p[..., 0] + m.p[..., 2]) * 1.7, m.p[..., 1] * 1.7, seed)
            m.c *= tone_[..., None]
            continue
        deck_ = name in ("VilDeck", "VilRow", "VilBucket", "VilPlate", "VilStairs", "VilRail", "VilLadder", "VilPost", "VilBrace")
        fine = refine(m, 0.35)
        lo, hi = fine.bounds()
        out[name] = weather(fine, damp=0 if deck_ or name == "VilLamp" else min(0.5, 0.45 * (hi[1] - lo[1])), green=0.45 if deck_ or name in ("VilAnvil", "VilPot", "VilLamp") else 0.9, seed=1000 + 10 * seed)
    # 식은 재에서 풀이 돋았다
    out["VilCampfire"] = join([out["VilCampfire"].tint(0.66, 0.67, 0.70)] + [tuft(8, 0.28, 0.08).move(x, 0.08, z) for x, z in ((0.2, 0.3), (-0.45, 0.1), (0.5, -0.3), (-0.1, -0.45))])


def split_barrel(m):
    """널 몇 장이 빠져 속이 보이는 통."""
    m = refine(m, 0.08)
    middle = m.p.mean(1)
    q, y = np.degrees(np.arctan2(middle[:, 2], middle[:, 0])), middle[:, 1]
    r = np.hypot(middle[:, 0], middle[:, 2])
    slot = np.abs(q - 62) < 21 + 5 * noise(y * 9, y * 0, 3)
    gone = slot & (y > 0.13) & (y < 1.2) & (r > 0.12) & ~((np.abs(y - 0.32) < 0.03) | (np.abs(y - 0.66) < 0.03))
    m = m[~gone]
    # 안벽
    n, rows = 20, 4
    t = np.arange(n) * TAU / n
    inner = [(0.27 * (1 - 0.16 * (2 * j / rows - 1) ** 2) * math.cos(a), 0.05 + 0.86 * j / rows, 0.27 * (1 - 0.16 * (2 * j / rows - 1) ** 2) * math.sin(a)) for j in range(rows + 1) for a in t]
    faces = [(j * n + i, (j + 1) * n + i, (j + 1) * n + (i + 1) % n, j * n + (i + 1) % n)[::-1] for j in range(rows) for i in range(n) if not 38 < (i + 0.5) * 360 / n < 86]
    skin = quads(inner, faces)
    if (skin.n[:, 0] * skin.p.mean(1) * (1, 0, 1)).sum() > 0:
        skin = Mesh(skin.p[:, ::-1], -skin.n, skin.u, skin.m)
    base = quads([(0.23 * math.cos(a), 0.06, 0.23 * math.sin(a)) for a in t[::-1]] + [(0, 0.06, 0)], [(i, (i + 1) % n, n) for i in range(n)])
    stave = [block(0.085, 0.62, 0.018, "Dark").spin(4, "z").spin(70, "x").spin(25).move(0.42, 0.05, 0.36), block(0.08, 0.5, 0.018, "Dark").spin(82, "x").spin(-40).move(0.10, 0.02, 0.50)]
    return join([m, wood(skin, "Dark", "y").tint(0.30), wood(base, "Dark", "x").tint(0.25)] + stave)


def slumped(m):
    """썩어 한쪽으로 주저앉고 옆구리가 터진 건초 더미. 굴대는 x다."""
    m = refine(m, 0.14)
    x, y, z = np.moveaxis(m.p, 2, 0)
    v = y / 1.47
    low = 0.90 - 0.17 * ease(-0.5, 0.8, x + 0.25 * noise(z * 2, x * 0, 71))
    tear = np.exp(-(((x - 0.25) / 0.26) ** 2 + ((z - 0.42) / 0.30) ** 2)) * ease(0.35, 0.8, v)
    lump = 0.055 * noise(x * 4 + 3, y * 4 + z * 3, 72) + 0.03 * noise(x * 9, y * 9 - z * 8, 73)
    r = np.hypot(y - 0.73, z) + 1e-6
    wide = 1 + 0.17 * (1 - v) ** 2
    p = np.stack([x * (1 + 0.10 * (1 - v)) + lump, np.maximum((y + (y - 0.73) / r * lump) * low - 0.34 * tear, 0), (z + z / r * lump) * wide - 0.16 * tear], 2)
    m = smooth(Mesh(p, m.n, m.u, m.m), 75).tint(0.92)
    straw = [tuft(5, rng.uniform(0.2, 0.42), 0.05, tone=(0.80, 0.74, 0.60)).spin(rng.uniform(55, 88), "x").spin(rng.uniform(0, 360)) for _ in range(26)]
    spots = [(0.25 + rng.normal(0, 0.16), rng.uniform(0.65, 0.95), 0.48) if k < 9 else (rng.uniform(-0.8, 0.9), 0.03, rng.choice([-1, 1]) * rng.uniform(0.55, 0.9)) for k in range(26)]
    return join([m] + [t.move(*at) for t, at in zip(straw, spots)])


def spokeless(m):
    """살 셋이 부러진 바퀴. 바퀴통은 (0, 0.74)에 있다."""
    m = refine(m, 0.09)
    middle = m.p.mean(1)
    x, y = middle[:, 0], middle[:, 1] - 0.74
    r, q = np.hypot(x, y), np.degrees(np.arctan2(y, x)) % 360
    inside = (r > 0.17) & (r < 0.60)
    cut = np.zeros(len(r), bool)
    for a, b, near in ((62, 104, 0.24), (212, 236, 0.40)):
        cut |= inside & (q > a) & (q < b) & (r > near + 0.05 * noise(q * 0.4, q * 0, 5))
    return m[~cut]


def tumbled(m):
    """반이 허물어진 돌담."""
    m = refine(m.tint(1.0), 0.09)
    middle = m.p.mean(1)
    x, y = middle[:, 0], middle[:, 1]
    left = 0.80 - 0.62 * ease(-0.75, 0.45, x) + 0.10 * noise(x * 4, x * 0 + 3, 21)
    low = m[y < left]
    out = [low]
    for x in np.arange(-1.45, 1.5, 0.17):  # 허물어진 자리의 속돌
        top = 0.80 - 0.62 * ease(-0.75, 0.45, x) + 0.10 * noise(np.array(x * 4), np.array(3.0), 21)
        if top < 0.76:
            out += [chunk(0.24, 0.17, 0.24, "Stone").spin(rng.uniform(0, 90)).move(x, top - rng.uniform(0.02, 0.07), z) for z in (-0.12, 0.10)]
    out += [heap(26, 0.62, 0.22, "Stone").move(0.55, 0, 0.45), heap(16, 0.5, 0.16, "Stone").move(0.85, 0, -0.42)]
    return weather(join(out), damp=0.3, seed=810)


def rotten_fence():
    out = [log((-1.5, -0.1, 0), (-1.42, 1.12, 0.10), 0.075), log((1.46, -0.1, 0.02), (1.22, 0.80, -0.26), 0.07),
           log((-1.5, 0.88, 0.06), (0.10, 0.52, 0.05), 0.045), log((0.25, 0.07, 0.22), (1.6, 0.05, -0.12), 0.045), log((-1.45, 0.42, 0.04), (1.30, 0.06, 0.10), 0.05), log((-0.7, 0.03, 0.5), (0.0, 0.04, 0.28), 0.035)]
    grass = [tuft(9, rng.uniform(0.3, 0.6), 0.12).move(x, 0, rng.uniform(-0.1, 0.2)) for x in (-1.45, -0.8, 0.1, 0.8, 1.4)]
    return weather(join([refine(join(out), 0.3)] + grass), damp=0.35, seed=820)


def dead_tree(m):
    """잎이 다 진 구부러진 나무. 오리나무의 줄기와 가지를 비틀고 웃자란 끝을 부러뜨린다."""
    m = m[m.m != SLOTS.index("Leaves")]
    m = refine(m, 0.5)
    x, y, z = np.moveaxis(m.p, 2, 0)
    twist_ = np.radians(70) * y / 8
    lean = 0.55 * np.sin(y * 0.75) + 0.010 * y * y
    side_ = 0.38 * np.sin(y * 1.1 + 1.2) - 0.38 * math.sin(1.2)
    kink = 0.16 * noise(x * 1.7 + y, z * 1.7 + y * 1.3, 33) * ease(1.5, 4, y)
    p = np.stack([x * np.cos(twist_) - z * np.sin(twist_) + lean + kink, y * 0.90 + 0.1 * kink, x * np.sin(twist_) + z * np.cos(twist_) + side_ - kink], 2)
    m = smooth(Mesh(p, m.n, m.u, m.m), 60)
    # 부러진 가지는 밑동에서 끊긴다
    out = [m]
    for k in range(26):  # 잔가지
        tips = m.p.reshape(-1, 3)
        at = tips[rng.integers(len(tips))]
        if at[1] < 3:
            continue
        d = np.array((at[0], 0.6 * abs(at[0]) + 0.5, at[2])) + rng.normal(0, 0.8, 3)
        d /= np.linalg.norm(d)
        a = at
        for r in (0.018, 0.012, 0.007):
            b = a + d * rng.uniform(0.22, 0.42)
            out.append(beamlet(a, b, r))
            d = d + rng.normal(0, 0.35, 3)
            d /= np.linalg.norm(d)
            a = b
    m = join(out).tint(0.62, 0.62, 0.64)
    return weather(m, damp=1.2, seed=830)


def weeds():
    """키 큰 마른 잡초. 이삭이 고개를 숙였다."""
    out = [tuft(26, 0.55, 0.38), tuft(22, 0.95, 0.30)]
    for k in range(16):
        q, r = rng.uniform(0, TAU), 0.34 * rng.random() ** 0.5
        foot = np.array((r * math.cos(q), 0, r * math.sin(q)))
        high = rng.uniform(0.9, 1.45)
        d = np.array((math.cos(q), 0, math.sin(q))) * rng.uniform(0.10, 0.38)
        path = [foot + d * t * t + (0, high * t * (1 - 0.12 * t), 0) for t in (0, 0.4, 0.75, 1)]
        for a, b in zip(path, path[1:]):
            out.append(fit(beamlet(a, b, 0.0055), "Field", (0.05, 0.35, 0.15, 0.45)).tint(0.95, 0.90, 0.74))
        for t in np.linspace(0.72, 1, 6):
            at = foot + d * t * t + (0, high * t * (1 - 0.12 * t), 0)
            out.append(tuft(3, 0.13, 0.01, tone=(0.95, 0.84, 0.64)).spin(rng.uniform(0, 360)).move(*at))
    return join(out)


def main(hollow, abandoned, path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    a, b = Source(hollow), Source(abandoned)
    meshes = build(a, b)
    total = 0
    for name, m in meshes.items():
        lo, hi = m.bounds()
        reach = np.linalg.norm(m.p.reshape(-1, 3), axis=1).max()
        total += len(m.p)
        assert reach < (45 if name == "VilGround" else 33), (name, reach)
        print(f"{name:14} {len(m.p):6} {lo.round(2).tolist()} {hi.round(2).tolist()} {[(SLOTS + ['EARTH'])[k] for k in np.unique(m.m)]}")
        assert np.isfinite(m.p).all() and np.isfinite(m.u).all(), name
    assert total < 1_000_000, total
    write(path, meshes, surfaces(a))
    size = Path(path).stat().st_size
    print("삼각형", total, "크기", round(size / 1e6, 1), "MB")
    assert size < 46_000_000, size


if __name__ == "__main__":
    main(*sys.argv[sys.argv.index("--") + 1:][:3])
