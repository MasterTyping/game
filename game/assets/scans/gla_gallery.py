"""유리홀의 방 0 "높은 회랑"에만 있는 것. 우물에서 홀로 나가는 홍예와 안쪽 창살의 빗장.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/gla_gallery.py -- game/assets/scans/gla_gallery.glb [이름,이름]

- 연장은 `glass.py`의 것이고 그림은 `glass.glb`의 것을 함께 쓴다. 새 이름은 `Gal`로 시작한다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import glass  # noqa: E402
import gutter as g  # noqa: E402
import loft  # noqa: E402
import village as v  # noqa: E402
import well  # noqa: E402
from village import beam, block, join  # noqa: E402

ARCH = (3.55, 2.5, 4.75)  # 트인 데의 반폭, 홍예가 시작하는 높이, 벽 끝까지의 반폭


def arch():
    """무너지다 만 벽에 남은 큰 홍예. 바닥의 가운데가 원점이고 앞뒤가 같다. 꼭대기는 허물어졌다."""
    half, spring, far = ARCH
    top = lambda s: 8.6 + 1.5 * math.sin(s * 0.62 + 0.4) + 0.35 * math.sin(s * 3.1)
    line = np.linspace(far, -far, 34)
    path = (np.stack([line, np.zeros(34)], 1), np.tile((0.0, 1.0), (34, 1)))
    inner = lambda q: half + 0.30 if q < spring else math.sqrt(max((half + 0.36) ** 2 - (q - spring) ** 2, 0))
    m = []
    for turn in (0, 180):
        v.STONE, v.COURSE = 0.72, 0.5
        side = [loft.clad(path, -0.6, top, lambda q: 0.35 + 0.9 * g.solid_noise(q + turn, 0.4, 3000), [(far, inner, -1.0, spring + half + 0.4)], (0.34, 0.6), (0.5, 1.3), (0.0, 0.06))]
        side.append(g.framed(well.flat_path(far), far, 0.0, half, spring, 46))
        m.append(join(side).move(0, 0, 0.42).spin(turn))
    # 돌 사이로 비치는 막돌 속. 트인 데를 따라 기둥처럼 쌓는다
    cut = np.linspace(-far, far, 39)
    for a, b in zip(cut, cut[1:]):
        x = abs(a + b) / 2
        low = -0.6 if x > half + 0.2 else spring + math.sqrt(max((half + 0.36) ** 2 - x * x, 0))
        high = top(far - (a + b) / 2) - 0.12
        m.append(g.skinned(v.refine(block(b - a, high - low, 0.80), 0.7), "Rubble").tint(0.6).move((a + b) / 2, (high + low) / 2, 0))
    return glass.finish(m, 3000, 0.8, moss=0.2)


def bar():
    """창살을 가로지른 빗장. 원점이 굴대이고 x로 4.1 뻗는다. 쇠를 두른 헌 참나무다."""
    m = [beam((-0.18, 0, 0), (4.1, 0, 0), 0.17, 0.12, "Oak", detail=2)]
    m += [block(0.10, 0.20, 0.15, "Iron").move(x, 0, 0) for x in (0.0, 1.1, 2.9, 3.9)]
    m += [block(4.0, 0.035, 0.02, "Iron").move(2.0, 0, z) for z in (-0.068, 0.068)]
    m.append(glass.ring(-0.11, 0.11, 0.0, 0.055))
    return glass.finish(m, 3010, 0.4)


def hooks():
    """빗장이 걸리는 두 쇠. 원점은 빗장의 굴대다. 앞의 것은 위가 트였다."""
    m = [block(0.12, 0.34, 0.05, "Iron").move(0, 0, z) for z in (-0.10, 0.10)]
    m += [block(0.09, 0.05, 0.42, "Iron").move(x, -0.13, -0.10) for x in (0.0, 3.8)]
    m += [block(0.09, 0.30, 0.05, "Iron").move(3.8, 0.02, 0.11)]
    return glass.finish(m, 3020, 0.3)


MODELS = {"GalArch": arch, "GalBar": bar, "GalHooks": hooks}

if __name__ == "__main__":
    glass.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
