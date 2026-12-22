"""간판, 가격표, 가판대, 리본, 동전, 열쇠, 저장 기둥과 깃발, 이정표, 출구 고리를 만든다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/props.py -- \
    game/assets/props.glb [미리보기.png]

Kenney의 UI Pack - Pixel Adventure(CC0) 그림의 윤곽을 입체로 옮겼다. 차가운 쇠 장식은 정원에 맞게 금과 잎으로 바꿨다.
좌표는 게임과 같다. y가 위이고 앞면이 +z를 본다. 내보내기 직전에만 Blender 좌표로 돌린다.
"""

import math
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

bpy.ops.wm.read_factory_settings(use_empty=True)

COLORS = {
    "Bark": 0x7A4A26, "Wood": 0xC98A4B, "Plank": 0xA9703A, "Parchment": 0xFFF0D0, 
    "Gold": 0xF7BE3B, "Shine": 0xFFE07A, "Bronze": 0xC98A1E, "Red": 0xE2574C, "Fold": 0xCB4842, "Crimson": 0xA83636, "Cream": 0xFFF1CF,
    "Leaf": 0x6FB23F, "Moss": 0x4C8C37, "Rope": 0xDDB777, "Stone": 0xB9AF9C, "Cloth": 0xFAF8F2, "Emblem": 0x9A978F,
}
NAMES = list(COLORS)
LIMIT = 3000
made = []


def linear(color):
    return [((color >> s & 0xFF) / 255) ** 2.2 for s in (16, 8, 0)]


# ---- 도형. 모두 원점에서 만들고, Part.add가 색을 입혀 제자리에 놓는다.

def solid(points, faces, bevel=0.0):
    bm = bmesh.new()
    verts = [bm.verts.new(p) for p in points]
    for f in faces:
        bm.faces.new([verts[i] for i in f])
    # 한 점으로 모인 끝을 합쳐야 법선이 깨지지 않는다.
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if bevel:
        edges = [e for e in bm.edges if e.calc_face_angle() > math.radians(35)]
        bmesh.ops.bevel(bm, geom=edges, offset=bevel, segments=1, affect="EDGES", clamp_overlap=True)
    return bm


def prism(outline, depth, bevel=0.03):
    """앞면이 z=0이고 뒤로 depth만큼 두껍다."""
    n = len(outline)
    points = [(x, y, z) for z in (0, -depth) for x, y in outline]
    sides = [(i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n)]
    return solid(points, [range(n), range(n, 2 * n)] + sides, bevel)


def box(w, h, depth, bevel=0.03, cut=0.0):
    """cut은 모서리를 비스듬히 잘라낸 길이다."""
    x, y = w / 2, h / 2
    if not cut:
        return prism([(-x, -y), (x, -y), (x, y), (-x, y)], depth, bevel)
    a, b = x - cut, y - cut
    return prism([(-a, -y), (a, -y), (x, -b), (x, b), (a, y), (-a, y), (-x, b), (-x, -b)], depth, bevel)


def loft(rings, closed=False):
    """점 개수가 같은 고리들을 차례로 잇는다."""
    n, m = len(rings[0]), len(rings)
    faces = [(i * n + k, i * n + (k + 1) % n, (i + 1) % m * n + (k + 1) % n, (i + 1) % m * n + k)
             for i in range(m if closed else m - 1) for k in range(n)]
    if not closed:
        faces += [range(n), range((m - 1) * n, m * n)]
    return solid([p for ring in rings for p in ring], faces)


def lathe(profile, sides=24):
    """(반지름, z) 단면을 z축으로 돌린다. 단면은 닫힌 고리다."""
    turns = [(math.cos(math.tau * i / sides), math.sin(math.tau * i / sides)) for i in range(sides)]
    return loft([[(r * c, r * s, z) for r, z in profile] for c, s in turns], closed=True)


def disc(outline, sides=24):
    """축에 닿는 (반지름, z) 단면. 양 끝은 뚜껑으로 막는다."""
    turns = [(math.cos(math.tau * i / sides), math.sin(math.tau * i / sides)) for i in range(sides)]
    return loft([[(r * c, r * s, z) for c, s in turns] for r, z in outline])


def dome(radius, height, sides=12):
    return disc([(radius, 0), (radius * 0.9, height * 0.5), (radius * 0.6, height * 0.85), (radius * 0.12, height)], sides)


def hoop(inner, outer, front, back, cut):
    """모서리를 깎은 네모 단면의 고리."""
    return [(inner, back + cut), (inner, front - cut), (inner + cut, front), (outer - cut, front),
            (outer, front - cut), (outer, back + cut), (outer - cut, back), (inner + cut, back)]


def sweep(path, section, up=(0, 1, 0)):
    """section(i)의 (up 쪽, 옆쪽) 점들을 path를 따라 늘인다."""
    path = [Vector(p) for p in path]
    rings = []
    for i, p in enumerate(path):
        along = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        u = Vector(up)
        u = (u - along * u.dot(along)).normalized()
        v = along.cross(u)
        rings.append([p + u * a + v * b for a, b in section(i)])
    return loft(rings)


def leaf(length, width, path=None):
    """+x로 뻗은 통통한 잎. 가운데 잎맥이 오목하다."""
    path = path or [(length * t, 0, 0.12 * length * math.sin(math.pi * t)) for t in (0, 0.18, 0.45, 0.76, 1)]
    wide = [0.1, 0.7, 1, 0.62, 0.02]
    # 두께를 폭과 함께 줄여야 끝이 뾰족하다.
    return sweep(path, lambda i: [(a * width / 2 * wide[i], b * width * wide[i]) for a, b in
                                  ((-1, 0), (-0.5, 0.17), (0, 0.06), (0.5, 0.17), (1, 0), (0, -0.08))])


class Part:
    def __init__(self, name):
        self.name, self.bm = name, bmesh.new()

    def add(self, bm, color, at=(0, 0, 0), tilt=(0, 0, 0)):
        """tilt는 x, y, z축 순서로 도는 각도(도)."""
        turn = Matrix.Identity(4)
        for angle, axis in zip(tilt, "XYZ"):
            turn = Matrix.Rotation(math.radians(angle), 4, axis) @ turn
        bm.transform(Matrix.Translation(at) @ turn)
        for f in bm.faces:
            f.material_index = NAMES.index(color)
        mesh = bpy.data.meshes.new("piece")
        bm.to_mesh(mesh)
        self.bm.from_mesh(mesh)

    def sprig(self, at, angle, size, count=3, tilt=(0, 0)):
        """한 점에서 벌어진 잎 묶음."""
        for i in range(count):
            spread = (i - (count - 1) / 2) * 52
            big = size * (1 if abs(spread) < 30 else 0.8)
            self.add(leaf(big, big * 0.55), ("Leaf", "Moss")[i % 2], (at[0], at[1], at[2] + 0.012 * (i % 2)), (*tilt, angle + spread))

    def finish(self, turn=None):
        if turn:
            self.bm.transform(turn)
        points = [v.co for v in self.bm.verts]
        low, high = ([round(f(p[k] for p in points), 3) for k in range(3)] for f in (min, max))
        self.bm.transform(Matrix.Rotation(math.pi / 2, 4, "X"))
        mesh = bpy.data.meshes.new(self.name)
        self.bm.to_mesh(mesh)
        o = bpy.data.objects.new(self.name, mesh)
        bpy.context.collection.objects.link(o)
        for m in MATERIALS:
            mesh.materials.append(m)
        bpy.context.view_layer.objects.active = o
        o.select_set(True)
        # 깎은 모서리는 둥글게, 넓은 면은 평평하게 보이게 한다.
        bpy.ops.object.shade_smooth_by_angle(angle=math.radians(50))
        weighted = o.modifiers.new("Normals", "WEIGHTED_NORMAL")
        weighted.keep_sharp = True
        bpy.ops.object.modifier_apply(modifier=weighted.name)
        bpy.ops.object.material_slot_remove_unused()
        o.select_set(False)
        mesh.calc_loop_triangles()
        count = len(mesh.loop_triangles)
        print("PART", self.name, count, low, high)
        assert count < LIMIT, f"{self.name} 삼각형 {count}개"
        made.append(o)


# ---- 부품

def clasp(part, x, y, sx, sy, size, front):
    """모서리를 감싸는 ㄱ자 금 장식. sx, sy는 바깥쪽 방향이다."""
    def corner(s, w):
        points = [(0, 0), (-s, 0), (-s, -w), (-w, -w), (-w, -s), (0, -s)]
        return [(a * sx, b * sy) for a, b in points]
    part.add(prism(corner(size, size * 0.42), 0.2 if size > 0.3 else 0.12, size * 0.07), "Gold", (x, y, front))
    inset = size * 0.12
    part.add(prism(corner(size * 0.72, size * 0.16), 0.03, 0), "Shine", (x - inset * sx, y - inset * sy, front + 0.012))


def board(part, w, h, rim, front, back, size, face=0.0):
    """양피지를 끼운 나무판. 양피지 앞면은 z=face, 나무틀 앞면은 front."""
    m = size * 0.12
    w, h = w - 2 * m, h - 2 * m
    # 밑판이 양피지를 가리지 않도록 항상 그 뒤에 둔다.
    base = min(front - 0.05, face - 0.03)
    part.add(box(w, h, base - back, rim * 0.14, size * 0.45), "Bark", (0, 0, base))
    # 틀은 나무 네 토막이라 양피지 둘레에 그늘진 홈이 생긴다.
    e = rim * 0.12
    for s in (-1, 1):
        part.add(box(w - 2 * e - size * 0.7, rim * 0.72, 0.09, rim * 0.12), "Wood", (0, s * (h / 2 - e - rim * 0.36), front))
        part.add(box(rim * 0.72, h - 2 * e - size * 0.7, 0.09, rim * 0.12), "Wood", (s * (w / 2 - e - rim * 0.36), 0, front))
    part.add(box(w - 2 * rim * 0.9, h - 2 * rim * 0.9, 0.06, 0.012), "Plank", (0, 0, face - 0.012))
    part.add(box(w - 2 * rim * 1.12, h - 2 * rim * 1.12, 0.06, 0.012, rim * 0.25), "Parchment", (0, 0, face))
    for sx in (-1, 1):
        for sy in (-1, 1):
            clasp(part, sx * (w / 2 + m), sy * (h / 2 + m), sx, sy, size, front + 0.03)
    # 그림의 나뭇결 흠집.
    for x, y, s in ((-0.22, 1, 0.5), (-0.13, 1, 0.25), (0.27, 1, 0.35), (0.12, -1, 0.5), (-0.3, -1, 0.3)):
        part.add(box(rim * s * 1.6, rim * 0.09, 0.02, 0), "Plank", (x * w, y * (h / 2 - e - rim * (0.3 + 0.2 * s)), front + 0.004))


def rope(part, x, bottom, length, radius):
    """꼬인 밧줄. 세 가닥 단면을 돌리며 올린다."""
    steps = 14
    def twist(i):
        return [(radius * (1 if k % 2 else 0.68) * math.cos(a), radius * (1 if k % 2 else 0.68) * math.sin(a))
                for k in range(6) for a in [math.tau * k / 6 + i * 0.42]]
    part.add(sweep([(x, bottom + length * i / steps, 0) for i in range(steps + 1)], twist, (1, 0, 0)), "Rope", (0, 0, -0.03))


def sign_board():
    p = Part("SignBoard")
    board(p, 5.6, 2.7, 0.27, 0.07, -0.15, 0.55)
    for x in (-1.9, 1.9):
        rope(p, x, 1.2, 0.85, 0.09)
        p.add(lathe(hoop(0.07, 0.15, 0.05, -0.05, 0.025), 10), "Gold", (x, 1.4, -0.03), (90, 0, 0))
        # 밧줄이 판을 감싸 쥔 자리.
        p.add(box(0.24, 0.36, 0.27, 0.05), "Gold", (x, 1.17, 0.11))
        p.add(dome(0.06, 0.04, 10), "Shine", (x, 1.17, 0.105))
    p.sprig((-2.42, 1.1, 0.1), 35, 0.42)
    p.sprig((2.42, -1.1, 0.1), 215, 0.42)
    p.finish()


def price_tag():
    p = Part("PriceTag")
    board(p, 1.9, 0.95, 0.13, 0.045, -0.08, 0.25)
    p.sprig((0.78, 0.36, 0.08), 150, 0.2, 2)
    p.finish()


def stand():
    p = Part("Stand")
    # 상판은 눕힌 간판이다. 물건이 놓이는 천이 가장 높다.
    top = Part("top")
    board(top, 1.7, 1.7, 0.2, -0.045, -0.17, 0.36, 0.0)
    top.bm.transform(Matrix.Translation((0, 0.35, 0)) @ Matrix.Rotation(-math.pi / 2, 4, "X"))
    mesh = bpy.data.meshes.new("piece")
    top.bm.to_mesh(mesh)
    p.bm.from_mesh(mesh)
    for sx in (-1, 1):
        for sz in (-1, 1):
            p.add(box(0.2, 0.62, 0.2, 0.035), "Wood", (sx * 0.62, -0.13, sz * 0.62 + 0.1))
            p.add(box(0.27, 0.14, 0.27, 0.035), "Bark", (sx * 0.62, -0.43, sz * 0.62 + 0.135))
    p.add(box(1.2, 0.12, 1.2, 0.03), "Plank", (0, -0.25, 0.6))
    scallop = [(-0.18, 0.12), (-0.18, -0.06), (-0.13, -0.15), (-0.05, -0.19), (0.05, -0.19), (0.13, -0.15), (0.18, -0.06), (0.18, 0.12)]
    for side in range(4):
        a = math.radians(side * 90)
        for i in range(4):
            x = (i - 1.5) * 0.37
            at = (x * math.cos(a) + 0.79 * math.sin(a), 0.1, -x * math.sin(a) + 0.79 * math.cos(a))
            p.add(prism(scallop, 0.05, 0), ("Red", "Cream")[(i + side) % 2], at, (0, side * 90, 0))
    p.finish()


def banner():
    p = Part("Banner")
    bend = lambda x: 0.022 * x * x

    def ribbon(x0, x1, z, half, thick, color, lift=0.0, cut=0.03):
        steps = 12 if x0 == -x1 else 4
        path = [(x, bend(x) + lift - 0.1, z - thick / 2) for i in range(steps + 1) for x in [x0 + (x1 - x0) * i / steps]]
        t = thick / 2
        shape = [(-half, -t + cut), (-half, t - cut), (-half + cut, t), (half - cut, t), (half, t - cut), (half, -t + cut), (half - cut, -t), (cut - half, -t)] if cut else [(-half, -t), (-half, t), (half, t), (half, -t)]
        p.add(sweep(path, lambda i: shape), color)

    ribbon(-2.05, 2.05, 0, 0.62, 0.14, "Red")
    for y in (-0.47, 0.47):
        ribbon(-2.05, 2.05, 0.012, 0.028, 0.03, "Cream", y, 0)
    for s in (-1, 1):
        # 바깥으로 갈수록 한 겹씩 뒤로 접히고 조금씩 올라간다.
        ribbon(s * 1.75, s * 2.75, -0.13, 0.62, 0.12, "Fold", 0.1)
        ribbon(s * 2.55, s * 3.41, -0.24, 0.62, 0.12, "Red", 0.2)
        for y in (-0.47, 0.47):
            ribbon(s * 2.05, s * 2.75, -0.118, 0.028, 0.03, "Cream", y + 0.1, 0)
            ribbon(s * 2.75, s * 3.25, -0.228, 0.028, 0.03, "Cream", y + 0.2, 0)
        p.add(box(0.056, 0.98, 0.03, 0.008), "Cream", (s * 3.24, bend(3.24) + 0.1, -0.228), (0, 0, s * 8))
        # 접힌 안쪽은 그늘진 색이다.
        for x, z, lift, size in ((2.05, -0.1, 0.1, 0.3), (2.75, -0.2, 0.2, 0.3)):
            low = bend(x) + lift - 0.72
            p.add(prism([(0, 0), (-s * size, 0), (0, -0.13)][::s], 0.1, 0.015), "Crimson", (s * x, low + 0.03, z))
        p.add(prism([(-0.42, 0.05), (0.42, 0.13), (0.2, -0.1), (0.05, -0.24), (-0.12, -0.14)] if s > 0 else
                    [(-0.42, 0.13), (0.42, 0.05), (0.12, -0.14), (-0.05, -0.24), (-0.2, -0.1)], 0.1, 0.02),
              "Crimson", (s * 3.02, bend(3.02) - 0.56, -0.3))
        p.sprig((s * 2.08, bend(2) + 0.5, 0.02), 90 - s * 60, 0.34)
        p.add(dome(0.1, 0.08), "Gold", (s * 2.08, bend(2) + 0.5, 0.03))
    # 가운데 천의 앞면 한가운데가 원점이다.
    p.finish(Matrix.Translation((0, 0.1, 0)))


def coin():
    p = Part("Coin")
    p.add(lathe(hoop(0.255, 0.35, 0.07, -0.07, 0.025), 24), "Gold")
    p.add(disc([(0.27, -0.04), (0.27, 0.04)], 24), "Bronze")
    # 겹친 동그라미는 과녁 같아서 HUD 동전처럼 세로 막대를 새긴다. 돌면서 뒷면도 보이므로 양쪽으로 뚫고 나온다.
    p.add(box(0.13, 0.32, 0.14, 0.018), "Shine", (0, 0, 0.07))
    p.finish()


def key():
    p = Part("Key")
    bow = 0.43
    p.add(lathe(hoop(0.2, 0.31, 0.075, -0.075, 0.03), 22), "Gold", (0, bow, 0))
    for x, y in ((-0.33, bow), (0.33, bow), (0, bow + 0.3)):
        p.add(lathe(hoop(0.035, 0.1, 0.055, -0.055, 0.025), 10), "Gold", (x * 0.92, y - (0.03 if x == 0 else 0), 0))
    # 고리 안의 네 잎이 정원 열쇠임을 알린다.
    for a in (45, 135, 225, 315):
        for turn in (0, 180):
            p.add(leaf(0.19, 0.12), "Leaf", (0, bow, 0.01 if turn == 0 else -0.01), (0, turn, a))
    p.add(disc([(0.02, -0.06), (0.06, -0.035), (0.075, 0), (0.06, 0.035), (0.02, 0.06)], 14), "Shine", (0, bow, 0))
    for a in range(4):
        t = math.radians(a * 90)
        p.add(box(0.17, 0.035, 0.04, 0.008), "Bronze", (0.13 * math.cos(t), bow + 0.13 * math.sin(t), 0.02), (0, 0, a * 90))
    stem = [(0.05, -0.8), (0.075, -0.77), (0.075, -0.72), (0.055, -0.69), (0.055, -0.02), (0.1, 0.0), (0.1, 0.05), (0.07, 0.07), (0.12, 0.1), (0.1, 0.15)]
    p.add(disc(stem, 14), "Gold", tilt=(-90, 0, 0))
    p.add(disc([(0.085, -0.14), (0.1, -0.12), (0.1, -0.09), (0.085, -0.07)], 14), "Shine", tilt=(-90, 0, 0))
    bit = [(0, -0.7), (0.3, -0.7), (0.3, -0.6), (0.2, -0.6), (0.2, -0.53), (0.33, -0.53), (0.33, -0.42), (0.18, -0.42), (0.18, -0.34), (0, -0.34)]
    p.add(prism(bit, 0.09, 0.018), "Gold", (0, 0, 0.045))
    # 전체 높이를 1.6으로 맞추고 가운데를 원점에 둔다.
    ys = [v.co.y for v in p.bm.verts]
    scale = 1.6 / (max(ys) - min(ys))
    p.finish(Matrix.Scale(scale, 4) @ Matrix.Translation((0, -(max(ys) + min(ys)) / 2, 0)))


def ring_frame(p, center, inner, outer, depth, grip, sides):
    """나무 고리와 네 방향의 금 집게. 안쪽은 비워 둔다."""
    x, y, z = center
    band = outer - inner
    p.add(lathe(hoop(inner + band * 0.35, outer, depth * 0.4, -depth * 0.5, band * 0.16), sides), "Bark", center)
    p.add(lathe(hoop(inner, inner + band * 0.72, depth * 0.5, -depth * 0.4, band * 0.14), sides), "Wood", center)
    for a in range(4):
        t = math.radians(a * 90)
        r = (inner + outer) / 2 + band * 0.03
        at = lambda r, dz: (x + r * math.cos(t), y + r * math.sin(t), z + dz)
        p.add(box(band * 1.02, grip, depth * 1.24, band * 0.12), "Gold", at(r, depth * 0.62), (0, 0, a * 90))
        p.add(box(band * 0.4, grip * 1.45, depth * 1.12, band * 0.1), "Gold", at(outer - band * 0.18, depth * 0.56), (0, 0, a * 90))
        p.add(dome(band * 0.17, depth * 0.14, 10), "Shine", at(r - band * 0.12, depth * 0.61))


def stones(p, spots):
    """받침 둘레의 둥근 돌. (각도, 거리, 크기)"""
    for a, r, s in spots:
        t = math.radians(a)
        p.add(disc([(s * 0.8, 0), (s, s * 0.35), (s * 0.8, s * 0.8), (s * 0.35, s)], 8), "Stone", (r * math.cos(t), 0, r * math.sin(t)), (-90, a * 3, 0))


SAVE_RING = (0, 1.88, 0)
SAVE_INNER = 0.37


def save_post():
    p = Part("SavePost")
    p.add(disc([(0.5, 0), (0.52, 0.05), (0.52, 0.12), (0.46, 0.17)], 16), "Stone", tilt=(-90, 0, 0))
    p.add(disc([(0.36, 0.15), (0.37, 0.19), (0.37, 0.25), (0.32, 0.29)], 16), "Bark", tilt=(-90, 0, 0))
    p.add(disc([(0.15, 0.27), (0.135, 0.5), (0.12, 1.0), (0.13, 1.36)], 12), "Wood", tilt=(-90, 0, 0))
    # 위쪽 테는 고리 밑 집게를 물어야 틈이 없다.
    for y, r in ((0.29, 0.19), (1.28, 0.175)):
        p.add(disc([(r - 0.025, y), (r, y + 0.025), (r, y + 0.085), (r - 0.025, y + 0.11)], 16), "Gold", tilt=(-90, 0, 0))
    ring_frame(p, SAVE_RING, SAVE_INNER, 0.51, 0.2, 0.17, 24)
    # 고리를 받치는 두 팔. 끝을 나무 고리 속에 묻어야 잘린 면이 안 보인다.
    for s in (-1, 1):
        arm = [(s * 0.06, 1.22, 0), (s * 0.2, 1.27, 0), (s * 0.29, 1.35, 0), (s * 0.31, 1.44, 0), (s * 0.27, 1.52, 0)]
        p.add(sweep(arm, lambda i: [(0.055 * a, 0.05 * b) for a, b in ((-1, -0.5), (-1, 0.5), (-0.5, 1), (0.5, 1), (1, 0.5), (1, -0.5), (0.5, -1), (-0.5, -1))], (0, 0, 1)), "Bark")
    p.sprig((-0.1, 1.35, 0.13), 150, 0.24, 2)
    p.sprig((0.1, 1.35, 0.13), 30, 0.24, 2)
    for a, tall in ((60, 0.3), (118, 0.36), (200, 0.3), (-15, 0.3)):
        t = math.radians(a)
        p.add(leaf(tall, 0.15), "Leaf", (0.4 * math.cos(t), 0.14, 0.4 * math.sin(t)), (0, 0, 62 if math.cos(t) > 0 else 118))
    p.finish()


def save_flag():
    p = Part("SaveFlag")
    wave = lambda x: 0.055 * math.sin(x * 6.2)
    xs = [0.04 + 1.0 * i / 14 for i in range(15)]
    half = lambda x: 0.36 * (1 - 0.82 * ((x - 0.04) / 1.0) ** 1.25)
    p.add(sweep([(x, 0, wave(x)) for x in xs], lambda i: [(a * half(xs[i]), b * 0.018) for a, b in
          ((-1, -0.6), (-1, 0.6), (-0.94, 1), (0.94, 1), (1, 0.6), (1, -0.6), (0.94, -1), (-0.94, -1))]), "Cloth")
    # 기둥에 매인 자리.
    p.add(disc([(0.03, -0.37), (0.045, -0.35), (0.045, 0.35), (0.03, 0.37)], 10), "Cloth", tilt=(-90, 0, 0))
    for s in (1, -1):
        line = [(x, 0, wave(x) + s * 0.022) for x in (0.13, 0.2, 0.32, 0.45, 0.56)]
        p.add(leaf(0, 0.28 * s, line), "Emblem")
        stalk = [(x, 0, wave(x) + s * 0.024) for x in (0.08, 0.11, 0.14)]
        p.add(sweep(stalk, lambda i: [(-0.014, -0.01), (-0.014, 0.01), (0.014, 0.01), (0.014, -0.01)]), "Emblem")
    p.finish()


def guidepost():
    p = Part("Guidepost")
    stones(p, ((20, 0.19, 0.12), (110, 0.2, 0.15), (200, 0.19, 0.13), (290, 0.2, 0.14)))
    p.add(disc([(0.12, 0), (0.105, 0.5), (0.095, 1.68), (0.075, 1.73)], 12), "Bark", tilt=(-90, 0, 0))
    p.add(disc([(0.12, 1.66), (0.135, 1.69), (0.12, 1.75), (0.03, 1.8)], 12), "Gold", tilt=(-90, 0, 0))
    arrow = lambda s: [(-0.5 + s, -0.25 + s), (0.4 - s * 0.2, -0.25 + s), (0.4 - s * 0.2, -0.38 + s * 2), (0.86 - s * 1.5, 0),
                       (0.4 - s * 0.2, 0.38 - s * 2), (0.4 - s * 0.2, 0.25 - s), (-0.5 + s, 0.25 - s), (-0.41 + s, 0)]
    p.add(prism(arrow(0), 0.1, 0.025), "Bark", (0, 1.25, 0.18))
    p.add(prism(arrow(0.05), 0.06, 0.02), "Wood", (0, 1.25, 0.215))
    for x, y, w in ((-0.18, 0.09, 0.3), (0.2, -0.08, 0.34), (-0.12, -0.12, 0.16), (0.42, 0.06, 0.16)):
        p.add(box(w, 0.022, 0.02, 0), "Plank", (x, 1.25 + y, 0.219))
    for y in (0.13, -0.13):
        p.add(dome(0.04, 0.035, 10), "Gold", (0, 1.25 + y, 0.21))
    p.sprig((-0.4, 1.47, 0.2), 70, 0.24)
    p.sprig((0.1, 0.12, 0.17), 60, 0.24, 2)
    p.finish()


def portal():
    p = Part("Portal")
    ring_frame(p, (0, 0, 0), 1.45, 1.9, 0.34, 0.42, 36)
    # 그림에서 네 귀퉁이를 메운 나무판 자리에 잎을 넣었다.
    for a in (45, 135, 225, 315):
        t = math.radians(a)
        p.sprig((1.74 * math.cos(t), 1.74 * math.sin(t), 0.17), a + 90 if math.sin(t) > 0 else a - 90, 0.42, 2)
        p.sprig((1.72 * math.cos(t), 1.72 * math.sin(t), 0.18), a - 90 if math.sin(t) > 0 else a + 90, 0.36, 2)
        p.add(dome(0.09, 0.08, 8), "Red", (1.73 * math.cos(t), 1.73 * math.sin(t), 0.2))
    p.finish()


def preview(path):
    """게임 카메라처럼 앞쪽 조금 위에서 모든 부품을 본다."""
    scene = bpy.context.scene
    spots = {
        "SignBoard": (-5.6, 5.0, 0), "Banner": (1.6, 5.6, 0), "Portal": (7.2, 4.6, 0), "PriceTag": (-0.9, 3.7, 0), "Coin": (1.2, 3.6, 0), "Key": (3.2, 3.5, 0),
        "Stand": (-6.6, 0.5, 1.5), "SavePost": (-3.2, 0, 1.5), "SaveFlag": (-0.9, 1.4, 1.5), "Guidepost": (2.0, 0, 1.5),
    }
    for o in made:
        x, y, z = spots[o.name]
        o.location = (x, -z, y)
    for name, spot, turn in (("Coin", (4.2, 0.8, 1.5), 40), ("Key", (5.4, 1, 1.5), -35), ("PriceTag", (7.6, 0.8, 1.5), -30)):
        copy = bpy.data.objects.new("copy", bpy.data.objects[name].data)
        copy.location = (spot[0], -spot[2], spot[1])
        copy.rotation_euler = (0, 0, math.radians(turn))
        bpy.context.collection.objects.link(copy)
    bpy.ops.mesh.primitive_plane_add(size=60)
    grass = bpy.data.materials.new("Grass")
    next(n for n in grass.node_tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"].default_value = (*linear(0x8CC860), 1)
    bpy.context.object.data.materials.append(grass)
    scene.world = bpy.data.worlds.new("sky")
    background = next(n for n in scene.world.node_tree.nodes if n.type == "BACKGROUND")
    background.inputs[0].default_value = (0.55, 0.72, 0.85, 1)
    background.inputs[1].default_value = 0.8
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 2.8
    sun.rotation_euler = (math.radians(42), math.radians(-24), 0)
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    camera.data.lens = 46
    camera.location = (0.3, -24, 7.5)
    camera.rotation_euler = (Vector((0.3, 0, 3.1)) - camera.location).to_track_quat("-Z", "Y").to_euler()
    for o in (sun, camera):
        bpy.context.collection.objects.link(o)
    scene.camera = camera
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x, scene.render.resolution_y = 3000, 1580
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)


out, *picture = sys.argv[sys.argv.index("--") + 1:]
MATERIALS = []
for name, color in COLORS.items():
    material = bpy.data.materials.new(name)
    shader = next(n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Base Color"].default_value = (*linear(color), 1)
    shader.inputs["Roughness"].default_value = 0.7
    MATERIALS.append(material)
for build in (sign_board, price_tag, stand, banner, coin, key, save_post, save_flag, guidepost, portal):
    build()
print("SAVE_RING", SAVE_RING, SAVE_INNER)
bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, export_texcoords=False, export_animations=False)
if picture:
    preview(picture[0])
