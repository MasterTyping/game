"""두 주인공의 무기. 검 여덟 자루와 지팡이 여덟 자루를 만든다. 차례는 `sim/src/rpg.rs`의 `WEAPONS`와 같다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/arms.py -- game/assets/arms.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 쥐는 자리는 (0, -0.3, 0)이고 끝은 +y다. 1은 `anim.rs`의 `WAND_SIZE`다.
- 검의 날은 +z를 본다. 여덟 자루가 wanderers.py의 `blade`가 지은 칼집 하나에 꽂히므로 날의 굵기와 휜 정도는 같고, 새김과 날밑과 자루 끝만 다르다.
- 지팡이는 xy면을 앞으로 보고 만든다. 머리의 수정은 anim.rs의 `RING`에 있다.
- 이름에 Glow가 붙은 것은 원소의 빛깔로 물드는 데다. 희게 굽고 게임이 물들인다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from gothic import *
from kit import hoop, rock

STEEL, DUSK = (0xA4AEB8, 0x98A2AE), (0x6C6664, 0x625C5C)
BRASS = (0xB88E44, 0xA47C38)
BLACK = (0x1E1C22, 0x242228)
AMBER = (0x85541C, 0x774A16)
WOOD = (0x49301F, 0x553A26, 0x3E281A)
HIDE = (0x243A4C, 0x1E3342)
STONE = (0x7A6A58, 0x695A4A, 0x877560)
IVORY = (0xD8D0BC, 0xCAC0AA)
PALE = (0xFFFFFF, 0xE4E4E4, 0xF4F4F4, 0xCECECE)

# wanderers.py의 `blade`는 자루 끝에서 잰 거리로 적혀 있다. 그 1이 여기의 4.057이다.
SCALE = 1.42 / 0.35
GUARD = (0.1675 - 0.11) * SCALE - 0.3
HEAD = Vector((0, 0.45, 0))


def spine(y):
    """날이 등 쪽으로 휜 만큼."""
    return -0.16 * ((y + 0.3) / SCALE + 0.11 - 0.17) ** 2 * SCALE


def shrink(y):
    """날의 반폭과, 등 쪽으로 모이는 끝에서 남은 반폭."""
    slim = 0.0410 - 0.0060 * max(y, 0) / 1.77
    return slim, slim * (1 if y < 1.60 else math.sqrt(max(1 - ((y - 1.60) / 0.17) ** 2, 0)))


ALONG = [-0.10, 0.02, 0.2, 0.4, 0.6, 0.8, 1.0, 1.2, 1.4, 1.52, 1.60, 1.64, 1.68, 1.71, 1.74, 1.76, 1.768]


def section(y):
    """한 높이의 등과 날의 z, 그리고 가장 두꺼운 데의 반두께."""
    w, tip = shrink(y)
    back = spine(y) - w
    return back, back + 2 * tip, 0.0235 * (0.35 + 0.65 * tip / w)


def steel(m, colors):
    rings = []
    for y in ALONG:
        back, edge, thick = section(y)
        ridge = back + (edge - back) * 0.55
        rings.append([(0, y, edge), (thick, y, ridge), (thick * 0.8, y, back), (-thick * 0.8, y, back), (-thick, y, ridge)])
    m.add(loft(rings), colors)


def keen(m):
    """원소의 빛깔로 물든 날. 멀리서도 어느 검인지 이것으로 안다."""
    rings = []
    for y in ALONG[1:]:
        back, edge, thick = section(y)
        rings.append([(0, y, edge + 0.001), (thick + 0.001, y, back + (edge - back) * 0.55), (-thick - 0.001, y, back + (edge - back) * 0.55)])
    m.add(loft(rings), (0xFFFFFF,))
    # 등 쪽에서 보면 날의 빛이 가려 여느 쇠와 같으므로 등에도 한 줄을 물들인다.
    rings = []
    for y in ALONG[1:]:
        back, edge, thick = section(y)
        # 옆면은 등에서 능선으로 갈수록 두꺼워진다.
        far, wide = back + (edge - back) * 0.2, thick * (0.8 + 0.2 * 0.2 / 0.55) + 0.001
        rings.append([(wide, y, far), (thick * 0.8 + 0.001, y, back - 0.001), (-thick * 0.8 - 0.001, y, back - 0.001), (-wide, y, far)])
    m.add(loft(rings), (0xFFFFFF,))


def inlay(m, marks):
    """두 옆면에 새긴 빛. marks는 (y, 가운데, 반폭)의 줄들이고 폭은 날의 반폭에 대한 비율이다."""
    for path in marks:
        for side in (-1, 1):
            points = [(side * 0.0262, y, spine(y) + shrink(y)[0] * (c + k * h)) for y, c, h in path for k in (-1, 1)]
            rows = [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(len(path) - 1)]
            m.add(bent(points, [r if side > 0 else r[::-1] for r in rows]), (0xFFFFFF,))


def line(low, high, c, h, n=10):
    """양 끝이 뾰족한 줄. c와 h는 수이거나 0~1을 받는 함수다."""
    at = lambda f, t: f(t) if callable(f) else f
    return [(low + (high - low) * t, at(c, t), at(h, t) * min(1, 8 * t + 0.05, 8 * (1 - t) + 0.05)) for t in (k / n for k in range(n + 1))]


def oval(profile, sides=12, squash=0.82):
    """손에 맞게 옆으로 눌린 자루. `lathe`는 z를 누르므로 돌려 세운다."""
    bm = lathe(profile, sides, wear=0, squash=squash)
    bm.transform(Matrix.Rotation(math.pi / 2, 4, "Y"))
    return bm


def grip(m, pommel=True):
    """호박빛 가죽에 검은 끈을 엇갈려 감은 자루."""
    m.add(oval([(0.033, -0.70), (0.036, -0.50), (0.034, -0.30), (0.036, -0.09)]), AMBER)
    for way in (-1, 1):
        for k in (0, 1):
            turns = [(math.pi * (t * 3.5 + k)) * way for t in (n / 42 for n in range(43))]
            m.add(tube([(math.sin(a) * 0.031, -0.69 + 0.59 * n / 42, math.cos(a) * 0.037) for n, a in enumerate(turns)], 0.0088, 4, 1), BLACK)
    for y in (-0.70, -0.105):
        m.add(oval([(0.036, y - 0.02), (0.044, y - 0.012), (0.044, y + 0.012), (0.036, y + 0.02)]), BRASS)
    if pommel:
        m.add(oval([(0.0, -0.765), (0.034, -0.755), (0.046, -0.735), (0.044, -0.715), (0.034, -0.705)]), BRASS)
    # 날이 칼집에 물리는 놋쇠 깃
    m.add(loft([[(x * 0.026, y, spine(y) + z * 0.0415) for x, z in ((0, 1), (1, 0.4), (1, -1), (-1, -1), (-1, 0.4))] for y in (-0.06, 0.055)]), BRASS)


def plate(m, r, colors=BRASS, squash=0.86):
    """둥근 날밑."""
    m.add(oval([(r - 0.012, GUARD - 0.018), (r, GUARD - 0.010), (r, GUARD + 0.010), (r - 0.012, GUARD + 0.018)], 20, squash), colors)
    m.add(oval([(0.052, GUARD - 0.028), (0.058, GUARD), (0.052, GUARD + 0.028)], 12), BLACK)


def comet(ring, a, size):
    """고리를 따라 꼬리를 끌며 도는 둥근 별빛. 머리는 각 a에 있다."""
    trail = tube([ring(a - 0.13 * k) for k in range(10)], [size * (0.85 - 0.085 * k) for k in range(10)], 8, 1)
    bead = lathe(arc(0, 0, size, -90, 90, 8), 12, wear=0)
    bead.transform(Matrix.Translation(ring(a)))
    return bead, trail


def blaze(size, thin=0.4):
    """불꽃 모양의 결정. 흔들리는 끝이 +x로 말린다. 밑이 y=0이다."""
    rows = [(0.0, 0.08), (0.12, 0.20), (0.27, 0.24), (0.44, 0.19), (0.60, 0.12), (0.78, 0.06), (1.0, 0.0)]
    rings = [[((math.cos(a) * r - 0.07 * math.sin(y * 6.6)) * size, y * size, math.sin(a) * r * thin * size) for a in (math.tau * k / 8 for k in range(8))] for y, r in rows]
    return loft(rings)


def tear(size, sides=10):
    """위가 뾰족한 물방울. 가운데가 원점이다."""
    return lathe([(0, -size), (size * 0.5, -size * 0.86), (size * 0.74, -size * 0.45), (size * 0.66, 0), (size * 0.36, size * 0.5), (size * 0.12, size * 0.95), (0, size * 1.3)], sides, wear=0)


def gem(r, low, high, sides=6):
    return lathe([(0, -low), (r * 0.72, -low * 0.5), (r, 0), (r * 0.62, high * 0.55), (0, high)], sides, wear=0)


# ---- 검. m에는 쇠와 가죽을, lit에는 물들 빛을 붙인다.

def sword_plain(m, lit):
    steel(m, STEEL)
    grip(m)
    plate(m, 0.150)
    inlay(lit, [line(0.10, 1.45, -0.42, 0.20)])
    lit.add(oval([(0.024, -0.79), (0.030, -0.772), (0.024, -0.76)]), PALE)


def sword_fan(m, lit):
    """날밑에서 세 갈래의 가시가 부채처럼 펴진다."""
    steel(m, STEEL)
    grip(m)
    plate(m, 0.105)
    for side in (-1, 1):
        for lean, long in ((-38, 0.17), (0, 0.23), (38, 0.17)):
            a = math.radians(lean)
            tip = lambda far: (0, GUARD + math.sin(a) * far, side * (0.075 + math.cos(a) * far))
            m.add(tube([tip(0), tip(long * 0.5), tip(long)], [0.026, 0.020, 0.004], 6, 1), BRASS)
            lit.add(gem(0.024, 0.03, 0.03), PALE, tip(long * 0.95))
    keen(lit)
    inlay(lit, [line(0.10 + k * 0.48, 0.50 + k * 0.48, -0.30, 0.42, 6) for k in range(3)])


def sword_earth(m, lit):
    """거친 돌을 물린 묵직한 검."""
    steel(m, DUSK)
    grip(m, False)
    for at, size, turn in (((0, GUARD - 0.01, 0.105), (0.13, 0.14, 0.19), 0), ((0, GUARD - 0.01, -0.105), (0.13, 0.13, 0.18), 70), ((0, GUARD - 0.02, 0), (0.17, 0.09, 0.16), 140), ((0, -0.765, 0), (0.13, 0.13, 0.14), 30)):
        m.add(rock(*size, detail=2, cuts=9, rough=0.06, sink=0), STONE, (at[0], at[1] - size[1] / 2, at[2]), (0, turn, 0), loose=True)
    for z, y, lean in ((0.17, 0.02, 30), (0.10, 0.045, 8), (-0.16, 0.02, -32), (-0.10, 0.045, -8)):
        lit.add(gem(0.030, 0.05, 0.08, 5), PALE, (0, GUARD + y, z), (lean, 0, 0), loose=True)
    zig = [0, 0.5, -0.45, 0.35, -0.5, 0.4, -0.35, 0.45, -0.4, 0.3, 0]
    keen(lit)
    inlay(lit, [[(0.10 + 1.25 * k / 10, z * 0.8 - 0.1, 0.24 if 0 < k < 10 else 0.03) for k, z in enumerate(zig)]])


def sword_hopper(m, lit):
    """날밑 밑의 용수철과 자루 끝의 구슬."""
    steel(m, STEEL)
    grip(m, False)
    plate(m, 0.130)
    m.add(tube([(math.cos(a) * (0.066 + 0.032 * t), GUARD - 0.17 + 0.15 * t, math.sin(a) * (0.066 + 0.032 * t)) for t, a in ((n / 40, math.tau * 3.5 * n / 40) for n in range(41))], 0.013, 5, 1), BRASS)
    lit.add(lathe(arc(0, -0.785, 0.070, -90, 90, 8), 12, wear=0), PALE)
    m.add(hoop(0.066, 0.018, 0.012, 14, 0), BRASS, (0, -0.785, 0))
    keen(lit)
    inlay(lit, [line(y, y + 0.15, -0.15, 0.5, 6) for y in (0.12, 0.36, 0.60, 0.84, 1.08, 1.32)])


def sword_star(m, lit):
    """날밑을 기울어 도는 고리에 별빛 하나가 걸려 있다."""
    steel(m, STEEL)
    grip(m)
    plate(m, 0.095)
    lean = Matrix.Rotation(math.radians(28), 3, "X")
    ring = lambda a: lean @ Vector((math.cos(a) * 0.17, 0, math.sin(a) * 0.20)) + Vector((0, GUARD, 0))
    m.add(tube([ring(math.tau * k / 28) for k in range(29)], 0.010, 5, 1), BRASS)
    for piece in comet(ring, math.radians(90), 0.046):
        lit.add(piece, PALE)
    lit.add(gem(0.026, 0.03, 0.03), PALE, ring(math.radians(-90)))
    keen(lit)
    inlay(lit, [line(0.10, 1.40, -0.45, 0.09)] + [line(y - 0.03, y + 0.03, -0.12, lambda t: 0.62 * math.sqrt(max(1 - (2 * t - 1) ** 2, 0)), 10) for y in (0.35, 0.72, 1.08)])


def feather(length, wide):
    """+y로 뻗은 두툼한 깃. yz면에 눕고 끝이 +z로 휜다."""
    return loft([[(math.cos(a) * 0.016 * (1.1 - t), t * length, math.sin(a) * wide / 2 * math.sin(math.pi * min(t * 0.72 + 0.22, 1)) + 0.30 * length * t * t) for a in (math.tau * k / 6 for k in range(6))] for t in (n / 6 for n in range(7))])


def sword_wind(m, lit):
    """날밑의 두 쪽에서 자루 쪽으로 젖힌 깃."""
    steel(m, STEEL)
    grip(m)
    plate(m, 0.085)
    for side in (-1, 1):
        for lean, long, away in ((100, 0.27, 0.0), (126, 0.22, -0.025), (152, 0.16, -0.05)):
            piece = feather(long, 0.075)
            to, colors = (lit, PALE) if lean == 100 else (m, IVORY)
            to.add(piece, colors, (0, GUARD + away, side * 0.06), (lean * side, 0, 0))
    keen(lit)
    inlay(lit, [line(0.10 + k * 0.42, 0.62 + k * 0.42, lambda t: -0.60 + 0.95 * t * t, 0.22) for k in range(3)])


def sword_fire(m, lit):
    """불꽃이 핥는 날밑."""
    steel(m, DUSK)
    grip(m)
    plate(m, 0.090)
    for side in (-1, 1):
        # 불꽃의 끝은 날 쪽으로 말린다.
        lit.add(blaze(0.27, 0.5), PALE, (0, GUARD - 0.02, side * 0.075), (0, 90 * side, 0) if side > 0 else (0, -90, 0), loose=True)
        m.add(tube([(0, GUARD, side * 0.06), (0, GUARD - 0.05, side * 0.16), (0, GUARD + 0.02, side * 0.23)], [0.026, 0.020, 0.004], 6, 3), BRASS)
    keen(lit)
    inlay(lit, [line(0.08, 1.52, lambda t: -0.2 + 0.22 * math.sin(t * 26), lambda t: 0.62 - 0.34 * t + 0.14 * math.sin(t * 26 + 1.2), 30)])


def sword_water(m, lit):
    """물결로 말린 날밑과 물방울."""
    steel(m, STEEL)
    grip(m, False)
    plate(m, 0.080)
    for side in (-1, 1):
        curl = [(0, GUARD + y, side * z) for z, y in ((0.06, 0.0), (0.13, -0.045), (0.20, -0.02), (0.215, 0.045), (0.17, 0.070), (0.145, 0.035))]
        m.add(tube(curl, [0.024, 0.024, 0.018, 0.008], 6, 3), BRASS)
        lit.add(tear(0.052, 8), PALE, (0, GUARD - 0.085, side * 0.20))
    m.add(oval([(0.034, -0.75), (0.042, -0.735), (0.034, -0.71)]), BRASS)
    lit.add(tear(0.066, 8), PALE, (0, -0.80, 0), (180, 0, 0))
    keen(lit)
    inlay(lit, [line(0.08, 1.48, lambda t: -0.15 + phase * 0.42 * math.sin(t * 19), 0.17, 30) for phase in (-1, 1)])


# ---- 지팡이

def staff(m):
    """두 가닥이 서로를 감고 자란 나무 자루."""
    for turn in (0, math.pi):
        path, sizes = [], []
        for k in range(35):
            t = k / 34
            a, away = turn + t * math.tau * 2.45, 0.030 - 0.010 * t ** 6
            path.append((math.cos(a) * away + 0.014 * math.sin(t * math.tau), -1.83 + 1.35 * t, math.sin(a) * away))
            sizes.append(0.026 + 0.008 * t + 0.004 * math.sin(k * 1.7))
        m.add(tube(path, sizes, 7, 1), WOOD)
    m.add(lathe([(0.050, -0.14), (0.044, -0.04), (0.050, 0.06)], 8, wear=0), WOOD)
    m.add(lathe([(0.0, -1.90), (0.028, -1.885), (0.044, -1.80), (0.054, -1.76), (0.046, -1.72)], 8, wear=0), BRASS)
    # 쥐는 데에 감은 가죽
    m.add(lathe([(0.056, -0.50), (0.062, -0.47), (0.058, -0.30), (0.062, -0.13), (0.056, -0.10)], 10, wear=0), HIDE)
    for k in range(5):
        m.add(hoop(0.056, 0.016, 0.008, 10, 0), HIDE, (0, -0.44 + k * 0.07, 0), (8, 0, 0))
    for y in (-0.51, -0.09):
        m.add(hoop(0.054, 0.034, 0.016, 12, 0), BRASS, (0, y, 0))
    m.add(lathe([(0.050, 0.02), (0.074, 0.05), (0.060, 0.09), (0.082, 0.13), (0.050, 0.17)], 10, wear=0), BRASS)


def claws(m, r, high, count=4, turn=45, colors=BRASS, thick=0.020):
    """수정을 감싸 쥔 발톱."""
    for k in range(count):
        a = math.radians(turn + 360 * k / count)
        path = [(math.cos(a) * d, y, math.sin(a) * d) for d, y in ((0.045, 0.10), (r * 0.95, 0.22), (r * 1.18, 0.40), (r * 0.98, high))]
        m.add(tube(path, [thick, thick, thick * 0.8, 0.004], 5, 4), colors)


def staff_plain(m, lit):
    staff(m)
    claws(m, 0.155, 0.60)
    lit.add(gem(0.135, 0.22, 0.34), PALE, HEAD, loose=True)


def staff_fan(m, lit):
    """세 갈래의 가지 끝마다 수정이 하나씩 있다."""
    staff(m)
    for x in (-1, 0, 1):
        top = Vector((x * 0.29, 0.62 - abs(x) * 0.16, 0))
        m.add(tube([(x * 0.02, 0.10, 0), (x * 0.17, 0.22, 0), tuple(top - Vector((x * 0.02, 0.13, 0)))], [0.030, 0.024, 0.020], 6, 4), WOOD)
        m.add(hoop(0.024, 0.030, 0.018, 8, 0), BRASS, top - Vector((x * 0.02, 0.12, 0)), (0, 0, -x * 14))
        lit.add(gem(0.082, 0.13, 0.22), PALE, top, (0, 0, -x * 22), loose=True)


def staff_earth(m, lit):
    """돌덩이를 뚫고 수정이 돋았다."""
    staff(m)
    for at, size, turn in (((0, 0.28, 0), (0.36, 0.26, 0.30), 0), ((-0.15, 0.40, 0.02), (0.22, 0.26, 0.22), 60), ((0.16, 0.37, -0.02), (0.22, 0.22, 0.22), 130)):
        m.add(rock(*size, detail=2, cuts=10, rough=0.08, sink=0), STONE, (at[0], at[1] - size[1] / 2, at[2]), (0, turn, 0), loose=True)
    for x, lean, long in ((0.0, -4, 0.42), (-0.14, 26, 0.28), (0.15, -28, 0.25)):
        lit.add(gem(0.080, 0.10, long, 5), PALE, (x, 0.47, 0.03), (0, 0, lean), loose=True)


def staff_hopper(m, lit):
    """용수철 위에 얹힌 구슬."""
    staff(m)
    m.add(tube([(math.cos(a) * (0.075 + 0.075 * t), 0.12 + 0.24 * t, math.sin(a) * (0.075 + 0.075 * t)) for t, a in ((n / 52, math.tau * 3.6 * n / 52) for n in range(53))], 0.019, 5, 1), BRASS)
    lit.add(lathe(arc(0, 0, 0.165, -90, 90, 10), 16, wear=0), PALE, HEAD + Vector((0, 0.06, 0)))
    m.add(hoop(0.160, 0.030, 0.018, 20, 0), BRASS, HEAD + Vector((0, 0.06, 0)), (18, 0, 24))


def staff_star(m, lit):
    """수정을 기울어 도는 고리에 별빛 하나가 걸려 있다."""
    staff(m)
    claws(m, 0.105, 0.55, 3, 90, thick=0.016)
    lit.add(gem(0.095, 0.15, 0.20), PALE, HEAD, loose=True)
    lean = Matrix.Rotation(math.radians(-26), 3, "Z") @ Matrix.Rotation(math.radians(24), 3, "X")
    ring = lambda a: lean @ Vector((math.cos(a) * 0.29, 0, math.sin(a) * 0.29)) + HEAD
    m.add(tube([ring(math.tau * k / 36) for k in range(37)], 0.012, 5, 1), BRASS)
    for piece in comet(ring, math.radians(200), 0.075):
        lit.add(piece, PALE)
    lit.add(gem(0.036, 0.04, 0.04), PALE, ring(math.radians(10)))


def staff_wind(m, lit):
    """바람처럼 말린 머리에 깃이 달렸다."""
    staff(m)
    curl = [(math.cos(a) * r, 0.45 + math.sin(a) * r, 0) for a, r in ((math.radians(-62 + 415 * t), 0.33 - 0.19 * t) for t in (k / 34 for k in range(35)))]
    m.add(tube([(0.0, 0.08, 0), (0.05, 0.13, 0), *curl], [0.034, 0.032, 0.026, 0.012], 7, 1), WOOD)
    lit.add(gem(0.10, 0.13, 0.17), PALE, HEAD, loose=True)
    for lean, long, x, y in ((112, 0.34, -0.06, 0.16), (134, 0.28, -0.05, 0.10), (156, 0.20, -0.05, 0.04)):
        to, colors = (lit, PALE) if lean == 112 else (m, IVORY)
        piece = feather(long, 0.095)
        piece.transform(Matrix.Rotation(-math.pi / 2, 4, "Y"))
        to.add(piece, colors, (x, y, 0), (0, 0, lean))


def staff_fire(m, lit):
    """불꽃을 물고 벌어진 놋쇠 뿔."""
    staff(m)
    for side in (-1, 1):
        m.add(tube([(side * 0.04, 0.10, 0), (side * 0.19, 0.18, 0), (side * 0.25, 0.36, 0), (side * 0.17, 0.56, 0)], [0.028, 0.026, 0.018, 0.004], 6, 4), BRASS)
    lit.add(blaze(0.78, 0.7), PALE, (0, 0.13, 0), loose=True)
    for side, size in ((-1, 0.30), (1, 0.34)):
        lit.add(blaze(size, 0.7), PALE, (side * 0.10, 0.17, 0.03), (0, 0, -side * 26), (side, 1, 1), loose=True)


def staff_water(m, lit):
    """물결에 안긴 큰 물방울."""
    staff(m)
    for side in (-1, 1):
        curl = [(side * x, y, 0) for x, y in ((0.03, 0.10), (0.18, 0.16), (0.27, 0.32), (0.25, 0.50), (0.17, 0.54), (0.16, 0.45))]
        m.add(tube(curl, [0.030, 0.028, 0.020, 0.008], 6, 4), BRASS)
        lit.add(tear(0.062, 8), PALE, (side * 0.19, 0.05, 0))
    lit.add(tear(0.215, 12), PALE, HEAD)


SWORDS = [sword_plain, sword_fan, sword_earth, sword_hopper, sword_star, sword_wind, sword_fire, sword_water]
STAFFS = [staff_plain, staff_fan, staff_earth, staff_hopper, staff_star, staff_wind, staff_fire, staff_water]


def pieces(kind, makers):
    for n, make in enumerate(makers):
        yield f"{kind}{n}", lambda m, make=make: make(m, Part("빛")), {"wall": False, "deep": 0.1, "smooth": 28}
        yield f"{kind}Glow{n}", lambda m, make=make: make(Part("몸"), m), {"glow": True, "smooth": 28}


if __name__ == "__main__":
    export([*pieces("Sword", SWORDS), *pieces("Staff", STAFFS)])
