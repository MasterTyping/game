"""두 주인공이 변신한 모습을 만든다. 1P는 고양이로, 2P는 새로 변신한다. 주인공은 `wanderers.py`가 만든다. 아래의 `one`과 `two`는 예전 주인공이라 더는 쓰지 않는다.

blender --background --factory-startup --python game/assets/heroes.py -- \\
    cat|bird 받은_에셋_폴더 나올.glb [미리보기.png]

두 아이의 얼굴과 손, 1P의 머리카락은 `ari_base.blend`(inessato93의 Long-Haired Princess, CC BY 4.0)를 아이에 맞게 고친 것이다.
신발과 2P의 꼬리는 LapaModels의 Free Chibi Dragons, 1P의 꼬리와 고양이는 Free cat(CC-BY, AI 생성)이고, 몸과 옷은 여기서 만든다.
새는 Kilutica 3d의 Yellow Canary(Fab 스탠다드)다.
받은 모형에는 뼈대가 없거나 다르므로 게임의 뼈대를 새로 붙이고, 텍스처 한 장에 색을 다시 옮겨 담는다.
동작은 Quaternius의 Universal Animation Library 1, 2(CC0)를 옮긴 것과 직접 만든 것이다.
좌표는 게임과 같다. y가 위, -z가 앞, 발바닥이 -0.5다.
"""

import colorsys
import math
import os
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector
from mathutils.bvhtree import BVHTree

FPS = 30
SIZE = 1024
who, assets, out, *view = sys.argv[sys.argv.index("--") + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.scene.render.fps = FPS


def to_blender(p):
    return Vector((p[0], -p[2], p[1]))


def to_game(p):
    return Vector((p[0], p[2], -p[1]))


def current():
    o = bpy.context.object
    bpy.ops.object.shade_smooth()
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


def along(path, sizes, steps=5):
    """꼬리처럼 점들을 잇는 덩어리. 촘촘해야 매끈하다."""
    out = []
    for i in range(len(path) - 1):
        for k in range(steps if i < len(path) - 2 else steps + 1):
            t = k / steps
            out.append((Vector(path[i]).lerp(Vector(path[i + 1]), t), [a + (b - a) * t for a, b in zip(sizes[i], sizes[i + 1])]))
    return out


def side(s):
    return "L" if s < 0 else "R"


# ---- 받은 모형 다듬기. 점은 (n, 3) 배열의 게임 좌표다.

def smooth(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


def points(o):
    p = np.array([v.co for v in o.data.vertices])
    return np.stack([p[:, 0], p[:, 2], -p[:, 1]], 1)


def move(o, p):
    o.data.vertices.foreach_set("co", np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1).ravel())
    o.data.update()


def modify(o, kind, **settings):
    bpy.context.view_layer.objects.active = o
    mod = o.modifiers.new(kind, kind)
    for key, value in settings.items():
        setattr(mod, key, value)
    bpy.ops.object.modifier_apply(modifier=mod.name)


def triangles(o):
    return sum(len(p.vertices) - 2 for p in o.data.polygons)


def slim(o, count):
    modify(o, "DECIMATE", ratio=min(1, count / triangles(o)))
    return o


def pixels(image):
    """sRGB 값의 (줄, 칸, 3) 배열. 첫 줄이 v=0이다."""
    w, h = image.size
    a = np.empty(w * h * 4, np.float32)
    image.pixels.foreach_get(a)
    a = a.reshape(h, w, 4)[:, :, :3]
    k = max(1, w // 2048)
    return a[: h // k * k, : w // k * k].reshape(h // k, k, w // k, k, 3).mean((1, 3))


def bring(path, height):
    """GLB를 읽어 앞을 -z로 돌리고 키를 맞춘다. 삼각형이 150만 개라 먼저 줄인다."""
    bpy.ops.import_scene.gltf(filepath=os.path.join(assets, path))
    o = next(o for o in bpy.context.selected_objects if o.type == "MESH")
    o.data.transform(o.matrix_world)
    o.parent = None
    o.matrix_world = Matrix()
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.remove_doubles(threshold=1e-6)
    bpy.ops.object.mode_set(mode="OBJECT")
    slim(o, 180000)
    p = points(o)
    p *= height / (p[:, 1].max() - p[:, 1].min())
    p[:, 1] -= p[:, 1].min() + 0.5
    p[:, 0] *= -1
    p[:, 2] *= -1
    move(o, p)
    shader = next(n for n in o.data.materials[0].node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    return o, pixels(shader.inputs["Base Color"].links[0].from_node.image)


class Picture:
    """받은 모형의 색. 다듬은 표면의 가장 가까운 곳에서 원래 텍스처의 색을 찾는다."""

    def __init__(self, o, image, before=None, dye=None):
        mesh = o.data
        mesh.calc_loop_triangles()
        self.corners = np.array([t.vertices for t in mesh.loop_triangles])
        loops = np.array([t.loops for t in mesh.loop_triangles])
        uv = np.empty(len(mesh.loops) * 2, np.float32)
        mesh.uv_layers.active.data.foreach_get("uv", uv)
        self.uv = uv.reshape(-1, 2)[loops]
        self.at = np.array([v.co for v in mesh.vertices])
        # 색을 바꿀 때는 다듬기 전의 위치로 판단한다.
        self.before = points(o) if before is None else before
        self.tree = BVHTree.FromPolygons([tuple(c) for c in self.at], [tuple(int(i) for i in c) for c in self.corners])
        self.image, self.dye = image, dye

    def nearest(self, where):
        near = [self.tree.find_nearest(Vector(p)) for p in where]
        return np.array([n[0] for n in near]), np.array([n[2] for n in near])

    def __call__(self, where, covered=None, cover=None):
        """covered인 면의 색은 cover(높이)로 덮는다."""
        hit, face = self.nearest(where)
        a, b, c = (self.at[self.corners[face, k]] for k in range(3))
        ab, ac, ap = b - a, c - a, hit - a

        def dot(u, v):
            return (u * v).sum(1)
        area = np.maximum(dot(ab, ab) * dot(ac, ac) - dot(ab, ac) ** 2, 1e-18)
        v = (dot(ac, ac) * dot(ap, ab) - dot(ab, ac) * dot(ap, ac)) / area
        w = (dot(ab, ab) * dot(ap, ac) - dot(ab, ac) * dot(ap, ab)) / area
        k = np.clip(np.stack([1 - v - w, v, w], 1), 0, 1)
        k /= k.sum(1, keepdims=True)
        uv = (self.uv[face] * k[:, :, None]).sum(1)
        h, w = self.image.shape[:2]
        color = self.image[(uv[:, 1] % 1 * h).astype(int) % h, (uv[:, 0] % 1 * w).astype(int) % w]
        if self.dye:
            color = self.dye((self.before[self.corners[face]] * k[:, :, None]).sum(1), color)
        if covered is not None:
            under = covered[self.corners[face]].any(1)
            color[under] = cover(where[under, 2])
        return color


def srgb(color):
    return np.array([(color >> s & 0xFF) / 255 for s in (16, 8, 0)])


def fill(color, count):
    return np.tile(srgb(color), (count, 1))


def plain(color):
    return lambda where: fill(color, len(where))


def painted(color):
    """게임 좌표 (n, 3)을 받아 색 (n, 3)을 돌려주는 함수로 칠한다."""
    return lambda where: color(np.stack([where[:, 0], where[:, 2], -where[:, 1]], 1))


def hue(color):
    return np.array([colorsys.rgb_to_hsv(*c) for c in color]).T


def blend(a, b, t):
    return a + (b - a) * np.clip(t, 0, 1)[:, None]


def copy(o):
    new = o.copy()
    new.data = o.data.copy()
    bpy.context.collection.objects.link(new)
    return new


def keep(o, mask):
    """mask에 든 점만 남긴다."""
    mesh = bmesh.new()
    mesh.from_mesh(o.data)
    mesh.verts.ensure_lookup_table()
    bmesh.ops.delete(mesh, geom=[mesh.verts[int(i)] for i in np.nonzero(~mask)[0]], context="VERTS")
    mesh.to_mesh(o.data)
    mesh.free()
    return o


# ---- 뼈를 따라가는 정도. 표는 {뼈: (끝, 굵기)}다.

def pulls(p, table, halves, top):
    """점마다 {뼈: 비율}. halves인 다리는 반대쪽 점을 끌지 않고, top(0~1)만큼은 머리를 따른다."""
    names = list(table)
    pull = []
    for name in names:
        end, radius = table[name]
        a, b = np.array(BONES[name][1]), np.array(end)
        t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
        w = (radius / np.maximum(0.01, np.linalg.norm(p - a - t[:, None] * (b - a), axis=1))) ** 5
        if name[:-1] in halves:
            w = w * np.clip(0.5 + (p[:, 0] if name[-1] == "R" else -p[:, 0]) / 0.06, 0, 1)
        pull.append(w)
    pull = np.array(pull).T
    pull[pull < np.sort(pull, 1)[:, -min(3, len(names))][:, None]] = 0
    pull /= np.maximum(pull.sum(1, keepdims=True), 1e-12)
    for row, u in zip(pull, top):
        found = {n: float(w * (1 - u)) for n, w in zip(names, row) if w * (1 - u) > 0.01}
        if u > 0.01:
            found["Head"] = found.get("Head", 0) + float(u)
        total = sum(found.values())
        yield {n: w / total for n, w in found.items()}


def weigh(o, bones):
    """bones는 뼈 이름, 표, 또는 점을 받아 점마다 {뼈: 비율}을 내는 함수다."""
    p = points(o)
    if isinstance(bones, str):
        rows = [{bones: 1.0}] * len(p)
    elif callable(bones):
        rows = bones(p)
    else:
        rows = pulls(p, bones, (), np.zeros(len(p)))
    for i, row in enumerate(rows):
        for name, w in row.items():
            group = o.vertex_groups.get(name) or o.vertex_groups.new(name=name)
            group.add([i], w, "REPLACE")


# ---- 부품을 하나로 합치고 텍스처 한 장에 색을 담기. 부품은 (모형, 색을 정하는 함수, 뼈)다.

def shades(at, faces):
    """점마다 둘레에 가려진 정도. 가까운 면이 많을수록 어둡다."""
    tree = BVHTree.FromPolygons([tuple(p) for p in at], faces)
    normal = np.zeros((len(at), 3))
    for f in faces:
        a, b, c = at[f[0]], at[f[1]], at[f[2]]
        for i in f:
            normal[i] += np.cross(b - a, c - a)
    normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-12)
    ways = [Vector((math.sqrt(1 - z * z) * math.cos(i * 2.4), math.sqrt(1 - z * z) * math.sin(i * 2.4), z)) for i in range(24) for z in [1 - (i + 0.5) / 12]]
    out = np.zeros(len(at))
    for i, (p, n) in enumerate(zip(at, normal)):
        n = Vector(n)
        start = Vector(p) + n * 0.003
        for w in ways:
            w = w if w.dot(n) > 0 else -w
            hit = tree.ray_cast(start, w, 0.10)[3]
            if hit is not None:
                out[i] += (1 - hit / 0.10) * w.dot(n)
    return out / 12


def bake(parts, name, fine=None):
    """fine은 {부품 번호: 배율}이고 첫 번호가 얼굴이다. 그 부품에는 텍스처의 칸을 더 주고, 모든 부품에 서로 가린 그늘을 칠한다."""
    print("부품", sorted(((triangles(p[0]), k, p[0].name) for k, p in enumerate(parts)), reverse=True)[:14])
    for k, (o, _, bones) in enumerate(parts):
        o.vertex_groups.clear()
        weigh(o, bones)
        for layer in list(o.data.uv_layers):
            o.data.uv_layers.remove(layer)
        for title in ("custom_normal", "sharp_face", "sharp_edge"):
            if title in o.data.attributes:
                o.data.attributes.remove(o.data.attributes[title])
        o.data.attributes.new("part", "INT", "FACE").data.foreach_set("value", [k] * len(o.data.polygons))
        o.data.materials.clear()
    o = join([p[0] for p in parts], name)
    bpy.ops.object.shade_smooth()
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.003)
    bpy.ops.object.mode_set(mode="OBJECT")
    mesh = o.data
    if fine:
        uv = np.empty(len(mesh.loops) * 2, np.float32)
        mesh.uv_layers.active.data.foreach_get("uv", uv)
        uv = uv.reshape(-1, 2)
        for f, of in zip(mesh.polygons, mesh.attributes["part"].data):
            own = slice(f.loop_start, f.loop_start + f.loop_total)
            if of.value == 0:
                # 얼굴은 원통에 감아 한 장으로 편다. 조각내면 눈가의 작은 삼각형이 칸을 받지 못한다.
                q = np.array([mesh.vertices[i].co for i in f.vertices])
                a = np.arctan2(-q[:, 0], q[:, 1])
                # 뒷목의 이음매를 넘는 면은 한쪽으로 몬다.
                a = np.where((np.ptp(a) > math.pi) & (a < 0), a + math.tau, a)
                uv[own] = np.stack([a * 0.09, q[:, 2]], 1) * fine[0]
            else:
                uv[own] *= fine.get(of.value, 1)
        mesh.uv_layers.active.data.foreach_set("uv", uv.ravel())
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.select_all(action="SELECT")
        bpy.ops.uv.pack_islands(margin=0.002, margin_method="FRACTION", shape_method="CONCAVE")
        bpy.ops.object.mode_set(mode="OBJECT")
    mesh.calc_loop_triangles()
    uv = np.empty(len(mesh.loops) * 2, np.float32)
    mesh.uv_layers.active.data.foreach_get("uv", uv)
    uv = uv.reshape(-1, 2) * SIZE - 0.5
    at = np.array([v.co for v in mesh.vertices])
    part = np.empty(len(mesh.polygons), np.int32)
    mesh.attributes["part"].data.foreach_get("value", part)
    shade, dim = np.zeros((SIZE, SIZE)), shades(at, [tuple(t.vertices) for t in mesh.loop_triangles]) if fine else np.zeros(len(at))
    # 텍스처의 칸마다 표면의 어디인지 구한다.
    place = np.zeros((SIZE, SIZE, 3))
    owner = np.full((SIZE, SIZE), -1)
    order = list(mesh.loop_triangles)
    if fine:
        # 얼굴을 원통에 펴면 턱 밑과 목이 볼과 겹친다. 바깥 면을 나중에 칠해 볼이 이기게 한다.
        order.sort(key=lambda t: np.linalg.norm(at[list(t.vertices)].mean(0)[:2]) if part[t.polygon_index] == 0 else 0)
    for t in order:
        q = uv[list(t.loops)]
        x0, y0 = np.maximum(np.floor(q.min(0)).astype(int), 0)
        x1, y1 = np.minimum(np.ceil(q.max(0)).astype(int), SIZE - 1)
        (ax, ay), (bx, by) = q[1] - q[0], q[2] - q[0]
        d = ax * by - bx * ay
        if abs(d) < 1e-9:
            continue
        y, x = np.mgrid[y0:y1 + 1, x0:x1 + 1]
        v = ((x - q[0, 0]) * by - bx * (y - q[0, 1])) / d
        w = (ax * (y - q[0, 1]) - (x - q[0, 0]) * ay) / d
        inside = (v > -0.02) & (w > -0.02) & (v + w < 1.02)
        place[y[inside], x[inside]] = np.stack([1 - v - w, v, w], -1)[inside] @ at[list(t.vertices)]
        owner[y[inside], x[inside]] = part[t.polygon_index]
        shade[y[inside], x[inside]] = np.stack([1 - v - w, v, w], -1)[inside] @ dim[list(t.vertices)]
    # 한 칸도 받지 못한 작은 삼각형은 가운데의 칸을 준다.
    for t in mesh.loop_triangles if fine else ():
        x, y = np.clip(np.round(uv[list(t.loops)].mean(0)).astype(int), 0, SIZE - 1)
        if owner[y, x] < 0:
            place[y, x], owner[y, x] = at[list(t.vertices)].mean(0), part[t.polygon_index]
    picture = np.zeros((SIZE, SIZE, 3))
    for k, (_, color, _) in enumerate(parts):
        mask = owner == k
        if mask.any():
            picture[mask] = color(place[mask]) * (1 - (0.35 if fine and k == 0 else 0.75) * np.clip(shade[mask], 0, 1))[:, None]
    # 조각의 가장자리 색을 바깥으로 번지게 해 이음매를 없앤다.
    done = owner >= 0
    for _ in range(6):
        total, count = np.zeros_like(picture), np.zeros((SIZE, SIZE))
        for axis, step in ((0, 1), (0, -1), (1, 1), (1, -1)):
            near = np.roll(done, step, axis)
            total += np.roll(picture, step, axis) * near[..., None]
            count += near
        grow = ~done & (count > 0)
        picture[grow] = total[grow] / count[grow][:, None]
        done |= grow
    image = bpy.data.images.new(name, SIZE, SIZE)
    image.pixels.foreach_set(np.concatenate([picture, np.ones((SIZE, SIZE, 1))], 2).astype(np.float32).ravel())
    image.file_format = "JPEG"
    image.pack()
    material = bpy.data.materials.new(name)
    tree = material.node_tree
    shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Roughness"].default_value = 0.8
    texture = tree.nodes.new("ShaderNodeTexImage")
    texture.image = image
    tree.links.new(texture.outputs[0], shader.inputs["Base Color"])
    mesh.materials.append(material)
    mesh.polygons.foreach_set("material_index", [0] * len(mesh.polygons))
    mesh.attributes.remove(mesh.attributes["part"])
    print("MADE", name, triangles(o), "채움", round(float((owner >= 0).mean()), 2))
    return o


# ---- 두 아이가 함께 쓰는 뼈와 팔

BONES = {}


def arm(s, shoulder, wide, sleeve, glove, fat):
    """어깨에서 손까지 새로 만든 팔. 옆으로 뻗은 자세다."""
    def x(d):
        return s * (wide + d)
    k = side(s)
    bones = {"Arm" + k: ((x(0.13), shoulder, 0), 0.07), "Fore" + k: ((x(0.25), shoulder, 0), 0.07), "Hand" + k: ((x(0.36), shoulder, 0), 0.08)}
    path = [(x(-0.05), shoulder - 0.02, 0), (x(0.02), shoulder, 0), (x(0.13), shoulder, 0), (x(0.21), shoulder, 0)]
    cloth = melt(along(path, [(w * fat,) * 3 for w in (0.17, 0.175, 0.155, 0.150)]), 900, 0.012, 4)
    fingers = [((x(0.375), shoulder - 0.004, z), (0.095, 0.066, 0.058)) for z in (-0.052, 0.0, 0.052)]
    hand = melt([((x(0.29), shoulder, 0), (0.17, 0.115, 0.165)), *fingers, ((x(0.29), shoulder - 0.01, -0.085), (0.075, 0.062, 0.085))], 1100, 0.010, 3)
    return [(cloth, painted(sleeve), bones), (hand, painted(glove), "Hand" + k)]


# ---- 5등신 몸. 관절의 비율과 얼굴, 손, 머리카락은 inessato93의 Long-Haired Princess(ari_base.blend)에서 왔고 옷은 새로 짓는다.

SHOULDER, WAIST, KNEE, ANKLE = 0.60, 0.24, -0.10, -0.41
WIDE, UPPER, FOOT, CHIN, HEAD = 0.108, 0.185, 0.066, 0.69, 0.45


def figure():
    bones = {"Hips": (None, (0, WAIST, 0)), "Spine": ("Hips", (0, 0.33, 0)), "Chest": ("Spine", (0, 0.46, 0)), "Head": ("Chest", (0, 0.67, 0.015))}
    for s in (-1, 1):
        k = side(s)
        bones |= {"Arm" + k: ("Chest", (s * WIDE, SHOULDER, 0)), "Fore" + k: ("Arm" + k, (s * (WIDE + UPPER), SHOULDER, 0)),
                  "Hand" + k: ("Fore" + k, (s * (WIDE + 2 * UPPER), SHOULDER, 0)), "Thigh" + k: ("Hips", (s * 0.058, 0.19, 0)),
                  "Shin" + k: ("Thigh" + k, (s * 0.063, KNEE, 0)), "Foot" + k: ("Shin" + k, (s * FOOT, ANKLE, 0.01))}
    return bones


def blended(names, shares):
    """shares[k]는 names[k]에서 names[k + 1]로 넘어간 정도다."""
    left, out = np.ones(len(shares[0])), []
    for t in shares:
        out.append(left * (1 - t))
        left = left * t
    return [{n: float(w) for n, w in zip(names, row) if w > 0.01} for row in np.array([*out, left]).T]


def trunk(p):
    y = p[:, 1]
    return blended(("Hips", "Spine", "Chest"), (smooth((y - 0.25) / 0.12), smooth((y - 0.38) / 0.12)))


def limb(s):
    """팔은 x를, 다리는 y를 따라 뼈가 바뀐다."""
    k = side(s)

    def hold(p):
        d = p[:, 0] * s - WIDE
        return blended(("Chest", "Arm" + k, "Fore" + k, "Hand" + k), (smooth((d + 0.045) / 0.07), smooth((d - UPPER + 0.045) / 0.09), smooth((d - 2 * UPPER + 0.02) / 0.04)))
    return hold


def legs(p):
    """바지. 가랑이에서는 두 다리와 골반을 섞는다."""
    x, y = p[:, 0], p[:, 1]
    down = smooth((0.25 - y) / 0.13)
    knee, ankle = smooth((KNEE + 0.06 - y) / 0.12), smooth((ANKLE + 0.02 - y) / 0.04)
    right = smooth(0.5 + x / (0.008 + 0.045 * smooth((y - 0.08) / 0.06)))
    rows = []
    for d, n, a, r in zip(down, knee, ankle, right):
        row = {"Hips": 1 - d}
        for k, m in (("R", r), ("L", 1 - r)):
            row |= {"Thigh" + k: d * m * (1 - n), "Shin" + k: d * m * n * (1 - a), "Foot" + k: d * m * n * a}
        rows.append({n: float(w) for n, w in row.items() if w > 0.01})
    return rows


def shell(rows, around, spot, caps=True):
    """spot(줄 0~1, 각도)이 주는 점으로 둘러싼 면. 각도는 앞에서 +x쪽으로 돈다."""
    t, a = np.meshgrid(np.linspace(0, 1, rows), np.linspace(0, math.tau, around, endpoint=False), indexing="ij")
    p = spot(t.ravel(), a.ravel())
    quads = [(r * around + c, r * around + (c + 1) % around, (r + 1) * around + (c + 1) % around, (r + 1) * around + c) for r in range(rows - 1) for c in range(around)]
    if caps:
        quads += [tuple(range(around)), tuple(range((rows - 1) * around, rows * around))]
    mesh = bpy.data.meshes.new("shell")
    mesh.from_pydata(np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1).tolist(), [], quads)
    o = bpy.data.objects.new("shell", mesh)
    bpy.context.collection.objects.link(o)
    bpy.ops.object.select_all(action="DESELECT")
    bpy.context.view_layer.objects.active = o
    o.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.normals_make_consistent()
    bpy.ops.object.mode_set(mode="OBJECT")
    return current()


def bend(x, xs, ys):
    """점들을 지나는 매끄러운 곡선. xs는 커지는 차례다."""
    xs, ys = np.array(xs, float), np.array(ys, float)
    m = np.gradient(ys, xs)
    x = np.clip(x, xs[0], xs[-1])
    i = np.clip(np.searchsorted(xs, x, side="right") - 1, 0, len(xs) - 2)
    h = xs[i + 1] - xs[i]
    t = (x - xs[i]) / h
    return (2 * t**3 - 3 * t**2 + 1) * ys[i] + (t**3 - 2 * t**2 + t) * h * m[i] + (3 * t**2 - 2 * t**3) * ys[i + 1] + (t**3 - t**2) * h * m[i + 1]


def crease(a, y, often, slant=1.4, seed=0.0):
    """옷 주름의 높이(0~1). 마루는 둥글고 골은 좁다."""
    u = y * often + slant * np.sin(a + seed) + 0.7 * np.sin(2 * a - seed * 2 + y * often * 0.37)
    v = y * often * 0.61 - slant * np.cos(a * 1.0 + seed * 1.7) + 1.1
    return 0.65 * np.abs(np.sin(u)) ** 0.6 + 0.35 * np.abs(np.sin(v)) ** 0.6 - 0.5


def princess():
    with bpy.data.libraries.load(os.path.join(os.path.dirname(os.path.abspath(__file__)), "ari_base.blend")) as (_, take):
        take.collections = ["AriBase"]
    found = {}
    for o in take.collections[0].objects:
        if o.type != "MESH":
            continue
        bpy.context.collection.objects.link(o)
        o.modifiers.clear()
        o.parent = None
        o.data.calc_loop_triangles()
        image = next(n.image for n in o.data.materials[0].node_tree.nodes if n.type == "TEX_IMAGE" and n.image)
        found[o.name[3:]] = (o, pixels(image))
    return found


def onto_head(p):
    """공주의 머리 좌표를 아이의 머리로 옮긴다. 턱을 짧게, 볼을 통통하게, 눈을 크게 해 어려 보이게 한다."""
    x, y, z = p.T
    x, y = x.copy(), y.copy()
    for s in (-1, 1):
        near = np.exp(-((x - s * 0.1) ** 2 + (y - 1.594) ** 2) / 0.0052) * (z < -0.08)
        x, y = x + (x - s * 0.1) * 0.13 * near, y + (y - 1.594) * 0.17 * near
    x = x * (1 + 0.07 * np.exp(-(((y - 1.47) / 0.07) ** 2)))
    y = np.where(y < 1.55, 1.55 - (1.55 - y) * 0.88, y)
    return np.stack([x * HEAD, CHIN + (y - 1.386) * HEAD, z * HEAD + 0.0], 1)


SKIN = 0xF3C4B2


def visage(o, image, iris, brow):
    """얼굴. 귀걸이와 목걸이와 풍성한 속눈썹을 걷고 눈동자를 물들인다."""
    p = points(o)
    keep(o, p[:, 1] > 1.30)
    p = points(o)
    # 귀걸이는 턱선 안으로 밀어 넣는다.
    drop = (p[:, 1] < 1.535) & (p[:, 2] > 0.03)
    p[drop, 0] = np.clip(p[drop, 0], -0.150, 0.150)
    move(o, p)
    # 뭉친 속눈썹을 고른 살갗으로 편다.
    group = o.vertex_groups.new(name="flat")
    tuft = (np.abs(np.abs(p[:, 0]) - 0.145) < 0.05) & (np.abs(p[:, 1] - 1.635) < 0.04) & (p[:, 2] < -0.05)
    group.add([int(i) for i in np.nonzero(tuft)[0]], 1.0, "REPLACE")
    modify(o, "SMOOTH", factor=0.6, iterations=25, vertex_group="flat")
    before = points(o)

    def dye(at, color):
        x, y, z = at.T
        h, s, v = hue(color)
        skin = srgb(SKIN) * (1 + 0.06 * smooth((y - 1.45) / 0.3) - 0.03)[:, None]
        # 바탕의 살빛을 조금 밝고 맑게 한다.
        tone = blend(color, np.clip(color * srgb(SKIN) / srgb(0xEDB7A6), 0, 1), np.ones(len(at)))
        gold = (h > 0.075) & (h < 0.22) & (s > 0.25) | (y < 1.40) & (z > -0.13) | (y < 1.54) & (z > 0.02)
        tone[gold] = skin[gold]
        side_x = np.abs(x)
        # 눈꺼풀 선은 눈을 감싸는 타원 안에만 남긴다.
        e = ((side_x - 0.104) / 0.070) ** 2 + ((y - 1.596) / 0.050) ** 2
        tone = blend(tone, skin, smooth((e - 1) / 0.16) * smooth((2.6 - e) / 0.5) * (z < -0.03))
        tone = blend(tone, skin, smooth((0.7 - v) / 0.2) * ((np.abs(y - 1.652) < 0.012) & (side_x > 0.115) & (z < 0.0)))
        blue = (h > 0.50) & (h < 0.70) & (s > 0.22) & (np.abs(y - 1.592) < 0.05)
        light = v[blue]
        tone[blue] = blend(srgb(iris[0])[None] * np.ones((blue.sum(), 1)), srgb(iris[1])[None] * np.ones((blue.sum(), 1)), (light - 0.25) / 0.6)
        tone = blend(tone, np.tile(srgb(brow), (len(at), 1)), smooth((0.84 - v) / 0.35) * ((y > 1.655) & (y < 1.73) & (z < -0.04)))
        # 입술은 색을 덜어 낸다.
        lips = (y > 1.40) & (y < 1.465) & (side_x < 0.075) & (z < -0.12) & (s > 0.33) & (v > 0.6)
        tone[lips] = blend(tone[lips], skin[lips] * (0.99, 0.90, 0.88), np.full(lips.sum(), 0.65))
        # 볼의 홍조
        for mid in (-0.115, 0.115):
            tone = blend(tone, np.tile(srgb(0xF09A8C), (len(at), 1)), 0.42 * np.exp(-(((x - mid) / 0.045) ** 2 + ((y - 1.515) / 0.024) ** 2)) * (z < -0.05))
        return tone
    move(o, onto_head(before))
    return o, Picture(o, image, before, dye), "Head"


def hand(o, image, s, size=0.46):
    """공주의 손. 손목이 뼈의 자리에 오게 옮긴다."""
    p = points(o)
    own = keep(copy(o), (p[:, 0] * s > 1.19) & (p[:, 1] > 0.9))
    p = points(own)
    wrist = p[p[:, 0] * s < 1.23].mean(0)
    move(own, (p - wrist) * size + (s * (WIDE + 2 * UPPER - 0.004), SHOULDER, 0))
    return slim(own, 1100)


def cap(p, low, reach):
    """모자 속에 들어갈 머리카락을 두상에 눌러 붙인다. low는 모자 끝의 높이다."""
    middle = np.array([0, 0.845, 0.02])
    q = (p - middle) / reach
    away = np.linalg.norm(q, axis=1)
    k = np.where((p[:, 1] > low(p)) & (away > 1), 1 / np.maximum(away, 1e-6), 1)
    return middle + (p - middle) * k[:, None]


# ---- 두 아이가 함께 쓰는 옷본

MIDDLE, REACH = np.array([0, 0.845, 0.02]), np.array([0.142, 0.178, 0.158])


def brim(z):
    return 0.878 - 0.075 * smooth((z + 0.13) / 0.27)


def dome(t, a):
    x, z = np.sin(a), -np.cos(a)
    edge = np.arcsin(np.clip((brim(z * REACH[2] + 0.02) - MIDDLE[1]) / REACH[1], -1, 1))
    up = edge + (math.pi / 2 - edge) * t
    wide = np.cos(up)
    return MIDDLE + np.stack([wide * x, np.sin(up), wide * z], 1) * REACH


def roll(t, a):
    x, z = np.sin(a), -np.cos(a)
    y = brim(z * REACH[2] + 0.02) + 0.018
    wide = np.sqrt(np.clip(1 - ((y - MIDDLE[1]) / REACH[1]) ** 2, 0, 1))
    fat = np.stack([x * np.cos(t * math.tau) * 0.012, 0.024 * np.sin(t * math.tau), z * np.cos(t * math.tau) * 0.012], 1)
    return np.stack([wide * x * REACH[0], y, wide * z * REACH[2] + 0.02], 1) + fat


def on_hat(x, y, out=0.0):
    q = (np.array([x, y, 0]) - MIDDLE) / REACH
    z = -math.sqrt(max(0.0, 1 - q[0] ** 2 - q[1] ** 2)) * REACH[2] + MIDDLE[2]
    n = (np.array([x, y, z]) - MIDDLE) / REACH**2
    n /= np.linalg.norm(n)
    return np.array([x, y, z]) + n * out, n


def strap(t, a):
    y = 0.935 - 0.035 * (1 - np.cos(a)) / 2
    wide = np.sqrt(1 - ((y - MIDDLE[1]) / REACH[1]) ** 2)
    up, out = 0.014 * np.sin(t * math.tau), 1.012 + 0.030 * np.cos(t * math.tau).clip(0)
    return np.stack([wide * np.sin(a) * REACH[0] * out, y + up, -wide * np.cos(a) * REACH[2] * out + 0.02], 1)


def facing(x, y, out=0.006):
    """모자 앞에 붙는 것의 자리와 바깥, 옆, 위쪽."""
    at, n = on_hat(x, y, out)
    n = n * (0.75, 0.8, 1)
    n /= np.linalg.norm(n)
    across = np.cross((0, 1, 0), n)
    across /= np.linalg.norm(across)
    return at, n, across, np.cross(n, across)


HIGH = (0.17, 0.22, 0.28, 0.36, 0.46, 0.55, 0.60, 0.635, 0.67)


def girth(y):
    """높이 y에서 웃옷의 옆과 앞뒤 반지름."""
    return bend(y, HIGH, (0.142, 0.124, 0.103, 0.097, 0.108, 0.116, 0.108, 0.078, 0.052)), bend(y, HIGH, (0.116, 0.101, 0.083, 0.076, 0.081, 0.082, 0.074, 0.062, 0.050))


def jacket(t, a):
    y = 0.67 - 0.50 * t
    x, z = girth(y)
    fold = 0.012 * crease(a, y, 26) * smooth((0.60 - y) / 0.1) * (0.35 + np.abs(np.sin(a)))
    s, c = np.sin(a), np.cos(a)
    return np.stack([(x + fold) * np.sign(s) * np.abs(s) ** 0.86, y - 0.012 * np.cos(a) * smooth((0.24 - y) / 0.05), -(z + fold) * np.sign(c) * np.abs(c) ** 0.86], 1)


def belt(t, a):
    x, z, w = 0.112, 0.090, t * math.tau
    out = 0.004 + 0.006 * np.cos(w)
    return np.stack([(x + out) * np.sin(a), 0.296 + 0.017 * np.sin(w) - 0.010 * np.cos(a), -(z + out) * np.cos(a)], 1)


def box(parts, at, size, turn_, shade, bone, soft=0.35):
    bpy.ops.mesh.primitive_cube_add(size=1)
    o = bpy.context.object
    modify(o, "BEVEL", width=soft / 2, segments=3)
    turn_ = Matrix.Rotation(math.radians(-turn_), 4, "Z")
    o.data.transform(Matrix.Translation(to_blender(at)) @ turn_ @ Matrix.Diagonal((size[0], size[2], size[1], 1)))
    parts.append((current(), shade, bone))


def pelvis(t, a):
    y = 0.30 - 0.19 * t
    return np.stack([bend(y, (0.11, 0.17, 0.24, 0.30), (0.080, 0.118, 0.113, 0.100)) * np.sin(a), y, -bend(y, (0.11, 0.17, 0.24, 0.30), (0.060, 0.088, 0.086, 0.076)) * np.cos(a)], 1)

LEG_AT, LEG = (-0.40, -0.37, -0.32, -0.22, KNEE, 0.02, 0.12, 0.20), (0.040, 0.062, 0.064, 0.054, 0.049, 0.058, 0.065, 0.060)


def leg(s, loose):
    def spot(t, a):
        y = 0.20 - 0.60 * t
        r = bend(y, LEG_AT, LEG) * loose
        fold = 0.021 * crease(a * s, y, 24, 1.3, 0.6) * (0.42 + 0.7 * smooth((-0.22 - y) / 0.10) + 0.7 * np.exp(-(((y - KNEE) / 0.05) ** 2)) + 0.5 * smooth((y - 0.08) / 0.08))
        x = bend(y, (ANKLE, KNEE, 0.20), (FOOT, 0.065, 0.056))
        # 두 다리가 붙어 녹으면 벌릴 때 막처럼 늘어난다. 가랑이 아래로는 틈을 둔다.
        across = s * np.maximum(s * (s * x + (r + fold) * np.sin(a)), 0.008 * smooth((0.13 - y) / 0.03) - 0.05 * smooth((y - 0.10) / 0.03))
        return np.stack([across, y, 0.004 + 0.012 * smooth((-0.12 - y) / 0.2) - (r * 1.04 + fold) * np.cos(a)], 1)
    return spot

def trousers(loose=1.0):
    """바지. 골반과 두 다리를 한 겹으로 녹인다."""
    cloth = join([shell(10, 40, pelvis), shell(70, 44, leg(1, loose)), shell(70, 44, leg(-1, loose))], "trousers")
    modify(cloth, "REMESH", mode="VOXEL", voxel_size=0.0045)
    modify(cloth, "SMOOTH", factor=0.5, iterations=1)
    return slim(cloth, 5200)


def shoes(o, image, p, long, broad=0.64):
    """받은 모형의 신발을 발의 자리로 옮긴다. long은 길이의 배율이다."""
    for s in (-1, 1):
        mine = p[:, 0] * s > 0
        mid = (p[mine, 0].min() + p[mine, 0].max()) / 2, (p[mine, 2].max())
        p[mine] = np.stack([s * np.maximum(FOOT + s * (p[mine, 0] - mid[0]) * broad, 0.004), -0.5 + (p[mine, 1] + 0.5) * 0.90, 0.062 + (p[mine, 2] - mid[1]) * long], 1)
    move(o, p)
    picture = Picture(o, image)
    return slim(o, 3200), picture, lambda p: [{"Foot" + side(x): 1.0} for x in p[:, 0]]


def sleeve(s, wound=1.0):
    def spot(t, a):
        d = -0.055 + (2 * UPPER + 0.055) * t
        r = bend(d, (-0.055, 0.0, 0.06, UPPER, 0.28, 2 * UPPER), (0.034, 0.050, 0.047, 0.040, 0.037, 0.030))
        fold = 0.012 * crease(a, d, 32, 1.0, 2.0) * (0.3 + np.exp(-(((d - UPPER) / 0.05) ** 2)) + 0.7 * np.exp(-(((d - 0.02) / 0.04) ** 2))) * (d < 0.235)
        wrap = wound * (0.004 + 0.0025 * np.abs(np.sin(d * 190 + a * 0.5))) * smooth((d - 0.245) / 0.006) * smooth((0.350 - d) / 0.006)
        return np.stack([s * (WIDE + d), SHOULDER + (r + fold + wrap) * np.sin(a) - 0.012 * smooth(-d / 0.05), (r + fold + wrap) * np.cos(a)], 1)
    return spot


# ---- 1P: 고양이로 변신하는 아이

def one():
    BONES.update(figure() | {
        "Tail1": ("Hips", (0, 0.20, 0.09)), "Tail2": ("Tail1", (0, 0.24, 0.25)), "Tail3": ("Tail2", (0, 0.40, 0.30)),
        "EarL": ("Head", (-0.095, 0.985, 0.02)), "EarR": ("Head", (0.095, 0.985, 0.02))})
    NAVY, BLACK, LEATHER, STRAP = 0x343848, 0x2A2D3C, 0x9A6238, 0x6E4326
    got = princess()
    parts = [visage(*got["Face"], (0x0F5650, 0x4FC9B4), 0x1E2B33)]

    # 털모자. 앞은 이마 위, 뒤는 뒤통수 아래까지 덮는다.

    knit = lambda at: fill(BLACK, len(at)) * (0.92 + 0.16 * (np.cos(np.arctan2(at[:, 0], -(at[:, 2] - 0.02)) * 40) > 0))[:, None]
    parts.append((shell(14, 48, dome), painted(knit), "Head"))

    parts.append((shell(8, 56, roll, False), painted(knit), "Head"))
    for s in (-1, 1):
        for big, shade in ((1.0, BLACK), (0.70, 0xB4566A)):
            def ear(t, a, s=s, big=big):
                wide = 0.060 * big * (1 - t) ** 0.8 + 0.001
                deep = 0.030 * (1 - t) ** 0.7 + 0.001
                high = 0.930 + (0.185 if big == 1 else 0.165) * t
                return np.stack([s * (0.066 + 0.050 * t) + wide * np.sin(a), high - 0.55 * s * wide * np.sin(a) * (1 - t), 0.01 - (0 if big == 1 else 0.012) - deep * np.cos(a) + 0.03 * t], 1)
            parts.append((shell(9, 16, ear), plain(shade), "Ear" + side(s)))

    # 고글. 렌즈는 고양이 눈이다.
    for s in (-1, 1):
        at, n, across, high = facing(s * 0.062, 0.935)

        def disc(profile):
            def spot(t, a):
                r, h = np.interp(t, np.linspace(0, 1, len(profile)), [q[0] for q in profile]), np.interp(t, np.linspace(0, 1, len(profile)), [q[1] for q in profile])
                return at + (r * np.cos(a))[:, None] * across + (r * np.sin(a))[:, None] * high + h[:, None] * n
            return spot
        rim = [(0.050, -0.022), (0.052, 0.004), (0.052, 0.012), (0.048, 0.017), (0.042, 0.016), (0.039, 0.010), (0.038, 0.004)]
        parts.append((shell(len(rim), 32, disc(rim), False), painted(lambda q: blend(fill(0x8A5A22, len(q)), fill(0xE0AC58, len(q)), (((q - at) @ n) + 0.004) / 0.016)), "Head"))

        def eye(q, at=at, across=across, high=high):
            u, w = (q - at) @ across / 0.039, (q - at) @ high / 0.039
            c = blend(fill(0xC4E84A, len(q)), fill(0x5F9E1E, len(q)), 0.5 - w / 2)
            c = blend(c, fill(0x14161C, len(q)), (1.15 - (u / 0.26) ** 2 - (w / 0.86) ** 2) / 0.3)
            return blend(c, np.ones_like(c), (1.2 - ((u + 0.40) / 0.20) ** 2 - ((w - 0.42) / 0.24) ** 2) / 0.4)
        lens = [(0.039, 0.004), (0.034, 0.008), (0.022, 0.012), (0.010, 0.0135), (0.0005, 0.014)]
        parts.append((shell(len(lens), 32, disc(lens), False), painted(eye), "Head"))
        parts[-1][0].name = "lens"
    parts.append((slim(melt([(on_hat(x, 0.937, 0.004)[0], (0.022, 0.016, 0.014)) for x in np.linspace(-0.018, 0.018, 5)], 200, 0.004, 2), 200), plain(STRAP), "Head"))

    parts.append((shell(7, 48, strap, False), plain(STRAP), "Head"))

    # 머리카락. 어깨 아래로는 줄여서 등 가운데까지 온다.
    o, image = got["Hair"]
    p = points(o)
    q = onto_head(p)
    small = 1 - 0.55 * smooth((0.80 - q[:, 1]) / 0.20)
    root = np.array([0, 0.80, 0.06])
    q = np.where((q[:, 1] < 0.80)[:, None], root + (q - root) * np.stack([small, 1 - 0.42 * smooth((0.80 - q[:, 1]) / 0.20), small], 1), q)
    q = cap(q, lambda p: 0.80 + 0 * p[:, 2], REACH * (1.12, 1.3, 1.10))
    q = cap(q, lambda p: brim(p[:, 2]) + 0.005, REACH * 0.95)
    move(o, q)
    bright = image @ np.array([0.3, 0.59, 0.11])

    def strands(at, color):
        light = color.max(1)
        c = blend(fill(0x14494D, len(at)), fill(0x3FA79F, len(at)), (light - 0.30) / 0.55)
        return blend(c, c * (0.95, 1.12, 1.08), smooth((0.75 - at[:, 1]) / 0.4)).clip(0, 1)
    tress = Picture(o, image, q, strands)
    parts.append((slim(o, 7500), tress, lambda p: blended(("Chest", "Head"), (smooth((p[:, 1] - 0.42) / 0.26),))))

    # 웃옷. 허리를 조인 짧은 검은 외투다.

    def coat(at):
        x, y, z = at.T
        c = fill(NAVY, len(at)) * (0.97 + 0.06 * (np.sin(y * 900) > 0))[:, None]
        front_ = z < 0
        c[front_ & (np.abs(x - 0.004) < 0.003)] *= 0.45
        c[(np.abs(y + 0.012 * np.sign(-z) - 0.186) < 0.0035)] = srgb(LEATHER)
        return c
    parts.append((shell(36, 46, jacket), painted(coat), trunk))
    for k in range(4):
        y = 0.50 - 0.055 * k - (0.03 if k > 2 else 0)
        parts.append((ball((0.018, y, -float(girth(y)[1]) - 0.006), (0.017, 0.017, 0.010), 10), plain(0xD0A050), trunk))

    # 어깨에서 허리로 가로지르는 가죽끈
    def sash(t, a):
        w = t * math.tau
        y = 0.46 - 0.155 * np.sin(a)
        x, z = girth(y)
        out = 0.008 + 0.005 * np.cos(w)
        return np.stack([-(x + out) * np.sin(a), y + 0.014 * np.sin(w), -(z + out) * np.cos(a)], 1)
    parts.append((shell(7, 48, sash, False), plain(LEATHER), trunk))

    # 허리띠와 주머니
    parts.append((shell(9, 48, belt, False), plain(LEATHER), trunk))

    # 앞에서 +x쪽으로 돈 각도
    box(parts, (0.0, 0.287, -0.103), (0.046, 0.040, 0.012), 0, plain(0xD8AC5C), trunk)
    box(parts, (0.0, 0.287, -0.108), (0.024, 0.020, 0.010), 0, plain(STRAP), trunk)
    flap = lambda top, low: painted(lambda at: np.where((at[:, 1] > low)[:, None], srgb(LEATHER), srgb(STRAP)) * np.where(np.abs(at[:, 1] - low) < 0.003, 0.5, 1.0)[:, None])
    for a in (62, -70):
        r = math.radians(a)
        box(parts, (0.128 * math.sin(r), 0.262, -0.112 * math.cos(r)), (0.062, 0.068, 0.034), a, flap(0.3, 0.262), "Hips")

    # 바지. 골반과 두 다리를 한 겹으로 녹인다.
    def denim(at):
        x, y, z = at.T
        c = fill(0x3A4058, len(at)) * (0.95 + 0.08 * (np.sin((x + y) * 700) > 0))[:, None]
        out = np.abs(x) - bend(y, (ANKLE, KNEE, 0.20), (FOOT, 0.065, 0.056))
        c[(np.abs(z - 0.004) < 0.0025) & (out > 0)] *= 0.5
        # 무릎에 덧댄 가죽
        patch = (z < 0) & (np.abs(out) < 0.036) & (np.abs(y - KNEE + 0.005) < 0.050)
        c[patch] = srgb(LEATHER) * 0.95
        stitch = patch & ((np.abs(np.abs(out) - 0.031) < 0.002) | (np.abs(np.abs(y - KNEE + 0.005) - 0.044) < 0.002)) & (np.sin((out + y) * 500) > 0)
        c[stitch] = srgb(0xE9C78E)
        return c
    parts.append((trousers(), painted(denim), legs))
    for s, y in ((1, 0.055), (-1, -0.005)):
        def garter(t, a, s=s, y=y):
            w = t * math.tau
            r = float(bend(y, LEG_AT, LEG)) + 0.009 + 0.004 * np.cos(w)
            return np.stack([s * 0.061 + r * np.sin(a), y + 0.011 * np.sin(w) + 0.010 * s * np.sin(a), 0.004 - r * 1.04 * np.cos(a)], 1)
        parts.append((shell(7, 32, garter, False), plain(LEATHER), "Thigh" + side(s)))
        box(parts, (s * 0.139, y - 0.035, 0.006), (0.056, 0.075, 0.030), s * 90, flap(0, y - 0.022), "Thigh" + side(s))

    # 신발은 받은 모형의 것이다.
    o, image = bring("free-chibi-dragons/files/91730d2d79015d2c07ed1eaa5ef8eb10.glb", 1.72)
    p = points(o)
    keep(o, (p[:, 1] < -0.385) & (np.abs(p[:, 0]) < 0.30) & (np.abs(p[:, 2] + 0.43) < 0.16))
    p = points(o)
    p[:, 2] += 0.43
    parts.append(shoes(o, image, p, 0.74))

    # 소매와 장갑
    def linen(at):
        d = np.abs(at[:, 0]) - WIDE
        c = fill(NAVY, len(at))
        wrap = (d > 0.245) & (d < 0.350)
        c[wrap] = srgb(0xE4DDD2) * (0.80 + 0.20 * np.abs(np.sin(d[wrap] * 190)))[:, None]
        c[(d > 0.232) & (d <= 0.247) | (d >= 0.350) & (d < 0.362)] = srgb(LEATHER)
        return c
    skin, image = got["Body"]
    for s in (-1, 1):
        k = side(s)
        parts.append((shell(46, 20, sleeve(s)), painted(linen), limb(s)))
        parts.append((hand(skin, image, s), plain(BLACK), "Hand" + k))

    # 목을 두른 털과 깃털
    def ruff(t, a):
        w = t * math.tau
        fat = 0.030 * (1 + 0.10 * np.sin(a * 23 + 3 * np.sin(w)) * np.cos(w * 2))
        return np.stack([(0.066 + fat * np.cos(w)) * np.sin(a), 0.655 + 0.95 * fat * np.sin(w) - 0.014 * np.cos(a), -(0.062 + fat * np.cos(w)) * np.cos(a) + 0.008], 1)
    parts.append((shell(12, 72, ruff, False), painted(lambda at: fill(0xD9D2CC, len(at)) * (0.90 + 0.14 * np.sin(np.arctan2(at[:, 0], -at[:, 2]) * 90))[:, None]), "Chest"))
    for ring_, (count, start, long, out) in enumerate(((17, 0.640, 0.125, 0.0), (15, 0.650, 0.085, 0.010))):
        for i in range(count):
            a = math.tau * (i + 0.5 * ring_) / count
            size = long * (0.86 + 0.22 * max(0.0, math.cos(a)))

            def plume(t, w, a=a, size=size, start=start, out=out):
                # 어깨를 타고 넘어 아래로 눕는다.
                broad = 0.021 * np.sin(math.pi * np.clip(t * 0.93 + 0.05, 0, 1)) ** 0.7 + 0.0008
                far = 0.072 + out + (0.060 if abs(math.sin(a)) > 0.6 else 0.030) * np.sin(t * 1.5) + 0.006 * np.cos(w)
                across = broad * np.sin(w)
                return np.stack([far * 1.05 * math.sin(a) + across * math.cos(a), start - size * t * (0.80 if abs(math.sin(a)) > 0.6 else 1.0), -far * 0.98 * math.cos(a) + across * math.sin(a)], 1)
            shade = lambda at, start=start, size=size: blend(fill(0x9C95A2, len(at)), fill(0xF4EFE6, len(at)), (at[:, 1] - start + size) / (size * 0.75))
            parts.append((shell(8, 10, plume), painted(shade), "Chest"))

    # 꼬리는 변신할 고양이에게서 가져온다.
    cat, fur = bring("free-cat/files/cat.glb", 1.0)
    q = points(cat)
    fur = Picture(cat, fur)
    tail = keep(copy(cat), (q[:, 2] > 0.37) & (q[:, 1] > -0.12))
    grow, base, seat = 0.80, np.array([-0.02, -0.05, 0.37]), np.array([0, 0.20, 0.07])
    move(tail, (points(tail) - base) * grow + seat)

    def tail_color(where):
        at = (np.stack([where[:, 0], where[:, 2], -where[:, 1]], 1) - seat) / grow + base
        return fur(np.stack([at[:, 0], -at[:, 2], at[:, 1]], 1))
    parts.append((slim(tail, 1600), tail_color, {"Tail1": ((0, 0.24, 0.25), 0.1), "Tail2": ((0, 0.40, 0.30), 0.1), "Tail3": ((0, 0.62, 0.22), 0.1)}))
    for o in [cat, skin]:
        bpy.data.objects.remove(o)
    return bake(parts, "One", fine={0: 2.4, **{i: 3.5 for i, p in enumerate(parts) if p[0].name.startswith("lens")}})


# ---- 2P: 새로 변신하는 아이

def two():
    BONES.update(figure() | {
        "Tail1": ("Hips", (0, 0.19, 0.09)), "Tail2": ("Tail1", (0.02, 0.12, 0.28)), "Tail3": ("Tail2", (0.07, 0.16, 0.44))})
    SLATE, VIOLET, IVORY, BLUE, INK, GREEN = 0x5D7280, 0x5A4390, 0xE6D8B8, 0x4F7FB6, 0x2F3550, 0x62763F
    got = princess()
    parts = [visage(*got["Face"], (0x173F78, 0x5CA6E8), 0x20343A)]

    # 비행모. 귀덮개가 볼 옆까지 내려온다.
    def leather(at):
        c = blend(fill(0x44555F, len(at)), fill(0x7088A0, len(at)), (at[:, 1] - 0.74) / 0.26) * (0.94 + 0.10 * np.sin(at[:, 0] * 70 + 2 * np.sin(at[:, 1] * 60)) * np.sin(at[:, 2] * 55))[:, None]
        c[np.abs(at[:, 0]) < 0.002] *= 0.6
        return c
    parts.append((shell(14, 48, dome), painted(leather), "Head"))
    parts.append((shell(8, 56, roll, False), plain(0x46565F), "Head"))
    for s in (-1, 1):
        def lappet(t, a, s=s):
            wide = 0.046 * np.sqrt(np.clip(1 - (2 * t - 1) ** 4, 0, 1)) * (1 - 0.25 * t) + 0.001
            y = 0.880 - 0.175 * t
            return np.stack([s * (0.146 + 0.012 * np.sin(t * 2.6) + 0.009 * np.cos(a)), y, 0.022 + wide * np.sin(a)], 1)
        parts.append((shell(14, 20, lappet), painted(lambda at: blend(fill(0x46565F, len(at)), leather(at), (at[:, 1] - 0.70) / 0.04)), "Head"))
        parts.append((ball((s * 0.165, 0.735, 0.022), (0.014, 0.018, 0.018), 10), plain(0xD8AC5C), "Head"))

        # 상아빛 뿔
        def horn(t, a, s=s):
            r = 0.027 * (1 - t) ** 0.8 * (1 + 0.05 * np.sin(t * 34)) + 0.0008
            x, y, z = 0.078 + 0.075 * np.sin(t * 1.5), 0.965 + 0.165 * t, 0.0 + 0.050 * t**2
            return np.stack([s * (x + r * np.cos(a)), y + 0.4 * r * -np.cos(a), z + r * np.sin(a)], 1)
        parts.append((shell(14, 14, horn), painted(lambda at: blend(fill(0x9B8767, len(at)), fill(IVORY, len(at)), (at[:, 1] - 0.975) / 0.07)), "Head"))

        # 지느러미 귀
        def fin(t, a, s=s):
            wide = 0.040 * (1 - t) ** 0.7 + 0.001
            return np.stack([s * (0.135 + 0.095 * t), 0.865 + 0.055 * t + wide * np.sin(a), 0.035 + 0.035 * t + 0.008 * (1 - t) * np.cos(a)], 1)
        parts.append((shell(8, 14, fin), painted(lambda at: blend(fill(0xE9C3A0, len(at)), fill(0x3A5F9A, len(at)), (at[:, 1] - 0.873 - 0.4 * (np.abs(at[:, 0]) - 0.135)) / 0.012)), "Head"))

    # 등줄기의 가시. 정수리에서 뒤로 세 줄이다.
    for row, (turn_, big) in enumerate(((0, 1.0), (-34, 0.72), (34, 0.72))):
        for k in range(5 if row == 0 else 4):
            up_, a = math.radians(78 - 24 * k - (10 if row else 0)), math.radians(turn_ * (1 if k else 1.25))
            n = np.array([math.cos(up_) * math.sin(a), math.sin(up_), math.cos(up_) * math.cos(a)])
            at = MIDDLE + n * REACH
            size = big * (0.060 - 0.006 * k)
            tip = at + (n * 0.75 + np.array([0, 0.10 - 0.05 * k, 0.55])) * size
            thorn = rod(at - n * 0.012, tip, 0.021 * big, 10, 0.0012)
            parts.append((thorn, painted(lambda q, at=at, tip=tip, size=size: blend(fill(0x33305E, len(q)), fill(0x8A5FB8, len(q)), np.linalg.norm(q - at, axis=1) / size)), "Head"))

    # 네모난 빨간 고글
    for s in (-1, 1):
        at, n, across, high = facing(s * 0.060, 0.938)

        def pane(profile, s=s, at=at, across=across, high=high, n=n):
            def spot(t, a):
                r, h = (np.interp(t, np.linspace(0, 1, len(profile)), [q[m] for q in profile]) for m in (0, 1))
                c, d = np.cos(a), np.sin(a)
                box_ = 1 / (np.abs(c) ** 5 + np.abs(d) ** 5) ** 0.2
                return at + (r * box_ * c * 1.10)[:, None] * across + (r * box_ * d * 0.80 + 0.10 * s * r * box_ * c)[:, None] * high + h[:, None] * n
            return spot
        rim = [(0.046, -0.022), (0.048, 0.004), (0.048, 0.012), (0.044, 0.016), (0.039, 0.015), (0.036, 0.010), (0.035, 0.004)]
        parts.append((shell(len(rim), 40, pane(rim), False), painted(lambda q, at=at, n=n: blend(fill(0x6E2030, len(q)), fill(0xE0455C, len(q)), (((q - at) @ n) + 0.004) / 0.016)), "Head"))

        def glass(q, at=at, across=across, high=high):
            u, w = (q - at) @ across / 0.038, (q - at) @ high / 0.028
            c = blend(fill(0x3A0E18, len(q)), fill(0xA8263A, len(q)), 0.5 - w / 2)
            return blend(c, np.ones_like(c), 0.85 * (smooth((0.10 - np.abs(u + 0.45 - 0.35 * w)) / 0.05) + smooth((0.05 - np.abs(u + 0.12 - 0.35 * w)) / 0.04)) * (np.abs(w) < 0.75))
        lens = [(0.036, 0.004), (0.030, 0.007), (0.018, 0.009), (0.0005, 0.010)]
        parts.append((shell(len(lens), 40, pane(lens), False), painted(glass), "Head"))
        parts[-1][0].name = "lens"
    parts.append((shell(7, 48, strap, False), plain(0x2A2C34), "Head"))
    parts.append((slim(melt([(on_hat(x, 0.940, 0.004)[0], (0.022, 0.018, 0.014)) for x in np.linspace(-0.018, 0.018, 5)], 200, 0.004, 2), 200), plain(0x2A2C34), "Head"))

    # 단발. 뿌리는 짙고 끝은 민트빛이다. 앞머리는 눈썹에서 멈춘다.
    def bob(at):
        c = blend(fill(0x54D3AE, len(at)), fill(0x17474A, len(at)), (at[:, 1] - 0.72) / 0.13)
        a = np.arctan2(at[:, 0], -at[:, 2] + 0.02)
        return c * (0.90 + 0.13 * np.sin(a * 46 + 3 * np.sin(at[:, 1] * 30)))[:, None]
    locks = [(a, 0.695 + 0.012 * (i % 3), 0.040, 0.0) for i, a in enumerate(np.linspace(1.02, math.tau - 1.02, 19))]
    locks += [(a, 0.722 + 0.014 * (i % 2), 0.034, -0.010) for i, a in enumerate(np.linspace(1.0, math.tau - 1.0, 16))]
    locks += [(a, 0.812 + 0.010 * (i % 2) + 0.012 * abs(a), 0.030, 0.0) for i, a in enumerate(np.linspace(-0.80, 0.80, 8))]
    for a0, low, broad, inner in locks:
        bang = low > 0.79

        def lock(t, w, a0=a0, low=low, broad=broad, inner=inner, bang=bang):
            root = 0.890 if bang else float(brim(-0.15 * math.cos(a0))) + 0.012
            y = root + (low - root) * t
            wide = broad * (0.75 + 0.45 * np.sin(math.pi * np.clip(t, 0, 1) ** 1.4)) * np.sqrt(np.clip(1.02 - t**3, 0, 1)) + 0.0006
            # 뿌리는 모자 속에 있다가 끝단 밑에서 부푼다.
            swell = -0.014 * (1 - smooth(t / 0.3)) + (0.006 * np.sin(math.pi * t) if bang else 0.012 * np.sin(math.pi * t**0.8) - 0.026 * smooth((t - 0.75) / 0.25))
            rx, rz = 0.134 + inner + swell, 0.146 + inner + swell
            a = a0 + wide / 0.14 * np.sin(w) * 0.5 + 0.10 * t * math.sin(a0 * 7)
            thick = 0.010 * np.cos(w) * (1 - 0.6 * t)
            return np.stack([(rx + thick) * np.sin(a), y, -(rz + thick) * np.cos(a) + 0.018], 1)
        parts.append((shell(10, 10, lock), painted(bob), "Head"))

    # 웃옷. 앞이 벌어진 파란 외투 안에 풀빛 셔츠를 받쳐 입는다.
    def coat(at):
        x, y, z = at.T
        c = fill(BLUE, len(at)) * (0.95 + 0.07 * (np.sin(y * 900) > 0))[:, None]
        gap = 0.014 + 0.045 * smooth((y - 0.36) / 0.24) + 0.050 * smooth((0.27 - y) / 0.10)
        inside = (z < 0) & (np.abs(x) < gap)
        c[inside] = srgb(0xA9B07A) * (0.94 + 0.10 * (np.sin(x[inside] * 900) > 0))[:, None]
        c[(z < 0) & (np.abs(np.abs(x) - gap - 0.004) < 0.0045)] = srgb(INK)
        c[np.abs(y + 0.012 * np.sign(-z) - 0.186) < 0.006] = srgb(INK)
        c[(z > 0) & (np.abs(np.abs(x) + np.abs(y - 0.50) - 0.055) < 0.005)] = srgb(INK)
        c[(z > 0) & (np.abs(x) + np.abs(y - 0.50) < 0.050)] = srgb(0xA9B07A)
        return c
    parts.append((shell(36, 46, jacket), painted(coat), trunk))
    parts.append((shell(9, 48, belt, False), plain(0x4A3B34), trunk))
    box(parts, (0.0, 0.287, -0.103), (0.050, 0.042, 0.012), 0, plain(0x8E8F9A), trunk)
    box(parts, (0.0, 0.287, -0.108), (0.026, 0.020, 0.010), 0, plain(0x2A2C34), trunk)
    for s in (-1, 1):
        for y in (0.455,):
            box(parts, (s * 0.070, y, -0.074), (0.046, 0.044, 0.014), s * 32, painted(lambda at, y=y: np.where((at[:, 1] > y + 0.006)[:, None], srgb(0x3E68A0), srgb(BLUE)) * np.where(np.abs(at[:, 1] - y - 0.006) < 0.0025, 0.5, 1.0)[:, None]), trunk)
    r = math.radians(66)
    box(parts, (0.130 * math.sin(r), 0.258, -0.114 * math.cos(r)), (0.066, 0.074, 0.036), 66, plain(0x8C5A46), "Hips")

    # 풀빛 바지
    def canvas(at):
        x, y, z = at.T
        c = fill(GREEN, len(at)) * (0.94 + 0.09 * (np.sin((x + y) * 700) > 0))[:, None]
        out = np.abs(x) - bend(y, (ANKLE, KNEE, 0.20), (FOOT, 0.065, 0.056))
        c[(np.abs(z - 0.004) < 0.0025) & (out > 0)] *= 0.55
        c[(np.abs(y - KNEE - 0.055 + 0.02 * np.cos(out * 60)) < 0.0022) & (z < 0)] *= 0.6
        return c
    parts.append((trousers(1.10), painted(canvas), legs))
    for s in (-1, 1):
        box(parts, (s * 0.142, 0.015, 0.006), (0.070, 0.085, 0.026), s * 90, painted(lambda at: np.where((at[:, 1] > 0.028)[:, None], srgb(0x54682F), srgb(GREEN)) * np.where(np.abs(at[:, 1] - 0.028) < 0.003, 0.5, 1.0)[:, None]), "Thigh" + side(s))

    # 신발과 꼬리는 받은 모형의 것이다. 원본은 몸이 23도 돌아가 있어 바로 세운다.
    o, image = bring("free-chibi-dragons/files/6a2926b2113183ff3235cb1fbc77aed5.glb", 1.80)
    p = points(o)
    p[:, 0] -= 0.18
    p[:, 2] += 0.27
    a = math.radians(23)
    p = np.stack([p[:, 0] * math.cos(a) + p[:, 2] * math.sin(a), p[:, 1], -p[:, 0] * math.sin(a) + p[:, 2] * math.cos(a)], 1)
    tail = copy(o)
    move(tail, p)
    keep(tail, (p[:, 1] < 0.16) & (p[:, 1] > -0.33) & (p[:, 2] > 0.40))
    q = points(tail)
    root = q[q[:, 2] < 0.43].mean(0)
    move(tail, (q - root) * 0.62 + (0, 0.165, 0.10))
    print("꼬리", points(tail).min(0), points(tail).max(0))
    scales = Picture(tail, image)
    parts.append((slim(tail, 2200), scales, {"Tail1": ((0.02, 0.12, 0.28), 0.1), "Tail2": ((0.07, 0.16, 0.44), 0.1), "Tail3": ((0.12, 0.24, 0.56), 0.1)}))
    shoe = (p[:, 1] < -0.375) & (p[:, 2] < 0.25)
    move(o, p)
    keep(o, shoe)
    parts.append(shoes(o, image, p[shoe], 0.62, 0.56))

    # 소매와 손가락이 나온 장갑
    def linen(at):
        d = np.abs(at[:, 0]) - WIDE
        c = fill(BLUE, len(at)) * (1 - 0.10 * (np.sin(d * 260) > 0.5))[:, None]
        c[(d > 0.075) & (d < 0.090)] = srgb(0x2F4A78)
        c[d > 0.262] = srgb(INK)
        c[(d > 0.255) & (d < 0.267)] = srgb(0xC9A25A)
        return c
    skin, image = got["Body"]
    for s in (-1, 1):
        parts.append((shell(46, 20, sleeve(s, 0.0)), painted(linen), limb(s)))
        parts.append((hand(skin, image, s), painted(lambda at: np.where((np.abs(at[:, 0]) > WIDE + 2 * UPPER + 0.062)[:, None], srgb(SKIN), srgb(INK))), "Hand" + side(s)))

    # 주황 목도리. 두 겹으로 감고 한쪽 끝을 앞으로 늘어뜨린다.
    def wool(at):
        a = np.arctan2(at[:, 0], -at[:, 2])
        return blend(fill(0xB9500F, len(at)), fill(0xF08A28, len(at)), 0.62 + 0.30 * np.sin(at[:, 1] * 150 + 1.6 * np.sin(a * 2)))
    for high_, wide, fat, tip in ((0.640, 0.088, 0.034, 0.022), (0.668, 0.074, 0.030, -0.016)):
        def scarf(t, a, high_=high_, wide=wide, fat=fat, tip=tip):
            w = t * math.tau
            f = fat * (1 + 0.16 * np.sin(2 * w + a * 2 + 1.5 * np.sin(a)))
            return np.stack([(wide + f * np.cos(w)) * np.sin(a) * 1.04, high_ + f * np.sin(w) - tip * np.sin(a + 0.6) - 0.012 * np.cos(a), -(wide * 0.94 + f * np.cos(w)) * np.cos(a) + 0.006], 1)
        parts.append((shell(14, 44, scarf, False), painted(wool), "Chest"))

    def drape(t, a):
        wide = 0.030 + 0.012 * t
        return np.stack([-0.042 - 0.012 * t + wide * np.sin(a), 0.635 - 0.185 * t + 0.006 * np.cos(a * 3) * (t > 0.95), -0.108 + 0.010 * t + 0.004 * np.sin(np.sin(a) * 6) - 0.007 * np.cos(a)], 1)
    parts.append((shell(14, 20, drape), painted(wool), "Chest"))

    # 등의 작은 날개
    ribs = ((0.0, 0.0), (0.105, 0.075), (0.150, 0.010), (0.112, -0.028), (0.090, -0.075), (0.052, -0.048), (0.018, -0.085))
    for s in (-1, 1):
        base = np.array([s * 0.040, 0.500, 0.066])

        def lay(u, v, s=s, base=base):
            return base + np.array([s * u, v, 0.030 + 0.35 * u])
        for u, v in (ribs[1], ribs[2], ribs[4], ribs[6]):
            parts.append((rod(lay(0, 0) if (u, v) == ribs[1] else lay(*ribs[1]) if u > 0.05 else lay(0, 0), lay(u, v), 0.0065, 8, 0.002), plain(0x4B3C8C), "Chest"))
        mesh = bpy.data.meshes.new("wing")
        rim_ = [lay(*q) for q in ribs]
        both = [p_ + np.array([0, 0, d]) for d in (-0.002, 0.002) for p_ in rim_]
        n_ = len(rim_)
        faces = [tuple(range(n_)), tuple(range(2 * n_ - 1, n_ - 1, -1))] + [(i, (i + 1) % n_, n_ + (i + 1) % n_, n_ + i) for i in range(n_)]
        mesh.from_pydata([tuple(to_blender(q)) for q in both], [], faces)
        wing = bpy.data.objects.new("wing", mesh)
        bpy.context.collection.objects.link(wing)
        modify(wing, "TRIANGULATE")
        parts.append((wing, painted(lambda at: blend(fill(0xD9B7B4, len(at)), fill(0x6A6FB4, len(at)), (at[:, 1] - 0.47) / 0.10)), "Chest"))
    for thing in (skin, got["Hair"][0]):
        bpy.data.objects.remove(thing)
    return bake(parts, "Two", fine={0: 2.4, **{i: 3.0 for i, p in enumerate(parts) if p[0].name.startswith("lens")}})


# ---- 1P가 변신한 고양이

def cat():
    o, image = bring("free-cat/files/cat.glb", 1.0)
    grow = 1.22

    def at(x, y, ahead):
        return (x * grow, -0.5 + (y + 0.5) * grow, -ahead * grow)
    p = points(o)
    move(o, np.stack(at(p[:, 0] + 0.02, p[:, 1], -p[:, 2]), 1))
    BONES.update({
        "Hips": (None, at(0, -0.06, -0.28)), "Spine": ("Hips", at(0, -0.06, -0.10)), "Chest": ("Spine", at(0, -0.06, 0.10)), "Head": ("Chest", at(0, 0.06, 0.26)),
        "Tail1": ("Hips", at(0, -0.04, -0.36)), "Tail2": ("Tail1", at(-0.02, 0.04, -0.60)), "Tail3": ("Tail2", at(-0.06, 0.26, -0.62))})
    skin = {"Hips": (at(0, -0.06, -0.12), 0.13), "Spine": (at(0, -0.06, 0.08), 0.12), "Chest": (at(0, 0.0, 0.22), 0.13),
            "Tail1": (at(-0.02, 0.04, -0.60), 0.05), "Tail2": (at(-0.06, 0.26, -0.62), 0.05), "Tail3": (at(-0.14, 0.50, -0.50), 0.06)}
    for s in (-1, 1):
        k = side(s)
        BONES.update({"Arm" + k: ("Chest", at(s * 0.075, -0.12, 0.15)), "Fore" + k: ("Arm" + k, at(s * 0.085, -0.29, 0.13)), "Hand" + k: ("Fore" + k, at(s * 0.085, -0.45, 0.15)),
                      "Thigh" + k: ("Hips", at(s * 0.075, -0.10, -0.26)), "Shin" + k: ("Thigh" + k, at(s * 0.085, -0.30, -0.36)), "Foot" + k: ("Shin" + k, at(s * 0.085, -0.45, -0.38))})
        skin |= {"Arm" + k: (at(s * 0.085, -0.29, 0.13), 0.06), "Fore" + k: (at(s * 0.085, -0.45, 0.14), 0.05), "Hand" + k: (at(s * 0.085, -0.48, 0.24), 0.05),
                 "Thigh" + k: (at(s * 0.085, -0.30, -0.36), 0.075), "Shin" + k: (at(s * 0.085, -0.45, -0.38), 0.05), "Foot" + k: (at(s * 0.085, -0.48, -0.30), 0.05)}

    def follow(p):
        # 목걸이 위의 앞쪽은 모두 머리다.
        face = smooth((p[:, 1] - at(0, 0.03, 0)[1]) / 0.06) * (p[:, 2] < at(0, 0, 0.19)[2])
        return pulls(p, skin, ("Arm", "Fore", "Hand", "Thigh", "Shin", "Foot"), face)
    fur = Picture(o, image)
    low = slim(copy(o), 20000)
    bpy.data.objects.remove(o)
    return bake([(low, fur, follow)], "Cat")


# ---- 2P가 변신한 새

def bird():
    folder = os.path.join(assets, "yellow-canary/files")
    bpy.ops.import_scene.fbx(filepath=os.path.join(folder, "Unity_YellowBird_Full.fbx"))
    old = next(o for o in bpy.context.scene.objects if o.type == "ARMATURE")
    joints = {b.name: old.matrix_world @ b.head_local for b in old.data.bones}
    rules = [("c_tail_00", "Tail1"), ("c_tail_01", "Tail1"), ("c_tail_02", "Tail2"), ("c_tail_03", "Tail3"), ("root", "Hips"), ("spine_01", "Spine"), ("spine_02", "Spine"),
             ("spine", "Chest"), ("shoulder", "Chest"), ("neck", "Head"), ("head", "Head"), ("forearm", "Fore?"), ("arm", "Arm?"), ("hand", "Hand?"), ("thigh", "Thigh?"),
             ("leg", "Shin?"), ("foot", "Foot?"), ("toe", "Foot?")]
    ours = {}
    for b in old.data.bones:
        name = b.name.lower()
        found = next((to for key, to in rules if key in name), None)
        # 손가락처럼 규칙에 없는 뼈는 부모를 따른다.
        ours[b.name] = found.replace("?", "L" if name.endswith(".l") else "R") if found else ours.get(b.parent.name if b.parent else "", "Head")
    meshes = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    rows = []
    for o in meshes:
        names = {g.index: ours.get(g.name, "Head") for g in o.vertex_groups}
        for v in o.data.vertices:
            row = {}
            for g in v.groups:
                row[names[g.group]] = row.get(names[g.group], 0) + g.weight
            total = sum(row.values())
            rows.append({n: w / total for n, w in row.items()} if total else {"Head": 1.0})
        if o.data.shape_keys:
            o.shape_key_clear()
        o.modifiers.clear()
        world = o.matrix_world.copy()
        o.parent = None
        o.matrix_world = Matrix()
        o.data.transform(world)
    # 합치면 점의 순서가 meshes의 순서를 따른다.
    o = join(meshes, "bird")

    def shape(p):
        """받은 새는 반대쪽을 본다. 앞을 돌리고, 머리는 키우고 목과 다리는 줄인다."""
        p = np.stack([-p[:, 0], p[:, 1] - 0.5, -p[:, 2]], 1)
        neck, body, head = 0.36, 0.74, 1.36
        up = smooth((p[:, 1] - neck + 0.12) / 0.20)
        q = p * (1.08 + 0.32 * up)[:, None]
        under = -0.5 + (p[:, 1] + 0.5) * body
        over = -0.5 + (neck + 0.5) * body + (p[:, 1] - neck) * head
        q[:, 1] = under + (over - under) * up
        return q

    def joint(name):
        return tuple(float(c) for c in shape(np.array([to_game(joints[name])]))[0])
    p = shape(points(o))
    BONES.update({
        "Hips": (None, joint("root.x")), "Spine": ("Hips", joint("spine_02.x")), "Chest": ("Spine", joint("spine_04.x")), "Head": ("Chest", joint("head.x")),
        "Tail1": ("Hips", joint("c_tail_00.x")), "Tail2": ("Tail1", joint("c_tail_02.x")), "Tail3": ("Tail2", joint("c_tail_03.x"))})
    for k in "LR":
        s = "." + k.lower()
        BONES.update({"Arm" + k: ("Chest", joint("arm_stretch" + s)), "Fore" + k: ("Arm" + k, joint("forearm_stretch" + s)), "Hand" + k: ("Fore" + k, joint("hand" + s)),
                      "Thigh" + k: ("Hips", joint("thigh_stretch" + s)), "Shin" + k: ("Thigh" + k, joint("leg_stretch" + s)), "Foot" + k: ("Shin" + k, joint("foot" + s))})
    # 팔꿈치 깃을 뒤로 늘려 날개를 넓힌다.
    for i, row in enumerate(rows):
        line = BONES["Fore" + ("L" if p[i, 0] < 0 else "R")][1][2] + 0.03
        if sum(w for n, w in row.items() if n[:-1] in ("Arm", "Fore", "Hand")) > 0.5 and p[i, 2] > line:
            p[i, 2] = line + (p[i, 2] - line) * 2.3
    move(o, p)
    image = pixels(bpy.data.images.load(os.path.join(folder, "T_yellow_v2_BaseColor.png")))

    def dye(at, color):
        # 노란 깃은 2P의 머리 가시와 같은 푸른색으로 바꾼다. 부리와 눈은 그대로 둔다.
        h, s, v = hue(color)
        yellow = np.clip((h - 0.075) / 0.02, 0, 1) * np.clip((0.20 - h) / 0.03, 0, 1) * np.clip((s - 0.12) / 0.10, 0, 1)
        blue = blend(fill(0x4C74D8, len(at)), fill(0xD8EEFF, len(at)), (0.62 - s) / 0.25)
        blue = blend(blue, fill(0x7A56C8, len(at)), smooth((at[:, 2] - 0.22) / 0.20) * (at[:, 1] < 0.3))
        return blend(color, blue * (0.35 + 0.72 * v[:, None]), yellow)
    feathers = Picture(o, image, None, dye)
    _, y, z = BONES["Head"][1]
    y -= 0.05
    scarf = [ring((0, y - 0.05 * i, z - 0.01), 0.145 + 0.012 * i, 0.048, (8 - 14 * i, 0, 0)) for i in range(2)]
    scarf += [melt([((0.07 + 0.05 * j * i, y - 0.05 - 0.03 * i, z + 0.17 + 0.055 * i), (0.10, 0.05, 0.11)) for i in range(5)], 300) for j in (1, -0.4)]
    # 큰 깃. 날개를 펴면(soar) 아래로 늘어지고, 바깥쪽 깃일수록 옆을 향한다.
    def quill(at):
        return blend(fill(0x7A56C8, len(at)), fill(0x3E66CC, len(at)), (at[:, 1] + 0.42) / 0.40)
    plumes = []
    for s in (-1, 1):
        line = [Vector(BONES[n + side(s)][1]) for n in ("Arm", "Fore", "Hand")]
        line.append(line[2] + (line[2] - line[1]) * 0.5)
        for i in range(10):
            t = i / 9 * 2.999
            root = line[int(t)].lerp(line[int(t) + 1], t % 1)
            fan = math.radians(4 + 62 * (i / 9) ** 1.6 - 48)
            long = 0.30 + 0.12 * math.sin(i / 9 * 2.2)
            down = Vector((s * math.sin(fan), -math.cos(fan), 0))
            f = ball(root + down * long * 0.42 + Vector((0, 0, 0.012 * (i % 2))), (0.105, long, 0.028), 12, (0, 0, s * math.degrees(fan)))
            plumes.append((f, painted(quill), ("Arm", "Fore", "Hand")[int(t)] + side(s)))
    # 게임에서는 뒤통수가 주로 보인다. 2P의 머리 가시와 같은 색의 볏을 단다.
    def crest(at):
        return blend(fill(0x4C3F9E, len(at)), fill(0xB07CEB, len(at)), (at[:, 1] - y - 0.2) / 0.55)
    skull = BVHTree.FromPolygons([tuple(q) for q in p], [tuple(f.vertices) for f in o.data.polygons])
    middle = Vector((0, y + 0.33, z + 0.06))
    for i, tilt in enumerate((10, 40, 70, 98)):
        for turned in ((-24, 24) if i % 2 else (0, -44, 44)):
            a, b = math.radians(tilt), math.radians(turned)
            away = Vector((math.sin(b) * 0.9, math.cos(a) * math.cos(b), math.sin(a) * math.cos(b))).normalized()
            hit = skull.ray_cast(middle + away * 3, -away)[0]
            if hit is None:
                continue
            back = (away + Vector((0, 1.1, 0.5))).normalized()
            long = 0.32 - 0.03 * i
            plumes.append((rod(tuple(hit - back * 0.08 - away * 0.03), tuple(hit + back * long), 0.095, 12, 0.006), painted(crest), "Head"))
    return bake([(o, feathers, lambda _: rows), *plumes, *[(q, plain(0xF07A22), "Chest") for q in scarf]], "Bird")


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

# 묶음 번호, 원래 이름, 게임에서 쓰는 이름, 앞에서부터 쓸 장면 수(없으면 끝까지)
CLIPS = [
    (0, "Idle_Loop", "Idle"), (0, "Walk_Loop", "Walk"), (0, "Jog_Fwd_Loop", "Jog"), (0, "Sprint_Loop", "Sprint"),
    (0, "Jump_Loop", "Air"), (0, "Jump_Land", "Land"), (0, "Dance_Loop", "Dance"),
    (1, "NinjaJump_Idle_Loop", "Tuck"), (1, "OverhandThrow", "Throw"),
    (1, "Sword_Regular_A", "Rise"), (1, "Sword_Regular_B", "Back"), (1, "Sword_Regular_C", "Whirl", 27), (0, "Sword_Attack", "Chop", 20), (1, "Melee_Hook", "Hook", 11),
    (0, "Sword_Idle", "Guard"), (1, "Hit_Knockback", "Struck", 9), (1, "Shield_Dash_RM", "Skid", 6), (1, "NinjaJump_Start", "Spring", 8),
]


PACKS = ["quaternius-ual1/files/Animation Library[Standard]/Godot/AnimationLibrary_Godot_Standard.glb", "quaternius-ual2/files/Universal Animation Library 2 [Standard]/Unreal-Godot/UAL2_Standard.glb"]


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
    scale = (0.95 * (BONES["Hips"][1][1] + 0.5) if BONES["Hips"][1][1] > 0 else 0.36) / rest_hip.z
    result = []
    for number, name, ours, *cut in CLIPS:
        if number != pack:
            continue
        source.animation_data.action = clips[name]
        if clips[name].slots:
            source.animation_data.action_slot = clips[name].slots[0]
        start, end = (round(f) for f in clips[name].frame_range)
        end = min([end] + [start + n for n in cut])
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
                    full[part + s] = Quaternion(to_blender((0, 0, 1)), math.radians(k * (7 if BONES["Hips"][1][1] > 0 else 16))) @ full[part + s]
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


def spread(turns):
    return {bone + s: (x, y * k, z * k) for bone, (x, y, z) in turns.items() for s, k in (("R", 1), ("L", -1))}


# 직접 만든 자세. 게임 좌표의 x, y, z축 회전(도)이고, x가 +면 팔다리를 앞으로 든다.
OWN = {
    "Glide": {"Head": (30, 0, 0), **spread({"Arm": (0, 0, 12), "Thigh": (-14, 0, 24), "Shin": (-10, 0, 4), "Foot": (-45, 0, 0)})},
    "Hang": {"Head": (12, 0, 0), "ThighL": (22, 0, -8), "ShinL": (-45, 0, 0), "ThighR": (-12, 0, 8), "ShinR": (-25, 0, 0),
             **spread({"Arm": (0, 0, 66), "Fore": (0, 0, 20)})},
    "Curl": {"Spine": (-22, 0, 0), "Chest": (-22, 0, 0), "Head": (-22, 0, 0), **spread({"Arm": (0, 55, -48), "Fore": (0, 70, 0), "Thigh": (95, 0, 6), "Shin": (-105, 0, 0), "Foot": (20, 0, 0)})},
}
LEAP = {"Hips": (6, 0, 0), "Chest": (6, 0, 0), "Head": (-8, 0, 0), "Tail1": (-40, 0, 0), "Tail2": (-25, 0, 0), "Tail3": (-15, 0, 0),
        **spread({"Arm": (62, 0, 0), "Fore": (12, 0, 0), "Hand": (-30, 0, 0), "Thigh": (-58, 0, 0), "Shin": (-6, 0, 0), "Foot": (-35, 0, 0)})}


def pose(rig, name, frames):
    record(rig, name, [(to_blender((0, lift, 0)), {b: turn(t) for b, t in turns.items() if b in BONES}) for lift, turns in frames])


def gallop(t):
    """고양이의 질주. t는 한 바퀴 안의 위치(0~1)다. 허리를 굽혔다 펴며 앞발과 뒷발로 번갈아 민다."""
    def wave(late):
        return math.sin((t - late) * math.tau)
    turns = {"Hips": (-7 * wave(0), 0, 0), "Spine": (12 * wave(0), 0, 0), "Chest": (6 * wave(0.05), 0, 0), "Head": (-9 * wave(0.05), 0, 0),
             "Tail1": (-38 + 10 * wave(0.2), 0, 0), "Tail2": (-20 + 14 * wave(0.3), 0, 0), "Tail3": (-12 + 16 * wave(0.4), 0, 0)}
    for k, late in (("L", 0.0), ("R", 0.09)):
        front, hind = max(0, wave(late - 0.25)), max(0, wave(late + 0.21))
        turns |= {"Arm" + k: (8 + 48 * wave(late), 0, 0), "Fore" + k: (-58 * front, 0, 0), "Hand" + k: (-30 * front, 0, 0),
                  "Thigh" + k: (4 + 44 * wave(late + 0.46), 0, 0), "Shin" + k: (-46 * hind, 0, 0), "Foot" + k: (30 * hind, 0, 0)}
    return 0.05 + 0.055 * wave(0.12), turns


def soar(t):
    """새의 활공. 앞 절반은 날갯짓 두 번, 나머지는 날개를 펴고 바람을 탄다."""
    flap, bend = (math.sin(t * math.tau * 4), math.cos(t * math.tau * 4) - 1) if t < 0.5 else (0, 0)
    return 0.03 * flap, {"Head": (42, 0, 0), "Tail1": (18 + 6 * flap, 0, 0), "Tail2": (6, 0, 0),
                         **spread({"Arm": (0, 0, 48 + 26 * flap), "Fore": (0, 0, 4 + 8 * bend), "Hand": (0, 0, 6 + 8 * bend), "Thigh": (-30, 0, 4), "Shin": (-30, 0, 0), "Foot": (-40, 0, 0)})}


def preview(path, rig, o):
    """앞, 비스듬히, 옆, 뒤에서 본 모습과 동작마다 네 순간."""
    scene = bpy.context.scene
    names = [a.name for a in bpy.data.actions]
    still = "Idle" if "Idle" in names else names[0]
    shots = [(still, 0, a) for a in (180, 145, 90, 0)] + [(n, bpy.data.actions[n].frame_range[1] * k / 4, 75) for n in names for k in range(4)]
    for i, (name, frame, angle) in enumerate(shots):
        rig.animation_data.action = bpy.data.actions[name]
        rig.animation_data.action_slot = rig.animation_data.action.slots[0]
        scene.frame_set(round(frame))
        graph = bpy.context.evaluated_depsgraph_get()
        c = bpy.data.objects.new("preview", bpy.data.meshes.new_from_object(o.evaluated_get(graph)))
        c.matrix_world = Matrix.Translation(((i % 8) * 1.75 - 6.1, 0, -(i // 8) * 2.05)) @ Matrix.Rotation(math.radians(angle), 4, "Z")
        bpy.context.collection.objects.link(c)
    o.hide_render = True
    rows = -(-len(shots) // 8)
    scene.world = bpy.data.worlds.new("sky")
    background = next(n for n in scene.world.node_tree.nodes if n.type == "BACKGROUND")
    background.inputs[0].default_value = (0.7, 0.8, 0.9, 1)
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 2.0
    sun.rotation_euler = (math.radians(45), math.radians(20), 0)
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    camera.data.type = "ORTHO"
    camera.data.ortho_scale = 14
    camera.location = (0, -20, 0.35 - (rows - 1) * 1.025)
    camera.rotation_euler = (math.pi / 2, 0, 0)
    for thing in (sun, camera):
        bpy.context.collection.objects.link(thing)
    scene.camera = camera
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x = 1900
    scene.render.resolution_y = round(1900 * rows * 2.05 / 14)
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)


made = {"cat": cat, "bird": bird}[who]()
for thing in list(bpy.data.objects):
    if thing != made:
        bpy.data.objects.remove(thing)
for action in list(bpy.data.actions):
    bpy.data.actions.remove(action)
rig = skeleton()
made.parent = rig
made.modifiers.new("Skeleton", "ARMATURE").object = rig
if who in ("one", "two"):
    for pack, path in enumerate(PACKS):
        retarget(rig, os.path.join(assets, path), pack)
    for name, turns in OWN.items():
        pose(rig, name, [(0, turns)] * 2)
elif who == "cat":
    pose(rig, "Sprint", [gallop(k / 16) for k in range(17)])
    pose(rig, "Air", [(0, LEAP)] * 2)
else:
    pose(rig, "Glide", [soar(k / 60) for k in range(61)])
print("CLIPS", [(a.name, a.frame_range[1]) for a in bpy.data.actions])
bpy.ops.export_scene.gltf(
    filepath=out, export_format="GLB", export_yup=True, export_materials="EXPORT", export_image_format="JPEG", export_jpeg_quality=93,
    export_animations=True, export_animation_mode="ACTIONS", export_force_sampling=True, export_optimize_animation_size=True)
if view:
    preview(view[0], rig, made)
