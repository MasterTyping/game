"""태엽 탑의 방마다 되풀이되는 장치의 부품과 째깍의 무대. 태엽 열쇠, 색유리 띠, 등, 바닥의 화살, 톱날, 모래 줄기, 태엽 폭탄, 누운 시계판의 칸을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/wind.py -- \\
    game/assets/dressing/wind.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다.
- 이름이 Glass, Heart, Core로 끝나는 것은 희게 칠한 유리다. 게임이 주인의 빛깔을 곱하고 달군다.
- 무대의 칸은 +x가 바깥이고 원점이 윗면의 가운데다. 치수는 sim/src/clock/face.rs의 수와 같아야 하고, 윗면 위로는 3cm를 넘지 않는다.
"""

import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import solid, worn

# devices.py의 손때 묻은 쇠붙이와 같은 빛깔이다. 그 파일은 부르는 순간 제 모형을 내보내므로 가져오지 못한다.
BRASS = (0x76603C, 0x6A5434, 0x826A42)
BRONZE = (0x38322A, 0x322C28, 0x3E382C)
STEEL = (0x59626E, 0x4E5763)
WHITE = (0xD6D6D6, 0xC6C6C6, 0xE2E2E2)
BLACK = (0x1C1E24, 0x24262C, 0x181A20)
FLAT = (-90, 0, 0)
OPEN = {"wall": False, "deep": 0.5}
THIN = {"wall": False, "deep": 0.15}
FORGED = (0x4A4E56, 0x42464E, 0x545862)
EDGE = (0xA8AEB6, 0x969CA6)
STONE = (0x6A6862, 0x5E5D59, 0x74716A, 0x64635F)
SAND = (0x9A7E52, 0xA4875A, 0x8E7349)


def rod(path, w, t, closed=False):
    """앞뒤가 같은 살. 폭이 2w, 두께가 2t다."""
    return mould(path, [(-w, t * 0.4), (-w * 0.5, t), (w * 0.5, t), (w, t * 0.4), (w, -t * 0.4), (w * 0.5, -t), (-w * 0.5, -t), (-w, -t * 0.4), (-w, t * 0.4)], closed)


def ring(r, n):
    return arc(0, 0, r, 360, 0, n)[:-1]


def pane(outline, z=0.0):
    """시계 방향의 윤곽을 메운 판"""
    return bent([(*p, z) for p in outline], [range(len(outline))[::-1]])


# ---- 태엽 열쇠. 축이 +z이고 폭이 3이다. 자리는 KeySeat에 맞는다.

def lobe(s, grow=0.0, n=18):
    """한쪽 날개의 세잎 창. 잎 하나가 바깥을 본다."""
    path = [((0.36 + 0.31 * abs(math.cos(1.5 * t))) * (1 - grow), t) for t in (math.tau * k / n for k in range(n))]
    path = [(s * (0.95 + r * math.cos(t)), r * math.sin(t)) for r, t in path]
    return path[::-1] if s > 0 else path


def key_iron(m):
    for s in (-1, 1):
        m.add(rod(lobe(s), 0.075, 0.13, True), FORGED)
        m.add(rod(lobe(s, 0.14), 0.022, 0.15, True), BRASS)
        # 잎과 잎 사이에서 가운데의 눈으로 모이는 살
        for t in (60, 180, 300):
            c, d = math.cos(math.radians(t)), math.sin(math.radians(t))
            m.add(rod([(s * (0.95 + 0.40 * c), 0.40 * d), (s * 0.95, 0)][::s], 0.035, 0.10), FORGED)
        for z in (-1, 1):
            m.add(lathe([(0.15, 0), (0.13, 0.09), (0, 0.13)], 8, wear=0), BRASS, (s * 0.95, 0, 0.04 * z), (90 * z, 0, 0))
        # 잎 끝의 가시
        for t in (0, 120, 240):
            c, d = math.cos(math.radians(t)), math.sin(math.radians(t))
            m.add(tube([(s * (0.95 + 0.66 * c), 0.66 * d, 0), (s * (0.95 + 0.92 * c), 0.92 * d, 0)], [0.09, 0.01], 5, 1), FORGED)
    m.add(lathe([(0.24, -0.9), (0.24, -0.72), (0.17, -0.62), (0.17, -0.3), (0.30, -0.2), (0.32, 0.12), (0.22, 0.22), (0.14, 0.34), (0, 0.36)], 10, wear=0), BRASS, tilt=(90, 0, 0))


def key_glass(m):
    for s in (-1, 1):
        path, mid = lobe(s, 0.06), (s * 0.95, 0.0)
        # 잎마다 기울기와 빛깔이 다른 유리
        for z in (-1, 1):
            for a, b in zip(path, path[1:] + path[:1]):
                points = [(*a, 0.03 * z), (*b, 0.03 * z), (*mid, 0.075 * z)]
                m.add(bent(points, [(0, 1, 2) if z < 0 else (2, 1, 0)]), WHITE, shade=random.uniform(0.7, 1.15))


def key_ears(m):
    """1P의 태엽판 위에 얹은 고양이 귀. 원점은 판의 가운데이고 판의 반지름은 2.1이다."""
    for s in (-1, 1):
        m.add(solid([(s * 0.42, 1.98, 0.02), (s * 1.42, 1.50, 0.02), (s * 1.22, 2.72, 0.10), (s * 0.42, 1.98, 0.22), (s * 1.42, 1.50, 0.22)], [(0, 1, 2), (3, 4, 2), (0, 1, 4, 3), (0, 3, 2), (1, 4, 2)]), FORGED)
        m.add(solid([(s * 0.62, 1.98, 0.24), (s * 1.28, 1.68, 0.24), (s * 1.17, 2.44, 0.20), (s * 1.02, 2.02, 0.30)], [(0, 1, 3), (1, 2, 3), (2, 0, 3)]), BRASS)


def key_horns(m):
    """2P의 태엽판 위에 얹은 굽은 두 뿔."""
    for s in (-1, 1):
        m.add(tube([(s * 0.62, 1.88, 0.12), (s * 0.98, 2.20, 0.14), (s * 1.12, 2.62, 0.14), (s * 0.94, 3.02, 0.14)], [0.24, 0.20, 0.13, 0.015], 7, 3), (0xB7A98C, 0xA89A7E))
        m.add(lathe([(0.27, -0.09), (0.30, 0), (0.27, 0.09)], 8, wear=0), BRASS, (s * 0.68, 1.95, 0.12), (0, 0, -40 * s))


# ---- 띠와 등과 바닥의 화살

def strip_iron(m):
    """색유리를 물린 쇠 홈. 길이 2, 높이 0.16이고 뒤가 z=0이다. 앞으로 0.05 나온다."""
    m.add(bent([(-1, -0.075, 0.004), (1, -0.075, 0.004), (1, 0.075, 0.004), (-1, 0.075, 0.004)], [(0, 1, 2, 3)]), DARK)
    for s in (-1, 1):
        m.add(mould([(-1, s * 0.066), (1, s * 0.066)], [(0.016, 0.0), (0.012, 0.042), (-0.012, 0.042), (-0.016, 0.0)][::-1]), BRASS)
    for k in range(9):
        x = -1 + k * 0.25
        m.add(cube(0.032, 0.13, 0.04, 0.0), FORGED if k % 4 else BRASS, (x, -0.065, 0.02))


def strip_glass(m):
    for k in range(8):
        x, a, h = -0.875 + k * 0.25, 0.112, 0.056
        points = [(x - a, -h, 0.012), (x + a, -h, 0.012), (x + a, h, 0.012), (x - a, h, 0.012), (x + random.uniform(-0.04, 0.04), random.uniform(-0.015, 0.015), 0.036)]
        m.add(bent(points, [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)]), WHITE, shade=random.uniform(0.62, 1.15))


def lamp_iron(m):
    """유리 심장을 가둔 쇠 새장. 높이 1.3이고 원점은 유리의 가운데다."""
    m.add(lathe([(0, -0.62), (0.05, -0.56), (0.14, -0.50), (0.30, -0.44), (0.32, -0.36), (0.24, -0.33), (0, -0.33)], 8, wear=0), FORGED)
    for k in range(6):
        t = math.radians(60 * k)
        c, s = math.cos(t), math.sin(t)
        m.add(tube([(0.28 * c, -0.36, 0.28 * s), (0.39 * c, 0.0, 0.39 * s), (0.24 * c, 0.38, 0.24 * s)], 0.026, 4, 3), FORGED)
    m.add(lathe([(0.27, 0.36), (0.33, 0.40), (0.22, 0.50), (0.09, 0.62), (0.05, 0.74), (0, 0.80)], 6, wear=0), BRONZE)
    m.add(lathe([(0.395, -0.03), (0.42, 0.0), (0.395, 0.03)], 12, wear=0), BRASS)


def lamp_heart(m):
    m.add(lathe([(0, -0.36), (0.16, -0.28), (0.29, -0.02), (0.22, 0.24), (0, 0.42)], 7, wear=0), WHITE, loose=True)


def barb_iron(m):
    """바닥에 박은 화살촉. +x를 가리키고 길이 1.5, 폭 2다. 두께 0.03."""
    outer = [(-0.75, -1.0), (0.75, 0.0), (-0.75, 1.0), (-0.32, 0.0)]
    m.add(bar(outer[::-1], 0.10, 0.0, 0.028, True), BRONZE, tilt=FLAT)
    m.add(bar([(-0.30, 0.0), (0.70, 0.0)], 0.05, 0.0, 0.026), BRASS, tilt=FLAT)
    for s in (-1, 1):
        m.add(bar([(-0.30, 0.0), (-0.02, s * 0.46)], 0.04, 0.0, 0.024), BRASS, tilt=FLAT)


def barb_glass(m):
    for s in (-1, 1):
        for path in ([(-0.72, s * 0.94), (-0.33, 0.0), (0.0, s * 0.48)], [(-0.33, 0.0), (0.72, 0.0), (0.0, s * 0.48)]):
            area = (path[1][0] - path[0][0]) * (path[2][1] - path[0][1]) - (path[1][1] - path[0][1]) * (path[2][0] - path[0][0])
            m.add(pane(path if area < 0 else path[::-1], 0.012), WHITE, tilt=FLAT, shade=random.uniform(0.75, 1.1))


# ---- 톱날과 모래

def saw_iron(m):
    """벼린 톱날. 이의 끝이 반지름 1.06, 두께의 반이 0.28이고 z축으로 돈다. 이는 도는 쪽으로 휜다."""
    teeth = 14
    rim = []
    for k in range(teeth):
        t = 360 / teeth * k
        rim += [(0.80, t), (0.94, t + 9), (1.06, t + 24)]
    flat = [(r * math.cos(math.radians(t)), r * math.sin(math.radians(t))) for r, t in rim]
    n = len(flat)
    # 가운데는 두껍고 날은 얇다.
    body = [(0.56 * math.cos(math.tau * k / n), 0.56 * math.sin(math.tau * k / n)) for k in range(n)]
    thin = [0.10 if k % 3 == 0 else 0.055 if k % 3 == 1 else 0.012 for k in range(n)]
    for z in (-1, 1):
        points = [(*p, z * 0.125) for p in body] + [(*p, z * h) for p, h in zip(flat, thin)]
        faces = [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)]
        m.add(bent(points, [f[::-1] for f in faces] if z > 0 else faces), FORGED, loose=True)
        # 갈아 낸 날
        for k in range(teeth):
            a, b, c = flat[k * 3], flat[k * 3 + 1], flat[k * 3 + 2]
            d = flat[(k * 3 + 3) % n]
            m.add(bent([(a[0], a[1], z * 0.104), (b[0], b[1], z * 0.062), (c[0], c[1], z * 0.018), (d[0] * 1.02, d[1] * 1.02, z * 0.10)], [(0, 1, 2, 3)[::z]]), EDGE, shade=random.uniform(0.75, 1.1))
    m.add(bent([p for (x, y), h in zip(flat, thin) for p in ((x, y, -h), (x, y, h))], [(2 * k, 2 * ((k + 1) % n), 2 * ((k + 1) % n) + 1, 2 * k + 1) for k in range(n)]), EDGE, shade=0.8)
    for z in (-1, 1):
        m.add(lathe([(0.60, 0.03), (0.58, 0.15), (0.50, 0.15), (0.48, 0.10), (0, 0.10)], 20, wear=0), BLACK, tilt=(90 * z, 0, 0))
        for k in range(5):
            t = math.radians(72 * k)
            m.add(cube(0.10, 0.34, 0.05, 0.015), FORGED, (0.16 * math.cos(t), 0.16 * math.sin(t), z * 0.12), (0, 0, 72 * k - 90))
        m.add(lathe([(0.24, 0.10), (0.24, 0.17), (0.17, 0.21), (0.10, 0.26), (0, 0.28)], 6, wear=0), BRONZE, tilt=(90 * z, 0, 0))


def sand_veil(m):
    """쏟아지는 모래 줄기. 높이와 지름이 1이고 원점은 밑이다. 가닥마다 끊긴 데가 있다."""
    for k in range(9):
        t, r = 2.4 * k, 0.36 * math.sqrt(k / 9)
        low, high = (0.0 if k < 4 else random.uniform(0, 0.35)), (1.0 if k < 5 else random.uniform(0.6, 0.95))
        path = [(r * math.cos(t) * (1.25 - 0.5 * y) + random.uniform(-0.03, 0.03), y, r * math.sin(t) * (1.25 - 0.5 * y)) for y in (low + (high - low) * j / 5 for j in range(6))]
        m.add(tube(path, [0.13, 0.10, 0.07, 0.10, 0.03], 5, 1), SAND, loose=True)


# ---- 태엽 폭탄

def bomb_shell(m):
    """지름 1.35의 무쇠 알. 갈비 사이의 틈으로 속의 불이 비친다."""
    r = 0.66
    for k in range(10):
        t = math.radians(36 * k)
        path = [(r * math.cos(a) * math.cos(t), r * math.sin(a), r * math.cos(a) * math.sin(t)) for a in (math.radians(-80 + 20 * j) for j in range(9))]
        m.add(tube(path, [0.10, 0.075, 0.055, 0.075, 0.10], 5, 1), FORGED)
    for y, w in ((-0.36, 0.56), (0.0, 0.67), (0.36, 0.56)):
        m.add(lathe([(w - 0.05, y - 0.055), (w + 0.035, y - 0.04), (w + 0.035, y + 0.04), (w - 0.05, y + 0.055)], 20, wear=0), BRONZE)
    for k in range(10):
        t = math.radians(36 * k)
        m.add(gem_stud(), BRASS, (0.69 * math.cos(t), 0, 0.69 * math.sin(t)), (0, 0, -90), 1.0) if k in (0, 5) else m.add(cube(0.07, 0.07, 0.07, 0.015), BRASS, (0.69 * math.cos(t), -0.035, 0.69 * math.sin(t)), (0, -36 * k, 0))
    for s in (-1, 1):
        m.add(lathe([(0, 0.70), (0.13, 0.70), (0.20, 0.64), (0.30, 0.56), (0.24, 0.50), (0, 0.50)][::-1], 10, wear=0), FORGED, tilt=(0 if s > 0 else 180, 0, 0))


def gem_stud():
    return lathe([(0.07, 0), (0.05, 0.05), (0, 0.06)], 6, wear=0)


def bomb_core(m):
    m.add(lathe([(0, -0.58), (0.36, -0.45), (0.57, -0.12), (0.57, 0.12), (0.36, 0.45), (0, 0.58)], 10, wear=0), WHITE, loose=True)


# ---- 째깍의 무대

SLOPE = math.tan(math.pi / 16)


def wedge(m, middle, half, rows, columns, colors, gap=0.05):
    """이웃한 칸과 맞닿는 사다리꼴로 판석을 깐다. 옆 변은 이웃과 똑같이 나눠 가진다."""
    m.add(solid([(x, y, s * (middle + x) * SLOPE) for y in (-0.62, -0.10) for x, s in ((-half, -1), (half, -1), (half, 1), (-half, 1))], [(0, 1, 2, 3), (4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)]), DARK)
    for r in range(rows):
        a, b = -half + 2 * half * r / rows + gap / 2, -half + 2 * half * (r + 1) / rows - gap / 2
        n = columns[r]
        cuts = [-1] + [-1 + 2 * k / n + random.uniform(-0.12, 0.12) / n for k in range(1, n)] + [1]
        for u, v in zip(cuts, cuts[1:]):
            wide = lambda x, q, e: (middle + x) * SLOPE * q + e
            top, d, e = random.uniform(-0.018, 0.0), 0.035, gap / 2
            ends = [(a, u, e), (b, u, e), (b, v, -e), (a, v, -e)]
            low = [(x, -0.2, wide(x, q, w)) for x, q, w in ends]
            mid = [(x, top - d, wide(x, q, w)) for x, q, w in ends]
            high = [(x + (d if x == a else -d), top, wide(x, q, w) + (d if w > 0 else -d)) for x, q, w in ends]
            ring4 = [(k, (k + 1) % 4) for k in range(4)]
            m.add(solid(low + mid + high, [(o + i, o + j, o + 4 + j, o + 4 + i) for o in (0, 4) for i, j in ring4] + [(8, 9, 10, 11)]), colors, shade=random.uniform(0.78, 1.14))


def kerb(m, middle, x, wide, colors=BRONZE, high=0.026, teeth=0, way=1):
    """칸의 폭만큼 두른 쇠테. teeth는 옆으로 나온 이의 수다."""
    long = (middle + x) * SLOPE
    m.add(cube(wide, 0.10 + high, long * 2, 0.0), colors, (x, -0.10, 0))
    m.add(cube(wide * 0.3, 0.02, long * 2, 0.0), BRASS, (x, high - 0.012, 0))
    for k in range(teeth):
        m.add(cube(0.42, 0.62, long * 0.9 / teeth, 0.03), colors, (x + way * 0.04, -1.0, long * (2 * (k + 0.5) / teeth - 1)), shade=0.8)


def spear(m, a, b, wide):
    """시각을 가리키는 창 모양의 놋쇠. 바깥 끝이 뾰족한 잎이다."""
    long = b - a
    outline = [(a, 0.10 * wide), (a + long * 0.10, 0.34 * wide), (a + long * 0.18, 0.14 * wide), (a + long * 0.62, 0.17 * wide), (a + long * 0.74, 0.5 * wide), (b, 0.0)]
    whole = outline + [(x, -y) for x, y in outline[-2::-1]]
    m.add(bar(whole, 0.06, 0.0, 0.028, True), BRASS, tilt=FLAT)
    m.add(pane(whole, 0.012), BLACK, tilt=FLAT)
    m.add(bar([(a + long * 0.1, 0), (b - 0.2, 0)], 0.05, 0.0, 0.026), BRASS, tilt=FLAT)
    m.add(gem_stud(), BRASS, (a + long * 0.74, 0.0, 0), size=(3.2, 0.45, 3.2))


def face_outer(m):
    """바깥 고리의 한 칸. 반지름 18.7에서 30까지다."""
    middle, half = 24.35, 5.65
    wedge(m, middle, half, 5, [3, 4, 4, 5, 5], STONE)
    kerb(m, middle, half - 0.42, 0.55, teeth=9)
    kerb(m, middle, 0.22 - half, 0.34)
    kerb(m, middle, half - 1.75, 0.10)
    # 두 테 사이의 분 눈금
    for k in range(6):
        z = (middle + half - 1.2) * SLOPE * (2 * (k + 0.5) / 6 - 1)
        m.add(cube(0.7, 0.03, 0.09, 0.0), BRASS, (half - 1.22, -0.004, z))
    spear(m, -4.7, 3.6, 1.5)
    long = (middle - 1) * SLOPE
    m.add(solid([(x, y, s * z) for y in (-1.5, -0.6) for x, s, z in ((-half + 0.5, -1, long * 0.75), (half - 0.7, -1, long * 1.05), (half - 0.7, 1, long * 1.05), (-half + 0.5, 1, long * 0.75))], [(0, 1, 2, 3), (4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)]), STONE, shade=0.7)


def face_inner(m):
    """안쪽 고리의 한 칸. 반지름 8.7에서 18까지이고, 솟으면 옆면의 톱니가 드러난다."""
    middle, half = 13.35, 4.65
    wedge(m, middle, half, 4, [2, 3, 3, 3], (0x55524C, 0x4C4A46, 0x5E5A52))
    for x, side in ((half - 0.22, 1), (0.22 - half, -1)):
        kerb(m, middle, x, 0.36, teeth=5, way=side)
        long = (middle + x) * SLOPE
        m.add(cube(0.24, 1.75, long * 2, 0.0), FORGED, (x, -1.85, 0))
        m.add(cube(0.40, 0.16, long * 2, 0.0), BRONZE, (x, -1.30, 0))
        m.add(cube(0.44, 0.18, long * 2, 0.0), BRONZE, (x, -1.90, 0))
    kerb(m, middle, -0.6, 0.10)
    kerb(m, middle, -0.95, 0.10)
    spear(m, 2.0, 4.0, 0.7)


def face_hub(m):
    """가운데 판. 반지름 8.08이고 별이 열두 시를 가리킨다."""
    for low, high, count, colors in ((1.95, 4.3, 12, (0x343A40, 0x2E343A, 0x3A4046)), (4.65, 6.9, 24, STONE), ):
        for k in range(count):
            a, b = 360 / count * k + 14 / low / 2, 360 / count * (k + 1) - 14 / low / 2
            if b - a < 2:
                continue
            path = arc(0, 0, high, b, a, 3) + arc(0, 0, low, a, b, 2)
            n, top = len(path), random.uniform(-0.016, 0.0)
            m.add(bent([(*p, -0.1) for p in path] + [(*p, top) for p in path], [(i, i + n, (i + 1) % n + n, (i + 1) % n) for i in range(n)] + [tuple(range(n, 2 * n))[::-1]]), colors, tilt=FLAT, shade=random.uniform(0.8, 1.15))
    m.add(lathe([(0, -0.62), (8.08, -0.62), (8.08, -0.06), (0, -0.06)], 48, wear=0), DARK)
    for r, wide, colors in ((7.72, 0.72, BRONZE), (7.98, 0.12, BRASS), (7.42, 0.10, BRASS), (4.48, 0.26, BRASS), (1.85, 0.20, BRASS)):
        m.add(bar(ring(r, 48), wide, -0.1, 0.022 if wide > 0.5 else 0.028, True), colors, tilt=FLAT)
    for k in range(60):
        t = math.radians(6 * k)
        m.add(cube(0.40, 0.024, 0.05 if k % 5 else 0.14, 0.0), BRASS, (7.70 * math.cos(t), 0.004, 7.70 * math.sin(t)), (0, -6 * k, 0))
    # 큰 살 넷과 작은 살 여덟
    for k in range(12):
        t, big = 30 * k, k % 3 == 0
        long, wide = (6.85, 0.62) if big else (4.25, 0.30)
        for s, shade in ((1, 1.15), (-1, 0.62)):
            turn = Matrix.Rotation(math.radians(t), 2)
            path = [turn @ Vector(p) for p in ((1.6, 0.0), (2.5 if big else 2.3, s * wide), (long, 0.0))]
            area = (path[1] - path[0]).cross(path[2] - path[0])
            m.add(pane(path if area < 0 else path[::-1], 0.024), BRASS, tilt=FLAT, shade=shade)
    m.add(lathe([(0, 0.0), (1.75, 0.0), (1.70, 0.018), (0, 0.018)], 28, wear=0), BRONZE)
    for k in range(8):
        turn = Matrix.Rotation(math.radians(45 * k), 2)
        m.add(bar([turn @ Vector(p) for p in arch(0.36, 0.45, 0.85, 0.75, 4)], 0.07, 0.0, 0.028), BRASS, tilt=FLAT)
    m.add(lathe([(0, 0), (0.42, 0.0), (0.36, 0.028), (0, 0.028)], 16, wear=0), BRASS)


def face_post(m):
    """들이받으면 울리는 종 기둥. 원점은 윗면(높이 5)이고 네 기둥 사이에 종이 걸렸다."""
    m.add(worn(cube(2.7, 0.5, 2.7, 0.10), 0.03, 2), STONE, (0, -5.0, 0))
    m.add(worn(cube(2.3, 0.36, 2.3, 0.08), 0.02, 2), TRIM, (0, -4.5, 0))
    m.add(lathe([(0.82, -4.15), (0.70, -3.95), (0.66, -2.85), (0.84, -2.66), (0.95, -2.5), (0, -2.5)], 8, wear=0.01), STONE)
    for k in range(4):
        t = math.radians(45 + 90 * k)
        x, z = 1.05 * math.cos(t), 1.05 * math.sin(t)
        m.add(lathe([(0.26, -4.2), (0.20, -4.0), (0.17, -3.8), (0.17, -0.55), (0.26, -0.36), (0.28, -0.2)], 8, wear=0), FORGED, (x, 0, z))
        for y in (-2.6, -1.5):
            m.add(lathe([(0.18, y - 0.08), (0.24, y), (0.18, y + 0.08)], 8, wear=0), BRASS, (x, 0, z))
        u = math.radians(90 * k)
        m.add(mould([(p[0], p[1]) for p in arch(0.62, -1.4, -1.0, 0.95, 4)], [(0.0, -0.07), (0.0, 0.07), (0.14, 0.07), (0.14, -0.07)]), FORGED, (0.80 * math.sin(u), 0, 0.80 * math.cos(u)), (0, 90 * k, 0))
    # 종과 멍에
    m.add(lathe([(0.60, -2.30), (0.64, -2.20), (0.52, -2.02), (0.42, -1.6), (0.36, -1.15), (0.22, -0.92), (0, -0.88)], 18, wear=0.004), (0x9A7434, 0x8A682E))
    for y in (-2.08, -1.32):
        m.add(lathe([(0.52 if y < -2 else 0.40, y - 0.03), (0.56 if y < -2 else 0.43, y), (0.52 if y < -2 else 0.38, y + 0.03)], 18, wear=0), BRASS)
    m.add(tube([(0, -2.0, 0), (0.05, -2.42, 0)], [0.05, 0.12], 6, 1), FORGED)
    m.add(cube(0.2, 0.7, 0.2, 0.03), FORGED, (0, -0.95, 0))
    m.add(worn(cube(2.2, 0.26, 2.2, 0.07), 0.015, 2), TRIM, (0, -0.26, 0))


def face_crown(m):
    """종 기둥의 지붕과 가시. 기둥이 바닥까지 박히면 게임이 함께 접는다."""
    for k in range(4):
        t = math.radians(45 + 90 * k)
        m.add(lathe([(0.20, 0.0), (0.14, 0.3), (0.05, 0.85), (0, 1.0)], 5, wear=0), FORGED, (1.05 * math.cos(t), 0, 1.05 * math.sin(t)))
    m.add(lathe([(1.0, 0.0), (0.62, 0.36), (0.34, 1.0), (0.14, 1.55), (0.06, 1.72), (0.13, 1.84), (0, 2.05)], 4, wear=0, turn=45), SLATE)
    for k in range(4):
        t = math.radians(45 + 90 * k)
        m.add(tube([(0.98 * math.cos(t), 0.02, 0.98 * math.sin(t)), (0.36 * math.cos(t), 1.0, 0.36 * math.sin(t)), (0.05, 1.7, 0)], 0.05, 4, 1), BRASS)


def face_hand(m):
    """다리가 되는 바늘. 원점은 딛는 토막의 윗면 가운데이고 길이 12.6, 폭 3.4다. 안쪽으로는 축까지 얇은 살이 이어진다."""
    x0, x1, w = -6.3, 6.3, 1.7
    m.add(cube(12.6, 0.36, 3.36, 0.04), FORGED, (0, -0.40, 0), shade=0.7)
    for k in range(9):
        a = x0 + 0.25 + k * 1.36
        m.add(worn(cube(1.30, 0.06, 2.72, 0.015), 0.006, 3), STEEL, (a + 0.64, -0.055, 0), shade=random.uniform(0.7, 1.0))
    for s in (-1, 1):
        m.add(cube(12.6, 0.30, 0.22, 0.03), BRONZE, (0, -0.285, s * (w - 0.13)))
        m.add(cube(12.4, 0.03, 0.07, 0.0), BRASS, (0, -0.006, s * (w - 0.13)))
        # 옆에서 보이는 매달린 투각
        for k in range(9):
            m.add(mould([(x + x0 + 0.95 + k * 1.34, y) for x, y in arc(0, -0.42, 0.58, 180, 360, 7)], [(-0.05, -0.05), (-0.05, 0.05), (0.05, 0.05), (0.05, -0.05)]), FORGED, (0, 0, s * (w - 0.15)))
    for k in range(4):
        x = x0 + 1.8 + k * 3.0
        path = [(x - 1.1, 0), (x, 0.85), (x + 1.1, 0), (x, -0.85)]
        m.add(bar(path, 0.09, -0.02, 0.022, True), BRASS, tilt=FLAT)
        m.add(bar(ring_at(x, 0.32), 0.07, -0.02, 0.022, True), BRASS, tilt=FLAT)
    m.add(cube(17.0, 0.05, 0.62, 0.0), FORGED, (-14.8, -0.115, 0))
    for s in (-1, 1):
        m.add(cube(17.0, 0.05, 0.08, 0.0), BRASS, (-14.8, -0.105, s * 0.32))
    m.add(lathe([(0, -0.09), (1.1, -0.09), (1.0, -0.05), (0, -0.05)], 20, wear=0), BRASS, (-23.3, 0, 0))


def ring_at(x, r, n=12):
    return [(x + a, b) for a, b in ring(r, n)]


GLASS = {"glow": True, "smooth": 5}
BUILD = [
    ("KeyIron", key_iron, THIN), ("KeyGlass", key_glass, GLASS), ("KeyEars", key_ears, THIN), ("KeyHorns", key_horns, THIN),
    ("StripIron", strip_iron, THIN), ("StripGlass", strip_glass, GLASS), ("CageIron", lamp_iron, THIN), ("CageHeart", lamp_heart, GLASS),
    ("BarbIron", barb_iron, THIN), ("BarbGlass", barb_glass, GLASS), ("SawIron", saw_iron, {"wall": False, "deep": 0.25, "smooth": 25}), ("SandVeil", sand_veil, THIN),
    ("BombShell", bomb_shell, THIN), ("BombCore", bomb_core, GLASS),
    ("FaceOuter", face_outer, OPEN), ("FaceInner", face_inner, OPEN), ("FaceHub", face_hub, THIN), ("FacePost", face_post, OPEN), ("FaceCrown", face_crown, OPEN), ("FaceHand", face_hand, OPEN),
]

if __name__ == "__main__":
    export(BUILD)
