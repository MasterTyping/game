"""마른 우물. 바위 속의 굴과 그 벽, 벽돌을 두른 우물통, 밟는 바위 턱, 굴 위로 기운 처마, 늘어진 뿌리를 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/drywell.py -- \\
    game/assets/dressing/drywell.glb [미리보기.png] [만들 모형 이름 ...]

- WellRock의 굴 벽은 가로 넷 세로 셋의 22x20m 토막이고, 원점은 토막의 가운데에서 가장 튀어나온 면이다. 이어 붙이면 한 장의 바위다.
- WellShelf의 원점은 윗면의 가운데이고 길이는 4m다. WellSide의 원점은 밑면의 가운데이고 12m 높이다.
- WellPipe는 원점이 우물통의 축이고 높이는 12m, WellBrow는 원점이 왼쪽 밑이다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from theatre import *

STONE = (0x68655F, 0x6C6962, 0x706C65, 0x66645F)
BARK = (0x5A4836, 0x6A543E, 0x4C3D30)
CELL = 3.1


def pick(i, j, k):
    """칸 번호에서 정해지는 0~1의 수. 토막이 달라도 같은 칸이면 같다."""
    return random.Random(i * 7349 + j * 911 + k * 13).random()


def cell(x, y):
    """(x, y)에 가장 가까운 바윗덩이의 번호와 거기서 잰 자리. 덩이는 가로로 길다."""
    u, v = x / CELL, y / (CELL * 0.72)
    near = min((((i + 0.15 + 0.7 * pick(i, j, 1) - u) ** 2 + (j + 0.15 + 0.7 * pick(i, j, 2) - v) ** 2, i, j) for i in range(math.floor(u) - 1, math.floor(u) + 3) for j in range(math.floor(v) - 1, math.floor(v) + 2)))
    _, i, j = near
    return i, j, x - (i + 0.5) * CELL, y - (j + 0.5) * CELL * 0.72


def crag(x, y):
    """바위 벽이 파인 깊이. 덩이마다 제 기울기의 면으로 깎였다."""
    deep = 0.0
    # 덩이 사이의 턱을 둘레의 평균으로 눕혀, 절벽처럼 끊긴 검은 틈이 생기지 않는다.
    for u, v in ((-0.42, -0.3), (0.42, -0.3), (-0.42, 0.3), (0.42, 0.3)):
        i, j, a, b = cell(x + u, y + v)
        deep += min(max(pick(i, j, 3) * 1.5 + a * (pick(i, j, 4) - 0.5) * 0.5 + b * (pick(i, j, 5) - 0.62) * 0.7, 0.0), 2.4) / 4
    return deep + 0.28 * noise.noise(Vector((x * 0.9, y * 1.3, 4.0)))


def patches(m, points, faces, key, colors=STONE, shade=lambda k: 1.0):
    """같은 덩이의 면끼리 묶어 한 빛깔로 넣는다."""
    groups = {}
    for f in faces:
        c = [sum(points[i][k] for i in f) / len(f) for k in range(3)]
        groups.setdefault(key(*c), []).append(f)
    for k, own in groups.items():
        used = sorted({i for f in own for i in f})
        place = {i: n for n, i in enumerate(used)}
        bm = bmesh.new()
        verts = [bm.verts.new(points[i]) for i in used]
        for f in own:
            bm.faces.new([verts[place[i]] for i in f])
        m.add(bm, colors if pick(*k[:2], 9) > 0.07 else (0x5C6256,), shade=shade(k) * random.uniform(0.95, 1.05))


# 우물통이 뚫고 지나는 x. FOOT보다 위에서는 목이 동쪽으로 기운다. sim/src/rooms.rs의 NECK과 같아야 한다.
PIPE = (27.7, 36.3)
FOOT, LEAN = 36.0, math.tan(math.radians(25))
lean = lambda y: max(0.0, y - FOOT) * LEAN


def wall(col, row):
    west, low, step = col * 22.0, row * 20.0 - 2.0, 0.55

    def make(m):
        nx, ny = round(22 / step), round(20 / step)
        # 밑으로 갈수록 굴이 깊어진다.
        back = lambda x, y: -crag(x, y) - 1.1 * max(0.0, 1 - y / 46) + (0.9 if y > 50 else 0.0)
        grid = [(west + 22 * i / nx, low + 20 * j / ny) for j in range(ny + 1) for i in range(nx + 1)]
        points = [(x - west - 11, y - low - 10, back(x, y)) for x, y in grid]
        faces = [(a, a + 1, a + nx + 2, a + nx + 1) for j in range(ny) for i in range(nx) for a in [j * (nx + 1) + i] if not PIPE[0] < west + 22 * (i + 0.5) / nx - lean(low + 20 * (j + 0.5) / ny) < PIPE[1]]
        patches(m, points, faces, lambda x, y, z: cell(x + west + 11, y + low + 10)[:2], shade=lambda k: 0.98)
        for _ in range(3):
            x, y = random.uniform(-9, 9), random.uniform(0, 9)
            if not PIPE[0] - 2 < west + 11 + x < PIPE[1] + 2 + lean(low + 10 + y):
                root(m, [(x, y, -1.6), (x + 0.4, y - 1.2, 0.25), (x + random.uniform(-0.8, 0.8), y - 4, 0.15), (x + random.uniform(-1.6, 1.6), y - random.uniform(6, 9), 0.05)], random.uniform(0.12, 0.24))
    return make


def root(m, path, thick, sides=5):
    """끝으로 갈수록 가늘어지는 뿌리"""
    path = [Vector(p) for p in path]
    fine = [path[k].lerp(path[k + 1], t / 3) + noise.noise_vector(path[k] + Vector((t, 0, k))) * thick * 1.2 for k in range(len(path) - 1) for t in range(3)] + [path[-1]]
    rings = []
    for n, p in enumerate(fine):
        way = (fine[min(n + 1, len(fine) - 1)] - fine[max(n - 1, 0)]).normalized()
        side = way.cross(Vector((0.3, 0.2, 1))).normalized()
        up, r = way.cross(side), thick * (1 - 0.86 * n / (len(fine) - 1))
        rings.append([tuple(p + (side * math.cos(math.tau * k / sides) + up * math.sin(math.tau * k / sides)) * r) for k in range(sides)])
    points = [p for ring in rings for p in ring]
    faces = [(n * sides + k, n * sides + (k + 1) % sides, (n + 1) * sides + (k + 1) % sides, (n + 1) * sides + k) for n in range(len(rings) - 1) for k in range(sides)]
    m.add(solid(points, faces + [tuple(range(sides)), tuple((len(rings) - 1) * sides + k for k in range(sides))]), BARK)


def pipe(m):
    """우물통의 뒤쪽 절반. 단마다 나온 돌띠에 두레박 줄이 닳은 홈이 있다."""
    y, j = 0.0, 0
    while y < 11.9:
        belt = j % 6 == 0
        tall = 0.36 if belt else 0.5
        count = 11
        for k in range(count):
            a, b = (180 * (k + s + 0.5 * (j % 2)) / count for s in (0, 1))
            a, b = max(a, 0), min(b, 180)
            if b - a > 2 and (belt or random.random() > 0.045):
                inner = 4.02 if belt else 4.28 + random.uniform(-0.03, 0.05)
                m.add(curb((inner, 5.0), (y + 0.015, y + tall), (a + 0.25, b - 0.25), 0.02, 9), TRIM if belt else OLD, shade=random.uniform(0.84, 1.08))
        y += tall
        j += 1
    m.add(curb((4.6, 5.05), (0.0, 12.0), (0, 180), 0.0, 15), DARK)
    for x in (-4.5, 4.5):
        for n in range(5):
            m.add(rock(random.uniform(0.7, 1.2), 2.7, 1.1, 2, 11, 0.1, 0.0), STONE, (x, n * 2.4 - 0.1, 0.05), (0, random.uniform(0, 360), 0))


def shelf(seed):
    """밟는 턱. 닳은 판석이 깔렸고, 화면 쪽은 뜯긴 바위가 늘어진다."""
    def make(m):
        random.seed(seed)
        m.add(cube(4.0, 0.62, 12.0, 0), STONE, (0, -0.72, -1.3), shade=0.6)
        z = -7.3
        while z < 4.7:
            deep = min(random.uniform(1.0, 1.5), 4.86 - z)
            for a, b in split(-2, 2, random.choice((2, 3, 3)), 0.0):
                sunk = random.uniform(-0.03, 0.0)
                m.add(cube(b - a - 0.03, 0.2, deep - 0.03, 0.03), TRIM if random.random() < 0.2 else OLD, ((a + b) / 2, sunk - 0.2, z + deep / 2), shade=random.uniform(0.84, 1.1))
            z += deep
        # 앞턱: 위는 반듯하고 밑은 뜯겨 있다.
        for a, b in split(-2, 2, 3, 0.02):
            m.add(worn(cube(b - a, 0.5, 0.7, 0.07), 0.03, 2), TRIM, ((a + b) / 2, -0.52, 4.72), shade=random.uniform(0.9, 1.08))
        for row, (z, drop) in enumerate(((4.55, 0.55), (3.6, 1.0), (1.8, 1.25), (-0.6, 1.4), (-3.2, 1.5), (-5.8, 1.6))):
            for k in range(3):
                tall = drop + random.uniform(-0.15, 0.5)
                m.add(rock(random.uniform(1.6, 2.1), tall, random.uniform(1.4, 2.2), 2 if row < 2 else 1, 11, 0.12, 0.0), STONE, (-1.35 + 1.35 * k + random.uniform(-0.2, 0.2), -0.38 - tall, z), (0, random.uniform(-25, 25), 0), shade=1.0 - 0.07 * row)
        for _ in range(3):
            x = random.uniform(-1.8, 1.8)
            root(m, [(x, -0.3, 4.4), (x + 0.1, -0.7, 5.02), (x + random.uniform(-0.3, 0.3), -1.5, 4.95), (x + random.uniform(-0.5, 0.5), -random.uniform(1.9, 2.9), 4.8)], random.uniform(0.05, 0.1), 4)
    return make


def side(m):
    """굴의 양옆을 메운 바위기둥. 폭 4, 높이 12, 깊이 12."""
    step, w, h, d = 0.75, 2.0, 12.0, 6.0
    ring = [(-w, -d), (-w, d), (w, d), (w, -d)]
    loop = []
    for (a, b), (c, e) in zip(ring, ring[1:]):
        n = max(1, round(math.hypot(c - a, e - b) / step))
        loop += [(a + (c - a) * k / n, b + (e - b) * k / n) for k in range(n)]
    loop.append(ring[-1])
    n, rows = len(loop), round(h / step)
    points, along = [], 0.0
    for j in range(rows + 1):
        for k, (x, z) in enumerate(loop):
            # 위아래가 이어지도록 높이가 12m마다 되풀이된다.
            y = h * j / rows
            cut = 0.34 * abs(noise.noise(Vector((x * 0.8 + 9, math.sin(math.tau * y / h) * 2.1, z * 0.8 + math.cos(math.tau * y / h) * 2.1))))
            points.append((x * (1 - cut * 0.4 / w), y, z * (1 - cut * 2.4 / d)))
    faces = [(j * n + k, j * n + k + 1, (j + 1) * n + k + 1, (j + 1) * n + k) for j in range(rows) for k in range(n - 1)]
    patches(m, points, faces, lambda x, y, z: (*cell(x * 1.3 + z + 40, y)[:2], 0))


def brow(m):
    """동쪽 단들의 위를 덮은 바위 처마. 왼쪽 끝은 기운 목의 바위에 닿는다. 폭 25m."""
    w, step = 25.0, 0.7
    nx = round(w / step)
    section = [(13.0, 2.4), (11.0, 2.9), (9.0, 3.1), (7.2, 3.6), (5.4, 3.5), (3.8, 3.9), (2.4, 3.7), (1.2, 3.2), (0.4, 2.0), (0.0, 0.4), (0.2, -1.6), (0.6, -3.6), (1.0, -5.6), (1.6, -7.4)]
    points = []
    for i in range(nx + 1):
        x = w * i / nx
        for k, (y, z) in enumerate(section):
            jag = crag(x * 1.1 + 100, y * 1.4 + z + 60)
            points.append((x + max(0.0, y - 1.0) * -0.0, y + (0.5 * jag if k > 6 else 0.0) + 0.3 * noise.noise(Vector((x * 0.5, k, 1))), z - (0.7 * jag if k < 9 else 0.0)))
    n = len(section)
    faces = [(i * n + k, i * n + k + 1, (i + 1) * n + k + 1, (i + 1) * n + k) for i in range(nx) for k in range(n - 1)]
    patches(m, points, faces, lambda x, y, z: (*cell(x * 1.1 + 100, y * 1.4 + z + 60)[:2], 0))
    for _ in range(9):
        x, long = random.uniform(1, 24), random.uniform(1.2, 3.4)
        root(m, [(x, 2.0, 2.4), (x + 0.2, 0.4, 3.0), (x + random.uniform(-0.4, 0.4), -long * 0.5, 2.9), (x + random.uniform(-0.8, 0.8), -long, 2.7)], random.uniform(0.07, 0.16))


def lip(m):
    """기운 목의 두 바위벽. 원점은 서쪽 문의 밑동이고, 둘 다 위로 갈수록 동쪽으로 25도 기운다. 안쪽 면은 밟고 미끄러지는 상자보다 튀어나오지 않는다."""
    for foot, side, low, high, back in ((0.0, -1, 7.0, 11.5, lambda y: 1.5 + 0.12 * (y - 7)), (8.0, 1, 7.0, 17.0, lambda y: 1.5 + 1.1 * max(0.0, y - 7.5))):
        step, rows = 0.7, round((high - low) / 0.6)
        points, across = [], [-7.4 + 12.4 * k / 18 for k in range(19)]
        cuts = max(4, round(back(high) / 0.8))
        for j in range(rows + 1):
            t = j / rows
            y = low + (high - low) * t
            # 밑동은 뜯겨 나가 얇고 들쭉날쭉하다.
            deep = back(y) * (0.55 + 0.45 * min(1.0, 5 * t))
            loop = [(0.0, z) for z in across] + [(deep * k / cuts, 5.0) for k in range(1, cuts + 1)] + [(deep, z) for z in reversed(across[:-1:3])]
            for k, (d, z) in enumerate(loop):
                front = 18 <= k < 19 + cuts
                cut = crag(foot + y * LEAN + side * d + 300, y + 80) if front else 0.4 * crag(z * 1.2 + d + 200, y * 1.3 + 80 + side * 40)
                into = 0.0 if front else cut if k < 18 else -cut
                sag = -0.9 * abs(noise.noise(Vector((z * 0.7, d * 0.7, 3.0)))) if j == 0 else 0.0
                points.append((foot + y * LEAN + side * (d + into), y + sag, z - (0.7 * cut if front else 0.0)))
        n = len(loop)
        faces = [(j * n + k, j * n + (k + 1) % n, (j + 1) * n + (k + 1) % n, (j + 1) * n + k)[::side] for j in range(rows) for k in range(n)]
        faces += [tuple(range(n))[::-side], tuple(rows * n + k for k in range(n))[::side]]
        patches(m, points, faces, lambda x, y, z: (*(cell(x + 300, y + 80) if z > 3 else cell(z * 1.2 + 200, y * 1.3 + 80 + side * 40))[:2], 0))
        for z in (4.2, 1.6, -1.4, -4.4):
            x = foot + low * LEAN + side * random.uniform(0.7, 1.1)
            root(m, [(x, low + 1.0, z), (x + side * 0.1, low - 0.3, z + 0.2), (x + random.uniform(-0.3, 0.3), low - 1.1, z), (x + random.uniform(-0.4, 0.4), low - random.uniform(1.5, 2.6), z)], random.uniform(0.09, 0.18))


ROCK = [(f"WellRock{'LMS'[row]}{col}", wall(col, row), OPEN) for row in range(3) for col in range(4)]
BUILD = ROCK + [("WellPipe", pipe, OPEN), ("WellShelfA", shelf(3), OPEN), ("WellShelfB", shelf(8), OPEN), ("WellShelfC", shelf(15), OPEN), ("WellSide", side, OPEN), ("WellBrow", brow, OPEN), ("WellLip", lip, OPEN)]

if __name__ == "__main__":
    export(BUILD)
