"""모형 성. 둥근 두 서재의 책장 벽과 짐벌 탁자, 아홉 배로 커진 모형의 세 방, 미끄러지는 가구, 창밖의 거인 책상이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/model.py -- \\
    game/assets/dressing/model.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py와 stump.py의 것이고 좌표도 같다: y가 위, +z가 앞. 크기는 sim/src/heart/model.rs와 맞춘다.
모형의 방은 오래된 건축 모형이다: 회칠한 벽은 톱으로 잘린 나무 속이 보이고, 잔디는 물들인 털실, 톱니는 놋쇠다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
sys.path.insert(0, str(Path(__file__).parent))
from gothic import *
from kit import rivets, rock, solid, worn
from stump import BRONZE, OAK, OLD, OPEN, RUST
from arms import GOLD, IRON, hoop, polar, wedge
from kit import lathe, tube
from manor import LEATHER, LINEN, PLASTER, SOOT, beam, slab

R, TALL = 14.0, 13.0
SAWN = (0xB89868, 0xA88858, 0xC4A676)
MOSS = (0x3E5438, 0x4A6040, 0x34482E, 0x56683E)
HEDGE = (0x2E4630, 0x385238, 0x26402A)
TILE = (0x54706C, 0x48625E, 0x607C76, 0x8C8478)
CUT, THICK, GAP = 2.2, 0.6, 1.8
SCALE = 9.0
# sim의 WALLS와 LOW. 가운데(61, 0)에서 잰다.
WALLS = [((-27, -18), (-27, 18), 0.0), ((27, -18), (27, 18), 8.5), ((-27, -18), (27, -18), None), ((-27, 18), (27, 18), None),
         ((-9, -18), (-9, 18), 0.0), ((9, -18), (9, 18), -8.5), ((-9, -5), (9, -5), -1.0), ((9, 2), (27, 2), 14.25)]


def plain(r0, r1, a0, a1, low, high):
    """모서리를 깎지 않은 고리 토막."""
    points = [polar(r, a, y) for y in (low, high) for r, a in ((r0, a0), (r1, a0), (r1, a1), (r0, a1))]
    return solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)])


def study(m):
    """안쪽 반지름 14의 책장 벽. 아치는 +x에 있고 양쪽으로 10도씩 비었다. 북쪽 문이 설 자리는 놀이 쪽이 돌벽을 세운다."""
    span = math.tau / 36
    inside = lambda r, a, y: polar(r, a, y)
    face = lambda a: (0, 90 - math.degrees(a) + 180, 0)
    for k in range(1, 35):
        a0, a1 = span * k, span * (k + 1)
        kind = 1 if k // 3 % 3 == 1 else 0
        mid = (a0 + a1) / 2
        m.add(plain(R + 0.45, R + 1.05, a0, a1, 0, TALL), OAK, shade=0.7)
        # 밖에서 보면 서재는 모형 너머의 둥근 돌탑이다.
        for y in range(13):
            m.add(plain(R + 1.0, R + 1.3 + 0.04 * (y % 2), a0 + 0.004, a1 - 0.004, y + 0.01, y + 0.98), OLD, shade=random.uniform(0.75, 1.05))
        for y in (0.0, 3.3, 6.6, 9.9):
            m.add(plain(R - 0.12, R + 0.5, a0, a1, y, y + (0.5 if y == 0 else 0.22)), OAK, shade=1.3)
            if y > 9:
                continue
            low = y + (0.5 if y == 0 else 0.22)
            for shelf in (0.0, 1.5):
                if shelf:
                    m.add(plain(R + 0.0, R + 0.5, a0, a1, low + shelf - 0.12, low + shelf), OAK, shade=1.15)
                t = 0.10
                while t < 0.9:
                    w = random.uniform(0.07, 0.13) if kind == 0 else random.uniform(0.16, 0.3)
                    if random.random() < (0.13 if kind == 0 else 0.3):
                        t += w
                        continue
                    a = a0 + span * (t + w / 2)
                    wide = w * span * R - 0.02
                    if kind == 0 or random.random() < 0.3:
                        m.add(cube(wide, random.uniform(0.8, 1.25), 0.36, 0), LEATHER, inside(R + 0.2 + random.uniform(-0.05, 0.05), a, low + shelf), face(a), shade=random.uniform(0.9, 1.6))
                    elif random.random() < 0.5:
                        r = wide / 2
                        m.add(lathe([(0, 0), (r, 0), (r, 0.6), (r * 0.5, 0.8), (r * 0.55, 0.95), (0, 0.95)], 8, wear=0), random.choice((GLASS, BRONZE, TILE)), inside(R + 0.22, a, low + shelf), shade=random.uniform(0.6, 1.1))
                    else:
                        m.add(cube(wide, random.uniform(0.35, 1.0), 0.4, 0.02), random.choice((OAK, BRONZE, LINEN)), inside(R + 0.22, a, low + shelf), face(a), shade=random.uniform(0.8, 1.4))
                    t += w
        # 세 칸마다 선 기둥과, 그 사이 위의 뾰족한 살창
        if k % 3 == 1 or k == 34:
            a = a0 if k % 3 == 1 else a1
            m.add(cube(0.42, 9.9, 0.7, 0.04), OAK, inside(R + 0.08, a, 0.1), face(a), shade=1.5)
            m.add(lathe([(0.16, 0), (0.16, 2.3), (0.3, 2.5), (0.3, 2.62), (0, 2.62)], 8, wear=0), BRONZE, inside(R + 0.05, a, 10.1), shade=1.0)
        m.add(plain(R + 0.42, R + 0.6, a0, a1, 10.1, 12.7), PLASTER, shade=0.55)
        m.add(cube(0.12, 2.4, 0.16, 0.02), OAK, inside(R + 0.38, mid, 10.1), face(mid), shade=1.4)
        m.add(plain(R - 0.35, R + 1.35, a0, a1, 12.7, 13.2), OAK, shade=1.4)
        m.add(plain(R - 0.2, R - 0.1, a0, a1, 10.95, 11.05), BRONZE, shade=1.2)
    # 아치의 설주
    for side in (-1, 1):
        a = side * span
        m.add(cube(0.7, 5.4, 1.5, 0.05), TRIM, inside(R + 0.55, a, 0), face(a), shade=1.05)
    for k in range(8):
        a0, a1 = math.pi * k / 8, math.pi * (k + 1) / 8
        pts = [(rz * math.cos(a), 4.0 + ry * math.sin(a)) for rz, ry, a in ((2.0, 2.4, a0 + 0.01), (2.7, 3.2, a0 + 0.01), (2.7, 3.2, a1 - 0.01), (2.0, 2.4, a1 - 0.01))]
        m.add(slab(*pts, -0.75, 0.75), TRIM, (R + 0.55, 0, 0), (0, 90, 0), shade=random.uniform(0.95, 1.2))
    for side in (-1, 1):
        m.add(plain(R + 0.2, R + 1.0, min(side * span, side * 0.16), max(side * span, side * 0.16), 5.0, TALL), OAK, shade=1.0)
    m.add(plain(R + 0.2, R + 1.0, -span, span, 7.0, TALL), OAK, shade=1.0)
    m.add(plain(R - 0.35, R + 1.35, -span, span, 12.7, 13.2), OAK, shade=1.4)
    # 바닥: 쪽매를 두른 마루와 놋쇠 줄
    for r0, r1, n in ((6.9, 8.6, 32), (8.6, 10.3, 40), (10.3, 12.1, 48), (12.1, 14.2, 56)):
        for k in range(n):
            a0, a1 = math.tau * k / n, math.tau * (k + 1) / n
            m.add(plain(r0, r1, a0 + 0.002, a1 - 0.002, -0.3, -random.uniform(0.0, 0.012)), OAK, shade=random.uniform(0.95, 1.75))
    for r in (8.6, 12.1):
        m.add(hoop([(r - 0.05, -0.2), (r + 0.05, -0.2), (r + 0.05, 0.012), (r - 0.05, 0.012)], 64), BRONZE, shade=1.0)
    # 굴러다니는 사다리. 두 서재 어느 쪽으로 돌려 놓아도 북쪽 문을 가리지 않는 자리다.
    a = -2.5
    for off in (-0.045, 0.045):
        m.add(tube([polar(R - 1.35, a + off, 0.05), polar(R - 0.25, a + off, 9.8)], [0.07, 0.07], 6, 1), OAK, shade=1.9)
    for k in range(16):
        r = R - 1.33 + 1.08 * k / 16
        m.add(tube([polar(r, a - 0.045, 0.5 + 0.58 * k), polar(r, a + 0.045, 0.5 + 0.58 * k)], [0.045, 0.045], 5, 1), OAK, shade=1.9)


def porch(m):
    """서재와 모형을 잇는 길. x로 6.2, z로 3.6이고 원점은 바닥의 가운데다. 모형의 벽과 같은 높이로 잘린 벽널을 대었다."""
    for k in range(9):
        m.add(worn(cube(0.67, 0.3, 3.6, 0.02), 0.01, 2), OAK, (-2.76 + 0.69 * k, -0.3 - random.uniform(0, 0.012), 0), shade=random.uniform(1.0, 1.6))
    m.add(cube(6.2, 1.0, 4.6, 0.05), OAK, (0, -1.35, 0), shade=0.8)
    for side in (-1, 1):
        z = side * 2.12
        m.add(cube(6.2, CUT - 0.14, 0.5, 0.02), OAK, (0, 0, z), shade=0.95)
        m.add(cube(6.2, 0.14, 0.6, 0.015), SAWN, (0, CUT - 0.14, z), shade=1.35)
        for k in range(5):
            for face in (side * 1.85, side * 2.4):
                m.add(cube(0.9, 1.3, 0.1, 0.04), OAK, (-2.48 + 1.24 * k, 0.4, face), shade=1.45)
        for face in (side * 1.84, side * 2.41):
            m.add(cube(6.2, 0.3, 0.16, 0.03), OAK, (0, 0, face), shade=1.6)
            m.add(cube(6.2, 0.07, 0.1, 0.01), GOLD, (0, 1.85, face), shade=1.0)


def table(m):
    """거인이 밟는 테. 반지름 3.7에서 6.9까지고 윗면이 바닥이다. 눈금과 여덟 방향의 바람꽃이 새겨져 있다."""
    m.add(hoop([(3.5, -0.4), (6.95, -0.4), (6.95, 0.02), (3.5, 0.02)], 72), OAK, shade=0.8)
    for k in range(48):
        a0, a1 = math.tau * k / 48, math.tau * (k + 1) / 48
        m.add(wedge(4.12, 6.25, a0 + 0.004, a1 - 0.004, 0.0, 0.03), BRONZE if k % 6 in (0, 5) else IRON, shade=random.uniform(0.85, 1.05) * (1.0 if k % 6 in (0, 5) else 1.6))
        m.add(wedge(6.0 if k % 4 else 5.75, 6.2, a0 - 0.004, a0 + 0.004, 0.0, 0.045), GOLD, shade=1.2)
    for r, w in ((3.98, 0.16), (6.42, 0.2)):
        m.add(hoop([(r - w, 0.0), (r + w, 0.0), (r + w, 0.06), (r - w, 0.06)], 72), GOLD, shade=1.0)
    for k in range(8):
        a = math.tau * k / 8
        long = 0.0 if k % 2 else 0.35
        tip = lambda r, w: (r * math.cos(a) - w * math.sin(a), r * math.sin(a) + w * math.cos(a))
        pts = [(x, y, z) for y in (0.03, 0.055) for x, z in (tip(4.35, 0.0), tip(4.8, -0.3 - long / 3), tip(5.7 + long, 0.0), tip(4.8, 0.3 + long / 3))]
        m.add(solid(pts, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]), GOLD, shade=1.4)
    # 가운데의 우묵한 데와 짐벌을 받친 기둥
    m.add(lathe([(0, -0.35), (3.6, -0.35), (3.6, -0.3), (0, -0.3)], 48, wear=0), DARK, shade=1.5)
    m.add(lathe([(1.5, -0.3), (1.3, -0.1), (0.55, 0.05), (0.4, 0.35), (0.6, 0.5), (0.25, 0.6), (0.0, 0.62)], 20, wear=0), BRONZE, shade=0.95)
    for a in (0, 180):
        m.add(slab((-0.3, 0.0), (0.3, 0.0), (0.14, 0.95), (-0.14, 0.95), -0.12, 0.12), BRONZE, polar(3.52, math.radians(a)), (0, 90, 0), shade=1.0)
        m.add(lathe([(0.2, -0.16), (0.2, 0.16)], 14, wear=0), GOLD, polar(3.45, math.radians(a), 0.9), (0, 0, 90), shade=1.2)


def runs(k):
    """벽 하나를 문틈에서 끊는다."""
    p, q, gap = WALLS[k]
    along = 1 if p[0] == q[0] else 0
    a, b = p[along] - THICK / 2, q[along] + THICK / 2
    for lo, hi in ([(a, b)] if gap is None else [(a, gap - GAP), (gap + GAP, b)]):
        c = (lo + hi) / 2
        yield along, (p[0], c) if along else (c, p[1]), hi - lo


def mini(m):
    """탁자 위의 모형. 원점은 모형의 바닥 가운데고 9분의 1이다."""
    s = 1 / SCALE
    m.add(cube(56 * s, 0.09, 38 * s, 0.02), OAK, (0, -0.095, 0), shade=1.5)
    m.add(cube(57.4 * s, 0.05, 39.4 * s, 0.01), GOLD, (0, -0.13, 0), shade=1.0)
    for (x, z, w, d), color, shade in (((-18, 0, 18, 36), MOSS, 1.3), ((0, 0, 18, 36), BRONZE, 0.8), ((18, 0, 18, 36), TILE, 1.0)):
        m.add(cube(w * s, 0.012, d * s, 0), color, (x * s, -0.008, z * s), shade=shade)
    for k in range(8):
        for along, (x, z), long in runs(k):
            size = (THICK, long) if along else (long, THICK)
            m.add(cube(size[0] * s * 1.2, CUT * s, size[1] * s, 0.004), PLASTER, (x * s, 0, z * s), shade=1.25)
            m.add(cube(size[0] * s * 1.2, 0.012, size[1] * s, 0), SAWN, (x * s, CUT * s, z * s), shade=1.3)
    # 귀퉁이의 네 탑
    for x in (-27, 27):
        for z in (-18, 18):
            m.add(lathe([(0.26, -0.1), (0.24, 0.5), (0.3, 0.56), (0.3, 0.66), (0.05, 1.05), (0, 1.1)], 10, wear=0), PLASTER if x * z > 0 else SOOT, (x * s, 0, z * s), shade=1.2)
    for x, z, w, h, d, c in ((-20, -7, 7, 1, 1.6, HEDGE), (-20, 5.6, 7, 1, 1.6, HEDGE), (-19, -13.2, 3, .9, 3, TRIM), (-4, 11.5, 5, .6, 5, GOLD), (1, -15.2, 5, 1, 1.8, OAK), (19, -7.5, 1.8, 1, 7, HEDGE), (16, 14, 6, 1, 1.8, HEDGE)):
        m.add(cube(w * s, h * s, d * s, 0.008), c, (x * s, 0, z * s), shade=1.3)
    # 모형을 두른 짐벌 고리
    m.add(hoop([(3.3, -0.16), (3.42, -0.16), (3.42, 0.0), (3.3, 0.0)], 48), GOLD, shade=1.1)
    for a in (0, 90, 180, 270):
        m.add(beam((2.0 if a % 180 else 3.0, -0.1), (3.34, -0.08), 0.07, -0.06, 0.06), BRONZE, tilt=(0, a, 0), shade=1.1)


def walls(m, own):
    """제 벽들. 회칠한 벽 속은 톱으로 켠 나무고, 핀과 풀 자국이 남았다."""
    for k in own:
        for along, (x, z), long in runs(k):
            turn = (0, 90 if along else 0, 0)
            n = max(1, round(long / 2.6))
            for i in range(n):
                off = -long / 2 + long * (i + 0.5) / n
                at = (x, 0, z + off) if along else (x + off, 0, z)
                m.add(worn(cube(long / n - 0.012, CUT - 0.14, THICK - 0.05, 0.02), 0.008, 2), PLASTER, at, turn, shade=random.uniform(0.95, 1.25))
                m.add(cube(long / n - 0.012, 0.34, THICK + 0.08, 0.03), OAK, at, turn, shade=random.uniform(1.0, 1.35))
                # 벽 앞에 붙인 얕은 홍예
                for side in (-1, 1):
                    shift = side * (THICK / 2 - 0.01)
                    spot = (at[0] + (shift if along else 0), 0.42, at[2] + (0 if along else shift))
                    m.add(bar([(-0.62, 0), (-0.62, 0.75), (-0.36, 1.15), (0, 1.42), (0.36, 1.15), (0.62, 0.75), (0.62, 0)], 0.09, -0.04, 0.05), SAWN, spot, turn, shade=0.9)
            m.add(cube(long, 0.14, THICK + 0.02, 0.015), SAWN, (x, CUT - 0.14, z), turn, shade=1.35)
            # 문틈의 설주: 놋쇠를 씌우고 등잔처럼 밝은 촉을 얹었다.
        p, q, gap = WALLS[k]
        if gap is None:
            continue
        along = p[0] == q[0]
        for side in (-1, 1):
            c = gap + side * (GAP + 0.22)
            at = (p[0], 0, c) if along else (c, 0, p[1])
            m.add(cube(0.62, 3.3, 0.62, 0.05), BRONZE, at, shade=1.15)
            m.add(lathe([(0.42, 0), (0.42, 0.14), (0.24, 0.3), (0.3, 0.5), (0, 0.95)], 8, wear=0), GOLD, (at[0], 3.3, at[2]), shade=1.3)
        c = (p[0], -0.02, gap) if along else (gap, -0.02, p[1])
        m.add(cube(*((0.9, 0.05, GAP * 2) if along else (GAP * 2, 0.05, 0.9)), 0.01), GOLD, c, shade=1.0)


def edge(m, x0, x1):
    """받침 나무의 옆과 밑."""
    m.add(cube(x1 - x0, 1.2, 37.2, 0.05), OAK, ((x0 + x1) / 2, -1.5, 0), shade=0.9)
    for z in (-18.75, 18.75):
        m.add(cube(x1 - x0, 1.7, 0.5, 0.08), GOLD, ((x0 + x1) / 2, -1.6, z), shade=0.75)


def rail(m, at, way, long):
    """가구가 미끄러지는 놋쇠 홈. 어디까지 가는지 바닥에서 보인다."""
    n = round(long / 0.7)
    for k in range(n):
        t = -long / 2 + long * (k + 0.5) / n
        size, spot = ((1.1, 0.03, long / n - 0.03), (at[0], 0, at[1] + t)) if way else ((long / n - 0.03, 0.03, 1.1), (at[0] + t, 0, at[1]))
        m.add(cube(*size, 0.004), SAWN, spot, shade=random.uniform(0.75, 1.0))
    for off in (-0.62, 0.62):
        size, spot = ((0.12, 0.035, long), (at[0] + off, 0, at[1])) if way else ((long, 0.035, 0.12), (at[0], 0, at[1] + off))
        m.add(cube(*size, 0.005), GOLD, spot, shade=1.25)
    for t in (-0.5, 0.5):
        size, spot = ((1.7, 0.05, 0.12), (at[0], 0, at[1] + t * long)) if way else ((0.12, 0.05, 1.7), (at[0] + t * long, 0, at[1]))
        m.add(cube(*size, 0.01), GOLD, spot, shade=1.1)


def both(points, face):
    """양쪽에서 보이는 잎 한 장."""
    n = len(points)
    return bent(points + points, [face, tuple(n + k for k in reversed(face))])


def flock(m, x0, x1, z0, z1, n):
    """물들인 털실 잔디. 군데군데 벗겨져 밑의 나무가 보인다."""
    for i in range(int(x1 - x0) // 2):
        for j in range(int(z1 - z0) // 2):
            m.add(cube(2.0, 0.3, 2.0, 0), MOSS[1:2], (x0 + 1 + 2 * i, -0.3 - random.uniform(0, 0.02), z0 + 1 + 2 * j), shade=random.uniform(0.97, 1.03))
    for k in range(46):
        r = random.uniform(0.5, 1.5)
        m.add(lathe([(0, 0.0), (r, 0.0), (r * 0.8, 0.018), (0, 0.022)], 9, wear=0), MOSS[1:2], (random.uniform(x0 + 1.6, x1 - 1.6), 0, random.uniform(z0 + 1.6, z1 - 1.6)), (0, random.uniform(0, 360), 0), shade=random.uniform(0.95, 1.06))
    for k in range(n):
        x, z = random.uniform(x0 + 0.5, x1 - 0.5), random.uniform(z0 + 0.5, z1 - 0.5)
        for b in range(4):
            a = random.uniform(0, math.tau)
            m.add(both([(x, 0, z), (x + 0.09 * math.cos(a), 0, z + 0.09 * math.sin(a)), (x + 0.22 * math.cos(a + 1), random.uniform(0.1, 0.24), z + 0.22 * math.sin(a + 1))], (0, 1, 2)), MOSS, shade=random.uniform(2.4, 3.6))


def garden(m):
    """모형의 정원. 원점은 모형 전체의 가운데다."""
    edge(m, -27.4, -9)
    flock(m, -27, -9, -18, 18, 420)
    # 핀으로 꽂은 자갈길
    for x, z in [(-26 + 1.1 * k, 0.5 * math.sin(k)) for k in range(15)] + [(-11.4, 1.1 * k) for k in range(1, 14)]:
        m.add(worn(cube(random.uniform(0.7, 1.0), 0.06, random.uniform(0.9, 1.7), 0.02), 0.03, 2), TRIM, (x, -0.02, z), (0, random.uniform(-14, 14), 0), shade=random.uniform(0.7, 0.95))
    # 화단: 상자에 심은 털실 덤불
    for z in (-7.0, 5.6):
        m.add(cube(7.0, 0.55, 1.6, 0.05), OAK, (-20, 0, z), shade=1.3)
        for k in range(30):
            m.add(rock(random.uniform(0.6, 1.0), random.uniform(0.5, 0.75), random.uniform(0.6, 0.9), 2), HEDGE, (-23.2 + 6.4 * random.random(), 0.42, z + random.uniform(-0.5, 0.5)), (0, random.uniform(0, 360), 0), shade=random.uniform(0.9, 1.5))
    # 마른 분수
    m.add(hoop([(1.2, 0), (1.62, 0), (1.62, 0.6), (1.75, 0.7), (1.75, 0.88), (1.25, 0.88), (1.2, 0.6)], 12), TRIM, (-19, 0, -13.2), shade=1.0)
    m.add(lathe([(1.25, 0), (1.25, 0.35), (0, 0.35)], 12, wear=0), DARK, (-19, 0, -13.2), shade=1.6)
    m.add(lathe([(0.3, 0), (0.2, 0.5), (0.2, 1.5), (0.9, 1.9), (0.95, 2.0), (0.2, 2.0), (0.14, 2.6), (0.3, 2.9), (0, 3.2)], 12, wear=0), BRONZE, (-19, 0, -13.2), shade=1.0)
    # 철사 나무
    for x, z, s in ((-25, -15.8, 1.2), (-24.6, 15.6, 1.35), (-13.0, -15.6, 1.0), (-14.2, 16.0, 1.1)):
        for k in range(7):
            a = math.tau * k / 7
            m.add(tube([(x, 0, z), (x + 0.1 * math.cos(a), 1.6 * s, z + 0.1 * math.sin(a)), (x + 1.2 * s * math.cos(a), 3.4 * s, z + 1.2 * s * math.sin(a))], [0.13, 0.1, 0.05], 5, 3), RUST, shade=1.5)
        for k in range(15):
            a, r = random.uniform(0, math.tau), random.uniform(0.2, 1.3) * s
            m.add(rock(1.3, 0.9, 1.3, 2), HEDGE, (x + r * math.cos(a), random.uniform(2.9, 4.4) * s, z + r * math.sin(a)), (0, random.uniform(0, 360), 0), shade=random.uniform(0.9, 1.7))
    walls(m, (0, 4))
    for z in (-18, 18):
        half(m, -27, -9, z)
    rail(m, (-10.3, 4.0), 1, 13.6)


def half(m, x0, x1, z):
    """긴 바깥벽에서 이 방의 몫."""
    long = x1 - x0
    for i in range(7):
        x = x0 + long * (i + 0.5) / 7
        m.add(worn(cube(long / 7 - 0.012, CUT - 0.14, THICK - 0.05, 0.02), 0.008, 2), PLASTER, (x, 0, z), shade=random.uniform(0.95, 1.25))
        m.add(cube(long / 7 - 0.012, 0.34, THICK + 0.08, 0.03), OAK, (x, 0, z), shade=random.uniform(1.0, 1.35))
        side = -1 if z > 0 else 1
        m.add(bar([(-0.8, 0), (-0.8, 0.75), (-0.45, 1.15), (0, 1.42), (0.45, 1.15), (0.8, 0.75), (0.8, 0)], 0.09, -0.04, 0.05), SAWN, (x, 0.42, z + side * (THICK / 2 - 0.01)), shade=0.9)
    m.add(cube(long, 0.14, THICK + 0.02, 0.015), SAWN, ((x0 + x1) / 2, CUT - 0.14, z), shade=1.35)


def gear(m, at, r, n, thick, shade=1.0):
    m.add(hoop([(r * 0.72, 0), (r, 0), (r, thick), (r * 0.72, thick)], 40), BRONZE, at, shade=shade)
    for k in range(n):
        a = math.tau * k / n
        m.add(wedge(r - 0.04, r + 0.32, a - 1.3 / n, a + 1.3 / n, 0, thick), BRONZE, at, shade=shade * 1.05)
    for k in range(5):
        a = math.tau * k / 5
        m.add(cube(r * 0.75, thick * 0.8, 0.28, 0.03), BRONZE, (at[0] + r * 0.38 * math.cos(a), at[1], at[2] + r * 0.38 * math.sin(a)), (0, -math.degrees(a), 0), shade=shade)
    m.add(lathe([(0.5, 0), (0.5, thick), (0.3, thick * 1.3), (0, thick * 1.4)], 16, wear=0), GOLD, at, shade=1.1)


def clock(m):
    """모형의 시계 방. 새긴 놋쇠 바닥 밑으로 톱니가 비친다."""
    edge(m, -9, 9)
    for i in range(9):
        for j in range(18):
            dark = (i + j) % 2
            m.add(cube(1.97, 0.3, 1.97, 0.02), IRON if dark else BRONZE, (-8 + 2 * i, -0.3 - random.uniform(0, 0.015), -17 + 2 * j), shade=random.uniform(0.95, 1.2) * (1.35 if dark else 0.62))
    for r in (3.0, 5.6):
        m.add(hoop([(r - 0.07, 0), (r + 0.07, 0), (r + 0.07, 0.03), (r - 0.07, 0.03)], 48), GOLD, (1.6, 0, 8.0), shade=1.0)
    gear(m, (-4, 0.02, 11.5), 2.15, 18, 0.56)
    for x, z, r, n in ((-7.0, -15.6, 1.1, 10), (6.8, 16.0, 1.2, 12), (7.4, -10.8, 0.9, 9)):
        gear(m, (x, 0.0, z), r, n, 0.12, 0.9)
    # 눕혀 둔 태엽통
    m.add(tube([(-1.4, 0.5, -15.2), (3.4, 0.5, -15.2)], [0.5, 0.5], 18, 1), GOLD, shade=1.0)
    for x in (-1.5, 0.2, 1.9, 3.5):
        m.add(tube([(x - 0.12, 0.5, -15.2), (x + 0.12, 0.5, -15.2)], [0.62, 0.62], 18, 1), BRONZE, shade=1.0)
    m.add(cube(5.0, 0.3, 1.6, 0.04), OAK, (1.0, 0, -15.2), shade=1.3)
    walls(m, (5, 6))
    for z in (-18, 18):
        half(m, -9, 9, z)
    rail(m, (2.35, -3.7), 0, 12.2)
    rail(m, (7.7, -11.6), 1, 11.6)


def greenhouse(m):
    """모형의 온실. 유약 바른 타일에 물때가 끼었고, 유리는 다 깨지고 납틀만 남았다."""
    edge(m, 9, 27.4)
    for i in range(12):
        for j in range(24):
            if random.random() < 0.03:
                continue
            m.add(cube(1.47, 0.3, 1.47, 0.02), TILE, (9.75 + 1.5 * i, -0.3 - random.uniform(0, 0.02), -17.25 + 1.5 * j), shade=random.uniform(0.7, 1.05) * (1.35 if (i + j) % 2 else 0.9))
    for x, z, w, d in ((19, -7.5, 1.8, 7.0), (16, 14, 6.0, 1.8)):
        m.add(cube(w, 0.6, d, 0.06), SOOT, (x, 0, z), shade=1.4)
        m.add(cube(w + 0.14, 0.12, d + 0.14, 0.03), TRIM, (x, 0.52, z), shade=1.0)
        for k in range(24):
            px, pz = x + random.uniform(-w / 2 + 0.3, w / 2 - 0.3), z + random.uniform(-d / 2 + 0.3, d / 2 - 0.3)
            for b in range(5):
                a = random.uniform(0, math.tau)
                r = random.uniform(0.3, 0.6)
                m.add(both([(px, 0.6, pz), (px + r * 0.6 * math.cos(a - 0.4), 0.95, pz + r * 0.6 * math.sin(a - 0.4)), (px + r * 1.3 * math.cos(a), 1.0, pz + r * 1.3 * math.sin(a)), (px + r * 0.6 * math.cos(a + 0.4), 0.95, pz + r * 0.6 * math.sin(a + 0.4))], (0, 1, 2, 3)), HEDGE, shade=random.uniform(2.6, 4.2))
    # 북쪽 벽에서 휘어 오르다 끊어진 납틀. 길 위로는 나오지 않는다.
    for k in range(7):
        x = 10.2 + 2.6 * k
        top = 3 + (k * 2) % 3
        m.add(tube([(x, 2.1 + 2.6 * math.sin(0.33 * n), -18 + 2.4 * (1 - math.cos(0.33 * n))) for n in range(top + 1)], [0.09] * (top + 1), 6, 2), RUST, shade=1.7)
    m.add(tube([(9.6, 3.6, -17.6), (27, 3.6, -17.6)], [0.07, 0.07], 6, 1), RUST, shade=1.6)
    walls(m, (1, 7))
    for z in (-18, 18):
        half(m, 9, 27, z)
    rail(m, (18.1, 0.7), 0, 13.2)
    rail(m, (25.7, 11.6), 1, 11.6)


def piece(kind):
    """미끄러지는 가구. 5.2 x 4.4 x 1.9고 원점은 바닥의 가운데, 앞이 +z다. 놋쇠 바퀴와 붉은 띠가 움직이는 것임을 알린다."""
    def make(m):
        W, H, D = 5.2, 4.4, 1.9
        for x in (-2.1, 2.1):
            for z in (-0.62, 0.62):
                m.add(lathe([(0.24, -0.09), (0.24, 0.09)], 12, wear=0), GOLD, (x, 0.24, z), (90, 0, 0), shade=1.2)
        m.add(cube(W, 0.34, D, 0.05), OAK, (0, 0.28, 0), shade=1.7)
        m.add(cube(W + 0.02, 0.12, D + 0.02, 0.02), GOLD, (0, 0.36, 0), shade=1.15)
        m.add(cube(W, 0.32, D, 0.06), OAK, (0, H - 0.32, 0), shade=1.8)
        m.add(cube(W - 0.1, 0.1, D - 0.05, 0.02), GOLD, (0, H - 0.4, 0), shade=1.15)
        body = lambda color, shade: m.add(cube(W - 0.3, H - 0.95, D - 0.3, 0.04), color, (0, 0.6, 0), shade=shade)
        for x in (-W / 2 + 0.16, W / 2 - 0.16):
            for z in (-1, 1):
                m.add(cube(0.28, H - 0.9, 0.28, 0.05), OAK, (x, 0.55, z * (D / 2 - 0.15)), shade=1.9)
        for z in (-1, 1):
            f = lambda x, y, d=0.0: (x, y, z * (D / 2 - 0.14 + d))
            if kind == 0:  # 옷장: 붉은 칠을 한 두 문짝
                body(OAK, 1.3)
                for x in (-1.2, 1.2):
                    m.add(cube(2.2, 3.2, 0.12, 0.05), LEATHER[:1] + (0x6E2C2A,), f(x, 0.68, 0.0), shade=1.35)
                    m.add(bar([(-0.8, 0.2), (-0.8, 1.9), (-0.45, 2.5), (0, 2.85), (0.45, 2.5), (0.8, 1.9), (0.8, 0.2), (-0.8, 0.2)], 0.1, -0.05, 0.05), GOLD, f(x, 0.72, 0.07), shade=1.0)
                    m.add(rock(0.2, 0.2, 0.2, 2), GOLD, f(x * 0.12, 2.1, 0.12), shade=1.4)
            elif kind == 1:  # 괘종시계 셋
                body(OAK, 1.0)
                for x in (-1.6, 0.0, 1.6):
                    m.add(cube(1.3, 3.25, 0.12, 0.05), OAK, f(x, 0.65, 0.0), shade=1.9)
                    m.add(lathe([(0.52, 0), (0.52, 0.1), (0.44, 0.14), (0, 0.14)], 20, wear=0), CREST, f(x, 3.15, 0.05), (90 * z, 0, 0), shade=1.1)
                    m.add(beam((0, 0), (0.1, 0.38), 0.06, 0, 0.05), IRON, f(x, 3.15, 0.2), shade=0.7)
                    m.add(beam((0, 0), (-0.24, 0.12), 0.07, 0, 0.05), IRON, f(x, 3.15, 0.2), shade=0.7)
                    m.add(cube(0.9, 1.6, 0.06, 0.03), DARK, f(x, 0.85, 0.06), shade=1.4)
                    m.add(lathe([(0.26, 0), (0.2, 0.08), (0, 0.1)], 14, wear=0), GOLD, f(x, 1.15, 0.1), (90 * z, 0, 0), shade=1.4)
            elif kind == 2:  # 책장
                body(OAK, 0.6)
                for y in (0.62, 1.7, 2.75):
                    m.add(cube(W - 0.5, 0.1, 0.34, 0.01), OAK, f(0, y, -0.12), shade=1.6)
                    x = -2.25
                    while x < 2.15:
                        w = random.uniform(0.13, 0.3)
                        m.add(cube(w - 0.015, random.uniform(0.68, 0.92), 0.3, 0.012), LEATHER, f(x + w / 2, y + 0.1, 0.0), (0, 0, random.choice((0, 0, 0, -8))), shade=random.uniform(1.0, 1.9))
                        x += w
            else:  # 화분 시렁
                body(DARK, 1.2)
                for y in (0.62, 1.75, 2.9):
                    m.add(cube(W - 0.4, 0.1, 0.4, 0.01), RUST, f(0, y, -0.14), shade=2.0)
                    for k in range(6):
                        x = -2.05 + 0.82 * k
                        m.add(lathe([(0.2, 0), (0.3, 0.38), (0.33, 0.42), (0, 0.42)], 9, wear=0), SOOT, f(x, y + 0.1, -0.08), shade=1.8)
                        for b in range(3):
                            m.add(rock(0.42, 0.36, 0.32, 2), HEDGE, f(x + random.uniform(-0.12, 0.12), y + 0.45 + 0.1 * b, random.uniform(-0.08, 0.08)), (0, random.uniform(0, 360), 0), shade=random.uniform(1.2, 2.2))
        if kind in (0, 1):
            m.add(lathe([(0.3, 0), (0.4, 0.15), (0.2, 0.35), (0.26, 0.6), (0, 0.8)], 10, wear=0), GOLD, (0, H, 0), shade=1.0)
    return make


def books(m):
    """거인의 책 무더기. 가장 긴 책이 15m다. 원점은 책상 위다."""
    y = 0.0
    for long, wide, thick, turn, color in ((15, 10.5, 2.6, 6, LEATHER[0]), (13.5, 9.6, 2.0, -11, LEATHER[1]), (11, 8.2, 2.9, 17, LEATHER[3])):
        part = lambda w, h, d, at, c, s, b=0.08: m.add(cube(w, h, d, b), c, (at[0] * math.cos(math.radians(turn)) + at[2] * math.sin(math.radians(turn)), y + at[1], at[2] * math.cos(math.radians(turn)) - at[0] * math.sin(math.radians(turn))), (0, turn, 0), shade=s)
        part(long, 0.3, wide, (0, 0, 0), (color,), 1.2)
        part(long, 0.3, wide, (0, thick - 0.3, 0), (color,), 1.3)
        part(long, thick - 0.1, 0.5, (0, 0.05, wide / 2 - 0.2), (color,), 1.35, 0.2)
        for k in range(9):
            part(long - 0.7 - 0.1 * (k % 2), (thick - 0.62) / 9 - 0.02, wide - 0.9, (0, 0.31 + (thick - 0.62) * k / 9, -0.3), LINEN, random.uniform(0.75, 1.0), 0)
        for x in (-0.36, -0.12, 0.12, 0.36):
            part(0.4, thick + 0.06, 0.4, (x * long, -0.03, wide / 2 + 0.0), GOLD, 0.95)
        y += thick


def candle(m):
    """거인의 촛대. 높이 15m. 초는 녹아 흘렀다."""
    m.add(lathe([(4.2, 0), (4.4, 0.4), (3.6, 0.9), (1.4, 1.5), (0.8, 2.6), (1.3, 3.2), (0.7, 3.9), (0.8, 5.6), (2.6, 6.4), (3.0, 6.9), (2.7, 7.0), (0, 6.8)], 28, wear=0), BRONZE, shade=0.95)
    m.add(worn(lathe([(1.7, 6.7), (1.65, 12.2), (1.45, 12.9), (1.1, 12.7), (0, 12.5)], 20, wear=0), 0.05, 1), WAX, shade=0.95)
    for k in range(11):
        a = random.uniform(0, math.tau)
        low = random.uniform(7.2, 10.5)
        m.add(tube([polar(1.55, a, 12.7), polar(1.78, a, 12.0), polar(1.76, a, low)], [0.2, 0.26, 0.3], 7, 2), WAX, shade=1.05)
    m.add(tube([(0, 12.3, 0), (0.1, 13.5, 0)], [0.12, 0.08], 6, 1), DARK, shade=1.0)


def desk(m):
    """창밖의 책상 한 판. 40 x 22, 원점은 윗면의 가운데다. 잉크 자국과 칼자국이 있다."""
    x = -20.0
    while x < 19.9:
        w = min(random.uniform(3.2, 5.0), 20 - x)
        m.add(worn(cube(w - 0.05, 0.6, 22, 0.06), 0.02, 1), OAK, (x + w / 2, -0.6, 0), shade=random.uniform(1.0, 1.5))
        for k in range(9):
            m.add(cube(0.05, 0.02, random.uniform(3, 12), 0), DARK, (x + random.uniform(0.2, w - 0.2), 0.0, random.uniform(-6, 6)), (0, random.uniform(-2, 2), 0), shade=2.5)
        x += w


SOLID = {"wall": False, "deep": 0.5}
BUILD = [
    ("StudyBooks", study, SOLID), ("StudyPorch", porch, SOLID), ("StudyTable", table, SOLID), ("ModelMini", mini, {"wall": False, "deep": 0.12}),
    ("ModelGarden", garden, SOLID), ("ModelClock", clock, SOLID), ("ModelGlass", greenhouse, SOLID),
    ("SlideRobe", piece(0), SOLID), ("SlideClocks", piece(1), SOLID), ("SlideBooks", piece(2), SOLID), ("SlidePots", piece(3), SOLID),
    ("GiantBooks", books, OPEN), ("GiantCandle", candle, OPEN), ("GiantDesk", desk, OPEN),
]

if __name__ == "__main__":
    export(BUILD)
