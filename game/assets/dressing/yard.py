"""정원의 앞마당. 말편자처럼 감싸는 회랑의 두 팔과 팔 끝의 탑, 가라앉은 둥근 물터와 마른 분수를 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/yard.py -- \\
    game/assets/dressing/yard.glb [미리보기.png] [만들 모형 이름 ...]

- YardBasin은 원점이 땅의 높이인 물터의 가운데다. 반지름과 깊이는 sim/src/garden/yard.rs의 BASIN과 같아야 한다.
- YardArm은 원점이 팔의 가운데 밑이고 +z가 마당이며 길이는 7m다. YardCorner는 원점이 굽이의 축이고 +x에서 -z쪽으로 90도를 돈다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from theatre import *

RIM, FLAT, DEEP = 9.0, 6.0, 1.5


def paved(m, r, y, count, colors, tall=0.22, wear=0.008):
    turn = random.uniform(0, 360 / count)
    for k in range(count):
        a, b = (turn + 360 * (k + s) / count for s in (0, 1))
        gap = math.degrees(0.014 / r[1])
        top = y + random.uniform(-0.02, 0.006)
        m.add(curb((r[0] + 0.012, r[1] - 0.012), (top - tall, top), (a + gap, b - gap), wear, 9), colors(k) if callable(colors) else colors, shade=random.uniform(0.84, 1.1))


def basin(m):
    # 둘레의 포석이 마당의 네모난 바닥을 덮으며 물터를 두른다.
    for (a, b), count in zip(((9.9, 11.0), (11.0, 12.1), (12.1, 13.1)), (38, 42, 46)):
        paved(m, (a, b), 0.025, count, OLD, 0.14)
    paved(m, (RIM - 0.12, 9.92), 0.05, 30, TRIM, 0.4, 0.014)
    # 닳은 층계 여섯. 몸은 그 가운데를 지나는 비탈을 딛는다.
    for k in range(6):
        out = RIM - 0.5 * k
        paved(m, (out - 0.62, out), -0.125 - 0.25 * k, 40 - 4 * k, TRIM if k % 3 == 2 else OLD, 0.34, 0.014)
    # 바닥은 세 갈래 바람이 감아 도는 돌무늬다.
    for j in range(6):
        a, b = 1.3 + (FLAT - 1.3) * j / 6, 1.3 + (FLAT - 1.3) * (j + 1) / 6
        count = 12 + 6 * j
        turn = 360 / count * 0.5 * (j % 2)
        for k in range(count):
            s, e = turn + 360 * k / count, turn + 360 * (k + 1) / count
            arm = ((s + e) / 2 + 26 * j) % 120
            top = -DEEP + random.uniform(-0.015, 0.01)
            m.add(curb((a + 0.012, b - 0.012), (top - 0.2, top), (s + 0.25, e - 0.25), 0.006, 9), SLATE if arm < 34 else TRIM if arm < 48 else BRICK, shade=random.uniform(0.8, 1.02))
    m.add(lathe([(0, -DEEP - 0.3), (RIM, -DEEP - 0.3), (RIM, -DEEP - 0.12), (0, -DEEP - 0.12)], 24, wear=0), DARK)
    # 물이 말라 갈라진 자리에 돌이 몇 뒹군다.
    for _ in range(9):
        r, t = random.uniform(2.6, 5.6), random.uniform(0, 360)
        m.add(rock(random.uniform(0.2, 0.55), random.uniform(0.12, 0.3), random.uniform(0.2, 0.5), 2, 9), OLD, tuple(at(r, -DEEP, t)), (0, random.uniform(0, 360), 0))


def fountain(m):
    """마른 분수. 원점은 물터의 바닥이고 디딜 수 있는 윗면은 2.5m다."""
    m.add(lathe([(0, 0), (1.95, 0), (1.95, 0.16), (1.75, 0.24), (1.7, 0.55), (1.86, 0.62), (1.86, 0.78), (1.5, 0.8), (1.5, 0.42), (0, 0.42)], 16, wear=0.01), TRIM)
    m.add(lathe([(0, 0.4), (0.62, 0.4), (0.66, 0.56), (0.42, 0.7), (0.36, 1.2), (0.5, 1.5), (0.95, 1.86), (1.44, 2.1), (1.5, 2.3), (1.5, 2.44), (1.38, 2.5), (0, 2.5)], 16, wear=0.008), BRICK, shade=1.12)
    for k in range(8):
        t = 45 * k
        c = at(1.0, 1.72, t)
        m.add(worn(cube(0.2, 0.5, 0.34, 0.05), 0.015), TRIM, tuple(c), (0, t + 90, 0))
        # 물을 뱉던 짐승의 입
        m.add(rock(0.3, 0.3, 0.34, 2, 8, 0.05, 0.0), TRIM, tuple(at(1.42, 2.14, t + 22.5)), (0, t + 112.5, 0))
        m.add(cube(0.12, 0.1, 0.1, 0.02), DARK, tuple(at(1.6, 2.2, t + 22.5)), (0, t + 112.5, 0))


def block(m, x, y, z, w, h, d, colors=OLD, shade=1.0):
    m.add(worn(cube(w - 0.024, h - 0.018, d, 0), 0.02, 2.5), colors, (x, y, z), shade=shade * random.uniform(0.86, 1.08))


def arch(m, x, spring, wide, rise, z, deep, stones=9, thick=0.42):
    """뾰족한 홍예. 가운데가 x고 안쪽 폭은 wide의 두 배다."""
    curve = lambda s: (x + wide * s, spring + rise * (1 - abs(s) ** 1.7))
    cuts = [-1 + 2 * k / stones for k in range(stones + 1)]
    for s, e in zip(cuts, cuts[1:]):
        (a, p), (b, q) = curve(s), curve(e)
        grow = lambda u, v: (x + (u - x) * (1 + thick / wide), v + thick * (0.35 + 0.9 * (1 - abs(u - x) / wide)))
        points = [(u, v, w) for w in (z - deep / 2, z + deep / 2) for u, v in ((a, p), (b, q), grow(b, q), grow(a, p))]
        m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.9, 1.1))
    return lambda u: spring + rise * (1 - min(abs(u - x) / wide, 1.0) ** 1.7) if abs(u - x) < wide else 0.0


def shaft_(m, x, z, low, high, r):
    m.add(lathe([(0, low), (r * 1.8, low), (r * 1.8, low + 0.22), (r * 1.25, low + 0.36), (r, low + 0.5), (r * 0.94, high - 0.6), (r * 1.2, high - 0.5), (r * 1.1, high - 0.38), (r * 1.9, high - 0.12), (r * 1.9, high), (0, high)], 8, wear=0.004), TRIM, (x, 0, z))


def arm(broken):
    """팔의 한 칸. 아래층은 큰 홍예, 위층은 홍예 셋이고 안쪽 회랑이 들여다보인다."""
    top = 11.6

    def make(m):
        edge = lambda x: 8.2 + 1.7 * noise.noise(Vector((x * 0.45, 7.7, 0))) + 0.5 * x if broken else top
        big = arch(m, 0, 3.1, 2.5, 1.9, 0, 1.1)
        small = [arch(m, x, 8.3, 0.86, 0.95, 0, 0.8, 7, 0.24) for x in (-2.2, 0, 2.2)] if not broken else []
        hole = lambda x, y: y < big(x) + 0.2 or any(6.7 < y < s(x) + 0.1 for s in small if s(x))
        y, j = 0.0, 0
        while y < top - 0.1:
            tall = 0.52
            for a, b in split(-3.5, 3.5, 8 + j % 2, 0.0):
                x = (a + b) / 2
                if y + 0.3 < edge(x) and not hole(x, y + 0.2):
                    block(m, x, y, 0, b - a, tall, 1.0 + random.uniform(0, 0.07), TRIM if j in (11, 12) else OLD)
            y += tall
            j += 1
        for x in (-3.5, 3.5):
            for z in (0.62, -0.62):
                shaft_(m, x, z, 0, min(top, edge(x)) - 0.2, 0.2)
        for x in (-2.75, 2.75):
            shaft_(m, x, 0.5, 0, 3.2, 0.15)
        # 두 층을 가르는 돌림띠와 갓돌
        m.add(mould([(-3.5, 6.1), (3.5, 6.1)], [(0.0, 0.0), (0.0, 0.62), (0.14, 0.78), (0.3, 0.7), (0.42, 0.5), (0.42, 0.0)]), TRIM)
        if not broken:
            m.add(mould([(-3.5, 11.5), (3.5, 11.5)], [(0.0, 0.0), (0.0, 0.6), (0.18, 0.84), (0.4, 0.84), (0.5, 0.5), (0.5, 0.0)]), TRIM)
            for x in (-2.6, -0.9, 0.9, 2.6):
                block(m, x, 12.0, 0.2, 1.0, 0.95, 0.6, TRIM)
            for x in (-3.3, -1.1, 1.1, 3.3):
                shaft_(m, x, 0.42, 6.6, 8.4, 0.11)
        # 안쪽 회랑의 바닥과 뒷벽과 둥근 천장의 갈비
        m.add(cube(7.0, 0.3, 4.6, 0), OLD, (0, -0.2, -2.8), shade=0.7)
        m.add(cube(7.0, 0.35, 4.6, 0), OLD, (0, 5.7, -2.8), shade=0.6)
        for j in range(12 if not broken else 11):
            for a, b in split(-3.5, 3.5, 5 + j % 2, 0.0):
                block(m, (a + b) / 2, j * 1.0, -5.2, b - a, 1.0, 0.5, shade=0.72)
        for side in (-1, 1):
            arch(m, side * 1.75, 3.0, 1.5, 1.9, -4.85, 0.3, 7, 0.26)
        if broken:
            for _ in range(7):
                m.add(rock(random.uniform(0.4, 1.1), random.uniform(0.3, 0.7), random.uniform(0.4, 0.9), 2, 10), OLD, (random.uniform(-3, 3), 0.0, random.uniform(-3.5, -1)), (0, random.uniform(0, 360), 0))
    return make


def corner(m):
    """팔이 앞면에서 굽어 나오는 모퉁이. 반지름 5의 휜 벽이다."""
    y, j = 0.0, 0
    while y < 11.5:
        for k in range(9):
            a, b = 90 * k / 9 + 5 * (j % 2), 90 * (k + 1) / 9 + 5 * (j % 2)
            a, b = max(0, a), min(90, b)
            window = k in (2, 6) and 2.2 < y < 4.6 or k in (2, 6) and 7.2 < y < 9.6
            if b - a > 2 and not window:
                m.add(curb((5.0 - random.uniform(0, 0.06), 6.0), (y + 0.014, y + 0.52), (a + 0.15, b - 0.15), 0.02, 6), TRIM if j in (11, 12) else OLD, shade=random.uniform(0.86, 1.08))
        y += 0.52
        j += 1
    m.add(curb((5.7, 6.2), (0, 11.4), (0, 90), 0.0, 10), DARK)
    for y in (6.1, 11.5):
        m.add(sweep([(5.4, y), (4.78, y + 0.06), (4.66, y + 0.24), (4.86, y + 0.44), (5.4, y + 0.44)], (0, 90), 9), TRIM)
    for t in (0, 45, 90):
        post(m, 4.95, t, 0.0, 11.4, 0.22)
    for k in range(6):
        m.add(curb((4.9, 5.6), (11.9, 12.8), (15 * k + 3, 15 * k + 11), 0.015), TRIM)


def tower(m):
    """팔 끝을 맺는 둥근 탑. 원뿔 지붕은 한쪽이 무너졌다."""
    y, j = -0.2, 0
    while y < 16.6:
        count = 16
        for k in range(count):
            t = 360 * (k + 0.5 * (j % 2)) / count
            slit = k % 4 == 1 and (3.4 < y < 5.8 or 9.4 < y < 12.6)
            if not slit:
                m.add(curb((2.6, 3.25 + random.uniform(0, 0.07)), (y + 0.016, y + 0.62), (t + 0.3, t + 360 / count - 0.3), 0.02, 12), TRIM if j % 9 == 0 else OLD, shade=random.uniform(0.85, 1.08))
        y += 0.62
        j += 1
    m.add(lathe([(0, 0), (2.7, 0), (2.7, 16.4), (0, 16.4)], 16, wear=0), DARK)
    ring = lambda section: m.add(loft([[tuple(at(a, b, t * 15)) for a, b in section] for t in range(25)], caps=False), TRIM)
    ring([(3.0, 0), (3.75, 0), (3.75, 0.5), (3.4, 0.8), (3.0, 0.8), (3.0, 0)])
    ring([(3.0, 8.1), (3.5, 8.2), (3.6, 8.4), (3.4, 8.66), (3.0, 8.66), (3.0, 8.1)])
    ring([(3.0, 16.4), (3.5, 16.6), (3.95, 16.9), (3.95, 17.2), (3.0, 17.2), (3.0, 16.4)])
    for k in range(18):
        t = 20 * k
        m.add(cube(0.34, 0.6, 0.6, 0.04), TRIM, tuple(at(3.45, 15.9, t)), (0, t + 90, 0))
    for j in range(9):
        r, low = 3.8 - 0.42 * j, 17.15 + 0.78 * j
        count = max(6, 20 - 2 * j)
        for k in range(count):
            t = 360 * (k + 0.5 * (j % 2)) / count
            if not (j > 2 and 20 < t % 360 < 20 + 26 * (j - 2)):
                points = [tuple(at(a, b, c)) for a, b in ((r, low), (r + 0.1, low - 0.08), (r - 0.44, low + 0.82), (r - 0.5, low + 0.72)) for c in (t + 0.5, t + 360 / count - 0.5)]
                m.add(solid(points, [(0, 1, 3, 2), (2, 3, 5, 4), (4, 5, 7, 6), (6, 7, 1, 0), (0, 2, 4, 6), (1, 7, 5, 3)]), SLATE, shade=random.uniform(0.75, 1.05))
    m.add(lathe([(0, 17.0), (3.4, 17.0), (0.2, 23.6), (0, 23.6)], 14, wear=0), TIMBER)


def bed(m):
    """버려진 높은 화단. 10x8m이고 높이는 1.7m다. 귀퉁이가 무너져 흙이 드러났고 윗면은 어디나 딛는다."""
    w, d, high = 5.0, 4.0, 1.7
    lost = lambda x, z: math.hypot(x - 4.2, z - 3.4) < 1.7 or math.hypot(x + 4.6, z + 1.0) < 1.0
    for turn, long, far in ((0, w, d), (90, d, w), (180, w, d), (270, d, w)):
        spin = Matrix.Rotation(math.radians(turn), 3, "Y")
        for j in range(4):
            for a, b in split(-long, long, 9 + j % 2, 0.0):
                c = spin @ Vector(((a + b) / 2, j * 0.36, far - 0.3))
                if not (lost(c.x, c.z) and j > 0):
                    m.add(worn(cube(b - a - 0.02, 0.35, 0.56 + random.uniform(0, 0.08), 0), 0.02, 2.5), OLD, tuple(c), (0, turn, 0), shade=random.uniform(0.86, 1.08))
        for a, b in split(-long - 0.06, long + 0.06, 7, 0.03):
            c = spin @ Vector(((a + b) / 2, 1.44, far - 0.28))
            if not lost(c.x, c.z):
                m.add(worn(cube(b - a, 0.27, 0.74, 0.04), 0.014), TRIM, tuple(c), (0, turn, 0), shade=random.uniform(0.92, 1.1))
    earth = (0x4A4238, 0x524A3E, 0x443E36)
    n, k = 20, 16
    points = [(x := -4.9 + 9.8 * i / n, high - 0.02 - 0.05 * abs(noise.noise(Vector((x * 0.7, 0, (z := -3.9 + 7.8 * j / k) * 0.7)))) - (0.05 if abs(x) < 4.4 and abs(z) < 3.4 else 0.0) - (0.9 * max(0.0, 1.0 - math.hypot(5.0 - x, 4.0 - z) / 1.3)), z) for j in range(k + 1) for i in range(n + 1)]
    bm = bmesh.new()
    verts = [bm.verts.new(p) for p in points]
    for j in range(k):
        for i in range(n):
            a = j * (n + 1) + i
            bm.faces.new([verts[a], verts[a + n + 1], verts[a + n + 2], verts[a + 1]])
    m.add(bm, earth)
    for x, z, size in ((4.2, 3.4, 1.9), (3.2, 3.7, 1.5), (4.6, 2.4, 1.5), (-4.6, -1.0, 1.3), (-4.6, -0.2, 0.9)):
        m.add(rock(size * 1.3, 1.5, size, 2, 5, 0.3), earth, (x, 0, z), (0, random.uniform(0, 360), 0))
    for _ in range(10):
        a = random.uniform(-0.2, 1.4)
        m.add(rock(random.uniform(0.3, 0.7), random.uniform(0.25, 0.4), random.uniform(0.3, 0.6), 1, 9), OLD, (4.4 + 1.5 * math.cos(a), 0, 3.4 + 1.6 * math.sin(a)), (0, random.uniform(0, 360), 0))


def terrace(side):
    """물터를 마주 보고 휘어 오른 단. 원점은 물터의 가운데에서 팔의 축(+x)으로 38m 간 땅이다. 서쪽 것은 게임에서 반 바퀴 돌려 놓는다."""
    ramp, top, far, low, high = 28.3, 32.0, 50.0, -7.0, 23.0
    # 마당의 남쪽은 게임의 +z다. at()의 각은 -z로 돌고, 서쪽은 반 바퀴 돌아 뒤집힌다.
    way = -1 if side == 0 else 1
    inside = lambda r, a: 13 + r * math.sin(math.radians(a)) < 25.6 and r * math.cos(math.radians(a)) < 47.9
    holes = [(r, a, w) for r, a, w in ((36.5, 4.0, 1.7), (44.0, 11.0, 2.2), (38.0, 16.0, 1.5), (46.0, 1.0, 1.6))] if side == 0 else [(37.0, 11.0, 2.0), (43.5, 3.5, 1.9), (45.0, 13.0, 1.5)]
    lost = lambda r, a: any(math.hypot(r - p, math.radians(a - q) * p) < w for p, q, w in holes)

    def ring(m, r, y, wide, colors, tall, wear, keep=lambda r, a: True):
        count = max(2, round(math.radians(high - low) * r[1] / wide))
        for a, b in split(low, high, count, 0.0):
            mid = (a + b) / 2
            if inside(r[1] - 0.3, mid) and keep((r[0] + r[1]) / 2, mid):
                gap = math.degrees(0.014 / r[1])
                t = sorted((way * (a + gap), way * (b - gap)))
                rise = y + random.uniform(-0.025, 0.008)
                m.add(curb((r[0] + 0.012, r[1] - 0.012), (rise - tall, rise), t, wear, 3), colors, shade=random.uniform(0.84, 1.1))

    def make(m):
        # 닳은 층계 넷. 몸은 그 가운데를 지나는 비탈을 딛는다.
        for k in range(4):
            r = ramp + 0.925 * k
            ring(m, (r, r + 1.02), 0.15 + 0.3 * k, 1.5, TRIM if k == 3 else OLD, 0.42, 0.016)
        r = top - 0.1
        while r < far:
            deep = random.uniform(1.15, 1.7)
            ring(m, (r, min(r + deep, far)), 1.215, random.uniform(1.5, 2.1), OLD, 0.2, 0.01, lambda r, a: not lost(r, a))
            r += deep
        # 판석이 뜯긴 자리의 흙
        points = [tuple(at(r, 1.1 + 0.05 * noise.noise(Vector((r, a, side))), way * a)) for r in (31.5, 36, 41, 46, 50) for a in range(int(low), int(high) + 1, 2) for a in [min(a, high)]]
        n = len(points) // 5
        faces = [(j * n + k, j * n + k + 1, (j + 1) * n + k + 1, (j + 1) * n + k)[::-way] for j in range(4) for k in range(n - 1) if inside((31.5, 36, 41, 46, 50)[j] + 1, low + 2 * k)]
        bm = bmesh.new()
        verts = [bm.verts.new(p) for p in points]
        for f in faces:
            bm.faces.new([verts[i] for i in f])
        bm.normal_update()
        if sum(f.normal.y for f in bm.faces) < 0:
            bmesh.ops.reverse_faces(bm, faces=bm.faces)
        m.add(bm, (0x4A4238, 0x524A3E, 0x443E36))
        # 북쪽 끝의 옹벽과 갓돌
        for j in range(3):
            for a, b in split(ramp + 0.6 + 1.0 * j, 48.0, 12 - j, 0.0):
                c = at((a + b) / 2, 0.4 * j, way * low)
                m.add(worn(cube(b - a - 0.02, 0.39, 0.5 + random.uniform(0, 0.08), 0), 0.02, 2.5), OLD if j < 2 else TRIM, tuple(c), (0, way * low, 0), shade=random.uniform(0.86, 1.08))
        # 무너진 기둥 줄. 밑동의 자리와 높이는 sim/src/garden/yard.rs의 STUMPS다.
        for r, a, tall in (((41.0, 0.0, 1.2), (41.0, 7.0, 0.7), (41.0, 14.0, 1.5), (35.0, 19.5, 0.5)), ((41.0, 0.5, 0.6), (41.0, 7.5, 1.4), (41.0, 14.5, 0.8), (35.5, 19.0, 1.1)))[side]:
            c = at(r, 1.2, way * a)
            m.add(cube(1.24, 0.2, 1.24, 0.03), TRIM, tuple(c), (0, way * a, 0))
            m.add(lathe([(0, 0.2), (0.62, 0.2), (0.66, 0.3), (0.56, 0.42), (0.5, 0.5), (0.49, tall - 0.06), (0.36, tall), (0, tall - 0.05)], 12, wear=0.03), TRIM, tuple(c), (0, random.uniform(0, 30), 0))
        # 쓰러진 기둥의 토막들
        drum = lambda long: lathe([(0, 0), (0.44, 0), (0.48, 0.05), (0.48, long - 0.05), (0.44, long), (0, long)], 12, wear=0.02)
        for r, a, long, spin in ((43.6, 4.6, 1.5, 70), (43.9, 6.9, 1.1, 78), (38.4, 9.6, 1.3, 15)) if side == 0 else ((43.4, 10.6, 1.6, 100), (43.0, 13.0, 0.9, 60), (38.2, 2.8, 1.2, 160)):
            c = at(r, 1.62, way * a)
            m.add(drum(long), TRIM, tuple(c), (90, spin, 0), shade=0.95)
        for p, q, w in holes:
            for _ in range(4):
                t = random.uniform(0, 6.28)
                c = at(p + w * math.cos(t), 1.12, way * (q + math.degrees(w * math.sin(t) / p)))
                m.add(rock(random.uniform(0.25, 0.6), random.uniform(0.14, 0.3), random.uniform(0.25, 0.5), 1, 9), OLD, tuple(c), (0, random.uniform(0, 360), 0))
        m.bm.transform(Matrix.Translation((-38, 0, 0)))
    return make


BUILD = [("YardBasin", basin, OPEN), ("YardFountain", fountain, OPEN), ("YardArm", arm(False), OPEN), ("YardArmBroken", arm(True), OPEN), ("YardCorner", corner, OPEN), ("YardTower", tower, OPEN), ("YardBed", bed, OPEN), ("YardTerraceE", terrace(0), OPEN), ("YardTerraceW", terrace(1), OPEN)]

if __name__ == "__main__":
    export(BUILD)
