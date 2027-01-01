"""옛 성의 방2 "갈라진 고리"에만 있는 것: 두 길 끝의 도개교와 감개와 발판, 가라앉는 길의 벽감과 돌걸상, 솟는 길에 남은 옛 회랑의 안벽, 비 치는 다리의 지붕과 널벽, 다리가 닿는 별채.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/kee_ring.py -- game/assets/scans/kee_ring.glb [이름,이름]

- 연장은 `keep.py`의 것이고 그림은 `keep.glb`의 것을 함께 쓴다. 새 이름은 `Rin`로 시작한다.
- 도개교와 발판은 x가 건너편을 보고 돌쩌귀가 원점이다. 다리의 것은 `glass::facing`으로 세우므로 z가 가는 쪽이고 x가 왼손이다.
- 벽감과 안벽은 x가 바깥(아성의 벽 쪽)을 보고, 원점이 길의 높이다. `turn(각)`으로 돌린다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import keep  # noqa: E402
from keep import BARE, LIME, ashlar, b, backing, beam, block, ease, finish, g, join, quads, skinned, smooth, stone, straight, tears, v, weathered, well  # noqa: E402

LONG, HALF = 7.28, 2.9  # 도개교의 길이와 반폭. `sim::keep::ring`의 `span`과 `HALF`다


def chained(a, c, r=0.045, step=0.17):
    """두 점을 잇는 굵은 쇠사슬. 고리가 번갈아 선다."""
    a, c = np.asarray(a, float), np.asarray(c, float)
    n = max(2, round(np.linalg.norm(c - a) / step))
    way = v.basis(c - a)
    return [v.hoop(r * 1.7, r * 0.55).scale(1, 1.55, 1).spin(90 * (k % 2)).turn(way, a + (c - a) * (k + 0.5) / n) for k in range(n)]


def nails(xs, zs, y):
    return [block(0.055, 0.028, 0.055, "Iron").spin(45).move(x, y, z) for x in xs for z in zs]


def leaf():
    """도개교의 널판. 가로널을 긴 들보 넷에 박고 쇠띠를 둘렀고 두 옆에 난간이 있다. 윗면이 0이다."""
    m, x = [], 0.10
    for k in range(40):
        w = g.dice.uniform(0.24, 0.36)
        if x + w > LONG - 0.05:
            break
        m.append(beam((x + w / 2, -0.055 + g.dice.uniform(-0.012, 0.004), -HALF + g.dice.uniform(0, 0.05)), (x + w / 2, -0.055 + g.dice.uniform(-0.012, 0.004), HALF - g.dice.uniform(0, 0.05)), w - 0.012, 0.11, "Dark" if g.dice.random() < 0.3 else "Oak", (0, 1, 0), 1).tint(g.dice.uniform(0.66, 0.98)))
        x += w
    m += [beam((-0.05, -0.25, z), (LONG - 0.06, -0.25, z), 0.30, 0.28, "Oak", detail=2) for z in (-2.45, -0.85, 0.85, 2.45)]
    m += [beam((c, -0.44, -HALF + 0.1), (c, -0.44, HALF - 0.1), 0.26, 0.16, "Oak", detail=1) for c in (1.9, 5.2)]
    for z in (-2.45, -0.85, 0.85, 2.45):  # 윗면을 가로질러 들보까지 죈 쇠띠
        m += [block(LONG - 0.5, 0.022, 0.13, "Iron").move(LONG / 2, 0.008, z)] + nails(np.arange(0.5, LONG - 0.3, 0.62), (z,), 0.026)
        m.append(b.turned([(-0.17, 0.0), (-0.17, 0.10), (0.17, 0.10), (0.17, 0.0)], "Iron", 12).spin(90, "x").move(0.0, -0.13, z))
    for s in (-1, 1):  # 두 옆의 턱과 사슬을 거는 고리
        m.append(beam((0.25, 0.09, s * (HALF - 0.10)), (LONG - 0.1, 0.09, s * (HALF - 0.10)), 0.19, 0.20, "Oak", detail=2))
        m += [v.hoop(0.13, 0.034).move(4.4, 0.28, s * (HALF - 0.10)), block(0.34, 0.05, 0.22, "Iron").move(4.4, 0.20, s * (HALF - 0.10))]
        m += [beam((x, 0.1, s * (HALF - 0.10)), (x + g.dice.uniform(-0.03, 0.03), 0.98, s * (HALF - 0.10)), 0.12, 0.12, "Oak", (1, 0, 0), 1) for x in (0.55, 2.1, 3.65, 5.2, 6.75)]
        m += [beam((0.45, y, s * (HALF - 0.10)), (6.85, y + g.dice.uniform(-0.02, 0.02), s * (HALF - 0.10)), 0.10, 0.09, "Oak", detail=2) for y in (0.56, 1.0)]
    m.append(block(0.10, 0.34, 2 * HALF - 0.1, "Iron").move(LONG - 0.03, -0.16, 0))
    return finish(m, 7210, 0.5, 12, moss=0.10, soot=0.35)


def tread():
    """도개교 앞의 발판. 틀 속에 널을 끼웠고 밟으면 내려앉는다. 널의 윗면이 0이고 x -3에서 0까지다."""
    m = []
    for k, z in enumerate(np.linspace(-HALF + 0.35, HALF - 0.35, 14)):
        m.append(beam((-2.78 + g.dice.uniform(0, 0.03), -0.05, z), (-0.22 - g.dice.uniform(0, 0.03), -0.05 + g.dice.uniform(-0.01, 0.0), z), 0.39, 0.10, "Dark" if k % 5 == 2 else "Oak", (0, 1, 0), 1).tint(g.dice.uniform(0.8, 1.15)))
    for x in (-2.45, -0.55):
        m += [block(0.16, 0.022, 2 * HALF - 0.5, "Iron").move(x, 0.006, 0)] + nails((x,), np.linspace(-HALF + 0.35, HALF - 0.35, 14), 0.022)
    return finish(m, 7230, 0.45, 10, moss=0.0, soot=0.3)


def frame():
    """발판이 드나드는 쇠 두른 틀. 바닥에 박혀 움직이지 않는다."""
    m = []
    for s in (-1, 1):
        m += [beam((-3.0, -0.10, s * (HALF - 0.07)), (-0.04, -0.10, s * (HALF - 0.07)), 0.20, 0.34, "Oak", detail=1), block(2.9, 0.025, 0.09, "Iron").move(-1.5, 0.075, s * (HALF - 0.03))]
    m += [beam((x, -0.10, -HALF), (x, -0.10, HALF), 0.18, 0.32, "Oak", detail=2) for x in (-2.93, -0.10)]
    m.append(skinned(block(2.8, 0.04, 2 * HALF - 0.2), "Rubble").tint(0.05).move(-1.5, -0.22, 0))
    return finish(m, 7240, 0.5, 10, moss=0.1, soot=0.3)


def post(wall, side):
    """도개교의 사슬을 거는 기둥. 돌쩌귀 곁에 서고 꼭대기(y 4.3)의 길 쪽에 도르래가 있다. `wall`이면 감개와 걸쇠가 붙었고 아성의 벽에서 버팀목이 온다. 기둥의 가운데가 원점이고 z의 `side` 쪽이 길 밖이다."""
    m = [beam((0, -1.4, 0), (0, 4.75, 0), 0.40, 0.42, "Oak", (1, 0, 0), 2)]
    m += [beam((-1.75, -0.7, 0.02), (-0.06, 2.9, 0.02), 0.22, 0.24, "Oak", (0, 0, 1), 2)]  # 뒤에서 당기는 버팀목
    m += [beam((-2.1, -0.60, 0), (0.25, -0.60, 0), 0.30, 0.30, "Oak", detail=1)]
    m += [block(0.47, 0.10, 0.49, "Iron").move(0, y, 0) for y in (0.25, 2.95, 3.95, 4.72)]
    m += [block(0.40, 0.44, 0.045, "Iron").move(0, 4.30, z) for z in (-0.235, -0.425)]  # 도르래의 두 볼
    m.append(g.lathe([(-0.07, 0.0), (-0.07, 0.26), (-0.025, 0.20), (0.025, 0.20), (0.07, 0.26), (0.07, 0.0)], "Brass", 24).move(0, 4.30, -0.33))
    m.append(g.rod((0, 4.30, -0.50), (0, 4.30, 0.26), 0.035))
    if wall:
        m += [beam((0, y, 0.15), (0.0, y - dy, 4.9), 0.24, 0.26, "Oak", (0, 1, 0), 2) for y, dy in ((4.1, -0.25), (0.9, 0.0))]
        m += [beam((-0.86, -0.7, z), (-0.86, 1.25, z), 0.17, 0.13, "Oak", (1, 0, 0), 1) for z in (-0.64, 0.16)]
        m += [beam((-0.95, 0.30, z), (0.0, 0.30, z), 0.10, 0.22, "Oak", detail=1) for z in (-0.64, 0.16)]
        m += [beam((-0.95, 1.10, 0.16), (-0.10, 1.10, 0.16), 0.12, 0.16, "Oak", detail=1), g.rod((-0.48, 1.06, -0.06), (-0.48, 1.06, 0.20), 0.03)]
        # 발판의 옆구리에서 걸쇠로 오르는 쇠막대
        m += [g.rod((-0.42, -0.02, -0.92), (-0.42, 1.04, 0.0), 0.022), block(0.12, 0.05, 0.34, "Iron").move(-0.42, -0.02, -0.98)]
    return finish(m, 7250 + wall, 0.5, 12, moss=0.15, soot=0.35).scale(1, 1, side)


def drum():
    """사슬을 감은 감개. z가 축이고 한쪽에 톱니바퀴가 있다. 다리가 눕는 동안 돈다."""
    m = [g.lathe([(-0.24, 0.0), (-0.24, 0.17), (0.26, 0.17), (0.26, 0.0)], "Oak", 16), g.rod((0, 0, -0.45), (0, 0, 0.5), 0.05)]
    m += [v.hoop(0.205, 0.045).move(0, 0, z) for z in np.arange(-0.18, 0.21, 0.085)]
    m.append(g.lathe([(-0.30, 0.0), (-0.30, 0.34), (-0.24, 0.34), (-0.24, 0.0)], "Iron", 24))
    m += [block(0.10, 0.055, 0.06, "Iron").spin(28, "z").move(0.36, 0, -0.27).spin(30 * k, "z") for k in range(12)]
    m += [beam((0, 0, 0.44), (0.55 * math.cos(q), 0.55 * math.sin(q), 0.44), 0.055, 0.055, "Oak", (0, 0, 1)) for q in (0.4, 2.5, 4.6)]
    return finish(m, 7260, 0.3, 10, moss=0.0, soot=0.4)


def pawl():
    """감개의 톱니를 문 걸쇠. 원점이 못이고 -x로 뻗는다."""
    m = [block(0.40, 0.075, 0.055, "Iron").move(-0.19, 0, 0), block(0.085, 0.16, 0.06, "Iron").spin(-20, "z").move(-0.37, -0.06, 0), b.turned([(-0.05, 0.0), (-0.05, 0.065), (0.05, 0.065), (0.05, 0.0)], "Iron", 12).spin(90, "x")]
    return b.oiled(v.refine(join(m), 0.2), 7265, 0.5)


def chain():
    """길이 1의 쇠사슬. 게임이 y로 이어 놓는다."""
    return b.oiled(join(chained((0, 0, 0), (0, 1, 0), 0.044, 0.167)), 7268, 0.5)


# --- 길 ---------------------------------------------------------------------------

def outward(m):
    """z를 보는 것을 갱 쪽(-x)으로 돌린다."""
    return m.spin(-90)


def palm(x, y, z):
    """석회 묻은 손으로 벽을 짚은 자국. z를 본다."""
    out = []
    finger = lambda a, r0, r1, w: [(math.sin(a + s * w / r) * r, math.cos(a + s * w / r) * r) for s, r in ((-1, r0), (1, r0), (0.7, r1), (-0.7, r1))]
    for a, r0, r1, w in ((-1.15, 0.045, 0.105, 0.012), (-0.35, 0.055, 0.135, 0.010), (-0.05, 0.058, 0.150, 0.010), (0.24, 0.055, 0.140, 0.010), (0.55, 0.050, 0.115, 0.009)):
        out.append([(p, q, 0) for p, q in finger(a, r0, r1, w)])
    out.append([(-0.045, -0.050, 0), (0.045, -0.050, 0), (0.052, 0.045, 0), (-0.050, 0.040, 0)])
    m = join([quads(p, [(0, 1, 2, 3)], "Plaster", np.zeros((4, 2))) for p in out])
    flip = m.n[:, 0, 2] < 0
    m.p[flip], m.n[flip] = m.p[flip][:, ::-1], -m.n[flip][:, ::-1]
    m.m = np.full(len(m.p), BARE)
    return m.scale(1.35, 1.35, 1).tint(*(0.62 * np.array(LIME))).move(x, y, z)


def niche():
    """가라앉는 길의 가운데에 선 큰 버팀벽. 갱 쪽으로 난 벽감에 걸상이 놓였다. 원점이 길의 높이이고 벽감의 앞낯이 x 0이다. 밑으로 8, 위로 비스듬한 갓돌까지 5.7, 뒤로 2.5다."""
    wide, half, spring = 5.4, 1.35, 1.75
    path = straight(wide, 0.0)
    mid = wide / 2
    hole = lambda y: half + 0.30 if y < spring else math.sqrt(max((half + 0.30) ** 2 - (y - spring) ** 2, 0))
    top = lambda s: 4.12
    m = ashlar(path, -8.0, 5.3, 7270, 0.10, [(mid, hole, -0.1, spring + half + 0.35)], (0.55, 0.9), (0.9, 1.9), top)
    m[0] = backing(path, -8.0, 4.05, [(mid, lambda y: half if y < spring else math.sqrt(max(half ** 2 - (y - spring) ** 2, 0)), -0.1, spring + half)], (np.arange(mid - 2.0, mid + 2.01, 0.16), np.arange(-0.2, spring + half + 0.5, 0.16))).tint(2.1)
    m += tears(path, -7.5, 3.9, 15, lambda s, y: abs(s - mid) > 1.9 or not -0.6 < y < 3.7)
    m.append(g.framed(well.flat_path(6), 6, 0, half, spring, 90).move(0, 0, 0.04))
    # 벽감의 속: 뒷벽과 두 옆, 둥근 천장
    inner = (np.array([(-half - 0.1, 0.1), (-half - 0.1, -1.55), (half + 0.1, -1.55), (half + 0.1, 0.1)]), np.array([(1.0, 0.0), (0.7, 0.7), (-0.7, 0.7), (-1.0, 0.0)]))
    m += ashlar(inner, -0.1, spring, 7274, 0.0, (), (0.38, 0.6), (0.5, 1.1))
    back = straight(2 * half + 0.3, -1.55)
    m += ashlar(back, spring - 0.05, spring + half + 0.1, 7275, 0.0, (), (0.4, 0.6), (0.5, 1.0))
    for k in range(9):
        q = math.pi * (k + 0.5) / 9
        m.append(stone(0.50, 0.24, 1.66, 50, 0.03, 0.10, 5).spin(math.degrees(q) - 90, "z").move((half + 0.12) * math.cos(q), spring + (half + 0.12) * math.sin(q), -0.78))
    # 두 옆과, 비스듬히 얹은 갓돌
    for s in (-1, 1):
        side = (np.array([(s * wide / 2, 0.0), (s * wide / 2, -2.5)][::s]), np.array([(float(s), 0.0)] * 2))
        # 비스듬한 갓돌의 밑까지 쌓는다
        m += ashlar(side, -8.0, 6.0, 7276 + s, 0.14, (), (0.45, 0.6), (0.5, 0.9), lambda q, s=s: 4.05 + 0.62 * (q if s > 0 else 2.5 - q))[1:] + [backing(side, -8.0, 4.0)]
    for k, (z, y) in enumerate(((-0.35, 4.25), (-1.15, 4.75), (-1.95, 5.25))):
        for c, e in zip((cut := g.split(wide + 0.3, 1.0, 1.8) - wide / 2 - 0.15), cut[1:]):
            m.append(stone(e - c - 0.02, 0.34, 1.10, 60, 0.04, 0.13, 6).spin(32, "x").move((c + e) / 2, y, z))
    m += [stone(wide + 0.2 - 0.3 * k, 0.5, 0.8, 90, 0.05, 0.16, 8).move(0, -7.9 + 0.45 * k, 0.15 - 0.2 * k) for k in range(2)]
    m = weathered(m, 7279, -8)
    m = join([m, palm(-half - 0.56, 1.16, 0.16), palm(-half - 0.50, 0.92, 0.15).spin(0)])
    return outward(b.sooty(m, 7280, 0.0, 0.2))


def pier():
    """솟는 길이 비켜 도는 버팀벽. 벽감이 없고 셋으로 물러나며 선다. 원점이 길의 높이이고 앞낯이 x 0이다."""
    m = []
    for k, (wide, z, low, high) in enumerate(((4.6, 0.0, -9.0, 1.7), (4.0, -0.55, 1.5, 5.0), (3.3, -1.15, 4.8, 8.6))):
        path = np.array([(-wide / 2, -2.5), (-wide / 2, z), (wide / 2, z), (wide / 2, -2.5)]), np.array([(-1.0, 0.0), (-0.7, 0.7), (0.7, 0.7), (1.0, 0.0)])
        m += ashlar(path, low, high, 7360 + k, 0.10, (), (0.5, 0.85), (0.8, 1.7)) + tears(path, low + 0.3, high - 0.3, 7 - 2 * k)
        for c, e in zip((cut := g.split(wide + 0.25, 0.9, 1.6) - wide / 2 - 0.125), cut[1:]):
            m.append(stone(e - c - 0.02, 0.30, 0.95, 60, 0.04, 0.13, 6).spin(36, "x").move((c + e) / 2, high + 0.02, z - 0.28))
    return outward(b.sooty(weathered(m, 7369, -9), 7370, 0.0, 0.2))


def seat():
    """한 사람이 오래 앉아 움푹 닳은 돌걸상. 밑의 가운데가 원점이고 -x를 본다. 폭 1.6, 높이 0.48, 깊이 0.62다."""
    top = v.refine(stone(1.62, 0.17, 0.62, 400, 0.03, 0.10, 8, "Hewn"), 0.10)
    x, y, z = np.moveaxis(top.p, 2, 0)
    dip = np.exp(-((x + 0.26) / 0.30) ** 2 - ((z - 0.06) / 0.24) ** 2)  # 왼쪽 자리만 닳았다. 오른쪽은 비어 있었다
    top.p[..., 1] = y - 0.075 * dip * (y > 0)
    top = smooth(top, 40)
    g.blend(top, 0.8 * np.exp(-((top.p[..., 0] + 0.26) / 0.34) ** 2 - ((top.p[..., 2] - 0.06) / 0.28) ** 2) * (top.p[..., 1] > -0.06), (1.35, 1.32, 1.24))
    m = [top.move(0, 0.395, 0)] + [stone(0.30, 0.32, 0.50, 90, 0.04, 0.14, 7, "Hewn").move(s * 0.56, 0.155, -0.02) for s in (-1, 1)]
    return outward(finish(m, 7285, 0.3, 14, moss=0.1, soot=0.15).tint(1.0, 0.88, 0.70))


def pane():
    """솟는 길의 갱 쪽에 홀로 남은 옛 회랑의 안벽. 창 하나가 뚫렸고 두 끝은 무너져 내렸다. 두께 0.6, 반폭 2.9, 높이 4.4다."""
    half, spring, wide = 1.5, 1.9, 5.8
    hole = lambda y: half + 0.30 if y < spring else math.sqrt(max((half + 0.30) ** 2 - (y - spring) ** 2, 0))
    plain = lambda y: half if y < spring else math.sqrt(max(half ** 2 - (y - spring) ** 2, 0))
    top = lambda s: 4.45 - 2.5 * ease(1.5, 2.9, abs(s - wide / 2)) + 0.25 * math.sin(s * 2.3)
    fine = (np.arange(0.9, 4.91, 0.16), np.arange(-0.2, 3.7, 0.16))
    m = []
    for k, turn in enumerate((0, 180)):
        path = straight(wide, 0.28)
        face = ashlar(path, -0.5, 4.6, 7290 + k, 0.06, [(wide / 2, hole, -0.1, spring + half + 0.34)], (0.42, 0.72), (0.6, 1.3), top)
        face[0] = backing(path, -0.5, 1.9, [(wide / 2, plain, -0.1, 9)], fine).tint(2.1)
        face += [backing(path, 1.9, 4.0, [(wide / 2, plain, 1.9, spring + half), (0.3, lambda y: 1.0, 1.7, 9), (wide - 0.3, lambda y: 1.0, 1.7, 9)], (fine[0], np.arange(1.9, 4.0, 0.16))).tint(2.1)]
        face.append(g.framed(well.flat_path(6), 6, 0, half, spring, 70).move(0, 0, 0.20))
        m.append(join(face).spin(turn))
    for s in (-1, 1):  # 무너진 끝의 속돌과 발치에 쌓인 돌
        y = -0.4
        while y < 1.9:
            tall = g.dice.uniform(0.34, 0.6)
            m.append(stone(g.dice.uniform(0.5, 0.8), tall - 0.01, 0.58, 50, 0.05, 0.16, 7).move(s * (wide / 2 - 0.22 - 0.16 * max(y, 0)), y + tall / 2, 0))
            y += tall
        m += [stone(q * 1.3, q * 0.7, q, 30, 0.05, 0.16, 5).spin(g.dice.uniform(0, 360)).move(s * (wide / 2 + g.dice.uniform(-0.3, 0.3)), 0.10, 0.45 + g.dice.uniform(-0.15, 0.15)) for q in g.dice.uniform(0.18, 0.36, 4)]
    m += [stone(1.1, 0.34, 0.75, 60, 0.05, 0.14, 6).move(x, -0.62, 0) for x in np.linspace(-2.4, 2.4, 5)]
    return outward(b.sooty(weathered(m, 7299, -1), 7300, 0.0, 0.2))


# --- 비 치는 다리 --------------------------------------------------------------------

EAVE, RIDGE, OVER = 3.05, 4.55, 2.95  # 도리와 용마루의 높이, 처마의 반폭


def frame_():
    """다리의 틀 하나. 두 기둥과 지붕보, 활처럼 굽은 버팀목, 왕대공. 원점이 널길의 높이다."""
    m = []
    for s in (-1, 1):
        x = s * 2.02
        m.append(beam((x, -0.75, 0), (x + g.dice.uniform(-0.03, 0.03), EAVE, 0), 0.27, 0.27, "Oak", (0, 0, 1), 2))
        m.append(beam((x + s * 0.95, -1.35, 0), (x + s * 0.06, 0.75, 0), 0.16, 0.18, "Dark", (0, 0, 1), 1))  # 밖에서 기둥을 받친다
        m += [beam((s * (1.92 - 0.10 * k * k - 0.22 * k), 1.95 + 0.40 * k, 0), (s * (1.92 - 0.10 * (k + 1) ** 2 - 0.22 * (k + 1)), 1.95 + 0.40 * (k + 1), 0), 0.17, 0.20, "Oak", (0, 0, 1), 1) for k in range(2)]
        m.append(beam((s * OVER, EAVE - 0.28, 0), (0, RIDGE - 0.16, 0), 0.20, 0.22, "Oak", (0, 1, 0), 2))
        m += [block(0.07, 0.07, 0.34, "Iron").spin(45, "z").move(s * 2.02, y, 0) for y in (0.2, EAVE - 0.25)]
    m.append(beam((-2.85, EAVE - 0.02, 0), (2.85, EAVE - 0.02, 0), 0.25, 0.28, "Oak", detail=2))
    m.append(beam((-2.95, -0.62, 0), (2.95, -0.62, 0), 0.30, 0.32, "Oak", detail=2))
    m.append(beam((0, EAVE, 0), (0, RIDGE - 0.2, 0), 0.20, 0.20, "Oak", (0, 0, 1), 1))
    m += [beam((0, EAVE + 0.25, 0), (s * 1.15, EAVE + 0.88, 0), 0.13, 0.14, "Oak", (0, 0, 1), 1) for s in (-1, 1)]
    return finish(m, 7310, 0.6, 12, moss=0.1, soot=0.35)


def roof():
    """틀과 틀 사이의 지붕 한 칸(z로 3.0). 두 비탈의 너와와 밑의 널과 도리. 굽은 데에서는 겹쳐 놓는다."""
    m = []
    long = math.hypot(OVER + 0.25, (RIDGE - EAVE) * (OVER + 0.25) / OVER)
    tilt = math.degrees(math.atan2(RIDGE - EAVE, OVER))
    for turn in (90, -90):
        half = [v.slope("Slate", 3.3, long, (), 0.62)]
        half += [block(3.2, 0.03, 0.30, "Dark").tint(g.dice.uniform(0.5, 0.9)).move(0, -0.13 + g.dice.uniform(-0.006, 0.006), d) for d in np.arange(0.16, long - 0.05, 0.31)]
        half += [block(0.10, 0.12, long, "Oak").move(x, -0.20, long / 2) for x in (-1.1, 0, 1.1)]
        half += [beam((-1.66, -0.30, d), (1.66, -0.30, d), 0.16, 0.16, "Oak", detail=1) for d in (long * 0.45, long * 0.86)]
        half += [v.stray("Slate").spin(g.dice.uniform(-40, 40)).move(g.dice.uniform(-1.3, 1.3), 0.05, g.dice.uniform(0.3, long - 0.3)) for _ in range(5)]
        m.append(join(half).spin(tilt, "x").move(0, RIDGE, 0).spin(turn))
    m += [block(0.34, 0.09, 0.52, "Slate").spin(g.dice.normal(0, 3)).move(0, RIDGE + 0.06, z) for z in np.arange(-1.4, 1.5, 0.48) if g.dice.random() > 0.1]
    return finish(m, 7320, 1.0, 10, moss=0.5, soot=0.25)


def side(kind):
    """다리의 옆 한 칸(z로 3.0). 0은 허리 높이의 널벽과 창턱, 1은 처마까지 막은 널벽에 몇 장이 빠졌다. 원점이 널길의 높이이고 x 0이 벽의 가운데다."""
    m = []
    high = 1.02 if kind == 0 else EAVE - 0.1
    z = -1.5
    while z < 1.45:
        w = min(g.dice.uniform(0.20, 0.32), 1.5 - z)
        lost = kind == 1 and g.dice.random() < 0.16
        top = high - (g.dice.uniform(0.5, 1.7) if lost else g.dice.uniform(0, 0.05))
        m.append(beam((g.dice.normal(0, 0.01), -0.55, z + w / 2), (g.dice.normal(0, 0.012), top, z + w / 2 + g.dice.normal(0, 0.012)), w - 0.014, 0.045, "Dark" if g.dice.random() < 0.3 else "Oak", (1, 0, 0), 0).tint(g.dice.uniform(0.62, 1.0)))
        z += w
    m += [beam((-0.07 if kind else 0.0, y, -1.56), (-0.07 if kind else 0.0, y, 1.56), 0.12 if y < high - 0.1 else 0.20, 0.13, "Oak", detail=1) for y in ((0.10, 1.02) if kind == 0 else (0.10, 1.25, EAVE - 0.35))]
    if kind:
        m.append(beam((-0.10, 0.15, -1.35), (-0.10, 1.2, 1.35), 0.12, 0.08, "Oak", (1, 0, 0), 1))
    return finish(m, 7330 + kind, 0.6, 10, moss=0.2, soot=0.3)


def house():
    """비 치는 다리가 닿는 별채의 남쪽 낯과 두 옆과 지붕. 원점이 문지방이고 앞낯이 z 0이다. 폭 13, 깊이 9.5이고 밑으로 16을 내려간다."""
    wide, deep, half, spring = 13.0, 9.5, 2.45, 1.95
    hole = lambda y: half + 0.42 if y < spring else math.sqrt(max((half + 0.42) ** 2 - (y - spring) ** 2, 0))
    m = []
    path = straight(wide, 0.0)
    m += ashlar(path, -16.0, 9.0, 7350, 0.16, [(wide / 2, hole, -0.2, spring + half + 0.46)], (0.6, 1.0), (1.0, 2.2))
    m[0] = backing(path, -16.0, 9.0, [(wide / 2, lambda y: half + 0.1, -0.2, spring + half)]).tint(2.0)
    m += tears(path, -14.0, 8.6, 16, lambda s, y: abs(s - wide / 2) > 3.6 or y > 6.4 or y < -1.0)
    for s in (-1, 1):
        flank = (np.array([(s * wide / 2, 0.0), (s * wide / 2, -deep / 2), (s * wide / 2, -deep)][::s]), np.array([(float(s), 0.0)] * 3))
        m += ashlar(flank, -16.0, 9.0, 7352 + s, 0.20, (), (0.6, 1.0), (1.0, 2.2)) + tears(flank, -14.0, 8.6, 8)
        for z in (-2.6, -6.8):  # 널로 막은 좁은 창
            m.append(join([well.dark(0.55, 3.2, 6.0, 0.06), *[block(1.3, 0.24, 0.05, "Oak").spin(g.dice.normal(0, 5), "z").move(0, y, 0.06).tint(g.dice.uniform(0.6, 0.9)) for y in (3.9, 4.6, 5.2)]]).spin(90 * s).move(s * (wide / 2 + 0.12), 0, z))
        # 모퉁이의 버팀벽
        y = -16.0
        while y < 5.0:
            tall = g.dice.uniform(0.7, 1.1)
            m.append(stone(1.25, tall - 0.015, 1.25, 40, 0.05, 0.16, 6).move(s * (wide / 2 + 0.1), y + tall / 2, 0.05))
            y += tall
        m.append(stone(1.3, 0.5, 1.3, 60, 0.05, 0.16, 6).spin(28, "x").move(s * (wide / 2 + 0.1), 5.3, 0.0))
    for x in (-3.9, 3.9):  # 앞낯의 두 창. 하나는 널로 막았다
        m.append(g.framed(well.flat_path(8), 8 + x, 5.9, 0.55, 1.5, 44).move(0, 0, 0.05))
        m.append(well.dark(0.55, 5.9, 8.0, 0.05).move(x, 0, 0.10))
    m += [block(1.4, 0.24, 0.05, "Oak").spin(g.dice.normal(0, 6), "z").move(3.9, y, 0.20).tint(0.8) for y in (6.3, 6.9, 7.5)]
    m = [weathered(m, 7358, -16)]
    run, rise, top = deep / 2 + 0.5, 4.6, []
    long, tilt = math.hypot(run, rise), math.degrees(math.atan2(rise, run))
    for turn in (0, 180):  # 너와가 미끄러진 데로 밑의 널이 보인다
        half_ = [v.slope("Slate", wide + 1.0, long, [(-3.2, 2.8, 0.7), (4.1, 4.6, 0.5)] if turn == 0 else [], 0.8)]
        half_ += [block(wide + 0.9, 0.04, 0.34, "Dark").tint(g.dice.uniform(0.5, 0.9)).move(0, -0.14, d) for d in np.arange(0.2, long - 0.05, 0.35)]
        half_ += [beam((x, -0.16, 0), (x, -0.16, long + 0.05), 0.10, 0.28, "Oak", detail=1) for x in (-wide / 2 - 0.45, wide / 2 + 0.45)]
        half_ += [v.stray("Slate").spin(g.dice.uniform(-40, 40)).move(g.dice.uniform(-6, 6), 0.05, g.dice.uniform(0.5, long - 0.3)) for _ in range(9)]
        top.append(join(half_).spin(tilt, "x").move(0, 8.9 + rise, 0).spin(turn))
    top += [block(0.56, 0.10, 0.40, "Slate").spin(g.dice.normal(0, 3)).move(x, 8.97 + rise, 0) for x in np.arange(-6.8, 6.9, 0.5) if g.dice.random() > 0.1]
    top = join(top).move(0, 0, -deep / 2)
    ends = [quads([(s * wide / 2, 8.9, 0.0), (s * wide / 2, 8.9, -deep), (s * wide / 2, 13.3, -deep / 2)][::-s], [(0, 1, 2)], "Plaster", [(0, 0), (3, 0), (1.5, -1.6)]).tint(0.55, 0.47, 0.36) for s in (-1, 1)]
    m += [finish([top, *ends, *[beam((-wide / 2 - 0.3, 8.95, z), (wide / 2 + 0.3, 8.95, z), 0.30, 0.34, "Oak", detail=2) for z in (0.0, -deep)]], 7359, 2.0, 8, moss=0.4, soot=0.2)]
    return join(m)


def lights():
    """이긴 세 층에만 켜진 불. 성의 자리는 `well.py`의 것과 같다: 남탑 밑의 지붕, 북탑의 종루, 본당의 홀."""
    out = []
    for turn in (0, 90, -90):
        out += [well.dark(0.50, 8.1, 10.4, 1).move(s * 0.82, 0, 2.02).spin(turn).move(-2.6, 0, 7.6) for s in (-1, 1)]
        out += [well.dark(0.50, 0.5, 3.6, 1).move(s * 0.82, 0, 2.20).spin(turn).move(2.6, 0, 7.6) for s in (-1, 1)]
    for z in (4.7, 2.9, -2.5, -4.3, -6.1):
        out += [well.dark(0.58, 5.4, 8.6, 1).spin(90 * s).move(s * 2.16, 0, z) for s in (-1, 1)]
    m = join(out)
    m.m[:] = BARE
    return m.move(0, -13, 0)


MODELS = {
    "RinLeaf": leaf, "RinTread": tread, "RinFrame": frame, "RinPost0": lambda: post(0, 1), "RinPost1": lambda: post(0, -1), "RinWinch0": lambda: post(1, 1), "RinWinch1": lambda: post(1, -1), "RinDrum": drum, "RinPawl": pawl, "RinChain": chain,
    "RinNiche": niche, "RinPier": pier, "RinSeat": seat, "RinPane": pane,
    "RinBent": frame_, "RinRoof": roof, "RinSide0": lambda: side(0), "RinSide1": lambda: side(1),
    "RinHouse": house, "RinLights": lights,
}

if __name__ == "__main__":
    keep.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
