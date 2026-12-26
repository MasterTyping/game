"""기운 앞마당. 조각난 성벽 길의 돌판, 굴대에 얹힌 널과 받침 기둥, 사슬을 감는 문루, 회랑을 받친 홍예, 넘어진 탑이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/court.py -- \\
    game/assets/dressing/court.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py와 stump.py의 것이고 좌표도 같다: y가 위, +z가 앞. 크기는 sim/src/heart/court.rs와 맞춘다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
sys.path.insert(0, str(Path(__file__).parent))
from gothic import *
from kit import rivets, rock, solid, worn
from stump import BRONZE, OAK, OLD, OPEN, RUST, deck
from arms import GOLD, IRON, hoop
from manor import beam, slab

SUNK = 0.6
UPRIGHT = (0, 90, 0)


def plate(kind):
    """10 x 8.4 돌판. 원점은 윗면의 가운데다. 밑에는 끊어진 천장의 갈비가, 가장자리 밖에는 난간의 밑동이 남았다."""
    def make(m):
        deck(10.0, 8.4, 0.05, 2.6, (-1, 1), False)(m)
        # 끊어진 갈비. 저마다 다른 데서 부러졌다.
        for side in (-1, 1):
            for k, x in enumerate((-3.6, 0.2, 3.8)):
                stop = 3 + (k * 2 + kind + (side > 0)) % 3
                path = [(side * (0.4 + 3.6 * math.sin(math.radians(17 * n))), -5.2 + 3.9 * math.cos(math.radians(17 * n))) for n in range(stop + 1)]
                m.add(bar(path, 0.42, -0.24, 0.24), TRIM, (x, 0, 0), UPRIGHT, shade=random.uniform(0.75, 0.95))
        # 난간의 밑동. 부딪히는 상자 밖에 붙어 있어 발에 걸리지 않는다.
        for side in ((-1, 1) if kind else (-1,)):
            x = -4.6
            while x < 4.4:
                wide = random.uniform(0.7, 1.5)
                if random.random() < 0.55:
                    tall = random.uniform(0.1, 0.65)
                    m.add(worn(cube(wide - 0.05, tall + 0.7, 0.42, 0.05), 0.05, 2), OLD if tall < 0.7 else TRIM, (x + wide / 2, -0.7, side * 4.5), (0, random.uniform(-4, 4), 0), shade=random.uniform(0.85, 1.1))
                x += wide
        # 갈라진 틈과 튀어나온 부스러기
        for k in range(7):
            m.add(rock(random.uniform(0.18, 0.5), random.uniform(0.15, 0.4), random.uniform(0.18, 0.5), 2), OLD, (random.uniform(-4.6, 4.6), -0.06, random.choice((-1, 1)) * random.uniform(3.7, 4.3)), (0, random.uniform(0, 360), 0), shade=random.uniform(0.8, 1.05))
    return make


def leaf(m):
    """굴대에 얹힌 널. 원점은 굴대고 윗면은 0.6, x로 -7에서 7까지다. 서쪽 끝에 쇠추가 달렸다."""
    n = 26
    w = 14.0 / n
    for k in range(n):
        m.add(worn(cube(w - 0.04, 0.2, 6.3 + random.uniform(-0.12, 0.1), 0.02), 0.012, 2), OAK, (-7 + w * (k + 0.5), SUNK - 0.2 - random.uniform(0, 0.014), random.uniform(-0.04, 0.04)), shade=random.uniform(1.2, 1.8))
    for z in (-3.12, 3.12):
        m.add(cube(14.0, 0.62, 0.3, 0.05), RUST, (0, SUNK - 0.62 + 0.03, z), shade=1.35)
        m.add(rivets([(-6.4 + 0.8 * k, SUNK - 0.28, z * 1.05) for k in range(17)], 0.075, (0, 0, 1 if z > 0 else -1)), GOLD, shade=1.0)
        # 배를 받친 쇠살
        m.add(tube([(-6.2, 0.0, z * 0.9), (-3.4, -1.0, z * 0.9), (0, -1.35, z * 0.9), (3.4, -1.0, z * 0.9), (6.4, 0.0, z * 0.9)], [0.15], 6, 4), RUST, shade=1.4)
        for x in (-4.5, -2.4, 2.4, 4.5):
            m.add(tube([(x, 0.1, z * 0.9), (x, -1.28 + 0.045 * x * x, z * 0.9)], [0.08], 5, 1), RUST, shade=1.3)
        # 사슬을 맨 고리
        m.add(lathe([(0.0, 0), (0.34, 0), (0.34, 0.16), (0.2, 0.26), (0, 0.3)], 12, wear=0), BRONZE, (-6.5, SUNK, z), shade=1.2)
        m.add(tube([(-6.5 + 0.26 * math.cos(math.tau * k / 14), SUNK + 0.42 + 0.26 * math.sin(math.tau * k / 14), z) for k in range(15)], [0.07] * 15, 7, 1), RUST, shade=1.6)
    for x in (-3.4, 0.0, 3.4):
        m.add(cube(0.5, 0.07, 6.3, 0.02), IRON, (x, SUNK - 0.045, 0), shade=1.5)
        m.add(rivets([(x, SUNK + 0.02, -2.6 + 0.65 * k) for k in range(9)], 0.06, (0, 1, 0)), BRONZE, shade=1.1)
    # 쇠추. 굵은 띠를 두른 납덩이다.
    m.add(worn(cube(0.62, 2.06, 6.4, 0.08), 0.02, 2), IRON, (-6.66, -1.5, 0), shade=1.25)
    for z in (-2.2, 0.0, 2.2):
        m.add(cube(0.72, 2.12, 0.42, 0.05), RUST, (-6.66, -1.52, z), shade=1.6)
        m.add(rivets([(-7.03, -1.2 + 0.4 * k, z) for k in range(5)], 0.08, (-1, 0, 0)), GOLD, shade=1.1)
    m.add(cube(0.8, 0.16, 6.6, 0.04), GOLD, (-6.66, SUNK - 0.17, 0), shade=1.15)
    # 건너편 턱에 물리는 갈고리
    for z in (-1.7, 1.7):
        m.add(slab((6.4, -0.1), (7.35, -0.1), (7.35, -0.7), (7.05, -0.7), z - 0.28, z + 0.28), RUST, shade=1.5)
    m.add(cube(0.3, 0.1, 6.5, 0.02), GOLD, (6.86, SUNK - 0.08, 0), shade=1.1)
    m.add(lathe([(0.36, -3.9), (0.42, -3.7), (0.3, -3.5), (0.3, 3.5), (0.42, 3.7), (0.36, 3.9)], 14, wear=0), BRONZE, tilt=(90, 0, 0), shade=0.95)


def pivot(m):
    """널을 받친 기둥. 원점은 굴대고 구덩이까지 내려간다."""
    for k in range(24):
        w, y = 1.0 + 0.012 * k + (0.16 if k % 8 == 5 else 0.0), -2.49 - 0.74 * k
        cuts = (-3.5, -1.3, 0.9, 3.5) if k % 2 else (-3.5, -0.8, 1.4, 3.5)
        for a, b in zip(cuts, cuts[1:]):
            m.add(worn(cube(2.5 * w, 0.72, (b - a) * w - 0.03, 0.06), 0.04, 2), TRIM if k % 8 == 5 else OLD, (random.uniform(-0.08, 0.08), y, (a + b) / 2 * w), shade=random.uniform(0.75, 1.02) * (1 - 0.012 * k))
    for z in (-3.62, 3.62):
        m.add(slab((-1.1, -1.8), (1.1, -1.8), (0.5, 0.35), (-0.5, 0.35), z - 0.26, z + 0.26), OLD, shade=1.05)
        m.add(slab((-0.8, -0.1), (0.8, -0.1), (0.55, 0.55), (-0.55, 0.55), z - 0.34, z + 0.34), BRONZE, shade=1.1)
        m.add(rivets([(x, 0.15, z + (0.35 if z > 0 else -0.35)) for x in (-0.55, 0.55)], 0.1, (0, 0, 1 if z > 0 else -1)), GOLD, shade=1.2)


def gatehouse(m):
    """길이 지나는 쪽이 x인 문루. 원점은 문의 발치고 문은 z로 4.2, 높이 4.6이다. 두 탑의 꼭대기는 고르지 않게 무너졌다."""
    n = 10
    for side in (-1, 1):
        z = side * 3.65
        for row in range(30):
            y = -10.0 + 0.72 * row
            top = 10.6 - (2.2 if side > 0 else 0.0)
            if y > top:
                break
            for k in range(n):
                a0, a1 = (math.tau * (k + f + 0.5 * (row % 2)) / n for f in (0.012, 0.988))
                if y > top - 2.0 and random.random() < 0.3 + 0.25 * (y - top + 2.0):
                    continue
                r = 1.55 + (0.14 if row % 10 == 4 else 0.0)
                pts = [(rr * math.cos(a), yy, z + rr * math.sin(a)) for yy in (y + 0.01, y + 0.71) for rr, a in ((r - 0.6, a0), (r + random.uniform(-0.04, 0.03), a0), (r + random.uniform(-0.04, 0.03), a1), (r - 0.6, a1))]
                m.add(solid(pts, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)], 0.05, 1), TRIM if row % 10 == 4 else OLD, shade=random.uniform(0.82, 1.12))
        m.add(lathe([(0.98, -10), (0.98, top - 1.6)], 10, wear=0), DARK, (0, 0, z), shade=1.6)
        # 문 쪽의 네모난 설주
        for k in range(7):
            m.add(worn(cube(2.7, 0.66, 0.66, 0.05), 0.02, 2), TRIM, (0, 0.67 * k - 0.02, side * 2.43), shade=random.uniform(0.92, 1.15))
        # 사슬을 감는 바퀴
        for x in (-1.72,):
            m.add(cube(1.0, 0.3, 1.2, 0.05), RUST, (x + 0.3, 8.3 if side < 0 else 7.4, side * 3.1), shade=1.4)
            m.add(lathe([(0.3, -0.22), (0.8, -0.2), (0.62, -0.05), (0.62, 0.05), (0.8, 0.2), (0.3, 0.22)], 18, wear=0), BRONZE, (x, 8.95 if side < 0 else 8.05, side * 3.1), (90, 0, 0), shade=1.1)
    # 홍예와 그 위의 벽
    for k in range(9):
        a0, a1 = math.pi * k / 9, math.pi * (k + 1) / 9
        pts = [(rz * math.cos(a), 3.5 + ry * math.sin(a)) for rz, ry, a in ((2.12, 1.25, a0 + 0.01), (2.75, 1.95, a0 + 0.01), (2.75, 1.95, a1 - 0.01), (2.12, 1.25, a1 - 0.01))]
        m.add(slab(*pts, -1.4, 1.4), TRIM, tilt=UPRIGHT, shade=random.uniform(0.95, 1.2))
    for row in range(4):
        for k in range(4):
            if row == 3 and k in (1, 3):
                continue
            m.add(worn(cube(2.3 + random.uniform(-0.1, 0.1), 0.66, 1.03, 0.05), 0.03, 2), OLD, (0, 5.5 + 0.69 * row, -1.56 + 1.04 * k + 0.2 * (row % 2)), shade=random.uniform(0.85, 1.1))
    m.add(cube(2.9, 0.26, 4.6, 0.06), TRIM, (0, 5.28, 0), shade=1.1)
    # 문턱
    m.add(cube(2.9, 0.4, 4.3, 0.04), TRIM, (0, -0.4, 0), shade=0.95)


def pier(m):
    """회랑을 받친 홍예 한 칸. 폭 8이고 앞면이 +z다. 원점은 바닥 밑면의 앞쪽 가운데고 구덩이까지 내려간다."""
    for x in (-4.0, 4.0):
        for k in range(16):
            band = k in (2, 8)
            m.add(worn(cube(1.3 + (0.3 if band else 0), 1.45, 1.3 + (0.3 if band else 0), 0.08), 0.035, 1.5), TRIM if band else OLD, (x + random.uniform(-0.03, 0.03), -3.3 - 1.47 * k, -0.9), shade=random.uniform(0.8, 1.02) * (1 - 0.015 * k))
        # 앞에 붙은 다발기둥
        for dx in (-0.42, 0.0, 0.42):
            m.add(lathe([(0.17, -24), (0.17, -4.0), (0.27, -3.75), (0.17, -3.6), (0.2, -3.3), (0.34, -2.9), (0.34, -2.75), (0, -2.7)], 8, wear=0), TRIM, (x + dx, -1.35, -0.12 if dx else 0.0), shade=1.0)
    for low, r, gone in ((-4.75, 3.6, ()), (-13.4, 3.9, (4, 5, 6))):
        path = arch(3.35, low, low, r, 7, 1)
        for k, (outer, inner) in enumerate(zip(stones(path, 0.0, 0.62, 1.2, 0.03), stones(path, -0.26, 0.02, 0.7, 0.02))):
            if k in gone:
                continue
            m.add(outer, OLD, (0, 0, -1.5), shade=random.uniform(0.9, 1.1))
            m.add(inner, TRIM, (0, 0, -1.25), shade=random.uniform(0.95, 1.12))
        # 홍예의 어깨를 채운 돌
        for row in range(8 if not gone else 4):
            y = low + 0.62 * row
            for k in range(10):
                x = -3.6 + 0.8 * k + (0.2 if row % 2 else -0.2)
                rise = math.sqrt(max(0.0, (r + 0.62) ** 2 - (abs(x) - 0.3 + r - 3.35) ** 2)) if abs(x) < 4.2 else 0.0
                if low + rise < y + 0.3 and y < -0.45 and random.random() > (0.35 if gone else 0.0):
                    m.add(worn(cube(0.78, 0.6, 0.8, 0.05), 0.03, 2), OLD, (x, y, -0.95), shade=random.uniform(0.8, 1.05))
    # 바닥 밑을 두른 받침돌
    m.add(cube(8.0, 0.4, 1.6, 0.05), TRIM, (0, -0.42, -0.8), shade=1.05)
    for k in range(8):
        m.add(cube(0.42, 0.55, 0.9, 0.06), TRIM, (-3.5 + k, -0.95, -0.45), shade=random.uniform(0.9, 1.1))


def spire(m):
    """성벽에서 떨어져 비스듬히 박힌 탑. 밑동이 원점이고 높이 24, 여덟모다. 창의 불빛은 게임이 넣는다."""
    n, r = 16, 3.2
    windows = [(k, y) for k in (1, 5, 9, 13) for y in (6.0, 12.5, 18.0)]
    for row in range(32):
        y = 0.75 * row
        slim = r - 0.022 * y
        lip = row % 9 == 7
        for k in range(n):
            if any(abs(k + (0.25 if row % 2 else 0) - a) < 0.6 and b - 0.1 < y < b + 2.0 for a, b in windows):
                continue
            if y > 19.5 and random.random() < (y - 19.0) * 0.16 + (0.25 if k > 9 else 0):
                continue
            a0, a1 = (math.tau * (k + f + (0.25 if row % 2 else 0)) / n for f in (0.012, 0.988))
            out = slim + (0.22 if lip else random.uniform(-0.05, 0.04))
            pts = [(rr * math.cos(a), yy, rr * math.sin(a)) for yy in (y + 0.01, y + 0.74) for rr, a in ((slim - 0.55, a0), (out, a0), (out, a1), (slim - 0.55, a1))]
            m.add(solid(pts, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)], 0.04, 1), TRIM if lip else OLD, shade=random.uniform(0.8, 1.1))
    m.add(lathe([(2.45, 0), (2.2, 20.5)], 16, wear=0), DARK, shade=1.5)
    # 창마다 두른 문틀과 가운데 살
    for k, y in windows:
        a = math.tau * (k + 0.5) / n
        s = r - 0.022 * (y + 1)
        for off in (-0.62, 0.0, 0.62):
            m.add(cube(0.34 if off else 0.12, 2.2, 0.2 if off else 0.12, 0.03), TRIM, (s * math.cos(a) - off * math.sin(a), y, s * math.sin(a) + off * math.cos(a)), (0, -math.degrees(a), 0), shade=1.15)
        m.add(cube(0.5, 0.24, 1.6, 0.04), TRIM, (s * math.cos(a), y + 2.15, s * math.sin(a)), (0, -math.degrees(a), 0), shade=1.15)
        m.add(cube(0.6, 0.2, 1.6, 0.04), TRIM, (s * math.cos(a), y - 0.2, s * math.sin(a)), (0, -math.degrees(a), 0), shade=1.0)
    # 부러진 서까래
    for k in range(5):
        a = random.uniform(0, math.tau)
        m.add(tube([(0, 19.2, 0), (2.0 * math.cos(a), 21.0 + k * 0.5, 2.0 * math.sin(a))], [0.16, 0.12], 6, 1), OAK, shade=1.0)


BUILD = [
    ("CourtPlate", plate(0), OPEN), ("CourtShard", plate(1), OPEN), ("CourtLeaf", leaf, {"wall": False, "deep": 0.5}), ("CourtPivot", pivot, OPEN),
    ("CourtGate", gatehouse, OPEN), ("CourtPier", pier, OPEN), ("CourtSpire", spire, OPEN),
]

if __name__ == "__main__":
    export(BUILD)
