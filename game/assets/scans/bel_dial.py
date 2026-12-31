"""당목의 무대에만 있는 것. 마당에 누운 시계판과 거기로 드는 길이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/bel_dial.py -- game/assets/scans/bel_dial.glb [이름,이름]

- 연장은 `belfry.py`의 것이고 그림은 `belfry.glb`의 것을 함께 쓴다.
- 원점은 시계판의 가운데이고 걷는 윗면이 y 0이다. 치수는 `sim/src/belfry/dial.rs`의 `RIM`과 `PORCH`를 따른다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import loft  # noqa: E402
import well  # noqa: E402
from belfry import at, bent, block, g, hung, join, stone  # noqa: E402

RIM, MID = 30.0, 6.0


def flags(r0, r1, a0, a1, wide, long, tone=1.0):
    """둥글게 깐 판석."""
    m, r = [], r0
    while r < r1 - 0.05:
        w = min(g.dice.uniform(*wide), r1 - r)
        if r1 - r - w < 0.35:
            w = r1 - r
        cut = np.degrees(g.split(math.radians(a1 - a0) * (r + w / 2), *long) / (r + w / 2)) + a0
        for q0, q1 in zip(cut, cut[1:]):
            s = math.radians(q1 - q0) * (r + w / 2)
            m.append(bent(stone(s - 0.014, 0.26, w - 0.016, 30, 0.03, 0.13, 5, "Mossy" if g.dice.random() < 0.18 else "Hewn"), r + w / 2, (q0 + q1) / 2, -0.13 + g.dice.uniform(-0.014, 0.008)).tint(tone * g.dice.uniform(0.82, 1.0)))
        r += w
    return m


def band(r, w, a0, a1, step=2.5):
    """바닥에 박은 놋쇠 띠."""
    n = round((a1 - a0) / step)
    return [bent(block(math.radians(step) * r + 0.004, 0.05, w, "Brass").move(0, 0, 0), r, a0 + (k + 0.5) * step, -0.013) for k in range(n)]


def sector():
    """시계판의 한 시간, 30도. 가운데에 시각을 가리키는 놋쇠 쐐기가 박혔다."""
    m = []
    for r0, r1 in ((MID, 12.0), (12.5, 21.0), (21.5, 27.4), (27.9, RIM)):
        m += flags(r0, r1, -15, 15, (0.8, 1.4), (0.8, 1.9), 0.86 if r0 == 21.5 else 1.0)
    for r in (12.25, 21.25, 27.65):
        m += band(r, 0.48, -15, 15)
    m += [hung(block(0.42, 0.06, 4.0, "Brass"), 0, -0.012, 24.4), hung(block(0.9, 0.06, 0.32, "Brass"), 0, -0.012, 26.6), hung(block(0.9, 0.06, 0.32, "Brass"), 0, -0.012, 22.2)]
    m += [hung(block(0.14, 0.06, 0.9, "Brass"), a, -0.012, 26.7) for a in (-12, -6, 6, 12)]
    # 판의 옆. 밑은 바위까지 내려간다
    p, w = g.arc(RIM - 0.08, -15, 15)
    b.v.STONE, b.v.COURSE = 0.72, 0.56
    m.append(loft.clad((p, w), -3.0, lambda s: -0.24, None, (), (0.36, 0.7), (0.6, 1.7), (0.0, 0.09)))
    q = np.linspace(-15, 15, 9)
    low = [at(r, a, -0.24) for r in (MID - 0.1, RIM - 0.2) for a in q]
    m.append(b.quads(low, [(i, i + 9, i + 10, i + 1) for i in range(8)], "Dark", [(k[0] / 2, k[2] / 2) for k in low]).tint(0.25))
    return tidy(m, 2300)


def tidy(m, seed):
    m = well.stained(join(m), seed, -30)
    green = b.ease(0.1, 0.8, g.solid_noise(m.p, 0.28, seed + 3) + 0.5 * g.solid_noise(m.p, 1.2, seed + 4)) * b.ease(0.5, 0.9, m.n[..., 1])
    g.blend(m, green * 0.7, (0.60, 0.72, 0.42))
    m.c = np.clip(m.c, 0, 1)
    return m


def middle():
    m = flags(1.6, MID - 0.5, 0, 360, (0.8, 1.2), (0.8, 1.6), 0.9) + band(MID - 0.25, 0.48, 0, 360, 7.5)
    m.append(b.turned([(-0.30, 1.6), (0.0, 1.58), (0.02, 1.45), (0.02, 0.5), (0.0, 0.42), (0.0, 0.0)], "Brass", 36))
    return tidy(m, 2320)


def path():
    """큰 문에서 시계판까지의 길. x가 가는 쪽이다. 끝의 둥근 데는 판이 덮는다."""
    m, x = [], -39.0
    while x < -28.2:
        w = g.dice.uniform(0.8, 1.3)
        cut = g.split(12.0, 0.8, 1.8) - 6.0
        for z0, z1 in zip(cut, cut[1:]):
            if math.hypot(x + w, (z0 + z1) / 2) > RIM - 0.2:
                m.append(stone(w - 0.016, 0.26, z1 - z0 - 0.014, 40, 0.035, 0.14, 6, "Mossy" if g.dice.random() < 0.25 else "Hewn").move(x + w / 2, -0.14 + g.dice.uniform(-0.014, 0.008), (z0 + z1) / 2))
        x += w
    for s in (-1, 1):
        line = np.array([(-39.0, s * 6.0), (-28.0, s * 6.0)][:: s])
        b.v.STONE, b.v.COURSE = 0.72, 0.56
        m.append(loft.clad((line, np.array([(0.0, s), (0.0, s)], float)), -3.0, lambda q: -0.2, None, (), (0.36, 0.7), (0.6, 1.7), (0.0, 0.09)))
    m.append(g.skinned(b.v.refine(block(11.0, 0.3, 11.7), 1.5), "Rubble").tint(0.3).move(-33.5, -0.42, 0))
    return tidy(m, 2340).move(33.5, 0, 0)


MODELS = {"DiaHour": sector, "DiaMid": middle, "DiaPath": path}

if __name__ == "__main__":
    b.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
