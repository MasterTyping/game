"""새 5층 볕뉘의 첨탑에서 모든 방이 함께 쓰는 것. 거친 돌에 회를 바르고 참나무 띠로 묶은 벽, 문, 등걸이와 등, 맞줄의 도르래, 널, 밧줄 난간.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/steeple.py -- game/assets/scans/steeple.glb [이름,이름]

- 방마다의 것은 `ste_<방>.py`가 짓는다. 거기서는 `steeple.build(..., own=False)`를 불러 그림 없이 재질의 이름만 적고, 그림은 이 GLB의 것을 함께 쓴다.
- x가 너비, z가 보이는 쪽이고 밑의 가운데가 원점이다.
- 벽은 반듯한 한 칸(폭 7.66, 높이 9)이다. 열여덟 칸이 반지름 21.7의 둥근 방을 두르고, 긴 밥집에는 나란히 선다. 이음은 칸의 왼쪽에 선 기둥이 덮는다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import gutter as g  # noqa: E402
import keep as k  # noqa: E402
import village as v  # noqa: E402
import well  # noqa: E402
from gutter import skinned, stone  # noqa: E402
from village import beam, block, ease, join, noise, quads, smooth  # noqa: E402

WIDE, TALL = 7.66, 9.0  # 벽 한 칸. `steeple.rs`의 `BAY`와 `TIER`다
GIRTS = (4.55, 8.82)  # 참나무 띠의 높이
DOOR = (2.3, 1.9)  # 문의 반폭과 홍예가 시작하는 높이
RUST = (0.62, 0.36, 0.20)


def coat(low, high, seed, much, free=lambda x, y: np.ones_like(x)):
    """돌에 바른 석회 회벽이 떨어지고 남은 것. `much`가 클수록 많이 남았다. 밑과 띠의 바로 밑에서 먼저 떨어졌다."""
    x, y = np.meshgrid(np.linspace(-WIDE / 2, WIDE / 2, 44), np.linspace(low, high, max(8, round((high - low) / 0.17))), indexing="ij")
    q = np.stack([x, y, x * 0], -1)
    f = much + 0.85 * g.solid_noise(q, 0.26, seed) + 0.40 * g.solid_noise(q, 1.0, seed + 1) - 0.55 * ease(1.3, 0.0, y - low) - 0.25 * ease(0.5, 0.0, high - y)
    f = np.where(free(x, y) > 0, f, -1.0)
    # 떨어진 가장자리가 그물의 칸을 따라 층지지 않게, 밖의 점을 경계까지 끌어온다.
    step = ((x[1, 0] - x[0, 0]), (y[0, 1] - y[0, 0]))
    slope = np.gradient(f)
    pull = np.clip((-0.04 - f) / np.maximum(slope[0] ** 2 + slope[1] ** 2, 1e-3), 0, 4)
    for axis in (0, 1):
        q[..., axis] += np.where(f < -0.05, np.clip(pull * slope[axis], -0.85, 0.85) * step[axis], 0.0)
    q[..., 2] = 0.09 + 0.07 * ease(0.0, 0.35, f) + 0.025 * g.solid_noise(q, 0.7, seed + 2) - 100
    m = well.limed(q, np.degrees(x / 100.0), f, 100.0).move(0, 0, 100)
    # 칸마다 그림을 돌려 대어 같은 흠이 나란히 서지 않는다.
    way = np.exp(1j * (seed * 1.7)) * 0.8
    u = (m.u[..., 0] + 1j * m.u[..., 1]) * way
    m.u = np.stack([u.real + seed * 0.37, u.imag + seed * 0.61], -1)
    # 비에 씻긴 흰 석회다. 누런 바탕을 걷는다.
    g.blend(m, 0.45 + 0.5 * g.solid_noise(m.p, 0.3, seed + 3), (1.06, 1.10, 1.14))
    return m


def laths(x0, x1, y0, y1, seed):
    """회벽이 떨어진 데에서 드러난 욋가지와 샛기둥. 몇 가닥은 부러지고 빠졌다."""
    m = [block(x1 - x0, y1 - y0, 0.06, "Rubble").tint(0.16, 0.13, 0.10).move((x0 + x1) / 2, (y0 + y1) / 2, -0.03)]
    posts = np.linspace(x0 + 0.12, x1 - 0.12, max(2, round((x1 - x0) / 1.25) + 1))
    m += [beam((x, y0, 0.02), (x, y1, 0.02), 0.19, 0.12, "Dark", (0, 0, 1), 1).tint(g.dice.uniform(0.7, 1)) for x in posts]
    for y in np.arange(y0 + 0.04, y1, 0.082):
        for a, c in zip(posts, posts[1:]):
            luck = g.dice.random()
            if luck < 0.07:
                continue
            tip = a + (c - a) * g.dice.uniform(0.2, 0.7) if luck < 0.16 else c + 0.03
            drop = -g.dice.uniform(0.03, 0.18) if luck < 0.16 else g.dice.normal(0, 0.006)
            way = np.degrees(np.arctan2(drop, tip - a))
            m.append(block(tip - a, 0.040, 0.016, "Oak").spin(way, "z").move((a + tip) / 2, y + drop / 2, 0.095).tint(*(g.dice.uniform(0.55, 1.0) * np.array((1.0, 0.90, 0.76)))))
    return m


def stain(m, x, top, long, wide, tone, seed):
    """한 점에서 흘러내린 자국."""
    d = np.abs(m.p[..., 0] - x - 0.10 * g.solid_noise(m.p * (0, 1, 0), 0.9, seed)) + 0.10 * g.solid_noise(m.p, 1.6, seed + 1)
    fall = (top - m.p[..., 1]) / long
    g.blend(m, ease(wide, 0.0, d) * ease(1.0, 0.15, fall) * (fall > 0) * (m.p[..., 2] > -0.1), tone)


def post(x, high=TALL):
    """이음에 선 참나무 기둥. 띠마다 쇠띠로 물렸고 발치에 돌 굽이 있다."""
    m = [beam((x, 0.35, 0.16), (x, high + 0.02, 0.16), 0.44, 0.40, "Oak", (0, 0, 1), 2), stone(0.74, 0.46, 0.74, 90, 0.04, 0.14, 6).move(x, 0.20, 0.12)]
    for y in GIRTS:
        m += [block(0.50, 0.10, 0.03, "Iron").move(x, min(y, high - 0.1), 0.385)] + [block(0.06, 0.06, 0.04, "Iron").spin(45, "z").move(x + s * 0.15, min(y, high - 0.1), 0.40) for s in (-1, 1)]
    return m


def girts(skip=None):
    m = []
    for y in GIRTS:
        for a, c in ((-WIDE / 2, WIDE / 2),) if skip is None or y > 6 else ((-WIDE / 2, -skip), (skip, WIDE / 2)):
            m.append(beam((a - 0.05, y, 0.12), (c + 0.05, y, 0.12), 0.30, 0.30, "Oak", (0, 1, 0), 2).tint(g.dice.uniform(0.8, 1)))
            m += [block(0.05, 0.05, 0.05, "Iron").spin(45, "z").move(x, y, 0.28) for x in np.arange(a + 0.8, c - 0.4, 1.5)]
    return m


def brace(x0, y0, x1, y1):
    return beam((x0, y0, 0.11), (x1, y1, 0.11), 0.24, 0.24, "Oak", (0, 0, 1), 1)


def done(m, seed, low=-1):
    return b.sooty(k.weathered([m], seed, low), seed + 2, 0.0, 0.16)


def wall(kind):
    """벽 한 칸. 0 회칠이 거의 남은 데와 빗줄기 자국, 1 회칠이 크게 떨어져 욋가지가 드러난 데, 2 막돌이 드러나고 들보 구멍에서 녹물이 흐른 데."""
    seed, path = 9000 + 60 * kind, k.straight(WIDE)
    m = k.ashlar(path, 0.0, TALL, seed, (0.05, 0.06, 0.09)[kind], (), (0.34, 0.66), (0.5, 1.4))
    m.append(k.dark(WIDE, TALL, 0.4, 0, TALL / 2, -0.32, 0.1))  # 줄눈으로 바깥의 볕이 새지 않는다
    m += girts() + post(-WIDE / 2)
    if kind == 0:
        m += [coat(0.55, 4.45, seed + 3, 0.28), coat(4.7, 8.7, seed + 6, 0.62)]
        m += [brace(-WIDE / 2 + 0.3, 6.9, -WIDE / 2 + 1.9, 8.7)]
    if kind == 1:
        hole = lambda x, y: (x + 0.5 + 0.35 * np.sin(y * 2.3)) ** 2 / 4.2 + (y - 6.6 + 0.3 * np.sin(x * 1.9)) ** 2 / 2.2
        m += laths(-2.9, 1.9, 4.75, 8.62, seed) + [coat(4.7, 8.7, seed + 6, 1.1, lambda x, y: hole(x, y) + 0.07 * np.sin(x * 6 + y * 3) + 0.22 * g.solid_noise(np.stack([x, y, x * 0], -1), 0.9, seed + 9) - 1.0), coat(0.55, 4.45, seed + 3, 0.12)]
        m += [brace(WIDE / 2 - 0.3, 6.6, WIDE / 2 - 2.1, 8.7)]
        for _ in range(12):  # 떨어져 발치에 쌓인 회 조각
            s = g.dice.uniform(0.10, 0.30)
            m.append(stone(s * 1.5, 0.07, s, 12, 0.02, 0.05, 2, "Hewn").spin(g.dice.uniform(0, 360)).spin(g.dice.uniform(-35, 35), "x").move(g.dice.uniform(-2.6, 1.8), 0.05, g.dice.uniform(0.25, 0.9)).tint(1.3, 1.25, 1.12))
    if kind == 2:
        m += [coat(0.55, 4.45, seed + 3, -0.02), coat(4.7, 8.7, seed + 6, 0.30)]
        for x in (-2.0, 1.1):
            m += [skinned(block(0.50, 0.54, 0.10), "Rubble").tint(0.05).move(x, 3.55, 0.10), stone(1.05, 0.22, 0.36, 46, 0.03, 0.08, 4).move(x, 3.95, 0.08)]
            m += [stone(0.22, 0.60, 0.30, 40, 0.03, 0.08, 4).move(x + s * 0.37, 3.55, 0.08) for s in (-1, 1)]
        m.append(beam((-2.0, 3.53, -0.1), (-2.0, 3.47, 0.95), 0.38, 0.40, "Dark", detail=2))  # 부러져 남은 옛 들보
    m = done(join(m), seed + 21)
    if kind == 0:
        for x, top, long in ((-1.9, 8.6, 3.4), (0.4, 8.6, 2.2), (2.3, 4.4, 2.9)):
            stain(m, x, top, long, 0.55, (0.52, 0.55, 0.44), seed + int(10 * x) + 40)
    if kind == 2:
        for x in (-2.0, 1.1):
            stain(m, x - 0.1, 3.4, 2.9, 0.34, RUST, seed + int(10 * x) + 40)
    g.blend(m, ease(1.5, 0.1, m.p[..., 1] + 0.7 * g.solid_noise(m.p, 0.6, seed + 50)) * 0.6, (0.62, 0.70, 0.44))  # 발치의 이끼
    m.c = np.clip(m.c, 0, 1)
    return m


def door():
    """문이 난 벽 한 칸. 두 짝은 안으로 열려 있고 그 너머는 벽의 두께만큼 어둡다. 밑으로 0.4가 더 있다."""
    seed, path, (half, spring) = 9300, k.straight(WIDE), DOOR
    high, mid = half + spring, WIDE / 2
    round_ = lambda more: lambda y: half + more if y < spring else math.sqrt(max((half + more) ** 2 - (y - spring) ** 2, 0))
    m = k.ashlar(path, -0.4, TALL, seed, 0.06, [(mid, round_(0.42), 0.0, high + 0.46)], (0.34, 0.66), (0.5, 1.3))
    m[0] = k.backing(path, -0.4, TALL, [(mid, round_(0.0), 0.0, high + 0.2)], (np.arange(mid - 2.8, mid + 2.81, 0.2), np.arange(0.0, high + 0.5, 0.2))).tint(2.0)
    side = mid - half - 0.5
    m += [k.dark(side, TALL + 0.4, 0.4, s * (mid - side / 2), TALL / 2 - 0.2, -0.32, 0.1) for s in (-1, 1)] + [k.dark(WIDE, TALL - high - 0.5, 0.4, 0, (TALL + high + 0.5) / 2, -0.34, 0.1)]
    near = lambda x, y: np.hypot(x, np.maximum(y - spring, 0)) - half - 0.62
    m += [coat(4.95, 8.7, seed + 6, 0.46, near), coat(0.5, 4.45, seed + 3, 0.20, near)]
    m += girts(half + 0.55) + post(-WIDE / 2) + [brace(s * (WIDE / 2 - 0.3), 6.7, s * (WIDE / 2 - 2.0), 8.7) for s in (-1, 1)]
    m.append(g.framed(well.flat_path(6), 6, 0, half, spring, 90).move(0, 0, 0.06))
    m = [done(join(m), seed + 21)]
    # 문짝의 밑은 비에 젖어 검고, 문지방은 가운데가 닳았다.
    m.append(k.finish(k.leaves(half, high - 1.0, 14) + [stone(1.5, 0.24, 1.1, 90, 0.05, 0.16, 7).move(x, -0.11, 0.02) for x in (-1.55, 0.0, 1.55)]
        + [beam((s * (half - 0.06), 0, -0.50), (s * (half - 0.06), high - 0.9, -0.50), 0.20, 0.22, "Oak", (0, 0, 1), 1) for s in (-1, 1)], seed + 30, 0.7))
    back = k.dark(2 * half + 0.9, high + 1.2, 0.3, 0, high / 2, -3.5, 0.02)
    back.m = np.full_like(back.m, v.SLOTS.index("Canvas"))  # 돌결은 어둠 속에서도 번들거린다
    m += [back, k.dark(2 * half + 0.6, 0.4, 3.3, 0, high + 0.2, -1.9, 0.2), k.dark(2 * half + 0.4, 0.4, 3.4, 0, -0.22, -1.85, 0.5)]
    m += [k.dark(0.4, high + 0.5, 3.3, s * (half + 0.24), high / 2, -1.9, 0.33) for s in (-1, 1)]
    return join(m)


def sconce():
    """벽에 거는 등. 참나무 받침에 쇠 팔이 박혔고 놋 갓 밑에 유리등이 매달렸다. 원점이 벽에 박힌 자리이고 불꽃은 (0, -0.55, 0.92)다."""
    m = [beam((0, -0.52, 0.06), (0, 0.46, 0.06), 0.24, 0.12, "Oak", (0, 0, 1), 1), block(0.15, 0.50, 0.03, "Iron").move(0, 0, 0.135)]
    m += [block(0.05, 0.05, 0.04, "Iron").spin(45, "z").move(0, y, 0.155) for y in (-0.19, 0.19)]
    arm = [(0.14 + 0.78 * t, 0.10 + 0.26 * math.sin(math.pi * t)) for t in np.linspace(0, 1, 9)]
    m += [g.rod((0, y0, z0), (0, y1, z1), 0.022) for (z0, y0), (z1, y1) in zip(arm, arm[1:])]
    m += [g.rod((0, -0.18, 0.14), (0, 0.27, 0.50), 0.016), v.hoop(0.055, 0.018).spin(90).move(0, 0.045, 0.92)]
    m += [b.turned([(-0.26, 0.26), (-0.24, 0.27), (-0.15, 0.12), (-0.08, 0.06), (0.0, 0.03), (0.0, 0.0)], "Brass", 20).move(0, 0, 0.92)]
    m += [b.turned([(-0.82, 0.0), (-0.82, 0.15), (-0.76, 0.17), (-0.72, 0.12), (-0.72, 0.0)], "Brass", 20).move(0, 0, 0.92)]
    m += [g.rod((0.135 * math.cos(q), -0.75, 0.92 + 0.135 * math.sin(q)), (0.135 * math.cos(q), -0.24, 0.92 + 0.135 * math.sin(q)), 0.009) for q in np.arange(4) * math.pi / 2 + 0.6]
    m += [b.turned([(-0.72, 0.0), (-0.72, 0.035), (-0.62, 0.03), (-0.62, 0.0)], "Plaster", 10).move(0, 0, 0.92).tint(1.2, 1.1, 0.9)]
    return b.oiled(v.refine(join(m), 0.2), 9400, 0.5)


def sheave():
    """맞줄의 도르래. 참나무 볼 두 쪽 사이에 홈 파인 놋 바퀴가 들었다. 걸린 고리가 원점이고 바퀴의 축은 x, 가운데는 0.62 밑이다."""
    y = -0.62
    m = [beam((s * 0.13, y - 0.40, 0), (s * 0.13, y + 0.42, 0), 0.34, 0.07, "Oak", (1, 0, 0), 1) for s in (-1, 1)]
    m += [block(0.34, 0.07, 0.10, "Iron").move(0, y + 0.44, 0), block(0.34, 0.06, 0.08, "Iron").move(0, y - 0.42, 0)]
    m.append(g.lathe([(-0.07, 0.0), (-0.07, 0.30), (-0.045, 0.305), (0.0, 0.245), (0.045, 0.305), (0.07, 0.30), (0.07, 0.0)], "Brass", 28).spin(90).move(0, y, 0))
    m += [g.lathe([(-0.21, 0.0), (-0.21, 0.05), (0.21, 0.05), (0.21, 0.0)], "Iron", 12).spin(90).move(0, y, 0)]
    m += [block(0.03, 0.84, 0.05, "Iron").move(s * 0.18, y + 0.01, 0) for s in (-1, 1)] + [v.hoop(0.075, 0.03).spin(90).move(0, -0.07, 0)]
    return b.oiled(v.refine(join(m), 0.2), 9420, 0.5)


def board():
    """발에 닳은 널 한 장. 길이(x) 2.62, 폭(z) 0.49, 두께 0.11이고 윗면의 가운데가 원점이다."""
    m = v.refine(beam((-1.31, -0.055, 0), (1.31, -0.055, 0), 0.48, 0.11, "Oak", (0, 1, 0), 1), 0.22)
    m.p[..., 1] -= 0.016 * np.exp(-(m.p[..., 2] / 0.13) ** 2) * (m.p[..., 1] > -0.03)
    m = g.aged(m, 9440, moss=0.12, far=0.3, rays=8, dark=0.2, streak=0.2)
    return join([m.tint(1.0, 0.93, 0.82)] + [block(0.035, 0.012, 0.035, "Iron").move(x, 0.002, z) for x in (-1.16, 1.16) for z in (-0.13, 0.13)])


def rail():
    """밧줄 난간 한 칸(2 m). 말뚝이 왼쪽 끝에 섰고 두 가닥 밧줄이 다음 말뚝까지 처졌다. 높이 1.1이다."""
    m = [beam((-1.0, -0.35, 0), (-1.0, 1.16, 0), 0.15, 0.15, "Oak", (0, 0, 1), 1), v.hoop(0.095, 0.035).spin(90, "x").move(-1.0, 1.02, 0)]
    for y, sag in ((1.0, 0.11), (0.52, 0.15)):
        x = np.linspace(-1, 1, 9)
        line = [(a, y - sag * (1 - a * a), 0.02 * math.sin(a * 5)) for a in x]
        m += [g.rod(p, q, 0.028, "Canvas").tint(0.72, 0.60, 0.42) for p, q in zip(line, line[1:])]
    return b.oiled(v.refine(join(m), 0.3), 9460, 0.35)


MODELS = {
    **{f"SteWall{n}": (lambda n=n: wall(n)) for n in range(3)},
    "SteDoor": door, "SteSconce": sconce, "SteSheave": sheave, "SteBoard": board, "SteRail": rail,
}


def build(*args, **more):
    """`keep.build`와 같다. 방마다의 파일이 이것으로 짓는다."""
    k.build(*args, **more)


if __name__ == "__main__":
    build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1])
