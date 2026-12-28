"""계단 폭포. 부채꼴 단, 물이 쏟아지는 둑, 문을 입으로 문 외눈의 얼굴, 달빛 등과 거울, 돌연잎을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/falls.py -- \\
    game/assets/dressing/falls.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다. 크기는 sim/src/crystal/falls.rs의 숫자와 같아야 한다.
- 단과 벽과 둑의 원점은 단의 윗면 높이(DECK)이고, 부채의 원점은 그 축이다. x는 방의 서쪽 벽에서 잰 것을 축의 x만큼 옮겼다.
- 눈은 +z를 보고 원점이 눈동자다. 게임이 돌려서 얼굴에 끼운다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import rock, solid, worn

OLD = BRICK + (0x5C6064, 0x5E6A6A)
WET = (0x4E5A60, 0x465258, 0x56626A)
BRASS = (0x9C7A3C, 0x8C6C34, 0xA88848)
PATINA = (0x5E5A44, 0x566050, 0x6A6048)
HALF = 15.0
SPREAD = math.tan(math.radians(HALF))


def split(low, high, count, gap):
    cuts = [low] + [low + (high - low) * (k + random.uniform(-0.18, 0.18)) / count for k in range(1, count)] + [high]
    return [(a + gap / 2, b - gap / 2) for a, b in zip(cuts, cuts[1:])]


def slab(corners, low, high):
    """(x, z) 넷을 세워 올린 돌"""
    points = [(x, y, z) for y in (low, high) for x, z in corners]
    return solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)], 0.018, 1)


class Blade:
    """부채 한 칸. u는 옆으로, d는 축에서 바깥으로 잰다."""

    def __init__(self, m, angle):
        self.m, self.angle, self.a = m, angle, math.radians(angle)

    def spot(self, u, y, d):
        return (u * math.cos(self.a) + d * math.sin(self.a), y, -u * math.sin(self.a) + d * math.cos(self.a))

    def add(self, bm, colors, u, y, d, **how):
        self.m.add(bm, colors, self.spot(u, y, d), (0, self.angle, 0), **how)


def fan(m, angles, long, near, keep, hang):
    """축에서 부채로 펼쳐진 단. 끝의 턱돌과 쇠시리와 까치발, 그 밑으로 무너져 내린 속돌까지."""
    for angle in angles:
        b = Blade(m, angle)
        rows = split(near, long - 0.7, round((long - 0.7 - near) / 1.15), 0.0)
        for j, (s, e) in enumerate(rows):
            count = max(1, round((s + e) * SPREAD / 1.5))
            cuts = [-1 + 2 * k / count for k in range(count + 1)]
            for l, r in zip(cuts, cuts[1:]):
                if not keep(*b.spot((l + r) / 2 * (s + e) / 2 * SPREAD, 0, (s + e) / 2)[::2]):
                    continue
                g = 0.014
                corners = [(l * s * SPREAD + g, s + g), (r * s * SPREAD - g, s + g), (r * e * SPREAD - g, e - g), (l * e * SPREAD + g, e - g)]
                sunk = random.uniform(-0.035, 0.0) - 0.004
                b.add(slab(corners, -0.3, sunk), TRIM if random.random() < 0.22 else OLD, 0, 0, 0, shade=random.uniform(0.76, 1.08))
        wide = long * SPREAD
        for l, r in split(-wide, wide, 4, 0.02):
            chip = random.uniform(0.0, 0.10)
            b.add(worn(cube(r - l, 0.32, 0.78 - chip, 0.05), 0.014, 5), TRIM, (l + r) / 2, -0.325, long - 0.34 - chip / 2, shade=random.uniform(0.88, 1.12))
        b.add(mould([(-wide, -0.33), (wide, -0.33)], [(0.0, -0.5), (0.0, 0.04), (-0.08, 0.06), (-0.16, -0.05), (-0.26, -0.05), (-0.26, -0.5)]), TRIM, 0, 0, long)
        for k in range(7):
            u = wide * (k - 3) / 3.3
            b.add(loft([[(x, y, z) for x, y in ((-0.16, -1.0 + 0.4 * f), (0.16, -1.0 + 0.4 * f), (0.16, -0.58), (-0.16, -0.58))] for z, f in ((-0.9, -0.6), (-0.35, -0.2), (-0.06, 0.55))], 0.02), TRIM, u, 0, long, shade=random.uniform(0.85, 1.1))
        for l, r in split(-wide, wide, 6, 0.03):
            b.add(cube(r - l, 1.02, 0.5, 0.0), OLD, (l + r) / 2, -1.6, long - 0.5, shade=0.8)
        # 속돌은 가운데로 갈수록 깊이 남아 있다.
        for j in range(hang):
            back = 0.8 + 1.0 * j
            if back > long - 1.0:
                break
            reach = (long - back) * SPREAD
            for l, r in split(-reach, reach, max(2, round(reach * 1.6)), 0.05):
                if random.random() < 0.88:
                    tall = random.uniform(0.5, 0.8)
                    b.add(worn(cube(r - l, tall, 1.3 + random.uniform(0, 0.3), 0.04), 0.04, 3), WET, (l + r) / 2, -1.6 - 0.62 * j - tall + 0.1, long - back - 0.4, shade=0.95 - 0.05 * j)


def crescent(m, at, r, turn=0.0, colors=BRASS, up=0):
    """바닥에 박은 초승달. up이 90이면 벽에 선다."""
    n = 14
    points = []
    for y in (-0.02, 0.022):
        for k in range(n + 1):
            a = math.radians(-125 + 250 * k / n)
            points.append((r * math.cos(a), y, r * math.sin(a)))
        for k in range(n, -1, -1):
            a = math.radians(-125 + 250 * k / n)
            f = 0.78 if 0 < k < n else 1.0
            points.append((r * (math.cos(a) * f - (0.30 if 0 < k < n else 0)) , y, r * math.sin(a) * f))
    size = 2 * n + 2
    quads = [(k, k + 1, size - 2 - k, size - 1 - k) for k in range(n)]
    faces = [tuple(i + size for i in q) for q in quads] + [(k, (k + 1) % size, size + (k + 1) % size, size + k) for k in range(size)]
    m.add(solid(points, faces), colors, at, (up, turn, 0), shade=1.15)


def ring(r, wide, high, sides=48, low=-0.02):
    return loft([[(q * math.cos(math.tau * k / sides), y, q * math.sin(math.tau * k / sides)) for k in range(sides)] for q, y in ((r - wide, low), (r - wide * 0.7, high), (r + wide * 0.7, high), (r + wide, low))], 0.0, False)


def apron(m, long):
    """남쪽으로 펼쳐진 다섯 칸. 양 끝의 칸은 벽 쪽으로 네모나게 넓어진다."""
    fan(m, (-60, -30, 0, 30, 60), long, 0.35, lambda x, z: True, 3)
    wide = long * SPREAD
    for side in (-1, 1):
        b = Blade(m, 60 * side)
        for s, e in split(long * 0.4, long, 6, 0.0):
            g = 0.014
            corners = [(side * (s * SPREAD + g), s + g), (side * (wide - 0.42), s + g), (side * (wide - 0.42), e - g), (side * (min(e * SPREAD, wide - 0.44) + g), e - g)]
            if s * SPREAD < wide - 0.6:
                b.add(slab(corners, -0.3, random.uniform(-0.035, -0.004)), OLD, 0, 0, 0, shade=random.uniform(0.76, 1.08))
            b.add(worn(cube(0.42, 0.32, e - s - 0.02, 0.05), 0.014, 5), TRIM, side * (wide - 0.21), -0.32, (s + e) / 2, shade=1.05)
            b.add(cube(0.4, 1.3, e - s - 0.02, 0.0), WET, side * (wide - 0.3), -1.6, (s + e) / 2)
    scree(m, long, ((-72, -48), (48, 72)), 14)


def scree(m, long, spans, count):
    for _ in range(count):
        a, r = math.radians(random.uniform(*random.choice(spans))), random.uniform(long * 0.76, long * 0.95)
        size = random.uniform(0.12, 0.34)
        m.add(rock(size * 1.3, size, size, 1, 8), OLD, (r * math.sin(a), -0.03, r * math.cos(a)), (0, random.uniform(0, 360), 0))


def dial(m, x, z, marks, arc):
    """거울이 도는 만큼을 새긴 놋쇠 눈금. 빛을 받을 것이 있는 쪽에는 달이 박혀 있다."""
    n = 30
    for r, w in ((3.0, 0.05), (3.42, 0.03)):
        path = [math.radians(arc[0] + (arc[1] - arc[0]) * k / n) for k in range(n + 1)]
        points = [(x + q * math.sin(a), y, z + q * math.cos(a)) for y in (-0.02, 0.018) for q in (r - w, r + w) for a in path]
        s = n + 1
        faces = [(2 * s + k, 2 * s + k + 1, 3 * s + k + 1, 3 * s + k) for k in range(n)] + [(k, k + 1, 2 * s + k + 1, 2 * s + k) for k in range(n)] + [(s + k, s + k + 1, 3 * s + k + 1, 3 * s + k) for k in range(n)]
        m.add(solid(points, faces), BRASS, shade=1.1)
    for k in range(27):
        a = math.radians(arc[0] + (arc[1] - arc[0]) * k / 26)
        m.add(cube(0.035, 0.036, 0.20 if k % 2 else 0.34, 0), BRASS, (x + 3.21 * math.sin(a), -0.02, z + 3.21 * math.cos(a)), (0, math.degrees(a), 0))
    for angle in marks:
        a = math.radians(angle)
        spot = (x + 3.95 * math.sin(a), 0.0, z + 3.95 * math.cos(a))
        m.add(lathe([(0, -0.02), (0.42, -0.02), (0.42, 0.012), (0, 0.012)], 24, wear=0), TRIM, spot, shade=1.1)
        crescent(m, (spot[0], 0.012, spot[2]), 0.30, angle)


# 눈금의 각은 `Lamp`의 arc와 거울에서 받을 것까지의 각이다.
def basin(m):
    """첫 단. 문 앞에서 남쪽으로 펼쳐진다."""
    apron(m, 12.0)
    dial(m, 2.5, 8.0, (8.3, -56.1), (-66, 40))


def deck_near(m):
    apron(m, 12.4)
    dial(m, 0.0, 6.5, (19.1, 60.0), (-66, 64))


def ledge(m):
    """셋째 장면의 단. 연잎이 오가는 만큼이 눈금이다."""
    apron(m, 11.0)
    dial(m, 0.0, 8.0, (-32, 0, 32), (-72, 72))


def terrace(m):
    """골짜기 건너의 단. 북쪽으로 펼쳐진다."""
    fan(m, (120, 150, 180, 210, 240), 8.6, 0.5, lambda x, z: z < -0.4, 5)
    scree(m, 8.6, ((108, 135), (225, 252)), 9)


def deck_far(m):
    fan(m, (120, 150, 180, 210, 240), 7.2, 0.5, lambda x, z: z < -0.4, 5)
    # 문까지 이어지는 놋쇠 줄. 닳고 끊겼다.
    for side in (-1, 1):
        for a, b in split(-5.9, -1.2, 6, 0.16):
            m.add(cube(0.07, 0.035, b - a, 0), BRASS, (side * 1.5, -0.015, (a + b) / 2), shade=1.1)
    for k in range(4):
        crescent(m, (0, 0.008, -5.4 + 1.25 * k), 0.34, -90)
    scree(m, 7.2, ((108, 135), (225, 252)), 9)


def shelf(m):
    """벽에서 내민 동전 단. 폭 3.4, 깊이 3.2이고 벽은 +x 쪽이다."""
    for a, b in split(-1.7, 1.7, 3, 0.02):
        for s, e in split(-1.6, 1.6, 3, 0.02):
            m.add(worn(cube(b - a, 0.32, e - s, 0.05), 0.015, 4), TRIM if random.random() < 0.4 else OLD, ((a + b) / 2, -0.32 + random.uniform(-0.02, 0), (s + e) / 2), shade=random.uniform(0.85, 1.1))
    for k in range(4):
        w = 3.3 - 0.78 * k
        m.add(worn(cube(w, 0.62, 3.0 - 0.5 * k, 0.06), 0.03, 3), OLD if k % 2 else WET, (1.7 - w / 2, -0.94 - 0.62 * k, 0), shade=0.95 - 0.05 * k)


def stele(m):
    """달을 새긴 돌. 폭 1.8, 높이 4.8이고 -z를 본다. 빛이 여기에 닿는다."""
    for k in range(6):
        w = 1.86 - 0.05 * k + random.uniform(-0.03, 0.03)
        m.add(worn(cube(w, 0.69, 0.96 - 0.03 * k, 0.05), 0.025, 4), OLD, (random.uniform(-0.03, 0.03), 0.7 * k, 0), (0, random.uniform(-2, 2), 0), shade=random.uniform(0.9, 1.1))
    m.add(loft([[(-0.8, 4.2, -0.4), (0.8, 4.2, -0.4), (0.8, 4.2, 0.4), (-0.8, 4.2, 0.4)], [(-0.5, 4.85, -0.3), (0.62, 4.6, -0.3), (0.62, 4.6, 0.3), (-0.5, 4.85, 0.3)]]), TRIM, shade=1.05)
    m.add(lathe([(0, -0.02), (0.86, -0.02), (0.86, 0.05), (0.78, 0.09), (0.72, 0.03), (0, 0.03)], 32, wear=0), TRIM, (0, 3.0, -0.49), (-90, 0, 0), shade=1.2)
    crescent(m, (0.06, 3.0, -0.55), 0.6, 0, BRASS, -90)
    for side in (-1, 1):
        shaft(m, side * 0.84, -0.46, 0.0, 4.2, 0.10)
    for _ in range(9):
        size = random.uniform(0.16, 0.42)
        m.add(rock(size * 1.4, size, size, 1, 8), OLD, (random.uniform(-1.3, 1.3), -0.04, random.choice((-1, 1)) * random.uniform(0.6, 1.0)), (0, random.uniform(0, 360), 0))


def lily(m):
    """떠다니는 돌연잎. 네 귀가 둥근 5m의 판이고 원점은 윗면이다. 가장자리는 말려 오르고 밑에는 뿌리가 늘어진다."""
    n = 40
    edge = lambda k, r: (lambda a: (r * 2.5 * math.copysign(abs(math.cos(a)) ** 0.42, math.cos(a)), r * 2.5 * math.copysign(abs(math.sin(a)) ** 0.42, math.sin(a))))(math.tau * k / n)
    rings = [(0.05, -0.02), (0.45, -0.015), (0.85, -0.02), (0.96, 0.05), (1.03, 0.14), (1.05, 0.05), (1.0, -0.22), (0.86, -0.55), (0.5, -0.75), (0.05, -0.8)]
    m.add(loft([[(*(lambda q: (q[0], y + (0.03 * math.sin(k * 5.1) if r > 0.9 else 0), q[1]))(edge(k, r)),) for k in range(n)] for r, y in rings], 0.0), (0x6E7A74, 0x66726E), shade=1.0)
    for k in range(16):
        a, b = edge(k * n / 16, 0.16), edge(k * n / 16, 0.95)
        m.add(tube([(a[0], -0.02, a[1]), ((a[0] + b[0]) / 2, 0.0, (a[1] + b[1]) / 2), (b[0], 0.05, b[1])], [0.05, 0.035, 0.02], 6, 1), TRIM, shade=1.0)
    m.add(ring(2.0, 0.05, 0.02, 48), BRASS, shade=1.1)
    for k in range(9):
        a, r = math.tau * k / 9 + random.uniform(-0.2, 0.2), random.uniform(0.5, 1.8)
        x, z = r * math.cos(a), r * math.sin(a)
        long = random.uniform(1.4, 3.4)
        m.add(tube([(x, -0.6, z), (x * 1.1, -0.6 - long * 0.5, z * 1.1 + 0.2), (x * 0.9 + 0.2, -0.6 - long, z * 0.9)], [0.14, 0.08, 0.02], 6, 3), WET)


def isle(m):
    """물미끄럼 한가운데 남은 기둥 밑동. 폭 2이고 물이 양옆으로 갈라진다."""
    for k in range(4):
        w = (2.05, 1.7, 1.6, 1.5)[k]
        m.add(worn(cube(w, 0.62, w, 0.06), 0.04, 3), TRIM if k == 1 else OLD, (random.uniform(-0.05, 0.05), -0.5 + 0.63 * k, random.uniform(-0.05, 0.05)), (0, random.uniform(-6, 6), random.uniform(-2, 2)), shade=random.uniform(0.85, 1.05))
    for k in range(9):
        a, size = math.tau * k / 9, random.uniform(0.4, 0.8)
        m.add(rock(size * 1.2, size, size, 1, 8), WET, (1.15 * math.cos(a), random.uniform(-0.7, -0.3), 1.15 * math.sin(a)), (0, random.uniform(0, 360), 0))


def stone(m):
    """솟아오르는 다리의 돌. 윗면이 원점이고 폭 3.8, 두께 1, 길이 3.44다. 밑은 물에 깎인 바위다."""
    for l, r in split(-1.9, 1.9, 3, 0.03):
        for s, e in split(-1.72, 1.72, 2, 0.03):
            m.add(worn(cube(r - l, 0.34, e - s, 0.05), 0.015, 4), TRIM if random.random() < 0.4 else OLD, ((l + r) / 2, -0.34 + random.uniform(-0.02, 0), (s + e) / 2), shade=random.uniform(0.85, 1.1))
    m.add(worn(cube(3.5, 0.7, 3.1, 0.12), 0.06, 2.5), WET, (0, -1.0, 0))
    for _ in range(7):
        m.add(rock(random.uniform(0.8, 1.6), random.uniform(0.7, 1.5), random.uniform(0.8, 1.5), 2, 10), WET, (random.uniform(-1.0, 1.0), random.uniform(-2.0, -1.4), random.uniform(-0.8, 0.8)), (0, random.uniform(0, 360), 0))
    for side in (-1, 1):
        m.add(mould([(-1.9, -0.36), (1.9, -0.36)], [(0.0, 0.0), (0.0, 0.05), (-0.10, 0.04), (-0.18, -0.06), (-0.18, -0.2)]), TRIM, (0, 0, side * 1.68), (0, 0 if side > 0 else 180, 0))


# ---- 벽과 둑

def level_line(a, b, y):
    """돌림띠의 길. 그늘은 꼭짓점에만 구우므로 잘게 나눈다."""
    n = max(1, round(abs(b - a) / 1.1))
    return [(a + (b - a) * k / n, y) for k in range(n + 1)]


def masonry(m, x, y, thick, keep, wide=1.25, tall=0.55, colors=OLD, proud=0.05, edges=()):
    """앞뒤가 다 보이는 돌벽. edges는 문처럼 돌이 가지런히 끝나는 x다."""
    rows = max(1, round((y[1] - y[0]) / tall))
    tall = (y[1] - y[0]) / rows
    count = max(1, round((x[1] - x[0]) / wide))
    for j in range(rows):
        shift = (j % 2) * 0.5
        cuts = sorted({x[0], x[1], *(edges if 0 <= y[0] + j * tall < 6 else ())} | {x[0] + (x[1] - x[0]) * (k + shift) / count for k in range(count)})
        for a, b in zip(cuts, cuts[1:]):
            foot = y[0] + j * tall
            if b - a > 0.1 and keep((a + b) / 2, foot + tall / 2):
                m.add(cube(b - a - 0.02, tall - 0.014, thick + random.uniform(-0.01, proud), 0.022 if random.random() < 0.35 else 0), TRIM if random.random() < 0.08 else colors, ((a + b) / 2, foot, random.uniform(-0.012, 0.012)), shade=random.uniform(0.80, 1.08))


def shaft(m, x, z, low, high, r=0.17):
    m.add(lathe([(0, low), (r * 1.8, low), (r * 1.8, low + 0.28), (r * 1.2, low + 0.42), (r, low + 0.55), (r, high - 0.8), (r * 1.25, high - 0.72), (r, high - 0.64), (r * 1.2, high - 0.45), (r * 1.95, high - 0.16), (r * 1.95, high), (0, high)], 10, wear=0), TRIM, (x, 0, z), shade=1.08)


DOOR = (11.6, 16.4, 4.4)


def gate_wall(m):
    """문이 선 벽. 두께 1에 폭 28이고 어둠에서 올라와 꼭대기는 허물어졌다."""
    left, right, head = DOOR
    middle = (left + right) / 2
    crown = 7.5
    masonry(m, (0.0, 28.0), (-13.0, crown), 0.98, lambda x, y: not (left - 0.02 < x < right + 0.02 and 0 < y < head), edges=(left, right))
    m.add(cube(right - left + 0.6, 0.5, 1.1, 0.04), TRIM, (middle, head, 0))
    for turn in (0, 180):
        # 문 위의 뾰족한 홍예와 그 안에 새긴 달
        side = 1 if turn == 0 else -1
        if side > 0:
            for piece in stones(arch(2.4, head, head, 2.9, 7), 0.02, 0.62, 0.24, 0.02):
                m.add(piece, TRIM, (middle, 0, 0.42), shade=random.uniform(0.92, 1.12))
            m.add(mould(arch(2.4, head - 0.1, head, 2.9, 9), [(0.62, 0.2), (0.62, 0.42), (0.70, 0.50), (0.80, 0.42), (0.82, 0.2)]), TRIM, (middle, 0, 0.3), shade=1.1)
            crescent(m, (middle + 0.08, head + 1.25, 0.55), 0.62, 0, BRASS, 90)
            m.add(lathe([(0, -0.02), (0.92, -0.02), (0.92, 0.03), (0.86, 0.05), (0.82, 0.02), (0, 0.02)], 28, wear=0), TRIM, (middle, head + 1.25, 0.50), (90, 0, 0), shade=1.05)
            for x in (left - 0.28, right + 0.28):
                shaft(m, x, 0.56, 0.0, head + 0.05, 0.19)
                shaft(m, x - 0.42 if x < middle else x + 0.42, 0.50, 0.0, head + 0.05, 0.13)
        for x in (0.35, 5.55, 10.3, 17.7, 22.45, 27.65):
            if side < 0 and 9 < x < 19:
                continue
            for y0, y1, w, d in ((-13.0, -0.6, 1.1, 0.34), (-0.6, 4.6, 0.9, 0.26), (4.6, 7.2, 0.72, 0.18)):
                rows = max(1, round((y1 - y0) / 0.62))
                for k in range(rows):
                    tall = (y1 - y0) / rows
                    m.add(block(w * random.uniform(0.93, 1.0), tall - 0.014, d, 0.02), TRIM if k % 3 == 0 else OLD, (x, y0 + k * tall, side * 0.48), (0, turn, 0), shade=random.uniform(0.86, 1.1))
                m.add(loft([[(-w / 2, 0, 0), (w / 2, 0, 0), (w / 2, 0, d + 0.06), (-w / 2, 0, d + 0.06)], [(-w / 2, 0.42, 0), (w / 2, 0.42, 0), (w / 2, 0.06, d + 0.06), (-w / 2, 0.06, d + 0.06)]]), TRIM, (x, y1 - 0.02, side * 0.48), (0, turn, 0), shade=1.12)
        for y, spans in ((-1.75, ((0.0, 28.0),)), (6.45, ((0.0, left - (0.9 if side > 0 else 2.6)), (right + (0.9 if side > 0 else 2.6), 28.0)))):
            for a, b in spans:
                ends = level_line(a, b, y) if side > 0 else level_line(-b, -a, y)
                m.add(mould(ends, [(0.0, 0.4), (0.05, 0.62), (0.2, 0.68), (0.3, 0.6), (0.42, 0.4)]), TRIM, tilt=(0, turn, 0), shade=1.08)
    # 허물어진 꼭대기
    for a, b in split(0.0, 28.0, 17, 0.04):
        x = (a + b) / 2
        rise = 1.0 + 1.6 * max(0, noise.noise(Vector((x * 0.21, 4.2, 0)))) + 1.3 * math.exp(-((x - middle) / 3.2) ** 2)
        y = crown - 0.02
        while y < crown + rise - 0.2:
            tall = random.uniform(0.4, 0.62)
            m.add(worn(cube(b - a - random.uniform(0, 0.25), tall - 0.014, random.uniform(0.75, 0.98), 0.05), 0.03, 3), OLD, (x, y, random.uniform(-0.04, 0.04)), (0, random.uniform(-3, 3), random.uniform(-2.5, 2.5)), shade=random.uniform(0.85, 1.08))
            y += tall
    visage(m, middle, head)


def visage(m, middle, head):
    """북쪽에서 본 문은 외눈 거인의 벌린 입이다. 눈은 입 위 2.2m에 따로 끼운다."""
    g = lambda t: math.exp(-t * t)
    eye, half = head + 2.2, 2.4
    lip = lambda x, y: math.hypot(max(abs(x) - half, 0), max(y - head, 0)) if abs(x) > half or y > head else 0.0

    def deep(x, y):
        dome = math.sqrt(max(0.0, 1 - (x / 4.75) ** 2 - ((y - 4.6) / 6.6) ** 2))
        z = 1.25 * dome ** 0.8
        z -= 0.95 * math.exp(-((x / 1.75) ** 2 + ((y - eye) / 1.18) ** 2) ** 2)
        z += 0.62 * g((y - eye - 1.55 + 0.10 * x * x) / 0.42) * math.exp(-(x / 2.7) ** 4)
        z += 0.30 * g((y - eye + 1.28 - 0.05 * x * x) / 0.26) * math.exp(-(x / 1.9) ** 4)
        z += 0.45 * g((abs(x) - 3.0) / 0.75) * g((y - head - 0.6) / 0.9)
        d = lip(x, y)
        z += 0.42 * g((d - 0.34) / 0.26) - 0.35 * g((d - 0.95) / 0.22) * (1 if y < head + 0.4 else 0.3)
        # 입가에서 바닥까지 흘러내린 수염
        if y < head - 0.4:
            z += 0.20 * math.sin(x * 7.5 + 0.7 * math.sin(y * 1.3)) * g((abs(x) - 3.4) / 0.9) * min(1, (head - 0.4 - y) / 0.8)
        z += 0.07 * math.sin(y * 7 + x * x * 0.5) * g((y - eye - 2.4) / 0.5) * math.exp(-(x / 2.4) ** 4)
        z += 0.10 * noise.noise(Vector((x * 1.1, y * 1.1, 3))) + 0.03 * noise.noise(Vector((x * 4.5, y * 4.5, 1)))
        crack = 1.9 + 0.8 * noise.noise(Vector((y * 0.6, 1.7, 0))) + 0.15 * noise.noise(Vector((y * 3, 5, 0)))
        if y > eye + 0.6 or y < eye - 1.2:
            z -= 0.2 * g((x - crack) / 0.07)
        return max(z, 0.0)
    nx, ny = 76, 78
    points = [(x, y, deep(x, y)) for y in (-0.02 + 9.3 * j / ny for j in range(ny + 1)) for x in (-4.6 + 9.2 * i / nx for i in range(nx + 1))]
    s = nx + 1
    shut = lambda i, j: abs(points[j * s + i][0] + 0.06) < half - 0.03 and points[j * s + i][1] < head - 0.12
    faces = [(j * s + i, j * s + i + 1, (j + 1) * s + i + 1, (j + 1) * s + i) for j in range(ny) for i in range(nx) if not shut(i, j)]
    first = len(m.bm.faces)
    m.add(bent(points, faces), (0xC2C8BE,), (middle, 0, -0.48), (0, 180, 0))
    # 물때가 골에 고여 검고, 솟은 데는 씻겨 희다. 멀리서도 얼굴로 읽히게 하는 것은 모양보다 이 차이다.
    m.bm.faces.ensure_lookup_table()
    for f in m.bm.faces[first:]:
        for l in f.loops:
            x, y = middle - l.vert.co.x, l.vert.co.y
            around = sum(deep(x + r * math.cos(a), y + r * math.sin(a)) for r in (0.35, 0.8) for a in (math.tau * k / 6 for k in range(6))) / 12
            high = max(0.22, min(1.6, 1.0 + 2.4 * (deep(x, y) - around)))
            l[m.paint] = tuple(c * high for c in l[m.paint][:3]) + (1.0,)
    # 입의 안벽
    for x in (-half, half):
        m.add(cube(0.12, head, 1.5, 0.0), WET, (middle + x, 0, -0.6))
    m.add(cube(2 * half + 0.1, 0.14, 1.5, 0.0), WET, (middle, head - 0.02, -0.6))
    # 위턱에 남은 이
    for k in range(7):
        x = -1.95 + 0.65 * k
        tall = random.uniform(0.25, 0.5)
        if k not in (2, 5):
            m.add(loft([[(-0.24, 0, -0.16), (0.24, 0, -0.16), (0.24, 0, 0.16), (-0.24, 0, 0.16)], [(-0.10, -tall, -0.08), (0.10, -tall, -0.08), (0.10, -tall, 0.08), (-0.10, -tall, 0.08)]]), TRIM, (middle + x, head + 0.02, -1.15), shade=1.1)
    # 부러진 관
    for k in range(9):
        x = -3.2 + 0.8 * k
        y = eye + 2.25 - 0.06 * x * x
        z = -0.48 - deep(-x, y) - 0.02
        m.add(worn(cube(0.76, 0.5, 0.5, 0.05), 0.02, 4), TRIM, (middle + x, y - 0.2, z), (0, -x * 8, 0), shade=random.uniform(0.95, 1.15))
        m.add(lathe([(0, -0.14), (0.13, -0.05), (0.13, 0.05), (0, 0.14)], 8, wear=0), BRASS, (middle + x, y + 0.05, z - 0.27), (90, 0, 0), shade=1.2)
        if k not in (1, 6):
            tall = random.uniform(0.7, 1.1) + 0.7 * (k == 4)
            m.add(loft([[(q * w, h, t * w) for q, t in ((-1, -0.6), (1, -0.6), (0.7, 0.8), (-0.7, 0.8))] for h, w in ((0, 0.27), (tall * 0.5, 0.17), (tall, 0.03))]), TRIM, (middle + x, y + 0.28, z), shade=1.05)


def sluice(m):
    """둑. y 10에서 13.7까지, 두께 3.6이다. 어두운 물목 일곱에서 물이 넘친다."""
    masonry(m, (0.0, 28.0), (10.4, 13.7), 3.5, lambda x, y: True, 1.5, 0.6)
    for side in (-1, 1):
        turn = 0 if side > 0 else 180
        for k in range(7):
            x = 4.0 * k + 2.0
            for piece in stones(arc(0, 10.3, 1.25, 180, 0, 7), 0.0, 0.42, 0.18, 0.02):
                m.add(piece, TRIM, (x, 0, side * 1.7), (0, turn, 0), shade=random.uniform(0.9, 1.1))
            m.add(bent([(*p, 0.09) for p in arc(0, 10.3, 1.25, 180, 0, 10)], [range(11)[::-1]]), DARK, (x, 0, side * 1.7), (0, turn, 0))
        ends = level_line(0, 28, 13.1) if side > 0 else level_line(-28, 0, 13.1)
        m.add(mould(ends, [(0.0, 1.7), (0.06, 1.95), (0.22, 2.05), (0.36, 1.92), (0.6, 1.7)]), TRIM, tilt=(0, turn, 0), shade=1.08)
    # 물이 넘는 턱. 오래 닳아 한가운데가 패였다.
    for a, b in split(0.0, 28.0, 14, 0.03):
        m.add(worn(cube(b - a, 0.45, 3.9, 0.08), 0.04, 3), WET, ((a + b) / 2, 10.0, 0), shade=random.uniform(0.9, 1.15))


def stair(m):
    """문 밖의 디딤단. 폭 10, 높이 2, 깊이 2이고 원점은 밑의 가운데다."""
    masonry(m, (-5.0, 5.0), (0.0, 1.7), 1.9, lambda x, y: True, 1.1, 0.56, proud=0.03)
    for s, e in ((-1.0, -0.32), (-0.32, 0.36), (0.36, 1.0)):
        for a, b in split(-5.0, 5.0, 7, 0.02):
            m.add(worn(cube(b - a, 0.32, e - s - 0.02, 0.04), 0.012, 5), TRIM if random.random() < 0.4 else OLD, ((a + b) / 2, 1.68 + random.uniform(-0.02, 0.0), (s + e) / 2), shade=random.uniform(0.85, 1.1))


# ---- 외눈

def lid(m):
    """겹쳐 두드린 청동 비늘의 눈꺼풀. 원점을 축으로 위로 젖힌다. 가장자리에는 가시 같은 속눈썹이 섰다."""
    n, k = 18, 6
    points = [(r * 1.28 * math.cos(math.pi * i / n) * math.cos(a), r * math.sin(a), r * math.sin(math.pi * i / n) * math.cos(a)) for r in (0.69, 0.62) for a in (math.radians(-4 + 92 * j / k) for j in range(k + 1)) for i in range(n + 1)]
    s, t = n + 1, (n + 1) * (k + 1)
    faces = [(j * s + i + 1, j * s + i, (j + 1) * s + i, (j + 1) * s + i + 1) for j in range(k) for i in range(n)]
    faces += [(t + a, t + b, t + c, t + d) for d, c, b, a in faces] + [(i, i + 1, t + i + 1, t + i) for i in range(n)]
    m.add(solid(points, faces), PATINA, shade=0.8)
    # 비늘의 턱
    for j in range(1, 5):
        a = math.radians(-4 + 19 * j)
        m.add(tube([(0.70 * 1.28 * math.cos(math.pi * i / 10) * math.cos(a), 0.70 * math.sin(a), 0.70 * math.sin(math.pi * i / 10) * math.cos(a)) for i in range(11)], 0.022, 5, 1), BRASS, shade=1.1)
    m.add(tube([(0.91 * math.cos(math.pi * i / 12), -0.02, 0.71 * math.sin(math.pi * i / 12)) for i in range(13)], 0.05, 6, 1), GOLD, shade=1.2)
    for i in range(1, 10):
        a = math.pi * i / 10
        x, z, long = math.cos(a), math.sin(a), 0.16 + 0.12 * math.sin(a)
        m.add(tube([(0.90 * x, 0.0, 0.71 * z), ((0.90 + long * 0.6) * x, 0.05, (0.71 + long * 0.7) * z), ((0.90 + long) * x, 0.05 + long * 0.7, (0.71 + long) * z)], [0.030, 0.022, 0.003], 5, 2), IRON)


def iris(m):
    """납선으로 나눈 색유리의 눈동자. 게임이 빛깔을 곱하므로 밝고 어두운 차례만 칠한다."""
    n = 40
    rows = [(0.0, 0.60), (0.10, 0.593), (0.20, 0.565), (0.31, 0.515), (0.42, 0.42), (0.46, 0.38), (0.55, 0.20), (0.60, 0.0), (0.55, -0.2)]
    # 살은 바깥으로 갈수록 휘어, 멈춘 눈도 도는 듯이 보인다.
    points = [(1.25 * r * math.cos(math.tau * i / n + r * 1.3), r * math.sin(math.tau * i / n + r * 1.3), z) for r, z in rows for i in range(n)]
    faces = [(j * n + i, (j + 1) * n + i, (j + 1) * n + (i + 1) % n, j * n + (i + 1) % n) for j in range(len(rows) - 1) for i in range(n)]
    first = len(m.bm.faces)
    m.add(bent(points, faces), (0xFFFFFF,))
    m.bm.faces.ensure_lookup_table()
    for k, f in enumerate(m.bm.faces[first:]):
        c = f.calc_center_median()
        r, i = math.hypot(c.x / 1.25, c.y), k % n
        # 가운데는 밝게 타고, 꽃잎 같은 살이 번갈아 짙어지다가, 흰자와 만나는 테는 검다.
        tone = 1.25 if r < 0.12 else (1.0, 0.34, 0.68, 0.22)[i % 4] if r < 0.42 else 0.05 if r < 0.47 else 0.16
        cool = Vector((0.75, 1.0, 1.05)) if r < 0.12 else Vector((0.5, 0.9, 1.15))
        for l in f.loops:
            l[m.paint] = (*(cool * tone * random.uniform(0.85, 1.1)), 1)


def thorn(long, wide):
    """끝이 뾰족한 마름모 단면의 쇠가시"""
    return loft([[(-w, y, 0), (0, y, w * 0.9), (w, y, 0), (0, y, -w * 0.5)] for y, w in ((0, wide), (long * 0.35, wide * 1.15), (long, 0.004))])


def setting(m):
    """눈을 물린 청동 테와, 둘레로 뻗은 벼린 쇠가시. 원점은 눈동자고 +z를 본다."""
    n = 36
    almond = [(1.00 * math.cos(t), 0.74 * math.copysign(abs(math.sin(t)) ** 1.15, math.sin(t))) for t in (math.tau * k / n for k in range(n))][::-1]
    m.add(mould(almond, [(-0.06, 0.02), (-0.03, 0.20), (0.05, 0.26), (0.12, 0.17), (0.17, 0.22), (0.23, 0.10), (0.24, -0.20)], True), BRASS, shade=0.95)
    for k in range(16):
        t = math.tau * k / 16
        m.add(lathe([(0.05, 0.0), (0.045, 0.03), (0, 0.05)], 7, wear=0), GOLD, (1.14 * math.cos(t), 0.89 * math.sin(t), 0.19), (90, 0, 0), shade=1.25)
    # 눈꼬리를 문 발톱
    for side in (-1, 1):
        m.add(tube([(side * 1.28, 0.0, 0.0), (side * 1.18, 0.0, 0.34), (side * 0.95, 0.0, 0.42), (side * 0.78, 0.0, 0.32)], [0.10, 0.085, 0.06, 0.01], 7, 3), GOLD, shade=1.05)
    for k in range(20):
        t = math.tau * (k + 0.5) / 20
        x, y = math.cos(t), math.sin(t)
        long = (0.62, 0.34)[k % 2] * random.uniform(0.92, 1.08) * (1.25 if abs(y) > 0.75 else 1.0)
        m.add(thorn(long, 0.075 if k % 2 == 0 else 0.05), IRON if k % 2 else PATINA, (1.14 * x, 0.88 * y, -0.02), (0, 0, math.degrees(math.atan2(y, x)) - 90), shade=1.1)


def moon_glass(m):
    """등에 갇힌 달. 반지름 1이고 검은 바다와 구덩이가 비친다."""
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=4, radius=1)
    first = len(m.bm.faces)
    pits = [(Vector([random.uniform(-1, 1) for _ in range(3)]).normalized(), random.uniform(0.10, 0.30)) for _ in range(22)]
    m.add(bm, (0xFFFFFF,))
    m.bm.faces.ensure_lookup_table()
    for f in m.bm.faces[first:]:
        for l in f.loops:
            p = l.vert.co.normalized()
            tone = 1.0 - 0.75 * max(0, noise.noise(p * 1.7 + Vector((3, 1, 8))) * 1.6) + 0.12 * noise.noise(p * 7)
            for at, r in pits:
                d = (p - at).length / r
                tone *= 0.70 if d < 0.8 else 1.18 if d < 1.05 else 1.0
            tone = max(0.25, min(1.15, tone))
            l[m.paint] = (tone, tone * (0.97 + 0.03 * tone), tone * 0.98 + 0.04, 1)


# ---- 장미 다리의 꽃잎

def petal_rim(u, v):
    """0이 가운데, 1이 가장자리인 둥그스름한 네모"""
    return (abs(u) ** 4.2 + abs(v) ** 4.2) ** (1 / 4.2)


def petal_top(u, v):
    """(-1~1)의 자리를 꽃잎의 겉으로 옮긴다. 딛는 데는 평평하고, 규칙의 상자(7 x 5.2) 밖으로 나온 옆 자락만 말려 올라간다.

    모서리를 둥글리는 대신 배를 상자보다 부풀려 딛는 자리가 허공에 드러나지 않게 한다. 이웃에 닿는 x는 덜 부풀고, 끝이 다음 꽃잎의 밑동 위에 얹힌다."""
    far = max(abs(u), abs(v))
    k = far / petal_rim(u, v) if far else 1.0
    # 끝은 시든 꽃잎처럼 들쭉날쭉하다.
    a = math.atan2(v, u)
    k *= 1 + (0.014 * math.sin(5 * a + 1.0) + 0.012 * math.sin(13 * a) + 0.007 * math.sin(29 * a + 2.0)) * far ** 12
    # 끝은 가운데가 살짝 팬 두 갈래다.
    x = 3.5 * (1.02 + 0.045 * max(0.0, u) ** 8 * math.sin(math.pi * min(1.0, abs(v) * 1.15)) ** 2) * u * k
    z = 2.6 * (1.24 + 0.07 * u - 0.10 * u ** 4) * v * k
    curl = max(0.0, abs(z) - 2.62) / 0.7
    droop = (0.07 if u > 0 else 0.15) * abs(u) ** 14 * (1 - min(1.0, curl))
    return x, 0.35 - droop + 0.42 * min(curl, 1.2) ** 1.6 * (1 + 0.25 * math.sin(9 * u + v)), z


def petal(m):
    """달리는 사람의 무게로 피는 커다란 장미 꽃잎. 크기는 7 x 5.2고 윗면은 y=0.35다. 밑에는 받침과 가시 돋친 줄기가 달렸다."""
    nx, nz = 28, 20
    # 말리는 가장자리에 촘촘히 나눈다.
    near = lambda t: math.copysign(1 - (1 - abs(t)) ** 1.8, t)
    grid = [(near(-1 + 2 * i / nx), near(-1 + 2 * j / nz)) for j in range(nz + 1) for i in range(nx + 1)]
    s, low = nx + 1, (nx + 1) * (nz + 1)
    top = [petal_top(u, v) for u, v in grid]
    under = [(x * 0.985, y - 0.035 - 0.60 * max(0, 1 - max(u * u, v * v)) ** 1.3, z * 0.985) for (x, y, z), (u, v) in zip(top, grid)]
    quads = [(j * s + i, (j + 1) * s + i, (j + 1) * s + i + 1, j * s + i + 1) for j in range(nz) for i in range(nx)]
    rim = [i for i in range(s)] + [j * s + nx for j in range(1, nz + 1)] + [nz * s + i for i in range(nx - 1, -1, -1)] + [j * s for j in range(nz - 1, 0, -1)]
    first = len(m.bm.faces)
    m.add(bent(top + under, quads + [tuple(low + i for i in q[::-1]) for q in quads] + [(a, b, low + b, low + a) for a, b in zip(rim, rim[1:] + rim[:1])]), (0xFFFFFF,))
    m.bm.faces.ensure_lookup_table()
    base, tip = linear(0x1C0A10), linear(0x5C2432)
    for f in m.bm.faces[first:]:
        for l in f.loops:
            x, y, z = l.vert.co
            u, v = x / 3.5, z / 2.6
            # 밑동은 검붉고 끝으로 갈수록 바래며, 부챗살 같은 결이 흐른다.
            far = min(1, math.hypot((u + 1) * 0.5, v * 0.55))
            grain = 0.80 + 0.34 * math.sin(math.atan2(v, u + 1.35) * 46 + 3 * noise.noise(Vector((x, z, 2)))) + 0.25 * noise.noise(Vector((x * 0.8, z * 0.8, 5)))
            edge = petal_rim(u / 1.03, v / (1.24 + 0.07 * u - 0.10 * u ** 4))
            # 말린 자락은 빛에 바래고, 맨 끝만 가늘게 탔다.
            burnt = 0.35 if edge > 0.985 else 1.0 + 0.7 * min(1.0, max(0.0, abs(z) - 2.55) / 0.5)
            l[m.paint] = (*(base.lerp(tip, far ** 1.3) * max(0.3, grain) * burnt), 1)
    # 옆으로 비어져 나온 아래 겹의 꽃잎
    for side in (-1, 1):
        for x, wide, long, hang in ((-1.9, 1.75, 1.75, 0.95), (1.5, 2.0, 1.45, 0.7)):
            rows, n = 6, 16
            points = [(x + wide * math.cos(math.pi * i / n) * (j / rows) ** 0.6, 0.05 - hang * (j / rows) ** 2.5 * math.sin(math.pi * i / n) + 0.07 * math.sin(i * 1.9 + x) * (j / rows) ** 3, side * (1.75 + long * math.sin(math.pi * i / n) * (j / rows) ** 0.8)) for j in range(rows + 1) for i in range(n + 1)]
            faces = [(j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i) for j in range(rows) for i in range(n)]
            first = len(m.bm.faces)
            # 위와 밑에서 모두 보인다.
            for flip in (1, -1):
                m.add(bent([(p[0], p[1] + 0.02 * flip, p[2]) for p in points], [f[::flip * side] for f in faces]), (0xFFFFFF,))
            m.bm.faces.ensure_lookup_table()
            for f in m.bm.faces[first:]:
                for l in f.loops:
                    far = min(1, (abs(l.vert.co.z) - 1.6) / long)
                    l[m.paint] = (*(base.lerp(tip, max(0, far)) * (0.8 + 0.25 * math.sin(l.vert.co.x * 9 + l.vert.co.z * 3)) * (0.5 if far > 0.93 else 0.9)), 1)
    # 꽃받침
    for k in range(5):
        m.add(leaf(2.0, 0.8, 0.5, 0.3, 4), (0x2E4030, 0x364A36), (0, -0.52, 0), (18, 72 * k + 10, 0))
    m.add(lathe([(0, -1.05), (0.28, -0.95), (0.42, -0.6), (0.30, -0.35), (0, -0.3)], 10, wear=0.02), (0x35462F,))
    stem = [(0, -0.9, 0), (0.3, -2.3, 0.15), (-0.1, -4.2, 0.35), (0.35, -6.4, 0.0), (0.1, -8.2, 0.1)]
    m.add(tube(stem, [0.20, 0.17, 0.15, 0.12, 0.02], 8, 4), (0x2C3B2A, 0x34402C))
    for k in range(9):
        y = -1.5 - 0.62 * k
        a = k * 2.4
        m.add(tube([(0.1 * math.cos(a) + 0.12, y, 0.1 * math.sin(a) + 0.15), (0.42 * math.cos(a) + 0.12, y + 0.02, 0.42 * math.sin(a) + 0.15), (0.60 * math.cos(a) + 0.12, y - 0.12, 0.60 * math.sin(a) + 0.15)], [0.07, 0.035, 0.003], 5, 2), (0x4A2A22,))


def petal_vein(m):
    """꽃잎의 잎맥. 발판의 빛깔로 타오른다. 딛는 면에서 2cm까지만 솟는다."""
    def line(points, wide):
        # 꽃잎의 둥근 격자는 대각선에서 꺾이므로, 평평한 윗면에 바로 그린다.
        way = [Vector((3.5 * u, 0.35 - 0.07 * max(0.0, u) ** 14, 2.8 * v)) for u, v in curve2(points)]
        rows = []
        for i, p in enumerate(way):
            t = i / (len(way) - 1)
            along = way[min(i + 1, len(way) - 1)] - way[max(i - 1, 0)]
            side = Vector((-along.z, 0, along.x)).normalized() * wide * min(1.0, 3.0 * t) * (1 - 0.8 * t)
            rows += [p - side - Vector((0, 0.01, 0)), p + Vector((0, 0.02, 0)), p + side - Vector((0, 0.01, 0))]
        m.add(bent(rows, [(3 * i + k, 3 * i + k + 1, 3 * i + k + 4, 3 * i + k + 3) for i in range(len(way) - 1) for k in range(2)]), (0xFFFFFF, 0xE8E8E8))
    # 한 점에 모이면 조개껍데기로 보인다. 밑동에서 저마다 다른 데서 가늘게 돋아 벌어지고, 가운데 줄기가 가장 길고 굵다.
    for k, start, end, wide in ((-4, -0.28, 0.50, 0.022), (-3, -0.56, 0.72, 0.028), (-2, -0.36, 0.60, 0.022), (-1, -0.68, 0.84, 0.034), (0, -0.84, 0.92, 0.056), (1, -0.48, 0.70, 0.026), (2, -0.64, 0.82, 0.032), (3, -0.24, 0.56, 0.022), (4, -0.46, 0.64, 0.026)):
        us = [start + (end - 0.25 - start) * i / 7 for i in range(8)]
        fan = [(u, k * (0.055 + 0.135 * ((u + 0.84) / 1.76) ** 0.8) + 0.016 * math.sin(k * 2.1 + 4 * u)) for u in us]
        line(fan, wide)
        for fork in (-1, 1):
            line([fan[-2], (end - 0.12 - 0.04 * fork, fan[-1][1] * 1.04 + fork * 0.022), (end - 0.05 * fork, fan[-1][1] * 1.08 + fork * 0.065)], 0.016)


def curve2(points):
    return [(p.x, p.y) for p in curve([(u, v, 0) for u, v in points], 4)]


def jet_basin(m):
    """무도회장의 샘. 바닥에 묻은 청동 테와 물이 솟는 쇠살. 바닥에서 12cm까지만 솟는다."""
    m.add(ring(2.0, 0.24, 0.11, 40), OLD)
    m.add(ring(1.72, 0.07, 0.12, 40), BRASS, shade=1.1)
    m.add(ring(0.55, 0.06, 0.07, 24), BRASS)
    for k in range(12):
        m.add(tube([(0.5, 0.035, 0), (1.1, 0.045, 0.10), (1.72, 0.035, 0)], [0.045, 0.06, 0.04], 5, 2), IRON, tilt=(0, 30 * k, 0))
        m.add(lathe([(0.07, 0.08), (0.05, 0.12), (0, 0.13)], 7, wear=0), GOLD, (2.0 * math.cos(math.radians(30 * k)), 0, 2.0 * math.sin(math.radians(30 * k))), shade=1.2)


# ---- 등과 거울

def lantern(m):
    """달을 가둔 돌등. 원점은 밑이고 유리의 가운데는 y 3.9다."""
    for k, (w, h) in enumerate(((1.2, 0.22), (1.0, 0.2))):
        m.add(worn(cube(w, h, w, 0.04), 0.012, 5), TRIM, (0, 0.22 * k, 0))
    m.add(lathe([(0.36, 0.42), (0.36, 0.52), (0.26, 0.66), (0.24, 0.8), (0.24, 2.35), (0.3, 2.42), (0.24, 2.5), (0.28, 2.62), (0.46, 2.86), (0.5, 3.0), (0, 3.0)], 10, wear=0.006), OLD)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        m.add(lathe([(0, 0.42), (0.13, 0.42), (0.13, 0.55), (0.08, 0.66), (0.075, 2.4), (0.12, 2.5), (0.15, 2.8), (0, 2.8)], 7, wear=0), TRIM, (0.27 * math.cos(a), 0, 0.27 * math.sin(a)), shade=1.1)
    # 달을 받친 쇠 초승달과 살
    for turn in (0, 60, 120):
        path = [(0.62 * math.cos(math.radians(a)), 3.9 + 0.62 * math.sin(math.radians(a)), 0) for a in range(-90, 271, 24)]
        m.add(tube(path, [0.035] * len(path), 6, 1), IRON, tilt=(0, turn, 0))
    m.add(tube([(0, 3.0, 0), (0, 3.3, 0)], [0.10, 0.07], 8, 1), IRON)
    m.add(tube([(0.72 * math.cos(math.radians(a)), 3.9 + 0.72 * math.sin(math.radians(a)), 0) for a in range(-200, 21, 20)], [0.02, 0.05, 0.08, 0.10, 0.11, 0.12, 0.12, 0.12, 0.11, 0.10, 0.08, 0.02], 7, 1), BRASS, tilt=(0, 60, 0), shade=1.15)
    m.add(lathe([(0, 4.5), (0.22, 4.52), (0.05, 4.78), (0.09, 4.86), (0, 5.05)], 8, wear=0), IRON)


def base(m):
    """거울의 받침. 가로세로 1.1이다."""
    m.add(worn(cube(1.1, 0.16, 1.1, 0.04), 0.01, 5), TRIM)
    m.add(lathe([(0, 0.16), (0.52, 0.16), (0.52, 0.24), (0.40, 0.30), (0.36, 0.30), (0, 0.30)], 24, wear=0), OLD, shade=1.05)
    m.add(ring(0.44, 0.03, 0.30, 32, 0.26), BRASS, shade=1.2)


def mirror(m):
    """돌아가는 거울의 틀. 원점은 바닥이고 유리는 +z를 본다. 양옆의 손잡이는 붉은 가죽을 감아 눈에 띈다."""
    oval = lambda r, n=36: [((0.66 * r) * math.cos(math.tau * k / n), 1.32 + 0.92 * r * math.sin(math.tau * k / n)) for k in range(n)][::-1]
    m.add(mould(oval(1.0), [(-0.02, -0.06), (-0.02, 0.07), (0.05, 0.12), (0.11, 0.07), (0.15, 0.10), (0.19, 0.02), (0.15, -0.09), (-0.02, -0.06)], True), BRASS, shade=1.15)
    for k in range(12):
        a = math.tau * k / 12
        m.add(lathe([(0, 0), (0.05, 0.0), (0.035, 0.04), (0, 0.05)], 8, wear=0), GOLD, (0.76 * math.cos(a), 1.32 + 1.02 * math.sin(a), 0.09), (90, 0, 0), shade=1.3)
    m.add(tube([(0, 0.28, 0), (0, 0.46, 0)], [0.16, 0.12], 10, 1), BRASS)
    crescent(m, (0, 2.62, 0.0), 0.28, 0, GOLD, 90)
    for side in (-1, 1):
        m.add(tube([(side * 0.72, 1.42, 0), (side * 0.95, 1.22, -0.03), (side * 1.12, 1.05, 0), (side * 1.42, 1.02, 0.0)], [0.075, 0.06, 0.055, 0.05], 8, 3), BRASS, shade=1.05)
        m.add(tube([(side * 1.08, 1.05, 0), (side * 1.42, 1.02, 0)], [0.085, 0.085], 10, 1), (0x9A2A22, 0x8A241E), shade=1.2)
        for x in (1.06, 1.18, 1.30, 1.43):
            m.add(lathe([(0.07, -0.02), (0.10, 0), (0.07, 0.02)], 10, wear=0), BRASS, (side * x, 1.04, 0), (0, 0, 90), shade=1.2)
        m.add(lathe([(0, 0), (0.09, 0.03), (0.09, 0.09), (0, 0.14)], 10, wear=0), GOLD, (side * 1.45, 1.02, 0), (0, 0, -90 * side), shade=1.3)


def glass(m):
    """거울의 유리. 가장자리의 은이 벗겨져 검고, 한쪽 구석에서 금이 뻗는다."""
    n = 48
    rows = ((0.99, 0.0), (0.93, 0.012), (0.8, 0.035), (0.6, 0.05), (0.4, 0.06), (0.2, 0.063))
    points = [((0.66 * r) * math.cos(math.tau * k / n), 1.32 + 0.92 * r * math.sin(math.tau * k / n), z) for r, z in rows for k in range(n)] + [(0, 1.32, 0.064)]
    faces = [(j * n + k, j * n + (k + 1) % n, (j + 1) * n + (k + 1) % n, (j + 1) * n + k) for j in range(len(rows) - 1) for k in range(n)] + [((len(rows) - 1) * n + k, (len(rows) - 1) * n + (k + 1) % n, len(rows) * n) for k in range(n)]
    first = len(m.bm.faces)
    m.add(bent(points, faces), (0xFFFFFF,))
    m.bm.faces.ensure_lookup_table()
    for f in m.bm.faces[first:]:
        for l in f.loops:
            x, y = l.vert.co.x / 0.66, (l.vert.co.y - 1.32) / 0.92
            r = math.hypot(x, y)
            rust = noise.noise(Vector((x * 2.6, y * 2.6, 4))) * 0.35 + noise.noise(Vector((x * 7, y * 7, 9))) * 0.2
            tone = max(0.08, min(1.0, 1.25 - 1.15 * max(0, r + rust - 0.42) / 0.5))
            # 비스듬한 빛의 결
            tone *= 0.80 + 0.28 * max(0, math.sin((x * 0.7 + y) * 5.0)) ** 2
            l[m.paint] = (tone * 0.92, tone * 0.97, tone, 1)
    crack = [(-0.60, -0.30), (-0.38, -0.22), (-0.22, -0.40), (0.02, -0.28), (0.16, -0.46)]
    for path in (crack, [(-0.38, -0.22), (-0.30, 0.04), (-0.40, 0.22)], [(-0.22, -0.40), (-0.26, -0.62)], [(0.02, -0.28), (0.14, -0.10)]):
        m.add(tube([(0.66 * x, 1.32 + 0.92 * y, 0.055 - 0.035 * (x * x + y * y)) for x, y in path], [0.008, 0.002], 4, 1), (0x202830,))


def icicles(m):
    """언 빛 위에서 얼어붙은 폭포. 물기둥이 줄지어 매달려 가운데에 뾰족한 문을 남긴다. 원점은 얼음의 윗면이고 문의 폭은 3.6, 높이는 4.3이다."""
    ice = (0x9CC8DA, 0x86B8CE, 0xB6DAE6)
    door = lambda x: 2.0 + math.sqrt(max(3.0 ** 2 - (abs(x) + 1.05) ** 2, 0)) * 0.87 if abs(x) < 1.95 else -1.4 - 1.2 * random.random()
    for depth, count, thick in ((0.0, 27, 0.21), (-0.42, 21, 0.24), (0.38, 19, 0.17)):
        for k in range(count):
            x = -3.1 + 6.2 * (k + random.uniform(0.2, 0.8)) / count
            low = door(x) + random.uniform(-0.12, 0.35)
            high = 6.3 - 0.5 * (abs(x) / 3.1) ** 2 * 3 + random.uniform(-0.5, 0.9)
            z = depth + random.uniform(-0.1, 0.1)
            rows = [(high + 0.5, 0.02), (high, thick * 0.6), (low + (high - low) * 0.66, thick * random.uniform(0.9, 1.25)), (low + (high - low) * 0.33, thick * random.uniform(0.7, 1.05)), (low + 0.35, thick * 0.55), (low - random.uniform(0.0, 0.5), 0.012)]
            m.add(loft([[(x + w * math.cos(math.tau * s / 7), y, z + w * math.sin(math.tau * s / 7)) for s in range(7)] for y, w in rows]), ice, shade=random.uniform(0.8, 1.12))
    # 발치에 튀어 얼어붙은 덩이
    for side in (-1, 1):
        for k in range(7):
            size = random.uniform(0.3, 0.6)
            m.add(rock(size, size * 0.9, size, 1, 9), ice, (side * random.uniform(2.0, 2.9), random.uniform(-0.5, -0.1), random.uniform(-0.7, 0.7)), (0, random.uniform(0, 360), 0))


OPEN = {"wall": False, "deep": 0.9}
BUILD = [
    ("FallBasin", basin, OPEN), ("FallTerrace", terrace, OPEN), ("FallDeck", deck_near, OPEN), ("FallLanding", deck_far, OPEN), ("FallLedge", ledge, OPEN), ("FallShelf", shelf, OPEN), ("FallStele", stele, OPEN), ("FallStone", stone, OPEN), ("FallGateWall", gate_wall, OPEN), ("FallSluice", sluice, OPEN), ("FallStair", stair, OPEN),
    ("FallLily", lily, OPEN), ("FallIsle", isle, OPEN), ("FallLid", lid, {"wall": False, "deep": 0.3}), ("FallIris", iris, {"glow": True, "smooth": 180}),
    ("FallLantern", lantern, {"wall": False, "deep": 0.4}), ("FallMirrorBase", base, {"wall": False, "deep": 0.4}), ("FallMirror", mirror, {"wall": False, "deep": 0.2}), ("FallGlass", glass, {"glow": True, "smooth": 180}),
    ("EyeSetting", setting, {"wall": False, "deep": 0.3}), ("LampMoon", moon_glass, {"glow": True, "smooth": 180}), ("RosePetal", petal, {"wall": False, "deep": 0.4, "smooth": 32}), ("RosePetalVein", petal_vein, {"glow": True}), ("JetBasin", jet_basin, {"wall": False, "deep": 0.2}),
    ("FallIcicles", icicles, {"wall": False, "deep": 0.5}),
]

if __name__ == "__main__":
    export(BUILD)
