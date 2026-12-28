"""새 1층의 산골 마을. 사용자가 준 두 스캔 모형에서 벽, 문, 살림, 나무를 떼어 집과 비계와 산을 짓는다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/village.py -- \\
    elderbloom_hollow.glb glb_abandoned_mountain_surrounded_village_blend.glb game/assets/scans/village.glb

- 뒤의 모형에는 그림이 없어 앞의 모형의 나무와 돌 그림을 실제 크기로 다시 입힌다.
- 그림 한 쌍은 색(× 그늘, 알파는 오린 자국)과 겉(R, G는 법선, B는 거칠기)이다. 게임의 그림 배열이 sRGB라 겉도 sRGB로 적어 둔다.
- 길이는 m, 위는 +y, 원점은 발밑의 가운데다. 널길(VilDeck, VilRow)은 원점이 윗면의 가운데고 길은 +x다.
- 마당의 진창길은 lane(z)가 정한다.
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
    def __init__(self, p, n, u, m):
        self.p, self.n, self.u = (np.asarray(a, float) for a in (p, n, u))
        self.m = np.broadcast_to(m, len(self.p)).copy()

    def __getitem__(self, keep):
        return Mesh(self.p[keep], self.n[keep], self.u[keep], self.m[keep])

    def turn(self, matrix, move=(0, 0, 0)):
        """3×3 행렬로 돌리고 늘인 뒤 옮긴다. 뒤집는 행렬이면 감긴 차례도 뒤집는다."""
        matrix = np.asarray(matrix, float)
        n = self.n @ np.linalg.inv(matrix)
        n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-12)
        out = Mesh(self.p @ matrix.T + move, n, self.u, self.m)
        if np.linalg.det(matrix) < 0:
            out.p, out.n, out.u = out.p[:, ::-1], out.n[:, ::-1], out.u[:, ::-1]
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
            data = np.concatenate([self.p, self.n, self.u], 2)[pick][rows, order]
            ab = data[:, 0] + (data[:, 1] - data[:, 0]) * (s[:, 0] / (s[:, 0] - s[:, 1]))[:, None]
            ac = data[:, 0] + (data[:, 2] - data[:, 0]) * (s[:, 0] / (s[:, 0] - s[:, 2]))[:, None]
            fans = [(data[:, 0], ab, ac)] if some == 1 else [(ab, data[:, 1], data[:, 2]), (ab, data[:, 2], ac)]
            for fan in fans:
                t = np.stack(fan, 1)
                n = t[..., 3:6] / np.maximum(np.linalg.norm(t[..., 3:6], axis=2, keepdims=True), 1e-12)
                parts.append(Mesh(t[..., :3], n, t[..., 6:], self.m[pick]))
        return join(parts)

    def crop(self, x0, x1, y0, y1):
        return self.clip((-1, 0, 0), -x0).clip((1, 0, 0), x1).clip((0, -1, 0), -y0).clip((0, 1, 0), y1)


def join(parts):
    parts = [p for p in parts if len(p.p)]
    return Mesh(*(np.concatenate([getattr(p, k) for p in parts]) for k in "pnum"))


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
    for s in SLOTS:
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
    return Mesh(co.reshape(-1, 3)[corner].reshape(-1, 3, 3), n.reshape(-1, 3, 3), u.reshape(-1, 3, 2), m)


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


# --- 벽과 지붕 -------------------------------------------------------------------

def side(mesh, degrees, out):
    """벽면의 자리(x는 밖에서 본 오른쪽, z는 바깥)를 건물의 한 면으로 옮긴다. 0은 +z, 90은 +x다."""
    return mesh.move(0, 0, out).spin(degrees)


def panel(name, x, y, w, h, crop=None, flip=False):
    """벽 조각 하나를 왼쪽 아래 (x, y)에서 w × h로 놓는다. crop은 조각에서 쓸 네모(x0, x1, y0, y1)다."""
    m, wide = WALLS[name]
    x0, x1, y0, y1 = crop or (0, wide, 0, 2)
    m = m.crop(x0, x1, y0, y1).move(-x0, -y0, 0).scale(w / (x1 - x0), h / (y1 - y0), 1)
    return (m.turn(np.diag([-1, 1, 1]), (w, 0, 0)) if flip else m).move(x, y, 0)


def row(names, x, y, w, h):
    """조각을 왼쪽부터 이어 폭 w를 채운다. 이름 앞의 -는 좌우를 뒤집는다는 뜻이다."""
    total = sum(WALLS[n.lstrip("-")][1] for n in names)
    out = []
    for n in names:
        wide = WALLS[n.lstrip("-")][1] * w / total
        out.append(panel(n.lstrip("-"), x, y, wide, h, flip=n[0] == "-"))
        x += wide
    return join(out)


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
    return [beam((x * (width / 2 + at), low, z * (depth / 2 + at)), (x * (width / 2 + at), high, z * (depth / 2 + at)), size, size, slot, (0, 0, 1), 1) for x in (-1, 1) for z in (-1, 1)]


def band(width, depth, y, h=0.18, slot="Oak"):
    """층이 만나는 데를 두른 들보. 벽에서 5cm 나온다."""
    x, z, t = width / 2 - 0.02, depth / 2 - 0.02, 0.14
    ends = [((-x, y, z), (x, y, z)), ((-x, y, -z), (x, y, -z)), ((x, y, -z), (x, y, z)), ((-x, y, -z), (-x, y, z))]
    return [beam(a, b, t, h, slot) for a, b in ends]


# 지붕 그림 한 장은 2m다. 줄의 아랫단이 그림에서 놓인 높이에 맞춰 진짜 단을 만든다
ROOFING = {"Slate": ((0.062, 0.228, 0.387, 0.540, 0.715, 0.897), 0.2, 0.030, 0.0), "Tile": ((0.055, 0.190, 0.350, 0.495, 0.637, 0.778, 0.915), 2 / 36, 0.026, 0.028)}


def slope(kind, width, long):
    """지붕의 한 비탈. x는 용마루를 따라 가운데가 0, y는 비탈에서 솟은 높이, z는 용마루에서 내려온 길이다. 평균 높이가 0이다."""
    rows, step, lip, wave = ROOFING[kind]
    shift = rows[-1] - long / 2  # 처마 끝이 한 줄의 아랫단에 오게 한다
    edges = sorted({max(0.0, min(long, (k + r - shift) * 2)) for k in range(-20, 20) for r in rows if -0.3 < (k + r - shift) * 2 <= long + 1e-6} | {0.0, long})
    n = max(1, round(width / step))
    x = np.linspace(-width / 2, width / 2, n + 1)
    drift = rng.random() * 0.9
    crest = wave * np.cos(TAU * 9 * (x / 2 + round(drift * 9) / 9 - 0.065))
    points, uv, faces = [], [], []
    for d0, d1 in zip(edges, edges[1:]):
        if d1 - d0 < 0.03:
            continue
        rough = 0.004 * rng.standard_normal(n + 1)
        ragged = (0.010 if d1 < long else 0.022) * rng.standard_normal(n + 1) * (kind == "Slate")
        first = len(points)
        # 윗단은 앞줄 밑으로 밀어 넣어 틈이 비치지 않게 한다
        for d, h in ((d0 - 0.09 * (d0 > 0), -lip / 2 - 0.012 * (d0 > 0)), (d1, lip / 2), (d1 - 0.004, -lip / 2 - 0.02)):
            down = d + ragged * (d > d0)
            points += np.stack([x, crest + rough * (kind == "Slate") + h, down], 1).tolist()
            uv += np.stack([x / 2 + round(drift * 9) / 9, np.full(n + 1, 0.0) + down / 2 + shift + (h < 0) * (d > d0) * 0.012], 1).tolist()
        for r in range(2):
            for i in range(n):
                a = first + r * (n + 1) + i
                faces.append((a, a + n + 1, a + n + 2, a + 1))
    return smooth(quads(points, faces, kind, uv), 50)


def fall(rise, run):
    """비탈의 자리를 세상으로 옮기는 행렬: 용마루에서 +z로 run만큼 가며 rise만큼 내려간다."""
    d = math.hypot(rise, run)
    return np.array([[1, 0, 0], [0, run / d, -rise / d], [0, rise / d, run / d]])


EAVE = 0.12  # 벽 끝에서 지붕 윗면까지


def gable(kind, length, depth, eave, ridge, over=0.42, verge=0.32):
    """용마루가 x를 따라 가는 박공지붕. 윗면은 y = ridge - |z| × 기울기 이고 벽 위에서 eave + EAVE를 지난다."""
    run = depth / 2
    tilt = (ridge - eave - EAVE) / run
    reach = run + over
    long = reach * math.hypot(1, tilt)
    wide = length + 2 * verge
    out = []
    for turn in (0, 180):
        half = [slope(kind, wide, long).turn(fall(tilt, 1))]
        # 밑의 널과 처마 끝의 널
        z = np.linspace(0, long, 3)
        board = quads([(x, -0.10, d) for d in z for x in (-wide / 2, wide / 2)], [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(2)])
        half.append(wood(board, "Dark", "x").turn(fall(tilt, 1)))
        half.append(beam((-wide / 2, -0.065, long - 0.05), (wide / 2, -0.065, long - 0.05), 0.05, 0.10, "Dark").turn(fall(tilt, 1)))
        for x in np.linspace(-length / 2 + 0.3, length / 2 - 0.3, max(2, round(length / 0.8))):
            half.append(block(0.09, 0.12, over * 1.35 + 0.2, "Dark").move(x, -0.16, long - 0.10 - over * 0.675).turn(fall(tilt, 1)))
        # 박공 끝의 널
        for x in (-wide / 2, wide / 2):
            half.append(beam((x, -0.055, -0.05), (x, -0.055, long + 0.03), 0.07, 0.24).turn(fall(tilt, 1)))
        out += [m.move(0, ridge, 0).spin(turn) for m in half]
    # 용마루: 짧은 덮개를 겹쳐 잇는다
    n = round(wide / 0.42)
    for k in range(n):
        x0, x1 = -wide / 2 + wide * k / n - 0.03, -wide / 2 + wide * (k + 1) / n + 0.02
        s = 0.20 / math.hypot(1, tilt)
        ring = [(-s, -s * tilt), (-s * 0.35, -s * 0.35 * tilt * 0.7 + 0.03), (s * 0.35, -s * 0.35 * tilt * 0.7 + 0.03), (s, -s * tilt)]
        points = [(x, y + lift, z) for x, lift in ((x0, 0.012), (x1, 0.034)) for z, y in ring] + [(x1, y, z) for z, y in ring]
        u = rng.random()
        uv = [(u + z * 1.2 + 0.06, v) for v in (0.24, 0.375) for z, _ in ring] + [(u + z * 1.2 + 0.06, 0.39) for z, _ in ring]
        out.append(smooth(quads(points, [(i, i + 1, i + 5, i + 4) for i in range(3)] + [(i + 4, i + 5, i + 9, i + 8) for i in range(3)], "Slate", uv), 60).move(0, ridge + 0.02, 0))
    return join(out)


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
    return join(out + [gable("Slate", w, d, eave, ridge)])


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
            parts += [panel("BigDoor", -3 + 0.75 * k, foot + 1.42 * j, 0.75, 1.42 + (j == 1) * 0.2, plank, (j + k) % 2 == 1) for k in range(many) for j in range(2)]
            parts += [plinth(n + 0.1, foot), beam((-3, foot + 1.42, 0.02), (3, foot + 1.42, 0.02), 0.1, 0.16)]
            tops = join([panel("BigDoor", -3 + 0.75 * k, eave + 1.5 * j, 0.75, 1.5, plank, (j + k) % 2 == 0) for k in range(many) for j in range(2)])
            parts += [under(tops, d, eave, ridge), cross_beams(d, eave, ridge)]
            if a == 90:  # 건초를 들이는 다락문
                parts.append(panel("BigDoor", -0.5, eave + 0.2, 1.0, 1.2, plank).move(0, 0, 0.1))
                parts += [beam((x, eave + 0.1, 0.1), (x, eave + 1.5, 0.1), 0.12, 0.1, up=(0, 0, 1)) for x in (-0.54, 0.54)]
                parts += [block(0.9, 0.07, 0.03, "Iron").move(0, y, 0.15) for y in (eave + 0.45, eave + 1.15)]
                parts.append(beam((0, ridge - 0.45, -0.2), (0, ridge - 0.4, 0.95), 0.16, 0.18))
        return join(parts)

    out = around(w, d, wall) + corners(w, d, foot - 0.1, eave, 0.28) + band(w, d, eave - 0.07, 0.2)
    return join(out + [gable("Tile", w, d, eave, ridge)])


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
    return join(out + stack + [gable("Slate", w, d, eave, ridge)])


def stable():
    w, d, eave, ridge = 10.0, 4.0, 2.6, 4.4
    plank = (1.62, 2.38, 0.25, 1.75)

    def wall(a, n):
        if a == 0:
            return None
        count = round(n / 0.8)
        parts = [panel("BigDoor", -n / 2 + n / count * k, 0.3, n / count, eave - 0.3, plank, k % 2 == 1) for k in range(count)]
        parts += [plinth(n + 0.1, 0.34), beam((-n / 2, 1.45, 0.03), (n / 2, 1.45, 0.03), 0.09, 0.16)]
        tops = [] if a == 180 else [under(join([panel("BigDoor", -n / 2 + n / count * k, eave, n / count, 1.9, plank, k % 2 == 0) for k in range(count)]), d, eave, ridge)]
        # 앞이 트여 안쪽도 보인다. 같은 널을 돌려 안벽으로 세운다
        inside = join(parts[:count] + tops).spin(180).move(0, 0, -0.12)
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
    return join(out + [gable("Tile", w, d, eave, ridge)])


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
                parts += [FOOTING.scale(0.21, 0.95 + 0.1 * (3 - k), 1.55 - 0.26 * k).move(x, 0.88 * k, 0.12) for k in range(4)]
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
    out.append(gable("Slate", w, d, eave, ridge, 0.5, 0.42))
    return join(out).spin(-90)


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
            names = ["Frame", "-Frame"] if k in (2, 5, 7) else (["Plain", "-Plain"] if (k + a // 90) % 2 else ["-Plain", "Plain"])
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
        lip = quads([(x, y, z) for x, y in path for z in (0, -0.36)], [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(len(path) - 1)], "Plaster", [(z / 2.6, i / 9) for i in range(len(path)) for z in (0, 0.36)])
        parts += [smooth(lip, 50).move(0, 0, 0), sweep(path, 0.17, 0.06, "Oak").move(0, 0, -0.01)]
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
        s = slope("Slate", 2 * run, long)
        for k in (-1, 1):
            s = s.clip((k * long, 0, -run), 0)
        out.append(s.turn(fall(rise, run)).move(0, top, 0).spin(a))
        out.append(beam((run + 0.02, eave - 0.05, run + 0.02), (0.02, top + 0.03, 0.02), 0.16, 0.12, "Dark", (1, 0, 1)).spin(a))
        out.append(side(beam((-run, eave - 0.03, 0), (run, eave - 0.03, 0), 0.08, 0.16, "Dark"), a, run))
    out.append(beam((0, top - 0.3, 0), (0, top + 0.5, 0), 0.12, 0.12, "Dark"))
    return join(out)


def wall_house():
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
    return join(out)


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


def ladder():
    out = [log((x, 0, 0), (x * 0.9, 4, 0), 0.055, "Dark") for x in (-0.28, 0.28)]
    out += [log((-0.33, y, 0.01), (0.33, y + rng.uniform(-0.02, 0.02), 0.01), 0.03, "Oak", 0) for y in np.arange(0.3, 3.95, 0.33)]
    return join(out)


# --- 살림과 나무 ----------------------------------------------------------------

def well(a):
    wall = smooth(a.mesh("S_Old_Stone_Well"), 60, 5000)
    roof = smooth(a.mesh("S_Japanese_Wooden_Well_Roof", 1.21), 50, 8000)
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


def ground():
    rings, spokes = 66, 144
    r = 30 * (np.arange(rings + 1) / rings) ** 0.9
    q = TAU * np.arange(spokes) / spokes
    x, z = np.outer(r, np.cos(q)), np.outer(r, np.sin(q))
    lane_near = 1 - ease(1.2, 2.3, np.abs(x - lane(z)) + 0.35 * noise(x * 0.8, z * 0.8, 3))
    yard = 1 - ease(5.8, 7.6, np.hypot(x, z) + 0.7 * noise(x * 0.6 + 9, z * 0.6, 4))
    mud = np.maximum(lane_near, yard)
    far = ease(8, 30, np.hypot(x, z))
    bump = 0.06 * noise(x * 0.35, z * 0.35, 1) + 0.03 * noise(x * 1.1, z * 1.1, 2)
    wild = 0.42 * noise(x * 0.11 + 5, z * 0.11, 5) + 0.14 * noise(x * 0.3, z * 0.3, 6)
    rut = -0.05 * np.exp(-((np.abs(x - lane(z)) - 0.7) / 0.2) ** 2) * lane_near * (1 - yard)
    y = bump * (1 - 0.6 * yard) + wild * far * (1 - 0.85 * lane_near) + rut - 0.02 * mud
    return grid(x, y, z, np.stack([x, z], 2) / 4, mud, True, "ground")


def ridges(b):
    """산으로 둘러싸인 마을의 땅을 안쪽 반지름 1, 바깥 2.6의 고리로 편다. 산마루의 높이와 자리는 원본 그대로다."""
    p = b.mesh("Landscape").p.reshape(-1, 3)
    x, z = p[:, 0].round().astype(int), p[:, 2].round().astype(int)
    land = np.zeros((379, 631))
    land[z, x] = p[:, 1]
    land = land / 255
    spokes, rings, sectors = 60, 72, 8
    q = TAU * np.arange(spokes * sectors + 1) / (spokes * sectors)
    centre = np.array([300.0, 190.0])

    def height(px, pz):
        px, pz = np.clip(px, 5, 624), np.clip(pz, 4, 373)
        i, j = np.floor(px).astype(int), np.floor(pz).astype(int)
        f, g = px - i, pz - j
        return (land[j, i] * (1 - f) + land[j, i + 1] * f) * (1 - g) + (land[j + 1, i] * (1 - f) + land[j + 1, i + 1] * f) * g

    c, s = np.cos(q), np.sin(q)
    with np.errstate(divide="ignore"):
        edge = np.minimum(np.where(c > 0, (624 - centre[0]) / np.abs(c), (centre[0] - 5) / np.abs(c)), np.where(s > 0, (373 - centre[1]) / np.abs(s), (centre[1] - 4) / np.abs(s)))
    # 골짜기 바닥이 끝나는 데
    walk = np.linspace(0, 1, 200)
    floor = np.array([next((t for t in walk if height(centre[0] + c[k] * edge[k] * t, centre[1] + s[k] * edge[k] * t) > 0.05), 0.5) for k in range(len(q))])
    ring = lambda a: np.concatenate([a[:-1]] * 3)
    kernel = np.hanning(41) / np.hanning(41).sum()
    floor = np.convolve(ring(floor), kernel, "same")[len(q) - 1:2 * len(q) - 1]
    edge = np.convolve(ring(edge), kernel, "same")[len(q) - 1:2 * len(q) - 1]
    c, s = np.cos(q), np.sin(q)
    t = np.linspace(0, 1, rings + 1)[:, None]
    span = floor * edge + (edge * 0.985 - floor * edge) * t
    h = height(centre[0] + c * span, centre[1] + s * span)
    # 원본은 멀리서 보라고 뭉툭하다. 높은 데일수록 골과 날을 더 새긴다
    r = 1 + 1.6 * t
    wx, wz = r * c, r * s
    carve = sum((0.5 - np.abs(noise(wx * f + 11 * f, wz * f + 3, 20 + i))) * a for i, (f, a) in enumerate(((3.1, 0.30), (6.7, 0.16), (14.3, 0.08), (27.0, 0.04))))
    y = h * (1.05 + carve * 0.9) * ease(0, 0.10, t)
    rim = 0.02 + 0.25 * h
    y = np.where(t > 0.9, y + (np.minimum(y, rim) - y) * ease(0.9, 1.0, t), y)
    y[0] = 0
    whole = grid(wx, y, wz, np.stack([wx, wz], 2), np.zeros_like(y), False, "ridge")
    faces = np.arange(len(whole.p)).reshape(rings, spokes * sectors, 2)
    out = []
    for k in range(sectors):
        part = whole[faces[:, k * spokes:(k + 1) * spokes].ravel()]
        part.c = whole.c[faces[:, k * spokes:(k + 1) * spokes].ravel()]
        out.append(part)
    return out


def grid(x, y, z, uv, red, closed, name):
    """고리 × 살의 격자. 법선은 온 격자에서 재어 이웃한 토막이 이어진다."""
    p = np.stack([x, y, z], 2)
    if closed:
        p, uv, red = (np.concatenate([a, a[:, :1]], 1) for a in (p, uv, red))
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
    out = Mesh(pick(p), pick(n), pick(uv), 0)
    shade = pick(red)
    out.c = np.stack([shade, np.zeros_like(shade), np.zeros_like(shade)], 2)
    flat = np.linalg.norm(np.cross(out.p[:, 1] - out.p[:, 0], out.p[:, 2] - out.p[:, 0]), axis=1) > 1e-10
    if not flat.all():
        color = out.c[flat]
        out = out[flat]
        out.c = color
    return out


# --- 그림 ------------------------------------------------------------------------

SLOTS = ["Plaster", "Pair", "Tall", "Wide", "Plain", "Door", "BigDoor", "Gable", "Gate", "Frame", "Oak", "Dark", "Iron", "Slate", "Tile", "Stone", "Well", "WellRoof", "House", "Yard", "Grave", "Field", "Bark", "Leaves", "Grass", "Plants"]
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
         "MI_Grass_Clumps_rbojr_2K_S_Grass_Clumps_rbojr_Var1_lod1": ("Grass", 0), "MI_Grass_Clumps_rbojr_2K_S_Grass_Clumps_rbojr_Var2_lod1": ("Grass", 1), "MI_Grass_Clumps_rbojr_2K_S_Grass_Clumps_rbojr_Var3_lod1": ("Grass", 2), "MI_BlackAlder_Sapling_TwoSided_SM_BlackAlder_Sapling_01": ("Grass", 3),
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
        if slot in CUT:
            base = bleed(base)
        if cell is None:
            out[slot] = (base, skin)
            continue
        sheet = out.setdefault(slot, (np.ones((SIZE, SIZE, 4)) * (0.3, 0.3, 0.25, 0 if slot in CUT else 1), np.ones((SIZE, SIZE, 3)) * (0.5, 0.5, 0.8)))
        half = SIZE // 2
        x, y = cell % 2 * half, cell // 2 * half
        sheet[0][y:y + half, x:x + half] = halve(base)
        sheet[1][y:y + half, x:x + half] = halve(skin)
    for slot, name, box, tone in (("Oak", "MI_Worn_Wooden_Beam_tgmsdc0fa_2K", (0.01, 0.0, 0.48, 1.0), (0.60, 0.60, 0.60)), ("Dark", "MI_Wooden_Bollard_tlttae1fa_2K", (0.02, 0.02, 0.54, 0.60), (0.95, 0.97, 1.0)),
                                  ("Iron", "MI_Blacksmith_Anvil_uckmegpfa_2K", (0.05, 0.05, 0.30, 0.25), (0.8, 0.8, 0.8))):
        base, skin = a.surface(name)
        base[..., :3] *= tone
        if slot == "Iron":  # 늘여 쓰는 그림이라 굴곡을 눌러야 나무껍질로 보이지 않는다
            skin = 0.35 * skin + 0.65 * np.array((0.5, 0.5, 0.55))
        out[slot] = (tileable(base, box), tileable(skin, box))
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
        base, skin = sheets[slot]
        cut = slot in CUT
        for name, data, alpha in ((slot, base, cut), (slot + "Skin", encode(np.clip(skin, 0, 1)), False)):
            out["textures"].append({"source": len(out["images"])})
            out["images"].append({"name": name, "mimeType": "image/png" if alpha else "image/jpeg", "bufferView": view(picture_bytes(data, alpha, 86))})
        k = len(out["textures"]) - 2
        out["materials"].append({"name": slot, "pbrMetallicRoughness": {"baseColorTexture": {"index": k}, "metallicFactor": 0}, "normalTexture": {"index": k + 1}} | ({"alphaMode": "MASK", "alphaCutoff": 0.333, "doubleSided": True} if cut else {}))
    out["materials"].append({"name": "Earth", "pbrMetallicRoughness": {"metallicFactor": 0}})
    for name, mesh in meshes.items():
        # 넓이가 없는 세모는 법선도 없다
        area = np.linalg.norm(np.cross(mesh.p[:, 1] - mesh.p[:, 0], mesh.p[:, 2] - mesh.p[:, 0]), axis=1)
        keep = area > 1e-9
        color = getattr(mesh, "c", None)
        color = color[keep] if color is not None else None
        mesh = mesh[keep]
        length = np.linalg.norm(mesh.n, axis=2, keepdims=True)
        face = np.cross(mesh.p[:, 1] - mesh.p[:, 0], mesh.p[:, 2] - mesh.p[:, 0])[:, None]
        mesh.n = np.where(length > 0.5, mesh.n / np.maximum(length, 1e-9), face / np.maximum(np.linalg.norm(face, axis=2, keepdims=True), 1e-12))
        primitives = []
        for m in np.unique(mesh.m):
            pick = mesh.m == m
            data = [mesh.p[pick], mesh.n[pick], mesh.u[pick]] + ([color[pick]] if color is not None else [])
            corner = np.concatenate(data, 2).reshape(-1, sum(d.shape[2] for d in data)).astype("f4")
            unique, index = np.unique(np.round(corner, 5), axis=0, return_inverse=True)
            unique[:, 3:6] /= np.linalg.norm(unique[:, 3:6], axis=1, keepdims=True)
            attributes = {"POSITION": accessor(unique[:, :3], "VEC3", 5126, 34962, min=unique[:, :3].min(0).tolist(), max=unique[:, :3].max(0).tolist()),
                          "NORMAL": accessor(unique[:, 3:6], "VEC3", 5126, 34962), "TEXCOORD_0": accessor(unique[:, 6:8], "VEC2", 5126, 34962)}
            if color is not None:
                attributes["COLOR_0"] = accessor(unique[:, 8:11], "VEC3", 5126, 34962)
            small = len(unique) < 65536
            primitives.append({"attributes": attributes, "indices": accessor(index.reshape(-1).astype("<u2" if small else "<u4"), "SCALAR", 5123 if small else 5125, 34963), "material": int(m) if color is None else len(SLOTS)})
        out["nodes"].append({"name": name, "mesh": len(out["meshes"])})
        out["meshes"].append({"name": name, "primitives": primitives})
    out |= {"scenes": [{"nodes": list(range(len(out["nodes"])))}], "bufferViews": views, "accessors": accessors, "buffers": [{"byteLength": len(blob) + -len(blob) % 4}]}
    blob.extend(b"\0" * (-len(blob) % 4))
    head = json.dumps(out, separators=(",", ":")).encode()
    head += b" " * (-len(head) % 4)
    Path(path).write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(head) + len(blob)) + struct.pack("<I4s", len(head), b"JSON") + head + struct.pack("<I4s", len(blob), b"BIN\0") + blob)


def build(a, b):
    global WALLS, FOOTING, GATE, BEAMS, LOGS
    scan = "S_Medieval_Modular_"
    corner = a.mesh(scan + "Corner_Wall_ueoidegdw")
    # 모서리 벽의 두 면을 펴서 2 × 2의 반듯한 벽으로 만든다
    near = corner.p.mean(1)
    front = corner[(near[:, 2] > -0.2) & (near[:, 0] > 0.0)].crop(0, 1, 0, 2)
    left = corner[(near[:, 0] < 0.2) & (near[:, 2] < 0.0)].spin(90).crop(-1, 0, 0, 2)
    WALLS = {"Pair": (a.mesh(scan + "Wall_udsreafdw"), 3), "Tall": (smooth(a.mesh(scan + "Wall_uewiaiqdw"), 50, 1500), 1), "Wide": (a.mesh(scan + "Wall_uewibaydw"), 2), "Plain": (a.mesh(scan + "Wall_udsrededw"), 2),
             "Door": (smooth(a.mesh(scan + "Door_ueoqaewdw"), 50, 2400), 1.5), "BigDoor": (a.mesh(scan + "Door_ueoqceudw"), 3), "Gable": (a.mesh(scan + "Gable_udsreiudw").move(0.02, 0, 0), 4.3), "Frame": (join([left, front]).move(1, 0, 0), 2)}
    WALLS["Plain"] = (smooth(WALLS["Plain"][0], 50, 700), 2)
    WALLS["Frame"] = (smooth(WALLS["Frame"][0], 50, 900), 2)
    stone = a.mesh("S_Mossy_Stone_Wall")
    FOOTING = smooth(stone, 60, 700).scale(1, 1 / 0.86, 0.75)
    lo, hi = FOOTING.bounds()
    FOOTING = FOOTING.scale(3.1 / (hi[0] - lo[0]), 1, 1)
    GATE = a.mesh("S_Modular_Building_Door").move(-1.55, 0, 0)

    def unit(m):
        m = m.foot()
        lo, hi = m.bounds()
        return m.scale(*(1 / (hi - lo)))
    raw = a.mesh("S_Worn_Wooden_Beam")
    BEAMS = [unit(smooth(raw, 50, 110)), unit(smooth(raw, 50, 260)), unit(raw)]
    pole = a.mesh("S_Modular_Fence_ufflaitdw_lod3_Var1")
    LOGS = [unit(smooth(pole, 60, 80)), unit(smooth(pole, 60, 260)), unit(smooth(pole, 60, 900))]
    A = lambda name, scale=1.0, target=None, **more: (lambda m: smooth(m, 60, target) if target and target < len(m.p) else m)(a.mesh(name, scale, **more)).foot()
    B = lambda name, scale, target: smooth(b.mesh(name, scale), 45, target)
    out = {"VilHouse": house(), "VilBarn": barn(), "VilCottage": cottage(), "VilStable": stable(), "VilChurch": church(), "VilTower": tower(), "VilWallHouse": wall_house()}
    out |= {"VilDeck": deck(), "VilRow": narrow(), "VilBucket": bucket(), "VilPlate": plate(), "VilLadder": ladder(),
            "VilPost": beam((0, 0, 0), (0, 4, 0), 0.24, 0.24, up=(0, 0, 1), detail=2), "VilBrace": log((0, 0, 0), (0, 4, 0), 0.075, detail=2)}
    out["VilStairs"] = wood(B("merdiven.002", 0.01, 7000), "Oak", split=True).foot()
    rail = b.mesh("merdiven2.001", 0.01)
    label = pieces(rail)
    # 마루의 모퉁이 난간에서 곧은 한쪽만 쓴다
    rail = join([rail[label == k] for k in range(label.max() + 1) if rail.p[label == k][..., 2].max() < -0.35])
    out["VilRail"] = wood(smooth(rail, 45, 2600).scale(1.4), "Oak", split=True).foot()
    crank = B("S_Old_Well_Crank", 0.01, 6000)
    out["VilCrank"] = wood(crank, "Dark", split=True).foot()
    out |= {"VilStoneWall": A("S_Mossy_Stone_Wall"), "VilWell": well(a), "VilBarrel": A("S_Wooden_Barrel", 1.65, 2600), "VilCarafe": A("S_Old_Wooden_Carafe", 1.6), "VilTrough": A("S_Old_Wooden_Trough", 1, 4000).spin(90), "VilBench": A("S_Old_Wooden_Bench_uchp", 1, 2500).spin(90),
            "VilSettle": A("S_Old_Wooden_Bench_udlu", 1, 4500), "VilHay": A("S_Round_Hay_Bale", 1, 2600), "VilAnvil": A("S_Blacksmith_Anvil", 1.4, 4500), "VilPot": A("S_Old_Metal_Pot", 2.9, 3000), "VilWoodpile": A("S_Chopped_Wood_Pile", 1.1, 9000),
            "VilGrave": A("S_Old_Gravestone", 0.8), "VilCross": A("S_Mossy_Gravestone", 1.5), "VilFence": A("S_Modular_Fence_ufflaitdw_lod3_Var2", 1, 2600)}
    fire = [a.mesh("S_Burnt_Firewood", 4).move(0, 0.16, 0).spin(12, "z").move(0.02, 0, z).spin(q) for z, q in ((0.12, 0), (0.12, 120), (0.1, 240))]
    out["VilCampfire"] = join([A("S_Campfire", 1.2, 3000)] + [smooth(m, 60, 600) for m in fire])
    out["VilWheel"] = A("S_Wooden_Wheel", 1, 4500).spin(90, "x").foot()
    # 담 끝: 스캔의 막힌 두 끝을 맞붙여 짧은 기둥을 만든다
    out["VilStoneEnd"] = join([stone.crop(-2, -1.12, -1, 2).move(1.14, 0, 0), stone.crop(1.12, 2, -1, 2).move(-1.14, 0, 0)]).scale(0.85, 1.1, 1.15).foot()
    out["VilArch"] = GATE.move(0, 0, 0.075)
    out["VilLogs"] = wood(smooth(b.mesh("ahır", 0.01), 50, 7000), "Dark", split=True).foot()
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
    out["VilLampGlass"] = fit(lamp[glass], "Plaster", (0.1, 0.1, 0.3, 0.3))
    out["VilMound"] = smooth(b.mesh("S_Mossy_Mounds", 0.01), 60)
    out["VilRocks"] = smooth(b.mesh("xjijdiz_tier_2", 0.01), 60)
    for name in ("VilMound", "VilRocks"):
        out[name] = fit(out[name].foot(), "Stone", (0.02, 0.02, 0.98, 0.98))
    tree = lambda name, scale: a.mesh(name, scale, skip=("Decoration",), sheet=0)
    out["VilTree"] = tree("SM_BlackAlder_Forest_05_PP", 0.9)
    out["VilTreeB"] = tree("SM_BlackAlder_Forest_04_PP", 0.69)
    out |= {"VilSapling": A("SM_BlackAlder_Sapling_01", 2.0), "VilGrassA": A("S_Grass_Clumps_rbojr_Var1", 1.5), "VilGrassB": A("S_Grass_Clumps_rbojr_Var2", 1.5), "VilGrassC": A("S_Grass_Clumps_rbojr_Var3", 1.5),
            "VilHydrangea": hydrangea(), "VilLupin": lupin(A("flower_02_04", 1.6), 800), "VilDaisy": A("flower_05_05", 1.8)}
    out |= {f"VilRidge{k}": m for k, m in enumerate(ridges(b))}
    out["VilGround"] = ground()
    return out


def main(hollow, abandoned, path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    a, b = Source(hollow), Source(abandoned)
    meshes = build(a, b)
    total = 0
    for name, m in meshes.items():
        lo, hi = m.bounds()
        reach = np.linalg.norm(m.p.reshape(-1, 3), axis=1).max()
        total += len(m.p)
        print(f"{name:14} {len(m.p):6} {lo.round(2).tolist()} {hi.round(2).tolist()} {[SLOTS[k] for k in np.unique(m.m)] if not hasattr(m, 'c') else 'EARTH'}")
        assert np.isfinite(m.p).all() and np.isfinite(m.u).all() and reach < 33, name
    assert total < 900_000
    write(path, meshes, surfaces(a))
    size = Path(path).stat().st_size
    print("삼각형", total, "크기", round(size / 1e6, 1), "MB")
    assert size < 45_000_000


if __name__ == "__main__":
    main(*sys.argv[sys.argv.index("--") + 1:][:3])
