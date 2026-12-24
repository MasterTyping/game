"""태엽 탑의 건축과 기계. 시계판, 톱니, 괘종시계, 난간의 겉면, 관, 종처럼 벽과 바닥에 붙박인 것이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/clockwork.py -- \\
    game/assets/dressing/clockwork.glb [미리보기.png] [만들 모형 이름 ...]

도구와 색은 gothic.py의 것이고 텍스처가 없다. 만드는 함수에는 실제 크기(m)로 적고, 내보낼 때 BUILD에 적은 크기로 나눈다.
게임은 그 크기를 도로 곱한다(src/clock.rs). 그래서 넓고 얇은 것도 축마다 다르게 늘일 수 있고, 자리를 재는 상자가 모형과 맞는다.
게임이 빛깔을 입히는 것(톱니, 관, 통)은 잿빛이다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import curve, loft

OAK = (0x5E3D25, 0x6A4529, 0x523420, 0x744D2E)
PANEL = (0x7A5232, 0x855A37, 0x6E4A2D)
DEEP = (0x33221A, 0x3B281D)
STRAP = (0x343A44, 0x3E4550)
RAIL = (0x59606C, 0x636A76)
BLACK = (0x1A1C24, 0x20232C)
BRASS = (0xA87E36, 0xB1873E, 0x9C7430)
BRIGHT = (0xC79A48,)
# 바닥에 누우면 하늘빛에 하얗게 뜨므로 짙게 칠한다.
INLAY = (0x987030,)
BRONZE = (0x6E4F2C, 0x7A5831)
COPPER = (0x9A5836, 0xA5623E)
ENAMEL = (0xDCC08C, 0xD4B682, 0xE2C896)
NIGHT = (0x1F3E52, 0x24465A)
GREY = (0xB0B0B0, 0xA6A6A6, 0xBABABA)
ASH = (0x74767C, 0x6A6C74)
RUG = (0x2C4A52, 0x9A7838, 0xB8A684)

FLAT = (90, 0, 0)       # y축으로 돌린 것이 앞(+z)을 본다
LYING = (-90, 0, 0)     # xy 평면에 그린 것이 바닥에 눕는다


def prism(outline, z0, z1, b=0.0):
    """xy 평면의 윤곽을 z0에서 z1까지 세운 판. 앞 모서리만 b만큼 깎고 뒷면은 만들지 않는다. 윤곽은 시계 반대 방향이다."""
    n = len(outline)
    p = [Vector(q) for q in outline]
    inner = []
    for i in range(n):
        before, after = (p[i] - p[i - 1]).normalized(), (p[(i + 1) % n] - p[i]).normalized()
        way = (before + after).normalized()
        inner.append(p[i] + Vector((-way.y, way.x)) * b / max(way.dot(after), 0.45))
    points = [(*q, z0) for q in p] + [(*q, z1 - b) for q in p] + ([(*q, z1) for q in inner] if b else [])
    top = n * (2 if b else 1)
    rings = [(o + k, o + (k + 1) % n, o + n + (k + 1) % n, o + n + k) for o in ((0, n) if b else (0,)) for k in range(n)]
    return bent(points, rings + [range(top, top + n)])


def slab(x, y, w, h, z0, z1, b=0.0):
    """가운데가 (x, y)인 네모 판"""
    return prism([(x - w / 2, y - h / 2), (x + w / 2, y - h / 2), (x + w / 2, y + h / 2), (x - w / 2, y + h / 2)], z0, z1, b)


def strakes(n):
    """점 n개짜리 단면을 x의 -쪽에서 +쪽으로 민 면들"""
    return [(k, n + k, n + k + 1, k + 1) for k in range(n - 1)]


def spun(points, a):
    """12시에서 시계 방향으로 a도 돌린다."""
    turn = Matrix.Rotation(-math.radians(a), 2)
    return [turn @ Vector(p) for p in points]


def ring(r, n):
    return arc(0, 0, r, 360, 0, n)[:-1]


def boss(m, x, y, z, r, colors=BRASS, sides=8):
    """둥근 못머리"""
    m.add(lathe([(r, 0), (r * 0.9, r * 0.45), (r * 0.45, r * 0.8), (0, r * 0.85)], sides, wear=0), colors, (x, y, z), FLAT)


def sheet(cx, cy, r, n=6):
    """돌아가는 방향이 시계 반대인 원"""
    return arc(cx, cy, r, 0, 360, n)[:-1]


# ---- 시계

NUMERALS = ["XII", "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI"]


def numeral(text, tall):
    """로마 숫자를 이루는 획. 가운데 밑이 원점이다."""
    thick, thin, serif = tall * 0.16, tall * 0.075, tall * 0.07
    wide = {"I": tall * 0.30, "V": tall * 0.68, "X": tall * 0.70}
    x, out = -sum(wide[c] for c in text) / 2, []

    def stroke(a, b, w):
        out.append([(a - w / 2, 0), (a + w / 2, 0), (b + w / 2, tall), (b - w / 2, tall)])

    def foot(cx, y, w):
        out.append([(cx - w / 2, y), (cx + w / 2, y), (cx + w / 2, y + serif), (cx - w / 2, y + serif)])
    for c in text:
        w = wide[c]
        mid, side = x + w / 2, w * 0.33
        if c == "I":
            stroke(mid, mid, thick)
            foot(mid, 0, thick * 1.9)
            foot(mid, tall - serif, thick * 1.9)
        elif c == "V":
            stroke(mid, mid - side, thick)
            stroke(mid, mid + side, thin)
        else:
            stroke(mid + side, mid - side, thick)
            stroke(mid - side, mid + side, thin)
        if c in "VX":
            for s in (-1, 1):
                foot(mid + s * side, tall - serif, thick * 1.5)
                if c == "X":
                    foot(mid + s * side, 0, thick * 1.5)
        x += w
    return out


def clock_dial(m):
    """반지름 1인 시계판. 테, 분 눈금, 숫자를 새긴 법랑, 장미창 같은 살, 가운데의 해."""
    # 테의 쇠시리
    m.add(mould(ring(0.905, 60), [(0, 0.03), (0.004, 0.065), (0.02, 0.075), (0.03, 0.062), (0.042, 0.085), (0.062, 0.105), (0.078, 0.10), (0.084, 0.07), (0.095, 0.055), (0.095, 0.0)], True), BRASS)
    m.add(bent([(*p, 0.032) for p in arc(0, 0, 0.91, 0, 360, 60)[:-1]], [range(60)]), DEEP)
    for k in range(60):
        big = k % 5 == 0
        m.add(prism(spun([(-0.007 - 0.006 * big, 0.862), (0.007 + 0.006 * big, 0.862), (0.007 + 0.006 * big, 0.896), (-0.007 - 0.006 * big, 0.896)], k * 6), 0.03, 0.042), BRIGHT)
    for r in (0.845, 0.615):
        m.add(bar(ring(r, 48), 0.022, 0.03, 0.062, True), BRASS)
    for k, text in enumerate(NUMERALS):
        a = 30 * k
        # 숫자마다 법랑판 한 장. 이음매로 바탕이 비친다.
        m.add(prism(arc(0, 0, 0.835, 90 - a - 14.6, 90 - a + 14.6, 5) + arc(0, 0, 0.628, 90 - a + 14.4, 90 - a - 14.4, 4), 0.03, 0.050, 0.005), ENAMEL)
        for q in numeral(text, 0.155):
            m.add(prism(spun([(x, y + 0.655) for x, y in q], a), 0.049, 0.062), BLACK)
        # 테의 못과 그 사이의 잎
        x, y = spun([(0, 0.955)], a)[0]
        boss(m, x, y, 0.098, 0.022, BRIGHT)
    # 우윳빛 유리와 놋쇠 살
    m.add(bent([(*p, 0.034) for p in arc(0, 0, 0.61, 0, 360, 48)[:-1]], [range(48)]), (0xA38A5E,))
    for k in range(12):
        a = 30 * k
        lobe = spun(arch(0.115, 0.31, 0.44, 0.20, 5), a + 15)
        m.add(bent([(*p, 0.040) for p in spun(arch(0.103, 0.31, 0.44, 0.185, 5), a + 15)][::-1], [range(len(lobe))]), (0xD2B67E, 0xC6A970))
        m.add(bar(lobe, 0.024, 0.034, 0.060), BRONZE)
        m.add(bar(spun([(0, 0.55), (0, 0.61)], a), 0.022, 0.034, 0.060), BRONZE)
        boss(m, *spun([(0, 0.565)], a)[0], 0.045, 0.021, BRASS, 6)
    # 밤하늘에 뜬 해
    m.add(prism(sheet(0, 0, 0.30, 32), 0.034, 0.052), NIGHT)
    m.add(bar(ring(0.30, 32), 0.026, 0.034, 0.070, True), BRASS)
    for k in range(16):
        far, wide = ((0.265, 0.030), (0.20, 0.022))[k % 2]
        lean = 0 if k % 2 == 0 else 0.018
        m.add(prism(spun([(-wide, 0.10), (wide, 0.10), (wide * 0.5 + lean, 0.17), (0, far), (-wide * 0.5 + lean, 0.17)], k * 22.5), 0.050, 0.064, 0.004), BRIGHT if k % 2 == 0 else BRASS)
    m.add(lathe([(0.13, 0.05), (0.125, 0.07), (0.09, 0.082), (0, 0.086)], 20, wear=0), BRASS, tilt=FLAT)


def hand(m, side, heart):
    """길이 1인 단철 바늘. side는 (폭의 반, y)를 밑에서 위로 적은 오른쪽 윤곽이다."""
    m.add(prism(side + [(-x, y) for x, y in side[::-1] if x > 0], 0.0, 0.10, 0.012), BLACK)
    # 등줄기에 박은 놋쇠와 잎 셋
    m.add(prism([(-0.009, 0.05), (0.009, 0.05), (0.007, heart - 0.09), (-0.007, heart - 0.09)], 0.09, 0.115, 0.004), BRIGHT)
    for a in (0, 120, 240):
        x, y = spun([(0, 0.036)], a)[0]
        boss(m, x, heart + y, 0.095, 0.026, BRIGHT, 6)
    boss(m, 0, -0.20, 0.095, 0.03, BRIGHT, 6)


def dial_minute(m):
    hand(m, [(0.0, -0.31), (0.05, -0.28), (0.085, -0.20), (0.05, -0.12), (0.026, -0.06), (0.036, 0.0), (0.030, 0.50), (0.042, 0.55), (0.026, 0.58), (0.080, 0.66), (0.078, 0.72), (0.034, 0.79), (0.040, 0.82), (0.020, 0.85), (0.0, 1.0)], 0.69)
    m.add(lathe([(0.085, 0.09), (0.080, 0.13), (0.05, 0.15), (0.045, 0.175), (0, 0.19)], 14, wear=0), BRASS, tilt=FLAT)


def dial_hour(m):
    hand(m, [(0.0, -0.30), (0.06, -0.27), (0.10, -0.20), (0.06, -0.12), (0.040, -0.06), (0.058, 0.0), (0.050, 0.42), (0.070, 0.47), (0.044, 0.50), (0.15, 0.62), (0.155, 0.70), (0.075, 0.79), (0.085, 0.83), (0.036, 0.87), (0.0, 1.0)], 0.66)


def cog(m, teeth, inner, root, spokes, arched):
    """이의 끝이 반지름 1인 톱니바퀴. 늘 앞면만 보이므로 뒤는 만들지 않는다. 두께는 0.2다."""
    t, c = 0.085, 0.02
    n = teeth * 4
    edge = root - 0.03
    points = []
    for k in range(n):
        a = math.tau * (k // 4 + (0.0, 0.42, 0.52, 0.90)[k % 4]) / teeth
        r = root if k % 4 in (0, 1) else 1.0
        # 테두리가 도톰하게 솟고 이의 모서리는 깎였다.
        for x, z in ((inner, -t), (inner, t), (inner + 0.03, t + 0.012), (edge, t + 0.012), (edge + 0.012, t - 0.01), (r - c, t - 0.01), (r, t - 0.03), (r, -t)):
            points.append((x * math.cos(a), x * math.sin(a), z))
    m.add(bent(points, [((i + 1) % n * 8 + k, (i + 1) % n * 8 + k + 1, i * 8 + k + 1, i * 8 + k)[::-1] for i in range(n) for k in range(7)]), GREY)
    for k in range(spokes):
        a = 360 / spokes * k
        m.add(prism(spun([(-0.075, 0.16), (0.075, 0.16), (0.048, 0.45), (0.062, inner + 0.02), (-0.062, inner + 0.02), (-0.048, 0.45)], a), -t, 0.055, 0.018), GREY)
        if arched:
            # 살 사이를 받친 뾰족아치
            half = math.pi / spokes
            path = [(math.sin(half * s) * inner * f, math.cos(half * s) * inner * f) for s, f in ((-0.90, 0.62), (-0.86, 0.80), (-0.55, 0.93), (0, 1.03), (0.55, 0.93), (0.86, 0.80), (0.90, 0.62))]
            m.add(bar(spun(path, a + 180 / spokes), 0.05, -t, 0.045), GREY, shade=0.9)
        m.add(lathe([(0.026, 0), (0.02, 0.015), (0, 0.02)], 6, wear=0), ASH, (*spun([(0, (inner + root) / 2)], a)[0], 0.095), FLAT)
        m.add(lathe([(0.018, 0), (0.014, 0.014), (0, 0.016)], 6, wear=0), GREY, (*spun([(0, 0.192)], a + 180 / spokes)[0], 0.093), FLAT)
    m.add(lathe([(0.24, -t), (0.24, 0.075), (0.215, 0.095), (0.17, 0.09), (0.15, 0.07), (0.115, 0.07), (0.10, 0.10), (0.06, 0.11), (0, 0.11)], 18, wear=0), ASH, tilt=FLAT)


def case_clock(m):
    """벽에 선 괘종시계. 추는 게임이 흔들므로 몸통이 비어 있다. 뒤가 z=0이고 앞이 0.95다."""
    for w, y, h, d in ((1.60, 0, 0.16, 0.95), (1.50, 0.16, 0.10, 0.90), (1.36, 0.26, 0.46, 0.82), (1.50, 0.72, 0.09, 0.90)):
        m.add(block(w, h, d, 0.025), OAK if h > 0.3 else DEEP, (0, y, 0))
    for x in (-0.42, 0, 0.42):
        m.add(bar(arch(0.15, 0.32, 0.50, 0.24, 4), 0.035, 0.81, 0.86), OAK, shade=1.2)
    # 추가 흔들리는 칸
    m.add(slab(0, 1.70, 1.0, 1.85, 0, 0.30), DEEP)
    for s in (-1, 1):
        m.add(block(0.24, 1.72, 0.80, 0.02), OAK, (s * 0.54, 0.81, 0))
        m.add(lathe([(0.055, 0), (0.055, 0.08), (0.035, 0.12), (0.035, 1.48), (0.055, 1.54), (0.065, 1.64)], 8, wear=0), BRASS, (s * 0.60, 0.83, 0.83))
    m.add(slab(0, 0.86, 0.9, 0.10, 0, 0.76, 0.015), OAK)
    door = arch(0.42, 0.9, 1.75, 0.62, 5)
    m.add(prism([(-0.63, 2.53), (-0.63, 1.75)] + door[1:-1] + [(0.63, 1.75), (0.63, 2.53)], 0.30, 0.76, 0.0), OAK)
    m.add(bar(arch(0.44, 0.92, 1.75, 0.64, 6), 0.05, 0.74, 0.81), BRASS)
    # 머리
    m.add(block(1.54, 0.10, 0.92, 0.03), DEEP, (0, 2.53, 0))
    m.add(block(1.40, 1.02, 0.84, 0.03), OAK, (0, 2.63, 0))
    m.add(slab(0, 3.14, 1.10, 0.94, 0.83, 0.86, 0.01), DEEP)
    eye = (0, 3.14, 0)
    m.add(mould(ring(0.40, 28), [(-0.01, 0.86), (0.01, 0.90), (0.035, 0.915), (0.06, 0.89), (0.065, 0.85)], True), BRASS, eye)
    m.add(prism(sheet(0, 0, 0.40, 28), 0.85, 0.875), ENAMEL, eye)
    for k in range(12):
        big = k % 3 == 0
        m.add(prism(spun([(-0.012 - 0.008 * big, 0.27), (0.012 + 0.008 * big, 0.27), (0.012 + 0.008 * big, 0.37), (-0.012 - 0.008 * big, 0.37)], k * 30), 0.874, 0.882), BLACK, eye)
    for a, far, w in ((-52, 0.21, 0.026), (68, 0.31, 0.018)):
        m.add(prism(spun([(-w, -0.06), (w, -0.06), (w * 1.6, far * 0.62), (0, far), (-w * 1.6, far * 0.62)], a), 0.878, 0.895), BLACK, eye)
    boss(m, 0, 3.14, 0.885, 0.035)
    for s in (-1, 1):
        m.add(lathe([(0.075, 0), (0.075, 0.07), (0.045, 0.11), (0.05, 0.50), (0.045, 0.88), (0.08, 0.95), (0.08, 1.02)], 8, wear=0), OAK, (s * 0.66, 2.63, 0.80), shade=1.15)
    # 박공과 꼭대기의 백합
    m.add(block(1.62, 0.10, 0.96, 0.03), DEEP, (0, 3.65, 0))
    m.add(prism([(-0.70, 3.75), (0.70, 3.75), (0, 4.42)], 0, 0.80, 0.02), OAK)
    m.add(bar([(-0.78, 3.76), (0, 4.50), (0.78, 3.76)], 0.10, 0.1, 0.90), OAK, shade=1.2)
    m.add(prism(foils(0, 3.98, 0.15, 3, 0.52, 4)[::-1], 0.80, 0.84, 0.01), BRASS)
    for flip, x in ((-1, -0.78), (1, 0.78)):
        crockets(m, (x, 3.78), (0, 4.50), 0.80, 3, 0.10, flip)
        m.add(lathe([(0.09, 0), (0.09, 0.06), (0.05, 0.10), (0.07, 0.15), (0.0, 0.42)], 4, wear=0), OAK, (x * 0.92, 3.75, 0.80), (0, 45, 0), shade=1.2)
    finial(m, (0, 4.42, 0.80), 0.7, BRASS)


def case_bob(m):
    """매달린 점이 원점인 추. 원판에 해를 새겼다."""
    m.add(slab(0, -0.42, 0.035, 0.84, 0.0, 0.03, 0.006), BRASS)
    for x in (-0.05, 0.05):
        m.add(slab(x, -0.42, 0.018, 0.60, 0.0, 0.02), STRAP)
    for y in (-0.14, -0.70):
        m.add(slab(0, y, 0.15, 0.035, 0.0, 0.035, 0.005), BRASS)
    m.add(lathe([(0.17, 0.0), (0.20, 0.02), (0.20, 0.035), (0.17, 0.045), (0.155, 0.035), (0.07, 0.06), (0, 0.065)], 20, wear=0), BRASS, (0, -0.95, 0), FLAT)
    for k in range(8):
        m.add(prism(spun([(-0.018, 0.05), (0.018, 0.05), (0, 0.145)], k * 45), 0.035, 0.062), BRIGHT, (0, -0.95, 0))


# ---- 기계

def rack_bar(m):
    """움직이는 발판이 타는 톱니 막대 한 마디. y로 1만큼 뻗는다. 앞뒤는 놋쇠 줄을 박은 무쇠, 양옆은 톱니다."""
    m.add(cube(0.30, 1.0, 0.26, 0.03), RAIL)
    for face in (0, 180):
        m.add(slab(0, 0.5, 0.09, 0.80, 0.12, 0.155, 0.012), BRASS, tilt=(0, face, 0))
        for k in range(4):
            m.add(prism([(0.0, 0.0), (0.0, 0.15), (-0.075, 0.115), (-0.075, 0.035)], -0.09, 0.09, 0.012), BRASS, (-0.148 if not face else 0.148, 0.05 + 0.25 * k + (0.15 if face else 0), 0), (0, 0, face))
    m.add(cube(0.36, 0.08, 0.32, 0.015), STRAP, (0, -0.04, 0))


def rack_head(m):
    """막대 끝의 마개. y가 바깥이다."""
    m.add(lathe([(0.20, -0.30), (0.27, -0.27), (0.27, -0.14), (0.21, -0.10), (0.21, 0.0), (0.31, 0.05), (0.31, 0.14), (0.20, 0.20), (0.13, 0.24), (0.19, 0.32), (0.10, 0.42), (0.0, 0.52)], 12, wear=0), BRASS)
    for k in range(6):
        a = math.tau * k / 6
        m.add(lathe([(0.035, 0), (0.028, 0.03), (0, 0.035)], 6, wear=0), STRAP, (0.27 * math.cos(a), -0.205, 0.27 * math.sin(a)), (0, -math.degrees(a), -90))


def wainscot(m):
    """벽 밑의 널판 두 걸음. 윗단은 디딜 곳으로 보이지 않게 기울었다."""
    m.add(slab(0, 0.72, 2.0, 1.44, 0, 0.10), PANEL, shade=0.9)
    m.add(bent([(x, y, z) for x in (-1, 1) for y, z in ((0, 0.24), (0.20, 0.24), (0.27, 0.17), (0.27, 0.1))], strakes(4)), PANEL)
    m.add(bent([(x, y, z) for x in (-1, 1) for y, z in ((1.30, 0.10), (1.33, 0.20), (1.40, 0.22), (1.43, 0.17), (1.55, 0.02))], strakes(5)), PANEL, shade=1.15)
    m.add(bent([(x, y, z) for x in (-1, 1) for y, z in ((1.24, 0.10), (1.25, 0.15), (1.29, 0.15), (1.30, 0.10))], strakes(4)), BRASS)
    for k in range(3):
        x = (k - 1) * 0.667
        m.add(slab(x - 0.333 + 0.05 * (k == 0), 0.76, 0.10, 0.98, 0.1, 0.165, 0.015), PANEL)
        m.add(bar(arch(0.235, 0.32, 0.88, 0.36, 4), 0.05, 0.10, 0.155), PANEL, (x, 0, 0), shade=1.1)
        m.add(prism([(0, 0.38), (0.10, 0.52), (0.10, 0.84), (0, 1.0), (-0.10, 0.84), (-0.10, 0.52)], 0.1, 0.135, 0.03), PANEL, (x, 0, 0), shade=1.1)


def copper_duct(m):
    """벽을 따라가는 관 세 걸음. 가운데가 원점이고 벽은 z=-0.25다."""
    m.add(tube([(x, 0, 0) for x in (-1.5, -1.25, -0.75, -0.15, 0.15, 0.55, 0.95, 1.5)], 0.17, 12, 1), GREY)
    for x, w in ((-1.44, 0.06), (-1.36, 0.06), (0.0, 0.05)):
        m.add(lathe([(0.17, -w / 2), (0.255, -w / 2), (0.265, 0), (0.255, w / 2), (0.17, w / 2)], 14, wear=0), GREY, (x, 0, 0), (0, 0, -90), shade=0.8)
    for k in range(7):
        a = math.tau * k / 7
        m.add(lathe([(0.026, -0.075), (0.026, 0.075)], 6, wear=0), ASH, (-1.40, 0.222 * math.cos(a), 0.222 * math.sin(a)), (0, 0, -90))
    # 벽에 물린 띠쇠
    m.add(slab(0.75, 0, 0.11, 0.62, -0.25, -0.20, 0.01), ASH)
    m.add(mould([(0.75 - 0.05, 0), (0.75 + 0.05, 0)], [(-0.18, -0.2), (-0.18, 0.06), (-0.10, 0.175), (0.10, 0.175), (0.18, 0.06), (0.18, -0.2)]), ASH, shade=1.0)
    for y in (-0.25, 0.25):
        boss(m, 0.75, y, -0.2, 0.032, GREY, 6)


def duct_end(m):
    """벽에서 나와 +x로 꺾이는 관. 벽은 z=-0.25다."""
    m.add(tube([(0, 0, -0.25), (0, 0, -0.10), (0.03, 0, -0.03), (0.10, 0, 0), (0.25, 0, 0)], 0.172, 12, 2), GREY)
    m.add(lathe([(0.30, 0), (0.30, 0.03), (0.27, 0.055), (0.17, 0.055)], 14, wear=0), GREY, (0, 0, -0.25), FLAT, shade=0.8)
    m.add(lathe([(0.17, -0.04), (0.24, -0.04), (0.25, 0), (0.24, 0.04), (0.17, 0.04)], 14, wear=0), GREY, (0.22, 0, 0), (0, 0, -90), shade=0.8)
    for k in range(6):
        a = math.tau * k / 6
        boss(m, 0.24 * math.cos(a), 0.24 * math.sin(a), -0.20, 0.024, ASH, 6)


def copper_tank(m):
    """벽에 반쯤 묻힌 통. 리벳 띠와 물 높이를 보는 대롱이 있다."""
    m.add(drum([(0.13, -1.90), (0.14, -1.78), (0.36, -1.68), (0.56, -1.52), (0.65, -1.32), *[(0.65, y) for y in (-1.12, -0.60, -0.24, 0.24, 0.60, 1.12)], (0.65, 1.32), (0.56, 1.52), (0.36, 1.68), (0.14, 1.78), (0.13, 1.90)], 14), GREY)
    for y in (-1.30, -0.42, 0.42, 1.30):
        m.add(drum([(0.65, y - 0.09), (0.685, y - 0.08), (0.685, y + 0.08), (0.65, y + 0.09)], 14), GREY, shade=0.78)
        for k in range(7):
            a = math.radians(15 + 25 * k)
            m.add(lathe([(0.03, 0), (0.022, 0.02), (0, 0.026)], 5, wear=0), ASH, (-0.683 * math.cos(a), y, 0.683 * math.sin(a)), (90, math.degrees(a) - 90, 0))
    for s in (-1, 1):
        m.add(drum([(0.13, s * 1.84 - 0.05), (0.21, s * 1.84 - 0.05), (0.21, s * 1.84 + 0.05), (0.13, s * 1.84 + 0.05)], 8), ASH)
    m.add(slab(0, 0, 0.24, 0.62, 0.64, 0.70, 0.015), ASH)
    m.add(tube([(0, -0.24, 0.73), (0, 0.24, 0.73)], 0.035, 8, 1), (0xE8F4EC,))
    for y in (-0.27, 0.27):
        m.add(lathe([(0.055, -0.04), (0.055, 0.04)], 6, wear=0), ASH, (0, y, 0.73))


def cable_sag(m):
    """까치발에서 까치발까지 늘어진 전선 두 가닥. x로 -1.3에서 1.3까지, 벽은 z=0이다."""
    for n, (color, z, low, r) in enumerate(((BLACK, 0.18, 0.30, 0.045), (COPPER, 0.33, 0.50, 0.035))):
        m.add(tube([(1.3 * t, 0.12 - low * (1 - t * t), z) for t in (-1, -0.75, -0.5, -0.25, 0, 0.25, 0.5, 0.75, 1)], r, 6, 1), color)
    for x in (-1.3, 1.3):
        m.add(prism([(-0.10, -0.24), (0.0, -0.34), (0.10, -0.24), (0.10, 0.24), (0.0, 0.34), (-0.10, 0.24)], 0, 0.06, 0.015), OAK, (x, 0, 0))
        m.add(tube([(0, -0.16, 0.05), (0, -0.05, 0.22), (0, 0.08, 0.30), (0, 0.10, 0.42)], [0.035, 0.03], 6, 2), STRAP, (x, 0, 0))
        for z in (0.18, 0.33):
            m.add(lathe([(0.03, 0), (0.075, 0.02), (0.05, 0.05), (0.07, 0.08), (0.03, 0.11)], 8, wear=0), ENAMEL, (x, 0.08, z))


# ---- 난간의 겉면. y는 -2에서 0.8까지이고 벽은 z=0이다.

def apron_post(m):
    m.add(slab(0, -0.60, 0.44, 2.80, 0, 0.20, 0.04), OAK)
    # 홈을 파 새긴 아치
    m.add(slab(0, -0.62, 0.24, 1.55, 0.19, 0.205), DEEP)
    m.add(bar(arch(0.13, -1.40, -0.12, 0.22, 4), 0.045, 0.19, 0.245), OAK, shade=1.25)
    m.add(prism([(0, -1.25), (0.055, -1.1), (0.055, -0.35), (0, -0.15), (-0.055, -0.35), (-0.055, -1.1)], 0.2, 0.235, 0.02), OAK)
    for y in (-1.68, 0.46):
        m.add(slab(0, y, 0.52, 0.17, 0, 0.255, 0.018), STRAP)
        m.add(prism(foils(0, y, 0.15, 4, 0.5, 3)[::-1], 0.24, 0.285, 0.012), STRAP)
        boss(m, 0, y, 0.28, 0.05, BRASS)
    m.add(prism([(-0.30, 0.66), (0.30, 0.66), (0.30, 0.76), (0.24, 0.80), (-0.24, 0.80), (-0.30, 0.76)], 0, 0.27, 0.02), OAK, shade=1.1)
    m.add(lathe([(0, -2.38), (0.05, -2.30), (0.10, -2.16), (0.06, -2.08), (0.15, -2.0)], 8, wear=0), OAK, (0, 0, 0.06))


def rails(m):
    """이웃한 기둥 사이 4m의 위아래 가로대"""
    for foot, coat in (((0.44, 0.0), (0.46, 0.12), (0.54, 0.15), (0.60, 0.13), (0.62, 0.17), (0.70, 0.17), (0.74, 0.10), (0.74, 0.0)), OAK), (((-1.98, 0.0), (-1.98, 0.12), (-1.90, 0.17), (-1.66, 0.17), (-1.60, 0.11), (-1.54, 0.11), (-1.52, 0.0)), OAK):
        n = len(foot)
        m.add(bent([(x, y, z) for x in (-2, 2) for y, z in foot], strakes(n)), coat, shade=1.05)
    for y in (0.655, -1.78):
        m.add(slab(0, y, 4.0, 0.05, 0.1, 0.19, 0.01), BRASS)
    for k in range(9):
        boss(m, -1.6 + 0.4 * k, -1.67, 0.17, 0.026, STRAP, 6)


def apron_arcade(m):
    """눈먼 아치 넷과, 그 위의 세잎"""
    rails(m)
    m.add(slab(0, -0.54, 4.0, 2.0, 0, 0.03), DEEP)
    for k in range(4):
        x = -1.29 + 0.86 * k
        m.add(bar(arch(0.36, -1.50, -0.35, 0.60, 6), 0.09, 0.02, 0.13), OAK, (x, 0, 0), shade=1.1)
        # 접힌 천을 새긴 널
        for i in range(3):
            m.add(prism([(-0.075, -1.46), (0.075, -1.46), (0.075, -0.60), (0, -0.46), (-0.075, -0.60)], 0.02, 0.075, 0.03), OAK, (x - 0.19 + 0.19 * i, 0, 0), shade=0.9)
        m.add(bar(foils(0, -0.18, 0.13, 3, 0.52, 4), 0.035, 0.02, 0.10, True), OAK, (x, 0, 0), shade=1.2)
        if k < 3:
            m.add(prism([(0, 0.16), (0.11, 0.38), (-0.11, 0.38)], 0.02, 0.09, 0.02), OAK, (x + 0.43, -0.06, 0))


def apron_wheels(m):
    """네잎 원창 둘 사이로 기계의 톱니가 보인다."""
    rails(m)
    m.add(slab(0, -0.54, 4.0, 2.0, 0, 0.02), BLACK)
    for n, (r, x, y, teeth) in enumerate(((0.62, 0.0, -0.62, 18), (0.40, 0.92, -0.95, 12), (0.38, -0.90, -0.28, 12))):
        path = []
        for k in range(teeth):
            for part, far in ((0.0, 0.86), (0.45, 0.86), (0.55, 1.0), (0.92, 1.0)):
                a = math.tau * (k + part) / teeth
                path.append((x + math.cos(a) * r * far, y + math.sin(a) * r * far))
        z = 0.02 + 0.03 * (n % 2)
        m.add(prism(path, z, z + 0.045, 0.012), (BRASS, COPPER, BRONZE)[n])
        m.add(prism(sheet(x, y, r * 0.62, 16), z + 0.04, z + 0.05), BLACK)
        for k in range(5):
            m.add(prism([Vector((x, y)) + p for p in spun([(-r * 0.09, 0), (r * 0.09, 0), (r * 0.06, r * 0.66), (-r * 0.06, r * 0.66)], 72 * k)], z + 0.045, z + 0.065, 0.008), (BRASS, COPPER, BRONZE)[n])
        boss(m, x, y, z + 0.055, r * 0.2, STRAP)
    # 앞을 막은 창살. 네모난 틀 가운데 뾰족아치로 뚫렸다.
    frame = arch(1.50, -1.50, -1.20, 1.60, 9)
    m.add(prism([(-2.0, 0.46), (-2.0, -1.54), (-1.50, -1.54)] + frame + [(1.50, -1.54), (2.0, -1.54), (2.0, 0.46)], 0.0, 0.125, 0.0), OAK)
    m.add(bar(frame, 0.10, 0.1, 0.17), BRASS)
    for s in (-1, 1):
        m.add(bar(foils(s * 1.74, 0.16, 0.17, 4, 0.5, 4), 0.04, 0.12, 0.17, True), OAK, shade=1.25)
    for x in (-1.0, -0.5, 0, 0.5, 1.0):
        top = -1.20 + math.sqrt(1.60 ** 2 - (0.10 + abs(x)) ** 2)
        m.add(bar([(x, -1.54), (x, top)], 0.05, 0.12, 0.155), STRAP)
    m.add(bar([(-1.5, -0.95), (1.5, -0.95)], 0.05, 0.12, 0.16), STRAP)


def joist_end(m):
    """마루를 받친 들보의 새긴 끝. y=0이 윗면이고 벽은 z=0이다."""
    side = [(0.0, -0.30), (0.05, -0.30), (0.07, -0.25), (0.13, -0.22), (0.17, -0.16), (0.17, -0.12), (0.20, -0.09), (0.20, 0.0), (0.0, 0.0)]
    n = len(side)
    m.add(bent([(x, y, z) for x in (-0.13, 0.13) for z, y in side], strakes(n) + [range(n)[::-1], range(n, 2 * n)]), OAK)
    m.add(slab(0, -0.10, 0.30, 0.055, 0.0, 0.215, 0.01), STRAP)
    boss(m, 0, -0.045, 0.19, 0.03, BRASS, 6)


def brass_nosing(m):
    """마루 끝을 두른 놋쇠 두 걸음. 바깥 모서리가 z=0, 디디는 면이 y=0.05다."""
    foot = ((-0.10, 0.03), (-0.09, 0.0), (0.02, 0.0), (0.05, -0.012), (0.055, -0.13), (0.03, -0.15))
    n = len(foot)
    m.add(bent([(x, y, z) for x in (-1, 1) for y, z in foot], strakes(n)), BRASS)
    for k in range(4):
        boss(m, -0.75 + 0.5 * k, -0.045, 0.012, 0.022, STRAP, 6)


# ---- 바닥에 박은 것. 두께가 2cm쯤이라 밟고 지나간다.

def inlaid_note(m):
    """놋쇠로 박은 음표. 머리의 가운데가 원점이고 기둥은 -z로 뻗는다."""
    def note(grow, z, colors):
        head = [(math.cos(a) * (0.58 + grow), math.sin(a) * (0.38 + grow)) for a in (math.tau * k / 20 for k in range(20))]
        turn = Matrix.Rotation(0.42, 2)
        m.add(prism([turn @ Vector(p) for p in head], 0, z, 0.004), colors, tilt=LYING)
        m.add(prism([(0.42 - grow, 0.1), (0.54 + grow, 0.1), (0.54 + grow, 2.7 + grow), (0.42 - grow, 2.7 + grow)], 0, z, 0.004), colors, tilt=LYING)
        flag = [(0.50, 2.7), (0.50, 2.25), (0.84, 1.98), (1.00, 1.62), (0.94, 1.25), (1.16, 1.60), (1.10, 1.98), (0.78, 2.34), (0.62, 2.7)]
        middle = Vector((0.85, 1.95))
        m.add(prism([Vector(p) + (Vector(p) - middle).normalized() * grow for p in flag], 0, z, 0.0), colors, tilt=LYING)
    note(0.07, 0.022, DEEP)
    note(0.0, 0.040, INLAY)


def inlaid_clef(m):
    """높은음자리표. 가운데 줄이 원점이고 위가 -z다. 줄 사이는 1.5다."""
    path = curve([(*p, 0) for p in [(0.15, -1.35), (0.95, -1.2), (1.15, -0.35), (0.35, 0.35), (-0.75, 0.0), (-1.15, -1.2), (-0.35, -2.55), (0.95, -2.65), (1.75, -1.6), (1.35, 0.2), (0.25, 1.5), (-0.35, 2.8), (0.10, 4.2), (0.65, 4.1), (0.60, 2.9), (0.35, 0.8), (0.75, -3.2), (0.40, -4.4), (-0.45, -4.3)]], 5)
    for grow, z, colors in ((0.09, 0.022, DEEP), (0.0, 0.040, INLAY)):
        m.add(mould([(p.x, p.y) for p in path], [(-0.14 - grow, 0), (-0.13 - grow, z), (0.13 + grow, z), (0.14 + grow, 0)]), colors, tilt=LYING)
        m.add(prism(sheet(-0.45, -4.15, 0.34 + grow, 16), 0, z + 0.004), colors, tilt=LYING)


def parquet(m):
    """짙고 옅은 나무로 짠 별 셋과 놋쇠 테. 6.6 x 4.6이다."""
    PALE = (0xA9793F, 0xB08347)
    m.add(prism([(-3.3, -2.3), (3.3, -2.3), (3.3, 2.3), (-3.3, 2.3)], 0, 0.012), OAK, tilt=LYING)
    for w, h, t, z, colors in ((6.6, 4.6, 0.11, 0.036, BRASS), (6.2, 4.2, 0.20, 0.026, DEEP), (5.7, 3.7, 0.05, 0.034, BRASS)):
        path = [(-w / 2, -h / 2), (-w / 2, h / 2), (w / 2, h / 2), (w / 2, -h / 2)]
        m.add(mould(path, [(-t, 0), (-t, z), (0, z), (0, 0)], True), colors, tilt=LYING)
    for x, r in ((0, 1.62), (-2.12, 0.62), (2.12, 0.62)):
        m.add(prism([(x + p[0], p[1]) for p in sheet(0, 0, r, 32)], 0, 0.020), DEEP, tilt=LYING)
        m.add(mould([(x + p[0], p[1]) for p in ring(r, 32)], [(-0.05, 0), (-0.05, 0.032), (0.0, 0.032), (0.0, 0)], True), BRASS, tilt=LYING)
        for k in range(16):
            far = r * (0.92 if k % 2 == 0 else 0.60)
            # 한 살의 두 면을 밝고 어둡게 갈라 붙인다.
            for s, colors in ((-1, PALE), (1, OAK)):
                blade = [(0, 0), (0, far), (s * r * 0.17, r * 0.38)]
                blade = blade if s < 0 else blade[::-1]
                m.add(prism([(x + p.x, p.y) for p in spun(blade, 22.5 * k)], 0, 0.030 + 0.006 * (k % 4 == 0) - 0.004 * (k % 2)), colors, tilt=LYING, shade=1.15 if s < 0 else 0.9)
        m.add(prism(sheet(x, 0, r * 0.14, 12), 0, 0.046), BRASS, tilt=LYING)
    for sx in (-1, 1):
        for sy in (-1, 1):
            m.add(prism(foils(sx * 2.12, sy * 1.28, 0.36, 4, 0.5, 5)[::-1], 0, 0.026), PALE, tilt=LYING)


def woven_rug(m):
    """양끝에 술이 달린 깔개. 4.6 x 2.6이고 네잎 무늬를 짰다."""
    BLUE, OCHRE, IVORY = ((c,) for c in RUG)
    m.add(prism([(-2.3, -1.3), (2.3, -1.3), (2.3, 1.3), (-2.3, 1.3)], 0, 0.020, 0.008), BLUE, tilt=LYING)
    for w, h, t, colors in ((4.36, 2.36, 0.10, OCHRE), (3.72, 1.72, 0.05, IVORY)):
        m.add(mould([(-w / 2, -h / 2), (-w / 2, h / 2), (w / 2, h / 2), (w / 2, -h / 2)], [(-t, 0.018), (-t, 0.028), (0, 0.028), (0, 0.018)], True), colors, tilt=LYING)
    for k in range(15):
        for s in (-1, 1):
            m.add(prism([(-0.09, 0), (0, -0.09), (0.09, 0), (0, 0.09)], 0.018, 0.028), IVORY if k % 2 else OCHRE, ((k - 7) * 0.262, 0, s * 1.02), LYING)
    for x in (-1.15, 0, 1.15):
        m.add(prism([(-0.55, 0), (0, -0.72), (0.55, 0), (0, 0.72)], 0.018, 0.027), OCHRE, (x, 0, 0), LYING)
        m.add(prism([(-0.47, 0), (0, -0.62), (0.47, 0), (0, 0.62)], 0.018, 0.031), (0x6E3A2A,), (x, 0, 0), LYING)
        m.add(prism(foils(0, 0, 0.32, 4, 0.5, 4)[::-1], 0.018, 0.036), IVORY, (x, 0, 0), LYING)
        m.add(prism(foils(0, 0, 0.22, 4, 0.5, 4)[::-1], 0.018, 0.041), BLUE, (x, 0, 0), LYING)
        m.add(prism(sheet(0, 0, 0.07, 8), 0.018, 0.045), OCHRE, (x, 0, 0), LYING)
    for k in range(26):
        for s in (-1, 1):
            y = -1.25 + 0.1 * k
            m.add(prism([(0, y - 0.03), (0.2, y - 0.02 + random.uniform(-0.02, 0.02)), (0.2, y + 0.03), (0, y + 0.03)] if s > 0 else [(-0.2, y - 0.02), (0, y - 0.03), (0, y + 0.03), (-0.2, y + 0.03 + random.uniform(-0.02, 0.02))], 0, 0.012), IVORY, (s * 2.28, 0, 0), LYING)


# ---- 오르골, 벨트, 종탑

def drum_shaft(m):
    """꼬인 다발기둥 한 마디. 높이가 3이고 아래에 놋쇠 고리를 둘렀다."""
    rings = []
    for k in range(13):
        y = 0.16 + 2.84 * k / 12
        rings.append([(math.cos(a) * r, y, math.sin(a) * r) for a, r in ((math.tau * i / 24 + math.pi / 2 * k / 12, (0.40, 0.34, 0.27, 0.34)[i % 4]) for i in range(24))])
    m.add(loft(rings, 0, False), COPPER, shade=0.8)
    m.add(lathe([(0.44, 0.0), (0.47, 0.03), (0.47, 0.09), (0.42, 0.12), (0.44, 0.16), (0.38, 0.20)], 12, wear=0), BRASS)


def drum_band(m):
    """통을 두른 놋쇠 띠 두 걸음. 네잎과 못이 번갈아 박혔다."""
    foot = ((-0.25, 0.0), (-0.25, 0.10), (-0.19, 0.15), (-0.15, 0.10), (0.15, 0.10), (0.19, 0.15), (0.25, 0.10), (0.25, 0.0))
    n = len(foot)
    m.add(bent([(x, y, z) for x in (-1, 1) for y, z in foot], strakes(n)), BRASS)
    for x in (-0.5, 0.5):
        m.add(prism(foils(x, 0, 0.13, 4, 0.5, 4)[::-1], 0.1, 0.135, 0.01), BRIGHT)
        boss(m, x + 0.5, 0, 0.1, 0.045, STRAP, 6)


def drum_pin(m):
    """음을 튕기는 돌기. 벽은 z=0이다."""
    m.add(lathe([(0.20, 0), (0.20, 0.03), (0.13, 0.05), (0.105, 0.17), (0.13, 0.20), (0.11, 0.26), (0, 0.29)], 8, wear=0), BRASS, tilt=FLAT)


def drum_bracket(m):
    """계단을 받친 무쇠 까치발. z로 -2.7에서 2.7까지, 네잎을 뚫어 새겼다. 통은 +z다."""
    for y in (0.17, -0.25):
        m.add(cube(0.34, 0.08, 5.4, 0.015), STRAP, (0, y, 0))
    for s in (-1, 1):
        for k in range(6):
            m.add(bar(foils(-2.25 + 0.9 * k, 0, 0.21, 4, 0.5, 4), 0.055, 0.0, 0.07, True), BRASS if k % 2 else STRAP, (0, 0, 0), (0, 90 * s, 0))
            m.add(slab(-2.25 + 0.9 * k + 0.45, 0, 0.09, 0.40, 0, 0.07), STRAP, tilt=(0, 90 * s, 0))
    m.add(cube(0.42, 0.62, 0.12, 0.02), BRASS, (0, -0.33, -2.64))
    m.add(lathe([(0.0, -0.62), (0.05, -0.52), (0.10, -0.42), (0.06, -0.36), (0.14, -0.30)], 8, wear=0), BRASS, (0, 0, -2.62))


def belt_frame(m):
    """벨트를 굴리는 바퀴와 옆판 한 칸. 너비 1.5, 벽은 z=0이다."""
    m.add(slab(0, 0, 1.5, 0.80, 0, 0.10, 0.0), BLACK)
    for y in (-0.36, 0.36):
        m.add(slab(0, y, 1.5, 0.10, 0.05, 0.17, 0.02), STRAP)
    m.add(slab(-0.70, 0, 0.12, 0.64, 0.05, 0.15, 0.015), STRAP)
    boss(m, -0.70, 0.36, 0.17, 0.035, BRASS, 6)
    boss(m, -0.70, -0.36, 0.17, 0.035, BRASS, 6)
    m.add(mould(ring(0.21, 18), [(0, 0.1), (0, 0.19), (0.03, 0.215), (0.06, 0.20), (0.09, 0.215), (0.10, 0.19), (0.10, 0.1)], True), BRASS, (0.05, 0, 0))
    for k in range(5):
        m.add(prism(spun([(-0.03, 0), (0.03, 0), (0.025, 0.23), (-0.025, 0.23)], 72 * k), 0.1, 0.17, 0.01), BRASS, (0.05, 0, 0))
    boss(m, 0.05, 0, 0.15, 0.085, STRAP)


def great_bell(m):
    """종탑의 큰 종. 어깨의 가운데가 원점이다."""
    m.add(lathe([(0.0, -1.55), (1.72, -1.55), (1.80, -1.66), (2.02, -1.66), (2.05, -1.55), (1.88, -1.28), (1.92, -1.20), (1.86, -1.12), (1.62, -0.72), (1.66, -0.64), (1.60, -0.56), (1.45, 0.10), (1.40, 0.62), (1.45, 0.70), (1.39, 0.78), (1.34, 1.02), (1.16, 1.32), (0.76, 1.50), (0.30, 1.56), (0.0, 1.56)], 32, wear=0), BRASS)
    # 허리에 두른 네잎과 아치
    for k in range(12):
        a = 30 * k
        turn = (0, a, 0)
        x, z = math.sin(math.radians(a)), math.cos(math.radians(a))
        m.add(prism(foils(0, 0, 0.17, 4, 0.5, 4)[::-1], 0, 0.05, 0.012), BRIGHT, (x * 1.42, 0.36, z * 1.42), turn)
        m.add(bar(arch(0.26, -0.45, -0.18, 0.36, 4), 0.05, 0.0, 0.045), BRIGHT, (x * 1.52, 0, z * 1.52), turn)
    for k in range(6):
        a = math.tau * k / 6
        m.add(tube([(0.42 * math.cos(a), 1.45, 0.42 * math.sin(a)), (0.46 * math.cos(a), 1.78, 0.46 * math.sin(a)), (0.14 * math.cos(a), 1.98, 0.14 * math.sin(a))], 0.09, 6, 2), BRONZE)
    m.add(lathe([(0.06, -1.6), (0.10, -1.72), (0.27, -1.92), (0.27, -2.08), (0.12, -2.24), (0, -2.28)], 12, wear=0), STRAP)


def bell_frame(m):
    """종을 매단 참나무 틀. 종의 어깨가 원점이고, 발은 y=-6.5다."""
    for s in (-1, 1):
        m.add(cube(0.62, 8.7, 0.62, 0.05), OAK, (s * 3.4, -6.5, 0))
        for y in (-6.5, -3.4, 0.4, 1.95):
            m.add(cube(0.72, 0.22, 0.72, 0.02), STRAP, (s * 3.4, y, 0))
        # 활처럼 휜 버팀대
        m.add(tube([(s * 3.35, -0.9, 0), (s * 3.05, 0.6, 0), (s * 2.35, 1.6, 0), (s * 1.6, 1.95, 0)], [0.20, 0.17], 4, 4), OAK)
        m.add(lathe([(0.40, 2.2), (0.40, 2.32), (0.22, 2.40), (0.28, 2.52), (0.0, 3.15)], 4, wear=0, turn=45), OAK, (s * 3.4, 0, 0), shade=1.2)
    m.add(cube(7.6, 0.72, 0.66, 0.05), OAK, (0, 1.85, 0))
    for x in (-2.3, -0.55, 0.55, 2.3):
        m.add(cube(0.16, 0.80, 0.74, 0.02), STRAP, (x, 1.81, 0))
        for z in (-0.37, 0.37):
            m.add(lathe([(0.05, 0), (0.04, 0.03), (0, 0.04)], 6, wear=0), BRASS, (x, 2.2, z), (90 if z > 0 else -90, 0, 0))
    m.add(bar([(-1.6, 2.56), (0, 3.35), (1.6, 2.56)], 0.16, -0.14, 0.14), OAK, shade=1.2)
    m.add(prism([(-1.55, 2.55), (1.55, 2.55), (0, 3.30)], -0.1, 0.08), DEEP)
    finial(m, (0, 3.3, 0), 1.2, BRASS)


def slope_rail(m):
    """비탈의 난간 한 칸. x로 -1에서 1까지 늘여 쓰고 높이는 1.1이다."""
    m.add(cube(2.0, 0.10, 0.16, 0.025), OAK, (0, 1.02, 0), shade=1.1)
    m.add(cube(2.0, 0.07, 0.10, 0.015), STRAP, (0, 0.14, 0))
    for k in range(6):
        x = -0.833 + k * 0.3333
        m.add(cube(0.035, 0.84, 0.05, 0), STRAP, (x + 0.1667, 0.18, 0))
        for face in (0, 180):
            m.add(bar(arch(0.150, 0.72, 0.78, 0.22, 3), 0.028, 0, 0.03), STRAP, (x, 0, 0), (0, face, 0))


def rail_post(m):
    """비탈 난간의 기둥"""
    m.add(lathe([(0.17, -0.2), (0.17, 0.10), (0.11, 0.16), (0.11, 0.95), (0.16, 1.02), (0.18, 1.12), (0.12, 1.18), (0.07, 1.22), (0.13, 1.30), (0.08, 1.42), (0, 1.56)], 8, wear=0, turn=22.5), BRASS)
    m.add(lathe([(0.125, 0.45), (0.15, 0.48), (0.15, 0.60), (0.125, 0.63)], 8, wear=0, turn=22.5), STRAP)


def swing_rod(m):
    """톱니를 매단 추의 막대. y로 -1에서 1까지 늘여 쓴다. 놋쇠와 무쇠 세 가닥이다."""
    for x, colors in ((-0.12, BRASS), (0, STRAP), (0.12, BRASS)):
        m.add(cube(0.075, 8.0, 0.10, 0.015), colors, (x, -4.0, 0))
    for y in (-3.6, -2.2, -0.8, 0.6, 2.0, 3.4):
        m.add(cube(0.40, 0.20, 0.17, 0.03), STRAP, (0, y, 0))
        for face in (0, 180):
            m.add(lathe([(0.05, 0), (0.04, 0.03), (0, 0.04)], 6, wear=0), BRASS, (0, y + 0.1, 0.085 if not face else -0.085), (90 if not face else -90, 0, 0))


def swing_axle(m):
    """추를 매단 굴대. z로 -7.8에서 7.8까지다."""
    m.add(lathe([(0.24, -7.8), (0.24, 7.8)], 8, wear=0, turn=22.5), STRAP, tilt=FLAT)
    for z in (-7.6, -4.5, 4.5, 7.6):
        m.add(lathe([(0.24, -0.16), (0.33, -0.16), (0.36, 0), (0.33, 0.16), (0.24, 0.16)], 12, wear=0), BRASS, (0, 0, z), FLAT)
    m.add(lathe([(0.24, -0.42), (0.44, -0.40), (0.46, -0.24), (0.36, -0.18), (0.36, 0.18), (0.46, 0.24), (0.44, 0.40), (0.24, 0.42)], 16, wear=0), BRASS, tilt=FLAT)


# 이름, 만드는 함수, 게임이 도로 곱할 크기(x, y, z)
ONE = (1, 1, 1)
BUILD = [
    ("ClockDial", clock_dial, (1, 1, 0.11)),
    ("DialMinute", dial_minute, (1, 1, 0.19)),
    ("DialHour", dial_hour, (1, 1, 0.19)),
    ("CogArched", lambda m: cog(m, 18, 0.66, 0.84, 6, True), (1, 1, 0.1)),
    ("CogFine", lambda m: cog(m, 30, 0.74, 0.90, 8, False), (1, 1, 0.1)),
    ("LongCase", case_clock, (0.85, 4.8, 1)),
    ("CaseBob", case_bob, ONE),
    ("RackBar", rack_bar, (0.23, 1, 0.23)),
    ("RackHead", rack_head, (0.32, 0.55, 0.32)),
    ("Wainscot", wainscot, ONE),
    ("CopperDuct", copper_duct, (1.5, 0.3, 0.3)),
    ("DuctEnd", duct_end, ONE),
    ("CopperTank", copper_tank, (0.7, 1.9, 0.77)),
    ("CableSag", cable_sag, (1.3, 0.5, 0.45)),
    ("ApronPost", apron_post, ONE),
    ("ApronArcade", apron_arcade, (2, 1, 1)),
    ("ApronWheels", apron_wheels, (2, 1, 1)),
    ("JoistEnd", joist_end, ONE),
    ("BrassNosing", brass_nosing, ONE),
    ("InlaidNote", inlaid_note, (1, 0.05, 1)),
    ("InlaidClef", inlaid_clef, (1, 0.05, 1)),
    ("Parquet", parquet, (3.3, 0.05, 2.3)),
    ("WovenRug", woven_rug, (2.5, 0.05, 1.3)),
    ("DrumShaft", drum_shaft, (0.47, 3, 0.47)),
    ("DrumBand", drum_band, (1, 0.25, 0.15)),
    ("DrumPin", drum_pin, (0.2, 0.2, 0.3)),
    ("DrumBracket", drum_bracket, (0.25, 0.65, 2.7)),
    ("BeltFrame", belt_frame, (0.75, 0.42, 0.24)),
    ("GreatBell", great_bell, (2.05, 2.3, 2.05)),
    ("BellFrame", bell_frame, (3.8, 6.6, 0.4)),
    ("SlopeRail", slope_rail, (1, 1.12, 0.1)),
    ("RailPost", rail_post, (0.18, 1.56, 0.18)),
    ("SwingRod", swing_rod, (1, 4, 1)),
    ("SwingAxle", swing_axle, (0.5, 0.5, 7.8)),
]

out, *rest = sys.argv[sys.argv.index("--") + 1:]
view = rest.pop(0) if rest and rest[0].endswith(".png") else None
assert not set(rest) - {b[0] for b in BUILD}, "모르는 이름"
bpy.ops.wm.read_factory_settings(use_empty=True)
for name, make, (x, y, z) in BUILD:
    if not rest or name in rest:
        part = Part(name)
        make(part)
        part.finish(wall=False)
        # finish가 z를 위로 세워 두었다.
        made[-1].data.transform(Matrix.Diagonal((1 / x, 1 / z, 1 / y, 1)))
bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, export_texcoords=False, export_animations=False,
                          export_vertex_color="ACTIVE", export_active_vertex_color_when_no_material=True)
print("GLB", out, round(Path(out).stat().st_size / 1e6, 2), "MB")
if view:
    for o in made:
        x, y, z = next(b[2] for b in BUILD if b[0] == o.name)
        o.data.transform(Matrix.Diagonal((x, z, y, 1)))
    preview(view)
