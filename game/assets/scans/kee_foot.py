"""옛 성의 방5 "밑둥"에만 있는 것: 문이 난 버팀벽, 저수조의 기둥과 물가의 돌더미, 도는 터, 불탄 마루, 물길, 잠겨 있던 고리와 세우지 못한 기둥, 주춧돌, 두레박.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/kee_foot.py -- game/assets/scans/kee_foot.glb [이름,이름]

- 연장은 `keep.py`의 것이고 그림은 `keep.glb`의 것을 함께 쓴다. 새 이름은 `Foo`로 시작한다.
- 둘레의 한 토막(`FooTurn` `FooRing` `FooHub`)은 도는 축이 원점이고 0도에 놓인 45도다. 나머지는 윗면의 가운데나 밑의 가운데가 원점이다. 크기는 `sim::heart::isles`와 `sim::keep::foot`의 상수와 같다.
- 밑이 물에 잠기는 것은 물낯(-4)의 위아래에 물때가 앉았다(`wet`).
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import keep as k  # noqa: E402
from keep import INK, LIME, at, beam, block, ease, g, join, loft, stone, v  # noqa: E402

BED, WATER = -5.4, -4.0  # `foot::BED`와 물낯
WEST, NORTH, SOUTH = -15.6, -7.0, 7.0  # 문지방에서 잰 버팀벽의 뒤끝과 두 옆. `foot::SPUR`


def wet(m, water=WATER, high=1.6):
    """물낯의 위아래. 잠기는 데는 검고 그 위로 이끼와 석회의 띠가 앉았다."""
    y = m.p[..., 1] - water + 0.35 * g.solid_noise(m.p, 0.9, 8101)
    g.blend(m, ease(high, 0.1, y), (0.34, 0.36, 0.32))
    g.blend(m, ease(0.25, 0.5, y) * ease(0.95, 0.6, y) * 0.8, (1.9, 1.85, 1.6))
    g.blend(m, ease(high + 1.2, high - 0.4, y) * ease(0.5, 1.0, y) * 0.7, (0.72, 0.84, 0.46))
    m.c = np.clip(m.c, 0, 1)
    return m


def warm(m, seed):
    """황토가 밴 옛 성의 돌빛."""
    return k.b.sooty(k.weathered(m, seed, -4), seed + 2, 0.0, 0.2)


# --- 버팀벽과 저수조 --------------------------------------------------------------

def spur():
    """저수조의 벽에서 내민 버팀벽. 굴이 그 속을 지나 앞낯의 문으로 나온다. 문지방이 원점이고 x가 앞이다."""
    top, m = 23.0, []
    front = (np.stack([np.zeros(25), np.linspace(SOUTH, NORTH, 25)], 1), np.tile((1.0, 0.0), (25, 1)))
    round_ = lambda y: 3.1 if y < 1.95 else math.sqrt(max(3.1 ** 2 - (y - 1.95) ** 2, 0))
    m += k.ashlar(front, BED, top, 8001, 0.14, [(SOUTH, round_, 0.0, 5.0)], (0.7, 1.05), (1.1, 2.4))
    m += k.tears(front, 7.0, top - 1, 9) + k.tears(front, BED + 0.6, -0.8, 7) + k.ledge(front, 9.0) + k.ink(front, 7.6, 8003)
    for z, way in ((NORTH, -1.0), (SOUTH, 1.0)):
        x = np.linspace(0, WEST, 28) if way < 0 else np.linspace(WEST, 0, 28)
        side = (np.stack([x, np.full(28, z)], 1), np.tile((0.0, way), (28, 1)))
        m += k.ashlar(side, BED, top, 8005 + int(way), 0.24, (), (0.7, 1.05), (1.1, 2.4)) + k.tears(side, BED + 0.8, 15, 14) + k.ledge(side, 9.0)
        for q in (-3.6, -8.2, -12.8):  # 물에 밑동을 둔 비스듬한 버팀기둥
            y, n = BED, 0
            while y < 7.5:
                tall = g.dice.uniform(0.62, 0.9)
                out = 2.3 * (1 - (y - BED) / 13.6)
                m.append(stone(1.9 + 0.3 * (n % 2), tall - 0.015, out + 0.5, 56, 0.05, 0.16, 8).move(q, y + tall / 2, z + way * (out / 2 - 0.2)))
                y, n = y + tall, n + 1
    for s in (-1, 1):  # 앞낯의 모서리돌
        y, n = BED, 0
        while y < top - 0.4:
            tall = g.dice.uniform(0.7, 1.0)
            m.append(stone(1.0 + 0.55 * (n % 2), tall - 0.02, 1.0 + 0.55 * (1 - n % 2), 60, 0.05, 0.16, 8).move(-0.25 * (n % 2) - 0.3, y + tall / 2, s * (7.0 - 0.25 * (1 - n % 2) - 0.25)))
            y, n = y + tall, n + 1
    for z in (-4.6, 0.0, 4.6):  # 옛 마루의 들보가 부러진 데
        m.append(beam((-0.6, 11.6, z), (g.dice.uniform(0.5, 1.9), 11.5, z), 0.50, 0.55, "Dark", detail=2))
    return wet(warm(m, 8010))


def pillar():
    """저수조의 천장을 받친 둥근 기둥. 헐린 집의 기둥 돌을 주워 쌓아 마디마다 굵기가 다르다. 물낯이 원점이 아니라 본당 바닥(0)이 원점이고 -5.4에서 18까지다."""
    m, y, r = [stone(3.5, 1.1, 3.5, 200, 0.06, 0.2, 10).move(0, BED + 0.3, 0)], BED + 0.8, 1.15
    while y < 15.6:
        tall = min(g.dice.uniform(1.3, 2.7), 16.2 - y)
        now = r * g.dice.uniform(0.92, 1.06)
        t = k.b.turned([(0, now * 0.95), (0.06, now), (tall * 0.5, now * 1.01), (tall - 0.06, now * 0.98), (tall, now * 0.93)], "Hewn", 22)
        t = v.refine(t, 0.5)
        flat = np.stack([t.p[..., 0], t.p[..., 2]], -1)
        bite = 1 - 0.07 * ease(0.1, 0.6, g.solid_noise(t.p, 0.8, 8021 + len(m))) - 0.02 * g.solid_noise(t.p, 3.0, 8022)
        t.p[..., 0], t.p[..., 2] = flat[..., 0] * bite, flat[..., 1] * bite
        m.append(g.skinned(t, "Mossy" if len(m) % 4 == 1 else "Hewn").tint(g.dice.uniform(0.72, 1.0)).spin(g.dice.uniform(0, 360)).move(g.dice.normal(0, 0.03), y, g.dice.normal(0, 0.03)))
        y += tall
    for tall, wide in ((0.45, 2.7), (0.6, 3.2), (0.7, 3.8)):  # 주두
        m.append(stone(wide, tall - 0.02, wide, 150, 0.06, 0.2, 9).move(0, y + tall / 2, 0))
        y += tall
    m += [k.b.turned([(h, 1.16), (h, 1.24), (h + 0.16, 1.24), (h + 0.16, 1.16)], "Iron", 22) for h in (1.2, 9.3)]  # 갈라진 마디를 죈 쇠테
    return wet(k.b.sooty(k.weathered(m, 8030, -4), 8032, 0.0, 0.2))


def bank(kind):
    """저수조의 벽 밑에 쌓인 무너진 돌과 개흙. 20도만큼이고 벽 밑이 원점, x가 벽 쪽이다. 물이 벽에 닿는 금을 가린다."""
    m, n = [], 30
    z, t = np.meshgrid(np.linspace(-11.6, 11.6, n), np.linspace(0, 1, 9), indexing="ij")
    deep = 3.4 + 1.1 * np.sin(z * 0.55 + kind * 2) + 0.7 * np.sin(z * 1.43 + kind)
    x = 0.9 - t * deep
    y = 0.95 * (1 - t) ** 1.3 - 0.55 * t
    p = np.stack([x, y, z], -1)
    p[..., 1] += 0.30 * g.solid_noise(p, 0.7, 8041 + kind) * (1 - t) + 0.07 * g.solid_noise(p, 2.4, 8043)
    q = lambda i, j: i * 9 + j
    mud = k.smooth(k.quads(p.reshape(-1, 3), [(q(i, j), q(i + 1, j), q(i + 1, j + 1), q(i, j + 1)) for i in range(n - 1) for j in range(8)], "Rubble", np.stack([x / 2.2, z / 2.2], -1).reshape(-1, 2)), 70)
    if mud.n[..., 1].mean() < 0:
        mud = v.Mesh(mud.p[:, ::-1], -mud.n[:, ::-1], mud.u[:, ::-1], mud.m, mud.c[:, ::-1])
    m.append(mud.tint(0.52, 0.44, 0.32))
    for _ in range(17):
        s, zz = g.dice.uniform(0.4, 1.5) ** 1.1, g.dice.uniform(-11, 11)
        xx = 0.5 - g.dice.random() * 2.8
        m.append(stone(s * 1.5, s * 0.75, s, 34, 0.06, 0.2, 6).spin(g.dice.uniform(0, 360)).spin(g.dice.uniform(-22, 22), "x").spin(g.dice.uniform(-16, 16), "z").move(xx, 0.72 + xx * 0.27 - 0.12 * s, zz).tint(1.0, 0.86, 0.66))
    for _ in range(2):  # 천장에서 떨어진 서까래
        zz = g.dice.uniform(-9, 9)
        m.append(beam((0.6, 1.6, zz), (-3.4, -0.45, zz + g.dice.uniform(-3, 3)), 0.28, 0.32, "Dark", detail=1))
    return wet(k.finish(m, 8045 + kind, 1.2, 10, moss=0.4), 0.0, 0.5)


# --- 네 자리 ----------------------------------------------------------------------

def spun(kind):
    """거중기의 회전 받침 45도. 안 4, 밖 15이고 윗면이 0이다. 살 위에 널을 둘러 깔고 바깥을 쇠로 감았다. 밑에는 물살을 받는 날개가 달렸다."""
    m, half = [], 22.5
    r, row = 4.06, 0
    while r < 14.5:
        wide = min(g.dice.uniform(0.42, 0.58), 14.56 - r)
        cuts = np.concatenate([[-half], np.sort(g.dice.uniform(-half + 5, half - 5, 1 if r < 9 else 2)), [half]]) if row % 2 else np.array([-half, g.dice.uniform(-6, 6), half])
        for a, c in zip(cuts, cuts[1:]):
            steps = np.linspace(a, c, max(2, round((c - a) * math.radians(r + 1) / 2.2) + 1))
            slot, tone = ("Dark" if g.dice.random() < 0.3 else "Oak"), g.dice.uniform(0.66, 1.0)
            drop = -0.05 * g.dice.random() - (0.10 if g.dice.random() < 0.06 else 0)
            for d, e in zip(steps, steps[1:]):
                mid = r + wide / 2
                m.append(beam(at(mid, d - 0.25, -0.07 + drop), at(mid, e + 0.25, -0.07 + drop), wide - 0.025, 0.14, slot, detail=1).tint(tone, tone * 0.94, tone * 0.84))
        r, row = r + wide, row + 1
    for a in (-22.0, -11.2, 0.0, 11.2, 22.0):  # 살
        m.append(beam(at(3.9, a, -0.38), at(14.9, a, -0.38), 0.34, 0.46, "Oak", detail=2))
    for rr, y, w, h in ((4.05, -0.16, 0.34, 0.40), (14.78, -0.14, 0.44, 0.34)):
        for a in np.linspace(-half, half, 5)[:-1]:
            m.append(beam(at(rr, a - 0.3, y), at(rr, a + 11.55, y), w, h, "Oak", detail=2))
    for a in np.linspace(-half, half, 7)[:-1]:  # 바깥을 감은 쇠띠
        m.append(beam(at(15.0, a - 0.2, -0.15), at(15.0, a + 7.7, -0.15), 0.06, 0.40, "Iron"))
        m.append(k.hung(block(0.10, 0.10, 0.06, "Iron").spin(45, "z").move(0, 0, -0.10), a + 2, -0.1, 15.0, False))
    for a in (-16.5, -5.5, 5.5, 16.5):  # 물살을 받는 날개널
        m += [beam(at(13.7, a, -0.5), at(13.7, a, -5.0), 0.26, 0.26, "Dark", detail=1), beam(at(13.7, a, -2.3), at(11.0, a, -0.55), 0.18, 0.18, "Dark", detail=0)]
        m += [beam(at(12.0, a, -3.3 - 0.42 * j), at(14.9, a, -3.3 - 0.42 * j), 0.40, 0.07, "Dark", (0, 0, 0.01) + at(1, a + 90), 0).tint(0.7) for j in range(4)]
    if kind:  # 부러진 팔을 물렸던 쇠 신. 바닥에 누웠다
        m += [block(1.5, 0.05, 0.9, "Iron").move(11.6, 0.02, 0.6).tint(0.9)] + [block(0.12, 0.07, 0.12, "Iron").move(11.6 + x, 0.05, 0.6 + z) for x in (-0.6, 0.6) for z in (-0.32, 0.32)]
    return wet(k.finish(m, 8060 + kind, 1.0, 10, moss=0.10, soot=0.35))


def hub():
    """회전 받침을 얹은 둥근 돌대 45도. 안 3.4, 밖 9.2. 꼭대기에 쇠 굴림대가 돈다. 가운데의 구멍으로 물길의 바람이 올라온다."""
    path = k.curved(9.2, 22.8, False)
    inner = k.curved(3.5, 22.8, True)
    m = k.ashlar(path, BED, -1.15, 8070, 0.10, (), (0.6, 0.9), (1.0, 2.0)) + k.tears(path, BED + 0.9, -1.3, 4) + k.ashlar(inner, BED, -1.15, 8072, 0.0, (), (0.6, 0.9), (0.8, 1.5))
    for r0 in (4.3, 5.9, 7.5, 8.75):
        m += [k.hung(stone(math.radians(22.3) * r0, 0.4, 1.55, 60, 0.04, 0.14, 6), a, -1.14, r0) for a in (-11.25, 11.25)]
    m += [beam(at(8.1, a, -0.90), at(8.1, a + 7.8, -0.90), 0.34, 0.08, "Iron") for a in np.linspace(-22.5, 22.5, 7)[:-1]]
    m += [k.hung(g.lathe([(-0.28, 0), (-0.28, 0.13), (0.28, 0.13), (0.28, 0)], "Iron", 12), a, -0.74, 8.1) for a in (-17, -5.5, 5.5, 17)]
    return wet(warm(m, 8075))


def char(kind):
    """불탄 마루 한 칸, 7 x 7. 윗면이 0이다. 숯이 된 널은 거북등처럼 갈라졌고, 타서 꺼진 데에는 그을은 돌바닥이 드러났다."""
    m, x = [], -3.5
    bare = (np.array((1.1, -0.9)), 1.5) if kind == 1 else (np.array((-1.7, 1.6)), 1.15) if kind == 2 else None
    while x < 3.47:
        wide = min(g.dice.uniform(0.40, 0.56), 3.5 - x)
        cuts, c = [(-3.5, 3.5)], x + wide / 2
        if bare is not None and abs(c - bare[0][0]) < bare[1]:
            gap = math.sqrt(bare[1] ** 2 - (c - bare[0][0]) ** 2)
            cuts = [(-3.5, bare[0][1] - gap + g.dice.uniform(-0.25, 0.25)), (bare[0][1] + gap + g.dice.uniform(-0.25, 0.25), 3.5)]
        for a, e in cuts:
            t = g.dice.uniform(0.10, 0.34)
            m.append(beam((c, -0.08 - g.dice.uniform(0, 0.03), a + 0.02), (c, -0.08 - g.dice.uniform(0, 0.03), e - 0.02), wide - 0.03, 0.15, "Dark", detail=2).tint(t * 1.06, t, t * 0.94))
        x += wide
    board = join(m)
    grey = g.solid_noise(board.p, 0.55, 8083 + kind) + 0.5 * g.solid_noise(board.p, 2.6, 8084)
    g.blend(board, ease(0.25, 0.9, grey) * 0.55, (2.6, 2.5, 2.3))  # 재가 앉은 데
    m = [board]
    for a in range(4):  # 널 밑의 돌바닥
        for c in range(4):
            m.append(stone(1.73, 0.30, 1.73, 40, 0.03, 0.1, 5).move(-2.62 + 1.75 * a, -0.36, -2.62 + 1.75 * c).tint(0.34, 0.31, 0.28))
    for _ in range(5 if kind else 2):  # 숯덩이
        s = g.dice.uniform(0.10, 0.24)
        m.append(beam((xx := g.dice.uniform(-3, 3), 0.05, zz := g.dice.uniform(-3, 3)), (xx + g.dice.uniform(-0.6, 0.6), 0.06, zz + 0.4), s, s * 0.7, "Dark", detail=1).tint(0.13))
    out = v.refine(join(m), 1.0)
    out.c = np.clip(out.c, 0, 1)
    return out


def under(wide, deep, seed):
    """터 밑의 기초벽 한 쪽. z를 보고 윗면이 -0.5, 밑이 물속이다. 군데군데 홍예로 뚫려 물이 지난다."""
    path = k.straight(wide, 0.0)
    holes = [(wide / 2, lambda y: 1.35 * math.sqrt(max(0.0, 1 - ((y - BED) / 3.4) ** 2)) if y > BED else 1.35, BED - 0.1, BED + 3.4)]
    m = k.ashlar(path, BED, -0.15, seed, 0.06, holes, (0.55, 0.85), (0.9, 1.9)) + k.tears(path, BED + 0.9, -0.5, 4)
    m.append(k.dark(2.9, 3.6, 0.2, wide / 2 - wide / 2, BED + 1.7, -0.9, 0.04))
    for q in np.linspace(0, math.pi, 10)[:-1] + math.pi / 18:
        m.append(stone(0.62, 0.55, 0.85, 40, 0.04, 0.12, 5).spin(math.degrees(q) - 90, "z").move(1.55 * math.cos(q), BED + 3.55 * math.sin(q), -0.05))
    return wet(warm(m, seed + 3))


def burnt():
    """불탄 집의 남은 뼈대. 폭 13, 가장 높은 기둥이 7이고 밑의 가운데가 원점이다. 도리 하나는 한끝이 내려앉아 비스듬하다."""
    m = []
    for x, tall, lean in ((-6.0, 7.0, 0.3), (-2.2, 4.1, -0.25), (2.0, 5.9, 0.1), (6.1, 3.0, 0.4)):
        m.append(beam((x, -0.9, 0), (x + lean, tall, lean * 0.4), 0.55, 0.52, "Dark", (0, 0, 1), 2))
        for j in range(3):  # 타서 뾰족해진 끝
            m.append(beam((x + lean, tall - 0.5, lean * 0.4), (x + lean + g.dice.uniform(-0.14, 0.14), tall + g.dice.uniform(0.2, 0.8), lean * 0.4 + g.dice.uniform(-0.1, 0.1)), 0.24, 0.2, "Dark", detail=0))
    m += [beam((-5.9, 6.0, 0.0), (2.2, 5.2, 0.05), 0.42, 0.50, "Dark", detail=2), beam((1.8, 5.1, 0.35), (6.3, 0.3, 0.9), 0.36, 0.42, "Dark", detail=2), beam((-5.9, 3.2, 0), (-3.9, 6.0, 0), 0.24, 0.26, "Dark", detail=1), beam((-2.1, 3.0, 0.3), (-4.9, 0.2, 1.0), 0.28, 0.3, "Dark", detail=1)]
    m = join(m)
    m = m.tint(0.30, 0.28, 0.26)
    g.blend(m, ease(0.2, 0.8, g.solid_noise(m.p, 1.9, 8092)) * 0.5, (2.0, 1.9, 1.8))
    m.c = np.clip(m.c, 0, 1)
    return m


def race(kind):
    """물길의 바닥 한 칸, 5.5 x 6. 물살(x)을 따라 길게 놓은 돌이 반들반들 닳아 골이 졌다. 윗면이 0이다."""
    m, z = [], -3.0
    while z < 2.95:
        wide = min(g.dice.uniform(0.75, 1.15), 3.0 - z)
        if 3.0 - z - wide < 0.4:
            wide = 3.0 - z
        cut = np.clip(g.split(5.5, 1.6, 3.0) - 2.75, -2.75, 2.75)
        for a, c in zip(cut, cut[1:]):
            t = stone(c - a - 0.03, 0.34, wide - 0.035, 110, 0.06, 0.10, 4, "Mossy" if g.dice.random() < 0.55 else "Hewn")
            p = t.p
            p[..., 1] -= (p[..., 1] > 0) * 0.05 * (0.5 + 0.5 * np.sin(p[..., 2] * 9 + kind)) * (0.5 + 0.5 * g.solid_noise(p, 0.7, 8101 + len(m)))
            m.append(t.move((a + c) / 2, -0.19, z + wide / 2).tint(0.72, 0.66, 0.52))
        z += wide
    return k.finish(m, 8105 + kind, 0.6, 10, moss=0.30, soot=0.1)


def weir():
    """터진 물막이. 폭 18, 높이 4.2이고 z를 본다. 돌기둥 넷 사이에 끼운 널이 가운데에서 터져 나갔다."""
    m = []
    for x in (-9.0, -3.1, 3.1, 9.0):
        y, n = -0.6, 0
        while y < 4.0 - 0.5 * (abs(x) < 5):
            tall = g.dice.uniform(0.55, 0.85)
            m.append(stone(1.05 + 0.18 * (n % 2), tall - 0.02, 1.5, 70, 0.06, 0.18, 8).move(x, y + tall / 2, 0))
            y, n = y + tall, n + 1
        m += [block(0.07, 3.6, 0.12, "Iron").move(x + s * 0.56, 1.7, 0.2) for s in (-1, 1)]
    for c in (-6.05, 0.0, 6.05):
        for j in range(8):
            y = 0.24 + 0.46 * j
            if c == 0.0 and j > 0 or j > 5 and c > 0:
                continue
            m.append(beam((c - 2.55, y, 0.2), (c + 2.55, y + g.dice.normal(0, 0.03), 0.2), 0.11, 0.44, "Dark" if g.dice.random() < 0.5 else "Oak", (0, 1, 0), 1).tint(g.dice.uniform(0.5, 0.85)))
    for side in (-1, 1):  # 물에 떠밀려 부러진 널
        for j in range(5):
            y, far = 0.7 + 0.5 * j, g.dice.uniform(0.5, 1.7)
            m.append(beam((side * 2.55, y, 0.2), (side * (2.55 - far), y - 0.1, 0.55 + 0.3 * far), 0.11, 0.42, "Dark", (0, 1, 0), 1).tint(g.dice.uniform(0.5, 0.8)))
    m += [beam((a, 4.25, 0.1), (c, 4.25 + d, 0.1), 0.34, 0.36, "Oak", detail=2) for a, c, d in ((-9.6, -3.0, 0.0), (3.0, 9.6, 0.05))]
    m += [beam((-2.9, 4.2, 0.1), (-1.2, 3.1, 0.8), 0.34, 0.36, "Oak", detail=2)]  # 가운데의 도리는 부러졌다
    m += [g.lathe([(-0.9, 0), (-0.9, 0.17), (0.9, 0.17), (0.9, 0)], "Dark", 12).spin(90).move(x, 4.62, 0.1) for x in (-6, 6)]
    return wet(k.finish(m, 8110, 0.8, 12, moss=0.45), 0.25, 1.1)


def rock():
    """떠내려온 기둥 돌. 반지름 1.3, 높이 3이고 밑의 가운데가 원점이다. 두 마디가 어긋나 얹혔고 물살 쪽에 나뭇가지가 걸렸다."""
    m = []
    for y, tall, r, dx, turn in ((-0.1, 1.55, 1.30, 0.0, 10), (1.44, 1.55, 1.22, 0.10, 47)):
        t = v.refine(k.b.turned([(0, r * 0.9), (0.10, r), (tall - 0.10, r * 0.99), (tall, r * 0.88), (tall, 0)], "Hewn", 26), 0.4)
        groove = 1 - 0.045 * (0.5 + 0.5 * np.cos(np.arctan2(t.p[..., 2], t.p[..., 0]) * 14)) * (np.hypot(t.p[..., 0], t.p[..., 2]) > r * 0.8) - 0.09 * ease(0.25, 0.7, g.solid_noise(t.p, 0.8, 8120 + turn))
        t.p[..., 0] *= groove
        t.p[..., 2] *= groove
        m.append(g.skinned(t, "Hewn").spin(turn).move(dx, y, 0.06))
    m += [beam((1.35, 0.1, -1.5), (1.5, g.dice.uniform(0.3, 1.0), 1.4), 0.10, 0.10, "Dark", detail=0), beam((1.45, 0.3, 1.2), (1.1, 1.3, -0.9), 0.08, 0.08, "Dark", detail=0)]
    return wet(k.finish(m, 8125, 0.5, 12, moss=0.45).tint(1.0, 0.88, 0.70), 0.1, 0.9)


def ring(kind):
    """고리 45도. 안 6, 밖 17이고 윗면이 0이다. 둥글게 마름질한 큰 돌을 줄눈을 맞춰 깔았고 걸음쇠로 친 먹금이 남았다. 밑은 내민 받침돌이다."""
    m, r = [], 6.02
    for n, wide in enumerate((1.5, 2.0, 1.9, 2.1, 1.9, 1.55)):
        count = max(2, round(math.radians(45) * (r + wide / 2) / 2.5))
        for j in range(count):
            a = -22.5 + 45 * (j + 0.5) / count
            t = stone(1.0, 0.5, wide - 0.03, 130, 0.035, 0.12, 6, "Hewn" if g.dice.random() < 0.75 else "Mossy")
            arc = math.radians(45 / count)
            far = r + wide / 2 - t.p[..., 2]  # 안쪽으로 갈수록 좁은 쐐기꼴
            p, q = t.p.copy(), t.p[..., 0] * (arc - 0.03 / far)
            t.p[..., 0], t.p[..., 2] = far * np.cos(q), far * np.sin(q)
            t.p[..., 1] = p[..., 1] - 0.25 - 0.015 - g.dice.uniform(0, 0.025)
            t = k.smooth(v.Mesh(t.p[:, ::-1], t.n, t.u[:, ::-1], t.m, t.c[:, ::-1]), 40)
            m.append(t.spin(a).tint(1.0, 0.87, 0.68))
        r += wide
    for rr in (6.5, 16.3):  # 밑에서 받친 돌
        for a in np.arange(-18.75, 22, 7.5):
            m.append(k.hung(stone(math.radians(7.4) * rr, 0.6, 1.1, 40, 0.05, 0.16, 6), a, -0.82, rr))
    for a in (-22.0, -7.5, 7.5, 22.0):
        m.append(beam(at(6.3, a, -0.78), at(16.6, a, -0.78), 1.3 if abs(a) > 20 else 0.4, 0.46, "Dark", detail=1))
    # 벌어진 줄눈으로 물이 비치지 않게 밑에 깐 모르타르
    m += [beam(at(rr, a - 0.2, -0.50), at(rr, a + 11.45, -0.50), 1.12, 0.10, "Rubble", detail=0).tint(0.20, 0.17, 0.13) for rr in np.arange(6.7, 16.6, 1.0) for a in (-22.5, -11.25, 0.0, 11.25)]
    lines = []
    for rr, lo, hi in ((9.75, -22.5, 22.5), (13.5, -22.5, 22.5)) if kind else ((9.75, -22.5, 22.5),):
        q = np.linspace(lo, hi, 24)
        lines += [beam(at(rr, a, 0.002), at(rr, c, 0.002), 0.05, 0.012, "Iron").tint(*INK) for a, c in zip(q, q[1:])]
    lines.append(beam(at(6.4, 11.25 if kind else -11.25, 0.002), at(16.7, 11.25 if kind else -11.25, 0.002), 0.05, 0.012, "Iron").tint(*INK))
    m += [block(0.34, 0.05, 0.10, "Iron").spin(a * 1.0).move(*at(rr, a, 0.0)) for rr, a in ((7.5, 15.0), (11.45, -15.0), (15.4, 0.0))]  # 돌을 문 쇠꺾쇠
    return wet(k.finish(m + lines, 8130 + kind, 1.0, 10, moss=0.28, soot=0.1))


def column():
    """아직 세우지 못한 기둥. 반지름 1.1, 높이 6.8이고 밑의 가운데가 원점이다. 정 자국이 남은 거친 기둥에 밧줄을 감고 꼭대기에 쇠집게를 물렸다."""
    m = [stone(2.6, 0.5, 2.6, 160, 0.05, 0.16, 8).move(0, 0.10, 0)]
    t = v.refine(k.b.turned([(0.3, 1.06), (0.45, 1.10), (3.4, 1.07), (6.5, 1.0), (6.62, 0.92), (6.62, 0)], "Hewn", 24), 0.45)
    q = np.arctan2(t.p[..., 2], t.p[..., 0])
    face = np.abs((q / (math.tau / 12) + 0.5) % 1 - 0.5) * 2
    f = 1 - 0.05 * face * (np.hypot(t.p[..., 0], t.p[..., 2]) > 0.8) - 0.03 * (0.5 + 0.5 * g.solid_noise(t.p * (1, 2.2, 1), 1.6, 8141))
    t.p[..., 0], t.p[..., 2] = t.p[..., 0] * f, t.p[..., 2] * f
    m.append(g.skinned(k.smooth(t, 30), "Hewn").tint(0.92))
    for y in (1.35, 4.9):
        s = np.linspace(0, math.tau * 3, 60)
        m.append(v.rope(np.stack([1.13 * np.cos(s), y + 0.13 * s / math.tau, 1.13 * np.sin(s)], -1), 0.06).tint(0.85, 0.72, 0.52))
    m += [beam((1.16 * math.cos(a), 0.9, 1.16 * math.sin(a)), (1.10 * math.cos(a), 6.0, 1.10 * math.sin(a)), 0.16, 0.10, "Oak", (math.cos(a), 0, math.sin(a)), 1) for a in (0.4, 2.5, 4.6)]  # 밧줄이 돌을 깎지 않게 댄 각목
    m += [v.hoop(0.30, 0.09).move(0, 6.95, 0), block(0.5, 0.14, 0.34, "Iron").move(0, 6.66, 0), block(0.14, 0.34, 0.14, "Iron").move(0, 6.74, 0)]
    return wet(k.finish(m, 8145, 0.6, 12, moss=0.12, soot=0.15).tint(1.0, 0.88, 0.70), 0.2, 1.0)


def keystone():
    """맨 밑의 주춧돌. 여덟모로 깎은 한 덩이이고 윗면이 물낯의 바로 위(-3.5)다. 물에 반쯤 잠겼고 쇠고리 넷이 박혔다."""
    t = v.refine(k.b.turned([(BED - 0.4, 3.9), (-4.35, 3.75), (-4.2, 3.4), (-3.62, 3.3), (-3.5, 3.12), (-3.5, 0)], "Hewn", 8), 0.6)
    t.p[..., 1] += 0.02 * g.solid_noise(t.p, 1.1, 8151)
    m = [g.skinned(k.smooth(t, 30), "Hewn", 1.6).tint(0.95, 0.84, 0.66)]
    for a in np.arange(4) * 90 + 45:
        m += [v.hoop(0.26, 0.08).spin(-70, "x").spin(a).move(*at(2.5, a, -3.42)), block(0.3, 0.06, 0.3, "Iron").move(*at(2.5, a, -3.49))]
    q = np.linspace(0, 360, 49)
    m += [beam(at(2.0, a, -3.49), at(2.0, c, -3.49), 0.05, 0.012, "Iron").tint(*INK) for a, c in zip(q, q[1:])]
    m.append(stone(1.5, 0.5, 1.5, 90, 0.05, 0.14, 7).move(-0.95, -3.3, 0))  # 외기둥의 밑돌
    return wet(k.finish(m, 8155, 0.6, 12, moss=0.4), -3.9, 0.7)


# --- 두레박 -----------------------------------------------------------------------

def bucket():
    """돌을 나르던 큰 두레박. 네모난 짐판 3.4 x 3.4에 난간 셋을 둘렀고, 네 줄이 머리 위의 쇠고리(4.6)로 모인다. 밑의 가운데가 원점이고 타는 쪽이 -x다."""
    m = []
    for x in np.arange(-1.48, 1.6, 0.42):
        m.append(beam((x, 0.19, -1.68), (x, 0.19, 1.68), 0.40, 0.09, "Dark" if g.dice.random() < 0.3 else "Oak", detail=1).tint(g.dice.uniform(0.7, 1.0)))
    m += [beam((-1.72, 0.08, z), (1.72, 0.08, z), 0.20, 0.16, "Oak", detail=1) for z in (-1.3, 0, 1.3)]
    for a, c in (((-1.6, -1.6), (1.6, -1.6)), ((1.6, -1.6), (1.6, 1.6)), ((1.6, 1.6), (-1.6, 1.6))):
        m += [beam((a[0], y, a[1]), (c[0], y, c[1]), 0.10, h, "Oak", (0, 1, 0), 1) for y, h in ((0.52, 0.16), (1.02, 0.14))]
    for x in (-1.6, 1.6):
        for z in (-1.6, 1.6):
            m += [beam((x, 0.1, z), (x, 1.15, z), 0.14, 0.14, "Dark", (0, 0, 1), 1), block(0.22, 0.10, 0.22, "Iron").move(x, 0.14, z), v.rope(np.linspace((x, 1.1, z), (x * 0.05, 4.5, z * 0.05), 12), 0.045).tint(0.9, 0.76, 0.55), v.hoop(0.10, 0.04).move(x, 1.18, z)]
    m += [v.hoop(0.24, 0.07).move(0, 4.62, 0), block(0.20, 0.34, 0.20, "Iron").move(0, 4.42, 0)]
    return k.finish(m, 8160, 0.5, soot=0.3)


MODELS = {
    "FooSpur": spur, "FooPillar": pillar, "FooBank0": lambda: bank(0), "FooBank1": lambda: bank(1),
    "FooTurn0": lambda: spun(0), "FooTurn1": lambda: spun(1), "FooHub": hub,
    "FooChar0": lambda: char(0), "FooChar1": lambda: char(1), "FooChar2": lambda: char(2), "FooUnder": lambda: under(7.0, 1.0, 8180), "FooBurnt": burnt,
    "FooRace0": lambda: race(0), "FooRace1": lambda: race(1), "FooWeir": weir, "FooRock": rock,
    "FooRing0": lambda: ring(0), "FooRing1": lambda: ring(1), "FooColumn": column, "FooKeystone": keystone, "FooBucket": bucket,
}

if __name__ == "__main__":
    k.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
