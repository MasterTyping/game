"""종탑의 넷째 방 "당직 숙소"에만 있는 것. 윗마루와 부러진 사다리, 침상과 부목, 난로와 옷장, 문을 두른 쇠살 우리, 놋쇠가 이는 쟁반이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/bel_lodge.py -- game/assets/scans/bel_lodge.glb [이름,이름]

- 연장은 `belfry.py`의 것이고 그림은 `belfry.glb`의 것을 함께 쓴다.
- 침상, 창, 우리, 문, 종줄의 원점은 탑의 축이고 0도에 놓인다. 나머지는 제 발치의 가운데가 원점이며 x가 바깥이다.
- 치수는 `sim/src/belfry/lodge.rs`의 `LOFT`, `ENDS`, `PLATE`, `CAGE`, `BARS`, `ROOF`, `TALL`을 따른다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import village as v  # noqa: E402
from belfry import WALL, at, beam, block, g, hung, join, planks, rib, stone, strut, turned  # noqa: E402

LOFT, SPAN = (17.5, WALL + 0.15), 11.0  # 윗마루의 반지름과 각의 반폭
PLATE = 1.15
CAGE, BARS, ROOF, TALL = 16.5, 9.5, 4.0, 3.4
v.GRAIN |= {"Hewn": (0.3, 0.3), "Rubble": (1.4, 1.4)}
BRIGHT = 2.4  # 정점 색은 1을 넘지 못한다. 흰 천과 갓 깎은 나무가 든 모형은 이만큼 어둡게 적고 게임이 도로 밝힌다
WOOL, LINEN, OLD = (0.98, 0.62, 0.40), (1.55, 1.42, 1.18), (0.62, 0.52, 0.42)


def low(a, n, seed):
    """0..1의 얼룩."""
    return 0.5 + 0.5 * g.solid_noise(a, n, seed)


def fabric(on, us, ws, tint, thick=0.0):
    """`on(u, w)`가 정한 겉을 앞뒤로 짠 천. 자리는 미터라 결이 고르다."""
    points = [on(u, w) for w in ws for u in us]
    n = len(us)
    uv = [(u * 3.4, w * 3.4) for w in ws for u in us]
    faces = [(j * n + i, j * n + i + 1, (j + 1) * n + i + 1, (j + 1) * n + i) for j in range(len(ws) - 1) for i in range(n - 1)]
    face = v.smooth(v.quads(points, faces, "Hewn", uv), 70).tint(*tint)
    back = v.Mesh(face.p[:, ::-1] - face.n[:, ::-1] * thick, -face.n[:, ::-1], face.u[:, ::-1], face.m, face.c[:, ::-1])
    return join([face, back])


def bright(make):
    def made_():
        m = make()
        m.c = m.c / BRIGHT
        return m
    return made_


def cushion(x0, x1, z, y0, high, tint, seed, soft=5.0):
    """속을 채운 자루. 네 귀가 처지고 가운데가 부르다."""
    dice = np.random.default_rng(seed)
    a, c = dice.uniform(0, 6, 2)
    def side(sign):
        def on(u, w):
            s, t = 2 * u / (x1 - x0), w / z
            edge = max(0.0, 1 - abs(s) ** soft) ** 0.45 * max(0.0, 1 - abs(t) ** soft) ** 0.45
            lump = 0.02 * math.sin(5.1 * u + a) * math.cos(6.3 * w + c)
            return ((x0 + x1) / 2 + u, y0 + high / 2 + sign * (high / 2 + lump) * edge, -w)
        half = (x1 - x0) / 2
        return fabric(on, np.linspace(-half, half, 25), np.linspace(-z, z, 15), tint)
    return join([side(1), side(-1)])


# --- 윗마루 ----------------------------------------------------------------------

def ladder(long, lost=()):
    """두 기둥과 가로대. y로 서고 z가 폭이다."""
    m = [beam((0, 0, z), (0, long, z), 0.10, 0.12, "Oak", (1, 0, 0), 1) for z in (-0.38, 0.38)]
    count = int(long / 0.42)
    m += [beam((0, 0.25 + 0.42 * k, -0.42), (0, 0.25 + 0.42 * k, 0.42), 0.06, 0.07, "Oak", detail=0) for k in range(count) if k not in lost]
    return join(m)


def splinters(y, seed):
    """부러진 기둥의 끝. 결을 따라 찢긴 가시다."""
    dice = np.random.default_rng(seed)
    return [beam((dice.uniform(-0.03, 0.03), y + 0.05, z + dice.uniform(-0.04, 0.04)), (dice.uniform(-0.03, 0.03), y - dice.uniform(0.10, 0.34), z + dice.uniform(-0.04, 0.04)), 0.03, 0.035, "Oak", (1, 0, 0), 0).tint(1.35) for z in (-0.38, 0.38) for _ in range(4)]


def upper():
    """윗마루 22도. 벽에서 뻗은 들보가 받치고, 허공 쪽 가운데에 부러진 사다리의 윗동이 걸려 있다."""
    r0, r1 = LOFT
    m = planks(r0, r1, -SPAN, SPAN) + rib(r0 + 0.2, -SPAN, SPAN, -0.23) + rib(r1 - 0.5, -SPAN, SPAN, -0.23)
    m += b.curb(r0 + 0.08, -SPAN, -2.0) + b.curb(r0 + 0.08, 2.0, SPAN)
    for a in (-8.5, 0.0, 8.5):
        m += strut(a, r0, deep=2.3)
    stub = join([ladder(2.3, (0,)).move(0, -1.35, 0)] + splinters(-1.33, 5))
    m.append(stub.spin(6, "z").move(r0 - 0.10, 0, 0))
    m += [block(0.34, 0.07, 0.10, "Iron").move(r0 + 0.02, 0.06, z) for z in (-0.38, 0.38)]
    return b.wooden(m, 3000)


def fallen():
    """마루 밑에 떨어져 누운 사다리의 아랫동. 발치의 가운데가 원점이고 z를 따라 눕는다."""
    m = join([ladder(4.4, (3, 7))] + [p.move(0, 0, 0).turn(np.diag([1, -1, 1]), (0, 3.1, 0)) for p in splinters(-1.33, 9)])
    m = m.move(0, -2.2, 0).spin(90, "z").spin(90).move(0, 0.10, 0)
    return b.wooden([m, m[:0]], 3010, 0.7)


def foot():
    """사다리가 서 있던 자리. 쇠를 두른 널판에 두 기둥의 장부 구멍과 닳은 발자리가 남았다. 윗면이 y 0.03이다."""
    m = []
    cut = g.split(1.9, 0.3, 0.42) - 0.95
    for a, c in zip(cut, cut[1:]):
        half = math.sqrt(max(1.0 - min(abs(a), abs(c)) ** 2, 0.1))
        m.append(beam((-half, -0.015, (a + c) / 2), (half, -0.015, (a + c) / 2), c - a - 0.012, 0.09, "Oak", detail=0).tint(1.25))
    m.append(turned([(-0.05, 1.06), (0.035, 1.06), (0.045, 1.00), (0.03, 0.93)], "Brass", 40).tint(0.8))
    m += [block(0.16, 0.02, 0.18, "Dark").move(0.55, 0.026, z).tint(0.25) for z in (-0.38, 0.38)]
    m += [v.hoop(0.13, 0.03).spin(90, "x").move(0.55, 0.04, z) for z in (-0.38, 0.38)]
    return b.wooden(m, 3020, 0.4)


# --- 침상 ------------------------------------------------------------------------

def frame(seed):
    """참나무 침상의 틀. 머리가 벽 쪽이다."""
    x0, x1, z = 18.62, 20.78, 0.50
    m = [beam((x, 0, s * z), (x, h, s * z), 0.10, 0.10, "Oak", (1, 0, 0), 1) for s in (-1, 1) for x, h in ((x0, 0.52), (x1, 0.98))]
    m += [beam((x0, 0.24, s * z), (x1, 0.24, s * z), 0.06, 0.15, "Oak", detail=1) for s in (-1, 1)]
    m += [beam((x, y, -z), (x, y, z), 0.05, h, "Oak", detail=0) for x, y, h in ((x0, 0.24, 0.15), (x0, 0.44, 0.10), (x1, 0.62, 0.16), (x1, 0.86, 0.16))]
    m += [beam((x, 0.21, -z), (x, 0.21, z), 0.13, 0.03, "Dark", detail=0) for x in np.linspace(x0 + 0.15, x1 - 0.12, 9)]
    m += [block(0.12, 0.05, 0.12, "Iron").move(x, 0.30, s * (z + 0.01)) for s in (-1, 1) for x in (x0, x1)]
    return b.wooden(m, seed, 0.5)


def ash(m, seed, much):
    """내려앉은 재와 때."""
    g.blend(m, b.ease(0.35, 0.8, low(m.p, 1.9, seed)) * much, (0.42, 0.38, 0.34))
    g.blend(m, b.ease(0.55, 0.9, low(m.p, 6.0, seed + 1)) * much, (0.24, 0.20, 0.17))
    m.c = np.clip(m.c, 0, 1.6)
    return m


def used():
    """누가 자다 간 침상. 이불은 발치로 걷어차였고 자리는 눌린 채 재가 앉았다."""
    dice = np.random.default_rng(31)
    k = dice.uniform(0, 6, 6)
    m = [cushion(18.70, 20.70, 0.45, 0.24, 0.17, OLD, 3), cushion(20.14, 20.66, 0.30, 0.37, 0.14, (0.86, 0.76, 0.62), 4, 3.0).spin(0)]
    def on(u, w):
        # 걷어차인 이불. 주름이 비스듬히 뭉친다.
        t = (u + 0.62) / 1.24
        bulk = 0.10 + 0.13 * math.sin(math.pi * min(max(t, 0), 1)) ** 0.7
        fold = 0.050 * math.sin(11 * u + 4 * w + k[0]) + 0.035 * math.sin(19 * u - 7 * w + k[1]) + 0.022 * math.sin(31 * w + 9 * u + k[2])
        edge = 0.50 + 0.07 * math.sin(4 * u + k[3])
        over = max(abs(w) - edge, 0.0)
        y = 0.40 + (bulk + fold) * (1 - 0.4 * (abs(w) / 0.9) ** 2)
        if over > 0:
            y = max(0.40 + (bulk + fold) * 0.6 - over * 1.6, 0.05)
        z = math.copysign(min(abs(w), edge + 0.10 + 0.03 * math.sin(9 * u)), w)
        return (19.32 + u + 0.10 * math.sin(3 * w + k[4]) - 0.12 * w, y, -z + 0.05)
    m.append(fabric(on, np.linspace(-0.62, 0.62, 44), np.linspace(-0.72, 0.72, 48), OLD, 0.012))
    return join([frame(3030), ash(join(m), 3031, 0.85)])


def made():
    """새로 갠 침상. 팽팽한 이불 위에 흰 홑청이 한 뼘 접혀 넘어왔고 발치에 담요가 네모반듯하다."""
    m = [cushion(18.70, 20.70, 0.45, 0.24, 0.18, LINEN, 6), cushion(20.20, 20.66, 0.36, 0.40, 0.15, LINEN, 7, 3.4)]
    def spread(x0, x1, up, drop, ripple):
        def on(u, w):
            over = max(abs(w) - 0.46, 0.0)
            y = 0.435 + up - 0.02 * (w / 0.46) ** 4 if over == 0 else 0.415 + up - over
            z = math.copysign(min(abs(w), 0.46 + 0.035 + up + 0.012 * math.sin(17 * u) * min(over * 6, 1)), w)
            return ((x0 + x1) / 2 + u, y + ripple * math.sin(9 * u) * math.cos(5 * w), -z)
        half = (x1 - x0) / 2
        return lambda tint: fabric(on, np.linspace(-half, half, max(6, int(half * 30))), np.linspace(-0.46 - drop, 0.46 + drop, 40), tint, 0.012)
    m.append(spread(18.66, 20.00, 0.0, 0.17, 0.004)(WOOL))
    m.append(spread(19.72, 20.10, 0.018, 0.15, 0.003)(LINEN))
    # 가장자리의 두 줄
    m += [spread(x, x + 0.05, 0.006, 0.17, 0.004)((0.42, 0.16, 0.12)) for x in (18.76, 18.88)]
    for n in range(3):  # 개어 올린 담요
        m.append(cushion(18.74 + 0.01 * n, 19.14 - 0.01 * n, 0.34 - 0.012 * n, 0.445 + 0.062 * n, 0.07, ((0.80, 0.60, 0.38), (0.90, 0.72, 0.48), (0.80, 0.60, 0.38))[n], 8 + n, 9.0))
    return join([frame(3040).tint(1.25), join(m)])


def splints():
    """해마다 한 벌씩 쌓인 부목 일곱 벌. 밑의 것은 누렇게 삭았고 맨 위는 막 깎아 희다. 낮은 받침에 얹혔고 z를 따라 길다."""
    dice = np.random.default_rng(77)
    m = [b.wooden([block(0.52, 0.05, 0.98, "Oak").move(0, 0.20, 0)] + [block(0.44, 0.17, 0.07, "Oak").move(0, 0.09, z) for z in (-0.36, 0.36)], 3050, 0.4)]
    y = 0.23
    for n in range(7):
        t = n / 6
        tint = np.array((0.95, 0.62, 0.28)) * (1 - t) ** 1.2 + np.array((2.35, 2.10, 1.68)) * t
        one = []
        for k in range(4):
            for h in range(2):
                one.append(block(0.075, 0.026, 0.86 - 0.03 * dice.random(), "Oak").move(-0.125 + 0.083 * k, 0.018 + 0.030 * h, dice.uniform(-0.02, 0.02)).tint(*(tint * dice.uniform(0.9, 1.08))))
        for z in (-0.26, 0.26):  # 묶은 끈
            one += [block(0.36, 0.012, 0.03, "Hewn").move(0, s, z).tint(*(LINEN if t > 0.5 else OLD)) for s in (0.0, 0.068)]
            one += [block(0.012, 0.075, 0.03, "Hewn").move(s, 0.034, z).tint(*(LINEN if t > 0.5 else OLD)) for s in (-0.175, 0.175)]
        m.append(join(one).spin(dice.uniform(-5, 5)).move(dice.uniform(-0.02, 0.02), y, dice.uniform(-0.03, 0.03)))
        y += 0.077
    return join(m)


def chair():
    """하나뿐인 의자. 앉는 자리에 깎다 만 부목과 칼이 놓였고 발치에 대팻밥이 흩어졌다."""
    dice = np.random.default_rng(12)
    w = 0.23
    m = [beam((s * w, 0, z * w), (s * w * 0.95, 0.46, z * w * 0.95), 0.06, 0.06, "Oak", (1, 0, 0), 1) for s in (-1, 1) for z in (-1, 1)]
    m += [beam((w, 0.46, z * w * 0.95), (w + 0.10, 1.08, z * w * 0.95), 0.055, 0.055, "Oak", (1, 0, 0), 1) for z in (-1, 1)]
    m += [beam((-w - 0.03, 0.47, z), (w + 0.03, 0.47, z), 0.125, 0.035, "Oak", detail=1).tint(1.2) for z in (-0.195, -0.065, 0.065, 0.195)]
    m += [beam((w + 0.035 + 0.1 * k, 0.68 + 0.17 * k, -w), (w + 0.035 + 0.05 * k, 0.68 + 0.17 * k, w), 0.03, 0.10, "Oak", detail=0) for k in range(3)]
    m += [beam((x0, 0.17, z0), (x1, 0.17, z1), 0.035, 0.04, "Oak", detail=0) for x0, z0, x1, z1 in ((-w, -w, w, -w), (-w, w, w, w), (0, -w, 0, w))]
    m = [b.wooden(m, 3060, 0.4)]
    m.append(block(0.075, 0.026, 0.62, "Oak").tint(2.2, 2.0, 1.55).spin(24).move(-0.03, 0.505, 0.02))
    m.append(block(0.022, 0.006, 0.17, "Iron").tint(2.4).spin(-38).move(0.12, 0.505, 0.08))
    m.append(block(0.034, 0.028, 0.12, "Dark").spin(-38).move(0.12 + 0.145 * math.sin(math.radians(-38)), 0.508, 0.08 + 0.145 * math.cos(math.radians(-38))))
    for _ in range(46):  # 대팻밥
        r, q, l = 0.62 * dice.random() ** 0.6, dice.uniform(0, 360), dice.uniform(0.05, 0.13)
        curl = v.quads([(l * math.cos(t) * 0.35, l * math.sin(t) * 0.35 + 0.02, z) for t in np.linspace(0, 4.4, 7) for z in (-0.014, 0.014)], [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(6)], "Oak", [(0.02 * i, 0.03 * j) for i in range(7) for j in range(2)]).tint(2.2, 1.95, 1.45)
        back = v.Mesh(curl.p[:, ::-1], -curl.n[:, ::-1], curl.u[:, ::-1], curl.m, curl.c[:, ::-1])
        m.append(join([curl, back]).spin(dice.uniform(-40, 40), "x").spin(dice.uniform(0, 360)).move(-0.25 + r * math.cos(q), 0.0, r * math.sin(q)))
    return join(m)


# --- 살림 ------------------------------------------------------------------------

def stove():
    """무쇠 난로. 아궁이의 창살 사이로 불이 보이고, 연통은 길 위를 건너 벽으로 나간다. x가 바깥이고 벽까지 6.1이다."""
    m = [turned([(0.22, 0.30), (0.26, 0.40), (0.42, 0.45), (0.74, 0.46), (0.98, 0.40), (1.08, 0.42), (1.12, 0.42), (1.14, 0.34), (1.14, 0.0)], "Iron", 28)]
    m += [beam((0.30 * math.cos(q), 0, 0.30 * math.sin(q)), (0.27 * math.cos(q), 0.30, 0.27 * math.sin(q)), 0.07, 0.07, "Iron", detail=0) for q in (0.8, 2.35, 3.95, 5.5)]
    # 아궁이: 길 쪽(바깥)을 본다
    m += [block(0.06, 0.05, 0.42, "Iron").move(0.455, y, 0) for y in (0.42, 0.76)] + [block(0.06, 0.39, 0.05, "Iron").move(0.455, 0.59, z) for z in (-0.2, 0.2)]
    m += [block(0.03, 0.30, 0.022, "Iron").move(0.475, 0.59, z) for z in np.linspace(-0.13, 0.13, 5)]
    m += [turned([(1.12, 0.095), (3.95, 0.095)], "Iron", 16), turned([(1.12, 0.13), (1.20, 0.13)], "Iron", 16), turned([(2.45, 0.115), (2.55, 0.115)], "Iron", 16)]
    m += [v.bar((0, 3.90, 0), (6.35, 4.15, 0), 0.19, "Iron"), block(0.26, 0.26, 0.26, "Iron").move(0, 3.92, 0), block(0.08, 0.5, 0.5, "Iron").move(6.08, 4.14, 0)]
    m += [v.bar((x, 4.0, 0), (x, 6.2, 0), 0.025, "Iron") for x in (2.0, 4.2)]  # 위의 들보에 맨 철사
    m += [turned([(1.14, 0.12), (1.17, 0.20), (1.28, 0.22), (1.40, 0.16), (1.43, 0.06), (1.47, 0.03), (1.49, 0.0)], "Brass", 20).move(-0.06, 0, 0.08)]  # 주전자
    m += [v.bar((0.10, 1.26, 0.18), (0.26, 1.40, 0.34), 0.05, "Brass")]
    m = [b.oiled(v.refine(join(m), 0.4), 3070, 0.55)]
    # 밑에 깐 돌판과 곁에 쌓은 장작
    wood = [stone(1.5, 0.12, 1.5, 60, 0.03, 0.12, 8).move(0.1, 0.02, 0)]
    dice = np.random.default_rng(5)
    for row, count in enumerate((5, 4, 3)):
        for k in range(count):
            z = -0.98 - 0.0 * row
            x = -0.36 + 0.17 * k + 0.085 * row
            wood.append(beam((x, 0.14 + 0.15 * row, z - 0.28), (x, 0.14 + 0.15 * row, z + 0.28), 0.15, 0.14, "Dark" if dice.random() < 0.4 else "Oak", (dice.uniform(-1, 1), 1, 0), 1).tint(dice.uniform(0.9, 1.5)))
    return join(m + [b.wooden(wood, 3075, 0.4)])


def locker():
    """세 칸 옷장. 가운데 문이 비죽이 열렸다. 문이 바깥(길)을 본다."""
    w, h, d = 1.08, 1.86, 0.33
    m = [block(2 * d, 0.07, 2 * w, "Oak").move(0, y, 0) for y in (0.10, h)] + [block(0.04, h - 0.1, 2 * w - 0.06, "Dark").move(-d + 0.03, h / 2 + 0.05, 0)]
    m += [block(2 * d, h - 0.08, 0.05, "Oak").move(0, h / 2 + 0.06, z) for z in (-w + 0.025, -0.36, 0.36, w - 0.025)]
    m += [block(0.08, 0.10, 0.08, "Oak").move(x, 0.05, z) for x in (-d + 0.05, d - 0.05) for z in (-w + 0.05, w - 0.05)]
    m.append(block(2 * d + 0.10, 0.06, 2 * w + 0.12, "Oak").move(0.02, h + 0.06, 0))
    for k in range(3):
        z = 0.72 * (k - 1)
        leaf = [block(0.032, h - 0.24, 0.205, "Dark" if i == 1 else "Oak").move(0, 0, 0.215 * (i - 1)).tint(0.9 + 0.12 * i) for i in range(3)]
        leaf += [block(0.03, 0.09, 0.60, "Oak").move(0.028, y, 0) for y in (-0.62, 0.62)]
        leaf += [block(0.014, 0.035, 0.30, "Iron").move(0.048, y, 0.16) for y in (-0.62, 0.62)] + [v.hoop(0.045, 0.014).spin(90).move(0.05, -0.02, -0.24)]
        leaf = join(leaf)
        if k == 1:
            leaf = leaf.move(0, 0, -0.32).spin(34).move(0, 0, 0.32)
        m.append(leaf.move(d + 0.01, h / 2 + 0.05, z))
    # 열린 칸에 걸린 작업복과, 위에 얹은 궤
    m = [b.wooden(m, 3080, 0.5)]
    def coat(u, w):
        t = (w + 0.62) / 1.24
        return (0.02 + 0.05 * math.sin(16 * u) * (1.15 - t), 0.98 + w * 0.96, u * (1.0 - 0.45 * t ** 6))
    m.append(ash(fabric(coat, np.linspace(-0.25, 0.25, 18), np.linspace(-0.62, 0.62, 16), (0.50, 0.40, 0.30), 0.02), 3085, 0.7))
    box = [block(0.42, 0.26, 0.62, "Oak"), block(0.45, 0.05, 0.65, "Dark").move(0, 0.14, 0)] + [block(0.46, 0.34, 0.05, "Iron").move(0, 0.01, z) for z in (-0.2, 0.2)]
    m.append(b.wooden([p.spin(9).move(-0.04, h + 0.23, -0.55) for p in box], 3086, 0.4))
    return join(m)


def shelf():
    """벽의 선반. 밥그릇이 여섯이고 넷은 재를 뒤집어쓴 채 엎어져 있다. 가운데가 원점이고 벽이 x 0이다."""
    m = [beam((-0.17, 0, -1.15), (-0.17, 0, 1.15), 0.36, 0.055, "Oak", detail=1)]
    for z in (-0.8, 0.8):
        m += [beam((0.02, -0.40, z), (-0.30, -0.03, z), 0.06, 0.06, "Oak", (0, 0, 1), 0), block(0.05, 0.5, 0.08, "Oak").move(0.0, -0.20, z)]
    m = [b.wooden(m, 3090, 0.4)]
    for k in range(6):
        bowl = turned([(0.0, 0.05), (0.02, 0.085), (0.07, 0.125), (0.12, 0.14), (0.115, 0.125), (0.05, 0.07), (0.035, 0.0)], "Brass", 20)
        clean = k in (2, 3)
        bowl = bowl if clean else ash(bowl.turn(np.diag([1, -1, 1]), (0, 0.12, 0)).tint(0.55), 3091 + k, 0.8)
        m.append(bowl.move(-0.18, 0.03, -0.90 + 0.36 * k))
    return join(m)


def window():
    """새벽빛이 드는 홍예창. 벽에서 도톰하게 나온 돌틀 속에 쇠살이 있다. 유리는 게임이 그린다. 창턱이 y 0이고 벽의 반지름에 있다."""
    half, straight = 0.62, 1.55
    m, z = [], 0.05
    for s in (-1, 1):
        y = 0.0
        while y < straight:
            h = g.dice.uniform(0.32, 0.5)
            h = straight - y if straight - y - h < 0.25 else h
            m.append(stone(0.30 + g.dice.uniform(0, 0.12), h - 0.012, 0.62, 70, 0.03, 0.12, 7).move(s * (half + 0.17), y + h / 2, z))
            y += h
    for k in range(7):
        q = math.pi * (k + 0.5) / 7
        m.append(stone(0.36, 0.44, 0.62, 70, 0.03, 0.12, 7).spin(math.degrees(q) - 90, "z").move((half + 0.20) * math.cos(q), straight + (half + 0.20) * math.sin(q), z))
    # 돌 사이로 뒤의 벽이 보이지 않게 채운 회
    m += [b.skinned(v.refine(block(0.26, straight, 0.42, "Rubble"), 0.4), "Rubble").move(s * (half + 0.16), straight / 2, 0) for s in (-1, 1)]
    m.append(stone(2 * half + 1.0, 0.22, 0.86, 80, 0.04, 0.14, 8).move(0, -0.11, 0.12))
    m = [b.finish(m, 3100)]
    top = lambda x: straight + math.sqrt(max(half * half - x * x, 0))
    bars = [v.bar((x, 0, 0.10), (x, top(x), 0.10), 0.035, "Iron") for x in (-0.31, 0.0, 0.31)]
    bars += [v.bar((-half, y, 0.10), (half, y, 0.10), 0.03, "Iron") for y in (0.5, 1.0, 1.5)]
    return hung(join(m + [b.oiled(join(bars), 3105, 0.5)]), 0, 0)


# --- 우리 ------------------------------------------------------------------------

def rod(p, q, w=0.05):
    return v.bar(p, q, w, "Iron")


def cage():
    """문을 두른 쇠살. 안쪽 낯과 지붕, 두 문이 오르내리는 홈기둥과 그 위의 도르래 들보다. 마루가 y 0이고 0도에 놓인다."""
    m, high = [], 2 * TALL + 0.35
    for a in np.linspace(-BARS + 1.0, BARS - 1.0, 13):
        m.append(rod(at(CAGE, a, ROOF), at(WALL + 0.1, a, ROOF), 0.04))
    for r in (CAGE, 18.0, 19.5):
        q = np.linspace(-BARS, BARS, 5)
        m += [rod(at(r, a, ROOF), at(r, c, ROOF), 0.06) for a, c in zip(q, q[1:])]
    iron = b.oiled(v.refine(join(m), 0.8), 3110, 0.45)
    m = []
    for s in (-1, 1):
        a = s * BARS
        for r in (CAGE, WALL - 0.12):
            m.append(beam(at(r, a, -0.1), at(r, a, high), 0.20, 0.22, "Oak", (1, 0, 0), 2))
        m.append(beam(at(CAGE - 0.3, a, high), at(WALL + 0.3, a, high), 0.24, 0.26, "Oak", detail=1))
        m.append(beam(at(CAGE - 0.05, a, ROOF), at(WALL + 0.3, a, ROOF), 0.14, 0.16, "Oak", detail=1))
        m.append(beam(at(CAGE, a, high - 0.9), at(CAGE + 0.9, a, high - 0.1), 0.12, 0.13, "Oak", (0, 0, 1), 1))
        m += [turned([(-0.05, 0.10), (-0.05, 0.20), (0.0, 0.16), (0.05, 0.20), (0.05, 0.10)], "Brass", 18).spin(90, "x").spin(a).move(*at(18.75, a, high - 0.30))]
        m += [block(0.05, 0.36, 0.04, "Iron").spin(a).move(*at(18.75 + d, a, high - 0.22)) for d in (-0.02, 0.02)]
    return join([iron, b.wooden(m, 3111, 0.8)])


def grate():
    """우리의 안쪽 낯. 마루가 y 0이고 0도에 놓인다. 종탑으로 나가는 방에서는 두 홈기둥을 타고 들려 있다."""
    m, q = [], np.linspace(-BARS + 0.4, BARS - 0.4, 5)
    m += [rod(at(CAGE, a, 0.02), at(CAGE, a, ROOF - 0.06)) for a in np.linspace(-BARS + 1.0, BARS - 1.0, 13)]
    m += [rod(at(CAGE, a, y), at(CAGE, c, y), 0.08) for y in (0.10, 1.35, 2.70, ROOF - 0.10) for a, c in zip(q, q[1:])]
    return b.oiled(v.refine(join(m), 0.8), 3115, 0.45)


def gate():
    """옆에서 드는 쇠살문. 반지름을 따라 서고 밑이 y 0이다."""
    r0, r1 = CAGE + 0.14, WALL - 0.26
    m = [rod((x, 0.0, 0), (x, TALL - 0.06, 0), 0.055) for x in np.linspace(r0 + 0.14, r1 - 0.14, 14)]
    m += [turned([(-0.10, 0.0), (0.02, 0.045), (0.05, 0.03)], "Iron", 6).move(x, 0.05, 0) for x in np.linspace(r0 + 0.14, r1 - 0.14, 14)]
    m += [block(r1 - r0, 0.12, 0.09, "Iron").move((r0 + r1) / 2, y, 0) for y in (0.30, 1.75, TALL - 0.10)]
    m += [block(0.09, TALL - 0.05, 0.10, "Iron").move(x, TALL / 2, 0) for x in (r0, r1)]
    m += [v.hoop(0.11, 0.04).move(18.75, TALL + 0.08, 0)]
    return b.oiled(v.refine(join(m), 0.7), 3120, 0.45)


def post():
    """발판 곁에서 사슬을 넘기는 기둥. 밑이 원점이다."""
    m = [beam((0, -0.1, 0), (0, 7.0, 0), 0.20, 0.22, "Oak", (1, 0, 0), 2), beam((0.05, 6.55, 0), (1.0, 6.55, 0), 0.14, 0.16, "Oak", detail=1), beam((0.95, 5.7, 0), (0.08, 6.5, 0), 0.12, 0.12, "Oak", detail=1)]
    m += [block(0.30, 0.34, 0.34, "Iron").move(0, 0.16, 0), beam((-0.45, 6.9, 0), (0.12, 6.9, 0), 0.16, 0.18, "Oak", detail=1)]
    m += [turned([(-0.05, 0.10), (-0.05, 0.20), (0.0, 0.16), (0.05, 0.20), (0.05, 0.10)], "Brass", 18).spin(90, "x").move(-0.32, 6.65, 0)]
    m += [block(0.05, 0.34, 0.03, "Iron").move(-0.32, 6.72, z) for z in (-0.07, 0.07)]
    return b.wooden(m, 3130, 0.7)


def pad():
    """눌리는 발판. 윗면이 y 0.06이다."""
    m = [turned([(-0.12, 1.02), (0.02, 1.02), (0.05, 0.98), (0.055, 0.86), (0.04, 0.84), (0.04, 0.0)], "Brass", 40).tint(0.72)]
    m += [block(1.60 if k == 1 else 1.30, 0.035, 0.40, "Oak").move(0, 0.045, 0.42 * (k - 1)).tint(1.3) for k in range(3)]
    m += [turned([(0.05, 0.13), (0.085, 0.10), (0.09, 0.0)], "Brass", 18)] + [turned([(0.05, 0.035), (0.08, 0.02), (0.08, 0.0)], "Iron", 8).move(0.92 * math.cos(q), 0.0, 0.92 * math.sin(q)) for q in np.arange(0, math.tau, math.tau / 8)]
    return b.oiled(v.refine(join(m), 0.4), 3150, 0.25)


def rim():
    """발판이 잠기는 쇠테. 사슬이 드는 홈이 기둥 쪽(바깥)에 났다."""
    m = [turned([(-0.02, 1.30), (0.05, 1.28), (0.06, 1.20), (0.05, 1.08), (-0.05, 1.06)], "Iron", 44)]
    m += [block(0.62, 0.05, 0.10, "Iron").move(1.52, 0.02, z) for z in (-0.11, 0.11)]
    m += [turned([(0.05, 0.05), (0.085, 0.04), (0.09, 0.0)], "Iron", 8).move(1.19 * math.cos(q), 0, 1.19 * math.sin(q)) for q in np.arange(0.2, math.tau, math.tau / 10)]
    return b.oiled(v.refine(join(m), 0.5), 3160, 0.4)


# --- 놋쇠의 쟁반과 종줄 ----------------------------------------------------------

def tray():
    """쇳물을 붓던 거푸집 쟁반. 윗면이 y 0이다. 모래에 종추의 자국이 남았고 밑에는 치켜들 손잡이가 달렸다."""
    p = PLATE
    m = [block(2 * p - 0.10, 0.10, 2 * p - 0.10, "Iron").move(0, -0.09, 0)]
    m += [block(2 * p, 0.17, 0.09, "Brass").move(0, -0.07, s * (p - 0.045)).tint(0.85) for s in (-1, 1)] + [block(0.09, 0.17, 2 * p, "Brass").move(s * (p - 0.045), -0.07, 0).tint(0.85) for s in (-1, 1)]
    m += [block(0.16, 0.21, 0.16, "Brass").move(s * (p - 0.05), -0.07, z * (p - 0.05)).tint(0.7) for s in (-1, 1) for z in (-1, 1)]
    # 모래 바닥과 종추의 자국
    sand = v.refine(block(2 * p - 0.18, 0.03, 2 * p - 0.18, "Rubble"), 0.10).tint(0.95, 0.72, 0.48)
    q = np.hypot(sand.p[..., 0] + 0.22, sand.p[..., 2])
    print_ = np.minimum(q - 0.34, np.maximum(np.abs(sand.p[..., 2]) - 0.10, np.maximum(-0.1 - sand.p[..., 0], sand.p[..., 0] - 0.72)))
    top = sand.p[..., 1] > 0
    sand.p[..., 1] -= np.where(top, b.ease(0.04, -0.06, print_) * 0.045, 0)
    g.blend(sand, b.ease(0.05, -0.05, print_) * 0.75, (0.30, 0.22, 0.16))
    m.append(sand.move(0, -0.022, 0))
    m += [v.hoop(0.16, 0.045).move(s * (p + 0.10), -0.09, 0).spin(0) for s in (-1, 1)]
    m += [beam((-p + 0.1, -0.17, z), (p - 0.1, -0.17, z), 0.10, 0.08, "Iron", detail=0) for z in (-0.6, 0.6)]
    # 두 손으로 쥐는 손잡이 둘
    for x in (-0.32, 0.32):
        m += [v.bar((x, -0.70, -0.24), (x, -0.70, 0.24), 0.05, "Oak"), *[v.bar((x, -0.72, z), (x, -0.14, z), 0.04, "Iron") for z in (-0.22, 0.22)]]
        m.append(v.bar((x, -0.66, 0), (x * 2.6, -0.16, 0), 0.035, "Iron"))
    return b.oiled(v.refine(join(m), 0.4), 3170, 0.2)


def ropes():
    """문의 두 옆에서 위의 종으로 올라가는 종줄 여섯. 손이 닿는 데에 털실을 감았다. 마루가 y 0이다."""
    m = []
    for s in (-1, 1):
        for k in range(3):
            r, a = 20.35 - 0.05 * k, s * (6.0 + 1.15 * k)
            low_ = 0.75 + 0.16 * k
            pts = [at(r + 0.02 * math.sin(1.7 * y + k), a + 0.05 * math.sin(1.1 * y + 2 * k), y) for y in np.linspace(low_, 15.8, 22)]
            m += [v.bar(p, q, 0.048, "Hewn").tint(1.25, 1.02, 0.70) for p, q in zip(pts, pts[1:])]
            grip = turned([(0.0, 0.03), (0.05, 0.055), (0.55, 0.060), (0.62, 0.03)], "Hewn", 10)
            m += [grip.tint(*((0.62, 0.22, 0.15) if n % 2 else (1.05, 0.92, 0.72))).move(*at(r, a, low_ + 0.55 + 0.62 * n)) for n in range(2)]
            m.append(turned([(-0.10, 0.02), (-0.06, 0.055), (0.02, 0.055), (0.06, 0.03)], "Hewn", 8).tint(1.0, 0.8, 0.55).move(*at(r, a, low_)))
    return ash(join(m), 3180, 0.35)


MODELS = {
    "LodUpper": upper,
    "LodLadder": fallen,
    "LodFoot": foot,
    "LodBedUsed": bright(used),
    "LodBedMade": bright(made),
    "LodSplints": bright(splints),
    "LodChair": bright(chair),
    "LodStove": stove,
    "LodLocker": locker,
    "LodShelf": shelf,
    "LodWindow": window,
    "LodCage": cage,
    "LodGrate": grate,
    "LodGate": gate,
    "LodPost": post,
    "LodPad": pad,
    "LodRim": rim,
    "LodTray": tray,
    "LodRopes": bright(ropes),
}

if __name__ == "__main__":
    b.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
