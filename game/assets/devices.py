"""층마다 함께 쓰는 장치와 발판. 발판 단추, 문, 승강기, 톱니의 길, 종, 유리벽, 얼음벽, 벽차기 판을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/devices.py -- \\
    game/assets/devices.glb [미리보기.png] [만들 모형 이름 ...]

- 좌표와 칠하는 법은 gothic.py와 같다. y가 위, +z가 앞, 단위는 m, 텍스처는 없다.
- 이어 붙이는 것은 한 칸이 2 x 2다(GateStrap은 2 x 1, IceTile은 3 x 4.5, 밧줄과 사슬은 높이 1). 판의 겉면이 z=0이고 앞으로만 나온다.
- 스위치의 색을 입히는 것(…Gem, …Enamel)은 희게 칠해 따로 둔다. 게임이 색을 곱한다.
- 딛는 면은 평평해야 하므로 윗면으로 나오는 장식은 3cm를 넘지 않는다.
"""

import math
import random
import sys
from pathlib import Path

import bmesh
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).parent))
from gothic import DARK, IRON, TIMBER, TRIM, arc, arch, bar, bent, block, chain, cube, finial, foils, lathe, export, leaf, mould, stones, tube

BRASS = (0xC0862C, 0xB47A28, 0xCC9636)
BRONZE = (0xD09238, 0xC48630)
STEEL = (0x59626E, 0x4E5763)
OAK = (0x6E4A2C, 0x7B5432, 0x624026)
PALE = (0x9FB581, 0x95AB78, 0xA8BD8B)
WHITE = (0xD6D6D6, 0xC6C6C6, 0xE2E2E2)
ICE = (0x5CA6BE, 0x4C97B6, 0x92CBD8, 0x357BA0)
RED = (0xD9303C,)
FLAT = (-90, 0, 0)


def rod(path, w, t, closed=False):
    """앞뒤가 같은 살. 폭이 2w, 두께가 2t다."""
    return mould(path, [(-w, t * 0.4), (-w * 0.5, t), (w * 0.5, t), (w, t * 0.4), (w, -t * 0.4), (w * 0.5, -t), (-w * 0.5, -t), (-w, -t * 0.4), (-w, t * 0.4)], closed)


def lead(path, w, t, closed=False):
    """마름모 단면의 가는 살. 담 하나에 수백 칸이 들어가므로 삼각형을 아낀다."""
    return mould(path, [(-w, 0), (0, t), (w, 0), (0, -t), (-w, 0)], closed)


def ring(r, n):
    return arc(0, 0, r, 360, 0, n)[:-1]


def frame(w, h):
    """시계 방향의 네모. 쇠시리의 +u가 바깥이다."""
    return [(-w, -h), (-w, h), (w, h), (w, -h)]


def studs(m, points, z, r=0.035, colors=BRASS):
    for x, y in points:
        m.add(lathe([(r, 0), (r * 0.8, r * 0.55), (r * 0.3, r * 0.8)], 6, wear=0), colors, (x, y, z), (90, 0, 0))


def gem(m, at, r, deep, colors=WHITE, sides=8, tilt=(90, 0, 0)):
    """모난 보석 단추"""
    m.add(lathe([(r, 0), (r * 0.94, deep * 0.45), (r * 0.55, deep), (0, deep)], sides, wear=0), colors, at, tilt, shade=1.15, loose=True)


# ---- 발판 단추. 지름 3.2의 돌 테 안에서 지름 2.6의 판이 눌린다.

def plate_stone(m):
    for k, piece in enumerate(stones(arc(0, 0, 1.36, 360, 0, 20), 0.0, 0.25, 0.09, 0.025)):
        m.add(piece, TRIM, tilt=FLAT, shade=1.0 if k % 2 else 0.86)
    m.add(mould(ring(1.30, 40), [(0, 0.0), (0, 0.09), (0.02, 0.12), (0.05, 0.12), (0.08, 0.08)], True), BRASS, tilt=FLAT)
    m.add(lathe([(0, 0), (1.31, 0), (1.31, 0.012), (0, 0.012)], 24, wear=0), DARK)


def plate_tracery(m):
    """장미창을 닮은 쇠살. 사이로 PlateGem이 보인다. 윗면은 y=0.1이다."""
    m.add(lathe([(1.27, -0.12), (1.29, -0.04), (1.29, 0.03), (0, 0.03)], 40, wear=0), IRON)
    m.add(mould(ring(1.17, 40), [(0, 0.02), (0.01, 0.08), (0.05, 0.10), (0.09, 0.09), (0.12, 0.03)], True), BRASS, tilt=FLAT)
    m.add(bar(ring(0.40, 24), 0.08, 0.02, 0.10, True), IRON, tilt=FLAT)
    for k in range(8):
        turn = Matrix.Rotation(math.radians(45 * k), 2)
        m.add(bar([turn @ Vector((0, 0.42)), turn @ Vector((0, 1.18))], 0.06, 0.02, 0.10), IRON, tilt=FLAT)
        half = Matrix.Rotation(math.radians(45 * k + 22.5), 2)
        m.add(bar([half @ Vector(p) for p in arch(0.33, 0.86, 0.90, 0.42, 4)], 0.045, 0.02, 0.09), IRON, tilt=FLAT)
        x, y = turn @ Vector((0, 1.225))
        m.add(lathe([(0.035, 0), (0.03, 0.02), (0.01, 0.028)], 6, wear=0), BRASS, (x, 0.09, -y))


def plate_gem(m):
    for low, high, count in ((0.43, 0.82, 16), (0.82, 1.16, 24)):
        for k in range(count):
            a, b = 360 / count * k + 0.8, 360 / count * (k + 1) - 0.8
            outline = arc(0, 0, high - 0.008, b, a, 1) + arc(0, 0, low + 0.008, a, b, 1)
            middle = sum((Vector(p) for p in outline), Vector((0, 0))) / len(outline)
            points = [(*p, 0.045) for p in outline] + [(*(middle + (Vector(p) - middle) * 0.6), 0.075) for p in outline]
            n = len(outline)
            m.add(bent(points, [(i, n + i, n + (i + 1) % n, (i + 1) % n) for i in range(n)] + [range(n, 2 * n)[::-1]]), WHITE, tilt=FLAT, loose=True)
    gem(m, (0, 0.03, 0), 0.36, 0.07, sides=10, tilt=(0, 0, 0))


# ---- 문

def gate_screen(m):
    """뾰족아치 둘과 네 잎 구멍이 뚫린 쇠 창살. 뒤에 GateEnamel을 댄다."""
    m.add(mould(frame(1, 1), [(-0.15, 0.0), (-0.14, 0.08), (-0.10, 0.12), (-0.04, 0.12), (0, 0.09), (0, 0.0)], True), IRON)
    for side in (-1, 1):
        m.add(bar([(x + side * 0.43, y) for x, y in arch(0.41, -0.88, 0.02, 0.72, 5)], 0.09, 0.0, 0.11), IRON)
        m.add(bar([(x + side * 0.43, y) for x, y in arch(0.27, -0.88, -0.02, 0.46, 4)], 0.035, 0.0, 0.07), BRASS)
    m.add(bar(ring(0.31, 16), 0.08, 0.0, 0.12, True), IRON, (0, 0.55, 0))
    m.add(bar(foils(0, 0.55, 0.27, 4, 0.44, 3, 45), 0.04, 0.0, 0.09, True), BRASS)
    m.add(block(1.76, 0.13, 0.12, 0.02), STEEL, (0, -0.52, 0))
    studs(m, [(x, -0.455) for x in (-0.78, -0.43, 0, 0.43, 0.78)], 0.115, 0.04)
    studs(m, [(x, y) for x in (-0.93, 0.93) for y in (-0.93, 0, 0.93)] + [(0, 0.93), (0, -0.93)], 0.115, 0.035)


def gate_enamel(m):
    """색을 입힌 널빤지와, 네 잎 구멍에 박은 보석"""
    for k in range(6):
        m.add(block(0.325, 2.0, 0.04 + 0.008 * (k % 2), 0.018), WHITE, (-0.833 + k * 0.3333, -1.0, 0), shade=0.92 + 0.08 * (k % 2))
    gem(m, (0, 0.55, 0.05), 0.19, 0.10)


def gate_strap(m):
    """얇은 옆면과 윗면에 두르는 쇠띠. 칸마다 마름모 구멍이 있다."""
    m.add(mould(frame(1, 0.5), [(-0.09, 0.0), (-0.08, 0.02), (0, 0.025), (0, 0.0)], True), IRON)
    for x in (-0.5, 0.0, 0.5):
        m.add(bar([(x - 0.25, 0), (x, 0.42), (x + 0.25, 0), (x, -0.42)], 0.05, 0.0, 0.022, True), IRON)
    studs(m, [(x, y) for x in (-0.94, -0.25, 0.25, 0.94) for y in (-0.44, 0.44)], 0.01, 0.03)


# ---- 승강기. 윗면은 y=0.35다.

def lift_edge(m):
    """쇠를 두른 떡갈나무 들보와, 밑으로 늘어진 뾰족아치 창살"""
    m.add(cube(2.0, 0.44, 0.22, 0.025), OAK, (0, -0.14, -0.09))
    m.add(mould([(-1, 0.35), (1, 0.35)], [(-0.10, 0.0), (-0.09, 0.05), (-0.03, 0.05), (0, 0.02), (0, -0.16)]), BRASS)
    m.add(mould([(-1, -0.14), (1, -0.14)], [(-0.09, -0.1), (-0.08, 0.05), (-0.02, 0.05), (0.02, 0.02)]), IRON)
    for x in (-0.5, 0.5):
        m.add(block(0.16, 0.44, 0.05, 0.015), IRON, (x, -0.16, 0))
        studs(m, [(x, -0.03), (x, 0.17)], 0.045, 0.04)
        # 거꾸로 선 아치
        m.add(rod([(px + x, -y) for px, y in arch(0.46, 0.20, 0.24, 0.62, 4)], 0.03, 0.03), IRON, (0, 0, -0.05))
        m.add(lathe([(0, -0.12), (0.045, -0.04), (0.02, 0.0), (0.05, 0.05), (0, 0.09)], 6, wear=0), BRASS, (x, -0.66, -0.05))


def lift_corner(m):
    """원점은 발판의 바깥 모서리. +x와 +z가 바깥이다."""
    m.add(cube(0.40, 0.72, 0.40, 0.04), IRON, (-0.15, -0.355, -0.15))
    m.add(cube(0.44, 0.05, 0.44, 0.015), BRASS, (-0.15, -0.12, -0.15))
    m.add(lathe([(0, -0.78), (0.06, -0.68), (0.03, -0.62), (0.13, -0.50), (0.15, -0.40), (0.12, -0.35)], 8, wear=0), BRASS, (-0.15, 0, -0.15))
    for y in (-0.24, 0.16):
        studs(m, [(-0.24, y), (-0.06, y)], 0.045, 0.04)
        for z in (-0.24, -0.06):
            m.add(lathe([(0.04, 0), (0.032, 0.022), (0.012, 0.032)], 6, wear=0), BRASS, (0.045, y, z), (0, 0, -90))


def lift_works(m):
    """발판 밑에 달린 태엽 장치. 원점은 발판의 밑면이다. 톱니바퀴는 게임이 돌린다."""
    m.add(lathe([(0, -0.14), (0.62, -0.14), (0.70, -0.07), (0.70, 0.02), (0, 0.02)], 16, wear=0), IRON)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        c, s = math.cos(a), math.sin(a)
        m.add(tube([(1.15 * c, 0, 1.15 * s), (0.95 * c, -0.30, 0.95 * s), (0.5 * c, -0.62, 0.5 * s), (0.2 * c, -0.95, 0.2 * s)], [0.07, 0.05, 0.05, 0.03], 6, 3), IRON)
    m.add(tube([(0.42 * math.cos(t), -0.16 - 0.055 * t, 0.42 * math.sin(t)) for t in (math.tau * 3 * k / 36 * 0.95 for k in range(10))], 0.03, 5, 5), BRASS)
    m.add(lathe([(0, -1.42), (0.07, -1.30), (0.04, -1.22), (0.16, -1.08), (0.22, -0.96), (0.12, -0.86), (0.12, -0.1), (0, -0.1)], 10, wear=0), BRONZE)


# ---- 벽차기 판

def foothold(m):
    """뾰족아치 홈마다 딛는 턱을 낸 옅은 풀빛 다듬돌. 어느 층에서나 이 빛깔이면 차고 오를 수 있다."""
    for row in range(2):
        for k, (x, w) in enumerate(((-0.5, 1.0), (0.5, 1.0)) if row == 0 else ((-0.75, 0.5), (0.0, 1.0), (0.75, 0.5))):
            m.add(block(w - 0.035, 0.965, 0.05 * random.uniform(0.85, 1.1), 0.025), PALE, (x, -1 + row + 0.018, 0))
            if w == 1.0:
                y = -0.62 + row
                path = arch(0.23, 0, 0.18, 0.36, 4)
                m.add(bent([(*p, 0.056) for p in path], [range(len(path))[::-1]]), (0x34462C,), (x, y, 0))
                m.add(mould(path, [(0, 0.05), (0.01, 0.075), (0.05, 0.075), (0.07, 0.05)]), PALE, (x, y, 0), shade=1.15)
                m.add(block(0.60, 0.10, 0.10, 0.02), (0xC6D2A6,), (x, y - 0.09, 0), shade=1.1)


def footmark(m):
    """돌에 새긴 발자국. 볼과 뒤꿈치, 높이 0.7."""
    ball = [(0.17 * math.cos(t), 0.12 + 0.22 * math.sin(t)) for t in (math.tau * -k / 10 for k in range(10))]
    heel = [(0.115 * math.cos(t), -0.23 + 0.11 * math.sin(t)) for t in (math.tau * -k / 8 for k in range(8))]
    for path in (ball, heel):
        m.add(bent([(*p, 0.02) for p in path], [range(len(path))[::-1]]), (0x2C4024,))
        m.add(mould(path, [(0, 0.02), (0.0, 0.045), (0.03, 0.03), (0.05, 0.0)], True), (0xE6EBD2,))


# ---- 유리벽과 얼음벽

def leaded_pane(m):
    """앞뒤가 같은 쇠 창살. 유리는 게임이 비치는 판으로 끼운다."""
    m.add(mould(frame(0.96, 0.96), [(-0.05, 0.05), (-0.02, 0.09), (0.04, 0.09), (0.04, -0.09), (-0.02, -0.09), (-0.05, -0.05), (-0.05, 0.05)], True), IRON)
    m.add(lead([(0, -0.92), (0, 0.42)], 0.032, 0.06), IRON)
    for side in (-1, 1):
        m.add(lead([(x + side * 0.46, y) for x, y in arch(0.45, -0.92, 0.12, 0.78, 4)], 0.03, 0.055), IRON)
    m.add(lead(arc(0, 0.62, 0.24, 360, 0, 12)[:-1], 0.028, 0.045, True), BRASS)
    m.add(lead([(-0.92, -0.42), (0.92, -0.42)], 0.024, 0.045), IRON)


def clipped(outline, at, way):
    out = []
    for p, q in zip(outline, outline[1:] + outline[:1]):
        a, b = (p - at).dot(way), (q - at).dot(way)
        if a <= 0:
            out.append(p)
        if a * b < 0:
            out.append(p.lerp(q, a / (a - b)))
    return out


def ice_tile(m, whole=False, crest=False):
    """곧게 자란 얼음 결정들. 너비 3, 높이 4.5이고, 겉면은 z=0.5와 -0.5다. 틈으로 짙은 속이 보인다.

    가장자리의 결정은 이웃 칸으로 넘어가 맞물리므로 이음매가 없다. whole이면 딛는 바닥이라 반듯하게 자르고 윗면을 고른다.
    crest는 맨 윗줄이다. 같은 결정을 실제 높이에서 자른다."""
    w, h = 1.5, 2.25
    random.seed(31)  # 세 조각의 결정이 같아야 서로 맞물린다
    seeds = [Vector((-1.12 + 0.75 * (k % 4) + random.uniform(-0.22, 0.22), (-1.5, 0.0, 1.5)[k // 4] + (0.5 if k % 2 else -0.4) + random.uniform(-0.3, 0.3))) for k in range(12)]
    m.add(cube(2 * w, 2 * h, 0.5, 0), (0x0E3A66,), (0, -h, 0))
    # 위아래로 긴 칸을 얻으려고 높이를 줄인 채로 나눈다.
    tall = Vector((1, 0.42))
    for k, s in enumerate(seeds):
        cell = [Vector(p) * tall for p in ((-9, -9), (9, -9), (9, h if crest else 9), (-9, h if crest else 9))]
        if whole:
            cell = [Vector(p) * tall for p in ((-w, -h), (w, -h), (w, h), (-w, h))]
        s = s * tall
        for t in (t + Vector((2 * w * i, 2 * h * j)) for t in seeds for i in (-1, 0, 1) for j in (-1, 0, 1)):
            t = t * tall
            if (t - s).length > 1e-6:
                cell = clipped(cell, (s + t) / 2 + (s - t).normalized() * 0.012, (t - s).normalized())
        cell = [Vector((p.x, p.y / 0.42)) for p in cell]
        middle = sum(cell, Vector((0, 0))) / len(cell)
        lean = Vector((random.uniform(-0.16, 0.16), random.uniform(-0.3, 0.3)))
        n = len(cell)
        for face in (-1, 1):
            top = random.uniform(0.47, 0.5) if whole else random.uniform(0.42, 0.5)
            levels = [(1.0, 0.10), (0.94, top - (0.06 if whole else 0.17)), (0.7 if whole else 0.34, top)]
            points = [(*(middle + (p - middle) * k + lean * (k < 0.9)), z * face) for k, z in levels for p in cell]
            faces = [(o + i, o + (i + 1) % n, o + n + (i + 1) % n, o + n + i) for o in (0, n) for i in range(n)] + [tuple(range(2 * n, 3 * n))]
            tone = ICE[random.randrange(4)]
            m.add(bent(points, faces if face > 0 else [f[::-1] for f in faces]), (tone, tone, ICE[3], ICE[2]), shade=random.uniform(0.74, 1.0), loose=True)


# ---- 수차, 숨은 문, 잎 발판

def mill_drum(m):
    """길이 2인 수차 한 토막. z축으로 돈다."""
    for z in (-0.9, 0.9):
        m.add(rod(ring(1.12, 24), 0.09, 0.09, True), TIMBER, (0, 0, z))
        m.add(rod(ring(1.22, 24), 0.02, 0.10, True), IRON, (0, 0, z))
        for k in range(4):
            m.add(cube(2.2, 0.13, 0.12, 0.02), OAK, (0.065 * math.sin(math.radians(45 * k)), -0.065 * math.cos(math.radians(45 * k)), z), (0, 0, 45 * k))
    for k in range(8):
        a = math.radians(45 * k + 22.5)
        at = (-math.sin(a) * 0.72, math.cos(a) * 0.72, 0)
        m.add(cube(0.10, 0.76, 1.96, 0.02), OAK, at, (0, 0, math.degrees(a)), shade=0.9 + 0.2 * (k % 2))
        m.add(cube(0.14, 0.09, 1.98, 0.015), IRON, (-math.sin(a) * 1.40, math.cos(a) * 1.40, 0), (0, 0, math.degrees(a)))
    m.add(lathe([(0.20, -1), (0.20, 1)], 10, wear=0), IRON, tilt=(90, 0, 0))
    for z in (-0.9, 0.9):
        m.add(lathe([(0.20, -0.12), (0.30, -0.10), (0.30, 0.10), (0.20, 0.12)], 10, wear=0), BRASS, (0, 0, z), (90, 0, 0))


def blind_door(m):
    """벽돌로 막아 버린 옛 문. 원점은 바닥의 가운데이고 너비 3.4, 높이 3.9다."""
    a, spring, r = 1.18, 1.75, 1.75
    path = arch(a, 0, spring, r, 7, 2)
    m.add(bent([(*p, 0.015) for p in path], [range(len(path))[::-1]]), DARK)
    m.add(mould(path, [(0, 0.0), (0, 0.10), (0.05, 0.15), (0.09, 0.10), (0.14, 0.12), (0.18, 0.18), (0.24, 0.16), (0.25, 0.0)]), TRIM, shade=0.92)
    for piece in stones(arch(a, spring, spring, r, 6), 0.25, 0.46, 0.09, 0.02):
        m.add(piece, TRIM, shade=0.8)
    for row in range(14):
        y = 0.02 + row * 0.24
        for k in range(-3, 4):
            x = k * 0.46 + (0.23 if row % 2 else 0)
            wide = a - 0.02 if y + 0.2 <= spring else math.sqrt(max(r * r - (y + 0.22 - spring) ** 2, 0)) - (r - a) - 0.02
            low, high = max(x - 0.22, -wide), min(x + 0.22, wide)
            if high - low > 0.1:
                m.add(block(high - low, 0.215, 0.05 * random.uniform(0.6, 1.3), 0.012), (0x8A6A50, 0x7C5E48, 0x96745A), ((low + high) / 2, y, 0), (0, 0, random.uniform(-1.5, 1.5)))


def pad_leaf(m):
    """물을 먹고 자란 커다란 연잎. 윗면은 y=0.35이고 2.4 x 2.4를 채운다."""
    green = (0x5C9A5C, 0x64A562, 0x528E56)
    rim = [(1.24 + 0.05 * math.cos(6 * t), t) for t in (math.tau * k / 36 for k in range(36))]
    rows = [[(r * k * math.cos(t), y, r * k * math.sin(t)) for r, t in rim] for k, y in ((0.25, -0.30), (0.8, -0.12), (1.0, 0.16), (1.04, 0.36), (0.98, 0.37), (0.93, 0.33), (0.5, 0.335), (0.12, 0.335))]
    n = 36
    m.add(bent([p for row in rows for p in row], [(j * n + i, (j + 1) * n + i, (j + 1) * n + (i + 1) % n, j * n + (i + 1) % n) for j in range(len(rows) - 1) for i in range(n)] + [tuple(range(7 * n, 8 * n))[::-1]]), green, loose=True)
    for k in range(9):
        t = math.tau * k / 9
        c, s = math.cos(t), math.sin(t)
        m.add(tube([(0.1 * c, 0.335, 0.1 * s), (0.6 * c, 0.34, 0.6 * s), (1.16 * c, 0.345, 1.16 * s)], [0.035, 0.028, 0.012], 5, 2), (0xB9DB8C,))
        m.add(tube([(0.15 * c, -0.32, 0.15 * s), (0.7 * c, -0.17, 0.7 * s), (1.18 * c, 0.12, 1.18 * s)], [0.07, 0.05, 0.02], 5, 2), (0x3F7848,))
    m.add(lathe([(0.12, 0.33), (0.10, 0.355), (0, 0.36)], 8, wear=0), (0xD8E8A0,))


def vine_stem(m):
    """높이 1인 덩굴 줄기. 꼬인 가닥이 위아래로 이어진다."""
    for k in range(3):
        m.add(tube([(0.13 * math.cos(math.tau * (t + k / 3)), t, 0.13 * math.sin(math.tau * (t + k / 3))) for t in (i / 8 for i in range(9))], 0.10, 6, 1), (0x3F7848, 0x4A8550))
    for k in range(3):
        m.add(leaf(0.42, 0.26, 0.6, 0.3, 3), (0x5C9A5C, 0x6BA85C), (0.18 * math.cos(2.1 * k), 0.2 + 0.28 * k, 0.18 * math.sin(2.1 * k)), (-25, 90 - math.degrees(2.1 * k), 0))


# ---- 순서의 보석, 종, 구슬

def gem_round(m):
    m.add(lathe([(0, -0.5), (0.27, -0.44), (0.46, -0.20), (0.5, 0.0), (0.46, 0.20), (0.27, 0.44), (0, 0.5)], 9, wear=0), WHITE, loose=True)


def gem_spire(m):
    m.add(lathe([(0, -0.5), (0.34, -0.46), (0.5, -0.32), (0.34, 0.02), (0, 0.5)], 6, wear=0, turn=30), WHITE, loose=True)


def gem_bar(m):
    m.add(lathe([(0, -0.5), (0.30, -0.5), (0.5, -0.40), (0.5, 0.40), (0.30, 0.5), (0, 0.5)], 8, wear=0, turn=22.5), WHITE, tilt=(0, 0, 90), loose=True)


def gem_bezel(m):
    """보석을 무는 쇠고리. 안쪽 반지름은 1.05다."""
    m.add(rod(ring(1.12, 28), 0.06, 0.09, True), IRON)
    m.add(rod(ring(1.05, 28), 0.018, 0.11, True), BRASS)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        m.add(tube([(1.32 * math.cos(a), 1.32 * math.sin(a), 0), (1.15 * math.cos(a), 1.15 * math.sin(a), 0.10), (0.86 * math.cos(a), 0.86 * math.sin(a), 0.06)], [0.03, 0.075, 0.015], 6, 3), BRASS)
    for k in range(4):
        a = 90 * k
        m.add(lathe([(0.10, 0), (0.05, 0.06), (0.09, 0.13), (0, 0.32)], 6, wear=0), IRON, (-1.16 * math.sin(math.radians(a)), 1.16 * math.cos(math.radians(a)), 0), (0, 0, a))


def song_board(m):
    """쏠 순서를 적은 돌판. 뾰족아치 셋에 보석이 하나씩 놓인다. 앞면은 z=-0.35쯤이다."""
    z = -0.62
    m.add(cube(7.6, 3.0, 0.16, 0.03), (0x4A4552, 0x423D4A), (0, -1.5, z - 0.12))
    m.add(mould(frame(3.72, 1.42), [(-0.10, 0.0), (-0.08, 0.16), (0.02, 0.22), (0.08, 0.16), (0.16, 0.24), (0.22, 0.20), (0.22, -0.16)], True), TRIM, (0, 0, z + 0.05))
    for x in (-2.4, 0, 2.4):
        m.add(mould([(px + x, y) for px, y in arch(1.02, -1.3, 0.2, 1.4, 7)], [(-0.02, 0.0), (0, 0.14), (0.06, 0.18), (0.12, 0.12), (0.16, 0.0)]), TRIM, (0, 0, z + 0.05), shade=1.05)
        m.add(rod([(px + x, y) for px, y in arch(0.90, -1.3, 0.2, 1.24, 7)], 0.02, 0.03), BRASS, (0, 0, z + 0.09))
    for x in (-3.55, -1.2, 1.2, 3.55):
        gem(m, (x, 1.08, z + 0.05), 0.13, 0.08, BRASS)
        m.add(lathe([(0.10, -1.35), (0.10, -1.2), (0.055, -1.12), (0.055, 0.1), (0.10, 0.18), (0.13, 0.3)], 8, wear=0), TRIM, (x, 0, z + 0.14))
    for x in (-3.0, 3.0):
        finial(m, (x, 1.62, z), 1.0, BRASS)


def song_bell(m):
    """무쇠 멍에에 매단 청동 종. 원점은 매단 축이고 입술은 y=-1.12다."""
    profile = [(0.70, -1.12), (0.78, -1.10), (0.76, -1.03), (0.66, -0.93), (0.585, -0.84), (0.60, -0.80), (0.565, -0.76), (0.51, -0.58), (0.475, -0.36), (0.50, -0.33), (0.47, -0.29), (0.42, -0.17), (0.26, -0.09), (0.14, -0.06), (0.14, 0.02), (0, 0.02)]
    m.add(lathe(profile, 28, wear=0), BRONZE)
    m.add(lathe([(0, -1.09), (0.66, -1.09), (0.66, -1.125), (0, -1.125)], 24, wear=0), DARK)
    m.add(lathe([(0, -1.36), (0.10, -1.33), (0.15, -1.24), (0.10, -1.15), (0.04, -1.08), (0, -1.08)], 10, wear=0), IRON)
    m.add(tube([(-0.72, -0.12, 0), (-0.60, 0.12, 0), (-0.3, 0.17, 0), (0, 0.26, 0), (0.3, 0.17, 0), (0.60, 0.12, 0), (0.72, -0.12, 0)], [0.02, 0.09, 0.10, 0.14, 0.10, 0.09, 0.02], 8, 3), IRON)
    for x in (-0.28, 0.28):
        m.add(cube(0.09, 0.34, 0.30, 0.02), BRASS, (x, -0.08, 0))
    m.add(rod(arc(0, 0.48, 0.17, 360, 0, 14)[:-1], 0.045, 0.05, True), IRON)
    m.add(chain([(0, 0.62, 0), (0, 1.70, 0)], 0.25, 0.032, 5), IRON)


def bell_enamel(m):
    """어느 문의 종인지 알리는 칠보 띠와 방패"""
    m.add(lathe([(0.55, -0.72), (0.605, -0.70), (0.55, -0.46), (0.50, -0.44)], 28, wear=0), WHITE)
    m.add(lathe([(0.72, -1.065), (0.80, -1.07), (0.80, -1.125), (0.72, -1.13)], 28, wear=0), WHITE)
    for k in range(2):
        shield = [(-0.20, 0.17), (0.20, 0.17), (0.20, -0.05), (0.12, -0.2), (0, -0.3), (-0.12, -0.2), (-0.20, -0.05)]
        points = [(*p, 0) for p in shield] + [(x * 0.82, y * 0.82, 0.07) for x, y in shield] + [(0, 0, 0.10)]
        faces = [(i, i + 7, (i + 1) % 7 + 7, (i + 1) % 7) for i in range(7)] + [(i + 7, 14, (i + 1) % 7 + 7) for i in range(7)]
        m.add(bent(points, faces), WHITE, (0, 0.17, 0.12 if k == 0 else -0.12), (0, 180 * k, 0), 1.15, shade=1.1)


def armillary(m):
    """구슬을 두른 놋쇠 천구의. 반지름은 0.95다."""
    m.add(rod(ring(0.95, 32), 0.03, 0.05, True), BRASS)
    m.add(rod(ring(0.90, 32), 0.025, 0.035, True), BRASS, tilt=(90, 0, 0))
    m.add(rod(ring(0.98, 32), 0.018, 0.03, True), BRONZE, tilt=(0, 90, 0))
    for flip in (0, 180):
        m.add(lathe([(0.07, 0.95), (0.03, 1.02), (0.085, 1.10), (0, 1.30)], 6, wear=0), BRASS, tilt=(flip, 0, 0))


# ---- 떨어지는 돌, 등, 두레박, 줄

def debris(m):
    """궁륭에서 떨어져 나온 돌. 지름은 1이다."""
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=3, radius=0.5)
    cuts = [(Vector([random.uniform(-1, 1) for _ in range(3)]).normalized(), random.uniform(0.28, 0.42)) for _ in range(13)]
    for v in bm.verts:
        for way, far in cuts:
            over = v.co.dot(way) - far
            if over > 0:
                v.co -= way * over * 0.96
        v.co *= 1.12
    bmesh.ops.dissolve_limit(bm, angle_limit=math.radians(14), verts=bm.verts, edges=bm.edges)
    m.add(bm, (0x9C8468,))


def cage_lamp(m):
    """여섯 모 쇠등. 등불의 반지름이 1이 되게 키워 쓴다."""
    m.add(lathe([(0, -1.32), (0.10, -1.18), (0.06, -1.08), (0.45, -0.94), (0.80, -0.86), (0.84, -0.72), (0.74, -0.66), (0, -0.66)], 6, wear=0), IRON)
    m.add(lathe([(0.74, 0.62), (0.90, 0.66), (0.92, 0.78), (0.62, 0.98), (0.30, 1.16), (0.14, 1.36), (0.18, 1.42), (0.06, 1.52), (0, 1.52)], 6, wear=0), IRON)
    m.add(rod(arc(0, 1.62, 0.13, 360, 0, 12)[:-1], 0.035, 0.04, True), BRASS)
    for k in range(6):
        a = math.radians(60 * k)
        m.add(cube(0.10, 1.36, 0.10, 0.015), IRON, (0.78 * math.cos(a), -0.70, 0.78 * math.sin(a)), (0, -60 * k, 0))
        m.add(lathe([(0.06, 0), (0.03, 0.05), (0.06, 0.1), (0, 0.24)], 5, wear=0), BRASS, (0.86 * math.cos(a), 0.74, 0.86 * math.sin(a)))
        m.add(rod(arch(0.36, 0.0, 0.18, 0.56, 4), 0.025, 0.03), IRON, (0.69 * math.sin(a + math.pi / 6), 0.0, 0.69 * math.cos(a + math.pi / 6)), (0, 60 * k + 30, 0))


def lamp_glass(m):
    m.add(lathe([(0.50, -0.66), (0.66, -0.55), (0.68, 0.50), (0.60, 0.62)], 6, wear=0), (0xFFFFFF, 0xF0F0F0), loose=True)


def well_bucket(m):
    """지름 1로 줄여 둔 두레박. 높이는 -0.2에서 -1.8까지 그대로다."""
    for k in range(14):
        a = math.tau * k / 14
        m.add(cube(0.212, 1.45, 0.05, 0.012), OAK, (0.455 * math.sin(a), -1.72, 0.455 * math.cos(a)), (0, math.degrees(a), 0), shade=random.uniform(0.85, 1.1))
    m.add(lathe([(0, -1.70), (0.45, -1.70), (0.45, -1.64), (0, -1.64)], 14, wear=0), TIMBER)
    for y in (-0.42, -1.05, -1.58):
        m.add(lathe([(0.47, y - 0.06), (0.50, y - 0.05), (0.50, y + 0.05), (0.47, y + 0.06)], 28, wear=0), IRON)


def cord_rope(m):
    for k in range(3):
        m.add(tube([(0.034 * math.cos(math.tau * (2 * t + k / 3)), t, 0.034 * math.sin(math.tau * (2 * t + k / 3))) for t in (i / 14 for i in range(15))], 0.036, 5, 1), (0xA88450, 0xB8935C, 0x987444))


def cord_chain(m):
    m.add(chain([(0, 0, 0), (0, 0.99, 0)], 0.25 / 0.92, 0.036, 5), IRON)


def hook_ring(m):
    """줄을 거는 놋쇠 고리. 바깥 지름이 1이고 앞은 z축이다."""
    m.add(rod(ring(0.445, 28), 0.05, 0.06, True), BRASS)
    m.add(rod(ring(0.385, 28), 0.012, 0.07, True), IRON)
    for k in range(4):
        a = 45 + 90 * k
        m.add(lathe([(0.055, 0), (0.028, 0.03), (0.05, 0.075), (0, 0.17)], 6, wear=0), BRASS, (-0.48 * math.sin(math.radians(a)), 0.48 * math.cos(math.radians(a)), 0), (0, 0, a))
    m.add(cube(0.16, 0.10, 0.18, 0.02), IRON, (0, 0.45, 0))
    m.add(rod(arc(0, 0.62, 0.085, 360, 0, 12)[:-1], 0.025, 0.028, True), IRON)


# ---- 톱니의 길

def rail_track(m):
    """길이 2, 폭 0.5인 바닥의 홈. 침목 위에 쇠 두 줄이 지난다."""
    m.add(cube(2.0, 0.012, 0.50, 0), DARK)
    for side in (-1, 1):
        m.add(cube(2.0, 0.055, 0.10, 0.012), STEEL, (0, 0, side * 0.20))
        studs_at = [(x, side * 0.20) for x in (-0.75, -0.25, 0.25, 0.75)]
        for x, z in studs_at:
            m.add(lathe([(0.03, 0), (0.024, 0.012), (0.01, 0.018)], 6, wear=0), BRASS, (x, 0.055, z))
    for x in (-0.75, -0.25, 0.25, 0.75):
        m.add(cube(0.10, 0.03, 0.34, 0.01), IRON, (x, 0, 0))


def rail_stop(m):
    """톱니가 돌아서는 끝. 지름 0.8의 쇠판에 붉은 칠보를 넣었다."""
    m.add(lathe([(0.40, 0), (0.40, 0.05), (0.35, 0.08), (0.30, 0.08), (0.30, 0.05), (0, 0.05)], 20, wear=0), IRON)
    m.add(lathe([(0.29, 0.05), (0.24, 0.10), (0, 0.13)], 10, wear=0), RED, shade=1.2, loose=True)
    for k in range(5):
        a = math.tau * k / 5
        m.add(lathe([(0.03, 0), (0.024, 0.014), (0.01, 0.02)], 6, wear=0), BRASS, (0.35 * math.cos(a), 0.078, 0.35 * math.sin(a)))


def rail_rod(m):
    """허공을 지나는 길. 길이 1인 쇠막대다."""
    m.add(lathe([(0.045, -0.5), (0.045, 0.5)], 6, wear=0), STEEL, tilt=(0, 0, 90))
    m.add(lathe([(0.045, -0.09), (0.08, -0.06), (0.08, 0.06), (0.045, 0.09)], 8, wear=0), BRASS, tilt=(0, 0, 90))


# ---- 가시덩굴과 상자

def thorn_clump(m):
    """폭 2.2, 높이 1.05의 가시덩굴. 휜 줄기가 그물처럼 서로 엇갈린다. 넓은 바닥을 덮으므로 삼각형을 아낀다."""
    for k in range(5):
        a = (0.5, 2.1, 0.9, 2.6, 1.6)[k] + random.uniform(-0.2, 0.2)
        way, side = Vector((math.cos(a), 0, math.sin(a))), Vector((-math.sin(a), 0, math.cos(a)))
        tall, off = random.uniform(0.6, 1.0), side * (-0.75, -0.6, 0.65, 0.7, 0.0)[k]
        path = [way * -1.2 + off, way * -0.65 + off * 0.9 + Vector((0, tall * 0.75, 0)), off * 0.75 + Vector((0, tall, 0)), way * 0.6 + off * 0.9 + Vector((0, tall * 0.55, 0)), way * 1.2 + off * 1.1 + Vector((0, 0.05, 0))]
        m.add(tube(path, [0.05, 0.085, 0.03], 3, 1), (0x74505A, 0x82605E, 0x664658))
        for i in range(4):
            t = (i + 0.6) / 4.2 * 4
            p = path[int(t)].lerp(path[min(int(t) + 1, 4)], t % 1)
            m.add(lathe([(0.06, 0), (0, 0.30)], 3, wear=0), (0xE6D2C4, 0xF0E0D0), p, (random.uniform(-70, 70), random.uniform(0, 360), random.uniform(-70, 70)))
        for i in range(3):
            m.add(leaf(0.62, 0.42, 0.7, 0.3, 1), (0x4E7040, 0x5C7C48, 0x42603C), path[i + 1] * 0.95 - Vector((0, 0.12 + 0.12 * (i % 2), 0)), (random.uniform(-25, 15), random.uniform(0, 360), 0))


def iron_crate(m):
    """쇠를 두른 1.24m 상자. 원점은 가운데다."""
    m.add(cube(1.10, 1.10, 1.10, 0), TIMBER, (0, -0.55, 0))
    for turn in range(4):
        for k in range(4):
            m.add(block(0.27, 1.0, 0.035, 0.012), OAK, tuple(Matrix.Rotation(math.radians(90 * turn), 4, "Y") @ Vector((-0.42 + k * 0.28, -0.5, 0.55))), (0, 90 * turn, 0))
    for y in (-0.62, 0.46):
        for turn in range(4):
            m.add(cube(1.24, 0.16, 0.12, 0.02), OAK, tuple(Matrix.Rotation(math.radians(90 * turn), 4, "Y") @ Vector((0, y, 0.56))), (0, 90 * turn, 0))
    for k in range(4):
        m.add(block(0.25, 1.1, 0.02, 0.008), OAK, (-0.41 + k * 0.273, 0.56, 0.55), FLAT)
    for x in (-1, 1):
        for z in (-1, 1):
            m.add(cube(0.16, 1.24, 0.16, 0.025), IRON, (x * 0.555, -0.62, z * 0.555))
            m.add(cube(0.28, 0.22, 0.28, 0.025), IRON, (x * 0.50, 0.415, z * 0.50))


def crate_enamel(m):
    """네 옆면과 뚜껑의 방패꼴 칠보"""
    for turn in range(4):
        at = Matrix.Rotation(math.radians(90 * turn), 4, "Y") @ Vector((0, 0, 0.58))
        m.add(block(0.98, 0.30, 0.03, 0.012), WHITE, (at.x, -0.15, at.z), (0, 90 * turn, 0))
        gem(m, at + at.normalized() * 0.02, 0.24, 0.08, sides=4, tilt=(90, 90 * turn, 0))
    gem(m, (0, 0.57, 0), 0.34, 0.05, sides=4, tilt=(0, 0, 0))


def thunderhead(m):
    """바람으로 걷는 먹구름 한 덩이. 밑은 비를 머금어 어둡고 위는 희끗하다. 틈에 그늘을 구우면 자갈로 보인다."""
    for x, y, z, r in [(0, 0, 0, 0.46), (0.46, -0.10, 0.04, 0.36), (-0.48, -0.06, 0.02, 0.38), (0.22, 0.34, 0.02, 0.34), (-0.24, 0.30, 0.06, 0.32),
                       (0.16, -0.32, 0.12, 0.30), (-0.26, -0.34, 0.08, 0.30), (0.74, 0.10, 0.0, 0.22), (-0.78, 0.12, 0.0, 0.22), (0.04, 0.10, 0.30, 0.28)]:
        bm = bmesh.new()
        bmesh.ops.create_icosphere(bm, subdivisions=2, radius=r * 1.12)
        m.add(bm, (0xC2C8D0,), (x, y, z), size=(1.12, 0.92, 0.9), shade=0.86 + 0.3 * y)


OPEN = {"wall": False, "deep": 0.3}
export([
    ("PlateStone", plate_stone, OPEN), ("PlateTracery", plate_tracery, OPEN), ("PlateGem", plate_gem, OPEN),
    ("GateScreen", gate_screen, {"deep": 0.3}), ("GateEnamel", gate_enamel, {"deep": 0.3}), ("GateStrap", gate_strap, {"deep": 0.1}),
    ("LiftEdge", lift_edge, OPEN), ("LiftCorner", lift_corner, OPEN), ("LiftWorks", lift_works, OPEN),
    ("Foothold", foothold, {"deep": 0.2}), ("Footmark", footmark, {"deep": 0.1}), ("LeadedPane", leaded_pane, OPEN), ("IceTile", ice_tile, OPEN), ("IceSlab", lambda m: ice_tile(m, True), OPEN), ("IceCrest", lambda m: ice_tile(m, crest=True), OPEN),
    ("MillDrum", mill_drum, OPEN), ("BlindDoor", blind_door, {"deep": 0.3}), ("PadLeaf", pad_leaf, OPEN), ("VineStem", vine_stem, OPEN),
    ("GemRound", gem_round, OPEN), ("GemSpire", gem_spire, OPEN), ("GemBar", gem_bar, OPEN), ("GemBezel", gem_bezel, OPEN), ("SongBoard", song_board, OPEN),
    ("SongBell", song_bell, OPEN), ("BellEnamel", bell_enamel, OPEN), ("Armillary", armillary, OPEN), ("Debris", debris, OPEN),
    ("CageLamp", cage_lamp, OPEN), ("LampGlass", lamp_glass, {"glow": True}), ("WellBucket", well_bucket, OPEN), ("CordRope", cord_rope, OPEN), ("CordChain", cord_chain, OPEN),
    ("HookRing", hook_ring, OPEN), ("RailTrack", rail_track, OPEN), ("RailStop", rail_stop, OPEN), ("RailRod", rail_rod, OPEN),
    ("ThornClump", thorn_clump, OPEN), ("IronCrate", iron_crate, OPEN), ("CrateEnamel", crate_enamel, OPEN), ("Thunderhead", thunderhead, {"glow": True}),
])
