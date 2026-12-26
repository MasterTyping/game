"""세 팔의 홀. 둥근 네거리, 속 빈 통과 그 격자, 쇠우리를 두른 화덕, 물로 들리는 국자 다리다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/arms.py -- \\
    game/assets/dressing/arms.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py와 manor.py의 것이고 좌표도 같다: y가 위, +z가 앞. 크기는 sim/src/heart/arms.rs와 맞춘다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
sys.path.insert(0, str(Path(__file__).parent))
from gothic import *
from kit import rivets, solid, worn
from stump import BRONZE, OAK, OLD, OPEN, RUST
from manor import beam, slab

IRON = (0x4A4650, 0x423E48, 0x545058)
GOLD = (0xC8963C, 0xB88430)
REACH = 5.6
HEX = REACH / math.cos(math.pi / 6)


def polar(r, a, y=0.0):
    return (r * math.cos(a), y, r * math.sin(a))


def wedge(r0, r1, a0, a1, low, high):
    """고리의 한 토막. 위에서 밟는 돌이다."""
    points = [polar(r, a, y) for y in (low, high) for r, a in ((r0, a0), (r1, a0), (r1, a1), (r0, a1))]
    return solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)], 0.03, 1)


def hoop(section, n):
    """(반지름, y) 단면을 돌려 속이 빈 고리로 만든다. `lathe`는 끝을 뚜껑으로 막는다. 단면은 반시계로 적는다."""
    k = len(section)
    points = [polar(r, math.tau * i / n, y) for i in range(n) for r, y in section]
    faces = [(i * k + j, i * k + (j + 1) % k, (i + 1) % n * k + (j + 1) % k, (i + 1) % n * k + j) for i in range(n) for j in range(k)]
    return solid(points, faces)


def pave(m, rings, colors, shades):
    for r0, r1, n in rings:
        off = random.random()
        for k in range(n):
            a = math.tau * (k + off) / n
            gap = 0.03 / r1
            m.add(wedge(r0 + 0.02, r1 - 0.02, a + gap, a + math.tau / n - gap, -0.4, -random.uniform(0, 0.035)), colors, shade=random.uniform(*shades))


def hub(m):
    """지름 29의 네거리. 원점은 윗면의 가운데다. 밑은 구덩이에서 솟은 열두모 탑이다."""
    m.add(lathe([(0, -0.5), (14.2, -0.5), (14.2, -0.06), (0, -0.06)], 48, wear=0), OLD, shade=0.45)
    pave(m, [(2.6, 4.6, 14), (4.6, 6.8, 20), (7.2, 9.4, 28), (9.4, 11.6, 34), (11.6, 13.7, 40)], OLD, (0.95, 1.4))
    # 세 팔을 가리키는 청동 별과 두른 띠
    m.add(hoop([(6.8, -0.3), (7.2, -0.3), (7.2, 0.02), (6.8, 0.02)], 64), BRONZE, shade=0.9)
    m.add(lathe([(0, -0.3), (2.6, -0.3), (2.6, 0.0), (0, 0.0)], 40, wear=0), TRIM, shade=0.75)
    for a, long in ((180, 1.0), (0, 1.0), (270, 1.0), (90, 0.55)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        tip = lambda r, w: (r * c - w * s, r * s + w * c)
        pts = [(*p, y) for y in (0.0, 0.03) for p in (tip(0.5, -0.55), tip(6.4 * long, 0.0), tip(0.5, 0.55), tip(-0.2, 0))]
        m.add(solid([(x, y, z) for x, z, y in pts], [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), BRONZE, shade=1.3)
    m.add(hoop([(13.7, -0.8), (14.9, -0.8), (15.0, -0.5), (15.0, -0.12), (14.85, 0.02), (13.75, 0.02)], 72), TRIM, shade=1.05)
    m.add(lathe([(11.0, -30), (11.0, -9), (11.6, -7.5), (12.4, -4.5), (13.6, -2.2), (14.4, -1.4), (14.5, -0.8), (0, -0.8)], 12, wear=0), OLD, shade=0.72)
    for y, r in ((-8.6, 11.5), (-2.0, 14.1), (-18.0, 11.3)):
        m.add(hoop([(r - 0.6, y), (r + 0.25, y), (r + 0.4, y + 0.3), (r + 0.1, y + 0.6), (r - 0.6, y + 0.6)], 12), TRIM, shade=0.8)
    for k in range(24):
        a = math.tau * k / 24
        m.add(worn(cube(0.8, 2.6, 1.4, 0.06), 0.03, 2), TRIM, polar(13.5, a, -3.4), (0, 90 - math.degrees(a), 0), shade=random.uniform(0.7, 0.95))


def barrel(m):
    """통 한 토막. 축이 x고 길이 9, 굴대에서 바닥까지 5.6이다. 원점은 굴대다."""
    for f in range(6):
        turn = (60 * f, 0, 0)
        for k in range(8):
            w = 2 * HEX / 2 / 8
            z = -HEX / 2 + w * (k + 0.5)
            if f and random.random() < 0.13:
                continue
            m.add(worn(cube(8.96, 0.24, w - 0.05, 0.03), 0.012, 3), OAK, shade=random.uniform(1.15, 1.75), at=spun(turn, (0, -REACH - 0.25, z)), tilt=turn)
        # 바닥마다 박힌 쇠띠와 못. 구를 때 발을 받친다.
        for x in (-4.3, -1.45, 1.45, 4.3):
            m.add(cube(0.34, 0.1, HEX + 0.1, 0.02), IRON, at=spun(turn, (x, -REACH - 0.06, 0)), tilt=turn, shade=1.5)
            m.add(rivets([(x, -REACH + 0.045, -2.7 + 0.9 * k) for k in range(7)], 0.06, (0, 1, 0)), BRONZE, tilt=turn, shade=1.1)
        # 귀퉁이의 살과 바깥 테
        m.add(cube(9.0, 0.34, 0.34, 0.04), IRON, at=spun(turn, (0, -REACH - 0.22, HEX / 2)), tilt=turn, shade=1.25)
        for x in (-4.3, 4.3):
            m.add(cube(0.7, 0.5, HEX + 0.9, 0.05), RUST, at=spun(turn, (x, -REACH - 0.85, 0)), tilt=turn, shade=1.1)


def spun(turn, at):
    return tuple(Matrix.Rotation(math.radians(turn[0]), 3, "X") @ Vector(at))


def grate(m):
    """통과 함께 도는 격자. x=0에 서고 구멍은 밑에 있다. 원점은 굴대다."""
    ring = [(-REACH / math.cos(math.pi / 6) * math.sin(math.radians(60 * k + 30)), -REACH / math.cos(math.pi / 6) * math.cos(math.radians(60 * k + 30))) for k in range(7)]
    upright = (0, 90, 0)
    for p, q in zip(ring, ring[1:]):
        m.add(beam(p, q, 0.5, -0.2, 0.2), IRON, tilt=upright, shade=1.3)
    for k in range(-6, 7):
        x = 0.92 * k
        top = min(REACH, (HEX - abs(x)) * math.tan(math.pi / 3)) if abs(x) > HEX / 2 else REACH
        low = -REACH + 3.9 if abs(x) < 2.0 else -top
        if top > low + 0.3:
            m.add(tube([(x, low, 0), (x, top, 0)], [0.075], 6, 1), IRON, tilt=upright, shade=1.5)
            m.add(lathe([(0, -0.16), (0.13, 0), (0, 0.16)], 6, wear=0), BRONZE, at=(0, (low + top) / 2 + 0.4 * (k % 2), -x), shade=0.9)
    # 구멍을 두른 금빛 문틀. 도는 통 속에서 이것부터 보인다.
    for p, q in (((-2.05, -REACH), (-2.05, -REACH + 3.0)), ((2.05, -REACH), (2.05, -REACH + 3.0)), ((-2.05, -REACH + 2.9), (-1.1, -REACH + 4.05)), ((2.05, -REACH + 2.9), (1.1, -REACH + 4.05)), ((-1.2, -REACH + 4.0), (1.2, -REACH + 4.0))):
        m.add(beam(p, q, 0.36, -0.3, 0.3), GOLD, tilt=upright, shade=1.35)
    for y in (0.6, 1.6, 2.6):
        for x in (-2.05, 2.05):
            m.add(rivets([(x, -REACH + y, z) for z in (0.31,)], 0.09), BRONZE, tilt=upright, shade=1.5)
    m.add(lathe([(0, -0.28), (0.9, -0.28), (0.95, -0.1), (0.95, 0.1), (0.9, 0.28), (0, 0.28)], 20, wear=0), IRON, tilt=(0, 0, 90), shade=1.2)


def porch(m):
    """격자 뒤에 멎어 있는 벽. x가 두께고 문은 밑에 있다. 원점은 문의 발치다."""
    turn = (0, 90, 0)
    # 통을 받친 둥근 석벽
    n = 22
    for k in range(n):
        a0, a1 = math.tau * k / n, math.tau * (k + 1) / n
        for r0, r1 in ((6.25, 7.3), (7.3, 8.5)):
            pts = [(r * math.sin(a), REACH - r * math.cos(a)) for r, a in ((r0, a0 + 0.004), (r1, a0 + 0.004), (r1, a1 - 0.004), (r0, a1 - 0.004))]
            m.add(slab(*pts, -0.42, 0.42 + random.uniform(0, 0.08)), OLD, tilt=turn, shade=random.uniform(0.85, 1.25))
    # 문설주와 홍예
    for x in (-2.55, 2.55):
        for k in range(5):
            m.add(worn(cube(0.72, 0.68, 0.8, 0.05), 0.02, 2), TRIM, at=(0, 0.7 * k, -x), tilt=turn, shade=random.uniform(0.9, 1.15))
    for k in range(7):
        a0, a1 = math.pi * k / 7, math.pi * (k + 1) / 7
        pts = [(r * math.cos(a) * 1.0, 3.45 + r * math.sin(a) * 0.55) for r, a in ((2.2, a0 + 0.01), (2.95, a0 + 0.01), (2.95, a1 - 0.01), (2.2, a1 - 0.01))]
        m.add(slab(*pts, -0.42, 0.42), TRIM, tilt=turn, shade=random.uniform(0.95, 1.2))
    # 나머지는 가로로 누운 쇠막대
    for y in [0.9, 1.8, 2.7, 3.6] + [5.6 + 0.95 * k for k in range(7)]:
        half = HEX - abs(y - REACH) / math.tan(math.pi / 3)
        spans = [(-half, -2.6), (2.6, half)] if y < 4.6 else [(-half, half)]
        for a, b in spans:
            if b - a > 0.3:
                m.add(tube([(0, y, -a), (0, y, -b)], [0.06], 6, 1), IRON, shade=1.2)


def cage(m):
    """화덕을 두른 쇠우리와 지느러미. 원점은 바닥의 가운데고 지느러미가 +x, 아가리가 -x다."""
    r = 8.25
    for y, wide in ((5.3, 0.26), (8.6, 0.2)):
        m.add(hoop([(r - wide, y - 0.16), (r + wide, y - 0.16), (r + wide, y + 0.16), (r - wide, y + 0.16)], 48), IRON, shade=1.4)
    n = 54
    for k in range(n):
        a = math.tau * k / n
        off = abs((math.degrees(a) - 180 + 180) % 360 - 180)
        low = 5.3 if off < 21 else 0.0
        m.add(tube([polar(r, a, low), polar(r, a, 8.6), polar(r - 0.5, a, 9.6), polar(r - 1.5, a, 10.2)], [0.085, 0.085, 0.07, 0.01], 5, 2), IRON, shade=random.uniform(1.2, 1.7))
    for y in (0.22, 2.7):
        a0, a1 = math.radians(201), math.radians(519)
        m.add(tube([polar(r, a0 + (a1 - a0) * k / 40, y) for k in range(41)], [0.13], 6, 1), IRON, shade=1.4)
    # 아가리: 금빛 문틀과 이빨
    for a in (159, 201):
        a = math.radians(a)
        m.add(worn(cube(0.6, 5.3, 0.75, 0.06), 0.02, 2), GOLD, polar(r, a), (0, -math.degrees(a), 0), shade=1.2)
        m.add(lathe([(0.5, 0), (0.5, 0.3), (0.34, 0.5), (0.2, 1.1), (0, 1.5)], 8, wear=0), BRONZE, polar(r, a, 5.3), shade=1.2)
    for k in range(-3, 4):
        a = math.radians(180 + 5.6 * k)
        m.add(lathe([(0, -1.0 + 0.16 * abs(k)), (0.16, 0), (0, 0.1)], 6, wear=0), GOLD, polar(r, a, 5.15), shade=1.2)
    # 지느러미: 못을 박은 두꺼운 쇠판. 그을음이 앉은 채 붉게 달아 있다.
    m.add(slab((0.3, 0.12), (7.6, 0.12), (7.6, 2.9), (0.3, 3.4), -0.2, 0.2), IRON, shade=1.25)
    for x in (0.5, 2.3, 4.1, 5.9, 7.4):
        m.add(slab((x - 0.16, 0.1), (x + 0.16, 0.1), (x + 0.16, 3.46 - 0.07 * x), (x - 0.16, 3.48 - 0.07 * x), -0.34, 0.34), RUST, shade=1.5)
        for side in (-1, 1):
            m.add(rivets([(x, 0.5 + 0.55 * k, side * 0.35) for k in range(5)], 0.075, (0, 0, side)), GOLD, shade=1.2)
    m.add(beam((0.3, 3.42), (7.6, 2.92), 0.16, -0.26, 0.26), RUST, shade=1.4)
    m.add(lathe([(0, 0), (0.6, 0), (0.62, 0.3), (0.36, 0.5), (0.3, 3.0), (0.46, 3.2), (0.46, 3.5), (0, 3.8)], 12, wear=0.01), BRONZE, shade=0.9)


def forge(m):
    """화덕의 바닥. 지름 17.2의 둥근 돌바닥에 불길이 비치는 쇠살을 박았다. 원점은 윗면의 가운데다."""
    m.add(lathe([(0, -0.5), (8.4, -0.5), (8.4, -0.16), (0, -0.16)], 40, wear=0), DARK, shade=1.5)
    pave(m, [(1.0, 2.5, 8), (3.3, 5.2, 16), (6.0, 7.9, 24)], OLD, (0.9, 1.3))
    for r0, r1, n in ((2.5, 3.3, 22), (5.2, 6.0, 40)):
        for k in range(n):
            a = math.tau * k / n
            m.add(wedge(r0 + 0.04, r1 - 0.04, a, a + 0.55 * math.tau / n, -0.14, -0.02), IRON, shade=1.4)
    m.add(hoop([(7.9, -0.9), (8.75, -0.9), (8.8, -0.3), (8.75, 0.0), (7.9, 0.0)], 60), BRONZE, shade=0.8)
    m.add(lathe([(5.0, -30), (5.0, -8), (5.6, -6.5), (7.2, -3), (8.5, -1.4), (8.5, -0.9), (0, -0.9)], 16, wear=0), OLD, shade=0.7)
    for k in range(8):
        a = math.tau * k / 8
        m.add(slab((-0.8, -5.2), (0.8, -5.2), (0.8, -3.0), (-0.8, -3.0), 0, 0.3), IRON, polar(6.5, a), (0, 90 - math.degrees(a), 0), shade=1.3)


def ladle(m):
    """물로 들리는 다리. 원점은 굴대고 윗면이 y=0, -z로 25m다. 앞으로 뻗은 팔에 두레박이 달렸다."""
    n = 46
    for k in range(n):
        w = 25.0 / n
        m.add(worn(cube(5.0 + random.uniform(-0.16, 0.1), 0.16, w - 0.04, 0.02), 0.012, 2), OAK, (random.uniform(-0.05, 0.05), -0.16 - random.uniform(0, 0.012), -w * (k + 0.5)), shade=random.uniform(1.2, 1.75))
    for x in (-2.35, 2.35):
        m.add(cube(0.34, 0.5, 25.0, 0.04), IRON, (x, -0.66, -12.5), shade=1.3)
        m.add(cube(0.24, 0.3, 25.0, 0.04), OAK, (x * 1.06, 0, -12.5), shade=1.0)
        # 배를 받친 활
        m.add(tube([(x, -0.6, -1), (x, -2.6, -7), (x, -3.0, -13), (x, -2.2, -19), (x, -0.6, -24.6)], [0.16], 6, 4), RUST, shade=1.5)
        for z in (-4, -7, -10, -13, -16, -19, -22):
            m.add(tube([(x, -0.6, z), (x, -0.6 - 2.4 * math.sin(math.pi * -z / 25), z)], [0.09], 5, 1), RUST, shade=1.4)
    for z in range(2, 25, 4):
        m.add(rivets([(-2.5, 0.31, -z), (2.5, 0.31, -z)], 0.09, (0, 1, 0)), GOLD, shade=1.2)
    m.add(cube(5.2, 0.22, 0.3, 0.05), GOLD, (0, -0.2, -24.9), shade=1.2)
    # 고리를 단 기둥
    m.add(cube(0.3, 0.6, 0.3, 0.04), RUST, (2.3, 0, -13), shade=1.5)
    # 굴대와 두레박의 팔
    m.add(lathe([(0.5, -3.9), (0.5, 3.9)], 12, wear=0), BRONZE, (0, -0.35, 0), (0, 0, 90), shade=0.9)
    m.add(tube([(3.7, -0.35, 0), (4.6, -0.5, 1.0), (5.4, -1.2, 2.4)], [0.32, 0.24], 8, 4), IRON, shade=1.4)
    m.add(tube([(2.4, -0.4, -3.4), (4.0, -0.35, -0.4)], [0.2], 6, 1), IRON, shade=1.4)
    c = (5.4, -4.4, 2.4)
    for k in range(3):
        a = math.tau * k / 3
        m.add(tube([(5.4, -1.2, 2.4), (5.4 + 1.5 * math.cos(a), -2.6, 2.4 + 1.5 * math.sin(a))], [0.07], 5, 1), RUST, shade=1.5)
    m.add(lathe([(0, 0), (1.0, 0.05), (1.45, 0.6), (1.6, 1.6), (1.75, 1.9), (1.6, 1.95), (1.42, 1.6), (1.2, 0.7), (0, 0.4)], 24, wear=0.02), BRONZE, c, shade=0.95)
    for y in (0.65, 1.5):
        m.add(hoop([(1.45 + y / 12, y), (1.62 + y / 14, y + 0.05), (1.62 + y / 14, y + 0.17), (1.45 + y / 12, y + 0.2)], 24), GOLD, c, shade=1.0)


BUILD = [
    ("ArmsHub", hub, OPEN), ("ArmsBarrel", barrel, OPEN), ("ArmsGrate", grate, {"wall": False, "deep": 0.4}), ("ArmsPorch", porch, OPEN),
    ("ArmsCage", cage, OPEN), ("ArmsForge", forge, OPEN), ("ArmsLadle", ladle, {"wall": False, "deep": 0.5}),
]

if __name__ == "__main__":
    export(BUILD)
