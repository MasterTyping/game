"""거꾸로 선 성. 천장이던 궁륭의 밑면을 밟는 길, 위로 자라는 다발기둥과 샹들리에, 머리 위에 붙은 바닥과 의자, 뒤집힌 문루와 첨탑이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/upside.py -- \\
    game/assets/dressing/upside.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py와 stump.py의 것이고 좌표도 같다: y가 위, +z가 앞. 크기는 sim/src/heart/upside.rs와 맞춘다.
모형은 모두 지금 놓일 모습 그대로, 곧 거꾸로 선 채로 짓는다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
sys.path.insert(0, str(Path(__file__).parent))
from gothic import *
from kit import rivets, rock, solid, worn
from stump import BRONZE, OAK, OLD, OPEN, RUST
from arms import GOLD, IRON, hoop, polar
from manor import LINEN, PLASTER, WINE, beam, slab

FLOOR, LEAN, LONG = 3.6, 0.42, 2.7
UPRIGHT = (0, 90, 0)


def across(z):
    """궁륭 단면의 높이."""
    out = max(0.0, abs(z) - (FLOOR - 0.1))
    return out * math.tan(LEAN)


def vault(m):
    """길이 3의 궁륭 한 토막. 원점은 밟는 면의 가운데고 +x로 이어진다. 회칠이 벗겨진 천장 벽돌과 가로지른 갈비다."""
    edges = [-6.05, -5.2, -4.35, -3.5, -2.35, -1.2, 0.0, 1.2, 2.35, 3.5, 4.35, 5.2, 6.05]
    for i in range(3):
        for a, b in zip(edges, edges[1:]):
            x0, x1 = -1.5 + i + 0.012, -0.5 + i - 0.012
            sink = random.uniform(0.0, 0.03)
            bare = random.random() < 0.34
            pts = [(x, across(z) - sink - drop, z) for drop in (0.42, 0.0) for x, z in ((x0, a + 0.012), (x1, a + 0.012), (x1, b - 0.012), (x0, b - 0.012))]
            m.add(solid(pts, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)], 0.02, 1), OLD if bare else PLASTER, shade=random.uniform(0.85, 1.05) * (1.0 if bare else 1.25))
    # 밑: 짐이 얹혔던 거친 등
    for i in range(4):
        for j in range(10):
            z = -5.4 + 1.2 * j
            m.add(worn(cube(0.74, 0.55, 1.18, 0), 0.06, 2), OLD, (-1.12 + 0.75 * i, across(z) - 0.95 - random.uniform(0, 0.2), z), shade=random.uniform(0.55, 0.8))
    # 가장자리의 돌림띠. 위로는 벽이었던 자리가 들쭉날쭉 끊겼다.
    for side in (-1, 1):
        m.add(mould([(-1.5, 0), (1.5, 0)], [(-0.3, 0.0), (0.18, 0.04), (0.3, 0.16), (0.42, 0.1), (0.42, -0.2), (-0.3, -0.2)]), TRIM, (0, across(6.0), side * 6.05), (0, 0 if side > 0 else 180, 0), shade=0.95)
        for i in range(3):
            if random.random() < 0.5:
                m.add(worn(cube(0.92, random.uniform(0.25, 0.8), 0.5, 0.04), 0.05, 2), OLD, (-1.0 + i, across(6.0) + 0.35, side * 6.25), shade=random.uniform(0.8, 1.05))


def rib(m):
    """궁륭을 가로지르는 갈비. 원점은 용마루의 가운데. 발에 걸리지 않게 낮고, 가운데에 이맛돌이 거꾸로 박혔다."""
    zs = [-6.0 + 0.6 * k for k in range(21)]
    for a, b in zip(zs, zs[1:]):
        pts = [(x, across(z) + y, z) for y, half in ((-0.5, 0.4), (0.05, 0.3)) for x, z in ((-half, a + 0.01), (half, a + 0.01), (half, b - 0.01), (-half, b - 0.01))]
        m.add(solid(pts, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)], 0.03, 1), TRIM, shade=random.uniform(0.95, 1.2))
    m.add(lathe([(0.0, -0.3), (0.85, -0.3), (0.8, 0.02), (0.55, 0.07), (0.0, 0.07)], 16, wear=0), TRIM, shade=1.1)
    for k in range(6):
        a = math.tau * k / 6
        m.add(lathe([(0.17, 0), (0.13, 0.04), (0, 0.05)], 8, wear=0), GOLD, polar(0.45, a, 0.06), shade=0.9)


def column(m):
    """용마루에서 위로 자라는 다발기둥. 원점은 기둥의 발(본디 머리), 높이 13. 기둥머리의 잎이 아래로 벌어져 있다."""
    for k, (dx, dz) in enumerate([(0, 0)] + [(0.52 * math.cos(math.tau * i / 6), 0.52 * math.sin(math.tau * i / 6)) for i in range(6)]):
        r = 0.46 if k == 0 else 0.17
        m.add(lathe([(r * 1.9, 0.0), (r * 1.75, 0.25), (r * 1.15, 0.9), (r * 1.3, 1.0), (r, 1.12), (r, 11.7), (r * 1.3, 11.9), (r * 1.1, 12.1), (r * 1.7, 12.5), (r * 1.7, 13.0), (0, 13.0)], 12 if k == 0 else 8, wear=0), TRIM, (dx, 0, dz), shade=random.uniform(0.85, 1.05))
    for y in (4.6, 8.4):
        m.add(hoop([(0.5, y), (0.86, y), (0.92, y + 0.14), (0.86, y + 0.28), (0.5, y + 0.28)], 12), TRIM, shade=1.1)
    for k in range(10):
        a = math.tau * k / 10
        m.add(solid([(*polar(0.55, a - 0.24, 0.95),), (*polar(0.55, a + 0.24, 0.95),), (*polar(1.02, a + 0.12, 0.3),), (*polar(1.02, a - 0.12, 0.3),), (*polar(0.42, a - 0.24, 0.9),), (*polar(0.42, a + 0.24, 0.9),), (*polar(0.8, a + 0.12, 0.2),), (*polar(0.8, a - 0.12, 0.2),)], [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]), TRIM, shade=1.15)
    m.add(cube(1.9, 0.3, 1.9, 0.05), TRIM, (0, 12.9, 0), shade=0.9)
    m.add(cube(1.7, 0.18, 1.7, 0.05), TRIM, (0, -0.1, 0), shade=1.05)


def tree(m):
    """천장에서 위로 뻣뻣이 선 샹들리에. 쇠사슬이 줄기고 촛대가 가지다. 높이 5.2, 초의 끝은 y 3.35(반지름 1.5)와 4.35(0.85)."""
    m.add(lathe([(0.62, 0), (0.5, 0.12), (0.2, 0.3), (0.26, 0.42), (0, 0.5)], 14, wear=0), BRONZE, shade=1.0)
    for k in range(9):
        y = 0.45 + 0.33 * k
        m.add(tube([(0.13 * math.cos(math.tau * i / 10) * (k % 2), y + 0.23 * math.sin(math.tau * i / 10), 0.13 * math.cos(math.tau * i / 10) * (1 - k % 2)) for i in range(11)], [0.045] * 11, 5, 1), RUST, shade=1.9)
    m.add(lathe([(0.1, 3.3), (0.3, 3.5), (0.16, 3.8), (0.34, 4.3), (0.14, 4.7), (0.2, 4.9), (0, 5.2)], 12, wear=0), BRONZE, shade=1.1)
    for r, y, n in ((1.5, 3.9, 8), (0.85, 4.75, 5)):
        m.add(hoop([(r - 0.06, y - 0.05), (r + 0.06, y - 0.05), (r + 0.06, y + 0.12), (r - 0.06, y + 0.12)], 32), RUST, shade=1.8)
        for k in range(n):
            a = math.tau * k / n
            m.add(tube([polar(0.15, a, y + 0.25), polar(r * 0.55, a, y + 0.42), polar(r, a, y)], [0.05, 0.045, 0.04], 5, 3), RUST, shade=1.9)
            m.add(lathe([(0.17, y - 0.08), (0.1, y + 0.02), (0, y + 0.02)], 9, wear=0), BRONZE, polar(r, a), shade=1.2)
            # 초는 바닥 쪽으로 매달려 녹다 굳었다.
            m.add(lathe([(0.05, y - 0.42), (0.075, y - 0.36), (0.08, y - 0.08), (0, y - 0.08)], 7, wear=0), WAX, polar(r, a), shade=1.1)


def above(m):
    """머리 위에 거꾸로 붙은 홀의 바닥. 12 x 15고 원점은 바닥 밑면의 가운데다. 긴 의자와 붉은 깔개가 매달려 있다."""
    for i in range(6):
        for j in range(8):
            if (i * 7 + j * 3) % 17 == 0:
                continue
            m.add(worn(cube(1.95, 0.5, 1.83, 0.04), 0.03, 1), OLD, (-5 + 2 * i, random.uniform(0.0, 0.06), -6.55 + 1.87 * j), shade=random.uniform(0.6, 0.85))
    m.add(cube(12, 0.4, 15, 0), DARK, (0, 0.5, 0), shade=1.4)
    m.add(cube(12, 0.06, 2.3, 0.01), WINE, (0, -0.05, 0), shade=1.1)
    for z in (-1.02, 1.02):
        m.add(cube(12, 0.07, 0.14, 0.01), GOLD, (0, -0.06, z), shade=0.7)
    for side in (-1, 1):
        for k in range(4):
            x = -4.5 + 3 * k
            if (k, side) == (2, 1):
                continue
            z = side * 4.1
            m.add(cube(0.95, 0.12, 4.4, 0.02), OAK, (x, -0.95, z), shade=1.2)
            m.add(cube(0.14, 1.3, 4.4, 0.02), OAK, (x - 0.5, -2.0, z), (0, 0, -8), shade=1.3)
            for e in (-2.2, 2.2):
                m.add(slab((-0.62, 0.0), (0.55, 0.0), (0.5, -1.2), (-0.5, -2.15), z + e - 0.09, z + e + 0.09), OAK, (x, 0, 0), shade=1.45)
    # 떨어질 듯 매달린 문짝
    m.add(cube(2.2, 0.16, 4.0, 0.03), OAK, (4.4, -0.3, 4.2), (6, 12, 4), shade=1.1)
    for z in (3.2, 5.2):
        m.add(cube(2.3, 0.2, 0.22, 0.02), RUST, (4.4, -0.33, z), (6, 12, 4), shade=1.6)


def gallery(m):
    """서쪽 층계참의 북쪽 벽. 14 x 7.5고 원점은 벽 앞면의 왼쪽 아래다(앞이 +z). 창과 난간이 거꾸로다. 문 자리(x 3~7)는 비워 두었다."""
    for row in range(11):
        y = 0.68 * row
        x = -0.5 * (row % 2)
        while x < 14:
            w = random.uniform(0.9, 1.5)
            a, b = max(0.0, x), min(14.0, x + w)
            x += w
            if b - a < 0.15 or (2.9 < (a + b) / 2 < 7.1 and y < 4.8):
                continue
            m.add(worn(cube(b - a - 0.02, 0.66, 0.55, 0.04), 0.03, 2), OLD, ((a + b) / 2, y, -0.28 + random.uniform(-0.04, 0.03)), shade=random.uniform(0.75, 1.05))
    m.add(cube(14, 7.5, 0.1, 0), DARK, (7, 0, -0.55), shade=2.0)
    for c in (9.2, 12.0):
        # 뾰족한 끝이 아래로 간 창
        hole = [(-0.8, 6.2), (-0.8, 3.2), (-0.45, 2.2), (0, 1.5), (0.45, 2.2), (0.8, 3.2), (0.8, 6.2)]
        m.add(bar(hole, 0.28, -0.1, 0.22), TRIM, (c, 0, 0), shade=1.2)
        m.add(solid([(c + x, y, 0.02) for x, y in hole] + [(c + x, y, 0.05) for x, y in hole], [tuple(range(7)), tuple(range(7, 14))] + [(k, (k + 1) % 7, 7 + (k + 1) % 7, 7 + k) for k in range(7)]), CREST, shade=1.25)
        for x in (-0.3, 0.3):
            m.add(cube(0.09, 3.6, 0.14, 0.01), TRIM, (c + x, 2.6, 0.08), shade=0.8)
        m.add(cube(2.1, 0.3, 0.6, 0.05), TRIM, (c, 6.3, 0.05), shade=1.1)
    for x in (0.4, 7.7, 10.6, 13.6):
        m.add(lathe([(0.34, 0), (0.22, 0.4), (0.2, 0.6), (0.2, 6.6), (0.34, 6.9), (0.34, 7.5), (0, 7.5)], 10, wear=0), TRIM, (x, 0, 0.12), shade=1.05)
    m.add(cube(14, 0.36, 0.9, 0.05), TRIM, (7, 7.2, 0), shade=1.0)


def sluice(m):
    """창살이 걸린 가로벽. 원점은 문턱의 가운데, z로 12, 위로 14다. y 3에서 6.6까지는 뚫린 창이라 종이 보인다."""
    for row in range(11):
        y = 6.6 + 0.68 * row
        n = 8
        for k in range(n):
            w = 12.6 / n
            m.add(worn(cube(0.95, 0.66, w - 0.02, 0.04), 0.03, 2), OLD, (random.uniform(-0.03, 0.03), y, -6.3 + w * (k + 0.5) + 0.3 * (row % 2 - 0.5)), shade=random.uniform(0.7, 1.0))
    for y, s in ((2.75, 1.1), (6.5, 1.15)):
        m.add(cube(1.2, 0.34, 12.6, 0.05), TRIM, (0, y, 0), shade=s)
    for z in (-6.1, -3.05, 3.05, 6.1):
        m.add(lathe([(0.3, 3.0), (0.2, 3.3), (0.17, 3.5), (0.17, 6.0), (0.28, 6.3), (0.28, 6.5), (0, 6.5)], 10, wear=0), TRIM, (0, 0, z), shade=1.15)
    # 창 위의 거꾸로 된 문장과 매달린 쇠사슬 도르래
    m.add(bar([(-1.2, 12.6), (-1.2, 9.4), (0, 7.7), (1.2, 9.4), (1.2, 12.6), (-1.2, 12.6)], 0.22, -0.6, -0.42), GOLD, tilt=UPRIGHT, shade=0.85)
    m.add(solid([(-0.56, y, z) for z, y in ((-1.1, 12.5), (-1.1, 9.4), (0, 7.9), (1.1, 9.4), (1.1, 12.5))] + [(-0.45, y, z) for z, y in ((-1.1, 12.5), (-1.1, 9.4), (0, 7.9), (1.1, 9.4), (1.1, 12.5))], [tuple(range(5)), tuple(range(5, 10))] + [(k, (k + 1) % 5, 5 + (k + 1) % 5, 5 + k) for k in range(5)]), WINE, shade=1.3)


def house(m):
    """거꾸로 선 문루. 원점은 아랫길의 바닥, 길이 지나는 쪽이 x다. 길을 온통 막고 z로 -12에서 12, y로 -14에서 16.5다. 뾰족한 홍예 하나만 뚫렸다."""
    half, high = 2.4, 5.4
    for row in range(38):
        y = -10.5 + 0.72 * row
        n = 16
        for k in range(n):
            z0, z1 = -12 + 1.5 * k + 0.37 * (row % 2), -12 + 1.5 * (k + 1) + 0.37 * (row % 2)
            for a, b in ([(z0, z1)] if y > high + 0.6 or y < -0.75 else [(z0, min(z1, -half - 0.55)), (max(z0, half + 0.55), z1)]):
                if b - a < 0.2:
                    continue
                m.add(worn(cube(1.4 + random.uniform(-0.05, 0.12), 0.7, b - a - 0.02, 0.05), 0.035, 1.5), OLD, (0, y, (a + b) / 2), shade=random.uniform(0.7, 1.0))
    # 홍예의 설주와 홍예돌
    for side in (-1, 1):
        for k in range(5):
            m.add(worn(cube(1.9, 0.7, 0.8, 0.05), 0.02, 2), TRIM, (0, 0.71 * k, side * (half + 0.35)), shade=random.uniform(1.0, 1.25))
        pts = [(half, 3.5), (half * 0.86, 4.2), (half * 0.55, 4.8), (0, high)]
        for p, q in zip(pts, pts[1:]):
            a, b = Vector(p), Vector(q)
            out = Vector((b.y - a.y, a.x - b.x)).normalized() * 0.75
            m.add(slab(*[(side * u.x, u.y) for u in (a, a + out, b + out, b)], -0.95, 0.95), TRIM, tilt=UPRIGHT, shade=random.uniform(1.05, 1.25))
    # 거꾸로 매달린 두 모퉁이 탑. 원뿔 지붕이 아래로 뾰족하다.
    for side in (-1, 1):
        for face in (-1, 1):
            at = (face * 0.9, 0, side * 8.4)
            m.add(lathe([(0, 1.6), (0.12, 2.0), (1.5, 6.4), (1.85, 6.8), (1.85, 7.1), (1.55, 7.2), (1.5, 15.4), (1.9, 15.8), (1.9, 16.6), (0, 16.6)], 14, wear=0), OLD, at, shade=0.95)
            m.add(lathe([(0, 1.5), (0.16, 2.0), (1.62, 6.42), (1.9, 6.5), (1.9, 6.82), (0, 6.82)], 14, wear=0), SLATE, at, shade=0.85)
            m.add(lathe([(0, 0.5), (0.14, 0.8), (0.05, 1.1), (0.16, 1.4), (0, 1.8)], 8, wear=0), GOLD, at, shade=0.9)
            for y in (8.6, 12.0):
                m.add(solid([(at[0] + face * (1.5 + d), y + b, at[2] + a) for d in (0.0, 0.05) for a, b in ((-0.3, 1.5), (-0.3, 0.5), (0, 0), (0.3, 0.5), (0.3, 1.5))], [tuple(range(5)), tuple(range(5, 10))] + [(k, (k + 1) % 5, 5 + (k + 1) % 5, 5 + k) for k in range(5)]), WAX, shade=1.5)
    # 거꾸로 난 총안과 돌림띠
    for k in range(9):
        z = -11.2 + 2.8 * k
        if abs(z) > 2.9:
            m.add(cube(2.3, 1.0, 1.3, 0.06), TRIM, (0, 6.5, z), shade=random.uniform(0.85, 1.05))
    m.add(cube(2.1, 0.4, 24, 0.06), TRIM, (0, 7.6, 0), shade=1.0)


def spike(m):
    """천장에서 거꾸로 자란 첨탑. 원점은 매달린 데(위)고 13m 내려간다. 창에 불이 켜져 있다."""
    n = 8
    for row in range(9):
        y = -0.8 - 0.74 * row
        for k in range(n):
            a0, a1 = (math.tau * (k + f + 0.5 * (row % 2)) / n for f in (0.015, 0.985))
            r = 1.75 + (0.2 if row in (0, 8) else 0.0)
            if row in (3, 4) and k % 2 == 0:
                continue
            pts = [(rr * math.cos(a), yy, rr * math.sin(a)) for yy in (y + 0.01, y + 0.72) for rr, a in ((r - 0.5, a0), (r, a0), (r, a1), (r - 0.5, a1))]
            m.add(solid(pts, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)], 0.04, 1), TRIM if row in (0, 8) else OLD, shade=random.uniform(0.75, 1.0))
    m.add(lathe([(1.2, -6.6), (1.2, 0)], 10, wear=0), WAX, shade=0.9)
    for k in range(8):
        a = math.tau * (k + 0.5) / 8
        m.add(lathe([(0, -7.0), (0.1, -6.8), (0.16, -5.2), (0.16, -0.4), (0, -0.4)], 6, wear=0), TRIM, polar(1.82, a), shade=1.1)
        m.add(tube([polar(1.85, a, -7.3), polar(1.0, a, -9.8), polar(0.22, a, -12.4)], [0.1, 0.08, 0.05], 5, 2), TRIM, shade=1.0)
    m.add(lathe([(0, -13.0), (0.1, -12.5), (0.75, -10.4), (1.95, -7.4), (2.1, -7.2), (2.1, -6.95), (0, -6.95)], 8, wear=0), SLATE, shade=0.9)
    m.add(lathe([(0, -14.0), (0.18, -13.6), (0.06, -13.3), (0.2, -13.0), (0, -12.6)], 8, wear=0), GOLD, shade=0.9)
    m.add(lathe([(2.2, -0.3), (2.0, -0.5), (1.6, -0.9), (0, -0.9)], 8, wear=0), OLD, shade=0.7)


def bend(m):
    """굽이의 팔각 돌판과, 구덩이까지 내려가는 기둥. 원점은 윗면의 가운데고 반지름 3.1이다."""
    for r0, r1, n in ((0.0, 1.0, 1), (1.02, 2.1, 9), (2.12, 3.1, 14)):
        if n == 1:
            m.add(lathe([(0, -0.3), (r1, -0.3), (r1, -0.01), (0, -0.01)], 14, wear=0), TRIM, shade=0.95)
            continue
        for k in range(n):
            a0, a1 = math.tau * (k + 0.03) / n, math.tau * (k + 0.97) / n
            pts = [polar(r, a, y) for y in (-0.42, -random.uniform(0.0, 0.03)) for r, a in ((r0, a0), (r1, a0), (r1, a1), (r0, a1))]
            m.add(solid(pts, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)], 0.03, 1), OLD, shade=random.uniform(0.85, 1.15))
    m.add(lathe([(1.5, -14), (1.5, -4.2), (1.9, -3.4), (2.9, -1.2), (3.05, -0.9), (3.05, -0.42), (0, -0.42)], 10, wear=0), OLD, shade=0.7)
    for k in range(10):
        a = math.tau * k / 10
        m.add(worn(cube(0.5, 1.9, 0.7, 0.05), 0.03, 2), TRIM, polar(2.3, a, -2.5), (0, 90 - math.degrees(a), 0), shade=random.uniform(0.7, 0.9))


SOLID = {"wall": False, "deep": 0.5}
BUILD = [
    ("FlipVault", vault, OPEN), ("FlipRib", rib, SOLID), ("FlipColumn", column, SOLID), ("FlipTree", tree, SOLID), ("FlipFloor", above, SOLID),
    ("FlipGallery", gallery, SOLID), ("FlipSluice", sluice, SOLID), ("FlipHouse", house, OPEN), ("FlipSpire", spike, SOLID), ("BendPad", bend, SOLID),
]

if __name__ == "__main__":
    export(BUILD)
