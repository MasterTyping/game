"""새 1층 '너새의 지붕'. 첫 방의 쌓은 돌과 비계, 빗장을 지른 큰 문, 돛천, 두 침상을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/roof.py -- \\
    game/assets/dressing/roof.glb [미리보기.png] [만들 모형 이름 ...]

돌의 목록 roof.json은 `STONES=1 cargo test -p sim roof::tests::the_masonry_follows_the_layout`이 적는다. 길이는 sim/src/roof.rs의 수와 같아야 한다.
- 비계의 널은 원점이 윗면의 가운데고 길은 +x, 벽 쪽은 +z다. 장대는 원점에서 위로 4m다.
- 문은 원점이 문지방의 가운데고 방 안쪽이 +z다. 돛천은 위 끝의 가운데가 원점이다.
"""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
sys.path.insert(0, str(Path(__file__).parent))
import mason
from gothic import *
from kit import box, cloth, hoop, lathe, plank, rivets, rock, rope, tube, worn

mason.ROOMS = json.loads((Path(__file__).parent / "roof.json").read_text())

ASH = (0x8A7660, 0x7C6A56, 0x96826A, 0x70604E)
POLE = (0x6E5C48, 0x64523F)
HEMP = (0xA08C66, 0x947F5B)
OAK = (0x5A4636, 0x4E3C2E, 0x665040)
RUST = IRON + (0x4A3A34,)
CANVAS = (0xA39C8A, 0x989180, 0xAFA895)
WOOL = ((0x5E6E78, 0x546470), (0x76785E, 0x6A6C54))
STRAW = (0xA8935E, 0x9A8552)
CLAY = (0x8A6C52, 0x7C6048)


def tread(m, half, radius, count):
    """둥근 길의 9도짜리 한 토막. 널은 길을 가로질러 부챗살로 놓이고 밑의 두 장선에 밧줄로 묶인다."""
    slope = math.tan(math.radians(4.5))
    for k in range(count):
        lo, hi = (-1 + 2 * k / count), (-1 + 2 * (k + 1) / count)
        out = random.uniform(-0.02, 0.16)
        a, b = -half - random.uniform(-0.02, 0.10), half + out
        gap = 0.012
        x = lambda t, z: t * (radius + z) * slope
        y = random.uniform(-0.02, 0.0)
        low = [(x(lo, a) + gap, a), (x(hi, a) - gap, a), (x(hi, b) - gap, b), (x(lo, b) + gap, b)]
        points = [(px, y - 0.11, pz) for px, pz in low] + [(px, y, pz) for px, pz in low]
        m.add(bent(points, [(0, 1, 2, 3), (7, 6, 5, 4)] + [((i + 1) % 4, i, 4 + i, 4 + (i + 1) % 4) for i in range(4)]), ASH, shade=random.uniform(0.74, 1.14))
        for z in (-half * 0.62, half * 0.62):
            m.add(cube(0.05, 0.02, 0.05, 0), RUST, (x((lo + hi) / 2, z), y + 0.006, z))
    for z in (-half * 0.62, half * 0.62):
        long = (radius + z) * slope
        m.add(tube([(-long - 0.12, -0.22, z), (0, -0.23, z + 0.02), (long + 0.12, -0.22, z)], 0.10, 7, 3), POLE, shade=0.85)
        for x in (-long * 0.8, long * 0.8):
            m.add(rope([(x + 0.13 * math.cos(q) * 0.5, -0.20 + 0.15 * math.sin(q), z + 0.15 * math.cos(q)) for q in [math.tau * i / 8 for i in range(9)]], 0.028, 5, 2), HEMP)


def deck(m):
    tread(m, 2.4, 16.5, 5)
    # 장선을 받치는 굵은 가로대
    m.add(tube([(0, -0.40, -2.75), (0, -0.41, 0), (0, -0.40, 2.95)], 0.12, 8, 3), POLE, shade=0.9)


def row(m):
    """짝이 끌어 올려 주는 좁은 다리의 한 토막. 두 가장자리에 굵은 밧줄이 지난다."""
    tread(m, 1.12, 16.5, 5)
    for z in (-1.05, 1.05):
        long = (16.5 + z) * math.tan(math.radians(4.7))
        m.add(rope([(-long, 0.03, z), (-long * 0.4, 0.05, z), (long * 0.4, 0.04, z), (long, 0.03, z)], 0.055, 7, 4), HEMP, shade=1.1)


def pole(m):
    m.add(tube([(0, 0, 0), (0.035, 1.3, -0.02), (-0.03, 2.7, 0.03), (0, 4.0, 0)], [0.135, 0.125, 0.13, 0.12], 8, 4), POLE, shade=1.0)
    for y in (0.9, 2.4, 3.3):
        m.add(rock(0.13, 0.1, 0.13, 1, 6), POLE, (random.uniform(-0.03, 0.03), y, 0.09), shade=0.7)


def lash(m):
    """장대와 가로대가 만나는 데를 여러 번 감은 밧줄. 원점은 만나는 점이다."""
    for k in range(4):
        y = -0.12 + 0.08 * k
        m.add(rope([(0.175 * math.cos(q), y + 0.05 * math.sin(q * 2), 0.175 * math.sin(q)) for q in [math.tau * i / 10 for i in range(11)]], 0.035, 6, 2), HEMP, shade=random.uniform(0.85, 1.1))
    m.add(rope([(0.16, 0, 0.08), (0.24, -0.2, 0.12), (0.2, -0.5, 0.1)], 0.026, 5, 3), HEMP)


def door(m):
    """폭 6, 높이 9의 두 짝 문. 쇠띠를 두른 참나무 널에 큰 빗장 둘을 질렀고, 밑과 틈으로 바깥의 빛이 샌다."""
    half, spring, rise = 3.0, 5.6, 5.0
    top = lambda x: next((y for y in [9.0 - 0.02 * k for k in range(460)] if inside(x, y)), spring)
    def inside(x, y):
        if y <= spring:
            return abs(x) < half
        # 두 원호가 만나는 뾰족 홍예
        r = (half * half + 3.4 * 3.4) / (2 * half)
        return math.hypot(abs(x) + (r - half), y - spring) < r
    n = 14
    for k in range(n):
        lo, hi = -half + 2 * half * k / n, -half + 2 * half * (k + 1) / n
        mid = 0.05 if lo < -0.01 < hi or abs(lo) < 0.01 else 0.0
        h0, h1 = top(lo + 0.03), top(hi - 0.03)
        y0 = random.uniform(0.05, 0.11)
        a, b = lo + 0.014 + mid, hi - 0.014
        z = 0.22 + random.uniform(-0.012, 0.012)
        m.add(bent([(a, y0, 0), (b, y0, 0), (b, h1, 0), (a, h0, 0), (a, y0, z), (b, y0, z), (b, h1, z), (a, h0, z)], [(4, 5, 6, 7), (0, 4, 7, 3), (5, 1, 2, 6), (0, 1, 5, 4)]), OAK, shade=random.uniform(0.72, 1.1))
    for side in (-1, 1):
        for y in (1.0, 3.2, 5.4):
            m.add(cube(2.55, 0.26, 0.05, 0.012), RUST, (side * 1.62, y, 0.25), shade=1.2)
            m.add(lathe([(0, -0.03), (0.30, -0.03), (0.30, 0.05), (0, 0.05)], 10, wear=0), RUST, (side * 0.42, y, 0.24), (90, 0, 0), shade=1.2)
            m.add(rivets([(side * (0.7 + 0.42 * i), y, 0.285) for i in range(6)], 0.045), RUST, shade=1.4)
        m.add(tube([(side * 0.42, 1.95, 0.28), (side * 0.42 + 0.02, 1.75, 0.44), (side * 0.42, 1.55, 0.28)], 0.035, 6, 5), RUST, shade=1.5)
    # 두 빗장과 그것을 문 쇠고리
    for y, tilt in ((2.35, 0.6), (4.35, -0.8)):
        m.add(worn(cube(6.6, 0.42, 0.34, 0.05), 0.02, 5), TIMBER, (0, y, 0.50), (0, 0, tilt), shade=1.7)
        for x in (-2.6, -1.0, 1.0, 2.6):
            m.add(cube(0.16, 0.62, 0.10, 0.015), RUST, (x, y, 0.70), shade=1.3)
            for j in (-1, 1):
                m.add(cube(0.16, 0.10, 0.44, 0.015), RUST, (x, y + j * 0.28, 0.48), shade=1.2)
    # 문틀: 두 겹의 홍예돌과 기둥, 닳은 문지방
    path = arch(half + 0.02, 0.0, spring, (half * half + 3.4 * 3.4) / (2 * half), 9, 7)
    for grow, near, deep, tone in ((0.0, 0.0, 0.55, TRIM), (0.52, 0.0, 0.86, BRICK)):
        for bm in stones(path, grow, grow + 0.5, deep):
            m.add(bm, tone, (0, 0, 0), shade=random.uniform(0.8, 1.08))
    for a in range(5):
        m.add(worn(cube(1.36, 0.22, 1.1, 0.05), 0.03, 4), TRIM, (-2.76 + 1.38 * a, 0.02, 0.62), (random.uniform(-1, 1), 0, 0), shade=random.uniform(0.85, 1.05))


def sail(m):
    """지하실의 남쪽을 가린 헌 돛천. 폭 9, 높이 6. 끝이 해졌다."""
    m.add(cloth(9.0, 6.0, 5, 0.30, (54, 20), 0.22), CANVAS, shade=1.0)
    m.add(tube([(-4.8, 0.05, 0), (0, 0.0, 0), (4.8, 0.05, 0)], 0.09, 8, 4), POLE)
    for k in range(10):
        x = -4.3 + 8.6 * k / 9
        m.add(rope([(x + 0.02, 0.05 + 0.13 * math.sin(q), 0.13 * math.cos(q)) for q in [math.tau * i / 8 for i in range(9)]], 0.022, 5, 2), HEMP)


def cot(m, wool):
    """낮은 널 침상. 머리맡이 -x다. 짚 요가 눌려 있고 담요가 반쯤 젖혀졌다."""
    for x in (-1.05, 1.05):
        for z in (-0.5, 0.5):
            m.add(box(0.14, 0.42, 0.14, 0.015), OAK, (x, 0, z))
    for z in (-0.47, 0.47):
        m.add(plank(2.36, 0.10, 0.16), OAK, (-1.18, 0.24, z))
    m.add(plank(0.12, 1.06, 0.62), OAK, (-1.2, 0.2, 0), shade=0.9)
    m.add(worn(cube(2.2, 0.24, 0.96, 0.10), 0.05, 3), STRAW, (0, 0.46, 0))
    m.add(worn(cube(0.44, 0.17, 0.70, 0.08), 0.03, 4), CANVAS, (-0.82, 0.64, 0.03), (0, 6, -6))
    n = 14
    points, faces = [], []
    for i in range(n + 1):
        for j in range(9):
            u, w = i / n, j / 8 * 2 - 1
            fold = 0.06 * math.sin(u * 9 + w * 2) + 0.03 * math.sin(w * 7 + u * 4)
            drop = max(0, abs(w) - 0.72) * 1.25
            points.append((-0.32 + 1.42 * u + 0.12 * w * (1 - u), 0.63 + fold * 0.6 - drop + (0.14 * (1 - u * 7) if u < 1 / 7 else 0), w * 0.60))
    faces = [(i * 9 + j, i * 9 + j + 1, i * 9 + 10 + j, i * 9 + 9 + j) for i in range(n) for j in range(8)]
    m.add(bent(points, faces), wool, shade=1.0)


def bowl(m):
    """손대지 않은 밥그릇. 김은 게임이 피운다."""
    m.add(lathe([(0, 0), (0.09, 0), (0.10, 0.03), (0.19, 0.12), (0.20, 0.17), (0.17, 0.17), (0.14, 0.12), (0, 0.11)], 14, wear=0), CLAY)
    m.add(lathe([(0, 0.13), (0.155, 0.135), (0.0, 0.17)], 12, wear=0), WAX)


def tools(m):
    """일하다 놓아둔 것: 다듬은 돌, 회반죽 통, 물통, 나무메, 감아 둔 밧줄."""
    for x, y, z, turn, w in ((0, 0, 0, 4, 1.1), (1.12, 0, 0.06, -3, 1.0), (0.5, 0.52, 0.02, 9, 1.05)):
        m.add(worn(cube(w, 0.5, 0.66, 0.04), 0.02, 4), TRIM, (x, y + 0.25, z), (0, turn, 0), shade=random.uniform(0.9, 1.1))
    for x, z, r, h in ((-1.0, 0.35, 0.36, 0.42), (-0.55, 1.1, 0.24, 0.46)):
        m.add(lathe([(0, 0), (r * 0.86, 0), (r, h), (r - 0.05, h), (r * 0.8, 0.1), (0, 0.1)], 14, wear=0), OAK, (x, 0, z), shade=1.2)
        m.add(lathe([(0, h * 0.72), (r * 0.93, h * 0.72)], 14, wear=0), WAX if r > 0.3 else DARK, (x, 0, z), shade=0.8)
        for y in (0.08, h - 0.1):
            m.add(hoop(r * (0.88 + 0.12 * y / h) + 0.012, 0.05, 0.02, 14), RUST, (x, y, z), shade=1.2)
    m.add(tube([(0.4, 0.06, 1.2), (1.3, 0.09, 1.0)], 0.04, 6, 1), POLE, shade=1.2)
    m.add(worn(cube(0.24, 0.26, 0.46, 0.05), 0.02, 4), OAK, (1.35, 0.13, 0.99), (0, 13, 0), shade=1.3)
    for k in range(4):
        r = 0.36 - 0.02 * k
        m.add(rope([(2.2 + r * math.cos(q), 0.05 + 0.085 * k, 0.9 + r * math.sin(q)) for q in [math.tau * i / 12 for i in range(13)]], 0.05, 6, 2), HEMP, shade=random.uniform(0.85, 1.1))


def net(m):
    """장대 사이에 늘어진 그물. 5 × 5m이고 원점은 네 귀퉁이의 높이다."""
    sag = lambda x, z: -0.55 * (1 - (x / 2.5) ** 2) * (1 - (z / 2.5) ** 2)
    for k in range(11):
        u = -2.5 + 0.5 * k
        edge = k in (0, 10)
        for flip in (False, True):
            path = [(t, sag(t, u), u) if flip else (u, sag(u, t), t) for t in [-2.5 + 5 * i / 6 for i in range(7)]]
            m.add(rope(path, 0.045 if edge else 0.018, 5 if edge else 3, 1 if not edge else 2), HEMP, shade=random.uniform(0.85, 1.1))


def gallows(m):
    """두레박을 매단 틀. 원점은 서는 바닥이고 팔은 +x로 1.7m 뻗는다."""
    m.add(tube([(0, 0, 0), (0, 3.6, 0)], 0.14, 8, 3), POLE)
    m.add(tube([(-0.5, 3.35, 0), (1.95, 3.45, 0)], 0.12, 8, 3), POLE)
    m.add(tube([(0, 2.1, 0), (1.05, 3.36, 0)], 0.09, 7, 2), POLE, shade=0.9)
    m.add(lathe([(0, -0.07), (0.26, -0.07), (0.20, 0), (0.26, 0.07), (0, 0.07)], 14, wear=0), OAK, (1.7, 3.1, 0), (90, 0, 0), shade=1.3)
    m.add(cube(0.08, 0.5, 0.24, 0.01), RUST, (1.7, 3.2, 0))
    m.add(rope([(1.44, 3.1, 0), (0.6, 2.0, 0.12), (0.17, 0.95, 0.1)], 0.035, 6, 5), HEMP)
    for y in (0.85, 0.95, 1.05):
        m.add(rope([(0.17 * math.cos(q), y, 0.17 * math.sin(q)) for q in [math.tau * i / 10 for i in range(11)]], 0.035, 6, 2), HEMP)


OPEN = {"wall": False, "deep": 0.9}
FREE = {"wall": False, "deep": 0.35}
BUILD = [("RoofCellarStone", lambda m: mason.build(m, "Cellar", 0, high=10.0), OPEN), ("RoofDeck", deck, FREE), ("RoofRow", row, FREE), ("RoofPole", pole, FREE), ("RoofLash", lash, FREE),
         ("RoofDoor", door, FREE), ("RoofSail", sail, FREE), ("RoofCotA", lambda m: cot(m, WOOL[0]), FREE), ("RoofCotB", lambda m: cot(m, WOOL[1]), FREE), ("RoofBowl", bowl, FREE), ("RoofTools", tools, FREE), ("RoofGallows", gallows, FREE), ("RoofNet", net, FREE)]

if __name__ == "__main__":
    export(BUILD)
