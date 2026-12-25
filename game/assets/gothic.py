"""시작 화면의 성을 이루는 고딕 건축 부재. 창, 버팀벽, 다발기둥, 돌띠, 벽감, 등, 이무깃돌, 지붕을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/gothic.py -- \\
    game/assets/gothic.glb [미리보기.png] [만들 모형 이름 ...]

이름을 적으면 그 모형만 만들어 살펴본다. 저장소의 파일은 이름 없이 만든다.
- 좌표는 게임과 같다. y가 위, +z가 앞, 단위는 m이고, 벽의 겉면이 z=0이다. 벽 속에 묻히는 뒷면은 만들지 않는다.
- 텍스처가 없다. 돌 하나마다 색이 조금씩 다르고, 구석의 그늘은 정점 색에 굽는다(CPU 광선이라 늘 같다).
- 빛나는 유리와 불꽃은 따로 떼어 게임이 GLOW로 그린다. 층마다 다른 빛깔을 곱하므로 유리는 흰빛이다.
- 이어 쌓는 것: Buttress와 Pier는 높이 3, Corbel과 Crenel은 너비 2마다 되풀이된다.
"""

import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector, noise
from mathutils.bvhtree import BVHTree

sys.path.insert(0, str(Path(__file__).parent / "dressing"))
from kit import chain, curve, lathe, leaf, loft, merge, tube

# 빛깔 없는 다듬은 돌이다. 층의 빛은 게임이 곱한다.
BRICK = (0x6E7276, 0x787C80, 0x82868A, 0x64686C, 0x74787C)
TRIM = (0x8E9294, 0x868A8E, 0x989C9E, 0x7E8286)
SLATE = (0x47707C, 0x3C626F, 0x557F8A, 0x35555F)
IRON = (0x2C323B, 0x343B45)
TIMBER = (0x3E2A1C, 0x4A3322)
GOLD = (0xB08A42,)
DARK = (0x17141C,)
WAX = (0xE9DCBC,)
CLOTH = (0x7C7C7C, 0x747474)
CREST = (0xE6E0D0,)
GLASS = (0xFFFFFF, 0xEFE8DC, 0xE0D2C0, 0xFFF6E6, 0xCDBBA6)
LEAD = (0x2A2624,)
JEWELS = (0xD8504A, 0x4C78D0, 0xF0B040, 0x58A878, 0xE8DCC0)
# 게임의 붓질이 색을 어둡게 하므로 돌과 쇠는 밝혀 둔다. 유리와 불꽃은 GLOW라 그대로다.
LIFT = 1.65

UP = Vector((0, 1, 0))
made = []


def linear(rgb):
    return Vector([((rgb >> s & 0xFF) / 255) ** 2.2 for s in (16, 8, 0)])


# ---- 모양

def bent(points, faces):
    """면의 앞뒤를 적은 차례 그대로 둔다. 닫히지 않은 껍질은 Blender가 앞을 알 수 없다."""
    bm = bmesh.new()
    verts = [bm.verts.new(p) for p in points]
    for f in faces:
        bm.faces.new([verts[i] for i in f])
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    return bm


def block(w, h, d, b=0.025, back=0.0):
    """벽에 박힌 돌. 밑면이 y=0이고 앞 모서리만 깎았다. 많이 되풀이되는 돌은 b를 0으로 해 모서리를 깎지 않는다."""
    x = w / 2
    points = [(sx * (x - i), y0, z) for z, i in ((back, 0), (d - b, 0), (d, b)) for sx, y0 in ((-1, i), (1, i), (1, h - i), (-1, h - i))]
    ring = [(k, (k + 1) % 4) for k in range(4)]
    faces = [(o + a, o + c, o + 4 + c, o + 4 + a) for o in (0, 4) for a, c in ring] + [(8, 9, 10, 11)]
    return bent(points, faces)


def cube(w, h, d, b=0.03):
    """어느 쪽에서나 보이는 돌. 밑면이 y=0이다."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    bmesh.ops.scale(bm, vec=(w, h, d), verts=bm.verts)
    bmesh.ops.translate(bm, vec=(0, h / 2, 0), verts=bm.verts)
    if b:
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=b, segments=1, affect="EDGES")
    return bm


def mould(path, section, closed=False):
    """벽 위의 길 (x, y)을 따라 쇠시리를 두른다. section은 (길의 왼쪽으로 벗어난 거리, z)를 안에서 밖으로 적는다."""
    n, m = len(path), len(section)
    path = [Vector(p) for p in path]
    points = []
    for i, p in enumerate(path):
        before = (p - path[i - 1]).normalized() if i or closed else None
        after = (path[(i + 1) % n] - p).normalized() if i < n - 1 or closed else None
        before, after = before or after, after or before
        way = (before + after).normalized()
        side = Vector((-way.y, way.x)) / max(way.dot(after), 0.4)
        points += [(*(p + side * u), z) for u, z in section]
    spans = range(n if closed else n - 1)
    return bent(points, [(i * m + k, (i + 1) % n * m + k, (i + 1) % n * m + k + 1, i * m + k + 1) for i in spans for k in range(m - 1)])


def column(plan, levels):
    """평면 (x, z)을 왼쪽에서 오른쪽으로 적고, 높이마다 (y, 배율)로 세운다."""
    n = len(plan)
    points = [(x * k, y, z * k) for y, k in levels for x, z in plan]
    return bent(points, [(j * n + k, j * n + k + 1, (j + 1) * n + k + 1, (j + 1) * n + k) for j in range(len(levels) - 1) for k in range(n - 1)])


def drum(profile, sides=8, squash=1.0):
    """벽에 반쯤 묻힌 원기둥. profile은 (반지름, y)를 아래에서 위로."""
    points = [(-r * math.cos(math.pi * k / sides), y, r * math.sin(math.pi * k / sides) * squash) for r, y in profile for k in range(sides + 1)]
    n = sides + 1
    return bent(points, [(j * n + k, j * n + k + 1, (j + 1) * n + k + 1, (j + 1) * n + k) for j in range(len(profile) - 1) for k in range(sides)])


def arc(cx, cy, r, start, end, n):
    return [(cx + r * math.cos(math.radians(start + (end - start) * k / n)), cy + r * math.sin(math.radians(start + (end - start) * k / n))) for k in range(n + 1)]


def arch(a, foot, spring, r, n=6, jamb=1):
    """왼쪽 밑에서 꼭대기를 지나 오른쪽 밑까지 가는 뾰족아치. a는 반폭, r은 아치의 반지름이다."""
    c = r - a
    top = math.degrees(math.acos(-c / r))
    left = [(-a, foot + (spring - foot) * k / jamb) for k in range(jamb if spring > foot else 0)] + arc(c, spring, r, 180, top, n)
    return left + [(-x, y) for x, y in left[-2::-1]]


def peak(a, spring, r):
    return spring + math.sqrt(r * r - (r - a) ** 2)


def stones(path, near, far, d, b=0.02):
    """길의 마디마다 하나씩 물린 홍예돌."""
    out = []
    for p, q in zip(path, path[1:]):
        p, q = Vector(p), Vector(q)
        way = (q - p).normalized()
        out.append((p, q, Vector((-way.y, way.x))))
    pieces = []
    for i, (p, q, side) in enumerate(out):
        s0 = (side + out[i - 1][2]).normalized() if i else side
        s1 = (side + out[i + 1][2]).normalized() if i < len(out) - 1 else side
        way = (q - p).normalized() * 0.006
        inner, outer = (p + way, q - way), (p + s0 * far / max(s0.dot(side), 0.5) + way, q + s1 * far / max(s1.dot(side), 0.5) - way)
        low = [inner[0] + s0 * near, inner[1] + s1 * near, outer[1], outer[0]]
        middle = sum(low, Vector((0, 0))) / 4
        points = [(*v, 0) for v in low] + [(*v, d - b) for v in low] + [(*(v + (middle - v).normalized() * b * 1.4), d) for v in low]
        ring = [(k, (k + 1) % 4) for k in range(4)]
        pieces.append(bent(points, [(o + a, o + c, o + 4 + c, o + 4 + a) for o in (0, 4) for a, c in ring] + [(8, 9, 10, 11)]))
    return pieces


def bar(path, wide, low, high, closed=False):
    """트레이서리의 돌살. 앞이 모난 단면이다."""
    w = wide / 2
    return mould(path, [(-w, low), (-w * 0.45, high), (w * 0.45, high), (w, low)], closed)


def foils(x, y, r, count, deep=0.5, n=5, turn=90):
    """여러 잎 모양으로 파인 둥근 창의 안쪽 윤곽. deep은 이웃한 잎이 닿을 만큼 커야 한다."""
    path = []
    wide = 90 + 180 / count - math.degrees(math.acos((1 - deep) * math.sin(math.pi / count) / deep))
    for k in range(count):
        a = math.radians(turn + 360 * k / count)
        cx, cy = x + math.cos(a) * r * (1 - deep), y + math.sin(a) * r * (1 - deep)
        path += arc(cx, cy, r * deep, math.degrees(a) - wide, math.degrees(a) + wide, n)
    return path[::-1]


def panes(outline, z, step=0.34, skew=1.5):
    """윤곽 안을 마름모로 나눈 유리판. 납틀은 어두운 테로 남긴다."""
    bm = bent([(*p, z) for p in outline], [range(len(outline))[::-1]])
    low, high = min(p[1] for p in outline), max(p[1] for p in outline)
    wide = max(abs(p[0]) for p in outline)
    for lean in (-1, 1):
        normal = Vector((lean * skew, 1, 0)).normalized()
        reach = wide * skew + (high - low)
        k = -int(reach / step) - 1
        while k * step < reach * 2:
            bmesh.ops.bisect_plane(bm, geom=list(bm.verts) + list(bm.edges) + list(bm.faces), plane_co=(0, low + k * step, 0), plane_no=normal)
            k += 1
    return bm


# ---- 모형 하나

class Part:
    def __init__(self, name):
        self.name, self.bm, self.veil = name, bmesh.new(), None
        self.paint = self.bm.loops.layers.float_color.new("Color")
        random.seed(name)

    def add(self, bm, colors, at=(0, 0, 0), tilt=(0, 0, 0), size=1.0, shade=1.0, loose=False):
        """tilt는 x, y, z축 차례로 도는 각도. loose면 면마다 색을 따로 고른다."""
        turn = Matrix.Identity(4)
        for angle, axis in zip(tilt, "XYZ"):
            turn = Matrix.Rotation(math.radians(angle), 4, axis) @ turn
        size = Matrix.Scale(size, 4) if isinstance(size, (int, float)) else Matrix.Diagonal((*size, 1))
        bm.transform(Matrix.Translation(at) @ turn @ size)
        if size.determinant() < 0:
            bmesh.ops.reverse_faces(bm, faces=bm.faces)
        mesh = bpy.data.meshes.new("piece")
        for layer in list(bm.verts.layers.float_vector.values()):
            bm.verts.layers.float_vector.remove(layer)
        for layer in list(bm.verts.layers.float.values()):
            bm.verts.layers.float.remove(layer)
        bm.to_mesh(mesh)
        first = len(self.bm.faces)
        self.bm.from_mesh(mesh)
        bpy.data.meshes.remove(mesh)
        bm.free()
        self.bm.faces.ensure_lookup_table()
        own = lambda: linear(random.choice(colors)) * random.uniform(0.88, 1.1) * shade
        color = own()
        for f in self.bm.faces[first:]:
            if loose:
                color = own()
            for l in f.loops:
                l[self.paint] = (*color, 1)

    def shadows(self, wall, deep):
        """구석을 어둡게 하고, 얼룩과 닳은 모서리를 얹는다."""
        bm = self.bm
        bm.normal_update()
        # veil은 함께 그늘을 지우지만 내보내지 않는 이웃이다.
        around = bm.copy()
        if self.veil:
            merge(around, self.veil)
        tree = BVHTree.FromBMesh(around)
        around.free()
        random.seed(self.name)
        rays = []
        while len(rays) < 28:
            v = Vector([random.uniform(-1, 1) for _ in range(3)])
            if 0.05 < v.length < 1:
                rays.append(v.normalized())
        for f in bm.faces:
            middle = f.calc_center_median()
            for l in f.loops:
                at = l.vert.co.lerp(middle, 0.06) + f.normal * 0.006
                shut = 0.0
                for r in rays:
                    way = (r + f.normal * 1.02).normalized()
                    far = tree.ray_cast(at, way, deep)[3]
                    if wall and way.z < -1e-4 and at.z > 0 and at.z / -way.z < deep:
                        far = min(far if far is not None else deep, at.z / -way.z)
                    if far is not None:
                        shut += 1 - far / deep * 0.6
                shut = min(shut / len(rays) * 1.25, 1)
                stain = 1 + noise.noise(l.vert.co * 1.9 + Vector((7, 3, 5))) * 0.16 + noise.noise(l.vert.co * 7.0) * 0.08
                c = l[self.paint]
                # 그늘은 검정이 아니라 보라로 짙어진다.
                l[self.paint] = (*(min(c[k] * stain * LIFT * (1 - dim * shut), 1) for k, dim in enumerate((0.86, 0.88, 0.78))), 1)

    def finish(self, wall=True, deep=0.55, glow=False, smooth=38):
        if not glow:
            self.shadows(wall, deep)
        bmesh.ops.triangulate(self.bm, faces=self.bm.faces)
        points = [v.co for v in self.bm.verts]
        low, high = ([round(f(p[k] for p in points), 2) for k in range(3)] for f in (min, max))
        self.bm.transform(Matrix.Rotation(math.pi / 2, 4, "X"))
        mesh = bpy.data.meshes.new(self.name)
        self.bm.to_mesh(mesh)
        mesh.color_attributes.active_color = mesh.color_attributes["Color"]
        o = bpy.data.objects.new(self.name, mesh)
        bpy.context.collection.objects.link(o)
        bpy.context.view_layer.objects.active = o
        o.select_set(True)
        bpy.ops.object.shade_smooth_by_angle(angle=math.radians(smooth))
        o.select_set(False)
        print("PART", self.name, "삼각형", len(mesh.polygons), low, high, flush=True)
        made.append(o)


def quoins(m, x, foot, top, d, tall=0.42, long=0.34, short=0.2, side=1):
    """길고 짧게 물린 모서리돌. x에서 바깥으로 뻗는다."""
    n = max(1, round((top - foot) / tall))
    tall = (top - foot) / n
    for k in range(n):
        w = (long, short)[k % 2] * random.uniform(0.94, 1.06)
        m.add(block(w, tall - 0.012, d * random.uniform(0.92, 1.06), 0), TRIM, (side * (x + w / 2), foot + k * tall, 0))


def finial(m, at, size, colors=TRIM):
    """꼭대기의 백합 장식"""
    x, y, z = at
    m.add(lathe([(0.0, 0), (0.05, 0), (0.035, 0.1), (0.09, 0.16), (0.04, 0.21), (0.03, 0.28)], 6, wear=0), colors, at, size=size)
    for turn in (0, 90, 180, 270):
        m.add(leaf(0.2, 0.13, 0.5, 0.2, 2), colors, (x, y + 0.24 * size, z), (0, turn, 38), size)
    m.add(lathe([(0.0, 0.26), (0.055, 0.33), (0.0, 0.5)], 5, wear=0), colors, at, size=size)


def crockets(m, p, q, z, count, size=0.13, flip=1):
    """박공의 비탈을 따라 말려 오른 잎. flip이 -1이면 왼쪽 비탈이다."""
    p, q = Vector(p), Vector(q)
    out = math.degrees(math.atan2((q - p).y, (q - p).x)) - 90 * flip
    for k in range(count):
        s = p.lerp(q, (k + 0.6) / count)
        m.add(tube([(0, 0, 0), (size * 0.7, size * 0.1 * flip, 0), (size * 1.2, size * 0.7 * flip, 0), (size * 0.8, size * 0.95 * flip, 0)], [size * 0.42, size * 0.3, size * 0.45, size * 0.1], 5, 2), TRIM, (s.x, s.y, z), (0, 0, out), shade=1.1)


# ---- 창. 유리와 돌틀은 원점이 같다.

A, FOOT, SPRING, R = 0.95, 0.28, 3.55, 2.05


def lancet(m):
    path = arch(A, FOOT, SPRING, R, 9, 2)
    m.add(mould(path, [(0, 0.02), (0, 0.12), (0.05, 0.17), (0.085, 0.13), (0.12, 0.13), (0.16, 0.24), (0.21, 0.27), (0.26, 0.23), (0.27, 0.08)]), TRIM, shade=1.04)
    for side in (-1, 1):
        quoins(m, A + 0.26, FOOT, SPRING, 0.13, side=side)
        # 안쪽 모서리의 가는 기둥과 기둥머리
        m.add(drum([(0.07, FOOT), (0.07, FOOT + 0.1), (0.045, FOOT + 0.16), (0.045, SPRING - 0.22), (0.075, SPRING - 0.18), (0.055, SPRING - 0.13), (0.10, SPRING), (0.10, SPRING + 0.05)], 5), TRIM, (side * (A + 0.105), 0, 0.12), shade=1.08)
    crown = arch(A, SPRING, SPRING, R, 6)
    for piece in stones(crown, 0.26, 0.52, 0.14, 0):
        m.add(piece, random.choice((TRIM, BRICK)))
    m.add(mould(arch(A, SPRING - 0.12, SPRING, R, 9), [(0.50, 0.10), (0.50, 0.24), (0.55, 0.31), (0.62, 0.25), (0.64, 0.0)]), TRIM, shade=1.1)
    for side in (-1, 1):
        m.add(lathe([(0, -0.16), (0.07, -0.13), (0.10, -0.04), (0.10, 0.04), (0.06, 0.1), (0, 0.12)], 7, wear=0.01), TRIM, (side * (A + 0.57), SPRING - 0.16, 0.13))
    top = peak(A, SPRING, R)
    finial(m, (0, top + 0.56, 0.12), 0.8)
    # 물이 흐르는 창턱
    m.add(mould([(-A - 0.42, FOOT), (A + 0.42, FOOT)], [(-0.28, 0.0), (-0.22, 0.12), (-0.18, 0.30), (-0.10, 0.34), (0.03, 0.08), (0.03, 0.02)]), TRIM, shade=1.06)
    for x in (-0.95, 0.0, 0.95):
        m.add(block(0.2, 0.22, 0.2), TRIM, (x, FOOT - 0.46, 0))
    # 두 갈래 창살, 네 잎 둥근 창
    z = 0.17
    half = A / 2
    m.add(bar([(0, FOOT), (0, SPRING + 0.35)], 0.12, 0.03, z + 0.03), TRIM)
    for side in (-1, 1):
        inner = arch(half - 0.02, FOOT, SPRING - 0.2, 0.86, 6)
        m.add(bar([(x + side * half, y) for x, y in inner[1:-1]], 0.085, 0.03, z), TRIM)
        m.add(bar(foils(side * half, SPRING - 0.02, 0.37, 3, 0.5, 8), 0.055, 0.03, z - 0.03, True), TRIM)
        for y in (1.35, 2.4):
            m.add(bar([(side * 0.03, y), (side * (A - 0.02), y)], 0.05, 0.03, z - 0.04), IRON)
    eye = (0, SPRING + 0.86)
    m.add(bar(arc(*eye, 0.40, 360, 0, 22)[:-1], 0.10, 0.03, z + 0.02, True), TRIM)
    m.add(bar(foils(*eye, 0.36, 4, 0.44, 7, 45), 0.05, 0.03, z - 0.01, True), TRIM)


def glaze(m, outline, z, step, warm, reach, colors=GLASS, skew=1.5):
    """안에 켠 불이 비친 유리. warm에 가까울수록 밝다."""
    bm = panes(outline, z, step, skew)
    cells = list(bm.faces)
    lead = bmesh.ops.inset_individual(bm, faces=cells, thickness=0.013, depth=0)["faces"]
    lead = set(lead)
    first = len(m.bm.faces)
    kinds = [f in lead for f in bm.faces]
    middles = [f.calc_center_median().copy() for f in bm.faces]
    m.add(bm, colors, loose=True)
    for f, edge, at in zip(m.bm.faces[first:], kinds, middles):
        far = min((at - Vector((*warm, z))).length / reach, 1)
        dim = 1.08 - 0.62 * far ** 1.4
        for l in f.loops:
            c = l[m.paint]
            l[m.paint] = (*linear(LEAD[0]), 1) if edge else (c[0] * dim, c[1] * dim, c[2] * dim * (1.0 - 0.18 * far), 1)


def lancet_glass(m):
    glaze(m, arch(A, FOOT, SPRING, R, 9), 0.045, 0.62, (0, 1.7), 3.6)


def loops(m):
    for side in (-1, 1):
        x = side * 0.44
        path = [(px + x, y) for px, y in arch(0.26, 0.22, 1.5, 0.52, 5, 2)]
        m.add(mould(path, [(0, 0.02), (0, 0.10), (0.05, 0.16), (0.10, 0.12), (0.13, 0.20), (0.17, 0.17), (0.18, 0.0)]), TRIM, shade=1.04)
        quoins(m, 0.61, 0.2, 1.5, 0.10, 0.32, 0.26, 0.15, side)
        m.add(bar([(x - 0.24, 0.85), (x + 0.24, 0.85)], 0.04, 0.03, 0.09), IRON)
        m.add(bar([(x, 0.22), (x, 1.9)], 0.04, 0.03, 0.10), IRON)
    m.add(drum([(0.09, 0.2), (0.09, 0.3), (0.055, 0.36), (0.055, 1.32), (0.09, 1.38), (0.07, 1.42), (0.12, 1.54)], 6), TRIM, (0, 0, 0.10), shade=1.08)
    for piece in stones(arch(0.86, 1.52, 1.52, 1.5, 6), 0.0, 0.24, 0.13):
        m.add(piece, random.choice((TRIM, BRICK, BRICK)))
    m.add(mould(arch(0.86, 1.44, 1.52, 1.5, 8), [(0.23, 0.08), (0.23, 0.2), (0.28, 0.25), (0.34, 0.19), (0.35, 0.0)]), TRIM, shade=1.1)
    m.add(bar(foils(0, 2.12, 0.17, 4, 0.44, 6, 45), 0.05, 0.02, 0.12, True), TRIM)
    m.add(block(1.0, 0.72, 0.05, 0.01), BRICK, (0, 1.68, 0), shade=0.8)
    m.add(mould([(-1.0, 0.2), (1.0, 0.2)], [(-0.2, 0.0), (-0.16, 0.12), (-0.12, 0.24), (-0.06, 0.27), (0.02, 0.08), (0.02, 0.02)]), TRIM, shade=1.06)


def loops_glass(m):
    for side in (-1, 1):
        glaze(m, [(x + side * 0.44, y) for x, y in arch(0.26, 0.22, 1.5, 0.52, 5)], 0.045, 0.42, (0, 0.9), 1.6)


ROSE = 1.62


def rose(m):
    """원점은 가운데다."""
    ring = arc(0, 0, ROSE, 360, 0, 32)[:-1]
    m.add(mould(ring, [(0, 0.02), (0, 0.14), (0.06, 0.20), (0.10, 0.14), (0.16, 0.16), (0.21, 0.28), (0.28, 0.31), (0.34, 0.24), (0.35, 0.08)], True), TRIM, shade=1.05)
    for k, piece in enumerate(stones(arc(0, 0, ROSE, 360, 0, 24), 0.34, 0.60, 0.15)):
        m.add(piece, TRIM if k % 2 else BRICK)
    m.add(mould(ring, [(0.58, 0.1), (0.58, 0.22), (0.63, 0.27), (0.69, 0.2), (0.70, 0.0)], True), TRIM, shade=1.08)
    for r, w in ((0.42, 0.10), (0.30, 0.05)):
        m.add(bar(arc(0, 0, r, 360, 0, 16)[:-1] if r > 0.35 else foils(0, 0, 0.36, 6, 0.38, 3), w, 0.03, 0.22 if r > 0.35 else 0.15, True), TRIM)
    for k in range(12):
        a = math.radians(30 * k)
        way = Vector((math.sin(a), math.cos(a)))
        m.add(bar([way * 0.45, way * 1.04], 0.07, 0.03, 0.20), TRIM)
        # 살과 살 사이의 뾰족한 잎
        turn = Matrix.Rotation(-math.radians(15 + 30 * k), 2)
        petal = [turn @ Vector(p) for p in arch(0.30, 1.0, 1.12, 0.46, 4)]
        m.add(bar(petal, 0.065, 0.03, 0.19), TRIM)
        if k % 2 == 0:
            m.add(lathe([(0, 0), (0.07, 0.0), (0.05, 0.05), (0, 0.07)], 6, wear=0), TRIM, (*(way * 1.06), 0.18), (90, 0, 0))


def rose_glass(m):
    """가운데에서 바깥으로 빛깔이 바뀌는 색유리"""
    rings = [(0.0, 0.30, 6, 2), (0.30, 0.46, 12, 0), (0.46, 0.80, 12, 1), (0.80, 1.12, 24, 4), (1.12, 1.40, 24, 0), (1.40, ROSE, 24, 2)]
    for n, (low, high, count, jewel) in enumerate(rings):
        for k in range(count):
            a, b = 360 / count * k + 1.2, 360 / count * (k + 1) - 1.2
            shape = arc(0, 0, high - 0.012, b, a, 2) + ([(0, 0)] if low == 0 else arc(0, 0, low + 0.012, a, b, 2))
            hue = JEWELS[(jewel + (k % 2) * (1 + n % 2)) % 5]
            m.add(bent([(*p, 0.05) for p in shape], [range(len(shape))[::-1]]), (hue,), shade=1.1 - 0.35 * high / ROSE)
    m.add(bent([(*p, 0.04) for p in arc(0, 0, ROSE, 360, 0, 24)[:-1]], [range(24)]), LEAD)


# ---- 벽을 나누는 것

def buttress(m):
    """3m마다 되풀이되는 벽돌 버팀벽. 모서리는 다듬은 돌이다."""
    for k in range(10):
        y, long, short = k * 0.3, 0.42, 0.25
        a, b = (long, short) if k % 2 else (short, long)
        d = 0.44 * random.uniform(0.97, 1.03)
        m.add(block(a, 0.29, d), TRIM, (-0.55 + a / 2, y, 0))
        m.add(block(b, 0.29, d), TRIM, (0.55 - b / 2, y, 0))
        left, right = -0.55 + a, 0.55 - b
        cut = left + (right - left) * random.uniform(0.4, 0.6)
        for p, q in ((left, cut), (cut, right)):
            m.add(block(q - p - 0.01, 0.28, 0.41 * random.uniform(0.96, 1.03), 0), BRICK, ((p + q) / 2, y, 0))


def slope(m, w, y0, y1, d0, d1, rows=3):
    """슬레이트를 덮은 물매"""
    for k in range(rows):
        a, b = k / rows, (k + 1.35) / rows
        y, z = y0 + (y1 - y0) * a, d0 + (d1 - d0) * a
        n = max(2, round(w / 0.24))
        for i in range(n):
            x = (i + 0.5) / n - 0.5
            s = random.uniform(0.0, 0.02)
            wide = w / n - 0.008
            ye, ze = min(y0 + (y1 - y0) * b, y1), max(d0 + (d1 - d0) * b, d1)
            points = [(x * w - wide / 2, y - s, z + 0.03), (x * w + wide / 2, y - s, z + 0.03), (x * w + wide / 2, ye, ze), (x * w - wide / 2, ye, ze),
                      (x * w - wide / 2, y - s, z - 0.02), (x * w + wide / 2, y - s, z - 0.02)]
            m.add(bent(points, [(0, 1, 2, 3), (4, 5, 1, 0), (4, 0, 3), (1, 5, 2)]), SLATE)


def buttress_head(m):
    """버팀벽의 끝: 물매, 가는 단, 박공. 원점은 아래 단의 윗면이고 높이는 3.2다."""
    m.add(mould([(-0.6, 0), (0.6, 0)], [(0, 0), (0, 0.46), (0.05, 0.52), (0.11, 0.52), (0.14, 0.44), (0.14, 0.2)]), TRIM, shade=1.06)
    m.add(block(1.1, 0.14, 0.45), TRIM)
    slope(m, 1.12, 0.14, 0.66, 0.46, 0.26)
    for k in range(5):
        for side in (-1, 1):
            w = (0.3, 0.2)[k % 2]
            m.add(block(w, 0.29, 0.27), TRIM, (side * (0.42 - w / 2), 0.5 + k * 0.3, 0))
    # 깊이 파면 멀리서 검은 사람처럼 보인다. 바탕의 꼭짓점은 돌틀에 묻혀 그늘이 지므로 밝은 판을 덧댄다.
    m.add(block(0.5, 1.5, 0.25, 0.01), BRICK, (0, 0.5, 0))
    m.add(block(0.26, 1.04, 0.275, 0.01), BRICK, (0, 0.69, 0), shade=1.15)
    m.add(mould(arch(0.17, 0.72, 1.45, 0.3, 4), [(0, 0.24), (0, 0.28), (0.05, 0.31), (0.08, 0.24)]), TRIM)
    # 박공
    m.add(bent([(-0.42, 2.0, 0.28), (0.42, 2.0, 0.28), (0, 2.75, 0.28), (-0.42, 2.0, 0), (0.42, 2.0, 0), (0, 2.75, 0)], [(0, 1, 2), (3, 4, 1, 0)]), BRICK)
    m.add(mould([(-0.50, 1.92), (0, 2.80), (0.50, 1.92)], [(0, 0.27), (0, 0.33), (0.05, 0.36), (0.11, 0.31), (0.12, 0.0)]), TRIM, shade=1.1)
    m.add(bar(foils(0, 2.24, 0.15, 3, 0.5, 4), 0.05, 0.27, 0.33, True), TRIM)
    for side in (-1, 1):
        crockets(m, (side * 0.56, 2.0), (side * 0.10, 2.84), 0.2, 3, flip=side)
    finial(m, (0, 2.84, 0.18), 0.75)


PLAN = [(-0.56, 0), (-0.56, 0.10), (-0.49, 0.10)] + arc(-0.36, 0.13, 0.13, 180, 22, 3) + arc(0, 0.27, 0.18, 202, -22, 6) + arc(0.36, 0.13, 0.13, 158, 0, 3) + [(0.49, 0.10), (0.56, 0.10), (0.56, 0)]


def pier(m):
    """3m마다 되풀이되는 다발기둥. 밑에 고리를 두른다."""
    m.add(column(PLAN, [(0, 1.05), (0.08, 1.16), (0.14, 1.16), (0.24, 1.02)]), TRIM, shade=1.12)
    for k in range(5):
        y = 0.24 + k * 0.552
        m.add(column(PLAN, [(y, 1.0), (y + 0.552, 0.98)]), TRIM)


def capital(m):
    """다발기둥의 잎 달린 머리. 원점은 기둥의 윗면이고 높이는 0.88이다."""
    m.add(column(PLAN, [(0, 1.0), (0.03, 1.12), (0.09, 1.12), (0.12, 1.0), (0.45, 1.12), (0.62, 1.34)]), TRIM)
    m.add(column([(-0.80, 0), (-0.80, 0.30), (-0.52, 0.50), (-0.28, 0.52), (-0.2, 0.62), (0.2, 0.62), (0.28, 0.52), (0.52, 0.50), (0.80, 0.30), (0.80, 0)], [(0.62, 0.94), (0.68, 1.0), (0.78, 1.0), (0.80, 0.96), (0.86, 0.90), (0.88, 0.80)]), TRIM, shade=1.12)
    for row, (y, size, xs) in enumerate(((0.16, 0.34, (-0.42, -0.14, 0.14, 0.42)), (0.34, 0.36, (-0.5, -0.27, 0.0, 0.27, 0.5)))):
        for x in xs:
            z = 0.50 - abs(x) * 0.42 + row * 0.07
            m.add(leaf(size, size * 0.62, 0.9, 0.35, 3, round=0.2), TRIM, (x, y, z), (90, 0, 90 - x * 30), shade=1.12)
            m.add(lathe([(0, -0.05), (0.05, 0), (0, 0.05)], 5, wear=0), TRIM, (x, y + size * 0.86, z + 0.1))


def plinth(m):
    """버팀벽과 다발기둥의 밑동. 비탈져서 딛고 설 턱이 없다."""
    box = [(-0.68, 0), (-0.68, 0.50), (-0.60, 0.58), (0.60, 0.58), (0.68, 0.50), (0.68, 0)]
    m.add(column(box, [(0, 1.0), (0.42, 1.0)]), TRIM, shade=0.85)
    m.add(column(box, [(0.42, 1.0), (0.45, 1.05), (0.51, 1.05), (0.58, 0.96), (0.74, 0.86), (0.90, 0.80)]), TRIM, shade=1.05)


def corbel(m):
    """2m마다 되풀이되는 까치발 아치띠. 윗면은 물매다. 원점은 밑이고 높이는 1이다."""
    step, d = 2 / 3, 0.30
    for i in range(3):
        x = -1 + step * (i + 0.5)
        for k in range(3):
            m.add(block(0.2, 0.15, d * (k + 1) / 3, 0), TRIM, (x, k * 0.15, 0))
    for i in range(4):
        x = -1 + step * i
        a = step / 2 - 0.09
        curve_ = [p for p in arch(a, 0.45, 0.45, a * 1.25, 4)]
        curve_ = [(x + p, y) for p, y in curve_ if -1.001 <= x + p <= 1.001]
        n = len(curve_)
        points = [(p, y, d) for p, y in curve_] + [(p, 0.74, d) for p, y in curve_] + [(p, y, 0.02) for p, y in curve_]
        m.add(bent(points, [(k, k + 1, n + k + 1, n + k) for k in range(n - 1)] + [(2 * n + k, 2 * n + k + 1, k + 1, k) for k in range(n - 1)]), BRICK)
    for i in range(3):
        m.add(block(0.2, 0.30, d + 0.005, 0), BRICK, (-1 + step * (i + 0.5), 0.45, 0))
    m.add(mould([(-1, 0.74), (1, 0.74)], [(0, 0.28), (0.02, 0.36), (0.07, 0.40), (0.12, 0.38), (0.30, 0.02)]), TRIM, shade=1.1)


def crenel(m):
    """2m마다 되풀이되는 성가퀴. 앞뒤에서 다 보인다. 원점은 벽의 윗면 가운데다."""
    m.add(cube(2.0, 0.34, 0.72), BRICK, shade=0.95)
    for y, cut in ((0.34, 0.1), (0.60, -0.14), (0.86, 0.06)):
        m.add(cube(0.56 + cut, 0.255, 0.70, 0), BRICK, (-0.60 + (0.56 + cut) / 2, y, 0))
        m.add(cube(0.63 - cut, 0.255, 0.70, 0), BRICK, (0.60 - (0.63 - cut) / 2, y, 0))
    section = [(-0.68, 1.12, 0.42), (-0.68, 1.20, 0.42), (-0.60, 1.42, 0.0), (-0.68, 1.20, -0.42), (-0.68, 1.12, -0.42)]
    n = len(section)
    m.add(bent(section + [(-x, y, z) for x, y, z in section], [(k, n + k, n + (k + 1) % n, (k + 1) % n) for k in range(n)] + [range(n), range(2 * n - 1, n - 1, -1)]), TRIM, shade=1.1)
    for side in (-1, 1):
        m.add(cube(0.36, 0.09, 0.86, 0.03), TRIM, (side * 0.82, 0.33, 0), shade=1.05)
        m.add(block(0.09, 0.5, 0.012, 0.004), DARK, (0, 0.5, side * 0.352), (0, 0 if side > 0 else 180, 0))


# ---- 하나씩 놓는 것

def niche(m):
    """성인상이 든 벽감. 원점은 받침의 밑이다."""
    path = arch(0.52, 0.62, 2.35, 0.95, 6, 2)
    m.add(bent([(*p, 0.02) for p in path], [range(len(path))[::-1]]), DARK, shade=2.2)
    m.add(mould(path, [(0, 0.03), (0, 0.22), (0.05, 0.30), (0.10, 0.24), (0.15, 0.36), (0.21, 0.38), (0.25, 0.30), (0.26, 0.0)]), TRIM, shade=1.04)
    for side in (-1, 1):
        m.add(drum([(0.10, 0.62), (0.10, 0.72), (0.06, 0.8), (0.06, 2.1), (0.10, 2.16), (0.08, 2.2), (0.14, 2.36), (0.14, 2.42)], 6), TRIM, (side * 0.72, 0, 0.18), shade=1.08)
        m.add(block(0.26, 1.8, 0.16, 0.02), BRICK, (side * 0.72, 0.6, 0))
    # 잎이 달린 받침
    m.add(drum([(0.05, 0.0), (0.16, 0.12), (0.22, 0.24), (0.40, 0.42), (0.50, 0.50), (0.50, 0.60), (0.44, 0.64), (0.0, 0.66)], 8, 0.85), TRIM, shade=1.05)
    for x in (-0.24, 0.0, 0.24):
        m.add(leaf(0.3, 0.2, 0.7, 0.3, 3), TRIM, (x, 0.16, 0.30 - abs(x) * 0.3), (90, 0, 90 - x * 40))
    # 가파른 박공
    m.add(bent([(-0.86, 2.62, 0.2), (0.86, 2.62, 0.2), (0, 4.05, 0.2)], [(0, 1, 2)]), BRICK, shade=0.9)
    m.add(mould([(-0.92, 2.5), (0, 4.04), (0.92, 2.5)], [(0, 0.19), (0, 0.32), (0.06, 0.38), (0.13, 0.30), (0.14, 0.0)]), TRIM, shade=1.1)
    m.add(bar(foils(0, 3.42, 0.17, 3, 0.5, 6), 0.05, 0.19, 0.27, True), TRIM)
    for side in (-1, 1):
        crockets(m, (side * 0.98, 2.6), (side * 0.12, 4.05), 0.2, 5, 0.15, side)
    finial(m, (0, 4.10, 0.2), 1.0)
    # 옷자락을 늘어뜨리고 칼을 짚은 기사
    rings = []
    for r, y, folds in ((0.27, 0.64, 0.17), (0.25, 0.9, 0.16), (0.21, 1.2, 0.10), (0.18, 1.45, 0.05), (0.21, 1.68, 0.03), (0.23, 1.83, 0.0), (0.15, 1.94, 0.0), (0.07, 1.98, 0.0)):
        rings.append([(r * (1 + folds * math.cos(k * math.tau / 18 * 6 + y * 2)) * math.cos(k * math.tau / 18), y, 0.22 + r * 0.72 * (1 + folds * math.cos(k * math.tau / 18 * 6 + y * 2)) * math.sin(k * math.tau / 18)) for k in range(18)])
    pale = (0x8E9294, 0x989C9E)
    m.add(loft(rings), pale)
    m.add(lathe([(0.05, 0), (0.09, 0.05), (0.11, 0.14), (0.10, 0.22), (0.05, 0.29), (0, 0.31)], 9, wear=0), pale, (0, 1.95, 0.23))
    m.add(lathe([(0.115, 0), (0.125, 0.03), (0.115, 0.06), (0.10, 0.07)], 9, wear=0), pale, (0, 2.10, 0.23))
    for side in (-1, 1):
        m.add(tube([(side * 0.2, 1.82, 0.22), (side * 0.25, 1.62, 0.30), (side * 0.03, 1.50, 0.44)], [0.07, 0.06, 0.045], 6, 2), pale)
    m.add(block(0.055, 0.85, 0.03, 0.01), pale, (0, 0.66, 0.43))
    m.add(block(0.24, 0.05, 0.05, 0.01), pale, (0, 1.42, 0.42))


def sconce(m):
    """쇠 까치발에 건 등. 원점은 벽에 박힌 자리고, 불은 (0, 0, 0.46)에 있다."""
    m.add(block(0.18, 0.62, 0.05, 0.015), IRON, (0, 0.05, 0))
    m.add(tube([(0, 0.55, 0.03), (0, 0.66, 0.22), (0, 0.56, 0.46)], [0.022, 0.02], 5, 4), IRON)
    m.add(tube([(0, 0.12, 0.03), (0, 0.22, 0.2), (0, 0.40, 0.24), (0, 0.44, 0.14), (0, 0.36, 0.13)], [0.02, 0.012], 5, 4), IRON)
    m.add(tube([(0, 0.57, 0.46), (0, 0.36, 0.46)], [0.012, 0.012], 4, 1), IRON)
    m.add(lathe([(0.20, 0.20), (0.21, 0.23), (0.13, 0.31), (0.05, 0.38), (0.0, 0.44)], 6, wear=0), IRON, (0, 0, 0.46))
    m.add(lathe([(0.0, -0.34), (0.03, -0.30), (0.05, -0.26), (0.13, -0.22), (0.16, -0.18), (0.16, -0.15), (0.0, -0.14)], 6, wear=0), IRON, (0, 0, 0.46))
    for k in range(6):
        a = math.tau * k / 6
        m.add(tube([(0.145 * math.cos(a), -0.16, 0.46 + 0.145 * math.sin(a)), (0.175 * math.cos(a), 0.22, 0.46 + 0.175 * math.sin(a))], [0.014, 0.014], 4, 1), IRON)
    m.add(lathe([(0.0, -0.14), (0.05, -0.14), (0.05, 0.0), (0.0, 0.02)], 6, wear=0), WAX, (0, 0, 0.46))


def gargoyle(m):
    """벽에서 몸을 내민 날개 달린 이무깃돌. 원점은 벽에 박힌 자리다."""
    ash = (0x7E8286, 0x72767A)
    m.add(block(0.5, 0.5, 0.18), TRIM, (0, -0.42, 0))
    m.add(tube([(0, -0.1, 0.05), (0, 0.0, 0.35), (0, 0.12, 0.62), (0, 0.26, 0.82)], [0.20, 0.25, 0.20, 0.13], 9, 3, 0.012), ash)
    m.add(tube([(0, 0.24, 0.78), (0, 0.30, 0.94), (0, 0.24, 1.10), (0, 0.18, 1.18)], [0.13, 0.155, 0.10, 0.06], 8, 3, 0.008), ash)
    m.add(tube([(0, 0.18, 0.92), (0, 0.10, 1.04), (0, 0.10, 1.13)], [0.09, 0.07, 0.035], 7, 2), ash, shade=0.85)
    for side in (-1, 1):
        m.add(tube([(side * 0.08, 0.40, 0.88), (side * 0.15, 0.55, 0.82), (side * 0.13, 0.66, 0.70)], [0.045, 0.01], 5, 3), ash)
        m.add(leaf(0.24, 0.13, 0.3, 0.4, 2), ash, (side * 0.11, 0.33, 0.88), (0, 90 - side * 62, 18))
        m.add(lathe([(0, -0.028), (0.03, 0), (0, 0.028)], 5, wear=0), DARK, (side * 0.085, 0.345, 1.0))
        m.add(tube([(side * 0.17, 0.02, 0.60), (side * 0.27, -0.16, 0.58), (side * 0.20, -0.30, 0.34)], [0.085, 0.07, 0.05], 6, 2), ash)
        m.add(tube([(side * 0.19, -0.02, 0.25), (side * 0.30, -0.18, 0.34), (side * 0.22, -0.34, 0.20)], [0.13, 0.09, 0.06], 6, 2), ash)
        # 뼈 넷에 막을 친 날개
        root = Vector((side * 0.14, 0.18, 0.34))
        tips = [Vector((side * 0.46, 0.98, 0.18)), Vector((side * 0.80, 0.70, 0.12)), Vector((side * 0.86, 0.30, 0.10)), Vector((side * 0.62, 0.0, 0.12))]
        for t in tips:
            m.add(tube([root, root.lerp(t, 0.55) + Vector((0, 0.09, 0.06)), t], [0.035, 0.012], 5, 2), ash, shade=1.1)
        for a, b in zip(tips, tips[1:]):
            dip = (a + b) / 2 * 0.80 + root * 0.20
            points = [root, a, dip, b] if side < 0 else [root, b, dip, a]
            m.add(bent(points, [(0, 1, 2), (0, 2, 3)]), ash, shade=0.8)


def oriel(m):
    """벽에 매달린 작은 망루. 원점은 받침의 끝이고, 창은 y 1.75에서 3.35다."""
    sides, turn = 5, [180 - 36 * k for k in range(6)]
    ring = lambda r: [(r * math.cos(math.radians(a)), r * math.sin(math.radians(a)) * 0.82) for a in turn]
    for k, (a, b, y0, y1) in enumerate(((0.10, 0.34, 0.0, 0.35), (0.40, 0.58, 0.35, 0.68), (0.64, 0.82, 0.68, 1.0), (0.88, 0.96, 1.0, 1.24))):
        m.add(column(ring(1), [(y0, a), (y1 - 0.09, b), (y1 - 0.05, b + 0.06), (y1, b + 0.06), (y1, b)]), TRIM, shade=0.95 + 0.05 * k)
    corners = ring(0.92)
    for k in range(sides):
        p, q = Vector(corners[k]), Vector(corners[k + 1])
        w, middle = (q - p).length, (p + q) / 2
        angle = math.degrees(math.atan2(-(q - p).y, (q - p).x))
        face = Matrix.Translation((middle.x, 0, middle.y)) @ Matrix.Rotation(math.radians(angle), 4, "Y")
        put = lambda bm, colors, x=0.0, y=0.0, z=0.0, shade=1.0: (bm.transform(face @ Matrix.Translation((x, y, z))), m.add(bm, colors, shade=shade))
        for j in range(8):
            y = 1.24 + j * 0.29
            hole = 1 <= j <= 6
            for side in (-1, 1):
                wide = w / 2 - (0.17 if hole else 0.0)
                put(block(wide - 0.008, 0.28, 0.05, 0.015, -0.12), BRICK if j % 7 else TRIM, side * (w / 2 - wide / 2), y)
        put(mould(arch(0.13, 1.56, 2.72, 0.24, 4), [(0, -0.10), (0, 0.06), (0.04, 0.10), (0.08, 0.05), (0.09, 0.0)]), TRIM, shade=1.1)
        put(bent([(-0.17, 1.5, -0.11), (0.17, 1.5, -0.11), (0.17, 3.3, -0.11), (-0.17, 3.3, -0.11)], [(0, 1, 2, 3)]), DARK)
        put(block(0.44, 0.10, 0.12, 0.03), TRIM, 0, 1.46)
        put(block(0.37, 0.34, 0.045, 0.01, -0.12), BRICK, 0, 2.95)
        # 슬레이트 고깔
        for j in range(9):
            t0, t1 = j / 9, min((j + 1.3) / 9, 1)
            flare = lambda t: (1 - t) * (1.0 + 0.16 * (1 - t) ** 4) + 0.02
            n = max(1, 3 - j // 3)
            for i in range(n):
                a, b = (i + 0.02) / n - 0.5, (i + 0.98) / n - 0.5
                r0, r1 = 1.12 * flare(t0), 1.12 * flare(t1)
                e = random.uniform(0, 0.025)
                corner = lambda s, r, y, lift: ((middle.x + (q - p).x * s) * r + lift * middle.x, y, (middle.y + (q - p).y * s) * r + lift * middle.y)
                y0, y1 = 3.62 + 2.1 * t0 - e, 3.62 + 2.1 * t1
                points = [corner(a, r0, y0, 0.05), corner(b, r0, y0, 0.05), corner(b, r1, y1, 0.0), corner(a, r1, y1, 0.0), corner(a, r0, y0, 0.0), corner(b, r0, y0, 0.0)]
                m.add(bent(points, [(0, 1, 2, 3), (4, 5, 1, 0)]), SLATE)
    m.add(column(ring(0.92), [(3.50, 1.0), (3.54, 1.12), (3.60, 1.20), (3.66, 1.20), (3.66, 1.0)]), TRIM, shade=1.1)
    m.add(lathe([(0.0, 5.66), (0.06, 5.70), (0.03, 5.80), (0.07, 5.88), (0.02, 5.96), (0.015, 6.25), (0, 6.4)], 6, wear=0), IRON, (0, 0, 0.03))


def oriel_glass(m):
    turn = [180 - 36 * k for k in range(6)]
    corners = [(0.92 * math.cos(math.radians(a)), 0.92 * math.sin(math.radians(a)) * 0.82) for a in turn]
    for (x0, z0), (x1, z1) in zip(corners, corners[1:]):
        p, q = Vector((x0, z0)), Vector((x1, z1))
        middle, angle = (p + q) / 2, math.degrees(math.atan2(-(q - p).y, (q - p).x))
        m.add(bent([(*c, -0.06) for c in arch(0.13, 1.56, 2.72, 0.24, 4)], [range(11)[::-1]]), GLASS, (middle.x, 0, middle.y), (0, angle, 0))
        for y in (1.95, 2.35, 2.72):
            m.add(bent([(-0.13, y, -0.05), (0.13, y, -0.05), (0.13, y + 0.03, -0.05), (-0.13, y + 0.03, -0.05)], [(0, 1, 2, 3)]), LEAD, (middle.x, 0, middle.y), (0, angle, 0))


def pennon(m):
    """쇠막대에 건 문장 깃발. 원점은 막대의 가운데고, 천의 빛깔은 게임이 곱한다."""
    m.add(tube([(-0.78, 0, 0.2), (0.78, 0, 0.2)], [0.03, 0.03], 6, 1), IRON, shade=2.0)
    for side in (-1, 1):
        m.add(lathe([(0, 0), (0.06, 0.03), (0.03, 0.08), (0.05, 0.13), (0, 0.24)], 6, wear=0), GOLD, (side * 0.78, 0, 0.2), (0, 0, -90 * side), shade=1.6)
        m.add(tube([(side * 0.55, 0.1, 0.0), (side * 0.55, 0.12, 0.14), (side * 0.55, 0.02, 0.2)], [0.022, 0.018], 5, 2), IRON, shade=2.0)
    columns, rows = 14, 9
    # 문장이 놓이는 가운데는 판판하다.
    calm = lambda x: min(max((abs(x) - 0.28) / 0.2, 0.12), 1)
    wave = lambda x, y: 0.2 + 0.055 * math.sin(x * 9 + 0.6) * min(1, -y * 0.8 + 0.25) * calm(x)
    tail = lambda x: -2.75 + 0.55 * (1 - abs(x) / 0.6)
    points = [(x, y, wave(x, y)) for j in range(rows + 1) for i in range(columns + 1) for x in [(i / columns - 0.5) * 1.2] for y in [tail(x) * j / rows]]
    n = columns + 1
    m.add(bent(points, [(j * n + i, (j + 1) * n + i, (j + 1) * n + i + 1, j * n + i + 1) for j in range(rows) for i in range(columns)]), CLOTH)
    lift = lambda x, y: (x, y, wave(x, y) + 0.018)
    def flat(outline, colors, shade=1.0):
        m.add(bent([lift(*p) for p in outline], [range(len(outline))]), colors, shade=shade)
    # 밝은 가장자리
    for side in (-1, 1):
        for j in range(6):
            y0, y1 = [-0.08 + (tail(0.5) + 0.12) * k / 6 for k in (j, j + 1)]
            a, b = sorted((side * 0.47, side * 0.53))
            flat([(a, y1), (b, y1), (b, y0), (a, y0)], CREST, 0.8)
    # 방패 속의 성
    shield = [(-0.31, -0.62), (-0.31, -1.05), (-0.24, -1.28), (-0.12, -1.42), (0, -1.50), (0.12, -1.42), (0.24, -1.28), (0.31, -1.05), (0.31, -0.62)]
    flat(shield, CREST)
    inner = [(x * 0.84, (y + 1.02) * 0.86 - 1.02) for x, y in shield]
    m.add(bent([(x, y, wave(x, y) + 0.026) for x, y in inner], [range(len(inner))]), CLOTH, shade=0.55)
    keep = [(-0.17, -1.24), (0.17, -1.24), (0.17, -0.98), (0.11, -0.98), (0.11, -0.90), (0.04, -0.90), (0.04, -0.82), (0.0, -0.74), (-0.04, -0.82), (-0.04, -0.90), (-0.11, -0.90), (-0.11, -0.98), (-0.17, -0.98)]
    m.add(bent([(x, y, wave(x, y) + 0.034) for x, y in keep], [range(len(keep))]), CREST)
    for x in (-0.36, -0.12, 0.12, 0.36):
        flat([(x - 0.05, -1.80), (x, -1.90), (x + 0.05, -1.80), (x, -1.70)], CREST, 0.8)


def gate(m):
    """내리닫이 쇠창살이 걸린 문틀. 원점은 문지방 가운데고, 안은 막혀 있다."""
    a, spring, r = 1.5, 1.9, 2.5
    path = arch(a, 0, spring, r, 10, 2)
    rough = arch(a + 0.03, 0, spring, r + 0.03, 8, 2)
    m.add(bent([(*p, 0.015) for p in rough], [range(len(rough))[::-1]]), DARK)
    m.add(mould(path, [(0, 0.02), (0, 0.16), (0.05, 0.22), (0.10, 0.17), (0.14, 0.17), (0.18, 0.28), (0.25, 0.32), (0.31, 0.26), (0.32, 0.12)]), TRIM)
    for side in (-1, 1):
        quoins(m, a + 0.31, 0, spring, 0.17, 0.46, 0.44, 0.28, side)
        m.add(drum([(0.12, 0), (0.12, 0.14), (0.07, 0.24), (0.07, spring - 0.3), (0.11, spring - 0.25), (0.09, spring - 0.2), (0.15, spring), (0.15, spring + 0.07)], 6), TRIM, (side * (a + 0.12), 0, 0.14), shade=1.08)
    for k, piece in enumerate(stones(arch(a, spring, spring, r, 7), 0.31, 0.68, 0.2)):
        m.add(piece, TRIM if k % 2 else BRICK)
    m.add(mould(arch(a, spring - 0.1, spring, r, 11), [(0.66, 0.12), (0.66, 0.28), (0.72, 0.36), (0.80, 0.29), (0.82, 0.0)]), TRIM, shade=1.1)
    top = peak(a, spring, r)
    m.add(block(0.62, 0.86, 0.36, 0.05), TRIM, (0, top + 0.10, 0), shade=1.12)
    m.add(bar(foils(0, top + 0.52, 0.22, 4, 0.44, 6, 45), 0.06, 0.36, 0.42, True), TRIM)
    # 반쯤 올린 쇠창살
    for k in range(7):
        x = -1.26 + k * 0.42
        roof = spring + math.sqrt(max(r * r - (abs(x) + r - a) ** 2, 0))
        m.add(cube(0.075, roof - 1.45, 0.05, 0.012), IRON, (x, 1.45, 0.10), shade=1.6)
        m.add(lathe([(0, -0.22), (0.05, 0), (0, 0.02)], 4, wear=0), IRON, (x, 1.46, 0.10), shade=1.6)
    for y in (1.72, 2.22, 2.72, 3.2):
        wide = a if y < spring else max(math.sqrt(r * r - (y - spring) ** 2) - (r - a), 0)
        if wide > 0.3:
            m.add(cube(wide * 2, 0.07, 0.05, 0.012), IRON, (0, y, 0.13), shade=1.6)


def chandelier(m):
    """사슬에 매단 쇠고리 촛대. 원점은 천장이고 고리는 y -1.7이다. 불꽃은 Flames가 그린다."""
    m.add(lathe([(0.0, 0.0), (0.13, 0.0), (0.13, -0.05), (0.05, -0.10), (0.0, -0.12)][::-1], 8, wear=0), IRON)
    m.add(chain([(0, -0.08, 0), (0, -0.82, 0)], 0.13, 0.013, 4), IRON)
    m.add(lathe([(0, -1.0), (0.06, -0.95), (0.09, -0.88), (0.04, -0.82), (0, -0.80)], 7, wear=0), IRON, shade=1.4)
    ring = [(0.74, -1.74), (0.78, -1.74), (0.78, -1.60), (0.74, -1.60)]
    m.add(loft([[(r * math.cos(t), y, r * math.sin(t)) for r, y in ring] for t in (math.tau * k / 24 for k in range(25))], caps=False), IRON, shade=1.3)
    for k in range(4):
        t = math.tau * (k + 0.5) / 4
        m.add(tube([(0, -0.92, 0), (0.42 * math.cos(t), -1.16, 0.42 * math.sin(t)), (0.75 * math.cos(t), -1.62, 0.75 * math.sin(t))], [0.018, 0.018], 4, 3), IRON)
        m.add(tube([(0.75 * math.cos(t), -1.72, 0.75 * math.sin(t)), (0.35 * math.cos(t), -1.94, 0.35 * math.sin(t)), (0, -1.98, 0)], [0.018, 0.018], 4, 3), IRON)
    m.add(lathe([(0, -2.2), (0.05, -2.08), (0.02, -2.02), (0.07, -1.96), (0, -1.90)], 7, wear=0), IRON, shade=1.4)
    for k in range(8):
        t = math.tau * k / 8
        at = (0.80 * math.cos(t), -1.60, 0.80 * math.sin(t))
        m.add(lathe([(0.0, -0.06), (0.03, -0.05), (0.09, 0.0), (0.09, 0.02), (0.0, 0.02)], 6, wear=0), IRON, at)
        m.add(lathe([(0.04, 0.02), (0.042, 0.05), (0.036, 0.2 + 0.05 * (k % 3)), (0.0, 0.21 + 0.05 * (k % 3))], 6, wear=0), WAX, at)


def flames(m):
    for k in range(8):
        t = math.tau * k / 8
        m.add(lathe([(0.0, 0.0), (0.035, 0.05), (0.025, 0.12), (0.0, 0.21)], 6, wear=0), GLASS, (0.80 * math.cos(t), -1.40 + 0.05 * (k % 3), 0.80 * math.sin(t)))


def ruin(m):
    """부러진 아치. 앞뒤에서 다 보인다. 원점은 기둥의 바닥이고 끊긴 홍예가 +x로 뻗는다."""
    m.add(cube(1.05, 0.3, 0.95, 0.05), TRIM, shade=0.9)
    m.add(cube(0.88, 0.16, 0.8, 0.05), TRIM, (0, 0.3, 0))
    y = 0.46
    for k in range(5):
        h = random.uniform(0.38, 0.46)
        m.add(lathe([(0.33, 0), (0.35, 0.02), (0.35, h - 0.02), (0.33, h)], 8, wear=0.012, turn=22.5), TRIM if k % 2 else BRICK, (0, y, 0), (0, random.uniform(-4, 4), 0))
        y += h
    m.add(lathe([(0.35, 0), (0.42, 0.08), (0.40, 0.12), (0.54, 0.26), (0.54, 0.36), (0.0, 0.36)], 8, wear=0.006, turn=22.5), TRIM, (0, y, 0), shade=1.1)
    y += 0.36
    # 하나씩 어긋나며 끊긴 홍예돌
    r = 2.5
    for k in range(6):
        a = math.radians(6 + k * 11)
        slip = 0.0 if k < 3 else random.uniform(0.02, 0.07)
        m.add(cube(0.56, 0.47, 0.62, 0.05), random.choice((TRIM, BRICK)), (r * 0.98 - r * math.cos(a) - 0.05 + slip, y + r * math.sin(a) - 0.24, slip), (0, 0, -math.degrees(a)))
    for x, z, s, turn in ((0.95, 0.5, 0.5, 20), (1.5, -0.1, 0.42, 70), (1.25, 0.75, 0.3, 110), (-0.75, 0.55, 0.36, 40), (2.0, 0.35, 0.34, 10), (0.7, -0.6, 0.4, 55)):
        m.add(cube(s * 1.2, s * 0.8, s, 0.05), random.choice((TRIM, BRICK)), (x, -0.04, z), (random.uniform(-14, 14), turn, random.uniform(-14, 14)), shade=0.95)


def spire(m):
    """슬레이트를 인 여덟 모 첨탑 지붕. 밑의 반지름이 1, 높이가 2.6이고 원점은 처마다."""
    rows = 13
    flare = lambda t: (1 - t) * (1.0 + 0.10 * (1 - t) ** 5) / 1.10 + 0.015
    for k in range(8):
        a0, a1 = math.radians(45 * k + 22.5), math.radians(45 * k + 67.5)
        p, q = Vector((math.cos(a0), math.sin(a0))), Vector((math.cos(a1), math.sin(a1)))
        for j in range(rows):
            t0, t1 = j / rows, min((j + 1.25) / rows, 1)
            n = max(1, round(4 * (1 - t0)))
            for i in range(n):
                s0, s1 = i / n + 0.015, (i + 1) / n - 0.015
                e = random.uniform(0, 0.018)
                c = lambda s, r, y: ((p.x + (q.x - p.x) * s) * r, y, (p.y + (q.y - p.y) * s) * r)
                r0, r1 = flare(t0) + 0.022, flare(t1)
                y0, y1 = 2.5 * t0 - e, 2.5 * t1
                points = [c(s1, r0, y0), c(s0, r0, y0), c(s0, r1, y1), c(s1, r1, y1), c(s1, r0 - 0.03, y0), c(s0, r0 - 0.03, y0)]
                m.add(bent(points, [(0, 1, 2, 3), (4, 5, 1, 0)]), SLATE)
        m.add(tube([(p.x * (flare(t) + 0.025), 2.5 * t, p.y * (flare(t) + 0.025)) for t in (0, 0.15, 0.4, 1)], [0.022, 0.012], 4, 1), IRON, shade=2.2)
        # 네 면의 지붕창
        if k % 2:
            middle = (p + q) / 2
            angle = math.degrees(math.atan2(middle.x, middle.y))
            face = lambda bm, colors, shade=1.0: (bm.transform(Matrix.Rotation(math.radians(angle), 4, "Y") @ Matrix.Translation((0, 0.42, 0.66))), m.add(bm, colors, shade=shade))
            face(block(0.24, 0.24, 0.16, 0.01, -0.3), TRIM)
            face(block(0.11, 0.17, 0.165, 0.004), DARK)
            for side in (-1, 1):
                roof = [(0, 0.46, 0.2), (side * 0.17, 0.20, 0.2), (side * 0.17, 0.20, -0.2), (0, 0.46, -0.3)]
                face(bent(roof if side < 0 else roof[::-1], [(0, 1, 2, 3)]), SLATE)
            face(bent([(-0.13, 0.22, 0.165), (0.13, 0.22, 0.165), (0, 0.42, 0.165)], [(0, 1, 2)]), TRIM)
    m.add(lathe([(0.03, 2.42), (0.06, 2.48), (0.03, 2.56), (0.055, 2.62), (0.012, 2.70), (0.010, 2.95), (0, 3.0)], 6, wear=0), GOLD)


def arcade(m):
    """하늘로 트인 아치. 너비 8이고 원점은 홍예가 시작되는 높이의 가운데다. 양 끝은 Pier의 머리에 놓인다."""
    a, r = 3.72, 4.45
    path = arch(a, 0, 0, r, 16)
    m.add(mould(path, [(-0.02, -0.12), (-0.02, 0.06), (0.05, 0.14), (0.10, 0.08), (0.15, 0.08), (0.20, 0.20), (0.28, 0.22), (0.34, 0.12), (0.36, -0.12)]), TRIM, shade=1.05)
    for side in (-1, 1):
        # 세 잎으로 파인 안쪽 돌살
        for low, high in ((4, 34), (34, 62)):
            c = r - a
            p, q = [Vector((side * (r * math.cos(math.radians(t)) - c), r * math.sin(math.radians(t)))) for t in (low, high)]
            inward = Vector((-side * 0.75, -0.35 if low > 20 else 0.0))
            tip = (p + q) / 2 + inward * 0.95
            path = curve([(*p, 0), (*(p.lerp(tip, 0.55) + (p - q) * -0.08 - inward * 0.1), 0), (*tip, 0)], 4)
            m.add(bar([(v.x, v.y) for v in path], 0.12, -0.06, 0.09), TRIM)
            path = curve([(*q, 0), (*(q.lerp(tip, 0.55) + (q - p) * -0.08 - inward * 0.1), 0), (*tip, 0)], 4)
            m.add(bar([(v.x, v.y) for v in path], 0.12, -0.06, 0.09), TRIM)
            m.add(lathe([(0, -0.1), (0.09, 0), (0, 0.1)], 6, wear=0), TRIM, (*tip, 0.02))
        # 어깨의 둥근 구멍
        eye = (side * 3.02, 3.55)
        m.add(bar(arc(*eye, 0.78, 360, 0, 28)[:-1], 0.16, -0.1, 0.12, True), TRIM, shade=1.05)
        m.add(bar(foils(*eye, 0.66, 5, 0.40, 7), 0.09, -0.06, 0.08, True), TRIM)
        m.add(bar([(side * 4.0, 0.0), (side * 4.0, 4.75)], 0.2, -0.1, 0.14), TRIM)
    m.add(mould([(-4, 4.55), (4, 4.55)], [(0, -0.2), (0, 0.16), (0.05, 0.24), (0.12, 0.24), (0.32, 0.0), (0.32, -0.2)]), TRIM, shade=1.08)


BUILD = [
    ("Lancet", lancet, {}), ("LancetGlass", lancet_glass, {"glow": True}), ("Loops", loops, {}), ("LoopsGlass", loops_glass, {"glow": True}),
    ("Rose", rose, {}), ("RoseGlass", rose_glass, {"glow": True}), ("Buttress", buttress, {}), ("ButtressHead", buttress_head, {}),
    ("Pier", pier, {}), ("Capital", capital, {}), ("Plinth", plinth, {}), ("Corbel", corbel, {}), ("Crenel", crenel, {"wall": False}),
    ("Niche", niche, {}), ("Sconce", sconce, {"deep": 0.25}), ("Gargoyle", gargoyle, {"deep": 0.35}), ("Oriel", oriel, {}), ("OrielGlass", oriel_glass, {"glow": True}),
    ("Pennon", pennon, {"deep": 0.3}), ("Gate", gate, {}), ("Chandelier", chandelier, {"wall": False, "deep": 0.2}), ("Flames", flames, {"glow": True}),
    ("Ruin", ruin, {"wall": False}), ("Spire", spire, {"wall": False, "deep": 0.3}), ("Arcade", arcade, {"wall": False}),
]


def preview(path):
    """벽 앞에 늘어놓고 게임의 해와 하늘빛으로 비춘다."""
    scene = bpy.context.scene
    material = bpy.data.materials.new("Paint")
    material.use_nodes = True
    tree = material.node_tree
    shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Roughness"].default_value = 0.85
    node = tree.nodes.new("ShaderNodeVertexColor")
    node.layer_name = "Color"
    tree.links.new(node.outputs[0], shader.inputs["Base Color"])
    x = tall = deep = 0.0
    for o in made:
        o.data.materials.append(material)
        p = [v.co for v in o.data.vertices]
        low, high = [Vector([f(v[k] for v in p) for k in range(3)]) for f in (min, max)]
        o.location = (x - low.x, 0, -low.z)
        x += high.x - low.x + 0.3
        # 뒤가 있는 것은 벽 앞으로 다 나오게 한다.
        tall, deep = max(tall, high.z - low.z), max(deep, high.y)
    wall = bpy.data.materials.new("Wall")
    wall.use_nodes = True
    next(n for n in wall.node_tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"].default_value = (0.20, 0.10, 0.06, 1)
    bpy.ops.mesh.primitive_plane_add(size=200, location=(0, deep, 0), rotation=(math.pi / 2, 0, 0))
    bpy.context.object.data.materials.append(wall)
    camera = bpy.data.objects.new("Camera", bpy.data.cameras.new("Camera"))
    scene.collection.objects.link(camera)
    camera.data.type = "ORTHO"
    lean = math.radians(12)
    camera.rotation_euler = (math.pi / 2 - lean, 0, math.radians(14))
    camera.data.ortho_scale = max(x + 0.4, tall + 0.8)
    way = camera.rotation_euler.to_matrix() @ Vector((0, 0, 1))
    camera.location = Vector((x / 2, 0, tall / 2)) + way * 60
    scene.camera = camera
    ratio = (x + 0.4) / (tall + 0.8)
    scene.render.resolution_x = 2000 if ratio > 1 else round(1300 * ratio)
    scene.render.resolution_y = round(scene.render.resolution_x / ratio)
    sun = bpy.data.objects.new("Sun", bpy.data.lights.new("Sun", "SUN"))
    scene.collection.objects.link(sun)
    sun.data.energy, sun.data.color = 3.2, (1, 0.88, 0.67)
    sun.rotation_euler = Vector((0.42, -0.43, 0.80)).to_track_quat("Z", "Y").to_euler()
    scene.world = bpy.data.worlds.new("World")
    scene.world.use_nodes = True
    next(n for n in scene.world.node_tree.nodes if n.type == "BACKGROUND").inputs[0].default_value = (0.5, 0.56, 0.68, 1)
    scene.view_settings.view_transform = "Standard"
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 24
    scene.cycles.use_denoising = True
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)


def export(build):
    """실행 인자의 파일로 내보낸다. 같은 도구를 쓰는 devices.py와 층마다의 석물 파일도 부른다."""
    out, *rest = sys.argv[sys.argv.index("--") + 1:]
    view = rest.pop(0) if rest and rest[0].endswith(".png") else None
    assert not set(rest) - {b[0] for b in build}, "모르는 이름"
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for name, make, how in build:
        if not rest or name in rest:
            part = Part(name)
            make(part)
            part.finish(**how)
    bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, export_texcoords=False, export_animations=False,
                              export_vertex_color="ACTIVE", export_active_vertex_color_when_no_material=True)
    print("GLB", out, round(Path(out).stat().st_size / 1e6, 2), "MB")
    if view:
        preview(view)


if __name__ == "__main__":
    export(BUILD)
