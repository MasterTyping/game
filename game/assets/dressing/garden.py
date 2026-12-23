"""정원 층의 소품 16종. 만드는 법과 실행하는 법은 kit.py의 머리말에 있다."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

STONE = paint("stone", 0x4C4660, 0x948A84, 0xE2D2B0, over=MOSS, amount=0.26)
ROCK = paint("stone", 0x464862, 0x878A90, 0xDAD5C2, over=MOSS, amount=0.46)
IRON = paint("metal", 0x1E1C2C, 0x4A4654, 0xB79F7C)
PANE = paint("glow", 0xE8862C, 0xFFC85A, 0xFFEFB0)
IVY = paint("leaf", 0x1F4A30, 0x4C8C34, 0xB4CC50)
STEM = paint("bark", 0x33261E, 0x6A4C30, 0xA88A58)
BLADE = paint("leaf", 0x3A7030, 0x86B83C, 0xE0E070)


def grass(m, at, count=7, tall=0.22):
    for k in range(count):
        # +z로 뻗는 잎을 세우고 둘레로 벌린다.
        blade = leaf(tall * random.uniform(0.6, 1.1), 0.03, bend=random.uniform(0.3, 0.9), fold=0.5, round=0.3)
        m.add(blade, BLADE, at=at, tilt=(random.uniform(-86, -62), k * 360 / count + random.uniform(-20, 20), 0))


def ivy(m, path, every=0.07, size=0.085):
    """줄기와, 줄기를 따라 번갈아 난 잎. path는 표면에서 조금 떠 있어야 한다."""
    m.add(tube(path, [0.011, 0.005], 5, 4), STEM)
    left = 0
    points = curve(path, 8)
    for a, b in zip(points, points[1:]):
        left += (b - a).length
        if left > every:
            left = 0
            out = math.degrees(math.atan2(b.x, b.z))
            big = size * random.uniform(0.7, 1.2)
            m.add(leaf(big, big * 0.85, bend=0.5, fold=0.25, round=0.35), IVY, at=b, tilt=(random.uniform(35, 75), out + random.uniform(-55, 55), 0))


def stone_lantern(m):
    m.add(hexed([(0.36, -0.03), (0.36, 0.10), (0.33, 0.14), (0, 0.14)], bevel=0.022, wear=0.014), STONE, tilt=(0, 8, 0))
    m.add(hexed([(0.27, 0.10), (0.27, 0.19), (0.20, 0.25), (0, 0.25)], bevel=0.018, wear=0.010), STONE)
    # 배가 살짝 들어간 기둥
    m.add(hexed([(0.155, 0.22), (0.135, 0.38), (0.125, 0.56), (0.14, 0.72)], bevel=0.016, wear=0.010), STONE)
    m.add(hoop(0.150, 0.06, 0.035, 18, 0.006), STONE, at=(0, 0.50, 0))
    m.add(hexed([(0.14, 0.68), (0.27, 0.80), (0.29, 0.83), (0.29, 0.90), (0, 0.90)], bevel=0.016, wear=0.010), STONE, tilt=(0, -4, 0))
    m.add(hexed([(0.155, 0.89), (0.155, 1.19)], bevel=0.0, wear=0.0), PANE)
    for k in range(6):
        a = math.radians(30 + 60 * k)
        m.add(box(0.062, 0.31, 0.062, 0.012, 0.006, 3, axis=1), STONE, at=(0.196 * math.sin(a), 0.885, 0.196 * math.cos(a)), tilt=(0, 30 + 60 * k, 0))
        # 창살
        b = math.radians(60 * k)
        for shift in (-0.045, 0.045):
            x, z = 0.172 * math.sin(b) + shift * math.cos(b), 0.172 * math.cos(b) - shift * math.sin(b)
            m.add(box(0.014, 0.29, 0.014, 0.003, 0.0, 1, axis=1), IRON, at=(x, 0.895, z), tilt=(0, 60 * k, 0))
        m.add(box(0.17, 0.014, 0.014, 0.003, 0.0), IRON, at=(0.174 * math.sin(b), 1.03, 0.174 * math.cos(b)), tilt=(0, 60 * k, 0))
    m.add(hexed([(0.23, 1.17), (0.23, 1.22), (0.18, 1.24)], bevel=0.010, wear=0.006), STONE)
    # 처마가 들린 지붕
    roof = hexed([(0.20, 1.225), (0.40, 1.20), (0.415, 1.25), (0.30, 1.32), (0.20, 1.41), (0.12, 1.51), (0, 1.51)], bevel=0.016, wear=0.010)
    for v in roof.verts:
        far = math.hypot(v.co.x, v.co.z)
        v.co.y += 0.55 * max(0, far - 0.36) * (0.6 + 0.4 * math.cos(6 * math.atan2(v.co.x, v.co.z) + math.pi))
    m.add(roof, STONE, tilt=(0, 3, 0))
    m.add(lathe([(0.10, 1.48), (0.105, 1.52), (0.06, 1.54), (0.075, 1.58), (0.085, 1.62), (0.06, 1.68), (0.012, 1.74), (0, 1.74)], 14, 0, 0.004), STONE)
    ivy(m, [(0.30, 0.02, 0.28), (0.20, 0.22, 0.24), (0.02, 0.33, 0.21), (-0.16, 0.46, 0.12), (-0.18, 0.60, -0.02), (-0.08, 0.72, -0.17), (0.14, 0.82, -0.27)])
    ivy(m, [(-0.36, 0.06, 0.20), (-0.27, 0.21, 0.13), (-0.16, 0.30, 0.13), (-0.04, 0.48, 0.19), (0.10, 0.64, 0.17), (0.17, 0.74, 0.19)], 0.06)
    for at, count in (((0.40, 0, 0.12), 7), ((-0.33, 0, 0.27), 8), ((-0.30, 0, -0.30), 6)):
        grass(m, at, count)
    m.add(rock(0.17, 0.11, 0.14, 3), ROCK, at=(0.24, 0, 0.40), tilt=(0, 40, 0))


def boulder(m):
    m.add(slim(rock(1.15, 0.80, 0.90, 5, 17, 0.14), 2600), ROCK, at=(-0.08, 0, 0), tilt=(0, 20, 4))
    m.add(rock(0.55, 0.42, 0.50, 4, 13), ROCK, at=(0.55, 0, 0.18), tilt=(0, 70, -5))
    m.add(rock(0.27, 0.18, 0.24, 3), ROCK, at=(0.26, 0, 0.50))
    m.add(rock(0.15, 0.10, 0.16, 3), ROCK, at=(-0.45, 0, 0.47), tilt=(0, 50, 0))
    for at, count, tall in (((0.05, 0, 0.48), 11, 0.36), ((-0.60, 0, 0.27), 11, 0.40), ((0.80, 0, 0.32), 8, 0.30), ((0.30, 0, -0.42), 7, 0.34)):
        grass(m, at, count, tall)


ATLASES = [
    ["OakTree", "HayCart", "VineCurtain", "BeeHive"],
    ["Shrub", "FernClump", "GrassTuft", "Wildflowers"],
    ["StoneLantern", "Boulder", "BrokenColumn", "MossyLog"],
    ["ClayPots", "Barrels", "ToadstoolRing", "PicketFence"],
]

build({"StoneLantern": stone_lantern, "Boulder": boulder}, ATLASES, hanging={"VineCurtain"})
