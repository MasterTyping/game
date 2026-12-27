"""앞마당 활주로의 모형. 벼린 쇠로 엮은 레일과 받침, 끊긴 끝, 떨어진 들보, 창살, 종대, 올라타는 자리의 등대.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/rail.py -- \\
    game/assets/dressing/rail.glb [미리보기.png] [만들 모형 이름 ...]

- RailSpan은 -z로 뻗은 1m 한 토막이고 원점은 윗면의 처음이다. RailTorn은 그 끝에 이어 붙는 부러진 끝이다.
- RailYoke는 세 가닥을 잇는 가로보이고, 원점은 가운데 가닥의 윗면이다. RailLeg는 그 밑에 서는 6m 기둥이고 원점은 위쪽 끝이다.
- RailBeam은 세 가닥을 가로지른 들보다. 밑면이 레일에서 0.95 위다. RailGrille의 원점은 가닥의 윗면이다.
- 가닥 사이의 거리는 sim/src/garden/rail.rs의 APART와 같다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from well import *
from gardenworks import BRASS, RUST, STEEL, WOOD, studs

APART = 2.2
IRON = (0x3E4148, 0x4A4C54, 0x363A42)
WORN = (0xB8A070, 0xA89060, 0xC0AC80)


def span(m):
    """닳아 반들거리는 윗대와 가는 밑대를 덩굴처럼 휜 살로 엮었다."""
    m.add(tube([(0, -0.08, 0.02), (0, -0.08, -1.02)], 0.085, 6, 1), WORN)
    m.add(tube([(0, -0.42, 0.02), (0, -0.42, -1.02)], 0.05, 4, 1), IRON)
    for s in (-1, 1):
        m.add(tube([(0, -0.12, -0.5 + s * 0.46), (0, -0.27, -0.5 + s * 0.14), (0, -0.42, -0.5)], 0.032, 3, 1), IRON)


def torn(m):
    """잡아 뜯겨 밑으로 휜 끝. -z 쪽이 끊긴 데다."""
    m.add(tube([(0, -0.08, 0.02), (0, -0.09, -0.4), (0.05, -0.2, -0.75), (0.16, -0.46, -0.95)], [0.085, 0.085, 0.075, 0.03], 7, 3), WORN)
    m.add(tube([(0, -0.42, 0.02), (0, -0.46, -0.3), (-0.08, -0.62, -0.55), (-0.2, -0.9, -0.62)], [0.05, 0.05, 0.045, 0.02], 5, 3), IRON)
    m.add(tube([(0, -0.12, -0.1), (0.04, -0.3, -0.28), (0.14, -0.52, -0.3)], [0.032, 0.03, 0.015], 4, 2), IRON)
    m.add(lathe([(0.13, 0), (0.14, 0.05), (0.13, 0.14)], 8, wear=0), RUST, (0, -0.08, 0.02), (90, 0, 0))


def yoke(m):
    """첨두 홍예로 휜 가로보. 가닥마다 연꽃받침이 물고 있다."""
    w = APART
    m.add(cube(w * 2 + 0.7, 0.14, 0.2, 0.02), IRON, (0, -0.72, 0))
    m.add(cube(w * 2 + 0.4, 0.05, 0.3, 0.01), RUST, (0, -0.6, 0))
    for x in (-w, 0, w):
        m.add(lathe([(0.16, 0), (0.1, 0.07), (0.07, 0.16), (0.13, 0.26), (0.05, 0.3)], 7, wear=0), RUST, (x, -0.62, 0))
    for s in (-1, 1):
        m.add(tube([(s * (w + 0.3), -0.75, 0), (s * w * 0.9, -1.25, 0), (s * w * 0.45, -1.85, 0), (0, -2.6, 0)], [0.05, 0.07, 0.08, 0.1], 6, 3), IRON)
        m.add(tube([(s * w * 0.5, -0.75, 0), (s * w * 0.62, -1.05, 0), (s * w * 0.42, -1.3, 0), (s * w * 0.28, -1.1, 0), (s * w * 0.4, -0.98, 0)], 0.035, 5, 3), IRON)
        m.add(lathe([(0.05, 0), (0.1, 0.1), (0.05, 0.22), (0, 0.4)], 6, wear=0), BRASS, (s * (w + 0.32), -0.6, 0))
    m.add(lathe([(0.12, 0), (0.2, 0.1), (0.2, 0.25), (0.12, 0.38)], 8, wear=0), RUST, (0, -2.75, 0))


def leg(m):
    """네 가닥을 꼬아 세운 쇠기둥 한 토막"""
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        m.add(tube([(0.3 * math.cos(a), 0, 0.3 * math.sin(a)), (0.2 * math.cos(a), -3, 0.2 * math.sin(a)), (0.3 * math.cos(a), -6, 0.3 * math.sin(a))], 0.055, 5, 3), IRON)
        b = a + math.pi / 2
        for j in range(4):
            y = -0.4 - j * 1.5
            m.add(tube([(0.27 * math.cos(a), y, 0.27 * math.sin(a)), (0.24 * math.cos(b), y - 0.8, 0.24 * math.sin(b))], 0.025, 4, 1), IRON)
    for y in (-0.14, -3.05, -5.98):
        m.add(lathe([(0.36, 0), (0.4, 0.05), (0.36, 0.12)], 8, wear=0), RUST, (0, y, 0))


def beam(m):
    """지붕에서 떨어져 걸린 들보. 쇠띠와 끊긴 사슬, 찢긴 천이 매달렸다."""
    w = APART * 2 + 2.2
    for z, y in ((-0.16, 0), (0.17, 0.03)):
        m.add(worn(cube(w, 0.42, 0.32, 0.04), 0.015, 3.0), WOOD, (0, 1.0 + y, z), (0, 0, random.uniform(-0.8, 0.8)), shade=random.uniform(0.85, 1.05))
    for x in (-w / 2 + 0.35, -1.1, 1.1, w / 2 - 0.35):
        m.add(cube(0.16, 0.54, 0.78, 0.01), RUST, (x, 0.95, 0))
        studs(m, [(x, 1.12), (x, 1.32)], 0.4, 0.045)
    for k in range(9):
        x = -w / 2 + 0.5 + k * (w - 1.0) / 8
        m.add(lathe([(0.07, 0), (0.06, 0.12), (0, 0.42 + 0.12 * (k % 2))], 5, wear=0), STEEL, (x, 1.42, 0))
    for s in (-1, 1):
        # 양 끝을 받친 기울어진 버팀대
        m.add(tube([(s * (w / 2 - 0.1), 1.2, 0), (s * (w / 2 + 0.15), 0.2, 0.05), (s * (w / 2 - 0.25), -0.7, 0)], [0.1, 0.12, 0.09], 6, 2), WOOD)
        for k in range(7):
            m.add(lathe([(0.05, 0), (0.065, 0.05), (0.05, 0.1)], 5, wear=0), STEEL, (s * (w / 2 - 0.05), 1.55 + k * 0.17, 0), (0, 0, 60 * (k % 2)))


def grille(m):
    """가닥 하나를 막는 쇠창살. 게임이 위로 끌어 올린다."""
    w, h = 0.86, 2.7
    for k in range(5):
        x = -w + k * w / 2
        m.add(tube([(x, -0.2, 0), (x, h, 0)], 0.045, 5, 1), IRON)
        m.add(lathe([(0.045, 0), (0.09, 0.08), (0, 0.34)], 5, wear=0), STEEL, (x, h, 0))
        m.add(lathe([(0, -0.3), (0.075, -0.06), (0.045, 0)], 5, wear=0), STEEL, (x, -0.2, 0))
    for y in (0.25, 1.2, 2.2):
        m.add(cube(w * 2 + 0.24, 0.1, 0.09, 0.01), RUST, (0, y, 0))
    m.add(tube([(0.3 * math.cos(math.tau * j / 12), 1.72 + 0.3 * math.sin(math.tau * j / 12), 0) for j in range(13)], 0.035, 4, 1), BRASS)
    for s in (-1, 1):
        m.add(lathe([(0.1, 0), (0.1, 0.1)], 7, wear=0), BRASS, (s * (w + 0.06), 1.2, 0.04), (90, 0, 0))


def gallows(m):
    """가닥 바깥에 서서 종을 내민 쇠대. 종은 게임이 단다. 매다는 자리가 원점이고 팔은 +x에서 온다."""
    m.add(tube([(0, 0.05, 0), (0.05, 0.4, 0), (0.5, 0.62, 0), (0.95, 0.35, 0), (1.05, -0.6, 0), (1.05, -2.6, 0)], [0.035, 0.05, 0.06, 0.07, 0.08, 0.08], 6, 3), IRON)
    m.add(tube([(1.05, -0.5, 0), (0.7, -0.2, 0), (0.55, 0.1, 0), (0.68, 0.3, 0), (0.82, 0.18, 0), (0.74, 0.06, 0)], 0.03, 5, 3), IRON)
    m.add(tube([(1.05, -2.5, 0), (0.7, -2.62, 0), (0.0, -2.62, 0)], [0.07, 0.06, 0.05], 5, 2), IRON)
    for y in (-0.7, -1.9):
        m.add(lathe([(0.11, 0), (0.13, 0.05), (0.11, 0.1)], 7, wear=0), RUST, (1.05, y, 0))
    m.add(lathe([(0.05, 0), (0.09, 0.09), (0.04, 0.2), (0, 0.4)], 6, wear=0), BRASS, (0.52, 0.66, 0))


def beacon(m):
    """놀이를 청하는 자리의 돌받침과 쇠등롱. 불은 게임이 켠다. 등잔은 1.75 위다."""
    m.add(lathe([(0.62, 0), (0.62, 0.16), (0.5, 0.22), (0.46, 0.3)], 8, wear=0.01), OLD)
    m.add(lathe([(0.3, 0.3), (0.2, 0.5), (0.15, 0.9), (0.2, 1.2), (0.34, 1.36), (0.36, 1.44)], 8, wear=0.006), TRIM)
    m.add(lathe([(0.34, 1.44), (0.36, 1.5), (0.3, 1.53)], 8, wear=0), BRASS)
    for k in range(6):
        a = math.tau * k / 6
        c, s = math.cos(a), math.sin(a)
        m.add(tube([(0.3 * c, 1.5, 0.3 * s), (0.38 * c, 1.85, 0.38 * s), (0.24 * c, 2.25, 0.24 * s), (0, 2.5, 0)], [0.028, 0.03, 0.028, 0.02], 4, 3), IRON)
    m.add(lathe([(0.1, 2.44), (0.12, 2.52), (0.04, 2.62), (0, 2.86)], 6, wear=0), BRASS)


FREE = {"wall": False, "deep": 0.3}
BUILD = [("RailSpan", span, FREE), ("RailTorn", torn, FREE), ("RailYoke", yoke, FREE), ("RailLeg", leg, FREE), ("RailBeam", beam, FREE), ("RailGrille", grille, FREE), ("RailGallows", gallows, FREE), ("RailBeacon", beacon, FREE)]

if __name__ == "__main__":
    export(BUILD)
