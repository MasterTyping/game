"""수정 온실의 지도에 놓는 것: 비단 커튼, 해와 달의 부조, 물길과 이무깃돌, 큰 장미, 유리 지붕의 살, 거울 틀. 잔디밭 옆면의 풀과 갓돌도 여기서 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/conservatory.py -- \\
    game/assets/dressing/conservatory.glb [미리보기.png] [만들 모형 이름 ...]

- 칠과 그늘은 gothic.py와 같다. 텍스처 없이 정점 색만 쓴다.
- 축마다 원점에서 가장 먼 거리가 1이 되게 줄여 내보낸다. 그래야 dressing.rs가 GLB 부품의 크기를 바로 안다.
  본래 크기는 노드의 배율로 남기고 `REACH`로도 찍어 주니, src/crystal.rs의 `reach`에 옮겨 적는다. 다르면 시험이 알려 준다.
- flat인 것은 벽에 붙인 듯 만든 다음 앞이 위를 보게 눕힌다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
import gothic
from gothic import *
from kit import clump, merge, layers, rope, solid

BRASS = (0xA9803A, 0x9C7432, 0xB78C44)
GILT = (0xC49A4C, 0xB48A40)
OLD = (0x6E5530, 0x7C6238)
STONES = (0x6F7672, 0x7C827A, 0x626C6C, 0x868878)
PALE = (0x9A978A, 0xA8A393, 0x8C8B82)
ENAMEL = (0x1B2C52, 0x20345E)
SILVER = (0xA9B4C2, 0x98A6B8)
IVY = (0x2F5A34, 0x3C6B3A, 0x27502F, 0x4C7A3E)
STEM = (0x3A3A24, 0x4A4028)
VELVET = (0x8C8C8C, 0x858585, 0x939393)
TRIMMING = (0xE8D8B0,)
GEM = (0xFFFFFF, 0xE6E0F0, 0xD4D8F4)


class Piece(Part):
    def add(self, bm, colors, *a, fade=None, **k):
        """fade(자리)는 색에 곱하는 밝기나 (r, g, b)다."""
        first = len(self.bm.faces)
        super().add(bm, colors, *a, **k)
        if fade:
            self.bm.faces.ensure_lookup_table()
            for f in self.bm.faces[first:]:
                for l in f.loops:
                    by = fade(l.vert.co)
                    by = by if isinstance(by, (tuple, list)) else (by,) * 3
                    l[self.paint] = (*(l[self.paint][k] * by[k] for k in range(3)), 1)

    def finish(self, flat=False, soft=False, **k):
        super().finish(**k)
        if soft:
            # 천과 꽃잎은 접힌 데도 매끈하다.
            made[-1].select_set(True)
            bpy.ops.object.shade_smooth_by_angle(angle=math.radians(75))
            made[-1].select_set(False)
        mesh = made[-1].data
        if flat:
            mesh.transform(Matrix.Rotation(-math.pi / 2, 4, "X"))
        far = [max(abs(v.co[k]) for v in mesh.vertices) for k in range(3)]
        mesh.transform(Matrix.Diagonal([1 / max(f, 1e-3) for f in far] + [1]))
        made[-1]["back"] = [*far, float(flat)]
        made[-1].scale = far
        print(f"REACH {self.name} => ({far[0]:.3f}, {far[2]:.3f}, {far[1]:.3f}),", flush=True)


# ---- 조각

def slab(outline, low, high, b=0.02):
    """윤곽(반시계)을 앞으로 밀어 낸 판. 앞 모서리를 b만큼 깎는다."""
    p = [Vector(q) for q in outline]
    n = len(p)
    inner = []
    for i, q in enumerate(p):
        a, c = (q - p[i - 1]).normalized(), (p[(i + 1) % n] - q).normalized()
        side = Vector((-(a + c).y, (a + c).x))
        side = side.normalized() if side.length > 1e-4 else Vector((-a.y, a.x))
        inner.append(q + side * b)
    points = [(*q, low) for q in p] + [(*q, high - b) for q in p] + [(*q, high) for q in inner]
    ring = [(k, (k + 1) % n) for k in range(n)]
    return bent(points, [(o + a, o + c, o + n + c, o + n + a) for o in (0, n) for a, c in ring] + [tuple(range(2 * n, 3 * n))])


def turned(points, angle, at=(0, 0)):
    c, s = math.cos(math.radians(angle)), math.sin(math.radians(angle))
    return [(at[0] + x * c - y * s, at[1] + x * s + y * c) for x, y in points]


def disc(r, n=48):
    return [(r * math.cos(math.tau * k / n), r * math.sin(math.tau * k / n)) for k in range(n)]


def ring(r, wide, low, high, n=56):
    """둥근 쇠시리"""
    return mould([(x, y) for x, y in disc(r, n)][::-1], [(-wide / 2, low), (-wide / 2, (low + high) / 2), (-wide * 0.2, high), (wide * 0.2, high), (wide / 2, (low + high) / 2), (wide / 2, low)], True)


def star(r, points=8, thin=0.38):
    return [(q * math.cos(math.pi * k / points + math.pi / 2), q * math.sin(math.pi * k / points + math.pi / 2)) for k in range(points * 2) for q in [r if k % 2 == 0 else r * thin]]


def aimed(bm, at, aim, face=UP):
    z = Vector(aim).normalized()
    y = Vector(face) - z * Vector(face).dot(z)
    y = y.normalized() if y.length > 1e-3 else Vector((0, 0, 1))
    bm.transform(Matrix.Translation(at) @ Matrix((y.cross(z), y, z)).transposed().to_4x4())
    return bm


def climbing(m, path, every, size, out=(0, 0, 1), thick=0.016):
    m.add(tube(path, [thick, thick * 0.6], 5, 3), STEM)
    pile, left, side = bmesh.new(), 0.0, 1
    layers(pile)
    points = curve(path, 6)
    out = Vector(out)
    for a, b in zip(points, points[1:]):
        way = (b - a).normalized()
        left += (b - a).length
        while left > every:
            left, side = left - every, -side
            big = size * random.uniform(0.7, 1.3)
            aim = way.cross(out) * side + way * random.uniform(-0.3, 0.6) + out * random.uniform(0.15, 0.7) - UP * 0.45
            merge(pile, aimed(leaf(big, big * 0.9, 0.6, 0.25, 2, round=0.4), b + out * random.uniform(0, 0.05), aim, out + UP * 0.5))
    m.add(pile, IVY, loose=True)


def petal(wide, long, cup, curl):
    """뿌리가 원점이고 +y로 뻗어 앞(+z)으로 오므라든 꽃잎. curl은 끝이 바깥으로 말리는 정도다."""
    rows, columns = 5, 4
    bm = bmesh.new()
    grid = []
    for j in range(rows + 1):
        t = j / rows
        w = wide / 2 * (0.22 + 0.78 * math.sin(math.pi * min(t * 0.72, 0.5) if t < 0.7 else math.pi * (0.5 + (t - 0.7) * 1.15)))
        row = []
        for i in range(columns + 1):
            s = i / columns * 2 - 1
            z = cup * math.sin(t * 1.9) + abs(s) ** 2 * wide * 0.20 * (1 - t * 0.6) - curl * max(t - 0.62, 0) ** 2 * 5
            row.append(bm.verts.new((s * w, long * (t - 0.05 * s * s * t) + (0.03 * long if t == 1 and i == columns // 2 else 0), z)))
        grid.append(row)
    for a, b in zip(grid, grid[1:]):
        for i in range(columns):
            bm.faces.new((a[i], a[i + 1], b[i + 1], b[i]))
    return bm


def crystal(r, h, sides=6):
    """모서리를 깎은 수정 기둥. 원점이 뿌리다."""
    lean = Vector((random.uniform(-0.3, 0.3) * r, 0, random.uniform(-0.3, 0.3) * r))
    angles = [math.tau * (k + random.uniform(-0.2, 0.2)) / sides for k in range(sides)]
    def level(size, y, rough=0.0):
        return [Vector((r * size * math.cos(a), y + rough * h * math.cos(a * 2 + lean.x * 50), r * size * math.sin(a))) for a in angles]
    bm = loft([level(0.7, 0), level(1, h * 0.52), level(0.9, h * 0.76, 0.06), [p + lean for p in level(0.12, h)]])
    bmesh.ops.bevel(bm, geom=[e for e in bm.edges if e.is_manifold and e.calc_face_angle() > 0.2], offset=r * 0.09, segments=1, affect="EDGES", clamp_overlap=True)
    return bm


# ---- 커튼 회랑

def drape(m):
    """창의 왼쪽에 드리워 끈으로 묶은 벨벳 한 폭. 원점은 가운데다. 흰 천이라 게임에서 물들인다."""
    wide, tall, columns, rows = 1.5, 7.0, 44, 20
    bm = bmesh.new()
    grid = []
    for j in range(rows + 1):
        t = j / rows
        # 위에서 72% 내려온 자리에서 벽 쪽으로 묶는다.
        tied = math.exp(-((t - 0.72) / (0.17 if t < 0.72 else 0.10)) ** 2)
        w = wide * (1 - 0.62 * tied) * (1.0 if t < 0.72 else 0.98)
        row = []
        for i in range(columns + 1):
            s = i / columns
            x = -wide / 2 + s * w + 0.02 * math.sin(s * 23 + t * 4)
            a = s * math.tau * 5.5 + math.sin(t * 2.2 + s * 4) * 0.45
            fold = (0.5 + 0.5 * math.sin(a)) ** 0.75 * (0.13 + 0.09 * t) * (1 - 0.35 * tied) + 0.10 * tied
            row.append(bm.verts.new((x, tall / 2 - tall * t + (0.05 * math.sin(a) if t == 1 else 0.10 * math.sin(s * 9) * tied), 0.04 + fold)))
        grid.append(row)
    for a, b in zip(grid, grid[1:]):
        for i in range(columns):
            bm.faces.new((a[i], b[i], b[i + 1], a[i + 1]))
    # 골은 짙고 등은 결을 따라 빛난다. 밑단에는 옅은 비단 띠를 둘렀다.
    m.add(bm, VELVET, fade=lambda p: (0.42 + 3.4 * max(p.z - 0.04, 0)) * (1.0 if p.y > -3.1 else 1.9 if p.y > -3.34 else 1.25))


def curtain_rod(m):
    """벽에서 나온 까치발에 걸친 놋쇠 봉. 고리가 커튼을 문다."""
    z, half = 0.17, 3.45
    m.add(tube([(-half, 0, z), (half, 0, z)], 0.055, 10, 1), BRASS)
    for side in (-1, 1):
        m.add(lathe([(0.05, 0), (0.10, 0.04), (0.06, 0.09), (0.05, 0.13), (0.13, 0.24), (0.15, 0.33), (0.11, 0.43), (0.03, 0.50), (0.045, 0.55), (0, 0.62)], 10, wear=0), GILT, (side * half, 0, z), (0, 0, -90 * side))
        for turn in range(0, 360, 60):
            m.add(leaf(0.26, 0.12, 0.5, 0.3, 3), GILT, (side * (half + 0.10), 0, z), (turn, 90 * side, 0))
        m.add(slab([(-0.13, -0.32), (0.0, -0.44), (0.13, -0.32), (0.13, 0.16), (0.0, 0.28), (-0.13, 0.16)], 0, 0.04, 0.015), OLD, (side * 3.28, 0, 0))
        m.add(tube([(side * 3.28, -0.28, 0.02), (side * 3.28, -0.30, 0.13), (side * 3.28, -0.16, 0.20), (side * 3.28, -0.03, z)], [0.03, 0.045], 7, 3), BRASS)
        for k in range(8):
            m.add(lathe([(0.075, -0.018), (0.105, -0.018), (0.105, 0.018), (0.075, 0.018), (0.075, -0.018)], 10, wear=0), GILT, (side * (1.85 + k * 0.18), -0.02, z), (0, 0, 90 + random.uniform(-12, 12)))


def tassel(m):
    """커튼을 묶은 꼰 끈과 술. 원점은 묶은 자리다."""
    m.add(rope([(-0.42, 0.10, 0.0), (-0.30, 0.02, 0.24), (0.0, -0.05, 0.33), (0.26, 0.0, 0.24), (0.34, 0.06, 0.02)], 0.042, 7, 4), GILT)
    for x, long in ((-0.02, 0.0), (0.12, -0.16)):
        m.add(rope([(x, -0.04, 0.33), (x + 0.01, -0.2, 0.36), (x, -0.36 + long, 0.35)], 0.022, 5, 3), GILT)
        m.add(lathe([(0.02, 0.02), (0.075, -0.03), (0.085, -0.09), (0.04, -0.14), (0.07, -0.17), (0.115, -0.46), (0.0, -0.45)], 12, wear=0.008), BRASS, (x, -0.34 + long, 0.35))
        for k in range(12):
            a = math.tau * k / 12
            m.add(tube([(math.cos(a) * 0.07, -0.18, math.sin(a) * 0.07), (math.cos(a) * 0.125, -0.52, math.sin(a) * 0.125)], [0.016, 0.012], 4, 1), GILT if k % 2 else OLD, (x, -0.34 + long, 0.35))


# ---- 달과 해의 집

def medallion(m, r, enamel):
    m.add(slab(disc(r, 56), 0, 0.030, 0.012), STONES, loose=False)
    m.add(slab(disc(r * 0.93, 56), 0.0, 0.034, 0.004), enamel)
    m.add(ring(r * 0.965, r * 0.045, 0.02, 0.055), BRASS)
    m.add(ring(r * 0.80, r * 0.022, 0.02, 0.050), BRASS)
    # 눈금. 네 방위는 백합, 사이는 짧은 금과 네 잎이다.
    for k in range(48):
        long = 0.10 if k % 4 else 0.0
        if long:
            m.add(slab([(-0.012 * r, r * 0.835), (0.012 * r, r * 0.835), (0.012 * r, r * (0.87 + 0.03 * (k % 2 == 0))), (-0.012 * r, r * (0.87 + 0.03 * (k % 2 == 0)))], 0.03, 0.044, 0.003), BRASS, tilt=(0, 0, 7.5 * k))
        else:
            m.add(slab(turned(star(r * 0.05, 4, 0.45), 0, (0, r * 0.872)), 0.03, 0.048, 0.005), GILT, tilt=(0, 0, 7.5 * k))


def features(m, size, colors, dark, x=0.0):
    """부조 얼굴: 감은 듯 뜬 눈, 콧날, 입술, 볼."""
    line = lambda path, r, c=colors: m.add(tube([(x + a * size, b * size, z) for a, b, z in path], [r * size * 0.5, r * size, r * size * 0.4], 6, 4), c)
    for side in (-1, 1):
        line([(side * 0.52, 0.24, 0.05), (side * 0.32, 0.36, 0.062), (side * 0.11, 0.24, 0.060), (side * 0.08, 0.02, 0.066), (side * 0.13, -0.14, 0.060)], 0.035)
        line([(side * 0.48, 0.10, 0.052), (side * 0.30, 0.20, 0.064), (side * 0.14, 0.09, 0.056)], 0.026)
        line([(side * 0.46, 0.08, 0.052), (side * 0.30, 0.02, 0.060), (side * 0.15, 0.07, 0.056)], 0.020)
        m.add(slab(turned([(a * 0.12 * size, b * 0.045 * size) for a, b in disc(1, 12)], 0, (x + side * 0.30 * size, 0.10 * size)), 0.04, 0.058, 0.004), dark)
    m.add(slab([(x - 0.09 * size, -0.16 * size), (x + 0.09 * size, -0.16 * size), (x + 0.035 * size, 0.20 * size), (x - 0.035 * size, 0.20 * size)], 0.04, 0.074, 0.016), colors, shade=1.12)
    line([(-0.24, -0.33, 0.052), (-0.08, -0.29, 0.064), (0.0, -0.31, 0.062), (0.08, -0.29, 0.064), (0.24, -0.33, 0.052)], 0.030)
    line([(-0.20, -0.36, 0.052), (0.0, -0.42, 0.064), (0.20, -0.36, 0.052)], 0.034)
    line([(-0.20, -0.345, 0.056), (0.0, -0.355, 0.062), (0.20, -0.345, 0.056)], 0.012, dark)


def sun_relief(m):
    """바닥에 박은 해. 곧은 빛살과 물결치는 빛살이 번갈아 뻗는다."""
    r = 2.7
    medallion(m, r, (0x6E2A22, 0x64261F))
    for k in range(16):
        a = 22.5 * k
        if k % 2 == 0:
            ray = [(-0.20, 0.86), (0.20, 0.86), (0.0, 2.06)]
            m.add(slab(ray, 0.03, 0.050, 0.012), GILT, tilt=(0, 0, a))
            m.add(slab([(-0.03, 1.0), (0.03, 1.0), (0.0, 1.80)], 0.045, 0.058, 0.006), OLD, tilt=(0, 0, a))
        else:
            sway = lambda t: 0.11 * math.sin(t * 8.5)
            left = [(sway(t) - 0.15 * (1 - t) ** 0.7, 0.86 + 1.08 * t) for t in (k / 9 for k in range(9))]
            right = [(sway(t) + 0.15 * (1 - t) ** 0.7, 0.86 + 1.08 * t) for t in (k / 9 for k in range(9))]
            m.add(slab(right + [(sway(1), 1.94)] + left[::-1], 0.03, 0.046, 0.008), BRASS, tilt=(0, 0, a))
    m.add(ring(0.90, 0.10, 0.03, 0.062, 40), GILT)
    m.add(slab(disc(0.86, 40), 0.03, 0.045, 0.01), GILT, fade=lambda p: 1.1 - 0.3 * (p.x ** 2 + p.y ** 2))
    features(m, 0.86, GILT, (0x4A2A18,))


def moon_relief(m):
    """바닥에 박은 달. 얼굴이 있는 초승달을 별이 둘렀다."""
    r = 2.45
    medallion(m, r, ENAMEL)
    # 바깥 원과 안쪽 원이 만나는 두 끝 사이의 초승달
    R, q, off = 1.70, 1.42, 0.62
    x = (R * R - q * q + off * off) / (2 * off)
    y = math.sqrt(R * R - x * x)
    a, b = math.degrees(math.atan2(y, x)), math.degrees(math.atan2(y, x - off))
    outer = arc(0, 0, R, a, 360 - a, 34)
    inner = arc(off, 0, q, 360 - b, b, 30)[1:-1]
    m.add(slab(outer + inner, 0.03, 0.052, 0.016), SILVER, fade=lambda p: 0.80 + 0.22 * math.hypot(p.x, p.y))
    # 안쪽 가장자리로 내민 옆얼굴
    face = [(-0.80, 0.52), (-0.66, 0.44), (-0.70, 0.22), (-0.42, 0.02), (-0.47, -0.05), (-0.62, -0.08), (-0.52, -0.17), (-0.60, -0.23), (-0.53, -0.32), (-0.66, -0.40), (-0.58, -0.54), (-0.74, -0.66), (-0.95, -0.50), (-1.0, 0.0), (-0.95, 0.4)]
    m.add(slab(face[::-1], 0.03, 0.062, 0.014), SILVER, shade=1.08)
    m.add(tube([(-1.02, 0.30, 0.055), (-0.90, 0.36, 0.064), (-0.74, 0.30, 0.062)], [0.012, 0.022, 0.010], 5, 3), OLD)
    m.add(tube([(-1.00, 0.16, 0.055), (-0.88, 0.12, 0.066), (-0.76, 0.17, 0.062)], [0.010, 0.020, 0.010], 5, 3), OLD)
    m.add(tube([(-0.78, -0.26, 0.060), (-0.66, -0.23, 0.066), (-0.56, -0.23, 0.062)], [0.006, 0.014, 0.010], 5, 3), OLD)
    for k in range(5):
        # 머리카락처럼 등을 따라 흐르는 금
        t = 1.12 + 0.12 * k
        m.add(tube([(math.cos(math.radians(d)) * t, math.sin(math.radians(d)) * t, 0.052) for d in range(110 + k * 5, 252 - k * 5, 14)], [0.006, 0.014, 0.006], 4, 1), OLD if k % 2 else GILT)
    for x, y, size, n in ((0.55, 0.0, 0.42, 8), (1.15, 0.72, 0.22, 6), (1.35, -0.40, 0.26, 8), (0.55, -0.72, 0.17, 5), (0.35, 0.78, 0.18, 6), (0.95, -1.12, 0.15, 5), (1.0, 1.32, 0.14, 5), (1.62, 0.22, 0.13, 5)):
        m.add(slab(turned(star(size, n), 0, (x, y)), 0.03, 0.054, 0.010), GILT)


def rose_inlay(m):
    """무대 바닥의 장미창 무늬. 공격의 표시가 묻히지 않게 색을 눌렀다."""
    r = 4.6
    m.add(slab(disc(r, 72), 0, 0.022, 0.010), STONES)
    m.add(ring(r * 0.965, 0.16, 0.01, 0.040, 72), PALE)
    m.add(ring(1.30, 0.12, 0.01, 0.040, 40), PALE)
    for k in range(8):
        tint = (0x7E4F58, 0x744852) if k % 2 else (0x5E5876, 0x565070)
        outline = [(0.0, 1.42), (0.42, 1.75), (0.92, 2.45), (1.16, 3.15), (0.98, 3.75), (0.52, 4.08), (0.0, 4.26)]
        outline = outline + [(-x, y) for x, y in outline[-2:0:-1]]
        # 뾰족한 밑을 빼고 둥글린다.
        outline = [(v.x, v.y) for v in curve([(x, y, 0) for x, y in outline + outline[:1]], 3)[:-1]]
        m.add(slab(outline, 0.015, 0.030, 0.012), tint, tilt=(0, 0, 45 * k))
        m.add(bar([*outline, outline[0]][::-1], 0.10, 0.015, 0.042), PALE, tilt=(0, 0, 45 * k))
        m.add(bar(foils(0, 3.05, 0.52, 3, 0.52, 5), 0.06, 0.02, 0.040, True), PALE, tilt=(0, 0, 45 * k))
        m.add(slab(turned(disc(0.20, 14), 0, (0, 4.02)), 0.015, 0.036, 0.01), (0x3C6666,), tilt=(0, 0, 45 * k + 22.5))
    for n, (count, big, tint) in enumerate(((8, 1.16, (0x7E4F58,)), (6, 0.80, (0x915E62,)), (5, 0.48, (0xA47270,)))):
        for k in range(count):
            shape = [(0, 0), (0.30 * big, 0.45 * big), (0.34 * big, 0.80 * big), (0.0, big), (-0.34 * big, 0.80 * big), (-0.30 * big, 0.45 * big)]
            m.add(slab(shape, 0.015, 0.026 + 0.006 * n, 0.010), tint, tilt=(0, 0, 360 / count * (k + n * 0.5)), shade=random.uniform(0.85, 1.1))
    m.add(slab(disc(0.17, 14), 0.02, 0.046, 0.02), GILT)


# ---- 물

def lily_pads(m):
    """물에 뜬 연잎 셋과 연꽃. 갈라진 잎에 잎맥이 돋았다."""
    for x, y, r, turn in ((-0.42, 0.10, 0.62, 200), (0.46, 0.34, 0.50, 320), (0.22, -0.52, 0.40, 80)):
        bm = bmesh.new()
        middle = bm.verts.new((0, 0, 0.012))
        rows = []
        n = 26
        for t, z in ((0.55, 0.022), (0.93, 0.028), (1.0, 0.062)):
            rows.append([bm.verts.new((r * t * math.cos(a) * (1 + 0.03 * math.sin(a * 7)), r * t * math.sin(a) * (1 + 0.03 * math.sin(a * 7)), z + (0.010 if k % 2 else 0) * t)) for k in range(n + 1) for a in [math.radians(turn + 13 + 334 * k / n)]])
        for k in range(n):
            bm.faces.new((middle, rows[0][k], rows[0][k + 1]))
            for a, b in zip(rows, rows[1:]):
                bm.faces.new((a[k], b[k], b[k + 1], a[k + 1]))
        m.add(bm, (0x3E6B48, 0x4A7A50), (x, y, 0), fade=lambda p, x=x, y=y, r=r: ((1.25, 0.95, 0.75) if math.hypot(p.x - x, p.y - y) > r * 0.97 else 0.75 + 0.4 * math.hypot(p.x - x, p.y - y) / r))
        for k in range(9):
            a = math.radians(turn + 28 + 38 * k)
            m.add(tube([(x, y, 0.018), (x + r * 0.5 * math.cos(a), y + r * 0.5 * math.sin(a), 0.030), (x + r * 0.9 * math.cos(a), y + r * 0.9 * math.sin(a), 0.034)], [0.014, 0.004], 4, 1), (0x86A070,))
    for x, y, s in ((0.02, -0.02, 1.0), (0.66, -0.20, 0.55)):
        for count, lift, big in ((8, 18, 0.34), (7, 45, 0.29), (5, 68, 0.22)):
            for k in range(count):
                bm = petal(0.17 * s * big / 0.34, big * s, 0.05 * s, -0.02)
                bm.transform(Matrix.Rotation(math.radians(360 / count * k + lift), 4, "Z") @ Matrix.Rotation(math.radians(lift), 4, "X"))
                m.add(bm, (0xC890A4, 0xD6A6B2), (x, y, 0.04), fade=lambda p, x=x, y=y: 0.75 + 1.1 * math.hypot(p.x - x, p.y - y))
        m.add(lathe([(0.05 * s, 0), (0.065 * s, 0.06 * s), (0, 0.08 * s)], 8, wear=0), GILT, (x, y, 0.06), (90, 0, 0))


def kerb(m):
    """물길 가의 다듬은 돌. x로 2m다. 밟고 지나가는 것이라 얇다."""
    x = -1.0
    for w in (0.46, 0.58, 0.42, 0.54):
        m.add(slab([(x + 0.008, -0.13), (x + w - 0.008, -0.13), (x + w - 0.008, 0.13), (x + 0.008, 0.13)], 0, random.uniform(0.046, 0.056), 0.016), PALE if random.random() < 0.4 else STONES, shade=random.uniform(0.85, 1.1))
        x += w


def jamb(m):
    """폭포 옆의 돌기둥 한 마디. 높이가 3이고 이어 쌓는다."""
    y = 0.0
    for k in range(7):
        h = 3.0 / 7
        m.add(block((0.54, 0.44)[k % 2], h - 0.014, 0.20 * random.uniform(0.92, 1.08), 0.022), STONES if k % 3 else PALE, (0, y, 0), shade=random.uniform(0.85, 1.1))
        y += h
    m.add(drum([(0.10, 0), (0.10, 1.44), (0.135, 1.46), (0.135, 1.54), (0.10, 1.56), (0.10, 3.0)], 8), PALE, (0, 0, 0.18))


def lion(m, at, size, throat=True):
    """입을 벌린 사자의 얼굴과 갈기"""
    x0, y0, z0 = at
    for count, r, big, rise, lean in ((17, 0.30, 0.42, 0.10, 0), (15, 0.25, 0.32, 0.20, 12), (13, 0.20, 0.24, 0.27, 5)):
        for k in range(count):
            a = math.radians(360 / count * k + lean + random.uniform(-5, 5))
            way = Vector((math.cos(a), math.sin(a), 0))
            # 갈기는 한쪽으로 말리며 뻗는다.
            bm = aimed(leaf(big * random.uniform(0.9, 1.1), 0.17, 0.5, 0.5, 4, round=0.38), way * r + Vector((0, 0, rise)), way + Vector((-way.y, way.x, 0)) * 0.35 + Vector((0, 0, 0.25)), (0, 0, 1))
            m.add(bm, STONES if count > 13 else PALE, at, size=size, shade=random.uniform(0.8, 1.05))
    bump = lambda x, y, cx, cy, w, h: math.exp(-((x - cx) / w) ** 2 - ((y - cy) / h) ** 2)
    def high(x, y):
        z = 0.30 * max(1 - (x * x / 0.13 + y * y / 0.17), 0) ** 0.5
        z += 0.20 * bump(x, y, 0, -0.06, 0.13, 0.13) + 0.10 * bump(x, y, 0, 0.10, 0.06, 0.16)
        for s in (-1, 1):
            z += 0.09 * bump(x, y, s * 0.10, -0.10, 0.07, 0.06) + 0.10 * bump(x, y, s * 0.13, 0.19, 0.09, 0.045) - 0.10 * bump(x, y, s * 0.13, 0.09, 0.055, 0.035) + 0.05 * bump(x, y, s * 0.24, -0.02, 0.07, 0.12)
        return z - 0.34 * bump(x, y, 0, -0.245, 0.10, 0.055)
    n = 22
    bm = bmesh.new()
    grid = [[bm.verts.new((x, y, high(x, y))) for i in range(n + 1) for s in [i / n * 2 - 1] for x in [0.37 * s * math.sqrt(1 - t * t * 0.5)]] for j in range(n + 1) for t in [j / n * 2 - 1] for y in [0.42 * t * math.sqrt(1 - 0.0)]]
    for a, b in zip(grid, grid[1:]):
        for i in range(n):
            bm.faces.new((a[i], a[i + 1], b[i + 1], b[i]))
    m.add(bm, PALE, at, size=size)
    for s in (-1, 1):
        m.add(lathe([(0.05, 0), (0.07, 0.04), (0.03, 0.10), (0, 0.11)], 8, wear=0), PALE, (x0 + s * 0.24 * size, y0 + 0.30 * size, z0 + 0.24 * size), (35, 0, -25 * s), size)
        m.add(lathe([(0.0, 0), (0.028, 0.012), (0, 0.03)], 7, wear=0), DARK, (x0 + s * 0.125 * size, y0 + 0.10 * size, z0 + 0.30 * size), (90, 0, 0), size)
    if throat:
        m.add(tube([(x0, y0 - 0.25 * size, z0 + 0.10 * size), (x0, y0 - 0.25 * size, z0 + 0.40 * size), (x0, y0 - 0.29 * size, z0 + 0.52 * size)], [0.10 * size, 0.085 * size, 0.095 * size], 10, 2), OLD)
        m.add(slab(turned(disc(0.07 * size, 10), 0, (x0, y0 - 0.29 * size)), z0 + 0.52 * size, z0 + 0.535 * size, 0.002), DARK)


def lion_spout(m):
    """물을 뱉는 사자. 뾰족아치 돌틀 안의 네 잎 판에 얼굴을 새겼다. 원점은 물이 나오는 높이의 벽이다."""
    path = arch(0.62, -0.75, 0.35, 0.95, 6, 2)
    outline = [(x, y) for x, y in path]
    m.add(slab(outline[::-1], 0, 0.05, 0.006), STONES, shade=0.72)
    for bm in stones(path, 0.0, 0.17, 0.17, 0.02):
        m.add(bm, TRIM, shade=random.uniform(0.9, 1.1))
    m.add(block(1.62, 0.16, 0.24, 0.03), TRIM, (0, -0.92, 0))
    m.add(bar(disc(0.60, 32)[::-1], 0.09, 0.03, 0.12, True), PALE, (0, 0.22, 0))
    finial(m, (0, peak(0.62, 0.35, 0.95) + 0.14, 0.09), 0.6)
    lion(m, (0, 0.25, 0.05), 1.0)


def foam(m):
    """떨어진 물이 바닥에서 부서지는 거품. x로 2m이고 벽 쪽이 높다."""
    for k in range(30):
        x, z = random.uniform(-0.95, 0.95), random.random() ** 1.5
        r = (0.20 - 0.12 * z) * random.uniform(0.7, 1.3)
        bm = bmesh.new()
        bmesh.ops.create_icosphere(bm, subdivisions=1 if r < 0.14 else 2, radius=r)
        seed = Vector((k * 3.1, 0, 0))
        for v in bm.verts:
            v.co *= 1 + noise.noise(v.co * 9 + seed) * 0.55
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.calc_center_median().y < -r * 0.45], context="FACES")
        m.add(bm, (0xF4FBFC, 0xDCEEF2, 0xC2DEE6), (x, r * 0.15, z * 0.75), size=(1.25, 0.75, 1.0), fade=lambda p: 0.62 + min(p.y * 1.6, 0.38))
    for k in range(16):
        x, y = random.uniform(-1, 1), random.uniform(0.18, 0.55)
        m.add(lathe([(0, -0.03), (0.018, 0), (0, 0.05)], 5, wear=0), (0xF4FBFC,), (x, y, random.uniform(0.05, 0.45)), (random.uniform(-30, 30), 0, random.uniform(-30, 30)), random.uniform(0.6, 1.5))


def ribbon(m):
    """사자의 입에서 나와 휘어 떨어지는 가는 물줄기. 내려갈수록 끊기고 방울이 된다. 원점은 입이고 높이가 5다."""
    colors = (0xBFE3E8, 0x9CCBD4, 0xDDF2F4)
    for k in range(6):
        lean, side = random.uniform(-0.05, 0.05), (k - 2.5) * 0.022
        # 물이 떨어지는 길. t는 떨어지기 시작한 뒤의 시간이다.
        on = lambda t: Vector((side + lean * t * 1.8, -5 * t * t, 0.30 * t + 0.02 * math.sin(k * 2 + t * 9)))
        t = 0.0
        while t < 0.96:
            long = (0.62 if t == 0 else 0.13 * random.uniform(0.6, 1.3)) - 0.04 * (k % 3)
            to = min(t + long, 1.0)
            thick = random.uniform(0.014, 0.026) * (1.25 - 0.6 * t)
            m.add(tube([on(t + (to - t) * n / 4) for n in range(5)], [thick * 0.6, thick, thick, thick * 0.7, 0.003], 4, 1), colors, fade=lambda p: 0.72 + 0.09 * abs(p.y))
            t = to + random.uniform(0.02, 0.07)
    for k in range(22):
        t = random.uniform(0.55, 1.0)
        m.add(lathe([(0, -0.05), (0.014, -0.01), (0, 0.04)], 4, wear=0), colors, (random.uniform(-0.16, 0.16) * t, -5 * t * t, 0.30 * t + random.uniform(-0.08, 0.10)), size=random.uniform(0.7, 1.5))


# ---- 잔디밭의 옆면

def turf_fringe(m):
    """단의 끝에서 옆으로 늘어진 풀. x로 2m이고 원점은 윗모서리다. 윗면을 덮지 않아 디딜 끝이 그대로 보인다."""
    for k in range(46):
        x = random.uniform(-0.94, 0.94)
        # 포기마다 길이가 달라 끝이 들쭉날쭉하다.
        clump = 0.5 + 0.5 * math.sin(x * 5.1 + 0.7) * math.cos(x * 2.3)
        long, wide = (0.14 + 0.42 * clump) * random.uniform(0.65, 1.2), random.uniform(0.035, 0.06)
        sway, out = random.uniform(-0.12, 0.12), random.uniform(0.05, 0.13)
        points = [(x - wide, -0.01, 0.0), (x + wide, -0.01, 0.0), (x - wide + sway * 0.4, -long * 0.35, out), (x + wide + sway * 0.4, -long * 0.35, out), (x + sway, -long, out * 0.75)]
        m.add(bent(points, [(0, 2, 3, 1), (2, 4, 3)]), (0x2E4A26, 0x38592C, 0x456632, 0x565F2E), fade=lambda p: 0.80 + min(-p.y, 0.5) * 0.9)


def coping(m):
    """풀이 벗겨져 드러난 갓돌 몇 장. x로 2m이고 원점은 단의 윗모서리다. 디딜 턱으로 보이지 않게 거의 나오지 않는다."""
    x = -0.98
    for wide, tall, drop in ((0.56, 0.27, 0.13), (0.38, 0.22, 0.17), (0.60, 0.30, 0.12), (0.34, 0.20, 0.20)):
        m.add(block(wide - 0.03, tall, random.uniform(0.05, 0.09), 0.025), (0x8A8C86, 0x747A78, 0x9A9788), (x + wide / 2, -drop - tall, 0), (0, 0, random.uniform(-3, 3)), shade=random.uniform(0.75, 1.05))
        x += wide


# ---- 수정

def geode(m):
    """바위를 쪼개고 자란 수정 무리. 흰 수정이라 게임에서 물들인다."""
    for x, z, w, h, turn in ((0, 0, 0.92, 0.26, 10), (0.36, 0.22, 0.46, 0.20, 60), (-0.40, 0.16, 0.42, 0.22, 130)):
        bm = bmesh.new()
        bmesh.ops.create_icosphere(bm, subdivisions=1, radius=0.5)
        for v in bm.verts:
            v.co *= 1 + noise.noise(v.co * 3.1 + Vector((x * 9, 2, z))) * 0.5
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.calc_center_median().y < -0.12], context="FACES")
        m.add(bm, (0x3A3D4A, 0x454653, 0x32343F), (x, 0, z), (0, turn, 0), (w, h * 1.5, w * 0.8), loose=True)
    for x, z, r, h, lean in ((0.0, 0.0, 0.17, 1.25, 3), (-0.20, 0.08, 0.125, 0.92, 16), (0.21, 0.05, 0.13, 0.80, 20), (0.05, 0.20, 0.09, 0.55, 28), (-0.34, 0.10, 0.08, 0.52, 40), (0.36, 0.14, 0.08, 0.46, 44), (-0.12, 0.27, 0.07, 0.38, 42)):
        turn = math.degrees(math.atan2(x, z))
        way = Matrix.Rotation(math.radians(turn), 3, "Y") @ Matrix.Rotation(math.radians(lean), 3, "X") @ UP
        root = Vector((x, 0.05, z))
        m.add(crystal(r, h), GEM, root, (lean, turn, 0), fade=lambda p, root=root, way=way, h=h: 0.20 + 0.95 * max(min((p - root).dot(way) / h, 1), 0) ** 1.4, loose=True)


def shard(m):
    """높이 1인 수정 하나. 원점은 한가운데다."""
    m.add(crystal(0.5, 1.0, 7), GEM, (0, -0.5, 0), loose=True, fade=lambda p: 0.45 + 0.6 * (p.y + 0.5))


# ---- 온실의 식물

def climber(m):
    """벽을 타고 내려온 담쟁이. 높이 3이고 원점은 위 끝이다."""
    climbing(m, [(0.05, 0, 0.05), (-0.10, -0.7, 0.07), (0.12, -1.5, 0.06), (-0.06, -2.2, 0.07), (0.08, -3.0, 0.05)], 0.050, 0.24)
    climbing(m, [(-0.18, -0.1, 0.04), (0.14, -0.9, 0.06), (-0.22, -1.7, 0.06), (0.16, -2.6, 0.05)], 0.065, 0.22, thick=0.012)
    climbing(m, [(0.24, -0.4, 0.04), (0.30, -1.1, 0.06), (0.10, -1.9, 0.07), (0.28, -2.7, 0.04)], 0.075, 0.20, thick=0.010)
    for x, y in ((-0.12, -0.62), (0.22, -1.35), (-0.18, -1.95), (0.10, -2.55)):
        for k in range(6):
            bm = petal(0.10, 0.10, 0.02, 0.03)
            bm.transform(Matrix.Rotation(math.radians(60 * k), 4, "Z") @ Matrix.Rotation(math.radians(25), 4, "X"))
            m.add(bm, (0xA06A9A, 0x8E5E94), (x, y, 0.20))


def great_rose(m):
    """벽 너머로 고개를 내민 큰 장미. 앞이 +z이고 반지름이 1쯤이다. 꽃잎은 희어서 게임에서 물들인다."""
    for count, big, lift, z, curl in ((8, 1.0, 14, -0.12, 0.22), (7, 0.86, 30, -0.04, 0.20), (6, 0.68, 48, 0.04, 0.16), (5, 0.50, 64, 0.10, 0.08), (4, 0.34, 78, 0.14, 0.03)):
        for k in range(count):
            bm = petal(big * 1.02, big * random.uniform(0.94, 1.05), 0.20 * big, curl)
            bm.transform(Matrix.Rotation(math.radians(360 / count * k + lift * 1.7 + random.uniform(-7, 7)), 4, "Z") @ Matrix.Rotation(math.radians(lift + random.uniform(-4, 4)), 4, "X"))
            m.add(bm, (0xD8D0CC, 0xCCC2C0, 0xE2DAD4), (0, 0, z), fade=lambda p: 0.38 + 0.72 * min(p.length, 1))
    for k in range(5):
        bm = leaf(0.85, 0.30, 0.5, 0.2, 4)
        bm.transform(Matrix.Rotation(math.radians(72 * k + 20), 4, "Z") @ Matrix.Translation((0, 0, -0.18)) @ Matrix.Rotation(math.radians(-96), 4, "X"))
        m.add(bm, (0x3C5A3A,))


def briar(m):
    """장미의 줄기 한 마디. 두 가닥이 꼬이고 가시와 잎이 났다. 높이 4이고 원점은 위 끝이다."""
    twist = lambda t, a, r: (math.cos(t * math.tau + a) * r, -4 * t, math.sin(t * math.tau + a) * r)
    for a, thick in ((0, 0.085), (math.pi, 0.055)):
        path = [twist(k / 8, a, 0.07) for k in range(9)]
        m.add(tube(path, thick, 7, 2), (0x3E4A2C, 0x4A4A30))
        for k in range(9):
            t = (k + 0.5) / 9
            b = k * 2.4 + a
            p = Vector(twist(t, a, 0.07)) + Vector((math.cos(b), 0, math.sin(b))) * thick * 0.7
            m.add(tube([p, p + Vector((math.cos(b) * 0.09, 0.02, math.sin(b) * 0.09)), p + Vector((math.cos(b) * 0.15, -0.05, math.sin(b) * 0.15))], [0.034, 0.016, 0.002], 4, 1), (0x7A4A3C, 0x6A4238))
    for k in range(7):
        y, b = -0.3 - 0.52 * k, k * 2.1
        way = Vector((math.cos(b), 0.35, math.sin(b)))
        m.add(tube([(0, y, 0), Vector((0, y, 0)) + way * 0.3], [0.018, 0.010], 4, 1), STEM)
        for lean in (-0.8, 0, 0.8):
            aim = Matrix.Rotation(lean, 3, "Y") @ way
            m.add(aimed(leaf(0.36, 0.24, 0.5, 0.3, 3), Vector((0, y, 0)) + way * 0.26, aim), IVY)


def wall_tuft(m):
    """벽머리에 앉은 이끼와 담쟁이, 작은 꽃. 원점은 벽머리다."""
    m.add(clump(74, (0.62, 0.20, 0.34), lambda: leaf(random.uniform(0.15, 0.24), 0.16, 0.7, 0.3, 2, round=0.42), up=0.1, core=0.75), IVY, (0, 0.05, 0), loose=True, fade=lambda p: 0.7 + p.y * 1.6)
    for side in (-1, 1):
        for x in (-0.36, 0.05, 0.42):
            climbing(m, [(x, 0.10, side * 0.25), (x + 0.05, 0.0, side * 0.42), (x - 0.04, -0.45, side * 0.44)], 0.10, 0.15, (0, 0, side), 0.010)
    for x, z, s in ((-0.30, 0.10, 1.0), (0.26, -0.08, 1.2), (0.02, 0.18, 0.8)):
        for k in range(6):
            bm = petal(0.12 * s, 0.12 * s, 0.02, 0.03)
            bm.transform(Matrix.Rotation(-math.pi / 2, 4, "X") @ Matrix.Rotation(math.radians(60 * k), 4, "Z") @ Matrix.Rotation(math.radians(24), 4, "X"))
            m.add(bm, (0xB48AB0, 0xA67CA6), (x, 0.27, z))
        m.add(lathe([(0.03 * s, 0), (0.0, 0.04)], 6, wear=0), GILT, (x, 0.28, z))


# ---- 쇠와 유리

def fan(m, glass):
    """온실 지붕의 부채꼴 살. 반폭 6, 높이 4.6이고 원점은 밑변의 가운데다."""
    a, b = 6.0, 4.6
    on = lambda t, d: (a * t * math.cos(math.radians(d)), b * t * math.sin(math.radians(d)))
    curve_ = lambda t, n=36: [on(t, 180 - 180 * k / n) for k in range(n + 1)]
    if glass:
        for low, high, n in ((0.02, 0.30, 6), (0.30, 0.63, 12), (0.63, 0.90, 24)):
            for k in range(n):
                p, q = 180 / n * k, 180 / n * (k + 1)
                m.add(bent([(*on(t, d), 0) for t, d in ((low, p), (high, p), (high, (p + q) / 2), (high, q), (low, q))], [range(5)]), (0xFFFFFF, 0xD8E4E8, 0xB8CCD4, 0xE8DCC8, 0x9CB8C4), shade=random.uniform(0.7, 1.0))
        return
    for t, wide in ((1.0, 0.30), (0.90, 0.12), (0.63, 0.16), (0.30, 0.14)):
        m.add(bar(curve_(t), wide, -0.10, 0.12), IRON, shade=1.5)
    m.add(bar([(-a, 0), (a, 0)], 0.30, -0.10, 0.14), IRON, shade=1.5)
    for k in range(1, 12):
        d = 15 * k
        m.add(bar([on(0.30, d) if k % 2 else on(0.03, d), on(1.0, d)], 0.15 if k % 2 == 0 else 0.10, -0.08, 0.14), IRON, shade=1.4)
        m.add(lathe([(0, -0.02), (0.13, 0), (0.09, 0.06), (0, 0.10)], 8, wear=0), BRASS, (*on(0.63, d), 0.12), (90, 0, 0))
    for k in range(12):
        # 바깥 칸마다 뾰족아치, 테 사이에 네 잎
        d = 15 * k + 7.5
        p, q, tip = Vector(on(0.63, d - 6.6)), Vector(on(0.63, d + 6.6)), Vector(on(0.885, d))
        for s, side in ((p, -1), (q, 1)):
            middle = s.lerp(tip, 0.55) + (s - (p + q) / 2) * 0.55
            m.add(bar([(v.x, v.y) for v in curve([(*s, 0), (*middle, 0), (*tip, 0)], 3)], 0.07, -0.05, 0.09), IRON, shade=1.5)
        m.add(bar(foils(*on(0.70, d), 0.24, 4, 0.5, 3), 0.05, -0.04, 0.08, True), BRASS)
    for k in range(13):
        x, y = on(1.02, 15 * k)
        m.add(lathe([(0.10, 0), (0.05, 0.10), (0.12, 0.22), (0.04, 0.34), (0, 0.62)], 6, wear=0), IRON, (x, y, 0), (0, 0, math.degrees(math.atan2(y, x)) - 90), shade=1.6)


def fanlight(m):
    fan(m, False)


def fanlight_glass(m):
    fan(m, True)


def cresting(m):
    """난간 위의 쇠 장식. x로 3.6m이고 밑이 원점이다."""
    m.add(cube(3.6, 0.05, 0.07, 0.01), IRON, (0, 0, 0), shade=1.5)
    m.add(cube(3.6, 0.035, 0.05, 0.008), IRON, (0, 0.34, 0), shade=1.5)
    for k in range(12):
        x = -1.65 + 0.3 * k
        m.add(tube([(x, 0.03, 0), (x, 0.42, 0)], 0.014, 5, 1), IRON, shade=1.6)
        for s in (-1, 1):
            m.add(tube([(x, 0.08, 0), (x + s * 0.12, 0.13, 0), (x + s * 0.13, 0.24, 0), (x + s * 0.03, 0.31, 0)], [0.013, 0.010], 4, 3), IRON, shade=1.6)
        m.add(slab([(x, 0.40), (x + 0.06, 0.48), (x + 0.02, 0.51), (x, 0.64 if k % 2 else 0.58), (x - 0.02, 0.51), (x - 0.06, 0.48)], -0.018, 0.018, 0.006), BRASS if k % 2 else IRON, shade=1.0 if k % 2 else 1.6)


def bracket(m):
    """벽에 건 화분을 받치는 소용돌이 까치발. 원점은 화분 밑의 벽이다."""
    m.add(cube(0.07, 0.05, 0.44, 0.01), IRON, (0, -0.05, 0.22), shade=1.5)
    m.add(cube(0.10, 0.52, 0.035, 0.01), IRON, (0, -0.54, 0.02), shade=1.5)
    m.add(tube([(0, -0.48, 0.03), (0, -0.40, 0.18), (0, -0.20, 0.24), (0, -0.09, 0.38), (0, -0.16, 0.44), (0, -0.21, 0.38), (0, -0.17, 0.34)], [0.022, 0.020, 0.010], 6, 4), IRON, shade=1.5)


# ---- 거울과 나비

def looking_frame(m):
    """조각한 타원 거울 틀. 유리 자리는 반폭 0.95, 반높이 1.32다."""
    a, b = 0.98, 1.35
    path = [(a * math.cos(t), b * math.sin(t)) for t in (math.tau * k / 48 for k in range(48))][::-1]
    m.add(mould(path, [(0.0, 0.0), (0.0, 0.12), (0.035, 0.15), (0.06, 0.10), (0.11, 0.12), (0.17, 0.20), (0.23, 0.12), (0.25, -0.06), (0.0, -0.06)], True), OLD)
    for k in range(44):
        t = math.tau * k / 44
        m.add(lathe([(0.026, 0), (0.018, 0.02), (0, 0.028)], 6, wear=0), GILT, (1.045 * math.cos(t), 1.415 * math.sin(t), 0.11), (90, 0, 0))
    for k in range(34):
        # 틀을 따라 말려 오른 아칸서스 잎
        t = math.tau * (k + 0.5) / 34 + math.pi / 2
        if abs(math.sin(t)) > 0.97:
            continue
        p = Vector((1.17 * math.cos(t), 1.54 * math.sin(t), 0.10))
        way = Vector((-math.sin(t), math.cos(t), 0)) * (1 if math.cos(t) > 0 else -1) * 1.0 + Vector((math.cos(t), math.sin(t), 0)) * 0.42 + Vector((0, 0, 0.30))
        m.add(aimed(leaf(0.36, 0.22, 0.75, 0.4, 4, round=0.4), p, way, (0, 0, 1)), BRASS if k % 2 else GILT)
    # 꼭대기의 세 잎과 백합, 밑의 조개
    m.add(ring(0.17, 0.09, 0.0, 0.16, 18), GILT, (0, 1.72, 0))
    m.add(bar(foils(0, 1.72, 0.13, 3, 0.52, 4), 0.035, 0.0, 0.10, True), GILT)
    for side in (-1, 1):
        m.add(tube([(side * 0.12, 1.60, 0.08), (side * 0.42, 1.72, 0.12), (side * 0.60, 1.56, 0.12), (side * 0.48, 1.45, 0.12), (side * 0.42, 1.54, 0.12)], [0.07, 0.055, 0.03], 7, 4), GILT)
        m.add(tube([(side * 0.06, -1.62, 0.08), (side * 0.34, -1.70, 0.12), (side * 0.52, -1.52, 0.12), (side * 0.40, -1.46, 0.12)], [0.06, 0.03], 7, 4), GILT)
    finial(m, (0, 1.86, 0.06), 0.85, GILT)
    for k in range(7):
        m.add(aimed(leaf(0.34, 0.15, -0.3, 0.3, 3, round=0.6), (0, -1.56, 0.08), (math.sin((k - 3) * 0.42), -math.cos((k - 3) * 0.42), 0.25), (0, 0, 1)), GILT)


def looking_foot(m):
    """거울을 받치는 사자발 받침. 원점은 바닥이다."""
    m.add(lathe([(0.50, 0.06), (0.52, 0.11), (0.38, 0.15), (0.20, 0.19), (0.15, 0.27), (0.22, 0.33), (0.0, 0.36)], 14, wear=0.004, squash=0.7), OLD)
    for a in (35, 145, 215, 325):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        m.add(tube([(c * 0.30, 0.12, s * 0.22), (c * 0.56, 0.15, s * 0.40), (c * 0.70, 0.07, s * 0.50), (c * 0.80, 0.045, s * 0.57)], [0.07, 0.075, 0.05, 0.055], 7, 3), BRASS)
        m.add(leaf(0.30, 0.18, 0.5, 0.3, 3), GILT, (c * 0.26, 0.19, s * 0.19), (0, 90 - a, 0))


def wing(m):
    """나비의 오른쪽 날개 한 쌍. xz 평면에 놓이고 뿌리가 x=0이다. 앞이 -z다."""
    for outline, z in (([(0.0, 0.03), (0.10, 0.22), (0.26, 0.40), (0.42, 0.46), (0.46, 0.36), (0.38, 0.16), (0.24, 0.04), (0.0, -0.02)], 0.0), ([(0.0, 0.0), (0.20, 0.02), (0.34, -0.06), (0.36, -0.18), (0.26, -0.28), (0.24, -0.42), (0.18, -0.30), (0.08, -0.20)], -0.012)):
        m.add(bent([(x, z, -y) for x, y in outline], [range(len(outline))]), (0x2A2230,), fade=lambda p: 1)
        middle = (sum(p[0] for p in outline) / len(outline), sum(p[1] for p in outline) / len(outline))
        inner = [(middle[0] + (x - middle[0]) * 0.80, middle[1] + (y - middle[1]) * 0.80) for x, y in outline]
        for up in (0.004, -0.004):
            for k in range(len(inner)):
                p, q = Vector(inner[k]), Vector(inner[(k + 1) % len(inner)])
                c = Vector(middle)
                tri = [c + (v - c) * 0.93 + ((p + q) / 2 - c) * 0.05 for v in (p, q)] + [c + ((p + q) / 2 - c) * 0.12]
                m.add(bent([(v.x, z + up, -v.y) for v in tri], [(0, 1, 2)]), (0xF0F0F0, 0xD8D8E0))
    m.add(tube([(0, 0, -0.16), (0, 0.01, 0), (0, 0, 0.20)], [0.012, 0.03, 0.010], 6, 3), (0x2A2230,))


FREE = {"wall": False}
BUILD = [
    ("Drape", drape, {"soft": True, "deep": 0.3}), ("CurtainRod", curtain_rod, {}), ("Tassel", tassel, {}),
    ("SunRelief", sun_relief, {"flat": True, "deep": 0.16}), ("MoonRelief", moon_relief, {"flat": True, "deep": 0.16}), ("RoseInlay", rose_inlay, {"flat": True, "deep": 0.16}),
    ("LilyPads", lily_pads, {"soft": True, "flat": True, "deep": 0.3}), ("Kerb", kerb, {"flat": True, "deep": 0.12}),
    ("Jamb", jamb, {}), ("LionSpout", lion_spout, {"soft": True, "deep": 0.4}), ("Foam", foam, {"soft": True, "glow": True}), ("Geode", geode, {**FREE, "deep": 0.4}), ("Shard", shard, {"glow": True}),
    ("Climber", climber, {"deep": 0.35}), ("GreatRose", great_rose, {"soft": True, **FREE, "deep": 0.5}), ("Briar", briar, {**FREE, "deep": 0.3}), ("WallTuft", wall_tuft, {**FREE, "deep": 0.3}),
    ("Fanlight", fanlight, FREE), ("FanlightGlass", fanlight_glass, {"glow": True}), ("Cresting", cresting, {**FREE, "deep": 0.15}), ("Bracket", bracket, {}),
    ("LookingFrame", looking_frame, {**FREE, "deep": 0.35}), ("LookingFoot", looking_foot, {**FREE, "deep": 0.3}), ("Wing", wing, {"glow": True}),
    ("WaterRibbon", ribbon, {"glow": True}), ("TurfFringe", turf_fringe, {"deep": 0.25}), ("Coping", coping, {"deep": 0.25}),
]

out, *rest = sys.argv[sys.argv.index("--") + 1:]
view = rest.pop(0) if rest and rest[0].endswith(".png") else None
assert not set(rest) - {b[0] for b in BUILD}, "모르는 이름"
bpy.ops.wm.read_factory_settings(use_empty=True)
for name, make, how in BUILD:
    if not rest or name in rest:
        part = Piece(name)
        make(part)
        part.finish(**how)
bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, export_texcoords=False, export_animations=False,
                          export_vertex_color="ACTIVE", export_active_vertex_color_when_no_material=True)
print("GLB", out, round(Path(out).stat().st_size / 1e6, 2), "MB")
if view:
    # 살펴볼 때만 본래의 크기로 되돌리고, 눕힌 것은 세운다.
    for o in made:
        o.scale = (1, 1, 1)
        *far, flat = o["back"]
        o.data.transform(Matrix.Rotation(math.pi / 2 * flat, 4, "X") @ Matrix.Diagonal([*far, 1]))
    preview(view)
