"""듣는 방. 창을 향해 둘러앉은 의자들의 객석과, 두 길과 계단, 벽감의 회랑, 울리는 쇠판, 노래하는 놋쇠 그릇을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/listen.py -- \\
    game/assets/dressing/listen.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다. 길이는 sim/src/throne/listen.rs의 수와 같아야 한다.
- 둥근 토막은 원점이 객석의 축이고 +x를 가운데로 길은 4도, 회랑은 6도를 차지한다. 원점의 높이는 윗길과 회랑은 y 0, 아랫길은 그 길의 윗면이다.
- 의자는 앉은 바닥의 가운데가 원점이고 앞이 +z다. 계단은 윗길의 안쪽 턱이 원점이고 +z로 내려간다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
import theatre
from kit import box, cloth, hoop, loft, rivets, solid, tube, worn
from theatre import at, courses, curb, split, sweep

TIER, PIT, LOW = (17.3, 21.7), (10.3, 17.3), -2.4
RISE = ((5.3, LOW), (4.8, LOW + 0.08), (4.3, LOW + 0.24), (0.0, 0.0))
OAK = (0x3E2A1E, 0x33221A, 0x4A3224)
EDGE = (0x6A4830, 0x765236)
PALE = (0x7C7670, 0x6E6A68, 0x88827A, 0x66625F)
FLAG = (0x6A6664, 0x5E5A5C, 0x74706C, 0x56545A)
MARBLE = (0x9A948C, 0x8E8882, 0xA69F92)
VELVET = (0x4A2238, 0x3E1C30, 0x562842)
DRAPE = (0x5C1E2E, 0x4C1826, 0x6A2636)
OLDGOLD = (0xA07C3E, 0x8E6C34)
BRONZE = (0x6A5434, 0x5C482E, 0x78603C)
VERDI = (0x4E6A5E, 0x5A7468)
TALLOW = (0xCFC2A0, 0xC0B290)


def paving(m, rings, wide, colors=FLAG):
    """닳은 돌을 어긋나게 깐 바닥. 돌마다 높이와 빛깔이 조금씩 다르다."""
    half = theatre.HALF
    for k, (a, b) in enumerate(rings):
        for s, e in split(-half, half, max(1, round(math.radians(2 * half) * (a + b) / 2 / wide) + k % 2), 0.0):
            gap = math.degrees(0.012 / a)
            m.add(curb((a + 0.012, b - 0.012), (-0.22, random.uniform(-0.018, 0.0)), (s + gap, e - gap), 0.004), colors, shade=random.uniform(0.80, 1.14))


# ---- 두 길

def tier(m):
    """윗길의 4도. 안쪽 턱 밑은 아랫길에서 보이는 벽이라 홍예를 새겼다."""
    half = theatre.HALF = 2.0
    a, b = TIER
    m.add(curb((a + 0.1, b), (-0.9, -0.1), (-half, half)), PALE, shade=0.45)
    paving(m, split(a + 0.58, b - 0.5, 4, 0.0), 1.05)
    m.add(curb((b - 0.5, b + 0.1), (-0.2, 0.0), (-half, half), 0.006), MARBLE, shade=0.8)
    # 닳은 턱돌과 쇠시리, 놋쇠 줄
    m.add(curb((a - 0.10, a + 0.56), (-0.26, -0.004), (-half + 0.03, half - 0.03), 0.01), MARBLE, shade=random.uniform(0.95, 1.1))
    m.add(curb((a + 0.30, a + 0.36), (-0.02, 0.006), (-half, half), 0.0), OLDGOLD)
    m.add(sweep([(a + 0.3, -0.26), (a - 0.03, -0.26), (a - 0.05, -0.33), (a + 0.06, -0.44), (a + 0.06, -0.54), (a + 0.3, -0.54)], (-half, half), 2), TRIM)
    m.add(curb((a + 0.16, a + 0.5), (LOW, -0.5), (-half, half)), PALE, shade=0.55)
    for t in (-1.0, 1.0):
        x = math.radians(t) * a
        path = [(x + px, y) for px, y in arch(0.46, LOW + 0.25, -1.35, 0.62, 5)]
        # 홍예는 축을 본다.
        m.add(mould(path, [(0, 0.0), (0, 0.10), (0.06, 0.12), (0.09, 0.0)]), TRIM, (a + 0.17, 0, 0), (0, -90, 0))
        m.add(cube(0.10, 1.3, 0.12, 0.02), TRIM, (a + 0.12, LOW + 0.2, x + 0.60))
    m.add(curb((a + 0.02, a + 0.3), (LOW, LOW + 0.24), (-half, half), 0.008), TRIM)


def well(m):
    """아랫길의 4도. 안쪽 턱 너머는 물이다."""
    half = theatre.HALF = 2.0
    a, b = PIT
    m.add(curb((a + 0.1, b), (-0.9, -0.1), (-half, half)), PALE, shade=0.4)
    paving(m, split(a + 0.62, b, 6, 0.0), 0.9)
    m.add(curb((a - 0.12, a + 0.60), (-0.30, -0.004), (-half + 0.04, half - 0.04), 0.012), MARBLE, shade=random.uniform(0.92, 1.1))
    m.add(curb((a + 0.34, a + 0.40), (-0.02, 0.006), (-half, half), 0.0), OLDGOLD)
    m.add(sweep([(a + 0.3, -0.30), (a - 0.05, -0.30), (a - 0.07, -0.38), (a + 0.06, -0.50), (a + 0.06, -0.62), (a + 0.3, -0.62)], (-half, half), 2), TRIM)
    courses(m, (a + 0.12, a + 0.5), -4.4, -0.6, 2, 0.46)


def flight(m):
    """두 길을 잇는 계단. 밟는 면은 비탈을 따라 낮은 단으로 닳았고 가운데에 바랜 융단이 깔렸다."""
    count = 14
    height = lambda z: next(y0 + (y1 - y0) * (z - z0) / (z1 - z0) for (z0, y0), (z1, y1) in zip(RISE, RISE[1:]) if z1 <= z <= z0)
    cuts = [5.3 * k / count for k in range(count + 1)]
    for z0, z1 in zip(cuts, cuts[1:]):
        y = height((z0 + z1) / 2)
        for x0, x1 in ((-1.62, -0.55), (-0.55, 0.5), (0.5, 1.62)):
            m.add(worn(cube(x1 - x0 - 0.02, 0.9, z1 - z0 + 0.05, 0.03), 0.010), MARBLE, ((x0 + x1) / 2, y - 0.9 + 0.05, (z0 + z1) / 2), shade=random.uniform(0.82, 1.05))
        m.add(worn(cube(1.5, 0.03, z1 - z0 + 0.06, 0.008), 0.006), DRAPE, (0, y + 0.05, (z0 + z1) / 2), shade=random.uniform(1.0, 1.3))
        for x in (-0.80, 0.80):
            m.add(cube(0.06, 0.035, z1 - z0 + 0.06, 0), OLDGOLD, (x, y + 0.05, (z0 + z1) / 2))
    # 양옆의 낮은 디딤벽
    for side in (-1, 1):
        for (z0, y0), (z1, y1) in zip(RISE, RISE[1:]):
            points = [(side * x, y, z) for x in (1.60, 1.84) for y, z in ((LOW - 0.1, z0), (y0 + 0.12, z0), (y1 + 0.12, z1), (LOW - 0.1, z1))]
            m.add(solid(points, [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], 0.02, 1), TRIM)
        m.add(cube(0.44, 0.62, 0.44, 0.04), TRIM, (side * 1.72, LOW, 5.3), shade=1.1)
        m.add(lathe([(0.10, 0), (0.22, 0.10), (0.24, 0.24), (0.12, 0.40), (0.05, 0.48), (0, 0.56)], 10, wear=0), OLDGOLD, (side * 1.72, LOW + 0.62, 5.3))


# ---- 듣는 의자

def ears(side):
    """등받이 옆으로 벌어진 귀의 윤곽."""
    return [(side * x, y) for x, y in ((0.62, 1.10), (0.86, 1.18), (1.06, 1.46), (1.14, 1.86), (1.06, 2.26), (0.86, 2.52), (0.66, 2.50))]


def listener(m):
    """귀가 달린 높은 의자. 앉는 자리는 비었고, 등받이의 좁은 틈이 듣는다. 뒤에도 틀이 있어 돌아앉은 것이 보인다."""
    for x in (-0.60, 0.60):
        m.add(lathe([(0.10, 0), (0.13, 0.05), (0.08, 0.14), (0.12, 0.30), (0.07, 0.44), (0.12, 0.62)], 8, wear=0), OAK, (x, 0, 0.55), shade=1.2)
        m.add(worn(cube(0.17, 2.62, 0.20, 0.03), 0.01), OAK, (x, 0, -0.52), shade=1.15)
        finial(m, (x, 2.60, -0.52), 0.8, OLDGOLD)
        # 팔걸이
        m.add(tube([(x, 1.05, -0.45), (x * 1.06, 1.12, 0.1), (x * 1.1, 1.02, 0.62), (x * 1.08, 0.84, 0.74)], [0.07, 0.08, 0.09, 0.06], 7, 3), EDGE)
        m.add(cube(0.09, 0.48, 0.09, 0.01), OAK, (x * 1.05, 0.58, 0.52), shade=1.2)
    m.add(box(1.36, 0.22, 1.20, 0.04, 0.008, 3), OAK, (0, 0.40, 0.04), shade=1.1)
    m.add(box(1.16, 0.18, 1.04, 0.08, 0.012, 3), VELVET, (0, 0.60, 0.06), shade=1.25)
    m.add(cube(1.40, 0.10, 0.06, 0.02), OLDGOLD, (0, 0.46, 0.66))
    # 등받이: 뾰족한 홍예와, 틈을 남기고 갈라진 벨벳
    path = arch(0.60, 0.66, 1.90, 0.92, 6)
    n = len(path)
    for z, order in ((-0.40, -1), (-0.62, 1)):
        m.add(bent([(x, y, z) for x, y in path], [tuple(range(n))[::order]]), VELVET, shade=1.1 if order < 0 else 0.8)
    for turn in (0, 180):
        m.add(mould(path, [(-0.09, 0.0), (-0.07, 0.10), (0.0, 0.14), (0.08, 0.09), (0.10, 0.0)]), EDGE, (0, 0, -0.41 if turn == 0 else -0.61), (0, turn, 0), shade=1.25)
    m.add(mould(arch(0.15, 1.00, 1.86, 0.30, 4), [(0, 0.0), (0, 0.06), (0.05, 0.08), (0.08, 0.0)]), OLDGOLD, (0, 0, -0.40), shade=1.2)
    # 뒤판에는 감은 눈꺼풀 같은 세 줄만 있다. 돌아앉으면 빛이 보이지 않는다.
    for y in (1.0, 1.45, 1.9):
        m.add(tube([(0.42, y + 0.12, -0.66), (0.0, y, -0.68), (-0.42, y + 0.12, -0.66)], 0.03, 5, 3), OLDGOLD)
    # 앞으로 모은 두 귀. 가죽에 놋쇠 테를 둘렀다.
    for side in (-1, 1):
        rim = ears(side)
        middle = (side * 0.74, 1.82, -0.36)
        points = [(x, y, -0.44 + 0.42 * (abs(x) - 0.62) / 0.52) for x, y in rim]
        shell = [middle] + points
        faces = [(0, k, k + 1) for k in range(1, len(rim))]
        for flip, z in ((1, 0.0), (-1, -0.05)):
            m.add(bent([(x, y, zz + z) for x, y, zz in shell], [f[::flip * side] for f in faces]), VELVET if flip > 0 else OAK, shade=1.5)
        m.add(tube(points, 0.045, 6, 3), OLDGOLD, shade=1.15)
        m.add(tube([(side * 0.70, 1.40, -0.36), (side * 0.90, 1.56, -0.24), (side * 0.94, 1.90, -0.20), (side * 0.80, 2.16, -0.30)], 0.028, 5, 3), OLDGOLD)
    crown = [(-0.36, 2.42), (0.0, 2.74), (0.36, 2.42)]
    m.add(mould(crown, [(-0.05, 0.0), (-0.03, 0.10), (0.05, 0.10), (0.07, 0.0)]), OLDGOLD, (0, 0, -0.54))
    finial(m, (0, 2.74, -0.52), 1.0, OLDGOLD)


def listener_slot(m):
    """등받이의 틈과 두 귀에서 새는 빛."""
    path = arch(0.15, 1.00, 1.86, 0.30, 4)
    m.add(bent([(x, y, -0.375) for x, y in path], [tuple(range(len(path)))[::-1]]), GLASS)
    for side in (-1, 1):
        m.add(tube([(side * 0.76, 1.50, -0.30), (side * 0.86, 1.66, -0.24), (side * 0.86, 1.88, -0.22), (side * 0.76, 2.02, -0.28)], [0.02, 0.05, 0.05, 0.02], 6, 3), GLASS)


def veil(m):
    """들킨 사람 위로 떨어지는 휘장. 위가 매듭지어진 천 자락이고 밑이 원점이다."""
    sides, rows = 40, ((0.16, 3.0), (0.34, 2.75), (0.62, 2.3), (0.86, 1.6), (1.0, 0.8), (1.12, 0.0))
    rings = []
    for r, y in rows:
        fold = 0.16 * (1.0 - y / 3.0) + 0.05
        rings.append([(r * (1 + fold * math.cos(9 * math.tau * k / sides + y)) * math.cos(math.tau * k / sides), y + 0.05 * math.sin(k * 1.7) * (y == 0), r * (1 + fold * math.cos(9 * math.tau * k / sides + y)) * math.sin(math.tau * k / sides)) for k in range(sides)])
    m.add(loft(rings, 0.0, False), DRAPE, shade=1.4)
    m.add(hoop(0.15, 0.10, 0.05, 14, 0), OLDGOLD, (0, 2.98, 0))
    m.add(lathe([(0.0, 3.0), (0.14, 3.06), (0.08, 3.22), (0.0, 3.3)], 8, wear=0), OLDGOLD)


def drape(m):
    """문간을 막은 휘장 한 폭. 막대에 걸린 위 끝이 원점이고 폭 1.75, 길이 1이라 게임이 높이만큼 늘인다. 걷히면 주름째 접혀 올라간다."""
    n = 27

    def ring(y, deep, thick):
        wave = lambda u: deep * math.sin(u * 4 * math.tau + 0.5 * math.sin(u * 9 + y * 2)) * (0.75 + 0.25 * math.sin(u * 13))
        edge = [(u, wave(u)) for u in (k / n for k in range(n + 1))]
        return [((u - 0.5) * 1.78, y, z + thick) for u, z in edge] + [((u - 0.5) * 1.78, y, z - thick) for u, z in edge[::-1]]

    rows = ((-0.985, 0.17), (-0.80, 0.16), (-0.45, 0.135), (-0.12, 0.10), (-0.03, 0.05), (0.0, 0.07))
    m.add(loft([ring(y, d, 0.035) for y, d in rows], 0.0), DRAPE, shade=1.7)
    # 무거운 금실 단
    for low, high in ((-1.0, -0.965), (-0.94, -0.93)):
        m.add(loft([ring(low, 0.172, 0.05), ring(high, 0.170, 0.05)], 0.0), OLDGOLD, shade=1.2)
    for k in range(7):
        m.add(hoop(0.07, 0.05, 0.02, 8, 0), OLDGOLD, ((k + 0.5 - 3.5) * 0.25, 0.004, 0.0), (0, 0, 90))


# ---- 벽

def bay(m):
    """벽감 한 칸, 6도. 안쪽 기둥의 앞이 길의 바깥 턱이다. 뒤는 어둡지 않게 돌을 드러냈다."""
    half = theatre.HALF = 3.0
    inner, back = TIER[1] + 0.12, 24.1
    m.add(curb((inner, back + 0.4), (-0.25, 0.02), (-half, half)), MARBLE, shade=0.7)
    courses(m, (back, back + 0.5), 0.0, 7.6, 2, 0.6)
    # 칸을 나누는 다발기둥
    for t in (-half, half):
        for r, w, d in ((inner + 0.55, 0.30, 1.1),):
            m.add(cube(d, 4.0, w, 0.03), BRICK, at(r + 0.55, 0.0, t), (0, t, 0), shade=0.9)
        m.add(lathe([(0.26, 0.0), (0.28, 0.12), (0.22, 0.22), (0.17, 0.34), (0.16, 3.3), (0.20, 3.36), (0.17, 3.42), (0.30, 3.72), (0.31, 3.86)], 10, wear=0), TRIM, at(inner + 0.32, 0.0, t), shade=1.1)
    # 홍예와 그 위의 벽
    a = math.tan(math.radians(half)) * (inner + 0.4)
    path = arch(a - 0.16, 3.5, 3.86, a * 1.12, 6)
    for z, tone in ((0.0, 1.1), (0.45, 0.9)):
        m.add(mould(path, [(0, -0.35), (0, 0.0), (0.05, 0.08), (0.12, 0.04), (0.16, 0.12), (0.22, 0.0)]), TRIM, (inner + 0.36 + z, 0, 0), (0, -90, 0), shade=tone)
    top = 5.7
    n = len(path)
    for sign, z in ((1, 0.02),):
        points = [(x, y, z) for x, y in path] + [(x, top, z) for x, _ in path]
        m.add(bent(points, [(k, k + 1, n + k + 1, n + k) for k in range(n - 1)]), BRICK, (inner + 0.36, 0, 0), (0, -90, 0), shade=0.95)
    m.add(sweep([(inner + 0.7, 5.6), (inner + 0.30, 5.6), (inner + 0.18, 5.74), (inner + 0.18, 5.86), (inner + 0.02, 6.0), (inner + 0.02, 6.16), (inner + 0.7, 6.3), (back + 0.2, 6.5), (back + 0.2, 5.6)], (-half, half), 3), TRIM, shade=1.05)
    for k in range(5):
        m.add(cube(0.16, 0.22, 0.16, 0.02), TRIM, at(inner + 0.30, 5.38, -half + 1.2 * k + 0.6))
    # 난간
    for k in range(6):
        t = -half + (k + 0.5)
        m.add(lathe([(0.07, 0), (0.05, 0.1), (0.085, 0.32), (0.045, 0.56), (0.07, 0.68)], 7, wear=0), TRIM, at(inner + 0.26, 6.2, t), shade=1.1)
    m.add(sweep([(inner + 0.10, 6.86), (inner + 0.42, 6.86), (inner + 0.42, 6.98), (inner + 0.26, 7.04), (inner + 0.10, 6.98)], (-half, half), 3), TRIM, shade=1.15)


def grate(m):
    """길에 박힌 놋쇠 울림판, 8.5도. 귀를 부르는 구멍이 뚫렸다. 밑의 빛은 게임이 그린다."""
    half = theatre.HALF = 4.25
    a, b = TIER[0] + 0.62, TIER[1] - 0.55
    for r0, r1 in ((a, a + 0.22), (b - 0.22, b)):
        m.add(curb((r0, r1), (-0.05, 0.035), (-half, half), 0.0), BRONZE, shade=1.3)
    for t in (-half, -half / 3, half / 3, half):
        w = math.degrees(0.10 / 19.5)
        t = max(-half + w, min(half - w, t))
        m.add(curb((a, b), (-0.05, 0.032), (t - w, t + w), 0.0), BRONZE, shade=1.3)
    m.add(curb((a, b), (-0.05, -0.02), (-half, half), 0.0), (0x1A1614,))
    # 퍼져 나가는 소리의 테
    for r in (0.42, 0.78, 1.14, 1.42):
        m.add(hoop(r - 0.05, 0.05, 0.09, 36, 0), BRONZE, (19.5, 0.006, 0), shade=1.5)
    for k in range(12):
        t = math.tau * k / 12
        m.add(cube(1.2, 0.03, 0.05, 0), BRONZE, (19.5 + 0.85 * math.cos(t), -0.01, 0.85 * math.sin(t)), (0, -math.degrees(t), 0), shade=1.3)
    m.add(lathe([(0.30, 0.0), (0.30, 0.03), (0.16, 0.05), (0, 0.05)], 16, wear=0), OLDGOLD, (19.5, 0, 0))
    m.add(rivets([tuple(at(r, 0.035, t)) for r in (a + 0.11, b - 0.11) for t in (-3.9, -2.4, -0.8, 0.8, 2.4, 3.9)], 0.05, (0, 1, 0)), OLDGOLD)


def bowl(m):
    """물 위에 뜬 노래하는 그릇. 창에서 내려온 노래가 여기서 물결로 번진다."""
    m.add(lathe([(0.5, -0.4), (0.62, -0.2), (0.4, 0.0), (0.55, 0.1), (1.25, 0.32), (1.75, 0.80), (1.95, 1.35), (2.12, 1.5), (2.12, 1.58), (1.92, 1.56), (1.68, 0.92), (1.15, 0.5), (0.0, 0.42)], 36, wear=0.006), BRONZE, shade=1.5)
    for y, r in ((0.62, 1.60), (1.24, 1.93)):
        m.add(hoop(r - 0.01, 0.07, 0.05, 36, 0), OLDGOLD, (0, y, 0), shade=1.2)
    for k in range(12):
        t = 30 * k
        m.add(bar(foils(0, 0, 0.16, 4, 0.5, 3, 45), 0.04, 0.0, 0.04, True), VERDI, (1.86 * math.sin(math.radians(t)), 0.93, 1.86 * math.cos(math.radians(t))), (24, t, 0))
    for k in range(3):
        t = math.tau * k / 3
        m.add(tube([(2.1 * math.cos(t), 1.5, 2.1 * math.sin(t)), (2.5 * math.cos(t), 1.2, 2.5 * math.sin(t)), (2.4 * math.cos(t), 0.2, 2.4 * math.sin(t)), (2.9 * math.cos(t), -0.4, 2.9 * math.sin(t))], [0.10, 0.12, 0.14, 0.10], 8, 4), BRONZE, shade=1.3)


# ---- 공주의 창

ROUNDED = {"wall": False, "deep": 0.3}
FLAT = {"wall": False, "deep": 0.2}
GLOWING = {"glow": True}

BUILD = [
    ("HallTier", tier, ROUNDED), ("HallWell", well, ROUNDED), ("HallFlight", flight, FLAT),
    ("Listener", listener, ROUNDED), ("ListenerSlot", listener_slot, GLOWING), ("DroppedVeil", veil, ROUNDED),
    ("HallBay", bay, ROUNDED), ("HallGrate", grate, FLAT), ("SingingBowl", bowl, ROUNDED), ("HallDrape", drape, FLAT),
]

if __name__ == "__main__":
    export(BUILD)
