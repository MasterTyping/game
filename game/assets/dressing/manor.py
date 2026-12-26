"""뒤집히는 방. 네 면이 모두 지붕인 저택의 토막과 그 속의 네 칸(예배실, 서재, 부엌, 침실), 앞에 매단 난간길과 눈의 다리를 막는 문이다. 우물을 두른 고리의 난간과 도개교와 종도 여기서 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/manor.py -- \\
    game/assets/dressing/manor.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위, +z가 앞.
- 껍데기 한 면과 십자의 원점은 굴대다. 안벽까지 15m고 z는 -5에서 2까지다(sim/src/heart/tumble.rs의 HALF, slam.rs의 DEEP과 같아야 한다). 껍데기는 밑면 하나라 게임이 네 번 돌려 놓는다.
- 네 칸의 뒷벽은 원점이 그 칸 바닥의 가운데고 x로 -7.4에서 7.4, 높이는 14.75다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import cloth, rivets, solid, worn
from stump import BRONZE, OAK, OLD, OPEN, RUST

HALF, WALL, EAVE, WIDE = 15.0, 16.5, 20.4, 10.8
NORTH, SOUTH = -4.0, 2.0
W, H = 7.4, 14.75
PLASTER = (0x8C8478, 0x7E766C, 0x968C7E)
SOOT = (0x6A4A40, 0x5C4038, 0x74544A, 0x4C3834)
BLUE = (0x3E5A6A, 0x466676, 0x365060)
LEATHER = (0x7A3230, 0x2F5248, 0x8A6A34, 0x3A4468, 0x5C3A54, 0x6A4A2C)
COPPER = (0xB0683A, 0xA05A32)
LINEN = (0xC8BEB0, 0xB8AEA2)
WINE = (0x6A2438, 0x742C40)


def slab(a, b, c, d, z0, z1, bevel=0.03):
    """xy 면의 네모 (차례대로)를 z0에서 z1까지 밀어낸다."""
    points = [(*p, z) for z in (z0, z1) for p in (a, b, c, d)]
    return solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)], bevel, 1)


def beam(p, q, wide, z0, z1):
    p, q = Vector(p), Vector(q)
    way = (q - p).normalized() * wide / 2
    side = Vector((-way.y, way.x))
    return slab(p - side, q - side, q + side, p + side, z0, z1)


def shell(m):
    """밑면 하나: 두꺼운 돌벽의 단면과 그 바깥에 얹힌 박공 지붕. 뒤집히면 이것이 꼭대기의 지붕이 된다."""
    # 돌벽의 단면. 귀퉁이는 이웃한 면과 바람개비처럼 물린다.
    x = -WALL
    while x < HALF - 0.05:
        e = min(HALF, x + random.uniform(1.0, 1.9))
        e = HALF if HALF - e < 0.7 else e
        for y0, y1 in ((-WALL, -HALF - 0.78), (-HALF - 0.74, -HALF - 0.02)):
            m.add(slab((x + 0.02, y0), (e - 0.02, y0), (e - 0.02, y1), (x + 0.02, y1), 0.9, SOUTH - random.uniform(0.02, 0.10)), OLD, shade=random.uniform(0.84, 1.1))
        x = e
    m.add(slab((-WALL, -WALL + 0.05), (HALF, -WALL + 0.05), (HALF, -HALF - 0.05), (-WALL, -HALF - 0.05), -5.0, 1.0, 0), OLD, shade=0.8)
    # 안벽의 모서리를 두른 흰 테. 칸의 바닥이 어디서 끝나는지 보인다.
    m.add(cube(2 * HALF, 0.22, 0.34, 0.03), TRIM, (0, -HALF - 0.24, SOUTH - 0.1), shade=1.2)
    # 처마의 돌띠와 까치발
    m.add(cube(2 * WIDE + 0.5, 0.4, 0.5, 0.05), TRIM, (0, -WALL - 0.38, SOUTH - 0.42), shade=1.12)
    # 박공. 회벽에 오크 뼈대를 대고, 불 켜진 작은 창 셋을 냈다.
    top, wide = -EAVE + 0.35, 7.6
    m.add(slab((-WIDE + 0.3, -WALL), (WIDE - 0.3, -WALL), (wide, top), (-wide, top), -4.9, SOUTH - 0.55, 0), PLASTER, shade=0.72)
    z = (SOUTH - 0.75, SOUTH - 0.3)
    posts = [-7.2, -5.4, -1.8, 1.8, 5.4, 7.2]
    for p, q, w in [((-WIDE + 0.6, -WALL - 0.55), (WIDE - 0.6, -WALL - 0.55), 0.42), ((-wide, top + 0.25), (wide, top + 0.25), 0.4)] + [((x, -WALL - 0.4), (x, top + 0.3), 0.38) for x in posts]:
        m.add(beam(p, q, w, *z), OAK, shade=random.uniform(0.9, 1.15))
    for side in (-1, 1):
        m.add(beam((side * 5.2, -WALL - 0.6), (side * 2.0, top + 0.4), 0.3, z[0], z[1] - 0.06), OAK)
        m.add(beam((side * 2.0, -WALL - 0.6), (side * 5.2, top + 0.4), 0.3, z[0], z[1] - 0.1), OAK)
        m.add(beam((side * 9.7, -WALL - 0.6), (side * 7.3, top + 0.7), 0.3, z[0], z[1] - 0.06), OAK)
    # 지붕널. 비탈과 등을 비늘처럼 덮고, 군데군데 떨어져 나갔다.
    edge = [(-WIDE, -WALL - 0.05), (-wide - 0.35, top), (wide + 0.35, top), (WIDE, -WALL - 0.05)]
    for a, b in zip(edge, edge[1:]):
        a, b = Vector(a), Vector(b)
        n = round((b - a).length / 0.62)
        way, out = (b - a) / n, Vector(((b - a).y, -(b - a).x)).normalized()
        for k in range(n):
            for j in range(9):
                if random.random() < 0.05:
                    continue
                p, lift = a + way * k, 0.10 + 0.09 * ((k + j) % 2) + random.uniform(0, 0.05)
                z0 = -5.0 + 0.78 * j
                m.add(slab(p + way * 0.03, p + way * 0.99, p + way * 0.99 + out * lift, p + way * 0.03 + out * (lift + 0.06), z0, z0 + random.uniform(0.74, 0.84), 0), SLATE, shade=random.uniform(0.75, 1.15))
    # 굴뚝 하나와, 귀퉁이를 문 쇠
    for k in range(3):
        m.add(slab((3.0, top - 0.12 * k + 0.1), (4.4, top - 0.12 * k + 0.1), (4.5, top - 0.6), (2.9, top - 0.6), -3.0 + 0.8 * k, -2.3 + 0.8 * k), SOOT)
    m.add(slab((-WALL - 0.10, -WALL - 0.10), (-HALF - 0.3, -WALL - 0.10), (-HALF - 0.3, -WALL + 0.16), (-WALL - 0.10, -WALL + 0.16), -5.0, SOUTH + 0.04), RUST, shade=1.3)
    m.add(slab((-WALL - 0.10, -WALL), (-WALL + 0.16, -WALL), (-WALL + 0.16, -HALF - 0.3), (-WALL - 0.10, -HALF - 0.3), -5.0, SOUTH + 0.04), RUST, shade=1.3)
    m.add(rivets([(-WALL + 0.35 * k, -WALL + 0.03, SOUTH + 0.04) for k in range(4)], 0.07), BRONZE, shade=1.2)


def cross(m):
    """네 칸을 나누는 십자의 앞마구리와 굴대. 오크 들보에 쇠띠를 감았고, 가운데에 큰 청동 바퀴통이 있다."""
    for turn in range(4):
        tilt = (0, 0, 90 * turn)
        m.add(slab((1.6, -0.21), (HALF, -0.21), (HALF, 0.21), (1.6, 0.21), SOUTH - 0.42, SOUTH + 0.02, 0.04), OAK, tilt=tilt, shade=random.uniform(1.0, 1.15))
        for x in (3.4, 6.6, 9.4, 12.2, 14.6):
            m.add(slab((x - 0.16, -0.25), (x + 0.16, -0.25), (x + 0.16, 0.25), (x - 0.16, 0.25), SOUTH - 0.44, SOUTH + 0.05, 0.02), RUST, tilt=tilt, shade=1.35)
        # 고리를 문 청동 까치발. 이 자리에 덩굴을 맨다.
        m.add(slab((7.25, -0.32), (8.75, -0.32), (8.75, 0.32), (7.25, 0.32), SOUTH - 0.3, SOUTH + 0.10, 0.05), BRONZE, tilt=tilt, shade=1.2)
    m.add(lathe([(0, -0.5), (1.75, -0.5), (1.75, 0.0), (1.55, 0.14), (1.2, 0.16), (1.1, 0.34), (0.62, 0.42), (0.5, 0.62), (0, 0.66)], 28, wear=0), BRONZE, (0, 0, SOUTH), (90, 0, 0), shade=0.95)
    m.add(rivets([(1.46 * math.cos(math.tau * k / 12), 1.46 * math.sin(math.tau * k / 12), SOUTH + 0.14) for k in range(12)], 0.1), RUST, shade=1.4)
    for k in range(8):
        a = 45 * k + 22.5
        m.add(slab((0.55, -0.09), (1.15, -0.16), (1.15, 0.16), (0.55, 0.09), SOUTH + 0.3, SOUTH + 0.44, 0.02), BRONZE, tilt=(0, 0, a), shade=1.35)


# ---- 네 칸의 뒷벽

def courses(m, colors, tall, long, shade=(0.82, 1.1), low=0.0, high=H, hole=None):
    y, j = low, 0
    while y < high - 0.05:
        t = min(tall, high - y)
        x = -W - (long / 2 if j % 2 else 0)
        while x < W:
            a, b = max(x, -W), min(x + long, W)
            if b - a > 0.15 and not (hole and hole((a + b) / 2, y + t / 2)):
                m.add(block(b - a - 0.02, t - 0.02, random.uniform(0.0, 0.06), 0.0, -0.4), colors, ((a + b) / 2, y, NORTH - 0.15), shade=random.uniform(*shade))
            x += long
        y += t
        j += 1
    m.add(bent([(-W, 0, NORTH - 0.6), (W, 0, NORTH - 0.6), (W, H, NORTH - 0.6), (-W, H, NORTH - 0.6)], [(0, 1, 2, 3)]), DARK, shade=2.0)
    m.add(bent([(-W, 0, NORTH - 1.0), (-W, H, NORTH - 1.0), (W, H, NORTH - 1.0), (W, 0, NORTH - 1.0)], [(0, 1, 2, 3)]), DARK, shade=1.6)


def chapel(m):
    """예배실: 다듬은 돌벽에 뾰족한 아치 셋. 가운데 아치에 색유리가 설 자리를 비우고, 밑에 제단이 있다."""
    inside = lambda x, y: abs(x) < 1.7 and 3.4 < y < 10.2 - 0.9 * abs(x)
    courses(m, OLD, 0.74, 1.5, hole=inside)
    for c, a, spring in ((0, 1.9, 7.6), (-4.9, 1.6, 6.6), (4.9, 1.6, 6.6)):
        for piece in stones([(x + c, y) for x, y in arch(a, 0.0, spring, a * 1.9, 7, 6)], 0.0, 0.42, 0.3, 0.03):
            m.add(piece, TRIM, (0, 0, NORTH - 0.15), shade=random.uniform(0.98, 1.16))
    for x in (-2.75, 2.75, -7.0, 7.0):
        m.add(drum([(0.42, 0), (0.42, 0.5), (0.26, 0.75), (0.24, 7.2), (0.36, 7.4), (0.24, 7.6), (0.46, 8.1), (0.46, 8.35), (0, 8.4)], 8, 0.9), TRIM, (x, 0, NORTH - 0.1), shade=1.08)
        for lean in (-1, 1):
            m.add(bar([(x, 8.3), (x + lean * 0.6, 10.8), (x + lean * 1.9, 13.0), (x + lean * 3.4, H - 0.1)] if abs(x + lean * 3.4) < W else [(x, 8.3), (x, H - 0.1)], 0.3, 0.0, 0.34), TRIM, (0, 0, NORTH - 0.12), shade=1.1)
    # 제단과 덮은 천
    m.add(cube(3.2, 1.35, 0.85, 0.05), TRIM, (0, 0, NORTH + 0.42))
    m.add(cube(3.7, 0.2, 1.05, 0.04), OLD, (0, 1.35, NORTH + 0.42), shade=1.2)
    m.add(cube(1.1, 1.3, 0.05, 0.01), WINE, (0, 0.24, NORTH + 0.88), shade=1.6)
    m.add(cube(1.1, 0.03, 1.0, 0.01), WINE, (0, 1.55, NORTH + 0.44), shade=1.6)
    # 금빛이 바랜 십자가 아니라 해를 새긴 성반
    m.add(lathe([(0, 0), (0.5, 0), (0.44, 0.06), (0.2, 0.09), (0, 0.1)], 18, wear=0), BRONZE, (0, 2.35, NORTH + 0.2), (90, 0, 0), shade=1.3)
    for k in range(10):
        m.add(slab((0.5, -0.05), (0.82, 0), (0.82, 0.02), (0.5, 0.05), 0, 0.05, 0), BRONZE, (0, 2.35, NORTH + 0.2), (0, 0, 36 * k), shade=1.35)


def library(m):
    """서재: 바닥에서 천장까지 책장이 네 층. 가로대에 사다리가 걸려 있다."""
    courses(m, OAK, 1.5, 1.85, (0.6, 0.75))
    m.add(cube(2 * W, 0.5, 0.75, 0.04), OAK, (0, 0, NORTH + 0.2), shade=1.1)
    for y in (0.5, 3.6, 6.7, 9.8, 12.9):
        m.add(cube(2 * W, 0.24 if y < 12 else 0.6, 0.85, 0.04), OAK, (0, y, NORTH + 0.22), shade=1.25)
    posts = [-W + 0.15, -4.4, -1.45, 1.45, 4.4, W - 0.15]
    for x in posts:
        m.add(cube(0.3, 12.6, 0.8, 0.03), OAK, (x, 0.5, NORTH + 0.2), shade=1.12)
        m.add(cube(0.42, 0.4, 0.95, 0.04), BRONZE, (x, 12.7, NORTH + 0.24), shade=0.9)
    for y in (0.74, 3.84, 6.94, 10.04):
        for shelf, tall in ((0.0, 1.35), (1.5, 1.2)):
            if shelf:
                m.add(cube(2 * W - 0.4, 0.1, 0.62, 0.01), OAK, (0, y + shelf - 0.12, NORTH + 0.12), shade=1.1)
            for a, b in zip(posts, posts[1:]):
                x = a + 0.2
                while x < b - 0.35:
                    if random.random() < 0.12:
                        x += random.uniform(0.3, 0.7)
                        continue
                    w = random.uniform(0.12, 0.28)
                    h = tall * random.uniform(0.62, 0.95)
                    lean = random.choice((0, 0, 0, 0, -9))
                    m.add(cube(w - 0.015, h, 0.42, 0.012), LEATHER, (x + w / 2, y + shelf, NORTH + 0.16 + random.uniform(-0.05, 0.05)), (0, 0, lean), shade=random.uniform(1.0, 1.7))
                    x += w
    # 굴러다니는 사다리
    for x in (2.0, 2.95):
        m.add(tube([(x, 0.05, NORTH + 1.05), (x, 9.9, NORTH + 0.7)], [0.07, 0.07], 6, 1), OAK, shade=1.5)
    for k in range(17):
        m.add(tube([(2.0, 0.6 + 0.55 * k, NORTH + 1.03 - 0.0196 * k), (2.95, 0.6 + 0.55 * k, NORTH + 1.03 - 0.0196 * k)], [0.045, 0.045], 5, 1), OAK, shade=1.5)
    m.add(tube([(-W, 9.95, NORTH + 0.74), (W, 9.95, NORTH + 0.74)], [0.05, 0.05], 6, 1), BRONZE, shade=1.3)


def kitchen(m):
    """부엌: 그을린 벽돌벽에 사람 키보다 큰 아궁이. 구리 냄비와 말린 단이 들보에 걸렸다."""
    mouth = lambda x, y: abs(x) < 2.6 and y < 4.2 - 0.12 * x * x
    courses(m, SOOT, 0.42, 1.05, (0.8, 1.15), hole=mouth)
    for side in (-1, 1):
        for k in range(6):
            m.add(worn(cube(1.0 - 0.1 * (k % 2), 0.62, 1.0, 0.05), 0.02, 2), OLD, (side * 3.1, 0.62 * k, NORTH + 0.25), shade=random.uniform(0.85, 1.05))
    for piece in stones(arch(2.6, 3.7, 3.72, 3.4, 6, 1), 0.0, 0.7, 0.95, 0.04):
        m.add(piece, OLD, (0, 0, NORTH - 0.2), shade=random.uniform(0.9, 1.1))
    m.add(cube(8.2, 0.42, 1.25, 0.05), OAK, (0, 6.7, NORTH + 0.25), shade=1.05)
    # 위로 좁아지는 굴뚝 갓
    m.add(solid([(-3.7, 7.1, NORTH - 0.2), (3.7, 7.1, NORTH - 0.2), (3.7, 7.1, NORTH + 0.7), (-3.7, 7.1, NORTH + 0.7), (-1.6, H, NORTH - 0.2), (1.6, H, NORTH - 0.2), (1.6, H, NORTH + 0.3), (-1.6, H, NORTH + 0.3)],
                [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)], 0.05, 1), PLASTER, shade=0.72)
    # 가마솥과 그것을 건 쇠고리
    m.add(lathe([(0, 0.0), (0.5, 0.06), (0.85, 0.4), (0.92, 0.8), (0.78, 1.1), (0.88, 1.22), (0.8, 1.24), (0.7, 1.1), (0, 1.0)], 18, wear=0.01), RUST, (0, 1.1, NORTH + 0.35), shade=1.2)
    m.add(tube([(-0.8, 2.25, NORTH + 0.35), (0, 3.1, NORTH + 0.35), (0.8, 2.25, NORTH + 0.35)], [0.05, 0.05, 0.05], 6, 3), RUST, shade=1.4)
    m.add(tube([(0, 3.05, NORTH + 0.35), (0, 4.3, NORTH + 0.35)], [0.05, 0.05], 6, 1), RUST, shade=1.4)
    # 걸어 둔 구리 냄비와 단
    for side in (-1, 1):
        m.add(tube([(side * 4.0, 5.6, NORTH + 0.35), (side * W, 5.6, NORTH + 0.35)], [0.05, 0.05], 6, 1), RUST, shade=1.5)
        for k in range(4):
            x, r = side * (4.4 + 0.85 * k), random.uniform(0.28, 0.42)
            m.add(tube([(x, 5.6, NORTH + 0.35), (x, 4.75, NORTH + 0.32)], [0.03, 0.03], 5, 1), RUST, shade=1.4)
            m.add(lathe([(0, 0), (r, 0.0), (r * 1.05, 0.22), (r * 0.94, 0.22), (r * 0.9, 0.04), (0, 0.04)], 14, wear=0.004), COPPER, (x, 4.75 - r, NORTH + 0.14), (90, 0, 0), shade=random.uniform(1.0, 1.4))
        # 선반과 단지
        for y in (8.6, 11.0):
            m.add(cube(3.0, 0.14, 0.62, 0.02), OAK, (side * 5.6, y, NORTH + 0.2), shade=1.2)
            for k in range(5):
                r = random.uniform(0.16, 0.26)
                m.add(lathe([(0, 0), (r * 0.7, 0), (r, r * 1.2), (r * 0.6, r * 2.4), (r * 0.7, r * 2.7), (0, r * 2.7)], 9, wear=0.004), random.choice((PLASTER, COPPER, BLUE)), (side * 5.6 + 0.56 * (k - 2), y + 0.14, NORTH + 0.2), shade=1.2)


def chamber(m):
    """침실: 닳은 비단 벽지에 오크 뼈대, 벽에 못 박힌 큰 침대와 휘장."""
    for k in range(20):
        w = 2 * W / 20
        m.add(cube(w - 0.01, H, 0.08, 0), BLUE, (-W + w * (k + 0.5), 0, NORTH - 0.2), shade=(1.35, 1.0)[k % 2] * random.uniform(0.92, 1.05))
    m.add(bent([(-W, 0, NORTH - 1.0), (-W, H, NORTH - 1.0), (W, H, NORTH - 1.0), (W, 0, NORTH - 1.0)], [(0, 1, 2, 3)]), DARK, shade=1.6)
    for y, t in ((0, 1.5), (9.2, 0.4), (H - 0.5, 0.5)):
        m.add(cube(2 * W, t, 0.3, 0.04), OAK, (0, y, NORTH - 0.05), shade=1.1)
    for k in range(9):
        m.add(cube(1.3, 1.0, 0.1, 0.03), OAK, (-W + 0.82 + 1.64 * k, 0.24, NORTH + 0.12), shade=random.uniform(0.85, 1.0))
    for x in (-W + 0.2, W - 0.2):
        m.add(cube(0.4, H, 0.36, 0.04), OAK, (x, 0, NORTH - 0.03), shade=1.1)
    # 침대: 머리판, 기둥, 이불, 닫집
    for x in (-2.5, 2.5):
        m.add(lathe([(0.2, 0), (0.2, 0.9), (0.13, 1.1), (0.17, 2.4), (0.11, 2.6), (0.13, 5.4), (0.22, 5.6), (0.2, 5.9), (0, 6.0)], 10, wear=0), OAK, (x, 0, NORTH + 0.95), shade=1.3)
    m.add(cube(5.0, 3.6, 0.2, 0.05), OAK, (0, 0, NORTH + 0.05), shade=1.2)
    m.add(cube(4.7, 0.75, 1.0, 0.12), OAK, (0, 0.25, NORTH + 0.5))
    m.add(cube(4.8, 0.42, 1.1, 0.16), WINE, (0, 0.95, NORTH + 0.52), shade=1.5)
    for x in (-1.2, 1.2):
        m.add(cube(1.7, 0.55, 0.45, 0.18), LINEN, (x, 1.35, NORTH + 0.3), (18, 0, 0))
    m.add(cube(5.7, 0.4, 1.4, 0.06), OAK, (0, 5.9, NORTH + 0.45), shade=1.2)
    m.add(cube(5.5, 0.7, 0.06, 0.01), WINE, (0, 5.3, NORTH + 1.12), shade=1.5)
    for side in (-1, 1):
        m.add(cloth(1.3, 5.0, 4, 0.12, (16, 8), 0.05), WINE, (side * 2.25, 5.9, NORTH + 1.0), shade=1.5)
        # 액자
        m.add(cube(1.7, 2.3, 0.16, 0.05), BRONZE, (side * 5.1, 4.6, NORTH - 0.05), (0, 0, side * 5), shade=1.1)
        m.add(cube(1.3, 1.9, 0.2, 0.02), SOOT, (side * 5.1, 4.8, NORTH - 0.05), (0, 0, side * 5), shade=0.8)
        m.add(cube(1.4, 2.0, 0.8, 0.05), OAK, (side * 5.4, 0, NORTH + 0.35), shade=1.25)
        for y in (0.35, 1.15):
            m.add(cube(1.15, 0.62, 0.06, 0.02), OAK, (side * 5.4, y, NORTH + 0.77), shade=1.6)
            m.add(lathe([(0, 0), (0.07, 0), (0.05, 0.05), (0, 0.06)], 8, wear=0), BRONZE, (side * 5.4, y + 0.3, NORTH + 0.8), (90, 0, 0), shade=1.4)
    # 위쪽의 문틀: 다른 방향이면 그리로 드나들던 문이다.
    m.add(cube(2.6, 4.0, 0.12, 0.03), OAK, (0, 9.8, NORTH - 0.02), shade=0.7)
    for piece in stones([(x, y) for x, y in arch(1.3, 9.6, 12.2, 1.9, 5, 3)], 0.0, 0.36, 0.3, 0.02):
        m.add(piece, OAK, (0, 0, NORTH - 0.1), shade=1.25)


# ---- 매단 난간길과 막은 문

def gallery(m):
    """쇠틀에 오크 널을 얹은 난간길 한 칸. 원점은 윗면의 가운데고 x로 4, z로 4.2다."""
    for z in (-2.0, 2.0):
        m.add(cube(4.0, 0.42, 0.16, 0.02), RUST, (0, -0.5, z), shade=1.35)
        m.add(cube(4.0, 0.10, 0.26, 0.02), BRONZE, (0, -0.10, z), shade=1.15)
        m.add(rivets([(-1.8 + 0.6 * k, -0.3, z + math.copysign(0.08, z)) for k in range(7)], 0.055, (0, 0, math.copysign(1, z))), BRONZE, shade=1.2)
    for x in (-1.9, 0.0, 1.9):
        m.add(cube(0.14, 0.3, 4.0, 0.02), RUST, (x, -0.5, 0), shade=1.2)
    x = -2.0
    while x < 1.99:
        e = min(2.0, x + random.uniform(0.36, 0.5))
        e = 2.0 if 2.0 - e < 0.2 else e
        m.add(worn(cube(e - x - 0.025, 0.12, 3.9 + random.uniform(-0.1, 0.05), 0.02), 0.008, 3), OAK, ((x + e) / 2, -0.135 + random.uniform(-0.01, 0.0), 0), shade=random.uniform(1.25, 1.65))
        x = e
    for side in (-1, 1):
        m.add(tube([(side * 1.9, -0.5, 1.9), (side * 1.2, -1.0, 1.95), (0, -1.15, 1.95)], [0.05, 0.04, 0.04], 5, 4), RUST, shade=1.4)


def leafdoor(m):
    """다리의 틈을 막은 문 한 짝. 2.76 x 3.16 x 4.4고 원점은 가운데다. 쇠띠를 두른 두꺼운 오크에 청동 해가 박혔다."""
    x0, y0, z1 = 1.38, 1.58, 2.2
    m.add(cube(2 * x0 - 0.06, 2 * y0 - 0.04, 2 * z1 - 0.1, 0.03), OAK, (0, -y0 + 0.02, 0), shade=0.8)
    for k in range(6):
        m.add(cube(2 * x0 / 6 - 0.03, 2 * y0 - 0.02, 0.1, 0.02), OAK, (-x0 + 2 * x0 * (k + 0.5) / 6, -y0 + 0.01, z1 - 0.05), shade=random.uniform(1.0, 1.3))
    for k in range(9):
        m.add(cube(2 * x0 - 0.02, 0.08, 4.4 / 9 - 0.03, 0.015), OAK, (0, y0 - 0.08, -z1 + 4.4 * (k + 0.5) / 9), shade=random.uniform(1.0, 1.25))
    for y in (-1.05, 0.75):
        m.add(cube(2 * x0, 0.3, 0.12, 0.03), RUST, (0, y, z1), shade=1.4)
        m.add(rivets([(-1.15 + 0.46 * k, y + 0.15, z1 + 0.06) for k in range(6)], 0.07), BRONZE, shade=1.2)
    for z in (-1.4, 1.4):
        m.add(cube(2 * x0, 0.03, 0.3, 0.01), RUST, (0, y0 - 0.015, z), shade=1.4)
    m.add(lathe([(0, 0), (0.55, 0), (0.5, 0.09), (0.3, 0.1), (0.24, 0.18), (0, 0.2)], 18, wear=0), BRONZE, (0, 0.0, z1), (90, 0, 0), shade=1.2)


# ---- 우물을 두른 고리

def rail(m):
    """우물가의 돌난간 한 칸. 원점은 밑면의 가운데고 길이 4.8, 높이 1.1이다. 앞뒤가 같다."""
    m.add(cube(4.8, 0.2, 0.46, 0.03), OLD, (0, 0, 0))
    m.add(worn(cube(4.8, 0.18, 0.5, 0.04), 0.015, 2), TRIM, (0, 0.92, 0), shade=1.1)
    for k in range(9):
        x = -2.13 + 0.533 * k
        if random.random() < 0.08:
            continue
        m.add(lathe([(0.13, 0.2), (0.13, 0.27), (0.07, 0.33), (0.115, 0.52), (0.06, 0.74), (0.12, 0.84), (0.12, 0.93)], 7, wear=0), TRIM, (x, 0, 0), shade=random.uniform(0.9, 1.1))
    m.add(worn(cube(0.44, 1.28, 0.6, 0.05), 0.02, 2), TRIM, (-2.4, 0, 0), shade=1.05)
    m.add(cube(0.54, 0.14, 0.7, 0.04), OLD, (-2.4, 1.28, 0), shade=1.15)


def leaf_bridge(m):
    """도개교. 원점은 윗면의 가운데고 x로 7.4, z로 10.4다. +x가 들리는 끝이다."""
    for k in range(17):
        w = 7.4 / 17
        m.add(worn(cube(w - 0.03, 0.2, 10.3 + random.uniform(-0.12, 0.05), 0.02), 0.01, 2), OAK, (-3.7 + w * (k + 0.5), -0.2 - random.uniform(0, 0.012), 0), shade=random.uniform(1.15, 1.6))
    for z in (-4.95, -1.7, 1.7, 4.95):
        m.add(cube(7.4, 0.3, 0.42, 0.04), OAK, (0, -0.5, z), shade=0.9)
        m.add(cube(7.3, 0.03, 0.16, 0.01), RUST, (0, -0.02, z), shade=1.4)
        m.add(rivets([(-3.4 + 0.85 * k, 0.01, z) for k in range(9)], 0.06, (0, 1, 0)), BRONZE, shade=1.2)
    for x in (-3.6, 3.6):
        m.add(cube(0.22, 0.24, 10.4, 0.03), RUST, (x, -0.24, 0), shade=1.4)
    # 밑면에 새긴 청동 해. 세워져 있을 때 길 쪽을 본다.
    m.add(lathe([(0, 0), (1.7, 0), (1.55, 0.1), (1.2, 0.12), (1.1, 0.22), (0, 0.26)], 26, wear=0), BRONZE, (0.4, -0.5, 0), (180, 0, 0), shade=1.15)
    for k in range(12):
        m.add(slab((1.7, -0.14), (2.5, 0), (2.5, 0.02), (1.7, 0.14), 0, 0.1, 0), BRONZE, (0.4, -0.5, 0), (90, 30 * k, 0), shade=1.25)
    for z in (-4.95, 4.95):
        m.add(lathe([(0.2, 0), (0.34, 0.04), (0.34, 0.12), (0.2, 0.16)], 12, wear=0), RUST, (3.3, 0, z), shade=1.5)


def bell(m):
    """우물 위에 매달린 금 간 큰 종. 원점은 매단 고리고 밑으로 8.4m, 지름 7이다."""
    side = [(3.5, -8.4), (3.55, -8.1), (3.2, -7.4), (2.65, -6.0), (2.35, -4.4), (2.2, -3.0), (1.95, -2.2), (1.3, -1.6), (0.5, -1.4), (0, -1.38)]
    m.add(lathe(side, 40, wear=0.02), BRONZE, shade=0.62)
    m.add(lathe([(3.36, -8.38), (3.0, -7.4), (2.4, -5.6), (2.0, -3.0), (0, -1.8)][::-1], 32, wear=0), DARK, shade=2.2)
    for y, r in ((-7.7, 3.36), (-7.3, 3.2), (-5.4, 2.53), (-5.0, 2.46), (-2.7, 2.17)):
        m.add(lathe([(r, y - 0.07), (r + 0.09, y - 0.03), (r + 0.09, y + 0.03), (r - 0.03, y + 0.07)], 40, wear=0), BRONZE, shade=0.95)
    for k in range(12):
        a = math.tau * k / 12
        r = 2.86
        m.add(slab((-0.32, -0.5), (0.32, -0.5), (0.0, 0.62), (-0.02, 0.62), 0, 0.1, 0.02), BRONZE, (r * math.sin(a), -6.4, r * math.cos(a)), (-19, math.degrees(a), 0), shade=1.0)
    # 금. 검은 틈이 테에서 어깨까지 갈지자로 오른다.
    crack = [(-8.4, 0.0), (-7.6, 0.16), (-7.0, -0.05), (-6.1, 0.2), (-5.5, 0.05), (-4.6, 0.22)]
    at = lambda y: next(r1 + (r0 - r1) * (y - y1) / (y0 - y1) for (r0, y0), (r1, y1) in zip(side[1:], side[2:]) if y1 >= y >= y0) if y > -8.1 else 3.5
    for (y0, a0), (y1, a1) in zip(crack, crack[1:]):
        w = 0.1 * (1 + (y0 + 4.6) / -3.8)
        spot = lambda y, a, w: Vector(((at(y) + 0.03) * math.sin(a + 0.35 + w), y, (at(y) + 0.03) * math.cos(a + 0.35 + w)))
        m.add(bent([spot(y0, a0, -w / 2), spot(y0, a0, w / 2), spot(y1, a1, w / 3), spot(y1, a1, -w / 3)], [(0, 1, 2, 3)]), DARK)
    for k in range(4):
        a = math.tau * (k + 0.5) / 4
        m.add(tube([(0.9 * math.cos(a), -1.6, 0.9 * math.sin(a)), (0.8 * math.cos(a), -0.8, 0.8 * math.sin(a)), (0, -0.1, 0)], [0.16, 0.15, 0.13], 7, 4), BRONZE, shade=0.8)
    m.add(tube([(0, -1.8, 0), (0, -8.2, 0)], [0.12, 0.16], 7, 1), RUST, shade=1.3)
    m.add(lathe([(0, -9.5), (0.5, -9.3), (0.62, -8.8), (0.4, -8.3), (0, -8.1)], 14, wear=0.01), RUST, shade=1.3)


BUILD = [
    ("ManorShell", shell, OPEN), ("ManorCross", cross, {"wall": False, "deep": 0.5}),
    ("ManorChapel", chapel, OPEN), ("ManorLibrary", library, OPEN), ("ManorKitchen", kitchen, OPEN), ("ManorChamber", chamber, OPEN),
    ("ManorWalk", gallery, {"wall": False, "deep": 0.5}), ("BreachDoor", leafdoor, {"wall": False, "deep": 0.4}),
    ("WellRail", rail, {"wall": False, "deep": 0.4}), ("WellLeaf", leaf_bridge, {"wall": False, "deep": 0.4}), ("WellBell", bell, OPEN),
]

if __name__ == "__main__":
    export(BUILD)
