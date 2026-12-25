"""무너진 둥근 극장. 새 방의 첫 80m를 이룬다. 단과 객석과 바깥벽의 토막, 받침 기둥, 바람을 뿜는 석수, 바닥에 새긴 바람 고리, 나가는 벽을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/theatre.py -- \\
    game/assets/dressing/theatre.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다.
- 둥근 토막은 원점이 극장의 축이고 +x를 가운데로 10도를 차지한다. 게임은 축에 놓고 돌리기만 한다. 반지름은 sim/src/rooms.rs의 TIERS, ROWS와 같아야 한다.
- 단의 원점은 윗면, 객석과 바깥벽의 원점은 땅의 높이(y 0)다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import rock, solid, worn

HALF = 5.0
OLD = BRICK + (0x5C6064, 0x6A6A66)
MOSS = (0x4C5A44, 0x56624A)


def at(r, y, t):
    t = math.radians(t)
    return Vector((r * math.cos(t), y, -r * math.sin(t)))


def curb(r, y, t, rough=0.012, step=3.4):
    """r, y, t의 [처음, 끝]을 채운 휜 돌. 모서리마다 조금씩 어긋난다."""
    n = max(1, math.ceil((t[1] - t[0]) / step))
    jag = lambda: random.uniform(-rough, rough)
    points = [at(a + jag(), b + jag(), t[0] + (t[1] - t[0]) * k / n) for k in range(n + 1) for a, b in ((r[0], y[0]), (r[1], y[0]), (r[1], y[1]), (r[0], y[1]))]
    faces = [(k * 4 + i, k * 4 + (i + 1) % 4, k * 4 + 4 + (i + 1) % 4, k * 4 + 4 + i) for k in range(n) for i in range(4)]
    return solid(points, faces + [(0, 1, 2, 3), tuple(n * 4 + i for i in range(4))])


def sweep(section, t=(-HALF, HALF), n=4):
    """(r, y)의 닫힌 단면을 둥글게 끈다."""
    m = len(section)
    points = [at(r, y, t[0] + (t[1] - t[0]) * k / n) for k in range(n + 1) for r, y in section]
    faces = [(k * m + i, k * m + (i + 1) % m, k * m + m + (i + 1) % m, k * m + m + i) for k in range(n) for i in range(m)]
    return solid(points, faces + [tuple(range(m)), tuple(n * m + i for i in range(m))])


def hollow(profile, sides):
    """lathe와 같되 끝을 막지 않는다. 고리와 목구멍에 쓴다."""
    return loft([[(r * math.cos(math.tau * k / sides), y, r * math.sin(math.tau * k / sides)) for k in range(sides)] for r, y in profile], 0.0, False)


def split(low, high, count, gap):
    """고르지 않게 나눈 [처음, 끝]들"""
    cuts = [low] + [low + (high - low) * (k + random.uniform(-0.2, 0.2)) / count for k in range(1, count)] + [high]
    return [(a + gap / 2, b - gap / 2) for a, b in zip(cuts, cuts[1:])]


def courses(m, r, low, high, count, tall=0.5, keep=lambda t, y: True, proud=0.05, colors=OLD):
    """어긋나게 쌓은 돌벽. keep이 거짓인 돌은 빠져 있다."""
    rows = max(1, round((high - low) / tall))
    tall = (high - low) / rows
    for j in range(rows):
        y = low + j * tall
        slide = HALF / count * (j % 2)
        cuts = [-HALF] + [c for c in (-HALF + slide + 2 * HALF * k / count for k in range(count + 1)) if -HALF < c < HALF] + [HALF]
        for a, b in zip(cuts, cuts[1:]):
            if keep((a + b) / 2, y + tall / 2):
                out = random.uniform(0, proud)
                m.add(curb((r[0] - out, r[1] + out), (y + 0.012, y + tall), (a + 0.03, b - 0.03), 0.014), colors, shade=random.uniform(0.86, 1.06))


# ---- 밟는 단

def tier(inner, outer, hang=6.4):
    def make(m):
        m.add(curb((inner + 0.12, outer - 0.12), (-1.2, -0.1), (-HALF, HALF)), OLD, shade=0.45)
        rings = split(inner + 0.62, outer - 0.62, 4, 0.0)
        for k, (a, b) in enumerate(rings):
            wide = math.radians(2 * HALF) * (a + b) / 2
            for s, e in split(-HALF, HALF, max(2, round(wide / 1.35) + (k % 2)), 0.0):
                gap = math.degrees(0.012 / a)
                sunk = random.uniform(-0.02, 0.0)
                m.add(curb((a + 0.012, b - 0.012), (-0.2, sunk), (s + gap, e - gap), 0.004), TRIM if random.random() < 0.3 else BRICK, shade=random.uniform(0.82, 1.12))
        for r, way in ((inner, 1), (outer, -1)):
            # 닳은 턱돌과 그 밑의 쇠시리
            for s, e in split(-HALF, HALF, 3, 0.05):
                m.add(curb(sorted((r - way * 0.10, r + way * 0.60)), (-0.30, random.uniform(-0.02, 0.0)), (s, e), 0.012), TRIM, shade=random.uniform(0.9, 1.1))
            m.add(sweep([(r + way * 0.3, -0.30), (r - way * 0.03, -0.30), (r - way * 0.05, -0.36), (r + way * 0.05, -0.46), (r + way * 0.05, -0.56), (r + way * 0.3, -0.56)]), TRIM)
            count = max(3, round(math.radians(2 * HALF) * r / 0.62))
            for k in range(count):
                t = -HALF + 2 * HALF * (k + 0.5) / count
                w = math.degrees(0.13 / r)
                if random.random() < 0.86:
                    m.add(curb(sorted((r + way * 0.02, r + way * 0.34)), (-0.86 + random.uniform(0, 0.08), -0.56), (t - w, t + w)), TRIM)
            for s, e in split(-HALF, HALF, 3, 0.03):
                m.add(curb(sorted((r + way * 0.10, r + way * 0.5)), (-1.2, -0.58), (s, e)), BRICK)
        # 떨어져 나가고 남은 밑의 돌들. 가운데일수록 깊다.
        radial, round_ = 6, 5
        for i in range(radial):
            for j in range(round_):
                a, b = (inner + 0.15 + (outer - inner - 0.3) * (i + k) / radial for k in (0, 1))
                s, e = (-HALF + 2 * HALF * (j + k) / round_ for k in (0, 1))
                deep = 1.0 - (abs(i - (radial - 1) / 2) / (radial / 2)) ** 2
                for k in range(int(deep * random.uniform(1.4, hang) + random.random())):
                    pull = 0.05 + 0.04 * k
                    m.add(curb((a + random.uniform(0, pull), b - random.uniform(0, pull)), (-1.2 - 0.5 * (k + 1), -1.2 - 0.5 * k), (s + random.uniform(0, 0.25), e - random.uniform(0, 0.25)), 0.05), OLD, shade=0.92 - 0.06 * k)
    return make


def fracture(m):
    """단이 끊긴 자리. 원점은 끊긴 면의 윗면 가운데이고 +z로 비어져 나온다. 폭은 5.8이다."""
    for j in range(5):
        for a, b in split(-2.85, 2.85, 6, 0.03):
            long = random.uniform(-0.1, 1.15) * (1.0 - abs(j - 1.6) * 0.18)
            if long > 0.12:
                m.add(rock(b - a, random.uniform(0.40, 0.52), long + 0.6, 2, 10, 0.06, 0.0) if random.random() < 0.55 else worn(cube(b - a, 0.42, long + 0.5, 0.06), 0.06, 3), OLD, ((a + b) / 2, -0.62 - j * 0.43, long / 2 - 0.25), (random.uniform(-6, 10), random.uniform(-9, 9), random.uniform(-4, 4)), shade=0.95 - j * 0.06)


def pier(m):
    """단을 떠받친 다발기둥. 윗면이 원점이고 어둠 속으로 18m 내려간다."""
    for k in range(5):
        w = 2.5 - 0.28 * k
        m.add(cube(w, 0.36, w, 0.05), TRIM if k % 2 == 0 else BRICK, (0, -0.36 * (k + 1), 0))
    y = -1.8
    while y > -18:
        tall = random.uniform(0.7, 1.0)
        m.add(worn(lathe([(0.72, y - tall + 0.012), (0.75, y - tall + 0.05), (0.75, y - 0.05), (0.72, y)], 10, wear=0), 0.012), OLD, (random.uniform(-0.02, 0.02), 0, random.uniform(-0.02, 0.02)), (0, random.uniform(0, 9), 0))
        y -= tall
    for turn in range(4):
        a = math.radians(45 + 90 * turn)
        x, z = 0.74 * math.cos(a), 0.74 * math.sin(a)
        end = random.uniform(-17, -9) if turn else -18
        m.add(lathe([(0.0, end), (0.19, end), (0.19, -2.3), (0.28, -2.2), (0.2, -2.1), (0.34, -1.8), (0, -1.8)], 7, wear=0), TRIM, (x, 0, z))
        m.add(lathe([(0.24, -7.1), (0.29, -7.0), (0.24, -6.9)], 7, wear=0), TRIM, (x, 0, z))


# ---- 객석과 바깥벽

ROWS = ((28.3, 1.5), (29.2, 2.4), (30.1, 3.3), (31.0, 0))


def seats(broken):
    def make(m):
        for (inner, top), (outer, _) in zip(ROWS, ROWS[1:]):
            for s, e in split(-HALF, HALF, 4, 0.04):
                # 앉는 돌은 앞이 조금 비어져 나오고, 그 밑은 오목하게 파였다.
                chip = random.random() < (0.28 if broken else 0.06)
                m.add(curb((inner + (0.42 if chip else -0.02), outer + 0.02), (top - 0.26, top - random.uniform(0, 0.03)), (s, e), 0.016), TRIM, shade=random.uniform(0.82, 1.08))
            m.add(curb((inner + 0.16, outer + 0.04), (top - 0.95, top - 0.24), (-HALF, HALF), 0.0), OLD, shade=0.8)
        # 객석을 가르는 계단
        if not broken:
            for k in range(7):
                m.add(curb((28.24 + 0.42 * k, 28.74 + 0.42 * k), (0.4, 0.96 + 0.40 * k), (-0.95, 0.95), 0.01), TRIM, shade=1.0)
        # 무대로 떨어지는 안벽. 막힌 홍예가 줄지어 선다.
        low, spring, wide = -9.0, -3.6, 2.9
        gap = lambda t, y: abs(t) < wide and low < y < spring + math.sqrt(max(wide ** 2 - t * t, 0)) * 0.62
        courses(m, (28.3, 28.9), -16.0, 0.56, 4, 0.55, lambda t, y: not gap(t, y))
        courses(m, (28.95, 29.2), low - 0.5, spring + 2.6, 4, 0.62, colors=OLD if broken else DARK, proud=0.02)
        path = [(t, spring + math.sqrt(max(wide ** 2 - t * t, 0)) * 0.62) for t in (-2.9, -2.5, -1.7, -0.6, 0.6, 1.7, 2.5, 2.9)]
        for (a, p), (b, q) in zip(path, path[1:]):
            lift = lambda t: 0.45 * abs(t) / wide
            points = [at(r, y, t) for r in (28.18, 28.7) for t, y in ((a, p), (b, q), (b * 1.13, q + 0.55 - lift(b)), (a * 1.13, p + 0.55 - lift(a)))]
            m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.92, 1.1))
        m.add(sweep([(28.6, 0.24), (28.14, 0.24), (28.08, 0.12), (28.22, -0.05), (28.22, -0.16), (28.6, -0.16)]), TRIM)
        for side in (-1, 1):
            post(m, 28.2, side * HALF, -16.0, 0.24, 0.24)
        if broken:
            for k in range(5):
                m.add(rock(random.uniform(0.3, 0.75), random.uniform(0.2, 0.45), random.uniform(0.3, 0.6), 1, 9), OLD, at(*random.choice(((28.8, 1.48), (29.6, 2.38), (30.5, 3.28))), random.uniform(-4, 4)), (0, random.uniform(0, 360), 0))
    return make


def post(m, r, t, low, high, wide):
    """벽에 붙은 가는 기둥. 양옆의 토막이 반씩 나눠 가지므로 겹쳐도 하나로 보인다."""
    foot = at(r, 0, t)
    m.add(lathe([(0, low), (wide * 1.7, low), (wide * 1.7, low + 0.3), (wide * 1.2, low + 0.42), (wide, low + 0.6), (wide, high - 0.75), (wide * 1.25, high - 0.68), (wide, high - 0.6), (wide * 1.2, high - 0.4), (wide * 1.9, high - 0.16), (wide * 1.9, high), (0, high)], 8, wear=0), TRIM, tuple(foot))


def bay(tops, seed):
    """바깥벽의 한 칸. tops는 왼쪽 끝에서 오른쪽 끝까지 남은 높이다. 홍예의 창은 뚫려 있어 뒤의 달빛이 비친다."""
    storeys = ((3.3, 8.2, 3.1), (12.0, 16.0, 2.5))

    def make(m):
        random.seed(seed)

        def top(t):
            x = (t + HALF) / (2 * HALF) * (len(tops) - 1)
            k = min(int(x), len(tops) - 2)
            return tops[k] + (tops[k + 1] - tops[k]) * (x - k) + noise.noise(Vector((t * 0.9, seed, 0))) * 1.1

        rise = 0.86
        crown = lambda t, spring, w: spring + rise * (math.sqrt(max((1.5 * w) ** 2 - (abs(t) + 0.5 * w) ** 2, 0)))
        hole = lambda t, y: any(abs(t) < w and foot < y < crown(t, spring, w) for foot, spring, w in storeys)
        keep = lambda t, y: y < top(t) and not hole(t, y)
        courses(m, (31.1, 32.3), 2.4, max(tops) + 0.6, 6, 0.52, keep, 0.06)
        for foot, spring, w in storeys:
            path = [w * k / 5 for k in range(-5, 6)]
            for a, b in zip(path, path[1:]):
                p, q = crown(a, spring, w), crown(b, spring, w)
                if max(p, q) + 0.7 < min(top(a), top(b)):
                    # 홍예돌은 아치의 바깥으로 두께를 준다.
                    n = Vector((-(q - p), (b - a) * 0.55)).normalized() * 0.58
                    shift = lambda t, y: (t + n.x / 0.55, y + n.y)
                    points = [at(r, y, t) for r in (30.96, 32.44) for t, y in ((a, p), (b, q), shift(b, q), shift(a, p))]
                    m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.9, 1.1))
            for side in (-1, 1):
                if spring < top(side * w) - 0.5:
                    post(m, 31.0, side * (w + 0.28), foot, spring + 0.1, 0.17)
        # 층 사이의 돌림띠
        for y in (10.6, 19.4):
            for s, e in split(-HALF, HALF, 3, 0.04):
                if y + 0.6 < min(top(s), top(e)):
                    m.add(sweep([(31.6, y), (30.86, y), (30.70, y + 0.16), (30.70, y + 0.30), (30.92, y + 0.42), (31.6, y + 0.52)], (s, e), 1), TRIM)
        for side in (-1, 1):
            high = top(side * HALF)
            for low, up in ((3.3, 10.6), (11.1, 19.4)):
                end = min(up, high - 0.4)
                if end - low > 1.5:
                    post(m, 30.92, side * HALF, low, end, 0.30)
        for k in range(4):
            t = random.uniform(-4.4, 4.4)
            m.add(rock(random.uniform(0.3, 0.7), 0.35, random.uniform(0.3, 0.6), 1, 9), OLD, at(31.6, top(t) - 0.35, t))
    return make


def stump(m):
    """넷째 바람길이 들이받는 벽. 원점은 윗면 가운데이고 두께(x) 1.8, 폭(z) 5.4다."""
    y, j = -0.02, 0
    while y > -26:
        tall = random.uniform(0.44, 0.6)
        for a, b in split(-2.7, 2.7, 4 + j % 2, 0.02):
            bite = random.random() < 0.10
            if j == 0 and a > 0.9:
                continue
            m.add(worn(cube(1.72 - 0.4 * bite, tall - 0.014, b - a, 0.05 if j < 4 else 0), 0.035, 2.5), OLD if j % 6 else TRIM, (0.16 * bite, y - tall, (a + b) / 2), shade=random.uniform(0.84, 1.08))
        y -= tall
        j += 1
    # 한때 천장으로 뻗던 홍예의 밑동
    for side in (-1, 1):
        for k in range(4):
            m.add(cube(0.8, 0.5, 0.5, 0.04), TRIM, (side * (1.0 + 0.10 * k * k), -4.2 + 0.52 * k, 0), (0, 0, -side * 9 * k), shade=1.05)
        m.add(cube(0.7, 0.4, 0.9, 0.05), TRIM, (side * 1.0, -4.7, 0))
        m.add(lathe([(0, -26), (0.26, -26), (0.26, -5.2), (0.4, -4.75), (0, -4.7)], 8, wear=0), TRIM, (side * 0.98, 0, 0))


def orchestra(m):
    """어둠 속에 갈라진 옛 무대. 반지름 13이고 원점은 가운데의 윗면이다."""
    for a, b in ((0.0, 2.2), (2.2, 4.6), (4.6, 7.2), (7.2, 10.0), (10.0, 13.0)):
        count = max(6, round(math.tau * b / 2.6))
        for k in range(count):
            if b > 9 and random.random() < 0.22:
                continue
            t = 360 * k / count
            wide = 360 / count
            dip = random.uniform(-0.5, 0.0) * (b / 13) ** 2
            m.add(curb((a + 0.03, b - 0.03), (dip - 0.6, dip), (t + 0.3, t + wide - 0.3), 0.05, 12), TRIM if a in (2.2, 7.2) else OLD, shade=random.uniform(0.75, 1.1))
    for k in range(9):
        a, r = random.uniform(0, math.tau), random.uniform(5, 12)
        m.add(rock(random.uniform(0.8, 2.4), random.uniform(0.6, 1.5), random.uniform(0.8, 2.0), 2, 11), OLD, (r * math.cos(a), -0.1, r * math.sin(a)))
    # 쓰러진 기둥
    for k in range(5):
        m.add(lathe([(0, 0), (0.8, 0), (0.85, 0.06), (0.85, 1.5), (0.8, 1.56), (0, 1.56)], 12, wear=0.01), TRIM, (-6 + 1.9 * k, 0.75, 3.4 - 0.5 * k + random.uniform(-0.25, 0.25)), (0, 14, -90 + random.uniform(-7, 7)))


# ---- 바람

def wind_ring(m):
    """바닥에 새긴 바람 고리. 반지름 2.1이고 세 갈래 소용돌이가 가운데로 모인다."""
    ring = lambda r, w, h: hollow([(r - w, 0), (r - w * 0.7, h), (r + w * 0.7, h), (r + w, 0)], 40)
    m.add(lathe([(0, -0.06), (2.1, -0.06), (2.1, 0.012), (0, 0.012)], 40, wear=0), TRIM, shade=0.95)
    m.add(ring(2.02, 0.11, 0.05), TRIM, shade=1.15)
    m.add(ring(1.68, 0.05, 0.035), TRIM, shade=1.1)
    m.add(ring(0.42, 0.06, 0.04), TRIM, shade=1.1)
    for k in range(24):
        a = math.tau * k / 24
        m.add(cube(0.05, 0.03, 0.17, 0), TRIM, (1.85 * math.cos(a), 0, 1.85 * math.sin(a)), (0, 90 - math.degrees(a), 0))
    for k in range(3):
        turn = math.tau * k / 3
        path = [(r * math.cos(turn + (1.6 - r) * 1.7), 0.012, r * math.sin(turn + (1.6 - r) * 1.7)) for r in (1.6, 1.3, 1.0, 0.72, 0.5)]
        m.add(tube(path, [0.035, 0.07, 0.085, 0.07, 0.03], 5, 4), TRIM, shade=1.12)
        curl = [(0.95 + 0.26 * (1 - s / 9) * math.cos(s * 0.75), 0.012, 0.26 * (1 - s / 9) * math.sin(s * 0.75)) for s in range(9)]
        c, s = math.cos(turn + 0.2), math.sin(turn + 0.2)
        m.add(tube([(x * c - z * s, y, x * s + z * c) for x, y, z in curl], [0.05] * 8 + [0.02], 5, 2), TRIM, shade=1.12)


def wind_wheel(m):
    """쇠로 벼린 바람바퀴. 원점이 굴대이고 +z를 본다. 반지름은 1이다."""
    rust = (0x4A4440, 0x5A4A3E, 0x3E4148)
    brass = (0x8A6E3C, 0x7A6236)
    m.add(lathe([(0, 0.0), (0.17, 0.02), (0.17, 0.10), (0.10, 0.17), (0.05, 0.25), (0, 0.27)], 12, wear=0), brass, tilt=(90, 0, 0))
    m.add(hollow([(0.93, -0.03), (0.99, -0.03), (0.99, 0.03), (0.93, 0.03), (0.93, -0.03)], 36), rust, (0, 0, 0.05), (90, 0, 0), shade=1.1)
    for k in range(8):
        a = 45 * k
        # 바람을 받게 비스듬히 휜 날. 가운데는 좁고 끝은 낫처럼 휜다.
        rows = [(0.14, 0.05, 0.0), (0.36, 0.15, 0.03), (0.60, 0.23, 0.08), (0.82, 0.22, 0.16), (0.97, 0.05, 0.28)]
        points = [(x, w * s + lean, 0.05 + 0.32 * w * s + z) for z in (0.0, 0.022) for x, w, lean in rows for s in (-1, 1)]
        n = len(rows) * 2
        faces = [(i, i + 1, i + 3, i + 2) for i in range(0, n - 2, 2)] + [(n + i, n + i + 2, n + i + 3, n + i + 1) for i in range(0, n - 2, 2)]
        rim = [i for i in range(0, n, 2)] + [i for i in range(n - 1, 0, -2)]
        faces += [(p, q, n + q, n + p) for p, q in zip(rim, rim[1:] + rim[:1])]
        m.add(solid(points, faces), rust, (0, 0, 0), (0, 0, a), shade=random.uniform(0.85, 1.15))
        m.add(tube([(0.12, 0, 0.03), (0.95, 0.02, 0.03)], [0.028, 0.018], 6, 1), brass, tilt=(0, 0, a))


SIDES = {10: 7, 9: 6, 8: 6, 7: 5, 6: 4, 5: 4}


def beast(m):
    # 넷이 한 화면에 들고 그림자까지 지므로 관의 면을 아낀다.
    pipe = lambda path, sizes, sides=8, steps=4, wear=0.0: tube(path, sizes, SIDES[sides], min(steps, 2), wear)
    """바람을 뿜는 석수. 벌린 입의 가운데가 원점이고 +z로 뿜는다. 입의 반지름은 0.95쯤, 바닥은 y -1.1이다."""
    ash = (0x868A8C, 0x7A7E82, 0x90948F)
    dark = (0x4A4E54,)
    # 목구멍. 안쪽이 어둡다.
    m.add(hollow([(0.0, -1.9), (0.55, -1.8), (0.72, -1.3), (0.84, -0.5), (0.98, 0.1), (1.12, 0.12), (1.2, -0.3)], 18), dark, (0, 0, 0), (90, 0, 0))
    # 머리: 정수리에서 콧등, 볼, 턱. 단면을 앞뒤로 잇는다.
    def skull(z, wide, high, low, n=16):
        return [(wide * math.cos(math.tau * k / n), (high if math.sin(math.tau * k / n) > 0 else low) * math.sin(math.tau * k / n), z) for k in range(n)]
    m.add(worn(loft([skull(-2.3, 0.9, 1.05, 0.95), skull(-1.7, 1.35, 1.55, 1.05), skull(-1.0, 1.5, 1.72, 1.08), skull(-0.45, 1.42, 1.5, 1.08), skull(-0.1, 1.24, 1.18, 1.06)], 0.0, False), 0.035, 2.2), ash)
    # 윗입술과 코
    lip = [(1.13 * math.cos(a), 1.0 * math.sin(a) + 0.08, 0.12 + 0.34 * math.sin(a) ** 2) for a in (math.pi * k / 12 for k in range(13))]
    m.add(pipe(lip, [0.13, 0.17, 0.2, 0.23, 0.26, 0.29, 0.31, 0.29, 0.26, 0.23, 0.2, 0.17, 0.13], 8, 2, 0.012), ash, shade=1.06)
    jaw = [(1.13 * math.cos(a), 0.96 * math.sin(a) - 0.06, 0.12 + 0.3 * math.sin(a) ** 2) for a in (-math.pi * k / 12 for k in range(13))]
    m.add(pipe(jaw, [0.13] + [0.19] * 11 + [0.13], 8, 2, 0.012), ash)
    m.add(pipe([(0, 1.72, -0.9), (0, 1.62, -0.35), (0, 1.42, 0.12), (0, 1.32, 0.52), (0, 1.16, 0.62)], [0.42, 0.40, 0.34, 0.33, 0.16], 10, 3, 0.015), ash, shade=1.04)
    for side in (-1, 1):
        m.add(lathe([(0, -0.1), (0.13, -0.02), (0.15, 0.08), (0, 0.16)], 8, wear=0.01), ash, (side * 0.21, 1.27, 0.55))
        m.add(lathe([(0, 0), (0.06, 0.01), (0, 0.03)], 7, wear=0), DARK, (side * 0.17, 1.22, 0.72), (80, 0, 0))
        # 짓누른 눈썹 뼈와 그 밑의 깊은 눈
        m.add(pipe([(side * 0.22, 1.55, 0.14), (side * 0.62, 1.66, 0.12), (side * 1.02, 1.56, -0.12), (side * 1.32, 1.24, -0.5)], [0.12, 0.2, 0.19, 0.08], 8, 3, 0.012), ash, shade=1.1)
        m.add(lathe([(0, -0.13), (0.15, -0.04), (0.15, 0.04), (0, 0.13)], 9, wear=0), dark, (side * 0.66, 1.38, 0.1), (70, 0, 0), shade=0.7)
        # 송곳니
        for x, y, size, flip in ((0.52, 0.92, 0.62, 180), (0.85, 0.62, 0.36, 180), (0.24, 1.0, 0.30, 180), (0.60, -0.78, 0.48, 0), (0.28, -0.92, 0.28, 0)):
            m.add(pipe([(0, 0, 0), (0, size * 0.55, 0.05), (0, size, -0.02)], [size * 0.24, size * 0.17, size * 0.02], 7, 3), TRIM, (side * x, y, 0.36), (0, 0, flip), shade=1.25)
        # 뒤로 말린 뿔
        horn = [(0.72, 1.45, -0.7), (1.1, 1.95, -1.0), (1.5, 2.15, -1.55), (1.78, 1.9, -2.05), (1.74, 1.45, -2.2), (1.5, 1.25, -2.0)]
        m.add(pipe([(side * x, y, z) for x, y, z in horn], [0.32, 0.30, 0.25, 0.19, 0.12, 0.03], 9, 4, 0.01), ash, shade=0.92)
        for k in range(1, 12):
            f = k / 12 * (len(horn) - 1)
            i = int(f)
            p = Vector(horn[i]).lerp(Vector(horn[min(i + 1, 5)]), f - i)
            m.add(lathe([(0.33 - k * 0.022, -0.025), (0.36 - k * 0.023, 0), (0.33 - k * 0.022, 0.025)], 9, wear=0), ash, (side * p.x, p.y, p.z), (-40 - k * 9, 0, -side * 40), shade=1.05)
        # 볼의 주름
        for k in range(3):
            m.add(pipe([(side * (1.16 + 0.05 * k), 0.72 - 0.42 * k, 0.05 - 0.16 * k), (side * (1.42 + 0.03 * k), 0.4 - 0.4 * k, -0.35 - 0.12 * k), (side * 1.45, -0.06 - 0.3 * k, -0.85)], [0.05, 0.12, 0.04], 7, 3), ash, shade=1.02)
        # 앞발
        m.add(worn(loft([[(side * 1.55 + w * math.cos(b), -1.1 + h * (0.5 + 0.5 * math.sin(b)), z) for b in (math.tau * k / 10 for k in range(10))] for z, w, h in ((-1.4, 0.42, 0.9), (-0.6, 0.45, 0.7), (0.05, 0.48, 0.52))], 0.0), 0.03, 3), ash)
        for k in range(3):
            m.add(pipe([(side * 1.55 + (k - 1) * 0.29, -0.86, 0.0), (side * 1.55 + (k - 1) * 0.31, -0.82, 0.34), (side * 1.55 + (k - 1) * 0.31, -1.06, 0.56)], [0.15, 0.16, 0.05], 7, 3), ash)
    # 갈기: 뒤로 누운 돌 깃
    for ring, (z, r, long, count) in enumerate(((-0.75, 1.42, 1.0, 11), (-1.25, 1.52, 1.15, 12), (-1.8, 1.36, 1.2, 11))):
        for k in range(count):
            a = math.radians(-32 + 244 * (k + 0.5 * (ring % 2)) / (count - 1))
            mane = [Vector((r * math.cos(a), r * 0.98 * math.sin(a), z)), Vector((r * 1.16 * math.cos(a + 0.06), r * 1.14 * math.sin(a + 0.06), z - long * 0.45)), Vector((r * 1.12 * math.cos(a + 0.15), r * 1.1 * math.sin(a + 0.15), z - long))]
            m.add(pipe(mane, [0.2, 0.17, 0.02], 6, 3, 0.012), ash, shade=random.uniform(0.82, 1.02))
    # 받침
    def hump(z, wide, high):
        return [(wide * math.cos(a), -1.1 + high * (0.5 + 0.5 * math.sin(a)), z) for a in (math.tau * k / 14 for k in range(14))]
    m.add(worn(loft([hump(-1.5, 1.35, 2.2), hump(-2.1, 1.45, 2.3), hump(-2.7, 1.25, 1.8), hump(-3.1, 0.8, 1.05), hump(-3.25, 0.25, 0.4)], 0.0), 0.05, 1.8), ash, shade=0.9)
    for k in range(6):
        m.add(pipe([(0, 1.05 - 0.42 * k * k / 8 - 0.1 * k, -2.2 - 0.18 * k), (0, 1.45 - 0.42 * k * k / 8 - 0.12 * k, -2.5 - 0.19 * k)], [0.17, 0.02], 6, 2), ash, shade=1.05)
    for z, wide, high in ((-2.0, 1.45, 2.3), (-2.45, 1.36, 2.05), (-2.85, 1.12, 1.55)):
        for k in range(10):
            a = math.radians(-20 + 220 * k / 9 + random.uniform(-6, 6))
            foot = Vector((wide * math.cos(a), -1.1 + high * (0.5 + 0.5 * math.sin(a)), z))
            out = Vector((math.cos(a), math.sin(a), 0))
            m.add(pipe([foot, foot + out * 0.16 + Vector((0, -0.05, -0.32)), foot + out * 0.04 + Vector((0, -0.16, -0.7))], [0.24, 0.19, 0.02], 6, 3, 0.012), ash, shade=random.uniform(0.78, 1.0))
    m.add(cube(3.0, 0.2, 3.2, 0.05), TRIM, (0, -1.1, -1.65))


# ---- 나가는 벽

def screen(m):
    """나가는 문 양옆의 벽 한 칸. 폭 4.4, 높이 11.3, 두께 0.8이고 +z와 -z가 같다. 막힌 홍예 하나에 원점은 밑의 가운데다."""
    # y로 쌓은 돌. 홍예 안은 한 겹 물러난다.
    crown = lambda x: 7.0 + math.sqrt(max(2.25 ** 2 - (abs(x) + 0.75) ** 2, 0))
    y, j = 0.0, 0
    while y < 10.6:
        tall = 0.53
        cuts = [-2.2, -1.1, 0.0, 1.1, 2.2] if j % 2 else [-2.2, -1.65, -0.55, 0.55, 1.65, 2.2]
        for a, b in zip(cuts, cuts[1:]):
            x = (a + b) / 2
            deep = 0.52 if abs(x) < 1.5 and 0.6 < y < crown(x) - 0.2 else 0.8
            m.add(cube(b - a - 0.02, tall - 0.014, deep + random.uniform(-0.03, 0.0), 0.0), OLD, (x, y, 0), shade=random.uniform(0.85, 1.06))
        y += tall
        j += 1
    for turn in (0, 180):
        for piece in stones(arch(1.5, 7.0, 7.0, 2.25, 6), 0.0, 0.34, 0.10, 0):
            m.add(piece, TRIM, (0, 0, 0.34) if turn == 0 else (0, 0, -0.34), (0, turn, 0))
        m.add(mould([(-2.2, 10.35), (2.2, 10.35)], [(0.0, 0.3), (0.05, 0.46), (0.2, 0.52), (0.3, 0.46), (0.38, 0.3)]), TRIM, tilt=(0, turn, 0))
        for side in (-1, 1):
            m.add(lathe([(0, 0), (0.24, 0), (0.24, 0.3), (0.15, 0.45), (0.13, 0.6), (0.13, 6.5), (0.18, 6.6), (0.14, 6.7), (0.26, 7.0), (0, 7.0)], 8, wear=0), TRIM, (side * 1.62, 0, 0.38 if turn == 0 else -0.38))
    for a, b in split(-2.2, 2.2, 4, 0.05):
        if random.random() < 0.75:
            m.add(worn(cube(b - a, random.uniform(0.3, 0.75), 0.76, 0.05), 0.02), OLD, ((a + b) / 2, 10.6, 0))


def portal(m):
    """나가는 문의 홍예. 안의 폭 8, 높이 7이고 위로 11.3까지 막는다. 두께는 0.8이다."""
    # 상인방 위로 돌을 쌓고 그 가운데 낮은 홍예를 새긴다.
    y, j = 7.0, 0
    while y < 11.2:
        tall = 0.52
        for a, b in split(-4.0, 4.0, 8 + j % 2, 0.02):
            m.add(cube(b - a, tall - 0.014, 0.78, 0.0), OLD if j else TRIM, ((a + b) / 2, y, 0), shade=random.uniform(0.86, 1.08))
        y += tall
        j += 1
    for turn in (0, 180):
        path = arc(0, 2.6, 6.2, 131, 49, 13)
        for piece in stones(path, 0.0, 0.62, 0.16, 0.02):
            m.add(piece, TRIM, (0, 0, 0.36) if turn == 0 else (0, 0, -0.36), (0, turn, 0))
        m.add(mould([(-4.4, 10.6), (4.4, 10.6)], [(0.0, 0.3), (0.06, 0.50), (0.24, 0.58), (0.36, 0.5), (0.44, 0.3)]), TRIM, tilt=(0, turn, 0))
        for side in (-1, 1):
            m.add(lathe([(0, 0), (0.42, 0), (0.42, 0.4), (0.3, 0.6), (0.26, 0.8), (0.26, 6.2), (0.34, 6.35), (0.27, 6.5), (0.48, 7.0), (0, 7.0)], 10, wear=0), TRIM, (side * 4.25, 0, 0.42 if turn == 0 else -0.42))


def stream_tube(m):
    """물길의 관. 셰이더가 y를 물길의 한 토막에 맞춰 휜다. 반지름 1, 높이 1이다."""
    ring, rows = 20, 10
    points = [(math.cos(math.tau * k / ring), j / rows - 0.5, math.sin(math.tau * k / ring)) for j in range(rows + 1) for k in range(ring)]
    m.add(bent(points, [(j * ring + k, (j + 1) * ring + k, (j + 1) * ring + (k + 1) % ring, j * ring + (k + 1) % ring) for j in range(rows) for k in range(ring)]), (0xFFFFFF,))


OPEN = {"wall": False, "deep": 0.9}
BUILD = [
    ("TierA", tier(22.5, 28.3), OPEN), ("TierB", tier(16.0, 22.0), OPEN), ("TierC", tier(9.0, 15.0, 2.6), OPEN), ("TierBreak", fracture, OPEN), ("TierPier", pier, OPEN),
    ("SeatStair", seats(False), OPEN), ("SeatBroken", seats(True), OPEN),
    ("BayHigh", bay((22.5, 23.5, 21.6, 22.4), 3), OPEN), ("BayTorn", bay((21.5, 15.0, 12.5, 11.0), 8), OPEN), ("BayLow", bay((11.2, 9.6, 6.2, 11.6), 14), OPEN),
    ("PropStump", stump, OPEN), ("Orchestra", orchestra, {"wall": False, "deep": 1.6}),
    ("WindRing", wind_ring, {"wall": False, "deep": 0.15}), ("WindWheel", wind_wheel, {"wall": False, "deep": 0.2}), ("StoneBeast", beast, {"wall": False, "deep": 0.6}),
    ("ScreenBay", screen, OPEN), ("ScreenPortal", portal, OPEN), ("StreamTube", stream_tube, {"glow": True, "smooth": 180}),
]

if __name__ == "__main__":
    export(BUILD)
