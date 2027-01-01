"""두 사람의 허리등에 씌우는 덮개와, 볕뉘가 버팀의 손에 새로 매는 부목. 1P의 둥근 등에는 둥근 것, 2P의 모난 등에는 모난 것이다. 손때 묻은 가죽 주머니고, 밑에서 끌어 올려 등을 갓까지 싸고 놋쇠 테로 목을 조인다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/covers.py -- game/assets/scans/covers.glb

- 원점과 축은 `lamps.py`의 등과 같다. 등과 같은 행렬로 그리면 씌운 자리다. 크기는 m다.
- 가죽은 둥근 것이 다섯 폭, 모난 것이 네 폭이다. 솔기가 꼭 맞지 않아 불꽃 곁의 틈으로 빛이 새고, 어느 쪽에서 보아도 한둘은 보인다. 화면에서 30픽셀 남짓이라 이 빛과 여민 목이 "덮였다"를 말한다.
- `*Seam`은 그 틈으로 비치는 빛이라 게임이 `GLOW`로 그린다. 빈 덮개에는 그리지 않는다.
- 빈 덮개는 게임이 같은 모형을 납작하게 눌러 허리의 걸이에 건다. 목의 놋쇠 테에 달린 고리가 걸이에 걸린다.
- `Splint`는 막 깎은 널 두 쪽을 무명으로 감은 것이다. 원점은 왼손의 손목이고 팔꿈치가 +x, 손등이 +y다. 1P의 `HandL`에 붙는다.
- `Linen`은 감다 만 무명 한 가닥이다. 길이 1로 y를 따라 서고, 두 점 사이에 늘여 그린다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import lamps as l  # noqa: E402
import village as v  # noqa: E402
from lamps import FINE, FLAME, SMALL, TAU, tube  # noqa: E402
from ridge import kept  # noqa: E402
from village import join, quads, smooth  # noqa: E402

v.SLOTS[:] = ["Tan", "Brass", "Linen"]
# 아래에서 위로 (높이, 반지름, 모난 정도, 주름의 깊이). 등의 갓(.0455)과 손잡이가 안에 든다
SHAPE = np.array([
    (-0.192, 0.004, 0.0, 0.0), (-0.190, 0.020, 0.0, 0.0004), (-0.184, 0.035, 0.3, 0.0004), (-0.174, 0.047, 0.7, 0.0003), (-0.160, 0.0535, 1.0, 0.0002),
    (-0.140, 0.0560, 1.0, 0.0002), (-0.118, 0.0560, 1.0, 0.0002), (-0.098, 0.0545, 1.0, 0.0006), (-0.082, 0.0528, 0.9, 0.0014), (-0.068, 0.0500, 0.7, 0.0028),
    (-0.055, 0.0455, 0.4, 0.0036), (-0.044, 0.0385, 0.2, 0.0036), (-0.035, 0.0300, 0.0, 0.0028), (-0.029, 0.0262, 0.0, 0.0018), (-0.023, 0.0290, 0.0, 0.0030), (-0.015, 0.0350, 0.0, 0.0050), (-0.009, 0.0385, 0.0, 0.0062),
])
NECK = -0.029
GAP = 0.0066  # 솔기가 가장 벌어진 데의 반폭


def sheets(yard):
    """`lamps.py`가 두드린 쇠와 무두질한 가죽의 결에 빛깔만 새로 입힌다."""
    made = l.sheets(yard)
    out = {}
    for name, old, tone, deep in (("Tan", "Hide", (0.098, 0.054, 0.032), 0.8), ("Brass", "Iron", (0.330, 0.205, 0.075), 0.75), ("Linen", "Hide", (0.400, 0.350, 0.270), 0.35)):
        base, skin = made[old]
        grey = v.decode(base[..., :3]).mean(2, keepdims=True)
        grey = (grey / grey.mean()) ** deep
        # 손이 닿은 데는 기름때가 먹어 검고 결이 선 데는 허옇게 일었다
        wear = np.clip((grey - 1) * 0.9, -0.35, 0.5)
        out[name] = (np.dstack([v.encode(np.clip(grey * np.array(tone) * (1 + wear * (0.7, 0.9, 1.1)), 0, 1)), np.ones(base.shape[:2])]), skin)
    return out


def bag(y, a, square):
    """가죽 주머니의 반지름. 목으로 갈수록 주름이 잡힌다."""
    r, box, fold = (np.interp(y, SHAPE[:, 0], SHAPE[:, k]) for k in (1, 2, 3))
    if square:
        r = r * (1 - box + box * 0.93 / (np.abs(np.cos(a)) ** 6 + np.abs(np.sin(a)) ** 6) ** (1 / 6))
    return r + fold * np.sin(13 * a + 1.4 * np.sin(2 * a + 1)) + 0.0017 * np.sin(4 * a + 55 * y) * np.sin(3 * a - 80 * y + 1)


def gap(y):
    """솔기가 벌어진 반폭. 불꽃 곁이 가장 벌어지고 목과 밑은 붙어 있다."""
    return 0.0002 + GAP * np.clip(1 - ((y - FLAME[1] - 0.008) / 0.044) ** 2, 0, 1) ** 0.7


def panel(start, end, square):
    """솔기 둘 사이의 가죽 한 폭. 가장자리는 안으로 말려 두께가 보인다."""
    cols = 12
    ys = np.sort(np.r_[SHAPE[:, 0], np.linspace(-0.160, -0.085, 6)[1:-1]])
    points, uv = [], []
    for y in ys:
        slit = gap(y) / 0.054
        for i in range(-1, cols + 2):
            t = min(max(i / cols, 0), 1)
            lift = 0.0015 * math.exp(-((min(t, 1 - t) * cols) ** 2)) * min(slit * 20, 1)  # 꿰맨 가장자리가 도톰하다
            a = start + slit + (end - start - 2 * slit) * t
            r = max(bag(y, a, square) + lift - (0.006 if i in (-1, cols + 1) else 0), 0.001)
            points.append((r * math.sin(a), y, r * math.cos(a)))
            uv.append((a * 0.05 / FINE + 0.3, y / FINE + 0.2 + (0.02 if i in (-1, cols + 1) else 0)))
    row = cols + 3
    m = smooth(quads(points, [(j * row + i, j * row + i + 1, (j + 1) * row + i + 1, (j + 1) * row + i) for j in range(len(ys) - 1) for i in range(row - 1)], "Tan", uv), 60)
    a, y = np.arctan2(m.p[..., 0], m.p[..., 2]), m.p[..., 1]
    # 주름의 골과 밑은 때가 앉아 검고, 마루는 닳아 밝다
    crease = np.sin(13 * a + 1.4 * np.sin(2 * a + 1)) * np.interp(y, SHAPE[:, 0], SHAPE[:, 3]) / 0.0062
    m.c = m.c * (0.72 + 0.28 * np.clip(crease + 0.35, -1, 1) - 0.25 * np.clip((-0.172 - y) / 0.02, 0, 1))[..., None]
    return m


def ring(r, y, thick):
    return tube([(r * math.sin(a), y, r * math.cos(a)) for a in np.linspace(0, TAU, 24, endpoint=False)], thick, 8, closed=True, slot="Brass")


def cover(square):
    count = 4 if square else 5
    seams = [TAU * n / count for n in range(count)]
    leather = [panel(a, a + TAU / count, square) for a in seams]
    # 목을 조인 놋쇠 테와, 그 겉에 감아 묶은 가죽끈의 두 끝
    tie = [tube([(0.029, NECK, 0.004), (0.036, NECK - 0.010, 0.010), (0.043 + 0.004 * s, NECK - 0.026, 0.012 + 0.006 * s), (0.049 + 0.005 * s, NECK - 0.045, 0.014 + 0.010 * s)], 0.0019, 5, slot="Tan").tint(0.75) for s in (0, 1)]
    knot = tube([(0.0265, NECK, 0.000), (0.0335, NECK - 0.001, 0.006)], 0.0052, 7, slot="Tan").tint(0.8)
    light = []
    for s in seams:
        ys = np.linspace(FLAME[1] + 0.008 - 0.043, FLAME[1] + 0.008 + 0.043, 12)
        edge = lambda y, d: (float(bag(y, s, square)) - 0.0028, s + d * gap(y) * 1.2 / 0.054)
        points = [(r * math.sin(a), y, r * math.cos(a)) for y in ys for d in (-1, 0, 1) for r, a in [edge(y, d)]]
        m = outward_at(quads(points, [(3 * j + i, 3 * j + i + 1, 3 * j + i + 4, 3 * j + i + 3) for j in range(11) for i in range(2)], "Tan"), s)
        heat = np.exp(-((m.p[..., 1] - FLAME[1]) / 0.030) ** 2)[..., None]
        m.c = np.array((0.50, 0.12, 0.015)) * (1 - heat) + np.array((1.0, 0.48, 0.13)) * heat
        m.m[:] = len(v.SLOTS)  # 그림이 없는 재질
        light.append(m)
    return join(leather + [ring(0.0282, NECK, 0.0030), knot] + tie), join(light)


def splint():
    """널 두 쪽과 무명 세 벌, 묶고 남은 끝."""
    out = []
    for y, tone in ((0.0440, 0.95), (-0.0375, 0.85)):
        ys = np.linspace(-0.066, 0.082, 7)
        points, uv = [], []
        for x in ys:
            bow = 0.0025 * math.sin(40 * x + y * 90)
            for dz, dy in ((-0.014, -0.0016), (-0.012, 0.0026), (0.012, 0.0026), (0.014, -0.0016)):
                points.append((x, y + bow + dy, dz - 0.008))
                uv.append((x / FINE, (dz + dy) / FINE))
        faces = [(4 * i + k, 4 * i + (k + 1) % 4, 4 * i + 4 + (k + 1) % 4, 4 * i + 4 + k) for i in range(6) for k in range(4)] + [(3, 2, 1, 0), (24, 25, 26, 27)]
        m = quads(points, faces, "Linen", uv)
        if ((m.p.mean(1) - np.array((0, y, -0.008))) * m.n[:, 0] * (0, 1, 1)).sum() < 0:
            for k in "pnu":
                setattr(m, k, getattr(m, k)[:, ::-1] * (-1 if k == "n" else 1))
        m.c = m.c * np.array((0.86, 0.60, 0.34)) * tone
        out.append(smooth(m, 30))
    for x, wide, seed in ((-0.046, 0.011, 1), (0.014, 0.017, 2), (0.062, 0.013, 3)):
        points, uv = [], []
        for j, (dx, lift) in enumerate(((-1.0, 0.0), (-0.9, 0.0035), (-0.3, 0.0042), (0.3, 0.0036), (0.9, 0.0040), (1.0, 0.0))):
            for k in range(21):
                a = TAU * k / 20
                crease = 0.0010 * math.sin(3 * a + seed + 2 * dx)
                points.append((x + dx * wide + 0.004 * math.sin(a + seed), (0.0455 + lift + crease) * math.cos(a) + 0.003, (0.0410 + lift + crease) * math.sin(a) - 0.008))
                uv.append((a * 0.045 / FINE, dx * wide / FINE))
        m = quads(points, [(21 * j + k, 21 * j + k + 1, 21 * j + 22 + k, 21 * j + 21 + k) for j in range(5) for k in range(20)], "Linen", uv)
        if ((m.p.mean(1) - np.array((0, 0.003, -0.008))) * m.n[:, 0] * (0, 1, 1)).sum() < 0:
            for k in "pnu":
                setattr(m, k, getattr(m, k)[:, ::-1] * (-1 if k == "n" else 1))
        m.c = m.c * (0.90 + 0.10 * np.sin(m.p[..., 0] * 900))[..., None]
        out.append(smooth(m, 50))
    for s in (-1, 1):  # 손등 위에서 묶고 남은 두 끝
        out.append(tube([(0.014, 0.050, -0.008), (0.014 + 0.012 * s, 0.056, -0.002), (0.014 + 0.024 * s, 0.050, 0.014), (0.014 + 0.028 * s, 0.040, 0.030)], 0.0042, 6, slot="Linen", flat=0.35))
    return join(out)


def linen():
    return tube([(0.004 * math.sin(5 * y), y, 0.0) for y in np.linspace(0, 1, 9)], 0.012, 6, slot="Linen", flat=0.18)


def outward_at(m, a):
    if m.n[0, 0] @ (math.sin(a), 0, math.cos(a)) < 0:
        for k in "pnu":
            setattr(m, k, getattr(m, k)[:, ::-1] * (-1 if k == "n" else 1))
    return m


def main(path):
    v.bpy.ops.wm.read_factory_settings(use_empty=True)
    meshes = {}
    for name, square in (("CoverRound", False), ("CoverSquare", True)):
        meshes[name], meshes[name + "Seam"] = (m.scale(SMALL, SMALL, SMALL) for m in cover(square))
    meshes |= {"Splint": splint(), "Linen": linen()}
    for name, m in meshes.items():
        lo, hi = m.bounds()
        assert np.isfinite(m.p).all() and len(m.p) < 6000, (name, len(m.p))
        assert not name.startswith("Cover") or lo[1] > -0.16 and hi[1] < 0.01 and np.abs(np.r_[lo[[0, 2]], hi[[0, 2]]]).max() < 0.056, (name, lo, hi)
        print(f"{name:16} {len(m.p):5} {lo.round(3).tolist()} {hi.round(3).tolist()}", flush=True)
    v.write(path, meshes, sheets(v.decode(kept(Path(__file__).with_name("village.glb"))["Yard"][0])))
    print("크기", round(Path(path).stat().st_size / 1e6, 2), "MB")


if __name__ == "__main__":
    main(sys.argv[sys.argv.index("--") + 1])
