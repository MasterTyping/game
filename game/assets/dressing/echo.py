"""태엽 탑의 되풀이되는 방. 쟁반을 인 놋쇠 분신과 그 석상, 저울, 창살문, 승강판, 단을 받친 홍예, 제단의 앞면, 분을 재는 시계를 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/echo.py -- \\
    game/assets/dressing/echo.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다. 치수는 sim/src/clock/echo.rs의 수와 같아야 한다.
- 분신은 원점이 발밑이고 +z를 본다. 인 쟁반은 따로 만들고 원점이 윗면의 가운데다.
- 저울과 승강판의 원점은 윗면의 가운데, 창살문과 홍예와 제단은 밑면의 가운데다. 단의 앞면(z=0)에서 +z로 튀어나온다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import rock, solid, worn

OLD = BRICK + (0x5C6064, 0x6A6A66)
BRASS = (0x8E6C34, 0x9A7538, 0x7E602E)
BRIGHT = (0xC79A48, 0xD2A650)
BRONZE = (0x5E4630, 0x6A5034)
VERDE = (0x4C6A5C, 0x44604F)
OAK = (0x4E3A28, 0x5A442E, 0x443222)
OPEN = {"wall": False, "deep": 0.7}
WALL = {"wall": True, "deep": 0.6}


def ring(r, wide, low, high, n=48):
    return bar(arc(0, 0, r, 360, 0, n)[:-1], wide, low, high, True)


def on(r, t):
    return r * math.sin(math.radians(t)), r * math.cos(math.radians(t))


# ---- 분신

def body(m):
    """바퀴 달린 받침 위의 태엽 인형. 종 모양의 갑옷 치마에 톱니가 보이고, 두 팔을 들어 쟁반을 인다."""
    for x in (-0.42, 0.42):
        m.add(lathe([(0, -0.07), (0.2, -0.07), (0.23, 0), (0.2, 0.07), (0, 0.07)], 14, wear=0), IRON, (x, 0.23, 0.0), (0, 0, 90))
        m.add(lathe([(0, 0.07), (0.09, 0.07), (0.06, 0.12), (0, 0.12)], 8, wear=0), BRIGHT, (x, 0.23, 0.0), (0, 0, -90 if x > 0 else 90))
    m.add(cube(0.86, 0.14, 0.86, 0.04), BRONZE, (0, 0.24, 0))
    m.add(lathe([(0.52, 0.36), (0.55, 0.42), (0.50, 0.47), (0.46, 0.60), (0.36, 0.84), (0.27, 1.0), (0.25, 1.05)], 16, wear=0.004), BRASS)
    m.add(lathe([(0.54, 0.38), (0.58, 0.42), (0.54, 0.47)], 20, wear=0), BRIGHT)
    # 치마의 세로 띠와 앞의 톱니
    for k in range(8):
        t = 45 * k + 22.5
        m.add(tube([(0.47 * math.sin(math.radians(t)), 0.5, 0.47 * math.cos(math.radians(t))), (0.30 * math.sin(math.radians(t)), 0.98, 0.30 * math.cos(math.radians(t)))], 0.025, 4, 1), BRONZE)
    m.add(ring(0.15, 0.07, 0, 0.06, 12), BRIGHT, (0, 0.66, 0.42), (-16, 0, 0))
    for k in range(8):
        x, y = on(0.2, 45 * k)
        m.add(cube(0.06, 0.06, 0.05, 0.0), BRIGHT, (x, 0.63 + y, 0.45 - 0.29 * y), (-16, 0, -45 * k))
    # 가슴과 어깨
    m.add(lathe([(0.24, 1.0), (0.36, 1.1), (0.38, 1.24), (0.27, 1.36), (0.12, 1.40), (0.11, 1.46)], 14, squash=0.8, wear=0.004), BRASS)
    for s in (-1, 1):
        m.add(lathe([(0, -0.15), (0.13, -0.08), (0.16, 0.02), (0.11, 0.12), (0, 0.15)], 10, wear=0), BRIGHT, (s * 0.38, 1.24, 0))
        m.add(tube([(s * 0.4, 1.24, 0), (s * 0.76, 1.34, 0.06)], [0.09, 0.075], 7, 1), BRASS)
        m.add(lathe([(0, -0.1), (0.1, 0), (0, 0.1)], 8, wear=0), BRONZE, (s * 0.76, 1.34, 0.06))
        m.add(tube([(s * 0.76, 1.34, 0.06), (s * 0.72, 1.86, 0.0)], [0.075, 0.055], 7, 1), BRASS)
        # 쟁반을 받친 손
        m.add(cube(0.26, 0.07, 0.2, 0.02), BRIGHT, (s * 0.72, 1.86, 0))
        for k in range(3):
            m.add(cube(0.05, 0.1, 0.05, 0.01), BRASS, (s * 0.72 - 0.08 + 0.08 * k, 1.9, 0.09))


def eyes(m, y, z, wide):
    for s in (-1, 1):
        m.add(lathe([(0.075, 0), (0.06, 0.03), (0, 0.035)], 10, wear=0), DARK, (s * wide, y, z), (90, 0, 0))


def cat(m):
    """고양이 가면"""
    body(m)
    m.add(lathe([(0, 1.42), (0.18, 1.44), (0.28, 1.56), (0.28, 1.70), (0.18, 1.82), (0, 1.86)], 14, squash=0.9, wear=0.003), BRASS)
    for s in (-1, 1):
        m.add(solid([(s * 0.06, 1.8, 0.06), (s * 0.27, 1.70, 0.06), (s * 0.24, 1.99, 0.02), (s * 0.06, 1.8, -0.06), (s * 0.27, 1.70, -0.06)], [(0, 1, 2), (3, 4, 2), (0, 1, 4, 3), (0, 3, 2), (1, 4, 2)]), BRIGHT)
        for k in (-1, 0, 1):
            m.add(tube([(s * 0.1, 1.55, 0.27), (s * 0.4, 1.56 + 0.05 * k, 0.24)], 0.012, 4, 1), BRIGHT)
    m.add(lathe([(0, 0), (0.12, 0.0), (0.1, 0.08), (0, 0.11)], 10, wear=0), BRIGHT, (0, 1.55, 0.23), (90, 0, 0))
    eyes(m, 1.67, 0.235, 0.115)


def bird(m):
    """올빼미 가면. 굽은 부리와 깃의 볏"""
    body(m)
    m.add(lathe([(0, 1.42), (0.2, 1.44), (0.28, 1.58), (0.26, 1.72), (0.15, 1.84), (0, 1.87)], 14, squash=0.9, wear=0.003), VERDE)
    m.add(tube([(0, 1.63, 0.22), (0, 1.61, 0.36), (0, 1.48, 0.42)], [0.09, 0.07, 0.01], 7, 3), BRIGHT)
    for s in (-1, 1):
        m.add(ring(0.12, 0.05, 0, 0.05, 14), BRIGHT, (s * 0.125, 1.68, 0.205))
        for k in range(3):
            m.add(tube([(s * 0.05 * (k + 1), 1.80, 0.02), (s * (0.09 + 0.07 * k), 1.97 - 0.03 * k, -0.1)], [0.035, 0.01], 5, 1), BRIGHT)
    eyes(m, 1.68, 0.225, 0.125)


def plate(m):
    """분신이 인 쟁반. 2.3 x 2.3이고 두께 0.24다. 가운데에 발을 딛는 살이 있다."""
    w = 1.15
    corner = 0.22
    path = [(-w + corner, -w), (w - corner, -w), (w, -w + corner), (w, w - corner), (w - corner, w), (-w + corner, w), (-w, w - corner), (-w, -w + corner)]
    low = solid([(x, y, z) for y in (-0.2, -0.05) for x, z in path], [tuple(range(8)), tuple(range(8, 16))[::-1]] + [(k, (k + 1) % 8, 8 + (k + 1) % 8, 8 + k) for k in range(8)], 0.02, 1)
    m.add(low, BRONZE)
    for (a, b), (c, d) in zip(path, path[1:] + path[:1]):
        long = math.hypot(c - a, d - b)
        m.add(cube(long + 0.03, 0.17, 0.12, 0.025), BRIGHT, ((a + c) / 2 * 0.965, -0.17, (b + d) / 2 * 0.965), (0, -math.degrees(math.atan2(d - b, c - a)), 0))
    for k in range(7):
        m.add(cube(2.0, 0.035, 0.11, 0.01), BRASS, (0, -0.055, -0.84 + k * 0.28))
    m.add(lathe([(0.5, -0.32), (0.34, -0.2), (0, -0.2)], 14, wear=0), BRASS)


# ---- 저울

def pan(m):
    """바닥에 놓인 저울의 판. 3 x 9.2. 두 발바닥을 그린 놋쇠 살판이라 다른 바닥과 다르게 보인다."""
    m.add(cube(3.0, 0.14, 9.2, 0.03), BRONZE, (0, -0.14, 0))
    for s in (-1, 1):
        m.add(cube(0.16, 0.08, 9.2, 0.02), BRIGHT, (s * 1.42, -0.04, 0))
        m.add(cube(3.0, 0.08, 0.16, 0.02), BRIGHT, (0, -0.04, s * 4.52))
        for k in range(7):
            m.add(cube(1.2, 0.03, 0.14, 0.01), BRASS, (0, 0.0, s * (1.75 + 0.42 * k)))
    # 가운데의 발자국 둘레를 두른 고리
    for r in (1.25, 0.98):
        m.add(lathe([(r - 0.05, 0), (r, 0.035), (r + 0.05, 0)], 36, wear=0), BRIGHT)
    for s in (-1, 1):
        m.add(lathe([(0, 0.03), (0.2, 0.03), (0.22, 0)], 12, squash=1.7, wear=0), BRIGHT, (s * 0.3, 0, 0.12))
        m.add(lathe([(0, 0.03), (0.13, 0.03), (0.15, 0)], 10, wear=0), BRIGHT, (s * 0.3, 0, -0.42))


def pan_edge(m):
    """저울이 가라앉는 틀의 남쪽 앞. 눈금과 추가 달려 있어 옆에서도 저울로 보인다. 폭 3.6"""
    m.add(cube(3.7, 0.16, 0.24, 0.03), TRIM, (0, -0.12, 0.05))
    m.add(cube(3.4, 0.5, 0.12, 0.03), BRONZE, (0, -0.62, 0.0))
    for k in range(13):
        m.add(cube(0.05, 0.3 if k % 3 == 0 else 0.18, 0.04, 0.0), BRIGHT, (-1.5 + k * 0.25, -0.5, 0.07))
    m.add(tube([(-1.5, -0.66, 0.06), (-0.7, -1.0, 0.1), (0, -1.08, 0.1), (0.7, -1.0, 0.1), (1.5, -0.66, 0.06)], 0.06, 6, 4), IRON)
    m.add(lathe([(0, -0.62), (0.16, -0.56), (0.3, -0.3), (0.24, -0.08), (0.08, 0), (0, 0)], 14, wear=0), BRASS, (0, -1.04, 0.1))


# ---- 창살문과 그 문을 문 벽

def gate(m):
    """창살문. 높이 4.38, z가 -5에서 5다. 남쪽에서 보이는 옆의 굵은 틀과 물매 난 이."""
    for k in range(13):
        z = -4.8 + 0.8 * k
        m.add(cube(0.2, 3.9, 0.2, 0.03), IRON, (0, 0.42, z))
        m.add(lathe([(0, -0.44), (0.17, 0), (0, 0.02)], 4, wear=0), DARK, (0, 0.46, z))
        m.add(lathe([(0, -0.1), (0.13, -0.06), (0.15, 0.0), (0.13, 0.06), (0, 0.1)], 8, wear=0), BRONZE, (0, 2.3, z), (0, 0, 90), 1.6)
    for y in (0.6, 1.5, 2.4, 3.3, 4.0):
        m.add(cube(0.34, 0.2, 9.94, 0.03), IRON, (0, y, 0))
    m.add(cube(0.6, 0.36, 9.94, 0.05), BRONZE, (0, 4.0, 0))
    # 남쪽 끝의 기둥. 옆에서 보면 이것이 문이다.
    m.add(cube(0.62, 4.1, 0.24, 0.04), IRON, (0, 0.28, 4.84))
    m.add(solid([(-0.31, 0.3, 4.72), (0.31, 0.3, 4.72), (0.31, 0.3, 4.96), (-0.31, 0.3, 4.96), (0, -0.02, 4.84)], [(0, 1, 2, 3), (0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)]), IRON)
    for k in range(6):
        m.add(lathe([(0.12, 0), (0.1, 0.06), (0, 0.08)], 8, wear=0), BRIGHT, (0, 0.6 + 0.66 * k, 4.96), (90, 0, 0))


def pier(m):
    """창살문을 문 벽의 남쪽 앞면. 폭 2.6, y가 0에서 10이고 문의 위 끝(4.4)에 놓인다. 창살을 감아올리는 도르래와 추가 있다."""
    for s in (-1, 1):
        for k in range(16):
            m.add(cube(0.44 if k % 2 else 0.6, 0.6, 0.34, 0.04), OLD if k % 3 else TRIM, (s * (1.0 if k % 2 else 0.94), 0.02 + 0.6 * k, 0.12), shade=random.uniform(0.85, 1.12))
    m.add(mould([(-1.3, 0.0), (1.3, 0.0)], [(-0.05, 0.0), (0.02, 0.4), (0.18, 0.5), (0.34, 0.42), (0.4, 0.0)]), TRIM)
    m.add(ring(0.9, 0.3, 0.1, 0.42, 30), BRONZE, (0, 7.2, 0.1))
    m.add(ring(0.62, 0.12, 0.1, 0.5, 24), BRIGHT, (0, 7.2, 0.1))
    for k in range(6):
        m.add(bar([on(0.2, 60 * k), on(0.8, 60 * k)], 0.14, 0.1, 0.36), BRASS, (0, 7.2, 0.1))
    m.add(lathe([(0.24, 0), (0.24, 0.5), (0.12, 0.62), (0, 0.62)], 12, wear=0), IRON, (0, 7.2, 0.1), (90, 0, 0))
    for x in (-0.18, 0.18):
        m.add(tube([(x, 0.2, 0.32), (x, 6.6, 0.32)], 0.05, 5, 1), IRON)
    m.add(mould([(-1.35, 9.3), (1.35, 9.3)], [(0.0, 0.0), (0.05, 0.36), (0.24, 0.52), (0.36, 0.44), (0.42, 0.0)]), TRIM)


# ---- 단을 받친 홍예. 폭 5, 높이 1이라 게임이 높이를 늘린다. 기둥과 홍예를 나눈다.

def leg(m):
    """홍예의 다리. 높이 1을 게임이 늘린다. 폭 0.9"""
    m.add(lathe([(0.40, 0), (0.40, 1)], 12, wear=0), OLD, size=1.0)
    for t in range(4):
        x, z = 0.36 * math.cos(math.radians(45 + 90 * t)), 0.36 * math.sin(math.radians(45 + 90 * t))
        m.add(lathe([(0.15, 0), (0.15, 1)], 7, wear=0), TRIM, (x, 0, z))


def bay(m):
    """다리 사이에 걸친 홍예. 폭 5, 꼭대기가 y=0이고 밑으로 2.7이다. 원점은 가운데 앞이다."""
    path = arc(0, -2.7, 2.1, 180, 0, 13)
    for k, piece in enumerate(stones(path, 0.0, 0.46, 0.7)):
        m.add(piece, TRIM if k == 6 else OLD, (0, 0, -0.35), shade=random.uniform(0.85, 1.12))
    m.add(mould(path, [(0.46, 0.0), (0.46, 0.42), (0.58, 0.46), (0.62, 0.2)]), TRIM)
    # 홍예와 단 사이를 채운 돌. 가운데로 갈수록 얇다.
    for s in (-1, 1):
        for row, (y, x0) in enumerate(((-0.5, 1.02), (-0.98, 1.62), (-1.46, 1.98), (-1.94, 2.2), (-2.42, 2.3))):
            m.add(cube(2.5 - x0, 0.47, 0.5, 0.03), OLD, (s * (2.5 + x0) / 2, y, 0), shade=random.uniform(0.82, 1.1))
    m.add(cube(5.0, 0.2, 0.62, 0.04), TRIM, (0, -0.2, 0))
    for s in (-1, 1):
        # 다리머리
        m.add(lathe([(0.42, -0.42), (0.46, -0.34), (0.5, -0.2), (0.66, -0.06), (0.66, 0.04), (0.5, 0.06)], 12, wear=0), TRIM, (s * 2.5, -2.72, 0))


# ---- 승강판

def lift(m):
    """승강판. 5.1 x 9.9, 두께 0.7. 원점은 윗면의 가운데다."""
    for k in range(12):
        m.add(worn(cube(0.4, 0.14, 9.5, 0.02), 0.008, 3), OAK, (-2.31 + k * 0.42, -0.14, 0), shade=random.uniform(0.82, 1.2))
    for s in (-1, 1):
        m.add(cube(0.2, 0.66, 9.88, 0.04), BRONZE, (s * 2.44, -0.68, 0))
        m.add(cube(5.06, 0.66, 0.22, 0.04), BRONZE, (0, -0.68, s * 4.83))
        for k in range(6):
            x = -2.1 + 0.84 * k
            m.add(tube([(x - 0.38, -0.14, s * 4.96), (x, -0.52, s * 4.98), (x + 0.38, -0.14, s * 4.96)], 0.05, 5, 3), BRIGHT)
    # 뒤쪽에 선 톱니 레일을 무는 손
    for x in (-1.5, 1.5):
        m.add(cube(0.5, 1.6, 0.3, 0.05), IRON, (x, -0.6, -4.6))
        m.add(lathe([(0, 0), (0.34, 0), (0.34, 0.2), (0.16, 0.3), (0, 0.3)], 14, wear=0), BRASS, (x, 0.5, -4.45), (90, 0, 0))


# ---- 분을 재는 시계와 제단

def minute(m):
    """작은 벽시계. 지름 4. 앞 절반(분신이 저울에 서는 동안)이 금빛 부채꼴이다. +z를 보고 뒤가 z=0이다."""
    m.add(lathe([(2.0, 0), (2.0, 0.3), (1.86, 0.42), (1.72, 0.3), (1.68, 0.16), (0, 0.16)], 44, wear=0), BRONZE, tilt=(90, 0, 0))
    share = 360 * 110 / 240
    fan = lambda a, b, r0, r1, z, n: bent([(*on(r, a + (b - a) * k / n), z) for r in (r0, r1) for k in range(n + 1)], [(k, k + 1, n + 2 + k, n + 1 + k)[::-1] for k in range(n)])
    m.add(fan(0, share, 0.25, 1.6, 0.19, 20), BRIGHT, shade=1.25)
    m.add(fan(share, 360, 0.25, 1.6, 0.19, 24), (0x2A3448, 0x303A50))
    m.add(ring(0.98, 0.05, 0.16, 0.24, 36), BRASS)
    for k in range(24):
        r = 1.36 if k % 6 == 0 else 1.48
        m.add(bar([on(r, 15 * k), on(1.62, 15 * k)], 0.09 if k % 6 == 0 else 0.05, 0.16, 0.26), DARK)
    m.add(bar([on(0.25, share), on(1.62, share)], 0.06, 0.16, 0.26), BRASS)
    # 위의 작은 지붕과 밑의 꽃
    for s in (-1, 1):
        m.add(bar([(0, 3.0), (s * 1.0, 2.3), (s * 2.1, 1.7)], 0.26, 0.0, 0.42), TRIM)
    finial(m, (0, 2.95, 0.2), 2.0)
    m.add(lathe([(0, -0.7), (0.1, -0.6), (0.34, -0.2), (0.44, 0), (0, 0)], 10, wear=0), BRONZE, (0, -2.0, 0.2))


def needle(m):
    """그 시계의 바늘. 원점이 축이고 +y로 뻗는다."""
    m.add(solid([(-0.08, -0.4, 0.3), (0.08, -0.4, 0.3), (0.05, 1.1, 0.3), (0, 1.62, 0.3), (-0.05, 1.1, 0.3)] + [(-0.08, -0.4, 0.36), (0.08, -0.4, 0.36), (0.05, 1.1, 0.36), (0, 1.62, 0.36), (-0.05, 1.1, 0.36)],
                [(0, 1, 2, 3, 4), (9, 8, 7, 6, 5)] + [(k, (k + 1) % 5, 5 + (k + 1) % 5, 5 + k) for k in range(5)]), PALE_)
    m.add(ring(0.2, 0.08, 0.28, 0.38, 14), PALE_, (0, 1.0, 0))
    m.add(lathe([(0.2, 0.26), (0.2, 0.42), (0.1, 0.5), (0, 0.5)], 12, wear=0), PALE_, tilt=(90, 0, 0))


PALE_ = (0xE8DCC0,)


def altar(m):
    """제단의 남쪽 앞면. 폭 5, 높이 7.2. 가운데에 시계가 걸릴 뾰족한 홍예를 파고 양쪽에 기둥을 세웠다. 뒤가 z=0이다."""
    m.add(cube(5.3, 0.7, 0.5, 0.05), TRIM, (0, 0, 0.2))
    m.add(cube(5.1, 0.3, 0.4, 0.05), OLD, (0, 0.7, 0.18))
    path = arch(1.95, 1.0, 3.6, 2.9, 7, 4)
    for k, piece in enumerate(stones(path, 0.0, 0.36, 0.34)):
        m.add(piece, TRIM if k % 4 == 0 else OLD, shade=random.uniform(0.86, 1.12))
    m.add(mould(path, [(-0.12, 0.0), (-0.10, 0.24), (0.0, 0.40), (0.08, 0.3)]), BRASS)
    for s in (-1, 1):
        m.add(lathe([(0.32, 1.0), (0.32, 1.2), (0.2, 1.34), (0.18, 5.4), (0.26, 5.5), (0.34, 5.8), (0.34, 6.0)], 10, wear=0), TRIM, (s * 2.3, 0, 0.2))
        for y in (2.6, 4.0):
            m.add(lathe([(0.2, -0.08), (0.25, 0), (0.2, 0.08)], 10, wear=0), BRIGHT, (s * 2.3, y, 0.2))
    # 처마. 윗면에 선 사람의 발밑을 가리지 않게 낮춘다.
    m.add(mould([(-2.6, 6.1), (2.6, 6.1)], [(0.0, 0.0), (0.05, 0.36), (0.25, 0.46), (0.55, 0.52), (0.8, 0.6), (1.0, 0.56), (1.05, 0.0)]), TRIM)
    for k in range(9):
        m.add(cube(0.24, 0.24, 0.2, 0.03), BRONZE, (-2.2 + 0.55 * k, 6.28, 0.42), (0, 0, 45))


def yoke(m):
    """제단 위 종을 거는 틀. 원점은 종의 꼭대기고 밑의 다리는 뒤벽으로 뻗는다."""
    m.add(cube(4.6, 0.36, 0.5, 0.05), BRONZE, (0, 0.2, 0))
    for s in (-1, 1):
        m.add(tube([(s * 2.1, 0.3, 0), (s * 2.6, -0.5, -1.0), (s * 2.7, -2.2, -2.6)], [0.2, 0.16, 0.22], 7, 5), IRON)
        m.add(tube([(s * 1.9, 0.2, 0), (s * 1.5, 0.9, 0), (s * 0.9, 1.0, 0), (s * 0.95, 0.65, 0)], [0.1, 0.08, 0.06, 0.05], 6, 4), BRASS)
    finial(m, (0, 0.5, 0), 3.0, BRIGHT)


BUILD = [
    ("EchoCat", cat, OPEN), ("EchoBird", bird, OPEN), ("EchoPlate", plate, OPEN),
    ("EchoPan", pan, OPEN), ("EchoEdge", pan_edge, OPEN), ("EchoGate", gate, OPEN), ("EchoPier", pier, WALL),
    ("EchoLeg", leg, OPEN), ("EchoBay", bay, OPEN), ("EchoLift", lift, OPEN),
    ("EchoDial", minute, WALL), ("EchoHand", needle, OPEN), ("EchoAltar", altar, WALL), ("EchoYoke", yoke, OPEN),
]

if __name__ == "__main__":
    export(BUILD)
