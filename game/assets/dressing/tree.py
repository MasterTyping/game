"""참사회당을 뚫고 자란 큰 나무. 줄기의 토막과 굵은 가지, 가지가 떠받친 무너진 돌바닥, 바람이 새는 옹이, 기둥이 부러져 나간 자리, 벽을 두른 돌의자를 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/tree.py -- \\
    game/assets/dressing/tree.glb [미리보기.png] [만들 모형 이름 ...]

- 줄기는 한 변이 10m인 네모난 상자를 덮는다. 토막의 원점은 밑의 가운데이고 위아래 끝은 네 쪽이 같아 90도씩 돌려 쌓는다.
- TreeDeck의 원점은 윗면의 가운데다. 크기는 이름의 뒤에 적은 폭 곱하기 깊이이고 게임이 조금씩 늘인다.
- TreeLimb은 원점에서 +y로 뻗고 길이가 1이다. TreeKnot은 +z를 보고, TreeSocket의 원점은 바닥이다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from well import *

WOOD = (0x57493C, 0x62544A, 0x4B3F36, 0x6B5D4F)
SPLIT = (0x7A664C, 0x6E5A44)
HALF_WIDE = 5.2


def edge(t):
    """줄기의 네모난 상자를 모서리만 둥글려 덮는 반지름"""
    c, s = abs(math.cos(t)), abs(math.sin(t))
    return HALF_WIDE / (c ** 6 + s ** 6) ** (1 / 6)


def ridges(t, y, seed):
    """세로로 갈라진 껍질의 두께(0~1). 비틀리며 오른다."""
    u = t * 5.4 + 0.10 * y + 0.5 * noise.noise(Vector((t * 1.4, y * 0.12, seed)))
    around = Vector((math.cos(u / 5.4) * 6.4, math.sin(u / 5.4) * 6.4, y * 0.13 + seed * 7))
    return (1.0 - min(1.0, abs(noise.noise(around)) * 2.6)) * 0.6 + 0.4 * (0.5 + 0.5 * noise.noise(around * 2.3))


def hide(m, points, wide, rows, deep, flip=False):
    """points를 이은 껍질. 골이 깊을수록 어둡게 칠하고 점마다 매끄럽게 잇는다."""
    bm = bmesh.new()
    verts = [bm.verts.new(p) for p in points]
    for j in range(rows):
        for i in range(wide):
            f = (j * wide + i, j * wide + (i + 1) % wide, (j + 1) * wide + (i + 1) % wide, (j + 1) * wide + i)
            bm.faces.new([verts[k] for k in (f[::-1] if flip else f)])
    first, faces = len(m.bm.verts), len(m.bm.faces)
    m.add(bm, WOOD[:1])
    m.bm.verts.index_update()
    m.bm.faces.ensure_lookup_table()
    for f in m.bm.faces[faces:]:
        for l in f.loops:
            k = l.vert.index - first
            tone = (0.34 + 0.95 * deep[k]) * (1 + 0.22 * noise.noise(Vector(points[k]) * 0.35))
            l[m.paint] = tuple(c * tone for c in l[m.paint][:3]) + (1,)


def trunk(tall, seed, foot=False, top=False):
    def make(m):
        wide, rows = 148, round(tall / 0.62)
        points, deep = [], []
        for j in range(rows + 1):
            y = tall * j / rows
            ends = min(1.0, (min(y, tall - y) if not foot else tall - y) / 1.6) if not (top and y > tall / 2) else 1.0
            for i in range(wide):
                t = math.tau * i / wide
                rough = ridges(t, y, seed)
                seam = 0.55 + 0.25 * math.cos(16 * t)
                d = seam + (rough - seam) * ends
                # 여덟 줄기가 한데 엉겨 자란 굵은 골. 토막의 끝에서는 네 쪽이 같다.
                lobe = max(0.0, math.cos(8 * t + ends * (0.9 * math.sin(y * 0.24 + seed) + 0.5 * math.sin(3 * t + seed)))) ** 0.7
                r = edge(t) + 0.42 * d + 0.42 * lobe - 0.10
                d = min(0.999, d * (0.45 + 0.55 * lobe))
                if foot:
                    # 여덟 갈래 뿌리로 벌어진다.
                    r += (1.0 * math.exp(-y / 1.2) + 0.35 * math.exp(-y / 4.0)) * (0.35 + 0.65 * max(0.0, math.cos(4 * t + 0.6)) ** 2)
                points.append((r * math.cos(t), y, -r * math.sin(t)))
                deep.append(max(0.0, min(0.999, d)))
        hide(m, points, wide, rows, deep)
        if foot:
            for k in range(13):
                t = math.tau * (k + random.uniform(-0.25, 0.25)) / 13
                out = Vector((math.cos(t), 0, math.sin(t)))
                turn = out.cross(Vector((0, 1, 0))) * random.uniform(-0.6, 0.6)
                r = edge(-t)
                long = random.uniform(3.0, 5.6)
                root(m, [tuple(out * (r - 0.4) + Vector((0, 1.0, 0))), tuple(out * (r + 1.0) + Vector((0, 0.24, 0))), tuple(out * (r + long * 0.55) + turn * 1.4 + Vector((0, 0.10, 0))), tuple(out * (r + long) + turn * 3.4 + Vector((0, -0.12, 0)))], random.uniform(0.34, 0.6), 7)
        if top:
            m.add(cube(9.4, 0.4, 9.4, 0), WOOD, (0, tall - 0.5, 0), shade=0.6)
    return make


def branch(m, path, thick, thin, sides=9, seed=0.0, shade=1.0):
    """마디지고 뒤틀린 가지"""
    path = [Vector(p) for p in path]
    fine = [path[k].lerp(path[k + 1], t / 4) for k in range(len(path) - 1) for t in range(4)] + [path[-1]]
    points, deep = [], []
    for n, p in enumerate(fine):
        way = (fine[min(n + 1, len(fine) - 1)] - fine[max(n - 1, 0)]).normalized()
        side = way.cross(Vector((0.31, 0.2, 0.93))).normalized()
        up = way.cross(side)
        f = n / (len(fine) - 1)
        for k in range(sides):
            a = math.tau * k / sides
            d = 0.5 + 0.5 * noise.noise(Vector((math.cos(a) * 2.2, math.sin(a) * 2.2, n * 0.45 + seed)))
            r = (thick + (thin - thick) * f) * (0.8 + 0.42 * d)
            points.append(tuple(p + (side * math.cos(a) + up * math.sin(a)) * r))
            deep.append(min(0.999, 0.2 + 0.8 * d))
    hide(m, points, sides, len(fine) - 1, deep, True)
    m.add(solid(points[-sides:], [tuple(range(sides))]), SPLIT, shade=0.8)


def limb(m):
    """줄기에서 뻗은 굵은 가지. 게임이 길이만 늘이므로 옆으로만 뒤튼다."""
    branch(m, [(0, -0.06, 0), (0.10, 0.22, -0.08), (-0.06, 0.5, 0.05), (0.05, 0.78, -0.03), (0, 1.0, 0)], 0.92, 0.5, 11, 2.0)
    for x, y, z, s in ((0.62, 0.34, 0.3, 0.4), (-0.6, 0.58, 0.1, 0.34), (0.1, 0.2, 0.75, 0.36)):
        m.add(rock(s * 1.6, 0.05, s * 1.6, 2, 8, 0.1, 0.0), WOOD, (x, y, z), shade=0.8)


def deck(w, d, seed, step=1.35):
    """가지가 떠받친 돌바닥 조각. 가장자리의 돌은 닳고 어긋났지만 밟는 자리를 모두 덮는다."""
    def make(m):
        random.seed(seed)
        x0, z0 = w / 2, d / 2
        m.add(cube(w - 0.5, 0.3, d - 0.5, 0), STONE, (0, -0.55, 0), shade=0.55)
        rows = max(2, round(d / step))
        for r, (a, b) in enumerate(split(-z0, z0, rows, 0.0)):
            count = max(2, round(w / (step * 1.25)) + r % 2)
            cells = split(-x0, x0, count, 0.0)
            for n, (s, e) in enumerate(cells):
                rim = r in (0, rows - 1) or n in (0, len(cells) - 1)
                west = s + (random.uniform(-0.14, 0.1) if n == 0 else 0.0)
                east = e + (random.uniform(-0.1, 0.14) if n == len(cells) - 1 else 0.0)
                north = a + (random.uniform(-0.14, 0.1) if r == 0 else 0.0)
                south = b + (random.uniform(-0.1, 0.14) if r == rows - 1 else 0.0)
                tall = random.uniform(0.3, 0.46) if rim else 0.26
                sunk = random.uniform(-0.025, 0.004)
                m.add(worn(cube(east - west - 0.03, tall, south - north - 0.03, 0.035), 0.022 if rim else 0.008, 2.5), TRIM if random.random() < 0.22 else OLD, ((west + east) / 2, sunk - tall, (north + south) / 2), shade=random.uniform(0.82, 1.1))
        # 밑에서 뜯겨 매달린 돌들. 안쪽일수록 깊다.
        for i in range(max(3, round(w / 1.5))):
            for j in range(max(2, round(d / 1.7))):
                nx, nz = max(3, round(w / 1.5)), max(2, round(d / 1.7))
                u, v = (i + 0.5) / nx * 2 - 1, (j + 0.5) / nz * 2 - 1
                deep = 0.35 + 0.75 * (1 - max(abs(u), abs(v)) ** 2) + random.uniform(0, 0.35)
                m.add(rock(w / nx * 1.15, deep, d / nz * 1.15, 2, 10, 0.12, 0.0), STONE, (u * x0 * 0.92, -0.36 - deep, v * z0 * 0.92), (0, random.uniform(-20, 20), 0), shade=random.uniform(0.62, 0.85))
        # 바닥을 움켜쥔 가지들. 가운데 밑에서 모서리로 벌어져 턱을 타고 오른다.
        for sx, sz in ((-1, -1), (1, -1), (-1, 1), (1, 1), (0, 1), (0, -1), (1, 0), (-1, 0)):
            if random.random() < 0.72 or sx * sz:
                ex, ez = (sx * (x0 + 0.02) if sx else random.uniform(-0.5, 0.5) * x0), (sz * (z0 + 0.02) if sz else random.uniform(-0.5, 0.5) * z0)
                thick = random.uniform(0.2, 0.3) * min(w, d) ** 0.5 / 2.4
                branch(m, [(0, -1.5, 0), (ex * 0.5, -1.35, ez * 0.5), (ex * 0.94, -0.75, ez * 0.94), (ex * 1.03, -0.26, ez * 1.03), (ex * 0.95, 0.015, ez * 0.95), (ex * 0.72, 0.02, ez * 0.74)], thick, 0.045, 6, seed + sx * 3 + sz)
        for _ in range(round((w + d) / 3)):
            a = random.choice((0, 1))
            x, z = (random.uniform(-x0, x0) * 0.9, random.choice((-1, 1)) * (z0 + 0.04)) if a else (random.choice((-1, 1)) * (x0 + 0.04), random.uniform(-z0, z0) * 0.9)
            long = random.uniform(0.9, 2.6)
            root(m, [(x * 0.96, -0.3, z * 0.96), (x, -0.55, z), (x + random.uniform(-0.2, 0.2), -0.4 - long * 0.5, z), (x + random.uniform(-0.4, 0.4), -0.4 - long, z + random.uniform(-0.2, 0.2))], random.uniform(0.04, 0.09), 4)
        for _ in range(round(w * d / 9)):
            m.add(rock(random.uniform(0.25, 0.7), 0.035, random.uniform(0.2, 0.6), 1, 8, 0.2, 0.0), MOSS, (random.uniform(-0.92, 0.92) * x0, 0.0, random.uniform(-0.92, 0.92) * z0), (0, random.uniform(0, 180), 0))
    return make


def knot(m):
    """바람이 새어 나오는 옹이. 살아 있는 껍질이 입술처럼 말려 있고 안은 캄캄하다."""
    m.add(lathe([(0, -1.5), (1.05, -1.3), (1.3, -0.4), (1.36, 0.1), (0, -0.9)], 18, wear=0), DARK, tilt=(90, 0, 0))
    for ring, (r, z, thick) in enumerate(((1.45, 0.1, 0.34), (1.86, -0.02, 0.42), (2.32, -0.22, 0.4))):
        turns = 26
        loop = []
        for k in range(turns + 1):
            a = math.tau * k / turns
            wob = 1 + 0.10 * noise.noise(Vector((math.cos(a) * 1.4, math.sin(a) * 1.4, ring * 5)))
            loop.append((r * wob * math.cos(a), r * 1.16 * wob * math.sin(a), z + 0.12 * noise.noise(Vector((math.cos(a) * 2, math.sin(a) * 2, 9 + ring)))))
        branch(m, loop, thick, thick, 8, ring * 3.0, 1.0)
    for k in range(9):
        a = math.tau * (k + random.uniform(-0.3, 0.3)) / 9
        branch(m, [(2.1 * math.cos(a), 2.4 * math.sin(a), 0.0), (2.9 * math.cos(a + 0.1), 3.3 * math.sin(a + 0.1), -0.15), (3.7 * math.cos(a + 0.25), 4.6 * math.sin(a + 0.25), -0.45)], 0.3, 0.05, 6, k)


def socket(m):
    """기둥이 부러져 나간 자리. 둥근 받침만 남고 가운데가 비어 있다. 원점은 바닥이다."""
    m.add(lathe([(1.12, 0.0), (1.66, 0.0), (1.66, 0.10), (1.56, 0.17), (1.30, 0.17), (1.18, 0.12), (1.12, 0.02)], 28, wear=0.012), TRIM, shade=1.15)
    m.add(lathe([(0, 0.012), (1.14, 0.012), (1.14, 0.03), (0, 0.03)], 24, wear=0), DARK)
    for k in range(12):
        t = 30 * k + random.uniform(-5, 5)
        if k not in (2, 3, 7):
            m.add(worn(curb((1.12, 1.44), (0.14, random.uniform(0.2, 0.34)), (t - 11, t + 11), 0.03), 0.02), OLD, shade=random.uniform(0.85, 1.1))
    # 기둥의 골이 새겨진 네 줄이 가운데를 가리킨다.
    for k in range(4):
        m.add(cube(0.12, 0.05, 0.5, 0.01), TRIM, tuple(at(0.74, 0.02, 45 + 90 * k)), (0, 45 + 90 * k + 90, 0))


def bench(torn):
    """참사회의 돌의자 18도. 세 단을 올라 낮은 등받이에 닿는다. 원점은 방의 축이고 +x를 가운데로 편다."""
    def make(m):
        low, high = -9.0, 9.0
        for n, (r, y) in enumerate(((20.6, 0.45), (21.8, 0.9), (23.0, 1.35))):
            for a, b in split(low, high, 5 - n % 2, 0.0):
                lost = torn and random.random() < 0.24
                rise = y - (0.16 if lost else random.uniform(0.0, 0.02))
                m.add(curb((r + random.uniform(0, 0.03), r + 1.3 if n < 2 else 24.4), (rise - 0.24, rise), (a + 0.05, b - 0.05), 0.018), TRIM if n != 1 else OLD, shade=random.uniform(0.86, 1.08))
                m.add(curb((r + 0.12, r + 1.2), (0.0, rise - 0.24), (a + 0.03, b - 0.03), 0.01), OLD, shade=0.72)
        # 등받이의 막힌 홍예들
        for k in range(6):
            a, b = low + 3 * k, low + 3 * k + 3
            tall = 3.3 if not torn else 3.3 - random.choice((0.0, 0.5, 1.1, 1.5))
            y = 1.35
            while y < tall - 0.1:
                h = min(0.42, tall - y)
                m.add(curb((24.3 + random.uniform(0, 0.05), 25.0), (y + 0.01, y + h), (a + 0.05, b - 0.05), 0.016), OLD, shade=random.uniform(0.85, 1.05))
                y += h
            for t in (a + 0.25, b - 0.25):
                p = at(24.24, 1.35, t)
                m.add(lathe([(0, 0), (0.12, 0), (0.12, 0.12), (0.07, 0.2), (0.07, 1.05), (0.13, 1.2), (0, 1.2)], 7, wear=0), TRIM, tuple(p))
        if not torn:
            m.add(sweep([(24.15, 3.3), (25.05, 3.3), (25.05, 3.42), (24.6, 3.56), (24.15, 3.46)], (low, high), 5), TRIM)
        else:
            for _ in range(7):
                m.add(rock(random.uniform(0.3, 0.8), random.uniform(0.2, 0.45), random.uniform(0.3, 0.7), 2, 9), OLD, tuple(at(random.uniform(19.4, 21.4), 0.0, random.uniform(low, high))), (0, random.uniform(0, 360), 0))
    return make


def heave(m):
    """뿌리가 밀어 올린 판석들. 반지름 2.6이고 발에 걸리지 않게 낮다."""
    for r, count in ((0.5, 3), (1.35, 7), (2.2, 11)):
        for k in range(count):
            t = 360 * (k + random.uniform(-0.2, 0.2)) / count
            lift = 0.17 * (1 - r / 2.7) + random.uniform(0.0, 0.035)
            c = at(r, lift - 0.24, t)
            m.add(worn(cube(random.uniform(0.7, 0.92), 0.24, random.uniform(0.62, 0.8), 0.03), 0.02), OLD, tuple(c), (random.uniform(-3, 3), t + 90 + random.uniform(-12, 12), -5 * (r > 1)), shade=random.uniform(0.82, 1.08))
    for k in range(5):
        t = math.tau * (k + random.uniform(-0.3, 0.3)) / 5
        root(m, [(0.2 * math.cos(t), 0.06, 0.2 * math.sin(t)), (1.1 * math.cos(t), 0.2, 1.1 * math.sin(t)), (2.1 * math.cos(t + 0.3), 0.08, 2.1 * math.sin(t + 0.3)), (3.0 * math.cos(t + 0.4), -0.1, 3.0 * math.sin(t + 0.4))], random.uniform(0.1, 0.17), 5)


BUILD = [
    ("TreeFoot", trunk(13.0, 1, True), OPEN), ("TreeMid", trunk(13.0, 2), OPEN), ("TreeTop", trunk(10.3, 3, top=True), OPEN),
    ("TreeLimb", limb, OPEN), ("TreeDeckA", deck(7.5, 7.0, 4), OPEN), ("TreeDeckB", deck(7.5, 7.0, 9), OPEN), ("TreeDeckS", deck(5.0, 5.0, 6), OPEN), ("TreeCrown", deck(12.0, 12.0, 12, 1.7), OPEN),
    ("TreeKnot", knot, OPEN), ("TreeSocket", socket, {"wall": False, "deep": 0.2}), ("TreeBench", bench(False), OPEN), ("TreeBenchTorn", bench(True), OPEN), ("TreeHeave", heave, {"wall": False, "deep": 0.25}),
]

if __name__ == "__main__":
    export(BUILD)
