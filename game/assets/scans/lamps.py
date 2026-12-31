"""두 사람이 허리에 찬 등. 1P의 것은 둥근 덮개, 2P의 것은 각진 덮개다. 쇠틀에 얇게 켠 뿔을 끼운 작업등이라 덮개를 닫아도 틈으로 빛이 샌다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/lamps.py -- game/assets/scans/lamps.glb

- 쇠와 나무의 그림은 먼저 지은 `village.glb`에서 꺼내 쓴다. 가죽은 나무 그림을 어둡게 눌러 쓴다.
- 원점은 매다는 고리의 꼭대기고, 몸은 -y로 늘어지고, 덮개는 +z(몸의 바깥쪽)를 가린다. 크기는 m다.
- `*Pane`은 게임이 `GLOW`로 그린다. 정점 색이 불꽃에서 먼 데를 어둡게 한다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import village as v  # noqa: E402
from ridge import kept  # noqa: E402
from village import join, quads, smooth  # noqa: E402

v.SLOTS[:] = ["Iron", "Oak"]
v.CUT = ()
TAU = math.tau
dice = np.random.default_rng(41)
FINE = 0.16  # 작은 물건이라 그림을 줄여 입힌다. 그림 한 장이 덮는 길이(m)

LOW, HIGH = -0.154, -0.088  # 뿔을 끼운 창의 아래와 위
FLAME = np.array((0.0, -0.128, 0.0))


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
    """손잡이 고리와 그 꼭대기의 매다는 고리, 허리띠에 꿰는 가죽 고리."""
    turn = np.linspace(0, math.pi, 13)
    bail = [(half * math.cos(a), foot + (-0.021 - foot) * math.sin(a) ** 0.8, 0) for a in turn]
    ring = [(0.0085 * math.sin(a), -0.0105 + 0.0105 * math.cos(a), 0) for a in np.linspace(0, TAU, 14, endpoint=False)]
    hook = [(0, 0.012, -0.004), (0, 0.004, -0.0065), (0, -0.004, -0.004), (0, -0.0052, 0.001), (0, -0.002, 0.005)]
    knobs = [tube([(s * (half + 0.003), foot, 0), (s * (half - 0.004), foot, 0)], 0.0034, 6) for s in (-1, 1)]
    iron = join([tube(bail, 0.0015), tube(ring, 0.0017, closed=True), tube(hook, 0.0019)] + knobs)
    # 두 겹으로 접은 가죽 끈. 허리띠를 감고 내려와 쇠고리를 문다.
    path = [(0, 0.006, -0.0055), (0, 0.018, -0.0065), (0, 0.030, -0.0050), (0, 0.0335, 0.0), (0, 0.030, 0.0050), (0, 0.018, 0.0055), (0, 0.006, 0.0040), (0, 0.003, -0.001)]
    strap = tube(path, 0.0085, 6, closed=True, slot="Oak").tint(0.34, 0.22, 0.15)
    # 둥근 것을 눌러 납작한 띠로 만든다. 폭은 그대로 두고 두께만 줄인다.
    centre = np.asarray(path)
    near = np.argmin(np.linalg.norm(strap.p[..., None, 1:] - centre[None, None, :, 1:], axis=-1), -1)
    strap.p[..., 1:] = centre[near][..., 1:] + (strap.p[..., 1:] - centre[near][..., 1:]) * 0.22
    return join([iron, smooth(strap, 40)])


def lit(m):
    """불꽃 가까이가 가장 밝고, 뿔의 결을 따라 얼룩진다."""
    far = np.linalg.norm((m.p - FLAME) * (1, 0.8, 1), axis=2)
    glow = np.clip(1.12 - (far - 0.032) / 0.032, 0.25, 1)
    grain = 0.90 + 0.10 * np.sin(m.p[..., 0] * 420 + m.p[..., 2] * 380 + 4 * np.sin(m.p[..., 1] * 90))
    g = (glow * grain)[..., None]
    # 어두운 데일수록 붉다.
    m.c = np.clip(np.concatenate([g, g * (0.62 + 0.38 * g), g * (0.38 + 0.62 * g)], 2), 0, 1)
    m.m[:] = len(v.SLOTS)  # 그림이 없는 재질. 쇠 그림을 곱하면 빛이 죽는다
    return m


def round_():
    r = 0.040
    base = lathe([(0.0, -0.170), (0.034, -0.170), (0.041, -0.167), (0.0435, -0.160), (0.0425, -0.156), (0.036, -0.153), (0.0, -0.153)], 20)
    cap = lathe([(0.030, -0.091), (0.0435, -0.090), (0.0455, -0.086), (0.0440, -0.082), (0.036, -0.071), (0.025, -0.063), (0.0175, -0.060), (0.0165, -0.052), (0.0215, -0.050), (0.0205, -0.047), (0.011, -0.042), (0.0, -0.041)], 20)
    stays = [tube([(r * math.sin(a), -0.158, r * math.cos(a)), (r * math.sin(a), -0.084, r * math.cos(a))], 0.0019, 5) for a in np.radians((62, 118, 180, 242, 298))]
    hoop = tube([(r * math.sin(a), -0.122, r * math.cos(a)) for a in np.linspace(0, TAU, 20, endpoint=False)], 0.0013, 5, closed=True)
    # 바깥을 가린 둥근 덮개. 틀을 따라 돌려 여닫는다.
    cover = plate(math.radians(104) * 0.0440, 0.060, 0.0014, bend=0.0440).move(0, -0.151, 0)
    knob = tube([(0.030, -0.121, 0.0315), (0.036, -0.121, 0.0385)], 0.0030, 6)
    iron = aged(join([base, cap, hoop, cover, knob] + stays))
    pane = [(0.0350, y) for y in np.linspace(LOW, HIGH, 7)]
    return join([iron, hanger(0.0425, -0.083)]), lit(lathe(pane, 16, dent=0))


def square():
    r, k = 0.036, math.sqrt(2)
    base = lathe([(0.0, -0.170), (0.037 * k, -0.170), (0.0385 * k, -0.167), (0.0385 * k, -0.158), (0.034 * k, -0.153), (0.0, -0.153)], 4, turn=TAU / 8)
    cap = lathe([(0.026 * k, -0.091), (0.0385 * k, -0.090), (0.0405 * k, -0.087), (0.0400 * k, -0.083), (0.016 * k, -0.059), (0.0145 * k, -0.051), (0.0190 * k, -0.049), (0.0185 * k, -0.046), (0.0, -0.040)], 4, turn=TAU / 8)
    posts = [tube([(x * r, -0.158, z * r), (x * r, -0.084, z * r)], 0.0034, 4) for x in (-1, 1) for z in (-1, 1)]
    bars = [tube([(-r, -0.121, s * r), (r, -0.121, s * r)], 0.0013, 4) for s in (-1,)] + [tube([(s * r, -0.121, -r), (s * r, -0.121, r)], 0.0013, 4) for s in (-1, 1)]
    # 한쪽에 경첩을 단 네모난 덮개. 꼭 닫히지 않아 틈으로 빛이 샌다.
    cover = plate(0.066, 0.060, 0.0016).move(0.033, 0, 0).spin(-15).move(-0.034, -0.151, 0.0385)
    hinge = [tube([(-0.0345, y, 0.0395), (-0.0345, y + 0.013, 0.0395)], 0.0024, 6) for y in (-0.146, -0.108)]
    iron = aged(join([base, cap, cover] + posts + bars + hinge))
    across, up, half = np.linspace(-0.0335, 0.0335, 6), np.linspace(LOW, HIGH, 7), 0.0335
    sheet = quads([(x, y, half) for y in up for x in across], [(j * 6 + i, j * 6 + i + 1, j * 6 + i + 7, j * 6 + i + 6) for j in range(6) for i in range(5)], "Iron")
    return join([iron, hanger(0.0390, -0.084)]), lit(join([sheet.spin(90 * n) for n in range(4)]))


def main(path):
    v.bpy.ops.wm.read_factory_settings(use_empty=True)
    meshes = {}
    for name, make in (("LampRound", round_), ("LampSquare", square)):
        meshes[name], meshes[name + "Pane"] = make()
    for name, m in meshes.items():
        lo, hi = m.bounds()
        assert np.isfinite(m.p).all() and len(m.p) < 3600, (name, len(m.p))
        assert lo[1] > -0.18 and hi[1] < 0.04 and np.abs(np.r_[lo[[0, 2]], hi[[0, 2]]]).max() < 0.06, (name, lo, hi)
        print(f"{name:16} {len(m.p):5} {lo.round(3).tolist()} {hi.round(3).tolist()}", flush=True)
    sheets = kept(Path(__file__).with_name("village.glb"))
    v.write(path, meshes, {slot: sheets[slot] for slot in v.SLOTS})
    print("크기", round(Path(path).stat().st_size / 1e6, 2), "MB")


if __name__ == "__main__":
    main(sys.argv[sys.argv.index("--") + 1])
