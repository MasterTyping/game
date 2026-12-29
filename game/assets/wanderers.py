"""받은 캐릭터 모형을 게임에 맞게 줄이고, 두 주인공에게는 뼈대와 동작을 붙인다. 1P는 검사, 2P는 마법사다.

Blender MCP의 `execute_blender_code`에서 이 파일을 읽어 `hero("one", ...)`, `base(...)`를 부른다. 빈 장면이어야 한다.

받은 모형은 삼각형이 100만 개이고 뼈대가 없다. 삼각형을 4만 개로 줄이고 UV를 새로 펴서, 원본의 색과 잔주름과 그늘을 텍스처에 옮겨 담는다.
뼈대는 받은 자세 그대로 묶는다. 모든 관절의 회전이 0이면 두 팔을 옆으로 뻗고 두 다리를 곧게 편 자세이고, 받은 자세는 거기서 돌린 것이다.
동작은 Quaternius의 Universal Animation Library 1, 2(CC0)를 옮기고 인물에 맞게 고친 것과 직접 만든 것이다.
좌표는 Blender의 것이다. x가 오른손, y가 앞, z가 위다. 받은 모형은 발바닥이 -0.5, 정수리가 0.5다.
"""

import math
import os

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

FPS = 30
SIZE = 1024
# 다리에 남길 길이. 이러면 다리가 키의 절반을 조금 넘는다.
LEG = 0.73
# 다리를 줄여 작아진 키를 되돌리는 배율. 자세를 다 만든 뒤에 발바닥에서부터 키운다. `anim.rs`의 `GROW`와 같다.
GROW = 1.12
X, Y, Z = Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1))


# ---- 모형 줄이기

def points(o):
    p = np.empty(len(o.data.vertices) * 3, np.float32)
    o.data.vertices.foreach_get("co", p)
    return p.reshape(-1, 3).astype(float)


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


def edit(o, *steps):
    only(o)
    bpy.ops.object.mode_set(mode="EDIT")
    for step in steps:
        step()
    bpy.ops.object.mode_set(mode="OBJECT")


def copy(o):
    new = o.copy()
    new.data = o.data.copy()
    bpy.context.scene.collection.objects.link(new)
    return new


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
    edit(o, lambda: bpy.ops.mesh.select_all(action="SELECT"), lambda: bpy.ops.mesh.remove_doubles(threshold=1e-6))
    return o


def edges(o):
    e = np.empty(len(o.data.edges) * 2, np.int32)
    o.data.edges.foreach_get("vertices", e)
    return e.reshape(-1, 2)


def islands(count, e):
    """점마다 이어진 덩어리의 번호."""
    label = np.arange(count)
    while True:
        low = np.minimum(label[e[:, 0]], label[e[:, 1]])
        new = label.copy()
        np.minimum.at(new, label[e[:, 0]], low)
        np.minimum.at(new, label[e[:, 1]], low)
        while (new[new] != new).any():
            new = new[new]
        if (new == label).all():
            return label
        label = new


def drop(o, mask):
    mesh = bmesh.new()
    mesh.from_mesh(o.data)
    mesh.verts.ensure_lookup_table()
    bmesh.ops.delete(mesh, geom=[mesh.verts[int(i)] for i in np.nonzero(mask)[0]], context="VERTS")
    mesh.to_mesh(o.data)
    mesh.free()


def segment(p, a, b):
    """선분에서 떨어진 거리와 선분 위의 위치(0~1)."""
    a, b = np.array(a, float), np.array(b, float)
    t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
    return np.linalg.norm(p - a - t[:, None] * (b - a), axis=1), t


def disarm(o):
    """쥐고 있던 칼을 손에서 뗀다. 자루와 날밑을 끊으면 나머지는 떨어진 조각이 된다."""
    p = points(o)
    handle = segment(p, (0.115, -0.085, 0.125), (0.178, -0.004, 0.022))[0] < 0.019
    middle, way = np.array((0.222, 0.043, -0.024)), np.array((0.53, 0.53, -0.66))
    guard = (np.linalg.norm(p - middle, axis=1) < 0.045) & ((p - middle) @ way > -0.006)
    drop(o, handle | guard)
    label = islands(len(o.data.vertices), edges(o))
    drop(o, label != np.bincount(label).argmax())
    edit(o, lambda: bpy.ops.mesh.select_all(action="SELECT"), lambda: bpy.ops.mesh.fill_holes(sides=0))


def slim(o, count):
    modify(o, "TRIANGULATE")
    modify(o, "DECIMATE", ratio=min(1, count / len(o.data.polygons)))
    for title in ("custom_normal", "sharp_face", "sharp_edge"):
        if title in o.data.attributes:
            o.data.attributes.remove(o.data.attributes[title])
    only(o)
    bpy.ops.object.shade_smooth()


def smooth(o, high):
    """원본의 법선을 옮긴다. 줄인 면의 법선은 넓은 천에서 각져 보인다."""
    modify(o, "DATA_TRANSFER", object=high, use_loop_data=True, data_types_loops={"CUSTOM_NORMAL"}, loop_mapping="POLYINTERP_NEAREST")


# ---- 받은 모형에서 다른 작품의 인물이 떠오르는 특징을 바꾼다

def blend(p, x, z):
    """p의 높이마다, z에서 x인 꺾은선의 값."""
    return np.interp(p[:, 2], z, x)


def fringe(o, p, c):
    """여인의 이마에서 코를 가로지르는 가닥. 끝이 콧등에 붙어 있고 거기에는 살빛이 비쳐 색만으로는 가를 수 없다."""
    x, y, z = p.T
    near = (z > 0.395) & (z < 0.474) & (x > np.where(z > 0.425, 0.013, -0.004)) & (x < 0.05) & (y > 0.060) & ((c[:, 0] - c[:, 2] < 0.034) | ((z > 0.4015) & (z < 0.42) & (y > 0.0635)))
    e = edges(o)
    label = islands(len(p), e[near[e].all(1)])
    return near & (label == label[np.argmin(np.linalg.norm(p - (0.020, 0.080, 0.440), axis=1) + ~near)])


def reshape(p, lock):
    """받은 자세의 점을 옮긴다. 얼굴을 가로지르던 앞머리는 옆으로 넘기고, 뻗친 머리끝은 재우고, 뾰족한 옷자락은 줄인다."""
    p, (x, y, z) = p.copy(), p.T
    far = np.hypot(x, y)
    wide = np.interp(z, (0.36, 0.40, 0.44, 0.47), (0.052, 0.060, 0.068, 0.072))
    flick = np.interp(z, (0.362, 0.392, 0.45, 0.472), (0, 1, 1, 0)) * np.interp(y, (0.02, 0.05), (1, 0)) * 0.7
    p[:, :2] *= (1 - flick * np.clip(far - wide, 0, None) / np.maximum(far, 1e-6))[:, None]
    # 가르마에서 멀수록 많이 넘긴다.
    p[lock] += np.clip(0.474 - z, 0, None)[lock, None] * (0.45, -0.06, 0)
    # 외투의 귀퉁이. 장화는 가운데에 있다.
    tail = (z < -0.26) & (np.abs(x + 0.005) > 0.062)
    p[tail, 2] = -0.26 + (z[tail] + 0.26) * 0.45
    return p


def restyle(who, o):
    """원본을 고친다. 고치기 전의 자리는 `from`에 1을 더해 남긴다. 빛은 음수를 구울 수 없다. 앞머리는 x에 10을 더 더해 표시한다."""
    mesh, p = o.data, points(o)
    shader = next(n for n in mesh.materials[0].node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    image = shader.inputs["Base Color"].links[0].from_node.image
    wide, tall = image.size
    pixels = np.empty(wide * tall * 4, np.float32)
    image.pixels.foreach_get(pixels)
    uv, index = np.empty(len(mesh.loops) * 2, np.float32), np.empty(len(mesh.loops), np.int32)
    mesh.uv_layers[0].data.foreach_get("uv", uv), mesh.loops.foreach_get("vertex_index", index)
    u, v = np.clip((uv.reshape(-1, 2) * (wide, tall)).astype(int), 0, (wide - 1, tall - 1)).T
    c = np.zeros((len(p), 3))
    c[index] = pixels.reshape(tall, wide, 4)[v, u, :3]
    lock = fringe(o, p, c) if who == "two" else np.zeros(len(p), bool)
    mesh.attributes.new("from", "FLOAT_VECTOR", "POINT").data.foreach_set("vector", (p + 1 + np.outer(lock, (10, 0, 0))).astype(np.float32).ravel())
    if who == "one":
        return
    mesh.vertices.foreach_set("co", reshape(p, lock).astype(np.float32).ravel())
    mesh.update()
    # 앞머리를 얼굴에서 떼고, 붙어 있던 콧등을 메운다.
    x, y, z = p.T
    nose = (np.abs(x - 0.010) < 0.014) & (y > 0.057) & (z > 0.4015) & (z < 0.413)
    work = bmesh.new()
    work.from_mesh(mesh)
    work.edges.ensure_lookup_table(), work.verts.ensure_lookup_table()
    torn = {f for e in work.edges if lock[e.verts[0].index] != lock[e.verts[1].index] and e.verts[0].co.z < 0.465 for f in e.link_faces}
    skin = [v for v in work.verts if nose[v.index] and not lock[v.index]]
    rim = {v for f in torn for v in f.verts if not lock[v.index] and v.co.z < 0.425}
    bmesh.ops.delete(work, geom=list(torn), context="FACES")
    bmesh.ops.holes_fill(work, edges=list({e for v in rim if v.is_valid for e in v.link_edges if e.is_boundary}), sides=400)
    # 콧등에 남은 머리끝을 둘레의 살에 맞춰 편다.
    skin = [v for v in skin if v.is_valid]
    for _ in range(300):
        bmesh.ops.smooth_vert(work, verts=skin, factor=0.5, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    bmesh.ops.triangulate(work, faces=[f for f in work.faces if len(f.verts) > 3])
    work.to_mesh(mesh)
    work.free()


def tones(value, stops):
    """밝기마다의 색. stops는 (밝기, 0xRRGGBB)다."""
    at = [s[0] for s in stops]
    return np.stack([np.interp(value, at, [(s[1] >> k & 255) / 255 for s in stops]) for k in (16, 8, 0)], 1)


def recolor(who, p, c, lock):
    """받은 자세에서의 자리와 sRGB 색으로 새 색을 낸다."""
    r, g, b = c.T
    x, y, z = p.T
    value, least = c.max(1), c.min(1)
    vivid, warm = (value - least) / np.maximum(value, 0.02), r - b
    red = np.clip((vivid - 0.42) / 0.16, 0, 1) * (r > g * 1.3) * (r >= b) * np.clip((value - 0.05) / 0.05, 0, 1)
    out = c.copy()

    def lay(mask, color):
        mask = np.clip(np.asarray(mask, float), 0, 1)[:, None]
        out[:] = out * (1 - mask) + color * mask
    if who == "one":
        # 옷깃 안쪽의 검붉은 그늘까지 바꾼다.
        red = np.maximum(red, np.clip((vivid - 0.22) / 0.12, 0, 1) * (r > g * 1.15) * (r >= b * 0.95) * (value < 0.4))
        head = z > 0.392
        skin = np.clip((warm - 0.045) / 0.03, 0, 1) * (value > 0.25)
        lay(head * (1 - skin), tones(value, ((0, 0x140F0C), (0.3, 0x3A291C), (0.65, 0x7E5E3F), (0.95, 0xC9A270))))
        metal = np.clip((value - 0.30) / 0.2, 0, 1) * (vivid < 0.16) * (warm < 0.045) * ~head
        lay(metal, tones(value, ((0, 0x1C130A), (0.4, 0x6B4F2C), (0.75, 0xB68F56), (1, 0xEBD3A0))))
        lay(red * ~head, tones(value, ((0, 0x0E0804), (0.12, 0x33200C), (0.3, 0x80501A), (0.5, 0xB9771F), (1, 0xF0B54A))))
        return out
    face = (z > 0.362) & (y > 0.012) & (np.abs(x - 0.012) < 0.05)
    skin = np.clip((warm - 0.026) / 0.014, 0, 1) * face * (value > 0.2) * ~lock
    eyes = face & (z > 0.40) & (z < 0.436)
    # 깃을 세운 목은 머리카락이 아니다.
    head = (z > 0.352) & ((z > 0.374) | (value > 0.3) & ((x > 0.022) | (y < -0.01) & (z > 0.362)))
    throat = (z > 0.354) & (z < 0.376) & (y > 0.015) & (np.abs(x + 0.004) < 0.026) & (value > 0.45)
    brow = ~lock & (z > 0.425) & (z < 0.4525) & (y > 0.045) & (x < 0.035) & (x > -0.0120 + (z - 0.4364) * 0.95) & (value > 0.45)
    brow = brow | throat
    # 잿빛 살결을 따뜻하게 한다.
    lay(skin, c * (1.02, 0.955, 0.91)), lay(brow, value[:, None] * (1.0, 0.90, 0.84))
    lay(~(head | throat) * (1 - red), c * (0.68, 0.86, 1.20) + (0.0, 0.006, 0.016))
    lay(head * (1 - np.maximum(np.maximum(skin, brow), eyes * (value < 0.45))), tones(value, ((0, 0x120805), (0.2, 0x38190E), (0.55, 0x6E371B), (0.95, 0xAE6A3E))))
    # 메운 콧등.
    lay(~lock * (y > 0.05) * np.clip((0.020 - np.abs(x - 0.010)) / 0.006, 0, 1) * np.clip((0.0115 - np.abs(z - 0.408)) / 0.004, 0, 1), np.array((0.92, 0.81, 0.765)))
    # 눈 밑에 번진 붉은 얼룩.
    lay(~lock & (x > 0.026) & (x < 0.05) & (y > 0.03) & (z > 0.396) & (z < 0.4125) & (value > 0.12), np.array((0.88, 0.77, 0.725)))
    # 물총새의 빛깔이다. 밤색 머리에 눈동자는 청록, 옷과 깃은 파랑.
    lay(eyes * np.clip((vivid - 0.30) / 0.2, 0, 1) * (r > g * 1.25), np.stack([value * 0.25, value * 1.05, value * 1.0], 1))
    metal = np.clip((value - 0.34) / 0.16, 0, 1) * (vivid < 0.14) * (warm > -0.022) * ~head
    metal *= warm < 0.026
    lay(metal, tones(value, ((0, 0x1C160C), (0.4, 0x77603A), (0.75, 0xC4A56A), (1, 0xF6E6BC))))
    lay(red * ~face, tones(value, ((0, 0x04100F), (0.15, 0x0C3238), (0.35, 0x1C7580), (0.6, 0x3FB0B4), (1, 0xA8E6DE))))
    # 비치던 가슴은 상앗빛 블라우스로 덮고 초승달 무늬를 지운다.
    left, right = blend(p, (-0.050, -0.076, -0.074, -0.052, -0.036), (0.232, 0.250, 0.285, 0.315, 0.338)), blend(p, (0.034, 0.041, 0.041, 0.033, 0.022), (0.232, 0.250, 0.285, 0.315, 0.338))
    inside = np.clip(np.minimum(x - left, right - x) / 0.004, 0, 1) * np.clip((z - 0.234) / 0.004, 0, 1) * (z < 0.342) * (y > 0.03)
    lay(inside, tones(np.where(red > 0.2, 0.16, value), ((0, 0x6E675F), (0.12, 0xA79D8E), (0.3, 0xD2C8B5), (0.6, 0xEFE7D6), (1, 0xFFFAEC))))
    return out


def flat(name, colors):
    """단색 재질. 색은 0xRRGGBB다."""
    out = []
    for color in colors:
        material = bpy.data.materials.new(name)
        material.use_nodes = True
        rgb = [((color >> k & 255) / 255) ** 2.2 for k in (16, 8, 0)]
        next(n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"].default_value = material.diffuse_color = (*rgb, 1)
        out.append(material)
    return out


def adorn(who, o):
    """인물마다의 표식. 마법사는 새의 깃을 어깨에 두르고 깃 꽂은 고깔을 쓰고, 검사는 고양이의 방울을 목에 건다."""
    p = points(o)
    tree = BVHTree.FromPolygons([tuple(v) for v in p], [tuple(f.vertices) for f in o.data.polygons])
    near = KDTree(len(p))
    for i, v in enumerate(p):
        near.insert(v, i)
    near.balance()
    mesh, colors = bmesh.new(), [0x1B2C52, 0x35598C, 0x6C9CCB, 0x2F8F98, 0xC4A56A, 0x2A1D10, 0xB68F56]

    def feather(root, way, out, long, wide, color):
        """root에서 way로 뻗는 깃 하나. 가운데 줄기가 out 쪽으로 솟고 끝은 살짝 들린다."""
        way, out = way.normalized(), out.normalized()
        across = way.cross(out).normalized()
        rows = []
        for t, w in ((0, 0.25), (0.2, 0.8), (0.5, 1), (0.78, 0.72), (1, 0.05)):
            at = root + way * (long * t) + out * (0.10 * long * t * t)
            rows.append([mesh.verts.new(at + across * (wide * w * s / 2) + out * (0.0022 * (1 - abs(s)))) for s in (-1, 0, 1)])
        for a, b in zip(rows, rows[1:]):
            for i in range(2):
                tip = b is rows[-1] or b is rows[-2]
                mesh.faces.new((a[i], a[i + 1], b[i + 1], b[i])).material_index = color[1 if tip else 0]

    def ball(at, size, color, squash=1.0):
        made = bmesh.ops.create_uvsphere(mesh, u_segments=12, v_segments=8, radius=size)["verts"]
        bmesh.ops.scale(mesh, vec=(1, squash, 1), verts=made)
        bmesh.ops.translate(mesh, vec=at, verts=made)
        for f in {f for v in made for f in v.link_faces}:
            f.material_index = color
    front = lambda x, z: tree.ray_cast(Vector((x, 0.4, z)), -Y)[0]
    if who == "one":
        at = front(0.006, 0.318) + Y * 0.004
        ball(at, 0.0115, 6)
        # 방울의 벌어진 입.
        ball(at + Vector((0, 0.0088, -0.0045)), 0.0036, 5)
        ball(at + Z * 0.0115, 0.0035, 6)
    else:
        for row, (z, long, wide, color) in enumerate(((0.268, 0.062, 0.027, (0, 1)), (0.296, 0.056, 0.026, (0, 1)), (0.322, 0.048, 0.024, (1, 2)))):
            for k in range(-3, 4):
                angle = math.radians((k + 0.5 * (row % 2)) * 17)
                side = Vector((math.sin(angle), -math.cos(angle), 0))
                # 등 뒤에서 안쪽으로 쏘아 망토의 겉을 찾는다. 가운데는 망토가 더 길다.
                high = z + 0.030 * abs(math.sin(angle)) ** 2
                hit, normal, _, _ = tree.ray_cast(Vector((-0.012, 0.0, high)) + side * 0.4, -side)
                if hit is None or (hit - Vector((-0.012, 0.0, high))).length > 0.16:
                    continue
                out = normal if normal.dot(side) > 0 else side
                down = (-Z + side * 0.12) - out * (-Z + side * 0.12).dot(out)
                feather(hit + out * 0.0035, down, (out + side * 0.6), long, wide, color)
        # 챙 넓은 고깔. 가운데가 정수리이고, 얼굴이 보이게 앞을 들어 뒤로 기울였다.
        crown, tilt = Vector((-0.004, 0.004, 0.462)), about(Z, -8) @ about(X, 11)

        def lathe(rows):
            """(높이, 반지름, 뒤로 옮긴 만큼, 옆으로 옮긴 만큼, 물결, 색)을 잇는 돌림판."""
            loops = []
            for high, wide, back, side, wave, _ in rows:
                turns = [math.tau * i / 40 for i in range(40)]
                loops.append([mesh.verts.new(crown + tilt @ Vector((math.sin(a) * wide + side, math.cos(a) * wide - back, high + wave * math.cos(2 * a + 0.5) + wave * 0.5 * math.sin(3 * a)))) for a in turns])
            for a, b, row in zip(loops, loops[1:], rows[1:]):
                for i in range(40):
                    mesh.faces.new((a[i], a[(i + 1) % 40], b[(i + 1) % 40], b[i])).material_index = row[5]
        # 끝은 뒤와 옆으로 꺾여 처진다. 앞에서도 뾰족하게 보인다.
        cone = [(0, 0.080, 0, 0), (0.030, 0.076, 0.002, 0), (0.052, 0.064, 0.005, 0.001), (0.060, 0.063, 0.007, 0.002), (0.090, 0.047, 0.014, 0.006), (0.098, 0.047, 0.017, 0.008), (0.126, 0.032, 0.028, 0.020),
                (0.143, 0.025, 0.039, 0.035), (0.149, 0.019, 0.050, 0.055), (0.142, 0.012, 0.060, 0.074), (0.128, 0.002, 0.066, 0.087)]
        lathe([(*row, 0.0, 0) for row in cone])
        lathe([(0.002, 0.0805, 0, 0, 0, 3), (0.004, 0.0830, 0, 0, 0, 3), (0.022, 0.0810, 0.001, 0, 0, 3), (0.024, 0.0780, 0.001, 0, 0, 3)])
        # 챙은 밖으로 갈수록 처진다. 납작하면 옆에서 볼 때 윤곽의 빛이 챙을 다 덮는다.
        lathe([(0.003, 0.078, 0, 0, 0, 0), (-0.001, 0.100, 0, 0, 0.003, 0), (-0.011, 0.128, 0, 0, 0.007, 0), (-0.027, 0.154, 0, 0, 0.011, 0), (-0.031, 0.158, 0, 0, 0.0115, 4)])
        # 챙의 안감.
        lathe([(-0.001, 0.078, 0, 0, 0, 3), (-0.005, 0.100, 0, 0, 0.003, 3), (-0.015, 0.128, 0, 0, 0.007, 3), (-0.031, 0.155, 0, 0, 0.0115, 3)])
        # 모자 속의 머리는 모자보다 작게 누른다.
        for v in o.data.vertices:
            at = tilt.inverted() @ (v.co - crown)
            far = math.hypot(at.x, at.y)
            if at.z > -0.006 and far < 0.13:
                room = float(np.interp(at.z, [row[0] for row in cone[:7]], [row[1] - row[2] for row in cone[:7]])) - 0.007
                at.x, at.y = at.x * min(1, room / max(far, 1e-6)), at.y * min(1, room / max(far, 1e-6))
                v.co = crown + tilt @ Vector((at.x, at.y, min(at.z, 0.05)))
        # 왼쪽 띠에 꽂은 깃 셋과 놋쇠 단추.
        pin = crown + tilt @ Vector((-0.062, 0.056, 0.014))
        out = tilt @ Vector((-0.75, 0.65, 0.1))
        for high, long, color in ((0.10, 0.088, (0, 1)), (0.42, 0.104, (3, 2)), (0.78, 0.082, (1, 2))):
            feather(pin + out * 0.002, tilt @ Vector((-0.55, -0.75, high)), Vector((-1, 0.3, 0.2)), long, 0.024, color)
        ball(pin + out * 0.002, 0.0135, 4, 0.6), ball(pin + out * 0.008, 0.0085, 2, 0.7)
        # 가슴의 초승달 돋을새김을 덮는 단추.
        hit = front(-0.024, 0.241)
        ball(hit, 0.0150, 4, 0.45), ball(hit + Y * 0.004, 0.0100, 3, 0.55)
        # 초승달 브로치를 덮는 둥근 돌과, 거기 매단 깃 둘.
        hit = front(0.066, 0.297)
        ball(hit, 0.0155, 4, 0.45), ball(hit + Y * 0.004, 0.0105, 2, 0.5)
        for s, color in ((-1, (1, 2)), (1, (3, 2))):
            feather(hit - Z * 0.010 + Y * 0.004, Vector((0.35 * s, 0.05, -1)), Y, 0.052, 0.017, color)
    data = bpy.data.meshes.new("Sign")
    mesh.to_mesh(data)
    mesh.free()
    for material in flat("Sign", colors):
        data.materials.append(material)
    sign = bpy.data.objects.new("Sign", data)
    bpy.context.scene.collection.objects.link(sign)
    # 깃은 양면이라야 뒤에서도 보인다.
    if who == "two":
        modify(sign, "SOLIDIFY", thickness=0.0012, offset=0)
    modify(sign, "TRIANGULATE")
    # 붙은 자리의 살과 함께 움직인다.
    label = islands(len(sign.data.vertices), edges(sign))
    spots = points(sign)
    for island in np.unique(label):
        mine = np.nonzero(label == island)[0]
        root = o.data.vertices[near.find(spots[mine[0]])[1]]
        for g in root.groups:
            name = o.vertex_groups[g.group].name
            (sign.vertex_groups.get(name) or sign.vertex_groups.new(name=name)).add(mine.tolist(), g.weight, "REPLACE")
    only(sign)
    bpy.ops.object.shade_smooth()
    return sign


# ---- 텍스처 굽기

def unwrap(o, name, head):
    """몸과 머리가 텍스처를 한 장씩 쓴다. head는 면마다의 참거짓이다."""
    mesh = o.data
    for layer in list(mesh.uv_layers):
        mesh.uv_layers.remove(layer)
    mesh.uv_layers.new(name="UVMap")
    mesh.materials.clear()
    images = []
    for title in ("", "Head"):
        material = bpy.data.materials.new(name + title)
        material.use_nodes = True
        tree = material.node_tree
        next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Roughness"].default_value = 0.8
        node = tree.nodes.new("ShaderNodeTexImage")
        node.image = bpy.data.images.new(material.name, SIZE, SIZE, float_buffer=True)
        node.image.colorspace_settings.name = "Non-Color"
        tree.nodes.active = node
        mesh.materials.append(material)
        images.append(node.image)
    mesh.polygons.foreach_set("material_index", head.astype(np.int32))
    bpy.context.scene.tool_settings.use_uv_select_sync = True

    def pack():
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.pack_islands(margin=0.0025, margin_method="FRACTION", shape_method="CONCAVE")

    def flatten(k):
        bpy.ops.mesh.reveal()
        bpy.ops.mesh.select_all(action="DESELECT")
        o.active_material_index = k
        bpy.ops.object.material_slot_select()
        bpy.ops.mesh.hide(unselected=True)
        bpy.ops.uv.smart_project(angle_limit=math.radians(66))
        pack()
        # 접혀서 겹친 면은 더 잘게 나눠 다시 편다. 겹치면 목의 살색이 소매에 찍힌다.
        for angle in (45, 25, 10):
            bpy.ops.mesh.select_all(action="DESELECT")
            bpy.ops.uv.select_overlap()
            o.update_from_editmode()
            if o.data.total_face_sel:
                bpy.ops.uv.smart_project(angle_limit=math.radians(angle))
                pack()
        bpy.ops.mesh.reveal()
    edit(o, lambda: flatten(0), lambda: flatten(1))
    return images


def bake(high, low, images, reach=0.0015, who=None):
    """원본의 색에, 원본에만 있는 잔주름의 명암과 가려진 그늘을 칠한다."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.render.bake.cage_extrusion = reach
    scene.render.bake.max_ray_distance = reach * 2.5
    scene.render.bake.margin = 6
    if scene.world is None:
        scene.world = bpy.data.worlds.new("bake")
    scene.world.light_settings.distance = 0.06

    def shoot(kind, samples, *sources, **settings):
        scene.cycles.samples = samples
        scene.render.bake.use_selected_to_active = len(sources) > 1
        only(*sources)
        bpy.ops.object.bake(type=kind, use_selected_to_active=len(sources) > 1, cage_extrusion=reach, max_ray_distance=reach * 2.5, margin=6, **settings)
        out = []
        for image in images:
            a = np.empty(SIZE * SIZE * 4, np.float32)
            image.pixels.foreach_get(a)
            out.append(a.reshape(SIZE, SIZE, 4)[..., :3].copy())
        return out
    fine = shoot("NORMAL", 4, low, high, normal_space="OBJECT")
    coarse = shoot("NORMAL", 1, low, normal_space="OBJECT")
    # 금속의 색은 DIFFUSE로 구우면 검게 나오므로 바탕색을 빛으로 바꿔 굽는다.
    tree = high.data.materials[0].node_tree
    shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
    end = next(n for n in tree.nodes if n.type == "OUTPUT_MATERIAL")
    glow = tree.nodes.new("ShaderNodeEmission")
    tree.links.new(shader.inputs["Base Color"].links[0].from_socket, glow.inputs["Color"])
    tree.links.new(glow.outputs[0], end.inputs["Surface"])
    color = shoot("EMIT", 4, low, high)
    if who:
        # 받은 자세에서의 자리를 색으로 구우면 화소마다 어느 부위인지 안다.
        spot = tree.nodes.new("ShaderNodeAttribute")
        spot.attribute_name = "from"
        tree.links.new(spot.outputs["Vector"], glow.inputs["Color"])
        place = shoot("EMIT", 4, low, high)
        for k, (c, at) in enumerate(zip(color, place)):
            c = np.where(c <= 0.0031308, c * 12.92, 1.055 * np.maximum(c, 1e-6) ** (1 / 2.4) - 0.055).reshape(-1, 3).astype(float)
            was = at.reshape(-1, 3).astype(float) - 1
            lock = was[:, 0] > 5
            c = np.clip(recolor(who, was - np.outer(lock, (10, 0, 0)), c, lock), 0, 1)
            color[k] = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4).reshape(at.shape)
    high.hide_render = True
    shade = shoot("AO", 24, low)
    if who == "two":
        # 메운 콧등에는 접힌 면이 남아 그늘이 점으로 앉는다.
        for at, f, g, a in zip(place, fine, coarse, shade):
            x, y, z = np.moveaxis(at[..., :3] - 1, -1, 0)
            nose = (np.abs(x - 0.010) < 0.020) & (y > 0.05) & (np.abs(z - 0.408) < 0.0115)
            f[nose], a[nose] = g[nose], 0.9
    for image, c, f, g, a in zip(images, color, fine, coarse, shade):
        f, g = f * 2 - 1, g * 2 - 1
        # 위를 보는 주름은 밝고 아래를 보는 주름은 어둡다.
        crease = np.clip(1 + 0.55 * (f[..., 2] - g[..., 2]), 0.6, 1.45)
        light = c * crease[..., None] * (0.45 + 0.55 * a[..., :1])
        # 검은 옷이 어두운 성에서 한 덩어리로 뭉개지지 않게 어두운 쪽만 끌어올린다.
        light = light + 0.10 * light ** 0.6 * np.clip(1 - light * 3, 0, 1)
        srgb = np.where(light <= 0.0031308, light * 12.92, 1.055 * np.maximum(light, 1e-6) ** (1 / 2.4) - 0.055)
        final = bpy.data.images.new(image.name + "Color", SIZE, SIZE)
        final.pixels.foreach_set(np.concatenate([np.clip(srgb, 0, 1), np.ones((SIZE, SIZE, 1))], 2).astype(np.float32).ravel())
        final.file_format = "JPEG"
        final.pack()
        for material in low.data.materials:
            nodes = material.node_tree.nodes
            for node in nodes:
                if node.type == "TEX_IMAGE" and node.image == image:
                    node.image = final
                    material.node_tree.links.new(node.outputs[0], next(n for n in nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"])


# ---- 뼈대. 받은 자세에서 잰 관절의 자리다.

PARENT = {"Hips": None, "Spine": "Hips", "Chest": "Spine", "Head": "Chest"}
for K in "LR":
    PARENT |= {"Arm" + K: "Chest", "Fore" + K: "Arm" + K, "Hand" + K: "Fore" + K, "Thigh" + K: "Hips", "Shin" + K: "Thigh" + K, "Foot" + K: "Shin" + K}
# 외투의 뒷자락과 양 옆자락.
PARENT |= {"Coat" + K + n: "Hips" if n == "1" else "Coat" + K + "1" for K in "BLR" for n in "12"}

FIGURES = {
    "one": {
        # face는 받은 모형의 얼굴이 오른쪽으로 돌아간 각, toes는 오른발과 왼발이 오른쪽으로 벌어진 각(도)이다.
        "mesh": "One", "size": 1.42, "face": 22, "toes": (12, -10), "waist": 0.125, "neck": (0.36, 0.42),
        "at": {
            "Hips": (0, 0.045, 0.11), "Spine": (0, 0.04, 0.17), "Chest": (0.005, 0.035, 0.24), "Head": (0.012, 0.04, 0.385),
            "ArmR": (0.10, 0.025, 0.305), "ForeR": (0.143, 0.013, 0.185), "HandR": (0.191, 0.023, 0.072),
            "ArmL": (-0.09, 0.0, 0.305), "ForeL": (-0.123, 0.002, 0.185), "HandL": (-0.16, 0.032, 0.08),
            "ThighR": (0.045, 0.06, 0.09), "ShinR": (0.083, 0.088, -0.15), "FootR": (0.142, 0.084, -0.41),
            "ThighL": (-0.05, 0.045, 0.09), "ShinL": (-0.043, 0.02, -0.15), "FootL": (-0.039, -0.026, -0.41),
            "CoatB1": (0, -0.03, 0.10), "CoatB2": (0, -0.09, -0.10), "CoatR1": (0.075, 0.03, 0.10), "CoatR2": (0.14, 0.03, -0.10),
            "CoatL1": (-0.075, 0.03, 0.10), "CoatL2": (-0.13, 0.03, -0.10),
        },
    },
    "two": {
        "mesh": "Two", "size": 1.40, "face": 8, "toes": (0, 0), "waist": 0.115, "neck": (0.345, 0.405),
        "at": {
            "Hips": (-0.01, 0.02, 0.11), "Spine": (-0.015, 0.02, 0.17), "Chest": (-0.015, 0.02, 0.24), "Head": (-0.012, 0.012, 0.372),
            "ArmR": (0.068, 0.0, 0.305), "ForeR": (0.095, 0.0, 0.187), "HandR": (0.165, 0.012, 0.072),
            "ArmL": (-0.09, -0.022, 0.305), "ForeL": (-0.11, -0.025, 0.187), "HandL": (-0.172, 0.006, 0.072),
            "ThighR": (0.04, 0.035, 0.09), "ShinR": (0.008, 0.073, -0.14), "FootR": (-0.017, 0.091, -0.39),
            "ThighL": (-0.055, 0.0, 0.09), "ShinL": (-0.011, -0.042, -0.14), "FootL": (0.02, -0.10, -0.39),
            "CoatB1": (-0.01, -0.045, 0.10), "CoatB2": (-0.01, -0.10, -0.10), "CoatR1": (0.08, 0.0, 0.10), "CoatR2": (0.13, -0.01, -0.10),
            "CoatL1": (-0.095, 0.0, 0.10), "CoatL2": (-0.145, -0.01, -0.10),
        },
    },
}


def stance(figure):
    """뼈마다, 곧게 편 자세에서 받은 자세로 돌린 회전."""
    at = {n: Vector(p) for n, p in figure["at"].items()}
    out = {n: Quaternion() for n in PARENT}
    for s, k in ((-1, "L"), (1, "R")):
        for name, end, straight in (("Arm", "Fore", X * s), ("Fore", "Hand", X * s), ("Thigh", "Shin", -Z), ("Shin", "Foot", -Z)):
            out[name + k] = straight.rotation_difference(at[end + k] - at[name + k])
        out["Hand" + k] = out["Fore" + k].copy()
        out["Foot" + k] = Quaternion(Z, math.radians(-figure["toes"][0 if s > 0 else 1]))
    out["Head"] = Quaternion(Z, math.radians(-figure["face"]))
    return out


def skeleton(bones, bind):
    data = bpy.data.armatures.new("Skeleton")
    rig = bpy.data.objects.new("Skeleton", data)
    bpy.context.scene.collection.objects.link(rig)
    only(rig)
    bpy.ops.object.mode_set(mode="EDIT")
    for name, at in bones.items():
        bone = data.edit_bones.new(name)
        bone.head, bone.tail = at, at + Y * 0.05
        bone.matrix = Matrix.Translation(at) @ bind[name].to_matrix().to_4x4()
        bone.parent = data.edit_bones[PARENT[name]] if PARENT[name] else None
    bpy.ops.object.mode_set(mode="OBJECT")
    for bone in rig.pose.bones:
        bone.rotation_mode = "QUATERNION"
    return rig


# ---- 뼈를 따라가는 정도

def ramp(x, low, high):
    t = np.clip((x - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


# regions가 내는 번호.
BODY, ARM_L, ARM_R, LEG_L, LEG_R, COAT = range(6)


def regions(o, figure):
    """점마다 어느 부위인지. 뼈에서 쏜 빛이 처음 닿는 면이 그 뼈의 살이고, 그 뒤는 외투다."""
    p, at = points(o), figure["at"]
    tree = BVHTree.FromPolygons([tuple(v) for v in p], [tuple(f.vertices) for f in o.data.polygons])

    def bare(mask, foot, slack=0.007):
        out = np.zeros(len(p), bool)
        for i in np.nonzero(mask)[0]:
            start, way = Vector(foot[i]), Vector(p[i] - foot[i])
            far = way.length
            hit = tree.ray_cast(start, way.normalized(), far + 0.01)[3] if far > 1e-6 else 0
            out[i] = hit is None or hit > far - slack
        return out

    def limb(names, wide, last, outside=lambda foot: False):
        near, owner, foot = np.full(len(p), 9.0), np.zeros(len(p), int), np.zeros((len(p), 3))
        joints = [np.array(at[n], float) for n in names] + [np.array(last, float)]
        for k, (a, b) in enumerate(zip(joints, joints[1:])):
            d, t = segment(p, a, b)
            closer = d < near
            near[closer], owner[closer], foot[closer] = d[closer], k, (a + t[:, None] * (b - a))[closer]
        mask = near < np.array(wide)[owner]
        return mask & (bare(mask, foot) | (near < 0.016) | outside(foot)), near
    out = np.zeros(len(p), int)
    low = p[:, 2] < figure["waist"]
    hips = at["Hips"]
    core = np.stack([np.full(len(p), hips[0]), np.full(len(p), hips[1]), np.clip(p[:, 2], 0.03, None)], 1)
    out[low & ~bare(low & (p[:, 2] > -0.02), core)] = COAT
    best = np.full(len(p), 9.0)
    for region, k in ((LEG_L, "L"), (LEG_R, "R")):
        foot = np.array(at["Foot" + k])
        mask, near = limb(["Thigh" + k, "Shin" + k, "Foot" + k], [0.078, 0.062, 0.12], foot + (0, 0.05, -0.08))
        mask |= (p[:, 2] < -0.40) & (np.linalg.norm(p[:, :2] - foot[:2] - (0, 0.03), axis=1) < 0.10)
        mask &= (p[:, 2] < at["Thigh" + k][2] - 0.005) & (near < best)
        out[mask], best[mask] = region, near[mask]
    for region, s, k in ((ARM_L, -1, "L"), (ARM_R, 1, "R")):
        hand = np.array(at["Hand" + k])
        way = hand - np.array(at["Fore" + k])
        mask, near = limb(["Arm" + k, "Fore" + k, "Hand" + k], [0.055, 0.058, 0.085], hand + way / np.linalg.norm(way) * 0.10,
                          # 소매는 안감과 겉감이 있어 겉감에 빛이 닿지 않는다. 팔의 바깥쪽 절반은 모두 소매다.
                          lambda foot: (p[:, 0] - foot[:, 0]) * s > 0)
        out[mask & (p[:, 0] * s > at["Arm" + k][0] * s - 0.012) & (p[:, 2] > at["Fore" + k][2] - 0.012)] = region
    # 이웃과 다른 점은 이웃을 따른다.
    e = edges(o)
    for _ in range(8):
        votes = np.zeros((len(p), 6))
        np.add.at(votes, e[:, 0], np.eye(6)[out[e[:, 1]]])
        np.add.at(votes, e[:, 1], np.eye(6)[out[e[:, 0]]])
        votes[np.arange(len(p)), out] += 1.5
        out = votes.argmax(1)
    # 손가락과 소맷부리는 빛이 처음 닿는 면이 아닌 곳이 많다. 팔꿈치 밑은 몸과 떨어져 있으므로 손목에서 이어진 것을 모두 팔로 본다.
    for region, k in ((ARM_L, "L"), (ARM_R, "R")):
        fore, hand = np.array(at["Fore" + k]), np.array(at["Hand" + k])
        near = segment(p, fore, hand + (hand - fore) * 0.9)[0]
        low = (p[:, 2] < fore[2] - 0.01) & (near < 0.10)
        label = islands(len(p), e[low[e].all(1)])
        wrist = np.argmin(np.where(low, np.linalg.norm(p - hand, axis=1), 9.0))
        out[low & (label == label[wrist])] = region
    return out


def weigh(o, figure, region):
    """영역마다 뼈의 비율을 정하고, 영역의 경계는 면을 따라 부드럽게 섞는다. 점마다 머리를 따르는 정도를 돌려준다."""
    p, at = points(o), {n: np.array(v, float) for n, v in figure["at"].items()}
    names = list(PARENT)
    w = np.zeros((len(p), len(names)))

    def put(mask, name, share):
        w[mask, names.index(name)] += share[mask]
    z = p[:, 2]
    body = region == BODY
    a, b = ramp(z, at["Spine"][2] - 0.03, at["Spine"][2] + 0.03), ramp(z, at["Chest"][2] - 0.035, at["Chest"][2] + 0.035)
    put(body, "Hips", 1 - a), put(body, "Spine", a * (1 - b)), put(body, "Chest", a * b)
    for n, k in ((ARM_L, "L"), (ARM_R, "R")):
        mask = region == n
        upper, fore = at["Fore" + k] - at["Arm" + k], at["Hand" + k] - at["Fore" + k]
        upper, fore = upper / np.linalg.norm(upper), fore / np.linalg.norm(fore)
        bend = (upper + fore) / np.linalg.norm(upper + fore)
        top = ramp((p - at["Arm" + k]) @ upper, -0.035, 0.03)
        elbow = ramp((p - at["Fore" + k]) @ bend, -0.022, 0.022)
        wrist = ramp((p - at["Hand" + k]) @ fore, -0.012, 0.012)
        put(mask, "Chest", 1 - top), put(mask, "Arm" + k, top * (1 - elbow)), put(mask, "Fore" + k, top * elbow * (1 - wrist)), put(mask, "Hand" + k, top * elbow * wrist)
    for n, k in ((LEG_L, "L"), (LEG_R, "R")):
        mask = region == n
        top = 1 - ramp(z, at["Thigh" + k][2] - 0.07, at["Thigh" + k][2])
        knee = 1 - ramp(z, at["Shin" + k][2] - 0.03, at["Shin" + k][2] + 0.03)
        ankle = 1 - ramp(z, at["Foot" + k][2] - 0.015, at["Foot" + k][2] + 0.02)
        put(mask, "Hips", 1 - top), put(mask, "Thigh" + k, top * (1 - knee)), put(mask, "Shin" + k, top * knee * (1 - ankle)), put(mask, "Foot" + k, top * knee * ankle)
    coat = region == COAT
    # 뒤를 0으로 재어 옆자락으로 넘어가는 정도.
    around = np.degrees(np.arctan2(p[:, 0] - at["Hips"][0], -(p[:, 1] - at["Hips"][1])))
    top, tip = 1 - ramp(z, figure["waist"] - 0.11, figure["waist"]), 1 - ramp(z, -0.19, -0.03)
    left, right = 1 - ramp(around, -75, -25), ramp(around, 25, 75)
    put(coat, "Hips", 1 - top)
    for k, share in (("B", 1 - left - right), ("L", left), ("R", right)):
        put(coat, "Coat" + k + "1", top * share * (1 - tip)), put(coat, "Coat" + k + "2", top * share * tip)

    def spread(value, e, keep, times):
        count = np.maximum(np.bincount(e.ravel(), minlength=len(p)), 1)
        for _ in range(times):
            total = np.zeros_like(value)
            np.add.at(total, e[:, 0], value[e[:, 1]])
            np.add.at(total, e[:, 1], value[e[:, 0]])
            value = np.where(keep[:, None], value, total / count[:, None])
        return value
    # 머리카락과 옷깃은 높이로 나눌 수 없다. 확실한 곳을 정해 두고 면을 따라 번지게 하면 이어진 쪽을 따른다.
    e = edges(o)
    low, high = figure["neck"]
    head = (z > low) * 0.5 + (z > high) * 0.5
    head = spread(head[:, None], e, (z > high) | (z < low - 0.02), 400)[:, 0]
    head = ramp(head, 0.25, 0.75) * body
    w *= (1 - head)[:, None]
    w[:, names.index("Head")] += head
    # 외투와 다리는 떨어져 있어야 하므로 그 사이로는 섞지 않는다.
    leg = np.isin(region, (LEG_L, LEG_R))
    e = e[~((coat[e[:, 0]] & leg[e[:, 1]]) | (leg[e[:, 0]] & coat[e[:, 1]]))]
    w = spread(w, e, np.bincount(e.ravel(), minlength=len(p)) == 0, 6)
    # 어깨는 안감과 겉감이 겹쳐 있다. 가까운 점끼리 함께 움직여야 안감이 비치지 않는다.
    for k in "LR":
        shoulder = at["Arm" + k] + (at["Fore" + k] - at["Arm" + k]) * 0.25
        mask = np.nonzero((np.linalg.norm(p - shoulder, axis=1) < 0.085) & (head == 0))[0]
        tree = KDTree(len(mask))
        for i in mask:
            tree.insert(p[i], int(i))
        tree.balance()
        w[mask] = np.array([w[[n for _, n, _ in tree.find_range(p[i], 0.02)]].mean(0) for i in mask])
    w[w < np.sort(w, 1)[:, -4][:, None]] = 0
    w[w < 0.02] = 0
    w /= w.sum(1, keepdims=True)
    o.vertex_groups.clear()
    for k, name in enumerate(names):
        group = o.vertex_groups.new(name=name)
        for i in np.nonzero(w[:, k])[0]:
            group.add([int(i)], float(w[i, k]), "REPLACE")
    return head


def part(o, region):
    """다리에 붙은 외투를 가른다. 가르지 않으면 걸을 때 거미줄처럼 늘어난다."""
    mesh = bmesh.new()
    mesh.from_mesh(o.data)
    leg = np.isin(region, (LEG_L, LEG_R))
    cross = [f for f in mesh.faces if any(region[v.index] == COAT for v in f.verts) and any(leg[v.index] for v in f.verts)]
    bmesh.ops.delete(mesh, geom=cross, context="FACES")
    mesh.to_mesh(o.data)
    mesh.free()
    # 가르고 남은 부스러기를 치운다.
    label = islands(len(o.data.vertices), edges(o))
    drop(o, np.bincount(label, minlength=len(label))[label] < 40)
    return len(cross)


def curl(o, figure, amount):
    """펴고 있는 오른손의 손가락을 말아 자루를 쥔다. 손마디를 지난 만큼 손바닥 쪽으로 감는다."""
    p, hand, fore = points(o), np.array(figure["at"]["HandR"]), np.array(figure["at"]["ForeR"])
    way = (hand - fore) / np.linalg.norm(hand - fore)
    inward = np.array((-1.0, 0, 0)) + way * way[0]
    inward /= np.linalg.norm(inward)
    q = p - hand
    along, deep = q @ way, q @ inward
    knuckle, radius = 0.040, 0.020
    group = o.vertex_groups["HandR"].index
    near = np.array([any(g.group == group and g.weight > 0.5 for g in v.groups) for v in o.data.vertices]) & (along > knuckle)
    angle = np.clip((along - knuckle) / radius, 0, amount)
    rest, lift = np.maximum(along - knuckle - angle * radius, 0), radius - deep
    x = knuckle + np.sin(angle) * lift + np.cos(angle) * rest
    y = radius - np.cos(angle) * lift + np.sin(angle) * rest
    p[near] += ((x - along)[:, None] * way + (y - deep)[:, None] * inward)[near]
    o.data.vertices.foreach_set("co", p.astype(np.float32).ravel())
    o.data.update()


def shorten(o, figure):
    """받은 모형은 다리가 키의 6할이라 길다. 엉덩이에서 발목까지를 외투 자락과 함께 줄인다. 발과, 그 높이까지 내려온 팔은 그대로 둔다."""
    top, ankle = figure["at"]["ThighR"][2], (figure["at"]["FootR"][2] + figure["at"]["FootL"][2]) / 2
    rise = lambda z: (top - np.clip(z, ankle, top)) * (1 - LEG)
    names = [g.name for g in o.vertex_groups]
    arm = np.array([sum(g.weight for g in v.groups if names[g.group][:-1] in ("Arm", "Fore", "Hand")) for v in o.data.vertices])
    p = points(o)
    p[:, 2] += rise(p[:, 2]) * (1 - np.clip(arm, 0, 1))
    o.data.vertices.foreach_set("co", p.astype(np.float32).ravel())
    o.data.update()
    arms = ("Arm", "Fore", "Hand")
    at = {n: (x, y, z + (0 if n[:-1] in arms else float(rise(z)))) for n, (x, y, z) in figure["at"].items()}
    return figure | {"at": at, "sole": -0.5 + float(rise(ankle))}


def blade():
    """왼쪽 허리에 찬 칼집. 받은 모형의 칼은 손에 붙어 있어 비슷하게 새로 짓는다. 칼은 뽑아야 하므로 게임이 따로 그린다."""
    hollow, brass, sheath = (0.002, 0.002, 0.002), (0.40, 0.26, 0.09), (0.022, 0.020, 0.024)
    # (칼자루 끝에서 잰 거리, 폭, 두께, 색). 칼집 속에서 시작해 입을 돌아 겉으로 나온다. 칼은 이 속보다 가늘다.
    rows = [(0.205, 0.0108, 0.0068, hollow), (0.1735, 0.0108, 0.0068, hollow), (0.1715, 0.0112, 0.0072, brass), (0.1715, 0.0135, 0.0100, brass), (0.185, 0.0130, 0.0095, brass)]
    rows += [(0.1855 + i * 0.045, 0.0125, 0.0085, sheath) for i in range(10)]
    rows += [(0.591, 0.0132, 0.0092, brass), (0.625, 0.012, 0.008, brass), (0.632, 0.004, 0.003, brass)]
    colors = [hollow, brass, sheath]
    mesh, turns, loops = bmesh.new(), 12, []
    for d, w, t, _ in rows:
        # 날은 끝으로 갈수록 위로 휜다.
        rise = 0.16 * (d - 0.17) ** 2
        loops.append([mesh.verts.new((t * math.cos(a), -d, w * math.sin(a) + rise)) for a in (math.tau * i / turns for i in range(turns))])
    skins = [([a[i], a[(i + 1) % turns], b[(i + 1) % turns], b[i]], row) for a, b, row in zip(loops, loops[1:], rows[1:]) for i in range(turns)]
    for corners, row in skins + [(loops[0], rows[0]), (loops[-1][::-1], rows[-1])]:
        mesh.faces.new(corners).material_index = colors.index(row[3])
    bmesh.ops.recalc_face_normals(mesh, faces=mesh.faces)
    data = bpy.data.meshes.new("Blade")
    mesh.to_mesh(data)
    mesh.free()
    # 입이 앞으로 나오고 끝이 뒤로 처진다. `anim.rs`의 `SCABBARD`도 같은 자리다.
    data.transform(Matrix.Translation((-0.098, 0.20, 0.175)) @ Matrix.Rotation(math.radians(8), 4, "Z") @ Matrix.Rotation(math.radians(24), 4, "X"))
    o = bpy.data.objects.new("Blade", data)
    bpy.context.scene.collection.objects.link(o)
    for color in colors:
        material = bpy.data.materials.new("Blade")
        material.use_nodes = True
        next(n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"].default_value = (*color, 1)
        data.materials.append(material)
    modify(o, "TRIANGULATE")
    o.vertex_groups.new(name="Hips").add(range(len(data.vertices)), 1.0, "REPLACE")
    only(o)
    bpy.ops.object.shade_smooth()
    return o


# ---- 동작. 한 장면은 (엉덩이가 옮긴 만큼, {뼈: 부모에 대한 회전})이고, 회전은 곧게 편 자세에서 잰다.

SOURCE = {"Hips": ("DEF-hips", "pelvis"), "Spine": ("DEF-spine.002", "spine_02"), "Chest": ("DEF-spine.003", "spine_03"), "Head": ("DEF-head", "Head")}
for K in "LR":
    for ours, first, second in (("Arm", "upper_arm", "upperarm"), ("Fore", "forearm", "lowerarm"), ("Hand", "hand", "hand"),
                                ("Thigh", "thigh", "thigh"), ("Shin", "shin", "calf"), ("Foot", "foot", "foot")):
        SOURCE[ours + K] = (f"DEF-{first}.{K}", f"{second}_{K.lower()}")
PACKS = ["quaternius-ual1/files/Animation Library[Standard]/Godot/AnimationLibrary_Godot_Standard.glb", "quaternius-ual2/files/Universal Animation Library 2 [Standard]/Unreal-Godot/UAL2_Standard.glb"]
# 게임에서 쓰는 이름: (묶음 번호, 원래 이름, 앞에서부터 쓸 장면 수. 0이면 끝까지)
CLIPS = {
    "Idle": (0, "Idle_Loop", 0), "Walk": (0, "Walk_Loop", 0), "Jog": (0, "Jog_Fwd_Loop", 0), "Sprint": (0, "Sprint_Loop", 0),
    "Air": (0, "Jump_Loop", 0), "Land": (0, "Jump_Land", 0), "Tuck": (1, "NinjaJump_Idle_Loop", 0), "Throw": (1, "OverhandThrow", 0),
    "Rise": (1, "Sword_Regular_A", 0), "Back": (1, "Sword_Regular_B", 0), "Whirl": (1, "Sword_Regular_C", 27), "Chop": (0, "Sword_Attack", 20), "Hook": (1, "Melee_Hook", 11),
    "Guard": (0, "Sword_Idle", 0), "Struck": (1, "Hit_Knockback", 9), "Skid": (1, "Shield_Dash_RM", 6), "Spring": (1, "NinjaJump_Start", 8),
}
OWN_CLIPS = {
    # 검사는 이기면 팔짱을 끼고, 마법사는 걸음부터 격식을 차린다.
    "one": {"Dance": (1, "Idle_FoldArms_Loop", 0)},
    "two": {"Walk": (0, "Walk_Formal_Loop", 0)},
}


class Body:
    """곧게 편 자세를 기준으로 관절의 자리를 구하고 팔을 뻗는다."""

    def __init__(self, bones, bind):
        self.bones = bones
        self.off = {n: bones[n] if parent is None else bind[parent].inverted() @ (bones[n] - bones[parent]) for n, parent in PARENT.items()}

    def world(self, frame):
        hips, turns = frame
        at, turn = {}, {}
        for n, parent in PARENT.items():
            q = turns.get(n, Quaternion())
            turn[n] = turn[parent] @ q if parent else q.copy()
            at[n] = at[parent] + turn[parent] @ self.off[n] if parent else self.off[n] + hips
        return at, turn

    def reach(self, frame, k, base, to, fingers, palm, elbow):
        """손목을 뼈 base에서 to만큼 떨어진 곳에 두고, 손끝과 손바닥과 팔꿈치가 향하는 쪽을 정한다. 방향은 모두 base가 돌면 함께 돈다."""
        s = 1 if k == "R" else -1
        at, turn = self.world(frame)
        to, fingers, palm, elbow = (turn[base] @ Vector(v) for v in (to, fingers, palm, elbow))
        upper, lower = self.off["Fore" + k].length, self.off["Hand" + k].length
        way = at[base] + to - at["Arm" + k]
        far = min(max(way.length, 0.05), (upper + lower) * 0.995)
        way.normalize()
        out = (elbow - way * elbow.dot(way)).normalized()
        along = (upper * upper + far * far - lower * lower) / (2 * upper * far)
        bend = way * along + out * math.sqrt(max(0, 1 - along * along))
        arm = (X * s).rotation_difference(bend)
        fore = (X * s).rotation_difference((way * far - bend * upper).normalized())
        # 편 자세의 손은 손끝이 바깥을, 손바닥이 아래를 본다.
        x = fingers.normalized() * s
        z = -(palm - x * palm.dot(x)).normalized()
        hand = Matrix((x, z.cross(x), z)).transposed().to_quaternion()
        frame[1]["Arm" + k] = turn["Chest"].inverted() @ arm
        frame[1]["Fore" + k] = arm.inverted() @ fore
        frame[1]["Hand" + k] = fore.inverted() @ hand


def about(axis, degrees):
    return Quaternion(axis, math.radians(degrees))


def lean(frame, bone, axis, degrees):
    frame[1][bone] = about(axis, degrees) @ frame[1].get(bone, Quaternion())


def clone(frame):
    return frame[0].copy(), {k: q.copy() for k, q in frame[1].items()}


def record(rig, name, frames, bind):
    rig.animation_data_create()
    rig.animation_data.action = bpy.data.actions.new(name)
    rig.animation_data.action.use_fake_user = True
    last = {}
    for f, (hips, turns) in enumerate(frames):
        for bone in rig.pose.bones:
            parent = bind[PARENT[bone.name]] if PARENT[bone.name] else Quaternion()
            q = bind[bone.name].inverted() @ parent @ turns.get(bone.name, Quaternion())
            if bone.name in last and last[bone.name].dot(q) < 0:
                q = -q
            last[bone.name] = q
            bone.rotation_quaternion = q
            bone.keyframe_insert("rotation_quaternion", frame=f)
        rig.pose.bones["Hips"].location = hips
        rig.pose.bones["Hips"].keyframe_insert("location", frame=f)


def retarget(assets, pack, wanted, body):
    # 게임의 장면 번호는 묶음을 1초에 30장으로 읽은 것이다.
    bpy.context.scene.render.fps = FPS
    before, actions = set(bpy.data.objects), set(bpy.data.actions)
    bpy.ops.import_scene.gltf(filepath=os.path.join(assets, PACKS[pack]))
    added = [o for o in bpy.data.objects if o not in before]
    source = next(o for o in added if o.type == "ARMATURE")
    clips = {a.name.split(".")[0]: a for a in bpy.data.actions if a not in actions}
    source.animation_data_create()
    for track in list(source.animation_data.nla_tracks):
        source.animation_data.nla_tracks.remove(track)
    # 묶음은 -y를, 우리 모형은 +y를 본다.
    flip = Quaternion(Z, math.pi)
    world = source.matrix_world.to_quaternion()
    names = {ours: pair[pack] for ours, pair in SOURCE.items()}
    rest = {n: (world @ source.data.bones[n].matrix_local.to_quaternion()).inverted() for n in names.values()}
    hip = names["Hips"]
    rest_hip = source.matrix_world @ source.data.bones[hip].head_local
    scale = 0.97 * (body.bones["Hips"].z + 0.5) / rest_hip.z
    out = {}
    for ours, (number, name, cut) in wanted.items():
        if number != pack:
            continue
        source.animation_data.action = clips[name]
        if clips[name].slots:
            source.animation_data.action_slot = clips[name].slots[0]
        start, end = (round(f) for f in clips[name].frame_range)
        frames = []
        for f in range(start, min(end, start + cut if cut else end) + 1):
            bpy.context.scene.frame_set(f)
            full = {bone: flip @ (world @ source.pose.bones[n].matrix.to_quaternion() @ rest[n]) @ flip.inverted() for bone, n in names.items()}
            # 외투가 두꺼우므로 팔을 조금 벌린다.
            for s, k in ((-1, "L"), (1, "R")):
                for piece in ("Arm", "Fore", "Hand"):
                    full[piece + k] = about(Y, -5 * s) @ full[piece + k]
            full["Head"] = full["Head"].slerp(Quaternion(), 0.25)
            turns = {b: full[PARENT[b]].inverted() @ q if PARENT[b] else q for b, q in full.items()}
            moved = flip @ (source.matrix_world @ source.pose.bones[hip].head - rest_hip) * scale
            frames.append((Vector((moved.x, 0, moved.z)), turns))
        out[ours] = frames
    for o in added:
        bpy.data.objects.remove(o)
    for a in list(bpy.data.actions):
        if a not in actions:
            bpy.data.actions.remove(a)
    return out


def both(turns):
    return {bone + k: (x, y * s, z * s) for bone, (x, y, z) in turns.items() for k, s in (("R", 1), ("L", -1))}


# 직접 만든 자세(도). x축은 +면 팔다리를 앞으로, y축은 +면 오른팔을 내리고, z축은 +면 오른팔을 앞으로 돌린다.
OWN = {
    "Glide": {"Head": (30, 0, 0), **both({"Arm": (0, -12, 0), "Thigh": (-14, -12, 0), "Shin": (-10, 0, 0), "Foot": (-45, 0, 0)})},
    "Hang": {"Head": (12, 0, 0), "ThighL": (22, 4, 0), "ShinL": (-45, 0, 0), "ThighR": (-12, -4, 0), "ShinR": (-25, 0, 0), **both({"Arm": (0, -66, 0), "Fore": (0, -20, 0)})},
    "Curl": {"Spine": (-22, 0, 0), "Chest": (-22, 0, 0), "Head": (-22, 0, 0),
             **both({"Arm": (0, 48, 55), "Fore": (0, 0, 70), "Thigh": (95, -3, 0), "Shin": (-105, 0, 0), "Foot": (20, 0, 0)})},
}


def held(turns):
    return Vector(), {bone: about(Z, z) @ about(Y, y) @ about(X, x) for bone, (x, y, z) in turns.items()}


def swordsman(clips, body):
    """칼을 다뤄 온 사람. 서거나 걸을 때 왼손은 허리의 칼집 입에 있고, 첫 공격은 허리에서 뽑아 베는 발도다."""
    def on_scabbard(frame):
        # 칼집은 엉덩이에 붙어 있으므로 손도 엉덩이를 따라간다. 입 바로 뒤를 바깥에서 감아쥔다.
        body.reach(frame, "L", "Hips", (-0.165, -0.065, 0.040), (0.40, 0.35, -0.85), (0.85, 0.10, 0.45), (-0.7, -0.8, 0.0))
    for frame in clips["Idle"]:
        for bone, axis, degrees in (("Chest", X, 3), ("Head", X, 3), ("Spine", Z, -6), ("Head", Z, 6)):
            lean(frame, bone, axis, degrees)
    for name, low in (("Jog", 7), ("Sprint", 8)):
        for frame in clips[name]:
            lean(frame, "Spine", X, -low), lean(frame, "Head", X, low)
    for name in ("Idle", "Walk", "Jog", "Sprint"):
        for frame in clips[name]:
            on_scabbard(frame)
    # 발도. 6장까지 허리를 틀어 왼쪽 허리에 감고, 7.7장에 앞을 가른 뒤 오른쪽 위로 빠진다.
    keys = [  # 장면, 허리를 튼 각, 숙인 각, 가슴에서 손목까지, 칼끝이 향하는 쪽
        (0, 30, -12, (-0.06, 0.20, -0.10), (0.13, -0.9, -0.4)),
        (6, 52, -20, (-0.14, 0.42, 0.05), (-0.25, -0.9, -0.3)),
        (7, 22, -16, (0.04, 0.40, 0.05), (-0.93, 0.15, 0.0)),
        (8, -14, -13, (0.24, 0.34, 0.09), (-0.05, 0.99, 0.08)),
        (9, -38, -9, (0.36, 0.16, 0.14), (0.45, 0.88, 0.16)),
        (11, -50, -6, (0.37, 0.02, 0.19), (0.68, 0.70, 0.24)),
    ]
    clips["Hook"] = []
    for f in range(12):
        n = max(i for i, key in enumerate(keys) if key[0] <= f)
        a, b = keys[n], keys[min(n + 1, len(keys) - 1)]
        t = (f - a[0]) / max(b[0] - a[0], 1)
        t = t * t * (3 - 2 * t)
        twist, bow = a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t
        frame = clone(clips["Guard"][0])
        frame[1]["Spine"] = about(Z, twist * 0.55) @ about(X, bow)
        frame[1]["Chest"] = about(Z, twist * 0.45) @ about(X, bow * 0.4)
        frame[1]["Head"] = about(Z, -twist * 0.75) @ about(X, -bow * 0.8)
        # 손목과 칼은 몸이 선 자리를 기준으로 정했으므로 가슴의 회전을 되돌린다.
        still = body.world(frame)[1]["Chest"].inverted()
        tip = Vector(a[4]).lerp(Vector(b[4]), t).normalized()
        fingers = Vector((tip.y, -tip.x, 0)).normalized()
        body.reach(frame, "R", "Chest", still @ Vector(a[3]).lerp(Vector(b[3]), t), still @ fingers, still @ tip.cross(fingers), still @ Vector((0.6, -0.4, -0.7)))
        on_scabbard(frame)
        clips["Hook"].append(frame)


def lady(clips, body):
    """지팡이를 짚는 마법사. 허리에 손을 얹고 서고, 엉덩이로 걸으며, 지팡이 머리로 겨누고, 이기면 모자를 쥐고 인사한다."""
    def on_hip(frame):
        body.reach(frame, "L", "Hips", (-0.150, 0.005, 0.065), (0.55, 0.60, -0.55), (0.85, -0.45, 0.2), (-1.0, -0.35, 0.1))

    def put(frame, k, at, fingers, palm, elbow):
        """`Body.reach`와 같지만 자리와 방향이 몸이 돌아도 그대로다."""
        where, turn = body.world(frame)
        still = turn["Chest"].inverted()
        body.reach(frame, k, "Chest", still @ (Vector(at) - where["Chest"]), *(still @ Vector(v) for v in (fingers, palm, elbow)))

    def staff(frame, grip, tip, fingers, elbow=(0.6, -0.5, -0.7), left=None):
        """지팡이의 쥐는 자리를 grip에 두고 머리를 tip으로 향한다. left는 그 밑을 함께 쥐는 왼손의 손끝이다."""
        grip, tip = Vector(grip), Vector(tip).normalized()
        for k, down, way, side in [("R", 0, fingers, 1)] + ([("L", 0.16, left, -1)] if left else []):
            way = Vector(way)
            way = (way - tip * way.dot(tip)).normalized()
            put(frame, k, grip - tip * down - way * 0.06, way, tip.cross(way) * side, (elbow[0] * side, *elbow[1:]))

    def carry(frame, ahead):
        """몸 오른쪽에 들고 다닌다. ahead만큼 머리를 앞으로 눕힌다."""
        hip = body.world(frame)[0]["Hips"]
        swing = (frame[1]["ThighL"] @ -Z).y - (frame[1]["ThighR"] @ -Z).y
        staff(frame, hip + Vector((0.27, 0.06 + 0.07 * swing, 0.09 + max(0, 0.30 - hip.z))), (0.12, ahead, 1.0), (-0.35, 0.8, -0.3))

    def shift(frame, roll, twist):
        """엉덩이를 기울이고 튼다. 다리와 등은 있던 쪽을 지킨다."""
        turn = about(Y, roll) @ about(Z, twist)
        for bone in ("ThighL", "ThighR", "Spine"):
            frame[1][bone] = turn.inverted() @ frame[1][bone]
        frame[1]["Hips"] = frame[1]["Hips"] @ turn
    for i, frame in enumerate(clips["Idle"]):
        shift(frame, 6 + 0.8 * math.sin(i / (len(clips["Idle"]) - 1) * math.tau), 0)
        lean(frame, "Chest", Y, 4), lean(frame, "Head", Y, 3)
        on_hip(frame)
        # 발치에 세워 짚는다.
        staff(frame, (0.25, 0.10, 0.10), (0.02, 0.03, 1.0), (-0.2, 0.9, 0.0))
    for frame in clips["Walk"]:
        # 앞으로 나간 다리 쪽으로 엉덩이를 틀고, 버티는 다리 쪽을 올린다.
        ahead = (frame[1]["ThighR"] @ -Z).y - (frame[1]["ThighL"] @ -Z).y
        shift(frame, max(-4, min(4, ahead * 5)), max(-8, min(8, ahead * 9)))
        lean(frame, "ThighR", Y, 3), lean(frame, "ThighL", Y, -3)
    for name, ahead in (("Walk", 0.12), ("Jog", 0.55), ("Sprint", 0.8), ("Air", 0.5), ("Tuck", 0.5), ("Land", 0.2), ("Spring", 0.5), ("Skid", 0.5)):
        for frame in clips[name]:
            carry(frame, ahead)
    for frame in clips["Guard"]:
        lean(frame, "Spine", Z, -10), lean(frame, "Head", Z, 8)
        # 검객처럼 넓게 딛지 않고 곧게 선다.
        for bone in ("ThighL", "ThighR", "ShinL", "ShinR", "FootL", "FootR"):
            frame[1][bone] = frame[1][bone].slerp(clips["Idle"][0][1][bone], 0.55)
        chest = body.world(frame)[0]["Chest"]
        staff(frame, chest + Vector((0.22, 0.22, -0.10)), (-0.18, 0.75, 0.75), (-0.5, 0.6, -0.5))
        put(frame, "L", chest + Vector((-0.13, 0.27, 0.0)), (-0.1, 0.5, 0.85), (0.1, 0.9, -0.4), (-0.8, -0.2, -0.7))

    def cast(name, keys):
        """장면마다 (번호, 허리를 튼 각, 숙인 각, 무릎을 굽힌 각, 가슴에서 쥔 자리까지, 머리가 향하는 쪽, 오른손 손끝, 왼손)을 적은 주문. 왼손은 함께 쥐면 손끝, 아니면 (자리, 손끝, 손바닥)이다."""
        clips[name] = []
        for f in range(keys[-1][0] + 1):
            n = max(i for i, key in enumerate(keys) if key[0] <= f)
            a, b = keys[n], keys[min(n + 1, len(keys) - 1)]
            t = (f - a[0]) / max(b[0] - a[0], 1)
            t = t * t * (3 - 2 * t)
            twist, bow, knee = (a[i] + (b[i] - a[i]) * t for i in (1, 2, 3))
            at, tip, fingers = (Vector(a[i]).lerp(Vector(b[i]), t) for i in (4, 5, 6))
            frame = clone(clips["Guard"][0])
            frame[1]["Spine"] = about(Z, twist * 0.55) @ about(X, bow)
            frame[1]["Chest"] = about(Z, twist * 0.45) @ about(X, bow * 0.4)
            frame[1]["Head"] = about(Z, -twist * 0.75) @ about(X, -bow * 0.8)
            for k in "LR":
                lean(frame, "Thigh" + k, X, knee), lean(frame, "Shin" + k, X, -2 * knee), lean(frame, "Foot" + k, X, knee)
            chest = body.world(frame)[0]["Chest"]
            if isinstance(a[7][0], tuple):
                to, way, palm = (Vector(p).lerp(Vector(q), t) for p, q in zip(a[7], b[7]))
                staff(frame, chest + at, tip, fingers)
                put(frame, "L", chest + to, way, palm, (-0.8, -0.4, -0.5))
            else:
                staff(frame, chest + at, tip, fingers, left=Vector(a[7]).lerp(Vector(b[7]), t))
            clips[name].append(frame)
    aim, open_, back = ((-0.10, 0.30, 0.10), (-0.1, 0.5, 0.85), (0.1, 0.9, -0.4)), ((-0.36, 0.06, 0.12), (-0.9, 0.2, 0.3), (0.0, 0.9, -0.3)), ((-0.30, -0.16, 0.0), (-0.7, -0.5, -0.2), (0.0, 0.3, -0.9))
    # 6장까지 감고, 8장에 주문이 떠난다.
    # 왼 손바닥으로 겨누고 지팡이 머리를 내지른다.
    cast("Rise", [(0, -12, -4, 0, (0.24, 0.18, -0.08), (-0.18, 0.75, 0.6), (-0.4, 0.5, -0.7), aim), (6, -38, 5, 8, (0.26, -0.04, -0.02), (-0.16, 0.85, 0.45), (-0.4, 0.5, -0.7), aim),
                  (8, 26, -14, 14, (0.21, 0.36, 0.04), (-0.18, 0.95, 0.28), (-0.4, 0.4, -0.8), open_), (12, 32, -15, 15, (0.21, 0.38, 0.05), (-0.16, 0.95, 0.32), (-0.4, 0.4, -0.8), back)])
    # 왼쪽에서 오른쪽으로 넓게 쓸어 호를 긋는다.
    cast("Back", [(0, 10, -4, 0, (0.16, 0.24, 0.0), (-0.5, 0.75, 0.4), (0.3, 0.7, -0.5), back), (6, 46, -4, 6, (-0.02, 0.26, 0.10), (-0.95, 0.25, 0.25), (0.25, 0.95, 0.0), back),
                  (8, -4, -8, 10, (0.20, 0.36, 0.08), (0.05, 0.98, 0.18), (0.9, -0.1, -0.2), open_), (12, -44, -4, 6, (0.36, 0.14, 0.10), (0.60, 0.72, 0.33), (0.75, -0.6, 0.0), open_)])
    # 머리 위로 돌린 지팡이로 앞을 가리킨다. 온몸은 게임이 한 바퀴 돌린다.
    cast("Hook", [(0, -10, 0, 0, (0.24, 0.14, 0.12), (0.3, 0.3, 0.9), (0.2, 0.9, -0.2), open_), (6, -30, 6, 0, (0.24, -0.02, 0.36), (0.6, -0.7, 0.4), (0.3, 0.3, 0.9), open_),
                  (8, 10, -6, 6, (0.20, 0.32, 0.22), (-0.05, 0.95, 0.30), (0.4, 0.3, 0.85), open_), (12, 4, 2, -2, (0.27, 0.22, 0.22), (0.12, 0.10, 1.0), (-0.3, 0.9, 0.0), open_)])
    # 두 손으로 치켜든 지팡이의 발로 앞의 땅을 찧는다.
    cast("Chop", [(0, 0, -4, 0, (0.14, 0.26, 0.05), (0.0, 0.2, 1.0), (-0.7, 0.6, 0.0), (0.7, 0.6, 0.0)), (6, 0, 10, -4, (0.08, 0.20, 0.36), (0.0, -0.15, 1.0), (-0.7, 0.6, 0.0), (0.7, 0.6, 0.0)),
                  (8, 0, -9, 8, (0.06, 0.36, 0.12), (0.0, 0.50, 1.0), (-0.7, 0.6, 0.0), (0.7, 0.6, 0.0)), (12, 0, -18, 26, (0.05, 0.35, -0.235), (-0.05, -0.22, 1.0), (-0.7, 0.6, 0.0), (0.7, 0.6, 0.0))])
    clips["Dance"] = []
    for i in range(91):
        t = i / 90
        up, bow = float(ramp(t, 0.02, 0.16) * (1 - ramp(t, 0.34, 0.48))), float(ramp(t, 0.42, 0.58) * (1 - ramp(t, 0.80, 0.97)))
        frame = clone(clips["Idle"][0])
        for bone, degrees in (("Spine", -18), ("Chest", -14), ("Head", -8), ("ThighL", 22), ("ShinL", -36), ("FootL", 14), ("ThighR", -16), ("ShinR", -22), ("FootR", 10)):
            lean(frame, bone, X, degrees * bow)
        for bone, degrees in (("Spine", 6), ("Chest", 8), ("Head", 10)):
            lean(frame, bone, X, degrees * up)
        frame[0].z -= 0.05 * bow
        posed = clone(frame)
        chest = body.world(frame)[0]["Chest"]
        # 지팡이를 치켜들어 원을 그린 뒤, 옆에 짚고 왼손으로 챙을 쥔다.
        spin = math.tau * float(ramp(t, 0.08, 0.42))
        if up > bow:
            staff(posed, chest + Vector((0.24 + 0.03 * math.sin(spin), 0.10, 0.38)), (0.35 + 0.4 * math.sin(spin), 0.4 * math.cos(spin), 1.0), (-0.2, 0.7, 0.5))
            put(posed, "L", chest + Vector((-0.34, 0.08, 0.14)), (-0.9, 0.2, 0.4), (0.0, 0.8, 0.5), (-0.6, -0.4, -0.7))
        else:
            staff(posed, Vector((0.27, 0.14, body.bones["Hips"].z - 0.096)), (0.10, 0.03, 1.0), (-0.2, 0.9, 0.0))
            body.reach(posed, "L", "Head", (-0.17, 0.08, 0.10), (0.3, 0.5, 0.8), (0.9, 0.0, -0.4), (-0.9, 0.2, -0.4))
        for bone, q in posed[1].items():
            frame[1][bone] = frame[1][bone].slerp(q, max(up, bow))
        clips["Dance"].append(frame)


# ---- 만들기

def export(out, objects, **settings):
    only(*objects)
    bpy.ops.export_scene.gltf(filepath=out, use_selection=True, export_format="GLB", export_yup=True, export_materials="EXPORT", export_image_format="JPEG", export_jpeg_quality=93, **settings)


def hero(who, source, assets, out):
    figure = FIGURES[who]
    high = bring(source)
    if who == "one":
        disarm(high)
    restyle(who, high)
    low = copy(high)
    slim(low, 40000)
    region = regions(low, figure)
    head = weigh(low, figure, region)
    images = unwrap(low, figure["mesh"], head[np.array([f.vertices for f in low.data.polygons])].mean(1) > 0.5)
    bake(high, low, images, who=who)
    cut = part(low, region)
    smooth(low, high)
    if who == "two":
        curl(low, figure, 2.9)
    figure = shorten(low, figure)
    only(low, adorn(who, low), *([blade()] if who == "one" else []))
    bpy.ops.object.join()
    low.name = low.data.name = figure["mesh"]
    for other in list(bpy.data.objects):
        if other != low:
            bpy.data.objects.remove(other)
    # 두 다리를 곧게 폈을 때 발바닥이 -0.5에 오게 올린다.
    size, at = figure["size"], {n: Vector(p) for n, p in figure["at"].items()}
    tall = [at["Hips"].z - at["Thigh" + k].z + (at["Shin" + k] - at["Thigh" + k]).length + (at["Foot" + k] - at["Shin" + k]).length + at["Foot" + k].z - figure["sole"] for k in "LR"]
    centre = Vector((-at["Hips"].x, -at["Hips"].y, sum(tall) / 2 - at["Hips"].z)) * size - Z * 0.5
    low.data.transform(Matrix.Translation(centre) @ Matrix.Scale(size, 4))
    bones, bind = {n: at[n] * size + centre for n in PARENT}, stance(figure)
    grown = Matrix.Translation(Z * -0.5) @ Matrix.Scale(GROW, 4) @ Matrix.Translation(Z * 0.5)
    low.data.transform(grown)
    rig = skeleton({n: grown @ p for n, p in bones.items()}, bind)
    low.parent = rig
    low.modifiers.new("Skeleton", "ARMATURE").object = rig
    body, clips = Body(bones, bind), {}
    for pack in range(2):
        clips |= retarget(assets, pack, CLIPS | OWN_CLIPS[who], body)
    clips |= {name: [held(turns), held(turns)] for name, turns in OWN.items()}
    {"one": swordsman, "two": lady}[who](clips, body)
    for name, frames in clips.items():
        record(rig, name, [(moved * GROW, turns) for moved, turns in frames], bind)
    export(out, [low, rig], export_animations=True, export_animation_mode="ACTIONS", export_force_sampling=True, export_optimize_animation_size=True)
    return {"triangles": len(low.data.polygons), "cut": cut, "regions": np.bincount(region, minlength=6).tolist(), "clips": {n: len(f) - 1 for n, f in clips.items()}}


def base(name, source, out, count=40000):
    """보스로 쓸 바탕. 뼈대 없이 줄이고 굽기만 한다."""
    high = bring(source)
    low = copy(high)
    slim(low, count)
    z = points(low)[np.array([f.vertices for f in low.data.polygons])][..., 2].mean(1)
    bake(high, low, unwrap(low, name, z > 0.34))
    smooth(low, high)
    low.name = low.data.name = name
    export(out, [low], export_animations=False)
    return {"triangles": len(low.data.polygons)}
