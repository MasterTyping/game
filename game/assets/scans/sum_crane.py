"""끝 층 "남탑 꼭대기"의 벽 위. 갈비와 테와 홍예틀, 마루, 안의 계단으로 드는 돌집, 거중기, 마감돌과 그 바구니다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/sum_crane.py -- game/assets/scans/sum_crane.glb [이름,이름]

- 갈비, 테, 홍예틀, 마루는 탑의 축이 원점이고 y 0이 마루다. 갈비와 홍예틀은 한 낯(45도)의 것이고 +x가 바깥이다.
- 돌집과 버팀목은 문지방의 가운데가 원점이고 +x가 안쪽으로 드는 쪽이다. 마감돌은 밑의 가운데가 원점이다.
- 물레의 틀, 통, 손잡이는 통의 굴대 바로 밑 마루가 원점이고 굴대가 x, 사람이 서는 쪽이 +z다. 도는 것(통, 손잡이)만 굴대의 가운데가 원점이다.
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
from steeple import RUST  # noqa: E402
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
    """갈비들이 모이는 테. 구멍의 위 반지름이 .88이고 아래가 .73이라 마감돌의 귀를 문다. 둘레에 나무 받침틀이 섰다."""
    m = []
    for n in range(10):
        t = stone(0.59, 0.95, 2 * math.pi * 1.18 / 10 - 0.015, 80, 0.03, 0.10, 6)
        t.p[..., 2] *= 1 + 0.30 * t.p[..., 0]
        t.p[..., 0] += np.where(t.p[..., 0] < 0, (t.p[..., 1] - 0.47) * 0.16, 0)
        m.append(t.move(1.185, -0.48, 0).spin(36 * n))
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


PALE, WORN = (1.0, 0.97, 0.90), (0.93, 0.86, 0.74)


def board(a, c, w, y=-0.055, slot=None):
    """마루의 널 한 장. 오래된 것은 볕에 바래 희끗하고, 몇은 젖어 검고, 몇은 나중에 갈아 끼워 누렇다."""
    luck = g.dice.random()
    kind = slot or ("Dark" if luck < 0.16 else "Oak")
    tone = np.array((1.0, 0.98, 0.93)) * g.dice.uniform(0.70, 1.0) if luck > 0.07 else np.array((1.0, 0.86, 0.62))
    m = [beam((a[0], y, a[1]), (c[0], y, c[1]), w - 0.016, 0.10, kind).tint(*tone)]
    way = np.array(c) - np.array(a)
    long = np.linalg.norm(way)
    way /= max(long, 1e-6)
    over = np.array((-way[1], way[0]))
    for near in ((0.10, long - 0.10) if long > 1.2 else (0.10,)):  # 널 끝마다 못 둘. 녹이 번졌다
        for side in (-0.28, 0.28):
            q = np.array(a) + way * near + over * side * w
            m.append(dab(q, 0.013, y + 0.0535, "Iron", (0.55, 0.42, 0.34)))
    return m


def dab(q, r, y, slot, tone):
    """널에 얹힌 네모난 점."""
    return v.quads([(q[0] - r, y, q[1] - r), (q[0] - r, y, q[1] + r), (q[0] + r, y, q[1] + r), (q[0] + r, y, q[1] - r)], [(0, 1, 2, 3)], slot, [(0.1, 0.1), (0.1, 0.12), (0.12, 0.12), (0.12, 0.1)]).tint(*tone)


def chalk(points, w=0.026, y=0.012, wear=0.16, tone=PALE):
    """널에 그은 횟줄. 밟힌 데는 지워졌다."""
    m = []
    points = np.asarray(points, float)
    for p, q in zip(points, points[1:]):
        n = max(1, round(np.linalg.norm(q - p) / 0.13))
        for k in range(n):
            if g.dice.random() < wear:
                continue
            a, c = p + (q - p) * k / n, p + (q - p) * (k + 0.96) / n
            side = np.array((-(c - a)[1], (c - a)[0])) / max(np.linalg.norm(c - a), 1e-6) * w / 2 * g.dice.uniform(0.6, 1.1)
            m.append(v.quads([(a[0] - side[0], y, a[1] - side[1]), (a[0] + side[0], y, a[1] + side[1]), (c[0] + side[0], y, c[1] + side[1]), (c[0] - side[0], y, c[1] - side[1])], [(0, 1, 2, 3)], "Hewn", [(0.2, 0.2), (0.2, 0.25), (0.3, 0.25), (0.3, 0.2)]).tint(*(np.array(tone) * g.dice.uniform(0.72, 1.0))))
    return m


def drawing(r, a):
    """마감돌을 깎기 전에 널에 제 크기로 그어 본 그림: 위와 아래의 두 여덟모, 둘러 그은 원, 가운데를 지나는 줄. 곁에 테의 돌 둘도 그었다."""
    x, _, z = at(r, a)
    ring_ = lambda q, n, turn=0.0: [(x + q * math.cos(turn + 2 * math.pi * k / n), z + q * math.sin(turn + 2 * math.pi * k / n)) for k in range(n + 1)]
    m = chalk(ring_(0.925, 8, 0.39)) + chalk(ring_(0.76, 8, 0.39), 0.018) + chalk(ring_(1.02, 40), 0.014, wear=0.3)
    for k in range(4):
        q = 0.39 + math.pi / 4 * k
        m += chalk([(x - 1.25 * math.cos(q), z - 1.25 * math.sin(q)), (x + 1.25 * math.cos(q), z + 1.25 * math.sin(q))], 0.011, wear=0.34)
    for k in (2, 3, 4):
        q = 0.39 + math.pi / 4 * k
        side = [(x + p * math.cos(w), z + p * math.sin(w)) for p, w in ((1.06, q + 0.03), (1.72, q + 0.03), (1.72, q + 0.755), (1.06, q + 0.755), (1.06, q + 0.03))]
        m += chalk(side, 0.018, wear=0.28)
    return m


def spun(m, x, z, turn):
    return [q.spin(turn).move(x, 0, z) for q in m]


def trough():
    """그날 밤 그대로 굳은 회반죽 통과 거기 꽂힌 흙손."""
    m = [beam((-0.52, 0.17, s * 0.27), (0.52, 0.17, s * 0.27), 0.05, 0.30, "Oak") for s in (-1, 1)] + [beam((s * 0.52, 0.17, -0.27), (s * 0.52, 0.17, 0.27), 0.05, 0.30, "Oak") for s in (-1, 1)]
    m += [beam((-0.5, 0.05, 0), (0.5, 0.05, 0), 0.52, 0.05, "Dark"), stone(0.98, 0.16, 0.48, 60, 0.05, 0.10, 6).move(0, 0.17, 0).tint(*PALE)]
    m += [g.rod((0.16, 0.24, 0.05), (0.27, 0.43, 0.11), 0.016, "Oak"), block(0.20, 0.008, 0.10, "Iron").spin(50, "z").move(0.10, 0.20, 0.03)]
    return m


def tools():
    """쓰다 놓은 연장: 나무메, 정 셋, 곱자, 끈 사리."""
    m = [g.lathe([(0, 0), (0, 0.075), (0.15, 0.085), (0.15, 0)], "Oak", 10).move(0, 0.085, 0), g.rod((0, 0.085, 0.14), (0.05, 0.07, 0.42), 0.016, "Oak")]
    m += [g.rod((-0.22 - 0.07 * k, 0.022, 0.02 * k), (-0.18 - 0.07 * k, 0.018, 0.24 + 0.03 * k), 0.013) for k in range(3)]
    m += [beam((0.24, 0.015, -0.10), (0.24, 0.015, 0.36), 0.045, 0.014, "Dark"), beam((0.24, 0.015, 0.34), (0.52, 0.015, 0.34), 0.045, 0.014, "Dark")]
    return m


def coil_():
    """마루에 사려 둔 줄."""
    return [v.rope([((0.24 + 0.05 * math.sin(3 * q)) * math.cos(q), 0.04 + 0.062 * q / 6.283, (0.24 + 0.05 * math.sin(3 * q)) * math.sin(q)) for q in np.linspace(0, 4 * 2 * math.pi, 90)], 0.032).tint(*HEMP)]


def deck():
    """받침목 위에 깐 마루 전부. 널은 들어서는 쪽(255도)을 가로질러 누웠고, 비계에서 넘어오는 부챗살 널과는 문턱 들보로 갈린다."""
    m, turn, u = [], math.radians(255 - 90), -13.4
    way = np.array((math.cos(turn), -math.sin(turn)))  # 널이 누운 쪽
    over = np.array((math.cos(turn + math.pi / 2), -math.sin(turn + math.pi / 2)))
    while u < 13.4:
        w = g.dice.choice((0.20, 0.27, 0.34, 0.42)) * g.dice.uniform(0.92, 1.08)
        s = np.arange(-13.4, 13.4, 0.06)
        mid = [inside(*(over * (u + w / 2) + way * q)) for q in s]
        start, most = None, g.dice.uniform(1.6, 4.8)
        for q, on in zip(s, mid + [False]):
            if on and start is None:
                start = q
            if start is not None and (not on or q - start > most):
                a, c = over * (u + w / 2) + way * (start - 0.03), over * (u + w / 2) + way * (q - 0.01)
                if q - start > 0.15:
                    m += board(a, c, w, -0.055 + g.dice.uniform(-0.016, 0.004))
                start, most = q if on else None, g.dice.uniform(1.6, 4.8)
        u += w
    # 썩은 데를 덮은 널들. 비계처럼 그때그때 덧댔다.
    for r, a, n, long, lean in ((8.9, 268, 3, 1.5, 62), (6.4, 224, 4, 1.3, 74), (4.4, 300, 2, 1.7, 20), (9.3, 231, 2, 1.9, 12), (3.9, 150, 3, 1.2, 80), (8.2, 302, 2, 1.2, 50)):
        x, _, z = at(r, a)
        q = math.radians(lean)
        d, e = np.array((math.cos(q), math.sin(q))), np.array((-math.sin(q), math.cos(q)))
        for k in range(n):
            p = np.array((x, z)) + e * (k - (n - 1) / 2) * 0.27 + d * g.dice.uniform(-0.12, 0.12)
            m += board(p - d * long / 2, p + d * long / 2, 0.26, -0.036, "Oak")
    # 부챗살 널과 만나는 이음을 누른 문턱. 부채의 끝을 따라 휜다.
    for a in np.arange(207, 309, 5.1):
        m.append(beam(at(EDGE - 0.36, a - 0.1, -0.012), at(EDGE - 0.36, min(a + 5.2, 310), -0.012), 0.30, 0.09, "Oak").tint(0.96, 0.90, 0.80))
        m.append(beam(at(EDGE - 0.56, a, 0.028), at(EDGE - 0.16, a, 0.028), 0.05, 0.012, "Iron", (0, 1, 0)))
    m += drawing(6.9, 251)
    # 그날 밤 놓아둔 것들. 길과 물레에서 비켜 있다.
    for thing, r, a, lean in ((trough(), 3.95, 112, 30), (tools(), 3.7, 133, 200), (coil_(), 4.2, 42, 0), (tools(), 7.5, 263, 70), (coil_(), 9.5, 300, 0)):
        x, _, z = at(r, a)
        m += spun(thing, x, z, lean)
    for k, (w, r, a) in enumerate(((0.62, 4.1, 84), (0.46, 4.3, 73), (0.36, 3.7, 78))):  # 테를 맞추고 남은 돌
        x, _, z = at(r, a)
        m.append(stone(w, w * 0.62, w * 0.8, 60, 0.03, 0.10, 6).spin(37 * k).move(x, w * 0.31, z).tint(1.0, 0.93, 0.80))
    arc = lambda r, a0, a1, y: [beam(at(r, a, y), at(r, a + (a1 - a0) / n, y), 0.28, 0.30, "Oak", detail=1) for n in [max(1, round((a1 - a0) / 15))] for a in np.linspace(a0, a1, n + 1)[:-1]]
    m += arc(INNER - 0.15, 0, 360, -0.27) + arc(EDGE - 0.2, *FAN, -0.27) + arc(7.8, *FAN, -0.27)
    for a in np.arange(FAN[0] + 2, FAN[1], 18):  # 벽의 윗변을 딛고 마루의 끝을 진 버팀목
        m += [beam(at(11.9, a, -4.4), at(EDGE - 0.3, a, -0.35), 0.26, 0.26, "Oak", detail=1), beam(at(4.0, a, -0.45), at(EDGE, a, -0.45), 0.22, 0.24, "Oak", detail=1)]
    for a in range(0, 360, 45):
        m.append(beam(at(4.8, a + 22, vault(4.8) - 0.1), at(4.8, a + 22, -0.3), 0.22, 0.22, "Oak", (1, 0, 0), 1))
    for a in (207, 220, 234, 247):
        m.append(beam(at(12.4, a, -4.2), at(13.1, a, -0.2), 0.24, 0.24, "Oak", detail=1))
    m = g.aged(v.refine(join(m), 0.9), 11680, moss=0.12, far=0.5, rays=12, dark=0.45, streak=0.15)
    # 물레와 테 사이를 오간 발길이 널을 닦아 놓았다.
    top = m.n[..., 1] > 0.8
    r, q = np.hypot(m.p[..., 0], m.p[..., 2]), g.solid_noise(m.p, 0.55, 11682) + 0.5 * g.solid_noise(m.p, 1.9, 11683)
    g.blend(m, top * v.ease(0.05, 0.9, q) * 0.5, (0.72, 0.70, 0.62))
    g.blend(m, top * v.ease(0.15, 0.9, -q) * 0.35 * (r < 10), (1.14, 1.10, 1.02))
    m.c = np.clip(m.c, 0, 1)
    return m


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
    gable = [(0, tall + 0.84, -wide - 0.35), (0, tall + 0.84, wide + 0.35), (0, tall + 2.32, 0)]  # 슬레이트의 밑까지 막는다
    for x, face in ((-0.02, (0, 1, 2)), (DEEP + 0.02, (1, 0, 2))):
        m.append(v.refine(v.quads([(x, p[1], p[2]) for p in gable], [face], "Rubble", [(0, 0), (2.4, 0), (1.2, 0.9)]), 0.5).tint(0.8, 0.7, 0.55))
    m.append(beam((-0.35, tall + 2.42, 0), (DEEP + 0.35, tall + 2.42, 0), 0.22, 0.16, "Slate"))
    # 문설주에 해마다 하나씩 그은 일곱 금.
    m += [block(0.012, 0.24 + 0.03 * math.sin(3 * k), 0.022, "Hewn").spin(6 * math.sin(2.3 * k), "x").move(-0.19, 1.45, -half - 0.10 - 0.072 * k).tint(1.0, 0.96, 0.86) for k in range(7)]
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
    # 팔을 돌리는 줄이 감긴 누운 바퀴. 기둥의 목에서 팔과 함께 돈다.
    m += [b.turned([(-0.26, 0.60), (-0.26, 0.80), (-0.20, 0.80), (-0.17, 0.72), (-0.11, 0.72), (-0.08, 0.80), (-0.02, 0.80), (-0.02, 0.60), (-0.26, 0.60)], "Oak", 28)]
    m += [beam((0.74 * math.cos(q), -0.14, 0.74 * math.sin(q)), (-0.74 * math.cos(q), -0.14, -0.74 * math.sin(q)), 0.12, 0.10, "Dark") for q in (0.4, 0.4 + math.pi / 2)]
    m += [v.rope([(0.745 * math.cos(q), -0.14, 0.745 * math.sin(q)) for q in np.linspace(0, 2 * math.pi, 40)[:-1]], 0.03, True).tint(*HEMP)]
    return b.wooden(m, 11780)


AXLE, HAND = 0.95, (0.71, 0.90)  # 통의 굴대의 높이, 손잡이의 굴대의 z와 높이
THROW, SIDE = 0.16, 0.62  # 손잡이의 팔, 두 볼까지의 반폭
TURNS, PITCH, COIL = 8, 0.096, 0.215  # 통에 감기는 줄


def toothed(r, n, x, wide=0.07, saw=0.0):
    """쇠톱니바퀴. 굴대가 x이고, 살 여섯이 테를 문다. `saw`는 한쪽으로 누운 역톱니다."""
    m = [g.lathe([(-wide / 2, r * 0.80), (-wide / 2, r), (wide / 2, r), (wide / 2, r * 0.80), (-wide / 2, r * 0.80)], "Iron", 32).spin(90), g.lathe([(-wide * 0.8, 0), (-wide * 0.8, r * 0.22), (wide * 0.8, r * 0.22), (wide * 0.8, 0)], "Iron", 14).spin(90)]
    m += [beam((0, r * 0.18 * math.cos(q), r * 0.18 * math.sin(q)), (0, r * 0.86 * math.cos(q), r * 0.86 * math.sin(q)), r * 0.13, wide * 0.55, "Iron", (1, 0, 0)) for q in np.arange(6) * math.pi / 3]
    for k in range(n):
        m.append(block(wide, 0.060, math.tau * r / n * 0.52, "Iron").spin(saw, "x").move(0, r + 0.022, 0).spin(360 * k / n, "x"))
    return [q.move(x, 0, 0) for q in m]


def barrel(r, x0, x1, slot="Oak"):
    """널쪽을 둘러 쇠테로 죈 통. 널 사이의 골이 도는 것을 보여 준다."""
    m = [beam((x0, r * math.cos(q), r * math.sin(q)), (x1, r * math.cos(q), r * math.sin(q)), math.tau * r / 10 * 0.93, 0.05, slot if k % 3 else "Dark", (0, math.cos(q), math.sin(q))) for k, q in enumerate(np.arange(10) * math.tau / 10)]
    return m + [g.lathe([(x0, 0), (x0, r), (x1, r), (x1, 0)], "Dark", 12).spin(90).tint(0.4)] + [g.lathe([(x - 0.03, r + 0.01), (x - 0.03, r + 0.035), (x + 0.03, r + 0.035), (x + 0.03, r + 0.01)], "Iron", 20).spin(90) for x in (x0 + 0.03, x1 - 0.03)]


def flange(r, x):
    return [g.lathe([(-0.03, 0), (-0.03, r), (0.03, r), (0.03, 0)], "Oak", 24).spin(90).move(x, 0, 0), g.lathe([(-0.035, r - 0.05), (-0.035, r + 0.008), (0.035, r + 0.008), (0.035, r - 0.05)], "Iron", 24).spin(90).move(x, 0, 0)]


def winch():
    """1P의 물레의 통. 큰 톱니가 손잡이의 작은 톱니에 물리고, 반대쪽의 역톱니를 멈춤쇠가 문다. 감긴 줄은 `SumCoil`로 놓는다."""
    m = barrel(0.165, -0.42, 0.40) + flange(0.33, -0.43) + flange(0.33, 0.41) + toothed(0.445, 32, 0.50) + toothed(0.27, 16, -0.50, 0.05, 34)
    m += [g.rod((-0.74, 0, 0), (0.74, 0, 0), 0.042)]
    return b.oiled(v.refine(join(m), 0.25), 11800, 0.35)


def spool():
    """2P의 물레의 통. 헌 수레바퀴를 꿰어 줄바퀴로 쓴다."""
    m = barrel(0.165, -0.38, 0.46, "Dark") + flange(0.27, 0.47) + flange(0.27, -0.39)
    wheel = [g.lathe([(-0.045, 0.47), (-0.045, 0.55), (-0.015, 0.53), (0.015, 0.53), (0.045, 0.55), (0.045, 0.47), (-0.045, 0.47)], "Oak", 30).spin(90), g.lathe([(-0.10, 0), (-0.10, 0.09), (0.10, 0.09), (0.10, 0)], "Oak", 14).spin(90)]
    for k in range(10):
        if k != 7:  # 살 하나는 부러져 새것을 댔다
            wheel.append(beam((0, 0.07 * math.cos(k * 0.628), 0.07 * math.sin(k * 0.628)), (0, 0.49 * math.cos(k * 0.628), 0.49 * math.sin(k * 0.628)), 0.045, 0.05, "Oak", (1, 0, 0)))
    wheel.append(beam((0.03, 0.05 * math.cos(4.4), 0.05 * math.sin(4.4)), (0.03, 0.50 * math.cos(4.4), 0.50 * math.sin(4.4)), 0.07, 0.04, "Oak", (1, 0, 0)).tint(1.0, 0.86, 0.6))
    m += [q.move(-0.50, 0, 0) for q in wheel] + [g.rod((-0.74, 0, 0), (0.74, 0, 0), 0.042, "Iron")]
    return b.oiled(v.refine(join(m), 0.25), 11810, 0.3)


def handle(m, seed):
    """ㄷ자로 꺾인 쇠 굴대. 꺾인 데에 나무 손잡이를 끼웠다. 굴대의 가운데가 원점이고 손잡이는 +y로 `THROW`만큼 나가 있다."""
    m += [g.rod((-0.72, 0, 0), (-0.25, 0, 0), 0.024), g.rod((0.25, 0, 0), (0.72, 0, 0), 0.024)]
    m += [beam((s * 0.25, -0.03, 0), (s * 0.25, THROW + 0.03, 0), 0.05, 0.03, "Iron", (1, 0, 0)) for s in (-1, 1)]
    m += [g.rod((-0.25, THROW, 0), (0.25, THROW, 0), 0.014), g.rod((-0.215, THROW, 0), (0.215, THROW, 0), 0.025, "Oak").tint(1.0, 0.84, 0.62)]
    return b.oiled(v.refine(join(m), 0.25), seed, 0.35)


def crank():
    """1P의 손잡이. 작은 톱니가 통의 큰 톱니를 돌린다."""
    return handle(toothed(0.21, 16, 0.50), 11812)


def reel():
    """2P의 손잡이. 줄바퀴가 수레바퀴에 걸린 줄을 돌린다."""
    return handle([g.lathe([(-0.05, 0), (-0.05, 0.27), (-0.015, 0.25), (0.015, 0.25), (0.05, 0.27), (0.05, 0)], "Oak", 22).spin(90).move(-0.50, 0, 0), block(0.11, 0.06, 0.40, "Dark").move(-0.50, 0, 0)], 11814)


def crab():
    """1P의 물레의 틀. 두 볼을 참나무로 짜고 쇠로 물렸다. 앞의 높은 두 기둥 사이에 그렝이의 도르래를 걸 쇠걸이가 비어 있다."""
    (z, y), m = HAND, []
    for s in (-1, 1):
        x = s * (SIDE + 0.03)
        m += [beam((x, 0.09, -0.80), (x, 0.09, 0.92), 0.15, 0.17, "Oak", detail=1), beam((x, 0.16, 0), (x, AXLE + 0.28, 0), 0.15, 0.15, "Oak", (1, 0, 0), 1)]
        m += [beam((x, 0.14, -0.72), (x, AXLE + 0.16, -0.06), 0.11, 0.12, "Oak", (1, 0, 0), 1), beam((x, AXLE + 0.19, -0.06), (x, y + 0.17, z + 0.10), 0.11, 0.10, "Oak", detail=1)]
        m += [beam((x, 0.16, z), (x, y + 0.14, z), 0.12, 0.12, "Oak", (1, 0, 0), 1), beam((x * 1.02, 0.2, 0.40), (x * 1.02, 2.06, 0.40), 0.11, 0.12, "Oak", (1, 0, 0), 1)]
        m += [block(0.19, 0.12, 0.17, "Iron").move(x, AXLE, 0), block(0.16, 0.10, 0.14, "Iron").move(x, y, z)]
        m += [block(0.17, 0.05, 0.17, "Iron").move(x, 0.30, 0), block(0.13, 0.05, 0.14, "Iron").move(x * 1.02, 1.17, 0.40)]
    m += [beam((-0.80, 2.02, 0.40), (0.80, 2.02, 0.40), 0.13, 0.14, "Oak", detail=1), beam((-0.72, 0.09, -0.70), (0.72, 0.09, -0.70), 0.13, 0.13, "Oak", detail=1), beam((-0.72, 0.07, 0.30), (0.72, 0.07, 0.30), 0.11, 0.10, "Oak", detail=1)]
    # 빈 걸이. 그렝이의 도르래가 여기 걸린다.
    m += [block(0.07, 0.19, 0.17, "Iron").move(0, 2.02, 0.40), v.hoop(0.055, 0.022).spin(90).move(0, 1.89, 0.40)]
    # 팔을 돌리는 줄이 내려와 도는 작은 바퀴.
    m += [g.lathe([(-0.03, 0), (-0.03, 0.13), (0, 0.10), (0.03, 0.13), (0.03, 0)], "Brass", 18).spin(90).move(-0.78, 1.17, 0), g.rod((-0.85, 1.17, 0), (-0.60, 1.17, 0), 0.02)]
    return b.wooden(m, 11830)


def log(a, c, r):
    """옹이 지고 조금 굽은 통나무."""
    a, c = np.array(a, float), np.array(c, float)
    long, bend = np.linalg.norm(c - a), g.dice.uniform(0, 6.3)
    m = v.refine(g.lathe([(0, 0)] + [(long * t, r * (1.08 - 0.16 * t)) for t in np.linspace(0, 1, 7)] + [(long, 0)], "Dark", 9), 0.3)
    m.p[..., 0] += 0.25 * r * np.sin(m.p[..., 2] * 2.2 + bend)
    m.p += 0.12 * r * g.solid_noise(m.p, 6.0, int(g.dice.integers(9999)))[..., None] * m.n
    return m.turn(np.roll(v.basis(c - a, (0.01, 0.02, 1)), 1, 1), a).tint(1.0, 0.93, 0.82)


def trestle():
    """2P의 물레의 틀. 통나무를 가위로 엇대어 줄로 동여맸다. 급할 때 있는 것으로 맞춘 물건이다."""
    (z, y), m, seed = HAND, [], 11835
    for s in (-1, 1):
        x = s * (SIDE + 0.05)
        m += [log((x - 0.05, 0.0, -0.62), (x - 0.05, 1.22, 0.36), 0.065), log((x + 0.05, 0.0, 0.60), (x + 0.05, 1.22, -0.36), 0.065)]
        m += [log((x, 0.0, z + 0.16), (x, y + 0.16, z - 0.03), 0.055), log((x, 0.42, -0.34), (x, 0.50, z + 0.06), 0.045)]
        m += [v.rope([(x + 0.10 * math.cos(q), 0.60 + 0.05 * math.sin(2 * q) + 0.012 * q, 0.10 * math.sin(q)) for q in np.linspace(0, 6 * math.pi, 46)], 0.019).tint(*HEMP)]
        m += [v.rope([(x + 0.075 * math.cos(q), y - 0.09 + 0.010 * q, z + 0.075 * math.sin(q)) for q in np.linspace(0, 5 * math.pi, 36)], 0.016).tint(*HEMP)]
        m += [block(0.16, 0.05, 0.20, "Oak").move(x, AXLE - 0.05, 0), block(0.13, 0.05, 0.15, "Oak").move(x, y - 0.035, z)]
    m += [log((-0.85, 0.44, -0.30), (0.85, 0.44, -0.30), 0.05), log((-0.85, 0.30, 0.40), (0.85, 0.30, 0.40), 0.045)]
    for r0, r1 in ((0.55, 0.265), (-0.55, -0.265)):  # 두 바퀴에 걸린 줄
        m.append(v.rope([(-0.50, AXLE + r0, 0.02), (-0.50, y + r1, z - 0.01)], 0.017).tint(*HEMP))
    # 줄을 사람의 머리 위로 넘기는 가위다리. 꼭대기에서 엇대어 동여매고 작은 바퀴를 달았다.
    for s in (-1, 1):
        m += [log((s * 0.98, 0.0, -0.74), (-s * 0.11, 3.72, -0.40), 0.058), log((s * 0.66, 1.12, -0.26), (s * 0.64, 1.16, -0.70), 0.035)]
        m += [v.rope([(s * 0.645 + 0.075 * math.cos(q), 1.10 + 0.008 * q, -0.625 + 0.075 * math.sin(q)) for q in np.linspace(0, 5 * math.pi, 36)], 0.016).tint(*HEMP)]
    m += [v.rope([(0.13 * math.cos(q), 3.30 + 0.010 * q, -0.43 + 0.10 * math.sin(q)) for q in np.linspace(0, 6 * math.pi, 46)], 0.019).tint(*HEMP), v.rope([(0.03, 3.33, -0.42), (0, 3.17, -0.42)], 0.019).tint(*HEMP)]
    m += [g.lathe([(-0.035, 0), (-0.035, 0.13), (0, 0.10), (0.035, 0.13), (0.035, 0)], "Brass", 18).spin(90).move(0, 3.02, -0.42), g.rod((-0.07, 3.02, -0.42), (0.07, 3.02, -0.42), 0.02)]
    m += [beam((q, 2.99, -0.42), (q, 3.20, -0.42), 0.05, 0.02, "Iron", (1, 0, 0)) for q in (-0.055, 0.055)] + [block(0.15, 0.04, 0.06, "Iron").move(0, 3.19, -0.42)]
    m.append(v.heap(9, 0.24, 0.16, "Rubble", (0.16, 0.30)).move(0, 0.0, -0.62))  # 들리지 않게 누른 돌
    return b.wooden(m, seed)


def coil():
    """통에 감긴 줄 한 바퀴. 다음 바퀴에 이어지도록 `PITCH`만큼 비스듬하다."""
    return g.shaded(v.rope([(PITCH * q / math.tau, COIL * math.cos(q), COIL * math.sin(q)) for q in np.linspace(0, math.tau, 30)], 0.043).tint(*HEMP), far=0.2, rays=8, dark=0.5)


def pawl():
    """역톱니를 무는 멈춤쇠. 제 못이 원점이고 톱니 쪽(-z)으로 뻗었다."""
    m = [beam((0, 0, 0.02), (0, -0.045, -0.25), 0.045, 0.05, "Iron"), g.rod((-0.05, 0, 0), (0.05, 0, 0), 0.03), block(0.05, 0.07, 0.05, "Iron").move(0, -0.06, -0.24)]
    return b.oiled(v.refine(join(m), 0.25), 11820, 0.5)


def weight():
    """팔 뒤의 추. 막돌을 채우고 쇠테를 두른 참나무 궤다. 매단 고리가 원점이다."""
    m = [beam((x, -0.72, z), (x, -1.9, z), 0.14, 0.14, "Oak", (1, 0, 0)) for x in (-0.6, 0.6) for z in (-0.5, 0.5)]
    m += [beam((-0.68, y, s * 0.52), (0.68, y, s * 0.52), 0.24, 0.07, "Oak", (0, 0, 1)).tint(g.dice.uniform(0.6, 1)) for y in np.arange(-1.78, -0.7, 0.25) for s in (-1, 1)]
    m += [beam((s * 0.66, y, -0.5), (s * 0.66, y, 0.5), 0.24, 0.07, "Oak", (1, 0, 0)).tint(g.dice.uniform(0.6, 1)) for y in np.arange(-1.78, -0.7, 0.25) for s in (-1, 1)]
    m += [block(1.46, 0.08, 1.16, "Iron").move(0, y, 0) for y in (-1.86, -1.25)] + [v.heap(14, 0.5, 0.25, "Rubble", (0.2, 0.36)).move(0, -0.85, 0)]
    m += [g.rod((x, -0.75, z), (0, -0.02, 0), 0.025) for x in (-0.6, 0.6) for z in (-0.5, 0.5)]
    return b.wooden(m, 11840)


# 돌에 손을 댄 식구: 버팀, 매듭, 너새, 당목, 볕뉘, 장여. (손의 크기, 손가락의 굵기). 너새는 발톱이 길고 장여는 그때 열세 살이었다.
HANDS = ((1.0, 1.0), (0.92, 0.86), (1.34, 0.80), (1.24, 1.18), (1.10, 0.90), (0.74, 0.95))


def palm(x, z, size, thick):
    """편 손 하나의 안(양수)과 밖. 손목이 원점이고 손끝이 +x다."""
    x, z = x / size, z / size
    def bar(a, c, r):
        a, c = np.array(a), np.array(c)
        t = np.clip(((x - a[0]) * (c - a)[0] + (z - a[1]) * (c - a)[1]) / ((c - a) @ (c - a)), 0, 1)
        return r * (1 - 0.18 * t) - np.hypot(x - a[0] - t * (c - a)[0], z - a[1] - t * (c - a)[1])
    f = np.maximum(bar((0.045, -0.014), (0.090, -0.016), 0.043), bar((0.045, 0.016), (0.090, 0.018), 0.041))
    for a, c in (((0.10, -0.040), (0.178, -0.076)), ((0.11, -0.013), (0.212, -0.026)), ((0.11, 0.015), (0.204, 0.028)), ((0.10, 0.041), (0.166, 0.078)), ((0.035, -0.036), (0.098, -0.112))):
        f = np.maximum(f, bar(a, c, 0.0115 * thick))
    return f * size


# 여섯 식구의 표. 석수가 제 품을 셈하던 금이라 곧은 금 몇으로만 되어 있다: 마름모를 꿴 금, 마주 선 두 삿갓, 화살과 가로 금, 모래시계, 갈퀴, 갈래. 글자로 읽히지 않는다.
MARKS = (((-0.7, 0, 0, 0.9), (0, 0.9, 0.7, 0), (0.7, 0, 0, -0.9), (0, -0.9, -0.7, 0), (-1.2, 0, 1.2, 0)), ((-0.9, 0.1, 0, 1), (0, 1, 0.9, 0.1), (-0.9, -0.9, 0, 0), (0, 0, 0.9, -0.9)),
         ((0, -1.1, 0, 1.1), (0, 1.1, -0.7, 0.3), (0, 1.1, 0.7, 0.3), (-0.6, -0.5, 0.6, -0.8)), ((-0.8, 1, 0.8, 1), (0.8, 1, -0.8, -1), (-0.8, -1, 0.8, -1), (0.8, -1, -0.8, 1)),
         ((-0.8, 0.9, 0.8, 0.9), (-0.8, 0.9, -0.8, -0.1), (0, 0.9, 0, -1.1), (0.8, 0.9, 0.8, -0.1)), ((0, -1.1, 0, 0), (0, 0, -0.9, 0.9), (0, 0, 0.9, 0.9), (0, 0, 0, 1.1)))


def scored(x, y, lines):
    """(x, y)에서 정으로 판 금까지의 거리."""
    far = np.full(x.shape, 9.0)
    for x0, y0, x1, y1 in lines:
        a, d = np.array((x0, y0)) * 0.074, np.array((x1 - x0, y1 - y0)) * 0.074
        t = np.clip(((x - a[0]) * d[0] + (y - a[1]) * d[1]) / (d @ d), 0, 1)
        far = np.minimum(far, np.hypot(x - a[0] - t * d[0], y - a[1] - t * d[1]))
    return far


def keystone():
    """마감돌. 위가 넓은 여덟모 쐐기다. 두 돌띠가 반짝의 수정(`SumHeart`)을 위아래에서 물었고, 놋쇠 꺾쇠 넷이 둘을 잇는다.
    윗면에는 식구 여섯의 손이 새겨져 있다. 저마다 제 손을 대고 둘레를 쪼았다. 떨어질 때 난 금은 쇠못으로 꿰맸다."""
    eight = lambda rows: g.lathe(rows, "Hewn", 8).spin(-90, "x").spin(22.5)
    low = eight([(0.0, 0.0), (0.0, 0.745), (0.03, 0.765), (0.44, 0.820), (0.48, 0.790), (0.50, 0.70), (0.50, 0.0)])
    high = eight([(0.72, 0.0), (0.72, 0.74), (0.74, 0.830), (0.78, 0.862), (1.255, 0.925), (1.285, 0.900), (1.285, 0.0)])
    heart = eight([(0.40, 0.70), (0.80, 0.72)]).tint(0.16)
    fine = high[(high.n[..., 1].mean(1) > 0.9) & (high.p[..., 1].min(1) > 1.27)]
    rest = high[~((high.n[..., 1].mean(1) > 0.9) & (high.p[..., 1].min(1) > 1.27))]
    fine = v.refine(fine, 0.07)
    ring_ = np.abs(np.hypot(fine.p[..., 0], fine.p[..., 2]).mean(1) - 0.56) < 0.25  # 손이 새겨진 데만 촘촘하게
    fine = join([fine[~ring_], v.refine(fine[ring_], 0.018)])
    rest = v.refine(rest, 0.11)
    spots = [(math.radians(90 - 45 * (k + (k > 2))), lines) for k, lines in enumerate(MARKS)]  # 식구의 표는 위의 돌띠의 여섯 낯에 있다
    local = lambda p, q: (p[..., 0] * math.sin(q) - p[..., 2] * math.cos(q), p[..., 1] - 1.135, p[..., 0] * math.cos(q) + p[..., 2] * math.sin(q))
    near = np.zeros(len(rest.p), bool)
    for q, _ in spots:
        x, y, z = local(rest.p.mean(1), q)
        near |= (np.abs(x) < 0.17) & (np.abs(y) < 0.14) & (z > 0.7)
    m = g.skinned(join([v.refine(low, 0.11), rest[~near], v.refine(rest[near], 0.019), v.refine(heart, 0.3)]), "Hewn")
    m.c = np.ones_like(m.c)
    # 돌띠마다 켜와 빛깔이 다르다. 볕을 받은 데는 누렇고 비가 흐른 데는 검으며, 이끼가 둥글게 앉았다.
    warm, damp, rust = (g.solid_noise(m.p * (1, k, 1), f, n) for k, f, n in ((1.0, 1.7, 11872), (0.25, 4.2, 11873), (1.0, 2.9, 11874)))
    g.blend(m, v.ease(-0.1, 0.6, warm), (1.0, 0.80, 0.54))
    g.blend(m, v.ease(0.05, 0.55, damp) * 0.75, (0.50, 0.48, 0.45))
    g.blend(m, v.ease(0.30, 0.52, rust + 0.25 * g.solid_noise(m.p, 14.0, 11875)) * 0.8, (0.92, 0.72, 0.30))
    g.blend(m, v.ease(0.36, 0.50, g.solid_noise(m.p, 3.6, 11876) + 0.2 * g.solid_noise(m.p, 17.0, 11877)) * 0.8, (0.52, 0.62, 0.40))
    for q, lines in spots:
        x, y, z = local(m.p, q)
        far = np.where((z > 0.7) & (m.p[..., 1] < 1.24), scored(x, y, lines), 9.0) + 0.0025 * g.solid_noise(m.p, 40.0, 11878)
        out = np.array((math.cos(q), 0, math.sin(q)))
        m.p -= (0.013 * v.ease(0.017, 0.006, far))[..., None] * out
        g.blend(m, v.ease(0.018, 0.009, far), (0.24, 0.20, 0.15))
        g.blend(m, np.exp(-((far - 0.025) / 0.006) ** 2) * 0.6, (1.3, 1.25, 1.12))
    m.p += 0.012 * g.solid_noise(m.p, 2.4, 11860)[..., None] * m.n + 0.004 * g.solid_noise(m.p, 11.0, 11862)[..., None] * m.n
    fine = g.skinned(fine, "Hewn", turn=False)
    x, z = fine.p[..., 0], fine.p[..., 2]
    r, q = np.hypot(x, z), np.arctan2(z, x)
    f = np.full(x.shape, -1.0)
    for k, (size, thick) in enumerate(HANDS):
        a = math.tau * k / 6 + 0.26
        u, w = x * math.cos(a) + z * math.sin(a), -x * math.sin(a) + z * math.cos(a)
        f = np.maximum(f, palm(0.755 - u, w, size * 1.42, thick))  # 손끝이 가운데를 본다
    cut_ = v.ease(-0.006, 0.010, f)
    edge = np.exp(-(f / 0.013) ** 2)
    hole = v.ease(0.27, 0.235, r)
    rim = v.ease(0.018, 0.0, np.abs(r - 0.285))
    crack = np.abs(z - 0.34 - 0.16 * x - 0.05 * g.solid_noise(np.stack([x, x * 0, x * 0], -1), 5.0, 11870))
    split = v.ease(0.016, 0.003, crack) * (x > 0.02)
    fine.p[..., 1] += -0.020 * cut_ - 0.09 * hole - 0.016 * split + 0.005 * g.solid_noise(fine.p, 9.0, 11864) * (1 - cut_)
    fine.c = np.ones_like(fine.c)
    g.blend(fine, v.ease(-0.1, 0.6, g.solid_noise(fine.p, 1.7, 11872)) * 0.7, (1.0, 0.82, 0.58))
    g.blend(fine, v.ease(0.34, 0.50, g.solid_noise(fine.p, 3.6, 11876) + 0.2 * g.solid_noise(fine.p, 17.0, 11877)) * 0.7, (0.56, 0.64, 0.42))
    g.blend(fine, cut_ * 0.9, (0.40, 0.31, 0.22))  # 손자국에는 때와 이끼가 앉았다
    g.blend(fine, edge * 0.8, (1.18, 1.14, 1.02))
    g.blend(fine, rim * 0.7, (0.55, 0.46, 0.34))
    g.blend(fine, split, (0.18, 0.14, 0.11))
    m = join([m, fine])
    # 떨어져 모서리가 나간 자리.
    n = np.array((0.80, 0.42, 0.44)) / np.linalg.norm((0.80, 0.42, 0.44))
    over = np.maximum(m.p @ n - 1.155 - 0.02 * g.solid_noise(m.p, 7.0, 11866), 0)
    m.p = m.p - over[..., None] * n
    g.blend(m, v.ease(0.0, 0.01, over), (1.25, 1.20, 1.08))
    m = smoothed(m)
    m = g.aged(m, 11861, moss=0.22, far=0.6, rays=14, dark=0.35, streak=0.35).tint(1.0, 0.91, 0.75)
    m.c = np.clip(m.c, 0, 1)
    more = []
    for k in range(4):  # 두 돌띠를 잇는 놋쇠 꺾쇠
        bar = [beam((0, 0.32, 0.815), (0, 0.93, 0.905), 0.075, 0.022, "Brass", (0, 0, 1))] + [block(0.10, 0.075, 0.045, "Brass").move(0, y, z_) for y, z_ in ((0.34, 0.812), (0.91, 0.893))]
        more += [q_.spin(22.5 + 90 * k) for q_ in bar]
    for x0 in (0.16, 0.38, 0.60):  # 금을 꿰맨 쇠못
        z0 = 0.34 + 0.16 * x0
        more += [block(0.030, 0.020, 0.17, "Iron").spin(-9).move(x0, 1.292, z0)]
    return join([m, g.shaded(b.sooty(join(more), 11868, strength=0.3), far=0.2, rays=6, dark=0.5)])


def smoothed(m):
    """자리를 옮긴 점에 법선을 다시 맞춘다."""
    n = np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0])
    key, index = np.unique(np.round(np.concatenate([m.p, np.round(m.n * 1.4)], 2).reshape(-1, 6), 3), axis=0, return_inverse=True)
    total = np.zeros((len(key), 3))
    np.add.at(total, index.reshape(-1), np.repeat(n, 3, 0))
    total /= np.maximum(np.linalg.norm(total, axis=1, keepdims=True), 1e-9)
    m.n = total[index.reshape(-1)].reshape(-1, 3, 3)
    return m


def heart():
    """두 돌띠 사이로 드러난 반짝의 수정과, 윗면 가운데로 내다보이는 그 끝. 면마다 곧다."""
    roll, m = np.random.default_rng(11880), []
    def shard(rows, sides, wild):
        points = [(y, math.tau * (k + 0.5 * (j % 2) + roll.uniform(-wild, wild)) / sides, r * (1 + roll.uniform(-wild, wild) * 0.22)) for j, (y, r) in enumerate(rows) for k in range(sides)]
        points = [(r * math.cos(q), y, r * math.sin(q)) for y, q, r in points]
        faces = []
        for j in range(len(rows) - 1):
            for k in range(sides):
                a, c, d, e = j * sides + k, j * sides + (k + 1) % sides, (j + 1) * sides + k, (j + 1) * sides + (k + 1) % sides
                faces += [(a, d, c), (c, d, e)] if j % 2 == 0 else [(a, d, e), (a, e, c)]
        return v.quads(points, faces, "Hewn")
    m += [shard([(0.47, 0.70), (0.535, 0.795), (0.62, 0.815), (0.69, 0.825), (0.75, 0.72)], 17, 0.34), shard([(1.18, 0.25), (1.25, 0.225), (1.285, 0.13), (1.30, 0.002)], 9, 0.3)]
    m = join(m)
    out = np.einsum("ij,ij->i", m.n[:, 0], m.p.mean(1) * (1, 0, 1) + (0, 0.05, 0)) < 0
    m.p[out] = m.p[out][:, ::-1]
    m.n[out] = -m.n[out]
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


def leaf():
    """돌집의 참나무 문짝 하나. `DOOR`의 반폭과 높이 그대로다. 돌쩌귀 쪽의 밑이 원점이고 +x로 뻗으며 -z를 본다."""
    return b.oiled(v.refine(g.leaf(*DOOR), 0.4), 11920, 0.45).move(DOOR[0] / 2, 0, 0)


MODELS = {
    "SumRib": rib, "SumRing": ring, "SumCentre": centre, "SumStrut": strut, "SumDeck": deck, "SumHead": head,
    "SumMast": mast, "SumArm": arm, "SumWinch": winch, "SumSpool": spool, "SumCrank": crank, "SumReel": reel, "SumCrab": crab, "SumTrestle": trestle, "SumCoil": coil, "SumPawl": pawl, "SumWeight": weight,
    "SumStone": keystone, "SumHeart": heart, "SumBasket": basket, "SumLeaf": leaf,
}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
