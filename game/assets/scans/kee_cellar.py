"""옛 성의 방4 "지하실"에만 있는 것. 키 눈금을 새긴 판, 삭은 돛천, 침상과 등의 그을음, 부목, 부러진 비계, 돌 비탈과 들창, 석회에 묻힌 빗장 문.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/kee_cellar.py -- game/assets/scans/kee_cellar.glb [이름,이름]

- 연장은 `keep.py`의 것이고 그림은 `keep.glb`의 것을 함께 쓴다. 새 이름은 `Cel`로 시작한다.
- 벽에 붙는 것은 z를 보고 벽의 낯이 z 0이다. 나머지는 밑의 가운데가 원점이다.
- 치수는 `sim/src/keep/cellar.rs`의 `OPENING`, `LINTEL`, `RAMP`, `CLIMB`, `LANDING`, `HATCH`, `WRECK`, `BARS`를 따른다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import keep  # noqa: E402
from keep import INK, LIME, b, beam, block, ease, finish, g, join, loft, noise, quads, skinned, stone, v, well  # noqa: E402

SPAN, LINTEL = 5.8, 3.1  # 돛천을 건 어귀의 폭과 높이
HALF, RUN, FLAT, HIGH = 1.25, 8.2, 3.2, 3.9  # 비탈의 반폭, 오르는 길이, 위의 평평한 길이, 높이
LEAF, DOOR = 2.05, 3.15  # 문짝 하나의 폭과 높이
g.SCALE |= {"Plaster": 1.6, "Bark": 0.6, "Iron": 0.45}
TOP = 1.43  # 맨 윗눈금. 장여의 정수리(`jangyeo.glb`)와 같다


def soot(x0, y0, x1, y1, z, tone, uv=(0.5, 0.5)):
    """벽에 앉은 숯이나 그을음 한 조각."""
    return quads([(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)], [(0, 1, 2, 3)], "Rubble", [uv] * 4).tint(*tone)


def stain(shape, wide, high, z, dark, seed, grid=44):
    """벽의 낯에 번진 그을음. `shape(x, y)`가 0..1의 짙기를 정하고, 옅은 데는 짓지 않는다. 돌의 결이 비치게 돌 그림을 입힌다."""
    xs, ys = np.linspace(-wide / 2, wide / 2, grid), np.linspace(0, high, grid)
    x, y = np.meshgrid(xs, ys, indexing="ij")
    k = lambda i, j: i * grid + j
    much = np.clip(shape(x, y) + 0.12 * noise(x * 9 + 7, y * 9 + 7, seed), 0, 1)
    faces = [(k(i, j), k(i + 1, j), k(i + 1, j + 1), k(i, j + 1)) for i in range(grid - 1) for j in range(grid - 1) if much[i:i + 2, j:j + 2].max() > 0.30]
    m = quads(np.stack([x, y, np.full_like(x, z)], -1).reshape(-1, 3), faces, "Plaster", np.stack([x / 1.3, -y / 1.3], -1).reshape(-1, 2))
    at = np.clip(shape(m.p[..., 0], m.p[..., 1]) + 0.12 * noise(m.p[..., 0] * 9 + 7, m.p[..., 1] * 9 + 7, seed), 0, 1)[..., None]
    pale = np.array((0.58, 0.47, 0.33))
    m.c = pale * (1 - at) + np.array(dark) * at
    return m


# --- 키 눈금 ---------------------------------------------------------------------

def marks():
    """막내의 키를 해마다 새긴 참나무 판. 밑에서 셋은 두 사람이 곱게, 그 위의 일곱은 혼자 등을 대고 서툴게 그었다. 새것일수록 숯이 짙다."""
    wide, tall, deep = 0.62, 1.86, 0.07
    m = [beam((x, 0.02, deep / 2), (x, tall + e, deep / 2), 0.315, deep, "Oak", (0, 0, 1), 1).tint(t) for x, e, t in ((-0.158, 0.0, 1.0), (0.158, 0.05, 0.86))]
    m += [beam((-wide / 2 - 0.05, y, 0.03), (wide / 2 + 0.05, y, 0.03), 0.09, 0.06, "Dark", (0, 1, 0), 0) for y in (0.10, tall - 0.12)]
    m += [block(0.03, 0.03, 0.03, "Iron").spin(20, "z").move(x, y, deep + 0.03) for y in (0.10, tall - 0.12) for x in (-0.27, 0.27)]
    m = b.oiled(b.wooden(m, 4100, 0.12), 4102, 0.25)
    cuts = []
    low = 0.92
    for n in range(8):
        y = low + (TOP - low) * (n / 7) ** 0.92
        fresh = n / 7
        own = n < 1
        tilt = 0.0 if own else (-1) ** n * (1.2 + 0.5 * (n % 3))
        long = (0.40, 0.30, 0.34, 0.27, 0.33, 0.29, 0.36, 0.44)[n]
        x0 = -0.17 + 0.02 * (n % 3)
        # 칼로 판 골: 위아래의 두 비탈과 어두운 밑. 갓 판 데일수록 속살이 밝다.
        pale = np.array((0.95, 0.74, 0.46)) * (0.55 + 0.45 * fresh)
        deepest = 0.012 + 0.004 * (n == 7)
        cut = [quads([(0, 0.013, 0.004), (0, 0.0, -deepest + 0.012), (long, 0.0, -deepest + 0.012), (long, 0.010, 0.004)], [(0, 1, 2, 3)], "Oak", [(0.1, 0.1), (0.1, 0.12), (0.3, 0.12), (0.3, 0.1)]).tint(*pale)]
        cut += [soot(-0.004, -0.010 - 0.004 * fresh, long + 0.004, 0.004, 0.0045, np.array((0.055, 0.045, 0.04)) * (3.2 - 2.2 * fresh))]
        cuts += [c.spin(tilt, "z").move(x0, y, deep + 0.004) for c in cut]
        # 그해의 수만큼 짧은 금을 곁에 그었다.
        for k in range(n):
            cuts.append(soot(-0.0035, -0.028, 0.0035, 0.028, 0.0, np.array((0.06, 0.05, 0.045)) * (3.0 - 2.0 * fresh)).spin(g.dice.normal(4, 5), "z").move(x0 + long + 0.035 + 0.022 * k, y + g.dice.normal(0, 0.004), deep + 0.008))
    # 해마다 등을 댄 자리가 반들거리고, 손자국의 숯이 번졌다.
    x, y, z = np.moveaxis(m.p, 2, 0)
    g.blend(m, np.exp(-(x / 0.16) ** 2) * ease(0.5, 0.9, y) * ease(1.55, 1.2, y) * (z > 0.05), (0.62, 0.52, 0.42))
    return join([m] + cuts)


# --- 돛천 ------------------------------------------------------------------------

def veil(k):
    """어귀에 건 삭은 돛천의 한 폭. 윗변의 가운데가 원점이고 아래로 늘어진다. 가장자리가 해졌고 기운 자리가 있다."""
    wide = SPAN / 5 + 0.10
    s, t = np.meshgrid(np.linspace(0, 1, 22), np.linspace(0, 1, 30), indexing="ij")
    fold = 0.055 * np.sin(s * 15 + 1.6 * noise(s * 2 + k, t * 2 + 5, 60 + k) + k) * (0.35 + 0.65 * t)
    hem = 0.10 * noise(s * 9 + 3 * k, t * 0 + 3, 70 + k) * t
    sag = -0.05 * np.sin(math.pi * s) * (1 - t)
    p = np.stack([(s - 0.5) * wide * (1 - 0.05 * t), sag - (LINTEL - 0.12) * t + hem, fold], -1)
    m = join(well.cloth(p, np.stack([s * 1.2, t * 3.0], -1), (0.80, 0.68, 0.48), 80 + k))
    x, y, z = np.moveaxis(m.p, 2, 0)
    g.blend(m, ease(-2.0, -3.0, y + 0.25 * noise(x * 3 + 5, y + 5, 90 + k)) * 0.8, (0.42, 0.34, 0.25))
    g.blend(m, ease(0.35, 0.8, noise(x * 1.7 + 9, y * 0.8 + 9, 92 + k)) * 0.6, (0.55, 0.44, 0.30))
    q = np.array((0.18 * (-1) ** k, -1.0 - 0.32 * k, 0.0))
    at = lambda u, w: q + (u, w, 0.075)
    patch = quads([at(-0.16, -0.18), at(0.17, -0.16), at(0.15, 0.17), at(-0.17, 0.15)], [(0, 1, 2, 3)], "Canvas", [(0, 0), (0.3, 0), (0.3, 0.3), (0, 0.3)]).tint(0.95, 0.78, 0.52)
    rings = [v.hoop(0.045, 0.014).move(x, 0.045, 0) for x in (-wide * 0.42, 0.0, wide * 0.42)]
    return join([m, patch] + rings)


def heap():
    """바닥에 흘러내려 쌓인 돛천. 길이가 x이고 가운데는 밟혀 납작하다."""
    s, t = np.meshgrid(np.linspace(-1, 1, 70), np.linspace(-1, 1, 26), indexing="ij")
    x = s * (SPAN / 2 + 0.1)
    edge = (1 - np.abs(t) ** 3) * (1 - np.abs(s) ** 9)
    ridge = 0.5 + 0.5 * np.sin(t * 9 + 2.4 * noise(x * 0.9 + 9, t * 2 + 5, 130) + 0.5 * x)
    # 사람이 지나는 가운데는 낮고 두 끝은 두둑하다.
    high = 0.045 + 0.20 * ease(0.45, 0.95, np.abs(s))
    y = 0.012 + edge * high * (0.30 + 0.70 * ridge)
    z = t * (0.52 + 0.14 * noise(x * 1.3 + 5, t * 0 + 5, 131))
    m = join(well.cloth(np.stack([x, y, z], -1)[:, ::-1], np.stack([x * 0.6, t], -1), (0.78, 0.65, 0.45), 132))
    g.blend(m, 1 - ease(0.03, 0.14, m.p[..., 1]), (0.45, 0.38, 0.30))
    return b.sooty(m, 133, strength=0.35)


# --- 침상과 머리맡 ---------------------------------------------------------------

def bed(full):
    """벽에 머리를 댄 침상. 머리가 -z 끝이고 길이 2.1이다. 빈 것은 이불을 걷어 두었고, 누운 것은 발치만 덮은 이불 위로 사람을 놓는다."""
    w, long, h = 0.96, 2.10, 0.34
    m = []
    for x in (-w / 2, w / 2):
        for z, up in ((0.05, 0.86), (long - 0.05, 0.52)):
            m.append(beam((x, 0, z), (x, up, z), 0.10, 0.10, "Oak", (0, 0, 1), 1))
        m.append(beam((x, h - 0.05, 0.02), (x, h - 0.05, long - 0.02), 0.07, 0.17, "Oak", detail=1))
    m += [beam((-w / 2, y, z), (w / 2, y, z), 0.05, t, "Dark", detail=0) for y, z, t in ((h - 0.05, 0.05, 0.16), (0.66, 0.05, 0.22), (h - 0.05, long - 0.05, 0.16))]
    m += [beam((-w / 2, h - 0.03, z), (w / 2, h - 0.03, z), 0.12, 0.03, "Dark", detail=0) for z in np.linspace(0.2, long - 0.2, 8)]
    wood = b.wooden(m, 4200, 0.5)
    s, t = np.meshgrid(np.linspace(0, 1, 16), np.linspace(0, 1, 28), indexing="ij")
    puff = ease(0, 0.14, np.minimum(s, 1 - s)) ** 0.5 * ease(0, 0.07, np.minimum(t, 1 - t)) ** 0.5
    x, z = (s - 0.5) * (w - 0.10), 0.09 + (long - 0.18) * t
    # 일곱 해를 누웠던 자국이 등과 엉덩이에서 꺼졌다.
    dent = 0.05 * np.exp(-(x / 0.24) ** 2) * (np.exp(-((z - 0.72) / 0.34) ** 2) + 0.8 * np.exp(-((z - 1.2) / 0.3) ** 2))
    soft = well.cloth(np.stack([x, h + 0.13 * puff - dent + 0.012 * noise(x * 7 + 5, z * 6 + 5, 140), z], -1)[:, ::-1], np.stack([s, t * 2], -1), (0.88, 0.76, 0.54), 141)
    lump = lambda s, t: np.sqrt(np.maximum(1 - (2 * s - 1) ** 4, 0) * np.maximum(1 - (2 * t - 1) ** 4, 0))
    s, t = np.meshgrid(np.linspace(0, 1, 14), np.linspace(0, 1, 9), indexing="ij")
    x, z = (s - 0.5) * 0.66, 0.13 + 0.34 * t
    soft += well.cloth(np.stack([x, h + 0.10 + 0.12 * lump(s, t) - 0.05 * np.exp(-(x / 0.13) ** 2), z], -1)[:, ::-1], np.stack([s, t * 0.5], -1), (0.98, 0.88, 0.70), 142)
    s, t = np.meshgrid(np.linspace(-1, 1, 30), np.linspace(0, 1, 30), indexing="ij")
    if full:
        # 발에서 턱 밑까지 덮은 이불. 팔과 다리가 솟았고 양옆으로 늘어진다.
        z = 0.74 + 1.34 * t
        over = np.abs(s) * 0.64
        body = 0.33 * np.exp(-(over / 0.43) ** 6) * (1 - 0.30 * ease(0.35, 0.8, t)) + 0.05 * np.exp(-((over - 0.11) / 0.07) ** 2) * ease(0.3, 0.6, t)
        y = h + 0.15 + body - np.maximum(over - 0.47, 0) * 1.5
        y -= (0.13 + body) * ease(0.90, 1.0, t)  # 발치에서 요 밑으로 접어 넣었다
        x = np.sign(s) * np.minimum(over, 0.50 + 0.03 * noise(z * 5, s * 2 + 5, 143))
    else:
        # 발치로 걷어 접은 이불.
        z = 1.42 + 0.56 * t
        x = s * 0.53
        y = h + 0.13 + 0.10 * np.sin(math.pi * np.clip(t * 1.05, 0, 1)) ** 0.5 + 0.025 * np.sin(t * 26 + 2 * noise(x * 3 + 5, t + 5, 144)) - 0.20 * ease(0.86, 1.0, np.abs(s))
    y = y + 0.018 * noise(x * 5 + 5, z * 4 + 5, 145)
    soft += well.cloth(np.stack([x, y, z], -1)[:, ::-1], np.stack([s * 0.6, z], -1), (0.62, 0.46, 0.30), 146)
    return join([wood, b.sooty(join(soft), 147, strength=0.25)])


def peg(square):
    """벽의 못과, 거기 일곱 해 걸려 있던 등이 남긴 그을음. 등의 몸이 가린 데만 벽의 제 빛깔이다. 못이 원점에서 1.62 위에 있다."""
    y0 = 1.62
    def shape(x, y):
        d = y - y0
        plume = np.exp(-(x / (0.15 + 0.16 * ease(-0.1, 0.9, d))) ** 2) * ease(-0.34, -0.10, d) * ease(1.0, 0.15, d)
        body = (np.maximum(np.abs(x) / 0.105, np.abs(d + 0.17) / 0.15) if square else np.sqrt((x / 0.115) ** 2 + ((d + 0.17) / 0.135) ** 2))
        ring = np.exp(-((body - 1.18) / 0.22) ** 2)
        return np.where(body < 0.98, 0.0, np.clip(1.05 * plume + 0.95 * ring, 0, 1))
    m = [stain(shape, 1.0, 2.75, 0.125, (0.045, 0.034, 0.028), 4300 + square, 76)]
    hook = [block(0.12, 0.16, 0.05, "Iron").move(0, y0, 0.12), g.rod((0, y0, 0.12), (0, y0 - 0.01, 0.25), 0.013), g.rod((0, y0 - 0.01, 0.25), (0, y0 + 0.05, 0.27), 0.012)]
    return join(m + [b.oiled(join(hook), 4310, 0.4)])


def splints():
    """해마다 한 묶음씩 갈아 댄 부목 일곱. 벽의 장대에 걸었다. 왼쪽이 첫해의 것이고 가장 거칠며, 오른쪽으로 갈수록 곱게 깎고 짧다."""
    wide = 3.3
    m = [beam((-wide / 2 - 0.15, 1.92, 0.17), (wide / 2 + 0.15, 1.90, 0.17), 0.07, 0.07, "Dark", detail=1)]
    m += [beam((x, 1.90, 0.0), (x, 1.90, 0.24), 0.08, 0.10, "Oak", detail=0) for x in (-1.35, 0.0, 1.35)]
    cord = []
    for n in range(7):
        x, long = -wide / 2 + 0.28 + 0.46 * n, 0.98 - 0.035 * n
        lean = g.dice.normal(0, 1.2)
        one = [beam((q, -0.12, z), (q + g.dice.normal(0, 0.008), -0.12 - long * g.dice.uniform(0.94, 1.0), z), 0.066, 0.018, "Oak" if (n + k) % 2 else "Dark", (0, 0, 1), 0).tint(0.62 + 0.06 * n) for k, (q, z) in enumerate(((-0.075, 0.03), (0.0, 0.045), (0.076, 0.03), (-0.04, -0.02), (0.04, -0.02)))]
        # 두 군데를 헌 붕대로 친친 감았다.
        for y in (-0.30, -0.12 - long * 0.78):
            for k in range(3):
                cord.append(v.rope([(p, y - 0.036 * k, q) for p, q in v.girdle(0.125, 0.075, 0.6)], 0.021, True).tint(1.15, 1.02, 0.82).spin(lean, "z").move(x, 1.88, 0.22))
        cord.append(v.rope([(0, 0.05, -0.05), (0.03, 0.02, 0.0), (0.02, -0.14, 0.02), (-0.02, -0.29, 0.06)], 0.010).spin(lean, "z").move(x, 1.88, 0.22))
        m += [p.spin(lean, "z").move(x, 1.88, 0.22) for p in one]
    return join([b.wooden(m, 4400, 0.4)] + cord)


def stool():
    """침상 곁의 걸상. 잔 하나와 타고 있는 낮은 초 하나. 불꽃은 게임이 (0.10, 0.60, 0)에 그린다."""
    m = [g.rod((0.13 * math.cos(q), 0.42, 0.13 * math.sin(q)), (0.21 * math.cos(q), 0.0, 0.21 * math.sin(q)), 0.022, "Oak") for q in (0.5, 2.6, 4.7)]
    m.append(b.turned([(0.41, 0.0), (0.41, 0.215), (0.455, 0.22), (0.465, 0.20), (0.46, 0.0)], "Oak", 22))
    wood = b.wooden(m, 4500, 0.2)
    cup = b.turned([(0.0, 0.0), (0.0, 0.034), (0.03, 0.043), (0.085, 0.045), (0.088, 0.041), (0.03, 0.037), (0.025, 0.0)], "Brass", 20).move(-0.08, 0.462, 0.04).tint(0.75, 0.62, 0.5)
    tea = b.turned([(0.07, 0.0), (0.0695, 0.040)], "Rubble", 18).move(-0.08, 0.462, 0.04).tint(0.22, 0.12, 0.06)
    wax = b.turned([(0.0, 0.0), (0.0, 0.052), (0.012, 0.045), (0.02, 0.028), (0.105, 0.024), (0.11, 0.018), (0.10, 0.0)], "Plaster", 16).tint(1.5, 1.35, 1.0).move(0.10, 0.462, 0)
    drip = [stone(0.03, 0.05, 0.02, 12, 0.008, 0.01, 1, "Plaster").tint(1.4, 1.25, 0.95).move(0.10 + 0.026 * math.cos(q), 0.485, 0.026 * math.sin(q)) for q in (0.4, 2.2, 4.1)]
    return join([wood, cup, tea, wax] + drip)


# --- 비계와 끌대 -----------------------------------------------------------------

def pole(a, to, r, slot="Oak"):
    """껍질만 벗긴 장대. 굵기가 고르지 않다."""
    a, to = np.asarray(a, float), np.asarray(to, float)
    long = np.linalg.norm(to - a)
    m = g.lathe([(0, 0), (0, r)] + [(long * t, r * g.dice.uniform(0.86, 1.08)) for t in (0.25, 0.5, 0.75)] + [(long, r * 0.92), (long, 0)], slot, 9)
    return v.wood(m, slot, "z").turn(np.roll(v.basis(to - a, (0.01, 0.02, 1)), 1, 1), a)


def snapped(a, to, seed, slot="Oak", w=0.11):
    """찢어지듯 부러진 장대. `to` 쪽 끝이 결을 따라 갈라졌다."""
    a, to = np.asarray(a, float), np.asarray(to, float)
    way = (to - a) / np.linalg.norm(to - a)
    dice = np.random.default_rng(seed)
    out = [pole(a, to, w * 0.62, slot)]
    side = np.cross(way, (0.3, 0.2, 1.0))
    side /= np.linalg.norm(side)
    up = np.cross(way, side)
    for k in range(5):
        q = dice.uniform(0, math.tau)
        root = to + (side * math.cos(q) + up * math.sin(q)) * w * 0.32 - way * 0.05
        out.append(beam(root, root + way * dice.uniform(0.10, 0.34) + (side * math.cos(q) + up * math.sin(q)) * 0.02, 0.035, 0.028, "Oak", detail=0).tint(1.3))
    return out


def lash(at, r, turns, seed, along=(0, 1, 0)):
    """매듭이 친친 감은 줄. 일곱 해가 지나도 그대로다."""
    m = []
    frame = v.basis(along, (0.02, 0.01, 1))
    for k in range(turns):
        ring = [frame @ np.array((r * math.cos(q), 0.030 * (k - turns / 2) + 0.006 * math.sin(q * 2 + k), r * math.sin(q))) + at for q in np.linspace(0, math.tau, 15)[:-1]]
        m.append(v.rope(ring, 0.018, True))
    # 십자로 한 번 더 돌려 맨 데.
    for s in (-1, 1):
        ring = [frame @ np.array((r * 1.12 * math.cos(q), s * r * 0.9 * math.cos(q), r * 1.12 * math.sin(q))) + at for q in np.linspace(0, math.tau, 15)[:-1]]
        m.append(v.rope(ring, 0.018, True))
    return m


def frayed(path, r, seed):
    """끊긴 줄. 끝에서 올이 풀렸다."""
    dice = np.random.default_rng(seed)
    path = np.asarray(path, float)
    m = [v.rope(v.curve([tuple(p) for p in path], 40), r)]
    tip, way = path[-1], path[-1] - path[-2]
    way /= np.linalg.norm(way)
    for _ in range(7):
        side = dice.normal(0, 0.55, 3)
        m.append(v.rope([tip - way * 0.03, tip + way * 0.07 + side * 0.03, tip + way * 0.15 + side * 0.11 - np.array((0, 0.04, 0))], r * 0.34))
    return m


def tier(n):
    """부러진 비계 한 단. 두 장대에 가로대와 발판을 걸었고, 가운데에서 꺾였다. 가로대에 `n`만큼 줄이 감겼고 단마다 끌로 새긴 금이 `n`개다. 줄은 매듭에서 풀리지 않았고, 매지 않은 데에서 끊겼다."""
    w, h = 1.36, 2.05
    m, cord = [], []
    for s, high in ((-1, h), (1, h * 0.86)):
        m += snapped((s * w / 2, 0, 0), (s * w / 2 + 0.06 * s, high, 0.03), 500 + n * 7 + s)
    bar = 0.52 + 0.30 * n
    m += [pole((-w / 2 - 0.26, bar, 0.10), (w / 2 + 0.24, bar + 0.05, 0.10), 0.055, "Dark"), pole((-w / 2 - 0.12, 0.26, -0.08), (w / 2 + 0.18, 0.22, -0.08), 0.05, "Oak")]
    m += snapped((-w / 2 + 0.05, 0.18, 0.12), (w / 2 - 0.35, bar + 0.62, 0.15), 520 + n, "Dark", 0.09)
    # 발판은 한 장이 걸려 있고 한 장은 두 동강 났다.
    m += [beam((-w / 2 - 0.1, bar + 0.09, 0.22), (w / 2 + 0.1, bar + 0.13, 0.22), 0.26, 0.05, "Oak", (0, 1, 0), 1).tint(0.8)]
    m += [beam((-w / 2 - 0.1, bar + 0.10, 0.48), (-0.05, bar + 0.02, 0.50), 0.24, 0.05, "Dark", (0, 1, 0), 1), beam((0.10, bar - 0.06, 0.52), (w / 2, bar - 0.40, 0.60), 0.24, 0.05, "Dark", (0, 1, 0), 1)]
    m += [beam((-0.06, bar + 0.02, 0.42 + 0.05 * k), (0.05 + 0.05 * (k % 2), bar - 0.02 * k, 0.43 + 0.05 * k), 0.03, 0.02, "Oak", detail=0).tint(1.3) for k in range(4)]
    for s in (-1, 1):
        cord += lash(np.array((s * w / 2, bar + 0.02, 0.05)), 0.115, 6, n)
    # 가운데를 지나던 굵은 밧줄은 다른 데에서 끊겼다.
    cord += frayed([(w / 2 - 0.02, bar + 0.05, 0.15), (w / 2 - 0.20, bar + 0.46, 0.18), (w / 2 - 0.10, bar + 0.86, 0.20), (w / 2 + 0.07, bar + 0.62, 0.30), (w / 2 + 0.05, bar + 0.30, 0.34)], 0.030, 540 + n)
    wood = b.wooden(m, 4600 + n, 0.5)
    cut = [soot(-0.008, -0.05, 0.008, 0.05, 0.0, (0.05, 0.035, 0.03)).spin(12, "z").move(-w / 2 - 0.03 + 0.03 * k, 0.40, 0.095) for k in range(n)]
    return join([wood] + cord + cut)


def sled():
    """품삯을 셈하는 사람이 밤새 끌던 끌대. 두 활대가 닳아 번들거리고, 멜빵이 앞에 늘어졌다. +z가 앞이다."""
    m = []
    for x in (-0.36, 0.36):
        path = [(z, 0.06 + 0.30 * ease(0.6, 1.15, z) ** 1.5) for z in np.linspace(-1.05, 1.15, 14)]
        for (z0, y0), (z1, y1) in zip(path, path[1:]):
            m.append(beam((x, y0, z0 - 0.01), (x, y1, z1 + 0.01), 0.075, 0.10, "Dark", detail=0))
        m += [beam((x, 0.08, z), (x, 0.26, z), 0.07, 0.07, "Oak", (0, 0, 1), 0) for z in (-0.85, 0.0, 0.6)]
    m += [beam((-0.42, 0.27, z), (0.42, 0.27, z), 0.09, 0.07, "Oak", detail=0) for z in (-0.85, 0.0, 0.6, 1.10)]
    m += [beam((x, 0.325, -1.0), (x + 0.01, 0.325, 0.86), 0.17, 0.035, "Oak" if k % 2 else "Dark", (0, 1, 0), 1) for k, x in enumerate(np.linspace(-0.33, 0.33, 4))]
    strap = [v.rope(v.curve([(s * 0.33, 0.33, 1.12), (s * 0.42, 0.10, 1.45), (s * 0.20, 0.03, 1.80), (0.0, 0.025, 1.92)], 24), 0.022) for s in (-1, 1)]
    s, t = np.meshgrid(np.linspace(0, 1, 14), np.linspace(-1, 1, 8), indexing="ij")
    # 사람을 덮어 올리던 헌 담요가 개켜 있다.
    quilt = well.cloth(np.stack([(s - 0.5) * 0.56, 0.37 + 0.09 * np.sqrt(np.maximum(1 - t ** 4, 0)) * np.sqrt(np.maximum(1 - (2 * s - 1) ** 6, 0)), -0.55 + 0.26 * t], -1)[:, ::-1], np.stack([s, t * 0.3], -1), (0.52, 0.42, 0.30), 150)
    return join([b.oiled(b.wooden(m, 4700, 0.4), 4701, 0.3)] + strap + quilt)


# --- 비탈과 들창 -----------------------------------------------------------------

def courses(poly, z0, z1, seed):
    """비탈의 옆낯. +x를 보고 z를 따라 간다. `poly(z)`가 윗변의 높이다."""
    path = (np.stack([np.zeros(28), np.linspace(z1, z0, 28)], 1), np.tile((1.0, 0.0), (28, 1)))
    total = z1 - z0
    m = loft.clad(path, -0.1, lambda s: max(poly(z1 - s) - 0.10, 0.0), lambda p: np.full(len(p), 1.0), (), (0.26, 0.46), (0.40, 0.95), (-0.02, 0.05))
    return [m, quads([(-0.10, -0.1, z0), (-0.10, -0.1, z1), (-0.10, poly(z1) - 0.05, z1), (-0.10, poly(z0) - 0.05, z0)] if total else [], [(0, 3, 2, 1)], "Rubble", [(0, 0), (2, 0), (2, 1), (0, 1)]).tint(0.14)]


def ramp():
    """마을로 오르는 돌 비탈. 밑의 첫 디딤이 원점이고 +z로 오른다. 끌대가 다닌 두 줄이 팼다."""
    rise = lambda z: HIGH * min(max(z / RUN, 0.0), 1.0)
    m = []
    for a, c in zip(*(lambda e: (e, e[1:]))(np.linspace(0, RUN, 15))):
        y0, y1 = rise(a), rise(c)
        tilt = math.degrees(math.atan2(y1 - y0, c - a))
        for x0, x1 in zip(*(lambda e: (e, e[1:]))(np.array([-HALF - 0.4, -0.55 + g.dice.uniform(-0.15, 0.15), 0.35 + g.dice.uniform(-0.15, 0.15), HALF]))):
            s = stone(x1 - x0 - 0.015, 0.34, math.hypot(c - a, y1 - y0) - 0.012, 60, 0.03, 0.08, 5, "Hewn")
            m.append(s.spin(-tilt, "x").move((x0 + x1) / 2, (y0 + y1) / 2 - 0.17 + g.dice.uniform(-0.015, 0.008), (a + c) / 2))
    for a in np.arange(RUN + 0.01, RUN + FLAT - 0.1, 0.95):
        for x0, x1 in ((-HALF - 0.4, -0.2), (-0.2, HALF)):
            m.append(stone(x1 - x0 - 0.015, 0.34, 0.94, 60, 0.03, 0.08, 5, "Hewn").move((x0 + x1) / 2, HIGH - 0.17, a + 0.47))
    m += [p.move(HALF, 0, 0) for p in courses(rise, -0.05, RUN + FLAT, 4800)]
    m = keep.weathered([v.refine(join(m), 0.5)], 4810, 0)
    x, y, z = np.moveaxis(m.p, 2, 0)
    # 끌대의 두 줄.
    top = m.n[..., 1] > 0.6
    g.blend(m, top * np.maximum(np.exp(-((x + 0.36) / 0.07) ** 2), np.exp(-((x - 0.36) / 0.07) ** 2)) * 0.8, (0.45, 0.38, 0.30))
    return b.sooty(m, 4812, 0.0, 0.3)


def handrail():
    """비탈 옆의 나무 난간. 위의 평평한 데까지 손때가 앉았다. 원점과 쪽은 `ramp`와 같다."""
    rise = lambda z: HIGH * min(max(z / RUN, 0.0), 1.0)
    zs = [2.8, 4.6, 6.4, 8.2, 9.7, 11.3]
    m = [beam((HALF - 0.05, rise(z) - 0.25, z), (HALF - 0.05, rise(z) + 0.96, z), 0.10, 0.10, "Oak", (1, 0, 0), 1) for z in zs]
    m += [beam((HALF - 0.05, rise(a) + 0.94, a - 0.12), (HALF - 0.05, rise(c) + 0.94, c + 0.12), 0.09, 0.07, "Dark", detail=1) for a, c in zip(zs, zs[1:])]
    m += [beam((HALF - 0.05, rise(a) + 0.48, a), (HALF - 0.05, rise(c) + 0.48, c), 0.06, 0.05, "Oak", detail=0) for a, c in zip(zs, zs[1:])]
    return b.oiled(b.wooden(m, 4820, 0.5), 4821, 0.3)


def frame():
    """들창의 돌테. 가운데의 밑낯이 원점이고 위로 0.4까지 솟는다. 구멍은 1.5 × 1.3이다."""
    m = []
    for s in (-1, 1):
        m += [stone(0.42, 0.46, 0.86, 60, 0.03, 0.08, 5).move(s * 0.97, 0.19, z) for z in (-0.44, 0.44)]
        m += [stone(0.92, 0.46, 0.40, 60, 0.03, 0.08, 5).move(x, 0.19, s * 0.86) for x in (-0.55, 0.42)]
    # 돌테의 안쪽과 밑낯을 두른 참나무 틀.
    oak = [beam((-0.95, -0.03, s * 0.69), (0.95, -0.03, s * 0.69), 0.16, 0.20, "Oak", (0, 1, 0), 1) for s in (-1, 1)]
    oak += [beam((s * 0.80, -0.03, -0.62), (s * 0.80, -0.03, 0.62), 0.16, 0.20, "Dark", (0, 1, 0), 1) for s in (-1, 1)]
    # 구멍의 안쪽 낯도 널로 댔다.
    oak += [beam((-0.72, y, s * 0.64), (0.72, y, s * 0.64), 0.06, 0.15, "Dark" if n % 2 else "Oak", (0, 1, 0), 0) for n, y in enumerate((0.13, 0.29)) for s in (-1, 1)]
    oak += [beam((s * 0.74, y, -0.62), (s * 0.74, y, 0.62), 0.06, 0.15, "Oak" if n % 2 else "Dark", (0, 1, 0), 0) for n, y in enumerate((0.13, 0.29)) for s in (-1, 1)]
    return join([keep.finish(m, 4900, 0.3, 10, moss=0.35, soot=0.35), b.wooden(oak, 4901, 0.4)])


def hatch():
    """들창의 널문. 돌쩌귀가 원점이고 +x로 1.62 뻗는다. 위에는 장작을 때고 덮던 재와 이끼가 앉았다."""
    m = [beam((0.0, 0.03, z), (1.62, 0.03, z), 0.255, 0.075, "Oak" if k % 2 else "Dark", (0, 1, 0), 1) for k, z in enumerate(np.linspace(-0.52, 0.52, 5))]
    m += [beam((x, -0.045, -0.64), (x, -0.045, 0.64), 0.14, 0.07, "Oak", detail=1) for x in (0.32, 1.28)]
    m += [block(0.9, 0.018, 0.07, "Iron").move(0.42, 0.078, z) for z in (-0.42, 0.42)] + [g.rod((-0.02, 0.02, z - 0.1), (-0.02, 0.02, z + 0.1), 0.028) for z in (-0.42, 0.42)]
    # 밑에서 밀던 데. 쇠띠 둘과 늘어진 밧줄 고리가 밑에서도 널문으로 읽히게 한다.
    m += [block(0.05, 0.018, 1.24, "Iron").move(x, -0.088, 0) for x in (0.26, 0.38, 1.22, 1.34)]
    m += [beam((0.34, -0.05, -0.60), (1.26, -0.05, 0.60), 0.12, 0.06, "Oak", (0, 1, 0), 1)]
    m += [v.hoop(0.075, 0.022).move(1.35, -0.16, 0)]
    m = b.wooden(m, 4910, 0.35)
    g.blend(m, ease(0.4, 0.9, m.n[..., 1]) * 0.7, (0.42, 0.46, 0.30))
    return m


def tub():
    """사람 하나가 타던 두레박. 널쪽을 쇠테 셋으로 죄었고, 세 가닥 밧줄이 2.3 위의 고리에 모인다. 밑의 가운데가 원점이고 디디는 바닥은 0.12다."""
    m, count = [], 16
    for k in range(count):
        q = math.tau * k / count
        out = np.array((math.cos(q), 0.0, math.sin(q)))
        foot, lip = out * 0.47, out * 0.56 + (0, 0.78 + g.dice.uniform(-0.015, 0.012), 0)
        m.append(beam(foot, lip, 0.205, 0.045, "Oak" if k % 3 else "Dark", tuple(out), 1).tint(g.dice.uniform(0.75, 1.0)))
    m += [beam((-0.44 * math.sqrt(max(1 - (z / 0.47) ** 2, 0.05)), 0.10, z), (0.44 * math.sqrt(max(1 - (z / 0.47) ** 2, 0.05)), 0.10, z), 0.155, 0.04, "Dark", (0, 1, 0), 0) for z in np.linspace(-0.38, 0.38, 6)]
    wood = b.oiled(b.wooden(m, 5200, 0.45), 5201, 0.3)
    iron = [b.turned([(y - 0.03, r), (y - 0.03, r + 0.014), (y + 0.03, r + 0.018), (y + 0.03, r)], "Iron", 32) for y, r in ((0.10, 0.505), (0.40, 0.54), (0.70, 0.575))]
    cord = [v.hoop(0.075, 0.024).move(0, 2.3, 0)]
    for k in range(3):
        q = math.tau * k / 3 + 0.3
        x, z = 0.56 * math.cos(q), 0.56 * math.sin(q)
        iron.append(v.hoop(0.05, 0.016).spin(math.degrees(-q) + 90).move(x * 1.05, 0.72, z * 1.05))
        cord.append(v.rope([(x * 1.05, 0.70, z * 1.05), (x * 0.98, 0.90, z * 0.98), (x * 0.45, 1.68, z * 0.45), (0, 2.28, 0)], 0.022))
    return join([wood, b.oiled(join(iron), 5202, 0.4)] + cord)


# --- 빗장 문 ---------------------------------------------------------------------

def leaf(s):
    """빗장 문의 한 짝. 돌쩌귀가 원점이고 `s`쪽으로 뻗는다. 이쪽(+z)에는 띠쇠와 빗장을 받던 꺾쇠가 있다."""
    m, count = [], 6
    for k in range(count):
        x = s * LEAF * (k + 0.5) / count
        m.append(beam((x, 0.03, 0), (x, DOOR - 0.03 - 0.02 * (k % 2), 0), LEAF / count - 0.010, 0.11, "Oak" if k % 3 else "Dark", (0, 0, 1), 2).tint(g.dice.uniform(0.7, 1.0)))
    for z in (-0.09, 0.09):
        m += [beam((s * 0.06, y, z), (s * (LEAF - 0.06), y, z), 0.09, 0.24, "Oak", (0, 0, 1), 1) for y in (0.42, 1.72, 2.76)]
    for y in (0.80, 2.42):
        m.append(block(LEAF * 0.86, 0.10, 0.018, "Iron").move(s * LEAF * 0.43, y, 0.064))
        m += [stone(0.05, 0.05, 0.035, 10, 0.012, 0.01, 1, "Iron").move(s * x, y, 0.08) for x in np.linspace(0.18, LEAF * 0.8, 6)]
        m.append(g.rod((s * 0.0, y - 0.16, 0.05), (s * 0.0, y + 0.16, 0.05), 0.045))
    # 빗장을 꿰던 꺾쇠. 벌어져 있다.
    m += [block(0.10, 0.05, 0.24, "Iron").move(s * LEAF * 0.62, y, 0.20) for y in (1.18, 1.46)] + [block(0.10, 0.10, 0.03, "Iron").move(s * LEAF * 0.62, 1.20, 0.31)]
    m = b.wooden(m, 5000 + s, 0.6)
    # 석회가 떨어져 나간 자리가 허옇다.
    x, y, z = np.moveaxis(m.p, 2, 0)
    much = np.exp(-((y - 1.25) / 0.42) ** 2) * (z > 0.03) * ease(-0.5, 0.3, noise(x * 4 + 9, y * 4 + 9, 5003))
    g.blend(m, much * 0.85, (1.5, 1.45, 1.32))
    m.c = np.clip(m.c, 0, 1)
    return m


def bar():
    """두 문짝을 가로질러 걸었던 쇠빗장. 가운데가 원점이고 x로 3.3이다. 녹이 겹겹이 일었다."""
    m = [stone(3.3, 0.17, 0.11, 160, 0.015, 0.03, 8, "Iron"), stone(0.10, 0.34, 0.16, 24, 0.012, 0.02, 2, "Iron").move(-1.58, 0.04, 0)]
    m = b.oiled(join(m), 5010, 0.35)
    g.blend(m, ease(-0.2, 0.6, noise(m.p[..., 0] * 3 + 9, m.p[..., 1] * 9 + 9, 5011)) * 0.9, (1.0, 0.52, 0.28))
    return m


def lime(k):
    """빗장을 묻고 굳은 석회의 세 토막. 문틀 위에서 흘러내려 빗장 앞에 혹처럼 뭉쳤고, 밑으로 고드름이 졌다. 가운데의 빗장이 원점이다."""
    x0, x1 = ((-1.75, -0.55), (-0.62, 0.60), (0.52, 1.75))[k]
    m = []
    dice = np.random.default_rng(5020 + k)
    for _ in range(15):  # 빗장을 덮은 혹
        x, w = dice.uniform(x0 + 0.12, x1 - 0.12), dice.uniform(0.22, 0.44)
        m.append(stone(w, dice.uniform(0.22, 0.46), dice.uniform(0.16, 0.30), 46, 0.09, 0.05, 2, "Plaster").move(x, dice.normal(0.02, 0.10), dice.uniform(0.0, 0.10)))
    for _ in range(8):  # 위에서 흘러내린 줄기
        x, y = dice.uniform(x0 + 0.08, x1 - 0.08), dice.uniform(0.5, 1.75)
        prof = [(y * (1 - t), (0.03 + 0.055 * t ** 2) * (1 + 0.18 * math.sin(9 * t + x * 7))) for t in np.linspace(0, 1, 9)]
        m.append(b.turned([(a, r) for a, r in prof[::-1]], "Plaster", 9).turn(np.diag([1.5, 1, 0.8]), (x, 0.10, 0.0)))
    for _ in range(9):  # 밑의 고드름
        x, y = dice.uniform(x0 + 0.08, x1 - 0.08), dice.uniform(0.25, 0.75)
        m.append(b.turned([(-y, 0.004), (-y * 0.6, 0.018), (-0.1, 0.05), (0.05, 0.06)], "Plaster", 8).move(x, 0, dice.uniform(0.02, 0.12)))
    m = v.refine(join(m), 0.12)
    m.p += 0.010 * np.stack([noise(m.p[..., a] * 9 + 9, m.p[..., c] * 9 + 9, 5030 + a) for a, c in ((1, 2), (0, 2), (0, 1))], 2)
    m = v.smooth(m.tint(*np.array(LIME) * 1.12), 60)
    g.blend(m, ease(0.1, 0.8, noise(m.p[..., 0] * 5 + 9, m.p[..., 1] * 1.2 + 9, 5040 + k)) * 0.7, (0.72, 0.55, 0.38))
    return g.shaded(m, far=0.4, rays=12, dark=0.35)


def chunk():
    """떨어진 석회 조각."""
    return stone(0.26, 0.17, 0.20, 40, 0.03, 0.05, 6, "Plaster").tint(*np.array(LIME) * 1.1)


# --- 굴 --------------------------------------------------------------------------

def torch():
    """횃불 하나가 벽에 남긴 그을음. 못에 타다 남은 자루가 꽂혀 있다. 자루의 밑이 원점이다."""
    def shape(x, y):
        return np.exp(-((x + 0.05 * np.sin(y * 4)) / (0.05 + 0.13 * ease(0.2, 1.5, y))) ** 2) * ease(0.18, 0.45, y) * ease(1.65, 0.7, y) * 1.15
    m = [stain(shape, 0.8, 1.75, 0.13, (0.04, 0.03, 0.026), 5100, 48)]
    stick = [pole((0, 0, 0.17), (0.02, 0.30, 0.24), 0.026, "Dark"), v.hoop(0.05, 0.016).spin(90, "x").move(0.008, 0.10, 0.19), block(0.03, 0.03, 0.10, "Iron").move(0, 0.10, 0.12)]
    head = [stone(0.09, 0.12, 0.09, 26, 0.02, 0.02, 3, "Bark").tint(0.14, 0.12, 0.11).move(0.022, 0.34, 0.247)]
    return join(m + stick + head)


def staple():
    """굴의 벽에 박아 밧줄 난간을 꿴 고리. 벽의 낯이 z 0이고 줄은 z 0.2를 지난다."""
    return b.oiled(join([block(0.13, 0.17, 0.05, "Iron").move(0, 0, 0.09), v.hoop(0.055, 0.02).spin(90).move(0, 0, 0.20), g.rod((0, 0, 0.09), (0, 0, 0.15), 0.018)]), 5110, 0.3)


# --- 양철 꽃 ---------------------------------------------------------------------

def sprig():
    """양철 줄기와 잎 두 장. 막내의 몫이다. 줄기의 밑이 원점이고 길이 0.24다."""
    m = [g.rod((0, 0, 0), (0.008, 0.24, 0.0), 0.0045)]
    for s, y in ((-1, 0.09), (1, 0.14)):
        pts, faces = [], []
        for i in range(9):
            t = i / 8
            w = 0.026 * math.sin(math.pi * t) ** 0.8
            c = np.array((s * (0.012 + 0.085 * t), y + 0.045 * t - 0.03 * t * t, 0.0))
            pts += [c + (0, 0, -w), c + (0, -0.006 * math.sin(math.pi * t), 0), c + (0, 0, w)]
        for i in range(8):
            for j in range(2):
                a = i * 3 + j
                faces += [(a, a + 1, a + 4, a + 3), (a + 3, a + 4, a + 1, a)]
        m.append(quads(pts, faces, "Iron", [(0.1 * k % 1, 0.07 * k % 1) for k in range(len(pts))]).tint(1.0, 1.0, 1.0))
    m = join(m)
    m.c = np.clip(m.c * (1.0, 1.0, 1.0), 0, 1)
    return m


def rose():
    """양철 장미의 꽃. 버팀이 품고 다녔다. 꽃받침의 밑이 원점이다."""
    m = [b.turned([(0.0, 0.004), (0.012, 0.010), (0.02, 0.004)], "Iron", 10)]
    for ring, (count, r, h, lean) in enumerate(((3, 0.009, 0.034, 6), (4, 0.017, 0.036, 20), (5, 0.026, 0.034, 40), (6, 0.034, 0.026, 62))):
        for k in range(count):
            q = math.degrees(math.tau * k / count + ring * 0.6)
            pts, faces = [], []
            for i in range(5):
                u = i / 4 * 2 - 1
                for j in range(4):
                    t = j / 3
                    w = r * 0.95 * (0.5 + 0.6 * t - 0.25 * t * t)
                    pts.append((u * w, h * t * (1 - 0.18 * u * u), 0.35 * r * (1 - u * u) + 0.006 * t * t))
            for i in range(4):
                for j in range(3):
                    a = i * 4 + j
                    faces += [(a, a + 4, a + 5, a + 1), (a + 1, a + 5, a + 4, a)]
            m.append(quads(pts, faces, "Brass", [(0.13 * n % 1, 0.09 * n % 1) for n in range(len(pts))]).spin(lean, "x").move(0, 0.008, r * 0.35).spin(q))
    return join(m)


MODELS = {
    "CelMarks": marks,
    **{f"CelVeil{k}": (lambda k=k: veil(k)) for k in range(3)}, "CelHeap": heap,
    "CelBed": lambda: bed(False), "CelBedFull": lambda: bed(True), "CelPeg0": lambda: peg(0), "CelPeg1": lambda: peg(1),
    "CelSplints": splints, "CelStool": stool,
    "CelTier1": lambda: tier(1), "CelTier2": lambda: tier(2), "CelTier3": lambda: tier(3), "CelSled": sled,
    "CelRamp": ramp, "CelRail": handrail, "CelFrame": frame, "CelHatch": hatch,
    "CelLeafL": lambda: leaf(1), "CelLeafR": lambda: leaf(-1), "CelBar": bar, "CelLime0": lambda: lime(0), "CelLime1": lambda: lime(1), "CelLime2": lambda: lime(2), "CelChunk": chunk,
    "CelTorch": torch, "CelStaple": staple, "CelSprig": sprig, "CelRose": rose, "CelTub": tub,
}

if __name__ == "__main__":
    keep.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
