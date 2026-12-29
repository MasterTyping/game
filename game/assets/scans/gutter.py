"""새 1층의 둘째 방, 물계단의 돌과 쇠. 무너진 둥근 탑을 두른 빗물길과 이무깃돌과 바람바퀴를 짓는다.

blender -t 6 --background --factory-startup --python-exit-code 1 --python game/assets/scans/gutter.py -- \\
    elderbloom_hollow.glb glb_abandoned_mountain_surrounded_village_blend.glb game/assets/scans/gutter.glb [이름,이름]

- 연장은 모두 `village.py`의 것이고, 그림도 같은 스캔에서 뜬다. 끝에 이름을 주면 그것만 짓는다.
- 길이는 m, 위는 +y다. 방의 자리는 방의 가운데 O에서 잰 것이고 spot(r, a, y) = (r cos a, y, -r sin a)다.
- 정점 색은 그림에 곱하는 때와 그늘이다. 게임에는 틈의 그늘을 재는 데가 없어 `aged`가 미리 재어 담는다.
- 치수는 `sim/src/roof/gutter.rs`에서 바뀌면 여기의 것도 고친다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import village as v  # noqa: E402
from village import TAU, Mesh, block, ease, join, noise, quads, rotation, smooth  # noqa: E402

# --- 치수. 모두 방의 자리(O에서 잰 것)다 ------------------------------------------

LOW, HIGH = 30.0, 20.0  # 두 단의 길 한가운데의 반지름
HALF, LIP, RISE = 2.4, 0.35, 0.35  # 길의 반폭, 테두리 돌의 폭과 높이
THICK = 0.75  # 길의 돌이 디디는 면에서 내려온 깊이
WALK_LOW = ((0, 20.0), (60, 19.0), (60.01, 17.8), (102.8, 17.0), (108, 17.0))  # (각, 길의 높이)
WALK_HIGH = ((-5, 23.0), (0, 23.0), (60, 24.0), (60.01, 28.0), (95, 28.4), (95.01, 29.6), (120, 30.0))
FOOT, FLOOR = 32.0, -18.0  # 밑동의 반지름과 바닥
SHELF = 12.0  # 밑동의 윗면. 두 벽의 원점이 이 높이다
SPUR, END = 2.5, 102.84  # 아래 벽이 층계 옆으로 곧게 나간 길이와, 다른 쪽 끝의 각
WALL_LOW, WALL_HIGH, FACE = (27.6, 26.7), (17.6, 16.6), 22.4  # 벽의 겉과 속, 위 단의 바깥 낯
RIM = ((0, 30.0), (20, 30.0), (20.01, 28.5), (108, 28.5))  # 아래 벽의 꼭대기. 규칙의 `rim`과 같다
CROWN = lambda a: 38.0 + 2.4 * math.sin(a * 0.13) + 1.5 * math.cos(a * 0.41)  # 위 벽의 꼭대기. 규칙의 `crown`과 같다
STUB = (-6.0, -10.39, 5.6, 33.4)  # 굽이의 안쪽 둥근 토막: 자리, 반지름, 꼭대기
TILE, STEP = 3.2, math.radians(6.1)  # 길 한 장의 길이와 부챗살의 각. +z가 바깥이다
# 굽은 길은 한 장으로 짓는다. 원점(방의 자리)과, (자리, 높이)로 잇는 토막들이다. 원점의 y가 처음 높이다
FLYBEND = (-8.0, 21.0, -35.1)  # 반지름 6, 각 180 -> 282.84, 높이 21 -> 17
HAIRPIN = (25.0, 22.2, 8.0)  # 층계참 z 4.5부터, 반지름 5로 돌아 z 0까지
YARDBEND = (-6.0, 30.0, -10.39)  # 반지름 8, 각 120 -> 180
WEIR, LEDGE, FRONT = 1.2, 4.0, -0.22  # 보와 턱의 높이, 발치의 가운데에서 낯까지
STAIR = (4.5, 2.2, 10)  # 길이, 높이, 단
DOOR = (6.0, 1.7, 3.15, 16.0, 1.4)  # 문벽의 반폭, 문의 반폭과 높이, 꼭대기, 두께. 원점은 (-14, 30, 4.6)
YARD = (-5.5, 3.0, -14.0, 12.0)  # 마당의 네 끝. 성문의 원점에서 z만 4.6 앞이다
PIER = (1.7, 2.5, 2.4, 8.5)  # 문기둥의 안쪽 x, 앞으로 나온 길이, 물통 동쪽에 위로 이은 토막의 안쪽 x와 꼭대기
TROUGH = (-5.6, 2.4, 4.40, 2.0, 0.3)  # 물통의 x, 앞턱의 윗면, 앞으로 나온 길이, 턱의 두께
HUB = (0.0, 4.35, -0.7)  # 문에서 본 높은 바퀴의 굴대
FRAME = (8.5, -2.3)  # 바퀴를 받친 참나무 틀의 가로대 높이와 z
PASSAGE = (7.4, 7.0)  # 문 안의 막다른 벽의 z와 천장의 높이
WHEEL = 0.9  # 바퀴의 반지름
GREAT = (-0.02, 1.36, 20)  # 큰 돌짐승의 입의 y와 z(벽에서 나온 길이), 머리를 숙인 각
STAND = (-0.24, 0.62, 0.36, 0.96)  # 낮은 바퀴를 받친 돌기둥의 x와 z. 바퀴에서 쟀다. 길은 x -0.2에서 끝난다
BOARD = (1.3, 1.0, 0.12)  # 물막이판

v.SLOTS[:] = ["Hewn", "Mossy", "Rubble", "Oak", "Dark", "Iron", "Bark"]
v.PLACE["MI_Modular_Fence_ufflaitdw_2K"] = ("Oak", None)  # 통나무의 본. 결은 `wood`가 다시 입힌다
SCALE = {"Hewn": 1.25, "Mossy": 1.25, "Rubble": 3.0}  # 돌 그림 한 장의 실제 크기
dice = np.random.default_rng(20)


def spot(r, a, y=0.0):
    a = np.radians(a)
    return np.stack(np.broadcast_arrays(r * np.cos(a), y, -r * np.sin(a)), -1)


def walk(line, a):
    return np.interp(a, *zip(*line))


# --- 돌 --------------------------------------------------------------------------

def cloudy(p, f, seed):
    """자리마다의 잡음, -1..1."""
    x, y, z = np.moveaxis(p, -1, 0)
    return noise(x * f + 0.71 * z * f + 9, y * f - 0.53 * z * f + 0.31 * x * f + 9, seed)


def skinned(m, slot, tile=None, turn=True):
    """돌 그림을 실제 크기로 여섯 쪽에서 입힌다. 돌마다 그림의 다른 데를 쓴다."""
    tile = tile or SCALE[slot]
    n = np.abs(np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0])).argmax(1)
    u = np.empty((len(m.p), 3, 2))
    shift, flip = dice.random((3, 2)), turn and dice.random() < 0.5
    for k, (a, b) in enumerate(((2, 1), (0, 2), (0, 1))):
        pick = n == k
        u[pick] = m.p[pick][..., [b, a] if flip else [a, b]] * (1, -1) / tile + shift[k]
    return Mesh(m.p, m.n, u, v.SLOTS.index(slot), m.c)


def stone(w, h, d, tris=70, wear=0.03, chip=0.09, chips=5, slot=None, open_=None):
    """손으로 다듬은 뒤 오래 닳은 돌 하나. 가운데가 원점이다. 모서리마다 다르게 떨어져 나갔다. `open_`은 보이지 않아 버리는 쪽의 (축, 부호)다."""
    seed = int(dice.integers(1 << 30))
    half = np.array((w, h, d)) / 2
    m = v.refine(block(w, h, d), max(0.09, min(w, h, d) * 0.45, (w * h * d) ** (1 / 3) * 0.24) / 3)  # 나무는 세 배 성기게 가른다
    p = m.p
    bite = np.minimum(wear * (1 + 0.8 * cloudy(p, 2.3, seed)), min(half) * 0.8)[..., None]
    core = np.clip(p, bite - half, half - bite)
    out = p - core
    p = core + out * np.minimum(1, bite / np.maximum(np.linalg.norm(out, axis=2, keepdims=True), 1e-9))
    wobble = cloudy(p, 6.5, seed + 1)
    for _ in range(chips):
        n = np.array([dice.choice((-1, 1)) * dice.uniform(0.4, 1) for _ in range(3)])
        if dice.random() < 0.65:  # 모서리를 따라 길게 떨어진 자리
            n[dice.integers(3)] *= dice.uniform(0.0, 0.25)
        n /= np.linalg.norm(n)
        over = p @ n - (np.abs(n) @ half - chip * dice.uniform(0.15, 1.0) ** 1.5) + 0.015 * wobble
        p = p - np.maximum(over, 0)[..., None] * n
    way = (p / half) ** 7
    way /= np.maximum(np.linalg.norm(way, axis=2, keepdims=True), 1e-9)
    p = p + np.stack([cloudy(p, 0.9, seed + k) for k in (3, 4, 5)], 2) * np.minimum(half * 0.14, 0.035)  # 반듯하지 않은 귀
    p = p + way * (0.010 * cloudy(p, 2.6, seed + 2) + 0.006 * wobble - 0.008)[..., None]
    if open_:
        axis, sign = open_
        keep = (m.p[..., axis] * sign).min(1) < half[axis] - 1e-6
        p, m = p[keep], m[keep]
    m = smooth(Mesh(p, m.n, m.u, m.m), 38, tris)
    slot = slot or ("Mossy" if dice.random() < 0.18 else "Hewn")
    warm = dice.normal(0, 0.03)
    return skinned(m, slot).tint(*(dice.uniform(0.56, 1.0) * np.array((1 + warm, 1, 1 - warm))))


def set_(m, at, right, up=(0, 1, 0)):
    """돌의 x를 `right`로, y를 `up`으로 눕혀 `at`에 놓는다."""
    x = np.asarray(right, float) / np.linalg.norm(right)
    y = np.asarray(up, float) - x * (x @ np.asarray(up, float))
    y /= np.linalg.norm(y)
    return m.turn(np.stack([x, y, np.cross(x, y)], 1), at)


def split(total, low, high):
    """길이를 고르지 않은 토막으로 나눈 자리들."""
    n = max(1, round(total / dice.uniform((2 * low + high) / 3, (low + 2 * high) / 3)))
    w = dice.uniform(low, high, n)
    return np.concatenate([[0], np.cumsum(w / w.sum() * total)])


# --- 세월 ------------------------------------------------------------------------

def shaded(m, far=0.9, rays=28, dark=0.18, ground=None):
    """둘레에 가려 어두운 만큼 정점 색을 누른다."""
    from mathutils import Vector
    from mathutils.bvhtree import BVHTree
    points, tri = np.unique(np.round(m.p.reshape(-1, 3), 4), axis=0, return_inverse=True)
    tree = BVHTree.FromPolygons(points.tolist(), tri.reshape(-1, 3).tolist())
    both, index = np.unique(np.round(np.concatenate([m.p, m.n], 2).reshape(-1, 6), 2), axis=0, return_inverse=True)
    k = np.arange(rays) + 0.5  # 반구에 고루, 가운데로 갈수록 촘촘하게
    r, q = np.sqrt(k / rays), k * 2.399963
    local = np.stack([r * np.cos(q), r * np.sin(q), np.sqrt(1 - k / rays)], 1)
    open_ = np.empty(len(both))
    for i, row in enumerate(both):
        n = row[3:] / max(np.linalg.norm(row[3:]), 1e-9)
        a = np.cross(n, (0.31, 0.90, 0.29) if abs(n[1]) < 0.8 else (1, 0, 0))
        a /= np.linalg.norm(a)
        ways = local @ np.stack([a, np.cross(n, a), n])
        at = Vector(row[:3] + n * 0.02)
        seen = 0.0
        for d in ways:
            hit = tree.ray_cast(at, Vector(d), far)[3]
            if hit is None and ground is not None and d[1] < 0 and (ground - row[1]) / d[1] < far:
                hit = max((ground - row[1]) / d[1], 0)
            seen += 1 if hit is None else (hit / far) ** 1.5
        open_[i] = seen / rays
    tone = dark + (1 - dark) * np.clip(open_ * 1.12, 0, 1) ** 1.25
    m.c = m.c * tone[index].reshape(-1, 3)[..., None]
    return m


def blend(m, k, rgb):
    m.c = m.c * (1 + (np.array(rgb) - 1) * np.clip(k, 0, 1)[..., None])


def aged(m, seed, moss=0.8, streak=0.6, wet=None, **shade):
    """그늘, 흘러내린 물때, 윗면의 이끼. `wet`은 물이 지나는 만큼(0..1)을 정점마다 준다."""
    m = shaded(m, **shade)
    x, y, z = np.moveaxis(m.p, 2, 0)
    up = m.n[..., 1]
    along = x * 0.9 + z * 1.1
    wide = noise(along * 0.33 + 11, y * 0.33 + 0.2 * (x - z), seed)
    blend(m, 0.5 + 0.5 * wide, (0.80, 0.81, 0.80))
    side = 1 - ease(0.3, 0.7, np.abs(up))
    run = 0.6 * noise(along * 2.1, y * 0.16, seed + 1) + 0.5 * noise(along * 5.3, y * 0.3, seed + 2)
    blend(m, ease(0.05, 0.75, run) * side * streak, (0.40, 0.40, 0.37))
    blend(m, ease(0.35, 0.9, -run) * side * streak * 0.5, (1.18, 1.17, 1.12))  # 석회가 흘러 굳은 자국
    green = ease(-0.05, 0.6, 0.7 * noise(along * 0.9, (x - z) * 0.9 + y, seed + 3) + 0.4 * noise(along * 3.1, y * 3.1 + x, seed + 4))
    blend(m, green * (ease(0.3, 0.85, up) + 0.25 * side) * moss, (0.66, 0.78, 0.40))
    if wet is not None:
        blend(m, wet, (0.42, 0.45, 0.42))
    m.c = np.clip(m.c, 0, 1)
    return m


# --- 빗물길 ----------------------------------------------------------------------

def bed(z):
    """물이 파낸 길의 바닥. 가운데가 5cm 깊다."""
    return -0.05 * (1 - np.clip(np.abs(z) / HALF, 0, 1) ** 2)


def lane(length, step, broken=False):
    """길 한 장. 윗면의 가운데가 원점이고 길은 +x, 둥근 바깥이 +z다. +z로 갈수록 `step`만큼 부챗살로 벌어진다."""
    out = []
    ragged = lambda z: length / 2 - (0.28 + 0.5 * abs(noise(np.array(z * 1.3), np.array(4.0), 77)) if broken else 0)
    fan = lambda m: Mesh(np.stack([m.p[..., 0] * (1 + step * m.p[..., 2] / length), m.p[..., 1], m.p[..., 2]], 2), m.n, m.u, m.m, m.c)

    def put(x0, x1, y0, y1, z0, z1, tris, **more):
        gap = dice.uniform(0.008, 0.022)
        if broken:
            lost = ragged((z0 + z1) / 2)
            if x0 > lost - 0.12:
                return
            if x1 > lost:  # 부러진 돌은 끝이 뭉텅 떨어졌다
                x1, more = max(lost, x0 + 0.25), more | {"chips": 9, "chip": 0.20}
        m = stone(x1 - x0 - gap, y1 - y0, z1 - z0 - gap, tris, **more)
        out.append(fan(m.spin(dice.normal(0, 0.5), "x").spin(dice.normal(0, 0.4), "z").move((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)))
    rows = split(2 * HALF, 0.55, 0.95) - HALF
    for z0, z1 in zip(rows, rows[1:]):
        x = split(length, 0.8, 1.7) - length / 2
        for x0, x1 in zip(x, x[1:]):
            top = float(bed((z0 + z1) / 2)) + dice.uniform(-0.018, 0.012)
            put(x0, x1, top - 0.24, top, z0, z1, 96, wear=0.028, chip=0.12, chips=8, slot="Mossy" if min(abs(z0), abs(z1)) > 1.3 and dice.random() < 0.4 else "Hewn", open_=None if broken else (1, -1))
    for s in (-1, 1):
        for y0, y1, inset, tris in ((-0.12, RISE, 0.0, 110), (-THICK, -0.12, 0.05, 60)):
            x = split(length, 0.65, 1.25) - length / 2
            for x0, x1 in zip(x, x[1:]):
                z = s * (HALF + LIP / 2 - inset / 2)
                deep = LIP - inset if y0 > -0.2 else 0.5
                z -= s * (deep - LIP) / 2 if y0 < -0.2 else 0
                drop = dice.uniform(0, 0.035)
                put(x0, x1, y0, y1 - drop, z - deep / 2, z + deep / 2, tris, wear=0.035, chip=0.17, chips=8)
    n = 7 if not broken else 5  # 돌 틈으로 보이는 속과 밑면
    end = length / 2 if not broken else length / 2 - 0.75
    flat = lambda y, up: skinned(fan(join([quads([(x0, y, z0), (x0, y, z1), (x1, y, z1), (x1, y, z0)][::up], [(0, 1, 2, 3)], "Rubble") for x0, x1 in zip(np.linspace(-length / 2, end, n)[:-1], np.linspace(-length / 2, end, n)[1:]) for z0, z1 in ((-2.6, -1.3), (-1.3, 0), (0, 1.3), (1.3, 2.6))])), "Rubble", turn=False)
    out += [Mesh(*(getattr(flat(-0.075, 1).tint(0.62), k) for k in "pnu"), v.SLOTS.index("Mossy"), np.full((n * 8 - 8, 3, 3), 0.62)), flat(-THICK + 0.03, -1).tint(0.8)]
    if broken:
        out.append(quads([(end, -THICK, -2.6), (end, -0.1, -2.6), (end, -0.1, 2.6), (end, -THICK, 2.6)], [(0, 1, 2, 3)], "Rubble", [(0, 0.2), (0, 0), (1.7, 0), (1.7, 0.2)]).tint(0.5))
        for _ in range(26):  # 끊긴 속의 막돌
            z = dice.uniform(-2.5, 2.5)
            w = dice.uniform(0.16, 0.42)
            out.append(stone(w, w * 0.7, w * 0.85, 30, 0.05, 0.12).spin(dice.uniform(0, 360)).spin(dice.normal(0, 16), "z").move(end + dice.uniform(-0.05, 0.28) * (1 - abs(z) / 5), dice.uniform(-0.62, -0.2), z))
    m = join(out)
    z = m.p[..., 2]
    soak = (1 - ease(1.2, 2.5, np.abs(z))) * ease(0.3, 0.8, m.n[..., 1]) * (0.75 + 0.25 * noise(0 * z, z * 2.4, 5))
    return aged(m, 40 + broken, wet=soak * 0.55 + 0.35 * ease(-0.05, 0.12, 0.12 - m.p[..., 1]) * (np.abs(z) < HALF), streak=0.8, far=0.6)


# --- 이무깃돌 --------------------------------------------------------------------

def solid_noise(p, f, seed):
    """공간의 잡음, -1..1."""
    table = np.random.default_rng(seed).uniform(-1, 1, (32, 32, 32)).astype("f4")
    q = p * f + 16
    i = np.floor(q).astype(int)
    t = q - i
    t = t * t * (3 - 2 * t)
    out = 0
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1):
                w = (t[..., 0] if a else 1 - t[..., 0]) * (t[..., 1] if b else 1 - t[..., 1]) * (t[..., 2] if c else 1 - t[..., 2])
                out = out + w * table[(i[..., 0] + a) % 32, (i[..., 1] + b) % 32, (i[..., 2] + c) % 32]
    return out


def tools(s):
    """점들 `s`에서 재는 거리의 연장들."""
    def ball(at, r, q=s):
        r = np.asarray(r, float) * np.ones(3)
        k = np.linalg.norm((q - at) / r, axis=-1)
        return (k - 1) * r.min() if np.ptp(r) else (k - 1) * r[0]

    def limb(*nodes, wide=1.0, q=s):
        """마디 (자리, 굵기)를 잇는다. `wide`는 x쪽으로 넓힌 만큼이다."""
        out = 1e9
        for (a, ra), (b, rb) in zip(nodes, nodes[1:]):
            a, b = np.array(a, "f4"), np.array(b, "f4")
            t = np.clip(((q - a) @ (b - a)) / ((b - a) @ (b - a)), 0, 1)
            d = q - a - t[..., None] * (b - a)
            if wide != 1:
                d = d / np.array((wide, 1, 1), "f4")
            out = np.minimum(out, np.linalg.norm(d, axis=-1) - ra - (rb - ra) * t)
        return out

    def slab_(at, half, r):
        d = np.abs(s - np.array(at, "f4")) - np.array(half, "f4") + r
        return np.linalg.norm(np.maximum(d, 0), axis=-1) + np.minimum(d.max(-1), 0) - r

    def sheet(a, b, c, r):
        """세모난 얇은 막."""
        a, b, c = (np.array(t, "f4") for t in (a, b, c))
        n = np.cross(b - a, c - a)
        n /= np.linalg.norm(n)
        h = (s - a) @ n
        f = s - h[..., None] * n
        edge = np.maximum.reduce([-((f - t) @ np.cross(n, u - t) / np.linalg.norm(u - t)) for t, u in ((a, b), (b, c), (c, a))])
        return np.maximum(np.abs(h) - r, edge - 0.01)
    add = lambda a, b, k=0.05: np.minimum(a, b) - np.maximum(k - np.abs(a - b), 0) ** 2 / (4 * k)
    cut = lambda a, b, k=0.03: -add(-a, b, k)

    return ball, limb, slab_, sheet, add, cut


def head_(s):
    """짐승의 머리. +z를 보고, 입은 (0, 0.16, 2.56)에 있다."""
    ball, limb, _, _, add, cut = tools(s)
    # 머리: 넓은 이마, 주름진 주둥이, 벌린 턱
    head = ball((0, 0.40, 2.00), (0.245, 0.20, 0.27))
    head = add(head, limb(((0, 0.41, 2.08), 0.165), ((0, 0.385, 2.34), 0.135), ((0, 0.375, 2.50), 0.112), wide=1.35), 0.06)
    head = add(head, limb(((0, 0.44, 2.52), 0.070), ((0, 0.385, 2.575), 0.055), wide=1.9), 0.05)  # 코
    head = add(head, limb(((0.15, 0.27, 1.92), 0.10), ((0.17, 0.12, 2.06), 0.085), ((0.115, 0.00, 2.38), 0.070), ((0, -0.02, 2.49), 0.066)), 0.05)  # 아래턱
    head = add(head, limb(((0, 0.10, 1.95), 0.11), ((0, 0.01, 2.42), 0.055), wide=1.5), 0.04)
    head = add(head, limb(((0.04, 0.545, 2.24), 0.050), ((0.13, 0.575, 2.17), 0.058), ((0.235, 0.52, 2.03), 0.040)), 0.03)  # 눈두덩
    head = add(head, limb(((0.20, 0.36, 2.10), 0.070), ((0.235, 0.33, 1.90), 0.060)), 0.05)  # 볼
    head = cut(head, ball((0.155, 0.47, 2.225), (0.062, 0.050, 0.060)), 0.02)
    head = add(head, ball((0.140, 0.468, 2.200), 0.040), 0.008)
    for k in range(4):  # 콧잔등의 주름
        head = cut(head, limb(((0.0, 0.530 - 0.012 * k, 2.28 + 0.055 * k), 0.012), ((0.18, 0.42 - 0.012 * k, 2.24 + 0.06 * k), 0.014)), 0.02)
    head = cut(head, ball((0.075, 0.425, 2.60), 0.030), 0.015)
    # 갈기: 볼 뒤에서 목으로 넘어간 털 뭉치
    for k in range(6):
        q = math.radians(-58 + 27 * k)
        c, h = math.cos(q), math.sin(q)
        head = add(head, limb(((0.20 * c, 0.33 + 0.19 * h, 1.93), 0.070), ((0.30 * c, 0.30 + 0.29 * h, 1.74), 0.058), ((0.31 * c, 0.24 + 0.33 * h, 1.52), 0.022)), 0.028)
    head = add(head, limb(((0.17, 0.56, 1.98), 0.062), ((0.255, 0.70, 1.83), 0.052), ((0.285, 0.78, 1.62), 0.034), ((0.26, 0.79, 1.46), 0.014)), 0.03)  # 뿔
    head = add(head, limb(((0.24, 0.42, 1.94), 0.050), ((0.37, 0.46, 1.80), 0.045), ((0.43, 0.46, 1.66), 0.012)), 0.025)  # 귀
    return head


def mouthed(beast, s):
    """입을 목까지 뚫고 이를 심는다."""
    _, limb, _, _, add, cut = tools(s)
    # 입속: 위아래 턱 사이로 목까지 뚫렸다
    beast = cut(beast, limb(((0, 0.205, 1.86), 0.055), ((0, 0.185, 2.15), 0.095), ((0, 0.165, 2.75), 0.125), wide=1.12), 0.025)
    beast = cut(beast, limb(((0, 0.115, 2.02), 0.050), ((0, 0.055, 2.75), 0.055)), 0.02)  # 혀 자리의 물길
    for a, long, r in ((2.51, 0.085, 0.024), (2.42, 0.05, 0.018), (2.35, 0.045, 0.017), (2.28, 0.04, 0.017)):
        beast = add(beast, limb(((0.115, 0.29, a), r), ((0.108, 0.285 - long, a + 0.005), 0.006)), 0.012)
    for a, long in ((2.47, 0.075), (2.36, 0.045), (2.28, 0.04)):
        beast = add(beast, limb(((0.110, 0.045, a), 0.022), ((0.105, 0.05 + long, a), 0.006)), 0.012)
    return beast


def shell_of(field, lo, cell):
    """거리의 마당에서 0인 겉을 뜬다. 떠 있는 부스러기는 버린다."""
    import openvdb
    grid = openvdb.FloatGrid(1.0)
    grid.copyFromArray(np.asarray(field, "f4"))
    grid.transform = openvdb.createLinearTransform(voxelSize=cell)
    points, face = grid.convertToQuads(0.0)
    points = points + lo
    q = points[face.astype(int)]
    c = np.cross(q[:, 2] - q[:, 0], q[:, 3] - q[:, 1])
    tri = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    if (c * (q.mean(1) - (0, 0, 1))).sum() < 0:
        tri = tri[:, ::-1]
    m = Mesh(tri, np.zeros_like(tri), np.zeros((len(tri), 3, 2)), 0)
    label = v.pieces(m)
    return m[label == np.bincount(label).argmax()]


def gargoyle():
    """벽에서 뻗은 돌짐승. +z가 바깥이고, 등의 골을 탄 물이 목을 지나 벌린 입으로 나온다. 물이 떨어지는 자리는 (0, 0.16, 2.56)이다."""
    cell = 0.0135
    lo, hi = np.array((-0.80, -0.86, -0.22)), np.array((0.80, 0.98, 2.80))
    axis = [np.arange(a, b, cell) for a, b in zip(lo, hi)]
    p = np.stack(np.meshgrid(*axis, indexing="ij"), -1).astype("f4")
    s = p.copy()
    s[..., 0] = np.abs(s[..., 0])  # 두 옆이 같은 짐승

    ball, limb, slab_, sheet, add, cut = tools(s)
    x, y, z = np.moveaxis(s, -1, 0)
    # 몸: 엉덩이에서 가슴과 목까지 앞으로 뻗었다
    body = limb(((0, 0.00, -0.1), 0.33), ((0, 0.02, 0.35), 0.35), ((0, 0.06, 0.75), 0.29), ((0, 0.04, 1.12), 0.33))
    body = add(body, limb(((0, 0.10, 1.15), 0.29), ((0, 0.24, 1.55), 0.215), ((0, 0.35, 1.92), 0.20)), 0.12)
    for k in range(6):  # 갈비
        a = 0.52 + 0.095 * k
        body = add(body, limb(((0.16, 0.27, a), 0.018), ((0.31, 0.06, a + 0.05), 0.030), ((0.24, -0.16, a + 0.11), 0.014)), 0.035)
    # 뒷다리와 앞다리. 발톱이 받침돌의 모서리를 움켜쥐었다
    body = add(body, ball((0.33, -0.10, 0.30), (0.17, 0.29, 0.30)), 0.05)
    body = add(body, limb(((0.37, -0.28, 0.44), 0.10), ((0.40, -0.44, 0.16), 0.075), ((0.40, -0.52, 0.42), 0.07)), 0.03)
    body = add(body, ball((0.29, -0.02, 1.04), (0.16, 0.25, 0.20)), 0.05)
    body = add(body, limb(((0.35, -0.12, 1.02), 0.115), ((0.42, -0.33, 0.80), 0.085), ((0.36, -0.50, 1.10), 0.072)), 0.03)
    for foot, front in ((0.42, 0.40), (1.12, 0.36)):
        for k in (-1, 0, 1):
            body = add(body, limb(((front + 0.055 * k, -0.52, foot), 0.045), ((front + 0.075 * k, -0.50, foot + 0.12), 0.043), ((front + 0.080 * k, -0.60, foot + 0.19), 0.018)), 0.018)
    # 접은 날개: 세 살과 그 사이의 막
    root = (0.27, 0.27, 1.06)
    tips = ((0.40, 0.66, 0.12), (0.52, 0.44, -0.10), (0.52, 0.16, -0.02), (0.46, -0.06, 0.16))
    wing = 1e9
    for a, b in zip(tips, tips[1:]):
        wing = np.minimum(wing, sheet(root, a, b, 0.026))
    for t in tips:
        wing = add(wing, limb((root, 0.055), (tuple((np.array(root) + t) / 2 + (0.035, 0.03, 0)), 0.040), (t, 0.028)), 0.03)
    body = add(body, wing, 0.04)
    head = head_(s)
    beast = add(body, head, 0.05)
    beast = mouthed(beast, s)
    # 등의 물골
    beast = cut(beast, limb(((0, 0.43, -0.4), 0.115), ((0, 0.40, 0.8), 0.105), ((0, 0.46, 1.30), 0.095), ((0, 0.50, 1.62), 0.060), ((0, 0.42, 1.85), 0.050)), 0.03)
    # 받침돌: 벽에 물린 토막과 아래로 접힌 까치발
    base = slab_((0, -0.68, 0.50), (0.52, 0.115, 0.80), 0.025)
    base = add(base, np.maximum(slab_((0, -0.66, 0.2), (0.43, 0.42, 0.9), 0.03), (z - 0.80) * 0.62 + (-(y + 0.72)) * 0.78), 0.03)
    base = np.maximum(base, -(y + 0.845))
    base = np.minimum(base, slab_((0, -0.22, -0.02), (0.56, 0.60, 0.16), 0.03))
    beast = np.minimum(beast, add(base, beast, 0.02))
    # 비바람: 굵게 닳고 잘게 얽었다. 한쪽 뿔과 날개 끝은 부러졌다
    x = p[..., 0]
    snap = lambda at, n, wide: np.minimum((p - np.array(at, "f4")) @ (np.array(n, "f4") / np.linalg.norm(n)) + 0.018 * solid_noise(p, 14, 3), wide - np.linalg.norm(p - np.array(at, "f4"), axis=-1))
    beast = np.maximum(beast, snap((0.275, 0.745, 1.72), (0.1, 0.4, -1), 0.40))
    beast = np.maximum(beast, snap((-0.44, 0.60, 0.16), (-0.6, 1, -0.5), 0.30))
    beast = np.maximum(beast, snap((-0.50, -0.62, 1.24), (-0.7, 0.1, 0.8), 0.25))
    rain = ease(-0.3, 0.8, np.gradient(beast, cell, axis=1))  # 비를 맞는 윗면이 더 닳는다
    beast = beast + 0.010 * solid_noise(p, 5, 4) + (0.004 + 0.006 * rain) * solid_noise(p, 13, 5) + 0.0035 * solid_noise(p, 30, 6) + 0.006 * rain
    # 풍화된 켜
    beast = beast + 0.005 * ease(0.55, 0.95, np.sin((y + 0.12 * z + 0.05 * solid_noise(p, 3, 7)) * 46))

    m = shell_of(beast, lo, cell)
    m = skinned(smooth(m, 62, 10000), "Hewn", 1.0, False)
    x, y, z = np.moveaxis(m.p, 2, 0)
    wet = (1 - ease(0.05, 0.16, np.abs(x))) * np.where(z > 1.9, y < 0.30, (y > 0.2) & (z < 1.75))
    m = aged(m, 60, moss=0.85, streak=0.55, wet=wet * 0.75, far=0.45, rays=40, dark=0.12)
    # 등과 받침돌 위의 이끼
    blend(m, ease(0.25, 0.7, m.n[..., 1]) * ease(-0.05, 0.35, solid_noise(m.p, 3.1, 9) + 0.4 * solid_noise(m.p, 11, 10)) * (z < 2.0), (0.62, 0.74, 0.30))
    return m


def great():
    """물통에 물을 쏟는 큰 돌짐승. 벽의 낯이 z 0이고, 날개를 펴고 턱에 웅크려 아래를 굽어본다. 60m 앞의 정면에서 읽히게 뿔과 날개를 옆으로 벌렸다. 물은 `GREAT`의 입에서 떨어진다."""
    cell = 0.024
    lo, hi = np.array((-1.95, -2.40, -0.30)), np.array((1.95, 1.75, 1.75))
    p = np.stack(np.meshgrid(*[np.arange(a, b, cell) for a, b in zip(lo, hi)], indexing="ij"), -1).astype("f4")
    s = p.copy()
    s[..., 0] = np.abs(s[..., 0])
    ball, limb, slab_, sheet, add, cut = tools(s)
    # 웅크린 몸과 앞다리. 발톱이 턱을 움켜쥐었다
    body = add(ball((0, -0.42, 0.18), (0.66, 0.86, 0.52)), limb(((0, -0.15, 0.25), 0.50), ((0, 0.12, 0.55), 0.40)), 0.15)
    body = add(body, ball((0.62, -0.22, 0.30), (0.34, 0.44, 0.38)), 0.10)
    body = add(body, limb(((0.74, -0.30, 0.36), 0.25), ((1.00, -0.82, 0.52), 0.17), ((0.80, -1.22, 0.62), 0.14)), 0.06)
    for k in (-1, 0, 1):
        body = add(body, limb(((0.80 + 0.14 * k, -1.22, 0.60), 0.090), ((0.80 + 0.17 * k, -1.20, 0.86), 0.085), ((0.80 + 0.18 * k, -1.42, 0.98), 0.030)), 0.035)
    for k in range(5):  # 가슴의 털
        for x in (0.10, 0.32):
            body = add(body, limb(((x, -0.30 - 0.16 * k, 0.66 - 0.05 * k), 0.085), ((x * 1.1, -0.52 - 0.16 * k, 0.70 - 0.06 * k), 0.020)), 0.04)
    # 벽에 펼친 날개
    root, tips = (0.50, 0.22, 0.12), ((1.12, 1.18, 0.10), (1.78, 0.70, 0.16), (1.74, 0.02, 0.14), (1.42, -0.46, 0.10), (0.70, -0.62, 0.06))
    wing = 1e9
    for a, b in zip(tips, tips[1:]):
        wing = np.minimum(wing, sheet(root, a, b, 0.055))
    for t in tips:
        wing = add(wing, limb((root, 0.13), (tuple((np.array(root) + t) / 2 + (0, 0.05, 0.10)), 0.085), (t, 0.050)), 0.05)
    body = add(body, wing, 0.07)
    # 머리는 옆을 보는 짐승의 것을 키우고 숙였다
    c, h = math.cos(math.radians(GREAT[2])), math.sin(math.radians(GREAT[2]))
    down = np.array(((1, 0, 0), (0, c, -h), (0, h, c)), "f4")  # 앞을 보던 +z가 아래로 기운다
    q = (s - np.array((0, *GREAT[:2]), "f4")) @ down.T / 1.9 + np.array((0, 0.16, 2.56), "f4")
    head = head_(q) * 1.9
    head = add(head, limb(((0.36, 0.62, 0.62), 0.15), ((0.78, 0.86, 0.52), 0.125), ((1.02, 1.22, 0.42), 0.085), ((0.98, 1.50, 0.42), 0.030)), 0.06)  # 옆으로 벌린 뿔
    beast = mouthed(add(body, head, 0.10) / 1.9, q) * 1.9
    # 받침: 벽에 물린 두꺼운 턱과 까치발
    x, y, z = np.moveaxis(s, -1, 0)
    base = slab_((0, -1.53, 0.35), (1.22, 0.23, 0.62), 0.05)
    base = np.minimum(base, np.maximum(slab_((0.72, -1.90, 0.2), (0.22, 0.42, 0.62), 0.04), (z - 0.75) * 0.75 - (y + 1.72) * 0.6))
    beast = np.minimum(beast, add(base, beast, 0.03))
    x = p[..., 0]
    snap = lambda at, n, wide: np.minimum((p - np.array(at, "f4")) @ (np.array(n, "f4") / np.linalg.norm(n)) + 0.03 * solid_noise(p, 8, 3), wide - np.linalg.norm(p - np.array(at, "f4"), axis=-1))
    beast = np.maximum(beast, snap((-0.99, 1.28, 0.42), (0.1, 1, 0.1), 0.45))  # 한쪽 뿔과 날개 끝이 부러졌다
    beast = np.maximum(beast, snap((1.62, 0.52, 0.15), (1, 0.55, 0), 0.50))
    rain = ease(-0.3, 0.8, np.gradient(beast, cell, axis=1))
    beast = beast + 0.018 * solid_noise(p, 2.6, 4) + (0.007 + 0.010 * rain) * solid_noise(p, 7, 5) + 0.005 * solid_noise(p, 16, 6) + 0.010 * rain
    m = skinned(smooth(shell_of(beast, lo, cell), 62, 13000), "Hewn", 1.25, False)
    x, y, z = np.moveaxis(m.p, 2, 0)
    q = (m.p - (0, *GREAT[:2])) @ down.T / 1.9 + (0, 0.16, 2.56)
    wet = (1 - ease(0.10, 0.30, np.abs(x))) * (z > 0.6) * (q[..., 1] < 0.30)
    m = aged(m, 62, moss=0.8, streak=0.6, wet=wet * 0.8, far=0.9, rays=40, dark=0.10)
    blend(m, (np.abs(q[..., 0]) < 0.17) * ease(0.02, 0.07, 0.31 - q[..., 1]) * ease(0.0, 0.04, q[..., 1] - 0.03) * (q[..., 2] > 1.8) * (q[..., 2] < 2.54), (0.35, 0.36, 0.35))  # 입속은 멀리서도 검다
    blend(m, ease(0.25, 0.7, m.n[..., 1]) * ease(-0.05, 0.35, solid_noise(m.p, 1.7, 9) + 0.4 * solid_noise(m.p, 6, 10)), (0.62, 0.74, 0.30))
    return m


# --- 벽 --------------------------------------------------------------------------

def arc(r, a0, a1, cx=0.0, cz=0.0):
    """각이 커지는 쪽으로 도는 둥근 벽의 길. 바깥에서 볼 때 `masonry`가 바라는 차례다."""
    n = max(2, round(abs(math.radians(a1 - a0)) * r / v.STONE))
    way = spot(1.0, np.linspace(a0, a1, n + 1))[:, [0, 2]]
    return way * r + (cx, cz), way


def chain(*paths):
    """끝이 맞닿은 길들을 잇는다."""
    points, ways = [paths[0][0]], [paths[0][1]]
    for p, w in paths[1:]:
        points.append(p[1:])
        ways.append(w[1:])
    return np.concatenate(points), np.concatenate(ways)


def run(path):
    return np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path[0], axis=0), axis=1))])


def facing(path, base, top, keep, fine=lambda s, y: True, clear=lambda s, y: True, breaks=(), course=(0.24, 0.68), long=(0.36, 1.55), out=(0.008, 0.045)):
    """막돌 벽에 덧입힌 다듬은 겉돌. `keep(s, y)`이 아닌 데는 떨어져 나가 한 뼘 안의 막돌이 드러났다. `top(s)`은 벽의 높이, `fine`인 데는 겉을 더 잘게 뜬다.

    `clear`가 아닌 데(창, 홍예)는 아무것도 두지 않는다. 돌은 꺾인 귀와 `breaks`를 넘지 않는다."""
    at = run(path)
    place = lambda s, y, o: np.stack([np.interp(s, at, path[0][:, 0]) + np.interp(s, at, path[1][:, 0]) * o, y, np.interp(s, at, path[0][:, 1]) + np.interp(s, at, path[1][:, 1]) * o], -1)
    way = path[1] / np.linalg.norm(path[1], axis=1, keepdims=True)
    folds = sorted([0, *(at[k] for k in range(1, len(at) - 1) if way[k - 1] @ way[k + 1] < 0.8 and np.linalg.norm(path[1][k]) > 1.01), *breaks, at[-1]])
    folds = [a for a, b in zip(folds, folds[1:] + [1e9]) if b - a > 0.05]
    # 먼저 자리를 나누고, 홀로 붙은 돌은 떼어 낸다
    cells, y0 = [], base
    while y0 < max(top(s) for s in at):
        y1 = y0 + dice.uniform(*course)
        for f0, f1 in zip(folds, folds[1:]):
            joints = f0 + split(f1 - f0, *long)
            for s0, s1 in zip(joints, joints[1:]):
                y = (y0 + dice.uniform(0.4, 0.6) * (y1 - y0),) if y1 - y0 > 0.48 and dice.random() < 0.16 else ()  # 얇은 돌 두 장을 포갠 데
                cells += [(s0, s1, a, b) for a, b in zip((y0, *y), (*y, y1))]
        y0 = y1
    cells = np.array([c for c in cells if clear((c[0] + c[1]) / 2, (c[2] + c[3]) / 2) and c[2] < top((c[0] + c[1]) / 2)])
    whole = np.array([b < min(top(s0), top(s1)) and keep((s0 + s1) / 2, (a + b) / 2) and dice.random() > 0.03 for s0, s1, a, b in cells])
    s0, s1, a, b = cells.T
    beside = lambda i: (np.minimum(s1, s1[i]) - np.maximum(s0, s0[i]) > -0.01) & (np.minimum(b, b[i]) - np.maximum(a, a[i]) > -0.01)
    near_ = [np.flatnonzero(beside(i)) for i in range(len(cells))]
    for _ in range(3):
        whole &= np.array([whole[q].sum() > 3 for q in near_])  # 저 말고 셋은 맞닿아야 벽에 남는다
    p, uv, slot, shade = [], [], [], []

    def add(quads_, s, bent, size, kind, tone):
        shift = dice.random(2) if kind != "Rubble" else 0
        for quad in quads_:
            p.extend(quad + np.array([(0, bent @ ((q[0] - s) / size, 1), 0) for q in quad]))  # 줄눈이 조금씩 기울었다
            uv.extend(shift + np.array((q[0] + q[2], -(q[1] + 0.7 * q[2]))) / SCALE[kind] for q in quad)
        slot.extend([v.SLOTS.index(kind)] * len(quads_) * 2)
        shade.extend([tone] * len(quads_) * 2)
    for i, (s0, s1, y0, y1) in enumerate(cells):
        s, near = (s0 + s1) / 2, fine((s0 + s1) / 2, (y0 + y1) / 2)
        if not whole[i]:  # 빠진 자리: 모르타르에 박힌 막돌이 울퉁불퉁하다
            nx, ny = max(1, round((s1 - s0) / 0.36)), max(1, round((y1 - y0) / 0.32))
            x, y = np.meshgrid(np.linspace(s0, s1, nx + 1), np.linspace(y0, y1, ny + 1), indexing="ij")
            y = np.minimum(y, [[top(k)] for k in x[:, 0]])
            o = -0.075 + 0.045 * noise(x * 2.3 + 5, y * 2.3 + 5, 303)
            g = np.stack([x, y, o], -1)
            for j in range(nx):
                for k in range(ny):
                    c = [g[j, k], g[j + 1, k], g[j + 1, k + 1], g[j, k + 1]]
                    m = np.mean(c, 0) + (dice.normal(0, 0.03), dice.normal(0, 0.03), dice.uniform(0.02, 0.085))
                    add([(c[q], c[(q + 1) % 4], m, m) for q in range(4)] if near else [c], s, np.zeros(2), 1, "Rubble", dice.uniform(0.52, 0.86) * np.ones(3))
            continue
        nx, ny = (max(2, round((s1 - s0) / 0.32)), 2) if near else (1, 1)
        gap, soft, deep = dice.uniform(0.003, 0.010), dice.uniform(0.012, 0.034), dice.uniform(*out)
        a, b = np.meshgrid(np.linspace(0, 1, nx + 1), np.linspace(0, 1, ny + 1), indexing="ij")
        # 앞면은 네 귀가 저마다 다르게 뭉개졌다
        worn = soft * (1 + dice.uniform(0, 1.8, a.shape) * ((a % 1 == 0) & (b % 1 == 0)))
        u = np.clip(s0 + (s1 - s0) * a, s0 + gap + worn, s1 - gap - worn)
        w = np.clip(y0 + (y1 - y0) * b, y0 + gap + worn, y1 - gap - worn)
        rim = (a % 1 == 0) | (b % 1 == 0)
        front = np.stack([u, w, deep + dice.normal(0, 0.007, a.shape) - rim * dice.uniform(0, 0.020, a.shape)], -1)
        back = np.stack([s0 + gap + (s1 - s0 - 2 * gap) * a, y0 + gap + (y1 - y0 - 2 * gap) * b, np.full(a.shape, -0.11)], -1)
        for e, side in ((s0, 0), (s1, 1)):  # 이웃을 잃은 쪽은 깨져서 짧고 들쭉날쭉하다
            q = near_[i]
            q = q[np.abs((cells[q, 1] if side == 0 else cells[q, 0]) - e) < 0.01]
            if len(q) and not whole[q].all():
                torn = (a == side) * dice.uniform(0.02, min(0.26, 0.4 * (s1 - s0)), a.shape) * (1 - 2 * side)
                front[..., 0] += torn
                back[..., 0] += torn * 0.7
                front[..., 2] -= (a == side) * dice.uniform(0.0, 0.05, a.shape)
        faces = [(front[i, j], front[i + 1, j], front[i + 1, j + 1], front[i, j + 1]) for i in range(nx) for j in range(ny)]
        ring = [(i, 0) for i in range(nx)] + [(nx, j) for j in range(ny)] + [(i, ny) for i in range(nx, 0, -1)] + [(0, j) for j in range(ny, 0, -1)]
        faces += [(back[c], back[d], front[d], front[c]) for c, d in zip(ring, ring[1:] + ring[:1])]
        if dice.random() < 0.8:  # 줄눈에 남은 모르타르
            o = deep - dice.uniform(0.018, 0.045)
            add([[np.array((k, h, o)) for k, h in ((s0, y0), (s1, y0), (s1, y1), (s0, y1))]], s, np.zeros(2), 1, "Rubble", dice.uniform(0.70, 0.95) * np.ones(3))
        warm = dice.normal(0, 0.03)
        add(faces, s, np.array((dice.normal(0, 0.022), dice.normal(0, 0.010))), s1 - s0, "Mossy" if dice.random() < 0.13 else "Hewn", dice.uniform(0.56, 0.92) * np.array((1 + warm, 1, 1 - warm)))
    p = np.array(p)
    p[:, 1] += 0.07 * noise(p[:, 0] * 0.22 + 5, p[:, 1] * 0.12 + 5, 301) + 0.02 * noise(p[:, 0] * 0.9, p[:, 1] * 0.4, 302)  # 벽이 내려앉아 단이 물결친다
    m = quads(place(p[:, 0], p[:, 1], p[:, 2]), [(k, k + 1, k + 2, k + 3) for k in range(0, len(p), 4)], "Hewn", uv)
    m.m, m.c = np.array(slot), np.repeat(np.array(shade)[:, None], 3, 1)
    return smooth(m, 34)


def patchy(seed, share, tall=0.35):
    """겉돌이 남은 자리. `share`가 클수록 많이 남았다."""
    return lambda s, y: 0.75 * noise(np.array(s * 0.17 + 7), np.array(y * tall + 5), seed) + 0.35 * noise(np.array(s * 0.6), np.array(y * 0.8), seed + 1) + dice.normal(0, 0.10) < share


def wedge(m, r):
    """홍예돌. 안쪽(-y)이 좁다. `r`은 홍예의 가운데에서 돌의 가운데까지다."""
    m.p[..., 0] *= 1 + m.p[..., 1] / r
    return m


def framed(path, s, y, half, high, tris=44):
    """창의 테. 문설주의 돌은 길고 짧은 것이 번갈고 위는 반원의 홍예다."""
    at = run(path)
    spot_ = lambda d, up, o: np.array((np.interp(s + d, at, path[0][:, 0]), up, np.interp(s + d, at, path[0][:, 1]))) + way * o
    w = np.array([np.interp(s, at, path[1][:, k]) for k in (0, 1)])
    way = np.array((w[0], 0, w[1])) / np.linalg.norm(w)
    right = np.cross((0, 1, 0), way)
    out = [set_(stone(2 * half + 0.75, 0.24, 0.62, tris), spot_(0, y - 0.10, -0.17), right)]
    for side in (-1, 1):
        up = y
        k = 0
        while up < y + high - 0.1:
            tall = min(dice.uniform(0.34, 0.46), y + high - up)
            wide = 0.52 if k % 2 else 0.34
            out.append(set_(stone(wide, tall - 0.012, 0.60, tris), spot_(side * (half + wide / 2 - 0.05), up + tall / 2, -0.23), right))
            up += tall
            k += 1
    n = max(7, round(math.pi * (half + 0.2) / 0.36) | 1)
    for k in range(n):
        q = math.pi * (k + 0.5) / n
        d = np.array((math.cos(q), math.sin(q)))
        thick = 0.50 if k == n // 2 else 0.44
        middle = d * (half - 0.05 + thick / 2)
        r = np.linalg.norm(middle)
        out.append(set_(wedge(stone(math.pi * r / n - 0.006, thick, 0.62, tris), r), spot_(middle[0], y + high + middle[1], -0.23), right * d[1] - np.array((0, 1, 0)) * d[0], np.cross(way, right * d[1] - np.array((0, 1, 0)) * d[0])))
    return join(out)


def arcade(a, b, top, spring, rise, thick, half, out_, tris=40):
    """두 자리 a와 b(x, z) 사이의 홍예. 홍예돌은 `out_` 쪽 낯에 서고, 속의 둥근 천장과 홍예 위의 벽이 `thick`만큼 안으로 든다. `top`은 (a의, b의) 윗면이다."""
    a, b = np.array((a[0], 0, a[1]), float), np.array((b[0], 0, b[1]), float)
    span = np.linalg.norm(b - a)
    right = (b - a) / span
    out_ = np.array((out_[0], 0, out_[1]), float)
    middle = (a + b) / 2
    radius = (half ** 2 + rise ** 2) / (2 * rise)
    q1 = math.asin(half / radius)
    center = spring + rise - radius
    roof = lambda x: center + math.sqrt(max(radius ** 2 - x * x, 0)) if abs(x) < half else spring
    parts = []
    n = max(7, round(2 * q1 * radius / 0.40) | 1)
    for k in range(n):
        q = -q1 + 2 * q1 * (k + 0.5) / n
        d = np.array((math.sin(q), math.cos(q)))
        up = right * d[0] + np.array((0, d[1], 0))
        deep = 0.46 + (0.08 if k == n // 2 else dice.uniform(-0.03, 0.03))
        at = middle + right * d[0] * (radius + deep / 2) + (0, center + d[1] * (radius + deep / 2), 0) - out_ * 0.24
        parts.append(set_(wedge(stone(2 * q1 * (radius + deep / 2) / n - 0.008, deep, 0.62, tris), radius + deep / 2), at, right * d[1] - np.array((0, d[0], 0)), up))
    x = np.linspace(-half, half, 13)
    points, uv = [], []
    for k in range(12):  # 천장과 홍예 위의 벽
        x0, x1 = x[k], x[k + 1]
        for deep, y0, y1, u in (((0.1, thick), None, None, 0), ((0.06, 0.06), 1, 1, 1)):
            if y0 is None:
                for d0, d1 in zip(np.linspace(deep[0], deep[1], 4)[:-1], np.linspace(deep[0], deep[1], 4)[1:]):
                    points += [middle + right * p + (0, roof(p), 0) - out_ * d for p, d in ((x0, d1), (x1, d1), (x1, d0), (x0, d0))]
                    uv += [(p / 3, d / 3) for p, d in ((x0, d1), (x1, d1), (x1, d0), (x0, d0))]
            else:
                t = lambda p: top[0] + (top[1] - top[0]) * (p / span + 0.5)
                points += [middle + right * p + (0, h, 0) - out_ * 0.06 for p, h in ((x0, roof(x0)), (x1, roof(x1)), (x1, t(x1)), (x0, t(x0)))]
                uv += [(p / 3, -h / 3) for p, h in ((x0, roof(x0)), (x1, roof(x1)), (x1, t(x1)), (x0, t(x0)))]
    m = quads(points, [(k, k + 1, k + 2, k + 3) for k in range(0, len(points), 4)], "Rubble", uv)
    wall = m.n[:, 0] @ out_  # 천장은 아래를, 벽은 바깥을 본다
    back = np.where(np.abs(m.n[:, 0, 1]) > 0.3, m.n[:, 0, 1] > 0, wall < 0)
    for k in "pnu":
        getattr(m, k)[back] = getattr(m, k)[back][:, ::-1] * (-1 if k == "n" else 1)
    return parts + [smooth(m, 30).tint(0.85)]


def quoins(x0, x1, z0, z1, low, high, corners=((0, 0), (1, 0)), tris=34):
    """기둥의 귀돌. 긴 쪽이 번갈아 물린다."""
    out = []
    for i, j in corners:
        y, k = low, i + j
        while y < high - 0.2:
            tall = min(dice.uniform(0.40, 0.56), high - y)
            w, d = (0.78, 0.46) if k % 2 else (0.46, 0.78)
            out.append(stone(w, tall - 0.014, d, tris).move((x0 + w / 2 - 0.05, x1 - w / 2 + 0.05)[i], y + tall / 2, (z0 + d / 2 - 0.05, z1 - d / 2 + 0.05)[j]))
            y += tall
            k += 1
    return out


def core(path, base, top, seed, thick=0.9, inside=60, holes=(), taper=0.0, slope=False):
    """칸마다 `top`까지 쌓은 막돌 속벽. `holes`는 (s0, s1, y0, y1, 2 어두운 창 / 0 뚫린 데)다. `slope`면 꼭대기가 칸으로 층지지 않고 `top`을 따라 비스듬히 허물어졌다."""
    at = run(path)
    s = (at[1:] + at[:-1]) / 2
    high = np.array([max(top(k), top(k - 0.36), top(k + 0.36)) if slope else top(k) for k in s])
    rows = np.ceil((high - base) / v.COURSE).astype(int)
    solid = (np.arange(rows.max())[None] < rows[:, None]).astype(int)
    y = base + (np.arange(rows.max()) + 0.5) * v.COURSE
    for s0, s1, y0, y1, kind in holes:
        solid[np.ix_((s > s0) & (s < s1), (y > y0) & (y < y1))] = kind
    m = v.masonry((path[0] - path[1] * 0.10, path[1]), base, solid, thick, taper, seed, inside, base)  # 겉돌과 막돌이 파묻히지 않게 물러선다
    if slope:
        xz, d = m.p[..., None, [0, 2]] - path[0][:-1], np.diff(path[0], axis=0)
        t = np.clip((xz * d).sum(-1) / (d * d).sum(1), 0, 1)
        i = np.linalg.norm(xz - t[..., None] * d, axis=-1).argmin(-1)
        long = at[i] + np.take_along_axis(t, i[..., None], -1)[..., 0] * np.diff(at)[i]
        fine = np.linspace(0, at[-1], round(at[-1] / 0.12) + 1)
        m.p[..., 1] = np.minimum(m.p[..., 1], np.interp(long, fine, [top(k) for k in fine]))
        m = smooth(m[np.linalg.norm(np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0]), axis=1) > 1e-4], 28)
    return m


def toothed(path, end, base, top, thick, tris=36):
    """벽이 끊긴 끝. 돌마다 다르게 부러져 이처럼 물렸다. `end`는 길의 처음(0)이나 끝(1)이고, `core`는 그 끝에서 한 칸 물러서 있다."""
    at, out, y = run(path), [], base
    s_ = lambda k: at[-1] - k if end else k
    while y < top(s_(0.4)) - 0.12:
        h = dice.uniform(0.32, 0.62)
        lost, half = dice.uniform(0, 0.5) ** 1.3, dice.uniform(0.35, 0.6) * thick
        reach = 0.86 if len(out) // 3 % 2 else dice.uniform(1.05, 1.35)  # 긴 돌과 짧은 돌이 번갈아 벽으로 물린다
        for d0, d1 in ((-0.045, half), (half, thick)):
            a = lost + dice.uniform(-0.05, 0.10) * (lost > 0.1)
            s = s_((a + reach) / 2)
            c, w = (np.array([np.interp(s, at, q[:, k]) for k in (0, 1)]) for q in path)
            c = c - w * (d0 + d1) / 2
            m = stone(reach - a, h - 0.008, d1 - d0 - 0.006, tris, 0.035, 0.16, 7).spin(dice.normal(0, 0.6))
            out.append(set_(m, (c[0], y + h / 2, c[1]), np.cross((0, 1, 0), (w[0], 0, w[1]))))
        s = s_(0.68)  # 틈으로 하늘이 비치지 않게 속을 채운다
        c, w = (np.array([np.interp(s, at, q[:, k]) for k in (0, 1)]) for q in path)
        c = c - w * thick / 2
        out.append(set_(skinned(block(0.42, h + 0.06, thick - 0.16), "Rubble").tint(0.6), (c[0], y + h / 2, c[1]), np.cross((0, 1, 0), (w[0], 0, w[1]))))
        y += h
    return out


def capped(path, top, thick, share=0.85, tris=40, clear=lambda s: True, tilt=True):
    """무너진 꼭대기에 남은 돌. 비탈진 윤곽을 따라 크고 작게 얹혔다."""
    at, out = run(path), []
    for i, s in enumerate((at[1:] + at[:-1]) / 2):
        y = top(s)
        lean = np.clip(math.degrees(math.atan2(top(s + 0.3) - top(s - 0.3), 0.6)), -38, 38) if tilt else 0
        if dice.random() > share or not clear(s):
            continue
        c, w = (path[0][i] + path[0][i + 1]) / 2, path[1][i] / np.linalg.norm(path[1][i])
        deep = 0.06
        while deep < thick - 0.15:
            d = min(dice.uniform(0.38, 0.85), thick - deep + 0.08)
            h = dice.uniform(0.18, 0.55) * (1.5 if dice.random() < 0.08 else 1)
            p = c - w * (deep + d / 2 - 0.06)
            m = stone(dice.uniform(0.35, 1.05), h, d, tris, 0.05, 0.16, 7).spin(dice.normal(0, 12)).spin(0.75 * lean + dice.normal(0, 7), "z")
            out.append(set_(m, (p[0], y + h * dice.uniform(0.0, 0.3), p[1]), np.cross((0, 1, 0), (w[0], 0, w[1]))))
            deep += d
    return out


def shell_low():
    """아래 단의 벽과 길을 받친 홍예. 원점은 O의 높이 12다."""
    out_, in_ = WALL_LOW
    stairs = np.stack([np.full(5, out_), np.linspace(SPUR, 0, 5)], 1), np.tile((1.0, 0.0), (5, 1))
    path = chain(stairs, arc(out_, 0, END))
    angle = lambda s: math.degrees(max(s - SPUR, 0) / out_)
    foot_ = lambda s: walk(WALK_LOW, angle(s)) + STAIR[1] * np.clip((SPUR - s) / STAIR[0], 0, 1) - SHELF
    ragged = lambda s: walk(RIM, angle(s)) - SHELF - 0.25 + 0.35 * float(noise(np.array(s * 0.5), np.array(2.0), 101)) 
    whole, first = run(path)[-1], run(path)[1]
    parts = [core((path[0][1:-1], path[1][1:-1]), 0, lambda s: ragged(s + first), 103, out_ - in_ - 0.15, slope=True)]
    parts += capped(path, ragged, out_ - in_, clear=lambda s: 0.7 < s < whole - 0.7)
    parts += toothed(path, 0, 0, ragged, out_ - in_) + toothed(path, 1, 0, ragged, out_ - in_)
    under = lambda s, y: y < foot_(s) - 0.9
    parts.append(facing(path, 0, ragged, patchy(104, 0.62), lambda s, y: abs(y - foot_(s) - 1.4) < 2.4, lambda s, y: not under(s, y) and 0.8 < s < whole - 0.8, (0.8, whole - 0.8)))
    back = path[0][::-1] - path[1][::-1] * (out_ - in_ + 0.03), -path[1][::-1]  # 위 단에서 건너다보이는 안쪽 낯
    long = run(back)[-1]
    parts.append(facing(back, 6.5, lambda s: ragged((long - s) * out_ / in_), patchy(107, 0.5), lambda s, y: False, lambda s, y: 0.8 < s < long - 0.8, (0.8, long - 0.8), course=(0.42, 0.72), long=(0.7, 1.9)))
    # 길을 받친 기둥과 홍예
    angles = np.linspace(1.5, END - 1.5, 12)
    for k, a in enumerate(angles):
        top = float(min(walk(WALK_LOW, a - 1.5), walk(WALK_LOW, a + 1.5))) - THICK - SHELF
        box = v.line((FOOT - 0.05, 0.65), (FOOT - 0.05, -0.65))
        sides = [v.line((out_ - 0.2, 0.65), (FOOT - 0.05, 0.65)), v.line((FOOT - 0.05, -0.65), (out_ - 0.2, -0.65))]
        whole = join([core(q, 0, lambda s: top, 110 + 5 * k + i, 0.3, 0) for i, q in enumerate([box] + sides)] + quoins(out_, FOOT, -0.65, 0.65, 0, top - 0.02, ((1, 0), (1, 1))))
        whole.p[..., 1] = np.minimum(whole.p[..., 1], top + 0.05)
        parts.append(whole.spin(a))
    for a, b in zip(angles, angles[1:]):
        m = (a + b) / 2
        ends = [float(walk(WALK_LOW, a + 0.9)) - THICK - SHELF + 0.05, float(walk(WALK_LOW, b - 0.9)) - THICK - SHELF + 0.05]
        low = min(ends)
        p, q = spot(FOOT - 0.1, a)[[0, 2]], spot(FOOT - 0.1, b)[[0, 2]]
        w = spot(1.0, m)[[0, 2]]
        parts += arcade(p, q, ends, low - 1.95, 1.35, FOOT - out_ + 0.2, np.linalg.norm(q - p) / 2 - 0.62, w)
    m = join(parts)
    return aged(m, 105, wet=0.7 * ease(0.5, 0.9, np.sin(np.arctan2(-m.p[..., 2], m.p[..., 0]) * 21 + 1)) * (m.p[..., 1] < 7) * ease(-0.2, 0.5, noise(m.p[..., 0], m.p[..., 1] * 0.2, 9)), far=1.6, rays=24, streak=0.7)


def shell_high():
    """위 단의 바깥 낯과 안벽, 굽이의 둥근 토막. 원점은 O의 높이 12다."""
    out_, in_ = WALL_HIGH
    x, z, r, tall = STUB
    low = -8.0
    face = chain(arc(FACE, -5, 120), arc(r + 2 * HALF, 120, 180, x, z))
    deg = lambda s: math.degrees(s / FACE) - 5
    lane_ = lambda s: float(walk(WALK_HIGH, min(deg(s), 120))) - THICK - SHELF
    # 턱에서 두 토막으로 나눈다. 한 칸이 턱에 걸치면 맨 속벽이 턱의 낯 앞으로 나온다
    parts = [core(q, low, lambda s, b=b: lane_(s + b) - 0.02, 121 + k, 0.9, 1) for k, (q, b) in enumerate(((arc(FACE, -5, 60), 0), (chain(arc(FACE, 60, 120), arc(r + 2 * HALF, 120, 180, x, z)), math.radians(65) * FACE)))]
    for m in parts:
        m.p[..., 1] = np.minimum(m.p[..., 1], 30 - SHELF - THICK + 0.05)
    parts.append(facing(face, low, lambda s: lane_(s) - 0.1, patchy(122, 0.60), lambda s, y: y > lane_(s) - 1.5, lambda s, y: y > (6 if deg(s) < 92 else 0), (math.radians(65) * FACE,), course=(0.36, 0.74), long=(0.6, 1.9)))
    at = run(face)
    for s in np.arange(0.6, at[-1] - 0.3, 1.05):  # 길의 테두리를 받친 까치발
        w = np.array([np.interp(s, at, face[1][:, k]) for k in (0, 1)])
        c = np.array([np.interp(s, at, face[0][:, k]) for k in (0, 1)]) + w * 0.12
        parts.append(set_(stone(0.36, 0.44, 0.62, 44, 0.05), (c[0], lane_(s) - 0.24, c[1]), np.cross((0, 1, 0), (w[0], 0, w[1]))))
    wall = arc(out_, -5, 120)
    turn = lambda s: math.degrees(s / out_) - 5
    # 규칙의 꼭대기는 같은 뿔이 되풀이되어, 그 안에서 저마다 다르게 허물었다
    lost = lambda a: 38.0 + 3.2 * float(noise(np.array(a * 0.043 + 3), np.array(2.5), 134)) + 0.8 * float(noise(np.array(a * 0.19), np.array(7.5), 135))
    crown = lambda s: min(CROWN(turn(s)), lost(turn(s))) - SHELF - 0.2 + 0.35 * float(noise(np.array(s * 0.9), np.array(1.5), 125)) - 0.25 * abs(float(noise(np.array(s * 2.2), np.array(4.5), 136)))
    floor_ = lambda s: float(walk(WALK_HIGH, turn(s))) - SHELF
    holes, frames = [], []
    for a, up, half, high, kind in ((12, 3.6, 0.36, 1.7, 2), (30, 3.4, 0.36, 1.7, 2), (46, 6.2, 1.08, 2.3, 0), (76, 3.3, 0.36, 1.6, 2), (91, 3.5, 0.36, 1.6, 2), (110, 3.2, 0.36, 1.6, 2)):
        s = round(math.radians(a + 5) * out_ / v.STONE + (0.5 if half in (1.08,) else 0)) * v.STONE - (0.5 * v.STONE if half in (1.08,) else 0)
        y = floor_(s) + up
        if y + high + half + 0.6 > crown(s):
            continue
        holes.append((s - half - 0.02, s + half + 0.02, y, y + high + half + 0.05, kind))
        frames.append(framed(wall, s, y, half, high))
    clear = lambda s, y: all(not (h[0] - 0.55 < s < h[1] + 0.55 and h[2] - 0.35 < y < h[3] + 0.45) for h in holes)
    base, whole, thick = 23 - SHELF - 1.1, run(wall)[-1], out_ - in_
    first = run(wall)[1]
    parts.append(core((wall[0][1:-1], wall[1][1:-1]), base, lambda s: crown(s + first), 126, thick - 0.15, 80, [(a - first, b - first, *c) for a, b, *c in holes], slope=True))
    ends = 0.8, whole - 0.8
    parts.append(facing(wall, base + 0.2, crown, patchy(127, 0.60), lambda s, y: abs(y - floor_(s) - 1.6) < 2.0, lambda s, y: ends[0] < s < ends[1] and y > floor_(s) - 0.4 and clear(s, y), ends))
    parts += frames + capped(wall, crown, thick, clear=lambda s: 0.7 < s < whole - 0.7)
    parts += toothed(wall, 0, base, crown, thick) + toothed(wall, 1, 21, crown, thick)
    # 곧은 길에서 들여다보이는 탑 속: 안쪽 낯과, 무너진 층이 쌓인 바닥
    inner = wall[0][::-1] - wall[1][::-1] * (thick + 0.03), -wall[1][::-1]
    long = run(inner)[-1]
    parts.append(facing(inner, 4.6, lambda s: crown((long - s) * out_ / in_), patchy(137, 0.42), lambda s, y: False, lambda s, y: 0.8 < s < long - 0.8 and all(not (h[0] - 0.3 < (long - s) * out_ / in_ < h[1] + 0.3 and h[2] - 0.3 < y < h[3] + 0.3) for h in holes), (0.8, long - 0.8), course=(0.45, 0.80), long=(0.8, 2.1)))
    parts += heaped(in_ + 0.25, lambda x, z: 5.6 + 1.2 * noise(x * 0.16 + 9, z * 0.16 + 9, 138) + 0.45 * noise(x * 0.55, z * 0.55, 139) + 0.22 * noise(x * 1.3, z * 1.3, 140) + 2.2 * ease(9, 17, np.hypot(x, z)) - 9 * ease(-2, 15, z - 0.5 * x))
    # 굽이 안쪽의 둥근 토막
    drum = arc(r, 0, 360, x, z)
    rim = lambda s: tall - SHELF - 0.5 + 0.9 * float(noise(np.array(math.cos(s / r) * 1.6 + 5), np.array(math.sin(s / r) * 1.6 + 5), 128))
    parts.append(core(drum, low, rim, 129, 0.9, 5, slope=True))
    parts += capped(drum, rim, 0.9)
    parts.append(facing(drum, 8.0, rim, patchy(130, 0.62), lambda s, y: 17 < y < 21))
    m = join(parts)
    return aged(m, 131, far=1.6, rays=24, streak=0.75)


def heaped(r, height, count=150):
    """둥근 벽 안에 무너져 쌓인 돌무더기."""
    rings, n = np.linspace(0.02, r, 20), 72
    q = TAU * np.arange(n + 1) / n
    x, z = rings[:, None] * np.cos(q), -rings[:, None] * np.sin(q)
    y = height(x, z)
    k = np.arange(x.size).reshape(x.shape)
    faces = np.stack([k[:-1, :-1], k[1:, :-1], k[1:, 1:], k[:-1, 1:]], 2).reshape(-1, 4)
    out = [smooth(quads(np.stack([x, y, z], 2).reshape(-1, 3), [tuple(f) for f in faces], "Mossy", np.stack([x, z], 2).reshape(-1, 2) / 3.7), 60).tint(0.62)]
    for _ in range(count):
        a, d, w = dice.uniform(0, TAU), r * math.sqrt(dice.uniform(0.1, 0.97)), 0.25 + 1.1 * dice.random() ** 2
        px, pz = d * math.cos(a), d * math.sin(a)
        out.append(stone(w, w * dice.uniform(0.4, 0.65), w * dice.uniform(0.6, 1), 26, 0.06, 0.14).spin(dice.uniform(0, 360)).spin(dice.normal(0, 18), "x").move(px, float(height(np.array(px), np.array(pz))) + 0.12 * w, pz))
    return out


def foot():
    """두 단이 올라선 밑동. 위에서만 보이므로 큰 칸으로 쌓았다. 원점은 O의 높이 0이다."""
    n = 300
    q = TAU * np.arange(n) / n
    a = np.degrees(q)
    lost = ease(114, 150, a) * (1 - ease(322, 352, a))  # 두 단이 없는 남서쪽은 무너졌다
    inner = WALL_LOW[0] - 0.8
    profile = [(FOOT + 0.5, FLOOR), (FOOT + 0.3, -8), (FOOT + 0.15, 0), (FOOT, 6), (FOOT, 9.5), (FOOT, SHELF)] + [(r, SHELF) for r in np.linspace(FOOT - 0.6, inner + 0.3, 7)] + [(inner, SHELF), (inner, 9), (inner, 5), (inner, 0), (inner, -8)]
    r, y = (np.repeat(np.array(p)[:, None], n, 1) for p in zip(*profile))
    x, z = np.cos(q) * r, -np.sin(q) * r
    rough = 0.7 * noise(x * 0.16 + 9, z * 0.16 + 9, 141) + 0.22 * noise(x * 0.42 + 9, z * 0.42 + 9, 142)
    y = np.minimum(y, SHELF - 0.04 + 0.03 * rough - lost * np.maximum(0, 2.6 + 3.4 * rough + 1.2 * np.abs(r - 30) / 2.4))
    along = q[None] * FOOT / SCALE["Rubble"]
    down = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(np.array(profile), axis=0).T))])[:, None] / SCALE["Rubble"]
    uv = np.stack(np.broadcast_arrays(np.round(TAU * FOOT / 3) / (TAU * FOOT / 3) * along, down), 2)
    uv = np.concatenate([uv, uv[:, :1] + (np.round(TAU * FOOT / 3), 0)], 1)
    p = np.stack([x, y, z], 2)
    p = np.concatenate([p, p[:, :1]], 1)
    k = np.arange((len(profile)) * (n + 1)).reshape(len(profile), n + 1)
    faces = np.stack([k[:-1, :-1], k[:-1, 1:], k[1:, 1:], k[1:, :-1]], 2).reshape(-1, 4)
    parts = [smooth(quads(p.reshape(-1, 3), [tuple(f) for f in faces], "Rubble", uv.reshape(-1, 2)), 60).tint(0.85)]
    rim = lambda s: float(np.interp(math.degrees(s / FOOT), a, y[4:6].max(0))) - 0.1
    parts.append(facing(arc(FOOT + 0.15, 0, 360), -7, rim, patchy(144, 0.62), lambda s, y: False, course=(0.7, 1.25), long=(1.3, 3.0), out=(0.06, 0.24)))
    # 무너진 쪽에서 들여다보이는 안벽
    way, out_ = arc(inner - 0.05, 0, 360)
    parts.append(facing((way[::-1], -out_[::-1]), -4, lambda s: float(np.interp(360 - math.degrees(s / inner), a, y[12])) - 0.15, patchy(146, 0.66), lambda s, y: False, course=(0.7, 1.25), long=(1.3, 3.0), out=(0.06, 0.24)))
    for _ in range(480):  # 무너진 데에 쌓인 돌
        i, j = dice.integers(4, 13), dice.integers(n)
        if lost[j] < 0.15:
            continue
        w = 0.4 + 1.1 * dice.random() ** 2.2
        parts.append(stone(w, w * dice.uniform(0.45, 0.7), w * dice.uniform(0.6, 1), 24, 0.07, 0.12).spin(dice.uniform(0, 360)).spin(dice.normal(0, 16), "x").move(x[i, j], y[i, j] + 0.1 * w, z[i, j]))
    return aged(join(parts), 145, far=2.0, rays=20, moss=1.0)


def door():
    """물의 장막 뒤의 성문. 원점은 문지방(방의 -14, 30, 4.6)이고 -z를 본다. 두 기둥 위에 물통이 걸렸고 앞턱의 이 빠진 데로 물이 쏟아진다."""
    wide, half, high, tall, thick = DOOR
    inner, out_, east, stub = PIER
    v.COURSE = high / 6
    side_ = PASSAGE[0] + 0.4
    front = v.line((wide, side_), (wide, 0), (half, 0), (-half, 0), (-wide, 0), (-wide, side_))
    rim = lambda s: tall - 0.55 + 0.45 * float(noise(np.array(s * 0.9), np.array(4.0), 151)) + (0.7 if int(s / 0.95) % 2 else 0) - 1.3 * ease(1.0, 4.0, abs(s - side_ - wide) - wide + 3.2) - 5.5 * ease(wide + 0.5, wide + side_, abs(s - side_ - wide))
    low = -2 * v.COURSE
    wide_ = side_ + wide  # 길에서 잰 문의 가운데
    gate = (wide_ - half + 0.01, wide_ + half - 0.01, 0, high, 0)
    lancets = [(wide_ - x, 9.35, 0.35, 1.5) for x in (3.1, 1.2, -0.7)]  # 서쪽(-x)은 큰 돌짐승의 자리다
    holes = [gate] + [(s - w - 0.06, s + w + 0.06, y, y + h + w, 2) for s, y, w, h in lancets]
    parts = [core(front, low, rim, 152, thick, 4, holes)]
    for m in parts:  # 문 위의 인방은 반듯하다
        m.p[..., 1] = np.where((np.abs(m.p[..., 0]) < half + 0.3) & (np.abs(m.p[..., 1] - high) < 0.2), high, m.p[..., 1])
        m.p[..., 1] = np.where((np.abs(m.p[..., 0]) < half + 0.35) & (np.abs(m.p[..., 1]) < 0.25), -0.12, m.p[..., 1])  # 문지방 밑의 속벽이 바닥돌 위로 솟지 않는다
    clear = lambda s, y: all(not (h[0] - 0.5 < s < h[1] + 0.5 and h[2] - 0.35 < y < h[3] + 0.45) for h in holes[1:]) and not (abs(s - wide_) < half + 0.3 and y < high)
    parts.append(facing(front, low, rim, patchy(153, 0.62), lambda s, y: abs(s - wide_) < wide, lambda s, y: clear(s, y) and min(abs(s - side_), abs(s - side_ - 2 * wide)) > 0.6))
    parts += capped(front, lambda s: low + math.ceil((rim(s) - low) / v.COURSE) * v.COURSE - 0.05, thick, 0.95, 56, tilt=False)
    parts += quoins(-wide, wide, -0.09, 2, high, tall - 2.6, ((0, 0), (1, 0)), 44)
    parts += [framed(front, s, y, w, h) for s, y, w, h in lancets]
    for k in range(13):  # 꼭대기의 내쌓기
        parts.append(stone(0.34, 0.42, 0.62, 40, 0.05).move(-wide + 0.45 + k * 0.93, tall - 2.35, -0.14))
    x = -wide
    while x < wide - 0.3:
        w = min(dice.uniform(0.8, 1.3), wide - x)
        parts.append(stone(w - 0.015, 0.26, 0.66, 56).move(x + w / 2, tall - 2.0, -0.18))
        x += w
    # 두 기둥
    for x0, x1, top in ((-wide, -inner, high), (inner, wide, high), (east, wide, stub)):
        base = low if top == high else high
        shaft = v.line((x1, 0.1), (x1, -out_), (x0, -out_), (x0, 0.1))
        body = core(shaft, base, lambda s: top, 160 + round(x0 + top), 0.6, 1)
        body.p[..., 1] = np.minimum(body.p[..., 1], top)
        parts.append(body)
        parts.append(facing(shaft, base, lambda s: top + 0.03, lambda s, y, x0=x0, x1=x1: patchy(161, 0.95)(s + x0 * 3, y), clear=lambda s, y, x0=x0, x1=x1: min(abs(s - out_ - 0.1), abs(s - out_ - 0.1 - x1 + x0)) > 0.75))
        parts += quoins(x0, x1, -out_, 0, base, top, ((0, 0), (1, 0)), 48)
    for k in range(3):  # 이은 토막의 머리
        parts += [stone(1.18, 0.34, 1.28, 60, 0.05, 0.16).move(east + 0.6 + 1.2 * k, stub + 0.10, z) for z in (-0.6, -1.9)]
    for s in (-1, 1):  # 문설주
        y, k = 0, 0
        while y < high - 0.1:
            h = min(dice.uniform(0.42, 0.56), high - y)
            w = 0.62 if k % 2 else 0.40
            parts.append(stone(w, h - 0.012, 0.8, 50).move(s * (half + w / 2 - 0.02), y + h / 2, 0.30))
            y, k = y + h, k + 1
    x = -half - 0.2  # 문의 인방돌
    for w in (1.25, 1.35, 1.2):
        parts.append(stone(w - 0.012, 0.52, 0.9, 80).move(x + w / 2, high + 0.255, 0.34))
        x += w
    # 물통: 바닥, 앞턱, 동쪽 막음. 서쪽 끝은 물막이판의 자리라 트였다
    x0, x1, top, deep, lip = TROUGH
    for a, b in zip((x := split(x1 - x0, 0.9, 1.4) + x0), x[1:]):
        parts.append(stone(b - a - 0.012, 0.25, deep, 90, slot="Mossy" if dice.random() < 0.5 else "Hewn").move((a + b) / 2, high + 0.125, -deep / 2))
    for a, b in ((x0, -4.0), (-4.0, -2.7), (-2.7, -1.5), (-1.5, -0.45), (-0.45, 0.62), (0.62, 1.5), (1.5, x1 + 0.1)):
        notch = 0.16 if abs(a + b) / 2 < 1.5 else 0
        parts.append(stone(b - a - 0.014, top - notch - high, lip + 0.04, 130, 0.045, 0.16, 7).move((a + b) / 2, (top - notch + high) / 2, -deep + lip / 2))
    parts.append(stone(0.35, 0.9, deep - lip, 60).move(x1 - 0.1, high + 0.7, -(deep - lip) / 2))
    # 바퀴를 받친 참나무 틀. 높이 뜬 사람이 물통으로 넘어가지 못하게 막아선 것이기도 하다
    bar, z = FRAME
    posts = (-5.45, -3.7, -inner - 0.25, inner + 0.25)  # 문 위에 매달리지 않고 모두 문기둥의 윗면을 디딘다
    beams = [v.beam((x, high + 0.10, z), (x, bar, z), 0.24, 0.24, up=(0, 0, 1), detail=1) for x in posts]
    beams += [v.beam((-5.75, bar - 0.13, z), (east + 0.4, bar - 0.13, z), 0.26, 0.28, detail=1), v.beam((-5.6, 6.0, z - 0.10), (east + 0.2, 6.0, z - 0.10), 0.14, 0.18)]
    beams += [v.beam((x, 6.9, z - 0.04), (x + s * 1.1, bar - 0.2, z - 0.04), 0.15, 0.15, "Dark") for x, s in ((posts[1], -1), (posts[2], 1), (posts[3], -1))]
    beams += [v.beam((x, bar - 0.13, z), (x, bar - 0.13, 0.15), 0.2, 0.22) for x in (posts[0], *posts[2:])]
    beams += [block(0.27, 0.06, 0.27, "Iron").move(x, bar - 0.45, z) for x in posts]
    beams += [block(0.30, 0.24, 0.30, "Iron").move(x, high + 0.22, z) for x in posts]  # 밑동의 쇠신
    parts += [stone(0.56, 0.20, 0.50, 60, 0.03, 0.10).move(x, high + 0.04, z + 0.03) for x in posts]
    hx, hy, hz = HUB
    beams += [v.beam((-1.05, hy - 0.16, -0.22), (1.05, hy - 0.16, -0.22), 0.16, 0.2), rod((hx, hy, hz + 0.1), (hx, hy, 0.1), 0.035), block(0.16, 0.05, 0.13, "Iron").move(hx, hy + 0.05, -0.22), v.beam((-0.9, hy - 0.16, -0.25), (-0.9, hy - 0.16, 0.2), 0.16, 0.18), v.beam((0.9, hy - 0.16, -0.25), (0.9, hy - 0.16, 0.2), 0.16, 0.18)]
    # 문 안: 두 벽과 천장, 끝을 막은 참나무 문
    end, roof = PASSAGE
    inside = [core(v.line((s * half, a), (s * half, b)), -v.COURSE, lambda q: roof, 170 + s, 0.4, 0) for s, a, b in ((1, thick - 0.1, end + 0.3), (-1, end + 0.3, thick - 0.1))]
    inside.append(core(v.line((half + 0.3, end), (-half - 0.3, end)), -v.COURSE, lambda q: roof, 172, 0.4, 0))
    inside.append(core(v.line((-half - 0.1, thick - 0.05), (half + 0.1, thick - 0.05)), high, lambda q: roof, 174, 0.1, 0))  # 문 위의 속벽
    for m in inside:
        m.p[..., 1] = np.minimum(m.p[..., 1], roof + 0.02)
    z = thick - 0.1
    while z < end:  # 천장의 판석
        d = min(dice.uniform(0.55, 0.9), end - z)
        inside.append(stone(2 * half + 0.3, 0.24, d - 0.02, 60, open_=(1, 1)).move(0, roof + 0.11, z + d / 2))
        z += d
    parts += inside + beams + [leaf(2.3, 2.7).move(0, 0.02, end - 0.10)]
    parts += framed_door(end - 0.05, 1.2, 2.72)
    m = join(parts)
    v.COURSE = 0.56
    x, y, z = np.moveaxis(m.p, 2, 0)
    wet = ease(-2.6, -2.0, -np.abs(x)) * (z < 0.3) * (y < top) * 0.9 + 0.8 * (1 - ease(0.7, 1.6, np.abs(x + 4))) * ease(top - 0.5, top + 6, 13 - np.abs(y - 8)) * (y < 13) * (z < 0.2)
    wet = np.where(np.isin(m.m, [v.SLOTS.index(k) for k in ("Oak", "Dark", "Iron")])[:, None], 0, wet)
    return aged(m, 173, wet=np.clip(wet, 0, 1) * 0.75, far=1.3, rays=24, streak=0.75)


def framed_door(z, half, high):
    """막다른 벽의 문틀."""
    out = []
    for s in (-1, 1):
        y = 0
        while y < high - 0.1:
            h = min(dice.uniform(0.4, 0.6), high - y)
            out.append(stone(0.44, h - 0.012, 0.42, 40).move(s * (half + 0.20), y + h / 2, z))
            y += h
    return out + [stone(2 * half + 0.9, 0.42, 0.46, 60).move(0, high + 0.21, z)]


def leaf(w, h):
    """쇠를 두른 헌 참나무 문짝. 밑의 가운데가 원점이고 -z를 본다."""
    out = []
    for a, b in zip((x := split(w, 0.24, 0.34) - w / 2), x[1:]):
        out.append(v.beam(((a + b) / 2, dice.uniform(0, 0.03), 0), ((a + b) / 2, h - dice.uniform(0, 0.02), 0), b - a - 0.008, 0.08, "Dark" if dice.random() < 0.4 else "Oak", up=(0, 0, 1), detail=0))
    for y in (0.38, h / 2 + 0.05, h - 0.35):
        out.append(block(w - 0.12, 0.10, 0.02, "Iron").move(0.03, y, -0.055))
        out += [v.block(0.04, 0.04, 0.02, "Iron").spin(45, "z").move(x, y, -0.070) for x in np.linspace(-w / 2 + 0.15, w / 2 - 0.12, 8)]
    out.append(v.hoop(0.095, 0.026).move(w / 2 - 0.35, h / 2 - 0.12, -0.075))
    return join(out)


def plaza():
    """성문 앞의 마당. 원점은 바닥 (방의 -14, 30, 0)이고 문 안의 길까지 한 장이다."""
    out = []
    z = -14.0
    while z < 12:
        d = min(dice.uniform(0.65, 1.15), 12 - z)
        west, east = (YARD[0], YARD[1]) if z < 4.6 else (-1.75, 1.75)
        x = split(east - west, 0.7, 1.5) + west
        for a, b in zip(x, x[1:]):
            edge = min(a - west, east - b, z - YARD[2]) < 0.05 and z < 4.6
            if edge and dice.random() < 0.06:  # 가장자리는 몇 장이 떨어져 나갔다
                continue
            c, e = (a + b) / 2, z + d / 2
            top = 0.6 * float(bed(c)) + dice.uniform(-0.016, 0.012)
            near = z > 4.6 or abs(c) < 4
            out.append(stone(b - a - dice.uniform(0.01, 0.025), 0.26, d - dice.uniform(0.01, 0.025), 44 if edge else 32, 0.026, 0.15, 6, open_=None if edge else (1, -1), slot="Mossy" if abs(c) > 2.2 and dice.random() < 0.35 else "Hewn").spin(dice.normal(0, 0.6), "x").spin(dice.normal(0, 0.5), "z").move(c, top - 0.13, e))
        z += d
    bed_ = join([quads([(w, -0.08, a), (w, -0.08, b), (e, -0.08, b), (e, -0.08, a)], [(0, 1, 2, 3)]) for w, e, a, b in ((YARD[0] + 0.1, YARD[1] - 0.1, YARD[2] + 0.1, 4.6), (-1.75, 1.75, 4.6, 12))])
    out.append(skinned(v.refine(bed_, 0.5), "Mossy", turn=False).tint(0.6))
    for (xa, za), (xb, zb) in (((-5.3, -14.0), (-5.3, 2.0)), ((2.8, -9.0), (2.8, 2.0)), ((-5.1, -13.82), (-2.2, -13.82))):  # 테두리 돌
        long = math.hypot(xb - xa, zb - za)
        for a, b in zip((s := split(long, 0.65, 1.25)), s[1:]):
            c = (a + b) / 2 / long
            out.append(set_(stone(b - a - 0.012, RISE + 0.12, LIP, 100, 0.035, 0.15, 8), (xa + (xb - xa) * c, (RISE - 0.12) / 2 - dice.uniform(0, 0.03), za + (zb - za) * c), (xb - xa, 0, zb - za)))
    # 마당과 성문이 함께 올라선 밑동
    deep = -26.0
    wall = v.line((6.0, 12.2), (6.0, 1.9), (YARD[1] - 0.1, 1.9), (YARD[1] - 0.1, YARD[2] + 0.1), (YARD[0] + 0.1, YARD[2] + 0.1), (YARD[0] + 0.1, 1.9), (-6.0, 1.9), (-6.0, 12.2), (6.0, 12.2))
    out.append(core(wall, deep, lambda s: -0.12, 181, 0.6, 0))
    out[-1].p[..., 1] = np.minimum(out[-1].p[..., 1], -0.1)
    corner = 1.9 - YARD[2] - 0.1  # 앞쪽 두 귀에는 큰 귀돌이 물린다
    turns = [10.3 + 3.1 + corner, 10.3 + 3.1 + corner + YARD[1] - YARD[0] - 0.2]
    out.append(facing(wall, -13, lambda s: -0.22, patchy(182, 0.72), lambda s, y: False, lambda s, y: min(abs(s - k) for k in turns) > 0.6, course=(0.36, 0.74), long=(0.6, 1.8)))
    out += quoins(YARD[0] + 0.1, YARD[1] - 0.1, YARD[2] + 0.1, 0, -13, -0.25, ((0, 0), (1, 0)), 40)
    m = join(out)
    x = np.abs(m.p[..., 0])
    return aged(m, 183, wet=(1 - ease(1.3, 2.6, x)) * ease(0.3, 0.8, m.n[..., 1]) * 0.5, far=0.9, rays=20)


# --- 길의 다른 토막 ---------------------------------------------------------------

def track(*legs):
    """(가운데 x, z, 반지름, 각 a -> b)의 굽이와 (x0, z0, x1, z1)의 곧은 길을 이어 촘촘한 점으로 뜬다. 높이는 (y0, y1)로 고르게 변한다."""
    out = []
    for leg, (y0, y1) in legs:
        n = 60
        if len(leg) == 5:
            x, z, r, a, b = leg
            q = spot(r, np.linspace(a, b, n + 1))[:, [0, 2]] + (x, z)
        else:
            q = np.linspace(leg[:2], leg[2:], n + 1)
        q = np.stack([q[:, 0], np.linspace(y0, y1, n + 1), q[:, 1]], 1)
        out.append(q if not out else q[1:])
    return np.concatenate(out)


class Way:
    """길의 가운데 선을 따라 (간 거리 s, 높이 y, 오른쪽으로 z)로 놓은 것을 제자리로 휜다."""
    def __init__(self, p):
        self.at = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p[:, [0, 2]], axis=0), axis=1))])
        d = np.gradient(p[:, [0, 2]], self.at, axis=0)
        self.d = d / np.linalg.norm(d, axis=1, keepdims=True)
        self.p, self.slope = p, np.gradient(p[:, 1], self.at)
        right = np.stack([-self.d[:, 1], self.d[:, 0]], 1)
        self.turn = (np.gradient(right, self.at, axis=0) * self.d).sum(1)

    def of(self, s, values):
        return np.interp(s, self.at, values)

    def stretch(self, s, z):
        """옆으로 z만큼 떨어진 데의 돌이 가운데보다 길어지는 만큼."""
        return 1 + z * self.of(s, self.turn)

    def height(self, s):
        return self.of(s, self.p[:, 1])

    def lay(self, m, s0=0.0, flat=False):
        """x가 길이인 토막을 `s0`에 놓는다. `flat`이면 y는 길의 높이가 아니라 원점에서 잰 것이다."""
        k0 = 1.0 if flat else self.stretch(s0, float((m.p[..., 2].min() + m.p[..., 2].max()) / 2))
        x, y, z = np.moveaxis(m.p, 2, 0)
        s = s0 + x / k0
        dx, dz = self.of(s, self.d[:, 0]), self.of(s, self.d[:, 1])
        g = 0 if flat else self.of(s, self.slope) / k0
        p = np.stack([self.of(s, self.p[:, 0]) - dz * z, y + (0 if flat else self.height(s)), self.of(s, self.p[:, 2]) + dx * z], 2)
        a, up, b = (m.n[..., k] for k in range(3))
        k = self.stretch(s, z) / k0
        a = a / k - up * g / k
        n = np.stack([a * dx - b * dz, up, a * dz + b * dx], 2)
        return Mesh(p, n / np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9), m.u, m.m, m.c)


def wound(way, seed, lips, props=(), deep=0.0, yard=lambda p: False):
    """굽은 길 한 장. 돌이 길을 따라 휘고 비틀려 이음매가 없다. `lips`는 (쪽, 처음, 끝)의 테두리, `props`는 길을 받친 기둥이 선 (처음, 끝)이고 그 사이는 홍예다.

    기둥은 y `deep`까지 내려간다. `yard`인 자리는 앞마당이 깔았으니 비운다."""
    long, out, wets = way.at[-1], [], []

    def put(m, s, wet=0.0):
        out.append(way.lay(m, s))
        wets.append(np.broadcast_to(wet, m.p.shape[:2]))
    center = lambda s, z: (way.of(s, way.p[:, 0]) - way.of(s, way.d[:, 1]) * z, way.of(s, way.p[:, 2]) + way.of(s, way.d[:, 0]) * z)
    pieces = split(long, 3.0, 5.0)
    for a, b in zip(pieces, pieces[1:]):
        rows = split(2 * HALF, 0.55, 0.95) - HALF
        for z0, z1 in zip(rows, rows[1:]):
            c = (z0 + z1) / 2
            x = split((b - a) * way.stretch((a + b) / 2, c), 0.7, 1.45)
            x = a + x / x[-1] * (b - a)
            for x0, x1 in zip(x, x[1:]):
                s = (x0 + x1) / 2
                if yard(center(s, c)):
                    continue
                gap = dice.uniform(0.008, 0.020)
                top = float(bed(c)) + dice.uniform(-0.016, 0.012)
                m = stone((x1 - x0) * way.stretch(s, c) - gap, 0.24, z1 - z0 - gap, 80, wear=0.028, chip=0.12, chips=8, slot="Mossy" if abs(c) > 1.5 and dice.random() < 0.4 else "Hewn").spin(dice.normal(0, 0.4), "x").move(0, top - 0.12, c)
                put(m, s, (1 - ease(1.2, 2.5, np.abs(m.p[..., 2]))) * ease(0.3, 0.8, m.n[..., 1]) * 0.5)
    edge = [(q, a, b, -0.12, RISE, LIP) for q, a, b in lips] + [(q, 0, long, -THICK, -0.12, 0.5) for q in (-1, 1)]
    for q, a, b, y0, y1, wide in edge:
        z = q * (HALF + LIP - wide / 2 - (0.03 if y0 < -0.2 else 0))
        x = split((b - a) * way.stretch((a + b) / 2, z), 0.6, 1.2)
        x = a + x / x[-1] * (b - a)
        for x0, x1 in zip(x, x[1:]):
            s = (x0 + x1) / 2
            top = y1 - dice.uniform(0, 0.035)
            put(stone((x1 - x0) * way.stretch(s, z) - 0.010, top - y0, wide, 90 if y0 > -0.2 else 50, wear=0.035, chip=0.17, chips=8).move(0, (y0 + top) / 2, z), s)
    n = round(long / 0.45)
    s, z = np.linspace(0, long, n + 1), np.linspace(-HALF - 0.2, HALF + 0.2, 6)
    for y, slot, tone in ((-0.075, "Mossy", 0.6), (-THICK + 0.03, "Rubble", 0.75)):  # 돌 틈으로 보이는 속과 밑면
        points = [(a, y, b) for a in s for b in z]
        k = np.arange(len(points)).reshape(n + 1, 6)
        faces = np.stack([k[:-1, :-1], k[:-1, 1:], k[1:, 1:], k[1:, :-1]], 2).reshape(-1, 4)[:, ::1 if y > -0.2 else -1]
        put(quads(points, [tuple(f) for f in faces], slot, [(a / SCALE[slot], b / SCALE[slot]) for a, _, b in points]).tint(tone), 0.0)
    if props:
        held = propped(way, props, deep, seed)
        out += held
        wets += [np.zeros(m.p.shape[:2]) for m in held]
    return aged(join(out), seed, wet=np.concatenate(wets), streak=0.8, far=0.7, rays=22)


def propped(way, props, deep, seed, side=2.05, rise=1.25):
    """굽은 길을 받친 기둥과 홍예. 길을 따라 휜 두 낯과 홍예의 속이다."""
    roof = lambda s: way.height(s) - THICK + 0.05
    arches = [(b, c, min(roof(b), roof(c)) - 0.55 - rise) for (_, b), (c, _) in zip(props, props[1:])]

    def under(s, m=None):
        """길의 거리 s에서 밑면의 높이. 기둥과 홍예의 경계에서는 `m`이 든 쪽의 것이다."""
        for a, b, spring in arches:
            if a < (s if m is None else m) < b:
                return spring + rise * math.sqrt(max(0, 1 - ((2 * s - a - b) / (b - a)) ** 2))
        return deep
    line = [(props[0][0], roof(props[0][0])), (props[0][0], deep), (props[0][1], deep)]  # 아래쪽 윤곽
    for (a, b, spring), (_, end) in zip(arches, props[1:]):
        line += [(s, under(s) if a < s < b else spring) for s in (a + b) / 2 - (b - a) / 2 * np.cos(np.linspace(0, math.pi, 11))] + [(b, deep), (end, deep)]
    line.append((props[-1][1], roof(props[-1][1])))
    points, uv = [], []
    for (s0, y0), (s1, y1) in zip(line, line[1:]):
        n = max(1, round(abs(y1 - y0) / 1.5))
        for k in range(n):
            a, b = ((s0 + (s1 - s0) * q, y0 + (y1 - y0) * q) for q in (k / n, (k + 1) / n))
            for z0, z1 in ((-side, 0), (0, side)):
                points += [(*a, z0), (*b, z0), (*b, z1), (*a, z1)]
                uv += [(z / 3, -(y if abs(y1 - y0) > abs(s1 - s0) else s) / 3) for s, y, z in points[-4:]]
    out = [way.lay(smooth(quads(points, [(k, k + 1, k + 2, k + 3) for k in range(0, len(points), 4)], "Rubble", uv), 40).tint(0.8), flat=True)]
    first, last = props[0][0], props[-1][1]
    s = np.unique(np.concatenate([np.arange(first, last, 0.45), [last], *props]))
    points = np.stack([way.of(s, way.p[:, 0]), way.of(s, way.p[:, 2])], 1)
    right = np.stack([-way.of(s, way.d[:, 1]), way.of(s, way.d[:, 0])], 1)
    for sign in (1, -1):
        order = slice(None, None, sign)
        path = (points + sign * right * side)[order], (sign * right)[order]
        there = lambda k, path=path, order=order: float(np.interp(k, run(path), s[order]))  # 낯에서 잰 거리를 길의 거리로
        breaks = [float(np.interp(k, s, run(path)[order])) for q in props for k in q]
        low = lambda k: under(there(k)) + (0.42 if any(a < there(k) < b for a, b, _ in arches) else 0)
        out.append(facing(path, deep + 9, lambda k: roof(there(k)), patchy(seed + 5 + sign, 0.6), lambda k, y: y > roof(there(k)) - 2.5, lambda k, y: y > low(k), breaks, course=(0.32, 0.62), long=(0.5, 1.3)))
        # 겉돌 뒤의 속벽
        points_, uv = [], []
        for a, b in zip(s, s[1:]):
            m = (a + b) / 2
            lo = [under(k, m) for k in (a, b)]
            n = max(1, round((roof(m) - min(lo)) / 2))
            for k in range(n):
                quad = [(e, l + (roof(e) - l) * q / n, sign * (side - 0.10)) for e, l, q in ((a, lo[0], k), (b, lo[1], k), (b, lo[1], k + 1), (a, lo[0], k + 1))][::sign]
                points_ += quad
                uv += [(e / 3, -y_ / 3) for e, y_, _ in quad]
        out.append(way.lay(quads(points_, [(k, k + 1, k + 2, k + 3) for k in range(0, len(points_), 4)], "Rubble", uv).tint(0.75), flat=True))
        for a, b, spring in arches:  # 홍예돌
            scale = way.stretch((a + b) / 2, sign * side)
            half, n = (b - a) / 2 * scale, max(7, round(math.pi * ((b - a) / 2 * scale + rise) / 2 / 0.42) | 1)
            for k in range(n):
                q = math.pi * (k + 0.5) / n
                along, up = -math.cos(q), math.sin(q)
                normal = np.array((along * rise, up * half)) / math.hypot(along * rise, up * half)
                wide = math.pi / n * math.hypot(half * up, rise * along)
                m = wedge(stone(wide - 0.006, 0.42, 0.55, 40), max(0.8, rise)).turn(np.array([[normal[1], normal[0], 0], [-normal[0], normal[1], 0], [0, 0, 1.0]]))
                m = m.move(along * half + normal[0] * 0.20, spring + up * rise + normal[1] * 0.20, sign * (side - 0.23))
                m.p[..., 0] = (a + b) / 2 + m.p[..., 0] / scale
                out.append(way.lay(m, flat=True))
        for k in np.arange(first + 0.5, last, 1.0 / way.stretch((first + last) / 2, sign * side)):  # 테두리를 받친 까치발
            out.append(way.lay(stone(0.34, 0.42, 0.62, 40, 0.05).move(0, -THICK - 0.18, sign * (side + 0.12)), k))
    return out


def fly_bend():
    """첫 다리에서 아래 단으로 돌아 내리는 굽이. 원점은 방의 `FLYBEND`이다."""
    x, z = spot(6.0, 282.84)[[0, 2]]
    way = Way(track(((0, 0, 6.0, 180, 282.84), (0, -4.0)), ((x, z, x + 0.146, z - 0.033), (-4.0, -4.0))))  # 끝은 아래 단의 첫 장 밑으로 조금 물린다
    arc_ = lambda a: math.radians(a - 180) * 6
    return wound(way, 240, [(-1, 0, way.at[-1]), (1, 0, way.at[-1])], [(arc_(180.5), arc_(184)), (arc_(216), arc_(246)), (arc_(279.5), arc_(282.5))], -29.0)


def hairpin():
    """층계참과 돌아드는 굽이와 곧은 길. 원점은 방의 `HAIRPIN`이다. 물이 빠지는 홈이 설 자리는 바깥 테두리가 트였다."""
    way = Way(track(((5, -3.5, 5, 0), (0, 0.1)), ((0, 0, 5.0, 0, -180), (0.1, 0.6)), ((-5, 0, -5, -8), (0.6, 0.8))))
    long, u = way.at[-1], 3.5
    return wound(way, 241, [(1, 0.36, long), (-1, 2.45, long)], [(0.1, 1.2), (u + 6.2, u + 9.5), (u + 15.2, u + 17.2), (long - 1.0, long)], -29.0)


def yard_bend():
    """위 단에서 앞마당으로 드는 굽이. 원점은 방의 `YARDBEND`이다. 밑은 `GutShellHigh`가 받친다."""
    way = Way(track(((0, 0, 8.0, 120, 180), (0, 0))))
    x, _, z = YARDBEND
    return wound(way, 242, [(1, 0, math.radians(39) * 8)], yard=lambda p: p[0] + x < -14 + YARD[1] and p[1] + z > YARD[2])


def weir():
    """무너진 단이 물을 막아 선 보. 발치의 가운데가 원점이고 -x를 본다. 윗면의 가운데가 물에 팼다."""
    out = []
    y = 0.0
    for h, back in ((0.42, 0.02), (0.40, 0.0), (WEIR - 0.82, -0.03)):
        for a, b in zip((z := split(2 * HALF, 0.55, 1.15) - HALF), z[1:]):
            c = (a + b) / 2
            sunk = 0.15 * (1 - min(abs(c) / 1.3, 1) ** 2) if y > 0.8 else 0
            top = y + h - sunk - dice.uniform(0, 0.02)
            deep = dice.uniform(0.44, 0.58)
            out.append(stone(deep, top - y - 0.01, b - a - 0.014, 100, 0.04, 0.17, 8).spin(dice.normal(0, 1.4)).move(back + deep / 2 + dice.uniform(-0.02, 0.04), (y + top) / 2, c))
        y += h
    for a, b in zip((z := split(2 * HALF, 0.6, 1.0) - HALF), z[1:]):
        out.append(stone(0.36, 0.24, b - a - 0.014, 50, open_=(1, -1)).move(0.63, WEIR - 0.15 + float(bed((a + b) / 2)) / 2, (a + b) / 2))
    out += returned(0.0, WEIR - THICK - 0.05, 0.75)
    out.append(skinned(block(0.6, WEIR - 0.12, 2 * HALF), "Rubble", turn=False).move(0.45, WEIR / 2 - 0.08, 0).tint(0.6))
    for z, w in ((-2.1, 0.40), (-1.75, 0.22), (1.6, 0.27), (2.05, 0.46), (2.2, 0.24)):  # 굴러 내린 돌
        out.append(stone(w, w * 0.65, w * 0.8, 60, 0.05, 0.14).spin(dice.uniform(0, 360)).spin(dice.normal(0, 12), "x").move(-0.15 - 0.3 * dice.random(), w * 0.24, z))
    m = join(out)
    m = m.move(FRONT, 0, 0)
    return aged(m, 190, moss=1.0, wet=(1 - ease(0.8, 1.7, np.abs(m.p[..., 2] + 0.2 * noise(m.p[..., 1] * 2, m.p[..., 2], 7)))) * 0.75, far=0.6, ground=0.0)


def returned(base, top, long):
    """보와 턱의 두 옆을 돌아 나간 귀돌. 길의 테두리 밑으로 드러나는 데를 막는다."""
    out, y, k = [], base, 0
    while y < top - 0.05:
        h = top - y if top - y < 0.7 else dice.uniform(0.38, 0.55)
        for s in (-1, 1):
            deep = long * (1.0 if (k + (s > 0)) % 2 else 0.72)
            out.append(stone(deep, h - 0.012, 0.42, 60, 0.035, 0.14, 7).move(deep / 2 + dice.uniform(0, 0.03), y + h / 2, s * (HALF + 0.15)))
        y, k = y + h, k + 1
    return out


def ledge():
    """위 단이 끊긴 자리의 턱. 발치의 가운데가 원점이고 -x를 본다. 물에 닳아 손 짚을 데가 없다."""
    out, y = [], -0.2
    while y < LEDGE - 0.05:
        h = min(dice.uniform(0.38, 0.52), LEDGE - y)
        if LEDGE - y - h < 0.25:
            h = LEDGE - y
        for a, b in zip((z := split(2 * HALF, 0.55, 1.2) - HALF), z[1:]):
            c = (a + b) / 2
            soak = 1 - min(abs(c) / 2.2, 1)
            last = y + h > LEDGE - 0.01
            top = y + h - (0.07 * soak if last else 0)
            out.append(stone(0.60, top - y - 0.012, b - a - 0.012, 74, 0.03 + 0.05 * soak, 0.11, 6, open_=(0, 1)).move(0.30 - (0.05 if last else 0) + 0.03 * soak + dice.uniform(-0.015, 0.02), (y + top) / 2, c))
        y += h
    out += returned(-0.2, LEDGE - THICK - 0.05, 1.15)
    out.append(quads([(0.12, -0.2, -HALF), (0.12, -0.2, HALF), (0.12, LEDGE - 0.1, HALF), (0.12, LEDGE - 0.1, -HALF)], [(0, 1, 2, 3)], "Rubble", [(0, 1.4), (1.6, 1.4), (1.6, 0), (0, 0)]).tint(0.4))
    m = join(out)
    z = m.p[..., 2]
    soak = 1 - ease(0.9, 2.0, np.abs(z) + 0.35 * noise(z * 2.3, m.p[..., 1] * 0.25, 8))
    m = m.move(FRONT, 0, 0)
    m = aged(m, 191, moss=1.0, wet=soak * 0.8, far=0.6, ground=0.0)
    blend(m, soak * ease(0, 0.7, noise(z * 5, m.p[..., 1] * 0.5, 9)), (0.75, 0.95, 0.62))  # 물이끼
    return m


def stair():
    """물이 타고 내리는 돌층계. 발치의 가운데가 원점이고 +x로 오른다. 비탈의 밟는 면이 디딤돌의 가운데를 지난다."""
    long, high, n = STAIR
    run_, rise = long / n, high / n
    out = []
    for k in range(n):
        for a, b in zip((z := split(2 * HALF, 0.75, 1.5) - HALF), z[1:]):
            c = (a + b) / 2
            top = rise * (k + 0.5) + 0.7 * float(bed(c)) + dice.uniform(-0.012, 0.012)
            out.append(stone(run_ + 0.14, 0.34, b - a - 0.014, 84, 0.022, 0.10, 7).spin(dice.normal(0, 0.5)).move(run_ * (k + 0.5) + 0.03, top - 0.17, c))
    for a, b in zip((z := split(2 * HALF, 0.75, 1.5) - HALF), z[1:]):  # 층계참 밑으로 물려 든 돌
        out.append(stone(0.62, 0.30, b - a - 0.01, 40).move(long + 0.16, high - 0.40, (a + b) / 2))
    for s in (-1, 1):
        for a, b in zip((x := split(long - 0.28, 0.7, 1.1)), x[1:]):  # 비탈을 따라 누운 테두리 돌
            c = (a + b) / 2
            slope = math.degrees(math.atan2(high, long))
            for down, tall, deep in ((RISE / 2 - 0.05, RISE + 0.18, LIP), (-0.42, 0.52, LIP - 0.05)):
                out.append(stone((b - a) / math.cos(math.radians(slope)) - 0.012, tall, deep, 90, 0.035, 0.16, 8).spin(slope, "z").move(c, c * high / long + down, s * (HALF + LIP / 2)))
        for down, tall, deep in ((RISE / 2 - 0.05, RISE + 0.18, LIP), (-0.42, 0.52, LIP - 0.05)):  # 층계참으로 넘어가는 이음돌
            out.append(stone(0.66, tall, deep, 90, 0.035, 0.13, 8).spin(10, "z").move(long + 0.03, high - 0.03 + down, s * (HALF + LIP / 2)))
    under = quads([(0, -0.66, -2.6), (long, high - 0.66, -2.6), (long, high - 0.66, 2.6), (0, -0.66, 2.6), (0.1, -0.30, -2.45), (long, high - 0.30, -2.45), (long, high - 0.30, 2.45), (0.1, -0.30, 2.45)], [(0, 1, 2, 3), (4, 7, 6, 5), (0, 3, 7, 4), (1, 5, 6, 2)])
    out.append(skinned(v.refine(under, 0.3), "Rubble", turn=False).tint(0.5))
    m = join(out)
    z = m.p[..., 2]
    return aged(m, 192, moss=1.0, wet=(1 - ease(1.2, 2.4, np.abs(z) + 0.2 * noise(m.p[..., 0] * 1.5, z, 6))) * 0.65, far=0.55, streak=0.8)


def flyer():
    """첫 길을 받친 기운 다리. 원점은 길이 시작되는 윗면(방의 -14, 24, -47)이고 +z로 12m에 3m를 내려간다."""
    long, fall = 11.9, 3.0
    out = []
    for s in (-1, 1):
        out += arcade((s * 2.55, 0), (s * 2.55, long), [-THICK + 0.05, -fall - THICK + 0.05], -5.2, 1.15, 2.6, 4.9, (s, 0), 44)
    for z, top in ((0.5, -0.9), (long - 0.5, -fall - 0.6)):
        p = v.line((2.5, z + 0.7), (2.5, z - 0.7), (-2.5, z - 0.7), (-2.5, z + 0.7), (2.5, z + 0.7))
        out.append(core(p, -32, lambda s: top, round(210 + z), 0.4, 0))  # 굽이의 기둥과 같은 깊이까지 선다
        out[-1].p[..., 1] = np.minimum(out[-1].p[..., 1], top)
        out.append(facing(p, -15, lambda s: top - 0.2, lambda s, y: patchy(212, 0.62), lambda s, y: False, lambda s, y: min(abs(s - k) for k in (0, 1.4, 6.4, 7.8, 12.8)) > 0.6))
        out += quoins(-2.5, 2.5, z - 0.7, z + 0.7, -19.5, top - 0.3, ((0, 0), (1, 0), (0, 1), (1, 1)), 28)
    m = join(out)
    return aged(m, 211, far=1.2, rays=20)


# --- 바람바퀴와 물막이 -------------------------------------------------------------

def lathe(profile, slot, sides=20):
    """z축을 도는 토막. `profile`은 (z, 반지름)이다."""
    points, faces = [], []
    for z, r in profile:
        points += [(r * math.cos(TAU * k / sides), r * math.sin(TAU * k / sides), z) for k in range(sides)]
    for j in range(len(profile) - 1):
        faces += [(j * sides + k, j * sides + (k + 1) % sides, (j + 1) * sides + (k + 1) % sides, (j + 1) * sides + k) for k in range(sides)]
    m = quads(points, faces, slot)
    area = np.linalg.norm(np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0]), axis=1) > 1e-9
    return v.wood(smooth(m[area], 40), slot, "z")


def rod(a, b, r, slot="Iron"):
    a, b = np.asarray(a, float), np.asarray(b, float)
    long = np.linalg.norm(b - a)
    return lathe([(0, 0), (0, r), (long, r), (long, 0)], slot, 10).turn(np.roll(v.basis(b - a, (0.01, 0.02, 1)), 1, 1), a)


def blade(seed):
    """바람을 받는 휜 쇠날 하나. 살은 +y로 뻗고 앞은 -z다. 가장자리는 녹아 이가 빠졌다."""
    roll = np.random.default_rng(seed)
    ny, nx = 9, 6
    r = np.linspace(0.27, 0.815, ny + 1)
    points, uv = [], []
    for thick in (0, 0.009):
        for i, y in enumerate(r):
            wide = 0.115 + 0.20 * (y - 0.27) / 0.545
            for j in range(nx + 1):
                t = -0.28 + 1.0 * j / nx
                edge = j in (0, nx) or i in (0, ny)
                x = wide * t + (roll.normal(0, 0.004) if edge else 0)
                lift = 0.62 * x + 1.5 * x * x + 0.012 * math.sin(7 * y + seed)  # 비스듬히 틀어 오목하게 두드렸다
                points.append((x, y + (roll.normal(0, 0.004) if edge else 0), 0.05 - lift + thick))
                uv.append((x / 0.45 + 0.13 * seed, y / 0.45))
    n = (ny + 1) * (nx + 1)
    at = lambda i, j: i * (nx + 1) + j
    lost = {(i, j) for i in range(ny) for j in range(nx) if (j == nx - 1 or i == ny - 1) and roll.random() < 0.05}
    if seed % 8 == 5:  # 한 날은 귀가 통째로 찢겼다
        lost |= {(ny - 1, nx - 1), (ny - 1, nx - 2), (ny - 2, nx - 1), (ny - 1, nx - 3), (ny - 3, nx - 1), (ny - 2, nx - 2)}
    keep = [(i, j) for i in range(ny) for j in range(nx) if (i, j) not in lost]
    faces = []
    for i, j in keep:
        a, b, c, d = at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)
        faces += [(a, d, c, b), (a + n, b + n, c + n, d + n)]
        for (di, dj), (p, q) in (((-1, 0), (a, b)), ((1, 0), (c, d)), ((0, -1), (d, a)), ((0, 1), (b, c))):
            if (i + di, j + dj) not in keep:
                faces.append((p, q, q + n, p + n))
    m = smooth(quads(points, faces, "Iron", uv), 50)
    rivets = [lathe([(0.012, 0.014), (-0.002, 0.011), (-0.006, 0)], "Iron", 6).move(0.0, y, 0.043 - 0.012 * math.sin(7 * y + seed)) for y in np.linspace(0.32, 0.77, 5)]
    return join([m] + rivets).tint(roll.uniform(0.72, 1.0))


def wheel():
    """바람을 받아 도는 쇠바퀴. 원점은 굴대의 가운데, 축은 z, 바람은 -z 앞에서 온다. 뒤(+z)에 밧줄이 감긴 통이 한 몸으로 돈다."""
    out = [lathe([(-0.16, 0), (-0.16, 0.095), (-0.13, 0.115), (0.03, 0.125), (0.05, 0.155), (0.24, 0.155), (0.25, 0.0)], "Oak")]
    out += [lathe([(a, 0.10), (a, r), (a + 0.035, r), (a + 0.035, 0.10)], "Iron", 24) for a, r in ((-0.135, 0.124), (-0.02, 0.134))]
    out.append(lathe([(-0.235, 0), (-0.225, 0.022), (-0.195, 0.040), (-0.16, 0.052), (-0.155, 0.075), (-0.15, 0.0)], "Iron", 14))
    for z in (0.05, 0.225):  # 통의 두 볼
        out.append(lathe([(z - 0.004, 0.10), (z - 0.004, 0.262), (z + 0.004, 0.27), (z + 0.024, 0.27), (z + 0.030, 0.262), (z + 0.030, 0.10)], "Oak", 26))
        out.append(lathe([(z + 0.002, 0.26), (z + 0.002, 0.277), (z + 0.024, 0.277), (z + 0.024, 0.26)], "Iron", 26))
    q = np.linspace(0, TAU * 4.6, 150)  # 감긴 밧줄 두 켜
    out.append(v.rope(np.stack([0.174 * np.cos(q), 0.174 * np.sin(q), 0.095 + 0.115 * (q / q[-1])], 1), 0.0175))
    q = np.linspace(0.8, TAU * 2.4, 76)
    out.append(v.rope(np.stack([0.203 * np.cos(q), 0.203 * np.sin(q), 0.205 - 0.060 * (q / q[-1])], 1), 0.0175))
    circle = lambda r, n: [(r * math.cos(t), r * math.sin(t)) for t in np.linspace(0, TAU, n + 1)[:-1]]
    out.append(v.sweep(circle(WHEEL, 40), 0.014, 0.060, "Iron", True).move(0, 0, 0.020))
    out.append(v.sweep(circle(0.545, 32), 0.012, 0.030, "Iron", True).move(0, 0, 0.055))
    for k in range(8):
        turn = 45 * k + dice.normal(0, 1.0)
        spoke = [block(0.032, 0.80, 0.018, "Iron").move(0, 0.495, 0.062), block(0.075, 0.09, 0.05, "Iron").move(0, 0.135, 0.045)]
        out += [m.spin(turn, "z") for m in spoke + [blade(k)]]
    return aged(join(out), 220, moss=0.15, streak=0.35, far=0.35, rays=32, dark=0.25)


def stand():
    """낮은 바퀴의 굴대를 받친 돌기둥. 원점은 바퀴와 같다. 길의 바깥벽에서 내쌓아 올라와 테두리 돌 바깥에 섰으니 걷는 데를 막지 않는다."""
    out, (x0, x1, z0, z1) = [], STAND
    y = -3.0
    for h, reach in ((0.42, 0.42), (0.42, 0.64), (0.46, 0.84), (0.44, 1.0), (0.42, 1.0), (0.46, 1.0), (0.24, 1.0)):  # 밑은 벽에 물린 까치발이다
        far = x0 + (x1 - x0) * reach
        cut_ = x0 + (far - x0) * dice.uniform(0.4, 0.6)
        parts = ((x0, cut_), (cut_, far)) if far - x0 > 0.7 else ((x0, far),)
        out += [stone(b - a - 0.008, h - 0.006, z1 - z0 + dice.uniform(-0.02, 0.03), 110, 0.018, 0.08, 6).move((a + b) / 2, y + h / 2, (z0 + z1) / 2) for a, b in parts]
        y += h
    out.append(stone(x1 - x0 - 0.2, 2.4, z1 - z0 - 0.16, 20, slot="Rubble").move((x0 + x1) / 2 - 0.06, -1.42, (z0 + z1) / 2).tint(0.6))
    out += [v.beam((-0.34, -0.125, z), (0.34, -0.125, z), 0.16, 0.15, detail=1) for z in (z0 + 0.11, z1 - 0.13)]
    out.append(rod((0, 0, 0.20), (0, 0, z1 + 0.10), 0.036))
    for z in (z0 + 0.11, z1 - 0.13):
        out += [block(0.20, 0.06, 0.12, "Iron").move(0, -0.035, z), v.sweep([(0.062 * math.cos(t), 0.062 * math.sin(t)) for t in np.linspace(0, math.pi, 9)], 0.022, 0.09, "Iron").move(0, 0, z - 0.045)]
        out += [block(0.035, 0.34, 0.16, "Iron").move(x, -0.17, z) for x in (-0.27, 0.27)]
    m = v.refine(join(out), 0.35)
    return aged(m, 221, moss=0.8, far=0.6, dark=0.25)


def post():
    """바람을 배우는 작은 바퀴를 받친 쇠막대. 원점은 바퀴의 굴대이고 길바닥은 1.26m 아래다. 바퀴는 0.6배다."""
    foot_ = -1.26
    out = [rod((0, foot_ - 0.15, 0.24), (0, 0.05, 0.24), 0.034), rod((0, 0, 0.10), (0, 0, 0.30), 0.024), block(0.10, 0.11, 0.09, "Iron").move(0, 0, 0.24)]
    out += [rod((x, foot_ - 0.10, z), (0, foot_ + 0.62, 0.24), 0.017) for x, z in ((-0.24, 0.40), (0.24, 0.40), (0, -0.02))]
    out += [lathe([(-0.02, 0.034), (-0.02, 0.052), (0.02, 0.052), (0.02, 0.034)], "Iron", 10).spin(90, "x").move(0, y, 0.24) for y in (foot_ + 0.62, -0.10)]
    out.append(stone(0.62, 0.26, 0.60, 120, 0.05, 0.14, 8).move(0, foot_ - 0.07, 0.22))
    return aged(join(out), 224, moss=0.5, far=0.4, dark=0.3)


def board():
    """밧줄로 들어 올리는 물막이판. 발치의 가운데가 원점이고 z가 두께다. 고리는 (0, 1.10, 0)에 있다."""
    w, h, d = BOARD
    out = []
    for a, b in zip((y := split(h, 0.22, 0.29)), y[1:]):
        out.append(v.beam((-w / 2, (a + b) / 2, 0), (w / 2, (a + b) / 2, 0), d * 0.72, b - a + 0.045, "Dark" if dice.random() < 0.35 else "Oak", detail=1))
    for x in (-0.42, 0.42):
        for s in (-1, 1):
            out.append(block(0.085, h - 0.02, 0.014, "Iron").move(x, h / 2, s * (d * 0.36 + 0.008)))
            out += [block(0.036, 0.036, 0.016, "Iron").spin(45, "z").move(x, k, s * (d * 0.36 + 0.021)) for k in np.linspace(0.10, h - 0.10, 5)]
    out += [block(w - 0.05, 0.05, d * 0.8, "Iron").move(0, h - 0.01, 0), block(0.12, 0.05, 0.06, "Iron").move(0, h + 0.03, 0), v.hoop(0.055, 0.02).move(0, h + 0.10, 0)]
    m = aged(v.refine(join(out), 0.25), 222, moss=0.7, far=0.4, dark=0.3)
    blend(m, (1 - ease(0.1, 0.75, m.p[..., 1])) * 0.8, (0.52, 0.58, 0.44))
    return m


def slot():
    """물막이판이 오르내리는 돌 홈과 밧줄을 넘기는 머리의 통나무. 발치의 가운데가 원점이고 판과 z를 함께 쓴다. 밧줄은 (0, 2.33, 0)의 통나무 위를 넘는다."""
    w, h, d = BOARD
    out, tall, low = [], 2 * h + 0.12, 1.02  # 돌은 무릎 위까지만 서고 그 위는 가는 참나무라, 뒤의 바퀴가 가리지 않는다
    for s in (-1, 1):
        for y, step in ((-0.25, 0.68), (0.43, low - 0.43)):
            out.append(stone(0.27, step + 0.015, 0.46, 90, 0.022, 0.06).move(s * (w / 2 + 0.15), y + step / 2, 0))
            out += [stone(0.17, step + 0.015, 0.15, 44, 0.015, 0.03).move(s * (w / 2 - 0.045), y + step / 2, t * 0.150) for t in (-1, 1)]
        out.append(stone(0.20, low + 0.12, 0.36, 12, slot="Rubble").move(s * (w / 2 + 0.13), low / 2 - 0.12, 0).tint(0.5))
        for t in (-1, 1):  # 판이 타고 오르는 두 살
            out.append(v.beam((s * (w / 2 + 0.04), low - 0.06, t * 0.095), (s * (w / 2 + 0.04), tall + 0.05, t * 0.095), 0.10, 0.055, up=(0, 0, 1)))
        out.append(block(0.13, 0.05, 0.27, "Iron").move(s * (w / 2 + 0.04), low + 0.05, 0))
    out.append(stone(w + 0.8, 0.22, 0.5, 70).move(0, -0.13, 0))
    for s in (-1, 1):
        out.append(v.beam((s * (w / 2 + 0.13), tall - 0.10, 0), (s * (w / 2 + 0.13), tall + 0.30, 0), 0.10, 0.13, up=(0, 0, 1)))
        out.append(block(0.20, 0.05, 0.27, "Iron").move(s * (w / 2 + 0.07), tall - 0.04, 0))
    out.append(v.wood(v.LOGS[1].scale(0.12, w + 0.36, 0.12).spin(90, "z").move(w / 2 + 0.18, tall + 0.135, 0), "Oak", "x"))
    out += [rod((s * (w / 2 + 0.02), tall + 0.135, 0), (s * (w / 2 + 0.28), tall + 0.135, 0), 0.028) for s in (-1, 1)]
    m = join(out)
    return aged(m, 223, moss=0.9, far=0.5, wet=(1 - ease(0.5, 1.1, m.p[..., 1])) * 0.45)


# --- 그림 ------------------------------------------------------------------------

def stamp(pair, boxes, count, seed, out=None, mask=None):
    """그림의 성한 네모에서 오려 낸 조각을 끝과 끝이 이어지게 덧붙인다. 섞지 않고 덮으므로 잔결이 뭉개지지 않는다."""
    roll = np.random.default_rng(seed)
    both = np.dstack([pair[0][..., :3], pair[1][..., :3]])
    out = np.zeros((v.SIZE, v.SIZE, 6)) if out is None else out
    for k in range(count):
        x0, y0, x1, y1 = boxes[k % len(boxes)]
        w, h = min(x1 - x0, 300), min(y1 - y0, 230)
        x0, y0 = roll.integers(x0, x1 - w + 1), roll.integers(y0, y1 - h + 1)
        i, j = np.mgrid[:h, :w]
        edge = np.minimum(np.minimum(i, h - 1 - i) / 26, np.minimum(j, w - 1 - j) / 26)
        soft = ease(0.15, 1, edge + 0.35 * noise(i / 9.0, j / 9.0, seed + k))[..., None]
        # 첫 바퀴는 온 바닥을 빈틈없이 덮는다
        a, b = ((k // 8 * 80, k % 8 * 128) if k < 104 and mask is None else roll.integers(0, v.SIZE, 2))
        at, to = (np.arange(h) + a)[:, None] % v.SIZE, (np.arange(w) + b)[None] % v.SIZE
        if mask is not None:
            soft = soft * mask[at, to][..., None]
        out[at, to] = out[at, to] * (1 - soft) + both[y0:y0 + h, x0:x0 + w] * soft
    return out


def sheets(a):
    out = {}
    grave = a.surface("MI_Mossy_Gravestone_wjuvdeuqx_2K")
    grain = ((180, 20, 660, 126), (450, 156, 895, 250), (330, 772, 970, 884), (195, 425, 680, 540), (330, 905, 650, 1015), (386, 284, 680, 385), (190, 640, 290, 1000))
    fur = ((740, 14, 884, 136), (22, 432, 186, 570), (775, 440, 925, 660), (425, 604, 655, 722))
    plain = stamp(grave, grain, 260, 31)
    level = plain[..., :3].mean(2)
    plain[..., :3] *= (np.clip(level.mean() / v.soften(level, 60), 0.6, 1.5) ** 0.8)[..., None]
    moss = stamp(grave, fur, 420, 32, plain.copy(), ease(0.02, 0.12, v.cloud(4, 33, 5)))
    for slot, sheet in (("Hewn", plain), ("Mossy", moss)):
        base = np.dstack([sheet[..., :3], np.ones((v.SIZE, v.SIZE))])
        v.fade(base, 0.30 if slot == "Hewn" else 0.62, (1.20, 1.20, 1.21) if slot == "Hewn" else (1.02, 1.0, 0.98))
        skin = sheet[..., 3:].copy()
        skin[..., 2] = np.clip(skin[..., 2], 0.72, 0.95)
        out[slot] = (base, skin)
    base, skin = a.surface("MI_Castle_Wall_sctv3_2K")
    v.fade(base, 0.22, (0.88, 0.89, 0.90))
    out["Rubble"] = (v.quilt(base, True), v.quilt(skin))
    for slot, name, box, tone in (("Oak", "MI_Worn_Wooden_Beam_tgmsdc0fa_2K", (0.01, 0.0, 0.48, 1.0), (0.56, 0.58, 0.60)), ("Dark", "MI_Wooden_Bollard_tlttae1fa_2K", (0.02, 0.02, 0.54, 0.60), (0.95, 0.97, 1.0)),
                                  ("Iron", "MI_Blacksmith_Anvil_uckmegpfa_2K", (0.05, 0.05, 0.30, 0.25), (1.15, 1.15, 1.15))):
        base, skin = a.surface(name)
        base[..., :3] *= tone
        v.fade(base, 0.55, 1.0)
        base, skin = v.tileable(base, box), v.tileable(skin, box)
        if slot == "Iron":  # 온통 녹이 슬었고 닳은 데만 검은 쇠가 남았다
            rust = ease(-0.25, 0.35, v.cloud(5, 41, 6))[..., None]
            light = (base[..., :3] @ (0.3, 0.59, 0.11))[..., None]
            tone = np.array((0.285, 0.185, 0.130)) * (1 + 0.55 * v.cloud(11, 42, 6))[..., None]
            base[..., :3] = np.clip(base[..., :3] * (1 - rust) + rust * tone * (0.55 + 0.45 * light / light.mean()), 0, 1)
            skin = 0.28 * skin + 0.72 * np.array((0.5, 0.5, 0.55))
            skin[..., 2] = 0.50 + 0.38 * rust[..., 0]
        out[slot] = (base, skin)
    base, skin = a.surface("MI_BlackAlder_Tileable")
    skin[..., 2] = np.maximum(skin[..., 2], 0.88)
    out["Bark"] = (base, skin)
    return out


MODELS = {
    "GutShellLow": shell_low, "GutShellHigh": shell_high, "GutFoot": foot, "GutDoor": door, "GutPlaza": plaza,
    "GutLaneA": lambda: lane(TILE, STEP), "GutLaneB": lambda: lane(TILE, STEP), "GutFlyBend": fly_bend,
    "GutWeir": weir, "GutLedge": ledge, "GutStair": stair, "GutHairpin": hairpin, "GutFlyer": flyer,
    "GutGargoyle": gargoyle, "GutWheel": wheel, "GutStand": stand, "GutBoard": board, "GutSlot": slot,
    "GutYardBend": yard_bend, "GutPost": post, "GutGreat": great,
}


def main(hollow, abandoned, path, only=""):
    global dice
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
        dice, v.rng = np.random.default_rng(500 + seed), np.random.default_rng(700 + seed)  # 하나를 고쳐도 나머지가 달라지지 않는다
        m = meshes[name] = make()
        lo, hi = m.bounds()
        total += len(m.p)
        assert np.abs(m.p).max() < 33 and np.isfinite(m.p).all() and np.isfinite(m.u).all(), (name, lo, hi)
        print(f"{name:14} {len(m.p):6} {lo.round(2).tolist()} {hi.round(2).tolist()} {[v.SLOTS[k] for k in np.unique(m.m)]}", flush=True)
    v.write(path, meshes, sheets(a))
    size = Path(path).stat().st_size
    print("삼각형", total, "크기", round(size / 1e6, 1), "MB")
    assert size < 33_000_000, size


if __name__ == "__main__":
    main(*sys.argv[sys.argv.index("--") + 1:][:4])
