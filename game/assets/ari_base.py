"""아리 공주의 바탕 모형을 게임에 맞게 줄이고 뼈대를 심어 ari_base.blend로 담는다. ari.py가 그것을 읽는다.

원본은 inessato93의 Long-Haired Princess - Image to 3D - SupaVoxel(CC BY 4.0, 출처는 CREDITS.md)이고 43MB라 저장소에 두지 않는다.
내려받은 waifu168.glb로 다시 만든다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/ari_base.py -- waifu168.glb game/assets/ari_base.blend

원본은 삼각형 131만 개가 한 덩어리다. 색과 자리로 얼굴, 머리카락, 몸을 가르고, 원본의 색을 새 텍스처에 굽는다.
수는 원본의 좌표(앞이 -y, 위가 z, 키 1.9)로 적는다.
"""

import math
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.kdtree import KDTree

source, out = sys.argv[sys.argv.index("--") + 1:]
SCALE, MIDDLE = 2.0, (0.022, -0.19, -0.062)

# 관절. 이름의 R은 공주의 오른쪽이고 원본에서는 -x다.
JOINTS = {
    "Hips": (None, (0.025, -0.19, 0.12)), "Spine": ("Hips", (0.025, -0.24, 0.22)), "Chest": ("Spine", (0.025, -0.22, 0.36)), "Head": ("Chest", (0.025, -0.14, 0.625)),
    "HairB1": ("Head", (0.03, -0.02, 0.72)), "HairB2": ("HairB1", (0.03, 0.05, 0.42)), "HairB3": ("HairB2", (0.03, 0.15, 0.12)),
    "HairR1": ("HairB1", (-0.15, 0.02, 0.45)), "HairR2": ("HairR1", (-0.36, 0.1, 0.12)), "HairL1": ("HairB1", (0.22, 0.02, 0.45)), "HairL2": ("HairL1", (0.4, 0.1, 0.12)),
    "ArmR": ("Chest", (-0.10, -0.135, 0.535)), "ForeR": ("ArmR", (-0.155, -0.112, 0.30)), "HandR": ("ForeR", (-0.280, -0.148, 0.095)),
    "ArmL": ("Chest", (0.155, -0.15, 0.535)), "ForeL": ("ArmL", (0.207, -0.15, 0.30)), "HandL": ("ForeL", (0.307, -0.184, 0.095)),
    "ThighR": ("Hips", (-0.055, -0.2, 0.08)), "ShinR": ("ThighR", (-0.016, -0.235, -0.35)), "FootR": ("ShinR", (0.017, -0.147, -0.70)),
    "ThighL": ("Hips", (0.11, -0.17, 0.08)), "ShinL": ("ThighL", (0.083, -0.08, -0.35)), "FootL": ("ShinL", (0.05, 0.038, -0.70)),
}
# 원본은 고개를 조금 기울이고 돌렸다. 게임의 좌표에서 잰다.
HEAD = Matrix.Rotation(math.radians(7), 4, "Z") @ Matrix.Rotation(math.radians(-7.5), 4, "Y")
TIPS = {"HandR": (-0.337, -0.156, -0.01), "HandL": (0.368, -0.193, -0.01)}
SKIRT = ["Skirt" + n for n in ("F", "FR", "BR", "B", "BL", "FL")]
for i, name in enumerate(SKIRT):
    a = math.tau * i / 6
    JOINTS[name] = "Hips", (0.025 - 0.15 * math.sin(a), -0.19 - 0.13 * math.cos(a), 0.12)
RAINBOW = (0xF2808E, 0xF9AE78, 0xF7DE84, 0x93DBA0, 0x7FC0F0, 0x858CE6, 0xC294EE)


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def linear(c):
    c = np.asarray(c, float)
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def away(p, *line):
    """꺾은선까지의 거리와, 선을 따라간 자리(마디 번호 + 비율)."""
    best, along = np.full(len(p), 9.0), np.zeros(len(p))
    for i, (a, b) in enumerate(zip(line, line[1:])):
        a, b = np.array(a), np.array(b)
        t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
        d = np.linalg.norm(p - a - t[:, None] * (b - a), axis=1)
        along = np.where(d < best, i + t, along)
        best = np.minimum(best, d)
    return best, along


def at(name):
    return JOINTS[name][1]


# ---- 원본을 읽는다 ----
bpy.ops.object.select_all(action="SELECT")
bpy.ops.object.delete()
bpy.ops.import_scene.gltf(filepath=source, merge_vertices=True)
high = next(o for o in bpy.data.objects if o.type == "MESH")
high.data.transform(high.matrix_world)
high.parent, high.matrix_world = None, Matrix()
mesh = high.data
count = len(mesh.vertices)
P = np.empty(count * 3)
mesh.vertices.foreach_get("co", P)
P = P.reshape(-1, 3)
N = np.empty(count * 3)
mesh.vertex_normals.foreach_get("vector", N)
N = N.reshape(-1, 3)
F = np.empty(len(mesh.loops), np.int64)
mesh.loops.foreach_get("vertex_index", F)
uv = np.empty(len(F) * 2)
mesh.uv_layers[0].data.foreach_get("uv", uv)
image = max(bpy.data.images, key=lambda i: i.size[0])
side = image.size[0]
pixels = np.empty(side * side * 4, np.float32)
image.pixels.foreach_get(pixels)
at_pixel = np.clip((uv.reshape(-1, 2) * side).astype(int), 0, side - 1)
C = np.empty((count, 3))
C[F] = pixels.reshape(side, side, 4)[at_pixel[:, 1], at_pixel[:, 0], :3]
F = F.reshape(-1, 3)
edges = np.concatenate([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 0]]])
print("원본", count, len(F))


def spread(x, times):
    """이웃끼리 고르게 편다."""
    a, b = edges.T
    total = np.bincount(a, minlength=count) + np.bincount(b, minlength=count) + 2
    for _ in range(times):
        x = (np.bincount(a, x[b], count) + np.bincount(b, x[a], count) + 2 * x) / total
    return x


# ---- 부위를 가른다 ----
x, y, z = P.T
top, low = C.max(1), C.min(1)
sat = (top - low) / np.maximum(top, 1e-3)
hue = np.degrees(np.arctan2(math.sqrt(3) * (C[:, 1] - C[:, 2]), 2 * C[:, 0] - C[:, 1] - C[:, 2])) % 360
# 눈 밑에 잘못 찍힌 점을 둘레의 살색으로 지운다.
spot = (z > 0.655) & (z < 0.712) & (y < -0.2) & (x > -0.06) & (x < 0.01) & (top < 0.72)
clean = spread(spot * 1.0, 4) > 0.01
tint = np.median(C[(z > 0.67) & (z < 0.70) & (y < -0.22) & (abs(x - 0.04) < 0.09) & ~clean], 0)
canvas = pixels.reshape(side, side, 4)
where = at_pixel[clean[F].ravel()]
for dx in range(-3, 4):
    for dy in range(-3, 4):
        canvas[np.clip(where[:, 1] + dy, 0, side - 1), np.clip(where[:, 0] + dx, 0, side - 1), :3] = tint
image.pixels.foreach_set(canvas.ravel())
image.update()
print("지운 얼룩", spot.sum())
hair = spread(((hue > 27) & (hue < 58) & (sat > 0.3) & (top > 0.35)) * 1.0, 6) > 0.5
# 그늘져 빠진 곳을 메운다.
hair |= (spread(hair * 1.0, 25) > 0.5) & (z > 0.66) & (abs(x - 0.03) > 0.13)
# 몸 앞쪽의 금테와 목걸이는 머리카락이 아니다.
hair &= ~((z < 0.6) & (y < -0.12) & (abs(x - 0.02) < 0.17))
skin = spread((((hue < 27) | (hue > 340)) & (sat > 0.12) & (sat < 0.6) & (top > 0.45)) * 1.0, 6) > 0.5
head = ~hair & (z > 0.61)

# ---- 머리카락을 무지개로 물들인다. 정수리는 분홍, 끝은 보라다 ----
stops = np.array([[(c >> s & 255) / 255 for s in (16, 8, 0)] for c in RAINBOW])
t = np.interp(-z, (-0.95, -0.82, -0.68, -0.45, -0.2, 0.05, 0.36), np.linspace(0, 1, 7))
rain = np.stack([np.interp(t, np.linspace(0, 1, 7), linear(stops[:, i])) for i in range(3)], 1)
mask = np.clip(spread(hair * 1.0, 3) * 1.6 - 0.4, 0, 1)
for name, value in (("Rain", np.concatenate([rain, np.ones((count, 1))], 1)), ("Mask", np.repeat(mask[:, None], 4, 1))):
    mesh.color_attributes.new(name, "FLOAT_COLOR", "POINT").data.foreach_set("color", value.astype(np.float32).ravel())
bright = linear(C[hair]) @ (0.2126, 0.7152, 0.0722)
material = bpy.data.materials.new("Source")
material.use_nodes = True
nodes, link = material.node_tree.nodes, material.node_tree.links.new
nodes.clear()
picture, tone, lift, dye, mix, glow, end = (nodes.new("ShaderNode" + n) for n in ("TexImage", "RGBToBW", "Math", "VectorMath", "Mix", "Emission", "OutputMaterial"))
rainy, masked = nodes.new("ShaderNodeVertexColor"), nodes.new("ShaderNodeVertexColor")
picture.image, rainy.layer_name, masked.layer_name = image, "Rain", "Mask"
lift.operation, lift.inputs[1].default_value = "DIVIDE", float(np.median(bright))
dye.operation, mix.data_type = "SCALE", "RGBA"
link(picture.outputs[0], tone.inputs[0])
link(tone.outputs[0], lift.inputs[0])
link(rainy.outputs[0], dye.inputs[0])
link(lift.outputs[0], dye.inputs["Scale"])
link(masked.outputs[0], mix.inputs[0])
link(picture.outputs[0], mix.inputs[6])
link(dye.outputs[0], mix.inputs[7])
link(mix.outputs[2], glow.inputs[0])
link(glow.outputs[0], end.inputs[0])
mesh.materials.clear()
mesh.materials.append(material)

tree = KDTree(count)
for i, p in enumerate(P.tolist()):
    tree.insert(p, i)
tree.balance()

# ---- 부위마다 떼어 삼각형을 줄이고 원본의 색을 굽는다 ----
scene = bpy.context.scene
scene.render.engine, scene.cycles.samples, scene.cycles.device = "CYCLES", 1, "CPU"
scene.render.bake.use_selected_to_active, scene.render.bake.cage_extrusion, scene.render.bake.margin = True, 0.006, 6


def crumbs(o, least):
    """삼각형이 least개보다 적은 외딴 조각과, 떨어져야 할 부위를 잇는 살을 버린다."""
    m = bmesh.new()
    m.from_mesh(o.data)
    of = {v: kind[tree.find(v.co)[1]] % 5 for v in m.verts}
    bad = [f for f in m.faces if len({of[v] for v in f.verts}) > 1 and max(v.co.z for v in f.verts) < (0.44 if max(of[v] for v in f.verts) > 2 else 0.02)]
    bmesh.ops.delete(m, geom=bad if o.name == "AriBody" else [], context="FACES")
    left = set(m.faces)
    while left:
        island, edge = set(), [left.pop()]
        while edge:
            f = edge.pop()
            island.add(f)
            for e in f.edges:
                for g in e.link_faces:
                    if g in left:
                        left.discard(g)
                        edge.append(g)
        if len(island) < least:
            bmesh.ops.delete(m, geom=list(island), context="FACES")
    m.to_mesh(o.data)
    m.free()


def piece(name, faces, triangles, least):
    used, index = np.unique(F[faces], return_inverse=True)
    m = bpy.data.meshes.new(name)
    m.from_pydata(P[used].tolist(), [], index.reshape(-1, 3).tolist())
    o = bpy.data.objects.new(name, m)
    bpy.context.collection.objects.link(o)
    bpy.ops.object.select_all(action="DESELECT")
    bpy.context.view_layer.objects.active = o
    o.select_set(True)
    fewer = o.modifiers.new("fewer", "DECIMATE")
    fewer.ratio = min(1, triangles / len(m.polygons))
    if name == "AriFace":
        # 표정을 짓는 눈가와 입가는 촘촘히 남긴다.
        x, y, z = P[used].T
        group = o.vertex_groups.new(name="keep")
        for i in np.nonzero((y < -0.2) & (z > 0.63) & (z < 0.8))[0]:
            group.add([int(i)], 0.12, "REPLACE")
        for i in np.nonzero(~((y < -0.2) & (z > 0.63) & (z < 0.8)))[0]:
            group.add([int(i)], 1, "REPLACE")
        fewer.vertex_group = "keep"
    bpy.ops.object.modifier_apply(modifier="fewer")
    o.vertex_groups.clear()
    o.data.validate()
    crumbs(o, least)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(62), island_margin=0.002)
    bpy.ops.object.mode_set(mode="OBJECT")
    o.data.shade_smooth()
    near = np.array([tree.find(v.co)[1] for v in o.data.vertices])
    o.data.normals_split_custom_set_from_vertices(N[near].tolist())
    sheet = bpy.data.images.new(name, 1024, 1024)
    own = bpy.data.materials.new(name)
    own.use_nodes = True
    node = own.node_tree.nodes.new("ShaderNodeTexImage")
    node.image = sheet
    own.node_tree.links.new(node.outputs[0], next(n for n in own.node_tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"])
    own.node_tree.nodes.active = node
    o.data.materials.append(own)
    high.select_set(True)
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.bake(type="EMIT")
    sheet.pack()
    print(name, len(o.data.polygons))
    return o, near


part = np.where(hair, 1, np.where(head, 2, 0))[F]
is_hair, is_head = (part == 1).sum(1), (part == 2).sum(1)
# 이마와 머리카락, 목과 몸이 만나는 곳은 조금 겹쳐 틈이 보이지 않게 한다.
wide_head, wide_hair = spread(head * 1.0, 8)[F].max(1) > 0.02, spread(hair * 1.0, 3)[F].max(1) > 0.1
# 치마 속 다리와 치마, 두 다리, 팔과 몸통이 맞붙은 살은 잘라 낸다.
legs = [away(P, at("Thigh" + e), at("Shin" + e), at("Foot" + e))[0] for e in "RL"]
girth = np.interp(z, (-0.7, -0.35, 0.0), (0.05, 0.062, 0.085))
flesh = skin & (z < 0.0) & (z > -0.7) & (np.minimum(*legs) < girth)
shoe, ahead = z < -0.85, y < -0.1
# 0 몸통, 1과 2 오른다리와 왼다리, 3과 4 오른팔과 왼팔, 5 치마. 확실한 곳에 적고, 살갗을 따라 번져 만나는 곳을 경계로 삼는다.
kind = np.full(count, -1)
kind[(z > 0.18) & (z < 0.42) & (abs(x - 0.035) < 0.08) | (z > 0.5) & (abs(x - 0.03) < 0.09)] = 0
kind[(z < -0.02) & (z > -0.62) & ~skin & (np.minimum(*legs) > girth * 1.15)] = 5
kind[flesh & (legs[0] < legs[1] * 0.8) | shoe & ahead] = 1
kind[flesh & (legs[1] < legs[0] * 0.8) | shoe & ~ahead] = 2
kind[(z < 0.3) & (z > 0.23) & (x < -0.11) | (z < 0.12) & (z > -0.05) & (x < -0.26) | (z < 0.41) & (z > 0.36) & (x < -0.12)] = 3
kind[(z < 0.3) & (z > 0.23) & (x > 0.175) | (z < 0.12) & (z > -0.05) & (x > 0.3) | (z < 0.41) & (z > 0.36) & (x > 0.185)] = 4
kind[hair] = 6
while (kind < 0).any():
    a, b = np.concatenate([edges, edges[:, ::-1]]).T
    step = (kind[a] >= 0) & (kind[a] != 6) & (kind[b] < 0)
    if not step.any():
        break
    kind[b[step]] = kind[a[step]]
kind[kind < 0] = 0
# 머리카락의 어두운 틈이 손에 붙어 번진 것은 버린다.
stray = np.zeros(count, bool)
for i, e in enumerate("RL"):
    stray |= (kind == 3 + i) & (away(P, at("Arm" + e), at("Fore" + e), at("Hand" + e), TIPS["Hand" + e])[0] > 0.085)
near_kind = kind
seam = np.where(kind == 5, 0, kind)[F]
web = (seam.max(1) != seam.min(1)) & (P[F][:, :, 2].max(1) < np.where(seam.max(1) > 2, 0.44, 0.02))
parts = {
    "AriFace": piece("AriFace", (is_head == 3) | wide_head & (is_hair < 3) & (is_head + is_hair > 0) | wide_head & (is_hair == 0), 7500, 40),
    "AriHair": piece("AriHair", wide_hair & (is_head < 3) & (is_hair > 0), 14000, 60),
    "AriBody": piece("AriBody", (is_hair == 0) & (is_head < 3) & ~web & ~stray[F].any(1), 15000, 120),
}

# ---- 뼈를 따르는 비율 ----
def share(o, near, weights):
    total = sum(weights.values())
    names = list(weights)
    w = np.stack([weights[n] / np.maximum(total, 1e-6) for n in names], 1)
    w[w < np.sort(w, 1)[:, -4][:, None]] = 0
    w[w < 0.02] = 0
    w /= w.sum(1, keepdims=True)
    for n, name in enumerate(names):
        group = o.vertex_groups.new(name=name)
        for i in np.nonzero(w[:, n])[0]:
            group.add([int(i)], float(w[i, n]), "REPLACE")


def points(o):
    p = np.empty(len(o.data.vertices) * 3)
    o.data.vertices.foreach_get("co", p)
    return p.reshape(-1, 3)


face, near = parts["AriFace"]
z = points(face)[:, 2]
share(face, near, {"Chest": 1 - smooth(0.585, 0.64, z), "Head": smooth(0.585, 0.64, z), "None1": z * 0, "None2": z * 0})

hairs, near = parts["AriHair"]
x, y, z = points(hairs).T
fall = smooth(0.80, 0.62, z) * smooth(-0.24, -0.1, y)
second, third = smooth(0.52, 0.32, z), smooth(0.22, 0.02, z)
aside = smooth(0.14, 0.3, abs(x - 0.03)) * second
right = x < 0.03
weights = {"Head": 1 - fall, "HairB1": fall * (1 - second), "HairB2": fall * second * (1 - third) * (1 - aside), "HairB3": fall * third * (1 - aside)}
for e, mine in (("R", right), ("L", ~right)):
    weights["Hair" + e + "1"] = fall * aside * (1 - third) * mine
    weights["Hair" + e + "2"] = fall * aside * third * mine
share(hairs, near, weights)

body, near = parts["AriBody"]
p = points(body)
x, y, z = p.T
leg = [away(p, at("Thigh" + e), at("Shin" + e), at("Foot" + e)) for e in "RL"]
arm = [away(p, at("Arm" + e), at("Fore" + e), at("Hand" + e), TIPS["Hand" + e]) for e in "RL"]
kind = near_kind[near]
spine, chest, neck = smooth(0.17, 0.25, z), smooth(0.27, 0.37, z), smooth(0.6, 0.65, z)
weights = {n: z * 0 for n in JOINTS if not n.startswith("Hair")}
weights["Hips"], weights["Spine"], weights["Chest"], weights["Head"] = 1 - spine, spine * (1 - chest), chest * (1 - neck), neck * 1.0
# 치마는 둘레의 여섯 뼈를 따른다.
hang = smooth(0.13, -0.03, z) * ((kind == 0) | (kind == 5))
turn = np.arctan2(-(x - 0.025), -(y + 0.19)) / math.tau * 6 % 6
for i, name in enumerate(SKIRT):
    weights[name] = hang * np.maximum(1 - np.minimum(abs(turn - i), 6 - abs(turn - i)), 0)
weights["Hips"] = weights["Hips"] * (1 - hang)
for i, e in enumerate("RL"):
    mine, along = kind == 1 + i, leg[i][1]
    root = smooth(0.13, 0.0, z)
    knee, ankle = smooth(0.9, 1.1, along), smooth(1.9, 2.0, along)
    # 구두는 발목뼈 아래라 선의 끝에 붙는다.
    ankle = np.maximum(ankle, smooth(-0.67, -0.72, z))
    for name, w in (("Hips", 1 - root), ("Thigh" + e, root * (1 - knee)), ("Shin" + e, root * knee * (1 - ankle)), ("Foot" + e, ankle)):
        weights[name] = np.where(mine, w, weights[name])
    s = 1 if e == "L" else -1
    out_of = s * (x - at("Arm" + e)[0])
    limb = np.maximum(smooth(-0.02, 0.035, out_of) * smooth(0.44, 0.49, z), (kind == 3 + i) * smooth(0.54, 0.44, z))
    along = arm[i][1]
    elbow, wrist = smooth(0.86, 1.14, along), smooth(1.88, 2.06, along)
    for name in weights:
        weights[name] = weights[name] * (1 - limb)
    weights["Arm" + e], weights["Fore" + e], weights["Hand" + e] = limb * (1 - elbow), limb * elbow * (1 - wrist), limb * wrist
share(body, near, weights)
# 앞코 밑에 잘못 붙은 토막은 밑창 높이로 눌러 없앤다.
p[:, 2] = np.maximum(p[:, 2], -0.914)
body.data.vertices.foreach_set("co", p.ravel())

# ---- 게임의 크기와 방향으로 돌리고 뼈대를 심는다 ----
place = Matrix.Scale(SCALE, 4) @ Matrix.Rotation(math.pi, 4, "Z") @ Matrix.Translation(-Vector(MIDDLE))
# 게임의 동작은 팔을 옆으로 뻗고 다리를 곧게 편 자세에서 잰다. 그 자세의 관절이다. 앞은 +y다.
ARM = 0.485
SPOTS = {}
for e, s in (("R", 1), ("L", -1)):
    SPOTS |= {"Arm" + e: (s * 0.255, -0.095, 1.19), "Fore" + e: (s * (0.255 + ARM), -0.095, 1.19), "Hand" + e: (s * (0.255 + ARM * 2), -0.095, 1.19),
              "Thigh" + e: (s * 0.165, 0, 0.284), "Shin" + e: (s * 0.15, 0, -0.576), "Foot" + e: (s * 0.145, -0.03, -1.276)}
spots, moves = {}, {}
for name, (parent, spot) in JOINTS.items():
    here = place @ Vector(spot)
    turn = moves[parent].to_3x3().normalized() if parent in ("Head", "HairB1", "HairB2", "HairR1", "HairL1") else Matrix.Identity(3)
    if name == "Head":
        turn = HEAD.inverted().to_3x3()
    spots[name] = Vector(SPOTS[name]) if name in SPOTS else moves[parent] @ here if parent else here
    end = {"Arm": "Fore", "Fore": "Hand", "Thigh": "Shin", "Shin": "Foot"}.get(name[:-1])
    if end or name in TIPS:
        way = place @ Vector(at(end + name[-1]) if end else TIPS[name]) - here
        to = Vector(SPOTS[end + name[-1]]) - spots[name] if end else Vector((1 if name[-1] == "R" else -1, 0, 0)) * way.length
        turn = way.rotation_difference(to).to_matrix() @ Matrix.Scale(to.length / way.length, 3, way.normalized())
    moves[name] = Matrix.Translation(spots[name]) @ turn.to_4x4() @ Matrix.Translation(-here)
data = bpy.data.armatures.new("Skeleton")
rig = bpy.data.objects.new("Skeleton", data)
bpy.context.collection.objects.link(rig)
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")
for name, (parent, _) in JOINTS.items():
    bone = data.edit_bones.new(name)
    bone.head, bone.tail = spots[name], spots[name] + Vector((0, 0.05, 0))
    bone.parent = data.edit_bones[parent] if parent else None
bpy.ops.object.mode_set(mode="OBJECT")
kept = bpy.data.collections.new("AriBase")
for o in (*(o for o, _ in parts.values()), rig):
    for c in o.users_collection:
        c.objects.unlink(o)
    kept.objects.link(o)
    if o is rig:
        continue
    for group in [g for g in o.vertex_groups if g.name.startswith("None")]:
        o.vertex_groups.remove(group)
    # 뼈의 비율로 섞은 행렬을 거꾸로 풀어 편다. 그래서 팔을 다시 내리면 원본의 모양이 그대로 돌아온다.
    back = {g.index: np.array(moves[g.name].inverted()) for g in o.vertex_groups}
    blend = np.array([sum(g.weight * back[g.group] for g in v.groups) for v in o.data.vertices])
    p = np.concatenate([points(o) @ np.array(place)[:3, :3].T + np.array(place)[:3, 3], np.ones((len(blend), 1))], 1)
    p = np.linalg.solve(blend, p[..., None])[:, :3, 0]
    normals, corner = np.empty(len(o.data.loops) * 3), np.empty(len(o.data.loops), int)
    o.data.corner_normals.foreach_get("vector", normals)
    o.data.loops.foreach_get("vertex_index", corner)
    normals = np.einsum("nji,nj->ni", blend[corner][:, :3, :3], normals.reshape(-1, 3) * (-1, -1, 1))
    normals /= np.linalg.norm(normals, axis=1, keepdims=True)
    o.data.vertices.foreach_set("co", p.ravel())
    o.data.update()
    o.data.normals_split_custom_set(normals.tolist())
    o.parent = rig
    o.modifiers.new("Skeleton", "ARMATURE").object = rig
bpy.data.libraries.write(out, {kept}, compress=True)
print("담았다", out)
