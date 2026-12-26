"""매달린 탑 밑동과 예배당. 성의 심장 앞마당의 동쪽 절반과, 내려찍어 구르는 방들이 함께 쓴다. 둥근 탑을 썰어 낸 돌 테와 그 속의 네모난 방, 고리와 바닥쇠, 톱니를 새긴 쇠 활, 둑길과 다리를 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/stump.py -- \\
    game/assets/dressing/stump.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위, +z가 앞.
- 테와 뒷벽과 쇠 활은 원점이 굴대다. 안벽까지 10m이고 z는 -5에서 2까지다(sim/src/heart/slam.rs의 HALF, DEEP과 같아야 한다).
- 예배당은 안벽까지 5.5m고 z는 같다. 트인 것은 서쪽(-x)이 비었고, 동쪽이 트인 방은 게임이 반 바퀴 돌려 놓는다.
- 바닥 셋은 원점이 윗면의 가운데고 20 x 6이다. 사람이 딛는 면이라 2cm 넘게 튀어나오지 않는다.
- 둑길, 다리, 발코니의 원점도 윗면의 가운데다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import rock, solid, worn

OLD = BRICK + (0x5C6064, 0x6A6A66)
BRONZE = (0x9A6A34, 0x8A5C2C, 0xA87840)
RUST = (0x4A4440, 0x5A4A3E, 0x3E4148)
OAK = (0x5A4634, 0x4E3C2C, 0x665040)
HALF, ROUND = 10.0, 15.5
NORTH, SOUTH = -4.0, 2.0


def polar(r, t, z):
    return Vector((r * math.cos(t), r * math.sin(t), z))


def wedge(r, t, z, bevel=0.05, half=HALF):
    """r, t(라디안), z의 [처음, 끝]을 채운 돌. 네모난 방 속으로 들어온 귀퉁이는 안벽까지 밀어낸다."""
    reach = lambda t: half / max(abs(math.cos(t)), abs(math.sin(t)))
    out = lambda r, t: max(r, reach(t))
    if r[1] - max(reach(a) for a in (*t, sum(t) / 2)) < 0.12:
        return None
    jag = lambda: random.uniform(-0.02, 0.02)
    points = [polar(out(a, b) + jag(), b, c + jag()) for c in z for a, b in ((r[0], t[0]), (r[1], t[0]), (r[1], t[1]), (r[0], t[1]))]
    return solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)], bevel, 1)


def tower(m):
    """썰어 낸 탑의 단면과 둥근 바깥벽."""
    rows = 6
    tall = (ROUND - HALF) / rows
    for j in range(rows):
        low = HALF + j * tall
        count = round(math.tau * low / 1.45)
        for k in range(count):
            a, b = (math.tau * (k + s + 0.5 * (j % 2)) / count for s in (0.012, 0.988))
            face = SOUTH - 0.03 - random.uniform(0, 0.10) - (0.28 if j == rows - 1 and random.random() < 0.3 else 0)
            piece = wedge((low + 0.02, low + tall - 0.02), (a, b), (0.7, face))
            if piece and not (j == rows - 1 and random.random() < 0.13):
                m.add(piece, TRIM if j == rows - 1 else OLD, shade=random.uniform(0.82, 1.08))
    # 돌 틈의 어두운 속
    ring = 72
    edge = lambda t: HALF / max(abs(math.cos(t)), abs(math.sin(t))) + 0.02
    points = [p for k in range(ring) for t in (math.tau * k / ring,) for p in (polar(edge(t), t, SOUTH - 0.25), polar(ROUND - 0.25, t, SOUTH - 0.25))]
    m.add(bent(points, [(2 * k, 2 * k + 1, (2 * k + 3) % (2 * ring), (2 * k + 2) % (2 * ring)) for k in range(ring)]), DARK, shade=1.6)
    # 바깥벽. 큰 돌을 어긋나게 두른다.
    for j, (a, b) in enumerate(((-5.0, -3.2), (-3.2, -1.3), (-1.3, 0.7))):
        for k in range(44):
            s, e = (math.tau * (k + f + 0.5 * (j % 2)) / 44 for f in (0.01, 0.99))
            m.add(wedge((ROUND - 0.7, ROUND - random.uniform(0, 0.10)), (s, e), (a + 0.02, b - 0.02), 0.0), OLD, shade=random.uniform(0.8, 1.05))
    # 안벽의 모서리를 두른 쇠시리와 네 귀의 버팀돌
    for turn in range(4):
        path = [(-HALF, -HALF), (HALF, -HALF)]
        m.add(mould(path, [(-0.44, SOUTH - 0.2), (-0.40, SOUTH + 0.0), (-0.26, SOUTH + 0.07), (-0.10, SOUTH + 0.05), (-0.02, SOUTH - 0.05), (-0.02, SOUTH - 0.4)]), TRIM, tilt=(0, 0, 90 * turn), shade=1.12)


def horns(m):
    """테에 박은 청동 바늘 넷. 쇠 활의 톱니와 맞물려 얼마나 굴렀는지 보인다."""
    for turn in range(4):
        m.add(solid([(-0.75, 12.3, SOUTH), (0.75, 12.3, SOUTH), (0.16, 15.75, SOUTH), (-0.16, 15.75, SOUTH), (-0.42, 12.5, SOUTH + 0.26), (0.42, 12.5, SOUTH + 0.26), (0.05, 15.6, SOUTH + 0.22), (-0.05, 15.6, SOUTH + 0.22)],
                    [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), BRONZE, tilt=(0, 0, 90 * turn), shade=1.2)
        m.add(lathe([(0, 0), (0.62, 0), (0.62, 0.14), (0.44, 0.26), (0.2, 0.34), (0, 0.36)], 14, wear=0), BRONZE, Matrix.Rotation(math.radians(90 * turn), 3, "Z") @ Vector((0, 12.45, SOUTH)), (90, 0, 0), shade=1.05)


# ---- 뒷벽

BAY = 2.05


def back(m):
    """네 방향이 저마다 바닥인 뒷벽. 가운데에 큰 둥근 창이 뚫렸고, 방향마다 홍예로 두른 깊은 벽감이 셋씩 있다."""
    deep = NORTH - 0.75
    crown = lambda x: -HALF + 3.6 + math.sqrt(max(2.9 ** 2 - (abs(x) + 2.9 - BAY) ** 2, 0))
    def hole(x, y):
        if math.hypot(x, y) < 4.35:
            return True
        for turn in range(4):
            u, v = [(x, y), (y, -x), (-x, -y), (-y, x)][turn]
            for c in (-5.0, 0.0, 5.0):
                if abs(u - c) < BAY and -HALF < v < min(crown(u - c), -4.45 if c == 0 else 99):
                    return True
        return False
    y, j = -HALF, 0
    while y < HALF - 0.01:
        cuts = [-HALF + 1.25 * k + (0.62 if j % 2 else 0) for k in range(-1, 18)]
        for a, b in zip(cuts, cuts[1:]):
            a, b = max(a, -HALF), min(b, HALF)
            if b - a > 0.2 and not all(hole(x, y + t) for x in (a + 0.1, (a + b) / 2, b - 0.1) for t in (0.05, 0.5)):
                m.add(block(b - a - 0.02, 0.61, random.uniform(0.0, 0.07), 0.0, -0.5), OLD, ((a + b) / 2, y, NORTH - 0.12), shade=random.uniform(0.82, 1.06))
        y += 0.625
        j += 1
    # 벽감의 속. 옆은 어두운 돌이다.
    m.add(bent([(-HALF, -HALF, deep), (HALF, -HALF, deep), (HALF, HALF, deep), (-HALF, HALF, deep)], [(0, 1, 2, 3)]), DARK, shade=2.4)
    for turn in range(4):
        for c in (-5.0, 0.0, 5.0):
            low = c == 0
            r = 2.9
            path = [(x + c, y) for x, y in arch(BAY, -HALF, -HALF + (1.5 if low else 3.6), r if not low else BAY * 1.02, 7, 1 if low else 3)]
            for piece in stones(path, 0.0, 0.42, 0.20, 0.02):
                m.add(piece, TRIM, (0, 0, NORTH - 0.16), (0, 0, 90 * turn), shade=random.uniform(0.95, 1.12))
        for x in (-7.5, -2.5, 2.5, 7.5):
            m.add(shaft(x), TRIM, (0, 0, NORTH - 0.2), (0, 0, 90 * turn), shade=1.05)
    # 둥근 창의 테. 빛은 게임이 끼운다.
    ring = arc(0, 0, 3.7, 360, 0, 48)[:-1]
    for k, piece in enumerate(stones(arc(0, 0, 3.7, 360, 0, 32), 0.05, 0.72, 0.24)):
        m.add(piece, TRIM if k % 2 else OLD, (0, 0, NORTH - 0.18), shade=random.uniform(0.95, 1.1))
    m.add(mould(ring, [(0.66, 0.0), (0.66, 0.22), (0.76, 0.30), (0.86, 0.2), (0.88, -0.1)], True), TRIM, (0, 0, NORTH - 0.2), shade=1.1)


def shaft(x):
    bm = drum([(0.34, -HALF), (0.34, -HALF + 0.35), (0.24, -HALF + 0.55), (0.2, -HALF + 0.7), (0.2, -HALF + 3.2), (0.27, -HALF + 3.3), (0.2, -HALF + 3.4), (0.36, -HALF + 3.8), (0.36, -HALF + 3.95), (0.0, -HALF + 4.0)], 7, 0.9)
    bmesh.ops.translate(bm, vec=(x, 0, 0), verts=bm.verts)
    return bm


# ---- 바닥

def lay(m, cells, colors, thick=0.16, shade=(0.8, 1.1)):
    """(x0, x1, z0, z1)마다 윗면이 0인 판을 깐다."""
    m.add(cube(20.0, 0.1, 6.0, 0), DARK, (0, -0.2, -1.0), shade=1.8)
    for x0, x1, z0, z1 in cells:
        sunk = random.uniform(-0.022, 0.0)
        m.add(cube(x1 - x0 - 0.03, thick, z1 - z0 - 0.03, 0.025), colors if not isinstance(colors, dict) else colors[(round(x0 * 7) + round(z0 * 7)) % 2], ((x0 + x1) / 2, sunk - thick, (z0 + z1) / 2), (0, 0, 0), shade=random.uniform(*shade))


def flags(m):
    """예배실의 두 빛깔 판석"""
    lay(m, [(-10 + 1.25 * i, -8.75 + 1.25 * i, NORTH + 1.2 * j, NORTH + 1.2 * (j + 1)) for i in range(16) for j in range(5)], (0x7A7E84, 0x6C7078, 0x8A8C8E, 0x5E636C))


def planks(m):
    """서재의 넓은 마루"""
    cells = []
    for j in range(12):
        x = -10.0
        while x < 9.99:
            e = min(10.0, x + random.uniform(2.6, 5.4))
            e = 10.0 if 10.0 - e < 1.2 else e
            cells.append((x, e, NORTH + 0.5 * j, NORTH + 0.5 * (j + 1)))
            x = e
    lay(m, cells, OAK, 0.12, (0.85, 1.2))
    for x0, x1, z0, z1 in cells:
        for x in (x0 + 0.12, x1 - 0.12):
            m.add(cube(0.05, 0.008, 0.05, 0), IRON, (x, -0.004, (z0 + z1) / 2), shade=1.4)


def panels(m):
    """천장이던 우물반자. 이제는 이것도 밟는다."""
    m.add(cube(20.0, 0.1, 6.0, 0), OAK, (0, -0.16, -1.0), shade=0.55)
    for i in range(9):
        m.add(cube(0.34, 0.2, 6.0, 0.03), OAK, (-10 + 2.5 * i + (0.17 if i == 0 else -0.17 if i == 8 else 0), -0.2, -1.0), shade=random.uniform(1.0, 1.2))
    for z in (NORTH + 0.17, NORTH + 2.0, NORTH + 4.0, SOUTH - 0.17):
        for i in range(8):
            m.add(cube(2.16, 0.18, 0.34, 0.03), OAK, (-8.75 + 2.5 * i, -0.185, z), shade=random.uniform(1.0, 1.2))
    for i in range(8):
        for j in range(3):
            m.add(cube(1.5, 0.12, 1.1, 0.03), OAK, (-8.75 + 2.5 * i, -0.15, NORTH + 1.08 + 1.94 * j), shade=random.uniform(0.75, 0.95))
            m.add(lathe([(0, 0), (0.24, 0), (0.18, 0.02), (0, 0.03)], 8, wear=0), BRONZE, (-8.75 + 2.5 * i, -0.035, NORTH + 1.08 + 1.94 * j), shade=0.9)


# ---- 사람이 건드리는 것

def disc(m):
    """내려찍을 자리의 바닥쇠. 반지름 1.6이고, 숱하게 맞아 가운데가 우그러졌다."""
    m.add(lathe([(0, 0.0), (0.5, 0.004), (1.0, 0.016), (1.58, 0.022), (1.6, -0.05), (0, -0.05)], 36, wear=0), BRONZE, shade=0.85)
    for r in (1.46, 1.02, 0.5):
        m.add(mould(arc(0, 0, r, 0, 360, 36)[:-1], [(-0.05, 0.0), (-0.035, 0.035), (0.035, 0.035), (0.05, 0.0)], True), BRONZE, (0, 0.012, 0), (-90, 0, 0), shade=1.35)
    # 가운데로 모이는 여덟 개의 쐐기. 밑으로 꽂히는 화살처럼 보인다.
    for k in range(8):
        a = math.tau * k / 8
        points = [(0.60, 0.016, -0.05), (0.60, 0.016, 0.05), (0.96, 0.03, 0.19), (0.96, 0.03, -0.19)]
        m.add(solid(points + [(x, y + 0.03, z) for x, y, z in points], [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]), BRONZE, tilt=(0, math.degrees(a), 0), shade=1.5)
        m.add(lathe([(0, 0), (0.09, 0), (0.06, 0.045), (0, 0.055)], 8, wear=0), RUST, (1.24 * math.cos(a + 0.39), 0.012, 1.24 * math.sin(a + 0.39)), shade=1.3)


def ring(m):
    """덩굴을 매는 쇠고리. 원점은 고리의 가운데고 xy 면에 선다. 반지름 0.8에 묵은 덩굴이 감겼다."""
    loop = [(0.8 * math.cos(math.tau * k / 20), 0.8 * math.sin(math.tau * k / 20), 0) for k in range(21)]
    m.add(tube(loop, [0.13] * 21, 9, 1), RUST, shade=1.4)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        m.add(lathe([(0.15, -0.14), (0.2, -0.1), (0.2, 0.1), (0.15, 0.14)], 9, wear=0), BRONZE, (0.8 * math.cos(a), 0.8 * math.sin(a), 0), (0, 0, 45 + 90 * k), shade=1.1)
    green = (0x5E8A3C, 0x4C7434, 0x74A048)
    turn = [((0.8 + 0.19 * math.cos(s * 1.7)) * math.cos(s * 0.21), (0.8 + 0.19 * math.cos(s * 1.7)) * math.sin(s * 0.21), 0.19 * math.sin(s * 1.7)) for s in range(31)]
    m.add(tube(turn, [0.055] * 30 + [0.02], 5, 1), green)
    for s in range(1, 30, 2):
        p = turn[s]
        m.add(leaf(0.34, 0.2, 0.5, 0.2, 2), green, p, (random.uniform(-40, 40), random.uniform(0, 360), random.uniform(0, 360)), shade=random.uniform(0.9, 1.3))


def rail(m):
    """통 위에 걸린 쇠 활. 위에서 양쪽으로 30도에 걸쇠 자리가 하나씩 있다."""
    low, high, z = 15.95, 16.65, 1.1
    n, half = 44, 47
    at = lambda r, a, z: (r * math.sin(math.radians(a)), r * math.cos(math.radians(a)), z)
    for r0, r1, z0, z1, c, s in ((low, high, z, z + 0.5, RUST, 1.25), (high, high + 0.14, z - 0.12, z + 0.62, BRONZE, 0.8)):
        points = [at(r, -half + 2 * half * k / n, d) for k in range(n + 1) for r, d in ((r0, z0), (r1, z0), (r1, z1), (r0, z1))]
        m.add(solid(points, [(4 * k + i, 4 * k + (i + 1) % 4, 4 * k + 4 + (i + 1) % 4, 4 * k + 4 + i) for k in range(n) for i in range(4)] + [(0, 1, 2, 3), tuple(4 * n + i for i in range(4))]), c, shade=s)
    for k in range(31):
        a = -45 + 3 * k
        if abs(abs(a) - 30) > 2.5:
            m.add(cube(0.24, 0.3, 0.44, 0.03), RUST, at(low - 0.26, a, z + 0.25), (0, 0, -a), shade=1.05)
    for side in (-30, 30):
        # 걸쇠 자리. 등을 품은 청동 집게가 바늘을 문다.
        for lean in (-1, 1):
            m.add(solid([(lean * 0.34, -0.75, 0), (lean * 0.62, -0.2, 0), (lean * 0.95, 1.0, 0), (lean * 0.30, 1.0, 0), (lean * 0.34, -0.75, 0.62), (lean * 0.62, -0.2, 0.62), (lean * 0.95, 1.0, 0.62), (lean * 0.30, 1.0, 0.62)],
                        [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), BRONZE, at(low, side, z), (0, 0, -side), shade=1.2)
        m.add(lathe([(0.55, 0), (0.62, 0.05), (0.62, 0.2), (0.5, 0.26)], 16, wear=0), BRONZE, at(low + 1.35, side, z + 0.3), (90, 0, 0), shade=1.3)
    for a in (-44, -15, 15, 44):
        m.add(lathe([(0.12, 0), (0.3, 0.06), (0.3, 0.3), (0.12, 0.4)], 10, wear=0), RUST, at(high + 0.1, a, z + 0.25), shade=1.3)


# ---- 둑길과 다리

def split(low, high, count, gap):
    cuts = [low] + [low + (high - low) * (k + random.uniform(-0.2, 0.2)) / count for k in range(1, count)] + [high]
    return [(a + gap / 2, b - gap / 2) for a, b in zip(cuts, cuts[1:])]


def deck(long, wide, rough=0.02, hang=4.0, torn=(), curb=True):
    """원점이 윗면 가운데인 돌다리 한 칸. x로 long, z로 wide. torn의 쪽(-1 북, 1 남)은 고르지 않게 떨어져 나갔다."""
    def make(m):
        m.add(cube(long, 0.5, wide - 0.5, 0), DARK, (0, -0.72, 0), shade=2.2)
        rows = max(3, round(wide / 1.35))
        for j, (a, b) in enumerate(split(-wide / 2, wide / 2, rows, 0.0)):
            edge = -1 if j == 0 else 1 if j == rows - 1 else 0
            for s, e in split(-long / 2, long / 2, max(2, round(long / 1.5) + j % 2), 0.0):
                stick = random.uniform(0.0, 0.5) if edge in torn and edge else 0.0
                lo, hi = (a - (stick if edge < 0 else 0), b + (stick if edge > 0 else 0))
                trim = edge and curb
                m.add(worn(cube(e - s - 0.03, 0.42 if trim else 0.3, hi - lo - 0.03, 0.035), rough * 0.5, 2.0), TRIM if trim or random.random() < 0.2 else OLD, ((s + e) / 2, (-0.42 if trim else -0.3) - random.uniform(0, 0.022), (lo + hi) / 2), shade=random.uniform(0.78, 1.1))
        for side in (-1, 1):
            z = side * (wide / 2 - 0.12)
            for s, e in split(-long / 2, long / 2, 3, 0.03):
                m.add(cube(e - s, 0.5, 0.5, 0.03), OLD, ((s + e) / 2, -0.95, z - side * 0.12), shade=0.95)
            if side not in torn:
                m.add(mould([(-long / 2, 0), (long / 2, 0)], [(-0.70, 0.0), (-0.62, 0.12), (-0.48, 0.16), (-0.43, 0.05)]), TRIM, (0, 0, z + side * 0.1), (0, 0 if side > 0 else 180, 0))
        # 밑에 매달린 돌. 가운데일수록 깊다.
        nx, nz = max(2, round(long / 1.0)), max(2, round(wide / 1.2))
        for i in range(nx):
            for j in range(nz):
                far = 1 - max(abs(i - (nx - 1) / 2) / nx, abs(j - (nz - 1) / 2) / nz) * 1.5
                for k in range(int(far * random.uniform(0.8, hang) / 0.7 + random.random() * 0.8)):
                    m.add(worn(cube(long / nx - random.uniform(0.0, 0.2), 0.68, wide / nz - random.uniform(0, 0.2), 0), 0.05, 2), OLD, (-long / 2 + long * (i + 0.5) / nx, -1.9 - 0.7 * k, -wide / 2 + wide * (j + 0.5) / nz), shade=0.9 - 0.07 * k)
    return make


def ledge(m):
    """비탈의 끝을 받는 발코니. 5 x 4.7에 밑은 층층이 내민 받침돌이다. 북쪽 턱에는 놋쇠 띠를 둘러 내려설 데를 알린다."""
    deck(5.0, 4.7, hang=0.0)(m)
    m.add(cube(5.0, 0.10, 0.30, 0.02), BRONZE, (0, -0.075, -2.2), shade=1.35)
    for x in (-1.7, 0.0, 1.7):
        for k in range(4):
            m.add(cube(0.7 - 0.06 * k, 0.5, 4.2 - 0.95 * k, 0.05), TRIM if k == 0 else OLD, (x, -1.5 - 0.5 * k, -0.1 + 0.42 * k), shade=1.0 - 0.05 * k)


# ---- 눈의 둘레에 매달린 예배당

CHAPEL, SHELL = 5.5, 8.5


def chapel(gap):
    """둥근 후진을 썰어 낸 테. gap이면 서쪽 벽이 통째로 떨어져 나가, 방이 돌면 그리로 쏟아진다."""
    def make(m):
        gone = lambda t: gap and abs((t % math.tau) - math.pi) < math.pi / 4 - 0.02
        rows = 3
        tall = (SHELL - CHAPEL) / rows
        for j in range(rows):
            low = CHAPEL + j * tall
            count = round(math.tau * low / 1.5)
            for k in range(count):
                a, b = (math.tau * (k + s + 0.5 * (j % 2)) / count for s in (0.012, 0.988))
                if gone((a + b) / 2):
                    continue
                piece = wedge((low + 0.02, low + tall - 0.02), (a, b), (0.6, SOUTH - 0.03 - random.uniform(0, 0.12)), 0.05, CHAPEL)
                if piece:
                    m.add(piece, TRIM if j != 1 else OLD, shade=random.uniform(0.88, 1.12))
        ring = 48
        edge = lambda t: CHAPEL / max(abs(math.cos(t)), abs(math.sin(t))) + 0.02
        points = [p for k in range(ring) for t in (math.tau * k / ring,) for p in (polar(edge(t), t, SOUTH - 0.3), polar(SHELL - 0.2, t, SOUTH - 0.3))]
        m.add(bent(points, [(2 * k, 2 * k + 1, (2 * k + 3) % (2 * ring), (2 * k + 2) % (2 * ring)) for k in range(ring) if not gone(math.tau * (k + 0.5) / ring)]), DARK, shade=1.6)
        for j, (a, b) in enumerate(((-5.0, -2.2), (-2.2, 0.6))):
            for k in range(28):
                s, e = (math.tau * (k + f + 0.5 * (j % 2)) / 28 for f in (0.01, 0.99))
                if not gone((s + e) / 2):
                    m.add(wedge((SHELL - 0.6, SHELL - random.uniform(0, 0.12)), (s, e), (a + 0.02, b - 0.02), 0.0, CHAPEL), OLD, shade=random.uniform(0.8, 1.05))
        # 안벽의 모서리를 두른 쇠시리와, 창살 밑의 낮은 난간. 벽이 있는 면에만 두른다.
        for turn in range(4):
            if gap and turn == 3:
                continue
            m.add(mould([(-CHAPEL, -CHAPEL), (CHAPEL, -CHAPEL)], [(-0.40, SOUTH - 0.2), (-0.36, SOUTH), (-0.24, SOUTH + 0.07), (-0.10, SOUTH + 0.05), (-0.02, SOUTH - 0.05), (-0.02, SOUTH - 0.4)]), TRIM, tilt=(0, 0, 90 * turn), shade=1.14)
        if gap:
            # 떨어져 나간 벽의 이 빠진 두 끝과, 휘어 나온 쇠심
            for side in (-1, 1):
                for k in range(5):
                    m.add(rock(*(random.uniform(0.35, 0.7) for _ in range(3)), 2), OLD, (-CHAPEL - 0.35 - 0.4 * (k % 2), side * (CHAPEL + 0.5 + 0.35 * (k % 3)), 1.4 - 1.35 * k), (random.uniform(0, 90), random.uniform(0, 90), 0), shade=random.uniform(0.8, 1.0))
                for z in (-3.2, -0.6, 1.1):
                    m.add(tube([(-CHAPEL + 0.3, side * (CHAPEL + 0.4), z), (-CHAPEL - 0.7, side * (CHAPEL + 0.2), z + 0.1), (-CHAPEL - 1.3, side * (CHAPEL - 0.35), z)], [0.06, 0.03], 5, 3), RUST, shade=1.3)
    return make


def apse(m):
    """예배당의 뒷벽. 가운데에 큰 창이 설 자리를 비우고 양쪽에 뾰족한 벽감을 냈다."""
    deep = NORTH - 0.55
    m.add(bent([(-CHAPEL, -CHAPEL, deep), (CHAPEL, -CHAPEL, deep), (CHAPEL, CHAPEL, deep), (-CHAPEL, CHAPEL, deep)], [(0, 1, 2, 3)]), DARK, shade=2.6)
    m.add(bent([(-CHAPEL - 0.5, -CHAPEL - 0.5, NORTH - 0.98), (-CHAPEL - 0.5, CHAPEL + 0.5, NORTH - 0.98), (CHAPEL + 0.5, CHAPEL + 0.5, NORTH - 0.98), (CHAPEL + 0.5, -CHAPEL - 0.5, NORTH - 0.98)], [(0, 1, 2, 3)]), DARK, shade=1.5)
    def hole(x, y):
        if abs(x) < 0.8 and -3.0 < y < 2.6 - 0.9 * abs(x):
            return True
        return abs(abs(x) - 3.7) < 1.05 and -CHAPEL < y < 0.6 - 1.1 * abs(abs(x) - 3.7)
    y, j = -CHAPEL, 0
    while y < CHAPEL - 0.01:
        cuts = [-CHAPEL + 1.1 * k + (0.55 if j % 2 else 0) for k in range(-1, 12)]
        for a, b in zip(cuts, cuts[1:]):
            a, b = max(a, -CHAPEL), min(b, CHAPEL)
            if b - a > 0.2 and not all(hole(x, y + t) for x in (a + 0.1, (a + b) / 2, b - 0.1) for t in (0.08, 0.6)):
                m.add(block(b - a - 0.02, 0.67, random.uniform(0.0, 0.08), 0.0, -0.4), OLD, ((a + b) / 2, y, NORTH - 0.12), shade=random.uniform(0.84, 1.1))
        y += 0.6875
        j += 1
    for side in (-1, 1):
        # 벽감의 안쪽 벽. 석상의 등 뒤가 검은 구멍으로 보이지 않게 한다.
        m.add(cube(2.4, 6.4, 0.1, 0), OLD, (side * 3.7, -CHAPEL, NORTH - 0.5), shade=0.62)
        for piece in stones([(x + side * 3.7, y) for x, y in arch(1.05, -CHAPEL, -0.9, 1.6, 6, 3)], 0.0, 0.34, 0.2, 0.02):
            m.add(piece, TRIM, (0, 0, NORTH - 0.16), shade=random.uniform(0.98, 1.14))
        # 창 곁의 다발기둥과 천장으로 뻗는 갈비
        m.add(drum([(0.3, -CHAPEL), (0.3, -CHAPEL + 0.4), (0.18, -CHAPEL + 0.6), (0.18, 1.7), (0.28, 1.85), (0.18, 1.98), (0.32, 2.3), (0.32, 2.45), (0.0, 2.5)], 7, 0.9), TRIM, (side * 2.15, 0, NORTH - 0.12), shade=1.08)
        m.add(bar([(side * 2.15, 2.3), (side * 1.9, 3.7), (side * 1.1, 4.8), (0, CHAPEL)], 0.24, 0.0, 0.3), TRIM, (0, 0, NORTH - 0.1), shade=1.1)
        m.add(bar([(side * 2.15, 2.3), (side * 2.6, 3.6), (side * 3.6, 4.7), (side * CHAPEL, CHAPEL)], 0.24, 0.0, 0.3), TRIM, (0, 0, NORTH - 0.1), shade=1.1)


def pavement(m):
    """예배당의 바닥 한 면. 가운데로 갈수록 닳은 마름모 무늬 판석이다."""
    m.add(cube(2 * CHAPEL, 0.1, 6.0, 0), DARK, (0, -0.2, -1.0), shade=1.8)
    for i in range(8):
        for j in range(4):
            m.add(cube(2 * CHAPEL / 8 - 0.03, 0.16, 1.47, 0.025), (0x8A8C8E, 0x7A7E84) if (i + j) % 2 else (0x5E6470, 0x666C78), (-CHAPEL + 2 * CHAPEL * (i + 0.5) / 8, random.uniform(-0.02, 0) - 0.16, NORTH + 1.5 * (j + 0.5)), shade=random.uniform(0.9, 1.15))


def ballast(m):
    """무거운 예배당의 테에 두른 쇠띠와 추. 혼자 힘으로는 꿈쩍하지 않아 보여야 한다. 서쪽은 비었다."""
    span = math.pi * 0.72
    for low, high, z0, z1 in ((SHELL - 0.12, SHELL + 0.04, -4.3, -3.4), (SHELL - 0.12, SHELL + 0.04, -0.6, 0.3), (6.7, 7.35, SOUTH - 0.12, SOUTH + 0.16)):
        n = 30
        points = [polar(r, -span + 2 * span * k / n, z) for k in range(n + 1) for r, z in ((low, z0), (high, z0), (high, z1), (low, z1))]
        m.add(solid(points, [(4 * k + i, 4 * k + (i + 1) % 4, 4 * k + 4 + (i + 1) % 4, 4 * k + 4 + i) for k in range(n) for i in range(4)] + [(0, 1, 2, 3), tuple(4 * n + i for i in range(4))]), RUST, shade=1.35)
    for k in range(9):
        t = -span * 0.92 + 2 * span * 0.92 * k / 8
        at = polar(7.03, t, SOUTH + 0.1)
        # 쇠추를 단 못머리. 네모난 납덩이가 띠를 문다.
        m.add(cube(1.0, 1.15, 0.42, 0.10), IRON, at - Vector((0.575 * math.cos(t + math.pi / 2) * 0, 0, 0)) - Vector((0, 0.575, 0)), (0, 0, 0), shade=1.7)
        m.add(lathe([(0, 0), (0.26, 0), (0.22, 0.1), (0, 0.14)], 10, wear=0), BRONZE, at + Vector((0, 0, 0.2)), (90, 0, 0), shade=1.25)


def porch(m):
    """예배당 앞의 문간. 4 x 13이고 가운데보다 조금 북쪽에 바닥문이 드나드는 우물이 있다. 원점은 우물의 가운데 윗면이다."""
    north, south = -4.1, 8.9
    for x0, x1, z0, z1 in ((-2, 2, north, -1.8), (-2, 2, 1.8, south), (-2, -1.2, -1.8, 1.8), (1.2, 2, -1.8, 1.8)):
        nx, nz = max(1, round((x1 - x0) / 1.3)), max(1, round((z1 - z0) / 1.25))
        for i in range(nx):
            for j in range(nz):
                w, d = (x1 - x0) / nx, (z1 - z0) / nz
                m.add(worn(cube(w - 0.03, 0.4, d - 0.03, 0.035), 0.012, 2.0), TRIM if (i + j) % 3 == 0 else OLD, (x0 + w * (i + 0.5), -0.4 - random.uniform(0, 0.02), z0 + d * (j + 0.5)), shade=random.uniform(0.84, 1.12))
    m.add(mould([(-1.2, -1.8), (1.2, -1.8), (1.2, 1.8), (-1.2, 1.8)], [(0.0, -0.5), (0.0, 0.02), (0.14, 0.035), (0.2, 0.0)], True), BRONZE, tilt=(-90, 0, 0), shade=1.3)
    # 우물의 벽과, 밑으로 갈수록 좁아지는 받침
    for x, z, w, d in ((-1.6, 0, 0.78, 3.6), (1.6, 0, 0.78, 3.6), (0, -2.95, 3.96, 2.2), (0, 5.35, 3.96, 7.0)):
        for k in range(4):
            m.add(worn(cube(w, 0.68, d - 0.02 * k, 0.04), 0.03, 1.5), OLD, (x, -1.1 - 0.7 * k, z), shade=1.0 - 0.06 * k)
    for x in (-1.3, 0, 1.3):
        for k in range(3):
            m.add(cube(0.6 - 0.05 * k, 0.45, 0.8 - 0.22 * k, 0.05), TRIM, (x, -0.9 - 0.45 * k, south - 0.1 - 0.1 * k), shade=1.05)


OPEN = {"wall": False, "deep": 0.9}
BUILD = [
    ("StumpTower", tower, OPEN), ("StumpHorns", horns, {"wall": False, "deep": 0.4}), ("StumpBack", back, {"deep": 0.9, "wall": False}),
    ("StumpFlags", flags, {"wall": False, "deep": 0.3}), ("StumpPlanks", planks, {"wall": False, "deep": 0.3}), ("StumpPanels", panels, {"wall": False, "deep": 0.3}),
    ("StrikeDisc", disc, {"wall": False, "deep": 0.12}), ("VineRing", ring, {"wall": False, "deep": 0.3}), ("ToothRail", rail, {"wall": False, "deep": 0.5}),
    ("Causeway", deck(4.83, 13.6, 0.05, 0.6, (-1, 1), False), OPEN), ("BankDeck", deck(4.0, 6.7, 0.02, 3.4, (1,)), OPEN), ("BankLedge", ledge, OPEN),
    ("ChapelRing", chapel(True), OPEN), ("ChapelWhole", chapel(False), OPEN), ("ChapelApse", apse, {"deep": 0.6, "wall": False}), ("ChapelFloor", pavement, {"wall": False, "deep": 0.3}),
    ("ChapelIron", ballast, {"wall": False, "deep": 0.4}), ("ChapelPorch", porch, OPEN),
]

if __name__ == "__main__":
    export(BUILD)
