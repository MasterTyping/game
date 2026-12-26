"""원소 도둑의 섬들과 심장의 장치. 도는 바람 섬의 돌판과 소용돌이 홈, 불 섬의 갈라진 현무암과 담과 화로 기둥, 물 섬의 바위, 구슬을 두른 고리의 돌판과 홈, 다리 가의 홈, 석상의 받침, 쇠우리 등이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/isles.py -- \\
    game/assets/dressing/isles.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py와 stump.py의 것이고 좌표도 같다: y가 위, +z가 앞. 크기는 sim/src/heart/isles.rs와 맞춘다.
돌판의 윗면은 0이고, 홈의 쇠테도 3cm 넘게 튀어나오지 않는다. 홈의 빛은 게임이 원소의 빛깔로 물들인다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
sys.path.insert(0, str(Path(__file__).parent))
from gothic import *
from kit import rivets, rock, solid, worn
from stump import BRONZE, OLD, RUST

BASALT = (0x4A3F4C, 0x3D3441, 0x55485A, 0x443A44)
SLICE = math.tan(math.pi / 16)


def strip(path, sides, low, high):
    """path(x, z)를 따라 옆으로 sides[0]에서 sides[1]까지인 납작한 띠"""
    points = []
    for k, (x, z) in enumerate(path):
        (ax, az), (bx, bz) = path[max(k - 1, 0)], path[min(k + 1, len(path) - 1)]
        long = math.hypot(bx - ax, bz - az)
        nx, nz = -(bz - az) / long, (bx - ax) / long
        points += [(x + nx * s, y, z + nz * s) for s, y in ((sides[0], low), (sides[0], high), (sides[1], high), (sides[1], low))]
    n = len(path) - 1
    faces = [(4 * k + i, 4 * k + (i + 1) % 4, 4 * k + 4 + (i + 1) % 4, 4 * k + 4 + i) for k in range(n) for i in range(4)]
    return solid(points, faces + [(0, 1, 2, 3), tuple(4 * n + i for i in range(4))])


def channel(m, path, half=0.17):
    """돌에 판 홈: 두 줄의 청동 테와 그을린 바닥"""
    m.add(strip(path, (-half, half), -0.03, 0.004), DARK, shade=1.6)
    for s in (-1, 1):
        m.add(strip(path, tuple(sorted((s * half, s * (half + 0.07)))), -0.03, 0.026), BRONZE, shade=1.15)


def vein(m, path, half=0.1, dash=2):
    """홈 속의 빛. 이은 자리마다 가늘어져, 흐르다 고인 쇳물처럼 보인다."""
    for k in range(0, len(path) - 1, dash):
        part = path[k:k + dash + 1]
        points = []
        for i, (x, z) in enumerate(part):
            (ax, az), (bx, bz) = part[max(i - 1, 0)], part[min(i + 1, len(part) - 1)]
            long = math.hypot(bx - ax, bz - az)
            wide = half * (0.35 if i in (0, len(part) - 1) else 1.0)
            points += [(x - (bz - az) / long * wide, 0.028, z + (bx - ax) / long * wide), (x + (bz - az) / long * wide, 0.028, z - (bx - ax) / long * wide)]
        bm = solid(points, [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(len(part) - 1)])
        bmesh.ops.reverse_faces(bm, faces=[f for f in bm.faces if f.normal.y < 0])
        m.add(bm, GLASS)


def paving(m, near, far, rows, colors=OLD):
    """near에서 far까지의 쐐기. 원점은 가운데의 윗면이고 +x가 바깥이다."""
    mid = (near + far) / 2
    cuts = [near + (far - near) * k / rows for k in range(rows + 1)]
    for j, (a, b) in enumerate(zip(cuts, cuts[1:])):
        count = max(1, round((a + b) * SLICE / 1.7)) + (j % 2 if j > 1 else 0)
        for k in range(count):
            s, t = -1 + 2 * k / count, -1 + 2 * (k + 1) / count
            g = 0.018
            y = -random.uniform(0.0, 0.018)
            top = [(a + g, (a * s) * SLICE + g), (b - g, (b * s) * SLICE + g), (b - g, (b * t) * SLICE - g), (a + g, (a * t) * SLICE - g)]
            m.add(solid([(x - mid, h, z) for h in (y - 0.6, y) for x, z in top], [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)], 0.03, 1), TRIM if j == rows - 1 else colors, shade=random.uniform(0.78, 1.12))
    # 바깥 끝의 몰딩
    w = far * SLICE
    m.add(solid([(x - mid, y, z * s) for s in (-1, 1) for x, y, z in ((far - 0.1, -0.55, w), (far + 0.18, -0.42, w), (far + 0.18, -0.16, w), (far - 0.02, -0.08, w))], [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)], 0.02, 1), TRIM, shade=1.15)


def blades():
    """바깥으로 휘어 나가는 바람 날개 두 토막. 이웃한 쐐기의 것과 끝이 맞물려 섬 전체가 바람개비가 된다."""
    turn = math.pi / 16
    for r0, r1 in ((5.2, 9.4), (9.4, 14.2)):
        yield [((r0 + (r1 - r0) * p) * math.cos(a) - 9.5, (r0 + (r1 - r0) * p) * math.sin(a)) for p in [k / 6 for k in range(7)] for a in [-turn + 2 * turn * p]]


def wind_flag(m):
    paving(m, 4.0, 15.0, 7)
    for path in blades():
        channel(m, path)
    m.add(strip([(4.35 - 9.5, -4.35 * SLICE), (4.35 - 9.5, 4.35 * SLICE)], (-0.12, 0.12), -0.03, 0.026), BRONZE, shade=1.1)


def wind_vein(m):
    for path in blades():
        vein(m, path, 0.13, 3)


def rounds():
    turn = math.pi / 16
    for r in (9.0, 15.2):
        yield [(r * math.cos(a) - 11.5, r * math.sin(a)) for a in [-turn + 2 * turn * k / 6 for k in range(7)]]


def ring_flag(m):
    paving(m, 6.0, 17.0, 7)
    for path in rounds():
        channel(m, path)
        m.add(rivets([(x, 0.0, z) for x, z in path[1::2]], 0.04, (0, 1, 0)), RUST, shade=1.3)


def ring_vein(m):
    for path in rounds():
        vein(m, path, 0.13)


def fire_flag(m):
    """7 x 7m의 갈라진 현무암. 틈으로 밑의 불빛이 샌다. 네 끝은 곧아 어느 쪽으로 돌려도 이어진다."""
    n = 5
    spot = lambda i, j: (-3.5 + 7 * i / n + (random.uniform(-0.36, 0.36) if 0 < i < n else 0), -3.5 + 7 * j / n + (random.uniform(-0.36, 0.36) if 0 < j < n else 0))
    grid = [[spot(i, j) for j in range(n + 1)] for i in range(n + 1)]
    for i in range(n):
        for j in range(n):
            corners = [grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]]
            cx, cz = sum(c[0] for c in corners) / 4, sum(c[1] for c in corners) / 4
            y, gap = -random.uniform(0, 0.02), random.uniform(0.94, 0.985)
            top = [(cx + (x - cx) * gap, cz + (z - cz) * gap) for x, z in corners]
            m.add(solid([(x, h, z) for h in (y - 0.3, y) for x, z in top], [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)], 0.05, 1), BASALT, shade=random.uniform(0.75, 1.25))


def fire_wall(m):
    """담 한 토막. 식으며 여섯 모로 갈라진 현무암 기둥들이다. 1m를 채운다."""
    for x, z, r, tall in ((-0.27, -0.2, 0.29, 1.12), (0.24, -0.22, 0.28, 0.92), (-0.26, 0.25, 0.27, 0.84), (0.22, 0.24, 0.3, 1.26), (0.0, 0.02, 0.24, 1.02)):
        m.add(lathe([(0, 0), (r, 0), (r * 0.97, tall - 0.06), (r * 0.78, tall), (0, tall + 0.01)], 6, wear=0.015), BASALT, (x, 0, z), (random.uniform(-3, 3), random.uniform(0, 60), random.uniform(-3, 3)), shade=random.uniform(0.85, 1.25))


def fire_pylon(m):
    """섬의 귀퉁이에 매달린 화로 기둥. 원점은 바닥의 높이고 불그릇의 테가 2.9m다."""
    levels = [(0.0, -3.2), (0.35, -2.6), (0.8, -1.7), (1.15, -0.9), (1.15, 0.2), (0.9, 0.4), (0.8, 1.7), (1.02, 2.0), (1.02, 2.2), (0.6, 2.3)]
    m.add(lathe(levels, 8, wear=0.03), BASALT, shade=1.15)
    m.add(lathe([(0.5, 2.25), (1.15, 2.4), (1.42, 2.78), (1.5, 3.0), (1.36, 3.0), (1.2, 2.86), (0, 2.8)], 16, wear=0.01), BRONZE, shade=1.0)
    for k in range(8):
        a = math.tau * (k + 0.5) / 8
        c, s = math.cos(a), math.sin(a)
        m.add(tube([(0.78 * c, 1.75, 0.78 * s), (1.2 * c, 2.15, 1.2 * s), (1.55 * c, 2.8, 1.55 * s), (1.42 * c, 3.4, 1.42 * s)], [0.07, 0.09, 0.08, 0.01], 5, 2), RUST, shade=1.35)


def river_rock(m):
    """물살을 막는 바위. 반지름 1.5, 높이 2.6이고, 뒤쪽에 배를 매던 쇠고리가 남았다."""
    m.add(rock(3.0, 2.9, 3.0, 3, 16, 0.16, 0.3), (0x5E6A78, 0x525E6C, 0x6A7684), shade=1.0)
    m.add(rock(1.5, 1.2, 1.4, 2, 12, 0.14, 0.3), (0x525E6C, 0x46525F), (0.85, 0, 1.0), (0, 40, 0), shade=0.9)
    ring = [(-1.42 - 0.12 * math.sin(math.tau * k / 12), 1.05 + 0.3 * math.cos(math.tau * k / 12), 0.3 * math.sin(math.tau * k / 12)) for k in range(13)]
    m.add(tube(ring, [0.05] * 13, 6, 1), RUST, shade=1.4)
    m.add(lathe([(0, 0), (0.16, 0), (0.12, 0.12), (0, 0.16)], 8, wear=0), BRONZE, (-1.3, 1.38, 0), (0, 0, 90), shade=1.0)


def collar(m):
    """석상과 바위를 두른 받침. 안쪽 반지름 1.45, 바깥쪽 1.95의 청동 테에 빛이 고일 홈을 둥글게 팠다."""
    round_ = lambda r: [(r * math.cos(math.tau * k / 32), r * math.sin(math.tau * k / 32)) for k in range(33)]
    channel(m, round_(1.7), 0.11)
    m.add(strip(round_(1.45), (-0.05, 0.05), -0.03, 0.026), BRONZE, shade=1.1)
    for k in range(8):
        a = math.tau * k / 8
        m.add(solid([(x, y, z) for y in (-0.03, 0.028) for x, z in ((1.88, -0.13), (2.3, 0.0), (1.88, 0.13))], [(0, 1, 2), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)]), BRONZE, tilt=(0, math.degrees(a), 0), shade=1.25)


def collar_vein(m):
    vein(m, [(1.7 * math.cos(math.tau * k / 32), 1.7 * math.sin(math.tau * k / 32)) for k in range(33)], 0.09, 4)


def bridge_rail(m):
    """다리의 가를 따라 2m씩 잇는 홈. x를 따라간다."""
    channel(m, [(-1.0, 0), (1.0, 0)], 0.11)
    m.add(rivets([(x, 0.0, 0.0) for x in (-0.94, 0.94)], 0.04, (0, 1, 0)), RUST, shade=1.3)


def bridge_vein(m):
    vein(m, [(-0.84 + 0.28 * k, 0) for k in range(7)], 0.085, 6)


def caged_ember(m):
    """구르는 벽에 박은 쇠우리 등. 원점은 유리의 가운데고 +y가 벽에서 나온 쪽이다. 유리의 반지름은 0.2다."""
    m.add(lathe([(0, -0.3), (0.34, -0.3), (0.3, -0.18), (0.2, -0.13), (0, -0.13)], 8, wear=0), BRONZE, shade=1.0)
    for k in range(4):
        a = math.tau * (k + 0.5) / 4
        m.add(tube([(0.28 * math.cos(a), -0.2, 0.28 * math.sin(a)), (0.27 * math.cos(a), 0.05, 0.27 * math.sin(a)), (0, 0.27, 0)], [0.035, 0.03, 0.03], 5, 2), RUST, shade=1.4)
    m.add(tube([(0.27 * math.cos(math.tau * k / 8), 0.03, 0.27 * math.sin(math.tau * k / 8)) for k in range(9)], [0.022] * 9, 4, 1), RUST, shade=1.4)


FLAT = {"wall": False, "deep": 0.2}
LIGHT = {"wall": False, "glow": True}
SOLID = {"wall": False, "deep": 0.5}
BUILD = [
    ("WindFlag", wind_flag, FLAT), ("WindVein", wind_vein, LIGHT), ("RingFlag", ring_flag, FLAT), ("RingVein", ring_vein, LIGHT),
    ("FireFlag", fire_flag, FLAT), ("FireWall", fire_wall, SOLID), ("FirePylon", fire_pylon, SOLID), ("RiverRock", river_rock, SOLID),
    ("StoneCollar", collar, FLAT), ("CollarVein", collar_vein, LIGHT), ("BridgeRail", bridge_rail, FLAT), ("BridgeVein", bridge_vein, LIGHT), ("CagedEmber", caged_ember, SOLID),
]

if __name__ == "__main__":
    export(BUILD)
