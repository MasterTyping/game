"""엉겅퀴밭의 폐허. 가시밭에서 솟은 섬 여섯, 섬을 두른 무너진 벽과 문, 둑길, 갓털이 핀 자리와 씨앗과 잔, 큰 엉겅퀴와 가시덤불.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/thistle.py -- \\
    game/assets/dressing/thistle.glb [미리보기.png] [만들 모형 이름 ...]

- ThistleIsle의 원점은 섬 윗면의 가운데다. 반폭과 높이와 잘린 귀퉁이는 sim/src/garden/maze.rs의 ISLES, CUT, BED와 같아야 한다.
- 벽과 둑길의 토막은 원점이 밑면의 가운데이고 +x로 길다. 게임이 길이에 맞춰 조금씩 늘인다.
- ThistleSeed의 원점은 매달린 사람의 손, ThistleCup과 ThistlePod의 원점은 바닥이다. SweepArm의 원점은 도는 축이고 +x로 뻗는다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from well import *

CUT = 4.0
ISLES = ((8.0, 9.0, 4.5), (12.0, 11.0, 5.5), (12.0, 11.0, 7.0), (12.0, 11.0, 6.0), (13.0, 11.0, 8.5), (12.0, 10.0, 4.5))
EARTH = (0x4A463C, 0x544E42, 0x424238)
GREEN = (0x566450, 0x4C5C4C, 0x62705A)
PURPLE = (0x8E4E9C, 0xA062A8, 0x78408C)
DOWN = (0xF0ECE2, 0xE2DED4)
CANE = (0x4A4038, 0x5A4A40, 0x3E3A38, 0x54463E)
THORN = (0x8A7A66, 0x7A6A5C)
RUST = (0x4A4440, 0x5A4A3E, 0x3E4148)


def spin(v, a):
    return Vector((v.x * math.cos(a) + v.z * math.sin(a), v.y, -v.x * math.sin(a) + v.z * math.cos(a)))


def cane(m, path, thick, thorns=5, sides=5, colors=CANE, steps=4):
    """가시가 난 줄기 한 가닥"""
    m.add(tube(path, [thick, thick * 0.9, thick * 0.55], sides, steps), colors, shade=random.uniform(0.8, 1.15))
    fine = curve(path, 6)
    for k in range(thorns):
        n = min(int((k + random.uniform(0.2, 0.9)) / thorns * (len(fine) - 1)), len(fine) - 2)
        way = (fine[n + 1] - fine[n]).normalized()
        side = way.cross(Vector((random.uniform(-1, 1), random.uniform(-0.2, 1), random.uniform(-1, 1)))).normalized()
        long = thick * random.uniform(3.2, 5.2)
        m.add(tube([fine[n], fine[n] + side * long * 0.6 + way * long * 0.15, fine[n] + side * long + way * long * 0.5], [thick * 0.62, thick * 0.3, 0.004], 4, 1), THORN)


# ---- 섬과 둑길

def isle(n):
    wide, deep, high = ISLES[n]

    def make(m):
        random.seed(900 + n)
        w, d = wide + 0.45, deep + 0.45
        inside = lambda x, z, by: abs(x) < w - by and abs(z) < d - by and abs(x) + abs(z) < w + d - CUT - by * 1.42
        m.add(solid([(x, y, z) for y in (-0.5, -0.1) for x, z in ((-w, -d + CUT), (-w + CUT, -d), (w - CUT, -d), (w, -d + CUT), (w, d - CUT), (w - CUT, d), (-w + CUT, d), (-w, d - CUT))], [tuple(range(8)), tuple(range(8, 16))] + [(k, (k + 1) % 8, 8 + (k + 1) % 8, 8 + k) for k in range(8)]), EARTH, shade=2.6)
        # 빠진 돌 사이로 속이 비어 보이지 않게 채운 심
        eight = lambda by, y: [(x, y, z) for x, z in ((-w + by, -d + CUT), (-w + CUT, -d + by), (w - CUT, -d + by), (w - by, -d + CUT), (w - by, d - CUT), (w - CUT, d - by), (-w + CUT, d - by), (-w + by, d - CUT))]
        m.add(solid(eight(0.5, -high) + eight(0.5, -0.5), [(k, (k + 1) % 8, 8 + (k + 1) % 8, 8 + k) for k in range(8)]), OLD, shade=0.45)
        for x, z in [(q[0], q[2]) for q in eight(0.0, 0)]:
            m.add(cube(0.95, 0.27, 0.95, 0.05), TRIM, (x * (1 - 0.4 / w), -0.265, z * (1 - 0.4 / d)), (0, 22.5, 0), shade=random.uniform(0.9, 1.08))
        # 줄을 어긋나게 깐 판석. 닳은 것은 내려앉고, 빠진 자리에는 흙과 풀이 있다.
        z = -d
        row = 0
        while z < d:
            step = random.uniform(1.0, 1.5)
            x = -w + (0.7 if row % 2 else 0)
            while x < w:
                long = random.uniform(1.1, 2.1)
                mid = (x + long / 2, z + step / 2)
                fits = all(inside(px, pz, 0.12) for px in (x, x + long) for pz in (z, z + step))
                gone = noise.noise(Vector((mid[0] * 0.22, mid[1] * 0.22, n * 5.0)))
                if fits and gone < 0.36 and random.random() > 0.03:
                    m.add(cube(long - 0.05, 0.2, step - 0.05, 0.022), TRIM if random.random() < 0.2 else OLD, (mid[0], -0.2 + random.uniform(-0.03, 0.0), mid[1]), (0, random.uniform(-0.8, 0.8), 0), shade=random.uniform(0.7, 1.08))
                elif inside(*mid, 0.3):
                    for _ in range(3):
                        px, pz = x + random.uniform(0.1, long), z + random.uniform(0.1, step)
                        if inside(px, pz, 0.2):
                            m.add(rock(random.uniform(0.2, 0.5), 0.14, random.uniform(0.2, 0.45), 1, 8), OLD, (px, -0.12, pz), shade=0.8)
                x += long
            z += step
            row += 1
        # 옆면: 아래로 갈수록 벌어진 돌 더미. 귀퉁이에는 버팀벽이 섰다.
        ring = [(-w + CUT, d), (w - CUT, d), (w, d - CUT), (w, -d + CUT), (w - CUT, -d), (-w + CUT, -d), (-w, -d + CUT), (-w, d - CUT)]
        for (ax, az), (bx, bz) in zip(ring, ring[1:] + ring[:1]):
            # 북쪽 면은 카메라의 반대쪽이라 성기게 쌓는다.
            hidden = az < 0 and bz < 0
            a, b = Vector((ax, 0, az)), Vector((bx, 0, bz))
            way, long = (b - a).normalized(), (b - a).length
            out = Vector((-way.z, 0, way.x))
            out = out if out.dot(a + b) > 0 else -out
            turn = math.degrees(math.atan2(-way.z, way.x))
            y, j = -0.26, 0
            while y > -high:
                tall = random.uniform(0.7, 0.95) if hidden else random.uniform(0.5, 0.72)
                if j == 0:
                    tall = 0.26
                for s, e in split(0, long, max(2, round(long / (2.2 if hidden else 1.25))) + j % 2, 0.03):
                    bite = random.uniform(-0.14, 0.06) if j else random.uniform(0.0, 0.08)
                    if j > 1 and random.random() < 0.05:
                        continue
                    spot = a + way * (s + e) / 2 + out * (bite + 0.05 * j - 0.3)
                    m.add(cube(e - s, tall - 0.02, 0.8, 0.035 if j < 3 and not hidden else 0), TRIM if j == 0 else OLD, (spot.x, y - tall + (0.26 if j == 0 else 0), spot.z), (0, turn, 0), shade=random.uniform(0.62, 1.0) * (1.05 if j == 0 else 1.0 - 0.05 * j))
                y -= tall if j else 0.0
                j += 1
            if not hidden:
                for k in range(max(1, round(long / 6))):
                    spot = a + way * long * (k + 0.5) / max(1, round(long / 6)) + out * 0.35
                    for q, (h0, h1, thick) in enumerate(((-high, -high * 0.55, 1.5), (-high * 0.55, -0.9, 1.0))):
                        p = spot + out * (0.3 - 0.35 * q)
                        m.add(worn(cube(1.1, h1 - h0, thick, 0.06), 0.04, 3), TRIM, (p.x, h0, p.z), (0, turn, 0), shade=random.uniform(0.75, 0.95))
                for _ in range(round(long / 2.6)):
                    p, drop = a + way * random.uniform(0, long) + out * 0.1, random.uniform(1.2, high * 0.8)
                    side = way * random.uniform(-0.5, 0.5)
                    cane(m, [p + Vector((0, 0.1, 0)), p + out * 0.35 + Vector((0, -0.3, 0)), p + out * 0.3 + side + Vector((0, -drop * 0.6, 0)), p + out * 0.5 + side * 1.6 + Vector((0, -drop, 0))], random.uniform(0.035, 0.07), 5)
    return make


def way(seed):
    """둑길 한 토막. 길이 3, 폭 3.4이고 원점은 윗면의 가운데다."""
    def make(m):
        random.seed(seed)
        for x0, x1 in split(-1.5, 1.5, 3, 0.03):
            for z0, z1 in split(-1.35, 1.35, 3, 0.03):
                m.add(cube(x1 - x0, 0.24, z1 - z0, 0.022), TRIM if random.random() < 0.25 else OLD, ((x0 + x1) / 2, -0.24 + random.uniform(-0.03, 0), (z0 + z1) / 2), (0, random.uniform(-1, 1), 0), shade=random.uniform(0.74, 1.08))
        m.add(cube(3.0, 0.6, 3.0, 0), OLD, (0, -0.86, 0), shade=0.5)
        for side in (-1, 1):
            for x0, x1 in split(-1.5, 1.5, 3, 0.04):
                m.add(cube(x1 - x0, random.uniform(0.34, 0.4), 0.4, 0.04), TRIM, ((x0 + x1) / 2, -0.35, side * (1.55 + random.uniform(-0.04, 0.05))), shade=random.uniform(0.85, 1.12))
                m.add(cube(x1 - x0, 0.5, 0.5, 0.03), OLD, ((x0 + x1) / 2, -0.86, side * (1.42 + random.uniform(-0.05, 0.05))), shade=random.uniform(0.6, 0.85))
    return make


def bent_pier(m):
    """둑길을 받치는 기둥. 윗면이 원점이고 7m 내려간다."""
    y = -0.8
    j = 0
    while y > -7:
        tall = random.uniform(0.5, 0.7)
        grow = 0.05 * j
        for x0, x1 in split(-0.75 - grow, 0.75 + grow, 2, 0.02):
            m.add(cube(x1 - x0, tall - 0.02, 2.7 + grow * 2 + random.uniform(-0.1, 0.1), 0.04), OLD if j % 4 else TRIM, ((x0 + x1) / 2, y - tall, 0), shade=random.uniform(0.62, 0.95))
        y -= tall
        j += 1
    for side in (-1, 1):
        cane(m, [(0.5 * side, -0.4, 1.7 * side), (0.1, -1.6, 1.9 * side), (-0.5 * side, -3.2, 1.7 * side), (0.2, -5.5, 2.0 * side)], 0.06, 8)


# ---- 벽과 문

def ruin(high, seed, uneven, low=False):
    """무너진 벽 한 토막. 길이 2, 두께 0.8이다. 위 끝은 토막마다 달리 뜯겼고, 벽 너머를 보는 화면을 가리지 않게 부딪히는 높이를 넘지 않는다."""
    def make(m):
        random.seed(seed)
        rows = max(2, round(high / 0.42))
        tall = high / rows
        for j in range(rows):
            cuts = split(-1.0, 1.0, 3 if j % 2 else 2, 0.02)
            for s, e in cuts:
                mid = (s + e) / 2
                top = high - uneven * abs(noise.noise(Vector((mid * 0.9, seed * 3.1, 0))))
                if not low and (j + 0.5) * tall > top + 0.12:
                    continue
                wide = 0.8 - 0.06 * random.random()
                chip = 0.05 if j < rows - 1 else 0.1
                m.add(worn(cube(e - s, tall - 0.018, wide, 0.03), chip * 0.4, 3), OLD, (mid, j * tall, random.uniform(-0.02, 0.02)), shade=random.uniform(0.66, 1.06))
        if low:
            for s, e in split(-1.0, 1.0, 2, 0.03):
                m.add(worn(cube(e - s, 0.2, 0.98, 0.05), 0.02, 3), TRIM, ((s + e) / 2, high - 0.12 + random.uniform(-0.03, 0.02), 0), (0, 0, random.uniform(-1.5, 1.5)), shade=random.uniform(0.95, 1.12))
        else:
            m.add(cube(2.0, 0.16, 0.94, 0.04), TRIM, (0, high * 0.42, 0), shade=0.95)
        m.add(cube(2.0, 0.26, 1.0, 0.05), TRIM, (0, 0, 0), shade=0.8)
        for side in (-1, 1):
            if random.random() < 0.7:
                x = random.uniform(-0.8, 0.8)
                cane(m, [(x, 0.0, side * 0.5), (x + 0.2, high * 0.4, side * 0.46), (x - 0.3, high * 0.8, side * 0.48), (x + 0.1, high * 0.9, side * 0.42)], random.uniform(0.03, 0.05), 6)
    return make


def window(m):
    """북쪽에 남은 높은 벽 한 토막. 뾰족한 창이 뚫려 있어 달빛이 든다. 길이 4, 높이 6.4다."""
    random.seed(77)
    spring, wide = 3.6, 0.85
    crown = lambda x: spring + math.sqrt(max((1.9 * wide) ** 2 - (abs(x) + 0.9 * wide) ** 2, 0)) * 1.05
    top = lambda x: 6.1 + 0.9 * noise.noise(Vector((x * 0.6, 4.0, 1.0))) - 0.35 * abs(x)
    for j in range(16):
        y = j * 0.44
        for s, e in split(-2.0, 2.0, 5 + j % 2, 0.02):
            x = (s + e) / 2
            if y + 0.2 > top(x) or abs(x) < wide + 0.1 and 1.5 < y + 0.2 < crown(x):
                continue
            m.add(cube(e - s, 0.42, 0.8 - random.random() * 0.08, 0.03), OLD, (x, y, 0), shade=random.uniform(0.62, 1.04))
    path = [(-wide, 1.5), (-wide, 2.5), (-wide, spring)] + [(wide * (k / 6), crown(wide * k / 6)) for k in range(-5, 6)] + [(wide, spring), (wide, 2.5), (wide, 1.5)]
    for (ax, ay), (bx, by) in zip(path, path[1:]):
        long = math.hypot(bx - ax, by - ay)
        m.add(cube(long + 0.03, 0.24, 1.0, 0.03), TRIM, ((ax + bx) / 2, (ay + by) / 2 - 0.02, 0), (0, 0, math.degrees(math.atan2(by - ay, bx - ax))), shade=random.uniform(0.95, 1.12))
    m.add(cube(2 * wide + 0.5, 0.26, 1.1, 0.04), TRIM, (0, 1.26, 0))
    m.add(cube(0.14, 2.9, 0.16, 0.02), TRIM, (0, 1.5, 0))
    m.add(cube(4.0, 0.3, 1.06, 0.05), TRIM, (0, 0, 0), shade=0.8)
    for x in (-1.95, 1.95):
        m.add(cube(0.5, 5.0, 1.2, 0.06), TRIM, (x, 0, 0), shade=0.85)
        m.add(lathe([(0.34, 5.0), (0.36, 5.1), (0.0, 6.2)], 4, turn=45, wear=0), TRIM, (x, 0, 0))
    cane(m, [(-1.9, 0, 0.6), (-1.3, 2.2, 0.55), (-1.6, 4.0, 0.6), (-0.6, 5.6, 0.55)], 0.06, 12)
    cane(m, [(1.6, 0, 0.6), (1.9, 1.8, 0.7), (1.2, 3.4, 0.6), (1.7, 5.4, 0.5)], 0.05, 12)


def stub(m):
    """벽의 끝과 귀퉁이에 선 기둥. 높이 2.8이다."""
    m.add(cube(1.15, 0.4, 1.15, 0.06), TRIM, (0, 0, 0), shade=0.85)
    y = 0.4
    for tall in (0.5, 0.46, 0.52, 0.44):
        m.add(worn(cube(0.94, tall - 0.02, 0.94, 0.05), 0.02, 3), OLD, (0, y, 0), (0, random.uniform(-2, 2), 0), shade=random.uniform(0.74, 1.0))
        y += tall
    m.add(cube(1.2, 0.2, 1.2, 0.06), TRIM, (0, y, 0), shade=1.08)
    m.add(lathe([(0.52, y + 0.2), (0.5, y + 0.28), (0.12, y + 0.72), (0.2, y + 0.84), (0.0, y + 1.1)], 4, turn=45, wear=0.01), TRIM)


def gateway(m):
    """둑길 끝의 문틀. 안쪽 폭 3.4이고 창살문은 게임이 따로 그린다. 앞은 +z다."""
    random.seed(31)
    for side in (-1, 1):
        y = 0
        while y < 3.6:
            tall = random.uniform(0.42, 0.56)
            m.add(worn(cube(0.8 + 0.1 * random.random(), tall - 0.02, 1.5, 0.05), 0.02, 3), OLD if random.random() < 0.7 else TRIM, (side * 2.12, y, 0), shade=random.uniform(0.75, 1.05))
            y += tall
        m.add(lathe([(0, 0), (0.26, 0), (0.26, 0.3), (0.16, 0.42), (0.16, 3.1), (0.28, 3.4), (0.28, 3.6), (0, 3.6)], 8, wear=0), TRIM, (side * 1.78, 0, 0.62))
        m.add(lathe([(0.62, 5.0), (0.66, 5.14), (0.16, 6.3), (0.28, 6.5), (0.0, 7.0)], 4, turn=45, wear=0.01), TRIM, (side * 2.15, -1.2, 0))
    pts = [(-1.75, 3.5), (-1.55, 4.1), (-1.1, 4.75), (-0.5, 5.25), (0, 5.55), (0.5, 5.25), (1.1, 4.75), (1.55, 4.1), (1.75, 3.5)]
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        long = math.hypot(bx - ax, by - ay)
        for z, t in ((0, 1.2),):
            m.add(cube(long + 0.05, 0.5, t, 0.05), TRIM, ((ax + bx) / 2, (ay + by) / 2 - 0.05, z), (0, 0, math.degrees(math.atan2(by - ay, bx - ax))), shade=random.uniform(0.88, 1.12))
    m.add(lathe([(0.0, 5.8), (0.2, 5.8), (0.12, 6.1), (0.24, 6.3), (0.0, 7.0)], 6, wear=0), TRIM)
    for side in (-1, 1):
        cane(m, [(side * 2.6, 0, 0.7), (side * 2.4, 1.8, 0.9), (side * 2.0, 3.5, 0.85), (side * 0.9, 5.0, 0.7)], 0.06, 12)


def standing(m):
    """가시밭에 홀로 선 부러진 다발기둥. 높이 13, 원점은 밑의 가운데다."""
    y, j = 0, 0
    while y < 12.4:
        tall = random.uniform(0.75, 1.05)
        r = 0.98 if y < 1.5 else 0.8
        m.add(worn(lathe([(0, y), (r, y + 0.02), (r + 0.03, y + 0.06), (r + 0.03, y + tall - 0.05), (r, y + tall - 0.015), (0, y + tall - 0.01)], 10, wear=0), 0.02), OLD if j % 5 else TRIM, (random.uniform(-0.03, 0.03), 0, random.uniform(-0.03, 0.03)), (0, 13 * j, 0), shade=random.uniform(0.7, 1.05))
        y += tall
        j += 1
    m.add(rock(1.7, 0.9, 1.6, 2, 11), OLD, (0.05, 12.2, 0), (0, 0, 9), shade=0.95)
    for turn in range(4):
        a = math.radians(45 + 90 * turn)
        m.add(lathe([(0, 0), (0.2, 0), (0.2, 0.3 + 3.1 * (turn + 1)), (0, 0.35 + 3.1 * (turn + 1))], 6, wear=0), TRIM, (0.84 * math.cos(a), 0, 0.84 * math.sin(a)), shade=0.95)
    for k in range(3):
        path = [Vector((1.0 * math.cos(a), h, 1.0 * math.sin(a))) for q in range(9) for a, h in [(k * 2.1 + q * 0.75, q * (1.25 - 0.12 * k))]]
        cane(m, path, 0.08 - 0.012 * k, 18)


# ---- 갓털과 잔

def fluff(m):
    """사방으로 뻗은 갓털. 원점은 대의 끝이고, 게임이 빛나는 재질로 그린다. 멀리서도 우산으로 읽히게 살마다 넓은 별이 달린다."""
    size, count, low = 1.55, 64, 0.0
    points, faces = [], []
    for k in range(count):
        y, a = 1 - (1 - low) * (k + 0.5) / count, k * 2.39996
        way = Vector((math.sqrt(max(1 - y * y, 0)) * math.cos(a), y, math.sqrt(max(1 - y * y, 0)) * math.sin(a)))
        side = way.cross(UP if abs(way.y) < 0.9 else Vector((1, 0, 0))).normalized()
        other = way.cross(side)
        tip = way * size * random.uniform(0.9, 1.05)
        n = len(points)
        points += [side * 0.018, side * -0.018, tip]
        faces.append((n, n + 1, n + 2))
        for b in range(6):
            t = math.tau * b / 6 + k
            ray = (side * math.cos(t) + other * math.sin(t) + way * 0.35).normalized() * size * 0.17
            wide = way.cross(ray).normalized() * size * 0.035
            n = len(points)
            points += [tip - wide, tip + wide, tip + ray]
            faces.append((n, n + 1, n + 2))
    m.add(bent([tuple(p) for p in points], faces), DOWN, shade=1.0)


def seed(m):
    """매달려 나는 씨앗. 씨에서 뻗은 대 끝에 갓털이 우산처럼 폈다."""
    m.add(lathe([(0, -0.42), (0.10, -0.32), (0.17, -0.05), (0.13, 0.18), (0.05, 0.32), (0, 0.34)], 8, wear=0.004), (0x6A4A2E, 0x5A3E28))
    m.add(tube([(0, 0.3, 0), (0.03, 0.8, 0), (0, 1.35, 0)], 0.028, 5, 3), (0xB8AC8C,))
    for k in range(6):
        a = k * math.tau / 6
        m.add(tube([(0, -0.2, 0), (0.2 * math.cos(a), -0.3, 0.2 * math.sin(a)), (0.3 * math.cos(a), -0.12, 0.3 * math.sin(a))], [0.03, 0.02, 0.003], 4, 2), THORN)


def pod(m):
    """갓털이 피는 자리. 바람을 새긴 둥근 돌을 큰 엉겅퀴 셋이 굽어본다. 뜬 씨앗은 게임이 따로 그린다."""
    m.add(lathe([(0, 0), (1.55, 0), (1.6, 0.05), (1.6, 0.1), (1.5, 0.14), (0, 0.14)], 20, wear=0.01), OLD, shade=0.85)
    m.add(lathe([(1.18, 0.13), (1.2, 0.18), (1.36, 0.18), (1.38, 0.13)], 20, wear=0.004), TRIM, shade=1.1)
    for k in range(3):
        path = [spin(Vector((0.18 + 0.16 * q, 0.15, 0)), k * math.tau / 3 + q * 0.42) for q in range(6)]
        m.add(tube(path, [0.04, 0.055, 0.03], 5, 3), TRIM, shade=1.15)
    for k, (a, high, lean) in enumerate(((2.3, 3.1, 0.9), (3.5, 3.7, 0.6), (4.7, 2.8, 1.0))):
        turn = lambda x, y: Vector((x * math.cos(a), y, x * math.sin(a)))
        path = [turn(1.75, 0), turn(1.95, high * 0.4), turn(1.75, high * 0.8), turn(1.6 - lean * 0.5, high)]
        cane(m, path, 0.10, 12, 6, GREEN)
        head(m, turn(1.6 - lean * 0.5, high), (turn(-0.6, 0.6)).normalized(), 0.42)
        for q in range(4):
            foot = Vector(path[0]).lerp(Vector(path[1]), 0.15 + q * 0.3)
            blade(m, foot, a + (-1) ** q * 1.2, random.uniform(0.9, 1.3))


def head(m, at, way, size):
    """엉겅퀴 머리: 가시 돋친 꽃받침과 보랏빛 술."""
    turn = UP.rotation_difference(way).to_matrix().to_4x4()
    base = Matrix.Translation(at) @ turn
    def put(bm, colors, shade=1.0):
        bm.transform(base)
        m.add(bm, colors, shade=shade)
    put(lathe([(0, -0.15 * size), (0.55 * size, 0.1 * size), (0.78 * size, 0.55 * size), (0.6 * size, 1.0 * size), (0.42 * size, 1.15 * size), (0, 1.15 * size)], 10, wear=0.01), GREEN, 0.8)
    for j in range(4):
        for k in range(9):
            a = math.tau * (k + 0.5 * (j % 2)) / 9
            r, y = (0.55 + 0.25 * math.sin(math.pi * (j + 1) / 5)) * size, (0.15 + 0.26 * j) * size
            foot = Vector((r * math.cos(a), y, r * math.sin(a)))
            put(tube([foot, foot + Vector((math.cos(a), 0.5, math.sin(a))) * size * 0.42], [0.06 * size, 0.006], 4, 1), THORN)
    points, faces = [], []
    for k in range(46):
        a, r = k * 2.39996, math.sqrt((k + 0.5) / 46) * 0.5 * size
        lean, long = r * 1.3, size * random.uniform(0.85, 1.15)
        foot, tip = Vector((r * math.cos(a) * 0.7, 1.05 * size, r * math.sin(a) * 0.7)), Vector(((r + lean) * math.cos(a), 1.05 * size + long * (1 - 0.35 * r / size), (r + lean) * math.sin(a)))
        side = Vector((-math.sin(a), 0, math.cos(a))) * 0.055 * size
        n = len(points)
        points += [foot - side, foot + side, tip + side * 1.3, tip - side * 1.3]
        faces.append((n, n + 1, n + 2, n + 3))
    bm = bmesh.new()
    verts = [bm.verts.new(p) for p in points]
    for f in faces:
        bm.faces.new([verts[i] for i in f])
    put(bm, PURPLE)


def blade(m, foot, a, long):
    """톱니 가시가 난 엉겅퀴 잎"""
    way, side = Vector((math.cos(a), 0, math.sin(a))), Vector((-math.sin(a), 0, math.cos(a)))
    points, faces = [], []
    count = 6
    for k in range(count + 1):
        t = k / count
        p = Vector(foot) + way * long * t + UP * long * (0.55 * math.sin(t * 2.2) - 0.1 * t)
        w = long * 0.2 * math.sin(math.pi * min(t + 0.12, 1.0)) * (1.35 if k % 2 else 0.55)
        points += [p - side * w + UP * w * 0.4, p, p + side * w + UP * w * 0.4]
    for k in range(count):
        n = k * 3
        faces += [(n, n + 1, n + 4, n + 3), (n + 1, n + 2, n + 5, n + 4)]
    m.add(bent([tuple(p) for p in points], faces), GREEN, shade=random.uniform(0.75, 1.1))


def cup(m):
    """씨앗을 받는 잔. 가시관을 두른 돌 성배이고, 속은 비어 게임이 빛을 담는다. 테의 높이는 1.75다."""
    m.add(lathe([(0, 0), (1.5, 0), (1.52, 0.08), (1.46, 0.2), (0, 0.2)], 8, wear=0.012, turn=22.5), OLD, shade=0.85)
    m.add(lathe([(0, 0.2), (1.12, 0.2), (1.14, 0.3), (1.04, 0.42), (0, 0.42)], 8, wear=0.01, turn=22.5), TRIM)
    m.add(lathe([(0.7, 0.42), (0.46, 0.56), (0.32, 0.72), (0.46, 0.86), (0.46, 0.94), (0.34, 1.02), (0.62, 1.12), (1.05, 1.32), (1.28, 1.6), (1.34, 1.72), (1.26, 1.76), (1.16, 1.68), (0.9, 1.42), (0.4, 1.28), (0, 1.26)], 16, wear=0.008), TRIM, shade=1.05)
    for k in range(8):
        a = math.tau * k / 8
        out = Vector((math.cos(a), 0, math.sin(a)))
        m.add(tube([out * 0.6 + UP * 1.02, out * 1.18 + UP * 1.3, out * 1.5 + UP * 1.75, out * 1.36 + UP * 2.2], [0.05, 0.055, 0.04, 0.004], 5, 3), RUST, shade=1.4)
    ring = [Vector((1.36 * math.cos(t), 1.72 + 0.05 * math.sin(5 * t), 1.36 * math.sin(t))) for t in (math.tau * k / 24 for k in range(25))]
    m.add(tube(ring, [0.045] * 25, 5, 1), RUST, shade=1.5)
    for k in range(3):
        path = [Vector((r * math.cos(a), y, r * math.sin(a))) for a, r, y in ((k * 2.1, 1.3, 0.1), (k * 2.1 + 0.9, 0.7, 0.5), (k * 2.1 + 1.8, 0.45, 0.9), (k * 2.1 + 2.6, 0.9, 1.2))]
        cane(m, path, 0.05, 8)


# ---- 도는 팔

def sweep_post(m):
    """도는 팔을 이고 선 돌기둥. 높이 11, 원점은 밑의 가운데다."""
    y, j = 0, 0
    while y < 9.6:
        tall = random.uniform(0.6, 0.8)
        w = 1.3 - 0.03 * j
        m.add(worn(cube(w, tall - 0.02, w, 0.06), 0.03, 3), OLD if j % 5 else TRIM, (0, y, 0), (0, random.uniform(-2, 2), 0), shade=random.uniform(0.7, 1.02))
        y += tall
        j += 1
    m.add(lathe([(0, y), (0.95, y), (0.98, y + 0.2), (0.6, y + 0.4), (0.4, y + 0.7), (0.2, y + 1.0), (0, y + 1.6)], 8, wear=0.01), TRIM)
    for k in range(2):
        path = [Vector((0.95 * math.cos(a), h, 0.95 * math.sin(a))) for q in range(8) for a, h in [(k * 3.1 + q * 0.8, q * 1.2)]]
        cane(m, path, 0.07, 14)


def sweep_arm(m):
    """가시 철퇴를 매단 쇠팔. 길이 5.2이고 원점은 축, 팔은 y 0이다."""
    for y, z in ((0, 0.16), (0, -0.16), (0.42, 0)):
        m.add(tube([(0.3, y, z), (2.8, y * 0.7, z * 0.7), (5.2, 0.05, 0)], [0.09, 0.07, 0.05], 6, 2), RUST, shade=1.35)
    for k in range(6):
        x = 0.7 + 0.75 * k
        m.add(tube([(x, 0.0, 0.14), (x + 0.36, 0.34 - 0.05 * k, 0), (x, 0.0, -0.14)], 0.035, 4, 1), RUST, shade=1.2)
    for x, drop, size in ((2.6, 1.5, 0.34), (4.9, 2.3, 0.46)):
        m.add(chain([(x, 0, 0), (x, -drop + size, 0)], 0.3, 0.04), RUST, shade=1.4)
        m.add(rock(size * 2, size * 2, size * 2, 2, 12, 0.05, 0.0), RUST, (x, -drop - size, 0), shade=1.2)
        for k in range(14):
            y, a = 1 - 2 * (k + 0.5) / 14, k * 2.39996
            way = Vector((math.sqrt(1 - y * y) * math.cos(a), y, math.sqrt(1 - y * y) * math.sin(a)))
            c = Vector((x, -drop, 0))
            m.add(tube([c + way * size * 0.8, c + way * size * 1.75], [0.09, 0.006], 5, 1), RUST, shade=1.7)


# ---- 풀

def giant(high, seed_, heads):
    """가시밭에서 자란 사람 키를 훌쩍 넘는 엉겅퀴. 원점은 뿌리다."""
    def make(m):
        random.seed(seed_)
        for k in range(heads):
            a, tall = k * 2.4 + seed_, high * (1 - 0.16 * k)
            lean = random.uniform(0.5, 1.3)
            out = Vector((math.cos(a), 0, math.sin(a)))
            path = [out * 0.1, out * 0.25 * lean + UP * tall * 0.4, out * 0.6 * lean + UP * tall * 0.8, out * lean + UP * tall]
            cane(m, path, 0.13 - 0.015 * k, 14, 6, GREEN)
            head(m, path[-1], (out * 0.35 + UP).normalized(), random.uniform(0.55, 0.8))
            for q in range(6):
                foot = Vector(path[0]).lerp(Vector(path[1]), q / 6) if q < 3 else Vector(path[1]).lerp(Vector(path[2]), (q - 3) / 3)
                blade(m, foot, a + q * 2.2, random.uniform(1.3, 2.1) * (1.1 - q * 0.08))
    return make


def bed(seed_):
    """가시덤불 한 자락. 8 x 8이고 원점은 바닥의 가운데다. 이웃과 겹치게 가장자리를 넘긴다."""
    def make(m):
        random.seed(seed_)
        m.add(cube(8.1, 0.1, 8.1, 0), (0x2C2A28,), (0, -0.1, 0), shade=0.5)
        for k in range(24):
            x, z = random.uniform(-4, 4), random.uniform(-4, 4)
            a, long = random.uniform(0, math.tau), random.uniform(2.4, 5.0)
            high = random.uniform(0.35, 1.5)
            way, side = Vector((math.cos(a), 0, math.sin(a))), Vector((-math.sin(a), 0, math.cos(a))) * random.uniform(-0.8, 0.8)
            p = Vector((x, 0, z)) - way * long / 2
            m.add(tube([p, p + way * long * 0.3 + side + UP * high, p + way * long * 0.7 - side + UP * high * random.uniform(0.6, 1.1), p + way * long], [0.11, 0.09, 0.05], 4, 2), CANE, shade=random.uniform(0.7, 1.25))
            for q in range(5):
                t = (q + random.random()) / 5
                foot = p + way * long * t + UP * high * math.sin(math.pi * t) * 0.95 + side * math.sin(t * math.tau)
                spike = Vector((random.uniform(-1, 1), random.uniform(0.2, 1.2), random.uniform(-1, 1))).normalized() * random.uniform(0.25, 0.5)
                m.add(tube([foot, foot + spike], [0.05, 0.004], 3, 1), THORN, shade=1.1)
        for k in range(3):
            foot = Vector((random.uniform(-3.5, 3.5), 0, random.uniform(-3.5, 3.5)))
            for q in range(5):
                blade(m, foot, q * math.tau / 5 + k, random.uniform(0.9, 1.5))
    return make


FREE = {"wall": False, "deep": 0.4}
DEEP = {"wall": False, "deep": 0.9}
BUILD = [
    *((f"ThistleIsle{n}", isle(n), DEEP) for n in range(6)),
    ("ThistleWayA", way(1), FREE), ("ThistleWayB", way(2), FREE), ("ThistlePier", bent_pier, DEEP),
    ("RuinWallA", ruin(2.2, 11, 0.9), FREE), ("RuinWallB", ruin(2.2, 12, 1.1), FREE), ("RuinWallC", ruin(2.2, 13, 1.3), FREE),
    ("RuinLowA", ruin(1.0, 14, 0.2, True), FREE), ("RuinLowB", ruin(1.0, 15, 0.2, True), FREE), ("RuinWindow", window, DEEP), ("RuinStub", stub, FREE),
    ("ThistleGateway", gateway, DEEP), ("RuinColumn", standing, DEEP),
    ("ThistlePod", pod, FREE), ("ThistleSeed", seed, FREE), ("ThistleFluff", fluff, FREE), ("ThistleCup", cup, FREE), ("SweepPost", sweep_post, DEEP), ("SweepArm", sweep_arm, FREE),
    ("GiantThistleA", giant(6.5, 3, 3), FREE), ("GiantThistleB", giant(5.0, 8, 4), FREE), ("GiantThistleC", giant(8.0, 5, 2), FREE), ("BriarBedA", bed(21), FREE), ("BriarBedB", bed(22), FREE),
]

if __name__ == "__main__":
    export(BUILD)
