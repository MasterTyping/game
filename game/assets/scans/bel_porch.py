"""종탑의 첫 방 "벙어리 종의 현관"에만 있는 것. 무너진 둑길의 두 토막이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/bel_porch.py -- game/assets/scans/bel_porch.glb [이름,이름]

- 연장은 `belfry.py`의 것이다. 그림은 `belfry.glb`의 것을 함께 써서 여기에는 재질의 이름만 남는다.
- 둑의 원점은 탑의 축이고 치수는 `sim/src/belfry/porch.rs`의 `BANKS`와 `BANK`를 따른다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import loft  # noqa: E402
import village as v  # noqa: E402
import well  # noqa: E402
from belfry import g, join, skinned, stone  # noqa: E402

BANK, DEEP = 2.4, 12.0
OUTER = [(-62.0, 17.5), (-58.5, 12.0), (-53.0, 8.0)]
INNER = [(-29.5, -1.5), (-26.0, -1.7), (-22.0, -0.5), (-18.0, 0.0)]


def curve(points, count=16):
    """`sim::belfry::curve`와 같은 매끄러운 선."""
    p = np.array(points)
    p = np.concatenate([[2 * p[0] - p[1]], p, [2 * p[-1] - p[-2]]])
    t = np.linspace(0, 1, count, endpoint=False)[:, None]
    parts = [(b_ * 2 + (c - a) * t + (a * 2 - b_ * 5 + c * 4 - d) * t * t + (b_ * 3 - a - c * 3 + d) * t ** 3) / 2 for a, b_, c, d in zip(p, p[1:], p[2:], p[3:])]
    return np.concatenate(parts + [p[-2:-1]])


def even(line, step):
    at = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))])
    s = np.linspace(0, at[-1], max(2, round(at[-1] / step) + 1))
    return np.stack([np.interp(s, at, line[:, k]) for k in (0, 1)], 1)


def bank(points, broken, seed):
    """둑길 한 토막. `broken`은 무너진 끝(0이 처음, 1이 끝)이다."""
    middle = even(curve(points), 0.5)
    way = np.gradient(middle, axis=0)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    side = np.stack([-way[:, 1], way[:, 0]], 1)  # 가는 쪽의 오른쪽
    # 오른쪽 옆을 따라가 끝을 돌아 왼쪽 옆으로 온다
    ring = np.concatenate([middle + side * BANK, (middle - side * BANK)[::-1]])
    ring = np.concatenate([ring, ring[:1]])
    ring = even(ring, 0.72)
    d = np.gradient(ring, axis=0)
    d[0] = d[-1] = ring[1] - ring[-2]
    n = np.stack([d[:, 1], -d[:, 0]], 1)
    n /= np.linalg.norm(n, axis=1, keepdims=True)
    if ((ring + n * 0.3 - middle.mean(0)) ** 2).sum() < ((ring - middle.mean(0)) ** 2).sum():
        n = -n
    # 겉돌은 밖에서 볼 때 왼쪽에서 오른쪽으로 돈다
    if np.cross(np.append(d[1], 0)[[0, 2, 1]], (0, 1, 0)) @ np.array((n[1][0], 0, n[1][1])) > 0:
        ring, n = ring[::-1], n[::-1]
    path = (ring, n)
    v.STONE, v.COURSE = 0.72, 0.56
    end = middle[-1 if broken else 0]
    low = lambda s: -0.20 - 1.1 * max(0, 1 - np.linalg.norm([np.interp(s, g.run(path), ring[:, k]) - end[k] for k in (0, 1)]) / 3.0) * loft.dice.random()
    keep = lambda p: 0.6 + 0.8 * g.solid_noise(p, 0.2, seed) + 0.4 * g.solid_noise(p, 0.7, seed + 1)
    m = [g.core(path, -DEEP, lambda s: -0.25, seed, 0.9, 0), loft.clad(path, -DEEP, low, keep, (), (0.36, 0.8), (0.6, 1.8), (0.0, 0.10))]
    # 판석. 가운데는 바퀴에 닳아 내려앉았다
    fine = even(middle, 0.05)
    s, total = 0.0, 0.05 * len(fine)
    while s < total - 0.2:
        long = min(g.dice.uniform(0.7, 1.2), total - s)
        k = min(int((s + long / 2) / total * len(fine)), len(fine) - 2)
        w = fine[k + 1] - fine[k]
        w /= np.linalg.norm(w)
        cut = g.split(2 * BANK + 0.16, 0.7, 1.5) - BANK - 0.08
        for x0, x1 in zip(cut, cut[1:]):
            near = np.linalg.norm(fine[k] - end) < 1.0
            if near and g.dice.random() < 0.35:
                continue
            q = fine[k] + np.array((-w[1], w[0])) * (x0 + x1) / 2
            piece = stone(x1 - x0 - 0.02, 0.26, long + 0.10, 50, 0.04, 0.14, 7, "Mossy" if g.dice.random() < 0.35 else "Hewn")
            m.append(g.set_(piece.move(0, -0.12 - 0.02 * (1 - ((x0 + x1) / 2 / BANK) ** 2) + g.dice.uniform(-0.015, 0.01), 0), (q[0], 0, q[1]), (-w[1], 0, w[0])))
        s += long
    # 가에 남은 난간돌. 이 빠진 듯 드문드문하다
    for sign in (-1, 1):
        for k in range(1, len(middle) - 1, 2):
            if g.dice.random() < 0.62 and np.linalg.norm(middle[k] - end) > 1.4:
                q = middle[k] + side[k] * sign * (BANK - 0.16)
                h = g.dice.choice((0.34, 0.42, 0.72), p=(0.4, 0.4, 0.2))
                m.append(g.set_(stone(0.92, h, 0.36, 60, 0.05, 0.16, 9, "Mossy").move(0, h / 2 - 0.03, 0), (q[0], 0, q[1]), (way[k][0], 0, way[k][1])))
    # 무너진 끝에서 굴러 비탈에 얹힌 돌과, 삐져나온 속의 막돌
    out = (middle[-1] - middle[-2]) if broken else (middle[0] - middle[1])
    out /= np.linalg.norm(out)
    for _ in range(22):
        y = -g.dice.uniform(0.4, 9.0)
        q = end + out * g.dice.uniform(-0.3, 0.25 + 0.10 * -y) + np.array((-out[1], out[0])) * g.dice.uniform(-2.1, 2.1)
        z = g.dice.uniform(0.45, 1.0)
        m.append(stone(z, z * 0.6, z * 0.8, 40, 0.05, 0.16, 7, "Rubble").spin(g.dice.uniform(0, 360)).spin(g.dice.uniform(-20, 20), "x").move(q[0], y, q[1]))
    return well.stained(join(m), seed + 5, 0)


def sill():
    """윗문 앞의 돌단. 회랑의 마루에 얹혔고 높이가 2다. 원점은 탑의 축이고 바닥이 y 0이다."""
    m, y = [], 0.0
    for h in (0.70, 0.66, 0.64):
        for r0, r1 in ((18.98, 20.15), (20.15, 21.45)):
            cut = g.split(3.8, 0.8, 1.5) - 1.9
            m += [b.hung(stone(x1 - x0 - 0.014, h - 0.012, r1 - r0 - 0.014, 90, 0.04, 0.15, 8, "Mossy" if g.dice.random() < 0.15 else "Hewn").move((x0 + x1) / 2, y + h / 2, 0), 0, 0, (r0 + r1) / 2) for x0, x1 in zip(cut, cut[1:])]
        y += h
    m.append(b.hung(skinned(v.refine(v.block(3.7, 1.9, 2.3), 0.7), "Rubble").tint(0.4).move(0, 0.95, 0), 0, 0, 20.2))
    return b.finish(m, 2180)


MODELS = {"PorBankOut": lambda: bank(OUTER, 1, 2100), "PorBankIn": lambda: bank(INNER, 0, 2140), "PorSill": sill}

if __name__ == "__main__":
    b.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
