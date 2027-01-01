# 새 인물의 초상에 쓸 밑그림을 게임에 든 모형 그대로 찍는다. 게임에 든 초상은 이 가운데 보통 얼굴 위에 다시 그린 것이다(`CREDITS.md`).
#   blender -b --factory-startup -t 4 --python-exit-code 1 --python game/assets/faces.py -- 나올_폴더 [이름…]
# 폭이나 자리를 바꾸면 그림에서 두 눈의 자리를 다시 재어 `game/src/hud.rs`의 `eyes()`에 적는다.
import math
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).parent
ARGS = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
# `portraits`에는 다시 그린 그림이 있으므로 나올 폴더를 꼭 받는다.
OUT = Path(ARGS[0])
# `lamps`는 등이 말할 때의 그림이다. 이것만 다시 그리지 않고 나온 그대로 쓴다.
# 이름: 모형, 두 눈의 가운데, 그림에 담는 폭, 그 가운데가 놓이는 높이(위에서), 비껴 보는 정도
CAST = {
    'one_new': ('fab/one.glb', (.034, .10, .770), .30, .50, .22),
    'two_new': ('fab/two.glb', (.010, .06, .770), .34, .56, .80),
    'neosae': ('neosae.glb', (-.008, .20, 1.517), .80, .52, .22),
    'seogi': ('seogi.glb', (-.026, .07, .868), .33, .50, .25),
    'jangyeo': ('jangyeo.glb', (.002, .07, .804), .33, .52, .25),
    'dangmok': ('dangmok.glb', (.09, .3, 2.03), 1.12, .50, .22),
}
# 표정: 고개 숙임, 기울임, 눈꺼풀(도), 앞빛의 세기와 색, 아래에서 비추는지. 두 눈은 늘 같은 자리에 두고 화면이 두 그림을 섞는다.
WARM = (1, .94, .86)
MOODS = {
    '': (0, 0, 0, 1.0, WARM, False),
    '_happy': (-4, 3, 8, 1.25, (1, .92, .8), False),
    '_sad': (6, -3, 14, .6, (.72, .82, 1), False),
    '_angry': (6, 0, 4, .9, (1, .76, .64), False),
    '_shy': (5, 3, 10, 1.0, (1, .84, .84), False),
    '_sly': (2, -3, 6, 1.0, WARM, False),
    '_mad': (4, 0, 0, .8, (.86, 1, .8), True),
    '_lost': (-3, 3, 0, .8, (1, 1, 1), False),
    '_eased': (-3, 2, 18, 1.1, (1, .92, .8), False),
    '_hurt': (6, -3, 0, .7, (1, .66, .58), False),
}


def materials():
    """`…Skin` 그림은 R, G가 결이고 B가 거칠기다. 블렌더는 B까지 결로 읽어 눈이 까맣게 죽는다."""
    for m in bpy.data.materials:
        if not m.node_tree:
            continue
        nodes, links = m.node_tree.nodes, m.node_tree.links
        shader = next(n for n in nodes if n.type == 'BSDF_PRINCIPLED')
        for n in [n for n in nodes if n.type == 'NORMAL_MAP']:
            image = n.inputs['Color'].links[0].from_node
            split, join = nodes.new('ShaderNodeSeparateColor'), nodes.new('ShaderNodeCombineColor')
            join.inputs[2].default_value = 1.0
            links.new(image.outputs['Color'], split.inputs[0])
            links.new(split.outputs[0], join.inputs[0])
            links.new(split.outputs[1], join.inputs[1])
            links.new(split.outputs[2], shader.inputs['Roughness'])
            links.new(join.outputs[0], n.inputs['Color'])
            # 서기의 얼굴은 좌우를 뒤집어 이은 자리에서 결이 어긋나 턱에 자국이 난다.
            if m.name.startswith('SeogiHead'):
                n.inputs['Strength'].default_value = 0.0


# 2P의 모형에서 살빛이 묻은 머리카락과 콧등의 까만 얼룩: 자리, 반지름, 칠할 색, 이보다 밝으면(-면 어두우면) 칠하는 초록의 세기.
HAIR, SKIN = (.36, .125, .055, 1), (.68, .55, .52, 1)
STAINS = [
    ((-.016, .082, .778), .012, HAIR, .2), ((-.015, .070, .732), .010, HAIR, .2), ((-.025, .072, .756), .012, HAIR, .2),
    ((.092, .050, .740), .022, HAIR, .2),
    ((.029, .068, .736), .008, SKIN, -.5), ((.025, .063, .747), .007, SKIN, -.5),
]


def mend(turned):
    """2P의 얼룩을 덮고, 가르마 밑에 모형이 뚫려 까맣게 보이는 자리를 머리색으로 막는다. 모두 `turned`를 따라 고개와 함께 돈다."""
    bpy.ops.mesh.primitive_plane_add(size=.06, location=(.043, .055, .832), rotation=(math.radians(-90), 0, 0))
    bpy.context.object.parent = turned
    bpy.context.object.data.materials.append(hair := bpy.data.materials.new('Patch'))
    hair.use_nodes = True
    dark = hair.node_tree.nodes['Principled BSDF'].inputs
    dark['Base Color'].default_value = dark['Emission Color'].default_value = (.20, .07, .025, 1)
    dark['Emission Strength'].default_value = .4
    tree = bpy.data.materials['TwoHead'].node_tree
    nodes, links = tree.nodes, tree.links
    shader = next(n for n in nodes if n.type == 'BSDF_PRINCIPLED')
    where, split = nodes.new('ShaderNodeTexCoord'), nodes.new('ShaderNodeSeparateColor')
    where.object = turned
    color = shader.inputs['Base Color'].links[0].from_socket
    links.new(color, split.inputs[0])
    for at, wide, paint, edge in STAINS:
        far, near, light, both, mix = (nodes.new(f'ShaderNode{n}') for n in ('VectorMath', 'MapRange', 'MapRange', 'Math', 'Mix'))
        far.operation, both.operation, mix.data_type = 'DISTANCE', 'MULTIPLY', 'RGBA'
        far.inputs[1].default_value = at
        links.new(where.outputs['Object'], far.inputs[0])
        links.new(far.outputs['Value'], near.inputs[0])
        (near.inputs[1].default_value, near.inputs[2].default_value) = (wide, wide * .7)
        links.new(split.outputs[1], light.inputs[0])
        (light.inputs[1].default_value, light.inputs[2].default_value) = (abs(edge) * .8, edge) if edge > 0 else (-edge, -edge * .8)
        links.new(near.outputs[0], both.inputs[0])
        links.new(light.outputs[0], both.inputs[1])
        links.new(both.outputs[0], mix.inputs[0])
        links.new(color, mix.inputs[6])
        mix.inputs[7].default_value = paint
        color = mix.outputs[2]
    links.new(color, shader.inputs['Base Color'])


def sun(way, power, color):
    o = bpy.data.objects.new('Sun', bpy.data.lights.new('Sun', 'SUN'))
    (o.data.energy, o.data.color, o.data.angle) = (power, color, .3)
    o.rotation_euler = (-Vector(way)).to_track_quat('-Z', 'Y').to_euler()
    bpy.context.scene.collection.objects.link(o)
    return o


def shoot(name):
    glb, middle, wide, row, yaw = CAST[name]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(HERE / glb))
    s = bpy.context.scene
    # 블렌더가 뼈 대신 그리려고 들여오는 공.
    if ball := bpy.data.objects.get('Icosphere'):
        bpy.data.objects.remove(ball)
    materials()
    arm = next(o for o in s.objects if o.type == 'ARMATURE')
    if arm.animation_data:
        arm.animation_data_clear()
    for b in arm.pose.bones:
        b.rotation_mode, b.matrix_basis = 'QUATERNION', Matrix()
    s.render.engine, s.cycles.device, s.cycles.samples = 'CYCLES', 'CPU', 32
    s.view_settings.view_transform = 'Standard'
    s.render.film_transparent = True
    s.render.resolution_x = s.render.resolution_y = 1024
    s.world = bpy.data.worlds.new('World')
    s.world.use_nodes = True
    s.world.node_tree.nodes['Background'].inputs[0].default_value = (.42, .46, .58, 1)
    # 크게 비껴 보는 2P는 보이는 뺨 쪽에서 비춰야 코에 그늘이 지지 않는다.
    flip = -1 if yaw > .5 else 1
    front, side = sun((-.35 * flip, 1, .25), 2.2, WARM), sun((-.9 * flip, .4, .9), 1.8, WARM)
    low = sun((-.2 * flip, 1, -.9), 2.2, WARM)
    sun((.9 * flip, -.6, .6), 3, (.6, .85, 1))
    eye = bpy.data.objects.new('Eye', bpy.data.cameras.new('Eye'))
    s.collection.objects.link(eye)
    (s.camera, eye.data.type, eye.data.ortho_scale) = (eye, 'ORTHO', wide)
    world, back = arm.matrix_world, arm.matrix_world.inverted()
    bpy.context.view_layer.update()
    head = arm.pose.bones['Head']
    lids = [b for b in map(arm.pose.bones.get, ('LidL', 'LidR')) if b]
    turned = bpy.data.objects.new('Turned', None)
    s.collection.objects.link(turned)
    if name == 'two_new':
        mend(turned)
    bpy.context.view_layer.update()
    neck, base = world @ head.head, head.matrix.copy()
    way = Vector((yaw, 1, .02)).normalized()
    # 청록 비늘은 빛을 먹어 작은 그림에서 어둡다.
    gain = 1.6 if name == 'neosae' else 1.25 if name == 'dangmok' else 1
    for mood, (pitch, roll, lid, key, tone, under) in MOODS.items():
        if mood == '_hurt' and not name.endswith('_new'):
            continue
        turn = Matrix.Rotation(math.radians(roll), 4, 'Y') @ Matrix.Rotation(math.radians(-pitch), 4, 'X')
        turn = Matrix.Translation(neck) @ turn @ Matrix.Translation(-neck)
        head.matrix = back @ turn @ world @ base
        turned.matrix_world = turn
        bpy.context.view_layer.update()
        for b in lids:
            b.matrix_basis = Matrix()
            bpy.context.view_layer.update()
            at, was = world @ b.head, b.matrix.copy()
            b.matrix = back @ Matrix.Translation(at) @ Matrix.Rotation(math.radians(-lid), 4, 'X') @ Matrix.Translation(-at) @ world @ was
        # 비껴 보는 얼굴을 밑에서 비추면 콧등만 까맣게 남는다.
        under &= flip > 0
        for o, power in ((front, 0 if under else 2.2), (side, .5 if under else 1.8), (low, 2.2 if under else 0)):
            (o.data.energy, o.data.color) = (power * key * gain, tone)
        eye.location = turn @ Vector(middle) + way * 8 + Vector((0, 0, (row - .5) * wide))
        eye.rotation_euler = (-way).to_track_quat('-Z', 'Y').to_euler()
        s.render.filepath = str(OUT / f'{name}{mood}.png')
        bpy.ops.render.render(write_still=True)


def lamps():
    """어둠 속에 나란히 켜진 두 허리등. 모형 그대로 찍어 결을 붓 자국처럼 뭉개고 불빛을 번지게 한다."""
    import numpy as np
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(HERE / 'scans/lamps.glb'))
    s = bpy.context.scene
    parts = {o.name: o for o in s.objects if o.type == 'MESH'}
    parts.pop('LampArm').hide_render = True

    def flame(at):
        """그을린 유리 너머의 불. 심지에서 멀수록 붉게 어두워진다."""
        m = bpy.data.materials.new('Flame')
        m.use_nodes = True
        nodes, links = m.node_tree.nodes, m.node_tree.links
        where, far, near, ramp, glow = (nodes.new(f'ShaderNode{n}') for n in ('NewGeometry', 'VectorMath', 'VectorMath', 'ValToRGB', 'Emission'))
        far.operation, far.inputs[1].default_value = 'SUBTRACT', at
        near.operation = 'LENGTH'
        # 불꽃은 위로 길다.
        tall = nodes.new('ShaderNodeVectorMath')
        tall.operation, tall.inputs[1].default_value = 'MULTIPLY', (22, 0, 15)
        links.new(where.outputs['Position'], far.inputs[0])
        links.new(far.outputs[0], tall.inputs[0])
        links.new(tall.outputs[0], near.inputs[0])
        links.new(near.outputs['Value'], ramp.inputs[0])
        stops = ramp.color_ramp.elements
        (stops[0].position, stops[0].color), (stops[1].position, stops[1].color) = (.10, (1, .80, .42, 1)), (.95, (.10, .016, .004, 1))
        for spot, color in ((.24, (1, .50, .13, 1)), (.5, (.52, .15, .03, 1))):
            stops.new(spot).color = color
        links.new(ramp.outputs[0], glow.inputs[0])
        links.new(glow.outputs[0], nodes['Material Output'].inputs[0])
        return m

    for kind, x, z, lean in (('LampRound', -.052, -.012, .07), ('LampSquare', .050, .012, -.05)):
        for o in (parts[kind], parts[kind + 'Pane']):
            o.parent, o.matrix_world = None, Matrix.Translation((x, 0, z)) @ Matrix.Rotation(lean, 4, 'Y') @ Matrix.Rotation(.45, 4, 'Z') @ o.matrix_world
        parts[kind + 'Pane'].data.materials.clear()
        parts[kind + 'Pane'].data.materials.append(flame((x - lean * .1, 0, z - .108)))
        for y, power in ((-.07, .22), (.05, .10)):
            light = bpy.data.objects.new('Light', bpy.data.lights.new('Light', 'POINT'))
            (light.data.energy, light.data.color, light.data.shadow_soft_size) = (power, (1, .55, .22), .02)
            light.location = (x * .2, y * 1.6, z - .02)
            s.collection.objects.link(light)
    sun((-.6, -.5, .8), .5, (.5, .6, .9))
    s.render.engine, s.cycles.device, s.cycles.samples = 'CYCLES', 'CPU', 48
    s.view_settings.view_transform = 'Standard'
    s.render.film_transparent = True
    s.render.resolution_x = s.render.resolution_y = 768
    eye = bpy.data.objects.new('Eye', bpy.data.cameras.new('Eye'))
    s.collection.objects.link(eye)
    (s.camera, eye.data.type, eye.data.ortho_scale, eye.data.clip_start) = (eye, 'ORTHO', .235, .01)
    eye.location, eye.rotation_euler = (0, -2, -.072), (math.radians(90), 0, 0)
    s.render.filepath = str(OUT / 'lamps.png')
    bpy.ops.render.render(write_still=True)
    shot = bpy.data.images.load(s.render.filepath)
    size = 768
    shot = np.array(shot.pixels[:], np.float32).reshape(size, size, 4)
    color, solid = shot[..., :3], shot[..., 3:]
    # 네 귀의 조각 가운데 가장 고른 것의 빛깔로 칠한다.
    box = lambda q, n: sum(np.roll(q, (i, j), (0, 1)) for i in range(n) for j in range(n)) / n ** 2
    mean, more = box(color, 7), box(color ** 2, 7)
    spread = (more - mean ** 2).sum(-1)
    sides = [(-6, -6), (-6, 0), (0, -6), (0, 0)]
    best = np.argmin([np.roll(spread, k, (0, 1)) for k in sides], 0)
    paint = np.take_along_axis(np.stack([np.roll(mean, k, (0, 1)) for k in sides]), best[None, ..., None], 0)[0]
    # 몸의 둘레와 꺾인 데에 먹선을 넣는다.
    tone = box(paint, 3).mean(-1)
    edge = np.hypot(*np.gradient(tone)) * 5 + np.hypot(*np.gradient(box(solid, 3)[..., 0])) * 2
    paint *= 1 - .6 * np.clip(edge - .12, 0, 1)[..., None]
    y, x = np.mgrid[0:size, 0:size] / size
    back = np.array((.030, .020, .016)) * (1 + .5 * y[..., None])
    hot = (np.maximum(color - .55, 0) * solid).sum(-1)
    field = np.fft.fft2(np.pad(hot, size // 2))
    fy, fx = (np.fft.fftfreq(size * 2)[:, None], np.fft.fftfreq(size * 2)[None])
    spill = sum(np.fft.ifft2(field * np.exp(-2 * (math.pi * wide) ** 2 * (fx ** 2 + fy ** 2))).real * k for wide, k in ((10, .35), (45, .9), (120, 2.2)))[size // 2:-size // 2, size // 2:-size // 2]
    out = back * (1 - solid) + paint * solid + np.clip(spill, 0, 1)[..., None] * np.array((.95, .42, .12)) * (1 - .45 * solid)
    out = np.clip(out, 0, 1).reshape(384, 2, 384, 2, 3).mean((1, 3))
    image = bpy.data.images.new('Lamps', 384, 384)
    image.pixels = np.dstack([out, np.ones((384, 384))]).ravel()
    image.filepath_raw, image.file_format = str(OUT / 'lamps.png'), 'PNG'
    image.save()


for name in ARGS[1:] or [*CAST, 'lamps']:
    lamps() if name == 'lamps' else shoot(name)
