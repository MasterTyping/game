"""유리홀의 방 0 "높은 회랑"에만 있는 것. 우물에서 홀로 나가는 홍예, 안쪽 창살의 빗장, 우물의 바깥 낯, 허물어진 홀의 서쪽 벽.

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


OUT = 17.42  # 우물 바깥벽의 겉 반지름. `sim::glass::gallery::WALL`의 바깥이다


def back(kind):
    """우물 바깥벽의 겉낯 한 칸. 돌 굽도리 위에 참나무 뼈대와 비바람에 떨어진 회칠이 있다. 0은 창이 난 칸이고 `glass.bay`와 자리가 맞는다."""
    seed, half = 3100 + 40 * kind, glass.BAY / 2 + 0.05
    path = g.arc(OUT, -half, half)
    total, (wide, spring, sill) = g.run(path)[-1], glass.WINDOW
    crown = sill + spring + wide
    v.STONE, v.COURSE = 0.72, 0.5
    top = lambda s: 11.0 + 0.25 * math.sin(s * 2.7 + kind)
    hole = [(total / 2, lambda q: wide + 0.40 if q < sill + spring else math.sqrt(max((wide + 0.45) ** 2 - (q - sill - spring) ** 2, 0)), sill - 0.3, crown + 0.45)] if kind == 0 else []
    m = [loft.clad(path, -0.7, top, lambda q: 0.25 + 0.8 * g.solid_noise(q, 0.4, seed), hole, (0.34, 0.6), (0.5, 1.3), (0.0, 0.05))]
    a, y = np.meshgrid(np.linspace(-half, half, 34), np.linspace(1.5, 10.4, 60), indexing="ij")
    at = glass.at
    f = 0.75 * np.minimum(v.ease(0, 1.4, 10.4 - y) + 0.1, 1) + 1.1 * g.solid_noise(at(OUT, a, y), 0.5, seed + 5) + 0.45 * g.solid_noise(at(OUT, a, y), 1.7, seed + 6) - 0.22
    if kind == 0:
        off = np.hypot(np.radians(a) * OUT, np.maximum(y - sill - spring, 0))
        f = np.minimum(f, 4 * np.maximum(off - wide - 0.36, sill - 0.32 - y))
    q = at(1, a, 0) * (OUT + 0.02 + 0.08 * v.ease(0.0, 0.4, f))[..., None]
    q[..., 1] = y
    m.append(well.limed(q, a, f, OUT, False))
    # 뼈대: 칸 사이의 기둥, 가로대, 비스듬한 버팀대. 버팀대 하나는 썩어 떨어졌다
    r = OUT + 0.12
    m.append(beam(at(r, -half, -0.2), at(r, -half, 10.9), 0.34, 0.26, "Oak", at(1, -half), 2))
    for h, t in ((1.42, 0.26), (7.45, 0.22), (10.55, 0.30)):
        m += [beam(at(r, a0 - 0.1, h), at(r, a1 + 0.1, h), t, 0.24, "Oak", (0, 1, 0), 1) for a0, a1 in ((-half, 0), (0, half))]
    if kind:
        m.append(beam(at(r, 0, 1.4), at(r, 0, 7.4), 0.24, 0.22, "Oak", at(1, 0), 1))
        m += [beam(at(r - 0.02, a0, 1.6), at(r - 0.02, a1, 4.6), 0.20, 0.18, "Dark", at(1, a0), 1) for a0, a1 in ((-3.2, -half + 0.4),)]
    m += [beam(at(r - 0.02, s * 1.0, 10.4), at(r - 0.02, s * (half - 0.6), 7.6), 0.20, 0.18, "Dark", at(1, 0), 1) for s in ((-1, 1) if kind else (1,))]
    return glass.finish([well.stained(join(m), seed + 7, -1)], seed + 8, 0.8, moss=0.25)


def foot():
    """겉낯 밑으로 내려가는 우물의 밑동 한 칸. 높이 11.6이고 윗면이 원점이다. 이끼 낀 돌 사이에 비계를 꽂던 구멍이 남았다."""
    half = glass.BAY / 2 + 0.05
    path = g.arc(OUT - 0.05, -half, half)
    v.STONE, v.COURSE = 0.85, 0.6
    keep = lambda q: 0.28 + 0.85 * g.solid_noise(q, 0.35, 3300)
    m = [g.core(path, -11.6, lambda s: 0.0, 3301, 0.6, 0), loft.clad(path, -11.6, lambda s: 0.0, keep, (), (0.36, 0.7), (0.5, 1.5), (0.0, 0.08))]
    m += [beam(glass.at(OUT - 0.5, a, h), glass.at(OUT + d, a, h - 0.03), 0.2, 0.2, "Dark", (0, 1, 0), 1) for a, h, d in ((-4.0, -3.4, 0.5), (3.6, -3.4, 0.16), (-3.6, -8.2, 0.14), (4.1, -8.1, 0.7))]
    return glass.finish([well.stained(join(m), 3302, -12)], 3303, 1.0, moss=0.6)


WEST = (14.4, -10.5, 2.75, 4.75)  # 홀의 서쪽 벽: 반폭, 무대로 드는 문의 자리와 반폭과 높이


def front():
    """허물어진 홀의 서쪽 벽. 바닥의 가운데가 원점이고 밖(z)을 본다. x는 남쪽이다. 문이 선 북쪽은 남았고 가운데는 무너져 홀이 들여다보인다."""
    far, door, half, high = WEST
    line = np.array((-14.4, -13.4, -10.5, -7.4, -5.4, -3.0, 0.5, 4.0, 7.0, 9.5, 12.0, 14.4))
    tall = np.array((9.4, 7.6, 5.7, 5.4, 3.6, 1.9, 1.1, 1.3, 2.4, 4.4, 7.4, 9.8))
    top = lambda s: float(np.interp(s - far, line, tall)) + 0.30 * math.sin(s * 2.9) + 0.16 * math.sin(s * 7.3)
    x = np.linspace(-far, far, 61)
    path = (np.stack([x, np.zeros(61)], 1), np.tile((0.0, 1.0), (61, 1)))
    v.STONE, v.COURSE = 0.72, 0.5
    keep = lambda q: 0.35 + 0.9 * g.solid_noise(q, 0.4, 3400)
    m = [loft.clad(path, -0.8, top, keep, [(door + far, lambda q: half, -1.0, high)], (0.34, 0.6), (0.5, 1.3), (0.0, 0.06)).move(0, 0, 0.45)]
    for a, b in zip(x, x[1:]):
        c = (a + b) / 2
        high_, low = top(c + far) - 0.10, high if abs(c - door) < half else -0.8
        m.append(g.skinned(v.refine(block(b - a, high_ - low, 0.86), 0.8), "Rubble").tint(0.7).move(c, (high_ + low) / 2, 0))
    # 회칠은 비를 덜 맞은 문 둘레에만 남았다
    p, y = np.meshgrid(np.linspace(-far, far, 110), np.linspace(0.3, 8.6, 44), indexing="ij")
    q = np.stack([p, y, np.full_like(p, 0.52)], -1)
    f = 0.35 + 1.1 * g.solid_noise(q, 0.45, 3401) + 0.4 * g.solid_noise(q, 1.7, 3402) - 0.10 * y
    f = np.minimum(f, 1.5 * (np.vectorize(top)(p + far) - 0.7 - y))
    f = np.minimum(f, 3 * np.maximum(np.abs(p - door) - half - 0.1, y - high - 0.2))
    m.append(well.limed(q, p, f, 57.3, False))
    # 무너진 큰 창의 남은 문설주와, 그 밑에 쏟아진 돌
    for side, rows in ((-5.2, 7), (7.6, 6)):
        m += [g.stone(0.62 if k % 2 else 0.46, 0.43, 0.70, 40).move(side, 0.35 + 0.44 * k, 0.22) for k in range(rows)]
    for k in range(26):
        size = g.dice.uniform(0.3, 0.75)
        m.append(g.stone(size * 1.4, size * 0.8, size, 40).spin(g.dice.uniform(0, 360)).move(g.dice.uniform(-4.5, 7.0), size * 0.3, -g.dice.uniform(0.6, 2.6)))
    return glass.finish([well.stained(join(m), 3403, 0)], 3404, 0.9, moss=0.35)


def base():
    """홀을 땅에서 받치는 축대 한 칸. 폭 8.4에 높이 30이고 윗면의 가운데가 원점이며 z가 밖이다. 버팀벽과 막힌 홍예가 있고 회칠은 처마 밑에만 남았다."""
    half, deep = 4.2, 30.0
    path = (np.stack([np.linspace(-half, half, 9), np.zeros(9)], 1), np.tile((0.0, 1.0), (9, 1)))
    v.STONE, v.COURSE = 1.0, 0.8
    round_ = lambda q: 2.0 if q < -5.0 else math.sqrt(max(2.0 ** 2 - (q + 5.0) ** 2, 0))
    m = [loft.clad(path, -deep, lambda s: 0.0, lambda q: 0.30 + 0.9 * g.solid_noise(q, 0.25, 3500), [(half + 0.8, round_, -9.5, -2.9)], (0.5, 0.95), (0.8, 2.0), (0.0, 0.09))]
    m.append(g.skinned(v.refine(block(2 * half, deep, 0.5), 1.6), "Rubble").tint(0.55).move(0, -deep / 2, -0.33))
    m += [g.stone(0.44, 0.62, 0.42, 40).move(0, 2.12, 0).turn(np.array(((math.cos(t), math.sin(t), 0), (-math.sin(t), math.cos(t), 0), (0, 0, 1))), (0.8, -5.0, 0.06)) for t in np.linspace(-1.45, 1.45, 11)]
    # 버팀벽: 밑으로 갈수록 두껍고 단마다 비를 흘리는 갓돌이 얹혔다
    for k, (y0, y1, out_) in enumerate(((-1.0, -8.0, 0.7), (-8.0, -17.0, 1.2), (-17.0, -deep, 1.7))):
        y = y1
        while y < y0 - 0.2:
            tall = min(g.dice.uniform(0.6, 0.9), y0 - y)
            m.append(g.stone(1.15 + g.dice.uniform(-0.06, 0.06), tall - 0.015, out_ + 0.3, 30).move(-half + 0.75, y + tall / 2, out_ / 2 - 0.1))
            y += tall
        m.append(g.stone(1.35, 0.26, out_ + 0.5, 40).move(-half + 0.75, y0 + 0.05, out_ / 2 - 0.05))
    m += [g.stone(1.36, 0.34, 0.7, 30).move(-half + 0.7 + 1.4 * k, -0.17, 0.08) for k in range(6)]
    p, y = np.meshgrid(np.linspace(-half, half, 40), np.linspace(-7.5, -0.4, 40), indexing="ij")
    q = np.stack([p, y, np.full_like(p, 0.10)], -1)
    f = 1.1 * g.solid_noise(q, 0.4, 3501) + 0.45 * g.solid_noise(q, 1.7, 3502) + 0.22 * (y + 3.2)
    f = np.minimum(f, 3 * np.maximum(np.hypot(p - 0.8, np.maximum(y + 5.0, 0)) - 2.6, 0))
    m.append(well.limed(q, p, f, 57.3, False))
    return glass.finish([well.stained(join(m), 3503, -deep)], 3504, 1.6, moss=0.5)


MODELS = {"GalArch": arch, "GalBar": bar, "GalHooks": hooks, "GalBack0": lambda: back(0), "GalBack1": lambda: back(1), "GalFoot": foot, "GalFront": front, "GalBase": base}

if __name__ == "__main__":
    glass.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
