"""끝 층 "남탑 꼭대기"의 안. 처음으로 열린 돌계단과 그것을 두른 벽, 마감돌이 물린 둥근 천장, 문짝, 창가의 물건이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/sum_stair.py -- game/assets/scans/sum_stair.glb [이름,이름]

- 디딤돌과 천장은 탑의 축이 원점이고 +x가 바깥이다. 디딤돌은 윗면이 y 0이다. 벽은 밑의 가운데가 원점이고 낯이 +z다.
- shortcut: 벽은 세 칸을 돌려 쓰고 창가의 물건은 자리만 잡았다. 갈래 C가 짓는다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import gutter as g  # noqa: E402
import keep as k  # noqa: E402
import loft  # noqa: E402
import steeple  # noqa: E402
import village as v  # noqa: E402
from gutter import stone  # noqa: E402
from steeple import stain  # noqa: E402
from sum_ramp import HEMP, at  # noqa: E402
from village import beam, block, join  # noqa: E402

BAY, TALL = 4.56, 5.4  # 벽 한 칸(22.5도). `summit/stair.rs`의 `TIER`다
STEP = 3.4  # 디딤돌 하나의 각(도)


def step(kind):
    """벽에서 가운데로 내민 디딤돌 하나. 아무도 밟지 않아 모서리가 살아 있고 먼지가 앉았다."""
    m = v.refine(stone(5.55, 0.46, 1.0, 320, 0.02, 0.06, 5, "Hewn"), 0.5)
    m = m.move(8.72, -0.23, 0)
    m.p[..., 2] *= m.p[..., 0] * math.radians(STEP + 0.5)
    m = steeple.done(m, 12000 + kind, -9)
    m.c *= np.where(m.n[..., 1:2] > 0.5, (1.16, 1.0, 1.20), 1.0)  # 볕이 들지 않던 디딤에는 이끼가 없다
    return m.tint(*((1.18, 1.10, 0.98) if kind else (1.06, 1.0, 0.90)))


def bay(kind):
    """안벽 한 칸. 0 성한 데, 1 창이 난 데, 2 물이 흐른 데."""
    seed, path = 12100 + 60 * kind, k.straight(BAY)
    hole = [(BAY / 2, lambda y: 0.60 if y < 3.0 else math.sqrt(max(0.36 - (y - 3.0) ** 2, 0)), 0.9, 3.6)] if kind == 1 else []
    if kind == 1:  # 창으로 하늘이 보이게 뒤를 막지 않는다
        m = [loft.clad(path, 0.0, lambda s: TALL, None, hole, (0.38, 0.70), (0.6, 1.5), (-0.02, 0.09))]
        m += [k.dark(1.7, 0.9, 0.3, 0, 0.42, -0.3, 0.1), k.dark(1.7, TALL - 3.55, 0.3, 0, (TALL + 3.55) / 2, -0.3, 0.1)]
    else:
        m = k.ashlar(path, 0.0, TALL, seed, (0.03, 0.03, 0.10)[kind], (), (0.38, 0.70), (0.6, 1.5))
    if kind == 1:
        side = BAY / 2 - 0.85
        m += [k.dark(side, TALL, 0.3, s * (BAY / 2 - side / 2), TALL / 2, -0.3, 0.1) for s in (-1, 1)]
        m += [k.dark(0.10, 2.9, 1.1, s * 0.70, 2.25, -0.55, 1.5) for s in (-1, 1)] + [k.dark(1.5, 0.1, 1.1, 0, 0.82, -0.55, 1.6), k.dark(1.5, 0.1, 1.1, 0, 3.7, -0.55, 1.1)]
        m.append(g.framed(path, BAY / 2, 0.9, 0.60, 2.1, 54).move(0, 0, 0.05))
        m.append(stone(1.9, 0.20, 0.9, 110, 0.04, 0.12, 7).move(0, 0.78, 0.12))
    else:
        m.append(k.dark(BAY, TALL, 0.3, 0, TALL / 2, -0.3, 0.1))
    if kind == 2:
        m += k.tears(path, 0.3, TALL - 0.3, 2)
    m = steeple.done(join(m), seed + 9, -9)
    if kind == 2:
        stain(m, 0.5, 5.2, 4.4, 0.6, (0.50, 0.55, 0.42), seed + 11)
    m.c = np.clip(m.c, 0, 1)
    return m


def slit():
    """창의 쇠살. 창 칸의 원점에 놓는다."""
    m = [g.rod((x, 0.9, -0.42), (x, 3.6 if abs(x) < 0.1 else 3.48, -0.42), 0.020) for x in (-0.36, 0.0, 0.36)] + [g.rod((-0.62, y, -0.42), (0.62, y, -0.42), 0.018) for y in (1.5, 2.2, 2.9)]
    return b.oiled(join(m), 12300, 0.6)


def dome():
    """둥근 천장의 한 낯(45도). 갈비가 이음을 덮고, 꼭대기의 테 밑으로 마감돌의 밑면이 보인다. 마루가 y 0이라 밑으로 내려간다."""
    y = lambda r: -4.4 + 3.9 * (1 - ((r - 0.9) / 10.8) ** 2)
    r, a = np.linspace(11.7, 0.9, 16), np.linspace(-22.6, 22.6, 9)
    points = [(q * math.cos(math.radians(c)), y(q), -q * math.sin(math.radians(c))) for q in r for c in a]
    uv = [(math.radians(c) * max(q, 3.0) / 1.3, q / 1.3) for q in r for c in a]
    face = lambda i, j: i * 9 + j
    shell = v.quads(points, [(face(i, j), face(i + 1, j), face(i + 1, j + 1), face(i, j + 1)) for i in range(15) for j in range(8)], "Hewn", uv)
    if shell.n[0, 0, 1] > 0:
        shell = v.Mesh(shell.p[:, ::-1], -shell.n[:, ::-1], shell.u[:, ::-1], shell.m, shell.c[:, ::-1])
    m = [shell.tint(0.80, 0.72, 0.58)]
    q = np.linspace(11.6, 1.0, 11)
    for p, c in zip(q, q[1:]):
        one, two = np.array((p, y(p) - 0.16, 0)), np.array((c, y(c) - 0.16, 0))
        m.append(g.set_(stone(np.linalg.norm(two - one) - 0.012, 0.44, 0.48, 60, 0.03, 0.09, 5), (one + two) / 2, two - one).spin(-22.5))
    m = steeple.done(join(m), 12340, -9)
    stain(m, 7.0, 0.0, 4.0, 1.2, (0.55, 0.58, 0.46), 12350)
    m.c = np.clip(m.c, 0, 1)
    return m


def door():
    """참나무 문짝 하나(폭 1.34, 높이 2.95). 돌쩌귀 쪽의 밑이 원점이고 +x로 뻗으며 -z를 본다."""
    return b.oiled(v.refine(g.leaf(1.34, 2.95), 0.4), 12400, 0.45).move(0.67, 0, 0)


def pack():
    """그렝이가 내려놓은 지게. 벽에 비스듬히 기댔다."""
    m = [beam((s * 0.20, 0, 0), (s * 0.13, 1.25, 0), 0.07, 0.07, "Oak", (0, 0, 1)) for s in (-1, 1)] + [beam((-0.19 + 0.02 * n, 0.22 + 0.3 * n, 0), (0.19 - 0.02 * n, 0.22 + 0.3 * n, 0), 0.05, 0.05, "Oak") for n in range(4)]
    m += [beam((s * 0.17, 0.42, 0), (s * 0.19, 0.62, 0.55), 0.06, 0.06, "Oak") for s in (-1, 1)] + [v.rope([(0.15, 1.0, -0.02), (0.0, 0.85, -0.12), (-0.15, 1.0, -0.02)], 0.02)]
    return b.oiled(v.refine(join(m), 0.3), 12420, 0.4).spin(-14, "x")


def cup():
    """식은 잔."""
    return b.oiled(v.refine(b.turned([(0.0, 0.0), (0.0, 0.032), (0.06, 0.042), (0.085, 0.043), (0.085, 0.037), (0.02, 0.028), (0.02, 0.0)], "Brass", 20), 0.05), 12440, 0.3)


def net():
    """걷어서 개켜 놓은 그물."""
    m = []
    for n in range(7):
        w, d = 0.55 - 0.02 * n, 0.36 - 0.015 * n
        q = np.linspace(0, 2 * math.pi, 26)[:-1]
        m.append(v.rope([(w * math.copysign(abs(math.cos(t)) ** 0.5, math.cos(t)) + 0.02 * math.sin(5 * t + n), 0.03 + 0.05 * n + 0.012 * math.sin(3 * t + n), d * math.copysign(abs(math.sin(t)) ** 0.5, math.sin(t))) for t in q], 0.026, True))
        m += [v.rope([(x, 0.03 + 0.05 * n, -d), (x + 0.05, 0.04 + 0.05 * n, d)], 0.018) for x in np.linspace(-w * 0.8, w * 0.8, 6)]
    return g.shaded(join(m).tint(*HEMP), far=0.4, rays=8, dark=0.35)


MODELS = {
    "SumStep0": lambda: step(0), "SumStep1": lambda: step(1), **{f"SumBay{n}": (lambda n=n: bay(n)) for n in range(3)}, "SumSlit": slit, "SumDome": dome, "SumDoor": door,
    "SumPack": pack, "SumCup": cup, "SumNet": net,
}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
