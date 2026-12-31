"""종탑의 둘째 방 "쇳물 저울 우물"에만 있는 것. 사람을 달아 올리는 두 접시와, 쇳물을 붓는 바가지와, 그것을 녹이는 가마다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/bel_scale.py -- game/assets/scans/bel_scale.glb [이름,이름]

- 연장은 `belfry.py`의 것이고 그림은 `belfry.glb`의 것을 함께 쓴다. 새 이름은 `Sca`로 시작한다.
- 접시에 딸린 것은 접시의 가운데에서 x가 벽 쪽이고 z가 회랑을 따라간다. 치수는 `sim/src/belfry/scale.rs`를 따른다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import village as v  # noqa: E402
from belfry import beam, block, ease, g, join, oiled, stone, turned, wooden  # noqa: E402

PAN = (2.2, 2.0)
HOOD, RIDGE, BACK = 2.8, 6.2, 6.3
BOX = 3.6  # 벽까지: 21 - 16 - 여유


def iron(w, h, d, tone=1.0):
    return block(w, h, d, "Iron").tint(tone)


def rivets(points, r=0.035):
    """쇠판의 대갈못."""
    return [turned([(0, r), (0.6 * r, 0.8 * r), (r, 0)], "Iron", 6).turn(v.basis(n, (0.03, 0.01, 1)), p) for p, n in points]


def scorched(m, seed, deep=0.7, slot=None):
    """불에 그을고 녹이 흘러내린 자국."""
    n = g.solid_noise(m.p, 0.7, seed) + 0.6 * g.solid_noise(m.p * (1, 0.2, 1), 2.6, seed + 1)
    g.blend(m, ease(-0.2, 0.9, n) * deep, (0.36, 0.30, 0.26))
    g.blend(m, ease(0.15, 0.9, -n) * 0.7, (1.35, 0.86, 0.60))
    m.c = np.clip(m.c, 0, 1)
    return m


def pan():
    """사람이 타는 접시. 무쇠 테에 두꺼운 널을 끼우고 등판이 벽의 톱니 기둥을 문다. 가파른 무쇠 덮개가 등판에 매달렸다. 원점은 접시 윗면의 가운데다."""
    x1, z1 = PAN
    m, cut = [], g.split(2 * z1 - 0.24, 0.30, 0.44) - z1 + 0.12
    for z0, z2 in zip(cut, cut[1:]):  # 널 사이의 틈으로 쇳물이 빠진다
        m.append(beam((-x1 + 0.12, -0.06, (z0 + z2) / 2), (x1 - 0.1, -0.06, (z0 + z2) / 2), z2 - z0 - 0.03, 0.12, "Dark" if g.dice.random() < 0.6 else "Oak", detail=1).tint(g.dice.uniform(0.6, 0.95)))
    m += [iron(2 * x1, 0.24, 0.12).move(0, -0.10, s * (z1 - 0.06)) for s in (-1, 1)] + [iron(0.12, 0.24, 2 * z1).move(s * (x1 - 0.06), -0.10, 0) for s in (-1, 1)]
    m += [iron(0.16, 0.06, 0.5).move(-x1 + 0.08, 0.035, s * (z1 - 0.24)) for s in (-1, 1)]
    m += [beam((-x1 + 0.1, -0.29, z), (x1 + 0.2, -0.29, z), 0.20, 0.24, "Oak", detail=1) for z in (-1.35, 0, 1.35)]
    # 접시를 등판에 버틴 두 까치발
    m += [v.bar(np.array((-1.0, -0.42, z)), np.array((x1 + 0.16, -1.75, z)), 0.16, "Iron") for z in (-1.35, 1.35)]
    m += [iron(0.22, 0.14, 3.0).move(x1 + 0.12, -1.72, 0)]
    # 등판: 무쇠 살과 그 사이의 헌 널. 기둥을 문 바퀴 넷
    m += [v.bar(np.array((x1 + 0.12, -1.8, z)), np.array((x1 + 0.12, BACK, z)), 0.17, "Iron") for z in (-1.9, -0.62, 0.62, 1.9)]
    m += [iron(0.13, 0.16, 3.96).move(x1 + 0.12, y, 0) for y in (0.05, 1.45, 2.8, 4.5, BACK - 0.1)]
    for side in (-1, 1):
        cut = g.split(1.2, 0.26, 0.42) + 0.66
        m += [beam((x1 + 0.13, 0.1, side * (p + q) / 2), (x1 + 0.13, 2.8 - g.dice.uniform(0, 0.15), side * (p + q) / 2), 0.07, q - p - 0.02, "Dark", detail=0).tint(g.dice.uniform(0.6, 0.95)) for p, q in zip(cut, cut[1:])]
    m += [turned([(-0.10, 0.0), (-0.10, 0.17), (0.10, 0.17), (0.10, 0.0)], "Brass", 18).spin(90, "x").move(x1 + 0.36, y, z) for y in (-0.6, 2.4, 5.0) for z in (-0.52, 0.52)]
    wood = wooden(m, 2400, 0.5)
    # 덮개
    slope = np.array((0.0, RIDGE - HOOD, -(z1 + 0.15)))
    h = []
    for s in (-1, 1):
        q = lambda x, t: np.array((x, HOOD + slope[1] * t, s * (z1 + 0.15) * (1 - t)))
        up = (0, z1 + 0.15, s * (RIDGE - HOOD))
        for k, (x0, x2) in enumerate(((-2.3, -0.78), (-0.78, 0.76), (0.76, 2.3))):  # 겹쳐 박은 쇠판
            for t0, t1 in ((-0.02, 0.52), (0.48, 1.0)):
                mid = (q((x0 + x2) / 2, t0) + q((x0 + x2) / 2, t1)) / 2
                long = np.linalg.norm(q(0, t1) - q(0, t0))
                rot = v.basis(q(0, 1) - q(0, 0), up)
                h.append(v.refine(iron(x2 - x0 + 0.06, long, 0.035, g.dice.uniform(0.75, 1.0)), 0.2).turn(rot, mid + np.array(up) / np.linalg.norm(up) * 0.012 * ((k % 2) + (t0 > 0))))
        for x in (-2.3, -0.77, 0.77, 2.3):
            h.append(v.bar(q(x, -0.03), q(x, 1.0), 0.09, "Iron"))
        n = np.array(up) / np.linalg.norm(up)
        h += rivets([(q(x + d, t) + n * 0.03, n) for x in (-2.3, -0.77, 0.77, 2.3) for d in (-0.1, 0.1) for t in np.linspace(0.05, 0.95, 9) if abs(x + d) < 2.3])
        h.append(v.bar(q(-2.35, 0) + (0, -0.03, 0), q(2.35, 0) + (0, -0.03, 0), 0.11, "Iron"))
        h.append(v.bar(q(2.3, 0.02), np.array((x1 + 0.12, HOOD - 0.7, s * 1.9)), 0.08, "Iron"))
        for x in (-2.27, 2.27):  # 옆의 세모판
            sx = np.sign(x)
            for d, f in ((0.0, sx), (0.03, -sx)):  # 겉과 속. 같은 면에 두 장을 겹치지 않는다
                tri = np.array([(x - d * sx, HOOD, 0), (x - d * sx, HOOD, s * (z1 + 0.12)), (x - d * sx, RIDGE - 0.05, 0)])
                h.append(v.refine(v.wood(v.quads(tri, [(0, 1, 2) if s * f < 0 else (0, 2, 1)]), "Iron", "y"), 0.22))
    h.append(v.bar(np.array((-2.4, RIDGE, 0)), np.array((x1 + 0.2, RIDGE, 0)), 0.15, "Iron"))
    # 덮개의 밑면
    h.append(v.refine(iron(4.5, 0.03, 4.2, 0.6), 0.3).move(0, HOOD + 0.02, 0))
    h += [iron(4.5, 0.10, 0.10).move(0, HOOD - 0.02, z) for z in (-1.0, 0, 1.0)]
    return join([wood, scorched(oiled(join(h), 2410, 0.6), 2411)])


def rack():
    """접시가 타고 오르는 톱니 기둥. 벽에 세 군데 물렸고, 꼭대기에 사슬을 넘기는 두 도르래의 팔이 있다. y는 탑의 높이다."""
    low, high = 5.0, 20.2
    m = [beam((3.12, low, 0), (3.12, (low + high) / 2 + 0.1, 0), 0.44, 0.40, "Oak", (1, 0, 0), 2), beam((3.12, (low + high) / 2 - 0.1, 0), (3.12, high, 0), 0.44, 0.40, "Oak", (1, 0, 0), 2)]
    m += [iron(0.05, high - low, 0.30).move(2.89, (low + high) / 2, 0)]
    m += [iron(0.13, 0.17, 0.26).spin(18, "z").move(2.83, y, 0) for y in np.arange(low + 0.3, high - 0.2, 0.5)]
    for y in (5.6, 9.3, 13.0, 16.7, 19.9):
        m += [beam((3.2, y, 0), (BOX + 1.75, y, 0), 0.26, 0.28, "Oak", detail=1), iron(0.52, 0.14, 0.52).move(3.12, y, 0)]
        m.append(stone(0.42, 0.62, 0.80, 60, 0.04, 0.12, 7).move(BOX + 1.42, y - 0.02, 0))
    m += [beam((3.4, 5.5, 0), (BOX + 1.6, 3.6, 0), 0.24, 0.24, "Oak", detail=1), beam((3.2, 18.4, 0), (4.95, 19.8, 0), 0.20, 0.20, "Oak", detail=1)]
    m.append(beam((2.62, 19.75, -1.0), (2.62, 19.75, 1.0), 0.18, 0.22, "Oak", detail=1))
    m += [beam((2.6, 19.75, z), (3.2, 19.9, 0.0), 0.14, 0.16, "Oak", detail=1) for z in (-0.85, 0.85)]
    return wooden(m, 2420)


def screen():
    """위 회랑의 끝에서 내려 세운 막이. 두 기둥에 헌 널을 가로 대고 쇳물이 튀는 데에 쇠판을 덧댔다. 안쪽 기둥에 바가지의 팔이 돈다. y는 탑의 높이다."""
    low, high = 6.1, 13.55
    m = [beam((x, low - 0.35, 0.05), (x, high, 0.05), 0.30, 0.30, "Oak", (1, 0, 0), 1) for x in (-2.4, 2.45)]
    y = low
    while y < high - 0.15:
        h = min(g.dice.uniform(0.30, 0.46), high - y)
        m.append(beam((-2.5, y + h / 2, g.dice.uniform(-0.02, 0.02)), (2.55, y + h / 2 + g.dice.uniform(-0.02, 0.02), 0), 0.07, h - 0.02, "Dark" if g.dice.random() < 0.55 else "Oak", (0, 1, 0), 0).tint(g.dice.uniform(0.55, 0.95)))
        y += h
    # 벽에서 뻗어 두 기둥을 인 들보와 버팀목
    m += [beam((-2.75, low - 0.2, 0.05), (5.2, low - 0.2, 0.05), 0.32, 0.34, "Oak", detail=1), beam((1.0, low - 0.35, 0.05), (4.95, 3.3, 0.05), 0.26, 0.26, "Oak", detail=1)]
    m.append(stone(0.6, 0.6, 0.85, 70, 0.04, 0.14, 7).move(4.85, 3.1, 0.05))
    plate = []
    for s in (-1, 1):  # 두 면에 같은 것이 있어 어느 나선에도 쓴다
        for x, y, w, h in ((-0.9, 10.2, 2.0, 1.7), (0.7, 12.5, 2.3, 1.5), (0.9, 9.0, 1.4, 1.2)):
            plate.append(v.refine(iron(w, h, 0.03, g.dice.uniform(0.7, 1.0)), 0.25).spin(g.dice.uniform(-2, 2), "z").move(x, y, s * 0.07))
            plate += rivets([((x + i * (w / 2 - 0.09), y + j * (h / 2 - 0.09), s * 0.085), (0, 0, s)) for i in (-1, 0, 1) for j in (-1, 1)])
    return join([wooden(m, 2430, 0.6), scorched(oiled(join(plate), 2431, 0.5), 2432)])


def sill():
    """회랑의 끝과 접시 사이의 문지방. 윗면이 y 0이다."""
    m = [beam((-2.2, -0.05, z), (2.2, -0.05, z), 0.33, 0.10, "Dark", detail=0).tint(t) for z, t in ((-0.345, 0.8), (0, 0.95), (0.345, 0.7))]
    m += [iron(0.10, 0.03, 1.03).move(x, 0.005, 0) for x in (-1.9, 0, 1.9)]
    m += [beam((-2.2, -0.20, z), (2.2, -0.20, z), 0.16, 0.20, "Oak", detail=1) for z in (-0.36, 0.36)]
    m += [beam((2.0, -0.32, 0), (5.2, -0.32, 0), 0.26, 0.28, "Oak", detail=1), beam((1.9, -0.4, 0), (4.95, -2.4, 0), 0.22, 0.22, "Oak", detail=1), stone(0.5, 0.5, 0.7, 60, 0.04, 0.12, 6).move(4.9, -2.5, 0), beam((-2.1, -0.34, 0), (2.4, -0.34, 0), 0.22, 0.20, "Oak", detail=1)]
    return wooden(m, 2440)


def ladle():
    """쇳물 바가지. 진흙을 바른 무쇠 그릇에 귀가 둘이고 활 모양 손잡이에 걸렸다. 원점은 그릇의 축이고 손잡이 끝이 y 0.8이다. 기울 때는 z를 돈다."""
    m = [turned([(-0.5, 0.0), (-0.5, 0.24), (-0.42, 0.34), (0.26, 0.45), (0.26, 0.50), (0.34, 0.50), (0.34, 0.39), (0.24, 0.385), (-0.30, 0.28), (-0.34, 0.0)], "Iron", 26)]
    m += [turned([(y, 0.40 + y * 0.13), (y, 0.45 + y * 0.13), (y + 0.07, 0.46 + y * 0.13), (y + 0.07, 0.41 + y * 0.13)], "Iron", 26) for y in (-0.28, 0.02)]
    m.append(beam((-0.44, 0.31, 0), (-0.66, 0.36, 0), 0.24, 0.08, "Iron"))
    q = np.linspace(0, math.pi, 11)
    rim = [np.array((0, 0.10 + 0.70 * math.sin(a), 0.55 * math.cos(a))) for a in q]
    m += [v.bar(p, r, 0.055, "Iron") for p, r in zip(rim, rim[1:])]
    m += [turned([(-0.06, 0), (-0.06, 0.07), (0.06, 0.07), (0.06, 0)], "Iron", 10).spin(90, "x").move(0, 0.10, s * 0.53) for s in (-1, 1)]
    return scorched(oiled(v.refine(join(m), 0.3), 2450, 0.6), 2451)


def melt():
    """그릇에 고인 쇳물의 낯. 반지름 1의 원판이고 게임이 빛으로 그린다."""
    q = np.linspace(0, 2 * math.pi, 25)[:-1]
    return v.quads([(0, 0, 0)] + [(math.cos(a), 0, math.sin(a)) for a in q], [(0, (k + 1) % 24 + 1, k + 1) for k in range(24)], "Iron")


def arm(long):
    """바가지를 건 팔. 원점이 막이의 기둥이고 x로 뻗는다."""
    m = [beam((-0.1, 0.05, 0), (long + 0.12, 0.05, 0), 0.13, 0.17, "Oak", detail=1), v.bar(np.array((0.2, -0.95, 0)), np.array((1.15, -0.02, 0)), 0.09, "Iron")]
    m += [turned([(y - 0.09, 0.0), (y - 0.09, 0.25), (y + 0.09, 0.25), (y + 0.09, 0.0)], "Iron", 16) for y in (0.05, -0.95)]
    m += [iron(0.10, 0.22, 0.20).move(x, 0.05, 0) for x in (0.9, long - 0.25, long)]
    m += [iron(0.05, 0.16, 0.05).move(long, -0.07, 0)]
    return scorched(oiled(v.refine(join(m), 0.4), 2460, 0.5), 2461, 0.4)


def furnace():
    """문의 다리 밑에 앉은 가마. 벽에서 뻗은 들보에 막돌을 쌓고 무쇠 띠로 죄었다. 입은 축을 본다. 원점은 탑의 축이고 x가 180도 쪽이다. y는 탑의 높이다."""
    r0, r1, low, high, half = 17.1, 21.2, 6.6, 13.05, 2.15
    m = []
    for z in (-1.9, -0.6, 0.6, 1.9):
        m += [beam((16.6, low - 0.25, z), (r1, low - 0.25, z), 0.40, 0.46, "Oak", detail=1), beam((17.4, low - 0.45, z), (20.9, 3.5 + abs(z) * 0.2, z), 0.30, 0.30, "Oak", detail=1), stone(0.6, 0.6, 0.7, 60, 0.04, 0.12, 6).move(20.8, 3.3 + abs(z) * 0.2, z)]
    m += [beam((16.8, low - 0.02, -2.4), (16.8, low - 0.02, 2.4), 0.34, 0.26, "Oak", detail=1)]
    wood = wooden(m, 2470)
    s, y, course = [b.skinned(v.refine(block(r1 - r0 - 0.5, high - low - 0.1, 2 * half - 0.5), 0.8), "Rubble").move((r0 + r1) / 2 + 0.2, (low + high) / 2, 0).tint(0.10)], low + 0.1, 0
    mouth = lambda z, y: abs(z) < 0.80 and y < 9.5 or (z / 0.80) ** 2 + ((y - 9.5) / 0.80) ** 2 < 1 or abs(z) > 5
    while y < high - 0.1:
        h = min(g.dice.uniform(0.36, 0.56), high - y)
        shrink = 0.16 * ease(9.8, 13.0, np.array(y)) * 3  # 위로 갈수록 좁아진다
        w = half - shrink
        cut = g.split(2 * w, 0.45, 0.95) - w
        for p, q in zip(cut, cut[1:]):
            mid = (p + q) / 2
            if y > 8.1 and mouth(mid, y + h / 2):
                continue
            s.append(b.g.set_(stone(q - p - 0.015, h - 0.015, 0.55, 60, 0.04, 0.13, 7, "Rubble" if g.dice.random() < 0.55 else "Hewn").move(0, 0, 0), (r0 + shrink + g.dice.uniform(-0.05, 0.05) + 0.2, y + h / 2, mid), (0, 0, 1)))
        for sgn in (-1, 1):
            cut = g.split(r1 - r0 - 0.5, 0.6, 1.2) + r0 + 0.5
            s += [stone(q - p - 0.015, h - 0.015, 0.5, 50, 0.04, 0.13, 6, "Rubble" if g.dice.random() < 0.55 else "Hewn").move((p + q) / 2, y + h / 2, sgn * (w - 0.2)) for p, q in zip(cut, cut[1:])]
        y += h
        course += 1
    for k in range(9):  # 입의 홍예돌
        a = math.radians(180 * (k + 0.5) / 9)
        s.append(stone(0.34, 0.46, 0.62, 60, 0.03, 0.10, 6, "Hewn").spin(math.degrees(a) - 90, "z").turn(b.v.rotation(90), (r0 + 0.08, 9.5 + 0.98 * math.sin(a), 0.98 * math.cos(a))))
    s += [stone(0.62, 0.42, 0.34, 60, 0.03, 0.10, 6, "Hewn").move(r0 + 0.08, y, z * 0.99) for y in (8.35, 8.8, 9.25) for z in (-1, 1)]
    s.append(stone(0.9, 0.24, 2.4, 80, 0.04, 0.12, 8, "Hewn").move(r0 - 0.05, 8.05, 0))
    body = b.sooty(b.aged(join(s), 2475, moss=0.0, far=0.8, rays=16, dark=0.25), 2476, strength=0.9)
    black = 1 - ease(0.6, 2.6, np.hypot(body.p[..., 1] - 10.8, body.p[..., 2]))
    g.blend(body, black * ease(r0 + 1.2, r0, body.p[..., 0]), (0.30, 0.25, 0.22))
    metal = []
    for y in (7.4, 10.9, 12.3):
        w = half + 0.08 - (0.48 * float(ease(9.8, 13.0, np.array(y))))
        shift = half + 0.08 - w
        metal += [iron(0.07, 0.17, 2 * w).move(r0 + shift - 0.12, y, 0)] + [iron(r1 - r0, 0.17, 0.07).move((r0 + r1) / 2 + 0.05, y, z * (w + 0.02)) for z in (-1, 1)]
        metal += rivets([((r0 + shift - 0.16, y, z), (-1, 0, 0)) for z in np.linspace(-w + 0.2, w - 0.2, 6)], 0.05)
    return join([wood, body, scorched(oiled(join(metal), 2477, 0.5), 2478)])


def gutter():
    """쇳물이 흐르는 홈통 1m. x로 뻗고 홈의 바닥이 y 0이다."""
    m = [stone(0.54, 0.10, 0.42, 40, 0.02, 0.05, 3, "Rubble").move(x, -0.07, 0) for x in (0.25, 0.75)]
    m += [stone(0.52, 0.24, 0.10, 40, 0.02, 0.06, 4, "Rubble").move(x, 0.03, s * 0.21) for x in (0.25, 0.75) for s in (-1, 1)]
    m += [iron(1.02, 0.05, 0.52).move(0.5, -0.145, 0), iron(0.07, 0.34, 0.05).move(0.5, 0.0, 0.28), iron(0.07, 0.34, 0.05).move(0.5, 0.0, -0.28)]
    return scorched(oiled(join(m), 2480, 0.7), 2481, 0.5)


def moulds():
    """식은 틀을 세워 둔 선반에 놋쇠 도시락 여섯. 넷은 먼지가 앉았고 둘은 닦아 엎어 두었으며 그 밑에 재가 얇게 깔렸다. 원점은 바닥이고 +x가 벽이다."""
    m = [beam((0, y, -1.3), (0, y, 1.3), 0.46, 0.07, "Oak", detail=1) for y in (0.42, 0.98, 1.55)] + [beam((x, 0, z), (x, 1.75, z), 0.10, 0.10, "Dark", detail=1) for x in (-0.2, 0.2) for z in (-1.22, 1.22)]
    m += [b.skinned(block(0.30, 0.34, 0.46), "Rubble").tint(g.dice.uniform(0.5, 0.8)).spin(g.dice.uniform(-6, 6)).move(0.02, 0.62, z) for z in (-0.9, -0.3, 0.45)]
    m += [block(0.28, 0.05, 0.40, "Iron").spin(70, "z").move(0.05, 0.60, 0.95 + 0.06 * k) for k in range(2)]
    wood = wooden(m, 2490, 0.5)
    lunch = []
    for k, z in enumerate((-1.0, -0.62, -0.24, 0.16)):
        c = join([turned([(0, 0), (0, 0.13), (0.02, 0.145), (0.13, 0.15), (0.135, 0.158), (0.15, 0.155), (0.19, 0.08), (0.195, 0)], "Brass", 18), turned([(0.19, 0), (0.19, 0.028), (0.215, 0.03), (0.22, 0)], "Brass", 10)])
        lunch.append(oiled(c, 2491 + k, 0.9).tint(0.62, 0.60, 0.56).move(g.dice.uniform(-0.05, 0.05), 1.02, z))
    for z in (0.58, 0.98):
        lunch.append(turned([(0, 0.15), (0.13, 0.145), (0.145, 0.13), (0.15, 0)], "Brass", 18).tint(1.25).move(-0.03, 1.025, z))
        lunch.append(b.skinned(turned([(0, 0.21), (0.006, 0.19), (0.009, 0)], "Dark", 14), "Rubble").tint(0.9).move(-0.03, 1.016, z))
    return join([wood] + lunch)


def window():
    """벽에 덧댄 창틀. 살 뒤의 뿌연 유리는 게임이 빛으로 그린다. 원점은 창턱의 가운데이고 x가 벽 쪽이다. 안목은 폭 1.24에 높이 2.4다."""
    m = []
    for s in (-1, 1):
        y = 0.0
        while y < 2.35:
            h = min(g.dice.uniform(0.34, 0.62), 2.4 - y)
            wide = g.dice.uniform(0.34, 0.62)
            m.append(stone(0.62, h - 0.012, wide, 70, 0.04, 0.14, 8, "Rubble" if g.dice.random() < 0.3 else "Hewn").move(-0.02, y + h / 2, s * (0.62 + wide / 2)))
            y += h
    m += [stone(0.86, 0.26, b_ - a - 0.014, 80, 0.05, 0.16, 8, "Hewn").move(-0.10, -0.13, (a + b_) / 2) for a, b_ in ((-1.15, -0.2), (-0.2, 1.1))]
    m += [stone(0.66, 0.44, b_ - a - 0.012, 80, 0.04, 0.15, 8, "Hewn").move(-0.02, 2.40 + 0.22 + (0.05 if k == 1 else 0), (a + b_) / 2) for k, (a, b_) in enumerate(((-1.15, -0.32), (-0.32, 0.34), (0.34, 1.12)))]
    body = b.sooty(b.aged(join(m), 2500, moss=0.25, far=0.8, rays=14, dark=0.3), 2501, strength=0.35)
    w = [beam((-0.04, 0, z), (-0.04, 2.42, z), 0.09, 0.10, "Dark", (1, 0, 0), 1) for z in (-0.57, 0.0, 0.57)]
    w += [beam((-0.05, y, -0.62), (-0.05, y, 0.62), 0.07, 0.07, "Dark", detail=1) for y in (0.04, 0.62, 1.20, 1.78, 2.36)]
    # 떨어져 비스듬히 걸린 덧문 한 짝
    for k in range(4):
        w.append(block(0.05, 2.1 + g.dice.uniform(-0.1, 0.1), 0.17, "Dark").tint(g.dice.uniform(0.6, 0.95)).move(0, 0, -0.27 + 0.18 * k).spin(-7, "x").move(-0.40, 1.02, 1.06))
    w += [block(0.05, 0.10, 0.78, "Oak").spin(-7, "x").move(-0.46, y, 1.06 + (1.02 - y) * 0.12) for y in (0.35, 1.75)]
    return join([body, wooden(w, 2502, 0.5)])


MODELS = {
    "ScaPan": pan, "ScaRack": rack, "ScaScreen": screen, "ScaSill": sill, "ScaLadle": ladle, "ScaMelt": melt,
    "ScaArm": lambda: arm(math.hypot(2.2, 3.35)), "ScaArmB": lambda: arm(math.hypot(2.2, 1.55)),
    "ScaFurnace": furnace, "ScaGutter": gutter, "ScaMoulds": moulds, "ScaWindow": window,
}

if __name__ == "__main__":
    b.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
