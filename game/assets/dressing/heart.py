"""성의 심장 층의 소품 16종. 무너진 옥좌의 성에 남은 것과, 구름 도둑이 훔쳐 모은 것들이다. 만드는 법과 실행하는 법은 kit.py의 머리말에 있다."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
sys.path.insert(0, str(Path(__file__).parents[1]))
from kit import *
from gothic import arc, arch, foils, peak

DUST = (0x3C3848, 0x7A7484, 0xAEA8AC)

GOLD = paint("metal", 0x24161C, 0x7C5C2E, 0xC6A262)
BRASS = paint("metal", 0x1E1620, 0x5E4A2E, 0xA88C58)
STEEL = paint("metal", 0x14161E, 0x3E4654, 0x8E98A6)
STONE = paint("stone", 0x383248, 0x7C7486, 0xBAB0AC, over=DUST, amount=0.07)
MARBLE = paint("stone", 0x4C465C, 0x9A92A0, 0xD2C8BE, over=DUST, amount=0.05)
WOOD = paint("wood", 0x1A1016, 0x4E3222, 0x94704A)
PLUM = paint("cloth", 0x1C0A20, 0x5A2038, 0x9C5058)
NIGHT = paint("cloth", 0x0E1026, 0x263052, 0x5C6C90)
VIOLET = paint("cloth", 0x181028, 0x44305E, 0x82689A)
# 붉은 위험 표시와 헷갈리지 않게 바닥에 까는 것은 남보라다.
INDIGO = paint("cloth", 0x100A1E, 0x2A1E3C, 0x54426A)
TEAL = paint("cloth", 0x0E1C26, 0x2C5058, 0x74968C)
LINEN = paint("cloth", 0x4A4048, 0x988872, 0xCEBE9C)
FRINGE = paint("rope", 0x3A2424, 0x86663A, 0xC0A468)
LACE = paint("cloth", 0x3C2824, 0x866838, 0xC0A464)
WAX = paint("ceramic", 0x6A5458, 0xC4AE8A, 0xE4D8B8)
PAGE = paint("paper", 0x54443E, 0xAE986E, 0xD8C8A0)
FLAME = paint("glow", 0xF08A30, 0xFFD060, 0xFFF2BC)
MOON = paint("glow", 0x5A7090, 0x90A8BC, 0xCCD8DC)
SHEEN = paint("glow", 0x7C94AA, 0x9CB2C0, 0xC0CED2)
MINT = paint("glow", 0x2A7C78, 0x5CB4A0, 0xB8E0C8)
EMBER = paint("glow", 0xC83420, 0xF88030, 0xFFDC78)
WATER = paint("glow", 0x2450C0, 0x4C98EC, 0xC0E8F8)
SPROUT = paint("leaf", 0x246040, 0x68B040, 0xD0E070)
CHINA = paint("metal", 0x10181E, 0x2E4648, 0x7C9A8C)
RUBY = paint("glass", 0x3A0A1E, 0x8C1E38, 0xD87078)
CLAY = paint("stone", 0x2E1C20, 0x7A4630, 0xBC8058, over=DUST, amount=0.22)
ROCK = paint("stone", 0x1E2432, 0x4C586A, 0x98A4B2, over=DUST, amount=0.20)
WITHERED = paint("leaf", 0x2A2420, 0x66583A, 0xA2946A)
MIRROR = paint("glow", 0x1C2638, 0x46607A, 0x8CA4B4)
INK = paint("cloth", 0x0C0818, 0x1A1430, 0x3A3058)


def put(bm, at=(0, 0, 0), tilt=(0, 0, 0), size=(1, 1, 1)):
    """묶음 안의 제자리로 옮긴다. add의 at과 tilt는 묶음 전체에 쓴다."""
    layers(bm)
    turn = Matrix.Identity(4)
    for angle, axis in zip(tilt, "XYZ"):
        turn = Matrix.Rotation(math.radians(angle), 4, axis) @ turn
    bm.transform(Matrix.Translation(at) @ turn @ Matrix.Diagonal((*size, 1)))
    if size[0] * size[1] * size[2] < 0:
        # 거울처럼 뒤집으면 앞뒤도 바뀐다.
        bmesh.ops.reverse_faces(bm, faces=bm.faces)
    return bm


def brick(w, h, d, bevel=0.008, axis=0):
    """box보다 삼각형이 적은 상자(44개). 책처럼 여럿이 쌓이는 것에 쓴다."""
    x, z = w / 2, d / 2
    points = [(-x, 0, -z), (x, 0, -z), (x, 0, z), (-x, 0, z), (-x, h, -z), (x, h, -z), (x, h, z), (-x, h, z)]
    return grained(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], min(bevel, min(w, h, d) * 0.3), 1), axis)


def prism(outline, thick, bevel=0.01):
    """xy 평면의 윤곽에 z 두께를 준 판."""
    n = len(outline)
    points = [(x, y, z) for z in (-thick / 2, thick / 2) for x, y in outline]
    return grained(solid(points, [tuple(range(n)), tuple(range(n, 2 * n)), *((k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n))], bevel, 1))


def foil(r, thick=0.02, count=4):
    """네 잎이나 세 잎 모양의 판."""
    return prism(foils(0, 0, r, count, 0.46 if count == 4 else 0.52, 3, 45 if count == 4 else 90), thick, 0)


def lancet(half, foot, spring, thick, steps=5):
    """뾰족아치 모양의 판."""
    return prism(arch(half, foot, spring, half * 1.5, steps), thick, 0.004)


def ball(rx, ry, rz, detail=2, wear=0.0):
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=detail, radius=1)
    for v in bm.verts:
        v.co = Vector((v.co.x * rx, v.co.y * ry, v.co.z * rz))
    return worn(grained(bm), wear)


def spiral(r0, r1, turns, size, sides=5):
    """xy 평면의 소용돌이 관."""
    n = int(turns * 9)
    return tube([((r0 + (r1 - r0) * k / n) * math.cos(math.tau * turns * k / n), (r0 + (r1 - r0) * k / n) * math.sin(math.tau * turns * k / n), 0) for k in range(n + 1)], size, sides, 1)


def fluted(profile, flutes=10, deep=0.08):
    bm = lathe(profile, flutes * 4, 0, 0.004)
    for v in bm.verts:
        a = math.atan2(v.co.z, v.co.x)
        k = 1 - deep * abs(math.sin(flutes * a / 2)) ** 0.7
        v.co.x, v.co.z = v.co.x * k, v.co.z * k
    return bm


def gem(r, tall):
    return lathe([(0.001, 0), (r, tall * 0.55), (r * 0.6, tall), (0, tall)], 6, 0, 0)


def bead(points, r, m, coat):
    for p in points:
        m.add(ball(r, r, r, 1), coat, at=p)


def tassel(m, at, tall=0.2, r=0.035, coat=LACE):
    x, y, z = at
    m.add(ball(r * 0.9, r * 0.9, r * 0.9, 2), GOLD, at=at)
    m.add(lathe([(r * 1.25, y - tall), (r * 1.05, y - tall * 0.6), (r * 0.62, y - tall * 0.22), (r * 0.5, y)], 10, 0, 0.003), coat, at=(x, 0, z))
    m.add(hoop(r * 0.6, 0.016, 0.008, 10, 0), GOLD, at=(x, y - tall * 0.24, z))


# ---- 촛대. 불꽃의 자리는 dressing/heart.rs의 FLAMES와 같다.

CANDLES = [0.17, 0.24, 0.12, 0.20, 0.15]


def candle(m, at, tall, r=0.034):
    x, y, z = at
    m.add(lathe([(r * 1.1, 0), (r, tall * 0.4), (r * 0.95, tall - 0.012), (r * 0.7, tall), (r * 0.5, tall - 0.012), (0, tall - 0.012)], 10, 0, 0.003), WAX, at=at)
    for k in range(4):
        a = k * 1.7 + x * 9
        out, down = r * 1.02, tall * random.uniform(0.3, 0.85)
        m.add(tube([(out * math.sin(a) * 0.8, tall, out * math.cos(a) * 0.8), (out * math.sin(a), tall - 0.02, out * math.cos(a)), (out * math.sin(a), tall - down, out * math.cos(a))], [0.007, 0.009, 0.014], 5, 2), WAX, at=at)
    m.add(tube([(0, tall - 0.02, 0), (0.003, tall + 0.03, 0)], 0.004, 4, 1), INK, at=at)
    m.add(lathe([(0.001, 0), (0.017, 0.022), (0.013, 0.055), (0, 0.10)], 7, 0, 0), FLAME, at=(x, y + tall + 0.015, z))


def candelabra(m):
    for k in range(3):
        a = k * 120
        m.add(tube([(0, 0.26, 0.03), (0, 0.22, 0.14), (0, 0.08, 0.22), (0, 0.05, 0.31), (0, 0.085, 0.33)], [0.036, 0.036, 0.028, 0.03, 0.012], 7, 5), GOLD, tilt=(0, a, 0))
        m.add(ball(0.045, 0.036, 0.055, 2), GOLD, tilt=(0, a, 0), at=(0.31 * math.sin(math.radians(a)), 0.034, 0.31 * math.cos(math.radians(a))))
        m.add(put(leaf(0.17, 0.12, bend=0.9, fold=0.4), (0, 0.25, 0.05), (20, 0, 0)), GOLD, tilt=(0, a + 60, 0))
    m.add(lathe(rounded([(0.03, 0.14), (0.085, 0.20), (0.10, 0.25), (0.05, 0.31), (0.035, 0.36), (0.060, 0.41), (0.034, 0.46)]), 16, 0, 0.002), GOLD)
    m.add(fluted([(0.034, 0.45), (0.040, 0.66), (0.030, 0.92)], 6, 0.2), GOLD)
    m.add(lathe(rounded([(0.03, 0.90), (0.07, 0.95), (0.075, 0.99), (0.035, 1.04), (0.028, 1.16), (0.055, 1.22), (0.085, 1.27), (0.05, 1.33), (0.028, 1.39), (0.03, 1.52)]), 16, 0, 0.002), GOLD)
    bead([(0.078 * math.sin(k * math.tau / 8), 0.97, 0.078 * math.cos(k * math.tau / 8)) for k in range(8)], 0.017, m, RUBY)
    for k, tall in enumerate(CANDLES):
        a = 72 * k
        s, c = math.sin(math.radians(a)), math.cos(math.radians(a))
        m.add(tube([(0, 1.25, 0.06), (0, 1.14, 0.17), (0, 1.12, 0.30), (0, 1.24, 0.42), (0, 1.40, 0.44)], [0.026, 0.021, 0.019, 0.017, 0.022], 7, 5), GOLD, tilt=(0, a, 0))
        m.add(put(spiral(0.012, 0.075, 1.5, [0.007, 0.013]), (0, 1.245, 0.20), (0, 90, 0)), GOLD, tilt=(0, a, 0))
        m.add(put(leaf(0.13, 0.075, bend=1.1, fold=0.4), (0, 1.17, 0.35), (-40, 0, 0)), GOLD, tilt=(0, a, 0))
        m.add(lathe([(0.012, 0), (0.05, 0.015), (0.085, 0.045), (0.090, 0.055), (0.045, 0.045), (0.040, 0.075), (0, 0.075)], 12, 0, 0.002), GOLD, at=(0.44 * s, 1.395, 0.44 * c))
        candle(m, (0.44 * s, 1.46, 0.44 * c), tall)
        for side in (-0.06, 0.06):
            m.add(gem(0.016, 0.075), MOON, at=(0.44 * s + side * c, 1.335, 0.44 * c - side * s))
        # 팔 사이로 늘어진 구슬 줄
        b = math.radians(a + 36)
        for t in (-0.34, 0, 0.34):
            r = 0.355 if t == 0 else 0.375
            m.add(ball(0.013, 0.013, 0.013, 1), MOON, at=(r * math.sin(b + t), 1.27 + abs(t) * 0.24, r * math.cos(b + t)))
    m.add(lathe([(0.012, 1.50), (0.06, 1.515), (0.10, 1.55), (0.105, 1.56), (0.05, 1.55), (0.042, 1.58), (0, 1.58)], 14, 0, 0.002), GOLD)
    candle(m, (0, 1.57, 0), 0.28, 0.040)


# ---- 책 더미

COVERS = [PLUM, NIGHT, VIOLET, TEAL, paint("cloth", 0x3A1A28, 0x8C4A2C, 0xD8A060)]


def book(m, w, h, d, coat, at, tilt):
    """누운 책. 책등은 +z를 보고 x로 길다."""
    lid = 0.014
    for y in (0, h - lid):
        m.add(put(brick(w, lid, d, 0.004), (0, y, 0)), coat, at=at, tilt=tilt)
    m.add(put(brick(w - 0.03, h - 2 * lid, d - 0.025, 0.004), (0, lid, -0.004)), PAGE, at=at, tilt=tilt)
    m.add(put(lathe([(h * 0.5, -w / 2), (h * 0.5, w / 2)], 10, 0, 0), (0, h / 2, d / 2 - 0.006), (0, 0, 90), (0.98, 1, 0.30)), coat, at=at, tilt=tilt)
    for x in (-0.36, -0.24, 0.24, 0.36):
        m.add(put(brick(0.016, h * 0.96, 0.02, 0.004), (x * w, h * 0.02, d / 2 + h * 0.11)), GOLD, at=at, tilt=tilt)
    for x in (-1, 1):
        m.add(put(prism([(0, 0), (0.055, 0), (0, 0.055)], 0.006, 0), (x * (w / 2 + 0.002), h, -d / 2 - 0.002), (90, 0, 0), (-x, 1, 1)), GOLD, at=at, tilt=tilt)


def book_stacks(m):
    def pile(x, z, count, turn, big):
        y = 0
        for k in range(count):
            w, h, d = random.uniform(0.40, 0.54) * big, random.uniform(0.065, 0.125), random.uniform(0.29, 0.37) * big
            book(m, w, h, d, COVERS[(k * 3 + count) % 5], (x + random.uniform(-0.03, 0.03), y, z + random.uniform(-0.025, 0.025)), (0, turn + random.uniform(-19, 19), 0))
            y += h
        return y
    top = pile(-0.36, 0, 10, 6, 1.05)
    low = pile(0.28, 0.10, 5, -14, 1.0)
    candle(m, (-0.42, top, 0.02), 0.13, 0.045)
    m.add(lathe([(0.07, 0), (0.085, 0.012), (0.04, 0.016), (0, 0.016)], 12, 0, 0.004), WAX, at=(-0.42, top - 0.002, 0.02))
    # 펼친 책
    at, tilt = (0.27, low, 0.11), (12, -24, 0)
    m.add(put(brick(0.56, 0.014, 0.34, 0.004)), COVERS[0], at=at, tilt=tilt)
    for side in (-1, 1):
        arch = [(0, 0.022), (0.05, 0.062), (0.12, 0.066), (0.20, 0.046), (0.262, 0.030), (0.262, 0.012), (0, 0.012)]
        m.add(put(prism(arch, 0.31, 0), size=(side, 1, 1)), PAGE, at=at, tilt=tilt)
        for row in range(6):
            m.add(put(brick(0.15 - 0.04 * (row == 5), 0.003, 0.010, 0), (side * 0.13, 0.0625, -0.11 + row * 0.042), (0, 0, -side * 9)), INK, at=at, tilt=tilt)
    m.add(put(tube([(0, 0.05, -0.15), (0.01, 0.056, 0.10), (0.03, 0.02, 0.19), (0.02, -0.12, 0.21), (0.04, -0.20, 0.20)], [0.010, 0.010], 4, 4)), PLUM, at=at, tilt=tilt)
    # 기대어 선 책 둘과 엎어 놓은 책
    book(m, 0.46, 0.09, 0.32, TEAL, (0.64, 0.16, 0.03), (90, 0, 104))
    book(m, 0.42, 0.07, 0.30, PLUM, (0.74, 0.15, 0.07), (90, 6, 116))
    for side in (-1, 1):
        m.add(put(brick(0.24, 0.016, 0.36, 0.005), (side * 0.085, 0.105, 0), (0, 0, -side * 48)), VIOLET, at=(-0.02, 0, 0.42), tilt=(0, 28, 0))
        m.add(put(brick(0.21, 0.035, 0.33, 0.004), (side * 0.070, 0.082, 0), (0, 0, -side * 48)), PAGE, at=(-0.02, 0, 0.42), tilt=(0, 28, 0))
    for k in range(5):
        m.add(put(brick(0.17, 0.004, 0.23, 0)), PAGE, at=(random.uniform(-0.7, 0.75), 0.002 + k * 0.004, random.uniform(0.30, 0.50)), tilt=(random.uniform(-2, 2), random.uniform(0, 180), 0))


# ---- 원소를 가둔 단지. 유리는 dressing/heart.rs의 JARS가 비눗방울 재질로 씌운다.

def jar(m, at, r, tilt=(0, 0, 0)):
    """반지름 r의 둥근 유리를 감싸는 놋쇠 우리. 유리의 가운데는 바닥에서 1.18r 위다."""
    def add(bm, coat):
        m.add(bm, coat, at=at, tilt=tilt)
    add(lathe([(r * 0.80, 0), (r * 0.84, r * 0.07), (r * 0.62, r * 0.17), (r * 0.52, r * 0.24), (r * 0.60, r * 0.34), (0, r * 0.34)], 20, 0, 0.003), BRASS)
    for k in range(3):
        a = 120 * k + 30
        add(put(ball(r * 0.13, r * 0.10, r * 0.16, 2), (r * 0.76 * math.sin(math.radians(a)), r * 0.06, r * 0.76 * math.cos(math.radians(a))), (0, a, 0)), GOLD)
        # 옆에서 본 유리를 따라 휜 살
        rib = [(0, r * (1.18 - 1.05 * math.cos(t)), r * 1.05 * math.sin(t)) for t in (math.pi * (0.17 + 0.66 * n / 8) for n in range(9))]
        add(put(tube(rib, r * 0.045, 5, 1), tilt=(0, a, 0)), GOLD)
    add(put(hoop(r * 1.02, r * 0.10, r * 0.05, 24, 0.001), (0, r * 1.02, 0)), GOLD)
    add(lathe(rounded([(r * 0.55, r * 2.04), (r * 0.60, r * 2.14), (r * 0.46, r * 2.22), (r * 0.42, r * 2.36), (r * 0.50, r * 2.42), (r * 0.30, r * 2.54), (r * 0.10, r * 2.60)], 2), 16, 0, 0.002), BRASS)
    add(put(hoop(r * 0.13, r * 0.06, r * 0.05, 14, 0), (0, r * 2.74, 0), (90, 0, 0)), GOLD)
    add(rivets([(r * 0.58 * math.sin(k * math.tau / 6), r * 2.14, r * 0.58 * math.cos(k * math.tau / 6)) for k in range(6)], r * 0.05, [(math.sin(k * math.tau / 6), 0, math.cos(k * math.tau / 6)) for k in range(6)]), GOLD)
    # 끈에 달린 꼬리표
    add(tube([(r * 0.42, r * 2.28, r * 0.2), (r * 0.62, r * 2.05, r * 0.62), (r * 0.45, r * 1.72, r * 0.98)], r * 0.02, 4, 4), FRINGE)
    add(put(prism([(-0.5, -0.6), (0.5, -0.6), (0.5, 0.35), (0.25, 0.6), (-0.25, 0.6), (-0.5, 0.35)], 0.05, 0), (r * 0.45, r * 1.52, r * 1.04), (-8, 14, 8), (r * 0.38, r * 0.40, r * 0.5)), PAGE)


def element_jars(m):
    # 천을 덮은 궤짝 위의 큰 단지, 앞에 선 둘, 쓰러진 하나
    m.add(brick(0.78, 0.30, 0.56, 0.02), WOOD, at=(-0.18, 0, -0.10))
    for x in (-0.52, 0.16):
        m.add(brick(0.07, 0.315, 0.58, 0.012), BRASS, at=(x, -0.003, -0.10))
    m.add(brick(0.66, 0.02, 0.60, 0.008), PLUM, at=(-0.18, 0.312, -0.09), tilt=(0, 4, 0))
    m.add(cloth(0.62, 0.20, 4, 0.02, (18, 5), 0.03), PLUM, at=(-0.18, 0.325, 0.22), tilt=(0, 4, 0))
    m.add(brick(0.64, 0.022, 0.012, 0.003), LACE, at=(-0.18, 0.305, 0.225), tilt=(0, 4, 0))
    at = (-0.18, 0.33, -0.10)
    jar(m, at, 0.30)
    for k in range(3):
        path = [(0.17 * (1 - t / 13) * math.cos(t * 0.75 + k * 2.09) + 0.0, 0.20 + t * 0.028, 0.17 * (1 - t / 13) * math.sin(t * 0.75 + k * 2.09)) for t in range(12)]
        m.add(tube(path, [0.012, 0.026, 0.006], 6, 2), MINT, at=at)
    at = (0.44, 0, 0.14)
    jar(m, at, 0.225, (0, 40, 0))
    for k in range(9):
        a = k * 40
        far = 0.04 + 0.05 * (k % 3) / 2
        m.add(leaf(0.24 - far, 0.11, bend=-0.4, fold=0.3, round=0.35), EMBER, at=(at[0] + far * math.sin(math.radians(a)), 0.13, at[2] + far * math.cos(math.radians(a))), tilt=(-80, a, 0))
    at = (0.02, 0, 0.40)
    jar(m, at, 0.165, (0, -25, 0))
    m.add(ball(0.10, 0.045, 0.10, 2, 0.006), WATER, at=(at[0], 0.12, at[2]))
    for k in range(4):
        a, y = k * 1.9, 0.19 + k * 0.03
        m.add(lathe([(0.001, 0), (0.022, 0.018), (0.018, 0.034), (0, 0.070)], 8, 0, 0), WATER, at=(at[0] + 0.05 * math.sin(a), y, at[2] + 0.05 * math.cos(a)))
    at, tilt = (-0.72, 0.17, 0.20), (0, 0, 76)
    jar(m, at, 0.17, tilt)
    for k in range(6):
        m.add(put(leaf(0.13, 0.075, bend=0.5, fold=0.3), (0, 0.12 + 0.03 * (k % 3), 0), (-45, k * 60, 0)), SPROUT, at=at, tilt=tilt)


# ---- 벨벳 휘장. 원점이 봉의 가운데이고 아래로 늘어진다.

def velvet_drape(m):
    tall, wide = 2.9, 1.5
    m.add(tube([(-0.95, 0, 0.10), (0.95, 0, 0.10)], 0.035, 10, 1), GOLD)
    for side in (-1, 1):
        m.add(put(lathe(rounded([(0.04, 0), (0.075, 0.03), (0.035, 0.07), (0.065, 0.12), (0.05, 0.17), (0.004, 0.23)], 3), 12, 0, 0), (side * 0.93, 0, 0.10), (0, 0, -90 * side)), GOLD)
        m.add(brick(0.05, 0.05, 0.14, 0.01), GOLD, at=(side * 0.82, -0.03, 0.05))
        m.add(brick(0.10, 0.20, 0.03, 0.01), GOLD, at=(side * 0.82, -0.11, 0.015))
    for k in range(9):
        m.add(hoop(0.042, 0.022, 0.014, 12, 0), GOLD, at=((k - 4) * 0.175, -0.006, 0.10), tilt=(0, 0, 90))

    def gather(bm, x, y, narrow):
        """끈으로 묶은 자리로 천을 모은다."""
        for v in bm.verts:
            near = math.exp(-((v.co.y - y) / (0.75 if v.co.y > y else 0.42)) ** 2)
            v.co.x += (x + (v.co.x - x) * narrow - v.co.x) * near
            v.co.z *= 1 + near * 0.9
        return bm
    for side in (-1, 1):
        sheet = put(cloth(wide * 0.56, tall, 5, 0.055, (32, 16), 0.05), (side * wide * 0.27, 0, 0))
        m.add(gather(sheet, side * 0.62, -1.75, 0.25), PLUM, at=(0, -0.05, 0.10))
        # 천 끝의 금빛 술
        lace = put(cloth(wide * 0.56, 0.09, 5, 0.055, (32, 1), 0.02), (side * wide * 0.27, -tall + 0.03, 0.008), size=(1, 1, 1.35))
        m.add(gather(lace, side * 0.62, -1.75, 0.25), LACE, at=(0, -0.05, 0.10))
        m.add(hoop(0.115, 0.07, 0.025, 18, 0.004), GOLD, at=(side * 0.62, -1.80, 0.10), tilt=(0, 0, side * 14), size=(1, 1, 0.95))
        m.add(rope([(side * 0.60, -1.80, 0.23), (side * 0.52, -1.95, 0.26), (side * 0.50, -2.10, 0.25)], 0.014, 6, 5), FRINGE)
        tassel(m, (side * 0.50, -2.12, 0.25), 0.26, 0.045)
    # 위에 겹친 짙은 휘장과 가장자리 술
    for k in range(3):
        x = (k - 1) * 0.52
        rows = 7
        rings = [[(x + (u - 0.5) * 0.62, -0.03 - (t / rows) * (0.16 + 0.40 * math.sin(math.pi * u)), 0.185 + 0.05 * math.sin(math.pi * u) * math.sin(t * 2.3 + 0.6) + k % 2 * 0.012) for u in (n / 12 for n in range(13))] for t in range(rows + 1)]
        bm = bmesh.new()
        grain, _, _ = layers(bm)
        rows = [[bm.verts.new(p) for p in ring] for ring in rings]
        for j, row in enumerate(rows):
            for n, v in enumerate(row):
                v[grain] = (v.co.y, v.co.x, math.sin(j * 2.3 + 0.6))
        for a, b in zip(rows, rows[1:]):
            for n in range(12):
                bm.faces.new((a[n], b[n], b[n + 1], a[n + 1]))
        m.add(bm, NIGHT)
        m.add(tube([(p[0], p[1], p[2] + 0.004) for p in rings[-1][::2]], 0.017, 6, 3), LACE)
        for n in range(1, 12):
            p = rings[-1][n]
            m.add(lathe([(0.017, -0.075), (0.010, 0)], 5, 0, 0), LACE, at=(p[0], p[1], p[2] + 0.004))
        m.add(foil(0.080, 0.02), GOLD, at=(x, -0.27, 0.262), tilt=(-8, 0, 0))


# ---- 기사의 흉상

def knight_bust(m):
    # 여덟 모 받침. 면마다 뾰족한 벽감을 팠다.
    m.add(box(0.66, 0.12, 0.66, 0.025, 0.010, 3), STONE)
    m.add(hexed([(0.29, 0.12), (0.29, 0.16), (0.24, 0.22), (0.225, 0.28), (0.225, 0.70), (0.25, 0.76), (0.30, 0.82), (0.30, 0.88)], 8, 0.012, 0.004), STONE)
    for k in range(8):
        a = k * 45
        m.add(lancet(0.062, 0.33, 0.55, 0.012), INK, at=(0.226 * math.sin(math.radians(a)), 0, 0.226 * math.cos(math.radians(a))), tilt=(0, a, 0))
        frame = [(x, y, 0) for x, y in arch(0.068, 0.32, 0.55, 0.102, 4)]
        m.add(tube(frame, 0.012, 5, 1), STONE, at=(0.232 * math.sin(math.radians(a)), 0, 0.232 * math.cos(math.radians(a))), tilt=(0, a, 0))
    m.add(lathe([(0.17, 0.88), (0.15, 0.95), (0.08, 1.00), (0.10, 1.06)], 16, 0, 0.004), STONE)
    # 돌로 새긴 가슴. 비바람에 닳았다.
    chest = ball(0.27, 0.24, 0.175, 4, 0.006)
    for v in chest.verts:
        v.co.z += max(0, v.co.z) * 0.35 * max(0, 1 - abs(v.co.x) * 6)
        if v.co.y < 0:
            v.co.x *= 1 + v.co.y * 1.7
    m.add(chest, MARBLE, at=(0, 1.22, 0))
    for k, r in enumerate((0.155, 0.135, 0.118)):
        m.add(hoop(r, 0.055, 0.018, 24, 0.003), MARBLE, at=(0, 1.385 + k * 0.042, 0))
    for k in range(3):
        plate = ball(0.150 - k * 0.012, 0.115, 0.150 - k * 0.008, 3)
        bmesh.ops.delete(plate, geom=[f for f in plate.faces if f.calc_center_median().y < -0.02], context="FACES")
        m.add(plate, MARBLE, at=(-0.285 - k * 0.035, 1.29 - k * 0.055, 0), tilt=(0, 0, 24 + k * 16))
    # 떨어져 나간 오른쪽 어깨
    m.add(rock(0.17, 0.20, 0.22, 3, 9, 0.16, 0), MARBLE, at=(0.22, 1.18, 0), tilt=(0, 20, -20))
    m.add(lathe(rounded([(0.115, 1.49), (0.135, 1.54), (0.150, 1.64), (0.150, 1.75), (0.105, 1.85), (0.001, 1.885)], 3), 26, 0, 0.003), MARBLE)
    visor = lathe(rounded([(0.110, 1.475), (0.142, 1.53), (0.168, 1.60), (0.166, 1.655)], 3), 48, 0, 0)
    bmesh.ops.delete(visor, geom=[f for f in visor.faces if f.calc_center_median().z < -0.01 or len(f.verts) > 4], context="FACES")
    for v in visor.verts:
        # 콧날이 선다.
        v.co.z *= 1 + 0.42 * max(0, 1 - abs(v.co.x) * 6.5) * max(0, 1 - abs(v.co.y - 1.60) * 5.5)
    m.add(visor, MARBLE)
    m.add(hoop(0.150, 0.060, 0.016, 30, 0.002), MARBLE, at=(0, 1.745, 0))
    m.add(hoop(0.152, 0.042, 0.008, 30, 0), INK, at=(0, 1.688, 0))
    m.add(brick(0.024, 0.075, 0.03, 0.006, 1), MARBLE, at=(0, 1.655, 0.158))
    for side in (-1, 1):
        for k in range(8):
            a = side * (0.40 + 0.17 * (k % 4))
            m.add(brick(0.008, 0.030, 0.012, 0, 1), INK, at=(0.166 * math.sin(a), 1.590 - 0.046 * (k // 4), 0.166 * math.cos(a) * (1.04 if k % 4 == 0 else 1)), tilt=(0, math.degrees(a), 0))
    # 부러진 볏과, 발치에 떨어진 조각
    for k in range(5):
        t = k / 6
        m.add(rock(0.05, 0.07 + 0.03 * math.sin(k * 2.1), 0.08, 2, 8, 0.1, 0), MARBLE, at=(0, 1.83 + 0.04 * math.sin(math.pi * (0.2 + t)), 0.10 - 0.26 * t))
    for at, w in (((0.36, 0, 0.30), 0.20), ((0.20, 0, 0.42), 0.12), ((-0.38, 0, 0.32), 0.14)):
        m.add(rock(w, w * 0.7, w * 0.85, 2, 9, 0.14), MARBLE, at=at, tilt=(0, w * 900, 0))


# ---- 금띠 두른 항아리와 공작 깃

def gilded_urn(m):
    m.add(box(0.42, 0.07, 0.42, 0.014, 0.004), STONE)
    m.add(lathe(rounded([(0.17, 0.07), (0.18, 0.10), (0.10, 0.15), (0.075, 0.20), (0.11, 0.25)], 3), 20, 0, 0.002), GOLD)
    body = [(0.10, 0.24), (0.20, 0.33), (0.285, 0.48), (0.305, 0.62), (0.26, 0.76), (0.165, 0.86), (0.135, 0.94), (0.16, 1.02), (0.205, 1.07)]
    m.add(lathe(rounded(body, 3), 28, 0, 0.002), CHINA)
    # 밑을 받치는 금빛 꽃잎
    for k in range(12):
        m.add(put(leaf(0.24, 0.115, bend=-0.75, fold=0.12, round=0.5, steps=4), (0, 0.245, 0.115), (-26, 0, 0)), GOLD, tilt=(0, 30 * k, 0))
    for r, y, w in ((0.300, 0.655, 0.05), (0.139, 0.925, 0.035), (0.196, 1.065, 0.03)):
        m.add(hoop(r, w, 0.018, 32, 0.002), GOLD, at=(0, y, 0))
    bead([(0.322 * math.sin(k * math.tau / 16), 0.655, 0.322 * math.cos(k * math.tau / 16)) for k in range(16)], 0.017, m, RUBY)
    # 배를 두른 네 잎 무늬
    for k in range(10):
        a = k * 36
        m.add(foil(0.055, 0.018), GOLD, at=(0.298 * math.sin(math.radians(a)), 0.53, 0.298 * math.cos(math.radians(a))), tilt=(8, a, 0))
    for side in (-1, 1):
        m.add(tube([(side * 0.27, 0.70, 0), (side * 0.40, 0.76, 0), (side * 0.41, 0.93, 0), (side * 0.27, 1.02, 0), (side * 0.18, 0.96, 0)], [0.024, 0.028, 0.024, 0.020, 0.016], 8, 5), GOLD)
        m.add(put(spiral(0.010, 0.055, 1.4, [0.008, 0.014]), (side * 0.425, 1.00, 0), (0, 90 - side * 90, 0)), GOLD)
        m.add(put(leaf(0.13, 0.08, bend=0.8, fold=0.4), (side * 0.38, 0.77, 0), (30, side * 90, 0)), GOLD)
    # 말라 죽은 가시나무
    for k in range(7):
        a, lean, tall = k * 0.9 + 0.3, 0.16 + 0.10 * (k % 3), 0.60 + 0.16 * (k * 5 % 4)
        way = [(0.05 * math.sin(a), 0.96, 0.05 * math.cos(a)), (lean * 0.4 * math.sin(a), 0.98 + tall * 0.4, lean * 0.4 * math.cos(a)), (lean * math.sin(a + 0.5), 0.98 + tall * 0.75, lean * math.cos(a + 0.5)), (lean * 1.9 * math.sin(a + 0.2), 0.98 + tall, lean * 1.9 * math.cos(a + 0.2))]
        m.add(tube(way, [0.014, 0.010, 0.003], 5, 4), WOOD)
        path = curve(way, 4)
        for n in range(3, len(path), 2):
            p, b = path[n], n * 2.1 + k
            tip = p + Vector((0.13 * math.sin(b), 0.10, 0.13 * math.cos(b)))
            m.add(tube([p, p.lerp(tip, 0.5) + Vector((0, 0.02, 0)), tip], [0.006, 0.002], 4, 2), WOOD)
            if n % 4 == 1:
                m.add(leaf(0.11, 0.055, bend=1.2, fold=0.5, steps=2), WITHERED, at=tuple(tip), tilt=(30, math.degrees(b), 0))


# ---- 떠서 갈라진 기둥

def jagged(bm, low, high, deep=0.09):
    """low 밑과 high 위의 점을 들쭉날쭉하게 민다."""
    seed = Vector((random.uniform(0, 50), 0, 0))
    for v in bm.verts:
        n = noise.noise(v.co * 5.5 + seed) + 0.6 * noise.noise(v.co * 13 + seed)
        if low is not None and v.co.y < low:
            v.co.y += n * deep * 1.8
        if high is not None and v.co.y > high:
            v.co.y += n * deep * 1.8
    return bm


def cracked_pillar(m):
    m.add(box(0.92, 0.14, 0.92, 0.03, 0.012, 4), STONE)
    m.add(lathe([(0.41, 0.14), (0.43, 0.20), (0.38, 0.26), (0.35, 0.28), (0.37, 0.33), (0.33, 0.37)], 32, 0, 0.005), STONE)
    m.add(hoop(0.345, 0.05, 0.03, 32, 0.003), STONE, at=(0, 0.40, 0))
    top = [(0.27, 1.60), (0.22, 1.57), (0.12, 1.60), (0.001, 1.58)]
    m.add(jagged(fluted([(0.335, 0.36), (0.325, 0.70), (0.315, 1.05), (0.310, 1.30), (0.306, 1.48), (0.304, 1.60), *top], 12, 0.11), None, 1.45), MARBLE)
    # 떠 있는 도막 둘
    middle = jagged(fluted([(0.001, 1.92), (0.15, 1.88), (0.292, 1.90), (0.295, 2.02), (0.290, 2.14), (0.288, 2.24), (0.15, 2.26), (0.001, 2.25)], 12, 0.11), 1.97, 2.19, 0.08)
    m.add(put(middle, (0.05, 0, 0.02), (4, 12, -5)), MARBLE)
    crown = jagged(fluted([(0.001, 2.46), (0.15, 2.44), (0.280, 2.46), (0.283, 2.60), (0.285, 2.72)], 12, 0.11), 2.52, None, 0.07)
    m.add(put(crown, (0.88, 0.09, 0), (-5, 30, 21)), MARBLE)
    def cap(bm, coat):
        m.add(put(bm, (0.88, 0.09, 0), (-5, 30, 21)), coat)
    cap(lathe([(0.29, 2.70), (0.33, 2.74), (0.31, 2.78), (0.38, 2.90), (0.40, 2.93), (0.30, 2.96), (0, 3.02)], 28, 0, 0.005), STONE)
    for at, w, turn in (((-0.10, 2.90, 0.06), 0.62, 20), ((0.20, 2.93, -0.14), 0.40, 60), ((0.17, 2.90, 0.17), 0.30, 110)):
        cap(put(rock(w, w * 0.62, w * 0.8, 3, 9, 0.16, 0), at, (0, turn, 0)), STONE)
    for k in range(8):
        cap(put(put(leaf(0.24, 0.15, bend=-0.9, fold=0.2, round=0.5, steps=4), (0, 2.72, 0.285), (-62, 0, 0)), tilt=(0, k * 45, 0)), STONE)
    # 사이에 뜬 조각
    for k in range(9):
        a, y = k * 2.4, 1.70 + (k % 5) * 0.17
        r = random.uniform(0.18, 0.44)
        m.add(rock(*(random.uniform(0.06, 0.15) for _ in range(3)), 2, 9, 0.1, 0), MARBLE, at=(r * math.sin(a), y, r * math.cos(a)), tilt=(k * 40, k * 70, 0))
    # 발치의 부스러기
    for at, w, h in (((0.52, 0.0, 0.34), 0.34, 0.24), ((-0.50, 0, 0.38), 0.24, 0.17), ((0.28, 0, 0.54), 0.16, 0.10), ((-0.26, 0, 0.55), 0.13, 0.09)):
        m.add(rock(w, h, w * 0.85, 3), MARBLE, at=at, tilt=(0, w * 700, 0))


# ---- 무너져 쌓인 벽돌과 돌조각. 디딜 것으로 보이지 않게 낮고 어수선하다.

def rubble(m):
    for k in range(13):
        a, far = k * 2.4, 0.62 * math.sqrt((k + 0.4) / 13)
        x, z = far * 1.25 * math.sin(a), far * 0.72 * math.cos(a)
        w = random.uniform(0.15, 0.25)
        piece = brick(w, w * 0.42, w * 0.52, 0.012) if k % 3 else rock(w, w * 0.6, w * 0.8, 2, 9, 0.14)
        lift = 0.055 * max(0, 1 - far * 2.6)
        m.add(piece, (CLAY, STONE, CLAY)[k % 3], at=(x, lift - 0.012, z), tilt=(random.uniform(-16, 16), random.uniform(0, 360), random.uniform(-14, 14)))
    for k in range(20):
        a, far = k * 2.4 + 1, 0.80 * math.sqrt((k + 0.5) / 20)
        w = random.uniform(0.03, 0.07)
        m.add(rock(w, w * 0.6, w, 1, 7, 0.1), (STONE, CLAY)[k % 2], at=(far * 1.2 * math.sin(a), 0, far * 0.75 * math.cos(a)))


# ---- 천장에 매단 천구의. 쇠와 놋쇠로 만들었다.

def orrery(m):
    m.add(hoop(0.035, 0.016, 0.012, 12, 0), GOLD, at=(0, -0.04, 0), tilt=(90, 0, 0))
    m.add(tube([(0, -0.07, 0), (0, -0.52, 0)], 0.009, 6, 1), STEEL)
    m.add(lathe(rounded([(0.004, -0.56), (0.05, -0.52), (0.065, -0.47), (0.03, -0.42), (0.01, -0.36)], 3), 12, 0, 0), GOLD)
    m.add(hoop(0.60, 0.05, 0.016, 48, 0.002), GOLD, at=(0, -0.62, 0), tilt=(5, 0, 7))
    m.add(hoop(0.43, 0.04, 0.014, 40, 0.002), BRASS, at=(0, -0.62, 0), tilt=(62, 20, 0))
    m.add(hoop(0.34, 0.03, 0.012, 36, 0.002), GOLD, at=(0, -0.62, 0), tilt=(80, 90, 0))
    for k in range(4):
        a = math.radians(45 + 90 * k)
        m.add(tube([(0, -0.44, 0), (0.60 * math.sin(a), -0.60, 0.60 * math.cos(a))], 0.006, 4, 1), STEEL)
    for k in range(24):
        a = k * math.tau / 24
        m.add(ball(0.012, 0.012, 0.012, 1), BRASS, at=(0.622 * math.sin(a), -0.62 + 0.622 * math.sin(a) * 0.12 - 0.622 * math.cos(a) * 0.087, 0.622 * math.cos(a)))
    # 가운데의 해와, 고리를 도는 행성들
    m.add(ball(0.13, 0.13, 0.13, 3), GOLD, at=(0, -0.62, 0))
    for k in range(12):
        m.add(lathe([(0.018, 0), (0.0, 0.10)], 4, 0, 0), GOLD, at=(0.12 * math.sin(k * math.tau / 12), -0.62 + 0.12 * math.cos(k * math.tau / 12), 0), tilt=(0, 0, -k * 30))
    m.add(tube([(0, -0.75, 0), (0, -0.98, 0)], 0.012, 6, 1), STEEL)
    m.add(lathe(rounded([(0.004, -1.16), (0.05, -1.08), (0.03, -1.02), (0.06, -0.98), (0.01, -0.94)], 3), 10, 0, 0), GOLD)
    for k, (long, r, coat) in enumerate(((0.26, 0.075, CHINA), (0.44, 0.055, MARBLE), (0.18, 0.050, CLAY), (0.36, 0.090, NIGHT), (0.24, 0.045, MARBLE), (0.40, 0.065, CLAY))):
        a = k * math.tau / 6 + 0.2
        x, z = 0.60 * math.sin(a), 0.60 * math.cos(a)
        y = -0.62 + x * 0.12 - z * 0.087
        m.add(tube([(x, y, z), (x, y - long, z)], 0.006, 4, 1), STEEL)
        m.add(ball(r, r, r, 3, 0.002), coat, at=(x, y - long - r, z))
        m.add(hoop(r * 1.12, r * 0.12, r * 0.10, 18, 0), GOLD, at=(x, y - long - r, z), tilt=(24, 0, 16))


# ---- 사슬 등. 유리창의 가운데는 dressing/heart.rs의 GLASS와 같다.

def chain_lamp(m):
    m.add(put(lathe([(0.09, 0), (0.08, 0.025), (0.03, 0.04)], 14, 0, 0), tilt=(180, 0, 0)), STEEL)
    m.add(chain([(0, -0.03, 0), (0, -0.92, 0)], 0.105, 0.012), STEEL)
    m.add(hoop(0.045, 0.02, 0.014, 14, 0), STEEL, at=(0, -0.95, 0), tilt=(90, 0, 0))
    # 뾰족한 지붕과 처마
    m.add(hexed([(0.02, -0.98), (0.045, -1.04), (0.04, -1.07), (0.10, -1.14), (0.215, -1.225), (0.235, -1.235), (0.235, -1.262), (0.17, -1.27)][::-1], bevel=0.006, wear=0.002), STEEL)
    m.add(hexed([(0.150, -1.60), (0.172, -1.45), (0.150, -1.24)], bevel=0, wear=0), FLAME)
    for k in range(6):
        a, b = math.radians(30 + 60 * k), math.radians(60 * k)
        s, c = math.sin(a), math.cos(a)
        m.add(tube([(0.187 * s, -1.24, 0.187 * c), (0.212 * s, -1.42, 0.212 * c), (0.187 * s, -1.60, 0.187 * c)], 0.016, 6, 4), STEEL)
        m.add(tube([(0.225 * s, -1.24, 0.225 * c), (0.27 * s, -1.20, 0.27 * c), (0.265 * s, -1.13, 0.265 * c), (0.235 * s, -1.15, 0.235 * c)], [0.014, 0.006], 5, 3), STEEL)
        # 창마다 뾰족한 살과 가로대
        side = Vector((math.cos(b), 0, -math.sin(b)))
        out = Vector((math.sin(b), 0, math.cos(b)))
        for x in (-1, 1):
            m.add(tube([out * 0.168 + side * x * 0.075 + UP * -1.60, out * 0.186 + side * x * 0.075 + UP * -1.42, out * 0.176 + UP * -1.285], [0.007, 0.007], 4, 3), STEEL)
        m.add(brick(0.19, 0.012, 0.012, 0.002), STEEL, at=(0.178 * math.sin(b), -1.50, 0.178 * math.cos(b)), tilt=(0, 60 * k, 0))
    m.add(hexed([(0.03, -1.80), (0.05, -1.73), (0.14, -1.68), (0.205, -1.64), (0.205, -1.615), (0.17, -1.595)], bevel=0.006, wear=0.002), STEEL)
    m.add(lathe([(0.001, -1.92), (0.035, -1.86), (0.018, -1.80), (0.03, -1.77)], 8, 0, 0), GOLD)


# ---- 보물 더미. 동전은 게임의 동전으로 보이지 않게 작고 어둡다.

def treasure_heap(m):
    # 이 놀이에서는 동전을 줍는다. 금화나 열린 궤가 보이면 주울 것으로 읽히므로 닫힌 궤와 천만 둔다.
    at, tilt = (-0.20, 0, -0.06), (0, 9, 0)
    def part(bm, coat, *place):
        m.add(put(bm, *place), coat, at=at, tilt=tilt)
    part(brick(0.96, 0.40, 0.54, 0.018), WOOD)
    lid = [(0.28 * math.cos(math.pi * k / 8), 0.20 * math.sin(math.pi * k / 8)) for k in range(9)]
    part(prism(lid, 0.98, 0.010), WOOD, (0, 0.415, 0), (0, 90, 0))
    for x in (-0.36, 0.36):
        part(brick(0.07, 0.41, 0.56, 0.006), STEEL, (x, -0.004, 0))
        part(prism([(p * 1.04, q * 1.05) for p, q in lid], 0.07, 0.004), STEEL, (x, 0.415, 0), (0, 90, 0))
    part(brick(0.13, 0.15, 0.03, 0.008), STEEL, (0, 0.30, 0.275))
    part(ball(0.022, 0.030, 0.012, 1), INK, (0, 0.36, 0.292))
    # 궤 위에 걸친 담요와, 곁에 개어 둔 천
    part(prism([(p * 1.08, q * 1.10) for p, q in lid], 0.42, 0.012), INDIGO, (-0.05, 0.415, 0), (0, 90, 0))
    part(brick(0.42, 0.20, 0.02, 0.006), INDIGO, (-0.05, 0.235, 0.292))
    at, tilt = (0.60, 0, 0.12), (0, -14, 0)
    for k, coat in enumerate((TEAL, LINEN, VIOLET)):
        part(brick(0.46 - k * 0.03, 0.085, 0.36 - k * 0.02, 0.022), coat, (0.01 * k, 0.085 * k, 0), (0, 7 * k - 7, 0))
    # 궤에 기대 선 칼과 방패
    at, tilt = (0.50, 0.30, -0.02), (-14, -16, 14)
    face = [(-0.21, 0.26), (0.21, 0.26), (0.21, 0.02), (0.15, -0.16), (0, -0.29), (-0.15, -0.16), (-0.21, 0.02)]
    part(prism(face, 0.035, 0.010), STEEL)
    part(prism([(x * 0.86, y * 0.86) for x, y in face], 0.035, 0.004), NIGHT, (0, 0, 0.008))
    part(foil(0.085, 0.014), GOLD, (0, 0.03, 0.030))
    part(rivets([(x * 0.93, y * 0.93, 0.018) for x, y in face], 0.012), GOLD)
    at, tilt = (0.70, 0.02, -0.22), (-12, -10, -9)
    part(prism([(-0.030, 0.0), (0, -0.04), (0.030, 0.0), (0.034, 0.70), (-0.034, 0.70)], 0.016, 0.005), STEEL, (0, 0.04, 0))
    part(tube([(-0.13, 0.735, 0), (0, 0.745, 0), (0.13, 0.735, 0)], [0.014, 0.018, 0.012], 6, 2), GOLD)
    part(tube([(0, 0.74, 0), (0, 0.90, 0)], 0.017, 7, 1), PLUM)
    part(ball(0.032, 0.032, 0.022, 2), GOLD, (0, 0.925, 0))


# ---- 금테 거울

def mirror_frame(m):
    half, foot, spring = 0.42, 0.30, 1.12
    path = arch(half, foot, spring, 0.72, 8, 3)
    top = peak(half, spring, 0.72)
    m.add(prism(path, 0.012, 0), MIRROR, at=(0, 0, 0.055))
    rim = [(x, y, 0.06) for x, y in path]
    m.add(tube(rim + rim[:1], 0.050, 8, 1), GOLD)
    m.add(tube([(x * 1.13, y + 0.055 * (y > spring) - 0.055 * (y <= foot), 0.045) for x, y, _ in rim] + [(-half * 1.13, foot - 0.055, 0.045)], 0.026, 6, 1), BRASS)
    m.add(tube([(x * 0.90, y - 0.045 * (y > spring) + 0.045 * (y <= foot), 0.085) for x, y, _ in rim] + [(-half * 0.90, foot + 0.045, 0.085)], 0.012, 5, 1), BRASS)
    # 박공을 타고 오르는 잎과 꼭대기의 꽃
    outline = curve([(x * 1.16, y + 0.06, 0.06) for x, y in path if y >= spring], 2)
    for k, p in enumerate(outline):
        side = -1 if p.x < 0 else 1
        if abs(p.x) > 0.05 and k % 2 == 0:
            m.add(put(leaf(0.13, 0.10, bend=-1.1, fold=0.3, round=0.55), tilt=(-90, 0, 0)), GOLD, at=tuple(p), tilt=(0, 0, -side * (62 - 40 * (p.y - spring) / (top - spring))))
    m.add(lathe([(0.03, 0), (0.05, 0.05), (0.025, 0.09), (0.06, 0.15), (0.001, 0.27)], 8, 0, 0), GOLD, at=(0, top + 0.05, 0.06))
    for turn in (-1, 1):
        m.add(put(leaf(0.14, 0.09, bend=0.9, fold=0.3), tilt=(-60, 0, 0)), GOLD, at=(turn * 0.02, top + 0.14, 0.06), tilt=(0, turn * 90, 0))
    for side in (-1, 1):
        # 옆 기둥과 작은 첨탑, 쇠발
        x = side * half * 1.24
        m.add(lathe([(0.045, 0.16), (0.045, 0.24), (0.026, 0.30), (0.026, spring - 0.05), (0.05, spring), (0.05, spring + 0.05), (0.034, spring + 0.08), (0.001, spring + 0.42)], 8, 0, 0.002), GOLD, at=(x, 0, 0.05))
        m.add(tube([(x, 0.20, 0.05), (x + side * 0.05, 0.10, 0.10), (x + side * 0.02, 0.03, 0.20), (x + side * 0.05, 0.05, 0.25)], [0.035, 0.028, 0.030, 0.012], 7, 4), STEEL)
    m.add(foil(0.075, 0.030), GOLD, at=(0, foot - 0.06, 0.07))
    # 비친 빛줄기와, 왼쪽 아래에서 번진 금
    for x, low, high, w in ((-0.10, 0.50, 1.20, 0.035), (0.0, 0.42, 1.30, 0.012)):
        m.add(prism([(x - w, low), (x + w, low), (x + w + (high - low) * 0.22, high), (x - w + (high - low) * 0.22, high)], 0.003, 0), SHEEN, at=(0, 0, 0.063))
    for k in range(7):
        a = 0.25 + k * 0.82
        p, line = Vector((-0.18, 0.62, 0.066)), []
        for _ in range(4):
            line.append(tuple(p))
            a += random.uniform(-0.35, 0.35)
            p = p + Vector((math.cos(a), math.sin(a), 0)) * random.uniform(0.05, 0.11)
            if abs(p.x) > 0.36 or p.y < 0.36:
                break
        if len(line) > 1:
            m.add(tube(line, [0.0045, 0.0015], 3, 1), INK)
    # 한쪽에 걸쳐 흘러내린 천
    scarf = cloth(0.34, 1.12, 3, 0.045, (20, 16), 0.05)
    for v in scarf.verts:
        v.co.z += 0.16 - 0.05 * min(1, -v.co.y)
        v.co.x += 0.12 * math.sin(-v.co.y * 1.6)
    m.add(scarf, VIOLET, at=(0.34, 1.52, 0.0), tilt=(0, 0, 9))


# ---- 펼친 양탄자. 바닥에 깔고, 말린 쪽(-z)을 위로 세워 벽에도 건다. 원점은 가운데의 밑면이다.

def rug_rolls(m):
    wide, long = 0.80, 1.80

    def panel(x, z, y, coat, thick=0.012):
        """가운데가 원점인 납작한 천. 길이로 조금 물결친다."""
        m.add(brick(x * 2, thick, z * 2, 0.003, 2), coat, at=(0, y, 0))

    def flat(shape, x, z, y, coat, turn=0):
        """xy 평면의 판을 눕힌다. 판의 위(+y)가 -z를 본다."""
        m.add(put(shape, tilt=(-90, 0, 0)), coat, at=(x, y, z), tilt=(0, turn, 0))
    panel(wide, long, 0, INDIGO)
    panel(wide - 0.07, long - 0.09, 0.005, LACE)
    panel(wide - 0.10, long - 0.12, 0.009, NIGHT)
    panel(wide - 0.27, long - 0.29, 0.013, LACE)
    panel(wide - 0.295, long - 0.315, 0.017, INDIGO)
    # 테두리를 도는 마름모와 네 잎
    for k in range(11):
        z = (k - 5) * 0.30
        for x in (-wide + 0.185, wide - 0.185):
            flat(foil(0.066, 0.010) if k % 2 else prism([(-0.040, 0), (0, -0.085), (0.040, 0), (0, 0.085)], 0.010, 0), x, z, 0.024, LACE if k % 2 else PLUM)
    for k in range(4):
        for z in (-long + 0.205, long - 0.205):
            flat(prism([(-0.085, 0), (0, -0.040), (0.085, 0), (0, 0.040)], 0.010, 0), (k - 1.5) * 0.27, z, 0.024, PLUM if k % 2 else LACE)
    # 가운데의 폭풍의 눈: 겹친 마름모, 여덟 갈래 별
    for r, y, coat in ((0.50, 0.029, LACE), (0.465, 0.033, NIGHT), (0.36, 0.037, PLUM)):
        flat(prism([(-r * 0.92, 0), (0, -r * 1.5), (r * 0.92, 0), (0, r * 1.5)], 0.010, 0), 0, 0, y, coat)
    points = [((0.30 if k % 4 == 0 else 0.20 if k % 2 == 0 else 0.085) * math.sin(math.tau * k / 16), (0.42 if k % 8 == 0 else 0.30 if k % 4 == 0 else 0.20 if k % 2 == 0 else 0.085) * math.cos(math.tau * k / 16)) for k in range(16)]
    flat(prism(points, 0.010, 0), 0, 0, 0.041, LACE)
    flat(foil(0.070, 0.010), 0, 0, 0.046, PLUM)
    # 위아래의 소용돌이와 네 잎
    for end in (-1, 1):
        for side in (-1, 1):
            curl = spiral(0.020, 0.150, 1.6, [0.008, 0.016], 4)
            m.add(put(curl, tilt=(-90, 0, 0), size=(side, end, 0.5)), LACE, at=(side * 0.225, 0.030, end * 1.10))
            flat(leaf_flat(0.26, 0.09), side * 0.30, end * 0.80, 0.027, TEAL, side * end * 52 + (0 if end < 0 else 180))
        flat(foil(0.10, 0.010), 0, end * 1.30, 0.027, LACE)
        flat(prism([(-0.050, 0), (0, -0.10), (0.050, 0), (0, 0.10)], 0.010, 0), 0, end * 0.98, 0.027, LACE)
    # 한쪽 끝은 덜 풀린 채로 말려 있고 봉이 꽂혀 있다
    m.add(put(lathe([(0.052, -wide), (0.055, -wide * 0.3), (0.055, wide * 0.3), (0.052, wide)], 12, 0, 0.003), tilt=(0, 0, 90)), INDIGO, at=(0, 0.045, -long))
    for side in (-1, 1):
        m.add(put(lathe(rounded([(0.022, 0), (0.030, 0.05), (0.050, 0.075), (0.050, 0.105), (0.002, 0.17)], 2), 10, 0, 0), tilt=(0, 0, -side * 90)), GOLD, at=(side * wide, 0.045, -long))
        m.add(hoop(0.058, 0.03, 0.012, 14, 0), GOLD, at=(side * 0.45, 0.045, -long), tilt=(0, 0, 90))
    # 다른 쪽 끝의 술
    for k in range(23):
        x = (k - 11) * 0.069
        m.add(leaf(0.17, 0.045, bend=0.1, fold=0.15, steps=1, tip=0.030), LACE, at=(x, 0.008, long - 0.01), tilt=(0, random.uniform(-9, 9), 0))


def leaf_flat(long, wide):
    return prism([(0, 0), (wide * 0.5, long * 0.35), (wide * 0.35, long * 0.7), (0, long), (-wide * 0.35, long * 0.7), (-wide * 0.5, long * 0.35)], 0.010, 0)


# ---- 성물함. 박공지붕을 얹은 작은 성당 모양이다.

def reliquary(m):
    for x in (-0.36, 0.36):
        for z in (-0.17, 0.17):
            m.add(lathe([(0.055, 0), (0.06, 0.03), (0.035, 0.06), (0.045, 0.10)], 8, 0, 0), GOLD, at=(x, 0, z))
    m.add(brick(0.90, 0.05, 0.50, 0.014), GOLD, at=(0, 0.09, 0))
    m.add(brick(0.80, 0.36, 0.40, 0.010), WOOD, at=(0, 0.14, 0))
    m.add(brick(0.88, 0.045, 0.48, 0.012), GOLD, at=(0, 0.49, 0))
    # 앞의 뾰족한 벽감 다섯과 그 사이의 가는 기둥
    for k in range(5):
        x = (k - 2) * 0.155
        m.add(lancet(0.055, 0.17, 0.34, 0.012), (NIGHT, PLUM)[k % 2], at=(x, 0, 0.203))
        m.add(tube([(px + x, y, 0.21) for px, y in arch(0.060, 0.16, 0.34, 0.09, 4)], 0.009, 5, 1), GOLD)
        # 벽감 속에 선 성인
        m.add(lathe([(0.026, 0.17), (0.022, 0.26), (0.028, 0.30), (0.010, 0.325), (0.017, 0.345), (0.001, 0.37)], 8, 0, 0), GOLD, at=(x, 0, 0.212))
    for k in range(6):
        m.add(lathe([(0.017, 0.14), (0.010, 0.18), (0.010, 0.43), (0.018, 0.47)], 6, 0, 0), GOLD, at=((k - 2.5) * 0.155, 0, 0.218))
    for x in (-0.44, 0.44):
        for z in (-0.23, 0.23):
            m.add(lathe([(0.030, 0.12), (0.026, 0.50), (0.036, 0.55), (0.001, 0.76)], 6, 0, 0), GOLD, at=(x, 0, z))
    # 비늘 지붕
    slope = math.degrees(math.atan2(0.28, 0.22))
    m.add(prism([(-0.215, 0.53), (0.215, 0.53), (0, 0.81)], 0.78, 0.004), BRASS, tilt=(0, 90, 0))
    for side in (-1, 1):
        for row in range(4):
            for k in range(9 - row % 2):
                t = (row + 0.5) / 4.4
                m.add(put(prism([(-0.044, 0.05), (-0.044, -0.02), (0, -0.05), (0.044, -0.02), (0.044, 0.05)], 0.010, 0), tilt=(-(90 - slope), 0, 0)), GOLD if (k + row) % 2 else CHINA, at=((k - (8 - row % 2) / 2) * 0.090, 0.54 + 0.26 * t, 0.222 * (1 - t) + 0.006), tilt=(0, 0 if side > 0 else 180, 0))
    m.add(tube([(-0.41, 0.815, 0), (0.41, 0.815, 0)], 0.014, 6, 1), GOLD)
    for k in range(9):
        m.add(foil(0.026, 0.012, 3), GOLD, at=((k - 4) * 0.088, 0.848, 0))
    for x in (-0.41, 0.41):
        m.add(prism([(-0.23, 0.53), (0.23, 0.53), (0, 0.84)], 0.022, 0.004), GOLD, at=(x, 0, 0), tilt=(0, 90, 0))
        m.add(foil(0.055, 0.014), PLUM, at=(x * 1.03, 0.64, 0), tilt=(0, 90, 0))
        m.add(lathe([(0.018, 0.82), (0.028, 0.86), (0.012, 0.89), (0.024, 0.92), (0.001, 0.97)], 7, 0, 0), GOLD, at=(x, 0, 0))
    bead([((k - 2) * 0.155, 0.512, 0.246) for k in range(5)], 0.016, m, RUBY)


# ---- 떠 있는 성의 조각. 디딜 곳으로 보이지 않게 작고 뾰족하다.

def floating_rocks(m):
    def shard(at, w, h, sides, tilt):
        """위가 깨져 평평하고 아래로 뾰족한 돌. 면이 크고 또렷하다."""
        rings = []
        for y, r in ((0, 0.04), (0.25, 0.30), (0.55, 0.66), (0.82, 1.0), (1.0, 0.86)):
            rings.append([(w / 2 * r * random.uniform(0.80, 1.12) * math.sin(math.tau * (k + y * 0.7) / sides), h * (y + (random.uniform(-0.05, 0.05) if 0 < y < 1 else 0)), w * 0.42 * r * random.uniform(0.80, 1.12) * math.cos(math.tau * (k + y * 0.7) / sides)) for k in range(sides)])
        bm = loft(rings, 0)
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=min(w, h) * 0.022, segments=1, affect="EDGES", clamp_overlap=True)
        m.add(grained(bm), ROCK, at=at, tilt=tilt)
    shard((0, 0.40, 0), 0.86, 0.98, 7, (4, 20, -6))
    shard((-0.60, 0.86, 0.08), 0.34, 0.46, 6, (-12, 60, 15))
    shard((0.60, 0.52, 0.10), 0.28, 0.42, 5, (10, 130, 12))
    shard((0.50, 1.24, -0.05), 0.18, 0.26, 5, (20, 10, -20))
    # 윗면에 남은 성벽의 벽돌
    for k in range(7):
        x, z = (k % 4 - 1.4) * 0.20 + 0.10 * (k // 4), -0.02 + 0.05 * (k % 2)
        m.add(brick(0.19, 0.10, 0.20, 0.012), CLAY if k % 3 else STONE, at=(x, 1.32 + 0.105 * (k // 4), z), tilt=(random.uniform(-4, 4), random.uniform(-9, 9), random.uniform(-5, 5)))


# ---- 학자의 유물: 지구의, 모래시계, 두루마리, 투구

def relics(m):
    # 쇠 자오환에 걸린 지구의
    at, tilt = (-0.38, 0, -0.04), (0, 18, 0)
    def part(bm, coat, *place):
        m.add(put(bm, *place), coat, at=at, tilt=tilt)
    for k in range(3):
        part(tube([(0, 0.16, 0.03), (0, 0.13, 0.12), (0, 0.03, 0.20), (0, 0.02, 0.25)], [0.026, 0.024, 0.018], 6, 3), WOOD, (0, 0, 0), (0, 120 * k, 0))
    part(lathe(rounded([(0.045, 0.12), (0.028, 0.18), (0.050, 0.22), (0.022, 0.27)], 3), 12, 0, 0), WOOD)
    globe = ball(0.215, 0.215, 0.215, 4, 0.002)
    part(globe, paint("paper", 0x2A2C38, 0x7A7258, 0xC4B48A), (0, 0.52, 0), (0, 0, 22))
    for k in range(5):
        # 양피지 바다에 뜬 어두운 뭍
        bm = ball(0.219, 0.219, 0.219, 3)
        way = Vector((math.sin(k * 1.4), 0.35 * math.sin(k * 2.3), math.cos(k * 1.4))).normalized()
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.calc_center_median().normalized().dot(way) < 0.90 + 0.05 * noise.noise(f.calc_center_median() * 14)], context="FACES")
        part(bm, paint("paper", 0x20242A, 0x4A5040, 0x86845C), (0, 0.52, 0), (0, 0, 22))
    part(hoop(0.232, 0.022, 0.014, 32, 0), GOLD, (0, 0.52, 0), (90, 0, 0))
    part(hoop(0.236, 0.030, 0.022, 32, 0), BRASS, (0, 0.52, 0))
    for side in (-1, 1):
        part(lathe([(0.022, 0), (0.028, 0.02), (0.001, 0.05)], 7, 0, 0), GOLD, (-math.sin(math.radians(22)) * 0.235 * side, 0.52 + math.cos(math.radians(22)) * 0.235 * side, 0), (0, 0, 22 + 90 * (1 - side)))
    # 모래시계
    at, tilt = (0.16, 0, 0.18), (0, 25, 0)
    for y in (0, 0.40):
        part(lathe([(0.125, y), (0.13, y + 0.015), (0.115, y + 0.04), (0, y + 0.04)], 12, 0, 0.002), WOOD)
    part(lathe(rounded([(0.090, 0.04), (0.085, 0.12), (0.018, 0.22), (0.085, 0.32), (0.090, 0.40)], 4), 14, 0, 0), paint("glass", 0x243040, 0x6C8896, 0xC8D8D8))
    part(lathe([(0.094, 0.045), (0.090, 0.10), (0.02, 0.14), (0, 0.145)], 14, 0, 0), paint("stone", 0x6A5030, 0xA8884E, 0xD4BC80))
    for k in range(4):
        part(lathe([(0.012, 0.03), (0.018, 0.12), (0.010, 0.22), (0.018, 0.32), (0.012, 0.41)], 6, 0, 0), GOLD, (0.108 * math.sin(k * 1.571 + 0.78), 0, 0.108 * math.cos(k * 1.571 + 0.78)))
    # 짐짝에 얹은 큰 투구
    at, tilt = (0.46, 0, -0.10), (0, -20, 0)
    part(brick(0.44, 0.30, 0.38, 0.018), WOOD)
    for x in (-0.15, 0.15):
        part(brick(0.045, 0.31, 0.395, 0.006), STEEL, (x, -0.003, 0))
    part(lathe([(0.155, 0.31), (0.150, 0.42), (0.160, 0.54), (0.150, 0.60), (0.09, 0.645), (0.001, 0.655)], 20, 0, 0.004), STEEL)
    part(brick(0.030, 0.26, 0.016, 0.004, 1), GOLD, (0, 0.35, 0.156))
    part(brick(0.24, 0.026, 0.020, 0.004), GOLD, (0, 0.515, 0.150))
    for side in (-1, 1):
        part(brick(0.090, 0.018, 0.016, 0), INK, (side * 0.070, 0.495, 0.150), (0, side * 24, 0))
        for k in range(6):
            part(ball(0.008, 0.008, 0.008, 1), INK, (side * (0.050 + 0.030 * (k % 3)), 0.40 + 0.035 * (k // 3), 0.152 - 0.018 * (k % 3)))
    # 두루마리와 촛농 묻은 책
    for k, (x, z, turn) in enumerate(((-0.02, 0.44, 12), (0.03, 0.36, -14), (0.0, 0.40, 40))):
        at, tilt = (x, 0.045 + 0.075 * (k == 2), z), (0, turn, 90)
        part(lathe([(0.030, -0.20), (0.042, -0.20), (0.042, 0.20), (0.030, 0.20)], 10, 0, 0.003), PAGE)
        part(hoop(0.043, 0.024, 0.004, 10, 0), PLUM)
    book(m, 0.40, 0.09, 0.30, PLUM, (0.62, 0, 0.30), (0, 28, 0))


ATLASES = [
    ["Candelabra", "BookStacks", "ElementJars", "VelvetDrape"],
    ["KnightBust", "GildedUrn", "CrackedPillar", "Rubble"],
    ["Orrery", "ChainLamp", "TreasureHeap", "MirrorFrame"],
    ["RugRolls", "Reliquary", "FloatingRocks", "Relics"],
]

# 화면에서는 2m짜리도 백 칸 남짓이라, 자리마다 수백 개를 놓을 수 있게 줄인다.
LIGHT = {
    "Candelabra": 3900, "BookStacks": 3600, "ElementJars": 4100, "VelvetDrape": 3300, "KnightBust": 3700, "GildedUrn": 3100, "CrackedPillar": 3200, "Rubble": 900,
    "Orrery": 2700, "ChainLamp": 2000, "TreasureHeap": 4600, "MirrorFrame": 2200, "RugRolls": 2000, "Reliquary": 3800, "Relics": 4000,
}


def lighter(make, count):
    def made(m):
        make(m)
        m.bm = slim(m.bm, count)
        layers(m.bm)
    return made


MAKERS = {
    "Candelabra": candelabra, "BookStacks": book_stacks, "ElementJars": element_jars, "VelvetDrape": velvet_drape,
    "KnightBust": knight_bust, "GildedUrn": gilded_urn, "CrackedPillar": cracked_pillar, "Rubble": rubble,
    "Orrery": orrery, "ChainLamp": chain_lamp, "TreasureHeap": treasure_heap, "MirrorFrame": mirror_frame,
    "RugRolls": rug_rolls, "Reliquary": reliquary, "FloatingRocks": floating_rocks, "Relics": relics,
}

build({name: lighter(make, LIGHT[name]) if name in LIGHT else make for name, make in MAKERS.items()}, ATLASES, hanging={"VelvetDrape", "Orrery", "ChainLamp", "FloatingRocks", "RugRolls"})
