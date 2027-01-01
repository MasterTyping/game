"""끝 층에서 내려다보이는 골짜기. 땅 열두 조각, 숲, 남탑의 밑동, 그리고 지나온 층들이 모인 성이다.

python3 game/assets/scans/vale_land.py land.npz
VALE=land.npz blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/sum_vale.py -- game/assets/scans/sum_vale.glb [이름,이름]

- 원점은 남탑의 축이 성의 바닥에 닿는 데다. +x가 동쪽, +z가 남쪽이고 단위는 미터다. 게임은 `RISE`만큼 내려 한 번씩 그린다.
- 땅은 제 그림을 갖는다. 해와 그림자를 이미 구웠으므로 `weather.rs`의 `CLEAR`에서 해의 쪽을 바꾸면 땅도 다시 굽는다.
- 성의 그림은 `belfry.glb`의 것을 이름으로 빌린다. 60m보다 가까이서 볼 일이 없어 돌 하나하나는 그림에 맡긴다.
"""

import math
import os
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import village as v  # noqa: E402

import gutter as g  # noqa: E402
import keep as k  # noqa: E402
from village import ease, join, quads  # noqa: E402

LANDS = [f"ValeNear{n}" for n in range(4)] + [f"ValeFar{n}" for n in range(8)]
v.SLOTS, v.CUT = [*v.SLOTS, *LANDS, "Twigs"], ("Twigs",)
k.BARE = len(v.SLOTS)  # 그림이 없는 칸은 늘 맨 뒤다

LAND = np.load(os.environ["VALE"])
STEP, SPOKES = len(LAND["near"]) - 1, LAND["far"].shape[1] // 8
TAU = math.tau
WARM = (1.14, 0.98, 0.78)  # 볕에 누렇게 바랜 석회석


# --- 땅 --------------------------------------------------------------------------

def sheet(p, n, slot, keep=None):
    """격자로 둔 점을 면으로 잇는다. 그림은 격자에 꼭 맞고 화소 반 칸씩 들여 읽는다."""
    a, b = p.shape[:2]
    u, w = np.meshgrid(np.linspace(0, 1, b), np.linspace(0, 1, a))
    uv = np.stack([u, w], -1) * (1 - 1 / 1024) + 0.5 / 1024
    i, j = (q.ravel() for q in np.meshgrid(np.arange(a - 1), np.arange(b - 1), indexing="ij"))
    tri = np.concatenate([np.array(t).transpose(2, 1, 0) for t in (((i, j), (i + 1, j), (i + 1, j + 1)), ((i, j), (i + 1, j + 1), (i, j + 1)))])
    i, j = tri[:, 0], tri[:, 1]
    m = v.Mesh(p[i, j], n[i, j], uv[i, j], v.SLOTS.index(slot))
    up = np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0])[:, 1] < 0
    for q in (m.p, m.n, m.u):
        q[up] = q[up][:, ::-1]
    return m if keep is None else m[keep(m.p.mean(1))]


def near(k_):
    i, j, half = k_ // 2, k_ % 2, STEP // 2
    cut = np.s_[i * half:(i + 1) * half + 1, j * half:(j + 1) * half + 1]
    return sheet(LAND["near"][cut].astype(float), LAND["near_n"][cut].astype(float), LANDS[k_], lambda c: np.hypot(c[:, 0], c[:, 2]) < 328)


def far(k_):
    cut = np.s_[:, k_ * SPOKES:(k_ + 1) * SPOKES + 1]
    p = LAND["far"][cut].astype(float)
    p[0, :, 1] -= 1.5  # 가운데의 땅 밑으로 살짝 물린다
    return sheet(p, LAND["far_n"][cut].astype(float), LANDS[4 + k_])


def twigs():
    """잎 뭉치의 그림 넷: 왼쪽 둘은 넓은 잎, 오른쪽 둘은 솔가지다. 빛깔은 나무마다 정점이 물들이므로 밝기만 담는다."""
    dice = np.random.default_rng(9970)
    out = np.zeros((1024, 1024, 4), "f4")
    out[..., :3] = 0.55  # 오린 가장자리로 번지는 빛깔이다. 잎보다 어두우면 나무마다 검은 테가 선다
    for tile in range(4):
        ox, oy, pine = 512 * (tile % 2), 512 * (tile // 2), tile % 2 == 1
        if not pine:  # 잔가지의 뭉치. 뭉치마다 위가 밝고 밑이 어두워 멀리서도 속이 읽힌다
            r, q = 205 * dice.random(44) ** 0.65, dice.uniform(0, TAU, 44)
            tufts = np.stack([256 + r * np.cos(q), 256 + r * np.sin(q), dice.uniform(18, 46, 44)], -1)
        for n in range(900 if pine else 44 * 34):
            # 속의 어두운 잎부터 겉의 밝은 잎까지 포갠다.
            top, lit = n / (900 if pine else 44 * 34), 1.0
            if pine:  # 가운데 줄기에서 아래로 처진 바늘가지
                t = dice.random()
                cx, cy, turn = 256 + dice.normal(0, 1) * 105 * (0.25 + 0.75 * t), 50 + 410 * t, dice.normal(1.57, 0.55)
                long, wide = dice.uniform(16, 32), dice.uniform(3.0, 5.5)
            else:
                ox_, oy_, size = tufts[n // 34]
                r, q = size * math.sqrt(dice.random()), dice.uniform(0, TAU)
                cx, cy, turn, long, wide = ox_ + r * math.cos(q), oy_ + r * math.sin(q), dice.uniform(0, TAU), dice.uniform(8, 14), dice.uniform(4, 7)
                lit = 1.0 - 0.45 * r * math.sin(q) / size
            x0, x1, y0, y1 = (int(np.clip(a, 2, 509)) for a in (cx - long - 2, cx + long + 2, cy - long - 2, cy + long + 2))
            y, x = np.mgrid[y0:y1, x0:x1].astype(float)
            a, b = (x - cx) * math.cos(turn) + (y - cy) * math.sin(turn), (y - cy) * math.cos(turn) - (x - cx) * math.sin(turn)
            inside = (a / long) ** 2 + (b / wide) ** 2 < 1
            shade = (0.38 + 0.50 * top) * lit * dice.uniform(0.75, 1.15) * (1 - 0.18 * (b > 0))
            part = out[oy + y0:oy + y1, ox + x0:ox + x1]
            part[inside] = np.stack([shade, shade, shade * 0.94, np.ones_like(shade)], -1)[inside]
    return out


def woods():
    """숲 가장자리와 산등성이에 선 나무. 저마다 잎 뭉치의 그림 몇 장을 수관의 겉에 세우고, 둥근 법선으로 비춘다."""
    dice = np.random.default_rng(9960)
    all_ = LAND["trees"].astype(float)
    r = np.hypot(all_[:, 0], all_[:, 2])
    all_, m = all_[(r > 330) | (np.cumsum(r <= 330) <= 5200)], []
    for x, y, z, kind, luck in all_:
        close = math.hypot(x, z) < 330
        pine, tall = kind > -0.05, 7.5 + 7.5 * (luck * 7.3 % 1)
        count = (9 if pine else 18) if close else (6 if pine else 7)
        h, q = (np.arange(count) + 0.5) / count, np.arange(count) * 2.4 + dice.uniform(0, TAU)
        if pine:
            wide, size = tall * 0.13 * (1.15 - h), tall * (0.36 - 0.17 * h)
            at = np.stack([wide * np.cos(q), tall * (0.20 + 0.70 * h), wide * np.sin(q)], -1)
            up = np.tile((0.0, 1.0, 0.0), (count, 1))
            way = np.stack([np.cos(q), 0 * h + 0.55, np.sin(q)], -1)
        else:
            lift = 1.75 * h - 0.75
            wide, size = tall * 0.25 * np.sqrt(1 - lift ** 2) * dice.uniform(0.75, 1.3, count), tall * dice.uniform(0.17, 0.27, count) * (1 if close else 1.25)
            at = np.stack([wide * np.cos(q), tall * (0.55 + 0.27 * lift), wide * np.sin(q)], -1)
            up = dice.normal(0, 1, (count, 3))
            way = np.stack([np.cos(q) * np.sqrt(1 - lift ** 2), lift + 0.25, np.sin(q) * np.sqrt(1 - lift ** 2)], -1)
        way /= np.linalg.norm(way, axis=1, keepdims=True)
        side = np.cross(up, way)
        side /= np.linalg.norm(side, axis=1, keepdims=True)
        up = np.cross(way, side)
        corner = np.stack([at + (e * side + f * up) * size[:, None] for e, f in ((-1, -1), (1, -1), (1, 1), (-1, 1))], 1)
        # 잎 뭉치는 가운데에서 바깥으로 둥글게 비친다.
        n = corner - (0, tall * 0.42, 0)
        n /= np.linalg.norm(n, axis=-1, keepdims=True)
        tile = dice.integers(0, 2, count)
        uv = np.stack([np.stack([0 * tile + (e + int(pine)) * 0.5 + 0.004 * (1 - 2 * e), (tile + f) * 0.5 + 0.004 * (1 - 2 * f)], -1) for e, f in ((0, 1), (1, 1), (1, 0), (0, 0))], 1)
        tone = np.array((0.070, 0.094, 0.050) if pine else ((0.205, 0.160, 0.066), (0.145, 0.146, 0.060), (0.178, 0.122, 0.060), (0.232, 0.184, 0.076))[int(luck * 3.99)])
        shade = tone * (0.62 + 0.55 * np.clip(corner[..., 1:2] / tall, 0, 1.1)) * dice.uniform(0.82, 1.18, (count, 1, 1))
        pick = np.array((0, 1, 2, 0, 2, 3))
        fan = lambda a: a[:, pick].reshape(count * 2, 3, -1)
        m.append(v.Mesh(fan(corner + (x, y, z)), fan(n), fan(uv), v.SLOTS.index("Twigs"), np.clip(fan(shade), 0, 1)))
    return join(m)


# --- 성 --------------------------------------------------------------------------

def face(points, slot, tile, tone=1.0, size=7.0):
    """네모 한 장. 그림은 미터로 입힌다."""
    p = np.array(points, float)
    along = (p[1] - p[0]) / np.linalg.norm(p[1] - p[0])
    up = np.cross(np.cross(p[1] - p[0], p[3] - p[0]), along)
    up /= np.linalg.norm(up)
    shift = g.dice.random(2)
    uv = [((q - p[0]) @ along / tile + shift[0], -(q - p[0]) @ up / tile + shift[1]) for q in p]
    return v.refine(quads(p, [(0, 1, 2, 3)], slot, uv), size).tint(*(np.ones(3) * tone))


def lay(way):
    """+x가 수평의 `way`를 보도록 돌린다."""
    x, y = np.array((way[0], 0.0, way[1])), np.array((0.0, 1.0, 0.0))
    return np.stack([x, y, np.cross(x, y)], 1)


def box(x0, x1, y0, y1, z0, z1, slot="Hewn", tile=6.0, tone=1.0, top=None, size=7.0):
    """밑면이 없는 상자. `top`은 윗면의 재질이다."""
    m = [face([(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)], slot, tile, tone, size), face([(x1, y0, z0), (x0, y0, z0), (x0, y1, z0), (x1, y1, z0)], slot, tile, tone, size),
         face([(x1, y0, z1), (x1, y0, z0), (x1, y1, z0), (x1, y1, z1)], slot, tile, tone, size), face([(x0, y0, z0), (x0, y0, z1), (x0, y1, z1), (x0, y1, z0)], slot, tile, tone, size),
         face([(x0, y1, z1), (x1, y1, z1), (x1, y1, z0), (x0, y1, z0)], top or slot, tile, tone, size)]
    return join(m)


def spike(x, y, z, w, h, slot="Hewn", sides=4, tone=0.9):
    """뾰족한 돌모자."""
    q = np.arange(sides) * TAU / sides + math.pi / sides
    r = w / math.cos(math.pi / sides)
    return join([quads([(x + r * math.cos(a), y, z - r * math.sin(a)), (x + r * math.cos(a + TAU / sides), y, z - r * math.sin(a + TAU / sides)), (x, y + h, z)], [(0, 1, 2)], slot, [(0, 0), (w / 2, 0), (w / 4, -h / 4)]) for a in q]).tint(tone)


def drum(x, z, r, y0, y1, slot="Hewn", tile=6.0, sides=20, inward=False, r1=None, tone=1.0, gap=()):
    """둥근 벽. `r1`을 주면 위가 좁아지고 `gap`의 면은 비운다."""
    r1, m = r if r1 is None else r1, []
    for j in range(sides):
        if j in gap:
            continue
        a, c = j * TAU / sides, (j + 1) * TAU / sides
        p = [(x + q * math.cos(t), y, z - q * math.sin(t)) for q, t, y in ((r, a, y0), (r, c, y0), (r1, c, y1), (r1, a, y1))]
        if math.hypot(p[2][0] - p[3][0], p[2][2] - p[3][2]) < 0.05:
            p[2] = (p[2][0], p[2][1], p[2][2] + 0.06)
        m.append(face([p[1], p[0], p[3], p[2]] if inward else p, slot, tile, tone * g.dice.uniform(0.93, 1.05)))
    return join(m)


def rim(x, z, r0, r1, y, slot="Hewn", sides=20, tile=5.0, y1=None, tone=1.0, span=(0, 20)):
    """둥근 테의 윗면. `y1`을 주면 안쪽이 그 높이로 기운다."""
    y1, m = y if y1 is None else y1, []
    for j in range(*span):
        a, c = j * TAU / sides, (j + 1) * TAU / sides
        at = lambda r, t, h: (x + r * math.cos(t), h, z - r * math.sin(t))
        m.append(face([at(r1, a, y), at(r1, c, y), at(r0, c, y1), at(r0, a, y1)], slot, tile, tone * g.dice.uniform(0.88, 1.08), 4.0))
    return join(m)


def window(w, y0, y1, glow=0.045):
    """뾰족한 홍예창. 원점은 벽의 낯이고 +z를 본다. 둘레의 돌테와 문살이 있다."""
    rise = w * 1.15
    edge = lambda w, y0, y1: [(-w, y0, 0), (w, y0, 0), (w, y1 - rise, 0), (w * 0.62, y1 - rise * 0.42, 0), (0, y1, 0), (-w * 0.62, y1 - rise * 0.42, 0), (-w, y1 - rise, 0)]
    fan = [(0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 5), (0, 5, 6)]
    hole = quads(edge(w, y0, y1), fan, "Slate", [(x / 5, -y / 5) for x, y, _ in edge(w, y0, y1)]).move(0, 0, 0.16)
    hole.m[:], hole.c[:] = k.BARE, glow * np.array((0.50, 0.55, 0.62))  # 그림을 입히면 어둠에 벽돌 무늬가 비친다
    frame = quads(edge(w + 0.45, y0 - 0.5, y1 + 0.6), fan, "Hewn", [(x / 5, -y / 5) for x, y, _ in edge(w, y0, y1)]).tint(1.1).move(0, 0, 0.10)
    bars = [v.block(0.22, y1 - y0 - rise * 0.5, 0.2, "Hewn").move(0, (y0 + y1 - rise * 0.5) / 2, 0.22)] + [v.block(2 * w, 0.18, 0.16, "Hewn").move(0, y, 0.20) for y in np.arange(y0 + 3.2, y1 - rise, 3.4)]
    return join([frame, hole] + bars)


def slates(a, b, c, d, gone=0.05, tone=0.95):
    """지붕 한 면(처마의 두 점, 마루의 두 점). 판돌이 벗겨진 데에는 널이 드러나고, 새로 이은 데는 빛깔이 다르다."""
    a, b, c, d = (np.array(p, float) for p in (a, b, c, d))
    wide, high = np.linalg.norm(b - a), np.linalg.norm(d - a)
    nx, ny = max(1, round(wide / 3.2)), max(1, round(high / 3.0))
    at = lambda s, t: (a * (1 - s) + b * s) * (1 - t) + (d * (1 - s) + c * s) * t
    m = []
    sag = np.cross(b - a, d - a)
    sag /= np.linalg.norm(sag)
    for i in range(nx):
        for j in range(ny):
            p = [at((i + e) / nx, (j + f) / ny) - sag * 0.30 * math.sin(math.pi * (j + f) / ny) for e, f in ((0, 0), (1, 0), (1, 1), (0, 1))]
            bare = g.dice.random() < gone
            uv = [(q / 1.7 + 0.13 * i, r / 1.7) for q, r in ((0, 0), (wide / nx, 0), (wide / nx, -high / ny), (0, -high / ny))]
            shade = (0.55 if bare else tone) * g.dice.uniform(0.80, 1.12) * (0.80 + 0.28 * (j + 0.5) / ny)
            m.append(quads(p, [(0, 1, 2, 3)], "Dark" if bare else "Slate", uv).tint(shade * 1.02, shade, shade * 0.95))
    return join(m)


def flyer(x, side, axis, pier, wall, low, high):
    """뛰어넘는 부벽 하나: 바깥 기둥과 뾰족돌, 위아래 두 줄의 다리. `side`는 +1 남쪽, -1 북쪽이다."""
    z0, z1 = axis + side * pier, axis + side * wall
    m = [box(x - 1.3, x + 1.3, 0, low + 3, z0 - 1.9, z0 + 1.9), box(x - 1.0, x + 1.0, low + 3, low + 8, z0 - 1.4, z0 + 1.4), spike(x, low + 8, z0, 1.15, 7.0)]
    for drop in (0.0, 8.0):
        t = np.linspace(0, 1, 6)
        z, over = z0 + (z1 - z0) * t, low + 1.5 - drop + (high - low) * t
        under = over - 1.3 - 3.2 * (1 - np.sqrt(np.clip(1 - (1 - t) ** 2, 0, 1)))
        for e, flip in ((-0.55, side > 0), (0.55, side < 0)):
            p = [(x + e, y, q) for q, y in zip([*z, *z[::-1]], [*under, *over[::-1]])]
            f = [(i, i + 1, 10 - i, 11 - i) for i in range(5)]
            m.append(quads(p, [q[::-1] for q in f] if flip else f, "Hewn", [(q[2] / 5, -q[1] / 5) for q in p]))
        for edge, flip in ((over, side < 0), (under, side > 0)):
            p = [(x + e, y, q) for e in (-0.55, 0.55) for q, y in zip(z, edge)]
            f = [(i, i + 1, i + 7, i + 6) for i in range(5)]
            m.append(quads(p, [q[::-1] for q in f] if flip else f, "Hewn", [(q[0] / 5, q[2] / 5) for q in p]).tint(1.08))
    return m


def crenels(x0, z0, x1, z1, y, every=2.6, lost=0.22, high=1.5):
    """성가퀴. 군데군데 빠졌다."""
    a, b = np.array((x0, z0), float), np.array((x1, z1), float)
    way, long = (b - a) / np.linalg.norm(b - a), np.linalg.norm(b - a)
    out = []
    for s in np.arange(every / 2, long, every):
        if g.dice.random() > lost:
            p = a + way * s
            out.append(v.block(every * 0.58, high * g.dice.uniform(0.7, 1.1), 0.8, "Hewn").turn(lay(way), (p[0], y + high * 0.45, p[1])))
    return out


def nave():
    """본당. 3층의 높은 회랑과 1층의 부벽 길이 여기 있다. x 14에서 168, 가운데는 z -48이다."""
    m, c, eave, ridge, bays = [], -48.0, 42.0, 62.0, np.linspace(14, 168, 15)
    m += [box(14, 168, 0, eave, c - 10, c + 10), box(14, 168, 0, 20, c + 10, c + 20), box(14, 168, 0, 20, c - 20, c - 10)]
    for s in (1, -1):
        for i, (a, b) in enumerate(zip(bays, bays[1:])):
            if 82 < (a + b) / 2 < 102:
                continue
            q = [(a, 20, c + s * 20.8), (b, 20, c + s * 20.8), (b, 26, c + s * 10), (a, 26, c + s * 10)]
            m.append(slates(*(q if s > 0 else [q[1], q[0], q[3], q[2]]), gone=0.10))
            q = [(a, eave, c + s * 11), (b, eave, c + s * 11), (b, ridge, c), (a, ridge, c)]
            m.append(slates(*(q if s > 0 else [q[1], q[0], q[3], q[2]]), gone=(0.04, 0.0, 0.16, 0.02)[(i + (s > 0)) % 4]))
            mid = (a + b) / 2
            turn = 0 if s > 0 else 180
            m += [window(2.5, 27.5, 39.5).spin(turn).move(mid, 0, c + s * 10), window(2.2, 5, 16).spin(turn).move(mid, 0, c + s * 20)]
            if i % 3 == 1:  # 지붕창
                z = c + s * 7.4
                m += [box(mid - 1.1, mid + 1.1, 46, 50.2, min(z, z - s * 4), max(z, z - s * 4), tone=0.9), window(0.55, 47.2, 49.8).spin(turn).move(mid, 0, z)]
                for e in (1, -1):
                    q = [(mid + e * 1.4, 49.9, z + s * 0.5), (mid + e * 1.4, 49.9, z - s * 5.4), (mid, 51.9, z - s * 5.4), (mid, 51.9, z + s * 0.5)]
                    m.append(slates(*(q if e * s > 0 else [q[1], q[0], q[3], q[2]]), gone=0))
        for x in bays:
            if not 82 < x < 102:
                m += flyer(x, s, c, 24.5, 10.2, 29, 38)
        m += crenels(14, c + s * 11.2, 82, c + s * 11.2, eave + 0.3, 1.9, 0.18, 1.3) + crenels(102, c + s * 11.2, 168, c + s * 11.2, eave + 0.3, 1.9, 0.30, 1.3)
        m.append(box(14, 168, eave - 1.1, eave + 0.4, c + s * 11 - 0.9, c + s * 11 + 0.9, tone=1.1))  # 사람이 다니는 처마의 물길
    m.append(box(14, 168, ridge - 0.5, ridge + 0.5, c - 0.35, c + 0.35, "Iron", 4))
    # 가로칸과 그 위의 가는 첨탑
    m.append(box(82, 102, 0, eave, c - 31, c + 31))
    for s, e in ((1, 1), (1, -1), (-1, 1), (-1, -1)):
        q = [(92 + e * 11, eave, c + s * 31), (92 + e * 11, eave, c), (92, ridge, c), (92, ridge, c + s * 31)]
        m.append(slates(*(q if e * s > 0 else [q[1], q[0], q[3], q[2]]), gone=0.06))
    for s in (1, -1):
        p = [(82, eave, c + s * 31), (102, eave, c + s * 31), (92, ridge + 1.5, c + s * 31)]
        m.append(quads(p, [(0, 1, 2) if s > 0 else (1, 0, 2)], "Hewn", [(q[0] / 6, -q[1] / 6) for q in p]))
        m += [window(5.2, 12, 40).spin(0 if s > 0 else 180).move(92, 0, c + s * 31), window(1.5, 46, 53).spin(0 if s > 0 else 180).move(92, 0, c + s * 31.05)]
        for x in (82, 102):
            m += [box(x - 2, x + 2, 0, 46, c + s * 31 - 2, c + s * 31 + 2), spike(x, 46, c + s * 31, 2.0, 11)]
    m += [box(89.6, 94.4, 57, 68, c - 2.4, c + 2.4, "Dark", 3, 0.8), spike(92, 68, c, 2.9, 25, "Slate", 8, 0.75)]
    m += [window(0.9, 62, 67, 0.05).spin(a).move(92 + 2.45 * math.sin(math.radians(a)), 0, c + 2.45 * math.cos(math.radians(a))) for a in (0, 90, 180, 270)]
    # 둥근 뒤쪽
    for r, top, high, peak in ((10, eave, ridge, 0.1), (20, 20, 26, 10)):
        for j in range(6):
            a, b = math.pi * (j / 6 - 0.5), math.pi * ((j + 1) / 6 - 0.5)
            at = lambda q, t, y: (168 + q * math.cos(t), y, c - q * math.sin(t))
            m.append(face([at(r, a, 0), at(r, b, 0), at(r, b, top), at(r, a, top)], "Hewn", 6.0))
            m.append(slates(at(r + 0.9, a, top), at(r + 0.9, b, top), at(peak, b, high), at(peak, a, high), 0.08))
            w = window(1.7, top - 15, top - 2.5).spin(90 + math.degrees((a + b) / 2))
            m.append(w.move(*at(r * math.cos(math.pi / 12), (a + b) / 2, 0)))
    return m


def glasshall():
    """3층 반짝의 유리홀. 본당 북쪽에 붙은 둥근 온실이다. 쇠살에 물린 유리 지붕이 하늘을 비추고 몇 장은 깨졌다."""
    x, z, r, m = 100.0, -104.0, 16.0, []
    m.append(drum(x, z, r, 0, 40, sides=16))
    for j in range(16):
        a = 22.5 * (j + 0.5)
        m.append(window(1.8, 18, 36, 0.16).spin(a + 90).move(x + r * 0.981 * math.cos(math.radians(a)), 0, z - r * 0.981 * math.sin(math.radians(a))))
        q = math.radians(22.5 * j)
        m += [box(-0.8, 0.8, 0, 42, -0.9, 0.9).spin(22.5 * j).move(x + (r + 0.5) * math.cos(q), 0, z - (r + 0.5) * math.sin(q)), spike(x + (r + 0.5) * math.cos(q), 42, z - (r + 0.5) * math.sin(q), 0.9, 4)]
    at = lambda e, t: (x + (r - 0.6) * math.cos(e) * math.cos(t), 40 + 17 * math.sin(e), z - (r - 0.6) * math.cos(e) * math.sin(t))
    lift = np.linspace(0, 1.38, 6)
    for j in range(16):
        a, b = math.radians(22.5 * j), math.radians(22.5 * (j + 1))
        for i, (e, f) in enumerate(zip(lift, lift[1:])):
            p = [at(e, a), at(e, b), at(f, b), at(f, a)]
            gone = g.dice.random() < 0.12
            pane = quads(p, [(0, 1, 2, 3)], "Slate", [(0, 0), (0.1, 0), (0.1, 0.1), (0, 0.1)])
            pane.m[:] = k.BARE
            t = g.dice.uniform(0.75, 1.25)
            pane.c[:] = (0.03, 0.035, 0.04) if gone else (0.20 * t, 0.33 * t, 0.36 * t)
            m.append(pane)
            m += [v.beamlet(p[0], p[3], 0.26, "Iron"), v.beamlet(p[0], p[1], 0.18, "Iron")]
            mid = [(np.array(p[0]) + p[1]) / 2, (np.array(p[3]) + p[2]) / 2]
            m.append(v.beamlet(*mid, 0.10, "Iron"))
    m += [drum(x, z, 2.8, 56, 59.5, "Iron", 3, 8), spike(x, 59.5, z, 3.0, 7.5, "Slate", 8)]
    m.append(box(x - 6, x - 1, 0, 30, z + 10, -78))  # 본당으로 잇는 회랑
    m += [slates((x - 1, 30, -78), (x - 1, 30, z + 13), (x - 3.5, 34, z + 13), (x - 3.5, 34, -78), 0.05), slates((x - 6, 30, z + 13), (x - 6, 30, -78), (x - 3.5, 34, -78), (x - 3.5, 34, z + 13), 0.05)]
    return m


def oldkeep():
    """4층 그렝이의 옛 성. 본당보다 오래되어 나직하고 두껍다. 한 모퉁이가 무너졌고 마당에 나무가 자랐다."""
    x, z, m = 204.0, -50.0, []
    walls = [((-22, 24), (22, 24)), ((22, 24), (22, -24)), ((22, -24), (-22, -24)), ((-22, -24), (-22, 24))]
    for n, ((a, b), (c, d)) in enumerate(walls):
        high = (26, 23, 27, 25)[n]
        x0, x1, z0, z1 = x + min(a, c) - 2, x + max(a, c) + 2, z + min(b, d) - 2, z + max(b, d) + 2
        m.append(box(x0, x1, 0, high, z0, z1, "Rubble", 4.0, 0.95))
        for s in (-1, 1):
            off = 1.7 * s
            e = (0, off) if b == d else (off, 0)
            m += crenels(x + a + e[0], z + b + e[1], x + c + e[0], z + d + e[1], high, 3.0, 0.32, 1.8)
    for n, (a, b, high, r) in enumerate(((-22, 24, 36, 7.0), (22, 24, 20, 7.5), (22, -24, 39, 7.0), (-22, -24, 34, 7.5))):
        m.append(drum(x + a, z + b, r, 0, high, "Rubble", 4.0, 14, gap=()))
        if n == 1:  # 무너진 모퉁이
            m += [drum(x + a, z + b, r - 2, high - 9, high + 2, "Rubble", 4.0, 14, True, tone=0.5, gap=(0, 1, 2, 11, 12, 13)), drum(x + a, z + b, r, high, high + 5, "Rubble", 4.0, 14, gap=(0, 1, 2, 3, 10, 11, 12, 13)), rim(x + a, z + b, 0.1, r, high, "Rubble", 14, span=(0, 14), y1=high - 2.5, tone=0.6)]
            m += [v.chunk(s := g.dice.uniform(1.2, 3.2), s * 0.7, s * 0.9, "Rubble").spin(g.dice.uniform(0, 360)).move(x + a + g.dice.uniform(2, 13), s * 0.2, z + b + g.dice.uniform(-4, 13)) for _ in range(26)]
        else:
            m += [drum(x + a, z + b, r + 0.9, high, high + 2.2, "Rubble", 4.0, 14), drum(x + a, z + b, r + 1.3, high + 2.2, high + 13, "Slate", 1.7, 14, r1=0.1, tone=0.85)]
        m += [v.block(0.5, 2.6, 0.3, "Dark").tint(0.12).move(0, h, r * 0.985).spin(t).move(x + a, 0, z + b) for h in (9, 17, 26) if h < high - 3 for t in (20, 110, 200, 290)]
    # 큰집
    m.append(box(x - 14, x + 2, 0, 24, z - 17, z + 3, "Rubble", 4.0))
    m += [slates((x - 15, 24, z + 4), (x + 3, 24, z + 4), (x + 3, 35, z - 7), (x - 15, 35, z - 7), 0.20), slates((x + 3, 24, z - 18), (x - 15, 24, z - 18), (x - 15, 35, z - 7), (x + 3, 35, z - 7), 0.10)]
    for s in (1, -1):
        p = [(x - 6 + s * 8, 24, z - 17), (x - 6 + s * 8, 24, z + 3), (x - 6 + s * 8, 34.6, z - 7)]
        m.append(quads(p, [(1, 0, 2) if s > 0 else (0, 1, 2)], "Rubble", [(q[2] / 4, -q[1] / 4) for q in p]))
    m += [window(1.2, 10, 20).move(x + e, 0, z + 3) for e in (-11, -6, -1)]
    return m


def catcher():
    """1층 너새의 둥근 탑과, 그 둘레를 한 바퀴 감는 기와지붕 회랑. 꼭대기에는 사람을 받던 그물이 걸렸다."""
    x, z, m = 80.0, -176.0, []
    m += [drum(x, z, 11.5, 0, 56, sides=18), drum(x, z, 12.6, 53, 56.8, sides=18, tone=1.1), rim(x, z, 0.1, 12.6, 56.8, "Oak", 18, 3, span=(0, 18), tone=0.8)]
    for j in range(18):
        a = math.radians(20 * j + 10)
        m += [window(1.1, 42 if j % 2 else 26, 51 if j % 2 else 34).spin(20 * j + 100).move(x + 11.32 * math.cos(a), 0, z - 11.32 * math.sin(a))]
        m += [box(-0.5, 0.5, 56.8, 58.6 + (j % 3) * 0.5, -0.7, 0.7).spin(20 * j).move(x + 12 * math.cos(a), 0, z - 12 * math.sin(a))]
        m.append(v.beam((x + 12 * math.cos(a), 57, z - 12 * math.sin(a)), (x + 15.5 * math.cos(a), 60.5, z - 15.5 * math.sin(a)), 0.3, 0.3, "Oak"))
        b = a + math.radians(20)
        for r, y in ((15.5, 60.5), (13.8, 58.7)):
            m.append(v.beamlet((x + r * math.cos(a), y, z - r * math.sin(a)), (x + r * math.cos(b), y - 0.3, z - r * math.sin(b)), 0.07, "Canvas"))
        m.append(v.beamlet((x + 15.5 * math.cos(a), 60.5, z - 15.5 * math.sin(a)), (x + 12 * math.cos(b), 57, z - 12 * math.sin(b)), 0.06, "Canvas"))
    # 회랑은 북탑의 벽에서 나와 홍예다리를 타고 탑을 한 바퀴 감은 뒤 탑의 벽으로 든다. 지붕은 낮아졌다 솟는다.
    way = LAND["gallery"].astype(float)
    far_ = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(way, axis=0), axis=1))])
    bays, part = round(far_[-1] / 9.2), 10
    steps = np.linspace(0, far_[-1], bays * part + 1)
    way = np.stack([np.interp(steps, far_, way[:, k_]) for k_ in (0, 1)], -1)
    ahead = np.gradient(way, axis=0)
    ahead /= np.linalg.norm(ahead, axis=1, keepdims=True)
    out = np.stack([-ahead[:, 1], ahead[:, 0]], -1)
    top = 35 + 5 * np.cos(2 * TAU * steps / far_[-1])
    at = lambda i, r, y: (way[i, 0] + out[i, 0] * r, y, way[i, 1] + out[i, 1] * r)

    def low(i, e):
        """벽의 밑선. 기둥은 땅까지 내려가고 그 사이는 홍예다."""
        u = (i % part + e) / part
        return -1.0 if u < 0.199 or u > 0.801 else top[i + e] - 13.5 + 5.5 * math.sqrt(max(1 - ((u - 0.5) / 0.3) ** 2, 0))

    for i in range(bays * part):
        j, pier = i + 1, i % part in (0, 1, part - 2, part - 1)
        y0, y1 = (-1.0, -1.0) if pier else (low(i, 0) if i % part != 2 else top[i] - 13.5, low(i, 1) if i % part != part - 3 else top[j] - 13.5)
        m += [q.tint(1.35, 1.02, 0.78) for q in (slates(at(j, 5.4, top[j] - 5.2), at(i, 5.4, top[i] - 5.2), at(i, 0, top[i]), at(j, 0, top[j]), 0.08), slates(at(i, -5.4, top[i] - 5.2), at(j, -5.4, top[j] - 5.2), at(j, 0, top[j]), at(i, 0, top[i]), 0.08))]
        m += [face([at(j, 3, y1), at(i, 3, y0), at(i, 3, top[i] - 2.5), at(j, 3, top[j] - 2.5)], "Hewn", 5.0), face([at(i, -3, y0), at(j, -3, y1), at(j, -3, top[j] - 2.5), at(i, -3, top[i] - 2.5)], "Hewn", 5.0)]
        if not pier:
            m.append(face([at(i, 3, y0), at(j, 3, y1), at(j, -3, y1), at(i, -3, y0)], "Hewn", 5.0, 0.7))
        if i % part in (2, part - 2) :
            p = [at(i, 3, -1.0), at(i, -3, -1.0), at(i, -3, top[i] - 13.5), at(i, 3, top[i] - 13.5)]
            m.append(face(p if i % part == part - 2 else [p[1], p[0], p[3], p[2]], "Hewn", 5.0, 0.9))
        if i % part == part // 2:
            turn = math.degrees(math.atan2(out[i, 0], out[i, 1]))
            m += [window(0.75, top[i] - 7.0, top[i] - 3.4).spin(turn + e).move(*at(i, r, 0)) for e, r in ((0, 3), (180, -3))]
            m += [box(-0.9, 0.9, -1, top[i] - 9, 0, 1.3).spin(turn + e).move(*at(i - part // 2, r, 0)) for e, r in ((0, 3), (180, -3))]  # 기둥의 버팀벽
    return m


def northtower():
    """2층의 북탑. 다 지은 탑이라 꼭대기에 속이 비치는 돌 첨탑이 섰다. 비계에서 80m 앞이므로 살과 돌고리와 잎돌까지 짓는다. 가운데는 (0, -96)이다."""
    m, c = [], -96.0

    def prism(a, b, w0, w1, slot="Hewn", tone=1.0):
        """위로 가늘어지는 네모난 돌살."""
        a, b = np.array(a, float), np.array(b, float)
        d = (b - a) / np.linalg.norm(b - a)
        e = np.cross(d, (0.0, 1.0, 0.0) if abs(d[1]) < 0.95 else (1.0, 0.0, 0.0))
        e /= np.linalg.norm(e)
        f = np.cross(d, e)
        ring = [(e * p + f * q) for p, q in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        return join([face([a + ring[(n + 1) % 4] * w0, a + ring[n] * w0, b + ring[n] * w1, b + ring[(n + 1) % 4] * w1], slot, 4.0, tone, 3.0) for n in range(4)])

    def crocketed(x, y, z, w, h):
        """잎돌이 돋은 뾰족탑."""
        out = [spike(x, y, z, w, h, tone=1.0), v.block(w * 0.9, w * 0.35, w * 0.9, "Hewn").move(x, y + h * 0.97, z)]
        for t in np.arange(0.12, 0.9, 1.5 / h):
            out += [v.block(0.34, 0.30, 0.34, "Hewn").spin(45).move(x + s * w * (1 - t), y + h * t, z + q * w * (1 - t)) for s in (-1, 1) for q in (-1, 1)]
        return out

    for y0, y1, w in ((0, 30, 17.4), (30, 58, 17.0), (58, 82, 16.6), (82, 102, 15.6)):
        m += [box(-w, w, y0, y1, c - w, c + w), box(-w - 0.7, w + 0.7, y1 - 1.3, y1 + 0.1, c - w - 0.7, c + w + 0.7, tone=1.1)]
        for turn in range(4):
            side = []
            for s in (-1, 1):
                if y0 != 58:
                    side.append(window(3.3, y0 + 4, y1 - 4).move(s * 6.0, 0, w))
                    side += [prism((s * 6.0 - 4.4, y1 - 9.5, w + 0.3), (s * 6.0, y1 - 0.5, w + 0.3), 0.32, 0.32), prism((s * 6.0 + 4.4, y1 - 9.5, w + 0.3), (s * 6.0, y1 - 0.5, w + 0.3), 0.32, 0.32)]  # 창 위의 박공
                else:
                    side.append(window(1.6, y0 + 4, y1 - 4).move(s * 10.0, 0, w))
                out_ = 4.4 - y0 / 34
                side += [box(s * (w - 2.3) - 2.0, s * (w - 2.3) + 2.0, y0, y1 - 5, w, w + out_), box(s * (w - 2.3) - 2.0, s * (w - 2.3) + 2.0, y1 - 5, y1 - 4.5, w - 0.2, w + out_ + 0.3, tone=1.1)]
                side += crocketed(s * (w - 2.3), y1 - 4.5, w + out_ * 0.55, 1.25, 9.0)
            side += crenels(-w, w + 0.4, w, w + 0.4, y1 + 0.1, 1.6, 0.10, 1.0)
            m.append(join(side).spin(90 * turn).move(0, 0, c))
    # 여덟모의 종루. 비늘창 뒤에 종이 걸렸다.
    r = 12.4
    for j in range(8):
        half = r * math.tan(math.pi / 8)
        one = [face([(-half, 102, r), (half, 102, r), (half, 126, r), (-half, 126, r)], "Hewn", 6.0), window(3.1, 105, 123).move(0, 0, r)]
        one += [v.block(6.0, 0.14, 0.9, "Dark").tint(0.75).spin(28, "x").move(0, y, r + 0.45) for y in np.arange(106.2, 117.5, 1.5)]
        one += [prism((s * 4.6, 119, r + 0.7), (0, 130.5, r + 0.7), 0.36, 0.30) for s in (-1, 1)] + [v.block(0.9, 1.5, 0.5, "Hewn").move(0, 131, r + 0.7)]
        one += [box(-half - 0.9, -half + 0.9, 102, 127, r - 0.9, r + 1.1)] + crocketed(-half, 127, r + 0.1, 0.95, 8.0)
        m.append(join(one).spin(45 * j).move(0, 0, c))
    m.append(box(-10.5, 10.5, 125.4, 126.2, c - 10.5, c + 10.5, tone=0.8))
    for a, b in ((1, 1), (1, -1), (-1, 1), (-1, -1)):
        x, z = a * 13.6, c + b * 13.6
        m += [box(x - 1.9, x + 1.9, 102, 117, z - 1.9, z + 1.9)] + crocketed(x, 117, z, 2.0, 15.0)
        m += [window(0.9, 104, 114).spin(q).move(x + 1.9 * math.sin(math.radians(q)), 0, z + 1.9 * math.cos(math.radians(q))) for q in (0, 90, 180, 270)]
    # 속이 비치는 첨탑: 여덟 갈비, 단마다의 두 띠, 칸마다의 돌고리와 세로살.
    foot, peak, wide = 126.0, 198.0, 11.6
    at = lambda j, t, k_=1.0: np.array((wide * (1 - t) * k_ * math.cos(TAU * (j + 0.5) / 8), foot + (peak - foot) * t, c + wide * (1 - t) * k_ * math.sin(TAU * (j + 0.5) / 8)))
    tiers = [0.0, 0.15, 0.28, 0.40, 0.51, 0.61, 0.70, 0.78]
    for j in range(8):
        for t0, t1 in zip([*tiers, 0.87], [*tiers[1:], 0.87, 0.99]):
            m.append(prism(at(j, t0), at(j, t1), 0.62 - 0.36 * t0, 0.62 - 0.36 * t1))
        for t in np.arange(0.03, 0.94, 0.030):
            m.append(v.block(0.55 - 0.2 * t, 0.42, 0.75 - 0.3 * t, "Hewn").spin(-45 * (j + 0.5) + 90).move(*at(j, t, 1.0 + 0.055 / (1.02 - t))))
        for t0, t1 in zip(tiers, tiers[1:]):
            gap = (t1 - t0) * 0.10
            m += [prism(at(j, t), at(j + 1, t), 0.30, 0.30) for t in (t0 + gap * 0.3, t1 - gap)]
            a, b, d, e = at(j, t0 + gap * 0.3), at(j + 1, t0 + gap * 0.3), at(j + 1, t1 - gap), at(j, t1 - gap)
            on = lambda u, q: (a * (1 - u) + b * u) * (1 - q) + (e * (1 - u) + d * u) * q
            high, span = np.linalg.norm(on(0.5, 1) - on(0.5, 0)), np.linalg.norm(on(1, 0.68) - on(0, 0.68))
            ring = lambda q, size: on(0.5 + size * math.cos(q) / span, 0.68 + size * math.sin(q) / high)
            size = min(span * 0.40, high * 0.27)
            m += [prism(ring(q, size), ring(q + TAU / 12, size), 0.17, 0.17) for q in np.arange(12) * TAU / 12]
            m += [prism(ring(q + 0.78, size * 0.98), ring(q + 0.78, size * 0.45), 0.13, 0.10) for q in np.arange(4) * TAU / 4]  # 네 잎
            m += [prism(on(u, 0), on(u, 0.68 - size / high * (0.97 if u == 0.5 else 0.62)), 0.15, 0.15) for u in (0.27, 0.5, 0.73)]
            m += [prism(on(u, 0.95), on(u * 0.4 + 0.3, 0.68 + size / high * 0.8), 0.12, 0.12) for u in (0.12, 0.88)]
    m += [v.block(2.2, 0.9, 2.2, "Hewn").move(0, peak - 0.8, c), v.block(1.0, 4.6, 1.0, "Hewn").move(0, peak + 1.6, c)]
    m += [v.block(1.1, 0.8, 1.1, "Hewn").spin(45).move(1.3 * math.cos(q), peak + 2.2, c + 1.3 * math.sin(q)) for q in np.arange(4) * TAU / 4] + [spike(0, peak + 3.9, c, 0.6, 1.8)]
    return m


def wellhead():
    """우물 마당의 지붕. 두 탑 사이의 둥근 우물이고, 이제 덮개가 다 열려 바닥까지 볕이 든다."""
    x, z = 0.0, -48.0
    m = [drum(x, z, 20, 0, 50, sides=24), drum(x, z, 20.8, 46, 50.6, sides=24, tone=1.1), rim(x, z, 17.4, 20.8, 50.6, "Hewn", 24, span=(0, 24), tone=1.1)]
    m += [drum(x, z, 17.4, 2, 50.6, "Hewn", 6.0, 24, True, tone=0.45), rim(x, z, 0.1, 17.4, 6, "Hewn", 24, span=(0, 24), tone=0.35)]
    for j in range(4):  # 바닥까지 감겨 내려가는 계단의 고리
        m.append(rim(x, z, 13.6, 17.2, 42 - 9 * j, "Oak", 24, 3, span=(2 + 5 * j, 16 + 5 * j), y1=42 - 9 * j, tone=0.6))
    return m


def shaft():
    """우리가 선 남탑의 밑동. 네모난 몸에 5층의 바깥 널길이 감겼고 남동쪽 귀에 곁탑이 붙었다. 여덟모는 115에서 시작한다."""
    m, h = [], 15.5
    for y0, y1, w in ((0, 40, h + 1.2), (40, 80, h + 0.5), (80, 113, h)):
        m += [box(-w, w, y0, y1, -w, w), box(-w - 0.6, w + 0.6, y1 - 1.6, y1, -w - 0.6, w + 0.6, tone=1.12)]
        for q in range(4):
            m += [window(2.1, y0 + 6, y1 - 7).move(s * 6.4, 0, w).spin(90 * q) for s in (-1, 1)]
            m += [box(s * (w - 2.4) - 1.8, s * (w - 2.4) + 1.8, y0, y1 - 4, w, w + 2.6 - y0 / 50, tone=1.04).spin(90 * q) for s in (-1, 1)]
    m.append(box(-h, h, 113, 114.6, -h, h, "Hewn", 6, 0.9))
    for a, b in ((1, 1), (1, -1), (-1, 1), (-1, -1)):  # 귀의 작은 뾰족탑
        m += [box(a * 13.4 - 1.6, a * 13.4 + 1.6, 113, 120, b * 13.4 - 1.6, b * 13.4 + 1.6), spike(a * 13.4, 120, b * 13.4, 1.9, 7.0)]
    # 5층의 널길: 네 낯을 감아 내려간다.
    corner = [(19.5, 19.5), (19.5, -19.5), (-19.5, -19.5), (-19.5, 19.5)]
    for n in range(9):
        (a, b), (c, d) = corner[n % 4], corner[(n + 1) % 4]
        y0, y1 = 108 - 6.5 * n, 108 - 6.5 * (n + 1)
        way = np.array((c - a, d - b)) / 39
        for s in np.arange(0, 39, 1.3):
            p, y = np.array((a, b)) + way * (s + 0.65), y0 + (y1 - y0) * s / 39
            m.append(v.block(1.2, 0.16, 3.4, "Dark" if g.dice.random() < 0.3 else "Oak").tint(g.dice.uniform(0.7, 1.05)).turn(lay(way), (p[0], y, p[1])))
        out = np.array((way[1], -way[0])) * (1 if (way[1] * a - way[0] * b) > 0 else -1)
        for s in np.arange(1, 39, 5.4):
            p, y = np.array((a, b)) + way * s, y0 + (y1 - y0) * s / 39
            e, f = p + out * 1.6, p - out * 3.4
            m += [v.beam((f[0], y - 4.2, f[1]), (e[0], y - 0.3, e[1]), 0.3, 0.3, "Oak"), v.beam((e[0], y - 0.3, e[1]), (e[0], y + 1.1, e[1]), 0.18, 0.18, "Oak", (1, 0, 0))]
        e0, e1 = np.array((a, b)) + out * 1.6, np.array((c, d)) + out * 1.6
        m.append(v.beamlet((e0[0], y0 + 1.0, e0[1]), (e1[0], y1 + 1.0, e1[1]), 0.06, "Canvas"))
    m += [drum(24, 24, 7.5, 0, 74, sides=12), drum(24, 24, 9.0, 74, 88, "Slate", 1.7, 12, r1=0.1, tone=0.8)]
    m += [window(1.0, y, y + 7).spin(a).move(24 + 7.28 * math.sin(math.radians(a)), 0, 24 + 7.28 * math.cos(math.radians(a))) for y in (30, 58) for a in (15, 105, 195, 285)]
    return m


def dial():
    """2층의 큰 시계판. 북탑의 남쪽 낯에 걸렸다. 바늘은 멎어 있다."""
    y, z, m = 70.0, -96 + 16.4, []
    ring = lambda r0, r1, slot, tone, off: join([quads([(r * math.cos(a), y + r * math.sin(a), z + off) for r, a in ((r0, t), (r1, t), (r1, t + TAU / 32), (r0, t + TAU / 32))], [(0, 1, 2, 3)], slot, [(0, 0), (0.2, 0), (0.2, 0.2), (0, 0.2)]) for t in np.arange(32) * TAU / 32]).tint(tone)
    m += [ring(0.01, 5.4, "Plaster", 0.9, 0.30), ring(5.3, 6.1, "Brass", 1.0, 0.45), ring(3.6, 3.8, "Brass", 0.9, 0.36)]
    m += [v.block(0.34, 1.1, 0.1, "Iron").move(0, 4.5, 0).spin(30 * n, "z").move(0, y, z + 0.40) for n in range(12)]
    m += [v.block(0.45, 4.3, 0.12, "Iron").move(0, 1.7, 0).spin(-50, "z").move(0, y, z + 0.5), v.block(0.55, 3.0, 0.12, "Iron").move(0, 1.1, 0).spin(65, "z").move(0, y, z + 0.55)]
    return m


def bridge():
    """마을에서 성으로 드는 돌다리. 홍예 셋이 내를 건넌다."""
    a, b, m = np.array((-62.0, -24.5)), np.array((-106.0, -5.5)), []
    way, long = (b - a) / np.linalg.norm(b - a), np.linalg.norm(b - a)
    x = np.linspace(0, long, 37)
    top = -2.2 + 2.0 * np.sin(math.pi * x / long)
    low = np.where(np.abs((x + 1) % (long / 3) - long / 6) < 5.6, -8.2 + 4.6 * np.sqrt(np.clip(1 - ((x + 1) % (long / 3) - long / 6) ** 2 / 31.4, 0, 1)), -9.5)
    for s in (1, -1):
        p = [(q, y, s * 2.6) for q, y in zip([*x, *x[::-1]], [*low, *(top + 0.9)[::-1]])]
        f = [(i, i + 1, 72 - i, 73 - i) for i in range(36)]
        m.append(quads(p, f if s > 0 else [q[::-1] for q in f], "Rubble", [(q[0] / 4, -q[1] / 4) for q in p]))
    p = [(q, y, e) for e in (2.6, -2.6) for q, y in zip(x, top)]
    m.append(quads(p, [(i, i + 1, i + 38, i + 37) for i in range(36)], "Rubble", [(q[0] / 4, q[2] / 4) for q in p]).tint(1.1))
    return [join(m).turn(lay(way), (a[0], 0, a[1]))]


def old(parts, seed):
    """돌은 누렇게 바랬고, 물길 밑은 검고, 북쪽과 발치에는 이끼가 올랐다."""
    m = join(parts)
    own, glass = m.c.copy(), m.m == k.BARE
    p, up = m.p, m.n[..., 1]
    stone = np.isin(m.m, [v.SLOTS.index(s) for s in ("Hewn", "Rubble", "Mossy")])
    slate = m.m == v.SLOTS.index("Slate")
    wide, fine = g.solid_noise(p, 0.045, seed), g.solid_noise(p * (1, 0.16, 1), 0.33, seed + 1)
    g.blend(m, stone[:, None] * 1.0, WARM)
    g.blend(m, stone[:, None] * ease(-0.1, 0.7, wide), (0.78, 0.76, 0.72))
    g.blend(m, stone[:, None] * ease(0.05, 0.6, fine) * (1 - ease(0.3, 0.7, np.abs(up))) * 0.8, (0.52, 0.50, 0.44))
    g.blend(m, stone[:, None] * ease(0.2, 0.7, -fine) * 0.5, (1.22, 1.18, 1.08))
    green = ease(0.0, 0.6, g.solid_noise(p, 0.10, seed + 2) + 0.35 * ease(0.2, -0.6, m.n[..., 2]) + 0.3 * ease(0.4, 0.9, up) - 0.2)
    g.blend(m, (stone[:, None] * 0.55 + slate[:, None] * 0.55) * green, (0.68, 0.72, 0.48))
    g.blend(m, (1 - ease(0, 16, p[..., 1])) * stone[:, None] * 0.5, (0.62, 0.66, 0.46))
    m.c = np.clip(m.c, 0, 1)
    m.c[glass] = own[glass]
    return m


MODELS = {
    **{f"SumNear{n}": (lambda n=n: near(n)) for n in range(4)}, **{f"SumFar{n}": (lambda n=n: far(n)) for n in range(8)},
    "SumWoods": woods, "SumChurch": lambda: old(nave() + wellhead() + dial(), 12100), "SumHalls": lambda: old(glasshall() + oldkeep() + catcher() + bridge() + northtower(), 12200), "SumShaft": lambda: old(shaft(), 12300),
}


if __name__ == "__main__":
    tail = sys.argv[sys.argv.index("--") + 1:]
    sheets = {}
    flat = np.zeros((1024, 1024, 3), "f4") + (0.5, 0.5, 0.95)  # 굴곡은 이미 구웠다. 고른 법선과 거칠기뿐이다
    for slot, name in zip(LANDS, [f"near{n}" for n in range(4)] + [f"far{n}" for n in range(8)]):
        sheets[slot] = (v.encode(LAND[name]), flat)
    sheets["Twigs"] = (twigs(), flat)
    inner = v.write
    v.write = lambda path, meshes, _: inner(path, meshes, sheets)
    k.build(tail[0], MODELS, *tail[1:2], own=False)
