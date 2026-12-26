"""태엽 탑의 저울 우물. 반으로 가른 모래시계의 돌테와 유리와 살, 저울 접시와 사슬, 태엽 열쇠, 망치, 모래 언덕을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/well.py -- \\
    game/assets/dressing/well.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다.
- 모래시계의 원점은 방의 한가운데(x 30)의 바닥이다. 서쪽 반만 만들고 게임이 돌려 동쪽에도 쓰므로 앞뒤가 같다. 꺾이는 자리는 sim/src/clock/well.rs의 GLASS와 같아야 한다.
- 접시와 단의 원점은 윗면의 가운데, 열쇠와 망치의 원점은 도는 축이다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import box, plank, rock, solid, worn

GLASS = [(6, 0), (6, 10), (9, 16), (15, 21), (22, 24), (22, 31), (13, 34), (8, 40), (5, 47), (5, 58)]
WEST = [Vector((x - 30, y)) for x, y in GLASS]
PORCH = 4.2
DUNE = [(39.5, 0.0), (47.0, 2.6), (54.0, 3.4)]
OLD = BRICK + (0x5C6064, 0x6A6A66)
BRASS = (0x8E6C34, 0x9A7538, 0x7E602E)
BRIGHT = (0xC79A48,)
BRONZE = (0x5E4630, 0x6A5034)
OAK = (0x4E3A28, 0x5A442E, 0x443222)
SAND = (0x9A7E52, 0xA4875A, 0x8E7349)
PALE = (0xC8C8C8, 0xB4B4B4, 0xD8D8D8)
# 그을음이 낀 것과 호박빛이 드물게 섞인다.
PANE = (0xFFFFFF, 0xD0D8E4, 0xA0ACBC, 0xF4F0E4, 0x7C8898, 0xB8C4D4, 0x98A4B4, 0xE8C890)
DEEP = 5.0


def legs(path):
    """마디마다 (처음, 방향, 길이, 바깥쪽의 각도)"""
    for a, b in zip(path, path[1:]):
        way = b - a
        yield a, way.normalized(), way.length, math.degrees(math.atan2(way.y, way.x))


def wall(m, path, ends=(True, True)):
    """안쪽 겉면이 path인 벽. 앞뒤의 잘린 면에는 돌을 물리고, 그 사이는 놋쇠 살에 끼운 유리다."""
    for a, way, long, turn in legs(path):
        count = max(2, round(long / 1.15))
        for z in (-1, 1):
            for k in range(count):
                s = (k + 0.5) / count * long
                p = a + way * s + Vector((-way.y, way.x)) * 0.50
                thick = random.uniform(0.92, 1.12)
                m.add(worn(cube(long / count - 0.025, thick, 0.92, 0.05), 0.022, 2.2), TRIM if k % 4 == 0 else OLD, (p.x - math.cos(math.radians(turn + 90)) * thick / 2, p.y - math.sin(math.radians(turn + 90)) * thick / 2, z * (DEEP - 0.44)), (0, 0, turn), shade=random.uniform(0.84, 1.12))
            # 안쪽 모서리에 두른 놋쇠 띠와 못
            q, e = a + Vector((way.y, -way.x)) * 0.02, a + way * long + Vector((way.y, -way.x)) * 0.02
            m.add(tube([(*q, z * 4.86), (*e, z * 4.86)], 0.11, 6, 1), BRASS)
            for k in range(int(long / 0.9)):
                p = q.lerp(e, (k + 0.5) / int(long / 0.9))
                m.add(lathe([(0.07, 0), (0.05, 0.05), (0, 0.06)], 6, wear=0), BRIGHT, (p.x, p.y, z * 5.0), (90 * z, 0, 0))
        # 그을린 유리와 가로지르는 살
        out = Vector((-way.y, way.x))
        p, q = a + out * 0.14, a + way * long + out * 0.14
        m.add(solid([(p.x, p.y, -4.2), (q.x, q.y, -4.2), (q.x, q.y, 4.2), (p.x, p.y, 4.2)], [(0, 1, 2, 3)]), (0x24343E,))
        for z in (-3.1, -1.05, 1.05, 3.1):
            m.add(tube([(*(a + out * 0.04), z), (*(a + way * long + out * 0.04), z)], 0.07, 5, 1), BRASS)
        for k in range(1, max(1, round(long / 2.2))):
            s = a + way * long * k / max(1, round(long / 2.2)) + out * 0.04
            m.add(tube([(*s, -4.3), (*s, 4.3)], 0.055, 5, 1), IRON)
    # 꺾이는 데를 죄는 굵은 띠
    for p in path[1:-1]:
        m.add(tube([(*p, -5.02), (*p, 5.02)], 0.27, 10, 1), BRASS)
        for z in (-5.06, 5.06):
            m.add(lathe([(0.42, -0.1), (0.42, 0.08), (0.30, 0.16), (0.16, 0.18), (0.12, 0.26), (0, 0.28)], 14, wear=0), BRONZE, (p.x, p.y, z), (90 if z > 0 else -90, 0, 0))


def raised(make, *args):
    """원점을 바닥에서 높이 30으로 올린다. 모형은 원점에서 33m 안에 든다."""
    def done(m):
        make(m, *args)
        bmesh.ops.translate(m.bm, vec=(0, -30, 0), verts=m.bm.verts)
    return done


def side(m):
    wall(m, WEST[1:])


def foot(m):
    wall(m, WEST[:2])
    m.add(tube([(*WEST[1], -5.02), (*WEST[1], 5.02)], 0.27, 10, 1), BRASS)


def porch(m):
    """들어서는 문이 뚫린 밑동과, 문 앞의 낮은 천장"""
    wall(m, [Vector((-24, PORCH)), WEST[1]])
    m.add(tube([(*WEST[1], -5.02), (*WEST[1], 5.02)], 0.27, 10, 1), BRASS)
    for z in (-1, 1):
        for k in range(8):
            m.add(worn(cube(0.72, 0.86, 0.9, 0.05), 0.02, 2.2), TRIM if k % 3 == 0 else OLD, (-29.6 + k * 0.76, PORCH - 0.02, z * 4.55), shade=random.uniform(0.85, 1.1))
    m.add(cube(6.0, 0.7, 8.4, 0.0), OLD, (-27.0, PORCH + 0.03, 0), shade=0.7)
    for k in range(4):
        m.add(cube(0.34, 0.3, 9.4, 0.04), OAK, (-29.2 + k * 1.5, PORCH - 0.26, 0))
    # 들어서면 머리 위로 넘어가는 테
    m.add(tube([(-24, PORCH, -5.02), (-24, PORCH, 5.02)], 0.24, 10, 1), BRASS)


def half(y):
    """높이 y에서 유리의 반폭"""
    for a, b in zip(WEST, WEST[1:]):
        if a.y <= y <= b.y:
            return -(a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y))


LONGS = (-1, -0.72, -0.38, 0, 0.38, 0.72, 1)
RINGS = [0, 3.4, 6.8, 10, 13, 16, 18.6, 21, 24, 27.5, 31, 34, 37, 40, 43.5, 47, 50.6, 54.2, 57.8]


def dip(f, y):
    """둥근 유리의 뒤쪽이라, 아래의 테는 가운데가 처지고 위의 테는 솟는다."""
    return (y - 27.5) / 27.5 * 1.1 * (1 - f * f)


def back(m):
    """뒤쪽 유리를 나누는 날줄과 씨줄. 겉이 z=0이고 앞으로 나온다."""
    for f in LONGS[1:-1]:
        path = [(f * half(y), y + dip(f, y), 0.10 + 0.25 * (1 - abs(f))) for y in RINGS]
        m.add(tube(path, 0.13 if f else 0.17, 6, 1), BRASS)
    for k, y in enumerate(RINGS[1:-1]):
        w = half(y)
        big = any(abs(y - p.y) < 0.1 for p in WEST)
        path = [(f * w, y + dip(f, y), 0.08 + 0.25 * (1 - abs(f))) for f in (-1, -0.75, -0.5, -0.25, 0, 0.25, 0.5, 0.75, 1)]
        m.add(tube(path, 0.19 if big else 0.10, 6, 2), BRONZE if big else IRON)
        if big:
            for f in LONGS[1:-1]:
                m.add(lathe([(0.34, 0), (0.30, 0.12), (0.16, 0.2), (0, 0.22)], 10, wear=0), BRIGHT, (f * w, y + dip(f, y), 0.22 + 0.25 * (1 - abs(f))), (90, 0, 0))


def glass(m, low, high):
    """날줄과 씨줄 사이의 납유리. 게임이 GLOW로 그린다. 몇 장은 깨져 없다."""
    for y0, y1 in ((a, b) for a, b in zip(RINGS, RINGS[1:]) if low <= a < high):
        for f0, f1 in zip(LONGS, LONGS[1:]):
            n, rows = 3, max(2, round((y1 - y0) / 1.2))
            for i in range(n):
                for j in range(rows):
                    if random.random() < 0.05:
                        continue
                    points = []
                    for u, v in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)):
                        u, v = (u + (0.05 if u == i else -0.05)) / n, (v + (0.05 if v == j else -0.05)) / rows
                        f, y = f0 + (f1 - f0) * u, y0 + (y1 - y0) * v
                        points.append((f * half(y), y + dip(f, y), 0.0))
                    m.add(bent(points, [(0, 1, 2, 3)]), PANE)


def shelf(m):
    """유리에서 뻗은 단. 14 x 10이고 -x쪽이 벽이다."""
    for i in range(7):
        for a, b in ((-5.0, -2.6), (-2.6, 0.2), (0.2, 2.7), (2.7, 5.0)):
            a, b = a + random.uniform(-0.2, 0.2) * (a > -5), b
            m.add(worn(cube(1.96, 0.26, b - a - 0.03, 0.03), 0.012, 2), TRIM if random.random() < 0.25 else BRICK, (-6 + i * 2.0, -0.26 + random.uniform(-0.015, 0.0), (a + b) / 2), shade=random.uniform(0.84, 1.12))
    m.add(cube(13.6, 0.44, 9.7, 0.0), OLD, (0, -0.70, 0), shade=0.7)
    # 접시를 마주한 끝은 놋쇠로 싸고 닳은 돌을 물렸다.
    for z in (-3.75, -1.25, 1.25, 3.75):
        m.add(worn(cube(0.5, 0.42, 2.44, 0.06), 0.02, 2), TRIM, (6.82, -0.45, z))
    m.add(tube([(7.02, -0.10, -4.9), (7.02, -0.10, 4.9)], 0.09, 6, 1), BRASS)
    for z in (-1, 1):
        for i in range(7):
            m.add(worn(cube(1.95, 0.46, 0.5, 0.05), 0.02, 2), OLD, (-6 + i * 2.0, -0.72, z * 4.75), shade=random.uniform(0.85, 1.1))
        m.add(tube([(-6.9, -0.30, z * 5.02), (6.9, -0.30, z * 5.02)], 0.07, 6, 1), BRASS)
    # 밑에서 받친 쇠 까치발. 유리벽 쪽이 깊다.
    for z in (-4.2, 0, 4.2):
        m.add(tube([(6.0, -0.8, z), (1.5, -1.3, z), (-2.6, -2.6, z), (-5.6, -5.2, z)], [0.10, 0.16, 0.20, 0.24], 7, 5), IRON)
        m.add(tube([(-1.0, -0.8, z), (-2.0, -1.5, z), (-2.6, -2.6, z)], 0.09, 6, 4), IRON)
        m.add(lathe([(0.0, -0.36), (0.30, -0.2), (0.36, 0), (0.30, 0.2), (0.0, 0.36)], 10, wear=0), BRASS, (-2.6, -2.6, z))


def pan(m):
    """저울 접시. 5 x 6이고 네 줄로 매단다. 가운데의 둥근 자리에는 게임이 열쇠의 빛을 넣는다."""
    m.add(cube(4.9, 0.30, 5.9, 0.05), BRONZE, (0, -0.36, 0))
    # 닳은 널을 깔고 놋쇠로 테를 둘렀다.
    for k in range(8):
        z = -2.45 + k * 0.7
        m.add(worn(cube(4.36, 0.10, 0.66, 0.015), 0.008, 3), OAK, (random.uniform(-0.02, 0.02), -0.10, z), shade=random.uniform(0.85, 1.15))
    for z in (-2.84, 2.84):
        m.add(cube(5.0, 0.20, 0.32, 0.05), BRASS, (0, -0.18, z))
    for x in (-2.34, 2.34):
        m.add(cube(0.32, 0.20, 5.4, 0.05), BRASS, (x, -0.18, 0))
    m.add(mould(arc(0, 0, 1.45, 0, 360, 36)[:-1], [(-0.10, 0.0), (-0.06, 0.03), (0.06, 0.03), (0.10, 0.0)], True), BRIGHT, tilt=(-90, 0, 0))
    m.add(mould(arc(0, 0, 0.62, 0, 360, 24)[:-1], [(-0.05, 0.0), (-0.03, 0.03), (0.03, 0.03), (0.05, 0.0)], True), BRIGHT, tilt=(-90, 0, 0))
    # 배처럼 휜 밑과 늘어진 추
    rings = [[(x * 2.4, y, z * 2.9) for x, z in ((a * s, b * s) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1)))] for y, s in ((-0.34, 0.98), (-0.62, 0.86), (-0.86, 0.55), (-0.98, 0.2))]
    m.add(loft(rings), BRASS)
    m.add(lathe([(0, -1.9), (0.22, -1.75), (0.34, -1.45), (0.26, -1.15), (0.12, -1.0), (0.12, -0.9)], 12, wear=0), BRONZE)
    for x in (-1, 1):
        for z in (-1, 1):
            m.add(lathe([(0.20, -0.04), (0.20, 0.06), (0.10, 0.16), (0.08, 0.30), (0, 0.32)], 8, wear=0), BRIGHT, (x * 2.3, 0, z * 2.76))
            m.add(tube([(x * 2.3, 0.2, z * 2.76), (x * 0.35, 3.3, z * 0.45)], 0.045, 5, 1), IRON)
    # 네 줄이 모이는 멍에
    m.add(cube(1.1, 0.26, 1.2, 0.06), BRASS, (0, 3.24, 0))
    m.add(lathe([(0.30, 3.5), (0.34, 3.6), (0.20, 3.8), (0.12, 3.95), (0, 4.0)], 10, wear=0), BRONZE)


def links(m):
    """사슬 한 토막. 높이 2이고 원점이 밑이다."""
    m.add(chain([(0, 0, 0), (0, 2.0, 0)], 0.62, 0.08, 4), (0x9A9CA0, 0x8A8C92))


def rail(m):
    """접시가 타고 오르는 벽의 톱니 레일 한 토막. 높이 4이고 원점이 밑의 가운데다."""
    for x in (-0.55, 0.55):
        m.add(cube(0.16, 4.0, 0.22, 0.02), IRON, (x, 0, 0.11))
    m.add(cube(0.5, 4.0, 0.12, 0.02), BRONZE, (0, 0, 0.08))
    for k in range(8):
        m.add(cube(0.44, 0.2, 0.2, 0.03), BRASS, (0, 0.15 + k * 0.5, 0.2))
    m.add(cube(1.5, 0.3, 0.16, 0.03), BRASS, (0, 1.85, 0.08))


def key(m):
    """나비 모양의 태엽 열쇠. 축이 +z이고 폭이 3이다. 게임이 돌리고 주인의 빛깔을 곱한다."""
    for s in (-1, 1):
        m.add(tube([(s * 0.22, 0.16, 0), (s * 0.70, 0.62, 0), (s * 1.30, 0.66, 0), (s * 1.52, 0.0, 0), (s * 1.30, -0.66, 0), (s * 0.70, -0.62, 0), (s * 0.22, -0.16, 0)], [0.12, 0.17, 0.19, 0.17, 0.19, 0.17, 0.12], 8, 5), PALE)
        m.add(tube([(s * 0.3, 0, 0), (s * 1.45, 0, 0)], [0.13, 0.07], 6, 1), IRON)
        m.add(lathe([(0, -0.18), (0.17, -0.10), (0.20, 0), (0.17, 0.10), (0, 0.18)], 8, wear=0), PALE, (s * 0.92, 0, 0))
    m.add(lathe([(0.26, -0.9), (0.26, -0.7), (0.20, -0.62), (0.20, -0.3), (0.40, -0.22), (0.42, 0.16), (0.30, 0.24), (0, 0.26)], 14, wear=0), PALE, tilt=(90, 0, 0))


def seat(m):
    """열쇠가 꽂히는 판. 뒤가 z=0이고 지름이 4.2다."""
    m.add(lathe([(2.1, 0), (2.1, 0.14), (1.96, 0.24), (1.80, 0.20), (1.74, 0.12), (0, 0.12)], 36, wear=0), BRONZE, tilt=(90, 0, 0))
    for k in range(12):
        a = math.radians(30 * k)
        m.add(cube(0.12, 0.34, 0.07, 0.015), BRIGHT, (1.92 * math.sin(a) - 0.17 * math.sin(a), 1.92 * math.cos(a) - 0.17 * math.cos(a), 0.24), (0, 0, -30 * k))
    m.add(lathe([(0.55, 0.1), (0.55, 0.34), (0.42, 0.42), (0, 0.42)], 18, wear=0), IRON, tilt=(90, 0, 0))


def hammer(m):
    """축에서 6m 늘어진 망치. +x로 친다."""
    m.add(lathe([(0.62, -0.35), (0.62, 0.35), (0.40, 0.45), (0, 0.45)], 16, wear=0), BRONZE, tilt=(90, 0, 0))
    m.add(tube([(0, 0, 0), (0, -5.4, 0)], [0.20, 0.15], 8, 1), IRON)
    for y in (-1.2, -2.6, -4.0):
        m.add(lathe([(0.26, -0.1), (0.29, 0), (0.26, 0.1)], 10, wear=0), BRASS, (0, y, 0))
    m.add(lathe([(0.72, -1.15), (0.86, -1.0), (0.86, -0.62), (0.62, -0.5), (0.62, 0.5), (0.86, 0.62), (0.86, 1.0), (0.72, 1.15)], 16, 0.03, wear=0.01), OLD, (0, -5.9, 0), (0, 0, 90))
    for x in (-0.42, 0.42):
        m.add(lathe([(0.66, -0.09), (0.68, 0), (0.66, 0.09)], 16, wear=0), BRASS, (x, -5.9, 0), (0, 0, 90))
    m.add(cube(0.5, 1.0, 0.7, 0.05), IRON, (0, -5.75, 0))


def leaf_(m):
    """목을 막은 한 짝. 8 x 0.6 x 10이고 모래가 굳어 붙었다. +x쪽 끝이 가운데다."""
    for k in range(9):
        m.add(worn(cube(7.9, 0.34, 1.06, 0.03), 0.02, 2), IRON if k % 3 == 0 else BRONZE, (0, -0.17, -4.44 + k * 1.11), shade=random.uniform(0.8, 1.1))
    for x in (-3.0, 0, 3.0):
        m.add(cube(0.5, 0.60, 9.9, 0.05), IRON, (x, -0.30, 0))
        for z in (-4.96, 4.96):
            m.add(lathe([(0.15, 0), (0.12, 0.08), (0, 0.1)], 8, wear=0), BRIGHT, (x, 0, z), (90 if z > 0 else -90, 0, 0))
    for k in range(8):
        m.add(cube(0.34, 0.44, 0.9, 0.08), IRON, (4.0, -0.22, -4.3 + k * 1.25))
    # 틈으로 흘러 굳은 모래
    for k in range(16):
        s = random.uniform(0.5, 1.3)
        m.add(rock(s, s * 0.55, s, 2, 9, 0.2, 0.0), SAND, (random.uniform(-3.6, 3.6), random.uniform(-0.62, -0.42), random.uniform(-4.4, 4.6)))


def heap(count, wide, deep, tall, seed):
    """모래 더미. 밑이 y=0이다."""
    def make(m):
        noise_at = Vector((seed, seed * 0.7, 3))
        n, k = count, max(6, round(count * deep / wide))
        points = []
        for i in range(n + 1):
            for j in range(k + 1):
                u, v = i / n * 2 - 1, j / k * 2 - 1
                r = min(1.0, math.hypot(u, v))
                y = tall * (0.5 + 0.5 * math.cos(math.pi * r)) + noise.noise(Vector((u * 3, v * 3, 0)) + noise_at) * 0.12 * tall * (1 - r)
                points.append((u * wide / 2, max(0, y) - 0.02, v * deep / 2))
        faces = [(i * (k + 1) + j, i * (k + 1) + j + 1, (i + 1) * (k + 1) + j + 1, (i + 1) * (k + 1) + j) for i in range(n) for j in range(k)]
        m.add(bent(points, faces), SAND)
    return make


def dune(m):
    """동쪽 유리에 기댄 모래 언덕. 걷는 선은 DUNE과 같고 원점은 방 한가운데의 바닥이다."""
    n, k = 40, 22
    def top(x):
        for (x0, y0), (x1, y1) in zip(DUNE, DUNE[1:]):
            if x <= x1:
                return y0 + (y1 - y0) * max(0, x - x0) / (x1 - x0)
        return DUNE[-1][1]
    points = []
    for i in range(n + 1):
        for j in range(k + 1):
            x, z = 39.0 + 15.2 * i / n, -5 + 10 * j / k
            # 걷는 가운데는 규칙의 면에 맞추고 앞뒤로 물결지게 한다.
            edge = max(0, abs(z) - 2.2) / 2.8
            ripple = 0.035 * math.sin(x * 5.2 + noise.noise(Vector((x * 0.4, z * 0.5, 1))) * 5) * min(1, max(0, x - 39.6))
            points.append((x - 30, top(x) + ripple + edge * edge * (0.5 if z < 0 else -0.35) * min(1, max(0, (x - 39.5) / 4)) + 0.02, z))
    faces = [(i * (k + 1) + j, i * (k + 1) + j + 1, (i + 1) * (k + 1) + j + 1, (i + 1) * (k + 1) + j) for i in range(n) for j in range(k)]
    m.add(bent(points, faces), SAND)
    front = [(x, y, z) for x, y, z in points[k::k + 1]]
    m.add(bent([p for x, y, z in front for p in ((x, y, z), (x, -0.1, z))], [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(n)]), SAND, shade=0.8)
    # 언덕에 반쯤 묻힌 옛 톱니와 금 간 돌
    for x, y, z, r, lean in ((45.5, 2.1, -3.9, 1.3, 20), (50.5, 3.2, -4.0, 0.9, -25), (42.0, 1.0, 4.1, 0.55, 70)):
        teeth = 14
        for t in range(teeth):
            a = math.tau * t / teeth
            m.add(cube(0.36 * r, 0.4 * r, 0.22, 0.02), BRONZE, (x - 30 + math.cos(a) * r, y + math.sin(a) * r, z), (0, 0, math.degrees(a) - 90))
        m.add(mould(arc(0, 0, r * 0.84, 0, 360, 24)[:-1], [(-0.16 * r, -0.1), (-0.16 * r, 0.1), (0.16 * r, 0.1), (0.16 * r, -0.1)], True), BRASS, (x - 30, y, z), (0, lean * 0.3, 0))
    for x, z, s in ((44.0, 3.8, 0.9), (48.6, 4.0, 0.7), (52.6, -3.6, 1.2)):
        m.add(rock(s * 1.4, s, s, 3, 12), OLD, (x - 30, top(x) + 0.05, z))


OPEN = {"wall": False, "deep": 0.9}
BUILD = [
    ("WellSide", raised(side), OPEN), ("WellFoot", foot, OPEN), ("WellPorch", porch, OPEN),
    ("WellBack", raised(back), {"wall": True, "deep": 0.6}), ("GlassBowl", raised(glass, 0, 21), {"glow": True}), ("GlassNeck", raised(glass, 21, 34), {"glow": True}), ("GlassCrown", raised(glass, 34, 60), {"glow": True}),
    ("WellShelf", shelf, OPEN),
    ("ScalePan", pan, OPEN), ("ScaleChain", links, {"wall": False, "deep": 0.2}), ("ScaleRail", rail, {"wall": True, "deep": 0.3}), ("ArborKey", key, {"wall": False, "deep": 0.3}), ("KeySeat", seat, {"wall": True, "deep": 0.3}),
    ("WellHammer", hammer, OPEN), ("SandPlug", leaf_, OPEN), ("SandHeap", heap(16, 1.0, 1.0, 1.0, 5), {"wall": False, "deep": 0.3, "smooth": 180}), ("SandDune", dune, {"wall": False, "deep": 0.9, "smooth": 60}),
]

if __name__ == "__main__":
    export(BUILD)
