"""불꽃 시계 째깍. 핀스트라이프 외투를 입은 영국 신사이고, 회중시계 머리에 머리카락처럼 불이 탄다. 바닥은 -1.4다.

Blender MCP의 execute_blender_code로 돌리거나 다음처럼 뽑는다:
blender --background --factory-startup --python-exit-code 1 --python game/assets/jekkak.py -- game/assets/jekkak.glb

옷은 단면을 이은 면이고, 원단의 무늬는 여기서 그려 입힌다. 줄무늬가 자락과 소매 끝에서 불씨로 바뀌는 것은 따로 뽑아(`JekkakEmber`) 게임이 빛나게 그린다.
머리의 불은 게임이 `Fire` 뼈에 붙인다. 좌표는 게임의 것(y 위, -z 앞)으로 적는다.
"""

import math
import random
import sys

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

random.seed(7)
HEAD, DIAL, FRONT = np.array([0, 1.5, 0.0]), 0.455, -0.205
# 관절. inessato93의 Long-Haired Princess(CC BY 4.0, CREDITS.md)에서 잰 비율을 바닥(-1.4)과 목(0.86) 사이에 맞추고, 어깨만 신사답게 넓혔다.
SHOULDER, HIP, KNEE, ANKLE = 0.64, 0.01, -0.667, -1.225
ARM, ELBOW, WRIST = 0.355, 0.745, 1.135
GRIP = (1.335, SHOULDER - 0.02, 0.0)
# 안경알의 자리와 반지름
LENS, WIDE_LENS, HIGH_LENS = (0.205, -0.062), 0.152, 0.108

BONES = {
    "Hips": (None, (0, 0.04, 0)), "Spine": ("Hips", (0, 0.20, 0)), "Chest": ("Spine", (0, 0.40, 0)), "Key": ("Chest", (0, 0.47, 0.24)),
    "Head": ("Chest", (0, 0.86, 0)), "Long": ("Head", (0, 1.5, FRONT)), "Short": ("Head", (0, 1.5, FRONT)), "Fire": ("Head", tuple(HEAD)),
    "Tie": ("Chest", (0, 0.66, -0.20)), "CoatB": ("Hips", (0, -0.04, 0.22)),
}
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {
        # 팔이 도는 만큼의 절반만 돈다. 어깨의 천이 한데 접히지 않게 나눠 받는다.
        "Cap" + end: ("Chest", (s * ARM, SHOULDER, 0)),
        "Arm" + end: ("Chest", (s * ARM, SHOULDER, 0)), "Fore" + end: ("Arm" + end, (s * ELBOW, SHOULDER, 0)), "Hand" + end: ("Fore" + end, (s * WRIST, SHOULDER, 0)),
        # 발은 디딘 자리에 남고, 게임이 골반과 발 사이에서 무릎을 굽힌다.
        "Thigh" + end: ("Hips", (s * 0.135, HIP, 0)), "Shin" + end: ("Thigh" + end, (s * 0.15, KNEE, 0)), "Foot" + end: ("Hips", (s * 0.17, ANKLE, 0)),
        "Coat" + end: ("Hips", (s * 0.28, -0.04, 0)),
        "Eye" + end: ("Head", (s * LENS[0], 1.5 + LENS[1], FRONT)),
    }
BONES["Staff"] = ("HandR", GRIP)


def rgb(c):
    """sRGB 16진수를 선형 색으로."""
    c = np.array([c >> 16, c >> 8 & 255, c & 255]) / 255
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def smooth(a, b, x):
    t = np.clip((np.asarray(x, float) - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def curve(x, xs, ys):
    """점들을 지나는 매끄러운 곡선. xs는 커지는 차례다."""
    xs, ys = np.array(xs, float), np.array(ys, float)
    m = np.gradient(ys, xs)
    x = np.clip(x, xs[0], xs[-1])
    i = np.clip(np.searchsorted(xs, x, side="right") - 1, 0, len(xs) - 2)
    h = xs[i + 1] - xs[i]
    t = (x - xs[i]) / h
    return (2 * t**3 - 3 * t**2 + 1) * ys[i] + (t**3 - 2 * t**2 + t) * h * m[i] + (3 * t**2 - 2 * t**3) * ys[i + 1] + (t**3 - t**2) * h * m[i + 1]


# ---- 원단 ----

def cloth(name, paint):
    """1미터짜리 원단 한 장(1024픽셀). paint(가로, 세로)는 미터를 받아 sRGB 색을 준다."""
    side = 1024
    v, u = np.mgrid[0:side, 0:side] / side
    color = np.clip(paint(u, v), 0, 1)
    image = bpy.data.images.new(name, side, side)
    image.pixels.foreach_set(np.concatenate([color, np.ones((side, side, 1))], 2).astype(np.float32).ravel())
    image.file_format = "JPEG"
    image.pack()
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    tree = material.node_tree
    shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
    picture = tree.nodes.new("ShaderNodeTexImage")
    picture.image = image
    tree.links.new(picture.outputs[0], shader.inputs["Base Color"])
    return material


def weave(u, v):
    """헤링본. 줄마다 결의 기울기가 뒤집힌다."""
    column = np.floor(u * 64)
    slant = np.where(column % 2 == 0, 1, -1)
    return 0.5 + 0.5 * np.sign(np.sin((v * 128 + slant * u * 128) * math.tau))


def pinstripe(u, v):
    base = np.array([0.150, 0.160, 0.205]) * (0.88 + 0.24 * weave(u, v))[..., None]
    near = np.abs((u * 16) % 1 - 0.5) / 16
    chalk = smooth(0.0032, 0.0014, near) * (0.75 + 0.25 * np.sin(v * 128 * math.tau))
    return base + chalk[..., None] * np.array([0.50, 0.44, 0.38])


def glen(u, v):
    """글렌체크. 가는 격자와 굵은 격자가 번갈아 놓이고 불빛 줄이 지난다."""
    a, b = (u * 8) % 1, (v * 8) % 1
    fine = lambda t, n: (np.sin(t * n * math.tau) > 0).astype(float)
    x = np.where(a < 0.5, fine(a, 16), fine(a, 8))
    y = np.where(b < 0.5, fine(b, 16), fine(b, 8))
    twill = np.sin((u + v) * 256 * math.tau) > 0
    mark = np.where(twill, x, y)
    color = np.array([0.34, 0.075, 0.085]) * (1 - mark[..., None]) + np.array([0.56, 0.20, 0.17]) * mark[..., None]
    line = np.maximum(smooth(0.030, 0.015, np.abs(a - 0.25)), smooth(0.030, 0.015, np.abs(b - 0.25)))
    return color * (1 - line[..., None] * 0.75) + np.array([0.95, 0.55, 0.22]) * line[..., None] * 0.75


# ---- 면 ----

class Mesh:
    """부품 하나. 면을 더하고 뼈와 색을 매긴다."""

    def __init__(self, name, cloths=()):
        self.name, self.cloths = name, list(cloths)
        self.at, self.uv, self.color, self.faces, self.kind, self.hold = [], [], [], [], [], []
        # 조각마다 첫 면의 번호
        self.starts = []

    def grid(self, points, color=0xFFFFFF, cloth=None, uv=None, bone="Chest", close=False, flip=False, way=0):
        """points[행][열]의 점을 잇는다. bone은 이름이거나, 점들을 받아 {뼈: 무게}를 주는 함수다. 색은 하나이거나 점마다의 선형 색이다. way는 면이 몸의 축에서 바깥(1)이나 안(-1)을 보게 하고, 0이면 트인 쪽을 스스로 찾는다."""
        points = np.asarray(points, float)
        rows, cols = points.shape[:2]
        self.starts.append((len(self.faces), way))
        flat = points.reshape(-1, 3)
        base = len(self.at)
        self.at += list(flat)
        self.uv += list(np.zeros((len(flat), 2)) if uv is None else np.asarray(uv, float).reshape(-1, 2))
        tone = np.broadcast_to(rgb(color), (len(flat), 3)) if isinstance(color, int) else np.asarray(color, float).reshape(-1, 3)
        self.color += list(tone)
        hold = {bone: np.ones(len(flat))} if isinstance(bone, str) else bone(flat)
        self.hold += [{k: float(w[i]) for k, w in hold.items() if w[i] > 0.01} for i in range(len(flat))]
        for r in range(rows - 1):
            for c in range(cols if close else cols - 1):
                d = (c + 1) % cols
                quad = [base + r * cols + c, base + r * cols + d, base + (r + 1) * cols + d, base + (r + 1) * cols + c]
                self.faces.append(quad[::-1] if flip else quad)
                self.kind.append(0 if cloth is None else 1 + self.cloths.index(cloth))

    def face_out(self):
        """조각마다 더 트인 쪽이 바깥이 되게 면을 돌린다. 게임은 뒤를 보는 면을 뿌옇게 그린다."""
        tree = BVHTree.FromPolygons([tuple(p) for p in self.at], self.faces)
        at = np.array(self.at)
        for (a, sure), (b, _) in zip(self.starts, self.starts[1:] + [(len(self.faces), 0)]):
            score = 0.0
            for face in self.faces[a:b:max((b - a) // 60, 1)]:
                p = at[face]
                n = np.cross(p[2] - p[0], p[3 % len(p)] - p[1])
                size = np.linalg.norm(n)
                if size < 1e-9:
                    continue
                n /= size
                if sure:
                    score += sure * (n @ (p.mean(0) * [1, 0, 1]))
                    continue
                for way in (1, -1):
                    hit = tree.ray_cast(Vector(p.mean(0) + n * way * 1e-3), Vector(n * way), 1.0)
                    score += way * (1.0 if hit[3] is None else hit[3])
            if score < 0:
                self.faces[a:b] = [face[::-1] for face in self.faces[a:b]]

    def thing(self, bones=True, sharp=50):
        mesh = bpy.data.meshes.new(self.name)
        at = np.array(self.at)
        mesh.from_pydata([(x, -z, y) for x, y, z in at], [], self.faces)
        plain = bpy.data.materials.get("Plain") or bpy.data.materials.new("Plain")
        plain.use_nodes = True
        next(n for n in plain.node_tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"].default_value = (1, 1, 1, 1)
        for one in [plain, *self.cloths]:
            mesh.materials.append(one)
        mesh.polygons.foreach_set("material_index", self.kind)
        layer = mesh.uv_layers.new(name="UV")
        loops = np.empty(len(mesh.loops), int)
        mesh.loops.foreach_get("vertex_index", loops)
        layer.data.foreach_set("uv", np.array(self.uv)[loops].astype(np.float32).ravel())
        paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
        paint.data.foreach_set("color", np.concatenate([np.array(self.color), np.ones((len(at), 1))], 1).astype(np.float32).ravel())
        mesh.color_attributes.active_color = paint
        thing = bpy.data.objects.new(self.name, mesh)
        bpy.context.collection.objects.link(thing)
        if bones:
            for bone in BONES:
                thing.vertex_groups.new(name=bone)
            for i, hold in enumerate(self.hold):
                total = sum(hold.values())
                for bone, w in hold.items():
                    thing.vertex_groups[bone].add([i], w / total, "REPLACE")
        mesh.shade_smooth()
        mesh.set_sharp_from_angle(angle=math.radians(sharp))
        return thing


def tube(mesh, path, radii, color=0xFFFFFF, count=20, squash=(1, 1), up=(0, 1, 0), caps=True, **how):
    """path를 따라가는 관. 끝은 둥글게 막는다."""
    path = np.array(path, float)
    radii = np.array(radii, float)
    ways = np.gradient(path, axis=0)
    ways /= np.linalg.norm(ways, axis=1, keepdims=True)
    if caps:
        turns = np.linspace(0, math.pi / 2, 5)[:-1]
        head = [(path[0] - ways[0] * radii[0] * math.cos(t), radii[0] * max(math.sin(t), 0.02), ways[0]) for t in turns]
        tail = [(path[-1] + ways[-1] * radii[-1] * math.cos(t), radii[-1] * max(math.sin(t), 0.02), ways[-1]) for t in turns[::-1]]
        rings = head + list(zip(path, radii, ways)) + tail
    else:
        rings = list(zip(path, radii, ways))
    a = np.linspace(0, math.tau, count + 1)
    out = []
    for at, r, way in rings:
        side = np.cross(up, way)
        side /= np.linalg.norm(side)
        top = np.cross(way, side)
        out.append([at + r * (squash[0] * math.cos(t) * side + squash[1] * math.sin(t) * top) for t in a])
    mesh.grid(out, color, flip=True, **how)


def turned(mesh, profile, at, color, count=48, axis="z", bump=None, **how):
    """축을 도는 면. profile은 (반지름, 축을 따른 자리)이고 색은 점마다 줄 수 있다."""
    a = np.linspace(0, math.tau, count + 1)
    out, tones = [], []
    for i, (r, h) in enumerate(profile):
        row = []
        for t in a:
            q = r * (1 + (bump(i, t) if bump else 0))
            x, y = q * math.cos(t), q * math.sin(t)
            row.append(np.array([x, y, h] if axis == "z" else [x, h, -y]) + at)
            tones.append(rgb(color[i] if isinstance(color, list) else color))
        out.append(row)
    mesh.grid(out, np.array(tones), **how)


def slab(mesh, outline, z, thick, color, back=False, **how):
    """앞(-z)을 보는 도톰한 판. outline은 띠의 (왼쪽, 오른쪽) 짝이다. 가운데가 솟는다."""
    rows = []
    for (ax, ay), (bx, by) in outline:
        mx, my = (ax + bx) / 2, (ay + by) / 2
        rows.append([(ax, ay, z + thick * 0.4), (ax, ay, z), (mx, my, z - thick), (bx, by, z), (bx, by, z + thick * 0.4)])
    mesh.grid(rows, color, **how)


# ---- 몸의 단면 ----

LEVELS = [-1.10, -0.95, -0.60, -0.30, -0.10, 0.08, 0.30, 0.50, 0.62, 0.70, 0.76, 0.82]
# 옷본의 높이(LEVELS)가 몸에서 놓이는 높이. 허리와 골반이 관절에 맞는다.
PLACES = [-0.85, -0.71, -0.42, -0.17, 0.03, 0.22, 0.42, 0.58, 0.68, 0.745, 0.785, 0.83]
WIDE = [0.47, 0.435, 0.375, 0.330, 0.295, 0.262, 0.330, 0.400, 0.425, 0.37, 0.26, 0.16]
FORE = [0.36, 0.330, 0.280, 0.248, 0.222, 0.198, 0.232, 0.248, 0.228, 0.20, 0.165, 0.135]
BACK = [0.44, 0.400, 0.330, 0.280, 0.238, 0.188, 0.222, 0.245, 0.235, 0.215, 0.185, 0.15]


def up(y):
    """옷본의 높이를 몸의 높이로."""
    y = np.asarray(y, float)
    return np.where(y > LEVELS[-1], y + PLACES[-1] - LEVELS[-1], curve(y, LEVELS, PLACES))


def torso(turn, y, out=0.0, scale=1.0):
    """몸통의 한 점. turn은 앞에서 +x쪽으로 돈 각도, y는 옷본의 높이, out은 바깥으로 띄운 거리."""
    turn, y = np.broadcast_arrays(np.asarray(turn, float), np.asarray(y, float))
    n = 2 / 2.35
    s, c = np.sin(turn), np.cos(turn)
    a = curve(y, LEVELS, WIDE) * scale + out
    d = np.where(c > 0, curve(y, LEVELS, FORE), curve(y, LEVELS, BACK)) * scale + out
    return np.stack([a * np.sign(s) * np.abs(s) ** n, up(y), -d * np.sign(c) * np.abs(c) ** n], -1)


def body_hold(p):
    y = p[:, 1]
    chest, up = smooth(0.26, 0.48, y), smooth(0.02, 0.24, y)
    return {"Hips": 1 - up, "Spine": up * (1 - chest), "Chest": chest}


def coat_hold(p):
    """허리 아래는 앞에서 잰 각도로 옆과 뒤의 자락을 나눠 따른다."""
    hold = body_hold(p)
    x, y, z = p.T
    low = smooth(-0.03, -0.42, y)
    turn = np.abs(np.arctan2(x, -z))
    back = smooth(1.75, 2.75, turn)
    hold["Hips"] = hold["Hips"] * (1 - low)
    for s, end in ((1, "R"), (-1, "L")):
        # 앞자락은 허벅지를 타고 넘는다.
        side, lap = (1 - back) * (x * s > 0), 0.8 * smooth(1.9, 0.9, turn) * smooth(0.06, -0.16, y) * (x * s > 0)
        hold["Coat" + end] = low * side
        hold = {bone: w * (1 - lap) for bone, w in hold.items()}
        hold["Thigh" + end] = lap
    hold["CoatB"] = low * back
    return hold


def opening(y):
    """외투 앞섶이 벌어진 반폭(m). 단추 자리에서 만나고 위로는 깃, 아래로는 앞자락이 열린다."""
    top = 0.150 * smooth(0.08, 0.60, y) ** 0.8 + 0.02 * smooth(0.6, 0.8, y)
    down = 0.36 * smooth(-0.10, -1.05, y) ** 1.15
    return np.where(y > 0.0, top, down)


def edge(y, scale=1.0, more=0.0):
    """앞섶이 시작하는 각도."""
    a = curve(np.asarray(y, float), LEVELS, WIDE) * scale
    return np.arcsin(np.clip((opening(y) + more) / a, 0, 0.98) ** (2.35 / 2))


def hem(turn):
    """타서 불꽃 모양으로 파인 밑단."""
    t = np.asarray(turn, float)
    lick = np.abs(np.sin(t * 5.5 + 0.6 * np.sin(t * 2.0))) ** 0.7
    return -0.80 - 0.10 * smooth(0.5, 2.4, np.abs(t)) - 0.13 * lick - 0.04 * np.sin(t * 13 + 1)


def coat(m, wool):
    lining = 0x7A1A1C
    for s in (1, -1):
        for out, tone, cloth, inside in ((0.0, None, wool, False), (-0.022, lining, None, True)):
            points, uv, tones = [], [], []
            # 소매를 단 솔기가 우툴두툴하지 않게 겉감은 촘촘하다.
            rows, cols = (46, 45) if inside else (92, 78)
            for i in range(rows):
                u = i / (rows - 1)
                for j in range(cols):
                    f = j / (cols - 1)
                    # 밑단은 각도마다 높이가 다르다.
                    t = 0.02 + f * (math.pi - 0.02)
                    y = 0.80 * (1 - u) + float(hem(t)) * u
                    t = float(edge(y)) + f * (math.pi - float(edge(y)))
                    fold = 0.022 * math.cos(t * 9) * float(smooth(-0.25, -0.85, y)) * float(smooth(0.3, 1.2, t))
                    p = torso(t * s, y, out + fold)
                    # 소매 밑에 깔리는 데는 안으로 물려 소매를 뚫고 나오지 않게 한다.
                    sunk = 0.06 * float(smooth(0.98, 0.7, math.hypot(p[2] / HOLE[2], (y - HOLE[0]) / HOLE[1]))) * (abs(p[0]) > 0.20)
                    p = p - np.array([s, 0.6, 0]) * sunk
                    # 뒤트임
                    if t > math.pi - 0.02 and y < -0.35:
                        p[0] += s * 0.05 * float(smooth(-0.35, -0.9, y))
                    points.append(p)
                    uv.append((s * t * 0.40 + 0.5, y))
                    burnt = float(smooth(0.16, 0.0, y - float(hem(t))))
                    tones.append(rgb(tone) if tone else np.ones(3) * (1 - 0.80 * burnt) * [1, 1 - 0.1 * burnt, 1 - 0.15 * burnt])
            m.grid(np.array(points).reshape(rows, cols, 3), np.array(tones), cloth=cloth, uv=uv, bone=coat_hold, way=-1 if inside else 1)

    # 두 줄 단추의 겹친 앞판
    ys = np.linspace(0.13, -0.17, 14)
    lap = lambda y: np.linspace(-0.04, 0.44 * float(smooth(-0.20, -0.09, y)) * float(smooth(0.30, 0.02, y) * 0.3 + 0.7) - 0.03, 9)
    m.grid([[torso(t, y, 0.016) for t in lap(y)] for y in ys], cloth=wool, uv=[(t * 0.40 + 0.5, y) for y in ys for t in lap(y)], bone=coat_hold)
    for x in (-0.092, 0.092):
        for y in (0.105, 0.0, -0.095):
            p = torso(math.asin((abs(x) / 0.276) ** 1.175) * math.copysign(1, x), y, 0.018)
            turned(m, [(0.027, 0.0), (0.027, -0.010), (0.020, -0.016), (0.0, -0.012)], p, [0x7E5518, 0xD69A3C, 0xF0C060, 0x9A6A24], count=16, bone=coat_hold, flip=True)

    # 끝이 솟은 넓은 깃. 앞섶을 따라 접힌다.
    for s in (1, -1):
        ys = np.concatenate([np.linspace(0.06, 0.50, 16), np.linspace(0.505, 0.57, 6), np.linspace(0.575, 0.78, 8)])
        width = np.where(ys < 0.503, 0.02 + 0.100 * smooth(0.04, 0.48, ys), np.where(ys < 0.572, 0.134 - 0.045 * (ys - 0.505) / 0.065, 0.078 - 0.026 * smooth(0.6, 0.78, ys)))
        lift = np.where(ys < 0.572, 0.0, -0.006)
        points, uv = [], []
        for y, w, l in zip(ys, width, lift):
            a = float(edge(y))
            b = float(edge(y, more=w))
            for k, f in enumerate(np.linspace(0, 1, 7)):
                t = a + (b - a) * f
                # 깃의 끝은 위로 치솟는다.
                rise = 0.075 * f**3 * float(smooth(0.36, 0.50, y)) * (y < 0.572)
                points.append(torso(t * s, y + rise, 0.014 + 0.020 * math.sin(math.pi * min(f * 0.9 + 0.1, 1)) + l))
                uv.append((0.5 + f * 0.1, y))
        shape = np.array(points).reshape(len(ys), 7, 3)
        m.grid(shape, 0x1C1D27, bone=coat_hold, flip=s < 0)
        # 깃의 가장자리를 두르는 가는 구리빛 선
        rim = shape[:, -1] + [0, 0, -0.004]
        for part in (slice(0, 20), slice(22, None)):
            tube(m, rim[part], [0.0055] * len(rim[part]), 0xC2703A, count=6, bone=coat_hold)
    # 뒷목의 깃
    a = np.linspace(0.62, math.tau - 0.62, 30)
    neck = lambda r, y: [(math.sin(t) * r * 1.10, float(up(y)) - 0.05 * max(math.cos(t), 0), -math.cos(t) * r) for t in a]
    m.grid([neck(0.242, 0.715), neck(0.236, 0.742), neck(0.215, 0.855), neck(0.198, 0.850), neck(0.190, 0.780)], 0x1C1D27, bone="Chest")
    # 불꽃 모양으로 접은 포켓치프
    for dx, dy, h, tone in ((-0.030, 0.0, 0.095, 0xE8702A), (0.022, 0.0, 0.085, 0xD8461E), (-0.004, -0.004, 0.125, 0xFFB648)):
        base = np.array([-0.265 + dx, float(up(0.385)) + dy])
        lean = 0.018
        outline = [((base[0] - w + lean * u * u * 2, base[1] + h * u), (base[0] + w + lean * u * u * 2, base[1] + h * u)) for u, w in ((0, 0.022), (0.3, 0.028), (0.6, 0.020), (0.85, 0.009), (1, 0.001))]
        z = float(torso(-0.74, 0.42)[2]) - 0.016 - (0.008 if tone == 0xFFB648 else 0)
        slab(m, outline, z, 0.010, tone, bone="Chest", flip=False)
    ys = [0.378, 0.396]
    m.grid([[torso(t, y, 0.010) for t in np.linspace(-1.02, -0.58, 8)] for y in ys], 0x1C1D27, bone="Chest")


def under(m, check, wool):
    """셔츠와 조끼, 넥타이."""
    a = np.linspace(-math.pi, math.pi, 49)
    ys = np.linspace(0.82, 0.2, 12)
    m.grid([[torso(t, y, -0.045) for t in a] for y in ys], 0xF1EBE2, bone=body_hold, way=1)
    # 조끼. 앞이 깊게 파이고 밑이 뾰족하다.
    rows = []
    uv = []
    for f in np.linspace(0, 1, 18):
        for t in a:
            top = 0.30 + 0.42 * float(smooth(0.0, 0.42, abs(t)))
            low = -0.20 - 0.09 * float(smooth(0.28, 0.0, abs(abs(t) - 0.22)))
            y = top * (1 - f) + low * f
            rows.append(torso(t, y, -0.030))
            uv.append((t * 0.36 + 0.5, y))
    m.grid(np.array(rows).reshape(18, 49, 3), cloth=check, uv=uv, bone=body_hold, way=1)
    for y in (0.24, 0.16, 0.08, 0.0, -0.08):
        turned(m, [(0.014, 0.0), (0.014, -0.008), (0.0, -0.011)], torso(0.0, y, -0.030), 0xD69A3C, count=12, bone=body_hold, flip=True)
    # 넥타이. 매듭 아래로 도톰하게 솟았다가 조끼 속으로 들어간다.
    z = lambda y: float(torso(0.0, y, -0.045)[2]) - 0.012
    for shape, thick in (([(0.80, 0.046), (0.775, 0.050), (0.735, 0.036), (0.715, 0.026)], 0.030), ([(0.720, 0.026), (0.66, 0.040), (0.55, 0.054), (0.42, 0.064), (0.27, 0.070)], 0.020)):
        points, tones = [], []
        ys = np.linspace(shape[0][0], shape[-1][0], 40)
        ws = curve(ys, [y for y, _ in shape[::-1]], [w for _, w in shape[::-1]])
        for y, w in zip(ys, ws):
            for f in np.linspace(-1, 1, 11):
                points.append((f * w * 0.92, float(up(y)), z(y) - thick * (1 - f * f) - 0.004))
                band = ((y + f * w * 0.9) * 13) % 1
                tones.append(rgb(0xF08A32 if band < 0.16 else 0x6E1618 if band < 0.30 else 0x1B1A22))
        m.grid(np.array(points).reshape(40, 11, 3), np.array(tones), bone=lambda p: {"Tie": smooth(0.74, 0.66, p[:, 1]), "Chest": 1 - smooth(0.74, 0.66, p[:, 1])})
    # 접힌 셔츠 깃과 시계를 받치는 목
    b = np.linspace(0.16, math.tau - 0.16, 40)
    ring = lambda r, y, drop=0.0: [(math.sin(t) * r, y - drop * max(math.cos(t), 0) ** 6, -math.cos(t) * r * 0.95) for t in b]
    m.grid([ring(0.150, 0.90), ring(0.166, 0.905), ring(0.205, 0.835, 0.07), ring(0.198, 0.825, 0.07)], 0xF7F2EA, bone="Chest", flip=False)
    turned(m, [(0.140, 0.70), (0.135, 0.84), (0.120, 0.90), (0.125, 0.94), (0.175, 1.00)], np.zeros(3), [0xF1EBE2, 0xF1EBE2, 0x2A2A33, 0xA87430, 0x2A2A33], axis="y", bone=lambda p: {"Head": smooth(0.84, 0.92, p[:, 1]), "Chest": 1 - smooth(0.84, 0.92, p[:, 1])}, flip=False)
    # 조끼 주머니로 늘어진 시곗줄
    line = [torso(t, 0.045 - 0.07 * math.sin(math.pi * f), -0.018) for f, t in ((f, 0.02 + 0.40 * f) for f in np.linspace(0, 1, 14))]
    tube(m, line, [0.007] * 14, 0xE8B45A, count=6, bone=body_hold)


def legs(m, wool):
    a = np.linspace(-math.pi, math.pi, 41)
    m.grid([[torso(t, y, -0.045) for t in a] for y in np.linspace(0.04, -0.30, 6)] + [[torso(t, -0.30, -0.045) * [f, 1, f] - [0, g, 0] for t in a] for f, g in ((0.9, 0.05), (0.5, 0.09), (0.05, 0.10))], cloth=wool, uv=[(t * 0.36, y) for y in np.linspace(0, 0.4, 9) for t in a], bone=body_hold, way=1)
    for s, end in ((1, "R"), (-1, "L")):
        def hold(p, end=end):
            y = p[:, 1]
            hip, knee, cuff = smooth(0.06, -0.16, y), smooth(KNEE + 0.12, KNEE - 0.12, y), 0.5 * smooth(-1.16, -1.29, y)
            return {"Hips": 1 - hip, "Thigh" + end: hip * (1 - knee), "Shin" + end: knee * (1 - cuff), "Foot" + end: cuff}

        ys = np.linspace(-0.02, -1.285, 44)
        points, uv = [], []
        for y in ys:
            r = float(curve(-y, [0.02, 0.20, 0.42, 0.667, 1.0, 1.29], [0.118, 0.130, 0.140, 0.116, 0.106, 0.122]))
            cx = s * float(curve(-y, [0.02, 0.667, 1.29], [0.142, 0.152, 0.175]))
            for t in np.linspace(0, math.tau, 29):
                # 앞뒤로 줄을 세워 다렸다.
                crease = 0.014 * max(math.cos(t), 0) ** 12 + 0.010 * max(-math.cos(t), 0) ** 12
                sag = 0.010 * math.sin((y + 1.29) * 34 + 1.4 * math.cos(t)) * float(smooth(-1.0, -1.25, y))
                q = r + crease + sag
                points.append((cx + q * math.sin(t), y - (0.03 * math.cos(t) if y < -1.27 else 0), 0.01 - q * 1.08 * math.cos(t)))
                uv.append((t * 0.15, y))
        m.grid(np.array(points).reshape(44, 29, 3), cloth=wool, uv=uv, bone=hold)
        # 앞코에 가로줄이 있는 옥스퍼드 구두
        foot = "Foot" + end
        stops = [0.151, 0.150, 0.13, 0.07, 0.0, -0.08, -0.17, -0.26, -0.33, -0.375, -0.392, -0.396]
        wide = [0.0, 0.045, 0.078, 0.096, 0.098, 0.100, 0.108, 0.100, 0.078, 0.052, 0.024, 0.0]
        high = [0.0, 0.09, 0.125, 0.150, 0.158, 0.140, 0.100, 0.076, 0.062, 0.046, 0.026, 0.0]
        zs = np.linspace(0, len(stops) - 1, 48)
        points, tones = [], []
        for q in zs:
            z, w, h = (max(float(np.interp(q, range(len(stops)), k)), 0) if k is not stops else float(np.interp(q, range(len(stops)), k)) for k in (stops, wide, high))
            toe = -0.262
            cap = 0.0045 if z < toe else 0.0
            for t in np.linspace(0, math.pi, 17):
                x = math.cos(t) * (w + cap)
                points.append((s * 0.175 + x + s * -0.10 * min(z, 0) * 0.5, -1.375 + (h + cap) * math.sin(t) ** 0.75, z))
                glint = 0.35 * float(smooth(0.6, 1.0, math.sin(t))) * float(smooth(-0.10, -0.3, z))
                tones.append(rgb(0x17120F) * (1 + 0) + np.array([0.16, 0.10, 0.06]) * glint)
        m.grid(np.array(points).reshape(48, 17, 3), np.array(tones), bone=foot, flip=False)
        # 밑창과 굽
        points = []
        for q in zs:
            z, w = (float(np.interp(q, range(len(stops)), k)) for k in (stops, wide))
            for x, y in ((-1, -1.372), (-1.10, -1.372), (-1.10, -1.398), (1.10, -1.398), (1.10, -1.372), (1, -1.372)):
                points.append((s * 0.175 + x * w - s * 0.05 * min(z, 0), y, z * 1.02))
        m.grid(np.array(points).reshape(48, 6, 3), 0x3A2014, bone=foot)


# 소매를 재단한 자세. 이 각도로 팔을 내리고 굽혔을 때 접힌 데 없이 매끈하다. 쉴 때와 싸울 때의 사이다.
CUT = {1: (-50, 24, 36), -1: (50, 0, -18)}
# 소매를 단 둘레의 (높이, 세로 반지름, 앞뒤 반지름)과, 소매가 시작하는 데와 팔통이 둥글어지는 데
HOLE = (0.540, 0.172, 0.142)
SEAM, ROUND, CUFF = 0.31, 0.54, WRIST - 0.07


def spin(axis, degrees):
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]] if axis == "z" else [[c, 0, s], [0, 1, 0], [-s, 0, c]], float)


def cut(s):
    """재단한 자세에서 뼈마다의 (회전, 옮김)."""
    lower, lift, forward = CUT[s]
    shoulder, elbow = np.array([s * ARM, SHOULDER, 0]), np.array([s * ELBOW, SHOULDER, 0])
    arm = spin("z", lower)
    fore = arm @ spin("z", lift) @ spin("y", forward)
    half = spin("z", lower / 2)
    fore = (fore, shoulder + arm @ (elbow - shoulder) - fore @ elbow)
    return {"Cap": (half, shoulder - half @ shoulder), "Arm": (arm, shoulder - arm @ shoulder), "Fore": fore, "Hand": fore}


CUTS = {s: cut(s) for s in CUT}


def sleeve_hold(s, q):
    """어깨에서 q만큼 나간 소매가 뼈를 따르는 비율."""
    end = "R" if s > 0 else "L"
    cap, shoulder, elbow, wrist = smooth(SEAM, 0.46, q), smooth(0.39, 0.57, q), smooth(ELBOW - 0.13, ELBOW + 0.13, q), smooth(WRIST - 0.08, WRIST + 0.04, q)
    return {"Chest": 1 - cap, "Cap" + end: np.maximum(cap - shoulder, 0), "Arm" + end: np.minimum(shoulder, cap) * (1 - elbow), "Fore" + end: elbow * (1 - wrist), "Hand" + end: wrist}


def arm_hold(s):
    return lambda p: sleeve_hold(s, p[:, 0] * s)


def moved(hold):
    """재단한 자세에서 그 비율의 점이 받는 (변환, 옮김)."""
    turn, shift = np.zeros((3, 3)), np.zeros(3)
    total = sum(hold.values())
    for bone, w in hold.items():
        a, b = np.eye(3), np.zeros(3)
        if bone[:-1] in CUTS[1]:
            a, b = CUTS[1 if bone[-1] == "R" else -1][bone[:-1]]
        turn, shift = turn + a * w / total, shift + b * w / total
    return turn, shift


def unit(v):
    return v / max(np.linalg.norm(v), 1e-9)


def tunnel(s, x, t, r):
    """재단한 자세에서 팔통의 한 점과 팔이 나가는 쪽. 팔꿈치는 둥글게 휜다."""
    (arm, a), (fore, f) = CUTS[s]["Arm"], CUTS[s]["Fore"]
    at = lambda x: np.array([s * x, SHOULDER, 0])
    u = min(max((x - ELBOW) / 0.32 + 0.5, 0), 1)
    start, corner, stop = arm @ at(ELBOW - 0.16) + a, arm @ at(ELBOW) + a, fore @ at(ELBOW + 0.16) + f
    if u <= 0:
        middle, way = arm @ at(x) + a, arm[:, 0] * s
    elif u >= 1:
        middle, way = fore @ at(x) + f, fore[:, 0] * s
    else:
        middle = start * (1 - u) ** 2 + corner * 2 * u * (1 - u) + stop * u * u
        way = unit((corner - start) * (1 - u) + (stop - corner) * u)
    up = arm[:, 1] * (1 - u) + fore[:, 1] * u
    up = unit(up - way * (up @ way))
    side = np.cross(way, up) * s
    return middle + up * r * math.cos(t) - side * r * math.sin(t), way


def armhole(s, t):
    """몸판에서 소매를 단 둘레의 한 점, 면을 따라 소매 쪽으로 가는 방향, 바깥 방향."""
    def body(t, k):
        y, z = HOLE[0] + HOLE[1] * k * math.cos(t), -HOLE[2] * k * math.sin(t)
        deep = float(curve(y, LEVELS, FORE if z < 0 else BACK))
        return np.array([s * float(curve(y, LEVELS, WIDE)) * (1 - min(abs(z) / deep, 1) ** 2.35) ** (1 / 2.35), float(up(y)), z])
    p = body(t, 1.0)
    inward = unit(body(t, 0.96) - p)
    around = unit(body(t + 0.02, 1.0) - body(t - 0.02, 1.0))
    out = unit(np.cross(inward, around))
    return p, inward, out if out[0] * s > 0 else -out


def sleeve_at(s, x, t, out=0.0):
    """팔을 옆으로 뻗은 기본 자세에서 소매의 한 점. t는 위에서 앞으로 돈 각도. 재단한 자세의 모양을 거꾸로 되돌려 얻는다."""
    r = float(curve(x, [0.54, ELBOW, 0.93, CUFF], [0.114, 0.099, 0.089, 0.086])) + out
    p, way = tunnel(s, max(x, ROUND), t, r)
    if x < ROUND:
        # 소매산. 어깨선을 이어받아 나가다가 팔통으로 둥글게 넘어간다. 겨드랑이 쪽은 바로 팔을 따라간다.
        start, inward, up = armhole(s, t)
        top = float(smooth(-0.9, 0.5, math.cos(t)))
        go = unit(inward * top + way * (1 - top) + up * 0.10)
        v = (x - SEAM) / (ROUND - SEAM)
        far = np.linalg.norm(p - start)
        # 솔기는 몸판 위로 살짝 올라오고, 맨 끝은 안으로 접어 넣는다.
        start = start + up * (0.004 if x >= SEAM else -0.012)
        v = max(v, 0)
        p = start * (2 * v**3 - 3 * v**2 + 1) + go * far * (v**3 - 2 * v**2 + v) + p * (3 * v**2 - 2 * v**3) + way * far * 0.9 * (v**3 - v**2)
    turn, shift = moved(sleeve_hold(s, x))
    return np.linalg.solve(turn, p - shift)


def arms(m, wool):
    a = np.linspace(0, math.tau, 41)
    for s, end in ((1, "R"), (-1, "L")):
        xs = np.concatenate([[SEAM - 0.001], np.linspace(SEAM, CUFF, 48)])
        burnt = lambda x: float(smooth(CUFF - 0.13, CUFF, x))
        tones = [np.ones(3) * (1 - 0.7 * burnt(x)) for x in xs for _ in a]
        rows = [[sleeve_at(s, x, t) for t in a] for x in xs]
        m.grid(rows, np.array(tones), cloth=wool, uv=[(t * 0.119, x) for x in xs for t in a], bone=lambda p: sleeve_hold(s, np.repeat(xs, len(a))), flip=s > 0)
        m.grid([[sleeve_at(s, CUFF, t, d) for t in a] for d in (0, -0.02)] + [[sleeve_at(s, CUFF - 0.07, t, -0.02) for t in a]], 0x7A1A1C, bone=arm_hold(s), flip=s > 0)
        # 셔츠 소맷부리와 커프스단추
        turn = np.array([s, 1, 1])
        cuff = [[(s * x, SHOULDER + r * math.cos(t), -r * math.sin(t)) for t in a] for x, r in ((CUFF - 0.07, 0.070), (CUFF + 0.035, 0.075), (CUFF + 0.04, 0.070), (CUFF - 0.01, 0.063))]
        m.grid(cuff, 0xF7F2EA, bone=arm_hold(s), flip=s > 0)
        tube(m, [np.array([CUFF + 0.015, SHOULDER - 0.02, -0.071]) * turn, np.array([CUFF + 0.015, SHOULDER - 0.02, -0.085]) * turn], [0.016, 0.013], 0xF0B850, count=12, bone="Fore" + end)


def hands():
    """검은 가죽 장갑. 관을 이어 붙인 뒤 한 겹으로 녹인다. 오른손은 우산을 쥐었다."""
    out = []
    for s, end in ((1, "R"), (-1, "L")):
        m = Mesh("Hand" + end)
        y = SHOULDER
        tube(m, [(s * 1.10, y, 0), (s * 1.20, y, 0), (s * 1.25, y, 0)], [0.058, 0.057, 0.072], squash=(1.05, 0.85))
        if s > 0:
            tube(m, [(1.25, y - 0.01, 0.0), (1.335, y - 0.015, 0.02)], [0.082, 0.088], squash=(0.8, 1.0))
            for k in range(4):
                h = y + 0.075 - k * 0.052
                r = (0.031, 0.033, 0.032, 0.028)[k]
                ring = [(1.40 + 0.062 * math.cos(t), h, 0.062 * math.sin(t)) for t in np.linspace(2.3, -2.5, 12)]
                tube(m, ring, [r] * 11 + [r * 0.85], count=10)
            tube(m, [(1.28, y + 0.03, -0.07), (1.35, y + 0.085, -0.088), (1.42, y + 0.085, -0.066)], [0.036, 0.033, 0.028], count=10)
        else:
            tube(m, [(-1.24, y, 0.0), (-1.38, y - 0.005, 0.0)], [0.085, 0.088], squash=(1.0, 0.52))
            for k, (z, far) in enumerate(((-0.066, 0.165), (-0.022, 0.190), (0.022, 0.178), (0.063, 0.140))):
                tube(m, [(-1.38, y, z), (-1.38 - far * 0.45, y - 0.012, z * 1.12), (-1.38 - far * 0.8, y - 0.045, z * 1.14), (-1.38 - far, y - 0.085, z * 1.12)], [0.031, 0.030, 0.027, 0.022], count=10)
            tube(m, [(-1.27, y - 0.01, -0.06), (-1.35, y - 0.03, -0.125), (-1.42, y - 0.055, -0.150)], [0.037, 0.032, 0.026], count=10)
        thing = m.thing(bones=False)
        bpy.context.view_layer.objects.active = thing
        thing.modifiers.new("one", "REMESH").voxel_size = 0.0085
        soft = thing.modifiers.new("soft", "SMOOTH")
        soft.factor, soft.iterations = 0.5, 4
        fewer = thing.modifiers.new("fewer", "DECIMATE")
        fewer.ratio = 0.22
        mesh = bpy.data.meshes.new_from_object(thing.evaluated_get(bpy.context.evaluated_depsgraph_get()))
        bpy.data.objects.remove(thing)
        # 줄이다가 겹친 면을 버린다.
        mesh.validate()
        at = np.array([(v.co.x, v.co.z, -v.co.y) for v in mesh.vertices]) + [s * (WRIST - 1.20), 0, 0]
        out.append((at, [list(f.vertices) for f in mesh.polygons], "Hand" + end))
    return out


def head(m):
    """회중시계. 톱니를 새긴 금테와 검은 쇠 몸, 용두와 고리가 있다."""
    iron, dark, gold, bright, worn = 0x24242E, 0x121218, 0xB47B2C, 0xF6CB74, 0x6E4614
    knurl = lambda i, t: 0.0045 * math.cos(t * 72) if i in (5, 6) else 0
    profile = [(0.440, FRONT + 0.012), (0.448, -0.235), (0.468, -0.262), (0.505, -0.268), (0.530, -0.245), (0.562, -0.165), (0.562, -0.075), (0.535, -0.055), (0.535, -0.054), (0.540, -0.030), (0.520, 0.10), (0.440, 0.190), (0.304, 0.235), (0.303, 0.235), (0.292, 0.246), (0.27, 0.246), (0.262, 0.238), (0.261, 0.238), (0.12, 0.256), (0.0, 0.260)]
    tones = [worn, gold, bright, bright, gold, gold, worn, worn, dark, iron, iron, iron, iron, gold, bright, bright, worn, iron, iron, iron]
    turned(m, profile, HEAD, tones, count=144, bump=knurl, bone="Head", flip=True)
    # 뒷면에 새긴 불꽃
    for lean, h, w, tone in ((0.0, 0.34, 0.075, gold), (0.09, 0.22, 0.05, worn), (-0.09, 0.22, 0.05, worn)):
        rows = []
        for u in np.linspace(0, 1, 12):
            half = w * math.sin(math.pi * min(u * 0.75 + 0.25, 1)) ** 1.2 * (1 - u) ** 0.35 * 1.4
            x = lean * (0.4 + u * 0.9) + 0.02 * math.sin(u * 6)
            y = 1.5 - 0.15 + h * u
            rows.append([(x + half, y, 0.262), (x, y, 0.276 + 0.004 * (tone == gold)), (x - half, y, 0.262)])
        m.grid(rows, tone, bone="Head", flip=False)
    turned(m, [(0.040, 0.545), (0.040, 0.590), (0.062, 0.600), (0.066, 0.640), (0.062, 0.680), (0.030, 0.695), (0.0, 0.697)], HEAD + [0, 0, -0.08], [worn, gold, worn, bright, gold, bright, bright], axis="y", count=48, bump=lambda i, t: 0.05 * math.cos(t * 16) if 1 < i < 5 else 0, bone="Head", flip=False)
    tube(m, [HEAD + [0.125 * math.sin(t), 0.700 - 0.125 * math.cos(t) * 0.95, -0.08] for t in np.linspace(0.45, math.tau - 0.45, 28)], [0.017] * 28, 0xD99B3E, count=10, bone="Head", up=(0, 0, 1))
    # 검은 뿔테 안경. 위가 굵고 네모나다.
    lens = lambda s, grow, z: [(s * LENS[0] + (WIDE_LENS + grow) * np.sign(math.cos(t)) * abs(math.cos(t)) ** 0.62 + s * 0.006 * math.sin(t), 1.5 + LENS[1] + (HIGH_LENS + grow) * np.sign(math.sin(t)) * abs(math.sin(t)) ** 0.62 + (0.012 * max(math.sin(t), 0) if grow else 0), z) for t in np.linspace(0, math.tau, 41)]
    for s in (1, -1):
        rows = [lens(s, 0.0, -0.262), lens(s, 0.0, -0.298), lens(s, 0.006, -0.306), lens(s, 0.020, -0.306), lens(s, 0.027, -0.298), lens(s, 0.027, -0.262)]
        m.grid(rows, np.repeat([rgb(c) for c in (0x0C0C10, 0x15151B, 0x3C3C48, 0x24242C, 0x15151B, 0x0C0C10)], 41, 0), bone="Head", flip=True)
        tube(m, [(s * 0.375, 1.5 + LENS[1] + 0.066, -0.292), (s * 0.46, 1.5 + LENS[1] + 0.068, -0.298), (s * 0.535, 1.5 + LENS[1] + 0.066, -0.262), (s * 0.568, 1.5 + LENS[1] + 0.060, -0.17), (s * 0.560, 1.5 + LENS[1] + 0.045, -0.02), (s * 0.545, 1.5 + LENS[1] + 0.01, 0.08)], [0.017] * 6, 0x15151B, count=8, bone="Head")
        tube(m, [(s * 0.383, 1.5 + LENS[1] + 0.068, -0.309), (s * 0.410, 1.5 + LENS[1] + 0.068, -0.314)], [0.009, 0.009], 0xE8B45A, count=8, bone="Head")
    tube(m, [(-0.064, 1.5 + LENS[1] + 0.036, -0.290), (0, 1.5 + LENS[1] + 0.048, -0.305), (0.064, 1.5 + LENS[1] + 0.036, -0.290)], [0.016, 0.014, 0.016], 0x15151B, count=8, bone="Head")
    # 눈썹처럼 벌어진 두 바늘. 끝이 창끝인 브레게 바늘이다.
    for bone, s, long in (("Long", -1, 0.40), ("Short", 1, 0.315)):
        d = np.array([s * math.cos(math.radians(32)), math.sin(math.radians(32))])
        n = np.array([-d[1], d[0]]) * s
        c = HEAD[:2]
        shape = [(-0.14, 0.004), (-0.10, 0.016), (0.0, 0.017), (0.60, 0.011), (0.70, 0.030), (0.78, 0.026), (1.0, 0.0015)]
        slab(m, [(c + d * u * long + n * w, c + d * u * long - n * w) for u, w in shape], -0.330, 0.012, 0x101014, bone=bone, flip=s > 0)
    turned(m, [(0.034, -0.318), (0.034, -0.340), (0.022, -0.352), (0.0, -0.354)], HEAD, [worn, gold, bright, bright], count=24, bone="Head", flip=True)


def face():
    """불빛이 비치는 상앗빛 시계판과 로마 숫자, 그을린 안경알."""
    m = Mesh("JekkakFace")
    rings = [0.0, 0.10, 0.20, 0.30, 0.335, 0.337, 0.342, 0.344, 0.40, 0.432, 0.434, 0.442, 0.460]
    tone = lambda r: rgb(0x2A1C14) if r in (0.337, 0.342) or r in (0.434, 0.442) else rgb(0xFFF3DA) * (1 - smooth(0.20, 0.46, r)) + rgb(0xF2BE7C) * smooth(0.20, 0.46, r)
    a = np.linspace(0, math.tau, 73)
    m.grid([[HEAD + [r * math.cos(t), r * math.sin(t), FRONT] for t in a] for r in rings], np.array([tone(r) for r in rings for _ in a]), bone="Head", flip=True)
    ink = 0x1A1210

    # 마주 보는 사람에게 +x는 왼쪽이므로 글자와 차례를 뒤집어 놓는다.
    def stroke(center, turn, x0, x1, thick, top=0.032):
        c, sn = math.cos(turn), math.sin(turn)
        put = lambda x, y: (-(center[0] + x * c - y * sn), center[1] + x * sn + y * c, FRONT - 0.004)
        m.grid([[put(x0 - thick, top), put(x0 + thick, top)], [put(x1 - thick, -top), put(x1 + thick, -top)]], ink, bone="Head", flip=True)

    for i, text in enumerate("XII I II III IIII V VI VII VIII IX X XI".split()):
        t = math.tau * i / 12
        center = HEAD[:2] + np.array([math.sin(t), math.cos(t)]) * 0.387
        wide = [{"I": 0.017, "V": 0.036, "X": 0.036}[ch] for ch in text]
        x = -sum(wide) / 2
        for ch, w in zip(text, wide):
            mid = x + w / 2
            if ch == "I":
                stroke(center, -t, mid, mid, 0.0042)
            else:
                b = 0.012
                stroke(center, -t, mid - b, mid + (b if ch == "X" else 0), 0.0045)
                stroke(center, -t, mid + b, mid - (b if ch == "X" else 0), 0.0020)
            x += w
        for h in (0.034, -0.034):
            c, sn = math.cos(-t), math.sin(-t)
            half = sum(wide) / 2
            put = lambda x, y: (-(center[0] + x * c - y * sn), center[1] + x * sn + y * c, FRONT - 0.0045)
            m.grid([[put(-half, h + 0.0018), put(half, h + 0.0018)], [put(-half, h - 0.0018), put(half, h - 0.0018)]], ink, bone="Head", flip=True)
    for i in range(60):
        t = math.tau * i / 60
        d, n = np.array([math.sin(t), math.cos(t), 0]), np.array([math.cos(t), -math.sin(t), 0]) * (0.0035 if i % 5 == 0 else 0.0014)
        m.grid([[HEAD + d * r - n + [0, 0, FRONT - 0.003], HEAD + d * r + n + [0, 0, FRONT - 0.003]] for r in (0.443, 0.434)], ink, bone="Head")
    for s in (1, -1):
        rows, tones = [], []
        for f in np.linspace(0, 1, 7):
            for t in np.linspace(0, math.tau, 41):
                x, y = (np.sign(k) * abs(k) ** 0.62 for k in (math.cos(t), math.sin(t)))
                rows.append((s * LENS[0] + (WIDE_LENS + 0.001) * f * x + s * 0.006 * f * math.sin(t), 1.5 + LENS[1] + (HIGH_LENS + 0.001) * f * y, -0.270 - 0.010 * (1 - f * f)))
                tones.append(rgb(0x1A0B0A) * (0.7 + 0.3 * f) + rgb(0x8A2A10) * 0.8 * float(smooth(0.2, -1, f * y)))
        m.grid(np.array(rows).reshape(7, 41, 3), np.array(tones), bone="Head", flip=True)
    return m


def eyes():
    """안경알 속에서 타는 눈. 안쪽으로 치켜뜬 불꽃 모양이다."""
    m = Mesh("JekkakEyes")
    for s, end in ((1, "R"), (-1, "L")):
        for size, tones, z in ((1.0, (0xFF5A12, 0xC22408), -0.287), (0.62, (0xFFC24A, 0xFF8A1E), -0.290), (0.28, (0xFFF6D0, 0xFFE48C), -0.293)):
            rows, color = [], []
            for f in np.linspace(0, 1, 5):
                for t in np.linspace(0, math.tau, 33):
                    # 바깥 끝이 불꽃처럼 솟는다.
                    x = math.cos(t)
                    y = math.sin(t) * (1 - abs(x) ** 2.2 * 0.92) * 0.78
                    flick = 0.55 * max(x, 0) ** 3
                    px, py = x * 0.112 * size * f, (y * 0.062 + (flick * 0.050 + x * 0.018)) * size * f
                    rows.append((s * (LENS[0] + px), 1.5 + LENS[1] - 0.004 + py, z))
                    color.append(rgb(tones[0]) * (1 - f) + rgb(tones[1]) * f)
            m.grid(np.array(rows).reshape(5, 33, 3), np.array(color), bone="Eye" + end, flip=s > 0)
    return m


def ember():
    """줄무늬가 타들어 가는 불씨. 옷의 면을 따라 살짝 띄운 띠다."""
    m = Mesh("JekkakEmber")

    def ribbon(place, line, wide, tones, hold):
        """place(가로, 세로, 띄움)가 주는 면 위에 line을 따라 띠를 놓는다."""
        line = np.array(line, float)
        way = np.gradient(line, axis=0)
        way /= np.maximum(np.linalg.norm(way, axis=1, keepdims=True), 1e-9)
        side = np.stack([-way[:, 1], way[:, 0]], 1)
        rows = [[place(*(p + n * w), 0.007), place(*p, 0.010), place(*(p - n * w), 0.007)] for p, n, w in zip(line, side, wide)]
        rows = np.array(rows)
        # 바깥을 보게 돌린다.
        a, b, c = rows[len(rows) // 2, 0], rows[len(rows) // 2, 2], rows[len(rows) // 2 + 1, 0]
        middle = np.array([0, a[1], 0]) if hold is coat_hold else np.array([a[0], SHOULDER, 0])
        facing = np.cross(b - a, c - a) @ (a - middle)
        color = np.repeat(np.array([rgb(tones[0]) * (1 - u) ** 1.5 + rgb(tones[1]) * (1 - (1 - u) ** 1.5 - u**2) + rgb(tones[2]) * u**2 for u in np.linspace(0, 1, len(rows))]), 3, 0)
        m.grid(rows, np.clip(color, 0, 1), bone=hold, flip=facing < 0)

    hot = (0xFFD66A, 0xFF7A1C, 0xA01806)

    def flames(place, across, period, base, reach, thick, hold, stop=None):
        """줄마다 밑에서 솟는 불꽃. 혀 하나는 두 가닥이 휘어 올라 끝에서 만난다."""
        for n, u in enumerate(across):
            high = reach(u) * (0.62 + 0.38 * math.sin(n * 2.4) ** 2) * (1.0 if n % 2 == 0 else 0.62)
            bend = 0.35 * period * math.sin(n * 1.7 + 0.5)
            low = base(u)
            t = np.linspace(0, 1, 18)
            belly = period * (0.44 if n % 2 == 0 else 0.28)
            for s in (1, -1):
                x = u + s * belly * np.sin(math.pi * np.clip(t * 0.92 + 0.08, 0, 1)) ** 1.1 * (1 - t) ** 0.35 + bend * np.sin(t * math.pi * 1.1) + 0.45 * period * t**3 * math.copysign(1, math.sin(n * 1.7))
                ribbon(place, np.stack([x, low + high * t], 1), thick * (1.15 - t) ** 0.8, hot, hold)
            # 혀의 가운데로는 원단의 줄이 이어져 타오른다.
            t = np.linspace(0, 1, 14)
            x = u + bend * np.sin(t * math.pi * 1.1) * 0.8
            ribbon(place, np.stack([x, low + high * 1.55 * t], 1), thick * 0.55 * (1 - t) ** 0.6 + 0.0004, hot, hold)

    # 외투 자락. 가로는 앞에서 돈 각도, 세로는 높이다.
    def skirt(t, y, out):
        q = abs(t)
        wave = 0.022 * math.cos(q * 9) * float(smooth(-0.25, -0.85, y)) * float(smooth(0.3, 1.2, q))
        return torso(t, y, out + wave)

    step = 0.0625 / 0.40
    for s in (1, -1):
        turns = [s * t for t in np.arange(0.98, math.pi - 0.06, step)]
        flames(skirt, turns, step, lambda u: float(hem(abs(u))) + 0.012, lambda u: 0.26 + 0.20 * float(smooth(0.8, 2.6, abs(u))), 0.0062 / 0.42, coat_hold)
        # 달아오른 밑단
        turns = np.linspace(0.86, math.pi - 0.03, 60)
        ribbon(skirt, [(s * t, float(hem(t)) + 0.006) for t in turns], np.full(60, 0.009), (0xFFC24A, 0xFF8A26, 0xFF6A14), coat_hold)
    # 소매. 가로는 위에서 돈 각도, 세로는 손목에서 어깨로 간 거리다.
    for s in (1, -1):
        wrap = lambda t, d, out, s=s: sleeve_at(s, CUFF - d, t, out)
        step = math.tau / 9
        flames(wrap, np.arange(9) * step, step, lambda u: 0.006, lambda u: 0.18, 0.0036 / 0.092, arm_hold(s))
        ribbon(wrap, [(t, 0.004) for t in np.linspace(0, math.tau, 30)], np.full(30, 0.006), (0xFF9A30, 0xFF9A30, 0xFF9A30), arm_hold(s))
    return m


def staff():
    """감아 둔 우산. 원점은 쥐는 자리이고 y가 위다. 물푸레 손잡이는 뒤로 굽고, 천은 접힌 골을 따라 감긴다."""
    m = Mesh("JekkakStaff")
    wood = [(0, -0.16, 0), (0, -0.05, 0), (0, 0.06, 0), (0, 0.13, 0.012), (0, 0.185, 0.052), (0, 0.205, 0.105), (0, 0.185, 0.158), (0, 0.13, 0.182), (0, 0.075, 0.180)]
    t = np.linspace(0, len(wood) - 1, 40)
    path = np.stack([curve(t, range(len(wood)), [p[k] for p in wood]) for k in range(3)], 1)
    tube(m, path, [0.027] * 40, 0x8A4A1E, count=14, up=(1, 0, 0), bone="Staff")
    turned(m, [(0.029, -0.10), (0.037, -0.105), (0.037, -0.155), (0.029, -0.16)], np.zeros(3), [0xB47B2C, 0xF6CB74, 0xF6CB74, 0xB47B2C], axis="y", count=20, bone="Staff", flip=True)
    rows, tones = [], []
    a = np.linspace(0, math.tau, 49)
    for f in np.linspace(0, 1, 40):
        y = -0.17 - 1.19 * f
        r = float(curve(f, [0, 0.06, 0.25, 0.7, 1.0], [0.030, 0.064, 0.080, 0.056, 0.022]))
        for t in a:
            pleat = ((t * 8 / math.tau + f * 1.6) % 1)
            rows.append(((r + 0.016 * r / 0.06 * pleat) * math.cos(t), y, (r + 0.016 * r / 0.06 * pleat) * math.sin(t)))
            tones.append(rgb(0x20202A) * (0.55 + 0.75 * pleat))
    m.grid(np.array(rows).reshape(40, 49, 3), np.array(tones), bone="Staff")
    turned(m, [(0.066, -0.47), (0.091, -0.475), (0.091, -0.510), (0.066, -0.515)], np.zeros(3), 0x7A1A1C, axis="y", count=24, bone="Staff", flip=True)
    turned(m, [(0.018, -1.34), (0.032, -1.35), (0.030, -1.39), (0.016, -1.40)], np.zeros(3), [0xB47B2C, 0xF6CB74, 0xF6CB74, 0xB47B2C], axis="y", count=20, bone="Staff", flip=True)
    return m


def nib():
    """우산의 촉. 시곗바늘의 창끝이고, 원점에서 -y로 뻗는다. 길이는 0.34다."""
    m = Mesh("JekkakNib")
    shape = [(0.03, 0.014), (-0.03, 0.013), (-0.07, 0.040), (-0.12, 0.036), (-0.34, 0.001)]
    for turn in (0, math.pi / 2):
        for back in (1, -1):
            rows = [[(-w * back, y, 0), (0, y, -min(w, 0.014) * back), (w * back, y, 0)] for y, w in shape]
            c, s = math.cos(turn), math.sin(turn)
            rows = [[(x * c - z * s, y, x * s + z * c) for x, y, z in row] for row in rows]
            m.grid(rows, np.repeat([rgb(c) for c in (0xB47B2C, 0xB47B2C, 0xF6CB74, 0xD99B3E, 0xFFE9B0)], 3, 0), bone="Staff", flip=True)
    return m


def shade(things):
    """서로 가린 곳을 어둡게 굽는다."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 24
    scene.cycles.device = "CPU"
    scene.world = scene.world or bpy.data.worlds.new("sky")
    scene.world.light_settings.distance = 0.35
    for thing in things:
        mesh = thing.data
        shadow = mesh.color_attributes.new("Shade", "FLOAT_COLOR", "POINT")
        mesh.color_attributes.active_color = shadow
        bpy.ops.object.select_all(action="DESELECT")
        thing.select_set(True)
        bpy.context.view_layer.objects.active = thing
        bpy.ops.object.bake(type="AO", target="VERTEX_COLORS")
        count = len(mesh.vertices) * 4
        dark, color = np.empty(count, np.float32), np.empty(count, np.float32)
        shadow.data.foreach_get("color", dark)
        paint = mesh.color_attributes["Color"]
        paint.data.foreach_get("color", color)
        dark, color = dark.reshape(-1, 4), color.reshape(-1, 4)
        color[:, :3] *= 0.30 + 0.70 * dark[:, :1] ** 1.1
        paint.data.foreach_set("color", color.ravel())
        mesh.color_attributes.remove(shadow)
        mesh.color_attributes.active_color = mesh.color_attributes["Color"]


def unbend(thing, rest, bends):
    """정점을 기본 자세로 되돌린다. 법선은 뼈를 따라 움직인 뒤에 맞아떨어지게 거꾸로 돌려 담는다."""
    mesh = thing.data
    normals = np.empty(len(mesh.loops) * 3, np.float32)
    mesh.corner_normals.foreach_get("vector", normals)
    loops = np.empty(len(mesh.loops), int)
    mesh.loops.foreach_get("vertex_index", loops)
    x, y, z = normals.reshape(-1, 3).T
    back = np.linalg.inv(np.array([turn for turn, _ in bends]))[loops]
    n = np.einsum("nij,nj->ni", back, np.stack([x, z, -y], 1))
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    mesh.vertices.foreach_set("co", np.stack([rest[:, 0], -rest[:, 2], rest[:, 1]], 1).astype(np.float32).ravel())
    mesh.update()
    mesh.normals_split_custom_set(np.stack([n[:, 0], -n[:, 2], n[:, 1]], 1).tolist())


def skeleton():
    data = bpy.data.armatures.new("Skeleton")
    rig = bpy.data.objects.new("Skeleton", data)
    bpy.context.collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    for name, (parent, (x, y, z)) in BONES.items():
        bone = data.edit_bones.new(name)
        bone.head = Vector((x, -z, y))
        bone.tail = bone.head + Vector((0, 0.05, 0))
        bone.parent = data.edit_bones[parent] if parent else None
    bpy.ops.object.mode_set(mode="OBJECT")
    return rig


def build(out):
    for data in (bpy.data.objects, bpy.data.meshes, bpy.data.materials, bpy.data.images, bpy.data.armatures):
        for one in list(data):
            data.remove(one)
    wool, check = cloth("Wool", pinstripe), cloth("Check", glen)
    m = Mesh("Jekkak", [wool, check])
    coat(m, wool)
    under(m, check, wool)
    legs(m, wool)
    arms(m, wool)
    head(m)
    m.face_out()
    for at, faces, bone in hands():
        base = len(m.at)
        m.at += list(at)
        m.uv += [(0, 0)] * len(at)
        m.color += [rgb(0x1E1A1C)] * len(at)
        m.hold += [{bone: 1.0}] * len(at)
        m.faces += [[base + i for i in f] for f in faces]
        m.kind += [0] * len(faces)
    # 그늘과 법선은 재단한 자세에서 굽고, 정점만 기본 자세로 되돌린다.
    rest, bends = np.array(m.at), [moved(h) for h in m.hold]
    m.at = [turn @ p + shift for p, (turn, shift) in zip(rest, bends)]
    body = m.thing()
    lit = [part.thing() for part in (face(), eyes(), ember())]
    held = []
    for part in (staff(), nib()):
        part.face_out()
        held.append(part.thing(bones=False))
    for one in lit + held:
        one.hide_render = True
    shade([body])
    unbend(body, rest, bends)
    for one in held:
        one.hide_render = False
    shade(held)
    for one in lit:
        one.hide_render = False
    rig = skeleton()
    for one in [body, *lit]:
        one.parent = rig
        one.modifiers.new("Skeleton", "ARMATURE").object = rig
    bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, export_animations=False, export_vertex_color="ACTIVE", export_all_vertex_colors=False,
                              export_active_vertex_color_when_no_material=True, export_image_format="JPEG", export_jpeg_quality=90)
    return {one.name: len(one.data.loop_triangles) or sum(len(p.vertices) - 2 for p in one.data.polygons) for one in [body, *lit, *held]}


if "--" in sys.argv and sys.argv[-1].endswith(".glb"):
    print(build(sys.argv[-1]))
