"""종탑과 바깥 내리막에만 있는 것. 타고 오르는 종의 안장과 지렛대, 큰 종의 틀, 덧문, 비탈 회랑의 슬레이트 지붕과 그 위의 것이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/bel_peal.py -- game/assets/scans/bel_peal.glb [이름,이름]

- 연장은 `belfry.py`의 것이고 그림은 `belfry.glb`의 것을 함께 쓴다.
- 지붕은 x가 내려가는 쪽이고 걷는 윗면이 y 0이다. 폭은 `sim/src/belfry/slope.rs`의 `HALF`를 따른다.
- 지렛대의 치수는 `sim/src/belfry/peal.rs`의 `PIVOT`, `ARM`, `SADDLE`을 따른다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402
import village as v  # noqa: E402
import well  # noqa: E402
from belfry import beam, block, g, join, oiled, stone, turned, wooden  # noqa: E402

HALF, LONG = 3.2, 1.46


def roof(seed):
    """지붕 한 칸. 슬레이트 세 줄이 겹치고 밑에 널과 서까래가 있다."""
    m = []
    for row in range(3):
        x = -LONG / 2 + LONG / 3 * (row + 0.5)
        cut = g.split(2 * HALF, 0.34, 0.62) - HALF
        for z0, z1 in zip(cut, cut[1:]):
            if g.dice.random() < 0.035:
                continue
            tone = g.dice.uniform(0.62, 1.0)
            s = v.block(LONG / 3 + 0.16, 0.035, z1 - z0 - 0.012, "Slate").spin(g.dice.normal(0, 1.2)).spin(-3.4, "z")
            m.append(s.move(x, -0.02 + g.dice.uniform(-0.012, 0.008), (z0 + z1) / 2).tint(tone, tone * 0.97, tone * 0.92))
    for z0 in np.arange(-HALF, HALF - 0.1, 0.8):
        m.append(beam((-LONG / 2, -0.085, z0 + 0.4), (LONG / 2, -0.085, z0 + 0.4), 0.78, 0.05, "Dark", detail=0).tint(0.6))
    for z in (-HALF + 0.12, -1.1, 1.1, HALF - 0.12):  # 길을 따라 누운 들보
        m.append(beam((-LONG / 2 - 0.05, -0.26, z), (LONG / 2 + 0.05, -0.26, z), 0.24, 0.30, "Oak", detail=1))
    m.append(beam((0, -0.48, -HALF - 0.25), (0, -0.48, HALF + 0.25), 0.22, 0.24, "Oak", detail=1))
    m = g.aged(v.refine(join(m), 0.8), seed, moss=0.55, far=0.6, rays=12, dark=0.32, streak=0.4)
    return m


def head():
    """기둥머리의 까치발 틀. 꼭대기가 지붕의 밑이고 y 0이다."""
    m = [beam((0, -0.22, -2.9), (0, -0.22, 2.9), 0.40, 0.42, "Oak", detail=1)]
    m += [beam((0, -2.5, s * 0.9), (0, -0.36, s * 2.5), 0.28, 0.30, "Oak", (1, 0, 0), 1) for s in (-1, 1)]
    m += [beam((s * 0.4, -2.6, 0), (s * 1.5, -0.35, 0), 0.24, 0.26, "Oak", (0, 0, 1), 1) for s in (-1, 1)]
    m.append(stone(2.3, 0.42, 2.6, 160, 0.05, 0.18, 9, "Mossy").move(0, -2.55, 0))
    return g.aged(v.refine(join(m), 0.9), 2230, moss=0.4, far=0.8, rays=12, dark=0.3)


def pier():
    """돌기둥 한 도막. 높이 8이고 꼭대기가 y 0이다. 네 귀의 돌이 엇물린다."""
    m, y, k = [], -8.0, 0
    while y < -0.05:
        h = min(g.dice.uniform(0.46, 0.74), -y)
        for x in (-1, 1):
            for z in (-1, 1):
                wide = (k + (x * z > 0)) % 2
                w, d = (1.12, 0.74) if wide else (0.74, 1.12)
                m.append(stone(w, h - 0.014, d, 54, 0.035, 0.14, 7, "Mossy" if g.dice.random() < 0.25 else "Hewn").move(x * (0.95 - w / 2 + 0.05), y + h / 2, z * (1.08 - d / 2 + 0.05)))
        y, k = y + h, k + 1
    core = v.refine(v.block(1.75, 8.0, 2.0, "Oak"), 0.8)
    m.append(g.skinned(core, "Rubble").tint(0.55).move(0, -4.0, 0))
    return well.stained(join(m), 2240, -30)


# --- 타고 오르는 종 ---------------------------------------------------------------

def slab(x, z, thick, along="z", wide=(0.26, 0.40), top=0.0, slot="Oak"):
    """가운데가 원점인 네모난 널마루. `x`와 `z`는 반폭이고 널은 `along`으로 눕는다."""
    m, across = [], x if along == "z" else z
    long = z if along == "z" else x
    cut = g.split(2 * across, *wide) - across
    for a, b_ in zip(cut, cut[1:]):
        k, w, off = (a + b_) / 2, b_ - a - 0.014, g.dice.uniform(0, 0.03)
        ends = ((k, top - thick / 2, -long + off), (k, top - thick / 2, long - off)) if along == "z" else ((-long + off, top - thick / 2, k), (long - off, top - thick / 2, k))
        m.append(beam(*ends, w, thick, "Dark" if g.dice.random() < 0.35 else slot, detail=1).tint(g.dice.uniform(0.7, 1.0)))
    return m


def saddle():
    """종의 멍에 위에 앉은 안장. 윗면이 y 0이고 x가 바깥, -z가 앞이다. 종은 y -0.62에 매달린다."""
    m = slab(1.62, 1.92, 0.10, "z")
    m += [beam((x, -0.20, -1.95), (x, -0.20, 1.95), 0.22, 0.20, "Oak", detail=1) for x in (-1.35, 1.35)]
    m += [beam((-1.7, -0.20, z), (1.7, -0.20, z), 0.20, 0.20, "Oak", detail=1) for z in (-1.8, 1.8)]
    m.append(beam((-0.0, -0.40, -1.5), (0.0, -0.40, 1.5), 0.40, 0.40, "Oak", detail=2))  # 종의 멍에
    # 가장자리의 쇠띠와 발이 미끄러지지 않게 박은 놋쇠 못
    m += [block(3.44, 0.10, 0.03, "Iron").move(0, -0.04, z) for z in (-1.97, 1.97)] + [block(0.03, 0.10, 3.94, "Iron").move(x, -0.04, 0) for x in (-1.71, 1.71)]
    m += [block(0.05, 0.02, 0.05, "Brass").spin(45).move(x, 0.004, z) for x in np.linspace(-1.5, 1.5, 7) for z in (-1.8, 1.8)]
    m += [block(0.08, 0.86, 0.46, "Iron").move(0, -0.52, z) for z in (-0.32, 0.32)]
    m += [turned([(0, 0.05), (0.34, 0.045), (0.36, 0.09), (0.46, 0.09), (0.48, 0)], "Iron", 10).move(x, 0, -1.9) for x in (-1.6, 1.6)]
    return wooden(m, 2300, 0.5)


ARM, TAIL = 3.4, 2.5


def arm():
    """종 하나를 든 지렛대. 원점이 걸린 축이고 x가 바깥이다. 안쪽 끝에 사슬이 걸리는 놋쇠 활이 있다."""
    m = [beam((-TAIL, 0, z), (ARM + 0.15, 0, z), 0.16, 0.34, "Oak", detail=2) for z in (-0.17, 0.17)]
    for x in (-2.2, -1.2, -0.45, 0.45, 1.5, 2.6, 3.2):
        m.append(block(0.09, 0.40, 0.56, "Iron").move(x, 0, 0))
    m += [g.lathe([(-0.62, 0), (-0.62, 0.10), (0.62, 0.10), (0.62, 0)], "Iron", 14), g.lathe([(-0.31, 0.1), (-0.31, 0.25), (0.31, 0.25), (0.31, 0.1)], "Brass", 18)]
    m.append(g.lathe([(-0.36, 0), (-0.36, 0.07), (0.36, 0.07), (0.36, 0)], "Iron", 12).move(ARM, 0, 0))
    bow = [np.array((-TAIL * math.cos(q), TAIL * math.sin(q), 0)) for q in np.linspace(-0.56, 0.56, 9)]
    m += [v.bar(a, b_, 0.13, "Brass") for a, b_ in zip(bow, bow[1:])]
    m += [v.bar(np.array((-0.6, s * 0.12, 0)), bow[0 if s < 0 else -1], 0.08, "Iron") for s in (-1, 1)]
    return wooden(m, 2310, 0.5)


def bracket():
    """지렛대의 축을 탑의 굴대에서 받치는 두 까치발. 원점이 지렛대의 축이고 굴대는 x -4.9에 있다."""
    m = []
    for z in (-0.52, 0.52):
        m += [beam((-4.75, -0.02, z), (0.34, -0.02, z), 0.20, 0.32, "Oak", detail=2), beam((-4.55, -2.9, z), (-0.5, -0.16, z), 0.19, 0.24, "Oak", detail=1)]
        m += [block(0.36, 0.44, 0.24, "Iron").move(0, 0, z), block(0.10, 0.40, 0.26, "Iron").move(-1.0, -0.02, z)]
    m += [turned([(y - 0.18, 0.60), (y - 0.18, 0.74), (y + 0.18, 0.74), (y + 0.18, 0.60)], "Iron", 24).move(-4.9, 0, 0) for y in (0, -2.8)]
    return wooden(m, 2320, 0.6)


def rail(high):
    """길이 1의 난간 한 칸. x를 따라 서고 밑이 y 0이다."""
    m = [beam((-0.5, 0, 0), (-0.5, high, 0), 0.12, 0.12, "Oak", detail=1), beam((-0.52, high - 0.05, 0), (0.52, high - 0.05, 0), 0.13, 0.10, "Oak", detail=1)]
    m += [beam((-0.5, y, 0.02), (0.5, y, 0.02), 0.05, 0.12, "Dark", (0, 1, 0), 0) for y in np.arange(0.35, high - 0.3, 0.38)]
    m += [block(0.15, 0.06, 0.15, "Iron").move(-0.5, y, 0) for y in (0.05, high - 0.16)]
    return wooden(m, 2330 + round(high * 10))


def barrier():
    """안장 앞의 가로대. 원점이 돌쩌귀이고 x로 3.3 뻗는다. 추를 단 짧은 쪽이 있어 들린다."""
    m = [beam((-0.45, 0, 0), (3.3, 0, 0), 0.12, 0.14, "Oak", detail=1), beam((0.1, -0.42, 0), (3.2, -0.42, 0), 0.09, 0.10, "Dark", detail=1)]
    m += [block(0.05, 0.56, 0.05, "Iron").move(x, -0.2, 0) for x in (0.12, 1.2, 2.3, 3.15)] + [block(0.12, 0.16, 0.14, "Brass").move(x, 0, 0) for x in (0.6, 1.7, 2.8)]
    m.append(g.lathe([(-0.14, 0), (-0.14, 0.17), (0.14, 0.17), (0.14, 0)], "Iron", 14).move(-0.5, -0.05, 0))
    return wooden(m, 2350, 0.5)


def gate():
    """첫 종으로 나가는 문. 폭 7.6에 높이 2.6의 살문이고 x의 0이 안쪽 끝의 돌쩌귀다."""
    m = [beam((x, 0.06, 0), (x, 2.6, 0), 0.16, 0.14, "Oak", detail=1) for x in (0.08, 3.8, 7.5)]
    m += [beam((0, y, 0), (7.6, y, 0), 0.13, 0.17, "Oak", detail=1) for y in (0.22, 1.30, 2.50)]
    m += [v.bar(np.array((x, 0.2, 0)), np.array((x, 2.5, 0)), 0.045, "Iron") for x in np.arange(0.42, 7.4, 0.34)]
    m += [beam((a, 0.3, 0.04), (b_, 2.4, 0.04), 0.06, 0.14, "Dark", detail=0) for a, b_ in ((0.2, 3.7), (7.4, 3.9))]
    return wooden(m, 2360, 0.5)


# --- 꼭대기 -----------------------------------------------------------------------

def frame():
    """큰 종을 멘 틀. 밑이 y 0이고 x가 덧문 쪽이다. 들보의 밑이 y 10.2, 종이 지나는 두 다리 사이가 9.2다."""
    m = []
    for z in (-4.9, 4.9):
        for x in (-1.5, 1.5):
            m.append(beam((x, 0, z), (x * 0.45, 10.4, z * 0.985), 0.52, 0.52, "Oak", (0, 0, 1), 2))
            m.append(stone(0.95, 0.44, 0.95, 90, 0.04, 0.16, 8).move(x, 0.12, z))
            m.append(block(0.62, 0.12, 0.62, "Iron").move(x * 0.96, 0.62, z))
        m += [beam((-1.45, y, z), (1.45, y, z), 0.28, 0.32, "Dark", detail=1) for y in (2.2, 6.0)]
        m += [beam((-1.3, 2.4, z), (0.95, 5.9, z), 0.18, 0.22, "Oak", detail=1), beam((0, 8.0, z), (0, 10.3, z * 0.62), 0.28, 0.30, "Oak", (1, 0, 0), 1)]
        m.append(beam((-1.6, 10.42, z), (1.6, 10.42, z), 0.44, 0.40, "Oak", detail=1))
        m.append(block(0.62, 0.70, 0.40, "Iron").move(0, 10.5, z * 0.93))
    return wooden(m, 2400, 0.9)


def yoke(side):
    """큰 종의 멍에의 반쪽. 원점이 두 쪽이 만난 가운데이고 z로 뻗는다. 만난 데가 오래 갈라져 쇠띠로 죄었다."""
    m = [beam((0, 0, 0.02 * side), (0, 0, 5.3 * side), 0.62, 0.66, "Oak", detail=2)]
    m += [v.bar(np.array((x, y, 0.0)), np.array((x * 0.7, y * 0.6, 0.55 * side)), w, "Dark") for x, y, w in ((-0.2, 0.2, 0.10), (0.05, 0.26, 0.08), (0.2, 0.05, 0.12), (-0.08, -0.18, 0.11), (0.18, -0.24, 0.07))]
    m += [block(0.72, 0.76, 0.12, "Iron").move(0, 0, z * side) for z in (0.75, 1.9, 4.5)]
    return wooden(m, 2410 + side, 0.5)


LOW, WIDE = 5.2, 5.0


def shutter():
    """폭 10의 덧문. 밑의 돌쩌귀가 원점이고 -x가 마당 쪽이다. 넘어지면 마당 쪽 낯을 밟고 나간다."""
    m = [p.turn(np.array([(0, -1, 0), (1, 0, 0), (0, 0, 1)])).move(-0.02, LOW / 2, 0) for p in slab(LOW / 2, WIDE, 0.12, "x", (0.34, 0.56))]
    m += [beam((0.10, y, -WIDE), (0.10, y, WIDE), 0.34, 0.16, "Oak", (1, 0, 0), 1) for y in (0.35, 1.9, 3.5, LOW - 0.25)]
    m += [beam((0.10, 0.4, a), (0.10, LOW - 0.3, b_), 0.28, 0.13, "Oak", (1, 0, 0), 1) for a, b_ in ((-4.6, -0.4), (4.6, 0.4))]
    for z in (-3.9, -1.3, 1.3, 3.9):  # 긴 경첩
        m += [block(0.03, 3.2, 0.16, "Iron").move(-0.10, 1.6, z), block(0.24, 0.26, 0.30, "Iron").move(0.02, 0.02, z)]
        m += [block(0.03, 0.05, 0.05, "Iron").spin(45, "x").move(-0.12, y, z) for y in (0.5, 1.2, 1.9, 2.6, 3.1)]
    m += [v.hoop(0.20, 0.06).spin(90).move(-0.16, LOW - 0.35, z) for z in (-3.0, 3.0)]
    return g.aged(v.refine(join(m), 0.7), 2420, moss=0.25, far=0.7, rays=14, dark=0.35, streak=0.6)


def jamb():
    """덧문의 기둥 하나와 그 위의 도르래 받침. 밑이 y 0이고 x가 바깥이다."""
    m = [beam((0, -1.2, 0), (0, 5.9, 0), 0.52, 0.52, "Oak", (1, 0, 0), 2), stone(1.1, 0.5, 1.0, 90, 0.05, 0.16, 8).move(0, 0.1, 0)]
    m += [beam((-1.5, 0.2, 0), (-0.1, 3.4, 0), 0.24, 0.26, "Oak", detail=1), beam((-0.7, 5.75, 0), (0.7, 5.75, 0), 0.30, 0.32, "Oak", detail=1)]
    m += [block(0.62, 0.14, 0.62, "Iron").move(0, y, 0) for y in (0.55, 3.4, 5.4)]
    return g.aged(v.refine(join(m), 0.8), 2430, moss=0.25, far=0.7, rays=12, dark=0.35, streak=0.6)


def hooks():
    """난간에 건 안전줄 고리 여섯. 넷은 손때에 닳아 번들거리고 둘은 한 번도 쓰지 않아 붉게 슬었다. x를 따라 늘어선다."""
    m = [beam((-1.5, 0, 0), (1.5, 0, 0), 0.10, 0.16, "Dark", detail=1)]
    for k in range(6):
        x, used = -1.25 + 0.5 * k, k not in (3, 5)
        slot = "Brass" if used else "Iron"
        ring = v.hoop(0.10, 0.035).scale(1, 1.35, 1).move(x, -0.22, 0.10)
        ring.m[:] = v.SLOTS.index(slot)
        m += [ring.tint(1.0 if used else 0.55), block(0.05, 0.16, 0.05, slot).move(x, -0.04, 0.09)]
        if used:  # 줄이 달린 것은 허리띠까지 남았다
            long = g.dice.uniform(0.5, 0.85)
            m += [v.bar(np.array((x, -0.34, 0.10)), np.array((x + 0.03, -0.34 - long, 0.08)), 0.030, "Oak"), block(0.09, 0.16, 0.03, "Dark").move(x + 0.03, -0.38 - long, 0.08)]
    return oiled(v.refine(join(m), 0.4), 2440, 0.4)


def louvre():
    """벽의 살창. 소리가 나가던 데라 살이 밖으로 기울었다. x가 안에서 본 오른쪽, z가 가운데 쪽이고 밑이 y 0이다. 뒤의 빛은 게임이 켠다."""
    m = [beam((x, -0.1, 0.06), (x, 3.9, 0.06), 0.30, 0.34, "Oak", (0, 0, 1), 1) for x in (-1.25, 1.25)]
    m += [beam((-1.6, y, 0.08), (1.6, y, 0.08), 0.34, 0.36, "Oak", detail=1) for y in (-0.05, 3.9)]
    for k in range(8):
        if k in (2, 5):  # 빠진 살
            continue
        m.append(v.block(2.3, 0.05, 0.36, "Dark").spin(-34, "x").spin(g.dice.normal(0, 1.5), "z").move(0, 0.42 + 0.44 * k, 0.06))
    m.append(v.block(2.3, 0.05, 0.36, "Dark").spin(-60, "x").spin(13, "z").move(0.1, 1.1, 0.10))
    m += [stone(1.5, 0.30, 0.62, 80, 0.04, 0.14, 7).move(x, -0.36, 0.12) for x in (-0.8, 0.8)]
    return wooden(m, 2450, 0.5)


# --- 지붕 위 ----------------------------------------------------------------------

def sill():
    """물막이 돌턱. 길을 가로질러(z) 6.4이고 지붕에서 0.9 솟았다."""
    cut = g.split(2 * HALF, 0.8, 1.4) - HALF
    m = [stone(0.66, 0.92, b_ - a - 0.014, 110, 0.05, 0.16, 9, "Mossy" if k % 3 == 0 else "Hewn").move(0, 0.24, (a + b_) / 2) for k, (a, b_) in enumerate(zip(cut, cut[1:]))]
    m += [stone(0.86, 0.22, b_ - a - 0.01, 90, 0.04, 0.14, 8, "Mossy").move(0, 0.79 + g.dice.uniform(-0.02, 0.01), (a + b_) / 2) for a, b_ in zip(cut, cut[1:])]
    m.append(block(0.98, 0.03, 2 * HALF, "Iron").tint(0.8).move(0, 0.05, 0))  # 이음매를 덮은 납판
    return g.aged(join(m), 2500, moss=0.7, far=0.8, rays=14, dark=0.3)


def stack():
    """무너져 길을 가로지른 굴뚝. 길이 6.4, 지붕에서 0.9 솟았다. 밑동은 왼쪽이고 오른쪽 끝에서 돌이 흩어졌다."""
    m, z = [], -HALF
    while z < HALF - 0.5:
        w = g.dice.uniform(0.42, 0.62)
        for y, x in ((0.68, -0.16), (0.68, 0.19), (0.26, -0.20), (0.26, 0.22)):
            m.append(stone(g.dice.uniform(0.34, 0.40), 0.44, w - 0.02, 60, 0.05, 0.18, 8, "Mossy" if g.dice.random() < 0.3 else "Hewn").spin(g.dice.normal(0, 3)).move(x, y - 0.02, z + w / 2))
        z += w
    m += [stone(1.02, 1.02, 0.24, 100, 0.05, 0.18, 9).move(0, 0.42, q) for q in (-2.4, 1.3)]  # 굴뚝의 테
    for _ in range(11):
        s = g.dice.uniform(0.16, 0.38)
        m.append(stone(s, s * 0.7, s * 1.2, 40, 0.04, 0.16, 6).spin(g.dice.uniform(0, 180)).move(g.dice.uniform(-0.9, 0.9), s * 0.3, g.dice.uniform(1.6, 3.1)))
    return g.aged(join(m), 2510, moss=0.6, far=0.8, rays=14, dark=0.3)


GLASS, TALL = 1.05, 1.3


def skylight():
    """천창 한 칸. x가 길, 길이 2.92, 윗면이 y 1.3이다. 유리는 `pane`이 그린다."""
    long = 2.92
    m = [beam((-long / 2, 0.10, z), (long / 2, 0.10, z), 0.20, 0.34, "Dark", detail=1) for z in (-GLASS + 0.06, GLASS - 0.06)]
    m += [beam((-long / 2, TALL - 0.06, z), (long / 2, TALL - 0.06, z), 0.12, 0.12, "Oak", detail=1) for z in (-GLASS + 0.06, -0.3, 0.3, GLASS - 0.06)]
    for x in np.linspace(-long / 2, long / 2, 5):
        m += [beam((x, 0.2, z), (x, TALL - 0.08, z), 0.07, 0.08, "Oak", detail=0) for z in (-GLASS + 0.05, GLASS - 0.05)] + [beam((x, TALL - 0.06, -GLASS + 0.05), (x, TALL - 0.06, GLASS - 0.05), 0.07, 0.08, "Oak", detail=0)]
    m.append(block(long, 0.04, 2 * GLASS + 0.34, "Iron").tint(0.8).move(0, 0.02, 0))
    return g.aged(v.refine(join(m), 0.7), 2520, moss=0.3, far=0.5, rays=12, dark=0.35)


def pane():
    """천창의 유리. 그을고 금 간 낡은 유리라 조각마다 밝기가 다르다. 게임이 스스로 빛나게 그린다."""
    m, long = [], 2.92
    for k in range(4):
        x = -long / 2 + long / 4 * (k + 0.5)
        for size, at in (((long / 4 - 0.08, 0.02, 2 * GLASS - 0.16), (x, TALL - 0.05, 0)), ((long / 4 - 0.08, 0.98, 0.02), (x, 0.74, GLASS - 0.06)), ((long / 4 - 0.08, 0.98, 0.02), (x, 0.74, -GLASS + 0.06))):
            m.append(v.refine(v.block(*size, "Slate"), 0.35).move(*at).tint(g.dice.uniform(0.45, 1.0)))
    m = join(m)
    g.blend(m, b.ease(-0.3, 0.9, g.solid_noise(m.p, 1.6, 77)), (0.45, 0.42, 0.40))
    return m


def leaf():
    """천창 건너의 널다리. 밑의 돌쩌귀가 원점이고 y로 4.1 선다. +x가 건너편이라 누우면 -x 낯을 밟는다."""
    m = [p.turn(np.array([(0, -1, 0), (1, 0, 0), (0, 0, 1)])).move(-0.02, 2.05, 0) for p in slab(2.05, 1.46, 0.10, "z", (0.30, 0.44))]
    m += [beam((0.09, 0, z), (0.09, 4.1, z), 0.18, 0.16, "Oak", (1, 0, 0), 1) for z in (-1.15, 1.15)]
    m += [block(0.03, 0.12, 2.94, "Iron").move(-0.09, y, 0) for y in (0.35, 3.75)] + [v.hoop(0.13, 0.045).spin(90).move(-0.13, 3.8, z) for z in (-1.1, 1.1)]
    m += [g.lathe([(-1.5, 0), (-1.5, 0.09), (1.5, 0.09), (1.5, 0)], "Iron", 12)]
    return g.aged(v.refine(join(m), 0.7), 2530, moss=0.3, far=0.6, rays=12, dark=0.3, streak=0.5)


def mast():
    """널다리의 줄이 넘어가는 기둥. 길의 바깥쪽에 서고 밑은 지붕 밑에서 뻗어 나온 두 들보에 끼웠고 y 0이 지붕이다. 도르래는 y 4.7에 +z 쪽으로 0.5 나와 걸린다."""
    m = [beam((0, -0.8, 0), (0, 5.2, 0), 0.30, 0.32, "Oak", (1, 0, 0), 2), beam((0, 5.0, -0.3), (0, 5.0, 1.1), 0.22, 0.22, "Oak", detail=1), beam((0, 3.9, 0.05), (0, 4.9, 0.85), 0.14, 0.16, "Dark", (1, 0, 0), 1)]
    m += [block(0.38, 0.12, 0.40, "Iron").move(0, y, 0) for y in (0.3, 3.8)]
    m += [beam((x, -0.26, -0.45), (x, -0.26, 2.2), 0.22, 0.26, "Oak", detail=1) for x in (-0.28, 0.28)] + [beam((0, 1.3, 0.02), (0, -0.1, 0.85), 0.16, 0.16, "Dark", (1, 0, 0), 1), block(0.86, 0.10, 0.34, "Iron").move(0, -0.10, 0)]
    return g.aged(v.refine(join(m), 0.8), 2540, moss=0.3, far=0.6, rays=12, dark=0.3)


def plate():
    """지붕의 발판. 놋쇠 테를 두른 쇠판이고 밟히면 게임이 내린다. 윗면이 y 0.12다."""
    m = [turned([(-0.2, 0.0), (-0.2, 0.70), (0.09, 0.74), (0.12, 0.70), (0.12, 0.0)], "Iron", 28), turned([(0.05, 0.70), (0.05, 0.80), (0.13, 0.80), (0.14, 0.70)], "Brass", 28)]
    for k in range(9):  # 닳은 살
        m.append(block(0.05, 0.025, 1.24 * math.sin(math.pi * (k + 1) / 10), "Brass").move(-0.52 + 0.13 * k, 0.125, 0))
    return oiled(v.refine(join(m), 0.3), 2550, 0.6)


def arch():
    """길에 걸친 돌 홍예. x가 길이고 트인 폭 7.8, 높이 6.8이다. 두 기둥은 밑으로 3 더 내려간다."""
    m, half, spring = [], 3.9, 2.9
    y, k = -3.0, 0
    while y < spring - 0.05:
        h = min(g.dice.uniform(0.46, 0.66), spring - y)
        for s in (-1, 1):
            for x in ((-0.48, 0.42) if k % 2 else (-0.30, 0.60)):
                w = 0.84 if k % 2 else (1.14 if x < 0 else 0.60)
                m.append(stone(w, h - 0.014, 1.38, 90, 0.04, 0.15, 8, "Mossy" if g.dice.random() < 0.3 else "Hewn").move(x, y + h / 2, s * (half + 0.70)))
        y, k = y + h, k + 1
    count = 15
    for k in range(count):  # 홍예돌
        q = math.pi * (k + 0.5) / count
        long, r = math.pi * (half + 0.45) / count, half + 0.46
        tall = 1.05 if k == count // 2 else 0.90
        m.append(stone(1.78 + 0.16 * (k % 2), tall, long * 1.02, 110, 0.04, 0.15, 9, "Mossy" if g.dice.random() < 0.3 else "Hewn").spin(math.degrees(q - math.pi / 2), "x").move(0, spring + r * math.sin(q), -r * math.cos(q)))
    for row in range(9):  # 홍예 위의 막돌과 갓돌
        y = spring + 0.3 + 0.585 * row
        for s in (-1, 1):
            inner = math.sqrt(max((half + 0.92) ** 2 - (y - spring) ** 2, 0)) - 0.12
            if 5.3 - inner > 0.25:
                m.append(stone(1.5, 0.60, 5.3 - inner, 100, 0.05, 0.16, 9).move(0, y, s * (5.3 + inner) / 2))
    cut = g.split(11.2, 0.9, 1.6) - 5.6
    m += [stone(2.0, 0.30, b_ - a - 0.012, 90, 0.05, 0.16, 9, "Mossy").move(0, spring + 5.12, (a + b_) / 2) for a, b_ in zip(cut, cut[1:])]
    return well.stained(join(m), 2560, -30)


MODELS = {"SloRoof": lambda: roof(2200), "SloRoofB": lambda: roof(2210), "SloHead": head, "SloPier": pier,
          "PeaSaddle": saddle, "PeaArm": arm, "PeaBracket": bracket, "PeaRail": lambda: rail(1.1), "PeaPale": lambda: rail(2.4), "PeaBar": barrier, "PeaGate": gate,
          "PeaFrame": frame, "PeaYoke": lambda: yoke(1), "PeaYokeB": lambda: yoke(-1), "PeaShutter": shutter, "PeaJamb": jamb, "PeaHooks": hooks, "PeaLouvre": louvre,
          "SloSill": sill, "SloStack": stack, "SloGlass": skylight, "SloPane": pane, "SloLeaf": leaf, "SloMast": mast, "SloPlate": plate, "SloArch": arch}

if __name__ == "__main__":
    b.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
