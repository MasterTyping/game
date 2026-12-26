"""공의 뜰. 허공으로 불거진 두 둥근 바닥과 북쪽의 반원 벽감, 부서진 홍예 벽, 서쪽의 둑과 무너진 둥근 탑, 발판을 가둔 쇠우리를 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/balls.py -- \\
    game/assets/dressing/balls.glb [미리보기.png] [만들 모형 이름 ...]

- 원점은 모두 방의 (138, 0, 0)이다. 둥근 바닥과 탑의 자리는 sim/src/rooms.rs의 COURT, TURRET, 둑과 우리의 자리는 같은 파일의 fields와 같아야 한다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from gallery import *

HOME = 138.0
DISCS = ((131.4 - HOME, 0.0, 8.6), (147.6 - HOME, 1.0, 7.0), (133.5 - HOME, -8.0, 6.4))
TURRET = (123.3 - HOME, -8.4, 4.2)
IRON = (0x3E4148, 0x4A4440, 0x54483C)
LOWEST = -26.0


def inside(x, z, disc, pad=0.0):
    return math.hypot(x - disc[0], z - disc[1]) < disc[2] - pad


def floor(m):
    """둥근 바닥은 고리로, 그 사이는 고르지 않은 줄로 깐 판석. 군데군데 빠졌다."""
    lost = lambda x, z: noise.noise(Vector((x * 0.21, z * 0.21, 4.0))) > 0.42
    for n, (cx, cz, r) in enumerate(DISCS):
        m.add(lathe([(0, -1.4), (r - 0.4, -1.4), (r - 0.4, -0.12), (0, -0.12)], 36, wear=0), OLD, (cx, -0.012 * n, cz), shade=0.5)
        edge, b, k = r, r, 0
        while b > 0.6:
            a = max(0.0, b - (0.62 if k == 0 else random.uniform(1.15, 1.6)))
            count = max(5, round(math.tau * b / (1.5 if k == 0 else 1.9)))
            for i in range(count):
                t = 360 * (i + 0.37 * k) / count
                x, z = cx + (a + b) / 2 * math.cos(math.radians(t + 180 / count)), cz - (a + b) / 2 * math.sin(math.radians(t + 180 / count))
                # 앞의 고리가 먼저다.
                if any(inside(x, z, d) for d in DISCS[:n]) or k and lost(x, z):
                    continue
                gap = math.degrees(0.016 / max(b, 1.0))
                m.add(curb((a + 0.015, b - (random.uniform(0, 0.16) if k == 0 else 0.015)), (-0.3, random.uniform(-0.025, 0.0)), (t + gap, t + 360 / count - gap), 0.006, 9), TRIM if k in (0, 3) else BRICK, (cx, 0, cz), shade=random.uniform(0.76, 1.1))
            b, k = a, k + 1
    m.add(cube(27.0, 1.2, 12.3, 0), OLD, (138.5 - HOME, -1.38, -1.8), shade=0.5)
    z = -8.0
    while z < 8.0:
        deep = min(random.uniform(1.1, 1.6), 8.0 - z)
        for a, b in split(-13.0, 14.0, 15, 0.03):
            x, mid = (a + b) / 2, z + deep / 2
            cage = -1.2 < x < 5.4
            if mid > (8.0 if cage else 4.5) or any(inside(x, mid, d, -0.2) for d in DISCS) or lost(x, mid):
                continue
            m.add(cube(b - a, 0.26, deep - 0.03, 0.025), TRIM if random.random() < 0.2 else BRICK, (x, -0.26 - random.uniform(0, 0.025), mid), (random.uniform(-0.4, 0.4), 0, random.uniform(-0.4, 0.4)), shade=random.uniform(0.76, 1.1))
        z += deep


def drum(m, x, z, r, spans, top=-0.3, low=LOWEST):
    """둥근 바닥을 받친 몸통. 까치발 밑으로 좁아졌다가 발치에서 다시 퍼진다. spans는 돌을 쌓을 각들이다."""
    for from_, to in spans:
        for k in range(round((to - from_) / 11)):
            t = from_ + 11 * (k + 0.5)
            for j in range(3):
                m.add(curb((r - 1.7, r - 0.12 - 0.44 * j), (top - 0.95 - 0.5 * j, top - 0.45 - 0.5 * j), (t - 2.1, t + 2.1), 0.02, 9), TRIM, (x, 0, z), shade=1.02 - 0.08 * j)
        m.add(sweep([(r - 0.6, top), (r + 0.03, top), (r - 0.06, top - 0.3), (r - 0.35, top - 0.46), (r - 0.6, top - 0.46)], (from_, to), round((to - from_) / 9)), TRIM, (x, 0, z))
        y, j = top - 0.5, 0
        while y > low:
            tall = 0.8 if y > -14 else 1.3
            out = r - 1.35 + max(0.0, (-y - 12) * 0.07)
            for a, b in split(from_, to, max(2, round(math.radians(to - from_) * out / 1.75) + j % 2), 0.1):
                if noise.noise(Vector((a * 0.06 + x, y * 0.3, 2.0))) < 0.5:
                    m.add(curb((out - 0.7, out + random.uniform(0, 0.12)), (y - tall + 0.02, y), (a, b), 0.03, 9), OLD if j % 8 != 5 else TRIM, (x, 0, z), shade=random.uniform(0.8, 1.06) + min(0.0, (y + 8) * 0.012))
            y -= tall
            j += 1
    m.add(lathe([(0, low), (r - 2.0, low), (r - 2.0, top - 0.6), (0, top - 0.6)], 24, wear=0), DARK, (x, 0, z))


def parapet(m, disc, spans):
    """허공 쪽의 낮은 턱. 딛는 규칙과 같은 자리이고 갓돌이 떨어져 나가 들쭉날쭉하다."""
    x, z, r = disc
    for from_, to in spans:
        for a, b in split(from_, to, round(math.radians(to - from_) * r / 1.2), 0.25):
            high = random.choice((0.62, 0.74, 0.8, 0.86, 1.1))
            m.add(curb((r - 0.42, r + 0.02), (-0.05, high), (a, b), 0.03, 9), OLD, (x, 0, z), shade=random.uniform(0.8, 1.05))
            if 0.7 < high < 1.0:
                m.add(curb((r - 0.5, r + 0.1), (high, high + 0.16), (a, b), 0.02, 9), TRIM, (x, 0, z), shade=1.05)


def low_wall(m, x0, z0, x1, z1):
    long, turn = math.hypot(x1 - x0, z1 - z0), math.degrees(math.atan2(z0 - z1, x1 - x0))
    for a, b in split(0, long, max(1, round(long / 1.2)), 0.04):
        k = (a + b) / 2 / long
        high = random.choice((0.6, 0.76, 0.82, 0.9))
        m.add(worn(cube(b - a, high, 0.44, 0.05), 0.03, 2), OLD, (x0 + (x1 - x0) * k, -0.03, z0 + (z1 - z0) * k), (0, turn, 0), shade=random.uniform(0.8, 1.05))
        if high < 0.9:
            m.add(cube(b - a, 0.14, 0.56, 0.03), TRIM, (x0 + (x1 - x0) * k, high - 0.03, z0 + (z1 - z0) * k), (0, turn, random.uniform(-1.5, 1.5)))


WINDOWS = ((36.0, 13.5), (90.0, 13.5), (144.0, 13.5))


def exedra(m):
    """반원 벽감을 두른 부서진 벽. 뾰족한 창 셋 너머로 회랑이 보인다. 서쪽이 높고 동쪽으로 무너져 내린다."""
    x, z, r = DISCS[2]
    deep = (r - 0.5, r + 0.5)
    arc = lambda half: math.radians(half) * r
    crown = lambda d, half: 4.4 + math.sqrt(max((arc(half) * 2) ** 2 - (abs(d) + arc(half)) ** 2, 0.0))
    top = lambda t: 5.4 + 3.6 * min(1.0, max(0.0, (t - 20) / 130)) + 1.5 * noise.noise(Vector((t * 0.05, 2.0, 7.0)))
    def hole(t, y):
        return any(abs(t - c) < half + 1.5 and y > 1.5 and y < crown(math.radians(t - c) * r * 0.9, half) + 0.1 for c, half in WINDOWS)
    y, j = 0.0, 0
    while y < 11.0:
        for a, b in split(-2.0, 182.0, 17 + j % 2, 0.15):
            t = (a + b) / 2
            if y + 0.3 < max(4.3 if not hole(t, y + 0.3) else 0, top(t)) and not hole(t, y + 0.3):
                m.add(curb((deep[0] - random.uniform(0, 0.06), deep[1] + random.uniform(0, 0.08)), (y + 0.012, y + 0.6), (a, b), 0.02, 6), TRIM if j in (0, 2) else OLD, (x, 0, z), shade=random.uniform(0.74, 1.04))
        y += 0.6
        j += 1
    for c, half in WINDOWS:
        w = arc(half)
        path = [(-w, 1.7), (-w, 4.4)] + [(w * k / 5, crown(w * k / 5, half)) for k in range(-4, 5)] + [(w, 4.4), (w, 1.7)]
        for (a, p), (b, q) in zip(path, path[1:]):
            way = Vector((b - a, q - p)).normalized()
            out = Vector((-way.y, way.x)) * 0.38
            corners = [(a, p), (b, q), (b + out.x, q + out.y), (a + out.x, p + out.y)]
            points = [at(rr, yy, c - math.degrees(s / r)) for rr in (deep[0] - 0.16, deep[1] + 0.12) for s, yy in corners]
            if (p + q) / 2 < top(c) + 0.6:
                m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)], 0.03, 1), TRIM, (x, 0, z), shade=random.uniform(0.9, 1.12))
        m.add(curb((deep[0] - 0.25, deep[1] + 0.2), (1.45, 1.75), (c - half - 3, c + half + 3), 0.03, 6), TRIM, (x, 0, z), shade=1.0)
        # 부러진 문설주
        foot, end = at(r, 1.7, c), random.uniform(1.0, 2.6)
        m.add(lathe([(0.13, 0), (0.11, 0.2), (0.11, end), (0.0, end + 0.15)], 7, wear=0.02), TRIM, (x + foot.x, foot.y, z + foot.z))
    # 창 사이의 벽기둥과 갈빗대의 밑동
    for t in (8, 63, 117, 172):
        foot, end = at(deep[0] - 0.12, 0, t), min(top(t) - 0.4, 6.2)
        m.add(lathe([(0, 0), (0.42, 0), (0.42, 0.35), (0.24, 0.55), (0.22, end - 0.6), (0.36, end - 0.35), (0.44, end), (0, end)], 9, wear=0.015), TRIM, (x + foot.x, 0, z + foot.z))
        if end > 5.5:
            for k in range(2):
                p = at(deep[0] - 0.35 - 0.45 * k, end + 0.42 * k, t)
                m.add(worn(cube(0.5, 0.55, 0.7, 0.06), 0.03, 2), TRIM, (x + p.x, p.y, z + p.z), (0, t, 24 + 14 * k))
    for _ in range(9):
        p, w = at(random.uniform(4.6, 5.7), 0, random.uniform(5, 175)), random.uniform(0.25, 0.6)
        m.add(rock(w, w * 0.6, w, 1, 9, 0.08, 0.1), OLD, (x + p.x, 0, z + p.z), (0, random.uniform(0, 360), 0))


def fragment(m):
    """북쪽 가장자리에 홀로 남은 두 칸의 홍예"""
    for n, x0 in enumerate((143.4 - HOME, 147.6 - HOME)):
        half = 1.72
        for x in (x0 - 2.1, x0 + 2.1):
            y = -0.1
            while y < 2.6:
                m.add(worn(cube(0.72, 0.5, 0.8, 0.06), 0.03, 2), OLD, (x, y, -8.5), (0, random.uniform(-3, 3), 0), shade=random.uniform(0.8, 1.05))
                y += 0.52
            m.add(cube(0.95, 0.26, 1.0, 0.05), TRIM, (x, y - 0.02, -8.5))
        for k in range(-5, 5):
            if n == 1 and k > 0:
                continue
            s = lambda i: (half * i / 5, 2.75 + math.sqrt(max((half * 2) ** 2 - (abs(half * i / 5) + half) ** 2, 0.0)) * 0.62)
            (ax, ay), (bx, by) = s(k), s(k + 1)
            m.add(worn(cube(math.hypot(bx - ax, by - ay) + 0.05, 0.55, 0.7, 0.05), 0.02, 2), TRIM, (x0 + (ax + bx) / 2, (ay + by) / 2, -8.5), (0, 0, math.degrees(math.atan2(by - ay, bx - ax))), shade=random.uniform(0.85, 1.1))


def bank(m):
    """서쪽의 둑. 두 면이 밑으로 갈수록 퍼지고, 위에는 문을 물던 벽이 부러져 남았다."""
    west, east = 122.0 - HOME, 125.0 - HOME
    y, j = 4.0, 0
    while y > LOWEST:
        tall = 0.66 if y > -6 else 1.1
        slope = 0.0 if y > 0 else min(0.9, -y * 0.05)
        for side, x in ((-1, west), (1, east)):
            for a, b in split(-12.0, 8.0, 13 + j % 2, 0.03):
                if y < -13 and side > 0:
                    continue
                m.add(cube(0.9, tall - 0.025, b - a, 0.05 if y > -6 else 0), TRIM if j in (0, 6) else OLD, (x - side * 0.42 + side * (slope + random.uniform(-0.08, 0.05)), y - tall, (a + b) / 2), (0, random.uniform(-1.5, 1.5), 0), shade=random.uniform(0.7, 1.04) + min(0.0, (y + 8) * 0.012))
        for a, b in split(west - slope + 0.4, east + slope - 0.4, 2 + j % 2, 0.03):
            m.add(cube(b - a, tall - 0.025, 0.9, 0.05 if y > -6 else 0), TRIM if j in (0, 6) else OLD, ((a + b) / 2, y - tall, 7.58 + random.uniform(-0.05, 0.05) + slope * 0.3), shade=random.uniform(0.72, 1.04) + min(0.0, (y + 8) * 0.012))
        y -= tall
        j += 1
    for a, b in split(-12.0, 8.0, 14, 0.04):
        for s, e in split(west, east, 2, 0.04):
            m.add(worn(cube(e - s, 0.24, b - a, 0.05), 0.02, 2), TRIM if random.random() < 0.3 else BRICK, ((s + e) / 2, 3.79 - random.uniform(0, 0.03), (a + b) / 2), (random.uniform(-0.6, 0.6), 0, random.uniform(-0.6, 0.6)), shade=random.uniform(0.78, 1.08))
    # 문의 남쪽을 물던 벽. 남쪽으로 톱니처럼 낮아진다.
    for j in range(5):
        for a, b in split(3.2, 8.0, 4 + j % 2, 0.03):
            if j * 0.55 < 2.7 - 0.28 * ((a + b) / 2 - 3.2) + 0.5 * noise.noise(Vector((a * 0.7, 1.0, 3.0))):
                m.add(worn(cube(1.0, 0.54, b - a, 0.05), 0.03, 2), TRIM if j == 0 else OLD, (123.5 - HOME, 4.0 + 0.55 * j, (a + b) / 2), (0, random.uniform(-2, 2), 0), shade=random.uniform(0.78, 1.04))
    for z in (-3.9, 5.6):
        # 동쪽 면에 붙은 반쯤 무너진 버팀기둥
        y = 0.0
        while y < 3.0:
            m.add(worn(lathe([(0, 0), (0.72 - y * 0.08, 0), (0.7 - y * 0.08, 0.6), (0, 0.6)], 9, wear=0), 0.03, 2), OLD, (east + 0.05, y, z), (0, y * 40, 0), shade=random.uniform(0.8, 1.04))
            y += 0.62


def turret(m):
    """무너진 둥근 탑. 북서쪽 어깨만 높이 남았고 속은 비어 어둡다."""
    x, z, r = TURRET
    top = lambda t: 8.9 + 2.0 * max(0.0, math.cos(math.radians(t - 130))) + 1.3 * noise.noise(Vector((t * 0.04, 3.0, 1.0)))
    y, j = LOWEST, 0
    while y < 13:
        tall = 0.64 if y > -6 else 1.2
        out = r + (0.14 if j % 9 == 0 and y > 0 else 0.0) + max(0.0, -y * 0.03)
        for a, b in split(0, 360, 15 + j % 2, 0.3):
            t = (a + b) / 2
            slit = 2.5 < y < 6.0 and min(abs(t - c) for c in (300, 30, 200)) < 6
            if y + tall / 2 < top(t) and not slit:
                m.add(curb((r - 0.95, out + random.uniform(0, 0.08)), (y + 0.015, y + tall), (a, b), 0.03, 9), TRIM if j % 9 == 0 and y > 0 else OLD, (x, 0, z), shade=random.uniform(0.74, 1.04) + min(0.0, (y + 8) * 0.012))
        y += tall
        j += 1
    m.add(lathe([(0, LOWEST), (r - 0.9, LOWEST), (r - 0.9, 8.4), (0, 8.4)], 20, wear=0), DARK, (x, 0, z))
    for _ in range(10):
        t = random.uniform(0, 360)
        p, w = at(r - random.uniform(0.6, 2.4), 8.4, t), random.uniform(0.5, 1.1)
        m.add(rock(w, w * 0.7, w, 1, 9, 0.08, 0.1), OLD, (x + p.x, p.y, z + p.z), (0, random.uniform(0, 360), 0))


def yard(m):
    floor(m)
    # 남쪽과 북쪽으로 드러난 데만 쌓는다. 180~360도가 남쪽이다.
    drum(m, *DISCS[0], ((200, 330),))
    drum(m, *DISCS[1], ((200, 400),))
    drum(m, *DISCS[2], ((0, 180),), low=-14.0)
    parapet(m, DISCS[0], ((222, 308),))
    parapet(m, DISCS[1], ((233, 325),))
    exedra(m)
    fragment(m)
    bank(m)
    turret(m)
    low_wall(m, 139.8 - HOME, -7.8, 152.0 - HOME, -7.8)
    low_wall(m, 136.8 - HOME, 7.8, 143.4 - HOME, 7.8)
    low_wall(m, 143.2 - HOME, 6.2, 143.2 - HOME, 7.8)
    # 발판이 놓인 네모난 턱과 그것을 받친 까치발
    for x in (137.2, 139.0, 140.8, 142.8):
        for j in range(4):
            m.add(worn(cube(0.7, 0.62, 3.4 - 0.75 * j, 0.06), 0.03, 2), TRIM if j == 0 else OLD, (x - HOME, -1.9 - 0.62 * j, 6.3 - 0.37 * j), shade=0.98 - 0.06 * j)
    m.add(cube(6.6, 1.0, 4.0, 0.06), OLD, (140.1 - HOME, -1.3, 6.0), shade=0.85)
    for a, b in split(136.8 - HOME, 143.4 - HOME, 5, 0.03):
        m.add(worn(cube(b - a, 0.5, 0.6, 0.06), 0.03, 2), TRIM, ((a + b) / 2, -0.55, 7.75), shade=random.uniform(0.85, 1.08))


def cage(m):
    """발판을 가둔 벼린 쇠우리. 서쪽 벽의 밑은 1.6m가 비어 공만 지난다. 지붕에는 흰 살이 모여 고리에 걸렸다."""
    x0, x1, z0, z1 = 136.9 - HOME, 142.6 - HOME, 2.4, 7.9
    bar = lambda a, b, r=0.045: m.add(tube([a, tuple((p + q) / 2 for p, q in zip(a, b)), b], [r] * 3, 6, 1), IRON, shade=random.uniform(0.9, 1.25))
    for z in [z0 + (z1 - z0) * k / 10 for k in range(11)]:
        bar((x0, 1.62, z), (x0, 4.0, z))
        m.add(lathe([(0, -0.28), (0.08, 0.0), (0.05, 0.08), (0, 0.08)], 5, wear=0), IRON, (x0, 1.6, z))
    for x in [x0 + (x1 - x0) * k / 11 for k in range(12)]:
        bar((x, 0.0, z0), (x, 4.0, z0))
    for y, low in ((1.68, False), (2.8, False), (3.7, True), (4.0, True)):
        m.add(cube(0.14, 0.12, z1 - z0, 0.02), IRON, (x0, y - 0.06, (z0 + z1) / 2), shade=1.1)
        m.add(cube(x1 - x0, 0.12, 0.14, 0.02), IRON, ((x0 + x1) / 2, y - 0.06, z0), shade=1.1)
        if low:
            m.add(cube(x1 - x0, 0.12, 0.14, 0.02), IRON, ((x0 + x1) / 2, y - 0.06, z1), shade=1.1)
    for x, z in ((x0, z0), (x1, z0), (x0, z1), (x1, z1)):
        m.add(lathe([(0, 0), (0.17, 0), (0.17, 0.2), (0.1, 0.3), (0.1, 4.05), (0.17, 4.15), (0.12, 4.3), (0, 4.75)], 8, wear=0), IRON, (x, 0, z), shade=1.05)
    crown = Vector(((x0 + x1) / 2, 5.5, (z0 + z1) / 2))
    for k in range(12):
        a = math.tau * k / 12
        foot = Vector((max(x0, min(x1, crown.x + 4.2 * math.cos(a))), 4.0, max(z0, min(z1, crown.z + 4.2 * math.sin(a)))))
        lift = foot.lerp(crown, 0.45) + Vector((0, 0.42, 0))
        m.add(tube([foot, lift, crown], [0.05, 0.045, 0.04], 6, 5), IRON, shade=1.1)
    m.add(lathe([(0, 5.35), (0.3, 5.4), (0.32, 5.55), (0.12, 5.7), (0, 6.1)], 9, wear=0), IRON, (crown.x, 0, crown.z), shade=1.15)


BUILD = [("CourtYard", yard, OPEN), ("CourtCage", cage, {"wall": False, "deep": 0.3})]

if __name__ == "__main__":
    export(BUILD)
