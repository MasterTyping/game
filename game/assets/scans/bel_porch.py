"""종탑의 첫 방 "벙어리 종의 현관"에만 있는 것. 무너진 둑길의 두 토막과, 접히는 계단과 그것을 감는 축, 두 문의 창살, 종의 받침이다.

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
from belfry import at, beam, block, g, hung, join, oiled, planks, quads, skinned, stone, strut, turned, wooden  # noqa: E402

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
    for k in range(5):  # 옆에 붙은 다섯 단. 벽을 따라 +z로 내려간다
        top = 1.8 - 0.4 * k
        n = math.ceil(top / 0.65)
        cut = 18.2 + g.split(3.2, 0.8, 1.4)
        m += [stone(x1 - x0 - 0.012, top / n - 0.010, 0.74, 90, 0.04, 0.12, 8, "Mossy" if g.dice.random() < 0.2 else "Hewn").move((x0 + x1) / 2, top / n * (c + 0.5), 1.9 + 0.72 * (k + 0.5)) for c in range(n) for x0, x1 in zip(cut, cut[1:])]
    # 돌은 뒤가 비었다. 턱보다 넓은 단의 뒤를 막는다
    m.append(skinned(v.refine(v.block(3.1, 1.74, 0.3), 0.7), "Rubble").move(19.8, 0.87, 2.06))
    m.append(b.hung(skinned(v.refine(v.block(3.7, 1.9, 2.3), 0.7), "Rubble").tint(0.4).move(0, 0.95, 0), 0, 0, 20.2))
    return b.finish(m, 2180)


# --- 접히는 계단 -------------------------------------------------------------------

DEEP, WIDE = 0.40, 2.0
CHORD = 2 * b.LANE * math.sin(math.radians(b.FLIGHT / 2))
LONG = math.sqrt(CHORD ** 2 + (b.STOREY - 0.05) ** 2 - DEEP ** 2)  # `porch::STAND`


def iron(w, h, d):
    return block(w, h, d, "Iron")


def fold():
    """접히는 계단. 원점이 경첩이고 x로 오르며, 디디는 면이 0.4 위다. 밑이 바닥에 닿게 눕는다."""
    m, count = [], 32
    pitch = (LONG - 0.06) / count
    for k in range(count):  # 디딤널. 몇은 새것으로 갈았다
        x = 0.05 + pitch * (k + 0.5)
        m.append(beam((x, DEEP - 0.045, -WIDE + 0.10), (x, DEEP - 0.045, WIDE - 0.10), pitch - 0.035, 0.085, "Dark" if g.dice.random() < 0.35 else "Oak", detail=1).tint(g.dice.uniform(0.60, 1.0)))
        m.append(beam((x + pitch * 0.28, DEEP + 0.014, -WIDE + 0.16), (x + pitch * 0.28, DEEP + 0.014, WIDE - 0.16), 0.07, 0.035, "Dark", detail=0))  # 눕거나 서거나 발이 걸리는 가로 살
    for z in (-WIDE + 0.06, WIDE - 0.06):
        for a, c in zip((q := np.linspace(-0.12, LONG, 5)), q[1:]):
            m.append(beam((a - 0.04, 0.25, z), (c + 0.02, 0.25, z), 0.14, 0.44, "Oak", detail=2))
    for z in (-0.75, 0.75):
        for a, c in zip((q := np.linspace(0.1, LONG - 0.1, 4)), q[1:]):
            m.append(beam((a, 0.18, z), (c, 0.18, z), 0.18, 0.24, "Oak", detail=1))
    m += [beam((x, 0.09, -WIDE), (x, 0.09, WIDE), 0.20, 0.17, "Oak", detail=1) for x in np.linspace(1.2, LONG - 0.5, 6)]
    metal = [iron(0.09, 0.50, 0.18).move(x, 0.25, s * (WIDE - 0.06)) for s in (-1, 1) for x in np.linspace(0.5, LONG - 0.25, 7)]
    metal += [iron(0.07, 0.05, 2 * WIDE - 0.1).move(LONG - 0.03, DEEP + 0.005, 0)]
    # 경첩의 귀와, 사슬을 문 고리쇠
    metal += [g.lathe([(-0.22, 0), (-0.22, 0.11), (0.22, 0.11), (0.22, 0)], "Iron", 16).move(0, 0.06, z) for z in (-1.4, 0, 1.4)]
    metal += [iron(0.75, 0.06, 0.16).move(0.36, 0.14, z) for z in (-1.4, 0, 1.4)]
    metal += [iron(0.34, 0.16, 0.07).move(LONG - 1.15, 0.44, s * (WIDE + 0.03)) for s in (-1, 1)] + [v.hoop(0.10, 0.045).move(LONG - 1.15, 0.58, s * (WIDE + 0.03)) for s in (-1, 1)]
    return join([wooden(m, 2200), oiled(v.refine(join(metal), 0.5), 2201)])


def sole():
    """계단 발치에 괸 디딤판. 원점은 경첩 밑의 바닥이고, x -1.9에서 -0.1까지 0.45를 오른다. 돌 받침이 경첩의 대를 문다."""
    m, count = [], 5
    slope = math.atan2(0.45, 1.8)
    for k in range(count):
        t = (k + 0.5) / count
        p = beam((0, 0, -WIDE - 0.05), (0, 0, WIDE + 0.05), 1.86 / count - 0.012, 0.09, "Dark" if k % 2 else "Oak", detail=1).tint(g.dice.uniform(0.65, 0.95))
        m.append(p.spin(math.degrees(slope), "z").move(-1.9 + 1.8 * t, 0.45 * t - 0.045, 0))
    for z in (-WIDE + 0.1, 0, WIDE - 0.1):  # 널을 인 쐐기
        m.append(beam((-1.5, -0.05, z), (-0.16, 0.25, z), 0.20, 0.24, "Oak", detail=1))
    wood = wooden(m, 2210)
    rock = [stone(0.62, 0.34, 0.72, 90, 0.04, 0.14, 8, "Mossy" if s < 0 else "Hewn").move(0.02, 0.10, s * (WIDE + 0.42)) for s in (-1, 1)]
    metal = [iron(0.40, 0.10, 0.46).move(0.02, 0.30, s * (WIDE + 0.40)) for s in (-1, 1)] + [g.lathe([(-WIDE - 0.55, 0), (-WIDE - 0.55, 0.06), (WIDE + 0.55, 0.06), (WIDE + 0.55, 0)], "Iron", 12).move(0, 0.06, 0)]
    return join([wood, b.finish(rock, 2211), oiled(v.refine(join(metal), 0.4), 2212)])


def head(side):
    """계단의 코가 닿는 층계참. 회랑의 널 위에 코와 나란한 널을 덧댔다. 원점은 탑의 축이고 계단의 끝이 0도다."""
    q = math.radians(b.FLIGHT / 2)
    way = np.array((math.sin(q), 0, -side * math.cos(q)))
    across = np.array((math.cos(q), 0, side * math.sin(q)))
    nose = at(b.LANE, 0, 0.0)
    m = []
    for k in range(5):
        p = nose + way * (0.10 + 0.30 * (k + 0.5)) + (0, -0.030, 0)
        half = WIDE + 0.42 - g.dice.uniform(0, 0.12)
        m.append(beam(p - across * half, p + across * half, 0.288, 0.09, "Dark" if k % 2 else "Oak", detail=1).tint(g.dice.uniform(0.62, 1.0)))
    p = nose + way * 0.24
    m.append(beam(p - across * (WIDE + 0.4) - (0, 0.24, 0), p + across * (WIDE + 0.4) - (0, 0.24, 0), 0.26, 0.32, "Oak", detail=2))
    m += strut(side * 3.0, b.LANE - b.HALF - 0.5, -0.62, 2.8, 0.34) + strut(side * 8.5, b.LANE - b.HALF - 0.2, -0.60, 2.7, 0.30)
    metal = [beam(p - across * 1.9 + way * -0.13 + (0, 0.012, 0), p + across * 1.9 + way * -0.13 + (0, 0.012, 0), 0.05, 0.04, "Iron")]
    return join([wooden(m, 2220 + side), oiled(join(metal), 2224)])


# --- 축과 사슬 ---------------------------------------------------------------------

def lay(profile, slot, sides=24):
    """x를 도는 토막. `profile`은 (x, 반지름)이다."""
    return g.lathe(profile, slot, sides).spin(90)


def spool(x, r, half, flange):
    """사슬을 감는 북. 두 테가 사슬을 붙든다."""
    m = [lay([(x - half, 0), (x - half, r), (x + half, r), (x + half, 0)], "Oak")]
    for s in (-1, 1):
        e = x + s * half
        m.append(lay([(e - 0.05, 0), (e - 0.05, flange), (e + 0.05, flange), (e + 0.05, 0)], "Iron"))
    return m


def wraps(x, r, half):
    return [lay([(z + 0.03 * math.sin(t), r + 0.02 + 0.03 * math.cos(t)) for t in np.linspace(0, 2 * math.pi, 6)], "Iron", 18) for z in np.arange(x - half + 0.09, x + half - 0.05, 0.075)]


def shaft():
    """천장의 축. 원점이 가운데이고 x로 누웠다. 가운데의 두 북에 두 계단의 사슬이 반대로 감겼고, 동쪽 끝의 톱니를 두 손잡이의 사슬이 돌린다."""
    m = [lay([(-1.75, 0), (-1.75, 0.15), (18.9, 0.15), (18.9, 0)], "Oak", 14)]
    for x in np.arange(2.6, 18, 1.55):
        m.append(lay([(x - 0.06, 0.12), (x - 0.06, 0.185), (x + 0.06, 0.185), (x + 0.06, 0.12)], "Iron", 14))
    for x in (-0.95, 0.95):
        m += spool(x, 0.28, 0.30, 0.42) + wraps(x, 0.28, 0.30)
    wheel = join(b.cog()).spin(90).scale(1.6, 0.50, 0.50).move(18.3, 0, 0)
    return oiled(v.refine(join(m + [wheel]), 0.8), 2230, 0.5)


def sheave():
    """종의 사슬이 넘는 바퀴. 축에 헐겁게 끼였고 멈춤쇠의 이가 둘레에 났다."""
    m = spool(0, 0.34, 0.16, 0.46)
    for k in range(16):  # 멈춤쇠를 무는 이
        m.append(iron(0.09, 0.09, 0.10).move(0.21, 0.48, 0).spin(360 / 16 * k, "x"))
    return oiled(v.refine(join(m), 0.4), 2240, 0.5)


def gantry():
    """축을 매단 두 들보. 벽에서 벽까지 걸렸다. 원점은 탑의 축의 바닥이고 y는 탑의 높이다."""
    y, r, m, metal = 13.08, 21.4, [], []
    for a, c in zip((q := np.linspace(-r, r, 5)), q[1:]):
        m += [beam((a - 0.1, y, 0), (c + 0.1, y, 0), 0.44, 0.50, "Oak", detail=2), beam((0, y - 0.02, a - 0.1), (0, y - 0.02, c + 0.1), 0.42, 0.46, "Oak", detail=2)]
    for x in (-1.55, 1.6, 6.6, 12.4, 17.4):  # 축을 문 걸이쇠
        for z in (-0.24, 0.24):
            m.append(beam((x, 12.05, z), (x, y + 0.1, z), 0.15, 0.13, "Oak", detail=1))
        m.append(beam((x, 12.05, -0.34), (x, 12.05, 0.34), 0.20, 0.16, "Oak", detail=1))
        metal += [iron(0.24, 0.13, 0.66).move(x, y - 0.10, 0), iron(0.20, 0.07, 0.62).move(x, 12.16, 0)]
    for s in (-1, 1):  # 두 계단 위의 도르래와 그 멍에
        z = s * 16.3
        m += [beam((-1.5, 12.74, z), (1.5, 12.74, z), 0.24, 0.24, "Oak", detail=1), beam((s * 0.95, 12.75, z - 0.02), (s * 0.95, 12.75, z + 0.02), 0.2, 0.2, "Oak")]
        x = 0.95 * s
        metal += [lay([(x - 0.09, 0), (x - 0.09, 0.30), (x - 0.05, 0.25), (x + 0.05, 0.25), (x + 0.09, 0.30), (x + 0.09, 0)], "Brass").move(0, 12.35, z)]
        metal += [iron(0.05, 0.62, 0.12).move(x + k, 12.50, z) for k in (-0.14, 0.14)]
    for s in (-1, 1):  # 들보가 박힌 돌과 버팀목
        for ax in (0, 1):
            put = lambda q: q if ax == 0 else q.spin(90)
            m.append(put(beam((s * 20.95, 10.6, 0), (s * 18.6, 12.85, 0), 0.28, 0.30, "Oak", detail=1)))
            metal.append(put(iron(0.5, 0.60, 0.52).move(s * 20.7, y, 0)))
    # 멈춤쇠의 대. 종의 바퀴 곁에 물린다
    metal += [iron(0.06, 0.55, 0.08).move(0.21, 12.86, 0.30).spin(0)]
    # 문의 사슬이 꺾이는 도르래
    metal += [g.lathe([(-0.09, 0), (-0.09, 0.30), (-0.05, 0.25), (0.05, 0.25), (0.09, 0.30), (0.09, 0)], "Brass", 24).move(20.05, 12.36, 0)] + [iron(0.12, 0.62, 0.05).move(20.05, 12.55, z) for z in (-0.14, 0.14)]
    return join([wooden(m, 2250), oiled(v.refine(join(metal), 0.6), 2251)])


def elbow():
    """벽에 박힌 도르래. 원점이 바퀴의 축이고 z를 돈다. 벽은 -z 쪽 0.6 뒤다."""
    m = [g.lathe([(-0.09, 0), (-0.09, 0.30), (-0.05, 0.25), (0.05, 0.25), (0.09, 0.30), (0.09, 0)], "Brass", 24)] + [iron(0.13, 0.13, 0.85).move(0, 0, -0.28), iron(0.46, 0.46, 0.07).move(0, 0, -0.56)]
    return oiled(v.refine(join(m), 0.4), 2260)


# --- 문과 종의 자리 ------------------------------------------------------------------

GATE_R = 21.32


def grille():
    """문의 창살. 홍예 뒤의 홈을 따라 오르내린다. 원점은 탑의 축이고 밑이 y 0이다. 0도에 선다."""
    m = [beam((x, 0.10, 0), (x, 3.72, 0), 0.17, 0.13, "Oak", (0, 0, 1), 1) for x in np.linspace(-1.75, 1.75, 8)]
    m += [beam((-1.95, y, 0.09), (1.95, y, 0.09), 0.10, 0.20, "Dark", detail=1) for y in (0.45, 1.25, 2.05, 2.85, 3.6)]
    metal = [iron(0.12, 0.12, 0.05).spin(45, "z").move(x, y, 0.165) for x in np.linspace(-1.75, 1.75, 8) for y in (0.45, 1.25, 2.05, 2.85)]
    metal += [quads([(x - 0.08, 0.14, -0.06), (x + 0.08, 0.14, -0.06), (x + 0.08, 0.14, 0.08), (x - 0.08, 0.14, 0.08), (x, -0.02, 0)], [(1, 0, 4), (2, 1, 4), (3, 2, 4), (0, 3, 4)], "Iron") for x in np.linspace(-1.75, 1.75, 8)]
    return hung(join([wooden(m, 2270), oiled(v.refine(join(metal), 0.5), 2271)]), 0, 0, GATE_R)


def throat():
    """창살을 든 사슬이 벽 속의 홈으로 드는 목. 원점은 탑의 축이고 문의 바닥이 y 0이다. 0도에 선다."""
    m = [stone(1.5, 0.42, 0.95, 110, 0.05, 0.15, 9).move(0, 4.12, 0.02), stone(0.42, 0.40, 0.62, 60, 0.04, 0.12, 7, "Mossy").move(-0.42, 4.50, 0.05), stone(0.42, 0.40, 0.62, 60, 0.04, 0.12, 7).move(0.42, 4.50, 0.05)]
    metal = [iron(0.52, 0.09, 0.62).move(0, 4.37, 0.10), iron(0.20, 0.10, 0.20).tint(0.1).move(0, 4.40, 0.16)] + [iron(0.09, 0.5, 0.05).move(x, 4.2, 0.51) for x in (-0.5, 0.5)]
    return join([hung(b.finish(m, 2280), 0, 0), hung(oiled(v.refine(join(metal), 0.4), 2281), 0, 0)])


def cradle():
    """종이 앉을 받침. 돌을 여덟모로 두르고 참나무를 얹어 헌 밧줄을 감았다. 윗면이 0.8이다."""
    m = []
    for ring, (r, y, h) in enumerate(((2.55, 0.20, 0.42), (2.35, 0.52, 0.24))):
        n = 11 - ring
        for k in range(n):
            a = 360 / n * (k + 0.5 * ring)
            m.append(hung(stone(2 * math.pi * r / n - 0.02, h, 0.85, 90, 0.05, 0.16, 9, "Mossy" if g.dice.random() < 0.3 else "Hewn"), a, y, r - 0.05))
    m.append(skinned(turned([(0, 2.0), (0.42, 2.0), (0.44, 0)], "Dark", 20), "Rubble").tint(0.35))
    rock = b.finish(m, 2290)
    wood = [beam((-2.5, 0.69, z), (2.5, 0.69, z), 0.34, 0.22, "Oak", detail=2) for z in (-1.5, 1.5)] + [beam((x, 0.66, -2.5), (x, 0.66, 2.5), 0.34, 0.22, "Oak", detail=2) for x in (-1.5, 1.5)]
    cord = turned([(0.72 + 0.09 * math.sin(t), 2.28 + 0.09 * math.cos(t)) for t in np.linspace(0, 2 * math.pi, 7)], "Dark", 36).tint(0.9, 0.82, 0.66)
    return join([rock, wooden(wood + [cord], 2291)])


def leather(w, h, seed, worn):
    """못에 걸린 가죽 앞치마. 위가 좁고 끈이 못에서 내려온다. `worn`은 써서 처진 만큼이다."""
    nx, ny = 11, 15
    x, y = np.meshgrid(np.linspace(-1, 1, nx), np.linspace(0, 1, ny))
    half = w / 2 * np.where(y < 0.34, 0.60 + 0.12 * y, np.minimum(1.0, 0.64 + (y - 0.34) * 2.6)) * (1 - 0.10 * worn * y)
    z = 0.02 + worn * (0.035 * np.sin(x * 5 + seed) * y + 0.025 * np.sin(x * 9 + seed * 2) * y * y) + 0.05 * y * (1 - x * x)
    low = -0.30 - h * y * (1 - worn * 0.03 * np.cos(x * 3 + seed)) + worn * 0.03 * np.sin(x * 7 + seed) * (y > 0.95)
    p = np.stack([x * half, low, z], -1)
    # 앞뒤로 두 겹이라 어느 쪽에서 보아도 비지 않는다
    front, back = p.reshape(-1, 3), p.reshape(-1, 3) - (0, 0, 0.022)
    f = [(j * nx + i, (j + 1) * nx + i, (j + 1) * nx + i + 1, j * nx + i + 1) for j in range(ny - 1) for i in range(nx - 1)]
    m = quads(np.concatenate([front, back]).tolist(), f + [tuple(k + nx * ny for k in reversed(q)) for q in f], "Dark")
    straps = [v.bar(np.array((s * w * 0.27, -0.31, 0.03)), np.array((s * 0.02, 0.02, 0.04)), 0.035, "Dark") for s in (-1, 1)]
    straps += [v.bar(np.array((s * w * 0.47, -0.30 - h * 0.42, 0.04)), np.array((s * w * (0.52 + 0.1 * worn), -0.30 - h * (0.55 + 0.25 * worn), 0.03)), 0.03, "Dark") for s in (-1, 1)]
    m = join([v.smooth(m, 60)] + straps)
    if worn:
        m.tint(0.46, 0.31, 0.21)
        n = g.solid_noise(m.p * (1, 0.5, 1), 2.4, seed) + 0.8 * (m.p[..., 1] < -0.75)
        g.blend(m, b.ease(0.0, 1.0, n) * 0.75, (0.20, 0.16, 0.13))
    else:  # 뻣뻣한 새것. 어깨에 먼지만 앉았다
        m = skinned(m, "Hewn", 2.5).tint(0.86, 0.66, 0.42)
        g.blend(m, b.ease(-0.75, -0.30, m.p[..., 1] + 0.1 * g.solid_noise(m.p, 5.0, seed)) * 0.6, (1.16, 1.30, 1.55))
    m.c = np.clip(m.c, 0, 1)
    return m


def rack():
    """여섯 앞치마의 틀. 넷은 닳아 처졌고 둘은 뻣뻣한 새것에 먼지만 앉았다. 원점은 바닥이고 +x가 앞이다. 폭은 z다."""
    m = [beam((0, 0, z), (0, 2.35, z), 0.15, 0.17, "Oak", (1, 0, 0), 2) for z in (-1.72, 1.72)]
    m += [beam((-0.55, 0.08, z), (0.55, 0.08, z), 0.17, 0.15, "Oak", detail=1) for z in (-1.72, 1.72)] + [beam((s * 0.46, 0.14, z), (0, 0.85, z), 0.09, 0.10, "Dark", detail=1) for s in (-1, 1) for z in (-1.72, 1.72)]
    m += [beam((0, 2.02, -1.85), (0, 2.02, 1.85), 0.07, 0.24, "Oak", detail=2), beam((0, 0.55, -1.72), (0, 0.55, 1.72), 0.08, 0.13, "Oak", detail=1), beam((-0.02, 2.40, -1.95), (-0.02, 2.40, 1.95), 0.42, 0.06, "Dark", detail=1)]
    goods, metal = [], []
    for k in range(6):
        z = -1.42 + 0.568 * k
        metal.append(iron(0.17, 0.035, 0.035).move(0.11, 2.02, z))
        new = k in (2, 5)
        a = leather(0.50, 1.18 if new else g.dice.uniform(1.08, 1.24), 2300 + k, 0.0 if new else g.dice.uniform(0.8, 1.2))
        goods.append(a.spin(90).move(0.13, 2.03, z))
    # 쓰던 이들이 벗어 둔 나막신 네 켤레. 새것 밑에는 없다
    for k in (0, 1, 3, 4):
        z = -1.42 + 0.568 * k
        m += [block(0.27, 0.07, 0.11, "Dark").spin(g.dice.uniform(-14, 14)).move(0.24, 0.06, z + s * 0.08) for s in (-1, 1)]
    return join([wooden(m, 2310, 0.6), oiled(join(metal), 2311)] + goods)


def weight():
    """큰 문의 무게추. 쇠띠로 묶은 돌 바구니다. 원점은 사슬이 걸린 고리이고 밑이 1.35 아래다."""
    m = [stone(0.52, 0.42, 0.46, 70, 0.05, 0.16, 8, "Rubble" if k % 2 else "Hewn").spin(g.dice.uniform(-20, 20)).move(x, y, z) for k, (x, y, z) in enumerate((x, y, z) for y in (-1.10, -0.70) for x in (-0.27, 0.27) for z in (-0.25, 0.25))]
    m.append(stone(0.7, 0.36, 0.6, 80, 0.05, 0.16, 8).move(0.03, -0.38, 0.0))
    metal = [iron(1.18, 0.09, 0.05).move(0, y, z) for y in (-1.28, -0.86, -0.50) for z in (-0.53, 0.53)] + [iron(0.05, 0.09, 1.10).move(x, y, 0) for y in (-1.28, -0.86, -0.50) for x in (-0.58, 0.58)]
    metal += [iron(0.07, 0.84, 0.05).move(x, -0.89, z) for x in (-0.55, 0, 0.55) for z in (-0.55, 0.55)] + [iron(1.18, 0.05, 1.08).move(0, -1.32, 0)]
    metal += [v.bar(np.array((x, -0.48, z)), np.array((0, -0.03, 0)), 0.06, "Iron") for x in (-0.55, 0.55) for z in (-0.52, 0.52)] + [v.hoop(0.12, 0.05)]
    return join([b.finish(m, 2320), oiled(v.refine(join(metal), 0.4), 2321)])


# --- 발치의 가로대와 벽의 옷 -----------------------------------------------------------

def post():
    """가로대를 문 기둥. 원점은 바닥이고 가로대의 축이 0.95 높이다. x가 계단으로 드는 쪽이다."""
    m = [beam((x, 0, 0), (x, 2.35, 0), 0.17, 0.26, "Oak", detail=2) for x in (-0.22, 0.22)]
    m += [beam((-0.34, 2.28, 0), (0.34, 2.28, 0), 0.24, 0.16, "Oak", detail=1), beam((-0.9, 0.08, 0), (0.9, 0.08, 0), 0.24, 0.18, "Dark", detail=1)]
    m += [beam((s * 0.82, 0.14, 0), (s * 0.24, 1.25, 0), 0.13, 0.14, "Dark", detail=1) for s in (-1, 1)]
    metal = [lay([(-0.40, 0), (-0.40, 0.055), (0.40, 0.055), (0.40, 0)], "Iron", 12).move(0, 0.95, 0)] + [iron(0.05, 0.30, 0.30).move(s * 0.32, 0.95, 0) for s in (-1, 1)]
    rock = [stone(0.55, 0.30, 0.62, 80, 0.05, 0.15, 8, "Mossy" if s < 0 else "Hewn").move(s * 0.72, 0.12, 0) for s in (-1, 1)]
    return join([wooden(m, 2330), oiled(v.refine(join(metal), 0.4), 2331), b.finish(rock, 2332)])


def bar():
    """누운 계단의 발치를 막는 살문. 원점이 축이고 +z로 뻗는다. 반대쪽 끝의 돌이 무게를 던다."""
    m = [beam((0, 0, -0.95), (0, 0, 4.85), 0.15, 0.20, "Oak", detail=2), beam((0, -0.66, 0.42), (0, -0.66, 4.75), 0.10, 0.13, "Oak", detail=2)]
    m += [beam((0, 0.02, z), (0, -0.76, z), 0.07, 0.11, "Dark", (0, 0, 1), 1).tint(g.dice.uniform(0.7, 1.0)) for z in np.arange(0.55, 4.8, 0.52)]
    m.append(beam((0.06, -0.60, 0.5), (0.06, -0.06, 4.5), 0.05, 0.10, "Dark", detail=1))
    metal = [iron(0.19, 0.24, 0.08).move(0, 0, z) for z in (-0.42, 0.34, 2.4, 4.6)] + [v.hoop(0.10, 0.045).move(0, 0.18, 4.6)]
    metal += [iron(0.05, 0.34, 0.06).move(x, -0.20, -0.72) for x in (-0.13, 0.13)]
    return join([wooden(m, 2340), oiled(v.refine(join(metal), 0.4), 2341), b.finish([stone(0.52, 0.42, 0.44, 90, 0.05, 0.16, 9).move(0, -0.52, -0.72)], 2342)])


def lime(seed, window):
    """45도짜리 벽에 남은 누런 회. 습기에 들떠 너덜너덜하게 떨어지고 막돌이 드러났다. 원점은 탑의 축이고 층의 바닥이 y 0이다."""
    r, step = b.WALL - 0.13, 0.30
    arc, high = np.radians(np.linspace(-21.2, 21.2, 52)), np.arange(2.30, 6.50, step)
    a, y = np.meshgrid(arc, high)
    p = np.stack([r * np.cos(a), y, -r * np.sin(a)], -1)
    f = 0.10 + g.solid_noise(p, 0.30, seed) + 0.55 * g.solid_noise(p, 0.9, seed + 1) + 0.25 * g.solid_noise(p, 2.4, seed + 2)
    f += 0.45 * np.minimum(1, (y - 2.3) / 0.9) - 0.35 + 0.2 * (y > 5.6)
    if window:
        f = np.minimum(f, 2.2 * (np.hypot(r * np.sin(a) / 1.0, (y - 3.85) / 1.75) - 1))
    tris, rim = [], []
    for j in range(len(high) - 1):
        for i in range(len(arc) - 1):
            for t in (((j, i), (j, i + 1), (j + 1, i + 1)), ((j, i), (j + 1, i + 1), (j + 1, i))):
                poly, cut = [], []
                for k in range(3):
                    u, w = t[k], t[(k + 1) % 3]
                    if f[u] >= 0:
                        poly.append(p[u])
                    if (f[u] >= 0) != (f[w] >= 0):
                        cut.append(p[u] + (p[w] - p[u]) * f[u] / (f[u] - f[w]))
                        poly.append(cut[-1])
                tris += [(poly[0], poly[k], poly[k + 1]) for k in range(1, len(poly) - 1)]
                if len(cut) == 2:  # 떨어진 가의 두께
                    back = [q * (1 + 0.13 / r, 1, 1 + 0.13 / r) for q in cut]
                    rim += [(cut[0], cut[1], back[1]), (cut[0], back[1], back[0]), (cut[1], cut[0], back[1]), (cut[0], back[0], back[1])]
    face = quads(np.array(tris).reshape(-1, 3), [(k, k + 1, k + 2) for k in range(0, 3 * len(tris), 3)], "Hewn")
    if (face.n[:, 0] * -face.p[:, 0]).sum(-1).mean() < 0:  # 안을 본다
        face = quads(np.array(tris).reshape(-1, 3), [(k, k + 2, k + 1) for k in range(0, 3 * len(tris), 3)], "Hewn")
    face = v.smooth(skinned(face, "Hewn", 5.0), 60)
    # 위는 등의 그을음, 아래는 습기, 사이로 흘러내린 물때
    n = 0.6 * g.solid_noise(face.p, 0.5, seed + 3) + 0.5 * g.solid_noise(face.p * (1, 0.12, 1), 1.9, seed + 4)
    g.blend(face, b.ease(4.6, 6.6, face.p[..., 1] + 0.9 * n) * 0.75, (0.42, 0.36, 0.30))
    g.blend(face, b.ease(0.1, 0.9, n) * 0.55, (0.58, 0.50, 0.40))
    g.blend(face, b.ease(3.6, 2.4, face.p[..., 1] + 0.6 * n) * 0.6, (0.62, 0.64, 0.50))
    edge = skinned(quads(np.array(rim).reshape(-1, 3), [(k, k + 1, k + 2) for k in range(0, 3 * len(rim), 3)], "Hewn"), "Hewn").tint(0.55, 0.50, 0.42)
    return join([face, edge])


def dado():
    """45도짜리 벽의 발에 두른 판자. 종지기들이 줄 타래를 걸던 데다. 몇 장은 떨어졌다. 원점은 탑의 축이고 바닥이 y 0이다."""
    m, metal, goods, a = [], [], [], -20.6
    r = b.WALL - 0.24
    while a < 20.6:
        w = g.dice.uniform(0.24, 0.38)
        wide = math.degrees(w / r)
        if g.dice.random() > 0.12:
            top = 2.12 if g.dice.random() > 0.10 else g.dice.uniform(0.9, 1.7)
            m.append(hung(beam((0, 0.03, 0), (0, top, 0), w - 0.02, 0.05, "Dark" if g.dice.random() < 0.4 else "Oak", (0, 0, 1), 1).tint(g.dice.uniform(0.55, 1.0)).spin(g.dice.normal(0, 0.6), "z"), a + wide / 2, 0, r))
        a += wide
    for q in np.arange(-21, 20.9, 6.0):
        for y, h, d in ((0.16, 0.24, 0.14), (1.30, 0.13, 0.10), (2.16, 0.12, 0.22)):
            m.append(beam(at(r - 0.06, q - 0.1, y), at(r - 0.06, q + 6.1, y), d, h, "Oak", (0, 1, 0), 1))
    for q in (-15.0, -11.5, 6.0, 13.0):  # 못에 걸린 줄 타래
        metal.append(hung(iron(0.05, 0.05, 0.34).move(0, 0, 0.22), q, 1.86, r))
        z, long = g.dice.uniform(0.24, 0.32), g.dice.uniform(1.5, 1.9)
        for k in range(4):
            coil = turned([(z + 0.03 * math.sin(t), 0.03 * math.cos(t)) for t in np.linspace(0, 2 * math.pi, 6)], "Dark", 18).spin(90, "x").scale(1, long, 1).tint(1.0, 0.86, 0.66)
            goods.append(hung(coil.spin(g.dice.uniform(-5, 5), "z").move(0.02 * k - 0.03, 1.88 - z * long, 0.15 + 0.05 * k), q, 0, r))
    return join([wooden(m, 2350, 0.7), oiled(v.refine(join(metal), 0.4), 2351)] + goods)


MODELS = {
    "PorBankOut": lambda: bank(OUTER, 1, 2100), "PorBankIn": lambda: bank(INNER, 0, 2140), "PorSill": sill,
    "PorFold": fold, "PorSole": sole, "PorHead": lambda: head(1), "PorHeadB": lambda: head(-1),
    "PorShaft": shaft, "PorSheave": sheave, "PorGantry": gantry, "PorElbow": elbow,
    "PorGrille": grille, "PorThroat": throat, "PorCradle": cradle, "PorRack": rack, "PorWeight": weight,
    "PorPost": post, "PorBar": bar, "PorLime": lambda: lime(2360, False), "PorLimeB": lambda: lime(2380, True), "PorDado": dado,
}

if __name__ == "__main__":
    b.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
