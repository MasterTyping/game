"""새 1층의 넷째 방, 일곱 부벽의 돌과 돛. 둥근 성가대 탑과 그것을 두른 낮은 벽, 등을 타고 걷는 부벽과 뜰을 짓는다.

blender -t 6 --background --factory-startup --python-exit-code 1 --python game/assets/scans/flyer.py -- \\
    elderbloom_hollow.glb glb_abandoned_mountain_surrounded_village_blend.glb game/assets/scans/flyer.glb [이름,이름]

- 돌을 다듬고 쌓는 연장은 `gutter.py`의 것이고 그림도 같다. 여기서 더하는 그림은 돛의 삼베 하나다.
- 탑의 것(`FlyApse*`, `FlyDrum`, `FlyRoof*`)은 탑의 가운데가 원점이고, 각은 들어온 부벽에서 잰다.
- 부벽의 것(`FlyWay*`)은 그 부벽이 +x로 뻗고, 원점은 탑의 가운데에서 +x로 `OUT`만큼 나간 자리다.
- 치수는 `sim/src/roof/flyer.rs`에서 바뀌면 여기의 것도 고친다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import gutter as g  # noqa: E402
import village as v  # noqa: E402
from gutter import HALF, THICK, aged, arc, blend, capped, core, facing, framed, patchy, propped, quoins, run, set_, shaded, spot, stone, wound  # noqa: E402
from village import TAU, block, ease, join, noise, quads, smooth  # noqa: E402

OUT = 28.0
DRUM, WALL, ROOF, RING, BEND = 8.6, 19.0, 18.0, 17.0, 5.0  # 탑의 몸, 길을 인 낮은 벽, 뜰의 높이, 마루의 반지름, 굽이
ROOFS = ((-14, 49, 4.0), (86, 112.5, 7.0), (112.5, 139, 10.0), (176, 195.5, 13.4), (208, 250, 13.4))  # 낮은 벽의 각과 길의 높이
LOW = ((49, 86, -2.5), (139, 176, 0.5), (195.5, 208, 3.0), (250, 346, -5.0))  # 길이 없는 데의 낮은 지붕
DEEP = -30.0
HOLE = (15.5, 28.0)
YARD = (20.0, 4.0)  # 뜰의 바깥 끝과 반폭
PILLARS = (21.4, 4.95, 0.8)
TURRET = (23.0, 2.6)
SAIL = (5.9, 4.6)

v.SLOTS[:] = ["Hewn", "Mossy", "Rubble", "Oak", "Dark", "Iron", "Bark", "Canvas"]
g.SCALE["Canvas"] = 2.4


def turned():
    return math.sqrt((RING + BEND) ** 2 - BEND ** 2), math.degrees(math.asin(BEND / (RING + BEND)))


def lane(*legs):
    """부벽의 곧은 길과 마루로 드는 굽이를 이은 가운데 선. 원점은 `OUT`이다."""
    p = g.track(*legs)
    p[:, 0] -= OUT
    return g.Way(p)


def into(high):
    """바깥에서 와서 마루로 드는 굽이와 둘레. 각이 커지는 쪽으로 돈다."""
    _, off = turned()
    x, _, z = spot(RING + BEND, off)
    return lambda to: [((x, z, BEND, 270, 180 + off), (high, high)), ((0, 0, RING, off, to), (high, high))]


def outof(high):
    """둘레에서 와서 부벽으로 나서는 굽이."""
    _, off = turned()
    x, _, z = spot(RING + BEND, -off)
    return lambda frm: [((0, 0, RING, frm, -off), (high, high)), ((x, z, BEND, 180 - off, 90), (high, high))]


def broken_end(way, s, y=0.0, count=22, toward=1):
    """끊긴 끝에 남은 부러진 돌."""
    out = []
    for _ in range(count):
        z, w = g.dice.uniform(-2.3, 2.3), g.dice.uniform(0.25, 0.75)
        m = stone(w, w * 0.55, w * 0.8, 40, 0.05, 0.16, 7).spin(g.dice.normal(0, 25)).spin(g.dice.normal(0, 14), "z")
        out.append(way.lay(m.move(toward * g.dice.uniform(-0.2, 0.45) * (1 - abs(z) / 6), y + g.dice.uniform(-0.7, -0.2), z), s))
    return out


def ledge(way, seed, piers, rise, lips=None, more=()):
    """길 한 토막과 그것을 받친 기둥과 날아가는 홍예. `piers`는 (처음, 끝)이고 마지막 것은 탑의 벽에 묻힌다."""
    long = way.at[-1]
    out = [wound(way, seed, [(q, 0, long) for q in (-1, 1)] if lips is None else lips)]
    if piers:
        out.append(aged(join(propped(way, piers, DEEP, seed + 1, rise=rise)), seed + 2, far=1.4, rays=20, streak=0.75))
    if more:
        out.append(aged(join(list(more)), seed + 3, far=0.6))
    return join(out)


def way0():
    """들어온 부벽. 곧게 오다 비탈로 올라 마루로 돈다."""
    r, _ = turned()
    way = lane(((56, 0, 31, 0), (0, 0)), ((31, 0, r, 0), (0, 4)), *into(4)(22.5))
    return ledge(way, 300, [(0, 2.6), (11.4, 14.0), (22.2, 25.2), (37.0, 37.6)], 2.6)


def way1():
    """끊긴 부벽의 안쪽. 홍예의 이맛돌에서 부러졌다."""
    r, _ = turned()
    way = lane(*outof(4)(-22.5), ((r, 0, 30, 0), (4, 0.6)))
    long = way.at[-1]
    start = long - (30 - r)
    return ledge(way, 310, (), 0, more=broken_end(way, long - 0.1) + rib(way, start + 0.4, long - 0.2, 5.2))


def rib(way, a, b, drop, side=2.05):
    """탑에서 뻗다 부러진 홍예의 반쪽. `a`에서 두껍고 `b`에서 얇다."""
    under = lambda s: way.height(s) - THICK - 0.15 - drop * (1 - math.sin(math.pi / 2 * (s - a) / (b - a)))
    out, s = [], np.linspace(a, b, 15)
    for sign in (-1, 1):
        for s0, s1 in zip(s, s[1:]):
            m, high = (s0 + s1) / 2, way.height((s0 + s1) / 2) - THICK + 0.05
            low = under(m)
            y = low
            while y < high - 0.05:
                h = min(g.dice.uniform(0.32, 0.55), high - y)
                out.append(way.lay(stone(s1 - s0 - 0.01, h - 0.012, 0.5, 40).move(0, y + h / 2, sign * (side - 0.2)), m, flat=True))
                y += h
    points = []
    for s0, s1 in zip(s, s[1:]):
        points += [(s0, under(s0), -side), (s1, under(s1), -side), (s1, under(s1), side), (s0, under(s0), side)]
    m = quads(points, [(k, k + 1, k + 2, k + 3) for k in range(0, len(points), 4)], "Rubble", [(z / 3, x / 3) for x, _, z in points])
    out.append(way.lay(smooth(m, 40).tint(0.75), flat=True))
    return out


def stub():
    """건너편에 홀로 남은 부벽의 기둥."""
    way = lane(((39.5, 0, 47, 0), (-0.6, -0.6)),)
    return ledge(way, 320, [(0.2, 7.4)], 1.0, more=broken_end(way, 0.1, toward=-1))


def way2():
    r, _ = turned()
    way = lane(((35, 0, 31.2, 0), (3, 3)), ((31.2, 0, r, 0), (3, 7)), *into(7)(22.5))
    return ledge(way, 330, [(0.1, 3.4), (15.6, 16.2)], 2.6)


def way3():
    r, _ = turned()
    way = lane(*outof(10)(-22.5), ((r, 0, 28, 0), (10, 7.2)), ((28, 0, 35, 0), (7.2, 7.2)))
    long = way.at[-1]
    return ledge(way, 340, [(long - 21.0, long - 20.4), (long - 6.6, long - 0.1)], 2.4)


def way4():
    r, _ = turned()
    way = lane(((35, 0, 31.2, 0), (9.6, 9.6)), ((31.2, 0, r, 0), (9.6, 13.4)), *into(13.4)(HOLE[0]))
    return ledge(way, 350, [(0.1, 3.4), (15.6, 16.2)], 2.6, more=broken_end(way, way.at[-1] - 0.05))


def way5():
    r, _ = turned()
    way = lane(*outof(13.4)(HOLE[1] - 45), ((r, 0, 28, 0), (13.4, 10.6)), ((28, 0, 35, 0), (10.6, 10.6)))
    long = way.at[-1]
    return ledge(way, 360, [(long - 21.0, long - 20.4), (long - 6.6, long - 0.1)], 2.4, more=broken_end(way, 0.05, toward=-1))


def way6():
    """걷지 않는 부벽. 그 밑으로 바람이 지난다."""
    way = lane(((35, 0, 30, 0), (10.6, 10.6)), ((30, 0, 8, 0), (10.6, 18.0)))
    return ledge(way, 370, [(0.1, 4.8), (26.3, 26.9)], 5.0)


def rise():
    """마루의 매끈한 턱. 원점은 밑동의 가운데이고 -x에서 와서 오른다."""
    out, y = [], 0.0
    for h in (0.78, 0.72, 0.80, 0.70):
        z = g.split(2 * HALF + 0.7, 0.9, 1.6) - HALF - 0.35
        out += [stone(0.62, h - 0.01, b - a - 0.01, 130, 0.02, 0.07, 5).move(0.29, y + h / 2 - 0.02, (a + b) / 2) for a, b in zip(z, z[1:])]
        y += h
    return aged(join(out), 381, far=0.6)


# --- 탑 ---------------------------------------------------------------------------

def level(a):
    for from_, to, high in (*ROOFS, *LOW):
        if from_ <= (a + 14) % 360 - 14 < to:
            return high
    return LOW[-1][2]


def apse(a0, a1, seed):
    """길을 인 낮은 벽의 한 쪽. 높고 좁은 창이 줄지어 뚫렸다."""
    path = arc(WALL, a0, a1)
    deg = lambda s: a0 + math.degrees(s / WALL)
    long = run(path)[-1]
    on_way = lambda a: any(f <= (a + 14) % 360 - 14 < t for f, t, _ in ROOFS)
    top = lambda s: min(level(deg(max(s - 0.4, 0.01))), level(deg(min(s + 0.4, long - 0.01)))) - (THICK if on_way(deg(s)) else 0.0)
    holes, frames = [], []
    for a in np.arange(a0 + 7.5, a1 - 4, 15.0):  # 부벽 사이마다 셋씩
        s = round(math.radians(a - a0) * WALL / v.STONE) * v.STONE
        if min(abs((a - 45 * k + 180) % 360 - 180) for k in range(8)) < 6 or min(top(s - 1.6), top(s + 1.6)) < top(s) - 0.1:
            continue
        y = top(s) - 6.4
        holes.append((s - 0.66, s + 0.66, y, y + 4.4, 2))
        frames.append(framed(path, s, y, 0.62, 3.6))
    clear = lambda s, y: all(not (h[0] - 0.5 < s < h[1] + 0.5 and h[2] - 0.35 < y < h[3] + 0.5) for h in holes)
    base = min(top(s) for s in np.linspace(0.1, long - 0.1, 60)) - 9.5
    parts = [core(path, base, top, seed, 0.7, 0, holes)]
    parts[0].p[..., 1] = np.minimum(parts[0].p[..., 1], max(top(s) for s in np.linspace(0, long, 80)) + 0.02)
    parts.append(facing(path, base, top, patchy(seed + 1, 0.70), lambda s, y: False, clear, course=(0.36, 0.72), long=(0.6, 1.9)))
    parts += frames + capped(path, lambda s: top(s) - 0.05, 0.8, clear=lambda s: not on_way(deg(s)), share=0.7)
    # 창턱의 돌림띠
    for s in np.arange(0.5, long - 0.3, 1.0):
        w, c = (np.array([np.interp(s, run(path), q[:, k]) for k in (0, 1)]) for q in (path[1], path[0]))
        parts.append(set_(stone(0.98, 0.24, 0.42, 36), (c[0] + w[0] * 0.05, top(s) - 7.0, c[1] + w[1] * 0.05), np.cross((0, 1, 0), (w[0], 0, w[1]))))
    # 골짜기로 내려가는 밑동은 거칠게만 뜬다
    n = 24
    points = []
    for p, q in zip(np.linspace(a0, a1, n + 1), np.linspace(a0, a1, n + 1)[1:]):
        for y0, y1 in zip(np.linspace(DEEP, base + 0.3, 7), np.linspace(DEEP, base + 0.3, 7)[1:]):
            points += [spot(WALL - 0.06, p, y0), spot(WALL - 0.06, q, y0), spot(WALL - 0.06, q, y1), spot(WALL - 0.06, p, y1)]
    flat = np.array(points)
    ang = np.radians(np.degrees(np.arctan2(-flat[:, 2], flat[:, 0])) % 360) * WALL
    foot = quads(flat, [(k, k + 1, k + 2, k + 3) for k in range(0, len(flat), 4)], "Rubble", np.stack([ang / 3, -flat[:, 1] / 3], 1))
    seam = np.ptp(foot.u[..., 0], axis=1) > 5  # 한 바퀴가 이어지는 데
    foot.u[seam] = np.where(foot.u[seam] > foot.u[seam].max() / 2, foot.u[seam] - TAU * WALL / 3, foot.u[seam]) if seam.any() else foot.u[seam]
    parts.append(foot.tint(0.8))
    return aged(join(parts), seed + 3, far=1.5, rays=20, streak=0.8)


def terrace(seed=430):
    """낮은 벽 위의 지붕. 길 옆은 판판한 돌바닥이고 길이 없는 데는 비스듬한 돌너와다."""
    out = []
    for a0, a1, high in (*ROOFS, *LOW):
        slope = high not in {h for _, _, h in ROOFS}
        rows = np.array((DRUM - 0.2, 10.2, 11.8, 13.3, 14.75)) if not slope else np.linspace(DRUM - 0.2, WALL + 0.25, 9)
        n = max(3, round(math.radians(a1 - a0) * 13 / 1.25))
        up = lambda r: high - 0.05 if not slope else high + (WALL - r) * 0.42
        for i, (r0, r1) in enumerate(zip(rows, rows[1:])):
            cuts = np.linspace(a0, a1, n + 1) + np.concatenate([[0], g.dice.normal(0, 0.5, n - 1), [0]])
            for p, q in zip(cuts, cuts[1:]):
                m, r = (p + q) / 2, (r0 + r1) / 2
                if g.dice.random() < (0.05 if not slope else 0.10):
                    continue
                w = math.radians(q - p) * r
                s = stone(w - 0.02, 0.20, (r1 - r0) + (0.12 if slope else -0.02), 24, 0.03, 0.10, 4)
                s.p[..., 0] *= 1 + s.p[..., 2] / r
                tilt = math.degrees(math.atan(0.42)) + 3 if slope else 0
                out.append(s.spin(tilt, "x").spin(90).spin(m).move(*(spot(r, m) + (0, up(r) - 0.10, 0))))
            for p, q in zip(cuts, cuts[1:]):
                b = [spot(r0, p, up(r0) - 0.14), spot(r1, p, up(r1) - 0.14), spot(r1, q, up(r1) - 0.14), spot(r0, q, up(r0) - 0.14)]
                out.append(quads(b, [(0, 1, 2, 3)], "Rubble", [(x / 3, z / 3) for x, _, z in b]).tint(0.55))
        for e in (a0, a1):  # 단이 지는 데의 마구리
            low = level(e - 1 if e == a0 else e + 1)
            if low < high - 0.3:
                sign = -1 if e == a0 else 1
                for r in np.arange(DRUM + 0.4, 14.8, 0.95):
                    y = high - 0.1
                    bottom = max(low - 0.5, high - 7)
                    while y > bottom:
                        h = min(g.dice.uniform(0.4, 0.7), y - bottom + 0.05)
                        out.append(stone(0.93, h - 0.01, 0.5, 20).spin(e).move(*spot(r, e - sign * math.degrees(0.24 / r), y - h / 2)))
                        y -= h
    return aged(join(out), seed, moss=1.0, far=1.0, rays=18)


def drum():
    """탑의 몸. 뜰의 문이 뚫렸고 꼭대기는 허물어졌다."""
    path = arc(DRUM, -180, 180)
    deg = lambda s: math.degrees(s / DRUM) - 180
    long = run(path)[-1]
    crown = lambda s: 25.6 + 2.2 * float(noise(np.array(math.cos(s / DRUM) * 1.3 + 4), np.array(math.sin(s / DRUM) * 1.3 + 4), 441)) + 0.6 * float(noise(np.array(s * 0.8), np.array(3.0), 442)) - 2.2 * max(0, math.cos(s / DRUM - 0.6)) ** 6 + 6.0 * math.exp(-(deg(s) / 17) ** 4)
    place = lambda a: round(math.radians(a + 180) * DRUM / v.STONE) * v.STONE
    holes, frames = [], []
    for a in range(-157, 180, 45):
        if abs(a) < 30:
            continue
        for y, half, high in ((level(a) + 3.2 if level(a) < 12 else 16.6, 0.72, 4.4), (max(level(a) + 10.4, 19.4) if level(a) < 9 else 0, 0.5, 2.2)):
            if y and y + high + half + 0.6 < crown(place(a)):
                s = place(a)
                holes.append((s - half - 0.02, s + half + 0.02, y, y + high + half + 0.05, 2))
                frames.append(framed(path, s, y, half, high))
    s = place(0)
    holes.append((s - 1.46, s + 1.46, ROOF - 0.1, ROOF + 4.5, 0))
    frames.append(framed(path, s, ROOF, 1.42, 3.0, 90))
    holes.append((s - 0.86, s + 0.86, 24.3, 27.0, 2))  # 처음 선 자리에서도 뜰 너머로 보이는 켜진 창
    frames.append(framed(path, s, 24.4, 0.82, 1.6, 90))
    frames.append(framed((path[0] + path[1] * 0.35, path[1]), s, ROOF, 1.95, 2.9, 70))
    clear = lambda s, y: all(not (h[0] - 0.55 - 0.5 * (h[4] == 0) < s < h[1] + 0.55 + 0.5 * (h[4] == 0) and h[2] - 0.35 < y < h[3] + 0.45 + 0.5 * (h[4] == 0)) for h in holes)
    parts = [core(path, -6, crown, 443, 1.0, 4, holes, slope=True)]
    parts.append(facing(path, -5.8, crown, patchy(444, 0.66), lambda s, y: abs(y - ROOF - 2) < 3 and abs(deg(s)) < 60, clear, course=(0.34, 0.72), long=(0.55, 1.7)))
    parts += frames + capped(path, crown, 1.0)
    for y in (ROOF - 1.2, 23.0):  # 처마 밑의 돌림띠
        for s in np.arange(0.4, long, 0.86):
            if y > ROOF and crown(s) < y + 0.8:
                continue
            w, c = (np.array([np.interp(s, run(path), q[:, k]) for k in (0, 1)]) for q in (path[1], path[0]))
            parts.append(set_(stone(0.85, 0.30, 0.55, 40), (c[0] + w[0] * 0.12, y, c[1] + w[1] * 0.12), np.cross((0, 1, 0), (w[0], 0, w[1]))))
    # 문 안의 방: 막다른 벽이 불빛을 받는다
    room = [(4.6, -1.5, 1.5)]
    for x, z0, z1 in room:
        quad = [(x, ROOF, z1), (x, ROOF, z0), (x, ROOF + 4.6, z0), (x, ROOF + 4.6, z1)]
        parts.append(quads(quad, [(0, 1, 2, 3)], "Rubble", [(z / 3, -y / 3) for _, y, z in quad]))
        for z, flip in ((z0, 1), (z1, -1)):
            side = [(x, ROOF, z), (8.4, ROOF, z), (8.4, ROOF + 4.6, z), (x, ROOF + 4.6, z)][::flip]
            parts.append(quads(side, [(0, 1, 2, 3)], "Rubble", [(a / 3, -y / 3) for a, y, _ in side]))
        floor = [(x, ROOF, z0), (x, ROOF, z1), (8.8, ROOF, z1), (8.8, ROOF, z0)]
        parts.append(quads(floor, [(0, 1, 2, 3)], "Hewn", [(a, z) for a, _, z in floor]).tint(0.7))
    return aged(join(parts), 446, far=1.5, rays=20, streak=0.8)


def pavement(x0, x1, z0, z1, tris=70):
    out = []
    rows = g.split(z1 - z0, 0.6, 1.0) + z0
    for a, b in zip(rows, rows[1:]):
        x = g.split(x1 - x0, 0.8, 1.6) + x0
        out += [stone(q - p - 0.014, 0.26, b - a - 0.014, tris, 0.028, 0.12, 8).move((p + q) / 2, -0.13 + g.dice.uniform(-0.016, 0.010), (a + b) / 2) for p, q in zip(x, x[1:])]
    return out


def yard():
    """지붕의 뜰과 그것을 인 두 기둥과 홍예. 원점은 탑의 가운데의 높이 18이고 들어온 길의 머리 위에 있다."""
    far, half = YARD
    out = pavement(DRUM - 0.3, far, -half, half)
    for x in (far,):
        for a, b in zip((c := g.split(2 * half + 0.7, 0.8, 1.3) - half - 0.35), c[1:]):
            out.append(stone(0.42, 0.62, b - a - 0.01, 60).move(x + 0.05, -0.31, (a + b) / 2))
    for s in (-1, 1):  # 옆의 낮은 난간. 군데군데 떨어져 나갔다
        for a, b in zip((c := g.split(far - DRUM, 0.8, 1.3) + DRUM), c[1:]):
            out.append(stone(b - a - 0.01, 0.55, 0.42, 60).move((a + b) / 2, -0.36, s * (half + 0.12)))
            if g.dice.random() < 0.72:
                out.append(stone(b - a - 0.01, 0.5, 0.36, 60).move((a + b) / 2, 0.16, s * (half + 0.12)))
    r, z, w = PILLARS
    deep = DEEP - ROOF
    for s in (-1, 1):
        p = v.line((r + w, s * z + w), (r + w, s * z - w), (r - w, s * z - w), (r - w, s * z + w), (r + w, s * z + w))
        out.append(core(p, -26, lambda s: -4.4, 455 + s, 0.3, 0))
        out.append(facing(p, -24, lambda s: -4.4, patchy(457 + s, 0.8), course=(0.34, 0.6), long=(0.5, 1.1)))
        out.append(g.skinned(block(2 * w - 0.2, -26 - deep, 2 * w - 0.2), "Rubble").move(r, (deep - 26) / 2, s * z).tint(0.7))
        out += quoins(r - w - 0.05, r + w + 0.05, s * z - w - 0.05, s * z + w + 0.05, -16, -4.4, ((0, 0), (1, 0), (0, 1), (1, 1)), 40)
        out += [stone(2 * w + 0.5 + 0.18 * k, 0.32, 2 * w + 0.5 + 0.18 * k, 90).move(r, -4.3 + 0.32 * k, s * z) for k in range(3)]
        # 기둥머리에서 탑으로 건너간 홍예
        out += g.arcade((r, s * (half + 0.1)), (DRUM - 0.2, s * (half + 0.1)), [-0.5, -0.5], -4.2, 2.6, 0.9, 5.6, (0, s), 40)
        out.append(stone(1.4, 3.5, 1.3, 60, slot="Rubble").move(r, -2.0, s * (z - 0.1)))
    for x, s in ((r + 0.75, 1), (r - 0.75, -1)):  # 두 기둥 사이의 큰 홍예. 이 밑으로 들어온다
        out += g.arcade((x, -s * z), (x, s * z), [-0.55, -0.55], -4.2, 2.9, 0.8, 4.1, (s, 0), 60)
    # 큰 홍예의 어깨에 입힌 겉돌. 처음 선 사람이 마주 보는 낯이다
    wide = z + 0.77
    front = v.line((r - 0.85, wide), (r + 0.78, wide), (r + 0.78, -wide), (r - 0.85, -wide))
    curve = (4.1 ** 2 + 2.9 ** 2) / (2 * 2.9)
    over = lambda k: -1.3 - curve + math.sqrt(max(curve ** 2 - k * k, 0)) + 0.52 if abs(k) < 4.1 else -4.2
    out.append(facing(front, -4.2, lambda k: -0.5, lambda k, y: True, clear=lambda k, y: y > over(k - 1.63 - wide) + 0.12, course=(0.26, 0.42), long=(0.4, 0.9)))
    for x0, x1 in zip(np.linspace(DRUM - 0.3, r + 0.7, 6), np.linspace(DRUM - 0.3, r + 0.7, 6)[1:]):  # 밑에서 올려다본 천장
        for z0, z1 in ((-half, 0), (0, half)):
            q = [(x0, -0.5, z0), (x1, -0.5, z0), (x1, -0.5, z1), (x0, -0.5, z1)]
            out.append(quads(q, [(0, 1, 2, 3)], "Rubble", [(a / 3, b / 3) for a, _, b in q]).tint(0.8))
    top = []
    for x in np.arange(far + 0.2, r + 0.9, 0.6):
        top += [stone(0.62, 0.24, 1.0, 40).move(x, -0.46, a) for a in np.arange(-z + 0.2, z, 1.0)]
    return aged(join(out + top), 451, far=1.2, rays=22, streak=0.7)


def turret():
    """길이 없는 데를 막아선 계단 탑. +x로 뻗고 원점은 탑의 가운데에서 `OUT`만큼 나간 자리다."""
    x0, x1, half = DRUM - 1 - OUT, TURRET[0] - OUT, TURRET[1]
    path = v.line((x0, half), (x1, half), (x1, -half), (x0, -half))
    long = run(path)[-1]
    corner = x1 - x0
    top = lambda s: ROOF + 0.8 + 1.3 * float(noise(np.array(s * 0.35), np.array(2.0), 461)) + 1.0 * math.exp(-((s - corner - half) / 3) ** 2)
    holes, frames = [], []
    for s, y in ((corner + half, 9.5), (corner + half, 1.5), (corner - 4.5, 12.0), (corner + 2 * half + 4.5, 12.0)):
        s = round(s / v.STONE) * v.STONE
        holes.append((s - 0.42, s + 0.42, y, y + 2.6, 2))
        frames.append(framed(path, s, y, 0.40, 2.1))
    clear = lambda s, y: all(not (h[0] - 0.5 < s < h[1] + 0.5 and h[2] - 0.35 < y < h[3] + 0.5) for h in holes)
    parts = [core(path, -8, top, 462, 0.8, 3, holes, slope=True), facing(path, -7.8, top, patchy(463, 0.64), lambda s, y: False, clear, (corner, corner + 2 * half), course=(0.36, 0.72), long=(0.6, 1.7))]
    parts += frames + capped(path, top, 0.8) + quoins(x1 - 1.6, x1 + 0.05, -half - 0.05, half + 0.05, -8, ROOF - 0.4, ((1, 0), (1, 1)), 34)
    points = []
    for (ax, az), (bx, bz) in zip(((x0, half), (x1, half), (x1, -half)), ((x1, half), (x1, -half), (x0, -half))):
        for y0, y1 in zip(np.linspace(DEEP, -7.6, 6), np.linspace(DEEP, -7.6, 6)[1:]):
            points += [(ax, y0, az), (bx, y0, bz), (bx, y1, bz), (ax, y1, az)]
    parts.append(quads(points, [(k, k + 1, k + 2, k + 3) for k in range(0, len(points), 4)], "Rubble", [((x + z) / 3, -y / 3) for x, y, z in points]).tint(0.8))
    return aged(join(parts), 465, far=1.4, rays=20, streak=0.8)


def corbel(x0, x1, half, tall, y, n=4):
    """옆구리에서 내쌓아 위의 것을 받친 돌. x0에 물리고 x1까지 나온다."""
    return [stone((x1 - x0) * (0.45 + 0.55 * (k + 1) / n), tall / n - 0.01, 2 * half, 70, 0.03, 0.10).move(x0 + (x1 - x0) * (0.45 + 0.55 * (k + 1) / n) / 2, y - tall + tall * (k + 0.5) / n, 0) for k in range(n)]


def pinnacle():
    """부벽의 기둥 곁에 선 뾰족한 돌. 원점은 길의 높이이고 길은 -x 쪽에 있다."""
    out, y = corbel(-1.3, 0.48, 0.45, 1.7, -1.6), -1.6
    for w, h in ((0.95, 0.6), (0.86, 0.6), (0.80, 0.62), (0.80, 0.6), (0.98, 0.26)):
        out.append(stone(w, h - 0.01, w, 110, 0.025, 0.09).move(0, y + h / 2, 0))
        y += h
    for s in range(4):  # 네 낯의 작은 박공
        out.append(stone(0.5, 0.42, 0.14, 40).spin(-20, "x").move(0, y + 0.16, 0.38).spin(90 * s))
    for k in range(5):
        w, h = 0.66 - 0.12 * k, 0.50
        m = stone(w, h, w, 80, 0.02, 0.07)
        m.p *= np.stack([1 - 0.20 * (m.p[..., 1] / h + 0.5)] * 3, 2) ** (1, 0, 1)
        out.append(m.spin(g.dice.normal(0, 4)).move(0, y + h / 2, 0))
        y += h - 0.02
    out.append(stone(0.30, 0.20, 0.30, 60, 0.05).move(0, y + 0.04, 0))
    return aged(join(out), 471, far=0.5, moss=1.0)


# --- 돛 ----------------------------------------------------------------------------

def cloth(wide, high, deep, seed, torn):
    """활대에 매여 바람을 안은 해진 돛. 위는 y 0이고 -z에서 부는 바람에 +z로 부푼다."""
    nx, ny = 26, 22
    x, y = np.meshgrid(np.linspace(-0.5, 0.5, nx + 1), np.linspace(0, 1, ny + 1), indexing="ij")
    belly = np.cos(math.pi * x * 0.96) ** 0.7 * np.sin(math.pi * np.clip(y * 0.93 + 0.03, 0, 1)) ** 0.8
    folds = 0.045 * np.sin(x * 46 + 3 * noise(x * 3, y * 2, seed)) * (1 - y) ** 1.5 + 0.05 * noise(x * 7, y * 6, seed + 1)
    hem = 0.10 * noise(x * 9, y * 0 + 1, seed + 2) * (y > 0.97)
    p = np.stack([x * wide * (1 - 0.05 * np.sin(math.pi * y)), -y * high + 0.10 * np.abs(np.sin(x * math.pi * 7)) * (y < 0.02) * -1 + hem, deep * belly + folds], -1)
    middle = lambda i, j: ((i + 0.5) / nx - 0.5, (j + 0.5) / ny)
    points, uv = [], []
    for i in range(nx):
        for j in range(ny):
            a, b = middle(i, j)
            if any(((a - cx) / rx) ** 2 + ((b - cy) / ry) ** 2 < 1 + 0.5 * float(noise(np.array(a * 25), np.array(b * 25), seed + 3)) for cx, cy, rx, ry in torn):
                continue
            c = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
            for order, off in ((c, 0.006), (c[::-1], -0.006)):
                points += [p[q] + (0, 0, off) for q in order]
                uv += [(p[q][0] / 2.4, -p[q][1] / 2.4) for q in order]
    m = quads(points, [(k, k + 1, k + 2, k + 3) for k in range(0, len(points), 4)], "Canvas", uv)
    m = smooth(m, 80)
    blend(m, ease(0.2, 0.9, noise(m.p[..., 0] * 0.8, m.p[..., 1] * 0.5, seed + 5)) * 0.8, (0.62, 0.58, 0.50))
    middle = m.p.mean(1)
    for k in range(-4, 5):  # 폭마다 다른 때와, 덧대어 기운 자리
        pick = (middle[:, 0] / 0.62).round() == k
        m.c[pick] *= g.dice.uniform(0.74, 1.0)
    for _ in range(5):
        px, py = g.dice.uniform(-0.38, 0.38) * wide, -g.dice.uniform(0.12, 0.85) * high
        pick = (np.abs(middle[:, 0] - px) < g.dice.uniform(0.2, 0.45)) & (np.abs(middle[:, 1] - py) < g.dice.uniform(0.2, 0.5))
        m.c[pick] *= np.array((0.72, 0.66, 0.56)) * g.dice.uniform(0.8, 1.15)
    m.c = np.clip(m.c, 0, 1)
    blend(m, ease(0.72, 1.0, -m.p[..., 1] / high) * 0.8, (0.55, 0.52, 0.46))
    return m


def yardarm(wide, at=0.10):
    out = [v.wood(v.LOGS[1].scale(0.15, wide + 0.7, 0.15).spin(90, "z").move(wide / 2 + 0.35, at, 0), "Oak", "x")]
    for x in np.linspace(-wide / 2 + 0.1, wide / 2 - 0.1, 9):
        q = np.linspace(0, TAU, 9)
        out.append(v.rope(np.stack([x + 0.03 * np.cos(q * 2), at + 0.12 * np.sin(q), 0.12 * np.cos(q)], 1), 0.014))
    return out


def sail():
    """가운데 바람을 막은 돛. 원점은 돛대에 걸린 활대의 가운데이고 바람은 -z에서 온다. 활대는 양 끝으로 고르게 뻗는다."""
    wide, high = SAIL
    torn = ((-0.33, 0.80, 0.09, 0.12), (0.18, 0.36, 0.035, 0.09), (0.46, 0.95, 0.12, 0.13), (-0.08, 0.99, 0.05, 0.09))
    out = yardarm(wide) + [cloth(wide, high, 0.75, 480, torn)]
    for s in (-1, 1):
        out.append(v.rope(np.array([(s * wide / 2, -high + 0.1, 0.05), (s * wide * 0.38, -high - 0.5, 0.0), (0, -high - 0.85, -0.05)]), 0.018))
    m = join(out)
    keep = m.c.copy()
    m = shaded(m, far=0.3, rays=16, dark=0.6)
    return m


def great():
    """마지막 큰 돛. 원점은 활대의 가운데다. 무거운 삼베라 아랫자락에 쇠고리를 달았다."""
    torn = ((-0.40, 0.92, 0.10, 0.12), (0.30, 0.62, 0.04, 0.07), (0.05, 1.0, 0.07, 0.07))
    out = yardarm(5.5) + [cloth(5.5, 4.9, 0.55, 490, torn)]
    out += [v.hoop(0.06, 0.02).move(x, -4.9, 0.02) for x in np.linspace(-2.5, 2.5, 6)]
    return shaded(join(out), far=0.3, rays=16, dark=0.6)


def mast():
    """돛대와, 그것을 부벽의 기둥에 물린 버팀목과, 바퀴를 내건 팔. 원점은 발이고 높이 12.4까지 선다. +x가 바깥이고 부벽은 -x와 -z 쪽에 있다."""
    out = [v.beam((0, -1.2, 0), (0, 12.4, 0), 0.36, 0.36, "Oak", (0, 0, 1), 2)]
    for y in (0.0, 1.1):
        out += [v.beam((-8.6, y, s * 0.24), (0.32, y, s * 0.24), 0.18, 0.24, detail=1) for s in (-1, 1)]
        out += [block(0.10, 0.10, 0.75, "Iron").move(x, y, 0) for x in (-0.28, 0.28)]
        out += [v.beam((x, y - 0.22, 0.6), (x, y - 0.22, -2.4), 0.24, 0.22, detail=1) for x in (-7.0, -8.2)]  # 기둥의 옆구리에 박혔다
    out += [v.beam((-6.8, -2.4, s * 0.24), (-0.2, 0.0, s * 0.24), 0.16, 0.20, detail=1) for s in (-1, 1)]
    out.append(v.beam((-6.8, -2.4, 0.5), (-6.8, -2.4, -2.4), 0.24, 0.22, detail=1))
    hub = np.array((-2.9, 4.4, -1.0))
    out += [v.beam((0.2, 4.4, 0.05), hub + (0.62, 0, -0.03), 0.17, 0.20, detail=1), v.beam((0, 2.5, 0), hub + (0.75, -0.1, 0), 0.14, 0.16, detail=1)]
    out += [g.rod(hub, hub + (0.8, 0, 0), 0.036), block(0.12, 0.16, 0.16, "Iron").move(*(hub + (0.6, 0, 0)))]
    out += [block(0.44, 0.07, 0.44, "Iron").move(0, y, 0) for y in (3.2, 6.0, 9.4, 11.9)]
    out.append(g.lathe([(-0.30, 0.03), (-0.30, 0.13), (0.30, 0.13), (0.30, 0.03)], "Oak", 14).move(0, 12.3, 0))
    return aged(v.refine(join(out), 0.5), 481, moss=0.3, far=0.5, dark=0.35)


def gantry():
    """부벽 끝에 세워 큰 돛과 바퀴를 매단 틀. 원점은 길의 가운데이고 x가 길을 가로지르며 +z가 바깥이다. 바람바퀴는 (0, 5.8, 2.9)에 걸린다."""
    out = []
    for s in (-1, 1):
        out.append(v.beam((s * 3.05, -2.0, 0), (s * 3.05, 7.1, 0), 0.34, 0.34, "Oak", (0, 0, 1), 2))
        out.append(v.beam((s * 3.05, 5.2, 0), (s * 1.7, 6.85, 0), 0.20, 0.22, "Oak", (0, 0, 1), 1))
        out.append(v.beam((s * 3.05, 4.4, 0.1), (s * 3.05, -1.2, -3.0), 0.20, 0.22, "Oak", (1, 0, 0), 1))
        out += [block(0.42, 0.08, 0.42, "Iron").move(s * 3.05, y, 0) for y in (0.15, 5.0, 6.7)]
        out.append(v.beam((s * 0.55, 7.2, -1.0), (s * 0.55, 7.2, 3.5), 0.20, 0.24, "Oak", (0, 1, 0), 1))  # 바퀴를 내건 두 팔
        out.append(v.beam((s * 0.55, 7.1, 2.9 + 0.35), (s * 0.55, 5.6, 2.9 + 0.35), 0.13, 0.13, "Dark", (0, 0, 1), 1))
    for z in (0.0, -2.7):  # 길 밑에서 기둥에 박힌 들보
        out.append(v.beam((-3.4, -1.25 - 0.25 * (z == 0), z), (3.4, -1.25 - 0.25 * (z == 0), z), 0.28, 0.30, "Oak", (0, 1, 0), 1))
    out.append(v.beam((-3.7, 6.95, 0), (3.7, 6.95, 0), 0.34, 0.36, "Oak", (0, 1, 0), 2))
    out.append(g.rod((-0.62, 5.8, 3.25), (0.62, 5.8, 3.25), 0.04))
    out.append(g.rod((0, 5.8, 2.9), (0, 5.8, 3.35), 0.035))
    return aged(v.refine(join(out), 0.5), 482, moss=0.3, far=0.5, dark=0.35)


def stand():
    """부벽의 옆에 내쌓아 세운 바람바퀴의 돌기둥. 원점은 굴대이고 바퀴는 -z를 보며 길은 -x 쪽에 있다."""
    out, y = [m.move(0, 0, 0.62) for m in corbel(-1.4, 0.5, 0.45, 2.0, -2.9)], -2.9
    for w, h in ((0.95, 0.5), (0.80, 0.55), (0.72, 0.60), (0.72, 0.55), (0.86, 0.30)):
        out.append(stone(w, h - 0.01, w, 120, 0.02, 0.08).move(0, y + h / 2, 0.62))
        y += h
    out += [v.beam((x, y, 0.62), (x, 0.12, 0.62), 0.12, 0.14, "Oak", (0, 0, 1), 1) for x in (-0.20, 0.20)]
    out.append(g.rod((0, 0, 0.18), (0, 0, 0.80), 0.036))
    out.append(block(0.56, 0.08, 0.12, "Iron").move(0, 0, 0.62))
    return aged(v.refine(join(out), 0.35), 483, moss=0.7, far=0.5, dark=0.3)


def gate():
    """들어온 문. 원점은 길의 가운데이고 +x가 바깥이다. 문은 닫혀 있다."""
    out, deep = [], 3.2
    for s in (-1, 1):
        out += quoins(0, deep, s * 3.4 - 1.0, s * 3.4 + 1.0, -2.6, 5.2, ((0, 0), (0, 1), (1, 0), (1, 1)), 60)
        p = v.line((0.05, s * 3.4 - 0.95), (0.05, s * 3.4 + 0.95), (deep - 0.05, s * 3.4 + 0.95), (deep - 0.05, s * 3.4 - 0.95), (0.05, s * 3.4 - 0.95))
        p = (p[0][::-1], p[1][::-1] * -1) if (p[1][0] @ (1, 0)) > 0 else p
        out.append(core(p, -2.6, lambda s: 5.2, 505 + s, 0.3, 0))
        out.append(facing(p, -2.6, lambda s: 5.2, patchy(507 + s, 0.8), lambda s, y: True))
        out += [m.spin(90 * s).move(1.6, 0, s * 2.0) for m in corbel(-1.0, 2.4, 1.6, 2.2, -2.6)]
    for x, s in ((0.02, -1), (deep - 0.02, 1)):
        out += g.arcade((x, -s * 4.4), (x, s * 4.4), [7.0, 7.0], 3.2, 2.0, 1.6, 2.4, (s, 0), 70)
    top = v.line((0, 4.4), (deep, 4.4), (deep, -4.4), (0, -4.4), (0, 4.4))
    out += capped(top, lambda s: 6.95 + 0.5 * float(noise(np.array(s * 0.5), np.array(3.0), 509)), 1.6, 0.95, 60)
    y = -0.05  # 참나무 문
    for a, b in zip((c := g.split(4.8, 0.30, 0.42) - 2.4), c[1:]):
        out.append(v.beam((2.2, y, (a + b) / 2), (2.2, y + 5.4, (a + b) / 2), b - a - 0.012, 0.12, "Dark" if g.dice.random() < 0.4 else "Oak", (1, 0, 0), 1))
    out += [block(0.05, 0.14, 4.7, "Iron").move(2.10, h, 0) for h in (0.7, 2.0, 3.4)]
    out += [block(0.06, 0.06, 0.06, "Iron").spin(45, "x").move(2.07, h, z) for h in (0.7, 2.0, 3.4) for z in np.linspace(-2.1, 2.1, 9)]
    return aged(v.refine(join(out), 0.6), 510, far=1.0, rays=22)


def canvas(size):
    """비바람에 누렇게 바랜 삼베. 올이 굵고 폭마다 기운 솔기가 있다."""
    k = np.arange(size)
    x, y = np.meshgrid(k, k, indexing="xy")
    warp, weft = np.sin(x * TAU * 128 / size), np.sin(y * TAU * 128 / size)
    weave = 0.5 + 0.5 * np.where((x * 128 // size + y * 128 // size) % 2, warp, weft)
    stain = v.cloud(4, 495, 6)
    base = np.array((0.385, 0.375, 0.345)) * (1 + 0.10 * (weave - 0.5) + 0.34 * stain)[..., None]
    seam = np.exp(-(((x * 4 / size) % 1 - 0.5) / 0.012) ** 2)
    base *= (1 - 0.30 * seam)[..., None]
    skin = np.stack([0.5 + 0.10 * np.gradient(weave, axis=1) * 3, 0.5 + 0.10 * np.gradient(weave, axis=0) * 3, np.full(x.shape, 0.95)], 2)
    return np.dstack([np.clip(base, 0, 1), np.ones(x.shape)]), np.clip(skin, 0, 1)


MODELS = {
    "FlyWay0": way0, "FlyWay1": way1, "FlyStub": stub, "FlyWay2": way2, "FlyWay3": way3, "FlyWay4": way4, "FlyWay5": way5, "FlyWay6": way6,
    "FlyRise": rise, "FlyApse0": lambda: apse(-14, 112, 401), "FlyApse1": lambda: apse(112, 250, 411), "FlyApse2": lambda: apse(250, 346, 421),
    "FlyTerrace": terrace, "FlyDrum": drum, "FlyYard": yard, "FlyTurret": turret, "FlyPinnacle": pinnacle,
    "FlySail": sail, "FlyGreat": great, "FlyMast": mast, "FlyGantry": gantry, "FlyStand": stand, "FlyGate": gate,
}


def main(hollow, abandoned, path, only=""):
    v.bpy.ops.wm.read_factory_settings(use_empty=True)
    a = v.Source(hollow)

    def unit(m):
        m = m.foot()
        lo, hi = m.bounds()
        return m.scale(*(1 / (hi - lo)))
    beam, pole = a.mesh("S_Worn_Wooden_Beam"), a.mesh("S_Modular_Fence_ufflaitdw_lod3_Var1")
    v.BEAMS = [unit(smooth(beam, 50, 76)), unit(smooth(beam, 50, 180)), unit(beam)]
    v.LOGS = [unit(smooth(pole, 60, n)) for n in (80, 260, 900)]
    meshes, total = {}, 0
    for seed, (name, make) in enumerate(MODELS.items()):
        if only and name not in only.split(","):
            continue
        g.dice, v.rng = np.random.default_rng(1500 + seed), np.random.default_rng(1700 + seed)
        m = meshes[name] = make()
        lo, hi = m.bounds()
        total += len(m.p)
        assert np.abs(m.p).max() < 49 and np.isfinite(m.p).all() and np.isfinite(m.u).all(), (name, lo, hi)
        print(f"{name:12} {len(m.p):6} {lo.round(2).tolist()} {hi.round(2).tolist()} {[v.SLOTS[k] for k in np.unique(m.m)]}", flush=True)
    v.write(path, meshes, g.sheets(a) | {"Canvas": canvas(v.SIZE)})
    print("삼각형", total, "크기", round(Path(path).stat().st_size / 1e6, 1), "MB")


if __name__ == "__main__":
    main(*sys.argv[sys.argv.index("--") + 1:][:4])
