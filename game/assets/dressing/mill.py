"""속이 드러난 바람 풍차. 위로 갈수록 좁아지는 탑의 잘린 옆벽과 둥근 뒷벽, 단과 칸막이, 도는 굴대와 큰 바퀴, 창밖을 지나는 날개, 원뿔 지붕의 서까래.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/mill.py -- \\
    game/assets/dressing/mill.glb [미리보기.png] [만들 모형 이름 ...]

- 뒷벽과 바닥과 지붕의 원점은 탑의 가운데(x 24)에서 사람이 지나는 단의 북쪽 끝(z -6)이다. MillBack의 높이는 제 층의 밑에서 잰다.
- 옆벽의 원점은 안쪽 면의 밑이고 바깥은 -x다. 동쪽은 게임이 뒤집는다.
- 단과 칸막이의 원점은 윗면의 가운데와 밑면의 가운데다. 게임이 길이에 맞춰 늘인다. 깊이는 12다.
- 굴대와 바퀴와 날개의 원점은 도는 축이다. 날개는 +x로 뻗는다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from well import *

WOOD = (0x5A4634, 0x4E3C2E, 0x64503C, 0x463830)
PALE = (0x8A7A62, 0x7C6C56, 0x968468)
RUST = (0x4A4440, 0x5A4A3E, 0x3E4148)
BRASS = (0x8A6E3A, 0x7A6034)
FAR = (0x6C7078, 0x666A72, 0x73767C, 0x6A6C70)
SAILCLOTH = (0x9A9280, 0x8A8272, 0xA69C88)
HIGH = 47.0
STOREY = 17.0


def reach(y):
    """높이 y에서 탑의 안쪽 반폭과 뒤로 물러난 깊이. 밟는 자리는 x 0~48이라 꼭대기에서 24보다 좁아지지 않는다."""
    k = min(y / HIGH, 1.1)
    return 31.5 - 6.6 * k, 12.5 - 3.5 * k


def round_at(y, a, by=0.0):
    w, d = reach(y)
    return Vector(((w + by) * math.cos(a), 0, -(d + by) * math.sin(a)))


def facing(y, a):
    """벽의 그 자리에서 안쪽을 보게 돌리는 각도."""
    w, d = reach(y)
    way = Vector((-w * math.sin(a), 0, -d * math.cos(a)))
    return math.degrees(math.atan2(-way.z, way.x)) + 180


# 층마다의 창: 가운데 x, 폭의 절반, 밑, 홍예가 서는 높이. 층의 밑에서 잰다. 넓은 것은 무너져 날개가 내다보인다.
OPENINGS = (
    ((-19, 0.8, 5.0, 9.0), (-8, 0.8, 5.0, 9.0), (12, 0.8, 7.0, 11.0), (21, 0.8, 5.0, 9.0)),
    ((-17, 1.6, 3.5, 11.0), (-5.0, 1.9, 2.5, 11.0), (12.0, 6.4, 2.0, 5.6)),
    ((-16, 1.7, 2.5, 10.0), (-8, 1.9, 2.0, 11.0), (0, 2.0, 2.0, 11.5), (8, 1.9, 2.0, 11.0), (16, 1.7, 2.5, 10.0)),
)


def back(n):
    def make(m):
        random.seed(70 + n)
        base = n * STOREY
        holes = OPENINGS[n]
        crown = lambda x, h: h[3] + math.sqrt(max((h[1] * 1.7) ** 2 - (abs(x - h[0]) + h[1] * 0.7) ** 2, 0.0))
        def gone(x, y):
            for h in holes:
                ragged = 1.3 * noise.noise(Vector((x * 0.5, y * 0.5, n * 7.0))) if h[1] > 3 else 0.0
                if abs(x - h[0]) < h[1] + 0.35 + ragged and h[2] - max(ragged, 0) < y < crown(h[0] + (x - h[0]) * h[1] / (h[1] + 0.35), h) + 0.3 + ragged:
                    return True
            return False
        tall, rows = 0.68, round(STOREY / 0.68)
        for j in range(rows):
            y = j * tall
            w, d = reach(base + y)
            count = 50
            for k in range(count):
                # 옆벽에 가려지는 양 끝은 성기게 끝난다.
                a = math.pi * (k + 0.5 * (j % 2) + 0.25) / count
                p = round_at(base + y, a)
                if gone(p.x, y + tall / 2):
                    continue
                long = (round_at(base + y, a + math.pi / count) - round_at(base + y, a)).length + 0.12
                belt = j == rows - 1
                m.add(cube(long, tall + 0.05, 0.9, 0.03 if belt else 0), TRIM if belt else FAR, (p.x, y, p.z - (0.0 if not belt else -0.12) + random.uniform(-0.05, 0.05)), (0, facing(base + y, a), 0), shade=random.uniform(0.84, 1.02) * (1.1 if belt else 1.0))
        # 창틀. 무너진 창에는 부러진 살이 남았다.
        for h in holes:
            x0, half, low, spring = h
            def on(x, y):
                w, d = reach(base + y)
                return Vector((x, y, -d * math.sqrt(max(1 - (x / w) ** 2, 0.0)) + 0.5))
            path = [(x0 - half, low)] + [(x0 - half, low + (spring - low) * k / 4) for k in range(1, 5)] + [(x0 + half * k / 5, crown(x0 + half * k / 5, h)) for k in range(-4, 5)] + [(x0 + half, low + (spring - low) * k / 4) for k in range(4, -1, -1)]
            for i, ((ax, ay), (bx, by)) in enumerate(zip(path, path[1:])):
                if half > 3 and random.random() < 0.3:
                    continue
                a, b = on(ax, ay), on(bx, by)
                way = b - a
                turn = Vector((1, 0, 0)).rotation_difference(way.normalized()).to_matrix().to_4x4()
                stone = cube(way.length + 0.04, 0.42, 1.0, 0.04)
                stone.transform(Matrix.Translation(a.lerp(b, 0.5)) @ turn @ Matrix.Translation((0, -0.1, 0)))
                m.add(stone, TRIM, shade=random.uniform(0.92, 1.12))
            sill = on(x0, low)
            m.add(cube(2 * half + 0.9, 0.36, 1.3, 0.05), TRIM, (x0, low - 0.34, sill.z), shade=1.0)
            bars = max(1, round(half * 1.1))
            for k in range(-bars + 1, bars):
                x = x0 + half * k / bars
                top = crown(x, h) if half < 3 else low + random.uniform(1.0, 5.0)
                p = on(x, low)
                m.add(cube(0.16, top - low, 0.2, 0.02), TRIM, (x, low, p.z - 0.2), shade=0.9)
        # 층의 이음매를 받치는 까치발
        for k in range(1, 12):
            a = math.pi * k / 12
            p = round_at(base + STOREY - 2.4, a, -0.5)
            if not gone(p.x, STOREY - 2.0):
                m.add(corbelled(), TRIM, (p.x, STOREY - 2.4, p.z), (0, facing(base, a), 0), shade=0.95)
    return make


def corbelled():
    points = [(x, y, z) for x in (-0.35, 0.35) for y, z in ((0, -0.6), (0, 0.05), (0.7, 0.5), (1.3, 0.95), (1.7, 0.95), (1.7, -0.6))]
    return solid(points, [(0, 1, 2, 3, 4, 5), (6, 7, 8, 9, 10, 11)] + [(k, (k + 1) % 6, 6 + (k + 1) % 6, 6 + k) for k in range(6)], 0.03, 1)


def flank(low, high):
    """잘린 옆벽. 앞면은 다듬지 않은 속돌이, 안쪽 면은 다듬은 돌이 드러난다. 바깥은 기울어 내려가며 버팀벽을 이룬다."""
    outer = lambda y: 1.4 + 13.0 * max(1 - y / HIGH, 0.0) ** 1.4
    def make(m):
        random.seed(40 + int(low))
        y, j = low, 0
        while y < high - 0.1:
            tall = min(random.uniform(0.62, 0.86), high - y)
            wide = outer(y) + (0.35 if j % 7 == 0 else 0)
            # 안쪽 면의 긴 돌
            for a, b in split(-6.0, 6.05, 6 + j % 2, 0.03):
                m.add(cube(0.7, tall - 0.04, b - a, 0), OLD, (-0.36 + random.uniform(-0.03, 0.0), y - low, (a + b) / 2), shade=random.uniform(0.62, 1.0))
            # 앞의 잘린 면
            x = -0.62
            while x > -wide + 0.3:
                long = min(random.uniform(0.7, 1.5), wide + x)
                mid = x - long / 2
                edge = x - long < -wide + 0.4
                sunk = 0.0 if edge or x > -0.7 else random.uniform(0.0, 0.42)
                m.add(worn(cube(long - 0.04, tall - 0.03, 1.1, 0.06), 0.03, 3), TRIM if edge else OLD, (mid, y - low, 5.45 - sunk), (0, random.uniform(-3, 3), random.uniform(-1.5, 1.5)), shade=random.uniform(0.55, 0.95) + (0.12 if edge else 0))
                x -= long
            m.add(cube(max(wide - 0.8, 0.4), tall, 0.5, 0), OLD, (-wide / 2 - 0.2, y - low, 4.6), shade=0.42)
            y += tall
            j += 1
        # 바깥의 버팀벽
        for q in range(3):
            y0, y1 = low + (high - low) * q / 3, low + (high - low) * (q + 0.72) / 3
            if y1 < HIGH:
                m.add(worn(cube(1.1, y1 - y0, 1.6, 0.08), 0.03, 3), TRIM, (-outer(y0) - 0.25, y0 - low, 5.0), (0, 0, -8), shade=0.85)
        # 앞면을 타고 내린 마른 덩굴과, 벽에 박힌 쇠띠
        for _ in range(3):
            x, top = -random.uniform(1.0, outer(low) * 0.8), random.uniform(0.6, 1.0) * (high - low)
            root(m, [(x, top, 6.1), (x + 0.3, top * 0.7, 6.2), (x - 0.3, top * 0.45, 6.15), (x + 0.2, top * 0.2, 6.2)], 0.08, 5)
        for q in range(2):
            y = (high - low) * (0.3 + 0.45 * q) + 2.0
            for turn in (45, -45):
                m.add(cube(0.16, 1.7, 0.12, 0.02), RUST, (-1.7, y, 6.12), (0, 0, turn), shade=1.3)
    return make


def deck(seed):
    """단 한 토막. 길이 3, 깊이 12, 두께 0.7. 화면 쪽에는 굵은 들보가 밝게 드러나 밟을 끝이 읽힌다."""
    def make(m):
        random.seed(seed)
        x = -1.5
        while x < 1.45:
            wide = min(random.uniform(0.26, 0.4), 1.5 - x)
            m.add(cube(wide - 0.02, 0.12, 12.0 + (over := random.choice((0.02, 0.1, 0.22, 0.4))), 0.012), WOOD, (x + wide / 2, -0.12 + random.uniform(-0.015, 0.0), over / 2), (0, random.uniform(-0.2, 0.2), 0), shade=random.uniform(0.85, 1.35))
            x += wide
        m.add(cube(3.0, 0.06, 11.7, 0), WOOD, (0, -0.17, 0), shade=0.5)
        for z in (-5.6, -2.0, 2.0):
            m.add(cube(3.0, 0.4, 0.34, 0.03), WOOD, (0, -0.52, z), shade=0.75)
        # 앞의 들보는 켜지 않은 통나무다. 토막마다 휘지만 두 끝은 맞물린다.
        bow = random.uniform(-0.09, 0.09) * 0.45
        m.add(tube([(-1.52, -0.36, 5.86), (-0.6, -0.38 + bow, 5.9 + bow), (0.5, -0.36 - bow, 5.88), (1.52, -0.36, 5.86)], [0.25, 0.28, 0.24, 0.25], 9, 4), WOOD, shade=1.3)
        # 밑을 받친 통나무의 마구리가 들쭉날쭉 나와 있다.
        for x in (-0.75, 0.75):
            end, r = 6.1 + random.uniform(0.0, 0.45), random.uniform(0.15, 0.2)
            m.add(tube([(x, -0.62, -5.7), (x + 0.05, -0.66, 0), (x, -0.68, end)], [r, r, r * 0.95], 8, 3), WOOD, shade=1.05)
            m.add(cube(0.12, 0.6, 0.62, 0.02), RUST, (x + 0.5, -0.66, 5.88), (0, 0, random.uniform(-6, 6)), shade=1.2)
    return make


def beam_deck(m):
    """돌 까치발에 얹은 단의 끝. 단의 어느 끝에나 붙인다. +x가 허공이다."""
    m.add(worn(cube(0.34, 0.72, 12.1, 0.05), 0.015, 3), PALE, (-0.12, -0.72, 0), shade=0.9)
    for z in (-3.4, 0.4, 4.8):
        m.add(cube(0.5, 0.12, 0.3, 0.01), RUST, (-0.12, -0.02, z), shade=1.2)


def pier(m):
    """칸막이 벽 한 토막. 폭 1, 높이 2, 깊이 12의 돌벽이고 화면 쪽 끝은 다듬은 돌이다."""
    for j in range(4):
        for a, b in split(-6.0, 5.4, 6 + j % 2, 0.03):
            m.add(cube(0.98, 0.48, b - a, 0.03), OLD, (random.uniform(-0.015, 0.015), j * 0.5, (a + b) / 2), shade=random.uniform(0.62, 0.98))
        # 무너진 끝이라 앞으로 나온 길이가 저마다 다르다.
        out = (0.05, 0.42, 0.16, 0.6)[j]
        deep = 0.7 + out
        m.add(worn(cube(1.0 + 0.3 * out, 0.485, deep, 0.09), 0.05, 3), TRIM if j % 2 else OLD, (0, j * 0.5, 6.0 + out - deep / 2), shade=random.uniform(0.92, 1.1))


def bin_(m):
    """나무 받침에 눕힌 큰 곡식통 넷. 길이 15.4, 높이 4.1, 깊이 12를 채우고 원점은 밑의 가운데다."""
    long, r = 15.4 / 4, 2.0
    for n in range(4):
        x, turn = (n - 1.5) * long, random.uniform(-9, 9)
        spot = lambda a, z, out: (x + out * math.cos(a) * 0.95, 2.06 + out * math.sin(a), z)
        bulge = lambda z: r - 0.16 * (z / 6.0) ** 2
        for k in range(22):
            a0, a1 = math.tau * k / 22, math.tau * (k + 0.95) / 22
            points = [spot(a, z, out) for z in (-6.0, 0.0, 6.0) for a, out in ((a0, bulge(z)), (a1, bulge(z)), (a1, bulge(z) - 0.16), (a0, bulge(z) - 0.16))]
            faces = [(0, 1, 2, 3), (8, 9, 10, 11)] + [(q * 4 + i, q * 4 + (i + 1) % 4, q * 4 + 4 + (i + 1) % 4, q * 4 + 4 + i) for q in range(2) for i in range(4)]
            m.add(solid(points, faces), WOOD, shade=random.uniform(0.95, 1.45))
        for z in (-5.2, -2.0, 2.0, 4.6, 5.8):
            hoop = [spot(math.tau * k / 22, z, bulge(z) + 0.03) for k in range(23)]
            m.add(tube(hoop, [0.075] * 23, 4, 1), RUST, shade=1.4)
        # 앞의 마구리: 널을 세워 막고 빗장을 가로질렀다. 밑의 마개로 곡식을 던다.
        for a, b in split(-1.78, 1.78, 8, 0.03):
            tall = math.sqrt(max(1.8 ** 2 - max(abs(a), abs(b)) ** 2 * 0.96, 0.04))
            m.add(cube(b - a, 2 * tall, 0.12, 0.015), WOOD, (x + (a + b) / 2, 2.06 - tall, 5.62), shade=random.uniform(0.8, 1.4))
        m.add(cube(3.3, 0.34, 0.16, 0.03), PALE, (x, 1.9, 5.74), (0, 0, turn), shade=0.9)
        m.add(lathe([(0, 0), (0.24, 0), (0.2, 0.4), (0.12, 0.45), (0, 0.45)], 8, wear=0), RUST, (x, 0.95, 5.7), (90, 0, 0), shade=1.6)
        m.add(cube(long * 0.9, 3.6, 0.1, 0), DARK, (x, 0.3, -5.6), shade=0.8)
    # 통 사이를 메운 굄목과 밑의 통나무
    for x in [(n - 2) * long for n in range(5)]:
        side = 0.22 if abs(x) > 7 else 0.0
        for y, flip in ((0.0, 0), (4.1, 180)):
            shape = [(-0.95, 0), (0.95, 0), (0.2, 0.85), (-0.2, 0.85)]
            points = [(px * (0.5 if side else 1.0), py, z) for z in (-6.0, 6.0) for px, py in shape]
            m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)], 0.03, 1), PALE, (x - math.copysign(side * 2, x), y, 0), (0, 0, flip), shade=0.75)
    for z in (-4.5, 0.5, 5.2):
        m.add(tube([(-7.7, 0.12, z), (0, 0.08, z), (7.7, 0.12, z)], [0.2, 0.22, 0.2], 8, 3), WOOD, shade=1.0)


def ground(m):
    """탑의 바닥. 방사형으로 깐 판석이고 뒤로 반쯤 둥글다."""
    w, d = reach(0)
    m.add(solid([(x, y, z) for y in (-1.0, -0.12) for x, z in [(w, 12.0)] + [(w * math.cos(math.pi * k / 24), -d * math.sin(math.pi * k / 24)) for k in range(25)] + [(-w, 12.0)]], [tuple(range(27)), tuple(range(27, 54))] + [(k, (k + 1) % 27, 27 + (k + 1) % 27, 27 + k) for k in range(27)]), STONE, shade=0.6)
    z, row = -d, 0
    while z < 12.0:
        deep = random.uniform(0.95, 1.35)
        x = -w + (0.8 if row % 2 else 0)
        while x < w:
            long = random.uniform(1.2, 2.2)
            mx, mz = x + long / 2, z + deep / 2
            if (mz > 0 or (abs(mx) + long / 2) ** 2 / w ** 2 + min(mz - deep / 2, 0) ** 2 / d ** 2 < 1) and abs(mx) + long / 2 < w and random.random() > 0.02:
                m.add(cube(long - 0.05, 0.2, min(deep, 12.0 - z) - 0.05, 0.02 if mz > 0 else 0), TRIM if random.random() < 0.18 else OLD, (mx, -0.2 + random.uniform(-0.02, 0), mz), (0, random.uniform(-0.6, 0.6), 0), shade=random.uniform(0.72, 1.06))
            x += long
        z += deep
        row += 1
    # 화면 쪽의 잘린 끝. 밑으로 돌 더미가 이어진다.
    for j in range(5):
        for a, b in split(-w - 0.25 * j, w + 0.25 * j, 34, 0.03):
            m.add(worn(cube(b - a, 0.8, 0.9, 0.06), 0.03, 3), TRIM if j == 0 else OLD, ((a + b) / 2, -0.22 - 0.82 * (j + 1) + 0.2, 11.7 + random.uniform(-0.1, 0.1) + 0.1 * j), shade=random.uniform(0.6, 0.95))


def stones_pair(m):
    """굴대가 돌리는 맷돌 한 쌍과 나무 테"""
    m.add(lathe([(0, 0), (3.0, 0), (3.1, 0.1), (3.1, 0.8), (3.0, 0.9), (0, 0.9)], 24, wear=0.012), OLD, shade=0.8)
    m.add(lathe([(0, 0.96), (2.5, 0.96), (2.6, 1.05), (2.6, 1.6), (2.4, 1.72), (0.7, 1.76), (0.6, 1.6), (0, 1.6)], 24, wear=0.012), TRIM, shade=0.95)
    for k in range(12):
        a = math.tau * k / 12
        m.add(cube(1.5, 0.05, 0.12, 0), DARK, (1.6 * math.cos(a), 1.72, 1.6 * math.sin(a)), (0, -math.degrees(a) + 25, 0), shade=2)
    m.add(lathe([(2.72, 0.9), (2.86, 0.9), (2.86, 1.5), (2.72, 1.5), (2.72, 0.9)], 24, wear=0.004), WOOD)
    for k in range(4):
        a = math.pi / 2 * k + 0.4
        m.add(cube(0.34, 3.4, 0.34, 0.03), WOOD, (2.9 * math.cos(a), 0, 2.9 * math.sin(a)))
    m.add(cube(6.2, 0.36, 0.4, 0.03), PALE, (0, 3.3, 1.2)); m.add(cube(6.2, 0.36, 0.4, 0.03), PALE, (0, 3.3, -1.2))
    m.add(lathe([(0.3, 1.8), (0.36, 2.2), (1.3, 3.1), (1.36, 3.2), (1.2, 3.2), (0.25, 2.2)], 4, turn=45, wear=0), WOOD, shade=1.1)


def shaft(m):
    """곧게 선 굴대 한 토막. 높이 12, 여덟 모로 깎은 통나무에 쇠테를 둘렀다."""
    m.add(worn(lathe([(0, 0), (0.62, 0), (0.62, 12.0), (0, 12.0)], 8, wear=0), 0.02), WOOD, shade=1.1)
    for y in (0.6, 3.4, 6.2, 9.0, 11.4):
        m.add(lathe([(0, y - 0.14), (0.7, y - 0.14), (0.7, y + 0.14), (0, y + 0.14)], 16, wear=0.004), RUST, shade=1.3)
        for k in range(4):
            a = math.tau * k / 4 + y
            m.add(cube(0.2, 0.2, 0.2, 0.03), RUST, (0.74 * math.cos(a), y - 0.1, 0.74 * math.sin(a)), (0, -math.degrees(a), 0), shade=1.7)


def spur(m):
    """굴대에 누운 큰 바퀴. 반지름 5.2이고 나무 이를 박았다."""
    for r0, r1, y0, y1, colors in ((4.35, 4.95, -0.24, 0.24, WOOD), (4.3, 4.36, -0.3, 0.3, RUST)):
        points = [(r * math.cos(math.tau * k / 40), y, r * math.sin(math.tau * k / 40)) for k in range(40) for r, y in ((r0, y0), (r1, y0), (r1, y1), (r0, y1))]
        faces = [(k * 4 + i, k * 4 + (i + 1) % 4, (k + 1) % 40 * 4 + (i + 1) % 4, (k + 1) % 40 * 4 + i) for k in range(40) for i in range(4)]
        m.add(solid(points, faces), colors, shade=1.1)
    for k in range(48):
        a = math.tau * k / 48
        m.add(cube(0.5, 0.34, 0.26, 0.03), PALE, (5.12 * math.cos(a), -0.17, 5.12 * math.sin(a)), (0, -math.degrees(a), 0), shade=random.uniform(0.85, 1.15))
    for k in range(4):
        a = math.pi / 4 * k
        for off in (-0.62, 0.62):
            m.add(cube(8.8, 0.26, 0.3, 0.03), WOOD, (off * math.sin(a), -0.13 + 0.05 * k, off * math.cos(a)), (0, math.degrees(a), 0), shade=1.2)
    m.add(lathe([(0, -0.5), (1.1, -0.5), (1.2, -0.4), (1.2, 0.4), (1.1, 0.5), (0, 0.5)], 12, wear=0.01), RUST, shade=1.1)


def brake(m):
    """바람굴대에 선 큰 톱니바퀴. 반지름 6.4이고 +z를 본다."""
    n = 44
    for r0, r1, z0, z1, colors in ((5.2, 6.0, -0.3, 0.3, WOOD), (5.12, 5.22, -0.36, 0.36, RUST), (6.0, 6.08, -0.36, 0.36, RUST)):
        points = [(r * math.cos(math.tau * k / n), r * math.sin(math.tau * k / n), z) for k in range(n) for r, z in ((r0, z0), (r1, z0), (r1, z1), (r0, z1))]
        faces = [(k * 4 + i, k * 4 + (i + 1) % 4, (k + 1) % n * 4 + (i + 1) % 4, (k + 1) % n * 4 + i) for k in range(n) for i in range(4)]
        m.add(solid(points, faces), colors, shade=1.1)
    for k in range(56):
        a = math.tau * k / 56
        m.add(cube(0.42, 0.28, 0.7, 0.03), PALE, (5.6 * math.cos(a) - 0.14 * -math.sin(a), 5.6 * math.sin(a) - 0.14 * math.cos(a), 0.6), (0, 0, math.degrees(a)), shade=random.uniform(0.85, 1.15))
    for k in range(4):
        for off in (-0.7, 0.7):
            a = math.pi / 4 * k
            m.add(cube(10.6, 0.36, 0.3, 0.03), WOOD, (-off * math.sin(a) + 0.18 * math.sin(a), off * math.cos(a) - 0.18 * math.cos(a), 0.03 * k), (0, 0, math.degrees(a)), shade=1.2)
    m.add(lathe([(0, -0.9), (1.25, -0.9), (1.35, -0.8), (1.35, 0.8), (1.25, 0.9), (0, 0.9)], 10, wear=0.01), RUST, (0, 0, 0), (90, 0, 0), shade=1.1)


def sail(m):
    """날개 한 장. 길이 21, 폭 5의 창살에 찢긴 돛천이 걸렸다."""
    m.add(tube([(0, 0, 0), (10.5, 0, 0), (21.0, 0, 0)], [0.42, 0.3, 0.14], 4, 2), WOOD, shade=1.0)
    for y in (0.7, 2.2, 3.7):
        m.add(cube(17.5, 0.12, 0.14, 0), WOOD, (12.0, y, 0.0), shade=0.95)
    for k in range(17):
        x = 3.4 + 1.08 * k
        m.add(cube(0.13, 4.6, 0.13, 0), WOOD, (x, -0.7, 0.05), shade=random.uniform(0.85, 1.1))
    # 살 사이마다 남은 돛천
    for k in range(16):
        for j, (low, high) in enumerate(((0.05, 0.75), (0.75, 2.25), (2.25, 3.75))):
            if noise.noise(Vector((k * 0.42, j * 0.9, 3.0))) > 0.16 or random.random() < 0.1:
                continue
            x0, x1 = 3.46 + 1.08 * k, 4.42 + 1.08 * k
            sag, tear = random.uniform(0.06, 0.2), random.uniform(0, 0.5) if random.random() < 0.3 else 0
            points = [(x0, low + tear, -0.06), (x1, low, -0.06), (x1, high, -0.06), (x0, high, -0.06), ((x0 + x1) / 2, (low + high) / 2, -0.06 - sag)]
            m.add(bent(points, [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)] ), SAILCLOTH, shade=random.uniform(0.8, 1.15))
            m.add(bent(points, [(1, 0, 4), (2, 1, 4), (3, 2, 4), (0, 3, 4)] ), SAILCLOTH, shade=random.uniform(0.6, 0.9))
    for x in (1.0, 2.4):
        m.add(cube(0.34, 0.95, 0.95, 0.03), RUST, (x, -0.48, 0), shade=1.3)


def hub(m):
    """날개를 문 쇠뭉치"""
    m.add(rock(3.0, 3.0, 2.4, 2, 8, 0.02, 0.0), RUST, shade=1.2)
    m.add(lathe([(0, 0), (1.0, 0), (0.8, 0.9), (0.3, 1.6), (0, 1.8)], 8, wear=0), BRASS, (0, 0, 1.0), (90, 0, 0))
    m.add(lathe([(0, -9.5), (0.6, -9.5), (0.7, 0), (0, 0)], 8, wear=0), WOOD, (0, 0, 0), (90, 0, 0))


def cap(m):
    """원뿔 지붕의 속. 서까래가 꼭대기로 모이고 널이 군데군데 빠졌다. 원점은 벽의 윗면이다."""
    w, d = reach(HIGH + 3.4)
    tip = Vector((0, 15.0, 2.0))
    for k in range(15):
        a = math.pi * k / 14
        foot = Vector((w * math.cos(a), 0, -d * math.sin(a)))
        m.add(tube([foot, foot.lerp(tip, 0.5) + Vector((0, -0.4, 0)), tip], [0.34, 0.3, 0.2], 4, 2), WOOD, shade=random.uniform(0.9, 1.2))
    for t in (0.3, 0.6):
        ring = [Vector((w * math.cos(a), 0, -d * math.sin(a))).lerp(tip, t) for a in (math.pi * k / 14 for k in range(15))]
        m.add(tube(ring, [0.2] * 15, 4, 1), WOOD, shade=1.0)
    for j in range(17):
        t0, t1 = j / 18, (j + 1.12) / 18
        for k in range(30):
            a0, a1 = math.pi * k / 30, math.pi * (k + 0.96) / 30
            if noise.noise(Vector((k * 0.32, j * 0.3, 9.0))) > 0.2:
                continue
            p = [Vector(((w + 0.5) * math.cos(a), 0.4, -(d + 0.5) * math.sin(a))).lerp(tip + Vector((0, 0.6, -0.4)), t) for a, t in ((a0, t0), (a1, t0), (a1, t1), (a0, t1))]
            m.add(solid([tuple(q) for q in p] + [tuple(q + Vector((0, 0.12, 0))) for q in p], [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]), SLATE + (0x4A5458, 0x40494E), shade=random.uniform(0.55, 0.9))
    m.add(cube(2 * w, 0.7, 0.6, 0.05), PALE, (0, 0.0, 0.5), shade=0.8)
    m.add(tube([tip + Vector((0, -1.0, 0)), tip + Vector((0, 3.0, 0))], [0.4, 0.05], 6, 1), RUST)


FREE = {"wall": False, "deep": 0.4}
DEEP = {"wall": False, "deep": 0.9}
BUILD = [
    ("MillBackA", back(0), DEEP), ("MillBackB", back(1), DEEP), ("MillBackC", back(2), DEEP),
    ("MillFlankA", flank(0.0, 26.0), DEEP), ("MillFlankB", flank(26.0, 52.0), DEEP),
    ("MillGround", ground, DEEP), ("MillCap", cap, DEEP), ("MillDeckA", deck(1), FREE), ("MillDeckB", deck(2), FREE), ("MillEnd", beam_deck, FREE), ("MillPier", pier, FREE), ("MillBin", bin_, FREE),
    ("MillStones", stones_pair, FREE), ("MillShaft", shaft, FREE), ("MillSpur", spur, FREE), ("MillBrake", brake, FREE), ("MillSail", sail, FREE), ("MillHub", hub, FREE),
]

if __name__ == "__main__":
    export(BUILD)
