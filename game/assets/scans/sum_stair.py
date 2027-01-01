"""끝 층 "남탑 꼭대기"의 안. 처음으로 열린 돌계단과 그것을 두른 벽, 마감돌이 물린 둥근 천장, 문짝, 창가의 물건이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/sum_stair.py -- game/assets/scans/sum_stair.glb [이름,이름]

- 디딤돌과 천장은 탑의 축이 원점이고 +x가 바깥이다. 디딤돌은 윗면이 y 0이다. 벽은 밑의 가운데가 원점이고 낯이 +z다.
- 벽은 탑을 쌓아 올린 해마다 돌이 다르다: 다듬은 돌, 막돌과 참나무 띠, 비계 구멍이 남은 데, 창을 내려다 막은 데, 금을 쇠로 동여맨 데. 식구가 앉은 네 창은 돌을 들이던 큰 창이다.
- 첫 층참의 문(`SumGate`)은 탑의 축이 원점이고 문의 낯이 0도다. +z가 내려가는 쪽이다.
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
from steeple import stain  # noqa: E402
from sum_ramp import HEMP, at  # noqa: E402
from village import beam, block, join  # noqa: E402

BAY, TALL = 4.56, 5.4  # 벽 한 칸(22.5도). `summit/stair.rs`의 `TIER`다
STEP = 4.4  # 디딤돌 하나의 각(도)
DOOR = (1.34, 2.62)  # 아래 문의 반폭과 높이
NOOK = (1.42, 0.95, 2.75)  # 큰 창의 반폭, 창턱, 홍예가 시작하는 높이


def step(kind):
    """벽에서 가운데로 내민 한 단. 돌 서넛을 이어 놓았다. +z가 내려가는 쪽이라 거기 코가 있고, 뒤는 윗단의 코 밑이라 어둡다.
    아무도 밟지 않아 모서리가 살아 있다."""
    cut, m = 5.94 + g.split(5.56, 1.05, 2.1), []
    for a, c in zip(cut, cut[1:]):
        t = stone(c - a - 0.012, 0.34 + g.dice.uniform(0, 0.06), 1.0, 90, 0.018, 0.07, 5, "Hewn")
        m.append(t.move((a + c) / 2, -t.p[..., 1].max() - g.dice.uniform(0, 0.012), 0))
    m = v.refine(join(m), 0.26)
    t = m.p[..., 2].copy()
    m.p[..., 2] *= m.p[..., 0] * math.radians(STEP + 0.7)
    m = steeple.done(m, 12000 + kind, -9)
    m.c *= np.where(m.n[..., 1:2] > 0.5, (1.14, 1.0, 1.12), 1.0)  # 볕이 들지 않던 디딤에는 이끼가 없다
    top = v.ease(0.4, 0.8, m.n[..., 1])
    rough = 0.05 * g.solid_noise(m.p, 1.4, 12050 + kind)
    g.blend(m, top * v.ease(0.02, -0.34, t + rough), (0.34, 0.32, 0.31))  # 윗단 밑의 그늘과 먼지
    g.blend(m, top * v.ease(0.30, 0.44, t + rough), (1.55, 1.48, 1.34))  # 볕을 받는 코
    g.blend(m, v.ease(0.3, 0.7, m.n[..., 2]), (0.50, 0.48, 0.46))
    m.c = np.clip(m.c, 0, 1)
    return m


def reveal(half, low, high, deep=1.5):
    """뚫린 데의 옆낯. 벽의 두께만큼 돌을 물려 쌓았다."""
    m = []
    for s in (-1, 1):
        # 돌과 돌의 틈은 회로 메워져 있다. 바깥이 새어 보이지 않는다.
        m.append(stone(0.3, high - low + 0.1, deep - 0.06, 60, 0.02, 0.03, 4).move(s * (half + 0.20), (low + high) / 2, -deep / 2 - 0.04).tint(0.50, 0.47, 0.42))
        y = low
        while y < high - 0.05:
            tall = min(g.dice.uniform(0.34, 0.52), high - y)
            z = -0.05
            while z > -deep:
                long = min(g.dice.uniform(0.45, 0.95), deep + z + 0.02)
                m.append(stone(0.5, tall - 0.012, long - 0.012, 40, 0.025, 0.07, 4).move(s * (half + 0.24), y + tall / 2, z - long / 2))
                z -= long
            y += tall
    return m


def around(hole, high=TALL):
    """뚫린 칸의 뒤를 메우는 어둠. `hole`은 반폭, 밑, 위다."""
    half, low, top = hole
    side = BAY / 2 - half - 0.2
    m = [k.dark(side, high, 0.3, s * (BAY / 2 - side / 2), high / 2, -0.3, 0.4) for s in (-1, 1)] + [k.dark(BAY, high - top, 0.3, 0, (high + top) / 2, -0.3, 0.4)]
    return m + ([k.dark(BAY, low - 0.2, 0.3, 0, low / 2 - 0.1, -0.3, 0.4)] if low > 0.1 else [])


def bay(kind):
    """안벽 한 칸. 0 다듬은 큰 돌, 1 좁은 창이 난 데, 2 물이 흐른 데, 3 막돌에 참나무 띠를 물린 데, 4 비계 구멍과 잘라 낸 들보가 남은 데, 5 창을 내려다 막은 데, 6 금을 쇠로 동여매고 새 돌로 때운 데."""
    seed, path = 12100 + 60 * kind, k.straight(BAY)
    course, long = ((0.52, 0.86), (0.9, 2.0)) if kind in (0, 6) else ((0.20, 0.40), (0.30, 0.95)) if kind == 3 else ((0.38, 0.70), (0.6, 1.5))
    hole = []
    if kind == 1:
        hole = [(BAY / 2, lambda y: 0.60 if y < 3.0 else math.sqrt(max(0.36 - (y - 3.0) ** 2, 0)), 0.9, 3.6)]
    if kind == 5:
        hole = [(BAY / 2, lambda y: 0.95 if y < 2.7 else math.sqrt(max(0.9 - (y - 2.7) ** 2, 0)), 0.8, 3.66)]
    if kind in (1, 5):  # 창으로 하늘이 보이게 뒤를 막지 않는다
        m = [loft.clad(path, 0.0, lambda s: TALL, None, hole, course, long, (-0.02, 0.09))]
    else:
        m = k.ashlar(path, 0.0, TALL, seed, -0.3, (), course, long)
    if kind == 1:
        m += around((0.62, 0.9, 3.62)) + reveal(0.60, 0.9, 3.1) + [k.dark(1.5, 0.1, 1.1, 0, 3.7, -0.55, 1.1), k.dark(1.4, 0.12, 1.5, 0, 0.80, -0.75, 1.3)]
        m.append(g.framed(path, BAY / 2, 0.9, 0.60, 2.1, 54).move(0, 0, 0.05))
        m.append(stone(1.9, 0.20, 0.9, 110, 0.04, 0.12, 7).move(0, 0.78, 0.12))
    else:
        m.append(k.dark(BAY, TALL, 0.3, 0, TALL / 2, -0.3 - 0.35 * (kind == 5), 0.4))
    if kind == 3:
        for y in (1.55, 4.15):
            m.append(beam((-BAY / 2 - 0.05, y, 0.03), (BAY / 2 + 0.05, y, 0.03), 0.26, 0.24, "Oak", (0, 1, 0), 2).tint(g.dice.uniform(0.75, 1.0)))
            m += [block(0.30, 0.34, 0.04, "Iron").move(x, y, 0.16) for x in (-1.5, 1.3)] + [block(0.07, 0.07, 0.05, "Iron").spin(45, "z").move(x, y + d, 0.19) for x in (-1.5, 1.3) for d in (-0.1, 0.1)]
    if kind == 4:
        for x, y in ((-1.3, 1.3), (0.9, 1.3), (-1.3, 3.7), (0.9, 3.7)):
            m += [k.dark(0.30, 0.34, 0.10, x, y, 0.06, 0.04), stone(0.66, 0.20, 0.34, 40, 0.03, 0.08, 4).move(x, y + 0.28, 0.06)]
        for x, y, out in ((0.9, 1.3, 0.62), (-1.3, 3.7, 0.34)):  # 톱으로 자르고 남은 가로장
            m.append(beam((x, y, -0.1), (x, y - 0.02, out), 0.21, 0.23, "Oak", detail=2).tint(1.0, 0.92, 0.80))
        m.append(v.rope([(0.80, 1.44, 0.44), (1.02, 1.44, 0.44), (1.04, 1.16, 0.45), (0.98, 0.62, 0.42), (0.90, 0.40, 0.34)], 0.03).tint(*HEMP))
    if kind == 5:  # 문설주와 홍예만 세우고 막돌로 막았다
        inside = loft.clad((path[0] * (0.44, 1), path[1]), 0.8, lambda s: 3.7 - 0.9 * ((s - 1.0) / 1.0) ** 2, None, (), (0.18, 0.34), (0.25, 0.6), (-0.04, 0.05))
        m += [inside.move(0, 0, -0.26).tint(0.92, 0.86, 0.80), k.dark(2.1, 3.0, 0.1, 0, 2.2, -0.42, 0.12)]
        m += [g.framed(path, BAY / 2, 0.8, 0.95, 1.9, 54).move(0, 0, 0.05), stone(2.7, 0.22, 0.6, 110, 0.04, 0.12, 7).move(0, 0.70, 0.02)]
    if kind == 6:
        for x, y in ((-0.5, 4.2), (-0.2, 2.9), (0.25, 1.7)):  # 금을 건너지른 꺾쇠
            m += [block(1.0, 0.10, 0.05, "Iron").spin(-14, "z").move(x, y, 0.13)] + [block(0.12, 0.26, 0.08, "Iron").spin(-14, "z").move(x + d * 0.47, y - d * 0.12, 0.13) for d in (-1, 1)]
        # 금은 꺾이며 내려가고 아래로 갈수록 가늘어진다.
        turns = [(-0.75, 5.35), (-0.52, 4.72), (-0.62, 4.30), (-0.30, 3.62), (-0.36, 3.10), (-0.02, 2.48), (-0.08, 2.05), (0.24, 1.42), (0.30, 0.95)]
        for n, ((x, y), (u, w)) in enumerate(zip(turns, turns[1:])):
            m.append(k.dark(0.055 - 0.005 * n, math.hypot(u - x, w - y) + 0.03, 0.03, 0, 0, 0, 0.03).spin(math.degrees(math.atan2(u - x, y - w)), "z").move((x + u) / 2, (y + w) / 2, 0.08))
    m = steeple.done(join(m), seed + 9, -9)
    if kind in (2, 4, 6):
        for x, top, long in {2: ((0.5, 5.2, 4.4), (-1.4, 4.0, 2.6)), 4: ((0.9, 1.1, 1.0), (-1.3, 3.4, 2.4)), 6: ((-0.2, 2.8, 2.4),)}[kind]:
            stain(m, x, top, long, 0.6, (0.50, 0.55, 0.42) if kind != 6 else steeple.RUST, seed + int(x * 10) + 31)
    m.c = np.clip(m.c, 0, 1)
    return m


def nook(kind):
    """식구가 앉은 큰 창. 마룻돌과 갈비돌을 들이던 데라 창살이 없고 벽이 두꺼워 걸터앉을 턱이 깊다. 0은 돌 홍예, 1은 참나무 들보를 얹은 네모난 창에 덧문 한 짝이 남았다."""
    seed, path, (half, sill, spring) = 12600 + 60 * kind, k.straight(BAY), NOOK
    top = spring + half if kind == 0 else 3.95
    wide = (lambda y: half if y < spring else math.sqrt(max(half ** 2 - (y - spring) ** 2, 0))) if kind == 0 else lambda y: half
    m = [loft.clad(path, 0.0, lambda s: TALL, None, [(BAY / 2, wide, sill, top)], (0.38, 0.70), (0.6, 1.5), (-0.02, 0.09))]
    m += around((half, sill, top)) + reveal(half, sill, spring + 0.2 if kind == 0 else top)
    # 턱은 길이 쪽으로 한 뼘 나왔고 앉은 자리가 닳았다.
    for x, w in ((-0.98, 1.05), (0.12, 1.12), (1.14, 0.90)):
        m += [stone(w - 0.015, 0.24, 1.02, 100, 0.05, 0.12, 7).move(x, sill - 0.12, -0.28), stone(w - 0.015, 0.22, 0.80, 60, 0.05, 0.12, 6).move(x + 0.05, sill - 0.13, -1.18)]
    m.append(stone(half * 2 + 0.3, 0.2, 1.62, 60, 0.02, 0.03, 4).move(0, sill - 0.145, -0.75).tint(0.55, 0.51, 0.45))
    m += [stone(0.50, 0.46, 0.34, 60, 0.05, 0.14, 6).move(x, sill - 0.46, 0.06) for x in (-1.15, 1.15)]
    if kind == 0:
        m.append(g.framed(path, BAY / 2, sill, half, spring - sill, 60).move(0, 0, 0.05))
        for z in (-0.70, -1.15):  # 홍예의 속
            n = 13
            for q in range(n):
                a = math.pi * (q + 0.5) / n
                r = half + 0.2
                m.append(g.set_(stone(math.pi * r / n - 0.006, 0.44, 0.47, 36, 0.03, 0.08, 4), (r * math.cos(a), spring + r * math.sin(a), z), (math.sin(a), -math.cos(a), 0)))
    else:
        for z in (-0.02, -0.52, -1.04):
            m.append(beam((-half - 0.48, top + 0.17, z), (half + 0.48, top + 0.15, z), 0.46, 0.36, "Oak", detail=2).tint(g.dice.uniform(0.7, 0.95)))
        m += [g.leaf(0.94, 2.9).spin(74).move(-half + 0.14, sill + 0.05, -0.98)]
        m += [block(0.5, 0.07, 0.05, "Iron").spin(74).move(-half + 0.16, y, -0.72) for y in (1.5, 3.3)]
    m = steeple.done(join(m), seed + 9, -9)
    for x in (-0.9, 1.0):
        stain(m, x, sill - 0.2, 0.9, 0.4, (0.50, 0.55, 0.42), seed + int(x * 10) + 31)
    m.c = np.clip(m.c, 0, 1)
    return m


def pier():
    """갈비를 받아 내리는 벽기둥. 발치의 굽에서 높이 16.2의 내민돌까지다. 낯이 +z다."""
    m, y = [stone(1.25, 0.62, 0.66, 130, 0.05, 0.14, 8).move(0, 0.31, 0.05), stone(1.05, 0.34, 0.54, 110, 0.05, 0.12, 7).move(0, 0.79, 0.03)], 0.96
    while y < 14.9:
        tall = g.dice.uniform(0.46, 0.80)
        m.append(stone(0.80 + g.dice.uniform(-0.03, 0.03), tall - 0.014, 0.46, 60, 0.05, 0.13, 6).move(g.dice.uniform(-0.012, 0.012), y + tall / 2, 0.0))
        y += tall
    for w, d in ((0.95, 0.56), (1.15, 0.78), (1.35, 1.02)):
        m.append(stone(w, 0.42, d, 110, 0.05, 0.12, 7).move(0, y + 0.21, 0.0))
        y += 0.42
    m = steeple.done(join(m), 12700, 0)
    stain(m, 0.1, 9.0, 5.0, 0.5, (0.50, 0.55, 0.42), 12711)
    m.c = np.clip(m.c, 0, 1)
    return m


def prop():
    """디딤돌 밑을 괸 버팀대. 벽기둥의 낯(-z 쪽이 벽)에서 비스듬히 뻗어 계단의 가운데를 받는다. 디딤돌의 밑면이 y 0이고 벽의 낯이 z 0이다."""
    m = [beam((0, -0.16, -0.1), (0, -0.16, 4.75), 0.30, 0.30, "Oak", detail=2), beam((0, -3.15, 0.05), (0, -0.25, 3.75), 0.26, 0.26, "Oak", detail=2), beam((0, -1.75, 0.02), (0, -0.28, 1.55), 0.18, 0.18, "Oak", detail=1)]
    m += [stone(0.72, 0.52, 0.66, 90, 0.05, 0.14, 7).move(0, -3.42, 0.16), block(0.34, 0.10, 0.36, "Iron").move(0, -0.18, 3.6), block(0.34, 0.36, 0.10, "Iron").move(0, -0.18, 0.5)]
    return b.wooden(m, 12720)


def floor():
    """바닥. 문 쪽으로 줄을 맞춰 깐 닳은 판돌이고, 기둥들이 선 가운데에는 마감돌을 재던 둥근 돌이 놓였다. 탑의 축이 원점이고 +x가 아래 문 쪽이다."""
    m = [s for s in loft.paved(-12.2, 12.2, -12.2, 12.2, 0.0, 0.24, 30) if 1.28 < np.hypot(*s.p.mean((0, 1))[[0, 2]]) < 12.6]
    m += [k.dark(25, 0.1, 25, 0, -0.16, 0, 0.14)]
    m.append(b.turned([(-0.2, 0.0), (-0.2, 1.42), (0.035, 1.42), (0.055, 1.38), (0.055, 0.0)], "Hewn", 40).tint(0.95, 0.90, 0.80))
    m = steeple.done(join(m), 12740)
    p = m.p
    r = np.hypot(p[..., 0], p[..., 2])
    g.blend(m, v.ease(0.5, 0.0, np.abs(p[..., 2] + 0.5 * np.sin(p[..., 0] * 0.35)) - 0.9) * (p[..., 0] > 2) * 0.5, (1.22, 1.16, 1.06))  # 문으로 난 발길
    g.blend(m, v.ease(9.8, 11.4, r + 0.5 * g.solid_noise(p, 0.8, 12741)) * 0.7, (0.55, 0.60, 0.42))
    m.c = np.clip(m.c, 0, 1)
    return m


def gate():
    """첫 층참의 문. 벽에서 가운데로 내민 돌칸막이에 홍예문이 났고, 그 속의 계단은 돌집으로 올라가며 어두워진다. 층참이 y 0이다."""
    path = (k.straight(5.66)[0] + (8.56, 0), k.straight(5.66)[1])
    half, spring, mid = 1.12, 1.95, 8.40 - 5.73
    wide = lambda y: half if y < spring else math.sqrt(max(half ** 2 - (y - spring) ** 2, 0))
    m = [loft.clad(path, -0.5, lambda s: 4.9, None, [(mid, wide, -0.6, spring + half)], (0.34, 0.62), (0.5, 1.3), (-0.02, 0.07)), g.framed(path, mid, 0.0, half, spring, 60).move(0, 0, 0.05)]
    m += [k.dark(1.4, 5.4, 0.3, 6.40, 2.2, -0.32, 0.1), k.dark(1.6, 5.4, 0.3, 10.5, 2.2, -0.32, 0.1), k.dark(5.6, 1.8, 0.3, 8.5, 4.0, -0.32, 0.1)]
    for n in range(7):  # 돌집으로 오르는 단. 벽을 따라 굽는다
        a = math.radians(3 + 3.4 * n)
        m.append(stone(2.7, 0.46, 0.62, 70, 0.02, 0.07, 5, "Hewn").tint(0.9 * 0.72 ** n).spin(math.degrees(a)).move(0, 0, 0).turn(np.eye(3), (8.4 * math.cos(a), -0.05 + 0.20 * n, -8.4 * math.sin(a))))
    back = k.dark(4.6, 5.0, 0.2, 8.4, 2.4, 0, 0.02).spin(24)
    back.m = np.full_like(back.m, v.SLOTS.index("Canvas"))
    m += [back] + [k.dark(0.3, 5.0, 3.35 + 0.65 * s, 8.4 + s * 1.55 - 0.45, 2.3, -1.72 - 0.32 * s, 0.12) for s in (-1, 1)] + [k.dark(3.4, 0.3, 2.7, 8.1, 3.4, -1.45, 0.08)]
    # 계단 쪽에서 올려다보이는 뒤와 밑. 문 속의 계단을 돌로 싸고 벽에서 내민 마룻돌이 받친다.
    rear = (k.straight(5.66)[0] - (8.56, 0), k.straight(5.66)[1])
    m.append(loft.clad(rear, -0.7, lambda s: 4.9, None, (), (0.34, 0.62), (0.5, 1.3), (-0.02, 0.07)).spin(180 + 26.8))
    m += [stone(5.5, 0.34, 0.95, 90, 0.02, 0.07, 5, "Hewn").move(8.5, -0.62, 0).spin(2.0 + 4.6 * n) for n in range(6)]
    # 안쪽 끝. 칸막이를 벽으로 되돌리는 굽은 낯이다.
    inner = k.curved(5.78, 14.0, True)
    m.append(loft.clad(inner, -0.5, lambda s: 5.4, None, (), (0.34, 0.62), (0.5, 1.3), (-0.02, 0.07)).spin(13.6))
    m.append(k.dark(0.25, 5.8, 3.2, 6.05 * math.cos(0.237), 2.3, -6.05 * math.sin(0.237), 0.1).spin(0))
    m += [stone(0.62, tall - 0.014, 0.50, 60, 0.05, 0.12, 6).move(5.98, y + tall / 2, 0.02) for y, tall in zip(np.arange(-0.5, 5.0, 0.55), [0.55] * 11)]
    return steeple.done(join(m), 12800, -9)


def port():
    """아래 문이 난 칸. 벽의 두께를 지나 턱으로 나선다. 문짝(`SumDoor`)은 게임이 단다."""
    (half, high), path = DOOR, k.straight(BAY)
    m = [loft.clad(path, 0.0, lambda s: TALL, None, [(BAY / 2, lambda y: half + 0.1, -0.1, high + 0.42)], (0.42, 0.76), (0.6, 1.6), (-0.02, 0.09))]
    m += around((half, 0.0, high + 0.2)) + reveal(half, 0.0, high, 1.6)
    for z in (-0.06, -0.60, -1.12, -1.5):
        m.append(beam((-half - 0.62, high + 0.19, z), (half + 0.62, high + 0.17, z), 0.50, 0.38, "Oak", detail=2).tint(g.dice.uniform(0.7, 0.95)))
    fill = loft.clad((path[0] * (2.9 / BAY, 1), path[1]), high + 0.30, lambda s: high - 0.37 + math.sqrt(1.76 ** 2 - min(abs(s - 1.45), 1.4) ** 2), None, (), (0.18, 0.32), (0.25, 0.6), (-0.04, 0.05))
    m += [fill.move(0, 0, -0.14).tint(0.90, 0.84, 0.78), stone(3.2, 1.3, 0.1, 60, 0.02, 0.03, 4).move(0, high + 0.85, -0.20).tint(1.1, 1.0, 0.9)]  # 홍예 밑은 막돌로 메웠다
    n, r = 11, half + 0.62  # 들보의 짐을 덜어 주는 홍예
    for q in range(n):
        a = math.pi * (0.16 + 0.68 * (q + 0.5) / n)
        m.append(g.set_(stone(0.68 * math.pi * r / n - 0.006, 0.40, 0.44, 50, 0.04, 0.10, 5), (r * math.cos(a), high - 0.35 + r * math.sin(a), -0.02), (math.sin(a), -math.cos(a), 0)))
    m += [stone(1.02, 0.24, 1.9, 120, 0.06, 0.12, 8).move(x, -0.125, -0.85) for x in (-1.04, 0.0, 1.04)]
    return steeple.done(join(m), 12860)


def slit():
    """창의 쇠살. 창 칸의 원점에 놓는다."""
    m = [g.rod((x, 0.9, -0.42), (x, 3.6 if abs(x) < 0.1 else 3.48, -0.42), 0.020) for x in (-0.36, 0.0, 0.36)] + [g.rod((-0.62, y, -0.42), (0.62, y, -0.42), 0.018) for y in (1.5, 2.2, 2.9)]
    return b.oiled(join(m), 12300, 0.6)


def dome():
    """둥근 천장의 한 낯(45도). 돌을 둥글게 켜켜이 물려 올렸고 갈비가 이음을 덮는다. 꼭대기에서는 바랜 쐐기돌의 테가 마감돌을 사방에서 문다. 마루가 y 0이라 밑으로 내려간다."""
    y = lambda r: -4.4 + 3.9 * (1 - ((r - 0.9) / 10.8) ** 2)
    r, a = np.linspace(11.7, 0.9, 16), np.linspace(-22.6, 22.6, 9)
    points = [(q * math.cos(math.radians(c)), y(q), -q * math.sin(math.radians(c))) for q in r for c in a]
    uv = [(math.radians(c) * max(q, 3.0) / 1.3, q / 1.3) for q in r for c in a]
    face = lambda i, j: i * 9 + j
    shell = v.quads(points, [(face(i, j), face(i + 1, j), face(i + 1, j + 1), face(i, j + 1)) for i in range(15) for j in range(8)], "Hewn", uv)
    if shell.n[0, 0, 1] > 0:
        shell = v.Mesh(shell.p[:, ::-1], -shell.n[:, ::-1], shell.u[:, ::-1], shell.m, shell.c[:, ::-1])
    m = [shell.tint(0.20, 0.18, 0.15)]
    slope = lambda p, c: np.array((c - p, y(c) - y(p), 0))
    # `p`에서 `c`까지의 켜에서 `a`도에 물린 돌. 낯이 방 쪽이고 켜와 켜의 이음은 어긋난다.
    def laid(p, c, a, wide, thick, sink, tone):
        t = stone(wide, np.linalg.norm(slope(p, c)) - 0.014, thick, 60, 0.03, 0.09, 5)
        t.p[..., 0] *= 1 - 2 * t.p[..., 1] / np.linalg.norm(slope(p, c)) * (p - c) / (p + c)  # 가운데로 갈수록 좁다
        t = g.set_(t, ((p + c) / 2, (y(p) + y(c)) / 2 + sink, 0), (0, 0, 1), slope(p, c)).spin(a)
        m.append(t.tint(*(tone * np.array((1.0, 0.95, 0.86)))))
    cut = [11.7, 10.6, 9.6, 8.5, 7.5, 6.6, 5.6, 4.7, 3.8, 3.0, 2.1]
    for n, (p, c) in enumerate(zip(cut, cut[1:])):
        mid = math.radians(45) * (p + c) / 2
        edge = g.split(mid, 0.8, 1.9) if mid > 2.0 else np.array((0, mid * (0.4 + 0.2 * (n % 2)), mid))
        for s0, s1 in zip(edge, edge[1:]):
            laid(p, c, math.degrees((s0 + s1) / 2 / mid * math.radians(45)) - 22.5, s1 - s0 - 0.014, 0.30, 0.10 + g.dice.uniform(-0.02, 0.02), g.dice.uniform(0.80, 1.05))
    # 마감돌을 무는 테: 밖으로 벌어진 큰 쐐기돌 둘과 그 둘레의 띠.
    for a in (-11.25, 11.25):
        t = stone(1.0, 1.26, 0.66, 130, 0.03, 0.06, 6)
        t.p[..., 0] *= (1.47 - t.p[..., 1]) * math.radians(22.5) * 0.985
        m.append(g.set_(t, (1.47, -0.66, 0), (0, 0, 1), (-1, 0, 0)).spin(a).tint(1.30, 1.22, 1.06))
        m.append(stone(0.30, 0.46, 2.25 * math.radians(22.5) - 0.01, 70, 0.05, 0.05, 4).move(2.25, -0.72, 0).spin(a).tint(1.1, 1.02, 0.88))
    q = np.linspace(11.6, 2.35, 10)
    for p, c in zip(q, q[1:]):
        one, two = np.array((p, y(p) - 0.16, 0)), np.array((c, y(c) - 0.16, 0))
        m.append(g.set_(stone(np.linalg.norm(two - one) - 0.012, 0.44, 0.48, 60, 0.03, 0.09, 5), (one + two) / 2, two - one).spin(-22.5))
    m = steeple.done(join(m), 12340, -9)
    m.c = np.clip(m.c, 0, 1)
    return m


def door():
    """참나무 문짝 하나. 돌쩌귀 쪽의 밑이 원점이고 +x로 뻗으며 -z를 본다."""
    return b.oiled(v.refine(g.leaf(DOOR[0], DOOR[1] - 0.04), 0.4), 12400, 0.45).move(DOOR[0] / 2, 0.02, 0)


def pack():
    """그렝이가 내려놓은 지게. 벽에 비스듬히 기댔다."""
    m = [beam((s * 0.20, 0, 0), (s * 0.13, 1.25, 0), 0.07, 0.07, "Oak", (0, 0, 1)) for s in (-1, 1)] + [beam((-0.19 + 0.02 * n, 0.22 + 0.3 * n, 0), (0.19 - 0.02 * n, 0.22 + 0.3 * n, 0), 0.05, 0.05, "Oak") for n in range(4)]
    m += [beam((s * 0.17, 0.42, 0), (s * 0.19, 0.62, 0.55), 0.06, 0.06, "Oak") for s in (-1, 1)] + [v.rope([(0.15, 1.0, -0.02), (0.0, 0.85, -0.12), (-0.15, 1.0, -0.02)], 0.02)]
    return b.oiled(v.refine(join(m), 0.3), 12420, 0.4).spin(-14, "x")


def kit():
    """볕뉘의 바구니. 무명 두루마리와 쪼갠 부목이 들었다."""
    m = []
    for n in range(7):
        q = np.linspace(0, 2 * math.pi, 22)[:-1]
        r = 0.20 + 0.012 * n
        m.append(v.rope([(r * math.cos(t), 0.03 + 0.045 * n + 0.008 * math.sin(6 * t + n * 3), r * math.sin(t)) for t in q], 0.027, True).tint(0.50, 0.38, 0.24))
    m += [b.turned([(-0.09, 0.0), (-0.09, 0.058), (0.09, 0.058), (0.09, 0.0)], "Canvas", 16).spin(90, "z").spin(a).move(x, 0.33, z).tint(0.95, 0.90, 0.80) for x, z, a in ((-0.07, 0.05, 20), (0.06, 0.08, -35), (0.02, -0.08, 70))]
    m += [beam((0.10 + 0.03 * n, 0.10, -0.10 + 0.05 * n), (0.16 + 0.05 * n, 0.66 - 0.05 * n, -0.16 + 0.05 * n), 0.045, 0.014, "Oak").tint(1.25, 1.12, 0.92) for n in range(4)]
    return b.oiled(v.refine(join(m), 0.12), 12440, 0.35)


def net():
    """걷어서 개켜 놓은 그물."""
    m = []
    for n in range(7):
        w, d = 0.55 - 0.02 * n, 0.36 - 0.015 * n
        q = np.linspace(0, 2 * math.pi, 17)[:-1]
        m.append(v.rope([(w * math.copysign(abs(math.cos(t)) ** 0.5, math.cos(t)) + 0.02 * math.sin(5 * t + n), 0.03 + 0.05 * n + 0.012 * math.sin(3 * t + n), d * math.copysign(abs(math.sin(t)) ** 0.5, math.sin(t))) for t in q], 0.026, True))
        m += [v.rope([(x, 0.03 + 0.05 * n, -d), (x + 0.05, 0.04 + 0.05 * n, d)], 0.018) for x in np.linspace(-w * 0.8, w * 0.8, 5)]
    return g.shaded(join(m).tint(*HEMP), far=0.4, rays=8, dark=0.35)


MODELS = {
    **{f"SumStep{n}": (lambda n=n: step(n)) for n in range(4)}, **{f"SumBay{n}": (lambda n=n: bay(n)) for n in range(7)}, **{f"SumNook{n}": (lambda n=n: nook(n)) for n in range(2)},
    "SumPier": pier, "SumProp": prop, "SumFloor": floor, "SumGate": gate, "SumPort": port, "SumSlit": slit, "SumDome": dome, "SumDoor": door,
    "SumPack": pack, "SumKit": kit, "SumNet": net,
}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
