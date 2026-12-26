"""종탑과 지붕. 흔들리는 종과 그 팔, 떨어져 구르는 큰 종과 멍에, 납을 입힌 지붕 네 가지, 내려오는 다리, 종이 걸리는 홍예를 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/peal.py -- \\
    game/assets/dressing/peal.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다. 치수는 sim/src/clock/belfry.rs의 수와 같아야 한다.
지붕 토막은 길이 4(x)이고 원점은 가운데 길의 윗면이다. 게임이 비탈의 기울기만큼 기울여 잇는다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import worn
from dial import BRASS, BRIGHT, BRONZE, OAK, OLD, on

VERDIGRIS = (0x4E6E62, 0x466258, 0x587A6C)
BELLWARE = (0x5C4E38, 0x665640, 0x524632)
LEADEN = (0x5A6068, 0x646A72, 0x50565E)
SLATES = (0x3E4650, 0x48505A, 0x363E48, 0x525A60)
MOSS = (0x46523C, 0x3E4A38)
OPEN = {"wall": False, "deep": 0.8}
LONG = 4.0


def bell(m, r, tall, sides, colors, rough=0.0):
    """입이 아래로 난 종. 어깨의 위가 y=0이고 입이 y=-tall이다. 안은 어둡다."""
    out = [(r, -tall), (r * 1.0, -tall * 0.97), (r * 0.93, -tall * 0.90), (r * 0.76, -tall * 0.72), (r * 0.64, -tall * 0.48), (r * 0.58, -tall * 0.26), (r * 0.52, -tall * 0.12), (r * 0.36, -tall * 0.03), (0, 0)]
    m.add(worn(lathe(out, sides, wear=0), rough, 0.9), colors)
    inside = [(r * 0.94, -tall), (r * 0.84, -tall * 0.88), (r * 0.68, -tall * 0.70), (r * 0.56, -tall * 0.46), (r * 0.48, -tall * 0.24), (0, -tall * 0.10)]
    points = [(p * math.cos(2 * math.pi * k / sides), y, p * math.sin(2 * math.pi * k / sides)) for p, y in inside[:-1] for k in range(sides)]
    n = len(inside) - 1
    m.add(bent(points, [(j * sides + k, j * sides + (k + 1) % sides, (j + 1) * sides + (k + 1) % sides, (j + 1) * sides + k) for j in range(n - 1) for k in range(sides)] + [tuple((n - 1) * sides + k for k in range(sides))]), DARK)
    lip = [(r * c, -tall, r * s) for q in (0.94, 1.0) for k in range(sides) for c, s in ((math.cos(2 * math.pi * k / sides) * q, math.sin(2 * math.pi * k / sides) * q),)]
    m.add(bent(lip, [(k, sides + k, sides + (k + 1) % sides, (k + 1) % sides) for k in range(sides)]), BRASS)
    for y, p in ((-0.905, 0.945), (-0.80, 0.86), (-0.22, 0.585), (-0.15, 0.555)):
        w = tall * 0.012
        m.add(lathe([(r * p - 0.05, y * tall - w), (r * p + 0.035 * r, y * tall - w * 0.5), (r * p + 0.035 * r, y * tall + w * 0.5), (r * p - 0.05, y * tall + w)], sides, wear=0), BRASS)


def swung(m):
    """축에 단 종. 원점은 축이고 종은 -y로 3.9 내려간다. 옆에 밧줄 바퀴를 물렸다."""
    m.add(cube(3.0, 0.62, 0.72, 0.08), OAK, (0, -0.34, 0))
    for x in (-1.1, 0, 1.1):
        m.add(cube(0.16, 0.76, 0.84, 0.03), IRON, (x, -0.42, 0))
    m.add(lathe([(0, -2.0), (0.2, -2.0), (0.24, -1.9), (0.24, 1.9), (0.2, 2.0), (0, 2.0)], 12, wear=0), BRONZE, tilt=(90, 0, 0))
    bell(Shifted(m, (0, -0.5, 0)), 1.62, 3.2, 28, BELLWARE)
    for k in range(4):
        x, z = 0.34 * math.cos(math.pi / 2 * k), 0.34 * math.sin(math.pi / 2 * k)
        m.add(tube([(x, -0.62, z), (x * 1.7, -0.45, z * 1.7), (x, -0.22, z)], 0.09, 6, 4), IRON)
    m.add(lathe([(0, -4.1), (0.16, -4.1), (0.34, -3.8), (0.30, -3.5), (0.09, -3.3), (0.07, -1.2), (0, -1.2)], 10, wear=0), IRON)
    for r, w in ((2.1, 0.22), (1.9, 0.08)):
        m.add(bar(arc(0, 0, r, 360, 0, 40)[:-1], w, 1.35, 1.62, True), OAK if w > 0.1 else IRON)
    for k in range(8):
        m.add(bar([on(0.3, 45 * k), on(2.1, 45 * k)], 0.15, 1.38, 1.56), OAK)


class Shifted:
    """`Part.add`에 자리를 더해 준다."""

    def __init__(self, m, by):
        self.m, self.by = m, by

    def add(self, bm, colors, at=(0, 0, 0), *rest, **more):
        self.m.add(bm, colors, tuple(a + b for a, b in zip(at, self.by)), *rest, **more)


def arm(m):
    """축에서 발판까지 5.5를 잇는 쇠 팔. 원점은 축이고 -y로 뻗는다. 두 가닥이 벌어졌다가 끝에서 모인다."""
    for s in (-1, 1):
        m.add(bar([(s * 0.16, -0.3), (s * 0.46, -1.8), (s * 0.40, -3.6), (s * 0.12, -5.2)], 0.22, -0.13, 0.13), IRON)
        m.add(bar([(s * 0.16, -0.3), (s * 0.46, -1.8), (s * 0.40, -3.6), (s * 0.12, -5.2)], 0.22, -0.13, -0.14), IRON)
    for k in range(4):
        m.add(bar([(-0.42, -1.4 - k * 0.75), (0.42, -1.9 - k * 0.75)] if k % 2 else [(0.42, -1.4 - k * 0.75), (-0.42, -1.9 - k * 0.75)], 0.10, -0.08, 0.10), BRONZE)
    m.add(lathe([(0, -0.24), (0.66, -0.24), (0.7, 0), (0.66, 0.24), (0.34, 0.36), (0, 0.42)], 18, wear=0), BRASS, tilt=(90, 0, 0))
    m.add(lathe([(0, -0.22), (0.40, -0.22), (0.40, 0.24), (0.2, 0.36), (0, 0.36)], 14, wear=0), BRASS, (0, -5.5, 0), (90, 0, 0))


def great(m):
    """떨어져 구르는 큰 종. 원점은 몸의 가운데이고 입은 -y, 반지름 4, 키 7이다. 오래된 금과 글귀의 띠가 있다."""
    up = Shifted(m, (0, 3.5, 0))
    bell(up, 4.0, 7.0, 44, BELLWARE, 0.03)
    # 녹청이 흘러내린 줄
    for k in range(22):
        t, y = random.uniform(0, 360), random.uniform(-0.75, -0.3)
        r = 4.0 * (0.60 + 0.22 * max(0, (-y - 0.45) / 0.3)) + 0.05
        x, z = r * math.cos(math.radians(t)), r * math.sin(math.radians(t))
        m.add(cube(random.uniform(0.15, 0.4), random.uniform(0.8, 1.8), 0.05, 0.01), VERDIGRIS, (x, 3.5 + y * 7 - 0.6, z), (0, 90 - t, 0))
    # 허리를 두른 글귀. 룬처럼 새긴 짧은 획들이다.
    for k in range(40):
        t = 9 * k
        x, z = 2.62 * math.cos(math.radians(t)), 2.62 * math.sin(math.radians(t))
        for s in range(random.choice((1, 2, 3))):
            m.add(cube(0.07, random.uniform(0.3, 0.55), 0.10, 0.01), BRASS, (x, 3.5 - 2.75 + s * 0.02, z), (0, 90 - t + (s - 1) * 3, random.uniform(-30, 30)))
    for k in range(12):
        t = 30 * k
        x, z = 3.62 * math.cos(math.radians(t)), 3.62 * math.sin(math.radians(t))
        m.add(lathe([(0.34, 0), (0.28, 0.10), (0.16, 0.12), (0.12, 0.24), (0, 0.28)], 10, wear=0), BRASS, (x, 3.5 - 6.0, z), (0, -t, -78))
    # 금 간 자리
    crack = [(-7.0, 0), (-6.1, 2.4), (-5.4, 0.6), (-4.6, 3.2), (-3.9, 2.0)]
    for (y0, a0), (y1, a1) in zip(crack, crack[1:]):
        r0, r1 = (4.0 * (0.6 + 0.4 * max(0, (-y - 3.4) / 3.6) ** 1.25) + 0.03 for y in (y0, y1))
        p = [(r0 * math.cos(math.radians(a0)), 3.5 + y0, r0 * math.sin(math.radians(a0))), (r1 * math.cos(math.radians(a1)), 3.5 + y1, r1 * math.sin(math.radians(a1)))]
        m.add(tube(p, [0.10, 0.05], 5, 1), DARK)
    for k in range(6):
        x, z = 0.95 * math.cos(math.pi / 3 * k), 0.95 * math.sin(math.pi / 3 * k)
        m.add(tube([(x, 3.35, z), (x * 1.35, 3.9, z * 1.35), (x * 0.4, 4.4, z * 0.4)], 0.20, 8, 4), BRONZE)
    m.add(lathe([(0, -4.1), (0.4, -4.1), (0.8, -3.4), (0.7, -2.8), (0.2, -2.3), (0.16, 2.4), (0, 2.4)], 14, wear=0), IRON)


def frame(m):
    """큰 종을 걸던 들보. 가운데가 원점이고 길이(z) 16, 밑에 종의 멍에가 걸린다."""
    for x in (-0.7, 0.7):
        m.add(worn(cube(0.7, 0.95, 16.0, 0.06), 0.03, 1.2), OAK, (x, 0, 0))
    for z in (-6.8, -3.4, 0, 3.4, 6.8):
        m.add(cube(2.4, 1.2, 0.36, 0.05), IRON, (0, -0.12, z))
    for s in (-1, 1):
        m.add(worn(cube(0.6, 6.0, 0.6, 0.05), 0.02, 1.2), OAK, (0, -4.6, s * 5.6), (s * 38, 0, 0))


def yoke(m):
    """큰 종의 멍에. 원점은 종의 가운데에서 4.4 위의 고리이고, 부러지면 반쪽씩 남는다."""
    for s in (-1, 1):
        m.add(tube([(0, 0.0, s * 0.3), (0, 0.5, s * 1.3), (0, 1.5, s * 1.6), (0, 2.6, s * 1.5)], [0.36, 0.34, 0.30, 0.26], 8, 4), IRON)
        m.add(cube(0.9, 0.4, 0.9, 0.08), BRONZE, (0, 2.3, s * 1.5))


def yard_gate(m):
    """비탈을 막은 문. 폭 18(z), 높이 6, 원점은 밑의 가운데이고 서쪽(-x)을 본다. 세로 널에 쇠띠와 못을 박았다."""
    count = 30
    for k in range(count):
        z = -8.7 + 17.4 * k / (count - 1)
        m.add(worn(cube(0.34, 5.6 + random.uniform(-0.1, 0.3), 17.4 / count - 0.03, 0.03), 0.015, 2), OAK, (0, 0, z), shade=random.uniform(0.75, 1.15))
    for y in (0.7, 2.9, 5.0):
        m.add(cube(0.5, 0.34, 17.8, 0.05), IRON, (0, y, 0))
        for k in range(18):
            m.add(lathe([(0.12, 0), (0.08, 0.07), (0, 0.10)], 6, wear=0), BRASS, (-0.25, y + 0.17, -8.4 + k * 0.988), (0, 0, 90))
    for z in (-8.9, -3.0, 3.0, 8.9):
        m.add(cube(0.7, 6.3, 0.42, 0.05), BRONZE, (0, 0, z))
        m.add(lathe([(0.3, 0), (0.34, 0.14), (0.12, 0.34), (0.16, 0.5), (0, 0.8)], 8, wear=0), BRASS, (0, 6.3, z))


def plates(m, z0, z1, y0, y1, rolls, colors, step=1.0, lift=0.0):
    """(z0, y0)에서 (z1, y1)로 기운 지붕 한 폭을 기와로 덮는다. 위로 갈수록 겹친다."""
    wide = math.hypot(z1 - z0, y1 - y0)
    rows = max(1, round(wide / step))
    tilt = math.degrees(math.atan2(y1 - y0, z1 - z0))
    for r in range(rows):
        for k in range(rolls):
            t = (r + 0.5) / rows
            x = -LONG / 2 + (k + 0.5) * LONG / rolls + (0.25 * LONG / rolls if r % 2 and k < rolls - 1 else 0)
            c = MOSS if random.random() < 0.05 else colors
            m.add(cube(LONG / rolls - 0.03, 0.12, wide / rows + 0.10, 0.02), c, (x, y0 + (y1 - y0) * t - 0.13 + lift, z0 + (z1 - z0) * t), (-tilt + 2.2 * (1 if y1 > y0 else -1), 0, random.uniform(-0.4, 0.4)), shade=random.uniform(0.75, 1.2))
    m.add(cube(LONG, 0.5, wide + 0.1, 0.0), LEADEN, (0, (y0 + y1) / 2 - 0.66, (z0 + z1) / 2), (-tilt, 0, 0), shade=0.6)


def lead(m, half, y=0.0):
    """가운데 길의 납판. 가로 이음매가 달리는 빠르기를 보여 준다."""
    for k in range(2):
        for s in range(count := max(2, round(half / 1.1))):
            w = half * 2 / count
            m.add(worn(cube(LONG / 2 - 0.03, 0.12, w - 0.04, 0.015), 0.008, 1.5), LEADEN, (-LONG / 4 + k * LONG / 2, y - 0.12, -half + (s + 0.5) * w), shade=random.uniform(0.82, 1.15))
        m.add(lathe([(0.055, -half), (0.055, half)], 6, wear=0), LEADEN, (-LONG / 2 + k * LONG / 2, y + 0.0, 0), (90, 0, 0), shade=1.25)
    m.add(cube(LONG, 0.6, half * 2, 0), LEADEN, (0, y - 0.74, 0), shade=0.6)


def gutter(m):
    """첫째 지붕: 두 비탈 사이의 넓은 납 홈. 홈의 반폭 3.2, 양옆은 9까지 2.8 솟는다."""
    lead(m, 3.2)
    for s in (-1, 1):
        plates(m, s * 3.2, s * 9.0, 0.0, 2.8, 5, SLATES)
        m.add(cube(LONG, 0.16, 0.24, 0.03), BRONZE, (0, -0.02, s * 3.2))


def ridge(m):
    """둘째 지붕: 용마루 위의 돌길. 반폭 3.6이고 양옆은 9까지 2.6 내려간다."""
    for k in range(3):
        for r in range(4):
            m.add(worn(cube(LONG / 3 - 0.03, 0.2, 1.62, 0.03), 0.012, 2), TRIM if (k + r) % 4 else OLD, (-LONG / 2 + (k + 0.5) * LONG / 3, -0.2, -2.46 + r * 1.64), shade=random.uniform(0.84, 1.1))
    m.add(cube(LONG, 0.7, 7.2, 0), OLD, (0, -0.88, 0), shade=0.6)
    for s in (-1, 1):
        m.add(cube(LONG, 0.20, 0.42, 0.04), BRONZE, (0, -0.16, s * 3.45))
        plates(m, s * 3.6, s * 9.0, -0.08, -2.6, 5, SLATES)
        for k in range(3):
            m.add(tube([(-1.5 + k * 1.4, -0.1, s * 3.6), (-1.5 + k * 1.4, 0.12, s * 3.72), (-1.36 + k * 1.4, 0.24, s * 3.66)], [0.08, 0.06, 0.03], 5, 3), BRONZE)


def broad(m):
    """넓은 지붕: 9까지 평평하다. 가운데는 납 길이고 양옆은 낮은 기와다."""
    lead(m, 3.0)
    for s in (-1, 1):
        plates(m, s * 3.0, s * 9.0, 0.0, 0.0, 5, SLATES, 1.2)


def spine(m):
    """셋째 지붕을 두 홈으로 가르는 등. 반폭 0.9, 높이 1.7이다."""
    for k in range(3):
        m.add(worn(cube(LONG / 3 - 0.03, 1.36, 1.74, 0.05), 0.02, 1.5), OLD, (-LONG / 2 + (k + 0.5) * LONG / 3, 0, 0), shade=random.uniform(0.82, 1.1))
    m.add(cube(LONG, 0.20, 2.0, 0.05), TRIM, (0, 1.32, 0))
    m.add(cube(LONG, 0.16, 1.3, 0.05), TRIM, (0, 1.5, 0))
    finial(m, (0, 1.6, 0), 2.6)


def sill(m):
    """용마루를 가로지르는 돌턱. 폭 7.2(z), 두께 0.6, 윗면이 y=0.45, 원점은 가운데다. 밝은 돌에 놋쇠를 둘렀다."""
    for k in range(6):
        m.add(worn(cube(0.6, 0.86, 1.17, 0.05), 0.015, 2), (0xB4B0A2, 0xA8A496), (0, -0.45, -3.0 + k * 1.2), shade=random.uniform(0.9, 1.1))
    m.add(cube(0.68, 0.10, 7.2, 0.02), BRIGHT, (0, 0.38, 0))


def parapet(m):
    """지붕 가장자리의 난간. 길이 4, 높이 1.5이고 안쪽(+z)을 본다. 밑에 돌머리 하나를 내밀었다."""
    m.add(cube(LONG, 0.3, 0.7, 0.05), TRIM, (0, -0.1, 0))
    m.add(cube(LONG, 0.24, 0.62, 0.05), TRIM, (0, 1.12, 0))
    for k in range(3):
        x = -LONG / 3 + k * LONG / 3
        m.add(cube(0.24, 0.96, 0.34, 0.03), OLD, (x + LONG / 6, 0.18, 0))
        m.add(bar(arc(x, 0.66, 0.36, 360, 0, 10)[:-1], 0.13, -0.10, 0.12, True), OLD)
    m.add(worn(cube(0.62, 1.9, 0.9, 0.06), 0.015, 2), TRIM, (-LONG / 2 + 0.3, -0.2, 0))
    finial(m, (-LONG / 2 + 0.3, 1.66, 0), 2.0)
    m.add(tube([(0.4, -0.4, -0.2), (0.4, -0.35, -0.9), (0.4, -0.1, -1.5), (0.4, -0.25, -1.9)], [0.34, 0.28, 0.24, 0.12], 7, 4), OLD)


def end(m):
    """지붕이 끊긴 자리의 돌벽. 폭 18(z), 원점은 윗면이고 12 내려간다. +x와 -x에서 본다."""
    for r in range(8):
        for k in range(9):
            z = -8.0 + k * 2.0 + (0.5 if r % 2 else -0.5) * (0 < k < 8)
            m.add(worn(cube(1.0 + random.uniform(-0.12, 0.12), 1.46, 1.95, 0.05), 0.03, 1), OLD, (0, -0.6 - (r + 1) * 1.5, z), shade=random.uniform(0.7, 1.05) * (1 - r * 0.04))
    m.add(cube(1.5, 0.5, 18.2, 0.08), TRIM, (0, -0.62, 0))
    for z in (-6.0, 0.0, 6.0):
        m.add(cube(1.9, 5.5, 1.2, 0.1), TRIM, (0, -7.6, z))


def bridge(m):
    """첫 틈의 다리. 길이 6.1(x)이고 폭 17.8, 윗면이 y=0, 원점은 서쪽 끝의 경첩이다."""
    for k in range(10):
        for s in range(3):
            m.add(worn(cube(0.58, 0.16, 5.86, 0.02), 0.012, 2), OAK, (0.32 + k * 0.605, -0.16, -5.93 + s * 5.93), shade=random.uniform(0.75, 1.2))
    for z in (-8.7, -3.0, 3.0, 8.7):
        m.add(cube(6.05, 0.26, 0.3, 0.04), IRON, (3.03, -0.4, z))
        for k in range(6):
            m.add(lathe([(0.10, 0), (0.07, 0.05), (0, 0.07)], 6, wear=0), BRASS, (0.4 + k * 1.05, 0.0, z))
    m.add(cube(0.24, 0.3, 17.8, 0.04), BRASS, (5.98, -0.30, 0))
    m.add(lathe([(0.24, -8.9), (0.24, 8.9)], 10, wear=0), BRONZE, (0, -0.3, 0), (90, 0, 0))


def arched(m):
    """종이 걸리는 문루. 두께 3(x는 0에서 3), 트인 폭 7.8, 트인 높이 8이고 원점은 서쪽 면의 바닥이다."""
    a, high = 3.9, 8.0
    for s in (-1, 1):
        for r in range(9):
            for k in range(3):
                w = 3.65
                m.add(worn(cube(3.0 - 0.04, 1.42, w, 0.07), 0.03, 0.9), OLD, (1.5, -0.6 + r * 1.45, s * (a + 0.12 + (k + 0.5) * w + (0.0 if r % 2 else 0.06))), shade=random.uniform(0.76, 1.08))
        for r in range(11):
            d = (0.95, 0.65)[r % 2]
            m.add(worn(cube(3.3, 0.70, d, 0.06), 0.02, 1.4), TRIM, (1.5, r * 0.73, s * (a + d / 2 - 0.02)), shade=random.uniform(0.88, 1.1))
    # 트인 자리의 홍예. 돌은 모서리에서 뜯겨 있다.
    path = [(-a, 5.0), (-a * 0.86, 6.4), (-a * 0.55, 7.5), (0, 8.15), (a * 0.55, 7.5), (a * 0.86, 6.4), (a, 5.0)]
    for piece in stones(path, 0.0, 1.0, 3.3):
        m.add(worn(piece, 0.03, 1.2), TRIM, (-0.15, 0, 0), (0, 90, 0), shade=random.uniform(0.85, 1.1))
    for r in range(4):
        for k in range(5):
            m.add(worn(cube(2.96, 1.2, 1.54, 0.06), 0.03, 1), OLD, (1.5, 8.6 + r * 1.22, -3.12 + k * 1.56), shade=random.uniform(0.76, 1.05))
    for k in range(9):
        m.add(cube(3.4, 1.3, 1.5, 0.08), TRIM, (1.5, 13.0, -14.0 + k * 3.5))
    m.add(cube(3.6, 0.5, 30.0, 0.08), TRIM, (1.5, 12.7, 0))


BUILD = [
    ("PealBell", swung, OPEN), ("PealArm", arm, OPEN), ("PealGreat", great, OPEN), ("PealFrame", frame, OPEN), ("PealYoke", yoke, OPEN), ("PealGate", yard_gate, OPEN),
    ("RoofGutter", gutter, OPEN), ("RoofRidge", ridge, OPEN), ("RoofBroad", broad, OPEN), ("RoofSpine", spine, OPEN), ("RoofSill", sill, OPEN), ("RoofParapet", parapet, OPEN),
    ("RoofEnd", end, OPEN), ("RoofBridge", bridge, OPEN), ("RoofArch", arched, OPEN),
]

if __name__ == "__main__":
    export(BUILD)
