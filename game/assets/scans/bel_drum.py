"""종탑의 셋째 방 "돌 켜는 통"에만 있는 것. 도는 통과 이, 긁개와 그 기둥, 문을 누르는 돌과 두 메, 석공의 자리다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/bel_drum.py -- game/assets/scans/bel_drum.glb [이름,이름]

- 연장은 `belfry.py`의 것이고 그림은 `belfry.glb`의 것을 함께 쓴다.
- 통과 이와 긁개와 삼베의 원점은 탑의 축이고 0도에 놓인다. 돌과 메는 제 발치나 굴대가 원점이다.
- 치수는 `sim/src/belfry/drum.rs`의 `BARREL`, `REACH`, `SPREAD`, `SHELF`, `RAKE`, `TALL`, `MAST`, `CLOTH`, `STONE`, `MAUL`을 따른다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import village as v  # noqa: E402
import well  # noqa: E402
from belfry import at, beam, block, g, hung, join, planks, rib, skinned, stone, turned  # noqa: E402

RADIUS, HIGH = 7.0, 6.8
REACH, SPREAD, SHELF = (6.7, 13.0), 12.0, (-44.0, -12.0)
RAKE, TALL, MAST, TOP = (7.6, 13.1), 6.4, 13.36, 12.8
CLOTH, CLOTH_HIGH = 13.65, 6.6
DUST = (1.55, 1.50, 1.38)


def dusty(m, seed, low=0.2, high=0.9):
    """윗면과 턱에 앉은 돌가루."""
    n = 0.5 + 0.5 * g.solid_noise(m.p, 0.8, seed) + 0.3 * g.solid_noise(m.p, 3.1, seed + 1)
    g.blend(m, b.ease(low, high, m.n[..., 1]) * b.ease(0.25, 0.9, n) * 0.75, DUST)
    m.c = np.clip(m.c, 0, 1)
    return m


def scoured(m, much=1.7):
    """돌가루에 문질려 벗겨진 나무. 등불에 결이 드러나게 밝다."""
    m.c = np.clip(m.c * (much, much * 0.97, much * 0.90), 0, 1)
    return m


def hoop(y, r=RADIUS, tall=0.20, thick=0.06):
    return turned([(y - tall / 2, r - 0.04), (y - tall / 2, r + thick), (y + tall / 2, r + thick), (y + tall / 2, r - 0.04)], "Iron", 48)


def barrel():
    """참나무 널을 세워 쇠테로 죈 통과, 널로 덮은 고깔. 옆에는 이의 줄을 따라 쇠못이 감아 오른다."""
    m = [turned([(0.1, RADIUS - 0.35), (HIGH, RADIUS - 0.35)], "Dark", 36).tint(0.12)]
    ends = [0.0, 2.35, 4.55, HIGH]
    for k in range(48):
        q = 7.5 * k
        for y0, y1 in zip(ends, ends[1:]):
            bow = g.dice.uniform(-0.05, 0.02)
            t = beam(at(RADIUS - 0.10 + bow, q, y0 + 0.012), at(RADIUS - 0.10 + bow, q, y1 - 0.012), 0.90, 0.20, "Dark" if g.dice.random() < 0.3 else "Oak", at(1, q), 0)
            m.append(t.tint(g.dice.uniform(0.60, 1.0)))
    m += [hoop(y) for y in (0.16, 2.2, 2.5, 4.4, 4.7, HIGH - 0.16)]
    for k in range(120):  # 헌 못머리
        m.append(hung(block(0.11, 0.11, 0.10, "Iron").spin(45, "z"), 9 * k % 360 + g.dice.uniform(-1, 1), (0.16, 2.2, 2.5, 4.4, 4.7, HIGH - 0.16)[k % 6], RADIUS + 0.07))
    # 밑면: 살과 널
    m += [beam(at(0.5, 45 * k, 0.10), at(RADIUS - 0.2, 45 * k, 0.10), 0.42, 0.26, "Oak", detail=1) for k in range(8)]
    m += [p.move(0, 0.30, 0) for q in range(0, 360, 30) for p in planks(0.8, RADIUS - 0.2, q - 15, q + 15, 0.0, (0.5, 0.8))]
    # 고깔
    foot, tip = (RADIUS + 0.12, HIGH + 0.02), (0.9, HIGH + 3.9)
    for k in range(40):
        q = 9 * k
        t = beam(at(foot[0], q, foot[1]), at(tip[0], q, tip[1]), 1.10, 0.07, "Dark" if g.dice.random() < 0.5 else "Oak", (0, 1, 0), 0).tint(g.dice.uniform(0.55, 0.95))
        near = np.hypot(t.p[..., 0], t.p[..., 2]) / foot[0]
        side = np.array((math.sin(math.radians(q)), 0, math.cos(math.radians(q))))
        t.p -= ((t.p @ side) * (1 - near))[..., None] * side
        m.append(t.move(0, g.dice.uniform(-0.02, 0.03), 0))
    for f in (0.12, 0.5, 0.86):
        r, y = foot[0] + (tip[0] - foot[0]) * f, foot[1] + (tip[1] - foot[1]) * f
        m.append(turned([(y + 0.02, r + 0.10), (y + 0.10, r + 0.10), (y + 0.18, r - 0.10), (y + 0.06, r - 0.06)], "Iron", 40))
    m.append(turned([(tip[1] - 0.1, 1.0), (tip[1] + 0.30, 0.92), (tip[1] + 0.42, 0.62), (tip[1] + 0.42, 0.3)], "Brass", 32))
    return scoured(dusty(b.finish(v_refined(m, 1.7), 2300), 2301, 0.3, 1.0), 1.9)


def v_refined(m, size):
    return [v.refine(join(m), size)]


def tread(a0, a1, seed):
    """통에 박힌 이 하나. 부챗살로 깐 널을 두꺼운 들보가 받치고, 긁개에 닳은 날에는 쇠를 댔다."""
    r0, r1 = REACH
    m = planks(r0, r1, a0, a1, 0.0, (0.34, 0.52))
    m += [p for r in (r0 + 0.6, 9.9, r1 - 0.24) for p in rib(r, a0, a1, -0.20, 0.26, 0.22, 12)]
    count = max(2, round((a1 - a0) / 13) + 1)
    for q in np.linspace(a0 + 3, a1 - 3, count):
        m.append(beam(at(r0 - 0.1, q, -0.43), at(r1 - 0.35, q, -0.36), 0.34, 0.32, "Oak", detail=1))
        m.append(hung(block(0.56, 0.62, 0.10, "Iron").spin(180), q, -0.32, RADIUS + 0.06))
        m.append(hung(block(0.42, 0.10, 0.46, "Iron"), q, -0.36, r1 - 1.5))
    for q in (a0, a1):
        m.append(beam(at(r0 + 0.3, q, -0.05), at(r1 + 0.02, q, -0.05), 0.12, 0.16, "Iron", detail=1))
    m += [beam(at(r1 + 0.03, x, -0.13), at(r1 + 0.03, y, -0.13), 0.07, 0.30, "Iron", detail=0) for x, y in zip(np.arange(a0, a1 - 0.1, 6), np.arange(a0 + 6, a1 + 0.1, 6))]
    m = scoured(b.wooden(m, seed, 0.42), 2.5)
    # 긁개의 살이 지나간 골. 살 사이에는 가루가 남는다.
    r = np.hypot(m.p[..., 0], m.p[..., 2])
    up = b.ease(0.6, 0.9, m.n[..., 1])
    line = np.cos((r - RAKE[0] - 0.2) / 0.51 * 2 * math.pi)
    g.blend(m, up * b.ease(0.55, 1.0, line) * 0.45, (0.62, 0.58, 0.52))
    g.blend(m, up * b.ease(0.1, 0.9, -line) * 0.75, DUST)
    m.c = np.clip(m.c, 0, 1)
    return m


def comb():
    """벽 쪽 기둥을 타고 오르내리는 쇠 긁개. 살의 끝이 y 0이다."""
    r0, r1 = RAKE
    m = [beam((r0 - 0.05, TALL - 0.3, 0), (r1 + 0.1, TALL - 0.3, 0), 0.34, 0.46, "Oak", detail=2), beam((r0, 2.3, 0), (r1 + 0.1, 2.3, 0), 0.24, 0.32, "Oak", detail=1)]
    for x in np.arange(r0 + 0.2, r1, 0.51):
        m.append(v.refine(block(0.15, TALL - 0.5, 0.075, "Iron"), 0.5).spin(g.dice.uniform(-0.4, 0.4), "z").move(x, 0.34 + (TALL - 0.5) / 2, 0))
        tip = block(0.25, 0.36, 0.13, "Iron")
        tip.p[..., 2] *= np.where(tip.p[..., 1] < 0, 0.25, 1)
        m.append(tip.move(x, 0.18, 0).tint(1.25))
        m += [block(0.21, 0.40, 0.42, "Iron").move(x, TALL - 0.3, 0), block(0.19, 0.28, 0.30, "Iron").move(x, 2.3, 0)]
    for z in (-0.12, 0.12):
        m.append(v.bar((r0 + 0.3, 2.5, z), (r1, TALL - 0.4, z), 0.09, "Iron"))
        m.append(v.bar((r0 + 0.3, 0.95, z * 0.6), (r1, 0.95, z * 0.6), 0.10, "Iron"))
    # 기둥을 문 두 신발과 그 사이의 등
    for y in (0.75, 2.5):
        m += [block(0.12, 0.56, 0.62, "Iron").move(MAST + s * 0.27, y, 0) for s in (-1, 1)]
        m += [block(0.66, 0.56, 0.10, "Iron").move(MAST, y, s * 0.27) for s in (-1, 1)]
    m += [beam((r1 - 0.02, 0.4, 0), (r1 - 0.02, TALL - 0.1, 0), 0.24, 0.26, "Oak", (1, 0, 0), 1), v.hoop(0.12, 0.05).move(MAST - 0.02, 2.9, 0.42)]
    return dusty(b.oiled(v.refine(join(m), 0.6), 2320, 0.5), 2321, 0.4, 1.0)


def rail():
    """긁개가 타는 기둥. 밑이 y 0이고, 꼭대기에 사슬을 넘기는 도르래의 턱이 있다."""
    m = [beam((MAST, 0, 0), (MAST, TOP, 0), 0.30, 0.32, "Oak", (1, 0, 0), 2)]
    m += [v.refine(block(0.07, TOP - 0.2, 0.07, "Iron"), 1.2).move(MAST - 0.17, TOP / 2, z) for z in (-0.13, 0.13)]
    m += [block(0.40, 0.12, 0.40, "Iron").move(MAST, y, 0) for y in (0.2, 7.62, TOP - 0.1)]
    m += [block(0.9, 0.16, 0.10, "Iron").move(MAST + 0.35, 7.62, z) for z in (-0.23, 0.23)]  # 숙소의 마루에 문 꺾쇠
    m.append(stone(0.7, 0.42, 0.8, 80, 0.04, 0.14, 7).move(MAST, 0.05, 0))
    m += [beam((MAST, TOP - 0.10, -0.25), (MAST, TOP - 0.10, 1.05), 0.26, 0.24, "Oak", detail=1), beam((MAST, TOP - 1.0, 0.1), (MAST, TOP - 0.2, 0.85), 0.16, 0.18, "Oak", (1, 0, 0), 1)]
    return dusty(b.wooden(m, 2330, 0.7), 2331)


def weight():
    """긁개와 반대로 오르내리는 돌추. 고리가 원점이다."""
    m = [stone(0.44, 0.95, 0.44, 110, 0.05, 0.12, 9).move(0, -0.80, 0), block(0.50, 0.08, 0.50, "Iron").move(0, -0.55, 0), block(0.50, 0.08, 0.50, "Iron").move(0, -1.08, 0), v.bar((0, -0.36, 0), (0, 0, 0), 0.07, "Iron")]
    return b.oiled(join(m), 2340, 0.4)


def cloth(seed):
    """돌가루를 막으려고 두른 삼베 15도. 위는 줄에 꿰였고 자락은 해졌다. y 0이 자락이다."""
    q, y = np.linspace(-7.7, 7.7, 41), np.linspace(0, 1, 19)
    dice = np.random.default_rng(seed)
    a, b0 = dice.uniform(0, 6, 2)
    def on(i, j):
        t = y[j]
        s = q[i] / 7.5 * math.pi  # 이웃 자락과 끝이 맞는다
        fold = (0.10 * np.cos(5 * s) + 0.05 * np.cos(9 * s + a) * np.cos(s / 2)) * (1.15 - 0.7 * t) + 0.10 * math.sin(math.pi * t)
        sag = -0.09 * (1 - math.cos(4 * s)) * t ** 9
        fray = 0.16 * abs(math.sin(7.3 * s + b0)) * (1 - t) ** 12
        return at(CLOTH - fold, q[i], t * CLOTH_HIGH + sag + fray)
    points = [on(i, j) for j in range(len(y)) for i in range(len(q))]
    n = len(q)
    uv = [(q[i] * 0.22, y[j] * 5.4) for j in range(len(y)) for i in range(n)]
    faces = [(j * n + i, j * n + i + 1, (j + 1) * n + i + 1, (j + 1) * n + i) for j in range(len(y) - 1) for i in range(n - 1)]
    face = v.smooth(v.quads(points, faces, "Hewn", uv), 60).tint(0.92, 0.78, 0.55)
    back = v.Mesh(face.p[:, ::-1] + 0, -face.n[:, ::-1], face.u[:, ::-1], face.m, face.c[:, ::-1])
    m = join([face, back])
    n = 0.5 + 0.5 * g.solid_noise(m.p * (1, 0.3, 1), 0.9, seed)
    g.blend(m, b.ease(0.3, 0.9, n) * 0.5, (0.62, 0.56, 0.48))
    g.blend(m, b.ease(1.6, 0.0, m.p[..., 1]) * 0.6, DUST)
    m.c = np.clip(m.c, 0, 1)
    line = [beam(at(CLOTH, p, CLOTH_HIGH + 0.02), at(CLOTH, p + 5.1, CLOTH_HIGH + 0.02), 0.09, 0.09, "Iron", detail=0) for p in (-7.5, -2.5, 2.5)]
    line += [beam(at(CLOTH + 0.14, -7.5, 0.65), at(CLOTH + 0.14, -7.5, CLOTH_HIGH + 0.10), 0.16, 0.16, "Oak", detail=1), hung(block(0.22, 0.30, 0.40, "Iron"), -7.5, 0.95, CLOTH + 0.14)]
    return join([m, b.wooden(line, seed + 3)])


def sill():
    """벽에서 내민 돌 턱. 윗면이 y 0이고 가운데가 원점이며 x가 바깥이다."""
    m = [stone(1.95, 0.24, 0.80, 90, 0.05, 0.16, 8, "Hewn").move(0.05, -0.12, z) for z in (-0.41, 0.41)]
    m += [stone(1.2, 0.36, 0.5, 70, 0.05, 0.15, 7, "Mossy").move(0.5, -0.42, z) for z in (-0.4, 0.4)]
    m.append(stone(0.7, 0.4, 0.9, 70, 0.05, 0.15, 7, "Rubble").move(0.75, -0.78, 0))
    return b.finish(m, 2350)


def half_stone(side):
    """문을 누르는 돌의 한쪽. 밑의 가운데가 원점이고, 갈라진 낯은 `side`의 반대쪽이다."""
    w, h, d = 1.62, 2.02, 1.32
    m = v.refine(block(w, h, d), 0.20)
    p = m.p
    cut = np.clip(-side * p[..., 2] / (d / 2), 0, 1)
    seam = 0.10 * np.sin(p[..., 1] * 3.7 + 0.6) + 0.06 * np.sin(p[..., 1] * 9.1 + p[..., 0] * 2.0) + 0.05 * np.sin(p[..., 0] * 5.0)
    p[..., 2] += seam * cut ** 3
    worn = 0.10 * g.solid_noise(p, 0.9, 2360) + 0.05 * g.solid_noise(p, 2.7, 2361)
    p += p / np.linalg.norm(p * (1, 0.8, 1), axis=-1, keepdims=True) * (worn * (1 - cut ** 4))[..., None]
    round_ = np.maximum(np.abs(p[..., 0]) / (w / 2) + np.maximum(side * p[..., 2], 0) / (d / 2) - 1.45, 0)
    p[..., [0, 2]] *= (1 - 0.30 * round_)[..., None]
    m = v.smooth(skinned(m.move(0, h / 2, 0), "Hewn"), 34)
    # 정 자국과, 들어 옮기던 쇠고리
    extra = [hung(v.hoop(0.16, 0.055), 0, 0, 0).move(-0.25, 0, 0).spin(90).move(-0.83, 1.35, side * 0.12), block(0.10, 0.18, 0.18, "Iron").move(-0.82, 1.52, side * 0.12)]
    m = b.finish([m] + extra, 2362)
    line = b.ease(0.05, 0.0, np.abs(np.abs(m.p[..., 2]) - 0.36)) + b.ease(0.05, 0.0, np.abs(m.p[..., 1] - 1.55))
    m = m.tint(1.32, 1.20, 0.98)
    g.blend(m, np.clip(line, 0, 1) * 0.55 * (np.abs(m.n[..., 0]) > 0.5), (0.70, 0.34, 0.22))  # 켤 자리를 그은 붉은 먹줄
    g.blend(m, b.ease(0.8, 1.0, cut_of(m, side, d)) * 0.85, (1.5, 1.44, 1.32))
    m.c = np.clip(m.c, 0, 1)
    return m


def cut_of(m, side, d):
    return np.clip(-side * m.n[..., 2], 0, 1) * (-side * m.p[..., 2] > d * 0.30)


def chisel():
    """정. 끝이 y 0이다."""
    m = [turned([(0.0, 0.015), (0.35, 0.075), (0.42, 0.085), (1.05, 0.085), (1.08, 0.13), (1.17, 0.145), (1.20, 0.10), (1.20, 0.0)], "Iron", 12)]
    return b.oiled(v.refine(join(m), 0.2), 2370, 0.3)


def maul():
    """굴대에 매달린 메. 굴대가 원점이고 머리는 +z로 2.72 떨어져 밑을 친다."""
    m = [beam((0, 0, -0.75), (0, 0, 2.95), 0.18, 0.22, "Oak", detail=2)]
    m.append(turned([(-0.42, 0.0), (-0.42, 0.25), (-0.36, 0.28), (0.36, 0.28), (0.42, 0.25), (0.42, 0.0)], "Oak", 20).tint(0.8).move(0, 0, 2.72))
    m += [turned([(y - 0.05, 0.27), (y - 0.05, 0.305), (y + 0.05, 0.305), (y + 0.05, 0.27)], "Iron", 20).move(0, 0, 2.72) for y in (-0.33, 0.33)]
    m += [turned([(-0.22, 0.0), (-0.22, 0.085), (0.22, 0.085), (0.22, 0.0)], "Iron", 12).spin(90, "z"), block(0.26, 0.30, 0.30, "Iron")]
    m += [block(0.24, 0.28, 0.08, "Iron").move(0, 0, z) for z in (-0.62, 0.7, 2.36)]
    m.append(stone(0.34, 0.34, 0.34, 60, 0.04, 0.1, 6).move(0, -0.28, -0.62))
    return b.wooden(m, 2380, 0.5)


def post():
    """메를 멘 기둥 한 쌍. 발치가 원점이고 굴대는 y 2.95에 x로 걸린다. 꼭대기에 기름 접시가 있다."""
    m = [beam((x, 0, 0), (x, 3.2, 0), 0.20, 0.34, "Oak", (0, 0, 1), 2) for x in (-0.27, 0.27)]
    m += [beam((-0.42, 3.22, 0), (0.42, 3.22, 0), 0.40, 0.16, "Oak", detail=1), beam((-0.45, 0.62, 0), (0.45, 0.62, 0), 0.16, 0.20, "Dark", detail=1)]
    m += [block(0.10, 0.30, 0.42, "Iron").move(x, 2.95, 0) for x in (-0.36, 0.36)]
    m += [stone(1.05, 0.26, 1.0, 90, 0.04, 0.15, 8).move(0, 0.10, 0)]
    m.append(turned([(3.30, 0.0), (3.30, 0.10), (3.36, 0.10), (3.42, 0.22), (3.52, 0.27), (3.52, 0.24), (3.44, 0.17), (3.44, 0.0)], "Brass", 20))
    return b.wooden(m, 2390, 0.6)


def shutter():
    """문을 막은 내리닫이. 밑의 가운데가 원점이고 -x를 본다. 쇠 혀가 돌 밑에 물렸다."""
    m = []
    cut = g.split(3.5, 0.32, 0.46) - 1.75
    for z0, z1 in zip(cut, cut[1:]):
        m.append(beam((0, 0.05, (z0 + z1) / 2), (0, 3.45, (z0 + z1) / 2), z1 - z0 - 0.014, 0.10, "Dark" if g.dice.random() < 0.4 else "Oak", (1, 0, 0), 1).tint(g.dice.uniform(0.6, 1.0)))
    for y in (0.35, 1.75, 3.15):
        m.append(beam((-0.10, y, -1.78), (-0.10, y, 1.78), 0.12, 0.30, "Oak", detail=1))
        m += [block(0.06, 0.12, 0.12, "Iron").move(-0.19, y, z) for z in np.linspace(-1.5, 1.5, 6)]
    m.append(beam((-0.10, 0.45, -1.5), (-0.10, 3.0, 1.5), 0.20, 0.10, "Oak", (1, 0, 0), 1))
    m.append(block(1.9, 0.07, 0.42, "Iron").move(-0.98, 0.045, 0))
    return b.wooden(m, 2400, 0.6)


def track():
    """내리닫이의 두 홈대와 위의 멍에. 밑의 가운데가 원점이다."""
    m = [beam((0, 0, z), (0, 6.75, z), 0.26, 0.24, "Oak", detail=1) for z in (-1.98, 1.98)]
    m += [block(0.30, 0.10, 0.30, "Iron").move(0, y, z) for y in (0.8, 3.6, 6.2) for z in (-1.98, 1.98)]
    m.append(beam((-0.04, 6.8, -2.3), (-0.04, 6.8, 2.3), 0.34, 0.34, "Oak", detail=1))
    m += [stone(0.42, 0.30, 0.42, 50, 0.04, 0.12, 6).move(0.05, 0.12, z) for z in (-1.98, 1.98)]
    return b.wooden(m, 2410)


def hammer(seed, fresh):
    m = [turned([(0, 0.022), (0.16, 0.026), (0.42, 0.020)], "Oak", 8).tint(*((1.0, 0.86, 0.60) if fresh else (0.5,))), block(0.22, 0.10, 0.10, "Iron").move(0, 0.42, 0)]
    return m


def stool(fresh, seed):
    """석공의 걸상과 다듬던 돌, 망치. `fresh`면 자루가 새것이고 손때가 없다."""
    m = [turned([(0.40, 0.0), (0.40, 0.23), (0.45, 0.25), (0.47, 0.23), (0.47, 0.0)], "Oak", 18).tint(0.9 if fresh else 0.6)]
    for k in range(3):
        q = 120 * k + 20
        m.append(beam(at(0.24, q, 0.0), at(0.13, q, 0.42), 0.055, 0.055, "Oak", detail=0).tint(0.9 if fresh else 0.6))
    m.append(stone(0.62, 0.42, 0.50, 120, 0.03, 0.10, 9, "Hewn").move(-0.75, 0.21, 0.05))
    m += [p.spin(82, "z").spin(35).move(-0.62, 0.45, 0.02) for p in hammer(seed, fresh)]
    m.append(v.bar((-0.95, 0.44, 0.10), (-0.70, 0.45, 0.22), 0.028, "Iron"))
    for _ in range(9):
        z = g.dice.uniform(0.05, 0.15)
        m.append(stone(z, z * 0.6, z * 0.8, 14, 0.01, 0.04, 2, "Hewn").spin(g.dice.uniform(0, 360)).move(-0.7 + g.dice.normal(0, 0.35), z * 0.25, g.dice.normal(0, 0.35)))
    return dusty(b.wooden(m, seed, 0.4), seed + 2)


def chips():
    """돌을 켜고 남은 조각의 무더기."""
    m = []
    for _ in range(46):
        z = g.dice.uniform(0.07, 0.34)
        r, q = abs(g.dice.normal(0, 0.55)), g.dice.uniform(0, 360)
        m.append(stone(z, z * 0.55, z * 0.8, 24, 0.02, 0.07, 4, "Hewn" if g.dice.random() < 0.7 else "Rubble").spin(g.dice.uniform(-25, 25), "x").spin(g.dice.uniform(0, 360)).move(*at(r, q, max(0.42 - 0.45 * r, 0) * g.dice.uniform(0.2, 1.0) + z * 0.2)))
    return dusty(b.finish(m, 2440), 2441, 0.1, 0.8)


def lantern():
    """이의 밑에 매단 등. 고리가 원점이고 불은 y -0.52에 앉는다."""
    m = [v.bar((0, 0.06, 0), (0, -0.16, 0), 0.03, "Iron"), v.hoop(0.05, 0.02).move(0, -0.18, 0)]
    m += [turned([(-0.32, 0.17), (-0.22, 0.03), (-0.20, 0.0)], "Iron", 10), turned([(-0.34, 0.0), (-0.34, 0.18), (-0.31, 0.18)], "Iron", 10)]
    m += [v.bar(at(0.14, q, -0.33), at(0.12, q, -0.72), 0.022, "Iron") for q in range(0, 360, 60)]
    m += [turned([(-0.78, 0.0), (-0.78, 0.12), (-0.72, 0.15), (-0.69, 0.15), (-0.69, 0.0)], "Iron", 10), turned([(-0.69, 0.0), (-0.69, 0.05), (-0.58, 0.045), (-0.57, 0.0)], "Oak", 8).tint(1.5, 1.4, 1.1)]
    return b.oiled(join(m), 2450, 0.3)


MODELS = {
    "DruBarrel": barrel, "DruTooth": lambda: tread(-SPREAD, SPREAD, 2310), "DruToothB": lambda: tread(-SPREAD, SPREAD, 2314), "DruShelf": lambda: tread(*SHELF, 2317),
    "DruComb": comb, "DruRail": rail, "DruWeight": weight, "DruCloth": lambda: cloth(2345), "DruClothB": lambda: cloth(2348), "DruSill": sill,
    "DruStoneL": lambda: half_stone(-1), "DruStoneR": lambda: half_stone(1), "DruChisel": chisel, "DruMaul": maul, "DruPost": post, "DruShutter": shutter, "DruTrack": track,
    "DruStool": lambda: stool(False, 2420), "DruStoolNew": lambda: stool(True, 2430), "DruChips": chips, "DruLantern": lantern,
}

if __name__ == "__main__":
    b.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
