"""수정 온실의 소품 16종. 만드는 법과 실행하는 법은 kit.py의 머리말에 있다."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

# 바닥이 청록이고 벽이 보라라서 황동, 붉은 흙, 노란 이끼 같은 따뜻한 색으로 띄운다.
STONE = paint("stone", 0x544A6E, 0xA0959C, 0xEADCC0, over=MOSS, amount=0.28)
TILE = paint("stone", 0x2A4F5C, 0x6BA39A, 0xC8E4C8, over=MOSS, amount=0.22)
SOIL = paint("bark", 0x231A24, 0x4A3630, 0x7E6248, over=MOSS, amount=0.34)
WOOD = paint("wood", 0x3A2432, 0x8A5A3C, 0xD9A868)
BRASS = paint("metal", 0x4A2A24, 0xB07A34, 0xFFE09A)
COPPER = paint("metal", 0x4A2030, 0xB8603C, 0xFFC08C, over=(0x1F5A5A, 0x4FA08C, 0xA8DCC0), amount=0.12)
TIN = paint("metal", 0x2C3850, 0x7088A0, 0xDCE6E0)
IRON = paint("metal", 0x1C1A2E, 0x48465C, 0xB4A48C)
WHITE = paint("metal", 0x5A6484, 0xB4BEBC, 0xF0E8D4)
CLAY = paint("ceramic", 0x6A2A34, 0xC2643C, 0xF4B47C)
GLAZE = paint("ceramic", 0x1C3C5C, 0x2F8C94, 0xB0E8D0)
CREAM = paint("ceramic", 0x7A5C6A, 0xD8BC98, 0xF2E6C8)
FERN = paint("leaf", 0x123E3A, 0x3C8A3C, 0xBCDC58)
IVY = paint("leaf", 0x18403E, 0x3F8848, 0xB4D064)
SAGE = paint("leaf", 0x244A56, 0x5C9C78, 0xC8DCA0)
CACTUS = paint("leaf", 0x173F40, 0x3E8C56, 0xA8D47C)
STEM = paint("bark", 0x33231F, 0x6E5034, 0xB49460)
ROOT = paint("bark", 0x3A2838, 0x866448, 0xD0AC78, over=MOSS, amount=0.22)
TWINE = paint("rope", 0x5A3E34, 0xB08A58, 0xE8CC94)
ROSE = paint("petal", 0x9C2C68, 0xF07CA8, 0xFFDCD8)
PEACH = paint("petal", 0xC05458, 0xF8AC7C, 0xFFECC4)
LILAC = paint("petal", 0x6C4CB0, 0xBC9CEC, 0xF8E8F8)
PINKGEM = paint("petal", 0x7440A0, 0xDC90CC, 0xFFE8F0)
SEAGEM = paint("petal", 0x3C5CA0, 0x84C8CC, 0xEEFCEC)
PANE = paint("glass", 0x2C6C9C, 0x6CC0CC, 0xE4F8EC)
ROSEPANE = paint("glass", 0x7C3C94, 0xD87CB4, 0xFCDCE4)
WATER = paint("glass", 0x145468, 0x2C98A0, 0xB4F0E0)
LAMP = paint("glow", 0xF08C48, 0xFFCC78, 0xFFF0C4)
CAPS = paint("petal", 0x1C5C8C, 0x44C4BC, 0xE8FFDC)
GILL = paint("petal", 0x2A7C90, 0x9CF0DC, 0xF4FFEC)
STALK = paint("ceramic", 0x5C5C84, 0xC4CCC4, 0xF4F0DC)
SPINE = paint("rope", 0xC8B08C, 0xF0E4C0, 0xF8F0DC)
DRY = paint("leaf", 0x5C3438, 0xB0703C, 0xE8C878)


# ---- 여러 모형이 함께 쓰는 조각

def laid(bm, at, aim, face=UP):
    """+z로 뻗은 것을 aim으로 돌리고, 위(+y)가 face 쪽을 보게 한다."""
    z = Vector(aim).normalized()
    y = Vector(face) - z * Vector(face).dot(z)
    y = y.normalized() if y.length > 1e-3 else Vector((0, 0, 1))
    bm.transform(Matrix.Translation(at) @ Matrix((y.cross(z), y, z)).transposed().to_4x4())
    return bm


def lucky(bm, value=None):
    _, luck, _ = layers(bm)
    value = random.uniform(0.05, 1) if value is None else value
    for v in bm.verts:
        v[luck] = value
    return bm


def moved(m, start, at=(0, 0, 0), tilt=(0, 0, 0), size=1.0):
    """start번째부터의 정점을 한 묶음으로 옮긴다. 여러 재질로 된 화분이나 물뿌리개를 놓을 때 쓴다."""
    _, _, soft = layers(m.bm)
    turn = Matrix.Identity(4)
    for angle, axis in zip(tilt, "XYZ"):
        turn = Matrix.Rotation(math.radians(angle), 4, axis) @ turn
    for v in list(m.bm.verts)[start:]:
        v.co = Vector(at) + turn @ (v.co * size)
        v[soft] = turn.to_3x3() @ v[soft]


def gem(r, h, sides=6):
    """끝이 비스듬한 수정 기둥. petal로 칠하면 뿌리에서 끝으로 맑아진다. 면마다 밝기가 다르고 모서리가 빛난다."""
    lean = Vector((random.uniform(-0.3, 0.3) * r, 0, random.uniform(-0.3, 0.3) * r))
    angles = [math.tau * (k + random.uniform(-0.22, 0.22)) / sides for k in range(sides)]
    def ring(size, y, rough=0.0):
        return [Vector((r * size * math.cos(a), y + rough * h * math.cos(a * 2 + lean.x * 50), r * size * math.sin(a))) for a in angles]
    bm = loft([ring(0.72, -0.04), ring(1, h * 0.55), ring(0.88, h * 0.76, 0.07), [p + lean for p in ring(0.10, h)]])
    edge = r * 0.10
    bmesh.ops.bevel(bm, geom=[e for e in bm.edges if e.is_manifold and e.calc_face_angle() > 0.2], offset=edge, segments=1, affect="EDGES", clamp_overlap=True)
    bmesh.ops.split_edges(bm, edges=bm.edges)
    grain, luck, _ = layers(bm)
    for f in bm.faces:
        thin = min(e.calc_length() for e in f.edges) < edge * 1.5 and f.calc_area() < r * h * 0.12
        own = 0.98 if thin else random.uniform(0.05, 0.75)
        for v in f.verts:
            v[luck], v[grain] = own, (max(v.co.y, 0) / h, v.co.x / r * 0.3, 0)
    return bm


def gems(m, spots, coats):
    """(x, z, 반지름, 높이, 기운 도)의 수정들. 가운데에서 바깥으로 기운다."""
    for k, (x, z, r, h, lean) in enumerate(spots):
        m.add(gem(r, h), coats[k % len(coats)], at=(x, 0, z), tilt=(lean, math.degrees(math.atan2(x, z)), 0))


def bloom(size, rows=((5, 12, 1.0), (5, 42, 0.78), (4, 68, 0.52))):
    """+y를 보는 겹꽃. rows는 (꽃잎 수, 세운 도, 크기)."""
    out = bmesh.new()
    layers(out)
    for i, (count, lift, scale) in enumerate(rows):
        for k in range(count):
            long = size / 2 * scale * random.uniform(0.9, 1.1)
            bm = lucky(leaf(long, long * 1.05, bend=-0.35, fold=0.22, steps=2, tip=long * 0.35, round=0.62), 0.15 + 0.75 * random.random())
            bm.transform(Matrix.Translation((0, 0.012 * i * size * 8, 0)) @ Matrix.Rotation(math.tau * (k + i * 0.5) / count, 4, "Y") @ Matrix.Rotation(-math.radians(lift), 4, "X"))
            merge(out, bm)
    return out


# 작거나 여럿이 모여 피는 꽃
SIMPLE = ((5, 16, 1.0), (4, 56, 0.66))


def flower(m, at, way, coat, size, rows=((5, 12, 1.0), (5, 42, 0.78), (4, 68, 0.52)), heart=None):
    turn = UP.rotation_difference(Vector(way)).to_matrix().to_4x4()
    bm = bloom(size, rows)
    bm.transform(Matrix.Translation(at) @ turn)
    m.add(bm, coat)
    if heart:
        bm = lathe(rounded([(size * 0.13, 0), (size * 0.12, size * 0.08), (0, size * 0.14)], 2), 7, 0, 0)
        bm.transform(Matrix.Translation(at) @ turn)
        m.add(bm, heart)


def grass(m, at, count=7, tall=0.22, coat=FERN):
    for k in range(count):
        blade = leaf(tall * random.uniform(0.6, 1.1), 0.03, bend=random.uniform(0.3, 0.9), fold=0.5, round=0.3)
        m.add(blade, coat, at=at, tilt=(random.uniform(-86, -62), k * 360 / count + random.uniform(-20, 20), 0))


def ivy(m, path, every=0.06, size=0.09, out=(0, 0, 1), thick=0.011, coat=IVY, bark=STEM):
    """줄기와 번갈아 난 잎. out은 표면에서 바깥으로 향하는 쪽이다."""
    m.add(tube(path, [thick, thick * 0.45], 4, 3), bark)
    leaves, left, side = bmesh.new(), 0.0, 1
    layers(leaves)
    points = curve(path, 8)
    out = Vector(out)
    for a, b in zip(points, points[1:]):
        way = (b - a).normalized()
        left += (b - a).length
        if left > every:
            left, side = 0, -side
            big = size * random.uniform(0.7, 1.25)
            aim = way.cross(out) * side + way * random.uniform(-0.2, 0.7) + out * random.uniform(0.1, 0.6) - UP * 0.25
            merge(leaves, laid(lucky(leaf(big, big * 0.85, bend=0.6, fold=0.25, steps=3, round=0.36)), b, aim, out + UP * 0.5))
    m.add(leaves, coat)


def frond(m, path, wide, count=20, coat=FERN, thick=0.012):
    """길을 따라 양쪽으로 작은 잎이 난 고사리 잎. 뿌리에서 1/6까지는 줄기만 있다."""
    m.add(tube(path, [thick, thick * 0.3], 4, 2), coat)
    out = bmesh.new()
    layers(out)
    points = curve(path, 12)
    own = random.uniform(0.1, 0.7)
    for k in range(count):
        t = (k + 0.5) / count
        place = (0.14 + 0.85 * t) * (len(points) - 1)
        i = min(int(place), len(points) - 2)
        at = points[i].lerp(points[i + 1], place - i)
        way = (points[i + 1] - points[i]).normalized()
        flat = way.cross(UP).normalized()
        top = flat.cross(way)
        long = wide * math.sin(math.pi * (0.16 + 0.80 * t)) ** 0.8 * random.uniform(0.9, 1.1)
        for side in (-1, 1):
            aim = flat * side + way * (0.35 + 0.5 * t) - top * 0.05
            merge(out, laid(lucky(leaf(long, wide * 0.30 * max(1, 20 / count * 0.72), bend=0.45, fold=0.3, steps=2, round=0.35), min(1, own + 0.3 * random.random())), at, aim, top))
    m.add(out, coat)


def arc(angle, reach, rise, drop):
    """뿌리에서 솟아 angle(도)쪽으로 휘어 처지는 길."""
    a = math.radians(angle)
    return [(math.sin(a) * reach * u, y, math.cos(a) * reach * u) for u, y in ((0.03, 0), (0.18, rise * 0.55), (0.48, rise), (0.80, rise * 0.94 - drop * 0.35), (1.0, rise - drop))]


def bush(m, at, spread, count, size, coat):
    m.add(clump(count, spread, lambda: leaf(size * random.uniform(0.8, 1.2), size * 0.62, bend=0.7, fold=0.3, steps=3, round=0.42), core=0.62), coat, at=at)


def pot(m, r, h, coat, band=None):
    """원점에 선 화분. 흙은 h의 0.88에 있다."""
    m.add(lathe([(r * 0.62, 0), (r * 0.70, h * 0.08), (r * 0.92, h * 0.68), (r * 0.95, h * 0.74), (r * 1.08, h * 0.76), (r * 1.10, h * 0.95), (r * 1.04, h), (r * 0.94, h), (r * 0.92, h * 0.84)], 14, 0, 0.005), coat)
    m.add(lathe([(0, h * 0.82), (r * 0.94, h * 0.82), (r * 0.9, h * 0.88), (0, h * 0.92)], 9, 0, 0.012), SOIL)
    if band:
        m.add(hoop(r * 0.845, h * 0.13, r * 0.055, 14, 0.003), band, at=(0, h * 0.44, 0))


def pane(points, coat, m, thick=0.018):
    """한 평면의 점들로 만든 유리. z로 두께를 준다."""
    n = len(points)
    front = [(x, y, z + thick / 2) for x, y, z in points] + [(x, y, z - thick / 2) for x, y, z in points]
    m.add(grained(solid(front, [range(n), range(2 * n - 1, n - 1, -1), *((k, k + n, (k + 1) % n + n, (k + 1) % n) for k in range(n))], 0.004, 1)), coat)


# ---- 모형

def crystal_cluster(m):
    m.add(slim(rock(0.92, 0.26, 0.66, 4, 13, 0.16), 420), STONE, tilt=(0, 12, 0))
    m.add(rock(0.26, 0.17, 0.24, 2), STONE, at=(0.42, 0, 0.24), tilt=(0, 50, 0))
    # 부서지는 수정 벽과 달리 낮고 연하고, 돌 위에 부채처럼 벌어진다.
    gems(m, [(0.0, -0.05, 0.105, 0.62, 4), (-0.15, 0.03, 0.085, 0.50, 20), (0.16, 0.0, 0.09, 0.44, 24), (0.05, 0.14, 0.07, 0.36, 30), (-0.27, 0.08, 0.06, 0.34, 40),
             (0.30, 0.09, 0.055, 0.30, 44), (-0.10, 0.20, 0.05, 0.27, 40), (0.20, 0.20, 0.045, 0.25, 48), (-0.22, -0.12, 0.06, 0.40, 28), (0.22, -0.14, 0.06, 0.38, 28), (-0.07, 0.10, 0.06, 0.42, 16), (0.10, 0.07, 0.065, 0.50, 14), (0.0, 0.25, 0.04, 0.20, 50)],
         [PINKGEM, PINKGEM, SEAGEM, PINKGEM])
    for x, z, h in ((-0.42, 0.26, 0.16), (-0.36, 0.33, 0.11), (0.10, 0.40, 0.12)):
        m.add(gem(0.032, h, 5), PINKGEM, at=(x, 0, z), tilt=(random.uniform(10, 35), random.uniform(0, 360), 0))
    grass(m, (-0.44, 0, 0.10), 7, 0.20)
    grass(m, (0.30, 0, 0.34), 6, 0.17)


def crystal_spire(m):
    # 화분에서 받침대에 묶어 기르는 수정이라 길을 막는 수정과 헷갈리지 않는다.
    pot(m, 0.37, 0.50, GLAZE, CREAM)
    for k in range(8):
        a = math.tau * k / 8
        m.add(rivets([(math.sin(a) * 0.33, 0.22, math.cos(a) * 0.33)], 0.022, (math.sin(a), 0, math.cos(a))), BRASS)
    m.add(hoop(0.40, 0.045, 0.018, 22), BRASS, at=(0, 0.43, 0))
    start = len(m.bm.verts)
    gems(m, [(0.0, 0.0, 0.15, 1.25, 3), (-0.12, 0.08, 0.095, 0.86, 9), (0.14, 0.04, 0.10, 0.70, 13), (0.04, 0.17, 0.075, 0.50, 20), (-0.20, -0.05, 0.07, 0.50, 24),
             (0.21, -0.09, 0.065, 0.42, 28), (-0.13, 0.21, 0.05, 0.30, 34), (0.17, 0.19, 0.05, 0.32, 36)], [PINKGEM, SEAGEM, PINKGEM])
    moved(m, start, (0, 0.42, 0))
    for x, lean in ((-0.27, -3), (0.27, 4)):
        m.add(box(0.045, 1.05, 0.045, 0.008, 0.008, 4, axis=1), WOOD, at=(x, 0.38, -0.10), tilt=(4, 0, lean))
    for y in (0.86, 1.16):
        m.add(rope([(-0.29, y, -0.08), (-0.16, y - 0.01, 0.16), (0.02, y, 0.21), (0.17, y + 0.01, 0.15), (0.30, y, -0.08), (0.0, y, -0.19), (-0.29, y, -0.08)], 0.014, 6, 3), TWINE)
    ivy(m, [(-0.30, 0.44, 0.10), (-0.40, 0.42, 0.18), (-0.41, 0.28, 0.20), (-0.36, 0.12, 0.24), (-0.42, 0.02, 0.30)], 0.05, 0.10, (-0.5, 0, 0.8))
    ivy(m, [(0.26, 0.45, 0.22), (0.31, 0.44, 0.31), (0.30, 0.30, 0.30), (0.24, 0.18, 0.28)], 0.05, 0.09, (0.5, 0, 0.8))


def glass_cloche(m):
    # 놋쇠 꽃 탁자
    m.add(lathe([(0, 0.44), (0.36, 0.44), (0.40, 0.46), (0.40, 0.50), (0, 0.51)], 24, 0, 0.004), WOOD)
    m.add(hoop(0.395, 0.05, 0.015, 16), BRASS, at=(0, 0.475, 0))
    for k in range(3):
        a = math.radians(120 * k + 30)
        x, z = math.sin(a), math.cos(a)
        m.add(tube([(x * r, y, z * r) for r, y in ((0.26, 0.45), (0.33, 0.33), (0.20, 0.18), (0.30, 0.04), (0.37, 0.02), (0.37, 0.06))], [0.020, 0.016, 0.022], 6, 3), BRASS)
    m.add(hoop(0.20, 0.025, 0.014, 18), BRASS, at=(0, 0.18, 0))
    # 종 모양의 살. 유리는 투명하게 그릴 수 없어 몇 칸만 끼운다.
    shape = [(0.315, 0.52), (0.315, 0.78), (0.27, 0.94), (0.16, 1.05), (0.03, 1.09)]
    for k in range(8):
        a = math.tau * (k + 0.5) / 8
        m.add(tube([(math.sin(a) * r, y, math.cos(a) * r) for r, y in shape], 0.011, 5, 2), BRASS)
    m.add(hoop(0.305, 0.05, 0.028, 16), BRASS, at=(0, 0.535, 0))
    m.add(hoop(0.305, 0.022, 0.020, 16), BRASS, at=(0, 0.78, 0))
    m.add(lathe(rounded([(0.03, 1.07), (0.055, 1.10), (0.02, 1.13), (0.05, 1.18), (0.0, 1.22)], 3), 12, 0, 0), BRASS)
    for k, low, high in ((2, 0, 1), (3, 0, 2), (4, 0, 3), (5, 0, 2), (6, 1, 2), (1, 0, 1)):
        a, b = math.tau * (k - 0.5) / 8, math.tau * (k + 0.5) / 8
        rows = [[(math.sin(t) * r * 0.985, y, math.cos(t) * r * 0.985) for t in (a, b)] for r, y in shape[low:high + 1]]
        for (p, q), (s, t) in zip(rows, rows[1:]):
            mid = Vector([sum(c) / 4 for c in zip(p, q, s, t)])
            inner = [Vector(c) - Vector((mid.x, 0, mid.z)) * 0.03 for c in (p, q, t, s)]
            m.add(grained(solid([*map(Vector, (p, q, t, s)), *inner], [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)])), PANE)
    # 안에서 자라는 수정꽃
    m.add(rock(0.36, 0.12, 0.34, 3), paint("stone", 0x2A3A34, 0x5C7A40, 0xA8B45C, over=MOSS, amount=0.8), at=(0, 0.51, 0))
    m.add(tube([(0.02, 0.56, 0), (-0.03, 0.68, 0.03), (0.02, 0.80, 0.06)], [0.014, 0.009], 6), FERN)
    flower(m, (0.02, 0.80, 0.07), (0.1, 0.8, 0.75), ROSE, 0.30, heart=LAMP)
    for a, y in ((60, 0.60), (190, 0.62), (300, 0.66), (0, 0.58)):
        m.add(leaf(0.18, 0.09, 0.6, 0.3), FERN, at=(0, y, 0.02), tilt=(-35, a, 0))
    for x, z, h in ((0.16, 0.10, 0.17), (-0.15, 0.12, 0.13), (0.10, 0.17, 0.10)):
        m.add(gem(0.032, h), PINKGEM, at=(x, 0.55, z), tilt=(18, math.degrees(math.atan2(x, z)), 0))
    ivy(m, [(0.32, 0.53, 0.18), (0.42, 0.50, 0.22), (0.40, 0.34, 0.24), (0.33, 0.20, 0.22), (0.38, 0.06, 0.26)], 0.05, 0.085, (0.7, 0, 0.7))


def planter_box(m):
    for k in range(3):
        # 벽에 붙는 뒤판은 보이지 않아 만들지 않는다.
        m.add(plank(1.24, 0.125, 0.035, 0.010, 0.010, 3), WOOD, at=(-0.62, 0.125 + 0.13 * k, 0.21), tilt=(90, 0, random.uniform(-0.8, 0.8)))
    for x in (-0.61, 0.61):
        m.add(box(0.035, 0.40, 0.40, 0.010, 0.008, 1, axis=2), WOOD, at=(x, 0.12, 0))
        for z in (-0.20, 0.215):
            m.add(box(0.085, 0.56, 0.085, 0.014, 0.008, 1, axis=1), WOOD, at=(x, 0, z))
            m.add(lathe(rounded([(0.035, 0), (0.055, 0.035), (0.03, 0.075), (0, 0.09)], 2), 8, 0, 0), BRASS, at=(x, 0.55, z))
        for y in (0.13, 0.40):
            m.add(box(0.15, 0.045, 0.014, 0.004, 0.002), BRASS, at=(x * 0.93, y, 0.262))
            m.add(rivets([(x * 0.93 - 0.05, y + 0.022, 0.268), (x * 0.93 + 0.05, y + 0.022, 0.268)], 0.011), IRON)
    # 앞판에 붙인 작은 도자기 타일
    for k, coat in enumerate((GLAZE, CREAM, GLAZE)):
        m.add(box(0.15, 0.15, 0.025, 0.012, 0.002), coat, at=(-0.28 + 0.28 * k, 0.225, 0.238))
        m.add(rivets([(-0.28 + 0.28 * k, 0.30, 0.250)], 0.030), CREAM if coat is GLAZE else GLAZE)
    m.add(box(1.18, 0.10, 0.38, 0.02, 0.018, 3), SOIL, at=(0, 0.40, 0))
    bush(m, (-0.36, 0.60, -0.02), (0.24, 0.20, 0.19), 46, 0.19, SAGE)
    bush(m, (0.40, 0.57, 0.0), (0.21, 0.16, 0.18), 38, 0.18, IVY)
    bush(m, (0.03, 0.50, 0.04), (0.26, 0.09, 0.15), 26, 0.16, FERN)
    for a, reach, rise in ((-60, 0.42, 0.46), (-15, 0.40, 0.55), (35, 0.42, 0.50), (80, 0.44, 0.42), (150, 0.30, 0.52), (215, 0.30, 0.50)):
        start = len(m.bm.verts)
        frond(m, arc(a, reach, rise, 0.22), 0.14, 9, FERN, 0.008)
        moved(m, start, (0.04, 0.46, -0.02))
    for x, y, z, coat, size in ((-0.46, 0.80, 0.08, ROSE, 0.19), (-0.27, 0.78, 0.13, PEACH, 0.17), (-0.36, 0.66, 0.20, ROSE, 0.17), (-0.16, 0.62, 0.17, LILAC, 0.14),
                                (0.30, 0.70, 0.14, LILAC, 0.18), (0.48, 0.73, 0.05, PEACH, 0.17), (0.44, 0.58, 0.19, LILAC, 0.16), (-0.52, 0.62, 0.16, PEACH, 0.13)):
        flower(m, (x, y, z), (random.uniform(-0.4, 0.4), 0.7, 0.8), coat, size, SIMPLE, LAMP)
    ivy(m, [(0.20, 0.49, 0.14), (0.18, 0.54, 0.25), (0.14, 0.42, 0.29), (0.18, 0.26, 0.285), (0.10, 0.10, 0.29), (0.16, 0.02, 0.33)], 0.045, 0.095)
    ivy(m, [(-0.52, 0.49, 0.14), (-0.50, 0.53, 0.26), (-0.46, 0.38, 0.29), (-0.50, 0.24, 0.29)], 0.045, 0.085)
    grass(m, (0.66, 0, 0.26), 6, 0.2)
    grass(m, (-0.68, 0, 0.20), 6, 0.18)


def giant_fern(m):
    m.add(rock(0.46, 0.20, 0.42, 2), SOIL)
    m.add(lathe([(0.13, 0.05), (0.10, 0.20), (0.05, 0.28), (0, 0.28)], 9, 0, 0.02), ROOT)
    turn = 0
    for ring, (count, reach, rise, drop, wide) in enumerate(((6, 1.02, 0.86, 0.56, 0.30), (5, 0.76, 1.30, 0.42, 0.28), (3, 0.40, 1.60, 0.16, 0.22))):
        for k in range(count):
            turn = 360 * (k + 0.37 * ring) / count + random.uniform(-12, 12)
            s = random.uniform(0.86, 1.1)
            start = len(m.bm.verts)
            frond(m, arc(turn, reach * s, rise * s, drop * s), wide, 10 if ring < 2 else 9, FERN if (k + ring) % 3 else SAGE)
            moved(m, start, (0, 0.14, 0))
    # 아직 펴지지 않은 어린 잎
    for a, tall in ((25, 0.62), (150, 0.80), (265, 0.55)):
        x, z = math.sin(math.radians(a)), math.cos(math.radians(a))
        curl = [(x * u, y, z * u) for u, y in ((0.06, 0.15), (0.12, tall * 0.6), (0.15, tall))]
        curl += [(x * (0.15 + 0.075 + 0.075 * s * math.cos(t)), tall + 0.075 * s * math.sin(t), z * (0.15 + 0.075 + 0.075 * s * math.cos(t))) for t, s in ((2.4, 1.0), (1.2, 0.95), (0, 0.85), (-1.3, 0.7), (-2.6, 0.55), (-4.0, 0.35))]
        m.add(tube(curl, [0.020, 0.018, 0.010], 5, 2), paint("leaf", 0x3C5A34, 0x9CB44C, 0xE8E48C))


def pad(r, turn):
    """한쪽이 갈라진 연잎"""
    bm = bmesh.new()
    grain, _, _ = layers(bm)
    n = 13
    middle = bm.verts.new((0, 0, 0))
    middle[grain] = (0.1, 0.4, 0)
    rim = []
    for k in range(n):
        a = math.radians(turn + 18 + 324 * k / (n - 1))
        v = bm.verts.new((r * math.sin(a), r * 0.10 + random.uniform(0, r * 0.05), r * math.cos(a)))
        v[grain] = (0.85, 0.4 * (k % 2), 0)
        rim.append(v)
    for a, b in zip(rim, rim[1:]):
        bm.faces.new((middle, a, b))
    return bm


def lily_basin(m):
    m.add(hexed([(0.50, -0.02), (0.50, 0.09), (0.44, 0.13), (0, 0.13)], 8, 0.018, 0.010), STONE)
    m.add(hexed([(0.36, 0.11), (0.33, 0.20), (0.36, 0.28), (0.50, 0.36), (0.55, 0.38), (0.55, 0.47), (0.52, 0.49), (0.45, 0.49), (0.43, 0.42), (0, 0.40)], 8, 0.014, 0.010), STONE, tilt=(0, 3, 0))
    # 테두리에 박은 유약 타일
    for k in range(8):
        a = math.tau * k / 8
        m.add(box(0.24, 0.055, 0.02, 0.008, 0.002), GLAZE if k % 2 else CREAM, at=(math.sin(a) * 0.553, 0.40, math.cos(a) * 0.553), tilt=(0, math.degrees(a) + 3, 0))
        m.add(rivets([(math.sin(a) * 0.36, 0.20, math.cos(a) * 0.36)], 0.035, (math.sin(a), 0, math.cos(a))), BRASS)
    m.add(lathe([(0.0, 0.40), (0.46, 0.40), (0.46, 0.445), (0, 0.45)], 20, 0, 0.003), WATER)
    for x, z, r, turn in ((-0.20, 0.16, 0.17, 30), (0.22, 0.05, 0.15, 200), (0.05, 0.29, 0.10, 100), (-0.24, -0.16, 0.13, 270), (0.10, -0.24, 0.14, 0)):
        m.add(pad(r, turn), SAGE if r < 0.14 else FERN, at=(x, 0.455, z))
    lotus = ((8, 18, 1.0), (7, 44, 0.86), (5, 68, 0.62))
    flower(m, (0.02, 0.49, 0.02), (0.05, 1, 0.25), PINKGEM, 0.34, lotus, LAMP)
    flower(m, (-0.28, 0.48, 0.02), (-0.2, 1, 0.4), LILAC, 0.18, lotus, LAMP)
    for x, z, tall in ((-0.10, -0.33, 1.02), (0.02, -0.36, 1.18), (0.16, -0.32, 0.92), (0.26, -0.26, 0.78)):
        lean = random.uniform(-0.06, 0.06)
        m.add(tube([(x, 0.42, z), (x + lean * 0.5, tall * 0.7, z), (x + lean, tall, z)], [0.010, 0.006], 5, 2), SAGE)
        m.add(lathe(rounded([(0.008, 0), (0.026, 0.02), (0.026, 0.14), (0.0, 0.17)], 2), 8, 0, 0.002), paint("cloth", 0x3C2028, 0x7C4630, 0xC08850), at=(x + lean, tall - 0.12, z))
    for k in range(12):
        m.add(leaf(random.uniform(0.45, 0.75), 0.045, 0.35, 0.5, 3, round=0.3), FERN, at=(random.uniform(-0.18, 0.28), 0.42, random.uniform(-0.38, -0.26)), tilt=(random.uniform(-88, -72), random.uniform(0, 360), 0))
    ivy(m, [(0.38, 0.47, 0.30), (0.45, 0.50, 0.36), (0.44, 0.34, 0.38), (0.32, 0.20, 0.32), (0.34, 0.06, 0.42)], 0.045, 0.09, (0.6, 0, 0.8))
    grass(m, (-0.50, 0, 0.20), 7, 0.22)


def rose_trellis(m):
    # 부채꼴로 벌어진 살과 가로대를 장미가 덮었다. 높은 벽에도 크게 걸리므로 잎과 꽃이 덩어리로 읽혀야 한다.
    for k in range(-2, 3):
        m.add(plank(2.62 - abs(k) * 0.14, 0.065, 0.028, 0.007, 0.008, 3), WHITE_WOOD, at=(k * 0.13, 0.12, 0.05), tilt=(90, 0, 90 - k * 10))
    for y, half in ((0.60, 0.46), (1.20, 0.68), (1.80, 0.88), (2.36, 0.84)):
        m.add(plank(half * 2, 0.06, 0.028, 0.007, 0.008, 3), WHITE_WOOD, at=(-half, y, 0.085), tilt=(90, 0, random.uniform(-1.5, 1.5)))
    m.add(box(0.72, 0.24, 0.30, 0.03, 0.010, 3), CLAY, at=(0, 0, 0.16))
    m.add(box(0.80, 0.06, 0.37, 0.02, 0.006, 3), CLAY, at=(0, 0.22, 0.16))
    m.add(box(0.68, 0.03, 0.26, 0.01, 0.010, 4), SOIL, at=(0, 0.265, 0.16))
    for x, y, wide, tall, count, coat in ((-0.62, 1.92, 0.42, 0.44, 46, IVY), (0.02, 2.32, 0.46, 0.34, 40, FERN), (0.66, 1.70, 0.40, 0.50, 46, IVY), (-0.10, 1.40, 0.38, 0.40, 38, FERN), (0.10, 0.56, 0.36, 0.30, 34, IVY)):
        m.add(clump(count, (wide, tall, 0.13), lambda: leaf(random.uniform(0.23, 0.31), 0.23, bend=0.7, fold=0.3, steps=2, round=0.42), up=-0.5, hollow=0.6, core=0.5), coat, at=(x, y, 0.12))
    vines = ([(-0.10, 0.26, 0.16), (-0.28, 0.60, 0.15), (-0.16, 0.95, 0.15), (-0.55, 1.25, 0.16), (-0.94, 1.60, 0.16), (-0.86, 2.10, 0.18), (-0.98, 2.50, 0.15)],
             [(0.12, 0.26, 0.17), (0.24, 0.66, 0.15), (0.52, 1.00, 0.15), (0.32, 1.40, 0.18), (0.72, 1.90, 0.20), (0.98, 2.16, 0.16), (0.90, 2.58, 0.14)],
             [(0.0, 0.26, 0.18), (0.04, 0.80, 0.16), (-0.14, 1.20, 0.18), (0.12, 1.75, 0.18), (-0.12, 2.20, 0.20), (0.18, 2.70, 0.16)])
    for path in vines:
        ivy(m, path, 0.11, 0.22, (0, 0, 1), 0.026, FERN)
    # 꽃은 셋씩 모여 핀다. 고르게 흩으면 멀리서 점무늬가 된다.
    for x, y, coat in ((-0.72, 2.12, ROSE), (0.16, 2.44, PEACH), (0.78, 1.86, ROSE), (-0.22, 1.42, ROSE), (0.36, 1.12, PEACH), (-0.86, 1.58, PEACH)):
        for dx, dy, size in ((0, 0, 0.36), (0.22, -0.13, 0.25), (-0.13, -0.22, 0.20)):
            flower(m, (x + dx, y + dy, 0.27 - size * 0.2), (dx, 0.35 + dy, 1), coat, size, ((6, 10, 1.0), (5, 38, 0.76), (4, 66, 0.50)) if size > 0.3 else SIMPLE)
    for x, y, long in ((-1.00, 1.62, 0.70), (1.00, 1.72, 0.85), (-0.42, 1.62, 0.45)):
        ivy(m, [(x, y, 0.14), (x * 1.04, y - long * 0.5, 0.16), (x, y - long, 0.12)], 0.08, 0.16, thick=0.012)
    grass(m, (0.44, 0, 0.26), 6, 0.2)


WHITE_WOOD = paint("wood", 0x6A5C7C, 0xC4B8B0, 0xF2E8D4)


def root_tangle(m):
    # 벽 밑에서 나와 바닥 돌을 들추고 다시 묻히는 뿌리
    roots = [([(-0.10, 0.62, -0.22), (-0.18, 0.60, 0.22), (-0.42, 0.34, 0.46), (-0.74, 0.20, 0.52), (-1.04, 0.10, 0.70), (-1.22, -0.10, 0.78)], [0.17, 0.15, 0.10, 0.05]),
             ([(0.10, 0.70, -0.22), (0.20, 0.62, 0.26), (0.36, 0.26, 0.44), (0.60, 0.24, 0.56), (0.86, 0.32, 0.50), (1.10, 0.10, 0.62), (1.20, -0.10, 0.66)], [0.16, 0.14, 0.10, 0.05]),
             ([(0.0, 0.50, -0.2), (0.02, 0.40, 0.30), (-0.10, 0.12, 0.60), (0.06, 0.10, 0.82), (0.14, -0.08, 0.96)], [0.14, 0.11, 0.05]),
             ([(-0.30, 0.95, -0.22), (-0.36, 0.86, 0.12), (-0.56, 0.52, 0.16), (-0.80, 0.30, 0.20), (-0.98, -0.06, 0.28)], [0.09, 0.08, 0.04]),
             ([(0.28, 1.10, -0.22), (0.34, 0.92, 0.12), (0.62, 0.62, 0.14), (0.78, 0.22, 0.22), (1.02, -0.06, 0.26)], [0.09, 0.07, 0.04]),
             ([(-0.02, 1.22, -0.22), (0.0, 1.0, 0.09), (-0.10, 0.74, 0.12), (0.04, 0.50, 0.16)], [0.07, 0.08, 0.06])]
    for path, sizes in roots:
        m.add(tube(path, sizes, 8, 3, 0.022), ROOT)
    for path in ([(-0.62, 0.24, 0.52), (-0.60, 0.16, 0.72), (-0.72, -0.03, 0.86)], [(0.52, 0.28, 0.50), (0.46, 0.18, 0.72), (0.52, -0.03, 0.84)], [(0.92, 0.27, 0.5), (0.96, 0.12, 0.40), (1.12, -0.03, 0.42)],
                 [(-0.42, 0.72, 0.14), (-0.24, 0.52, 0.20), (-0.30, 0.30, 0.32)], [(0.45, 0.78, 0.13), (0.30, 0.56, 0.18), (0.38, 0.36, 0.30)]):
        m.add(tube(path, [0.045, 0.020], 7, 4, 0.010), ROOT)
    for x, z, w, d, lift, turn in ((-0.50, 0.74, 0.42, 0.34, 20, 15), (0.30, 0.76, 0.40, 0.36, -17, -20), (-0.18, 0.88, 0.30, 0.26, 12, 50), (0.78, 0.76, 0.36, 0.30, 15, 28), (-0.92, 0.44, 0.34, 0.30, -14, -12)):
        m.add(box(w, 0.09, d, 0.022, 0.014, 2), TILE, at=(x, 0.02, z), tilt=(lift, turn, lift * 0.5))
    for x, z in ((0.05, 0.62), (-0.32, 0.92), (0.55, 0.92), (-0.78, 0.80)):
        m.add(rock(0.13, 0.09, 0.11, 1), TILE, at=(x, 0.0, z), tilt=(0, random.uniform(0, 360), 0))
    gems(m, [(-0.30, 0.60, 0.045, 0.26, 14), (-0.22, 0.64, 0.032, 0.18, 26), (-0.38, 0.65, 0.030, 0.15, 24)], [PINKGEM, SEAGEM])
    for a, x, z in ((-30, 0.24, 0.40), (20, 0.20, 0.44), (70, 0.28, 0.40), (-70, -0.60, 0.34), (10, -0.62, 0.38), (60, -0.56, 0.36)):
        start = len(m.bm.verts)
        frond(m, arc(a, 0.34, 0.30, 0.16), 0.12, 5, FERN, 0.007)
        moved(m, start, (x, 0.12, z))
    ivy(m, [(-0.10, 1.10, 0.10), (-0.16, 0.90, 0.16), (-0.08, 0.66, 0.24), (-0.22, 0.52, 0.42), (-0.40, 0.42, 0.52)], 0.055, 0.10)
    grass(m, (0.10, 0, 0.98), 7, 0.18)


def glass_lantern(m):
    m.add(hexed([(0.24, -0.02), (0.24, 0.08), (0.17, 0.12), (0, 0.12)], 6, 0.018, 0.010), STONE)
    m.add(lathe(rounded([(0.10, 0.11), (0.09, 0.15), (0.045, 0.19), (0.055, 0.24), (0.034, 0.28)], 3), 12, 0, 0.002), IRON)
    post = [(0, 0.2, 0), (0, 0.8, 0), (0, 1.4, 0), (0.0, 1.78, 0), (0.08, 1.98, 0), (0.24, 2.04, 0), (0.38, 1.96, 0), (0.41, 1.84, 0), (0.34, 1.78, 0), (0.29, 1.84, 0), (0.32, 1.88, 0)]
    m.add(tube(post, [0.034, 0.030, 0.026, 0.016], 8, 4), IRON)
    m.add(tube([(0, 1.45, 0), (0.10, 1.52, 0), (0.17, 1.66, 0), (0.12, 1.78, 0), (0.06, 1.72, 0), (0.09, 1.67, 0)], [0.018, 0.010], 6, 4), IRON)
    for y in (0.62, 1.42):
        m.add(lathe(rounded([(0.03, -0.04), (0.055, 0), (0.03, 0.04)], 3), 10, 0, 0), BRASS, at=(0, y, 0))
    # 등. 가운데 불빛 자리는 (0.38, 1.36, 0)이고 배치하는 쪽에서 빛을 겹친다.
    start = len(m.bm.verts)
    m.add(chain([(0, 0.62, 0), (0, 0.44, 0)], 0.10, 0.012, 4), IRON)
    m.add(hexed([(0.035, 0.44), (0.06, 0.39), (0.17, 0.30), (0.215, 0.27), (0.215, 0.235), (0.16, 0.235)], 6, 0.008, 0.003), COPPER)
    m.add(lathe(rounded([(0.03, 0.42), (0.045, 0.45), (0.0, 0.49)], 3), 10, 0, 0), BRASS)
    m.add(hexed([(0.13, -0.10), (0.155, 0.24)], 6, 0, 0), LAMP)
    m.add(hexed([(0.05, -0.17), (0.13, -0.13), (0.165, -0.125), (0.165, -0.09), (0.10, -0.085)], 6, 0.008, 0.003), COPPER)
    m.add(lathe(rounded([(0.0, -0.25), (0.035, -0.22), (0.02, -0.19), (0.05, -0.16)], 3), 10, 0, 0), BRASS)
    for k in range(6):
        a, b = math.radians(30 + 60 * k), math.radians(60 * k)
        m.add(tube([(math.sin(a) * 0.157, -0.10, math.cos(a) * 0.157), (math.sin(a) * 0.186, 0.24, math.cos(a) * 0.186)], 0.013, 5, 1), COPPER)
        # 불꽃 모양으로 굽은 놋쇠 살
        for side in (-1, 1):
            m.add(tube([(math.sin(b) * r + math.cos(b) * x * side, y, math.cos(b) * r - math.sin(b) * x * side) for r, x, y in ((0.140, 0.0, -0.09), (0.150, 0.045, 0.03), (0.160, 0.0, 0.22))], 0.007, 4, 3), BRASS)
    moved(m, start, (0.345, 1.30, 0))
    ivy(m, [(0.16, 0.10, 0.14), (0.06, 0.30, 0.055), (-0.05, 0.48, 0.02), (0.0, 0.66, -0.05), (0.055, 0.84, 0.0), (0.0, 1.02, 0.05), (-0.05, 1.20, 0.0), (0.0, 1.40, 0.05), (0.03, 1.6, 0.04)], 0.045, 0.095)
    flower(m, (0.02, 1.02, 0.08), (0.2, 0.5, 1), LILAC, 0.13, heart=LAMP)
    flower(m, (-0.05, 0.52, 0.07), (-0.3, 0.5, 1), LILAC, 0.11, heart=LAMP)
    gems(m, [(-0.24, 0.12, 0.045, 0.26, 16), (-0.30, 0.05, 0.034, 0.17, 30), (-0.18, 0.20, 0.030, 0.15, 30)], [SEAGEM, PINKGEM])
    grass(m, (0.24, 0, 0.12), 7, 0.22)


def ribbed(r, h, ribs=9, tip=0.45):
    """골이 진 선인장 몸통. 결의 둘째 자리가 골이라 잎맥이 능선을 따라 난다."""
    rows = [(0.72, 0), (0.95, h * 0.18), (1.0, h * 0.45), (0.93, h * 0.75), (0.70, h * 0.92), (tip * 0.6, h * 0.99), (0, h)]
    n = ribs * 2
    rings = [[(r * s * (1.1 if k % 2 else 0.84) * math.cos(math.tau * k / n), y, r * s * (1.1 if k % 2 else 0.84) * math.sin(math.tau * k / n)) for k in range(n)] for s, y in rows]
    return loft(rings, 0, True, [[(y / h, 0.05 if k % 2 else 0.9, 0) for k in range(n)] for _, y in rows])


def spines(m, points):
    out = bmesh.new()
    layers(out)
    for at, way in points:
        for _ in range(2):
            aim = Vector(way) + Vector([random.uniform(-0.7, 0.7) for _ in range(3)])
            bm = lathe([(0.0045, 0), (0, random.uniform(0.03, 0.055))], 3, 0, 0)
            bm.transform(Matrix.Translation(at) @ UP.rotation_difference(aim).to_matrix().to_4x4())
            merge(out, bm)
    m.add(out, SPINE)


def cactus_pots(m):
    def thorny(r, h, ribs, foot):
        m.add(ribbed(r, h, ribs), CACTUS, at=(0, foot, 0))
        spines(m, [((r * 1.08 * math.sin(a) * s, foot + h * y, r * 1.08 * math.cos(a) * s), (math.sin(a), 0.2, math.cos(a)))
                   for k in range(0, ribs) for a in [math.pi / 2 - math.tau * (k + 0.5) / ribs] for y, s in ((0.25, 0.96), (0.5, 0.98), (0.75, 0.92))])
    # 팔이 난 키 큰 선인장
    pot(m, 0.25, 0.36, CLAY, CREAM)
    thorny(0.125, 0.92, 9, 0.30)
    for side, y, tall in ((-1, 0.62, 0.40), (1, 0.50, 0.32)):
        bend = [(0.09 * side, y, 0), (0.20 * side, y - 0.01, 0), (0.25 * side, y + 0.09, 0), (0.25 * side, y + tall, 0)]
        m.add(tube(bend, [0.050, 0.060, 0.062, 0.050], 10, 4), CACTUS)
        m.add(lathe(rounded([(0.050, 0), (0.035, 0.035), (0, 0.045)], 3), 10, 0, 0), CACTUS, at=(0.25 * side, y + tall, 0))
        spines(m, [((0.25 * side + 0.06 * math.sin(a), y + 0.12 + h, 0.06 * math.cos(a)), (math.sin(a), 0, math.cos(a))) for a in (-1, 0, 1) for h in (0, 0.1, 0.2)])
    flower(m, (0.0, 1.21, 0.02), (0, 1, 0.3), ROSE, 0.20, heart=LAMP)
    flower(m, (-0.25, 1.06, 0.0), (0, 1, 0.2), ROSE, 0.12, heart=LAMP)
    moved(m, 0, (-0.12, 0, -0.10))
    # 꽃을 인 둥근 선인장
    start = len(m.bm.verts)
    pot(m, 0.21, 0.27, GLAZE, BRASS)
    thorny(0.185, 0.29, 11, 0.21)
    flower(m, (0, 0.49, 0.02), (0.1, 1, 0.3), PEACH, 0.22, heart=LAMP)
    moved(m, start, (0.38, 0, 0.12), (0, 30, 0))
    # 부채선인장
    start = len(m.bm.verts)
    pot(m, 0.15, 0.20, CREAM, CLAY)
    for x, y, r, lean, z in ((0, 0.15, 0.115, 5, 0), (-0.09, 0.32, 0.085, 38, 0.01), (0.09, 0.34, 0.09, -28, -0.01), (0.0, 0.36, 0.07, 4, 0.02)):
        bm = lathe(rounded([(0.02, 0), (r * 0.8, r * 0.7), (r, r * 1.35), (r * 0.6, r * 2.05), (0, r * 2.2)], 2), 10, 0, 0, squash=0.32)
        grain, _, _ = layers(bm)
        for v in bm.verts:
            v[grain] = (v.co.y / (r * 2.2), 0.45, 0)
        m.add(bm, SAGE, at=(x, y, z), tilt=(0, 0, lean))
    spines(m, [((random.uniform(-0.14, 0.14), random.uniform(0.25, 0.5), 0.03), (0, 0.2, 1)) for _ in range(12)])
    flower(m, (-0.19, 0.49, 0.02), (-0.5, 1, 0.3), ROSE, 0.10)
    moved(m, start, (0.08, 0, 0.36), (0, -20, 0))
    m.add(rock(0.10, 0.07, 0.09, 2), STONE, at=(-0.30, 0, 0.28))


def petal_drift(m):
    """바닥 돌 사이로 번진 이끼와 한쪽에 쓸려 쌓인 꽃잎. 넓은 바닥을 이것 하나로 덮으므로 낮고 크다."""
    def edge(a):
        return 1 + 0.16 * math.sin(2 * a + 0.6) + 0.13 * math.sin(3 * a + 2.1) + 0.07 * math.sin(7 * a) + 0.05 * math.sin(11 * a + 1)
    sides, rows = 36, (0.25, 0.60, 0.86, 1.0)
    bm = bmesh.new()
    grain, _, _ = layers(bm)
    rings = []
    for t in rows:
        ring = []
        for k in range(sides):
            a = math.tau * k / sides
            r = t * edge(a) if t > 0.5 else t * (0.4 + 0.6 * edge(a))
            x, z = 1.32 * r * math.sin(a), 0.92 * r * math.cos(a)
            lump = 0.6 + 0.4 * math.sin(x * 5.1 + 1) * math.cos(z * 6.3)
            # 가장자리는 바닥 속으로 말려 들어간다.
            ring.append(bm.verts.new((x, 0.075 * lump * (1 - t ** 4) - (0.012 if t == 1 else 0), z)))
        rings.append(ring)
    middle = bm.verts.new((0, 0.06, 0))
    for v in bm.verts:
        v[grain] = v.co
    for k in range(sides):
        j = (k + 1) % sides
        bm.faces.new((middle, rings[0][k], rings[0][j]))
        for low, high in zip(rings, rings[1:]):
            bm.faces.new((low[k], high[k], high[j], low[j]))
    m.add(bm, CARPET)
    # 이끼에 들려 기운 바닥 돌
    for x, z, w, d, lift, turn in ((-0.62, 0.22, 0.46, 0.36, 7, 15), (0.30, -0.34, 0.50, 0.40, -6, 40), (0.78, 0.20, 0.36, 0.30, 8, -25), (-0.18, 0.60, 0.34, 0.26, -7, 70), (-0.80, -0.38, 0.30, 0.26, 6, -40)):
        m.add(box(w, 0.09, d, 0.03, 0.02, 1), TILE, at=(x, 0.0, z), tilt=(lift, turn, lift * 0.6))
    # 가장자리의 토끼풀. 매끈한 윤곽을 깨뜨린다.
    clover = bmesh.new()
    layers(clover)
    for k in range(36):
        a = math.tau * (k + random.uniform(-0.4, 0.4)) / 36
        r = edge(a) * random.uniform(0.84, 1.05)
        big = random.uniform(0.09, 0.16)
        for part in range(3):
            turn = a + math.tau * part / 3
            merge(clover, laid(lucky(leaf(big, big * 1.1, 0.5, 0.2, 2, 0, 0.66)), (1.32 * r * math.sin(a), 0.055, 0.92 * r * math.cos(a)), (math.sin(turn), 0.25, math.cos(turn)), UP))
    m.add(clover, FERN)
    # 보스가 날리는 꽃잎과 달리 납작하고 색이 바랬다. 바람이 분 쪽으로 초승달처럼 쌓인다.
    old = paint("petal", 0x9C5C88, 0xE0A8B4, 0xF8E0D0)
    for coat, count, size in ((old, 62, 0.15), (DRY, 16, 0.17)):
        out = bmesh.new()
        layers(out)
        for _ in range(count):
            a = random.gauss(0.5, 0.62)
            r = min(0.90, 0.74 + random.gauss(0, 0.13)) * edge(a)
            big = size * random.uniform(0.7, 1.25)
            bm = lucky(leaf(big, big * random.uniform(0.6, 0.85), -0.18, 0.18, 2, big * 0.25 if coat is old else 0, 0.55))
            merge(out, laid(bm, (1.32 * r * math.sin(a), random.uniform(0.065, 0.10), 0.92 * r * math.cos(a)), (random.uniform(-1, 1), 0.04, random.uniform(-1, 1)), (random.uniform(-0.25, 0.25), 1, random.uniform(-0.25, 0.25))))
        m.add(out, coat)
    for x, z, size, coat in ((-0.42, -0.30, 0.19, LILAC), (-0.30, -0.44, 0.14, LILAC), (-0.56, -0.12, 0.13, CREAMY)):
        flower(m, (x, 0.09, z), (0.1, 1, 0.2), coat, size, heart=LAMP)
    grass(m, (-0.98, 0.02, 0.05), 8, 0.22)
    grass(m, (0.52, 0.03, -0.62), 8, 0.20)


CARPET = paint("stone", 0x23503A, 0x55883A, 0x9DBB54)
CREAMY = paint("petal", 0xC8A890, 0xF0E0C0, 0xFFF8E8)


def watering_cans(m):
    def can(coat, trim):
        """주둥이가 +x를 본다."""
        m.add(lathe([(0.175, 0), (0.19, 0.015), (0.18, 0.05), (0.165, 0.30), (0.17, 0.325), (0.15, 0.345), (0.06, 0.385), (0.055, 0.40), (0, 0.40)], 16, 0, 0.004), coat)
        m.add(hoop(0.178, 0.035, 0.013, 14), trim, at=(0, 0.045, 0))
        m.add(hoop(0.163, 0.030, 0.013, 14), trim, at=(0, 0.305, 0))
        m.add(hoop(0.05, 0.05, 0.016, 14), trim, at=(0, 0.395, 0))
        m.add(tube([(0.15, 0.08, 0), (0.27, 0.13, 0), (0.36, 0.30, 0), (0.45, 0.42, 0)], [0.042, 0.032, 0.022], 7, 3), coat)
        m.add(lathe([(0.020, 0), (0.055, 0.075), (0.060, 0.085), (0.052, 0.10), (0, 0.112)], 10, 0, 0), trim, at=(0.44, 0.40, 0), tilt=(0, 0, -52))
        m.add(tube([(0.17, 0.26, 0), (0.26, 0.27, 0), (0.345, 0.27, 0)], 0.009, 5, 2), trim)
        m.add(tube([(0.05, 0.36, 0), (0.02, 0.52, 0), (-0.12, 0.54, 0), (-0.24, 0.42, 0), (-0.23, 0.24, 0), (-0.16, 0.13, 0)], [0.013, 0.017, 0.013], 6, 3), trim)
        m.add(rivets([(math.sin(a) * 0.190, 0.045, math.cos(a) * 0.190) for a in np.arange(0, 6.2, 1.25)], 0.010, [(math.sin(a), 0, math.cos(a)) for a in np.arange(0, 6.2, 1.25)]), coat)
        m.add(rivets([(-0.172, 0.15, 0.022), (-0.172, 0.15, -0.022)], 0.012, (-1, 0, 0)), coat)
    can(COPPER, BRASS)
    moved(m, 0, (-0.12, 0, 0.0), (0, 14, 0), 1.15)
    start = len(m.bm.verts)
    can(TIN, COPPER)
    moved(m, start, (0.40, 0.0, 0.24), (0, 150, 0), 0.72)
    # 연장이 꽂힌 나무통
    start = len(m.bm.verts)
    n = 9
    for k in range(n):
        a = math.tau * k / n
        m.add(box(0.128, 0.36, 0.028, 0.008, 0.006, 1, axis=1), WOOD, at=(math.sin(a) * 0.175, 0.0, math.cos(a) * 0.175), tilt=(5, math.degrees(a), 0))
    m.add(lathe([(0, 0.20), (0.17, 0.20), (0.17, 0.26), (0, 0.28)], 12, 0, 0.015), SOIL)
    for y, r in ((0.08, 0.198), (0.27, 0.215)):
        m.add(hoop(r, 0.032, 0.012, 13), IRON, at=(0, y, 0))
    for x, z, lean, turn in ((-0.05, 0.02, 9, 0), (0.07, -0.03, -8, 50)):
        m.add(lathe(rounded([(0.018, 0.20), (0.016, 0.45), (0.026, 0.52), (0.022, 0.62), (0, 0.65)], 3), 8, 0, 0.003), WOOD, at=(x, 0, z), tilt=(0, turn, lean))
    m.add(hoop(0.018, 0.05, 0.007, 10), BRASS, at=(-0.125, 0.45, 0.02), tilt=(0, 0, 9))
    for a in (100, 170, 230, 300):
        m.add(leaf(0.26, 0.09, 0.9, 0.35, 3), SAGE, at=(0.05, 0.25, -0.02), tilt=(-70, a, 0))
    moved(m, start, (0.28, 0, -0.20))
    # 엎어진 화분과 쏟아진 흙
    start = len(m.bm.verts)
    pot(m, 0.12, 0.19, CLAY)
    moved(m, start, (-0.46, 0.10, 0.30), (82, -50, 0))
    m.add(rock(0.26, 0.07, 0.20, 3), SOIL, at=(-0.60, 0, 0.44))
    grass(m, (-0.36, 0, 0.12), 6, 0.18)


def hanging_basket(m):
    m.add(lathe(rounded([(0.075, 0.0), (0.07, -0.02), (0.03, -0.045), (0.012, -0.07)][::-1], 3), 12, 0, 0), IRON)
    m.add(chain([(0, -0.05, 0), (0, -0.30, 0)], 0.13, 0.013, 3), IRON)
    m.add(hoop(0.03, 0.02, 0.012, 10), BRASS, at=(0, -0.31, 0))
    for k in range(3):
        a = math.radians(120 * k + 60)
        m.add(chain([(math.sin(a) * 0.03, -0.32, math.cos(a) * 0.03), (math.sin(a) * 0.31, -0.86, math.cos(a) * 0.31)], 0.17, 0.013, 3), IRON)
    rows = [(0.33, -0.86), (0.325, -0.93), (0.30, -1.00), (0.265, -1.07), (0.215, -1.13), (0.15, -1.18), (0.07, -1.21)]
    m.add(lathe([(0, -1.20), *[(r - 0.02, y) for r, y in rows[::-1]], (0.27, -0.84), (0, -0.80)], 16, 0, 0.010), SOIL)
    for k, (r, y) in enumerate(rows):
        # 고리는 y축을 도는 밧줄이다.
        m.add(rope([(math.cos(math.tau * n / 10) * r, y, math.sin(math.tau * n / 10) * r) for n in range(11)], 0.030 if k else 0.040, 5, 1), TWINE)
    for k in range(9):
        a = math.tau * k / 9
        m.add(tube([(math.sin(a) * (r + 0.025), y, math.cos(a) * (r + 0.025)) for r, y in rows[::2]], 0.013, 4, 1), WOOD)
    bush(m, (0, -0.74, 0), (0.33, 0.22, 0.33), 50, 0.21, IVY)
    for k in range(8):
        start = len(m.bm.verts)
        frond(m, arc(45 * k + random.uniform(-14, 14), random.uniform(0.48, 0.62), random.uniform(0.16, 0.34), random.uniform(0.42, 0.62)), 0.14, 6, FERN if k % 2 else SAGE, 0.007)
        moved(m, start, (0, -0.80, 0))
    for k in range(7):
        a = math.tau * (k + random.uniform(-0.25, 0.25)) / 7
        r = random.uniform(0.20, 0.36)
        flower(m, (math.sin(a) * r, -0.44 - r * 0.60, math.cos(a) * r), (math.sin(a), 0.9, math.cos(a)), (ROSE, LILAC, PEACH)[k % 3], random.uniform(0.21, 0.27), SIMPLE, LAMP)
    for a, long in ((20, 0.62), (140, 0.78), (255, 0.55)):
        x, z = math.sin(math.radians(a)), math.cos(math.radians(a))
        ivy(m, [(x * 0.26, -0.80, z * 0.26), (x * 0.39, -0.84, z * 0.39), (x * 0.40, -0.84 - long * 0.5, z * 0.40), (x * 0.36, -0.84 - long, z * 0.36)], 0.05, 0.095, (x, 0.2, z), 0.008)


def glow_caps(m):
    m.add(tube([(-0.42, 0.06, 0.02), (-0.10, 0.09, -0.04), (0.20, 0.07, -0.02), (0.46, 0.05, 0.08)], [0.10, 0.115, 0.09], 9, 3, 0.018), ROOT)
    # 적은 보라 갓에 흰 점이다. 이것은 청록 종 모양이고 대가 길고 가늘다.
    for x, z, tall, r, lean in ((0.02, 0.0, 0.74, 0.155, 0.05), (-0.18, 0.08, 0.52, 0.125, -0.09), (0.22, 0.06, 0.46, 0.115, 0.10), (-0.31, -0.02, 0.33, 0.085, -0.07),
                                (0.08, 0.20, 0.30, 0.085, 0.03), (0.35, 0.12, 0.24, 0.065, 0.06), (-0.10, 0.24, 0.18, 0.055, -0.03), (-0.40, 0.14, 0.17, 0.05, -0.04)):
        m.add(tube([(x, 0.0, z), (x - lean * 0.4, tall * 0.45, z + 0.02), (x + lean, tall, z)], [r * 0.24, r * 0.15, r * 0.17], 6, 3), STALK)
        m.add(lathe(rounded([(r * 0.40, 0), (r * 0.30, r * 0.10), (r * 0.18, r * 0.14)], 1), 7, 0, 0.002), STALK, at=(x + lean * 0.35, tall * 0.70, z + 0.008))
        cap = lathe(rounded([(r * 1.02, -r * 0.42), (r * 0.95, -r * 0.10), (r * 0.72, r * 0.42), (r * 0.36, r * 0.86), (0, r * 1.05)], 2), 14 if r > 0.1 else 9, 0, 0.003)
        # 뚜껑 밑면은 주름 막으로 따로 채운다.
        bmesh.ops.delete(cap, geom=[f for f in cap.faces if len(f.verts) > 4], context="FACES")
        for v in cap.verts:
            a = math.atan2(v.co.x, v.co.z)
            # 꼭대기는 짙고 가장자리로 갈수록 밝아야 속에서 빛이 새는 듯하다.
            v[layers(cap)[0]] = (1.15 - max(0, v.co.y / r + 0.3) * 0.95, a * 0.8, 0)
            v.co.y += r * 0.09 * math.cos(a * 7) * max(0, 0.5 - v.co.y / r)
        m.add(cap, CAPS, at=(x + lean, tall, z), tilt=(6, 0, -lean * 160))
        gill = bmesh.new()
        layers(gill)
        for k in range(12):
            a = 30 * k
            fold = lucky(leaf(r * 0.95, r * 0.5, 0.35, 0.5, 1, r * 0.34), random.uniform(0.2, 1))
            fold.transform(Matrix.Rotation(math.radians(a), 4, "Y"))
            merge(gill, fold)
        m.add(gill, GILL, at=(x + lean, tall - r * 0.02, z), tilt=(6, 0, -lean * 160))
        if r > 0.1:
            m.add(rivets([(x + lean + r * s * math.sin(a), tall + r * y, z + r * s * math.cos(a)) for a, y, s in ((-0.6, 0.35, 0.77), (0.5, 0.10, 0.88), (1.5, 0.45, 0.70), (0.0, 0.62, 0.57))], r * 0.075,
                         [(math.sin(a), 0.6, math.cos(a)) for a in (-0.6, 0.5, 1.5, 0.0)]), LAMP)
    m.add(rock(0.20, 0.13, 0.18, 2), STONE, at=(0.34, 0, 0.26))
    for a, x in ((-40, -0.24), (15, -0.20), (60, 0.16)):
        start = len(m.bm.verts)
        frond(m, arc(a, 0.26, 0.22, 0.12), 0.09, 7, FERN, 0.006)
        moved(m, start, (x, 0.03, 0.14))
    grass(m, (-0.44, 0, 0.16), 6, 0.17)


def broken_arch(m):
    """왼쪽은 꼭대기를 지나 끊기고 오른쪽 기둥은 부러진 유리 아치. 벽에 붙여 세운다."""
    z, half, spring = 0.16, 1.02, 1.55
    def on(angle, r):
        """angle은 오른쪽이 0, 왼쪽이 180도"""
        return (r * math.cos(math.radians(angle)), spring + r * math.sin(math.radians(angle)), z)
    for side in (-1, 1):
        m.add(box(0.46, 0.20, 0.36, 0.022, 0.010, 2), STONE, at=(side * 0.90, 0, 0.18), tilt=(0, side * 2, 0))
        m.add(box(0.38, 0.10, 0.29, 0.018, 0.008, 2), STONE, at=(side * 0.90, 0.19, 0.165))
    rails = [[(-r, 0.28, z), (-r, 0.9, z), *[on(a, r) for a in range(180, end, -12)]] for r, end in ((1.04, 62), (0.76, 80))]
    for path in rails:
        m.add(tube(path, 0.036, 6, 1), WHITE)
    m.add(tube([(1.04, 0.28, z), (1.04, 0.8, z), (1.06, 1.24, z + 0.02)], 0.036, 6, 2), WHITE)
    m.add(tube([(0.76, 0.28, z), (0.76, 0.9, z), (0.72, 1.02, z + 0.03)], 0.036, 6, 2), WHITE)
    def strut(p, q, thick=0.022):
        m.add(tube([p, q], thick, 6, 1), WHITE)
        m.add(rivets([Vector(p) + Vector((0, 0, 0.034)), Vector(q) + Vector((0, 0, 0.034))], 0.024), BRASS)
    for y in (0.34, 0.76, 1.18):
        strut((-1.04, y, z), (-0.76, y, z))
    for a in (180, 152, 124, 96, 72):
        strut(on(a, 1.04), on(a, 0.76))
    strut((0.76, 0.34, z), (1.04, 0.34, z))
    strut((0.76, 0.76, z), (1.04, 0.76, z))
    # 색유리. 끊긴 쪽으로 갈수록 깨진 조각만 남는다.
    for k, (low, high) in enumerate(((0.34, 0.76), (0.76, 1.18), (1.18, 1.55))):
        pane([(-1.01, low, z), (-0.79, low, z), (-0.79, high, z), (-1.01, high, z)], (PANE, ROSEPANE)[k % 2], m)
    for k, (a, b) in enumerate(((180, 152), (152, 124), (124, 96))):
        middle = (a + b) / 2
        pane([on(a - 1, 1.01), on(middle, 1.02), on(b + 1, 1.01), on(b + 1, 0.79), on(middle, 0.79), on(a - 1, 0.79)], (ROSEPANE, PANE)[k % 2], m)
    pane([on(95, 1.01), on(84, 1.01), on(88, 0.90), on(93, 0.79)], PANE, m)
    pane([(1.01, 0.36, z), (0.79, 0.36, z), (0.79, 0.62, z), (0.88, 0.52, z), (0.95, 0.70, z), (1.01, 0.62, z)], PANE, m)
    # 안쪽의 소용돌이 장식
    for x0, y0 in ((-0.72, 1.50), (-0.72, 0.70)):
        m.add(tube([(x0 + x, y0 + y, z) for x, y in ((0, 0), (0.20, 0.10), (0.27, 0.27), (0.15, 0.34), (0.07, 0.25), (0.13, 0.20))], [0.022, 0.012], 6, 4), WHITE)
    # 떨어진 뼈대와 유리
    m.add(tube([(0.42, 0.04, 0.46), (0.10, 0.10, 0.50), (-0.24, 0.05, 0.40)], 0.034, 6, 3), WHITE)
    for x, zz, s, turn, coat in ((0.30, 0.36, 0.20, 20, PANE), (0.02, 0.62, 0.16, 100, ROSEPANE), (0.56, 0.56, 0.14, 200, ROSEPANE), (-0.36, 0.56, 0.13, 70, PANE)):
        start = len(m.bm.verts)
        pane([(-s / 2, 0, 0), (s * 0.4, -0.02, 0), (s * 0.2, s * 0.9, 0), (-s * 0.3, s * 0.6, 0)], coat, m)
        moved(m, start, (x, 0.02, zz), (random.uniform(-70, -40), turn, 0))
    ivy(m, [(-1.14, 0.02, 0.36), (-1.00, 0.36, 0.23), (-0.84, 0.70, 0.22), (-1.05, 1.05, 0.22), (-0.90, 1.45, 0.22), (-0.96, 1.85, 0.22), (-0.66, 2.20, 0.22), (-0.30, 2.44, 0.22), (0.10, 2.56, 0.22), (0.42, 2.42, 0.22)], 0.050, 0.135, thick=0.018)
    ivy(m, [(-0.40, 2.40, 0.22), (-0.34, 2.10, 0.24), (-0.40, 1.80, 0.23), (-0.32, 1.52, 0.23)], 0.05, 0.11)
    ivy(m, [(0.18, 2.52, 0.22), (0.24, 2.24, 0.24), (0.16, 2.02, 0.23)], 0.05, 0.10)
    ivy(m, [(1.12, 0.05, 0.34), (0.98, 0.36, 0.22), (0.86, 0.62, 0.22), (1.05, 0.95, 0.22), (1.08, 1.26, 0.21)], 0.05, 0.12, thick=0.014)
    for x, y, coat in ((-0.92, 1.0, LILAC), (-0.80, 2.05, PEACH), (-0.36, 1.66, LILAC), (0.05, 2.56, LILAC), (0.22, 2.12, PEACH), (1.04, 1.12, LILAC), (-1.02, 0.42, PEACH)):
        flower(m, (x, y, 0.27), (random.uniform(-0.3, 0.3), 0.4, 1), coat, random.uniform(0.15, 0.20), heart=LAMP)
    grass(m, (-0.70, 0, 0.40), 8, 0.28)
    grass(m, (1.16, 0, 0.30), 7, 0.24)


def vine_swag(m):
    """원점은 천장이나 벽에 박힌 자리의 가운데다. 좌우 1.1m로 늘어진다. 뒤집어도 쓰므로 양쪽이 다르게 처진다."""
    main = [(-1.12, -0.02, 0.05), (-0.90, -0.24, 0.09), (-0.50, -0.50, 0.11), (-0.08, -0.60, 0.12), (0.40, -0.50, 0.11), (0.84, -0.22, 0.09), (1.12, -0.02, 0.05)]
    ivy(m, main, 0.045, 0.20, (0, 0, 1), 0.026)
    ivy(m, [(x * 0.98, y - 0.05, z - 0.03) for x, y, z in main], 0.075, 0.22, (0, -0.4, 1), 0.012, SAGE)
    for x in (-1.10, 1.10):
        m.add(hoop(0.035, 0.03, 0.012, 8), BRASS, at=(x, -0.03, 0.05), tilt=(90, 0, 0))
    # 왼쪽이 길고 오른쪽으로 갈수록 짧다.
    for x, y, long in ((-1.00, -0.12, 1.05), (-0.78, -0.32, 0.82), (-0.52, -0.48, 0.42), (-0.12, -0.58, 0.60), (0.46, -0.46, 0.34), (1.00, -0.10, 0.62)):
        sway = random.uniform(-0.05, 0.05)
        ivy(m, [(x, y, 0.10), (x + sway, y - long * 0.4, 0.12), (x - sway, y - long * 0.75, 0.11), (x + sway, y - long, 0.10)], 0.070, 0.15, thick=0.009, coat=IVY if long > 0.5 else SAGE)
    for x, y, size, coat in ((-0.88, -0.24, 0.27, ROSE), (-0.70, -0.36, 0.19, ROSE), (-0.98, -0.44, 0.17, PEACH), (0.02, -0.58, 0.25, LILAC), (0.20, -0.52, 0.17, LILAC), (0.84, -0.24, 0.24, PEACH), (0.70, -0.34, 0.16, ROSE)):
        flower(m, (x, y, 0.18), (random.uniform(-0.4, 0.4), random.uniform(-0.1, 0.5), 1), coat, size)


ATLASES = [
    ["GiantFern", "BrokenArch", "RoseTrellis", "RootTangle"],
    ["CrystalCluster", "CrystalSpire", "GlassLantern", "GlassCloche"],
    ["PlanterBox", "LilyBasin", "CactusPots", "WateringCans"],
    ["PetalDrift", "HangingBasket", "GlowCaps", "VineSwag"],
]

build({
    "CrystalCluster": crystal_cluster, "CrystalSpire": crystal_spire, "GlassCloche": glass_cloche, "PlanterBox": planter_box, "GiantFern": giant_fern, "LilyBasin": lily_basin,
    "RoseTrellis": rose_trellis, "RootTangle": root_tangle, "GlassLantern": glass_lantern, "CactusPots": cactus_pots, "PetalDrift": petal_drift, "WateringCans": watering_cans,
    "HangingBasket": hanging_basket, "GlowCaps": glow_caps, "BrokenArch": broken_arch, "VineSwag": vine_swag,
}, ATLASES, hanging={"HangingBasket", "VineSwag"})
