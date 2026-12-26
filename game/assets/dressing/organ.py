"""오르간 계단. 어둠에서 솟은 거대한 오르간과, 그것을 감아 오르는 계단의 조각, 걸음이 밀어내는 돌판과 눕히는 건반, 심장의 풀무, 연주대를 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/organ.py -- \\
    game/assets/dressing/organ.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다. 길이는 sim/src/throne/organ.rs의 수와 같아야 한다.
- 둥근 토막은 원점이 오르간의 축이고 +x를 가운데로 22.5도(문은 45도)를 차지한다. 게임은 축에 놓고 돌리기만 한다. 배와 바닥의 원점은 발치(y 0), 관과 문은 심장의 높이(y 12), 지붕은 지붕의 높이(y 24)다.
- 계단의 조각은 원점이 밟는 면의 가운데이고 오르는 쪽이 +x, 오르간 쪽이 +z다. 바깥이 넓은 쐐기라 이어 놓으면 틈이 없다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
import theatre
from kit import box, hoop, plank, rivets, rock, solid, worn
from theatre import at, curb, sweep

HALF = theatre.HALF = 11.25
ROUND, DEEP, THICK = 64 / math.tau, 2.1, 0.45
CASE = 7.9
OAK = (0x4A3020, 0x3E281A, 0x563A26, 0x463222)
EDGE = (0x6A4830, 0x765236)
PALE = (0x7C7670, 0x6E6A68, 0x88827A, 0x66625F)
MARBLE = (0x9A948C, 0x8E8882, 0xA69F92)
RUST = IRON + (0x4A3A34,)
OLDGOLD = (0xA07C3E, 0x8E6C34)
TIN = (0x8C8E92, 0x7C8086, 0x9A9A98)
COPPER = (0x8A5A3C, 0x7A4E36)
BONE = (0xC2B698, 0xB2A588, 0xCABFA4)
EBONY = (0x241E20, 0x1C181C)
LEATHER = (0x4C2E22, 0x583628)


def wedge(z, trim=0.0):
    """축에서 ROUND - z만큼 떨어진 데서 조각의 반폭."""
    return (ROUND - z) * math.tan(math.radians(5.625)) - trim


def prism(low, high, y, trim=0.0, bevel=0.0):
    """z의 [처음, 끝]과 y의 [처음, 끝]을 채운 쐐기."""
    a, b = wedge(low, trim), wedge(high, trim)
    points = [(sx * w, yy, z) for yy in y for w, z, sx in ((a, low, -1), (a, low, 1), (b, high, 1), (b, high, -1))]
    return solid(points, [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], bevel, 1)


# ---- 계단의 조각

def step(m):
    """처음부터 놓인 계단. 닳은 돌판과 오르간의 배에 박힌 까치발이다."""
    cuts = (-DEEP + 0.28, -0.72, 0.66, DEEP)
    for a, b in zip(cuts, cuts[1:]):
        m.add(prism(a + 0.012, b - 0.012, (-0.26, random.uniform(-0.012, 0.0)), 0.012, 0.02), MARBLE, shade=random.uniform(0.82, 1.05))
    m.add(prism(-DEEP, -DEEP + 0.28, (-0.36, 0.0), 0.006, 0.03), PALE, shade=1.15)
    m.add(prism(-DEEP + 0.08, DEEP, (-THICK - 0.05, -0.26), 0.03), PALE, shade=0.7)
    # 바깥 턱 밑의 쇠시리와 이빨
    m.add(prism(-DEEP - 0.04, -DEEP + 0.16, (-0.50, -0.38), 0.0), PALE)
    for x in (-0.75, -0.25, 0.25, 0.75):
        m.add(cube(0.20, 0.2, 0.2, 0.02), PALE, (x, -0.68, -DEEP + 0.14))
    for k in range(4):
        long = 3.7 - 0.85 * k
        m.add(cube(0.62 - 0.06 * k, 0.36, long, 0.05), PALE if k % 2 else BRICK, (0, -0.84 - 0.36 * k, DEEP - long / 2), shade=0.9 - 0.05 * k)


def tongue(m):
    """1P의 걸음이 오르간의 배에서 밀어내는 돌판. 들어가 있을 때는 바깥의 새긴 머리만 보인다."""
    m.add(prism(-DEEP + 0.3, DEEP, (-THICK, -0.2), 0.04), PALE, shade=1.4)
    cuts = (-DEEP + 0.34, -0.80, 0.62, DEEP)
    for a, b in zip(cuts, cuts[1:]):
        m.add(prism(a + 0.012, b - 0.012, (-0.24, random.uniform(-0.008, 0.0)), 0.13, 0.022), MARBLE, shade=random.uniform(0.95, 1.15))
    for side in (-1, 1):
        a, b = wedge(-DEEP + 0.34), wedge(DEEP)
        m.add(solid([(side * (w - t), y, z) for y in (-0.36, 0.0) for w, z, t in ((a, -DEEP + 0.34, 0.01), (a, -DEEP + 0.34, 0.12), (b, DEEP, 0.12), (b, DEEP, 0.01))], [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], 0.012, 1), PALE, shade=1.2)
    # 머리돌
    m.add(prism(-DEEP, -DEEP + 0.36, (-0.62, 0.0), 0.012, 0.035), MARBLE, shade=1.15)
    m.add(prism(-DEEP - 0.05, -DEEP + 0.1, (-0.10, -0.02), 0.03, 0.02), PALE, shade=1.25)
    for x in (-0.72, 0.0, 0.72):
        m.add(bar(foils(0, 0, 0.2, 4, 0.5, 3, 45), 0.045, 0.0, 0.05, True), PALE, (x, -0.36, -DEEP - 0.0), (0, 180, 0), shade=1.3)
    # 윗바퀴에서는 건반처럼 서 있다가 누우므로 밑면도 새긴다.
    for z in (-1.0, 0.1, 1.2):
        for side in (-1, 1):
            m.add(bar(foils(0, 0, 0.3, 4, 0.5, 4, 45), 0.05, 0.0, 0.05, True), OLDGOLD, (side * wedge(z) * 0.58, -0.45, z), (90, 0, 0), shade=1.5)
    # 밀어내는 쇠 톱니막대
    m.add(cube(0.24, 0.16, 3.9, 0.02), RUST, (0, -0.62, 0.15), shade=1.3)
    for k in range(9):
        m.add(cube(0.30, 0.10, 0.14, 0), RUST, (0, -0.72, -1.5 + 0.42 * k), shade=1.3)


def key(m):
    """2P의 걸음이 눕히는 건반. 참나무 몸에 뼈를 얇게 덮었다. 서 있을 때는 밑면이 보인다."""
    m.add(prism(-DEEP + 0.03, DEEP - 0.1, (-0.38, -0.06), 0.03, 0.02), OAK, shade=1.35)
    cuts = (-DEEP, -1.02, 0.02, 1.06, DEEP - 0.12)
    for a, b in zip(cuts, cuts[1:]):
        m.add(prism(a + 0.008, b - 0.008, (-0.075, random.uniform(-0.006, 0.0)), 0.015, 0.015), BONE, shade=random.uniform(0.66, 0.82))
    m.add(prism(-DEEP - 0.02, -DEEP + 0.1, (-0.44, -0.07), 0.02, 0.02), EDGE, shade=1.3)
    for z in (-1.35, 0.1, 1.5):
        m.add(prism(z, z + 0.14, (-0.44, -0.37), 0.015), OLDGOLD, shade=1.2)
        m.add(rivets([(x * wedge(z), -0.45, z + 0.07) for x in (-0.8, -0.4, 0.0, 0.4, 0.8)], 0.032, (0, -1, 0)), OLDGOLD)
    for z in (-0.66, 0.78):
        m.add(bar(foils(0, 0, 0.36, 4, 0.5, 4, 45), 0.05, 0.0, 0.045, True), OLDGOLD, (0, -0.38, z), (90, 0, 0), shade=1.1)
    # 경첩
    m.add(lathe([(0.07, -0.78), (0.07, 0.78)], 8, wear=0), RUST, (0, -0.14, DEEP - 0.02), (0, 0, 90), shade=1.4)


# ---- 심장을 건너는 두 다리의 조각. 길이 2, 폭 3이다.

def slate(m):
    """1P가 밀어내는 다리의 돌판."""
    m.add(cube(1.96, 0.26, 2.9, 0), PALE, (0, -0.46, 0), shade=0.6)
    for z, d in ((-0.72, 1.40), (0.72, 1.40)):
        m.add(box(1.74, 0.22, d - 0.02, 0.025, 0.008, 4), MARBLE, (0, -0.225, z), shade=random.uniform(0.95, 1.12))
    for side in (-1, 1):
        m.add(box(0.12, 0.34, 2.98, 0.025, 0.006, 5), PALE, (side * 0.93, -0.34, 0), shade=1.2)
        m.add(cube(1.99, 0.40, 0.10, 0.02), PALE, (0, -0.42, side * 1.46), shade=1.2)
    m.add(cube(0.26, 0.14, 2.9, 0.02), RUST, (0, -0.6, 0), shade=1.3)


def board(m):
    """2P가 눕히는 다리의 건반."""
    m.add(cube(1.95, 0.32, 2.9, 0.02), OAK, (0, -0.39, 0), shade=1.35)
    for z in (-0.98, 0.0, 0.98):
        m.add(box(1.97, 0.07, 0.965, 0.015, 0.004, 3), BONE, (0, -0.072 + random.uniform(-0.004, 0.0), z), shade=random.uniform(0.66, 0.82))
    for z in (-0.8, 0.8):
        m.add(cube(1.98, 0.08, 0.14, 0.01), OLDGOLD, (0, -0.45, z), shade=1.2)
    m.add(bar(foils(0, 0, 0.42, 4, 0.5, 4, 45), 0.05, 0.0, 0.045, True), OLDGOLD, (0, -0.39, 0), (90, 0, 0), shade=1.1)
    m.add(lathe([(0.07, -0.95), (0.07, 0.95)], 8, wear=0), RUST, (0, -0.14, 1.48), (0, 0, 90), shade=1.4)


# ---- 오르간의 몸

def ribbed(m, y, angle, r=CASE):
    """배의 모서리를 세우는 다발 기둥."""
    for t, out, w in ((angle - 0.9, 0.0, 0.10), (angle + 0.9, 0.0, 0.10), (angle, 0.07, 0.13)):
        p = at(r + out - 0.06, 0, t)
        m.add(lathe([(w, y[0]), (w, y[1])], 6, wear=0), EDGE, (p.x, 0, p.z), shade=1.1)


def facing(t, r=CASE):
    """r의 벽에 붙일 것의 자리와 각도. 모형의 +z가 바깥을 본다."""
    p = at(r, 0, t)
    return (p.x, 0, p.z), (0, 90 + t, 0)


def case(m):
    """오르간의 배. 돌 굽 위에 어두운 참나무 판을 짜 넣고 막힌 홍예로 새겼다."""
    m.add(curb((CASE - 0.55, CASE - 0.10), (0, 12), (-HALF, HALF), 0.0, 6), OAK, shade=0.55)
    m.add(curb((CASE - 0.5, CASE + 0.16), (-0.2, 0.62), (-HALF, HALF), 0.01, 5.6), BRICK)
    m.add(sweep([(CASE - 0.3, 0.60), (CASE + 0.12, 0.60), (CASE + 0.10, 0.74), (CASE - 0.04, 0.92), (CASE - 0.3, 0.92)], (-HALF, HALF)), TRIM)
    for low, high in ((1.05, 5.9), (6.3, 11.15)):
        for t in (-HALF / 2, HALF / 2):
            place, turn = facing(t, CASE - 0.10)
            path = arch(0.52, low, high - 1.25, 0.9, 5)
            m.add(mould(path, [(-0.02, 0.0), (0.0, 0.09), (0.08, 0.10), (0.12, 0.0)]), EDGE, place, turn, shade=1.15)
            m.add(bent([(x, y, 0.02) for x, y in path], [tuple(range(len(path)))[::-1]]), OAK, place, turn, shade=1.25)
            m.add(bar(foils(0, high - 1.35, 0.30, 3, 0.5, 4), 0.05, 0.02, 0.08, True), OLDGOLD, place, turn, shade=0.95)
            m.add(cube(0.05, high - low - 1.9, 0.06, 0.01), EDGE, (place[0], low + 0.05, place[2]), turn)
            for k in range(3):
                # 주름을 새긴 판
                x = (-0.36, 0.0, 0.36)[k]
                p, _ = facing(t + math.degrees(x / CASE), CASE - 0.08)
                m.add(cube(0.07, high - low - 2.0, 0.05, 0.02), OAK, (p[0], low + 0.1, p[2]), turn, shade=1.5)
    m.add(sweep([(CASE - 0.3, 5.92), (CASE + 0.02, 5.95), (CASE + 0.07, 6.08), (CASE + 0.02, 6.22), (CASE - 0.3, 6.25)], (-HALF, HALF)), EDGE, shade=1.2)
    ribbed(m, (0.9, 11.2), -HALF)
    m.add(sweep([(CASE - 0.3, 11.15), (CASE + 0.02, 11.18), (CASE + 0.10, 11.42), (CASE + 0.10, 11.6), (CASE + 0.02, 11.72), (CASE + 0.10, 11.98), (CASE - 0.6, 11.98)], (-HALF, HALF)), OLDGOLD, shade=0.8)
    # 어둠 속으로 이어지는 뿌리
    m.add(curb((CASE - 0.9, CASE - 0.25), (-17, -0.2), (-HALF, HALF), 0.0, 6), BRICK, shade=0.7)


def pipe(m, p, r, foot, top, turn, colors, mouth=1.5, shade=1.0):
    """발과 입이 있는 관 하나. turn은 입이 보는 쪽이다."""
    m.add(lathe([(r * 0.30, foot), (r * 0.98, foot + mouth), (r, foot + mouth + 0.04), (r, top - 0.05), (r * 1.06, top - 0.04), (r * 1.06, top + 0.02), (r * 0.9, top + 0.02), (r * 0.86, top - 0.3)], 11, wear=0), colors, (p.x, 0, p.z), shade=shade)
    # 입: 검은 틈과 눌린 윗입술
    path = [(-r * 0.62, foot + mouth + 0.06), (0, foot + mouth + 1.9 * r + 0.5), (r * 0.62, foot + mouth + 0.06)]
    m.add(bent([(x, y, z) for (x, y), z in zip(path, (r * 0.80, r * 1.01, r * 0.80))], [(0, 2, 1)]), colors, (p.x, 0, p.z), (0, turn, 0), shade=shade * 1.25)
    m.add(cube(r * 1.25, 0.13, 0.05, 0), DARK, (p.x + math.sin(math.radians(turn)) * r * 0.86, foot + mouth - 0.04, p.z + math.cos(math.radians(turn)) * r * 0.86), (0, turn, 0))


def pipes(m):
    """심장을 두른 관들. 안쪽에서도 보인다."""
    m.add(sweep([(CASE - 0.9, 0.0), (CASE + 0.02, 0.0), (CASE + 0.06, 0.3), (CASE - 0.04, 0.55), (CASE - 0.9, 0.55)], (-HALF, HALF)), EDGE, shade=1.1)
    for k in range(4):
        t = -HALF + HALF * 2 * (k + 0.5) / 4
        r = (0.35, 0.33, 0.33, 0.35)[k]
        pipe(m, at(CASE - 0.42, 0, t), r, 0.5, (9.6, 9.1, 8.7, 9.3)[k] + random.uniform(-0.1, 0.1), 90 + t, TIN if k % 3 else COPPER, 1.5 + 0.3 * (k % 2), random.uniform(0.9, 1.15))
        m.add(lathe([(0.10, 0.5), (0.10, 10.4)], 6, wear=0), OAK, tuple(at(CASE - 0.82, 0, t + 2.8)), shade=0.9)
    # 관을 묶은 허리띠와 머리띠, 새긴 휘장
    m.add(sweep([(CASE - 0.10, 5.7), (CASE + 0.03, 5.7), (CASE + 0.06, 5.86), (CASE + 0.03, 6.02), (CASE - 0.10, 6.02)], (-HALF, HALF)), OLDGOLD, shade=0.9)
    m.add(curb((CASE - 0.9, CASE - 0.02), (10.2, 11.1), (-HALF, HALF), 0.0, 5.6), OAK, shade=0.9)
    for t in (-HALF / 2, HALF / 2):
        place, turn = facing(t, CASE - 0.03)
        for a in (-0.37, 0.37):
            m.add(mould([(x + a, y) for x, y in arch(0.33, 8.6, 9.5, 0.55, 4)], [(-0.02, -0.1), (0.0, 0.06), (0.07, 0.07), (0.10, -0.1)]), EDGE, place, turn, shade=1.15)
        m.add(bar(foils(0, 10.62, 0.27, 4, 0.5, 4, 45), 0.05, 0.0, 0.07, True), OLDGOLD, place, turn)
    ribbed(m, (0.3, 11.2), -HALF)


def door(m):
    """심장으로 드는 문. 45도를 차지하고 원점은 축, 문턱의 높이가 y 0이다. 안팎이 같다."""
    r = CASE - 0.45
    wide = r * math.sin(math.radians(22.5))
    front = r * math.cos(math.radians(22.5))
    a, spring, span = wide - 0.32, 2.6, 4.4
    path = arch(a, 0.0, spring, span, 8)
    top = peak(a, spring, span)
    for turn, z in ((90, front + 0.30), (-90, front - 0.42)):
        for d, off, w, tone in ((0.30, 0.0, 0.17, 1.0), (0.16, 0.17, 0.15, 1.25)):
            m.add(mould(path, [(off - 0.02, -0.3), (off, d), (off + w * 0.5, d + 0.05), (off + w, d - 0.03), (off + w + 0.02, -0.3)]), EDGE if off else OLDGOLD, (z, 0, 0), (0, turn, 0), shade=tone)
        # 홍예와 머리띠 사이를 막는 판
        outline = [(x, y) for x, y in path if y >= spring - 0.01]
        points = [(x, y, 0.1) for x, y in outline] + [(outline[0][0] + (outline[-1][0] - outline[0][0]) * k / (len(outline) - 1), 11.0, 0.1) for k in range(len(outline))]
        n = len(outline)
        m.add(bent(points, [(k, k + 1, n + k + 1, n + k) for k in range(n - 1)]), OAK, (z, 0, 0), (0, turn, 0), shade=0.95)
        for x in (-wide + 0.06, wide - 0.06):
            m.add(cube(0.5, 11.0, 0.34, 0.04), OAK, (z, 0, x), (0, turn, 0), shade=1.2)
    # 문 위에 앉힌 짧은 관들과 새긴 문장
    for k in range(9):
        x = (k - 4) * 0.56
        p = Vector((front + 0.52 - 0.02 * x * x, 0, x))
        pipe(m, p, 0.24, top + 0.35, 10.3 - 0.13 * x * x, 90, TIN, 0.8, random.uniform(0.95, 1.2))
    m.add(cube(0.7, 0.24, 5.4, 0.04), OLDGOLD, (front + 0.38, top + 0.16, 0), shade=0.9)
    m.add(cube(0.95, 0.7, 6.0, 0.05), OAK, (front, 10.4, 0), shade=1.05)
    m.add(bar(foils(0, top + 0.1, 0.34, 4, 0.5, 5, 45), 0.09, 0.0, 0.16, True), OLDGOLD, (front + 0.7, 0, 0), (0, 90, 0), shade=1.2)


def crown(m):
    """지붕의 한 조각. 닳은 판돌과 놋쇠 고리, 처마."""
    for r0, r1, n in ((0.9, 3.0, 1), (3.0, 5.4, 2), (5.4, 7.55, 3)):
        for k in range(n):
            s, e = -HALF + 2 * HALF * k / n, -HALF + 2 * HALF * (k + 1) / n
            gap = math.degrees(0.012 / r1)
            m.add(curb((r0 + 0.014, r1 - 0.014), (-0.22, random.uniform(-0.016, 0.0)), (s + gap, e - gap), 0.003, 12), MARBLE if (k + round(r0)) % 2 else PALE, shade=random.uniform(0.55, 0.72))
    m.add(curb((0.0, 0.88), (-0.2, 0.0), (-HALF, HALF), 0.0, 23), OLDGOLD, shade=0.9)
    m.add(curb((0.5, 7.7), (-0.9, -0.2), (-HALF, HALF), 0.0, 12), OAK, shade=0.5)
    m.add(curb((7.57, 8.12), (-0.30, 0.0), (-HALF, HALF), 0.008, 5.7), TRIM, shade=0.85)
    m.add(sweep([(CASE - 0.4, -0.30), (CASE + 0.12, -0.30), (CASE + 0.06, -0.52), (CASE - 0.02, -0.66), (CASE + 0.04, -0.98), (CASE - 0.4, -0.98)], (-HALF, HALF)), OLDGOLD, shade=0.85)
    for k in range(5):
        t = -HALF + 2 * HALF * (k + 0.5) / 5
        place, turn = facing(t, CASE)
        m.add(cube(0.26, 0.24, 0.2, 0.02), EDGE, (place[0], -0.9, place[2]), turn, shade=1.2)


def crest(m):
    """지붕의 동쪽 가에 솟은 큰 관들."""
    m.add(curb((CASE - 1.35, CASE - 0.10), (0, 0.75), (-HALF, HALF), 0.01, 5.6), OAK, shade=1.1)
    m.add(sweep([(CASE - 1.42, 0.72), (CASE - 0.04, 0.72), (CASE, 0.86), (CASE - 0.1, 0.98), (CASE - 1.36, 0.98), (CASE - 1.46, 0.86)], (-HALF, HALF)), OLDGOLD, shade=0.95)
    for k in range(3):
        t = -HALF + 2 * HALF * (k + 0.5) / 3
        top = (9.4, 10.1, 9.7)[k]
        pipe(m, at(CASE - 0.78, 0, t), 0.46, 0.9, top, 270 + t, TIN if k % 2 else COPPER, 1.6, random.uniform(1.0, 1.2))
    # 관을 버티는 쇠띠
    y = 6.0
    m.add(sweep([(CASE - 1.30, y), (CASE - 1.22, y), (CASE - 1.22, y + 0.2), (CASE - 1.30, y + 0.2)], (-HALF, HALF)), RUST, shade=1.4)


# ---- 발치

def foot(m):
    """오르간을 두른 바닥의 한 토막. 바깥으로 갈수록 돌이 떨어져 나가고, 밑은 어둠 속으로 좁아진다."""
    m.add(curb((CASE - 0.2, 14.4), (-1.0, -0.12), (-HALF, HALF), 0.0, 6), BRICK, shade=0.45)
    for k, (a, b) in enumerate(((7.95, 9.6), (9.6, 11.3), (11.3, 13.1), (13.1, 14.55))):
        for s, e in theatre.split(-HALF, HALF, 3 + k // 2 + k % 2, 0.0):
            gap = math.degrees(0.012 / a)
            m.add(curb((a + 0.012, b - 0.012), (-0.2, random.uniform(-0.022, 0.0)), (s + gap, e - gap), 0.004, 6), TRIM if random.random() < 0.3 else BRICK, shade=random.uniform(0.80, 1.08))
    for s, e in theatre.split(-HALF, HALF, 5, 0.05):
        m.add(curb((14.5, 15.02), (-0.32, random.uniform(-0.02, 0.0)), (s, e), 0.014, 6), TRIM, shade=random.uniform(0.9, 1.1))
    m.add(sweep([(14.5, -0.32), (14.98, -0.32), (14.9, -0.52), (14.72, -0.72), (14.4, -0.76)], (-HALF, HALF)), TRIM)
    for k in range(9):
        t = -HALF + 2 * HALF * (k + 0.5) / 9
        if random.random() < 0.85:
            m.add(curb((14.3, 14.82), (-1.05, -0.74), (t - 0.55, t + 0.55), 0.01, 6), TRIM)
    for j in range(7):
        inner, outer = 8.0, 14.3 - 0.75 * j - 0.05 * j * j
        for s, e in theatre.split(-HALF, HALF, 5 if j < 4 else 3, 0.1):
            m.add(curb((max(inner, outer - 2.2), outer - random.uniform(0, 0.5)), (-1.75 - 0.8 * j, -0.98 - 0.8 * j), (s, e), 0.06, 6), theatre.OLD, shade=0.9 - 0.06 * j)


def console(m):
    """연주대. 원점은 바닥의 뒤쪽 가운데이고 +z를 보고 앉는다. 네 줄의 건반과 놋쇠 마개, 끝내 넘기지 않은 악보."""
    m.add(cube(3.3, 1.05, 1.0, 0.03), OAK, (0, 0, 0.55), shade=1.1)
    m.add(cube(3.5, 0.16, 1.2, 0.03), EDGE, (0, 0, 0.6), shade=1.1)
    for k in range(4):
        y, z = 1.02 + 0.17 * k, 1.16 - 0.24 * k
        m.add(cube(2.3, 0.10, 0.5, 0.01), OAK, (0, y - 0.08, z - 0.1), shade=0.8)
        for n in range(26):
            x = (n - 12.5) * 0.083
            m.add(cube(0.074, 0.05, 0.24, 0), BONE, (x, y + (-0.02 if random.random() < 0.08 else 0.0), z), shade=random.uniform(0.75, 1.0))
            if n % 7 not in (2, 6):
                m.add(cube(0.042, 0.05, 0.13, 0), EBONY, (x + 0.04, y + 0.045, z - 0.05))
    for side in (-1, 1):
        m.add(cube(0.42, 1.75, 1.0, 0.03), OAK, (side * 1.44, 0.3, 0.52), shade=1.2)
        for j in range(5):
            for i in range(2):
                m.add(lathe([(0.02, 0), (0.02, random.choice((0.08, 0.16))), (0.055, 0.17), (0.05, 0.21), (0, 0.22)], 7, wear=0), OLDGOLD if (i + j) % 3 else BONE, (side * (1.32 + 0.2 * i), 1.15 + 0.17 * j, 1.02), (90, 0, 0))
        m.add(lathe([(0.16, 0), (0.18, 0.1), (0.10, 0.2), (0.14, 0.4), (0.08, 0.6), (0, 0.9)], 8, wear=0), OLDGOLD, (side * 1.48, 2.05, 0.5))
    m.add(cube(3.2, 1.3, 0.3, 0.03), OAK, (0, 1.55, 0.18), shade=1.1)
    m.add(bar(foils(0, 2.42, 0.32, 4, 0.5, 4, 45), 0.05, 0.0, 0.07, True), OLDGOLD, (0, 0, 0.33))
    m.add(cube(1.3, 0.72, 0.05, 0.01), EDGE, (0, 1.72, 0.52), (-14, 0, 0))
    for side in (-1, 1):
        m.add(bent([(0, 0, 0.02), (side * 0.27, 0.01, 0.05), (side * 0.52, 0.0, 0.0), (side * 0.52, 0.62, 0.0), (side * 0.27, 0.63, 0.05), (0, 0.62, 0.02)], [(0, 1, 4, 5), (1, 2, 3, 4)] if side > 0 else [(5, 4, 1, 0), (4, 3, 2, 1)]), LINEN, (0, 1.77, 0.57), (-14, 0, 0), shade=1.5)
    # 발건반
    for n in range(13):
        m.add(cube(0.11, 0.09, 0.95, 0.01), OAK if n % 3 else EBONY, ((n - 6) * 0.17, 0.12, 1.45), shade=1.3)


LINEN = (0xA89C84, 0x988C74)


def bellows(m):
    """심장의 한쪽을 채운 바람 궤짝과 그 위의 풀무. 원점은 축, 다리의 높이가 y 0이고 +x 쪽이다. 다리 쪽 벽의 틈에서 돌판이 나온다."""
    m.add(cube(3.75, 3.85, 9.1, 0.04), OAK, (5.2, -4.0, 0), shade=0.8)
    m.add(cube(3.75, 2.05, 9.1, 0.04), OAK, (5.2, 0.12, 0), shade=0.95)
    m.add(cube(3.85, 0.17, 9.2, 0.03), OLDGOLD, (5.2, 2.03, 0), shade=0.8)
    for n in range(4):
        z = (n - 1.5) * 2.0
        # 바람 구멍의 틀
        m.add(mould(arch(0.55, 0.45, 1.05, 0.8, 4), [(-0.02, 0.0), (0.0, 0.08), (0.08, 0.09), (0.11, 0.0)]), EDGE, (3.32, 0, z), (0, -90, 0), shade=1.2)
        m.add(cube(0.95, 0.75, 0.03, 0), DARK, (3.31, 0.42, z), (0, -90, 0))
        for k in range(3):
            m.add(cube(0.05, 0.85, 0.06, 0), OLDGOLD, (3.28, 0.40, z + (k - 1) * 0.28))
        for y in (0.10, -0.62):
            m.add(cube(0.07, 0.08, 1.96, 0.01), OLDGOLD, (3.31, y, z), shade=0.9)
        # 어둠 속의 톱니
        m.add(lathe([(0.0, -0.08), (0.62, -0.08), (0.62, 0.08), (0.0, 0.08)], 14, wear=0), RUST, (3.25, -1.9, z), (0, 0, 90), shade=1.2)
        for k in range(10):
            a = math.tau * k / 10
            m.add(cube(0.14, 0.18, 0.16, 0), RUST, (3.25, -1.99 + 0.66 * math.sin(a), z + 0.66 * math.cos(a)), (math.degrees(-a) + 90, 0, 0), shade=1.2)
    # 풀무: 접힌 가죽과 뼈대
    for side in (-1, 1):
        for k in range(6):
            y = 2.2 + 0.30 * k
            lift = 0.05 * k
            w = 3.0 - (0.22 if k % 2 else 0.0)
            m.add(worn(cube(w, 0.29, 3.7 - (0.22 if k % 2 else 0.0), 0.05), 0.03, 2.0), LEATHER, (5.15, y, side * 2.2), (lift * 20 * side, 0, 0), shade=0.8 if k % 2 else 1.25)
        m.add(cube(3.2, 0.16, 3.9, 0.03), OAK, (5.15, 4.05, side * 2.2), (6 * side, 0, 0), shade=1.3)
        for z in (-0.9, 0.9):
            m.add(rock(0.9, 0.42, 0.7, 2, 8, 0.06, 0.0), BRICK, (5.0, 4.12 - 0.09 * z * side, side * 2.2 + z), shade=0.9)
        # 지붕으로 오르는 바람길
        m.add(tube([(6.3, 2.1, side * 3.9), (6.4, 5.5, side * 3.7), (6.1, 10.8, side * 3.2)], [0.34, 0.30, 0.30], 8, 3), COPPER, shade=0.95)
        for y in (3.4, 6.8):
            m.add(hoop(0.31, 0.16, 0.05, 10, 0), RUST, (6.38, y, side * 3.72), shade=1.4)


def fallen(m):
    """떨어져 우그러진 큰 관. 누워 있고 +x로 길다."""
    m.add(worn(lathe([(0.12, -2.4), (0.44, -1.3), (0.46, -1.2), (0.45, 0.2), (0.40, 1.1), (0.46, 2.0), (0.48, 2.05), (0.42, 2.05), (0.38, 1.7)], 14, wear=0), 0.05, 1.6), TIN, (0, 0.40, 0), (0, 0, -88), shade=0.95)
    m.add(cube(0.12, 0.05, 0.5, 0), DARK, (-1.18, 0.80, 0.02))
    for k in range(5):
        m.add(rock(random.uniform(0.2, 0.45), random.uniform(0.15, 0.3), random.uniform(0.2, 0.4), 1, 6, 0.06, 0.05), BRICK, (random.uniform(-2.2, 2.2), 0, random.uniform(0.5, 0.95) * random.choice((-1, 1))))


ROUNDED = {"wall": False, "deep": 0.8}
FLAT = {"wall": False, "deep": 0.3}
BUILD = [
    ("OrganStep", step, ROUNDED), ("StoneTongue", tongue, FLAT), ("OrganKey", key, FLAT), ("HeartSlate", slate, FLAT), ("HeartBoard", board, FLAT),
    ("OrganCase", case, ROUNDED), ("OrganPipes", pipes, ROUNDED), ("OrganDoor", door, ROUNDED), ("OrganCrown", crown, FLAT),
    ("OrganCrest", crest, ROUNDED),
    ("OrganFoot", foot, ROUNDED), ("OrganConsole", console, FLAT), ("HeartBellows", bellows, ROUNDED), ("FallenPipe", fallen, FLAT),
]

if __name__ == "__main__":
    export(BUILD)
