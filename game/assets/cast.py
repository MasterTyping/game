"""받은 캐릭터 모형을 보스로 쓸 바탕으로 줄인다. 뼈대는 붙이지 않는다.

Blender MCP의 `execute_blender_code_for_cli`에서 이 파일을 읽어 `cast("Golem", 받은_모형.glb, 나올.glb, face=(0, 0.19, 0.37, 0.1))`을 부른다.

받은 모형(CREDITS.md)은 삼각형이 100만 개라 저장소에 두지 않는다. 삼각형을 줄이고 UV를 새로 펴서 원본의 색과 잔주름과 그늘을 텍스처 한 장에 옮겨 담는다.
게임은 기본 색 텍스처만 읽으므로(shapes.rs의 `load`) 법선과 그늘도 색에 칠한다.
좌표는 Blender의 것이다. x가 오른손, y가 앞, z가 위이고, 게임에서는 -z가 앞이 된다. 키는 받은 그대로 1쯤이다.
줄이고 굽는 방법은 두 주인공을 만드는 wanderers.py에서 가져왔다.
"""

import math

import bmesh
import bpy
import numpy as np
from mathutils import Matrix
from mathutils.bvhtree import BVHTree

SIZE = 1024
# 얼굴은 화면에서 가장 오래 보는 곳이라 몸보다 촘촘한 텍스처를 준다. 길이의 배율이다.
FACE_SCALE = 1.8
# 얼굴에 남기는 삼각형의 비율.
FACE_SHARE = 1 / 8


def read(items, name, width):
    out = np.empty(len(items) * width, np.float32)
    items.foreach_get(name, out)
    return out.reshape(-1, width)


def only(*objects):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]


def modify(o, kind, **settings):
    only(o)
    mod = o.modifiers.new(kind, kind)
    for key, value in settings.items():
        setattr(mod, key, value)
    bpy.ops.object.modifier_apply(modifier=mod.name)


def bring(path, turn=math.pi / 2):
    """GLB를 읽어 한 덩어리로 잇고 앞을 +y로 돌린다."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path)
    added = [o for o in bpy.data.objects if o not in before]
    meshes = [o for o in added if o.type == "MESH"]
    only(*meshes)
    bpy.ops.object.join()
    o = bpy.context.object
    o.data.transform(Matrix.Rotation(turn, 4, "Z") @ o.matrix_world)
    o.parent, o.matrix_world = None, Matrix()
    for other in added:
        if other not in meshes:
            bpy.data.objects.remove(other)
    # 파일은 정점을 65,532개씩 나눠 담았다. 이어야 틈 없이 줄어든다.
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.remove_doubles(threshold=1e-6)
    bpy.ops.object.mode_set(mode="OBJECT")
    return o


def near(p, face):
    return np.linalg.norm(p - face[:3], axis=1) < face[3]


def slim(high, name, count, face):
    low = high.copy()
    low.data = high.data.copy()
    low.name = low.data.name = name
    bpy.context.scene.collection.objects.link(low)
    modify(low, "TRIANGULATE")
    # 고르게 줄이면 얼굴에 천 개쯤만 남아 표정이 뭉개진다. 얼굴을 묶어 두고 몸을 줄인 뒤, 몸을 묶어 두고 얼굴을 줄인다.
    group = low.vertex_groups.new(name="Face")
    group.add(np.nonzero(near(read(low.data.vertices, "co", 3), face))[0].tolist(), 1.0, "REPLACE")
    detail = int(near(read(low.data.polygons, "center", 3), face).sum())
    for left, lock in ((count * (1 - FACE_SHARE) + detail, True), (count, False)):
        modify(low, "DECIMATE", ratio=min(1, left / len(low.data.polygons)), vertex_group="Face", invert_vertex_group=lock)
    low.vertex_groups.clear()
    for title in ("custom_normal", "sharp_face", "sharp_edge"):
        if title in low.data.attributes:
            low.data.attributes.remove(low.data.attributes[title])
    only(low)
    bpy.ops.object.shade_smooth()
    return low


def unwrap(o, face):
    """겹치지 않게 편다. 겹치고 남은 면의 수와 텍스처를 쓰는 비율을 돌려준다."""
    mesh = o.data
    for layer in list(mesh.uv_layers):
        mesh.uv_layers.remove(layer)
    mesh.uv_layers.new(name="UVMap")
    head = near(read(mesh.polygons, "center", 3), face)
    bpy.context.scene.tool_settings.use_uv_select_sync = True
    only(o)
    bpy.ops.object.mode_set(mode="EDIT")

    def project(mask, angle):
        # 얼굴과 몸은 배율이 다르므로 한 섬에 섞이지 않게 따로 편다.
        for part in (mask & head, mask & ~head):
            if part.any():
                bpy.ops.mesh.select_all(action="DESELECT")
                shape = bmesh.from_edit_mesh(mesh)
                for f, on in zip(shape.faces, part):
                    if on:
                        f.select_set(True)
                bmesh.update_edit_mesh(mesh)
                bpy.ops.uv.smart_project(angle_limit=math.radians(angle))

    def pack(shape):
        bpy.ops.uv.pack_islands(margin=0.0012, margin_method="FRACTION", shape_method=shape)

    def overlaps():
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.average_islands_scale()
        # 겹친 곳만 찾으면 되므로 빠른 상자로 늘어놓는다. 촘촘히 채우는 것은 마지막 한 번이면 된다.
        pack("AABB")
        bpy.ops.mesh.select_all(action="DESELECT")
        bpy.ops.uv.select_overlap()
        return np.array([f.select for f in bmesh.from_edit_mesh(mesh).faces])
    project(np.ones(len(head), bool), 66)
    # 접혀서 겹친 면은 더 잘게 나눠 다시 편다. 겹치면 다른 곳의 색이 찍힌다.
    for angle in (45, 25, 10):
        project(overlaps(), angle)
    left = int(overlaps().sum())
    shape = bmesh.from_edit_mesh(mesh)
    layer = shape.loops.layers.uv.active
    for f, on in zip(shape.faces, head):
        if on:
            for loop in f.loops:
                loop[layer].uv *= FACE_SCALE
    bmesh.update_edit_mesh(mesh)
    bpy.ops.mesh.select_all(action="SELECT")
    pack("CONCAVE")
    bpy.ops.object.mode_set(mode="OBJECT")
    uv = read(mesh.uv_layers[0].data, "uv", 2).reshape(-1, 3, 2)
    a, b = uv[:, 1] - uv[:, 0], uv[:, 2] - uv[:, 0]
    return left, float(np.abs(a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0]).sum() / 2)


def bake(high, low, reach=0.0015):
    """원본의 색에, 원본에만 있는 잔주름의 명암과 가려진 그늘을 칠한다."""
    low.data.materials.clear()
    material = bpy.data.materials.new(low.name)
    material.use_nodes = True
    low.data.materials.append(material)
    low.data.polygons.foreach_set("material_index", np.zeros(len(low.data.polygons), np.int32))
    tree = material.node_tree
    node = tree.nodes.new("ShaderNodeTexImage")
    node.image = image = bpy.data.images.new("Bake", SIZE, SIZE, float_buffer=True)
    image.colorspace_settings.name = "Non-Color"
    tree.nodes.active = node
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    if scene.world is None:
        scene.world = bpy.data.worlds.new("bake")
    scene.world.light_settings.distance = 0.06

    def shoot(kind, samples, *sources, **settings):
        scene.cycles.samples = samples
        only(*sources)
        bpy.ops.object.bake(type=kind, use_selected_to_active=len(sources) > 1, cage_extrusion=reach, max_ray_distance=reach * 2.5, margin=6, **settings)
        a = np.empty(SIZE * SIZE * 4, np.float32)
        image.pixels.foreach_get(a)
        return a.reshape(SIZE, SIZE, 4)[..., :3].copy()
    fine = shoot("NORMAL", 4, low, high, normal_space="OBJECT") * 2 - 1
    coarse = shoot("NORMAL", 1, low, normal_space="OBJECT") * 2 - 1
    # 금속의 색은 DIFFUSE로 구우면 검게 나오므로 바탕색을 빛으로 바꿔 굽는다.
    for source in high.data.materials:
        nodes, links = source.node_tree.nodes, source.node_tree.links
        base = next(n for n in nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"]
        glow = nodes.new("ShaderNodeEmission")
        if base.links:
            links.new(base.links[0].from_socket, glow.inputs["Color"])
        else:
            glow.inputs["Color"].default_value = base.default_value
        links.new(glow.outputs[0], next(n for n in nodes if n.type == "OUTPUT_MATERIAL").inputs["Surface"])
    color = shoot("EMIT", 4, low, high)
    high.hide_render = True
    shade = shoot("AO", 24, low)
    # 위를 보는 주름은 밝고 아래를 보는 주름은 어둡다.
    crease = np.clip(1 + 0.55 * (fine[..., 2:] - coarse[..., 2:]), 0.6, 1.45)
    light = color * crease * (0.45 + 0.55 * shade[..., :1])
    # 검은 곳이 어두운 성에서 한 덩어리로 뭉개지지 않게 어두운 쪽만 끌어올린다.
    light = light + 0.10 * light ** 0.6 * np.clip(1 - light * 3, 0, 1)
    srgb = np.where(light <= 0.0031308, light * 12.92, 1.055 * np.maximum(light, 1e-6) ** (1 / 2.4) - 0.055)
    final = bpy.data.images.new(low.name, SIZE, SIZE)
    final.pixels.foreach_set(np.concatenate([np.clip(srgb, 0, 1), np.ones((SIZE, SIZE, 1))], 2).astype(np.float32).ravel())
    final.file_format = "JPEG"
    final.pack()
    node.image = final
    shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Roughness"].default_value = 0.8
    tree.links.new(node.outputs[0], shader.inputs["Base Color"])


def shade(high, low):
    """줄인 면의 법선은 넓은 곳에서 각져 보이므로 원본의 법선을 옮긴다."""
    mesh, dense = low.data, high.data
    p, normals = read(mesh.vertices, "co", 3), read(dense.vertices, "normal", 3)
    corners = np.array([f.vertices[:] for f in mesh.polygons])
    # 꼭짓점의 법선은 이웃 면과 섞여 있다. 면 안쪽으로 조금 들어간 곳에서 재야 수정의 모서리가 꺾인 채 남는다.
    inside = p[corners] * 0.7 + p[corners].mean(1, keepdims=True) * 0.3
    tree = BVHTree.FromObject(high, bpy.context.evaluated_depsgraph_get())
    n = np.array([normals[list(dense.polygons[tree.find_nearest(v)[2]].vertices)].mean(0) for v in inside.reshape(-1, 3).tolist()])
    n /= np.linalg.norm(n, axis=1, keepdims=True)
    corners = corners.ravel()
    mean = np.zeros_like(p)
    np.add.at(mean, corners, n)
    mean /= np.maximum(np.linalg.norm(mean, axis=1, keepdims=True), 1e-6)
    folded = np.zeros(len(p), bool)
    folded[corners[(n * mean[corners]).sum(1) < math.cos(math.radians(25))]] = True
    mesh.normals_split_custom_set(np.where(folded[corners][:, None], n, mean[corners]).tolist())


def cast(name, source, out, face, count=30000):
    """face는 얼굴을 감싸는 공(x, y, z, 반지름)이다."""
    high = bring(source)
    low = slim(high, name, count, face)
    left, used = unwrap(low, face)
    # 굽기는 옮긴 법선과 원본의 차이만 칠하므로 법선이 먼저다.
    shade(high, low)
    bake(high, low)
    p = read(high.data.vertices, "co", 3)[::50]
    tree = BVHTree.FromPolygons([v.co for v in low.data.vertices], [f.vertices for f in low.data.polygons])
    error = np.array([tree.find_nearest(v)[3] for v in p.tolist()])
    faces = len(low.data.polygons)
    report = {"triangles": faces, "face": int(near(read(low.data.polygons, "center", 3), face).sum()), "overlapping": left, "used": round(used, 3),
              "error": [round(float(e), 5) for e in (error.mean(), np.percentile(error, 99), error.max())]}
    assert faces <= count * 1.02 and left < faces * 0.01 and np.percentile(error, 99) < 0.004, report
    only(low)
    bpy.ops.export_scene.gltf(filepath=out, use_selection=True, export_format="GLB", export_yup=True, export_animations=False, export_image_format="JPEG", export_jpeg_quality=93)
    return report
