"""보스와 소품을 빚는 찰흙. 덩어리를 거리 함수로 이어 붙여 한 겹으로 뽑고, 음영과 모서리 빛을 정점 색으로 칠한다.

좌표는 게임과 같다. y가 위이고 -z가 앞이다. DRAFT=1로 실행하면 거칠게 빨리 뽑는다.
"""

import math
import os
import sys
from concurrent.futures import ThreadPoolExecutor

import bpy
import numpy as np
import openvdb
from mathutils import Matrix, Vector

DRAFT = "DRAFT" in os.environ

bpy.ops.wm.read_factory_settings(use_empty=True)
made = []


def rgb(color):
    return np.array([((color >> s & 0xFF) / 255) ** 2.2 for s in (16, 8, 0)], np.float32)


def v(*p):
    return np.array(p, np.float32)


# ---- 거리 함수. p는 (n, 3)이고 안쪽이 음수다.

def ball(p, at, size):
    """size는 게임의 Ball처럼 지름이다."""
    r = v(*size) / 2 if np.ndim(size) else v(size, size, size) / 2
    q = p - v(*at)
    a = np.linalg.norm(q / r, axis=1)
    return a * (a - 1) / np.maximum(np.linalg.norm(q / r**2, axis=1), 1e-6)


def tube(p, path, radii):
    """점들을 잇는 굵기가 변하는 관."""
    best = np.full(len(p), 9.0, np.float32)
    for a, b, ra, rb in zip(path, path[1:], radii, radii[1:]):
        a, b = v(*a), v(*b)
        t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
        best = np.minimum(best, np.linalg.norm(p - a - t[:, None] * (b - a), axis=1) - (ra + (rb - ra) * t))
    return best


def polygon(x, y, points):
    best, inside = np.full(len(x), 81.0, np.float32), np.ones(len(x), np.float32)
    for (ax, ay), (bx, by) in zip(points, points[-1:] + points[:-1]):
        ex, ey, wx, wy = bx - ax, by - ay, x - ax, y - ay
        t = np.clip((wx * ex + wy * ey) / (ex * ex + ey * ey), 0, 1)
        best = np.minimum(best, (wx - ex * t) ** 2 + (wy - ey * t) ** 2)
        above, below, left = y >= ay, y < by, ex * wy > ey * wx
        inside = np.where((above & below & left) | (~above & ~below & ~left), -inside, inside)
    return inside * np.sqrt(best)


def lathe(p, points, squash=1.0, folds=0, deep=0.0, top=0.0, low=-1.0, phase=0.0):
    """(반지름, 높이) 단면을 y축으로 돌린다. folds는 top에서 low로 갈수록 깊어지는 옷 주름의 수다."""
    x, z = p[:, 0], p[:, 2] / squash
    r = np.hypot(x, z)
    if folds:
        a = np.arctan2(z, x) + phase
        wave = np.cos(a * folds) + 0.45 * np.cos(a * (folds * 2 - 3) + 1.3)
        r = r - deep * wave * np.clip((top - p[:, 1]) / (top - low), 0, 1.2)
    return polygon(r, p[:, 1], [(-points[0][0], points[0][1])] + points + [(-points[-1][0], points[-1][1])]) * 0.8


def ring(p, at, axis, wide, thick, flat=1.0):
    """axis 둘레의 고리."""
    q, axis = p - v(*at), v(*axis) / np.linalg.norm(axis)
    h = q @ axis
    return np.hypot(np.linalg.norm(q - h[:, None] * axis, axis=1) - wide, h / flat) - thick


def noise(p, size):
    q = p / size
    x, y, z = q[:, 0], q[:, 1], q[:, 2]
    return (np.sin(x * 2.1 + 1.7 * np.sin(y * 1.3 + z)) + np.sin(y * 2.4 + 1.5 * np.sin(z * 1.7 + x * 0.8)) + np.sin(z * 2.2 + 1.6 * np.sin(x * 1.5 + y))) / 3


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def turned(p, at, tilt, shape):
    """at을 원점으로 삼고 (x, y, z)도 기울인 자리에서 잰다. 게임의 `critters::tilt`와 같은 차례다."""
    x, y, z = (math.radians(t) for t in tilt)
    turn = Matrix.Rotation(y, 3, "Y") @ Matrix.Rotation(x, 3, "X") @ Matrix.Rotation(z, 3, "Z")
    return shape((p - v(*at)) @ np.array(turn, np.float32))


def front(field, x, y):
    """앞에서 (x, y)를 볼 때 처음 닿는 표면의 자리. 입이나 무늬를 얼굴에 붙일 때 쓴다."""
    z = np.linspace(-1.2, 1.2, 2401, dtype=np.float32)
    inside = field(np.stack([np.full_like(z, x), np.full_like(z, y), z], 1)) < 0
    assert inside.any(), f"({x}, {y})에는 표면이 없다"
    return x, y, float(z[inside.argmax()])


class Clay:
    """덩어리를 차례로 붙인다. 색은 표면에 가장 가까운 덩어리를 따른다."""

    def __init__(self, p, bones=None):
        self.p = p
        # 뼈마다 따르는 비율. 거리만 잴 때는 세지 않는다.
        self.bones = bones
        self.w = self.hold = None
        if bones:
            self.on(next(iter(bones)))
            self.w = self.hold.copy()
        self.d = np.full(len(p), 9.0, np.float32)
        self.c = np.ones((len(p), 3), np.float32)

    def tone(self, color):
        return color if isinstance(color, np.ndarray) and color.ndim == 2 else rgb(color)

    def paint(self, where, color):
        w = np.clip(where, 0, 1)[:, None]
        self.c = self.c * (1 - w) + self.tone(color) * w

    def on(self, name):
        """이제부터 붙이는 덩어리는 이 뼈를 따른다."""
        if self.bones:
            self.hold = np.zeros((len(self.p), len(self.bones)), np.float32)
            self.hold[:, list(self.bones).index(name)] = 1

    def limb(self, *names, soft=0.08):
        """이제부터 붙이는 덩어리는 이어진 뼈들을 따라 굽는다. soft는 관절 앞뒤로 섞이는 길이다."""
        if not self.bones:
            return
        at = [v(*self.bones[n][1]) for n in names]
        way = [(b - a) / np.linalg.norm(b - a) for a, b in zip(at, at[1:])]
        way.append(way[-1])
        self.hold = np.zeros((len(self.p), len(self.bones)), np.float32)
        order, left = list(self.bones), np.ones(len(self.p), np.float32)
        for i, name in enumerate(names):
            past = 0
            if i + 1 < len(names):
                turn = way[i] + way[i + 1]
                past = smooth(-soft, soft, (self.p - at[i + 1]) @ (turn / np.linalg.norm(turn)))
            self.hold[:, order.index(name)] = left * (1 - past)
            left = left * past

    def follow(self, bone, how):
        """이미 붙인 덩어리가 how(0~1)만큼 이 뼈를 따르게 한다."""
        if self.w is not None:
            self.on(bone)
            self.w = self.w * (1 - how[:, None]) + self.hold * how[:, None]

    def skirt(self, base, *names, top=0.0, low=-1.0):
        """이제부터 붙이는 덩어리는 top에서 low로 갈수록 base 대신 둘레의 뼈를 따른다. 뼈는 도는 차례로 적는다."""
        if not self.bones:
            return
        self.on(base)
        order = list(self.bones)
        around = [math.atan2(self.bones[n][1][2], self.bones[n][1][0]) for n in names]
        a = np.arctan2(self.p[:, 2], self.p[:, 0])
        loose = smooth(top, low, self.p[:, 1])
        near = np.stack([np.clip(1 - np.abs((a - t + math.pi) % math.tau - math.pi) / (math.tau / len(names)), 0, 1) for t in around], 1)
        near /= np.maximum(near.sum(1, keepdims=True), 1e-6)
        self.hold[:, order.index(base)] = 1 - loose
        for i, name in enumerate(names):
            self.hold[:, order.index(name)] = loose * near[:, i]

    def add(self, d, color, blend=0.02):
        self.paint(smooth(-0.012, 0.012, self.d - d), color)
        if self.w is not None:
            # 이음매가 넓을수록 넓게 섞어, 굽혀도 찢어지지 않게 한다.
            wide = max(0.012, blend * 0.6)
            t = smooth(-wide, wide, self.d - d)[:, None]
            self.w = self.w * (1 - t) + self.hold * t
        h = np.maximum(blend - np.abs(self.d - d), 0) / blend
        self.d = np.minimum(self.d, d) - h * h * blend / 4

    def cut(self, d, color):
        self.paint(smooth(-0.012, 0.012, -d - self.d), color)
        self.d = np.maximum(self.d, -d)

    def mix(self, a, b, size, bias=0.0):
        t = smooth(-0.5, 0.5, noise(self.p, size) + bias)[:, None]
        return rgb(a) * (1 - t) + rgb(b) * t


# ---- 뽑아내기

def sculpt(name, shape, low, high, step, triangles, bones=None, face=None, fluffy=False, shine=1.0):
    """bones를 주면 뼈를 따르는 비율도 담는다. face는 그늘을 덜 칠할 (자리, 크기)이고, fluffy는 뭉치째 바깥을 보게 한다. shine은 모서리 빛의 세기다."""
    if DRAFT:
        step, triangles = step * 1.7, triangles // 3
    axes = [np.arange(a, b, step, np.float32) for a, b in zip(low, high)]
    size = [len(a) for a in axes]
    points = np.stack(np.meshgrid(*axes, indexing="ij"), -1).reshape(-1, 3)

    def measure(part):
        clay = Clay(part)
        shape(clay)
        return clay.d

    # numpy는 계산하는 동안 다른 스레드를 막지 않는다.
    with ThreadPoolExecutor(8) as pool:
        field = np.concatenate(list(pool.map(measure, np.array_split(points, len(points) // 100_000 + 1)))).reshape(size)
    # 상자 가장자리에 닿으면 모형이 잘린다.
    edge = min(field[0].min(), field[-1].min(), field[:, 0].min(), field[:, -1].min(), field[:, :, 0].min(), field[:, :, -1].min())
    assert edge > 0, f"{name}이 상자 밖으로 나간다: {edge}"
    grid = openvdb.FloatGrid(9.0)
    grid.copyFromArray(field)
    verts, quads = grid.convertToQuads(isovalue=0.0)
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata((verts * step + v(*low)).tolist(), [], quads.tolist())
    thing = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(thing)
    bpy.context.view_layer.objects.active = thing
    modifier = thing.modifiers.new("fewer", "DECIMATE")
    modifier.ratio = min(1, triangles / (len(quads) * 2))
    bpy.ops.object.modifier_apply(modifier="fewer")
    mesh = thing.data
    # 삼각형을 줄이다 겹친 면을 버린다.
    mesh.validate()

    p = np.empty(len(mesh.vertices) * 3, np.float32)
    mesh.vertices.foreach_get("co", p)
    p = p.reshape(-1, 3)

    def probe(q, bones=None):
        clay = Clay(q, bones)
        shape(clay)
        return clay

    here = probe(p, bones)
    e = 0.012
    normal = np.stack([probe(p + v(*d) * e).d - probe(p - v(*d) * e).d for d in np.eye(3)], 1)
    normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-6)
    # 밖으로 나가도 거리가 늘지 않으면 틈이고, 안으로 들어가도 깊어지지 않으면 모서리다.
    shade = sum(w * np.clip(1 - probe(p + normal * far).d / far, 0, 1) for far, w in ((0.06, 0.45), (0.16, 0.45), (0.4, 0.35)))
    if face:
        # 머리카락이 드리운 그늘로 얼굴이 칙칙해지지 않게 한다.
        at, size = face
        shade = shade * (1 - 0.75 * smooth(0.02, -0.02, ball(p, at, size)))
    crest = np.clip(1 + probe(p - normal * 0.05).d / 0.05, 0, 1)
    color = here.c * (1 - 0.62 * np.clip(shade, 0, 1))[:, None] * v(1, 0.97, 1.03)
    color = color + (1.25 * color + 0.03) * (0.42 * shine * crest * (1 - np.clip(shade * 2, 0, 1)))[:, None]
    if fluffy:
        # 얇은 잎이 제각각 뒤를 보면 가장자리 빛으로 허옇게 뜨므로 뭉치째 바깥을 보게 한다.
        normal = normal + 0.6 * p / np.linalg.norm(p, axis=1, keepdims=True)
        normal /= np.linalg.norm(normal, axis=1, keepdims=True)
        color = color * 1.4
    mesh.shade_smooth()
    mesh.normals_split_custom_set_from_vertices(normal.tolist())
    paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
    paint.data.foreach_set("color", np.concatenate([np.clip(color, 0, 1), np.ones((len(p), 1))], 1).astype(np.float32).ravel())
    mesh.color_attributes.active_color = paint
    mesh.transform(Matrix.Rotation(math.pi / 2, 4, "X"))
    if bones:
        # 정점마다 가장 센 넷만 남긴다.
        weights = here.w * (here.w >= np.sort(here.w, 1)[:, -min(4, len(bones))][:, None])
        weights = np.where(weights < 0.02, 0, weights)
        weights /= weights.sum(1, keepdims=True)
        for n, bone in enumerate(bones):
            group = thing.vertex_groups.new(name=bone)
            for i in np.nonzero(weights[:, n])[0]:
                group.add([int(i)], float(weights[i, n]), "REPLACE")
        thing.parent = skeleton(bones)
        thing.modifiers.new("Skeleton", "ARMATURE").object = thing.parent
    made.append(thing)
    print(name, len(mesh.polygons), "삼각형", p.min(0).round(2), p.max(0).round(2))


def strands(thing, roots, ways, long, thick, colors):
    """빚은 덩어리에 털 가닥을 심는다. 가닥은 ways로 나와 무게에 눌려 처지는 세모뿔이고, 좌표는 게임의 것이다."""
    ways = ways / np.linalg.norm(ways, axis=1, keepdims=True)
    side = np.cross(ways, v(0.3, 0.1, 1.0))
    side /= np.linalg.norm(side, axis=1, keepdims=True)
    up = np.cross(side, ways)
    at, out, color, faces = [], [], [], []
    for r, w, a, b, l, t, c in zip(roots, ways, side, up, long, thick, colors):
        n = len(at)
        bend = r + w * l * 0.55 - v(0, 0.12 * l, 0)
        for base, wide, tone in ((r - w * 0.01, t, 0.55), (bend, t * 0.7, 0.95)):
            for i in range(3):
                q = a * math.cos(i * math.tau / 3) + b * math.sin(i * math.tau / 3)
                at.append(base + q * wide)
                out.append(q)
                color.append(c * tone)
        at.append(r + w * l - v(0, 0.42 * l, 0))
        out.append(w)
        color.append(c * 1.35)
        for i in range(3):
            j = (i + 1) % 3
            faces += [(n + i, n + j, n + 3 + j, n + 3 + i), (n + 3 + i, n + 3 + j, n + 6)]
    detail("Strands", [(None, (at, out, color, faces))], None)
    hair = made.pop()
    bpy.ops.object.select_all(action="DESELECT")
    hair.select_set(True)
    thing.select_set(True)
    bpy.context.view_layer.objects.active = thing
    bpy.ops.object.join()


def skin_of(thing):
    """빚은 덩어리의 꼭짓점 자리와 바깥쪽과 색. 자리는 게임의 좌표다."""
    mesh = thing.data
    p, out, tint = (np.empty(len(mesh.vertices) * n, np.float32) for n in (3, 3, 4))
    mesh.vertices.foreach_get("co", p)
    mesh.vertices.foreach_get("normal", out)
    mesh.color_attributes["Color"].data.foreach_get("color", tint)
    p, out = (a.reshape(-1, 3)[:, [0, 2, 1]] * v(1, 1, -1) for a in (p, out))
    return p, out, tint.reshape(-1, 4)[:, :3]


def detail(name, parts, bones):
    """빚지 않고 면으로 바로 만드는 또렷한 부품. parts는 (따르는 뼈, (점, 바깥쪽, 색, 네모))다."""
    at, out, color, quads, owner = [], [], [], [], []
    for bone, (p, n, c, q) in parts:
        owner += [bone] * len(p)
        for one in q:
            # 바깥쪽을 보게 도는 차례를 맞춘다.
            i, j, k = one[:3]
            if np.cross(p[j] - p[i], p[k] - p[i]) @ n[i] < 0 or np.allclose(p[i], p[j]) and np.cross(p[k] - p[j], p[one[3]] - p[j]) @ n[i] < 0:
                one = one[::-1]
            quads.append(tuple(i + len(at) for i in one))
        at, out, color = at + list(p), out + list(n), color + list(c)
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata([tuple(map(float, p)) for p in at], [], quads)
    mesh.shade_smooth()
    mesh.normals_split_custom_set_from_vertices([tuple(map(float, n)) for n in out])
    paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
    paint.data.foreach_set("color", np.array([(*c, 1) for c in color], np.float32).ravel())
    mesh.color_attributes.active_color = paint
    mesh.transform(Matrix.Rotation(math.pi / 2, 4, "X"))
    thing = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(thing)
    if bones:
        for one in bones:
            thing.vertex_groups.new(name=one)
        for i, bone in enumerate(owner):
            thing.vertex_groups[bone].add([i], 1.0, "REPLACE")
        thing.parent = skeleton(bones)
        thing.modifiers.new("Skeleton", "ARMATURE").object = thing.parent
    made.append(thing)


rigs = {}


def skeleton(bones):
    """{이름: (부모, 자리)}로 뼈대를 만든다. 모든 뼈의 축은 똑같다. 부모는 자식보다 앞에 적는다."""
    if id(bones) in rigs:
        return rigs[id(bones)]
    data = bpy.data.armatures.new("Skeleton")
    rig = rigs[id(bones)] = bpy.data.objects.new("Skeleton", data)
    bpy.context.collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    for name, (parent, (x, y, z)) in bones.items():
        bone = data.edit_bones.new(name)
        bone.head = Vector((x, -z, y))
        bone.tail = bone.head + Vector((0, 0.05, 0))
        bone.parent = data.edit_bones[parent] if parent else None
    bpy.ops.object.mode_set(mode="OBJECT")
    return rig


def export(out):
    bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, export_texcoords=False, export_animations=False,
                              export_vertex_color="ACTIVE", export_active_vertex_color_when_no_material=True)


def picture(path, spots, turns=(0.35,)):
    """spots는 부품마다의 (가로, 높이)다. turns만큼 돌려 가며 옆으로 늘어놓는다."""
    scene = bpy.context.scene
    material = bpy.data.materials.new("Paint")
    tree = material.node_tree
    source = tree.nodes.new("ShaderNodeVertexColor")
    source.layer_name = "Color"
    tree.links.new(source.outputs[0], next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"])
    far = max(abs(x) for x, _ in spots.values()) * 2 + 7
    for o in made:
        o.parent = None
        o.modifiers.clear()
        o.data.materials.append(material)
        x, y = spots[o.name]
        for n, turn in enumerate(turns):
            one = o if n == 0 else o.copy()
            if n:
                bpy.context.collection.objects.link(one)
            # 앞(-z)이 카메라를 보게 돌린다.
            one.rotation_euler = (0, 0, math.pi + turn)
            one.location = (x + n * far, 0, y)
    wide = far * len(turns)
    scene.world = bpy.data.worlds.new("sky")
    background = next(n for n in scene.world.node_tree.nodes if n.type == "BACKGROUND")
    background.inputs[0].default_value = (0.55, 0.65, 0.72, 1)
    background.inputs[1].default_value = 0.7
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 2.6
    sun.rotation_euler = (math.radians(48), math.radians(-22), 0)
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    camera.data.type = "ORTHO"
    camera.data.ortho_scale = wide
    camera.location = (wide / 2 - far / 2, -34, 2)
    camera.rotation_euler = (math.radians(87), 0, 0)
    for o in (sun, camera):
        bpy.context.collection.objects.link(o)
    scene.camera = camera
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x, scene.render.resolution_y = 620 * len(turns), 620
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)
