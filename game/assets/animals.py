"""1P 너구리 정비공과 2P 하늘다람쥐 비행사, 두 동물이 함께 쓰는 뼈대와 동작을 만든다.

blender --background --factory-startup --python game/assets/animals.py -- \
    game/assets/animals.glb AnimationLibrary_Godot_Standard.glb UAL2_Standard.glb [미리보기.png]

동작은 Quaternius의 Universal Animation Library 1, 2(CC0)를 이 뼈대로 옮긴 것이고, OWN만 직접 만들었다.
좌표는 게임과 같다. y가 위, -z가 앞, 발바닥이 -0.5다. 머리와 몸의 높이는 0.8씩으로 같다.
옷은 몸과 같은 덩어리를 부풀려 잘라 만들어서 몸과 똑같이 휜다. 같은 뼈대를 쓰므로 서로 바꿔 입힐 수 있다.
"""

import math
import sys

import bpy
from mathutils import Matrix, Quaternion, Vector

FPS = 30
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.scene.render.fps = FPS

# 이름: (부모, 관절 위치). 부모가 먼저 온다. anim.rs는 뼈를 이름으로 찾는다.
BONES = {
    "Hips": (None, (0, -0.10, 0)),
    "Spine": ("Hips", (0, 0.00, 0)),
    "Chest": ("Spine", (0, 0.12, 0)),
    "Head": ("Chest", (0, 0.27, 0)),
    "ArmL": ("Chest", (-0.155, 0.17, 0)),
    "ForeL": ("ArmL", (-0.285, 0.17, 0)),
    "HandL": ("ForeL", (-0.405, 0.17, 0)),
    "ArmR": ("Chest", (0.155, 0.17, 0)),
    "ForeR": ("ArmR", (0.285, 0.17, 0)),
    "HandR": ("ForeR", (0.405, 0.17, 0)),
    "ThighL": ("Hips", (-0.105, -0.14, 0)),
    "ShinL": ("ThighL", (-0.115, -0.27, 0)),
    "FootL": ("ShinL", (-0.115, -0.41, 0.01)),
    "ThighR": ("Hips", (0.105, -0.14, 0)),
    "ShinR": ("ThighR", (0.115, -0.27, 0)),
    "FootR": ("ShinR", (0.115, -0.41, 0.01)),
    "Tail1": ("Hips", (0, -0.12, 0.17)),
    "Tail2": ("Tail1", (0, -0.03, 0.36)),
    "Tail3": ("Tail2", (0, 0.14, 0.50)),
    "EarL": ("Head", (-0.27, 0.99, 0.02)),
    "EarR": ("Head", (0.27, 0.99, 0.02)),
}
# 살이 뼈를 따라가는 범위: (뼈의 끝, 굵기).
FLESH = {
    "Hips": ((0, -0.04, 0), 0.20), "Spine": ((0, 0.10, 0), 0.19), "Chest": ((0, 0.22, 0), 0.17),
    "ArmL": ((-0.285, 0.17, 0), 0.07), "ForeL": ((-0.405, 0.17, 0), 0.07), "HandL": ((-0.49, 0.17, 0), 0.08),
    "ArmR": ((0.285, 0.17, 0), 0.07), "ForeR": ((0.405, 0.17, 0), 0.07), "HandR": ((0.49, 0.17, 0), 0.08),
    "ThighL": ((-0.115, -0.27, 0), 0.10), "ShinL": ((-0.115, -0.41, 0), 0.08), "FootL": ((-0.115, -0.45, -0.12), 0.08),
    "ThighR": ((0.115, -0.27, 0), 0.10), "ShinR": ((0.115, -0.41, 0), 0.08), "FootR": ((0.115, -0.45, -0.12), 0.08),
}
TAIL = {"Tail1": ((0, -0.03, 0.36), 0.12), "Tail2": ((0, 0.14, 0.50), 0.14), "Tail3": ((0, 0.42, 0.56), 0.14)}


def to_blender(p):
    return Vector((p[0], -p[2], p[1]))


def to_game(p):
    return Vector((p[0], p[2], -p[1]))


def linear(color):
    return [((color >> s & 0xFF) / 255) ** 2.2 for s in (16, 8, 0)]


def mix(a, b, t):
    t = min(1, max(0, t))
    return [p + (q - p) * t for p, q in zip(a, b)]


def edge(d, soft=0.010):
    """0보다 안쪽이면 1, 바깥이면 0. 경계는 부드럽다."""
    return min(1, max(0, 0.5 - d / (2 * soft)))


# ---- 도형. 만들고 나면 색(paint)과 뼈(bind)를 정한다.

def current():
    o = bpy.context.object
    bpy.ops.object.shade_smooth()
    return o


def paint(o, color):
    """color는 0xRRGGBB이거나, 게임 좌표를 받아 선형 색을 돌려주는 함수다."""
    data = o.data.color_attributes.new("Color", "FLOAT_COLOR", "POINT").data
    for v in o.data.vertices:
        c = linear(color) if isinstance(color, int) else color(to_game(v.co))
        data[v.index].color = (*c, 1)
    return o


def distance(p, a, b):
    a, b = Vector(a), Vector(b)
    t = min(1, max(0, (p - a).dot(b - a) / (b - a).length_squared))
    return (p - a.lerp(b, t)).length


def bind(o, bones):
    """bones가 이름이면 그 뼈에 고정하고, 표이면 가까운 뼈들을 섞어 따라가게 한다."""
    if isinstance(bones, str):
        o.vertex_groups.new(name=bones).add(range(len(o.data.vertices)), 1, "REPLACE")
        return o
    groups = {name: o.vertex_groups.new(name=name) for name in bones}
    for v in o.data.vertices:
        p = to_game(v.co)
        pull = {n: (r / max(0.01, distance(p, BONES[n][1], end))) ** 5 for n, (end, r) in bones.items()}
        best = sorted(pull, key=pull.get)[-4:]
        total = sum(pull[n] for n in best)
        for n in best:
            groups[n].add([v.index], pull[n] / total, "REPLACE")
    return o


def ball(at, size, detail=20, tilt=(0, 0, 0)):
    """tilt는 게임 좌표의 x, y, z축 회전(도)."""
    bpy.ops.mesh.primitive_uv_sphere_add(segments=detail, ring_count=detail // 2, radius=0.5)
    turn = Matrix.Identity(3)
    for angle, axis in zip(tilt, ((1, 0, 0), (0, 1, 0), (0, 0, 1))):
        turn = Matrix.Rotation(math.radians(angle), 3, to_blender(axis)) @ turn
    scale = Matrix.Diagonal((size[0], size[2], size[1]))
    bpy.context.object.data.transform(Matrix.Translation(to_blender(at)) @ (turn @ scale).to_4x4())
    return current()


def rod(start, end, radius, sides=12, tip=None):
    a, b = to_blender(start), to_blender(end)
    bpy.ops.mesh.primitive_cone_add(vertices=sides, radius1=radius, radius2=radius if tip is None else tip, depth=(b - a).length)
    turn = Vector((0, 0, 1)).rotation_difference(b - a).to_matrix().to_4x4()
    bpy.context.object.data.transform(Matrix.Translation((a + b) / 2) @ turn)
    return current()


def ring(at, radius, thickness, tilt=(0, 0, 0), depth=1.0, tall=1.0):
    bpy.ops.mesh.primitive_torus_add(major_radius=radius, minor_radius=thickness, major_segments=36, minor_segments=10)
    turn = Matrix.Identity(3)
    for angle, axis in zip(tilt, ((1, 0, 0), (0, 1, 0), (0, 0, 1))):
        turn = Matrix.Rotation(math.radians(angle), 3, to_blender(axis)) @ turn
    shape = Matrix.Diagonal((1, depth, tall))
    bpy.context.object.data.transform(Matrix.Translation(to_blender(at)) @ (turn @ shape).to_4x4())
    return current()


def surface(points, faces):
    mesh = bpy.data.meshes.new("surface")
    mesh.from_pydata([to_blender(p) for p in points], [], faces)
    o = bpy.data.objects.new("surface", mesh)
    bpy.context.collection.objects.link(o)
    bpy.ops.object.select_all(action="DESELECT")
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.normals_make_consistent(inside=False)
    bpy.ops.object.mode_set(mode="OBJECT")
    return current()


def grid(shape, columns, rows):
    w = columns + 1
    points = [shape(i / columns, j / rows) for j in range(rows + 1) for i in range(w)]
    return surface(points, [(j * w + i, j * w + i + 1, (j + 1) * w + i + 1, (j + 1) * w + i) for j in range(rows) for i in range(columns)])


def join(parts, name):
    bpy.ops.object.select_all(action="DESELECT")
    for p in parts:
        p.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    o = bpy.context.object
    o.name = o.data.name = name
    return o


def melt(balls, triangles, voxel=0.016, soften=10):
    """(위치, 크기[, 기울기]) 덩어리들을 이음매 없이 한 몸으로 녹인다."""
    o = join([ball(b[0], b[1], 24, *b[2:]) for b in balls], "melt")
    for kind, settings in (("REMESH", {"mode": "VOXEL", "voxel_size": voxel}), ("SMOOTH", {"factor": 0.5, "iterations": soften})):
        mod = o.modifiers.new(kind, kind)
        for key, value in settings.items():
            setattr(mod, key, value)
        bpy.ops.object.modifier_apply(modifier=mod.name)
    mod = o.modifiers.new("DECIMATE", "DECIMATE")
    mod.ratio = min(1, triangles / sum(len(p.vertices) - 2 for p in o.data.polygons))
    bpy.ops.object.modifier_apply(modifier=mod.name)
    return current()


def shell(balls, by, keep, triangles):
    """몸 덩어리를 by만큼 부풀리고, keep(위치)가 양수인 곳만 남긴 옷."""
    o = melt([(b[0], [c + 2 * by for c in b[1]], *b[2:]) for b in balls], triangles)
    mesh = o.data
    worth = [keep(to_game(v.co)) for v in mesh.vertices]
    # 잘린 가장자리가 톱니 모양이 되지 않게 경계선 위로 옮긴다.
    faces, points = [], [to_game(v.co) for v in mesh.vertices]
    cuts = {}

    def cut(a, b):
        key = (min(a, b), max(a, b))
        if key not in cuts:
            cuts[key] = len(points)
            points.append(points[a].lerp(points[b], worth[a] / (worth[a] - worth[b])))
        return cuts[key]

    for polygon in mesh.polygons:
        out, loop = [], list(polygon.vertices)
        for a, b in zip(loop, loop[1:] + loop[:1]):
            if worth[a] > 0:
                out.append(a)
            if (worth[a] > 0) != (worth[b] > 0):
                out.append(cut(a, b))
        if len(out) > 2:
            faces.append(out)
    used = sorted({i for f in faces for i in f})
    index = {old: new for new, old in enumerate(used)}
    bpy.data.objects.remove(o)
    return surface([points[i] for i in used], [[index[i] for i in f] for f in faces])


def along(path, sizes, steps=5):
    """꼬리처럼 점들을 잇는 덩어리. 촘촘해야 매끈하다."""
    out = []
    for i in range(len(path) - 1):
        for k in range(steps if i < len(path) - 2 else steps + 1):
            t = k / steps
            out.append((Vector(path[i]).lerp(Vector(path[i + 1]), t), [a + (b - a) * t for a, b in zip(sizes[i], sizes[i + 1])]))
    return out


def both(make):
    return [make(-1), make(1)]


def side(s):
    return "L" if s < 0 else "R"


class Egg:
    """타원체. 표면에 눈동자나 입을 붙일 수 있다."""

    def __init__(self, at, radii):
        self.at, self.r = at, radii

    def solid(self, detail=24):
        return ball(self.at, [2 * r for r in self.r], detail)

    def on(self, x, y, lift):
        (cx, cy, cz), (rx, ry, rz) = self.at, self.r
        return (x, y, cz - rz * math.sqrt(max(0, 1 - ((x - cx) / rx) ** 2 - ((y - cy) / ry) ** 2)) - 0.004 * lift)

    def spot(self, x, y, wide, tall, lift):
        def shape(u, v):
            a = math.tau * u
            return self.on(x + wide * v * math.cos(a), y + tall * v * math.sin(a), lift)
        return grid(shape, 28, 6)

    def stroke(self, line, thick, lift):
        def shape(u, v):
            k = min(len(line) - 2, int(u * (len(line) - 1)))
            t = u * (len(line) - 1) - k
            x, y = (p + (q - p) * t for p, q in zip(line[k], line[k + 1]))
            return self.on(x, y + (v - 0.5) * thick * (0.3 + math.sin(u * math.pi)), lift)
        return grid(shape, 24, 2)


DARK, WHITE, PINK, TONGUE = 0x241F2E, 0xFFFDF6, 0xF2A3A0, 0xE56A6A
STEEL, GOLD, LEATHER, BROWN = 0xA9B4C4, 0xFFC93C, 0x8A5230, 0x5E3820

# 두 동물이 함께 쓰는 몸. 배가 볼록하고 팔다리가 짧다.
BODY = [
    ((0, -0.09, -0.01), (0.44, 0.34, 0.40)), ((0, 0.05, -0.005), (0.38, 0.32, 0.34)), ((0, 0.18, 0), (0.32, 0.24, 0.27)),
    *[((s * (0.14 + 0.055 * i), 0.17, 0), (0.135, 0.135, 0.135)) for s in (-1, 1) for i in range(6)],
    *[((s * (0.103 + 0.004 * i), -0.16 - 0.055 * i, 0), (0.185 - 0.012 * i,) * 3) for s in (-1, 1) for i in range(5)],
]
PAWS = [
    part for s in (-1, 1) for part in (
        ((s * 0.455, 0.17, -0.005), (0.15, 0.125, 0.145)), ((s * 0.425, 0.185, -0.075), (0.075, 0.07, 0.09)),
        ((s * 0.118, -0.44, -0.045), (0.175, 0.12, 0.27)),
    )
]


def toes(color):
    out = []
    for s in (-1, 1):
        out += [bind(paint(ball((s * 0.118 + 0.05 * i, -0.45, -0.165), (0.062, 0.08, 0.075), 12), color), "Foot" + side(s)) for i in (-1, 0, 1)]
        out += [bind(paint(ball((s * 0.515, 0.17 + 0.0 * i, 0.042 * i), (0.075, 0.075, 0.050), 12), color), "Hand" + side(s)) for i in (-1, 0, 1)]
    return out


def eyes(at, radii, pupil, iris, look=0.012):
    """크고 가까이 붙은 만화 눈."""
    parts = []
    for s in (-1, 1):
        x, y, z = at
        egg = Egg((s * x, y, z), radii)
        rx, ry, _ = radii
        cx, cy = s * (x - look), y - 0.01
        parts += [
            paint(egg.solid(), WHITE),
            paint(egg.spot(cx, cy, rx * pupil, ry * pupil, 1), DARK),
            paint(egg.spot(cx, cy - ry * 0.10, rx * pupil * 0.80, ry * pupil * 0.76, 2), iris),
            paint(egg.spot(cx, cy + ry * 0.02, rx * pupil * 0.50, ry * pupil * 0.55, 3), DARK),
            paint(egg.spot(cx + rx * 0.20, cy + ry * 0.26, rx * 0.21, ry * 0.19, 4), WHITE),
            paint(egg.spot(cx - rx * 0.20, cy - ry * 0.30, rx * 0.10, ry * 0.09, 4), WHITE),
        ]
    return parts


def lids(name, at, radii, color):
    """깜박일 때만 그리는 눈꺼풀."""
    parts = []
    for s in (-1, 1):
        egg = Egg((s * at[0], at[1], at[2]), [r * 1.06 for r in radii])
        x, y = s * at[0], at[1] - radii[1] * 0.25
        parts += [paint(egg.solid(), color),
                  paint(egg.stroke([(x - radii[0] * 0.75, y + 0.02), (x, y - 0.025), (x + radii[0] * 0.75, y + 0.02)], 0.020, 1), DARK)]
    return join([bind(p, "Head") for p in parts], name)


def muzzle(egg, nose, teeth):
    """입, 앞니, 코. egg는 주둥이 타원체다."""
    (_, y, _), (rx, ry, rz) = egg.at, egg.r
    # 아래로 볼록한 웃는 입.
    mouth = [(rx * 0.60 * k / 4, y + ry * (0.42 * (k / 4) ** 2 - 0.36)) for k in range(-4, 5)]
    tip = egg.on(0, y + ry * 0.52, 0)
    parts = [
        paint(egg.stroke(mouth, 0.017, 1.5), DARK),
        paint(ball((0, y + ry * 0.62, tip[2] - 0.015), nose, 18), DARK),
        paint(ball((nose[0] * 0.18, y + ry * 0.62 + nose[1] * 0.28, tip[2] - 0.015 - nose[2] * 0.40), (0.030, 0.018, 0.012), 8), WHITE),
    ]
    if teeth:
        x, z = 0.021, egg.on(0, y - ry * 0.38, 1)[2]
        parts += both(lambda s: paint(ball((s * x, y - ry * 0.44, z), (0.040, 0.062, 0.020), 12), WHITE))
    return parts


# ---- 1P 너구리 정비공

def raccoon():
    grey, light, mask, cream = (linear(c) for c in (0x8D8794, 0xB4AEB8, 0x37303F, 0xFFF1DA))

    def head_color(p):
        x, y, z = abs(p.x), p.y, p.z
        c = mix(grey, light, (0.85 - y) * 1.2 if z > -0.1 else 0)
        if z < 0.05:
            # 눈썹, 눈 둘레의 검은 무늬, 콧등 줄, 주둥이 순서로 덧칠한다.
            tilt = y + (x - 0.15) * 0.42
            c = mix(c, cream, edge(math.hypot((x - 0.18) / 0.25, (tilt - 0.80) / 0.17) * 0.17 - 0.17))
            c = mix(c, mask, edge(math.hypot((x - 0.20) / 0.225, (tilt - 0.695) / 0.150) * 0.15 - 0.15))
            c = mix(c, mask, edge(x - 0.045 + max(0, y - 0.86) * 0.12) if y < 1.04 else 0)
            c = mix(c, cream, edge(math.hypot(x / 0.235, (y - 0.485) / 0.135) * 0.135 - 0.135))
        return c

    skull = [
        ((0, 0.71, 0.01), (0.90, 0.78, 0.80)), ((0, 0.585, -0.02), (0.92, 0.56, 0.74)), ((0, 0.515, -0.33), (0.35, 0.24, 0.30)),
        # 양 볼의 털
        *[((s * (0.36 + 0.040 * i), 0.545 - 0.018 * i, 0.02), (0.26 - 0.042 * i, 0.30 - 0.052 * i, 0.30 - 0.050 * i)) for s in (-1, 1) for i in range(5)],
    ]
    head = [bind(paint(melt(skull, 9000), head_color), "Head")]
    snout = Egg((0, 0.515, -0.33), (0.178, 0.122, 0.158))
    eye_at, eye_size = (0.135, 0.725, -0.315), (0.102, 0.132, 0.095)
    face = eyes(eye_at, eye_size, 0.66, 0x9A5A24) + muzzle(snout, (0.105, 0.075, 0.075), False)
    # 씩 웃을 때 보이는 송곳니와 자신 있는 눈썹
    face += [paint(rod((0.072, 0.505, snout.on(0.072, 0.500, 1)[2]), (0.076, 0.462, snout.on(0.076, 0.470, 1)[2]), 0.016, 8, 0.002), WHITE)]
    face += both(lambda s: paint(ball((s * 0.155, 0.905, -0.345), (0.13, 0.036, 0.045), 14, (0, -s * 18, -s * 7)), 0x37303F))
    head += [bind(p, "Head") for p in face]
    for s in (-1, 1):
        head += [bind(paint(ball((s * 0.295, 1.055, 0.02), (0.235, 0.26, 0.12), 20, (0, 0, -s * 24)), 0x5B5365), "Ear" + side(s)),
                 bind(paint(ball((s * 0.292, 1.050, -0.025), (0.150, 0.180, 0.075), 16, (0, 0, -s * 24)), 0xF3D9C4), "Ear" + side(s))]

    def body_color(p):
        x = abs(p.x)
        c = mix(grey, cream, edge(math.hypot(p.x / 0.15, (p.y + 0.02) / 0.22) * 0.15 - 0.15) if p.z < -0.05 else 0)
        return mix(c, mask, max(edge(0.33 - x), edge(p.y + 0.36)))

    body = [bind(paint(melt(BODY + PAWS, 6500), body_color), FLESH), *toes(0x37303F)]

    # 줄무늬 꼬리
    path = [(0, -0.12, 0.14), (0, -0.09, 0.26), (0, -0.02, 0.38), (0, 0.10, 0.48), (0, 0.24, 0.535), (0, 0.38, 0.55), (0, 0.49, 0.535)]
    tail = melt(along(path, [(w,) * 3 for w in (0.13, 0.20, 0.27, 0.31, 0.31, 0.25, 0.12)]), 2400, 0.02)

    def stripe(p):
        near = min(range(len(path)), key=lambda i: (p - Vector(path[i])).length)
        first, last = max(0, near - 1), min(len(path) - 1, near + 1)
        a, b = Vector(path[first]), Vector(path[last])
        t = first + (p - a).dot(b - a) / (b - a).length_squared * (last - first)
        return mix(light, mask, edge(-math.sin(t * math.pi + 0.5) * 0.05, 0.02))

    body.append(bind(paint(tail, stripe), TAIL))
    out = [join(head + body, "RaccoonBody"), lids("RaccoonLids", eye_at, eye_size, 0x4A4153)]

    # 이마에 올린 고글
    skull_egg = Egg((0, 0.71, 0.01), (0.45, 0.39, 0.40))
    hat = [paint(ring((0, 0.945, 0.02), 0.372, 0.028, (14, 0, 0), 0.90, 1.5), BROWN)]
    for s in (-1, 1):
        x, y = s * 0.118, 0.985
        z = skull_egg.on(x, y, 0)[2]
        a, b = Vector((x, y - 0.02, z + 0.05)), Vector((x + s * 0.012, y + 0.035, z - 0.085))
        hat += [paint(rod(a, b, 0.112, 24, 0.100), GOLD), paint(rod(a.lerp(b, 0.5), b + (b - a) * 0.06, 0.078, 24), 0x63D8EE),
                paint(ball(b + (b - a) * 0.08 + Vector((0.022, 0.026, 0)), (0.040, 0.026, 0.014), 10, (-25, 0, 0)), WHITE)]
    hat.append(paint(rod((-0.05, 0.985, -0.315), (0.05, 0.985, -0.315), 0.028), BROWN))
    out.append(join([bind(p, "Head") for p in hat], "RaccoonHat"))

    # 멜빵 작업복. 배까지 올라온 앞판과 어깨끈이 있다.
    def overalls(p):
        x = abs(p.x)
        if x > 0.21:
            return -1
        bib = min(0.115 + 0.25 * max(0, 0.02 - p.y) - x, 0.165 - p.y) if p.z < 0 else -1
        strap = min(0.028 - abs(x - 0.095), 0.30 - p.y)
        return max(min(-0.005 - p.y, p.y + 0.355), bib, strap)
    suit = [
        bind(paint(shell(BODY, 0.020, overalls, 7000), 0xF07A22), FLESH),
        bind(paint(shell(BODY, 0.028, lambda p: min(0.070 - abs(p.x), 0.105 - p.y, p.y - 0.020) if p.z < 0 else -1, 7000), 0xD65F12), FLESH),
        bind(paint(ring((0, -0.045, -0.008), 0.208, 0.026, (0, 0, 0), 0.92, 1.3), BROWN), "Hips"),
        bind(paint(ball((0, -0.045, -0.210), (0.085, 0.070, 0.035), 14), GOLD), "Hips"),
        *both(lambda s: bind(paint(ball((s * 0.095, 0.150, -0.150), (0.045, 0.045, 0.030), 12), GOLD), "Chest")),
        *both(lambda s: bind(paint(ball((s * 0.205, -0.095, 0.02), (0.085, 0.13, 0.13), 14), LEATHER), "Hips")),
        *both(lambda s: bind(paint(ring((s * 0.115, -0.345, 0.0), 0.083, 0.020, (0, 0, 0), 1.0, 1.4), 0xD65F12), "Shin" + side(s))),
        # 빨간 목수건
        bind(paint(ring((0, 0.262, -0.005), 0.148, 0.042, (6, 0, 0), 0.95), 0xD9342B), "Chest"),
        bind(paint(ball((0, 0.215, -0.150), (0.17, 0.13, 0.05), 14, (-16, 0, 0)), 0xD9342B), "Chest"),
    ]
    out.append(join(suit, "RaccoonSuit"))

    # 몸에 비해 아주 큰 장갑이 1P의 힘을 보여 준다.
    gloves = []
    for s in (-1, 1):
        hand = melt([((s * 0.475, 0.17, 0), (0.24, 0.21, 0.23)), ((s * 0.43, 0.20, -0.115), (0.11, 0.11, 0.14))]
                    + [((s * 0.565, 0.165, 0.066 * i), (0.115, 0.13, 0.082)) for i in (-1, 0, 1)], 1100)
        gloves += [bind(paint(hand, 0xFFC02E), "Hand" + side(s)),
                   bind(paint(ring((s * 0.365, 0.17, 0), 0.080, 0.028, (0, 0, 90)), 0xE89A12), "Hand" + side(s))]
    out.append(join(gloves, "RaccoonGloves"))

    # 등에 멘 커다란 렌치. 달릴 때 늘 보인다.
    z = 0.205
    wrench = [
        rod((-0.22, -0.14, z), (0.21, 0.24, z), 0.040, 10), ball((-0.235, -0.155, z), (0.15, 0.15, 0.08), 16),
        *[rod((0.21, 0.24, z), p, 0.060, 10, 0.036) for p in ((0.19, 0.385, z), (0.36, 0.235, z))], ball((0.22, 0.25, z), (0.20, 0.20, 0.10), 16),
    ]
    out.append(join([bind(paint(p, STEEL), "Chest") for p in wrench]
                    + [bind(paint(rod((-0.13, 0.22, 0.13), (0.13, -0.02, 0.165), 0.018), BROWN), "Chest")], "RaccoonBack"))
    return out


# ---- 2P 하늘다람쥐 비행사

def squirrel():
    blue, dark, cream, rose = (linear(c) for c in (0x7F9CC7, 0x55709E, 0xFFF6E6, 0xF6B0A6))

    def head_color(p):
        x, y, z = abs(p.x), p.y, p.z
        c = mix(blue, dark, edge(x - 0.055, 0.03) * edge(-z - 0.05, 0.1) * 0.8)
        if z < 0.12:
            low = y - 0.575 - 0.10 * math.cos(min(1, x / 0.40) * math.pi)
            c = mix(c, cream, edge(low, 0.012))
        if z < 0:
            c = mix(c, dark, edge(math.hypot((x - 0.165) / 0.155, (y - 0.715) / 0.180) * 0.16 - 0.16))
            c = mix(c, rose, edge(math.hypot((x - 0.315) / 0.075, (y - 0.525) / 0.050) * 0.05 - 0.05) * 0.8)
        return c

    skull = [
        ((0, 0.71, 0.01), (0.88, 0.78, 0.80)), ((0, 0.56, -0.05), (0.86, 0.50, 0.72)), ((0, 0.53, -0.33), (0.27, 0.19, 0.24)),
        *[((s * 0.17, 0.50, -0.27), (0.30, 0.25, 0.26)) for s in (-1, 1)],
    ]
    head = [bind(paint(melt(skull, 9000), head_color), "Head")]
    snout = Egg((0, 0.53, -0.335), (0.150, 0.105, 0.135))
    # 밤에 다니는 동물답게 눈이 아주 크다.
    eye_at, eye_size = (0.158, 0.715, -0.300), (0.118, 0.152, 0.110)
    face = eyes(eye_at, eye_size, 0.80, 0x2C66C9) + muzzle(snout, (0.075, 0.052, 0.055), True)
    face += both(lambda s: paint(ball((s * 0.170, 0.920, -0.330), (0.105, 0.030, 0.035), 12, (0, -s * 18, s * 10)), 0x3E5580))
    head += [bind(p, "Head") for p in face]
    for s in (-1, 1):
        head += [bind(paint(ball((s * 0.295, 1.050, 0.03), (0.215, 0.27, 0.10), 20, (0, 0, -s * 22)), 0x6B87B4), "Ear" + side(s)),
                 bind(paint(ball((s * 0.292, 1.040, -0.010), (0.135, 0.185, 0.065), 16, (0, 0, -s * 22)), 0xF6B9AE), "Ear" + side(s))]

    def body_color(p):
        c = mix(blue, cream, edge(math.hypot(p.x / 0.17, (p.y + 0.02) / 0.26) * 0.17 - 0.17) if p.z < -0.04 else 0)
        return mix(c, cream, max(edge(0.40 - abs(p.x)), edge(p.y + 0.385)))

    body = [bind(paint(melt(BODY + PAWS, 6500), body_color), FLESH), *toes(0xFFE6D2)]

    # 넓적한 깃털 모양 꼬리
    path = [(0, -0.12, 0.14), (0, -0.08, 0.27), (0, 0.00, 0.39), (0, 0.13, 0.48), (0, 0.28, 0.52), (0, 0.42, 0.54), (0, 0.55, 0.60)]
    size = (0.13, 0.24, 0.34, 0.41, 0.41, 0.33, 0.18)
    tail = melt(along(path, [(w, max(0.14, w * 0.55), max(0.12, w * 0.42)) for w in size]), 2600, 0.02)
    body.append(bind(paint(tail, lambda p: mix(blue, cream, max(edge(0.120 - abs(p.x), 0.03) * 0.75, edge(0.47 - p.y, 0.03)))), TAIL))
    out = [join(head + body, "SquirrelBody"), lids("SquirrelLids", eye_at, eye_size, 0x6480AE)]

    # 비행 모자. 귀는 모자 밖으로 나온다. 앞은 이마에서, 뒤는 목덜미에서 끝난다.
    def cap_line(p):
        t = min(1, max(0, (p.z + 0.20) / 0.45))
        return p.y - (0.90 - 0.30 * t * t * (3 - 2 * t))
    cap = [
        paint(shell(skull[:2], 0.022, cap_line, 9000), 0x2459B8),
        # 귀를 덮는 덮개
        *both(lambda s: paint(ball((s * 0.440, 0.660, 0.03), (0.085, 0.30, 0.23), 20, (0, 0, s * 4)), 0x173F8A)),
        *both(lambda s: paint(ball((s * 0.482, 0.640, 0.03), (0.035, 0.085, 0.085), 14), GOLD)),
    ]
    goggles = [paint(ring((0, 0.905, 0.02), 0.398, 0.026, (12, 0, 0), 0.90, 1.5), 0x173F8A)]
    egg = Egg((0, 0.71, 0.01), (0.46, 0.41, 0.42))
    for s in (-1, 1):
        x, y = s * 0.112, 0.965
        z = egg.on(x, y, 0)[2]
        goggles += [paint(ball((x, y, z + 0.005), (0.235, 0.165, 0.110), 22, (32, 0, 0)), LEATHER),
                    paint(ball((x, y + 0.010, z - 0.022), (0.185, 0.120, 0.095), 20, (32, 0, 0)), 0xFFC23A)]
    out.append(join([bind(p, "Head") for p in cap + goggles], "SquirrelHat"))

    # 털 깃이 달린 조끼와 노란 스카프
    vest = [
        bind(paint(shell(BODY, 0.020, lambda p: min(0.205 - abs(p.x), p.y + 0.09, 0.30 - p.y, abs(p.x) - 0.045 + max(0, p.z + 0.05) * 9), 7000),
                   0x2F74DB), FLESH),
        bind(paint(shell(BODY, 0.026, lambda p: min(0.21 - abs(p.x), p.y + 0.10, -0.055 - p.y, abs(p.x) - 0.045 + max(0, p.z + 0.05) * 9), 7000),
                   0x173F8A), FLESH),
        bind(paint(ring((0, 0.262, -0.005), 0.152, 0.048, (6, 0, 0), 0.95), 0xFFC93C), "Chest"),
        bind(paint(ball((0.075, 0.235, 0.140), (0.11, 0.10, 0.08), 14), 0xFFC93C), "Chest"),
        # 뒤로 날리는 스카프 자락
        *[bind(paint(melt([((0.075 + k * 0.045 * i, 0.215 - 0.052 * i, 0.165 + 0.018 * i), (0.105, 0.085, 0.045)) for i in range(5)], 500),
                     (0xFFC93C, 0xF0AE1E)[k < 0]), "Chest") for k in (1, -0.5)],
        # 어깨끈이 달린 가방
        bind(paint(ball((-0.205, -0.085, 0.03), (0.10, 0.15, 0.17), 16), LEATHER), "Hips"),
        bind(paint(ball((-0.225, -0.050, 0.03), (0.085, 0.085, 0.18), 16), BROWN), "Hips"),
    ]
    out.append(join(vest, "SquirrelSuit"))

    gloves = []
    for s in (-1, 1):
        gloves += [bind(paint(ring((s * 0.375, 0.17, 0), 0.072, 0.030, (0, 0, 90)), WHITE), "Fore" + side(s)),
                   bind(paint(ring((s * 0.115, -0.375, 0.005), 0.078, 0.028), WHITE), "Shin" + side(s))]
    out.append(join(gloves, "SquirrelGloves"))

    # 활공할 때 팔과 다리 사이에 펴지는 막
    wings = []
    for s in (-1, 1):
        def shape(u, v):
            inner = Vector((s * 0.15, 0.19 - 0.34 * v, 0.04))
            top, low = Vector((s * 0.60, 0.20, 0.02)), Vector((s * 0.20, -0.44, 0.03))
            outer = top.lerp(low, v) + Vector((s * 0.12, 0.02, 0)) * math.sin(v * math.pi)
            return inner.lerp(outer, u) + Vector((0, 0, 0.05 * math.sin(u * math.pi) * math.sin(v * math.pi)))
        o = grid(shape, 14, 14)
        paint(o, lambda p: linear(0x7F9CC7))
        data = o.data.color_attributes["Color"].data
        groups = {n: o.vertex_groups.new(name=n) for n in ("Chest", "Hips", "Arm" + side(s), "Hand" + side(s), "Thigh" + side(s), "Foot" + side(s))}
        for j in range(15):
            for i in range(15):
                k, u, v = j * 15 + i, i / 14, j / 14
                rim = max(edge(0.90 - u, 0.03), edge(v - 0.05, 0.03) * 0)
                data[k].color = (*mix(blue, cream, rim), 1)
                for n, w in (("Chest", (1 - u) * (1 - v)), ("Hips", (1 - u) * v), ("Hand" + side(s), u * (1 - v)), ("Foot" + side(s), u * v)):
                    groups[n].add([k], w, "REPLACE")
        wings.append(o)
    out.append(join(wings, "SquirrelWings"))
    return out


# ---- 뼈대와 동작

def skeleton():
    data = bpy.data.armatures.new("Skeleton")
    rig = bpy.data.objects.new("Skeleton", data)
    bpy.context.collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    for name, (parent, at) in BONES.items():
        bone = data.edit_bones.new(name)
        # 모든 뼈의 축을 똑같이 두면 회전을 그대로 옮길 수 있다.
        bone.head = to_blender(at)
        bone.tail = bone.head + Vector((0, 0.05, 0))
        bone.parent = data.edit_bones[parent] if parent else None
    bpy.ops.object.mode_set(mode="OBJECT")
    for bone in rig.pose.bones:
        bone.rotation_mode = "QUATERNION"
    return rig


# 게임의 뼈: 1번 묶음의 뼈, 2번 묶음의 뼈
SOURCE = {"Hips": ("DEF-hips", "pelvis"), "Spine": ("DEF-spine.002", "spine_02"), "Chest": ("DEF-spine.003", "spine_03"), "Head": ("DEF-head", "Head")}
for S in "LR":
    for ours, first, second in (("Arm", "upper_arm", "upperarm"), ("Fore", "forearm", "lowerarm"), ("Hand", "hand", "hand"),
                                ("Thigh", "thigh", "thigh"), ("Shin", "shin", "calf"), ("Foot", "foot", "foot")):
        SOURCE[ours + S] = (f"DEF-{first}.{S}", f"{second}_{S.lower()}")

# 묶음 번호, 원래 이름, 게임에서 쓰는 이름
CLIPS = [
    (0, "Idle_Loop", "Idle"), (0, "Walk_Loop", "Walk"), (0, "Jog_Fwd_Loop", "Jog"), (0, "Sprint_Loop", "Sprint"),
    (0, "Jump_Loop", "Air"), (0, "Jump_Land", "Land"), (0, "Dance_Loop", "Dance"),
    (1, "NinjaJump_Idle_Loop", "Tuck"), (1, "OverhandThrow", "Throw"),
]


def spread(turns):
    return {bone + s: (x, y * k, z * k) for bone, (x, y, z) in turns.items() for s, k in (("R", 1), ("L", -1))}


# 직접 만든 자세. 게임 좌표의 x, y, z축 회전(도)이고, x가 +면 팔다리를 앞으로 든다.
OWN = {
    "Glide": {"Spine": (8, 0, 0), "Chest": (10, 0, 0), "Head": (38, 0, 0), **spread({"Arm": (0, 0, 12), "Thigh": (-14, 0, 30), "Shin": (-10, 0, 4), "Foot": (-45, 0, 0)})},
    "Hang": {"Head": (12, 0, 0), "ThighL": (22, 0, -8), "ShinL": (-45, 0, 0), "ThighR": (-12, 0, 8), "ShinR": (-25, 0, 0),
             **spread({"Arm": (0, 0, 66), "Fore": (0, 0, 20)})},
    "Curl": {"Spine": (-22, 0, 0), "Chest": (-22, 0, 0), "Head": (-26, 0, 0), **spread({"Arm": (0, 55, -48), "Fore": (0, 70, 0), "Thigh": (100, 0, 6), "Shin": (-105, 0, 0), "Foot": (20, 0, 0)})},
}


def turn(degrees):
    q = Quaternion()
    for angle, axis in zip(degrees, ((1, 0, 0), (0, 1, 0), (0, 0, 1))):
        q = Quaternion(to_blender(axis), math.radians(angle)) @ q
    return q


def record(rig, name, frames):
    """frames는 (엉덩이 이동, {뼈: 부모에 대한 회전})의 목록."""
    rig.animation_data_create()
    rig.animation_data.action = bpy.data.actions.new(name)
    rig.animation_data.action.use_fake_user = True
    last = {}
    for f, (hips, turns) in enumerate(frames):
        for bone in rig.pose.bones:
            q = turns.get(bone.name, Quaternion())
            if bone.name in last and last[bone.name].dot(q) < 0:
                q = -q
            last[bone.name] = q
            bone.rotation_quaternion = q
            bone.keyframe_insert("rotation_quaternion", frame=f)
        rig.pose.bones["Hips"].location = hips
        rig.pose.bones["Hips"].keyframe_insert("location", frame=f)


def retarget(rig, path, pack):
    before = set(bpy.data.objects)
    actions = set(bpy.data.actions)
    bpy.ops.import_scene.gltf(filepath=path)
    added = [o for o in bpy.data.objects if o not in before]
    source = next(o for o in added if o.type == "ARMATURE")
    clips = {a.name.split(".")[0]: a for a in bpy.data.actions if a not in actions}
    source.animation_data_create()
    for track in list(source.animation_data.nla_tracks):
        source.animation_data.nla_tracks.remove(track)
    # 원본은 -Y를, 우리 모형은 +Y를 본다.
    about = Quaternion((0, 0, 1), math.pi)
    world = source.matrix_world.to_quaternion()
    bones = {ours: names[pack] for ours, names in SOURCE.items()}
    rest = {n: (world @ source.data.bones[n].matrix_local.to_quaternion()).inverted() for n in bones.values()}
    hip = bones["Hips"]
    rest_hip = source.matrix_world @ source.data.bones[hip].head_local
    scale = 0.36 / rest_hip.z
    result = []
    for number, name, ours in CLIPS:
        if number != pack:
            continue
        source.animation_data.action = clips[name]
        if clips[name].slots:
            source.animation_data.action_slot = clips[name].slots[0]
        start, end = (round(f) for f in clips[name].frame_range)
        frames = []
        for f in range(start, end + 1):
            bpy.context.scene.frame_set(f)
            full = {}
            for bone, n in bones.items():
                q = world @ source.pose.bones[n].matrix.to_quaternion() @ rest[n]
                full[bone] = about @ q @ about.inverted()
            # 배가 볼록하므로 팔을 벌리고, 큰 머리는 덜 끄덕인다.
            for s, k in (("L", -1), ("R", 1)):
                for part in ("Arm", "Fore", "Hand"):
                    full[part + s] = Quaternion(to_blender((0, 0, 1)), math.radians(k * 16)) @ full[part + s]
            full["Head"] = full["Head"].slerp(Quaternion(), 0.45)
            turns = {}
            for bone, q in full.items():
                parent = BONES[bone][0]
                turns[bone] = full[parent].inverted() @ q if parent else q
            moved = about @ (source.matrix_world @ source.pose.bones[hip].head - rest_hip) * scale
            frames.append((Vector((moved.x, 0, moved.z)), turns))
        result.append((ours, frames))
    for o in added:
        bpy.data.objects.remove(o)
    for a in list(bpy.data.actions):
        if a not in actions:
            bpy.data.actions.remove(a)
    for ours, frames in result:
        record(rig, ours, frames)


def preview(path, rig, made):
    """동작마다 네 순간을 뒤쪽 옆에서 그린다. 윗줄은 앞, 옆, 뒤에서 본 모습이다."""
    scene = bpy.context.scene
    names = [a.name for a in bpy.data.actions]
    shots = [("Idle", 0, a, who) for who in ("Raccoon", "Squirrel") for a in (155, 80, 0)] + [("Idle", 0, 180, "Raccoon"), ("Idle", 0, 180, "Squirrel")]
    for i, name in enumerate(names):
        end = bpy.data.actions[name].frame_range[1]
        shots += [(name, end * k / 4, 60, ("Raccoon", "Squirrel")[(i + k // 2) % 2]) for k in range(4)]
    for i, (name, frame, angle, who) in enumerate(shots):
        rig.animation_data.action = bpy.data.actions[name]
        rig.animation_data.action_slot = rig.animation_data.action.slots[0]
        scene.frame_set(round(frame))
        graph = bpy.context.evaluated_depsgraph_get()
        spin = Matrix.Rotation(math.radians(angle), 4, "Z")
        place = Matrix.Translation(((i % 8) * 1.75 - 6.1, 0, -(i // 8) * 2.05)) @ spin
        for o in made:
            if not o.name.startswith(who) or o.name.endswith("Lids") or (o.name.endswith("Wings") and name != "Glide"):
                continue
            copy = bpy.data.objects.new("preview", bpy.data.meshes.new_from_object(o.evaluated_get(graph)))
            copy.matrix_world = place
            bpy.context.collection.objects.link(copy)
    for o in made:
        o.hide_render = True
    rows = -(-len(shots) // 8)
    scene.world = bpy.data.worlds.new("sky")
    background = next(n for n in scene.world.node_tree.nodes if n.type == "BACKGROUND")
    background.inputs[0].default_value = (0.55, 0.72, 0.85, 1)
    background.inputs[1].default_value = 0.8
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 2.6
    sun.rotation_euler = (math.radians(45), math.radians(20), 0)
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    camera.data.type = "ORTHO"
    camera.data.ortho_scale = 14
    camera.location = (0, -20, 0.35 - (rows - 1) * 1.025)
    camera.rotation_euler = (math.pi / 2, 0, 0)
    for o in (sun, camera):
        bpy.context.collection.objects.link(o)
    scene.camera = camera
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x = 1900
    scene.render.resolution_y = round(1900 * rows * 2.05 / 14)
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)


out, *packs = sys.argv[sys.argv.index("--") + 1:]
plain = bpy.data.materials.new("Vertex")
nodes = plain.node_tree.nodes
shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
shader.inputs["Roughness"].default_value = 0.8
color = nodes.new("ShaderNodeVertexColor")
color.layer_name = "Color"
plain.node_tree.links.new(color.outputs[0], shader.inputs["Base Color"])

made = raccoon() + squirrel()
rig = skeleton()
for o in made:
    o.data.materials.clear()
    o.data.materials.append(plain)
    o.parent = rig
    o.modifiers.new("Skeleton", "ARMATURE").object = rig
    o.data.calc_loop_triangles()
    print("PART", o.name, len(o.data.loop_triangles))
for pack, path in enumerate(packs[:2]):
    retarget(rig, path, pack)
for name, pose in OWN.items():
    record(rig, name, [(Vector(), {bone: turn(t) for bone, t in pose.items()})] * 2)
print("CLIPS", [(a.name, a.frame_range[1]) for a in bpy.data.actions])
bpy.ops.export_scene.gltf(
    filepath=out, export_format="GLB", export_yup=True, export_texcoords=False, export_materials="EXPORT",
    export_vertex_color="ACTIVE", export_animations=True, export_animation_mode="ACTIONS", export_force_sampling=True,
    export_optimize_animation_size=True)
if packs[2:]:
    preview(packs[2], rig, made)
