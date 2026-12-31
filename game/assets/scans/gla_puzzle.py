"""유리홀의 방1 "조각 맞추는 방"에만 있는 것. 물집의 덮개인 둥근 마루(가운데 단, 도는 고리, 벽에 돌쩌귀로 달린 열두 쪽)와 거기 그린 장미창의 도안, 시렁과 작업상, 거의 다 맞춘 작은 창, 고리를 돌리는 물바퀴다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/gla_puzzle.py -- game/assets/scans/gla_puzzle.glb [이름,이름]

- 연장은 `glass.py`의 것이고 그림은 `glass.glb`의 것을 함께 쓴다. 새 이름은 `Puz`로 시작한다.
- 덮개의 원점은 방의 축이고 윗면이 0이다. 한 쪽은 0도에 놓였다. 나머지는 밑의 가운데가 원점이고 z가 앞이다.
- 치수는 `sim/src/glass/puzzle.rs`의 `DAIS RING RIM TIER WALL STEP SHELF`를 따른다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import glass  # noqa: E402
import gutter as g  # noqa: E402
import village as v  # noqa: E402
import well  # noqa: E402
from glass import OLD, finish, glazed, leaded, rose, stained  # noqa: E402
from gutter import spot as at  # noqa: E402
from village import beam, block, ease, join, quads  # noqa: E402

DAIS, RING, RIM, TIER, WALL, STEP = 4.4, (4.7, 8.8), 9.2, 13.6, 17.2, 0.9
SHELF = (1.10, 3.8, 2.10)
DRAWN = 8.62  # 도안의 반지름
WASH = 5  # 빛깔을 칠해 본 꽃잎의 수. 나머지는 금만 그었다


# --- 덮개 ------------------------------------------------------------------------

def flat(tris, y, slot="Plaster", tile=2.6):
    """위를 보는 납작한 세모들. `tris`는 (n, 3, 2)이고 둘째가 북쪽이다."""
    t = np.asarray(tris, float)
    turn = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]) < 0
    t[turn] = t[turn][:, ::-1]
    p = np.stack([t[..., 0], np.full(t.shape[:2], y), -t[..., 1]], -1)
    return v.Mesh(p, np.tile((0.0, 1, 0), (len(p), 3, 1)), t / tile, v.SLOTS.index(slot))


def fan(poly):
    return [(poly[0], poly[k], poly[k + 1]) for k in range(1, len(poly) - 1)]


def within(m, r0, r1):
    """`r0`과 `r1` 사이로 당긴다. 밖에 통째로 있던 것은 넓이가 없어져 버려진다."""
    r = np.maximum(np.hypot(m.p[..., 0], m.p[..., 2]), 1e-6)
    k = np.clip(r, r0, r1) / r
    m.p[..., 0] *= k
    m.p[..., 2] *= k
    area = np.linalg.norm(np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0]), axis=1)
    return m[area > 1e-4]


def rubbed(m, keep, seed):
    """발에 닳아 벗겨진 데를 버린다. 널의 이음을 따라 길게 벗겨진 데도 있다."""
    c = m.p.mean(1)
    n = g.solid_noise(c, 0.42, 3100) + 0.55 * g.solid_noise(c, 1.7, 3101) + 0.30 * g.solid_noise(c, 4.3, seed)
    return m[n > keep]


def drawing(r0, r1):
    """마루에 바른 흰 칠과 그 위에 그린 장미창의 도안. 검은 금은 숯이고, 몇 꽃잎에만 빛깔을 풀어 보았다."""
    n, rows = 64, max(2, round((r1 - r0) / 0.42))
    q, r = np.linspace(0, 2 * math.pi, n + 1), np.linspace(r0, r1, rows + 1)
    put = lambda i, j: (r[j] * math.cos(q[i]), r[j] * math.sin(q[i]))
    tris = [t for i in range(n) for j in range(rows) for t in ((put(i, j), put(i, j + 1), put(i + 1, j + 1)), (put(i, j), put(i + 1, j + 1), put(i + 1, j)))]
    white = rubbed(flat(tris, 0.012), -0.42, 3110)
    white.c *= (0.86 + 0.13 * g.solid_noise(white.p, 0.5, 3111) + 0.07 * g.solid_noise(white.p, 2.2, 3112))[..., None] * np.array((1.0, 0.96, 0.86))
    pieces, ribs = rose()
    out = [white]
    for k, poly in enumerate(pieces):
        if k // 18 < WASH:
            m = v.refine(flat(fan(poly * DRAWN), 0.017), 0.60)
            fade = 0.82 - 0.09 * (k // 18)  # 갈수록 묽다
            color = stained(k) * fade + np.array((0.84, 0.81, 0.72)) * (1 - fade)
            m.c *= color * (0.95 + 0.25 * g.solid_noise(m.p, 1.3, 3120))[..., None]
            out.append(rubbed(within(m, r0, r1), -0.30, 3121))
    strips, seen = [], set()

    def stroke(a, c, wide, over=0.02):
        way = c - a
        long = np.linalg.norm(way)
        if long < 0.02:
            return
        way = way / long
        side = np.array((-way[1], way[0])) * wide / 2
        a, c = a - way * over, c + way * over
        strips.extend([(a - side, c - side, c + side), (a - side, c + side, a + side)])
    for poly in pieces:
        for a, c in zip(poly, np.roll(poly, -1, 0)):
            key = tuple(sorted((tuple(np.round(a, 2)), tuple(np.round(c, 2)))))
            if key not in seen:
                seen.add(key)
                stroke(a * DRAWN, c * DRAWN, 0.055)
    for path, w in ribs:
        for a, c in zip(path, path[1:]):
            stroke(a * DRAWN, c * DRAWN, 0.10 if w < 0.03 else 0.17, 0.05)
    # 도안을 앉힌 먹줄: 열두 갈래의 곧은 금과 두 겹의 동그라미
    for k in range(12):
        u = np.array((math.cos(k * math.pi / 6), math.sin(k * math.pi / 6)))
        stroke(u * 0.9, u * DRAWN * 1.02, 0.035)
    line = rubbed(within(v.refine(flat(strips, 0.023, "Plaster"), 0.8), r0, r1), -0.36, 3130)
    line.c *= (0.105 + 0.05 * g.solid_noise(line.p, 1.1, 3131))[..., None] * np.array((1.0, 0.98, 0.95))
    return join(out + [line])


def hoop(r0, r1, y0, y1, sides=72):
    """눕힌 쇠테."""
    return g.lathe([(y0, r0), (y0, r1), (y1, r1), (y1, r0), (y0, r0)], "Iron", sides).spin(-90, "x")


def dais():
    """가운데 단. 나란히 깐 널을 쇠테로 물렸다. 거울이 선 한가운데는 도안에서도 빈 칸이다."""
    m, z = [], -DAIS
    while z < DAIS - 0.05:
        w = min(g.dice.uniform(0.34, 0.50), DAIS - z)
        half = math.sqrt(max(4.52 ** 2 - max(abs(z), abs(z + w)) ** 2, 0.2))
        cuts = [-half, half] if half < 2.4 else [-half, g.dice.uniform(-0.45, 0.45) * half, half]
        m += [beam((x0 + 0.005, -0.045, z + w / 2), (x1 - 0.005, -0.045, z + w / 2), w - 0.014, 0.09, "Dark" if g.dice.random() < 0.35 else "Oak", detail=0).tint(g.dice.uniform(0.62, 1.0)) for x0, x1 in zip(cuts, cuts[1:])]
        z += w
    m += [beam((-4.3, -0.23, z), (4.3, -0.23, z), 0.26, 0.28, "Oak", detail=1) for z in (-2.4, 0, 2.4)]
    m += [hoop(4.36, 4.58, -0.16, 0.022), hoop(0.62, 0.70, -0.05, 0.030, 36)]
    out = finish(m, 3000, 0.7, 10, soot=0.25)
    return join([out, drawing(0.72, 4.35)])


def ring():
    """도는 고리. 도안을 돌려 보던 돌림판이라 도안의 바깥 절반이 그려졌다. 바깥 둘레의 나무 이를 물바퀴의 톱니가 민다."""
    m = b.planks(4.66, 8.90, 0, 360, wide=(0.40, 0.66))
    m += b.rib(8.55, 0, 360, -0.21, step=15)
    m += [hoop(4.64, 4.80, -0.16, 0.020), hoop(8.72, 8.90, -0.16, 0.020, 96)]
    m += [block(0.24, 0.10, 0.15, "Dark").move(8.98, -0.05, 0).spin(360 * k / 110) for k in range(110)]
    out = finish(m, 3010, 1.2, 8, soot=0.25)
    return join([out, drawing(4.81, 8.71)])


def leaf(seed, spill):
    """덮개 열두 쪽 가운데 하나(30도). 낮은 마루와 한 단 높은 마루이고, 벽 쪽 끝이 돌쩌귀에 물렸다. `spill`이면 흰 칠이 여기까지 튀었다."""
    half = 14.93
    m = b.planks(9.16, TIER + 0.02, -half, half, wide=(0.34, 0.56)) + b.planks(TIER - 0.05, WALL + 0.02, -half, half, STEP, wide=(0.38, 0.62))
    # 단의 앞을 막은 세운 널
    cut = np.linspace(-half, half, 17)
    m += [beam(at(TIER, (a0 + a1) / 2, -0.12), at(TIER, (a0 + a1) / 2, STEP - 0.08), math.radians(a1 - a0) * TIER - 0.012, 0.06, "Oak" if g.dice.random() < 0.7 else "Dark", at(1, (a0 + a1) / 2), 0).tint(g.dice.uniform(0.6, 0.95)) for a0, a1 in zip(cut, cut[1:])]
    m += b.rib(9.38, -half, half, -0.05, 0.34, 0.22) + b.rib(11.5, -half, half, -0.23) + b.rib(TIER + 0.04, -half, half, STEP + 0.005, 0.16, 0.10)
    m += b.rib(16.7, -half, half, STEP - 0.24)
    m += [beam(at(9.3, a, -0.26), at(TIER, a, -0.26), 0.20, 0.24, "Oak", detail=0) for a in (-13.8, 0, 13.8)]
    # 돌쩌귀의 긴 띠쇠와 못
    for a in (-9.0, 9.0):
        m.append(block(2.3, 0.022, 0.17, "Iron").move(WALL - 1.05, STEP + 0.016, 0).spin(a))
        m.append(g.lathe([(-0.16, 0), (-0.16, 0.055), (0.16, 0.055), (0.16, 0)], "Iron", 10).move(WALL - 0.03, STEP + 0.03, 0).spin(a))
        m += [block(0.05, 0.03, 0.05, "Iron").spin(45).move(WALL - 0.35 - 0.5 * k, STEP + 0.035, 0).spin(a) for k in range(4)]
    out = [finish(m, seed, 1.2, 8, soot=0.35)]
    if spill:
        tris = []
        for _ in range(26):
            c = np.array((9.7 + 2.6 * g.dice.random() ** 2, 0)) + g.dice.normal(0, 0.1, 2)
            q = math.radians(g.dice.uniform(-13, 13))
            c = np.array((c[0] * math.cos(q), c[0] * math.sin(q)))
            turn, size = np.sort(g.dice.uniform(0, 2 * math.pi, 7)), g.dice.uniform(0.05, 0.42)
            tris += fan(c + np.stack([np.cos(turn), np.sin(turn) * 0.7], 1) * size)
        out.append(rubbed(v.refine(flat(tris, 0.013), 0.3), -0.35, seed).tint(0.60, 0.57, 0.50))
    return join(out)


def anchor():
    """사슬이 물린 쇠고리. 네 귀의 마루에 박혔다."""
    m = [block(0.62, 0.04, 0.42, "Iron").move(0, 0.02, 0), block(0.10, 0.16, 0.12, "Iron").move(0, 0.10, 0)]
    m += [v.hoop(0.13, 0.05).move(0, 0.25, 0)] + [block(0.07, 0.04, 0.07, "Iron").spin(45).move(x, 0.05, z) for x in (-0.24, 0.24) for z in (-0.14, 0.14)]
    return b.oiled(v.refine(join(m), 0.2), 3040)


# --- 살림 ------------------------------------------------------------------------

HUES = [np.array(c) / 255 for c in ((0x35, 0x62, 0xa6), (0x9c, 0x36, 0x42), (0x47, 0x8c, 0x62), (0xc2, 0x92, 0x44))]


def shard(size, sides=None):
    """모난 유리 조각 하나. 밑변이 바닥에 닿는다."""
    n = sides or g.dice.integers(4, 7)
    q = np.sort(g.dice.uniform(0, 2 * math.pi, n) * 0.35 + np.arange(n) * 2 * math.pi / n * 0.65)
    p = np.stack([np.cos(q), np.sin(q)], 1) * size * g.dice.uniform(0.75, 1.1, (n, 1))
    p[:, 1] = np.maximum(p[:, 1], -0.62 * size)
    return p - (0, p[:, 1].min())


def cut(poly, color, slant=0.35):
    """곧게 자른 판유리 한 장. 앞뒤가 납작하고, 비스듬한 띠 하나가 달을 되비추고, 잘린 모서리만 밝다."""
    poly = np.asarray(poly, float)
    way = np.array((math.cos(slant), math.sin(slant)))
    far = poly @ way
    low, high = far.min(), far.max()
    p, c = [], []
    for a, b_, tone in ((0.0, 0.42, 0.62), (0.42, 0.62, 1.55), (0.62, 1.0, 0.80)):
        lo, hi = low + (high - low) * a, low + (high - low) * b_
        side, big = np.array((-way[1], way[0])) * 5, 5.0
        strip = np.array([way * lo - side, way * hi - side, way * hi + side, way * lo + side])
        part = glass.trimmed(poly, strip)
        for tri in fan(part) if len(part) > 2 else []:
            for z, order in ((0.006, (0, 1, 2)), (-0.006, (0, 2, 1))):
                p.append([(*tri[k], z) for k in order])
                c.append([color * tone] * 3)
    for a, b_ in zip(poly, np.roll(poly, -1, 0)):
        for tri in (((*a, -0.006), (*b_, -0.006), (*b_, 0.006)), ((*a, -0.006), (*b_, 0.006), (*a, 0.006))):
            p.append(tri)
            c.append([color * 0.5 + 0.45] * 3)
    p = np.array(p, float)
    n = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    return v.Mesh(p, np.repeat(n[:, None], 3, 1), np.zeros((len(p), 3, 2)), glass.BARE, np.clip(np.array(c), 0, 1))


SLOT = (0.16, 1.10, 2.02, 2.90)  # 시렁의 칸


def racked():
    """시렁에 세워 꽂은 판유리의 꼴과 놓인 자리. 나무와 네 빛깔의 유리가 같은 것을 쓰므로 주사위를 따로 굴린다."""
    dice = np.random.default_rng(4107)
    out = []
    for n, y in enumerate(SLOT):
        for side in (-1, 1):
            z = -SHELF[2] / 2 + 0.16
            while z < SHELF[2] / 2 - 0.34:
                w, h = dice.uniform(0.24, 0.52), dice.uniform(0.42, 0.74)
                corner = dice.uniform(-0.12, 0.12, 2)
                poly = [(0, 0), (w, 0), (w + corner[0] * 0.4, h * dice.uniform(0.72, 1.0)), (corner[1] * 0.4, h * dice.uniform(0.80, 1.0))]
                if dice.random() < 0.3:
                    poly = poly[:3] if dice.random() < 0.5 else [poly[0], poly[1], poly[2], (w * 0.45, h), poly[3]]
                if dice.random() > 0.08:
                    lean, deep, twist = dice.uniform(9, 17), dice.uniform(0.0, 0.10), dice.normal(0, 5)
                    out.append((np.array(poly) - (w / 2, 0), lambda m, side=side, y=y, z=z + w / 2, lean=lean, deep=deep, twist=twist: m.spin(-lean, "x").spin(90 * side + twist).move(side * (SHELF[0] / 2 - 0.17 - deep), y + 0.012, z)))
                z += w * dice.uniform(0.62, 0.95)
    return out


def shelf(hue=None):
    """빛깔별로 나눈 판유리를 세워 꽂은 큰 시렁. x가 두께이고 두 낯에 다 꽂았다. 짐이 무거워 널이 처졌다. 창에서 떼어 낸 판에는 납줄이 아직 붙어 있다."""
    deep, high, wide = SHELF
    if hue is None:
        m = [beam((x * (deep / 2 - 0.06), 0, z * (wide / 2 - 0.06)), (x * (deep / 2 - 0.06), high, z * (wide / 2 - 0.06)), 0.12, 0.12, "Oak", (0, 0, 1), 1) for x in (-1, 1) for z in (-1, 1)]
        for y in SLOT:
            m += [beam((x, y - 0.03, -wide / 2 + 0.02), (x, y - 0.035, wide / 2 - 0.02), 0.255, 0.05, "Dark" if g.dice.random() < 0.4 else "Oak", detail=0).tint(g.dice.uniform(0.65, 0.95)) for x in (-0.40, -0.135, 0.135, 0.40)]
            m += [beam((x * (deep / 2 - 0.02), y + 0.05, -wide / 2), (x * (deep / 2 - 0.02), y + 0.05, wide / 2), 0.03, 0.09, "Oak", detail=0) for x in (-1, 1)]
        m += [beam((x * (deep / 2 - 0.06), high - 0.06, -wide / 2 + 0.05), (x * (deep / 2 - 0.06), high - 0.06, wide / 2 - 0.05), 0.10, 0.10, "Oak", detail=1) for x in (-1, 1)]
        m += [beam((-deep / 2 + 0.05, y, z * (wide / 2 - 0.03)), (deep / 2 - 0.05, y + 0.8, z * (wide / 2 - 0.03)), 0.05, 0.08, "Dark", detail=0) for z in (-1, 1) for y in (0.2, 2.0)]
        m += [beam((0, y + 0.50, -wide / 2 + 0.1), (0, y + 0.50, wide / 2 - 0.1), 0.04, 0.05, "Dark", detail=0) for y in SLOT]
        lead = join([put(leaded([poly], 0.030)) for n, (poly, put) in enumerate(racked()) if n % 3 != 1])
        return join([finish(m, 3050, 0.6, 10, soot=0.25), lead])
    out = []
    for poly, put in racked():
        tone = 0.88 * HUES[hue] * g.dice.uniform(0.75, 1.35) + 0.12 * OLD[g.dice.integers(len(OLD))]
        out.append(put(cut(poly, tone, g.dice.uniform(0.2, 0.9))))
    return join(out)


# --- 벽의 윗단 --------------------------------------------------------------------

PLATE = 10.4  # 벽머리 도리의 밑


def lime(seed):
    """벽의 윗단에 남은 회칠. 비가 새는 도리 밑과 가장자리부터 떨어져 막돌이 드러났다. 원점은 `GlaBay`와 같다."""
    a, y = np.meshgrid(np.linspace(-7.4, 7.4, 30), np.linspace(7.2, PLATE, 22), indexing="ij")
    q = at(glass.FACE, a, y)
    f = 0.16 + 1.15 * g.solid_noise(q, 0.34, seed) + 0.5 * g.solid_noise(q, 1.5, seed + 1) - 0.45 * ease(0.9, 0.0, PLATE - y)
    r = glass.FACE + 0.09 - 0.08 * ease(0.0, 0.4, f)
    p = at(1, a, 0) * r[..., None]
    p[..., 1] = y
    return well.stained(well.limed(p, a, f, glass.FACE, True), seed + 2, -4)


def boarded():
    """윗단의 무너진 돌을 가린 널. 길이가 저마다이고 몇 장은 떨어졌다."""
    cuts = np.linspace(-7.2, 7.2, 13)
    m = []
    for k, (a0, a1) in enumerate(zip(cuts, cuts[1:])):
        if k in (4, 9):
            continue
        low = 7.3 - g.dice.uniform(0, 0.7)
        m.append(b.hung(beam((0, low, 0), (g.dice.normal(0, 0.05), PLATE - g.dice.uniform(0, 0.3), 0), math.radians(a1 - a0) * glass.FACE - 0.02, 0.05, "Dark" if g.dice.random() < 0.35 else "Oak", (0, 0, 1), 0).tint(g.dice.uniform(0.5, 1.0)), (a0 + a1) / 2, 0, glass.FACE - 0.05))
    for h in (7.9, 9.7):
        m += [beam(at(glass.FACE - 0.11, a0, h), at(glass.FACE - 0.11, a0 + 5.0, h), 0.12, 0.07, "Oak", (0, 1, 0), 1) for a0 in (-7.4, -2.5, 2.4)]
    return finish(m, 3105, 0.7, 8, soot=0.4)


def drape():
    """비를 막으려고 도리에 못질해 늘어뜨린 기름 먹인 천. 한 귀가 떨어져 처졌고 아랫단은 삭아 뜯겼다."""
    s, t = np.meshgrid(np.linspace(-1, 1, 26), np.linspace(0, 1, 20), indexing="ij")
    long = 3.7 + 0.9 * np.sin(s * 2.1 + 0.6) + 0.35 * np.sin(s * 13.0) + 0.2 * np.sin(s * 29.0)
    fold = 0.10 * np.sin(s * 15 + 1.4 * t) * (0.3 + t) + 0.05 * np.sin(s * 34 + 3 * t)
    top = PLATE + 0.05 - 0.10 * np.abs(np.sin(s * 9.4)) - 1.5 * ease(0.62, 1.0, s)
    p = at(1, -s * 6.7, 0) * (glass.FACE - 0.30 - fold)[..., None]
    p[..., 1] = top - long * t
    return join(well.cloth(p, np.stack([s * 1.9, long * t], -1), (0.60, 0.54, 0.42), 3108))


def bench(part):
    """작업상. 손이 굵은 이가 오래 짚어 한쪽 끝이 패었다. 크기순으로 늘어놓은 조각, 납줄 감은 물레, 굵은 자루의 연장, 물그릇이 놓였다."""
    top, wide, deep = 0.98, 3.0, 1.05
    if part == "glass":
        out = []
        for row, z in enumerate((-0.26, 0.02)):
            x = -0.52
            for k in range(8):
                size = 0.05 + 0.022 * k
                tone = 0.6 * HUES[(row * 2 + k // 3) % 4] * g.dice.uniform(0.8, 1.2) + 0.4 * OLD[k % len(OLD)]
                out.append(glazed([shard(size) - (0, size * 0.4)], k, 0.4, lambda _: tone).spin(-90, "x").spin(g.dice.uniform(0, 360)).move(x, top + 0.012, z + g.dice.normal(0, 0.012)))
                x += size * 2 + 0.05
        n = 20  # 물그릇의 물. 달이 비쳐 밝다
        disk = np.array([(0.135 * math.cos(2 * math.pi * k / n), 0.135 * math.sin(2 * math.pi * k / n)) for k in range(n)])
        out.append(glazed([disk], 1, 0.1, lambda _: np.array((0.62, 0.78, 0.86))).spin(-90, "x").move(-0.72, top + 0.088, 0.24))
        return join(out)
    m = []
    for k, z in enumerate(np.linspace(-0.42, 0.42, 4)):
        t = beam((-wide / 2 - g.dice.uniform(0, 0.05), top - 0.05, z), (wide / 2, top - 0.05, z), 0.265, 0.10, "Oak", detail=2).tint(g.dice.uniform(0.75, 1.0))
        t = v.refine(t, 0.12)
        dent = 0.085 * np.exp(-((t.p[..., 0] - 1.22) / 0.22) ** 2) * (np.exp(-((t.p[..., 2] - 0.30) / 0.16) ** 2) + np.exp(-((t.p[..., 2] + 0.16) / 0.16) ** 2))
        t.p[..., 1] -= dent * (t.p[..., 1] > top - 0.06)  # 돌 손 두 짝이 짚던 자리
        m.append(t)
    m += [beam((s * 1.05, 0, z * 0.42), (s * 1.15, top - 0.10, z * 0.30), 0.13, 0.13, "Oak", (0, 0, 1), 1) for s in (-1, 1) for z in (-1, 1)]
    m += [beam((s * 1.08, 0.36, -0.45), (s * 1.08, 0.36, 0.45), 0.09, 0.11, "Dark", detail=0) for s in (-1, 1)] + [beam((-1.1, 0.40, 0), (1.1, 0.40, 0), 0.10, 0.12, "Dark", detail=1)]
    # 납줄을 감은 물레
    m += [g.lathe([(-0.13, 0), (-0.13, 0.20), (-0.10, 0.20), (-0.10, 0.10), (0.10, 0.10), (0.10, 0.20), (0.13, 0.20), (0.13, 0)], "Oak", 18).spin(90).move(-1.12, top + 0.24, -0.20)]
    m += [v.hoop(0.11 + 0.012 * (k % 3), 0.024).spin(90).move(-1.20 + 0.022 * k, top + 0.24, -0.20).tint(0.8) for k in range(8)]
    m += [beam((-1.12 + s * 0.17, top, -0.20), (-1.12 + s * 0.17, top + 0.30, -0.20), 0.05, 0.10, "Dark", detail=0) for s in (-1, 1)]
    # 자루가 사람 손에는 너무 굵은 연장 셋
    for x, turn, head in ((0.62, 24, 0.20), (0.92, 8, 0.12), (0.30, 65, 0.26)):
        tool = [g.lathe([(0, 0), (0, 0.055), (0.05, 0.066), (0.26, 0.060), (0.30, 0.040), (0.30, 0)], "Dark", 10), block(0.05, 0.022, head, "Iron").move(0, 0, 0.30 + head / 2)]
        m.append(join(tool).spin(turn).move(x, top + 0.062, 0.30))
    m.append(b.turned([(0.0, 0.0), (0.0, 0.10), (0.09, 0.165), (0.10, 0.158), (0.03, 0.09), (0.03, 0.0)], "Oak", 20).move(-0.72, top, 0.24))
    # 상 밑에 놓인 널 조각과 납 부스러기
    m += [beam((x, 0.05, z), (x + 0.7, 0.05, z + 0.1), 0.16, 0.05, "Dark", detail=0) for x, z in ((-0.6, 0.1), (-0.4, -0.15))]
    return finish(m, 3060, 0.5, 12, soot=0.2)


SMALL = 1.15


def picture(part):
    """거의 다 맞춘 작은 장미창. 세 칸이 비었다. 벽에 비스듬히 기대 세웠고 밑의 가운데가 원점이다."""
    pieces, _ = rose()
    gone = {41, 97, 150}
    kept = [(k, p * SMALL) for k, p in enumerate(pieces) if k not in gone]
    lift = lambda m: m.move(0, SMALL + 0.16, 0).spin(-13, "x")
    if part == "glass":
        return lift(glazed([p for _, p in kept], 5, 0.01, lambda k: stained(kept[k][0])))
    m = [leaded([p * SMALL for p in pieces], 0.016)]
    n = 24
    q = 2 * math.pi * np.arange(n) / n
    put = lambda a, r: (r * math.cos(a), r * math.sin(a), 0)
    m += [beam(put(a, SMALL * 1.045), put(a + 2 * math.pi / n * 1.04, SMALL * 1.045), 0.12, 0.10, "Oak", (0, 0, 1), 1) for a in q]
    m += [beam((-0.8, -SMALL - 0.10, 0.02), (0.8, -SMALL - 0.10, 0.02), 0.14, 0.12, "Oak", detail=1)]
    m += [beam((s * 0.7, -SMALL - 0.14, -0.02), (s * 0.35, SMALL * 0.9, -0.10), 0.09, 0.07, "Dark", (0, 0, 1), 1) for s in (-1, 1)]
    return finish([lift(join(m))], 3070, 1.5, 8, soot=0.15)


def crate(part):
    """짚을 깔고 큰 유리판을 세워 담은 궤짝."""
    w, h, d = 1.15, 0.72, 0.80
    if part == "glass":
        out = []
        for k in range(8):
            tone = 0.6 * HUES[g.dice.integers(4)] + 0.3 * OLD[g.dice.integers(len(OLD))]
            half = g.dice.uniform(0.30, 0.46)
            poly = np.array([(-half, 0), (half * 0.9, 0), (half, g.dice.uniform(0.62, 0.95)), (-half * g.dice.uniform(0.5, 1), g.dice.uniform(0.70, 1.0))])
            out.append(cut(poly, tone * g.dice.uniform(0.8, 1.2), 0.6).spin(g.dice.uniform(-9, 6), "x").move(g.dice.normal(0, 0.03), 0.08, -0.28 + 0.08 * k))
        return join(out)
    m = [beam((-w / 2, y, s * d / 2), (w / 2, y, s * d / 2), 0.045, 0.20, "Oak" if g.dice.random() < 0.6 else "Dark", detail=0).tint(g.dice.uniform(0.6, 0.95)) for y in (0.12, 0.35, 0.58) for s in (-1, 1)]
    m += [beam((s * w / 2, y, -d / 2), (s * w / 2, y, d / 2), 0.045, 0.20, "Oak", detail=0).tint(g.dice.uniform(0.6, 0.95)) for y in (0.12, 0.35, 0.58) for s in (-1, 1)]
    m += [beam((x * (w / 2 - 0.05), 0, z * (d / 2 - 0.05)), (x * (w / 2 - 0.05), h, z * (d / 2 - 0.05)), 0.08, 0.08, "Oak", (0, 0, 1), 0) for x in (-1, 1) for z in (-1, 1)]
    m.append(block(w - 0.08, 0.06, d - 0.08, "Dark").move(0, 0.05, 0))
    for _ in range(70):  # 짚
        q, r = g.dice.uniform(0, 360), g.dice.uniform(0.05, 0.42)
        m.append(block(g.dice.uniform(0.18, 0.42), 0.012, 0.014, "Canvas").tint(0.80, 0.66, 0.36).spin(g.dice.normal(0, 16), "z").spin(q).move(r * math.cos(q) * 1.1, 0.10 + 0.22 * g.dice.random() ** 2, r * math.sin(q) * 0.7))
    return finish(m, 3080, 0.5, 10, soot=0.2)


# --- 물바퀴 ----------------------------------------------------------------------

def wheel():
    """물받이 열둘을 단 나무 바퀴. 원점이 굴대이고 z를 돈다. 반지름 1.7에 폭은 0.7이다."""
    m = []
    for z in (-0.33, 0.33):
        q = 2 * math.pi * np.arange(12) / 12
        for r, w in ((1.52, 0.20), (0.62, 0.14)):
            m += [beam((r * math.cos(a), r * math.sin(a), z), (r * math.cos(a + math.pi / 6), r * math.sin(a + math.pi / 6), z), 0.07, w, "Oak", (math.cos(a + math.pi / 12), math.sin(a + math.pi / 12), 0), 0) for a in q]
        m += [beam((0.15 * math.cos(a), 0.15 * math.sin(a), z), (1.5 * math.cos(a), 1.5 * math.sin(a), z), 0.08, 0.10, "Dark", detail=0) for a in q[::2]]
    for a in np.degrees(2 * math.pi * np.arange(12) / 12):
        m.append(block(0.46, 0.045, 0.70, "Oak").spin(-18, "z").move(1.50, 0, 0).spin(a, "z").tint(g.dice.uniform(0.6, 0.95)))
    m.append(g.lathe([(-0.62, 0), (-0.62, 0.15), (0.62, 0.15), (0.62, 0)], "Dark", 12))
    m += [glass.ring(z, z + 0.05, 0.14, 0.18) for z in (-0.52, 0.47)]
    out = finish(m, 3090, 0.6, 8, moss=0.5)
    out.c = np.clip(out.c * 0.8, 0, 1)  # 늘 젖어 어둡다
    return out


def slot():
    """바퀴가 반쯤 잠긴 마루의 홈. x로 3.4, z로 0.95이고 속은 어둡다."""
    x, z = 1.70, 0.475
    m = [beam((-x - 0.1, 0.02, s * (z + 0.06)), (x + 0.1, 0.02, s * (z + 0.06)), 0.14, 0.10, "Oak", detail=1) for s in (-1, 1)]
    m += [beam((s * (x + 0.06), 0.02, -z), (s * (x + 0.06), 0.02, z), 0.14, 0.10, "Oak", detail=1) for s in (-1, 1)]
    m = [finish(m, 3095, 0.5, 8)]
    m.append(quads([(-x, 0.014, -z), (-x, 0.014, z), (x, 0.014, z), (x, 0.014, -z)], [(0, 1, 2, 3)], "Dark", [(0, 0), (0, 1), (3, 1), (3, 0)]).tint(0.05))
    return join(m)


def spout():
    """벽에서 뻗은 나무 홈통. 원점이 끝의 밑이고 -z가 벽이다. 길이는 2.2다."""
    m = [beam((0, 0.03, 0.05), (0, 0.10, -2.2), 0.34, 0.06, "Oak", detail=1)]
    m += [beam((s * 0.17, 0.13, 0), (s * 0.17, 0.20, -2.2), 0.05, 0.26, "Oak", detail=1) for s in (-1, 1)]
    m += [block(0.44, 0.06, 0.07, "Iron").move(0, 0.0, -z) for z in (0.35, 1.5)]
    m += [beam((s * 0.12, -0.02, -0.55), (s * 0.12, -1.35, -2.15), 0.10, 0.12, "Dark", (1, 0, 0), 1) for s in (-1, 1)]
    return finish(m, 3097, 0.5, 8, moss=0.5)


MODELS = {
    "PuzDais": dais, "PuzRing": ring, "PuzLeafA": lambda: leaf(3020, True), "PuzLeafB": lambda: leaf(3025, False),
    "PuzAnchor": anchor, "PuzShelf": shelf, **{f"PuzShards{k}": (lambda k=k: shelf(k)) for k in range(4)},
    "PuzBench": lambda: bench("wood"), "PuzBenchGlass": lambda: bench("glass"), "PuzPicture": lambda: picture("wood"), "PuzPictureGlass": lambda: picture("glass"),
    "PuzCrate": lambda: crate("wood"), "PuzCrateGlass": lambda: crate("glass"), "PuzWheel": wheel, "PuzSlot": slot, "PuzSpout": spout,
    "PuzLime0": lambda: lime(3101), "PuzLime1": lambda: lime(3131), "PuzBoarded": boarded, "PuzDrape": drape,
}

if __name__ == "__main__":
    glass.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
