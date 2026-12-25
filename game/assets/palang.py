"""바람의 정령 팔랑. 공주의 얼굴과 팔에 깃옷을 입히고, 다리 대신 회오리로 떠 있게 한다. 바닥은 -1.8이고 앞은 -z다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/palang.py -- game/assets/palang.glb

얼굴과 팔은 ari_base.blend에서 가져와 눈을 새로 그리고 장갑의 색을 바꾼다. 나머지는 머리카락과 깃과 천을 한 장씩 엮어 만들고, 무늬도 여기서 그린다.
Palang은 옷과 날개와 회오리, PalangHair는 머리카락과 머리의 깃, PalangGold는 텍스처가 없는 금과 보석이다. 머리 위의 고리는 게임이 뼈에 붙여 그린다. 날개는 편 채로 만들고 게임이 접는다.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from princess import *

WHITE, PALE, SKY, MINT = 0xF4F9FC, 0xC9E2EF, 0x62B4DE, 0x72E3BE

BONES = {
    "Hips": (None, (0, 0.36, -0.04)),
    "Tail1": ("Hips", (0, 0.05, 0)), "Tail2": ("Tail1", (0, -0.6, 0.02)), "Tail3": ("Tail2", (0.03, -1.2, 0.06)),
    "SkirtR": ("Hips", (0.24, 0.38, -0.05)), "SkirtB": ("Hips", (0, 0.38, 0.17)), "SkirtL": ("Hips", (-0.24, 0.38, -0.05)), "SkirtF": ("Hips", (0, 0.38, -0.27)),
    "Spine": ("Hips", (0, 0.56, -0.1)), "Chest": ("Spine", (0, 0.84, -0.06)),
    "Head": ("Chest", (0, 1.37, 0.1)),
    "Crest": ("Head", (0, 1.96, -0.06)),
    "Hair1": ("Head", (0, 1.5, 0.3)), "Hair2": ("Hair1", (0, 1.0, 0.46)), "Hair3": ("Hair2", (0, 0.45, 0.62)),
}
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {
        "Arm" + end: ("Chest", (s * 0.255, 1.19, 0.095)), "Fore" + end: ("Arm" + end, (s * 0.74, 1.19, 0.095)), "Hand" + end: ("Fore" + end, (s * 1.225, 1.19, 0.095)),
        "Wing" + end: ("Chest", (s * 0.14, 1.04, 0.26)), "Tip" + end: ("Wing" + end, (s * 0.98, 1.54, 0.42)), "Plume" + end: ("Tip" + end, (s * 1.58, 1.67, 0.455)),
        "Lock" + end: ("Head", (s * 0.27, 1.42, -0.05)), "Curl" + end: ("Lock" + end, (s * 0.32, 0.98, -0.16)),
        "Sash" + end: ("Spine", (s * 0.08, 0.46, 0.2)), "Bow" + end: ("Sash" + end, (s * 0.24, 0.0, 0.4)),
    }


# ---- 무늬 그림 한 장. 왼쪽 반은 머리카락과 바람의 결, 오른쪽 위는 깃, 오른쪽 아래는 몸옷과 치마 꽃잎이다.

LUCK = np.random.default_rng(7)
SIDE = 1024
HAIR, WIND, QUILL, DOWN, CLOTH, PETAL, BLANK = (0.004, 0.0, 0.392, 1.0), (0.402, 0.0, 0.494, 1.0), (0.503, 0.503, 0.747, 0.997), (0.753, 0.503, 0.997, 0.997), (0.503, 0.003, 0.785, 0.497), (0.792, 0.003, 0.952, 0.497), (0.975, 0.02, 0.985, 0.48)


def rough(x, cells, seed):
    """한 줄로 이어지는 얼룩. x는 0에서 1이다."""
    luck = np.random.default_rng(seed).random(cells + 2)
    x = np.clip(x, 0, 1) * cells
    n = np.minimum(x.astype(int), cells)
    s = x - n
    s = s * s * (3 - 2 * s)
    return luck[n] * (1 - s) + luck[np.minimum(n + 1, cells + 1)] * s


def stroke(x, y, path):
    """꺾은선까지의 거리와, 가장 가까운 자리가 선의 어디쯤인지(0~1)."""
    path = np.array(path, np.float32)
    best, where = np.full(x.shape, 9.0, np.float32), np.zeros(x.shape, np.float32)
    for i, (a, b) in enumerate(zip(path, path[1:])):
        d = b - a
        t = np.clip(((x - a[0]) * d[0] + (y - a[1]) * d[1]) / max(d @ d, 1e-9), 0, 1)
        far = np.hypot(x - a[0] - d[0] * t, y - a[1] - d[1] * t)
        where = np.where(far < best, (i + t) / (len(path) - 1), where)
        best = np.minimum(best, far)
    return best, where


def curl(x, y, size, way, turns=1.35, count=26):
    """덩굴손 하나. way 쪽으로 돌며 감긴다."""
    a = np.linspace(0, turns * math.tau, count)
    r = size * (1 - a / a[-1]) ** 0.8
    return [(x + way * (size - r_ * math.cos(b)), y + r_ * math.sin(b)) for r_, b in zip(r, a)]


def patch(sheet, box, paint):
    """box 안을 (가로, 세로)가 0에서 1인 칸으로 나누어 칠한다. 이웃으로 번지지 않게 둘레 몇 칸을 더 칠한다."""
    x0, y0, x1, y1 = (int(round(q * SIDE)) for q in box)
    a, b, c, d = max(x0 - 2, 0), max(y0 - 2, 0), min(x1 + 2, SIDE), min(y1 + 2, SIDE)
    x, y = np.meshgrid(np.arange(a, c), np.arange(b, d))
    sheet[b:d, a:c] = paint(np.clip((x + 0.5 - x0) / (x1 - x0), 0, 1).astype(np.float32), np.clip((y + 0.5 - y0) / (y1 - y0), 0, 1).astype(np.float32))


def gray(tone):
    return np.repeat(tone[..., None], 3, -1)


def hair_grain(x, y):
    bent = x + 0.010 * np.sin(y * 9 + x * 5) + 0.004 * np.sin(y * 23 + x * 40)
    tone = 0.50 * rough(bent, 60, 1) + 0.30 * rough(bent + 0.003 * np.sin(y * 31), 150, 2) + 0.20 * rough(bent, 330, 3)
    tone = 0.68 + 0.38 * smooth(0.22, 0.78, tone)
    # 가닥 사이의 짙은 골
    tone -= 0.15 * smooth(0.70, 0.90, rough(bent, 85, 4)) + 0.10 * smooth(0.6, 0.9, rough(bent, 210, 5))
    return gray(np.clip(tone, 0.25, 1))


def wind_grain(x, y):
    bent = x + 0.03 * np.sin(y * 7 + x * 3)
    return gray(0.70 + 0.16 * rough(bent, 9, 51) + 0.14 * rough(bent, 40, 52))


def quill_grain(x, y, soft=0.0):
    across = (x - 0.5) * 2
    side = np.abs(across)
    # 깃가지는 깃대에서 끝 쪽으로 비스듬히 뻗는다.
    along = y - side * (0.10 + 0.05 * soft) + 0.006 * np.sin(across * 9)
    lane = along + 0.37 * (across > 0)
    tone = 0.93 + 0.07 * np.sin(along * 420) * (1 - 0.5 * soft) + 0.10 * (rough(np.clip(lane / 1.4, 0, 1), 140, 11 + int(soft * 5)) - 0.5)
    # 깃가지가 벌어진 틈은 가장자리로 갈수록 넓다.
    split = rough(np.clip(lane / 1.4 + 0.02, 0, 1), 46, 17 + int(soft * 5))
    tone -= 0.28 * (1 - 0.6 * soft) * smooth(0.82, 0.95, split) * smooth(0.35 - 0.2 * soft, 0.95, side)
    tone += soft * 0.10 * (rough(np.clip(x * 0.7 + y * 0.3, 0, 1), 60, 21) - 0.6)
    tone *= 1 - 0.20 * smooth(0.55, 1.0, side) * (1 - soft)
    # 깃대와 그 옆의 그늘
    rib = 0.055 * (1.1 - y)
    tone = tone * (1 - 0.34 * np.exp(-((across - 0.075) / 0.06) ** 2) * (1 - 0.6 * soft))
    tone = np.maximum(tone, smooth(rib + 0.02, rib, side))
    return gray(np.clip(tone, 0.2, 1))


def over(a, b, t):
    t = np.clip(t, 0, 1)[..., None]
    return a * (1 - t) + b * t


def shades_(t, colors):
    """sr로 적은 색들 사이."""
    tone = np.array([sr(c) for c in colors])
    return np.stack([np.interp(t, np.linspace(0, 1, len(colors)), tone[:, i]) for i in range(3)], -1)


def sr(color):
    return np.array([(color >> s & 0xFF) / 255 for s in (16, 8, 0)], np.float32)


def gilt(tone, far, wide, soft=0.0022):
    """금실로 놓은 줄. 위쪽은 밝고 둘레에는 가는 그늘이 진다."""
    tone = over(tone, sr(0x0A1626), 0.55 * smooth(wide + 0.010, wide, far))
    round_ = np.sqrt(np.clip(1 - (far / wide) ** 2, 0, 1))
    return over(tone, sr(0x9C6A26) * (1 - round_[..., None]) + sr(0xF6DA92) * round_[..., None], smooth(wide + soft, wide - soft, far))


def cloth_print(x, y):
    """몸옷의 반쪽. 가로는 앞 가운데(0)에서 등(1), 세로는 허리(0)에서 목(1)이다."""
    # 깃 비늘을 짜 넣은 남색 비단
    row = np.floor(y * 22)
    cx, cy = (x * 13 + 0.5 * (row % 2)) % 1 - 0.5, y * 22 - row
    scale = np.hypot(cx * 1.5, cy - 1.0)
    tone = over(np.broadcast_to(sr(0x16335A), (*x.shape, 3)), sr(0x2D659A), 0.75 * smooth(0.9, 0.15, scale))
    tone = over(tone, sr(0x5FA6CC), 0.35 * smooth(0.07, 0.0, np.abs(scale - 0.82)))
    tone = tone * (0.93 + 0.12 * rough(np.clip(x * 0.5 + y * 0.5, 0, 1), 300, 31))[..., None]
    # 가운데 하늘빛 비단에는 깃이 겹겹이 놓인다.
    edge = np.interp(y, (0, 0.3, 0.62, 0.85, 1), (0.055, 0.115, 0.225, 0.29, 0.31))
    row = np.floor(y * 15)
    cx, cy = (x * 14 + 0.5 * (row % 2)) % 1 - 0.5, y * 15 - row
    leaf = np.abs(cx) * 2 - np.sqrt(np.clip(1 - (1 - cy) ** 1.6, 0, 1))
    front = over(np.broadcast_to(sr(0x8FC6DE), (*x.shape, 3)), sr(0xEAF6FA), smooth(0.0, 0.9, cy) * smooth(0.1, -0.5, leaf))
    front = over(front, sr(0x3F86AE), 0.65 * smooth(0.18, 0.0, np.abs(leaf + 0.05)) * smooth(1.0, 0.6, cy))
    front = over(front, sr(0x5E9FC0), 0.55 * smooth(0.10, 0.03, np.abs(cx)) * smooth(0.95, 0.5, cy))
    front = front * (0.62 + 0.38 * smooth(0.0, 0.07, edge - x))[..., None]
    tone = over(tone, front, smooth(-0.003, 0.003, edge - x))
    h = y * 1.6
    line = [(np.interp(q, (0, 0.3, 0.62, 0.85, 1), (0.055, 0.115, 0.225, 0.29, 0.31)), q * 1.6) for q in np.linspace(0, 1, 30)]
    tone = gilt(tone, stroke(x, h, line)[0], 0.012)
    tone = gilt(tone, stroke(x, h, [(a + 0.035, b) for a, b in line])[0], 0.004)
    # 옆선의 덩굴 자수
    stem = [(0.22 + 0.10 * q + 0.035 * math.sin(q * 7), 0.10 + q * 1.1) for q in np.linspace(0, 1, 30)]
    stem = [(max(a, np.interp(b / 1.6, (0, 0.3, 0.62, 0.85, 1), (0.055, 0.115, 0.225, 0.29, 0.31)) + 0.10), b) for a, b in stem]
    vine = stroke(x, h, stem)[0]
    for i, size in ((4, 0.05), (9, 0.06), (14, 0.06), (19, 0.055), (24, 0.045)):
        for way in (1, -1) if i % 2 else (1,):
            vine = np.minimum(vine, stroke(x, h, curl(*stem[i], size * (1 if way > 0 else 0.55), way))[0])
    tone = gilt(tone, vine, 0.0045)
    for turn in (0.56, 0.78, 0.995):
        tone = gilt(tone, np.abs(x - turn - 0.04 * (y - 0.3)), 0.0035)
    return tone


def petal_print(x, y):
    """치마 꽃잎. 세로는 허리(0)에서 자락(1)이다."""
    across = (x - 0.5) * 2
    side = np.abs(across)
    stops = np.array([sr(c) for c in (0x14305A, 0x215C8E, 0x3F9CC2, 0x66CFCB, 0x8BEBC4)])
    tone = np.stack([np.interp(y + 0.05 * side, np.linspace(0, 1, 5), stops[:, i]) for i in range(3)], -1)
    # 세로로 흐르는 잎맥
    fan = across / (0.35 + 0.65 * np.sqrt(np.clip(np.sin(np.pi * np.clip(y, 0.02, 0.98)), 0, 1)))
    tone = tone * (0.84 + 0.20 * rough(np.clip(fan * 0.4 + 0.5, 0, 1), 46, 41) + 0.08 * rough(np.clip(fan * 0.4 + 0.5, 0, 1), 150, 42))[..., None]
    tone = over(tone, sr(0xD8F6F2), 0.45 * smooth(0.035, 0.0, side) * smooth(1.0, 0.3, y))
    # 자락을 따라 두른 금실
    for deep, wide in ((0.075, 0.022), (0.17, 0.008)):
        tone = gilt(tone, np.abs(np.minimum((1 - side) * 1.0, (1 - y) * 3.4) - deep), wide, 0.006)
    tip = np.minimum(stroke(across, y * 3, curl(0.0, 2.10, 0.20, 1))[0], stroke(across, y * 3, curl(0.0, 2.10, 0.20, -1))[0])
    tip = np.minimum(tip, stroke(across, y * 3, [(0, 1.6), (0, 2.65)])[0])
    return gilt(tone, tip, 0.016, 0.006)


def weave_print():
    sheet = np.ones((SIDE, SIDE, 3), np.float32)
    patch(sheet, HAIR, hair_grain)
    patch(sheet, WIND, wind_grain)
    patch(sheet, QUILL, quill_grain)
    patch(sheet, DOWN, lambda x, y: quill_grain(x, y, 1.0))
    patch(sheet, CLOTH, cloth_print)
    patch(sheet, PETAL, petal_print)
    image = bpy.data.images.new("PalangWeave", SIDE, SIDE)
    image.pixels.foreach_set(np.concatenate([np.clip(sheet, 0, 1), np.ones((SIDE, SIDE, 1), np.float32)], -1).astype(np.float32).ravel())
    image.pack()
    material = bpy.data.materials.new("PalangWeave")
    material.use_nodes = True
    tree = material.node_tree
    node = tree.nodes.new("ShaderNodeTexImage")
    node.image = image
    tree.links.new(node.outputs[0], next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"])
    return material


# ---- 한 장씩 엮기

class Weave:
    """가닥과 깃과 천을 모아 한 물체로 만든다. 저마다 뼈를 따르는 비율이 있다."""

    def __init__(self):
        self.points, self.normals, self.colors, self.spots, self.faces, self.holds, self.count = [], [], [], [], [], [], 0

    def add(self, grid, color, hold, out, box=BLANK, across=(0, 1), along=(0, 1), loop=False, swell=0.0):
        """(줄, 칸, 3)의 점을 잇는 면. 앞이 out 쪽이다. box는 무늬의 자리이고, swell만큼 법선을 out으로 눕힌다."""
        grid = np.asarray(grid, float)
        rows, columns = grid.shape[:2]
        up, over_ = np.gradient(grid, axis=0), np.gradient(grid, axis=1)
        if loop:
            over_[:, 0] = over_[:, -1] = (grid[:, 1] - grid[:, -2]) / 2
        # 끝이 한 점으로 모이면 방향이 없으므로 옆줄의 것을 쓴다.
        size = np.linalg.norm(over_, axis=2).max(1)
        for r in [r for r in range(rows) if size[r] < 1e-5]:
            over_[r] = over_[1 if r == 0 else r - 1]
        normal = unit(np.cross(up, over_))
        out = np.broadcast_to(np.asarray(out, float), grid.shape)
        flip = np.sum(normal * out) < 0
        normal = unit((-normal if flip else normal) * (1 - swell) + unit(out) * swell)
        first = self.count
        for r in range(rows - 1):
            for i in range(columns - 1):
                a, b = first + r * columns + i, first + (r + 1) * columns + i
                self.faces.append((a, a + 1, b + 1, b) if flip else (a, b, b + 1, a + 1))
        self.count += rows * columns
        self.points.append(grid.reshape(-1, 3))
        self.normals.append(normal.reshape(-1, 3))
        self.colors.append(np.broadcast_to(color, grid.shape).reshape(-1, 3))
        u = np.broadcast_to(np.interp(np.linspace(0, 1, columns), np.linspace(0, 1, len(across)), across) if np.ndim(across) == 1 else across, (rows, columns))
        v_ = np.broadcast_to(np.interp(np.linspace(0, 1, rows), np.linspace(0, 1, len(along)), along)[:, None] if np.ndim(along) == 1 else along, (rows, columns))
        self.spots.append(np.stack([box[0] + (box[2] - box[0]) * u, box[1] + (box[3] - box[1]) * v_], -1).reshape(-1, 2))
        clay = Clay(grid.reshape(-1, 3).astype(np.float32), BONES)
        hold(clay)
        self.holds.append(clay.hold)

    def strip(self, line, out, half, camber, columns, color, hold, box, across=(0, 1), along=(0, 1), swell=0.0):
        """line을 따라가는 띠. 가운데가 out 쪽으로 볼록하다."""
        way = unit(np.gradient(line, axis=0))
        out = unit(out - way * np.sum(out * way, 1)[:, None])
        u = np.linspace(-1, 1, columns)
        grid = line[:, None] + np.cross(way, out)[:, None] * (half[:, None] * u)[..., None] - out[:, None] * (camber * half[:, None] * np.abs(u) ** 1.7)[..., None]
        self.add(grid, color, hold, out[:, None], box, across, along, swell=swell)

    def done(self, name, rig, material, dim):
        """dim은 (자리, 바깥쪽)을 받아 가려진 만큼 어둡게 하는 비율을 돌려준다."""
        at, out, color, spot, hold = (np.concatenate(a) for a in (self.points, self.normals, self.colors, self.spots, self.holds))
        color = color * dim(at, out)[:, None]
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata([(x, -z, y) for x, y, z in at.tolist()], [], self.faces)
        if material:
            mesh.materials.append(material)
            loops = np.empty(len(mesh.loops), np.int32)
            mesh.loops.foreach_get("vertex_index", loops)
            mesh.uv_layers.new(name="UVMap").data.foreach_set("uv", spot[loops].astype(np.float32).ravel())
        mesh.shade_smooth()
        mesh.normals_split_custom_set_from_vertices([(x, -z, y) for x, y, z in out.tolist()])
        paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
        paint.data.foreach_set("color", np.concatenate([np.clip(color, 0, 1), np.ones((len(at), 1))], 1).astype(np.float32).ravel())
        mesh.color_attributes.active_color = paint
        thing = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(thing)
        hold = np.where(hold < np.sort(hold, 1)[:, -4][:, None], 0, hold)
        hold /= hold.sum(1, keepdims=True)
        for n, bone in enumerate(BONES):
            group = thing.vertex_groups.new(name=bone)
            for i in np.nonzero(hold[:, n] > 0.01)[0]:
                group.add([int(i)], float(hold[i, n]), "REPLACE")
        thing.parent = rig
        thing.modifiers.new("Skeleton", "ARMATURE").object = rig
        made.append(thing)
        print(name, len(self.faces) * 2, "삼각형", at.min(0).round(2), at.max(0).round(2))


def nook(weaves, others):
    """겹친 깃과 가닥 사이의 그늘을 재는 함수."""
    where, faces = [], []
    for at, mesh in [(np.concatenate(w.points), w.faces) for w in weaves] + [(points(o), [tuple(f.vertices) for f in o.data.polygons]) for o in others]:
        faces += [tuple(i + len(where) for i in f) for f in mesh]
        where += at.tolist()
    tree = BVHTree.FromPolygons(where, faces)
    # 반구에 고르게 퍼진 열네 방향
    n = np.arange(14)
    high, turn = np.sqrt((n + 0.5) / 14), n * 2.399963
    rays = np.stack([np.sqrt(1 - high**2) * np.cos(turn), np.sqrt(1 - high**2) * np.sin(turn), high], 1)
    reach = 0.30

    def dim(at, out):
        a = unit(np.cross(out, np.where(np.abs(out[:, 1:2]) < 0.9, (0, 1, 0), (1, 0, 0))))
        b = np.cross(out, a)
        shut = np.zeros(len(at))
        for i, (p, x, y, z) in enumerate(zip(at + out * 0.012, a, b, out)):
            start = Vector(p)
            for one in rays @ np.stack([x, y, z]):
                far = tree.ray_cast(start, Vector(one), reach)[3]
                if far is not None:
                    shut[i] += 1 - far / reach
        # 구석은 차갑게 짙어진다.
        return 1 - 0.72 * smooth(0.08, 1.0, shut / len(rays))
    return dim


def unit(a):
    return a / np.maximum(np.linalg.norm(a, axis=-1, keepdims=True), 1e-9)


def curve(path, count):
    """점들을 모두 지나는 매끈한 곡선."""
    p = np.array(path, float)
    p = np.concatenate([[2 * p[0] - p[1]], p, [2 * p[-1] - p[-2]]])
    out = []
    for u in np.linspace(0, len(path) - 1, count):
        i = min(int(u), len(path) - 2)
        a, b, c, d = p[i:i + 4]
        t = u - i
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t**3))
    return np.array(out)


def shades(t, colors, stops=None):
    """stops(없으면 0에서 1까지 고르게)에 놓인 색들 사이."""
    tone = np.array([rgb(c) for c in colors])
    return np.stack([np.interp(t, np.linspace(0, 1, len(colors)) if stops is None else stops, tone[:, i]) for i in range(3)], -1)


def feather(w, root, tip, wide, hold, colors=(WHITE, SKY, MINT), face=(0, 0, -1), bend=0.0, sag=(0, 0, 0), rows=7, columns=3, box=DOWN, light=1.0):
    """깃 하나. face 쪽으로 볼록하고, 끝이 bend만큼 face 쪽으로 휜다. sag는 가운데가 처지는 쪽이다."""
    root, tip, face = (np.array(a, float) for a in (root, tip, face))
    long = np.linalg.norm(tip - root)
    # 둥근 끝에 줄을 촘촘히 둔다.
    t = 1 - (1 - np.linspace(0, 1, rows)) ** 1.9
    line = root + (tip - root) * t[:, None] + np.array(sag) * (4 * t * (1 - t))[:, None] + unit(face) * bend * long * (t**2)[:, None]
    half = wide * (0.30 + 0.70 * smooth(0, 0.45, t)) * np.sqrt(np.clip(1 - (np.clip(t - 0.62, 0, 1) / 0.38) ** 2.2, 0, 1))
    color = shades(np.broadcast_to(t[:, None], (rows, columns)), colors) * light * LUCK.uniform(0.90, 1.04)
    # 겹쳐 덮이는 뿌리는 그늘진다.
    color = color * (0.78 + 0.22 * smooth(0.0, 0.40, t))[:, None, None]
    w.strip(line, np.broadcast_to(face, line.shape), half, 0.24, columns, color, hold, box, along=t)


def tube_of(w, path, radii, color, hold, sides=6, box=BLANK, across=(0, 1), along=(0, 1), squash=1.0):
    """점들을 지나는 속이 빈 관."""
    path = np.array(path, float)
    way = unit(np.gradient(path, axis=0))
    side = unit(np.cross(way, np.where(np.abs(way[:, 1:2]) < 0.9, (0, 1.0, 0), (0, 0, 1.0))))
    up = np.cross(side, way)
    a = np.linspace(0, math.tau, sides + 1)
    out = np.cos(a)[None, :, None] * side[:, None] + np.sin(a)[None, :, None] * up[:, None] * squash
    grid = path[:, None] + out * np.broadcast_to(radii, len(path))[:, None, None]
    # 위를 보는 쪽이 밝다.
    glow = 0.82 + 0.22 * unit(out)[..., 1]
    w.add(grid, (rgb(color) if np.ndim(color) == 0 else color) * glow[..., None], hold, out, box, across, along, loop=True)


def bead(w, at, size, color, hold, face=(0, 0, -1), rows=6, sides=12, facets=0):
    """face 쪽으로 볼록한 보석이나 금 장식. size는 (반너비, 반높이, 두께)다."""
    face = unit(np.array(face, float))
    side = unit(np.cross((0, 1, 0), face))
    up = np.cross(face, side)
    a = np.linspace(0, math.tau, sides + 1)
    b = np.linspace(0, math.pi / 2, rows)[:, None]
    flat = np.cos(b) * np.cos(a), np.cos(b) * np.sin(a), np.broadcast_to(np.sin(b), (rows, sides + 1))
    grid = np.array(at) + flat[0][..., None] * side * size[0] + flat[1][..., None] * up * size[1] + flat[2][..., None] * face * size[2]
    out = flat[0][..., None] * side / size[0] + flat[1][..., None] * up / size[1] + (flat[2][..., None] + 0.05) * face / size[2]
    # 위의 반짝임과 아래로 스며 나온 속빛
    high = flat[1] * 0.75 - flat[0] * 0.45
    glow = 0.55 + 0.45 * smooth(0.3, -0.9, high) + 0.25 * smooth(0.1, 0.8, high)
    color = rgb(color) * glow[..., None]
    if facets:
        spark = np.exp(-((flat[0] + 0.28) ** 2 + (flat[1] - 0.38) ** 2) / 0.035)[..., None]
        color = color * (1 - spark) + rgb(0xF4FFFC) * spark
    w.add(grid, color, hold, out, loop=True)


GOLD, OLD_GOLD = 0xE8B64C, 0xA9742C
head = lambda k: k.on("Head")
chest = lambda k: k.on("Chest")


# ---- 머리카락

def tress(w, line, wide, hold, light=1.0, columns=5, seed=0, root=0.6):
    """머리카락 한 갈래. 빛깔은 키를 따라 하늘빛에서 옥빛으로 바뀐다."""
    rows = len(line)
    t = np.linspace(0, 1, rows)
    out = line - np.stack([np.zeros(rows), np.minimum(line[:, 1], 1.70), np.full(rows, 0.06)], 1)
    # 갈래는 흐르면서 조금씩 비틀린다.
    way = unit(np.gradient(line, axis=0))
    out = unit(out - way * np.sum(out * way, 1)[:, None])
    # 뿌리에서는 기왓장처럼 한쪽으로 조금 누워, 이웃과 엇갈려 뚫지 않는다.
    turn = 0.35 * np.sin(t * 5 + seed * 2.3) * smooth(0.3, 0.7, t) + 0.20 * math.copysign(1, line[-1, 0]) * smooth(0.6, 0.3, t)
    twist = out * np.cos(turn)[:, None] + np.cross(way, out) * np.sin(turn)[:, None]
    half = wide * (root + (1 - root) * smooth(0, 0.25, t)) * np.sin(np.clip((1 - t) / 0.50, 0, 1) * math.pi / 2) ** 0.85
    u = np.abs(np.linspace(-1, 1, columns))
    y = line[:, 1][:, None] + 0.05 * math.sin(seed * 5.1)
    tone = shades(np.broadcast_to(y, (rows, columns)), (0x86EBC6, 0x70E2C8, 0x6CD2DC, 0x80C6EC, 0x93CFF3), (0.55, 1.10, 1.38, 1.58, 1.92))
    # 정수리를 도는 윤기와, 가닥 가장자리의 그늘
    ring_ = np.exp(-(((line[:, 1] - 1.862 - 0.004 * math.sin(seed * 9)) / 0.042) ** 2)) + 0.45 * np.exp(-(((line[:, 1] - 1.12 - 0.05 * math.sin(seed * 4)) / 0.07) ** 2))
    shine = np.clip(0.70 * ring_[:, None] * (1 - u**2), 0, 1)[..., None]
    tone = tone * (1 - shine) + rgb(0xE6F8FF) * shine
    tone = tone * (1.0 - 0.22 * u**2)[None, :, None] * light * (0.80 + 0.20 * smooth(0, 0.10, t))[:, None, None] * 1.25
    start = LUCK.uniform(0, 1 - min(0.9, wide * 3.4))
    w.strip(line, twist, half, 0.24, columns, tone, hold, HAIR, (start, start + min(0.9, wide * 3.4)), (0.0, 1.0), swell=0.45)


# 가르마에서 자락까지 흐르는 길잡이 가닥. 앞의 둘은 어깨 앞으로, 뒤의 다섯은 등으로 내려온다. 오른쪽의 것이다.
FRONT = np.array([
    [(-0.004, 1.800, -0.216), (0.060, 1.828, -0.236), (0.140, 1.794, -0.222), (0.214, 1.715, -0.140), (0.258, 1.600, -0.045), (0.280, 1.455, -0.030), (0.292, 1.290, -0.130), (0.296, 1.100, -0.285), (0.320, 0.880, -0.340), (0.390, 0.640, -0.330)],
    [(-0.003, 1.945, -0.150), (0.085, 1.958, -0.160), (0.180, 1.885, -0.140), (0.250, 1.745, -0.075), (0.288, 1.580, -0.030), (0.312, 1.430, -0.030), (0.348, 1.270, -0.120), (0.390, 1.080, -0.230), (0.450, 0.880, -0.270), (0.560, 0.680, -0.250)],
])
BACK = np.array([
    [(-0.003, 1.985, -0.075), (0.100, 1.985, -0.080), (0.198, 1.900, -0.065), (0.275, 1.740, -0.020), (0.308, 1.560, 0.050), (0.322, 1.380, 0.200), (0.380, 1.120, 0.330), (0.500, 0.850, 0.380), (0.600, 0.580, 0.430), (0.730, 0.360, 0.470)],
    [(-0.003, 2.005, 0.010), (0.105, 1.996, 0.015), (0.205, 1.900, 0.040), (0.275, 1.735, 0.085), (0.295, 1.550, 0.150), (0.300, 1.370, 0.270), (0.350, 1.090, 0.370), (0.440, 0.790, 0.430), (0.500, 0.470, 0.500), (0.620, 0.180, 0.580)],
    [(-0.003, 1.995, 0.090), (0.090, 1.980, 0.110), (0.180, 1.885, 0.155), (0.232, 1.720, 0.205), (0.242, 1.540, 0.250), (0.245, 1.340, 0.320), (0.280, 1.050, 0.410), (0.330, 0.730, 0.480), (0.370, 0.380, 0.560), (0.450, 0.060, 0.660)],
    [(-0.003, 1.960, 0.165), (0.060, 1.935, 0.205), (0.120, 1.830, 0.255), (0.150, 1.680, 0.292), (0.150, 1.500, 0.315), (0.150, 1.300, 0.360), (0.165, 1.020, 0.440), (0.190, 0.690, 0.520), (0.200, 0.320, 0.610), (0.250, -0.030, 0.730)],
    [(0.002, 1.930, 0.200), (0.012, 1.890, 0.245), (0.025, 1.790, 0.290), (0.035, 1.660, 0.315), (0.035, 1.490, 0.330), (0.035, 1.290, 0.375), (0.035, 1.010, 0.455), (0.040, 0.680, 0.540), (0.050, 0.290, 0.640), (0.070, -0.080, 0.770)],
])


def flow(guides, q, s, lift, seed, trim=1.0, rows=36, wave=1.0, flick=0.0):
    """길잡이 사이의 q(0~1) 자리를 흐르는 가닥의 길. 볼 높이부터 물결치고, 끝은 flick만큼 바깥으로 말려 오른다."""
    at = q * (len(guides) - 1)
    i = min(int(at), len(guides) - 2)
    path = curve(guides[i] * (1 - at + i) + guides[i + 1] * (at - i), 80)
    steps = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    t = np.linspace(0, 1, rows) ** 1.1
    long = t * trim * steps[-1]
    line = np.stack([np.interp(long, steps, path[:, n]) for n in range(3)], 1)
    away = unit(line - np.stack([np.zeros(rows), np.minimum(line[:, 1], 1.70), np.full(rows, 0.06)], 1))
    loose = smooth(0.34, 0.95, long) * wave
    phase = long * 11.5 - 2.6 - q * 1.5 + 0.45 * math.sin(seed * 3.7)
    beside = unit(np.cross(np.gradient(line, axis=0), away))
    # 등 가운데에서는 두 쪽이 함께 물결쳐 사이가 벌어지지 않는다.
    same = s if guides is BACK and q > 0.55 else 1
    # 뜨는 높이는 가르마에서 천천히 벌어져야 정수리가 매끈하다.
    line = line + away * (lift * (0.3 + 0.7 * smooth(0, 0.34, long)) + 0.046 * np.cos(phase) * loose)[:, None] + beside * (same * 0.066 * np.sin(phase) * loose)[:, None]
    curl_ = flick * smooth(0.62, 1.0, t)
    line = line + np.stack([0.9 * curl_, 0.75 * curl_ * smooth(0.80, 1.0, t), -0.25 * curl_], 1)
    return line * (s, 1, 1)


def hair(w):
    """가운데 가르마에서 갈라져 이마를 비켜 흐르고, 물결치며 등을 덮는다."""
    # 가닥 사이로 비치는 두피 자리를 짙은 머리카락으로 막는다.
    turn = np.linspace(-math.pi, math.pi, 33)
    down = np.radians(np.interp(np.abs(turn), np.radians((0, 25, 50, 75, 100, 180)), (58, 62, 74, 92, 112, 122)))
    k = np.linspace(0, 1, 9)[:, None]
    cap = np.stack([np.sin(k * down) * np.sin(turn) * 0.238, np.cos(k * down) * 0.288, -np.sin(k * down) * np.cos(turn) * 0.256], -1)
    w.add(cap + (0, 1.695, 0.02), rgb(0x4E9CCB), head, cap, HAIR, (0, 0.5, 0), (0, 0.4), loop=True)
    for s, end in ((1, "R"), (-1, "L")):
        front = lambda k: k.limb("Head", "Lock" + end, "Curl" + end, soft=0.24)
        back = lambda k: k.limb("Head", "Hair1", "Hair2", "Hair3", soft=0.30)
        n = s * 0.5 + 3
        # 밑에 깔린 넓고 짙은 갈래, 겉의 갈래, 위에 뜬 가는 가닥
        for i in range(11):
            tress(w, flow(BACK, i / 10, s, -0.026, i + n, 0.80 + 0.12 * math.sin(i * 2.3), 26), 0.105, back, 0.62, 4, i + n)
        for i in range(4):
            tress(w, flow(FRONT, 0.28 * i, s, -0.018, i + n, 0.80, 26), 0.060, front, 0.70, 4, i + n)
        for i in range(19):
            tress(w, flow(BACK, (i + 0.3 * math.sin(i * 4.1 + n)) / 18 if 0 < i < 18 else i / 18, s, 0.016, i + n * 2, 0.84 + 0.16 * math.sin(i * 1.9 + n)), 0.060 + 0.012 * math.sin(i * 2.7), back, 0.95 + 0.07 * math.sin(i * 3.3), 5, i + n)
        for i in range(9):
            tress(w, flow(FRONT, i / 8, s, 0.016, i + n * 3, 0.66 + 0.34 * math.sin(i * 2.2 + n) ** 2, flick=0.05), 0.044 + 0.006 * math.sin(i * 2.7), front, 0.97 + 0.07 * math.sin(i * 3.1), 5, i + n)
        # 턱과 어깨 높이에서 끊겨 바깥으로 말리는 짧은 층
        for i, (guides, q, trim, flick) in enumerate(((FRONT, 0.25, 0.40, 0.085), (FRONT, 0.75, 0.46, 0.110), (FRONT, 0.50, 0.56, 0.120), (BACK, 0.04, 0.46, 0.120), (BACK, 0.16, 0.56, 0.130), (BACK, 0.30, 0.62, 0.110))):
            tress(w, flow(guides, q, s, 0.030, i * 1.3 + n, trim, 30, 1.0, flick), 0.036, front if guides is FRONT else back, 1.02, 5, i + n)
        for i in range(13):
            tress(w, flow(BACK, LUCK.random(), s, 0.036, i * 1.7 + n, LUCK.uniform(0.6, 1.0), 32, 1.25, 0.04), 0.018, back, 1.06, 3, i + n)
        for i in range(6):
            tress(w, flow(FRONT, 0.05 + 0.18 * i, s, 0.032, i * 1.9 + n, LUCK.uniform(0.5, 0.95), 32, 1.25, 0.07), 0.014, front, 1.06, 3, i + n)
        # 이마를 비켜 관자놀이와 볼 옆으로 굽이치는 잔머리
        for i, (path, wide) in enumerate((
            ([(0.012, 1.822, -0.232), (0.062, 1.812, -0.246), (0.118, 1.762, -0.232), (0.168, 1.700, -0.198), (0.212, 1.655, -0.150), (0.262, 1.640, -0.110)], 0.017),
            ([(0.040, 1.840, -0.236), (0.120, 1.795, -0.234), (0.182, 1.715, -0.188), (0.222, 1.620, -0.105), (0.216, 1.530, -0.085), (0.236, 1.455, -0.110), (0.276, 1.432, -0.115), (0.292, 1.462, -0.095)], 0.017),
            ([(0.060, 1.848, -0.232), (0.150, 1.790, -0.215), (0.212, 1.700, -0.140), (0.240, 1.600, -0.075), (0.232, 1.500, -0.060), (0.240, 1.405, -0.105), (0.282, 1.352, -0.130), (0.318, 1.372, -0.110)], 0.019),
            ([(0.010, 1.826, -0.232), (0.045, 1.830, -0.250), (0.088, 1.796, -0.250), (0.126, 1.742, -0.232), (0.160, 1.712, -0.208)], 0.010),
        )):
            tress(w, curve(np.array(path) * (s, 1, 1), 22), wide, head, 1.02, 3, i + n, 0.25)
        ear_wing(w, s)
    # 정수리의 볏
    for x, y, z, wide in ((-0.150, 2.085, 0.030, 0.036), (0.150, 2.085, 0.030, 0.036), (-0.085, 2.165, 0.010, 0.042), (0.085, 2.165, 0.010, 0.042), (0, 2.235, -0.035, 0.046)):
        feather(w, (x * 0.30, 1.945, -0.100 - 0.02 * (x == 0)), (x, y, z), wide, lambda k: k.on("Crest"), (PALE, WHITE, WHITE), face=(x * 1.5, 0.15, -1), bend=-0.10, rows=9, columns=5, box=QUILL)


def ear_wing(w, s):
    """귀 위의 작은 날개. 앞전은 곧게 서고 깃은 뒤로 부챗살처럼 눕는다."""
    root = np.array([0.278, 1.655, -0.070])
    for row, (count, long, wide, deep, box) in enumerate(((8, 0.42, 0.036, 0.020, QUILL), (7, 0.27, 0.034, 0.0, DOWN), (6, 0.15, 0.030, -0.016, DOWN))):
        for i in range(count):
            q = i / (count - 1)
            a = math.radians(74 - 88 * q)
            at = root + np.array([0.012 + 0.035 * q, 0.075 - 0.085 * q, deep + 0.030 * q])
            size = long * (1.0 - 0.42 * q)
            tip = at + size * np.array([math.cos(a) * 0.80 + 0.06, math.sin(a), 0.50 * math.cos(a) + 0.12])
            feather(w, at * (s, 1, 1), tip * (s, 1, 1), wide * (1 - 0.15 * q), head, (PALE, WHITE, WHITE) if row else (PALE, WHITE, PALE), face=(s * 0.45, 0.1, -1), sag=(s * 0.030 * (1 - q), 0.012, 0), bend=-0.05, rows=8 if row == 0 else 6, columns=5 if row == 0 else 3, box=box)


# ---- 깃옷

def ring_of(count, shift=0.0):
    """앞에서부터 도는 각도의 (옆, 앞뒤)."""
    return [(math.sin(a), -math.cos(a)) for a in (math.tau * (i + shift) / count for i in range(count))]


def blend(a, b, t):
    return a * (1 - t) + b * t


def cape(c, d, q):
    """어깨를 덮는 깃 망토의 겉면. q는 목(0)에서 자락(1)이다."""
    side = abs(c) ** 1.6
    ahead = d < 0
    path = [(c * 0.094, 1.335, 0.078 + d * 0.100),
            (c * 0.170, blend(1.255 if ahead else 1.275, 1.318, side), 0.080 + d * (0.205 if ahead else 0.165)),
            (c * 0.270, blend(1.140 if ahead else 1.180, 1.296, side), 0.080 + d * (0.345 if ahead else 0.235)),
            (c * (0.300 + 0.12 * side), blend(0.985 if ahead else 1.030, 1.225, side), 0.075 + d * (0.455 if ahead else 0.270))]
    p = np.array(path)
    t = min(max(q, 0), 1.2) * 3
    i = min(int(t), 2)
    return curve(path, 31)[int(round(min(q, 1) * 30))] + (p[3] - p[2]) * max(q - 1, 0) * 3


def shoulders(k):
    """망토의 어깨 자락은 바깥으로 갈수록 팔을 따라 들린다."""
    k.on("Chest")
    order = list(k.bones)
    for s, end in ((1, "R"), (-1, "L")):
        how = 0.8 * smooth(0.13, 0.40, s * k.p[:, 0])
        k.hold[:, order.index("Arm" + end)] = how
        k.hold[:, order.index("Chest")] -= how


def capelet(w):
    around = ring_of(32) + ring_of(32)[:1]
    under = np.array([[cape(c, d, q) for c, d in around] for q in np.linspace(0, 0.92, 7)])
    w.add(under * 0.985 + np.array([0, 1.2, 0.07]) * 0.015 - (0, 0.012, 0), rgb(0xBFE0F0), shoulders, [[(c, 0.5, d) for c, d in around]] * 7, loop=True)
    for start, long, count, wide, colors in ((0.62, 0.46, 30, 0.046, (PALE, 0x8CC8E4, SKY, 0x7FDCD0)), (0.42, 0.40, 28, 0.043, (WHITE, WHITE, 0xAEDCEE)), (0.22, 0.36, 24, 0.038, (WHITE, WHITE, PALE)), (0.03, 0.34, 20, 0.032, (WHITE, WHITE, WHITE))):
        for i, (c, d) in enumerate(ring_of(count, 0.5 * (count // 2 % 2))):
            a, b, e = cape(c, d, start), cape(c, d, start + long / 2), cape(c, d, start + long * LUCK.uniform(0.94, 1.08))
            out = unit(np.cross(e - a, np.array([d, 0, -c])))
            out = out if out @ np.array([c, 0.6, d]) > 0 else -out
            feather(w, a + out * 0.004, e + out * 0.016, wide, shoulders, colors, face=out, sag=b - (a + e) / 2 + out * 0.012, rows=6, light=1.5)


def collar(w, gems):
    """목을 감싸고 곧게 선 흰 깃띠와, 그 둘레에서 바깥으로 젖혀지는 깃."""
    a = np.linspace(0, math.tau, 33)
    c, d = np.sin(a), -np.cos(a)
    # 앞은 턱에 닿지 않게 낮다.
    tall = 1 - 0.36 * smooth(0.25, 1.0, -d)
    # 마지막 줄은 고개를 젖혀도 몸옷 속이 들여다보이지 않게 목 둘레를 막는다.
    grid = [np.stack([c * (0.099 + r), 1.255 + high * tall, 0.086 + d * (0.106 + r)], -1) for high, r in ((0, 0.046), (0.030, 0.034), (0.075, 0.030), (0.120, 0.036), (0.135, 0.036), (0.120, 0.022), (0.060, 0.016), (0.055, -0.090))]
    w.add(grid, rgb(WHITE) * 2.2, chest, [np.stack([c, a * 0, d], -1)] * 8, DOWN, (0, 1, 0, 1, 0), (0.2, 0.8), loop=True)
    for row, (count, r, y, high, flare, wide) in enumerate(((25, 0.030, 0.085, 0.130, 0.055, 0.026), (25, 0.038, 0.075, 0.090, 0.060, 0.024))):
        for c, d in ring_of(count, 0.5 * (row % 2)):
            tall = 1 - 0.36 * smooth(0.25, 1.0, -d)
            feather(w, (c * (0.099 + r), 1.255 + y * tall, 0.086 + d * (0.106 + r)), (c * (0.099 + r + flare), 1.255 + (y + high) * tall, 0.086 + d * (0.106 + r + flare)), wide, chest, (WHITE, WHITE, WHITE), face=(c, -0.25, d), bend=0.05, sag=(c * -0.012, 0, d * -0.012), rows=7, light=2.0)
    jewel(gems, (0, 1.300, -0.104), 0.036, 0.041, chest, (0, 0.10, -1))


def jewel(gems, at, wide, tall, hold, face, color=0x1FA58C):
    """금테를 두른 옥구슬."""
    at, face = np.array(at, float), unit(np.array(face, float))
    side = unit(np.cross((0, 1, 0), face))
    up = np.cross(face, side)
    a = np.linspace(0, math.tau, 19)
    bead(gems, at - face * 0.010, (wide * 1.22, tall * 1.20, 0.016), OLD_GOLD, hold, face, 3, 18)
    tube_of(gems, [at + side * math.cos(t) * wide * 1.10 + up * math.sin(t) * tall * 1.09 for t in a], 0.0072, GOLD, hold, 5)
    bead(gems, at, (wide, tall, 0.026), color, hold, face, 6, 18, 1)


LEVELS = (0.30, 0.40, 0.50, 0.60, 0.70, 0.80, 0.90, 1.00, 1.10, 1.20, 1.30)
HALF = (0.222, 0.206, 0.190, 0.181, 0.186, 0.206, 0.224, 0.228, 0.215, 0.165, 0.100)
AHEAD = (-0.262, -0.268, -0.270, -0.274, -0.286, -0.304, -0.316, -0.300, -0.236, -0.130, -0.045)
BEHIND = (0.175, 0.145, 0.105, 0.080, 0.092, 0.128, 0.170, 0.205, 0.226, 0.222, 0.185)


def torso(a, y, puff=0.0):
    """몸옷의 겉면. a는 앞에서 옆으로 도는 각도다."""
    half, front_, rear = (np.interp(y, SMOOTH_Y, line) for line in SMOOTH)
    c, d = np.sin(a), -np.cos(a)
    n = (np.abs(c) ** 2.25 + np.abs(d) ** 2.25) ** (-1 / 2.25)
    return np.stack([c * n * (half + puff), np.broadcast_to(y, np.shape(c * n)), (front_ + rear) / 2 + d * n * ((rear - front_) / 2 + puff)], -1)


SMOOTH_Y = np.linspace(0.30, 1.30, 41)
SMOOTH = [curve([(q, 0, 0) for q in line], 41)[:, 0] for line in (HALF, AHEAD, BEHIND)]


def bodice(w, gems):
    """깃 비늘을 짜 넣은 남색 몸옷과, 금빛 허리띠."""
    waist = lambda k: k.limb("Hips", "Spine", "Chest", soft=0.12)
    a, y = np.linspace(-math.pi, math.pi, 41), np.linspace(0.32, 1.27, 18)
    grid = np.stack([torso(a, q) for q in y])
    w.add(grid, np.array([1.0, 1.0, 1.0]), waist, np.broadcast_to(np.stack([np.sin(a), a * 0, -np.cos(a)], -1), grid.shape), CLOTH, (1, 0, 1), loop=True)
    hips = lambda k: k.on("Hips")
    a = np.linspace(-math.pi, math.pi, 37)
    # 허리띠는 앞이 처진다.
    level = lambda lift: 0.415 + lift - 0.040 * (1 + np.cos(a)) / 2
    band = np.stack([np.stack([torso(np.array([t]), q, 0.020 + r)[0] for t, q in zip(a, level(lift))]) for lift, r in ((-0.036, 0.0), (-0.018, 0.008), (0.018, 0.008), (0.036, 0.0))])
    w.add(band, rgb(0x2A5F92) * 0.8, hips, band - (0, 0.4, -0.05), loop=True)
    for lift in (-0.037, 0.037):
        tube_of(gems, [torso(np.array([t]), q, 0.024)[0] for t, q in zip(a, level(lift))], 0.0085, GOLD, hips, 5)
    for t in np.linspace(-math.pi, math.pi, 17)[:-1]:
        if abs(t) > 0.3:
            at = torso(np.array([t]), 0.415 - 0.040 * (1 + math.cos(t)) / 2, 0.030)[0]
            bead(gems, at, (0.013, 0.017, 0.010), GOLD, hips, (math.sin(t), 0, -math.cos(t)), 4, 8)
    jewel(gems, (0, 0.378, -0.298), 0.046, 0.054, hips, (0, 0.05, -1), 0x2F8FC4)
    for s in (1, -1):
        # 보석 양옆으로 펼친 금빛 깃
        for i, (up, long) in enumerate(((0.030, 0.085), (0.004, 0.100), (-0.022, 0.080))):
            root, tip = torso(np.array([s * 0.13]), 0.378 + up * 0.5, 0.034)[0], torso(np.array([s * (0.13 + long * 3.6)]), 0.392 + up * 1.6, 0.036)[0]
            leaf(gems, root, tip, 0.014, hips)


def leaf(gems, root, tip, wide, hold, face=(0, 0, -1), color=GOLD):
    """금으로 두드린 깃 하나."""
    root, tip = np.array(root, float), np.array(tip, float)
    t = np.linspace(0, 1, 6)
    half = wide * np.sin(np.pi * np.clip(t * 0.86 + 0.14, 0, 1)) ** 0.8
    line = root + (tip - root) * t[:, None]
    gems.strip(line, np.broadcast_to(np.array(face, float), line.shape), half, 0.5, 3, rgb(color) * np.array([0.72, 1.12, 0.72])[None, :, None], hold, BLANK)


def sleeves(w, gems):
    """어깨에서 팔꿈치까지의 하늘빛 비단 소매와, 긴 장갑 위의 깃 토시."""
    for s, end in ((1, "R"), (-1, "L")):
        arm = lambda k: k.limb("Chest", "Arm" + end, "Fore" + end, "Hand" + end, soft=0.09)
        x = np.linspace(0.12, 0.615, 15)
        path = np.stack([s * x, np.interp(x, (0.12, 0.3, 0.6), (1.135, 1.168, 1.174)), np.full(15, 0.090)], 1)
        # 주름이 잡힌 소매
        radii = np.interp(x, (0.12, 0.22, 0.33, 0.48, 0.60, 0.615), (0.108, 0.104, 0.096, 0.083, 0.080, 0.080)) * (1 + 0.030 * np.sin(x * 70) * smooth(0.22, 0.4, x))
        # 깃 사이로 비쳐도 구멍으로 보이지 않게 망토 자락과 같은 빛깔이다.
        tube_of(w, path, radii, 0xA9D9EE, arm, 14, WIND, (0.1, 0.9, 0.1), (0.05, 0.95))
        tube_of(w, [(s * q, 1.174, 0.090) for q in (0.54, 0.58, 0.62, 0.640)], (0.080, 0.090, 0.093, 0.086), WHITE, arm, 14, DOWN, (0.1, 0.9, 0.1), (0.3, 0.7))
        fore = lambda k: k.on("Fore" + end)
        # 토시의 금테와, 장갑 끝을 여미는 팔찌
        for at, y, up, wide, thick, hold in ((0.628, 1.174, 0.094, 0.098, 0.0075, arm), (0.643, 1.174, 0.088, 0.092, 0.0045, arm), (1.168, 1.183, 0.053, 0.064, 0.0065, fore), (1.186, 1.183, 0.051, 0.062, 0.0045, fore)):
            tube_of(gems, [(s * at, y + math.sin(t) * up, 0.090 + math.cos(t) * wide) for t in np.linspace(0, math.tau, 19)], thick, GOLD, hold, 5)
        bead(gems, (s * 1.176, 1.183, 0.090 - 0.062), (0.013, 0.015, 0.010), 0x1FA58C, fore, (0, 0, -1), 5, 10, 1)
        for row, (at, r, flare, long, count, wide, colors) in enumerate(((0.595, 0.092, 0.045, 0.170, 13, 0.036, (PALE, 0x9BD0E8, SKY)), (0.605, 0.096, 0.028, 0.115, 12, 0.034, (WHITE, WHITE, PALE)), (0.612, 0.099, 0.022, 0.070, 11, 0.030, (WHITE, WHITE, WHITE)))):
            for c, d in ring_of(count, 0.5 * (row % 2)):
                feather(w, (s * at, 1.174 + c * r, 0.090 + d * r), (s * (at - long), 1.170 + c * (r + flare), 0.090 + d * (r + flare)), wide, arm, colors, face=(s * 0.3, c, d), rows=6)


def gown(c, d, q, puff=0.0):
    """치마의 겉면. q는 허리(0)에서 앞자락(1)이다. 뒤는 더 길고 넓다."""
    train = 0.24 * max(d, 0)
    r = curve([(0.205, 0, 0), (0.325, 0, 0), (0.415, 0, 0), (0.500, 0, 0), (0.610, 0, 0)], 41)[int(round(min(q, 1) * 40))][0] + puff
    y = 0.395 - (0.94 + train) * q
    return np.array([c * r, y, -0.045 + d * r * (0.96 + train * q)]) + np.array([c * 0.12, 0, d * 0.12]) * max(q - 1, 0)


def skirt(w):
    """꽃잎처럼 겹친 비단 자락과, 그 위의 깃."""
    loose = lambda k: k.skirt("Hips", "SkirtR", "SkirtB", "SkirtL", "SkirtF", top=0.30, low=-0.42)
    ring_ = ring_of(24) + ring_of(24)[:1]
    lining = np.array([[gown(c, d, q, -0.050) for c, d in ring_] for q in np.linspace(0, 0.62, 5)])
    w.add(lining, rgb(0x1B3A5E), loose, lining - (0, 0, -0.045), loop=True)
    for layer, (count, long, wide, puff) in enumerate(((9, 1.0, 0.225, -0.006), (9, 0.84, 0.205, 0.016))):
        for i, (c, d) in enumerate(ring_of(count, 0.5 * layer)):
            t = 1 - (1 - np.linspace(0, 1, 11)) ** 1.9
            long_ = long * (1 + 0.05 * math.sin(i * 2.7 + layer))
            line = np.array([gown(c, d, q * long_, puff) for q in t]) + np.array([c, 0.25, d]) * (0.055 * t**3)[:, None]
            half = wide * (0.42 + 0.58 * smooth(0, 0.6, t)) * np.clip(1 - (np.clip(t - 0.50, 0, 1) / 0.50) ** 1.9, 0, 1) ** 0.72
            out = np.broadcast_to(np.array([c, 0.25, d]), line.shape)
            u = np.linspace(-1, 1, 6)
            way = unit(np.gradient(line, axis=0))
            beside = unit(np.cross(way, out))
            # 자락은 물결치고, 가장자리는 몸을 따라 감긴다.
            ruffle = 0.024 * np.sin(u * 5.5 + i * 1.3) * t[:, None] ** 1.5 - 0.62 * (half[:, None] * np.abs(u)) ** 2 / 0.40
            grid = line[:, None] + beside[:, None] * (half[:, None] * u)[..., None] + out[:, None] * ruffle[..., None]
            w.add(grid, np.array([1.0, 1.0, 1.0]) * (0.86 + 0.14 * layer) * np.linspace(0.85, 1.0, 11)[:, None, None], loose, out[:, None], PETAL, along=t)
    for start, long, count, wide, colors, puff in ((0.0, 0.50, 15, 0.086, (WHITE, 0xBFE2F1, 0x7CC3E4, SKY), 0.026), (0.0, 0.34, 15, 0.078, (WHITE, WHITE, WHITE, 0xA9D9EC), 0.042), (0.0, 0.17, 17, 0.054, (WHITE, WHITE, WHITE), 0.054)):
        for i, (c, d) in enumerate(ring_of(count, 0.5 * (long < 0.4))):
            a, e = gown(c, d, start, 0.012), gown(c, d, start + long * LUCK.uniform(0.92, 1.10), puff)
            feather(w, a, e, wide, loose, colors, face=(c, 0.3, d), sag=gown(c, d, start + long / 2, puff) - (a + e) / 2 + np.array([c, 0, d]) * 0.010, rows=8, columns=5 if long > 0.2 else 3, box=QUILL if long > 0.2 else DOWN)


def ribbons(w):
    """등 뒤로 나부끼는 두 갈래 띠."""
    for s, end in ((1, "R"), (-1, "L")):
        sash = lambda k: k.limb("Spine", "Sash" + end, "Bow" + end, soft=0.24)
        for path, wide, light in (([(0.02, 0.44, 0.19), (0.09, 0.30, 0.34), (0.18, 0.02, 0.46), (0.22, -0.28, 0.52), (0.33, -0.62, 0.66)], 0.052, 1.0), ([(0.01, 0.43, 0.18), (0.05, 0.24, 0.33), (0.08, -0.06, 0.44), (0.14, -0.36, 0.55)], 0.040, 0.8)):
            line = curve([(s * x, y, z) for x, y, z in path], 27)
            t = np.linspace(0, 1, 27)
            line[:, 0] += s * 0.025 * np.sin(t * 9)
            out = np.stack([s * 0.5 * np.sin(t * 5), np.full(27, 0.3), np.ones(27)], 1)
            w.strip(line, out, wide * (0.35 + 0.65 * smooth(0, 0.3, t)) * np.sqrt(np.clip((1 - t) * 2.2, 0, 1)), 0.25, 4, np.array([1.0, 1.0, 1.0]) * light, sash, PETAL, along=t * 0.90)
        # 매듭의 고리
        loop = curve([(s * 0.01, 0.43, 0.19), (s * 0.12, 0.52, 0.29), (s * 0.21, 0.47, 0.32), (s * 0.15, 0.38, 0.27), (s * 0.01, 0.42, 0.20)], 13)
        w.strip(loop, loop - np.array([s * 0.12, 0.45, 0.24]), np.full(13, 0.036), 0.1, 3, np.array([1.0, 1.0, 1.0]), lambda k: k.on("Spine"), PETAL, (0.1, 0.9), (0.15, 0.6))


# ---- 날개

def wing(w, s, end):
    """세 마디 날개. 깃은 저마다 뼈 하나를 따라, 접으면 겹치고 펴면 부채처럼 벌어진다."""
    arm = curve([(0.12, 0.98, 0.22), (0.30, 1.16, 0.33), (0.62, 1.42, 0.39), (0.98, 1.54, 0.42), (1.36, 1.63, 0.44), (1.66, 1.70, 0.46), (1.88, 1.82, 0.46)], 61)
    place = lambda q: arm[int(round(q * 60))]
    bone_of = lambda q: "Wing" if q < 0.42 else "Tip" if q < 0.78 else "Plume"
    follow = lambda k: k.limb("Chest", "Wing" + end, "Tip" + end, "Plume" + end, soft=0.1)
    tube_of(w, arm[::5] * (s, 1, 1), np.interp(np.linspace(0, 1, 13), (0, 0.2, 0.7, 1), (0.034, 0.028, 0.018, 0.004)), WHITE, follow, 7, DOWN, (0.1, 0.9, 0.1), (0, 0.9))
    # 큰 깃, 가운뎃깃, 덮깃, 앞전의 솜깃, 뒤쪽의 덮깃. 바깥으로 갈수록 길고 위로 뻗는다.
    for row, (count, long, wide, z, lift, columns, rows, box, colors) in enumerate((
        (21, 1.06, 0.080, 0.040, -0.02, 5, 10, QUILL, (0x7FBEDF, 0x4A9ACB, 0x3F92C2, 0x52BCCB, MINT, 0x8CF0CC)),
        (20, 0.60, 0.066, 0.010, -0.01, 5, 7, QUILL, (WHITE, 0xB4DAEC, 0x7FC1E2, 0x5AA9D6)),
        (20, 0.37, 0.058, -0.016, 0.0, 3, 6, DOWN, (WHITE, WHITE, 0xCFE8F3, 0x9CD0E8)),
        (20, 0.22, 0.050, -0.036, 0.012, 3, 5, DOWN, (WHITE, WHITE, WHITE, PALE)),
        (24, 0.150, 0.042, -0.040, 0.022, 3, 5, DOWN, (WHITE, WHITE, WHITE)),
        (28, 0.149, 0.038, -0.026, 0.044, 3, 5, DOWN, (WHITE, WHITE, WHITE)),
        (18, 0.46, 0.066, 0.062, -0.005, 3, 6, DOWN, (WHITE, 0xB4DAEC, 0x7FC1E2)),
        (18, 0.20, 0.054, 0.066, 0.030, 3, 5, DOWN, (WHITE, WHITE, PALE)),
    )):
        for i in range(count):
            q = min(0.09 + 0.91 * (i + 0.17 * (row % 3)) / (count - 1), 1.0)
            size, a = long * (0.60 + 0.44 * smooth(0.35, 0.95, q)) * LUCK.uniform(0.97, 1.03), math.radians(-78 + 124 * q**1.7)
            thick = np.interp(q, (0, 0.2, 0.7, 1), (1.0, 1.0, 0.75, 0.35))
            at = place(q) + np.array([0, lift * thick, z * thick + 0.005 * (i % 2)])
            # 앞전의 짧은 깃은 팔을 따라 눕고 등성이를 넘어 감싼다.
            along = math.atan2(*(place(min(q + 0.05, 1)) - place(q - 0.05))[[1, 0]])
            a += (along - a) * {0.150: 0.62, 0.149: 0.86}.get(long, 0)
            tip = at + size * np.array([math.cos(a), math.sin(a), 0.10 if z < 0.05 else 0.14])
            name = bone_of(q)
            feather(w, at * (s, 1, 1), tip * (s, 1, 1), wide * (1.05 - 0.22 * q), lambda k: k.on(name + end), colors, face=(0, 0.7 if long == 0.149 else 0.12, -1 if z < 0.05 else 1), sag=(s * 0.055 * size, -0.045 * size, 0), rows=rows, columns=columns, box=box)


# ---- 회오리

AIR = 0xD2F6EE, 0xB4E8EA, 0x9AD6E8, 0x84C4E2


def whirl(y):
    """높이 y에서 회오리의 반지름. """
    return np.interp(y, (-1.80, -1.70, -1.55, -1.30, -1.0, -0.65, -0.3, 0.1), (0.030, 0.060, 0.098, 0.155, 0.220, 0.250, 0.220, 0.12))


def wander(y):
    """회오리의 가운데. 뱀처럼 휘어 내려간다."""
    low = np.clip((-0.4 - y) / 1.4, 0, 1)
    return 0.095 * low * np.sin(low * 4.6), 0.02 + 0.12 * low**1.5


def wind(w):
    """층층이 감아 도는 바람결. 저마다 굵기와 기울기와 길이가 달라, 감긴 띠가 아니라 흐르는 바람으로 보인다."""
    follow = lambda k: k.limb("Hips", "Tail1", "Tail2", "Tail3", soft=0.16)
    # 비스듬한 결이 도는 기둥. 결이 이어지게 그림을 접어 가며 두른다.
    turn, y = np.meshgrid(np.linspace(-math.pi, math.pi, 33), np.linspace(-0.12, -1.79, 28))
    swirl = turn + y * 6.0
    mx, mz = wander(y)
    r = whirl(y) * (0.62 + 0.17 * np.sin(swirl * 2) + 0.09 * np.sin(swirl * 3 + 1.0)) * smooth(-0.12, -0.30, y)
    grid = np.stack([mx + np.sin(turn) * r, y, mz - np.cos(turn) * r], -1)
    fold = lambda x: np.abs((x + 1) % 2 - 1)
    tone = shades((y + 1.76) / 1.64, AIR) * (0.98 + 0.22 * np.sin(swirl * 2 + 0.5))[..., None]
    w.add(grid, tone, follow, grid - np.stack([mx, y, mz], -1), WIND, fold(turn / math.pi + y * 1.9), fold(turn / math.pi) * 0.6, loop=True)
    luck = np.random.default_rng(23)
    count = 84
    for i in range(count):
        q = (i + luck.random()) / count
        high = -0.24 - 1.52 * q**0.90
        wisp = i % 3 == 2
        span = luck.uniform(1.2, 2.6) if wisp else luck.uniform(1.6, 3.8)
        n = int(5 + span * 3.2)
        t = np.linspace(0, 1, n)
        turns = i * 2.399 + t * span
        y = high + 0.115 * (t - 0.5) * span * (1 - 0.4 * q)
        # 겉결은 기둥에 붙어 돌다가 끝자락이 바깥으로 풀려난다.
        r = whirl(y) * (luck.uniform(0.94, 1.08) + (luck.uniform(0.30, 0.95) if wisp else luck.uniform(0.0, 0.16)) * smooth(0.3, 1.0, t) ** 1.3 * smooth(-0.55, -1.0, high))
        if i >= count - 9:
            # 바닥을 쓸며 퍼지는 바람
            y, r = -1.79 + luck.uniform(0.01, 0.10) * t**0.7 + 0.01 * (i % 3), 0.06 + luck.uniform(0.16, 0.34) * t**0.8
        mx, mz = wander(y)
        line = np.stack([mx + np.sin(turns) * r, y, mz - np.cos(turns) * r], 1)
        out = np.stack([np.sin(turns), np.full(n, -0.30), -np.cos(turns)], 1)
        tall = (luck.uniform(0.007, 0.016) if wisp else luck.choice((0.016, 0.026, 0.040, 0.066)) * (1.1 - 0.5 * q)) * np.sin(np.pi * t**luck.uniform(0.7, 1.3)) ** 0.9
        tint = shades(np.full((n, 3), luck.random() * 0.75 + 0.2 * q), (WHITE, 0xDCEFF7, 0xA9D6EA, 0x93E3D4))
        start = luck.uniform(0, 0.7)
        # 가장자리는 기둥의 빛깔로 스며, 두른 띠가 아니라 짙어진 바람으로 보인다.
        fade = np.array([0.8, 0.0, 0.8])[None, :, None] * (0.4 if wisp else 1.0)
        tint = tint * (1 - fade) + shades((y + 1.76) / 1.64, AIR)[:, None] * fade
        w.strip(line, out, tall, 0.35, 3, tint * luck.uniform(0.9, 1.05), follow, WIND, (start, start + 0.3), (0, 0.6), swell=0.35)


def diamond(w):
    """이마 한가운데의 노란 금강석. 모가 난 면마다 밝기가 다르다."""
    at, tall, wide, thick = np.array([0, 1.729, -0.213]), 0.055, 0.032, 0.019
    rim = [np.array(p, float) for p in ((0, tall, 0), (wide, 0, 0), (0, -tall, 0), (-wide, 0, 0))]
    for i, light in enumerate((1.0, 0.78, 0.66, 1.15)):
        a, b = rim[i], rim[(i + 1) % 4]
        out = unit(np.array([(a + b)[0] / wide**2, (a + b)[1] / tall**2, -1.6 / thick * 0.5]))
        inner = np.array([0, 0, -thick])
        w.add([[at + a, at + b], [at + a * 0.42 + inner, at + b * 0.42 + inner]], rgb(0xFFC928) * light, head, out, swell=1.0)
        w.add([[at + a * 0.42 + inner, at + b * 0.42 + inner], [at + inner * 1.05] * 2], rgb(0xFFEC9A) * (0.8 + 0.3 * light), head, (0, 0, -1), swell=1.0)


def charm(gems):
    """허리띠에 납작하게 꽂은 금빛 바람개비. 선물 받은 것이고, 마지막 층에서는 아리가 든다."""
    hips = lambda k: k.on("Hips")
    at, face = torso(np.array([0.62]), 0.385, 0.040)[0], unit(np.array([0.55, 0.05, -1.0]))
    side = unit(np.cross((0, 1, 0), face))
    up = np.cross(face, side)
    for i in range(4):
        a = i * math.pi / 2 + 0.4
        way, turn = side * math.cos(a) + up * math.sin(a), up * math.cos(a) - side * math.sin(a)
        leaf(gems, at + way * 0.006, at + way * 0.050 + turn * 0.022, 0.017, hips, face, GOLD if i % 2 else 0x8FE3DC)
    bead(gems, at + face * 0.004, (0.010, 0.010, 0.010), GOLD, hips, face, 5, 10)


# ---- 공주에게서 가져온 얼굴과 팔

def hsv(c):
    top, low = c.max(-1), c.min(-1)
    turn = np.degrees(np.arctan2(math.sqrt(3) * (c[..., 1] - c[..., 2]), 2 * c[..., 0] - c[..., 1] - c[..., 2])) % 360
    return turn, (top - low) / np.maximum(top, 1e-3), top


SKIN = 0xF3C6B8


# 눈매는 princess.py의 눈꺼풀이 덮는 타원 안에 그린다.
UPPER = curve([(0.049, 1.579), (0.059, 1.598), (0.078, 1.6125), (0.100, 1.6180), (0.124, 1.6165), (0.143, 1.6085), (0.1560, 1.600)], 25)
LOWER = curve([(0.051, 1.577), (0.068, 1.5645), (0.090, 1.5580), (0.112, 1.5580), (0.133, 1.5655), (0.147, 1.580), (0.1555, 1.597)], 21)


def draw_eye(at, tone, skin):
    """눈을 새로 그린다. 뭉친 속눈썹과 거친 눈동자를 지우고 옥빛 눈동자와 눈매를 놓는다."""
    side = np.abs(at[:, 0])
    e = ((side - 0.112) / 0.100) ** 2 + ((at[:, 1] - 1.592) / 0.078) ** 2
    near = (at[:, 2] < -0.03) & (e < 1)
    x, h, was = side[near], at[near, 1], tone[near]
    was = over(was, skin[near], smooth(1.0, 0.72, e[near]))
    top, low = np.interp(x, UPPER[:, 0], UPPER[:, 1], 1.50, 1.50), np.interp(x, LOWER[:, 0], LOWER[:, 1], 1.70, 1.70)
    inside = smooth(-0.0008, 0.0008, np.minimum(top - h, h - low))
    ball_ = over(np.broadcast_to(sr(0xF2F5F6), was.shape), sr(0xC3CDD6), np.clip(((x - 0.101) / 0.060) ** 2 + ((h - 1.590) / 0.055) ** 2, 0, 1))
    ball_ = over(ball_, sr(0xE0A9A4), smooth(0.012, 0.0, np.hypot(x - 0.050, h - 1.579)))
    # 눈동자. 테두리는 짙고, 아래로 갈수록 맑으며, 가운데에서 결이 뻗는다.
    dx, dy = x - 0.1005, h - 1.5910
    r, turn = np.hypot(dx, dy) / 0.0298, np.arctan2(dy, dx) / math.tau + 0.5
    grain = 0.6 * rough(turn, 70, 61) + 0.4 * rough(turn, 170, 62)
    iris = shades_(np.clip(0.50 - dy / 0.056 + 0.10 * (grain - 0.5), 0, 1), (0x0B4C5C, 0x178A92, 0x3CCBBC, 0x9DF3DC))
    iris = iris * (0.78 + 0.40 * grain * smooth(0.30, 0.75, r))[..., None]
    iris = over(iris, sr(0x0C5561), 0.55 * smooth(0.62, 0.40, r))
    iris = over(iris, sr(0x06303C), 0.90 * smooth(0.78, 0.98, r))
    iris = over(iris, sr(0x04121A), smooth(0.42, 0.36, r))
    ball_ = over(ball_, iris, smooth(1.02, 0.96, r))
    # 윗눈꺼풀의 그늘과 눈물빛
    ball_ = ball_ * (0.50 + 0.50 * smooth(0.0, 0.021, top - h))[..., None]
    over_x = at[near, 0] - np.sign(at[near, 0]) * 0.1005
    ball_ = over(ball_, sr(0xFFFFFF), smooth(1.1, 0.85, np.hypot((over_x - 0.0085) / 0.0062, (dy - 0.0095) / 0.0072)))
    ball_ = over(ball_, sr(0xD8FFF6), 0.75 * smooth(1.1, 0.7, np.hypot((over_x + 0.0100) / 0.0034, (dy + 0.0110) / 0.0030)))
    was = over(was, ball_, inside)
    # 쌍꺼풀과 아랫눈꺼풀의 옅은 선
    far, t = stroke(x, h, UPPER + (0.002, 0.0120))
    was = over(was, sr(0x9C625F), 0.65 * smooth(0.0026, 0.0006, far) * np.sin(np.pi * t))
    far, t = stroke(x, h, LOWER)
    was = over(was, sr(0x6E3F48), 0.80 * smooth(0.0024, 0.0006, far) * smooth(0.05, 0.6, t))
    # 위쪽 눈매는 바깥으로 갈수록 굵고 끝이 들린다.
    ink = sr(0x101A2A)
    far, t = stroke(x, h, np.concatenate([UPPER, [(0.166, 1.607), (0.178, 1.617)]]))
    was = over(was, ink, smooth(0.0010, -0.0006, far - np.interp(t, (0, 0.3, 0.75, 0.92, 1), (0.0012, 0.0044, 0.0066, 0.0050, 0.0003))))
    for a, long, lean in ((0.78, 0.012, 0.75), (0.89, 0.015, 0.95)):
        root = np.array([np.interp(a, np.linspace(0, 1, 25), UPPER[:, n]) for n in range(2)])
        tip = root + long * np.array([math.sin(lean), math.cos(lean)])
        far, t = stroke(x, h, [root, (root + tip) / 2 + (0.0018, -0.0014), tip])
        was = over(was, ink, smooth(0.0008, -0.0004, far - 0.0034 * (1 - t)))
    tone = tone.copy()
    tone[near] = was
    return tone


def tint_face(at, color):
    """눈동자는 옥빛, 눈썹은 푸른빛으로. 귀걸이와 목걸이와 뭉친 속눈썹은 살빛으로 지운다."""
    x, y, z = at.T
    side = np.abs(x)
    turn, full, light = hsv(color)
    skin = sr(SKIN) * (1.0 + 0.05 * smooth(1.45, 1.75, y) - 0.02)[:, None]
    tone = color * np.array([1.0, 1.02, 1.05], np.float32)
    gold = (turn > 27) & (turn < 80) & (full > 0.25) & (light < 0.95)
    tone = over(tone, skin, 1.0 * (gold | (y < 1.395) | (y < 1.545) & (z > 0.02)))
    # 굵은 눈썹과 이마 위의 짙은 띠를 지우고 가늘고 긴 활 모양으로 다시 긋는다. 미간은 콧등에서부터 서서히 이어야 띠가 남지 않는다.
    tone = over(tone, skin, np.maximum(smooth(1.626, 1.636, y) * smooth(0.022, 0.040, side), smooth(1.560, 1.660, y)) * smooth(0.215, 0.195, side) * (z < -0.04))
    far, t = stroke(side, y, curve([(0.052, 1.6750), (0.080, 1.6885), (0.112, 1.6970), (0.145, 1.6935), (0.180, 1.6745)], 21))
    tone = over(tone, sr(0x5A8FB0), 0.85 * smooth(0.0012, -0.0012, far - np.interp(t, (0, 0.25, 0.6, 1), (0.0030, 0.0058, 0.0044, 0.0005))) * (z < -0.04))
    tone = draw_eye(at, tone, skin)
    # 눈두덩의 옅은 화장과 볼의 홍조
    lid = np.exp(-(((side - 0.122) / 0.042) ** 2 + ((y - 1.643) / 0.011) ** 2)) * (z < -0.03)
    tone = over(tone, sr(0xDD9C98), 0.22 * lid)
    return over(tone, sr(0xF08F88), 0.30 * np.exp(-(((side - 0.118) / 0.042) ** 2 + ((y - 1.512) / 0.022) ** 2)) * (z < -0.05))


def tint_arms(at, color):
    """장갑은 손목으로 갈수록 하늘빛이 되고, 보라와 금빛 띠는 옥빛이 된다."""
    side = np.abs(at[:, 0])
    turn, full, light = hsv(color)
    # 붉은 그늘이 얼룩으로 남지 않게 팔찌까지는 빛깔을 가리지 않고 천으로 칠한다.
    glove = (side < 1.176) | (side < 1.20) & ~((turn < 32) | (turn > 335))
    grey = np.clip(light * 1.12, 0, 1)[:, None]
    cloth = grey * over(np.tile(sr(0xFAFDFF), (len(at), 1)), sr(0x8FD6F4), smooth(0.62, 1.2, side))
    tone = np.where(glove[:, None], cloth, color * np.array([1.0, 1.02, 1.05], np.float32))
    band = (turn > 225) & (turn < 330) & (full > 0.22) | (turn > 30) & (turn < 75) & (full > 0.3)
    return np.where(band[:, None], np.clip(light * 1.3, 0, 1)[:, None] * sr(0x57CFCB), tone)


def only(o, keep):
    """keep인 정점만 남긴다."""
    import bmesh
    m = bmesh.new()
    m.from_mesh(o.data)
    m.verts.ensure_lookup_table()
    bmesh.ops.delete(m, geom=[m.verts[int(i)] for i in np.nonzero(~keep)[0]], context="VERTS")
    m.to_mesh(o.data)
    m.free()


# 얼굴 그림에서 비어 있는 네모. (가로, 세로, 너비, 높이)다.
SPARE = 0.262, 0.152, 0.136, 0.082


def even_lids(o):
    """뭉친 속눈썹 덩어리를 둘레의 살갗에 맞춰 눌러 편다. 속눈썹은 그림으로 다시 긋는다."""
    p, corner, loops = points(o), np.empty(len(o.data.loops) * 3, np.float32), np.empty(len(o.data.loops), np.int32)
    o.data.corner_normals.foreach_get("vector", corner)
    o.data.loops.foreach_get("vertex_index", loops)
    out = np.zeros((len(p), 3))
    np.add.at(out, loops, corner.reshape(-1, 3))
    out = unit(out)
    for s in (1, -1):
        x, y, z = p[:, 0] * s, p[:, 1], p[:, 2]
        terms = lambda x, y: np.stack([(x - 0.11) ** i * (y - 1.6) ** j for i in range(4) for j in range(4 - i)], 1)
        near = (z < -0.02) & (x > 0.03) & (x < 0.215) & (y > 1.50) & (y < 1.73)
        lump = near & (y > 1.612) & (y < 1.668) & (x > 0.07) | near & (x > 0.150) & (y > 1.55) & (y < 1.668)
        fit = np.linalg.lstsq(terms(x, y)[near & ~lump], z[near & ~lump], rcond=None)[0]
        e = 1e-3
        flat = lambda x, y: terms(x, y) @ fit
        # 고른 자리와는 서서히 이어진다.
        how = (smooth(1.608, 1.622, y) * smooth(1.672, 1.660, y) * smooth(0.06, 0.08, x) + smooth(0.146, 0.156, x) * smooth(1.545, 1.555, y) * smooth(1.672, 1.660, y)).clip(0, 1) * smooth(0.215, 0.200, x) * (z < -0.02)
        p[:, 2] = z + (flat(x, y) - z) * how
        lean = unit(np.stack([-(flat(x + e, y) - flat(x - e, y)) / (2 * e) * -s, np.ones(len(x)), (flat(x, y + e) - flat(x, y - e)) / (2 * e)], 1))
        out = unit(out + (lean - out) * how[:, None])
    # 지운 눈썹과 속눈썹의 울퉁불퉁한 결이 그늘로 남지 않게 눈 둘레의 법선을 둘레와 고른다.
    near = np.nonzero((p[:, 2] < -0.02) & (np.abs(p[:, 0]) > 0.02) & (p[:, 1] > 1.52) & (p[:, 1] < 1.78))[0]
    close = np.exp(-(np.linalg.norm(p[near][:, None] - p[near][None], axis=2) / 0.032) ** 2) * (out[near] @ out[near].T > 0.3)
    how = smooth(0.02, 0.05, np.abs(p[near, 0])) * smooth(1.52, 1.545, p[near, 1]) * smooth(1.78, 1.74, p[near, 1])
    out[near] = unit(out[near] * (1 - how)[:, None] + unit(close @ out[near]) * how[:, None])
    o.data.vertices.foreach_set("co", np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1).ravel())
    o.data.attributes.new("out", "FLOAT_VECTOR", "POINT").data.foreach_set("vector", out.astype(np.float32).ravel())
    o.data.update()
    # 눌려 뒤집힌 겹은 버린다. 그 앞뒤의 겹이 자리를 덮는다.
    import bmesh
    m = bmesh.new()
    m.from_mesh(o.data)
    near = lambda c: c.y > 0.03 and 0.07 < abs(c.x) < 0.205 and (1.62 < c.z < 1.665 or abs(c.x) > 0.155 and 1.55 < c.z < 1.665)
    bmesh.ops.delete(m, geom=[f for f in m.faces if near(f.calc_center_median()) and f.normal.y < 0.15], context="FACES")
    # 겹친 덩어리는 그림도 뒤엉켜 있으므로, 비어 있는 자리에 살빛을 칠하고 자리대로 다시 편다. 두 눈이 함께 쓴다.
    uv = m.loops.layers.uv.active
    for f in m.faces:
        if near(f.calc_center_median()):
            for one in f.loops:
                one[uv].uv = SPARE[0] + (abs(one.vert.co.x) - 0.055) / 0.170 * SPARE[2], SPARE[1] + (one.vert.co.z - 1.545) / 0.130 * SPARE[3]
    m.to_mesh(o.data)
    m.free()
    image = next(n.image for n in o.data.materials[0].node_tree.nodes if n.type == "TEX_IMAGE" and n.image)
    sheet = np.empty(image.size[0] ** 2 * 4, np.float32)
    image.pixels.foreach_get(sheet)
    sheet = sheet.reshape(image.size[0], -1, 4)
    a, b, c, d = (int(round(q * image.size[0])) for q in SPARE)
    sheet[b - 4:b + d + 4, a - 4:a + c + 4, :3] = sr(SKIN)
    image.pixels.foreach_set(sheet.ravel())
    o.data.normals_split_custom_set_from_vertices([a.vector for a in o.data.attributes["out"].data])
    o.data.attributes.remove(o.data.attributes["out"])


def hang(o, rig):
    """공주의 뼈대에서 팔랑의 뼈대로 옮긴다. 이름이 같은 뼈는 자리도 같다."""
    o.parent = rig
    o.modifiers["Skeleton"].object = rig
    for group in [g for g in o.vertex_groups if g.name not in BONES]:
        o.vertex_groups.remove(group)


out, = sys.argv[sys.argv.index("--") + 1:]
base = princess()
girl, arms = base["AriFace"], base["AriBody"]
for name in ("AriHair", "Skeleton"):
    bpy.data.objects.remove(base[name])
rig = skeleton(BONES)
p = points(girl)
only(girl, p[:, 1] > 1.27)
p = points(girl)
# 귀걸이는 턱선 안으로 밀어 넣는다.
drop = (p[:, 1] < 1.535) & (p[:, 2] > 0.03)
p[drop, 0] = np.clip(p[drop, 0], -0.150, 0.150)
girl.data.vertices.foreach_set("co", np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1).ravel())
girl.data.update()
p = points(arms)
# 위팔은 소매가 대신한다.
only(arms, (p[:, 1] > 1.0) & (np.abs(p[:, 0]) > 0.575))
even_lids(girl)
dye(girl, tint_face)
dye(arms, tint_arms)
hang(girl, rig)
hang(arms, rig)
cloth, locks, gems = Weave(), Weave(), Weave()
capelet(cloth)
collar(cloth, gems)
bodice(cloth, gems)
sleeves(cloth, gems)
skirt(cloth)
ribbons(cloth)
for s, end in ((1, "R"), (-1, "L")):
    wing(cloth, s, end)
wind(cloth)
hair(locks)
diamond(locks)
charm(gems)
dim, weave = nook((cloth, locks, gems), (girl, arms)), weave_print()
cloth.done("Palang", rig, weave, dim)
locks.done("PalangHair", rig, weave, dim)
gems.done("PalangGold", rig, None, dim)
join("PalangFace", visage(girl, rig, (0xCF9C93, 0xDFA99F, 0xEFBEB2, 0xF1C2B6, 0xF1C3B7, 0xE6B0A6, 0x141E2E, 0x101A2A), np.linspace(0, 1, 9)), rig)
join("PalangArms", [arms], rig)
export_dressed(out)
