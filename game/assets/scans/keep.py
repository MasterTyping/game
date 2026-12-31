"""새 4층 그렝이의 옛 성에서 모든 방이 함께 쓰는 것. 삼백 년 묵은 큰 돌의 벽과 갱, 문과 호박빛 작업등, 쇠 등걸이, 창살, 길의 돌판.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/keep.py -- game/assets/scans/keep.glb [이름,이름]

- 방마다의 것은 `kee_<방>.py`가 짓는다. 거기서는 `keep.build(..., own=False)`를 불러 그림 없이 재질의 이름만 적고, 그림은 이 GLB의 것을 함께 쓴다.
- 각은 `sim::keep`처럼 동쪽이 0도이고 북쪽으로 잰다. 둥근 벽에 붙는 것은 0도에 놓인 채로 지어 게임이 `turn(각)`으로 돌린다.
- 나머지는 x가 너비, z가 보이는 쪽이고 밑의 가운데가 원점이다. 널과 들보와 난간은 유리홀의 것을 그대로 쓴다.
- 줄눈마다 석회가 눈물처럼 흘러 굳었다. `tears`가 그것이고, 그렝이의 어깨에 앉은 석회와 같은 것이다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import gutter as g  # noqa: E402
import loft  # noqa: E402
import village as v  # noqa: E402
import well  # noqa: E402
from gutter import framed, skinned, spot as at, stone  # noqa: E402
from ridge import hewn, kept  # noqa: E402
from village import beam, block, ease, join, noise, quads, smooth  # noqa: E402

v.SLOTS[:] = ["Hewn", "Mossy", "Rubble", "Oak", "Dark", "Iron", "Slate", "Brass", "Plaster", "Canvas", "Bark"]
v.GRAIN |= {"Hewn": (1.6, 1.6), "Rubble": (1.6, 1.6), "Brass": v.GRAIN["Iron"], "Slate": (1.6, 1.6), "Plaster": (2.6, 2.6), "Canvas": (1.0, 1.0)}
BARE = len(v.SLOTS)  # 그림이 없는 칸(`Earth`). 등의 유리가 쓴다

WALL, OUTER, SHAFT, TALL = 34.0, 37.0, 13.0, 14.0  # `sim::keep`의 벽 안쪽과 바깥쪽, 갱, 벽 한 단의 높이
BAY = 20.0  # 벽 한 칸의 각
DOOR = (2.45, 1.95)  # 문의 반폭과 홍예가 시작하는 높이. 꼭대기가 `sim::keep::DOOR`(4.4)다
LIME = (0.80, 0.77, 0.67)
INK = (0.10, 0.09, 0.09)


def finish(m, seed, size=0.8, rays=12, moss=0.05, soot=0.3):
    """그늘과 물때와 그을음."""
    return b.sooty(g.aged(v.refine(join(m), size), seed, moss=moss, far=0.7, rays=rays, dark=0.3, streak=0.4), seed + 1, strength=soot)


# --- 돌벽 ------------------------------------------------------------------------

def curved(r, half, inward):
    """0도에 놓인 둥근 벽의 길. `clad`가 바라는 (자리, 겉을 보는 쪽)이다."""
    p, w = g.arc(r, -half, half)
    return (p[::-1], -w[::-1]) if inward else (p, w)


def straight(wide, z=0.0):
    x = np.linspace(-wide / 2, wide / 2, max(2, round(wide / 0.6) + 1))
    return np.stack([x, np.full(len(x), z)], 1), np.tile((0.0, 1.0), (len(x), 1))


def seat(path, s, y, off):
    """길의 `s`에서 벽 앞으로 `off`만큼 나온 자리."""
    run = g.run(path)
    s, y, off = np.broadcast_arrays(np.asarray(s, float), y, off)
    x, z = (np.interp(s, run, path[0][:, k]) + np.interp(s, run, path[1][:, k]) * off for k in (0, 1))
    return np.stack([x, y, z], -1)


def backing(path, low, high, holes=(), fine=()):
    """돌 사이로 보이는 어두운 속. 줄눈이 벽 너머로 뚫리지 않게 한다. `fine`은 구멍의 테를 따라가게 잘게 나눌 가로와 세로의 자리다."""
    total = g.run(path)[-1]
    s, y = np.linspace(0, total, max(3, round(total / 1.4))), np.linspace(low, high, max(3, round((high - low) / 1.4)))
    if len(fine):
        s, y = (np.array(sorted({0.0 + a for a in line if not cut[0] <= a <= cut[-1]} | set(cut))) for line, cut in zip((s, y), fine))
    p = seat(path, s[:, None], y[None], -0.10)
    middle = lambda i, j: ((s[i] + s[i + 1]) / 2, (y[j] + y[j + 1]) / 2)
    open_ = lambda i, j: any(abs(middle(i, j)[0] - c) < half(middle(i, j)[1]) + 0.2 and lo < middle(i, j)[1] < up for c, half, lo, up in holes)
    k = lambda i, j: i * len(y) + j
    faces = [(k(i, j), k(i + 1, j), k(i + 1, j + 1), k(i, j + 1)) for i in range(len(s) - 1) for j in range(len(y) - 1) if not open_(i, j)]
    uv = np.stack(np.broadcast_arrays(s[:, None] / 2.0, -y[None] / 2.0), -1)
    m = quads(p.reshape(-1, 3), faces, "Rubble", uv.reshape(-1, 2))
    mid = len(path[0]) // 2
    if (m.n[:, 0].mean(0)[[0, 2]] @ path[1][mid]) < 0:
        m = v.Mesh(m.p[:, ::-1], -m.n[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1])
    return m.tint(0.30, 0.29, 0.27)


def tears(path, low, high, count, free=lambda s, y: True):
    """줄눈에서 배어 나와 흘러내리다 굳은 석회. 한 줄눈에서 손가락 굵기의 가는 물길이 여럿 나란히 흘러 돌에 붙었고, 길이가 저마다 다르며 밑으로 갈수록 가늘고 흐려진다."""
    total, out = g.run(path)[-1], []
    while len(out) < count:
        s0, top = g.dice.uniform(0.5, total - 0.5), g.dice.uniform(low + 1.2, high)
        many, spread = int(g.dice.integers(4, 11)), g.dice.uniform(0.25, 1.1)
        if any(not free(s0 + d, y) for d in (-spread, 0, spread) for y in (top, top - 2.5)):
            continue
        group, tone = [], g.dice.uniform(0.30, 0.48)
        for _ in range(many):
            off = np.clip(g.dice.normal(0, 0.5), -1, 1)
            long = min((g.dice.gamma(2.2, 0.55) + 0.25) * (1.25 - 0.6 * abs(off)), top - low - 0.1, 4.0)
            wide, seed, n = g.dice.uniform(0.022, 0.070), int(g.dice.integers(1 << 20)), max(5, round(long / 0.22))
            t = np.linspace(0, 1, n + 1)
            fat = wide * (0.35 + 0.65 * (1 - t) ** 0.6 + 0.9 * np.exp(-t * long * 9)) * (1 + 0.35 * noise(t * long * 5, t * 0 + 3, seed))
            way = np.clip(s0 + off * spread + 0.05 * noise(t * long * 1.3, t * 0 + 7, seed + 1), 0.1, total - 0.1)
            cols, bulge = np.array((-0.5, 0.0, 0.5)), np.array((-0.02, 0.028, -0.02))
            p = seat(path, way[:, None] + cols * fat[:, None], np.broadcast_to((top - t * long)[:, None], (n + 1, 3)), bulge * (1 - 0.6 * t[:, None]) + 0.012)
            k = lambda i, j: i * 3 + j
            m = smooth(quads(p.reshape(-1, 3), [(k(i, j), k(i + 1, j), k(i + 1, j + 1), k(i, j + 1)) for i in range(n) for j in range(2)], "Plaster", np.zeros(((n + 1) * 3, 2))), 80)
            m.m = np.full(len(m.p), BARE)  # 그림 없이 제 빛깔만 갖는다. 회벽의 그림은 누레서 석회로 읽히지 않는다
            face = np.array([np.interp(s0, g.run(path), path[1][:, q]) for q in (0, 1)])
            if m.n[:, 0].mean(0)[[0, 2]] @ face < 0:
                m = v.Mesh(m.p[:, ::-1], -m.n[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1])
            m = m.tint(*(tone * g.dice.uniform(0.8, 1.1) * np.array(LIME)))
            g.blend(m, ease(-0.1, 0.7, g.solid_noise(m.p * (1, 0.4, 1), 4.0, seed + 9)) * 0.6, (0.60, 0.57, 0.46))
            g.blend(m, ease(0.25, 1.0, (top - m.p[..., 1]) / long) * 0.75, (0.42, 0.42, 0.36))
            group.append(m)
        out.append(join(group))
    return out


def ledge(path, y, tall=0.42, out=0.24):
    """벽을 한 바퀴 두른 닳은 띠돌. 단과 단의 이음을 덮는다."""
    total, m = g.run(path)[-1], []
    cut = g.split(total, 1.1, 2.0)
    for a, c in zip(cut, cut[1:]):
        t = stone(c - a - 0.02, tall, 0.62, 54, 0.04, 0.12, 6)
        x, z = seat(path, (a + c) / 2, y, out - 0.31)[[0, 2]]
        way = np.array([np.interp((a + c) / 2, g.run(path), path[1][:, k]) for k in (0, 1)])
        m.append(g.set_(t, (x, y + tall / 2, z), np.cross((0, 1, 0), (way[0], 0, way[1]))))
    return m


def ashlar(path, low, high, seed, bare=0.0, holes=(), course=(0.62, 0.98), long=(1.0, 2.3), top=None):
    """모서리가 닳은 큰 돌을 단으로 쌓은 벽의 낯. `bare`만큼 겉돌이 빠졌다. 빠진 데에는 막돌이 드러난다."""
    keep = lambda p: 0.75 - bare + 0.75 * g.solid_noise(p, 0.16, seed) + 0.35 * g.solid_noise(p, 0.6, seed + 1) + loft.dice.normal(0, 0.05, len(p))
    m = loft.clad(path, low, top or (lambda s: high), keep, holes, course, long, (-0.02, 0.09))
    return [backing(path, low, high, holes), m]


def weathered(m, seed, low):
    """물때와 위아래의 얼룩. 석회가 흐른 데는 밝게, 새는 데는 어둡게 섞였다. 굳은 석회는 제 빛깔을 지킨다."""
    m = join(m)
    lime = m.m == BARE
    own = m.c.copy()
    m = well.stained(m, seed, low)
    warm = g.solid_noise(m.p, 0.21, seed + 5)
    rock = (m.m == v.SLOTS.index("Hewn")) | (m.m == v.SLOTS.index("Mossy")) | (m.m == v.SLOTS.index("Rubble"))
    # 황토가 배어 누렇게 바랜 석회석이다. 회색 돌이 아니다.
    g.blend(m, rock[:, None] * (0.80 + 0.35 * warm), (1.16, 0.93, 0.66))
    pale = g.solid_noise(m.p * (1, 0.12, 1), 0.7, seed + 6)
    g.blend(m, ease(0.25, 0.8, pale) * 0.7, (1.45, 1.40, 1.26))
    m.c = np.clip(m.c, 0, 1)
    m.c[lime] = own[lime]
    return m


def coat(r, half, low, high, seed, much, inward=True, free=lambda a, y: True, grid=(34, 26)):
    """돌 위에 바른 황토 회벽이 떨어지고 남은 것. `much`가 0이면 절반쯤, 0.4면 거의 다 남았다. 밑과 물길에서 먼저 떨어졌다."""
    a, y = np.meshgrid(np.linspace(-half, half, grid[0]), np.linspace(low, high, grid[1]), indexing="ij")
    q = at(r, a, y)
    f = much + 0.95 * g.solid_noise(q, 0.22, seed + 11) + 0.45 * g.solid_noise(q, 0.9, seed + 12) - 0.5 * ease(1.6, 0.0, y - low) - 0.35 * ease(1.2, 0.0, high - y)
    f = np.where(np.vectorize(free)(a, y), f, -1.0)
    rr = r - (0.15 - 0.07 * ease(0.35, 0.0, f)) * (1 if inward else -1)
    q = at(1, a, 0) * rr[..., None]
    q[..., 1] = y
    return well.limed(q, a, f, r, inward)


def girt(r, half, y, inward=True, deep=0.34):
    """벽을 가로지르는 참나무 띠장과 그것을 받친 쇠꺾쇠. 회벽이 여기서 끊긴다."""
    s = 1 if inward else -1
    cut = np.linspace(-half, half, max(2, round(half / 2.6)) + 1)
    m = [beam(at(r - s * 0.14, c - 0.06, y), at(r - s * 0.14, e + 0.06, y), 0.26, deep, "Oak", (0, 1, 0), 1).tint(g.dice.uniform(0.75, 1)) for c, e in zip(cut, cut[1:])]
    return m + [hung(block(0.16, 0.46, 0.07, "Iron").move(0, 0, 0.31), c, y, r, inward) for c in cut[1:-1]]


def hung(m, a, y, r, inward=True):
    return b.hung(m, a, y, r) if inward else b.out(m, a, y, r)


def ink(path, y, seed):
    """석공이 튕긴 먹줄. 벽을 가로지르며, 돌이 빠진 데서 끊기고 번졌다."""
    total, m = g.run(path)[-1], []
    s = np.arange(0.2, total - 0.2, 0.5)
    for k, a in enumerate(s):
        if noise(np.array(a * 0.7), np.array(3.0), seed) > 0.42:
            continue
        p = seat(path, np.array((a, a + 0.52, a + 0.52, a)), np.array((y - 0.014, y - 0.014, y + 0.014, y + 0.014)) + 0.006 * math.sin(a * 5), 0.115)
        q = quads(p, [(0, 1, 2, 3)], "Iron", np.zeros((4, 2)))
        if q.n[0, 0][[0, 2]] @ path[1][len(path[1]) // 2] < 0:
            q = v.Mesh(q.p[:, ::-1], -q.n[:, ::-1], q.u[:, ::-1], q.m, q.c[:, ::-1])
        m.append(q.tint(*INK))
    return m


def tally(seed):
    """먹줄 밑에 끌로 새긴 날수. 다섯마다 비스듬히 그었다. 원점이 가운데이고 z를 본다."""
    out = [skinned(v.refine(block(2.1, 0.86, 0.16), 0.5), "Hewn").tint(0.95).move(0, 0, 0.0)]
    x = -0.86
    for k in range(17):
        if k % 5 == 4:
            out.append(block(0.52, 0.026, 0.012, "Iron").spin(34, "z").move(x - 0.19, 0.0, 0.083).tint(*INK))
            x += 0.13
        else:
            tall = 0.42 + g.dice.uniform(-0.05, 0.05)
            out.append(block(0.024, tall, 0.012, "Iron").spin(g.dice.normal(0, 3), "z").move(x, 0.02, 0.083).tint(*INK))
            x += 0.105
    return join(out)


def sockets(path, y, seed, r, inward=True, every=5.4, stubs=True):
    """걷어 낸 옛 마루의 들보 구멍. 몇은 부러진 도막이 남았고 밑으로 녹물과 석회가 흘렀다."""
    m = []
    for n, a in enumerate(np.arange(-BAY / 2 + 2.9, BAY / 2 - 1.5, every)):
        m.append(hung(skinned(block(0.58, 0.62, 0.10), "Rubble").tint(0.05), a, y, r, inward).move(0, 0, 0))
        for s in (-1, 1):
            m.append(hung(stone(0.24, 0.80, 0.34, 40, 0.03, 0.08, 4).move(s * 0.42, 0, 0.0), a, y, r, inward))
        m.append(hung(stone(1.25, 0.26, 0.42, 46, 0.03, 0.08, 4).move(0, 0.46, 0.03), a, y, r, inward))
        if stubs and n % 2 == seed % 2:
            deep = g.dice.uniform(0.5, 1.5) * (1 if inward else -1)
            m.append(beam(at(r + (0.3 if inward else -0.3), a, y - 0.02), at(r - deep, a, y - 0.08), 0.44, 0.46, "Dark", detail=2))
    return m


def wall(kind, r=WALL, inward=True):
    """벽 한 칸(20도, 높이 14). 0 들보 구멍, 1 회칠이 떨어진 데와 먹줄과 날수, 2 널을 덧댄 데, 3 갈라져 꺾쇠로 꿰맨 데와 쇠고리."""
    seed, half = 7000 + 60 * kind + (0 if inward else 7), BAY / 2 + 0.35
    path = curved(r, half, inward)
    total = g.run(path)[-1]
    m = ashlar(path, 0.0, TALL, seed, (0.08, 0.40, 0.26, 0.16)[kind])
    m += ledge(path, 0.0)
    m += tears(path, 0.5, TALL - 0.3, (20, 11, 13, 17)[kind])
    if kind == 0:
        m += sockets(path, 6.4, seed, r, inward) + girt(r, half, 9.4, inward) + [coat(r, half, 9.7, TALL - 0.1, seed, 0.30, inward), coat(r, half, 1.4, 5.4, seed + 3, 0.04, inward)]
    if kind == 1:
        a, y = np.meshgrid(np.linspace(-half + 0.4, half - 0.4, 46), np.linspace(3.6, TALL - 0.4, 40), indexing="ij")
        q = at(r, a, y)
        f = 0.55 - 0.9 * ease(1.0, 5.0, np.abs(y - 9.2)) + 0.9 * g.solid_noise(q, 0.30, seed + 11) + 0.4 * g.solid_noise(q, 1.2, seed + 12) - 0.25
        rr = r - (0.15 - 0.07 * ease(0.4, 0.0, f)) * (1 if inward else -1)
        q = at(1, a, 0) * rr[..., None]
        q[..., 1] = y
        m.append(well.limed(q, a, f, r, inward))
        m += ink(path, 3.05, seed)
        m.append(hung(tally(seed), 3.5, 2.30, r - 0.06, inward))
    if kind == 2:
        m += girt(r, half, 9.75, inward) + [coat(r, half, 10.0, TALL - 0.1, seed, 0.34, inward), coat(r, half, 0.8, 9.4, seed + 3, 0.10, inward, lambda a, y: not (-6.4 < a < 3.4 and 3.6 < y < 9.2))]
    if kind == 3:
        m.append(coat(r, half, 1.0, TALL - 0.1, seed, 0.16, inward, lambda a, y: abs(a - math.degrees((0.26 * (y - 6)) / r)) > 1.7))
    if kind == 2:  # 허물어진 데에 가로 널을 대고 버팀목으로 눌렀다
        for k in range(9):
            a0, a1 = -5.6 + g.dice.uniform(-0.6, 0.6), 2.6 + g.dice.uniform(-0.9, 0.6)
            y = 4.2 + 0.47 * k
            if k == 5:
                a1 -= 3.1  # 부러진 널
            for c, e in zip(np.linspace(a0, a1, 4), np.linspace(a0, a1, 4)[1:]):
                s = 1 if inward else -1
                m.append(beam(at(r - s * 0.20, c - 0.05, y), at(r - s * 0.20, e + 0.05, y + g.dice.normal(0, 0.02)), 0.09, 0.43, "Dark" if g.dice.random() < 0.35 else "Oak", (0, 1, 0), 0).tint(g.dice.uniform(0.6, 0.95)))
        for a in (-4.6, -1.4, 1.7):
            s = 1 if inward else -1
            m.append(beam(at(r - s * 0.34, a, 3.7), at(r - s * 0.34, a, 8.9), 0.30, 0.22, "Oak", at(1, a), 2))
            m += [hung(block(0.09, 0.09, 0.05, "Iron").spin(45, "z").move(0, 0, 0.47), a, y, r, inward) for y in (4.2, 6.1, 8.0)]
    if kind == 3:
        y = np.linspace(0.9, 12.2, 34)
        x = 0.26 * (y - 6) + 0.55 * noise(y * 0.7, y * 0, seed) + 0.22 * noise(y * 2.9, y * 0 + 4, seed)
        gap = 0.075 * np.sin(np.linspace(0.12, 3.0, 34)) * (1 + 0.5 * noise(y * 3, y * 0 + 8, seed)) + 0.008
        for k in range(33):  # 줄눈을 타고 꺾이며 벌어진 틈
            rows = [(x[i] + side * gap[i], y[i], 0.10) for i in (k, k + 1) for side in (-1, 1)]
            q = quads(rows, [(0, 1, 3, 2)], "Rubble", np.zeros((4, 2)))
            m.append(hung(q.tint(0.05), 0, 0, r, inward))
        crack = list(zip(x[::4], y[::4]))
        for x, y in crack[1:-1:2]:
            m += [hung(block(1.3, 0.11, 0.06, "Iron").move(x, y, 0.13), 0, 0, r, inward)] + [hung(block(0.10, 0.30, 0.08, "Iron").move(x + s * 0.62, y, 0.12), 0, 0, r, inward) for s in (-1, 1)]
        m.append(hung(v.hoop(0.24, 0.055).move(0, -0.26, 0.22), 6.4, 4.6, r, inward))
        m.append(hung(join([block(0.34, 0.34, 0.06, "Iron").spin(45, "z").move(0, 0, 0.10), block(0.09, 0.12, 0.24, "Iron").move(0, 0, 0.18)]), 6.4, 4.6, r, inward))
    return b.sooty(weathered(m, seed + 21, -1), seed + 23, 0.0, 0.22)


def gate(r=WALL, inward=True):
    """문이 난 칸. 문지방이 원점의 높이이고 밑으로 2가 더 있다."""
    seed, half = 7300 + (0 if inward else 7), BAY / 2 + 0.35
    path = curved(r, half, inward)
    middle, (wide, spring) = g.run(path)[-1] / 2, DOOR
    round_ = lambda more: lambda y: wide + more if y < spring else math.sqrt(max((wide + more) ** 2 - (y - spring) ** 2, 0))
    m = ashlar(path, -2.0, TALL, seed, 0.10, [(middle, round_(0.42), 0.0, spring + wide + 0.46)])
    m[0] = backing(path, -2.0, TALL, [(middle, round_(0.0), 0.0, spring + wide + 0.2)], (np.arange(middle - 3.0, middle + 3.01, 0.2), np.arange(0.0, spring + wide + 0.7, 0.2))).tint(2.1)  # 홍예 곁의 귀는 막돌로 메웠다
    near = lambda s, y: abs(s - middle) > 3.3 or not -1.0 < y < 5.4
    m += tears(path, -1.5, TALL - 0.3, 15, near) + ledge(path, 5.9)
    m += girt(r, half, 7.4, inward) + [coat(r, half, 7.7, TALL - 0.1, seed, 0.34, inward), coat(r, half, 0.7, 5.8, seed + 3, 0.12, inward, lambda a, y: abs(math.radians(a) * r) > 3.5)]
    m.append(hung(framed(well.flat_path(6), 6, 0, wide, spring, 110), 0, 0, r - 0.06 * (1 if inward else -1), inward))
    return b.sooty(weathered(m, seed + 21, -3), seed + 23, 0.0, 0.22)


def pier():
    """벽에 붙어 선 버팀기둥. 벽 두 칸의 이음을 덮는다. 높이 14, 폭 1.9이고 0도의 r 34에 붙는다."""
    m, y, k = [], 0.0, 0
    while y < TALL - 0.05:
        tall = min(g.dice.uniform(0.62, 0.92), TALL - y)
        if TALL - y - tall < 0.35:
            tall = TALL - y
        wide = 1.95 + (0.32 if k % 2 else 0.0)
        cuts = (-wide / 2, wide * g.dice.uniform(-0.2, 0.2), wide / 2) if k % 2 else (-wide / 2, wide / 2)
        for a, c in zip(cuts, cuts[1:]):
            m.append(b.hung(stone(c - a - 0.015, tall - 0.015, 1.30, 48, 0.05, 0.16, 8).move((a + c) / 2, 0, 0.0), 0, y + tall / 2, WALL))
        y, k = y + tall, k + 1
    m.append(b.hung(stone(2.7, 0.5, 1.7, 90, 0.05, 0.16, 8), 0, 0.22, WALL))
    front = (np.array([(WALL - 0.66, -0.85), (WALL - 0.66, 0.85)]), np.array([(-1.0, 0.0), (-1.0, 0.0)]))
    m += tears(front, 0.4, TALL - 0.4, 3)
    return weathered(m, 7401, -1)


def lining():
    """갱의 속벽 45도. 반지름 13, 높이 10. 밧줄에 닳은 골과 오래 흐른 물의 석회."""
    path = curved(SHAFT, 22.7, True)
    m = ashlar(path, 0.0, 10.0, 7500, 0.18, (), (0.5, 0.8), (0.8, 1.7)) + tears(path, 0.3, 9.8, 12)
    m += girt(SHAFT, 22.7, 1.0) + girt(SHAFT, 22.7, 5.4) + ink(path, 4.3, 7502)
    m += [coat(SHAFT, 22.7, 5.7, 9.9, 7504, 0.22, grid=(40, 16)), coat(SHAFT, 22.7, 1.3, 5.1, 7506, 0.10, grid=(40, 16))]
    m += [b.hung(skinned(block(0.5, 0.5, 0.10), "Rubble").tint(0.05).move(0, 0, 0.12), a, 7.6, SHAFT) for a in (-17, -8, 3, 12)]
    return b.sooty(weathered(m, 7521, 1), 7523, 0.0, 0.2)


def rim():
    """갱의 테 45도. 안쪽 모서리가 밧줄에 패였고 쇠꺾쇠로 물렸다. 반지름 13에서 14.5, 윗면이 0.45다."""
    m = []
    for a in np.arange(-22.5, 22.4, 7.5) + 3.75:
        t = stone(math.radians(7.5) * 13.75 - 0.02, 0.62, 1.55, 130, 0.06, 0.2, 9)
        x = t.p[..., 0]
        t.p[..., 1] -= 0.10 * np.exp(-((x - 0.3) / 0.10) ** 2) * ease(0.3, 0.75, t.p[..., 2]) * (t.p[..., 1] > 0)
        m.append(b.hung(t, a, 0.14, 13.75))
        m.append(b.hung(join([block(0.70, 0.05, 0.07, "Iron")] + [block(0.07, 0.10, 0.09, "Iron").move(s * 0.33, -0.02, 0) for s in (-1, 1)]).move(0, 0, -0.25), a + 3.75, 0.47, 13.75))
    return finish(m, 7550, 0.6, moss=0.35)


def floor():
    """무너져 가장자리만 남은 옛 마루 45도. 벽 쪽 한 줄만 돌판이고 나머지는 부러지고 빠진 널이다. 밑은 들보다. 윗면이 0이고 벽(34)에서 23 안팎까지 남았다."""
    m = []
    edge = lambda a: 23.4 + 1.5 * math.sin(math.radians(a) * 8) + 0.9 * math.sin(math.radians(a) * 24 + 1)  # 45도마다 되풀이되어 이웃과 이어진다
    for r0 in np.arange(22.4, 34.4, 1.5):
        n = round(math.radians(45) * (r0 + 0.75) / 2.1)
        for k in range(n):
            a = -22.5 + 45 * (k + 0.5) / n
            if r0 < 31.0:
                continue
            t = stone(math.radians(45) * (r0 + 0.75) / n - 0.03, 0.26, 1.46, 44, 0.03, 0.12, 5)
            m.append(b.hung(t.spin(g.dice.normal(0, 1.2)), a, -0.15 + g.dice.uniform(-0.05, 0.02), r0 + 0.75))
    for k, r in enumerate(np.arange(23.2, 31.2, 0.52)):  # 둘레를 따라 깐 널. 몇 장은 빠지고 끝이 부러졌다
        for a in np.arange(-22.5, 22.4, 11.25) + 5.6 * (k % 2) - 2.8:
            if r < edge(a + 5.6) - 0.3 or g.dice.random() < 0.10:
                continue
            short = g.dice.uniform(1.5, 6.0) if r < edge(a + 5.6) + 1.6 and g.dice.random() < 0.6 else 0.1
            m.append(beam(at(r, max(a, -22.5) + 0.05, -0.05 + g.dice.uniform(-0.04, 0.02)), at(r, min(a + 11.25, 22.5) - short, -0.05 + g.dice.uniform(-0.05, 0.02)), 0.49, 0.10, "Dark" if g.dice.random() < 0.4 else "Oak", (0, 1, 0), 0).tint(*(g.dice.uniform(0.62, 1.0) * np.array((1.0, 0.92, 0.80)))))
    for k in range(26):  # 가장자리에서 부서져 남은 돌
        a = g.dice.uniform(-22, 22)
        s = g.dice.uniform(0.22, 0.7)
        m.append(b.hung(stone(s * 1.3, s * 0.7, s, 30, 0.05, 0.16, 5).spin(g.dice.uniform(0, 360)).spin(g.dice.uniform(-20, 20), "x"), a, 0.14 * s, g.dice.uniform(edge(a) + 0.6, 33.2)))
    for a in np.arange(-22.5, 22.4, 5.625) + 2.8125:  # 벽에 박힌 살. 끝이 부러졌다
        end = edge(a) - g.dice.uniform(0.1, 1.9)
        m.append(beam(at(35.0, a, -0.62), at(end, a, -0.66), 0.42, 0.50, "Oak", detail=2))
        m.append(beam(at(34.0, a, -4.4), at(28.6, a, -0.85), 0.30, 0.34, "Dark", detail=1))
    for r in np.arange(24.6, 34, 1.15):
        for a in np.arange(-22.5, 22.4, 11.25):
            if r > edge(a + 5.6) + 0.4:
                m.append(beam(at(r, a - 0.2, -0.33), at(r, a + 11.4, -0.33), 1.08, 0.07, "Dark" if g.dice.random() < 0.5 else "Oak", (0, 1, 0), 0).tint(g.dice.uniform(0.5, 0.9)))
    return finish(m, 7600, 1.4, 10, moss=0.35)


# --- 길 --------------------------------------------------------------------------

def vault():
    """본당 궁륭의 등 한 칸, 8 x 8. 가운데가 1.1 솟고 네 모서리가 골이다. 막돌에 회를 바른 위로 삼백 년 묵은 먼지와 부스러기가 앉았고, 골에는 물이 흐른 자국이 있다. 원점은 골의 높이다."""
    n = 14
    x, z = np.meshgrid(np.linspace(-4.02, 4.02, n + 1), np.linspace(-4.02, 4.02, n + 1), indexing="ij")
    rise = lambda q: np.sqrt(np.clip(1 - (q / 4.02) ** 2, 0, 1))
    y = 1.1 * np.minimum(rise(x), rise(z)) ** 0.8 * 0.6 + 0.44 * rise(x) * rise(z)
    p = np.stack([x, y, z], -1)
    p[..., 1] += 0.05 * g.solid_noise(p, 0.8, 7905)
    k = lambda i, j: i * (n + 1) + j
    faces = [(k(i, j), k(i, j + 1), k(i + 1, j + 1), k(i + 1, j)) for i in range(n) for j in range(n)]
    m = smooth(quads(p.reshape(-1, 3), faces, "Plaster", np.stack([x / 3.4, z / 3.4], -1).reshape(-1, 2)), 60)
    if m.n[..., 1].mean() < 0:
        m = v.Mesh(m.p[:, ::-1], -m.n[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1])
    m = m.tint(0.62, 0.52, 0.40)
    g.blend(m, 0.6 * ease(-0.3, 0.6, g.solid_noise(m.p, 0.5, 7907)), (0.70, 0.66, 0.60))
    g.blend(m, ease(0.45, 0.0, m.p[..., 1]) * 0.7, (0.45, 0.44, 0.40))
    out = [m]
    for q in (-2.7, 0.0, 2.7):  # 등에 얹힌 띠돌 갈비
        for s in np.arange(-3.6, 3.7, 0.9):
            top = 1.1 * float(np.minimum(rise(q), rise(s))) ** 0.8 * 0.6 + 0.44 * float(rise(q) * rise(s))
            out.append(stone(0.42, 0.26, 0.84, 34, 0.03, 0.10, 4).move(q, top + 0.03, s).tint(1.0, 0.86, 0.66))
    for _ in range(16):
        s = g.dice.uniform(0.10, 0.34)
        out.append(stone(s * 1.3, s * 0.7, s, 12, 0.05, 0.16, 3).spin(g.dice.uniform(0, 360)).move(g.dice.uniform(-3.8, 3.8), 0.75 + 0.2 * s, g.dice.uniform(-3.8, 3.8)))
    return join(out)


def flag(k):
    """길에 까는 닳은 돌판 하나. 1.5 × 1.0에 두께 0.30, 윗면이 원점이다. 가운데가 발에 닳아 얕게 팼다."""
    m = stone(1.49, 0.30, 0.99, 150, 0.03 + 0.01 * k, 0.12 + 0.03 * k, 7, "Hewn")
    x, y, z = np.moveaxis(m.p, 2, 0)
    m.p[..., 1] = y - 0.15 - 0.02 * (y > 0) * np.exp(-(x / 0.5) ** 2 - (z / 0.4) ** 2)
    return finish([m], 7700 + k, 0.35, 10, moss=0.18, soot=0.15).tint(1.0, 0.86, 0.66)


def curb(k):
    """허리 높이까지 쌓은 돌 턱의 한 토막. 폭 1.2, 높이 1.0, 두께 0.6이다. 쐐기 자국이 남은 새로 깎은 돌이다."""
    m = [stone(1.19, 0.56, 0.60, 110, 0.03, 0.10, 6, "Hewn").move(0, 0.28, 0)]
    cut = 0.18 if k else -0.22
    m += [stone(0.59 + s * cut, 0.42, 0.58, 90, 0.03, 0.12, 6, "Hewn").move(s * (0.30 - s * cut / 2) , 0.78, 0) for s in (-1, 1)]
    m += [block(0.035, 0.12, 0.02, "Iron").tint(0.2).move(x, 0.50, z) for x in (-0.4, -0.1, 0.2, 0.45) for z in (-0.30, 0.30)]
    return finish(m, 7720 + k, 0.35, 10, moss=0.0, soot=0.1)


def panel(kind):
    """곧은 돌벽 한 폭. 폭 4.0, 높이 4.4이고 z를 본다. 굴과 지하실의 벽이다."""
    path = straight(4.08, 0.0)
    m = ashlar(path, -0.2, 4.4, 7740 + kind, (0.12, 0.42)[kind], (), (0.45, 0.75), (0.7, 1.5)) + tears(path, 0.1, 4.2, (1, 0)[kind])
    if kind:
        m += [beam((x, -0.2, 0.16), (x, 4.4, 0.16), 0.26, 0.24, "Oak", (0, 0, 1), 2) for x in (-1.35,)]
    return b.sooty(weathered(m, 7760 + kind, 0), 7770 + kind, 0.0, 0.3)


# --- 문과 등 ---------------------------------------------------------------------

def leaves(half, high, lean):
    """안으로 열린 두 문짝."""
    return [g.leaf(half - 0.03, high).spin(s * (90 - lean) + 180 * (s > 0)).move(s * (half - 0.02 - math.sin(math.radians(90 - lean)) * 0.0 - math.cos(math.radians(90 - lean)) * 0 - 0.10), 0.02, -0.75 - half / 2) for s in (-1, 1)]


def dark(w, h, d, x, y, z, k):
    return skinned(v.refine(block(w, h, d), 0.8), "Rubble").tint(k).move(x, y, z)


def door():
    """벽에 난 문의 속. 활짝 열린 두 짝과 벽의 두께, 그 너머의 어둠이다. 문지방의 가운데가 원점이고 나오는 쪽(z)을 본다."""
    half, high = DOOR[0], DOOR[0] + DOOR[1]
    m = leaves(half, high - 1.0, 12)
    m += [dark(2 * half + 0.9, high + 1.4, 0.3, 0, high / 2, -3.6, 0.05), dark(2 * half + 0.6, 0.4, 3.4, 0, high + 0.22, -1.95, 0.22), dark(2 * half + 0.4, 0.4, 3.5, 0, -0.22, -1.90, 0.5)]
    m += [dark(0.4, high + 0.6, 3.4, s * (half + 0.24), high / 2, -1.95, 0.35) for s in (-1, 1)]
    m += [beam((s * (half - 0.06), 0, -0.52), (s * (half - 0.06), high - 0.9, -0.52), 0.20, 0.24, "Oak", (0, 0, 1), 1) for s in (-1, 1)]
    m += [stone(1.55, 0.24, 1.15, 90, 0.04, 0.14, 7).move(x, -0.11, 0.02) for x in (-1.62, 0.0, 1.62)]  # 닳은 문지방
    return finish(m, 7800, 0.9)


def portal():
    """둥근 벽이 없는 데에 선 문. 문틀과 그 둘레의 돌벽 한 폭이 `door` 앞에 선다."""
    half, spring = DOOR
    path = straight(8.4, 0.0)
    round_ = lambda y: half + 0.42 if y < spring else math.sqrt(max((half + 0.42) ** 2 - (y - spring) ** 2, 0))
    m = ashlar(path, -0.4, 6.6, 7820, 0.15, [(4.2, round_, 0.0, spring + half + 0.46)], (0.5, 0.85), (0.8, 1.7), lambda s: 6.2 - 0.5 * abs(math.sin(s * 1.7)))
    m += tears(path, 0.2, 6.0, 5, lambda s, y: abs(s - 4.2) > 3.2 or y > 5.2)
    m.append(framed(well.flat_path(6), 6, 0, half, spring, 90).move(0, 0, 0.06))
    m.append(dark(8.4, 1.6, 0.7, 0, 5.5, -0.46, 0.4))
    m += [dark(1.5, 6.6, 0.7, s * 3.45, 2.9, -0.46, 0.4) for s in (-1, 1)]
    return weathered(m, 7840, 0)


def amber():
    """호박빛 작업등. 벽에 박은 쇠 팔에 걸린 큰 유리등이고 뒤에 두드려 편 놋 갓이 있다. 원점이 벽에 박힌 자리이고 z로 0.95 나온다."""
    m = [block(0.30, 0.62, 0.05, "Iron").move(0, 0, 0.02), g.rod((0, 0.10, 0.02), (0, 0.16, 1.02), 0.032), g.rod((0, -0.24, 0.02), (0, 0.12, 0.62), 0.024)]
    m += [block(0.07, 0.07, 0.05, "Iron").spin(45, "z").move(x, y, 0.06) for x in (-0.10, 0.10) for y in (-0.24, 0.24)]
    m += [v.hoop(0.06, 0.022).spin(90).move(0, 0.07, 0.95)]
    y = -0.90
    m += [b.turned([(y - 0.03, 0.0), (y - 0.03, 0.22), (y + 0.05, 0.24), (y + 0.09, 0.17), (y + 0.09, 0.0)], "Iron", 18).move(0, 0, 0.95)]
    m += [b.turned([(-0.32, 0.20), (-0.28, 0.23), (-0.16, 0.13), (-0.10, 0.07), (-0.02, 0.06), (0.0, 0.0)], "Iron", 18).move(0, 0, 0.95)]
    m += [g.rod((0.215 * math.cos(q), y + 0.04, 0.95 + 0.215 * math.sin(q)), (0.215 * math.cos(q), -0.28, 0.95 + 0.215 * math.sin(q)), 0.013) for q in np.arange(6) * math.pi / 3 + 0.3]
    m += [v.hoop(0.215, 0.018).spin(90, "x").move(0, h, 0.95) for h in (-0.70, -0.48)]
    return b.oiled(v.refine(join(m), 0.25), 7850, 0.6)


def globe():
    """작업등의 유리. 가운데가 밝고 위가 그을렸다. 원점은 `amber`와 같다."""
    rows = [(-0.83, 0.13), (-0.76, 0.175), (-0.58, 0.19), (-0.40, 0.175), (-0.31, 0.12)]
    p, n, c = [], [], []
    for (y0, r0), (y1, r1) in zip(rows, rows[1:]):
        for k in range(16):
            q0, q1 = math.tau * k / 16, math.tau * (k + 1) / 16
            for tri in (((y0, r0, q0), (y1, r1, q1), (y0, r0, q1)), ((y0, r0, q0), (y1, r1, q0), (y1, r1, q1))):
                p.append([(r * math.cos(q), y, 0.95 + r * math.sin(q)) for y, r, q in tri])
                n.append([(math.cos(q), 0, math.sin(q)) for y, r, q in tri])
                c.append([np.ones(3) * float(1 - 0.6 * ease(-0.55, -0.31, y)) for y, r, q in tri])
    p = np.array(p, float)
    m = v.Mesh(p, np.array(n, float), np.zeros((len(p), 3, 2)), BARE, np.array(c, float))
    out = np.einsum("ti,ti->t", np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0]), m.n[:, 0]) < 0
    m.p[out], m.n[out], m.c[out] = m.p[out][:, ::-1], m.n[out][:, ::-1], m.c[out][:, ::-1]
    return m


def hook():
    """석공이 벽에 박은 쇠 등걸이. 원점이 벽이고 고리는 z로 0.62에 있다."""
    m = [block(0.13, 0.42, 0.04, "Iron").move(0, 0, 0.02), g.rod((0, 0.08, 0.02), (0, 0.15, 0.62), 0.020), g.rod((0, -0.14, 0.02), (0, 0.11, 0.40), 0.015)]
    m += [g.rod(a, c, 0.017) for a, c in (((0, 0.15, 0.62), (0, 0.04, 0.70)), ((0, 0.04, 0.70), (0, -0.04, 0.63)), ((0, -0.04, 0.63), (0, 0.01, 0.56)))]
    return b.oiled(v.refine(join(m), 0.25), 7870, 0.5)


def grate():
    """들어 올리는 창살. 밑의 가운데가 원점이고 폭 5.0, 높이 4.6이다. 참나무 틀에 쇠를 씌웠고 끝이 뾰족하다."""
    w, high, m = 5.0, 4.6, []
    for x in np.linspace(-w / 2 + 0.10, w / 2 - 0.10, 11):
        m.append(beam((x, 0.24, 0), (x, high, 0), 0.14, 0.13, "Oak", (0, 0, 1), 1))
        m.append(g.lathe([(0, 0), (0.30, 0.085), (0.36, 0.085), (0.36, 0)], "Iron", 6).spin(-90, "x").move(x, 0, 0))
    for y in np.linspace(0.75, high - 0.15, 6):
        m.append(beam((-w / 2, y, 0.05), (w / 2, y, 0.05), 0.12, 0.15, "Dark", (0, 1, 0), 1))
        m += [block(0.085, 0.085, 0.04, "Iron").spin(45, "z").move(x, y, 0.13) for x in np.linspace(-w / 2 + 0.10, w / 2 - 0.10, 11)[::2]]
    m += [block(w, 0.16, 0.05, "Iron").move(0, high - 0.02, s * 0.10) for s in (-1, 1)] + [v.hoop(0.16, 0.05).move(s * 1.4, high + 0.18, 0) for s in (-1, 1)]
    return finish(m, 7880, 0.6)


MODELS = {
    **{f"KeeWall{k}": (lambda k=k: wall(k)) for k in range(4)},
    "KeeGate": gate, "KeeOuter": lambda: wall(0, OUTER, False), "KeeOuterGate": lambda: gate(OUTER, False), "KeePier": pier,
    "KeeLining": lining, "KeeRim": rim, "KeeFloor": floor,
    "KeeFlag0": lambda: flag(0), "KeeFlag1": lambda: flag(1), "KeeFlag2": lambda: flag(2), "KeeCurb0": lambda: curb(0), "KeeCurb1": lambda: curb(1),
    "KeePanel0": lambda: panel(0), "KeePanel1": lambda: panel(1),
    "KeeDoor": door, "KeePortal": portal, "KeeAmber": amber, "KeeAmberGlass": globe, "KeeHook": hook, "KeeGrate": grate, "KeeVault": vault,
}


def build(path, models, only="", own=True):
    """모형을 지어 `path`에 적는다. `own`이 아니면 그림 없이 재질의 이름만 적는다."""
    v.bpy.ops.wm.read_factory_settings(use_empty=True)
    here = Path(__file__).parent
    v.BEAMS = [hewn(3, 1), hewn(8, 2), hewn(16, 3)]
    meshes, total = {}, 0
    for seed, (name, make) in enumerate(models.items()):
        if only and name not in only.split(","):
            continue
        g.dice, v.rng, loft.dice = (np.random.default_rng(k + seed) for k in (7100, 7300, 7500))
        m = meshes[name] = make()
        lo, hi = m.bounds()
        total += len(m.p)
        assert np.isfinite(m.p).all() and np.isfinite(m.u).all(), name
        print(f"{name:14} {len(m.p):6} {lo.round(2).tolist()} {hi.round(2).tolist()}", flush=True)
    sheets = {}
    if own:
        first, second = kept(here / "belfry.glb"), kept(here / "well.glb")
        sheets = {k: first[k] for k in v.SLOTS[:8]} | {k: second[k] for k in v.SLOTS[8:]}
    v.write(path, meshes, sheets)
    print("삼각형", total, "크기", round(Path(path).stat().st_size / 1e6, 1), "MB")


if __name__ == "__main__":
    build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1])
