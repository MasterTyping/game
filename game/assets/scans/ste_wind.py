"""첨탑의 방3 "바깥 나선"에만 있는 것. 탑의 바깥 낯 세 칸, 뾰족지붕의 슬레이트, 길이 가닿는 곁탑의 지붕, 까치발, 내려다보이는 골짜기의 땅이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/ste_wind.py -- game/assets/scans/ste_wind.glb [이름,이름]

- 연장은 `steeple.py`의 것이고 그림은 `steeple.glb`의 것을 함께 쓴다.
- 벽은 밑의 가운데가 원점이고 낯이 +z다. 지붕 조각은 +x가 바깥이다. 땅은 탑의 축이 원점이다.
"""

import math
import sys
from pathlib import Path

import numpy as np
from mathutils.kdtree import KDTree

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import gutter as g  # noqa: E402
import keep as k  # noqa: E402
import steeple  # noqa: E402
import village as v  # noqa: E402
from gutter import stone  # noqa: E402
from steeple import TALL, WIDE, coat, stain  # noqa: E402
from village import beam, block, ease, join  # noqa: E402

RUST = (0.62, 0.36, 0.20)


def skin(kind):
    """탑의 바깥 낯 한 칸. 누런 석회석을 단으로 쌓고 석회를 발랐던 자국이 처마 밑에만 남았다. 0 비계를 박던 구멍, 1 널로 막은 창, 2 갈라져 쇠와 나무로 동여맨 데."""
    seed, path = 9700 + 60 * kind, k.straight(WIDE)
    m = k.ashlar(path, 0.0, TALL, seed, (0.02, 0.03, 0.10)[kind], (), (0.42, 0.78), (0.7, 1.7))
    m.append(k.dark(WIDE, TALL, 0.4, 0, TALL / 2, -0.32, 0.1))
    # 이음마다 선 돌 버팀벽과, 단을 두른 띠돌.
    y = 0.0
    while y < TALL - 0.02:
        h = min(g.dice.uniform(0.55, 0.95), TALL - y)
        m.append(stone(g.dice.uniform(0.86, 1.02), h - 0.015, 0.62, 40, 0.03, 0.09, 4).move(-WIDE / 2, y + h / 2, 0.16))
        y += h
    m += k.ledge(path, TALL - 0.46, 0.40, 0.30)
    m += [coat(5.2, 8.5, seed + 6, (0.10, -0.05, 0.16)[kind])]
    if kind == 0:
        for x in (-2.2, 0.3, 2.5):
            for y in (2.3, 6.3):
                m += [block(0.34, 0.36, 0.06, "Rubble").tint(0.05).move(x, y, 0.13), stone(0.74, 0.20, 0.26, 24, 0.03, 0.08, 3).move(x, y + 0.30, 0.07)]
                if (x > 0) == (y > 5):  # 뽑지 못하고 잘라 낸 비계목
                    m.append(beam((x, y, -0.1), (x + 0.05, y - 0.03, 0.55), 0.24, 0.24, "Dark", detail=1))
    if kind == 1:
        m += [block(1.7, 3.1, 0.06, "Rubble").tint(0.05).move(0, 4.1, 0.13)]
        m += [stone(0.44, h, 0.42, 40, 0.03, 0.10, 4).move(s * 1.05, y, 0.16) for s in (-1, 1) for y, h in ((2.9, 0.72), (3.6, 0.66), (4.3, 0.70), (5.05, 0.76))]
        m += [stone(2.9, 0.30, 0.60, 60, 0.03, 0.10, 5).move(0, 2.38, 0.22)]
        for n in range(7):  # 홍예돌
            a = math.radians(18 + 24 * n)
            m.append(stone(0.48, 0.50, 0.46, 34, 0.03, 0.09, 4).spin(math.degrees(a) - 90, "z").move(1.08 * math.cos(a), 5.35 + 0.92 * math.sin(a), 0.18))
        for n, (y, tilt) in enumerate(((2.85, 3), (3.35, -5), (3.95, 2), (4.6, -3), (5.25, 7))):
            m.append(beam((-0.98, y, 0.24), (0.98, y + math.tan(math.radians(tilt)) * 1.9, 0.27), 0.36, 0.06, "Oak", (0, 0, 1), 1).tint(g.dice.uniform(0.6, 1)))
    if kind == 2:
        crack = [(-0.6, 8.3), (-0.1, 7.2), (-0.5, 6.1), (0.3, 4.9), (0.0, 3.7), (0.8, 2.6), (0.6, 1.5)]
        m += [beam((*p, 0.07), (*q, 0.07), 0.17 - 0.012 * n, 0.10, "Rubble").tint(0.06) for n, (p, q) in enumerate(zip(crack, crack[1:]))]
        for y in (2.1, 4.4, 6.9):
            m += [beam((-2.9, y, 0.24), (2.9, y + 0.08, 0.24), 0.30, 0.26, "Oak", (0, 1, 0), 2)]
            for x in (-2.5, 2.5):  # 벽 속의 쇠막대를 문 가위표 쇠
                m += [block(0.95, 0.13, 0.05, "Iron").spin(s * 45, "z").move(x, y, 0.41) for s in (-1, 1)] + [block(0.16, 0.16, 0.10, "Iron").move(x, y, 0.43)]
        m += [beam((x, 1.2, 0.46), (x + 0.1, 7.8, 0.46), 0.26, 0.20, "Oak", (0, 0, 1), 1) for x in (-1.3, 1.5)]
    m = steeple.done(join(m), seed + 21)
    if kind == 2:
        for x in (-2.5, 2.5):
            stain(m, x, 6.8, 3.2, 0.42, RUST, seed + int(x * 10) + 60)
    for x, top, long in ((-2.9, 8.4, 5.0), (1.9, 8.4, 3.6)):
        stain(m, x, top, long, 0.6, (0.50, 0.52, 0.42), seed + int(10 * x) + 80)
    warm = g.solid_noise(m.p, 0.20, seed + 31)
    g.blend(m, ease(-0.2, 0.7, warm) * 0.5, (1.25, 1.02, 0.74))
    g.blend(m, ease(0.3, 0.85, g.solid_noise(m.p * (1, 0.3, 1), 0.5, seed + 33)) * 0.55, (0.58, 0.64, 0.38))  # 비 맞는 낯의 이끼
    m.c = np.clip(m.c, 0, 1)
    return m


def slates(half, foot, head, seed, gone, rows=0.62, bare=0.0):
    """+x로 놓인 지붕 낯 한 쪽(양쪽 `half`도). (반지름, 높이) `foot`에서 `head`까지 슬레이트를 겹쳐 얹었다. `gone`은 빠진 몫이고 `bare`부터 위는 살만 남았다(0이면 다 덮였다)."""
    (r0, y0), (r1, y1) = foot, head
    long, t = math.hypot(r0 - r1, y1 - y0), math.tan(math.radians(half))
    up, out = np.array(((r1 - r0) / long, (y1 - y0) / long, 0)), np.array(((y1 - y0) / long, (r0 - r1) / long, 0))
    p = lambda s, z, d: np.array((r0, y0, 0)) + up * s + out * d + np.array((0, 0, z))
    m, n = [], 0
    while n * rows < long - 0.1:
        s = n * rows
        edge = (r0 + up[0] * s) * t
        cut = np.arange(-edge - 0.5 * (n % 2), edge, 0.52)
        for z in cut:
            a, c = max(z, -edge), min(z + 0.52, edge)
            lost = bare and s + 1.6 * g.solid_noise(np.array((z * 0.4, s * 0.1, 3.0)), 0.8, seed) > bare * long
            if c - a < 0.08 or lost or g.dice.random() < gone:
                continue
            lift, drop = g.dice.uniform(0.07, 0.11), g.dice.uniform(-0.05, 0.05)
            q = [p(s + drop, a + 0.01, lift), p(s + drop, c - 0.01, lift), p(s + rows * 1.35, c - 0.01, 0.02), p(s + rows * 1.35, a + 0.01, 0.02), p(s + drop, a + 0.01, lift - 0.06), p(s + drop, c - 0.01, lift - 0.06)]
            tone = g.dice.uniform(0.55, 1.0) * np.array((1.0, 0.95, 0.90) if g.dice.random() < 0.8 else (1.0, 0.82, 0.62))
            uv = [(z, -s), (z + 0.5, -s), (z + 0.5, -s - 0.8), (z, -s - 0.8), (z, -s + 0.06), (z + 0.5, -s + 0.06)]
            face = v.quads(q, [(0, 3, 2, 1), (4, 0, 1, 5)], "Slate", uv)
            if (face.n[0, 0] @ out) < 0:
                face = v.Mesh(face.p[:, ::-1], -face.n[:, ::-1], face.u[:, ::-1], face.m, face.c[:, ::-1])
            m.append(face.tint(*tone))
        n += 1
    # 밑에 깐 널.
    top = bare or 1.0
    e0, e1 = r0 * t, (r0 + up[0] * long * top) * t
    for d, way in ((0.0, (0, 1, 2, 3)), (-0.05, (3, 2, 1, 0))):
        m.append(v.quads([p(0, -e0, d), p(0, e0, d), p(long * top * 0.93, e1, d), p(long * top * 0.93, -e1, d)], [way], "Dark", [(0, 0), (e0, 0), (e0, long / 2), (0, long / 2)]).tint(0.5))
    return m


def spire():
    """첨탑의 뾰족지붕 한 낯(20도). 처마 쪽에만 슬레이트가 남고 위는 살이 드러났다."""
    m = slates(10, (22.9, 0.0), (0.6, 15.9), 9910, 0.10, 0.70, 0.42)
    for s in (0.50, 0.62, 0.74):
        r = 22.9 + (0.6 - 22.9) * s
        m.append(beam((r, 15.9 * s - 0.1, -r * math.tan(math.radians(10.2))), (r, 15.9 * s - 0.1, r * math.tan(math.radians(10.2))), 0.24, 0.24, "Oak", (0, 1, 0), 1))
    return g.aged(join(m), 9915, moss=0.5, far=0.5, rays=6, dark=0.3, streak=0.3)


def cap():
    """곁탑의 팔각 지붕. 처마가 벽보다 나왔고 서까래 끝과 까치발이 보인다. 꼭대기에 쇠 바람개비가 기울었다. 처마의 벽 위가 원점이다."""
    m = []
    for n in range(8):
        face = slates(22.5, (10.9, -0.7), (0.35, 12.5), 9930 + n, (0.03, 0.12, 0.05, 0.03, 0.16, 0.04, 0.06, 0.09)[n], 0.62)
        face += [beam((9.1, -1.5, z), (10.95, -0.85, z), 0.22, 0.26, "Oak", (0, 1, 0), 1) for z in np.linspace(-3.4, 3.4, 6)]
        face += [beam((10.85, -0.86, -4.5), (10.85, -0.86, 4.5), 0.20, 0.30, "Oak", (0, 1, 0), 1)]
        t = math.tan(math.radians(22.5))
        face += [beam((10.9, -0.6, 10.9 * t), (0.35, 12.6, 0.35 * t), 0.34, 0.20, "Slate", (0, 1, 0))]  # 모서리를 덮은 납
        m.append(join(face).spin(45 * n))
    m += [b.turned([(12.2, 0.0), (12.2, 0.55), (12.5, 0.5), (12.8, 0.18), (13.3, 0.26), (13.5, 0.05), (16.0, 0.03), (16.0, 0.0)], "Iron", 14)]
    m += [block(1.9, 0.9, 0.04, "Iron").spin(6, "z").move(0.7, 15.1, 0).spin(35), block(0.9, 0.06, 0.06, "Iron").spin(6, "z").move(-0.7, 15.0, 0).spin(35)]
    return g.aged(join(m), 9940, moss=0.6, far=0.6, rays=6, dark=0.3, streak=0.35)


def bracket():
    """길을 진 까치발 하나. 벽(x 0)에 세운 기둥과 내민 팔, 비스듬한 버팀목 둘을 나무못과 쇠띠로 물렸다. 팔의 윗면 끝이 (1, 0)이고 게임이 x로 늘인다."""
    m = [beam((0.0, -4.6, 0), (0.0, 0.5, 0), 0.42, 0.40, "Oak", (1, 0, 0), 2)]
    return g.aged(join(m), 9950, moss=0.3, far=0.5, rays=8, dark=0.3, streak=0.3)


def rise(far, a):
    """골짜기를 두른 산의 높이. `wind.rs`의 `rise`가 같은 셈으로 숲을 세운다. 내와 길이 나가는 세 쪽은 낮다."""
    near = ease(210, 400, far) * (1 - 0.35 * ease(430, 540, far)) * (58 + 24 * np.sin(3 * a + 1) + 15 * np.sin(7 * a + 2) + 9 * np.sin(13 * a + far * 0.035))
    gap = sum(np.exp(-((((a - at + math.pi) % math.tau) - math.pi) / 0.13) ** 2) for at in (-1.95, 2.07, -3.08))
    return near * (1 - 0.8 * gap) + ease(520, 900, far) * (150 + 35 * np.sin(4 * a + 0.5) + 22 * np.sin(9 * a + 1) + 12 * np.sin(17 * a))


def vale():
    """탑에서 내려다보이는 골짜기의 땅. 밭과 묵은 밭, 밭둑, 마을로 가는 길과 내가 있고 반지름 250부터는 숲이 덮인 산이 두 겹으로 오른다. 반지름 900."""
    step = 5.0
    c = np.arange(-250, 250 + step, step)
    x, z = np.meshgrid(c, c, indexing="ij")
    k_ = len(c)
    idx = lambda i, j: i * k_ + j
    flat_ = [(idx(i, j), idx(i, j + 1), idx(i + 1, j + 1), idx(i + 1, j)) for i in range(k_ - 1) for j in range(k_ - 1) if math.hypot(x[i, j], z[i, j]) < 250]
    # 산은 각을 따라 감긴 그물이다.
    ring, turns = np.concatenate([np.linspace(243, 540, 38), [590, 650, 720, 800, 900]]), 216
    q, s = np.meshgrid(ring, np.arange(turns) * math.tau / turns, indexing="ij")
    hill = [(k_ * k_ + i * turns + j, k_ * k_ + i * turns + (j + 1) % turns, k_ * k_ + (i + 1) * turns + (j + 1) % turns, k_ * k_ + (i + 1) * turns + j) for i in range(len(ring) - 1) for j in range(turns)]
    x, z = (np.concatenate([a.ravel(), b_.ravel()]) for a, b_ in ((x, q * np.cos(s)), (z, q * np.sin(s))))
    far = np.hypot(x, z)
    flat = lambda f, s: g.solid_noise(np.stack([x, x * 0, z], -1), f, s)
    y = 0.5 + 0.35 * flat(0.05, 31) + rise(far, np.arctan2(z, x)) + ease(230, 300, far) * (2.2 * flat(0.06, 32) + 1.2 * flat(0.17, 39)) + ease(520, 760, far) * (30 * np.abs(np.sin(19 * np.arctan2(z, x) + far * 0.012)) + 16 * flat(0.013, 46))
    # 밭: 큰 덩어리마다 이랑의 쪽이 다르다.
    turn = np.round(1.5 * flat(0.009, 33) + 0.5) * 0.6 + 0.25
    u, w = (x * np.cos(turn) + z * np.sin(turn)) / 46 + 0.3 * flat(0.01, 34), (-x * np.sin(turn) + z * np.cos(turn)) / 27
    iu, iw = np.floor(u).astype(int), np.floor(w).astype(int)
    pick = np.random.default_rng(35).integers(0, 7, (64, 64))[iu % 64, iw % 64]
    crops = np.array(((1.0, 0.80, 0.36), (0.50, 0.36, 0.22), (0.46, 0.54, 0.22), (0.80, 0.62, 0.30), (0.58, 0.58, 0.28), (0.40, 0.46, 0.20), (0.68, 0.52, 0.30)))
    tone = crops[pick] * (0.92 + 0.12 * flat(0.3, 36))[..., None]
    near = np.minimum(np.abs(u - np.round(u)) * 46, np.abs(w - np.round(w)) * 27)
    mix = lambda a, color: tone * (1 - a[..., None]) + np.array(color) * a[..., None]
    tone = mix(ease(4.0, 1.5, near) * 0.8, (0.26, 0.32, 0.14))
    tone = mix(ease(0.05, 0.45, flat(0.02, 37)) * 0.45, (0.44, 0.46, 0.22))  # 묵어 풀이 덮은 데
    tone = mix(ease(90, 55, np.hypot(x + 20, z + 50)), (0.52, 0.47, 0.34))  # 성의 마당과 비탈
    # 산의 숲: 물든 잎과 솔숲이 골을 따라 갈리고, 군데군데 풀밭과 드러난 벼랑이 있다.
    wood, kind = ease(212, 250, far), flat(0.022, 41) + 0.5 * flat(0.07, 42)
    leaf = np.array((0.50, 0.36, 0.17)) + (np.array((0.25, 0.32, 0.17)) - (0.50, 0.36, 0.17)) * ease(-0.25, 0.25, kind)[..., None]
    leaf = leaf + (np.array((0.56, 0.28, 0.14)) - leaf) * (ease(0.25, 0.6, flat(0.05, 43)) * 0.7)[..., None]
    leaf = leaf + (np.array((0.56, 0.52, 0.28)) - leaf) * (ease(0.35, 0.55, flat(0.016, 44)) * 0.8)[..., None]
    leaf = leaf * (0.86 + 0.34 * flat(0.21, 45))[..., None]
    tone = tone + (leaf - tone) * wood[..., None]
    tone = mix(ease(520, 760, far) * 0.75, (0.40, 0.42, 0.42))
    def along(line):
        d = np.full(x.shape, 1e9)
        for (ax, az), (bx, bz) in zip(line, line[1:]):
            t = np.clip(((x - ax) * (bx - ax) + (z - az) * (bz - az)) / ((bx - ax) ** 2 + (bz - az) ** 2), 0, 1)
            d = np.minimum(d, np.hypot(x - ax - t * (bx - ax), z - az - t * (bz - az)))
        return d
    way = along([(-45, -30), (-80, -8), (-120, 6), (-165, -4), (-200, -30), (-250, -38), (-300, -20), (-520, -40)])
    tone = mix(ease(6.5, 3.0, way), (0.86, 0.72, 0.50))
    brook = along([(-150, -520), (-130, -300), (-142, -220), (-118, -150), (-150, -80), (-146, -20), (-176, 50), (-160, 130), (-190, 210), (-180, 300), (-240, 520)])
    tone = mix(ease(11.0, 6.0, brook), (0.30, 0.36, 0.18))
    tone = mix(ease(5.0, 3.0, brook), (0.46, 0.58, 0.66))
    y = y - 1.2 * ease(7.0, 3.0, brook)
    points = np.stack([x, y, z], -1)
    m = v.smooth(v.quads(points, flat_ + hill, "Mossy", points[:, [0, 2]] / 11.0), 80)
    tree = KDTree(len(points))
    [tree.insert(p, n) for n, p in enumerate(points.tolist())]
    tree.balance()
    i = np.array([tree.find(p)[1] for p in m.p.reshape(-1, 3).tolist()]).reshape(m.p.shape[:2])
    # 본이 되풀이되는 그림 대신 제 빛깔만 갖는다. 백 미터 밑이라 결은 보이지 않는다.
    m.m = np.full(len(m.p), k.BARE)
    grain = np.random.default_rng(38).uniform(0.84, 1.12, x.shape)[i]
    m.c = (np.clip(tone[i] * grain[..., None], 0, 1) ** 1.8).astype(m.c.dtype)
    return m


def copse(kind):
    """멀리서만 보는 나무 한 무더기. 0 물든 넓은잎나무, 1 솔이 섞인 것. 잎 뭉치를 세모 한 장씩 수관의 겉에 흩어, 가장자리가 잎처럼 부스스하다. 바닥의 가운데가 원점이고 폭은 열다섯쯤이다."""
    dice, m = np.random.default_rng(9970 + kind), []
    for n in range(9):
        r, a = 6.4 * math.sqrt(n / 9), 2.4 * n
        tall, pine = dice.uniform(6.5, 10.0), kind and n % 3 != 1
        count = 130
        h, q = dice.uniform(0, 1, count) ** (1.5 if pine else 0.9), dice.uniform(0, math.tau, count)
        wide = tall * (0.24 * (1 - h) + 0.02 if pine else 0.33 * np.sqrt(np.clip(1 - (2 * h - 1) ** 2, 0.05, 1)) * (1 + 0.28 * np.sin(q * 3 + n)))
        foot = 0.10 if pine else 0.26
        way = np.stack([np.cos(q), 0.5 + 0 * h if pine else 2 * h - 0.9, np.sin(q)], -1)
        way /= np.linalg.norm(way, axis=1, keepdims=True)
        at = np.stack([wide * np.cos(q), tall * (foot + (1 - foot) * h), wide * np.sin(q)], -1) * (1 - 0.18 * dice.random((count, 1)))
        face = way + dice.normal(0, 0.35, (count, 3))
        face /= np.linalg.norm(face, axis=1, keepdims=True)
        one = np.cross(face, dice.normal(0, 1, (count, 3)))
        one /= np.linalg.norm(one, axis=1, keepdims=True)
        two, size = np.cross(face, one), tall * dice.uniform(0.07, 0.14, (count, 1))
        p = np.stack([at + size * (math.cos(t) * one + math.sin(t) * two) for t in (0.0, 2.2, 4.1)], 1)
        tone = np.array((0.105, 0.125, 0.060) if pine else ((0.165, 0.120, 0.038), (0.105, 0.120, 0.040), (0.140, 0.078, 0.030), (0.180, 0.145, 0.050))[dice.integers(4)])
        shade = (0.42 + 0.66 * (p[..., 1:2] / tall)) * dice.uniform(0.72, 1.2, (count, 1, 1))
        tree = v.Mesh(p, np.repeat(way[:, None], 3, 1), np.zeros((count, 3, 2)), k.BARE, tone * shade)
        bole = v.beamlet((0, 0, 0), (0.1, tall * 0.5, 0), 0.22)
        bole.m[:], bole.c[:] = k.BARE, (0.05, 0.038, 0.028)
        m += [join([tree, bole]).move(r * math.cos(a), 0, r * math.sin(a))]
    return join(m)


def cot(kind):
    """멀리서만 보는 집. 마을의 집은 하나가 삼만 면이 넘어, 구십 미터 위에서 보는 데에는 이것을 쓴다. 0 이엉, 1 슬레이트, 2 널지붕의 긴 헛간. 앞이 +z이고 바닥의 가운데가 원점이다."""
    (w, d, h, up), slot, tone = (((7.4, 5.4, 2.7, 3.6), "Canvas", (0.72, 0.58, 0.36)), ((8.2, 5.8, 4.4, 3.3), "Slate", (0.95, 0.90, 0.84)), ((11.0, 6.4, 3.4, 3.4), "Dark", (0.95, 0.82, 0.66)))[kind]
    wall = (0.92, 0.80, 0.60) if kind < 2 else (0.60, 0.46, 0.34)
    m = [v.refine(block(w, h, d, "Plaster" if kind < 2 else "Oak"), 2.0).move(0, h / 2, 0).tint(*wall), block(w + 0.2, 0.6, d + 0.2, "Rubble").move(0, 0.3, 0).tint(0.8, 0.7, 0.55)]
    for s in (-1, 1):  # 박공
        tri = v.quads([(s * w / 2, h, -d / 2), (s * w / 2, h, d / 2), (s * w / 2, h + up, 0)], [(0, 2, 1) if s > 0 else (0, 1, 2)], "Plaster" if kind < 2 else "Oak", [(0, 0), (2, 0), (1, 1.5)])
        m.append(tri.tint(*wall))
        out, low = d / 2 + 0.55, h - 0.55 * up / (d / 2)
        q = [(-w / 2 - 0.5, low, s * out), (w / 2 + 0.5, low, s * out), (w / 2 + 0.5, h + up + 0.12, 0), (-w / 2 - 0.5, h + up + 0.12, 0)]
        for lift, flip in ((0.14, s < 0), (0.0, s > 0)):
            m.append(v.refine(v.quads([(x, y + lift, z) for x, y, z in q], [(3, 2, 1, 0) if flip else (0, 1, 2, 3)], slot, [(0, 0), (w / 1.6, 0), (w / 1.6, d / 1.8), (0, d / 1.8)]), 2.4).tint(*tone))
    for x in np.linspace(-w / 2, w / 2, 5 if kind else 4):  # 기둥과 도리
        m += [block(0.22, h, 0.10, "Dark").move(x, h / 2, s * (d / 2 + 0.03)).tint(0.6) for s in (-1, 1)]
    m += [block(w, 0.22, 0.10, "Dark").move(0, y, s * (d / 2 + 0.04)).tint(0.6) for s in (-1, 1) for y in ((h - 0.1, h / 2) if kind else (h - 0.1,))]
    m += [block(1.1, 2.0, 0.10, "Dark").move(-w * 0.18, 1.3, d / 2 + 0.05).tint(0.35)] + [block(0.8, 0.9, 0.08, "Dark").move(x, 1.7, s * (d / 2 + 0.05)).tint(0.22) for x in (w * 0.14, w * 0.34) for s in (-1, 1)]
    if kind < 2:
        m.append(block(0.9, up + 1.6, 0.9, "Rubble").move(w * 0.30, h + up / 2 + 0.5, 0).tint(0.72, 0.60, 0.46))
    return g.aged(join(m), 9960 + kind, moss=0.3, far=1.5, rays=6, dark=0.3, streak=0.3)


MODELS = {
    **{f"SteSkin{n}": (lambda n=n: skin(n)) for n in range(3)},
    "SteSpire": spire, "SteCap": cap, "StePost": bracket, "SteVale": vale, **{f"SteCot{n}": (lambda n=n: cot(n)) for n in range(3)},
    "SteCopse0": lambda: copse(0), "SteCopse1": lambda: copse(1),
}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
