"""끝 층 "남탑 꼭대기"의 턱과 비계. 짓다 만 여덟모의 바깥 낯, 짐을 부리던 턱과 하역 널, 벽에 매단 비계의 칸들, 벗어 놓은 돌과 짐칸이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/sum_ramp.py -- game/assets/scans/sum_ramp.glb [이름,이름]

- 연장은 `steeple.py`의 것이고 그림은 `belfry.glb`의 것을 이름으로 빌린다.
- 벽은 밑의 가운데가 원점이고 낯이 +z다. 비계의 칸은 윗면의 가운데가 원점이고 +x가 오르는 쪽, +z가 허공 쪽이다. 턱과 하역 널은 탑의 축이 원점이고 +x가 바깥이다.
- shortcut: 벽은 여덟모의 낯 하나를 되풀이하고 비계는 세 칸을 돌려 쓴다. 갈래 B가 자리마다의 것으로 늘린다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import gutter as g  # noqa: E402
import keep as k  # noqa: E402
import steeple  # noqa: E402
import village as v  # noqa: E402
from gutter import stone  # noqa: E402
from steeple import RUST, stain  # noqa: E402
from village import beam, block, join  # noqa: E402

FACE, HIGH = 10.24, 16.0  # 여덟모의 낯 하나. `summit/ramp.rs`의 `FACE`와 벽의 윗변이다
HEMP = (0.52, 0.42, 0.27)  # 비바람에 바랜 삼줄
WALL = -2.85  # 비계의 가운데에서 벽까지


def at(r, a, y=0.0):
    q = math.radians(a)
    return (r * math.cos(q), y, -r * math.sin(q))


def wall(kind):
    """여덟모의 낯 하나. 0 비계 구멍이 줄지어 난 데, 1 쇠로 동여맨 금, 2 물이 많이 흐른 데, 3 창이 난 데. 윗변은 저마다 다르게 끊겼다."""
    seed, path = 11000 + 60 * kind, k.straight(FACE)
    jag = lambda s: HIGH - 0.9 + 0.55 * math.sin(s * (0.9 + 0.2 * kind) + kind * 2) + 0.3 * math.sin(s * 2.7 + kind)
    hole = [(FACE / 2, lambda y: 0.62 if y < 8.9 else math.sqrt(max(0.62 ** 2 - (y - 8.9) ** 2, 0)), 6.6, 9.5)] if kind == 3 else []
    m = k.ashlar(path, 0.0, HIGH - 2.0, seed, (0.05, 0.09, 0.06, 0.07)[kind], hole, (0.42, 0.78), (0.7, 1.9), jag)
    m.append(k.dark(FACE, HIGH - 1.9, 0.4, 0, HIGH / 2 - 0.9, -0.34, 0.1))
    for y in (4.5, 9.0, 13.4):  # 비계의 가로장을 꽂던 구멍과 거기서 흐른 물
        for x in (-3.4, 0.0, 3.4)[kind == 3 and y == 9.0 and 1 or 0:: 2 if kind == 3 and y == 9.0 else 1]:
            m += [k.dark(0.30, 0.34, 0.10, x, y, 0.06, 0.04), stone(0.62, 0.20, 0.30, 40, 0.03, 0.08, 4).move(x, y + 0.27, 0.06)]
    m += k.tears(path, 0.5, HIGH - 2.5, (3, 1, 2, 2)[kind], lambda s, y: kind != 3 or abs(s - FACE / 2) > 1.6)
    if kind == 1:
        for y in (3.2, 7.0, 11.0):
            m += [block(1.5, 0.12, 0.05, "Iron").spin(8 * (1 if y == 7.0 else -1), "z").move(1.1, y, 0.14)] + [block(0.16, 0.34, 0.07, "Iron").move(1.1 + s * 0.7, y, 0.15) for s in (-1, 1)]
    if kind == 3:
        m.append(g.framed(path, FACE / 2, 6.6, 0.62, 2.3, 50).move(0, 0, 0.06))
    m += k.ledge(path, 0.0, 0.5, 0.20)
    m = steeple.done(join(m), seed + 21)
    for x, top, long in ((-3.4, 13.2, 5.0), (0.0, 8.8, 4.0), (3.4, 4.3, 3.6), (1.1, 7.0, 3.0))[: 4 if kind == 1 else 3]:
        stain(m, x, top, long, 0.5, RUST if kind == 1 and x == 1.1 else (0.50, 0.53, 0.42), seed + int(10 * x) + 70)
    m.c = np.clip(m.c, 0, 1)
    return m


def ledge():
    """턱의 한 쪽(10.4도). 닳은 판돌이고 밑은 세 번 내민돌이 받친다."""
    half, m = 5.19, []
    cut = 12.1 + g.split(4.95, 0.9, 1.5)
    for r0, r1 in zip(cut, cut[1:]):
        r = (r0 + r1) / 2
        wide = math.radians(2 * half) * r
        q = g.split(wide, 0.8, 1.5) - wide / 2
        for a, c in zip(q, q[1:]):
            m.append(stone(r1 - r0 - 0.015, 0.26, c - a - 0.015, 60, 0.03, 0.10, 6).move(0, -0.13 + g.dice.uniform(-0.012, 0.0), 0).spin(0).turn(np.eye(3), (r, 0, 0)).spin(math.degrees((a + c) / 2 / r)))
    for y, r in ((-0.55, 16.4), (-1.15, 15.2), (-1.75, 14.0)):
        for a in (-half * 0.66, 0, half * 0.66):
            m.append(stone(r - 12.0, 0.58, math.radians(half * 0.66) * r - 0.02, 50, 0.05, 0.16, 6).move((r + 12.0) / 2, y, 0).spin(a))
    return steeple.done(join(m), 11300)


def bay():
    """턱 밖으로 내민 하역 널(24도). 바깥 끝은 짐에 쓸려 닳았다."""
    m = []
    for a in np.arange(-11.6, 11.7, 0.94):
        m.append(beam((16.4, -0.045, 0), (17.85 + g.dice.uniform(-0.05, 0.05), -0.045, 0), 0.27, 0.09, "Dark" if g.dice.random() < 0.3 else "Oak").tint(g.dice.uniform(0.65, 1)).spin(a))
    for r in (16.9, 17.7):
        m += [beam(at(r, a, -0.20), at(r, a + 8.0, -0.20), 0.20, 0.22, "Oak", detail=1) for a in (-12, -4, 4)]
    m += [beam(at(14.6, a, -2.3), at(17.6, a, -0.3), 0.24, 0.24, "Oak", detail=1) for a in (-9, 0, 9)]
    return b.wooden(m, 11350)


def frame(long, heavy=1.0):
    """널을 진 가로장과 도리, 벽을 딛는 버팀목."""
    m = [beam((-long / 2 - 0.1, -0.21, z), (long / 2 + 0.1, -0.21, z), 0.18, 0.20, "Oak", detail=1) for z in (-1.45, 1.45)]
    m += [beam((0, -0.42, WALL - 0.3), (0, -0.42, 2.05), 0.26 * heavy, 0.24, "Oak", detail=2), beam((0, -3.1, WALL - 0.1), (0, -0.5, 1.15), 0.22 * heavy, 0.22, "Oak", detail=2)]
    return m + [block(0.34, 0.08, 0.30, "Iron").move(0, -0.42, z) for z in (WALL + 0.25, 1.1)]


def way(kind):
    """비계의 길 한 칸(길이 2.66, 폭 3.7). 0 성한 헌 널, 1 덧댄 널이 섞인 데, 2 미끄럼막이를 박은 데."""
    m, x = frame(2.66), -1.33
    while x < 1.30:
        w = min(g.dice.uniform(0.25, 0.36), 1.33 - x)
        tone = (1.25, 1.12, 0.92) if kind == 1 and g.dice.random() < 0.35 else [g.dice.uniform(0.6, 1.0)] * 3
        m.append(beam((x + w / 2, -0.05 + g.dice.uniform(-0.01, 0.006), -1.85 + g.dice.uniform(-0.1, 0.05)), (x + w / 2, -0.05, 1.85 + g.dice.uniform(-0.05, 0.1)), w - 0.015, 0.10, "Dark" if g.dice.random() < 0.3 else "Oak").tint(*tone))
        x += w
    if kind == 2:
        m += [beam((q, 0.015, -1.2), (q, 0.015, 1.2), 0.07, 0.04, "Oak").tint(0.8) for q in (-0.85, 0.0, 0.85)]
    return b.wooden(m, 11400 + kind)


def broken(kind):
    """부러졌던 단(길이 3). 헌 널의 부러진 끝 위에 새 널을 평평하게 이었고 이은 데를 줄로 동였다."""
    m = frame(3.0, 1.25)
    for n, x in enumerate(np.arange(-1.36, 1.4, 0.30)):  # 허공 쪽으로 부러져 나간 헌 널
        m.append(beam((x, -0.13, -1.85), (x, -0.13, g.dice.uniform(-0.4, 1.0)), 0.28, 0.08, "Dark").tint(0.6))
    for z in np.arange(-1.68, 1.75, 0.335):  # 길을 따라 누인 새 널
        m.append(beam((-1.56, -0.05, z), (1.56, -0.05, z), 0.32, 0.09, "Oak").tint(*(g.dice.uniform(0.92, 1.1) * np.array((1.35, 1.18, 0.92)))))
    for x in (-1.1, 1.1):
        m.append(v.rope([(x, 0.03, -1.9), (x + 0.03, 0.035, 0), (x, 0.03, 1.9), (x, -0.55, 1.75), (x, -0.55, -1.75)], 0.028, True).tint(*HEMP))
    if kind:
        m.append(beam((0.1 * kind, -0.9, 1.2), (1.3, -0.3, 1.5), 0.16, 0.14, "Oak", detail=1).tint(1.2, 1.08, 0.9))
    return b.wooden(m, 11450 + kind)


def stub(kind):
    """부러진 단에서 돌길 쪽으로 남은 들보 둘. 벽의 낯이 원점이고 그 사이 2.9로 돌이 지난다."""
    m = []
    for s in (-1, 1):
        long, x = 4.9 - 0.5 * ((kind + (s > 0)) % 3), s * 1.72
        m += [beam((x, 0, -0.4), (x, 0.02, long), 0.42, 0.36, "Oak", detail=2), beam((x, -2.6, -0.2), (x, -0.15, 3.1), 0.28, 0.26, "Oak", detail=2)]
        m += [beam((x + g.dice.uniform(-0.1, 0.1), g.dice.uniform(-0.1, 0.1), long - 0.2), (x + g.dice.uniform(-0.12, 0.12), g.dice.uniform(-0.12, 0.12), long + g.dice.uniform(0.15, 0.6)), 0.10, 0.08, "Oak").tint(1.15, 1.0, 0.8) for _ in range(4)]  # 찢긴 결
        m += [block(0.48, 0.42, 0.10, "Iron").move(x, 0, 0.9), stone(0.9, 0.5, 0.5, 60, 0.04, 0.12, 6).move(x, 0.45, 0.0), stone(0.8, 0.5, 0.6, 60, 0.04, 0.12, 6).move(x, -2.85, 0.1)]
        m += [beam((x - s * 0.0, 0.23, z), (x + s * 1.3, 0.21, z + 0.1), 0.26, 0.07, "Dark").tint(0.7) for z in (1.6, 2.1, 2.9)]  # 헌 널 몇 장
    return b.wooden(m, 11500 + kind)


def shed():
    """반짝이 껴입었다 벗어 벽 밑에 가지런히 놓은 돌들. 큰 것부터 작은 것까지 다섯이다."""
    m, x = [], -1.5
    for n, (w, h, d) in enumerate(((0.85, 0.50, 0.62), (0.70, 0.62, 0.50), (0.60, 0.40, 0.52), (0.46, 0.44, 0.40), (0.34, 0.26, 0.34))):
        m.append(stone(w, h, d, 150, 0.05, 0.16, 9).move(x + w / 2, h / 2, 0.02 * n))
        x += w + 0.10
    return steeple.done(join(m), 11880)


def cage():
    """사람 둘이 타는 짐칸. 나무 바닥과 네 기둥, 허리 높이의 널이고 +z가 트였다. 줄은 (0, 2.7, 0)의 고리에 맨다."""
    m = [beam((-0.95, -0.05, z), (0.95, -0.05, z), 0.28, 0.09, "Oak").tint(g.dice.uniform(0.6, 1)) for z in np.arange(-0.8, 0.9, 0.29)]
    m += [beam((x, -0.16, z), (x, 2.3, z), 0.13, 0.13, "Oak", (0, 0, 1), 1) for x in (-0.95, 0.95) for z in (-0.9, 0.9)]
    m += [beam((-1.02, y, -0.9), (1.02, y, -0.9), 0.20, 0.05, "Oak", (0, 0, 1)) for y in (0.25, 0.6, 0.95)] + [beam((s * 0.95, y, -0.9), (s * 0.95, y, 0.9), 0.20, 0.05, "Oak", (1, 0, 0)) for y in (0.25, 0.6, 0.95) for s in (-1, 1)]
    m += [beam((-1.05, 2.3, z), (1.05, 2.3, z), 0.14, 0.14, "Oak", detail=1) for z in (-0.9, 0.9)] + [beam((0, 2.42, -1.0), (0, 2.42, 1.0), 0.18, 0.16, "Oak", detail=1)]
    m += [v.hoop(0.11, 0.04).move(0, 2.62, 0)] + [block(0.18, 0.18, 0.18, "Iron").move(x, 2.3, z) for x in (-0.95, 0.95) for z in (-0.9, 0.9)]
    return b.wooden(m, 11900)


MODELS = {
    **{f"SumWall{n}": (lambda n=n: wall(n)) for n in range(4)}, "SumLedge": ledge, "SumBay": bay,
    **{f"SumWay{n}": (lambda n=n: way(n)) for n in range(3)}, **{f"SumBroken{n}": (lambda n=n: broken(n)) for n in range(3)}, **{f"SumStub{n}": (lambda n=n: stub(n)) for n in range(3)},
    "SumShed": shed, "SumCage": cage,
}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
