"""두 사람이 허리에 찬 등. 1P의 것은 둥근 덮개, 2P의 것은 각진 덮개다. 쇠틀에 얇게 켠 뿔을 끼운 작업등이라 덮개를 닫아도 틈으로 빛이 샌다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/lamps.py -- game/assets/scans/lamps.glb

- 쇠와 가죽의 빛깔은 먼저 지은 `village.glb`의 녹슨 쇠 사진(`Yard`)에서 꺼내고, 두드린 자국과 가죽의 결은 여기서 새긴다.
- 등의 원점은 매다는 고리의 꼭대기고, 몸은 -y로 늘어진다. +z가 찬 사람의 바깥쪽이다. 크기는 m다.
- `LampArm`은 허리띠에 박은 쇠걸이다. 원점이 허리띠의 겉이고 +z로 뻗으며, `HOOK`에 등의 원점이 걸린다(`lantern.rs`의 `HOOK`).
- `*Pane`은 게임이 `GLOW`로 그린다. 정점 색이 불꽃 가까이의 뿔을 밝히고 먼 데를 그을린다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import village as v  # noqa: E402
from ridge import kept  # noqa: E402
from village import join, quads, smooth  # noqa: E402

v.SLOTS[:] = ["Iron", "Hide"]
v.CUT = ()
TAU = math.tau
dice = np.random.default_rng(41)
FINE = 0.16  # 작은 물건이라 그림을 줄여 입힌다. 그림 한 장이 덮는 길이(m)

LOW, HIGH = -0.154, -0.088  # 뿔을 끼운 창의 아래와 위
FLAME = np.array((0.0, -0.128, 0.0))
HOOK = (0.0, 0.0325, 0.110)
SMALL = 0.8  # 위의 치수로 지은 등을 허리에 맞게 줄인다


def sheets(yard):
    """두드려 편 쇠와 무두질한 가죽. 뒤집어 이어 붙여 이음매가 없다."""
    fold = lambda a: np.concatenate([np.concatenate([a, a[:, ::-1]], 1), np.concatenate([a, a[:, ::-1]], 1)[::-1]], 0)
    n = v.SIZE // 2
    grid = (np.arange(n) + 0.5) / n
    x, y = np.meshgrid(grid, grid)
    # 쇠 사진에서 고른 데만 잘라 얼룩으로 쓴다
    cut = yard[912:1012, 120:220, :3]
    low, part = np.divmod(grid * 98, 1)
    low, blend = low.astype(int), lambda a, t: a[low] * (1 - t) + a[low + 1] * t
    photo = blend(blend(cut, part[:, None, None]).swapaxes(0, 1), part[:, None, None]).swapaxes(0, 1)
    photo = photo / photo.mean((0, 1))

    def dents(count, seed):
        """망치가 닿은 자리마다 우묵한 겉. 가장 가까운 자리까지의 거리로 판다."""
        spots = np.random.default_rng(seed).uniform(0, 1, (count, 2))
        return np.min([(x - a) ** 2 + (y - b) ** 2 for a, b in spots], axis=0) * count

    def skin(h, rough):
        h = fold(h)
        down, across = ((np.roll(h, -1, k) - np.roll(h, 1, k)) / 2 for k in (0, 1))
        return np.dstack([0.5 - across / 2, 0.5 + down / 2, fold(rough)])

    fine = v.noise(x * 60, y * 60, 3)
    patch = v.ease(0.25, 0.7, v.noise(x * 5, y * 5, 8) + 0.35 * v.noise(x * 17, y * 17, 9))
    hammer = dents(46, 5)
    iron = photo ** 0.8 * np.array((0.062, 0.064, 0.071)) * (0.80 + 0.5 * np.clip(hammer, 0, 0.8))[..., None]
    iron = iron * (1 - patch[..., None] * 0.6) + photo * np.array((0.075, 0.034, 0.018)) * patch[..., None] * 0.6
    hide = photo ** 0.5 * np.array((0.044, 0.023, 0.014)) * (0.9 + 0.12 * fine)[..., None]
    grey = lambda c: np.dstack([v.encode(np.clip(fold(c), 0, 1)), np.ones((v.SIZE, v.SIZE))])
    return {
        "Iron": (grey(iron), skin(hammer * 9 + fine * 0.10, 0.44 + 0.30 * patch + 0.05 * fine)),
        "Hide": (grey(hide), skin(np.sqrt(dents(900, 6)) * 0.9, 0.66 + 0.06 * fine)),
    }


def lathe(profile, sides, slot="Iron", turn=0.0, angle=35, dent=0.0008):
    """(반지름, 높이)를 돌려 깎는다. 네모난 것은 sides=4다. 두드려 편 쇠라 조금씩 우그러졌다."""
    points, uv, faces = [], [], []
    run = 0.0
    for i, (r, y) in enumerate(profile):
        run += math.dist(profile[i - 1], (r, y)) if i else 0.0
        for k in range(sides + 1):
            a = turn + TAU * k / sides
            wave = 1 + (dent / 0.04) * (math.sin(3 * a + 40 * y) + math.sin(5 * a - 90 * y + 1)) if sides > 4 else 1
            points.append((r * wave * math.sin(a), y, r * wave * math.cos(a)))
            uv.append((r * TAU * k / sides / FINE + 0.3, run / FINE + 0.2))
    row = sides + 1
    for i in range(len(profile) - 1):
        for k in range(sides):
            faces.append((i * row + k, i * row + k + 1, (i + 1) * row + k + 1, (i + 1) * row + k))
    m = quads(points, faces, slot, uv)
    # 위나 아래를 보는 면은 위에서 바로 입힌다. 돌려 입히면 나이테처럼 말린다
    flat = np.abs(m.n[:, 0, 1]) > 0.75
    m.u[flat] = m.p[flat][..., [0, 2]] / FINE + 0.4
    return smooth(outward(m), angle)


def outward(m):
    """축에서 바깥을 보게 뒤집는다. 단면을 아래에서 위로 적으면 이미 그렇다."""
    middle = m.p.mean((0, 1))
    if ((m.p.mean(1) - middle) * m.n[:, 0]).sum() < 0:
        for k in "pnu":
            setattr(m, k, getattr(m, k)[:, ::-1] * (-1 if k == "n" else 1))
    return m


def tube(path, r, sides=6, closed=False, slot="Iron", flat=1.0):
    """길을 따라 가는 쇠를 민다. `flat`이면 옆으로 납작하다."""
    path = np.asarray(path, float)
    n = len(path)
    ahead = np.roll(path, -1, 0) - np.roll(path, 1, 0) if closed else np.gradient(path, axis=0)
    ahead /= np.linalg.norm(ahead, axis=1, keepdims=True)
    side = np.cross(ahead, np.eye(3)[np.abs(ahead).max(0).argmin()])  # 길이 가장 덜 향하는 축
    side /= np.linalg.norm(side, axis=1, keepdims=True)
    up = np.cross(side, ahead)
    points, uv = [], []
    long = 0.0
    for i in range(n + closed):
        long += np.linalg.norm(path[i % n] - path[i - 1]) if i else 0.0
        for k in range(sides + 1):
            a = TAU * (k + 0.5) / sides
            points.append(path[i % n] + r * (math.cos(a) * side[i % n] + flat * math.sin(a) * up[i % n]))
            uv.append((k / sides * TAU * r / FINE, long / FINE))
    row = sides + 1
    faces = [(i * row + k, i * row + k + 1, (i + 1) * row + k + 1, (i + 1) * row + k) for i in range(n + closed - 1) for k in range(sides)]
    if not closed:
        for i in (0, n - 1):
            faces += [(i * row, i * row + k, i * row + k + 1)[:: 1 if i else -1] for k in range(1, sides - 1)]
    m = quads(points, faces, slot, uv)
    # 첫 마디의 축에서 바깥을 보는지로 앞뒤를 가린다.
    first = m.p[0].mean(0) - path[0]
    if first @ m.n[0, 0] < 0:
        for k in "pnu":
            setattr(m, k, getattr(m, k)[:, ::-1] * (-1 if k == "n" else 1))
    return smooth(m, 50)


def plate(across, down, thick, slot="Iron", bend=None):
    """얇은 쇠판. 밑변의 가운데가 원점이고 +z를 본다. `bend`는 휜 반지름이고, 그때 원점은 휜 축이다."""
    cols, rows = (8 if bend else 2), 3
    points, uv = [], []
    for z in (thick / 2, -thick / 2):
        for j in range(rows + 1):
            for i in range(cols + 1):
                x, y = across * (i / cols - 0.5), down * j / rows
                buckle = 0.0006 * math.sin(7 * i / cols + 5 * j / rows)
                r = (bend or 0) + z + buckle
                points.append((r * math.sin(x / bend), y, r * math.cos(x / bend)) if bend else (x, y, z + buckle))
                uv.append((x / FINE + 0.5, y / FINE + 0.5))
    row, half = cols + 1, (cols + 1) * (rows + 1)
    faces = []
    for j in range(rows):
        for i in range(cols):
            a, b, c, d = j * row + i, j * row + i + 1, (j + 1) * row + i + 1, (j + 1) * row + i
            faces += [(a, b, c, d), (half + b, half + a, half + d, half + c)]
    edge = [i for i in range(cols)] + [j * row + cols for j in range(rows)] + [rows * row + i for i in range(cols, 0, -1)] + [j * row for j in range(rows, 0, -1)]
    faces += [(half + a, half + b, b, a) for a, b in zip(edge, edge[1:] + edge[:1])]
    return smooth(quads(points, faces, slot, uv), 35)


def aged(m):
    """위는 그을리고 모서리와 밑은 손에 닳아 밝다."""
    y = m.p[..., 1]
    soot = 1 - 0.45 * np.clip(1 - np.abs(y + 0.062) / 0.03, 0, 1)
    spot = 0.86 + 0.14 * np.sin(m.p[..., 0] * 310 + 2) * np.sin(y * 270) * np.sin(m.p[..., 2] * 290 + 1)
    # 붉은 녹이 조금 섞인 검은 쇠
    rust = np.clip(np.sin(m.p[..., 0] * 120 + 1.3) * np.sin(y * 95 + 0.4) * np.sin(m.p[..., 2] * 130) * 1.6, 0, 1)[..., None]
    m.c = m.c * (soot * spot)[..., None] * (1 - rust * (0.0, 0.25, 0.42))
    return m


def hanger(half, foot):
    """손잡이 고리와, 그 꼭대기에서 쇠걸이에 거는 고리."""
    turn = np.linspace(0, math.pi, 13)
    bail = [(half * math.cos(a), foot + (-0.021 - foot) * math.sin(a) ** 0.8, 0) for a in turn]
    ring = [(0.0085 * math.sin(a), -0.0105 + 0.0105 * math.cos(a), 0) for a in np.linspace(0, TAU, 14, endpoint=False)]
    knobs = [tube([(s * (half + 0.003), foot, 0), (s * (half - 0.004), foot, 0)], 0.0034, 6) for s in (-1, 1)]
    return join([tube(bail, 0.0015), tube(ring, 0.0017, closed=True)] + knobs)


def arm():
    """허리띠에 덧댄 가죽과 쇠판, 거기서 뻗어 등을 옷자락 바깥으로 내미는 벼린 쇠걸이."""
    hide = [plate(0.034, 0.056, 0.005, "Hide").move(0, -0.028, 0.0015)]
    back = plate(0.021, 0.044, 0.0028).move(0, -0.022, 0.0054)
    rivets = [tube([(x, y, 0.005), (x, y, 0.0082)], 0.0026, 8) for x, y in ((-0.0065, 0.016), (0.0065, 0.016), (-0.0065, -0.016), (0.0065, -0.016))]

    def bow(points, steps):
        """몇 점을 지나는 부드러운 길."""
        p = np.array(points, float)
        p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
        out = []
        for i in range(1, len(p) - 2):
            for t in np.arange(steps) / steps:
                out.append(0.5 * (2 * p[i] + (p[i + 1] - p[i - 1]) * t + (2 * p[i - 1] - 5 * p[i] + 4 * p[i + 1] - p[i + 2]) * t**2 + (3 * p[i] - p[i - 1] - 3 * p[i + 1] + p[i + 2]) * t**3))
        return np.array(out + [p[-2]])
    low = HOOK[1] - 0.0040  # 고리가 얹히는 우묵한 데
    rod = tube(bow([(0, 0.004, 0.006), (0, 0.016, 0.020), (0, 0.033, 0.050), (0, 0.040, 0.082), (0, 0.034, 0.100), (0, low, HOOK[2]), (0, 0.033, 0.119), (0, 0.045, 0.122)], 4), 0.0029, 7)
    brace = tube(bow([(0, -0.012, 0.006), (0, -0.006, 0.026), (0, 0.012, 0.050), (0, 0.034, 0.064)], 4), 0.0021, 6)
    return join(hide + [back] + rivets + [rod, brace])


def lit(m):
    """불꽃 높이의 뿔이 가장 밝고, 위는 그을음으로 어둡다. 뿔의 결은 세로로 흐르고 두께가 고르지 않다. 어두운 데일수록 붉다."""
    x, y, z = m.p[..., 0], m.p[..., 1], m.p[..., 2]
    turn = np.arctan2(x, z)
    up = (y - FLAME[1]) / np.where(y > FLAME[1], 0.034, 0.020)
    # 네모난 창은 모서리로 갈수록 불꽃에서 멀다
    wide = (np.hypot(x, z) - 0.0335) / 0.0139
    heat = np.exp(-up * up * 1.1) * (1 - 0.45 * np.clip(wide, 0, 1))
    grain = 0.10 * np.sin(turn * 23 + 3 * np.sin(y * 70)) + 0.07 * np.sin(turn * 41 + 1.7 + 2 * np.sin(y * 110)) + 0.10 * np.sin(turn * 3 + y * 60)
    heat = np.clip(heat * (0.92 + grain) + 0.04, 0, 1)[..., None]
    dark, warm, core = np.array((0.16, 0.035, 0.006)), np.array((0.80, 0.27, 0.045)), np.array((1.0, 0.74, 0.34))
    m.c = np.where(heat < 0.55, dark + (warm - dark) * heat / 0.55, warm + (core - warm) * (heat - 0.55) / 0.45)
    m.m[:] = len(v.SLOTS)  # 그림이 없는 재질. 쇠 그림을 곱하면 빛이 죽는다
    return m


def round_():
    r = 0.040
    base = lathe([(0.0, -0.170), (0.034, -0.170), (0.041, -0.167), (0.0435, -0.160), (0.0425, -0.156), (0.036, -0.153), (0.0, -0.153)], 20)
    cap = lathe([(0.030, -0.091), (0.0435, -0.090), (0.0455, -0.086), (0.0440, -0.082), (0.036, -0.071), (0.025, -0.063), (0.0175, -0.060), (0.0165, -0.052), (0.0215, -0.050), (0.0205, -0.047), (0.011, -0.042), (0.0, -0.041)], 20)
    stays = [tube([(r * math.sin(a), -0.158, r * math.cos(a)), (r * math.sin(a), -0.084, r * math.cos(a))], 0.0019, 5) for a in np.radians((62, 118, 180, 242, 298))]
    hoop = tube([(r * math.sin(a), -0.122, r * math.cos(a)) for a in np.linspace(0, TAU, 20, endpoint=False)], 0.0013, 5, closed=True)
    # 몸 쪽을 가린 둥근 덮개. 틀을 따라 돌려 여닫는다.
    cover = plate(math.radians(104) * 0.0440, 0.060, 0.0014, bend=0.0440).move(0, -0.151, 0).spin(150)
    knob = tube([(0.030, -0.121, 0.0315), (0.036, -0.121, 0.0385)], 0.0030, 6).spin(150)
    iron = aged(join([base, cap, hoop, cover, knob] + stays))
    pane = [(0.0350, y) for y in np.linspace(LOW, HIGH, 15)]
    return join([iron, hanger(0.0425, -0.083)]), lit(lathe(pane, 40, dent=0))


def square():
    r, k = 0.036, math.sqrt(2)
    base = lathe([(0.0, -0.170), (0.037 * k, -0.170), (0.0385 * k, -0.167), (0.0385 * k, -0.158), (0.034 * k, -0.153), (0.0, -0.153)], 4, turn=TAU / 8)
    cap = lathe([(0.026 * k, -0.091), (0.0385 * k, -0.090), (0.0405 * k, -0.087), (0.0400 * k, -0.083), (0.016 * k, -0.059), (0.0145 * k, -0.051), (0.0190 * k, -0.049), (0.0185 * k, -0.046), (0.0, -0.040)], 4, turn=TAU / 8)
    posts = [tube([(x * r, -0.158, z * r), (x * r, -0.084, z * r)], 0.0034, 4) for x in (-1, 1) for z in (-1, 1)]
    bars = [tube([(-r, -0.121, s * r), (r, -0.121, s * r)], 0.0013, 4) for s in (-1,)] + [tube([(s * r, -0.121, -r), (s * r, -0.121, r)], 0.0013, 4) for s in (-1, 1)]
    # 한쪽에 경첩을 단 네모난 덮개. 꼭 닫히지 않아 틈으로 빛이 샌다.
    cover = plate(0.066, 0.060, 0.0016).move(0.033, 0, 0).spin(-15).move(-0.034, -0.151, 0.0385)
    hinge = [tube([(-0.0345, y, 0.0395), (-0.0345, y + 0.013, 0.0395)], 0.0024, 6) for y in (-0.146, -0.108)]
    iron = aged(join([base, cap, cover] + posts + bars + hinge).spin(180))
    cols, rows, half = 10, 14, 0.0335
    across, up = np.linspace(-half, half, cols + 1), np.linspace(LOW, HIGH, rows + 1)
    at = lambda i, j: j * (cols + 1) + i
    sheet = quads([(x, y, half) for y in up for x in across], [(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)) for j in range(rows) for i in range(cols)], "Iron")
    return join([iron, hanger(0.0390, -0.084)]), lit(join([sheet.spin(90 * n) for n in range(4)]))


def main(path):
    v.bpy.ops.wm.read_factory_settings(use_empty=True)
    meshes = {"LampArm": arm()}
    for name, make in (("LampRound", round_), ("LampSquare", square)):
        meshes[name], meshes[name + "Pane"] = (m.scale(SMALL, SMALL, SMALL) for m in make())
    for name, m in meshes.items():
        lo, hi = m.bounds()
        assert np.isfinite(m.p).all() and len(m.p) < 4000, (name, len(m.p))
        assert lo[1] > -0.18 and hi[1] < 0.05 and np.abs(np.r_[lo[[0, 2]], hi[[0, 2]]]).max() < 0.13, (name, lo, hi)
        print(f"{name:16} {len(m.p):5} {lo.round(3).tolist()} {hi.round(3).tolist()}", flush=True)
    v.write(path, meshes, sheets(v.decode(kept(Path(__file__).with_name("village.glb"))["Yard"][0])))
    print("크기", round(Path(path).stat().st_size / 1e6, 2), "MB")


if __name__ == "__main__":
    main(sys.argv[sys.argv.index("--") + 1])
