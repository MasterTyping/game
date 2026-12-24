"""정원 층의 소품 16종. 만드는 법과 실행하는 법은 kit.py의 머리말에 있다."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import kit
from kit import *


def unwrap(o, corner, side):
    """kit의 것보다 조각 사이를 좁힌다. 잎이 천 장 넘는 모형은 틈이 칸의 대부분을 먹어 흐려진다."""
    only(o)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=0.0)
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.pack_islands(rotate=True, margin_method="FRACTION", margin=0.0009 / side, shape_method="AABB")
    bpy.ops.object.mode_set(mode="OBJECT")
    layer = o.data.uv_layers.active
    uv = np.clip(read(layer.data, "uv", 2), 0, 1) * (side - 0.006) + 0.003 + np.array(corner)
    layer.data.foreach_set("uv", uv.astype(np.float32).ravel())


kit.unwrap = unwrap

# 해가 들지 않는 뜰이라 kit의 이끼보다 짙다.
MOSS = (0x1C3026, 0x40602E, 0x7A8C46)
STONE = paint("stone", 0x4C4660, 0x948A84, 0xE2D2B0, over=MOSS, amount=0.26)
MARBLE = paint("stone", 0x5C5468, 0xB4A896, 0xECDDBE, over=MOSS, amount=0.18)
ROCK = paint("stone", 0x464862, 0x878A90, 0xDAD5C2, over=MOSS, amount=0.46)
IRON = paint("metal", 0x15161E, 0x343843, 0x74767A)
PANE = paint("glow", 0xE8862C, 0xFFC85A, 0xFFEFB0)
IVY = paint("leaf", 0x16342A, 0x35632E, 0x86994A)
STEM = paint("bark", 0x33261E, 0x6A4C30, 0xA88A58)
BLADE = paint("leaf", 0x24482A, 0x54802F, 0x9CAA52)
BARK = paint("bark", 0x241E2A, 0x574538, 0x9A8260, over=MOSS, amount=0.20)
LOG = paint("bark", 0x241E2A, 0x574538, 0x9A8260, over=MOSS, amount=0.48)
CORE = paint("wood", 0x3E2A24, 0x7E5C40, 0xB89A70)
WOOD = paint("wood", 0x2A1E24, 0x5C4032, 0x9A7650)
GREY = paint("wood", 0x302C36, 0x625650, 0x9A8A74, over=MOSS, amount=0.16)
RUST = paint("metal", 0x1E1A20, 0x46383A, 0x8A6A50)
TIN = paint("metal", 0x263036, 0x4C5C60, 0x98A49C)
CLAY = paint("ceramic", 0x34262A, 0x74503E, 0xAA8464, over=MOSS, amount=0.14)
DUST = paint("ceramic", 0x3C343A, 0x7A6A5C, 0xAE9C80, over=MOSS, amount=0.18)
GLAZE = paint("ceramic", 0x182C3A, 0x2C5458, 0x7A9C8C)
SOIL = paint("bark", 0x2A1C22, 0x54382C, 0x8A6244)
HEMP = paint("rope", 0x5A4030, 0xA8845A, 0xDCC494)
SKEP = paint("rope", 0x3E2A1E, 0x86643A, 0xB89C64)
OAK = paint("leaf", 0x12302C, 0x2E5630, 0x7F8C48)
SHRUB = paint("leaf", 0x12302E, 0x2C5A38, 0x7A964C)
FERN = paint("leaf", 0x1A3C2A, 0x44702F, 0x9CA654)
VINE = paint("leaf", 0x16362C, 0x376A30, 0x8C9E4C)
STRAW = paint("leaf", 0x5C4A2C, 0x947C46, 0xC0AC74)
WHITE = paint("petal", 0x7E7690, 0xB8B0B0, 0xD6D0C4)
YELLOW = paint("petal", 0x8A5424, 0xB8873A, 0xD0B468)
BLUE = paint("petal", 0x30345E, 0x54628E, 0x92A2BA)
ROSE = paint("petal", 0x501C34, 0x8E3C4E, 0xBC7E7C)
CAP = paint("ceramic", 0x3C1E1E, 0x744030, 0xAA7A50)
TAN = paint("ceramic", 0x5C3E2E, 0x8E6C4C, 0xBCA280)
SHELF = paint("ceramic", 0x4A3630, 0x8C6A4C, 0xB89C78)
STALK = paint("paper", 0x86706C, 0xCCB898, 0xE4DAC0)
DARK = paint("cloth", 0x181420, 0x241C28, 0x3A2C34)


def broad(length, wide, bend=0.4, fold=0.22):
    """leaf보다 둥근 활엽. 삼각형 넷이다."""
    bm = bmesh.new()
    grain, _, _ = layers(bm)
    def put(t, s, w):
        v = bm.verts.new((s * w * wide / 2, w * wide / 2 * fold - length * bend * t * t, length * t * (1 - 0.3 * bend * t)))
        v[grain] = (t, s, length)
        return v
    root, tip = put(0, 0, 0), put(1, 0, 0)
    for s in (-1, 1):
        face = (root, put(0.30, s, 0.92), put(0.68, s, 0.84), tip)
        # 두 쪽 다 위를 보아야 그늘이 바로 구워진다.
        bm.faces.new(face if s < 0 else face[::-1])
    return bm


def thrifty(make, keep):
    """둥글게 빚은 조각의 삼각형을 솎는다. 카메라가 14m 밖에 있어 작은 굴곡은 보이지 않는다."""
    def run(m):
        add = m.add
        def lighter(bm, coat, **where):
            many = sum(len(f.verts) - 2 for f in bm.faces)
            add(slim(bm, int(many * keep)) if many > 120 and coat[0] not in ("leaf", "petal") else bm, coat, **where)
        m.add = lighter
        make(m)
    return run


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
            m.add(broad(big, big * 0.95), IVY, at=b, tilt=(random.uniform(35, 75), out + random.uniform(-55, 55), 0))


def stone_lantern(m):
    """묘지의 등. 여섯 면에 뾰족창을 내고 박공과 첨탑을 얹었다."""
    m.add(hexed([(0.36, -0.03), (0.36, 0.10), (0.33, 0.14), (0, 0.14)], bevel=0.022, wear=0.014), STONE)
    m.add(hexed([(0.27, 0.10), (0.27, 0.19), (0.20, 0.25), (0, 0.25)], bevel=0.018, wear=0.010), STONE)
    m.add(hexed([(0.115, 0.22), (0.105, 0.72)], bevel=0.012, wear=0.008), STONE)
    for k in range(6):
        a = math.radians(30 + 60 * k)
        m.add(lathe([(0.045, 0.23), (0.045, 0.29), (0.030, 0.33), (0.030, 0.64), (0.050, 0.72)], 8, 0, 0.003), STONE, at=(0.135 * math.sin(a), 0, 0.135 * math.cos(a)))
    m.add(hexed([(0.14, 0.68), (0.27, 0.80), (0.29, 0.83), (0.29, 0.90), (0, 0.90)], bevel=0.016, wear=0.010), STONE)
    m.add(hexed([(0.155, 0.89), (0.155, 1.24)], bevel=0.0, wear=0.0), PANE)
    for k in range(6):
        a, b = math.radians(30 + 60 * k), math.radians(60 * k)
        x, z = math.sin(a), math.cos(a)
        m.add(box(0.062, 0.36, 0.062, 0.012, 0.006, 3, axis=1), STONE, at=(0.205 * x, 0.885, 0.205 * z), tilt=(0, 30 + 60 * k, 0))
        m.add(lathe([(0.030, 1.22), (0.036, 1.27), (0.014, 1.42), (0.026, 1.45), (0, 1.50)], 6, 0, 0.002), STONE, at=(0.235 * x, 0, 0.235 * z))
        # 뾰족창의 쇠살과 그 위의 박공
        place = Matrix.Rotation(b, 3, "Y")
        put = lambda u, y, far: place @ Vector((u, y, far))
        m.add(tube([put(-0.085, 1.02, 0.175), put(-0.07, 1.10, 0.175), put(0, 1.19, 0.175), put(0.07, 1.10, 0.175), put(0.085, 1.02, 0.175)], 0.010, 4, 2), IRON)
        m.add(tube([put(0, 0.90, 0.172), put(0, 1.19, 0.172)], 0.007, 4, 1), IRON)
        gable = [(-0.125, 1.19), (-0.125, 1.23), (0, 1.43), (0.125, 1.23), (0.125, 1.19), (0, 1.36)]
        face = [put(u, y, far) for far in (0.16, 0.235) for u, y in gable]
        m.add(worn(solid(face, [(0, 1, 2, 5), (5, 2, 3, 4), (6, 11, 8, 7), (11, 10, 9, 8)] + [(i, (i + 1) % 6, (i + 1) % 6 + 6, i + 6) for i in range(6)], 0.008, 1), 0.004), STONE)
    m.add(hexed([(0.21, 1.22), (0.20, 1.27), (0.055, 1.80), (0, 1.80)], bevel=0.012, wear=0.008), STONE)
    m.add(lathe([(0.05, 1.77), (0.085, 1.80), (0.04, 1.84), (0.085, 1.90), (0.055, 1.96), (0, 2.03)], 8, 0, 0.003), STONE)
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


def spray(rows, way=lambda p: UP, broadest=0.45):
    """마름모 잎 여럿을 한 덩이로. rows는 (뿌리, 끝, 폭)이고, 잎 하나에 삼각형 둘만 든다."""
    out = bmesh.new()
    grain, luck, soft = layers(out)
    for root, end, wide in rows:
        root, end = Vector(root), Vector(end)
        up = way((root + end) / 2)
        side = (end - root).cross(up).normalized() * wide / 2
        middle, own = root.lerp(end, broadest), random.random()
        verts = []
        for p, t, s in ((root, 0, 0), (middle + side + up * wide * 0.15, 0.45, 1), (end, 1, 0), (middle - side + up * wide * 0.15, 0.45, -1)):
            v = out.verts.new(p)
            v[grain], v[luck], v[soft] = (t, s, 1), own, up
            verts.append(v)
        out.faces.new((verts[0], verts[1], verts[2]))
        out.faces.new((verts[0], verts[2], verts[3]))
    return out


def bloom(m, at, coat, wide, count=7, tilt=(0, 0, 0), heart=YELLOW):
    turns = [k * math.tau / count + random.uniform(-0.15, 0.15) for k in range(count)]
    m.add(spray([((0, 0, 0), (math.cos(a) * wide / 2, wide * random.uniform(0.02, 0.16), math.sin(a) * wide / 2), wide * 3.6 / count) for a in turns], broadest=0.64), coat, at=at, tilt=tilt)
    m.add(lathe([(wide * 0.13, 0), (wide * 0.09, wide * 0.1)], 5, 0, 0), heart, at=at, tilt=tilt)


def frond(m, at, turn, length, wide, rise=62, pairs=15):
    """활처럼 휜 고사리 잎줄기 하나."""
    a = math.radians(turn)
    out, side = Vector((math.sin(a), 0, math.cos(a))), Vector((math.cos(a), 0, -math.sin(a)))
    points, p = [], Vector(at)
    for k in range(pairs + 1):
        lean = math.radians(rise - 88 * (k / pairs) ** 1.5)
        points.append(p)
        p = p + (out * math.cos(lean) + UP * math.sin(lean)) * length / pairs
    rows = []
    for k in range(2, pairs + 1):
        t = k / pairs
        big = wide * math.sin(math.pi * min(1, 0.16 + t * 0.82)) ** 0.7
        along = (points[k] - points[k - 1]).normalized()
        for s in (-1, 1):
            rows.append((points[k], points[k] + side * s * big / 2 + along * big * 0.20 - UP * big * 0.10, big * 0.16 + length / pairs * 0.75))
    rows.append((points[-1], points[-1] + (points[-1] - points[-2]) * 1.6, 0.03))
    m.add(spray(rows), FERN)
    m.add(tube(points[::3], [0.010, 0.003], 3, 1), IVY)


def crown(m, at, coat, count, spread, long, wide, **more):
    m.add(clump(count, spread, lambda: broad(long * random.uniform(0.8, 1.2), wide), **more), coat, at=at)


def shelf(m, at, turn, size):
    m.add(lathe([(0, 0), (size * 0.7, 0.01), (size, 0.03), (size * 0.8, 0.055), (0, 0.07)], 10, 0, 0.006, squash=0.8), SHELF, at=at, tilt=(8, turn, 0))


def oak_tree(m):
    # 비틀린 늙은 참나무. 줄기와 굵은 가지가 드러나고 잎은 층층이 납작하다.
    trunk = tube([(0.0, -0.06, 0), (0.10, 0.45, 0.04), (-0.10, 0.95, 0.06), (0.07, 1.45, -0.02), (-0.05, 1.95, 0.0)], [0.44, 0.29, 0.25, 0.25, 0.20], 18, 6)
    for v in trunk.verts:
        # 줄기를 감아 오르는 골. 뿌리목으로 갈수록 깊다.
        a = math.atan2(v.co.z, v.co.x)
        v.co += Vector((math.cos(a), 0, math.sin(a))) * math.sin(5 * a + v.co.y * 3.4) * (0.035 + 0.06 * max(0, 0.7 - v.co.y))
    m.add(worn(trunk, 0.035, 4), BARK)
    for turn, far in ((20, 0.72), (75, 0.62), (128, 0.70), (180, 0.85), (235, 0.50), (305, 0.55)):
        x, z = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        m.add(tube([(x * 0.12, 0.46, z * 0.12), (x * 0.34, 0.16, z * 0.32), (x * far * 0.75, 0.07, z * far * 0.7), (x * far + 0.05, -0.05, z * far)], [0.15, 0.12, 0.03], 7, 4, 0.03), BARK)
    ends = [(-1.25, 2.38, 0.10, 0.56), (-0.72, 3.02, -0.05, 0.62), (0.18, 3.46, 0.02, 0.62), (1.02, 2.98, -0.02, 0.60), (1.34, 2.30, 0.16, 0.44), (-0.28, 2.62, 0.34, 0.44)]
    for x, y, z, r in ends:
        low = 1.35 + random.uniform(0, 0.4)
        m.add(tube([(0.0, low, 0), (x * 0.38, low + 0.42, z * 0.6 + 0.05), (x * 0.62, y - 0.52, z - 0.04), (x * 0.82, y - 0.30, z + 0.05), (x, y, z)], [0.17, 0.12, 0.09, 0.03], 8, 4, 0.02), BARK)
        crown(m, (x, y, z), OAK, int(370 * r * r), (r * 1.12, r * 0.52, r * 0.80), 0.25, 0.18, up=0.1)
    # 말라 죽은 가지
    for path in ([(0.02, 1.42, 0.10), (0.34, 1.62, 0.24), (0.62, 1.58, 0.32), (0.90, 1.80, 0.30), (1.02, 1.74, 0.34)], [(-0.05, 1.18, 0.12), (-0.38, 1.40, 0.26), (-0.58, 1.68, 0.24), (-0.86, 1.70, 0.30)], [(0.62, 1.58, 0.32), (0.74, 1.44, 0.40), (0.92, 1.42, 0.42)]):
        m.add(tube(path, [0.065, 0.012], 6, 4, 0.010), BARK)
    # 옹이구멍
    m.add(lathe([(0.11, 0), (0.10, 0.02), (0, 0.02)], 12, 0, 0.004, squash=1.5), DARK, at=(-0.07, 0.95, 0.30), tilt=(88, -6, 0))
    m.add(hoop(0.095, 0.07, 0.06, 14, 0.014), BARK, at=(-0.07, 0.95, 0.30), tilt=(88, -6, 0), size=(1, 1.5, 1))
    for at, turn, size in (((0.24, 0.62, 0.16), 40, 0.12), ((0.26, 0.74, 0.14), 55, 0.09), ((0.21, 0.50, 0.22), 30, 0.08)):
        shelf(m, at, turn, size)
    ivy(m, [(-0.38, 0.06, 0.26), (-0.28, 0.35, 0.24), (-0.10, 0.62, 0.34), (0.12, 0.86, 0.30), (0.18, 1.10, 0.22), (0.02, 1.36, 0.28), (-0.17, 1.6, 0.20)], 0.075, 0.12)
    for at, count in (((0.52, 0, 0.42), 8), ((-0.50, 0, 0.42), 9), ((0.1, 0, 0.62), 7)):
        grass(m, at, count, 0.26)


def shrub(m):
    crown(m, (-0.10, 0.36, 0), SHRUB, 130, (0.46, 0.40, 0.36), 0.22, 0.15, up=0.3)
    crown(m, (0.36, 0.24, 0.10), SHRUB, 62, (0.28, 0.27, 0.25), 0.19, 0.13, up=0.3)
    for k in range(9):
        a = random.uniform(-0.2, math.pi + 0.2)
        y = random.uniform(0.15, 0.8)
        r = math.sqrt(1 - y * y)
        at = (-0.10 + 0.50 * r * math.cos(a), 0.36 + 0.44 * y, 0.40 * r * math.sin(a))
        bloom(m, at, WHITE, 0.12, 5, (random.uniform(20, 60), math.degrees(math.pi / 2 - a), 0))


def fern_clump(m):
    for k in range(11):
        frond(m, (0, 0.02, 0), k * 360 / 11 + random.uniform(-14, 14), random.uniform(0.62, 0.92), random.uniform(0.24, 0.32), random.uniform(58, 80))
    # 아직 펴지지 않은 순
    for x, tall in ((0.06, 0.34), (-0.08, 0.27)):
        curl = [(x + 0.05 * (1 - k / 9) * math.cos(k * 0.9), tall + 0.05 * (1 - k / 9) * math.sin(k * 0.9), 0.06) for k in range(8)]
        m.add(tube([(x * 0.4, 0, 0.03), (x + 0.05, tall * 0.6, 0.06), *curl], [0.013, 0.013, 0.008], 4, 1), FERN)


def clover(m, count, wide, deep):
    """땅에 붙은 세 잎. 포기 사이의 빈 땅을 덮는다."""
    rows = []
    for k in range(count):
        a, far, tall = k * 2.39996 + 0.8, math.sqrt((k + 0.5) / count), random.uniform(0.04, 0.10)
        x, z, turn, big = wide * far * math.sin(a), deep * far * math.cos(a), random.uniform(0, 6), random.uniform(0.075, 0.115)
        for i in range(3):
            b = turn + i * math.tau / 3
            rows.append(((x, tall, z), (x + big * math.sin(b), tall + 0.012, z + big * math.cos(b)), big * 0.95))
    m.add(spray(rows, broadest=0.62), SHRUB)


def grass_tuft(m):
    # 세 포기가 기울어 모인 한 무더기. 하나씩 심으면 점으로 보인다.
    for x, z, count, high in ((-0.20, -0.04, 11, 0.46), (0.17, -0.12, 9, 0.38), (0.10, 0.22, 7, 0.27)):
        for k in range(count):
            a = k * 2.39996
            far = 0.09 * math.sqrt(k / count)
            blade = leaf(high * random.uniform(0.55, 1.05), 0.05, bend=random.uniform(0.35, 1.0), fold=0.5, steps=2, round=0.32)
            m.add(blade, BLADE, at=(x + far * math.sin(a), 0, z + far * math.cos(a)), tilt=(random.uniform(-86, -62), math.degrees(a), 0))
    # 이삭
    for x, z, tall in ((-0.16, 0.0, 0.50), (-0.27, -0.02, 0.44), (0.19, -0.09, 0.42)):
        m.add(spray([((x, 0, z), (x * 1.2, tall, z), 0.012), *[((x * (1.12 + 0.03 * k), tall * (0.74 + 0.07 * k), z), (x * (1.12 + 0.03 * k) + (0.035 if k % 2 else -0.035), tall * (0.84 + 0.07 * k), z + 0.01), 0.028) for k in range(3)]], lambda p: Vector((0, 0, 1))), STRAW)
    clover(m, 11, 0.48, 0.40)
    # 떨어진 잎
    for x, z, turn, coat in ((-0.42, 0.20, 30, TAN), (0.40, 0.10, 200, STRAW), (0.02, 0.38, 110, TAN)):
        m.add(broad(0.13, 0.075, bend=0.2), coat, at=(x, 0.025, z), tilt=(-6, turn, 0))


def wildflowers(m):
    # 키와 색이 섞여 번진 꽃밭 한 자락. 큰 꽃 셋이 가운데를 잡고 작은 꽃이 둘레로 흩어진다.
    kinds = [(WHITE, 0.21, 9, YELLOW, 0.44), (ROSE, 0.20, 6, YELLOW, 0.38), (BLUE, 0.17, 7, WHITE, 0.35), (WHITE, 0.17, 9, YELLOW, 0.30), (YELLOW, 0.15, 6, CAP, 0.31), (BLUE, 0.14, 7, WHITE, 0.24),
             (ROSE, 0.14, 6, YELLOW, 0.21), (WHITE, 0.15, 7, YELLOW, 0.19), (BLUE, 0.12, 5, WHITE, 0.15), (YELLOW, 0.12, 6, CAP, 0.17), (WHITE, 0.12, 7, YELLOW, 0.12)]
    for k, (coat, wide, count, heart, tall) in enumerate(kinds):
        a, far = k * 2.39996 + 0.4, math.sqrt((k + 0.3) / len(kinds))
        x, z = 0.56 * far * math.sin(a), 0.42 * far * math.cos(a)
        m.add(spray([((x * 0.9, 0, z * 0.9), (x, tall, z), 0.022), ((x * 0.92, tall * 0.2, z * 0.92), (x * 0.9 + 0.10 * math.cos(k), tall * 0.6, z * 0.9 + 0.10 * math.sin(k)), 0.05)], lambda p: Vector((0, 0.3, 1)).normalized()), FERN)
        bloom(m, (x, tall, z), coat, wide, count, (random.uniform(18, 42), random.uniform(-50, 50), 0), heart)
    for k in range(15):
        a, far = k * 2.39996, math.sqrt((k + 0.5) / 15)
        m.add(leaf(random.uniform(0.18, 0.32), 0.05, bend=0.8, fold=0.4, steps=2, round=0.4), BLADE, at=(0.5 * far * math.sin(a), 0, 0.36 * far * math.cos(a)), tilt=(random.uniform(-78, -40), k * 137.5, 0))
    clover(m, 12, 0.60, 0.46)


def mossy_log(m):
    path = [(-0.95, 0.27, 0.05), (-0.35, 0.28, -0.03), (0.30, 0.25, 0.0), (0.92, 0.26, 0.08)]
    skin = tube(path, [0.30, 0.27, 0.25, 0.27], 20, 6)
    # 뚜껑을 떼어 속이 빈 통나무로 만든다.
    bmesh.ops.delete(skin, geom=[f for f in skin.faces if len(f.verts) > 4], context="FACES_ONLY")
    for v in skin.verts:
        a = math.atan2(v.co.y - 0.27, v.co.z)
        v.co.x += 0.06 * math.sin(a * 3 + 1) * (abs(v.co.x) > 0.8)
    m.add(worn(skin, 0.045, 4), LOG)
    for s, x in ((-1, -0.90), (1, 0.87)):
        ring = [(0.265, -0.03), (0.255, 0.015), (0.20, 0.0), (0.17, -0.10), (0.0, -0.22)]
        m.add(lathe(ring, 20, 0, 0.012), CORE, at=(x, 0.27, 0.05 if s < 0 else 0.075), tilt=(0, 0, -90 * s))
        m.add(lathe([(0.16, 0), (0.16, 0.012)], 14, 0, 0.0), DARK, at=(x - s * 0.06, 0.27, 0.05 if s < 0 else 0.075), tilt=(0, 0, -90 * s))
    m.add(tube([(-0.25, 0.42, 0.02), (-0.34, 0.66, 0.06), (-0.52, 0.80, 0.05)], [0.085, 0.065, 0.045], 9, 4, 0.012), LOG)
    m.add(lathe([(0.044, 0), (0.0, 0.03)], 8, 0, 0.006), CORE, at=(-0.52, 0.80, 0.05), tilt=(0, 0, 52))
    m.add(tube([(0.42, 0.40, 0.10), (0.52, 0.52, 0.20), (0.53, 0.60, 0.26)], [0.055, 0.03], 8, 3, 0.01), LOG)
    for at, turn, size in (((0.10, 0.36, 0.23), 0, 0.15), ((0.24, 0.28, 0.24), 12, 0.11), ((-0.02, 0.27, 0.25), -10, 0.10), ((0.13, 0.20, 0.23), 4, 0.08), ((-0.62, 0.34, 0.26), -8, 0.10), ((-0.70, 0.26, 0.27), -14, 0.08)):
        shelf(m, at, turn, size)
    ivy(m, [(-0.72, 0.03, 0.42), (-0.55, 0.28, 0.31), (-0.42, 0.50, 0.18), (-0.15, 0.56, 0.06), (0.12, 0.52, 0.13), (0.38, 0.44, 0.22), (0.62, 0.30, 0.31)], 0.06, 0.10)
    for k in range(5):
        frond(m, (0.72, 0.42, 0.06), k * 72 + 20, random.uniform(0.32, 0.46), 0.16, 66, 9)
    for at, count, tall in (((-0.92, 0, 0.36), 9, 0.30), ((0.88, 0, 0.36), 10, 0.32), ((0.30, 0, 0.34), 7, 0.22), ((-0.2, 0, 0.36), 6, 0.18)):
        grass(m, at, count, tall)
    m.add(rock(0.24, 0.16, 0.20, 3), ROCK, at=(0.58, 0, 0.36), tilt=(0, 30, 0))


def pot(m, at, r, h, coat, tilt=(0, 0, 0), full=True):
    """안이 들여다보이는 화분."""
    body = rounded([(r * 0.62, 0), (r * 0.72, h * 0.16), (r * 0.92, h * 0.6), (r * 0.98, h * 0.80)], 2)
    lip = [(r * 0.98, h * 0.79), (r * 1.13, h * 0.81), (r * 1.15, h * 0.97), (r * 1.08, h), (r * 0.94, h), (r * 0.90, h * 0.80), (r * 0.82, h * 0.5)]
    m.add(lathe(body + lip, 16, 0, r * 0.012), coat, at=at, tilt=tilt)
    m.add(hoop(r * 0.90, h * 0.05, r * 0.05, 16, 0.001), coat, at=Vector(at) + (Matrix.Rotation(math.radians(tilt[2]), 3, "Z") @ Vector((0, h * 0.52, 0))), tilt=tilt)
    top = h * (0.90 if full else 0.55)
    m.add(lathe([(r * 0.90, top - 0.02), (r * 0.55, top + 0.015), (0, top + 0.02)], 12, 0, 0.012), SOIL if full else DARK, at=at, tilt=tilt)


def clay_pots(m):
    pot(m, (-0.28, 0, -0.08), 0.25, 0.46, CLAY)
    crown(m, (-0.28, 0.62, -0.08), SHRUB, 110, (0.26, 0.22, 0.24), 0.14, 0.10, up=0.3)
    for k in range(9):
        a = k * 2.4
        bloom(m, (-0.28 + 0.24 * math.cos(a), 0.70 + 0.10 * math.sin(k * 1.7), -0.08 + 0.24 * abs(math.sin(a))), ROSE, 0.13, 6, (45, 90 - math.degrees(a), 0))
    pot(m, (0.16, 0, -0.16), 0.19, 0.33, GLAZE)
    for k in range(6):
        frond(m, (0.16, 0.30, -0.16), k * 60 + 15, random.uniform(0.36, 0.5), 0.17, 74, 9)
    # 쓰러진 화분에서 흙이 쏟아진다.
    pot(m, (0.36, 0.17, 0.20), 0.16, 0.30, DUST, (0, 0, -80), full=False)
    m.add(rock(0.36, 0.13, 0.26, 3, rough=0.2), SOIL, at=(0.72, 0, 0.21))
    m.add(leaf(0.17, 0.09, bend=0.5), FERN, at=(0.72, 0.08, 0.22), tilt=(-50, 30, 0))
    m.add(leaf(0.14, 0.08, bend=0.5), FERN, at=(0.72, 0.08, 0.22), tilt=(-40, -80, 0))
    # 포개 둔 작은 화분들
    for k in range(3):
        pot(m, (-0.02 + 0.008 * k, 0.075 * k, 0.24), 0.105, 0.19, (CLAY, DUST, CLAY)[k], (0, 0, 2 * k), full=False)
    # 모종삽
    m.add(lathe([(0.018, 0), (0.023, 0.05), (0.016, 0.13), (0.012, 0.14)], 8, 0, 0.001), WOOD, at=(-0.62, 0.33, 0.20), tilt=(-10, 0, 24))
    m.add(tube([(-0.61, 0.34, 0.20), (-0.55, 0.22, 0.22)], 0.009, 6, 1), IRON)
    m.add(leaf(0.24, 0.13, bend=0.15, fold=0.2, round=0.35), TIN, at=(-0.555, 0.23, 0.22), tilt=(76, 25, 0))
    for at in ((-0.55, 0, 0.12), (0.10, 0, 0.36), (0.42, 0, -0.10)):
        grass(m, at, 6, 0.17)
    for x, z, turn in ((0.30, 0.44, 20), (0.45, 0.40, 80), (-0.20, 0.36, 130)):
        m.add(solid([(0, 0, 0), (0.09, 0, 0.01), (0.04, 0, 0.08), (0.01, 0.02, 0), (0.08, 0.02, 0.01), (0.04, 0.02, 0.07)], [(0, 1, 2), (3, 5, 4), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)], 0.004), CLAY, at=(x, 0, z), tilt=(0, turn, 0))


def cask(m, at, r, h, tilt=(0, 0, 0)):
    """널을 두른 통. 널마다 조각이 달라 색이 조금씩 다르다."""
    turn = Matrix.Identity(3)
    for angle, axis in zip(tilt, "XYZ"):
        turn = Matrix.Rotation(math.radians(angle), 3, axis) @ turn
    put = lambda p: Vector(at) + turn @ Vector(p)
    count, rows = 14, 6
    for k in range(count):
        a0, a1 = math.tau * (k + 0.03) / count, math.tau * (k + 0.97) / count
        rings, grain = [], []
        for i in range(rows + 1):
            t = i / rows
            big = r * (0.82 + 0.18 * math.sin(math.pi * t) ** 0.8)
            y = h * t + (random.uniform(-0.008, 0.008) if i in (0, rows) else 0)
            rings.append([(q * math.cos(a), y, q * math.sin(a)) for q, a in ((big, a0), (big * 1.015, (a0 + a1) / 2), (big, a1), (big - 0.03, a1), (big - 0.03, a0))])
            grain.append([(y, big * a0, 0), (y, big * (a0 + a1) / 2, 0), (y, big * a1, 0), (y, big * a1, 0.03), (y, big * a0, 0.03)])
        m.add(worn(loft(rings, 0, True, grain), 0.004), WOOD, at=at, tilt=tilt)
    for t in (0.09, 0.32, 0.68, 0.91):
        big = r * (0.82 + 0.18 * math.sin(math.pi * t) ** 0.8) * 1.012
        m.add(hoop(big, 0.05, 0.014, 28, 0.002), RUST, at=put((0, h * t, 0)), tilt=tilt)
        a = 1.3 + t
        m.add(rivets([(math.cos(a + d) * (big + 0.012), 0, math.sin(a + d) * (big + 0.012)) for d in (0, 0.12)], 0.014, [(math.cos(a + d), 0, math.sin(a + d)) for d in (0, 0.12)]), IRON, at=put((0, h * t, 0)), tilt=tilt)


def barrels(m):
    cask(m, (-0.32, 0, -0.08), 0.34, 0.92)
    m.add(lathe([(0.27, 0.78), (0.0, 0.79)], 16, 0, 0), DARK, at=(-0.32, 0, -0.08))
    # 통에 꽂아 둔 연장들
    for x, z, top, lean in ((-0.44, -0.12, 1.62, -7), (-0.24, -0.14, 1.70, 5)):
        m.add(lathe([(0.020, 0.3), (0.018, 1.0), (0.021, top - 0.12)], 8, 0, 0.003), WOOD, at=(x, 0, z), tilt=(0, 0, -lean))
    m.add(leaf(0.30, 0.22, bend=0.12, fold=0.15, tip=0.10, round=0.4), TIN, at=(-0.445 + math.sin(math.radians(-7)) * 1.48, 1.44, -0.10), tilt=(-90, 0, 7))
    rake = -0.24 + math.sin(math.radians(5)) * 1.56
    m.add(box(0.36, 0.045, 0.04, 0.008, 0.002), WOOD, at=(rake, 1.54, -0.14), tilt=(0, 0, -5))
    for k in range(7):
        m.add(tube([(rake - 0.15 + 0.05 * k, 1.57 - 0.0044 * k, -0.13), (rake - 0.145 + 0.05 * k, 1.69, -0.12), (rake - 0.14 + 0.05 * k, 1.72, -0.07)], [0.009, 0.005], 4, 2), IRON)
    # 옆으로 뉜 통과 받침돌
    cask(m, (0.12, 0.29, 0.06), 0.29, 0.74, (0, 14, -90))
    m.add(lathe([(0.225, 0.67), (0.0, 0.68)], 16, 0, 0.004), CORE, at=(0.12, 0.29, 0.06), tilt=(0, 14, -90))
    m.add(lathe([(0.03, 0), (0.025, 0.07), (0.035, 0.09), (0, 0.10)], 8, 0, 0), IRON, at=(0.76, 0.20, -0.10), tilt=(0, 14, -90))
    for x in (0.28, 0.66):
        m.add(rock(0.17, 0.12, 0.15, 3), ROCK, at=(x, 0, 0.34))
    # 물뿌리개
    can = (0.34, 0.565, 0.02)
    m.add(lathe([(0.115, 0), (0.12, 0.02), (0.105, 0.19), (0.11, 0.20), (0.09, 0.20), (0.09, 0.12), (0, 0.12)], 18, 0, 0.001), TIN, at=can)
    m.add(hoop(0.115, 0.02, 0.008, 18, 0), TIN, at=(can[0], can[1] + 0.05, can[2]))
    m.add(tube([(can[0] + 0.09, can[1] + 0.06, can[2]), (can[0] + 0.20, can[1] + 0.14, can[2] + 0.03), (can[0] + 0.29, can[1] + 0.27, can[2] + 0.05)], [0.025, 0.014], 8, 3), TIN)
    m.add(lathe([(0.016, 0), (0.045, 0.045), (0, 0.055)], 10, 0, 0), TIN, at=(can[0] + 0.28, can[1] + 0.26, can[2] + 0.05), tilt=(0, 0, -42))
    m.add(tube([(can[0] - 0.09, can[1] + 0.04, can[2]), (can[0] - 0.20, can[1] + 0.13, can[2]), (can[0] - 0.12, can[1] + 0.27, can[2]), (can[0] + 0.05, can[1] + 0.20, can[2])], 0.011, 6, 5), TIN)
    m.add(rope([(-0.63, 0.55, 0.05), (-0.52, 0.44, 0.24), (-0.32, 0.40, 0.30), (-0.13, 0.46, 0.24), (0.0, 0.58, 0.05)], 0.018, 7, 6), HEMP)
    ivy(m, [(-0.70, 0.02, 0.22), (-0.60, 0.25, 0.18), (-0.52, 0.50, 0.25), (-0.40, 0.72, 0.27), (-0.28, 0.90, 0.24), (-0.20, 0.96, 0.1)], 0.07, 0.11)
    for at, count in (((-0.62, 0, 0.30), 9), ((0.02, 0, 0.34), 8), ((0.90, 0, 0.10), 8)):
        grass(m, at, count, 0.24)


def wheel(m, at, r):
    def put(bm, coat, along=0.0, spin=0.0):
        m.add(bm, coat, at=(at[0], at[1], at[2] + along), tilt=(90, 0, spin))
    put(hoop(r - 0.09, 0.075, 0.075, 28, 0.004), WOOD)
    put(hoop(r - 0.014, 0.085, 0.018, 28, 0.003), RUST)
    put(lathe([(0.045, -0.09), (0.075, -0.05), (0.075, 0.05), (0.050, 0.10), (0.030, 0.13), (0, 0.13)], 14, 0, 0.002), WOOD)
    for y in (-0.045, 0.045):
        put(hoop(0.073, 0.02, 0.008, 14, 0), IRON, along=y)
    for k in range(8):
        a = math.tau * (k + 0.3) / 8
        put_at = (at[0] + 0.05 * math.cos(a), at[1] + 0.05 * math.sin(a), at[2] - 0.02)
        m.add(plank(r - 0.12, 0.045, 0.04, 0.008, 0.003, 2), WOOD, at=put_at, tilt=(0, 0, math.degrees(a)))


def hay_cart(m):
    m.add(tube([(-0.12, 0.42, -0.46), (-0.12, 0.42, 0.46)], 0.035, 8, 1), IRON)
    for z in (-0.46, 0.46):
        wheel(m, (-0.12, 0.42, z), 0.42)
    # 손잡이 쪽이 들린 채 버팀다리로 선 짐칸
    for z in (-0.27, 0.27):
        m.add(plank(2.15, 0.07, 0.085, cuts=8), WOOD, at=(-0.86, 0.50, z), tilt=(0, 0, 3))
        m.add(box(0.06, 0.60, 0.05, 0.01, 0.006, 2, axis=1), WOOD, at=(0.66, 0, z), tilt=(0, 0, 4))
        m.add(hoop(0.040, 0.10, 0.014, 10, 0.002), RUST, at=(1.18, 0.63, z), tilt=(0, 0, -87))
    for k in range(4):
        m.add(plank(1.48, 0.165, 0.035, cuts=6), GREY, at=(-0.84, 0.59, -0.255 + 0.17 * k), tilt=(random.uniform(-2, 2), 0, 3))
    for z, lean in ((-0.36, -14), (0.36, 14)):
        for k in range(2):
            m.add(plank(1.56 - 0.10 * (k == 1 and z > 0), 0.03, 0.115, cuts=6), GREY if k else WOOD, at=(-0.86, 0.68 + 0.15 * k, z + math.copysign(0.035 * k, z)), tilt=(lean, 0, 3))
        for x in (-0.74, -0.08, 0.58):
            m.add(box(0.055, 0.40, 0.035, 0.008, 0.004, 2, axis=1), WOOD, at=(x, 0.60 + 0.05 * (x + 0.8), z + math.copysign(0.03, z)), tilt=(lean, 0, 0))
        m.add(rivets([(x, 0.735 + 0.15 * k + 0.05 * (x + 0.8), 0) for x in (-0.74, -0.08, 0.58) for k in range(2)], 0.014, (0, 0, math.copysign(1, z))), IRON, at=(0, 0, z + math.copysign(0.085, z)))
    for x, turn in ((-0.86, 0), (0.66, 0)):
        m.add(box(0.035, 0.28, 0.70, 0.01, 0.006, 3, axis=2), WOOD, at=(x, 0.62 + 0.05 * (x + 0.8), 0), tilt=(0, turn, 3))
    # 흩어진 건초 더미. 보스의 둥근 짚단과 달리 풀빛이 돌고 묶이지 않았다.
    straw = lambda: leaf(random.uniform(0.20, 0.42), 0.045, bend=random.uniform(0.2, 0.9), fold=0.3, steps=2, round=0.4)
    m.add(clump(262, (0.76, 0.40, 0.42), straw, up=-0.15, hollow=0.88, core=0.9), STRAW, at=(-0.12, 0.90, 0))
    m.add(clump(110, (0.42, 0.26, 0.32), straw, up=-0.1, hollow=0.88, core=0.9), STRAW, at=(-0.28, 1.22, 0.02))
    for k in range(16):
        a = random.uniform(0.1, 3.0)
        m.add(straw(), STRAW, at=(-0.12 + 0.8 * math.cos(a), random.uniform(0.62, 0.80), 0.40), tilt=(random.uniform(30, 80), random.uniform(-60, 60), 0))
    for x, y, z, coat in ((0.18, 1.18, 0.33, BLUE), (-0.02, 1.22, 0.32, WHITE), (0.32, 1.05, 0.34, WHITE), (-0.56, 1.22, 0.28, BLUE), (-0.44, 1.05, 0.40, WHITE)):
        bloom(m, (x, y, z), coat, 0.11, 6, (50, random.uniform(-30, 30), 0))
    # 쇠스랑
    m.add(lathe([(0.018, 0), (0.021, 0.5), (0.018, 1.0)], 8, 0, 0.003), WOOD, at=(0.16, 0.95, 0.05), tilt=(6, 0, -24))
    m.add(hoop(0.02, 0.10, 0.006, 8, 0), IRON, at=(0.18, 1.0, 0.055), tilt=(6, 0, -24))
    for at, count in (((-0.42, 0, 0.56), 9), ((0.20, 0, 0.52), 8), ((0.66, 0, 0.34), 8), ((-0.80, 0, 0.30), 8)):
        grass(m, at, count, 0.28)


def cluster(r0, r1, h, chip=0.10):
    """가는 기둥 여덟을 묶은 고딕 기둥 토막. 위가 비스듬히 부서졌다."""
    rows = 9
    profile = [(r0 + (r1 - r0) * i / rows, h * i / rows) for i in range(rows + 1)]
    bm = lathe(profile + [(r1 * 0.78, h * 1.0), (r1 * 0.5, h * 0.96), (0, h * 0.93)], 48, 0, 0.0)
    seed = random.uniform(0, 50)
    for v in bm.verts:
        a, r = math.atan2(v.co.z, v.co.x), math.hypot(v.co.x, v.co.z)
        if r > r1 * 0.85:
            cut = 0.72 + (0.36 if round(4 * a / math.pi) % 2 == 0 else 0.26) * abs(math.cos(4 * a)) ** 0.5
            v.co.x, v.co.z = v.co.x * cut, v.co.z * cut
        if v.co.y > h * 0.85:
            v.co.y += chip * (1.3 * math.cos(a - 0.8) * r / r1 + 1.1 * noise.noise((v.co.x * 5 + seed, v.co.z * 5, 0)))
    return worn(bm, 0.010, 7)


def broken_column(m):
    m.add(box(0.82, 0.16, 0.76, 0.03, 0.014, 4), MARBLE, tilt=(0, 4, 0))
    m.add(hexed([(0.37, 0.15), (0.37, 0.24), (0.33, 0.30), (0.33, 0.36), (0.27, 0.42), (0, 0.42)], 8, 0.014, 0.008), MARBLE)
    m.add(cluster(0.28, 0.26, 1.18, 0.13), MARBLE, at=(0, 0.38, 0), tilt=(0, 15, 1.5))
    m.add(cluster(0.26, 0.25, 0.52, 0.06), MARBLE, at=(0.50, 0.23, 0.22), tilt=(0, 0, -90))
    # 잎을 새긴 기둥머리와, 부러진 뾰족아치의 돌살
    m.add(hexed([(0.17, 0), (0.19, 0.06), (0.22, 0.14), (0.29, 0.22), (0.30, 0.29), (0, 0.29)], 8, 0.014, 0.010), MARBLE, at=(-0.56, 0.10, 0.20), tilt=(24, 35, 12))
    for k in range(8):
        turn = Matrix.Rotation(math.radians(12), 3, "Z") @ Matrix.Rotation(math.radians(35), 3, "Y") @ Matrix.Rotation(math.radians(24), 3, "X")
        a = math.tau * k / 8
        way = turn @ Vector((math.cos(a), 0, math.sin(a)))
        m.add(tube([Vector((-0.56, 0.10, 0.20)) + turn @ Vector((0.19 * math.cos(a), 0.06, 0.19 * math.sin(a))), Vector((-0.56, 0.10, 0.20)) + turn @ Vector((0.27 * math.cos(a), 0.17, 0.27 * math.sin(a))), Vector((-0.56, 0.10, 0.20)) + turn @ Vector((0.33 * math.cos(a), 0.23, 0.33 * math.sin(a)))], [0.03, 0.045, 0.03], 5, 2, 0.004), MARBLE)
    m.add(tube([(-0.98, 0.04, 0.10), (-0.94, 0.42, 0.02), (-0.80, 0.74, -0.08), (-0.58, 0.98, -0.16)], [0.075, 0.07], 4, 4, 0.010), MARBLE)
    m.add(tube([(-0.90, 0.50, 0.0), (-0.72, 0.46, -0.02), (-0.66, 0.60, -0.06), (-0.74, 0.72, -0.08)], [0.04, 0.035], 4, 3, 0.006), MARBLE)
    for at, size in (((0.38, 0, 0.52), 0.18), ((-0.18, 0, 0.50), 0.13), ((-0.80, 0, 0.35), 0.15), ((0.12, 0, 0.56), 0.09)):
        m.add(rock(size * 1.2, size * 0.8, size, 3, 9), MARBLE, at=at, tilt=(0, random.uniform(0, 360), 0))
    ivy(m, [(0.46, 0.05, 0.30), (0.34, 0.30, 0.28), (0.18, 0.55, 0.25), (-0.06, 0.74, 0.29), (-0.24, 0.96, 0.17), (-0.28, 1.18, -0.02), (-0.14, 1.42, -0.23)], 0.055, 0.12)
    ivy(m, [(-0.42, 0.17, 0.30), (-0.26, 0.42, 0.24), (-0.10, 0.62, 0.27), (0.12, 0.88, 0.27), (0.24, 1.10, 0.17), (0.20, 1.40, 0.18), (0.10, 1.62, 0.10)], 0.055, 0.12)
    crown(m, (0.04, 1.60, 0.0), IVY, 26, (0.17, 0.09, 0.17), 0.15, 0.13, up=0.1)
    for at, count in (((0.72, 0, 0.45), 9), ((-0.42, 0, 0.44), 8), ((-0.74, 0, 0.05), 8), ((0.05, 0, 0.44), 6)):
        grass(m, at, count, 0.27)


def vine_curtain(m):
    # 비스듬히 뻗은 굵은 줄기에서 길이가 제각각인 가닥이 늘어진다. 윗선이 반듯하면 벽에 붙인 선반으로 보인다.
    stem = [(-0.86, -0.42, 0.02), (-0.58, -0.20, 0.07), (-0.22, -0.03, 0.06), (0.14, -0.08, 0.09), (0.46, -0.27, 0.05), (0.84, -0.36, 0.03)]
    m.add(tube(stem, [0.020, 0.040, 0.034, 0.018], 6, 3, 0.008), STEM)
    for at, count, spread in (((-0.52, -0.21, 0.07), 24, (0.26, 0.15, 0.13)), ((-0.08, -0.08, 0.08), 32, (0.30, 0.17, 0.15)), ((0.50, -0.31, 0.06), 20, (0.24, 0.13, 0.12))):
        crown(m, at, VINE, count, spread, 0.21, 0.17, up=-0.4)
    line = curve(stem, 6)
    for k, (x, long) in enumerate(((-0.80, 0.55), (-0.62, 1.25), (-0.45, 0.60), (-0.27, 1.75), (-0.10, 0.95), (0.08, 2.05), (0.24, 1.35), (0.42, 0.45), (0.58, 1.10), (0.76, 0.40))):
        root = min(line, key=lambda p: abs(p.x - x))
        path = [(x + 0.06 * math.sin(k * 1.7 + 2.6 * t), root.y - long * t, root.z + 0.02 + 0.03 * math.sin(k * 2 + 4 * t)) for t in (0, 0.35, 0.7, 1)]
        m.add(tube(path, [0.012, 0.004], 3, 1), STEM)
        count = max(2, int(long * 5.5))
        points = curve(path, count)
        for i in range(1, count * 3, 2):
            t = i / (count * 3)
            p = points[min(i, len(points) - 1)]
            big = random.uniform(0.19, 0.31) * (1 - 0.50 * t)
            m.add(broad(big, big * 0.95), VINE, at=p, tilt=(random.uniform(25, 80), (1 if i % 4 == 1 else -1) * random.uniform(10, 95), 0))
            if random.random() < 0.10:
                bloom(m, p + Vector((0.02, -0.02, 0.07)), WHITE if k % 3 else ROSE, random.uniform(0.10, 0.15), 6, (70, random.uniform(-30, 30), 0))
        m.add(leaf(0.09, 0.05, bend=0.2, steps=2), VINE, at=path[-1], tilt=(86, 0, 0))


def toadstool_ring(m):
    # 납작한 황토색 갓. 보라색에 점박이인 적과 헷갈리지 않게 가늘고 작고 주름이 보인다.
    for k, (x, z, tall, wide) in enumerate(((-0.48, 0.05, 0.24, 0.13), (-0.33, -0.16, 0.36, 0.19), (-0.06, -0.24, 0.28, 0.14), (0.16, -0.20, 0.42, 0.22), (0.41, -0.06, 0.27, 0.15), (0.50, 0.15, 0.17, 0.10), (-0.42, 0.24, 0.15, 0.09), (0.27, 0.0, 0.13, 0.075), (-0.20, 0.0, 0.12, 0.07))):
        lean = random.uniform(-0.05, 0.05)
        m.add(tube([(x, 0, z), (x + lean * 0.4, tall * 0.5, z + 0.01), (x + lean, tall, z)], [wide * 0.20, wide * 0.12, wide * 0.13], 7, 2, 0.002), STALK)
        m.add(lathe([(wide * 0.13, tall * 0.70), (wide * 0.32, tall * 0.66), (wide * 0.13, tall * 0.73)], 10, 0, 0.003), STALK, at=(x + lean * 0.7, 0, z))
        cap = lathe([(0, 0.02), (wide * 0.5, 0.0), (wide * 0.92, -0.012), (wide, -0.004), (wide * 0.97, 0.018), (wide * 0.72, wide * 0.22), (wide * 0.36, wide * 0.33), (wide * 0.14, wide * 0.43), (0, wide * 0.45)], 14, 0, wide * 0.05)
        lean_x, lean_z = random.uniform(4, 16), random.uniform(-10, 10)
        m.add(cap, CAP, at=(x + lean, tall, z), tilt=(lean_x, 0, lean_z))
        # 벗겨진 껍질이 남은 옅은 테
        m.add(lathe([(wide * 1.0, -0.006), (wide * 1.02, 0.004), (wide * 0.90, wide * 0.105), (wide * 0.86, wide * 0.10)], 14, 0, wide * 0.05), TAN, at=(x + lean, tall, z), tilt=(lean_x, 0, lean_z))
        for i in range(12):
            a = math.tau * i / 12
            m.add(spray([((0, -0.004, 0), (wide * 0.9 * math.cos(a), -0.012, wide * 0.9 * math.sin(a)), wide * 0.30)]), STALK, at=(x + lean, tall, z))
    for x, z, size in ((-0.30, -0.12, 0.42), (0.14, -0.16, 0.50), (0.42, 0.02, 0.34), (-0.46, 0.14, 0.30)):
        m.add(rock(size, 0.09, size * 0.7, 2, 9, 0.2, 0.3), paint("bark", *MOSS), at=(x, 0, z))
    for k in range(5):
        frond(m, (-0.10, 0, -0.30), k * 72, random.uniform(0.26, 0.40), 0.14, 70, 8)
    for at, count in (((-0.52, 0, -0.08), 7), ((0.02, 0, -0.10), 6), ((0.56, 0, 0.0), 7), ((0.30, 0, 0.20), 5), ((-0.26, 0, 0.26), 5)):
        grass(m, at, count, 0.17)
    m.add(rock(0.17, 0.11, 0.14, 3), ROCK, at=(0.02, 0, 0.05))


def iron_fence(m):
    # 양 끝은 갓을 쓴 돌기둥, 사이는 창끝 달린 쇠살이다. 하나는 휘고 하나는 부러졌다.
    for x in (-0.80, 0.78):
        m.add(box(0.24, 0.12, 0.24, 0.016, 0.008, 2), STONE, at=(x, -0.02, -0.02))
        m.add(box(0.18, 0.82, 0.18, 0.018, 0.010, 4, axis=1), STONE, at=(x, 0.08, -0.02), tilt=(0, 0, 1.5 if x < 0 else -2))
        m.add(hexed([(0.13, 0.88), (0.13, 0.93), (0.03, 1.05), (0, 1.05)], 4, 0.010, 0.004), STONE, at=(x, 0, -0.02))
        m.add(lathe([(0.03, 1.03), (0.065, 1.08), (0.055, 1.13), (0, 1.18)], 8, 0, 0.002), STONE, at=(x, 0, -0.02))
    for y in (0.20, 0.72):
        m.add(box(1.42, 0.035, 0.03, 0.006, 0.002, 4), IRON, at=(-0.01, y, 0))
    for k in range(9):
        x, tall = -0.62 + 0.152 * k, 0.88 + 0.05 * (k % 2)
        if k == 6:
            tall = 0.50
        lean = (0, 0, -9) if k == 3 else (0, 0, 0)
        m.add(lathe([(0.013, 0.04), (0.013, tall - 0.13)], 6, 0, 0.001), IRON, at=(x, 0, 0), tilt=lean)
        if k != 6:
            top = Matrix.Rotation(math.radians(lean[2]), 3, "Z") @ Vector((0, tall - 0.14, 0))
            m.add(lathe([(0.013, 0), (0.034, 0.035), (0.026, 0.06), (0, 0.15)], 4, 0, 0), IRON, at=Vector((x, 0, 0)) + top, tilt=lean)
    for k in range(4):
        x = -0.47 + 0.304 * k
        m.add(tube([(x - 0.07, 0.74, 0.01), (x - 0.045, 0.60, 0.01), (x, 0.53, 0.01), (x + 0.045, 0.60, 0.01), (x + 0.07, 0.74, 0.01)], 0.010, 4, 2), IRON)
        m.add(hoop(0.035, 0.016, 0.012, 10, 0), IRON, at=(x, 0.63, 0.01), tilt=(90, 0, 0))
    ivy(m, [(-0.70, 0.02, 0.14), (-0.62, 0.32, 0.10), (-0.42, 0.58, 0.07), (-0.20, 0.70, 0.07), (0.02, 0.78, 0.06), (0.26, 0.74, 0.07), (0.44, 0.60, 0.07)], 0.05, 0.13)
    ivy(m, [(-0.74, 0.02, 0.15), (-0.80, 0.42, 0.12), (-0.70, 0.74, 0.12), (-0.52, 0.80, 0.07), (-0.34, 0.76, 0.08)], 0.055, 0.13)
    crown(m, (-0.60, 0.74, 0.03), IVY, 30, (0.22, 0.16, 0.12), 0.15, 0.13)
    for x, y, z in ((-0.62, 0.86, 0.16), (-0.44, 0.72, 0.15), (-0.76, 0.62, 0.18), (0.14, 0.78, 0.12)):
        bloom(m, (x, y, z), ROSE, 0.15, 6, (66, random.uniform(-30, 30), 0))
        bloom(m, (x, y, z + 0.012), ROSE, 0.09, 5, (70, random.uniform(-30, 30), 0))
    for k in range(8):
        grass(m, (-0.78 + 0.22 * k, 0, random.uniform(0.06, 0.14)), 5, random.uniform(0.16, 0.30))


def bee_hive(m):
    for x in (-0.28, 0.28):
        for z in (-0.17, 0.17):
            m.add(box(0.07, 0.50, 0.07, 0.012, 0.006, 3, axis=1), GREY, at=(x, 0, z), tilt=(math.copysign(4, z), 0, math.copysign(-4, x) * -1))
    m.add(box(0.60, 0.05, 0.045, 0.01, 0.004, 3), GREY, at=(0, 0.20, 0.18))
    for k in range(3):
        m.add(plank(0.86, 0.185, 0.045, cuts=5), WOOD, at=(-0.43, 0.48, -0.19 + 0.19 * k), tilt=(0, random.uniform(-2, 2), 0))
    # 짚을 똬리 틀어 쌓은 벌통
    y = 0.53
    for k in range(9):
        t = k / 8
        r = 0.275 * math.sqrt(max(0.03, 1 - (max(0, t - 0.22) / 0.80) ** 2.1)) - 0.012 * (k == 0)
        turns = 26
        ring = [(r * math.cos(math.tau * i / turns), y + 0.032, r * math.sin(math.tau * i / turns)) for i in range(turns + 1)]
        coil = tube(ring, 0.038, 8, 1)
        grain, _, _ = layers(coil)
        for v in coil.verts:
            long, a, b = v[grain]
            # 똬리를 비스듬히 묶은 끈
            v[grain] = (long, 0.35 + 0.65 * abs(math.cos(long * 36 + math.atan2(b, a) * 0.6)), 0)
        m.add(coil, SKEP)
        y += 0.062 - 0.012 * t
    m.add(lathe([(0.26, 0.54), (0.26, 0.68), (0.20, 0.86), (0.10, 0.98), (0, 1.0)], 18, 0, 0), SKEP)
    m.add(tube([(0, y - 0.03, 0), (0.02, y + 0.06, 0), (0.05, y + 0.08, 0)], 0.022, 7, 3), SKEP)
    m.add(lathe([(0.062, 0), (0.055, 0.02), (0, 0.02)], 14, 0, 0, squash=0.8), DARK, at=(0, 0.605, 0.30), tilt=(84, 0, 0))
    m.add(hoop(0.056, 0.035, 0.022, 14, 0.003), WOOD, at=(0, 0.605, 0.305), tilt=(84, 0, 0), size=(1, 0.8, 1))
    m.add(box(0.20, 0.018, 0.13, 0.005, 0.002), WOOD, at=(0, 0.535, 0.36), tilt=(6, 0, 0))
    # 비를 막는 작은 지붕
    for s in (-1, 1):
        m.add(box(0.05, 0.86, 0.05, 0.01, 0.005, 4, axis=1), GREY, at=(s * 0.38, 0.50, -0.16))
        for k in range(3):
            m.add(box(0.215, 0.028, 0.60, 0.008, 0.005, 4, axis=2), GREY if k % 2 else WOOD, at=(s * (0.09 + 0.155 * k), 1.51 - 0.092 * k, -0.02), tilt=(0, 0, -34 * s))
    m.add(box(0.80, 0.05, 0.05, 0.01, 0.004, 3), GREY, at=(0, 1.26, -0.16))
    m.add(tube([(0, 1.565, -0.34), (0, 1.565, 0.31)], 0.035, 8, 3, 0.004), WOOD)
    # 받침 위의 꿀단지와 연기통
    m.add(lathe(rounded([(0.05, 0), (0.075, 0.04), (0.07, 0.10), (0.05, 0.12), (0.055, 0.135)]), 14, 0, 0.001), GLAZE, at=(0.33, 0.525, 0.14))
    m.add(lathe([(0.062, 0), (0.05, 0.03), (0, 0.045)], 12, 0, 0.003), HEMP, at=(0.33, 0.655, 0.14))
    # 벌
    for x, y, z, turn in ((0.10, 0.72, 0.33, 30), (-0.14, 0.62, 0.34, -50), (-0.05, 0.86, 0.29, 80), (0.17, 0.90, 0.26, 10)):
        m.add(lathe(rounded([(0, -0.025), (0.013, -0.01), (0.013, 0.012), (0, 0.025)], 2), 7, 0, 0), YELLOW, at=(x, y, z), tilt=(0, 0, turn))
        m.add(hoop(0.0125, 0.010, 0.003, 7, 0), DARK, at=(x, y, z), tilt=(0, 0, turn))
        m.add(spray([((0, 0, 0), (0.035, 0.012, 0.02), 0.018), ((0, 0, 0), (-0.035, 0.012, 0.02), 0.018)]), WHITE, at=(x, y, z), tilt=(0, 0, turn))
    for k in range(4):
        x = (-0.40, -0.28, 0.36, 0.46)[k]
        tall = random.uniform(0.28, 0.40)
        m.add(spray([((x, 0, 0.2), (x * 1.05, tall, 0.24), 0.02), ((x, 0.05, 0.2), (x + 0.08, 0.2, 0.26), 0.05)], lambda p: Vector((0, 0, 1))), FERN)
        bloom(m, (x * 1.05, tall, 0.24), (BLUE, WHITE, YELLOW, BLUE)[k], 0.13, 6, (40, random.uniform(-30, 30), 0))
    for at in ((-0.36, 0, 0.26), (0.32, 0, 0.26), (0.02, 0, 0.24)):
        grass(m, at, 8, 0.24)


ATLASES = [
    ["OakTree", "HayCart", "VineCurtain", "BeeHive"],
    ["Shrub", "FernClump", "GrassTuft", "Wildflowers"],
    ["StoneLantern", "Boulder", "BrokenColumn", "MossyLog"],
    ["ClayPots", "Barrels", "ToadstoolRing", "IronFence"],
]

build({
    "OakTree": oak_tree, "Shrub": shrub, "FernClump": fern_clump, "GrassTuft": grass_tuft, "Wildflowers": wildflowers, "Boulder": thrifty(boulder, 0.6), "MossyLog": mossy_log, "StoneLantern": thrifty(stone_lantern, 0.6),
    "ClayPots": thrifty(clay_pots, 0.6), "Barrels": thrifty(barrels, 0.6), "HayCart": thrifty(hay_cart, 0.55), "BrokenColumn": thrifty(broken_column, 0.6), "VineCurtain": vine_curtain, "ToadstoolRing": thrifty(toadstool_ring, 0.5), "IronFence": thrifty(iron_fence, 0.6), "BeeHive": thrifty(bee_hive, 0.5),
}, ATLASES, hanging={"VineCurtain"})
