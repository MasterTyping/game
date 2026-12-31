"""종탑의 꼭대기와 바깥 내리막에만 있는 것. 비탈 회랑의 슬레이트 지붕과 그것을 인 돌기둥이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/bel_peal.py -- game/assets/scans/bel_peal.glb [이름,이름]

- 연장은 `belfry.py`의 것이고 그림은 `belfry.glb`의 것을 함께 쓴다.
- 지붕은 x가 내려가는 쪽이고 걷는 윗면이 y 0이다. 폭은 `sim/src/belfry/slope.rs`의 `HALF`를 따른다.
"""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import village as v  # noqa: E402
import well  # noqa: E402
from belfry import beam, g, join, stone  # noqa: E402

HALF, LONG = 3.2, 1.46


def roof(seed):
    """지붕 한 칸. 슬레이트 세 줄이 겹치고 밑에 널과 서까래가 있다."""
    m = []
    for row in range(3):
        x = -LONG / 2 + LONG / 3 * (row + 0.5)
        cut = g.split(2 * HALF, 0.34, 0.62) - HALF
        for z0, z1 in zip(cut, cut[1:]):
            if g.dice.random() < 0.035:
                continue
            tone = g.dice.uniform(0.62, 1.0)
            s = v.block(LONG / 3 + 0.16, 0.035, z1 - z0 - 0.012, "Slate").spin(g.dice.normal(0, 1.2)).spin(-3.4, "z")
            m.append(s.move(x, -0.02 + g.dice.uniform(-0.012, 0.008), (z0 + z1) / 2).tint(tone, tone * 0.97, tone * 0.92))
    for z0 in np.arange(-HALF, HALF - 0.1, 0.8):
        m.append(beam((-LONG / 2, -0.085, z0 + 0.4), (LONG / 2, -0.085, z0 + 0.4), 0.78, 0.05, "Dark", detail=0).tint(0.6))
    for z in (-HALF + 0.12, -1.1, 1.1, HALF - 0.12):  # 길을 따라 누운 들보
        m.append(beam((-LONG / 2 - 0.05, -0.26, z), (LONG / 2 + 0.05, -0.26, z), 0.24, 0.30, "Oak", detail=1))
    m.append(beam((0, -0.48, -HALF - 0.25), (0, -0.48, HALF + 0.25), 0.22, 0.24, "Oak", detail=1))
    m = g.aged(v.refine(join(m), 0.8), seed, moss=0.55, far=0.6, rays=12, dark=0.32, streak=0.4)
    return m


def head():
    """기둥머리의 까치발 틀. 꼭대기가 지붕의 밑이고 y 0이다."""
    m = [beam((0, -0.22, -2.9), (0, -0.22, 2.9), 0.40, 0.42, "Oak", detail=1)]
    m += [beam((0, -2.5, s * 0.9), (0, -0.36, s * 2.5), 0.28, 0.30, "Oak", (1, 0, 0), 1) for s in (-1, 1)]
    m += [beam((s * 0.4, -2.6, 0), (s * 1.5, -0.35, 0), 0.24, 0.26, "Oak", (0, 0, 1), 1) for s in (-1, 1)]
    m.append(stone(2.3, 0.42, 2.6, 160, 0.05, 0.18, 9, "Mossy").move(0, -2.55, 0))
    return g.aged(v.refine(join(m), 0.9), 2230, moss=0.4, far=0.8, rays=12, dark=0.3)


def pier():
    """돌기둥 한 도막. 높이 8이고 꼭대기가 y 0이다. 네 귀의 돌이 엇물린다."""
    m, y, k = [], -8.0, 0
    while y < -0.05:
        h = min(g.dice.uniform(0.46, 0.74), -y)
        for x in (-1, 1):
            for z in (-1, 1):
                wide = (k + (x * z > 0)) % 2
                w, d = (1.12, 0.74) if wide else (0.74, 1.12)
                m.append(stone(w, h - 0.014, d, 54, 0.035, 0.14, 7, "Mossy" if g.dice.random() < 0.25 else "Hewn").move(x * (0.95 - w / 2 + 0.05), y + h / 2, z * (1.08 - d / 2 + 0.05)))
        y, k = y + h, k + 1
    core = v.refine(v.block(1.75, 8.0, 2.0, "Oak"), 0.8)
    m.append(g.skinned(core, "Rubble").tint(0.55).move(0, -4.0, 0))
    return well.stained(join(m), 2240, -30)


MODELS = {"SloRoof": lambda: roof(2200), "SloRoofB": lambda: roof(2210), "SloHead": head, "SloPier": pier}

if __name__ == "__main__":
    b.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
