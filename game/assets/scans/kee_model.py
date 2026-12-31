"""옛 성의 방3 "모형 성"에만 있는 것: 그렝이가 회칠한 피나무로 깎은 9분의 1 모형과, 그것이 놓인 도면실.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/kee_model.py -- game/assets/scans/kee_model.glb [이름,이름]

- 연장은 `keep.py`의 것이고 그림은 `keep.glb`의 것을 함께 쓴다. 새 이름은 `Mod`로 시작한다.
- 모형에 드는 것(`ModTray`부터 `ModTower`까지)은 속을 걷는 사람의 치수로 지었다. 게임이 그대로 한 번, 9분의 1로 두 탁자에 한 번씩 그린다.
  모형 성의 가운데가 원점이고, 결과 붓 자국이 크게 보이게 그림을 늘여 입힌다(`big`).
- 도면실의 것은 가운데가 원점이고 벽 한 칸은 0도에 섰다. 게임이 돌려 세우고, 아홉 배로 키워 모형을 두른 거인의 방으로도 쓴다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import keep  # noqa: E402
from keep import b, beam, block, ease, g, join, loft, noise, quads, smooth, v, well  # noqa: E402

TAU = math.tau
# `sim::heart::model`의 WALLS, SLIDERS와 같다. 모형 성의 가운데에서 잰다.
WALLS = [((-27, -18), (-27, 18), 0), ((27, -18), (27, 18), 8.5), ((-27, -18), (27, -18), None), ((-27, 18), (27, 18), None),
         ((-9, -18), (-9, 18), 0), ((9, -18), (9, 18), -8.5), ((-9, -5), (9, -5), -1), ((9, 2), (27, 2), 14.25)]
SLIDERS = [((-10.3, 0), (0, 8)), ((-1, -3.7), (6.7, 0)), ((7.7, -8.5), (0, -6.3)), ((14.25, 0.7), (7.75, 0)), ((25.7, 8.5), (0, 6.3))]
CUT, THICK, GAP = 2.2, 0.6, 1.8
TIERS = (4.5, 9.0, 14.4)  # `sim::keep::TIERS`
R, HIGH = 14.0, 10.5  # 도면실의 반지름과 벽의 높이
CREAM, RED, PENCIL = (0.98, 0.90, 0.74), (0.42, 0.10, 0.06), (0.16, 0.13, 0.12)


def big(m, k=3.2):
    """그림을 `k`배로 늘인다. 작은 모형을 코앞에서 보는 것처럼 결이 굵다."""
    m.u = m.u / k
    return m


def line(points, wide, tone, y=0.03):
    """바닥에 그은 금. 점은 (x, z)다."""
    out = []
    for (x0, z0), (x1, z1) in zip(points, points[1:]):
        d = np.array((x1 - x0, z1 - z0), float)
        n = np.array((d[1], -d[0])) / np.linalg.norm(d) * wide / 2
        q = quads([(x0 - n[0], y, z0 - n[1]), (x1 - n[0], y, z1 - n[1]), (x1 + n[0], y, z1 + n[1]), (x0 + n[0], y, z0 + n[1])], [(0, 1, 2, 3)], "Iron", np.zeros((4, 2)))
        if q.n[0, 0, 1] < 0:
            q = v.Mesh(q.p[:, ::-1], -q.n[:, ::-1], q.u[:, ::-1], q.m)
        q.m[:] = keep.BARE
        out.append(q.tint(*tone))
    return out


def ring(r, a0, a1, wide, tone, y=0.03, x=0.0, z=0.0, step=8):
    q = np.radians(np.arange(a0, a1 + 0.1, step))
    return line([(x + r * math.cos(k), z + r * math.sin(k)) for k in q], wide, tone, y)


def lift(m, frame, at):
    return m.turn(np.array(frame, float).T, at)


# --- 모형 성 ---------------------------------------------------------------------

def tray():
    """모형의 바닥. 넓은 피나무 널을 아교로 이어 붙이고 벽의 자리를 먹과 붉은 분으로 그었다. 연장이 미끄러지는 쇠 레일도 여기 박혔다."""
    m, z = [], -18.3
    while z < 18.2:
        w = min(g.dice.uniform(1.7, 2.6), 18.35 - z)
        x = -27.35
        while x < 27.3:
            long = min(g.dice.uniform(7, 15), 27.35 - x)
            if 27.35 - x - long < 3:
                long = 27.35 - x
            t = v.refine(block(long - 0.045, 0.5, w - 0.045, "Oak"), 1.5)
            t.p[..., 1] -= 0.10 * ease(w / 2 - 0.16, w / 2, np.abs(t.p[..., 2])) * (t.p[..., 1] > 0) * g.dice.uniform(0.2, 0.7)
            u = g.dice.uniform(0.70, 1.0)
            m.append(big(t, 2.6).move(x + long / 2, -0.25, z + w / 2).tint(u, u * 0.93, u * 0.80))
            x += long
        z += w
    m.append(block(54.6, 0.6, 36.5, "Dark").tint(0.25).move(0, -0.6, 0))
    for s in (-1, 1):  # 판의 테와 쇠모
        m += [big(block(55.6, 1.5, 0.6, "Dark"), 3).move(0, -0.77, s * 18.65), big(block(0.6, 1.5, 36.7, "Dark"), 3).move(s * 27.65, -0.77, 0)]
        m += [block(1.5, 1.6, 0.12, "Iron").move(s * 27.3, -0.77, t * 18.98) for t in (-1, 1)] + [block(0.12, 1.6, 1.5, "Iron").move(s * 28.0, -0.77, t * 18.3) for t in (-1, 1)]
    out = [b.sooty(join(m), 9001, 0, 0.35)]
    n = g.solid_noise(out[0].p, 0.23, 9002) + 0.5 * g.solid_noise(out[0].p, 0.9, 9003)
    g.blend(out[0], ease(0.25, 0.9, n) * 0.6, (0.50, 0.40, 0.28))  # 아교가 배어 번진 데
    ink = []
    for (ax, az), (bx, bz), _ in WALLS:  # 벽의 자리를 먼저 그은 금. 모서리를 지나쳐 엇갈린다
        for s in (-1, 1):
            o = s * 0.52
            ink += line([(ax + o, az - 1.2), (bx + o, bz + 1.2)] if ax == bx else [(ax - 1.2, az + o), (bx + 1.2, bz + o)], 0.05, PENCIL)
    for k, ((x, z), (wx, wz)) in enumerate(SLIDERS):
        long = np.array((x, z)) + (wx, wz)
        ink += ring(2.4, 20 * k, 20 * k + 230, 0.05, RED, 0.032, *(long))
        ink += line([(long[0] - 0.7, long[1] - 0.7), (long[0] + 0.7, long[1] + 0.7)], 0.07, RED) + line([(long[0] - 0.7, long[1] + 0.7), (long[0] + 0.7, long[1] - 0.7)], 0.07, RED)
        way = np.array((1.0, 0) if wz == 0 else (0, 1.0))
        end = [(np.array((x, z)) + way * s * 2.6 + (np.array((wx, wz)) if s * (wx + wz) > 0 else 0)) for s in (-1, 1)]
        middle, total = (end[0] + end[1]) / 2, np.abs(end[1] - end[0]).sum()
        for s in (-1, 1):  # 레일 한 쌍과 닳은 홈
            size = (total + 0.6, 0.07, 0.17) if wz == 0 else (0.17, 0.07, total + 0.6)
            side = np.array((0, 1.0) if wz == 0 else (1.0, 0)) * s * 0.72
            out.append(block(*size, "Iron").tint(0.9).move(middle[0] + side[0], 0.03, middle[1] + side[1]))
            for t in np.arange(-total / 2, total / 2 + 0.1, 1.3):
                p = middle + side * 1.22 + way * t
                out.append(block(0.16, 0.09, 0.16, "Iron").spin(45).move(p[0], 0.04, p[1]))
        for e, s in zip(end, (-1, 1)):  # 멈춤 쇠
            p = e + way * s * 0.35
            out.append(block(*((0.22, 0.30, 1.75) if wz == 0 else (1.75, 0.30, 0.22)), "Iron").tint(0.8).move(p[0], 0.14, p[1]))
    for r in (5.4, 6.8, 9.6):
        ink += ring(r, -60, 60, 0.04, PENCIL, 0.03, -27, 0)
    ink += line([(-27, 0), (27, 0)], 0.035, RED) + line([(0, -18), (0, 18)], 0.035, RED)
    return join(out + ink)


def pieces():
    """벽을 문틈에서 나눈 도막. (처음, 끝, 문설주가 서는 끝들)"""
    for (ax, az), (bx, bz), gap in WALLS:
        a, c, k = np.array((ax, az), float), np.array((bx, bz), float), int(ax == bx)
        if gap is None:
            yield a, c, k, (False, False)
            continue
        for lo, hi, ends in ((a[k], gap - GAP, (False, True)), (gap + GAP, c[k], (True, False))):
            p, q = a.copy(), c.copy()
            p[k], q[k] = lo, hi
            yield p, q, k, ends


def walls():
    """허리 높이에서 자른 성의 벽. 속은 나무이고 겉에 돌의 줄눈을 새겨 회를 입혔다. 자른 낯에는 도면처럼 붉은 분을 칠하고 빗금을 그었다. 분은 거의 닳았다."""
    m = []
    for p, q, k, ends in pieces():
        long = np.linalg.norm(q - p)
        way = (q - p) / np.linalg.norm(q - p)
        out_ = np.array((way[1], -way[0]))
        mid = (p + q) / 2
        size = (long + THICK * 0.9, THICK - 0.14) if k == 0 else (THICK - 0.14, long + THICK * 0.9)
        m.append(big(v.refine(block(size[0] - (0.5 if any(ends) and k == 0 else 0), CUT - 0.04, size[1] - (0.5 if any(ends) and k == 1 else 0), "Dark"), 1.5)).tint(0.62, 0.50, 0.38).move(mid[0], CUT / 2 - 0.02, mid[1]))
        for s in (-1, 1):
            n = max(2, round(long / 0.6) + 1)
            t = np.linspace(-THICK / 2 if not ends[0] else 0, long + (THICK / 2 if not ends[1] else 0), n)[:, None]
            pts = p + way * t + out_ * s * (THICK / 2 - 0.03)
            path = (pts, np.tile(out_ * s, (n, 1)))
            if s < 0:
                path = (path[0][::-1], path[1][::-1])
            holes = [(c, lambda y: 0.42, 1.05, 9.0) for c in np.arange(3.4, long - 2.4, 5.2)]
            seed = int(g.dice.integers(1 << 20))
            face = loft.clad(path, 0.0, lambda s: CUT, lambda q: 0.85 + 0.62 * g.solid_noise(q, 0.45, seed), holes, (0.52, 0.76), (1.2, 2.5), (-0.01, 0.03))
            face.m[:] = v.SLOTS.index("Plaster")
            m.append(big(face, 2.2).tint(1.18, 1.12, 0.98))
            for c, half, _, _ in holes:  # 창의 속과 턱
                e = path[0][0] + (path[0][-1] - path[0][0]) / np.linalg.norm(path[0][-1] - path[0][0]) * c
                f = out_ * s
                m.append(big(block(1.0 if k == 0 else 0.5, 0.12, 0.5 if k == 0 else 1.0, "Plaster")).tint(*CREAM).move(e[0] - f[0] * 0.12, 1.0, e[1] - f[1] * 0.12))
        cap = block(long + (0 if any(ends) else THICK), 0.05, THICK + 0.02, "Oak") if k == 0 else block(THICK + 0.02, 0.05, long + (0 if any(ends) else THICK), "Oak")
        cap = v.refine(big(cap, 2), 1.2).tint(1.0, 0.74, 0.52)
        g.blend(cap, ease(0.1, 0.8, g.solid_noise(cap.p + (mid[0], 0, mid[1]), 0.8, 9010)) * 0.7, (0.80, 0.42, 0.32))  # 분이 짙게 남은 데
        m.append(cap.move(mid[0], CUT + 0.0, mid[1]))
        for t in np.arange(0.3, long - 0.2, 0.42):  # 자른 낯의 빗금
            c = p + way * t
            d = way * 0.22 + out_ * 0.24
            m += line([tuple(c - d), tuple(c + d)], 0.03, PENCIL, CUT + 0.032)
        foot = block(long, 0.16, THICK + 0.16, "Plaster") if k == 0 else block(THICK + 0.16, 0.16, long, "Plaster")
        m.append(big(v.refine(foot, 1.5)).tint(0.80, 0.72, 0.56).move(mid[0], 0.08, mid[1]))
    out = join(m)
    bare = out.m == keep.BARE
    own = out.c.copy()
    out = b.sooty(out, 9011, 0, 0.30)
    drip = g.solid_noise(out.p * (1, 0.10, 1), 1.4, 9012)
    g.blend(out, ease(0.25, 0.8, drip) * (np.abs(out.n[..., 1]) < 0.5) * 0.55, (0.62, 0.48, 0.30))
    g.blend(out, ease(0.55, 0.0, out.p[..., 1]) * 0.45, (0.55, 0.45, 0.33))
    out.c[bare] = own[bare]
    return out


def cords():
    """문틀과, 벽머리에 박은 긴 못과 못에 팽팽히 당겨 맨 석공의 붉은 실. 아직 쌓지 않은 벽의 높이를 실로 재어 두었다."""
    m, pins = [], set()
    for p, q, k, ends in pieces():
        way = (q - p) / np.linalg.norm(q - p)
        long = np.linalg.norm(q - p)
        spots = [0.0 if not ends[0] else 0.25, long if not ends[1] else long - 0.25]
        if long > 14:
            spots.insert(1, long / 2)
        at = [p + way * t for t in spots]
        for c in at:
            pins.add((round(float(c[0]), 2), round(float(c[1]), 2)))
        for y in (2.95, 3.75, 4.55):
            for c, d in zip(at, at[1:]):
                path = [(*(c + (d - c) * t), y - 0.10 * math.sin(math.pi * t)) for t in np.linspace(0, 1, 7)]
                m.append(loft.strings([[(x, y, z) for x, z, y in path]], 0.028, (1.0, 0.24, 0.16)))
    for x, z in pins:
        m.append(g.rod((x, 2.1, z), (x + g.dice.normal(0, 0.03), 4.8, z), 0.065).tint(0.9))
        m.append(b.turned([(4.76, 0.0), (4.76, 0.17), (4.86, 0.19), (4.92, 0.10), (4.93, 0.0)], "Iron", 10).move(x, 0, z))
        m += [loft.wrapped((x, y, z), (0, 1, 0), 0.085, 0.035, 1).tint(1.0, 0.26, 0.18) for y in (2.95, 3.75, 4.55)]
    for (ax, az), (bx, bz), gap in WALLS:  # 문틀
        if gap is None:
            continue
        k = int(ax == bx)
        put = lambda t, y: (ax, y, t) if k else (t, y, az)
        for s in (-1, 1):
            m.append(big(beam(put(gap + s * (GAP + 0.12), 0), put(gap + s * (GAP + 0.12), 3.72), 0.34, 0.74, "Oak", (1, 0, 0) if k else (0, 0, 1), 1), 2).tint(1.0, 0.86, 0.66))
        m.append(big(beam(put(gap - GAP - 0.55, 3.86), put(gap + GAP + 0.55, 3.86), 0.66, 0.34, "Oak", (0, 1, 0), 1), 2).tint(1.0, 0.86, 0.66))
    return join(m)


def sledge():
    """레일을 타는 썰매. 긴 쪽이 x다. 짐은 0.55 위에 실린다."""
    m = [big(beam((-2.6, 0.27, s * 0.72), (2.6, 0.27, s * 0.72), 0.30, 0.34, "Dark", detail=1), 2) for s in (-1, 1)]
    m += [block(5.1, 0.05, 0.22, "Iron").move(0, 0.085, s * 0.72) for s in (-1, 1)]
    return m + [big(beam((x, 0.48, -0.93), (x, 0.48, 0.93), 0.62, 0.12, "Oak", detail=0), 2).tint(g.dice.uniform(0.7, 1)) for x in np.linspace(-2.25, 2.25, 7)]


def laden(m, seed):
    return keep.finish(m, seed, 1.0, 10, moss=0.0, soot=0.25)


def centring():
    """홍예를 쌓을 때 밑을 받치는 나무 틀."""
    m, arch = sledge(), [(2.42 * math.cos(q), 1.15 + 2.42 * math.sin(q)) for q in np.linspace(0, math.pi, 15)]
    for z in (-0.82, 0.62):
        m.append(big(v.sweep(arch, 0.36, 0.20, "Oak"), 2).move(0, 0, z))
        zz = z + 0.10
        m += [big(beam(a, c, w, 0.16, "Oak", (0, 0, 1), 1), 2) for a, c, w in [((-2.5, 1.08, zz), (2.5, 1.08, zz), 0.34), ((0, 1.1, zz), (0, 3.5, zz), 0.30), ((-1.55, 1.2, zz), (-0.1, 2.6, zz), 0.24), ((1.55, 1.2, zz), (0.1, 2.6, zz), 0.24), ((-2.3, 0.55, zz), (-2.3, 1.2, zz), 0.3), ((2.3, 0.55, zz), (2.3, 1.2, zz), 0.3)]]
    for q in np.linspace(0.06, math.pi - 0.06, 19):  # 틀을 덮은 널
        c = np.array((math.cos(q), math.sin(q)))
        a = np.array((2.51 * c[0], 1.15 + 2.51 * c[1]))
        t = big(beam((*a, -0.92), (*a, 0.92), 0.36, 0.09, "Dark" if g.dice.random() < 0.3 else "Oak", (c[0], c[1], 0), 0), 2)
        m.append(t.tint(g.dice.uniform(0.7, 1.0)))
    m += [big(beam((x, 0.56, 0.0), (x, 1.05 + 2.2 * math.sqrt(max(1 - (x / 2.5) ** 2, 0)), 0.0), 0.5, 0.08, "Dark", (0, 0, 1), 0), 2).tint(0.55) for x in np.arange(-2.0, 2.1, 0.52)]
    m += [g.rod((x, 0.72, -0.95), (x, 0.72, 0.95), 0.07) for x in (-2.2, 2.2)]
    top = big(beam((0, 3.5, -0.7), (0, 4.35, -0.7), 0.24, 0.24, "Oak", (0, 0, 1), 0), 2)
    return laden(m + [top], 9020)


def wheel(r):
    out = [v.sweep([(r * math.cos(q), r * math.sin(q)) for q in np.linspace(0, TAU, 25)[:-1]], 0.17, 0.16, "Oak", True).move(0, 0, -0.08), v.hoop(r + 0.03, 0.05).scale(1, 1, 3)]
    out += [beam((0, 0, 0), (r * 0.95 * math.cos(q), r * 0.95 * math.sin(q), 0), 0.12, 0.10, "Oak", (0, 0, 1), 0) for q in np.arange(8) * TAU / 8]
    return big(join(out + [g.lathe([(-0.17, 0), (-0.17, 0.20), (0.17, 0.20), (0.17, 0)], "Iron", 12)]), 1.6)


def cart():
    """돌수레. 다듬은 돌을 싣고 썰매에 얹혔다."""
    m = sledge()
    for s in (-1, 1):
        m += [wheel(0.98).move(x, 1.52, s * 0.82) for x in (-1.25, 1.25)]
        m += [big(beam((-2.5, y, s * 0.62), (2.5, y, s * 0.62), 0.12, 0.42, "Oak", (0, 1, 0), 1), 2).tint(g.dice.uniform(0.75, 1)) for y in (1.95, 2.40)]
    m += [big(beam((x, 1.75, -0.62), (x, 1.75, 0.62), 0.5, 0.12, "Dark", detail=0), 2) for x in np.linspace(-2.2, 2.2, 9)]
    for y, high, spots in ((1.82, 0.95, (-1.7, 0.0, 1.65)), (2.78, 0.85, (-1.15, 0.65)), (3.62, 0.72, (-0.35,))):
        for x in spots:
            t = g.stone(g.dice.uniform(1.35, 1.6), high, 1.08, 90, 0.05, 0.16, 7).spin(g.dice.normal(0, 4)).move(x, y + high / 2, 0)
            m.append(big(t, 1.5).tint(1.05, 0.94, 0.74))
    m += [v.rope(v.curve([(x, 1.9, -0.72), (x, 3.3, -0.62), (x + 0.1, 3.72, 0), (x, 3.3, 0.62), (x, 1.9, 0.72)], 18), 0.05) for x in (-0.95, 0.75)]
    return laden(m, 9021)


def stack():
    """밧줄로 묶은 널 묶음."""
    m, y = sledge(), 0.62
    while y < 4.2:
        h = g.dice.uniform(0.17, 0.30)
        for z in (-0.46, 0.46):
            a = g.dice.uniform(-0.12, 0.12)
            t = big(beam((-2.5 + a, y + h / 2, z), (2.48 + a, y + h / 2, z + g.dice.normal(0, 0.03)), 0.90, h - 0.02, "Dark" if g.dice.random() < 0.25 else "Oak", detail=1), 2)
            u = g.dice.uniform(0.62, 1.0)
            m.append(t.tint(u, u * 0.92, u * 0.8))
        y += h
    for x in (-1.5, 1.5):
        m.append(v.rope([(x, 0.62, -0.95), (x, 2.4, -0.97), (x, y + 0.02, -0.92), (x, y + 0.07, 0), (x, y + 0.02, 0.92), (x, 2.4, 0.97), (x, 0.62, 0.95)], 0.065, True))
        m.append(loft.wrapped((x, y + 0.08, 0.1), (0, 0, 1), 0.13, 0.05, 4))
    return laden(m, 9022)


def cask(h, r):
    out = []
    for k in range(14):
        q = TAU * (k + 0.5) / 14
        rows = [(0, 0.86), (h * 0.5, 1.0), (h, 0.86)]
        for (y0, s0), (y1, s1) in zip(rows, rows[1:]):
            out.append(beam((r * s0 * math.cos(q), y0, r * s0 * math.sin(q)), (r * s1 * math.cos(q), y1, r * s1 * math.sin(q)), TAU * r / 14 * 0.98, 0.10, "Oak", (math.cos(q), 0, math.sin(q)), 0).tint(0.7 + 0.3 * ((k * 5) % 7) / 7))
    out += [v.hoop(r * s + 0.07, 0.10).spin(90, "x").move(0, y, 0) for y, s in ((h * 0.12, 0.90), (h * 0.40, 0.99), (h * 0.64, 0.99), (h * 0.90, 0.90))]
    lime = b.turned([(0, 0), (0, r * 0.8), (h * 0.90, r * 0.84), (h * 0.95, r * 0.5), (h * 0.98, 0)], "Plaster", 14).tint(1.0, 0.98, 0.9)
    return join(out + [lime])


def tub():
    """석회통 셋과 그 위에 얹은 석회 자루, 흙손."""
    m = sledge() + [big(cask(2.55, 0.80), 1.6).move(x, 0.56, 0.0) for x in (-1.72, 0.0, 1.72)]
    for x, t in ((-0.86, 8), (0.86, -6)):
        s = v.refine(block(1.55, 0.78, 1.1, "Canvas"), 0.3)
        s.p *= 1 - 0.30 * (np.abs(s.p) / (0.78, 0.39, 0.55)).clip(0, 1)[..., [1, 2, 0]] ** 3
        m.append(big(smooth(s, 80), 1.5).spin(t).move(x, 3.48, 0).tint(0.95, 0.90, 0.78))
    m += [big(beam((-2.3, 3.14, z), (2.3, 3.14, z), 0.55, 0.09, "Oak", detail=0), 2) for z in (-0.35, 0.35)]
    m += [block(0.9, 0.03, 0.42, "Iron").spin(20).move(0.1, 3.92, 0.1), g.rod((0.4, 3.95, 0.2), (1.1, 4.22, 0.45), 0.075, "Oak")]
    drips = [g.rod((x, 2.95, z), (x + 0.02, g.dice.uniform(1.0, 2.2), z * 1.06), g.dice.uniform(0.04, 0.09), "Plaster").tint(1, 0.98, 0.9) for x in (-1.9, -1.4, -0.3, 0.2, 1.5, 2.0) for z in (-0.80, 0.80)]
    return laden(m + drips, 9023)


def shaped(outline, thick, slot="Oak", grain=2):
    """윤곽을 오린 널. xy에 섰고 z로 두껍다."""
    p = np.asarray(outline, float)
    n = len(p)
    c = p.mean(0)
    pts = [(*q, z) for z in (thick / 2, -thick / 2) for q in p] + [(*c, thick / 2), (*c, -thick / 2)]
    faces = [(k, (k + 1) % n, 2 * n) for k in range(n)] + [((k + 1) % n + n, k + n, 2 * n + 1) for k in range(n)] + [(k + n, (k + 1) % n + n, (k + 1) % n, k) for k in range(n)]
    d, e = p[1] - p[0], c - p[0]
    if d[0] * e[1] - d[1] * e[0] < 0:
        faces = [f[::-1] for f in faces]
    return big(v.wood(quads(pts, faces, slot), slot, "y"), grain)


def template():
    """벽본. 돌의 쇠시리를 오려 낸 본들을 세운 틀이다."""
    m = sledge()
    m += [big(beam((x, 0.5, z), (x, 4.1, z), 0.24, 0.24, "Dark", (0, 0, 1), 1), 2) for x in (-2.42, 2.42) for z in (-0.6, 0.6)]
    m += [big(beam((-2.55, y, z), (2.55, y, z), 0.18, 0.24, "Dark", (0, 1, 0), 1), 2) for y in (1.0, 3.9) for z in (-0.72, 0.72)]
    q = np.linspace(-math.pi / 2, math.pi / 2, 7)
    bite = lambda x, y, r: [(x - r * math.cos(k), y + r * math.sin(k)) for k in q]
    a = [(-2.3, 0.62), (0.3, 0.62), (0.3, 1.1)] + bite(0.3, 1.75, 0.55) + [(0.3, 2.5), (-0.1, 2.5)] + bite(-0.1, 3.0, 0.36) + [(-0.1, 4.35), (-2.3, 4.35)]
    c = [(2.3, 0.62), (0.0, 0.62), (0.0, 1.3), (0.5, 1.3), (0.5, 1.7), (0.9, 2.1), (0.9, 2.9), (0.4, 3.2), (0.4, 4.0), (2.3, 4.0)]
    d = [(-1.2, 0.62), (1.3, 0.62)] + [(1.3 - 2.5 * (1 - math.cos(k)) * 0.9, 0.62 + 3.3 * math.sin(k)) for k in np.linspace(0.1, 1.45, 8)] + [(-1.2, 3.9)]
    for out, z, tone in ((a, 0.42, (1.0, 0.86, 0.64)), (c, 0.14, (0.86, 0.66, 0.46)), (d, -0.38, (0.95, 0.80, 0.60)), (a, -0.60, (0.75, 0.58, 0.42))):
        m.append(shaped([(-x if z < 0 else x, y) for x, y in out], 0.13).move(0, 0, z).tint(*tone))
    m += [block(0.035, h, 0.012, "Iron").move(x, 0.75 + h / 2, z).tint(0.1) for x, h, z in ((-1.9, 3.3, 0.49), (-1.5, 3.3, 0.49), (1.9, 3.0, 0.21), (-1.0, 0.0001, 0.49))]
    m += [v.hoop(0.16, 0.05).move(x, 3.95, z) for x, z in ((-1.7, 0.50), (1.8, 0.22))]
    return laden(m, 9024)


def chisel():
    """모형 바닥에 놓인 채 잊힌 끌. 날 밑에 나무 토막을 괴었다. 7 × 1 × 1.6."""
    m = [b.turned([(0, 0), (0, 0.30), (0.12, 0.46), (0.9, 0.50), (1.9, 0.40), (2.7, 0.47), (3.0, 0.43), (3.05, 0.0)], "Oak", 20).spin(90, "z").move(3.5, 0.5, 0)]
    m = [big(m[0], 2).tint(0.95, 0.72, 0.48)]
    m += [b.turned([(0, 0), (0, 0.42), (0.35, 0.40), (0.35, 0)], "Iron", 20).spin(90, "z").move(0.55, 0.5, 0)]
    t = v.refine(block(3.7, 0.24, 1.0, "Iron"), 0.5)
    x = t.p[..., 0]
    t.p[..., 2] *= 0.40 + 0.45 * ease(1.6, -0.4, x)
    t.p[..., 2] *= 1.25
    t.p[..., 1] -= (0.22 * ease(-1.1, -1.85, x)) * (t.p[..., 1] > 0)
    m.append(big(t, 2).move(-1.55, 0.84, 0).tint(1.2))
    m.append(big(v.refine(block(2.6, 0.72, 1.5, "Dark"), 0.8), 2).move(-2.0, 0.36, 0))
    return laden(m, 9030)


def offcut():
    """켜고 남은 토막을 포갠 것. 3 × 0.9 × 3."""
    m, y = [], 0.0
    for k, h in enumerate((0.36, 0.30, 0.24)):
        for z in (-0.72, 0.72):
            m.append(big(v.refine(block(2.95 - 0.25 * k * g.dice.random(), h - 0.015, 1.42, "Oak"), 0.8), 2).move(0, 0, z).spin(90 * (k % 2) + g.dice.normal(0, 3)).move(0, y + h / 2, 0).tint(g.dice.uniform(0.7, 1), 0.78, 0.60))
        y += h
    return laden(m, 9031)


def dish():
    """아교를 담은 종지. 식어 굳은 아교에 붓이 붙었다. 지름 5, 높이 0.6."""
    m = [b.turned([(0, 0), (0, 1.7), (0.12, 1.9), (0.45, 2.45), (0.60, 2.5), (0.60, 2.34), (0.40, 2.2), (0.36, 0)], "Iron", 32).tint(0.9, 0.72, 0.55)]
    m.append(b.turned([(0.50, 0), (0.52, 1.4), (0.50, 2.32), (0.44, 2.33)], "Dark", 32).tint(0.75, 0.40, 0.14))
    m += [g.rod((-0.4, 0.54, 0.2), (-1.7, 0.60, 1.4), 0.10, "Oak"), g.rod((-0.4, 0.54, 0.2), (0.3, 0.53, -0.4), 0.15, "Dark").tint(0.4)]
    return laden(m, 9032)


def whet():
    """나무 갑에 든 숫돌. 가운데가 닳아 우묵하고 기름이 배었다. 6 × 1 × 1.8."""
    m = [big(beam((-3, 0.27, s * 0.80), (3, 0.27, s * 0.80), 0.2, 0.54, "Dark", detail=1), 2) for s in (-1, 1)] + [big(beam((s * 2.9, 0.27, -0.7), (s * 2.9, 0.27, 0.7), 0.2, 0.54, "Dark", detail=1), 2) for s in (-1, 1)]
    t = big(g.stone(5.6, 0.92, 1.38, 260, 0.05, 0.12, 9, "Hewn"), 2)
    x, y, z = np.moveaxis(t.p, 2, 0)
    t.p[..., 1] -= 0.10 * np.exp(-(x / 1.6) ** 2) * (y > 0)
    g.blend(t, np.exp(-(x / 1.9) ** 2) * (y > 0), (0.45, 0.42, 0.38))
    return laden(m + [t.move(0, 0.54, 0).tint(0.9, 0.86, 0.78)], 9033)


def coal():
    """실로 묶은 목탄 세 자루. 1.8 × 1 × 7."""
    m = []
    for x, y, long in ((-0.45, 0.36, 6.9), (0.45, 0.36, 6.6), (0.02, 0.86 - 0.18, 6.2)):
        p = [(x + 0.03 * math.sin(3 * t), y, t) for t in np.linspace(-long / 2, long / 2, 9)]
        t = join([g.rod(a, c, 0.36 - 0.02 * abs(k - 4), "Dark") for k, (a, c) in enumerate(zip(p, p[1:]))])
        m.append(t.tint(0.16, 0.15, 0.16))
    m += [loft.wrapped((0, 0.5, z), (0, 0, 1), 0.86, 0.05, 4).scale(1, 0.62, 1).move(0, 0.19, 0).tint(1.0, 0.30, 0.20) for z in (-1.9, 1.9)]
    return laden(m, 9034)


def curl(seed):
    """대팻밥. 넓게 말린 얇은 나무다."""
    turns, wide = 1.9 + 0.5 * seed, 0.62
    q = np.linspace(0, TAU * turns, 34)
    r = 0.16 + 0.075 * q / TAU * (1 + seed) + 0.012 * q
    x, y = r * np.cos(q), r * np.sin(q)
    z = np.linspace(-wide / 2, wide / 2, 4)
    pts = [(x[i] + 0.05 * math.sin(q[i] * 0.8 + s), y[i], s + 0.16 * q[i] / TAU) for i in range(len(q)) for s in z]
    faces = [(i * 4 + j, i * 4 + j + 1, i * 4 + j + 5, i * 4 + j + 4) for i in range(len(q) - 1) for j in range(3)]
    m = smooth(quads(pts, faces, "Oak", [(s * 0.4, k * 0.05) for k in range(len(q)) for s in z]), 80).tint(1.15, 1.0, 0.74)
    back = v.Mesh(m.p[:, ::-1] - m.n[:, ::-1] * 0.012, -m.n[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1] * 0.85)
    return join([m, back]).foot()


def tower():
    """남쪽 벽 밖에 선, 짓다 만 남탑. 비계의 세 단이 다 부러졌고 단마다 감은 붉은 실도 끊겼다. 원점은 탑의 가운데이고 북쪽(-z)이 성이다."""
    r, m = 2.15, []
    path = g.arc(r, 0, 360)
    top = lambda s: 12.6 - 3.4 * ease(3.0, 9.0, s) + 0.8 * math.sin(s * 1.1)
    face = loft.clad(path, 0.0, top, lambda q: 0.80 + 0.6 * g.solid_noise(q, 0.4, 9041), (), (0.42, 0.60), (0.7, 1.4), (-0.01, 0.05), shut=True)
    face.m[:] = v.SLOTS.index("Plaster")
    m.append(big(face, 2).tint(1.15, 1.08, 0.92))
    n = 20  # 속의 나무
    q = np.linspace(0, TAU, n + 1)
    pts = [((r - 0.10) * math.cos(a), y, -(r - 0.10) * math.sin(a)) for a in q for y in (0, float(top((a / TAU) * TAU * r)) - 0.15)]
    core = quads(pts, [(2 * k, 2 * k + 2, 2 * k + 3, 2 * k + 1) for k in range(n)], "Dark", [(a * 0.6, y * 0.2) for a in q for y in (0, 12)]).tint(0.6, 0.48, 0.36)
    m += [core, v.Mesh(core.p[:, ::-1] * (0.92, 1, 0.92), -core.n[:, ::-1], core.u[:, ::-1], core.m, core.c[:, ::-1] * 0.7)]
    m.append(big(block(8.0, 0.8, 7.2, "Dark"), 3).move(0, -0.4, 0.3))
    corners = [(-3.1, -2.6), (3.1, -2.6), (3.1, 2.9), (-3.1, 2.9)]
    for x, z in corners:
        m.append(big(beam((x, 0, z), (x + g.dice.normal(0, 0.1), 16.2, z), 0.26, 0.26, "Oak", detail=1), 1.5))
    for n, y in enumerate(TIERS):  # 단마다 한쪽이 부러져 내려앉았다
        for k, ((x0, z0), (x1, z1)) in enumerate(zip(corners, corners[1:] + corners[:1])):
            d = np.array((x1 - x0, z1 - z0)) / math.hypot(x1 - x0, z1 - z0) * 0.5
            inner = np.array((x0 + x1, z0 + z1)) * -0.055
            if k == (n * 2 + 1) % 4:
                for (xa, za), s_, far in (((x0, z0), 1, 0.42), ((x1, z1), -1, 0.30)):  # 부러진 도리와 널
                    e = (xa + s_ * (x1 - x0) * far, y - 1.1 - 0.5 * far, za + s_ * (z1 - z0) * far)
                    m += [big(beam((xa, y - 0.15, za), e, 0.20, 0.20, "Oak", detail=0), 1.5), big(beam((xa + inner[0], y, za + inner[1]), (e[0] + inner[0], e[1] + 0.3, e[2] + inner[1]), 0.40, 0.08, "Oak", detail=0), 2)]
                continue
            m.append(big(beam((x0 - d[0], y - 0.15, z0 - d[1]), (x1 + d[0], y - 0.15, z1 + d[1]), 0.20, 0.20, "Oak", detail=0), 1.5))
            m.append(big(beam((x0, y - 3.9, z0), (x1, y - 0.3, z1), 0.14, 0.14, "Dark", detail=0), 1.5))
            m += [big(beam((x0 + inner[0] * q, y, z0 + inner[1] * q), (x1 + inner[0] * q, y, z1 + inner[1] * q), 0.40, 0.08, "Oak", detail=0), 2) for q in (0.3, 1.4)]
        # 단마다 한 바퀴 감아 매듭지은 실. 끊긴 끝이 늘어졌다.
        for k in range(5):
            m.append(loft.cord([(x * 1.05, y + 0.35 + 0.09 * k + 0.05 * math.sin(3 * i + k), z * 1.05) for i, (x, z) in enumerate(corners)], 0.045, True, 0.6).tint(1.0, 0.16, 0.10))
        x, z = corners[0]
        m.append(loft.wrapped((x, y + 0.55, z), (0, 1, 0), 0.20, 0.05, 6).tint(1.0, 0.16, 0.10))
        m.append(loft.strings([[(x * 1.05, y + 0.5, z * 1.05), (x * 1.08, y - 1.4, z * 1.10), (x * 1.02, y - 2.9, z * 1.08)]], 0.045, (1.0, 0.16, 0.10)))
    return b.sooty(join(m), 9042, 0, 0.30)


# --- 도면실 ----------------------------------------------------------------------

def rim():
    """탁자를 두른 저울 마루 30도. 밟은 쪽으로 모형이 기운다. 안쪽과 바깥쪽 모서리에 쇠를 둘렀다. 윗면이 0이다."""
    m = []
    for k, r in enumerate((4.35, 5.25, 6.15)):
        for a in (-7.5, 7.5):
            m.append(beam(keep.at(r, a - 7.4 / math.cos(0.13), -0.055), keep.at(r, a + 7.4 / math.cos(0.13), -0.055), 0.88, 0.11, "Oak", (0, 1, 0), 1).tint(*(g.dice.uniform(0.80, 1.0) * np.array((1.0, 0.88, 0.70)))))
    for r in (3.92, 6.60):
        q = np.linspace(-15, 15, 7)
        for a, c in zip(q, q[1:]):
            m.append(beam(keep.at(r, a, -0.07), keep.at(r, c, -0.07), 0.10, 0.17, "Iron", (0, 1, 0), 0))
    m += [b.hung(join([block(0.13, 0.05, 2.7, "Iron")] + [block(0.09, 0.05, 0.09, "Iron").spin(45).move(0, 0.02, z) for z in (-1.1, -0.4, 0.4, 1.1)]), a, -0.005, 5.25) for a in (-14.4, 0.0)]
    # 마루 밑에서 가운데의 저울추로 가는 쇠 지렛대
    m += [g.rod(keep.at(3.95, 0, -0.10), keep.at(0.5, 0, 0.10), 0.06), b.hung(block(0.30, 0.22, 0.30, "Iron"), 0, -0.10, 3.75)]
    return keep.finish(m, 9050, 0.5, 10, moss=0.0, soot=0.25)


def stand():
    """모형을 받친 저울추와 구덩이. 공이 든 쇠 받침 위에서 모형이 사방으로 기운다."""
    m = [b.turned([(-0.75, 0), (-0.75, 3.85), (-0.72, 3.86)], "Rubble", 36).tint(0.30)]
    pit = b.turned([(-0.75, 3.86), (0.0, 3.86)], "Rubble", 36)
    m.append(v.Mesh(pit.p[:, ::-1], -pit.n[:, ::-1], pit.u[:, ::-1], pit.m, pit.c[:, ::-1]).tint(0.42, 0.38, 0.32))
    m += [b.turned([(-0.75, 0), (-0.75, 0.95), (-0.55, 1.0), (-0.40, 0.55), (-0.05, 0.42), (0.02, 0.50), (0.02, 0.0)], "Iron", 24)]
    m += [b.turned([(0.0, 0.0), (0.02, 0.16), (0.12, 0.26), (0.26, 0.26), (0.36, 0.14), (0.37, 0)], "Brass", 20)]
    m += [beam((0, 0.33, -1.6), (0, 0.33, 1.6), 0.22, 0.10, "Iron", detail=0), beam((-2.4, 0.33, 0), (2.4, 0.33, 0), 0.22, 0.10, "Iron", detail=0)]
    return b.oiled(v.refine(join(m), 0.6), 9051, 0.6)


def floor():
    """도면실의 바닥. 석공이 실물 크기로 홍예를 그려 놓은 회 바닥이고, 벗겨진 데로 헌 돌판이 드러났다."""
    m = []
    for r0, n in ((6.72, 28), (8.2, 34), (9.7, 40), (11.2, 46), (12.7, 52)):
        for k in range(n):
            a = 360 * (k + 0.5 * (r0 > 9) + 0.1) / n
            t = g.stone(math.radians(360 / n) * (r0 + 0.75) - 0.025, 0.3, 1.47, 26, 0.03, 0.10, 4)
            m.append(b.hung(t, a, -0.17 + g.dice.uniform(-0.03, 0.02), r0 + 0.75))
    m = [keep.finish(m, 9060, 1.2, 8, moss=0.10, soot=0.15).tint(1.0, 0.86, 0.66)]
    a, r = np.meshgrid(np.linspace(0, 360, 121), np.linspace(6.72, 14.2, 19), indexing="ij")
    p = keep.at(1, a, 0) * r[..., None]
    f = 0.42 + 0.95 * g.solid_noise(p, 0.30, 9061) + 0.4 * g.solid_noise(p, 1.1, 9062) - 0.5 * ease(12.5, 14.0, r)
    p[..., 1] = 0.004 - 0.09 * ease(0.12, -0.05, f)
    k = lambda i, j: i * 19 + j
    faces = [(k(i, j), k(i + 1, j), k(i + 1, j + 1), k(i, j + 1)) for i in range(120) for j in range(18) if max(f[i, j], f[i + 1, j + 1], f[i + 1, j], f[i, j + 1]) > -0.02]
    s = smooth(quads(p.reshape(-1, 3), faces, "Plaster", (p[..., [0, 2]] / 3.1).reshape(-1, 2)), 70)
    if s.n[..., 1].mean() < 0:
        s = v.Mesh(s.p[:, ::-1], -s.n[:, ::-1], s.u[:, ::-1], s.m, s.c[:, ::-1])
    s = s.tint(0.92, 0.82, 0.64)
    g.blend(s, 0.5 + 0.6 * g.solid_noise(s.p, 0.5, 9063), (0.74, 0.66, 0.54))
    m.append(s)
    show = lambda x, z: 0.42 + 0.95 * g.solid_noise(np.array([x, 0, z]), 0.30, 9061) + 0.4 * g.solid_noise(np.array([x, 0, z]), 1.1, 9062) > 0.14
    ink = []
    for c in (35, 125, 215, 305):  # 실물 크기로 그린 홍예 넷. 컴퍼스의 금이 남았다
        x, z = 10.3 * math.cos(math.radians(c)), 10.3 * math.sin(math.radians(c))
        for rr, w, tone in ((2.0, 0.045, PENCIL), (2.55, 0.045, PENCIL), (3.0, 0.03, RED)):
            ink += ring(rr, c - 90, c + 90, w, tone, 0.012, x, z, 9)
        for q in range(-90, 91, 18):
            d = np.array((math.cos(math.radians(c + q)), math.sin(math.radians(c + q))))
            ink += line([(x + d[0] * 2.0, z + d[1] * 2.0), (x + d[0] * 2.55, z + d[1] * 2.55)], 0.035, PENCIL, 0.012)
    ink += ring(7.4, 0, 360, 0.03, RED, 0.012, step=6) + ring(13.2, 0, 360, 0.03, RED, 0.012, step=6)
    m += [q for q in ink if show(*q.p.mean((0, 1))[[0, 2]]) and 6.8 < np.hypot(*q.p.mean((0, 1))[[0, 2]]) < 13.8]
    return join(m)


def canvas(p, tone, seed, tile=1.6):
    """점의 격자(가로, 세로)로 짠 두 겹의 헌 천."""
    nx, ny = p.shape[0] - 1, p.shape[1] - 1
    k = lambda i, j: i * (ny + 1) + j
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p[:, ny // 2], axis=0), axis=1))])
    uv = np.stack(np.broadcast_arrays(s[:, None], -p[..., 1]), -1) / tile
    m = smooth(quads(p.reshape(-1, 3), [(k(i, j), k(i, j + 1), k(i + 1, j + 1), k(i + 1, j)) for i in range(nx) for j in range(ny)], "Canvas", uv.reshape(-1, 2)), 85).tint(*tone)
    n = g.solid_noise(m.p * (1, 0.3, 1), 0.5, seed) + 0.5 * g.solid_noise(m.p * (1, 0.1, 1), 1.7, seed + 1)
    g.blend(m, 0.5 + 0.8 * n, (0.55, 0.50, 0.42))
    return [m, v.Mesh(m.p[:, ::-1] - m.n[:, ::-1] * 0.02, -m.n[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1])]


def draped(seed):
    """벽의 바깥에 드리운 천 한 칸. 모형 속에서 보면 도면실은 큰 천막이다."""
    a, y = np.meshgrid(np.linspace(-10.2, 10.2, 53), np.linspace(-2.0, HIGH + 2.6, 9), indexing="ij")
    fold = 0.26 * np.sin(np.radians(a) * 54) * ease(HIGH + 2.6, HIGH - 1.0, y) + 0.10 * np.sin(np.radians(a) * 144 + 1.1 * np.sin(y * 0.4))
    p = keep.at(1, a, 0) * (15.35 + fold)[..., None]
    p[..., 1] = y
    return canvas(p, (0.62, 0.50, 0.36), seed, 2.4)


def shell(seed, bare, low=0.0):
    """칸의 돌벽. 선반이 들도록 0.9 물러서 있다."""
    path = keep.curved(R + 0.85, 10.35, True)
    return keep.weathered(keep.ashlar(path, low, HIGH, seed, bare, (), (0.5, 0.8), (0.8, 1.7)), seed + 1, 0)


def scroll(x, y, z, long, r):
    """말아 둔 도면. 마구리가 방을 본다."""
    tone = np.array((0.98, 0.86, 0.62)) * g.dice.uniform(0.55, 0.95)
    t = g.lathe([(0, 0), (0, r * 0.35), (0.03, r * 0.40), (0.02, r), (-long, r * 0.98), (-long, 0)], "Plaster", 8)
    m = t.move(x, y, z).tint(*tone)
    g.blend(m, (np.linalg.norm(m.p - (x, y, z), axis=2) < r * 0.6) * 0.8, (0.4, 0.33, 0.25))
    return m


def shelf():
    """도면을 꽂은 선반 한 칸."""
    m = []
    for a in (-9.9, -3.3, 3.3, 9.9):
        m.append(beam(keep.at(R + 0.42, a, 0), keep.at(R + 0.42, a, 7.0), 0.13, 0.84, "Oak", keep.at(1, a), 1))
    rows = (0.55, 1.75, 2.85, 3.95, 5.05, 6.1, 7.0)
    for y in rows:
        m += [beam(keep.at(R + 0.42, a, y), keep.at(R + 0.42, a + 6.7, y + g.dice.normal(0, 0.02)), 0.84, 0.09, "Dark" if y > 6.5 else "Oak", (0, 1, 0), 0).tint(g.dice.uniform(0.6, 0.95)) for a in (-9.95, -3.35, 3.25)]
    for y, up in zip(rows, rows[1:]):
        for a in (-6.6, 0.0, 6.6):
            kind = g.dice.random()
            x = -0.70
            while x < 0.68 and kind > 0.12:
                r = g.dice.uniform(0.07, 0.15)
                if kind < 0.35:  # 장부
                    h, w = g.dice.uniform(0.5, 0.8), g.dice.uniform(0.09, 0.2)
                    m.append(b.hung(block(w, h, 0.55, "Dark").move(x + w / 2, h / 2 + 0.05, 0.0).tint(*(np.array(((0.8, 0.45, 0.3), (0.6, 0.6, 0.5), (0.9, 0.75, 0.5))[g.dice.integers(3)]) * g.dice.uniform(0.6, 1.1))), a, y, R + 0.4))
                    x += w + 0.01
                else:
                    pile = 1 + int(g.dice.integers(0, max(1, int((up - y - 0.2) / (1.8 * r)))))
                    for k in range(pile):
                        m.append(b.hung(scroll(x + r + g.dice.normal(0, 0.01), 0.05 + r * (1 + 1.75 * k), g.dice.uniform(0.05, 0.36), 0.5, r), a, y, R + 0.4))
                    x += 2 * r + 0.012
    out = [shell(9100, 0.2), keep.girt(R + 0.8, 10.2, 7.6)[0], keep.coat(R + 0.8, 10.35, 7.7, HIGH - 0.05, 9101, 0.2, grid=(26, 10))]
    return join(out + [loft.dusty(join(m), 9102, 0.6, 0.6)] + draped(9103))


def drawing():
    """실물보다 크게 성의 겉모습을 그린 회벽 한 칸. 먹 금이 군데군데 떨어져 나갔고, 고쳐 지은 자리를 붉게 덧그었다."""
    r = R + 0.02
    free = lambda a, y: 0.3 + 0.7 * g.solid_noise(keep.at(r, a, y), 0.22, 9121) + 0.3 * g.solid_noise(keep.at(r, a, y), 0.9, 9122) > -0.12
    m = [keep.weathered(keep.ashlar(keep.curved(R + 0.10, 10.35, True), 0, HIGH, 9110, 0.1, (), (0.5, 0.8), (0.8, 1.7)), 9111, 0)]
    m += [keep.coat(R + 0.12, 10.35, 0.9, HIGH - 0.1, 9110, 0.42, grid=(40, 30)), *keep.girt(R + 0.05, 10.2, 0.75)]
    ink = []

    def draw(points, wide, tone):
        pts = np.asarray(points, float)
        for (s0, y0), (s1, y1) in zip(pts, pts[1:]):
            if not free(math.degrees(-s0 / R), y0):
                continue
            d = np.array((s1 - s0, y1 - y0))
            n = np.array((-d[1], d[0])) / max(np.linalg.norm(d), 1e-6) * wide / 2
            q = [keep.at(R - 0.075, math.degrees(-s / R), y) for s, y in ((s0 - n[0], y0 - n[1]), (s1 - n[0], y1 - n[1]), (s1 + n[0], y1 + n[1]), (s0 + n[0], y0 + n[1]))]
            t = quads(q, [(0, 1, 2, 3)], "Iron", np.zeros((4, 2)))
            if t.n[0, 0, 0] > 0:
                t = v.Mesh(t.p[:, ::-1], -t.n[:, ::-1], t.u[:, ::-1], t.m)
            t.m[:] = keep.BARE
            ink.append(t.tint(*tone))

    cut = lambda a, c, n=6: [tuple(np.array(a) + (np.array(c) - a) * t) for t in np.linspace(0, 1, n + 1)]
    for x0, x1, top in ((-1.9, -1.0, 6.6), (-1.0, 1.0, 5.2), (1.0, 1.9, 8.2)):  # 두 탑과 그 사이의 벽
        draw(cut((x0, 1.6), (x0, top), 10), 0.03, PENCIL), draw(cut((x1, 1.6), (x1, top), 10), 0.03, PENCIL), draw(cut((x0, top), (x1, top), 3), 0.03, PENCIL)
        for x in np.arange(x0, x1 - 0.05, 0.3):
            draw([(x, top), (x, top + 0.25), (x + 0.17, top + 0.25), (x + 0.17, top)], 0.022, PENCIL)
    draw(cut((-2.2, 1.6), (2.2, 1.6), 10), 0.04, PENCIL)
    for y in (3.0, 4.3):
        draw(cut((-1.9, y), (1.9, y), 10), 0.015, PENCIL)
    for x, y, w in ((0, 1.6, 0.55), (-0.62, 3.3, 0.2), (0.0, 3.3, 0.2), (0.62, 3.3, 0.2), (1.45, 5.0, 0.2), (1.45, 6.4, 0.2), (-1.45, 4.8, 0.2)):
        h = w * 1.6
        draw([(x - w, y), (x - w, y + h)] + [(x - w * math.cos(q), y + h + w * math.sin(q)) for q in np.linspace(0, math.pi, 9)] + [(x + w, y)], 0.025, PENCIL)
    draw([(1.45 + 1.1 * math.cos(q), 7.4 + 1.1 * math.sin(q)) for q in np.linspace(0.3, TAU, 22)], 0.035, RED)
    draw(cut((-1.3, 8.7), (1.2, 7.6), 6), 0.03, RED)
    m += ink
    for a, y, w, h in ((8.0, 4.4, 1.0, 1.4), (-8.3, 2.6, 1.1, 0.8)):  # 못으로 박은 종이
        s, t = np.meshgrid(np.linspace(-w / 2, w / 2, 6), np.linspace(h / 2, -h / 2, 8), indexing="ij")
        p = np.stack([s, t, 0.14 + 0.09 * ((t - h / 2) / h) ** 2 * (1 + np.sin(4 * s))], -1)
        sheet = canvas(p, (1.0, 0.88, 0.62), 9130, 3.0)
        sheet = [v.Mesh(q.p, q.n, q.u, v.SLOTS.index("Plaster"), q.c) for q in sheet]
        m += [b.hung(q, a, y, R) for q in sheet] + [b.hung(block(0.05, 0.05, 0.05, "Iron").move(s_ * w * 0.42, h * 0.46, 0.16), a, y, R) for s_ in (-1, 1)]
    return join(m + draped(9133))


def tools():
    """연장을 건 널벽과 다듬이대 한 칸."""
    m = [beam(keep.at(R + 0.10, a, 0), keep.at(R + 0.10, a, 7.2), 0.50, 0.08, "Dark" if g.dice.random() < 0.3 else "Oak", keep.at(1, a), 0).tint(g.dice.uniform(0.55, 0.9)) for a in np.arange(-9.2, 9.3, 2.05)]
    m += [beam(keep.at(R, -10, y), keep.at(R, 10, y), 0.12, 0.20, "Oak", (0, 1, 0), 1) for y in (6.9,)]
    m += [beam(keep.at(R - 0.02, a, y), keep.at(R - 0.02, a + 6.8, y), 0.10, 0.16, "Oak", (0, 1, 0), 0) for y in (3.0, 5.2) for a in (-10, -3.4, 3.2)]
    m += [beam(keep.at(R - 0.30, a, 1.02), keep.at(R - 0.30, a + 6.75, 1.02), 0.66, 0.12, "Oak", (0, 1, 0), 1) for a in (-10, -3.35, 3.3)] + [beam(keep.at(R - 0.45, a, 0), keep.at(R - 0.45, a, 1.0), 0.16, 0.16, "Dark", keep.at(1, a), 0) for a in (-9.4, -3, 3, 9.4)]
    q = np.linspace(-math.pi / 2, math.pi / 2, 7)
    bite = lambda x, y, r: [(x - r * math.cos(k), y + r * math.sin(k)) for k in q]
    one = [(-0.5, 0), (0.45, 0), (0.45, 0.3)] + bite(0.45, 0.7, 0.3) + [(0.45, 1.1), (0.2, 1.1)] + bite(0.2, 1.35, 0.18) + [(0.2, 1.75), (-0.5, 1.75)]
    two = [(-0.45, 0), (0.4, 0.1), (0.5, 0.6), (0.15, 0.9), (0.3, 1.5), (-0.45, 1.6)]
    hang = lambda t, a, y: b.hung(t.move(0, 0, 0.14), a, y, R)
    m += [hang(shaped(one, 0.04, grain=1).tint(1.0, 0.8, 0.55), -7.6, 3.3), hang(shaped(two, 0.04, grain=1).tint(0.8, 0.6, 0.42), -3.6, 3.3), hang(shaped([(-x, y) for x, y in one], 0.04, grain=1).tint(0.7, 0.5, 0.35), 7.4, 3.2)]
    m += [hang(join([block(0.09, 1.5, 0.03, "Iron").move(0, -0.8, 0), block(0.95, 0.09, 0.03, "Iron").move(0.43, -1.5, 0)]), 0.6, 5.1), hang(join([shaped([(-1.0, -0.06), (0.85, -0.22), (0.85, 0.12), (-1.0, 0.08)], 0.02, "Iron", 1), block(0.35, 0.4, 0.06, "Oak").move(1.0, -0.04, 0)]).spin(-80, "z"), 3.6, 4.2)]
    for a, y in ((-6, 5.0), (8.6, 5.0), (4.9, 5.0)):  # 감아 건 줄
        m += [hang(v.rope([(0.26 * math.cos(t) * (1 + 0.05 * k), -0.45 + 0.42 * math.sin(t), 0.04 * k) for t in np.linspace(0, TAU, 17)[:-1]], 0.022, True), a, y) for k in range(3)]
    for a in (-8.4, -6.9, -1.0, 0.4, 6.2):
        t = g.dice.uniform(0.35, 0.6)
        m.append(b.hung(g.rod((0, 0.07, -0.2), (t, 0.07, 0.15), 0.045, "Oak"), a, 1.08, R - 0.3))
    m += [b.hung(b.turned([(0, 0), (0, 0.16), (0.25, 0.20), (0.34, 0.15), (0.34, 0)], "Iron", 14), a, 1.08, R - 0.32) for a in (2.4, 4.0)]
    out = [shell(9200, 0.35), keep.coat(R + 0.8, 10.35, 7.3, HIGH - 0.05, 9201, 0.15, grid=(26, 10))]
    return join(out + [loft.dusty(join(m), 9202, 0.5, 0.5)] + draped(9203))


def tent():
    """도면실의 천장. 새는 빗물을 받으려고 들보에 늘어뜨린 천이다."""
    a, r = np.meshgrid(np.linspace(0, 360, 145), np.array((0.35, 2.5, 5.0, 7.5, 10.0, 12.5, 14.6, 15.8)), indexing="ij")
    p = keep.at(1, a, 0) * r[..., None]
    p[..., 1] = 19.5 - 6.8 * (r / 15.8) ** 0.8 - 0.5 * (r / 15.8) * np.abs(np.sin(np.radians(a) * 9)) ** 0.6
    m = canvas(p, (0.66, 0.54, 0.38), 9300, 2.4)
    m += [beam(keep.at(0.2, q, 19.3), keep.at(15.0, q, 12.3), 0.22, 0.26, "Dark", detail=0) for q in range(0, 360, 20)]
    m += [beam(keep.at(14.9, q - 10.2, 12.2), keep.at(14.9, q + 10.2, 12.2), 0.3, 0.36, "Oak", detail=0) for q in range(0, 360, 20)]
    return join(m)


def curtain():
    """문 옆으로 걷어 묶은 장막. 원점은 바닥이고 높이 12.6이다."""
    q, y = np.meshgrid(np.linspace(0, TAU, 49), np.array((0.02, 0.8, 1.7, 2.3, 2.6, 2.9, 4.0, 6.5, 9.5, 12.6)), indexing="ij")
    fat = np.interp(y, (0, 1.7, 2.6, 4.0, 12.6), (0.62, 0.50, 0.24, 0.42, 0.85))
    r = fat * (1 + 0.24 * np.sin(9 * q + 0.3 * y))
    m = canvas(np.stack([r * np.cos(q), y, r * np.sin(q)], -1), (0.80, 0.42, 0.28), 9310, 1.6)
    m.append(loft.wrapped((0, 2.6, 0), (0, 1, 0), 0.32, 0.045, 5))
    return join(m)


def ruler():
    """문턱길에 깔린 나무 자. 모형 쪽(x가 큰 쪽)으로 갈수록 눈금이 촘촘해진다. 5.1 × 3.6이고 윗면이 0이다."""
    m = [beam((-2.55, -0.11, z), (2.55, -0.11, z), 1.19, 0.22, "Oak", detail=2).tint(g.dice.uniform(0.85, 1.0)) for z in (-1.2, 0, 1.2)]
    m += [block(0.12, 0.26, 3.62, "Brass").move(s * 2.5, -0.115, 0) for s in (-1, 1)]
    out = [keep.finish(m, 9320, 0.6, 8, moss=0.0, soot=0.2)]
    x, k, gap = -2.3, 0, 0.42
    while x < 2.38:
        long = 1.5 if k % 9 == 0 else 0.85 if k % 3 == 0 else 0.45
        for s in (-1, 1):
            out += line([(x, s * 1.78), (x, s * (1.78 - long))], 0.045 if k % 9 == 0 else 0.028, PENCIL, 0.022)
        x, k, gap = x + gap, k + 1, max(gap * 0.955, 0.055)
    return join(out)


def side():
    """문턱길의 옆을 막은 널벽 5.1 × 4.6. 세운 널에 헌 천을 걸쳤다. 가운데가 원점이고 두 낯이 같다."""
    m = [beam((x, -1.2, 0.0), (x + g.dice.normal(0, 0.01), 4.35 + g.dice.uniform(-0.15, 0.15), 0.0), 0.42, 0.12, "Dark" if g.dice.random() < 0.35 else "Oak", (0, 0, 1), 0).tint(g.dice.uniform(0.6, 1.0)) for x in np.arange(-2.34, 2.35, 0.425)]
    m += [beam((-2.55, y, s * 0.13), (2.55, y, s * 0.13), 0.14, 0.24, "Oak", (0, 1, 0), 1) for y in (0.5, 3.5) for s in (-1, 1)]
    m += [beam((x, -1.2, 0), (x, 4.6, 0), 0.30, 0.46, "Dark", (0, 0, 1), 1) for x in (-2.42, 2.42)]
    x, q = np.meshgrid(np.linspace(-1.7, 1.5, 25), np.linspace(-1.9, 2.4, 14), indexing="ij")
    p = np.stack([x, 4.42 - np.abs(q) * 0.98 + 0.06 * np.cos(x * 5), np.sign(q) * (0.24 * ease(0, 0.2, np.abs(q)) + 0.06 * np.sin(x * 6.5) * ease(0.1, 1.0, np.abs(q)))], -1)
    return keep.finish(m + canvas(p, (0.86, 0.66, 0.44), 9330), 9331, 0.9, 8, moss=0.05, soot=0.2)


MODELS = {
    "ModTray": tray, "ModWalls": walls, "ModCords": cords,
    "ModCentring": centring, "ModCart": cart, "ModStack": stack, "ModTub": tub, "ModTemplate": template,
    "ModChisel": chisel, "ModOffcut": offcut, "ModDish": dish, "ModWhet": whet, "ModCoal": coal, "ModCurl0": lambda: curl(0), "ModCurl1": lambda: curl(1), "ModTower": tower,
    "ModRim": rim, "ModStand": stand, "ModFloor": floor, "ModShelf": shelf, "ModDrawing": drawing, "ModTools": tools, "ModTent": tent, "ModCurtain": curtain, "ModRuler": ruler, "ModSide": side,
}

if __name__ == "__main__":
    keep.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
