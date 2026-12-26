"""안뜰. 성의 앞면을 오르는 휜 계단 일곱과, 벽에서 둥글게 나온 망루, 매달린 탑, 반달 객석, 층마다 돌아오는 의자를 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/hub.py -- \\
    game/assets/dressing/hub.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다. 길이는 sim/src/hub/stairs.rs의 수와 같아야 한다.
- 계단은 첫 단의 가운데가 원점이고 게임의 방향 그대로 놓인다.
- 망루는 반지름 5, 높이 12다. 원점은 밑의 가운데고 남쪽(+z)을 가운데로 220도를 두른다.
- 매달린 탑은 반지름 2.2다. 몸통은 6m씩 쌓고 밑과 지붕을 따로 얹는다.
- 의자는 앉은 바닥의 가운데가 원점이고 앞이 +z다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
import theatre
from kit import clump, hoop, rivets, rock, solid, tube, worn
from theatre import at, courses, curb, split, sweep

WIDE, RAIL, THICK, LOW = 4.0, 0.4, 0.7, 2.2
FLIGHTS = {
    "StairWest": ((67.5, 0.0, -1.0), (38.6, 12.0, -5.4), 2.0, 99.0, (0.37, 0.69)),
    "StairEast": ((72.5, 0.0, -1.0), (101.4, 12.0, -5.4), 2.0, 99.0, (0.6,)),
    "StairClock": ((31.6, 12.0, -9.9), (19.8, 16.5, -9.9), 0.3, -8.0, ()),
    "StairCrystal": ((108.4, 12.0, -9.9), (120.2, 16.5, -9.9), 0.3, -8.0, ()),
    "StairHighWest": ((36.5, 12.0, -9.9), (66.6, 24.0, -12.2), 2.5, -8.2, (0.42, 0.72)),
    "StairHighEast": ((103.5, 12.0, -9.9), (73.4, 24.0, -12.2), 2.5, -8.2, (0.42, 0.72)),
    "StairPeak": ((97.5, 24.0, -16.4), (67.2, 36.0, -17.9), 2.2, -14.2, (0.4, 0.62)),
}
PALE = (0x8A8C8C, 0x7E8284, 0x96968F, 0x74787A)
OLD = BRICK + (0x5C6064, 0x6A6A66)
STEP = (0x9A9890, 0x8C8C88, 0xA6A298, 0x80827F)
RUNNER = (0x6A2430, 0x5A1C28, 0x74303A)
THREAD = (0x9A7A40, 0x86683A)
MOSS = (0x5C6256, 0x666A5E)
BRASS = (0x84683A, 0x745A32, 0x927444)
OAK = (0x3E2A1E, 0x33221A, 0x4A3224)


# ---- 휜 계단

def flight(name):
    (ax, ay, az), (bx, by, bz), bow, edge, piers = FLIGHTS[name]
    a, b = Vector((ax, ay, az)), Vector((bx, by, bz))
    rise = by - ay
    open_ = min((LOW + THICK) / rise, 1.0)

    def spot(t):
        return a.lerp(b, t) + Vector((0, 0, bow * 4 * t * (1 - t))) - a

    def side(t):
        """왼쪽(오르는 사람의)으로 1m."""
        way = (b - a + Vector((0, 0, bow * 4 * (1 - 2 * t)))) * 1.0
        way.y = 0
        way.normalize()
        return Vector((way.z, 0, -way.x))

    def slab(t0, t1, u, y0, y1, bevel=0.0, slack=0.0):
        """t0~t1, 옆으로 u의 두 끝 사이를 채운 돌. y0, y1은 t마다의 높이를 주는 함수나 수다."""
        high = lambda y, t: y(t) if callable(y) else y
        points = []
        for t in (t0, t1):
            p, s = spot(t), side(t)
            for u0, y in ((u[0], y0), (u[1], y0), (u[1], y1), (u[0], y1)):
                q = p + s * u0
                points.append((q.x, high(y, t) + random.uniform(-slack, slack), q.z))
        return solid(points, [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], bevel, 1)

    long = math.hypot(bx - ax, bz - az)
    # 홍예의 양 발이 놓이는 자리와 높이. 첫 발은 속이 찬 돌에, 끝 발은 망루의 벽에 닿는다.
    tread = 0.72 / long
    feet = [(open_, open_, 0.8)] + [(t - tread, t + tread, max(rise * t - THICK - min(3.4, rise * t * 0.52), 0.9)) for t in piers] + [(1.0, 1.0, max(rise - 3.6, 0.9))]

    def soffit(t):
        for (_, s, y0), (e, end, y1) in zip(feet, feet[1:]):
            if s <= t <= e:
                u, line = (t - s) / (e - s), y0 + (y1 - y0) * (t - s) / (e - s)
                return line + (rise * t - THICK - 0.05 - line) * (1 - abs(2 * u - 1) ** 1.9) ** 0.5
            if e < t < end:
                return y1
        return 0.0

    def make(m):
        half = WIDE / 2
        count = max(8, round(rise / 0.2))
        # 디딤돌. 비탈의 가운데를 지나게 놓아 발이 뜨거나 묻히지 않는다.
        for k in range(count):
            t0, t1 = k / count, (k + 1) / count
            y = rise * (t0 + t1) / 2 + 0.05
            cuts = split(-half + 0.3, half - 0.3, 3 if k % 2 else 2, 0.02)
            for u in cuts:
                chip = random.uniform(-0.02, 0.0)
                m.add(slab(t0 - 0.0012, t1, u, y - 0.5, y + chip, 0.0, 0.006), STEP, shade=random.uniform(0.78, 1.05))
            # 바랜 융단. 군데군데 해져 돌이 드러났다.
            if noise.noise((k * 0.17, ax, 3.1)) < 0.34:
                w = 0.92 + 0.06 * noise.noise((k * 0.6, 1.0, ax))
                m.add(slab(t0 - 0.0016, t1, (-w, w), y - 0.02, y + 0.022), RUNNER, shade=random.uniform(0.95, 1.25))
                for s in (-1, 1):
                    m.add(slab(t0 - 0.0018, t1, sorted((s * (w - 0.14), s * (w - 0.07))), y - 0.02, y + 0.028), THREAD)
        # 몸통. 홍예를 두른 띠돌 위로 벽돌을 쌓는다.
        bits = max(8, round(long / 0.62))
        for k in range(bits):
            t0, t1 = k / bits, (k + 1) / bits
            mid = (t0 + t1) / 2
            top = lambda t: rise * t - 0.32
            hollow_ = mid > open_
            low = soffit if hollow_ else (lambda t: 0.0)
            if top(mid) <= low(mid) + 0.05:
                continue
            m.add(slab(t0, t1, (-half + 0.22, half - 0.22), lambda t: low(t) + 0.03, top), OLD, shade=0.55)
            for s in (-1, 1):
                face = lambda out: sorted((s * (half - 0.3), s * (half + out)))
                ring = 0.0
                if hollow_:
                    ring = 0.42
                    m.add(slab(t0 + 0.0006, t1 - 0.0006, face(0.07 + random.uniform(0, 0.02)), low, lambda t: min(low(t) + ring, top(t)), 0.0), TRIM, shade=random.uniform(0.85, 1.12))
                # 가로로 곧은 켜. 켜마다 반 장씩 어긋난다.
                for r in range(int((low(mid) + ring) / 0.5), int(top(mid) / 0.5) + 1):
                    slide = (r % 2) * 0.5 / bits
                    y0 = lambda t, r=r: min(max(r * 0.5 + 0.012, low(t) + ring), top(t))
                    y1 = lambda t, r=r: min(max((r + 1) * 0.5, low(t) + ring), top(t))
                    e0, e1 = max(t0 - slide, 0.0), t1 - slide
                    if max(y1(t) - y0(t) for t in (e0, (e0 + e1) / 2, e1)) > 0.04:
                        m.add(slab(e0 + 0.0008, e1 - 0.0008, face(random.uniform(-0.02, 0.03)), y0, y1), OLD if random.random() < 0.94 else MOSS, shade=random.uniform(0.72, 1.02))
        # 난간 밑의 쇠시리와, 난간과 손잡이 돌
        bits = max(8, round(long / 1.1))
        for s in (-1, 1):
            band = lambda u0, u1: sorted((s * u0, s * u1))
            for k in range(bits):
                t0, t1 = k / bits, (k + 1) / bits
                line = lambda up: (lambda t: rise * t + up)
                m.add(slab(t0, t1, band(half - 0.42, half + 0.13), line(-0.34), line(-0.16)), TRIM, shade=random.uniform(0.9, 1.08))
                m.add(slab(t0, t1, band(half - 0.42, half + 0.05), line(-0.16), line(0.17)), TRIM, shade=random.uniform(0.95, 1.12))
                if not (0.05 < t0 < 0.93 and random.random() < 0.05):
                    m.add(slab(t0, t1, band(half - 0.41, half + 0.03), line(0.66), line(0.79), 0.02, 0.006), TRIM, shade=random.uniform(0.98, 1.16))
            each = max(8, round(long / 0.44))
            for k in range(each):
                t = (k + 0.5) / each
                q = spot(t) + side(t) * s * (half - 0.2)
                gone = random.random()
                if gone < 0.05:
                    continue
                turned = [(0.10, 0), (0.055, 0.08), (0.11, 0.22), (0.05, 0.38), (0.10, 0.50)]
                m.add(lathe(turned if gone > 0.1 else turned[:3], 4, wear=0), PALE, (q.x, rise * t + 0.16, q.z), (0, random.uniform(0, 70), 0), shade=random.uniform(0.85, 1.1))
            posts = max(2, round(long / 3.7))
            for k in range(posts + 1):
                t = k / posts
                q = spot(t) + side(t) * s * (half - 0.2)
                turn = -math.degrees(math.atan2(side(t).z, side(t).x))
                m.add(cube(0.46, 0.98, 0.46, 0.03), TRIM, (q.x, rise * t - 0.1, q.z), (0, turn, 0), shade=1.05)
                m.add(cube(0.56, 0.10, 0.56, 0.03), TRIM, (q.x, rise * t + 0.86, q.z), (0, turn, 0), shade=1.12)
                if 0 < k < posts and k % 2 and random.random() < 0.8:
                    m.add(lathe([(0.10, 0), (0.17, 0.09), (0.19, 0.20), (0.11, 0.33), (0.04, 0.39), (0.06, 0.45), (0, 0.52)], 8, wear=0), PALE, (q.x, rise * t + 0.95, q.z))
        # 다발기둥
        for t in piers:
            p = spot(t)
            z0, z1 = (p.z - 1.8, p.z + 1.8) if edge > 0 else (p.z - 0.9, edge - az)
            top, mid, wide = soffit(t) + 0.05, (z0 + z1) / 2, z1 - z0
            m.add(cube(1.44, 0.42, wide + 0.3, 0.05), TRIM, (p.x, 0, mid))
            m.add(cube(1.28, 0.3, wide + 0.16, 0.05), TRIM, (p.x, 0.42, mid), shade=0.95)
            y = 0.72
            while y < top - 0.5:
                tall = min(random.uniform(0.44, 0.6), top - 0.5 - y)
                # 그늘은 꼭짓점에 구우므로, 귀퉁이의 기둥에 가린 꼭짓점이 면 전체를 덮지 않게 잘게 쌓는다.
                for x0, x1 in ((-0.54, -0.3), (-0.3, 0.3), (0.3, 0.54)):
                    for a_, b_ in split(z0 + 0.3, z1 - 0.3, max(2, round(wide / 0.8)), 0.012) if x0 != -0.3 else [(z0, z0 + 0.3), *split(z0 + 0.3, z1 - 0.3, 2, 0.012), (z1 - 0.3, z1)]:
                        m.add(cube(x1 - x0, tall - 0.012, b_ - a_, 0), OLD, (p.x + (x0 + x1) / 2, y, (a_ + b_) / 2), shade=random.uniform(0.75, 1.0))
                y += tall
            for x in (-0.5, 0.5):
                for z in (z0 + 0.06, z1 - 0.06):
                    m.add(lathe([(0.24, 0.72), (0.24, 0.8), (0.16, 0.9), (0.16, top - 0.78), (0.2, top - 0.72), (0.17, top - 0.66), (0.28, top - 0.42)], 7, wear=0), TRIM, (p.x + x, 0, z))
            m.add(cube(1.5, 0.2, wide + 0.4, 0.05), TRIM, (p.x, top - 0.5, mid), shade=1.08)
            m.add(cube(1.34, 0.34, wide + 0.2, 0.05), TRIM, (p.x, top - 0.3, mid), shade=1.0)
            if edge < 0:
                # 테라스 밖으로 나온 반쪽을 받치는 겹겹의 받침돌
                reach = p.z + 1.95 - z1
                for k in range(5):
                    out = reach * (k + 1) / 5
                    m.add(cube(1.0 - k * 0.02, 0.32, out + 0.5, 0.05), TRIM, (p.x, top - 1.9 + k * 0.31, z1 + out / 2 - 0.25), shade=1.0 + 0.03 * k)
        # 발치에 떨어진 돌과 이끼
        for _ in range(6):
            t, s = random.uniform(0.0, 0.16), random.choice((-1, 1))
            q = spot(t) + side(t) * s * (half + random.uniform(0.3, 0.7))
            m.add(rock(random.uniform(0.2, 0.42), random.uniform(0.14, 0.26), random.uniform(0.2, 0.36), 1, 9), OLD, (q.x, 0.04, q.z), (0, random.uniform(0, 360), 0))
    return make


# ---- 둥근 망루

SPAN = 110.0


def bastion(m):
    """부벽 사이마다 좁은 창이 파인 둥근 몸통과, 총안의 받침이 두른 머리."""
    n = 10
    each = 2 * SPAN / n
    theatre.HALF = each / 2
    m.add(sweep([(0.5, 0.0), (4.62, 0.0), (4.62, 11.7), (0.5, 11.7)], (-90 - SPAN, -90 + SPAN), 22), OLD, shade=0.4)
    for k in range(n):
        middle = -90 - SPAN + each * (k + 0.5)
        turn = Matrix.Rotation(math.radians(middle), 4, "Y")
        piece = lambda bm, colors, **kw: (bm.transform(turn), m.add(bm, colors, **kw))
        # 창이 난 칸과 막힌 칸이 번갈아 선다.
        slit = lambda t, y: abs(t) < 2.6 and (3.0 < y < 6.3 or 7.7 < y < 9.9)
        rows = round(10.0 / 0.52)
        for j in range(rows):
            y = 0.9 + 0.52 * j
            shift = each / 4 * (j % 2)
            cuts = [-each / 2] + [c for c in (-each / 2 + shift + each / 3 * i for i in range(4)) if -each / 2 + 1 < c < each / 2 - 1] + [each / 2]
            for a, b in zip(cuts, cuts[1:]):
                for s, e in ([(a, b)] if not slit((a + b) / 2, y + 0.26) and not (a < -2.6 < b or a < 2.6 < b) or not slit(0, y + 0.26) else [(a, min(b, -2.6)), (max(a, 2.6), b)]):
                    if e - s > 0.5:
                        piece(curb((4.55, 4.86 + random.uniform(0, 0.05)), (y + 0.01, y + 0.52), (s + 0.08, e - 0.08), 0.01), OLD if random.random() < 0.94 else MOSS, shade=random.uniform(0.74, 1.04))
        for low, high in ((3.0, 6.3), (7.7, 9.9)):
            piece(curb((4.5, 4.66), (low, high), (-2.7, 2.7)), DARK)
            for s in (-1, 1):
                piece(curb((4.6, 4.97), (low - 0.1, high - 0.35), sorted((s * 2.3, s * 3.3)), 0.008), TRIM, shade=random.uniform(0.95, 1.1))
                points = [at(r, y, t) for r in (4.6, 4.99) for t, y in ((s * 3.3, high - 0.35), (s * 2.3, high - 0.35), (0, high + 0.05), (0, high + 0.45))]
                piece(solid(points, [(0, 1, 2, 3), (7, 6, 5, 4)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]), TRIM)
            piece(curb((4.6, 5.08), (low - 0.32, low - 0.08), (-3.8, 3.8), 0.008), TRIM, shade=1.08)
        # 칸 사이의 부벽. 위로 갈수록 물러난다.
        for low, high, out in ((0.0, 3.4, 5.36), (3.4, 7.4, 5.24), (7.4, 10.3, 5.12)):
            piece(curb((4.6, out), (low, high - 0.16), (each / 2 - 3.6, each / 2 + 3.6), 0.012), PALE, shade=random.uniform(0.74, 0.88))
            piece(sweep([(4.6, high - 0.16), (out + 0.06, high - 0.16), (out - 0.1, high + 0.06), (4.6, high + 0.12)], (each / 2 - 4.2, each / 2 + 4.2), 2), TRIM, shade=1.1)
        # 머리를 받친 작은 돌들
        for i in range(4):
            t = -each / 2 + each * (i + 0.5) / 4
            piece(curb((4.7, 5.0), (10.35, 10.75), (t - 1.3, t + 1.3), 0.01), TRIM)
            piece(curb((4.7, 5.18), (10.75, 11.12), (t - 1.3, t + 1.3), 0.01), TRIM, shade=1.05)
    whole = (-90 - SPAN, -90 + SPAN)
    for section, light in (([(4.5, 0), (5.42, 0), (5.42, 0.42), (5.2, 0.6), (5.2, 0.8), (4.95, 0.95), (4.5, 0.95)], 0.95), ([(4.5, 7.28), (5.04, 7.28), (5.08, 7.4), (4.9, 7.52), (4.5, 7.52)], 1.05), ([(4.5, 11.12), (5.24, 11.12), (5.3, 11.3), (5.18, 11.46), (5.18, 11.72), (4.5, 11.72)], 1.08)):
        m.add(sweep(section, whole, 44), TRIM, shade=light)
    # 밟는 머리
    for k, (a, b) in enumerate(((0.05, 1.3), (1.3, 2.5), (2.5, 3.6), (3.6, 4.55))):
        for s, e in split(*whole, max(5, round(math.radians(2 * SPAN) * b / 1.25)), 0.0):
            gap = math.degrees(0.012 / max(a, 0.6))
            m.add(curb((a + 0.012, b - 0.012), (11.7, 12.0 + random.uniform(-0.02, 0.0)), (s + gap, e - gap), 0.004), PALE, shade=random.uniform(0.72, 0.98))
    for s, e in split(*whole, 14, 0.4):
        m.add(curb((4.55, 5.08), (11.7, 12.0 + random.uniform(0.0, 0.035)), (s, e), 0.012), TRIM, shade=random.uniform(0.92, 1.1))


# ---- 매달린 탑

def turret(m):
    """모서리에 매달린 탑의 몸통 6m."""
    theatre.HALF = 22.5
    for k in range(8):
        turn = Matrix.Rotation(math.radians(45 * k), 4, "Y")
        piece = lambda bm, colors, **kw: (bm.transform(turn), m.add(bm, colors, **kw))
        piece(curb((1.6, 2.0), (0, 6), (-22.5, 22.5), 0), OLD, shade=0.5)
        for j in range(12):
            slit = k % 2 == 0 and 4 <= j < 8
            for s, e in (((-22, -7), (7, 22)) if slit else ((-22, 0), (0, 22)) if j % 2 else ((-22, -9), (-9, 10), (10, 22))):
                piece(curb((1.9, 2.12 + random.uniform(0, 0.04)), (j * 0.5 + 0.01, j * 0.5 + 0.5), (s + 0.2, e - 0.2), 0.008), OLD, shade=random.uniform(0.74, 1.04))
        if k % 2 == 0:
            piece(curb((1.9, 2.03), (2.0, 4.0), (-7, 7)), DARK)
            piece(curb((1.95, 2.24), (1.82, 2.02), (-11, 11), 0.008), TRIM)
            piece(curb((1.95, 2.24), (3.98, 4.2), (-11, 11), 0.008), TRIM)
        piece(tube([at(2.16, 0, 22.5), at(2.16, 6, 22.5)], [0.09, 0.09], 6, 1), TRIM)
    m.add(sweep([(1.9, 5.72), (2.22, 5.72), (2.34, 5.84), (2.22, 6.0), (1.9, 6.0)], (0, 360), 32), TRIM, shade=1.05)


def turret_foot(m):
    """벽에서 겹겹이 나와 탑을 받친 밑. 윗면이 원점이다."""
    for r, y0, y1 in ((2.3, -0.5, 0.0), (2.12, -0.95, -0.5), (1.8, -1.45, -0.95), (1.4, -2.0, -1.45), (0.95, -2.6, -2.0), (0.5, -3.2, -2.6)):
        m.add(lathe([(0, y0), (r * 0.86, y0), (r * 0.97, y0 + 0.12), (r, y0 + 0.24), (r, y1), (0, y1)], 24, wear=0), TRIM, shade=random.uniform(0.85, 1.05))
    m.add(lathe([(0, -3.9), (0.12, -3.8), (0.24, -3.5), (0.16, -3.3), (0.3, -3.2), (0, -3.2)], 10, wear=0), TRIM, shade=1.1)


def turret_roof(m):
    """이 빠진 슬레이트를 인 뾰족한 지붕. 처마의 밑이 원점이다."""
    m.add(sweep([(1.9, 0), (2.5, 0.0), (2.62, 0.16), (2.4, 0.34), (1.9, 0.34)], (0, 360), 32), TRIM, shade=1.05)
    for k in range(16):
        m.add(curb((2.1, 2.42), (-0.4, 0.0), (22.5 * k - 5, 22.5 * k + 5), 0.01), TRIM)
    m.add(lathe([(2.5, 0.3), (0.05, 7.0)], 20, wear=0), DARK)
    rows = 14
    for j in range(rows):
        a, b = j / rows, (j + 1.35) / rows
        r0, r1 = 2.6 * (1 - a) + 0.06, 2.6 * (1 - min(b, 1)) + 0.03
        y0, y1 = 0.3 + 6.6 * a, 0.3 + 6.6 * min(b, 1)
        count = max(6, round(math.tau * r0 / 0.5))
        for k in range(count):
            if random.random() < 0.05:
                continue
            s, e = 360 * (k + 0.5 * (j % 2)) / count, 360 * (k + 1 + 0.5 * (j % 2)) / count
            lift = random.uniform(0.0, 0.05)
            points = [at(r0 + 0.03 + lift, y0, s + 0.6), at(r0 + 0.03 + lift, y0, e - 0.6), at(r1, y1, e - 0.6), at(r1, y1, s + 0.6)]
            points += [Vector((p.x * 0.96, p.y - 0.06, p.z * 0.96)) for p in points]
            m.add(solid(points, [(0, 1, 2, 3), (7, 6, 5, 4)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]), SLATE, shade=random.uniform(0.6, 0.95))
    finial(m, (0, 6.9, 0), 2.2, IRON)


# ---- 반달 객석

def tribune(m):
    """남쪽 벽에 기댄 두 단의 성가대석. 원점은 벽에서 1m 나온 바닥의 가운데고 북쪽(-z)으로 둥글다."""
    whole = (0.0, 180.0)
    for (r, y, foot, count, back) in ((13.0, 1.9, 0.0, 26, 7.6), (8.0, 3.8, 1.9, 16, 0.4)):
        m.add(curb((back, r - 0.35), (foot, y - 0.2), whole, 0, 6), OLD, shade=0.45)
        # 막힌 홍예가 늘어선 앞면
        each = (whole[1] - whole[0]) / count
        for k in range(count):
            t = whole[0] + each * (k + 0.5)
            w = each / 2
            m.add(curb((r - 0.5, r - 0.22), (foot, y - 0.3), (t - w, t + w), 0), OLD, shade=random.uniform(0.5, 0.66))
            for s in (-1, 1):
                points = [at(q, h, t + s * a * w) for q in (r - 0.3, r - 0.06) for a, h in ((1.0, y - 0.34), (0.72, y - 0.98), (0.0, y - 0.52), (0.0, y - 0.34))]
                m.add(solid(points, [(0, 1, 2, 3), (7, 6, 5, 4)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]), TRIM, shade=random.uniform(0.85, 1.0))
            p = at(r - 0.12, foot, t + w)
            m.add(lathe([(0.17, 0.0), (0.17, 0.16), (0.10, 0.26), (0.10, y - foot - 0.98), (0.17, y - foot - 0.8), (0.17, y - foot - 0.4)], 6, wear=0), TRIM, tuple(p))
        m.add(sweep([(r - 0.6, foot), (r + 0.06, foot), (r + 0.06, foot + 0.16), (r - 0.06, foot + 0.24), (r - 0.6, foot + 0.24)], whole, 40), TRIM, shade=0.9)
        for s, e in split(*whole, count, 0.12):
            chip = 0.16 if random.random() < 0.08 else 0.0
            m.add(curb((r - 0.75, r + 0.06 - chip), (y - 0.36, y + random.uniform(-0.02, 0.0)), (s, e), 0.014), TRIM, shade=random.uniform(0.86, 1.1))
        # 원점에서 벽까지의 1m
        for s, e in split(-r + 0.05, r - 0.05, round(r / 0.8), 0.014):
            m.add(cube(e - s, y - foot, 1.02, 0), OLD, ((s + e) / 2, foot, 0.5), shade=0.5)
            m.add(cube(e - s, 0.3, 1.02, 0), PALE, ((s + e) / 2, y - 0.3 + random.uniform(0.0, 0.004), 0.5), shade=random.uniform(0.66, 0.96))
        rings = split(back, r - 0.75, 4 if back > 1 else 5, 0.0)
        for k, (a, b) in enumerate(rings):
            for s, e in split(*whole, max(3, round(math.pi * (a + b) / 2 / 1.5) + k % 2), 0.0):
                gap = math.degrees(0.012 / a)
                m.add(curb((a + 0.012, b - 0.012), (y - 0.3, y + random.uniform(-0.03, -0.005)), (s + gap, e - gap), 0.004), PALE, shade=random.uniform(0.66, 0.96))


# ---- 돌아온 의자. 빌려 간 층의 것이 저마다 배어 있다.

def seat(m, wood, cushion, trim, tall=0.0):
    """네 다리와 앉는 판과 팔걸이. 등받이는 의자마다 다르다."""
    for x in (-0.5, 0.5):
        m.add(lathe([(0.08, 0), (0.11, 0.05), (0.06, 0.14), (0.10, 0.28), (0.06, 0.42), (0.10, 0.56)], 8, wear=0), wood, (x, 0, 0.46), shade=1.15)
        m.add(worn(cube(0.14, 1.0, 0.16, 0.02), 0.008), wood, (x, 0, -0.44), shade=1.1)
        m.add(tube([(x, 1.0, -0.42), (x * 1.08, 1.06, 0.05), (x * 1.12, 0.98, 0.46), (x * 1.06, 0.86, 0.58)], [0.055, 0.065, 0.075, 0.05], 7, 3), wood, shade=1.25)
        m.add(cube(0.08, 0.46, 0.08, 0.01), wood, (x * 1.06, 0.54, 0.42))
    m.add(cube(1.16, 0.16, 1.06, 0.04), wood, (0, 0.42, 0.0), shade=1.1)
    m.add(cube(1.2, 0.05, 0.05, 0.015), trim, (0, 0.47, 0.54))
    m.add(worn(cube(1.0, 0.16, 0.92, 0.07), 0.01), cushion, (0, 0.57, 0.02), shade=0.85)
    m.add(rivets([(x * 0.09, 0.50, 0.57) for x in range(-5, 6)], 0.018, (0, 0, 1)), trim)


def chair_garden(m):
    """두 줄기가 휘어 만난 등받이에 아직 잎이 돋는다."""
    bark = (0x4A3A26, 0x57452C, 0x3E3020)
    seat(m, bark, (0x3E5A3C, 0x4A6644), (0x7C8A4C,))
    for s in (-1, 1):
        m.add(tube([(s * 0.5, 0.5, -0.44), (s * 0.66, 1.2, -0.5), (s * 0.62, 1.9, -0.56), (s * 0.2, 2.5, -0.56), (-s * 0.16, 2.72, -0.5), (-s * 0.34, 2.6, -0.42)], [0.10, 0.11, 0.09, 0.07, 0.05, 0.02], 8, 5, 0.01), bark, shade=1.2)
        for k, (x, y, end) in enumerate(((0.42, 0.7, 2.2), (0.18, 0.66, 2.42))):
            m.add(tube([(s * x, y, -0.46), (s * (x - 0.16), 1.3, -0.52), (s * x * 0.9, 1.8, -0.55), (s * x * 0.5, end, -0.55)], [0.045, 0.05, 0.04, 0.03], 6, 4), bark, shade=1.05)
        for k in range(13):
            y = random.uniform(1.0, 2.7)
            x = s * (0.64 - max(0, y - 1.9) * 0.62 + random.uniform(-0.08, 0.1))
            m.add(leaf(0.26, 0.15, 0.4, 0.3, 2), (0x56703E, 0x6A8248, 0x48603A), (x, y, -0.5 + random.uniform(-0.05, 0.1)), (random.uniform(-40, 60), random.uniform(0, 360), random.uniform(-40, 40)), shade=1.2)
        for x, y in ((0.52, 2.1), (0.14, 2.66), (0.66, 1.35)):
            for turn in range(5):
                m.add(leaf(0.12, 0.10, 0.3, 0.2, 2, round=0.8), (0xD8B4C0, 0xE8D4D8), (s * x, y, -0.40), (0, 0, 72 * turn), shade=1.0)
            m.add(lathe([(0, -0.02), (0.035, 0), (0, 0.03)], 6, wear=0), (0xC89A40,), (s * x, y, -0.36), (90, 0, 0))


def chair_clock(m):
    """등받이가 멎은 시계판과 톱니다."""
    iron = (0x4A3C30, 0x3E3229)
    seat(m, iron, (0x7A3A22, 0x6A301C), BRASS)
    for x in (-0.46, 0.46):
        m.add(tube([(x, 0.9, -0.46), (x * 1.05, 1.5, -0.5)], [0.07, 0.06], 8, 1), BRASS)
    y, z = 2.0, -0.5
    ring = [(0.66 * math.cos(math.tau * k / 72) * r, 0.66 * math.sin(math.tau * k / 72) * r) for k in range(72) for r in ((1.14 if k % 6 < 3 else 1.0),)]
    m.add(solid([(px, y + py, z + dz) for dz in (-0.08, 0.06) for px, py in ring], [tuple(reversed(range(72))), tuple(range(72, 144))] + [(k, (k + 1) % 72, 72 + (k + 1) % 72, 72 + k) for k in range(72)]), BRASS, shade=0.9)
    m.add(lathe([(0, 0), (0.56, 0.0), (0.56, 0.03), (0.50, 0.05), (0, 0.045)], 36, wear=0), (0xCFC4A4, 0xC4B896), (0, y, z + 0.06), (90, 0, 0))
    m.add(hoop(0.53, 0.05, 0.06, 36, 0), BRASS, (0, y, z + 0.09), (90, 0, 0))
    for k in range(12):
        t = math.tau * k / 12
        m.add(cube(0.035, 0.11, 0.02, 0), DARK, (0.42 * math.sin(t), y + 0.42 * math.cos(t), z + 0.115), (0, 0, -math.degrees(t)))
    for turn, long in ((-38, 0.26), (64, 0.38)):
        m.add(cube(0.05, long, 0.02, 0.006), IRON, (0, y, z + 0.13), (0, 0, turn))
    m.add(lathe([(0, 0), (0.05, 0), (0.03, 0.05), (0, 0.06)], 10, wear=0), BRASS, (0, y, z + 0.13), (90, 0, 0))
    for x in (-0.58, 0.58):
        finial(m, (x, 1.06, -0.45), 0.7, BRASS)


def chair_crystal(m):
    """은빛 틀에서 자란 수정이 부채처럼 등을 이룬다."""
    silver = (0x7C868E, 0x6C767E, 0x8C969C)
    ice = (0x6A8E9C, 0x55808F, 0x86A2AA, 0x486F82)
    seat(m, silver, (0x35566E, 0x2E4A62), (0xB8C4CA,))
    m.add(cube(1.16, 0.2, 0.2, 0.04), silver, (0, 0.92, -0.48), shade=1.1)
    for k in range(9):
        lean = (k - 4) * 9.5
        long = 1.85 - abs(k - 4) * 0.21 + random.uniform(-0.08, 0.1)
        wide = 0.15 - abs(k - 4) * 0.010
        m.add(lathe([(wide * 0.7, 0), (wide, long * 0.2), (wide * 0.94, long * 0.78), (0, long)], 6, wear=0), ice, (0.10 * (k - 4), 0.98, -0.48 - 0.03 * (k % 2)), (0, 30 * k, -lean), shade=1.25)
    for x in (-0.56, 0.56):
        for k in range(3):
            m.add(lathe([(0.05, 0), (0.06, 0.1), (0, 0.32 - 0.06 * k)], 6, wear=0), ice, (x, 1.0 + 0.0 * k, 0.40 - k * 0.09), (random.uniform(-16, 16), 0, random.uniform(-22, 22)), shade=1.2)


def chair_heart(m):
    """불에 그을린 쇠의자. 가시 돋친 두 뿔이 등에서 심장 모양으로 만난다."""
    iron = (0x3A3236, 0x2E282C, 0x463A3C)
    ember = (0xC0402C, 0xD8643A, 0xA8301F)
    seat(m, iron, (0x6A1F28, 0x581820), (0x8A5A44,))
    for s in (-1, 1):
        m.add(tube([(s * 0.5, 0.9, -0.46), (s * 0.74, 1.5, -0.5), (s * 0.78, 2.1, -0.52), (s * 0.46, 2.52, -0.52), (s * 0.12, 2.34, -0.5), (0, 2.0, -0.48)], [0.08, 0.10, 0.10, 0.09, 0.07, 0.04], 8, 5, 0.012), iron, shade=1.25)
        m.add(tube([(s * 0.40, 0.95, -0.46), (s * 0.46, 1.5, -0.5), (s * 0.30, 2.0, -0.51), (s * 0.08, 2.26, -0.50)], [0.05, 0.055, 0.05, 0.03], 7, 4), iron, shade=1.1)
        for x, y, lean in ((0.80, 1.7, -72), (0.80, 2.2, -50), (0.56, 2.56, -22), (0.66, 1.3, -96)):
            m.add(lathe([(0.06, 0), (0, 0.26)], 6, wear=0), iron, (s * x, y, -0.51), (0, 0, s * lean))
    # 식지 않은 불씨가 든 유리 심장
    m.add(lathe([(0, 0), (0.10, 0.08), (0.24, 0.34), (0.22, 0.52), (0.12, 0.62), (0, 0.64)], 8, wear=0, squash=0.5), ember, (0, 1.36, -0.48), shade=1.35)
    for k in range(4):
        m.add(tube([(0, 1.36, -0.40), (0.25 * math.sin(k * 1.6), 1.6, -0.36), (0.12 * math.cos(k * 2.1), 2.02, -0.42)], [0.018, 0.022, 0.014], 5, 3), IRON)


def chair_throne(m):
    """공주가 비워 둔 가장 높은 의자. 등에 일곱 빛깔의 유리가 박혔고, 팔걸이에 리본이 묶여 있다."""
    gilt = (0x6E5630, 0x60492A, 0x7A6238)
    seat(m, gilt, (0x4A2A5E, 0x40244F), (0xD0B070,))
    for x in (-0.5, 0.5):
        m.add(worn(cube(0.13, 2.1, 0.15, 0.03), 0.008), gilt, (x, 0.8, -0.46), shade=1.1)
        finial(m, (x, 2.88, -0.46), 0.9, BRASS)
    path = arch(0.46, 0.9, 2.3, 0.7, 7)
    m.add(mould(path, [(0, -0.08), (0, 0.10), (0.07, 0.13), (0.11, 0.0), (0.11, -0.08)]), gilt, (0, 0, -0.46), shade=1.2)
    m.add(solid([(x, y, z) for z in (-0.50, -0.46) for x, y in path], [tuple(range(len(path))), tuple(reversed(range(len(path), 2 * len(path))))] + [(k, k + 1, len(path) + k + 1, len(path) + k) for k in range(len(path) - 1)]), (0x35203E,))
    for k, color in enumerate((0x7A2C38, 0x7E4C2E, 0x807038, 0x3A6646, 0x305A78, 0x3A4478, 0x583A74)):
        t = math.radians(150 - 20 * k)
        m.add(lathe([(0, 0), (0.075, 0.02), (0.05, 0.05), (0, 0.06)], 8, wear=0), (color,), (0.32 * math.cos(t), 2.2 + 0.32 * math.sin(t), -0.44), (90, 0, 0), shade=1.15)
    m.add(worn(cube(0.62, 1.0, 0.07, 0.04), 0.01), (0x4A2A5E, 0x40244F), (0, 1.0, -0.44), shade=0.8)
    finial(m, (0, 2.98, -0.46), 1.0, BRASS)
    for s in (-1, 1):
        m.add(tube([(0.62, 1.0, 0.42), (0.66, 1.1, 0.42 + s * 0.12), (0.66, 1.02, 0.42 + s * 0.2), (0.62, 0.99, 0.42)], [0.02, 0.035, 0.03, 0.02], 6, 4), (0xB04A66,), shade=1.2)


def chair_place(m):
    """의자가 돌아올 둥근 받침. 가운데가 오래 놓인 다리에 눌려 닳았다."""
    m.add(lathe([(0, -0.05), (1.12, -0.05), (1.14, 0.05), (1.06, 0.10), (0, 0.10)], 32, wear=0.004), TRIM, shade=0.85)
    m.add(lathe([(0, 0.09), (0.80, 0.09), (0.80, 0.112), (0, 0.112)], 32, wear=0.004), PALE, shade=0.7)
    for x in (-0.5, 0.5):
        for z in (-0.44, 0.46):
            m.add(lathe([(0, 0.108), (0.075, 0.108), (0.07, 0.115), (0, 0.114)], 8, wear=0), TRIM, (x, 0, z), shade=0.45)
    for k in range(4):
        m.add(rock(random.uniform(0.08, 0.16), 0.08, 0.1, 1, 7), OLD, tuple(at(random.uniform(0.9, 1.3), 0.06, random.uniform(0, 360))))


OPEN = {"wall": False, "deep": 0.9}
SMALL = {"wall": False, "deep": 0.25}
BUILD = [(name, flight(name), OPEN) for name in FLIGHTS] + [
    ("Bastion", bastion, OPEN), ("Bartizan", turret, OPEN), ("BartizanFoot", turret_foot, OPEN), ("BartizanRoof", turret_roof, SMALL), ("Tribune", tribune, OPEN),
    ("ChairGarden", chair_garden, SMALL), ("ChairClock", chair_clock, SMALL), ("ChairCrystal", chair_crystal, SMALL), ("ChairHeart", chair_heart, SMALL), ("ChairThrone", chair_throne, SMALL), ("ChairPlace", chair_place, SMALL),
]

if __name__ == "__main__":
    export(BUILD)
