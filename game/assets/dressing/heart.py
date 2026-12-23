"""성의 심장 층의 소품 16종. 구름 도둑이 훔쳐 모은 것들이다. 만드는 법과 실행하는 법은 kit.py의 머리말에 있다."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

DUST = (0x4A4278, 0x8E88BE, 0xD8D4EC)

GOLD = paint("metal", 0x4A2038, 0xB87A28, 0xF4D680)
HOARD = paint("metal", 0x743C2C, 0xB07A30, 0xE4C068)
BRASS = paint("metal", 0x33203C, 0x86602E, 0xD8B468)
STEEL = paint("metal", 0x262648, 0x6C7498, 0xD0D6E0)
STONE = paint("stone", 0x4A4076, 0x8379AC, 0xC8BCD6, over=DUST, amount=0.10)
MARBLE = paint("stone", 0x786EA0, 0xB4A9C4, 0xECE0D4)
WOOD = paint("wood", 0x2A1530, 0x74402E, 0xC48A4C)
LUTE = paint("wood", 0x5A2A24, 0xB8713A, 0xF0C078)
PLUM = paint("cloth", 0x2C0C3C, 0x86204E, 0xDC6A78)
NIGHT = paint("cloth", 0x18164A, 0x35419C, 0x86A6E4)
VIOLET = paint("cloth", 0x26124E, 0x6A3AA0, 0xBE8CDC)
# 붉은 위험 표시와 헷갈리지 않게 바닥에 까는 것은 남보라다.
INDIGO = paint("cloth", 0x1C0E48, 0x4A2C8C, 0x9470C8)
TEAL = paint("cloth", 0x0E2A48, 0x227884, 0x7ED0BC)
LINEN = paint("cloth", 0x6A5280, 0xC8AE98, 0xF2E4C4)
FRINGE = paint("rope", 0x5C2C38, 0xC08830, 0xF4DC90)
LACE = paint("cloth", 0x6A3038, 0xCC9438, 0xF6DE94)
WAX = paint("ceramic", 0x86607C, 0xE0C8A8, 0xF6EACC)
PAGE = paint("paper", 0x7A5C74, 0xD2B88E, 0xF0E2BE)
FLAME = paint("glow", 0xF08A30, 0xFFD060, 0xFFF2BC)
MOON = paint("glow", 0x6C84D8, 0xA8C4F2, 0xE6F0F8)
SHEEN = paint("glow", 0x9CB8EE, 0xBCD2F6, 0xDCE8F8)
MINT = paint("glow", 0x2E9C98, 0x74DCC0, 0xDCF8E0)
EMBER = paint("glow", 0xC83420, 0xF88030, 0xFFDC78)
WATER = paint("glow", 0x2450C0, 0x4C98EC, 0xC0E8F8)
SPROUT = paint("leaf", 0x246040, 0x68B040, 0xD0E070)
CHINA = paint("ceramic", 0x141848, 0x2C489C, 0x86B4E8)
PORCELAIN = paint("ceramic", 0x6A5C90, 0xCCBCC8, 0xF4EADC)
RUBY = paint("glass", 0x4C0C30, 0xB02048, 0xF48C90)
JADE = paint("glass", 0x103C48, 0x2A9080, 0xA0ECC8)
CLOUD = paint("petal", 0x4C4490, 0x7E74BC, 0xB6AEDC)
ROCK = paint("stone", 0x2C2450, 0x6E609C, 0xBEB0DC, over=DUST, amount=0.34)
FUR = paint("cloth", 0x40243C, 0x9C6444, 0xDCAA74)
FEATHER = paint("leaf", 0x143C50, 0x1E8C80, 0xA8D060)
PLUME = paint("petal", 0x4A0C34, 0xB42446, 0xF08A74)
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


def star(r, thick=0.03, inner=0.46):
    return prism([((r if k % 2 == 0 else r * inner) * math.sin(math.pi * k / 5), (r if k % 2 == 0 else r * inner) * math.cos(math.pi * k / 5)) for k in range(10)], thick, thick * 0.3)


def crescent(r, thick=0.04):
    big = [(r * math.cos(a), r * math.sin(a)) for a in (math.radians(50 + 260 * k / 14) for k in range(15))]
    dent = [(r * 0.34 + r * 0.80 * math.cos(a), r * 0.80 * math.sin(a)) for a in (math.radians(292 - 224 * k / 12) for k in range(1, 12))]
    return prism(big + dent, thick, thick * 0.25)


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
        m.add(star(0.075, 0.02), GOLD, at=(x, -0.27, 0.262), tilt=(-8, 0, random.uniform(-10, 10)))


# ---- 기사의 흉상

def knight_bust(m):
    m.add(box(0.62, 0.10, 0.62, 0.02, 0.006, 3), STONE)
    m.add(lathe([(0.27, 0.10), (0.28, 0.14), (0.23, 0.18), (0.21, 0.21)], 24, 0, 0.004), STONE)
    m.add(fluted([(0.205, 0.20), (0.195, 0.45), (0.185, 0.78)], 11, 0.12), STONE)
    m.add(lathe([(0.19, 0.76), (0.24, 0.80), (0.25, 0.84), (0.21, 0.86)], 24, 0, 0.004), GOLD)
    m.add(box(0.54, 0.09, 0.50, 0.018, 0.006, 3), STONE, at=(0, 0.86, 0))
    m.add(prism([(-0.13, 0.40), (0.13, 0.40), (0.13, 0.56), (0, 0.63), (-0.13, 0.56)], 0.03, 0.008), GOLD, at=(0, 0, 0.205), tilt=(-1, 0, 0))
    m.add(crescent(0.055, 0.02), MOON, at=(0.01, 0.50, 0.228), tilt=(0, 0, 20))
    # 받침, 가슴, 목가리개
    m.add(lathe([(0.15, 0.95), (0.13, 0.98), (0.07, 1.02), (0.09, 1.06)], 16, 0, 0.003), GOLD)
    chest = ball(0.27, 0.24, 0.175, 4)
    for v in chest.verts:
        # 가운데가 선 가슴판, 아래는 V자로 자른 듯 좁아진다.
        v.co.z += max(0, v.co.z) * 0.35 * max(0, 1 - abs(v.co.x) * 6)
        if v.co.y < 0:
            v.co.x *= 1 + v.co.y * 1.7
    m.add(chest, STEEL, at=(0, 1.22, 0))
    m.add(tube([(-0.20, 1.31, 0.13), (-0.11, 1.17, 0.185), (0, 1.08, 0.20), (0.11, 1.17, 0.185), (0.20, 1.31, 0.13)], 0.014, 6, 5), GOLD)
    for k, r in enumerate((0.155, 0.135, 0.118)):
        m.add(hoop(r, 0.055, 0.018, 24, 0.002), STEEL if k % 2 == 0 else GOLD, at=(0, 1.385 + k * 0.042, 0))
    for side in (-1, 1):
        for k in range(3):
            plate = ball(0.150 - k * 0.012, 0.115, 0.150 - k * 0.008, 3)
            bmesh.ops.delete(plate, geom=[f for f in plate.faces if f.calc_center_median().y < -0.02], context="FACES")
            m.add(plate, STEEL, at=(side * (0.285 + k * 0.035), 1.29 - k * 0.055, 0), tilt=(0, 0, -side * (24 + k * 16)))
        m.add(hoop(0.128, 0.018, 0.012, 20, 0), GOLD, at=(side * 0.37, 1.175, 0), tilt=(0, 0, -side * 56))
        m.add(rivets([(side * 0.30, 1.40, 0.055), (side * 0.36, 1.36, 0.06)], 0.014, (side * 0.4, 0.8, 0.4)), GOLD)
    # 투구. 앞으로 뾰족한 면갑
    m.add(lathe(rounded([(0.115, 1.49), (0.135, 1.54), (0.150, 1.64), (0.150, 1.75), (0.105, 1.85), (0.001, 1.885)], 3), 26, 0, 0.001), STEEL)
    visor = lathe(rounded([(0.110, 1.475), (0.142, 1.53), (0.168, 1.60), (0.166, 1.655)], 3), 48, 0, 0)
    bmesh.ops.delete(visor, geom=[f for f in visor.faces if f.calc_center_median().z < -0.01 or len(f.verts) > 4], context="FACES")
    for v in visor.verts:
        # 콧날이 선다.
        v.co.z *= 1 + 0.42 * max(0, 1 - abs(v.co.x) * 6.5) * max(0, 1 - abs(v.co.y - 1.60) * 5.5)
    m.add(visor, STEEL)
    # 눈 틈 위의 이마띠와 콧날, 뺨의 숨구멍
    m.add(put(hoop(0.150, 0.060, 0.016, 30, 0.001)), GOLD, at=(0, 1.745, 0))
    m.add(put(hoop(0.152, 0.042, 0.008, 30, 0)), INK, at=(0, 1.688, 0))
    m.add(brick(0.024, 0.075, 0.03, 0.006, 1), GOLD, at=(0, 1.655, 0.158))
    m.add(tube([(0, 1.655, 0.232), (0, 1.60, 0.243), (0, 1.53, 0.212), (0, 1.485, 0.150)], [0.008, 0.010, 0.007], 6, 4), GOLD)
    m.add(rivets([(0.166 * math.sin(k * 0.42), 1.745, 0.166 * math.cos(k * 0.42)) for k in range(-3, 4)], 0.011, [(math.sin(k * 0.42), 0, math.cos(k * 0.42)) for k in range(-3, 4)]), RUBY)
    for side in (-1, 1):
        for k in range(8):
            a = side * (0.40 + 0.17 * (k % 4))
            m.add(brick(0.008, 0.030, 0.012, 0, 1), INK, at=(0.166 * math.sin(a), 1.590 - 0.046 * (k // 4), 0.166 * math.cos(a) * (1.04 if k % 4 == 0 else 1)), tilt=(0, math.degrees(a), 0))
        m.add(put(lathe([(0.045, 0), (0.040, 0.018), (0.015, 0.032)], 12, 0, 0), (side * 0.150, 1.665, 0.0), (0, 0, -side * 90)), GOLD)
    comb = lambda t: (0, 1.72 + 0.20 * math.sin(math.pi * (0.22 + 0.72 * t)), 0.13 - 0.30 * t)
    m.add(tube([comb(t / 6) for t in range(7)], [0.012, 0.024, 0.026, 0.014], 6, 3), GOLD)
    for k in range(38):
        t = k / 37
        x, y, z = comb(t)
        m.add(leaf(0.24 + 0.16 * t, 0.075, bend=1.3, fold=0.3, round=0.5), PLUME, at=(random.uniform(-0.016, 0.016), y, z), tilt=(-78 - 62 * t + random.uniform(-7, 7), 180 + random.uniform(-20, 20), 0))
    # 어깨에서 엉덩이로 두른 띠
    rings = []
    for x, y, z, w in ((-0.30, 1.43, -0.06, 0.05), (-0.26, 1.44, 0.10, 0.06), (-0.12, 1.36, 0.215, 0.07), (0.06, 1.24, 0.245, 0.075), (0.19, 1.12, 0.185, 0.07), (0.23, 0.98, 0.20, 0.06), (0.24, 0.93, 0.275, 0.06), (0.25, 0.76, 0.285, 0.075), (0.26, 0.56, 0.275, 0.09)):
        lean = min(1, max(0, (1.45 - y) * 2.2)) if y > 1 else 1
        rings.append([Vector((x + w * f * lean * 0.9, y + w * f * (1 - lean * 0.45) * (y > 1), z + 0.022 * math.sin(f * 7))) for f in (-1, -0.5, 0, 0.5, 1)] + [Vector((x + w * f * lean * 0.9, y + w * f * (1 - lean * 0.45) * (y > 1), z - 0.02)) for f in (1, -1)])
    m.add(loft(rings), VIOLET)
    m.add(brick(0.20, 0.035, 0.05, 0.006), LACE, at=(0.26, 0.535, 0.268))
    for k in range(6):
        m.add(lathe([(0.015, -0.07), (0.010, 0)], 5, 0, 0), LACE, at=(0.18 + 0.032 * k, 0.54, 0.268))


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
    # 배에 그린 달과 별
    m.add(crescent(0.085, 0.02), GOLD, at=(0, 0.54, 0.300), tilt=(6, 0, 25))
    for x, y in ((0.15, 0.58), (-0.15, 0.50), (0.12, 0.44), (-0.13, 0.60)):
        m.add(star(0.032, 0.014), GOLD, at=(x, y, math.sqrt(0.298 ** 2 - x * x)), tilt=(0, math.degrees(math.asin(x / 0.30)), x * 90))
    for side in (-1, 1):
        m.add(tube([(side * 0.27, 0.70, 0), (side * 0.40, 0.76, 0), (side * 0.41, 0.93, 0), (side * 0.27, 1.02, 0), (side * 0.18, 0.96, 0)], [0.024, 0.028, 0.024, 0.020, 0.016], 8, 5), GOLD)
        m.add(put(spiral(0.010, 0.055, 1.4, [0.008, 0.014]), (side * 0.425, 1.00, 0), (0, 90 - side * 90, 0)), GOLD)
        m.add(put(leaf(0.13, 0.08, bend=0.8, fold=0.4), (side * 0.38, 0.77, 0), (30, side * 90, 0)), GOLD)
    # 금으로 메운 금
    for path in ([(0.10, 0.79), (0.16, 0.71), (0.13, 0.60), (0.19, 0.50), (0.15, 0.40)], [(0.13, 0.60), (0.06, 0.52)]):
        def skin(x, y):
            r = np.interp(y, [p[1] for p in body], [p[0] for p in body]) + 0.004
            return x, y, math.sqrt(max(0, r * r - x * x))
        m.add(tube([skin(-x, y) for x, y in path], 0.006, 4, 1), GOLD)
    for k, (x, z, tall, turn) in enumerate(((-0.10, 0.02, 0.92, -26), (0.09, 0.03, 0.80, 24), (0.0, -0.04, 1.08, -3), (-0.05, 0.06, 0.62, -44), (0.08, -0.02, 0.98, 13), (0.04, 0.07, 0.55, 48))):
        a = math.radians(turn)
        way = lambda t: (x + math.sin(a) * tall * t * (0.55 + 0.45 * t), 0.98 + math.cos(a) * tall * t, z + 0.10 * t * t)
        m.add(tube([way(t) for t in (0, 0.33, 0.66, 1)], [0.010, 0.005], 5, 3), WAX)
        for n in range(16):
            t = 0.30 + 0.70 * n / 15
            for side in (-1, 1):
                m.add(leaf(0.15 + 0.07 * math.sin(math.pi * t), 0.035, bend=0.4, fold=0.2, steps=2), FEATHER, at=way(t), tilt=(-90, 0, -turn + side * (66 - 52 * t)))
        x1, y1, z1 = way(0.93)
        for r, coat, front in ((0.085, GOLD, 0.010), (0.060, CHINA, 0.018), (0.032, MINT, 0.026)):
            m.add(put(lathe([(r, 0), (r * 0.9, 0.006), (0, 0.006)], 14, 0, 0), tilt=(90, 0, 0), size=(1, 1.25, 1)), coat, at=(x1, y1 - r * 0.2, z1 + front), tilt=(0, 0, -turn))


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
    m.add(hoop(0.345, 0.05, 0.03, 32, 0.003), GOLD, at=(0, 0.40, 0))
    top = [(0.27, 1.60), (0.22, 1.57), (0.12, 1.60), (0.001, 1.58)]
    m.add(jagged(fluted([(0.335, 0.36), (0.325, 0.70), (0.315, 1.05), (0.310, 1.30), (0.306, 1.48), (0.304, 1.60), *top], 12, 0.11), None, 1.45), MARBLE)
    # 떠 있는 도막 둘
    middle = jagged(fluted([(0.001, 1.92), (0.15, 1.88), (0.292, 1.90), (0.295, 2.02), (0.290, 2.14), (0.288, 2.24), (0.15, 2.26), (0.001, 2.25)], 12, 0.11), 1.97, 2.19, 0.08)
    m.add(put(middle, (0.05, 0, 0.02), (4, 12, -5)), MARBLE)
    crown = jagged(fluted([(0.001, 2.46), (0.15, 2.44), (0.280, 2.46), (0.283, 2.60), (0.285, 2.72)], 12, 0.11), 2.52, None, 0.07)
    m.add(put(crown, (0.88, 0.09, 0), (-5, 30, 21)), MARBLE)
    def cap(bm, coat):
        m.add(put(bm, (0.88, 0.09, 0), (-5, 30, 21)), coat)
    cap(lathe([(0.29, 2.70), (0.33, 2.74), (0.31, 2.78), (0.38, 2.90), (0.40, 2.93), (0.30, 2.96), (0, 3.02)], 28, 0, 0.005), GOLD)
    for at, w, turn in (((-0.10, 2.90, 0.06), 0.62, 20), ((0.20, 2.93, -0.14), 0.40, 60), ((0.17, 2.90, 0.17), 0.30, 110)):
        cap(put(rock(w, w * 0.62, w * 0.8, 3, 9, 0.16, 0), at, (0, turn, 0)), STONE)
    for k in range(8):
        cap(put(put(leaf(0.24, 0.15, bend=-0.9, fold=0.2, round=0.5, steps=4), (0, 2.72, 0.285), (-62, 0, 0)), tilt=(0, k * 45, 0)), GOLD)
    # 사이에 뜬 조각
    for k in range(9):
        a, y = k * 2.4, 1.70 + (k % 5) * 0.17
        r = random.uniform(0.18, 0.44)
        m.add(rock(*(random.uniform(0.06, 0.15) for _ in range(3)), 2, 9, 0.1, 0), MARBLE, at=(r * math.sin(a), y, r * math.cos(a)), tilt=(k * 40, k * 70, 0))
    # 감긴 리본과 발치의 부스러기
    wrap = [(0.345 * math.sin(t * 0.62), 0.62 + t * 0.052, 0.345 * math.cos(t * 0.62)) for t in range(-2, 16)]
    band = tube(wrap, 0.05, 8, 2)
    for v in band.verts:
        # 관을 기둥에 눌러 납작한 띠로 만든다.
        far = math.hypot(v.co.x, v.co.z)
        k = (0.345 + (far - 0.345) * 0.22) / far
        v.co.x, v.co.z = v.co.x * k, v.co.z * k
    m.add(band, PLUM)
    x, y, z = wrap[-1]
    m.add(tube([wrap[-1], (x * 1.15, y - 0.05, z * 1.2), (x * 1.3, y - 0.30, z * 1.25), (x * 1.2, y - 0.52, z * 1.4)], [0.03, 0.04, 0.05], 6, 4), PLUM)
    for at, w, h in (((0.52, 0.0, 0.34), 0.34, 0.24), ((-0.50, 0, 0.38), 0.24, 0.17), ((0.28, 0, 0.54), 0.16, 0.10), ((-0.26, 0, 0.55), 0.13, 0.09)):
        m.add(rock(w, h, w * 0.85, 3), MARBLE, at=at, tilt=(0, w * 700, 0))


# ---- 바닥에 깔린 구름. 디딜 것으로 보이지 않게 납작하다.

def puff(at, r):
    """둥근 구름 한 덩이. 위는 달빛을 받아 밝고 밑은 짙은 보라다."""
    bm = ball(r, r * 0.86, r * 0.92, 3)
    grain, luck, soft = layers(bm)
    seed = Vector((at[0] * 9, at[2] * 7, r * 30))
    for v in bm.verts:
        n = v.co.normalized()
        v.co *= 1 + noise.noise(v.co * (2.2 / r) + seed) * 0.10
        # 덩이마다 따로 음영이 지면 구긴 종이처럼 보인다. 구름 전체의 둥근 면을 섞는다.
        whole = Vector((at[0] + v.co.x, (at[1] + v.co.y) * 2.2 + 0.1, at[2] + v.co.z)).normalized()
        v[soft] = (n * 0.45 + whole).normalized()
        v[grain], v[luck] = (0.30 + 0.45 * n.y + 1.5 * (at[1] + v.co.y), 0.2, 1), 0.5
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if all(v.co.y + at[1] < -0.03 for v in f.verts)], context="FACES")
    return bm


def cloud_tuft(m):
    spots = [((0.05, 0.06, -0.05), 0.36), ((0.38, 0.02, 0.06), 0.27), ((-0.32, 0.03, -0.02), 0.30), ((0.20, 0.0, 0.26), 0.25), ((-0.16, 0.0, 0.26), 0.27), ((0.10, 0.0, -0.30), 0.24), ((-0.30, -0.02, -0.26), 0.18),
             ((0.60, -0.02, 0.16), 0.14), ((-0.58, -0.02, 0.12), 0.16), ((0.38, -0.03, -0.22), 0.16), ((0.02, -0.03, 0.50), 0.13), ((-0.74, -0.03, 0.20), 0.09), ((0.74, -0.03, 0.22), 0.08), ((0.52, -0.03, -0.30), 0.10)]
    for (x, y, z), r in spots:
        m.add(puff((x, y, z), r), CLOUD, at=(x * 1.25, y * 0.4, z), size=(1.3, 0.42, 1.0))


# ---- 별 모빌

def star_mobile(m):
    m.add(hoop(0.035, 0.016, 0.012, 12, 0), GOLD, at=(0, -0.04, 0), tilt=(90, 0, 0))
    m.add(tube([(0, -0.07, 0), (0, -0.52, 0)], 0.009, 6, 1), LACE)
    m.add(lathe(rounded([(0.004, -0.56), (0.05, -0.52), (0.065, -0.47), (0.03, -0.42), (0.01, -0.36)], 3), 12, 0, 0), GOLD)
    m.add(hoop(0.60, 0.05, 0.016, 48, 0.002), GOLD, at=(0, -0.62, 0), tilt=(5, 0, 7))
    m.add(hoop(0.43, 0.04, 0.014, 40, 0.002), BRASS, at=(0, -0.62, 0), tilt=(62, 20, 0))
    m.add(hoop(0.34, 0.03, 0.012, 36, 0.002), GOLD, at=(0, -0.62, 0), tilt=(80, 90, 0))
    for k in range(4):
        a = math.radians(45 + 90 * k)
        m.add(tube([(0, -0.44, 0), (0.60 * math.sin(a), -0.60, 0.60 * math.cos(a))], 0.006, 4, 1), LACE)
    for k in range(24):
        a = k * math.tau / 24
        m.add(ball(0.012, 0.012, 0.012, 1), MOON, at=(0.622 * math.sin(a), -0.62 + 0.622 * math.sin(a) * 0.12 - 0.622 * math.cos(a) * 0.087, 0.622 * math.cos(a)))
    # 가운데의 달
    m.add(crescent(0.25, 0.07), MOON, at=(0.0, -0.64, 0), tilt=(0, 14, 22))
    m.add(tube([(0, -0.90, 0), (0.02, -1.06, 0)], 0.005, 4, 1), LACE)
    m.add(star(0.15, 0.05), GOLD, at=(0.02, -1.20, 0), tilt=(0, 20, 6))
    hung = [(0.40, "star", 0.12), (0.62, "world", 0.10), (0.30, "star", 0.095), (0.78, "cloud", 0.12), (0.46, "moon", 0.12), (0.88, "star", 0.11), (0.34, "world", 0.075), (0.66, "star", 0.085)]
    for k, (long, kind, r) in enumerate(hung):
        a = k * math.tau / 8 + 0.2
        x, z = 0.60 * math.sin(a), 0.60 * math.cos(a)
        y = -0.62 + x * 0.12 - z * 0.087
        m.add(tube([(x, y, z), (x, y - long, z)], 0.005, 4, 1), LACE)
        bead([(x, y - long * t, z) for t in (0.35, 0.60)], 0.017, m, RUBY if k % 2 else JADE)
        at = (x, y - long - r * 0.9, z)
        if kind == "star":
            m.add(star(r, r * 0.35), GOLD, at=at, tilt=(0, k * 37, 5))
        elif kind == "moon":
            m.add(crescent(r, r * 0.35), MOON, at=at, tilt=(0, -20, 15))
        elif kind == "world":
            m.add(ball(r, r, r, 3), CHINA, at=at)
            m.add(hoop(r * 1.32, r * 0.10, r * 0.34, 24, 0), GOLD, at=at, tilt=(24, 0, 16))
        else:
            for dx, dy, s in ((0, 0.01, 1), (0.11, -0.02, 0.72), (-0.11, -0.02, 0.76)):
                m.add(ball(r * s * 0.85, r * s * 0.75, r * s * 0.6, 2), CLOUD, at=(at[0] + dx, at[1] + dy, at[2]))


# ---- 사슬 등. 유리창의 가운데는 dressing/heart.rs의 GLASS와 같다.

def chain_lamp(m):
    m.add(put(lathe([(0.09, 0), (0.08, 0.025), (0.03, 0.04)], 14, 0, 0), tilt=(180, 0, 0)), GOLD)
    m.add(chain([(0, -0.03, 0), (0, -0.92, 0)], 0.105, 0.012), GOLD)
    m.add(hoop(0.045, 0.02, 0.014, 14, 0), GOLD, at=(0, -0.95, 0), tilt=(90, 0, 0))
    m.add(hexed([(0.03, -1.02), (0.05, -1.05), (0.045, -1.08), (0.09, -1.12), (0.20, -1.20), (0.225, -1.215), (0.225, -1.24), (0.17, -1.25)], bevel=0.006, wear=0.002), GOLD)
    m.add(hexed([(0.150, -1.60), (0.172, -1.45), (0.150, -1.24)], bevel=0, wear=0), FLAME)
    for k in range(6):
        a, b = math.radians(30 + 60 * k), math.radians(60 * k)
        s, c = math.sin(a), math.cos(a)
        m.add(tube([(0.187 * s, -1.24, 0.187 * c), (0.212 * s, -1.42, 0.212 * c), (0.187 * s, -1.60, 0.187 * c)], 0.015, 6, 4), GOLD)
        m.add(put(spiral(0.008, 0.045, 1.3, [0.005, 0.010]), (0.262 * s, -1.200, 0.262 * c), (0, 30 + 60 * k - 90, 0)), GOLD)
        # 창마다 별 하나
        m.add(star(0.058, 0.010), GOLD, at=(0.172 * math.sin(b), -1.43, 0.172 * math.cos(b)), tilt=(0, 60 * k, 0))
        for y in (-1.335, -1.525):
            m.add(brick(0.175, 0.010, 0.010, 0.002), GOLD, at=(0.170 * math.sin(b), y, 0.170 * math.cos(b)), tilt=(0, 60 * k, 0))
        m.add(gem(0.018, 0.085), MOON, at=(0.175 * s, -1.755, 0.175 * c))
    m.add(hexed([(0.17, -1.595), (0.205, -1.615), (0.205, -1.64), (0.14, -1.68), (0.05, -1.73), (0.03, -1.76)], bevel=0.006, wear=0.002), GOLD)
    m.add(ball(0.04, 0.04, 0.04, 2), RUBY, at=(0, -1.78, 0))
    tassel(m, (0, -1.83, 0), 0.20, 0.034, PLUM)


# ---- 보물 더미. 동전은 게임의 동전으로 보이지 않게 작고 어둡다.

def treasure_heap(m):
    for v in (mound := ball(0.72, 0.36, 0.45, 3, 0.02)).verts:
        v.co.y = max(v.co.y, -0.01)
    m.add(mound, HOARD)
    for k in range(230):
        # 봉긋한 겉면에 고르게 흩고 면을 따라 눕힌다.
        y, a = 0.985 - 0.96 * (k + 0.5) / 230, k * 2.39996
        s = math.sqrt(1 - y * y)
        way = Vector((s * math.cos(a) / 0.72, y / 0.36, s * math.sin(a) / 0.45)).normalized() + Vector([random.uniform(-0.45, 0.45) for _ in range(3)])
        coin = lathe([(0.046, 0), (0.046, 0.013)], 8, 0, 0)
        bmesh.ops.delete(coin, geom=[f for f in coin.faces if f.calc_center_median().y < 0.001], context="FACES")
        coin.transform(UP.rotation_difference(way).to_matrix().to_4x4())
        m.add(coin, GOLD if k % 3 else BRASS, at=(s * math.cos(a) * 0.72, y * 0.36, s * math.sin(a) * 0.45))
    # 반쯤 열린 궤
    at, tilt = (-0.38, 0.16, -0.12), (6, 16, 5)
    def part(bm, coat, *place):
        m.add(put(bm, *place), coat, at=at, tilt=tilt)
    part(brick(0.52, 0.24, 0.34, 0.012), WOOD)
    part(brick(0.46, 0.02, 0.28, 0.0), PLUM, (0, 0.235, 0))
    for x in (-0.20, 0, 0.20):
        part(brick(0.045, 0.25, 0.355, 0.006), GOLD, (x, -0.004, 0))
    lid = [(0.17 * math.cos(math.pi * k / 8), 0.13 * math.sin(math.pi * k / 8)) for k in range(9)]
    part(prism(lid, 0.53, 0.008), WOOD, (0, 0.33, -0.21), (0, 90, 0), (1, 1, 1))
    for x in (-0.20, 0, 0.20):
        part(prism([(p * 1.04, q * 1.05) for p, q in lid], 0.045, 0.004), GOLD, (x, 0.33, -0.21), (0, 90, 0))
    part(brick(0.08, 0.09, 0.03, 0.008), GOLD, (0, 0.13, 0.175))
    # 왕관
    at, tilt = (0.16, 0.375, 0.06), (13, 20, -9)
    part(hoop(0.125, 0.05, 0.014, 28, 0.001), GOLD)
    for k in range(7):
        a = 360 * k / 7
        part(put(prism([(-0.052, 0), (0.052, 0), (0.030, 0.055), (0, 0.13), (-0.030, 0.055)], 0.014, 0.003), (0, 0.02, 0.132)), GOLD, (0, 0, 0), (0, a, 0))
        s, c = math.sin(math.radians(a)), math.cos(math.radians(a))
        part(ball(0.017, 0.017, 0.017, 1), MOON, (0.132 * s, 0.165, 0.132 * c))
        part(ball(0.014, 0.017, 0.010, 1), RUBY if k % 2 else JADE, (0.143 * s, 0.002, 0.143 * c))
    part(ball(0.115, 0.085, 0.115, 2), PLUM, (0, 0.02, 0))
    # 잔 둘, 기운 쟁반
    cup = [(0.055, 0), (0.05, 0.012), (0.014, 0.03), (0.012, 0.085), (0.026, 0.10), (0.056, 0.13), (0.066, 0.18), (0.064, 0.225), (0.056, 0.225), (0.050, 0.15), (0, 0.13)]
    for at, tilt in (((0.44, 0.27, 0.10), (8, 0, -14)), ((0.36, 0.10, 0.36), (68, 30, 0)), ((-0.10, 0.36, 0.10), (-6, 0, 9))):
        part(lathe(cup, 16, 0, 0.001), GOLD)
        bead_at = [(0.064 * math.sin(k * math.tau / 6), 0.17, 0.064 * math.cos(k * math.tau / 6)) for k in range(6)]
        for p in bead_at:
            part(ball(0.013, 0.013, 0.013, 1), RUBY, p)
    at, tilt = (0.66, 0.20, 0.10), (62, 28, 0)
    part(lathe([(0.10, 0), (0.17, 0.018), (0.19, 0.030), (0.175, 0.032), (0.10, 0.014), (0, 0.014)], 24, 0, 0.001), CHINA)
    part(star(0.075, 0.01), GOLD, (0, 0.02, 0), (90, 0, 0))
    # 비스듬히 꽂힌 류트
    at, tilt = (0.36, 0.26, -0.16), (-14, -18, -24)
    body = ball(0.17, 0.23, 0.11, 3)
    for v in body.verts:
        v.co.z = min(v.co.z, 0.012)
        v.co.x *= 1 - max(0, v.co.y) * 1.5
    part(body, LUTE, (0, 0.20, 0))
    part(put(lathe([(0.052, 0), (0.050, 0.004), (0, 0.004)], 18, 0, 0), tilt=(90, 0, 0)), INK, (0, 0.25, 0.012))
    part(put(hoop(0.050, 0.010, 0.010, 18, 0), tilt=(90, 0, 0)), GOLD, (0, 0.25, 0.014))
    part(brick(0.05, 0.42, 0.03, 0.006, 1), LUTE, (0, 0.38, 0))
    part(brick(0.07, 0.15, 0.03, 0.006, 1), LUTE, (0, 0.78, -0.012), (-28, 0, 0))
    part(brick(0.12, 0.016, 0.02, 0.003), GOLD, (0, 0.10, 0.018))
    for x in (-0.015, -0.005, 0.005, 0.015):
        part(tube([(x, 0.11, 0.030), (x, 0.80, 0.022)], 0.0018, 3, 1), WAX)
    for k in range(3):
        for side in (-1, 1):
            part(ball(0.013, 0.009, 0.009, 1), GOLD, (side * 0.045, 0.83 + k * 0.035, -0.03 - k * 0.018))
    # 흘러내린 진주 목걸이와 보석
    path = curve([(-0.32, 0.41, 0.03), (-0.26, 0.40, 0.14), (-0.20, 0.27, 0.32), (-0.05, 0.16, 0.42), (0.10, 0.24, 0.38), (0.12, 0.35, 0.24)], 9)
    bead(path[::2], 0.018, m, MOON)
    for at, tilt, coat in (((-0.52, 0.10, 0.34), 30, RUBY), ((0.10, 0.09, 0.46), 70, JADE), ((-0.18, 0.34, 0.22), 10, WATER), ((0.60, 0.05, 0.32), 50, RUBY), ((-0.66, 0.06, 0.16), 90, JADE)):
        m.add(gem(0.045, 0.075), coat, at=at, tilt=(40, tilt, 20))


# ---- 금테 거울

def mirror_frame(m):
    wide, tall = 0.44, 0.70
    y = 0.98
    m.add(put(lathe([(wide, 0), (wide, 0.012), (0, 0.012)], 48, 0, 0), size=(1, 1, tall / wide), tilt=(0, 0, 0)), MOON, at=(0, y, 0.05), tilt=(90, 0, 0))
    m.add(put(hoop(wide - 0.015, 0.10, 0.11, 56, 0.003), size=(1, 1, (tall + 0.02) / (wide + 0.02))), GOLD, at=(0, y, 0.055), tilt=(90, 0, 0))
    m.add(put(hoop(wide - 0.025, 0.02, 0.03, 56, 0), size=(1, 1, (tall + 0.02) / (wide + 0.02))), BRASS, at=(0, y, 0.115), tilt=(90, 0, 0))
    around = lambda a, k=1.0: ((wide + 0.045) * k * math.sin(a), y + (tall + 0.06) * k * math.cos(a))
    for k in range(40):
        px, py = around(k * math.tau / 40)
        m.add(ball(0.017, 0.017, 0.012, 1), GOLD, at=(px, py, 0.112))
    # 아래에서 위로 빗겨 오르는 잎 장식
    for side in (-1, 1):
        for k in range(15):
            a = side * math.radians(168 - 11 * k)
            px, py = around(a, 1.05)
            m.add(put(leaf(0.19, 0.115, bend=-0.5, fold=0.28, round=0.42), tilt=(90, 0, 180)), GOLD, at=(px, py, 0.045 + 0.010 * (k % 2)), tilt=(0, 0, -math.degrees(math.atan2(math.sin(a) * tall, math.cos(a) * wide)) + side * 34))
    for side in (-1, 1):
        for sx, sy, r in ((0.56, 1.42, 0.085), (0.50, 0.46, 0.09)):
            m.add(put(spiral(0.014, r, 1.7, [0.010, 0.024, 0.016], 6), size=(side, 1, 1)), GOLD, at=(side * sx, sy, 0.08))
        # 사자 발
        m.add(tube([(side * 0.24, 0.33, 0.05), (side * 0.33, 0.20, 0.07), (side * 0.34, 0.07, 0.08)], [0.05, 0.04, 0.05], 8, 4), GOLD)
        m.add(ball(0.075, 0.05, 0.085, 2), GOLD, at=(side * 0.345, 0.045, 0.09))
        for toe in (-0.035, 0, 0.035):
            m.add(ball(0.020, 0.024, 0.026, 1), GOLD, at=(side * 0.345 + toe, 0.03, 0.165))
    # 꼭대기의 조개와 루비
    for k in range(9):
        a = (k - 4) * 21
        m.add(put(leaf(0.30 - 0.022 * abs(k - 4), 0.115, bend=-0.35, fold=-0.22, round=0.66, steps=4, tip=0.05), tilt=(90, 0, 180)), GOLD, at=(0, 1.735, 0.085 + 0.006 * (4 - abs(k - 4))), tilt=(0, 0, -a))
    m.add(ball(0.06, 0.07, 0.035, 2), RUBY, at=(0, 1.775, 0.13))
    m.add(put(hoop(0.058, 0.02, 0.014, 18, 0), size=(1, 1, 1.15)), GOLD, at=(0, 1.775, 0.125), tilt=(90, 0, 0))
    # 비친 빛줄기와, 왼쪽 아래에서 번진 금
    for x, low, high, w in ((-0.17, -0.34, 0.40, 0.045), (-0.075, -0.44, 0.50, 0.016), (0.10, -0.50, 0.10, 0.030)):
        m.add(prism([(x - w, y + low), (x + w, y + low), (x + w + (high - low) * 0.22, y + high), (x - w + (high - low) * 0.22, y + high)], 0.003, 0), SHEEN, at=(0, 0, 0.063))
    hub = (-0.20, y - 0.36)
    for k in range(7):
        a = 0.25 + k * 0.82
        p, line = Vector((*hub, 0.066)), []
        for _ in range(4):
            line.append(tuple(p))
            a += random.uniform(-0.35, 0.35)
            if (p.x / wide) ** 2 + ((p.y - y) / tall) ** 2 > 0.8:
                break
            p = p + Vector((math.cos(a), math.sin(a), 0)) * random.uniform(0.05, 0.11)
        if len(line) > 1:
            m.add(tube(line, [0.0045, 0.0015], 3, 1), NIGHT)
    # 한쪽에 걸쳐 흘러내린 천
    scarf = cloth(0.34, 1.12, 3, 0.045, (20, 16), 0.05)
    for v in scarf.verts:
        v.co.z += 0.16 - 0.05 * min(1, -v.co.y)
        v.co.x += 0.12 * math.sin(-v.co.y * 1.6)
    m.add(scarf, VIOLET, at=(0.36, 1.60, 0.0), tilt=(0, 0, 9))
    back = cloth(0.34, 0.30, 3, 0.02, (20, 3), 0.0)
    for v in back.verts:
        v.co.z += 0.16 * math.cos(min(1, -v.co.y / 0.12) * math.pi / 2) - 0.02
        v.co.y = 0.05 * math.sin(min(1, -v.co.y / 0.12) * math.pi) + 0.0 - max(0, -v.co.y - 0.12)
    m.add(back, VIOLET, at=(0.36, 1.60, 0.0), tilt=(0, 0, 9))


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
    # 테두리를 도는 마름모와 별
    for k in range(11):
        z = (k - 5) * 0.30
        for x in (-wide + 0.185, wide - 0.185):
            flat(star(0.062, 0.010) if k % 2 else prism([(-0.040, 0), (0, -0.085), (0.040, 0), (0, 0.085)], 0.010, 0), x, z, 0.024, LACE if k % 2 else TEAL)
    for k in range(4):
        for z in (-long + 0.205, long - 0.205):
            flat(prism([(-0.085, 0), (0, -0.040), (0.085, 0), (0, 0.040)], 0.010, 0), (k - 1.5) * 0.27, z, 0.024, TEAL if k % 2 else LACE)
    # 가운데의 폭풍의 눈: 겹친 마름모, 여덟 갈래 별, 달
    for r, y, coat in ((0.50, 0.029, LACE), (0.465, 0.033, NIGHT), (0.36, 0.037, TEAL)):
        flat(prism([(-r * 0.92, 0), (0, -r * 1.5), (r * 0.92, 0), (0, r * 1.5)], 0.010, 0), 0, 0, y, coat)
    points = [((0.30 if k % 4 == 0 else 0.20 if k % 2 == 0 else 0.085) * math.sin(math.tau * k / 16), (0.42 if k % 8 == 0 else 0.30 if k % 4 == 0 else 0.20 if k % 2 == 0 else 0.085) * math.cos(math.tau * k / 16)) for k in range(16)]
    flat(prism(points, 0.010, 0), 0, 0, 0.041, LACE)
    flat(crescent(0.082, 0.010), 0.012, 0, 0.046, NIGHT, 20)
    # 위아래의 소용돌이와 작은 별
    for end in (-1, 1):
        for side in (-1, 1):
            curl = spiral(0.020, 0.150, 1.6, [0.008, 0.016], 4)
            m.add(put(curl, tilt=(-90, 0, 0), size=(side, end, 0.5)), LACE, at=(side * 0.225, 0.030, end * 1.10))
            flat(leaf_flat(0.26, 0.09), side * 0.30, end * 0.80, 0.027, TEAL, side * end * 52 + (0 if end < 0 else 180))
        flat(star(0.095, 0.010), 0, end * 1.30, 0.027, LINEN)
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


# ---- 오르골

def music_box(m):
    m.add(brick(0.86, 0.05, 0.56, 0.014), WOOD, at=(0, 0.06, 0))
    for x, z in ((-0.38, -0.23), (0.38, -0.23), (-0.38, 0.23), (0.38, 0.23)):
        m.add(ball(0.05, 0.045, 0.05, 2), GOLD, at=(x, 0.04, z))
        m.add(brick(0.05, 0.27, 0.05, 0.010, 1), GOLD, at=(x * 1.035, 0.105, z * 1.05))
        m.add(ball(0.030, 0.030, 0.030, 2), GOLD, at=(x * 1.035, 0.385, z * 1.05))
    for z in (-0.235, 0.235):
        m.add(brick(0.76, 0.24, 0.035, 0.008), WOOD, at=(0, 0.11, z))
    for x in (-0.385, 0.385):
        m.add(brick(0.035, 0.24, 0.45, 0.008, 2), WOOD, at=(x, 0.11, 0))
    for y in (0.115, 0.335):
        m.add(brick(0.74, 0.018, 0.05, 0.005), GOLD, at=(0, y, 0.24))
    # 앞판의 음표 장식
    m.add(put(lathe([(0.075, 0), (0.07, 0.012), (0, 0.012)], 24, 0, 0), size=(1.5, 1, 1)), NIGHT, at=(0, 0.235, 0.252), tilt=(90, 0, 0))
    m.add(put(hoop(0.073, 0.02, 0.014, 28, 0), size=(1.5, 1, 1)), GOLD, at=(0, 0.235, 0.258), tilt=(90, 0, 0))
    m.add(crescent(0.045, 0.014), GOLD, at=(0.01, 0.235, 0.270), tilt=(0, 0, 20))
    for side in (-1, 1):
        m.add(put(spiral(0.010, 0.07, 1.6, [0.006, 0.012]), size=(side, 1, 1)), GOLD, at=(side * 0.24, 0.235, 0.258))
        m.add(star(0.024, 0.01), GOLD, at=(side * 0.335, 0.27, 0.258))
    # 속: 벨벳, 돌림통과 빗
    m.add(brick(0.73, 0.02, 0.43, 0.004), PLUM, at=(0, 0.25, 0))
    drum = lathe([(0.075, -0.17), (0.075, 0.17)], 20, 0, 0)
    m.add(put(drum, tilt=(0, 0, 90)), BRASS, at=(-0.17, 0.30, 0.06))
    pins = [(-0.17 + random.uniform(-0.15, 0.15), a) for a in (random.uniform(0.1, 3.0) for _ in range(30))]
    m.add(rivets([(x, 0.30 + 0.074 * math.sin(a), 0.06 + 0.074 * math.cos(a)) for x, a in pins], 0.008, [(0, math.sin(a), math.cos(a)) for _, a in pins]), GOLD)
    for k in range(12):
        m.add(brick(0.018, 0.008, 0.13 - k * 0.005, 0.002, 2), STEEL, at=(-0.305 + k * 0.025, 0.345, 0.165 - k * 0.002))
    # 뒤로 젖힌 뚜껑과 안쪽 거울
    at, tilt = (0, 0.36, -0.245), (-14, 0, 0)
    def part(bm, coat, *place):
        m.add(put(bm, *place), coat, at=at, tilt=tilt)
    arch = [(-0.42, 0), (0.42, 0), (0.42, 0.30), (0.30, 0.40), (0.12, 0.45), (0, 0.50), (-0.12, 0.45), (-0.30, 0.40), (-0.42, 0.30)]
    part(prism(arch, 0.045, 0.010), WOOD)
    part(prism([(x * 0.88, 0.03 + y * 0.87) for x, y in arch], 0.012, 0.003), NIGHT, (0, 0, 0.026))
    part(put(hoop(0.128, 0.03, 0.022, 28, 0), tilt=(90, 0, 0)), GOLD, (0, 0.23, 0.036))
    part(put(lathe([(0.130, 0), (0.130, 0.008), (0, 0.008)], 28, 0, 0), tilt=(90, 0, 0)), MOON, (0, 0.23, 0.030))
    for x, y in ((-0.27, 0.30), (0.27, 0.30), (-0.30, 0.12), (0.30, 0.12), (0.20, 0.38), (-0.20, 0.38)):
        part(star(0.030, 0.010), GOLD, (x, y, 0.036))
    part(tube([(x, y, 0.028) for x, y in arch + arch[:1]], 0.012, 6, 1), GOLD)
    part(star(0.075, 0.03), GOLD, (0, 0.535, 0))
    # 춤추는 도자기 인형
    x, z = 0.20, 0.03
    m.add(lathe([(0.10, 0.268), (0.10, 0.285), (0.085, 0.295), (0, 0.295)], 20, 0, 0), GOLD, at=(x, 0, z))
    m.add(tube([(x, 0.29, z), (x, 0.40, z)], [0.010, 0.012], 6, 1), PORCELAIN)
    m.add(tube([(x, 0.47, z), (x + 0.05, 0.42, z + 0.03), (x + 0.008, 0.375, z + 0.01)], [0.018, 0.010], 6, 3), PORCELAIN)
    for layer, (r, y, count) in enumerate(((0.15, 0.50, 13), (0.125, 0.515, 11), (0.09, 0.53, 9))):
        for k in range(count):
            m.add(leaf(r, 0.085, bend=0.5 - layer * 0.1, fold=0.25, round=0.65, tip=0.035), PLUME if layer != 1 else paint("petal", 0x8A5088, 0xE0A8B8, 0xF8E4DC), at=(x, y, z), tilt=(6 - layer * 14, k * 360 / count + layer * 11, 0))
    m.add(lathe(rounded([(0.028, 0.50), (0.024, 0.55), (0.036, 0.60), (0.028, 0.635), (0.012, 0.65), (0.012, 0.675)], 3), 12, 0, 0), PLUM, at=(x, 0, z))
    m.add(ball(0.040, 0.046, 0.042, 3), PORCELAIN, at=(x, 0.708, z), tilt=(0, 0, 12))
    m.add(ball(0.044, 0.044, 0.042, 2), INK, at=(x - 0.003, 0.720, z - 0.010))
    m.add(ball(0.022, 0.022, 0.022, 2), INK, at=(x - 0.012, 0.770, z - 0.012))
    for side in (-1, 1):
        m.add(tube([(x + side * 0.032, 0.622, z), (x + side * 0.088, 0.690, z + 0.02), (x + side * 0.050, 0.785, z + 0.02), (x + side * 0.012, 0.835, z + 0.02)], [0.013, 0.010, 0.007], 6, 4), PORCELAIN)
    # 손잡이와 늘어진 열쇠
    m.add(tube([(0.40, 0.22, 0), (0.50, 0.22, 0), (0.52, 0.22, 0), (0.525, 0.32, 0), (0.53, 0.335, 0)], 0.013, 6, 1), GOLD)
    m.add(put(lathe(rounded([(0.012, 0), (0.026, 0.03), (0.020, 0.07), (0.001, 0.085)], 3), 10, 0, 0), tilt=(0, 0, -90)), WOOD, at=(0.525, 0.33, 0))
    m.add(tube([(-0.40, 0.33, 0.24), (-0.46, 0.22, 0.29), (-0.44, 0.13, 0.31)], 0.006, 4, 4), LACE)
    m.add(hoop(0.026, 0.010, 0.010, 14, 0), GOLD, at=(-0.44, 0.10, 0.31), tilt=(90, 0, 0))
    m.add(brick(0.012, 0.062, 0.012, 0.003, 1), GOLD, at=(-0.44, 0.010, 0.31))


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
    # 윗면에 남은 난간과 금테
    m.add(brick(0.40, 0.11, 0.30, 0.015), MARBLE, at=(-0.08, 1.33, 0), tilt=(2, 14, -7))
    m.add(brick(0.24, 0.10, 0.20, 0.015), MARBLE, at=(-0.02, 1.43, -0.03), tilt=(6, 36, 6))
    m.add(brick(0.43, 0.03, 0.33, 0.006), GOLD, at=(-0.08, 1.31, 0), tilt=(2, 14, -7))
    # 앞면에 박힌 수정 무리
    for at, r, tall, tilt in (((0.10, 0.98, 0.26), 0.080, 0.50, (36, 22, 0)), ((0.24, 0.92, 0.22), 0.055, 0.32, (52, 62, 0)), ((-0.04, 0.94, 0.27), 0.050, 0.30, (46, -34, 0)), ((-0.60, 1.10, 0.14), 0.040, 0.22, (30, -30, 0))):
        m.add(hexed([(r * 0.8, 0), (r, tall * 0.7), (0.002, tall)], bevel=0, wear=0), MINT, at=at, tilt=tilt)


# ---- 장난감 더미

def toy_pile(m):
    # 기대앉은 곰
    at, tilt = (-0.14, 0.04, -0.06), (-10, 8, 7)
    def part(bm, coat, *place):
        m.add(put(bm, *place), coat, at=at, tilt=tilt)
    part(ball(0.21, 0.25, 0.18, 3, 0.012), FUR, (0, 0.24, 0))
    part(ball(0.135, 0.17, 0.05, 3, 0.004), LINEN, (0, 0.23, 0.145))
    part(ball(0.20, 0.175, 0.175, 3, 0.010), FUR, (0.01, 0.60, 0.03), (10, 0, -10))
    part(ball(0.095, 0.072, 0.075, 3), LINEN, (0.0, 0.555, 0.175))
    part(ball(0.030, 0.022, 0.018, 2), INK, (0.0, 0.590, 0.243))
    part(tube([(-0.032, 0.520, 0.236), (0, 0.535, 0.250), (0.032, 0.520, 0.236)], 0.0045, 4, 3), INK)
    part(brick(0.007, 0.05, 0.006, 0.001, 1), INK, (0, 0.532, 0.246))
    for side in (-1, 1):
        part(ball(0.072, 0.072, 0.034, 2, 0.006), FUR, (side * 0.150 + 0.022, 0.755 - side * 0.02, 0.01))
        part(ball(0.045, 0.045, 0.016, 2), PLUM, (side * 0.150 + 0.022, 0.752 - side * 0.02, 0.036))
        part(ball(0.072, 0.165, 0.075, 2, 0.008), FUR, (side * 0.225, 0.30, 0.075), (-38, 0, side * 24))
        part(ball(0.092, 0.092, 0.19, 3, 0.008), FUR, (side * 0.16, 0.075, 0.20), (0, side * 20, 0))
        part(ball(0.066, 0.068, 0.014, 2), LINEN, (side * 0.225, 0.078, 0.378), (0, side * 20, 0))
        # 단추 눈. 한쪽은 짝이 다르다.
        part(put(lathe([(0.027, 0), (0.025, 0.010), (0.016, 0.007), (0, 0.007)], 12, 0, 0), tilt=(90, 0, 0)), INK if side < 0 else GOLD, (side * 0.074 + 0.008, 0.635, 0.186), (0, side * 22, 0))
    for k in range(8):
        part(brick(0.030, 0.008, 0.010, 0.002), INK, (0.115 - 0.004 * k, 0.32 - k * 0.022, 0.158), (0, 25, 24))
    part(prism([(-0.05, -0.045), (0.05, -0.05), (0.045, 0.05), (-0.05, 0.04)], 0.014, 0), VIOLET, (-0.115, 0.70, 0.115), (-35, -25, 12))
    # 나비매듭
    for side in (-1, 1):
        part(ball(0.080, 0.045, 0.024, 2), PLUM, (side * 0.075, 0.425, 0.168), (0, 0, side * 16))
        part(tube([(side * 0.01, 0.42, 0.175), (side * 0.045, 0.36, 0.190), (side * 0.06, 0.28, 0.200)], [0.012, 0.024], 5, 3), PLUM)
    part(ball(0.030, 0.030, 0.026, 2), PLUM, (0, 0.425, 0.182))
    # 북
    at, tilt = (0.45, 0, -0.12), (0, 30, 0)
    part(lathe([(0.205, 0.02), (0.205, 0.30)], 24, 0, 0.002), NIGHT)
    part(lathe([(0.20, 0.30), (0.19, 0.325), (0, 0.325)], 24, 0, 0.002), PAGE)
    for y in (0.035, 0.29):
        part(hoop(0.204, 0.045, 0.018, 24, 0.002), GOLD, (0, y, 0))
    for k in range(10):
        a, b = k * math.tau / 10, (k + 0.5) * math.tau / 10
        part(tube([(0.215 * math.sin(a), 0.27, 0.215 * math.cos(a)), (0.215 * math.sin(b), 0.055, 0.215 * math.cos(b)), (0.215 * math.sin(a + math.tau / 10), 0.27, 0.215 * math.cos(a + math.tau / 10))], 0.006, 4, 1), LACE)
    for a, z in ((24, 0.03), (-31, -0.02)):
        part(tube([(-0.17, 0.340, z), (0.17, 0.340, z)], [0.008, 0.010], 6, 1), WOOD, (0, 0, 0), (0, a, 0))
        part(ball(0.021, 0.021, 0.021, 1), LINEN, (0.17 * math.cos(math.radians(a)) + z * math.sin(math.radians(a)), 0.342, z - 0.17 * math.sin(math.radians(a))))
    # 나무 블록
    glyphs = [star(0.052, 0.012), crescent(0.052, 0.012), put(spiral(0.008, 0.052, 1.6, 0.008))]
    for k, (at, tilt, coat) in enumerate((((-0.56, 0, 0.14), (0, 24, 0), WOOD), ((-0.60, 0, -0.10), (0, -12, 0), CHINA), ((-0.565, 0.17, 0.03), (0, 40, 0), RUBY))):
        part(box(0.17, 0.17, 0.17, 0.018, 0.004), WOOD)
        part(glyphs[k], GOLD, (0, 0.085, 0.088))
        for turn in (0, 90, 180, 270):
            for y in (0.012, 0.142):
                part(put(brick(0.135, 0.016, 0.006, 0.001), (0, y, 0.086)), coat, (0, 0, 0), (0, turn, 0))
    # 팽이
    at, tilt = (0.34, 0.01, 0.31), (0, 0, -38)
    part(lathe([(0.004, 0), (0.022, 0.035), (0.080, 0.085), (0.105, 0.125)], 20, 0, 0), PLUM)
    part(lathe([(0.106, 0.124), (0.108, 0.150), (0.075, 0.178)], 20, 0, 0), GOLD)
    part(lathe([(0.076, 0.177), (0.030, 0.195), (0.014, 0.205), (0.014, 0.262), (0.020, 0.270), (0, 0.275)], 20, 0, 0), TEAL)
    # 줄무늬 공과 나무칼
    at, tilt = (0.67, 0.105, 0.20), (20, 0, 30)
    for k in range(8):
        part(put(prismatic(0.105, k), tilt=(0, 45 * k, 0)), LINEN if k % 2 else VIOLET)
    part(ball(0.022, 0.012, 0.022, 1), GOLD, (0, 0.103, 0))
    at, tilt = (-0.42, 0.02, 0.34), (0, 0, -64)
    part(prism([(-0.030, 0.11), (0.030, 0.11), (0.028, 0.46), (0, 0.53), (-0.028, 0.46)], 0.022, 0.006), STEEL)
    part(brick(0.15, 0.03, 0.035, 0.008), GOLD, (0, 0.085, 0))
    part(brick(0.032, 0.10, 0.028, 0.007, 1), WOOD, (0, -0.01, 0))


def prismatic(r, k):
    """공을 세로로 여덟 쪽 낸 하나."""
    rings = []
    for i in range(9):
        t = math.pi * i / 8
        rings.append([(r * math.sin(t) * math.sin(a), r * math.cos(t), r * math.sin(t) * math.cos(a)) for a in (math.radians(45 * n / 3) for n in range(4))])
    bm = bmesh.new()
    rows = [[bm.verts.new(p) for p in ring] for ring in rings]
    for a, b in zip(rows, rows[1:]):
        for n in range(3):
            bm.faces.new((a[n], b[n], b[n + 1], a[n + 1]))
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    return grained(bm)


ATLASES = [
    ["Candelabra", "BookStacks", "ElementJars", "VelvetDrape"],
    ["KnightBust", "GildedUrn", "CrackedPillar", "CloudTuft"],
    ["StarMobile", "ChainLamp", "TreasureHeap", "MirrorFrame"],
    ["RugRolls", "MusicBox", "FloatingRocks", "ToyPile"],
]

# 화면에서는 2m짜리도 백 칸 남짓이라, 자리마다 수백 개를 놓을 수 있게 줄인다.
LIGHT = {
    "Candelabra": 3900, "BookStacks": 3600, "ElementJars": 4100, "VelvetDrape": 3300, "KnightBust": 3700, "GildedUrn": 3100, "CrackedPillar": 3200, "CloudTuft": 1100,
    "StarMobile": 2700, "ChainLamp": 2000, "TreasureHeap": 4600, "MirrorFrame": 2200, "RugRolls": 2000, "MusicBox": 3800, "ToyPile": 4000,
}


def lighter(make, count):
    def made(m):
        make(m)
        m.bm = slim(m.bm, count)
        layers(m.bm)
    return made


MAKERS = {
    "Candelabra": candelabra, "BookStacks": book_stacks, "ElementJars": element_jars, "VelvetDrape": velvet_drape,
    "KnightBust": knight_bust, "GildedUrn": gilded_urn, "CrackedPillar": cracked_pillar, "CloudTuft": cloud_tuft,
    "StarMobile": star_mobile, "ChainLamp": chain_lamp, "TreasureHeap": treasure_heap, "MirrorFrame": mirror_frame,
    "RugRolls": rug_rolls, "MusicBox": music_box, "FloatingRocks": floating_rocks, "ToyPile": toy_pile,
}

build({name: lighter(make, LIGHT[name]) if name in LIGHT else make for name, make in MAKERS.items()}, ATLASES, hanging={"VelvetDrape", "StarMobile", "ChainLamp", "FloatingRocks", "RugRolls"})
