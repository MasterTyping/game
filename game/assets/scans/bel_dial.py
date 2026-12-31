"""당목의 무대에만 있는 것. 마당에 누운 시계판과 거기로 드는 길이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/bel_dial.py -- game/assets/scans/bel_dial.glb [이름,이름]

- 연장은 `belfry.py`의 것이고 그림은 `belfry.glb`의 것을 함께 쓴다.
- 원점은 시계판의 가운데이고 걷는 윗면이 y 0이다. 치수는 `sim/src/belfry/dial.rs`의 `RIM`과 `PORCH`를 따른다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import loft  # noqa: E402
import well  # noqa: E402
from belfry import at, bent, block, g, hung, join, stone  # noqa: E402

RIM, INNER, HUB, GROOVE = 30.0, 18.0, 8.0, 0.7
PIT = -4.7  # 태엽 구덩이의 바닥


def flags(r0, r1, a0, a1, wide, long, tone=1.0):
    """둥글게 깐 판석. `tone`은 밝기이거나 빛깔이다."""
    tone = np.broadcast_to(tone, 3)
    m, r = [], r0
    while r < r1 - 0.05:
        w = min(g.dice.uniform(*wide), r1 - r)
        if r1 - r - w < 0.35:
            w = r1 - r
        cut = np.degrees(g.split(math.radians(a1 - a0) * (r + w / 2), *long) / (r + w / 2)) + a0
        for q0, q1 in zip(cut, cut[1:]):
            s = math.radians(q1 - q0) * (r + w / 2)
            m.append(bent(stone(s - 0.014, 0.26, w - 0.016, 30, 0.03, 0.13, 5, "Mossy" if g.dice.random() < 0.18 else "Hewn"), r + w / 2, (q0 + q1) / 2, -0.13 + g.dice.uniform(-0.014, 0.008)).tint(*(tone * g.dice.uniform(0.78, 1.0))))
        r += w
    return m


def band(r, w, a0, a1, step=2.5, slot="Brass"):
    """바닥에 박은 띠."""
    n = max(1, round((a1 - a0) / step))
    step = (a1 - a0) / n
    return [bent(block(math.radians(step) * r + 0.004, 0.05, w, slot), r, a0 + (k + 0.5) * step, -0.013) for k in range(n)]


def tidy(m, seed):
    m = well.stained(join(m), seed, -30)
    green = b.ease(0.1, 0.8, g.solid_noise(m.p, 0.28, seed + 3) + 0.5 * g.solid_noise(m.p, 1.2, seed + 4)) * b.ease(0.5, 0.9, m.n[..., 1])
    g.blend(m, green * 0.7, (0.60, 0.72, 0.42))
    m.c = np.clip(m.c, 0, 1)
    return m


def clad(r, a0, a1, low, top=-0.24, inside=False):
    """둥근 겉돌. `inside`면 가운데를 본다."""
    p, w = g.arc(r, a0, a1)
    if inside:
        p, w = p[::-1], -w[::-1]
    b.v.STONE, b.v.COURSE = 0.72, 0.56
    return loft.clad((p, w), low, lambda s: top, None, (), (0.36, 0.7), (0.6, 1.7), (0.0, 0.09))


def core(r0, r1, half, low, top=-0.2):
    """판석 밑의 속. 옆의 토막이 떨어지거나 솟으면 옆과 밑이 보인다. 밑에는 톱니를 무는 놋쇠 이가 돈다."""
    q = np.linspace(-half, half, 5)
    p = [at(r, a, y) for y in (low, top) for r in (r0, r1) for a in q]
    n = len(q)
    sides = [(i, i + 1, i + 1 + n, i + n) for i in range(n - 1)]  # 밑
    sides += [(0, n, 3 * n, 2 * n), (2 * n - 1, n - 1, 3 * n - 1, 4 * n - 1)]
    m = [b.quads(p, sides, "Rubble", [(k[0] / 2, k[1] / 2 + k[2] / 2) for k in p]).tint(0.55)]
    # 두 겉을 다 그린다. 어느 쪽이 겉인지는 토막이 놓인 데마다 다르다.
    m.append(b.quads(p, [f[::-1] for f in sides], "Rubble", [(k[0] / 2, k[1] / 2 + k[2] / 2) for k in p]).tint(0.55))
    r = (r0 + r1) / 2
    m += [bent(block(0.34, 0.5, 1.0, "Brass"), r, a, low - 0.2) for a in np.arange(-half + 1.5, half, 3.0)]
    return m


def sector(r0, r1, floor):
    """도는 고리의 열여섯째 토막. 원점은 규칙의 상자처럼 토막의 가운데다. `floor`가 위에 깐 것이다."""
    half, low = 11.25, -1.9
    m = band(r1 - 0.26, 0.48, -half, half) + band(r0 + 0.2, 0.36, -half, half) + floor
    return m + [clad(r1 - 0.04, -half, half, low), clad(r0 + 0.04, -half, half, low, inside=True)] + core(r0 + 0.1, r1 - 0.1, half - 0.05, low)


def inner():
    """안쪽 고리의 토막. 비바람에 닳은 널을 부챗살로 깔고 무쇠 띠 둘로 물었다. 솟으면 옆의 겉돌이 턱이 된다."""
    r0, r1 = HUB + GROOVE, INNER
    m = b.planks(r0 + 0.42, r1 - 0.54, -11.25, 11.25, 0.0, (0.30, 0.46))
    for r in (11.4, 15.2):
        m += band(r, 0.30, -11.25, 11.25, slot="Iron")
        m += [hung(b.turned([(-0.02, 0.07), (0.03, 0.06), (0.05, 0.0)], "Iron", 8), a, 0.0, r) for a in np.arange(-10, 11, 4.0)]
    # 널 밑은 어둡다. 벌어진 틈으로 밝은 속이 비치지 않는다.
    p = [at(r, a, -0.13) for r in (r0 + 0.3, r1 - 0.4) for a in (-11.25, 0, 11.25)]
    m.append(b.quads(p, [(i, i + 3, i + 4, i + 1) for i in range(2)], "Dark", [(k[0] / 2, k[2] / 2) for k in p]).tint(0.2))
    m = b.wooden(sector(r0, r1, m), 2300, 0.9)
    return m.move(-(r0 + r1) / 2, 0, 0)


STROKE = {"I": [((0, -1), (0, 1))], "V": [((-0.5, -1), (0, 1)), ((0.5, -1), (0, 1))], "X": [((-0.5, -1), (0.5, 1)), ((0.5, -1), (-0.5, 1))]}


def numeral(text, r, size):
    """바닥에 박은 로마 숫자. 가운데에서 바깥을 볼 때 바로 읽힌다. 획의 굵기가 달라 묵은 시계판의 글자로 보인다."""
    m, wide = [], [0.62 if c == "I" else 1.15 for c in text]
    x = -sum(wide) / 2
    for c, w in zip(text, wide):
        for n, ((x0, z0), (x1, z1)) in enumerate(STROKE[c]):
            a, q = np.array((x + w / 2 + x0 * 0.9, z0)) * size, np.array((x + w / 2 + x1 * 0.9, z1)) * size
            d = q - a
            m.append(block((0.34, 0.20)[n] * size, 0.06, np.hypot(*d), "Brass").spin(math.degrees(math.atan2(d[0], d[1]))).move(*((a + q) / 2)[[0]], -0.004, ((a + q) / 2)[1]))
        x += w
    m += [block(size * sum(wide), 0.06, 0.13 * size, "Brass").move(0, -0.006, z * size) for z in (-1.06, 1.06)]
    return [hung(p, 0, 0, r) for p in m]


def outer(kind):
    """바깥 고리의 토막. 돌바닥을 무쇠 띠 둘이 가르고, 그 사이에 시각이 박혔다. `kind`가 0이면 비었고 1이면 쐐기, 그 밖은 숫자다. 테 쪽은 끌린 자국으로 닳았다."""
    r0, r1 = INNER + GROOVE, RIM
    m = flags(r0 + 0.4, 21.0, -11.25, 11.25, (0.7, 1.1), (0.7, 1.3), (0.78, 0.70, 0.60))
    m += band(21.2, 0.40, -11.25, 11.25, slot="Iron") + band(26.9, 0.40, -11.25, 11.25, slot="Iron")
    m += flags(21.4, 26.7, -11.25, 11.25, (0.9, 1.4), (0.9, 1.9), (1.0, 0.90, 0.76))
    m += flags(27.1, r1 - 0.52, -11.25, 11.25, (0.7, 1.1), (0.7, 1.3), (0.70, 0.63, 0.55))
    m = sector(r0, r1, m)
    if kind > 1:
        m += numeral({12: "XII", 3: "III", 6: "VI", 9: "IX"}[kind], 24.0, 2.3)
    elif kind:
        m += [hung(block(0.5, 0.06, 4.2, "Brass"), 0, -0.004, 24.0), hung(block(1.1, 0.06, 0.34, "Brass"), 0, -0.004, 26.1), hung(block(1.1, 0.06, 0.34, "Brass"), 0, -0.004, 21.9)]
    m += [hung(block(0.14, 0.06, 0.9, "Brass"), a, -0.004, 28.7) for a in np.arange(-9, 9.1, 3)]
    return tidy(m, 2310 + kind).move(-(r0 + r1) / 2, 0, 0)


def middle():
    """가운데 판. 당목이 세는 여섯 쪽이 새겨졌다. 쪽마다 한 획부터 여섯 획까지 놋쇠가 박혔다."""
    m = band(HUB - 0.22, 0.44, 0, 360, 6) + band(1.75, 0.3, 0, 360, 15)
    for k in range(6):
        m += flags(1.9, HUB - 0.44, 60 * k - 29, 60 * k + 29, (0.8, 1.2), (0.8, 1.6), (0.92, 0.74, 0.58) if k % 2 else (0.60, 0.50, 0.42))
        m.append(hung(block(0.16, 0.06, HUB - 2.3, "Brass"), 60 * k + 30, -0.006, (HUB + 1.4) / 2))
        m += [hung(block(0.13, 0.06, 1.1, "Brass"), 60 * k + (n - k / 2) * 3.4, -0.004, 5.4) for n in range(k + 1)]
    m.append(b.turned([(-0.30, 1.6), (0.0, 1.58), (0.02, 1.45), (0.02, 0.5), (0.0, 0.42), (0.0, 0.0)], "Brass", 36))
    # 판을 인 굵은 돌기둥
    m.append(clad(HUB - 0.04, 0, 360, -1.9))
    m.append(clad(3.4, 0, 360, PIT, -1.7))
    p = [at(r, a, -1.9) for r in (3.2, HUB - 0.1) for a in np.linspace(0, 360, 25)]
    m.append(b.quads(p, [(i, i + 25, i + 26, i + 1) for i in range(24)], "Dark", [(k[0] / 2, k[2] / 2) for k in p]).tint(0.3))
    return tidy(m, 2320)


def kerb(gate):
    """판을 두른 돌난간 7.5도와 그 밑의 구덩이. `gate`면 난간이 없는 문 앞이다."""
    half = 3.75
    m = [clad(RIM + 0.35, -half, half, PIT, -0.3, inside=True)]
    p = [at(r, a, PIT) for r in (3.0, RIM + 0.4) for a in (-half, 0, half)]
    m.append(b.quads(p, [(i, i + 3, i + 4, i + 1) for i in range(2)], "Rubble", [(k[0] / 3, k[2] / 3) for k in p]).tint(0.34, 0.30, 0.27))
    m += [v.move(0, 0, 0) for v in (stone(g.dice.uniform(0.4, 1.1), 0.4, g.dice.uniform(0.4, 0.9), 30, 0.05, 0.16, 5, "Rubble").spin(g.dice.uniform(0, 90)).move(*at(g.dice.uniform(20, 28), g.dice.uniform(-3, 3), PIT + 0.1)) for _ in range(2))]
    if gate:
        m += flags(RIM + 0.3, RIM + 1.4, -half, half, (0.8, 1.2), (0.8, 1.6), 0.9)
        return tidy(m, 2330)
    m += [clad(RIM + 1.45, -half, half, PIT - 0.8, 0.62), clad(RIM + 0.37, -half, half, -0.3, 0.62, inside=True)]
    m.append(bent(stone(math.radians(2 * half) * (RIM + 0.9) - 0.02, 0.30, 1.42, 70, 0.05, 0.16, 7, "Mossy" if g.dice.random() < 0.5 else "Hewn"), RIM + 0.9, 0, 0.76))
    return tidy(m, 2331)


def pier():
    """난간 사이에 선 돌기둥. 위에 등이 선다."""
    m = [stone(1.5, 0.5, 1.5, 60, 0.04, 0.14, 6).move(0, 0.05 + 0.5 * k, 0).spin(g.dice.uniform(-3, 3)) for k in range(3)]
    m.append(stone(1.78, 0.24, 1.78, 60, 0.05, 0.16, 7, "Mossy").move(0, 1.42, 0))
    return tidy(m, 2335)


def path():
    """큰 문에서 시계판까지의 길. x가 가는 쪽이다. 끝의 둥근 데는 판이 덮는다."""
    m, x = [], -39.0
    while x < -30.8:
        w = min(g.dice.uniform(0.8, 1.3), -30.8 - x + 0.4)
        cut = g.split(12.0, 0.8, 1.8) - 6.0
        for z0, z1 in zip(cut, cut[1:]):
            if math.hypot(x + w, (z0 + z1) / 2) > RIM + 0.3:
                m.append(stone(w - 0.016, 0.26, z1 - z0 - 0.014, 40, 0.035, 0.14, 6, "Mossy" if g.dice.random() < 0.25 else "Hewn").move(x + w / 2, -0.14 + g.dice.uniform(-0.014, 0.008), (z0 + z1) / 2))
        x += w
    for s in (-1, 1):
        line = np.array([(-39.0, s * 6.0), (-29.9, s * 6.0)][:: s])
        b.v.STONE, b.v.COURSE = 0.72, 0.56
        m.append(loft.clad((line, np.array([(0.0, s), (0.0, s)], float)), PIT - 0.8, lambda q: -0.2, None, (), (0.36, 0.7), (0.6, 1.7), (0.0, 0.09)))
    m.append(g.skinned(b.v.refine(block(8.6, 0.3, 11.7), 1.5), "Rubble").tint(0.3).move(-34.7, -0.42, 0))
    return tidy(m, 2340).move(33.5, 0, 0)


def post():
    """종 기둥. 네 다리가 가운데의 종을 두르고, 종이 든 쪽은 비었다. 들이받혀 갈라지고 어깨 높이에 무쇠 띠를 덧댔다."""
    m = [stone(2.1, 0.36, 2.1, 80, 0.05, 0.16, 8).move(0, 0.17, 0), stone(1.5, 0.26, 1.5, 60, 0.05, 0.16, 7, "Mossy").move(0, 0.42, 0)]
    for x in (-0.84, 0.84):
        for z in (-0.84, 0.84):
            m.append(b.beam((x * 1.12, 0.5, z * 1.12), (x * 0.92, 4.7, z * 0.92), 0.36, 0.36, "Oak", detail=2).tint(g.dice.uniform(0.7, 1.0)))
    for y, r in ((1.02, 2.06), (1.85, 2.02), (2.68, 1.98)):  # 어깨를 받는 널과 띠
        for k in range(4):
            m.append(b.beam((-r / 2 - 0.16, y, r / 2), (r / 2 + 0.16, y, r / 2), 0.16, 0.24, "Dark", detail=1).tint(g.dice.uniform(0.7, 1.0)).spin(90 * k))
            m.append(block(0.42, 0.10, 0.06, "Iron").move(-r / 2 + 0.1, y, r / 2 + 0.10).spin(90 * k))
    m += [b.beam((-1.05, 4.78, z), (1.05, 4.78, z), 0.26, 0.30, "Oak", detail=1) for z in (-0.78, 0.78)]
    m += [b.beam((0, 4.62, -1.0), (0, 4.62, 1.0), 0.34, 0.34, "Oak", detail=1)]
    for k in range(5):  # 비를 긋는 얇은 널. 몇 장은 없다
        m.append(b.beam((-0.95 + 0.44 * k, 5.02, -1.0), (-0.95 + 0.44 * k, 4.98, 1.0), 0.40, 0.06, "Dark", detail=1).tint(g.dice.uniform(0.6, 1.0)))
    return b.wooden(m, 2350, 0.4)


def ringing():
    """동인 베가 터진 종. 입의 반지름이 1이고 고리의 꼭대기가 원점이다. 속에 추가 늘어지고 찢긴 베가 어깨에 걸렸다."""
    side = [(-1.62, 0.90), (-1.60, 1.0), (-1.50, 0.985), (-1.34, 0.88), (-1.15, 0.775), (-0.90, 0.69), (-0.62, 0.63), (-0.46, 0.585), (-0.36, 0.50), (-0.30, 0.36), (-0.27, 0.16), (-0.26, 0.0)]
    t = b.turned
    m = [t(side, "Brass", 40), t([(y, r - 0.07) for y, r in reversed(side[:-3])], "Brass", 40).tint(0.4)]
    m += [t([(y - h, r - 0.02), (y - h, r + 0.018), (y + h, r + 0.016), (y + h, r - 0.03)], "Brass", 40) for y, r, h in ((-1.42, 0.945, 0.018), (-1.36, 0.905, 0.012), (-0.58, 0.622, 0.016), (-0.50, 0.602, 0.010))]
    for k in range(6):
        m.append(b.v.hoop(0.12, 0.05).scale(1, 1.25, 1).tint(1.0).move(0.13, -0.14, 0).spin(60 * k))
    for p in m[-6:]:
        p.m[:] = b.v.SLOTS.index("Brass")
    m += [t([(-1.92, 0.0), (-1.88, 0.13), (-1.74, 0.18), (-1.62, 0.12), (-1.55, 0.05), (-0.4, 0.045), (-0.4, 0.0)], "Iron", 16)]
    for k in range(5):  # 찢긴 베 자락
        q = 40 + 71 * k
        m.append(b.beam((0.93, -1.34, 0), (1.08, -1.34 - g.dice.uniform(0.35, 0.75), 0), 0.24, 0.03, "Dark", (1, 0, 0), 1).spin(q))
    return b.oiled(b.v.refine(join(m), 0.4), 1850, 0.6)


def hand():
    """판이 꺼진 데에 다리가 되는 시곗바늘. 원점이 가운데이고 윗면이 y 0, x가 바깥이다."""
    long, wide = RIM - 0.4 - 17.0, 1.7
    m, x = [], -long / 2
    while x < long / 2 - 0.05:
        w = min(g.dice.uniform(0.30, 0.46), long / 2 - x)
        m.append(b.beam((x + w / 2, -0.06, -wide + 0.14), (x + w / 2, -0.06, wide - 0.14), w - 0.016, 0.10, "Dark" if g.dice.random() < 0.4 else "Oak", detail=0).tint(g.dice.uniform(0.62, 1.0)))
        x += w
    for z in (-wide + 0.07, wide - 0.07):
        m.append(block(long, 0.42, 0.14, "Brass").move(0, -0.20, z))
    m += [block(0.16, 0.3, 2 * wide - 0.3, "Iron").move(x, -0.27, 0) for x in np.linspace(-long / 2 + 0.5, long / 2 - 0.5, 6)]
    m += [b.v.bar(np.array((x, -0.3, -wide + 0.2)), np.array((x + 2.3, -0.3, wide - 0.2)), 0.12, "Iron") for x in np.linspace(-long / 2 + 0.5, long / 2 - 2.8, 5)]
    m.append(block(1.5, 0.05, 0.5, "Brass").move(long / 2 - 1.6, 0.0, 0))
    m.append(hung(block(0.8, 0.05, 0.8, "Brass"), 45, 0, 0).move(long / 2 - 0.9, 0.0, 0))
    return b.oiled(b.v.refine(join(m), 0.6), 2370, 0.6)


def log():
    """매단 통나무. x가 길이이고 +x 끝이 판을 친다. 원점이 가운데다."""
    lathe = lambda profile, slot, n=20: g.lathe(profile, slot, n).spin(90, "y")
    m = [lathe([(-1.7, 0.0), (-1.7, 0.36), (-1.62, 0.42), (-0.6, 0.445), (0.5, 0.43), (1.45, 0.45), (1.62, 0.42), (1.7, 0.33), (1.7, 0.0)], "Oak")]
    for x in (-1.1, 0.9, 1.42):
        m.append(lathe([(x - 0.09, 0.42), (x - 0.09, 0.475), (x + 0.09, 0.475), (x + 0.09, 0.42)], "Iron"))
    m += [b.v.hoop(0.13, 0.05).move(x, 0.55, 0) for x in (-1.1, 0.9)]
    return b.wooden(m, 2380, 0.35)


def weight():
    """달군 추. 반지름 1의 무쇠 추이고 원점이 가운데다. 위에 고리가 있고 허리에 놋쇠 띠를 둘렀다."""
    t = b.turned
    m = [t([(-0.92, 0.0), (-0.92, 0.62), (-0.84, 0.74), (0.30, 0.80), (0.52, 0.70), (0.66, 0.42), (0.72, 0.20), (0.72, 0.0)], "Iron", 28)]
    m += [t([(y - 0.07, 0.74), (y - 0.07, 0.83), (y + 0.07, 0.84), (y + 0.07, 0.74)], "Brass", 28) for y in (-0.5, 0.12)]
    m.append(b.v.hoop(0.22, 0.09).move(0, 0.90, 0))
    return b.oiled(b.v.refine(join(m), 0.3), 2390, 0.5)


def lamp():
    """허리에 찬 당직의 등. 원점이 고리이고 무쇠 살 넷이 불을 두른다."""
    t = b.turned
    m = [b.v.hoop(0.06, 0.018).move(0, -0.03, 0), t([(-0.18, 0.17), (-0.14, 0.13), (-0.08, 0.05), (-0.07, 0.0)], "Iron", 16), t([(-0.52, 0.0), (-0.52, 0.16), (-0.46, 0.17), (-0.45, 0.13), (-0.45, 0.0)], "Iron", 16)]
    m += [block(0.022, 0.30, 0.022, "Iron").move(0.14, -0.31, 0).spin(90 * k + 45) for k in range(4)]
    m += [t([(-0.33, 0.150), (-0.33, 0.162), (-0.30, 0.162), (-0.30, 0.150)], "Brass", 16)]
    return b.oiled(b.v.refine(join(m), 0.2), 2398, 0.5)


def tread():
    """사슬 발판. 놋쇠 판을 무쇠 테가 물었고 사슬을 맨 고리가 가운데에 섰다. 윗면이 y 0이다."""
    t = b.turned
    m = [t([(-0.10, 1.30), (0.0, 1.28), (0.02, 1.02), (0.05, 0.98), (0.05, 0.36), (0.02, 0.30), (0.02, 0.0)], "Brass", 32)]
    m.append(t([(-0.45, 1.50), (0.02, 1.48), (0.10, 1.42), (0.10, 1.32), (0.0, 1.30)], "Iron", 32))
    m += [block(0.16, 0.10, 0.5, "Iron").move(0, 0.08, 0.68).spin(45 * k) for k in range(8)]
    m.append(b.v.hoop(0.24, 0.09).move(0, 0.2, 0))
    return b.oiled(b.v.refine(join(m), 0.3), 2395, 0.5)


MODELS = {"DiaHub": middle, "DiaInner": inner, "DiaOuter": lambda: outer(1), "DiaOuterB": lambda: outer(0), **{f"DiaHour{n}": lambda n=n: outer(n) for n in (3, 6, 9, 12)}, "DiaPath": path, "DiaKerb": lambda: kerb(False), "DiaSill": lambda: kerb(True), "DiaPier": pier, "DiaPost": post, "DiaBell": ringing, "DiaHand": hand, "DiaLog": log, "DiaWeight": weight, "DiaTread": tread, "DiaLamp": lamp}

if __name__ == "__main__":
    b.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
