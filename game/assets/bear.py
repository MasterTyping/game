"""1P 곰 모형을 만든다.

blender --background --factory-startup --python game/assets/bear.py -- game/assets/bear.glb [미리보기.png]

좌표는 게임과 같다. y가 위, -z가 앞이다. 팔과 다리의 원점은 게임이 돌리는 관절이다.
"""

import math
import sys

import bpy
from mathutils import Matrix, Vector

FUR, CREAM, BROWN = 0xE8793A, 0xFFDFB0, 0xA34D22
DARK, WHITE, PINK = 0x2B2438, 0xFFF8EA, 0xF58A7A
SCARF, SCARF_DARK = 0x2F7FD0, 0x1F5FA8

bpy.ops.wm.read_factory_settings(use_empty=True)


def to_blender(p):
    return Vector((p[0], -p[2], p[1]))


def material(color):
    name = f"{color:06x}"
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    linear = [((color >> s & 0xFF) / 255) ** 2.2 for s in (16, 8, 0)]
    shader = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Base Color"].default_value = (*linear, 1)
    shader.inputs["Roughness"].default_value = 0.8
    return m


def finish(color):
    o = bpy.context.object
    o.data.materials.clear()
    o.data.materials.append(material(color))
    bpy.ops.object.shade_smooth()
    return o


def ball(at, size, color, detail=20, tilt=(0, 0, 0)):
    """tilt는 게임 좌표의 x, y, z축 회전(도)."""
    bpy.ops.mesh.primitive_uv_sphere_add(segments=detail, ring_count=detail // 2, radius=0.5)
    o = bpy.context.object
    turn = Matrix.Identity(3)
    for angle, axis in zip(tilt, ((1, 0, 0), (0, 1, 0), (0, 0, 1))):
        turn = Matrix.Rotation(math.radians(angle), 3, to_blender(axis)) @ turn
    scale = Matrix.Diagonal((size[0], size[2], size[1]))
    o.data.transform(Matrix.Translation(to_blender(at)) @ (turn @ scale).to_4x4())
    return finish(color)


def ring(at, radius, thickness, squash, color):
    bpy.ops.mesh.primitive_torus_add(
        major_radius=radius, minor_radius=thickness, major_segments=32, minor_segments=10)
    o = bpy.context.object
    o.data.transform(Matrix.Translation(to_blender(at)) @ Matrix.Diagonal((1, 0.95, squash, 1)))
    return finish(color)


def join(parts, name):
    bpy.ops.object.select_all(action="DESELECT")
    for p in parts:
        p.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    o = bpy.context.object
    o.name = o.data.name = name
    return o


def melt(parts, color, triangles):
    """겹친 덩어리를 이음매 없이 한 몸으로 녹인다."""
    o = join(parts, "melt")
    for kind, settings in (
        ("REMESH", {"mode": "VOXEL", "voxel_size": 0.018}),
        ("SMOOTH", {"factor": 0.5, "iterations": 14}),
    ):
        mod = o.modifiers.new(kind, kind)
        for key, value in settings.items():
            setattr(mod, key, value)
        bpy.ops.object.modifier_apply(modifier=mod.name)
    mod = o.modifiers.new("DECIMATE", "DECIMATE")
    mod.ratio = min(1, triangles / sum(len(p.vertices) - 2 for p in o.data.polygons))
    bpy.ops.object.modifier_apply(modifier=mod.name)
    return finish(color)


def pair(make):
    return [make(-1), make(1)]


def body():
    fur = [
        ball((0, 0.0, 0.02), (0.92, 0.86, 0.80), FUR, 32),
        ball((0, 0.28, 0.0), (0.66, 0.40, 0.60), FUR, 32),
        ball((0, 0.66, -0.02), (0.94, 0.78, 0.80), FUR, 32),
        *pair(lambda s: ball((s * 0.24, 0.54, -0.10), (0.44, 0.40, 0.50), FUR, 24)),
        *pair(lambda s: ball((s * 0.34, 0.99, 0.02), (0.30, 0.31, 0.17), FUR, 24)),
        ball((0, -0.16, 0.44), (0.26, 0.26, 0.24), FUR, 24),
    ]
    parts = [melt(fur, FUR, 3600)]
    parts += [
        ball((0, -0.04, -0.13), (0.68, 0.66, 0.60), CREAM, 28),
        ball((0, -0.15, 0.53), (0.15, 0.15, 0.12), CREAM, 14),
        # 얼굴
        ball((0, 0.52, -0.37), (0.40, 0.28, 0.27), CREAM, 24),
        ball((0, 0.60, -0.495), (0.17, 0.115, 0.10), DARK, 16),
        ball((0.03, 0.63, -0.53), (0.045, 0.025, 0.02), WHITE, 8),
        ball((0, 0.455, -0.485), (0.10, 0.06, 0.05), PINK, 12),
    ]
    parts += pair(lambda s: ball((s * 0.34, 0.985, -0.055), (0.17, 0.18, 0.07), CREAM, 16))
    parts += pair(lambda s: ball((s * 0.20, 0.72, -0.385), (0.125, 0.17, 0.08), DARK, 16, (0, -s * 22, 0)))
    parts += pair(lambda s: ball((s * 0.19 + 0.02, 0.765, -0.425), (0.045, 0.05, 0.02), WHITE, 8))
    parts += pair(lambda s: ball((s * 0.21, 0.855, -0.335), (0.15, 0.04, 0.05), BROWN, 12, (0, -s * 22, -s * 10)))
    parts += pair(lambda s: ball((s * 0.335, 0.565, -0.315), (0.13, 0.09, 0.05), PINK, 12, (0, -s * 48, 0)))
    # 달릴 때 늘 보이는 등 쪽에 목도리 매듭과 자락을 둔다.
    parts += [
        ring((0, 0.31, 0), 0.355, 0.085, 0.95, SCARF),
        ring((0, 0.25, 0), 0.375, 0.05, 0.9, SCARF_DARK),
        ball((0.13, 0.30, 0.39), (0.20, 0.18, 0.16), SCARF, 16),
        ball((0.08, 0.10, 0.47), (0.17, 0.42, 0.07), SCARF, 16, (-14, 0, -8)),
        ball((0.22, 0.13, 0.45), (0.15, 0.34, 0.07), SCARF_DARK, 16, (-18, 0, 16)),
    ]
    return join(parts, "BearBody")


def arm():
    fur = [ball((0.02 + 0.03 * i, -0.075 * i, 0), (0.22 + 0.02 * i,) * 3, FUR) for i in range(5)]
    parts = [melt(fur, FUR, 700)]
    # 손바닥은 몸 쪽 앞을 본다.
    parts += [ball((0.10, -0.33, -0.13), (0.14, 0.13, 0.06), CREAM, 14)]
    parts += [ball((0.14 + 0.075 * i, -0.425, -0.04), (0.09, 0.08, 0.12), BROWN, 10) for i in (-1, 0, 1)]
    return join(parts, "BearArm")


def leg():
    fur = [
        ball((0, 0.0, 0), (0.32, 0.32, 0.32), FUR),
        ball((0, -0.13, -0.01), (0.30, 0.24, 0.32), FUR),
    ]
    parts = [melt(fur, FUR, 500), ball((0, -0.205, -0.07), (0.33, 0.17, 0.46), BROWN, 20)]
    parts += [ball((0.09 * i, -0.205, -0.275), (0.10, 0.11, 0.10), CREAM, 12) for i in (-1, 0, 1)]
    return join(parts, "BearLeg")


def preview(path, parts):
    """앞, 옆, 뒤 모습을 나란히 그린다."""
    trunk, upper, lower = parts
    for i, angle in enumerate((155, 80, 0)):
        place = Matrix.Translation(((i - 1) * 1.75, 0, 0)) @ Matrix.Rotation(math.radians(angle), 4, "Z")
        # 관절 위치는 models.rs의 bear()와 같다.
        joints = [(trunk, (0, 0, 0), 1)]
        joints += [(upper, (s * 0.36, 0.16, 0), s) for s in (-1, 1)]
        joints += [(lower, (s * 0.23, -0.22, 0), s) for s in (-1, 1)]
        for source, at, side in joints:
            o = bpy.data.objects.new("preview", source.data)
            o.matrix_world = place @ Matrix.Translation(to_blender(at)) @ Matrix.Diagonal((side, 1, 1, 1))
            bpy.context.collection.objects.link(o)
    for p in parts:
        p.hide_render = True
    scene = bpy.context.scene
    scene.world = bpy.data.worlds.new("sky")
    scene.world.use_nodes = True
    background = next(n for n in scene.world.node_tree.nodes if n.type == "BACKGROUND")
    background.inputs[0].default_value = (0.55, 0.72, 0.85, 1)
    background.inputs[1].default_value = 0.7
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 3
    sun.rotation_euler = (math.radians(45), math.radians(20), 0)
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    camera.data.type = "ORTHO"
    camera.data.ortho_scale = 5.2
    camera.location = (0, -8, 2.0)
    camera.rotation_euler = (math.radians(78), 0, 0)
    for o in (sun, camera):
        bpy.context.collection.objects.link(o)
    scene.camera = camera
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x, scene.render.resolution_y = 1500, 600
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)


out, *rest = sys.argv[sys.argv.index("--") + 1:]
parts = [body(), arm(), leg()]
for p in parts:
    p.data.calc_loop_triangles()
    print("PART", p.name, len(p.data.loop_triangles))
bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, export_texcoords=False)
if rest:
    preview(rest[0], parts)
