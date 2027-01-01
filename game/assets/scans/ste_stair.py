"""첨탑의 방1 "되쌓는 계단"에만 있는 것. 덧대고 묶어 버텨 온 기둥과, 층계 밑의 널벽과 까치발, 맞줄의 팔, 새벽 홈의 줄 그물.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/ste_stair.py -- game/assets/scans/ste_stair.glb [이름,이름]

- 연장은 `steeple.py`의 것이고 그림은 `steeple.glb`의 것을 함께 쓴다.
- 기둥의 겉은 45도 한 쪽이다. 밖이 +x, 밑이 원점이고 여덟 쪽이 한 바퀴다.
- 디딤판에 딸린 것은 +x가 오르는 쪽, +z가 기둥 쪽이다.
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
import well  # noqa: E402
from gutter import stone  # noqa: E402
from village import beam, block, ease, join, quads, smooth  # noqa: E402

R = 7.85  # 기둥의 반지름. `organ::CASE`에서 조금 든 것이다
HALF = 22.6
NEW = (1.5, 1.28, 0.92)  # 볕뉘가 새로 댄 밝은 나무
SLOPE = 12.0 / 64.0 * 10.19 / 12.2  # 널벽의 윗선이 1 m마다 오르는 높이


def at(r, a, y):
    q = math.radians(a)
    return np.array((r * math.cos(q), y, r * math.sin(q)))


def log(a, to, r, slot="Oak", sides=12):
    """껍질을 벗긴 통나무. 굵기가 고르지 않다."""
    a, to = np.asarray(a, float), np.asarray(to, float)
    long = np.linalg.norm(to - a)
    m = g.lathe([(0, 0), (0, r)] + [(long * t, r * g.dice.uniform(0.90, 1.06)) for t in (0.2, 0.45, 0.7, 0.88)] + [(long, r * 0.94), (long, 0)], slot, sides)
    return m.turn(np.roll(v.basis(to - a, (0.01, 0.02, 1)), 1, 1), a)


def line(a, b, r):
    """밧줄 한 토막."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    long = np.linalg.norm(b - a)
    return g.lathe([(0, r), (long, r)], "Canvas", 6).turn(np.roll(v.basis(b - a, (0.01, 0.02, 1)), 1, 1), a)


def band(r, y, wide, slot="Iron", thick=0.03, tone=1.0):
    """45도를 두른 띠."""
    a = np.linspace(-HALF, HALF, 9)
    return [beam(at(r, p, y), at(r, q, y), wide, thick, slot, at(1, (p + q) / 2, 0)).tint(tone) for p, q in zip(a, a[1:])]


def cord(r, y, turns, gap=0.075, thick=0.034, seed=0):
    """여러 번 감은 밧줄."""
    a, m = np.linspace(-HALF, HALF, 13), []
    for n in range(turns):
        path = [at(r + 0.01 * math.sin(7 * n + seed), q, y + gap * (n - turns / 2) + 0.012 * math.sin(q * 0.3 + n * 2 + seed)) for q in a]
        m += [line(p, q, thick).tint(0.80, 0.64, 0.42) for p, q in zip(path, path[1:])]
    return m


def masonry():
    """밑: 옛 탑의 거친 돌. 벌어진 데에 쐐기를 박고 버팀 쇠를 물렸다. 높이 4.7."""
    path = k.curved(R, HALF, False)
    m = k.ashlar(path, 0.0, 4.7, 9600, 0.02, (), (0.42, 0.82), (0.55, 1.5))
    m = [k.weathered(m, 9601, 0)]
    wood = [beam(at(R + 0.02, a, y), at(R + 0.02, a + d, y + 0.02), 0.13, 0.20, "Oak", (0, 1, 0), 1) for a, y, d in ((-13, 1.35, 5), (4, 2.9, 7), (13, 0.8, 4))]
    wood += [block(0.05, 0.72, 0.10, "Iron").spin(-a).move(*at(R + 0.10, a, y)) for a, y in ((-3, 3.6), (16, 2.2))]
    return join(m + [b.oiled(join(wood), 9603, 0.5)])


def staves():
    """가운데: 통나무를 빙 둘러 세우고 쇠띠로 묶었다. 썩은 것은 갈아 끼워 빛깔이 다르다. 높이 7.2."""
    m = [smooth(quads([at(R - 0.34, a, y) for a in np.linspace(-HALF, HALF, 7) for y in (0, 7.2)], [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(6)], "Rubble"), 60).tint(0.07)]
    count = 11
    for n in range(count):
        a = -HALF + 2 * HALF * (n + 0.5) / count
        r = 0.30 * g.dice.uniform(0.92, 1.10)
        fresh = n in (2, 7)
        top = 7.25 if not fresh else 7.2
        low = 0.0 if n != 5 else 1.3
        tone = np.array(NEW) * 0.95 if fresh else np.array((1.15, 0.92, 0.68)) * g.dice.uniform(0.72, 1.08)
        m.append(log(at(R - 0.22, a, low), at(R - 0.22, a + g.dice.normal(0, 0.25), top), r).tint(*tone))
        if n == 5:  # 밑동이 썩어 잘라 내고 새 토막을 괴었다
            m.append(log(at(R - 0.20, a, 0), at(R - 0.20, a, 1.28), r).tint(*NEW))
    for y in (0.75, 3.55, 6.45):
        m += band(R + 0.085, y, 0.17) + [block(0.06, 0.09, 0.09, "Iron").spin(-a).move(*at(R + 0.125, a, y)) for a in (-17, -6, 6, 17)]
        m += [block(0.16, 0.34, 0.07, "Oak").spin(8, "z").spin(-a).move(*at(R + 0.14, a, y)).tint(*NEW) for a in (-11, 12)]
    m = g.aged(v.refine(join(m), 0.5), 9620, moss=0.10, far=0.5, rays=10, dark=0.25, streak=0.35)
    return b.sooty(m, 9622, 0.0, 0.10)


def splinted():
    """위: 갈라진 데를 회반죽으로 메우고 부목을 대어 밧줄로 감았다. 사람의 부러진 다리를 묶는 그 손길이다. 높이 6.3."""
    a, y = np.meshgrid(np.linspace(-HALF, HALF, 26), np.linspace(0, 6.3, 28), indexing="ij")
    q = np.stack([R * np.cos(np.radians(a)), y, R * np.sin(np.radians(a))], -1)
    swell = 0.05 * g.solid_noise(q, 0.5, 9640) + 0.03 * g.solid_noise(q, 1.7, 9641)
    q = q * (1 + (swell[..., None] - 0.10) / R * (1, 0, 1))
    m = [well.limed(q, a, np.ones_like(a), R, False)]
    g.blend(m[0], 0.55, (1.10, 1.02, 0.86))
    wood = []
    for n, a_ in enumerate((-19.0, -12.0, -2.5, 6.0, 16.5)):
        lo, hi, wide = g.dice.uniform(0.1, 0.5), 6.3 - g.dice.uniform(0.0, 0.7), g.dice.uniform(0.34, 0.50)
        tone = np.array(NEW) * g.dice.uniform(0.85, 1.05) if n % 2 == 0 else np.array((1.1, 0.9, 0.68))
        wood.append(beam(at(R + 0.03, a_, lo), at(R + 0.03, a_ + g.dice.normal(0, 0.5), hi), wide, 0.10, "Oak", at(1, a_, 0), 1).tint(*tone))
    for n, h in enumerate((0.95, 2.55, 4.1, 5.5)):
        wood += cord(R + 0.115, h, 6 if n % 2 else 4, seed=n)
        wood.append(block(0.10, 0.10, 0.55, "Oak").spin(-(4.0 - 9 * (n % 2))).move(*at(R + 0.17, 4.0 - 9 * (n % 2), h)).tint(*NEW))  # 줄을 비틀어 죈 막대
    wood = g.aged(v.refine(join(wood), 0.5), 9650, moss=0.0, far=0.4, rays=8, dark=0.2, streak=0.15)
    return join(m + [wood])


def bracket(kind):
    """기둥에서 내민 까치발. 디딤판이 접혀도 남아 길이 어디로 가는지 보인다. 원점이 기둥의 낯이고 밖이 -z, 윗면이 0이다."""
    m = [beam((0, -0.11, 0.25), (0, -0.11, -4.05), 0.20, 0.22, "Oak", (0, 1, 0), 1)]
    m += [beam((0, -1.75, 0.15), (0, -0.20, -2.75), 0.17, 0.19, "Oak", (1, 0, 0), 1), block(0.30, 0.34, 0.24, "Oak").move(0, -1.78, 0.06)]
    m += [block(0.24, 0.035, 0.30, "Iron").move(0, -0.235, -2.72), block(0.035, 0.34, 0.20, "Iron").move(0.11, -0.22, -2.70), block(0.035, 0.34, 0.20, "Iron").move(-0.11, -0.22, -2.70)]
    tone = np.array((1.15, 0.92, 0.68)) if kind == 0 else np.array((0.92, 0.76, 0.60))
    m = [join(m).tint(*tone)]
    if kind == 1:  # 금이 간 데를 부목으로 묶었다
        m += [beam((s * 0.13, -0.11, -1.0), (s * 0.13, -0.13, -2.1), 0.07, 0.20, "Oak", (0, 1, 0), 0).tint(*NEW) for s in (-1, 1)]
        for z in (-1.25, -1.85):
            for n in range(3):
                ring = [(0.19, 0.02), (0.19, -0.25), (-0.19, -0.25), (-0.19, 0.02)]
                m += [line((p[0], p[1], z + n * 0.05), (q[0], q[1], z + n * 0.05), 0.024).tint(0.80, 0.64, 0.42) for p, q in zip(ring, ring[1:] + ring[:1])]
    return b.oiled(v.refine(join(m), 0.5), 9660 + kind, 0.35)


def panel(kind):
    """층계 밑을 막은 널벽 한 칸. 윗선이 층계를 따라 오르고 밑은 마루 속으로 든다. 겉이 -z다."""
    m = [block(2.5, 5.0, 0.03, "Dark").move(0, -2.75, 0.06).tint(0.10)]
    x, n = -1.25, 0
    while x < 1.22:
        wide = min(g.dice.uniform(0.24, 0.44), 1.25 - x)
        if wide < 0.08:
            break
        mid = x + wide / 2
        gone = kind == 1 and n == 3
        top = mid * SLOPE - 0.02 - (0.34 if gone else 0)
        tone = np.array((1.2, 0.98, 0.72)) * g.dice.uniform(0.66, 1.12)
        if n == (4 if kind == 0 else 1):
            tone = np.array(NEW) * 0.9
        m.append(beam((mid, -5.2, 0), (mid + g.dice.normal(0, 0.008), top, 0), wide * 0.97, 0.06, "Oak", (0, 0, 1), 1).tint(*tone))
        x, n = x + wide, n + 1
    m.append(beam((-1.27, -0.20 - 1.27 * SLOPE, -0.06), (1.27, -0.20 + 1.27 * SLOPE, -0.06), 0.20, 0.10, "Oak", (0, 0, -1), 1).tint(0.95, 0.78, 0.6))
    m.append(beam((-1.25, -5.2, -0.07), (-1.25, -0.05 - 1.25 * SLOPE, -0.07), 0.22, 0.16, "Oak", (0, 0, -1), 1).tint(0.9, 0.74, 0.58))
    m += [block(0.03, 0.03, 0.03, "Iron").move(a, -0.20 + a * SLOPE, -0.12) for a in np.arange(-1.0, 1.1, 0.33)]
    return g.aged(v.refine(join(m), 0.45), 9670 + kind, moss=0.12, far=0.4, rays=8, dark=0.25, streak=0.35)


def slot():
    """널이 밀려 나오는 기둥의 구멍. 참나무 인방과 문지방에 쇠를 댔고 속은 어둡다. 원점이 널의 윗면이고 겉이 -z다."""
    m = [block(2.5, 0.80, 0.05, "Dark").move(0, -0.25, 0.07).tint(0.04)]
    m += [beam((-1.42, 0.30, -0.06), (1.42, 0.30, -0.06), 0.30, 0.30, "Oak", (0, 0, -1), 1).tint(1.2, 0.98, 0.72), beam((-1.42, -0.72, -0.06), (1.42, -0.72, -0.06), 0.26, 0.30, "Oak", (0, 0, -1), 1).tint(1.0, 0.82, 0.62)]
    m += [beam((s * 1.27, -0.66, -0.05), (s * 1.27, 0.22, -0.05), 0.20, 0.26, "Oak", (0, 0, -1), 1).tint(1.05, 0.86, 0.64) for s in (-1, 1)]
    m += [block(0.9, 0.05, 0.32, "Iron").move(s * 0.62, -0.575, -0.06) for s in (-1, 1)]
    return b.oiled(v.refine(join(m), 0.5), 9680, 0.4)


def cathead():
    """널을 일으키는 줄이 걸린 팔. 도르래(`SteSheave`)가 끝의 고리에 달린다. 원점이 기둥의 낯, 밖이 -z, 고리는 (0, -0.12, -0.95)다."""
    m = [beam((0, 0, 0.25), (0, 0.06, -1.15), 0.20, 0.24, "Oak", (0, 1, 0), 1).tint(1.15, 0.94, 0.7), beam((0, -0.85, 0.1), (0, -0.10, -0.72), 0.14, 0.15, "Oak", (1, 0, 0), 1).tint(1.0, 0.82, 0.62)]
    m += [block(0.24, 0.30, 0.06, "Iron").move(0, 0.05, -1.12), block(0.24, 0.05, 0.12, "Iron").move(0, -0.10, -0.95)]
    return b.oiled(v.refine(join(m), 0.4), 9690, 0.45)


def cleft():
    """새벽 홈의 한 단. 거친 문설주 둘 사이에 굵은 줄 그물이 걸렸다. 폭 3.8, 높이 9이고 낯이 +z다."""
    half, m = 1.72, []
    for s in (-1, 1):
        y = 0.0
        while y < 8.96:
            high = min(g.dice.uniform(0.42, 0.80), 9.0 - y)
            wide = g.dice.uniform(0.42, 0.95)
            m.append(stone(wide, high * 0.985, 1.0, 46, 0.03, 0.09, 5).move(s * (half + wide / 2), y + high / 2, -0.25))
            y += high
    rock = k.weathered(m, 9701, 0)
    net, sag = [], lambda x, y: 0.16 * math.cos(x / half * math.pi / 2) * (1 + 0.4 * math.sin(y * 0.9))
    for n in range(8):
        x = -half + 2 * half * (n + 0.5) / 8
        way = [(x + 0.05 * math.sin(y * 1.1 + n), y, sag(x, y)) for y in np.linspace(0, 9, 13)]
        net += [line(p, q, 0.026) for p, q in zip(way, way[1:])]
    for n in range(20):
        y = 9 * (n + 0.5) / 20
        way = [(x, y - 0.07 * math.cos(x / half * math.pi / 2) + 0.02 * math.sin(x * 5 + n), sag(x, y) + 0.02) for x in np.linspace(-half - 0.05, half + 0.05, 9)]
        net += [line(p, q, 0.024) for p, q in zip(way, way[1:])]
    net += [line((s * half, 0, 0.12), (s * half, 9, 0.12), 0.045) for s in (-1, 1)]
    net += [v.hoop(0.07, 0.03).spin(90, "x").move(s * (half + 0.05), y, 0.14) for s in (-1, 1) for y in np.arange(0.7, 9, 1.5)]
    return join([rock, b.oiled(join(net).tint(0.86, 0.70, 0.46), 9705, 0.3)])


def drape():
    """비바람을 막느라 벽에 친 돛베. 장대에 꿰어 늘어졌고 기운 자리와 물때가 있다. 폭 4.6, 높이 7.4, 걸린 장대가 원점이다."""
    x, y = np.meshgrid(np.linspace(-2.3, 2.3, 54), np.linspace(0, -7.4, 40), indexing="ij")
    fold = 0.13 * np.sin(x * 4.1 + 0.4 * np.sin(y * 0.6)) + 0.06 * np.sin(x * 9.3 + y * 0.5)
    z = 0.28 + fold * ease(0.1, -2.0, y) + 0.10 * np.sin(y * 0.8 + x)
    low = y * (1 - 0.05 * np.abs(np.sin(x * 2.0)) * ease(-4, -7.4, y))
    p = np.stack([x * (1 - 0.05 * ease(0, -4, y)), low, z], -1)
    n = x.shape[1]
    faces = [(i * n + j, i * n + j + 1, (i + 1) * n + j + 1, (i + 1) * n + j) for i in range(x.shape[0] - 1) for j in range(n - 1)]
    uv = np.stack([x / 0.9, y / 0.9], -1).reshape(-1, 2)
    sail = smooth(quads(p.reshape(-1, 3), faces, "Canvas", uv), 80)
    if sail.n[:, 0, 2].mean() < 0:
        sail = v.Mesh(sail.p[:, ::-1], -sail.n[:, ::-1], sail.u[:, ::-1], sail.m, sail.c)
    sail = sail.tint(1.45, 1.16, 0.76)
    g.blend(sail, ease(0.0, 0.8, g.solid_noise(sail.p * (1, 0.15, 1), 1.3, 9720)) * 0.25, (0.80, 0.62, 0.40))
    g.blend(sail, ease(-5.6, -7.4, sail.p[..., 1]) * 0.7, (0.55, 0.42, 0.28))
    for cx, cy, w, h, tone in ((-1.0, -2.6, 0.5, 0.6, (1.95, 1.60, 1.08)), (0.9, -4.3, 0.65, 0.45, (0.72, 0.52, 0.40)), (1.5, -1.5, 0.32, 0.4, (1.0, 0.72, 0.44))):
        inside = (np.abs(sail.p[..., 0] - cx) < w) & (np.abs(sail.p[..., 1] - cy) < h)
        g.blend(sail, inside * 0.9, tone)
    rig = [log((-2.6, 0.02, 0.24), (2.6, 0.06, 0.24), 0.075)]
    rig += [v.hoop(0.10, 0.03).spin(90).move(a, 0.0, 0.25) for a in np.linspace(-2.1, 2.1, 9)] + [block(0.09, 0.36, 0.30, "Iron").move(s * 2.35, 0.0, 0.1) for s in (-1, 1)]
    return join([sail, b.oiled(join(rig), 9724, 0.4)])


def spares():
    """벽에 기대어 둔 갈아 끼울 널과 부목. 밧줄로 묶은 단, 사려 둔 줄, 톱밥이 앉은 바닥."""
    m = []
    for n in range(15):
        x, high = -1.7 + 0.235 * n + g.dice.normal(0, 0.03), g.dice.uniform(2.1, 4.3)
        lean = 0.20 + 0.10 * g.dice.random() + 0.10 * (n % 3)
        fresh = g.dice.random() < 0.35
        tone = np.array(NEW) * g.dice.uniform(0.85, 1.05) if fresh else np.array((1.15, 0.95, 0.70)) * g.dice.uniform(0.6, 1.05)
        m.append(beam((x, 0, 0.62 + 0.11 * (n % 3)), (x + g.dice.normal(0, 0.10), high, 0.62 - lean * high * 0.5 if high * lean * 0.5 < 0.55 else 0.08), g.dice.uniform(0.18, 0.34), 0.07, "Oak", (0, 0, 1), 1).tint(*tone))
    for q in range(5):  # 묶어 눕힌 부목 단
        m.append(log((-1.5, 0.11 + 0.17 * (q // 3), 1.15 + 0.2 * (q % 3) + 0.1 * (q // 3)), (0.9, 0.11 + 0.17 * (q // 3), 1.22 + 0.2 * (q % 3) + 0.1 * (q // 3)), 0.09).tint(*(np.array(NEW) * g.dice.uniform(0.8, 1))))
    for n in range(7):  # 사려 둔 줄
        r, round_ = 0.42 - 0.012 * n, np.linspace(0, math.tau, 17)
        ring = [(1.75 + r * math.cos(q), 0.035 + 0.055 * n, 1.25 + r * math.sin(q)) for q in round_]
        m += [line(p, q, 0.032).tint(0.84, 0.68, 0.44) for p, q in zip(ring, ring[1:])]
    return b.oiled(v.refine(join(m), 0.5), 9740, 0.3)


def chamber():
    """기둥 속의 벽 한 쪽. 샛기둥 사이에 널을 가로대고, 터진 데를 부목으로 이었다. 연장과 줄이 걸렸고 오른 날수를 그은 금이 있다. 폭 11.5, 높이 5.5, 낯이 +z다."""
    m = [block(11.5, 5.6, 0.05, "Dark").move(0, 2.75, -0.10).tint(0.12)]
    y = 0.0
    while y < 5.45:
        high = g.dice.uniform(0.26, 0.42)
        x = -5.75
        while x < 5.7:
            long = min(g.dice.uniform(2.2, 4.6), 5.75 - x)
            tone = np.array((1.25, 1.02, 0.74)) * g.dice.uniform(0.62, 1.10)
            if g.dice.random() < 0.14:
                tone = np.array(NEW) * 0.95
            m.append(beam((x + 0.01, y + high / 2, 0), (x + long - 0.01, y + high / 2 + g.dice.normal(0, 0.01), 0), high * 0.97, 0.07, "Oak", (0, 0, 1), 1).tint(*tone))
            x += long
        y += high
    for n, x in enumerate((-5.6, -2.9, 0.1, 3.0, 5.6)):
        m.append(beam((x, 0, 0.12), (x, 5.6, 0.12), 0.32, 0.26, "Oak", (0, 0, 1), 2).tint(1.1, 0.9, 0.68))
        if n in (1, 3):
            m += [beam((x + s * 0.20, 1.1, 0.16), (x + s * 0.20, 3.2, 0.16), 0.13, 0.20, "Oak", (0, 0, 1), 0).tint(*NEW) for s in (-1, 1)]
            for h in (1.4, 2.15, 2.9):
                for q in range(4):
                    m += [line((x - 0.30, h + 0.06 * q, 0.28), (x + 0.30, h + 0.06 * q + 0.02, 0.28), 0.028).tint(0.84, 0.68, 0.44)]
    # 걸이에 건 줄과 망치와 톱.
    m.append(beam((-2.6, 2.55, 0.10), (-0.2, 2.55, 0.10), 0.14, 0.10, "Oak", (0, 0, 1), 1).tint(0.9, 0.75, 0.55))
    for n, x in enumerate((-2.3, -1.6, -0.9)):
        m.append(g.rod((x, 2.56, 0.12), (x, 2.60, 0.30), 0.018))
        for q in range(4):
            r, round_ = 0.19 + 0.01 * q, np.linspace(0, math.tau, 13)
            ring = [(x + r * math.cos(t) * 0.75, 2.30 + (r + 0.10 * n) * math.sin(t) - 0.05 * n, 0.22 + 0.025 * q) for t in round_]
            m += [line(p, t, 0.020).tint(0.84, 0.68, 0.44) for p, t in zip(ring, ring[1:])]
    for x, long in ((1.0, 0.75), (1.5, 0.62), (2.0, 0.85)):
        m += [beam((x, 2.35 - long, 0.14), (x, 2.45, 0.14), 0.05, 0.05, "Oak", (0, 0, 1), 0).tint(*NEW), block(0.26, 0.10, 0.10, "Iron").move(x, 2.35 - long, 0.15)]
    # 널에 그은 날수: 넷을 긋고 하나로 묶는다.
    for n in range(9):
        x0, y0 = 3.5 + 0.36 * (n % 5), 1.95 - 0.34 * (n // 5)
        m += [block(0.016, 0.20, 0.008, "Plaster").spin(g.dice.normal(0, 4), "z").move(x0 + 0.055 * q, y0, 0.045).tint(1.3) for q in range(4)] + [block(0.27, 0.016, 0.008, "Plaster").spin(28, "z").move(x0 + 0.08, y0, 0.048).tint(1.3)]
    m = g.aged(v.refine(join(m), 0.6), 9760, moss=0.0, far=0.5, rays=8, dark=0.25, streak=0.15)
    return b.sooty(m, 9762, 0.0, 0.15)


def shaft(kind):
    """이 방에만 있는 벽 한 칸. 틀에 나무 띠가 없어 기둥과 띠의 바둑판이 끊긴다. 폭과 높이는 `SteWall*`과 같다.
    0 널로 막은 옛 창, 1 비가 들어 널을 덧댄 데, 2 회칠이 거의 남고 비계를 꽂던 구멍과 물자국이 있는 데."""
    wide, high, seed = steeple.WIDE, steeple.TALL, 9800 + 60 * kind
    path = k.straight(wide)
    if kind == 0:
        half, low, spring = 1.35, 2.3, 5.3
        out = lambda x, y: np.where(y > spring, np.hypot(x, y - spring), np.abs(x)) - half - 0.42 + 9 * (y < low - 0.3)
        m = k.ashlar(path, 0.0, high, seed, 0.06, (), (0.34, 0.66), (0.5, 1.4)) + [steeple.coat(0.5, high - 0.1, seed + 3, 0.34, out)]
        for q in np.linspace(-90, 90, 11):  # 홍예돌
            a = math.radians(q)
            m.append(stone(0.44, 0.50, 0.42, 46, 0.03, 0.08, 4).spin(-q, "z").move((half + 0.20) * math.sin(a), spring + (half + 0.20) * math.cos(a), 0.10))
        y = low
        while y < spring - 0.2:  # 옆돌
            h = g.dice.uniform(0.42, 0.62)
            m += [stone(g.dice.uniform(0.40, 0.72), h * 0.97, 0.42, 46, 0.03, 0.08, 4).move(s * (half + 0.24), y + h / 2, 0.10) for s in (-1, 1)]
            y += h
        m.append(stone(2 * half + 1.3, 0.30, 0.70, 60, 0.04, 0.10, 5).move(0, low - 0.12, 0.16))
        m = [k.weathered(m, seed + 21, 0)]
        wood, y = [block(2 * half + 0.2, 4.3, 0.05, "Dark").move(0, low + 2.05, 0.07).tint(0.10)], low + 0.05
        while y < spring + half - 0.15:
            h = g.dice.uniform(0.20, 0.36)
            reach = half if y < spring else math.sqrt(max(half**2 - (y + h / 2 - spring) ** 2, 0.02))
            tone = np.array(NEW) if g.dice.random() < 0.18 else np.array((1.15, 0.92, 0.68)) * g.dice.uniform(0.6, 1.1)
            wood.append(beam((-reach - 0.06, y + h / 2, 0.14), (reach + 0.06, y + h / 2 + g.dice.normal(0, 0.035), 0.14), h * 0.95, 0.06, "Oak", (0, 0, 1), 1).tint(*tone))
            y += h
        wood += [beam((-1.0, low + 0.2, 0.21), (1.05, spring + 0.6, 0.21), 0.20, 0.07, "Oak", (0, 0, 1), 1).tint(*NEW)]
        rain = [(-1.5, low - 0.2, 2.1), (1.4, low - 0.2, 1.6)]
    elif kind == 1:
        m = [k.weathered([k.dark(wide, high, 0.3, 0, high / 2, -0.20, 0.12)], seed, -1)]
        wood, x, n = [], -wide / 2, 0
        while x < wide / 2 - 0.05:
            w = min(g.dice.uniform(0.26, 0.50), wide / 2 - x)
            cut, n = g.dice.uniform(3.2, 5.9), n + 1
            for lo, hi in ((0.05 + 0.25 * g.dice.random(), cut), (cut + 0.02, high + 0.02)):
                tone = np.array(NEW) * g.dice.uniform(0.8, 1.0) if g.dice.random() < 0.10 else np.array((1.15, 0.92, 0.68)) * g.dice.uniform(0.55, 1.15)
                if g.dice.random() < 0.06:
                    hi = lo + (hi - lo) * 0.7
                wood.append(beam((x + w / 2, lo, 0.02 + 0.02 * (n % 2)), (x + w / 2 + g.dice.normal(0, 0.012), hi, 0.02 + 0.02 * (n % 2)), w * 0.98, 0.06, "Oak", (0, 0, 1), 1).tint(*tone))
            x += w
        for y in (0.9, 4.1, 7.3):
            wood.append(beam((-wide / 2 - 0.02, y, 0.12), (wide / 2 + 0.02, y + g.dice.normal(0, 0.03), 0.12), 0.24, 0.13, "Oak", (0, 0, 1), 1).tint(1.0, 0.82, 0.62))
        rain = []
    else:
        m = k.ashlar(path, 0.0, high, seed, 0.05, (), (0.34, 0.66), (0.5, 1.4)) + [steeple.coat(0.4, high - 0.05, seed + 3, 0.95)]
        wood = []
        for x, y in ((-2.4, 2.2), (0.3, 2.1), (2.7, 2.3), (-2.3, 6.6), (0.5, 6.7), (2.8, 6.5)):
            m.append(k.dark(0.30, 0.32, 0.10, x, y, 0.13, 0.05))
            if (x, y) in ((0.3, 2.1), (-2.3, 6.6)):  # 톱으로 잘라 낸 비계 토막
                wood.append(log((x, y, -0.1), (x, y - 0.03, 0.62), 0.12).tint(0.9, 0.74, 0.56))
        m = [k.weathered(m, seed + 21, 0)]
        rain = [(-2.4, 2.1, 1.9), (0.5, 6.6, 3.6), (2.8, 6.4, 2.4), (-0.9, 8.9, 2.8)]
    m = m[0]
    for x, top, long in rain:
        steeple.stain(m, x, top, long, 0.42, (0.56, 0.46, 0.34), seed + int(10 * x) + 40)
    if wood:
        m = join([m, g.aged(v.refine(join(wood), 0.6), seed + 9, moss=0.05, far=0.4, rays=8, dark=0.25, streak=0.35)])
    m.c = np.clip(m.c, 0, 1)
    return m


MODELS = {
    "StePillar0": masonry, "StePillar1": staves, "StePillar2": splinted,
    "SteBracket0": lambda: bracket(0), "SteBracket1": lambda: bracket(1),
    "StePanel0": lambda: panel(0), "StePanel1": lambda: panel(1),
    "SteSlot": slot, "SteCathead": cathead, "SteCleft": cleft, "SteDrape": drape, "SteSpares": spares, "SteHeart": chamber,
    "SteShaft0": lambda: shaft(0), "SteShaft1": lambda: shaft(1), "SteShaft2": lambda: shaft(2),
}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
