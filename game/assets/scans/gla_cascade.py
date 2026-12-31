"""유리홀의 방3 "계단 폭포"에만 있는 것. 물을 나르는 홈통과 물문, 물속의 돌다리, 널문과 물통, 문의 집, 물가의 둑.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/gla_cascade.py -- game/assets/scans/gla_cascade.glb [이름,이름]

- 연장은 `glass.py`의 것이고 그림은 `glass.glb`의 것을 함께 쓴다. 새 이름은 `Cas`로 시작한다.
- 물탑에 붙는 것은 각 0에 놓고 x가 밖인 채로 지어 게임이 `turn(각)`으로 돌린다. 치수는 `sim/src/glass/cascade.rs`의 것이다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import glass  # noqa: E402
from glass import BARE, at, b, beam, block, finish, framed, g, join, loft, ring, skinned, stone, v, well  # noqa: E402

LONG = (8.7, 22.0)  # 홈통의 두 끝
DEEP = 15.2  # 홈통의 밑에서 못 바닥까지
v.tuft = lambda *_, **__: v.Mesh(*np.zeros((3, 0, 3, 3))[:2], np.zeros((0, 3, 2)), 0)  # 이 층의 그림에는 풀이 없다


def trough():
    """참나무 널로 짠 넓은 홈통. 밑면의 높이가 0이다. 옆 널이 이가 빠져 물이 넘친다."""
    x0, x1 = LONG
    m = [beam((x0, 0.05, z), (x1, 0.05, z), 0.43, 0.10, "Dark" if k % 3 == 0 else "Oak", detail=1).tint(g.dice.uniform(0.55, 0.85)) for k, z in enumerate(np.linspace(-1.4, 1.4, 8))]
    for s in (-1, 1):
        for y, h in ((0.26, 0.34), (0.60, 0.32)):
            cut = [x0, *sorted(g.dice.uniform(x0 + 2, x1 - 2, 2)), x1]
            m += [beam((c0 + 0.02, y, s * 1.62), (c1 - 0.02, y - g.dice.uniform(0, 0.05), s * 1.62), 0.10, h, "Oak", detail=1).tint(g.dice.uniform(0.6, 0.95)) for c0, c1 in zip(cut, cut[1:])]
        m += [beam((x, -0.25, s * 1.76), (x, 0.94, s * 1.72), 0.16, 0.13, "Oak", (0, 0, 1), 1) for x in np.arange(x0 + 0.6, x1, 2.05)]
        m += [block(0.09, 1.0, 0.02, "Iron").move(x + 1.0, 0.42, s * 1.685) for x in np.arange(x0 + 0.6, x1 - 1, 4.1)]
    m += [beam((x, -0.16, -1.95), (x, -0.16, 1.95), 0.20, 0.22, "Oak", (0, 1, 0), 1) for x in np.arange(x0 + 0.6, x1, 2.05)]
    m += [beam((x0, -0.42, z), (x1, -0.42, z), 0.26, 0.32, "Oak", detail=2) for z in (-1.1, 1.1)]
    m.append(beam((x1 - 0.06, 0.42, -1.62), (x1 - 0.06, 0.42, 1.62), 0.10, 0.74, "Dark", detail=1))
    # 물탑의 까치발
    m += [beam((9.0, -2.6, z), (11.3, -0.56, z), 0.26, 0.28, "Oak", (0, 1, 0), 1) for z in (-1.1, 1.1)]
    m += [stone(0.8, 0.5, 0.7, 40).move(9.1, -2.75, z) for z in (-1.1, 1.1)]
    return finish(m, 5400, 0.7, moss=0.45)


def pier():
    """홈통의 바깥 끝을 받친 나무 다리와 돌 밑동. 윗면이 홈통 밑 들보의 밑이고 원점은 홈통의 밑이다."""
    m, foot = [], -DEEP + 3.4
    legs = lambda s, y: np.array((21.0 + 0.5 * (-0.6 - y) / DEEP, y, s * (1.25 + 0.9 * (-0.6 - y) / DEEP)))
    for s in (-1, 1):
        m.append(beam(legs(s, foot - 0.2), legs(s, -0.55), 0.36, 0.36, "Oak", (1, 0, 0), 2))
    for y0, y1 in ((-0.9, -3.8), (-4.2, -7.6), (-8.0, foot + 0.4)):
        m += [beam(legs(-1, y0), legs(1, y1), 0.16, 0.2, "Dark", (1, 0, 0), 1), beam(legs(1, y0) + (0.16, 0, 0), legs(-1, y1) + (0.16, 0, 0), 0.16, 0.2, "Oak", (1, 0, 0), 1)]
        m.append(beam(legs(-1, y1) * (1, 1, 1.12), legs(1, y1) * (1, 1, 1.12), 0.22, 0.26, "Oak", (1, 0, 0), 1))
    m.append(beam((20.9, -0.70, -2.0), (20.9, -0.70, 2.0), 0.36, 0.34, "Oak", detail=2))
    y = -DEEP
    while y < foot:
        h = g.dice.uniform(0.5, 0.65)
        r = 1.5 - 0.05 * (y + DEEP)
        for k, z in enumerate((-1.7, -0.55, 0.6, 1.72)):
            m += [stone(1.05 + 0.1 * (k % 2), h - 0.02, 1.13, 40).move(21.4 + s * r * 0.36, y + h / 2, z) for s in (-1, 1)]
        y += h
    return finish(m, 5410, 0.8, moss=0.5)


def mouth():
    """물탑의 물 나오는 홍예. 밑면이 홈통의 바닥이다. 속은 어둡다."""
    p, w = g.arc(9.06, -14, 14)
    m = [framed((p[::-1], -w[::-1]), g.run((p, w))[-1] / 2, 0.05, 1.35, 1.0, 50)]
    m += [skinned(v.refine(block(0.12, 2.5, 2.9), 0.7), "Rubble").tint(0.06).move(9.02, 1.2, 0)]
    # 물문이 오르내리는 두 기둥과 그 위의 도르래 들보
    m += [beam((9.75, -0.1, s * 1.66), (9.75, 3.55, s * 1.66), 0.22, 0.24, "Oak", (1, 0, 0), 1) for s in (-1, 1)]
    m.append(beam((9.75, 3.55, -2.0), (9.75, 3.55, 2.0), 0.30, 0.30, "Oak", detail=2))
    m += [beam((9.0, 3.0, s * 1.66), (9.75, 3.45, s * 1.66), 0.14, 0.16, "Dark", (0, 1, 0), 0) for s in (-1, 1)]
    m += [ring(-0.05, 0.05, 0.10, 0.20).spin(90).move(9.95, 3.36, z) for z in (-0.6, 0.6)]
    return finish(m, 5420, 0.6, moss=0.4)


def sluice():
    """물문의 널. 밑이 원점이고 x를 본다."""
    m = [beam((0, 0.0, z), (0, 1.55 - g.dice.uniform(0, 0.05), z), 0.40, 0.11, "Dark" if k % 2 else "Oak", (1, 0, 0), 1).tint(g.dice.uniform(0.6, 0.9)) for k, z in enumerate(np.linspace(-1.22, 1.22, 7))]
    m += [beam((0.09, y, -1.42), (0.09, y, 1.42), 0.12, 0.18, "Oak", (1, 0, 0), 1) for y in (0.32, 1.22)]
    m += [block(0.03, 1.5, 0.10, "Iron").move(0.16, 0.78, z) for z in (-0.6, 0.6)]
    m += [ring(-0.02, 0.02, 0.06, 0.10).move(z, 1.62, 0).spin(90) for z in (-0.6, 0.6)]
    return finish(m, 5430, 0.5, moss=0.3)


def stub():
    """허물어진 돌다리의 다릿발. 윗면의 가운데가 원점이고 x가 길을 따른다. 양옆에 부러진 홍예의 밑동이 남았다."""
    m, y = [], -0.24
    m.append(stone(1.74, 0.26, 1.02, 90, 0.03, 0.10, 7).move(0, -0.13, 0.54))
    m.append(stone(1.70, 0.25, 1.06, 90, 0.03, 0.10, 7).move(0.03, -0.14, -0.53))
    while y > -7.4:
        h = g.dice.uniform(0.42, 0.62)
        w = 0.82 + 0.035 * -y
        odd = 0.35 * (g.dice.random() - 0.5)
        for x in (-1, 1):
            for z0, z1 in ((-1.05, odd), (odd, 1.05)):
                k = 1 + 0.02 * -y
                m.append(stone(w - 0.012, h - 0.015, (z1 - z0) * k - 0.012, 44, 0.025, 0.09, 5).tint(g.dice.uniform(0.75, 1)).move(x * w / 2, y - h / 2, (z0 + z1) / 2 * k))
        y -= h
    for s in (-1, 1):  # 홍예의 남은 첫 돌
        for k in range(2):
            m += [stone(0.62, 0.42, 0.9, 40).spin(s * (28 + 16 * k), "z").move(s * (1.02 + 0.30 * k), -1.35 + 0.42 * k, z) for z in (-0.5, 0.5)][: 2 - k]
    return finish(m, 5440, 0.35, moss=0.9)


def tub():
    """널문을 드는 물통. 가운데가 원점이다. 테를 두른 헌 나무통이다."""
    m = []
    for k in range(14):
        q = 2 * math.pi * k / 14
        r0, r1 = 0.40, 0.50
        m.append(beam((r0 * math.cos(q), -0.45, r0 * math.sin(q)), (r1 * math.cos(q), 0.45 - g.dice.uniform(0, 0.03), r1 * math.sin(q)), 0.225, 0.05, "Oak" if k % 3 else "Dark", (math.cos(q), 0, math.sin(q)), 0).tint(g.dice.uniform(0.65, 1)))
    m += [ring(-0.03, 0.03, r, r + 0.025, sides=24).spin(-90, "x").move(0, y, 0) for y, r in ((-0.30, 0.435), (0.0, 0.468), (0.30, 0.50))]
    m.append(g.lathe([(-0.02, 0), (-0.02, 0.41), (0.02, 0.41), (0.02, 0)], "Dark", 16).spin(-90, "x").move(0, -0.40, 0))
    m += [g.rod((s * 0.50, 0.36, 0), (0, 1.02, 0), 0.016) for s in (-1, 1)] + [v.hoop(0.06, 0.022).move(0, 1.04, 0)]
    return finish(m, 5450, 0.3, moss=0.15)


def shutter():
    """빛을 막은 널문. 밑이 원점이고 폭 1.4, 높이 1.6이다."""
    m = [beam((x, 0.0, 0), (x, 1.6 - g.dice.uniform(0, 0.03), 0), 0.225, 0.07, "Dark" if k % 3 == 1 else "Oak", (0, 0, 1), 1).tint(g.dice.uniform(0.7, 1)) for k, x in enumerate(np.linspace(-0.585, 0.585, 6))]
    m += [block(1.36, 0.08, 0.02, "Iron").move(0, y, s * 0.05) for y in (0.25, 1.3) for s in (-1, 1)]
    m += [beam((-0.6, 0.32, 0.055), (0.6, 1.22, 0.055), 0.12, 0.05, "Oak", (0, 0, 1), 0), v.hoop(0.06, 0.022).move(0, 1.66, 0)]
    return finish(m, 5460, 0.4, soot=0.3)


def frame():
    """널문이 오르내리는 틀. 밑의 가운데가 원점이고, 물통은 x쪽으로 뻗은 팔에 달린다."""
    m = [beam((s * 0.80, -0.35, 0), (s * 0.80, 3.35, 0), 0.17, 0.20, "Oak", (0, 0, 1), 1) for s in (-1, 1)]
    m += [beam((-1.0, 3.25, 0), (1.75, 3.25, 0), 0.20, 0.22, "Oak", (0, 1, 0), 1), beam((0.84, 2.45, 0), (1.50, 3.16, 0), 0.12, 0.13, "Dark", (0, 0, 1), 0)]
    m += [beam((s * 0.80, 0.9, 0), (s * 0.80, 0.02, z * 0.55), 0.11, 0.12, "Dark", (1, 0, 0), 0) for s in (-1, 1) for z in (-1, 1)]
    m += [ring(-0.04, 0.04, 0.05, 0.13).move(x, 3.05, 0) for x in (0.0, 1.35)]
    m += [block(0.03, 0.24, 0.05, "Iron").move(x, 3.10, z) for x in (0.0, 1.35) for z in (-0.07, 0.07)]
    return finish(m, 5470, 0.4)


def plinth():
    """거울이 선 낮은 돌림판. 삼발이의 발이 박힌 쇠 테를 둘렀다. 윗면이 0.1이다."""
    m = [beam((x, 0.04, -math.sqrt(0.49 - x * x)), (x, 0.04, math.sqrt(0.49 - x * x)), 0.185, 0.12, "Oak" if k % 2 else "Dark", detail=0).tint(g.dice.uniform(0.7, 1)) for k, x in enumerate(np.linspace(-0.55, 0.55, 7))]
    m += [ring(-0.02, 0.11, 0.66, 0.72, sides=32).spin(-90, "x")]
    m += [block(0.14, 0.06, 0.14, "Iron").move(0.42 * math.cos(q), 0.12, 0.42 * math.sin(q)) for q in np.radians((90, 210, 330))]
    return finish(m, 5480, 0.3)


def crown(broken):
    """물탑 꼭대기의 난간벽 45도. 원점이 바닥의 높이다. `broken`이면 이가 빠졌다."""
    p, w = g.arc(9.05, -22.6, 22.6)
    total = g.run((p, w))[-1]
    high = (lambda s: 0.45 + 0.5 * abs(math.sin(s * 1.3))) if broken else (lambda s: 1.0)
    v.STONE, v.COURSE = 0.8, 0.4
    m = [g.core((p, w), -0.6, lambda s: high(s) - 0.1, 5490, 0.7, 60, slope=broken)]
    m.append(loft.clad((p, w), -0.6, lambda s: high(s), None, (), (0.30, 0.45), (0.5, 1.2), (0.0, 0.06)))
    if not broken:
        q = (np.arange(7) + 0.5) / 7 * total
        for s in q:
            a = math.degrees(s / 9.05) - 22.6
            m.append(b.hung(stone(total / 7 - 0.03, 0.20, 0.95, 50), a, high(s) + 0.08, 8.72))
    # 탑을 조인 쇠띠
    for y in (-0.35, -1.6):
        a = np.linspace(-22.6, 22.6, 9)
        m += [beam(at(9.20, a0, y), at(9.20, a1, y), 0.05, 0.16, "Iron", (0, 1, 0), 0) for a0, a1 in zip(a, a[1:])]
    return finish(m, 5490 + broken, 0.6, moss=0.6)


def house():
    """나가는 문을 품은 집. 길의 높이가 0이고 길이 z를 따라 지난다. +z가 들어오는 쪽이다. 회칠한 뼈대 집에 돌기와를 얹었다."""
    half, long, eave, ridge = 3.0, 3.1, 5.6, 9.6
    m, tilt = [], (ridge - eave - v.EAVE) / half
    lime = lambda w, h, x, y, z, k: skinned(v.refine(block(w, h, 0.22), 0.5), "Plaster", 2.6).tint(k).move(x, y, z)
    under = lambda x: ridge - 0.25 - abs(x) * tilt
    for z, front in ((long, True), (-long, False)):
        s = 1 if front else -1
        wall = [lime(2 * half, 5.0, 0, 7.4, 0, 0.80)] if front else [lime(2 * half, 10.2, 0, 4.7, 0, 0.55)]
        m += [part.move(0, 0, z - s * 0.12) for part in [v.under(join(wall), 2 * half, eave, ridge).turn(np.eye(3))]]
        post = lambda x0, y0, x1, y1, w: beam((x0, y0, z + s * 0.03), (x1, y1, z + s * 0.03), w, 0.24, "Oak", (0, 0, 1), 1)
        m += [post(x, -0.6, x, under(x) - 0.05, 0.30) for x in (-2.82, 2.82)]
        if front:
            m += [post(x, -0.4, x, 5.0, 0.24) for x in (-2.42, 2.42)]
            m += [post(-2.9, 5.12, 2.9, 5.12, 0.36), post(-1.95, 6.9, 1.95, 6.9, 0.22), post(0, 7.0, 0, 9.2, 0.2)]
            m += [post(c * 2.6, 5.3, c * 1.1, 6.8, 0.17) for c in (-1, 1)] + [post(c * 0.95, 5.3, c * 0.95, 6.9, 0.17) for c in (-1, 1)]
            m += [post(-0.95, 5.55, 0.95, 5.55, 0.12)]
        else:
            for y in (1.35, 5.55):
                m += [post(-1.1, y, 1.1, y, 0.13), post(-1.1, y + 1.3, 1.1, y + 1.3, 0.16)] + [post(c * 0.93, y, c * 0.93, y + 1.3, 0.14) for c in (-1, 1)]
            m += [post(-2.9, 3.9, 2.9, 3.9, 0.26)] + [post(c * 2.7, 0.0, c * 1.3, 3.8, 0.17) for c in (-1, 1)]
    for s in (-1, 1):
        side = [skinned(v.refine(block(0.22, 5.9, 2 * long), 0.5), "Plaster", 2.6).tint(0.72).move(s * (half - 0.02), 2.75, 0)]
        m += side + [beam((s * (half + 0.10), y, -long), (s * (half + 0.10), y, long), 0.20, 0.26, "Oak", (0, 1, 0), 1) for y in (-0.2, 2.9, eave - 0.1)]
        m += [beam((s * (half + 0.11), -0.4, z), (s * (half + 0.11), eave, z), 0.24, 0.2, "Oak", (1, 0, 0), 1) for z in (-1.0, 1.0)]
        m += [beam((s * (half + 0.10), 3.0, z), (s * (half + 0.10), eave - 0.2, z + c * 1.4), 0.15, 0.16, "Dark", (1, 0, 0), 0) for z, c in ((-2.7, 1), (2.7, -1))]
        # 집을 받친 까치발. 밑의 돌기둥은 게임이 세운다
        m += [beam((s * 2.0, -2.6, z), (s * (half + 0.1), -0.3, z), 0.24, 0.26, "Oak", (0, 0, 1), 1) for z in (-2.2, 0, 2.2)]
    m += [beam((-half - 0.1, -0.42, z), (half + 0.1, -0.42, z), 0.30, 0.34, "Oak", detail=1) for z in (-2.9, -1.0, 1.0, 2.9)]
    m.append(v.gable("Slate", 2 * long, 2 * half, eave, ridge, holes=(((-1.2, 2.2, 0.5),), ())).spin(90))
    return finish(m, 5500, 0.9, 10, moss=0.25)


def panes():
    """문의 집 앞 낯의 창. 불빛이 비치는 헌 유리이고, 빛깔은 정점에 있다. 창턱의 가운데가 원점이다."""
    outline = np.array([(-0.82, 0.0), (0.82, 0.0), (0.82, 1.15), (-0.82, 1.15)])
    pieces = [p for p in (glass.trimmed(p, outline) for p in glass.quarries(outline, 0.27, 0.38)) if len(p) > 2 and abs(np.cross(p, np.roll(p, -1, 0)).sum()) > 0.004]
    amber = np.array((1.0, 0.62, 0.26))
    return glass.glazed(pieces, 3, 1.15, lambda k: amber * g.dice.uniform(0.55, 1.0))


def rim():
    """못을 두른 둑 30도. 물낯이 0이다. 안쪽은 헌 돌이고 밖은 이끼 덮인 흙비탈로 5 내려간다."""
    m = []
    n = 13
    for k in range(n):
        a = -15 + 30 * (k + 0.5) / n
        wide = math.radians(30 / n) * 29.2
        m.append(b.hung(stone(wide - 0.03, 0.42, g.dice.uniform(0.9, 1.25), 60, 0.04, 0.12, 6), a + g.dice.uniform(-0.1, 0.1), 0.22 + g.dice.uniform(-0.10, 0.06), 29.3))
        m.append(b.hung(stone(wide - 0.02, 0.6, 0.7, 40), a + 0.8, -0.30, 29.1))
    a, r = np.meshgrid(np.linspace(-15.3, 15.3, 25), np.linspace(29.5, 41.0, 13), indexing="ij")
    p = at(1, a, 0) * r[..., None]
    p[..., 1] = 0.25 - 5.6 * v.ease(29.8, 40.5, r) + 0.28 * np.sin(a * 0.9 + r) * v.ease(29.8, 32, r) * np.sin(np.pi * (a + 15.3) / 30.6)
    pts, nr, na = p.reshape(-1, 3), r.shape[1], r.shape[0]
    faces = [(i * nr + j, i * nr + j + 1, (i + 1) * nr + j + 1, (i + 1) * nr + j) for i in range(na - 1) for j in range(nr - 1)]
    bank = v.quads(pts, faces, "Mossy", np.stack([a.ravel() / 57.3 * 33, r.ravel()], 1) / 2.4)
    if bank.n[:, 0, 1].mean() < 0:
        bank = bank.turn(np.diag((1, 1, -1)))
    m.append(v.smooth(bank, 60).tint(0.62, 0.70, 0.55))
    return finish(m, 5510, 1.2, 8, moss=0.7)


def hood():
    """물을 가른 언 물막. 밑의 가운데가 원점이고 x로 길을 따른다. 게임이 비치게 그린다. 겉은 흘러내리다 언 골이고 밑단은 고드름이다."""
    na, nx = 84, 13
    q, x = np.meshgrid(np.linspace(0, math.pi, na), np.linspace(-1, 1, nx), indexing="ij")
    flute = 1 + 0.045 * np.abs(np.sin(q * 15 + 1.5 * np.sin(x * 3))) + 0.02 * np.sin(q * 31 + x * 5)
    flare = 1 + 0.12 * np.abs(x) ** 3
    y = 4.25 * np.sin(q) ** 0.8 * flute * flare
    z = -1.95 * np.cos(q) * flute * flare
    drop = 0.8 * np.abs(np.sin(q * 26 + x * 3)) * v.ease(0.45, 0.0, np.sin(q))
    p = np.stack([x * (2.4 + 0.10 * np.sin(q * 9) + 0.05 * np.sin(q * 23)), y - drop, z], -1)
    faces = [(i * nx + j, i * nx + j + 1, (i + 1) * nx + j + 1, (i + 1) * nx + j) for i in range(na - 1) for j in range(nx - 1)]
    # 두 테에 맺힌 고드름
    rows = [g.lathe([(0, 0.075), (g.dice.uniform(0.25, 0.85), 0.0)], "Oak", 5).spin(90, "x").move(*(p[k, e] + (0, 0.05, 0))) for e in (0, nx - 1) for k in range(4, na - 4, 2)]
    m = join([v.smooth(v.quads(p.reshape(-1, 3), faces, "Oak"), 70), *rows])
    m.m[:] = BARE
    tone = 0.62 + 0.38 * (0.5 + 0.5 * np.sin(m.p[..., 1] * 2 + m.p[..., 2] * 7))[..., None]
    m.c = np.clip(np.array((0.55, 0.80, 0.95)) * tone, 0, 1)
    m.u[:] = 0
    back = v.Mesh(m.p[:, ::-1] - m.n[:, ::-1] * 0.04, -m.n[:, ::-1], m.u, m.m, m.c[:, ::-1])
    return join([m, back])


MODELS = {
    "CasTrough": trough, "CasPier": pier, "CasMouth": mouth, "CasSluice": sluice, "CasStub": stub, "CasTub": tub, "CasShutter": shutter, "CasFrame": frame,
    "CasPlinth": plinth, "CasCrown0": lambda: crown(False), "CasCrown1": lambda: crown(True), "CasHouse": house, "CasPanes": panes, "CasRim": rim, "CasHood": hood,
}

if __name__ == "__main__":
    glass.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
