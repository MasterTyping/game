"""정원과 안뜰의 기물. 산울타리, 돌바닥, 분수, 등, 쇠울타리, 풍차, 큰 나무의 껍질을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/courtyard.py -- \\
    game/assets/courtyard.glb [미리보기.png] [만들 모형 이름 ...]

HedgeThin만은 hedge.glb에 따로 굽는다.

좌표와 색을 굽는 법은 gothic.py와 같고 텍스처가 없다. 이어 놓는 것: HedgeRow와 Trail과 Awning은 너비 2, Spears는 너비 1.5, Shaft는 높이 4마다 되풀이된다.
"""

import math
import random
import sys
from pathlib import Path

import bmesh
from mathutils import Matrix, Vector, noise

sys.path.insert(0, str(Path(__file__).parent))
sys.path.insert(0, str(Path(__file__).parent / "dressing"))
from gothic import BRICK, DARK, GOLD, IRON, SLATE, TIMBER, arch, bar, bent, cube, export, finial, foils, mould, peak, stones
from kit import chain, clump, cloth, curve, hoop, lathe, leaf, loft, rock, rope, slim, solid, tube, worn

# 이끼가 낀 잿빛 돌. 벽의 황토 돌틀보다 차가워 마당의 돌로 읽힌다.
STONE = (0x8A8378, 0x7E786F, 0x978E80, 0x74706A)
MOSS = (0x4C5A34, 0x57663A, 0x424F32)
YEW = (0x2C4A2C, 0x35562F, 0x274228, 0x40612F)
IVY = (0x35552C, 0x42632F, 0x2B4829, 0x4F6E33)
BARK = (0x5C4632, 0x67503A, 0x51402F, 0x6F583E)
CRAG = (0x5E646E, 0x6A6F76, 0x535A66, 0x767A7C)
LINEN = (0xB9AC90, 0xAEA186)
CANVAS = (0xA98755,)
WINE = (0x7A2F2C, 0x702A2A)
STRAW = (0xA98A48, 0xB89A55, 0x957A40)
BRASS = (0xA9823A, 0x9A7533)
WHITE = (0xD8D4CC, 0xCCC8C0)


def flat(m, bm, colors, y, **more):
    """벽에 새기는 무늬를 바닥에 눕힌다."""
    m.add(bm, colors, (0, y, 0), (-90, 0, 0), **more)


def slab(points, tall, bevel=0.03):
    n = len(points)
    faces = [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))] + [(k, (k + 1) % n, (k + 1) % n + n, k + n) for k in range(n)]
    return solid([(x, 0, z) for x, z in points] + [(x, tall, z) for x, z in points], faces, bevel, 1)


def leaves(m, spots, colors, size, shade=1.0):
    """(자리, 바깥 방향)마다 접힌 잎 한 장. 잎마다 색이 다르다."""
    out = bmesh.new()
    for at, way in spots:
        way = Vector(way).normalized()
        aim = Vector([random.uniform(-1, 1) for _ in range(3)]) + Vector((0, 0.25, 0))
        aim = (aim - way * aim.dot(way) + way * random.uniform(0.15, 0.5)).normalized()
        side = aim.cross(way).normalized()
        long = size * random.uniform(0.7, 1.25)
        at = Vector(at) - aim * long * 0.4
        q = [out.verts.new(p) for p in (at, at + aim * long * 0.5 + side * long * 0.32, at + aim * long, at + aim * long * 0.5 - side * long * 0.32)]
        out.faces.new(q)
    m.add(out, colors, loose=True, shade=shade)


# ---- 풀과 나무

def hedge_row(m):
    """네모나게 깎은 주목 울타리. 너비 2, 높이 2.2, 두께 1이고 윗면이 고르다."""
    body = cube(2.0, 2.23, 1.0, 0)
    bmesh.ops.subdivide_edges(body, edges=list(body.edges), cuts=3, use_grid_fill=True)
    for v in body.verts:
        # 부딪히는 상자가 비어져 나오지 않게 바깥으로만 부푼다.
        if abs(v.co.x) < 0.98:
            v.co.z += math.copysign(abs(noise.noise(v.co * 3.1)) * 0.07, v.co.z) * (abs(v.co.z) > 0.49)
    m.add(body, YEW[:1], shade=0.7)
    spots = []
    for k in range(640):
        x = random.uniform(-0.98, 0.98)
        if k < 230:
            spots.append(((x, 2.25 + random.uniform(-0.03, 0.02), random.uniform(-0.51, 0.51)), (0, 1, 0)))
        else:
            side = 1 if k % 2 else -1
            y = 2.2 * random.random() ** 0.85
            spots.append(((x, y, side * (0.53 + random.uniform(-0.02, 0.02))), (0, 0.2, side)))
    leaves(m, spots, YEW + (0x567638,), 0.21, 1.15)


def hedge_thin(m):
    """HedgeRow와 크기가 같은 울타리의 잔가지만. 속은 게임이 잎 무늬의 상자로 채우고, 이것은 곧은 윤곽과 모서리를 흩트린다."""
    spots = []
    for k in range(62):
        x, side = random.uniform(-0.98, 0.98), 1 if k % 2 else -1
        if k < 36:
            # 윗모서리
            spots.append(((x, 2.2 + random.uniform(-0.06, 0.04), side * random.uniform(0.40, 0.51)), (random.uniform(-0.4, 0.4), 1, side * random.uniform(0.2, 1.2))))
        elif k < 46:
            spots.append(((x, 2.22, random.uniform(-0.4, 0.4)), (random.uniform(-0.5, 0.5), 1, random.uniform(-0.5, 0.5))))
        else:
            spots.append(((x, 2.1 * random.random(), side * 0.51), (random.uniform(-0.4, 0.4), 0.4, side)))
    leaves(m, spots, YEW + (0x567638,), 0.24, 1.15)


def bower(m):
    """반지름 1쯤의 짙은 잎 더미."""
    core = bmesh.new()
    bmesh.ops.create_icosphere(core, subdivisions=2, radius=0.78)
    m.add(worn(core, 0.12, 2.0), IVY, loose=True, shade=0.5)
    spots = []
    for k in range(260):
        y, a = 1 - 2 * (k + 0.5) / 260, k * 2.39996
        r = math.sqrt(1 - y * y)
        way = Vector((r * math.cos(a), y, r * math.sin(a)))
        spots.append((way * (0.86 + 0.16 * noise.noise(way * 2.3)), way + Vector((0, 0.3, 0))))
    leaves(m, spots, IVY, 0.33, 1.1)


def trail(m):
    """단의 모서리에서 늘어지는 담쟁이. 원점은 윗모서리이고 -y로 처진다."""
    spots = []
    for k in range(9):
        x = -0.93 + 0.2325 * k + random.uniform(-0.05, 0.05)
        long = random.choice((0.25, 0.4, 0.55, 0.85, 1.15)) * random.uniform(0.8, 1.2)
        path = curve([(x, 0.03, -0.18), (x + 0.03, 0.05, 0.03), (x - 0.04, -long * 0.5, 0.09), (x + random.uniform(-0.1, 0.1), -long, 0.06)], 4)
        m.add(tube(path[::2], [0.014, 0.006], 3, 1), BARK)
        for i, p in enumerate(path):
            for _ in range(2 if i % 3 else 1):
                spots.append((p + Vector([random.uniform(-0.09, 0.09) for _ in range(3)]), (random.uniform(-0.3, 0.3), 0.7 if i < 5 else 0.15, 1)))
    leaves(m, spots, IVY, 0.22, 1.15)


def bark(m):
    """큰 나무의 껍질 한 폭. 너비 2.4, 높이 7이고 위아래로 이어진다."""
    columns, rows, points = 13, 22, []
    for j in range(rows + 1):
        y = 7.0 * j / rows
        turn = math.tau * j / rows
        for i in range(columns + 1):
            x = -1.35 + 2.7 * i / columns
            # 굽이치는 이랑. 위아래 끝의 값이 같아야 이어진다.
            wave = x * 5.4 + 0.9 * math.sin(turn) + 0.5 * math.sin(turn * 2 + x)
            ridge = abs(math.sin(wave)) ** 0.7
            knot = 0.05 * math.sin(turn * 5 + x * 9)
            points.append((x + 0.07 * math.sin(turn * 2), y, (0.62 * math.sqrt(max(0, 1 - (x / 1.36) ** 2)) + 0.26 * ridge + knot) - 0.1))
    n = columns + 1
    m.add(bent(points, [(j * n + i, j * n + i + 1, (j + 1) * n + i + 1, (j + 1) * n + i) for j in range(rows) for i in range(columns)]), BARK)
    m.add(hoop(0.24, 0.16, 0.13, 12, 0.03), BARK, (0.35, 2.3, 0.62), (84, 0, 0), (1, 1, 1.5), shade=1.1)
    m.add(lathe([(0.25, 0), (0, 0.02)], 10, wear=0), DARK, (0.35, 2.3, 0.62), (84, 0, 0), (1, 1, 1.5))


def root(m):
    """땅을 기는 뿌리. +z로 6.5 뻗고 밟히지 않게 낮다."""
    for side, long, far in ((0.0, 6.4, 0.3), (0.7, 4.6, 1.5), (-0.6, 5.0, -1.4)):
        path = [(side * 0.4, 0.5, 0), (side * 0.7, 0.16, 1.3), (far * 0.5 + 0.3, 0.08, long * 0.45), (far * 0.8 - 0.2, 0.05, long * 0.75), (far, -0.10, long)]
        bm = tube(path, [0.62, 0.42, 0.26, 0.17, 0.04], 9, 5)
        for v in bm.verts:
            v.co.y = max(-0.1, v.co.y * (0.55 if v.co.z > 0.8 else 1))
        m.add(worn(bm, 0.05, 3), BARK)


def bough(m):
    """줄기에서 자리로 뻗는 가지. +y로 길이 1, 반지름은 0.5가 뿌리다."""
    bm = tube([(0, -0.05, 0), (0.08, 0.25, 0.03), (-0.05, 0.55, -0.04), (0.02, 1.0, 0)], [0.52, 0.40, 0.34, 0.26], 10, 5)
    for v in bm.verts:
        a = math.atan2(v.co.z, v.co.x)
        v.co += Vector((math.cos(a), 0, math.sin(a))) * 0.05 * math.sin(4 * a + v.co.y * 7)
    m.add(bm, BARK)


def crag(m):
    """갈라진 바위 하나. 크기 1."""
    m.add(slim(rock(1.0, 1.0, 1.0, 3, 11, 0.16, 0.5), 260), CRAG)


# ---- 돌

def paver(m):
    """네잎을 새긴 둥근 돌판. 지름 1, 윗면은 y=0.05다."""
    ring = [(0.5 * math.cos(math.tau * k / 16), 0.5 * math.sin(math.tau * k / 16)) for k in range(16)]
    m.add(slab([(x * 0.99, z * 0.99) for x, z in ring], 0.030, 0.006), STONE, shade=0.62)
    # 둘레는 홍예돌, 가운데는 여덟 조각
    for k in range(12):
        a, b = math.tau * (k + 0.03) / 12, math.tau * (k + 0.97) / 12
        m.add(slab([(r * math.cos(t), r * math.sin(t)) for r, t in ((0.375, a), (0.5, a), (0.5, (a + b) / 2), (0.5, b), (0.375, b))], 0.05, 0.008), STONE, shade=random.uniform(0.95, 1.1))
    for k in range(4):
        a = math.tau * k / 4 + 0.03
        m.add(slab([(r * math.cos(t), r * math.sin(t)) for r, t in ((0.02, a + 0.7), (0.36, a), (0.36, a + 0.5), (0.36, a + 1.0), (0.36, a + 1.51))], 0.044, 0.006), STONE, shade=random.uniform(0.95, 1.08))
    flat(m, bar(foils(0, 0, 0.27, 4, 0.5, 5), 0.035, 0.030, 0.052, True), STONE, 0, shade=1.25)
    for k in range(5):
        a = random.uniform(0, 6.3)
        m.add(worn(slab([(0.05 * math.cos(math.tau * i / 7), 0.03 * math.sin(math.tau * i / 7)) for i in range(7)], 0.012, 0.004), 0.01, 20), MOSS, (0.40 * math.cos(a), 0.044, 0.40 * math.sin(a)), (0, a * 57, 0))


def setts(m):
    """금이 가 갈라진 디딤돌. 지름 1, 윗면은 y=0.04다."""
    whole = [((0.48 + 0.05 * math.sin(k * 2.7)) * math.cos(math.tau * k / 9), (0.46 + 0.05 * math.sin(k * 1.9 + 1)) * math.sin(math.tau * k / 9)) for k in range(9)]

    def split(shape, at, turn, gap=0.012):
        """금 하나로 두 조각을 낸다."""
        way = Vector((math.cos(turn), math.sin(turn)))
        halves = []
        for side in (1, -1):
            far = lambda p: side * (Vector(p) - Vector(at)).dot(way) - gap
            out = []
            for p, q in zip(shape, shape[1:] + shape[:1]):
                if far(p) > 0:
                    out.append(p)
                if far(p) * far(q) < 0:
                    out.append(tuple(Vector(p).lerp(Vector(q), far(p) / (far(p) - far(q)))))
            halves.append(out)
        return halves
    left, right = split(whole, (-0.06, 0.02), 0.35)
    pieces = [left, *split(right, (-0.2, 0.10), 1.75)]
    pieces = [pieces[0], pieces[1], *split(pieces[2], (-0.22, -0.2), 0.75)]
    for shape in pieces:
        m.add(worn(slab(shape, 0.04 + random.uniform(-0.008, 0.003), 0.012), 0.004, 9), STONE, shade=random.uniform(0.88, 1.12))


def gate_post(m):
    """울타리 끝을 막는 돌기둥. 너비 1, 높이 2.2에 뾰족한 갓을 쓴다."""
    m.add(cube(1.06, 0.30, 1.06, 0.05), STONE, shade=0.95)
    y = 0.30
    for tall in (0.44, 0.40, 0.42, 0.40):
        m.add(cube(0.94, tall - 0.012, 0.94, 0.03), STONE, (0, y, 0))
        y += tall
    m.add(cube(1.10, 0.13, 1.10, 0.04), STONE, (0, y, 0), shade=1.1)
    for turn in (0, 90, 180, 270):
        t = math.radians(turn)
        path = arch(0.24, 0.45, 1.25, 0.42, 5, 1)
        m.add(bar(path, 0.06, 0.46, 0.51), STONE, (0, 0, 0), (0, turn, 0), shade=1.12)
        m.add(bent([(*p, 0.474) for p in path], [range(len(path))[::-1]]), STONE, (0, 0, 0), (0, turn, 0), shade=0.5)
    m.add(lathe([(0.66, 0), (0.62, 0.05), (0.34, 0.26), (0.20, 0.42), (0.15, 0.50)], 4, 0, 0, turn=45), STONE, (0, y + 0.13, 0), shade=1.05)
    m.add(lathe([(0.09, 0), (0.16, 0.05), (0.09, 0.10), (0.20, 0.20), (0.25, 0.32), (0.20, 0.44), (0.08, 0.52), (0.05, 0.62), (0, 0.70)], 10, 0, 0), STONE, (0, y + 0.58, 0), shade=1.08)


def fountain(m):
    """네잎 못과 두 단의 물동이. 지름 4.4, 못의 턱은 0.5다."""
    outer = foils(0, 0, 2.2, 8, 0.36, 4)
    inner = [(x * 0.86, y * 0.86) for x, y in outer]
    n = len(outer)
    lip = [(1.0, 0.0), (1.0, 0.10), (0.965, 0.14), (0.965, 0.36), (1.0, 0.41), (1.0, 0.49), (0.985, 0.51), (0.875, 0.51), (0.86, 0.48), (0.86, 0.12)]
    points = [(x * k, y, z * k) for k, y in lip for x, z in outer]
    m.add(bent(points, [(j * n + k, (j + 1) * n + k, (j + 1) * n + (k + 1) % n, j * n + (k + 1) % n) for j in range(len(lip) - 1) for k in range(n)]), STONE, loose=True)
    m.add(bent([(x, 0.13, z) for x, z in inner], [range(n)]), CRAG, shade=0.45)
    for k in range(8):
        a = math.tau * (k + 0.5) / 8
        m.add(lathe([(0.17, 0), (0.17, 0.12), (0.12, 0.17), (0.12, 0.42), (0.18, 0.50), (0.18, 0.56), (0.05, 0.66), (0.09, 0.72), (0.0, 0.84)], 6, 0, 0), STONE, (2.0 * math.cos(a), 0, 2.0 * math.sin(a)), shade=1.08)
    # 못 가운데의 기둥과 물동이
    m.add(lathe([(0.62, 0.0), (0.62, 0.22), (0.46, 0.32), (0.30, 0.42), (0.22, 0.60), (0.26, 0.90), (0.20, 1.20), (0.30, 1.32), (0.62, 1.50), (0.92, 1.66), (1.0, 1.78), (0.98, 1.84), (0.88, 1.84), (0.80, 1.74), (0.30, 1.66)], 16, 0, 0.004), STONE, loose=True)
    for k in range(8):
        a = math.tau * k / 8
        m.add(tube([(0.42 * math.cos(a), 1.40, 0.42 * math.sin(a)), (0.80 * math.cos(a), 1.50, 0.80 * math.sin(a)), (1.04 * math.cos(a), 1.72, 1.04 * math.sin(a))], [0.05, 0.06, 0.03], 5, 3), STONE, shade=1.15)
    m.add(lathe([(0.20, 1.66), (0.13, 1.80), (0.11, 2.15), (0.18, 2.24), (0.40, 2.36), (0.50, 2.46), (0.48, 2.51), (0.40, 2.50), (0.12, 2.44)], 12, 0, 0.003), STONE, loose=True)
    finial(m, (0, 2.42, 0), 1.5, STONE)


def roundel(m):
    """문 위의 문장을 두르는 돌테. 반지름 0.85, 앞은 +z다."""
    m.add(lathe([(0.80, 0), (0.80, 0.07), (0, 0.07)], 24, 0, 0), STONE, tilt=(90, 0, 0), shade=0.42)
    ring = [(math.cos(math.tau * k / 24), math.sin(math.tau * k / 24)) for k in range(24)][::-1]
    m.add(mould([(x * 0.72, y * 0.72) for x, y in ring], [(0.02, 0.05), (0.0, 0.16), (0.05, 0.20), (0.09, 0.14), (0.14, 0.17), (0.17, 0.0)], True), STONE, loose=True, shade=1.05)
    m.add(bar(foils(0, 0, 0.70, 4, 0.5, 6), 0.07, 0.06, 0.15, True), STONE, shade=1.15)
    for k in range(4):
        a = math.tau * (k + 0.5) / 4
        m.add(leaf(0.24, 0.2, 0.4, 0.3, 2), BRASS, (0.80 * math.cos(a), 0.80 * math.sin(a), 0.14), (0, 90, math.degrees(a)))


def dial(m):
    """시계탑의 얼굴. 반지름 6, 앞은 +z다."""
    m.add(lathe([(5.0, 0), (5.0, 0.10), (0, 0.10)], 36, 0, 0), LINEN, tilt=(90, 0, 0), shade=0.95)
    ring = lambda r, n=48: [(r * math.cos(math.tau * k / n), r * math.sin(math.tau * k / n)) for k in range(n)][::-1]
    for bm in stones(ring(5.25, 25) + ring(5.25, 25)[:1], 0.0, 0.75, 0.42, 0.05):
        m.add(bm, STONE)
    m.add(mould(ring(5.0), [(0.0, 0.10), (0.0, 0.34), (0.10, 0.44), (0.24, 0.34), (0.28, 0.20)], True), BRASS)
    for r, w in ((3.55, 0.09), (2.0, 0.12)):
        m.add(bar(ring(r), w, 0.09, 0.17, True), BRASS)
    m.add(bar(foils(0, 0, 1.9, 6, 0.42, 5), 0.13, 0.09, 0.18, True), BRASS)
    # 로마 숫자
    for hour, marks in enumerate(("XII", "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI")):
        wide = sum(0.42 if c in "XV" else 0.22 for c in marks)
        x = -wide / 2
        spin = Matrix.Rotation(-math.radians(30 * hour), 4, "Z")
        for c in marks:
            step = 0.42 if c in "XV" else 0.22
            for lean, shift in {"I": ((0, 0),), "V": ((0.13, -0.09), (-0.13, 0.09)), "X": ((0.22, 0), (-0.22, 0))}[c]:
                bm = cube(0.12, 1.05, 0.06, 0)
                bm.transform(spin @ Matrix.Translation((x + step / 2 + shift, 3.78, 0.13)) @ Matrix.Translation((0, 0.52, 0)) @ Matrix.Rotation(lean, 4, "Z") @ Matrix.Translation((0, -0.52, 0)))
                m.add(bm, IRON, shade=0.6)
            x += step
    for k in range(60):
        if k % 5:
            a = math.tau * k / 60
            m.add(cube(0.06, 0.16, 0.04, 0), IRON, (4.86 * math.sin(a), 4.86 * math.cos(a), 0.12), (0, 0, -math.degrees(a)), shade=0.6)


# ---- 쇠와 나무

def pole(m):
    """깃대와 바람개비의 기둥. 높이 4, 꼭대기에 창끝이 달린다. 위아래로 늘여 쓴다."""
    m.add(lathe([(0.26, 0), (0.26, 0.10), (0.17, 0.18), (0.11, 0.34), (0.07, 0.42)], 8, 0, 0), IRON)
    m.add(lathe([(0.055, 0.4), (0.045, 3.75)], 8, 0, 0), IRON)
    for y, r in ((0.62, 0.095), (2.0, 0.085), (3.70, 0.10)):
        m.add(lathe([(0.05, -0.08), (r, -0.03), (r, 0.03), (0.05, 0.08)], 8, 0, 0), BRASS, (0, y, 0))
    m.add(lathe([(0.03, 0), (0.10, 0.12), (0.03, 0.30), (0, 0.42)], 6, 0, 0), BRASS, (0, 3.78, 0))
    for turn in range(0, 360, 90):
        path = [(0.05, 0.60, 0), (0.20, 0.52, 0), (0.24, 0.34, 0), (0.16, 0.28, 0)]
        m.add(tube(path, 0.018, 4, 3), IRON, tilt=(0, turn + 45, 0))


def streamer(m):
    """장대에서 +x로 날리는 제비꼬리 깃발. 길이 2.6, 천은 희다."""
    columns, rows, points = 14, 5, []
    for i in range(columns + 1):
        t = i / columns
        for j in range(rows + 1):
            s = j / rows * 2 - 1
            half = 0.62 - 0.20 * t
            x = 2.6 * t * (1 - 0.24 * (1 - abs(s)) * max(0, t - 0.55) / 0.45)
            points.append((x, s * half - 0.14 * t * t, 0.20 * t * math.sin(t * 7.5 + s * 0.5) + 0.02 * math.sin(s * 9)))
    n = rows + 1
    m.add(bent(points, [(i * n + j, (i + 1) * n + j, (i + 1) * n + j + 1, i * n + j + 1) for i in range(columns) for j in range(rows)]), WHITE)
    # 수놓은 네잎과 단
    for side in (1, -1):
        bm = bar(foils(0.72, -0.01, 0.26, 4, 0.5, 4), 0.06, 0.0, 0.012, True)
        for v in bm.verts:
            t = v.co.x / 2.6
            v.co.z = side * (v.co.z + 0.012) + 0.20 * t * math.sin(t * 7.5 + v.co.y * 0.8)
        m.add(bm, BRASS)
    m.add(tube([(0, 0.66, 0), (0, -0.66, 0)], 0.03, 5, 1), BRASS)


def spears(m):
    """창끝 달린 쇠울타리 한 칸. 너비 1.5, 높이 0.95이고 원점은 바닥 가운데다."""
    for y in (0.16, 0.66):
        m.add(cube(1.5, 0.045, 0.035, 0), IRON, (0, y, 0))
    for k in range(7):
        x = -0.75 + 1.5 * (k + 0.5) / 7
        tall = 0.80 if k % 2 else 0.74
        m.add(lathe([(0.016, 0), (0.016, tall), (0.040, tall + 0.03), (0.030, tall + 0.06), (0.0, tall + 0.16)], 4, 0, 0), IRON, (x, 0, 0))
    m.add(lathe([(0.075, 0), (0.05, 0.08), (0.045, 0.82), (0.075, 0.85), (0.075, 0.89), (0.03, 0.93), (0.06, 0.99), (0, 1.08)], 6, 0, 0), IRON, (-0.75, 0, 0), shade=1.1)


def yard_lamp(m):
    """뜰의 등. 위에서 보므로 바구니가 열려 있고, 유리알은 게임이 (0, 2.8, 0)에 지름 1.3으로 놓는다."""
    m.add(lathe([(0.72, 0), (0.72, 0.12), (0.58, 0.17), (0.58, 0.28), (0.40, 0.36), (0.28, 0.40)], 8, 0, 0), STONE, loose=True)
    m.add(lathe([(0.20, 0.38), (0.13, 0.55), (0.10, 0.9), (0.09, 1.8), (0.15, 1.9), (0.11, 2.0), (0.26, 2.12), (0.30, 2.18), (0.0, 2.2)], 8, 0, 0), IRON)
    m.add(lathe([(0.10, 0), (0.17, 0.05), (0.10, 0.10)], 8, 0, 0), BRASS, (0, 1.15, 0))
    m.add(hoop(0.70, 0.10, 0.05, 20, 0), BRASS, (0, 2.8, 0))
    for turn in range(0, 360, 60):
        m.add(tube([(0.20, 2.15, 0), (0.58, 2.34, 0), (0.74, 2.80, 0), (0.70, 3.10, 0), (0.86, 3.22, 0)], [0.045, 0.04, 0.03], 5, 3), IRON, tilt=(0, turn, 0))
        a = math.radians(turn + 30)
        m.add(tube([(0.10, 1.9, 0), (0.42, 1.80, 0), (0.44, 1.55, 0), (0.28, 1.52, 0)], 0.024, 4, 3), IRON, tilt=(0, turn, 0))


def shaft(m):
    """쇠띠를 두른 여덟모 참나무 기둥. 지름 1, 높이 4이고 위아래로 잇는다."""
    for k in range(8):
        a = math.tau * k / 8
        plan = [(0.48 * math.cos(a + d), 0.48 * math.sin(a + d)) for d in (0.02, math.tau / 8 - 0.02)]
        m.add(slab([(0, 0), *plan], 4.0, 0), TIMBER, shade=random.uniform(1.1, 1.7))
    for y in (0.35, 3.65):
        m.add(hoop(0.455, 0.22, 0.055, 16, 0), IRON, (0, y, 0))
        for k in range(8):
            a = math.tau * (k + 0.5) / 8
            m.add(lathe([(0.045, 0), (0.03, 0.03), (0, 0.04)], 5, 0, 0), IRON, (0.50 * math.cos(a), y, 0.50 * math.sin(a)), (90, 90 - math.degrees(a), 0), shade=1.3)


def sail(m):
    """풍차 날개 하나. +y로 6 뻗고, 살창에 찢긴 돛천이 걸렸다. 앞은 +z다."""
    m.add(lathe([(0.15, 0), (0.12, 3), (0.07, 6)], 6, 0, 0), TIMBER, shade=1.5)
    for y in [1.4 + 0.52 * k for k in range(9)]:
        m.add(cube(1.62, 0.06, 0.06, 0), TIMBER, (0.62, y, 0.03), shade=1.5)
    for x in (-0.16, 0.62, 1.40):
        m.add(cube(0.055, 4.25, 0.05, 0), TIMBER, (x, 1.35, 0.0), shade=1.35)
    # 띠마다 따로 삭아 끝이 너덜너덜하다. 칸마다 바람을 안고 살에서 눌린다. 회색이면 쇠로 보인다.
    for left, right, low, high in ((-0.14, 0.60, 1.45, 5.5), (0.64, 1.38, 1.45, 3.75), (0.64, 1.38, 4.75, 5.5)):
        columns, rows = 7, max(5, round((high - low) / 0.13))
        rags = [random.uniform(-0.05, 0.32) for _ in range(columns + 1)]
        points = []
        for j in range(rows + 1):
            for i in range(columns + 1):
                u, v = i / columns, j / rows
                y = low + (high - low) * v + (rags[i] * (1 - v) ** 6 if low > 4 else -rags[i] * v ** 8)
                points.append((left + (right - left) * u, y, 0.055 + 0.09 * math.sin(u * math.pi) * abs(math.sin((y - 1.43) / 0.52 * math.pi))))
        n = columns + 1
        m.add(bent(points, [(j * n + i, j * n + i + 1, (j + 1) * n + i + 1, (j + 1) * n + i) for j in range(rows) for i in range(columns)]), CANVAS, shade=random.uniform(0.92, 1.05))


def mill_tower(m):
    """멀리 선 풍차. 높이 12에 슬레이트 갓을 얹고, 날개의 축은 (0, 11, 2.5)다."""
    sides = 10
    rings = 16
    for j in range(rings):
        y, r = j * 0.75, 2.7 - 0.055 * j
        for k in range(sides):
            a, b = math.tau * (k + 0.5) / sides, math.tau * (k + 1.5) / sides
            top = r - 0.055
            m.add(bent([(r * math.sin(a), y, r * math.cos(a)), (r * math.sin(b), y, r * math.cos(b)), (top * math.sin(b), y + 0.75, top * math.cos(b)), (top * math.sin(a), y + 0.75, top * math.cos(a))], [(0, 1, 2, 3)]), BRICK, shade=random.uniform(0.8, 1.05))
    for y, r in ((0.0, 2.95), (6.0, 2.42), (11.8, 2.1)):
        m.add(lathe([(r, 0), (r + 0.06, 0.12), (r, 0.34), (r - 0.3, 0.42)], sides, 0, 0, turn=0), STONE, (0, y, 0), loose=True)
    for y, z in ((3.0, 2.44), (7.6, 2.12)):
        path = arch(0.36, 0, 0.8, 0.62, 5, 1)
        m.add(bent([(*p, 0) for p in path], [range(len(path))[::-1]]), (0xE8923A,), (0, y, z + 0.04), (-4, 0, 0), shade=1.6)
        m.add(mould(path, [(0, 0.0), (0, 0.12), (0.12, 0.14), (0.18, 0.0)]), STONE, (0, y, z), (-4, 0, 0))
    for k, (r0, r1, y) in enumerate(((2.55, 2.1, 0.0), (2.18, 1.65, 0.62), (1.72, 1.1, 1.24), (1.16, 0.5, 1.86), (0.56, 0.05, 2.5))):
        m.add(lathe([(r0, 0), (r0 + 0.02, 0.08), (r1, 0.75)], 12, 0, 0), SLATE, (0, 12.1 + y, 0), loose=True)
    finial(m, (0, 15.2, 0), 2.0, GOLD)
    m.add(lathe([(0.30, 0), (0.30, 0.9), (0.42, 0.95), (0.36, 1.15), (0, 1.25)], 8, 0, 0), IRON, (0, 11.0, 1.5), (90, 0, 0))


def vane(m):
    """풍향계의 화살. 길이 5.4, 가리키는 쪽은 +x다."""
    m.add(tube([(-2.2, 0, 0), (2.3, 0, 0)], 0.075, 6, 1), BRASS)
    head = [(2.2, -0.42), (3.1, 0), (2.2, 0.42), (2.42, 0)]
    m.add(solid([(x, y, z) for z in (-0.07, 0.07) for x, y in head], [(0, 1, 2, 3), (7, 6, 5, 4)] + [(k, (k + 1) % 4, (k + 1) % 4 + 4, k + 4) for k in range(4)], 0.02, 1), WINE)
    for side in (1, -1):
        m.add(mould(foils(-1.9, 0, 0.62, 3, 0.5, 6, 180), [(-0.08, 0.0), (-0.06, 0.07), (0.06, 0.07), (0.08, 0.0)], True), BRASS, size=(1, 1, side))
        for s in (1, -1):
            m.add(tube([(-0.6, 0, 0), (-0.2, 0.42 * s, 0), (0.45, 0.40 * s, 0), (0.55, 0.14 * s, 0), (0.32, 0.12 * s, 0)], 0.045, 5, 3), BRASS)
    m.add(lathe([(0.12, -0.5), (0.24, -0.2), (0.30, 0), (0.24, 0.22), (0.10, 0.36), (0.16, 0.50), (0.05, 0.72), (0, 0.95)], 10, 0, 0), BRASS)


def ribs(m):
    """유리 돔의 쇠살. 반지름 1인 반구에 맞는다."""
    for turn in range(0, 180, 30):
        m.add(tube([(math.cos(math.pi * k / 16), math.sin(math.pi * k / 16), 0) for k in range(17)], 0.034, 6, 1), IRON, tilt=(0, turn, 0))
    for up in (0.45, 0.85, 1.2):
        m.add(hoop(math.cos(up) - 0.012, 0.045, 0.045, 32, 0), IRON, (0, math.sin(up), 0))
    # 유리가 벽 위의 돌테와 놋쇠 띠 안에 담긴다.
    m.add(hoop(0.98, 0.13, 0.075, 32, 0), STONE, (0, 0.065, 0))
    m.add(hoop(0.985, 0.035, 0.05, 32, 0), BRASS, (0, 0.15, 0))
    m.add(lathe([(0.12, 0), (0.14, 0.03), (0.05, 0.10), (0.08, 0.17), (0.02, 0.28), (0, 0.42)], 8, 0, 0), BRASS, (0, 0.98, 0))


# ---- 살림

def sacks(m):
    """목을 묶은 곡식 자루 셋."""
    for x, y, z, size, lean in ((-0.48, 0, 0.0, 1.0, 5), (0.50, 0, 0.05, 0.92, -8), (0.04, 0.55, -0.02, 0.86, 14)):
        rings = []
        for r, h in ((0.30, 0.0), (0.46, 0.05), (0.52, 0.22), (0.48, 0.44), (0.36, 0.62), (0.17, 0.74), (0.12, 0.80), (0.20, 0.90), (0.26, 0.97)):
            fold = 0.02 + 0.10 * max(0, h - 0.45)
            rings.append([((r + fold * math.sin(k * 1.9 + h * 3)) * math.cos(math.tau * k / 16), h, (r + fold * math.sin(k * 2.3)) * 0.9 * math.sin(math.tau * k / 16)) for k in range(16)])
        m.add(worn(loft(rings), 0.035, 3), (0xA8906A, 0x9C8460), (x, y, z), (0, x * 90, lean), size, loose=False)
        m.add(hoop(0.125, 0.05, 0.03, 12, 0), WINE, Vector((x, y, z)) + Matrix.Rotation(math.radians(lean), 3, "Z") @ Vector((0, 0.79 * size, 0)), (0, 0, lean), size)
    for k in range(14):
        a = random.uniform(0, 6.3)
        m.add(leaf(0.22, 0.03, 0.3, 0.3, 2), STRAW, (0.9 * math.cos(a), 0.015, 0.45 + 0.2 * math.sin(a)), (0, math.degrees(a), 0))


def bale(m):
    """밧줄로 묶은 둥근 짚단. 반지름 1, 길이 1.9이고 z축으로 눕는다."""
    sides, rows = 40, 9
    points = []
    for j in range(rows + 1):
        z = -0.95 + 1.9 * j / rows
        for k in range(sides):
            a = math.tau * k / sides
            r = 0.965 - (0.05 if j in (0, rows) else 0) + 0.035 * noise.noise((math.cos(a) * 7, math.sin(a) * 7, z * 0.9))
            for tie in (-0.5, 0.5):
                r -= 0.045 * math.exp(-((z - tie) / 0.10) ** 2)
            points.append((r * math.cos(a), r * math.sin(a), z))
    m.add(bent(points, [(j * sides + k, j * sides + (k + 1) % sides, (j + 1) * sides + (k + 1) % sides, (j + 1) * sides + k) for j in range(rows) for k in range(sides)]), STRAW, loose=True)
    for side in (1, -1):
        # 소용돌이로 말린 단면
        coil = [((0.92 - 0.88 * t) * math.cos(t * math.tau * 4), (0.92 - 0.88 * t) * math.sin(t * math.tau * 4), side * 0.95) for t in (k / 72 for k in range(73))]
        m.add(lathe([(0.95, 0), (0, 0.03)], 32, 0, 0.01), STRAW, (0, 0, side * 0.93), (90 * side, 0, 0), shade=0.55, loose=True)
        m.add(tube(coil, 0.055, 5, 1, 0.012), STRAW, loose=True, shade=1.05)
        m.add(tube([(0.94 * math.cos(math.tau * k / 32), 0.94 * math.sin(math.tau * k / 32), side * 0.5) for k in range(33)], 0.05, 5, 1), WINE, shade=1.3)
    out = [((math.cos(a), math.sin(a), random.uniform(-0.9, 0.9)), (math.cos(a), math.sin(a), 0)) for a in (random.uniform(0, 6.3) for _ in range(120))]
    leaves(m, [((x * 0.97, y * 0.97, z), w) for (x, y, z), w in out], STRAW, 0.26, 1.2)


def awning(m):
    """가게의 낡은 차양. 너비 2, 벽에서 +z로 2.4 나오고 0.85 처진다. 원점은 벽에 달린 자리다."""
    wide = 8
    for k in range(wide):
        x0, x1 = -1 + 2 * k / wide, -1 + 2 * (k + 1) / wide
        colors = WINE if k // 2 % 2 == 0 else LINEN
        points = []
        for j in range(9):
            t = j / 8
            y = -0.85 * t - 0.16 * math.sin(math.pi * t)
            for x in (x0, x1):
                points.append((x, y + 0.03 * math.cos(x * math.pi * 4), 2.4 * t))
        m.add(bent(points, [(j * 2, j * 2 + 1, j * 2 + 3, j * 2 + 2) for j in range(8)]), colors, shade=1.0)
        # 부채꼴로 자른 앞자락
        if k % 2 == 0:
            x1 = x0 + 0.5
            edge = [(x1, 0.02)] + [(x0 + 0.25 + 0.25 * math.cos(math.pi * i / 6), -0.20 - 0.17 * math.sin(math.pi * i / 6)) for i in range(7)] + [(x0, 0.02)]
            m.add(bent([(x, y - 0.85, 2.41 + 0.02 * math.sin(x * 9)) for x, y in edge], [range(len(edge))[::-1]]), colors, shade=1.05)
    m.add(tube([(-1, -0.88, 2.38), (1, -0.88, 2.38)], 0.035, 5, 1), IRON)
    m.add(tube([(-0.99, -1.5, 0.02), (-0.99, -1.45, 0.7), (-0.99, -1.15, 1.5), (-0.99, -0.95, 2.3)], [0.045, 0.03], 5, 4), IRON)


def shelf(m):
    """약병을 늘어놓은 선반. 너비 2.6, 놓는 면이 y=0이고 벽은 z=-0.4다."""
    m.add(cube(2.6, 0.10, 0.8, 0.02), TIMBER, (0, -0.10, 0), shade=1.7)
    m.add(cube(2.6, 0.30, 0.05, 0.01), TIMBER, (0, -0.02, -0.37), shade=1.3)
    for x in (-1.1, 1.1):
        m.add(tube([(x, -0.62, -0.38), (x, -0.55, -0.12), (x, -0.32, 0.20), (x, -0.12, 0.30)], 0.03, 5, 3), IRON)
        m.add(tube([(x, -0.12, -0.36), (x, -0.62, -0.36)], 0.035, 5, 1), IRON)
    glass = ((0x7A2F38,), (0x2F6E7A,), (0xA8772C,), (0x4C7A4A,), (0x5E4A86,))
    for k in range(7):
        x, color, r = -1.05 + 0.35 * k, glass[k % 5], random.uniform(0.10, 0.15)
        tall = random.uniform(0.30, 0.52)
        m.add(lathe([(r * 0.8, 0), (r, 0.04), (r, tall * 0.55), (r * 0.35, tall * 0.8), (r * 0.35, tall), (r * 0.5, tall + 0.02)], 8, 0, 0), color, (x, 0, random.uniform(-0.12, 0.12)), shade=1.5)
        m.add(lathe([(r * 0.30, tall), (r * 0.36, tall + 0.07), (0, tall + 0.08)], 6, 0, 0), STRAW, (x, 0, 0))


def litter(m):
    """흩어진 짚더미. 지름 2, 높이 0.35다."""
    m.add(clump(230, (0.95, 0.26, 0.95), lambda: leaf(random.uniform(0.3, 0.55), 0.045, random.uniform(0.2, 0.8), 0.3, 2), up=-0.1, hollow=0.85, core=0.85), STRAW, loose=True)


def alcove(m):
    """벽에 판 작은 벽감. 너비 1.8, 높이 2.6이고 선반은 (0, 0.22, 0.16)이다."""
    path = arch(0.52, 0.22, 1.45, 0.80, 5, 3)
    m.add(bent([(*p, 0.03) for p in path], [range(len(path))[::-1]]), DARK, shade=1.6)
    for bm in stones(path, 0.0, 0.30, 0.20, 0.03):
        m.add(bm, STONE)
    m.add(mould(path, [(0.0, 0.03), (0.0, 0.20), (0.05, 0.27), (0.10, 0.20)]), STONE, shade=1.15)
    m.add(mould([(-0.92, 1.32), (-0.80, 1.40), (0, peak(0.80, 1.45, 1.1) + 0.02), (0.80, 1.40), (0.92, 1.32)], [(0.0, 0.12), (0.0, 0.26), (0.06, 0.30), (0.10, 0.0)]), STONE, shade=1.1)
    m.add(cube(1.76, 0.18, 0.34, 0.03), STONE, (0, 0.03, 0.14), shade=1.08)
    for x in (-0.66, 0.66):
        m.add(lathe([(0.03, 0), (0.10, 0.12), (0.12, 0.20)], 6, 0, 0), STONE, (x, -0.16, 0.12))


def unit(make, size, middle=0.0):
    """장식 배치가 GLB의 크기를 1로 어림하므로, 큰 것은 줄여 두고 게임이 size배로 놓는다."""
    def run(m):
        make(m)
        m.bm.transform(Matrix.Scale(1 / size, 4) @ Matrix.Translation((0, -middle, 0)))
    return run


def rug(m):
    """단이 해진 둥근 깔개. 지름 2, 납작하다. 겹마다 무늬가 다르다."""
    for r, y, colors, waves in ((1.0, 0.006, WINE, 0), (0.93, 0.009, BRASS, 0), (0.89, 0.012, (0x2E3A52, 0x2A3449), 0), (0.66, 0.015, BRASS, 12), (0.62, 0.018, WINE, 12), (0.36, 0.021, BRASS, 4), (0.32, 0.024, (0x2E3A52,), 4)):
        n = 96
        ring = [(r * (1 + (0.09 if waves else 0) * math.cos(waves * math.tau * k / n)) * math.cos(math.tau * k / n), y, r * (1 + (0.09 if waves else 0) * math.cos(waves * math.tau * k / n)) * math.sin(math.tau * k / n)) for k in range(n)]
        m.add(bent(ring + [(0, y, 0)], [((k + 1) % n, k, n) for k in range(n)]), colors)
    for k in range(12):
        a = math.tau * (k + 0.5) / 12
        flat(m, bar(foils(0.78 * math.cos(a), 0.78 * math.sin(a), 0.07, 4, 0.5, 2), 0.018, 0.012, 0.016, True), LINEN, 0)


export([
    ("HedgeRow", hedge_row, {"wall": False, "deep": 0.3}), ("HedgeThin", hedge_thin, {"wall": False, "deep": 0.3}), ("Bower", bower, {"wall": False, "deep": 0.4}), ("Trail", trail, {"wall": False, "deep": 0.25}),
    ("Bark", unit(bark, 3.5, 3.5), {"wall": False, "deep": 0.17}), ("Root", root, {"wall": False, "deep": 0.4}), ("Bough", bough, {"wall": False, "deep": 0.3}), ("Crag", crag, {"wall": False, "deep": 0.3}),
    ("Paver", paver, {"wall": False, "deep": 0.05}), ("Setts", setts, {"wall": False, "deep": 0.05}), ("GatePost", gate_post, {"wall": False, "deep": 0.3}),
    ("Fountain", unit(fountain, 2.2), {"wall": False, "deep": 0.25}), ("Roundel", roundel, {"deep": 0.2}), ("TowerDial", unit(dial, 6), {"deep": 0.09}),
    ("Pole", pole, {"wall": False, "deep": 0.15}), ("Streamer", streamer, {"wall": False, "deep": 0.3}), ("Spears", spears, {"wall": False, "deep": 0.15}), ("YardLamp", yard_lamp, {"wall": False, "deep": 0.3}),
    ("Shaft", shaft, {"wall": False, "deep": 0.2}), ("Sail", sail, {"wall": False, "deep": 0.3}), ("MillTower", unit(mill_tower, 8), {"wall": False, "deep": 0.08}), ("Vane", vane, {"wall": False, "deep": 0.2}), ("Ribs", ribs, {"wall": False, "deep": 0.1}),
    ("Sacks", sacks, {"wall": False, "deep": 0.4}), ("Bale", bale, {"wall": False, "deep": 0.2}), ("Awning", awning, {"wall": False, "deep": 0.4}), ("Shelf", shelf, {"wall": False, "deep": 0.3}), ("Rug", rug, {"glow": True}), ("Litter", litter, {"wall": False, "deep": 0.3}), ("Alcove", alcove, {"deep": 0.4}),
])
