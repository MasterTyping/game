"""정원 회랑의 기둥과 홍예와 난간. 자리와 크기는 sim/src/garden/grounds.rs의 cloister와 같아야 한다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/cloister.py -- \\
    game/assets/dressing/cloister.glb [미리보기.png] [만들 모형 이름 ...]

원점은 모두 바닥의 가운데고 x로 이어진다. 한 칸은 5m고, 두 면이 같아 안뜰에서도 복도에서도 보인다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from yard import *
from kit import clump, hexed, leaf

SPAN, SPRING, RISE, HIGH, TOP = 5.0, 4.3, 2.2, 7.0, 8.2


def pier(m):
    """네 귀퉁이에 가는 기둥이 붙은 다발기둥"""
    m.add(worn(cube(1.24, 0.34, 1.24, 0.05), 0.012), TRIM)
    m.add(lathe([(0, 0.34), (0.72, 0.34), (0.72, 0.44), (0.6, 0.6), (0, 0.6)], 8, wear=0.006, turn=22.5), TRIM)
    y = 0.5
    while y < SPRING - 0.35:
        m.add(worn(hexed([(0, 0), (0.44, 0), (0.44, 0.62), (0, 0.62)], 8), 0.01), OLD, (0, y, 0), (0, 22.5, 0), shade=random.uniform(0.86, 1.06))
        y += 0.63
    for a in (-1, 1):
        for b in (-1, 1):
            m.add(lathe([(0, 0.44), (0.2, 0.44), (0.2, 0.56), (0.13, 0.7), (0.12, SPRING - 0.5), (0.17, SPRING - 0.42), (0.14, SPRING - 0.34), (0, SPRING - 0.34)], 8, wear=0.004), TRIM, (a * 0.4, 0, b * 0.4))
    # 잎을 두른 기둥머리
    m.add(lathe([(0, SPRING - 0.42), (0.5, SPRING - 0.42), (0.54, SPRING - 0.3), (0.72, SPRING - 0.02), (0.8, SPRING), (0.8, SPRING + 0.14), (0, SPRING + 0.14)], 8, wear=0.006, turn=22.5), TRIM, shade=1.06)
    for k in range(8):
        t = 45 * k
        m.add(leaf(0.42, 0.24, 0.55, 0.4), BRICK, tuple(at(0.52, SPRING - 0.36, t)), (-62, t + 90, 0), shade=1.15)
    m.add(worn(cube(1.16, HIGH - SPRING - 0.1, 1.0, 0.03), 0.014), OLD, (0, SPRING + 0.12, 0))


def bay(m):
    """기둥 사이의 뾰족한 홍예와 그 위의 돌림띠. 큰 홍예 안에 둥근 창이 하나 뚫려 있다."""
    half = SPAN / 2 - 0.55
    curve = arch(m, 0, SPRING, half, RISE, 0, 0.94, 12, 0.4)
    arch(m, 0, SPRING, half - 0.02, RISE - 0.26, 0, 0.5, 12, 0.2)
    y, j = SPRING, 0
    while y < HIGH - 0.05:
        tall = 0.45
        for a, b in split(-SPAN / 2 + 0.5, SPAN / 2 - 0.5, 7 + j % 2, 0.0):
            x = (a + b) / 2
            if y > curve(x) + 0.12:
                block(m, x, y, 0, b - a, tall, 0.8 + random.uniform(0, 0.05))
        y += tall
        j += 1
    for side in (1, -1):
        # 어깨마다 새긴 세 잎
        for x in (-1.75, 1.75):
            m.add(lathe([(0, 0), (0.3, 0), (0.3, 0.05), (0.22, 0.09), (0.2, 0.03), (0, 0.03)], 12, wear=0.002), TRIM, (x, 6.42, side * 0.42), (90 * side, 0, 0))
    # 두 면의 돌림띠와 갓돌
    for low, high, deep in ((HIGH, HIGH + 0.16, 1.24), (HIGH + 0.16, HIGH + 0.62, 0.98), (HIGH + 0.62, HIGH + 0.8, 1.3), (HIGH + 0.8, TOP - 0.06, 1.46)):
        for a, b in split(-SPAN / 2, SPAN / 2, 4, 0.0):
            block(m, (a + b) / 2, low, 0, b - a, high - low, deep, TRIM if deep != 0.98 else BRICK)
    for k in range(6):
        for side in (1, -1):
            m.add(worn(cube(0.24, 0.26, 0.3, 0.04), 0.01), TRIM, (-SPAN / 2 + SPAN * (k + 0.5) / 6, HIGH + 0.36, side * 0.52))


def parapet(m):
    """허리 높이의 난간. 낮은 단 위에 짧은 기둥과 세 잎 홍예가 섰다."""
    long = SPAN - 1.1
    for a, b in split(-long / 2, long / 2, 5, 0.0):
        block(m, (a + b) / 2, 0, 0, b - a, 0.3, 0.62)
    for a, b in split(-long / 2, long / 2, 4, 0.0):
        block(m, (a + b) / 2, 0.82, 0, b - a, 0.2, 0.7, TRIM)
    m.add(cube(long, 0.54, 0.16, 0), DARK, (0, 0.29, 0), shade=0.8)
    count = 7
    for k in range(count + 1):
        x = -long / 2 + 0.12 + (long - 0.24) * k / count
        for z in (0.19, -0.19):
            m.add(lathe([(0, 0.3), (0.1, 0.3), (0.1, 0.36), (0.055, 0.42), (0.055, 0.7), (0.1, 0.76), (0.1, 0.83), (0, 0.83)], 6, wear=0.002), TRIM, (x, 0, z))
    # 난간을 타고 오른 담쟁이
    for k in range(3):
        x = random.uniform(-long / 2, long / 2)
        m.add(clump(26, (0.5, 0.3, 0.2), lambda: leaf(0.2, 0.15, 0.3, 0.3), core=0.0), MOSSY, (x, random.uniform(0.5, 0.95), 0.32 * (1 if k % 2 else -1)))


MOSSY = (0x34482A, 0x465A30, 0x2C3E28)


def tree(m):
    """늙은 과일나무. 굽은 줄기가 셋으로 갈라지고 잎 뭉치가 둥근 우듬지를 이룬다. 높이는 8m쯤이다."""
    bark = (0x4A4038, 0x3E362F, 0x564A3F)

    def limb(points, thick):
        """점들을 잇는 여섯모 가지. thick은 점마다의 반지름이다."""
        rings = [[(p[0] + r * math.cos(k * math.pi / 3), p[1], p[2] + r * math.sin(k * math.pi / 3)) for k in range(6)] for p, r in zip(points, thick)]
        faces = [(6 * i + k, 6 * i + (k + 1) % 6, 6 * i + 6 + (k + 1) % 6, 6 * i + 6 + k) for i in range(len(points) - 1) for k in range(6)]
        m.add(solid([p for ring in rings for p in ring], faces + [tuple(range(6)), tuple(6 * len(points) - 6 + k for k in range(6))]), bark, shade=random.uniform(0.9, 1.1))

    limb([(0, -0.2, 0), (0.05, 0.4, 0), (0.18, 1.5, 0.05), (0.05, 2.7, 0.1)], (0.85, 0.52, 0.42, 0.4))
    for t in range(5):
        a = t * 1.257 + 0.3
        limb([(0.25 * math.cos(a), 0.7, 0.25 * math.sin(a)), (0.75 * math.cos(a), 0.2, 0.75 * math.sin(a)), (1.35 * math.cos(a), -0.2, 1.35 * math.sin(a))], (0.24, 0.2, 0.08))
    crown = [(0, 6.3, 0, 1.9), (1.9, 5.1, 0.5, 1.6), (-1.7, 5.0, 1.0, 1.6), (0.2, 4.8, -1.9, 1.6), (0.6, 5.0, 1.9, 1.45), (-1.3, 5.7, -1.0, 1.4)]
    for x, y, z, r in crown:
        limb([(0.05, 2.5, 0.1), (x * 0.45, 3.4, z * 0.45), (x, y, z)], (0.32, 0.2, 0.07))
        shade = random.uniform(0.85, 1.15)
        m.add(clump(72, (r, r * 0.74, r), lambda: leaf(0.76, 0.52, 0.3, 0.3), core=0.8), MOSSY, (x, y, z), shade=shade)


BUILD = [("CloisterPier", pier, OPEN), ("CloisterBay", bay, OPEN), ("CloisterParapet", parapet, OPEN), ("OrchardTree", tree, OPEN)]

if __name__ == "__main__":
    export(BUILD)
