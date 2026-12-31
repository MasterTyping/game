"""새 2층 당목의 종탑에서 모든 방이 함께 쓰는 것. 벽과 문, 회랑과 다리와 마루, 계단, 놋쇠 종과 축.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/belfry.py -- game/assets/scans/belfry.glb [이름,이름]

- 방마다의 것은 `bel_<방>.py`가 짓는다. 거기서는 `belfry.build(..., own=False)`를 불러 그림 없이 재질의 이름만 적고, 그림은 이 GLB의 것을 함께 쓴다.
- 원점은 탑의 축이고 바닥이나 윗면이 y 0이다. 각은 `sim::belfry`처럼 동쪽이 0도이고 북쪽으로 잰다. 0도에 놓인 채로 지어 게임이 `turn(각)`으로 돌린다.
- 벽에 붙는 것은 x가 안에서 본 오른쪽(각이 작아지는 쪽), z가 가운데를 보게 짓고 `hung`과 `bent`가 세운다.
- 치수는 `sim/src/belfry.rs`에서 바뀌면 여기의 것도 고친다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import gutter as g  # noqa: E402
import loft  # noqa: E402
import village as v  # noqa: E402
import well  # noqa: E402
from gutter import aged, framed, skinned, spot as at, stone  # noqa: E402
from ridge import hewn, kept  # noqa: E402
from village import beam, block, ease, join, quads  # noqa: E402

v.SLOTS[:] = ["Hewn", "Mossy", "Rubble", "Oak", "Dark", "Iron", "Slate", "Brass"]
v.GRAIN |= {"Brass": v.GRAIN["Iron"], "Slate": (1.6, 1.6)}

WALL, OUTER, SHAFT, LANE, HALF, STOREY = 21.0, 23.0, 13.8, 16.0, 2.2, 7.0
WIDE, FLIGHT, STAIR = 13.0, 48.0, 2.0
DOOR = (1.8, 1.6)  # 반폭과 홍예가 시작하는 높이. 꼭대기는 3.4다
SOOT = (0.40, 0.34, 0.28)


def hung(m, a, y, r=WALL):
    """x가 안에서 본 오른쪽, z가 가운데를 보게 둘레에 세운다."""
    s, c = math.sin(math.radians(a)), math.cos(math.radians(a))
    return m.turn(np.array([(s, 0, -c), (0, 1, 0), (c, 0, s)]), at(r, a, y))


def bent(m, r, a, y):
    """x를 반지름 `r`의 둘레로 만다. z가 가운데를 본다."""
    q, deep = math.radians(a) - m.p[..., 0] / r, r - m.p[..., 2]
    s, c = np.sin(q), np.cos(q)
    n = np.stack([s * m.n[..., 0] - c * m.n[..., 2], m.n[..., 1], c * m.n[..., 0] + s * m.n[..., 2]], -1)
    return v.Mesh(np.stack([deep * c, y + m.p[..., 1], -deep * s], -1), n, m.u, m.m, m.c)


def out(m, a, y, r):
    """`hung`과 같되 z가 바깥을 본다."""
    return hung(m.spin(180), a, y, r)


def sooty(m, seed, high=0.0, strength=0.8):
    """등과 기름의 그을음. 위로 갈수록, 처마 밑일수록 짙고 누렇다."""
    n = g.solid_noise(m.p, 0.35, seed) + 0.5 * g.solid_noise(m.p * (1, 0.3, 1), 1.1, seed + 1)
    g.blend(m, ease(-0.5, 0.9, n + high * m.p[..., 1]) * strength, SOOT)
    g.blend(m, np.full(m.p.shape[:2], 0.55), (1.0, 0.90, 0.76))
    m.c = np.clip(m.c, 0, 1)
    return m


# --- 벽 --------------------------------------------------------------------------

def masonry(seed, r, inside, door=None, window=None, bare=0.0, tall=STOREY):
    """45도짜리 벽의 낯. 겉돌이 떨어진 데에 막돌이 드러난다."""
    p, w = g.arc(r, -22.5, 22.5)
    path = (p[::-1], -w[::-1]) if inside else (p, w)
    middle = g.run(path)[-1] / 2
    round_ = lambda half, spring, y: lambda q: half + 0.36 if q < y + spring else math.sqrt(max((half + 0.40) ** 2 - (q - y - spring) ** 2, 0))
    holes, deep = [], []
    for hole, kind in ((door, 0), (window, 2)):
        if hole:
            half, spring, y = hole
            holes.append((middle, round_(half, spring, y), y - 0.2, y + spring + half + 0.40))
            deep.append((middle - half - 0.1, middle + half + 0.1, y - 0.3, y + spring + half + 0.1, kind))
    v.STONE, v.COURSE = 1.0, 0.7
    core = g.core(path, 0.0, lambda s: tall, seed, 0.9, 0, deep)
    core.c = np.where(core.c.max((1, 2), keepdims=True) < 0.2, core.c, 0.75)
    v.STONE, v.COURSE = 0.72, 0.56
    keep = lambda p: 0.66 - bare + 0.8 * g.solid_noise(p, 0.17, seed) + 0.4 * g.solid_noise(p, 0.6, seed + 1) + loft.dice.normal(0, 0.05, len(p))
    m = [core, loft.clad(path, 0.0, lambda s: tall, keep, holes, (0.36, 0.78), (0.6, 1.7), (0.0, 0.08))]
    set_ = hung if inside else out
    if window:
        half, spring, y = window
        m.append(set_(framed(well.flat_path(3), 3, 0, half, spring, 34), 0, y, r))
        m += [set_(block(0.05, spring + half, 0.05, "Iron").move(x, (spring + half) / 2, -0.25), 0, y, r) for x in np.linspace(-half, half, 5)[1:-1]]
    if door:
        m.append(set_(framed(well.flat_path(4), 4, 0, door[0], door[1], 60), 0, door[2], r))
    return m


def posts(both=True):
    """벽의 이음매를 덮고 층마다의 도리를 인 참나무 기둥과, 그 발의 내민돌."""
    m = []
    for a in (-22.5,):
        m.append(beam(at(WALL - 0.20, a, 0.35), at(WALL - 0.20, a, STOREY - 0.2), 0.46, 0.42, "Oak", at(1, a), 2))
        m.append(hung(stone(0.72, 0.52, 0.85, 80, 0.04, 0.14, 8).move(0, 0, 0.12), a, 0.20))
        for s in (-1, 1):  # 도리를 받친 까치발
            m.append(beam(at(WALL - 0.22, a, STOREY - 1.75), at(WALL - 0.26, a + s * 4.6, STOREY - 0.42), 0.20, 0.24, "Dark", at(1, a), 1))
        m += [hung(block(0.60, 0.09, 0.05, "Iron").move(0, 0, 0.43), a, y) for y in (1.0, STOREY - 1.95)]
    for a in np.arange(-22.5, 22.4, 7.5):  # 층의 도리
        m.append(beam(at(WALL - 0.22, a - 0.6, STOREY - 0.18), at(WALL - 0.22, a + 8.1, STOREY - 0.18), 0.40, 0.36, "Oak", (0, 1, 0), 1))
    return m


def wall(kind):
    seed = 1200 + 40 * kind
    window = (0.55, 1.7, 2.6) if kind == 2 else None
    m = masonry(seed, WALL, True, window=window, bare=(0.10, 0.52, 0.18, 0.34)[kind])
    m += posts()
    if kind == 1:  # 걷어 낸 옛 바닥의 들보 구멍과, 부러져 남은 도막
        for a in np.arange(-16, 17, 6.4):
            m.append(hung(skinned(block(0.42, 0.44, 0.08), "Rubble").tint(0.07), a, 3.6, WALL - 0.03))
        for a in (-9.6, 9.6):
            m.append(beam(at(WALL + 0.3, a, 3.6), at(WALL - g.dice.uniform(0.5, 1.3), a, 3.55), 0.34, 0.36, "Dark", detail=1))
    if kind == 3:  # 갈라진 벽을 꿰맨 무쇠 꺾쇠
        for a, y in ((-12, 1.7), (-3, 3.9), (8, 2.4)):
            m += [hung(block(0.10, 1.5, 0.05, "Iron").spin(q, "z").move(0, 0, 0.09), a, y) for q in (42, -42)]
            m.append(hung(v.block(0.26, 0.26, 0.08, "Iron").move(0, 0, 0.12), a, y))
    return finish(m, seed)


def finish(m, seed, high=0.05):
    m = well.stained(join(m), seed + 7, -30)
    return sooty(m, seed + 9, high)


def gate():
    """문이 뚫린 벽. 문의 옆과 천장은 벽의 두께만큼 이어진다."""
    m = masonry(1400, WALL, True, door=(*DOOR, 0.0), bare=0.15) + posts()
    w, high = DOOR[0] + 0.30, sum(DOOR) + 0.25
    side = lambda x, y, z, sx, sy, sz: hung(skinned(v.refine(block(sx, sy, sz), 0.6), "Rubble").tint(0.75).move(x, y, z), 0, 0)
    m += [side(s * (w + 0.15), high / 2, -1.05, 0.3, high, 1.8) for s in (-1, 1)] + [side(0, high + 0.15, -1.05, 2 * w, 0.3, 1.8)]
    cut = g.split(2 * w, 0.8, 1.5) - w
    m += [hung(stone(b - a - 0.012, 0.24, 1.12, 60, 0.03, 0.12, 6).move((a + b) / 2, -0.10, z), 0, 0) for z in (-0.45, -1.6) for a, b in zip(cut, cut[1:])]
    return finish(m, 1400)


def door():
    """방과 방 사이의 문. 두 짝이 바깥으로 밀려 비죽이 열렸고 그 뒤는 꺾인 계단참의 어둠이다. `BelWallGate`의 뒤에 선다."""
    m, half, high = [], DOOR[0], sum(DOOR) + 0.1
    lean = math.radians(62)
    for s in (-1, 1):
        m.append(g.leaf(half - 0.02, high).spin(s * 28 + 180 * (s > 0)).move(s * (half + 0.08 - math.sin(lean) * half / 2), 0.02, -0.75 - math.cos(lean) * half / 2))
    m = [aged(v.refine(join(m), 0.9), 1450, moss=0.0, far=0.8, rays=12, dark=0.3)]
    w = half + 0.6
    m.append(skinned(v.refine(block(2 * w, high + 0.8, 0.3), 0.6), "Rubble").move(0, high / 2, -1.80).tint(0.16))
    m += [skinned(block(0.3, high + 0.8, 0.6), "Rubble").move(s * w, high / 2, -1.5).tint(0.2) for s in (-1, 1)]
    m += [skinned(block(2 * w, 0.3, 0.6), "Rubble").move(0, y, -1.5).tint(0.2) for y in (-0.16, high + 0.3)]
    return hung(sooty(join(m), 1451, strength=0.4), 0, 0)


def outer(hole):
    """탑의 바깥 낯. 비바람을 맞아 이끼와 물자국이 짙다."""
    seed = 1500 + 20 * bool(hole)
    m = masonry(seed, OUTER, False, door=(*DOOR, 0.0) if hole else None, bare=0.2)
    if hole:
        m += [out(stone(1.0, 0.24, 0.7, 60).move(x, -0.13, 0.1), 0, 0, OUTER) for x in (-1.6, -0.5, 0.6, 1.7)]
    else:
        for a in np.arange(-22, 22.5, 4.0):  # 층의 물끊기 돌
            m.append(bent(stone(1.55, 0.24, 0.42, 30, 0.03, 0.12), OUTER, a, STOREY - 0.12))
    return well.stained(join(m), seed + 7, 2)


def parapet():
    """꼭대기의 흉벽 15도. 바닥은 마당보다 2 낮다."""
    m = []
    for r, face, far in ((WALL, True, 1.0), (OUTER, False, 1.0)):
        p, w = g.arc(r, -7.6, 7.6)
        path = (p[::-1], -w[::-1]) if face else (p, w)
        m.append(loft.clad(path, 0.0, lambda s: 3.0, None, (), (0.38, 0.74), (0.6, 1.5), (0.0, 0.07)))
    for a in np.arange(-6.0, 6.1, 3.0):  # 두 낯을 덮은 갓돌
        m.append(hung(stone(1.16, 0.30, 2.25, 90, 0.05, 0.15, 9, "Mossy" if g.dice.random() < 0.3 else "Hewn"), a + g.dice.uniform(-0.1, 0.1), 3.08, 22.0))
    return well.stained(join(m), 1600, 0)


# --- 바닥 ------------------------------------------------------------------------

def planks(r0, r1, a0, a1, top=0.0, wide=(0.26, 0.42)):
    """부챗살로 깐 널. 널마다 길이가 고르지 않다."""
    m, a = [], a0
    cut = np.degrees(g.split(math.radians(a1 - a0) * r1, *wide) / r1) + a0
    joint = (r0 + r1) / 2 if r1 - r0 > 5 else None
    for b0, b1 in zip(cut, cut[1:]):
        a = (b0 + b1) / 2
        ends = [r0 - g.dice.uniform(0, 0.10), r1]
        if joint:
            ends.insert(1, joint + g.dice.choice((-1.3, 0, 1.3)))
        for near, far in zip(ends, ends[1:]):
            w = math.radians(b1 - b0) * far
            t = beam((near + 0.006, -0.045, 0), (far - 0.006, -0.045, 0), w - 0.014, 0.09, "Dark" if g.dice.random() < 0.4 else "Oak", detail=0).tint(g.dice.uniform(0.62, 1.0))
            t.p[..., 2] *= t.p[..., 0] / far  # 안으로 갈수록 좁다
            m.append(t.spin(a + g.dice.normal(0, 0.12)).move(0, top + g.dice.uniform(-0.012, 0.006), 0))
    return m


def rib(r, a0, a1, y, w=0.24, h=0.28, step=7.5):
    """둘레를 따라 널을 인 세로 들보."""
    n = max(1, round((a1 - a0) / step))
    q = np.linspace(a0, a1, n + 1)
    return [beam(at(r, a - 0.35, y), at(r, b + 0.35, y), w, h, "Oak", detail=1) for a, b in zip(q, q[1:])]


def strut(a, r0, y=-0.52, deep=2.7, heavy=0.28):
    """벽에서 뻗은 들보와 그 밑의 버팀목, 버팀목이 딛는 내민돌."""
    return [beam(at(r0, a, y), at(WALL + 0.35, a, y), heavy, heavy, "Oak", detail=1),
            beam(at(WALL - 0.05, a, y - deep), at(max(r0 + 0.8, WALL - 1.35 * deep), a, y - 0.10), heavy * 0.85, heavy * 0.85, "Oak", detail=1),
            hung(stone(0.55, 0.46, 0.85, 70, 0.04, 0.14, 7).move(0, 0, 0.05), a, y - deep - 0.2),
            hung(block(heavy + 0.05, 0.10, heavy + 0.10, "Iron").move(0, 0, 0), a, y, WALL - 0.5)]


def curb(r, a0, a1):
    """허공 쪽 가장자리의 낮은 턱과 그것을 문 꺾쇠."""
    return rib(r, a0, a1, 0.045, 0.16, 0.13) + [hung(block(0.07, 0.05, 0.24, "Iron"), a, 0.13, r) for a in np.arange(a0 + 2, a1, 5.0)]


def wooden(m, seed, size=0.9):
    return sooty(aged(v.refine(join(m), size), seed, moss=0.05, far=0.7, rays=12, dark=0.3, streak=0.3), seed + 1, strength=0.55)


def lane():
    """회랑 15도. 벽에서 뻗은 들보가 받치고, 벽 쪽은 비어 아래가 보인다."""
    r0, r1 = LANE - HALF, LANE + HALF
    return wooden(planks(r0, r1, -7.5, 7.5) + rib(r0 + 0.25, -7.5, 7.5, -0.23) + rib(r1 - 0.35, -7.5, 7.5, -0.23) + curb(r0 + 0.08, -7.5, 7.5) + strut(-3.75, r0) + strut(3.75, r0), 1700)


def deck(k, r0=SHAFT - 0.4, r1=WALL + 0.15):
    """벽까지 닿는 마루 15도."""
    m = planks(r0, r1, -7.5, 7.5)
    for r in (r0 + 0.25, (r0 + r1) / 2, r1 - 0.4):
        m += rib(r, -7.5, 7.5, -0.23)
    return wooden(m + strut(0, r0, deep=3.0, heavy=0.34), 1720 + 10 * k)


def inner():
    """꼭대기 마당의 안쪽 마루 14.75도. 벽까지 닿는 바깥 마루의 들보에 얹혔다."""
    m = planks(5.5, 13.45, -7.375, 7.375)
    for r in (5.9, 9.4, 12.9):
        m += rib(r, -7.375, 7.375, -0.23)
    m.append(beam(at(5.0, 0, -0.52), at(16.0, 0, -0.52), 0.34, 0.36, "Oak", detail=1))
    return wooden(m, 1744)


def middle():
    """꼭대기 마당의 한가운데. 큰 종이 앉을 둥근 마루다."""
    m, r = [], 5.6
    cut = g.split(2 * r, 0.30, 0.46) - r
    for a, b in zip(cut, cut[1:]):
        long = math.sqrt(max(r * r - ((a + b) / 2) ** 2, 0.3))
        m.append(beam((-long, -0.045, (a + b) / 2), (long, -0.045, (a + b) / 2), b - a - 0.012, 0.09, "Dark" if g.dice.random() < 0.4 else "Oak", detail=1).tint(g.dice.uniform(0.65, 1.0)))
    m += rib(r - 0.1, 0, 360, -0.20, 0.30, 0.34, 15)
    m += [beam((-5.5, -0.32, z), (5.5, -0.32, z), 0.34, 0.40, "Oak", detail=1) for z in (-3, 0, 3)]
    return wooden(m, 1745)


def bridge():
    """두 나선이 만나는 다리. 돌을 깐 문턱이 벽에 붙고 허공으로 널이 나왔다."""
    m = planks(SHAFT, 18.4, -WIDE, WIDE)
    r = 18.4
    for w in (0.92, 0.92, 0.92):
        cut = g.split(math.radians(2 * WIDE) * (r + w / 2), 0.8, 1.5)
        for s0, s1 in zip(cut, cut[1:]):
            a = -WIDE + math.degrees((s0 + s1) / 2 / (r + w / 2))
            m.append(bent(stone(s1 - s0 - 0.012, 0.22, w - 0.014, 44, 0.028, 0.11, 6), r + w / 2, a, -0.11 + g.dice.uniform(-0.012, 0.006)))
        r += w
    for q in (SHAFT + 0.3, 16.2, 18.4, 20.4):
        m += rib(q, -WIDE, WIDE, -0.36 if q > 18 else -0.24, 0.28, 0.32)
    m += curb(SHAFT + 0.08, -WIDE, WIDE)
    # 가운데의 들보에는 버팀목이 없다. 첫 다리의 바로 밑이 무대로 가는 큰 문이다.
    m += strut(-10, SHAFT, -0.66, 3.2, 0.36) + strut(0, SHAFT, -0.66, 3.2, 0.36)[:1] + strut(10, SHAFT, -0.66, 3.2, 0.36)
    return wooden(m, 1760)


def tongue(r0):
    """다리에서 통의 가운데로 더 들어간 널마루. 다리의 들보가 이어 받친다."""
    m = planks(r0, SHAFT + 0.05, -WIDE, WIDE)
    for q in (r0 + 0.3, (r0 + SHAFT) / 2):
        m += rib(q, -WIDE, WIDE, -0.24, 0.28, 0.32)
    m += curb(r0 + 0.08, -WIDE, WIDE)
    for a in (-10, 0, 10):
        m += [beam(at(r0, a, -0.58), at(SHAFT + 1.5, a, -0.58), 0.36, 0.40, "Oak", detail=1), beam(at(SHAFT + 1.0, a, -3.4), at(r0 + 1.6, a, -0.75), 0.26, 0.28, "Oak", detail=1)]
        m.append(beam(at(SHAFT + 0.8, a, -3.5), at(WALL + 0.3, a, -3.5), 0.30, 0.34, "Oak", detail=1))
    return wooden(m, 1770)


# --- 계단 ------------------------------------------------------------------------

def flight(side):
    """한 층을 오르는 계단. 발치가 0도이고 `side`쪽으로 48도 돌아 7을 오른다. 두 끝의 층계참까지 한 장이다."""
    foot, top = at(LANE, 0, 0.0), at(LANE, side * FLIGHT, STOREY)
    way = (top - foot) * (1, 0, 1)
    long = np.linalg.norm(way)
    way /= long
    right = np.cross(way, (0, 1, 0))
    on = lambda s, k, y=0.0: foot + way * s + right * k + (0, STOREY * s / long + y, 0)
    m, count = [], 28
    for k in range(count):
        s = long * (k + 0.5) / count
        p = on(s, 0, -0.03)
        w = STAIR - 0.05
        m.append(beam(p - right * w, p + right * w, long / count + 0.05, 0.075, "Dark" if g.dice.random() < 0.35 else "Oak", detail=0).tint(g.dice.uniform(0.62, 1.0)))
    for k in (-STAIR + 0.08, STAIR - 0.08):  # 옆판
        for a, b in zip((q := np.linspace(-0.2, long + 0.2, 5)), q[1:]):
            m.append(beam(on(a - 0.05, k, -0.14), on(b + 0.05, k, -0.14), 0.13, 0.42, "Oak", detail=1))
    for k in (0.0,):  # 가운데 받침
        for a, b in zip((q := np.linspace(0.2, long - 0.2, 4)), q[1:]):
            m.append(beam(on(a, k, -0.32), on(b, k, -0.32), 0.22, 0.26, "Oak", detail=1))
    for s in np.linspace(1.4, long - 1.4, 4):  # 벽에서 뻗어 계단을 멘 들보
        p = on(s, 0, -0.62)
        a = math.degrees(math.atan2(-p[2], p[0]))
        near = np.hypot(p[0], p[2]) - STAIR - 0.1
        m += [beam(at(near, a, p[1]), at(WALL + 0.35, a, p[1]), 0.28, 0.30, "Oak", detail=1), beam(at(WALL - 0.05, a, p[1] - 2.9), at(near + 2.0, a, p[1] - 0.1), 0.24, 0.24, "Oak", detail=1),
              hung(stone(0.55, 0.46, 0.85, 70, 0.04, 0.14, 7).move(0, 0, 0.05), a, p[1] - 3.1)]
    m.append(beam(on(-0.35, -STAIR, 0.02), on(-0.35, STAIR, 0.02), 0.55, 0.10, "Dark", detail=1))  # 발치의 디딤판
    for a0, a1, y in ((-8, 2, 0.0), (FLIGHT - 2, FLIGHT + 8, STOREY)):
        a0, a1 = (a0, a1) if side > 0 else (-a1, -a0)
        part = planks(LANE - HALF - 0.6, LANE + HALF + 0.6, a0, a1) + rib(LANE - HALF - 0.3, a0, a1, -0.23) + rib(LANE + HALF + 0.3, a0, a1, -0.23)
        if y:
            part += strut((a0 + a1) / 2, LANE - HALF - 0.6)
        m += [p.move(0, y, 0) for p in part]
    return wooden(m, 1800 + side)


def step():
    """축에서 뻗은 살 하나와 그 끝의 디딤널. x가 바깥이고 널의 가운데가 원점이다. 폭 0.9에 길이 3.8이다."""
    m = [beam((-1.9, -0.05, z), (1.9, -0.05, z), 0.43, 0.10, "Oak", detail=1) for z in (-0.225, 0.225)]
    m += [beam((-1.95, -0.22, 0), (1.8, -0.22, 0), 0.24, 0.26, "Oak", detail=1)]
    m += [block(0.08, 0.13, 0.94, "Iron").move(x, -0.055, 0) for x in (-1.6, 1.6)]
    return wooden(m, 1820)


def timber():
    """길이 1의 들보. 게임이 y로 늘인다."""
    return wooden([beam((0, 0, 0), (0, 1, 0), 0.42, 0.46, "Oak", (0, 0, 1), 2)], 1830)


# --- 놋쇠와 무쇠 -----------------------------------------------------------------

def turned(profile, slot, sides=32):
    """세운 축을 도는 토막. `profile`은 (높이, 반지름)이다."""
    return g.lathe(profile, slot, sides).spin(-90, "x")


def oiled(m, seed, dark=0.75):
    """기름때. 골과 아래쪽에 검게 앉았다."""
    m = g.shaded(m, far=0.8, rays=16, dark=0.3)
    n = g.solid_noise(m.p, 0.9, seed) + 0.6 * g.solid_noise(m.p * (1, 0.25, 1), 3.1, seed + 1)
    g.blend(m, ease(-0.1, 1.0, n) * dark, (0.34, 0.29, 0.24))
    m.c = np.clip(m.c, 0, 1)
    return m


def axle():
    """한 층 높이의 축. 무쇠 대에 놋쇠 테를 끼웠고 참나무를 둘러 쇠띠로 죄었다."""
    m = [turned([(0, 0.34), (STOREY, 0.34)], "Iron")]
    for y in (0.0, 3.4):
        for k in range(10):
            q = math.radians(36 * k)
            p = np.array((0.48 * math.cos(q), y + 0.45, 0.48 * math.sin(q)))
            m.append(beam(p, p + (0, 2.55, 0), 0.31, 0.20, "Dark" if k % 3 == 0 else "Oak", (math.cos(q), 0, math.sin(q)), 1))
        m += [turned([(y + h, 0.55), (y + h, 0.64), (y + h + 0.14, 0.64), (y + h + 0.14, 0.55)], "Iron") for h in (0.7, 1.65, 2.6)]
        m.append(turned([(y + 0.02, 0.35), (y + 0.02, 0.70), (y + 0.10, 0.76), (y + 0.30, 0.76), (y + 0.40, 0.66), (y + 0.42, 0.35)], "Brass"))
    return oiled(v.refine(join(m), 0.7), 1840)


def bell():
    """헌 놋쇠 종. 입의 반지름이 1이고 고리의 꼭대기가 원점이다. 추가 없고 입은 헌 베와 밧줄로 동여맸다."""
    side = [(-1.62, 0.90), (-1.60, 1.0), (-1.50, 0.985), (-1.34, 0.88), (-1.15, 0.775), (-0.90, 0.69), (-0.62, 0.63), (-0.46, 0.585), (-0.36, 0.50), (-0.30, 0.36), (-0.27, 0.16), (-0.26, 0.0)]
    m = [turned(side, "Brass", 40), turned([(y, r - 0.07) for y, r in reversed(side[:-3])], "Brass", 40).tint(0.4)]
    m += [turned([(y - h, r - 0.02), (y - h, r + 0.018), (y + h, r + 0.016), (y + h, r - 0.03)], "Brass", 40) for y, r, h in ((-1.42, 0.945, 0.018), (-1.36, 0.905, 0.012), (-0.58, 0.622, 0.016), (-0.50, 0.602, 0.010))]
    for k in range(6):  # 고리 여섯
        q = 60 * k
        m.append(v.hoop(0.12, 0.05).scale(1, 1.25, 1).tint(1.0).move(0.13, -0.14, 0).spin(q))
    for p in m[-6:]:
        p.m[:] = v.SLOTS.index("Brass")
    # 입을 막은 베와, 그것을 둘러 묶은 밧줄 세 겹
    cloth = turned([(-1.66, 0.0), (-1.70, 0.55), (-1.67, 0.96), (-1.57, 1.035), (-1.44, 0.985), (-1.33, 0.93), (-1.30, 0.90)], "Dark", 40)
    q = np.arctan2(cloth.p[..., 2], cloth.p[..., 0])
    fold = 1 + 0.018 * np.sin(q * 17) + 0.014 * np.sin(q * 29 + 1) + 0.03 * ease(-1.36, -1.30, cloth.p[..., 1]) * np.sin(q * 11)
    cloth.p[..., [0, 2]] *= fold[..., None]
    m.append(v.smooth(cloth, 50).tint(0.95, 0.88, 0.74))
    for k, y in enumerate((-1.47, -1.43, -1.39)):
        ring = [(y + 0.022 * math.sin(t), 0.985 - 0.035 * k + 0.022 * math.cos(t)) for t in np.linspace(0, 2 * math.pi, 7)]
        m.append(turned(ring, "Oak", 40).tint(0.8))
    return oiled(v.refine(join(m), 0.4), 1850, 0.6)


def yoke():
    """종을 멘 틀. 원점이 종의 고리이고, 네 다리가 밑으로 3.6 내려간다. 종의 반지름 1.6까지 든다."""
    m = [beam((-2.6, 0.18, 0), (2.6, 0.18, 0), 0.42, 0.46, "Oak", detail=2)]
    for x in (-2.1, 2.1):
        m += [beam((x, -3.6, z), (x, 0.0, z * 0.12), 0.30, 0.32, "Oak", (1, 0, 0), 1) for z in (-1.7, 1.7)]
        m.append(beam((x, -2.2, -1.15), (x, -2.2, 1.15), 0.20, 0.24, "Dark", detail=1))
        m.append(block(0.36, 0.60, 0.50, "Iron").move(x, 0.16, 0))
    m += [block(0.07, 0.52, 0.54, "Iron").move(x, 0.14, 0) for x in (-0.22, 0.22)]
    return wooden(m, 1860)


def cog():
    ring = lambda z0, z1, r0, r1, slot="Brass": g.lathe([(z0, r0), (z0, r1), (z1, r1), (z1, r0), (z0, r0)], slot, 48)
    m = [ring(-0.055, 0.055, 0.78, 0.915), ring(-0.08, 0.08, 0.13, 0.24), ring(-0.12, 0.12, 0.0, 0.10, "Iron"), ring(-0.07, 0.07, 0.76, 0.80)]
    for k in range(4):
        q = math.radians(90 * k + 12)
        a, b = np.array((math.cos(q), math.sin(q), 0)), np.array((-math.sin(q), math.cos(q), 0))
        for s in np.linspace(0.22, 0.78, 6)[:-1]:  # 휜 살
            bow = lambda t: a * t + b * 0.10 * math.sin((t - 0.22) / 0.56 * math.pi)
            m.append(v.bar(bow(s), bow(s + 0.115), 0.085, "Brass"))
    for k in range(24):
        q = 360 / 24 * k
        long = 0.05 if k in (5, 17) else 0.10 - g.dice.uniform(0, 0.012)
        tooth = block(long, 0.125, 0.105, "Brass")
        tooth.p[..., 1] *= 1 - 0.38 * (tooth.p[..., 0] > 0)[..., None][..., 0]
        m.append(tooth.move(0.905 + long / 2, 0, 0).spin(q, "z"))
    return m


def wheel():
    """반지름 1의 놋쇠 톱니바퀴. xy 평면에 서고 이가 스물넷이다. 살은 넷이고 이 몇은 닳았다."""
    return oiled(v.refine(join(cog()), 0.25), 1870)


def key():
    """태엽 손잡이의 기둥. 원점이 바닥이고 `BelCrank`의 축이 y 1에 z로 걸린다. 손잡이는 +z 쪽이다."""
    m = [stone(0.92, 0.24, 1.16, 70, 0.04, 0.14, 7).move(0, 0.10, 0)]
    for z in (-0.36, 0.36):
        m += [beam((0, 0.15, z), (0, 1.56, z), 0.24, 0.17, "Oak", (1, 0, 0), 1), block(0.30, 0.20, 0.21, "Iron").move(0, 1.0, z), block(0.28, 0.09, 0.21, "Iron").move(0, 0.32, z)]
        m += [beam((x, 0.20, z), (x * 0.2, 0.84, z), 0.11, 0.11, "Dark", detail=1) for x in (-0.38, 0.38)]
    m += [beam((0, 1.50, -0.52), (0, 1.50, 0.52), 0.17, 0.15, "Oak", detail=1), v.bar(np.array((0.02, 1.44, 0.17)), np.array((0.20, 1.27, 0.17)), 0.06, "Iron")]
    return wooden(m, 1880, 0.4)


def crank():
    """태엽의 축. 원점이 축이고 z를 돈다. 놋쇠 톱니와 사슬을 감은 북과 손잡이가 함께 돈다."""
    lathe = lambda profile, slot: g.lathe(profile, slot, 24)
    m = [p.scale(0.33, 0.33, 0.6).move(0, 0, 0.17) for p in cog()]
    m += [lathe([(-0.24, 0), (-0.24, 0.20), (-0.20, 0.20), (-0.20, 0.12), (0.06, 0.12), (0.06, 0.20), (0.10, 0.20), (0.10, 0)], "Oak"), lathe([(-0.50, 0), (-0.50, 0.045), (0.64, 0.045), (0.64, 0)], "Iron")]
    for z in (-0.165, -0.115, -0.065, -0.015, 0.03):
        m.append(lathe([(z + 0.023 * math.sin(t), 0.140 + 0.023 * math.cos(t)) for t in np.linspace(0, 2 * math.pi, 7)], "Iron"))
    m += [block(0.075, 0.52, 0.055, "Iron").move(0, 0.20, 0.60), lathe([(0.62, 0), (0.62, 0.040), (0.76, 0.050), (0.92, 0.040), (0.94, 0)], "Oak").move(0, 0.41, 0)]
    return oiled(v.refine(join(m), 0.2), 1890)


MODELS = {
    **{f"BelWall{n}": (lambda n=n: wall(n)) for n in range(4)},
    "BelWallGate": gate, "BelDoor": door, "BelOuter": lambda: outer(False), "BelOuterGate": lambda: outer(True), "BelParapet": parapet,
    "BelLane": lane, "BelDeck": lambda: deck(0), "BelDeckB": lambda: deck(1), "BelDeckIn": inner, "BelDeckMid": middle, "BelBridge": bridge, "BelTongue": lambda: tongue(8.3), "BelTongueB": lambda: tongue(6.2),
    "BelFlight": lambda: flight(1), "BelFlightB": lambda: flight(-1), "BelStep": step, "BelBeam": timber,
    "BelAxle": axle, "BelBell": bell, "BelYoke": yoke, "BelWheel": wheel, "BelKey": key, "BelCrank": crank,
}


def brass(iron):
    """무쇠 그림의 결로 지은 헌 놋쇠. 닳은 데가 누렇고 골에 푸른 녹과 그을음이 앉았다."""
    base, skin = iron
    size = base.shape[0]
    light = base[..., :3].mean(2)
    light = (light - light.mean()) / max(light.std(), 1e-6)
    y, x = np.mgrid[0:size, 0:size] / size * 64  # 잡음의 주기가 64칸이라 이어진다
    wide = v.noise(x / 4, y / 4, 41) * 0.5 + v.noise(x, y, 42) * 0.5
    fine = v.noise(x * 4, y * 4, 43)
    tone = np.clip(0.46 + 0.22 * light + 0.14 * wide + 0.12 * fine, 0, 1)[..., None]
    rgb = np.array((0.105, 0.075, 0.045)) * (1 - tone) + np.array((0.52, 0.385, 0.20)) * tone
    green = (ease(0.45, 1.0, -light * 0.4 + wide * 0.7 + 0.3 * fine) * 0.45)[..., None]
    rgb = rgb * (1 - green) + np.array((0.17, 0.235, 0.19)) * green
    return np.dstack([rgb, np.ones((size, size))]), skin


def build(path, models, only="", own=True):
    """모형을 지어 `path`에 적는다. `own`이 아니면 그림 없이 재질의 이름만 적는다."""
    v.bpy.ops.wm.read_factory_settings(use_empty=True)
    here = Path(__file__).parent
    v.BEAMS = [hewn(3, 1), hewn(8, 2), hewn(16, 3)]
    meshes, total = {}, 0
    for seed, (name, make) in enumerate(models.items()):
        if only and name not in only.split(","):
            continue
        g.dice, v.rng, loft.dice = (np.random.default_rng(k + seed) for k in (4100, 4300, 4500))
        m = meshes[name] = make()
        lo, hi = m.bounds()
        total += len(m.p)
        assert np.isfinite(m.p).all() and np.isfinite(m.u).all(), name
        print(f"{name:12} {len(m.p):6} {lo.round(2).tolist()} {hi.round(2).tolist()}", flush=True)
    sheets = {}
    if own:
        sheets = kept(here / "gutter.glb") | {"Slate": kept(here / "village.glb")["Slate"]}
        sheets["Brass"] = brass(sheets["Iron"])
    v.write(path, meshes, sheets)
    print("삼각형", total, "크기", round(Path(path).stat().st_size / 1e6, 1), "MB")


if __name__ == "__main__":
    build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1])
