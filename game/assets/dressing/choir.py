"""가시 이랑에서 성가대석까지 오르는 무너진 길. 뜯긴 판석 길, 부러진 다발기둥, 내려앉은 천장 더미, 반원 계단, 쓰러진 벽, 칸막이와 서쪽 정면, 골짜기의 수로를 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/choir.py -- \\
    game/assets/dressing/choir.glb [미리보기.png] [만들 모형 이름 ...]

- Nave와 Choir로 시작하는 길의 토막은 원점이 토막 가운데의 윗면이고 폭은 16.6이다. 자리는 game/src/garden/choir.rs의 ROAD와 같다.
- ChoirScreen, WestFront, ShaftWall은 폭이 x이고 +z가 다가오는 쪽이다. 게임이 +x를 남쪽으로 돌려 세운다. 원점은 밑의 가운데다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from meadow import *

BROAD = 8.3


def flags(m, half, gone=0.2, keep=lambda x, z: True):
    """길이가 half의 두 배인 길의 바닥. 줄마다 폭이 다른 판석이 어긋나게 깔렸고, 내려앉거나 빠진 자리에는 흙이 드러난다."""
    nx, nz = round(half * 2), 16
    points = [(-half + 2 * half * i / nx, -0.07 - 0.05 * abs(noise.noise(Vector((i * 0.7 + half, j * 0.7, 2.0)))), -BROAD + 2 * BROAD * j / nz) for j in range(nz + 1) for i in range(nx + 1)]
    patches(m, points, [(a, a + nx + 1, a + nx + 2, a + 1) for j in range(nz) for i in range(nx) for a in [j * (nx + 1) + i]], lambda x, y, z: (round(x / 5), round(z / 4), 1), EARTH, lambda k: 0.9)
    x, row = -half + 0.1, 0
    while x < half - 0.3:
        wide = min(random.uniform(1.15, 1.75), half - 0.05 - x)
        for a, b in split(-BROAD + 0.1, BROAD - 0.1, 8 + row % 2, 0.05):
            z, mid = (a + b) / 2, x + wide / 2
            hole = noise.noise(Vector((mid * 0.16 + half * 3, z * 0.19, 5.0)))
            if hole > 0.32 - gone * 0.6 or not keep(mid, z):
                continue
            # 빈 자리에 가까운 돌일수록 더 기울었다.
            lean = 1.0 + 9.0 * max(0.0, hole - 0.05)
            m.add(cube(wide - 0.05, 0.2, b - a, 0.03), TRIM if random.random() < 0.16 else OLD, (mid, -0.2 - random.uniform(0.0, 0.035), z), (random.uniform(-lean, lean) * 0.5, random.uniform(-1.5, 1.5), random.uniform(-lean, lean)), shade=random.uniform(0.7, 1.06))
        x += wide
        row += 1
    for _ in range(round(half * 7)):
        x, z = random.uniform(-half, half), random.uniform(-BROAD, BROAD)
        if noise.noise(Vector((x * 0.16 + half * 3, z * 0.19, 5.0))) > 0.05 or abs(z) > 7.4:
            tuft(m, x, z)


def tuft(m, x, z, y=-0.08):
    points, faces = [], []
    for k in range(5):
        a, long = random.uniform(0, math.tau), random.uniform(0.2, 0.55)
        foot = Vector((random.uniform(-0.15, 0.15), 0, random.uniform(-0.15, 0.15)))
        side = Vector((math.cos(a), 0, math.sin(a))) * 0.035
        n, tip = len(points), foot + Vector((math.sin(a) * long * 0.4, long, -math.cos(a) * long * 0.4))
        points += [foot - side, foot + side, tip, foot + side, foot - side, tip]
        faces += [(n, n + 1, n + 2), (n + 3, n + 4, n + 5)]
    m.add(bent([tuple(p) for p in points], faces), STRAW, (x, y, z), shade=random.uniform(0.8, 1.2))


def side(m, start, end, low, torn, high=-0.02):
    """길의 옆면. 두 점 (x, z)을 잇고, 그 오른쪽이 바깥이다. torn이면 뜯긴 바위가 들쭉날쭉하다."""
    a, b = Vector((start[0], 0, start[1])), Vector((end[0], 0, end[1]))
    long, way = (b - a).length, (b - a).normalized()
    out, turn = Vector((-way.z, 0, way.x)), math.degrees(math.atan2(-way.z, way.x))
    y, j = high, 0
    while y > low:
        tall = random.uniform(0.62, 0.9)
        for s, e in split(0, long, max(1, round(long / 1.55) + j % 2), 0.03):
            push = random.uniform(-0.55, 0.12) - 0.04 * j if torn else random.uniform(-0.1, 0.04)
            at = a + way * (s + e) / 2 + out * (push - 0.62)
            stone = rock(e - s + 0.1, tall + 0.1, 1.4, 1, 9, 0.08, 0.0) if torn and random.random() < 0.45 else cube(e - s, tall - 0.03, 1.3, 0.05 if j < 4 else 0)
            m.add(stone, TRIM if j == 0 and not torn else OLD, (at.x, y - tall, at.z), (0, turn + random.uniform(-2, 2), 0), shade=random.uniform(0.66, 1.0) * max(0.55, 1 - 0.035 * j))
        y -= tall
        j += 1
    if torn:
        for _ in range(round(long / 1.6)):
            at, drop = a + way * random.uniform(0.5, long - 0.5), random.uniform(1.0, 3.2)
            root(m, [tuple(at + out * o + Vector((0, h, 0))) for o, h in ((-0.4, -0.05), (0.2, -0.3), (0.32, -0.4 - drop * 0.5), (0.22, -0.4 - drop))], random.uniform(0.05, 0.13), 5)


def buttress(m, x, z, low, way=1):
    """길의 옆면을 받치는, 밑으로 갈수록 넓은 버팀벽"""
    for top, foot, wide, deep in ((-0.5, -3.0, 1.1, 0.5), (-3.0, low, 1.5, 0.95)):
        y = top
        while y > foot + 0.1:
            tall = min(0.85, y - foot)
            m.add(worn(cube(wide + random.uniform(-0.05, 0.05), tall - 0.03, deep + 0.8, 0.06), 0.03, 2), OLD, (x, y - tall, z + way * (deep / 2 - 0.3)), shade=random.uniform(0.78, 1.0))
            y -= tall
        m.add(cube(wide + 0.25, 0.2, deep + 0.95, 0.05), TRIM, (x, top - 0.1, z + way * (deep / 2 - 0.3)), (way * 8, 0, 0))


def curbing(m, half, z, high=1.5):
    """길가에 남은 낮은 벽. 한 줄씩 무너져 톱니처럼 끊긴다. 원점의 높이는 길의 윗면이다."""
    for j in range(3):
        for a, b in split(-half, half, round(half * 1.5) + j % 2, 0.03):
            if (j + 0.5) * 0.5 < high * (0.62 + 0.7 * noise.noise(Vector(((a + b) * 0.13, half, 1.0)))):
                m.add(worn(cube(b - a, 0.49, 0.62, 0.05), 0.02, 2), TRIM if j == 2 else OLD, ((a + b) / 2, j * 0.5, z), (0, random.uniform(-2, 2), random.uniform(-1, 1)), shade=random.uniform(0.72, 1.05))


def road(half, low, west=None, east=None, nave=False, gone=0.2):
    """길의 한 토막. west와 east는 끝의 모습이다: None은 이웃과 이어지고, True는 뜯겨 나갔고, False는 다듬은 벽이다. nave는 가시 이랑의 토막이다."""
    def make(m):
        flags(m, half, gone)
        side(m, (half, -BROAD), (-half, -BROAD), low, False)
        side(m, (-half, BROAD), (half, BROAD), low, False)
        # 돌아오는 내리막이 바로 붙은 남쪽에는 버팀벽을 두지 않는다.
        for z in (-BROAD, BROAD)[:2 if nave else 1]:
            for k in range(round(half / 4.5)):
                buttress(m, -half + 4.5 + 9.0 * k, z, low, 1 if z > 0 else -1)
        if west is not None:
            side(m, (-half, -BROAD), (-half, BROAD), low, west)
        if east is not None:
            side(m, (half, BROAD), (half, -BROAD), low, east)
        if nave:
            curbing(m, half, -BROAD - 0.3)
    return make


def nave_pier(m):
    """가시밭의 양옆에 늘어선 다발기둥. 어깨에 찢긴 갈빗대가 길 쪽(+z)으로 휘어 남았다. 원점은 길의 윗면이다."""
    for y, wide in ((-7.0, 2.1), (0.0, 1.9), (0.45, 1.7)):
        m.add(worn(lathe([(0, y), (wide / 1.7, y), (wide / 1.7, y + (6.9 if y < 0 else 0.38)), (wide / 1.9, y + (7.0 if y < 0 else 0.46)), (0, y + 0.4)], 8, turn=22.5, wear=0), 0.03, 2), TRIM if y >= 0 else OLD, shade=0.9)
    y = 0.85
    while y < 7.4:
        tall = random.uniform(0.75, 1.05)
        m.add(worn(lathe([(0, y), (0.6, y + 0.02), (0.62, y + tall - 0.04), (0.58, y + tall), (0, y + tall)], 12, wear=0), 0.02, 3), OLD, (random.uniform(-0.03, 0.03), 0, random.uniform(-0.03, 0.03)), (0, random.uniform(0, 30), 0), shade=random.uniform(0.75, 1.0))
        y += tall
    for k in range(6):
        a = math.tau * (k + 0.5) / 6
        end = 7.6 if k not in (2, 5) else random.uniform(2.6, 5.5)
        m.add(lathe([(0, 0.8), (0.21, 0.85), (0.16, 1.05), (0.16, end - 0.05), (0, end)], 7, wear=0.01), TRIM, (0.62 * math.cos(a), 0, 0.62 * math.sin(a)), shade=0.95)
    m.add(worn(lathe([(0, 7.4), (0.72, 7.45), (0.8, 7.7), (1.15, 8.15), (1.2, 8.45), (0, 8.45)], 10, wear=0), 0.03, 2), TRIM)
    for k in range(9):
        a = math.tau * k / 9
        m.add(rock(0.34, 0.5, 0.26, 1, 7, 0.08, 0.0), TRIM, (0.98 * math.cos(a), 7.7, 0.98 * math.sin(a)), (0, -math.degrees(a) + 90, 0))
    # 휘어 오르다 끊긴 홍예돌
    for lane, reach in ((0.0, 7), (-0.55, 4), (0.55, 5)):
        for k in range(reach):
            t0, t1 = (0.06 + 0.115 * (k + n) for n in (0, 1))
            c = lambda t, r: Vector((lane * (1 + t), 8.4 + r * math.sin(t * math.pi / 2), 0.35 - 0.6 + (3.9 - r * math.cos(t * math.pi / 2)) * 1.05 - 0.0))
            wide = 0.34 if lane else 0.46
            corners = [c(t0, 3.6), c(t1, 3.6), c(t1, 4.4), c(t0, 4.4)]
            points = [tuple(p + Vector((w, random.uniform(-0.02, 0.02), 0))) for w in (-wide, wide) for p in corners]
            m.add(worn(solid(points, [(0, 1, 2, 3), (7, 6, 5, 4), (4, 5, 1, 0), (5, 6, 2, 1), (6, 7, 3, 2), (7, 4, 0, 3)], 0.04, 1), 0.03, 2), TRIM if lane == 0 else OLD, shade=random.uniform(0.82, 1.08))
    # 어깨 뒤에 남은 벽
    for j in range(5):
        for x in (-0.75, 0.0, 0.75):
            if noise.noise(Vector((x, j * 0.6, 8.0))) > -0.25 - 0.1 * (2 - j) and j < 4 - abs(x):
                m.add(worn(cube(0.74, 0.68, 0.8, 0.05), 0.03, 2), OLD, (x, 8.4 + 0.7 * j, -0.7), shade=random.uniform(0.66, 0.95))
    for _ in range(3):
        x = random.uniform(-0.6, 0.6)
        root(m, [(x, 9.6, 0.7), (x + 0.1, 8.2, 1.15), (x - 0.1, 6.0, 0.95), (x + 0.2, 6.6 - random.uniform(2, 4), 0.85)], 0.07, 5)


def nave_stub(m):
    """부러진 기둥. 밑동 곁에 굴러떨어진 북돌이 기대어 있다."""
    for y, wide in ((-7.0, 2.1), (0.0, 1.9), (0.45, 1.7)):
        m.add(worn(lathe([(0, y), (wide / 1.7, y), (wide / 1.7, y + (6.9 if y < 0 else 0.38)), (wide / 1.9, y + (7.0 if y < 0 else 0.46)), (0, y + 0.4)], 8, turn=22.5, wear=0), 0.03, 2), TRIM if y >= 0 else OLD, shade=0.9)
    for y, tall, lean in ((0.85, 0.95, 0), (1.8, 0.8, 2)):
        m.add(worn(lathe([(0, y), (0.6, y + 0.02), (0.62, y + tall - 0.04), (0.58, y + tall), (0, y + tall)], 12, wear=0), 0.03, 3), OLD, (0, 0, 0), (lean, 0, lean), shade=random.uniform(0.75, 1.0))
    m.add(rock(1.1, 0.6, 1.0, 2, 10, 0.12, 0.0), OLD, (0.05, 2.5, 0.0), (0, 30, 12), shade=0.9)
    for k in range(5):
        a = math.tau * (k + 0.5) / 6
        m.add(lathe([(0, 0.8), (0.21, 0.85), (0.16, 1.05), (0.16, 1.2 + 0.3 * k), (0, 1.25 + 0.3 * k)], 7, wear=0.01), TRIM, (0.62 * math.cos(a), 0, 0.62 * math.sin(a)))


def mound(m):
    """내려앉은 천장이 쌓인 더미. 폭 4.4, 깊이 3.6, 높이 2.5이고 원점은 밑의 가운데다."""
    m.add(rock(4.2, 1.7, 3.4, 3, 16, 0.12, 0.1), OLD, shade=0.7)
    for _ in range(16):
        x, z = random.uniform(-1.8, 1.8), random.uniform(-1.4, 1.4)
        high = 2.0 * (1 - (x / 2.6) ** 2) * (1 - (z / 2.2) ** 2)
        w = random.uniform(0.6, 1.3)
        stone = rock(w, w * 0.7, w * 0.9, 1, 9, 0.06, 0.0) if random.random() < 0.5 else worn(cube(w * 1.2, w * 0.6, w * 0.8, 0.07), 0.04, 2)
        m.add(stone, TRIM if random.random() < 0.3 else OLD, (x, high - 0.3, z), tuple(random.uniform(-28, 28) for _ in range(3)), shade=random.uniform(0.72, 1.05))
    # 휜 갈빗대 한 토막이 더미에 꽂혀 있다.
    for k in range(4):
        a0, a1 = (math.radians(35 + 19 * (k + n)) for n in (0, 1))
        c = lambda a, r: (0.9 - r * math.cos(a) * 1.0 + 0.4, r * math.sin(a) - 0.6)
        points = [(x, y, z) for z in (-0.32, 0.32) for x, y in (c(a0, 2.3), c(a1, 2.3), c(a1, 3.0), c(a0, 3.0))]
        m.add(worn(solid(points, [(0, 1, 2, 3), (7, 6, 5, 4), (4, 5, 1, 0), (5, 6, 2, 1), (6, 7, 3, 2), (7, 4, 0, 3)], 0.05, 1), 0.03, 2), TRIM, (0, 0, 0.5), (0, 24, 0), shade=random.uniform(0.88, 1.1))
    m.add(worn(lathe([(0, 0), (0.6, 0), (0.6, 1.1), (0, 1.1)], 11, wear=0), 0.03, 2), OLD, (-1.5, 0.75, 1.2), (78, 0, 35), shade=0.95)


STEPS = ((7.6, -3.9), (5.8, -2.6), (4.0, -1.3))


def choir_steps(m):
    """성가대석으로 오르는 반원의 세 단. 서쪽(-x)으로 불거지고 원점은 윗단의 높이다. 모서리마다 깨지고 내려앉았다."""
    for (r, y), inner in zip(STEPS, (5.8, 4.0, 1.0)):
        count = round(r * 1.5)
        for a, b in split(90, 270, count, 0.3):
            broken = noise.noise(Vector((a * 0.05, y, 4.0))) > 0.22
            for j in range(2):
                m.add(curb((r - 1.0, r - (random.uniform(0.18, 0.55) if broken and j else random.uniform(0.0, 0.07))), (y - 1.3 + 0.65 * j, y - 0.65 + 0.65 * j - (random.uniform(0.02, 0.05) if j else 0.0)), (a, b), 0.03, 9), TRIM if j else OLD, shade=random.uniform(0.75, 1.05))
        for a, b in split(90, 270, max(3, count - 2), 0.3):
            m.add(curb((inner - 0.1, r - 0.98), (y - 0.3, y - random.uniform(0.0, 0.03)), (a, b), 0.01, 9), OLD, shade=random.uniform(0.72, 1.0))
    for _ in range(9):
        r, y = random.choice(STEPS)
        w = random.uniform(0.3, 0.6)
        m.add(rock(w, w * 0.6, w, 1, 9, 0.08, 0.1), OLD, tuple(at(r + 0.35, y - 1.32, random.uniform(100, 260))), (0, random.uniform(0, 360), 0))


def fallen_wall(m):
    """쓰러져 비탈이 된 벽 한 폭. 길이 9.4, 폭 7, 두께 1이고 원점은 윗면의 가운데, +x가 위다. 막힌 창살이 등을 드러낸다."""
    crack = lambda x, z: 0.5 * noise.noise(Vector((x * 0.4, z * 0.4, 6.0)))
    for i, (a, b) in enumerate(split(-4.7, 4.7, 9, 0.03)):
        for s, e in split(-3.5, 3.5, 5 + i % 2, 0.03):
            x, z = (a + b) / 2, (s + e) / 2
            edge = abs(z) + 0.6 * noise.noise(Vector((x, z, 1.0))) > 3.2
            m.add(worn(cube(b - a, 0.95, e - s, 0.05), 0.02, 2), OLD, (x, -0.98 - 0.06 * abs(crack(x, z)) - (random.uniform(0.0, 0.14) if edge else 0.0), z), (random.uniform(-1, 1) + 4 * crack(x, z) * edge, random.uniform(-1.5, 1.5), random.uniform(-1, 1)), shade=random.uniform(0.7, 1.02))
    # 발 디딜 만큼만 솟은 돌띠와 창의 홍예
    for z in (-1.75, 1.75):
        path = [(-3.6, z - 1.2), (0.4, z - 1.2), (2.4, z), (0.4, z + 1.2), (-3.6, z + 1.2)]
        for (ax, az), (bx, bz) in zip(path, path[1:]):
            long, turn = math.hypot(bx - ax, bz - az), math.degrees(math.atan2(-(bz - az), bx - ax))
            for s, e in split(0, long, max(1, round(long / 1.1)), 0.04):
                k = (s + e) / 2 / long
                m.add(cube(e - s, 0.2, 0.26, 0.05), TRIM, (ax + (bx - ax) * k, -0.13, az + (bz - az) * k), (0, turn, random.uniform(-1, 1)), shade=random.uniform(0.9, 1.1))
    for _ in range(16):
        w, way = random.uniform(0.4, 1.0), random.choice((-1, 1))
        m.add(rock(w, w * 0.8, w, 1, 9, 0.08, 0.0), OLD, (random.uniform(-4.6, 4.2), -0.9 - random.uniform(0.0, 0.7), way * random.uniform(3.3, 4.0)), (random.uniform(0, 360), random.uniform(0, 360), 0), shade=random.uniform(0.7, 1.0))


def laid(m, x0, x1, y0, y1, deep, keep, tall=0.62, long=1.3, seed=0.0, trim=lambda x, y: False):
    """x로 뻗은 벽을 돌로 쌓는다. keep이 거짓인 자리는 비운다."""
    rows = max(1, round((y1 - y0) / tall))
    tall = (y1 - y0) / rows
    for j in range(rows):
        y = y0 + j * tall
        for a, b in split(x0, x1, max(1, round((x1 - x0) / long)) + j % 2, 0.02):
            x = (a + b) / 2
            if keep(x, y + tall / 2, (b - a) / 2):
                m.add(cube(b - a, tall - 0.025, deep + random.uniform(-0.05, 0.07), 0.035), TRIM if trim(x, y) else OLD, (x, y, 0), (0, random.uniform(-0.6, 0.6), 0), shade=random.uniform(0.7, 1.02))


def lancet(m, x, foot, spring, half, z, deep=0.35, thick=0.26, steps=5):
    """벽에 붙은 뾰족한 홍예의 테. 원점에서 z만큼 앞에 있다."""
    top = lambda s: spring + math.sqrt(max((half * 2) ** 2 - (abs(s) + half) ** 2, 0.0))
    path = [(-half, foot), (-half, spring)] + [(half * k / steps, top(half * k / steps)) for k in range(1 - steps, steps)] + [(half, spring), (half, foot)]
    for (ax, ay), (bx, by) in zip(path, path[1:]):
        length = math.hypot(bx - ax, by - ay)
        m.add(cube(length + 0.03, thick, deep, 0.03), TRIM, (x + (ax + bx) / 2, (ay + by) / 2, z), (0, 0, math.degrees(math.atan2(by - ay, bx - ax))), shade=random.uniform(0.9, 1.1))


def choir_screen(m):
    """성가대석을 막은 무너진 칸막이. 문의 자리는 x -2.3~2.7이고 높이는 4다. 남쪽(+x)으로 갈수록 무너져 낮다."""
    crest = lambda x: (8.2 - 0.9 * abs(x - 0.2) if abs(x - 0.2) < 3.1 else 6.4 - 0.12 * (x + 8.3)) + 0.9 * noise.noise(Vector((x * 0.8, 3.0, 1.0)))
    door = lambda x, y: -2.3 < x < 2.7 and y < 4.0
    laid(m, -BROAD, BROAD, 0.0, 8.7, 0.8, lambda x, y, w: y < max(4.8, crest(x)) and not (-2.3 - w * 0.4 < x < 2.7 + w * 0.4 and y < 4.0), 0.5, 0.95, trim=lambda x, y: y < 0.4)
    # 문설주와 들보, 그 위의 뾰족한 홍예와 뚫린 꽃무늬
    for x in (-2.62, 3.02):
        for y in range(8):
            m.add(worn(cube(0.62, 0.49, 1.15, 0.05), 0.015, 2), TRIM, (x, 0.5 * y, 0), shade=random.uniform(0.88, 1.08))
    m.add(worn(cube(6.2, 0.55, 1.2, 0.06), 0.02, 2), TRIM, (0.2, 4.0, 0), shade=1.02)
    for z in (-0.5, 0.5):
        lancet(m, 0.2, 4.5, 4.6, 2.75, z, 0.3, 0.34)
        m.add(tube([(0.2 + 0.75 * math.cos(math.tau * k / 16), 5.7 + 0.75 * math.sin(math.tau * k / 16), z) for k in range(17)], [0.12] * 17, 5, 1), TRIM)
        for k in range(4):
            a = math.tau * k / 4
            m.add(cube(0.7, 0.12, 0.16, 0.02), TRIM, (0.2 + 0.36 * math.cos(a), 5.64 + 0.36 * math.sin(a), z), (0, 0, math.degrees(a)))
    # 문 양옆의 막힌 창과 버팀기둥
    for x in (-7.0, -5.4, 4.5, 6.0, 7.5):
        for z in (-0.44, 0.44):
            lancet(m, x, 0.7, 2.9, 0.58, z, 0.22, 0.16)
            m.add(cube(0.95, 2.4, 0.1, 0), DARK, (x, 0.7, z * 0.93), shade=1.1)
    for x in (-8.05, -3.6, 4.0):
        end = min(crest(x), 6.6) - 0.3
        for z in (-0.55, 0.55):
            m.add(cube(0.5, 0.5, 0.55, 0.05), TRIM, (x, 0, z))
            m.add(lathe([(0, 0.5), (0.2, 0.5), (0.17, 0.7), (0.17, end - 0.5), (0.26, end - 0.3), (0.3, end), (0, end)], 8, wear=0.01), TRIM, (x, 0, z), shade=0.95)
    m.add(cube(16.6, 0.22, 1.05, 0.05), TRIM, (0, -0.02, 0), shade=0.85)
    for _ in range(12):
        w, x = random.uniform(0.3, 0.75), random.choice((random.uniform(-8, -3.4), random.uniform(3.8, 8)))
        m.add(rock(w, w * 0.6, w * 0.8, 1, 9, 0.08, 0.1), OLD, (x, 0, random.choice((-1, 1)) * random.uniform(0.5, 0.9)), (0, random.uniform(0, 360), 0), shade=random.uniform(0.8, 1.0))
    for _ in range(4):
        x = random.uniform(3.6, 8)
        root(m, [(x, crest(x) - 0.2, 0.2), (x + 0.1, crest(x) - 0.6, 0.55), (x - 0.2, 2.4, 0.55), (x + 0.2, 1.0, 0.6)], 0.07, 5)


def shaft_wall(m):
    """굴뚝을 이루는 무너진 층계탑의 벽. 높이 9.6이고 밑의 3m는 홍예로 뚫렸다. 가운데 두께는 0.6이다."""
    laid(m, -BROAD, BROAD, 3.0, 8.9, 0.58, lambda x, y, w: y < 8.85 - 0.5 * max(0.0, noise.noise(Vector((x * 0.7, 2.0, 5.0)))), 0.59, 1.15, trim=lambda x, y: y > 8.2)
    # 허공에 남은 밑면을 받치는 까치발과 처진 이맛돌
    for a, b in split(-BROAD, BROAD, 15, 0.03):
        m.add(worn(cube(b - a, 0.42, 0.72, 0.05), 0.03, 2), TRIM, ((a + b) / 2, 2.84 - random.uniform(0, 0.12), 0), (0, 0, random.uniform(-3, 3)), shade=random.uniform(0.85, 1.08))
    for x in (-5.6, 0.0, 5.6):
        lancet(m, x, 3.5, 6.2, 1.15, 0.36, 0.2, 0.2)
        m.add(cube(1.9, 2.6, 0.08, 0), DARK, (x, 3.6, 0.3), shade=1.1)
    for x in (-8.0, -2.8, 2.8, 8.0):
        m.add(lathe([(0, 2.9), (0.12, 3.0), (0.3, 3.5), (0.2, 3.7), (0.17, 8.3), (0.3, 8.6), (0, 8.7)], 8, wear=0.01), TRIM, (x, 0, 0.36), shade=0.95)
    m.add(cube(16.6, 0.2, 0.8, 0.04), TRIM, (0, 7.3, 0.06), shade=0.95)


def shaft_mass(m):
    """굴뚝의 동쪽을 이루는 두꺼운 벽. 높이 9.6, 두께 2이고 윗면은 톱니처럼 닳았다."""
    laid(m, -BROAD, BROAD, 0.0, 9.58, 1.96, lambda x, y, w: True, 0.64, 1.35, trim=lambda x, y: y > 8.9)
    for x in (-7.9, -2.7, 2.7, 7.9):
        for z in (1.0,):
            m.add(lathe([(0, 5.2), (0.4, 5.3), (0.24, 5.7), (0.2, 9.0), (0.34, 9.3), (0, 9.4)], 8, wear=0.01), TRIM, (x, 0, -z), shade=0.95)
    for a, b in split(-BROAD, BROAD, 12, 0.05):
        m.add(worn(cube(b - a, 0.22, 2.2, 0.05), 0.03, 2), TRIM, ((a + b) / 2, 9.37, 0), (0, random.uniform(-1, 1), 0), shade=random.uniform(0.85, 1.08))


def west_front(m):
    """부서진 서쪽 정면. 높이 13.4, 두께 2이고 밑에 사람이 못 드는 작은 구멍(x -3.5~-1.1, 높이 1.6)이 있다. 구멍 위에는 장미창이 걸린다."""
    hole = lambda x, y, w: -3.5 - w * 0.5 < x < -1.1 + w * 0.5 and y < 1.6
    crest = lambda x: 13.3 - 1.1 * max(0.0, noise.noise(Vector((x * 0.6, 7.0, 2.0)))) - 0.08 * max(0.0, x)
    laid(m, -BROAD, BROAD, 0.0, 13.4, 1.96, lambda x, y, w: y < crest(x) and not hole(x, y, w), 0.67, 1.3, trim=lambda x, y: y < 0.6 or abs(y - 6.7) < 0.3)
    m.add(cube(2.9, 0.5, 2.16, 0.05), TRIM, (-2.3, 1.62, 0), shade=1.05)
    for x in (-3.72, -0.88):
        m.add(cube(0.42, 1.62, 2.16, 0.05), TRIM, (x, 0, 0), shade=1.05)
    for z in (-1.04, 1.04):
        # 쇠시리 띠와, 장미창을 비킨 막힌 홍예 두 층
        for y in (2.25, 12.3):
            m.add(cube(16.7, 0.28, 0.4, 0.06), TRIM, (0, y, z), shade=0.95)
        for x in (1.9, 3.7, 5.5, 7.3):
            lancet(m, x, 2.6, 5.0, 0.7, z, 0.26, 0.18)
            m.add(cube(1.2, 3.0, 0.08, 0), DARK, (x, 2.6, z * 0.97), shade=1.1)
        for x in (2.8, 6.2):
            lancet(m, x, 7.2, 9.6, 1.35, z, 0.3, 0.22)
            lancet(m, x - 0.68, 7.2, 9.2, 0.6, z, 0.2, 0.14)
            lancet(m, x + 0.68, 7.2, 9.2, 0.6, z, 0.2, 0.14)
            m.add(cube(2.5, 3.6, 0.08, 0), DARK, (x, 7.2, z * 0.97), shade=1.1)
        for x in (-7.95, 0.95, 7.95):
            for low, high, wide, deep in ((0, 5.6, 0.9, 0.55), (5.6, 10.0, 0.7, 0.35), (10.0, 12.6, 0.5, 0.2)):
                laid_at(m, x, z, low, high, wide, deep)
    for _ in range(10):
        w, x = random.uniform(0.3, 0.8), random.choice((random.uniform(-8, -4.2), random.uniform(0.2, 8)))
        m.add(rock(w, w * 0.6, w * 0.8, 1, 9, 0.08, 0.1), OLD, (x, 0, random.choice((-1, 1)) * random.uniform(1.15, 1.5)), (0, random.uniform(0, 360), 0), shade=random.uniform(0.8, 1.0))


def laid_at(m, x, z, low, high, wide, deep):
    """벽에서 불거진 버팀벽 한 층과 기운 갓돌"""
    way, y = 1 if z > 0 else -1, low
    while y < high - 0.1:
        tall = min(0.7, high - y)
        m.add(worn(cube(wide, tall - 0.02, deep + 0.3, 0.05), 0.02, 2), OLD, (x, y, z + way * (deep - 0.3) / 2), shade=random.uniform(0.78, 1.02))
        y += tall
    m.add(cube(wide + 0.16, 0.24, deep + 0.42, 0.05), TRIM, (x, high - 0.05, z + way * (deep - 0.3) / 2), (way * 14, 0, 0))


def aqueduct(m):
    """골짜기를 건너는 부서진 수로. 길이 24이고 원점은 물의 윗면 가운데다. 두 벽 사이(z -4.5~4.5)로 물이 찬다."""
    low, spring, rise, open_ = -20.0, -8.6, 4.6, 3.15
    for way in (-1, 1):
        z = way * 4.98
        y, j = 0.0, 0
        while y > low:
            tall = 0.62 if y > -10 else 0.95
            # 홍예가 뚫린 높이에서는 기둥만 남는다.
            up = (y - tall / 2 - spring) / rise
            gap = open_ if up < 0 else open_ * math.sqrt(max(0.0, 1 - up * up))
            cuts = [-12.0] + [c + s * gap for c in (-8.0, 0.0, 8.0) for s in (-1, 1) if up < 1] + [12.0]
            for s0, s1 in zip(cuts[::2], cuts[1::2]):
                for a, b in split(s0, s1, max(1, round((s1 - s0) / 1.4) + (j % 2 if s1 - s0 > 1.6 else 0)), 0.02):
                    m.add(cube(b - a, tall - 0.03, 0.9 + random.uniform(-0.04, 0.08), 0.04 if y > -7 else 0), TRIM if j == 0 else OLD, ((a + b) / 2, y - tall - (random.uniform(0, 0.12) if j == 0 else 0), z), shade=random.uniform(0.7, 1.02) * max(0.6, 1 + (y + 6) * 0.025))
            y -= tall
            j += 1
        for middle in (-8.0, 0.0, 8.0):
            path = [(open_ * s, spring + rise * math.sqrt(max(0.0, 1 - s * s))) for s in (-1, -0.95, -0.8, -0.56, -0.2, 0.2, 0.56, 0.8, 0.95, 1)]
            for (ax, ay), (bx, by) in zip(path, path[1:]):
                grow = lambda x, y: (x * 1.16, spring + (y - spring) * 1.14 + 0.08)
                points = [(middle + x, y, z + d) for d in (-0.56, 0.56) for x, y in ((ax, ay), (bx, by), grow(bx, by), grow(ax, ay))]
                m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.88, 1.1))
        # 갓돌과 물이 새어 이끼가 앉은 홈통
        for a, b in split(-12.0, 12.0, 13, 0.05):
            if random.random() > 0.12:
                m.add(worn(cube(b - a, 0.3, 1.15, 0.05), 0.03, 2), TRIM, ((a + b) / 2, -0.33, z + way * 0.06), (0, 0, random.uniform(-1.5, 1.5)), shade=random.uniform(0.85, 1.08))
        for x in (-4.0, 4.0):
            m.add(cube(0.7, 0.5, 1.0, 0.08), TRIM, (x, -2.3, z + way * 0.7), (way * 12, 0, 0))
            m.add(cube(0.5, 5.5, 0.05, 0), MOSS, (x, -7.8, z + way * 0.5), shade=0.7)
    # 물길의 바닥을 받치는 가로보
    for x in (-11.2, -4.0, 4.0, 11.2):
        m.add(worn(cube(1.4, 1.0, 9.6, 0.08), 0.04, 2), OLD, (x, -4.2, 0), shade=0.7)


def stalls(m):
    """벽을 잃은 성가대석의 부러진 자리. 길이 13, 깊이 2, 높이 1.6이고 원점은 밑의 가운데다. 등받이는 북쪽(-z)에만 남았다."""
    m.add(cube(13.0, 0.5, 2.0, 0.04), OLD, (0, 0, 0), shade=0.8)
    for a, b in split(-6.5, 6.5, 9, 0.03):
        m.add(cube(b - a, 0.22, 1.98, 0.04), TRIM, ((a + b) / 2, 0.45, 0), shade=random.uniform(0.8, 1.02))
    for k in range(10):
        x = -6.3 + 1.4 * k
        tall = 1.0 if noise.noise(Vector((k * 0.7, 2.0, 1.0))) > -0.2 else 0.5
        m.add(cube(0.16, tall, 1.3, 0.04), WALNUT, (x, 0.64, -0.3), shade=random.uniform(0.85, 1.15))
        m.add(cube(0.24, 0.12, 1.4, 0.04), WALNUT, (x, 0.6 + tall, -0.28), shade=1.2)
        if k < 9 and k not in (3, 6):
            m.add(cube(1.24, 0.1, 0.62, 0.02), WALNUT, (x + 0.7, 1.05, -0.35), (0, 0, random.uniform(-2, 2) if k != 5 else -17), shade=random.uniform(0.9, 1.2))
            m.add(cube(1.24, 0.95, 0.12, 0.02), WALNUT, (x + 0.7, 0.64, -0.88), shade=random.uniform(0.8, 1.1))


WALNUT = (0x3E2E24, 0x4A382A, 0x34271F)


def rosette(m):
    """구슬이 떠 있는 둥근 바닥. 반지름 5이고 고리마다 닳은 돌을 둘렀다. 원점은 길의 윗면이다."""
    for a, b, count, colors in ((0.0, 1.1, 6, TRIM), (1.1, 2.0, 12, OLD), (2.0, 2.5, 16, TRIM), (2.5, 3.9, 14, OLD), (3.9, 4.9, 20, TRIM)):
        for k in range(count):
            t = 360 * k / count + a * 11
            if a and noise.noise(Vector((k * 0.6, a, 3.0))) > 0.42:
                continue
            gap = math.degrees(0.02 / max(a, 0.6))
            m.add(curb((a + 0.015, b - 0.015), (-0.1, 0.03 + random.uniform(-0.012, 0.012)), (t + gap, t + 360 / count - gap), 0.004, 12), colors, shade=random.uniform(0.8, 1.12))
    for k in range(12):
        m.add(cube(1.1, 0.03, 0.09, 0), GOLD, tuple(at(3.2, 0.035, 30 * k)), (0, 30 * k, 0), shade=0.8)


def apse_end(m):
    """성가대석 끝의 무너진 벽. 폭 16.6이 x이고 높이 2.4, 가운데가 뒤로 휘었다."""
    for j in range(5):
        for a, b in split(-BROAD, BROAD, 11 + j % 2, 0.03):
            x = (a + b) / 2
            if j * 0.5 < 2.3 - 0.9 * max(0.0, noise.noise(Vector((x * 0.5, 9.0, 1.0)))) * 1.6:
                m.add(worn(cube(b - a, 0.49, 0.8, 0.05), 0.02, 2), TRIM if j == 0 else OLD, (x, 0.5 * j, 0), (0, random.uniform(-2, 2), 0), shade=random.uniform(0.72, 1.02))
    for x in (-6.6, -2.2, 2.2, 6.6):
        end = random.uniform(1.4, 2.6)
        m.add(lathe([(0, 0), (0.42, 0), (0.42, 0.2), (0.26, 0.4), (0.24, end - 0.1), (0.1, end)], 9, wear=0.02), TRIM, (x, 0, 0.5))


BUILD = [
    ("NaveW", road(18.0, -8.0, west=True, nave=True, gone=0.3), OPEN), ("NaveE", road(18.0, -8.0, nave=True, gone=0.3), OPEN), ("ChoirW", road(7.0, -13.0, west=False, east=True), OPEN),
    ("ChoirE", road(10.0, -13.0, west=True), OPEN), ("ChoirDais", road(17.0, -8.0), OPEN), ("ChoirApse", road(23.5, -8.0, west=True), OPEN),
    ("NavePier", nave_pier, OPEN), ("NaveStub", nave_stub, OPEN), ("NaveMound", mound, OPEN), ("ChoirSteps", choir_steps, OPEN), ("FallenWall", fallen_wall, OPEN), ("ChoirScreen", choir_screen, OPEN),
    ("ShaftWall", shaft_wall, OPEN), ("ShaftMass", shaft_mass, OPEN), ("WestFront", west_front, OPEN), ("Aqueduct", aqueduct, OPEN), ("ChoirStalls", stalls, OPEN), ("ChoirRosette", rosette, FLOOR), ("ApseEnd", apse_end, OPEN),
]

if __name__ == "__main__":
    export(BUILD)
