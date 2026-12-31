"""유리홀의 방4 "장미창 다리"에만 있는 것. 부러진 본당 기둥, 돌층계, 뿌리가 든 돌, 달빛이 드는 창벽, 장미창을 품은 벽과 그 앞의 길, 창을 덮은 덧창.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/gla_rose.py -- game/assets/scans/gla_rose.glb [이름,이름]

- 연장은 `glass.py`의 것이고 그림은 `glass.glb`의 것을 함께 쓴다. 새 이름은 `Ros`로 시작한다.
- 창벽의 것은 벽의 앞면을 z 0, 길의 높이를 y 0, 창의 가운데를 x 0으로 짓는다. +z가 창을 보는 사람 쪽이고 x는 그 사람의 오른손이다. 치수는 `sim/src/glass/rose.rs`의 것이다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import glass  # noqa: E402
from glass import at, b, beam, block, ease, finish, framed, g, join, loft, ring, stone, v, well  # noqa: E402

GABLE = (-11.6, 7.4, 13.0)  # 벽의 두 끝과 꼭대기
EYE = (5.5, 4.68)  # 창 가운데의 높이와 뚫린 데의 반지름
DOOR = (-8.2, 1.6, 2.6)  # 문의 x, 반폭, 홍예가 시작하는 높이
v.tuft = lambda *_, **__: v.Mesh(*np.zeros((3, 0, 3, 3))[:2], np.zeros((0, 3, 2)), 0)  # 이 층의 그림에는 풀이 없다


def wall(path, low, top, seed, keep=None, holes=(), deep=(), thick=1.0, course=(0.36, 0.62), long=(0.6, 1.5), size=1.1):
    """막돌 속벽에 겉돌을 입힌 허물어진 벽. 꼭대기는 `top(s)`를 따라 이가 빠졌다."""
    v.STONE, v.COURSE = 0.8, 0.5
    return [g.core(path, low, lambda s: top(s) - 0.35, seed, thick, 60, deep, slope=True).tint(1.9, 1.75, 1.55), loft.clad(path, low, top, keep, holes, course, long, (0.0, 0.06))]


def worn(seed, much=0.3):
    """겉돌이 떨어져 막돌이 드러난 자리."""
    return lambda q: much + 0.8 * g.solid_noise(q, 0.24, seed) + 0.35 * g.solid_noise(q, 0.9, seed + 1)


def tube(path, r0, r1, sides=7, seed=0):
    """울퉁불퉁한 뿌리 한 가닥. 나무껍질을 입혔다."""
    path = np.asarray(path, float)
    way = np.gradient(path, axis=0)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    n = len(path)
    up = np.array((0.31, 0.2, 0.93))
    rows = []
    for k in range(n):
        side = np.cross(up, way[k])
        side /= np.linalg.norm(side)
        up = np.cross(way[k], side)
        r = r0 + (r1 - r0) * k / (n - 1)
        q = 2 * math.pi * np.arange(sides) / sides
        bump = r * (1 + 0.18 * np.sin(q * 2 + k * 0.7 + seed) + 0.10 * np.sin(q * 3 - k * 1.1))
        rows.append(path[k] + side * (np.cos(q) * bump)[:, None] + up * (np.sin(q) * bump)[:, None])
    points = np.concatenate(rows)
    along = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    faces, uv = [], np.stack([np.tile(np.arange(sides) / sides, n), np.repeat(along, sides)], 1)
    uv[:, 0] = np.abs(uv[:, 0] - 0.5) * 2 * max(r0 * 5, 0.4)
    for k in range(n - 1):
        faces += [(k * sides + i, k * sides + (i + 1) % sides, (k + 1) * sides + (i + 1) % sides, (k + 1) * sides + i) for i in range(sides)]
    m = v.quads(points, faces, "Bark", uv)
    middle = path[np.clip(np.repeat(np.arange(n - 1), 2 * sides), 0, n - 1)]
    if np.einsum("ti,ti->t", m.n[:, 0], m.p.mean(1) - middle).mean() < 0:
        m = v.Mesh(m.p[:, ::-1], -m.n[:, ::-1], m.u[:, ::-1], m.m)
    return v.smooth(m, 70)


def drum(profile, sides, slot="Hewn"):
    """둥글게 깎은 돌. y가 축이다."""
    return glass.skinned(g.lathe(profile, "Oak", sides), slot).spin(-90, "x")


def fill(w, h, d):
    """돌 사이로 비치는 막돌 속."""
    return glass.skinned(block(w, h, d), "Rubble")


def pier(kind):
    """본당 기둥의 겉 45도, 반지름 5에 높이 5.6. 가운데에 가는 기둥이 붙었다. 1은 가는 기둥이 떨어져 나간 데다."""
    seed = 7000 + 40 * kind
    p, w = g.arc(5.0, -22.6, 22.6)
    m = wall((p, w), 0.0, lambda s: 5.62, seed, worn(seed + 3, (1.5, 0.45)[kind]))
    # 층이 바뀌는 자리의 띠돌
    m += [b.hung(stone(1.30, 0.30, 0.44, 40, 0.03, 0.10, 6), -15 + 15 * k, 5.52, 4.97) for k in range(3)]
    y = 0.0
    while y < 5.55:
        h = min(g.dice.uniform(0.6, 1.0), 5.6 - y)
        if h < 0.35:
            h = 5.6 - y
        if kind == 0 or g.dice.random() < 0.35:
            m.append(drum([(0, 0.44), (h - 0.015, 0.44)], 12, "Hewn").move(5.02 + g.dice.uniform(-0.02, 0.02), y, 0).tint(g.dice.uniform(0.7, 0.95)))
        y += h
    out = finish([well.stained(join(m), seed + 5, -30)], seed + 7, 1.0, moss=0.35, soot=0.12)
    out.c = np.clip(out.c * 1.35, 0, 1)  # 달을 등진 겉이라 밝은 돌로 짓는다
    return out


def head():
    """부러진 기둥의 머리 45도. 띠돌 밑으로 부러진 갈비홍예의 밑동이 뻗었다. 윗면이 0이고 반지름 5다."""
    m = []
    for y, r, h in ((-0.62, 5.10, 0.42), (-1.02, 5.26, 0.34)):
        for k in range(3):
            m.append(b.hung(stone(2 * math.pi * r / 24 - 0.02, h, 0.6, 60, 0.03, 0.12, 6), -15 + 15 * k, y, r - 0.22))
    # 바깥으로 휘어 오르다 부러진 홍예
    for k in range(4):
        q = math.radians(62 - 11 * k)
        x, y = 5.0 + 2.6 * (1 - math.sin(q)) + 0.12, -2.9 + 2.6 * math.cos(q) * 1.05
        m.append(stone(0.62, 0.54, 0.60, 60, 0.03, 0.12, 6).spin(math.degrees(q) - 90, "z").move(x, y, 0))
    m.append(stone(0.8, 0.5, 0.9, 60).move(5.1, -2.15, 0))
    return finish([well.stained(join(m), 7093, -30)], 7090, 0.5, moss=0.5, soot=0.1)


def top():
    """기둥 꼭대기의 헌 돌바닥. 반지름 5이고 가장자리가 이가 빠졌다."""
    m, r0 = [drum([(0.0, 1.18), (0.32, 1.18), (0.345, 1.14), (0.35, 0.0)], 24).move(0, -0.36, 0).tint(0.8)], 1.2
    for r1, n in ((2.55, 10), (3.80, 17), (5.02, 23)):
        turn = g.dice.uniform(0, 1)
        for k in range(n):
            edge = r1 + (g.dice.uniform(-0.16, 0.12) if n == 23 else 0)
            t = stone(2 * math.pi * edge / n * 0.99, 0.34, edge - r0 - 0.015, 46, 0.012, 0.05, 6)
            t.p[..., 0] *= ((r0 + edge) / 2 - t.p[..., 2]) / edge
            m.append(t.move(0, -0.175 + g.dice.uniform(-0.012, 0.004), -(r0 + edge) / 2).spin(360 * (k + turn) / n))
        r0 = r1
    return join([finish(m, 7100, 0.6, 10, moss=0.6, soot=0.12), drum([(0, 4.75), (0.02, 0.01)], 24, "Rubble").move(0, -0.12, 0).tint(0.3)])


def tread():
    """층계의 디딤돌 한 장. 윗면의 가운데가 원점이고 z가 가는 쪽이다. 폭 3.2, 깊이 0.62."""
    m = [stone(w, 0.30, 0.64, 60, 0.02, 0.07, 6).move(x, -0.15, g.dice.uniform(-0.01, 0.01)) for x, w in ((-0.86, 1.46), (0.74, 1.72))]
    return finish(m, 7110, 0.35, 10, moss=0.5, soot=0.1)


def plinth():
    """층계를 받친 돌벽 한 토막. 윗면의 가운데가 원점이고 z가 가는 쪽이다. 폭 3에 길이 2.1, 밑으로 19 내려간다."""
    p = np.array([(1.42, 1.06), (1.42, -1.06), (-1.42, -1.06), (-1.42, 1.06), (1.42, 1.06)])
    m = []
    for k in range(4):
        a, c = p[k], p[k + 1]
        n = max(3, round(np.linalg.norm(c - a) / 0.8) + 1)
        way = np.array((1.0, 0)) if k == 0 else np.array((0, -1.0)) if k == 1 else np.array((-1.0, 0)) if k == 2 else np.array((0, 1.0))
        line = np.stack([np.linspace(a[i], c[i], n) for i in (0, 1)], 1)
        if (line[-1] - line[0]) @ (way[1], -way[0]) < 0:  # 바깥에서 볼 때 왼쪽에서 오른쪽으로
            line = line[::-1]
        m.append(loft.clad((line, np.tile(way, (n, 1))), -19.0, lambda s: -0.05, None, (), (0.5, 0.85), (0.7, 1.6), (0.0, 0.07)))
    return join([finish([well.stained(join(m), 7123, -16)], 7120, 1.4, 8, moss=0.4, soot=0.1), fill(2.7, 18.9, 2.0).move(0, -9.6, 0).tint(0.3)])


def slab():
    """뿌리가 든 돌. 부러져 떨어진 층계참이다. 윗면의 가운데가 원점이고 한 변이 3.4다."""
    m, z = [], -1.72
    for k, d in enumerate((0.80, 0.92, 0.84, 0.88)):
        cuts = [-1.72, *sorted(g.dice.uniform(-0.9, 0.9, 2 if k % 2 else 1)), 1.72]
        for x0, x1 in zip(cuts, cuts[1:]):
            m.append(stone(x1 - x0 - 0.012, 0.36, d - 0.012, 60, 0.018, 0.07, 6).move((x0 + x1) / 2, -0.185 + g.dice.uniform(-0.010, 0.004), z + d / 2))
        z += d
    # 밑에 물린 막돌. 아래로 갈수록 좁다
    for y, half, n in ((-0.62, 1.55, 14), (-1.05, 1.25, 11), (-1.48, 0.8, 7)):
        for k in range(n):
            q = 2 * math.pi * (k + g.dice.uniform(0, 0.4)) / n
            far = half / max(abs(math.cos(q)), abs(math.sin(q))) ** 0.6
            m.append(stone(g.dice.uniform(0.6, 0.95), 0.46, g.dice.uniform(0.6, 0.9), 40, 0.04, 0.14, 7, "Rubble" if k % 3 == 0 else None).spin(math.degrees(q) + 90).move(far * 0.80 * math.cos(q), y, -far * 0.80 * math.sin(q)))
        m.append(fill(half * 1.5, 0.46, half * 1.5).move(0, y, 0).tint(0.4))
    # 돌을 움켜쥔 뿌리. 밑에서 모여 옆구리를 타고 윗면의 가장자리에 걸렸다
    for k, q in enumerate(np.radians((12, 58, 101, 160, 205, 248, 292, 335))):
        far = 1.72 / max(abs(math.cos(q)), abs(math.sin(q)))
        d = np.array((math.cos(q), 0, -math.sin(q)))
        s = np.array((d[2], 0, -d[0])) * g.dice.uniform(-0.25, 0.25)
        path = [d * 0.15 + (0, -1.95, 0), d * 0.85 + s + (0, -1.72, 0), d * (far * 0.88) + s * 0.4 + (0, -1.15, 0), d * (far + 0.10) - s + (0, -0.66, 0), d * (far + 0.10) + s + (0, -0.26, 0), d * (far - 0.02) + s + (0, 0.03, 0), d * (far - 0.45) - s + (0, 0.035, 0), d * (far - 0.75) + (0, -0.02, 0)]
        fine = np.linspace(0, len(path) - 1, 15)
        path = np.stack([np.interp(fine, range(len(path)), np.array(path)[:, i]) for i in range(3)], 1)
        m.append(tube(path, 0.17, 0.045, 7, k))
    return finish(m, 7130, 0.8, 10, moss=0.5, soot=0.05)


def root(kind):
    """뿌리 한 토막. y로 0에서 1까지, 굵기 1(반지름)이다. 게임이 이어 붙인다."""
    y = np.linspace(-0.06, 1.06, 5)
    m = tube(np.stack([0 * y, y, 0 * y], 1), 1.0, 1.0, 8, 5 * kind)
    m.u[..., 0] *= 0.2
    return m.tint(0.8 + 0.1 * kind)


def creep():
    """둘째 기둥의 옆구리를 덮은 뿌리. 가운데가 각 0이고 반지름 4.6에 붙었다. 윗면이 0이고 밑으로 갈수록 굵다."""
    m = []
    for k in range(17):
        a, wide = g.dice.uniform(-44, 44), g.dice.uniform(0.07, 0.20)
        low, high = g.dice.uniform(-15, -9), g.dice.uniform(-4.2, -0.6)
        n = round((high - low) / 0.75)
        path, drift = [], -a * g.dice.uniform(0.2, 0.9) / n
        for i in range(n + 1):
            path.append(at(4.62 + wide * 0.5 + 0.10 * g.dice.random(), a, low + (high - low) * i / n))
            a += drift + g.dice.normal(0, 2.2)
        m.append(tube(path, wide, wide * 0.25, 6, k))
    # 가지가 갈라져 옆으로 긴다
    for k in range(16):
        a, y = g.dice.uniform(-34, 34), g.dice.uniform(-10, -2)
        side, path = g.dice.choice((-1, 1)), []
        for i in range(7):
            path.append(at(4.66 + 0.05 * g.dice.random(), a, y))
            a, y = a + side * g.dice.uniform(3, 7), y + g.dice.uniform(-0.1, 0.5)
        m.append(tube(path, 0.07, 0.02, 5, k))
    return finish(m, 7140, 0.8, 8, moss=0.5, soot=0.0)


def gable():
    """장미창을 품은 동쪽 머리의 벽. 둥근 창 자리와 문이 뚫렸고 꼭대기는 허물어졌다."""
    x0, x1, high = GABLE
    y, r = EYE
    dx, half, spring = DOOR
    path = lambda n: (np.stack([np.linspace(x0, x1, n), np.zeros(n)], 1), np.tile((0.0, 1.0), (n, 1)))
    ragged = lambda s: high - 0.4 - 1.5 * abs(math.sin(s * 0.42 + 0.4)) - 5.2 * ease(12.4, 19.0, s) - 4.0 * ease(5.0, 0.0, s) - 0.35 * math.sin(s * 3.1)
    p = path(25)
    round_ = lambda q: math.sqrt(max(r * r - (q - y) ** 2, 0.0))
    arch = lambda q: half + 0.36 if q < spring else math.sqrt(max((half + 0.40) ** 2 - (q - spring) ** 2, 0))
    holes = [(-x0, round_, y - r, y + r), (dx - x0, arch, -0.1, spring + half + 0.4)]
    # 속벽에 뚫는 자리는 단마다의 네모다
    slices = [(-x0 - round_(q) - 0.05, -x0 + round_(q) + 0.05, q - 0.25, q + 0.25, 0) for q in np.arange(y - r + 0.25, y + r, 0.5)]
    slices.append((dx - x0 - half - 0.1, dx - x0 + half + 0.1, 0.0, spring + half, 0))
    m = wall(p, -4.0, lambda s: float(ragged(s)), 7200, worn(7203, 0.42), holes, slices, 1.6)
    v.STONE, v.COURSE = 1.0, 0.8
    m.append(g.core(path(20), -33.0, lambda s: -4.0, 7204, 1.6, 0))
    m.append(loft.clad(p, -33.0, lambda s: -4.0, worn(7205, 0.4), (), (0.6, 0.95), (0.9, 2.2), (0.0, 0.08)))
    # 창 둘레로 깊이 파고든 홍예돌 두 겹
    for n, r0, wide, z, deep in ((34, r - 0.14, 0.62, -0.34, 0.80), (30, r + 0.42, 0.40, -0.06, 0.40)):
        for k in range(n):
            q = 2 * math.pi * (k + 0.5) / n
            mid = r0 + wide / 2
            t = stone(2 * math.pi * mid / n - 0.012, wide, deep, 40, 0.02, 0.06, 5)
            t.p[..., 0] *= (mid + t.p[..., 1]) / mid
            m.append(t.spin(math.degrees(q) - 90, "z").move(mid * math.cos(q), y + mid * math.sin(q), z))
    m.append(framed(well.flat_path(12), 12 + dx, 0.0, half, spring, 50))
    # 벽 밑을 두른 띠돌과 버팀기둥
    m += [stone(1.18, 0.40, 0.55, 40).move(x, -4.0, 0.05) for x in np.arange(x0 + 0.6, x1, 1.2)]
    for x, tall in ((x0 + 0.75, 6.5), (x1 - 0.75, 4.0)):
        q = -33.0
        while q < tall:
            h = g.dice.uniform(0.75, 1.2)
            d = 1.5 if q < -10 else 1.1 if q < -1.5 else 0.45
            m.append(stone(1.5, h - 0.02, d, 26, 0.03, 0.12, 5).move(x, q + h / 2, d / 2 - 0.05))
            q += h
    # 문 위의 벽을 지나는 도르래 셋
    for x, up in PULLEYS:
        m += [block(0.14, 0.20, 0.75, "Iron").move(x, up + 0.24, 0.30), ring(-0.05, 0.05, 0.06, 0.24, sides=20).spin(90 if up < 5 else 0).move(x, up, 0.50)]
        m += [block(0.03, 0.40, 0.10, "Iron").move(x + s * 0.10, up + 0.06, 0.50) for s in (-1, 1)]
    return finish([well.stained(join(m), 7207, -40)], 7210, 2.2, 8, moss=0.3, soot=0.12)


PULLEYS = ((-4.45, 9.75), (-6.05, 6.3), (-8.2, 6.3))  # `game/src/glass/rose.rs`의 `PULLEYS`


def ledge():
    """창 앞의 벽 길과 문 속의 바닥. 벽에 박은 까치돌이 받친다. 원점은 길의 한가운데인 x -3.5다."""
    x0, x1, wide = -10.6, 3.6, 3.4
    m, z = [], -0.1
    for d in (0.86, 0.95, 0.85, 0.84):
        x = x0
        while x < x1 - 0.05:
            w = g.dice.uniform(0.9, 1.6)
            w = x1 - x if x1 - x - w < 0.6 else w
            m.append(stone(w - 0.012, 0.34, d - 0.012, 40, 0.014, 0.05, 6).move(x + w / 2, -0.175 + g.dice.uniform(-0.012, 0.004), z + d / 2))
            x += w
        z += d
    for k in range(4):
        m += [stone(1.78, 0.34, 0.86, 40, 0.014, 0.05, 6).move(DOOR[0] + s * 0.9, -0.175, -0.52 - 0.87 * k) for s in (-1, 1)]
    for x in np.arange(x0 + 0.7, x1, 2.13):
        for k, long in enumerate((3.1, 2.2, 1.3)):
            m.append(stone(0.62, 0.50, long, 50, 0.04, 0.14, 7).move(x, -0.60 - 0.50 * k, long / 2 - 0.1))
    m.append(fill(x1 - x0 - 0.2, 0.10, wide - 0.2).move((x0 + x1) / 2, -0.34, wide / 2).tint(0.35))
    return finish([well.stained(join(m).move(3.5, 0, 0), 7223, -30)], 7220, 1.1, 10, moss=0.5, soot=0.12)


def bridge():
    """셋째 기둥에서 벽 길로 건너는 홍예다리. 원점은 벽 쪽 끝의 윗면이고 +z로 4.7 간다. 폭 3.4."""
    long, half = 4.7, 1.72
    m, z = [], -0.02
    for d in (0.78, 0.80, 0.76, 0.82, 0.78, 0.78):
        cut = g.dice.uniform(-0.6, 0.6)
        m += [stone(w - 0.012, 0.30, d - 0.012, 44, 0.014, 0.06, 6).move(x, -0.155 + g.dice.uniform(-0.012, 0.003), z + d / 2) for x, w in (((-half + cut) / 2, half + cut), ((half + cut) / 2, half - cut))]
        z += d
    n = 11
    for k in range(n):
        q = math.radians(28 + 124 * (k + 0.5) / n)
        c = np.array((long / 2 - 2.72 * math.cos(q), -3.42 + 2.72 * math.sin(q)))
        for x in (-1.12, 0, 1.12):
            m.append(stone(1.10, 0.50, 0.50, 40, 0.03, 0.10, 6).spin(math.degrees(q) - 90, "x").move(x, c[1], c[0]))
    return finish([well.stained(join(m), 7233, -30)], 7230, 0.6, 10, moss=0.5, soot=0.1)


def lancet():
    """달빛이 드는 창벽. 원점은 바닥(y)과 빛이 지나는 자리의 x다. 앞면이 z 0.5이고 뒤도 같다. `sim`의 `PANEL`이 두 끝이다."""
    x0, x1, half, sill, spring = -3.6, 2.4, 0.85, 2.0, 4.6
    m = []
    path = (np.stack([np.linspace(x0, x1, 9), np.full(9, 0.5)], 1), np.tile((0.0, 1.0), (9, 1)))
    top = lambda s: 9.2 - 2.6 * ease(3.6, 6.0, s) - 1.6 * ease(1.2, 0.0, s) + 0.4 * math.sin(s * 2.7)
    arch = lambda q: half + 0.30 if q < spring else max((half + 0.34) * (1 - ((q - spring) / 1.75) ** 1.6), 0.02)
    for turn in (0, 180):
        s = -x0 if turn == 0 else x1
        up = top if turn == 0 else lambda k: top(x1 - x0 - k)
        own = path if turn == 0 else (np.stack([np.linspace(-x1, -x0, 9), np.full(9, 0.5)], 1), path[1])
        deep = [(s - half - 0.1, s + half + 0.1, sill - 0.2, spring + 0.9, 0)]
        m += [part.spin(turn) for part in wall(own, -27.8, up, 7300 + turn, worn(7303 + turn, 0.25), [(s, arch, sill, spring + 1.75)], deep, 0.5, (0.42, 0.75), (0.7, 1.7))]
    # 두 끝의 귓돌
    for x in (x0 + 0.05, x1 - 0.05):
        y = -27.8
        while y < top(x - x0) - 0.4:
            h = g.dice.uniform(0.6, 0.95)
            m.append(stone(g.dice.uniform(0.6, 0.95), h - 0.015, 1.12, 26, 0.03, 0.12, 6).move(x - math.copysign(0.2, x), y + h / 2, 0))
            y += h
    # 뾰족한 홍예의 테와 부러진 가운데 창살
    for s in (-1, 1):
        y = sill
        while y < spring:
            h = min(g.dice.uniform(0.4, 0.6), spring - y + 0.01)
            m.append(stone(0.36, h - 0.012, 1.16, 40).move(s * (half + 0.14), y + h / 2, 0))
            y += h
        for k in range(5):
            t = (k + 0.5) / 5
            q = t * 1.08
            r = half * 2.0
            x, up = half - r + r * math.cos(q) + 0.12, spring + r * math.sin(q)
            m.append(stone(0.38, 0.36, 1.16, 40).spin(s * math.degrees(q), "z").move(s * x, up, 0))
    m.append(stone(2 * half + 0.9, 0.30, 1.3, 60).move(0, sill - 0.14, 0))
    m += [stone(0.16, 0.7, 0.30, 40, 0.02, 0.06).move(0.28, sill + 0.34, 0), stone(0.16, 0.8, 0.30, 40, 0.02, 0.06).spin(14, "z").move(-0.1, spring + 1.0, 0)]
    return finish([well.stained(join(m), 7313, -40)], 7310, 2.2, 8, moss=0.35, soot=0.1)


def arcade():
    """무너진 옆 통로의 벽 한 칸. 폭 10에 높이 27, 밑이 0이다. 큰 뾰족 홍예 하나와 그 위의 창 둘이 비었다. 앞뒤가 있다."""
    half, m = 5.0, []
    top = lambda s: 25.6 - 6.5 * ease(4.0, 9.4, s) + 0.7 * math.sin(s * 1.9) - 2.0 * ease(1.4, 0.0, s)
    point = lambda a, low, high: lambda q: a if q < low else max(a * (1 - ((q - low) / (high - low)) ** 1.7), 0.02)
    big, small = point(3.3, 8.0, 14.0), point(0.95, 19.2, 21.4)
    for turn in (0, 180):
        side = 1 if turn == 0 else -1
        up = top if turn == 0 else lambda k: top(2 * half - k)
        path = (np.stack([np.linspace(-half, half, 13), np.full(13, 0.7)], 1), np.tile((0.0, 1.0), (13, 1)))
        s = [half + side * x for x in (0.0, -2.0, 2.0)]
        holes = [(s[0], big, -0.1, 14.0), (s[1], small, 16.6, 21.4), (s[2], small, 16.6, 21.4)]
        deep = [(s[0] - big(q) + 0.05, s[0] + big(q) - 0.05, q - 0.25, q + 0.25, 0) for q in np.arange(0.25, 14.0, 0.5) if big(q) > 0.5]
        deep += [(k - 0.9, k + 0.9, 16.5, 20.4, 0) for k in s[1:]]
        m += [part.spin(turn) for part in wall(path, 0.0, up, 7400 + turn, worn(7403 + turn, 0.2), holes, deep, 0.7, (0.55, 0.95), (0.8, 2.2))]
    n = 12
    for s in (-1, 1):
        y = 0.0
        while y < 8.0:
            h = g.dice.uniform(0.7, 1.1)
            m.append(stone(0.62, h - 0.015, 1.6, 26, 0.03, 0.12).move(s * 3.45, y + h / 2, 0))
            y += h
        for k in range(n):
            q = 8.0 + 6.0 * (k + 0.5) / n
            x = big(q)
            lean = math.degrees(math.atan2(big(q - 0.2) - big(q + 0.2), 0.4))
            m.append(stone(0.60, 0.80, 1.6, 26, 0.03, 0.10).spin(s * lean, "z").move(s * (x + 0.15), q, 0))
    return finish([well.stained(join(m), 7413, 2)], 7410, 1.6, 8, moss=0.4, soot=0.1)


def heap():
    """허물어진 기둥과 벽의 돌무더기. 반지름 3쯤이고 밑이 0이다. 무너진 기둥 토막이 섞였다."""
    m = []
    for k in range(34):
        q, r = g.dice.uniform(0, 2 * math.pi), 3.2 * g.dice.random() ** 0.7
        s = g.dice.uniform(0.5, 1.15)
        t = stone(s * 1.3, s * 0.7, s * 0.9, 26, 0.04, 0.16, 6)
        t = t.spin(g.dice.uniform(-35, 35), "x").spin(g.dice.uniform(-35, 35), "z").spin(g.dice.uniform(0, 360))
        m.append(t.move(r * math.cos(q), 1.15 * (1 - r / 3.4) + 0.15, r * math.sin(q)))
    m.append(drum([(0, 0.01), (0, 0.62), (0.05, 0.66), (1.5, 0.66), (1.55, 0.60), (1.55, 0.01)], 14).spin(78, "x").spin(38).move(1.4, 0.8, 0.8))
    m.append(drum([(0, 3.3), (0.9, 1.2), (1.15, 0.01)], 16, "Rubble").tint(0.5))
    return finish([well.stained(join(m), 7423, 2)], 7420, 0.8, 8, moss=0.9, soot=0.05)


RINGS = ((0, 1), (1, 5), (5, 9), (9, 16), (16, 18))  # `glass.stained`가 적은 꽃잎 조각의 차례. 가운데에서 가장자리로 다섯 겹이다


def panes(ring_):
    """장미창 유리의 한 겹. 반지름 1이다."""
    low, high = RINGS[ring_]
    pieces = glass.rose()[0]
    picked = [k for k in range(len(pieces)) if low <= k % 18 < high]
    return glass.glazed([pieces[k] for k in picked], 9, 1.0, lambda n: np.clip(glass.stained(picked[n]) * 1.15, 0, 1))


def leaf(side):
    """꽃잎 반쪽을 덮은 덧창 한 짝. 원점이 창의 가운데이고 돌쩌귀가 x축(꽃잎 사이의 돌살)이다. `side`가 1이면 돌쩌귀의 왼쪽(+y)을, -1이면 오른쪽을 덮는다. 실제 크기다."""
    r0, r1, wide = 1.02, 3.98, math.tan(math.radians(14.2))
    m = []
    cuts = np.linspace(0.0, 1.0, 5)
    for k, (t0, t1) in enumerate(zip(cuts, cuts[1:])):
        # 널은 바퀴살을 따라 길고, 가운데로 갈수록 좁다
        a0, a1 = t0 * wide, t1 * wide
        gap, end = 0.012, r1 - 0.85 * (1 - (t0 + t1) / 2) ** 2 - g.dice.uniform(0.0, 0.05)  # 끝이 꽃잎처럼 둥글다
        if k == 2 and side > 0:
            end = 3.1  # 삭아 부러진 널. 꺼진 유리가 비친다
        quad = [(r0, r0 * a0 + gap), (end, end * a0 + gap), (end, end * a1 - gap), (r0, r0 * a1 - gap)]
        t = block(1, 1, 0.055, "Dark" if k % 3 == 1 else "Oak")
        u, w = t.p[..., 0] + 0.5, t.p[..., 1] + 0.5
        q = np.array(quad)
        t.p[..., 0] = (q[0, 0] * (1 - u) + q[1, 0] * u) * (1 - w) + (q[3, 0] * (1 - u) + q[2, 0] * u) * w
        t.p[..., 1] = (q[0, 1] * (1 - u) + q[1, 1] * u) * (1 - w) + (q[3, 1] * (1 - u) + q[2, 1] * u) * w
        t.u[..., 0] *= 0.3
        m.append(t.tint(g.dice.uniform(0.7, 1.0)))
    for r in (1.5, 2.6, 3.65):
        m.append(block(0.10, r * wide * 0.94, 0.025, "Iron").move(r, r * wide * 0.5, 0.04))
        m.append(ring(-0.09, 0.09, 0.02, 0.05, sides=10).spin(90).move(r, 0.0, 0.02))
    m.append(ring(-0.02, 0.02, 0.05, 0.08, sides=12).move(3.55, 3.55 * wide * 0.8, 0.09))
    out = join(m)
    if side < 0:
        out = v.Mesh(out.p[:, ::-1] * (1, -1, 1), out.n[:, ::-1] * (1, -1, 1), out.u[:, ::-1], out.m, out.c[:, ::-1])
    return finish([out], 7500 + side, 0.6, 10, moss=0.0, soot=0.4)


def roof():
    """창벽 뒤로 이어진 회랑의 슬레이트 지붕. 원점은 앞 처마의 가운데이고 용마루는 x를 따라 4.2 뒤, 3.0 위에 있다. 폭 22. 두 군데가 뚫렸다."""
    long, tilt = 5.4, math.degrees(math.atan2(3.0, 4.2))
    holes = ((-4.6, 2.2, 0.9), (6.8, 3.9, 0.7))
    # 뒤 비탈은 아무 데서도 보이지 않는다
    m = [v.join([v.slope("Slate", 22.0, long, holes, 0.95)] + v.boards(22.0, long, holes)).spin(tilt, "x").move(0, 3.0, -4.2)]
    # 처마 밑의 도리와, 이가 빠진 용마루
    m += [beam((x, -0.62, -0.35), (x + 4.5, -0.62, -0.35), 0.26, 0.30, "Oak", (0, 0, 1), 1) for x in np.arange(-11, 11, 4.4)]
    m += [block(0.60, 0.10, 0.34, "Slate").spin(g.dice.normal(0, 2)).move(x, 3.05 + g.dice.uniform(-0.02, 0.02), -4.2) for x in np.arange(-10.7, 10.9, 0.62) if g.dice.random() > 0.12]
    return finish(m, 7600, 3.0, 8, moss=0.35, soot=0.2)


def lantern():
    """벽에 박은 쇠팔에 매단 등. 원점이 벽이고 x가 밖이다. 불은 (0.62, -0.62)에 있다."""
    x = 0.62
    m = [g.rod((-0.15, 0, 0), (x + 0.06, 0, 0), 0.028), g.rod((-0.05, -0.50, 0), (0.48, -0.02, 0), 0.020), block(0.05, 0.80, 0.16, "Iron").move(0.0, -0.22, 0)]
    m += [g.rod((x, 0.0, 0), (x, -0.30, 0), 0.012), v.hoop(0.045, 0.012).move(x, -0.32, 0)]
    m += [block(0.34, 0.035, 0.34, "Iron").move(x, -0.42, 0), block(0.20, 0.07, 0.20, "Iron").move(x, -0.37, 0), block(0.30, 0.05, 0.30, "Iron").move(x, -0.86, 0)]
    m += [g.rod((x + a * 0.13, -0.42, c * 0.13), (x + a * 0.12, -0.86, c * 0.12), 0.012) for a in (-1, 1) for c in (-1, 1)]
    return finish(m, 7610, 0.4, 8, moss=0.0, soot=0.4)


MODELS = {
    "RosPier0": lambda: pier(0), "RosPier1": lambda: pier(1), "RosHead": head, "RosTop": top, "RosTread": tread, "RosPlinth": plinth,
    "RosSlab": slab, "RosRoot0": lambda: root(0), "RosRoot1": lambda: root(1), "RosCreep": creep,
    "RosGable": gable, "RosLedge": ledge, "RosBridge": bridge, "RosLancet": lancet, "RosArcade": arcade, "RosHeap": heap,
    "RosPanes0": lambda: panes(0), "RosPanes1": lambda: panes(1), "RosPanes2": lambda: panes(2), "RosPanes3": lambda: panes(3), "RosPanes4": lambda: panes(4),
    "RosLeafL": lambda: leaf(1), "RosLeafR": lambda: leaf(-1),
    "RosRoof": roof, "RosLantern": lantern,
}

if __name__ == "__main__":
    glass.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
