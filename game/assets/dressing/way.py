"""돌아가는 길. 사슬에 매달린 회랑 바닥, 쓰러져 구르는 탑과 금빛 문, 통째로 뒤집히는 본당이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/way.py -- \\
    game/assets/dressing/way.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py와 stump.py의 것이고 좌표도 같다: y가 위, +z가 앞. 크기는 sim/src/heart/way.rs와 맞춘다.
구르는 것의 원점은 굴대다. 여섯 면이 다 바닥이 되므로 안으로 튀어나온 것은 발에 걸리지 않을 만큼 얕다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
sys.path.insert(0, str(Path(__file__).parent))
from gothic import *
from kit import rivets, rock, solid, worn
from stump import BRONZE, OAK, OLD, RUST
from arms import GOLD, HEX, IRON, REACH, hoop, polar, spun
from manor import BLUE, WINE, beam, slab

LONG = 9.13
HALF, BAY = 7.0, 5.5
HOLE = (1.6, 3.0)
ACROSS = (0, 90, 0)


def ring_box(m, turn, at, size, colors, shade, bevel=0.0):
    """면 하나에 누운 돌. at은 돌의 윗면 가운데다."""
    bm = worn(cube(*size, bevel), 0.02, 2) if bevel else cube(*size, 0)
    m.add(bm, colors, at=spun(turn, (at[0], at[1] - size[1], at[2])), tilt=turn, shade=shade)


# ---- 흔들리는 돌판

def raft(m):
    """12 x 8.6의 떨어져 나온 회랑 바닥. 원점은 윗면의 가운데. 붉은 깔개가 길을 짚고, 네 귀의 쇠고리에 사슬이 걸린다."""
    m.add(cube(11.8, 0.34, 8.3, 0), DARK, (0, -0.62, 0), shade=2.0)
    for i in range(8):
        for j in range(6):
            x, z = -5.25 + 1.5 * i, -3.58 + 1.433 * j
            edge = j in (0, 5) or i in (0, 7)
            if edge and random.random() < 0.16:
                m.add(rock(0.55, 0.3, 0.5, 2), OLD, (x, -0.4, z), (0, random.uniform(0, 360), 0), shade=0.8)
                continue
            m.add(worn(cube(1.46, 0.34, 1.39, 0.04), 0.015, 2), TRIM if (i + j) % 2 else OLD, (x, -0.34 - random.uniform(0, 0.03), z), shade=random.uniform(0.95, 1.2) if (i + j) % 2 else random.uniform(0.62, 0.8))
    # 해진 깔개
    for a, b in ((-5.9, -2.1), (-2.0, 2.6), (2.75, 5.9)):
        m.add(cube(b - a, 0.03, 2.3, 0), WINE, ((a + b) / 2, 0.0, random.uniform(-0.05, 0.05)), shade=1.5)
        for z in (-1.02, 1.02):
            m.add(cube(b - a, 0.045, 0.13, 0), GOLD, ((a + b) / 2, 0.0, z), shade=0.95)
    # 난간의 밑동은 걷는 폭의 바로 밖에 남았다.
    for side in (-1, 1):
        x = -5.8
        while x < 5.3:
            w = random.uniform(0.8, 1.5)
            if random.random() < 0.6:
                m.add(worn(cube(w - 0.05, random.uniform(0.5, 1.15), 0.4, 0.05), 0.04, 2), TRIM, (x + w / 2, -0.45, side * 4.45), (0, random.uniform(-3, 3), 0), shade=random.uniform(0.85, 1.1))
            x += w
        # 바닥을 두른 쇠띠와 사슬을 거는 귀
        m.add(cube(12.1, 0.3, 0.2, 0.02), IRON, (0, -0.62, side * 4.3), shade=1.3)
        for x in (-5.0, 5.0):
            m.add(cube(0.5, 0.22, 0.8, 0.03), IRON, (x, -0.1, side * 4.35), shade=1.4)
            m.add(tube([(x + 0.3 * math.cos(t), 0.42 + 0.34 * math.sin(t), side * 4.45) for t in (math.tau * k / 10 for k in range(11))], [0.09] * 11, 6, 1), BRONZE, shade=1.2)
    for x in (-5.0, 0.0, 5.0):
        m.add(cube(0.36, 0.3, 8.8, 0.02), IRON, (x, -0.95, 0), shade=1.2)
    # 밑에는 부러진 궁륭의 갈비가 매달려 있다.
    for x in (-4.2, -1.2, 1.8, 4.6):
        for side in (-1, 1):
            stop = random.randint(2, 4)
            path = [(side * (0.3 + 3.8 * math.sin(math.radians(19 * n))), -4.6 + 3.6 * math.cos(math.radians(19 * n))) for n in range(stop + 1)]
            m.add(bar(path, 0.42, -0.22, 0.22), TRIM, (x, 0, 0), ACROSS, shade=random.uniform(0.7, 0.9))
    for k in range(34):
        x, z = random.uniform(-5.2, 5.2), random.uniform(-3.4, 3.4)
        deep = (1 - abs(x) / 7) * (1 - abs(z) / 5)
        m.add(rock(random.uniform(0.5, 1.0), random.uniform(0.6, 1.5) * (0.6 + deep), random.uniform(0.5, 0.9), 2), OLD, (x, -1.1 - 1.3 * deep, z), (0, random.uniform(0, 360), 0), shade=random.uniform(0.55, 0.8))


# ---- 쓰러진 탑

def tower(m):
    """쓰러진 탑 한 토막. 안벽의 여섯 면에 화살창이 나 있고, 떨어져 나간 나선 계단의 자국이 면마다 비껴 오른다."""
    for f in range(6):
        turn = (60 * f, 0, 0)
        scar = (-3.99 + 1.52 * f)
        for i in range(8):
            x = -LONG / 2 + LONG / 8 * (i + 0.5)
            n = 5 + i % 2
            w = (HEX + 0.02) / n
            for j in range(n):
                z = -HEX / 2 + w * (j + 0.5)
                if i in (2, 5) and abs(z) < 0.9:
                    continue
                step = abs(x - scar) < 0.6
                ring_box(m, turn, (x, -REACH - random.uniform(0.0, 0.03), z), (LONG / 8 - 0.05, 0.3, w - 0.05), TRIM if step else OLD, random.uniform(1.25, 1.5) if step else random.uniform(0.75, 1.15), 0.04 if (i + 2 * j) % 5 == 0 else 0)
        # 옆으로 누운 화살창. 밑에서 달빛이 샌다.
        for i in (2, 5):
            x = -LONG / 2 + LONG / 8 * (i + 0.5)
            wide = 3 * HEX / (5 + i % 2) if i % 2 == 0 else 2 * HEX / 6
            m.add(cube(0.34, 0.05, wide * 0.72, 0), CREST, at=spun(turn, (x, -REACH - 0.2, 0)), tilt=turn, shade=1.1)
            for dx in (-0.36, 0.36):
                m.add(cube(0.34, 0.26, wide - 0.05, 0.03), TRIM, at=spun(turn, (x + dx, -REACH - 0.26, 0)), tilt=turn, shade=1.2)
            for side in (-1, 1):
                m.add(cube(0.42, 0.25, wide * 0.15, 0), TRIM, at=spun(turn, (x, -REACH - 0.26, side * wide * 0.42)), tilt=turn, shade=1.1)
        m.add(cube(LONG, 0.12, HEX + 0.4, 0), DARK, at=spun(turn, (0, -REACH - 0.42, 0)), tilt=turn, shade=2.0)
        # 귀퉁이의 다발기둥은 구석에 숨는다.
        m.add(tube([(-LONG / 2, 0, 0), (LONG / 2, 0, 0)], [0.16, 0.16], 6, 1), TRIM, at=spun(turn, (0, -REACH - 0.02, HEX / 2 - 0.02)), shade=1.05)
        for x in (-LONG / 2 + 0.14, LONG / 2 - 0.14):
            m.add(cube(0.28, 0.1, HEX + 0.1, 0.02), IRON, at=spun(turn, (x, -REACH - 0.08, 0)), tilt=turn, shade=1.4)
    husk(m)


def husk(m):
    """둥근 바깥벽"""
    for j in range(5):
        a, b = -LONG / 2 + LONG / 5 * j, -LONG / 2 + LONG / 5 * (j + 1)
        for k in range(26):
            if random.random() < 0.07:
                continue
            s, e = (math.tau * (k + f + 0.5 * (j % 2)) / 26 for f in (0.01, 0.99))
            out = 7.35 - random.uniform(0, 0.12) + (0.22 if j in (0, 4) else 0)
            pts = [(x, r * math.cos(t), r * math.sin(t)) for x in (a + 0.02, b - 0.02) for r, t in ((6.75, s), (out, s), (out, e), (6.75, e))]
            m.add(solid(pts, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]), TRIM if j in (0, 4) else OLD, shade=random.uniform(0.75, 1.0))
    m.add(hoop([(6.5, -LONG / 2 + 0.1), (6.95, -LONG / 2 + 0.1), (6.95, LONG / 2 - 0.1), (6.5, LONG / 2 - 0.1)], 24), DARK, tilt=(0, 0, 90), shade=1.8)


def iron(m):
    """무거운 탑에만 두르는 쇠. 안에는 못 박은 띠가 여섯 면을 돌고, 바깥에는 쇠추가 매달린다."""
    for x in (-3.0, 0.0, 3.0):
        for f in range(6):
            turn = (60 * f, 0, 0)
            m.add(cube(0.62, 0.12, HEX + 0.12, 0.02), IRON, at=spun(turn, (x, -REACH - 0.06, 0)), tilt=turn, shade=1.5)
            m.add(cube(0.12, 0.14, HEX + 0.1, 0), RUST, at=spun(turn, (x, -REACH - 0.06, 0)), tilt=turn, shade=1.6)
            for dx in (-0.22, 0.22):
                m.add(rivets([(x + dx, -REACH + 0.06, -2.4 + 1.6 * k) for k in range(4)], 0.08, (0, 1, 0)), GOLD, tilt=turn, shade=1.0)
            if x == 0.0:
                m.add(worn(cube(1.5, 1.5, 1.5, 0.12), 0.03, 2), IRON, at=spun(turn, (x, -REACH - 3.3, 0)), tilt=turn, shade=1.2)
        m.add(hoop([(7.3, x - 0.45), (7.75, x - 0.45), (7.75, x + 0.45), (7.3, x + 0.45)], 24), RUST, tilt=(0, 0, 90), shade=1.2)


def plug(m):
    """끝을 막은 한 면. x=0에 서고 밑의 면 자리에 짓는다. 못 박은 널과 쇠띠다."""
    k = math.tan(math.pi / 6)
    n = 7
    for i in range(n):
        z0, z1 = (-REACH * k + 2 * REACH * k * (i + f) / n for f in (0.02, 0.98))
        top = lambda z: -max(abs(z) / k, 1.1)
        m.add(slab((z0, -REACH), (z1, -REACH), (z1, top(z1)), (z0, top(z0)), -0.13, 0.13), OAK, tilt=ACROSS, shade=random.uniform(0.55, 0.9))
    for r in (5.1, 3.4, 1.9):
        m.add(beam((-r * k, -r), (r * k, -r), 0.32, -0.22, 0.22), RUST, tilt=ACROSS, shade=1.3)
        for side in (-1, 1):
            m.add(rivets([(-(r * k) + 2 * r * k * (i + 0.5) / 5, -r, side * 0.24) for i in range(5)], 0.08, (0, 0, side)), BRONZE, tilt=ACROSS, shade=1.0)
    for side in (-1, 1):
        m.add(beam((side * REACH * k, -REACH), (side * 0.6 * k, -0.6), 0.3, -0.24, 0.24), IRON, tilt=ACROSS, shade=1.3)
    m.add(lathe([(0, -0.3), (0.75, -0.3), (0.8, 0), (0.75, 0.3), (0, 0.3)], 12, wear=0), IRON, tilt=(0, 0, 90), shade=1.3)


def gate(m):
    """금빛 문이 난 한 면. 열린 문틀이 구르는 탑 속에서 가장 먼저 보인다."""
    k = math.tan(math.pi / 6)
    wide, tall = HOLE
    for side in (-1, 1):
        m.add(beam((side * REACH * k, -REACH), (side * 0.6 * k, -0.6), 0.3, -0.24, 0.24), IRON, tilt=ACROSS, shade=1.3)
        x = side * (wide + 0.2)
        m.add(beam((x, -REACH), (x, -REACH + tall - 0.7), 0.4, -0.34, 0.34), GOLD, tilt=ACROSS, shade=1.5)
        m.add(beam((x, -REACH + tall - 0.75), (side * 0.75, -REACH + tall + 0.16), 0.4, -0.34, 0.34), GOLD, tilt=ACROSS, shade=1.5)
        for y in (0.35, 1.15, 1.95):
            for face in (-1, 1):
                m.add(lathe([(0, 0), (0.13, 0), (0.09, 0.08), (0, 0.11)], 8, wear=0), BRONZE, (face * 0.34, -REACH + y, x), (0, 0, -90 * face), shade=1.5)
        m.add(slab((side * 1.95, -REACH), (side * 3.1, -REACH), (side * 1.95, -REACH + 2.1), (side * 1.94, -REACH + 2.1), -0.1, 0.1), OAK, tilt=ACROSS, shade=0.7)
    m.add(beam((-0.85, -REACH + tall + 0.16), (0.85, -REACH + tall + 0.16), 0.42, -0.36, 0.36), GOLD, tilt=ACROSS, shade=1.6)
    m.add(lathe([(0, -0.42), (0.42, -0.42), (0.5, 0), (0.42, 0.42), (0, 0.42)], 12, wear=0), GOLD, (0, -REACH + tall + 0.25, 0), (0, 0, 90), shade=1.7)
    for z in (-0.6, 0.0, 0.6):
        m.add(tube([(0, -REACH + tall + 0.3, z), (0, -0.7 - abs(z), z * 0.5)], [0.07, 0.07], 6, 1), IRON, shade=1.4)
    m.add(lathe([(0, -0.3), (0.75, -0.3), (0.8, 0), (0.75, 0.3), (0, 0.3)], 12, wear=0), IRON, tilt=(0, 0, 90), shade=1.3)


def porch(m):
    """탑의 끝에 멎어 있는 벽. 원점은 문의 발치, x가 두께다. 문은 폭 3.2에 높이 3.0."""
    wide, tall = HOLE
    for row in range(19):
        y = 0.75 * row
        off = 0.55 * (row % 2)
        z = -8.5 - off
        while z < 8.5:
            w = random.uniform(1.0, 1.6)
            a, b = max(z, -8.5), min(z + w, 8.5)
            z += w
            # 위로 갈수록 둥글게 무너졌다.
            if b - a < 0.2 or math.hypot((a + b) / 2, max(y - 6.4, 0)) > 8.4 + random.uniform(-0.3, 0.3):
                continue
            for lo, hi in ((a, min(b, -wide - 0.45)), (max(a, wide + 0.45), b)) if y < tall + 0.5 else ((a, b),):
                if hi - lo > 0.15:
                    m.add(cube(0.5 + random.uniform(0, 0.12), 0.72, hi - lo - 0.03, 0), OLD, (0, y, (lo + hi) / 2), shade=random.uniform(0.6, 0.95))
    for side in (-1, 1):
        for k in range(4):
            m.add(worn(cube(0.95, tall / 4 - 0.02, (0.66, 0.5)[k % 2], 0.05), 0.02, 2), TRIM, (0, tall / 4 * k, side * (wide + 0.25 + 0.04 * (1 - k % 2) * 2)), shade=random.uniform(1.05, 1.25))
        m.add(lathe([(0.62, -10), (0.62, 6.0), (0.8, 6.3), (0.8, 6.8), (0.3, 8.6), (0, 9.4)], 8, wear=0), OLD, (0.15, 0, side * 7.9), shade=0.8)
    for k in range(7):
        m.add(worn(cube(0.95, 0.72, 4.6 / 7 - 0.02, 0.04), 0.02, 2), TRIM, (0, tall + 0.02, -2.3 + 4.6 / 7 * (k + 0.5)), shade=random.uniform(1.05, 1.25))
    # 문 위의 방패 돌과 쇠띠
    m.add(slab((-0.7, 4.0), (0.7, 4.0), (0.7, 5.2), (-0.7, 5.2), -0.4, 0.4), TRIM, tilt=ACROSS, shade=1.2)
    m.add(lathe([(0, -0.46), (0.42, -0.46), (0.42, 0.46), (0, 0.46)], 6, wear=0), BRONZE, (0, 4.6, 0), (0, 0, 90), shade=1.1)
    m.add(cube(0.4, 9.0, 17.0, 0), DARK, (0, -9.0, 0), shade=1.6)


# ---- 뒤집히는 본당. 판은 바닥 면의 자리에 눕혀 짓고, 원점은 굴대의 높이가 아니라 밟는 면의 가운데다.

def flags(m):
    """본당의 돌바닥. 검고 흰 돌에 붉은 깔개가 지난다."""
    for i in range(4):
        for j in range(10):
            z = -6.75 + 1.5 * j
            pale = (i + j) % 2
            m.add(cube(1.34, 0.28, 1.46, 0), TRIM if pale else OLD, (-2.06 + 1.375 * i, -0.28 - random.uniform(0, 0.03), z), shade=random.uniform(1.05, 1.25) if pale else random.uniform(0.5, 0.65))
    m.add(cube(BAY, 0.3, 15.1, 0), DARK, (0, -0.6, 0), shade=1.8)
    m.add(cube(BAY - 0.02, 0.03, 2.5, 0), WINE, (0, 0, 0), shade=1.6)
    for z in (-1.12, 1.12):
        m.add(cube(BAY - 0.02, 0.045, 0.14, 0), GOLD, (0, 0, z), shade=1.0)


def frames(m):
    """옆벽. 뾰족창 둘이 -z 쪽을 위로 두고 난다. 벽이 바닥이 되면 이 살 위를 걷는다."""
    tip = lambda x: 1.0 * (1 - (abs(x) / 1.02) ** 1.6) * 1.7
    for side in (-1, 1):
        c = side * BAY / 4
        inner = [(-1.02, 5.0), (-1.02, -2.2)] + [(x, -2.2 - tip(x)) for x in (-0.8, -0.5, 0.0, 0.5, 0.8)] + [(1.02, -2.2), (1.02, 5.0)]
        # 창틀과 가운데 살. 눕혀 놓은 길을 따라 두른다.
        for (x0, z0), (x1, z1) in zip(inner, inner[1:] + inner[:1]):
            p, q = Vector((x0, 0, z0)), Vector((x1, 0, z1))
            turn = -math.degrees(math.atan2((q - p).z, (q - p).x))
            m.add(cube((q - p).length + 0.12, 0.34, 0.3, 0.04), TRIM, tuple((p + q) / 2 + Vector((c, -0.28, 0))), (0, turn, 0), shade=random.uniform(1.05, 1.2))
        m.add(cube(0.16, 0.24, 8.6, 0.03), TRIM, (c, -0.2, 0.7), shade=1.1)
        for z in (-1.4, 1.0, 3.2):
            m.add(cube(2.0, 0.14, 0.09, 0), IRON, (c, -0.14, z), shade=1.4)
        # 창의 위와 아래, 창틀 바깥의 벽돌
        for j in range(3):
            m.add(cube(BAY / 2 - 0.04, 0.3, 0.76, 0.03), OLD, (c, -0.3, 5.6 + 0.8 * j - 0.02), shade=random.uniform(0.75, 1.0))
        for j in range(4):
            for e in (-1, 1):
                m.add(cube(0.66, 0.3, 0.86, 0), OLD, (c + e * 1.03, -0.31, -3.0 - 0.9 * j), shade=random.uniform(0.7, 1.0))
            if j > 0:
                m.add(cube(1.42, 0.3, 0.86, 0), OLD, (c, -0.31, -3.46 - 0.9 * j), shade=random.uniform(0.7, 1.0))
        for j in range(8):
            m.add(cube(0.32, 0.3, 0.96, 0), OLD, (side * 0.16 * 1.0, -0.31, 4.7 - 1.0 * j), shade=random.uniform(0.75, 1.0))
            m.add(cube(0.34, 0.3, 0.96, 0), OLD, (side * (BAY / 2 - 0.18), -0.31, 4.7 - 1.0 * j), shade=random.uniform(0.75, 1.0))


def lights(m):
    """옆벽의 색유리. 게임이 빛으로 그린다."""
    m.add(cube(BAY - 0.1, 0.05, 10.0, 0), LEAD, (0, -0.4, 0.4), shade=0.6)
    for side in (-1, 1):
        c = side * BAY / 4
        for i in range(2):
            for j in range(12):
                x, z = c + (i - 0.5) * 0.98, 4.7 - 0.72 * j
                for t in (-1, 1):
                    pts = [(x - 0.45, -0.3, z + 0.32 * t), (x + 0.45, -0.3, z + 0.32 * t), (x + 0.45 * t, -0.3, z - 0.32 * t)]
                    m.add(solid(pts, [(0, 1, 2)]), (random.choice(JEWELS) if random.random() < 0.55 else random.choice(GLASS),), shade=random.uniform(0.6, 1.1))


def vault(m):
    """천장. 별을 박은 푸른 궁륭판에 갈비가 엇갈린다. 갈비는 낮아 밟고 지난다."""
    for i in range(4):
        for j in range(8):
            m.add(cube(1.36, 0.28, 1.86, 0), BLUE, (-2.06 + 1.375 * i, -0.3 - random.uniform(0, 0.03), -6.56 + 1.875 * j), shade=random.uniform(1.0, 1.5))
    m.add(cube(BAY, 0.3, 15.1, 0), DARK, (0, -0.62, 0), shade=1.8)
    for j in range(2):
        z = -3.7 + 7.4 * j
        for side in (-1, 1):
            a, b = Vector((-BAY / 2, z - side * 3.7)), Vector((BAY / 2, z + side * 3.7))
            turn = -math.degrees(math.atan2(b.y - a.y, b.x - a.x))
            m.add(cube((b - a).length - 0.3, 0.16, 0.4, 0.05), TRIM, (0, -0.08, z), (0, turn, 0), shade=1.15)
        m.add(lathe([(0, -0.2), (0.62, -0.2), (0.58, 0.05), (0.3, 0.1), (0, 0.1)], 12, wear=0), GOLD, (0, 0, z), shade=1.0)
    for k in range(18):
        x, z = random.uniform(-2.4, 2.4), random.uniform(-6.6, 6.6)
        m.add(lathe([(0, -0.02), (0.13, -0.02), (0, 0.03)], 4, wear=0), GOLD, (x, 0, z), (0, random.uniform(0, 90), 0), shade=1.5)


def rib(m):
    """칸을 나누는 네모난 테. 네 귀퉁이에 다발기둥이 서고 바깥은 부벽이다. 원점은 굴대다."""
    for k in range(4):
        turn = (90 * k, 0, 0)
        m.add(cube(0.6, 0.42, 15.4, 0.06), TRIM, at=spun(turn, (0, -HALF - 0.32, 0)), tilt=turn, shade=1.15)
        m.add(cube(0.95, 0.7, 14.4, 0.06), OLD, at=spun(turn, (0, -HALF - 1.25, 0)), tilt=turn, shade=0.75)
        for d, r in ((0.0, 0.42), (0.62, 0.22)):
            for e in ((-1, 1) if d else (1,)):
                at = spun(turn, (0, -HALF + 0.12 + (d if e > 0 else 0), HALF - 0.12 - (d if e < 0 else 0)))
                m.add(tube([(-0.42, at[1], at[2]), (0.42, at[1], at[2])], [r, r], 8, 1), TRIM, shade=1.2)
        for z in (-4.6, 4.6):
            m.add(worn(cube(0.8, 0.6, 1.1, 0.05), 0.03, 2), OLD, at=spun(turn, (0, -HALF - 1.8, z)), tilt=turn, shade=0.7)


def ring(m):
    """본당 사이에 멎어 선 둥근 홍예. 원점은 굴대의 높이고 구덩이에서 솟은 두 기둥이 받친다."""
    n = 30
    for k in range(n):
        a0, a1 = math.tau * (k + 0.01) / n, math.tau * (k + 0.99) / n
        for j, (r0, r1, deep) in enumerate(((7.9, 9.0, 0.85), (9.0, 10.3, 0.62), (10.3, 10.9, 0.78))):
            if j == 2 and random.random() < 0.12:
                continue
            pts = [(r * math.sin(a), r * math.cos(a)) for r, a in ((r0, a0), (r1, a0), (r1, a1), (r0, a1))]
            m.add(slab(*pts, -deep + random.uniform(0, 0.06), deep - random.uniform(0, 0.06)), TRIM if j != 1 else OLD, tilt=ACROSS, shade=random.uniform(0.8, 1.15))
    for side in (-1, 1):
        for y in range(9):
            m.add(worn(cube(2.0 + 0.12 * (y % 2), 1.72, 3.2 - 0.1 * (y % 2), 0.08), 0.04, 2), OLD, (0, -9.0 - 1.75 * (y + 1), side * 7.6), shade=0.95 - 0.05 * y)
        m.add(cube(2.4, 0.5, 3.8, 0.08), TRIM, (0, -9.3, side * 7.6), shade=1.0)
    for a in (45, 135, 225, 315):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        for face in (-1, 1):
            m.add(lathe([(0, 0), (0.5, 0), (0.4, 0.16), (0, 0.22)], 10, wear=0), GOLD, (face * 0.62, 9.6 * s, 9.6 * c), (0, 0, -90 * face), shade=1.1)


SOLID = {"wall": False, "deep": 0.5}
INSIDE = {"wall": False, "deep": 0.3}
BUILD = [
    ("BankSlab", raft, SOLID), ("RollTower", tower, INSIDE), ("RollPlug", plug, SOLID), ("RollHole", gate, SOLID), ("RollPorch", porch, SOLID), ("RollIron", iron, SOLID),
    ("NaveFloor", flags, INSIDE), ("NaveFrame", frames, INSIDE), ("NaveLight", lights, {"wall": False, "glow": True}), ("NaveVault", vault, INSIDE), ("NaveRib", rib, SOLID), ("NaveRing", ring, SOLID),
]

if __name__ == "__main__":
    export(BUILD)
