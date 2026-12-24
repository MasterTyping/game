"""아리 공주에게 표정을 지을 뼈와 눈꺼풀과 입속을 붙이고, 보스들에게서 되찾은 것을 걸친다. 셋은 뼈대가 같다. 바닥은 -1.7이고 앞은 -z다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/ari.py -- game/assets/ari.glb

몸과 얼굴과 머리카락은 ari_base.blend에서 가져온다. 내려받은 모형을 ari_base.py가 줄이고 뼈대를 심은 것이다.
눈과 입은 얼굴에 그려져 있다. 게임이 Lid(눈꺼풀)를 0.085, Lip(아랫입술과 턱)을 0.043 내리면 접혀 있던 눈꺼풀과 입속이 펴지며 그림을 덮는다.
수정 왕관과 손에 드는 것은 게임이 뼈에 붙여 그린다.
"""

import math
import os
import sys

from mathutils.bvhtree import BVHTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *

SKIRT = ["Skirt" + n for n in ("F", "FR", "BR", "B", "BL", "FL")]
EYE, BLINK, GAPE = (0.1, 1.594), 0.085, 0.043


def lip(x):
    """입술이 맞닿은 선의 높이."""
    return 1.435 + 0.02 * np.minimum(np.abs(x) / 0.064, 1.3) ** 2


def sheet(name, bone, reach, across, top, tall, front, colors):
    """윗선에 접혀 있다가 bone이 reach만큼 내려오면 tall만큼 펴지는 막. 게임의 좌표로 적는다."""
    rows = len(colors)
    mesh = bpy.data.meshes.new(name)
    at = [(x, -front(x, top[i], tall[i] * r / (rows - 1)), top[i]) for r in range(rows) for i, x in enumerate(across)]
    n = len(across)
    mesh.from_pydata(at, [], [(r * n + i, r * n + i + 1, r * n + n + i + 1, r * n + n + i) for r in range(rows - 1) for i in range(n - 1)])
    mesh.normals_split_custom_set_from_vertices([(x * 1.5, 1, 0.1) for x, _, _ in at])
    paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
    paint.data.foreach_set("color", np.array([(*colors[r], 1) for r in range(rows) for _ in across], np.float32).ravel())
    thing = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(thing)
    head, moving = thing.vertex_groups.new(name="Head"), thing.vertex_groups.new(name=bone)
    for r in range(rows):
        for i in range(n):
            share = tall[i] * r / (rows - 1) / reach
            head.add([r * n + i], 1 - share, "REPLACE")
            moving.add([r * n + i], share, "REPLACE")
    return thing


def visage(face, rig):
    """얼굴에 표정의 뼈를 심고 눈꺼풀과 입속을 만든다."""
    n = len(face.data.vertices)
    p = np.empty(n * 3)
    face.data.vertices.foreach_get("co", p)
    p = p.reshape(-1, 3)
    skin = BVHTree.FromPolygons(p.tolist(), [tuple(f.vertices) for f in face.data.polygons])

    def depth(x, y):
        """앞에서 본 살갗의 z."""
        return -skin.ray_cast(Vector((x, 2, y)), Vector((0, -1, 0)))[0].y

    # 살갗이 표정을 따르는 비율
    x, z, y = p[:, 0], -p[:, 1], p[:, 2]
    ahead = smooth(-0.12, -0.2, z)
    down = lip(x) - y
    holds = {"Lip": ahead * smooth(0.075, 0.03, np.abs(x)) * smooth(0, 0.008, down) * (1 - 0.65 * smooth(0.02, 0.07, down)) * smooth(0.12, 0.08, down)}
    spots = {"Lip": (0, 1.435)}
    for s, end in ((1, "R"), (-1, "L")):
        holds["Brow" + end] = ahead * smooth(0.11, 0.075, np.abs(x - s * 0.11)) * smooth(0.042, 0.014, np.abs(y - 1.685))
        holds["Smile" + end] = ahead * smooth(0.03, 0.004, np.hypot(x - s * 0.064, y - 1.455))
        spots |= {"Lid" + end: (s * EYE[0], 1.63), "Brow" + end: (s * 0.11, 1.685), "Smile" + end: (s * 0.064, 1.455)}
    left = 1 - sum(holds.values())
    head = face.vertex_groups["Head"]
    was = [next((g.weight for g in v.groups if g.group == head.index), 0) for v in face.data.vertices]
    for name, hold in holds.items():
        group = face.vertex_groups.new(name=name)
        for i in np.nonzero(hold > 0.02)[0]:
            group.add([int(i)], float(hold[i]), "REPLACE")
    for i in np.nonzero(left < 1)[0]:
        head.add([int(i)], float(was[i] * max(left[i], 0)), "REPLACE")
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    for name, (a, b) in spots.items():
        bone = rig.data.edit_bones.new(name)
        bone.head = Vector((a, -depth(a, b), b))
        bone.tail = bone.head + Vector((0, 0.05, 0))
        bone.parent = rig.data.edit_bones["Head"]
    bpy.ops.object.mode_set(mode="OBJECT")

    u = np.linspace(-1, 1, 19)
    round_ = np.sqrt(1 - u**2)
    parts = [face]
    lid = [rgb(c) for c in (0xF0B2A6, 0xF3BAAD, 0xF5C0B3, 0xF6C4B7, 0xF6C4B7, 0xF3BAAD, 0x2A1620, 0x1A0E16)]
    for s, end in ((1, "R"), (-1, "L")):
        parts.append(sheet("Lid" + end, "Lid" + end, BLINK, s * EYE[0] + u * 0.056, EYE[1] + 0.036 * round_, 0.078 * round_, lambda x, top, low: depth(x, top - low) - 0.005, lid))
    mouth = [rgb(c) for c in (0x7A2430, 0xFFF6F0, 0xFFF6F0, 0x5A1420, 0x64161F, 0x8A2A34, 0xD8626A, 0xE0707A)]
    parts.append(sheet("Gape", "Lip", GAPE, u * 0.042, lip(u * 0.042), GAPE * round_, lambda x, top, low: depth(x, top) - 0.003, mouth))
    return parts


def join(name, parts, rig):
    for o in parts:
        if not o.data.color_attributes:
            o.data.color_attributes.new("Color", "FLOAT_COLOR", "POINT").data.foreach_set("color", np.ones(len(o.data.vertices) * 4, np.float32))
        if not o.data.materials:
            plain = bpy.data.materials.get("Plain") or bpy.data.materials.new("Plain")
            o.data.materials.append(plain)
    with bpy.context.temp_override(active_object=parts[0], object=parts[0], selected_objects=parts, selected_editable_objects=parts):
        bpy.ops.object.join()
    thing = parts[0]
    thing.name = thing.data.name = name
    made.append(thing)


def cog(p, at, axis, wide, teeth, thick):
    """axis(0은 x, 2는 z)를 보는 톱니바퀴."""
    q = p - v(*at)
    h, x, y = q[:, axis], q[:, 2 - axis], q[:, 1]
    r, t = np.hypot(x, y), np.arctan2(y, x)
    edge = r - wide * (0.86 + 0.14 * np.clip(np.cos(t * teeth) * 3, -1, 1))
    return np.maximum(np.maximum(edge, wide * 0.42 - r), np.abs(h) - thick) * 0.8


def ari_arms(k):
    """도둑의 브로치, 팔랑의 구슬 띠, 째깍의 톱니, 반짝의 꽃잎. 공주의 옷 위에 덧입는다."""
    p = k.p
    y = p[:, 1]
    gold = k.mix(0x8A5A1E, 0xF0BE55, 0.14, 0.2)
    # 두건을 여미던 브로치
    k.on("Chest")
    k.add(ring(p, (0, 0.985, -0.345), (0, 0, 1), 0.05, 0.02), gold)
    k.add(ball(p, (0, 0.985, -0.35), (0.085, 0.085, 0.06)), 0xE8486A)
    # 팔랑의 구슬 띠. 엉덩이에 비스듬히 두른다.
    k.on("Hips")
    loop = [(0.375 * math.cos(t), 0.4 - 0.06 * math.cos(t), -0.03 - 0.35 * math.sin(t)) for t in np.linspace(0, math.tau, 25)]
    k.add(tube(p, loop, [0.013] * 25), 0x8A5A2C)
    for i, at in enumerate(loop[:-1]):
        k.add(ball(p, at, 0.08 if i % 2 else 0.055), (0xFF7A4A, 0x4FB4FF, 0x5FE0B0, 0xF3C65B)[i // 2 % 4] if i % 2 else 0xFFF3D8, 0.005)
    for s, end in ((1, "R"), (-1, "L")):
        # 째깍의 톱니 어깨 장식
        k.on("Arm" + end)
        for i in range(2):
            at = (s * (0.30 + i * 0.1), 1.2, 0.095)
            plate = ball(p, at, (0.30 - i * 0.04, 0.33 - i * 0.05, 0.33 - i * 0.05))
            hole = ball(p, (at[0], 1.17, 0.095), (0.26 - i * 0.04, 0.27 - i * 0.05, 0.27 - i * 0.05))
            k.add(np.maximum(np.maximum(plate, -hole), 1.2 - y), k.mix(0x7A4A24, 0xD08B4A, 0.14))
        k.add(cog(p, (s * 0.45, 1.34, 0.095), 2, 0.15, 9, 0.028), gold)
        k.add(cog(p, (s * 0.31, 1.25, -0.07), 2, 0.085, 8, 0.02), gold)
        k.add(ball(p, (s * 0.31, 1.25, -0.07), (0.07, 0.07, 0.06)), 0x4FD8CC)
    # 반짝의 수정 꽃잎. 앞은 다리가, 뒤는 머리카락이 차지한다.
    k.skirt("Hips", *SKIRT, top=0.384, low=0.064)
    for t in (1.25, 1.95, -1.25, -1.95):
        c, s = math.sin(t), -math.cos(t)
        out, across, down = p[:, 0] * c + (p[:, 2] + 0.03) * s, p[:, 0] * s - (p[:, 2] + 0.03) * c, (0.38 - y) / 0.42
        wide = 0.13 * np.sqrt(np.clip(down * 1.25, 0, 1)) * np.sqrt(np.clip((1.05 - down) * 1.6, 0, 1))
        leaf = np.maximum(np.maximum(np.abs(out - 0.375 - 0.17 * np.clip(down, 0, 1.2) ** 0.8 + across**2 * 1.2) - 0.02, np.abs(across) - wide), np.maximum(-down, down - 1.05) * 0.4) * 0.7
        glow = np.clip(down, 0, 1)[:, None]
        k.add(leaf, (rgb(0xF27CB8) * (1 - glow) + rgb(0xA8F0EA) * glow).astype(np.float32), 0.01)


out, = sys.argv[sys.argv.index("--") + 1:]
with bpy.data.libraries.load(os.path.join(os.path.dirname(os.path.abspath(__file__)), "ari_base.blend")) as (_, take):
    take.collections = ["AriBase"]
base = {o.name: o for o in take.collections[0].objects}
for o in base.values():
    bpy.context.collection.objects.link(o)
rig = base["Skeleton"]
join("AriHead", visage(base["AriFace"], rig) + [base["AriHair"]], rig)
join("Ari", [base["AriBody"]], rig)
BONES = {b.name: (b.parent and b.parent.name, (b.head_local.x, b.head_local.z, -b.head_local.y)) for b in rig.data.bones}
rigs[id(BONES)] = rig
sculpt("AriArms", ari_arms, (-0.8, -0.2, -0.62), (0.8, 1.6, 0.55), 0.0095, 8000, BONES)
print("모두", sum(len(f.vertices) - 2 for o in made for f in o.data.polygons), "삼각형")
bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, export_animations=False, export_image_format="JPEG", export_image_quality=92, export_vertex_color="ACTIVE", export_active_vertex_color_when_no_material=True)
