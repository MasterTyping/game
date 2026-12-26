"""바람의 정원에서 손대고 타고 읽는 장치들. 골짜기의 물레바퀴와 다리, 반쪽 열쇠, 풍차의 매단 받침, 문 위의 문장, 화로 기둥, 언덕의 돌단과 내려온 날개.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/gardenworks.py -- \\
    game/assets/dressing/gardenworks.glb [미리보기.png] [만들 모형 이름 ...]

- ValleyWheel의 원점은 도는 축이다. 반지름은 sim/src/garden/wheel.rs의 REACH와 같고 살은 널마다 하나다.
- ValleyPier의 원점은 레일의 윗면이고 폭이 10인 한 칸이다.
- 열쇠 반쪽은 부러진 자리가 원점이고, 둘을 겹쳐 놓으면 하나가 된다.
- MillCradle, FirePerch, HillSail, HillDeck의 원점은 윗면의 가운데다. 문장의 원점은 벽에 닿은 가운데다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from well import *
from kit import hexed, leaf

WOOD = (0x6A5444, 0x5C4A3E, 0x74604C, 0x4E3E34)
RUST = (0x4A4440, 0x5A4A3E, 0x3E4148)
BRASS = (0x9A7A3E, 0x86683A)
STEEL = (0x5A6068, 0x4C525A)
SAILCLOTH = (0x9A9280, 0x8A8272, 0xA69C88)
REACH, PLANKS = 9.0, 10


def rod(path, w, t, closed=False):
    """앞뒤가 같은 살. 폭이 2w, 두께가 2t다."""
    return mould(path, [(-w, t * 0.4), (-w * 0.5, t), (w * 0.5, t), (w, t * 0.4), (w, -t * 0.4), (w * 0.5, -t), (-w * 0.5, -t), (-w, -t * 0.4), (-w, t * 0.4)], closed)


def ring(r, n):
    return arc(0, 0, r, 360, 0, n)[:-1]


def studs(m, points, z, r):
    for x, y in points:
        m.add(lathe([(r, 0), (r * 0.8, r * 0.55), (r * 0.3, r * 0.8)], 6, wear=0), BRASS, (x, y, z), (90, 0, 0))


def gem(m, at, r, deep, colors, sides):
    m.add(lathe([(r, 0), (r * 0.94, deep * 0.45), (r * 0.55, deep), (0, deep)], sides, wear=0), colors, at, (90, 0, 0), shade=1.15)


def polar(r, a, z=0.0):
    return (r * math.cos(a), r * math.sin(a), z)


def wheel(m):
    """바깥 테는 덧판을 어긋나게 댄 두 겹이고, 이은 자리마다 쇠띠와 못을 박았다."""
    count = PLANKS * 2
    for layer, (z, shift) in enumerate(((-0.13, 0.0), (0.13, 0.5))):
        for k in range(count):
            a, b = math.tau * (k + shift) / count + 0.006, math.tau * (k + shift + 1) / count - 0.006
            points = [(*polar(r, t)[:2], z + d) for d in (-0.12, 0.12) for r, t in ((8.5, a), (9.42, a), (9.47, (a + b) / 2), (9.42, b), (8.5, b), (8.55, (a + b) / 2))]
            m.add(solid(points, [tuple(range(6)), tuple(range(6, 12))] + [(j, (j + 1) % 6, 6 + (j + 1) % 6, 6 + j) for j in range(6)]), WOOD, shade=random.uniform(0.8, 1.12))
    m.add(tube([polar(9.44, math.tau * k / 48) for k in range(49)], 0.07, 4, 1), STEEL)
    for k in range(count):
        a = math.tau * k / count
        m.add(cube(1.02, 0.34, 0.6, 0.0), RUST, tuple(Vector(polar(8.98, a)) - Vector(polar(0.17, a + math.pi / 2))), (0, 0, math.degrees(a)))
        studs(m, [polar(r, a)[:2] for r in (8.7, 9.25)], 0.3, 0.06)
    for k in range(PLANKS):
        a = math.tau * k / PLANKS
        way = Vector(polar(1, a))
        m.add(tube([way * 0.9, way * 4.8, way * 8.6], [0.25, 0.19, 0.16], 6, 1), WOOD, shade=random.uniform(0.85, 1.1))
        m.add(tube([way * 1.0, way * 1.9], [0.31, 0.24], 6, 1), RUST)
        # 살과 살을 엇갈려 버티는 쇠막대
        m.add(tube([Vector(polar(4.6, a)), Vector(polar(8.5, a + math.tau / count))], 0.05, 4, 1), STEEL)
        m.add(tube([Vector(polar(4.6, a)), Vector(polar(8.5, a - math.tau / count))], 0.05, 4, 1), STEEL)
    m.add(tube([polar(4.6, math.tau * k / 20) for k in range(21)], 0.09, 5, 1), RUST)
    for side in (-1, 1):
        m.add(lathe([(1.25, 0), (1.25, 0.28), (1.0, 0.36), (0.85, 0.36), (0.62, 0.6), (0.3, 0.72), (0, 0.74)], 14, wear=0), RUST, tilt=(90 * side, 0, 0), shade=1.15)
    for k in range(PLANKS):
        a = math.tau * (k + 0.5) / PLANKS
        gem(m, polar(1.08, a, 0.3), 0.09, 0.08, BRASS, 6)


def pier(m):
    """레일 한 칸: 뾰족한 홍예 하나와 두 기둥의 반쪽, 바퀴에 닳은 쇠레일."""
    for n in range(8):
        m.add(worn(cube(1.22, 0.42, 1.8, 0.03), 0.02, 2.0), TRIM, (-4.375 + n * 1.25, -0.5, 0), shade=random.uniform(0.85, 1.08))
    m.add(cube(10.0, 0.08, 0.7, 0.0), RUST, (0, -0.08, 0))
    for z in (-0.4, 0.4):
        m.add(cube(10.0, 0.14, 0.09, 0.0), STEEL, (0, -0.06, z))
    path = arch(3.7, -9.0, -6.0, 5.2, 6, 2)
    for piece in stones(path, 0.0, 0.8, 1.5, 0.03):
        m.add(piece, TRIM, (0, 0, -0.75), shade=random.uniform(0.8, 1.05))
    # 홍예의 안쪽 면
    m.add(bent([(*p, z) for z in (-0.75, 0.75) for p in path], [(k + 1, k, len(path) + k, len(path) + k + 1) for k in range(len(path) - 1)]), OLD, shade=0.7)
    m.add(bent([(*p, z) for z in (-0.75, 0.75) for p in path], [(k, k + 1, len(path) + k + 1, len(path) + k) for k in range(len(path) - 1)]), OLD, shade=0.7)
    for side in (-1, 1):
        for j in range(17):
            y = -1.35 - j * 0.86
            # 홍예의 바깥을 채우는 돌
            edge = max([abs(x) for x, py in path if abs(py - y) < 1.4] or [0.0])
            inner = edge + 0.55 if y > -9.4 else 3.75
            if inner < 4.9:
                w = 5.0 - inner
                m.add(cube(w - 0.02, 0.83, 1.4 + 0.1 * (j % 2), 0), OLD, (side * (inner + w / 2), y, 0), shade=random.uniform(0.72, 1.02))
        m.add(cube(1.5, 0.35, 1.9, 0.05), TRIM, (side * 4.25, -9.2, 0))


def key_part(bow):
    """가시 덩굴이 감긴 쇠열쇠의 반쪽. 전체 길이는 2.2다."""
    def make(m):
        if bow:
            for z in (-0.045, 0.045):
                m.add(rod(ring(0.44, 24), 0.05, 0.06, True), STEEL, (0, 0.72, z))
            for k in range(4):
                a = math.radians(45 + 90 * k)
                m.add(rod([(0.2 * math.cos(a) + 0.19 * math.cos(t), 0.72 + 0.2 * math.sin(a) + 0.19 * math.sin(t)) for t in (math.tau * -j / 10 for j in range(10))], 0.022, 0.05, True), BRASS)
            for k in range(5):
                a = math.radians(-18 + 54 * k)
                m.add(lathe([(0.07, 0), (0.035, 0.1), (0, 0.24)], 5, wear=0), STEEL, (0.48 * math.cos(a), 0.72 + 0.48 * math.sin(a), 0), (0, 0, math.degrees(a) - 90))
            m.add(tube([(0, 0.3, 0), (0, 0.04, 0)], [0.085, 0.08], 8, 1), STEEL)
            m.add(lathe([(0.09, -0.05), (0.15, 0), (0.09, 0.05)], 10, wear=0), BRASS, (0, 0.24, 0))
            side = 1
        else:
            m.add(tube([(0, -0.02, 0), (0, -1.0, 0)], [0.08, 0.075], 8, 1), STEEL)
            m.add(lathe([(0, -1.14), (0.09, -1.08), (0.11, -1.0), (0.075, -0.94)], 8, wear=0), BRASS)
            for y, long in ((-0.9, 0.48), (-0.72, 0.3), (-0.56, 0.46)):
                m.add(cube(long, 0.13, 0.12, 0.015), STEEL, (long / 2, y, 0))
                m.add(cube(0.12, 0.2, 0.12, 0.015), BRASS, (long - 0.04, y - 0.035, 0))
            m.add(lathe([(0.085, -0.04), (0.12, 0), (0.085, 0.04)], 10, wear=0), BRASS, (0, -0.34, 0))
            side = -1
        # 부러진 자리의 뾰족한 쇳결과 감고 오르는 가시
        for k in range(5):
            a = math.tau * k / 5
            m.add(lathe([(0.03, 0), (0, 0.06 + 0.03 * (k % 3))], 4, wear=0), (0x9AA2AC,), (0.045 * math.cos(a), side * 0.02, 0.045 * math.sin(a)), (0 if side < 0 else 180, 0, 0))
        path = [(0.1 * math.cos(1.3 * k), side * (0.1 + 0.075 * k) if bow else -0.1 - 0.075 * k, 0.1 * math.sin(1.3 * k)) for k in range(5 if bow else 9)]
        m.add(tube(path, [0.028, 0.024, 0.012], 5, 2), (0x5A4A40,))
        for p in path[1::2]:
            m.add(lathe([(0.018, 0), (0, 0.09)], 4, wear=0), (0x8A7A66,), p, (0, 0, -80 if p[0] > 0 else 80))
    return make


def key_glass(m):
    """머리의 네 잎과 허리에 박힌 유리. 게임이 빛깔을 준다."""
    for k in range(4):
        a = math.radians(45 + 90 * k)
        m.add(lathe([(0, -0.03), (0.18, -0.02), (0.18, 0.02), (0, 0.03)], 10, wear=0), PALE, (0.2 * math.cos(a), 0.72 + 0.2 * math.sin(a), 0), (90, 0, 0))
    m.add(lathe([(0, -0.09), (0.11, -0.03), (0.11, 0.03), (0, 0.09)], 8, wear=0), PALE, (0, 0.72, 0), (90, 0, 0))


def cradle(m):
    """사슬에 매단 쇠 받침. 네 귀의 고리는 x ±1.35, z ±0.6에 있다."""
    for x in (-0.95, 0.0, 0.95):
        m.add(cube(0.9, 0.07, 1.36, 0.015), WOOD, (x, -0.07, 0), shade=random.uniform(0.85, 1.1))
    for z in (-0.72, 0.72):
        m.add(cube(2.9, 0.2, 0.07, 0.0), RUST, (0, -0.2, z))
        studs(m, [(x, -0.1) for x in (-1.2, -0.6, 0.0, 0.6, 1.2)], z + 0.035, 0.045)
        # 밑으로 늘어진 쇠 덩굴
        for side in (-1, 1):
            m.add(tube([(side * 1.4, -0.15, z), (side * 1.1, -0.55, z), (side * 0.5, -0.62, z), (side * 0.35, -0.42, z), (side * 0.55, -0.34, z)], [0.045, 0.04, 0.02], 5, 3), RUST)
        m.add(lathe([(0, -0.75), (0.09, -0.6), (0.05, -0.45), (0.1, -0.3), (0.05, -0.18)], 6, wear=0), BRASS, (0, 0, z))
    for x in (-1.42, 1.42):
        m.add(cube(0.07, 0.2, 1.5, 0.0), RUST, (x, -0.2, 0))
        m.add(rod(ring(0.11, 10), 0.03, 0.035, True), BRASS, (x, 0.1, 0), (0, 90, 0))


def crest(kind):
    """돌 둘레 안에 돋을새김한 청동 문장. 지름은 2.0이다."""
    def make(m):
        m.add(lathe([(1.0, 0), (1.0, 0.16), (0.9, 0.24), (0.84, 0.24), (0.78, 0.1), (0, 0.06)], 28, wear=0), TRIM, tilt=(90, 0, 0))
        for k in range(8):
            a = math.tau * (k + 0.5) / 8
            gem(m, polar(0.87, a, 0.24), 0.05, 0.04, BRASS, 6)
        deep = (0x6E5C40, 0x7A6646)
        up = 0.1
        if kind == "tree":
            m.add(tube([(0, -0.66, up), (0.03, -0.3, up + 0.04), (0, 0.05, up + 0.04)], [0.12, 0.07, 0.05], 6, 2), deep)
            for side, x, y in ((-1, 0.5, 0.25), (1, 0.5, 0.3), (-1, 0.28, 0.55), (1, 0.25, 0.6), (-1, 0.5, -0.05), (1, 0.48, -0.02)):
                m.add(tube([(0, -0.15, up + 0.04), (side * x * 0.5, y * 0.55, up + 0.05), (side * x, y, up)], [0.05, 0.035, 0.015], 5, 2), deep)
                for k in range(3):
                    m.add(leaf(0.22, 0.13, 0.4, 0.2, 2), (0x7C8A58, 0x6A7A4E), (side * x, y, up + 0.03), (70, 0, side * (30 + 60 * k)))
            for side in (-1, 1):
                m.add(tube([(0, -0.55, up), (side * 0.2, -0.68, up), (side * 0.36, -0.66, up)], [0.05, 0.015], 5, 2), deep)
        elif kind == "rose":
            for ring_, (r, count, size) in enumerate(((0.42, 6, 0.27), (0.22, 5, 0.2))):
                for k in range(count):
                    a = math.tau * (k + 0.5 * ring_) / count
                    m.add(rock(size * 1.9, size * 1.5, 0.16, 1, 0, 0.0, 0.0), (0x9A5058, 0x8A444E), (r * math.cos(a), r * math.sin(a) - size * 0.75, up + 0.06 * ring_))
            gem(m, (0, 0, up + 0.12), 0.13, 0.1, BRASS, 8)
        elif kind == "thistle":
            m.add(tube([(0.06, -0.7, up), (-0.04, -0.35, up + 0.03), (0, 0.0, up + 0.03)], [0.05, 0.04], 6, 2), (0x5E6E4E,))
            m.add(lathe([(0.05, -0.05), (0.24, 0.08), (0.26, 0.22), (0.16, 0.34)], 9, wear=0, squash=0.6), (0x5E6E4E, 0x6A7A58), (0, 0, up))
            for k in range(9):
                a = math.radians(30 + 15 * k)
                m.add(tube([(0.1 * math.cos(a), 0.3, up + 0.03), (0.42 * math.cos(a), 0.3 + 0.36 * math.sin(a), up + 0.05)], [0.035, 0.012], 4, 1), (0x8E5A9C, 0x7E4E8C))
            for side in (-1, 1):
                for y in (-0.5, -0.3):
                    m.add(tube([(0, y, up), (side * 0.25, y + 0.05, up + 0.04), (side * 0.5, y + 0.22, up)], [0.06, 0.05, 0.006], 4, 2), (0x5E6E4E,))
        elif kind == "sails":
            for k in range(4):
                a = 90 * k + 20
                m.add(cube(0.7, 0.05, 0.06, 0.0), deep, tuple(Vector(polar(0.35, math.radians(a), up + 0.05))), (0, 0, a))
                t = Matrix.Rotation(math.radians(a), 3, "Z")
                for j in range(3):
                    p = t @ Vector((0.26 + 0.18 * j, 0.14, up + 0.05))
                    m.add(cube(0.14, 0.2, 0.03, 0.0), SAILCLOTH, tuple(p - t @ Vector((0, 0.1, 0))), (0, 0, a), shade=random.uniform(0.85, 1.1))
            gem(m, (0, 0, up + 0.06), 0.12, 0.12, BRASS, 8)
        else:
            m.add(cube(0.5, 0.78, 0.12, 0.02), TRIM, (0, -0.6, up))
            for j in range(5):
                m.add(cube(0.54, 0.02, 0.13, 0.0), OLD, (0, -0.5 + 0.15 * j, up), shade=0.6)
            m.add(cube(0.62, 0.1, 0.16, 0.0), TRIM, (0, 0.18, up))
            for x in (-0.24, 0.0, 0.24):
                m.add(cube(0.14, 0.16, 0.16, 0.0), TRIM, (x, 0.28, up))
            m.add(cube(0.1, 0.24, 0.14, 0.0), (0xF0B050,), (0, -0.2, up + 0.005))
            for side in (-1, 1):
                m.add(cube(0.24, 0.34, 0.1, 0.0), OLD, (side * 0.4, -0.6, up))
    return make


def perch(m):
    """화로를 높이 받치는 돌기둥. 밑은 -4이고 게임이 높이에 맞춘다."""
    m.add(hexed([(0.66, -0.16), (0.66, 0.0)], 8, 0.02, 0), TRIM)
    m.add(hexed([(0.26, -0.72), (0.34, -0.55), (0.56, -0.24), (0.6, -0.16)], 8, 0, 0), OLD)
    m.add(hexed([(0.24, -3.5), (0.21, -0.72)], 8, 0, 0), TRIM)
    m.add(hexed([(0.29, -0.8), (0.29, -0.7)], 8, 0.01, 0), TRIM)
    m.add(hexed([(0.5, -4.0), (0.5, -3.75), (0.34, -3.6), (0.3, -3.45)], 8, 0, 0), OLD)
    # 기둥을 감고 오른 쇠 덩굴. 불씨가 오르는 길이다.
    m.add(tube([(0.3 * math.cos(0.9 * k), -3.5 + 0.3 * k, 0.3 * math.sin(0.9 * k)) for k in range(11)], [0.05, 0.04, 0.03], 5, 2), RUST)
    for k in range(1, 10, 2):
        a = 0.9 * k
        m.add(lathe([(0.03, 0), (0, 0.17)], 4, wear=0), RUST, (0.3 * math.cos(a), -3.5 + 0.3 * k, 0.3 * math.sin(a)), (0, -math.degrees(a), -70))


def sail(m):
    """내려온 풍차 날개. 길이 9.2, 폭 4.4이고 못 박은 널의 윗면이 y 0이다."""
    for k in range(12):
        x = -4.6 + 9.2 * (k + 0.5) / 12
        m.add(cube(0.74, 0.12, 4.36 - 0.12 * (k * 5 % 3), 0.02), WOOD, (x, -0.12, 0.03 * (k % 3 - 1)), shade=random.uniform(0.75, 1.15))
    for z in (-1.9, 0.0, 1.9):
        m.add(cube(9.2, 0.3, 0.26, 0.03), WOOD, (0, -0.42, z), shade=0.8)
    for x in (-4.3, 0.0, 4.3):
        for z in (-1.9, 1.9):
            m.add(cube(0.24, 0.38, 0.5, 0.0), RUST, (x, -0.45, z), shade=1.2)
    # 가장자리 밑으로 해진 돛천
    for k in range(10):
        for side in (-1, 1):
            x, long = -4.5 + 0.9 * k, random.uniform(0.3, 1.1)
            p = [(x, -0.35, side * 2.1), (x + 0.86, -0.35, side * 2.1), (x + 0.7, -0.4 - long, side * 2.2), (x + 0.2, -0.4 - long * 0.8, side * 2.24)]
            m.add(bent(p, [(0, 1, 2, 3)]), SAILCLOTH, shade=random.uniform(0.6, 1.0))
            m.add(bent(p, [(3, 2, 1, 0)]), SAILCLOTH, shade=random.uniform(0.6, 1.0))


def deck(m):
    """바람에 떠 있는 돌단. 5.2의 네모이고 귀마다 청동 못, 밑은 뜯긴 돌이다."""
    for i in range(4):
        for k in range(4):
            m.add(cube(1.27, 0.3, 1.27, 0.03), TRIM if (i + k) % 3 else OLD, (-1.95 + 1.3 * i, -0.3, -1.95 + 1.3 * k), shade=random.uniform(0.82, 1.08))
    m.add(cube(4.7, 0.5, 4.7, 0.08), OLD, (0, -0.78, 0), shade=0.85)
    for k in range(16):
        a = math.tau * k / 16
        m.add(worn(cube(random.uniform(0.9, 1.4), random.uniform(0.7, 1.5), 0.8, 0.05), 0.04, 2.0), OLD, (1.75 * math.cos(a), -2.0 + random.uniform(-0.3, 0.3), 1.75 * math.sin(a)), (0, -math.degrees(a) + 90, random.uniform(-6, 6)), shade=random.uniform(0.6, 0.9))
    m.add(rock(3.6, 2.2, 3.6, 2, 8, 0.1, 0.0), OLD, (0, -3.6, 0), shade=0.7)
    # 부러진 깃대와 찢긴 깃발. 멀리서도 오를 곳이 보인다.
    x, z = 2.25, 2.25
    m.add(lathe([(0.24, 0), (0.2, 0.2), (0.09, 0.3)], 8, wear=0), RUST, (x, 0, z))
    m.add(tube([(x, 0.2, z), (x, 1.9, z), (x + 0.05, 3.5, z)], [0.07, 0.06, 0.04], 6, 2), RUST)
    m.add(tube([(x + 0.1, 3.1, z), (x - 1.2, 3.05, z)], [0.04, 0.03], 5, 1), RUST)
    m.add(lathe([(0.03, 0), (0.09, 0.12), (0, 0.42)], 6, wear=0), BRASS, (x + 0.05, 3.5, z))


def pennon(m):
    """HillDeck의 깃대에 걸린 해진 깃발. 게임이 천의 색을 준다."""
    cols, rows = 6, 5
    drop = [0.62, 0.85, 0.6, 0.95, 0.7, 0.8, 0.5]
    at = lambda i, j: (2.2 - 1.2 * i / cols, 3.05 - drop[i] * j / rows, 2.25 + 0.09 * math.sin(i * 1.6 + j * 0.7) * j / rows)
    points = [at(i, j) for i in range(cols + 1) for j in range(rows + 1)]
    n = rows + 1
    faces = [(i * n + j, i * n + j + 1, (i + 1) * n + j + 1, (i + 1) * n + j) for i in range(cols) for j in range(rows) if (i, j) not in ((1, 4), (4, 4))]
    m.add(bent(points, faces), (0xDADADA, 0xC8C8C8), loose=True)
    m.add(bent(points, [f[::-1] for f in faces]), (0xDADADA, 0xC8C8C8), loose=True)


FREE = {"wall": False, "deep": 0.3}
BUILD = [
    ("ValleyWheel", wheel, FREE), ("ValleyPier", pier, FREE), ("KeyBow", key_part(True), FREE), ("KeyGlass", key_glass, {"glow": True}), ("KeyBit", key_part(False), FREE),
    ("MillCradle", cradle, FREE), ("CrestTree", crest("tree"), FREE), ("CrestRose", crest("rose"), FREE), ("CrestThistle", crest("thistle"), FREE), ("CrestSails", crest("sails"), FREE), ("CrestTower", crest("tower"), FREE),
    ("FirePerch", perch, FREE), ("HillSail", sail, FREE), ("HillDeck", deck, FREE), ("HillPennon", pennon, FREE),
]

if __name__ == "__main__":
    export(BUILD)
