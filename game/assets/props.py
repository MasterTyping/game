"""층마다 함께 쓰는 가구를 만든다. 문틀과 문짝, 안내판, 값패, 가판대, 휘장, 동전, 열쇠, 저장 등불과 깃발, 이정표, 바람구멍, 상점의 물건.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/props.py -- \\
    game/assets/props.glb [미리보기.png] [만들 모형 이름 ...]

모양과 물감은 dressing/kit.py의 것이고, 시작 화면의 성처럼 황토빛 돌, 검은 쇠, 묵은 놋쇠, 기름 먹인 참나무로 짓는다.
모두 텍스처 한 장을 나눠 쓴다. Runes, Gem, Star는 게임이 문의 색을 입히는 흰 모양이다.
좌표는 게임과 같다. y가 위이고 앞면이 +z를 본다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent / "dressing"))
from kit import *

STONE = paint("stone", 0x5C3420, 0xB27843, 0xE8B676)
PALE_STONE = paint("stone", 0x68402A, 0xC48E56, 0xF2CB90)
SOOT = paint("stone", 0x24161A, 0x583A2A, 0x8E6440)
SLATE = paint("stone", 0x1C3440, 0x42707C, 0x93BEC2)
IRON = paint("metal", 0x0E0F14, 0x2B2F36, 0x767D86)
BRASS = paint("metal", 0x4E2C10, 0xB07E30, 0xF4D68C)
GOLD = paint("metal", 0x8E5412, 0xE2A630, 0xFFF0AC)
OAK = paint("wood", 0x24140F, 0x64412A, 0xB08254)
WEATHERED = paint("wood", 0x5A3E2C, 0xBE9662, 0xF0D8AA)
PARCHMENT = paint("paper", 0xB08C56, 0xEBD6A6, 0xFFF4D6)
VELVET = paint("cloth", 0x2C0714, 0x8E1C2C, 0xD4545C)
LINEN = paint("cloth", 0xA89C90, 0xE0D8CC, 0xFFFFFF)
WICKER = paint("rope", 0x4A2A14, 0xA87038, 0xE6BC7C)
LEATHER = paint("cloth", 0x3A0E10, 0x9A2E2A, 0xDE7058)
CRUST = paint("ceramic", 0x6E3C1C, 0xC08648, 0xF0CC90)
CREAM = paint("ceramic", 0xC0A890, 0xF0E2CC, 0xFFFFFF)
VIOLET = paint("glass", 0x3C2468, 0x8C60D0, 0xE8D4FF)


# ---- 모양

def arc(radius, start, end, steps, x=0.0, y=0.0):
    """도로 적은 각도를 따라가는 점들."""
    return [(x + radius * math.cos(a), y + radius * math.sin(a)) for a in (math.radians(start + (end - start) * k / steps) for k in range(steps + 1))]


def prism(outline, back, front, bevel=0.015, wear=0.004, axis=0):
    """xy 윤곽을 z로 두껍게 한 판. 모서리는 한 번만 깎고, axis는 결의 방향이다."""
    n = len(outline)
    points = [(x, y, z) for z in (front, back) for x, y in outline]
    faces = [range(n), range(n, 2 * n)] + [(i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n)]
    return worn(grained(solid(points, faces, bevel, 1), axis), wear)


def loop(points, radius, sides=6):
    """xy 평면에서 닫힌 관. 창살의 꽃무늬에 쓴다."""
    points = [Vector((*p, 0)) for p in points]
    rings = []
    for k, p in enumerate(points):
        way = (points[(k + 1) % len(points)] - points[k - 1]).normalized()
        side = way.cross(Vector((0, 0, 1)))
        rings.append([p + (side * math.cos(t) + Vector((0, 0, 1)) * math.sin(t)) * radius for t in (math.tau * n / sides for n in range(sides))])
    return grained(loft(rings + rings[:1], 0, False))


def foil(leaves, far, radius, steps=5, turn=90):
    """세 잎, 네 잎 무늬의 윤곽. 이웃한 잎과 만나는 자리까지만 돈다."""
    half = math.pi / leaves
    out = far * math.cos(half) + math.sqrt(max(0, radius ** 2 - (far * math.sin(half)) ** 2))
    spread = math.degrees(math.atan2(out * math.sin(half), out * math.cos(half) - far))
    centers = [(turn + 360 * k / leaves, far * math.cos(math.radians(turn + 360 * k / leaves)), far * math.sin(math.radians(turn + 360 * k / leaves))) for k in range(leaves)]
    return [p for a, x, y in centers for p in arc(radius, a - spread, a + spread, steps, x, y)[:-1]]


def strap(length, wide):
    """끝이 창 모양 꽃으로 벌어진 쇠띠의 윤곽. +x로 뻗는다."""
    upper = [(0, wide), (length * 0.66, wide * 0.6), (length * 0.70, wide * 1.7), (length * 0.80, wide * 1.9), (length * 0.82, wide * 0.8), (length * 0.90, wide * 0.9)]
    return [(x, -y) for x, y in upper] + [(length, 0)] + upper[::-1]


def turned(profile, sides=14, bevel=0.0):
    """z축으로 돌린 (반지름, z) 단면."""
    bm = lathe(profile, sides, bevel, 0.0)
    bm.transform(Matrix.Rotation(math.pi / 2, 4, "X"))
    return bm


def band(radius, wide, thick, sides=36):
    """앞을 보는 고리 띠. 안쪽 반지름이 radius, z로 wide만큼이다."""
    bm = hoop(radius, wide, thick, sides, 0)
    bm.transform(Matrix.Rotation(math.pi / 2, 4, "X"))
    return bm


def cut(radius, deep, sides=8):
    """앞으로 볼록하게 깎은 보석. 뒷면은 z=0이고, 면마다 꺾여 보이게 모서리를 뗀다."""
    bm = turned([(radius * 0.94, 0), (radius, deep * 0.2), (radius * 0.68, deep * 0.8), (radius * 0.40, deep)], sides)
    bmesh.ops.split_edges(bm, edges=bm.edges)
    return bm


def crocket(m, coat, at, tilt, size):
    """물매를 따라 돋은 말린 잎. +x로 말린다."""
    m.add(tube([(0, -0.02, 0), (0, 0.07, 0), (0.05, 0.13, 0), (0.12, 0.12, 0), (0.12, 0.06, 0)], [0.045, 0.045, 0.05, 0.045, 0.02], 6, 2), coat, at, tilt, size)


def finial(m, coat, at, size):
    """꼭대기의 꽃봉오리."""
    m.add(lathe([(0.05, -0.02), (0.05, 0.05), (0.10, 0.08), (0.05, 0.12), (0.05, 0.17), (0.11, 0.24), (0.07, 0.33), (0, 0.44)], 8, 0, 0), coat, at, size=size)
    for a in range(0, 360, 90):
        m.add(tube([(0.04, 0.16, 0), (0.12, 0.19, 0), (0.15, 0.26, 0), (0.11, 0.28, 0)], [0.03, 0.035, 0.03, 0.012], 5, 2), coat, at, (0, a, 0), size)


# ---- 문

# 뾰족한 홍예의 반너비, 홍예가 시작하는 높이, 홍예의 반지름, 그 중심이 반대쪽으로 넘어간 거리. 바닥은 -1.95다.
HALF, SPRING, RADIUS, LEAN = 1.20, 0.15, 1.75, 0.55
STONES = 7


def pointed(radius, start, end, steps=2):
    """오른쪽 홍예를 따라가는 점들. 0이 기둥 위이고 1이 꼭대기다."""
    peak = math.degrees(math.acos(LEAN / radius))
    return arc(radius, peak * start, peak * end, steps, -LEAN, SPRING)


def order(m, r0, r1, back, front, coats, proud=0.0):
    """기둥부터 꼭대기까지 한 겹으로 쌓은 돌. 하나 걸러 한 돌이 proud만큼 나온다."""
    for s in (-1, 1):
        for k in range(STONES):
            a, b = (k + 0.03) / STONES, (k + 0.97) / STONES
            stone = pointed(r1, a, b) + pointed(r0, b, a)
            m.add(prism([(s * x, y) for x, y in stone][::s], back, front + proud * (k % 2), 0.022), coats[k % 2])
        rows = 5
        for k in range(rows):
            low, high = (-1.74 + (SPRING + 1.74) * (k + e) / rows for e in (0.012, 0.988))
            m.add(prism([(s * x, y) for x, y in ((r0 - LEAN, low), (r1 - LEAN, low), (r1 - LEAN, high), (r0 - LEAN, high))][::s], back, front + proud * (k % 2), 0.022), coats[(k + 1) % 2])


def portal(m):
    """뾰족한 홍예의 돌문틀. 두 겹으로 물러나며 깊어지고, 안쪽에 문짝이 달린다. 원점은 바닥에서 1.95 위다."""
    order(m, RADIUS, 1.97, -0.24, 0.16, (STONE, PALE_STONE))
    order(m, 1.98, 2.24, -0.24, 0.28, (PALE_STONE, STONE), 0.03)
    for s in (-1, 1):
        # 비를 막는 눈썹돌과 그 위에 돋은 잎
        for k in range(STONES):
            stone = pointed(2.37, (k + 0.02) / STONES, (k + 0.98) / STONES) + pointed(2.25, (k + 0.98) / STONES, (k + 0.02) / STONES)
            m.add(prism([(s * x, y) for x, y in stone][::s], -0.20, 0.38, 0.022), (STONE, PALE_STONE)[k % 2])
            if k:
                x, y = pointed(2.36, k / STONES, 1, 1)[0]
                lean = math.degrees(math.atan2(y - SPRING, x + LEAN))
                crocket(m, STONE, (s * x, y, 0.10), (0, 90 + s * 90, s * (lean - 90)), (1.15, 1.15, 1.5))
        # 문틀을 받치는 버팀벽과 그 위의 작은 뾰족탑
        for k in range(4):
            low, high = -1.74 + 0.60 * k + 0.008, -1.74 + 0.60 * (k + 1) - 0.008
            m.add(box(0.36 - 0.02 * (k % 2), high - low, 0.52 - 0.03 * k, 0.022, 0.006), (PALE_STONE, STONE)[k % 2], (s * 1.90, low, 0.02))
        m.add(box(0.46, 0.10, 0.60, 0.03, 0.005), PALE_STONE, (s * 1.90, 0.66, 0.02))
        m.add(lathe([(0.21, 0.76), (0.20, 1.02), (0.25, 1.05), (0.25, 1.10), (0.17, 1.12), (0.0, 1.78)], 4, 0.012, 0.004, turn=45), SLATE, (s * 1.90, 0, 0.02))
        finial(m, PALE_STONE, (s * 1.90, 1.70, 0.02), 0.45)
        # 가는 기둥과 기둥머리
        m.add(lathe([(0.13, -1.74), (0.13, -1.66), (0.09, -1.60), (0.115, -1.55), (0.07, -1.50), (0.07, -0.04), (0.10, -0.01), (0.085, 0.03), (0.15, 0.13), (0.15, 0.19)], 10), PALE_STONE, (s * 1.56, 0, 0.36))
        m.add(box(0.30, 0.10, 0.16, 0.02, 0.004), PALE_STONE, (s * 1.31, 0.10, 0.17))
        # 경첩을 받치는 쇠고리
        for y in (-1.25, -0.05):
            m.add(box(0.10, 0.22, 0.12, 0.012, 0.002), IRON, (s * 1.215, y - 0.11, 0.17))
    finial(m, PALE_STONE, (0, 2.44, 0.08), 0.95)
    m.add(loop(foil(4, 0.075, 0.075, 4, 45), 0.024), PALE_STONE, (0, 2.12, 0.33))
    # 뒤를 막은 벽. 문 너머는 게임이 그린다.
    right = [(1.86, -1.9), (1.86, 0.5)] + pointed(2.22, 0.14, 1, 10)
    m.add(prism(right + [(-x, y) for x, y in right[::-1][1:]], -0.23, -0.16, 0, 0), SOOT)
    # 두 단의 디딤돌. 가운데가 닳아 있다.
    m.add(box(4.2, 0.11, 0.96, 0.025, 0.008, 6), STONE, (0, -1.95, 0.22))
    m.add(box(3.4, 0.10, 0.62, 0.03, 0.008, 6), PALE_STONE, (0, -1.84, 0.10))


GLYPHS = [
    [((-1, -1), (0, 1)), ((0, 1), (1, -1)), ((-0.5, 0), (0.5, 0))], [((0, -1), (0, 1)), ((0, 0.2), (1, 1)), ((0, 0.2), (-1, 1))],
    [((-1, 0), (0, 1)), ((0, 1), (1, 0)), ((1, 0), (0, -1)), ((0, -1), (-1, 0))], [((-1, 1), (1, 1)), ((1, 1), (-1, -1)), ((-1, -1), (1, -1))],
    [((-0.7, -1), (-0.7, 1)), ((-0.7, 1), (0.8, 0.2)), ((0.8, 0.2), (-0.7, -0.2))],
]


def runes(m):
    """문틀의 바깥 겹에 새긴 글자, 꼭대기의 꽃무늬, 디딤돌의 상감. 문과 같은 자리에 놓는다."""
    white = PARCHMENT
    for s in (-1, 1):
        for k in range(1, STONES, 2):
            x, y = pointed(2.11, (k + 0.5) / STONES, 1, 1)[0]
            t = math.atan2(y - SPRING, x + LEAN)
            spin = Matrix.Rotation(s * (t - math.pi / 2), 4, "Z")
            for (ax, ay), (bx, by) in GLYPHS[(k + s) % len(GLYPHS)]:
                a, b = Vector((ax * 0.085, ay * 0.10, 0)), Vector((bx * 0.085, by * 0.10, 0))
                long = (b - a).length / 2 + 0.013
                bar = prism([(-long, -0.016), (long, -0.016), (long, 0.016), (-long, 0.016)], 0, 0.045, 0, 0)
                bar.transform(Matrix.Translation((s * x, y, 0.29)) @ spin @ Matrix.Translation((a + b) / 2) @ Matrix.Rotation(math.atan2(b.y - a.y, b.x - a.x), 4, "Z"))
                m.add(bar, white)
    m.add(cut(0.085, 0.07), white, (0, 2.12, 0.30))
    m.add(box(2.5, 0.012, 0.045, 0, 0), white, (0, -1.742, 0.34))


def door_leaf(m):
    """왼쪽 문짝 하나. 경첩이 원점이고 +x로 뻗으며, 오른쪽은 게임이 뒤집어 쓴다. 뒤도 보이므로 앞뒤에 띠를 두른다."""
    top = lambda x: SPRING + math.sqrt(RADIUS ** 2 - (HALF - x + LEAN) ** 2) - 0.015
    edges = [0.012, 0.31, 0.60, 0.90, 1.19]
    for a, b in zip(edges, edges[1:]):
        rim = [(x, top(x)) for x in (b - 0.010, (a + b) / 2, a)]
        thick = 0.045 + random.uniform(-0.008, 0.008)
        m.add(prism([(a, -1.72), (b - 0.010, -1.72)] + rim, -thick, thick, 0.012, 0.006, 1), OAK)
    for face in (0, 180):
        z = 0.045 if face == 0 else -0.045
        for y, long in ((-1.25, 1.04), (-0.05, 1.04), (0.95, 0.62)):
            start = 0.02 if y < 0.5 else 0.36
            m.add(prism([(start + x, y + v) for x, v in strap(long, 0.075)], min(z, 1.7 * z), max(z, 1.7 * z), 0.010, 0.002), IRON)
            m.add(rivets([(start + x, y, 1.75 * z) for x in (0.08, 0.28, 0.50)], 0.030), BRASS)
        # 손잡이 고리
        m.add(prism(foil(4, 0.05, 0.045, 4, 0), 0, 0.03, 0.006, 0), IRON, (1.03, -0.55, z), (0, face, 0))
        m.add(loop([(0.095 * math.cos(math.tau * k / 14), 0.095 * math.sin(math.tau * k / 14)) for k in range(14)], 0.017), BRASS, (1.03, -0.64, 1.55 * z))
    # 맞닿는 쪽의 쇠테
    m.add(box(0.035, 1.9 + top(1.16) - 0.22, 0.12, 0.008, 0.002, 6, 1), IRON, (1.172, -1.72, 0))


def door_seal(m):
    """잠긴 문을 가로지른 빗장과 사슬. 가운데의 봉인에는 게임이 Gem을 박는다. 문틀과 원점이 같다."""
    m.add(box(2.7, 0.20, 0.12, 0.02, 0.010, 8), WEATHERED, (0, -0.72, 0.20))
    for s in (-1, 1):
        m.add(box(0.13, 0.32, 0.20, 0.014, 0.003), IRON, (s * 0.98, -0.78, 0.18))
        m.add(rivets([(s * 0.98, y, 0.285) for y in (-0.72, -0.52)], 0.028), BRASS)
        for x, y in ((0.86, 0.98), (1.08, -1.22)):
            m.add(chain([(s * x, y, 0.21), (s * x * 0.30, y * 0.33, 0.24)], 0.19, 0.026, 5), IRON)
    m.add(prism(foil(4, 0.33, 0.24, 6, 0), 0.13, 0.21, 0.02, 0.002), IRON)
    m.add(rivets([(0.42 * x, 0.42 * y, 0.21) for x, y in ((1, 0), (-1, 0), (0, 1), (0, -1))], 0.04), BRASS)
    m.add(band(0.335, 0.12, 0.075, 28), BRASS, (0, 0, 0.22))


def gem(m):
    m.add(cut(0.345, 0.24), PARCHMENT)


def star(m):
    rim = [(r * math.cos(math.radians(90 + 36 * k)), r * math.sin(math.radians(90 + 36 * k)), 0) for k in range(10) for r in [0.5 if k % 2 == 0 else 0.22]]
    m.add(solid(rim + [(0, 0, 0.16), (0, 0, -0.16)], [(k, (k + 1) % 10, c) for k in range(10) for c in (10, 11)]), PARCHMENT)


# ---- 판

def torn(w, h, bite=0.03, steps=(16, 8)):
    """가장자리가 해진 양피지의 윤곽."""
    x, y = w / 2, h / 2
    sides = [((-x, -y), (x, -y), steps[0]), ((x, -y), (x, y), steps[1]), ((x, y), (-x, y), steps[0]), ((-x, y), (-x, -y), steps[1])]
    return [(a[0] + (b[0] - a[0]) * k / n + random.uniform(-bite, bite), a[1] + (b[1] - a[1]) * k / n + random.uniform(-bite, bite)) for a, b, n in sides for k in range(n)]


def panel(m, w, h, rim, face, front, back, sheet=PARCHMENT):
    """참나무 틀에 끼운 양피지. 양피지 앞면은 z=face, 틀의 앞면은 front다."""
    m.add(prism([(-w / 2 + 0.03, 0.03 - h / 2), (w / 2 - 0.03, 0.03 - h / 2), (w / 2 - 0.03, h / 2 - 0.03), (0.03 - w / 2, h / 2 - 0.03)], back, face - 0.03, 0, 0), OAK)
    m.add(prism(torn(w - 2.1 * rim, h - 2.1 * rim, rim * 0.10), face - 0.03, face, 0, 0), sheet)
    for s in (-1, 1):
        m.add(plank(w - rim * 1.2, rim, front - back, rim * 0.16, rim * 0.03, 8), OAK, (-w / 2 + rim * 0.6, s * (h - rim) / 2 - rim / 2, (front + back) / 2), (0, 0, 0), (1, rim / (front - back), (front - back) / rim))
        side = box(rim, h, front - back, rim * 0.16, rim * 0.03, 4, 1)
        m.add(side, OAK, (s * (w - rim) / 2, -h / 2, (front + back) / 2))


def corner(m, x, y, sx, sy, size, front):
    """귀퉁이를 감싼 쇠. 두 갈래의 끝이 꽃으로 벌어진다."""
    w = size * 0.15
    for turn in (0, 1):
        outline = strap(size, w)
        outline = [(-sx * a, -sy * (b + w)) if turn == 0 else (-sx * (b + w), -sy * a) for a, b in outline]
        if sx * sy * (1 if turn == 0 else -1) < 0:
            outline.reverse()
        m.add(prism([(x + a, y + b) for a, b in outline], front - 0.03, front + 0.03, 0.01, 0.001), IRON)
    m.add(rivets([(x - sx * a, y - sy * b, front + 0.03) for a, b in ((w, w), (size * 0.5, w), (w, size * 0.5))], size * 0.055), BRASS)


def sign_board(m):
    """앞면이 +z를 보고, 원점은 양피지 한가운데다. 쇠막대에 사슬로 매달렸다."""
    panel(m, 5.5, 2.6, 0.24, 0, 0.09, -0.13)
    # 위아래로 겹쳐 단 판의 글자를 가르지 않게 막대와 사슬은 판의 뒤로 물린다.
    for sx in (-1, 1):
        for sy in (-1, 1):
            corner(m, sx * 2.79, sy * 1.34, sx, sy, 0.62, 0.10)
        m.add(chain([(sx * 1.9, 1.40, -0.34), (sx * 1.9, 1.95, -0.34)], 0.19, 0.03, 6), IRON)
        m.add(prism([(sx * 1.9 + x, y) for x, y in ((-0.12, 1.02), (0.12, 1.02), (0.12, 1.34), (0.05, 1.42), (-0.05, 1.42), (-0.12, 1.34))], -0.38, 0.115, 0.015, 0.002), IRON)
        m.add(rivets([(sx * 1.9, 1.12, 0.115), (sx * 1.9, 1.27, 0.115)], 0.032), BRASS)
        # 막대 끝의 소용돌이
        m.add(tube([(sx * 2.15, 1.98, -0.34), (sx * 2.5, 1.98, -0.34), (sx * 2.72, 1.88, -0.34), (sx * 2.70, 1.70, -0.34), (sx * 2.54, 1.68, -0.34), (sx * 2.52, 1.80, -0.34)], [0.045, 0.045, 0.04, 0.035, 0.03, 0.022], 7, 4), IRON)
        m.add(lathe([(0.05, 0), (0.09, 0.04), (0.05, 0.08)], 10, 0, 0), BRASS, (sx * 2.15, 1.98, -0.34), (0, 0, 90))
    m.add(tube([(-2.2, 1.98, -0.34), (2.2, 1.98, -0.34)], 0.045, 8, 1), IRON)
    # 틀 위에 새긴 뾰족한 머리 장식
    m.add(prism([(-0.55, 1.28), (0.55, 1.28), (0.42, 1.40), (0.20, 1.50), (0, 1.74), (-0.20, 1.50), (-0.42, 1.40)], -0.10, 0.07, 0.02, 0.003), OAK)
    m.add(loop(foil(3, 0.055, 0.058, 4), 0.02), BRASS, (0, 1.46, 0.08))


def price_tag(m):
    """앞뒤가 같은 판과 그것을 꿰뚫은 말뚝. 가판대 뒤나 바닥에 박는다."""
    m.add(prism([(-0.90, -0.42), (0.90, -0.42), (0.90, 0.42), (-0.90, 0.42)], -0.025, 0.025, 0, 0), OAK)
    for turn in (0, 180):
        m.add(prism(torn(1.68, 0.76, 0.012, (12, 6)), 0.02, 0.035, 0, 0), PARCHMENT, tilt=(0, turn, 0))
        m.add(rivets([(x, y, 0.05) for x in (-0.86, 0.86) for y in (-0.39, 0.39)], 0.03), BRASS, tilt=(0, turn, 0))
    for s in (-1, 1):
        m.add(plank(1.86, 0.10, 0.10, 0.015, 0.003, 6), IRON, (-0.93, s * 0.425 - 0.05, 0))
        m.add(box(0.10, 0.94, 0.10, 0.015, 0.003, 3, 1), IRON, (s * 0.90, -0.47, 0))
    m.add(lathe([(0.02, -1.55), (0.06, -1.38), (0.055, -0.5), (0.075, -0.49), (0.075, -0.42)], 8, 0.0, 0.003), OAK)
    m.add(prism([(-0.26, 0.45), (0.26, 0.45), (0.12, 0.54), (0, 0.72), (-0.12, 0.54)], -0.045, 0.045, 0.012, 0.001), IRON)


def banner(m):
    """상점의 휘장. 앞면의 한가운데가 원점이고 천은 그 뒤로 접힌다."""
    sheet = cloth(5.0, 1.36, 7, 0.035, (42, 4), 0.02)
    m.add(sheet, VELVET, (0, 0.66, -0.06))
    for y in (-0.55, 0.50):
        m.add(tube([(x, y, -0.015) for x in (-2.46, 0, 2.46)], 0.022, 6, 6), BRASS)
    for k in range(24):
        x = -2.41 + k * 4.82 / 23
        m.add(lathe([(0.012, 0), (0.035, 0.02), (0.022, 0.10), (0.035, 0.12), (0.0, 0.15)], 6, 0, 0), BRASS, (x, -0.83, -0.05))
    m.add(tube([(-2.75, 0.74, -0.06), (2.75, 0.74, -0.06)], 0.05, 9, 1), IRON)
    for s in (-1, 1):
        m.add(lathe([(0.05, 0), (0.10, 0.03), (0.05, 0.08), (0.12, 0.18), (0.07, 0.30), (0, 0.42)], 8, 0, 0), BRASS, (s * 2.72, 0.74, -0.06), (0, 0, -90 * s))
        m.add(prism(foil(4, 0.11, 0.11, 5, 0), -0.03, 0.0, 0.008, 0), BRASS, (s * 2.05, -0.02, 0))
    for k in range(9):
        m.add(hoop(0.052, 0.10, 0.02, 10, 0), BRASS, (-2.4 + 0.6 * k, 0.74, -0.06), (0, 0, 90))


def stand(m):
    """물건을 놓는 면이 0.35, 바닥이 -0.5다."""
    m.add(box(1.7, 0.12, 1.7, 0.03, 0.005), OAK, (0, 0.21, 0))
    m.add(box(1.56, 0.10, 1.56, 0.03, 0.004), OAK, (0, 0.12, 0))
    m.add(box(1.24, 0.03, 1.24, 0.012, 0.003, 6), VELVET, (0, 0.325, 0))
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.add(box(0.24, 0.14, 0.24, 0.03, 0.004), OAK, (sx * 0.64, -0.5, sz * 0.64))
            m.add(lathe([(0.09, -0.36), (0.11, -0.32), (0.07, -0.28), (0.07, -0.02), (0.10, 0.02), (0.10, 0.13)], 10), OAK, (sx * 0.64, 0, sz * 0.64))
            m.add(hoop(0.072, 0.05, 0.018, 10, 0), BRASS, (sx * 0.64, -0.15, sz * 0.64))
    m.add(box(1.3, 0.07, 1.3, 0.02, 0.004), OAK, (0, -0.42, 0))
    for turn in range(0, 360, 90):
        a = math.radians(turn)
        front = lambda x, y, z=0.70: (x * math.cos(a) + z * math.sin(a), y, -x * math.sin(a) + z * math.cos(a))
        # 다리 사이의 뾰족한 홍예 둘
        for s in (-1, 1):
            curve_ = [(-0.25, -0.36), (-0.25, -0.12), (-0.17, 0.0), (0, 0.10), (0.17, 0.0), (0.25, -0.12), (0.25, -0.36)]
            m.add(tube([(x, y, 0) for x, y in curve_], 0.032, 6, 2), OAK, front(s * 0.27, 0), (0, turn, 0))
        # 앞섶에 드리운 벨벳과 술
        m.add(prism([(-0.62, 0.36), (-0.62, 0.10), (-0.31, -0.02), (0, 0.10), (0.31, -0.02), (0.62, 0.10), (0.62, 0.36)][::-1], 0, 0.025, 0, 0), VELVET, front(0, 0, 0.855), (0, turn, 0))
        m.add(tube([(-0.62, 0.10, 0), (-0.31, -0.02, 0), (0, 0.10, 0), (0.31, -0.02, 0), (0.62, 0.10, 0)], 0.018, 5, 1), BRASS, front(0, 0, 0.88), (0, turn, 0))
        m.add(box(1.26, 0.022, 0.26, 0.004, 0), VELVET, front(0, 0.331, 0.74), (0, turn, 0))
        for x in (-0.31, 0.31):
            m.add(lathe([(0.03, -0.13), (0.018, -0.04), (0.032, -0.02), (0.0, 0.02)], 7, 0, 0), BRASS, front(x, -0.02, 0.875))


# ---- 줍는 것

def coin(m):
    m.add(band(0.285, 0.13, 0.065, 28), GOLD)
    m.add(turned([(0.29, -0.038), (0.29, 0.038)], 28), GOLD)
    # 돌면서 뒷면도 보이므로 성탑을 양쪽에 새긴다.
    tower = [(-0.10, -0.19), (0.10, -0.19), (0.10, -0.15), (0.075, -0.13), (0.075, 0.06), (0.115, 0.09), (0.115, 0.20), (0.055, 0.20), (0.055, 0.15), (0.03, 0.15), (0.03, 0.20),
             (-0.03, 0.20), (-0.03, 0.15), (-0.055, 0.15), (-0.055, 0.20), (-0.115, 0.20), (-0.115, 0.09), (-0.075, 0.06), (-0.075, -0.13), (-0.10, -0.15)]
    m.add(prism(tower, -0.068, 0.068, 0.008, 0), GOLD)


def key(m):
    """전체 높이가 1.6이고 가운데가 원점이다."""
    m.add(loop(foil(4, 0.17, 0.17, 6, 0), 0.055, 8), GOLD, (0, 0.45, 0))
    m.add(band(0.085, 0.09, 0.05, 14), GOLD, (0, 0.45, 0))
    for turn in (0, 180):
        m.add(cut(0.09, 0.075), VELVET, (0, 0.45, 0), (0, turn, 0))
    for x, y in ((-0.36, 0.45), (0.36, 0.45), (0, 0.79)):
        m.add(lathe([(0.02, -0.05), (0.055, 0), (0.02, 0.05)], 8, 0, 0), GOLD, (x * 0.94, y * 0.98, 0))
    m.add(lathe([(0.03, -0.80), (0.075, -0.77), (0.075, -0.72), (0.05, -0.69), (0.05, -0.02), (0.085, 0.0), (0.085, 0.03), (0.055, 0.05), (0.11, 0.09), (0.06, 0.14)], 12, 0, 0), GOLD)
    m.add(hoop(0.05, 0.05, 0.035, 12, 0), GOLD, (0, -0.24, 0))
    bit = [(0.03, -0.70), (0.33, -0.70), (0.33, -0.58), (0.23, -0.58), (0.23, -0.51), (0.35, -0.51), (0.35, -0.38), (0.20, -0.38), (0.20, -0.32), (0.03, -0.32)]
    m.add(prism(bit, -0.045, 0.045, 0.012, 0), GOLD)


# ---- 길가의 것

def save_post(m):
    """원점은 바닥이고, 유리구슬이 놓이는 자리는 높이 1.88, 반지름은 0.36이다."""
    m.add(hexed([(0.50, 0), (0.50, 0.10), (0.46, 0.13), (0.40, 0.14), (0.40, 0.24), (0.30, 0.31), (0.22, 0.34)], 8, 0.012), STONE)
    m.add(hexed([(0.15, 0.32), (0.15, 0.46), (0.11, 0.52), (0.11, 1.10), (0.16, 1.18), (0.18, 1.24)], 8, 0.01), PALE_STONE)
    for y in (0.56, 1.04):
        m.add(hoop(0.112, 0.06, 0.028, 12, 0), IRON, (0, y, 0))
    # 구슬을 받친 쇠 접시와 네 살, 앞뒤와 옆이 뾰족하게 트인 등집
    m.add(lathe([(0.10, 1.22), (0.20, 1.26), (0.40, 1.36), (0.47, 1.40), (0.47, 1.45), (0.41, 1.47), (0.22, 1.42), (0, 1.40)], 16, 0, 0), IRON)
    m.add(hoop(0.455, 0.035, 0.03, 16, 0), BRASS, (0, 1.43, 0))
    m.add(lathe([(0.16, 1.42), (0.22, 1.49), (0.24, 1.58), (0.20, 1.56), (0, 1.54)], 14, 0, 0), BRASS)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        x, z = 0.43 * math.cos(a), 0.43 * math.sin(a)
        m.add(tube([(x, 1.44, z), (x * 1.02, 1.9, z * 1.02), (x, 2.36, z)], 0.026, 6, 2), IRON)
        m.add(lathe([(0.02, 0), (0.045, 0.03), (0.02, 0.06)], 7, 0, 0), BRASS, (x * 1.02, 1.87, z * 1.02))
        b = math.radians(135 + 90 * k)
        x2, z2 = 0.43 * math.cos(b), 0.43 * math.sin(b)
        mid = ((x + x2) * 0.66, (z + z2) * 0.66)
        m.add(tube([(x, 2.10, z), (x * 0.8 + x2 * 0.24, 2.25, z * 0.8 + z2 * 0.24), (mid[0] * 0.9, 2.37, mid[1] * 0.9), (x2 * 0.8 + x * 0.24, 2.25, z2 * 0.8 + z * 0.24), (x2, 2.10, z2)], 0.02, 5, 2), IRON)
    m.add(hexed([(0.50, 2.34), (0.50, 2.39), (0.44, 2.42)], 8, 0.0, 0), IRON)
    m.add(hexed([(0.47, 2.41), (0.30, 2.53), (0.16, 2.70), (0.05, 2.92)], 8, 0.0, 0.004), SLATE)
    for k in range(8):
        a = math.radians(22.5 + 45 * k)
        k8 = 1 / math.cos(math.pi / 8)
        m.add(tube([(r * k8 * math.cos(a), y, r * k8 * math.sin(a)) for r, y in ((0.47, 2.42), (0.30, 2.54), (0.16, 2.71), (0.05, 2.93))], 0.016, 5, 1), IRON)
    finial(m, BRASS, (0, 2.90, 0), 0.62)
    # 깃발을 매는 쇠고리
    for y in (0.50, 1.10):
        m.add(tube([(0.08, y, 0), (0.17, y, 0)], 0.022, 6, 1), IRON)
    m.add(tube([(0.165, 0.42, 0), (0.165, 1.20, 0)], 0.018, 6, 1), IRON)


def save_flag(m):
    """원점은 기둥에 매인 자리다. 흰 천이라 게임에서 색을 입힌다."""
    wave = lambda x: 0.06 * math.sin(x * 6.2) * min(1, x * 3)
    across, down = 14, 6
    points, faces = [], []
    for side in (1, -1):
        for i in range(across + 1):
            for j in range(down + 1):
                v = j / down * 2 - 1
                # 끝이 제비꼬리로 갈라진다.
                x = 0.02 + 1.04 * i / across * (0.70 + 0.30 * abs(v))
                points.append((x, v * (0.36 - 0.10 * x), wave(x) + side * 0.010))
    row = down + 1
    for side in (0, 1):
        o = side * (across + 1) * row
        faces += [(o + i * row + j, o + (i + 1) * row + j, o + (i + 1) * row + j + 1, o + i * row + j + 1) for i in range(across) for j in range(down)]
    # 두 장의 둘레를 이어야 안팎이 정해지고, 그늘이 뒤집혀 구워지지 않는다.
    rim = [i * row for i in range(across)] + [across * row + j for j in range(down)] + [i * row + down for i in range(across, 0, -1)] + list(range(down, 0, -1))
    o = (across + 1) * row
    faces += [(a, b, b + o, a + o) for a, b in zip(rim, rim[1:] + rim[:1])]
    m.add(worn(grained(solid(points, faces)), 0), LINEN)
    for s in (1, -1):
        m.add(prism(foil(4, 0.075, 0.075, 5, 0), -0.006, 0.006, 0, 0), BRASS, (0.34, 0, wave(0.34) + s * 0.020))
        m.add(tube([(x, 0.84 * s * (0.36 - 0.10 * x), wave(x)) for x in (0.02, 0.2, 0.4, 0.6, 0.8, 0.98)], 0.016, 5, 2), BRASS)


def guidepost(m):
    """원점은 바닥이고 +x를 가리킨다."""
    for a, r, s in ((20, 0.17, 0.26), (110, 0.18, 0.32), (200, 0.17, 0.28), (290, 0.18, 0.30)):
        t = math.radians(a)
        m.add(rock(s, s * 0.8, s * 0.9, 2, 9), PALE_STONE, (r * math.cos(t), 0, r * math.sin(t)))
    m.add(hexed([(0.10, 0), (0.095, 0.5), (0.09, 1.62), (0.12, 1.66), (0.12, 1.71), (0.0, 1.90)], 4, 0.015, 0.008), OAK)
    for y in (0.42, 1.60):
        m.add(hexed([(0.108, y), (0.112, y + 0.07)], 4, 0.008, 0), IRON)
    arrow = [(-0.56, -0.24), (0.38, -0.24), (0.36, -0.38), (0.88, 0), (0.36, 0.38), (0.38, 0.24), (-0.56, 0.24), (-0.44, 0)]
    m.add(prism([(x, 1.24 + y) for x, y in arrow], 0.08, 0.17, 0.02, 0.008), WEATHERED)
    # 어두운 돌벽 앞에서 윤곽이 서게 쇠테를 두른다.
    m.add(prism([(x * 1.06 + 0.005, 1.24 + y * 1.13) for x, y in arrow], 0.06, 0.12, 0.012, 0.002), IRON)
    for x in (-0.20, 0.16):
        m.add(prism([(x - 0.04, 0.98), (x + 0.04, 0.98), (x + 0.04, 1.50), (x - 0.04, 1.50)], 0.14, 0.188, 0.008, 0.001), IRON)
        m.add(rivets([(x, 1.24 + y, 0.188) for y in (-0.17, 0.17)], 0.028), BRASS)
    for y in (-1, 1):
        m.add(prism([(0.47, 1.24 + y * 0.16), (0.51, 1.24 + y * 0.20), (0.74, 1.24), (0.66, 1.24)][::y], 0.15, 0.18, 0, 0), OAK)


def vent(m):
    """바람이 솟는 쇠살 덮개. 반지름 2m이고 가운데의 고리는 게임이 색을 입힌다."""
    m.add(lathe([(1.76, 0.0), (0, 0.012)], 24, 0, 0), SOOT)
    for k in range(16):
        bm = prism(arc(2.0, 22.5 * k + 0.5, 22.5 * k + 22, 3) + arc(1.72, 22.5 * k + 22, 22.5 * k + 0.5, 3), 0, 0.07, 0.015, 0.003)
        bm.transform(Matrix.Rotation(-math.pi / 2, 4, "X"))
        m.add(bm, (STONE, PALE_STONE)[k % 2])
    for r in (0.42, 0.86, 1.68):
        m.add(hoop(r, 0.05, 0.05, 28, 0), IRON, (0, 0.045, 0))
    for k in range(16):
        a = math.tau * k / 16
        low = 0.44 if k % 2 == 0 else 0.88
        m.add(tube([(r * math.cos(a), 0.045, r * math.sin(a)) for r in (low, 1.72)], 0.024, 5, 1), IRON)
    for k in range(8):
        bm = loop(foil(4, 0.085, 0.085, 3, 0), 0.02, 5)
        bm.transform(Matrix.Rotation(-math.pi / 2, 4, "X"))
        a = math.tau * (k + 0.5) / 8
        m.add(bm, BRASS, (0.66 * math.cos(a), 0.05, 0.66 * math.sin(a)))


# ---- 상점의 물건. 원점은 가판대와 같고 0.35 위에 놓인다.

def spyglass(m):
    m.add(band(0.36, 0.09, 0.08, 26), BRASS, (0, 1.32, 0))
    m.add(turned([(0.10, -0.045), (0.36, -0.015), (0.36, 0.015), (0.10, 0.045)], 22), VIOLET, (0, 1.32, 0))
    m.add(lathe([(0.10, 0.36), (0.12, 0.42), (0.07, 0.47), (0.055, 0.52), (0.08, 0.66), (0.05, 0.80), (0.075, 0.84), (0.045, 0.90)], 12, 0, 0), OAK)
    m.add(hoop(0.05, 0.05, 0.03, 12, 0), BRASS, (0, 0.82, 0))
    for a in range(0, 360, 45):
        t = math.radians(a)
        m.add(lathe([(0.03, -0.02), (0.02, 0.03)], 6, 0, 0), BRASS, (0.445 * math.cos(t), 1.32 + 0.445 * math.sin(t), 0), (0, 0, a - 90))


def basket(m):
    m.add(lathe([(0.34, 0.36), (0.44, 0.9), (0.36, 0.86), (0, 0.84)], 16, 0, 0), OAK)
    for k in range(7):
        r = 0.36 + 0.014 * k
        m.add(rope([(r * math.cos(t), 0.40 + 0.076 * k, r * math.sin(t)) for t in (math.tau * n / 8 for n in range(9))], 0.046, 6, 2), WICKER)
    m.add(rope([(0.44, 0.84, 0), (0.42, 1.25, 0), (0.22, 1.52, 0), (-0.22, 1.52, 0), (-0.42, 1.25, 0), (-0.44, 0.84, 0)], 0.034, 7, 6), WICKER)


def cake(m):
    m.add(lathe([(0.22, 0.35), (0.20, 0.38), (0.06, 0.42), (0.06, 0.48), (0.54, 0.52), (0.56, 0.55), (0, 0.55)], 20, 0, 0), BRASS)
    for low, r, h in ((0.55, 0.45, 0.26), (0.83, 0.29, 0.22)):
        m.add(lathe([(r, low), (r, low + h - 0.03), (r - 0.04, low + h), (0, low + h)], 20, 0, 0.004), CRUST)
        m.add(lathe([(r + 0.025, low + h * 0.62), (r + 0.03, low + h - 0.02), (r - 0.03, low + h + 0.03), (0, low + h + 0.035)], 20, 0, 0.008), CREAM)
        for k in range(10):
            t = math.tau * k / 10
            m.add(lathe([(0, -0.10), (0.035, -0.06), (0.03, 0.04)], 6, 0, 0), CREAM, ((r + 0.012) * math.cos(t), low + h * 0.62 + 0.02 * (k % 3), (r + 0.012) * math.sin(t)))
            m.add(lathe([(0.045, 0), (0.04, 0.04), (0, 0.065)], 6, 0, 0), LEATHER, ((r - 0.07) * math.cos(t), low + h + 0.025, (r - 0.07) * math.sin(t)))


def boots(m):
    for s in (-1, 1):
        x = s * 0.24
        m.add(lathe([(0.115, 0.52), (0.13, 0.62), (0.15, 0.86), (0.165, 1.14)], 14, 0, 0.008), LEATHER, (x, 0, -0.10))
        m.add(tube([(x, 0.56, -0.13), (x, 0.50, -0.02), (x, 0.46, 0.14), (x, 0.44, 0.30)], [0.14, 0.135, 0.115, 0.07], 12, 4, 0.004), LEATHER)
        m.add(box(0.24, 0.05, 0.58, 0.02, 0.003, 4), OAK, (x, 0.35, 0.07))
        m.add(box(0.20, 0.06, 0.17, 0.015, 0.003), OAK, (x, 0.38, -0.16))
        m.add(hoop(0.155, 0.10, 0.035, 14, 0.003), LINEN, (x, 1.13, -0.10))
        for y in (0.66, 0.92):
            m.add(hoop(0.138 if y < 0.8 else 0.156, 0.04, 0.015, 14, 0), OAK, (x, y, -0.10))
            m.add(box(0.07, 0.07, 0.03, 0.008, 0), BRASS, (x, y - 0.035, 0.055 if y < 0.8 else 0.072))


ATLAS = [
    "Portal", "SignBoard",
    [["DoorLeaf", "DoorSeal"], "SavePost", "Guidepost", "Stand"],
    ["Banner", "Vent", ["Coin", "Key", "SaveFlag", "PriceTag"], ["Spyglass", "Basket", "Cake", "Boots"]],
]
build({
    "Portal": portal, "Runes": runes, "DoorLeaf": door_leaf, "DoorSeal": door_seal, "Gem": gem, "Star": star, "SignBoard": sign_board, "PriceTag": price_tag, "Banner": banner, "Stand": stand,
    "Coin": coin, "Key": key, "SavePost": save_post, "SaveFlag": save_flag, "Guidepost": guidepost, "Vent": vent, "Spyglass": spyglass, "Basket": basket, "Cake": cake, "Boots": boots,
}, [ATLAS], {"Portal", "SignBoard", "DoorLeaf", "DoorSeal", "PriceTag", "Banner", "Stand", "Coin", "Key", "SaveFlag", "Spyglass", "Basket", "Cake", "Boots"}, ("Runes", "Gem", "Star"), 0.0015)
