"""새 3층 반짝의 유리홀에서 모든 방이 함께 쓰는 것. 납틀 창과 유리막, 빛추, 거울, 창살, 벽과 널길, 장미창.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/glass.py -- game/assets/scans/glass.glb [이름,이름]

- 방마다의 것은 `gla_<방>.py`가 짓는다. 거기서는 `glass.build(..., own=False)`를 불러 그림 없이 재질의 이름만 적고, 그림은 이 GLB의 것을 함께 쓴다.
- 각은 `sim::glass`처럼 동쪽이 0도이고 북쪽으로 잰다. 둥근 벽에 붙는 것은 0도에 놓인 채로 지어 게임이 `turn(각)`으로 돌린다.
- 나머지는 x가 너비, z가 보이는 쪽(빛이 오는 쪽)이고 밑의 가운데가 원점이다. 유리만 담은 것(`…Glass`)은 그림 없이 정점의 빛깔만 갖고, 게임이 `LEADED`로 그린다.
- 치수는 `sim/src/glass/*.rs`에서 바뀌면 여기의 것도 고친다.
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
from village import beam, block, ease, join, quads  # noqa: E402

v.SLOTS[:] = ["Hewn", "Mossy", "Rubble", "Oak", "Dark", "Iron", "Slate", "Brass", "Plaster", "Canvas", "Bark"]
v.GRAIN |= {"Brass": v.GRAIN["Iron"], "Slate": (1.6, 1.6), "Plaster": (2.6, 2.6), "Canvas": (1.0, 1.0)}
BARE = len(v.SLOTS)  # 그림이 없는 칸(`Earth`). 유리가 쓴다

BAY, FACE, TALL = 15.0, 16.4, 12.0  # 벽 한 칸의 각과 안쪽 반지름과 높이. 바닥에서 1 내려가 있다
WINDOW = (0.80, 3.3, 2.5)  # 창의 반폭, 홍예가 시작하는 높이, 창턱의 높이
LEAF = (4.4, 5.0)  # 유리막의 폭과 높이
GRILLE = (1.60, 7.0)  # 격자 한 칸
GRATE = (4.4, 5.0)
LEAD = (0.62, 0.66, 0.70)  # 무쇠 그림에 곱하는 납의 빛깔
OLD = np.array([(0x5f, 0x8f, 0x8a), (0x6c, 0x9a, 0x90), (0x8f, 0xa8, 0x9a), (0x7d, 0x9b, 0x92), (0x55, 0x7c, 0x80)]) / 255
AMBER = np.array((0xa8, 0x8a, 0x52)) / 255


def finish(m, seed, size=0.8, rays=12, moss=0.05, soot=0.4):
    """그늘과 물때와 그을음."""
    return b.sooty(g.aged(v.refine(join(m), size), seed, moss=moss, far=0.7, rays=rays, dark=0.3, streak=0.4), seed + 1, strength=soot)


# --- 납틀 유리 -------------------------------------------------------------------

def trimmed(poly, outline):
    """볼록한 조각을 볼록한 테 `outline`(시계 반대로) 안으로 자른다."""
    for a, c in zip(outline, np.roll(outline, -1, 0)):
        if len(poly) < 3:
            return poly
        side = np.cross(c - a, poly - a)
        out = []
        for k in range(len(poly)):
            p, q, s, t = poly[k - 1], poly[k], side[k - 1], side[k]
            if (s >= 0) != (t >= 0):
                out.append(p + (q - p) * s / (s - t))
            if t >= 0:
                out.append(q)
        poly = np.array(out)
    return poly


def quarries(outline, wide, tall, lean=True):
    """비스듬한(`lean`) 마름모나 벽돌처럼 어긋난 네모. 오래 처져 줄이 조금씩 휘었다."""
    lo, hi = outline.min(0) - (wide, tall), outline.max(0) + (wide, tall)
    sag = lambda x, y: np.array((x + 0.05 * wide * math.sin(y * 2.1 + x), y + 0.09 * tall * math.sin(x * 2.7 + y * 1.3)))
    out = []
    for j in range(int((hi[1] - lo[1]) / tall * (2 if lean else 1)) + 1):
        for i in range(int((hi[0] - lo[0]) / wide) + 1):
            x, y = lo[0] + (i + 0.5 * (j % 2)) * wide, lo[1] + j * tall * (0.5 if lean else 1)
            corner = ((0, -0.5), (0.5, 0), (0, 0.5), (-0.5, 0)) if lean else ((-0.5, -0.5), (0, -0.5), (0.5, -0.5), (0.5, 0.5), (0, 0.5), (-0.5, 0.5))
            out.append(np.array([sag(x + a * wide, y + c * tall) for a, c in corner]))
    return out


def patchwork(outline, size):
    """다른 창에서 모아 짜 맞춘 조각. 크기가 고르지 않다."""
    lo, hi = outline.min(0), outline.max(0)
    seeds, tries = [], 0
    while tries < 4000:
        p, tries = g.dice.uniform(lo, hi), tries + 1
        if all(np.linalg.norm((p - q) * (1, 0.75)) > size * g.dice.uniform(0.7, 1.25) for q in seeds):
            seeds.append(p)
    out = []
    for p in seeds:
        cell = np.array([lo, (hi[0], lo[1]), hi, (lo[0], hi[1])]) + np.array([(-1, -1), (1, -1), (1, 1), (-1, 1)]) * 0.1
        for q in seeds:
            if q is not p and np.linalg.norm(q - p) < size * 4 and len(cell) > 2:
                middle, way = (p + q) / 2, q - p
                over = np.array((-way[1], way[0]))
                far = middle - over * 40 / np.linalg.norm(way)
                cell = trimmed(cell, np.array([far, far + over * 80 / np.linalg.norm(way), middle - way * 80 / np.linalg.norm(way)]))
        if len(cell) > 2:
            out.append(cell)
    return out


def arched(half, spring, n=14):
    """반원 홍예의 테."""
    q = np.linspace(0, math.pi, n)
    return np.concatenate([[(-half, 0), (half, 0)], np.stack([half * np.cos(q), spring + half * np.sin(q)], 1)])


def tone():
    """조각의 빛깔. 드물게 호박색이고, 두꺼운 것은 어둡다."""
    c = AMBER if g.dice.random() < 0.05 else OLD[g.dice.integers(len(OLD))]
    return c * g.dice.uniform(0.55, 1.05)


def stained(k):
    """장미창의 `k`번째 조각의 빛깔. `rose()`가 꽃잎마다 열여덟 조각을 가운데부터 늘어놓는 차례를 따른다. 해에 바랬어도 옛 채색 유리다."""
    petal, n = divmod(k, 18)
    blue, wine, green, gold = (np.array(c) / 255 for c in ((0x2c, 0x55, 0x9c), (0x96, 0x30, 0x3c), (0x3f, 0x82, 0x5c), (0xc6, 0x92, 0x3c)))
    if n == 0:
        c = gold
    elif n < 9:
        c = (blue, wine)[petal % 2] if n < 7 else gold
    elif n < 15:
        c = (green, blue)[petal % 2] if n % 2 else OLD[2]
    else:
        c = wine if n == 15 else blue if n == 16 else OLD[1]
    return (c * 0.85 + OLD[k % len(OLD)] * 0.15) * g.dice.uniform(0.70, 1.15)


def glazed(pieces, seed, high, paint=lambda k: tone()):
    """조각마다 빛깔과 기울기가 다른 유리. 납 곁과 창의 아래쪽에 때가 앉았다. 앞뒤가 다 있다."""
    p, n, c = [], [], []
    for order, poly in enumerate(pieces):
        color, middle = paint(order), poly.mean(0)
        lean = g.dice.normal(0, 0.05, 2)
        inner = middle + (poly - middle) * 0.78
        low = lambda q, dim: color * dim * (0.45 + 0.55 * float(ease(0.0, 0.30 * high, q[1] + 0.35 * high * 0.3 * math.sin(q[0] * 5 + seed))))
        a, d = np.array((lean[0], lean[1], 1.0)), g.dice.uniform(-0.004, 0.004)
        put = lambda q: (*q, d)
        for k in range(len(poly)):
            i, j = k, (k + 1) % len(poly)
            for tri, dims in (((middle, inner[i], inner[j]), (1.0, 0.92, 0.92)), ((inner[i], poly[i], poly[j]), (0.92, 0.42, 0.42)), ((inner[i], poly[j], inner[j]), (0.92, 0.42, 0.92))):
                p.append([put(q) for q in tri])
                n.append([a] * 3)
                c.append([low(q, k_) for q, k_ in zip(tri, dims)])
    p, n, c = np.array(p, float), np.array(n, float), np.clip(np.array(c, float), 0, 1)
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    m = v.Mesh(p, n, np.zeros((len(p), 3, 2)), BARE, c)
    back = v.Mesh(p[:, ::-1] - (0, 0, 0.006), -n[:, ::-1], m.u, m.m, c[:, ::-1])
    return join([m, back])


def leaded(pieces, wide=0.026):
    """조각과 조각 사이의 납줄. 이웃이 함께 쓰는 모서리에는 하나만 둔다."""
    out, seen = [], set()
    for poly in pieces:
        for a, c in zip(poly, np.roll(poly, -1, 0)):
            key = tuple(sorted((tuple(np.round(a, 2)), tuple(np.round(c, 2)))))
            if key in seen or np.linalg.norm(c - a) < 0.02:
                continue
            seen.add(key)
            way = (c - a) / np.linalg.norm(c - a)
            side = np.array((-way[1], way[0])) * wide / 2
            a, c = a - way * 0.006, c + way * 0.006
            z = 0.013
            ring = [(*(a - side), 0), (*a, z), (*(a + side), 0), (*a, -z), (*(c - side), 0), (*c, z), (*(c + side), 0), (*c, -z)]
            out.append(quads(ring, [(k, k + 4, (k + 1) % 4 + 4, (k + 1) % 4) for k in range(4)], "Iron", np.array(ring)[:, :2] / 0.45))
            m = out[-1]
            m.n = np.where((np.einsum("tij,tj->ti", m.p - np.array((*(a + c) / 2, 0)), m.n[:, 0]) > 0)[..., None], m.n, -m.n)
            flip = np.einsum("ti,ti->t", np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0]), m.n[:, 0]) < 0
            m.p[flip], m.u[flip] = m.p[flip][:, ::-1], m.u[flip][:, ::-1]
    return join(out).tint(*LEAD)


def lost(pieces, share, seed):
    """빈 조각을 고른다. 돌에 맞은 데처럼 서너 군데에 몰려 있다."""
    middle = np.array([p.mean(0) for p in pieces])
    hits = middle[g.dice.choice(len(middle), 4, replace=False)]
    luck = np.min(np.linalg.norm(middle[:, None] - hits[None], axis=2), axis=1) + g.dice.uniform(0, 0.55, len(middle))
    gone = luck < np.quantile(luck, share)
    return [p for p, k in zip(pieces, gone) if not k], [p for p, k in zip(pieces, gone) if k], hits


def patched(hits, half, high):
    """빈 데를 막은 널과 기름 먹인 천. 밖에서 못질했다."""
    m = []
    for n, (x, y) in enumerate(hits[:3]):
        y = float(np.clip(y, 0.5, high - 0.7))
        if n == 1:
            s, t = np.meshgrid(np.linspace(-0.42, 0.42, 7), np.linspace(-0.5, 0.45, 7), indexing="ij")
            p = np.stack([np.clip(x, -half + 0.45, half - 0.45) + s, y + t - 0.10 * (1 - (s / 0.42) ** 2) * (t > 0.2), -0.05 - 0.05 * np.sin(s * 5 + t * 3) ** 2], -1)
            m += well.cloth(p, np.stack([s, t], -1), (0.62, 0.55, 0.42), 700 + n)
        else:
            for k in range(2):
                m.append(beam((-half - 0.04, y + 0.27 * k + g.dice.normal(0, 0.03), -0.055), (half + 0.04, y + 0.27 * k + g.dice.normal(0, 0.05), -0.055), 0.035, 0.24, "Dark" if k else "Oak", detail=0).tint(g.dice.uniform(0.6, 0.9)))
    return m


PANES = {}


def window(kind):
    """납틀 창 한 짝과 그 유리. 원점이 창턱의 가운데다. 조각 셋에 하나가 비었다."""
    if kind not in PANES:
        half, spring = WINDOW[:2]
        outline = arched(half, spring)
        pieces = [quarries(outline, 0.30, 0.42), quarries(outline, 0.33, 0.27, False), patchwork(outline, 0.30)][kind]
        pieces = [p for p in (trimmed(p, outline) for p in pieces) if len(p) > 2 and abs(np.cross(p, np.roll(p, -1, 0)).sum()) > 0.004]
        kept_, gone, hits = lost(pieces, 0.30, kind)
        m = [leaded(pieces)]
        m += [g.rod((-half, y, 0.03), (half, y, 0.03), 0.013) for y in np.arange(0.62, spring + 0.5, 0.66)]  # 창을 가로지른 쇠살
        m.append(v.sweep(np.concatenate([outline, outline[:1]])[1:], 0.045, 0.05, "Iron").move(0, 0, -0.025))
        m += patched(hits, half, spring)
        # 빈 데의 귀퉁이에 남은 이 빠진 조각
        shards = [np.array([p[k - 1], p[k], p[k] + (p.mean(0) - p[k]) * 0.6]) for p in gone for k in range(len(p)) if g.dice.random() < 0.16]
        shards = [s if np.cross(s[1] - s[0], s[2] - s[0]) > 0 else s[::-1] for s in shards]
        PANES[kind] = finish(m, 2100 + kind, 0.5, 8, soot=0.2), glazed(kept_ + shards, kind, spring + half)
    return PANES[kind]


def sash(x0, x1, high, kind):
    """유리막의 한 짝. 창에서 떼어 온 것이라 문살의 무늬가 서로 다르다."""
    w = x1 - x0
    outline = np.array([(x0 + 0.13, 0.16), (x1 - 0.13, 0.16), (x1 - 0.13, high - 0.14), (x0 + 0.13, high - 0.14)])
    pieces = patchwork(outline, 0.36) if kind else quarries(outline, 0.36, 0.52)
    pieces = [p for p in (trimmed(p, outline) for p in pieces) if len(p) > 2 and abs(np.cross(p, np.roll(p, -1, 0)).sum()) > 0.004]
    m = [beam((x, 0, 0), (x, high, 0), 0.15, 0.14, "Oak", (0, 0, 1), 1) for x in (x0 + 0.075, x1 - 0.075)]
    m += [beam((x0, y, 0), (x1, y, 0), 0.13, 0.16, "Oak", detail=1) for y in (0.08, high - 0.07)]
    m.append(beam((x0 + 0.1, high * 0.52, -0.02), (x1 - 0.1, high * 0.52, -0.02), 0.08, 0.10, "Dark", detail=1))
    m += [block(0.24, 0.05, 0.17, "Iron").move(x + s * 0.09, y, 0) for x, s in ((x0 + 0.03, 1), (x1 - 0.03, -1)) for y in (0.10, high - 0.09)]
    return m, pieces, w


def stood():
    """유리막을 세운 헌 참나무 틀. 두 기둥과 머리 들보와, 바닥에 박은 버팀목이다."""
    half, high = LEAF[0] / 2, LEAF[1]
    m = [beam((s * (half - 0.09), -0.3, 0), (s * (half - 0.09), high, 0), 0.22, 0.26, "Oak", (0, 0, 1), 2) for s in (-1, 1)]
    m.append(beam((-half, high - 0.13, 0), (half, high - 0.13, 0), 0.24, 0.26, "Oak", detail=2))
    m += [beam((s * (half - 0.10), 1.25, z * 0.1), (s * (half - 0.10), 0.0, z * 0.85), 0.12, 0.13, "Dark", (1, 0, 0), 1) for s in (-1, 1) for z in (-1, 1)]
    return m


SASH = {}


def leaf(part):
    if not SASH:
        half, high = LEAF[0] / 2 - 0.20, LEAF[1] - 0.27
        a, c = sash(-half, 0.0, high, 1), sash(0.0, half, high, 0)
        lead, thin = leaded(a[1] + c[1], 0.030), []
        thin += [g.rod((-half + 0.1, y, 0.035), (half - 0.1, y, 0.035), 0.012) for y in (0.95, 1.75, 3.3, 4.1)]
        SASH["whole"] = finish(stood() + a[0] + c[0] + [lead] + thin, 2150, 0.6, 10, soot=0.25)
        SASH["glass"] = glazed(a[1] + c[1], 9, high)
        # 깨진 뒤: 틀의 가장자리에 이 빠진 조각과 휜 납만 남는다
        edge = lambda p: min(p[:, 0].min() + half - 0.13, half - 0.13 - p[:, 0].max(), high - 0.14 - p[:, 1].max()) < 0.03
        teeth = []
        for p in a[1] + c[1]:
            if edge(p) and g.dice.random() < 0.8:
                k = int(np.argmax(np.abs(p[:, 0]) + 0.6 * p[:, 1]))
                teeth.append(np.array([p[k - 1], p[k], p[k] + (p.mean(0) - p[k]) * g.dice.uniform(0.7, 1.3)]))
        teeth = [t if np.cross(t[1] - t[0], t[2] - t[0]) > 0 else t[::-1] for t in teeth]
        SASH["teeth"] = glazed(teeth, 10, high)
        SASH["wreck"] = finish(stood() + [leaded(teeth, 0.030)], 2151, 0.6, 10, soot=0.25)
    return SASH[part]


def shards(seed, glass):
    """창 밑에 떨어진 조각 더미. 흩어진 조각과 끊어진 납줄, 부스러진 회다."""
    g.dice = np.random.default_rng(seed)
    bits, lead = [], []
    for _ in range(46):
        r, q = 0.85 * g.dice.random() ** 0.8, g.dice.uniform(0, 2 * math.pi)
        n, size = g.dice.integers(3, 6), g.dice.uniform(0.05, 0.17)
        turn = np.sort(g.dice.uniform(0, 2 * math.pi, n))
        poly = np.stack([np.cos(turn), np.sin(turn)], 1) * size * g.dice.uniform(0.6, 1.1, (n, 1))
        lean = g.dice.normal(0, 0.16, 2)
        put = lambda m: m.spin(-90, "x").spin(math.degrees(lean[0]), "x").spin(math.degrees(lean[1]), "z").move(r * math.cos(q), 0.03 + 0.07 * (1 - r), r * math.sin(q) * 0.7)
        bits.append(put(glazed([poly], seed, 0.1)))
        if g.dice.random() < 0.35:
            lead.append(put(leaded([poly], 0.022)))
    if glass:
        return join(bits)
    lead += [skinned(v.refine(block(*g.dice.uniform(0.05, 0.13, 3)), 0.1), "Rubble").spin(g.dice.uniform(0, 90)).move(g.dice.normal(0, 0.4), 0.03, g.dice.normal(0, 0.3)) for _ in range(9)]
    return finish(lead, seed, 0.5, 8)


# --- 장미창 ----------------------------------------------------------------------

def rose():
    """반지름 1인 장미창의 조각들과 돌살의 금. 방 1의 도안과 방 4의 창이 함께 쓴다. 가운데의 빛추 자리(반지름 0.09)는 비었다."""
    polar = lambda r, q: np.array((r * math.cos(q), r * math.sin(q)))
    step, pieces, ribs = math.pi / 6, [], []
    bow = lambda r0, r1, q0, q1, n: [polar(r1, q) for q in np.linspace(q0, q1, n)] + [polar(r0, q) for q in np.linspace(q1, q0, n)]
    for k in range(12):
        q = k * step + step / 2
        pieces.append(np.array(bow(0.10, 0.215, q - step / 2, q + step / 2, 3)))
        # 꽃잎 하나: 길쭉한 홍예를 다섯 조각으로 나눴다
        lobe = lambda t: 0.035 + 0.118 * math.sin(min(t, 1.0) * math.pi * 0.62) ** 0.8
        along, over = polar(1, q), polar(1, q + math.pi / 2)
        cuts = np.linspace(0, 1, 5)
        for t0, t1 in zip(cuts, cuts[1:]):
            r0, r1 = 0.235 + 0.385 * t0, 0.235 + 0.385 * t1
            for s in ((-1, 0), (0, 1)):
                quad = [along * r0 + over * lobe(t0) * s[0], along * r0 + over * lobe(t0) * s[1], along * r1 + over * lobe(t1) * s[1], along * r1 + over * lobe(t1) * s[0]]
                pieces.append(np.array(quad))
        # 꽃잎 사이의 둥근 눈과 그 둘레
        c = polar(0.775, q + step / 2)
        for n in range(6):
            t = n * math.pi / 3
            pieces.append(np.array([c, c + polar(0.095, t), c + polar(0.095, t + math.pi / 6), c + polar(0.095, t + math.pi / 3)]))
        ribs.append((np.array([c + polar(0.108, t) for t in np.linspace(0, 2 * math.pi, 17)]), 0.022))
        head = [along * 0.655 + over * 0.14, along * 0.70 + over * 0.115, along * 0.745, along * 0.70 - over * 0.115, along * 0.655 - over * 0.14]
        pieces.append(np.array(head[::-1]))
        for s in (-1, 1):
            pieces.append(np.array(bow(0.895, 0.965, q + (s - 1) * step / 4, q + (s + 1) * step / 4, 3)))
        edge = [along * (0.235 + 0.385 * t) + over * (lobe(t) + 0.012) for t in np.linspace(0, 1, 7)] + [along * (0.655 + 0.115 * math.cos(t)) + over * (0.165 * math.sin(t)) for t in np.linspace(math.pi / 2, -math.pi / 2, 7)] + [along * (0.235 + 0.385 * t) - over * (lobe(t) + 0.012) for t in np.linspace(1, 0, 7)]
        ribs.append((np.array(edge), 0.024))
    for r, w in ((0.225, 0.026), (0.88, 0.028), (0.985, 0.045)):
        ribs.append((np.array([polar(r, q) for q in np.linspace(0, 2 * math.pi, 49)]), w))
    pieces = [p if np.cross(p, np.roll(p, -1, 0)).sum() > 0 else p[::-1] for p in pieces]
    return pieces, ribs


def tracery():
    """장미창의 돌살과 둘레의 홍예돌, 납줄. 반지름 1에 깊이는 0.12다."""
    pieces, ribs = rose()
    m = [leaded(pieces, 0.007)]
    for path, w in ribs:
        for a, c in zip(path, path[1:]):
            way = (c - a) / max(np.linalg.norm(c - a), 1e-6)
            t = block(np.linalg.norm(c - a) + w * 0.5, w, w * 2.0, "Oak")
            t.p[..., 1] *= 1 - 0.45 * (t.p[..., 2] > 0)  # 앞이 좁은 살
            m.append(skinned(t, "Hewn", 0.4).tint(g.dice.uniform(0.72, 0.92)).spin(math.degrees(math.atan2(way[1], way[0])), "z").move(*(a + c) / 2, 0))
    for k in range(44):  # 둘레의 홍예돌
        q = 2 * math.pi * (k + 0.5) / 44
        t = stone(1.06 * 2 * math.pi / 44 * 0.985, 0.135, 0.16, 40, 0.008, 0.02, 4)
        m.append(t.spin(math.degrees(q) - 90, "z").move(1.075 * math.cos(q), 1.075 * math.sin(q), -0.01))
    return finish(m, 2200, 0.25, 8, soot=0.2)


# --- 빛추 ------------------------------------------------------------------------

def ring(z0, z1, r0, r1, slot="Iron", sides=28):
    return g.lathe([(z0, r0), (z0, r1), (z1, r1), (z1, r0), (z0, r0)], slot, sides)


def lock():
    """빛추의 몸. 원점이 둥근 유리의 가운데이고 z가 빛이 오는 쪽이다. 바닥은 1.7 밑이다. 판과 걸쇠와 추는 따로 움직인다."""
    m = [beam((s * 0.30, -1.72, -0.20), (s * 0.30, 0.66, -0.20), 0.15, 0.17, "Oak", (0, 0, 1), 1) for s in (-1, 1)]
    m += [beam((-0.52, y, -0.20), (0.62, y, -0.20), 0.14, 0.15, "Oak", detail=1) for y in (-0.60, 0.62)]
    m += [ring(-0.02, 0.10, 0.40, 0.47), ring(0.06, 0.12, 0.385, 0.41), ring(-0.34, -0.02, 0.43, 0.45)]  # 유리를 문 검은 쇠 테와 통
    m += [block(0.10, 0.10, 0.05, "Iron").spin(45, "z").move(0.435 * math.cos(q), 0.435 * math.sin(q), 0.11) for q in np.arange(8) * math.pi / 4]
    m += [block(0.09, 0.05, 0.42, "Iron").move(s * 0.40, 0.36, -0.14).spin(0) for s in (-1, 1)]
    # 추가 달리는 팔과 도르래, 추가 내려오는 두 쇠대
    m += [beam((0.30, 0.62, -0.20), (0.86, 0.62, -0.20), 0.12, 0.13, "Oak", detail=1), beam((0.36, 0.20, -0.20), (0.74, 0.58, -0.20), 0.08, 0.08, "Dark", detail=0)]
    m += [ring(-0.25, -0.15, 0.03, 0.10).move(0.70, 0.76, 0), ring(-0.28, -0.12, 0.0, 0.025).move(0.70, 0.76, 0)]
    m += [block(0.03, 0.26, 0.04, "Iron").move(0.70, 0.72, z) for z in (-0.28, -0.12)]
    m += [g.rod((x, -1.70, -0.20), (x, 0.60, -0.20), 0.014) for x in (0.54, 0.86)]
    return finish(m, 2300, 0.5)


def lens():
    """빛추의 둥근 유리. 도톰한 한 장이고 가운데가 불룩하다."""
    p, n, c = [], [], []
    rings = [(0.0, 0.075), (0.14, 0.070), (0.27, 0.050), (0.36, 0.022), (0.40, 0.0)]
    for (r0, z0), (r1, z1) in zip(rings, rings[1:]):
        for k in range(28):
            q0, q1 = 2 * math.pi * k / 28, 2 * math.pi * (k + 1) / 28
            put = lambda r, q, z: (r * math.cos(q), r * math.sin(q), z)
            for tri in (((r0, q0, z0), (r1, q0, z1), (r1, q1, z1)), ((r0, q0, z0), (r1, q1, z1), (r0, q1, z0))):
                p.append([put(*t) for t in tri])
                n.append([(t[0] * math.cos(t[1]) * 0.9, t[0] * math.sin(t[1]) * 0.9, 1) for t in tri])
                c.append([OLD[2] * (1.0 - 1.5 * max(t[0] - 0.27, 0) / 0.27) for t in tri])
    p, n = np.array(p), np.array(n, float)
    keep = np.linalg.norm(np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0]), axis=1) > 1e-7
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    return v.Mesh(p[keep], n[keep], np.zeros((keep.sum(), 3, 2)), BARE, np.clip(np.array(c)[keep], 0, 1))


def plate():
    """유리 뒤의 은 입힌 판. 빛에 밀려 뒤로 물러난다. 밀대가 걸쇠에 닿는다."""
    m = [g.lathe([(-0.012, 0), (-0.012, 0.36), (0.012, 0.36), (0.012, 0)], "Iron", 28).tint(1.0)]
    m += [ring(-0.02, 0.02, 0.33, 0.37), g.rod((0, 0, -0.01), (0, 0, -0.36), 0.022), block(0.16, 0.05, 0.03, "Iron").move(0.0, 0.0, -0.36)]
    return b.oiled(v.refine(join(m), 0.2), 2310, 0.35)


def latch():
    """추를 문 걸쇠. 원점이 굴대다. 판이 밀면 x쪽 끝이 들린다."""
    m = [block(0.74, 0.07, 0.05, "Iron").move(0.30, 0, 0), block(0.07, 0.20, 0.06, "Iron").move(-0.05, 0.07, 0), block(0.10, 0.13, 0.07, "Iron").move(0.66, -0.05, 0)]
    m.append(ring(-0.05, 0.05, 0.0, 0.05))
    return b.oiled(v.refine(join(m), 0.2), 2320)


def weight():
    """쇠추. 원점이 고리의 꼭대기다. 여러 덩이를 대에 꿰었다."""
    m = [g.rod((0, 0, 0), (0, -0.70, 0), 0.02), v.hoop(0.05, 0.022).move(0, -0.045, 0)]
    for y, r in ((-0.20, 0.10), (-0.33, 0.125), (-0.46, 0.125), (-0.59, 0.135)):
        m.append(b.turned([(y - 0.115, 0), (y - 0.115, r - 0.015), (y - 0.10, r), (y - 0.01, r), (y, r - 0.012), (y, 0)], "Iron", 14))
    return b.oiled(v.refine(join(m), 0.15), 2330)


# --- 거울 ------------------------------------------------------------------------

def stand():
    """거울의 삼발이. 원점이 거울의 가운데이고 바닥은 1.3 밑이다."""
    m = [beam((0.10 * math.cos(q), -0.52, 0.10 * math.sin(q)), (0.52 * math.cos(q), -1.30, 0.52 * math.sin(q)), 0.10, 0.11, "Oak", (0, 1, 0), 1) for q in np.radians((90, 210, 330))]
    m += [b.turned([(-1.02, 0.03), (-1.0, 0.045), (-0.60, 0.045), (-0.56, 0.03)], "Iron", 10), b.turned([(-0.64, 0.0), (-0.64, 0.15), (-0.52, 0.17), (-0.48, 0.10), (-0.48, 0.0)], "Oak", 12)]
    m += [g.rod((0.30 * math.cos(q), -0.90, 0.30 * math.sin(q)), (0, -0.98, 0), 0.014) for q in np.radians((90, 210, 330))]
    return finish(m, 2340, 0.4)


def mirror():
    """거울의 테와 멍에. 원점이 가운데이고 z를 본다. 반지름 0.44다."""
    m = [ring(-0.05, 0.03, 0.42, 0.475, "Iron", 32), ring(0.02, 0.045, 0.405, 0.43, "Iron", 32), g.lathe([(-0.045, 0), (-0.045, 0.43)], "Dark", 32)]
    q = np.radians(np.linspace(180, 360, 13))
    m += [v.bar(np.array((0.54 * math.cos(a), 0.54 * math.sin(a), -0.01)), np.array((0.54 * math.cos(c), 0.54 * math.sin(c), -0.01)), 0.035, "Iron") for a, c in zip(q, q[1:])]
    m += [g.rod((s * 0.47, 0, -0.01), (s * 0.58, 0, -0.01), 0.022) for s in (-1, 1)]
    return b.oiled(v.refine(join(m), 0.15), 2350, 0.5)


def silver():
    """거울의 은. 가장자리가 벗겨지고 검은 반점이 피었다."""
    p, c = [], []
    rows = np.linspace(0, 0.425, 9)
    tone_ = lambda r, q: np.array((0.80, 0.86, 0.88)) * float(np.clip(1.02 - 0.95 * ease(0.22, 0.42, r + 0.10 * math.sin(q * 3 + 1) + 0.07 * math.sin(q * 7) + 0.05 * math.sin(q * 11 + r * 30)), 0.10, 1))
    for r0, r1 in zip(rows, rows[1:]):
        for k in range(40):
            q0, q1 = 2 * math.pi * k / 40, 2 * math.pi * (k + 1) / 40
            for tri in (((r0, q0), (r1, q0), (r1, q1)), ((r0, q0), (r1, q1), (r0, q1))):
                p.append([(r * math.cos(q), r * math.sin(q), 0.02) for r, q in tri])
                c.append([tone_(*t) for t in tri])
    p = np.array(p)
    keep = np.linalg.norm(np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0]), axis=1) > 1e-7
    p = p[keep]
    return v.Mesh(p, np.tile((0.0, 0, 1), (len(p), 3, 1)), np.zeros((len(p), 3, 2)), BARE, np.array(c)[keep])


# --- 쇠격자와 창살 ---------------------------------------------------------------

def barred(wide, high, gap, seed, bend=0.05, heavy=0.05):
    """세운 쇠살. 군데군데 휘었다."""
    m, count = [], round(wide / gap)
    for k in range(count + 1):
        x = -wide / 2 + wide * k / count
        lean = g.dice.normal(0, bend) if g.dice.random() < 0.35 and 0 < k < count else 0.0
        q = np.linspace(0, high, 6)
        path = [np.array((x + lean * math.sin(y / high * math.pi), y, 0.6 * lean * math.sin(y / high * math.pi))) for y in q]
        m += [v.bar(a, c + (c - a) * 0.01, heavy * 0.8, "Iron") for a, c in zip(path, path[1:])]
    return m


def grille():
    """우물 쪽 쇠격자 한 칸. 띠쇠 넷과 왼쪽의 쇠기둥이다. 굵은 나무 기둥은 게임이 네 칸마다 세운다. 칸마다 두면 건너편의 짝이 가린다."""
    w, high = GRILLE
    m = barred(w, high - 0.12, 0.32, 2400)
    m += [block(w + 0.02, 0.09, 0.05, "Iron").move(0, y, 0) for y in (0.20, 2.45, 4.7, high - 0.28)]
    m += [v.bar(np.array((-w / 2, -0.5, 0)), np.array((-w / 2, high + 0.12, 0)), 0.085, "Iron"), stone(0.26, 0.20, 0.26, 50).move(-w / 2, 0.02, 0)]
    return finish(m, 2400, 0.7)


def rail():
    """허리 높이의 난간 한 칸. 격자와 같은 쇠다."""
    w = GRILLE[0]
    m = barred(w, 0.86, 0.20, 2410, 0.03, 0.035) + [block(w + 0.02, 0.06, 0.07, "Iron").move(0, y, 0) for y in (0.12, 0.88)]
    m += [beam((-w / 2, -0.25, 0), (-w / 2, 0.98, 0), 0.13, 0.13, "Oak", (0, 0, 1), 1)]
    return finish(m, 2410, 0.5)


def grate():
    """들어 올리는 쇠창살문. 밑의 가운데가 원점이고 끝은 뾰족하다."""
    w, high = GRATE[0] - 0.12, GRATE[1]
    m = barred(w, high, 0.36, 2420, 0.02, 0.07)
    m += [block(w, 0.13, 0.06, "Iron").move(0, y, 0) for y in np.linspace(0.45, high - 0.12, 6)]
    m += [block(0.09, 0.09, 0.03, "Iron").spin(45, "z").move(x, y, 0.05) for x in np.linspace(-w / 2, w / 2, 13)[::2] for y in np.linspace(0.45, high - 0.12, 6)]
    m += [ring(-0.03, 0.03, 0.09, 0.14).move(0, high + 0.10, 0)]
    return finish(m, 2420, 0.7)


def lintel():
    """유리막과 창살 위를 막은 벽. 밑이 원점이고 두 기둥이 바닥(5 밑)까지 내려간다."""
    w, high = LEAF[0], 4.0
    path = (np.array([(w / 2, 0.30), (-w / 2, 0.30)]), np.array([(0.0, 1.0), (0.0, 1.0)]))
    m = []
    for turn in (0, 180):
        side = loft.clad((np.stack([np.linspace(-w / 2, w / 2, 14), np.full(14, 0.27)], 1), np.tile((0.0, 1.0), (14, 1))), 0.52, lambda s: high, lambda p: 0.75 + 0.9 * g.solid_noise(p + turn, 0.4, 2430), (), (0.28, 0.5), (0.4, 1.0), (0.0, 0.05))
        m.append(side.spin(turn))
    m.append(skinned(v.refine(block(w, high - 0.5, 0.40), 0.6), "Rubble").tint(0.6).move(0, high / 2 + 0.25, 0))
    m += [beam((-w / 2 - 0.2, 0.24, z), (w / 2 + 0.2, 0.24, z), 0.34, 0.50, "Oak", detail=2) for z in (-0.18, 0.18)]
    m += [beam((s * (w / 2 - 0.05), -5.3, 0), (s * (w / 2 - 0.05), 0.1, 0), 0.24, 0.42, "Oak", (0, 0, 1), 2) for s in (-1, 1)]
    m += [beam((s * (w / 2 - 0.12), -1.0, 0), (s * (w / 2 - 0.95), 0.05, 0), 0.16, 0.18, "Dark", (0, 0, 1), 1) for s in (-1, 1)]
    return finish(m, 2430)


# --- 벽 --------------------------------------------------------------------------

def bay(kind):
    """둥근 벽 한 칸. 아래는 참나무 징두리, 가운데는 회칠과 떨어진 자리의 막돌, 위는 도리와 물때다. 0 창, 1 회칠, 2 무너져 하늘이 보이는 데."""
    seed, half = 2500 + 40 * kind, BAY / 2 + 0.05
    p, w = g.arc(FACE + 0.12, -half, half)
    path = (p[::-1], -w[::-1])
    total = g.run(path)[-1]
    open_ = WINDOW if kind == 0 else None
    round_ = lambda q: open_[0] + 0.36 if q < open_[2] + open_[1] else math.sqrt(max((open_[0] + 0.40) ** 2 - (q - open_[2] - open_[1]) ** 2, 0))
    holes = [(total / 2, round_, open_[2] - 0.2, open_[2] + open_[1] + open_[0] + 0.4)] if open_ else []
    deep = [(total / 2 - open_[0] - 0.1, total / 2 + open_[0] + 0.1, open_[2] - 0.2, open_[2] + open_[1] + open_[0] + 0.1, 0)] if open_ else []
    ruin = lambda s: TALL if kind != 2 else 5.6 + 2.6 * abs(s / total - 0.45) * 2 + 0.5 * math.sin(s * 5)
    v.STONE, v.COURSE = 0.8, 0.5
    m = [g.core(path, -1.0, lambda s: ruin(s) - 1.0, seed, 0.9, 0, deep, slope=kind == 2)]
    v.STONE, v.COURSE = 0.72, 0.56
    keep = lambda q: 0.05 + 0.8 * g.solid_noise(q, 0.45, seed + 3) + 0.4 * (q[:, 1] > 7.5)
    m.append(loft.clad(path, -1.0, lambda s: ruin(s) - 1.0, keep, holes, (0.34, 0.6), (0.5, 1.3), (0.0, 0.05)))
    # 회칠. 창과 무너진 데의 둘레, 비가 새는 위쪽부터 떨어졌다
    a, y = np.meshgrid(np.linspace(-half, half, 34), np.linspace(1.35, 7.4, 48), indexing="ij")
    f = 0.9 * np.minimum(ease(0, 0.6, 7.4 - y) + 0.1, 1) + 1.0 * g.solid_noise(at(FACE, a, y), 0.55, seed + 5) + 0.45 * g.solid_noise(at(FACE, a, y), 1.7, seed + 6) - 0.25
    if open_:
        x = np.radians(a) * FACE
        near = np.maximum(np.abs(x) - 0.62 - open_[0], np.maximum(open_[2] - 0.30 - y, y - open_[2] - open_[1] - open_[0] - 0.5))
        f = np.minimum(f, near * 4)
    if kind == 2:
        top = np.vectorize(ruin)((half - a) / (2 * half) * total)
        f = np.minimum(f, (top - 1.9 - y) * 1.5)
    r = FACE + 0.09 - 0.07 * ease(0.0, 0.4, f)
    q = at(1, a, 0) * r[..., None]
    q[..., 1] = y
    m.append(well.limed(q, a, f, FACE, True))
    if open_:
        m.append(b.hung(framed(well.flat_path(3), 3, 0, open_[0], open_[1], 40), 0, open_[2], FACE + 0.10))
    # 징두리: 널 여섯 장과 위아래의 띳장. 한두 장은 떨어졌다
    cut = np.linspace(-half, half, 9)
    for k, (a0, a1) in enumerate(zip(cut, cut[1:])):
        if g.dice.random() < (0.12 if kind != 2 else 0.4):
            continue
        long = 1.22 - (g.dice.uniform(0.2, 0.6) if g.dice.random() < 0.10 else 0)
        m.append(b.hung(beam((0, 0.0, 0), (0, long, 0), math.radians(a1 - a0) * FACE - 0.012, 0.05, "Dark" if g.dice.random() < 0.3 else "Oak", (0, 0, 1), 0).tint(g.dice.uniform(0.6, 0.95)), (a0 + a1) / 2, 0.02, FACE - 0.03))
    for a0, a1 in zip((c := np.linspace(-half, half, 4)), c[1:]):
        m += [beam(at(FACE - 0.07, a0 - 0.1, h), at(FACE - 0.07, a1 + 0.1, h), t, 0.12, "Oak", (0, 1, 0), 0) for h, t in ((1.28, 0.13), (0.12, 0.10))]
        if kind != 2:
            m.append(beam(at(FACE - 0.12, a0 - 0.2, TALL - 1.45), at(FACE - 0.12, a1 + 0.2, TALL - 1.45), 0.34, 0.32, "Oak", detail=1))
    high = TALL - 1.2 if kind != 2 else 7.2
    m.append(beam(at(FACE - 0.10, -half, -0.9), at(FACE - 0.10, -half, high), 0.36, 0.34, "Oak", at(1, -half), 2))
    if kind != 2:
        m += [beam(at(FACE - 0.14, -half, high - 1.6), at(FACE - 0.2, -half + s * 5.0, high - 0.35), 0.17, 0.2, "Dark", at(1, 0), 1) for s in ((1,) if kind else (1,))]
    out = well.stained(join(m), seed + 7, -2)
    return b.sooty(out, seed + 9, 0.02, 0.45)


def tower():
    """물탑과 부러진 기둥의 겉. 반지름 9의 45도, 높이 5다. 게임이 줄여 기둥으로도 쓴다."""
    m = []
    p, w = g.arc(9.0, -22.6, 22.6)
    v.STONE, v.COURSE = 0.9, 0.6
    m.append(g.core((p, w), 0.0, lambda s: 5.0, 2600, 0.8, 0))
    v.STONE, v.COURSE = 0.72, 0.56
    m.append(loft.clad((p, w), 0.0, lambda s: 5.0, lambda q: 0.55 + 0.8 * g.solid_noise(q, 0.22, 2601) + 0.3 * g.solid_noise(q, 0.9, 2602), (), (0.36, 0.70), (0.5, 1.5), (0.0, 0.07)))
    return well.stained(join(m), 2603, 3)


def cap():
    """기둥 꼭대기의 헌 돌바닥. 반지름 1에 두께 0.1이다. 가장자리가 들쭉날쭉하다."""
    m, r0 = [], 0.0
    for r1, n in ((0.30, 5), (0.66, 11), (1.03, 17)):
        turn = g.dice.uniform(0, 1)
        for k in range(n):
            wide = 2 * math.pi * r1 / n
            t = stone(wide * 0.985, 0.10, r1 - r0 - 0.008, 50, 0.010, 0.035, 5)
            t.p[..., 0] *= (((r0 + r1) / 2 - t.p[..., 2]) / r1)
            m.append(t.move(0, 0, 0).turn(np.eye(3), (0, -0.05 + g.dice.uniform(-0.006, 0.002), -(r0 + r1) / 2)).spin(360 * (k + turn) / n))
        r0 = r1
    return finish(m, 2610, 0.3, 10, moss=0.5, soot=0.2)


def door():
    """방과 방 사이의 문. 바닥의 가운데가 원점이고 나오는 쪽(z)을 본다. 비죽이 열린 두 짝 뒤는 어둠이다."""
    half, high = 1.35, 2.7
    m = [framed(well.flat_path(4), 4, 0, half, high - half * 0.55, 60)]
    lean = math.radians(58)
    m += [g.leaf(half - 0.02, high + 0.55).spin(s * 32 + 180 * (s > 0)).move(s * (half + 0.05 - math.sin(lean) * half / 2), 0.02, -0.55 - math.cos(lean) * half / 2) for s in (-1, 1)]
    dark = lambda w, h, d, x, y, z, k: skinned(v.refine(block(w, h, d), 0.7), "Rubble").tint(k).move(x, y, z)
    m += [dark(3.6, 5.0, 0.3, 0, 2.3, -1.9, 0.10), dark(3.6, 0.3, 1.6, 0, 4.4, -1.2, 0.2), dark(3.0, 0.3, 1.9, 0, -0.16, -1.0, 0.55)] + [dark(0.3, 5.0, 1.6, s * 1.65, 2.3, -1.2, 0.22) for s in (-1, 1)]
    # 문을 둘러싼 헌 벽 한 폭과 그 위의 들보
    for s in (-1, 1):
        m.append(loft.clad((np.stack([np.linspace(s * 2.45 - 0.6, s * 2.45 + 0.6, 5), np.full(5, 0.05)], 1), np.tile((0.0, 1.0), (5, 1))), -0.3, lambda q: 4.6, None, (), (0.34, 0.6), (0.4, 0.9), (0.0, 0.05)))
        m.append(dark(1.25, 5.0, 0.6, s * 2.45, 2.2, -0.35, 0.6))
    m += [dark(6.1, 0.9, 0.6, 0, 4.45, -0.35, 0.6), beam((-3.2, 4.75, 0.02), (3.2, 4.75, 0.02), 0.36, 0.40, "Oak", detail=2)]
    return finish(m, 2620)


# --- 널길 ------------------------------------------------------------------------

def plank(k):
    """길을 가로질러 놓는 널 한 장. x로 1이라 게임이 늘인다. 윗면이 원점이고 폭은 0.46이다."""
    a, c = 0.21 + 0.03 * k, 0.24 - 0.03 * k
    m = [beam((-0.5, -0.045, -0.23 + a / 2), (0.5, -0.045 + 0.004 * k, -0.23 + a / 2), a - 0.012, 0.09, "Oak", detail=1), beam((-0.5, -0.05, 0.23 - c / 2), (0.5, -0.046, 0.23 - c / 2), c - 0.012, 0.09, "Dark" if k else "Oak", detail=1).tint(0.85)]
    m = join(m)
    m.u[..., 1] *= 4.0  # 길이 4 안팎으로 늘어나도 결이 성기지 않게 한다
    return finish([m], 2700 + k, 0.3, 10)


def timber():
    """길이 1의 들보. 게임이 y로 늘인다."""
    m = beam((0, 0, 0), (0, 1, 0), 0.30, 0.30, "Oak", (0, 0, 1), 2)
    m.u[..., 1] *= 3.0
    return finish([m], 2710, 0.4, 8)


def barge():
    """돌을 나르던 납작한 짐배. 물낯의 가운데가 원점이고 x가 뱃머리다. 3.0에 2.4이고 바닥은 0.35, 난간은 0.9다."""
    long, wide, top, high = 1.5, 1.2, 0.35, 0.9
    m = [beam((x, top - 0.045, -wide), (x, top - 0.045, wide), 0.28, 0.09, "Dark" if g.dice.random() < 0.4 else "Oak", detail=0).tint(g.dice.uniform(0.65, 1)) for x in np.linspace(-long + 0.15, long - 0.15, 11)]
    for s in (-1, 1):
        m += [beam((-long - 0.10, y, s * (wide + 0.03)), (long + 0.10, y, s * (wide + 0.03)), 0.07, 0.34, "Oak", detail=1) for y in (-0.10, 0.20)]
        m += [beam((-long, top + high, s * (wide - 0.05)), (long, top + high, s * (wide - 0.05)), 0.09, 0.08, "Oak", detail=1), beam((-long, top + 0.48, s * (wide - 0.05)), (long, top + 0.48, s * (wide - 0.05)), 0.05, 0.10, "Dark", detail=0)]
        m += [beam((s * (long - 0.05), top + high, -wide), (s * (long - 0.05), top + high, wide), 0.09, 0.08, "Oak", detail=1), beam((s * (long - 0.05), top + 0.48, -wide), (s * (long - 0.05), top + 0.48, wide), 0.05, 0.10, "Dark", detail=0)]
        m += [beam((s * (long + 0.05), y, -wide), (s * (long + 0.05), y, wide), 0.09, 0.32, "Oak", detail=1) for y in (-0.10, 0.20)]
        m += [beam((x, -0.2, s * (wide - 0.05)), (x, top + high, s * (wide - 0.05)), 0.10, 0.10, "Oak", (1, 0, 0), 1) for x in (-long + 0.06, 0, long - 0.06)]
        m += [block(0.12, 0.30, 0.06, "Iron").move(x, 0.05, s * (wide + 0.07)) for x in (-1.2, 1.2)]
    m += [ring(-0.02, 0.02, 0.06, 0.09).spin(90).move(long + 0.12, 0.28, 0)]
    return finish(m, 2720, 0.6, 12, moss=0.25)


MODELS = {
    **{f"GlaWindow{'ABC'[k]}": (lambda k=k: window(k)[0]) for k in range(3)}, **{f"GlaPane{'ABC'[k]}": (lambda k=k: window(k)[1]) for k in range(3)},
    "GlaLeaf": lambda: leaf("whole"), "GlaLeafGlass": lambda: leaf("glass"), "GlaWreck": lambda: leaf("wreck"), "GlaWreckGlass": lambda: leaf("teeth"),
    "GlaHeapA": lambda: shards(51, False), "GlaHeapGlassA": lambda: shards(51, True), "GlaHeapB": lambda: shards(52, False), "GlaHeapGlassB": lambda: shards(52, True),
    "GlaRose": tracery, "GlaRoseGlass": lambda: glazed(rose()[0], 4, 0.01, stained),
    "GlaLock": lock, "GlaLens": lens, "GlaPlate": plate, "GlaLatch": latch, "GlaWeight": weight,
    "GlaStand": stand, "GlaMirror": mirror, "GlaSilver": silver,
    "GlaGrille": grille, "GlaRail": rail, "GlaGrate": grate, "GlaLintel": lintel,
    "GlaBay0": lambda: bay(0), "GlaBay1": lambda: bay(1), "GlaBay2": lambda: bay(2), "GlaTower": tower, "GlaCap": cap, "GlaDoor": door,
    "GlaPlank0": lambda: plank(0), "GlaPlank1": lambda: plank(1), "GlaTimber": timber, "GlaBarge": barge,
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
        g.dice, v.rng, loft.dice = (np.random.default_rng(k + seed) for k in (6100, 6300, 6500))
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
