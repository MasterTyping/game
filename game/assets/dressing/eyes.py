"""저마다 다른 속. 눈의 둘레에 매달린 다섯 방의 뒷벽, 쓰러진 두 탑의 안벽, 거꾸로 선 성의 구르는 방 네 면, 화덕의 숯과 기름독, 갱의 탑 겉면이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/eyes.py -- \\
    game/assets/dressing/eyes.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py와 stump.py의 것이고 좌표도 같다: y가 위, +z가 앞. 구르는 방의 것은 어느 면이든 바닥이 되므로 밟는 면에서 12cm 넘게 튀어나오지 않는다.
유리는 게임이 GLOW로 그리므로 따로 떼었다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
sys.path.insert(0, str(Path(__file__).parent))
from gothic import *
from kit import leaf, rivets, rock, solid, worn
from stump import BRONZE, CHAPEL, NORTH, OAK, OLD, OPEN, RUST
from arms import GOLD, HEX, IRON, REACH, hoop, spun
from manor import COPPER, PLASTER, WINE, beam, slab
from way import LONG, husk, ring_box

C = CHAPEL
BONE = (0xC8BCA0, 0xB4A88C, 0xD8CDB2)
MOSS = (0x46603A, 0x54703E, 0x3A5234)
HERB = (0x6E8A44, 0x8A7A3C, 0x587A4A, 0x9A6A40)
LAPIS = (0x27447E, 0x2F5296, 0x20386A, 0x3A62A8)
VERDIGRIS = (0x4E8A7E, 0x44786E, 0x5E9A8A)
BASALT = (0x4A424C, 0x3E3842, 0x565060)
JARS = (0x3E7A66, 0x9A5A34, 0x4A6A92, 0x8C8478, 0x7A8A3E)
FLAT = {"wall": False, "deep": 0.3}
WALL = {"wall": False, "deep": 0.7}


# ---- 눈의 둘레에 매달린 방의 뒷벽. 안벽까지 5.5고 벽면은 z=-4다.

def back(m, colors, shade, hole=lambda x, y: False, tall=0.6875, long=1.1):
    """돌을 쌓은 뒷벽. hole인 자리는 비워 깊은 속이 보인다."""
    for z, s in ((NORTH - 0.75, 2.2), (NORTH - 0.98, 1.5)):
        face = [(-C - 0.5, -C - 0.5, z), (C + 0.5, -C - 0.5, z), (C + 0.5, C + 0.5, z), (-C - 0.5, C + 0.5, z)]
        m.add(bent(face if s > 2 else face[::-1], [(0, 1, 2, 3)]), DARK, shade=s)
    rows = round(2 * C / tall)
    for j in range(rows):
        x = -C - (long / 2 if j % 2 else 0)
        while x < C:
            a, b = max(x, -C), min(x + long, C)
            y = -C + 2 * C * j / rows
            if b - a > 0.15 and not hole((a + b) / 2, y + tall / 2):
                m.add(block(b - a - 0.02, 2 * C / rows - 0.02, random.uniform(0, 0.08), 0.0, -0.4), colors, ((a + b) / 2, y, NORTH - 0.12), shade=random.uniform(*shade))
            x += long


def organ(m):
    """파이프 오르간. 금빛 관이 벽을 다 채우고, 관마다 입이 뚫렸다."""
    back(m, OLD, (0.55, 0.75))
    m.add(cube(2 * C, 1.5, 0.75, 0.04), OAK, (0, -C, NORTH + 0.05), shade=1.0)
    for k in range(9):
        m.add(cube(1.06, 1.06, 0.1, 0.03), OAK, (-4.88 + 1.22 * k, -C + 0.2, NORTH + 0.42), shade=random.uniform(1.2, 1.5))
    # 세 탑으로 묶인 관. 탑의 가운데 관이 가장 길다.
    for middle, count, high in ((0.0, 7, 8.2), (-3.75, 5, 6.6), (3.75, 5, 6.6)):
        for k in range(count):
            off = k - (count - 1) / 2
            r = 0.26 - 0.022 * abs(off)
            x, tall = middle + off * 0.55, high - 0.75 * abs(off)
            z = NORTH + 0.32 - 0.05 * abs(off)
            m.add(lathe([(0, 0), (0.07, 0.02), (r, 0.7), (r, tall), (r * 0.8, tall), (0, tall - 0.12)], 12, wear=0), GOLD, (x, -C + 1.5, z), shade=random.uniform(1.15, 1.5))
            m.add(slab((-r * 0.6, 0.78), (r * 0.6, 0.78), (0.0, 1.3), (-0.01, 1.3), 0, 0.05, 0), DARK, (x, -C + 1.5, z + r - 0.03), shade=1.2)
            m.add(hoop([(r, tall - 0.2), (r + 0.04, tall - 0.2), (r + 0.04, tall - 0.08), (r, tall - 0.08)], 12), BRONZE, (x, -C + 1.5, z), shade=1.0)
        half = count * 0.55 / 2 + 0.12
        for side in (-1, 1):
            m.add(cube(0.24, high - 0.6, 0.5, 0.04), OAK, (middle + side * half, -C + 1.5, NORTH + 0.1), shade=1.35)
            m.add(lathe([(0, 0), (0.18, 0), (0.12, 0.2), (0.2, 0.36), (0, 0.8)], 8, wear=0), GOLD, (middle + side * half, -C + high + 0.9, NORTH + 0.14), shade=1.2)
        m.add(beam((middle - half, -C + 1.5 + high * 0.36), (middle + half, -C + 1.5 + high * 0.36), 0.2, NORTH + 0.1, NORTH + 0.64), OAK, shade=1.45)
    # 건반과 악보대는 한가운데 발치다.
    m.add(cube(2.6, 0.16, 0.5, 0.02), OAK, (0, -C + 1.5, NORTH + 0.45), shade=1.5)
    m.add(cube(2.2, 0.06, 0.26, 0.01), BONE, (0, -C + 1.66, NORTH + 0.5), shade=1.3)
    for k in range(20):
        m.add(cube(0.05, 0.05, 0.16, 0), DARK, (-1.02 + 0.107 * k, -C + 1.72, NORTH + 0.44))


def skull(m, at, size, turn):
    m.add(lathe([(0, -0.10), (0.10, -0.12), (0.155, -0.02), (0.17, 0.1), (0.12, 0.22), (0, 0.27)], 8, wear=0.01), BONE, at, (0, turn, 0), size, shade=random.uniform(0.85, 1.2))
    a = math.radians(turn)
    for side in (-0.065, 0.065):
        spot = Vector(at) + size * Vector((side * math.cos(a) + 0.15 * math.sin(a), 0.04, -side * math.sin(a) + 0.15 * math.cos(a)))
        m.add(cube(0.07, 0.075, 0.04, 0), DARK, spot, (0, turn, 0), size)


def crypt(m):
    """납골당. 층층이 뚫린 벽감에 해골이 줄지어 앉았고, 가운데에는 관을 넣은 깊은 아치가 있다."""
    niche = lambda x, y: abs(x) < 1.9 and -C < y < 1.4 - 0.5 * x * x or abs(abs(x) - 3.75) < 1.35 and any(abs(y - k) < 0.62 for k in (-4.3, -2.2, -0.1, 2.0, 4.1))
    back(m, OLD, (0.62, 0.85), niche)
    for side in (-1, 1):
        for y in (-4.3, -2.2, -0.1, 2.0, 4.1):
            x = side * 3.75
            m.add(cube(3.0, 0.2, 0.62, 0.03), TRIM, (x, y - 0.86, NORTH - 0.18), shade=0.95)
            for piece in stones([(px + x, py) for px, py in arch(1.35, y - 0.6, y + 0.2, 1.9, 4, 1)], 0.0, 0.26, 0.2, 0.02):
                m.add(piece, TRIM, (0, 0, NORTH - 0.16), shade=random.uniform(0.8, 1.05))
            for k in range(6):
                if random.random() < 0.9:
                    skull(m, (x - 1.05 + 0.42 * k, y - 0.54, NORTH - 0.15), random.uniform(1.15, 1.35), random.uniform(-24, 24))
            if random.random() < 0.7:
                for k in range(5):
                    skull(m, (x - 0.85 + 0.42 * k, y - 0.14, NORTH - 0.28), 1.2, random.uniform(-24, 24))
    for piece in stones(arch(1.9, -C, -0.3, 2.3, 7, 4), 0.0, 0.5, 0.3, 0.03):
        m.add(piece, TRIM, (0, 0, NORTH - 0.18), shade=random.uniform(0.9, 1.15))
    # 덮개가 비껴 열린 관
    m.add(cube(3.3, 1.15, 0.8, 0.05), OLD, (0, -C, NORTH - 0.25), shade=1.15)
    for k in range(3):
        m.add(cube(0.8, 0.7, 0.08, 0.03), TRIM, (-1.05 + 1.05 * k, -C + 0.2, NORTH + 0.17), shade=1.0)
    m.add(cube(3.4, 0.26, 0.85, 0.06), TRIM, (0.35, -C + 1.18, NORTH - 0.2), (0, 0, 4), shade=1.2)
    m.add(cube(0.24, 2.3, 0.14, 0.04), BRONZE, (0, -2.6, NORTH - 0.62), shade=1.3)
    m.add(cube(1.2, 0.24, 0.14, 0.04), BRONZE, (0, -1.4, NORTH - 0.62), shade=1.3)


def herbs(m):
    """약초방. 선반마다 단지와 병이 섰고, 들보에 말린 단이 걸렸고, 깨진 벽으로 담쟁이가 파고들었다."""
    back(m, PLASTER, (0.6, 0.8), tall=0.9, long=1.9)
    for x in (-C + 0.2, -1.9, 1.9, C - 0.2):
        m.add(cube(0.34, 2 * C, 0.4, 0.04), OAK, (x, -C, NORTH + 0.02), shade=1.2)
    for x0, x1 in ((-C + 0.3, -1.9), (1.9, C - 0.3)):
        for y in (-3.9, -2.3, -0.7, 0.9):
            m.add(cube(x1 - x0, 0.14, 0.62, 0.02), OAK, ((x0 + x1) / 2, y, NORTH + 0.16), shade=1.4)
            x = x0 + 0.35
            while x < x1 - 0.2:
                r = random.uniform(0.15, 0.24)
                tall = random.uniform(2.2, 3.8)
                m.add(lathe([(0, 0), (r * 0.8, 0), (r, r * 0.8), (r, r * tall * 0.6), (r * 0.4, r * tall * 0.8), (r * 0.5, r * tall), (0, r * tall)], 9, wear=0.004), (random.choice(JARS),), (x, y + 0.14, NORTH + 0.18), shade=random.uniform(1.1, 1.6))
                x += r * 2 + random.uniform(0.04, 0.3)
        # 말린 단
        m.add(tube([(x0, 3.5, NORTH + 0.3), (x1, 3.5, NORTH + 0.3)], [0.06, 0.06], 6, 1), OAK, shade=1.2)
        for k in range(5):
            x = x0 + 0.4 + (x1 - x0 - 0.8) * k / 4
            color = (random.choice(HERB),)
            m.add(cube(0.2, 0.1, 0.2, 0.02), WINE, (x, 3.24, NORTH + 0.3), shade=1.4)
            for j in range(6):
                m.add(leaf(random.uniform(0.8, 1.15), 0.24, 0.3, 0.3, 2), color, (x, 3.3, NORTH + 0.3), (random.uniform(145, 175), 60 * j, 0), shade=random.uniform(0.9, 1.4))
    # 가운데의 약틀: 구리 증류기
    m.add(cube(3.0, 1.3, 0.8, 0.05), OAK, (0, -C, NORTH + 0.1), shade=1.1)
    m.add(lathe([(0, 0), (0.55, 0.05), (0.75, 0.5), (0.62, 1.0), (0.26, 1.3), (0.22, 1.7), (0.4, 2.0), (0.3, 2.35), (0, 2.45)], 18, wear=0.01), COPPER, (-0.5, -C + 1.3, NORTH + 0.18), shade=1.5)
    m.add(tube([(-0.4, -C + 3.6, NORTH + 0.18), (0.3, -C + 3.9, NORTH + 0.2), (0.9, -C + 3.0, NORTH + 0.2), (0.95, -C + 2.0, NORTH + 0.2)], [0.09, 0.08, 0.07, 0.06], 7, 5), COPPER, shade=1.6)
    m.add(lathe([(0, 0), (0.3, 0.02), (0.36, 0.3), (0.12, 0.6), (0.14, 0.75), (0, 0.76)], 12, wear=0), VERDIGRIS, (0.95, -C + 1.3, NORTH + 0.2), shade=1.8)
    # 벽을 타고 내려온 담쟁이
    for k in range(70):
        x = random.gauss(0, 1.0)
        y = C - abs(random.gauss(0, 2.4))
        if abs(x) < 1.7 and y > -1.4:
            m.add(leaf(0.42, 0.34, 0.4, 0.25, 2), MOSS, (x, y, NORTH + 0.05), (random.uniform(110, 160), random.uniform(-50, 50), 0), shade=random.uniform(1.2, 2.0))


def wheel(m):
    """장미창. 벽을 통째로 뚫은 지름 9의 바퀴 창이고 가운데에 쇠 해가 걸렸다."""
    back(m, OLD, (0.8, 1.05), lambda x, y: math.hypot(x, y) < 4.3)
    ring = arc(0, 0, 4.3, 360, 0, 40)[:-1]
    for k, piece in enumerate(stones(arc(0, 0, 4.3, 360, 0, 32), 0.0, 0.6, 0.26)):
        m.add(piece, TRIM if k % 2 else OLD, (0, 0, NORTH - 0.18), shade=random.uniform(0.95, 1.15))
    m.add(mould(ring, [(-0.12, -0.3), (-0.12, 0.1), (0.0, 0.2), (0.1, 0.05)], True), TRIM, (0, 0, NORTH - 0.1), shade=1.2)
    for r in (1.25, 2.9):
        m.add(bar(arc(0, 0, r, 360, 0, 32)[:-1], 0.24, 0.0, 0.3, True), TRIM, (0, 0, NORTH - 0.36), shade=1.15)
    for k in range(12):
        a = math.radians(30 * k)
        way = Vector((math.cos(a), math.sin(a)))
        m.add(bar([way * 1.25, way * 4.3], 0.22, 0.0, 0.32), TRIM, (0, 0, NORTH - 0.36), shade=1.15)
        b = a + math.radians(15)
        m.add(bar(arc(3.55 * math.cos(b), 3.55 * math.sin(b), 0.62, 360, 0, 14)[:-1], 0.12, 0.0, 0.24, True), TRIM, (0, 0, NORTH - 0.36), shade=1.05)
    for k in range(16):
        m.add(slab((0.5, -0.1), (1.2, -0.02), (1.2, 0.02), (0.5, 0.1), 0, 0.12, 0), GOLD, (0, 0, NORTH - 0.05), (0, 0, 22.5 * k), shade=1.4)
    m.add(lathe([(0, 0), (0.62, 0), (0.55, 0.12), (0.2, 0.2), (0, 0.22)], 20, wear=0), GOLD, (0, 0, NORTH - 0.08), (90, 0, 0), shade=1.3)


def wheel_glass(m):
    hues = ((0x6A4CC8, 0x8A66E0), (0x3C6CD8, 0x5A8CF0), (0xD07ACC, 0xF0A8E0), (0x4848A8, 0x3A6AB8))
    for n, (low, high, count) in enumerate(((0.0, 1.25, 12), (1.25, 2.1, 24), (2.1, 2.9, 24), (2.9, 4.3, 36))):
        for k in range(count):
            a, b = 360 / count * k + 0.7, 360 / count * (k + 1) - 0.7
            shape = arc(0, 0, high - 0.02, b, a, 3) + ([(0, 0)] if low == 0 else arc(0, 0, low + 0.02, a, b, 3))
            m.add(bent([(*p, NORTH - 0.3) for p in shape], [range(len(shape))[::-1]]), hues[(n + k % 2) % 4], shade=random.uniform(0.55, 1.1))


def vault(m):
    """보물 창고. 못을 박은 쇠벽 한가운데에 둥근 금고문이 있고, 양쪽 창살 너머에 금이 쌓였다."""
    for z, s in ((NORTH - 0.75, 2.0), (NORTH - 0.98, 1.5)):
        face = [(-C - 0.5, -C - 0.5, z), (C + 0.5, -C - 0.5, z), (C + 0.5, C + 0.5, z), (-C - 0.5, C + 0.5, z)]
        m.add(bent(face if s == 2.0 else face[::-1], [(0, 1, 2, 3)]), DARK, shade=s)
    cell = lambda x, y: abs(abs(x) - 4.25) < 1.0 and y < 0.4
    for i in range(6):
        for j in range(6):
            w = 2 * C / 6
            x, y = -C + w * i, -C + w * j
            if cell(x + w / 2, y + w / 2):
                continue
            m.add(cube(w - 0.05, w - 0.05, 0.3, 0.04), IRON, (x + w / 2, y, NORTH - 0.24 - random.uniform(0, 0.05)), shade=random.uniform(1.0, 1.5))
            m.add(rivets([(x + w / 2 + dx, y + w / 2 + dy, NORTH - 0.09) for dx in (-0.72, 0.72) for dy in (-0.72, 0.72)], 0.08), BRONZE, shade=1.3)
    for side in (-1, 1):
        x = side * 4.45
        for k in range(120):
            y = -C + abs(random.gauss(0, 1.5))
            m.add(cube(0.26, 0.07, 0.26, 0), GOLD, (x + random.uniform(-0.9, 0.9), min(y, -0.6), NORTH - 0.42 + random.uniform(-0.12, 0.12) - 0.05 * (y + C)), (random.uniform(-50, 50), random.uniform(0, 90), random.uniform(-50, 50)), shade=random.uniform(1.1, 2.0))
        m.add(cube(1.9, 1.4, 0.3, 0.1), GOLD, (x, -C, NORTH - 0.5), shade=1.0)
        for k in range(6):
            m.add(tube([(x - 0.85 + 0.34 * k, -C, NORTH), (x - 0.85 + 0.34 * k, 0.1, NORTH)], [0.05, 0.05], 6, 1), IRON, shade=1.7)
        for y in (-3.6, -1.8, 0.1):
            m.add(cube(2.1, 0.16, 0.16, 0.02), RUST, (x, y, NORTH), shade=1.5)
    # 금고문
    m.add(lathe([(0, 0), (3.1, 0), (3.1, 0.3), (2.85, 0.42), (2.6, 0.3), (2.5, 0.24), (0, 0.24)], 40, wear=0.005), RUST, (0, 0.2, NORTH - 0.15), (90, 0, 0), shade=1.5)
    m.add(hoop([(2.5, 0.2), (2.62, 0.2), (2.62, 0.38), (2.5, 0.38)], 40), GOLD, (0, 0.2, NORTH - 0.15), (90, 0, 0), shade=1.4)
    m.add(rivets([(2.85 * math.cos(math.tau * k / 24), 0.2 + 2.85 * math.sin(math.tau * k / 24), NORTH + 0.26) for k in range(24)], 0.09), GOLD, shade=1.2)
    for k in range(8):
        m.add(slab((0.8, -0.16), (2.35, -0.12), (2.35, 0.12), (0.8, 0.16), 0.0, 0.24), IRON, (0, 0.2, NORTH + 0.05), (0, 0, 45 * k + 22.5), shade=1.8)
    # 돌리는 바퀴
    m.add(hoop([(1.02, 0), (1.18, 0), (1.18, 0.16), (1.02, 0.16)], 28), GOLD, (0, 0.2, NORTH + 0.3), (90, 0, 0), shade=1.5)
    for k in range(3):
        m.add(slab((-1.4, -0.08), (1.4, -0.08), (1.4, 0.08), (-1.4, 0.08), 0, 0.12), GOLD, (0, 0.2, NORTH + 0.3), (0, 0, 60 * k), shade=1.3)
    m.add(lathe([(0, 0), (0.34, 0), (0.3, 0.16), (0, 0.24)], 14, wear=0), BRONZE, (0, 0.2, NORTH + 0.36), (90, 0, 0), shade=1.3)


# ---- 쓰러진 두 탑

def mosaic(m):
    """모자이크 세례당이던 탑. 여섯 면이 다 감청빛 바탕에 금빛 별이고, 갈피마다 흰 띠가 돈다."""
    nx, nz = 13, 9
    w, d = LONG / nx, (HEX + 0.02) / nz
    for f in range(6):
        turn = (60 * f, 0, 0)
        m.add(cube(LONG, 0.12, HEX + 0.4, 0), DARK, at=spun(turn, (0, -REACH - 0.42, 0)), tilt=turn, shade=2.0)
        for i in range(nx):
            for j in range(nz):
                x, z = -LONG / 2 + w * (i + 0.5), -HEX / 2 + d * (j + 0.5)
                # 가운데는 별을 놓을 자리라 바탕만 깐다. 띠는 바랜 흰 돌과 짙은 돌이 번갈아 선다.
                edge = i in (0, nx - 1) or j in (0, nz - 1)
                kind, s = ((BONE, (0.5, 0.7)) if (i + j) % 2 else (BASALT, (0.9, 1.2))) if edge else (LAPIS, (0.55, 1.15))
                ring_box(m, turn, (x, -REACH - random.uniform(0, 0.02), z), (w - 0.035, 0.3, d - 0.035), kind, random.uniform(*s))
        # 금빛 여덟 갈래 별 하나와 귀퉁이의 작은 별들. 바탕에 얇게 박혀 발에 걸리지 않는다.
        for x, z, r in [(0, 0, 2.2)] + [(sx * 3.1, sz * 1.75, 0.62) for sx in (-1, 1) for sz in (-1, 1)]:
            for k in range(8):
                a = math.tau * k / 8
                long = r if k % 2 == 0 else r * 0.62
                p = lambda t, d: (x + d * math.cos(t), z + d * math.sin(t))
                for side, s in ((-1, 0.85), (1, 1.25)):
                    points = [(x, z), p(a + side * math.pi / 8, r * 0.36), p(a, long)]
                    m.add(solid([(q[0], y, q[1]) for y in (-REACH - 0.06, -REACH + 0.015) for q in points], [(0, 1, 2), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)]), GOLD, tilt=turn, shade=s * random.uniform(0.9, 1.1))
        ring = [(2.55 * math.cos(math.tau * k / 32), -REACH - 0.02, 2.55 * math.sin(math.tau * k / 32)) for k in range(33)]
        m.add(tube(ring, [0.05] * 33, 4, 1), GOLD, tilt=turn, shade=1.0)
        m.add(tube([(-LONG / 2, 0, 0), (LONG / 2, 0, 0)], [0.16, 0.16], 6, 1), GOLD, at=spun(turn, (0, -REACH - 0.02, HEX / 2 - 0.02)), shade=1.0)
    husk(m)


def lantern(m):
    """유리 등탑의 쇠뼈대. 벽이 없어 폭풍이 비친다. 밟는 것은 쇠살과 그 사이의 두꺼운 유리다."""
    for f in range(6):
        turn = (60 * f, 0, 0)
        for x in (-LONG / 2 + 0.2, -LONG / 6, LONG / 6, LONG / 2 - 0.2):
            ring_box(m, turn, (x, -REACH, 0), (0.4, 0.44, HEX), RUST, 1.7)
            m.add(rivets([(x, -REACH + 0.02, -2.6 + 1.3 * k) for k in range(5)], 0.08, (0, 1, 0)), GOLD, tilt=turn, shade=1.2)
        for z in (-HEX / 2 + 0.16, 0, HEX / 2 - 0.16):
            ring_box(m, turn, (0, -REACH - 0.01, z), (LONG, 0.4, 0.3), IRON, 1.9)
        # 밖으로 뻗은 갈비와 구리 꽃
        m.add(slab((-LONG / 2, -REACH - 1.5), (LONG / 2, -REACH - 1.5), (LONG / 2, -REACH - 0.3), (-LONG / 2, -REACH - 0.3), HEX / 2 - 0.2, HEX / 2 + 0.2), VERDIGRIS, tilt=turn, shade=1.0)
        for x in (-LONG / 3, 0, LONG / 3):
            m.add(lathe([(0, 0), (0.5, 0.0), (0.34, 0.4), (0.5, 0.7), (0, 1.5)], 8, wear=0), VERDIGRIS, at=spun(turn, (x, -REACH - 1.4, HEX / 2)), tilt=(180 + 60 * f, 0, 0), shade=1.3)
    for x in (-LONG / 2 + 0.35, LONG / 2 - 0.35):
        m.add(hoop([(7.2, x - 0.3), (7.7, x - 0.3), (7.7, x + 0.3), (7.2, x + 0.3)], 24), VERDIGRIS, tilt=(0, 0, 90), shade=1.0)


def pane_side(m, turn, x0, x1, z0, z1, y, hues, step=0.8):
    """바닥에 누운 색유리 한 장. 납틀은 어둡게 남는다."""
    n, k = max(1, round((x1 - x0) / step)), max(1, round((z1 - z0) / step))
    m.add(bent([spun(turn, p) for p in ((x0, y - 0.02, z0), (x0, y - 0.02, z1), (x1, y - 0.02, z1), (x1, y - 0.02, z0))], [(0, 1, 2, 3)]), LEAD, shade=0.6)
    for i in range(n):
        for j in range(k):
            a, b = x0 + (x1 - x0) * i / n, x0 + (x1 - x0) * (i + 1) / n
            c, d = z0 + (z1 - z0) * j / k, z0 + (z1 - z0) * (j + 1) / k
            u, v = (a + b) / 2, (c + d) / 2
            for p, q in (((a, c), (a, d)), ((a, d), (b, d)), ((b, d), (b, c)), ((b, c), (a, c))):
                mid = ((p[0] + q[0] + u) / 3, (p[1] + q[1] + v) / 3)
                tri = [(mid[0] + (s - mid[0]) * 0.92, y, mid[1] + (t - mid[1]) * 0.92) for s, t in (p, q, (u, v))]
                m.add(bent([spun(turn, t) for t in tri], [(0, 1, 2)]), hues, shade=random.uniform(0.35, 1.0))


def lantern_glass(m):
    for f in range(6):
        for i in range(3):
            for side in (-1, 1):
                x = LONG / 3 * (i - 1)
                pane_side(m, (60 * f, 0, 0), x - LONG / 6 + 0.2, x + LONG / 6 - 0.2, side * HEX / 4 - HEX / 4 + 0.16, side * HEX / 4 + HEX / 4 - 0.16, -REACH - 0.06, (0x5AA8C8, 0x7CC8D8, 0x4A86B8, 0x9ADCE0, 0x6A78C0))


# ---- 거꾸로 선 성의 구르는 방. 한 면의 셋째 토막: 10 x 26이고 원점은 윗면의 가운데다.

TILE, SPREAD = 10.0, 13.0


def under(m, colors=DARK, shade=1.6):
    m.add(cube(TILE, 0.1, 2 * SPREAD, 0), colors, (0, -0.4, 0), shade=shade)


def plot(m, x0, x1, z0, z1, colors, shade, step, deep=0.0):
    nx, nz = max(1, round((x1 - x0) / step)), max(1, round((z1 - z0) / step))
    for i in range(nx):
        for j in range(nz):
            w, d = (x1 - x0) / nx, (z1 - z0) / nz
            m.add(worn(cube(w - 0.05, 0.36, d - 0.05, 0), 0.02, 2), colors, (x0 + w * (i + 0.5), -0.36 - deep - random.uniform(0, 0.03), z0 + d * (j + 0.5)), shade=random.uniform(*shade))


def meadow(m):
    """정원의 면. 밝은 판석 길 양쪽이 이끼 화단이고 낮은 풀꽃이 자란다."""
    under(m)
    plot(m, -5, 5, -2.4, 2.4, (0x9A9484, 0x8A8678, 0xA8A290), (1.0, 1.35), 1.2)
    for side in (-1, 1):
        for a, b in ((2.4, 3.0), (7.4, 8.0), (12.4, 13.0)):
            plot(m, -5, 5, min(side * a, side * b), max(side * a, side * b), TRIM, (1.0, 1.25), 1.0)
        for a, b in ((3.0, 7.4), (8.0, 12.4)):
            z0, z1 = min(side * a, side * b), max(side * a, side * b)
            plot(m, -5, 5, z0, z1, MOSS, (0.7, 1.2), 1.1, 0.04)
            for k in range(70):
                at = (random.uniform(-4.8, 4.8), -0.05, random.uniform(z0 + 0.2, z1 - 0.2))
                m.add(leaf(random.uniform(0.3, 0.6), 0.26, 0.5, 0.2, 2), MOSS + (0x6E8A4A,), at, (random.uniform(4, 14), random.uniform(0, 360), 0), shade=random.uniform(1.1, 2.0))
            for k in range(12):
                at = (random.uniform(-4.6, 4.6), -0.02, random.uniform(z0 + 0.3, z1 - 0.3))
                hue = random.choice(((0xB8A8F0,), (0xF0E0B0,), (0xE8A0B8,)))
                for j in range(5):
                    m.add(leaf(0.17, 0.12, 0.3, 0.1, 1), hue, at, (12, 72 * j, 0), shade=1.7)


def glasshouse(m):
    """온실의 면. 구리 살이 갈라 놓은 유리 바닥이고, 유리는 따로 낸다."""
    under(m)
    for x in (-4.8, -1.6, 1.6, 4.8):
        m.add(cube(0.4, 0.4, 26, 0.03), VERDIGRIS, (x, -0.4, 0), shade=random.uniform(1.1, 1.4))
        m.add(rivets([(x, 0.0, -12.4 + 1.24 * k) for k in range(21)], 0.07, (0, 1, 0)), COPPER, shade=1.5)
    for k in range(9):
        z = -12.8 + 3.2 * k
        m.add(cube(TILE, 0.42, 0.4, 0.03), COPPER, (0, -0.41, z), shade=random.uniform(1.0, 1.3))
    # 유리가 빠진 칸은 흙에서 고사리가 돋았다.
    for i, j in HOLES:
        x, z = -3.2 + 3.2 * i, -11.2 + 3.2 * j
        m.add(cube(2.8, 0.2, 2.8, 0), (0x4A3E30,), (x, -0.36, z), shade=1.2)
        for k in range(16):
            m.add(leaf(random.uniform(0.6, 1.1), 0.3, 0.4, 0.3, 2), MOSS, (x + random.uniform(-0.6, 0.6), -0.16, z + random.uniform(-0.6, 0.6)), (random.uniform(6, 20), random.uniform(0, 360), 0), shade=random.uniform(1.1, 1.8))


HOLES = ((0, 1), (2, 6), (1, 4))


def glasshouse_glass(m):
    for i in range(3):
        for j in range(8):
            if (i, j) not in HOLES:
                x, z = -3.2 + 3.2 * i, -11.2 + 3.2 * j
                pane_side(m, (0, 0, 0), x - 1.4, x + 1.4, z - 1.4, z + 1.4, -0.04, (0x4E9A80, 0x6AB894, 0x3E8078, 0x8AC8A0, 0x4A90A0), 0.93)


def dial(m):
    """태엽 탑의 면. 짙은 널마루에 놋쇠 시계판이 박혔고, 가장자리로 톱니 띠가 지난다."""
    under(m)
    for j in range(20):
        z = -13 + 1.3 * (j + 0.5)
        x = -5.0
        while x < 4.99:
            e = min(5.0, x + random.uniform(2.4, 4.4))
            e = 5.0 if 5.0 - e < 1 else e
            m.add(cube(e - x - 0.03, 0.3, 1.27, 0), OAK, ((x + e) / 2, -0.32 - random.uniform(0, 0.02), z), shade=random.uniform(0.9, 1.4))
            x = e
    for z0 in (-8.4, 0.0, 8.4):
        r = 3.9 if z0 == 0 else 3.2
        m.add(hoop([(r - 0.3, -0.3), (r, -0.3), (r, 0.0), (r - 0.3, 0.0)], 48), GOLD, (0, 0, z0), shade=1.3)
        m.add(lathe([(0, -0.3), (r - 0.3, -0.3), (r - 0.3, -0.03), (0, -0.03)], 48, wear=0), BRONZE if z0 else BONE, (0, 0, z0), shade=0.75 if z0 else 0.6)
        for k in range(12 if z0 == 0 else 20):
            n = 12 if z0 == 0 else 20
            if z0 == 0:
                m.add(slab((r - 1.2, -0.09), (r - 0.5, -0.14), (r - 0.5, 0.14), (r - 1.2, 0.09), 0, 0.03, 0), DARK, (0, -0.02, z0), (-90, 360 * k / n, 0), shade=2.0)
            else:
                m.add(slab((r - 0.05, -0.3), (r + 0.42, -0.18), (r + 0.42, 0.18), (r - 0.05, 0.3), 0, 0.28, 0), GOLD, (0, -0.29, z0), (-90, 360 * k / n, 0), shade=1.1)
        for k in range(2 if z0 == 0 else 5):
            long = (3.0, 2.1)[k] if z0 == 0 else r - 0.4
            m.add(slab((-0.4, -0.12), (long, -0.05), (long, 0.05), (-0.4, 0.12), 0, 0.05, 0), IRON if z0 == 0 else GOLD, (0, -0.01 + 0.01 * k, z0), (-90, 40 + 72 * k + (90 if z0 == 0 else 0), 0), shade=1.5)
        m.add(lathe([(0, 0), (0.42, 0), (0.36, 0.06), (0, 0.08)], 14, wear=0), GOLD, (0, 0, z0), shade=1.5)


def vein(m):
    """심장의 방의 면. 검은 현무암을 가르고 붉은 핏줄이 뻗는다. 핏줄은 따로 낸다."""
    under(m)
    plot(m, -5, 5, -13, 13, BASALT, (0.9, 1.5), 1.85)
    for z in (-6.5, 6.5):
        m.add(hoop([(2.6, -0.3), (2.85, -0.3), (2.85, 0.01), (2.6, 0.01)], 40), GOLD, (0, 0, z), shade=1.0)


def vein_glow(m):
    red = (0xE8384A, 0xD02840, 0xF05A4A)
    def grow(at, turn, r, depth):
        path = [at]
        for _ in range(4):
            turn += random.uniform(-0.5, 0.5)
            at = (at[0] + 1.05 * math.cos(turn), at[1], at[2] + 1.05 * math.sin(turn))
            if abs(at[0]) > 5 or abs(at[2]) > 12.9:
                return
            path.append(at)
        m.add(tube(path, [r * (1 - 0.13 * k) for k in range(5)], 5, 2), red, shade=random.uniform(0.7, 1.1))
        if depth:
            for lean in (-0.7, 0.6):
                grow(at, turn + lean, r * 0.58, depth - 1)
    for z in (-6.5, 6.5):
        for k in range(5):
            grow((0, -0.02, z), math.tau * k / 5 + 0.3, 0.13, 2)
        m.add(lathe([(0, 0), (0.7, 0.0), (0.5, 0.06), (0, 0.09)], 14, wear=0), red, (0, -0.02, z), shade=1.2)


def haunch(m):
    """면과 면이 만나는 모서리의 돌 갈비. 원점은 모서리고, 바닥(+x)과 벽(+y)을 잇는 활이다."""
    r = 2.3
    path = [(r - r * math.cos(math.radians(a)), r - r * math.sin(math.radians(a))) for a in range(0, 91, 15)]
    outer = [(0.0, r), (0.0, 0.0), (r, 0.0)]
    for p, q in zip(path, path[1:]):
        m.add(slab(p, q, (q[0] - 0.24 * (r - q[0]) / r, q[1] - 0.24 * (r - q[1]) / r), (p[0] - 0.24 * (r - p[0]) / r, p[1] - 0.24 * (r - p[1]) / r), -0.32, 0.32), TRIM, shade=random.uniform(0.95, 1.2))
    m.add(beam(outer[1], (0.62, 0.62), 0.3, -0.2, 0.2), OLD, shade=0.9)
    for p in (outer[0], outer[2]):
        m.add(cube(0.5, 0.3, 0.8, 0.05), OLD, (p[0], p[1] - (0.15 if p[1] else 0.2), 0), shade=1.1)
    m.add(lathe([(0, 0), (0.24, 0), (0.2, 0.12), (0, 0.18)], 10, wear=0), GOLD, (0.68, 0.68, 0.32), (90, 0, 0), shade=1.3)


# ---- 화덕

def coals(m):
    """불구덩이의 숯. 식은 껍질 사이의 틈으로 속불이 비친다. 원점은 윗면의 가운데고 반지름은 6이다."""
    for k in range(520):
        # 두 고리의 살 사이로만 보인다.
        r, a = random.choice((random.uniform(0.6, 1.0), random.uniform(2.4, 3.4), random.uniform(5.1, 6.1), random.uniform(5.1, 6.1))), random.uniform(0, math.tau)
        s = random.uniform(0.2, 0.46)
        hot = random.random()
        color = (0x2A2226, 0x352A2C, 0x221C20) if hot < 0.8 else (0x7A3020, 0x8A3C24)
        m.add(rock(s, s * 0.6, s * random.uniform(0.7, 1.1), 1), color, (r * math.cos(a), -0.22, r * math.sin(a)), (random.uniform(-20, 20), random.uniform(0, 360), 0), shade=random.uniform(0.9, 1.6))


def jar(m):
    """지느러미 앞에서 깨진 기름독. 쏟아진 기름이 지느러미(-z)로 흐르고, 곁의 화로에는 불씨가 담겼다."""
    m.add(lathe([(0.0, 0), (0.34, 0.02), (0.62, 0.5), (0.66, 0.85), (0.42, 1.3), (0.3, 1.45), (0.4, 1.62), (0.32, 1.62), (0.22, 1.45), (0, 1.3)], 18, wear=0.02), COPPER, (0.0, 0.52, 0.3), (-78, 24, 0), shade=1.0)
    m.add(hoop([(0.64, 0.6), (0.7, 0.6), (0.7, 0.74), (0.64, 0.74)], 18), GOLD, (0.0, 0.52, 0.3), (-78, 24, 0), shade=1.2)
    oil = (0x3A2A10, 0x4A3614, 0x5E4618)
    def pool(x, z, rx, rz):
        n = 18
        edge = [(x + rx * math.cos(math.tau * k / n) * random.uniform(0.86, 1.1), 0.02, z + rz * math.sin(math.tau * k / n) * random.uniform(0.86, 1.1)) for k in range(n)]
        m.add(bent([(x, 0.05, z)] + edge, [(0, (k + 1) % n + 1, k + 1) for k in range(n)]), oil, shade=1.2)
    pool(-0.45, -1.5, 0.62, 0.8)
    pool(-0.3, -0.85, 0.4, 0.7)


def flank(m):
    """갱의 탑 겉면. 4 x 6이고 원점은 밑면의 가운데다. 모서리돌과 돌띠, 불 켜진 화살창, 막힌 홍예가 있다."""
    hole = lambda x, y: abs(x) < 0.55 and 1.5 < y < 3.5
    for j in range(10):
        y = 0.6 * j
        for k in range(-3, 4):
            x = 0.95 * k + (0.47 if j % 2 else 0)
            a, b = max(x - 0.47, -1.6), min(x + 0.47, 1.6)
            if b - a > 0.15 and not hole((a + b) / 2, y + 0.3):
                m.add(block(b - a - 0.02, 0.58, random.uniform(0.04, 0.16), 0.015, -0.1), OLD, ((a + b) / 2, y, 0), shade=random.uniform(0.75, 1.15))
        for side in (-1, 1):
            w = 0.62 if j % 2 else 0.4
            m.add(worn(cube(w, 0.58, 0.5, 0.04), 0.02, 2), TRIM, (side * (2.0 - w / 2), y, 0.08), shade=random.uniform(0.9, 1.15))
    m.add(cube(4.1, 0.26, 0.62, 0.05), TRIM, (0, 0, 0.1), shade=1.0)
    m.add(cube(4.16, 0.24, 0.72, 0.05), TRIM, (0, 5.74, 0.1), shade=1.15)
    for k in range(5):
        m.add(cube(0.34, 0.36, 0.5, 0.04), OLD, (-1.6 + 0.8 * k, 5.4, 0.12), shade=1.0)
    for piece in stones(arch(0.55, 1.4, 2.7, 0.9, 5, 3), 0.0, 0.26, 0.24, 0.02):
        m.add(piece, TRIM, shade=random.uniform(0.95, 1.2))
    m.add(cube(1.7, 0.2, 0.42, 0.04), TRIM, (0, 1.24, 0.08), shade=1.15)
    m.add(bent([(-0.6, 1.4, -0.04), (0.6, 1.4, -0.04), (0.6, 3.6, -0.04), (-0.6, 3.6, -0.04)], [(0, 1, 2, 3)]), (0xF0A850, 0xE89848), shade=1.0)
    m.add(bar([(0, 1.4), (0, 3.5)], 0.07, 0.0, 0.1), IRON)
    for y in (1.95, 2.55):
        m.add(bar([(-0.55, y), (0.55, y)], 0.05, 0.0, 0.08), IRON)


BUILD = [
    ("EyeOrgan", organ, WALL), ("EyeCrypt", crypt, WALL), ("EyeHerbs", herbs, WALL), ("EyeWheel", wheel, WALL), ("EyeWheelGlass", wheel_glass, {"glow": True}), ("EyeVault", vault, WALL),
    ("RollMosaic", mosaic, OPEN), ("RollLantern", lantern, {"wall": False, "deep": 0.5}), ("RollPane", lantern_glass, {"glow": True}),
    ("DrumMeadow", meadow, FLAT), ("DrumHouse", glasshouse, FLAT), ("DrumHousePane", glasshouse_glass, {"glow": True}), ("DrumDial", dial, FLAT), ("DrumVein", vein, FLAT), ("DrumVeinGlow", vein_glow, {"glow": True}), ("DrumHaunch", haunch, WALL),
    ("ForgeCoals", coals, FLAT), ("ForgeJar", jar, FLAT), ("ShaftFlank", flank, WALL),
]

if __name__ == "__main__":
    export(BUILD)
