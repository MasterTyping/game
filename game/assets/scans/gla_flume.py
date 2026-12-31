"""유리홀의 방2 "빗물 물길"에만 있는 것. 널로 짠 물길과 그 받침, 물막이, 널다리, 짐배, 물문과 물탑.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/gla_flume.py -- game/assets/scans/gla_flume.glb [이름,이름]

- 연장은 `glass.py`의 것이고 그림은 `glass.glb`의 것을 함께 쓴다. 새 이름은 `Flu`로 시작한다.
- 물길에 놓이는 것은 물낯의 가운데가 원점이고 x가 왼손, z가 흐르는 쪽이다. 짐배만 `sim`의 상자처럼 x가 뱃머리다.
- 치수는 `sim/src/glass/flume.rs`에서 바뀌면 여기의 것도 고친다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import glass  # noqa: E402
from glass import b, beam, block, finish, g, join, loft, ring, skinned, stone, v  # noqa: E402

HALF, BANK, TOP = 2.4, 0.5, 0.35  # 물길의 반폭, 둑의 두께와 높이
SHORE = (3.0, 5.6, 0.6)  # 난간길의 두 모서리와 높이
TOWER, SIGHT = 3.7, (1.7, 3.8)  # 물탑의 반지름과 창
TALL = 8.2  # 물문의 높이
AXLE = (3.35, 1.35)  # 물막이의 굴대가 물의 가운데에서 떨어진 거리와 높이
shade = lambda lo=0.6, hi=1.0: g.dice.uniform(lo, hi)
wood = lambda dark=0.35: "Dark" if g.dice.random() < dark else "Oak"


def curl(m, r):
    """z로 곧은 것을 왼쪽(x)에 굽이의 가운데를 둔 반지름 `r`의 길로 휜다."""
    q, away = m.p[..., 2] / r, r - m.p[..., 0]
    p = np.stack([r - away * np.cos(q), m.p[..., 1], away * np.sin(q)], -1)
    n = np.stack([m.n[..., 0] * np.cos(q) + m.n[..., 2] * np.sin(q), m.n[..., 1], m.n[..., 2] * np.cos(q) - m.n[..., 0] * np.sin(q)], -1)
    return v.Mesh(p, n, m.u, m.m, m.c)


def trough(r):
    """굽은 널 물길 20도. 안쪽은 물때로 검고, 둑의 위에는 이끼가 앉았다."""
    half = r * math.radians(10) + 0.01
    m = []
    for s in (-1, 1):
        for k, y in enumerate((-0.62, -0.30, 0.03)):
            m.append(beam((s * (HALF + 0.06), y, -half), (s * (HALF + 0.06), y, half), 0.12, 0.33, wood(), detail=1).tint(shade(0.45, 0.7) + 0.08 * k))
        m.append(beam((s * (HALF + BANK / 2), TOP - 0.075, -half), (s * (HALF + BANK / 2), TOP - 0.075, half), BANK + 0.02, 0.15, "Oak", detail=2).tint(shade(0.8, 1.0)))
        for z in np.array((-0.66, 0.0, 0.66)) * half:
            m.append(beam((s * (HALF + 0.24), -1.12, z), (s * (HALF + 0.24), TOP - 0.10, z), 0.18, 0.20, wood(0.5), (0, 0, 1), 1).tint(shade(0.6, 0.9)))
            m.append(block(0.02, 0.10, 0.30, "Iron").move(s * (HALF + 0.35), -0.2, z))
        m.append(block(0.05, 0.52, 0.09, "Iron").move(s * (HALF + BANK / 2 + 0.25), 0.10, 0))
    m += [beam((-3.12, -0.98, z), (3.12, -0.98, z), 0.24, 0.26, wood(0.5), detail=1).tint(shade(0.55, 0.8)) for z in np.array((-0.66, 0.0, 0.66)) * half]
    cut = np.linspace(-HALF - 0.1, HALF + 0.1, 10)
    m += [beam(((a + c) / 2, -0.80, -half), ((a + c) / 2, -0.80, half), c - a - 0.01, 0.08, wood(), detail=0).tint(shade(0.45, 0.75)) for a, c in zip(cut, cut[1:])]
    return finish([curl(v.refine(join(m), 0.55), r)], 3000 + int(r), 0.7, 8, moss=0.35)


def trestle():
    """돌기둥 위의 받침. 물길과 난간길을 함께 진다. 기둥의 꼭대기는 4.3 밑이다."""
    m = [beam((-3.5, -1.30, z), (5.95, -1.30, z), 0.26, 0.36, "Oak", detail=2).tint(0.85) for z in (-0.19, 0.19)]
    for x0, x1 in ((-3.0, -0.75), (2.5, 0.75), (5.35, 1.05)):
        m.append(beam((x1, -4.35, 0), (x0, -1.45, 0), 0.28, 0.28, "Oak", (0, 0, 1), 2).tint(shade(0.7, 0.95)))
    m.append(beam((-1.5, -2.95, 0.20), (3.6, -2.95, 0.20), 0.14, 0.24, "Dark", detail=1))
    for s in (-1, 1):
        for x in (-1.9, 1.9):
            m.append(beam((x * 0.5, -4.2, s * 0.45), (x, -1.15, s * 3.1), 0.24, 0.24, "Oak", (1, 0, 0), 2).tint(shade(0.65, 0.9)))
        m.append(beam((-2.3, -1.18, s * 3.05), (2.3, -1.18, s * 3.05), 0.22, 0.20, "Dark", detail=1))
    m += posts()
    m += [block(0.36, 0.09, 0.44, "Iron").move(x, -1.30, 0) for x in (-3.2, 5.6)]
    m += [stone(1.1, 0.30, 1.1, 60).move(x, -4.48, z) for x in (-0.55, 0.55) for z in (-0.55, 0.55)]
    return finish(m, 3010, 0.7, 10, moss=0.12)


def posts():
    """난간길의 도리를 진 짧은 기둥."""
    m = [beam((x, -1.15, 0), (x, SHORE[2] - 0.36, 0), 0.20, 0.22, "Oak", (0, 0, 1), 1).tint(shade(0.7, 0.95)) for x in (SHORE[0] + 0.35, SHORE[1] - 0.35)]
    return [*m, beam((SHORE[0] + 0.35, -1.0, 0.02), (SHORE[1] - 0.35, SHORE[2] - 0.55, 0.02), 0.10, 0.16, "Dark", (0, 0, 1), 1), beam((SHORE[0] + 0.05, SHORE[2] - 0.38, 0), (SHORE[1] - 0.05, SHORE[2] - 0.38, 0), 0.18, 0.16, "Oak", detail=1)]


def tie():
    """받침과 받침 사이의 가로대. 난간길의 기둥이 그 끝에 선다."""
    m = [beam((-3.2, -1.28, 0), (5.9, -1.28, 0), 0.28, 0.34, "Oak", detail=2).tint(0.8), *posts(), beam((5.2, -1.40, 0), (2.4, -2.35, 0), 0.16, 0.18, "Dark", (0, 0, 1), 1), beam((2.4, -2.5, 0), (2.4, -1.4, 0), 0.18, 0.18, "Oak", (0, 0, 1), 1), beam((2.4, -2.35, 0), (-2.4, -1.45, 0), 0.10, 0.14, "Dark", (0, 0, 1), 1)]
    return finish(m, 3011, 0.7, 8, moss=0.12)


# --- 물막이 ----------------------------------------------------------------------

def arm():
    """물막이의 팔. 원점이 굴대이고 x가 물 건너의 걸쇠를 본다. 짧은 끝에는 돌을 채운 궤가 무겁게 달렸다. 앞의 널이 물길을 막는다."""
    tip, deep = AXLE[0] + 3.0, -AXLE[1] - 0.30
    m = [beam((-1.85, 0, 0), (tip, 0, 0), 0.24, 0.30, "Oak", detail=2)]
    m += [block(0.07, 0.36, 0.30, "Iron").move(x, 0, 0) for x in (-0.35, 0.35, 1.2, tip - 0.25)]
    m.append(b.turned([(-0.62, 0.0), (-0.62, 0.06), (0.62, 0.06), (0.62, 0.0)], "Iron", 12).spin(90, "x"))
    # 물에 잠긴 널문
    x0, x1 = AXLE[0] - HALF + 0.10, AXLE[0] + HALF - 0.10
    cut = np.linspace(x0, x1, 10)
    m += [beam(((a + c) / 2, deep - 0.10 * g.dice.random(), 0.17), ((a + c) / 2, 0.24 + 0.10 * g.dice.random(), 0.17), c - a - 0.03, 0.07, wood(), (0, 0, 1), 1).tint(shade(0.6, 1.0)) for a, c in zip(cut, cut[1:])]
    m += [beam((x0 - 0.05, y, 0.24), (x1 + 0.05, y, 0.24), 0.08, 0.16, "Oak", detail=1) for y in (-0.55, -1.25)]
    m.append(beam((x0, -1.25, 0.245), (x1, -0.50, 0.245), 0.06, 0.13, "Dark", detail=1))
    m += [block(0.09, 0.05, 0.05, "Iron").move(x, y, 0.30) for x in cut[1::2] for y in (-0.55, -1.25)]
    # 돌을 채운 궤
    for z in (-0.42, 0.42):
        m += [beam((-1.95, y, z), (-0.75, y, z), 0.06, 0.24, wood(), detail=1).tint(shade()) for y in (-0.36, -0.11, 0.14)]
    m += [beam((x, y, -0.42), (x, y, 0.42), 0.06, 0.24, wood(), detail=0).tint(shade()) for x in (-1.93, -0.77) for y in (-0.36, -0.11, 0.14)]
    m += [beam((-1.95, -0.50, z), (-0.75, -0.50, z), 0.26, 0.05, "Dark", detail=0) for z in (-0.28, 0.0, 0.28)]
    m += [ring(-0.46, 0.46, 0.0, 0.02).move(0, 0, 0)]
    m += [stone(g.dice.uniform(0.28, 0.40), g.dice.uniform(0.24, 0.34), g.dice.uniform(0.28, 0.40), 40).spin(g.dice.uniform(0, 90)).move(x, 0.22 + g.dice.uniform(0, 0.10), z) for x in (-1.72, -1.36, -1.0) for z in (-0.22, 0.20)]
    m += [block(1.26, 0.05, 0.03, "Iron").move(-1.35, y, z) for y in (-0.30, 0.10) for z in (-0.465, 0.465)]
    return finish(m, 3020, 0.45, 10, moss=0.10)


def yoke():
    """굴대를 문 두 기둥. 원점이 굴대이고 받침의 가로대에 서 있다."""
    low = -AXLE[1] - 1.45
    m = [beam((0, low, z), (0, 0.32, z), 0.26, 0.20, "Oak", (0, 0, 1), 2) for z in (-0.68, 0.68)]
    m += [beam((-0.95, low + 0.05, z), (-0.05, -0.55, z), 0.16, 0.16, "Dark", (0, 0, 1), 1) for z in (-0.68, 0.68)]
    m += [beam((x, low + 0.05, -0.95), (x, low + 0.05, 0.95), 0.24, 0.24, "Oak", detail=1) for x in (-0.9, 0.0)]
    m += [beam((-1.05, low + 0.25, z), (0.6, low + 0.25, z), 0.20, 0.22, "Oak", detail=1) for z in (-0.68, 0.68)]
    m += [block(0.30, 0.30, 0.05, "Iron").move(0, 0, z) for z in (-0.79, 0.79)]
    return finish(m, 3021, 0.5, 8, moss=0.12)


def latch():
    """걸쇠 기둥. 원점이 난간길 쪽 둑 위(왼손으로 3.0)의 물낯이다. 팔의 끝을 두 쇠판이 물고, 물 쪽은 쇠 덮개가 가렸다."""
    m = [beam((0, -0.35, 0), (0, 2.25, 0), 0.24, 0.26, "Oak", (0, 0, 1), 2)]
    m += [beam((0.02, -0.1, z), (0.0, 0.95, z * 0.2), 0.12, 0.12, "Dark", (1, 0, 0), 1) for z in (-0.75, 0.75)]
    m += [block(0.42, 0.40, 0.03, "Iron").move(-0.18, AXLE[1] - 0.02, z) for z in (-0.19, 0.19)]
    m.append(block(0.34, 0.05, 0.40, "Iron").move(-0.16, AXLE[1] - 0.20, 0))
    # 쐐기를 가린 덮개: 물 쪽의 판과 옆의 두 판과 지붕
    m += [block(0.03, 0.62, 0.66, "Iron").move(-0.17, 1.80, 0), block(0.44, 0.04, 0.74, "Iron").spin(-14, "z").move(0.03, 2.16, 0)]
    m += [block(0.26, 0.56, 0.03, "Iron").move(-0.03, 1.80, z) for z in (-0.33, 0.33)]
    return finish(m, 3022, 0.35, 8, moss=0.08)


def hook():
    """팔의 끝을 누른 갈고리. 원점이 위의 못이다. 쐐기가 빠지면 물 쪽으로 넘어간다."""
    m = [v.bar(np.array((0, 0.05, 0)), np.array((0, -0.42, 0)), 0.06, "Iron"), v.bar(np.array((0.02, -0.40, 0)), np.array((-0.20, -0.36, 0)), 0.06, "Iron"), ring(-0.07, 0.07, 0.0, 0.05)]
    return b.oiled(v.refine(join(m), 0.15), 3023)


def wedge():
    """쐐기. 원점이 가운데이고 난간길(x)로 굵은 대가리가 나왔다. 새로 깎아 끼운 것이라 빛깔이 밝다."""
    p = [(-0.30, -0.05, -0.11), (0.20, -0.14, -0.13), (0.20, 0.14, -0.13), (-0.30, 0.03, -0.11), (-0.30, -0.05, 0.11), (0.20, -0.14, 0.13), (0.20, 0.14, 0.13), (-0.30, 0.03, 0.11)]
    m = v.wood(v.quads(p, [(4, 5, 6, 7), (1, 0, 3, 2), (5, 1, 2, 6), (0, 4, 7, 3), (3, 7, 6, 2), (0, 1, 5, 4)], "Oak"), "Oak", "x").tint(1.75, 1.6, 1.3)
    return b.sooty(v.refine(join([m, block(0.06, 0.32, 0.30, "Iron").move(0.13, 0, 0)]), 0.12), 3024, 0.0, 0.1)


# --- 고리와 널다리 ----------------------------------------------------------------

def paddle():
    """뱃머리가 미는 팔. 원점이 왼쪽 둑의 돌쩌귀(물낯)이고 물의 가운데(-x)로 뻗었다. 끝의 쇠고리에 사슬이 걸린다."""
    m = [beam((0.12, 0.95, 0), (-2.25, 0.95, 0), 0.12, 0.16, "Oak", detail=2)]
    m += [beam((x, 0.52, 0.07), (x, 1.16, 0.07), 0.26, 0.05, wood(), (0, 0, 1), 0).tint(shade(0.7, 1.0)) for x in np.linspace(-2.1, -1.0, 5)]
    m += [beam((-2.2, y, 0.11), (-0.9, y, 0.11), 0.04, 0.09, "Dark", detail=0) for y in (0.64, 1.06)]
    m.append(v.bar(np.array((0.0, 1.45, 0)), np.array((-1.0, 1.02, 0)), 0.035, "Iron"))
    m += [block(0.10, 0.05, 0.24, "Iron").move(-0.02, y, 0) for y in (0.95, 1.45)]
    m.append(v.hoop(0.12, 0.03).spin(90, "x").move(-0.30, 1.20, 0))
    return finish(m, 3030, 0.35, 8, moss=0.06)


def stake():
    """둑에 세운 말뚝과 그 머리의 도르래. 사슬이 여기를 지나 널다리로 간다. 원점이 물낯이다."""
    m = [beam((0, 0.2, 0), (0, 1.62, 0), 0.16, 0.16, "Oak", (0, 0, 1), 1)]
    m += [ring(-0.025, 0.025, 0.02, 0.09).move(0, 1.50, 0.11), block(0.03, 0.22, 0.02, "Iron").move(0, 1.52, 0.15)]
    return finish(m, 3031, 0.4, 8, moss=0.08)


def leaf(long, seed):
    """널다리. 원점이 바깥쪽 돌쩌귀의 가운데이고 윗낯이 y=0이다. 눕히면 x가 물 쪽이다."""
    wide = 2.6
    count = round(long / 0.30)
    cut = np.linspace(-long / 2, long / 2, count + 1)
    m = [beam((0.02 + 0.05 * g.dice.random(), -0.045, (a + c) / 2), (wide - 0.05 * g.dice.random(), -0.045, (a + c) / 2), c - a - 0.012, 0.08, wood(), detail=1).tint(shade(0.7, 1.05)) for a, c in zip(cut, cut[1:])]
    m += [beam((x, -0.17, -long / 2), (x, -0.17, long / 2), 0.17, 0.16, "Oak", detail=1) for x in (0.35, 1.30, 2.25)]
    ends = np.linspace(-long / 2 + 0.35, long / 2 - 0.35, max(2, round(long / 1.7)))
    m += [block(wide - 0.1, 0.02, 0.10, "Iron").move(wide / 2, -0.26, z) for z in ends]
    m += [ring(-0.13, 0.13, 0.0, 0.06).move(0, -0.10, z) for z in ends]
    m.append(v.hoop(0.12, 0.03).spin(90, "x").move(wide - 0.1, -0.24, 0))
    return finish(m, seed, 0.45, 8, moss=0.10)


# --- 짐배 ------------------------------------------------------------------------

def hull():
    """돌을 나르던 납작한 짐배. 물낯의 가운데가 원점이고 x가 뱃머리다. 바닥은 0.35, 난간은 거기서 0.9다. 뱃머리의 문은 따로 움직인다."""
    long, wide, top, high = 1.5, 1.2, TOP, 0.9
    m = [beam((x, top - 0.045, -wide), (x, top - 0.045, wide), 0.255, 0.09, wood(), detail=1).tint(shade(0.7, 1.05)) for x in np.linspace(-long + 0.14, long - 0.14, 12)]
    for s in (-1, 1):
        rim = s * (wide + 0.05)
        for y, tone in ((-0.16, 0.6), (0.08, 0.75), (0.31, 0.95)):
            m.append(beam((-long - 0.06, y, rim), (long + 0.04, y, rim), 0.09, 0.25, "Oak", detail=2).tint(tone))
        m.append(beam((-long - 0.10, 0.20, rim + s * 0.07), (long + 0.10, 0.20, rim + s * 0.07), 0.08, 0.10, "Dark", detail=1))  # 물막이에 긁힌 뱃전의 덧댐
        side = s * (wide - 0.02)
        m.append(beam((-long, top + high, side), (long, top + high, side), 0.11, 0.09, "Oak", detail=1))
        m += [beam((-long, top + y, side), (long, top + y, side), 0.045, 0.17, wood(), detail=1).tint(shade(0.65, 0.95)) for y in (0.26, 0.55)]
        m += [beam((x, -0.2, side), (x, top + high + 0.03, side), 0.11, 0.11, "Oak", (1, 0, 0), 1) for x in (-long + 0.06, -0.48, 0.48, long - 0.06)]
        m += [block(0.10, 0.62, 0.02, "Iron").move(x, 0.06, rim + s * 0.055) for x in (-1.25, 0.0, 1.25)]
    # 고물: 판자와 삿대걸이, 낮은 등대
    m += [beam((-long + 0.02, top + y, -wide), (-long + 0.02, top + y, wide), 0.05, 0.20, wood(), detail=1).tint(shade(0.7, 0.95)) for y in (0.14, 0.36, 0.58)]
    m.append(beam((-long + 0.02, top + high, -wide), (-long + 0.02, top + high, wide), 0.11, 0.09, "Oak", detail=1))
    for x, rake in ((-long, -0.30), (long, 0.26)):  # 물을 가르는 비스듬한 앞뒤
        m += [beam((x + rake * k, 0.24 - 0.20 * k * 1.1, -wide - 0.02), (x + rake * k, 0.24 - 0.20 * k * 1.1, wide + 0.02), 0.10, 0.20, "Dark" if k else "Oak", detail=1).tint(0.7) for k in (0.0, 0.6)]
    m += [g.rod((-long - 0.16, 0.30, 0.6), (-long - 0.16, 1.62, 0.6), 0.022), g.rod((-long - 0.16, 1.60, 0.6), (-long + 0.02, 1.70, 0.6), 0.018)]
    m.append(v.rope([(-long + 0.17 + 0.17 * math.cos(q), top + 0.03 + 0.008 * q, -wide + 0.34 + 0.17 * math.sin(q)) for q in np.linspace(0, 6 * math.pi, 60)], 0.022))
    m.append(ring(-0.02, 0.02, 0.05, 0.08).spin(90).move(long + 0.12, 0.22, 0.7))
    return finish(m, 3040, 0.45, 12, moss=0.12)


def bow():
    """뱃머리의 문. 원점이 바닥의 돌쩌귀이고 서 있다. 뭍에 닿으면 앞(x)으로 눕는다."""
    m = [beam((0.0, 0.02, z), (0.0, 0.93, z), 0.255, 0.06, wood(), (1, 0, 0), 1).tint(shade(0.7, 1.0)) for z in np.linspace(-0.96, 0.96, 8)]
    m += [beam((-0.05, y, -1.10), (-0.05, y, 1.10), 0.05, 0.12, "Oak", detail=1) for y in (0.16, 0.78)]
    m += [block(0.02, 0.86, 0.09, "Iron").move(0.045, 0.45, z) for z in (-0.72, 0.72)] + [ring(-0.09, 0.09, 0.0, 0.05).move(0, 0, z) for z in (-0.72, 0.72)]
    m.append(beam((0.07, 0.62, -1.15), (0.07, 0.62, 1.15), 0.08, 0.14, "Dark", detail=1))  # 고리를 미는 턱
    return finish(m, 3041, 0.4, 8, moss=0.08)


# --- 물문과 물탑 -------------------------------------------------------------------

def gate():
    """물문 한 짝. 원점이 돌쩌귀의 물낯이고 x로 2.4다. 밑은 물에 젖어 검다."""
    wide, low = 2.36, -1.2
    cut = np.linspace(0.02, wide, 9)
    m = [beam(((a + c) / 2, low, 0), ((a + c) / 2, TALL - 0.25 * g.dice.random(), 0), c - a - 0.014, 0.12, wood(0.45), (0, 0, 1), 1).tint(shade(0.55, 0.95)) for a, c in zip(cut, cut[1:])]
    rows = (0.55, 2.35, 4.15, 5.95, 7.55)
    m += [beam((0.0, y, -0.13), (wide, y, -0.13), 0.14, 0.26, "Oak", detail=2).tint(0.85) for y in rows]
    m += [beam((0.08, a + 0.1, -0.12), (wide - 0.08, c - 0.1, -0.12), 0.10, 0.18, "Dark", detail=1) for a, c in zip(rows, rows[1:])]
    m += [block(wide * 0.92, 0.11, 0.03, "Iron").move(wide * 0.46, y, z) for y in rows for z in (-0.215, 0.075)]
    m += [g.lathe([(y - 0.16, 0), (y - 0.16, 0.08), (y + 0.16, 0.08), (y + 0.16, 0)], "Iron", 12).spin(-90, "x") for y in rows]
    m += [block(0.07, 0.07, 0.05, "Iron").spin(45, "z").move(x, y, -0.24) for x in np.linspace(0.3, wide - 0.2, 5) for y in rows]
    return finish(m, 3050, 0.7, 10, moss=0.10)


def wall(wide, seed, broken):
    """물문 곁의 담. 원점이 물낯이고 x가 가운데에서의 너비다. 밑은 골짜기의 바닥까지 내려간다."""
    low = -12.6
    top = lambda s: TALL + 0.15 - broken * (0.9 * (s / wide) ** 2 + 0.35 * math.sin(s * 3.1) ** 2)
    m = []
    for turn in (0, 180):
        path = (np.stack([np.linspace(-wide / 2, wide / 2, 16), np.full(16, 0.42)], 1), np.tile((0.0, 1.0), (16, 1)))
        rise = (lambda s: top(s)) if turn == 0 else (lambda s: top(wide - s))
        v.STONE, v.COURSE = 0.72, 0.56
        m.append(loft.clad(path, low, rise, lambda p: 0.5 + 0.9 * g.solid_noise(p + turn, 0.4, seed), (), (0.36, 0.70), (0.6, 1.5), (0.0, 0.08)).spin(turn))
    m.append(skinned(v.refine(block(wide - 0.1, TALL - low - 1.6, 0.66), 0.8), "Rubble").tint(0.55).move(0, (TALL + low - 1.4) / 2, 0))
    y = low
    while y < TALL - broken * 0.5:  # 끝을 번갈아 문 귀돌
        for s in (-1, 1):
            h = g.dice.uniform(0.42, 0.62)
            m.append(stone(g.dice.choice((0.42, 0.66)), h - 0.01, 1.02, 50).move(s * (wide / 2 - 0.24), y + h / 2, 0))
        y += 0.52
    m += [stone(g.dice.uniform(0.5, 0.8), 0.3, 0.9, 50).spin(g.dice.uniform(-8, 8)).move(x, top(x + wide / 2) + 0.05, 0) for x in np.linspace(-wide / 2 + 0.5, wide / 2 - 0.5, max(2, round(wide / 0.95)))]
    return glass.well.stained(join(m), seed + 1, -1)


def jamb():
    """두 물문 사이의 기둥. 둑(왼손으로 2.4에서 2.9까지) 위에 쌓은 돌과 쇠띠다."""
    m, y = [], -1.3
    while y < TALL:
        h = g.dice.uniform(0.38, 0.62)
        m.append(stone(0.50, h - 0.01, g.dice.uniform(0.66, 0.78), 60).move(0, y + h / 2, 0))
        y += h
    m += [block(0.54, 0.09, 0.82, "Iron").move(0, k, 0) for k in (0.55, 4.15, 7.55)]
    return finish(m, 3060, 0.5, 8, moss=0.3)


def cistern():
    """물탑. 원점이 가운데의 바닥(난간길의 높이)이고 창이 x를 본다. 꼭대기의 널 깔때기가 비를 받는다."""
    half, high = SIGHT
    m = []
    p, w = g.arc(TOWER, -180, 180)
    path = (p, w)
    total = g.run(path)[-1]
    mid = total / 2
    q = np.degrees(math.asin((half + 0.22) / TOWER)) / 360 * total
    v.STONE, v.COURSE = 0.72, 0.52
    m.append(g.core(path, -0.8, lambda s: 7.1, 3070, 0.7, 0, [(mid - q, mid + q, -0.1, high + 0.2, 0)]))
    m.append(loft.clad(path, -0.8, lambda s: 7.2, lambda q_: 0.45 + 0.9 * g.solid_noise(q_, 0.4, 3071), [(mid, lambda y: q, -0.15, high + 0.25)], (0.46, 0.78), (0.7, 1.7), (0.0, 0.07)))
    face = TOWER + 0.02
    m += [beam((face - 0.20, -0.5, s * (half + 0.16)), (face - 0.20, high + 0.1, s * (half + 0.16)), 0.34, 0.62, "Oak", (1, 0, 0), 2) for s in (-1, 1)]
    m += [beam((face - 0.20, y, -half - 0.5), (face - 0.20, y, half + 0.5), 0.62, t, "Oak", (0, 1, 0), 2) for y, t in ((high + 0.22, 0.42), (-0.14, 0.26))]
    m += [block(0.03, 0.10, 0.9, "Iron").move(face + 0.12, y, s * (half + 0.3)) for y in (0.5, high - 0.1) for s in (-1, 1)]
    for y in (4.75, 6.35):  # 물의 무게를 견디게 조인 쇠테
        m.append(g.lathe([(y, TOWER + 0.02), (y, TOWER + 0.11), (y + 0.13, TOWER + 0.11), (y + 0.13, TOWER + 0.02)], "Iron", 40).spin(-90, "x"))
    # 비를 받는 널 깔때기
    for k in range(30):
        a = math.radians(12 * k)
        if k in (4, 17, 18):
            continue
        out = lambda r, y: (r * math.cos(a), y, r * math.sin(a))
        m.append(beam(out(TOWER - 0.35, 7.15), out(TOWER + 1.55, 8.35 - 0.10 * g.dice.random()), 0.86, 0.06, wood(), (0, 1, 0), 1).tint(shade(0.6, 0.95)))
    for k in range(12):
        a = math.radians(30 * k + 10)
        out = lambda r, y: (r * math.cos(a), y, r * math.sin(a))
        m.append(beam(out(TOWER - 0.05, 6.1), out(TOWER + 1.25, 8.0), 0.13, 0.15, "Dark", (0, 1, 0), 1))
        c = math.radians(30 * k + 40)
        m.append(beam(out(TOWER + 1.25, 8.02), ((TOWER + 1.25) * math.cos(c), 8.02, (TOWER + 1.25) * math.sin(c)), 0.12, 0.14, "Oak", detail=1))
    return glass.well.stained(finish(m, 3070, 0.8, 8, moss=0.2, soot=0.2), 3073, 0)


def rim():
    """첫 웅덩이의 둘레돌. 원점이 물낯의 가운데다. 물길로 나가는 데(x쪽)는 트였다."""
    m = []
    for k in range(24):
        a = 360 / 24 * k
        if min(a, 360 - a) < 44:
            continue
        m.append(stone(2 * math.pi * 3.75 / 24 * 0.99, g.dice.uniform(0.62, 0.74), 0.46, 60).move(0, -0.06, 0).turn(np.eye(3), (0, 0, 3.78)).spin(a + 90))
    return finish(m, 3080, 0.4, 8, moss=0.6)


MODELS = {
    "FluTrough": lambda: trough(11.0), "FluTroughB": lambda: trough(10.0), "FluTrestle": trestle, "FluTie": tie,
    "FluArm": arm, "FluYoke": yoke, "FluLatch": latch, "FluHook": hook, "FluWedge": wedge,
    "FluPaddle": paddle, "FluStake": stake, "FluLeafA": lambda: leaf(LEAVES[0], 3032), "FluLeafB": lambda: leaf(LEAVES[1], 3033),
    "FluHull": hull, "FluBow": bow,
    "FluGate": gate, "FluWall": lambda: wall(5.6, 3051, 1.0), "FluWallB": lambda: wall(2.3, 3053, 0.0), "FluJamb": jamb, "FluCistern": cistern, "FluRim": rim,
}
LEAVES = (5.2, 6.1)  # 두 널다리의 길이

if __name__ == "__main__":
    glass.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
