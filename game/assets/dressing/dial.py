"""태엽 탑의 시계판과 추의 방. 등 뒤에서 빛나는 큰 유리 시계와 그 바늘, 바늘 끝의 발판, 큰 추와 그것이 치는 징을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/dial.py -- \\
    game/assets/dressing/dial.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다. 치수는 sim/src/clock/dial.rs, sway.rs의 수와 같아야 한다.
- 시계의 유리와 살과 테는 원점이 축이고 +z를 본다. 유리는 게임이 빛나는 재질로 그린다.
- 바늘은 축에서 +y로 뻗는다. 발판의 원점은 윗면 가운데고, 바늘은 그 뒤(-z)를 지난다.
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
OAK = (0x4E3A28, 0x5A442E, 0x443222)
OPEN = {"wall": False, "deep": 0.7}
WALL = {"wall": True, "deep": 0.6}
WIDE = 13.2


def on(r, t):
    """축에서 r만큼, 열두 시에서 시곗바늘 쪽으로 t도 돈 자리"""
    return r * math.sin(math.radians(t)), r * math.cos(math.radians(t))


def ring(r, wide, low, high, n=96):
    return bar(arc(0, 0, r, 360, 0, n)[:-1], wide, low, high, True)


def pane(r, t, z, n):
    """r과 t의 [처음, 끝]을 채운, 앞을 보는 유리"""
    a = [on(r[0], t[0] + (t[1] - t[0]) * k / n) for k in range(n + 1)]
    b = [on(r[1], t[0] + (t[1] - t[0]) * k / n) for k in range(n + 1)]
    points = [(*p, z) for p in a + b]
    return bent(points, [(k, k + 1, n + 2 + k, n + 1 + k)[::-1] for k in range(n)])


# ---- 시계판

def glass(m):
    """안에서 밖으로 해, 꽃잎, 다이아 바탕, 숫자의 고리, 분의 고리. 조각마다 빛이 조금씩 다르다."""
    pale, honey, sea, night = (0xFFF2D4, 0xF4E2BC), (0xE8A94E, 0xD98F38), (0x5E8E96, 0x4C7C88), (0x2E4C70, 0x284264)
    rows = [((0.0, 1.5), 12, honey), ((1.5, 2.9), 24, honey), ((2.9, 4.4), 24, night), ((4.4, 6.0), 36, sea), ((6.0, 7.6), 36, pale), ((7.6, 9.0), 48, sea),
            ((9.0, 10.4), 48, pale), ((10.4, 11.8), 60, pale), ((11.8, 12.4), 60, honey), ((12.4, WIDE), 60, night)]
    for (a, b), count, colors in rows:
        for k in range(count):
            if a == 2.9 and k % 2:
                colors_now = honey
            elif a == 7.6 and k % 4 == 0:
                colors_now = honey
            else:
                colors_now = colors
            t = 360 / count
            # 가운데일수록 등불에 가깝고, 위쪽은 그을렸다.
            soot = 0.86 + 0.14 * math.cos(math.radians(t * k + 180))
            m.add(pane((a, b), (t * k, t * (k + 1)), 0.0, 1 if count > 40 else 2), colors_now, shade=random.uniform(0.72, 1.12) * soot)


def numeral(m, text, t, r=10.35, tall=1.9, z=0.32):
    """축을 밑으로 두고 선 로마 숫자. 검은 쇠다."""
    wide = {"I": 0.46, "V": 1.05, "X": 1.05}
    x = -sum(wide[c] for c in text) / 2
    turn = math.radians(-t)
    put = lambda px, py: ((px * math.cos(turn) - (py + r) * math.sin(turn)), (px * math.sin(turn) + (py + r) * math.cos(turn)))
    h = tall / 2
    stroke = lambda p, q, w: m.add(bar([put(*p), put(*q)], w, 0.06, z), DARK)
    for c in text:
        mid = x + wide[c] / 2
        if c == "I":
            stroke((mid, -h), (mid, h), 0.26)
        elif c == "V":
            stroke((mid - 0.36, h), (mid, -h), 0.30)
            stroke((mid + 0.36, h), (mid, -h), 0.14)
        else:
            stroke((mid - 0.36, h), (mid + 0.36, -h), 0.30)
            stroke((mid + 0.36, h), (mid - 0.36, -h), 0.14)
        x += wide[c]
    w = sum(wide[c] for c in text) / 2
    for y in (-h, h):
        stroke((-w, y), (w, y), 0.14)


def tracery(m):
    """유리를 문 쇠살과 숫자. 뒤의 빛 앞에 검게 선다."""
    for r, w, high in ((1.5, 0.12, 0.2), (2.9, 0.22, 0.34), (6.0, 0.10, 0.2), (9.0, 0.30, 0.42), (11.8, 0.22, 0.34), (12.4, 0.12, 0.24)):
        m.add(ring(r, w, 0.02, high, 72), IRON)
    # 가운데에서 뻗은 열두 살과 그 사이를 잇는 뾰족한 홍예
    for k in range(12):
        t = 30 * k
        m.add(bar([on(2.9, t), on(9.0, t)], 0.20, 0.02, 0.36), IRON)
        m.add(bar([on(0.6, t + 15), on(2.9, t + 15)], 0.09, 0.02, 0.2), IRON)
        for s in (-1, 1):
            m.add(bar([on(4.0, t + 15 + s * 15), on(6.4, t + 15 + s * 14), on(7.7, t + 15 + s * 9), on(8.7, t + 15)], 0.15, 0.02, 0.30), IRON)
            m.add(bar([on(3.0, t + 15), on(4.6, t + 15 + s * 7), on(6.2, t + 15 + s * 5.5), on(7.1, t + 15)], 0.10, 0.02, 0.24), IRON)
        x, y = on(5.2, t + 15)
        m.add(bar(arc(x, y, 0.42, 360, 0, 12)[:-1], 0.08, 0.02, 0.2, True), IRON)
    # 납살: 숫자의 고리를 나눈 가는 금
    for k in range(60):
        t = 6 * k
        big = k % 5 == 0
        m.add(bar([on(11.8, t), on(12.4 if not big else WIDE, t)], 0.20 if big else 0.08, 0.02, 0.32 if big else 0.2), DARK if big else IRON)
        if k % 5 == 2:
            m.add(bar([on(9.0, t + 3), on(11.8, t + 3)], 0.10, 0.02, 0.2), IRON)
    for n, text in enumerate(("XII", "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI")):
        numeral(m, text, 30 * n)


def rim(m):
    """시계를 문 돌 테와 놋쇠 띠. 안쪽 반지름 13.2, 바깥은 15다."""
    for k, piece in enumerate(stones(arc(0, 0, WIDE + 0.25, 360, 0, 60), 0.0, 1.5, 0.5)):
        m.add(piece, TRIM if k % 5 == 0 else OLD, (0, 0, -0.1), shade=random.uniform(0.86, 1.1))
    m.add(mould(arc(0, 0, WIDE + 0.12, 360, 0, 96)[:-1], [(-0.22, 0.0), (-0.22, 0.34), (-0.06, 0.52), (0.12, 0.40), (0.2, 0.44), (0.2, 0.2)], True), BRASS)
    m.add(mould(arc(0, 0, WIDE + 1.72, 360, 0, 96)[:-1], [(-0.14, 0.1), (-0.12, 0.5), (0.02, 0.62), (0.14, 0.42), (0.14, 0.0)], True), TRIM)
    for k in range(12):
        x, y = on(WIDE + 0.95, 30 * k)
        m.add(lathe([(0.52, 0), (0.44, 0.14), (0.30, 0.16), (0.26, 0.32), (0, 0.36)], 12, wear=0), BRONZE, (x, y, 0.32), (90, 0, 0))


# ---- 바늘과 발판. 옆에서 보아 검은 윤곽이 되므로 테두리의 모양에 공을 들인다.

def flat(m, points, z, thick, colors, shade=1.0):
    n = len(points)
    m.add(solid([(x, y, z + s * thick / 2) for s in (-1, 1) for x, y in points], [tuple(range(n))[::-1], tuple(range(n, 2 * n))] + [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)]), colors, shade=shade)


def hand(long, wide, tail):
    """꼬리에 추를 단 바늘. 살이 두 갈래로 벌어졌다 모인다."""
    def make(m):
        for s in (-1, 1):
            path = [(s * 0.22, 1.0), (s * wide, long * 0.26), (s * wide * 0.72, long * 0.5), (s * 0.16, long * 0.66)]
            m.add(bar(path, 0.24, -0.12, 0.12), IRON)
            m.add(bar(path, 0.24, -0.12, -0.13), IRON)
            m.add(bar([(s * 0.10, long * 0.66), (s * wide * 0.8, long * 0.74), (s * wide * 0.35, long * 0.80), (s * 0.05, long * 0.88)], 0.15, -0.09, 0.09), IRON)
        flat(m, [(-0.24, 0.6), (0.24, 0.6), (0.17, long), (-0.17, long)], 0.0, 0.2, IRON)
        # 가운데 살의 놋쇠 등
        flat(m, [(-0.07, 0.8), (0.07, 0.8), (0.05, long), (-0.05, long)], 0.12, 0.1, BRASS)
        for y in (long * 0.26, long * 0.5):
            m.add(cube(wide * 1.7, 0.16, 0.14, 0.02), IRON, (0, y, 0))
        flat(m, [(-0.2, -tail), (0.2, -tail), (0.34, -0.6), (-0.34, -0.6)], 0.0, 0.2, IRON)
        m.add(lathe([(0, -0.18), (0.78, -0.18), (0.86, 0), (0.78, 0.18), (0, 0.18)], 20, wear=0), BRONZE, (0, -tail, 0), (90, 0, 0))
        m.add(lathe([(0, 0.18), (0.42, 0.18), (0.30, 0.26), (0, 0.28)], 14, wear=0), BRASS, (0, -tail, 0), (90, 0, 0))
        m.add(lathe([(0, -0.24), (0.95, -0.24), (1.0, 0.0), (0.95, 0.24), (0.55, 0.3), (0.4, 0.5), (0, 0.56)], 24, wear=0), BRASS, (0, 0, 0), (90, 0, 0))
        # 발판을 거는 굴대
        m.add(lathe([(0, -0.2), (0.34, -0.2), (0.34, 0.26), (0.18, 0.42), (0, 0.42)], 14, wear=0), BRASS, (0, long, 0), (90, 0, 0))
    return make


def cradle(half):
    """바늘 끝에 걸린 발판. 폭이 half의 두 배, 깊이 2.6이다. 밑에 추를 달아 늘 바로 선다."""
    def make(m):
        w = half * 2
        for k in range(count := round(w / 0.42)):
            m.add(worn(cube(w / count - 0.02, 0.10, 2.44, 0.015), 0.006, 3), OAK, (-half + (k + 0.5) * w / count, -0.10, 0), shade=random.uniform(0.85, 1.2))
        for s in (-1, 1):
            m.add(cube(w + 0.1, 0.26, 0.14, 0.03), BRONZE, (0, -0.27, s * 1.24))
            m.add(cube(0.14, 0.26, 2.5, 0.03), BRONZE, (s * half, -0.27, 0))
            # 앞뒤의 처마 장식과 네 귀의 꼭지
            for t in (-1, 1):
                m.add(lathe([(0.12, -0.3), (0.14, 0.0), (0.07, 0.08), (0.11, 0.16), (0, 0.32)], 8, wear=0), BRASS, (s * half, 0, t * 1.24))
            m.add(tube([(s * half, -0.26, 0), (s * half * 0.86, -0.72, 0), (s * half * 0.45, -0.98, 0), (0, -1.02, 0)], [0.09, 0.08, 0.07], 6, 4), IRON)
            m.add(tube([(s * half * 0.55, -0.28, 0), (s * half * 0.5, -0.62, 0), (s * half * 0.2, -0.66, 0), (s * half * 0.24, -0.46, 0)], 0.05, 5, 4), IRON)
        # 뒤의 멍에. 바늘의 굴대를 문다.
        m.add(cube(0.9, 0.36, 0.2, 0.04), IRON, (0, -0.34, -1.36))
        m.add(lathe([(0, 0), (0.22, 0.04), (0.42, 0.34), (0.36, 0.62), (0.12, 0.78), (0.10, 0.95), (0, 0.95)], 12, wear=0), BRONZE, (0, -1.9, 0))
    return make


def porch(m):
    """열두 시의 발코니. 윗면이 y=0, x가 -3에서 3, z가 -5에서 -1.75다. 벽에서 뻗은 까치발이 받친다."""
    for k in range(6):
        m.add(worn(cube(0.98, 0.2, 3.2, 0.03), 0.012, 2.4), TRIM, (-2.5 + k, -0.2, -3.37), shade=random.uniform(0.9, 1.1))
    m.add(cube(6.2, 0.3, 3.25, 0.04), OLD, (0, -0.5, -3.37))
    m.add(cube(6.3, 0.10, 0.10, 0.02), BRASS, (0, -0.12, -1.74))
    for x in (-2.5, 0, 2.5):
        for k in range(4):
            m.add(cube(0.5, 0.42, 2.7 - k * 0.66, 0.05), TRIM, (x, -0.92 - k * 0.42, -4.9 + (2.7 - k * 0.66) / 2), shade=random.uniform(0.85, 1.1))


def corbel_stand(m):
    """종 치는 석상이 선 까치발. 윗면이 y=0이고 벽은 z=-2다."""
    m.add(cube(3.4, 0.34, 3.0, 0.06), TRIM, (0, -0.34, -0.5))
    m.add(cube(3.0, 0.3, 2.6, 0.05), OLD, (0, -0.64, -0.7))
    for k in range(5):
        w = 2.4 - k * 0.42
        m.add(worn(cube(w, 0.5, 2.3 - k * 0.42, 0.06), 0.02, 2), OLD, (0, -1.14 - k * 0.5, -2.0 + (2.3 - k * 0.42) / 2), shade=random.uniform(0.85, 1.12))
    finial(m, (0, -3.9, -1.6), 2.2)


# ---- 큰 추. 원점은 매달린 축이고 -y로 드리운다. 팔은 30이다.

ARM = 30.0


def pendulum(m):
    """팔과 큰 추. 두 가닥의 팔이 발판을 비켜 내려가 밑의 추를 문다."""
    m.add(lathe([(0, -2.1), (0.55, -2.1), (0.62, -1.7), (0.45, -1.5), (0.45, 1.5), (0.62, 1.7), (0.55, 2.1), (0, 2.1)], 16, wear=0), BRASS, tilt=(90, 0, 0))
    for z in (-1.5, 1.5):
        m.add(cube(0.36, ARM * 0.86, 0.22, 0.04), IRON, (0, -ARM * 0.86, z))
        for s in (-1, 1):
            m.add(cube(0.07, ARM * 0.84, 0.10, 0.0), BRASS, (s * 0.24, -ARM * 0.85, z))
        for k in range(7):
            m.add(cube(0.74, 0.34, 0.40, 0.06), BRONZE, (0, -3.0 - k * 3.5, z))
    # 두 가닥을 잇는 갈고리 살과 마름모
    for k in range(6):
        y = -4.6 - k * 3.5
        m.add(tube([(0, y - 1.2, -1.4), (0, y, 0), (0, y - 1.2, 1.4)], 0.09, 6, 3), IRON)
        m.add(tube([(0, y + 1.2, -1.4), (0, y, 0), (0, y + 1.2, 1.4)], 0.09, 6, 3), IRON)
    # 팔이 갈라져 발판의 네 귀를 문다.
    m.add(cube(0.7, 0.6, 3.7, 0.08), BRASS, (0, -ARM * 0.86 - 0.3, 0))


def car(m):
    """추에 매단 발판. 6.8 x 6.8이고 원점은 윗면이다. 네 귀의 쇠줄은 게임이 팔 끝에 잇는다."""
    for k in range(13):
        m.add(worn(cube(0.48, 0.14, 6.2, 0.02), 0.008, 3), OAK, (-3.0 + k * 0.5, -0.14, 0), shade=random.uniform(0.82, 1.18))
    for s in (-1, 1):
        m.add(cube(6.8, 0.5, 0.26, 0.05), BRONZE, (0, -0.5, s * 3.27))
        m.add(cube(0.26, 0.5, 6.4, 0.05), BRONZE, (s * 3.27, -0.5, 0))
        for t in (-1, 1):
            m.add(lathe([(0.24, -0.55), (0.24, 0.1), (0.14, 0.2), (0.17, 0.34), (0, 0.5)], 8, wear=0), BRASS, (s * 3.25, 0, t * 3.25))
        # 앞에서 보이는 옆면의 꽃살
        for k in range(8):
            x = -2.8 + k * 0.8
            m.add(tube([(x - 0.36, -0.14, s * 3.42), (x, -0.42, s * 3.44), (x + 0.36, -0.14, s * 3.42)], 0.05, 5, 3), BRASS)
    m.add(cube(6.4, 0.2, 6.4, 0.04), IRON, (0, -0.56, 0))


def bob(m):
    """발판 밑의 큰 추. 볼록한 놋쇠 렌즈에 해와 달을 새겼다. 가운데가 원점이고 +z와 -z를 본다."""
    m.add(lathe([(0, -0.95), (1.2, -0.88), (2.2, -0.55), (2.55, -0.30), (2.75, -0.32), (2.85, 0), (2.75, 0.32), (2.55, 0.30), (2.2, 0.55), (1.2, 0.88), (0, 0.95)], 40, wear=0), BRONZE, tilt=(90, 0, 0))
    for s in (-1, 1):
        for r, z in ((2.3, 0.56), (1.35, 0.90)):
            m.add(ring(r, 0.14, z - 0.12, z + 0.08, 40), BRASS, (0, 0, 0), (0, 0 if s > 0 else 180, 0))
        for k in range(16):
            a, b = on(1.45, 22.5 * k), on(2.2 if k % 2 else 1.95, 22.5 * k)
            m.add(bar([a, b], 0.16, 0.55, 0.92), BRIGHT if k % 2 else BRASS, tilt=(0, 0 if s > 0 else 180, 0))
    m.add(lathe([(0.5, 2.3), (0.34, 2.7), (0.34, 3.4), (0.6, 3.6), (0, 3.6)], 12, wear=0), IRON)
    m.add(lathe([(0, -3.5), (0.12, -3.3), (0.42, -2.9), (0.5, -2.7), (0, -2.6)], 12, wear=0), BRASS)


def gong(m):
    """추가 치는 놋쇠 징. 서쪽(-x)을 보고, 원점은 원반의 가운데다. 뒤의 돌에 물린 테가 받친다."""
    m.add(lathe([(0, -0.14), (0.7, -0.24), (0.8, -0.05), (2.0, 0.0), (2.35, 0.12), (2.35, 0.26), (0, 0.26)], 36, wear=0), BRASS, tilt=(0, 0, -90))
    m.add(lathe([(2.45, -0.12), (2.75, -0.12), (2.85, 0.1), (2.85, 0.5), (2.45, 0.5)], 36, wear=0), IRON, tilt=(0, 0, -90))
    for k in range(8):
        y, z = on(2.62, 45 * k + 22.5)
        m.add(cube(0.7, 0.5, 0.5, 0.08), BRONZE, (0.12, y - 0.25, z))


def truss(m):
    """추의 축을 받치는 들보 한 토막. 길이(x) 5, 높이 1.8이고 원점은 가운데다."""
    for y in (-0.9, 0.7):
        m.add(cube(5.0, 0.22, 0.5, 0.03), IRON, (0, y, 0))
    for k in range(4):
        x = -2.5 + k * 1.25
        a, b = (x, -0.7), (x + 1.25, 0.7)
        m.add(bar([a, b] if k % 2 else [(a[0], b[1]), (b[0], a[1])], 0.16, -0.1, 0.1), IRON)
        m.add(bar([a, b] if k % 2 else [(a[0], b[1]), (b[0], a[1])], 0.16, -0.1, -0.12), IRON)
    for x in (-2.4, 2.4):
        m.add(cube(0.3, 1.5, 0.42, 0.04), BRONZE, (x, -0.72, 0))


def gauge(m):
    """추의 폭을 재는 눈금 활. 원점은 축이고 반지름 19.2에서 20.4다. 등은 게임이 켠다."""
    span = 32
    path = lambda r: [on(-r, t) for t in range(-span, span + 1, 2)]
    m.add(bar(path(20.4), 0.26, -0.08, 0.16), BRONZE)
    m.add(bar(path(19.2), 0.16, -0.08, 0.12), BRASS)
    for k in range(-span, span + 1, 2):
        m.add(bar([on(-19.2, k), on(-20.4 if k % 4 == 0 else -19.7, k)], 0.10, -0.06, 0.1), BRASS)


def escape(m):
    """째깍거리는 큰 톱니. 이가 한쪽으로 휘었다. 반지름 4이고 +z를 본다."""
    count = 15
    for k in range(count):
        t = 360 / count * k
        m.add(bar([on(3.2, t), on(3.62, t + 6), on(4.05, t + 13)], 0.34, -0.14, 0.14), BRASS)
        m.add(bar([on(4.0, t + 12), on(3.2, t + 14)], 0.2, -0.14, 0.14), BRASS)
    m.add(ring(3.1, 0.5, -0.16, 0.2, 60), BRASS)
    for k in range(5):
        m.add(bar([on(0.5, 72 * k), on(1.7, 72 * k + 10), on(2.95, 72 * k)], 0.34, -0.1, 0.16), BRONZE)
    m.add(lathe([(0, -0.3), (0.75, -0.3), (0.7, 0.3), (0.35, 0.5), (0, 0.52)], 18, wear=0), IRON, tilt=(90, 0, 0))


def anchor(m):
    """톱니를 하나씩 놓아주는 닻. 원점은 걸린 축이고 두 발이 톱니를 문다."""
    m.add(bar([on(5.0, -128), on(4.0, -112), on(1.9, -78), on(0.4, 0), on(1.9, 78), on(4.0, 112), on(5.0, 128)], 0.6, -0.16, 0.2), IRON)
    m.add(bar([on(4.6, -122), on(4.0, -112), on(1.9, -78), on(0.4, 0), on(1.9, 78), on(4.0, 112), on(4.6, 122)], 0.16, 0.18, 0.28), BRASS)
    for s in (-1, 1):
        x, y = on(5.0, s * 128)
        m.add(cube(0.7, 0.9, 0.5, 0.06), BRIGHT, (x, y - 0.3, 0), (0, 0, s * 20))
    m.add(lathe([(0, -0.4), (0.8, -0.4), (0.8, 0.3), (0.4, 0.5), (0, 0.5)], 18, wear=0), BRASS, tilt=(90, 0, 0))


BUILD = [
    ("DialGlass", glass, WALL), ("DialTrace", tracery, {"wall": True, "deep": 0.25}), ("DialRim", rim, WALL),
    ("DialLong", hand(11.6, 0.95, 3.4), OPEN), ("DialShort", hand(7.0, 1.15, 2.4), OPEN),
    ("DialCradle", cradle(2.2), OPEN), ("DialPerch", cradle(1.7), OPEN), ("DialPorch", porch, OPEN), ("DialStand", corbel_stand, OPEN),
    ("SwayArm", pendulum, OPEN), ("SwayCar", car, OPEN), ("SwayBob", bob, OPEN), ("SwayGong", gong, OPEN), ("SwayTruss", truss, OPEN), ("SwayGauge", gauge, OPEN),
    ("EscapeWheel", escape, OPEN), ("EscapeAnchor", anchor, OPEN),
]

if __name__ == "__main__":
    export(BUILD)
