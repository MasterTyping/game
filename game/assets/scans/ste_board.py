"""첨탑의 방0 "긴 밥상"에만 있는 것. 일꾼 수백이 먹던 밥집이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/ste_board.py -- game/assets/scans/ste_board.glb [이름,이름]

- 연장은 `steeple.py`의 것이고 그림은 `steeple.glb`의 것을 함께 쓴다.
- 상판(`SteTop*`)은 굽이의 한 조각이라 사다리꼴이다. +x가 가는 쪽이고 +z가 굽이의 바깥이다. 윗면의 가운데가 원점이고 널은 가는 쪽으로 길다. 도는 쪽이 반대인 굽이에서는 반 바퀴 돌려 놓는다.
- 벽에 붙는 것은 벽이 z 0이고 방 안쪽이 +z다. 화덕과 지붕틀의 y는 방의 y다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import gutter as g  # noqa: E402
import keep as k  # noqa: E402
import steeple  # noqa: E402
import village as v  # noqa: E402
from gutter import stone  # noqa: E402
from village import beam, block, ease, join  # noqa: E402

MID, SIDE, WIDE, PART = 22.0, 4.3, 5.2, 2.0  # `sim::steeple::board`의 값
WALL, DEEP = 21.5, -6.0
BAY = 10.9  # 지붕틀 사이
EAVE, RIDGE = 12.2, 20.4  # 지붕 널의 밑면이 벽과 마루에서 지나는 높이
OVEN = 8.0


def aged(m, seed, moss=0.04, dark=0.2, size=0.5):
    return g.aged(v.refine(m, size), seed, moss=moss, far=0.4, rays=10, dark=dark, streak=0.2)


# --- 상 ----------------------------------------------------------------------------

def top(side, kind):
    """상판 한 장(2 m). 긴 널 여덟을 이어 양옆에 닳은 테를 둘렀다. 널마다 빛깔이 다르고, 그릇 자국과 칼자국과 촛농이 저마다 다른 데에 있다."""
    seed = 9600 + kind * 7 + (side > 0) * 40
    r = MID + side * SIDE
    long = lambda z: 2 * math.tan(PART / MID / 2) * (r + z)
    cut = np.linspace(-WIDE / 2 + 0.20, WIDE / 2 - 0.20, 9) + np.pad(g.dice.uniform(-0.05, 0.05, 7), 1)
    m = []
    for a, c in zip(cut, cut[1:]):
        tone = g.dice.uniform(0.66, 1.0) * np.array((1.0, g.dice.uniform(0.88, 0.96), g.dice.uniform(0.72, 0.86)))
        drop = g.dice.uniform(0, 0.014)
        m.append(beam((-0.5, -0.06 - drop, (a + c) / 2), (0.5, -0.06 - drop, (a + c) / 2), c - a - 0.012, 0.11, "Oak", (0, 1, 0), 1).tint(*tone))
    for s in (-1, 1):  # 손과 팔꿈치에 닳아 둥근 테
        m.append(beam((-0.5, -0.085, s * (WIDE / 2 - 0.10)), (0.5, -0.085, s * (WIDE / 2 - 0.10)), 0.21, 0.20, "Oak", (0, 1, 0), 2).tint(0.86, 0.72, 0.56))
    m = v.refine(join(m), 0.24)
    q = m.p * np.array((2.0, 1, 1))
    worn = np.exp(-((np.abs(q[..., 2]) - 1.9) / 0.5) ** 2) * (m.n[..., 1] > 0.5)  # 그릇을 밀고 당긴 두 가장자리가 허옇게 닳았다
    g.blend(m, ease(-0.5, 0.8, g.solid_noise(q, 0.9, seed)) * 0.55 * (1 - 0.7 * worn), (0.62, 0.56, 0.50))
    g.blend(m, ease(0.25, 0.7, g.solid_noise(q, 1.7, seed + 1)) * 0.7, (0.50, 0.42, 0.36))  # 엎지른 국
    m.p[..., 1] += 0.010 * g.solid_noise(q, 2.2, seed + 2) * (m.p[..., 1] > -0.03)
    for x in (-0.27, 0.27):  # 밑에 덧댄 띳장
        m = join([m, block(0.10, 0.10, WIDE - 0.5, "Dark").move(x, -0.17, 0)])
    m.p[..., 0] *= long(m.p[..., 2])
    extra = []
    for _ in range(5):  # 그릇이 놓였던 둥근 자국
        x, z, w = g.dice.uniform(-0.7, 0.7), g.dice.choice((-1, 1)) * g.dice.uniform(1.0, 2.2), g.dice.uniform(0.11, 0.19)
        q = np.linspace(0, g.dice.uniform(4.2, 6.28), 15)
        p = np.concatenate([np.stack([x + (w + d) * np.cos(q), q * 0 + 0.012, z + (w + d) * np.sin(q)], 1) for d in (0.0, 0.024)])
        extra.append(v.quads(p, [(i, i + 1, 16 + i, 15 + i) for i in range(14)], "Dark", p[:, [0, 2]]))
        extra[-1].n[...] = (0, 1, 0)
    for _ in range(9):  # 칼자국
        w = g.dice.uniform(0.07, 0.24)
        extra.append(block(w, 0.004, 0.007, "Dark").spin(g.dice.uniform(-50, 50)).move(g.dice.uniform(-0.75, 0.75), 0.011, g.dice.choice((-1, 1)) * g.dice.uniform(1.1, 2.3)).tint(0.5))
    if kind != 1:  # 촛농이 굳은 몽당초
        x, z = g.dice.uniform(-0.6, 0.6), g.dice.choice((-1, 1)) * g.dice.uniform(2.0, 2.3)
        extra.append(b.turned([(0.0, 0.0), (0.008, 0.075), (0.02, 0.05), (0.03, 0.03), (0.11, 0.026), (0.115, 0.0)], "Plaster", 10).move(x, 0.0, z).tint(0.80, 0.70, 0.52))
    nails = [block(0.035, 0.010, 0.035, "Iron").move(x * long(z), 0.008, z) for x in (-0.27, 0.27) for z in (cut[1:-1:2] + 0.12)]
    return join([m, *extra, *nails])


def leg():
    """상의 가장자리를 받치는 다리 하나. 윗면의 가장자리가 원점이고 밖이 +z다. 돌 굽에 서고 팔꿈치 까치발이 도리를 받친다."""
    m = [beam((0, DEEP + 0.3, 0.27), (0, 0.06, 0.27), 0.30, 0.30, "Oak", (0, 0, 1), 2), stone(0.72, 0.44, 0.72, 80, 0.05, 0.14, 6).move(0, DEEP + 0.18, 0.27)]
    m += [beam((s * 0.95, -0.74, 0.27), (s * 0.06, -1.75, 0.27), 0.16, 0.16, "Oak", (0, 0, 1), 1) for s in (-1, 1)]
    m += [block(0.35, 0.07, 0.35, "Iron").move(0, y, 0.27) for y in (-0.42, -2.1)]
    return aged(join(m), 9700, 0.10)


def latch():
    """널을 무는 쇠걸쇠. 도리에 박힌 축이 원점이고 혀가 -z로 나와 널의 밑을 받친다."""
    m = [block(0.07, 0.09, 0.62, "Iron").move(0, 0, -0.20), block(0.09, 0.16, 0.12, "Iron").move(0, 0.03, -0.50)]
    m += [block(0.20, 0.30, 0.05, "Iron").move(0, -0.02, 0.05), g.rod((-0.13, 0, 0), (0.13, 0, 0), 0.05)]
    return b.oiled(join(m), 9710, 0.5)


def sack():
    """맞줄의 추. 목을 동여맨 모래 자루다. 묶은 데가 원점이다."""
    m = b.turned([(-1.02, 0.0), (-1.0, 0.18), (-0.86, 0.31), (-0.62, 0.34), (-0.36, 0.25), (-0.16, 0.10), (-0.08, 0.075), (0.0, 0.11), (0.05, 0.09), (0.05, 0.0)], "Canvas", 16)
    q = np.arctan2(m.p[..., 2], m.p[..., 0])
    swell = 1 + 0.07 * np.sin(q * 5 + m.p[..., 1] * 3) + 0.10 * np.sin(q * 2 + 1)
    m.p[..., 0] *= swell
    m.p[..., 2] *= swell * 0.9
    g.blend(m, ease(-0.3, 0.7, g.solid_noise(m.p, 2.0, 9720)), (0.60, 0.50, 0.40))
    m = m.tint(0.78, 0.66, 0.48)
    return b.oiled(join([m, *[v.hoop(0.085, 0.035).spin(90, "x").move(0, y, 0) for y in (-0.07,)]]), 9721, 0.35)


def crumbs(kind):
    """상의 가장자리에 남은 살림. 0 포갠 나무 그릇과 숟가락, 1 물병과 엎어진 잔, 2 접어 둔 앞치마와 빵 도마."""
    bowl = lambda r: b.turned([(0.0, 0.0), (0.0, 0.55 * r), (0.10 * r, 0.62 * r), (0.55 * r, r), (0.52 * r, 0.90 * r), (0.14 * r, 0.50 * r), (0.12 * r, 0.0)], "Oak", 18)
    spoon = lambda: join([beam((0, 0.02, 0), (0.30, 0.03, 0), 0.03, 0.02, "Oak"), b.turned([(0, 0), (0.0, 0.03), (0.018, 0.045), (0.018, 0)], "Oak", 8).move(0.33, 0.01, 0)])
    if kind == 0:
        m = [bowl(0.17).move(0, 0.055 * n, 0).spin(n * 50).tint(*(np.array((1.0, 0.80, 0.58)) * g.dice.uniform(0.7, 1))) for n in range(5)]
        m += [bowl(0.17).spin(180, "x").move(0.46, 0.095, 0.16).tint(0.82, 0.62, 0.44)]
        m += [spoon().spin(a).move(x, 0, z) for a, x, z in ((20, -0.5, 0.2), (-35, -0.42, -0.12), (100, 0.25, -0.2))]
    elif kind == 1:
        m = [b.turned([(0.0, 0.0), (0.0, 0.11), (0.10, 0.165), (0.24, 0.155), (0.34, 0.075), (0.42, 0.07), (0.45, 0.095), (0.43, 0.06), (0.30, 0.0)], "Plaster", 20).tint(0.66, 0.50, 0.36)]
        m += [v.hoop(0.085, 0.03).spin(90).move(0.16, 0.28, 0)]
        m += [b.turned([(0.0, 0.0), (0.0, 0.055), (0.14, 0.066), (0.14, 0.056), (0.02, 0.0)], "Oak", 14).spin(*q).move(*at).tint(0.9, 0.70, 0.50) for q, at in (((90, "x"), (0.45, 0.07, 0.10)), ((0, "x"), (-0.35, 0, 0.14)), ((0, "x"), (-0.22, 0, -0.16)))]
    else:
        m = [block(0.56, 0.035, 0.30, "Oak").move(0, 0.02, 0).tint(0.9, 0.72, 0.52), b.turned([(0.0, 0.0), (0.0, 0.10), (0.06, 0.13), (0.11, 0.08), (0.12, 0.0)], "Oak", 14).move(0.06, 0.04, 0).tint(0.95, 0.66, 0.36)]
        m += [block(0.26, 0.012, 0.025, "Iron").move(-0.12, 0.05, 0.10)]
        m += [v.refine(block(0.50 - 0.02 * n, 0.03, 0.34 - 0.02 * n, "Canvas"), 0.15).spin(n * 2.5).move(0.66, 0.02 + 0.03 * n, 0.05).tint(0.72, 0.66, 0.54) for n in range(3)]
    return g.aged(v.refine(join(m), 0.2), 9730 + kind, moss=0, far=0.3, rays=12, dark=0.3, streak=0)


def serve():
    """두 그릇이 놓인 낮은 상. 김 나는 국 두 그릇과 숟가락, 깨끗한 보."""
    m = [beam((-0.95, 0.72, z), (0.95, 0.72, z), 0.30, 0.07, "Oak", (0, 1, 0), 1).tint(g.dice.uniform(0.8, 1), 0.82, 0.64) for z in (-0.32, 0.0, 0.32)]
    m += [beam((x, 0, z), (x * 0.92, 0.70, z * 0.9), 0.10, 0.10, "Oak", (0, 0, 1)) for x in (-0.82, 0.82) for z in (-0.36, 0.36)]
    m += [beam((-0.8, 0.22, z), (0.8, 0.22, z), 0.06, 0.08, "Oak") for z in (-0.36, 0.36)]
    m = [aged(join(m), 9740, 0)]
    cloth = v.refine(block(1.15, 0.014, 1.12, "Canvas"), 0.10)
    over = np.maximum(np.abs(cloth.p[..., 2]) - 0.50, 0)
    cloth.p[..., 2] -= np.sign(cloth.p[..., 2]) * over * 0.95
    cloth.p[..., 1] += 0.764 - over * 3.2 - 0.05 * over * np.sin(cloth.p[..., 0] * 17)
    m.append(cloth.tint(0.95, 0.92, 0.84))
    for x in (-0.28, 0.28):
        m.append(b.turned([(0.0, 0.0), (0.0, 0.09), (0.03, 0.10), (0.13, 0.19), (0.125, 0.172), (0.095, 0.155), (0.095, 0.0)], "Oak", 22).move(x, 0.772, 0).tint(1.0, 0.72, 0.46))
        m.append(b.turned([(0.0, 0.158), (0.004, 0.0)], "Canvas", 18).move(x, 0.870, 0).tint(1.0, 0.72, 0.36))
        m.append(beam((x + 0.02, 0.79, 0.24), (x + 0.10, 0.79, 0.46), 0.028, 0.02, "Oak"))
    return join(m)


# --- 화덕 --------------------------------------------------------------------------

MOUTHS, HALF, SPRING, SILL = 9, 0.95, 1.0, -0.15


def oven(dead):
    """벽가의 둥근 화덕. 사방에 아궁이가 나고 그 앞에 그릇을 얹던 돌 선반이 둘렀다. 위는 회칠한 두건이 좁아져 굴뚝이 된다. `dead`는 굴뚝이 무너지고 식은 것이다."""
    seed = 9800 + 40 * dead
    path = k.curved(OVEN, 180, False)
    total = g.run(path)[-1]
    step = total / MOUTHS
    spots = [(n + 0.5) * step for n in range(MOUTHS)]
    arch = lambda y: HALF if y < SILL + SPRING else math.sqrt(max(HALF ** 2 - (y - SILL - SPRING) ** 2, 0))
    high = SILL + SPRING + HALF
    holes = [(s, lambda y: arch(y) + 0.30, SILL, high + 0.3) for s in spots]
    m = k.ashlar(path, DEEP, 2.5, seed, 0.06 + 0.10 * dead, holes, (0.60, 0.95), (1.1, 2.2))
    m[0] = k.backing(path, DEEP, 2.6, [(s, arch, SILL, high) for s in spots])
    for s in spots:
        m.append(g.framed(path, s, SILL, HALF, SPRING, 26))
        a = math.radians(-180 + 360 * s / total)
        out_, right = np.array((math.cos(a), 0, math.sin(a))), np.array((-math.sin(a), 0, math.cos(a)))
        face = np.stack([right, (0, 1, 0), out_], 1)
        # 아궁이의 속. 그을어 검고 밑에 재가 쌓였다.
        cave = [k.dark(2 * HALF + 0.9, 0.3, 2.4, 0, SILL - 0.16, -1.4, 0.5), k.dark(2 * HALF + 0.9, 0.3, 2.4, 0, high + 0.35, -1.4, 0.2), k.dark(2 * HALF + 0.9, high - SILL + 0.9, 0.3, 0, (high + SILL) / 2, -2.6, 0.25)]
        cave += [k.dark(0.3, high - SILL + 0.9, 2.4, d * (HALF + 0.3), (high + SILL) / 2, -1.4, 0.3) for d in (-1, 1)]
        if not dead:
            cave += [beam((-0.6, SILL + 0.10 + 0.13 * (n % 2), -0.5 - 0.22 * n), (0.6, SILL + 0.16, -0.7 - 0.16 * n), 0.17, 0.17, "Dark").tint(0.45) for n in range(4)]
        m += [q.turn(face, out_ * OVEN) for q in cave]
    # 그릇을 얹던 돌 선반과 그것을 받친 까치돌.
    wide = 1.2 if not dead else 1.3
    for n in range(int(total / wide)):
        if dead and g.dice.random() < 0.28:
            continue
        a = math.tau * (n + 0.5) / int(total / wide)
        at = np.array((math.cos(a), 0, math.sin(a)))
        m.append(g.set_(stone(wide * 1.10, 0.28, 1.5, 30, 0.04, 0.10, 5), at * (OVEN + 0.42) + (0, SILL - 0.16, 0), np.cross((0, 1, 0), at)))
        if n % 3 == 0:
            m.append(g.set_(stone(0.42, 0.75, 0.9, 40, 0.05, 0.12, 4), at * (OVEN + 0.30) + (0, SILL - 0.66, 0), np.cross((0, 1, 0), at)))
    # 두건: 회칠이 군데군데 떨어져 막돌이 드러났고, 쇠띠로 죄었다.
    shape = lambda t: (2.55 + 6.4 * t, 3.0 + 5.2 * (1 - t) ** 1.7)
    q, t = np.meshgrid(np.linspace(-180, 180, 73), np.linspace(0, 1, 20), indexing="ij")
    y, r = shape(t)
    rough = np.stack([np.cos(np.radians(q)) * r, y, np.sin(np.radians(q)) * r], -1)
    lump = 0.10 * g.solid_noise(rough, 0.6, seed + 3) + 0.04 * g.solid_noise(rough, 2.0, seed + 4)
    edge = lambda q: 0.30 + 0.20 * np.sin(np.radians(q * 2 + 40)) + 0.10 * np.sin(np.radians(q * 7)) + 0.05 * np.sin(np.radians(q * 17))
    left = np.ones_like(t) if not dead else edge(q) - t
    keep_ = ease(0.45, -0.25, g.solid_noise(rough, 0.34, seed + 5) + 0.35 * g.solid_noise(rough, 1.3, seed + 6) + (0.25 if dead else 0.0)) - 0.5
    for slot, off, show in (("Rubble", 0.0, left), ("Plaster", 0.09, np.minimum(left - 0.02, keep_))):
        p = rough * np.stack([1 + (lump + off) / r, np.ones_like(r), 1 + (lump + off) / r], -1)
        n_ = p.shape[1]
        on = np.maximum.reduce([show[:-1, :-1], show[1:, :-1], show[:-1, 1:], show[1:, 1:]]) > 0
        i, j = np.nonzero(on)
        uv = np.stack([np.radians(q) * 5.0 / 2.4, -y / 2.4], -1).reshape(-1, 2)
        s = v.smooth(v.quads(p.reshape(-1, 3), [(a * n_ + c, a * n_ + c + 1, (a + 1) * n_ + c + 1, (a + 1) * n_ + c) for a, c in zip(i, j)], slot, uv), 70)
        if (s.n[:, 0] * s.p[:, 0] * (1, 0, 1)).sum() < 0:
            s = v.Mesh(s.p[:, ::-1], -s.n[:, ::-1], s.u[:, ::-1], s.m, s.c[:, ::-1])
        if slot == "Plaster":
            s = s.tint(0.92, 0.84, 0.70)
        up = (s.p[..., 1] - 2.5) / 3.2
        run = g.solid_noise(s.p * (1, 0.10, 1), 1.1, seed + 8)
        g.blend(s, ease(-0.2, 0.7, run + 0.5 - up) * (0.35 if dead else 0.8), (0.26, 0.21, 0.17))  # 아궁이 위로 오른 그을음
        g.blend(s, ease(0.0, 0.8, g.solid_noise(s.p * (1, 0.06, 1), 1.9, seed + 9)) * 0.7, (0.52, 0.52, 0.42))
        m.append(s)
    for h in (0.0, 0.34, 0.68) if not dead else (0.0,):
        y, r = shape(h)
        ring = v.hoop(r + 0.17, 0.13).spin(90, "x").move(0, y + 0.08, 0)
        m.append(ring.tint(0.7))
    if not dead:  # 지붕까지 선 굴뚝
        flue = k.curved(2.95, 180, False)
        m += k.ashlar(flue, 8.7, 21.0, seed + 11, 0.05, (), (0.60, 0.95), (0.9, 1.8))
    else:  # 부러진 테에 남은 돌
        for n in range(64):
            a = math.tau * g.dice.random()
            y, r = shape(np.clip(edge(math.degrees(a) if a < math.pi else math.degrees(a) - 360), 0, 1))
            d = g.dice.uniform(0.35, 0.8)
            m.append(stone(d, d * 0.6, d * 0.8, 24, 0.05, 0.12, 3, "Rubble").spin(g.dice.uniform(0, 360)).move(math.cos(a) * r, y + 0.05, math.sin(a) * r))
        for n in range(90):  # 안으로 쏟아진 더미
            a, r = math.tau * g.dice.random(), 7.0 * math.sqrt(g.dice.random())
            d = g.dice.uniform(0.4, 1.1)
            m.append(stone(d, d * 0.55, d * 0.8, 24, 0.05, 0.14, 3, "Rubble").spin(g.dice.uniform(0, 360)).spin(g.dice.uniform(-30, 30), "x").move(math.cos(a) * r, 2.2 + 1.5 * (1 - r / 7) + g.dice.uniform(-0.3, 0.3), math.sin(a) * r))
    m = k.weathered(m, seed + 20, DEEP)
    heat = np.hypot(m.p[..., 0], m.p[..., 2])
    near = np.min([np.hypot((np.arctan2(m.p[..., 2], m.p[..., 0]) - math.radians(-180 + 360 * s / total) + math.pi) % math.tau - math.pi, 0) for s in spots], 0) * OVEN
    g.blend(m, ease(1.9, 0.5, near) * ease(high + 2.2, high - 0.2, m.p[..., 1]) * (m.p[..., 1] > SILL + 0.5) * (heat > 6) * 0.75, (0.30, 0.25, 0.21))
    g.blend(m, np.full(m.p.shape[:2], 0.5), (1.0, 0.90, 0.78))
    if dead:
        g.blend(m, ease(0.3, 0.9, m.n[..., 1] + 0.5 * g.solid_noise(m.p, 0.7, seed + 30)) * 0.6, (0.62, 0.74, 0.42))
    m.c = np.clip(m.c, 0, 1)
    return m


# --- 지붕과 벽가 -------------------------------------------------------------------

def slope(z):
    """벽에서 `z`만큼(가운데가 0) 떨어진 데의 지붕 널 밑면."""
    return RIDGE - (RIDGE - EAVE) * abs(z) / WALL


def bent(points, w, h):
    return [beam(p, q, w, h, "Dark", (1, 0, 0), 1) for p, q in zip(points, points[1:])]


def truss():
    """지붕틀 하나. 벽에서 굽은 까치발이 들보를 받고, 들보 위에 왕대공과 굽은 팔이 섰다. 방을 가로질러 선다(z)."""
    m = [beam((0, 10.55, s * WALL), (0, 10.75, 0), 0.52, 0.62, "Dark", detail=2) for s in (-1, 1)]
    m += [block(0.60, 0.66, 1.9, "Oak").move(0, 10.75, 0), *[block(0.66, 0.72, 0.09, "Iron").move(0, 10.72, z) for z in (-0.7, 0.7)]]
    for s in (-1, 1):
        m.append(beam((0, 3.2, s * (WALL - 0.45)), (0, 10.4, s * (WALL - 0.35)), 0.46, 0.42, "Dark", (1, 0, 0), 2))
        m.append(stone(0.80, 0.55, 0.85, 90, 0.05, 0.14, 6).move(0, 3.0, s * (WALL - 0.40)))
        arc = [(0, 4.4 + 5.9 * math.sin(a), s * (WALL - 0.6 - 7.2 * (1 - math.cos(a)))) for a in np.linspace(0.05, math.pi / 2 * 0.96, 7)]
        m += bent(arc, 0.40, 0.46)
        m.append(beam((0, slope(WALL) - 0.25, s * (WALL + 0.3)), (0, slope(0) - 0.25, 0), 0.40, 0.46, "Dark", (1, 0, 0), 2))
        m.append(beam((0, 10.9, s * 9.5), (0, slope(9.5) - 0.4, s * 9.5), 0.34, 0.34, "Dark", (1, 0, 0), 1))
        arc = [(0, 11.1 + 4.4 * math.sin(a), s * (0.3 + 5.4 * (1 - math.cos(a)))) for a in np.linspace(0.0, math.pi / 2 * 0.9, 6)]
        m += bent(arc, 0.28, 0.32)
        m += [block(0.58, 0.08, 0.60, "Iron").move(0, y, s * (WALL - 0.4)) for y in (4.6, 9.6)]
    m.append(beam((0, 10.9, 0), (0, slope(0) - 0.3, 0), 0.42, 0.42, "Dark", (1, 0, 0), 2))
    return g.aged(join(m), 9900, moss=0.03, far=0.8, rays=8, dark=0.3, streak=0.4)


def roof(holed):
    """지붕 한 칸의 한쪽 물매. 서까래와 도리 위에 널을 깔았다. 널이 빠진 데로 하늘이 보인다. 원점은 마루 밑의 바닥이고 물매는 +z로 내려간다."""
    seed = 9920 + holed
    tilt = math.degrees(math.atan2(RIDGE - EAVE, WALL))
    long = (WALL + 1.0) / math.cos(math.radians(tilt))
    m = [beam((x, -0.10, 0), (x, -0.10, long), 0.15, 0.19, "Dark", detail=0).tint(0.8) for x in np.arange(-BAY / 2 + 0.45, BAY / 2, 0.9)]
    m += [beam((-BAY / 2 - 0.1, -0.32, s), (BAY / 2 + 0.1, -0.32, s), 0.30, 0.28, "Dark", detail=1) for s in (0.3, long * 0.27, long * 0.52, long * 0.76)]
    for s in np.arange(0.02, long, 0.34):
        x = -BAY / 2 - g.dice.uniform(0, 2)
        while x < BAY / 2:
            w = g.dice.uniform(2.2, 4.4)
            a, c = max(x, -BAY / 2), min(x + w, BAY / 2)
            x += w
            gone = g.solid_noise(np.array((((a + c) / 2 * 0.9, seed, s),)), 0.23, seed)[0] + (0.9 * math.exp(-(((a + c) / 2) ** 2 / 7 + (s - long * 0.55) ** 2 / 9)) if holed else 0)
            if c - a < 0.3 or gone > 0.42 or g.dice.random() < 0.02:
                continue
            m.append(block(c - a - 0.02, 0.035, 0.36, "Oak").spin(g.dice.normal(0, 0.25), "y").move((a + c) / 2, 0.02 + g.dice.uniform(0, 0.02), s + 0.17).tint(*(g.dice.uniform(0.45, 0.8) * np.array((1, 0.9, 0.78)))))
    m = join(m).spin(tilt, "x").move(0, RIDGE, 0)
    return m


def clere():
    """처마 밑에 길게 트인 창 한 칸(높이 9 ~ 12.2). 문설주 사이로 새벽이 든다. 덧문 하나는 돌쩌귀 하나에 매달렸다."""
    m = [beam((-BAY / 2 - 0.05, 9.12, -0.05), (BAY / 2 + 0.05, 9.12, -0.05), 0.55, 0.30, "Oak", (0, 1, 0), 2), beam((-BAY / 2 - 0.05, 12.05, -0.05), (BAY / 2 + 0.05, 12.05, -0.05), 0.50, 0.34, "Dark", (0, 1, 0), 2)]
    posts = np.linspace(-BAY / 2, BAY / 2, 7)[:-1]
    m += [beam((x, 9.2, 0), (x, 11.95, 0), 0.24, 0.26, "Oak", (0, 0, 1), 1) for x in posts]
    m += [beam((-BAY / 2, 10.75, 0.02), (BAY / 2, 10.72, 0.02), 0.10, 0.12, "Oak", (0, 0, 1))]
    w = BAY / 6
    leaf = lambda: join([block(0.28, 2.3, 0.05, "Oak").move(x, 0, 0).tint(g.dice.uniform(0.6, 0.95)) for x in (-0.57, -0.28, 0.01, 0.30, 0.58)] + [block(1.5, 0.13, 0.05, "Oak").move(0, y, 0.05) for y in (-0.8, 0.8)])
    m.append(leaf().spin(-62).move(posts[1] + 0.45, 10.55, 0.78))
    m.append(leaf().spin(13, "z").move(posts[4] + w * 0.55, 10.05, 0.20))
    return g.aged(join(m), 9940, moss=0.10, far=0.5, rays=8, dark=0.25, streak=0.4)


def gable():
    """동서 끝의 박공. 가운데의 큰 창으로 새벽이 든다. 창 둘레는 나무 뼈대에 회를 바른 벽이다."""
    half, spring, head = 6.3, 12.6, 16.8
    edge = lambda z: 9.0 if abs(z) > half else (spring + (head - spring) * math.sqrt(max(1 - (z / half) ** 2, 0)))
    zs = np.concatenate([np.linspace(-WALL, -half, 13), np.linspace(-half, half, 15)[1:-1], np.linspace(half, WALL, 13)])
    m = []
    for a, c in zip(zs, zs[1:]):  # 회벽은 창의 홍예 위와 양옆
        z, lo = (a + c) / 2, edge((a + c) / 2)
        hi = slope(z) + 0.15
        if hi - lo > 0.1:
            m.append(v.refine(block(c - a + 0.01, hi - lo, 0.24, "Plaster"), 1.1).move(z, (hi + lo) / 2, -0.10))
    m = join(m)
    m = g.skinned(m, "Plaster", 2.6)
    g.blend(m, ease(0.0, 0.7, g.solid_noise(m.p * (1, 0.12, 1), 0.9, 9950)) * 0.8, (0.46, 0.42, 0.34))
    m = [m.tint(0.86, 0.80, 0.70)]
    m += [beam((-WALL, 9.1, 0.06), (WALL, 9.1, 0.06), 0.44, 0.34, "Dark", (0, 1, 0), 2)]
    m += [beam((z, 9.1, 0.06), (z, slope(z), 0.06), 0.28, 0.30, "Dark", (0, 0, 1), 1) for z in (-17, -12, -half, half, 12, 17)]
    m += [beam((s * 12, 9.2, 0.07), (s * 17, slope(17) - 0.2, 0.07), 0.24, 0.26, "Dark", (0, 0, 1), 1) for s in (-1, 1)]
    m += [beam((s * half, 9.2, 0.07), (s * 12, slope(12) - 0.3, 0.07), 0.24, 0.26, "Dark", (0, 0, 1), 1) for s in (-1, 1)]
    bow = [(half * math.cos(a), spring + (head - spring) * math.sin(a), 0.08) for a in np.linspace(0, math.pi, 15)]
    m += [beam(p, q, 0.34, 0.34, "Oak", (0, 0, 1), 1) for p, q in zip(bow, bow[1:])]
    for z in np.linspace(-half, half, 7)[1:-1]:  # 창살
        m.append(beam((z, 9.2, 0.0), (z, edge(z), 0.0), 0.18, 0.20, "Oak", (0, 0, 1), 1))
    m += [beam((-half, y, 0.02), (half, y, 0.02), 0.12, 0.13, "Oak", (0, 0, 1)) for y in (11.0, 12.9, 14.6)]
    return g.aged(join(m), 9951, moss=0.06, far=0.5, rays=8, dark=0.25, streak=0.5)


def ledge(kind):
    """걷어 낸 마루에서 벽가에 남은 한 칸(높이 -1). 널의 끝이 들쭉날쭉하고, 도리의 도막이 그 너머로 삐져나왔다."""
    m = []
    for x in np.arange(-BAY / 2 + 0.3, BAY / 2, 1.5):
        out_ = g.dice.uniform(2.0, 3.5)
        m.append(beam((x, -1.25, -0.1), (x, -1.25 - g.dice.uniform(0, 0.08), out_), 0.24, 0.28, "Dark", (0, 1, 0), 1))
        m.append(beam((x, -3.0, 0.05), (x, -1.4, 1.5), 0.18, 0.18, "Dark", (1, 0, 0)))
    for z in np.arange(0.1, 2.7, 0.42):
        x = -BAY / 2
        while x < BAY / 2 - 0.05:
            w = min(g.dice.uniform(2.0, 4.0), BAY / 2 - x)
            if z < 1.7 or g.dice.random() > 0.35:
                m.append(beam((x, -1.05, z + 0.21), (x + w - 0.02, -1.05 + g.dice.uniform(-0.01, 0.01), z + 0.21), 0.41, 0.07, "Oak", (0, 1, 0)).tint(*(g.dice.uniform(0.6, 0.95) * np.array((1, 0.9, 0.76)))))
            x += w
    if kind:  # 걷어 낸 널을 묶어 벽에 기대어 세웠다
        for n in range(11):
            x = -2.6 + 0.44 * n + g.dice.uniform(-0.04, 0.04)
            m.append(beam((x, -1.0, 1.05 + 0.10 * (n % 3)), (x + g.dice.uniform(-0.15, 0.15), g.dice.uniform(3.0, 4.3), 0.28 + 0.10 * (n % 3)), 0.42, 0.08, "Oak", (0, 0, 1)).tint(*(g.dice.uniform(0.6, 1) * np.array((1, 0.88, 0.72)))))
        for y, z in ((0.2, 1.08), (2.2, 0.72)):
            m += [g.rod((-3.0, y, z), (2.2, y + 0.1, z + 0.02), 0.04, "Canvas").tint(0.72, 0.60, 0.42)]
    return g.aged(v.refine(join(m), 1.0), 9960 + kind, moss=0.10, far=0.5, rays=8, dark=0.3, streak=0.3)


def coats():
    """못에 걸린 채 남은 일꾼들의 겉옷과 앞치마 넷. 원점은 못을 박은 띠의 가운데다."""
    m = [beam((-1.9, 0, 0.05), (1.9, 0, 0.05), 0.16, 0.08, "Oak", (0, 0, 1), 1)]
    for n, x in enumerate((-1.45, -0.5, 0.5, 1.4)):
        m.append(g.rod((x, 0, 0.06), (x, 0.06, 0.26), 0.022))
        long, wide = g.dice.uniform(1.25, 1.7), g.dice.uniform(0.26, 0.34)
        y, q = np.meshgrid(np.linspace(0, 1, 15), np.linspace(-1, 1, 15), indexing="ij")
        r = wide * (0.16 + 0.95 * y ** 0.45) + 0.05 * y
        fold = 0.05 * np.sin(q * 11 + n * 2) * y ** 0.6 + 0.03 * np.sin(q * 5 + y * 4 + n)
        p = np.stack([x + r * q + 0.02 * np.sin(y * 6 + n), 0.05 - long * y - 0.05 * np.cos(q * 7) * y, 0.20 + 0.10 * (1 - q * q) + fold], -1)
        at = lambda i, j: i * 15 + j
        uv = np.stack([q * 0.35 + n * 0.3, y * 1.2], -1).reshape(-1, 2)
        faces = [(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)) for i in range(14) for j in range(14)]
        s = v.smooth(v.quads(p.reshape(-1, 3), faces, "Canvas", uv), 80)
        back = v.Mesh(s.p[:, ::-1] - (0, 0, 0.02), -s.n[:, ::-1], s.u[:, ::-1], s.m, s.c[:, ::-1])
        tone = ((0.44, 0.40, 0.30), (0.62, 0.54, 0.42), (0.34, 0.38, 0.38), (0.56, 0.44, 0.30))[n]
        m += [s.tint(*tone), back.tint(*tone)]
    return g.aged(join(m), 9970, moss=0, far=0.3, rays=12, dark=0.35, streak=0.3)


def patch(kind):
    """회칠이 떨어진 데를 막거나 가린 것. 구멍의 가운데가 원점이다. 0 헌 널을 못질한 것, 1 그을고 찢어진 포대 천, 2 장대에 널어 말리다 두고 간 시래기."""
    if kind == 0:
        m = []
        for n, y in enumerate(np.linspace(-1.35, 1.35, 6)):
            x, w = g.dice.uniform(-0.3, 0.3), g.dice.uniform(3.6, 4.7)
            tilt = g.dice.uniform(-5, 5) if n != 3 else 13
            z = 0.28 + 0.05 * (n % 2)
            m.append(block(w, g.dice.uniform(0.30, 0.44), 0.06, "Oak").spin(tilt, "z").move(x, y, z).tint(*(g.dice.uniform(0.55, 1.0) * np.array((1, 0.88, 0.72)))))
            m += [block(0.05, 0.05, 0.03, "Iron").move(x + s * (w / 2 - 0.2), y + s * (w / 2 - 0.2) * math.tan(math.radians(tilt)), z + 0.04) for s in (-1, 1)]
        m += [beam((x, -1.7, 0.20), (x, 1.6, 0.20), 0.18, 0.10, "Dark", (0, 0, 1), 1) for x in (-1.5, 1.45)]
        return g.aged(v.refine(join(m), 0.6), 9980, moss=0.05, far=0.4, rays=10, dark=0.3, streak=0.4)
    if kind == 1:
        q, t = np.meshgrid(np.linspace(-1, 1, 33), np.linspace(0, 1, 21), indexing="ij")
        hem = 1 + 0.10 * np.sin(q * 9) + 0.06 * np.sin(q * 23) - 0.22 * np.exp(-((q - 0.45) / 0.10) ** 2)
        sag = 0.16 * (1 - np.cos(q * math.pi * 4)) / 2
        p = np.stack([2.35 * q * (1 - 0.05 * t), 1.65 - sag * (1 - t) - 3.2 * t * hem, 0.30 + 0.07 * np.sin(q * 13 + 1) * (0.3 + t) + 0.05 * np.sin(q * 29)], -1)
        faces = [(i * 21 + j, i * 21 + j + 1, (i + 1) * 21 + j + 1, (i + 1) * 21 + j) for i in range(32) for j in range(20)]
        s = v.smooth(v.quads(p.reshape(-1, 3), faces, "Canvas", np.stack([q * 1.6, t * 2.2], -1).reshape(-1, 2)), 80)
        g.blend(s, ease(-0.3, 0.6, g.solid_noise(s.p * (1, 0.3, 1), 0.8, 9982)) * 0.8, (0.42, 0.34, 0.26))
        s = s.tint(0.78, 0.66, 0.48)
        m = [s, beam((-2.5, 1.70, 0.24), (2.5, 1.66, 0.24), 0.12, 0.10, "Oak", (0, 0, 1), 1)]
        m += [block(0.06, 0.06, 0.04, "Iron").move(x, 1.66, 0.33) for x in np.linspace(-2.3, 2.3, 5)]
        return g.aged(join(m), 9981, moss=0, far=0.4, rays=10, dark=0.25, streak=0.3)
    m = [beam((-2.5, 1.25, 0.62), (2.5, 1.18, 0.62), 0.09, 0.09, "Oak", (0, 1, 0), 1)]
    m += [beam((x, 1.45, 0.0), (x, 1.22, 0.72), 0.11, 0.11, "Dark", (1, 0, 0)) for x in (-2.1, 2.1)]
    for x in np.linspace(-1.85, 1.85, 9) + g.dice.uniform(-0.10, 0.10, 9):
        long, tone = g.dice.uniform(1.1, 1.9), g.dice.uniform(0.75, 1.1) * np.array((0.50, 0.46, 0.24))
        m.append(v.hoop(0.10, 0.05).spin(90).move(x, 1.16, 0.62).tint(0.7, 0.58, 0.4))
        for _ in range(11):  # 마른 잎은 제 무게로 늘어지며 뒤틀린다
            a, w = math.tau * g.dice.random(), g.dice.uniform(0.10, 0.20)
            d = np.array((math.cos(a), 0, 0.7 * math.sin(a)))
            top_, mid, end = np.array((x, 1.12, 0.62)) + d * 0.05, np.array((x, 1.12 - long * 0.45, 0.62)) + d * 0.17, np.array((x, 1.12 - long * g.dice.uniform(0.75, 1.0), 0.62)) + d * 0.12
            m += [v.beamed(top_, mid, w * 0.6, 0.02, "Canvas").tint(*tone), v.beamed(mid, end, w, 0.02, "Canvas").tint(*(tone * g.dice.uniform(0.7, 1.1)))]
    return g.aged(join(m), 9983, moss=0, far=0.4, rays=10, dark=0.35, streak=0)


MODELS = {
    **{f"SteTop{'AB'[n // 3]}{n % 3}": (lambda n=n: top((1, -1)[n // 3], n % 3)) for n in range(6)},
    "SteLeg": leg, "SteLatch": latch, "SteSack": sack,
    **{f"SteCrumbs{n}": (lambda n=n: crumbs(n)) for n in range(3)},
    "SteServe": serve, "SteOven": lambda: oven(False), "SteOvenDead": lambda: oven(True),
    "SteTruss": truss, "SteRoof0": lambda: roof(0), "SteRoof1": lambda: roof(1), "SteClere": clere, "SteGable": gable,
    "SteLedge0": lambda: ledge(0), "SteLedge1": lambda: ledge(1), "SteCoats": coats,
    **{f"StePatch{n}": (lambda n=n: patch(n)) for n in range(3)},
}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
