"""끝 층 "남탑 꼭대기"의 턱과 비계. 짓다 만 여덟모의 바깥 낯, 짐을 부리던 턱과 하역 널, 벽에 매단 비계의 칸들, 벗어 놓은 돌과 짐칸이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/sum_ramp.py -- game/assets/scans/sum_ramp.glb [이름,이름]

- 연장은 `steeple.py`의 것이고 그림은 `belfry.glb`의 것을 이름으로 빌린다.
- 벽은 밑의 가운데가 원점이고 낯이 +z다. 비계의 칸은 윗면의 가운데가 원점이고 +x가 오르는 쪽, +z가 허공 쪽이다. 턱과 하역 널은 탑의 축이 원점이고 +x가 바깥이다.
- 여덟 벽은 저마다 다른 낯이다. 차례는 `summit/ramp.rs`의 `sides`이고, 볼거리는 그 앞을 지나는 길의 눈높이에 있다.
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
KIT = (3.1, 0.35)  # 넷째 벽에 건 연장을 옮긴 만큼


def at(r, a, y=0.0):
    q = math.radians(a)
    return (r * math.cos(q), y, -r * math.sin(q))


# 낯마다: 빠진 겉돌의 몫, 단의 높이, 물때의 빛깔, 비계 구멍의 높이. 북쪽(1, 2)은 이끼로 어둡고 남쪽은 볕에 바랬다.
SIDES = [
    (0.34, (0.42, 0.78), (1.00, 0.98, 0.94), (2.2, 6.6, 11.6)),
    (0.05, (0.52, 0.90), (0.86, 0.94, 0.82), (3.4, 7.2, 14.0)),
    (0.10, (0.36, 0.62), (0.90, 0.94, 0.84), (4.0, 8.6, 12.0)),
    (0.07, (0.46, 0.84), (1.06, 0.98, 0.86), (5.0, 9.6, 14.3)),
    (0.06, (0.40, 0.70), (1.04, 1.00, 0.92), (5.2, 9.8, 13.2)),
    (0.09, (0.50, 0.86), (1.08, 1.00, 0.88), (6.4, 11.2)),
    (0.05, (0.38, 0.66), (0.98, 0.96, 0.92), (3.9, 8.0, 12.6)),
    (0.12, (0.44, 0.80), (1.02, 0.96, 0.86), (8.9, 13.2)),
]


def arched(half, low, spring):
    """벽에 낼 홍예 구멍. 가운데에서 `half`, 밑 `low`, 홍예가 `spring`에서 시작한다."""
    return (FACE / 2, lambda y: half if y < spring else math.sqrt(max(half ** 2 - (y - spring) ** 2, 0)), low, spring + half)


def wall(n):
    """여덟모의 낯 하나. 0 겉돌이 떨어진 데, 1 속을 메운 홍예, 2 물을 뱉는 홈돌, 3 비계 장대가 꽂힌 채인 데, 4 연장을 건 데, 5 올린 돌을 센 금, 6 쇠로 동여맨 금, 7 창."""
    seed, path = 11000 + 60 * n, k.straight(FACE)
    bare, course, tone, rows = SIDES[n]
    jag = lambda s: HIGH - 0.9 + 0.55 * math.sin(s * (0.9 + 0.13 * n) + n * 2) + 0.3 * math.sin(s * 2.7 + n)
    hole = {1: [arched(1.7, 9.2, 11.0)], 7: [arched(0.62, 5.4, 7.7)]}.get(n, [])
    m = k.ashlar(path, 0.0, HIGH - 2.0, seed, bare, hole, course, (0.7, 1.9), jag)
    m.append(k.dark(FACE, HIGH - 1.9, 0.4, 0, HIGH / 2 - 0.9, -0.34, 0.1))
    spots = [(x + 0.3 * math.sin(n * 5 + y), y) for y in rows for x in (-3.4, 0.0, 3.4) if not (n in (1, 7) and abs(x) < 1 and 4 < y < 13)]
    for x, y in spots:  # 비계의 가로장을 꽂던 구멍
        m += [k.dark(0.30, 0.34, 0.10, x, y, 0.06, 0.04), stone(0.62, 0.20, 0.30, 40, 0.03, 0.08, 4).move(x, y + 0.27, 0.06)]
    if n == 1:  # 짐을 들이던 홍예를 막돌로 메웠다
        m += [g.skinned(v.refine(block(3.6, 3.8, 0.2), 0.5), "Rubble").tint(0.85, 0.80, 0.70).move(0, 10.9, -0.16), g.framed(path, FACE / 2, 9.2, 1.7, 1.8, 50).move(0, 0, 0.06)]
    if n == 2:
        m += [stone(0.50, 0.34, 1.10, 80, 0.05, 0.14, 7).move(0.9, 15.0, 0.35), k.dark(0.22, 0.10, 0.12, 0.9, 15.13, 0.86, 0.05)]
    if n == 3:  # 뽑지 않고 잘라 낸 장대
        for x, y in spots[6:]:
            m += [beam((x, y, -0.2), (x + 0.02, y - 0.03, g.dice.uniform(0.45, 0.75)), 0.19, 0.19, "Oak", detail=1), v.rope([(x + 0.11 * math.cos(q), y + 0.11 * math.sin(q), 0.24 + 0.012 * q) for q in np.linspace(0, 6.28 * 3, 40)], 0.022).tint(*HEMP)]
    if n == 4:  # 쇠못에 걸린 줄타래와 나무망치, 흙손판. 첫 화면에서 보이는 앞쪽 끝의 눈높이다
        kit = [block(0.05, 0.05, 0.34, "Iron").move(x, y, 0.17) for x, y in ((-1.9, 2.3), (-0.5, 2.1), (-0.1, 2.1), (1.1, 2.3))]
        kit += [v.rope([(-1.9 + r * math.sin(q), 2.32 - 0.34 * (1 - math.cos(q)) * r / 0.24, 0.22 + 0.05 * o) for q in np.linspace(0, 6.28, 26)], 0.026, True).tint(*HEMP) for r, o in ((0.24, 0), (0.21, 1), (0.26, 1.6), (0.19, 2))]
        kit += [beam((-0.3, 1.35, 0.22), (-0.3, 2.22, 0.22), 0.05, 0.05, "Oak", (0, 0, 1), 1), beam((-0.52, 2.18, 0.22), (-0.08, 2.18, 0.22), 0.17, 0.17, "Oak", detail=1).tint(0.8)]
        kit += [beam((1.1, 1.72, 0.19), (1.1, 2.24, 0.19), 0.46, 0.035, "Oak", (0, 0, 1), 1).tint(1.1, 1.0, 0.85), beam((1.1, 1.45, 0.20), (1.1, 1.75, 0.20), 0.05, 0.05, "Oak", (0, 0, 1), 1)]
        m.append(join(kit).move(*KIT, 0))
    if n == 5:  # 돌 하나에 한 금. 벗어 둔 돌 위의 매끈한 돌판에 다섯 줄까지 차고 여섯째 줄에서 끊겼다
        m.append(stone(2.75, 1.95, 0.30, 120, 0.03, 0.10, 10).tint(0.72, 0.68, 0.62).move(-3.05, 2.62, 0.05))
        for row, count in enumerate((20, 20, 15, 20, 10, 4)):
            for c in range(count):
                x, y = -4.25 + 0.100 * c + 0.16 * (c // 5), 3.30 - 0.27 * row
                slash = c % 5 == 4
                m.append(block(g.dice.uniform(0.016, 0.026), (0.42 if slash else 0.20) * g.dice.uniform(0.85, 1.1), 0.03, "Plaster").tint(*(g.dice.uniform(0.42, 0.62) * np.array((1.0, 0.93, 0.80)))).spin(68 if slash else g.dice.uniform(-6, 6), "z").move(x - (0.25 if slash else 0), y, 0.204))
    if n == 6:
        for y in (2.6, 4.6, 6.8):
            m += [block(1.5, 0.12, 0.05, "Iron").spin(8 * (1 if y == 4.6 else -1), "z").move(1.1, y, 0.14)] + [block(0.16, 0.34, 0.07, "Iron").move(1.1 + s * 0.7, y, 0.15) for s in (-1, 1)]
        m += [k.dark(0.07, 0.8, 0.05, 1.1 + 0.12 * math.sin(y * 3), y, 0.09, 0.03).spin(0) for y in np.arange(2.0, 7.6, 0.7)]
    if n == 7:
        m.append(g.framed(path, FACE / 2, 5.4, 0.62, 2.3, 50).move(0, 0, 0.06))
    m += k.ledge(path, 0.0, 0.5, 0.20)
    m = steeple.done(join(m), seed + 21)
    flow = [(x, y - 0.2, 3.0 + 1.6 * math.sin(x + y), 0.5, (0.50, 0.53, 0.42)) for x, y in spots[:: 2]]
    flow += {2: [(0.9, 14.9, 9.0, 1.0, (0.34, 0.42, 0.28))], 6: [(1.1, y, 2.0, 0.5, RUST) for y in (2.6, 4.6, 6.8)], 4: [(KIT[0] + x, KIT[1] + 2.2, 1.6, 0.16, RUST) for x in (-1.9, -0.1, 1.1)]}.get(n, [])
    for i, (x, top, long, wide, hue) in enumerate(flow):
        stain(m, x, top, long, wide, hue, seed + i + 70)
    m.c = np.clip(m.c * tone, 0, 1)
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
            t = stone(r1 - r0 - 0.015, 0.26, c - a - 0.02, 60, 0.025, 0.07, 5).move(r, -0.13 + g.dice.uniform(-0.012, 0.0), 0)
            t.p[..., 2] *= t.p[..., 0] / r  # 바깥으로 벌어져 이웃과 맞물린다
            m.append(t.spin(math.degrees((a + c) / 2 / r)))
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
    """비계의 길 한 칸(길이 2.66, 폭 3.7). 0 성한 헌 널, 1 덧댄 널이 섞인 데, 2 미끄럼막이를 박은 데, 3 널 끝이 부러진 데, 4 겹쳐 대고 줄로 동인 데."""
    m, x = frame(2.66), -1.33
    while x < 1.30:
        w = min(g.dice.uniform(0.25, 0.36), 1.33 - x)
        tone = (1.25, 1.12, 0.92) if kind == 1 and g.dice.random() < 0.35 else [g.dice.uniform(0.6, 1.0)] * 3
        short = 0.55 * g.dice.random() if kind == 3 and g.dice.random() < 0.5 else 0.0
        m.append(beam((x + w / 2, -0.05 + g.dice.uniform(-0.01, 0.006), -1.85 + g.dice.uniform(-0.1, 0.05)), (x + w / 2, -0.05, 1.85 - short + g.dice.uniform(-0.05, 0.1)), w - 0.015, 0.10, "Dark" if g.dice.random() < 0.3 else "Oak").tint(*tone))
        x += w
    if kind == 2:
        m += [beam((q, 0.015, -1.2), (q, 0.015, 1.2), 0.07, 0.04, "Oak").tint(0.8) for q in (-0.85, 0.0, 0.85)]
    if kind == 4:
        m += [beam((-0.95 + 0.42 * q, 0.012, -1.3 - 0.1 * q), (0.05 + 0.42 * q, 0.012, 1.25), 0.27, 0.035, "Oak").tint(1.3, 1.15, 0.92) for q in range(2)]
        m += [v.rope([(x, 0.03, z - 0.16), (x + 0.02, 0.045, z + 0.16), (x, -0.3, z + 0.14), (x, -0.3, z - 0.14)], 0.022, True).tint(*HEMP) for x, z in ((-0.75, -1.0), (0.15, 1.0), (-0.3, 0.0))]
    return b.wooden(m, 11400 + kind)


def loop(points, r):
    """모서리를 둥글린 고리 줄."""
    for _ in range(3):
        p = np.array(points, float)
        points = np.stack([p * 0.8 + np.roll(p, -1, 0) * 0.2, p * 0.2 + np.roll(p, -1, 0) * 0.8], 1).reshape(-1, 3)
    return v.rope(points, r, True).tint(*HEMP)


def broken(kind):
    """부러졌던 단(길이 3). 헌 널의 부러진 끝 위에 새 널을 평평하게 이었고 이은 데를 줄로 동였다."""
    m = frame(3.0, 1.25)
    for n, x in enumerate(np.arange(-1.36, 1.4, 0.30)):  # 허공 쪽으로 부러져 나간 헌 널
        m.append(beam((x, -0.13, -1.85), (x, -0.13, g.dice.uniform(-0.4, 1.0)), 0.28, 0.08, "Dark").tint(0.6))
    for z in np.arange(-1.68, 1.75, 0.335):  # 길을 따라 누인 새 널
        m.append(beam((-1.56, -0.05, z), (1.56, -0.05, z), 0.32, 0.09, "Oak").tint(*(g.dice.uniform(0.92, 1.1) * np.array((1.35, 1.18, 0.92)))))
    for x in (-1.1, 1.1):
        m.append(loop([(x, 0.03, -1.98), (x + 0.03, 0.035, 0), (x, 0.03, 1.98), (x, -0.55, 1.85), (x, -0.55, -1.85)], 0.028))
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
        m += [block(0.48, 0.42, 0.10, "Iron").move(x, 0, 0.9), stone(0.9, 0.5, 0.5, 60, 0.04, 0.12, 6).move(x, 0.45, 0.0), stone(0.8, 0.5, 0.6, 60, 0.04, 0.12, 6).move(x, -2.70, 0.12)]
        m += [beam((x - s * 0.0, 0.23, z), (x + s * 1.3, 0.21, z + 0.1), 0.26, 0.07, "Dark").tint(0.7) for z in (1.6, 2.1, 2.9)]  # 헌 널 몇 장
    return b.wooden(m, 11500 + kind)


def shed():
    """반짝이 껴입었다 벗어 받침나무 위에 가지런히 놓은 돌들. 어깨부터 손등까지 큰 것에서 작은 것으로 다섯이고, 마감돌과 같은 흰 돌이라 벽의 돌과 갈린다."""
    m, x = [], -2.5
    for n, (w, h, d) in enumerate(((1.25, 1.02, 0.78), (1.02, 0.86, 0.72), (0.82, 0.66, 0.66), (0.62, 0.52, 0.56), (0.44, 0.36, 0.44))):
        t = stone(w, h, d, 260, 0.12, 0.22, 12).spin(g.dice.uniform(-5, 5)).move(x + w / 2, h / 2 + 0.12, 0.02)
        m.append(t)
        x += w + 0.16
    m = g.aged(g.skinned(join(m), "Hewn"), 11881, moss=0.1, far=0.6, rays=12, dark=0.35, streak=0.25).tint(1.40, 1.27, 1.06)
    wood = b.wooden([beam((-2.65, 0.06, z), (2.35, 0.06, z), 0.16, 0.12, "Oak", detail=1) for z in (-0.2, 0.22)], 11882)
    return join([m, wood])


def cage():
    """사람 둘이 타는 짐칸. 나무 바닥과 네 기둥, 허리 높이의 널이고 +z가 트였다. 줄은 (0, 2.7, 0)의 고리에 맨다."""
    m = [beam((-0.95, -0.05, z), (0.95, -0.05, z), 0.28, 0.09, "Oak").tint(g.dice.uniform(0.6, 1)) for z in np.arange(-0.8, 0.9, 0.29)]
    m += [beam((x, -0.16, z), (x, 2.3, z), 0.13, 0.13, "Oak", (0, 0, 1), 1) for x in (-0.95, 0.95) for z in (-0.9, 0.9)]
    m += [beam((-1.02, y, -0.9), (1.02, y, -0.9), 0.20, 0.05, "Oak", (0, 0, 1)) for y in (0.25, 0.6, 0.95)] + [beam((s * 0.95, y, -0.9), (s * 0.95, y, 0.9), 0.20, 0.05, "Oak", (1, 0, 0)) for y in (0.25, 0.6, 0.95) for s in (-1, 1)]
    m += [beam((-1.05, 2.3, z), (1.05, 2.3, z), 0.14, 0.14, "Oak", detail=1) for z in (-0.9, 0.9)] + [beam((0, 2.42, -1.0), (0, 2.42, 1.0), 0.18, 0.16, "Oak", detail=1)]
    m += [v.hoop(0.11, 0.04).move(0, 2.62, 0)] + [block(0.18, 0.18, 0.18, "Iron").move(x, 2.3, z) for x in (-0.95, 0.95) for z in (-0.9, 0.9)]
    return b.wooden(m, 11900)


MODELS = {
    **{f"SumWall{n}": (lambda n=n: wall(n)) for n in range(8)}, "SumLedge": ledge, "SumBay": bay,
    **{f"SumWay{n}": (lambda n=n: way(n)) for n in range(5)}, **{f"SumBroken{n}": (lambda n=n: broken(n)) for n in range(3)}, **{f"SumStub{n}": (lambda n=n: stub(n)) for n in range(3)},
    "SumShed": shed, "SumCage": cage,
}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
