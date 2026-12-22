"""대화창 얼굴 그림의 밑그림(배경이 투명한 256x256 PNG)을 만든다. pixel_faces.py가 이것을 도트 그림으로 바꾼다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/portraits.py -- 나올_폴더 [이름 ...]

두 주인공과 변신한 모습은 fab/의 GLB를 쓰고, 상점 주인과 바람 도둑은 여기서 빚는다.
좌표는 게임과 같다. y가 위, -z가 앞이다.
"""

import math
import os
import sys

import bpy
import numpy as np
from mathutils import Matrix, Vector

out, *only = sys.argv[sys.argv.index("--") + 1:]
HERE = os.path.dirname(os.path.abspath(__file__))
SIZE = 256


def to_blender(p):
    return Vector((p[0], -p[2], p[1]))


def turn(degrees):
    """게임 좌표의 x, y, z축 회전(도)."""
    m = Matrix.Identity(3)
    for angle, axis in zip(degrees, ((1, 0, 0), (0, 1, 0), (0, 0, 1))):
        m = Matrix.Rotation(math.radians(angle), 3, to_blender(axis)) @ m
    return m


def srgb(color):
    c = np.array([color >> 16 & 255, color >> 8 & 255, color & 255]) / 255
    return (*np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4), 1)


# ---- 모양과 재질

def paint(o, color, rough=0.6, glow=0.0, sheen=0.0, metal=0.0, grain=None, spots=()):
    """grain은 (무늬 크기, 세기)로 털이나 천의 결을, spots는 (색, 중심, 반지름)마다 번지는 얼룩을 낸다."""
    m = bpy.data.materials.new("paint")
    nodes, links = m.node_tree.nodes, m.node_tree.links
    skin = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    for name, value in (("Base Color", srgb(color)), ("Roughness", rough), ("Metallic", metal), ("Sheen Weight", sheen),
                        ("Emission Color", srgb(color)), ("Emission Strength", glow)):
        skin.inputs[name].default_value = value
    if grain:
        noise, bump = nodes.new("ShaderNodeTexNoise"), nodes.new("ShaderNodeBump")
        noise.inputs["Scale"].default_value, bump.inputs["Strength"].default_value = grain
        bump.inputs["Distance"].default_value = 0.02
        where = nodes.new("ShaderNodeTexCoord")
        links.new(where.outputs["Object"], noise.inputs["Vector"])
        links.new(noise.outputs["Fac"], bump.inputs["Height"])
        links.new(bump.outputs["Normal"], skin.inputs["Normal"])
    if spots:
        p = np.array([v.co for v in o.data.vertices])
        tone = np.tile(srgb(color), (len(p), 1))
        for to, center, radius in spots:
            t = np.clip(1.6 - 1.6 * np.linalg.norm(p - np.array(to_blender(center)), axis=1) / radius, 0, 1)[:, None]
            tone = tone * (1 - t) + np.array(srgb(to)) * t
        layer = o.data.color_attributes.new("spot", "FLOAT_COLOR", "POINT")
        layer.data.foreach_set("color", tone.ravel())
        read = nodes.new("ShaderNodeVertexColor")
        read.layer_name = "spot"
        links.new(read.outputs["Color"], skin.inputs["Base Color"])
    o.data.materials.clear()
    o.data.materials.append(m)
    return o


def ball(at, size, tilt=(0, 0, 0)):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=24, radius=0.5)
    o = bpy.context.object
    o.data.transform(Matrix.Translation(to_blender(at)) @ (turn(tilt) @ Matrix.Diagonal((size[0], size[2], size[1]))).to_4x4())
    bpy.ops.object.shade_smooth()
    return o


def melt(balls, voxel=0.02, soften=12):
    """(위치, 크기[, 기울기]) 덩어리들을 이음매 없이 한 몸으로 녹인다."""
    parts = [ball(*b) for b in balls]
    for p in parts:
        p.select_set(True)
    bpy.ops.object.join()
    o = bpy.context.object
    for kind, settings in (("REMESH", {"mode": "VOXEL", "voxel_size": voxel}), ("SMOOTH", {"factor": 0.5, "iterations": soften})):
        mod = o.modifiers.new(kind, kind)
        for key, value in settings.items():
            setattr(mod, key, value)
        bpy.ops.object.modifier_apply(modifier=mod.name)
    bpy.ops.object.shade_smooth()
    return o


def tube(path, thick, loop=False, taper=False):
    """점들을 잇는 매끈한 줄. taper면 양 끝이 가늘어진다."""
    data = bpy.data.curves.new("tube", "CURVE")
    data.dimensions, data.bevel_depth, data.bevel_resolution, data.use_fill_caps = "3D", thick, 6, True
    line = data.splines.new("POLY")
    line.points.add(len(path) - 1)
    line.use_cyclic_u = loop
    for i, (point, p) in enumerate(zip(line.points, path)):
        point.co = (*to_blender(p), 1)
        point.radius = math.sin(math.pi * (i + 0.3) / (len(path) - 0.4)) if taper else 1
    o = bpy.data.objects.new("tube", data)
    bpy.context.collection.objects.link(o)
    line.use_smooth = True
    return o


def arc(center, wide, tall, start, end, steps=32):
    """정면에서 본 타원의 일부. 각도는 오른쪽이 0도, 위가 90도다."""
    turns = [math.radians(start + (end - start) * k / steps) for k in range(steps + 1)]
    return [(center[0] + wide * math.cos(a), center[1] + tall * math.sin(a), center[2]) for a in turns]


# ---- 인물. 서 있는 물건들을 만들어 둔다.

def hero(name, clip, frame, turns):
    """turns는 동작 위에 더하는 회전. 받은 뼈의 축과 상관없도록 게임 좌표로 돌린다."""
    bpy.ops.import_scene.gltf(filepath=os.path.join(HERE, "fab", name + ".glb"))
    # 가져오기가 뼈 표시용으로 만든 공이 함께 찍힌다.
    bpy.data.objects.remove(bpy.data.objects["Icosphere"])
    rig = bpy.data.objects["Skeleton"]
    for track in list(rig.animation_data.nla_tracks):
        rig.animation_data.nla_tracks.remove(track)
    if clip:
        rig.animation_data.action = bpy.data.actions[clip]
        rig.animation_data.action_slot = rig.animation_data.action.slots[0]
        bpy.context.scene.frame_set(frame)
    rig.animation_data.action = None
    if not clip:
        for bone in rig.pose.bones:
            bone.matrix_basis = Matrix.Identity(4)
    for bone, degrees in turns.items():
        bpy.context.view_layer.update()
        b = rig.pose.bones[bone]
        at = Matrix.Translation(b.head)
        b.matrix = at @ turn(degrees).to_4x4() @ at.inverted() @ b.matrix


def keeper(happy):
    """성 정원의 상점 주인. 밀짚모자를 쓴 둥근 두더지."""
    fur = {"rough": 0.9, "sheen": 0.5, "grain": (45, 0.5)}
    paint(melt([((0, -0.62, 0), (1.3, 1.25, 1.05)), ((0, 0.24, 0), (1.0, 0.92, 0.88)), ((-0.24, 0.08, -0.22), (0.46, 0.42, 0.42)),
                ((0.24, 0.08, -0.22), (0.46, 0.42, 0.42)), ((0, 0.12, -0.4), (0.42, 0.34, 0.4)), ((0, 0.14, -0.55), (0.28, 0.24, 0.3)),
                *[((s * 0.5, 0.33, -0.04), (0.2, 0.22, 0.12)) for s in (-1, 1)]], soften=8),
          0x7A5545, spots=[(0xF2D9BC, (0, 0.02, -0.55), 0.42), (0xF2D9BC, (0, -0.62, -0.5), 0.5),
                             *[(0xEE8F86, (s * 0.36, 0.1, -0.36), 0.125) for s in (-1, 1)]], **fur)
    paint(ball((0, 0.2, -0.7), (0.2, 0.15, 0.14)), 0xF0808A, 0.25)
    for s in (-1, 1):
        if happy:
            paint(tube(arc((s * 0.19, 0.31, -0.445), 0.062, 0.06, 15, 165), 0.017), 0x2A1A1A, 0.4)
        else:
            paint(ball((s * 0.19, 0.335, -0.42), (0.115, 0.135, 0.08)), 0x1E1214, 0.12)
            paint(ball((s * 0.19 + 0.022, 0.37, -0.462), (0.034, 0.034, 0.02)), 0xFFFFFF, glow=1)
        paint(tube(arc((s * 0.19, 0.335, -0.5), 0.145, 0.14, 0, 360)[:-1], 0.016, loop=True), 0xE2A93B, 0.25, metal=0.7)
        paint(tube([(s * 0.335, 0.35, -0.5), (s * 0.49, 0.36, -0.08)], 0.012), 0xE2A93B, 0.25, metal=0.7)
    paint(tube(arc((0, 0.335, -0.5), 0.05, 0.035, 0, 180), 0.014), 0xE2A93B, 0.25, metal=0.7)
    if happy:
        paint(ball((0, 0.015, -0.565), (0.2, 0.14, 0.1), (-20, 0, 0)), 0x7A2B33, 0.6)
        paint(ball((0, -0.02, -0.6), (0.12, 0.06, 0.06), (-20, 0, 0)), 0xF0808A, 0.5)
    else:
        paint(tube(arc((0, 0.07, -0.63), 0.09, 0.05, 200, 340), 0.012, taper=True), 0x5A3030, 0.6)
    # 챙이 눈을 가리지 않도록 모자를 뒤로 젖힌다.
    straw = {"rough": 0.8, "grain": (30, 0.6)}
    paint(melt([((0, 0.62, 0.08), (1.42, 0.09, 1.3), (14, 0, 0)), ((0, 0.72, 0.1), (0.78, 0.56, 0.74), (14, 0, 0))], 0.015, 6), 0xD8A548, **straw)
    band = [turn((14, 0, 0)) @ to_blender((0.385 * math.cos(a), 0, 0.365 * math.sin(a))) for a in np.linspace(0, math.tau, 48, endpoint=False)]
    paint(tube([(p.x, p.z + 0.7, -p.y + 0.1) for p in band], 0.035, loop=True), 0xC8493E, 0.8)
    # 목도리는 두 번 감고, 한쪽 끝을 앞으로 늘어뜨린다.
    scarf = {"rough": 0.95, "sheen": 0.4, "grain": (60, 0.6)}
    for y, wide, slant, color in ((-0.27, 0.45, 0.05, 0x348A4C), (-0.16, 0.41, -0.05, 0x43A65E)):
        paint(melt([((wide * math.cos(a), y + slant * math.cos(a), wide * math.sin(a) - 0.03), (0.2, 0.17, 0.2)) for a in np.linspace(0, math.tau, 30, endpoint=False)], soften=6), color, **scarf)
    paint(melt([((0.2, -0.22, -0.5), (0.22, 0.2, 0.2)), *[((0.2 + 0.05 * u * u, -0.26 - 0.36 * u, -0.53 - 0.05 * u), (0.2 + 0.08 * u, 0.12, 0.08), (0, -8, 6 * u)) for u in np.linspace(0, 1, 16)]], 0.012, 4), 0x43A65E, **scarf)
    for k in range(6):
        x = 0.152 + 0.04 * k
        paint(tube([(x, -0.62 + 0.004 * k, -0.585), (x + 0.004, -0.72 + 0.004 * k, -0.6)], 0.014), 0xF2D9BC, 0.95)
    if happy:
        paint(melt([(Vector((-0.48, -0.62, -0.15)).lerp(Vector((-0.56, -0.2, -0.5)), k / 6), (0.27, 0.27, 0.27)) for k in range(7)]
                   + [((-0.57, -0.12, -0.54), (0.32, 0.32, 0.22))]), 0x7A5545, spots=[(0xF3A79C, (-0.57, -0.13, -0.66), 0.15)], **fur)
        for k in range(4):
            x = -0.68 + 0.075 * k
            paint(melt([((x, 0.03, -0.57), (0.075, 0.13, 0.075)), ((x, 0.08, -0.59), (0.045, 0.1, 0.045))], 0.008, 4), 0xF7E8D0, 0.4)


def shadow():
    """성의 바람 도둑. 두건 속에서 두 눈만 빛난다."""
    cloth = {"rough": 0.85, "sheen": 0.6, "grain": (7, 0.4)}
    # 머리에서 어깨로 퍼지는 망토와, 바람에 뒤로 날리는 두건 끝.
    cape = [((0, -0.1 - 0.8 * u, 0.05), (0.86 + 0.75 * u ** 1.4, 0.5, 0.8)) for u in np.linspace(0, 1, 28)]
    tip = [((0.06 * k, 0.58 + 0.07 * k - 0.009 * k * k, 0.1 + 0.055 * k), (0.62 - 0.068 * k,) * 3) for k in range(9)]
    paint(melt([((0, 0.24, 0.05), (0.95, 1.0, 0.92)), *cape, *tip]), 0x4B2F78, **cloth)
    paint(ball((0, 0.17, -0.3), (0.72, 0.76, 0.36)), 0x0D0718, 1.0, spots=[(0x2E7F94, (s * 0.15, 0.2, -0.46), 0.2) for s in (-1, 1)])
    rim = [(0.36 * math.cos(a), 0.17 + 0.4 * math.sin(a) + 0.1 * max(0, math.sin(a)) ** 8, -0.34 - 0.05 * math.sin(a)) for a in np.linspace(0, math.tau, 60, endpoint=False)]
    paint(melt([(p, (0.1, 0.1, 0.2)) for p in rim], 0.015, 8), 0x6A469F, **cloth)
    for s in (-1, 1):
        paint(ball((s * 0.15, 0.2, -0.47), (0.19, 0.115, 0.05), (0, s * -15, s * 16)), 0x9DF7EA, glow=0.9)
    # 바람은 몸을 스쳐 와서 소용돌이로 끝난다.
    for x, y, z, size, thick in ((0.5, -0.36, -0.62, 1.0, 0.026), (0.72, -0.74, -0.62, 0.55, 0.018)):
        come = [(x - 1.5 + 1.5 * u, y - 0.21 * size + 0.09 * math.sin(u * math.tau), z) for u in np.linspace(0, 1, 40, endpoint=False)]
        curl = [(x + 0.21 * size * (1 - 0.75 * u) * math.cos(a), y + 0.21 * size * (1 - 0.75 * u) * math.sin(a), z)
                for u in np.linspace(0, 1, 60) for a in [u * 9 - math.pi / 2]]
        paint(tube(come + curl, thick, taper=True), 0xBFEFF2, glow=0.35)


# ---- 사진

def shoot(name, build, eyes, frame, yaw=28, key=1.0, rim=0xFFFFFF, across=0.0):
    """eyes는 눈높이, frame은 화면에 담는 폭. yaw가 +면 화면 오른쪽을 본다."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    build()
    scene = bpy.context.scene
    stand = bpy.data.objects.new("stand", None)
    scene.collection.objects.link(stand)
    for o in list(scene.objects):
        if o != stand and not o.parent:
            o.parent = stand
    stand.rotation_euler.z = math.radians(180 + yaw)
    # 주된 빛을 낮게 두어 투구와 모자 챙 밑의 얼굴까지 닿게 한다.
    middle = Vector((across, 0, eyes - frame / 6))
    for at, size, power, color in (((-1.8, -3.6, 0.9), 2.5, 190 * key, 0xFFF3E2), ((2.6, -2.6, 0.2), 3, 45 * key, 0xDCE8FF), ((1.9, 2.4, 1.9), 1.2, 260, rim), ((-2.2, 2.2, 1.2), 1.2, 130, rim)):
        lamp = bpy.data.objects.new("lamp", bpy.data.lights.new("lamp", "AREA"))
        lamp.data.size, lamp.data.energy, lamp.data.color = size, power, srgb(color)[:3]
        lamp.location = middle + Vector(at)
        lamp.rotation_euler = (-Vector(at)).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(lamp)
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    camera.location = middle + Vector((0, -6, 0))
    camera.rotation_euler = (math.pi / 2, 0, 0)
    camera.data.lens = camera.data.sensor_width * 6 / frame
    scene.collection.objects.link(camera)
    scene.camera = camera
    scene.world = bpy.data.worlds.new("sky")
    light = next(n for n in scene.world.node_tree.nodes if n.type == "BACKGROUND")
    light.inputs[0].default_value = (0.8, 0.85, 1, 1)
    light.inputs[1].default_value = 0.35 * key
    scene.render.film_transparent = True
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 256
    scene.cycles.use_denoising = True
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x = scene.render.resolution_y = SIZE
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.compression = 100
    scene.render.filepath = os.path.join(os.path.abspath(out), name + ".png")
    bpy.ops.render.render(write_still=True)


CHEER = {"Head": (10, 0, 9), "ArmL": (15, 0, -80), "ArmR": (15, 0, 80), "ForeL": (0, 0, -50), "ForeR": (0, 0, 50)}
SHOTS = {
    "one": (lambda: hero("one", "Idle", 0, {"Head": (12, 0, 0)}), 0.9, 1.0, 14, 1.4),
    "one_happy": (lambda: hero("one", "Idle", 0, CHEER), 0.9, 1.05, 14, 1.4),
    "one_hurt": (lambda: hero("one", "Idle", 0, {"Head": (12, 0, -10)}), 0.9, 1.0, 14, 1.4),
    "two": (lambda: hero("two", "Idle", 0, {"Head": (12, 0, 0)}), 0.92, 1.0, 14, 1.4),
    "two_happy": (lambda: hero("two", "Idle", 0, CHEER), 0.92, 1.05, 14, 1.4),
    "two_hurt": (lambda: hero("two", "Idle", 0, {"Head": (12, 0, -10)}), 0.92, 1.0, 14, 1.4),
    "cat": (lambda: hero("cat", None, 0, {}), 0.45, 0.72, 28, 1.6, 0xFFFFFF, 0.12),
    "bird": (lambda: hero("bird", "Glide", 45, {"Head": (-30, 0, 0)}), 0.76, 1.08, 28, 1.2),
    "keeper": (lambda: keeper(False), 0.42, 1.65, 28, 1, 0xFFD9A0),
    "keeper_happy": (lambda: keeper(True), 0.42, 1.65, 28, 1, 0xFFD9A0),
    "shadow": (shadow, 0.35, 1.65, 28, 0.7, 0xC9B4FF),
}
for name in only or SHOTS:
    shoot(name, *SHOTS[name])
