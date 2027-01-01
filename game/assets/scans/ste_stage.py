"""첨탑의 방4 "볕뉘의 무대"에만 있는 것. 짓다 만 곁탑의 마루와 그 탑의 겉, 여덟 모의 첨탑과 빛이 새는 창, 벽에 내민 세 일터, 밀어 놓는 널, 별 모양으로 짠 지붕과 그 밑에서 나오는 들마루, 문간의 층계탑, 그물.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/ste_stage.py -- game/assets/scans/ste_stage.glb [이름,이름]

- 연장은 `steeple.py`의 것이고 그림은 `steeple.glb`의 것을 함께 쓴다.
- 곁탑과 지붕은 축이 원점이고, 윗면이 0이다. 둥근 마루의 테는 규칙의 상자처럼 내접원이 그 반지름인 열여섯 모다. 첨탑의 낯과 층계탑은 x가 너비, z가 보이는 쪽이다.
- 일터는 x가 벽을 따라가는 쪽이고 z가 벽에서 나오는 쪽이다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import steeple  # noqa: E402
import belfry as b  # noqa: E402
import glass  # noqa: E402
import gutter as g  # noqa: E402
import keep as k  # noqa: E402
import village as v  # noqa: E402
import well  # noqa: E402
from gutter import skinned, stone  # noqa: E402
from village import beam, block, ease, join, quads, smooth  # noqa: E402

COURT, CROWN, WING = 20.0, 17.0, 25.0  # 곁탑의 마루와 지붕과 넓힌 지붕의 반지름. `sim::throne::spire`의 것이다
FACE, TIER = 11.5, 8.8  # 첨탑의 낯까지의 거리와 한 단의 높이
SIDE = 2 * FACE * math.tan(math.pi / 8)
LAND = (22.0, 14.0)
SPAN = 5.6
LEAN = (0.86, 4.3)  # 첨탑 창의 반폭과 홍예가 시작하는 높이
SILLS = (-1.62, 1.62)  # 두 창의 가운데
SILL = 1.5
OLD, WARM = (1.14, 0.95, 0.71), (1.38, 1.12, 0.80)
HATCH = (22.1, 1.5, 1.35)  # 들창의 가운데와 반폭


# --- 널 --------------------------------------------------------------------------

def cut(poly, planes):
    """볼록한 모양에서 `n·p <= d`를 벗어난 데를 잘라 낸다."""
    for n, d in planes:
        out = []
        for a, c in zip(poly, np.roll(poly, -1, 0)):
            da, dc = d - a @ n, d - c @ n
            if da >= 0:
                out.append(a)
            if da * dc < 0:
                out.append(a + (c - a) * da / (da - dc))
        poly = np.array(out)
        if len(poly) < 3:
            return None
    return poly


def sides(r, n=16, turn=0.0):
    q = np.radians(turn) + np.arange(n) * math.tau / n
    return [(np.array((math.cos(a), math.sin(a))), r) for a in q]


def slat(poly, way, tone, slot="Oak", top=0.0, thick=0.0, nails=True):
    """널 한 장. `poly`는 위에서 본 (x, z)이고 `way`가 결이다. 가장자리는 닳아 낮고 어둡다. `thick`이 없으면 옆낯이 없고, 틈으로는 밑에 댄 `lining`이 보인다."""
    area = np.sum(poly[:, 0] * np.roll(poly[:, 1], -1) - np.roll(poly[:, 0], -1) * poly[:, 1])
    if abs(area) < 0.02:
        return []
    if area > 0:  # 위에서 보아 +y가 겉이 되는 차례
        poly = poly[::-1]
    n, way = len(poly), np.array(way, float)
    across = np.array((-way[1], way[0]))
    middle, drop = poly.mean(0), top - g.dice.uniform(0.0, 0.016)
    reach = np.maximum(np.linalg.norm(poly - middle, axis=1, keepdims=True), 1e-6)
    inner = middle + (poly - middle) * np.maximum(1 - 0.05 / reach, 0.5)
    at = lambda q, y: np.insert(q, 1, y, axis=1)
    p = np.concatenate([at(inner, drop), at(poly, drop - 0.014), at(poly, drop - thick)])
    faces = [tuple([0, i, i + 1]) for i in range(1, n - 1)]
    faces += [(i, n + i, n + (i + 1) % n, (i + 1) % n) for i in range(n)]
    if thick:
        faces += [(n + i, 2 * n + i, 2 * n + (i + 1) % n, n + (i + 1) % n) for i in range(n)]
    flat = np.concatenate([inner, poly, poly])
    wide, long = v.GRAIN[slot]
    shift, flip = g.dice.random(2), g.dice.choice((-1, 1), 2)
    # 그림의 왼쪽 끝에는 검게 썩은 자국이 있어, 여러 장에 나란히 서면 같은 그림인 것이 드러난다. 그 데를 비켜 떠낸다.
    edge = (np.ptp(flat @ across) + thick) / 2 / wide
    shift[0] = 0.05 + edge + shift[0] * max(0.86 - 2 * edge, 0.0) - (flat @ across).min() * flip[0] / wide - edge * flip[0]
    uv = np.stack([flat @ across * flip[0] / wide + np.concatenate([np.zeros(2 * n), np.full(n, thick / wide)]), flat @ way * flip[1] / long], -1) + shift
    m = quads(p, faces, slot, uv)
    low = m.p[..., 1] < drop - 0.008
    m = m.tint(*tone)
    m.c = m.c * np.where(low, 0.42, 1.0)[..., None]
    out = [m]
    if nails:
        ends = (flat[:n] @ way).min(), (flat[:n] @ way).max()
        half = np.ptp(flat[:n] @ across) * 0.26
        for e, s in zip(ends, (0.13, -0.13)):
            for d in (-half, half) if s > 0 else ():
                q = way * (e + s) + across * (middle @ across + d)
                spin = [(c - a)[0] * (q - a)[1] - (c - a)[1] * (q - a)[0] for a, c in zip(poly, np.roll(poly, -1, 0))]
                if max(spin) < 0:  # 비스듬히 잘린 끝에서는 못이 널 밖에 나지 않는다
                    out.append(quads([(q[0] + x, drop + 0.004, q[1] + z) for x, z in ((-0.018, -0.018), (-0.018, 0.018), (0.018, 0.018), (0.018, -0.018))], [(0, 1, 2, 3)], "Iron", np.zeros((4, 2))).tint(0.5))
    return out


def lining(poly, y=-0.06):
    """널의 틈으로 밑이 비치지 않게 대는 어두운 판. 밑에서 올려다보아도 막혔다."""
    poly = np.array(poly, float)
    p = np.insert(poly, 1, y, axis=1)
    n, uv = len(p), poly / 1.3
    faces = [(0, i, i + 1) for i in range(1, n - 1)] + [(0, i + 1, i) for i in range(1, n - 1)]
    return quads(p, faces, "Dark", uv).tint(0.34, 0.29, 0.25)


def rim(r, turn=0.0):
    """내접원이 `r`인 열여섯 모."""
    return [(r / math.cos(math.pi / 16) * math.cos(a), r / math.cos(math.pi / 16) * math.sin(a)) for a in np.radians(turn + 11.25) + np.arange(16) * math.tau / 16]


def toned(base, spread=0.16):
    return np.array(base) * g.dice.uniform(1 - spread, 1 + spread) * (1 + g.dice.normal(0, 0.025, 3))


def boards(box, way, planes=(), wide=(0.36, 0.54), long=(3.0, 5.4), base=OLD, gone=0.0, keep=None, top=0.0, nails=True, old=0.25, fresh=0.0):
    """네모난 데를 `way`의 결로 덮은 널들. 줄마다 폭이 다르고 이음이 엇갈린다."""
    (x0, z0, x1, z1), way = box, np.array(way, float) / np.linalg.norm(way)
    across = np.array((-way[1], way[0]))
    corners = np.array([(x0, z0), (x1, z0), (x1, z1), (x0, z1)])
    s, t = corners @ way, corners @ across
    limits = [(np.array((1.0, 0)), x1), (np.array((-1.0, 0)), -x0), (np.array((0, 1.0)), z1), (np.array((0, -1.0)), -z0), *planes]
    out, rows = [], g.split(np.ptp(t), *wide) + t.min()
    for a, c in zip(rows, rows[1:]):
        for s0, s1 in zip(*(lambda q: (q, q[1:]))(g.split(np.ptp(s) + 3, *long) + s.min() - g.dice.uniform(0, 3))):
            poly = cut(np.array([way * i + across * j for i, j in ((s0 + 0.008, a + 0.008), (s1 - 0.008, a + 0.008), (s1 - 0.008, c - 0.008), (s0 + 0.008, c - 0.008))]), limits)
            if poly is None or g.dice.random() < gone or keep is not None and not keep(poly):
                continue
            dark = g.dice.random() < old
            out += slat(poly, way, toned(np.array(base) * (0.70 if dark else 1.0) if fresh <= 0 or g.dice.random() > fresh else np.array(WARM) * 1.12), "Oak", top, nails=nails)
    return out


def worn(m, seed, traffic=None, size=1.7, moss=0.0):
    """물때와, 발이 다녀 밝아진 데."""
    m = v.refine(join(m) if isinstance(m, list) else m, size)
    flat = m.p * (1, 0.3, 1)
    g.blend(m, ease(0.1, 0.8, g.solid_noise(flat, 0.16, seed)) * 0.55, (0.66, 0.64, 0.62))
    g.blend(m, ease(0.2, 0.8, g.solid_noise(flat, 0.55, seed + 1)) * 0.45, (0.70, 0.66, 0.60))
    if moss:
        g.blend(m, ease(0.15, 0.7, g.solid_noise(flat, 0.3, seed + 2)) * moss, (0.60, 0.74, 0.42))
    if traffic is not None:
        g.blend(m, traffic(m.p[..., 0], m.p[..., 2]) * (0.7 + 0.5 * g.solid_noise(flat, 0.4, seed + 3)), (1.34, 1.24, 1.10))
    m.c = np.clip(m.c, 0, 1)
    return m


def limed(p, f, seed, tone=(1.0, 0.95, 0.86), tile=3.3, axes=(0, 2), rot=0.5):
    """그물 `p`에서 `f`가 0보다 큰 데에만 남은 회. 겉은 그물이 감긴 쪽이다."""
    n, h = f.shape
    at = lambda i, j: i * h + j
    show = np.maximum.reduce([f[:-1, :-1], f[1:, :-1], f[:-1, 1:], f[1:, 1:]]) > -0.05
    u = (p[..., axes[0]] + 1j * p[..., axes[1]]) * np.exp(1j * rot) / tile
    m = smooth(quads(p.reshape(-1, 3), [(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)) for i, j in zip(*np.nonzero(show))], "Plaster", np.stack([u.real, u.imag], -1).reshape(-1, 2)), 70)
    m = m.tint(*tone)
    g.blend(m, ease(0.0, 0.8, g.solid_noise(m.p, 0.13, seed)) * 0.6, (0.84, 0.76, 0.64))
    g.blend(m, ease(0.15, 0.8, g.solid_noise(m.p, 0.6, seed + 1)) * 0.5, (0.72, 0.66, 0.56))
    m.c = np.clip(m.c, 0, 1)
    return m


def pulled(q, f, axes):
    """떨어진 가장자리가 그물의 칸을 따라 층지지 않게, 밖의 점을 경계까지 끌어온다."""
    step = [np.abs(np.diff(q[..., a], axis=n)).mean() for n, a in enumerate(axes)]
    slope = np.gradient(f)
    pull = np.clip((-0.04 - f) / np.maximum(slope[0] ** 2 + slope[1] ** 2, 1e-3), 0, 4)
    for n, a in enumerate(axes):
        q[..., a] += np.where(f < -0.05, np.clip(pull * slope[n], -0.85, 0.85) * step[n], 0.0)
    return q


def flat_ring(r, n=64):
    return [(r * math.cos(q), r * math.sin(q)) for q in np.linspace(0, math.tau, n + 1)]


def stroke(points, wide, y, free, tone, seed):
    """바닥에 그은 먹선. `free`가 거짓인 데와 닳은 데에서 끊긴다."""
    out = []
    for a, c in zip(np.array(points)[:-1], np.array(points)[1:]):
        long = np.linalg.norm(c - a)
        for s0, s1 in zip(*(lambda q: (q, q[1:]))(np.linspace(0, 1, max(1, round(long / 0.8)) + 1))):
            p, q = a + (c - a) * s0, a + (c - a) * s1
            mid = (p + q) / 2
            thin = g.solid_noise(np.array([[mid[0], 0.0, mid[1]]]), 0.45, seed)[0]
            if not (free(*p) and free(*q)) or thin > 0.62:
                continue
            side = np.array((-(c - a)[1], (c - a)[0])) / long * wide * (1 - 0.5 * ease(0.2, 0.62, thin)) / 2
            m = quads([(*(w),) for w in ((p[0] - side[0], y, p[1] - side[1]), (q[0] - side[0], y, q[1] - side[1]), (q[0] + side[0], y, q[1] + side[1]), (p[0] + side[0], y, p[1] + side[1]))], [(0, 1, 2, 3)], "Canvas", np.zeros((4, 2)))
            if m.n[0, 0, 1] < 0:
                m = v.Mesh(m.p[:, ::-1], -m.n[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1])
            out.append(m.tint(*(np.array(tone) * (1 + 0.8 * ease(0.1, 0.62, thin)))))
    return out


# --- 곁탑 ------------------------------------------------------------------------

def court():
    """석공들이 탑을 제 크기로 그려 보던 회바닥. 첨탑의 평면이 먹선으로 남았다. 회가 떨어진 데에는 널마루가, 둘레에는 쌓다 만 벽의 머리가 드러났다."""
    seed = 9700
    x, z = np.meshgrid(np.linspace(-20.4, 20.4, 60), np.linspace(-20.4, 20.4, 60), indexing="ij")
    bare = lambda x, z: 0.66 + 0.80 * g.solid_noise(np.stack([x, x * 0, z], -1), 0.17, seed) + 0.38 * g.solid_noise(np.stack([x, x * 0, z], -1), 0.75, seed + 1) - 1.5 * ease(15.5, 19.9, np.hypot(x, z))
    f = bare(x, z)
    q = np.stack([x, np.zeros_like(x), z], -1)
    q = pulled(q, f, (0, 2))
    q[..., 1] = -0.030 + 0.036 * ease(0.0, 0.25, f)
    lime = limed(q[:, ::-1], f[:, ::-1], seed + 2)
    line = lambda p: bool(bare(np.array(p[0]), np.array(p[1])) < 0.22)
    m = boards((-20.4, -20.4, 20.4, 20.4), (1, 0), sides(COURT), base=OLD, top=-0.016, keep=lambda poly: any(line(q) for q in [*poly, *((poly + np.roll(poly, -1, 0)) / 2), poly.mean(0)]) or np.linalg.norm(poly.mean(0)) > 16)
    m = [worn(m, seed + 4, size=2.6, moss=0.25), lime, lining(rim(COURT))]
    # 첨탑의 평면: 여덟 모의 벽과 속, 겹친 두 네모에서 잡은 별, 갈비의 금과 모서리의 기둥
    free = lambda x, z: bare(np.array(x), np.array(z)) > 0.12
    ink, red = (0.10, 0.08, 0.07), (0.42, 0.20, 0.13)
    octagon = lambda r, turn=22.5: [(r * math.cos(math.radians(turn + 45 * n)), r * math.sin(math.radians(turn + 45 * n))) for n in range(9)]
    for r, wide in ((13.4, 0.15), (11.6, 0.15)):
        m += stroke(octagon(r), wide, 0.014, free, ink, seed + 5)
    m += stroke(flat_ring(14.6, 72), 0.07, 0.013, free, red, seed + 6) + stroke(flat_ring(4.2, 32), 0.10, 0.013, free, ink, seed + 6)
    star = octagon(11.6)
    for n in range(8):
        m += stroke([star[n], star[(n + 3) % 8]], 0.085, 0.015, free, ink, seed + 7)
        a = np.array(star[n]) / 11.6
        m += stroke([a * 4.2, a * 15.6], 0.06, 0.012, free, red, seed + 8)
        m += stroke([tuple(a * 12.9 + np.array(p)) for p in flat_ring(0.85, 14)], 0.09, 0.016, free, ink, seed + 9)
    for d in np.arange(-6, 6.1, 1.0):  # 한 옆에 그은 잣눈
        m += stroke([(d, 15.4), (d, 15.4 + (0.55 if d % 3 == 0 else 0.3))], 0.04, 0.012, free, ink, seed + 10)
    m += stroke([(-6.3, 15.4), (6.3, 15.4)], 0.05, 0.013, free, ink, seed + 10)
    # 쌓다 만 벽의 머리
    a = 0.0
    while a < 359:
        wide = g.dice.uniform(0.7, 1.5)
        deep, tall = g.dice.uniform(0.7, 0.95), g.dice.uniform(0.4, 0.6)
        out = COURT + 0.06 + deep / 2 + g.dice.uniform(-0.05, 0.05)
        m.append(stone(wide, tall, deep, 30, 0.04, 0.16, 5).tint(*OLD).spin(g.dice.normal(0, 3)).move(0, -0.42 - tall / 2 - g.dice.uniform(0, 0.2), 0).spin(90).move(out, 0, 0).spin(a))
        a += math.degrees(wide / (COURT + 0.8)) + 0.15
    return join(m)


def tower(kind):
    """곁탑의 겉 20도, 높이 9. 0은 회가 남은 데, 1은 막돌과 비계 구멍, 2는 깊은 밑이라 돌만 있다."""
    seed, r, half = 9760 + 20 * kind, COURT + 0.75, 10.25
    path = k.curved(r, half, False)
    m = k.ashlar(path, 0.0, 9.0, seed, (0.05, 0.10, 0.0)[kind], (), ((0.38, 0.75), (0.34, 0.70), (0.7, 1.1))[kind], ((0.6, 1.6), (0.5, 1.4), (1.2, 2.4))[kind])
    if kind < 2:
        a, y = np.meshgrid(np.linspace(half, -half, 22), np.linspace(0.05, 8.95, 26), indexing="ij")
        q = k.at(r, a, y)
        f = (0.30, -0.25)[kind] + 0.85 * g.solid_noise(q, 0.24, seed + 1) + 0.4 * g.solid_noise(q, 0.9, seed + 2)
        q = k.at(1, a, 0) * (r + 0.10 + 0.06 * ease(0.0, 0.35, f))[..., None]
        q[..., 1] = y
        m.append(limed(q, f, seed + 3, axes=(2, 1)))
    if kind == 1:
        for a in (-6.5, 0.5, 7.0):
            m.append(beam(k.at(r - 0.5, a, 6.1), k.at(r + g.dice.uniform(0.5, 1.9), a, 6.0), 0.26, 0.28, "Dark", detail=1))
            m.append(b.out(stone(1.0, 0.22, 0.5, 30, 0.03, 0.08, 4), a, 6.4, r))
    return k.weathered(m, seed + 9, -6)


# --- 첨탑 ------------------------------------------------------------------------

def lancet(more=0.0):
    half, spring = LEAN
    return lambda y: half + more if y < SILL + spring else math.sqrt(max((half + more) ** 2 - (y - SILL - spring) ** 2, 0))


def spire(kind):
    """첨탑의 한 낯 한 단. 0은 나란한 두 창, 1은 짐을 들이던 문, 2는 들보 구멍과 헌 회벽, 3은 깊은 밑의 맨 돌."""
    seed, path = 9860 + 40 * kind, k.straight(SIDE + 0.1)
    mid, (half, spring) = (SIDE + 0.1) / 2, LEAN
    top = SILL + spring + half
    door = lambda more=0.0: lambda y: 1.25 + more if y < 2.1 else math.sqrt(max((1.25 + more) ** 2 - (y - 2.1) ** 2, 0))
    holes = [(mid + c, lancet(0.34), SILL, top + 0.4) for c in SILLS] if kind == 0 else [(mid, door(0.34), 0.0, 3.75)] if kind == 1 else []
    m = k.ashlar(path, 0.0, TIER, seed, (0.02, 0.05, 0.12, 0.0)[kind], holes, (0.36, 0.70) if kind < 3 else (0.7, 1.1), (0.55, 1.5) if kind < 3 else (1.2, 2.4))
    if kind < 2:
        cuts = [(mid + c, lancet(0.0), SILL, top + 0.1) for c in SILLS] if kind == 0 else [(mid, door(), 0.0, 3.4)]
        m[0] = k.backing(path, 0.0, TIER, cuts, (np.arange(mid - 2.9, mid + 2.91, 0.29), np.arange(0.0, top + 0.5, 0.29))).tint(2.0)
    m += k.ledge(path, TIER - 0.42, 0.42, 0.20)
    if kind < 3:
        x, y = np.meshgrid(np.linspace(-SIDE / 2 + 0.2, SIDE / 2 - 0.2, 34), np.linspace(0.1, TIER - 0.45, 30), indexing="ij")
        q = np.stack([x, y, x * 0], -1)
        f = (0.34, 0.10, 0.02)[kind] + 0.85 * g.solid_noise(q, 0.24, seed + 1) + 0.4 * g.solid_noise(q, 0.95, seed + 2) - 0.4 * ease(1.0, 0.0, y)
        if kind == 0:
            near = np.minimum.reduce([np.hypot(x - c, np.maximum(y - SILL - spring, 0)) for c in SILLS]) - half - 0.55
            f = np.where(y > SILL - 0.35, np.minimum(f, near * 2.5), f)
        if kind == 1:
            f = np.minimum(f, (np.hypot(x, np.maximum(y - 2.1, 0)) - 1.85) * 2.5)
        q = pulled(q, f, (0, 1))
        q[..., 2] = 0.10 + 0.06 * ease(0.0, 0.35, f)
        m.append(limed(q, f, seed + 3, axes=(0, 1)))
    m = [k.weathered(m, seed + 9, -6)]
    if kind == 0:
        frame = [g.framed(well.flat_path(6), 6 + c, SILL, half, spring, 46).move(0, 0, 0.06) for c in SILLS]
        m.append(k.finish(frame, seed + 20, 0.9, 8).tint(*OLD))
        lead = glass.leaded(panes()).move(0, SILL, -0.16)
        m += [lead.move(c, 0, 0) for c in SILLS]
        m += [g.rod((c - half, y, -0.12), (c + half, y, -0.12), 0.022) for c in SILLS for y in np.arange(SILL + 0.8, SILL + spring + 0.4, 0.8)]
        for c in SILLS:  # 창턱 밑으로 흐른 물때
            steeple.stain(m[0], c - 0.5, SILL - 0.1, 1.4, 0.5, (0.55, 0.60, 0.44), seed + 60)
    if kind == 1:
        wood = [g.framed(well.flat_path(6), 6, 0.0, 1.25, 2.1, 46).move(0, 0, 0.06).tint(*OLD)]
        wood += [beam((0, 5.35, -0.3), (0, 5.55, 2.3), 0.34, 0.38, "Oak", detail=2), beam((0, 4.3, 0.1), (0, 5.3, 1.5), 0.22, 0.24, "Oak", detail=1)]
        wood += [well.shutter(1.2, 3.2, s * 1.35, 0.1, 0.26, -s * 152) for s in (-1, 1)]
        wood += [k.dark(3.0, 4.2, 0.3, 0, 1.9, -1.3, 0.10)] + [k.dark(0.3, 4.0, 1.2, s * 1.42, 1.9, -0.7, 0.25) for s in (-1, 1)]
        m.append(k.finish(wood, seed + 20, 0.9, 8))
    if kind == 2:
        wood = [beam((x, y, -0.3), (x, y - 0.05, g.dice.uniform(0.3, 1.3)), 0.26, 0.28, "Dark", detail=1) for x in (-3.1, 0.4, 3.3) for y in (2.9, 6.3)]
        m.append(join(wood))
        for x in (-3.1, 0.4, 3.3):
            steeple.stain(m[0], x, 2.75, 2.2, 0.3, steeple.RUST, seed + 41)
    m = join(m)
    m.c = np.clip(m.c, 0, 1)
    return m


def panes():
    if "stage" not in glass.PANES:
        outline = glass.arched(*LEAN)
        pieces = [q for q in (glass.trimmed(p, outline) for p in glass.quarries(outline, 0.50, 0.70)) if len(q) > 2 and abs(np.sum(q[:, 0] * np.roll(q[:, 1], -1) - np.roll(q[:, 0], -1) * q[:, 1])) > 0.004]
        glass.PANES["stage"] = [p for p in pieces if g.dice.random() > 0.10]
    return glass.PANES["stage"]


def light():
    """두 창의 유리. 속에서 새는 빛을 받아 게임이 밝게 그린다."""
    return join([glass.glazed(panes(), 11 + n, SILL + LEAN[1], lambda q: np.array((1.0, 0.78, 0.44)) * g.dice.uniform(0.55, 1.05) * (1, *g.dice.uniform(0.86, 1.08, 2))).move(c, SILL, -0.17) for n, c in enumerate(SILLS)])


def rib():
    """여덟 모서리에 선 버팀기둥 한 단. 축에서 밖을 보는 쪽이 z다."""
    m, y, n = [], 0.0, 0
    while y < TIER - 0.05:
        tall = min(g.dice.uniform(0.46, 0.74), TIER - y)
        tall = TIER - y if TIER - y - tall < 0.3 else tall
        wide = 1.25 + (0.26 if n % 2 else 0.0)
        m.append(stone(wide, tall - 0.014, 1.5, 44, 0.04, 0.14, 6).move(0, y + tall / 2, 0.02 + 0.05 * (n % 2)))
        y, n = y + tall, n + 1
    m.append(stone(1.75, 0.34, 1.9, 60, 0.05, 0.15, 6).move(0, TIER - 0.25, 0.06))
    return k.weathered(m, 9990, -6)


# --- 벽에 내민 일터 --------------------------------------------------------------

def landing(kind):
    """일터의 마루. 들보마다 짠 판이 다르고 헌 데를 새 널로 기웠다. 0 나무 깎던 서쪽, 1 유리를 부리던 북쪽, 2 회를 개던 동쪽."""
    seed, (w, d) = 10100 + 40 * kind, LAND
    x0, z0, x1, z1 = -w / 2, -d / 2, w / 2, d / 2
    base = (OLD, (0.90, 0.80, 0.66), (1.10, 0.95, 0.74))[kind]
    if kind == 0:  # 세 칸. 가운데는 벽에서 나오는 쪽으로, 양옆은 벽을 따라 깔았다
        plan = [((x0, z0, -4.1, z1), (1, 0)), ((-4.1, z0, 4.1, z1), (0, 1)), ((4.1, z0, x1, z1), (1, 0))]
    elif kind == 1:
        plan = [((x0, z0, x1, -2.4), (1, 0)), ((x0, -2.4, -3.0, z1), (1, 1)), ((-3.0, -2.4, 3.0, z1), (0, 1)), ((3.0, -2.4, x1, z1), (-1, 1))]
    else:
        plan = [((x0, z0, 0.0, 1.4), (1, 1)), ((0.0, z0, x1, 1.4), (-1, 1)), ((x0, 1.4, x1, z1), (1, 0))]
    patches = (((-9.3, 1.8, -5.6, 4.9), (6.2, -5.4, 9.2, -2.9)), ((-1.9, 2.6, 1.9, 5.4), (6.0, 1.0, 9.0, 3.4)), ((-7.8, -4.4, -4.6, -1.5), (3.6, 2.6, 7.8, 5.2)))[kind]
    m = []
    for box, way in plan:
        m += boards(box, way, base=base, old=(0.3, 0.3, 0.12)[kind])
    for box in patches:  # 새 널로 덧댄 데
        m += boards(box, (0, 1) if kind != 1 else (1, 0), base=WARM, old=0.0, top=0.022, long=(1.8, 3.0), wide=(0.34, 0.5))
    m = [worn(m, seed, lambda x, z: 0.5 * np.exp(-((z - 0.6) / 2.6) ** 2)), lining([(x0, z0), (x1, z0), (x1, z1), (x0, z1)])]
    if kind == 2:  # 회를 개다 엎지른 자국
        for cx, cz, r in ((-3.4, -3.6, 2.5), (5.6, -2.0, 1.7), (-8.4, 3.2, 1.3), (1.4, 4.4, 1.0)):
            x, z = np.meshgrid(np.linspace(-r, r, 17), np.linspace(r, -r, 17), indexing="ij")
            f = 0.55 - np.hypot(x, z) / r + 0.55 * g.solid_noise(np.stack([x + cx, x * 0, z + cz], -1), 0.9, seed + 5) + 0.3 * g.solid_noise(np.stack([x + cx, x * 0, z + cz], -1), 2.4, seed + 6)
            m.append(limed(pulled(np.stack([x + cx, 0.026 + 0.008 * ease(0, 0.3, f), z + cz], -1), f, (0, 2)), f, seed + 7, (1.0, 0.95, 0.88), 2.6))
    wood = []
    for z in (z1 - 0.10, z0 + 0.10):  # 테를 두른 들보. 밟아 닳은 모서리가 밝다
        for a, c in zip(np.linspace(x0, x1, 5), np.linspace(x0, x1, 5)[1:]):
            wood.append(beam((a + 0.01, -0.13, z), (c - 0.01, -0.13, z), 0.34, 0.36, "Oak", detail=1).tint(*(np.array(WARM) * g.dice.uniform(0.9, 1.1))))
    for x in (x0 + 0.10, x1 - 0.10):
        for a, c in zip(np.linspace(z0, z1, 4), np.linspace(z0, z1, 4)[1:]):
            wood.append(beam((x, -0.13, a + 0.01), (x, -0.13, c - 0.01), 0.34, 0.36, "Oak", detail=1).tint(*(np.array(WARM) * g.dice.uniform(0.9, 1.1))))
    for x in np.linspace(x0 + 1.2, x1 - 1.2, 11):
        wood.append(beam((x, -0.26, z0), (x, -0.26, z1), 0.24, 0.30, "Dark", detail=0))
    for z in (-4.6, 4.2):
        wood.append(beam((x0, -0.60, z), (x1, -0.60, z), 0.42, 0.44, "Oak", detail=1))
    wood += [block(0.5, 0.06, 0.5, "Iron").move(x, 0.045, z) for x in (x0 + 0.2, x1 - 0.2) for z in (z0 + 0.2, z1 - 0.2)]
    m.append(k.finish(wood, seed + 9, 1.4, 6))
    return join(m)


def store(kind):
    """일터와 벽 사이의 시렁에 쌓아 둔 것. x로 8.6, z로 1.3이고 시렁의 윗면이 0이다."""
    seed = 10300 + 20 * kind
    m = [beam((-4.4, -0.07, z), (4.4, -0.07, z), 0.42, 0.12, "Dark", detail=1) for z in (-0.44, 0.0, 0.44)]
    m += [beam((x, -0.22, -0.7), (x, -0.22, 0.6), 0.2, 0.2, "Oak", detail=0) for x in np.linspace(-4, 4, 5)]
    if kind == 0:  # 통나무와 켠 들보, 짜다 만 홍예틀
        for n, (y, z) in enumerate(((0.19, -0.38), (0.19, 0.0), (0.19, 0.38), (0.53, -0.2), (0.53, 0.18), (0.87, 0.0))):
            a = -4.2 + g.dice.uniform(0, 0.5)
            m.append(beam((a, y, z), (a + g.dice.uniform(4.4, 5.3), y, z), 0.34, 0.34, "Oak", detail=2).tint(*WARM))
        for n in range(7):
            y = 0.06 + 0.11 * n
            m.append(beam((1.3, y, -0.1), (4.1 + g.dice.uniform(-0.3, 0.2), y, -0.1 + g.dice.uniform(-0.1, 0.1)), 0.85, 0.09, "Oak", detail=1).tint(*WARM))
        q = np.linspace(0, math.pi, 8)
        arch = [(2.7 + 1.15 * math.cos(a), 0.95 + 1.5 * math.sin(a), -0.42) for a in q]
        m += [beam(a, c, 0.12, 0.26, "Oak", (0, 0, 1), 1) for a, c in zip(arch, arch[1:])] + [beam((1.5, 0.98, -0.42), (3.9, 0.98, -0.42), 0.12, 0.22, "Oak", detail=1)]
    if kind == 1:  # 짚을 깐 유리 궤짝. 유리는 게임이 꽂는다
        for x, w in ((-3.2, 2.0), (-0.9, 2.2), (2.9, 2.4)):
            for z in (-0.42, 0.42):
                m += [beam((x - w / 2, y, z), (x + w / 2, y, z), 0.05, 0.30, "Oak", (0, 1, 0), 1).tint(*WARM) for y in (0.18, 0.56)]
            m += [beam((x + s * (w / 2 - 0.04), y, -0.42), (x + s * (w / 2 - 0.04), y, 0.42), 0.05, 0.30, "Oak", detail=0) for s in (-1, 1) for y in (0.18, 0.56)]
            m += [beam((x + s * (w / 2 - 0.08), 0.0, z), (x + s * (w / 2 - 0.08), 0.95, z), 0.09, 0.09, "Dark", detail=0) for s in (-1, 1) for z in (-0.38, 0.38)]
            for _ in range(13):
                p = np.array((x + g.dice.uniform(-w / 2, w / 2) * 0.95, 0.66 + g.dice.uniform(0, 0.10), g.dice.uniform(-0.42, 0.5)))
                d = g.dice.normal(0, 0.16, 3) * (1, 0.35, 1)
                m.append(g.rod(p - d, p + d, 0.008, "Canvas").tint(0.95, 0.78, 0.42))
    if kind == 2:  # 회 궤짝과 자루, 개던 통
        for x, z, s in ((-3.5, -0.1, 1.0), (-2.6, 0.1, 0.9), (-3.0, 0.0, 0.85)):
            y = 0.34 if s > 0.86 else 0.92
            sack = smooth(v.refine(block(0.92 * s, 0.62 * s, 0.72 * s), 0.16), 80)
            far = np.linalg.norm(sack.p / (0.46 * s, 0.31 * s, 0.36 * s), axis=2, keepdims=True)
            sack.p = sack.p / np.maximum(far, 1.0) ** 0.72 + 0.03 * g.solid_noise(sack.p, 3.0, seed)[..., None]
            m.append(skinned(smooth(sack, 80), "Canvas", 0.8).tint(0.92, 0.84, 0.70).spin(g.dice.uniform(-20, 20)).move(x, y, z))
        for x, r, h in ((-0.9, 0.62, 0.72), (0.7, 0.55, 0.62)):
            m += [beam((x + r * math.cos(q), 0, r * math.sin(q)), (x + r * 1.08 * math.cos(q), h, r * 1.08 * math.sin(q)), 0.24, 0.06, "Oak", (math.cos(q), 0, math.sin(q)), 0) for q in np.linspace(0, math.tau, 17)[:-1]]
            m += [v.hoop(r * 1.06, 0.05).spin(90, "x").move(x, y, 0) for y in (0.14, h - 0.14)]
            m.append(b.turned([(h - 0.15, r), (h - 0.16, 0.0)], "Plaster", 20).move(x, 0, 0).tint(1.3, 1.28, 1.2))
        m += [beam((0.5, 0.45, 0.1), (1.1, 1.75, -0.45), 0.05, 0.05, "Oak", detail=0), block(0.34, 0.03, 0.22, "Iron").spin(20, "x").move(0.45, 0.42, 0.1)]
        for n in range(3):  # 회를 개는 널과 흙손판
            m.append(beam((2.2, 0.04 + 0.07 * n, 0.0), (4.2, 0.04 + 0.07 * n, 0.05 * n), 0.9 - 0.1 * n, 0.06, "Oak", detail=1).tint(1.2, 1.15, 1.05))
    return k.finish(m, seed, 1.4, 9, soot=0.15)


# --- 밀어 놓는 널 ----------------------------------------------------------------

def span(kind):
    """널길 한 칸. 폭 5.6, 길이(z) 1.03이고 윗면의 가운데가 원점이다. 널을 두 줄 밧줄로 엮어 발처럼 말려 나오고, 발이 걸리게 턱을 박았다."""
    m = []
    for n, z in enumerate((-0.345, 0.0, 0.345)):
        a = g.dice.uniform(-0.5, 0.5)
        for x0, x1 in ((-SPAN / 2 + g.dice.uniform(-0.06, 0.05), a - 0.008), (a + 0.008, SPAN / 2 + g.dice.uniform(-0.05, 0.06))):
            m += slat(np.array([(x0, z - 0.165), (x1, z - 0.165), (x1, z + 0.165), (x0, z + 0.165)]), (1, 0), toned(OLD if (n + kind) % 3 else WARM), "Oak", 0.0, 0.10)
    m = [worn(m, 10500 + kind, lambda x, z: 0.6 * np.exp(-(x / 1.3) ** 2))]
    m.append(beam((-SPAN / 2 + 0.35, 0.02, -0.165), (SPAN / 2 - 0.35, 0.02, -0.165), 0.07, 0.06, "Dark", detail=0))
    for x in (-SPAN / 2 + 0.22, SPAN / 2 - 0.22):
        m.append(v.rope([(x, 0.03, -0.52), (x + 0.03, 0.035, -0.17), (x - 0.03, 0.035, 0.17), (x, 0.03, 0.52)], 0.032).tint(0.9, 0.76, 0.54))
    return join(m)


# --- 지붕 ------------------------------------------------------------------------

# 여덟 쪽의 널. 해와 비를 받은 만큼 바랜 정도가 다르고, 들마루도 같은 차례를 따른다.
AGED = [(1.30, 1.05, 0.74), (1.06, 0.98, 0.86), (0.98, 0.94, 0.86), (1.20, 1.00, 0.74), (1.02, 0.90, 0.72), (1.24, 1.06, 0.80), (1.10, 1.00, 0.84), (1.16, 0.94, 0.68)]


def spill(x0, z0, r, seed):
    """쏟은 회가 굳어 닳은 자국."""
    x, z = np.meshgrid(np.linspace(-1.5 * r, 1.5 * r, 17) + x0, np.linspace(-1.5 * r, 1.5 * r, 17) + z0, indexing="ij")
    f = 0.9 - np.hypot(x - x0, (z - z0) * 1.35) / r + 0.55 * g.solid_noise(np.stack([x, x * 0, z], -1), 0.55, seed) + 0.25 * g.solid_noise(np.stack([x, x * 0, z], -1), 1.7, seed + 1)
    q = pulled(np.stack([x, np.zeros_like(x), z], -1), f, (0, 2))
    q[..., 1] = -0.02 + 0.045 * ease(0.0, 0.35, f)
    return limed(q[:, ::-1], f[:, ::-1], seed + 2)

def wedge(middle, half, r0, r1, turn, **more):
    """축에서 `middle`도를 보는 쐐기를 둘레를 따라 가는 널로 덮는다."""
    a = math.radians(middle)
    out, along = np.array((math.cos(a), math.sin(a))), np.array((-math.sin(a), math.cos(a)))
    edges = [math.radians(middle + s * (half + 90)) for s in (-1, 1)]
    planes = [(np.array((math.cos(e), math.sin(e))), 0.0) for e in edges] + sides(r1, 16, turn)
    corners = np.array([out * r + along * s * r1 for r in (r0, r1 / math.cos(math.pi / 16)) for s in (-1, 1)])
    planes += [(-out, -r0)]
    lo, hi = corners.min(0) - 1, corners.max(0) + 1
    return boards((*lo, *hi), along, planes, **more)


def roof():
    """첨탑의 꼭대기 마루. 여덟 갈비 사이를 둘레를 따라 널로 메워 별처럼 짰다. 갈비마다 쇠띠로 누르고 한가운데에 으뜸기둥의 머리를 쇠테로 묶었다.
    끝내 올리지 못한 첨탑의 관이 분필 금으로 남았고, 그 여덟 기둥이 설 구멍은 널로 덮어 두었다."""
    m = []
    for n in range(8):
        m += wedge(45.0 * n, 22.5, 0.95, CROWN, 0.0, base=AGED[n], wide=(0.48, 0.66), old=0.14, fresh=0.05, nails=False)
    m = [worn(m, 10600, lambda x, z: 0.55 * np.exp(-((np.hypot(x, z) - 7.5) / 4.0) ** 2), 2.6), lining(rim(CROWN))]
    for n in range(8):
        a = math.radians(45 * n + 22.5)
        way = np.array((math.cos(a), 0, math.sin(a)))
        for s0, s1 in zip(np.linspace(1.0, 17.1, 6), np.linspace(1.0, 17.1, 6)[1:]):
            m.append(beam(way * (s0 + 0.02) + (0, -0.055, 0), way * (s1 - 0.02) + (0, -0.055, 0), 0.34, 0.13, "Oak", detail=1).tint(*(np.array(WARM) * 0.92)))
            m.append(beam(way * (s1 - 0.5) + (0, 0.012, 0), way * (s1 - 0.1) + (0, 0.012, 0), 0.40, 0.012, "Iron", detail=0))
    m.append(b.turned([(-0.10, 1.0), (0.018, 0.98), (0.022, 0.0)], "Dark", 16).tint(1.1, 0.95, 0.75))
    m += [v.hoop(r, 0.07).spin(90, "x").move(0, 0.022, 0) for r in (0.97, 0.45)]
    chalk, free = (1.5, 1.42, 1.28), lambda x, z: g.solid_noise(np.array([[x, 0.0, z]]), 0.3, 10620)[0] < 0.25
    corner = [(14.6 * math.cos(math.radians(45 * n)), 14.6 * math.sin(math.radians(45 * n))) for n in range(9)]
    m += stroke(corner, 0.10, 0.022, free, chalk, 10621) + stroke(flat_ring(12.6, 72), 0.06, 0.021, free, chalk, 10622) + stroke(flat_ring(5.2, 36), 0.08, 0.021, free, chalk, 10623)
    for n in range(8):
        m += stroke([corner[n], corner[(n + 3) % 8]], 0.06, 0.023, free, chalk, 10624)
        lid = [beam((-0.52, 0.006, z), (0.52, 0.006, z), 0.24, 0.05, "Dark", detail=0).tint(1.5, 1.25, 0.95) for z in (-0.38, -0.13, 0.13, 0.38)]
        lid += [beam((x, 0.012, -0.62), (x, 0.012, 0.62), 0.13, 0.06, "Oak", detail=0).tint(*WARM) for x in (-0.60, 0.60)] + [block(0.9, 0.012, 0.08, "Iron").move(0, 0.036, z) for z in (-0.3, 0.3)]
        m.append(join(lid).move(14.6, 0, 0).spin(45 * n))
    m += [spill(-8.6, 5.2, 1.9, 10630), spill(5.4, -9.4, 1.5, 10634), spill(-3.0, -12.4, 0.9, 10638)]
    return join(m)


def wing(hatch):
    """지붕 밑에서 밀려 나오는 들마루 45도. 안쪽은 지붕의 테에 물리고 바깥은 반지름 25다. `hatch`면 내려가는 들창의 자리가 뚫려 있다."""
    m, (at, hx, hz) = [], HATCH
    hole = [] if not hatch else [(at - hx, -hz, at + hx, hz)]
    # 들창은 규칙의 동쪽에 있고 이 쐐기의 가운데는 거기서 북쪽으로 11.25도다.
    lean = math.radians(-11.25)
    turn = lambda p: np.stack([p[..., 0] * math.cos(lean) - p[..., 1] * math.sin(lean), p[..., 0] * math.sin(lean) + p[..., 1] * math.cos(lean)], -1)
    clear = lambda poly: not any(x0 < p[0] < x1 and z0 < p[1] < z1 for x0, z0, x1, z1 in hole for p in turn(np.concatenate([poly, (poly + np.roll(poly, -1, 0)) / 2, [poly.mean(0)]])))
    for s in (-1, 1):
        m += wedge(11.25 * s, 11.25, CROWN + 0.01, WING, 11.25, base=AGED[3 if s > 0 else 2], keep=clear, wide=(0.42, 0.56), nails=False, fresh=0.07, long=(1.6, 3.2) if hatch else (3.0, 5.0))
    under = [q for a in (-22.5, 0.0, 22.5) for q in [(WING / math.cos(math.pi / 16) * math.cos(math.radians(a)), WING / math.cos(math.pi / 16) * math.sin(math.radians(a)))]]
    under = [(CROWN * math.cos(math.radians(-22.5)), CROWN * math.sin(math.radians(-22.5))), *under, (CROWN * math.cos(math.radians(22.5)), CROWN * math.sin(math.radians(22.5)))]
    back = lambda p: np.stack([p[..., 0] * math.cos(lean) + p[..., 1] * math.sin(lean), -p[..., 0] * math.sin(lean) + p[..., 1] * math.cos(lean)], -1)
    m = [worn(m, 10640 + hatch, size=2.6)]
    if hatch:  # 들창의 네 둘레로 나누어 댄다
        ways = [(np.array((1.0, 0)), at - hx), (np.array((-1.0, 0)), -at - hx), (np.array((0, 1.0)), -hz), (np.array((0, -1.0)), -hz)]
        mid = [(np.array((-1.0, 0)), hx - at), (np.array((1.0, 0)), at + hx)]
        m += [lining(back(q)) for n, w in enumerate(ways) for q in [cut(turn(np.array(under)), [w] + (mid if n > 1 else []))] if q is not None]
    else:
        m.append(lining(under))
    for a in (-22.0, -11.25, 0.0, 11.25, 22.0):  # 밀려 나올 때 타는 밑의 살
        way = np.array((math.cos(math.radians(a)), 0, math.sin(math.radians(a))))
        if not (hatch and a == -11.25) and not (hatch and a == 11.25):
            m.append(beam(way * CROWN + (0, -0.20, 0), way * (WING + 0.2) + (0, -0.20, 0), 0.22, 0.22, "Dark", detail=1))
    for s in (-1, 1):
        q = [np.array((math.cos(math.radians(a)), 0, math.sin(math.radians(a)))) * WING / math.cos(math.pi / 16) for a in sorted((0.0, 22.5 * s))]
        m.append(beam(q[0] + (0, -0.06, 0), q[1] + (0, -0.06, 0), 0.20, 0.24, "Oak", detail=1).tint(*WARM))
    if hatch:
        put = lambda x, y, z: np.insert(back(np.array((x, z))), 1, y)
        for a, c in (((at - hx, -hz), (at + hx, -hz)), ((at - hx, hz), (at + hx, hz)), ((at - hx, -hz), (at - hx, hz)), ((at + hx, -hz), (at + hx, hz))):
            m.append(beam(put(a[0], -0.10, a[1]), put(c[0], -0.10, c[1]), 0.24, 0.22, "Oak", detail=1).tint(*WARM))
    return join(m)


def lid():
    """들창의 한 짝. 돌쩌귀가 원점이고 닫히면 x로 눕는다. 길이(z) 2.9."""
    _, hx, hz = HATCH
    m = [worn(boards((0.01, -hx, hz - 0.01, hx), (0, 1), base=WARM, wide=(0.3, 0.4), long=(6, 7)), 10700)]
    m += [beam((0.1, -0.13, z), (hz - 0.1, -0.13, z), 0.16, 0.09, "Oak", detail=0) for z in (-1.0, 1.0)]
    m += [block(hz - 0.15, 0.015, 0.09, "Iron").move(hz / 2, 0.012, z) for z in (-1.0, 1.0)] + [v.hoop(0.13, 0.03).spin(90, "x").move(hz - 0.25, 0.03, 0)]
    return join(m)


def steps():
    """들창 밑의 층계와 그것을 두른 널벽. 원점은 들창의 가운데이고 동쪽으로 내려간다."""
    _, hx, hz = HATCH
    m = [beam((-hx + 0.28 + 0.34 * n, -0.30 - 0.36 * n, -hz + 0.1), (-hx + 0.28 + 0.34 * n, -0.30 - 0.36 * n, hz - 0.1), 0.36, 0.09, "Oak", detail=1).tint(*WARM) for n in range(9)]
    for z in (-hz - 0.02, hz + 0.02):
        m += [beam((-hx, -0.35 - 0.42 * n, z), (hx, -0.35 - 0.42 * n, z), 0.07, 0.40, "Dark", (0, 1, 0), 0) for n in range(9)]
    m += [beam((hx, -0.35 - 0.42 * n, -hz), (hx, -0.35 - 0.42 * n, hz), 0.07, 0.40, "Dark", (0, 1, 0), 0) for n in range(5)]
    return k.finish(m, 10720, 0.9, 8)


# --- 층계탑과 그물 ---------------------------------------------------------------

def turret():
    """문 뒤의 층계탑. 문이 난 벽 한 칸(`SteDoor`)의 뒤에 붙어 세 낯을 두르고 널지붕을 인다. 원점은 문지방의 가운데고 z가 문이 보는 쪽이다."""
    w, deep, tall, seed = steeple.WIDE, 6.6, 9.0, 10800
    m = []
    for turn, wide, z in ((180, w, 0.0), (90, deep, 0.0), (-90, deep, 0.0)):
        q = k.ashlar(k.straight(wide), -0.4, tall, seed + turn, 0.05, (), (0.36, 0.7), (0.5, 1.4))
        x, y = np.meshgrid(np.linspace(-wide / 2, wide / 2, 18), np.linspace(0.4, tall - 0.2, 21), indexing="ij")
        p = np.stack([x, y, x * 0], -1)
        f = 0.28 + 0.85 * g.solid_noise(p, 0.27, seed + turn) + 0.4 * g.solid_noise(p, 1.0, seed + 1)
        p = pulled(p, f, (0, 1))
        p[..., 2] = 0.10 + 0.06 * ease(0, 0.35, f)
        q.append(limed(p, f, seed + 2, axes=(0, 1)))
        out = {180: (0, 0, -deep - 0.4), 90: (w / 2, 0, -deep / 2 - 0.2), -90: (-w / 2, 0, -deep / 2 - 0.2)}[turn]
        m.append(join(q).spin(turn).move(*out))
    m += [beam((x, -0.4, z), (x, tall, z), 0.46, 0.46, "Oak", (0, 0, 1), 1) for x in (-w / 2, w / 2) for z in (-deep - 0.4, 0.05)]
    m += [beam((-w / 2 - 0.2, tall, z), (w / 2 + 0.2, tall, z), 0.34, 0.34, "Oak", detail=1) for z in (-deep - 0.4, 0.1)] + [beam((x, tall, -deep - 0.5), (x, tall, 0.2), 0.34, 0.34, "Oak", detail=1) for x in (-w / 2, w / 2)]
    # 네 물매의 슬레이트 지붕. 단마다 조금씩 겹쳐 눕고 몇 장은 밀려 내려갔다.
    mid, eave = np.array((0, 0, -deep / 2 - 0.15)), (w / 2 + 0.55, deep / 2 + 0.75)
    for n in range(4):
        half, far = (eave[0], eave[1]) if n % 2 == 0 else (eave[1], eave[0])
        for r in range(11):
            t0, t1 = r / 11, (r + 1.25) / 11
            s = -half * (1 - t0)
            while s < half * (1 - t0) - 0.05:
                c = min(s + g.dice.uniform(0.40, 0.62), half * (1 - t0))
                slip = g.dice.uniform(0, 0.05) + (0.16 if g.dice.random() < 0.05 else 0)
                lift = 0.05 + g.dice.uniform(0, 0.025)
                up = lambda t, q: (np.clip(q, -half * (1 - min(t, 1)), half * (1 - min(t, 1))), tall + 0.15 + 5.4 * t - slip + (lift if t == t0 else 0.0), far * (1 - t))
                pane = quads([up(t0, s), up(t0, c - 0.01), up(t1, c - 0.01), up(t1, s)], [(0, 1, 2, 3)], "Slate", np.array([(s, 0), (c, 0), (c, 0.5), (s, 0.5)]) / 1.6 + g.dice.random(2))
                m.append(pane.tint(*(g.dice.uniform(0.6, 1.0) * np.array((1.06, 1.0, 0.94)))).spin(90 * n).move(*mid))
                s = c
    m.append(beam(mid + (0, tall + 5.2, 0), mid + (0, tall + 6.9, 0), 0.20, 0.20, "Dark", (0, 0, 1), 1))
    return k.weathered(m, seed + 9, -6)


def net():
    """떨어진 사람을 받는 그물 한 폭, 6 x 4. 네 귀가 원점의 높이이고 가운데가 처졌다."""
    out, sag = [], lambda x, z: -0.55 * (1 - (x / 3) ** 2) * (1 - (z / 2) ** 2)
    line = lambda pts, r: [g.rod(a, c, r, "Canvas").tint(0.66, 0.54, 0.37) for a, c in zip(pts, pts[1:])]
    strip = lambda pts, r: join([quads([(a[0] + dx, a[1], a[2] + dz), (c[0] + dx, c[1], c[2] + dz), (c[0] - dx, c[1], c[2] - dz), (a[0] - dx, a[1], a[2] - dz)], [(0, 1, 2, 3), (3, 2, 1, 0)], "Canvas", np.zeros((4, 2))) for a, c in zip(pts, pts[1:]) for dx, dz in ((r, 0.0) if abs(c[2] - a[2]) > abs(c[0] - a[0]) else (0.0, r),)]).tint(0.62, 0.50, 0.34)
    for x in np.linspace(-3, 3, 19)[1:-1]:
        out.append(strip([(x, sag(x, z), z) for z in np.linspace(-2, 2, 7)], 0.014))
    for z in np.linspace(-2, 2, 13)[1:-1]:
        out.append(strip([(x, sag(x, z), z) for x in np.linspace(-3, 3, 9)], 0.014))
    for a, c in (((-3, -2), (3, -2)), ((-3, 2), (3, 2)), ((-3, -2), (-3, 2)), ((3, -2), (3, 2))):
        out += line([(a[0], 0, a[1]), (c[0], 0, c[1])], 0.035)
    return join(out)


MODELS = {
    "SteCourt": court, **{f"SteTower{n}": (lambda n=n: tower(n)) for n in range(3)},
    **{f"SteSpire{n}": (lambda n=n: spire(n)) for n in range(4)}, "SteSpireGlass": light, "SteRib": rib,
    **{f"SteLand{n}": (lambda n=n: landing(n)) for n in range(3)}, **{f"SteStore{n}": (lambda n=n: store(n)) for n in range(3)},
    **{f"SteSpan{n}": (lambda n=n: span(n)) for n in range(2)},
    "SteRoof": roof, "SteWing": lambda: wing(False), "SteWingHatch": lambda: wing(True), "SteLid": lid, "SteSteps": steps,
    "SteTurret": turret, "SteNet": net,
}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
