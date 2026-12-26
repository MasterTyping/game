"""무너진 신자석의 솟은 바닥과 하늘길의 표지. 물결처럼 밀려 올라간 판석, 갈래마다 매달린 촛불 고리와 덧문, 바람개비와 종을 매단 쇠틀을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/meadow.py -- \\
    game/assets/dressing/meadow.glb [미리보기.png] [만들 모형 이름 ...]

- MeadowDown은 방의 물결 바닥 한 토막이고 원점은 토막 가운데의 y 0이다. 높이는 sim/src/garden/meadow.rs의 SWELL, WAVES와 같아야 한다.
- FlightRing과 FlightShutter의 원점은 고리의 가운데이고 +z를 본다. 덧문은 왼쪽 한 짝이다. FlightYoke와 FlightRope의 원점은 매단 장치의 자리다. FlightRib은 방을 가로지른 홍예다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from well import *

SWELL, YAW = 47.0, math.radians(13)
WAVES = ((0.0, -0.1), (11.5, 4.8), (23.0, 0.9), (34.0, 6.0), (40.5, 5.2))
EARTH = (0x4A463C, 0x544E42, 0x424238)
STRAW = (0x6E6846, 0x5C5C40, 0x7A6E4C)
RUST = (0x4A4440, 0x5A4A3E, 0x3E4148)
MIDDLE = -11.0


def wave(s):
    n = max([k for k, w in enumerate(WAVES) if w[0] <= s], default=0)
    if n + 1 == len(WAVES):
        return WAVES[n][1]
    (a, low), (b, high) = WAVES[n], WAVES[n + 1]
    t = max(0.0, (s - a) / (b - a))
    return low + (high - low) * (0.5 - 0.5 * math.cos(t * math.pi))


def across(x, z):
    """물마루를 가로질러 잰 자리와, 마루를 따라 잰 자리"""
    return (x - SWELL) * math.cos(YAW) - (z - MIDDLE) * math.sin(YAW), (x - SWELL) * math.sin(YAW) + (z - MIDDLE) * math.cos(YAW)


def swell(x, z):
    return max(0.0, wave(across(x, z)[0]))


def paving(m, west, east, center, high, edge=False):
    """바닥과 그 위에 남은 판석. high는 (x, z)의 높이이고, 마루 가까이에서는 돌 사이가 더 벌어진다."""
    north, south, step = -34.0, 12.0, 1.0
    nx, nz = round((east - west) / step), round((south - north) / step)
    points = []
    for j in range(nz + 1):
        for i in range(nx + 1):
            x, z = west + (east - west) * i / nx, north + (south - north) * j / nz
            sink = 0.05 + 0.05 * abs(noise.noise(Vector((x * 0.6, z * 0.6, 2.0))))
            points.append((x - center, high(x, z) - sink, z - MIDDLE))
    faces = [(a, a + nx + 1, a + nx + 2, a + 1) for j in range(nz) for i in range(nx) for a in [j * (nx + 1) + i]]
    patches(m, points, faces, lambda x, y, z: (round(x / 5), round(z / 4), 1), EARTH, lambda k: 0.9)
    # 물마루와 나란한 줄로 깐 판석
    wide, deep = 1.9, 1.35
    turn = math.degrees(YAW)
    for r in range(-24, 50):
        t = r * deep
        for c in range(-10, 40):
            s = (c + 0.5 * (r % 2)) * wide
            x = SWELL + s * math.cos(YAW) + t * math.sin(YAW)
            z = MIDDLE - s * math.sin(YAW) + t * math.cos(YAW)
            if not (west <= x < east and north + 0.9 < z < south - 0.9):
                continue
            lift = high(x, z)
            bend = abs(high(x + 1, z) + high(x - 1, z) - 2 * lift)
            gone = noise.noise(Vector((x * 0.13, z * 0.13, 7.0)))
            if gone > 0.24 or random.random() < 0.05 + 1.2 * bend:
                continue
            slope = math.degrees(math.atan2(high(x + 0.7 * math.cos(YAW), z - 0.7 * math.sin(YAW)) - high(x - 0.7 * math.cos(YAW), z + 0.7 * math.sin(YAW)), 1.4))
            w, d = wide * random.uniform(0.9, 0.975), deep * random.uniform(0.9, 0.97)
            sunk = random.uniform(-0.035, 0.0)
            stone = cube(w, 0.16, d, 0.03)
            # 기운 다음에 물마루 쪽으로 돌린다. tilt는 x, y, z 차례라 따로 기울인다.
            stone.transform(Matrix.Rotation(math.radians(slope + random.uniform(-1, 1)), 4, "Z") @ Matrix.Translation((0, -0.16, 0)))
            m.add(stone, TRIM if random.random() < 0.18 else OLD, (x - center, lift + sunk, z - MIDDLE), (0, turn + random.uniform(-1.5, 1.5), 0), shade=random.uniform(0.72, 1.06))
    # 틈마다 자란 마른 풀
    for _ in range(round((east - west) * 9)):
        x, z = random.uniform(west, east), random.uniform(north + 1, south - 1)
        if noise.noise(Vector((x * 0.13, z * 0.13, 7.0))) < 0.12 and random.random() < 0.7:
            continue
        points, faces = [], []
        for k in range(5):
            a, long = random.uniform(0, math.tau), random.uniform(0.2, 0.5)
            foot = Vector((random.uniform(-0.15, 0.15), 0, random.uniform(-0.15, 0.15)))
            side = Vector((math.cos(a), 0, math.sin(a))) * 0.035
            n = len(points)
            tip = foot + Vector((math.sin(a) * long * 0.4, long, -math.cos(a) * long * 0.4))
            points += [foot - side, foot + side, tip, foot + side, foot - side, tip]
            faces += [(n, n + 1, n + 2), (n + 3, n + 4, n + 5)]
        m.add(bent([tuple(p) for p in points], faces), STRAW, (x - center, high(x, z) - 0.06, z - MIDDLE), shade=random.uniform(0.8, 1.2))


def down(west, east):
    return lambda m: paving(m, west, east, (west + east) / 2, swell)


def shelf(m):
    """물결 끝의 평평한 단. 동쪽은 도랑으로 뜯겨 나갔다."""
    paving(m, 101.0, 120.0, 110.0, lambda x, z: 5.2)
    for j in range(9):
        y = 5.0 - j * 0.85
        for a, b in split(-23.0, 23.0, 26, 0.03):
            out = random.uniform(-0.5, 0.12) - j * 0.05
            m.add(rock(1.4, 0.95, b - a + 0.1, 2, 10, 0.1, 0.0) if random.random() < 0.5 else cube(1.4, 0.84, b - a, 0.05), OLD, (9.4 + out, y - 0.9, (a + b) / 2), (0, random.uniform(-4, 4), 0), shade=random.uniform(0.7, 1.0) * (1 - j * 0.05))
    for _ in range(14):
        z, long = random.uniform(-22, 22), random.uniform(1.0, 3.0)
        root(m, [(9.4, 4.9, z), (10.1, 4.6, z), (10.3, 4.4 - long * 0.5, z + random.uniform(-0.3, 0.3)), (10.2, 4.4 - long, z + random.uniform(-0.6, 0.6))], random.uniform(0.06, 0.14), 5)


RING = 4.6
CANDLES = 15


def links(m, foot, high, link=0.62):
    """한 고리 건너 돌려 끼운 굵은 사슬"""
    count = round((high - foot[1]) / (link * 0.72))
    for k in range(count):
        m.add(hollow_link(link), RUST, (foot[0], foot[1] + link * 0.72 * (k + 0.5), foot[2]), (0, 90 * (k % 2), 0))


def hollow_link(link):
    loop = [(0.5 * link * 0.55 * math.cos(a), 0.5 * link * math.sin(a), 0) for a in (math.tau * k / 8 for k in range(9))]
    return tube(loop, [0.05] * 9, 5, 1)


def ring(m):
    """사슬에 매달린 쇠고리. 안쪽으로 비행하는 사람이 지난다. 초의 자리는 game/src/garden/flight.rs와 같다."""
    for r, z, thick in ((RING, -0.16, 0.10), (RING, 0.16, 0.10), (RING + 0.42, 0.0, 0.07)):
        m.add(tube([(r * math.cos(math.tau * k / 40), r * math.sin(math.tau * k / 40), z) for k in range(41)], [thick] * 41, 6, 1), RUST, shade=1.1)
    for k in range(40):
        a = math.tau * k / 40
        spin = math.degrees(a)
        m.add(cube(0.46, 0.05, 0.38, 0.0), RUST, tuple(Vector((math.cos(a), math.sin(a), 0)) * (RING + 0.2)), (0, 0, spin), shade=0.9)
        if k % 5 == 2:
            # 바깥으로 뻗은 창끝
            m.add(lathe([(0, 0), (0.07, 0.0), (0.05, 0.25), (0.14, 0.42), (0, 1.0)], 6, wear=0), RUST, tuple(Vector((math.cos(a), math.sin(a), 0)) * (RING + 0.4)), (0, 0, spin - 90))
    for k in range(CANDLES):
        a = math.tau * (k + 0.5) / CANDLES
        x, y = RING * math.cos(a), RING * math.sin(a)
        m.add(lathe([(0, -0.02), (0.2, 0.04), (0.24, 0.12), (0.2, 0.12), (0, 0.08)], 8, wear=0), GOLD, (x, y + 0.06, 0))
        m.add(lathe([(0, 0.0), (0.10, 0.0), (0.095, 0.42), (0.06, 0.46), (0, 0.45)], 8, wear=0.006), WAX, (x, y + 0.12, 0), shade=random.uniform(0.7, 0.95))
    for side in (-1, 1):
        links(m, (side * (RING + 0.45) * math.cos(math.radians(52)), (RING + 0.45) * math.sin(math.radians(52)), 0), 17.0)


def shutter(m):
    """고리의 왼쪽 반을 막는 쇠 덧문. 비스듬한 살이 겹쳐 있다."""
    r = RING - 0.22
    path = [(-r * math.sin(math.pi * k / 16), r * math.cos(math.pi * k / 16), 0) for k in range(17)]
    m.add(tube(path, [0.08] * 17, 6, 1), RUST)
    m.add(cube(0.14, 2 * r, 0.14, 0.02), RUST, (-0.09, -r, 0))
    for k in range(17):
        y = -r + 2 * r * (k + 0.5) / 17
        wide = math.sqrt(max(0.0, r * r - y * y)) - 0.1
        if wide > 0.3:
            m.add(cube(wide, 0.06, 0.52, 0.0), RUST, (-wide / 2 - 0.08, y, 0), (38, 0, 0), shade=random.uniform(0.75, 1.15))
    for x in (-1.5, -3.0):
        tall = math.sqrt(r * r - x * x)
        m.add(cube(0.12, 2 * tall, 0.10, 0.0), RUST, (x, -tall, 0.2), shade=1.15)


def yoke(m):
    """바람개비나 종을 매단 쇠틀"""
    m.add(lathe([(0, -1.95), (1.35, -1.95), (1.42, -1.88), (1.35, -1.8), (0, -1.8)], 20, wear=0.01), RUST)
    m.add(lathe([(0, -2.7), (0.1, -2.6), (0.35, -2.2), (0.9, -1.95), (0, -1.95)], 12, wear=0.01), RUST, shade=0.8)
    for side in (-1, 1):
        m.add(cube(0.14, 4.6, 0.14, 0.02), RUST, (side * 1.5, -1.95, 0))
        m.add(tube([(side * 1.5, 1.6, 0), (side * 1.2, 2.3, 0), (side * 0.4, 2.62, 0), (0, 2.65, 0)], [0.07] * 4, 6, 3), RUST)
        m.add(cube(0.5, 0.12, 0.12, 0.0), RUST, (side * 1.35, -1.9, 0))
    links(m, (0, 2.6, 0), 16.0)


def rib(torn):
    """신자석을 가로지르는 지붕의 홍예. x가 방의 남북이고 원점은 z -11, y 20이다. torn은 꼭대기가 내려앉아 두 팔만 남았다."""
    # 고리를 도는 사람의 등 뒤에 뜬 눈보다도 높아야 화면을 가리지 않는다.
    wide, spring, rise, count = 21.6, 6.0, 11.0, 41
    curve = lambda s: Vector((wide * s, spring + rise * (1 - abs(s) ** 1.7), 0))

    def make(m):
        # 겹친 두 줄의 홍예돌: 안쪽은 좁고 바깥쪽은 넓다.
        for low, high, deep in ((0.0, 0.75, 1.0), (0.72, 1.9, 1.9)):
            for k in range(count):
                s, e = -1 + 2 * k / count, -1 + 2 * (k + 1) / count
                middle = (s + e) / 2
                if torn and -0.17 + 0.05 * (deep < 1.5) < middle < 0.30 - 0.06 * (deep < 1.5):
                    continue
                a, b = curve(s), curve(e)
                out = lambda t: (curve(min(1, t + 0.01)) - curve(max(-1, t - 0.01))).cross(Vector((0, 0, -1))).normalized()
                gap = (b - a).normalized() * 0.02
                sag = random.uniform(-0.05, 0.05)
                corners = [a + gap + out(s) * (low + sag), b - gap + out(e) * (low + sag), b - gap + out(e) * (high + sag), a + gap + out(s) * (high + sag)]
                points = [(p.x, p.y, w) for w in (-deep / 2, deep / 2) for p in corners]
                stone = solid(points, [(3, 2, 1, 0), (4, 5, 6, 7)] + [(j, (j + 1) % 4, 4 + (j + 1) % 4, 4 + j) for j in range(4)], 0.05, 1)
                m.add(worn(stone, 0.05, 1.7), TRIM if deep < 1.5 else OLD, shade=random.uniform(0.74, 1.06))
        # 어깨 위에 남은 벽. 벽에서 멀수록 낮게 뜯겼다.
        for side in (-1, 1):
            for j in range(13):
                y = 7.4 + j * 0.8
                for n in range(9):
                    x = 22.6 - n * 1.25 - 0.6 * (j % 2)
                    above = spring + rise * (1 - min(1.0, x / wide) ** 1.7) + 1.6
                    edge = 18.0 - n * 1.3 + 2.2 * noise.noise(Vector((x * 0.5 * side, j * 0.3, 3.0 + torn)))
                    if above - 0.4 < y < edge:
                        m.add(worn(cube(1.23, 0.78, 1.3 + random.uniform(-0.05, 0.1), 0.03), 0.03, 2.0), OLD, (side * x, y, 0), shade=random.uniform(0.62, 0.95))
            # 벽의 받침돌에서 솟은 세 겹의 짧은 기둥
            for z, r in ((0, 0.62), (-0.75, 0.3), (0.75, 0.3)):
                m.add(lathe([(0, 7.6), (r * 0.35, 7.7), (r * 1.1, 8.5), (r * 1.6, 9.1), (r * 1.6, 9.4), (r, 9.7), (r * 0.96, 10.2), (r * 1.3, 10.4), (r * 1.15, 10.6), (r * 1.9, 11.3), (r * 1.9, 11.7), (0, 11.7)], 10, wear=0.02), TRIM, (side * 22.4, -5.6, z), shade=0.95)
        # 뜯긴 끝과 이음매에서 늘어진 마른 덩굴
        for _ in range(9):
            s = random.choice((random.uniform(-0.75, -0.2), random.uniform(0.32, 0.8)))
            top, long = curve(s), random.uniform(1.5, 4.5)
            z = random.uniform(-0.5, 0.5)
            root(m, [(top.x, top.y + 0.6, z), (top.x + 0.1, top.y - 0.1, z), (top.x + random.uniform(-0.3, 0.3), top.y - long * 0.5, z), (top.x + random.uniform(-0.5, 0.5), top.y - long, z)], random.uniform(0.04, 0.09), 5)
    return make


def rope(m):
    """종을 치던 밧줄. 손잡이에는 털실을 감았다. 원점은 종의 자리다."""
    m.add(tube([(0, 15.0, 0), (0.12, 8.0, 0.05), (-0.08, 3.0, 0), (0.0, -2.2, 0.04)], [0.055] * 4, 7, 6), (0x8A7650,))
    for k in range(6):
        y = -0.9 + k * 0.24
        m.add(lathe([(0, y), (0.10, y), (0.15, y + 0.08), (0.15, y + 0.16), (0.10, y + 0.24), (0, y + 0.24)], 9, wear=0.01), (0x7A2620,) if k % 2 else (0xA89A78,), shade=1.0)
    m.add(lathe([(0, -2.75), (0.13, -2.7), (0.2, -2.45), (0.12, -2.2), (0, -2.15)], 8, wear=0.01), (0x8A7650,), shade=0.8)


FLOOR = {"wall": False, "deep": 0.4}
BUILD = [
    ("MeadowDownW", down(41.0, 71.0), FLOOR), ("MeadowDownE", down(71.0, 101.0), FLOOR), ("MeadowShelf", shelf, OPEN),
    ("FlightRing", ring, {"wall": False, "deep": 0.3}), ("FlightShutter", shutter, {"wall": False, "deep": 0.3}), ("FlightYoke", yoke, {"wall": False, "deep": 0.3}),
    ("FlightRib", rib(False), OPEN), ("FlightRibTorn", rib(True), OPEN), ("FlightRope", rope, {"wall": False, "deep": 0.3}),
]

if __name__ == "__main__":
    export(BUILD)
