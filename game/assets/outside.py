"""방 바깥의 성. 바닥 밑으로 구름까지 내려가는 축대와 벼랑, 떠 있는 바닥의 부서진 밑면, 안개 속의 먼 성을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/outside.py -- \\
    game/assets/outside.glb [미리보기.png] [만들 모형 이름 ...]

- 부재의 도구와 색은 gothic.py의 것이다. 좌표도 같아서 y가 위, +z가 바깥이다.
- Footing과 FootCorner는 10분의 1, 먼 성(Far...)은 25분의 1 크기로 만든다. 놓는 쪽이 키운다.
- Footing은 너비 8이 되풀이되고, FootCorner의 두 옆면과 이음매가 맞는다. 위는 바닥의 밑면, 아래는 구름 속이다.
- 먼 성의 발치(y=0)는 구름바다의 높이다. 불 켜진 창은 LIT 색 그대로라 셰이더가 알아보고 빛낸다.
"""

import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector, noise

sys.path.insert(0, str(Path(__file__).parent))
import gothic
from gothic import DARK, Part, arch, bent, block, linear, made, peak, preview

# 셰이더는 푸른 기가 도는 색을 바위로, 붉은 색을 벽돌로, 아주 푸른 색을 슬레이트로 보고 무늬를 고른다.
BRICK = (0x97552D, 0xA45C2F, 0xB16B39, 0x854829, 0xAB6233)
TRIM = (0xA77749, 0x9E6C42, 0xB18151, 0x92643C)
ROCK = (0x6A6A78,)
SLATE = (0x24405A, 0x213A54, 0x2A4760, 0x1D344C)
LIT = (1.0, 0.56, 0.17)
WIDE = 8.0


def cube(w, h, d):
    """밑면이 없는 네모난 덩이. 멀리서 보므로 모서리를 깎지 않는다."""
    x, z = w / 2, d / 2
    points = [(-x, 0, -z), (x, 0, -z), (x, 0, z), (-x, 0, z), (-x, h, -z), (x, h, -z), (x, h, z), (-x, h, z)]
    return bent(points, [(4, 7, 6, 5), (3, 2, 6, 7), (2, 1, 5, 6), (1, 0, 4, 5), (0, 3, 7, 4)])


class Outside(Part):
    """실제 크기로 쌓고, 끝에 줄여 낸다. 불 켜진 창은 그늘을 굽지 않는다."""

    def __init__(self, name, scale):
        super().__init__(name)
        self.scale, self.lamps = scale, []

    def window(self, at, turn, wide, tall, lit=None):
        """벽에서 살짝 뜬 뾰족창. 어두운 창은 틀 없이 남긴다."""
        a = wide / 2
        path = arch(a, 0, tall - peak(a, 0, wide * 0.9), wide * 0.9, 2)
        way = Vector((math.sin(turn), 0, math.cos(turn)))
        side = Vector((way.z, 0, -way.x))
        points = [Vector(at) + side * x + Vector((0, y, 0)) + way * 0.12 for x, y in path]
        bm = bent([tuple(p) for p in points], [range(len(points))[::-1]])
        if lit is None:
            lit = random.random() < 0.55
        if lit:
            self.lamps.append([tuple(p) for p in points])
            bm.free()
        else:
            self.add(bm, DARK)

    def finish(self, **how):
        # 휜 네모는 가운데가 면 뒤로 숨어 통째로 어두워진다.
        bmesh.ops.triangulate(self.bm, faces=self.bm.faces)
        self.shadows(False, how.pop("deep"))
        for l in (l for f in self.bm.faces for l in f.loops):
            c = l[self.paint]
            l[self.paint] = (*(min(v, 0.9) for v in c[:3]), 1)
        for points in self.lamps:
            f = self.bm.faces.new([self.bm.verts.new(p) for p in points][::-1])
            # 너무 어두워지면 셰이더가 돌로 본다.
            for l in f.loops:
                l[self.paint] = (*LIT, 1)
        self.bm.transform(Matrix.Scale(1 / self.scale, 4))
        super().finish(glow=True)


def rough(p, scale, seed):
    return noise.fractal(Vector(p) * scale + Vector((seed, seed * 0.7, -seed)), 1.0, 2.1, 4)


def furrowed(p, scale, seed):
    """세로로 갈라진 바위의 결. 0이 골이고 1이 등이다."""
    x, y, z = p
    return 1 - abs(noise.noise(Vector((x * scale + seed, y * scale * 0.28, z * scale - seed)))) * 2 - abs(noise.noise(Vector((x * scale * 2.7, y * scale * 0.9 + seed, z * scale * 2.7)))) * 0.7


def crag(m, points, faces):
    m.add(bent(points, faces), ROCK)


# ---- 축대. 벽돌 벽이 벼랑으로 바뀌며 구름 속까지 벌어진다.

def flare(y):
    """바닥 가장자리에서 벽과 벼랑이 나온 거리"""
    d = -y
    return 0.10 + d * 0.035 + max(d - 9, 0) * 0.24 + max(d - 22, 0) * 0.14


def shelf(y):
    """벼랑은 벽보다 앞으로 나와 턱을 이룬다. 버팀벽이 그 위를 딛고 선다."""
    return -0.5 + 3.1 * min(max((-y - 9.4) / 3.4, 0), 1)


STEPS = [-8.6, -10.2, -11.8, -13.6, -15.8, -18.6, -22, -26, -31, -42]


def ledge(x, y, z):
    """벼랑의 앞뒤 흔들림. 벽 밑에서는 잔잔하다."""
    return (furrowed((x, y, z), 0.34, 3) * 1.5 + rough((x, y, z), 0.12, 8) * 2.4 - 0.4) * min((-y - 7) / 7, 1.0)


def footing(m):
    half = WIDE / 2
    # 벽. 아래로 갈수록 두꺼워진다.
    m.add(bent([(x, y, flare(y)) for y in (0, -6, -14) for x in (-half, half)], [(2, 3, 1, 0), (4, 5, 3, 2)]), BRICK, shade=0.9)
    for y, d, h in ((-0.42, 0.52, 0.42), (-0.70, 0.34, 0.28), (-6.4, 0.24, 0.32)):
        m.add(block(WIDE, h, d + flare(y), 0.06), TRIM, (0, y, 0))
    for k in range(8):
        m.add(block(0.42, 0.62, 0.50, 0.08), TRIM, (-half + 0.5 + k, -1.32, flare(-1)), shade=0.92)
    # 두 버팀벽 사이의 막힌 아치와 좁은 창
    for x in (-2, 2):
        path = arch(1.18, -5.9, -3.3, 1.55, 3)
        bm = bent([(x + px, py, flare(py) + 0.03) for px, py in path], [range(len(path))[::-1]])
        m.add(bm, BRICK, shade=0.66)
        for p, q in zip(path, path[1:]):
            p, q = Vector((*p, 0)), Vector((*q, 0))
            out = Vector((-(q - p).y, (q - p).x, 0)).normalized() * 0.34
            ring = [p, q, q + out, p + out]
            z = flare(p.y) + 0.24
            pts = [(x + v.x, v.y, z) for v in ring] + [(x + v.x, v.y, z - 0.3) for v in (ring[0], ring[1])]
            m.add(bent(pts, [(0, 3, 2, 1), (0, 1, 5, 4)]), TRIM)
    m.window((-2, -5.0, flare(-4.4)), 0, 0.5, 1.7, True)
    m.window((2, -5.0, flare(-4.4)), 0, 0.5, 1.7, False)
    # 단마다 물러나는 버팀벽
    for low, high, wide, deep in ((-24, -8.2, 1.9, 1.9), (-8.2, -3.9, 1.55, 1.25), (-3.9, -1.5, 1.2, 0.7)):
        z0, z1 = flare(max(low, -9)) + deep, flare(high) + deep
        w = wide / 2
        top = high + 0.75
        pts = [(-w, low, 0), (w, low, 0), (w, low, z0), (-w, low, z0), (-w, high, 0), (w, high, 0), (w, high, z1), (-w, high, z1), (-w, top, flare(high)), (w, top, flare(high))]
        m.add(bent(pts, [(3, 2, 6, 7), (2, 1, 5, 6), (0, 3, 7, 4)]), BRICK)
        m.add(bent(pts, [(7, 6, 9, 8), (6, 5, 9), (4, 7, 8)]), TRIM, shade=1.08)
    # 벼랑. 양 끝의 흔들림이 같아 이웃과 이어진다.
    n = 12
    pts = []
    for j, y in enumerate(STEPS):
        for i in range(n + 1):
            t = i / n
            x = -half + WIDE * t
            wild = ledge(x, y, 0) * (1 - t) + ledge(x - WIDE, y, 0) * t
            ragged = noise.noise(Vector((i % n * 1.7, 4, 9))) * 2.4 if j < 2 else 0
            pts.append((x, y + ragged, flare(y) + shelf(y) + wild))
    crag(m, pts, [(j * (n + 1) + i, (j + 1) * (n + 1) + i, (j + 1) * (n + 1) + i + 1, j * (n + 1) + i + 1) for j in range(len(STEPS) - 1) for i in range(n)])


def foot_corner(m):
    """바닥의 모서리(원점)에서 +x와 +z로 벌어지는 귀퉁이"""
    for low, high, extra, colors, shade in ((-14, 0, 0.0, BRICK, 0.9), (-0.42, 0.0, 0.52, TRIM, 1.0), (-0.70, -0.42, 0.34, TRIM, 1.0), (-6.4, -6.08, 0.24, TRIM, 1.0)):
        a, b = flare(low) + extra, flare(high) + extra
        m.add(bent([(a, low, 0), (a, low, a), (0, low, a), (b, high, 0), (b, high, b), (0, high, b)], [(2, 1, 4, 5), (1, 0, 3, 4)]), colors, shade=shade)
        if extra:
            m.add(bent([(0, high, 0), (b, high, 0), (b, high, b), (0, high, b)], [(0, 3, 2, 1)]), colors, shade=shade)
            m.add(bent([(0, low, 0), (a, low, 0), (a, low, a), (0, low, a)], [(0, 1, 2, 3)]), colors, shade=0.5)
    # 귀퉁이를 감싼 여덟모 망루의 밑동
    for low, high, r in ((-24, -9.0, 2.3), (-9.0, -3.2, 1.75), (-3.2, -1.0, 1.35)):
        k = 8
        at = lambda y: flare(max(y, -9)) * 0.75
        pts = [(at(y) + r * math.cos(math.tau * (i + 0.5) / k), y, at(y) + r * math.sin(math.tau * (i + 0.5) / k)) for y in (low, high) for i in range(k)]
        m.add(bent(pts, [(i, i + k, (i + 1) % k + k, (i + 1) % k) for i in range(k)]), BRICK)
        lid = [(at(high) + (r + 0.12) * math.cos(math.tau * (i + 0.5) / k), high, at(high) + (r + 0.12) * math.sin(math.tau * (i + 0.5) / k)) for i in range(k)]
        tip = [(at(high) + (r - 0.45) * math.cos(math.tau * (i + 0.5) / k), high + 0.7, at(high) + (r - 0.45) * math.sin(math.tau * (i + 0.5) / k)) for i in range(k)]
        m.add(bent(lid + tip, [(i, i + k, (i + 1) % k + k, (i + 1) % k) for i in range(k)]), TRIM, shade=1.08)
    n = 6
    pts = []
    for j, y in enumerate(STEPS):
        for i in range(n + 1):
            turn = math.pi / 2 * i / n
            bulge = math.sin(turn * 2)
            ragged = noise.noise(Vector((0, 4, 9))) * 2.4 if j < 2 else 0
            r = flare(y) + shelf(y) + ledge(-WIDE / 2, y, 0) * (1 - bulge) + ledge(math.cos(turn) * 6, y, math.sin(turn) * 6) * bulge
            pts.append((math.cos(turn) * r, y + ragged, math.sin(turn) * r))
    crag(m, pts, [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(len(STEPS) - 1) for i in range(n)])


def broken(m):
    """떠 있는 바닥의 부서진 밑면. 너비와 깊이가 1이고 높이도 1이라, 놓는 쪽이 바닥에 맞춰 늘린다."""
    n = 11
    pts = []
    for j in range(n + 1):
        for i in range(n + 1):
            x, z = i / n - 0.5, j / n - 0.5
            rim = max(abs(x), abs(z)) * 2
            deep = (1 - rim**3) * (0.30 + 0.70 * max(furrowed((x * 9, 0, z * 9), 0.34, 4) + 0.1, 0) * (1 - rim * 0.5))
            shift = 0.05 * (1 - rim) if rim < 1 else 0
            pts.append((x * 0.985 + rough((x, 1, z), 5, 1) * shift, -0.10 - deep * 0.95 if rim < 1 else 0.02, z * 0.985 + rough((x, 7, z), 5, 1) * shift))
    crag(m, pts, [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(n) for i in range(n)])
    # 가장자리에 남은 까치발
    for turn in range(4):
        for k in range(5):
            if random.random() < 0.8:
                w, h = random.uniform(0.05, 0.08), random.uniform(0.10, 0.24)
                bm = block(w, h, 0.05, 0.008)
                m.add(bm, TRIM, tuple(Matrix.Rotation(math.pi / 2 * turn, 3, "Y") @ Vector((-0.4 + k * 0.2 + random.uniform(-0.04, 0.04), -h - 0.02, 0.45))), (0, 90 * turn, 0))


# ---- 먼 성

def tube_(m, x, z, r, y0, y1, colors, sides=8, top=None, shade=1.0):
    top = r if top is None else top
    pts = [(x + q * math.cos(math.tau * (i + 0.5) / sides), y, z + q * math.sin(math.tau * (i + 0.5) / sides)) for y, q in ((y0, r), (y1, top)) for i in range(sides)]
    faces = [(i, i + sides, (i + 1) % sides + sides, (i + 1) % sides) for i in range(sides)]
    m.add(bent(pts, faces), colors, shade=shade)


def spire(m, x, z, r, y, tall, sides=8):
    """처마가 살짝 들린 뾰족지붕과 꼭대기 장식"""
    tube_(m, x, z, r * 1.18, y - 0.1, y + tall * 0.12, SLATE, sides, r * 0.90)
    tube_(m, x, z, r * 0.90, y + tall * 0.12, y + tall, SLATE, sides, 0.06)
    tube_(m, x, z, 0.16, y + tall * 0.96, y + tall * 1.12, TRIM, 4, 0.03)


def tower(m, x, z, r, y0, y1, roof, sides=8, rows=(), crown=True):
    tube_(m, x, z, r, y0, y1, BRICK, sides)
    for y in [y1 - 0.5] + [y0 + (y1 - y0) * t for t in (0.38, 0.7)]:
        tube_(m, x, z, r + 0.32, y, y + 0.7, TRIM, sides, r + 0.45)
        tube_(m, x, z, r + 0.45, y + 0.7, y + 1.0, TRIM, sides, r)
    if crown:
        tube_(m, x, z, r + 0.2, y1 - 2.0, y1, TRIM, sides, r + 0.9, 0.85)
        for i in range(sides):
            a = math.tau * i / sides
            q = (r + 0.7) * math.cos(math.pi / sides)
            m.add(cube(q * 0.42, 1.5, 0.6), TRIM, (x + q * math.cos(a), y1, z + q * math.sin(a)), (0, 90 - math.degrees(a), 0))
    for y in rows:
        for i in range(sides):
            a = math.tau * i / sides
            if random.random() < 0.62:
                q = r * math.cos(math.pi / sides)
                m.window((x + q * math.cos(a), y, z + q * math.sin(a)), math.pi / 2 - a, r * 0.24, r * 0.72)
    if roof:
        spire(m, x, z, r * (1.0 if crown else 1.15), y1 + (0.3 if crown else 0), roof, sides)


def ward(m, a, b, y0, y1, thick=4, step=7.5, window=None, crenels=True):
    """두 점을 잇는 성벽. 버팀벽과 성가퀴, 창의 줄이 있다. 방을 등진 뒷면은 꾸미지 않는다."""
    a, b = Vector((a[0], 0, a[1])), Vector((b[0], 0, b[1]))
    long, way = (b - a).length, (b - a).normalized()
    turn = math.degrees(math.atan2(-way.z, way.x))
    middle = (a + b) / 2
    out = Vector((-way.z, 0, way.x))
    m.add(cube(long, y1 - y0, thick), BRICK, (middle.x, y0, middle.z), (0, turn, 0))
    m.add(cube(long, 0.6, thick + 1.0), TRIM, (middle.x, y1 - 1.4, middle.z), (0, turn, 0))
    count = max(int(long / step), 1)
    if crenels:
        for k in range(int(long / 2.6)):
            p = a + way * (k + 0.5) * long / int(long / 2.6)
            q = p + out * (thick / 2 - 0.3)
            m.add(cube(1.5, 1.5, 0.7), BRICK, (q.x, y1 - 0.02, q.z), (0, turn, 0))
    face = out * thick / 2
    for k in range(count + 1):
        p = a + way * long * k / count + face
        m.add(cube(1.5, (y1 - y0) * 0.55, 2.8), BRICK, (p.x, y0, p.z), (0, turn, 0))
        m.add(cube(1.2, (y1 - y0) * 0.80, 1.5), TRIM, (p.x, y0, p.z), (0, turn, 0), shade=0.9)
    for k in range(count):
        p = a + way * long * (k + 0.5) / count + face
        if window:
            m.window((p.x, window, p.z), math.atan2(out.x, out.z), 1.7, 5.0)


def hall(m, x0, x1, z, deep, y0, y1, ridge, along=True):
    """맞배지붕을 얹은 긴 집. along이면 x로 길다."""
    w, h = (x1 - x0), y1 - y0
    middle = (x0 + x1) / 2
    d = deep / 2
    if along:
        body, tilt = (middle, y0, z), 0
    else:
        body, tilt = (z, y0, middle), 90
    m.add(cube(w, h, deep), BRICK, body, (0, tilt, 0))
    e = 0.7
    roof = [(-w / 2 - e, y1 - e, d + e), (w / 2 + e, y1 - e, d + e), (w / 2 + e, ridge, 0), (-w / 2 - e, ridge, 0), (-w / 2 - e, y1 - e, -d - e), (w / 2 + e, y1 - e, -d - e)]
    m.add(bent(roof, [(0, 1, 2, 3), (5, 4, 3, 2)]), SLATE, (body[0], 0, body[2]), (0, tilt, 0))
    gable = [(-w / 2, y1, d), (-w / 2, y1, -d), (-w / 2, ridge - 0.6, 0), (w / 2, y1, d), (w / 2, y1, -d), (w / 2, ridge - 0.6, 0)]
    m.add(bent(gable, [(0, 2, 1), (3, 4, 5)]), BRICK, (body[0], 0, body[2]), (0, tilt, 0))
    turn = math.radians(tilt)
    way, out = Vector((math.cos(turn), 0, -math.sin(turn))), Vector((math.sin(turn), 0, math.cos(turn)))
    for side in (-1, 1):
        for k in range(int(w / 5)):
            p = Vector((body[0], 0, body[2])) + way * (-w / 2 + (k + 0.5) * w / int(w / 5)) + out * side * d
            m.window((p.x, y0 + h * 0.35, p.z), turn + (0 if side > 0 else math.pi), 1.9, h * 0.5)
            q = p + way * 2.5
            m.add(cube(0.9, h * 0.9, 2.0), TRIM, (q.x, y0, q.z), (0, tilt, 0), shade=0.92)
    return way


def crags(m, points, low=-30, n=26, seed=1):
    """타원 기둥 여럿이 붙은 벼랑. points는 (x, z, 반지름 x, 반지름 z, 윗면의 높이)다."""
    for k, (x, z, rx, rz, y1) in enumerate(points):
        rows = [(y1, 0.84), (y1 - 2, 0.93), (y1 * 0.78, 0.97), (y1 * 0.55, 1.03), (y1 * 0.34, 1.10), (y1 * 0.12, 1.20), (-8, 1.36), (low, 1.7)]
        pts = [(x, y1 + 0.5, z)]
        for j, (y, grow) in enumerate(rows):
            for i in range(n):
                a = math.tau * i / n
                p = (x + math.cos(a) * rx, y, z + math.sin(a) * rz)
                own = 0.88 + furrowed(p, 0.13, seed + k * 7) * 0.17 + rough(p, 0.03, seed + k) * 0.22
                pts.append((x + math.cos(a) * rx * grow * own, y + noise.noise(Vector((a * 2, y, k))) * (2.5 if j else 1.5), z + math.sin(a) * rz * grow * own))
        faces = [(0, 1 + (i + 1) % n, 1 + i) for i in range(n)]
        faces += [(1 + j * n + i, 1 + j * n + (i + 1) % n, 1 + (j + 1) * n + (i + 1) % n, 1 + (j + 1) * n + i) for j in range(len(rows) - 1) for i in range(n)]
        m.add(bent(pts, faces), ROCK)


def far_keep(m):
    """바위산 위의 본성. 성당의 두 종탑과 큰 장미창, 겹겹의 성벽이 층층이 오른다."""
    crags(m, [(0, 0, 50, 30, 26), (-38, 6, 26, 20, 15), (38, 4, 28, 20, 18), (6, -4, 32, 22, 37)])
    # 아래 성벽과 모서리 탑
    ring = [(-58, 12), (-30, 26), (6, 28), (36, 22), (60, 8)]
    for a, b in zip(ring, ring[1:]):
        ward(m, a, b, 2, 27, window=15)
    for k, (x, z) in enumerate(ring):
        tower(m, x, z, (5.2, 4.2, 5.6, 4.2, 5.0)[k], 0, (44, 34, 40, 36, 48)[k], (17, 13, 0, 14, 19)[k], rows=(16, 26, 35)[: 3 if k in (0, 4) else 2])
    # 가운데 성벽
    inner = [(-36, 2), (-14, 14), (24, 14), (44, 0)]
    for a, b in zip(inner, inner[1:]):
        ward(m, a, b, 22, 46, window=33)
    for k, (x, z) in enumerate(inner):
        tower(m, x, z, 4.4, 20, (62, 54, 57, 66)[k], (18, 13, 14, 20)[k], rows=(34, 44, 53))
    # 성당: 본당과 앞의 두 종탑, 장미창
    hall(m, -26, 32, -6, 15, 40, 60, 74)
    hall(m, -8, 14, 8, 15, 40, 62, 77, along=False)
    front = 14.2
    for x in (-4.5, 20.5):
        tower(m, x, 9, 5.0, 38, 84, 27, rows=(52, 63, 73))
    rose = [(8 + 4.6 * math.cos(math.tau * k / 12), 62 + 4.6 * math.sin(math.tau * k / 12), front) for k in range(12)]
    m.add(bent([(8 + 5.6 * math.cos(math.tau * k / 16), 62 + 5.6 * math.sin(math.tau * k / 16), front - 0.05) for k in range(16)], [range(16)]), TRIM)
    m.lamps.append(rose[::-1])
    for k in range(12):
        a = math.tau * k / 12
        m.add(cube(0.34, 4.6, 0.3), TRIM, (8, 62, front + 0.1), (0, 0, math.degrees(a)))
    for x in (3.4, 8, 12.6):
        m.window((x, 44, front), 0, 2.4, 9.5, True)
    # 가장 높은 탑
    tower(m, -14, -8, 6.6, 40, 100, 34, rows=(62, 74, 86, 93))
    tower(m, -21.5, -4, 2.6, 40, 82, 13, 6, rows=(70,))
    tower(m, 33, -8, 4.6, 40, 78, 22, rows=(56, 66))
    for x, z, y, r in ((-46, -4, 40, 2.6), (52, -6, 44, 2.8), (16, -16, 70, 2.4), (28, 18, 50, 2.2), (-24, 10, 52, 2.0)):
        tower(m, x, z, r, 10, y, r * 4.4, 6, rows=(y - 7,))


def far_tower(m):
    """홀로 선 바위 위의 파수탑과 곁채"""
    crags(m, [(0, 0, 13, 11, 22), (9, 3, 9, 8, 13)], n=18)
    tower(m, 0, 0, 5.6, 16, 62, 24, rows=(32, 43, 54))
    tower(m, 7, 2.5, 2.8, 12, 46, 12, 6, rows=(28, 38))
    tower(m, -5.4, 3.2, 2.0, 30, 57, 9, 6, rows=(50,))
    hall(m, 5, 17, 4, 7, 10, 20, 27)


def far_bridge(m):
    """탑과 탑을 잇는 높은 다리. 세 아치가 구름에서 솟는다."""
    span = 22.0
    for k in range(4):
        x = (k - 1.5) * span
        m.add(cube(5.2, 62, 6.4), BRICK, (x, -30, 0))
        for low, w, d in ((-30, 7.6, 9.6), (-30, 6.4, 8.0)):
            top = 14 if w > 7 else 22
            m.add(cube(w, top + 30, d), BRICK, (x, low, 0), shade=0.92)
        m.add(cube(6.0, 1.0, 7.4), TRIM, (x, 30.5, 0))
    for k in range(3):
        x = (k - 1) * span
        a = span / 2 - 2.6
        path = arch(a, 24, 26, a * 1.18, 5)
        top = 42.0
        for z in (-2.9, 2.9):
            pts = [(x + px, py, z) for px, py in path] + [(x + px, top, z) for px, _ in path]
            n = len(path)
            m.add(bent(pts, [(i, i + 1, n + i + 1, n + i) if z > 0 else (i, n + i, n + i + 1, i + 1) for i in range(n - 1)]), BRICK)
        pts = [(x + px, py, z) for z in (-2.9, 2.9) for px, py in path]
        m.add(bent(pts, [(i, i + 1, n + i + 1, n + i) for i in range(n - 1)]), TRIM, shade=0.7)
    for k in range(4):
        m.add(cube(5.4, 11, 5.8), BRICK, ((k - 1.5) * span, 31, 0))
    m.add(cube(span * 3 + 6, 1.0, 7.2), TRIM, (0, 41.6, 0))
    for z in (-3.1, 3.1):
        for k in range(26):
            m.add(cube(1.5, 1.6, 0.6), BRICK, (-34 + k * 2.72, 42.5, z))
    for k in (1, 2):
        tower(m, (k - 1.5) * span, 0, 3.0, 40, 54, 11, 6, rows=(47,))


def far_wall(m):
    """벼랑 끝을 따라 도는 바깥 성벽과 세 탑"""
    crags(m, [(-22, 0, 22, 12, 13), (20, 0, 25, 13, 17)], n=22)
    ward(m, (-38, 3), (0, 6), 4, 30, window=19)
    ward(m, (0, 6), (40, 0), 4, 34, window=22)
    tower(m, -38, 3, 5.0, 0, 46, 18, rows=(20, 31, 39))
    tower(m, 0, 6, 5.8, 0, 42, 0, rows=(22, 32))
    tower(m, 40, 0, 5.2, 0, 56, 21, rows=(24, 36, 47))
    hall(m, 8, 28, -5, 10, 14, 38, 48)
    tower(m, 18, -5, 2.4, 40, 60, 11, 6, rows=(53,))


BUILD = [
    ("Footing", footing, 10, 1.5), ("FootCorner", foot_corner, 10, 1.5), ("Broken", broken, 1, 0.25),
    ("FarKeep", far_keep, 25, 9.0), ("FarTower", far_tower, 25, 8.0), ("FarBridge", far_bridge, 25, 8.0), ("FarWall", far_wall, 25, 8.0),
]

out, *rest = sys.argv[sys.argv.index("--") + 1:]
view = rest.pop(0) if rest and rest[0].endswith(".png") else None
assert not set(rest) - {b[0] for b in BUILD}, "모르는 이름"
bpy.ops.wm.read_factory_settings(use_empty=True)
for name, make, scale, deep in BUILD:
    if not rest or name in rest:
        part = Outside(name, scale)
        make(part)
        part.finish(deep=deep)
bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, export_texcoords=False, export_animations=False,
                          export_vertex_color="ACTIVE", export_active_vertex_color_when_no_material=True)
print("GLB", out, round(Path(out).stat().st_size / 1e6, 2), "MB")
if view:
    preview(view)
