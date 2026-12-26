"""긴 만찬장. 어둠 위에 놓인 두 식탁의 토막과 다리, 걸음이 들어 올리는 돌판, 사슬에 매달린 의자, 놋쇠 발자국, 잊힌 상차림을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/banquet.py -- \\
    game/assets/dressing/banquet.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다. 길이는 sim/src/throne/steps.rs의 수와 같아야 한다.
- 밟는 것은 모두 원점이 밟는 면의 가운데이고 길은 +x로 간다. 식탁은 8 × 5.2와 2 × 5.2, 돌판과 의자는 길이가 2, 골을 건너는 돌수레는 4다.
- 의자의 앞은 +z이고, 매단 사슬은 y 14의 축까지 닿는다. HangingChain은 원점에서 위로 1m씩 되풀이된다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import box, chain, cloth, hoop, loft, plank, rivets, rock, worn

OAK = (0x5A3C26, 0x4C3220, 0x664630, 0x54402E)
EDGE = (0x6E4C32, 0x7A5638)
PALE = (0x7C7670, 0x6E6A68, 0x88827A, 0x66625F)
MARBLE = (0x9A948C, 0x8E8882, 0xA69F92)
VELVET = (0x6A1E30, 0x5C1A2A, 0x74263A)
LINEN = (0x8E8474, 0x7E7668)
PEWTER = (0x7C8088, 0x6C7078)
RUST = IRON + (0x4A3A34,)
OLDGOLD = (0xA07C3E, 0x8E6C34)
SLATE = (0x2E2C34, 0x34323C, 0x28262E)
BONE = (0xB8AC94, 0xA89C84)
TALLOW = (0xCFC2A0, 0xC0B290)


def across(length, wide, thick, **how):
    """+z로 뻗은 판자. 가운데가 원점이고 밑면이 y=0이다."""
    bm = plank(length, wide, thick, **how)
    bm.transform(Matrix.Rotation(math.pi / 2, 4, "Y") @ Matrix.Translation((-length / 2, 0, 0)))
    return bm


# ---- 식탁

def stub(m):
    """골 사이에 섬처럼 남은 짧은 토막."""
    table(m, 2.0)


def table(m, long=8.0):
    """여덟 걸음을 받치는 식탁의 한 토막. 두꺼운 참나무 판을 쇠띠로 묶었다."""
    half = long / 2
    z, n = -2.36, 0
    while z < 2.3:
        wide = min(random.uniform(0.40, 0.62), 2.36 - z)
        cut = random.uniform(-0.6, 0.6) * half
        for a, b in ((-half, cut), (cut, half)):
            m.add(plank(b - a - 0.02, wide - 0.018, 0.26, 0.018, 0.010, 7), OAK, (a + 0.01, -0.262 + random.uniform(-0.006, 0.004), z + wide / 2), shade=random.uniform(0.86, 1.2))
        z += wide
    m.add(cube(long - 0.04, 0.66, 4.7, 0), OAK, (0, -0.96, 0), shade=0.5)
    for side in (-1, 1):
        # 닳은 턱과 그 밑의 깊은 쇠시리, 매달린 홍예 장식
        for k in range(int(half)):
            m.add(box(1.985, 0.34, 0.27, 0.05, 0.014, 5), EDGE, (1 - half + 2 * k, -0.345, side * 2.465), shade=random.uniform(0.9, 1.15))
        for y, d, out, tone in ((-0.46, 0.12, 2.52, 1.0), (-0.86, 0.40, 2.40, 0.8), (-1.02, 0.14, 2.50, 1.1)):
            m.add(cube(long - 0.02, d, 0.16, 0.025), EDGE, (0, y, side * (out - 0.06)), shade=tone)
        for k in range(int(long)):
            x = 0.5 - half + k
            m.add(mould([(px + x, y) for px, y in arch(0.40, -0.86, -0.72, 0.50, 4)], [(-0.02, 0.0), (-0.02, 0.07), (0.05, 0.07), (0.05, 0.0)]), OLDGOLD, (0, 0, side * 2.42), (0, 0 if side > 0 else 180, 0), shade=0.85)
        for x in ((0.04 - half, 0.0, half - 0.04) if long > 4 else (0.04 - half, half - 0.04)):
            m.add(cube(0.20, 0.74, 0.05, 0.012), RUST, (x, -0.80, side * 2.60))
            m.add(rivets([(x, y, side * 2.625) for y in (-0.68, -0.44, -0.2)], 0.035, (0, 0, side)), RUST)
    for x in ((0.04 - half, 0.0, half - 0.04) if long > 4 else (0.04 - half, half - 0.04)):
        for side in (-1, 1):
            m.add(cube(0.18, 0.035, 1.05, 0.01), RUST, (x, -0.012, side * 2.06))
            m.add(rivets([(x, 0.022, side * z) for z in (1.66, 2.0, 2.4)], 0.035, (0, 1, 0)), RUST)


def splinters(m):
    """식탁이 부러진 자리. 원점은 끊긴 면의 윗면 가운데이고 +x로 비어져 나온다. 놓일 바닥보다 낮은 데에만 있다."""
    z = -2.5
    while z < 2.4:
        wide = random.uniform(0.16, 0.42)
        for y in (-0.62, -0.86):
            long = random.uniform(0.15, 1.05)
            t = wide / 2
            tip = random.uniform(-t, t)
            m.add(bent([(-0.3, 0, -t), (-0.3, 0, t), (-0.3, 0.2, t), (-0.3, 0.2, -t), (long * 0.5, 0.02, t * 0.8), (long * 0.5, 0.18, t * 0.8), (long * 0.6, 0.02, -t * 0.7), (long * 0.6, 0.18, -t * 0.7), (long, 0.08, tip)],
                       [(0, 1, 2, 3), (1, 4, 5, 2), (3, 7, 6, 0), (2, 5, 7, 3), (0, 6, 4, 1), (4, 8, 5), (5, 8, 7), (7, 8, 6), (6, 8, 4)]), EDGE, (0, y - 0.04, z + t), (0, random.uniform(-8, 8), random.uniform(-14, 6)), shade=random.uniform(0.8, 1.3))
        z += wide


def leg(m):
    """식탁의 다리. 윗면이 원점이고 어둠 속으로 17m 내려간다."""
    shape = [(0.52, -17), (0.52, -13.2), (0.70, -13.0), (0.70, -12.6), (0.46, -12.3), (0.50, -11.0), (0.72, -9.4), (0.86, -7.8), (0.80, -6.7), (0.52, -5.9), (0.44, -5.5), (0.66, -5.3), (0.66, -5.0), (0.44, -4.8), (0.40, -3.6), (0.52, -2.5), (0.78, -1.7), (0.92, -1.2), (0.74, -0.8)]
    m.add(worn(lathe(shape, 16, wear=0), 0.02, 2.0), OAK, shade=1.1)
    m.add(cube(1.9, 0.8, 1.9, 0.08), EDGE, (0, -0.8, 0))
    for r, y in ((0.71, -5.15), (0.75, -12.8), (0.88, -7.7)):
        m.add(hoop(r - 0.02, 0.22, 0.05, 16, 0), RUST, (0, y, 0))
    for k in range(8):
        a = math.tau * k / 8
        m.add(tube([(0.80 * math.cos(a), -1.75, 0.80 * math.sin(a)), (0.98 * math.cos(a), -1.3, 0.98 * math.sin(a)), (0.80 * math.cos(a), -0.86, 0.80 * math.sin(a))], [0.05, 0.12, 0.05], 5, 2), EDGE)


# ---- 1P의 걸음이 들어 올리는 돌판

def leaf_stone(m):
    """둘레를 새긴 돌판과 그것을 밀어 올리는 다발기둥."""
    m.add(cube(1.90, 0.5, 5.06, 0), PALE, (0, -0.6, 0), shade=0.6)
    for z, d in ((-1.86, 1.36), (-0.42, 1.44), (1.02, 1.40), (2.16, 0.84)):
        m.add(box(1.72, 0.22, d - 0.02, 0.025, 0.010, 4), MARBLE, (0, -0.235 + random.uniform(-0.006, 0.004), z), shade=random.uniform(0.86, 1.1))
    for side in (-1, 1):
        m.add(box(0.125, 0.30, 5.18, 0.03, 0.008, 8), PALE, (side * 0.925, -0.30, 0), shade=1.12)
        for k in range(1):
            m.add(box(1.72, 0.30, 0.14, 0.03, 0.006, 3), PALE, (0, -0.30, side * 2.52), shade=1.12)
        # 옆에 새긴 잎과 쇠시리
        m.add(cube(1.96, 0.12, 0.12, 0.03), PALE, (0, -0.80, side * 2.53))
        for x in (-0.66, -0.22, 0.22, 0.66):
            m.add(bar(foils(x, -0.53, 0.17, 4, 0.44, 3, 45), 0.04, 0.0, 0.05, True), PALE, (0, 0, side * 2.53), (0, 0 if side > 0 else 180, 0), shade=1.15)
    for k in range(5):
        w = 1.86 - 0.17 * k
        m.add(cube(w, 0.32, 4.2 - 0.62 * k, 0.05), PALE if k % 2 else MARBLE, (0, -1.1 - 0.32 * k, 0), shade=0.9)
    y = -2.7
    while y > -14:
        tall = random.uniform(0.8, 1.2)
        m.add(worn(lathe([(0.60, y - tall + 0.012), (0.63, y - tall + 0.05), (0.63, y - 0.05), (0.60, y)], 10, wear=0), 0.012), PALE, (random.uniform(-0.02, 0.02), 0, random.uniform(-0.02, 0.02)), (0, random.uniform(0, 30), 0), shade=random.uniform(0.8, 1.05))
        y -= tall
    for k in range(4):
        a = math.radians(45 + 90 * k)
        m.add(lathe([(0.17, -14), (0.17, -3.1), (0.26, -3.0), (0.18, -2.9), (0.32, -2.6)], 7, wear=0), MARBLE, (0.62 * math.cos(a), 0, 0.62 * math.sin(a)))


# ---- 골을 건너는 돌수레와, 판이 가는 길을 보이는 쇠길

def sled(m):
    """길이 4의 돌판. 밑의 쇠바퀴가 양옆의 쇠길을 탄다."""
    m.add(cube(3.88, 0.42, 4.9, 0), PALE, (0, -0.52, 0), shade=0.6)
    for x in (-1.24, 0.0, 1.24):
        for z, d in ((-1.62, 1.50), (0.0, 1.66), (1.62, 1.50)):
            m.add(box(1.20, 0.22, d - 0.02, 0.03, 0.010, 4), MARBLE, (x, -0.235 + random.uniform(-0.006, 0.004), z), shade=random.uniform(0.86, 1.1))
    for side in (-1, 1):
        m.add(box(0.13, 0.34, 5.18, 0.03, 0.008, 8), PALE, (side * 1.93, -0.34, 0), shade=1.15)
        m.add(box(3.72, 0.34, 0.16, 0.03, 0.006, 6), PALE, (0, -0.34, side * 2.51), shade=1.15)
        m.add(cube(3.96, 0.13, 0.14, 0.03), PALE, (0, -0.76, side * 2.51))
        # 앞뒤에는 놋쇠 갈고리, 옆에는 바퀴
        for z in (-1.7, 1.7):
            m.add(tube([(side * 1.96, -0.2, z), (side * 2.12, -0.45, z), (side * 1.96, -0.72, z)], 0.05, 6, 3), OLDGOLD)
        for x in (-1.45, 1.45):
            m.add(lathe([(0, 0), (0.34, 0.0), (0.42, 0.03), (0.42, 0.13), (0.34, 0.16), (0.12, 0.18), (0.10, 0.26), (0, 0.27)], 16, wear=0.004), RUST, (x, -0.42, side * 2.62), (90 * side, 0, 0), shade=1.3)
        for x in (-0.55, 0.0, 0.55):
            m.add(bar(foils(x, -0.52, 0.17, 4, 0.44, 3, 45), 0.04, 0.0, 0.05, True), OLDGOLD, (0, 0, side * 2.60), (0, 0 if side > 0 else 180, 0))


def rail(m):
    """쇠길 2m. 원점은 길의 윗면이고 +x로 이어진다."""
    m.add(cube(1.99, 0.09, 0.16, 0.015), RUST, (0, -0.09, 0), shade=1.5)
    m.add(cube(1.99, 0.20, 0.06, 0), RUST, (0, -0.27, 0))
    m.add(cube(1.99, 0.06, 0.20, 0.01), RUST, (0, -0.32, 0), shade=1.2)
    for x in (-0.5, 0.5):
        m.add(lathe([(0.05, 0), (0.04, 0.03), (0, 0.045)], 6, wear=0), OLDGOLD, (x, 0.0, 0))


# ---- 2P의 걸음이 줄 세우는 의자

SOUTH, NORTH = 2.6, -1.9
BEHIND = NORTH - 0.44


def swing_chair(m):
    """사슬에 매달린 거인의 의자. 앉는 자리의 앞에 발판을 이어 붙여 한 줄로 늘어서면 길이 된다. 등받이는 북쪽이다."""
    # 앉는 자리: 쇠틀에 낀 벨벳
    m.add(cube(1.96, 0.30, 4.44, 0.04), OAK, (0, -0.42, 0.35), shade=0.75)
    m.add(box(1.62, 0.16, 1.86, 0.07, 0.010, 4), VELVET, (0, -0.145, NORTH + 1.12), shade=1.2)
    for x in (-0.90, 0.90):
        m.add(box(0.17, 0.20, 2.16, 0.03, 0.008, 5), EDGE, (x, -0.20, NORTH + 1.10))
        m.add(rivets([(x * 0.86, 0.012, NORTH + 0.3 + 0.27 * k) for k in range(7)], 0.026, (0, 1, 0)), OLDGOLD)
    m.add(box(1.96, 0.20, 0.17, 0.03, 0.006, 3), EDGE, (0, -0.20, NORTH + 2.16))
    # 발판
    z = NORTH + 2.26
    while z < SOUTH - 0.3:
        m.add(plank(1.94, 0.33, 0.13, 0.015, 0.008, 5), OAK, (-0.97, -0.137 + random.uniform(-0.005, 0.005), z + 0.17), shade=random.uniform(0.95, 1.25))
        z += 0.345
    m.add(box(1.98, 0.24, SOUTH - z, 0.03, 0.008, 4), EDGE, (0, -0.24, (z + SOUTH) / 2), shade=1.1)
    # 등받이: 뾰족한 틀과 벨벳, 세 잎 장식. 발에 부딪히는 1.7m까지는 꽉 찼다.
    back = NORTH - 0.15
    path = arch(0.72, 0.0, 1.75, 1.10, 7)
    m.add(solidback(path), VELVET, (0, 0, back), shade=1.15)
    for turn in (0, 180):
        m.add(mould(path, [(-0.09, 0.02), (-0.07, 0.13), (0.0, 0.16), (0.07, 0.11), (0.09, 0.0)]), EDGE, (0, 0, back), (0, turn, 0), shade=1.2)
        m.add(bar(foils(0, 1.95, 0.32, 3, 0.5, 4), 0.06, 0.05, 0.10, True), OLDGOLD, (0, 0, back), (0, turn, 0))
        for x in (-0.36, 0.0, 0.36):
            for y in (0.36, 0.86, 1.36):
                m.add(lathe([(0.035, 0), (0, 0.03)], 6, wear=0), OLDGOLD, (x, y, back + (0.06 if turn == 0 else -0.06)), (90 if turn == 0 else -90, 0, 0))
    for x in (-0.86, 0.86):
        m.add(cube(0.20, 2.6, 0.22, 0.03), OAK, (x, -0.4, back), shade=1.1)
        m.add(lathe([(0.13, 2.2), (0.16, 2.28), (0.09, 2.36), (0.15, 2.5), (0.12, 2.66), (0.0, 2.95)], 8, wear=0), OLDGOLD, (x, 0, back))
    finial(m, (0, 2.62, back), 0.75, OLDGOLD)
    # 받치는 쇠틀과 네 가닥 사슬
    for x in (-0.80, 0.80):
        m.add(cube(0.12, 0.12, 4.7, 0.02), RUST, (x, -0.55, 0.35))
        m.add(tube([(x, -0.5, NORTH + 0.1), (x * 0.9, -1.0, 0.0), (x * 0.4, -1.25, 0.6), (x * 0.9, -1.0, 1.4), (x, -0.5, SOUTH - 0.1)], 0.05, 6, 4), RUST)
        # 사슬은 등받이 뒤에만 있다. 앞에 걸면 뒤에서 보는 화면에서 앉는 자리를 걷는 사람을 가린다.
        m.add(hoop(0.08, 0.05, 0.03, 8, 0), RUST, (x, -0.44, NORTH - 0.40), (90, 0, 0))
        m.add(chain([(x, -0.4, BEHIND), (x * 0.2, 4.7, BEHIND)], 0.34, 0.03, 4), RUST, shade=1.35)
    m.add(hoop(0.18, 0.14, 0.07, 12, 0), RUST, (0, 4.75, BEHIND), shade=1.3)
    m.add(tube([(-0.2, 4.8, BEHIND), (0, 5.2, BEHIND), (0.2, 4.8, BEHIND)], 0.05, 6, 3), RUST, shade=1.3)
    m.add(chain([(0, 5.2, BEHIND), (0, 13.6, BEHIND)], 0.40, 0.034, 4), RUST, shade=1.3)
    # 축에서 북쪽으로 뻗어 사슬을 거는 쇠팔
    m.add(tube([(0, 14.0, 0.25), (0, 14.1, -1.0), (0, 13.65, BEHIND)], [0.16, 0.13, 0.08], 8, 4), RUST, shade=1.2)
    m.add(tube([(0, 14.0, 0.0), (0, 13.3, -0.9), (0, 13.75, BEHIND + 0.2)], 0.06, 6, 4), RUST, shade=1.2)
    m.add(lathe([(0.26, 13.7), (0.32, 13.85), (0.32, 14.15), (0.2, 14.35)], 10, wear=0), RUST, shade=1.2)

def solidback(path):
    """등받이의 판. 앞뒤가 모두 보인다."""
    n = len(path)
    points = [(x, y, z) for z in (0.05, -0.05) for x, y in path]
    return bent(points, [tuple(range(n))[::-1], tuple(range(n, 2 * n))])


def hanging_chain(m):
    """축에서 천장까지 잇는 사슬 1m."""
    m.add(chain([(0, 0, 0), (0, 0.98, 0)], 0.40, 0.034, 3), RUST, shade=1.3)


# ---- 발자국을 박은 길. 한 칸은 1.6 × 2.6이고, 게임이 조각의 길이 2에 맞춰 늘인다.

def tile(m):
    """어두운 돌에 놋쇠 테를 두른 판. 발자국은 따로 얹는다."""
    m.add(box(1.50, 0.05, 2.44, 0.012, 0.0, 2), SLATE, (0, -0.02, 0))
    for side in (-1, 1):
        m.add(cube(1.60, 0.065, 0.085, 0.015), GOLD, (0, -0.02, side * 1.255), shade=1.1)
        m.add(cube(0.05, 0.06, 2.44, 0.012), GOLD, (side * 0.775, -0.02, 0), shade=0.9)
        for x in (-0.6, 0.6):
            m.add(lathe([(0.05, 0), (0.04, 0.02), (0, 0.03)], 8, wear=0), GOLD, (x, 0.03, side * 1.05))


def flat(outline, high=0.022):
    """(x, z) 윤곽을 두께 있게 눕힌다."""
    n = len(outline)
    area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1]))
    if area > 0:
        outline = outline[::-1]
    points = [(x, y, z) for y in (0, high) for x, z in outline]
    return bent(points, [tuple(range(n, 2 * n))] + [((k + 1) % n, k, n + k, n + (k + 1) % n)[::-1] for k in range(n)][::-1])


def outline(rows):
    """(x, 안쪽 z, 바깥쪽 z)를 뒤꿈치에서 발끝까지 적은 발의 윤곽."""
    return [(x, a) for x, a, _ in rows] + [(x, b) for x, _, b in rows[::-1]]


def boot(m):
    """무거운 장화 한 짝. 넓은 굽과 못 박힌 밑창이 떨어져 있다. 발끝이 +x다."""
    m.add(flat(outline([(-0.40, -0.10, 0.10), (-0.37, -0.15, 0.15), (-0.20, -0.17, 0.17), (-0.17, -0.17, 0.17)])), (0xFFFFFF,))
    for a, b, w, v in ((-0.12, -0.03, 0.14, 0.15), (0.00, 0.09, 0.16, 0.18), (0.12, 0.21, 0.18, 0.20), (0.24, 0.32, 0.18, 0.18)):
        m.add(flat([(a, -w), (b, -v), (b, v), (a, w)]), (0xFFFFFF,))
    m.add(flat([(0.35, -0.16), (0.43, -0.10), (0.46, 0.0), (0.43, 0.10), (0.35, 0.16)]), (0xFFFFFF,))


def slipper(m):
    """가벼운 덧신 한 짝. 갸름한 앞창과 작은 뒤꿈치다. 발끝이 +x다."""
    ring = [(-0.27 + 0.075 * math.cos(math.tau * k / 12), 0.07 * math.sin(math.tau * k / 12)) for k in range(12)]
    m.add(flat(ring), (0xFFFFFF,))
    m.add(flat(outline([(-0.13, -0.03, 0.03), (-0.04, -0.06, 0.06), (0.08, -0.105, 0.10), (0.18, -0.11, 0.10), (0.27, -0.07, 0.07), (0.36, 0.0, 0.01)])), (0xFFFFFF,))


# ---- 잊힌 상차림. 거인의 것이라 사람만 하다.

def trencher(m):
    """백랍 접시와 뼈, 나이프. 길이가 1.9쯤이고 +x로 늘어놓았다."""
    m.add(worn(lathe([(0.30, 0.0), (0.36, 0.03), (0.50, 0.07), (0.52, 0.10), (0.48, 0.10), (0.36, 0.055), (0.33, 0.06), (0.31, 0.05), (0, 0.05)], 20, wear=0.004), 0.02), PEWTER, shade=0.62)
    m.add(hoop(0.475, 0.035, 0.03, 20, 0), OLDGOLD, (0, 0.105, 0), shade=0.8)
    # 말라붙은 것들
    for x, z, size in ((0.05, 0.12, 0.16), (-0.16, -0.12, 0.12), (0.18, -0.14, 0.10)):
        m.add(worn(lathe([(size, 0.0), (size * 0.8, size * 0.35), (0, size * 0.5)], 8, wear=0), 0.03, 3.0), (0x3A2620, 0x4A3028), (x, 0.045, z))
    m.add(tube([(-0.24, 0.13, -0.1), (0.0, 0.15, 0.0), (0.22, 0.12, 0.13)], [0.06, 0.035, 0.05], 6, 3), BONE)
    m.add(tube([(-0.1, 0.10, 0.2), (0.05, 0.11, 0.05), (0.14, 0.10, -0.2)], [0.05, 0.03, 0.045], 6, 3), BONE)
    m.add(plank(0.62, 0.10, 0.02, 0.006, 0.0, 2), PEWTER, (0.74, 0.0, 0.05), (0, 84, 0), shade=1.4)
    m.add(tube([(0.76, 0.04, 0.08), (0.79, 0.04, 0.42)], [0.045, 0.055], 7, 1), OAK)
    m.add(lathe([(0.12, 0), (0.12, 0.10), (0.10, 0.22), (0.06, 0.24)], 10, wear=0.008), TALLOW, (-0.78, 0, -0.08))


def goblet(m):
    """넘어진 큰 잔과 마른 포도주 자국."""
    cup = [(0.0, 0.0), (0.24, 0.0), (0.24, 0.04), (0.06, 0.10), (0.05, 0.40), (0.09, 0.44), (0.05, 0.48), (0.16, 0.58), (0.25, 0.76), (0.27, 1.02), (0.24, 1.02), (0.20, 0.76), (0.0, 0.62)]
    m.add(lathe(cup, 14, wear=0.004), OLDGOLD, (-0.45, 0.25, 0), (6, 0, -86), shade=1.15)
    pool = [(0.34 * (1 + 0.25 * math.sin(3 * a + 1)) * math.cos(a) * 1.4, 0.34 * (1 + 0.2 * math.sin(5 * a)) * math.sin(a)) for a in (math.tau * k / 18 for k in range(18))]
    m.add(flat(pool, 0.008), (0x3A1018,), (0.85, 0.0, 0.1))


def tapers(m):
    """녹아 붙은 굵은 초 다섯. 불꽃은 게임이 그린다."""
    m.add(worn(lathe([(0.50, 0), (0.46, 0.05), (0.30, 0.08), (0, 0.09)], 16, wear=0), 0.05, 5.0), TALLOW, shade=0.9)
    for x, z, r, h in TAPERS:
        m.add(worn(lathe([(r * 1.35, 0.03), (r * 1.05, 0.12), (r, 0.3 * h), (r, h - 0.05), (r * 0.9, h), (r * 0.5, h - 0.04), (0, h - 0.05)], 10, wear=0), 0.014), TALLOW, (x, 0, z), shade=random.uniform(0.92, 1.08))
        for k in range(3):
            a = random.uniform(0, math.tau)
            m.add(tube([(x + r * math.cos(a), h - 0.03, z + r * math.sin(a)), (x + r * 1.12 * math.cos(a), h * 0.6, z + r * 1.12 * math.sin(a)), (x + r * 1.1 * math.cos(a), h * random.uniform(0.2, 0.45), z + r * 1.1 * math.sin(a))], [0.03, 0.022, 0.034], 5, 2), TALLOW)


TAPERS = ((0.0, 0.0, 0.12, 0.92), (0.26, 0.10, 0.09, 0.56), (-0.24, 0.13, 0.10, 0.70), (0.08, -0.26, 0.08, 0.38), (-0.15, -0.21, 0.07, 0.48))


def linen(m):
    """식탁의 옆으로 흘러내린 찢어진 식탁보. 원점은 턱의 윗모서리이고 +z가 바깥이다. 폭 4."""
    bm = cloth(4.0, 3.4, 7, 0.13, (42, 12), 0.25)
    bm.verts.ensure_lookup_table()
    for v in bm.verts:
        t = -v.co.y / 3.4
        tear = 0.55 + 0.45 * noise.noise(Vector((v.co.x * 0.9, 3.0, 0))) + 0.25 * noise.noise(Vector((v.co.x * 3.1, 7.0, 0)))
        v.co.y *= max(tear, 0.2)
        v.co.z += 0.10 + 0.04 * t
    m.add(bm, LINEN, shade=1.1)
    m.add(bent([(-2, 0.012, -0.72), (2, 0.012, -0.55), (2, 0.015, 0.08), (-2, 0.015, 0.08)], [(3, 2, 1, 0)]), LINEN, shade=1.15)


# ---- 아직 오지 않은 바닥의 넋. 게임이 연기 같은 빛으로만 그리므로 결이 없고, 가볍게 짓는다.

def shard(m, x, y, z, wide, tilt):
    """허공에 기울어 뜬 돌조각. 밟는 높이보다 한참 밑이라 바닥으로 이어져 보이지 않는다."""
    ring = [(wide * random.uniform(0.40, 0.58) * math.cos(a), wide * random.uniform(0.32, 0.46) * math.sin(a)) for a in (math.tau * k / 7 for k in range(7))]
    m.add(loft([[(px * k, h, pz * k) for px, pz in ring[::-1]] for h, k in ((-0.16, 0.7), (0.0, 1.0))], 0.02), (0xFFFFFF,), (x, y, z), tilt)


def phantom_leaf(m):
    """흩어져 떠 있는 돌판의 조각. 사이로 골이 훤히 보여, 디딜 수 있는 판으로 보이지 않는다."""
    for x, y, z, wide, tilt in ((-0.35, -0.55, -1.85, 1.05, (16, 20, -14)), (0.42, -0.80, -0.50, 0.85, (-20, 75, 10)), (-0.38, -0.60, 0.85, 0.95, (10, 140, 22)), (0.35, -0.70, 2.05, 1.0, (-15, 200, -18))):
        shard(m, x, y, z, wide, tilt)
    for x, y, z, wide in ((0.5, -1.25, -1.3, 0.34), (-0.6, -1.45, -0.2, 0.28), (0.3, -1.35, 1.2, 0.30), (-0.5, -1.20, 1.9, 0.26)):
        shard(m, x, y, z, wide, (30, 90 * z, 25))


def phantom_chair(m):
    """사슬에 매달려 올 의자. 뾰족한 등받이가 서고, 앉는 자리는 흩어진 널 몇 장뿐이다. 놓이는 자리는 SwingChair와 같다."""
    back = NORTH - 0.15
    for x, y, z, long, tilt in ((0.1, -0.50, -1.35, 1.5, (8, 6, -10)), (-0.15, -0.75, -0.10, 1.3, (-14, -9, 8)), (0.15, -0.60, 1.15, 1.45, (12, 5, 9)), (-0.1, -0.80, 2.30, 1.2, (-10, -7, -12))):
        m.add(box(long, 0.10, 0.42, 0.03, 0.02, 3), (0xFFFFFF,), (x, y, z), tilt)
    path = arch(0.72, 0.0, 1.75, 1.10, 4)
    for turn in (0, 180):
        m.add(mould(path, [(-0.09, 0.02), (0.0, 0.14), (0.09, 0.0)]), (0xFFFFFF,), (0, 0, back), (0, turn, 0))
    m.add(loft([[(x, y, z) for x, y in path] for z in (-0.05, 0.05)]), (0xFFFFFF,), (0, 0, back))
    for x in (-0.86, 0.86):
        m.add(cube(0.18, 2.6, 0.18, 0.03), (0xFFFFFF,), (x, -0.4, back))


# ---- 마지막 문의 촛대

HERSE = (3.3, 2.3, 3.6)


def herse(m):
    """마지막 문을 두른 쇠활의 촛대. 일곱 초를 하나씩 끄는 밤의 것이다. 원점은 문턱이고 앞이 +z다. 초의 자리는 spire.rs의 `wick`과 같다."""
    far, low, out = HERSE
    for r, thick in ((far, 0.055), (far - 0.24, 0.030)):
        m.add(tube([(-r, 0.0, 0), (-r, low, 0)] + [(x, y, 0) for x, y in arc(0, low, r, 180, 0, 30)][1:] + [(r, 0.0, 0)], thick, 6, 1), IRON)
    for k in range(-3, 4):
        s, c = math.sin(k * 0.5), math.cos(k * 0.5)
        x, y = s * out, low + c * out
        m.add(tube([(s * far, low + c * far, 0), (s * (far + 0.18), low + c * far - 0.05, 0.02), (x, y, 0)], [0.045, 0.035, 0.05], 6, 3), IRON)
        m.add(lathe([(0.05, -0.06), (0.13, 0.0), (0.23, 0.03), (0.25, 0.08), (0.21, 0.06), (0.0, 0.05)], 12, wear=0), OLDGOLD, (x, y, 0))
        m.add(worn(lathe([(0.17, 0.05), (0.14, 0.12), (0.125, 0.40), (0.135, 0.52), (0.09, 0.55), (0.05, 0.51), (0.0, 0.50)], 10, wear=0), 0.012), TALLOW, (x, y, 0))
        for n in range(3):
            a = k + n * 2.2
            px, pz = math.cos(a) * 0.13, math.sin(a) * 0.13
            m.add(tube([(x + px, y + 0.51, pz), (x + px * 1.1, y + 0.36, pz * 1.1), (x + px * 1.12, y + 0.20 + 0.05 * n, pz * 1.12)], [0.03, 0.022, 0.034], 5, 2), TALLOW)
        m.add(tube([(x, y + 0.50, 0), (x + 0.01, y + 0.62, 0)], 0.012, 4, 1), SLATE)
    for k in range(-3, 3):
        # 초 사이마다 가시가 돋고, 두 활은 징으로 물린다.
        a = (k + 0.5) * 0.5
        s, c = math.sin(a), math.cos(a)
        m.add(lathe([(0.06, 0.0), (0.045, 0.06), (0.0, 0.34)], 5, wear=0), IRON, (s * far, low + c * far, 0), (0, 0, -math.degrees(a)))
        m.add(lathe([(0.0, -0.03), (0.035, 0.0), (0.035, 0.20), (0.0, 0.23)], 5, wear=0), OLDGOLD, (s * (far - 0.22), low + c * (far - 0.22), 0), (0, 0, -math.degrees(a)))
    for side in (-1, 1):
        x = side * (far - 0.12)
        m.add(lathe([(0.30, 0.0), (0.30, 0.06), (0.16, 0.12), (0.12, 0.26), (0.0, 0.26)], 10, wear=0), IRON, (x, 0, 0))
        for y in (1.2, low):
            # 문설주에 물린 버팀쇠
            m.add(tube([(x, y, 0), (side * 2.6, y + 0.10, -0.05), (side * 2.05, y, -0.10)], 0.04, 6, 3), IRON)
            m.add(tube([(side * 2.7, y + 0.08, 0), (side * 2.55, y + 0.34, 0), (side * 2.80, y + 0.42, 0), (side * 2.86, y + 0.26, 0), (side * 2.74, y + 0.24, 0)], [0.035, 0.03, 0.026, 0.022, 0.03], 5, 3), IRON)
            m.add(lathe([(0.08, -0.05), (0.10, 0.0), (0.08, 0.05)], 8, wear=0), OLDGOLD, (x, y, 0))


OPEN = {"wall": False, "deep": 0.9}
FLAT = {"wall": False, "deep": 0.2}
BUILD = [
    ("BanquetTable", table, OPEN), ("BanquetBreak", splinters, OPEN), ("BanquetStub", stub, OPEN), ("BanquetLeg", leg, OPEN), ("BanquetLinen", linen, OPEN),
    ("StoneLeaf", leaf_stone, OPEN), ("SwingChair", swing_chair, {"wall": False, "deep": 0.5}), ("HangingChain", hanging_chain, FLAT),
    ("StoneSled", sled, OPEN), ("GulfRail", rail, FLAT),
    ("PrintTile", tile, FLAT), ("PrintBoot", boot, {"glow": True}), ("PrintSlipper", slipper, {"glow": True}),
    ("Trencher", trencher, FLAT), ("FallenGoblet", goblet, FLAT), ("Tapers", tapers, FLAT),
    ("PhantomLeaf", phantom_leaf, {"glow": True}), ("PhantomChair", phantom_chair, {"glow": True}),
    ("HushHerse", herse, FLAT),
]

if __name__ == "__main__":
    export(BUILD)
