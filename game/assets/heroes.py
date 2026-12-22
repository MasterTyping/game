"""두 주인공과 변신한 모습을 만든다. 1P는 고양이로, 2P는 새로 변신한다.

blender --background --factory-startup --python game/assets/heroes.py -- \\
    one|two|cat|bird 받은_에셋_폴더 나올.glb [미리보기.png]

두 아이와 고양이는 LapaModels의 Free Chibi Dragons, Free cat(CC-BY, AI 생성)이고 새는 Kilutica 3d의 Yellow Canary(Fab 스탠다드)다.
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


def tint(color, to, strength=1.0):
    """명암과 무늬는 남기고 색만 바꾼다."""
    light = color @ np.array([0.3, 0.59, 0.11])
    return np.clip(srgb(to) * (0.35 + 1.5 * light[:, None]) * strength, 0, 1)


def blend(a, b, t):
    return a + (b - a) * np.clip(t, 0, 1)[:, None]


def warp(p, neck, head, body):
    """머리는 키우고 몸은 줄여 머리와 몸을 1대 1에 가깝게 한다."""
    up = smooth((p[:, 1] - neck + 0.05) / 0.10)
    q = p * (1 + (head - 1) * up)[:, None]
    under = -0.5 + (p[:, 1] + 0.5) * body
    over = -0.5 + (neck + 0.5) * body + (p[:, 1] - neck) * head
    q[:, 1] = under + (over - under) * up
    return q


def solid(o, voxel, count, soften=2):
    """다듬느라 접힌 면을 없애고 하나의 매끈한 껍질로 만든다."""
    modify(o, "REMESH", mode="VOXEL", voxel_size=voxel)
    modify(o, "SMOOTH", factor=0.5, iterations=soften)
    return slim(o, count)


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


def squeeze(p, mask, half, front, back):
    """몸통 옆과 앞에 붙은 팔을 몸통 안으로 밀어 넣는다. 새 팔을 달기 위해서다."""
    q = p.copy()
    away = np.sqrt((p[:, 0] / half) ** 2 + (p[:, 2] / np.where(p[:, 2] < 0, front, back)) ** 2)
    k = np.where(mask & (away > 1), 1 / np.maximum(away, 1e-6), 1)
    q[:, 0] *= k
    q[:, 2] *= k
    return q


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

def bake(parts, name):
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
    mesh.calc_loop_triangles()
    uv = np.empty(len(mesh.loops) * 2, np.float32)
    mesh.uv_layers.active.data.foreach_get("uv", uv)
    uv = uv.reshape(-1, 2) * SIZE - 0.5
    at = np.array([v.co for v in mesh.vertices])
    part = np.empty(len(mesh.polygons), np.int32)
    mesh.attributes["part"].data.foreach_get("value", part)
    # 텍스처의 칸마다 표면의 어디인지 구한다.
    place = np.zeros((SIZE, SIZE, 3))
    owner = np.full((SIZE, SIZE), -1)
    for t in mesh.loop_triangles:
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
    picture = np.zeros((SIZE, SIZE, 3))
    for k, (_, color, _) in enumerate(parts):
        mask = owner == k
        if mask.any():
            picture[mask] = color(place[mask])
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


def person(shoulder, wide, hips, foot):
    """사람처럼 서는 캐릭터의 뼈. 이름: (부모, 관절 위치). 팔은 옆으로 뻗은 자세다."""
    bones = {"Hips": (None, (0, hips, 0)), "Spine": ("Hips", (0, hips + 0.09, 0)), "Chest": ("Spine", (0, shoulder - 0.07, 0)),
             "Head": ("Chest", (0, shoulder + 0.08, 0))}
    for s in (-1, 1):
        k = side(s)
        bones |= {"Arm" + k: ("Chest", (s * wide, shoulder, 0)), "Fore" + k: ("Arm" + k, (s * (wide + 0.13), shoulder, 0)),
                  "Hand" + k: ("Fore" + k, (s * (wide + 0.25), shoulder, 0)),
                  "Thigh" + k: ("Hips", (s * foot * 0.8, hips - 0.03, 0)), "Shin" + k: ("Thigh" + k, (s * foot, -0.28, 0)),
                  "Foot" + k: ("Shin" + k, (s * foot, -0.41, 0.01))}
    return bones


def person_pulls(shoulder, hips, foot, neck, more=None):
    """몸은 가까운 뼈를 따르고 머리는 통째로 움직인다."""
    table = {"Hips": ((0, hips + 0.08, 0), 0.20), "Spine": ((0, shoulder - 0.09, 0), 0.19), "Chest": ((0, shoulder + 0.06, 0), 0.19)}
    for s in (-1, 1):
        k = side(s)
        table |= {"Thigh" + k: ((s * foot, -0.28, 0), 0.10), "Shin" + k: ((s * foot, -0.41, 0), 0.09), "Foot" + k: ((s * foot, -0.45, -0.12), 0.09)}
    return lambda p: pulls(p, table | (more or {}), ("Thigh", "Shin", "Foot"), smooth((p[:, 1] - neck + 0.06) / 0.12))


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


# ---- 1P: 고양이로 변신하는 아이

def one():
    o, image = bring("free-chibi-dragons/files/91730d2d79015d2c07ed1eaa5ef8eb10.glb", 1.72)
    p = points(o)
    p[:, 2] += 0.43
    before = p.copy()
    x, y, z = before.T
    # 뿔과 귀 날개를 투구 표면까지 밀어 넣는다.
    center, radius = np.array([-0.01, 0.80, 0.05]), np.array([0.335, 0.262, 0.300])
    away = np.linalg.norm((p - center) / radius, axis=1)
    goggles = (z < -0.095) & (y < 1.02)
    horn = (y > 0.665) & (away > 1) & ~goggles
    p[horn] = center + (p[horn] - center) / away[horn][:, None]
    wing = (np.abs(x) > 0.40) & (y > 0.50) & (y <= 0.665)
    p[wing, 0] = np.sign(x[wing]) * 0.33
    p[wing, 2] = np.minimum(p[wing, 2], 0.2)
    # 등 날개와 꼬리를 등까지 밀어 넣는다.
    back = 0.150 - 0.5 * np.minimum(np.abs(x), 0.24) ** 2
    tail = (y < 0.47) & (z > back)
    p[tail, 2] = back[tail]
    p[tail, 0] = np.clip(p[tail, 0], -0.24, 0.24)
    p = squeeze(p, (y > 0.02) & (y < 0.40), 0.215, 0.185, 0.16)
    hidden = np.linalg.norm(p - before, axis=1) > 0.012
    move(o, warp(p, 0.42, 1.16, 0.88))

    def dye(at, color):
        h, s, v = hue(color)
        x, y, z = at.T
        tone = color.copy()
        body = y < 0.47

        def to(mask, shade, strength=1.0):
            tone[mask] = tint(color[mask], shade, strength)
        # 옷은 검은 고양이의 털빛, 주머니와 끈은 고양이 목줄의 가죽색, 목도리는 가슴 깃털의 색이다.
        to(body & (h > 0.12) & (h < 0.45) & (s > 0.12), 0x343848)
        to(body & (h >= 0.45) & (h < 0.80) & (y < 0.32) & (y > -0.40), 0x9A6238)
        to(body & ((h < 0.07) | (h > 0.93)) & (s > 0.35) & (y > -0.38), 0xA8683A)
        to(body & (y >= 0.30) & (h > 0.55) & (h < 0.85), 0xD9D2CC, 1.05)
        hood = (y > 0.63) & (h > 0.55) & (h < 0.90) & (z > -0.30)
        to(hood, 0x2E3246)
        # 밀어 넣은 뿔의 붉은 자국은 머리카락과 두건의 색으로 덮는다. 얼굴은 앞쪽이라 닿지 않는다.
        scar = (y > 0.45) & (z > -0.08) & ((h < 0.12) | (h > 0.78)) & (s > 0.30)
        to(scar & (y < 0.60), 0x2BA3B5)
        to(scar & (y >= 0.60) & ~((h > 0.02) & (h < 0.12) & (s < 0.62)), 0x2E3246)
        # 고글의 렌즈는 고양이 눈이다.
        for middle in (-0.165, 0.155):
            u, w = (x - middle) / 0.105, (y - 0.872) / 0.082
            lens = (z < -0.20) & (u * u + w * w < 1)
            tone[lens] = blend(fill(0xB7E03A, lens.sum()), fill(0x6FAE22, lens.sum()), 0.5 - w[lens] / 2)
            tone[lens & ((u / 0.24) ** 2 + (w / 0.80) ** 2 < 1)] = srgb(0x14161C)
            tone[lens & (((u + 0.38) / 0.17) ** 2 + ((w - 0.45) / 0.20) ** 2 < 1)] = 1.0
        return tone
    picture = Picture(o, image, before, dye)
    body = solid(copy(o), 0.0075, 21000)
    shoulder, wide, hips, foot = 0.225, 0.175, -0.06, 0.18
    BONES.update(person(shoulder, wide, hips, foot) | {
        "Tail1": ("Hips", (0, -0.03, 0.14)), "Tail2": ("Tail1", (0, 0.02, 0.36)), "Tail3": ("Tail2", (0, 0.24, 0.42)),
        "EarL": ("Head", (-0.20, 1.02, 0.02)), "EarR": ("Head", (0.20, 1.02, 0.02))})

    def cover(height):
        return np.where((height > 0.42)[:, None], srgb(0x2E3246), srgb(0x343848)) * 0.9
    parts = [(body, lambda where: picture(where, hidden, cover), person_pulls(shoulder, hips, foot, 0.34))]

    # 꼬리는 변신할 고양이에게서 가져온다.
    cat, fur = bring("free-cat/files/cat.glb", 1.0)
    q = points(cat)
    fur = Picture(cat, fur)
    tail = keep(copy(cat), (q[:, 2] > 0.37) & (q[:, 1] > -0.12))
    grow, base, seat = 1.05, np.array([-0.02, -0.05, 0.37]), np.array([0, -0.03, 0.10])
    move(tail, (points(tail) - base) * grow + seat)

    def tail_color(where):
        at = (np.stack([where[:, 0], where[:, 2], -where[:, 1]], 1) - seat) / grow + base
        return fur(np.stack([at[:, 0], -at[:, 2], at[:, 1]], 1))
    parts.append((slim(tail, 1800), tail_color,
                  {"Tail1": ((0, 0.02, 0.36), 0.1), "Tail2": ((0, 0.24, 0.42), 0.1), "Tail3": ((0, 0.52, 0.32), 0.1)}))
    for s in (-1, 1):
        for at, size, shade in (((s * 0.215, 1.075, 0.02), (0.25, 0.40, 0.11), 0x2E3246), ((s * 0.220, 1.065, -0.028), (0.165, 0.30, 0.06), 0xB4566A)):
            ear = ball(at, size, 18, (6, 0, -s * 20))
            r = points(ear)
            # 위로 갈수록 뾰족하게
            axis = s * (0.205 + 0.36 * (r[:, 1] - 1.05))
            r[:, 0] = axis + (r[:, 0] - axis) * (1 - 0.75 * np.clip((r[:, 1] - 1.05) / 0.21, 0, 1))
            move(ear, r)
            parts.append((ear, plain(shade), "Ear" + side(s)))

    def sleeve(at):
        c = fill(0x343848, len(at))
        d = np.abs(at[:, 0]) - wide
        wrap = (d > 0.12) & (d < 0.205)
        c[wrap] = srgb(0xE4DDD2) * (1 - 0.18 * (np.sin(d[wrap] * 330) > 0.4))[:, None]
        c[(d > 0.105) & (d <= 0.12)] = srgb(0x9A6238)
        return c

    def paw(at):
        c = fill(0x2B2E3C, len(at))
        d = np.abs(at[:, 0]) - wide
        pad = ((d - 0.285) / 0.045) ** 2 + (at[:, 2] / 0.045) ** 2 < 1
        for z in (-0.052, 0, 0.052):
            pad |= ((d - 0.385) / 0.025) ** 2 + ((at[:, 2] - z) / 0.02) ** 2 < 1
        c[pad & (at[:, 1] < shoulder - 0.02)] = srgb(0xE58CA0)
        return c

    def feather(at):
        return blend(fill(0x8E8794, len(at)), fill(0xF2EDE4, len(at)), (at[:, 1] - 0.10) / 0.10)
    for s in (-1, 1):
        parts += arm(s, shoulder, wide, sleeve, paw, 0.92)
        for z in (-0.052, 0.0, 0.052):
            claw = rod((s * (wide + 0.41), shoulder + 0.012, z), (s * (wide + 0.455), shoulder - 0.004, z), 0.014, 8, 0.002)
            parts.append((claw, plain(0xEFE3D0), "Hand" + side(s)))
    # 목을 두른 깃털. 고양이의 가슴 장식과 같다.
    for k in range(15):
        a = math.radians(-154 + 22 * k)
        long = 0.19 + 0.07 * max(0, math.cos(a))
        f = ball((0.205 * math.sin(a), 0.275 - long / 2, -0.025 - 0.180 * math.cos(a)), (0.115, long, 0.040), 12, (0, -math.degrees(a), 0))
        # 아래로 갈수록 뾰족하게
        q = points(f)
        thin = np.clip((q[:, 1] - 0.275 + long) / (long * 0.7), 0, 1)[:, None] ** 0.8
        axis = np.array([0.205 * math.sin(a), 0, -0.025 - 0.180 * math.cos(a)])
        q[:, [0, 2]] = axis[[0, 2]] + (q[:, [0, 2]] - axis[[0, 2]]) * thin
        move(f, q)
        parts.append((f, painted(feather), "Chest"))
    bpy.data.objects.remove(cat)
    bpy.data.objects.remove(o)
    return bake(parts, "One")


# ---- 2P: 새로 변신하는 아이

def two():
    o, image = bring("free-chibi-dragons/files/6a2926b2113183ff3235cb1fbc77aed5.glb", 1.80)
    p = points(o)
    # 원본은 몸이 23도, 머리가 14도 돌아가 있다. 바로 세운다.
    p[:, 0] -= 0.18
    p[:, 2] += 0.27
    a = np.radians(23 - 9 * smooth((p[:, 1] - 0.33) / 0.2))
    p = np.stack([p[:, 0] * np.cos(a) + p[:, 2] * np.sin(a), p[:, 1], -p[:, 0] * np.sin(a) + p[:, 2] * np.cos(a)], 1)
    before = p.copy()
    x, y, z = before.T
    p = squeeze(p, (y > 0.055) & (y < 0.385) & (z < 0.17), 0.215, 0.165, 0.20)
    hidden = np.linalg.norm(p - before, axis=1) > 0.03
    move(o, warp(p, 0.42, 1.06, 0.88))
    picture = Picture(o, image, before)
    body = solid(copy(o), 0.0075, 25000)
    shoulder, wide, hips, foot = 0.235, 0.18, -0.06, 0.18
    BONES.update(person(shoulder, wide, hips, foot) | {
        "Tail1": ("Hips", (0, 0.0, 0.24)), "Tail2": ("Tail1", (0.06, -0.08, 0.55)), "Tail3": ("Tail2", (0.14, -0.02, 0.80))})
    more = {"Tail1": ((0.06, -0.08, 0.55), 0.10), "Tail2": ((0.14, -0.02, 0.80), 0.10), "Tail3": ((0.24, 0.09, 1.0), 0.10)}
    parts = [(body, lambda where: picture(where, hidden, lambda height: srgb(0x3F5F8C)), person_pulls(shoulder, hips, foot, 0.36, more))]

    def sleeve(at):
        d = np.abs(at[:, 0]) - wide
        c = fill(0x5F8FC4, len(at)) * (1 - 0.14 * (np.sin(d * 260) > 0.5))[:, None]
        c[d > 0.165] = srgb(0x2F3550)
        c[(d > 0.05) & (d < 0.062)] = srgb(0x2F4A78)
        return c

    def glove(at):
        c = fill(0x2F3550, len(at))
        c[np.abs(at[:, 0]) > wide + 0.375] = srgb(0xFFC9A8)
        return c
    for s in (-1, 1):
        parts += arm(s, shoulder, wide, sleeve, glove, 1.0)
    bpy.data.objects.remove(o)
    return bake(parts, "Two")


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

# 묶음 번호, 원래 이름, 게임에서 쓰는 이름
CLIPS = [
    (0, "Idle_Loop", "Idle"), (0, "Walk_Loop", "Walk"), (0, "Jog_Fwd_Loop", "Jog"), (0, "Sprint_Loop", "Sprint"),
    (0, "Jump_Loop", "Air"), (0, "Jump_Land", "Land"), (0, "Dance_Loop", "Dance"),
    (1, "NinjaJump_Idle_Loop", "Tuck"), (1, "OverhandThrow", "Throw"),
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


made = {"one": one, "two": two, "cat": cat, "bird": bird}[who]()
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
    filepath=out, export_format="GLB", export_yup=True, export_materials="EXPORT", export_image_format="JPEG", export_jpeg_quality=88,
    export_animations=True, export_animation_mode="ACTIONS", export_force_sampling=True, export_optimize_animation_size=True)
if view:
    preview(view[0], rig, made)
