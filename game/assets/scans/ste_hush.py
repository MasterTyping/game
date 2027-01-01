"""첨탑의 방2 "등의 방"에만 있는 것. 늙은 일꾼들의 덮인 등과 그것을 건 줄, 쇠판, 바람을 막은 이불과 거적, 둥근 마루와 지붕이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/ste_hush.py -- game/assets/scans/ste_hush.glb [이름,이름]

- 연장은 `steeple.py`의 것이고 그림은 `steeple.glb`의 것을 함께 쓴다.
- 등과 덮개는 걸린 고리가 원점이고 밑으로 늘어진다. 벽에 붙는 것은 벽이 z 0이고 방 안쪽이 +z다.
- 둥근 방의 조각(들보, 쇠판, 널, 마루, 지붕)은 +x가 바깥이다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import gutter as g  # noqa: E402
import keep as k_  # noqa: E402
import steeple  # noqa: E402
import village as v  # noqa: E402
from gutter import stone  # noqa: E402
from village import beam, block, ease, join  # noqa: E402

WALL, TIER, UPPER = 21.9, (17.3, 21.7), 19.5  # `sim::steeple::hush`의 값
TIP, LINES = 9.6, (11.5, 13.2, 14.9, 16.3)
EYE, EAVE, CROWN = 3.0, 15.0, 20.0  # 천장 구멍의 반지름, 처마와 구멍의 높이
STRAW, LINEN = (0.74, 0.60, 0.36), (0.78, 0.70, 0.56)


def aged(m, seed, moss=0.03, dark=0.25, size=0.6):
    return g.aged(v.refine(m, size), seed, moss=moss, far=0.5, rays=10, dark=dark, streak=0.25)


def sheet(p, slot="Canvas", tile=1.2, both=True):
    """점의 그물로 짠 천 한 장. 앞뒤가 다 보인다."""
    n, k = p.shape[:2]
    run = lambda axis: np.cumsum(np.pad(np.linalg.norm(np.diff(p, axis=axis), axis=-1), [(1, 0), (0, 0)] if axis == 0 else [(0, 0), (1, 0)]), axis=axis)
    faces = [(i * k + j, i * k + j + 1, (i + 1) * k + j + 1, (i + 1) * k + j) for i in range(n - 1) for j in range(k - 1)]
    m = v.smooth(v.quads(p.reshape(-1, 3), faces, slot, np.stack([run(0), run(1)], -1).reshape(-1, 2) / tile), 80)
    if not both:
        return m
    back = v.Mesh(m.p[:, ::-1] - m.n[:, ::-1] * 0.012, -m.n[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1])
    return join([m, back.tint(0.8)])


def forged(m, seed, shine):
    """무쇠 그림은 붉은 얼룩이 잘아 발밑에서는 양탄자로 보인다. 쇠의 그림을 걷고 제 빛깔로 칠한다: 검은 쇠, 이음에 앉은 녹, `shine`(0~1)만큼 발에 닳아 허연 데."""
    on = m.m == v.SLOTS.index("Iron")
    p = m.p[on]
    grit = 0.5 + 0.5 * g.solid_noise(p * (1, 1, 2.2), 9.0, seed)
    c = np.array((0.050, 0.049, 0.050)) * (0.75 + 0.5 * grit)[..., None]
    rust = ease(0.15, 0.75, g.solid_noise(p, 1.7, seed + 1) + 0.35 * g.solid_noise(p, 7.0, seed + 2)) * (1 - shine(p))
    c += (np.array((0.085, 0.044, 0.025)) - c) * 0.75 * rust[..., None]
    c += (np.array((0.135, 0.130, 0.122)) - c) * (shine(p) * (0.55 + 0.45 * grit))[..., None]
    m.c[on], m.m[on] = c, k_.BARE
    return m


# --- 등 ----------------------------------------------------------------------------

def body():
    """덮개 속의 등. 무쇠 갓과 밑받침 사이에 유리가 들고, 밑에 임자의 나무패가 달렸다."""
    m = [v.hoop(0.055, 0.016).move(0, -0.055, 0)]
    m += [b.turned([(-0.26, 0.0), (-0.26, 0.165), (-0.235, 0.17), (-0.17, 0.09), (-0.12, 0.06), (-0.10, 0.02), (-0.10, 0.0)], "Iron", 16)]
    m += [b.turned([(-0.68, 0.0), (-0.68, 0.14), (-0.655, 0.165), (-0.62, 0.15), (-0.62, 0.0)], "Iron", 16)]
    m += [g.rod((0.135 * math.cos(q), -0.63, 0.135 * math.sin(q)), (0.135 * math.cos(q), -0.25, 0.135 * math.sin(q)), 0.009) for q in np.arange(4) * math.pi / 2 + 0.4]
    m += [g.rod((0.02, -0.68, 0), (0.03, -0.77, 0), 0.006, "Canvas").tint(*STRAW), block(0.085, 0.15, 0.016, "Oak").spin(6, "z").move(0.032, -0.845, 0).tint(0.95, 0.8, 0.6)]
    return b.oiled(join(m), 9500, 0.5)


def pane():
    """등의 유리. 그림은 게임이 빛으로 칠한다."""
    return b.turned([(-0.62, 0.0), (-0.62, 0.10), (-0.56, 0.122), (-0.34, 0.122), (-0.26, 0.09), (-0.26, 0.0)], "Plaster", 14)


def cover(kind):
    """임자마다 다른 덮개. 0 끈으로 묶은 베, 1 꿰맨 가죽, 2 엎어 씌운 바구니, 3 바가지."""
    seed = 9510 + kind
    if kind == 0:
        q, t = np.meshgrid(np.linspace(0, math.tau, 41), np.linspace(0, 1, 11), indexing="ij")
        r = 0.062 + 0.185 * t ** 0.62 + (0.022 * np.sin(q * 9) + 0.014 * np.sin(q * 5 + 1)) * t
        y = -0.085 - 0.50 * t + 0.035 * np.sin(q * 3 + 0.5) * t
        m = sheet(np.stack([r * np.cos(q), y, r * np.sin(q)], -1), tile=0.5).tint(*LINEN)
        ruff = np.stack([(0.05 + 0.05 * t) * (1 + 0.2 * np.sin(q * 8)) * np.cos(q), -0.085 + 0.07 * t, (0.05 + 0.05 * t) * (1 + 0.2 * np.sin(q * 8)) * np.sin(q)], -1)
        m = join([m, sheet(ruff, tile=0.5).tint(*LINEN), v.hoop(0.066, 0.02).spin(90, "x").move(0, -0.085, 0).tint(0.62, 0.34, 0.24)])
        g.blend(m, ease(-0.35, -0.6, m.p[..., 1]) * 0.7, (0.66, 0.52, 0.38))  # 그을고 손때 묻은 아랫단
    elif kind == 1:
        q, t = np.meshgrid(np.linspace(0.16, math.tau - 0.10, 33), np.linspace(0, 1, 9), indexing="ij")
        r = 0.055 + 0.16 * ease(0.0, 0.45, t) + 0.02 * t
        y = -0.07 - 0.15 * ease(0.0, 0.45, t) - 0.37 * ease(0.35, 1.0, t)
        skin = lambda: sheet(np.stack([r * np.cos(q), y, r * np.sin(q)], -1), "Canvas", 0.9).tint(0.40, 0.25, 0.155)
        m = [skin()]
        for k in range(6):  # 벌어진 솔기를 듬성듬성 꿰맨 끈
            d = -0.24 - 0.055 * k
            m.append(g.rod((0.232, d, 0.045), (0.240, d - 0.02, -0.032), 0.006, "Canvas").tint(0.66, 0.52, 0.34))
        m.append(v.hoop(0.06, 0.02).spin(90, "x").move(0, -0.075, 0).tint(0.5, 0.4, 0.3))
        m = join(m)
        g.blend(m, ease(-0.2, 0.7, g.solid_noise(m.p, 5.0, seed)) * 0.7, (1.45, 1.35, 1.2))  # 닳아 허연 데
    elif kind == 2:
        wide = lambda y: 0.13 + 0.115 * ease(-0.10, -0.34, y)
        m = []
        for n, y in enumerate(np.linspace(-0.11, -0.56, 12)):
            r = wide(y) + 0.005 * (n % 2)
            a = np.linspace(0, math.tau, 23)
            ring = np.stack([np.stack([(r + 0.009 * np.sin(a * 11 + n * math.pi)) * np.cos(a), a * 0 + y + d, (r + 0.009 * np.sin(a * 11 + n * math.pi)) * np.sin(a)], -1) for d in (-0.013, 0.013)], 1)
            m.append(sheet(ring, "Canvas", 0.3).tint(*(np.array(STRAW) * g.dice.uniform(0.72, 1.0))))
        for a in np.arange(14) * math.tau / 14:
            ys = np.linspace(-0.10, -0.58, 5)
            pts = [(wide(y) * math.cos(a), y, wide(y) * math.sin(a)) for y in ys]
            m += [beam(p, q, 0.016, 0.008, "Oak", (math.cos(a), 0, math.sin(a))).tint(0.75, 0.58, 0.38) for p, q in zip(pts, pts[1:])]
        m.append(b.turned([(-0.10, 0.135), (-0.085, 0.10), (-0.08, 0.0)], "Canvas", 14).tint(0.62, 0.48, 0.28))
        m = join(m)
    else:
        t = np.linspace(0.08, math.pi / 2, 11)
        rim = [(-0.36 + 0.27 * math.cos(a), 0.262 * math.sin(a) + 0.004) for a in t[::-1]]
        m = b.turned(rim + [(-0.088, 0.0)], "Plaster", 24)
        inner = b.turned([(y - 0.012, r * 0.95) for y, r in rim], "Plaster", 24)
        m = join([m, v.Mesh(inner.p[:, ::-1], -inner.n[:, ::-1], inner.u[:, ::-1], inner.m, inner.c[:, ::-1]).tint(0.9, 0.8, 0.62)])
        m.p[..., 0] *= 1.06
        m.p[..., 1] += 0.016 * np.sin(np.arctan2(m.p[..., 2], m.p[..., 0]) * 2 + 1)
        m = m.tint(0.80, 0.52, 0.25)
        g.blend(m, ease(0.0, 0.6, g.solid_noise(m.p, 4.0, seed)) * 0.8, (0.62, 0.50, 0.40))
        g.blend(m, ease(0.35, 0.8, g.solid_noise(m.p * (1, 0.3, 1), 9.0, seed + 1)) * 0.6, (0.50, 0.40, 0.32))
        m = join([m, v.hoop(0.05, 0.016).move(0, -0.045, 0)])
    return g.aged(m, seed + 20, moss=0, far=0.25, rays=10, dark=0.35, streak=0.15)


def rail():
    """등을 거는 들보 하나. 바깥쪽 끝은 벽에 박혀 까치발이 받치고, 안쪽 끝의 쇠띠에서 쇠줄이 지붕으로 오른다. 줄마다 밑에 놋 도르래가 물렸다. 들보의 가운데 높이가 y 0이다."""
    m = [beam((TIP, 0, 0), (WALL + 0.2, 0, 0), 0.34, 0.38, "Oak", detail=2)]
    m += [beam((WALL - 0.05, -2.3, 0), (WALL - 2.2, -0.12, 0), 0.24, 0.26, "Oak", (0, 0, 1), 1), beam((WALL - 0.12, -2.6, 0), (WALL - 0.12, 0.5, 0), 0.30, 0.22, "Oak", (1, 0, 0), 1)]
    m += [block(0.12, 0.46, 0.42, "Iron").move(TIP + 0.5, 0, 0), v.hoop(0.11, 0.04).spin(90).move(TIP + 0.5, 0.30, 0), block(0.10, 0.46, 0.42, "Iron").move(WALL - 2.0, 0, 0)]
    for r in LINES:
        m += [block(0.16, 0.10, 0.34, "Iron").move(r, -0.19, 0), g.lathe([(-0.035, 0.0), (-0.035, 0.085), (0.0, 0.065), (0.035, 0.085), (0.035, 0.0)], "Brass", 16).spin(90).move(r, -0.30, 0)]
        m += [block(0.02, 0.22, 0.08, "Iron").move(r + s * 0.055, -0.28, 0) for s in (-1, 1)]
    return aged(join(m), 9540, size=0.9)


def plate():
    """쇠판. 참나무 널에 닳은 무쇠를 씌웠다. 윗면의 가운데가 원점이고, 밟으면 통째로 내려앉는다."""
    half = math.radians(4.1)
    fan = lambda m: v.Mesh(np.stack([m.p[..., 0], m.p[..., 1], m.p[..., 2] * (UPPER + m.p[..., 0]) / UPPER], -1), m.n, m.u, m.m, m.c)
    long, deep = 2 * UPPER * half, TIER[1] - TIER[0] - 0.9
    m = [block(deep, 0.10, long, "Oak").move(0, -0.06, 0)]
    for i in range(3):
        for j in range(2):
            w, d = deep / 3, long / 2
            p = v.refine(block(w - 0.03, 0.025, d - 0.03, "Iron"), 0.10).move((i - 1) * w, 0.0, (j - 0.5) * d)
            p.p[..., 1] -= 0.012 * np.exp(-(((p.p[..., 0]) / 0.8) ** 2 + (p.p[..., 2] / 0.7) ** 2))
            m.append(p.tint(g.dice.uniform(0.8, 1.0)))
            m += [b.turned([(0.0, 0.03), (0.018, 0.022), (0.024, 0.0)], "Iron", 8).move((i - 1) * w + x * (w / 2 - 0.10), 0.01, (j - 0.5) * d + z * (d / 2 - 0.10)) for x in (-1, 1) for z in (-1, 1)]
    for i, x in enumerate(np.arange(-deep / 2 + 0.25, deep / 2 - 0.2, 0.29)):  # 발이 미끄러지지 않게 엇갈려 돋운 날
        for z in np.arange(-long / 2 + 0.25 + 0.145 * (i % 2), long / 2 - 0.2, 0.29):
            m.append(block(0.15, 0.014, 0.035, "Iron").spin(45 if i % 2 else -45).move(x, 0.014 - 0.012 * math.exp(-((x / 0.8) ** 2 + (z / 0.7) ** 2)), z))
    m = fan(forged(join(m), 9550, lambda p: np.exp(-(p[..., 0] ** 2 + p[..., 2] ** 2) / 0.9)))
    return g.aged(m, 9551, moss=0, far=0.3, rays=8, dark=0.3, streak=0)


def treadle():
    """아랫길의 발판. 참나무 틀에 무쇠판 하나를 얹었고 바깥쪽 끝의 고리에 줄을 맨다. 윗면의 가운데가 원점이다."""
    m = [beam((-0.95, -0.05, s * 0.62), (0.95, -0.05, s * 0.62), 0.16, 0.13, "Oak", (0, 1, 0), 1) for s in (-1, 1)] + [beam((s * 0.88, -0.05, -0.70), (s * 0.88, -0.05, 0.70), 0.16, 0.13, "Oak", (0, 1, 0), 1) for s in (-1, 1)]
    top = v.refine(block(1.62, 0.03, 1.10, "Iron"), 0.14)
    top.p[..., 1] -= 0.02 * np.exp(-(top.p[..., 0] ** 2 + top.p[..., 2] ** 2) / 0.16)
    m += [block(0.16, 0.014, 0.035, "Iron").spin(45 if i % 2 else -45).move(x, 0.016 - 0.02 * math.exp(-(x * x + z * z) / 0.16), z) for i, x in enumerate(np.linspace(-0.62, 0.62, 5)) for z in np.linspace(-0.36, 0.36, 3)]
    m += [top] + [b.turned([(0.0, 0.035), (0.02, 0.026), (0.026, 0.0)], "Iron", 8).move(x * 0.70, 0.013, z * 0.44) for x in (-1, 1) for z in (-1, 1)]
    m += [v.hoop(0.08, 0.03).spin(90).move(0.97, 0.05, 0)]
    return aged(forged(join(m), 9557, lambda p: np.exp(-(p[..., 0] ** 2 + p[..., 2] ** 2) / 0.22)), 9557, size=0.5)


def bed():
    """쇠판이 내려앉는 틀. 둘레의 참나무 테와 모서리의 쇠붙이다."""
    half = math.radians(4.1)
    r0, r1 = TIER[0] + 0.45 - UPPER, TIER[1] - 0.45 - UPPER
    at = lambda x, s: (x, 0.02, s * (UPPER + x) * math.tan(half))
    m = [beam(at(r0, s), at(r1, s), 0.18, 0.16, "Oak", (0, 1, 0), 1) for s in (-1, 1)] + [beam(at(r, -1), at(r, 1), 0.18, 0.16, "Oak", (0, 1, 0), 1) for r in (r0, r1)]
    m += [block(0.34, 0.03, 0.34, "Iron").move(*at(r, s)).move(0, 0.085, 0) for r in (r0, r1) for s in (-1, 1)]
    return aged(join(m), 9555, size=0.5)


def lever():
    """쇠판이 누르는 지렛대. 벽의 굴대에 걸렸고 짧은 팔은 쇠판 밑으로, 긴 팔은 줄을 문다. 굴대가 원점이고 긴 팔은 -x 위로 선다."""
    m = [beam((0.0, -0.15, 0), (0.0, 1.75, 0), 0.17, 0.15, "Oak", (1, 0, 0), 2), block(0.20, 0.30, 0.20, "Iron"), g.rod((0, 0, -0.34), (0, 0, 0.34), 0.05)]
    m += [beam((0.0, 0.0, 0), (-1.15, -0.16, 0), 0.13, 0.12, "Iron", (0, 1, 0), 1), block(0.20, 0.14, 0.20, "Iron").move(0, 1.62, 0), v.hoop(0.10, 0.035).move(0, 1.86, 0)]
    return aged(join(m), 9560, size=0.5)


def leaf():
    """벽 밑의 경첩으로 눕는 널. 윗면의 가운데가 원점이고, 밑에 띳장 셋과 쇠띠 둘, 안쪽 끝에 줄을 매는 고리가 둘 있다."""
    half = math.radians(2.94)
    edge = lambda x, s: s * (UPPER + x) * math.tan(half)
    cut = np.linspace(-1, 1, 6)
    m = []
    for a, c in zip(cut, cut[1:]):
        t = beam((-2.18, -0.05, 0), (2.18, -0.05, 0), 0.40, 0.10, "Oak", (0, 1, 0), 1).tint(*(g.dice.uniform(0.66, 1.0) * np.array((1, 0.88, 0.72))))
        k = (t.p[..., 2] / 0.40 + 0.5) * 0.97 + 0.015
        t.p[..., 2] = (a + (c - a) * k) * (UPPER + t.p[..., 0]) * math.tan(half)
        t.p[..., 1] += g.dice.uniform(-0.012, 0.0)
        m.append(t)
    m += [beam((x, -0.17, edge(x, -0.94)), (x, -0.17, edge(x, 0.94)), 0.17, 0.12, "Dark", (0, 1, 0), 1) for x in (-1.9, 0.0, 1.9)]
    for s in (-0.55, 0.55):
        m += [beam((-2.0, 0.005, edge(-2.0, s)), (2.25, 0.005, edge(2.25, s)), 0.10, 0.02, "Iron", (0, 1, 0)), g.rod((2.2, -0.11, edge(2.2, s) - 0.16), (2.2, -0.11, edge(2.2, s) + 0.16), 0.05)]
        m += [v.hoop(0.08, 0.03).spin(90).move(-2.2, -0.05, edge(-2.2, s))]
    return aged(join(m), 9565, size=0.4)


# --- 방의 껍데기 -------------------------------------------------------------------

def ring_of_boards(r0, r1, half, seed, tones, gone=lambda r, a: False, wide=(0.34, 0.52), long=4.4, thick=0.09):
    """부채꼴 한 조각(양쪽 `half`도)에 둘레를 따라 깐 널. 이음은 줄마다 어긋난다."""
    m, r = [], r0
    while r < r1 - 0.02:
        w = min(g.dice.uniform(*wide), r1 - r)
        if r1 - r - w < 0.15:
            w = r1 - r
        mid = r + w / 2
        run = 2 * mid * math.tan(math.radians(half))
        cuts = [-half, half] if run < long else [-half, *sorted(math.degrees(math.atan((-run / 2 + run * (k + g.dice.uniform(-0.28, 0.28)) / math.ceil(run / long)) / mid)) for k in range(1, math.ceil(run / long))), half]
        for a0, a1 in zip(cuts, cuts[1:]):
            tone = tones()
            drop = g.dice.uniform(0, 0.014)
            if gone(mid, (a0 + a1) / 2):
                continue
            t0, t1 = (math.tan(math.radians(a)) for a in (a0, a1))
            t = beam((mid, -thick / 2 - drop, mid * t0 + 0.004), (mid, -thick / 2 - drop, mid * t1 - 0.004), w - 0.002, thick, "Oak", (0, 1, 0), 0).tint(*tone)
            t.p[..., 2] *= t.p[..., 0] / mid
            m.append(t)
        r += w
    return m


def floor(kind):
    """둥근 마루의 부채꼴 한 조각(30도). 널은 살 사이에서 둘레를 따라 놓였고, 널마다 빛깔과 나이가 다르다. 사람이 다니던 데는 허옇게 닳았다."""
    seed = 9570 + kind

    def tones():
        luck = g.dice.random()
        base = np.array((1.0, 0.86, 0.66)) if luck < 0.62 else np.array((0.86, 0.66, 0.46)) if luck < 0.9 else np.array((1.0, 0.94, 0.80))
        return base * g.dice.uniform(0.60, 1.0)
    m = join(ring_of_boards(0.25, WALL + 0.2, 15, seed, tones))
    r = np.hypot(m.p[..., 0], m.p[..., 2])
    trod = np.exp(-((r - 13.0) / 1.5) ** 2)
    g.blend(m, (1 - trod) * (0.5 + 0.5 * g.solid_noise(m.p, 0.28, seed)) * 0.8, (0.66, 0.58, 0.50))
    g.blend(m, ease(0.25, 0.7, g.solid_noise(m.p, 0.55, seed + 1)) * 0.6, (0.56, 0.46, 0.36))  # 쏟은 기름
    g.blend(m, ease(17.2, 18.4, r), (0.45, 0.40, 0.36))  # 윗길의 밑은 늘 그늘이다
    nails = [block(0.035, 0.008, 0.035, "Iron").move(x, 0.002, s * x * math.tan(math.radians(14.2))) for x in np.arange(2.0, 17, 0.9) for s in (-1, 1)]
    return join([m, *nails])


def cone(kind):
    """지붕 한 조각(20도). 처마에서 가운데의 구멍까지 오르는 서까래에 널을 얹었다. 1은 널이 많이 빠져 하늘이 든다."""
    seed = 9580 + kind
    slope = math.atan2(CROWN - EAVE, WALL - EYE)
    long = (WALL + 0.5 - EYE) / math.cos(slope)
    hole = lambda r, a: g.dice.random() < (0.03, 0.10)[kind] or kind and math.hypot((r - 13) / 2.4, a / 5.5) < 1

    def tones():
        return g.dice.uniform(0.50, 0.95) * np.array((1.0, 0.86, 0.70))
    flat = join(ring_of_boards(EYE, WALL + 0.5, 10, seed, tones, hole, (0.30, 0.42), 3.6, 0.05))
    lift = lambda m, up=0.0: v.Mesh(np.stack([m.p[..., 0], m.p[..., 1] + up + CROWN - (m.p[..., 0] - EYE) * math.tan(slope), m.p[..., 2]], -1), m.n, m.u, m.m, m.c)
    m = [lift(flat, 0.20)]
    for a in (-10, 0):
        t = math.radians(a)
        m.append(beam((EYE * math.cos(t), CROWN, -EYE * math.sin(t)), ((WALL + 0.3) * math.cos(t), EAVE, -(WALL + 0.3) * math.sin(t)), 0.26, 0.32, "Oak", (0, 1, 0), 2 if a else 1))
    for r in (EYE + 0.1, 9.0, 15.5):
        y = CROWN - (r - EYE) * math.tan(slope) - 0.22
        m.append(beam((r, y, -r * math.tan(math.radians(10.2))), (r, y, r * math.tan(math.radians(10.2))), 0.30 if r < 4 else 0.20, 0.30 if r < 4 else 0.22, "Oak", (0, 1, 0), 1))
    return g.aged(v.refine(join(m), 2.0), seed + 5, moss=0.0, far=0.7, rays=6, dark=0.35, streak=0.2)


def quilt(kind):
    """틈으로 드는 바람을 막으려고 벽에 못질한 것. 0 조각 이불, 1 누빈 이불 둘을 이은 것, 2 짚 거적. 위의 가운데가 원점이고 밑으로 늘어진다."""
    seed = 9590 + kind
    wide, tall = ((4.6, 3.5), (5.4, 3.1), (4.9, 3.7))[kind]
    q, t = np.meshgrid(np.linspace(-1, 1, 49), np.linspace(0, 1, 31), indexing="ij")
    sag = 0.13 * np.abs(np.sin(q * math.pi * 2.5)) * (1 - t) ** 2
    hem = 1 + (0.05 if kind < 2 else 0.10) * np.sin(q * 7 + seed) + (0.0 if kind < 2 else 0.05) * np.sin(q * 41)
    out = 0.24 + 0.06 * np.sin(q * 9 + 2 * t) * (0.3 + t) + 0.05 * t
    if kind < 2:  # 솜을 누빈 볼록한 칸
        out = out + 0.035 * np.abs(np.sin(q * math.pi * 6) * np.sin(t * math.pi * 5)) ** 0.5
    p = np.stack([wide / 2 * q * (1 - 0.04 * t), -sag - tall * t * hem, out], -1)
    m = sheet(p, tile=1.1, both=False)
    c = m.p.mean(1)
    if kind == 2:
        line = 0.5 + 0.5 * np.sin(c[:, 0] * 61 + 3 * np.sin(c[:, 1] * 2))
        m.c *= (np.array(STRAW) * (0.62 + 0.38 * line[:, None]))[:, None]
        cord = [g.rod((x0, -y, 0.34), (x1, -y - 0.02, 0.34), 0.022, "Canvas").tint(0.50, 0.40, 0.26) for y in (0.5, 1.4, 2.3, 3.1) for x0, x1 in zip(np.linspace(-wide / 2, wide / 2, 9), np.linspace(-wide / 2, wide / 2, 9)[1:])]
    else:
        dye = np.array(((0.36, 0.42, 0.52), (0.70, 0.53, 0.29), (0.78, 0.71, 0.58), (0.54, 0.34, 0.24), (0.46, 0.47, 0.31), (0.62, 0.55, 0.47), (0.42, 0.30, 0.26)))
        # 천은 그물의 칸을 따라 잇는다. 그래야 조각의 가장자리가 곧다. 세모의 차례는 `sheet`가 짠 대로다.
        cell = np.arange(len(c)) // 2
        i, j = cell // 30 * (6, 8)[kind] // 48, cell % 30 * (5, 3)[kind] // 30
        pick = np.random.default_rng(seed).integers(0, len(dye), (12, 9))
        if kind == 1:  # 바탕은 바랜 쪽빛이고 덧댄 조각만 다르다
            pick = np.where(np.random.default_rng(seed + 1).random((12, 9)) < 0.62, 0, pick)
        m.c *= dye[pick[np.clip(i, 0, 11), np.clip(j, 0, 8)]][:, None] * np.random.default_rng(seed + 2).uniform(0.85, 1.1, (12, 9))[np.clip(i, 0, 11), np.clip(j, 0, 8)][:, None, None]
        # 조각을 이은 솔기는 눌려 어둡다.
        u, w = (q + 1) / 2 * (6, 8)[kind], t * (5, 3)[kind]
        seam = np.maximum(np.exp(-((u - np.round(u)) / 0.09) ** 2), np.exp(-((w - np.round(w)) / 0.09) ** 2)).reshape(-1)
        near = np.argmin(np.linalg.norm(m.p.reshape(-1, 1, 3)[:, :, :2] - p.reshape(1, -1, 3)[:, :, :2], axis=-1), axis=1)
        g.blend(m, seam[near].reshape(-1, 3) * 0.75, (0.45, 0.40, 0.35))
        cord = []
    g.blend(m, ease(0.0, 0.7, g.solid_noise(m.p * (1, 0.4, 1), 0.7, seed + 3)) * 0.5, (0.70, 0.64, 0.55))
    g.blend(m, ease(-tall + 0.9, -tall, m.p[..., 1]) * 0.6, (0.52, 0.46, 0.38))
    m = [m, *cord, beam((-wide / 2 - 0.15, 0.0, 0.24), (wide / 2 + 0.1, -0.03, 0.24), 0.14, 0.08, "Oak", (0, 0, 1), 1)]
    m += [block(0.06, 0.06, 0.05, "Iron").move(x, -0.01, 0.31) for x in np.linspace(-wide / 2 + 0.1, wide / 2 - 0.1, 6)]
    return g.aged(join(m), seed + 5, moss=0, far=0.35, rays=10, dark=0.3, streak=0.25)


def drape():
    """나가는 문을 가린 바람막이의 한 짝. 위의 바깥 귀가 원점이고 +x로 2.75, 밑으로 4.5다. 두꺼운 돛베에 헌 이불을 덧대었다. 걷으면 게임이 폭을 줄인다."""
    q, t = np.meshgrid(np.linspace(0, 1, 45), np.linspace(0, 1, 19), indexing="ij")
    fold = 0.10 * np.sin(q * 31 + 0.8 * np.sin(t * 3)) * (0.5 + 0.5 * t) + 0.05 * np.sin(q * 13 + t * 2)
    m = sheet(np.stack([2.75 * q, -0.06 * np.abs(np.sin(q * math.pi * 5)) * (1 - t) - 4.5 * t * (1 + 0.012 * np.sin(q * 21)), fold], -1), tile=1.3)
    m = m.tint(0.74, 0.60, 0.42)
    c = m.p.mean(1)
    for x, y, w, h, tone in ((0.7, -3.3, 0.42, 0.55, (0.55, 0.66, 0.85)), (2.0, -1.5, 0.36, 0.40, (0.72, 0.52, 0.42)), (1.6, -3.9, 0.5, 0.35, (1.15, 1.05, 0.95))):
        on = (np.abs(c[:, 0] - x) < w) & (np.abs(c[:, 1] - y) < h)
        m.c[on] *= tone
    g.blend(m, ease(-3.6, -4.5, m.p[..., 1]) * 0.7, (0.50, 0.44, 0.36))
    rings = [v.hoop(0.10, 0.028).spin(90).move(x, 0.07, 0) for x in np.linspace(0.08, 2.68, 6)]
    return g.aged(join([m, *rings]), 9610, moss=0, far=0.35, rays=10, dark=0.35, streak=0.2)


def dawn():
    """나가는 문 너머의 새벽. 문의 안쪽 끝에 서는 그림 한 장이다: 구름 낀 하늘, 먼 산 세 겹, 안개 낀 골짜기. 문지방의 가운데가 원점이고 방 쪽이 +z다."""
    x, y = np.meshgrid(np.linspace(-2.8, 2.8, 71), np.linspace(-0.1, 5.3, 69), indexing="ij")
    at = lambda f, s: g.solid_noise(np.stack([x, y * 0 + s, x * 0], -1), f, s)
    mix = lambda a, b, k: a + (np.array(b) - a) * k[..., None]
    up = ease(1.5, 5.3, y)
    c = mix(mix(np.ones((*x.shape, 3)) * (1.0, 0.66, 0.40), (0.86, 0.56, 0.50), ease(0.0, 0.5, up)), (0.40, 0.42, 0.62), ease(0.35, 1.0, up))
    cloud = g.solid_noise(np.stack([x * 0.55 + y * 0.2, y * 2.1, x * 0], -1), 1.1, 9651) + 0.5 * g.solid_noise(np.stack([x * 1.3, y * 4.4, x * 0], -1), 1.3, 9652)
    c = mix(c, (1.0, 0.72, 0.56), ease(0.05, 0.7, cloud) * ease(1.9, 2.8, y) * 0.8)
    c = mix(c, (1.0, 0.86, 0.60), np.exp(-(((x - 0.9) / 1.5) ** 2 + ((y - 2.0) / 0.8) ** 2)) * 0.9)
    for base, tall, f, tone, s in ((1.85, 0.55, 0.9, (0.62, 0.46, 0.46), 9653), (1.50, 0.45, 1.4, (0.42, 0.33, 0.33), 9654), (1.05, 0.40, 1.1, (0.27, 0.25, 0.20), 9655)):
        crest = base + tall * (0.6 * at(f, s) + 0.3 * at(f * 3.1, s + 10) + 0.12 * at(f * 8, s + 20))
        k = ease(0.03, -0.04, y - crest)
        c = mix(c, tone, k)
        c = mix(c, (0.80, 0.58, 0.46), k * ease(0.1, -0.9, y - crest) * 0.55)  # 산발치에 깔린 안개
    idx = np.arange(71 * 69).reshape(71, 69)
    faces = [(idx[i, j], idx[i + 1, j], idx[i + 1, j + 1], idx[i, j + 1]) for i in range(70) for j in range(68)]
    flat = np.stack([x, y, x * 0 - 3.30], -1).reshape(-1, 3)
    m = v.quads(flat, faces, "Plaster", np.zeros((len(flat), 2)))
    tri = np.array([t for f in faces for t in ((f[0], f[1], f[2]), (f[0], f[2], f[3]))])
    m.c, m.m = np.clip(c, 0, 1).reshape(-1, 3)[tri] ** 1.5, np.full(len(m.p), k_.BARE)
    return m


# --- 살림 --------------------------------------------------------------------------

def vigil():
    """볕뉘가 밤을 새운 자리. 제 등을 내려놓는 쇠받침, 걸상에 걸친 담요, 꿰매다 만 덮개와 실, 기름 단지다. 바닥의 가운데가 원점이다."""
    m = []
    for k in range(3):  # 등이 앉는 받침
        a = math.tau * k / 3 + 0.3
        p = [(0.58 * math.cos(a), 0.0, 0.58 * math.sin(a)), (0.16 * math.cos(a), 0.90, 0.16 * math.sin(a)), (0.30 * math.cos(a), 1.46, 0.30 * math.sin(a))]
        m += [g.rod(p[0], p[1], 0.035), g.rod(p[1], p[2], 0.032), b.turned([(0.0, 0.0), (0.0, 0.07), (0.05, 0.05), (0.06, 0.0)], "Iron", 10).move(*p[0])]
    m += [v.hoop(0.33, 0.05).spin(90, "x").move(0, 1.48, 0), v.hoop(0.17, 0.035).spin(90, "x").move(0, 0.90, 0), b.turned([(1.47, 0.0), (1.47, 0.30), (1.51, 0.33), (1.50, 0.29), (1.48, 0.0)], "Brass", 24)]
    stool = [b.turned([(0.44, 0.0), (0.44, 0.24), (0.47, 0.26), (0.50, 0.25), (0.49, 0.0)], "Oak", 20)] + [beam((0.16 * math.cos(a), 0.45, 0.16 * math.sin(a)), (0.25 * math.cos(a), 0.0, 0.25 * math.sin(a)), 0.05, 0.05, "Oak") for a in np.arange(3) * math.tau / 3]
    q, t = np.meshgrid(np.linspace(-1, 1, 21), np.linspace(0, 1, 21), indexing="ij")
    over = np.clip((t - 0.35) / 0.65, 0, 1)
    wool = np.stack([0.36 * q, 0.53 + 0.02 * np.sin(q * 9) - 0.50 * np.clip(over * 1.1, 0, 1) ** 1.2, -0.26 + 0.55 * np.clip(t / 0.5, 0, 1) + 0.08 * over + 0.03 * np.sin(q * 11 + 1) * over], -1)
    stool.append(sheet(wool, tile=0.8).tint(0.50, 0.30, 0.24))
    m += [join(stool).spin(25).move(-1.05, 0, 0.55)]
    m += [b.turned([(0.0, 0.0), (0.0, 0.13), (0.14, 0.21), (0.30, 0.19), (0.40, 0.09), (0.46, 0.085), (0.49, 0.11), (0.47, 0.08), (0.34, 0.0)], "Plaster", 20).tint(*tone).scale(s).move(*p) for s, p, tone in ((1.0, (0.9, 0, 0.75), (0.52, 0.36, 0.24)), (0.75, (1.28, 0, 0.45), (0.62, 0.50, 0.36)), (0.85, (0.75, 0, 1.25), (0.44, 0.34, 0.26)))]
    m += [b.turned([(0.0, 0.0), (0.0, 0.05), (0.02, 0.052), (0.02, 0.022), (0.09, 0.022), (0.09, 0.05), (0.11, 0.05), (0.11, 0.0)], "Oak", 12).move(-0.62, 0.0, 1.05).tint(0.9, 0.72, 0.5), b.turned([(0.02, 0.024), (0.045, 0.045), (0.065, 0.045), (0.09, 0.024)], "Canvas", 12).move(-0.62, 0.0, 1.05).tint(0.62, 0.30, 0.22)]
    half = np.stack([0.34 * q, 0.03 + 0.05 * np.abs(np.sin(q * 5 + t * 4)), 0.34 * (t * 2 - 1) + 0.03 * np.sin(q * 7)], -1)
    m += [sheet(half, tile=0.5).tint(*LINEN).spin(35).move(-0.35, 0, 1.35)]
    return g.aged(join(m), 9620, moss=0, far=0.4, rays=10, dark=0.35, streak=0)


def spare():
    """남은 덮개를 담은 광주리와 개켜 쌓은 이불, 세워 둔 기름 단지. 벽 밑에 놓는다."""
    m = []
    for n, y in enumerate(np.linspace(0.04, 0.50, 9)):
        r = 0.36 + 0.13 * y / 0.5
        a = np.linspace(0, math.tau, 29)
        ring = np.stack([np.stack([(r + 0.012 * np.sin(a * 14 + n * math.pi)) * np.cos(a), a * 0 + y + d, (r + 0.012 * np.sin(a * 14 + n * math.pi)) * np.sin(a)], -1) for d in (-0.032, 0.032)], 1)
        m.append(sheet(ring, "Canvas", 0.5).tint(*(np.array(STRAW) * g.dice.uniform(0.66, 0.95))))
    for k in range(7):
        a, r = math.tau * k / 6, 0.22 * (k > 0)
        q, t = np.meshgrid(np.linspace(0, math.tau, 15), np.linspace(0, 1, 6), indexing="ij")
        rr = 0.19 * np.sin(t * math.pi * 0.62 + 0.15) * (1 + 0.14 * np.sin(q * 4 + k))
        bundle = np.stack([r * math.cos(a) + rr * np.cos(q), 0.66 - 0.26 * t + 0.05 * (k == 0), r * math.sin(a) + rr * np.sin(q)], -1)
        m.append(sheet(bundle, tile=0.5, both=False).tint(*((0.78, 0.70, 0.56), (0.42, 0.27, 0.17), (0.66, 0.60, 0.50), (0.46, 0.48, 0.56), (0.70, 0.50, 0.30))[k % 5]))
    for n in range(6):
        w = v.refine(block(0.95 - 0.03 * n + g.dice.uniform(-0.04, 0.04), 0.115, 0.66, "Canvas"), 0.16)
        w.p[..., 1] += 0.02 * np.sin(w.p[..., 0] * 7 + n) - 0.03 * (np.abs(w.p[..., 0]) > 0.4)
        m.append(w.spin(g.dice.uniform(-4, 4)).move(1.15, 0.06 + 0.112 * n, 0.0).tint(*((0.36, 0.42, 0.52), (0.70, 0.56, 0.36), (0.78, 0.72, 0.60), (0.54, 0.36, 0.26), (0.48, 0.48, 0.34), (0.66, 0.60, 0.52))[n]))
    m += [b.turned([(0.0, 0.0), (0.0, 0.15), (0.18, 0.25), (0.40, 0.23), (0.56, 0.11), (0.64, 0.10), (0.68, 0.13), (0.65, 0.09), (0.50, 0.0)], "Plaster", 20).tint(0.50, 0.35, 0.24).move(-0.85, 0, 0.1)]
    return g.aged(join(m), 9630, moss=0, far=0.4, rays=10, dark=0.35, streak=0)


def jige():
    """등을 져 나른 지게. 작대기로 받쳐 세웠고 가지에 등을 건다. 바닥의 가운데가 원점이고 앞이 +z다."""
    m = []
    for s in (-1, 1):
        m += [beam((s * 0.30, 0.0, 0.10), (s * 0.13, 1.75, -0.28), 0.085, 0.085, "Oak", (0, 0, 1), 1), beam((s * 0.235, 0.62, -0.04), (s * 0.33, 0.95, 0.78), 0.07, 0.07, "Oak", (0, 1, 0), 1)]
    m += [beam((-0.30 + 0.035 * y, y, 0.10 - 0.215 * y), (0.30 - 0.035 * y, y, 0.10 - 0.215 * y), 0.06, 0.05, "Oak", (0, 1, 0)) for y in (0.35, 0.75, 1.15, 1.55)]
    m += [beam((0.1, 1.35, -0.2), (0.45, 0.0, -1.05), 0.055, 0.055, "Oak", (0, 0, 1), 1)]
    for s in (-1, 1):  # 짚으로 꼰 멜빵
        line = [(s * (0.20 - 0.10 * t), 1.25 - 0.95 * t, -0.20 - 0.22 * math.sin(math.pi * t)) for t in np.linspace(0, 1, 7)]
        m += [g.rod(p, q, 0.028, "Canvas").tint(*STRAW) for p, q in zip(line, line[1:])]
    m += [beam((x, 1.72 - 0.0 * x, -0.27), (x, 1.72, 0.55), 0.045, 0.045, "Oak", (0, 1, 0)) for x in (-0.42, 0.42)] + [beam((-0.55, 1.70, -0.27), (0.55, 1.70, -0.27), 0.06, 0.06, "Oak", (0, 1, 0))]
    return aged(join(m), 9640, size=0.4)


MODELS = {
    "SteLampBody": body, "SteLampPane": pane, **{f"SteCover{n}": (lambda n=n: cover(n)) for n in range(4)},
    "SteHanger": rail, "StePlate": plate, "SteBed": bed, "SteTreadle": treadle, "SteLever": lever, "SteFlap": leaf,
    "SteFloor0": lambda: floor(0), "SteFloor1": lambda: floor(1), "SteCone0": lambda: cone(0), "SteCone1": lambda: cone(1),
    **{f"SteQuilt{n}": (lambda n=n: quilt(n)) for n in range(3)},
    "SteDrape": drape, "SteVigil": vigil, "SteSpare": spare, "SteJige": jige, "SteDawn": dawn,
}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
