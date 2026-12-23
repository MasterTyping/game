"""시계탑 층의 소품 16종. 만드는 법과 실행하는 법은 kit.py의 머리말에 있다.

벽에 붙이는 것은 뒤가 z=0이고 앞으로 1.2m를 넘지 않는다. ValveWheel과 PipeCluster는 벽 어느 높이에나 건다.
톱니바퀴는 톱날이나 보스로 보이지 않게 이를 뭉툭하게 깎고 어둡게 칠한다. 빨강은 쓰지 않는다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

DUST = (0x5A4A58, 0x9A8468, 0xD0B88C)
PATINA = (0x1F4F58, 0x3F8C86, 0x8CC8AE)
SOOT = (0x15131E, 0x2C2834, 0x5A5260)

OAK = paint("wood", 0x3A2230, 0x8A5530, 0xD9A05A)
DARK = paint("wood", 0x24182A, 0x5A3426, 0xA4683A)
PALE = paint("wood", 0x59405A, 0xB48A5C, 0xE6CB92, over=DUST, amount=0.10)
IRON = paint("metal", 0x1C1B2E, 0x474A5C, 0xA9A7A6)
RUST = paint("metal", 0x2A1C2A, 0x6E4636, 0xB88858)
BRASS = paint("metal", 0x4A2A2C, 0xA8742E, 0xE6C878)
OLD = paint("metal", 0x3A2A34, 0x7E6038, 0xC2A468, over=PATINA, amount=0.10)
COPPER = paint("metal", 0x4A1F33, 0xAC5C3C, 0xE6AA7C, over=PATINA, amount=0.12)
VERD = paint("metal", 0x1C2F42, 0x3E7672, 0x9CC4A0, over=(0x3A2A34, 0x7E6038, 0xC2A468), amount=0.10)
GREEN = paint("ceramic", 0x122A38, 0x24625C, 0x7CB49A)
NAVY = paint("ceramic", 0x1A1C3A, 0x34507A, 0x8CAACC)
CREAM = paint("ceramic", 0x6A5468, 0xCDB78C, 0xE2D8B8)
PAGE = paint("paper", 0x7A6070, 0xD6BE90, 0xE4DAB8)
PLAN = paint("paper", 0x17264E, 0x2C5488, 0x5C90BC)
INK = paint("paper", 0x18162A, 0x2C2838, 0x55505C)
CHALK = paint("paper", 0x8AA4C0, 0xCCDCE0, 0xE0E4DC)
CANVAS = paint("cloth", 0x2A3848, 0x56786E, 0xB2B88C)
RAG = paint("cloth", 0x5A4058, 0xB47A48, 0xE2C084)
HEMP = paint("rope", 0x4E3440, 0xA67C48, 0xE0C486)
STRAW = paint("leaf", 0x6A4838, 0xC49A4C, 0xE4D088)
JAR = paint("glass", 0x2A6470, 0x62AAA2, 0xC8E4D0)
AMBER = paint("glass", 0x6A3024, 0xC07830, 0xE4C478)
FIRE = paint("glow", 0xD8641E, 0xFFB648, 0xFFEFB0)
COAL = paint("stone", 0x1B1A30, 0x44465C, 0xAEB2CC)
LEATHER = paint("cloth", 0x2E1C2A, 0x74442E, 0xBC8450)

FLAT = (90, 0, 0)       # y축으로 돌린 것이 앞(+z)을 본다
SIDE = (0, 0, -90)      # y축이 +x가 된다


# ---- 여러 모형이 함께 쓰는 것

class Group:
    """여러 조각을 한꺼번에 옮기고 돌린다."""

    def __init__(self, m, at=(0, 0, 0), tilt=(0, 0, 0)):
        self.m, self.at, self.tilt = m, at, tilt

    def add(self, bm, coat, at=(0, 0, 0), tilt=(0, 0, 0), size=1.0):
        turn = Matrix.Identity(4)
        for angle, axis in zip(tilt, "XYZ"):
            turn = Matrix.Rotation(math.radians(angle), 4, axis) @ turn
        bm.transform(Matrix.Translation(at) @ turn @ Matrix.Scale(size, 4))
        self.m.add(bm, coat, self.at, self.tilt)


def prism(outline, thick, bevel=0.006):
    """xy 평면의 외곽선을 z로 두껍게 한 판."""
    n = len(outline)
    points = [(x, y, z) for z in (-thick / 2, thick / 2) for x, y in outline]
    faces = [range(n - 1, -1, -1), range(n, 2 * n)] + [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)]
    return grained(solid(points, faces, bevel, 1))


def chip(w, h, d, *_, axis=0):
    """모서리를 깎지 않은 얇은 조각. 눈금이나 띠쇠처럼 작은 것에 쓴다."""
    x, z = w / 2, d / 2
    return grained(solid([(a, b, c) for a in (-x, x) for b in (0, h) for c in (-z, z)], [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]), axis)


def bent(path, radius=0.12, steps=4):
    """꺾인 모서리를 둥글린 길. tube(steps=1)에 넣는다."""
    p = [Vector(q) for q in path]
    out = [p[0]]
    for a, b, c in zip(p, p[1:], p[2:]):
        r = min(radius, (a - b).length / 2, (c - b).length / 2)
        s, e = b + (a - b).normalized() * r, b + (c - b).normalized() * r
        out += [s * (1 - t) ** 2 + b * 2 * t * (1 - t) + e * t * t for t in (k / steps for k in range(steps + 1))]
    return out + [p[-1]]


def pipe(m, path, radius, coat, bend=0.14, sides=12):
    m.add(tube(bent(path, bend), radius, sides, 1), coat)


AXES = {"x": SIDE, "y": (0, 0, 0), "z": FLAT}


def flange(m, at, axis, radius, coat, bolts=6, thick=0.05):
    """관의 이음매. 나사못이 둘러 박혔다."""
    g = Group(m, at, AXES[axis])
    r = radius * 1.32 + 0.022
    g.add(lathe([(radius, -thick / 2), (r, -thick / 2), (r, thick / 2), (radius, thick / 2)], 16, 0.007, 0.002), coat)
    for k in range(bolts):
        a = math.tau * (k + 0.5) / bolts
        g.add(lathe([(0.013, -thick / 2 - 0.013), (0.013, thick / 2 + 0.013)], 6, 0, 0), IRON, at=((r - 0.013) * math.cos(a), 0, (r - 0.013) * math.sin(a)))


def gear(m, radius, teeth, thick, coat, at, tilt=(0, 0, 0), spokes=5, hub=None, squash=0.80):
    """누운 톱니바퀴. 이는 뭉툭한 사다리꼴이고 가운데가 y=0이다."""
    g = Group(m, at, tilt)
    deep = min(radius * 0.2, 2.4 * radius / teeth)
    rings = []
    inner = radius * squash - deep
    c = thick * 0.16
    for k in range(teeth * 4 + 1):
        a = math.tau * (k // 4 + (0.0, 0.32, 0.46, 0.86)[k % 4]) / teeth
        r = radius - deep if k % 4 in (0, 1) else radius
        section = [(inner, -thick / 2 + c), (inner + c, -thick / 2), (r - c, -thick / 2), (r, -thick / 2 + c), (r, thick / 2 - c), (r - c, thick / 2), (inner + c, thick / 2), (inner, thick / 2 - c)]
        rings.append([(x * math.cos(a), y, x * math.sin(a)) for x, y in section])
    # 처음과 끝 고리는 같은 점이라 하나로 합쳐진다.
    g.add(worn(grained(loft(rings, 0, False)), radius * 0.008), coat)
    for k in range(spokes):
        a = 360 * k / spokes + 17
        g.add(box(inner + 0.02, thick * 0.55, radius * 0.15, 0.008, 0.003), coat, at=((inner + 0.02) / 2 * math.cos(math.radians(a)), -thick * 0.27, -(inner + 0.02) / 2 * math.sin(math.radians(a))), tilt=(0, a, 0))
    g.add(lathe([(radius * 0.24, -thick * 0.6), (radius * 0.24, thick * 0.6), (radius * 0.17, thick * 0.75), (radius * 0.10, thick * 0.75), (radius * 0.09, thick * 0.3), (0, thick * 0.3)], 14, 0, 0.002), hub or coat)


def spring(radius, turns, wire, tall, sides=7, per=14):
    n = int(turns * per)
    path = [(radius * math.cos(math.tau * k / per), wire + (tall - 2 * wire) * step(0.04, 0.96, k / n), radius * math.sin(math.tau * k / per)) for k in range(n + 1)]
    return tube(path, wire, sides, 1)


def dial(m, radius, at, hands=((0.62, 125, 0.05),), ticks=12, coat=BRASS, face=CREAM, tilt=(0, 0, 0)):
    """앞을 보는 눈금판. hands는 (길이, 각도, 폭)이고 모두 반지름에 대한 비다."""
    g = Group(m, at, tilt)
    g.add(lathe([(radius, 0), (radius, 0.018), (0, 0.018)], 24, 0, 0), face, tilt=FLAT)
    g.add(lathe([(radius * 0.97, 0), (radius * 1.16, 0), (radius * 1.17, 0.03), (radius * 1.10, 0.05), (radius * 0.98, 0.046), (radius * 0.94, 0.02)], 24, 0, 0.001), coat, tilt=FLAT)
    for k in range(ticks):
        a = math.tau * k / ticks
        long = radius * (0.24 if k % 3 == 0 else 0.13)
        g.add(chip(radius * (0.09 if k % 3 == 0 else 0.05), long, 0.006, 0.001, 0), INK, at=((radius * 0.88 - long) * math.sin(a), (radius * 0.88 - long) * math.cos(a), 0.020), tilt=(0, 0, -math.degrees(a)))
    for long, turn, wide in hands:
        w = radius * wide
        g.add(prism([(-w, -radius * 0.16), (w, -radius * 0.16), (w * 0.9, radius * long * 0.6), (0, radius * long), (-w * 0.9, radius * long * 0.6)], 0.008, 0), IRON, at=(0, 0, 0.032), tilt=(0, 0, -turn))
    g.add(lathe([(radius * 0.10, 0.02), (radius * 0.09, 0.044), (0, 0.05)], 10, 0, 0), coat, tilt=FLAT)


def lantern(m, at, size=1.0):
    """고리로 매단 등. 고리 꼭대기가 원점이고 불의 가운데는 y=-0.33이다."""
    g = Group(m, at)
    s = size
    g.add(hoop(0.035 * s, 0.014 * s, 0.012 * s, 12, 0), IRON, at=(0, -0.045 * s, 0), tilt=FLAT)
    g.add(lathe([(0.02 * s, -0.075 * s), (0.05 * s, -0.10 * s), (0.055 * s, -0.13 * s), (0.17 * s, -0.20 * s), (0.18 * s, -0.225 * s), (0.10 * s, -0.225 * s)][::-1], 8, 0.004, 0.002), OLD)
    g.add(hexed([(0.10 * s, -0.45 * s), (0.125 * s, -0.22 * s)], 8, 0, 0), FIRE)
    for k in range(8):
        a = math.tau * k / 8
        g.add(tube([(0.115 * s * math.cos(a), -0.45 * s, 0.115 * s * math.sin(a)), (0.142 * s * math.cos(a), -0.215 * s, 0.142 * s * math.sin(a))], 0.010 * s, 5, 1), IRON)
    g.add(hoop(0.125 * s, 0.018 * s, 0.014 * s, 16, 0.001), BRASS, at=(0, -0.335 * s, 0))
    g.add(lathe([(0.03 * s, -0.53 * s), (0.10 * s, -0.505 * s), (0.145 * s, -0.47 * s), (0.145 * s, -0.445 * s), (0, -0.445 * s)], 8, 0.004, 0.002), OLD)
    g.add(lathe([(0.005, -0.575 * s), (0.022 * s, -0.55 * s), (0.012 * s, -0.525 * s)], 8, 0, 0), BRASS)


def scroll(m, at, tilt, long=0.6, radius=0.035, coat=PAGE):
    """만 도면. 끝에 말린 종이의 소용돌이가 보인다."""
    g = Group(m, at, tilt)
    points = []
    for k in range(27):
        a = k * 0.62
        r = radius * (0.35 + 0.65 * k / 26)
        points.append((r * math.cos(a), r * math.sin(a)))
    bm = bmesh.new()
    layers(bm)
    rows = [[bm.verts.new((x, y, z)) for x, y in points] for z in (0, long)]
    for k in range(26):
        bm.faces.new((rows[0][k], rows[0][k + 1], rows[1][k + 1], rows[1][k]))
    g.add(grained(bm, 1), coat, tilt=(-90, 0, 0))
    g.add(hoop(radius * 1.02, 0.03, 0.005, 14, 0), LEATHER, at=(0, long * 0.5, 0))


def jar(m, at, tall, radius, coat, lid=BRASS):
    g = Group(m, at)
    g.add(lathe([(radius * 0.9, 0), (radius, tall * 0.08), (radius, tall * 0.68), (radius * 0.72, tall * 0.84), (radius * 0.72, tall * 0.9)], 12, 0, 0.001), coat)
    g.add(lathe([(radius * 0.80, tall * 0.86), (radius * 0.80, tall * 0.98), (0, tall)], 12, 0, 0.001), lid)


def crate(m, at, tilt, w, h, d, coat=OAK, lid=True):
    """앞과 옆에 널을 대고 테두리를 두른 궤짝."""
    g = Group(m, at, tilt)
    g.add(box(w - 0.06, h - 0.05, d - 0.06, 0.004, 0), DARK, at=(0, 0.02, 0))
    rows = max(3, round(h / 0.17))
    high = (h - 0.02) / rows
    for k in range(rows):
        y = 0.01 + k * high
        g.add(box(w - 0.03, high - 0.014, 0.028, 0.006, 0.004), coat, at=(0, y, d / 2 - 0.026))
        for x in (-1, 1):
            g.add(box(d - 0.03, high - 0.014, 0.028, 0.006, 0.004), coat, at=(x * (w / 2 - 0.026), y, 0), tilt=(0, 90, 0))
    for x in (-1, 1):
        g.add(box(0.085, h, 0.03, 0.007, 0.004, axis=1), OAK if coat is not OAK else DARK, at=(x * (w / 2 - 0.045), 0, d / 2))
        g.add(box(0.085, h, 0.03, 0.007, 0.004, axis=1), OAK if coat is not OAK else DARK, at=(x * w / 2, 0, d / 2 - 0.045), tilt=(0, 90, 0))
        for y in (0.0, h - 0.10):
            g.add(chip(0.115, 0.10, 0.012, 0.003, 0.002), IRON, at=(x * (w / 2 - 0.05), y, d / 2 + 0.018))
            g.add(chip(0.115, 0.10, 0.012, 0.003, 0.002), IRON, at=(x * (w / 2 + 0.018), y, d / 2 - 0.05), tilt=(0, 90, 0))
            g.add(rivets([(x * (w / 2 - 0.05) + s, y + 0.05, d / 2 + 0.024) for s in (-0.03, 0.03)], 0.010), BRASS)
    slant = math.degrees(math.atan2(h - 0.17, w - 0.17))
    g.add(box(math.hypot(w - 0.17, h - 0.17), 0.075, 0.026, 0.006, 0.004), coat, at=(math.sin(math.radians(slant)) * 0.0375, h / 2 - 0.0375, d / 2), tilt=(0, 0, slant))
    if lid:
        for k in range(4):
            g.add(box(w + 0.03, 0.03, d / 4 - 0.012, 0.007, 0.004), coat, at=(0, h, (k - 1.5) * d / 4))


def hammer(m, at, tilt, coat=IRON):
    g = Group(m, at, tilt)
    g.add(tube([(0, -0.30, 0), (0.004, -0.15, 0), (0, 0.04, 0)], [0.019, 0.013, 0.016], 7, 3), PALE)
    g.add(lathe([(0.030, -0.085), (0.034, -0.06), (0.024, -0.04), (0.026, 0.04), (0.016, 0.09)], 8, 0.003, 0), coat, at=(0, 0.02, 0), tilt=SIDE)


def wrench(m, at, tilt, long=0.34, coat=IRON):
    r = 0.045
    head = [(0.018, 0), (0.018, 0.012), (0.045, 0.045), (0.045, 0.10), (0.018, 0.10), (0.014, 0.05), (-0.014, 0.05), (-0.018, 0.10), (-0.045, 0.10), (-0.045, 0.045), (-0.018, 0.012), (-0.018, 0)]
    g = Group(m, at, tilt)
    g.add(prism([(x, y) for x, y in head] + [(-0.014, -long + 0.05), (-0.034, -long + 0.02), (-0.034, -long - 0.04), (0, -long - 0.06), (0.034, -long - 0.04), (0.034, -long + 0.02), (0.014, -long + 0.05)], 0.022, 0.004), coat)


def pincers(m, at, tilt):
    g = Group(m, at, tilt)
    for s in (-1, 1):
        g.add(tube([(s * 0.065, -0.24, 0), (s * 0.055, -0.12, 0), (0, 0, 0.006 * s), (-s * 0.045, 0.05, 0.004 * s), (-s * 0.008, 0.10, 0)], [0.011, 0.013, 0.018, 0.016, 0.009], 6, 3), IRON)
    g.add(rivets([(0, 0, 0.02)], 0.018), BRASS)


# ---- 모형

def gear_heap(m):
    # 벽에 기댄 큰 것, 그 앞에 겹친 중간 것, 바닥에 깔린 작은 것
    gear(m, 0.62, 18, 0.11, OLD, (-0.22, 0.585, 0.22), (76, 8, 0), 5, IRON)
    gear(m, 0.42, 13, 0.10, IRON, (0.44, 0.39, 0.33), (66, -14, 0), 4, BRASS)
    gear(m, 0.34, 12, 0.09, VERD, (-0.30, 0.10, 0.74), (6, 20, 3), 4, IRON)
    gear(m, 0.25, 11, 0.08, OLD, (-0.18, 0.20, 0.68), (-7, 60, 5), 3)
    gear(m, 0.17, 9, 0.07, IRON, (0.26, 0.05, 0.90), (3, 0, 0), 3, BRASS)
    gear(m, 0.21, 10, 0.07, BRASS, (0.60, 0.17, 0.70), (58, 34, 0), 4, IRON)
    gear(m, 0.13, 8, 0.06, BRASS, (-0.66, 0.045, 0.62), (2, 0, -3), 0)
    # 굴대와 쇠고리
    m.add(lathe([(0.03, 0), (0.05, 0.03), (0.05, 0.16), (0.035, 0.18), (0.035, 0.95), (0.05, 0.97), (0.05, 1.05), (0.02, 1.08)], 10, 0, 0.003), RUST, at=(0.76, 0.0, 0.42), tilt=(-19, 0, 12))
    for at in ((0.02, 0.0, 1.02), (0.55, 0.0, 0.98), (-0.62, 0.0, 0.92), (0.80, 0.0, 0.72)):
        m.add(lathe([(0.032, 0), (0.032, 0.03), (0.018, 0.03)], 6, 0.005, 0), RUST, at=at, tilt=(0, random.uniform(0, 60), 0))
    m.add(chain([(-0.72, 0.42, 0.42), (-0.66, 0.20, 0.52), (-0.58, 0.05, 0.60), (-0.40, 0.03, 0.96), (-0.16, 0.03, 1.02)], 0.085, 0.012), IRON)


def crate_stack(m):
    crate(m, (-0.34, 0, 0.44), (0, 4, 0), 0.86, 0.70, 0.76)
    crate(m, (0.50, 0, 0.42), (0, -9, 0), 0.66, 0.52, 0.62, PALE)
    crate(m, (-0.26, 0.73, 0.40), (0, -7, 0), 0.64, 0.50, 0.56, PALE, lid=False)
    # 열린 궤짝에서 넘치는 짚과 부품
    m.add(rock(0.54, 0.14, 0.46, 2), PALE, at=(-0.26, 1.19, 0.40))
    for k in range(170):
        a, far = k * 2.39996, math.sqrt((k + 0.5) / 170)
        straw = leaf(random.uniform(0.14, 0.26), 0.022, random.uniform(-0.8, 1.6), 0.4, 2, 0.4)
        m.add(straw, STRAW, at=(-0.26 + 0.27 * far * math.cos(a), 1.225 + 0.10 * (1 - far * far), 0.40 + 0.23 * far * math.sin(a)), tilt=(random.uniform(-40, 25), random.uniform(0, 360), 0))
    gear(m, 0.21, 10, 0.07, OLD, (-0.36, 1.36, 0.42), (62, 24, 0), 4, IRON)
    m.add(spring(0.075, 4, 0.014, 0.26), IRON, at=(-0.10, 1.24, 0.48), tilt=(18, 0, -24))
    scroll(m, (-0.13, 1.18, 0.28), (-14, 0, -16), 0.58, 0.036)
    # 덮개 천이 작은 궤짝에서 흘러내린다
    drape = cloth(0.62, 1.10, 3, 0.035, (18, 16))
    for v in drape.verts:
        long = -v.co.y
        over = min(long, 0.70)
        wave = v.co.z
        if long < 0.70:
            v.co.y, v.co.z = 0.012 + wave * 0.35, over
        else:
            v.co.y, v.co.z = -(long - 0.70), 0.715 + wave * 0.8
    m.add(drape, CANVAS, at=(0.52, 0.575, 0.075), tilt=(0, -9, 0))
    m.add(rope([(0.17, 0.60, 0.50), (0.30, 0.64, 0.42), (0.55, 0.625, 0.36), (0.80, 0.60, 0.38), (0.88, 0.46, 0.40), (0.87, 0.20, 0.46), (0.84, 0.02, 0.62), (0.70, 0.02, 0.86), (0.48, 0.02, 0.90)], 0.018, 8, 5), HEMP)
    lantern(m, (0.55, 1.155, 0.34), 1.0)
    # 꼬리표
    m.add(chip(0.15, 0.10, 0.006, 0.002, 0), PAGE, at=(-0.40, 0.30, 0.852), tilt=(0, 4, 7))
    m.add(chip(0.11, 0.08, 0.006, 0.002, 0), PLAN, at=(-0.20, 0.95, 0.72), tilt=(0, -7, -6))
    m.add(box(0.06, 0.62, 0.05, 0.008, 0.004, axis=1), IRON, at=(0.02, 0.0, 0.98), tilt=(-10, 0, 14))


def work_bench(m):
    for k in range(3):
        m.add(box(1.92, 0.075, 0.245, 0.014, 0.008, 6), OAK, at=(random.uniform(-0.015, 0.015), 0.80, 0.18 + 0.25 * k))
    for x in (-0.80, 0.80):
        for z in (0.12, 0.64):
            m.add(box(0.12, 0.80, 0.12, 0.016, 0.008, 3, axis=1), DARK, at=(x, 0, z))
        m.add(box(0.44, 0.09, 0.06, 0.010, 0.004), OAK, at=(x, 0.16, 0.38), tilt=(0, 90, 0))
    for z in (0.22, 0.42):
        m.add(box(1.56, 0.035, 0.19, 0.008, 0.005, 3), PALE, at=(0, 0.25, z))
    # 서랍 둘
    m.add(box(1.48, 0.19, 0.05, 0.010, 0.004, 3), DARK, at=(0, 0.61, 0.62))
    for x in (-0.38, 0.36):
        m.add(box(0.62, 0.145, 0.045, 0.012, 0.004), OAK, at=(x, 0.635, 0.655))
        m.add(lathe([(0.012, 0), (0.012, 0.02), (0.032, 0.035), (0.026, 0.055), (0, 0.06)], 10, 0, 0), BRASS, at=(x, 0.71, 0.678), tilt=FLAT)
        m.add(rivets([(x - 0.27, 0.71, 0.680), (x + 0.27, 0.71, 0.680)], 0.012), IRON)
    # 벽의 연장판
    for k in range(5):
        m.add(box(0.345, 1.02 - 0.05 * (k % 2), 0.035, 0.008, 0.005, 3, axis=1), DARK, at=(-0.70 + 0.35 * k, 0.90, 0.045))
    for y in (1.00, 1.72):
        m.add(box(1.82, 0.075, 0.045, 0.010, 0.005, 4), OAK, at=(0, y, 0.075))
        m.add(rivets([(-0.86 + 0.43 * k, y + 0.037, 0.10) for k in range(5)], 0.015), BRASS)
    hammer(m, (-0.66, 1.62, 0.13), (0, 0, 180))
    wrench(m, (-0.42, 1.58, 0.12), (0, 0, 4), 0.34)
    wrench(m, (-0.26, 1.56, 0.12), (0, 0, -3), 0.24, BRASS)
    pincers(m, (-0.04, 1.52, 0.13), (0, 0, 3))
    m.add(rope([((0.115 + 0.010 * math.sin(k * 1.7)) * math.sin(k * 0.62), (0.125 + 0.008 * math.sin(k)) * math.cos(k * 0.62), 0.028 * math.sin(k * 0.21)) for k in range(42)], 0.013, 6, 2), HEMP, at=(0.24, 1.50, 0.15))
    m.add(rivets([(0.24, 1.61, 0.12)], 0.03), IRON)
    m.add(prism([(0, 0), (0.30, 0), (0.30, 0.04), (0.04, 0.04), (0.04, 0.42), (0, 0.42)], 0.014, 0.003), PALE, at=(0.46, 1.24, 0.115), tilt=(0, 0, -2))
    m.add(box(0.30, 0.38, 0.006, 0.001, 0.003, 3), PLAN, at=(0.70, 1.30, 0.115), tilt=(0, 0, 3))
    for r in (0.10, 0.055):
        m.add(hoop(r, 0.004, 0.007, 20, 0), CHALK, at=(0.69, 1.50, 0.120), tilt=FLAT)
    # 죔쇠
    m.add(box(0.20, 0.07, 0.20, 0.014, 0.003), IRON, at=(0.64, 0.875, 0.60))
    for z, w in ((0.52, 0.22), (0.68, 0.22)):
        m.add(box(w, 0.15, 0.055, 0.012, 0.003), IRON, at=(0.64, 0.93, z))
    m.add(lathe([(0.022, 0), (0.022, 0.16), (0.036, 0.17), (0.036, 0.22), (0.02, 0.23)], 10, 0, 0), BRASS, at=(0.64, 0.99, 0.70), tilt=FLAT)
    m.add(tube([(0.52, 0.965, 0.895), (0.76, 1.02, 0.895)], 0.011, 6, 1), IRON)
    # 일하던 자리
    m.add(box(0.46, 0.008, 0.32, 0.002, 0.004, 3), PLAN, at=(-0.18, 0.878, 0.46), tilt=(0, 12, 0))
    m.add(hoop(0.085, 0.005, 0.008, 20, 0), CHALK, at=(-0.20, 0.888, 0.46))
    scroll(m, (-0.42, 0.915, 0.62), (0, 0, -84), 0.44, 0.034)
    gear(m, 0.115, 9, 0.045, BRASS, (0.02, 0.915, 0.50), (0, 0, 0), 4, IRON)
    gear(m, 0.075, 8, 0.035, IRON, (0.17, 0.90, 0.64), (0, 10, 0), 0)
    jar(m, (-0.62, 0.875, 0.26), 0.24, 0.075, JAR)
    jar(m, (-0.78, 0.875, 0.32), 0.17, 0.060, AMBER, DARK)
    m.add(lathe([(0.055, 0), (0.062, 0.12), (0.050, 0.12), (0.046, 0.05), (0, 0.05)], 12, 0, 0.001), COPPER, at=(-0.46, 0.875, 0.22))
    for k in range(4):
        m.add(tube([(0, 0, 0), (0, 0.24, 0)], [0.011, 0.007], 5, 1), (PALE, IRON, BRASS, OAK)[k], at=(-0.46, 0.90, 0.22), tilt=(random.uniform(-14, 14), 0, random.uniform(-14, 14)))
    m.add(anvil(), IRON, at=(0.30, 0.878, 0.30), size=1.25)
    # 선반 밑
    m.add(lathe([(0.13, 0), (0.17, 0.26), (0.18, 0.27), (0.16, 0.27), (0.14, 0.10), (0, 0.10)], 14, 0, 0.004), RUST, at=(0.42, 0.285, 0.36))
    m.add(box(0.44, 0.24, 0.30, 0.014, 0.006), PALE, at=(-0.36, 0.285, 0.34), tilt=(0, 8, 0))
    m.add(cloth(0.30, 0.44, 2, 0.03, (10, 8)), RAG, at=(-0.80, 0.885, 0.80), tilt=(0, 6, 0))


def anvil():
    """작은 모루. 앞뒤가 뾰족한 받침이다."""
    return prism([(-0.09, 0), (0.09, 0), (0.05, 0.05), (0.05, 0.08), (0.17, 0.12), (0.17, 0.15), (-0.12, 0.15), (-0.12, 0.10), (-0.05, 0.07), (-0.05, 0.05)], 0.11, 0.010)


def pipe_cluster(m):
    # 모두 벽에서 나와 벽으로 들어가므로 위로 이어 걸 수 있다.
    pipe(m, [(-0.38, 0.16, -0.02), (-0.38, 0.16, 0.26), (-0.38, 2.78, 0.26), (-0.38, 2.78, -0.02)], 0.115, COPPER, 0.22, 14)
    pipe(m, [(-0.08, 0.34, -0.02), (-0.08, 0.34, 0.18), (-0.08, 1.58, 0.18), (0.22, 1.86, 0.18), (0.22, 2.62, 0.18), (0.22, 2.62, -0.02)], 0.070, GREEN, 0.16)
    pipe(m, [(0.44, 0.24, -0.02), (0.44, 0.24, 0.20), (0.44, 1.18, 0.20), (0.12, 1.18, 0.34), (-0.38, 1.18, 0.34)], 0.052, OLD, 0.13)
    pipe(m, [(0.44, 1.18, 0.20), (0.44, 2.30, 0.20), (0.62, 2.46, 0.20), (0.62, 2.46, -0.02)], 0.045, IRON, 0.12, 10)
    for y in (0.50, 1.02, 1.95, 2.52):
        flange(m, (-0.38, y, 0.26), "y", 0.115, OLD if y != 1.95 else IRON, 8)
    flange(m, (-0.38, 0.16, 0.03), "z", 0.115, IRON, 8)
    flange(m, (-0.38, 2.78, 0.03), "z", 0.115, IRON, 8)
    for at, axis, r in (((-0.08, 0.62, 0.18), "y", 0.07), ((-0.08, 1.40, 0.18), "y", 0.07), ((0.22, 2.08, 0.18), "y", 0.07), ((-0.08, 0.34, 0.025), "z", 0.07), ((0.22, 2.62, 0.025), "z", 0.07), ((0.44, 0.24, 0.025), "z", 0.052), ((0.44, 1.42, 0.20), "y", 0.045), ((0.62, 2.46, 0.025), "z", 0.045)):
        flange(m, at, axis, r, BRASS, 5, 0.04)
    # 갈래목
    m.add(lathe([(0.075, -0.09), (0.085, -0.07), (0.085, 0.07), (0.075, 0.09)], 12, 0, 0.002), BRASS, at=(0.44, 1.18, 0.20))
    m.add(lathe([(0.145, -0.10), (0.155, -0.08), (0.155, 0.08), (0.145, 0.10)], 16, 0, 0.002), BRASS, at=(-0.38, 1.18, 0.26))
    # 벽을 붙드는 띠쇠
    for y in (0.78, 2.28):
        m.add(box(0.94, 0.07, 0.03, 0.007, 0.003, 3), IRON, at=(-0.04, y, 0.045))
        m.add(hoop(0.118, 0.06, 0.016, 18, 0.001), IRON, at=(-0.38, y + 0.035, 0.26))
        m.add(rivets([(-0.17, y + 0.035, 0.06), (0.10, y + 0.035, 0.06), (0.34, y + 0.035, 0.06)], 0.018), BRASS)
    dial(m, 0.115, (-0.38, 1.56, 0.42), ((0.72, 60, 0.07),), 8)
    m.add(lathe([(0.04, 0), (0.04, 0.10)], 10, 0, 0), BRASS, at=(-0.38, 1.56, 0.34), tilt=FLAT)
    # 작은 돌림쇠
    m.add(lathe([(0.055, -0.07), (0.075, -0.04), (0.075, 0.04), (0.055, 0.07)], 10, 0.005, 0), BRASS, at=(0.44, 1.78, 0.20))
    m.add(tube([(0.44, 1.78, 0.22), (0.44, 1.78, 0.36)], 0.018, 7, 1), IRON)
    w = Group(m, (0.44, 1.78, 0.35), FLAT)
    w.add(hoop(0.095, 0.026, 0.024, 18, 0.001), NAVY)
    for k in range(3):
        w.add(chip(0.20, 0.018, 0.022), NAVY, tilt=(0, 60 * k, 0))
    w.add(lathe([(0.03, -0.01), (0.03, 0.03), (0, 0.035)], 8, 0, 0), BRASS)
    m.add(rope([(-0.10, 1.02, 0.262), (-0.02, 1.06, 0.215), (-0.04, 1.10, 0.10), (-0.14, 1.07, 0.12), (-0.16, 1.02, 0.22), (-0.08, 0.97, 0.264), (-0.03, 0.84, 0.275)], 0.014, 7, 5), HEMP)


def steam_boiler(m):
    z = 0.60
    for x in (-0.33, 0.33):
        for d in (-0.28, 0.30):
            m.add(lathe([(0.09, 0), (0.06, 0.04), (0.05, 0.12), (0.08, 0.20)], 8, 0.005, 0.003), IRON, at=(x, 0, z + d))
    m.add(lathe([(0.42, 0.13), (0.50, 0.16), (0.505, 0.58), (0.49, 0.60)], 28, 0, 0.003), IRON, at=(0, 0, z))
    m.add(lathe([(0.47, 0.58), (0.475, 1.55), (0.44, 1.70), (0.34, 1.83), (0.20, 1.90), (0.15, 1.91)], 28, 0, 0.003), GREEN, at=(0, 0, z))
    for y, r in ((0.60, 0.488), (1.07, 0.476), (1.53, 0.474)):
        m.add(hoop(r, 0.085, 0.022, 28, 0.002), COPPER, at=(0, y, z))
        spots = [(r + 0.021, math.tau * (k + 0.5) / 18) for k in range(18)]
        m.add(rivets([(s * math.sin(a), y, z + s * math.cos(a)) for s, a in spots if math.cos(a) > -0.4], 0.016, [(math.sin(a), 0, math.cos(a)) for s, a in spots if math.cos(a) > -0.4]), BRASS)
    # 세로 이음매
    for turn in (-52, 58):
        a = math.radians(turn)
        m.add(box(0.07, 0.90, 0.016, 0.004, 0.001, 3, axis=1), GREEN, at=(0.480 * math.sin(a), 0.62, z + 0.480 * math.cos(a)), tilt=(0, turn, 0))
        m.add(rivets([(0.490 * math.sin(a), 0.72 + 0.10 * k, z + 0.490 * math.cos(a)) for k in range(8) if k != 3], 0.012, (math.sin(a), 0, math.cos(a))), BRASS)
    # 아궁이
    arch = [(-0.21, 0), (0.21, 0), (0.21, 0.19)] + [(0.21 * math.cos(t), 0.19 + 0.13 * math.sin(t)) for t in (math.pi * k / 8 for k in range(1, 8))] + [(-0.21, 0.19)]
    m.add(prism([(x * 1.18, y * 1.14 - 0.02) for x, y in arch], 0.07, 0.012), RUST, at=(0, 0.20, z + 0.49))
    m.add(prism([(x * 0.86, y * 0.82 + 0.03) for x, y in arch], 0.03, 0), FIRE, at=(0, 0.20, z + 0.515))
    for k in range(6):
        x = -0.155 + 0.062 * k
        m.add(box(0.024, 0.31 - abs(x) * 0.5, 0.026, 0.005, 0.001, axis=1), IRON, at=(x, 0.205, z + 0.535))
    m.add(box(0.40, 0.032, 0.03, 0.006, 0.002), IRON, at=(0, 0.33, z + 0.545))
    m.add(box(0.05, 0.05, 0.03, 0.005, 0), BRASS, at=(0.15, 0.32, z + 0.56), size=1.2)
    m.add(box(0.50, 0.035, 0.10, 0.008, 0.003), IRON, at=(0, 0.165, z + 0.52))
    # 압력계와 물높이 대롱
    m.add(lathe([(0.045, 0), (0.045, 0.09)], 10, 0, 0), BRASS, at=(0, 1.30, z + 0.45), tilt=FLAT)
    dial(m, 0.135, (0, 1.30, z + 0.52), ((0.70, 48, 0.06),), 10)
    for y in (0.78, 1.42):
        m.add(lathe([(0.03, 0), (0.03, 0.09), (0.04, 0.095), (0.04, 0.14), (0, 0.145)], 8, 0.004, 0), BRASS, at=(0.245, y, z + 0.40), tilt=(90, 31, 0))
    m.add(tube([(0.307, 0.78, z + 0.503), (0.307, 1.42, z + 0.503)], 0.022, 8, 1), JAR)
    # 굴뚝과 안전판
    pipe(m, [(-0.02, 1.86, z - 0.02), (-0.02, 2.62, z - 0.02), (-0.02, 2.62, -0.02)], 0.125, IRON, 0.24, 14)
    m.add(lathe([(0.20, 0), (0.20, 0.05), (0.15, 0.09)], 18, 0.006, 0.002), COPPER, at=(-0.02, 1.89, z - 0.02))
    flange(m, (-0.02, 2.20, z - 0.02), "y", 0.125, RUST, 8)
    flange(m, (-0.02, 2.62, 0.03), "z", 0.125, RUST, 8)
    m.add(lathe([(0.05, 0), (0.05, 0.10), (0.075, 0.11), (0.075, 0.14), (0.045, 0.15), (0.05, 0.25), (0.028, 0.29), (0, 0.29)], 10, 0, 0.001), BRASS, at=(0.26, 1.72, z + 0.18), tilt=(14, 0, -18))
    m.add(tube([(0.29, 1.93, z + 0.23), (0.47, 1.97, z + 0.25)], [0.010, 0.014], 6, 1), IRON)
    m.add(lathe([(0.035, 0), (0.035, 0.07)], 10, 0.006, 0), IRON, at=(0.46, 1.90, z + 0.25))
    # 옆으로 나가는 관
    pipe(m, [(0.42, 1.18, z), (0.62, 1.18, z), (0.62, 0.42, z), (0.62, 0.42, -0.02)], 0.055, COPPER, 0.13)
    flange(m, (0.49, 1.18, z), "x", 0.055, BRASS, 5)
    flange(m, (0.62, 0.74, z), "y", 0.055, BRASS, 5)
    pipe(m, [(-0.42, 0.95, z), (-0.60, 0.95, z), (-0.60, 1.88, z - 0.10), (-0.60, 1.88, -0.02)], 0.042, OLD, 0.12, 10)
    flange(m, (-0.485, 0.95, z), "x", 0.042, BRASS, 5, 0.035)
    flange(m, (-0.60, 1.40, z - 0.05), "y", 0.042, IRON, 5, 0.035)
    for k in range(12):
        s = random.uniform(0.07, 0.16)
        m.add(rock(s, s * 0.8, s, 2, 9), COAL, at=(random.uniform(-0.38, 0.40), 0, random.uniform(0.98, 1.12)), tilt=(0, 40 * k, 0))


def spring_coils(m):
    # 눌러 뛰는 발판으로 보이지 않게 모두 기대거나 눕힌다. 철사는 멀리서도 굵기가 보이게 두껍다.
    m.add(box(1.40, 0.10, 0.56, 0.016, 0.006, 4), DARK, at=(0, 0, 0.36))
    m.add(box(1.46, 0.34, 0.05, 0.014, 0.006, 4), OAK, at=(0, 0, 0.63))
    m.add(box(1.46, 0.64, 0.05, 0.014, 0.006, 4), PALE, at=(0, 0, 0.08))
    for x in (-0.71, 0.71):
        m.add(box(0.54, 0.40, 0.05, 0.014, 0.006, 3), OAK, at=(x, 0, 0.36), tilt=(0, 90, 0))
        for z in (0.09, 0.63):
            m.add(box(0.09, 0.44, 0.09, 0.012, 0.004, axis=1), IRON, at=(x, 0, z))
    big = Group(m, (-0.40, 0.09, 0.40), (-9, 0, 10))
    big.add(spring(0.17, 5, 0.040, 0.84, 8, 12), COPPER)
    big.add(lathe([(0.10, 0), (0.22, 0.005), (0.22, 0.045), (0.07, 0.06), (0.06, 0.10), (0, 0.10)], 18, 0.005, 0.002), BRASS, at=(0, 0.83, 0))
    thin = Group(m, (0.00, 0.09, 0.36), (-6, 20, -8))
    thin.add(spring(0.12, 6, 0.028, 0.66, 7, 12), IRON)
    thin.add(lathe([(0.15, 0), (0.15, 0.04), (0, 0.04)], 14, 0.005, 0.001), OLD, at=(0, 0.65, 0))
    # 태엽: 통 안의 납작한 소용돌이
    coil = Group(m, (0.42, 0.10, 0.42), (-10, -8, -6))
    for k in range(4):
        coil.add(hoop(0.06 + 0.048 * k, 0.10, 0.016, 20, 0.001), BRASS if k % 2 else OLD, at=(0, 0.28, 0.02), tilt=(90, 0, 0))
    coil.add(hoop(0.265, 0.16, 0.030, 24, 0.002), GREEN, at=(0, 0.28, 0), tilt=(90, 0, 0))
    coil.add(lathe([(0.265, 0), (0, 0)], 24, 0, 0), IRON, at=(0, 0.28, -0.06), tilt=FLAT)
    coil.add(lathe([(0.045, -0.05), (0.045, 0.10), (0, 0.105)], 8, 0.004, 0), IRON, at=(0, 0.28, 0), tilt=FLAT)
    # 앞에 굴러 나온 것
    lying = Group(m, (-0.42, 0.135, 0.88), (0, -12, -90))
    lying.add(spring(0.10, 5, 0.032, 0.56, 8, 12), IRON, tilt=(0, 40, 0))
    m.add(chip(0.22, 0.13, 0.010, 0.002, 0), PAGE, at=(0.02, 0.13, 0.662), tilt=(0, 0, -3))


# 등불의 가운데. clock.rs가 이 자리에 빛을 겹친다: LampPost (0.42, 1.87, 0.34), HangingChains (0.30, -1.33, 0), CrateStack (0.55, 0.82, 0.34)
def lamp_post(m):
    z = 0.34
    m.add(hexed([(0.24, 0), (0.24, 0.07), (0.20, 0.11), (0, 0.11)], 8, 0.014, 0.005), IRON, at=(0, 0, z))
    m.add(lathe(rounded([(0.17, 0.10), (0.15, 0.18), (0.10, 0.26), (0.085, 0.42), (0.10, 0.50), (0.07, 0.56)], 3), 14, 0, 0.003), GREEN, at=(0, 0, z))
    m.add(hoop(0.098, 0.05, 0.022, 16, 0.002), BRASS, at=(0, 0.49, z))
    m.add(lathe([(0.052, 0.52), (0.044, 1.30), (0.040, 2.30)], 10, 0, 0.003), IRON, at=(0, 0, z))
    for y in (0.62, 1.10, 1.72, 2.12):
        m.add(lathe([(0.045, -0.035), (0.072, -0.015), (0.072, 0.015), (0.045, 0.035)], 12, 0, 0.001), BRASS, at=(0, y, z))
    # 갈고리처럼 휜 팔과 받침 덩굴쇠
    m.add(tube([(0, 2.22, z), (0.02, 2.44, z), (0.16, 2.58, z), (0.34, 2.54, z), (0.42, 2.38, z), (0.42, 2.27, z)], [0.036, 0.032, 0.028, 0.026, 0.022], 9, 5), IRON)
    m.add(tube([(0.03, 2.02, z), (0.15, 2.10, z), (0.20, 2.26, z), (0.13, 2.36, z), (0.07, 2.30, z), (0.10, 2.24, z)], [0.018, 0.016, 0.010], 7, 5), BRASS)
    gear(m, 0.115, 9, 0.045, OLD, (0, 2.40, z), (90, 0, 0), 4, BRASS)
    lantern(m, (0.42, 2.30, z), 1.3)
    # 곁에 건 것: 꼬리표, 걸레, 사다리 발판
    m.add(tube([(-0.16, 1.62, z), (0.16, 1.62, z)], 0.017, 7, 1), IRON)
    for x in (-0.17, 0.17):
        m.add(lathe([(0.026, -0.02), (0.026, 0.02)], 8, 0.006, 0), BRASS, at=(x, 1.62, z), tilt=SIDE)
    m.add(cloth(0.17, 0.42, 2, 0.022, (8, 8)), RAG, at=(-0.115, 1.635, z + 0.028), tilt=(0, 8, 0))
    m.add(box(0.27, 0.20, 0.022, 0.006, 0.003), DARK, at=(0, 1.18, z + 0.065))
    m.add(chip(0.23, 0.16, 0.010, 0.003, 0.001), PAGE, at=(0, 1.20, z + 0.078))
    for k in range(3):
        m.add(box((0.17, 0.13, 0.15)[k], 0.012, 0.004, 0.001, 0), INK, at=(-0.01, 1.315 - 0.042 * k, z + 0.084))
    # 벽에 묶는 쇠
    m.add(tube([(0, 0.86, z), (0, 0.86, -0.01)], 0.020, 7, 1), IRON)
    flange(m, (0, 0.86, 0.02), "z", 0.03, RUST, 4, 0.03)
    m.add(lathe([(0.10, 0), (0.115, 0.14), (0.10, 0.14), (0.085, 0.05), (0, 0.05)], 12, 0, 0.003), RUST, at=(-0.26, 0, z + 0.20))


def cable_spool(m):
    def spool(g, r, wide, core, wound):
        for s in (-1, 1):
            y = s * wide / 2
            # 널 여럿을 둥글게 자른 원판
            slats = 6
            for k in range(slats):
                a, b = (-r + 2 * r * (k + e) / slats for e in (0.02, 0.98))
                outline = [(math.sqrt(max(0, r * r - x * x)), x) for x in (a, a + (b - a) / 3, b - (b - a) / 3, b)]
                g.add(prism(outline + [(-x, z) for x, z in reversed(outline)], 0.05, 0.007), OAK if k % 2 else PALE, at=(0, y, 0), tilt=FLAT)
            for x in (-0.45, 0.45):
                g.add(box(0.085, 0.024, r * 1.62, 0.006, 0.003, 3, axis=2), DARK, at=(x * r, y + s * 0.037 - 0.012, 0))
                g.add(rivets([(x * r, y + s * 0.05, z * r) for z in (-0.6, -0.2, 0.2, 0.6)], 0.014, (0, s, 0)), IRON)
            g.add(hoop(r - 0.004, 0.034, 0.012, 28, 0.001), IRON, at=(0, y, 0))
            g.add(lathe([(r * 0.24, -0.04), (r * 0.24, 0.04), (r * 0.10, 0.045), (r * 0.10, 0.0), (0, 0.0)], 14, 0.004, 0), IRON, at=(0, y, 0), tilt=(0 if s > 0 else 180, 0, 0))
        turns = 7
        profile = []
        for k in range(turns):
            y = (-0.5 + (k + 0.5) / turns) * (wide - 0.05)
            half = (wide - 0.05) / turns / 2
            profile += [(core - half * 0.7, y - half), (core, y - half * 0.4), (core, y + half * 0.4)]
        wind = lathe(profile + [(core - 0.02, (wide - 0.05) / 2)], 26, 0, 0.004)
        if wound is HEMP:
            grain, _, _ = layers(wind)
            for v in wind.verts:
                a = math.atan2(v.co.z, v.co.x)
                v[grain] = (a * core, 0.62 + 0.38 * math.cos(a * 26), 0)
        g.add(wind, wound)

    spool(Group(m, (-0.20, 0.50, 0.50), (80, 33, 0)), 0.48, 0.46, 0.36, COPPER)
    spool(Group(m, (0.60, 0.185, 0.56), (0, 25, 0)), 0.32, 0.32, 0.235, HEMP)
    # 풀려 나온 전선과 쐐기
    m.add(tube([(0.20, 0.44, 0.44), (0.27, 0.22, 0.52), (0.22, 0.04, 0.76), (0.04, 0.025, 0.98), (-0.26, 0.025, 1.02), (-0.44, 0.025, 0.90), (-0.36, 0.028, 0.78), (-0.12, 0.030, 0.84), (0.02, 0.028, 1.06), (0.26, 0.022, 1.08)], 0.020, 8, 6), COPPER)
    m.add(rope([(0.60, 0.20, 0.79), (0.74, 0.10, 0.86), (0.76, 0.02, 0.94), (0.58, 0.02, 1.04), (0.44, 0.02, 0.96)], 0.020, 8, 6), HEMP)
    for x, t in ((-0.56, 0), (0.24, 180)):
        m.add(prism([(-0.10, 0), (0.09, 0), (-0.10, 0.12)], 0.11, 0.008), PALE, at=(x, 0, 0.50), tilt=(0, t, 0))
    wrench(m, (0.60, 0.395, 0.52), (90, 40, 0), 0.26)
    jar(m, (0.72, 0.375, 0.42), 0.17, 0.05, AMBER, DARK)


def oil_cans(m):
    # 대롱이 긴 기름통
    m.add(lathe([(0.17, 0), (0.175, 0.02), (0.165, 0.05), (0.09, 0.27), (0.075, 0.30), (0.06, 0.33), (0, 0.33)], 18, 0, 0.002), COPPER, at=(-0.20, 0, 0.02))
    m.add(hoop(0.160, 0.028, 0.012, 18, 0.001), BRASS, at=(-0.20, 0.055, 0.02))
    m.add(lathe([(0.050, 0.31), (0.055, 0.35), (0.030, 0.37)], 10, 0, 0), BRASS, at=(-0.20, 0, 0.02))
    m.add(tube([(-0.20, 0.35, 0.02), (-0.24, 0.46, 0.06), (-0.36, 0.58, 0.16), (-0.44, 0.60, 0.22)], [0.024, 0.017, 0.008], 8, 4), BRASS)
    m.add(tube([(-0.12, 0.29, -0.03), (0.02, 0.31, -0.10), (0.05, 0.18, -0.12), (-0.05, 0.06, -0.06)], 0.013, 7, 4), IRON)
    # 네모난 통
    m.add(box(0.30, 0.36, 0.19, 0.030, 0.006, 3), NAVY, at=(0.20, 0, -0.06), tilt=(0, -14, 0))
    for y in (0.05, 0.29):
        m.add(box(0.306, 0.020, 0.196, 0.006, 0.002), OLD, at=(0.20, y, -0.06), tilt=(0, -14, 0))
    m.add(chip(0.17, 0.13, 0.008, 0.002, 0), PAGE, at=(0.178, 0.12, 0.040), tilt=(0, -14, 0))
    gear(m, 0.045, 8, 0.008, INK, (0.176, 0.185, 0.048), (90, -14, 0), 0)
    m.add(lathe([(0.034, 0), (0.034, 0.05), (0.042, 0.052), (0.042, 0.08), (0, 0.085)], 10, 0, 0), BRASS, at=(0.27, 0.35, -0.045))
    m.add(tube([(0.06, 0.35, -0.095), (0.07, 0.42, -0.09), (0.18, 0.425, -0.065), (0.20, 0.35, -0.06)], 0.011, 6, 4), IRON)
    # 받침 접시의 깔때기, 작은 급유기, 걸레
    m.add(lathe([(0.15, 0), (0.17, 0.035), (0.16, 0.035), (0.14, 0.014), (0, 0.014)], 18, 0, 0.002), RUST, at=(0.02, 0, 0.24))
    m.add(lathe([(0.115, 0.018), (0.108, 0.030), (0.030, 0.15), (0.018, 0.26), (0.012, 0.26)], 14, 0, 0.001), OLD, at=(0.02, 0, 0.24), tilt=(3, 0, 5))
    m.add(lathe([(0.075, 0), (0.08, 0.03), (0.060, 0.11), (0.025, 0.13), (0.018, 0.16), (0.006, 0.27)], 12, 0, 0.001), GREEN, at=(0.30, 0, 0.20))
    rag = cloth(0.26, 0.26, 2, 0.022, (10, 10))
    for v in rag.verts:
        v.co.z += 0.02 * math.sin(v.co.y * 24)
    m.add(rag, RAG, at=(-0.16, 0.045, 0.22), tilt=(-84, 25, 0))
    m.add(lathe([(0.022, 0), (0.022, 0.02), (0.012, 0.02)], 6, 0.004, 0), IRON, at=(0.18, 0, 0.34))


def hanging_chains(m):
    # 앞뒤로 긴 들보라서 천장에도 벽의 까치발로도 쓴다.
    m.add(box(0.15, 0.13, 0.74, 0.016, 0.006, 3, axis=2), DARK, at=(0, -0.13, 0))
    for z in (-0.24, 0.24):
        m.add(box(0.17, 0.15, 0.055, 0.008, 0.002), IRON, at=(0, -0.14, z))
    m.add(box(0.74, 0.09, 0.10, 0.012, 0.005, 3), OAK, at=(0, -0.21, 0))
    m.add(rivets([(-0.30, -0.165, 0.052), (0, -0.165, 0.052), (0.30, -0.165, 0.052)], 0.018), BRASS)
    # 도르래
    m.add(chain([(-0.18, -0.21, 0), (-0.18, -0.50, 0)], 0.10, 0.017), IRON)
    for z in (-0.045, 0.045):
        m.add(prism([(-0.07, 0), (0.07, 0), (0.09, -0.16), (0.045, -0.29), (-0.045, -0.29), (-0.09, -0.16)], 0.022, 0.006), OAK, at=(-0.18, -0.48, z))
    m.add(lathe([(0.12, -0.028), (0.135, -0.028), (0.10, -0.008), (0.10, 0.008), (0.135, 0.028), (0.12, 0.028)], 20, 0, 0.001), BRASS, at=(-0.18, -0.64, 0), tilt=FLAT)
    m.add(lathe([(0.025, -0.075), (0.025, 0.075)], 8, 0.005, 0), IRON, at=(-0.18, -0.64, 0), tilt=FLAT)
    # 밧줄에 매단 추 둘
    m.add(rope([(-0.29, -1.30, 0), (-0.295, -1.0, 0), (-0.29, -0.66, 0), (-0.255, -0.555, 0), (-0.18, -0.52, 0), (-0.105, -0.555, 0), (-0.07, -0.66, 0), (-0.065, -0.84, 0), (-0.07, -0.96, 0)], 0.022, 8, 6), HEMP)
    for x, y, s, coat in ((-0.29, -1.30, 1.15, OLD), (-0.07, -0.96, 0.85, COPPER)):
        m.add(hoop(0.026 * s, 0.014, 0.012, 12, 0), IRON, at=(x, y - 0.02 * s, 0), tilt=FLAT)
        m.add(lathe([(0, -0.40 * s), (0.055 * s, -0.385 * s), (0.10 * s, -0.33 * s), (0.105 * s, -0.12 * s), (0.08 * s, -0.08 * s), (0.03 * s, -0.045 * s), (0, -0.045 * s)], 16, 0, 0.002), coat, at=(x, y, 0))
        for d in (-0.15, -0.28):
            m.add(hoop(0.104 * s, 0.022 * s, 0.010, 16, 0.001), BRASS, at=(x, y + d * s, 0))
    # 사슬 끝의 등과 늘어진 사슬
    m.add(chain([(0.30, -0.20, 0), (0.30, -0.87, 0)], 0.105, 0.017), IRON)
    lantern(m, (0.30, -0.87, 0), 1.4)
    m.add(chain([(0.30, -0.22, 0.03), (0.22, -0.44, 0.05), (0.10, -0.54, 0.06), (-0.01, -0.42, 0.05), (-0.04, -0.22, 0.04)], 0.095, 0.015), OLD)


def valve_wheel(m):
    # 벽 어디에나 거는 가로 관. 바닥에 닿지 않는다.
    pipe(m, [(-0.62, 0.30, -0.02), (-0.62, 0.30, 0.20), (0.62, 0.30, 0.20), (0.62, 0.62, 0.20), (0.62, 0.62, -0.02)], 0.075, COPPER, 0.17, 14)
    flange(m, (-0.62, 0.30, 0.025), "z", 0.075, IRON, 6)
    flange(m, (0.62, 0.62, 0.025), "z", 0.075, IRON, 6)
    for x in (-0.36, -0.175, 0.175, 0.38):
        flange(m, (x, 0.30, 0.20), "x", 0.075, OLD if abs(x) < 0.3 else BRASS, 6)
    # 판막 몸통과 바퀴 손잡이
    m.add(lathe(rounded([(0.085, -0.17), (0.13, -0.11), (0.155, 0), (0.13, 0.11), (0.085, 0.17)], 3), 16, 0, 0.002), GREEN, at=(0, 0.30, 0.20), tilt=SIDE)
    m.add(lathe([(0.10, 0), (0.10, 0.05), (0.075, 0.07), (0.06, 0.15), (0.075, 0.16), (0.075, 0.19), (0.030, 0.20), (0.022, 0.30)], 14, 0, 0.001), BRASS, at=(0, 0.30, 0.30), tilt=FLAT)
    w = Group(m, (0, 0.30, 0.545), (90, 0, 12))
    ring = tube([(0.25 * math.cos(math.tau * k / 28), 0, 0.25 * math.sin(math.tau * k / 28)) for k in range(29)], 0.027, 9, 1)
    w.add(ring, NAVY)
    for k in range(5):
        a = math.tau * k / 5
        w.add(tube([(0.03 * math.cos(a), 0.02, 0.03 * math.sin(a)), (0.14 * math.cos(a + 0.12), -0.012, 0.14 * math.sin(a + 0.12)), (0.25 * math.cos(a), 0, 0.25 * math.sin(a))], [0.024, 0.016, 0.020], 7, 4), NAVY)
        w.add(lathe([(0.034, -0.012), (0.036, 0), (0.034, 0.012)], 8, 0, 0), IRON, at=(0.262 * math.cos(a + 0.6), 0, 0.262 * math.sin(a + 0.6)))
    w.add(lathe([(0.055, -0.03), (0.06, 0.02), (0.04, 0.04), (0.022, 0.045), (0.022, 0.07), (0, 0.075)], 10, 0, 0), BRASS)
    # 압력계
    m.add(tube([(-0.27, 0.36, 0.20), (-0.27, 0.62, 0.20)], 0.024, 8, 1), BRASS)
    m.add(lathe([(0.12, -0.05), (0.125, 0.0), (0.12, 0.03)], 18, 0, 0), IRON, at=(-0.27, 0.70, 0.20), tilt=FLAT)
    dial(m, 0.125, (-0.27, 0.70, 0.235), ((0.72, -40, 0.06),), 10)
    # 물방울 꼭지와 띠쇠, 이름표
    pipe(m, [(0.30, 0.26, 0.20), (0.30, 0.10, 0.20), (0.30, 0.10, 0.31), (0.30, 0.02, 0.31)], 0.024, BRASS, 0.05, 8)
    m.add(box(0.11, 0.022, 0.022, 0.006, 0), IRON, at=(0.30, 0.145, 0.20))
    for x in (-0.47, 0.49):
        m.add(box(0.06, 0.34, 0.025, 0.006, 0.002, axis=1), IRON, at=(x, 0.13, 0.015))
        m.add(hoop(0.076, 0.05, 0.014, 16, 0.001), IRON, at=(x, 0.30, 0.20), tilt=SIDE)
        m.add(box(0.045, 0.05, 0.14, 0.006, 0.002), IRON, at=(x, 0.20, 0.09))
    m.add(box(0.20, 0.10, 0.014, 0.005, 0.001), OLD, at=(0.02, 0.60, 0.018))
    m.add(rivets([(-0.06, 0.65, 0.025), (0.10, 0.65, 0.025)], 0.009), IRON)


def drawing_easel(m):
    lean = -13
    for x, t in ((-0.44, -5), (0.44, 5)):
        m.add(box(0.062, 1.72, 0.045, 0.009, 0.005, 5, axis=1), OAK, at=(x, 0, 0.62), tilt=(lean, 0, t))
        m.add(lathe([(0.028, 0), (0.024, 0.05)], 8, 0.004, 0), IRON, at=(x, -0.004, 0.62), tilt=(lean, 0, t))
    m.add(box(0.058, 1.60, 0.040, 0.009, 0.005, 4, axis=1), DARK, at=(0, 0, 0.10), tilt=(4, 0, 0))
    m.add(box(1.02, 0.075, 0.13, 0.011, 0.005, 4), DARK, at=(0, 0.60, 0.53), tilt=(lean, 0, 0))
    b = Group(m, (0, 0.68, 0.505), (lean, 0, 1.5))
    b.add(box(1.10, 0.80, 0.032, 0.009, 0.004, 4), PALE)
    for x in (-0.545, 0.545):
        b.add(box(0.05, 0.84, 0.05, 0.009, 0.003, 3, axis=1), DARK, at=(x, -0.02, 0))
    # 청사진. 흰 줄은 종이 위에 얇게 띄운다.
    b.add(box(0.94, 0.66, 0.006, 0.001, 0.003, 6), PLAN, at=(-0.03, 0.08, 0.022))
    z = 0.030
    for r in (0.21, 0.165, 0.055):
        b.add(hoop(r, 0.006, 0.009, 30, 0), CHALK, at=(-0.20, 0.42, z), tilt=FLAT)
    for k in range(14):
        a = math.tau * k / 14
        b.add(chip(0.045, 0.028, 0.005, 0, 0), CHALK, at=(-0.20 + 0.235 * math.cos(a) + 0.014 * math.sin(a), 0.42 + 0.235 * math.sin(a) - 0.014 * math.cos(a), z), tilt=(0, 0, math.degrees(a)))
    for k in range(3):
        b.add(chip(0.33, 0.007, 0.005, 0, 0), CHALK, at=(-0.20 + 0.0035 * math.sin(math.radians(60 * k + 10)), 0.417, z), tilt=(0, 0, 60 * k + 10))
    b.add(hoop(0.10, 0.006, 0.008, 22, 0), CHALK, at=(0.20, 0.55, z), tilt=FLAT)
    b.add(hoop(0.03, 0.006, 0.008, 14, 0), CHALK, at=(0.20, 0.55, z), tilt=FLAT)
    for w, x, y in ((0.30, 0.22, 0.38), (0.24, 0.19, 0.335), (0.27, 0.205, 0.29), (0.78, -0.03, 0.13), (0.14, 0.14, 0.245)):
        b.add(chip(w, 0.007, 0.005, 0, 0), CHALK, at=(x, y, z))
    b.add(box(0.27, 0.34, 0.005, 0.001, 0.004, 4), PAGE, at=(0.39, -0.02, 0.034), tilt=(4, 0, -7))
    for k in range(4):
        b.add(box((0.16, 0.19, 0.12, 0.17)[k], 0.010, 0.004, 0, 0), INK, at=(0.385 + 0.006 * k, 0.23 - 0.055 * k, 0.046 - 0.004 * k), tilt=(4, 0, -7))
    b.add(rivets([(-0.47, 0.71, 0.026), (0.41, 0.71, 0.026), (-0.47, 0.11, 0.026), (0.40, 0.28, 0.038)], 0.017), BRASS)
    # 자와 삼각자, 붓통
    b.add(chip(0.98, 0.050, 0.016, 0.003, 0.001), OAK, at=(-0.02, 0.185, 0.040), tilt=(0, 0, 9))
    m.add(prism([(0, 0), (0.24, 0), (0, 0.24)], 0.012, 0.003), OLD, at=(-0.38, 0.672, 0.585), tilt=(lean, 0, 0))
    m.add(lathe([(0.045, 0), (0.05, 0.10), (0.04, 0.10), (0.036, 0.03), (0, 0.03)], 12, 0, 0.001), COPPER, at=(0.42, 0.670, 0.56))
    for k in range(4):
        m.add(tube([(0, 0, 0), (0, 0.19 + 0.03 * k, 0)], [0.009, 0.006], 5, 1), (PALE, NAVY, OAK, BRASS)[k], at=(0.42, 0.70, 0.56), tilt=(random.uniform(-12, 12), 0, -18 + 12 * k))
    # 도면 바구니
    m.add(lathe([(0.15, 0), (0.18, 0.02), (0.20, 0.36), (0.215, 0.38), (0.19, 0.38), (0.165, 0.16), (0, 0.16)], 14, 0, 0.005), RUST, at=(0.34, 0, 0.30))
    for y in (0.07, 0.31):
        m.add(hoop(0.183 + y * 0.055, 0.030, 0.012, 16, 0.002), BRASS, at=(0.34, y, 0.30))
    for k, (x, z, t, u) in enumerate(((-0.06, 0.02, 4, 9), (0.07, 0.05, -8, -8), (0.02, -0.07, -6, 3), (-0.02, 0.09, 12, -3))):
        scroll(m, (0.34 + x, 0.14, 0.30 + z), (t, 30 * k, u), 0.52 + 0.06 * (k % 3), 0.044, PLAN if k == 1 else PAGE)
    scroll(m, (-0.52, 0.045, 0.86), (0, 14, -90), 0.62, 0.042)


def parts_shelf(m):
    w, d, tall = 1.42, 0.40, 2.16
    m.add(box(w, tall - 0.06, 0.03, 0.004, 0.003, 4, axis=1), DARK, at=(0, 0.04, 0.03))
    for x in (-w / 2, w / 2):
        m.add(box(0.065, tall, d, 0.014, 0.006, 4, axis=1), OAK, at=(x, 0, d / 2 + 0.02))
        m.add(lathe([(0.03, 0), (0.045, 0.03), (0.02, 0.05), (0.035, 0.085), (0, 0.11)], 10, 0, 0), BRASS, at=(x, tall, d / 2 + 0.02))
    floors = (0.10, 0.62, 1.10, 1.58, 2.04)
    for y in floors:
        m.add(box(w - 0.03, 0.045, d, 0.010, 0.005, 4), OAK, at=(0, y, d / 2 + 0.02))
        m.add(box(w - 0.04, 0.05, 0.02, 0.005, 0.002, 3), DARK, at=(0, y - 0.015, d + 0.022))
    m.add(box(w + 0.13, 0.075, d + 0.06, 0.016, 0.006, 4), OAK, at=(0, tall - 0.045, d / 2 + 0.02))
    for x in (-w / 2, w / 2):
        for y in (0.13, 1.12, 2.02):
            m.add(box(0.080, 0.09, 0.014, 0.004, 0.001), BRASS, at=(x, y, d + 0.026))
    z = d / 2 + 0.03
    # 맨 아래: 서랍 상자와 큰 톱니
    for k in range(2):
        x = -0.50 + 0.36 * k
        m.add(box(0.33, 0.34, 0.33, 0.012, 0.005), PALE if k else OAK, at=(x, 0.145, z))
        for y in (0.17, 0.325):
            m.add(box(0.28, 0.135, 0.02, 0.008, 0.003), DARK, at=(x, y, z + 0.168))
            m.add(lathe([(0.010, 0), (0.024, 0.02), (0, 0.035)], 8, 0, 0), BRASS, at=(x, y + 0.068, z + 0.178), tilt=FLAT)
    gear(m, 0.205, 11, 0.07, OLD, (0.34, 0.345, z + 0.04), (78, 10, 0), 4, IRON)
    gear(m, 0.145, 9, 0.06, IRON, (0.54, 0.285, z + 0.10), (74, -14, 0), 4, BRASS)
    m.add(box(0.22, 0.06, 0.20, 0.008, 0.004), NAVY, at=(-0.32, 0.488, z), tilt=(0, 10, 0))
    # 둘째: 책과 병
    x = -0.63
    for k in range(7):
        wide, high = random.uniform(0.045, 0.075), random.uniform(0.27, 0.37)
        m.add(box(wide, high, 0.24, 0.008, 0.002), (GREEN, LEATHER, NAVY, PAGE, LEATHER, GREEN, NAVY)[k], at=(x + wide / 2, 0.665, z + 0.03), tilt=(0, 0, -9 if k == 6 else 0))
        for y in (0.2, 0.8):
            m.add(chip(wide + 0.004, 0.014, 0.05, 0.002, 0), BRASS, at=(x + wide / 2, 0.665 + high * y, z + 0.128)) if k != 6 else None
        x += wide + 0.006
    jar(m, (0.05, 0.665, z + 0.03), 0.31, 0.090, JAR)
    jar(m, (0.24, 0.665, z + 0.05), 0.22, 0.072, AMBER, DARK)
    m.add(spring(0.055, 5, 0.011, 0.26), IRON, at=(0.39, 0.665, z + 0.04))
    m.add(spring(0.042, 5, 0.010, 0.19), BRASS, at=(0.50, 0.665, z + 0.09))
    m.add(box(0.13, 0.10, 0.18, 0.010, 0.003), RUST, at=(0.60, 0.665, z - 0.02))
    # 셋째: 시계 하나와 부품 통
    m.add(box(0.33, 0.27, 0.16, 0.030, 0.003, 2), DARK, at=(-0.46, 1.145, z))
    m.add(lathe([(0.165, -0.08), (0.165, 0.08)], 20, 0.010, 0.001), DARK, at=(-0.46, 1.40, z), tilt=FLAT)
    dial(m, 0.115, (-0.46, 1.375, z + 0.08), ((0.75, 35, 0.05), (0.5, 250, 0.07)))
    for k in range(3):
        m.add(lathe([(0.075, 0), (0.09, 0.16), (0.095, 0.17), (0.08, 0.17), (0.07, 0.11), (0, 0.11)], 12, 0, 0.002), (COPPER, GREEN, RUST)[k], at=(-0.16 + 0.215 * k, 1.145, z + 0.05))
        m.add(rock(0.13, 0.10, 0.13, 2, 9), (BRASS, IRON, OLD)[k], at=(-0.16 + 0.215 * k, 1.255, z + 0.05))
        m.add(chip(0.07, 0.05, 0.006, 0.001, 0), PAGE, at=(-0.16 + 0.215 * k, 1.20, z + 0.132), tilt=(-5, 0, 0))
    gear(m, 0.13, 9, 0.05, COPPER, (0.52, 1.275, z), (80, -12, 0), 4, IRON)
    # 넷째: 두루마리와 유리병
    for k in range(6):
        scroll(m, (-0.56 + 0.095 * (k if k < 4 else k - 3.5), 1.668 if k < 4 else 1.745, 0.06), (90, 0, 0), 0.36, 0.044, PLAN if k in (1, 5) else PAGE)
    m.add(lathe(rounded([(0.05, 0), (0.12, 0.05), (0.125, 0.13), (0.05, 0.21), (0.035, 0.30), (0.05, 0.32)], 3), 16, 0, 0.001), JAR, at=(0.02, 1.625, z + 0.02))
    m.add(lathe([(0.035, 0), (0.030, 0.05), (0, 0.055)], 9, 0, 0), PALE, at=(0.02, 1.92, z + 0.02))
    jar(m, (0.22, 1.625, z + 0.04), 0.24, 0.065, AMBER, DARK)
    m.add(box(0.30, 0.15, 0.22, 0.012, 0.005), PALE, at=(0.48, 1.625, z + 0.02), tilt=(0, -7, 0))
    m.add(box(0.22, 0.10, 0.16, 0.010, 0.004), GREEN, at=(0.47, 1.778, z + 0.02), tilt=(0, 9, 0))
    # 지붕 위. 발 디딜 곳으로 보이지 않게 흩어 놓는다.
    m.add(lathe(rounded([(0.06, 0), (0.12, 0.06), (0.13, 0.16), (0.06, 0.27), (0.08, 0.31)], 3), 16, 0, 0.002), COPPER, at=(-0.42, tall + 0.03, z))
    gear(m, 0.17, 10, 0.06, OLD, (0.36, tall + 0.185, z - 0.03), (75, 16, 0), 4, IRON)
    scroll(m, (-0.18, tall + 0.075, z + 0.06), (0, 12, -90), 0.52, 0.042)
    m.add(cloth(0.26, 0.50, 2, 0.028, (10, 9)), RAG, at=(0.60, tall + 0.045, d + 0.085))


def brass_vases(m):
    # 꼭지 달린 찻물 끓이는 단지
    tall = rounded([(0.15, 0.0), (0.16, 0.05), (0.09, 0.12), (0.12, 0.18), (0.235, 0.38), (0.25, 0.55), (0.17, 0.74), (0.12, 0.80), (0.15, 0.86)], 3)
    m.add(lathe(tall, 24, 0, 0.003), BRASS, at=(-0.24, 0, -0.04))
    m.add(lathe(rounded([(0.15, 0.85), (0.10, 0.92), (0.04, 0.96), (0.05, 1.00), (0.03, 1.05), (0, 1.07)], 2), 18, 0, 0.001), OLD, at=(-0.24, 0, -0.04))
    for y, r in ((0.375, 0.236), (0.64, 0.222)):
        m.add(hoop(r, 0.035, 0.016, 24, 0.001), COPPER, at=(-0.24, y, -0.04))
    for s in (-1, 1):
        m.add(tube([(-0.24 + s * 0.23, 0.62, -0.04), (-0.24 + s * 0.35, 0.68, -0.04), (-0.24 + s * 0.36, 0.52, -0.04), (-0.24 + s * 0.25, 0.44, -0.04)], [0.018, 0.022, 0.016], 8, 4), OLD)
    m.add(tube([(-0.24, 0.32, 0.16), (-0.24, 0.31, 0.27), (-0.24, 0.24, 0.30)], [0.028, 0.022, 0.026], 8, 4), OLD)
    m.add(box(0.075, 0.05, 0.016, 0.005, 0), IRON, at=(-0.24, 0.335, 0.25))
    dial(m, 0.065, (-0.24, 0.51, 0.205), ((0.7, 30, 0.08),), 8, OLD)
    # 푸르게 녹슨 구리 항아리와 목이 긴 병
    m.add(lathe(rounded([(0.12, 0), (0.20, 0.10), (0.225, 0.24), (0.15, 0.38), (0.135, 0.42), (0.175, 0.47), (0.165, 0.47), (0.12, 0.42), (0.11, 0.30), (0.0, 0.28)], 3), 22, 0, 0.004), COPPER, at=(0.24, 0, 0.08))
    m.add(hoop(0.219, 0.045, 0.012, 22, 0.002), BRASS, at=(0.24, 0.22, 0.08))
    m.add(rivets([(0.24 + 0.232 * math.sin(a), 0.22, 0.08 + 0.232 * math.cos(a)) for a in (math.tau * k / 14 for k in range(14))], 0.011, [(math.sin(a), 0, math.cos(a)) for a in (math.tau * k / 14 for k in range(14))]), IRON)
    m.add(lathe(rounded([(0.08, 0), (0.115, 0.07), (0.10, 0.18), (0.035, 0.30), (0.030, 0.58), (0.065, 0.64), (0.055, 0.64), (0.02, 0.56), (0, 0.55)], 3), 18, 0, 0.002), GREEN, at=(0.10, 0, -0.18))
    for y, r in ((0.13, 0.112), (0.36, 0.034)):
        m.add(hoop(r, 0.022, 0.010, 18, 0), BRASS, at=(0.10, y, -0.18))
    # 꽂아 둔 자와 두루마리
    scroll(m, (0.28, 0.26, 0.06), (6, 0, -14), 0.50, 0.040)
    scroll(m, (0.19, 0.26, 0.10), (-5, 40, 9), 0.42, 0.034, PLAN)
    # 넘어진 잔
    m.add(lathe([(0.055, 0), (0.05, 0.015), (0.018, 0.04), (0.018, 0.09), (0.06, 0.13), (0.075, 0.21), (0.068, 0.21), (0.045, 0.14), (0, 0.13)], 14, 0, 0.001), BRASS, at=(-0.02, 0.07, 0.30), tilt=(0, 25, -82))
    m.add(lathe([(0.10, 0), (0.15, 0.05), (0.155, 0.07), (0.14, 0.07), (0.09, 0.03), (0, 0.03)], 18, 0, 0.002), OLD, at=(0.44, 0, 0.32))


def coal_pile(m):
    # 검은 덩어리로만 보이지 않게 앞이 터진 나무 우리에 담는다.
    for k in range(3):
        m.add(box(1.36, 0.235, 0.05, 0.014, 0.007, 4), (OAK, PALE, OAK)[k], at=(0, 0.02 + 0.245 * k, 0.07))
        for x in (-0.68, 0.68):
            m.add(box((0.86, 0.80, 0.60)[k], 0.235, 0.05, 0.014, 0.007, 3), (PALE, OAK, PALE)[k], at=(x, 0.02 + 0.245 * k, 0.07 + (0.86, 0.80, 0.60)[k] / 2), tilt=(0, 90, 0))
    for x in (-0.70, 0.70):
        m.add(box(0.11, 0.86, 0.11, 0.016, 0.006, 3, axis=1), DARK, at=(x, 0, 0.09))
        m.add(box(0.11, 0.42, 0.11, 0.016, 0.006, 2, axis=1), DARK, at=(x, 0, 0.93))
        for y in (0.12, 0.36):
            m.add(rivets([(x, y, 0.99)], 0.022), BRASS)
    m.add(box(1.30, 0.17, 0.05, 0.014, 0.006, 4), OAK, at=(0, 0.01, 0.93))
    m.add(slim(rock(1.20, 0.52, 0.78, 4, 16, 0.20), 300), COAL, at=(0, 0.02, 0.48))
    # 덩이는 산비탈을 따라 놓는다.
    for k in range(46):
        a, far = k * 2.39996, math.sqrt((k + 0.5) / 46)
        x, z = 0.56 * far * math.cos(a), 0.36 * far * math.sin(a)
        s = random.uniform(0.15, 0.25) * (1.1 - 0.3 * far)
        m.add(rock(s * 1.2, s, s, 2, 9, 0.1, 0.3), COAL, at=(x, 0.10 + 0.40 * max(0, 1 - far ** 1.7), 0.50 + z), tilt=(random.uniform(-25, 25), random.uniform(0, 360), random.uniform(-25, 25)))
    # 꽂아 둔 삽
    s = Group(m, (-0.22, 0.30, 0.50), (-18, 0, 11))
    s.add(tube([(0, 0.18, 0), (0.008, 0.55, 0.012), (0, 0.98, 0)], [0.020, 0.018, 0.020], 8, 3), PALE)
    s.add(tube([(0, 0.10, 0), (0, 0.32, 0)], [0.030, 0.024], 8, 1), IRON)
    s.add(tube([(-0.075, 1.09, 0), (-0.06, 1.02, 0), (0, 0.97, 0), (0.06, 1.02, 0), (0.075, 1.09, 0)], 0.013, 7, 3), IRON)
    s.add(tube([(-0.085, 1.09, 0), (0.085, 1.09, 0)], 0.020, 8, 1), OAK)
    s.add(prism([(-0.13, 0.16), (-0.14, -0.10), (-0.07, -0.20), (0.07, -0.20), (0.14, -0.10), (0.13, 0.16)], 0.018, 0.005), IRON)
    # 들통
    b = Group(m, (0.34, 0, 0.96), (3, 0, -4))
    b.add(lathe([(0.135, 0), (0.18, 0.28), (0.192, 0.285), (0.192, 0.31), (0.172, 0.31), (0.155, 0.20), (0, 0.20)], 18, 0, 0.004), RUST)
    b.add(hoop(0.150, 0.030, 0.010, 18, 0.002), IRON, at=(0, 0.09, 0))
    b.add(tube([(-0.185, 0.27, 0), (-0.20, 0.36, 0.09), (0, 0.40, 0.19), (0.20, 0.36, 0.09), (0.185, 0.27, 0)], 0.010, 6, 4), IRON)
    for k in range(7):
        a = k * 2.4
        b.add(rock(0.13, 0.11, 0.12, 2, 9), COAL, at=(0.09 * math.cos(a) * (k > 0), 0.23 + 0.04 * (k == 0), 0.09 * math.sin(a) * (k > 0)), tilt=(0, 50 * k, 0))


def clock_case(m):
    z = 0.27
    for w, y, h, d in ((0.80, 0, 0.09, 0.50), (0.74, 0.09, 0.05, 0.46), (0.68, 0.14, 0.40, 0.42), (0.74, 0.54, 0.055, 0.46), (0.68, 1.55, 0.05, 0.42), (0.80, 1.60, 0.065, 0.48)):
        m.add(box(w, h, d, 0.013, 0.004, 3), DARK if h > 0.3 else OAK, at=(0, y, z - 0.02))
    m.add(box(0.46, 0.27, 0.03, 0.012, 0.003), OAK, at=(0, 0.205, z + 0.19))
    m.add(box(0.34, 0.16, 0.02, 0.008, 0.002), DARK, at=(0, 0.26, z + 0.205))
    # 열린 몸통. 뒤판 앞에서 추가 흔들린다.
    m.add(box(0.50, 0.97, 0.04, 0.004, 0.002, 3, axis=1), INK, at=(0, 0.59, 0.07))
    for x in (-0.255, 0.255):
        m.add(box(0.085, 0.97, 0.36, 0.010, 0.004, 4, axis=1), DARK, at=(x, 0.59, z - 0.02))
        m.add(lathe([(0.032, 0), (0.032, 0.04), (0.022, 0.06), (0.022, 0.88), (0.032, 0.90), (0.032, 0.94)], 10, 0, 0.001), BRASS, at=(x * 1.10, 0.605, z + 0.175))
    m.add(box(0.46, 0.05, 0.05, 0.008, 0.002), OAK, at=(0, 0.595, z + 0.14))
    m.add(prism([(-0.23, 0), (0.23, 0), (0.23, -0.12), (0.15, -0.055), (0, -0.03), (-0.15, -0.055), (-0.23, -0.12)], 0.04, 0.006), OAK, at=(0, 1.555, z + 0.14))
    m.add(chip(0.020, 0.66, 0.010, 0.002, 0, axis=1), BRASS, at=(0.02, 0.86, z + 0.02), tilt=(0, 0, 4))
    m.add(lathe([(0.105, -0.018), (0.110, 0), (0.095, 0.020), (0.05, 0.030), (0, 0.032)], 22, 0, 0.001), BRASS, at=(0.050, 0.87, z + 0.04), tilt=FLAT)
    for x, y in ((-0.13, 0.98), (0.155, 1.12)):
        m.add(lathe([(0, -0.02), (0.042, 0), (0.042, 0.22), (0.02, 0.24), (0, 0.25)], 12, 0, 0.001), OLD, at=(x, y, z - 0.01))
        m.add(chain([(x, y + 0.25, z - 0.01), (x, 1.54, z - 0.01)], 0.042, 0.006, 4), BRASS)
    # 머리: 눈금판과 활 모양 지붕
    m.add(box(0.70, 0.64, 0.38, 0.016, 0.004, 3, axis=1), DARK, at=(0, 1.665, z - 0.03))
    for x in (-0.335, 0.335):
        m.add(lathe([(0.040, 0), (0.040, 0.05), (0.026, 0.07), (0.030, 0.32), (0.026, 0.56), (0.040, 0.58), (0.040, 0.62)], 10, 0, 0.002), OAK, at=(x, 1.67, z + 0.17))
    m.add(box(0.56, 0.56, 0.02, 0.008, 0.002), OLD, at=(0, 1.70, z + 0.165))
    for x in (-0.225, 0.225):
        for y in (1.755, 2.205):
            m.add(rivets([(x, y, z + 0.175)], 0.026), BRASS)
    dial(m, 0.215, (0, 1.98, z + 0.175), ((0.80, 52, 0.035), (0.52, 305, 0.055)))
    m.add(box(0.84, 0.06, 0.48, 0.015, 0.004, 3), OAK, at=(0, 2.29, z - 0.02))
    top = [(-0.39, 0), (0.39, 0), (0.39, 0.05), (0.27, 0.085), (0.17, 0.17), (0.085, 0.235), (0, 0.255), (-0.085, 0.235), (-0.17, 0.17), (-0.27, 0.085), (-0.39, 0.05)]
    m.add(prism(top, 0.38, 0.014), OAK, at=(0, 2.345, z - 0.02))
    gear(m, 0.095, 9, 0.03, OLD, (0, 2.445, z + 0.185), (90, 0, 0), 4, BRASS)
    for x, y in ((-0.35, 2.39), (0.35, 2.39), (0, 2.595)):
        m.add(lathe(rounded([(0.03, 0), (0.035, 0.02), (0.018, 0.04), (0.045, 0.085), (0.02, 0.13), (0.004, 0.17), (0, 0.17)], 2), 10, 0, 0), BRASS, at=(x, y, z - 0.02))


# 게임에서는 수십 개가 한 화면에 선다. 고리와 못머리처럼 작은 것의 모서리는 멀리서 보이지 않으므로 이만큼으로 줄인다.
SLIM = {"GearHeap": 5000, "CrateStack": 6000, "WorkBench": 5500, "PipeCluster": 4200, "SteamBoiler": 5200, "SpringCoils": 4200, "CableSpool": 5000, "HangingChains": 3200,
        "ValveWheel": 3000, "PartsShelf": 6800, "BrassVases": 4000, "CoalPile": 4500, "ClockCase": 5000, "LampPost": 3800, "DrawingEasel": 4200}


def slimmed(name, make):
    def made(m):
        make(m)
        m.bm = slim(m.bm, SLIM[name])
        layers(m.bm)
    return made if name in SLIM else make


ATLASES = [
    ["SteamBoiler", "ClockCase", "LampPost", "PipeCluster"],
    ["WorkBench", "PartsShelf", "CrateStack", "DrawingEasel"],
    ["GearHeap", "CableSpool", "HangingChains", "ValveWheel"],
    ["SpringCoils", "OilCans", "BrassVases", "CoalPile"],
]

build({name: slimmed(name, make) for name, make in {
    "GearHeap": gear_heap, "CrateStack": crate_stack, "WorkBench": work_bench, "PipeCluster": pipe_cluster, "SteamBoiler": steam_boiler,
    "SpringCoils": spring_coils, "LampPost": lamp_post, "CableSpool": cable_spool, "OilCans": oil_cans, "HangingChains": hanging_chains,
    "ValveWheel": valve_wheel, "DrawingEasel": drawing_easel, "PartsShelf": parts_shelf, "BrassVases": brass_vases, "CoalPile": coal_pile, "ClockCase": clock_case,
}.items()}, ATLASES, hanging={"HangingChains", "ValveWheel", "PipeCluster"})
