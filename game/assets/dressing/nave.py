"""태엽 탑의 앞마당과 톱니 현관. 굽은 벽의 칸, 접히는 계단의 디딤돌, 트인 울타리를 두른 두 큰 톱니, 맞물린 자리의 벽, 구덩이를 도는 발판을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/nave.py -- \\
    game/assets/dressing/nave.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다. 치수는 sim/src/clock/court.rs, nave.rs의 수와 같아야 한다.
- 굽은 벽의 원점은 안쪽 면 가운데의 바닥이고 +z가 방 안이다. 게임이 앞에서만 그리므로 뒤는 만들지 않는다.
- 톱니와 울타리의 원점은 도는 축의 윗면이다. 홈은 x축을 따라 나 있고, 울타리의 한 쪽은 +x를 가운데로 놓인다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import rock, solid, worn

OLD = BRICK + (0x5C6064, 0x6A6A66)
BRASS = (0x8E6C34, 0x9A7538, 0x7E602E)
BRIGHT = (0xC79A48,)
BRONZE = (0x5E4630, 0x6A5034)
VERD = (0x4E6A5C, 0x5A6A50)
OAK = (0x4E3A28, 0x5A442E, 0x443222)
OPEN = {"wall": False, "deep": 0.7}
WALL = {"wall": True, "deep": 0.6}
BAY = 3.84


# ---- 굽은 벽

def masonry(m, x0, x1, y0, y1, z, tall=0.62, long=1.05, keep=lambda x, y: True, colors=OLD):
    """앞면만 있는 돌벽. 돌마다 조금씩 나오고 들어간다."""
    rows = max(1, round((y1 - y0) / tall))
    tall = (y1 - y0) / rows
    for j in range(rows):
        x = x0 - (long * 0.5 if j % 2 else 0)
        while x < x1 - 0.02:
            w = long * random.uniform(0.8, 1.25)
            a, b = max(x, x0), min(x + w, x1)
            if x1 - b < 0.3:
                b = x1
            if b - a > 0.05 and keep((a + b) / 2, y0 + (j + 0.5) * tall):
                m.add(block(b - a - 0.025, tall - 0.025, random.uniform(0.14, 0.24), 0.02), colors, ((a + b) / 2, y0 + j * tall, z), shade=random.uniform(0.8, 1.12))
            x += w


def bay(window):
    """너비 3.84, 높이 14. 밑은 막힌 홍예, 위는 뚫린 창이나 석상의 벽감이다."""
    def make(m):
        h = BAY / 2
        # 벽의 바탕. 돌 틈이 비치지 않게 막는다.
        m.add(bent([(-h, -5, -0.62), (h, -5, -0.62), (h, 12.3, -0.62), (-h, 12.3, -0.62)], [(0, 1, 2, 3)]), DARK)
        a, spring, r = 1.18, 4.1, 1.9
        top = peak(a, spring, r)
        inside = lambda x, y: abs(x) < a + 0.1 and y < spring + 0.2 or y < top + 0.1 and y >= spring and abs(x) < a * math.sqrt(max(0, 1 - ((y - spring) / (top - spring + 0.2)) ** 1.6))
        masonry(m, -h, h, 1.0, 7.0, -0.20, keep=lambda x, y: not inside(x, y))
        masonry(m, -a - 0.2, a + 0.2, 0.0, top, -0.60, 0.55, 0.8, colors=OLD)
        # 바닥의 굽도리
        for x in (-1.44, -0.48, 0.48, 1.44):
            m.add(block(0.94, 0.98, 0.42 + random.uniform(-0.03, 0.03), 0.06), TRIM, (x, 0.0, -0.20), shade=random.uniform(0.9, 1.08))
        m.add(bent([(-h, -5, -0.02), (h, -5, -0.02), (h, 0.02, -0.02), (-h, 0.02, -0.02)], [(0, 1, 2, 3)]), OLD, shade=0.6)
        for piece in stones(arch(a, 1.0, spring, r, 5, 3), 0.0, 0.34, 0.34):
            m.add(piece, TRIM, (0, 0, -0.16), shade=random.uniform(0.92, 1.14))
        m.add(mould([(-h, 7.0), (h, 7.0)], [(0.0, -0.2), (0.0, 0.10), (0.12, 0.26), (0.26, 0.26), (0.36, 0.06), (0.40, -0.2)]), TRIM)
        # 위층
        b, foot, up, q = 0.95, 7.9, 10.3, 1.5
        high = peak(b, up, q)
        hole = lambda x, y: abs(x) < b + 0.12 and foot < y < up + 0.3 or up <= y < high + 0.1 and abs(x) < b * 0.75
        ragged = [random.uniform(12.2, 13.6) for _ in range(6)]
        crown = lambda x: ragged[min(5, int((x + h) / BAY * 6))]
        masonry(m, -h, h, 7.4, 13.8, -0.20, keep=lambda x, y: not hole(x, y) and y < crown(x))
        for piece in stones(arch(b, foot, up, q, 5, 3), 0.0, 0.28, 0.30):
            m.add(piece, TRIM, (0, 0, -0.16), shade=random.uniform(0.92, 1.12))
        m.add(block(2.6, 0.26, 0.42, 0.05), TRIM, (0, foot - 0.26, -0.20))
        if window:
            # 창살만 남은 창. 유리의 빛은 게임이 넣는다.
            m.add(bar([(0, foot), (0, high - 0.1)], 0.16, -0.42, -0.24), TRIM)
            for y in (8.7, 9.5, 10.3, 11.1):
                m.add(bar([(-b * 0.96, y), (b * 0.96, y)], 0.05, -0.44, -0.38), IRON)
        else:
            m.add(bent([(-b - 0.2, foot, -0.58), (b + 0.2, foot, -0.58), (b + 0.2, high, -0.58), (-b - 0.2, high, -0.58)], [(0, 1, 2, 3)]), OLD, shade=0.55)
            # 멎은 톱니를 새긴 돌
            m.add(ring_gear(0.72, 0.52, 14, 0.12, 0.16), TRIM, (0, 9.75, -0.50), (90, 0, 0), shade=0.95)
            for k in range(3):
                m.add(cube(0.12, 1.1, 0.10, 0.02), TRIM, (0.55 * math.sin(math.radians(60 * k)), 9.75 - 0.55 * math.cos(math.radians(60 * k)), -0.46), (0, 0, 60 * k))
        # 칸 사이의 붙임기둥. 이웃과 반씩 나눠 가진다.
        for x in (-h, h):
            m.add(drum([(0.40, -0.1), (0.40, 0.5), (0.30, 0.62), (0.26, 0.85), (0.24, 6.6), (0.34, 6.8), (0.40, 7.05), (0.24, 7.2), (0.22, 12.0), (0.36, 12.3), (0.36, 12.5), (0, 12.5)], 6), TRIM, (x, 0, -0.02))
        # 무너져 쌓인 돌
        for k in range(2):
            m.add(rock(random.uniform(0.3, 0.6), 0.3, random.uniform(0.3, 0.5), 1, 9), OLD, (random.uniform(-1.6, 1.6), 0.02, random.uniform(0.35, 0.6)))
    return make


def ring_gear(outer, inner, teeth, tall, bite):
    """y축을 감는 이 달린 고리"""
    n = teeth * 4
    rim = [outer if k % 4 in (0, 1) else outer - bite for k in range(n)]
    spot = lambda r, k, y: (r * math.cos(math.tau * k / n), y, r * math.sin(math.tau * k / n))
    points = [spot(r, k, y) for y in (0.0, tall) for k in range(n) for r in (inner, rim[k])]
    at = lambda j, k, s: j * n * 2 + (k % n) * 2 + s
    faces = []
    for k in range(n):
        faces += [(at(0, k, 0), at(0, k, 1), at(0, k + 1, 1), at(0, k + 1, 0)), (at(1, k, 0), at(1, k + 1, 0), at(1, k + 1, 1), at(1, k, 1)),
                  (at(0, k, 1), at(1, k, 1), at(1, k + 1, 1), at(0, k + 1, 1)), (at(0, k, 0), at(0, k + 1, 0), at(1, k + 1, 0), at(1, k, 0))]
    return solid(points, faces)


# ---- 접히는 계단

def tread(m):
    """디딤돌 하나. 폭(x) 1.05, 깊이(z) 5.6이고 원점은 윗면 가운데다. 앞 모서리는 서쪽(-x)이다. 밑은 바닥에 묻혔다 솟는 돌기둥이다."""
    for z, w in ((-1.92, 1.72), (-0.05, 1.96), (1.88, 1.82)):
        m.add(worn(cube(1.03, 0.24, w, 0.05), 0.018, 2.4), TRIM, (0, -0.24, z), shade=random.uniform(0.92, 1.1))
    # 앞 모서리의 놋쇠 띠 자리와 양 끝의 못
    m.add(cube(0.10, 0.10, 5.3, 0.02), BRASS, (-0.50, -0.13, 0))
    for s in (-1, 1):
        m.add(lathe([(0.09, 0), (0.07, 0.05), (0, 0.06)], 7, wear=0), BRIGHT, (-0.3, 0.0, s * 2.4))
    y = -0.24
    while y > -3.9:
        tall = random.uniform(0.44, 0.6)
        for s in (-1, 1):
            m.add(worn(cube(1.0, tall - 0.02, 0.9, 0.04), 0.016, 2.2), OLD, (0, y - tall, s * 2.33), shade=random.uniform(0.82, 1.1))
        y -= tall
    m.add(cube(0.92, 3.7, 4.0, 0.0), OLD, (0, -3.94, 0), shade=0.7)
    # 옆에 물린 톱니 막대
    for s in (-1, 1):
        m.add(cube(0.22, 3.6, 0.10, 0.02), BRONZE, (0, -3.9, s * 2.80))
        for k in range(9):
            m.add(cube(0.30, 0.14, 0.12, 0.02), BRASS, (0, -0.6 - k * 0.38, s * 2.82))


def drum_shaft(m):
    """계단을 돌리는 축 한 토막. +x로 길이 4이고 톱니 하나와 멍에 하나가 달렸다."""
    m.add(lathe([(0, 0), (0.20, 0), (0.20, 4.0), (0, 4.0)], 10, wear=0), IRON, tilt=(0, 0, -90))
    for x in (0.4, 2.0, 3.6):
        m.add(lathe([(0.24, -0.12), (0.30, -0.06), (0.30, 0.06), (0.24, 0.12)], 12, wear=0), BRASS, (x, 0, 0), (0, 0, -90))
    m.add(ring_gear(1.05, 0.78, 20, 0.30, 0.17), BRASS, (1.05, 0, 0), (0, 0, -90))
    for k in range(5):
        m.add(cube(0.16, 0.62, 0.14, 0.02), BRONZE, (1.2, 0.2 * math.cos(math.radians(72 * k)), 0.2 * math.sin(math.radians(72 * k))), (72 * k, 0, 0))


# ---- 큰 톱니

WIDE = 12.0


def sector(r, y, t, n=2):
    """r, y, t(도)의 [처음, 끝]을 채운 토막"""
    at = lambda q, h, a: (q * math.cos(math.radians(a)), h, q * math.sin(math.radians(a)))
    points = [at(q, h, t[0] + (t[1] - t[0]) * k / n) for k in range(n + 1) for q, h in ((r[0], y[0]), (r[1], y[0]), (r[1], y[1]), (r[0], y[1]))]
    faces = [(k * 4 + i, k * 4 + (i + 1) % 4, k * 4 + 4 + (i + 1) % 4, k * 4 + 4 + i) for k in range(n) for i in range(4)]
    return solid(points, faces + [(0, 1, 2, 3), tuple(n * 4 + i for i in range(4))])


def cog(m):
    """반지름 12의 도는 판. 돌과 놋쇠를 번갈아 깔고 가운데로 톱날의 홈이 지난다."""
    m.add(lathe([(0, -0.9), (11.4, -0.9), (11.4, -0.10), (0, -0.10)], 48, wear=0), BRONZE, shade=0.55)
    # 깔린 판: 안에서 밖으로 돌, 놋쇠 띠, 돌, 쇠창살
    for (a, b), count, colors, deep in (((1.9, 4.6), 12, OLD, 0.14), ((5.0, 8.0), 20, OLD, 0.14), ((8.4, 11.0), 28, OLD, 0.14)):
        for k in range(count):
            w = 360 / count
            gap = math.degrees(0.03 / a)
            m.add(sector((a, b), (-0.16, random.uniform(-0.03, 0.0)), (k * w + gap, (k + 1) * w - gap)), TRIM if random.random() < 0.25 else colors, shade=random.uniform(0.8, 1.14))
    for a, b, colors in ((4.6, 5.0, BRASS), (8.0, 8.4, BRASS), (11.0, 11.95, BRONZE)):
        for k in range(16):
            m.add(sector((a, b), (-0.2, 0.0), (k * 22.5 + 0.2, k * 22.5 + 22.3), 3), colors, shade=random.uniform(0.85, 1.15))
        for k in range(24):
            t = math.radians(15 * k + 7.5)
            m.add(lathe([(0.08, 0), (0.06, 0.035), (0, 0.04)], 6, wear=0), BRIGHT, ((a + b) / 2 * math.cos(t), 0, (a + b) / 2 * math.sin(t)))
    m.add(lathe([(0, -0.1), (1.9, -0.1), (1.9, 0.01), (1.6, 0.03), (0, 0.03)], 32, wear=0), BRASS)
    m.add(mould(arc(0, 0, 1.25, 0, 360, 28)[:-1], [(-0.10, 0.02), (-0.05, 0.06), (0.05, 0.06), (0.10, 0.02)], True), BRIGHT, tilt=(-90, 0, 0))
    # 홈
    m.add(cube(18.6, 0.06, 1.24, 0.0), BRASS, (0, 0.0, 0))
    m.add(cube(18.2, 0.03, 0.62, 0.0), DARK, (0, 0.05, 0))
    # 옆과 밑: 맞물리는 이, 살, 굴대
    m.add(ring_gear(12.55, 10.6, 60, 0.75, 0.62), BRASS, (0, -1.35, 0), shade=0.9)
    m.add(ring_gear(11.2, 10.2, 60, 0.4, 0.0), IRON, (0, -1.75, 0))
    for k in range(8):
        t = 45 * k + 22.5
        m.add(cube(9.6, 0.7, 0.8, 0.06), IRON, (5.6 * math.cos(math.radians(t)), -1.7, 5.6 * math.sin(math.radians(t))), (0, -t, 0))
    m.add(lathe([(1.2, -22), (1.2, -5.0), (1.9, -4.2), (1.9, -3.2), (1.5, -2.8), (2.3, -1.8), (2.3, -0.9), (0, -0.9)], 14, wear=0), IRON)
    for y in (-6.5, -10.5, -15):
        m.add(lathe([(1.3, y - 0.3), (1.5, y - 0.15), (1.5, y + 0.15), (1.3, y + 0.3)], 14, wear=0), BRASS)


SPAN = 310 / 20 / 2


def fence(m):
    """울타리의 한 쪽. 반지름 11.1에서 11.8, 높이 5이고 뚫린 놋쇠 살이다."""
    mid = 11.45
    m.add(sector((11.1, 11.8), (0.0, 0.34), (-SPAN, SPAN), 3), BRONZE)
    m.add(sector((11.2, 11.7), (4.4, 4.62), (-SPAN, SPAN), 3), BRASS)
    m.add(sector((11.3, 11.6), (2.5, 2.64), (-SPAN, SPAN), 3), BRASS)
    spot = lambda t, y, r=mid: (r * math.cos(math.radians(t)), y, r * math.sin(math.radians(t)))
    for t in (-SPAN, SPAN):
        m.add(lathe([(0, 0.3), (0.17, 0.3), (0.13, 0.5), (0.11, 4.4), (0.19, 4.7), (0.12, 4.9), (0.16, 5.05), (0, 5.5)], 7, wear=0), BRASS, (mid * math.cos(math.radians(t)), 0, mid * math.sin(math.radians(t))))
    # 가는 창살과 그 위에서 만나는 홍예
    for k in range(1, 6):
        t = -SPAN + 2 * SPAN * k / 6
        m.add(tube([spot(t, 0.3), spot(t, 2.5), spot(t, 3.3 if k % 2 else 4.4)], [0.05, 0.05, 0.04], 5, 1), VERD if k % 2 else BRASS)
        if k % 2 == 0:
            m.add(lathe([(0, 0), (0.09, 0.08), (0.05, 0.2), (0.10, 0.34), (0, 0.72)], 6, wear=0), BRIGHT, (mid * math.cos(math.radians(t)), 4.6, mid * math.sin(math.radians(t))))
    for s in (-1, 1):
        path = [spot(s * SPAN * (1 - u), 2.62 + 1.78 * math.sin(u * math.pi / 2)) for u in (0, 0.25, 0.5, 0.75, 1.0)]
        m.add(tube(path, 0.065, 5, 1), BRASS)
    m.add(ring_gear(0.42, 0.24, 10, 0.12, 0.10), BRIGHT, spot(0, 1.4, mid - 0.06), (0, 0, 90))


def jamb(m):
    """트인 곳의 문설주. 원점은 바닥이고 높이 6.4다. 등의 빛은 게임이 넣는다."""
    m.add(worn(cube(0.95, 0.7, 0.95, 0.08), 0.02, 2), TRIM)
    m.add(lathe([(0.44, 0.7), (0.36, 0.9), (0.30, 1.1), (0.30, 4.6), (0.42, 4.8), (0.50, 5.05), (0.34, 5.15), (0.34, 5.3), (0, 5.3)], 10, wear=0), BRONZE)
    for y in (1.6, 2.8, 4.0):
        m.add(lathe([(0.31, y - 0.1), (0.38, y), (0.31, y + 0.1)], 10, wear=0), BRASS)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        m.add(tube([(0.36 * math.cos(a), 5.2, 0.36 * math.sin(a)), (0.44 * math.cos(a), 5.8, 0.44 * math.sin(a)), (0.0, 6.5, 0.0)], 0.05, 5, 3), BRASS)


# ---- 맞물린 자리의 벽과 뭍의 문턱

def pier(high, long, seed):
    """두 톱니 사이의 벽. 두께(x) 1.7, 길이(z) long이고 -z가 방의 벽 쪽이다. 문을 보는 끝이 z = long/2다."""
    def make(m):
        random.seed(seed)
        m.add(cube(1.4, 24 + high * (0.55 if high > 5 else 0.95), long - 0.3, 0.0), OLD, (0, -24, 0), shade=0.6)
        y, j = -5.0, 0
        while y < high - 0.1:
            tall = min(random.uniform(0.52, 0.7), high - y)
            step = min(1.0, max(0, (y - high * 0.55) / (high * 0.45))) * long * 0.42 if high > 5 else 0
            count = max(2, round((long - step) / 1.3))
            for k in range(count):
                a = -long / 2 + (long - step) * k / count
                b = -long / 2 + (long - step) * (k + 1) / count
                m.add(worn(cube(1.72 - 0.04 * (j % 2), tall - 0.02, b - a - 0.02, 0.05 if y > -1 else 0), 0.03, 2.2), TRIM if k == count - 1 or j % 5 == 0 else OLD, (0, y, (a + b) / 2), shade=random.uniform(0.82, 1.1))
            y += tall
            j += 1
        # 문을 보는 끝의 다발기둥
        for x in (-0.6, 0.6):
            m.add(lathe([(0, -0.2), (0.34, -0.2), (0.34, 0.4), (0.22, 0.6), (0.20, min(high, 6.4) - 0.8), (0.32, min(high, 6.4) - 0.4), (0.36, min(high, 6.4)), (0, min(high, 6.4) + 0.05)], 9, wear=0), TRIM, (x, 0, long / 2 + 0.06))
        if high > 5:
            # 문 위로 뻗다가 끊어진 홍예
            for k in range(5):
                m.add(worn(cube(1.3, 0.62, 0.66, 0.05), 0.03, 2), TRIM, (0, 6.4 + k * 0.52, long / 2 + 0.1 + 0.10 * k * k), (9 * k, 0, 0), shade=1.05)
        else:
            for k in range(6):
                m.add(rock(random.uniform(0.4, 0.8), 0.45, random.uniform(0.4, 0.8), 1, 9), OLD, (random.uniform(-0.5, 0.5), high - 0.08, random.uniform(-long / 2 + 0.5, long / 2 - 0.5)))
    return make


def sill(m):
    """뭍과 톱니 사이의 문턱. 폭(x) 1.7, 깊이(z) 9.4이고 원점은 윗면이다."""
    for k in range(6):
        m.add(worn(cube(1.66, 0.4, 1.52, 0.05), 0.012, 2.2), TRIM if k % 2 else OLD, (0, -0.4 + random.uniform(-0.015, 0), -3.92 + k * 1.567), shade=random.uniform(0.86, 1.1))
    m.add(cube(1.5, 1.2, 9.2, 0.0), OLD, (0, -1.5, 0), shade=0.6)
    for x in (-0.6, 0.6):
        m.add(cube(0.12, 0.05, 9.2, 0.01), BRASS, (x, -0.02, 0))


# ---- 구덩이를 도는 발판

def hub(m):
    """발판을 돌리는 돌기둥. 원점은 발판의 윗면 높이다."""
    y, j = -14.0, 0
    while y < 3.6:
        tall = random.uniform(0.6, 0.85)
        r = 1.36 if j % 6 else 1.5
        m.add(worn(lathe([(r - 0.05, y), (r, y + 0.05), (r, y + tall - 0.06), (r - 0.05, y + tall - 0.012)], 12, wear=0), 0.02), OLD if j % 6 else TRIM, tilt=(0, random.uniform(0, 14), 0), shade=random.uniform(0.85, 1.1))
        y += tall
        j += 1
    m.add(lathe([(1.36, 3.4), (1.5, 3.8), (1.9, 4.2), (1.95, 4.6), (1.5, 4.7), (1.1, 5.0), (0.5, 5.3), (0.3, 5.9), (0, 6.6)], 12, wear=0), TRIM)
    for y in (-1.6, 1.2):
        m.add(lathe([(1.52, y - 0.3), (1.62, y - 0.2), (1.62, y + 0.2), (1.52, y + 0.3)], 16, wear=0), BRASS)


def spinner(m):
    """기둥을 감고 도는 고리와 세 팔. 첫 팔이 +x다."""
    m.add(ring_gear(2.5, 1.55, 24, 0.45, 0.25), BRASS, (0, -1.3, 0))
    for k in range(3):
        a = -120 * k
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        for z in (-0.7, 0.7):
            m.add(tube([(2.0 * c - z * s, -1.05, 2.0 * s + z * c), (4.0 * c - z * s, -0.95, 4.0 * s + z * c), (7.0 * c - z * s, -0.72, 7.0 * s + z * c)], [0.20, 0.16, 0.12], 6, 1), IRON)
        m.add(tube([(2.0 * c, -1.2, 2.0 * s), (4.6 * c, -2.2, 4.6 * s), (6.6 * c, -0.9, 6.6 * s)], 0.10, 6, 4), BRASS)


def plate(m):
    """발판. 4.2 x 4.2이고 원점은 윗면이다."""
    m.add(cube(4.0, 0.34, 4.0, 0.05), BRONZE, (0, -0.52, 0))
    for k in range(6):
        m.add(worn(cube(0.62, 0.12, 3.76, 0.015), 0.008, 3), OAK, (-1.62 + k * 0.65, -0.12, 0), shade=random.uniform(0.85, 1.15))
    for s in (-1, 1):
        m.add(cube(4.2, 0.24, 0.24, 0.04), BRASS, (0, -0.22, s * 1.98))
        m.add(cube(0.24, 0.24, 3.8, 0.04), BRASS, (s * 1.98, -0.22, 0))
        for t in (-1, 1):
            m.add(lathe([(0.16, 0), (0.16, 0.08), (0.08, 0.16), (0, 0.18)], 8, wear=0), BRIGHT, (s * 1.98, 0.0, t * 1.98))


BUILD = [
    ("ArcWindow", bay(True), WALL), ("ArcNiche", bay(False), WALL),
    ("FoldTread", tread, OPEN), ("FoldShaft", drum_shaft, OPEN),
    ("NaveCog", cog, OPEN), ("CogFence", fence, {"wall": False, "deep": 0.3}), ("CogJamb", jamb, OPEN),
    ("NavePier", pier(13.0, 10.3, 7), OPEN), ("NaveStub", pier(2.6, 10.3, 8), OPEN), ("NaveSill", sill, OPEN),
    ("FerryHub", hub, OPEN), ("FerryArms", spinner, OPEN), ("FerryPlate", plate, OPEN),
]

if __name__ == "__main__":
    export(BUILD)
