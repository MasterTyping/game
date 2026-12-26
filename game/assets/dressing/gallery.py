"""회랑. 극장 다음의 허공을 두른 큰 반원의 두 단과 옹벽과 바깥벽, 그 앞을 건너는 땅길의 보루와 다리, 큰 틈에 홀로 남은 탑을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/gallery.py -- \\
    game/assets/dressing/gallery.glb [미리보기.png] [만들 모형 이름 ...]

돌을 쌓는 도구는 theatre.py의 것이다.
- Gallery로 시작하는 토막은 원점이 회랑의 축에서 +x로 40m 떨어진 곳이고, 그 쪽을 가운데로 10도를 차지한다. 높이의 원점은 저마다의 윗면이고 옹벽과 바깥벽은 가운데 단의 윗면이다. 반지름은 sim/src/rooms.rs의 RINGS와 같아야 한다.
- 보루와 다리의 원점은 윗면의 가운데이고, 탑의 원점은 윗면에서 25m 밑이다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import theatre
from theatre import *

# 축에 원점을 두면 바깥벽이 66m나 떨어진다. 둥근 토막은 이만큼 당겨 짠다.
home = Vector()
round_at = theatre.at
at = theatre.at = lambda r, y, t: round_at(r, y, t) - home


def drawn(make, y=0.0):
    def run(m):
        home[:] = 40.0, y, 0.0
        make(m)
        home[:] = 0.0, 0.0, 0.0
    return run


MID, TOP = (41.0, 53.0), (53.0, 64.0)


def course(m, r, y, t, count, tall, shade=1.0, colors=OLD, wear=0.03):
    """휜 돌 한 줄"""
    for a, b in split(*t, count, 0.0):
        gap = math.degrees(0.014 / r[0])
        out = random.uniform(0.0, 0.07)
        m.add(curb((r[0] - out, r[1] + out), (y + 0.014, y + tall), (a + gap, b - gap), wear, 5), colors, shade=shade * random.uniform(0.86, 1.08))


def rail(m):
    """허공 쪽의 난간. 동자기둥 사이가 트여 있고 갓돌이 군데군데 떨어져 나갔다."""
    lost = random.choice((-2.4, 0.6, 3.0))
    m.add(curb((41.0, 41.4), (-0.02, 0.16), (-HALF, HALF)), TRIM)
    for k in range(10):
        t = -HALF + 0.5 + k
        if abs(t - lost) > 0.6:
            m.add(lathe([(0.09, 0.14), (0.16, 0.2), (0.17, 0.32), (0.08, 0.5), (0.11, 0.58), (0.13, 0.66)], 6, wear=0), TRIM, tuple(at(41.2, 0, t)))
    for a, b in ((-HALF, lost - 0.9), (lost + 0.9, HALF)):
        m.add(curb((40.96, 41.44), (0.64, 0.8), (a, b), 0.012), TRIM, shade=1.1)
    for t in (-HALF, HALF):
        m.add(curb((40.94, 41.5), (-0.02, 0.98), (t - 0.36, t + 0.36), 0.01), TRIM, shade=1.05)


def mid(m):
    tier(*MID, 3.4)(m)
    rail(m)


def under(m):
    """가운데 단을 떠받친 홍예. 양 끝의 기둥은 이웃과 반씩 나눠 가진다."""
    low, spring, rise, wide = -30.0, -8.4, 5.4, 3.55
    crown = lambda t: spring + rise * math.sqrt(max(1 - (t / wide) ** 2, 0)) ** 0.9
    y = -1.4
    while y > low:
        tall = 0.78 if y > -14 else 1.15
        for side in (-1, 1):
            edge = wide if y - tall / 2 < spring else wide * math.sqrt(max(1 - ((y - tall / 2 - spring) / rise) ** 2, 0)) if y - tall / 2 < spring + rise else 0.0
            t = sorted((side * edge, side * HALF))
            # 물길의 높이까지 성한 돌을 쌓고 그 밑은 어둠에 묻힌다.
            course(m, (43.4, 45.0), y - tall, t, max(1, round((HALF - edge) * 0.55)), tall, 1.0 + min(0.0, (y + 8) * 0.012))
        y -= tall
    path = [(wide * s, crown(wide * s)) for s in (-1.0, -0.94, -0.78, -0.52, -0.18, 0.18, 0.52, 0.78, 0.94, 1.0)]
    for (a, p), (b, q) in zip(path, path[1:]):
        grow = lambda t, y: (t * 1.14, spring + (y - spring) * 1.13 + 0.1)
        points = [at(r, y, t) for r in (43.14, 45.2) for t, y in ((a, p), (b, q), grow(b, q), grow(a, p))]
        m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.92, 1.12))
    m.add(sweep([(44.0, spring - 0.1), (43.16, spring - 0.1), (43.0, spring - 0.34), (43.2, spring - 0.6), (44.0, spring - 0.6)], (-HALF, -wide), 1), TRIM)
    m.add(sweep([(44.0, spring - 0.1), (43.16, spring - 0.1), (43.0, spring - 0.34), (43.2, spring - 0.6), (44.0, spring - 0.6)], (wide, HALF), 1), TRIM)
    # 기둥 앞의 버팀벽. 위로 갈수록 물러난다.
    for side in (-1, 1):
        t = sorted((side * (HALF - 0.62), side * HALF))
        for low_, high, out in ((-30.0, -16.5, 1.7), (-16.5, -9.6, 1.05), (-9.6, -3.0, 0.5)):
            y = high
            while y > low_ + 0.1:
                course(m, (43.4 - out, 43.6), y - 1.1, t, 1, 1.1, 1.02 + min(0.0, (y + 8) * 0.012))
                y -= 1.1
            m.add(curb((43.3 - out, 43.7), (high - 0.02, high + 0.22), t, 0.02), TRIM)


def retaining(torn):
    """두 단 사이의 옹벽. 막힌 홍예 둘이 한 칸이고 안에 성인의 자리가 비어 있다."""
    high = 10.8

    def make(m):
        top = lambda t: (1.9 + 0.7 * noise.noise(Vector((t * 0.55, 3.1, 0)))) if torn else high
        spring, wide = 5.6, 1.75
        crown = lambda t: spring + 2.5 * math.sqrt(max(1 - ((abs(t) - 2.5) / wide) ** 2, 0))
        niche = lambda t, y: abs(abs(t) - 2.5) < wide and 1.0 < y < crown(t)
        y, j = -1.2, 0
        while y < high - 0.1:
            tall = 0.6
            cuts = split(-HALF, HALF, 7 + j % 2, 0.0)
            for a, b in cuts:
                t = (a + b) / 2
                if y + tall * 0.5 < top(t) and not niche(t, y + tall / 2):
                    course(m, (53.1, 54.6), y, (a, b), 1, tall, colors=TRIM if j % 7 == 0 else OLD)
            y += tall
            j += 1
        for s, e in split(-HALF, HALF, 3, 0.0):
            m.add(curb((54.4, 55.0), (-1.2, top((s + e) / 2) - 0.2), (s, e), 0.0), DARK if not torn else OLD, shade=0.8)
        if torn:
            for k in range(5):
                t = random.uniform(-4.5, 4.5)
                m.add(rock(random.uniform(0.5, 1.1), 0.5, random.uniform(0.5, 1.0), 1, 9), OLD, at(random.uniform(53.4, 54.6), top(t) - 0.3, t), (0, random.uniform(0, 360), 0))
            return
        for side in (-1, 1):
            path = [(side * 2.5 + wide * s, spring + 2.5 * math.sqrt(max(1 - s * s, 0))) for s in (-1, -0.92, -0.7, -0.38, 0, 0.38, 0.7, 0.92, 1)]
            for (a, p), (b, q) in zip(path, path[1:]):
                grow = lambda t, y: (side * 2.5 + (t - side * 2.5) * 1.2, spring + (y - spring) * 1.18 + 0.05)
                points = [at(r, y, t) for r in (52.92, 53.6) for t, y in ((a, p), (b, q), grow(b, q), grow(a, p))]
                m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.94, 1.12))
            m.add(curb((53.0, 54.4), (0.7, 1.05), (side * 2.5 - wide - 0.15, side * 2.5 + wide + 0.15), 0.02), TRIM)
        for t in (-HALF, 0.0, HALF):
            post(m, 52.98, t, 0.0, 9.4, 0.26)
        m.add(sweep([(54.0, 9.4), (52.9, 9.4), (52.6, 9.75), (52.6, 10.0), (52.95, 10.3), (54.0, 10.3)], n=2), TRIM)
        count = 14
        for k in range(count):
            t = -HALF + 2 * HALF * (k + 0.5) / count
            m.add(curb((52.5, 53.4), (10.3, 10.75), (t - 0.17, t + 0.17), 0.01), TRIM)
    return make


def outer(tops, seed):
    """허공과 하늘을 가르는 바깥벽의 한 칸. 큰 창이 두 층으로 뚫려 달빛이 든다. tops는 남은 높이다."""
    storeys = ((-6.0, 6.0, 3.0), (13.0, 21.0, 2.7), (27.0, 32.0, 2.2))

    def make(m):
        random.seed(seed)

        def top(t):
            x = (t + HALF) / (2 * HALF) * (len(tops) - 1)
            k = min(int(x), len(tops) - 2)
            return tops[k] + (tops[k + 1] - tops[k]) * (x - k) + noise.noise(Vector((t * 0.8, seed, 0))) * 1.8

        crown = lambda t, spring, w: spring + 1.7 * math.sqrt(max((1.5 * w) ** 2 - (abs(t) + 0.5 * w) ** 2, 0))
        hole = lambda t, y: any(abs(t) < w and foot < y < crown(t, spring, w) for foot, spring, w in storeys)
        y, j = -19.0, 0
        while y < max(tops) + 1.0:
            tall = 1.05
            for a, b in split(-HALF, HALF, 6 + j % 2, 0.0):
                t = (a + b) / 2
                if y + tall / 2 < top(t) and not hole(t, y + tall / 2):
                    course(m, (64.9, 66.2), y, (a, b), 1, tall)
            y += tall
            j += 1
        for foot, spring, w in storeys:
            path = [w * k / 4 for k in range(-4, 5)]
            for a, b in zip(path, path[1:]):
                p, q = crown(a, spring, w), crown(b, spring, w)
                if max(p, q) + 1.0 < min(top(a), top(b)):
                    n = Vector((-(q - p), (b - a) * 1.14)).normalized() * 0.9
                    shift = lambda t, y: (t + n.x / 1.14, y + n.y)
                    points = [at(r, y, t) for r in (64.7, 66.4) for t, y in ((a, p), (b, q), shift(b, q), shift(a, p))]
                    m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.9, 1.1))
            # 창을 가르는 부러진 문설주
            if foot + 3 < top(0):
                end = min(spring + 1.0, top(0) - 0.6) - random.choice((0, 0, 3.4))
                post(m, 65.4, 0, foot, end, 0.2)
            for side in (-1, 1):
                if spring < top(side * w) - 0.6:
                    post(m, 64.8, side * (w + 0.2), foot, spring + 0.2, 0.22)
        for y in (10.8, 24.8):
            for s, e in split(-HALF, HALF, 2, 0.03):
                if y + 0.8 < min(top(s), top(e)):
                    m.add(sweep([(65.4, y), (64.5, y), (64.25, y + 0.25), (64.25, y + 0.5), (64.6, y + 0.8), (65.4, y + 0.9)], (s, e), 1), TRIM)
        for side in (-1, 1):
            end = top(side * HALF) - 0.5
            if end > -10:
                post(m, 64.6, side * HALF, -19.0, end, 0.42)
        for k in range(5):
            t = random.uniform(-4.4, 4.4)
            m.add(rock(random.uniform(0.6, 1.3), 0.7, random.uniform(0.5, 1.0), 1, 9), OLD, at(65.5, top(t) - 0.5, t))
    return make


def shelf(m):
    """두 길의 높은 턱. 4도 너비로 축에 놓고, 원점의 높이는 단의 윗면이다. 앞면에 부조의 난간이 둘러 있다."""
    r, t = (49.8, 53.0), (-2.0, 2.0)
    for j in range(8):
        course(m, (r[0] + 0.1, r[1] - 0.05), j * 0.6, (t[0] + 0.08, t[1] - 0.08), 3 + j % 2, 0.6)
    m.add(curb((r[0], r[1]), (4.8, 5.0), t, 0.012), TRIM, shade=1.1)
    m.add(curb((r[0] - 0.12, r[1]), (4.52, 4.8), (t[0] - 0.12, t[1] + 0.12), 0.01), TRIM)
    m.add(curb((r[0] - 0.1, r[1]), (-0.02, 0.4), (t[0] - 0.1, t[1] + 0.1), 0.01), TRIM)


# ---- 허공을 건너는 땅길

def paving(m, w, d, step=1.7, keep=lambda x, z: True):
    """w x d의 닳은 판석. 원점은 가운데의 윗면이다."""
    rows = max(1, round(d / step))
    for j in range(rows):
        z = -d / 2 + d * (j + 0.5) / rows
        for a, b in split(-w / 2, w / 2, max(1, round(w / step / 1.25)) , 0.0):
            if keep((a + b) / 2, z):
                m.add(cube(b - a - 0.03, 0.24, d / rows - 0.03, 0.02), TRIM if random.random() < 0.25 else BRICK, ((a + b) / 2, -0.24 - random.uniform(0, 0.02), z), (random.uniform(-0.25, 0.25), 0, random.uniform(-0.25, 0.25)), shade=random.uniform(0.8, 1.12))


def span(long, wide):
    """다리의 한 칸. x로 long만큼 뻗고 양 끝에 기둥을 반씩 둔다. 옆에서 보이는 두 면에 홍예가 뚫려 있다."""
    def make(m):
        half, spring, rise, open_ = wide / 2, -8.6, 6.0, long / 2 - 1.35
        m.add(cube(long, 1.5, wide - 0.5, 0), OLD, (0, -1.75, 0), shade=0.5)
        paving(m, long, wide - 0.9)
        crown = lambda x: spring + rise * math.sqrt(max(1 - (x / open_) ** 2, 0))
        for side in (-1, 1):
            face = side * (half - 0.35)
            y, j = -1.0, 0
            while y > -26:
                tall = 0.72 if y > -12 else 1.2
                middle = y - tall / 2
                edge = open_ if middle < spring else open_ * math.sqrt(max(1 - ((middle - spring) / rise) ** 2, 0)) if middle < spring + rise else 0.0
                parts = [(-long / 2, long / 2)] if edge < 0.2 else [(-long / 2, -edge), (edge, long / 2)]
                for a, b in parts:
                    for s, e in split(a, b, max(1, round((b - a) / 1.5) + (j % 2 if b - a > 2 else 0)), 0.0):
                        out = random.uniform(0, 0.08)
                        m.add(worn(cube(e - s - 0.03, tall - 0.02, 0.9 + out, 0.03), 0.02, 2), OLD, ((s + e) / 2, y - tall, face + side * out / 2), shade=random.uniform(0.84, 1.08) + min(0.0, (y + 8) * 0.012))
                y -= tall
                j += 1
            path = [(open_ * s, crown(open_ * s)) for s in (-1, -0.95, -0.8, -0.56, -0.2, 0.2, 0.56, 0.8, 0.95, 1)]
            for (a, p), (b, q) in zip(path, path[1:]):
                grow = lambda x, y: (x * 1.12, spring + (y - spring) * 1.1 + 0.08)
                points = [(x, y, face + side * z) for z in (-0.5, 0.62) for x, y in ((a, p), (b, q), grow(b, q), grow(a, p))]
                m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.92, 1.12))
            # 돌림띠와 난간. 난간은 딛는 규칙과 같은 자리다.
            m.add(mould([(-long / 2, -0.5), (long / 2, -0.5)], [(0.0, 0.0), (0.0, 0.36), (0.16, 0.5), (0.32, 0.46), (0.5, 0.2), (0.5, 0.0)]), TRIM, (0, 0, side * (half - 0.05)), (0, 0 if side > 0 else 180, 0))
            rail_z = side * (half - 0.2)
            m.add(cube(long, 0.14, 0.44, 0.02), TRIM, (0, 0.0, rail_z))
            lost = random.uniform(-long / 3, long / 3)
            count = round(long / 0.72)
            for k in range(count):
                x = -long / 2 + long * (k + 0.5) / count
                if abs(x - lost) > 0.9:
                    m.add(lathe([(0.09, 0.12), (0.15, 0.2), (0.16, 0.32), (0.08, 0.48), (0.1, 0.56), (0.12, 0.66)], 6, wear=0), TRIM, (x, 0, rail_z))
            for a, b in ((-long / 2, lost - 1.0), (lost + 1.0, long / 2)):
                m.add(worn(cube(b - a, 0.16, 0.46, 0.03), 0.012, 2), TRIM, ((a + b) / 2, 0.64, rail_z), shade=1.1)
            for x in (-long / 2, long / 2):
                m.add(cube(0.5, 0.96, 0.52, 0.04), TRIM, (x, 0, rail_z), shade=1.05)
            # 기둥 앞의 뱃머리 모양 물가름돌
            for x in (-long / 2, long / 2):
                for low, high, w, d in ((-26, -13.5, 2.6, 1.3), (-13.5, -9.2, 2.1, 0.9)):
                    shape = [(-w / 2, 0), (0, d * side), (w / 2, 0)]
                    points = [(x + px, y, side * (half - 0.1) + pz) for y in (low, high) for px, pz in shape] + [(x, high + 1.2, side * (half - 0.1))]
                    m.add(solid(points, [(0, 1, 2), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5), (3, 4, 6), (4, 5, 6), (5, 3, 6)]), OLD, shade=0.92)
        # 홍예 속의 어두운 둥근 천장
        lid = [(open_ * s * 1.02, crown(open_ * s) + 0.05) for s in (-1, -0.9, -0.7, -0.35, 0, 0.35, 0.7, 0.9, 1)]
        for (a, p), (b, q) in zip(lid, lid[1:]):
            points = [(x, y, z) for z in (-half + 0.6, half - 0.6) for x, y in ((a, p), (b, q), (b, q + 0.4), (a, p + 0.4))]
            m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), OLD, shade=0.6)
        for x in (-1, 1):
            m.add(cube(1.3, 24.5, wide - 1.4, 0), OLD, (x * (long / 2 - 0.65), -26, 0), shade=0.62)
    return make


def bastion(m):
    """허공에 솟은 둥근 보루. 반지름 10.5이고 까치발이 두른 턱 밑으로 몸통이 좁아진다."""
    r = 10.5
    m.add(lathe([(0, -1.4), (r - 0.5, -1.4), (r - 0.5, -0.1), (0, -0.1)], 40, wear=0), OLD, shade=0.45)
    for a, b in ((0.0, 1.5), (1.5, 3.2), (3.2, 5.0), (5.0, 6.9), (6.9, 8.8), (8.8, 10.0)):
        count = max(5, round(math.tau * b / 2.1))
        for k in range(count):
            t = 360 * k / count + a * 7
            gap = math.degrees(0.016 / max(b, 1.0))
            sunk = random.uniform(-0.022, 0.0)
            m.add(curb((a + 0.015, b - 0.015), (-0.22, sunk), (t + gap, t + 360 / count - gap), 0.004, 12), TRIM if a in (1.5, 6.9) else BRICK, shade=random.uniform(0.8, 1.12))
    count = 26
    for k in range(count):
        t = 360 * k / count
        m.add(curb((r - 0.52, r + 0.12), (-0.34, random.uniform(-0.02, 0.0)), (t + 0.15, t + 360 / count - 0.15), 0.012, 7), TRIM, shade=random.uniform(0.92, 1.12))
    ring = lambda section: m.add(loft([[tuple(at(a, b, t * 10)) for a, b in section] for t in range(37)], caps=False), TRIM)
    ring([(r - 0.6, -0.34), (r + 0.02, -0.34), (r - 0.06, -0.62), (r - 0.3, -0.72), (r - 0.6, -0.72), (r - 0.6, -0.34)])
    for k in range(40):
        t = 9 * k
        for j in range(3):
            m.add(curb((r - 1.6, r - 0.08 - 0.42 * j), (-1.2 - 0.5 * j, -0.72 - 0.5 * j), (t - 1.5, t + 1.5), 0.0, 9), TRIM, shade=1.05 - 0.08 * j)
    y, j = -1.5, 0
    while y > -30:
        tall = 0.8 if y > -14 else 1.3
        out = 9.0 + max(0.0, (-y - 12) * 0.07)
        count = 24
        for k in range(count):
            t = 360 * (k + 0.5 * (j % 2)) / count
            slit = k % 6 == 1 and -10.5 < y < -6.0
            if not slit:
                m.add(curb((out - 0.7, out + random.uniform(0, 0.09)), (y - tall + 0.018, y), (t + 0.08, t + 360 / count - 0.08), 0.025, 8), OLD if j % 8 != 5 else TRIM, shade=random.uniform(0.84, 1.08) + min(0.0, (y + 8) * 0.012))
        y -= tall
        j += 1
    m.add(lathe([(0, -30), (8.4, -30), (8.4, -1.5), (0, -1.5)], 24, wear=0), DARK)
    ring([(8.4, -13.0), (9.35, -13.0), (9.55, -13.25), (9.35, -13.6), (8.4, -13.6), (8.4, -13.0)])


def lone_tower(m):
    """큰 틈에 홀로 남은 네모난 탑. 원점은 부서진 윗면에서 25m 밑이고 폭은 4.4다."""
    y, j = 25.0, 0
    while y > -25:
        tall = 0.8 if y > -1 else 1.6
        w = 2.2 + max(0.0, (-y + 1) * 0.03)
        slit = 14 < y < 18 or 4 < y < 8.5
        for turn in range(4):
            for a, b in split(-w, w, 3 + j % 2, 0.0):
                if slit and abs((a + b) / 2) < 0.8 or j < 2 and random.random() < 0.4:
                    continue
                m.add(worn(cube(b - a - 0.03, tall - 0.02, 0.8 + random.uniform(0, 0.08), 0), 0.03, 2.2), OLD if j % 9 else TRIM, tuple(Matrix.Rotation(math.radians(90 * turn), 3, "Y") @ Vector(((a + b) / 2, y - tall, w - 0.4))), (0, 90 * turn, 0), shade=random.uniform(0.84, 1.1))
        y -= tall
        j += 1
    m.add(cube(3.2, 50, 3.2, 0), DARK, (0, -25.5, 0))
    for turn in range(4):
        c = Matrix.Rotation(math.radians(90 * turn + 45), 3, "Y") @ Vector((0, 0, 2.95))
        m.add(lathe([(0, -25), (0.44, -25), (0.44, -2), (0.62, -1.6), (0.34, -1.2), (0.34, 19.8), (0.52, 20.2), (0, 21.0 - turn * 0.3)], 8, wear=0.01), TRIM, tuple(c))
        # 한때 단으로 이어지던 홍예의 밑동
        for k in range(3):
            m.add(cube(1.5, 0.6, 0.7, 0.05), TRIM, tuple(Matrix.Rotation(math.radians(90 * turn), 3, "Y") @ Vector((0, 20.0 + 0.66 * k, 2.2 + 0.16 * k * k))), (-9 * k, 90 * turn, 0))
        m.add(cube(4.9, 0.4, 0.5, 0.06), TRIM, tuple(Matrix.Rotation(math.radians(90 * turn), 3, "Y") @ Vector((0, 11.4, 2.2))), (0, 90 * turn, 0))


BUILD = [
    ("GalleryMid", drawn(mid), OPEN), ("GalleryTop", drawn(tier(*TOP, 2.6)), OPEN), ("GalleryArch", drawn(under), OPEN),
    ("GalleryWall", drawn(retaining(False)), OPEN), ("GalleryTorn", drawn(retaining(True)), OPEN),
    ("GalleryHigh", drawn(outer((40, 43, 40, 42), 5), 12.0), OPEN), ("GalleryBroken", drawn(outer((41, 35, 27, 22), 9), 12.0), OPEN), ("GalleryLow", drawn(outer((24, 17, 13, 20), 21), 12.0), OPEN),
    ("GalleryShelf", drawn(shelf), OPEN), ("Causeway", span(10.0, 16.0), OPEN), ("Viaduct", span(10.5, 10.0), OPEN),
    ("Bastion", bastion, OPEN), ("LoneTower", lone_tower, OPEN),
]

if __name__ == "__main__":
    export(BUILD)
