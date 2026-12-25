"""ari_base.blend의 공주를 고쳐 쓰는 보스들이 함께 쓰는 것. 표정의 뼈, 눈꺼풀과 입속, 색 바꾸기다.

눈과 입은 얼굴에 그려져 있다. 게임이 Lid(눈꺼풀)를 0.085, Lip(아랫입술과 턱)을 0.043 내리면 접혀 있던 눈꺼풀과 입속이 펴지며 그림을 덮는다.
"""

import os
import sys

from mathutils.bvhtree import BVHTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *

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


LIDS = 0xF0B2A6, 0xF3BAAD, 0xF5C0B3, 0xF6C4B7, 0xF6C4B7, 0xF3BAAD, 0x2A1620, 0x1A0E16


def visage(face, rig, lids=LIDS, sweep=(1,)):
    """얼굴에 표정의 뼈를 심고 눈꺼풀과 입속을 만든다. sweep은 눈꺼풀이 살갗에 묻히지 않게 살필, 내려오는 길의 자리(0~1)다."""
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
    lid = [rgb(c) for c in lids]
    for s, end in ((1, "R"), (-1, "L")):
        parts.append(sheet("Lid" + end, "Lid" + end, BLINK, s * EYE[0] + u * 0.056, EYE[1] + 0.036 * round_, 0.078 * round_, lambda x, top, low: min(depth(x, top - low * q) for q in sweep) - 0.005, lid))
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


def princess():
    """바탕 모형을 불러온다. {이름: 물체}이고, Skeleton은 공주의 뼈대다."""
    with bpy.data.libraries.load(os.path.join(os.path.dirname(os.path.abspath(__file__)), "ari_base.blend")) as (_, take):
        take.collections = ["AriBase"]
    base = {o.name: o for o in take.collections[0].objects}
    for o in base.values():
        bpy.context.collection.objects.link(o)
    return base


def points(o):
    """게임 좌표의 정점."""
    p = np.empty(len(o.data.vertices) * 3, np.float32)
    o.data.vertices.foreach_get("co", p)
    p = p.reshape(-1, 3)
    return np.stack([p[:, 0], p[:, 2], -p[:, 1]], 1)


def dye(o, tint):
    """텍스처의 색을 바꾼다. tint(자리, 색)은 칸마다의 게임 좌표와 sRGB 색을 받아 새 색을 돌려준다."""
    mesh = o.data
    image = next(n.image for n in mesh.materials[0].node_tree.nodes if n.type == "TEX_IMAGE" and n.image)
    side = image.size[0]
    sheet = np.empty(side * side * 4, np.float32)
    image.pixels.foreach_get(sheet)
    sheet = sheet.reshape(side, side, 4)
    mesh.calc_loop_triangles()
    uv = np.empty(len(mesh.loops) * 2, np.float32)
    mesh.uv_layers.active.data.foreach_get("uv", uv)
    uv, p = uv.reshape(-1, 2) * side - 0.5, points(o)
    where, near = np.zeros((side, side, 3), np.float32), np.full((side, side), 9.0, np.float32)
    # 삼각형 둘레의 여백까지 자리를 적어, 줄여 볼 때 옛 색이 배어 나오지 않게 한다.
    edge = 5
    for t in mesh.loop_triangles:
        a, b, c = uv[list(t.loops)]
        area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        if abs(area) < 1e-9:
            continue
        low, high = np.maximum(np.floor(np.min([a, b, c], 0)).astype(int) - edge, 0), np.minimum(np.ceil(np.max([a, b, c], 0)).astype(int) + edge + 1, side)
        x, y = np.meshgrid(np.arange(low[0], high[0]), np.arange(low[1], high[1]))
        v2 = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / area
        v3 = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area
        k = np.clip(np.stack([1 - v2 - v3, v2, v3], -1), 0, 1)
        k /= k.sum(-1, keepdims=True)
        far = np.hypot(k @ np.array([a[0], b[0], c[0]]) - x, k @ np.array([a[1], b[1], c[1]]) - y)
        spot = np.s_[low[1]:high[1], low[0]:high[0]]
        closer = (far < near[spot]) & (far < edge)
        near[spot] = np.where(closer, far, near[spot])
        where[spot] = np.where(closer[..., None], k @ p[list(t.vertices)], where[spot])
    used = near < 9
    sheet[used, :3] = np.clip(tint(where[used], sheet[used, :3]), 0, 1)
    # 줄여 볼 때 빈 자리의 검은빛이 이음매로 배어 나오지 않게, 빈칸을 가장 가까운 색으로 채운다.
    sure = near < 1
    row, column = np.where(sure, np.arange(side)[:, None], -9 * side), np.where(sure, np.arange(side)[None], -9 * side)
    down, across = np.mgrid[:side, :side]
    step = side // 2
    while step:
        for a, b in ((0, step), (0, -step), (step, 0), (-step, 0), (step, step), (step, -step), (-step, step), (-step, -step)):
            r, c = np.roll(row, (a, b), (0, 1)), np.roll(column, (a, b), (0, 1))
            closer = np.hypot(r - down, c - across) < np.hypot(row - down, column - across)
            row, column = np.where(closer, r, row), np.where(closer, c, column)
        step //= 2
    sheet = sheet[row, column]
    image.pixels.foreach_set(sheet.ravel())
    image.update()
    image.pack()


def export_dressed(out):
    """텍스처가 있는 모형을 내보낸다."""
    print("모두", sum(len(f.vertices) - 2 for o in made for f in o.data.polygons), "삼각형")
    bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, export_animations=False, export_image_format="JPEG", export_image_quality=92, export_vertex_color="ACTIVE", export_active_vertex_color_when_no_material=True)
