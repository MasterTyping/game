"""끝 층 "남탑 꼭대기"의 벽 위. 갈비와 테와 홍예틀, 마루, 안의 계단으로 드는 돌집, 거중기, 마감돌과 그 바구니다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/sum_crane.py -- game/assets/scans/sum_crane.glb [이름,이름]

- 갈비, 테, 홍예틀, 마루는 탑의 축이 원점이고 y 0이 마루다. 갈비와 홍예틀은 한 낯(45도)의 것이고 +x가 바깥이다.
- 돌집과 버팀목은 문지방의 가운데가 원점이고 +x가 안쪽으로 드는 쪽이다. 마감돌은 밑의 가운데가 원점이다.
- shortcut: 거중기와 돌은 자리와 크기만 맞춘 첫 모형이다. 갈래 A가 손맛을 보인 다음 짓는다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import gutter as g  # noqa: E402
import keep as k  # noqa: E402
import loft  # noqa: E402
import steeple  # noqa: E402
import village as v  # noqa: E402
from gutter import stone  # noqa: E402
from sum_ramp import HEMP, at  # noqa: E402
from village import beam, block, join  # noqa: E402

FAN, EDGE, INNER, COLLAR = (180.0, 310.0), 10.6, 5.0, 1.35  # `summit/crane.rs`의 마루
DOOR, DEEP = (1.3, 2.9), 2.6
vault = lambda r: -4.0 + 3.9 * (1 - ((r - 1.2) / 10.9) ** 2)  # 갈비의 등


def bent(points, w, h, slot, seed):
    """점들을 따라 쌓은 홍예돌."""
    m = []
    for p, q in zip(points, points[1:]):
        p, q = np.array(p, float), np.array(q, float)
        m.append(g.set_(stone(np.linalg.norm(q - p) - 0.015, h, w, 70, 0.04, 0.12, 6), (p + q) / 2, q - p))
    return m


def rib():
    r = np.linspace(12.3, 1.4, 11)
    m = bent([(q, vault(q) - 0.28, 0) for q in r], 0.62, 0.62, None, 0)
    m += [stone(1.1, 0.8, 1.3, 90, 0.06, 0.16, 8).move(12.0, -4.15, 0)]
    return steeple.done(join(m), 11600)


def ring():
    """갈비들이 모이는 테. 구멍의 위 반지름이 .95이고 아래가 .80이다. 둘레에 나무 받침틀이 섰다."""
    m = []
    for n in range(10):
        t = stone(0.52, 0.95, 2 * math.pi * 1.18 / 10 - 0.015, 80, 0.03, 0.10, 6)
        t.p[..., 2] *= 1 + 0.30 * t.p[..., 0]
        t.p[..., 0] += np.where(t.p[..., 0] < 0, (t.p[..., 1] - 0.47) * 0.16, 0)
        m.append(t.move(1.22, -0.48, 0).spin(36 * n))
    for n in range(8):
        a, c = 45 * n, 45 * n + 45
        m += [beam(at(1.55, a, -0.3), at(1.55, a, 0.92), 0.16, 0.16, "Oak", (1, 0, 0), 1)]
        m += [beam(at(1.55, a, y), at(1.55, c, y), 0.12, 0.10, "Oak", detail=1) for y in (0.45, 0.86)]
    return steeple.done(join(m), 11620)


def centre():
    """갈비 사이를 덮은 홍예틀의 널 한 낯. 그 밑의 서까래가 갈비를 받친다."""
    m, r = [], 12.2
    while r > 1.6:
        w = g.dice.uniform(0.36, 0.52)
        y, low = vault(r) - 0.10, vault(max(r - w, 1.3)) - vault(r)
        t = beam(at(r - w / 2, -22.7, y), at(r - w / 2, 22.7, y), w, 0.07, "Dark" if g.dice.random() < 0.45 else "Oak", (-low, w, 0) if low else (0, 1, 0)).tint(g.dice.uniform(0.55, 0.95))
        m.append(t)
        r -= w
    for a in (-11, 11):
        m += [beam(at(p, a, vault(p) - 0.28), at(q, a, vault(q) - 0.28), 0.24, 0.26, "Oak", detail=1) for p, q in zip(np.linspace(12, 1.6, 6), np.linspace(12, 1.6, 6)[1:])]
    for z in np.arange(-4.9, 4.95, 0.36):  # 벽의 끊긴 윗변까지 내려오는 널. 그 사이로 하늘이 새지 않는다
        low = g.dice.uniform(-7.6, -6.9)
        m.append(beam((11.55, low, z), (11.75, -3.95, z), 0.34, 0.07, "Dark", (1, 0, 0)).tint(g.dice.uniform(0.5, 0.9)))
    m.append(k.dark(0.08, 3.4, 9.6, 11.48, -5.6, 0, 0.08))
    shade = [at(p, a, vault(p) - 0.2) for p in (12.2, 9.0, 6.0, 3.0, 1.5) for a in (-22.6, 0, 22.6)]
    m.append(v.quads(shade, [(3 * i + j, 3 * i + j + 1, 3 * i + j + 4, 3 * i + j + 3) for i in range(4) for j in range(2)], "Dark", [(p[0], p[2]) for p in shade]).tint(0.12))
    return b.wooden(m, 11640)


def strut():
    """돌집의 문턱을 딛고 문을 막은 버팀목 둘과 가로 막대, 쐐기."""
    m = [beam((-2.3, 0.10, z), (0.02, 2.25, z), 0.24, 0.24, "Oak", detail=2) for z in (-0.55, 0.55)]
    m += [beam((-0.02, 2.2, -1.25), (-0.02, 2.2, 1.25), 0.22, 0.20, "Oak", detail=1), beam((-2.35, 0.06, -0.95), (-2.35, 0.06, 0.95), 0.24, 0.14, "Dark", detail=1)]
    m += [block(0.34, 0.12, 0.16, "Oak").spin(20, "z").move(-2.05, 0.10, z).tint(1.2, 1.05, 0.85) for z in (-0.55, 0.55)]
    return b.wooden(m, 11660)


def inside(x, z):
    """마루의 널이 깔린 데인지. 180~310도의 부채와, 테 둘레와, 비계가 벽을 넘어 드는 데다."""
    r, a = math.hypot(x, z), math.degrees(math.atan2(-z, x)) % 360
    return 1.5 < r < INNER or r < EDGE and FAN[0] <= a <= FAN[1] and r > 1.5 or EDGE - 0.3 <= r < 13.3 and 207 <= a <= 247


def deck():
    """받침목 위에 깐 마루 전부. 널은 들어서는 쪽(255도)을 가로질러 누웠다."""
    m, turn, u = [], math.radians(255 - 90), -13.4
    way = np.array((math.cos(turn), -math.sin(turn)))  # 널이 누운 쪽
    over = np.array((math.cos(turn + math.pi / 2), -math.sin(turn + math.pi / 2)))
    while u < 13.4:
        w = g.dice.uniform(0.30, 0.42)
        s = np.arange(-13.4, 13.4, 0.06)
        mid = [inside(*(over * (u + w / 2) + way * q)) for q in s]
        start = None
        for q, on in zip(s, mid + [False]):
            if on and start is None:
                start = q
            if start is not None and (not on or q - start > g.dice.uniform(2.6, 4.4)):
                a, c = over * (u + w / 2) + way * (start - 0.03), over * (u + w / 2) + way * (q - 0.01)
                y = -0.055 + g.dice.uniform(-0.014, 0.006)
                if q - start > 0.15:
                    m.append(beam((a[0], y, a[1]), (c[0], y, c[1]), w - 0.015, 0.10, "Dark" if g.dice.random() < 0.35 else "Oak").tint(g.dice.uniform(0.60, 1.0)))
                start = q if on else None
        u += w
    arc = lambda r, a0, a1, y: [beam(at(r, a, y), at(r, a + (a1 - a0) / n, y), 0.28, 0.30, "Oak", detail=1) for n in [max(1, round((a1 - a0) / 15))] for a in np.linspace(a0, a1, n + 1)[:-1]]
    m += arc(INNER - 0.15, 0, 360, -0.27) + arc(EDGE - 0.2, *FAN, -0.27) + arc(7.8, *FAN, -0.27)
    for a in np.arange(FAN[0] + 2, FAN[1], 18):  # 벽의 윗변을 딛고 마루의 끝을 진 버팀목
        m += [beam(at(11.9, a, -4.4), at(EDGE - 0.3, a, -0.35), 0.26, 0.26, "Oak", detail=1), beam(at(4.0, a, -0.45), at(EDGE, a, -0.45), 0.22, 0.24, "Oak", detail=1)]
    for a in range(0, 360, 45):
        m.append(beam(at(4.8, a + 22, vault(4.8) - 0.1), at(4.8, a + 22, -0.3), 0.22, 0.22, "Oak", (1, 0, 0), 1))
    for a in (207, 220, 234, 247):
        m.append(beam(at(12.4, a, -4.2), at(13.1, a, -0.2), 0.24, 0.24, "Oak", detail=1))
    return b.wooden(m, 11680)


def head():
    """안의 계단으로 드는 돌집. 세 벽과 슬레이트를 인 지붕이고 문 안은 어둡다. 계단이 꺾여 내려가므로 뒤가 막혔다."""
    half, tall = DOOR
    wide, seed = half + 0.6, 11700
    m = []
    for z, spin in ((wide, 0), (-wide, 180)):
        m += [q.spin(spin).move(DEEP / 2, 0, z) for q in k.ashlar(k.straight(DEEP), -4.2, tall + 0.9, seed, 0.05, (), (0.34, 0.6), (0.5, 1.2))]
    front = [(0.0 + wide, lambda y: half + 0.02, 0.0, tall)]
    for at_x, spin, hole in ((0, -90, front), (DEEP, 90, ())):
        m.append(loft.clad(k.straight(2 * wide), -0.4, lambda s: tall + 0.9, None, hole, (0.34, 0.6), (0.5, 1.1), (-0.02, 0.09)).spin(spin).move(at_x, 0, 0))
    m += [k.dark(0.10, tall + 1.3, 0.58, 0.14, tall / 2 + 0.2, s * (half + 0.30), 0.1) for s in (-1, 1)] + [k.dark(0.10, tall + 1.3, 2 * wide, DEEP - 0.14, tall / 2 + 0.2, 0, 0.1)]
    m += [stone(0.66, min(0.5, tall - y), 0.60, 60, 0.04, 0.12, 6).move(0.16, y + 0.25, s * (half + 0.29)) for y in np.arange(0.0, tall - 0.1, 0.5) for s in (-1, 1)]
    m += [stone(0.72, 0.62, 2 * wide + 0.3, 110, 0.05, 0.18, 8).move(0.16, tall + 0.31, 0), stone(0.9, 0.24, 2 * half + 0.4, 90, 0.05, 0.16, 7).move(0.2, -0.12, 0)]
    m += [k.dark(DEEP - 0.5, tall + 0.4, 0.2, DEEP / 2 + 0.3, tall / 2, s * (half + 0.05), 0.30) for s in (-1, 1)]
    m += [k.dark(0.2, tall + 0.4, 2 * half, DEEP - 0.3, tall / 2, 0, 0.16), k.dark(DEEP - 0.3, 0.2, 2 * half + 0.3, DEEP / 2 + 0.3, tall + 0.05, 0, 0.16)]
    for s in (-1, 1):  # 슬레이트 두 낯
        for n in range(5):
            t = (n + 0.5) / 5
            for x in np.arange(-0.30, DEEP + 0.3, 0.52):
                m.append(block(0.50, 0.04, 0.62, "Slate").spin(s * 34, "x").move(x + 0.26, tall + 0.95 + 1.35 * t, s * (wide + 0.35) * (1 - t)).tint(g.dice.uniform(0.6, 1.0)))
    gable = [(0, tall + 0.8, -wide), (0, tall + 0.8, wide), (0, tall + 2.2, 0)]
    for x, face in ((-0.02, (0, 1, 2)), (DEEP + 0.02, (1, 0, 2))):
        m.append(v.refine(v.quads([(x, p[1], p[2]) for p in gable], [face], "Rubble", [(0, 0), (2.4, 0), (1.2, 0.9)]), 0.5).tint(0.8, 0.7, 0.55))
    m.append(beam((-0.35, tall + 2.42, 0), (DEEP + 0.35, tall + 2.42, 0), 0.22, 0.16, "Slate"))
    return steeple.done(join(m), seed + 9, 0)


def mast():
    """거중기의 기둥. 밑은 벽의 윗변을 딛고, 비스듬한 버팀목 둘이 벽에 기대 선다."""
    m = [beam((0, -4.3, 0), (0, 7.9, 0), 0.56, 0.56, "Oak", (0, 0, 1), 2)]
    m += [beam((s * 2.4, -4.1, 0.1), (s * 0.2, 1.9, 0), 0.30, 0.30, "Oak", (0, 0, 1), 2) for s in (-1, 1)]
    m += [block(0.66, 0.16, 0.66, "Iron").move(0, y, 0) for y in (-0.6, 2.0, 4.6, 7.5)]
    m += [b.turned([(7.8, 0.0), (7.8, 0.42), (8.0, 0.42), (8.0, 0.16), (8.5, 0.14), (8.5, 0.0)], "Iron", 18)]
    return b.wooden(m, 11760)


def arm():
    """기둥의 꼭대기에서 도는 팔. +x로 12.4까지 뻗고 뒤로 추를 단다. 팔 끝의 도르래가 (12.4, 0, 0)이다."""
    m = [beam((-3.3, 0.35, z), (12.7, 0.30, z), 0.24, 0.34, "Oak", detail=2) for z in (-0.28, 0.28)]
    m += [beam((0, 0.1, 0), (0, 2.5, 0), 0.34, 0.34, "Oak", (0, 0, 1), 1)] + [block(0.12, 0.40, 0.84, "Iron").move(x, 0.32, 0) for x in (-3.1, 0.5, 4.5, 8.5, 12.1)]
    m += [g.rod((0, 2.42, z), (x, 0.5, z), 0.028) for x in (6.2, 11.9, -3.1) for z in (-0.28, 0.28)]
    m.append(g.lathe([(-0.10, 0.0), (-0.10, 0.34), (-0.05, 0.35), (0.0, 0.28), (0.05, 0.35), (0.10, 0.34), (0.10, 0.0)], "Brass", 24).move(12.4, 0.16, 0))
    return b.wooden(m, 11780)


def winch():
    """물레의 통과 두 손잡이. 굴대가 x이고 원점이 그 가운데다. 받침은 게임이 들보로 세운다."""
    m = [g.lathe([(-0.62, 0.0), (-0.62, 0.40), (-0.56, 0.40), (-0.56, 0.24), (0.56, 0.24), (0.56, 0.40), (0.62, 0.40), (0.62, 0.0)], "Oak", 20).spin(90)]
    m += [g.rod((-1.0, 0, 0), (1.0, 0, 0), 0.05)]
    for s in (-1, 1):
        m += [g.rod((s * 0.98, 0, 0), (s * 0.98, s * 0.46, 0), 0.035), g.rod((s * 0.96, s * 0.44, 0), (s * 1.28, s * 0.44, 0), 0.045, "Oak")]
    m += [v.rope([(x, 0.275 * math.cos(q), 0.275 * math.sin(q)) for x, q in zip(np.linspace(-0.5, 0.45, 120), np.linspace(0, 2 * math.pi * 14, 120))], 0.032).tint(*HEMP)]
    return b.oiled(v.refine(join(m), 0.25), 11800, 0.4)


def pawl():
    """물레의 톱니바퀴. 굴대가 x다."""
    m = [g.lathe([(-0.05, 0.0), (-0.05, 0.42), (0.05, 0.42), (0.05, 0.0)], "Iron", 28).spin(90)]
    m += [block(0.09, 0.12, 0.10, "Iron").spin(24, "x").move(0, 0.45, 0).spin(a, "x") for a in np.arange(0, 360, 22.5)]
    return b.oiled(v.refine(join(m), 0.25), 11820, 0.6)


def weight():
    """팔 뒤의 추. 막돌을 채우고 쇠테를 두른 참나무 궤다. 매단 고리가 원점이다."""
    m = [beam((x, -0.72, z), (x, -1.9, z), 0.14, 0.14, "Oak", (1, 0, 0)) for x in (-0.6, 0.6) for z in (-0.5, 0.5)]
    m += [beam((-0.68, y, s * 0.52), (0.68, y, s * 0.52), 0.24, 0.07, "Oak", (0, 0, 1)).tint(g.dice.uniform(0.6, 1)) for y in np.arange(-1.78, -0.7, 0.25) for s in (-1, 1)]
    m += [beam((s * 0.66, y, -0.5), (s * 0.66, y, 0.5), 0.24, 0.07, "Oak", (1, 0, 0)).tint(g.dice.uniform(0.6, 1)) for y in np.arange(-1.78, -0.7, 0.25) for s in (-1, 1)]
    m += [block(1.46, 0.08, 1.16, "Iron").move(0, y, 0) for y in (-1.86, -1.25)] + [v.heap(14, 0.5, 0.25, "Rubble", (0.2, 0.36)).move(0, -0.85, 0)]
    m += [g.rod((x, -0.75, z), (0, -0.02, 0), 0.025) for x in (-0.6, 0.6) for z in (-0.5, 0.5)]
    return b.wooden(m, 11840)


def keystone():
    """마감돌. 위가 넓은 여덟모 쐐기다. 낯마다 정 자국이 가지런하고 허리에 얕은 띠를 둘렀다."""
    m = g.lathe([(0.0, 0.0), (0.0, 0.76), (0.05, 0.79), (0.56, 0.845), (0.58, 0.815), (0.72, 0.83), (0.74, 0.866), (1.25, 0.925), (1.3, 0.90), (1.3, 0.0)], "Hewn", 8).spin(-90, "x")
    m = g.skinned(v.refine(m, 0.16), "Hewn")
    m.p += 0.010 * g.solid_noise(m.p, 2.4, 11860)[..., None] * m.n
    m = g.aged(m, 11861, moss=0.1, far=0.6, rays=12, dark=0.35, streak=0.25).tint(1.30, 1.16, 0.94)
    m.c = np.clip(m.c, 0, 1)
    return m


def basket():
    """돌을 옆으로 안은 밧줄 바구니. 밑이 트여 있어 돌을 두고 위로 벗겨진다. 네 줄이 (0, 2.5, 0)의 고리에 모인다."""
    ring_ = lambda y, r: v.rope([(r * math.cos(q), y, r * math.sin(q)) for q in np.linspace(0, 2 * math.pi, 40)[:-1]], 0.035, True)
    m = [ring_(0.12, 0.86), ring_(0.55, 0.90), ring_(1.0, 0.94)]
    for q in np.arange(8) * math.pi / 4:
        c, s = math.cos(q), math.sin(q)
        m.append(v.rope([(0.86 * c, 0.10, 0.86 * s), (0.95 * c, 1.02, 0.95 * s), (0.45 * c, 1.9, 0.45 * s), (0.02 * c, 2.5, 0.02 * s)], 0.028))
    m = [q.tint(*HEMP) for q in m] + [v.hoop(0.10, 0.04).move(0, 2.55, 0)]
    return g.shaded(join(m), far=0.5, rays=8, dark=0.4)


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
    "SumRib": rib, "SumRing": ring, "SumCentre": centre, "SumStrut": strut, "SumDeck": deck, "SumHead": head,
    "SumMast": mast, "SumArm": arm, "SumWinch": winch, "SumPawl": pawl, "SumWeight": weight,
    "SumStone": keystone, "SumBasket": basket, "SumShed": shed, "SumCage": cage,
}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
