"""방을 채우는 소품의 모양과 채색 도구. garden.py, clock.py, crystal.py, heart.py가 함께 쓴다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/garden.py -- \\
    game/assets/dressing/garden.glb [미리보기.png] [만들 모형 이름 ...]

이름을 적으면 그 모형만 만들고 나머지는 상자로 채운다. 아직 만드는 함수가 없는 이름도 상자가 된다. 고치는 동안에는 이름을 적고, 결과는 저장소 밖에 쓴다.
걸리는 시간은 모형 하나에 2~3초, 미리보기에 20초쯤이다(RTX 5060, 4스레드). 그래픽 드라이버가 바뀐 뒤의 첫 실행만 2분쯤 더 걸린다.

층 파일의 모습:

    import sys
    from pathlib import Path
    sys.path.insert(0, str(Path(__file__).parent))
    from kit import *

    STONE = paint("stone", 0x4A4458, 0x8F8A8C, 0xD8CDB8, over=MOSS, amount=0.5)

    def stool(m):                                             # m은 Model
        m.add(lathe([(0, 0.4), (0.3, 0.4), (0.3, 0.46), (0, 0.46)]), WOOD)
        for turn in range(0, 360, 120):
            m.add(plank(0.4, 0.06, 0.06), WOOD, at=(...), tilt=(0, turn, 80))

    ATLASES = [["OakTree"], ["Shrub", "FernClump", "GrassTuft", "Wildflowers"], ...]
    build({"Stool": stool, ...}, ATLASES, hanging={"VineCurtain"})

- 좌표: 게임과 같다. y가 위, +z가 앞, 단위는 m, 원점은 바닥에 닿는 점. 벽에 기대는 것은 벽이 -z 쪽(z=0 뒤)이다.
  매다는 것은 원점이 천장에 닿는 점이고 아래(-y)로 만든다. 이름을 hanging에 넣으면 바닥 그늘을 굽지 않는다.
- 자의 눈금: 주인공은 발끝에서 귀 끝까지 1.74m, 머리 위까지 1.35m쯤이다.
- 아틀라스: 1024 텍스처 하나를 나눠 쓴다. 한 장에 1개면 1024칸, 2~4개면 512칸, 5~9개면 341칸씩 받는다. 층마다 4장까지.
  이름 자리에 목록을 넣으면 그 칸을 다시 나눠, 작은 것 여럿이 큰 것 하나와 한 장을 쓴다(props.py).
- 모양 함수는 bmesh를 돌려준다. add가 옮기고(at), 돌리고(tilt: x, y, z축 차례의 도), 키운다(size: 수 또는 셋).
  같은 모양을 여러 번 쓸 때도 부를 때마다 새로 만들어야 조금씩 다르다.
      box, plank, hexed  닳은 모서리의 상자, 판자(+x로 길다), 각기둥 껍질
      lathe, hoop        돌려 깎은 것(도자기는 단면을 rounded로 다듬는다), 띠(통의 테, 고리)
      tube, rope, chain  길을 따라가는 관(가지, 뿌리, 손잡이), 꼰 밧줄, 사슬
      rock               깎인 면이 있는 돌
      leaf, clump        접힌 잎 한 장, 잎 더미(normals가 둥글게 퍼져 덩어리로 보인다)
      cloth              주름진 천
      slim               삼각형 줄이기
      rivets             못머리 여럿
  몸통이 될 큰 덩어리의 뒷면이나 안쪽처럼 안 보이는 면은 만들지 않아도 된다. 게임은 양면을 다 그린다.
- paint(종류, 어두운 색, 가운데 색, 밝은 색, over=, amount=): 색 셋이 그늘에서 빛까지의 물감이다.
  그늘은 보라나 파랑 쪽으로, 빛은 노랑 쪽으로 색상을 옮겨야 주인공처럼 보인다. 단순히 어둡고 밝은 같은 색은 밋밋하다.
  종류: wood(길이를 따르는 결과 금), bark(세로 골), stone(끌 자국과 얽은 자리), metal(강한 띠빛과 흠집),
        ceramic(물레 자국과 유약), leaf(잎맥), petal(뿌리에서 끝으로 번짐), cloth(짜임과 접힌 그늘), rope(꼰 가닥), paper(섬유와 얼룩),
        glass(가장자리가 밝은 유리), glow(그늘 없이 속이 밝은 창). 빛나는 재질은 없으므로 glow는 밝게 칠할 뿐이다.
        배치하는 쪽에서 GLOW 재질의 Ball을 겹치면 켜진 불처럼 보인다(src/dressing/garden.rs의 StoneLantern).
  over는 위를 보는 면에 쌓이는 것(이끼, 눈, 먼지)의 색 셋이고 amount(0~1)는 덮는 정도다.
  게임이 텍스처 색에 1.3을 곱하고 해를 더하므로 밝은 색도 0xE0쯤까지만 쓴다.
- 삼각형: 작은 것 300~1500, 중간 1500~5000, 큰 것 5000~12000. GrassTuft와 Wildflowers는 250, Shrub과 FernClump는 1200까지.
"""

import math
import random
import sys
import time
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector, noise

SIZE = 1024
UP = Vector((0, 1, 0))


# ---- 모양. 정점마다 grain(결을 따르는 좌표, m), luck(조각마다 다른 값), soft(부드러운 법선)를 담는다.

def layers(bm):
    v = bm.verts.layers
    return (v.float_vector.get("grain") or v.float_vector.new("grain"), v.float.get("luck") or v.float.new("luck"),
            v.float_vector.get("soft") or v.float_vector.new("soft"))


def solid(points, faces, bevel=0.0, segments=2):
    bm = bmesh.new()
    verts = [bm.verts.new(p) for p in points]
    for f in faces:
        bm.faces.new([verts[i] for i in f])
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if bevel:
        sharp = [e for e in bm.edges if e.is_manifold and e.calc_face_angle() > math.radians(35)]
        bmesh.ops.bevel(bm, geom=sharp, offset=bevel, segments=segments, profile=0.6, affect="EDGES", clamp_overlap=True)
    return bm


def grained(bm, axis=0):
    """axis가 결의 방향이 되게 지금 좌표를 결 좌표로 삼는다."""
    grain, _, _ = layers(bm)
    for v in bm.verts:
        v[grain] = [v.co[(axis + k) % 3] for k in range(3)]
    return bm


def worn(bm, amount, scale=6.0):
    """손으로 깎은 듯 울퉁불퉁하게 민다."""
    seed = Vector([random.uniform(-50, 50) for _ in range(3)])
    for v in bm.verts:
        v.co += noise.noise_vector(v.co * scale + seed) * amount
    return bm


def box(w, h, d, bevel=0.02, wear=0.006, cuts=1, axis=0):
    """밑면이 y=0인 상자. cuts는 긴 쪽을 나누는 수, axis는 결의 방향이다."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    bmesh.ops.scale(bm, vec=(w, h, d), verts=bm.verts)
    bmesh.ops.translate(bm, vec=(0, h / 2, 0), verts=bm.verts)
    sharp = list(bm.edges)
    long = max(range(3), key=lambda k: (w, h, d)[k])
    if cuts > 1:
        edges = [e for e in bm.edges if abs((e.verts[0].co - e.verts[1].co)[long]) > 1e-6]
        bmesh.ops.subdivide_edges(bm, edges=edges, cuts=cuts - 1, use_grid_fill=True)
        sharp = [e for e in bm.edges if e.calc_face_angle() > 1]
    grained(bm, axis)
    bmesh.ops.bevel(bm, geom=sharp, offset=bevel, segments=2, profile=0.6, affect="EDGES", clamp_overlap=True)
    return worn(bm, wear)


def plank(length, wide, thick, bevel=0.012, wear=0.01, cuts=4):
    """+x로 뻗은 판자. x=0에서 시작하고 밑면이 y=0이다."""
    bm = box(length, thick, wide, bevel, wear, cuts)
    bmesh.ops.translate(bm, vec=(length / 2, 0, 0), verts=bm.verts)
    return bm


def loft(rings, bevel=0.0, caps=True, grain=None):
    """점 개수가 같은 고리들을 잇는다. grain은 고리마다 점마다의 결 좌표다."""
    n, m = len(rings[0]), len(rings)
    bm = bmesh.new()
    layer, _, _ = layers(bm)
    verts = [[bm.verts.new(p) for p in ring] for ring in rings]
    for i, ring in enumerate(verts):
        for k, v in enumerate(ring):
            v[layer] = grain[i][k] if grain else v.co
    for i in range(m - 1):
        for k in range(n):
            bm.faces.new((verts[i][k], verts[i][(k + 1) % n], verts[i + 1][(k + 1) % n], verts[i + 1][k]))
    if caps:
        bm.faces.new(verts[0])
        bm.faces.new(verts[-1])
    # 한 점으로 모인 끝을 합쳐야 법선이 깨지지 않는다.
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if bevel:
        sharp = [e for e in bm.edges if e.is_manifold and e.calc_face_angle() > math.radians(35)]
        bmesh.ops.bevel(bm, geom=sharp, offset=bevel, segments=2, profile=0.6, affect="EDGES", clamp_overlap=True)
    return bm


def rounded(profile, steps=4):
    """도자기처럼 매끈하게 이은 단면. lathe에 넣는다."""
    return [(max(0, p.x), p.y) for p in curve([(r, y, 0) for r, y in profile], steps)]


def lathe(profile, sides=20, bevel=0.0, wear=0.004, squash=1.0, turn=0.0):
    """(반지름, y) 단면을 아래에서 위로 적어 y축으로 돌린다. sides가 4, 6, 8이면 각진 돌기둥이 된다. turn은 도.

    반지름이 0이 아닌 끝은 뚜껑으로 막는다. 판을 만들 때도 두께를 주어야 두 면이 겹쳐 얼룩지지 않는다."""
    rings = [[(r * math.cos(a), y, r * math.sin(a) * squash) for a in (math.tau * k / sides + math.radians(turn) for k in range(sides))] for r, y in profile]
    grain = [[(y, x, z) for x, y, z in ring] for ring in rings]
    return worn(loft(rings, bevel, True, grain), wear)


def hexed(profile, sides=6, bevel=0.02, wear=0.006, turn=None):
    """각진 lathe. 반지름은 꼭짓점이 아니라 면까지의 거리이고, 면 하나가 앞을 본다."""
    k = 1 / math.cos(math.pi / sides)
    return lathe([(r * k, y) for r, y in profile], sides, bevel, wear, turn=90 + 180 / sides if turn is None else turn)


def hoop(radius, wide, thick, sides=24, wear=0.003):
    """y축을 감는 띠. 가운데가 y=0이고 안쪽 반지름이 radius다."""
    c = min(wide, thick) * 0.3
    section = [(0, -wide / 2), (thick - c, -wide / 2), (thick, c - wide / 2), (thick, wide / 2 - c), (thick - c, wide / 2), (0, wide / 2)]
    rings, grain = [], []
    for k in range(sides + 1):
        a = math.tau * k / sides
        rings.append([((radius + x) * math.cos(a), y, (radius + x) * math.sin(a)) for x, y in section])
        grain.append([(a * radius, y, x) for x, y in section])
    return worn(loft(rings, 0, False, grain), wear)


def curve(path, steps=6):
    """점들을 지나는 매끈한 길."""
    p = [Vector(q) for q in path]
    p = [p[0] * 2 - p[1], *p, p[-1] * 2 - p[-2]]
    out = []
    for i in range(1, len(p) - 2):
        a, b, c, d = p[i - 1:i + 3]
        for t in (k / steps for k in range(steps)):
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    return out + [p[-2]]


def tube(path, sizes, sides=8, steps=4, wear=0.0):
    """길을 따라가는 관. sizes는 반지름 하나 또는 [처음, ..., 끝]."""
    path = curve(path, steps) if steps > 1 else [Vector(p) for p in path]
    sizes = sizes if isinstance(sizes, (list, tuple)) else [sizes, sizes]
    rings, grain, long, u = [], [], 0.0, None
    for i, p in enumerate(path):
        way = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        # 앞 고리의 방향을 이어받아야 관이 비틀리지 않는다.
        u = u or (Vector((1, 0, 0)) if abs(way.x) < 0.8 else UP)
        u = (u - way * u.dot(way)).normalized()
        v = way.cross(u)
        long += (p - path[i - 1]).length if i else 0
        t = i / (len(path) - 1) * (len(sizes) - 1)
        k = min(int(t), len(sizes) - 2)
        r = sizes[k] + (sizes[k + 1] - sizes[k]) * (t - k)
        ring, lines = [], []
        for n in range(sides):
            a = math.tau * n / sides
            q = (u * math.cos(a) + v * math.sin(a)) * r
            ring.append(p + q)
            lines.append((long, r * math.cos(a), r * math.sin(a)))
        rings.append(ring)
        grain.append(lines)
    return worn(loft(rings, 0, True, grain), wear)


def rope(path, radius, sides=9, steps=8):
    """세 가닥을 꼰 밧줄. 재질은 rope로 칠한다."""
    bm = tube(path, radius, sides, steps)
    grain, _, _ = layers(bm)
    for v in bm.verts:
        long, a, b = v[grain]
        strand = abs(math.cos(1.5 * math.atan2(b, a) + long / radius * 0.55))
        v[grain] = (long, strand, 0)
    return bm


def chain(path, link=0.08, thick=0.012, sides=5):
    """link는 고리 하나의 길이. 고리는 90도씩 엇갈린다."""
    path = [Vector(p) for p in path]
    out, left, turn = bmesh.new(), 0.0, 0
    layers(out)
    for a, b in zip(path, path[1:]):
        way = (b - a).normalized()
        while left < (b - a).length:
            bm = bmesh.new()
            half, r = link * 0.62, link * 0.32
            loop = [(math.copysign(half - r, math.cos(t)) + r * math.cos(t), r * math.sin(t), 0) for t in (math.tau * (k + 0.5) / 10 for k in range(10))]
            rings = []
            for k, p in enumerate(loop):
                p, along = Vector(p), (Vector(loop[(k + 1) % 10]) - Vector(loop[k - 1])).normalized()
                side = along.cross(Vector((0, 0, 1)))
                rings.append([p + (side * math.cos(t) + Vector((0, 0, 1)) * math.sin(t)) * thick for t in (math.tau * n / sides for n in range(sides))])
            bm = loft(rings + rings[:1], 0, False)
            bm.transform(Matrix.Translation(a + way * left) @ Vector((1, 0, 0)).rotation_difference(way).to_matrix().to_4x4() @ Matrix.Rotation(turn * math.pi / 2 + 0.3, 4, "X"))
            merge(out, bm)
            left += link * 0.92
            turn += 1
        left -= (b - a).length
    return out


def merge(into, bm):
    mesh = bpy.data.meshes.new("piece")
    bm.to_mesh(mesh)
    bm.free()
    into.from_mesh(mesh)
    bpy.data.meshes.remove(mesh)
    return into


def slim(bm, count):
    """모양을 지키며 삼각형을 count개쯤으로 줄인다. 큰 바위처럼 촘촘히 빚은 것에 쓴다."""
    mesh = bpy.data.meshes.new("slim")
    bm.to_mesh(mesh)
    bm.free()
    o = bpy.data.objects.new("slim", mesh)
    bpy.context.collection.objects.link(o)
    only(o)
    mod = o.modifiers.new("Slim", "DECIMATE")
    mod.ratio = min(1, count / sum(len(p.vertices) - 2 for p in mesh.polygons))
    bpy.ops.object.modifier_apply(modifier=mod.name)
    out = bmesh.new()
    out.from_mesh(o.data)
    bpy.data.objects.remove(o)
    return out


def rock(w, h, d, detail=4, cuts=14, rough=0.12, sink=0.12):
    """평면 여럿으로 깎고 모서리를 문지른 돌. detail 3이면 삼각형 320개, 4면 1280개, 5면 5120개. sink만큼 땅에 묻힌다."""
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=detail, radius=1)
    seed = Vector([random.uniform(-50, 50) for _ in range(3)])
    planes = []
    for k in range(cuts):
        # 고르게 흩은 방향이라야 한쪽만 깎이지 않는다.
        y, a = 1 - 2 * (k + 0.5) / cuts, k * 2.39996 + random.uniform(-0.5, 0.5)
        way = Vector((math.sqrt(1 - y * y) * math.cos(a), y + random.uniform(-0.2, 0.2), math.sqrt(1 - y * y) * math.sin(a))).normalized()
        planes.append((way, random.uniform(0.66, 0.86)))
    for v in bm.verts:
        for way, far in planes:
            over = v.co.dot(way) - far
            if over > 0:
                v.co -= way * over * 0.94
        v.co *= 1 + noise.fractal(v.co * 1.7 + seed, 1.0, 2.0, 3) * rough
    low, high = ([f(v.co[k] for v in bm.verts) for k in range(3)] for f in (min, max))
    for v in bm.verts:
        v.co = Vector(((v.co[k] - low[k]) / (high[k] - low[k]) - (0.5, sink, 0.5)[k]) * (w, h, d)[k] for k in range(3))
    # 묻힌 밑은 보이지 않는다.
    hidden = [f for f in bm.faces if all(v.co.y < -0.02 for v in f.verts)]
    bmesh.ops.delete(bm, geom=hidden, context="FACES")
    return grained(bm)


def leaf(length, wide, bend=0.3, fold=0.35, steps=3, tip=0.0, round=0.4):
    """원점에서 +z로 뻗고 위가 앞면인 접힌 잎. 삼각형은 steps * 4 - 2개다.

    bend는 끝이 처지는 정도, fold는 잎맥을 따라 접힌 정도, round는 가장 넓은 곳의 자리(0~1), tip은 끝의 폭이다. 풀잎은 wide를 좁게 한다."""
    bm = bmesh.new()
    grain, _, _ = layers(bm)
    rows = []
    for i in range(steps + 1):
        t = i / steps
        a = bend * t
        # 뿌리부터 휘어진 활 모양
        y, z = -length * t * math.sin(a), length * t * math.cos(a)
        w = wide / 2 * max(math.sin(math.pi * t ** (math.log(0.5) / math.log(round))) ** 0.8 if 0 < t < 1 else 0, tip if i == steps else 0.12 if i == 0 else 0)
        row = [bm.verts.new((-w, y + w * fold, z)), bm.verts.new((0, y, z)), bm.verts.new((w, y + w * fold, z))] if w else [bm.verts.new((0, y, z))] * 3
        for v, s in zip(row, (-1, 0, 1)):
            v[grain] = (t, s if w else 0, length)
        rows.append(row)
    for a, b in zip(rows, rows[1:]):
        for k in (0, 1):
            face = list(dict.fromkeys((a[k], b[k], b[k + 1], a[k + 1])))
            bm.faces.new(face)
    return bm


def clump(count, spread, make, up=0.35, hollow=0.8, core=0.72):
    """(rx, ry, rz) 타원체 겉을 make()가 만든 잎으로 기와처럼 덮는다. up은 잎 끝이 위로 쏠리는 정도, 중심은 원점이다.

    core는 속을 막는 어두운 덩어리의 크기다. 삼각형 80개이고 0이면 넣지 않는다."""
    out = bmesh.new()
    grain, luck, soft = layers(out)
    if core:
        bmesh.ops.create_icosphere(out, subdivisions=2, radius=1)
        for v in out.verts:
            v[soft], v[grain], v[luck] = v.co.normalized(), (0.1, 0.4, 0), 0.01
            v.co = Vector(v.co[i] * spread[i] for i in range(3)) * core * random.uniform(0.75, 1.15)
    for k in range(count):
        y, a = 1 - 2 * (k + 0.5) / count, k * 2.39996 + random.uniform(-0.3, 0.3)
        way = Vector((math.sqrt(1 - y * y) * math.cos(a), y, math.sqrt(1 - y * y) * math.sin(a)))
        bm = make()
        _, luck, soft = layers(bm)
        own = random.random()
        # 잎의 앞면이 바깥을 보아야 적은 수로 겉을 덮는다.
        aim = Vector([random.uniform(-1, 1) for _ in range(3)])
        aim = ((aim - way * aim.dot(way)).normalized() + way * random.uniform(0.2, 0.9) + UP * up).normalized()
        face = (way + UP * 0.3 - aim * (way + UP * 0.3).dot(aim)).normalized()
        turn = Matrix((face.cross(aim), face, aim)).transposed().to_4x4()
        at = Vector(way[i] * spread[i] for i in range(3)) * random.uniform(hollow, 1)
        bm.transform(Matrix.Translation(at) @ turn)
        for v in bm.verts:
            v[luck], v[soft] = own * 0.9 + 0.1, (v.co.normalized() * 1.2 + UP * 0.4).normalized()
        merge(out, bm)
    return out


def cloth(w, h, folds=4, deep=0.05, steps=(24, 10), hem=0.03):
    """위 끝이 y=0에 걸려 -y로 늘어진 천. 아래로 갈수록 주름이 깊고 끝단이 들쭉날쭉하다. 앞면은 +z다."""
    bm = bmesh.new()
    grain, _, _ = layers(bm)
    shift = random.uniform(0, 9)
    rows = []
    for j in range(steps[1] + 1):
        t = j / steps[1]
        row = []
        for i in range(steps[0] + 1):
            u = i / steps[0]
            wave = math.sin(u * folds * math.tau + shift + math.sin(t * 2 + u * 5) * 0.6)
            end = h * t + (hem * math.sin(u * folds * math.pi + shift) if j == steps[1] else 0)
            v = bm.verts.new(((u - 0.5) * w, -end, deep * wave * (0.35 + 0.65 * t)))
            v[grain] = (h * t, u * w, wave * (0.35 + 0.65 * t))
            row.append(v)
        rows.append(row)
    for a, b in zip(rows, rows[1:]):
        for k in range(steps[0]):
            bm.faces.new((a[k], b[k], b[k + 1], a[k + 1]))
    return bm


def rivets(points, radius=0.015, way=(0, 0, 1)):
    """way를 보는 못머리들. way는 방향 하나이거나 점마다의 방향이다."""
    out = bmesh.new()
    layers(out)
    ways = way if isinstance(way[0], (tuple, list, Vector)) else [way] * len(points)
    for p, w in zip(points, ways):
        bm = lathe([(radius, 0), (radius * 0.8, radius * 0.5), (radius * 0.35, radius * 0.75)], 7, 0, 0)
        bm.transform(Matrix.Translation(p) @ UP.rotation_difference(Vector(w)).to_matrix().to_4x4())
        merge(out, bm)
    return out


# ---- 물감

def rgb(color):
    return tuple((color >> s & 0xFF) / 255 for s in (16, 8, 0))


def paint(kind, dark, mid, light, over=None, amount=0.5):
    assert kind in KINDS, kind
    return kind, tuple(rgb(c) for c in (dark, mid, light)), over and tuple(rgb(c) for c in over), amount


MOSS = (0x24452F, 0x5C8A2E, 0xB0C24A)


def dice(cell, salt=0):
    """정수 칸마다 정해진 0~1의 값."""
    c = cell.astype(np.int64).astype(np.uint32)
    h = c[..., 0] * np.uint32(374761393) + c[..., 1] * np.uint32(668265263) + c[..., 2] * np.uint32(2147483647) + np.uint32(salt * 40503 + 77)
    h = (h ^ h >> np.uint32(13)) * np.uint32(1274126177)
    h = (h ^ h >> np.uint32(16)) * np.uint32(2246822519)
    return ((h ^ h >> np.uint32(13)) & np.uint32(0xFFFFFF)).astype(np.float32) / 0x1000000


def soft_noise(p, salt=0):
    cell = np.floor(p)
    f = p - cell
    f = f * f * (3 - 2 * f)
    total = 0
    for corner in np.ndindex(2, 2, 2):
        w = np.prod([f[:, k] if c else 1 - f[:, k] for k, c in enumerate(corner)], axis=0)
        total = total + w * dice(cell + corner, salt)
    return total


def cloudy(p, octaves=3, salt=0):
    """0~1이고 가운데가 0.5인 얼룩."""
    return sum(soft_noise(p * 2 ** o + o * 17, salt + o) / 2 ** o for o in range(octaves)) / (2 - 2 ** (1 - octaves))


def cells(p, salt=0):
    """보로노이. 가장자리까지의 거리와 칸마다 다른 값."""
    home = np.floor(p)
    first, second = np.full(len(p), 9, np.float32), np.full(len(p), 9, np.float32)
    own = np.zeros(len(p), np.float32)
    for shift in np.ndindex(3, 3, 3):
        cell = home + np.array(shift) - 1
        point = cell + 0.15 + 0.7 * np.stack([dice(cell, salt + k) for k in (1, 2, 3)], 1)
        d = np.linalg.norm(p - point, axis=1)
        closer = d < first
        second = np.where(closer, first, np.minimum(second, d))
        own = np.where(closer, dice(cell, salt + 9), own)
        first = np.minimum(first, d)
    return second - first, own


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


# 종류마다 (그늘, 닳은 모서리, 붓질, 위아래 바림)의 세기
KINDS = {
    "wood": (1.0, 0.30, 0.16, 0.22), "bark": (1.0, 0.22, 0.20, 0.25), "stone": (1.0, 0.34, 0.24, 0.26), "metal": (0.9, 0.42, 0.14, 0.18),
    "ceramic": (0.9, 0.22, 0.14, 0.22), "leaf": (0.75, 0.0, 0.10, 0.22), "petal": (0.6, 0.0, 0.10, 0.10), "cloth": (0.95, 0.12, 0.13, 0.22), "rope": (0.9, 0.0, 0.10, 0.10),
    "paper": (0.8, 0.12, 0.14, 0.10), "glass": (0.35, 0.40, 0.10, 0.20), "glow": (0.0, 0.0, 0.16, 0.0),
}


def pattern(kind, g, p, n, luck):
    """재질의 무늬. 0을 가운데로 색 셋 사이를 오르내리는 값이다."""
    if kind == "wood":
        lines = cloudy(g * (1.6, 42, 42), 2)
        # 결은 옹이를 돌아 휜다.
        rings = np.sin((g[:, 1] * 34 + g[:, 2] * 34 + cloudy(g * (2.2, 7, 7), 2, 5) * 9))
        crack = step(0.80, 0.90, cloudy(g * (2.5, 60, 60), 1, 8))
        return (lines - 0.5) * 0.55 + rings * 0.06 - crack * 0.45
    if kind == "bark":
        edge, own = cells(g * (5, 17, 17) + (cloudy(g * 6, 2) - 0.5)[:, None] * (0.6, 1.6, 1.6))
        return (own - 0.5) * 0.30 - 0.60 * step(0.22, 0.0, edge) + 0.12 * step(0.25, 0.6, edge)
    if kind == "stone":
        edge, own = cells(p * 7 + (cloudy(p * 9, 2) - 0.5)[:, None] * 0.9)
        pits = step(0.70, 0.82, cloudy(p * 30, 2, 4))
        crack = step(0.022, 0.0, np.abs(cloudy(p * 2.6, 3, 11) - 0.5)) * step(0.45, 0.62, cloudy(p * 1.9, 2, 13))
        return (own - 0.5) * 0.26 + (cloudy(p * 3, 3, 2) - 0.5) * 0.55 - pits * 0.24 - crack * 0.50 + 0.05 * step(0.1, 0.0, edge)
    if kind == "metal":
        # 하늘과 땅이 비친 듯 밝고 어두운 띠
        band = np.sin(n[:, 1] * 5.5 + n[:, 0] * 2.5 + 0.8) * 0.26
        scratch = step(0.74, 0.82, cloudy(g * (8, 90, 90), 1, 3)) * 0.16
        return band + scratch + (cloudy(p * 8, 3) - 0.5) * 0.45
    if kind == "ceramic":
        rings = np.sin(g[:, 0] * 95 + cloudy(p * 5, 2) * 4) * 0.05
        shine = step(0.62, 0.86, n @ np.array([0.35, 0.6, 0.72], np.float32)) * 0.26
        return rings + shine + (cloudy(p * 6, 3) - 0.5) * 0.45
    if kind in ("leaf", "petal"):
        t, s = g[:, 0], np.abs(g[:, 1])
        body = (t - 0.45) * 0.45 + (luck - 0.5) * 0.45
        if kind == "petal":
            return body + 0.08 * np.sin(g[:, 1] * 14 + luck * 9)
        rib = step(0.13, 0.02, s) * 0.24
        veins = step(0.72, 1.0, np.sin((t * 6 - s * 1.5) * math.tau) * 0.5 + 0.5) * step(1.0, 0.5, s) * 0.13
        return body + rib + veins - 0.10 * step(0.75, 1.0, s)
    if kind == "cloth":
        weave = np.sin(g[:, 0] * 260) * np.sin(g[:, 1] * 260) * 0.035
        # cloth()는 셋째 자리에 주름의 높이를 담는다.
        return weave + g[:, 2] * 0.20 + (cloudy(g * (3, 7, 1) + luck[:, None] * 31, 3) - 0.5) * 0.30
    if kind == "rope":
        return g[:, 1] * 0.75 - 0.48 + (cloudy(g * (60, 3, 1), 2) - 0.5) * 0.2
    if kind == "paper":
        return (cloudy(p * 5, 3) - 0.5) * 0.42 + (cloudy(p * (90, 22, 90), 1, 3) - 0.5) * 0.12
    if kind == "glass":
        streak = step(0.60, 0.68, soft_noise((p @ np.array([[1, 0, 0], [0.7, 0.3, 0], [0, 0, 1]], np.float32)) * 9, 3))
        return (cloudy(p * 4, 2) - 0.5) * 0.35 + streak * 0.28
    return (cloudy(p * 9, 2) - 0.5) * 0.30


def color(coat, g, p, n, luck, ao, edge, low, tall):
    """ao와 edge는 굽은 그늘과 볼록한 모서리(0~1)다."""
    kind, tones, over, amount = coat
    shade, wear, stroke, fall = KINDS[kind]
    # 붓 한 획이 한 가지 색이다. 결을 따라 길쭉하다.
    leafy = kind in ("leaf", "petal")
    along = p * 13 if leafy or kind in ("stone", "cloth", "glow") else g * (7, 19, 19)
    rim, dab = cells(along + (cloudy(p * 7, 2, 21) - 0.5)[:, None] * 1.4, 30)
    fine = cells(p * 34, 40)[1]
    v = 0.46 + pattern(kind, g, p, n, luck)
    v += (dab - 0.5) * stroke * 2 * (0.6 + 0.4 * step(0, 0.15, rim)) + (fine - 0.5) * stroke * 0.7
    if not leafy:
        v += (luck - 0.5) * 0.22
    # 그림에 미리 칠해 둔 하늘빛. 옆면보다 윗면이 밝다.
    v += n[:, 1] * 0.13 * (kind != "glow")
    v += (np.clip((p[:, 1] - low) / tall, 0, 1) - 0.45) * fall * 1.2
    # 모서리의 칠은 군데군데 벗겨진다.
    v += edge * wear * 1.5 * step(0.30, 0.62, cloudy(p * 11, 2, 50))
    v -= (1 - ao) * 0.30 * shade
    out = ramp(tones, v)
    if over:
        thick = cloudy(p * 5, 3, 60)
        rise = n[:, 1] * 0.62 + thick * 0.95 + (1 - ao) * 0.35 + amount * 0.9 - 1.28
        cover = step(0.0, 0.10, rise + (fine - 0.5) * 0.10)
        # 덮인 자리의 가장자리 밑에는 그늘이 진다.
        out = out * (1 - 0.35 * step(-0.09, 0.0, rise) * (1 - cover))[:, None]
        pile = ramp(over, 0.30 + rise * 0.75 + (dab - 0.5) * 0.34 + (fine - 0.5) * 0.30 + n[:, 1] * 0.12 - (1 - ao) * 0.35)
        out = out + (pile - out) * cover[:, None]
    # 그늘은 검정이 아니라 보라로 짙어진다.
    dim = (1 - ao)[:, None] * shade
    return out * (1 - dim * np.array([0.50, 0.54, 0.38], np.float32))


def ramp(tones, v):
    a, b, c = np.array(tones, np.float32)
    v = np.clip(v, 0, 1)[:, None]
    return np.where(v < 0.5, a + (b - a) * v * 2, b + (c - b) * (v * 2 - 1))


# ---- 모형 하나

class Model:
    def __init__(self, name):
        self.name, self.bm, self.coats, self.pieces = name, bmesh.new(), [], 0
        layers(self.bm)
        random.seed(name)

    def add(self, bm, coat, at=(0, 0, 0), tilt=(0, 0, 0), size=1.0):
        grain, luck, soft = layers(bm)
        own = random.random()
        turn = Matrix.Identity(4)
        for angle, axis in zip(tilt, "XYZ"):
            turn = Matrix.Rotation(math.radians(angle), 4, axis) @ turn
        size = size if isinstance(size, (tuple, list)) else (size,) * 3
        mean = sum(size) / 3
        flat = coat[0] in ("leaf", "petal", "cloth", "rope")
        for v in bm.verts:
            v[luck] = v[luck] or own
            v[soft] = turn.to_3x3() @ v[soft]
            if not flat:
                # 조각마다 결의 다른 자리를 쓴다.
                v[grain] = v[grain] * mean + Vector((own * 31, own * 17, own * 23))
        bm.transform(Matrix.Translation(at) @ turn @ Matrix.Diagonal((*size, 1)))
        if coat not in self.coats:
            self.coats.append(coat)
        for f in bm.faces:
            f.material_index = self.coats.index(coat)
            f.smooth = True
        self.pieces += 1
        merge(self.bm, bm)

    def finish(self):
        """게임 좌표인 채로 물체를 만든다. 좌표는 내보내기 직전에 돌린다."""
        bmesh.ops.triangulate(self.bm, faces=self.bm.faces)
        mesh = bpy.data.meshes.new(self.name)
        self.bm.to_mesh(mesh)
        o = bpy.data.objects.new(self.name, mesh)
        bpy.context.collection.objects.link(o)
        for k in range(len(self.coats)):
            mesh.materials.append(bpy.data.materials.new(f"{self.name}{k}"))
        only(o)
        soft = read(mesh.attributes["soft"].data, "vector", 3)
        # 깎은 모서리는 둥글게, 넓은 면은 평평하게 보이게 한다.
        bpy.ops.object.shade_smooth_by_angle(angle=math.radians(42))
        weighted = o.modifiers.new("Normals", "WEIGHTED_NORMAL")
        weighted.keep_sharp, weighted.mode = True, "FACE_AREA_WITH_ANGLE"
        bpy.ops.object.modifier_apply(modifier=weighted.name)
        mesh = o.data
        corner = read(mesh.loops, "vertex_index", 1, np.int32).ravel()
        normal = read(mesh.corner_normals, "vector", 3)
        has = np.linalg.norm(soft, axis=1)[corner] > 0.5
        if has.any():
            normal[has] = soft[corner][has]
            mesh.normals_split_custom_set(normal)
        return o


def read(data, field, width, kind=np.float32):
    a = np.empty(len(data) * width, kind)
    data.foreach_get(field, a)
    return a.reshape(-1, width)


def only(o):
    bpy.ops.object.select_all(action="DESELECT")
    bpy.context.view_layer.objects.active = o
    o.select_set(True)


# ---- 굽기

def unwrap(o, corner, side, gap):
    """UV를 펴서 아틀라스의 제 칸(corner에서 side만큼)에 넣는다. gap은 조각 사이의 틈이다."""
    only(o)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=0.0)
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.pack_islands(rotate=True, margin_method="FRACTION", margin=gap / side, shape_method="AABB")
    bpy.ops.object.mode_set(mode="OBJECT")
    layer = o.data.uv_layers.active
    uv = read(layer.data, "uv", 2)
    uv = np.clip(uv, 0, 1) * (side - 0.006) + 0.003 + np.array(corner)
    layer.data.foreach_set("uv", uv.astype(np.float32).ravel())


def shadow(o, ground):
    """R에 트인 정도, G에 볼록한 정도를 굽는다. 밖으로 쏜 광선은 구석을, 안으로 쏜 광선은 모서리를 찾는다."""
    tall = max(o.dimensions)
    image = bpy.data.images.new("shadow", SIZE, SIZE, float_buffer=True, is_data=True)
    for k, slot in enumerate(o.material_slots):
        slot.material = bpy.data.materials.get("shadow") or bpy.data.materials.new("shadow")
    material = o.material_slots[0].material
    material.use_nodes = True
    tree = material.node_tree
    tree.nodes.clear()
    new, link = tree.nodes.new, tree.links.new
    mix, light, end, picture = (new(f"ShaderNode{n}") for n in ("CombineColor", "Emission", "OutputMaterial", "TexImage"))
    for channel, far, inside in ((0, min(0.6, tall * 0.35), False), (1, min(0.05, tall * 0.035), True), (2, min(0.10, tall * 0.07), False)):
        node = new("ShaderNodeAmbientOcclusion")
        node.inside, node.samples = inside, 16
        node.inputs["Distance"].default_value = far
        link(node.outputs["AO"], mix.inputs[channel])
    link(mix.outputs[0], light.inputs[0])
    link(light.outputs[0], end.inputs[0])
    picture.image = image
    tree.nodes.active = picture
    # 게임 좌표라서 바닥은 y=0이다.
    floor = None
    if ground:
        bpy.ops.mesh.primitive_plane_add(size=tall * 8, rotation=(-math.pi / 2, 0, 0))
        floor = bpy.context.object
    # 원점에 겹쳐 서 있는 다른 모형이 그늘을 드리우지 않게 한다.
    for other in bpy.data.objects:
        other.hide_render = other not in (o, floor)
    only(o)
    bpy.ops.object.bake(type="EMIT", margin=0, use_clear=True)
    if floor:
        bpy.data.objects.remove(floor)
    out = np.empty(SIZE * SIZE * 4, np.float32)
    image.pixels.foreach_get(out)
    bpy.data.images.remove(image)
    out = out.reshape(SIZE, SIZE, 4)
    return np.clip(out[..., 0] * (0.45 + 0.55 * out[..., 2]), 0, 1), np.clip(1.15 - out[..., 1] * 1.25, 0, 1)


def spread(picture, done, rounds):
    """조각의 가장자리 색을 바깥으로 번지게 해 이음매를 없앤다."""
    for _ in range(rounds):
        total, count = np.zeros_like(picture), np.zeros(done.shape, np.float32)
        for axis, step in ((0, 1), (0, -1), (1, 1), (1, -1)):
            near = np.roll(done, step, axis)
            total += np.roll(picture, step, axis) * near[..., None]
            count += near
        grow = ~done & (count > 0)
        picture[grow] = total[grow] / count[grow][:, None]
        done = done | grow
    return done


def dye(o, coats, picture, ground):
    """모형을 칠해 picture의 제 칸에 담고, 칠한 칸을 돌려준다."""
    ao, edge = shadow(o, ground)
    mesh = o.data
    corner = read(mesh.loops, "vertex_index", 1, np.int32).ravel()
    normal = read(mesh.corner_normals, "vector", 3)
    at = read(mesh.vertices, "co", 3)
    coat = read(mesh.polygons, "material_index", 1, np.int32).ravel()
    luck = read(mesh.attributes["luck"].data, "value", 1)
    grain = read(mesh.attributes["grain"].data, "vector", 3)
    values = np.concatenate([at[corner], normal, grain[corner], luck[corner]], 1)
    uv = read(mesh.uv_layers.active.data, "uv", 2) * SIZE - 0.5
    field = np.zeros((SIZE, SIZE, 10), np.float32)
    owner = np.full((SIZE, SIZE), -1)
    # 모두 삼각형이라 면 하나가 이어진 세 꼭짓점이다.
    for k in range(len(mesh.polygons)):
        q = uv[k * 3:k * 3 + 3]
        x0, y0 = np.maximum(np.floor(q.min(0)).astype(int), 0)
        x1, y1 = np.minimum(np.ceil(q.max(0)).astype(int), SIZE - 1)
        (ax, ay), (bx, by) = q[1] - q[0], q[2] - q[0]
        d = ax * by - bx * ay
        if abs(d) < 1e-9:
            continue
        y, x = np.mgrid[y0:y1 + 1, x0:x1 + 1]
        v = ((x - q[0, 0]) * by - bx * (y - q[0, 1])) / d
        w = (ax * (y - q[0, 1]) - (x - q[0, 0]) * ay) / d
        inside = (v > -0.001) & (w > -0.001) & (v + w < 1.001)
        field[y[inside], x[inside]] = np.stack([1 - v - w, v, w], -1)[inside] @ values[k * 3:k * 3 + 3]
        owner[y[inside], x[inside]] = coat[k]
    mask = owner >= 0
    # 굽지 못한 가장자리 칸은 이웃의 그늘을 쓴다.
    baked = np.stack([ao, edge], 2)
    spread(baked, ao > 0.001, 2)
    low, tall = at[:, 1].min(), np.ptp(at[:, 1])
    for k, c in enumerate(coats):
        here = owner == k
        if here.any():
            f = field[here]
            n = f[:, 3:6] / np.maximum(np.linalg.norm(f[:, 3:6], axis=1, keepdims=True), 1e-6)
            picture[here] = color(c, f[:, 6:9], f[:, :3], n, f[:, 9], *baked[here].T, low, tall)
    return mask


# ---- 층 하나를 만들어 내보낸다

def fresh():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 8
    settings = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA"):
        try:
            settings.compute_device_type = kind
            settings.get_devices()
        except TypeError:
            continue
        if any(d.type == kind for d in settings.devices):
            for d in settings.devices:
                d.use = d.type == kind
            scene.cycles.device = "GPU"
            return


def coated(name, picture):
    """picture를 입힌 재질. JPEG와 PNG 중 작은 쪽을 고르면 늘 JPEG였다(190KB와 1.2MB)."""
    image = bpy.data.images.new(name, SIZE, SIZE)
    pixels = np.concatenate([np.clip(picture, 0, 1), np.ones((SIZE, SIZE, 1), np.float32)], 2)
    image.pixels.foreach_set(pixels.astype(np.float32).ravel())
    image.pack()
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    tree = material.node_tree
    shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Roughness"].default_value = 0.85
    texture = tree.nodes.new("ShaderNodeTexImage")
    texture.image = image
    tree.links.new(texture.outputs[0], shader.inputs["Base Color"])
    return material


def slots(names, corner=(0, 0), side=1.0):
    """아틀라스의 칸. 이름 대신 목록을 넣으면 그 칸을 다시 나눈다."""
    columns = math.ceil(math.sqrt(len(names)))
    side /= columns
    for k, name in enumerate(names):
        at = (corner[0] + k % columns * side, corner[1] + k // columns * side)
        yield from [(name, at, side)] if isinstance(name, str) else slots(name, at, side)


def build(makers, atlases, hanging=(), bare=(), gap=0.003):
    """bare는 텍스처 없이 흰 모양만 내보내 게임이 색을 입히는 것이다."""
    out, *rest = sys.argv[sys.argv.index("--") + 1:]
    view = rest.pop(0) if rest and rest[0].endswith(".png") else None
    unknown = set(rest) - {n for atlas in atlases for n, *_ in slots(atlas)} - set(bare)
    assert not unknown, f"모르는 이름 {unknown}"
    fresh()
    made = []
    for number, names in enumerate(atlases):
        picture, done = np.full((SIZE, SIZE, 3), 0.5, np.float32), np.zeros((SIZE, SIZE), bool)
        here = []
        for name, corner, side in slots(names):
            start = time.time()
            m = Model(name)
            if name in makers and (not rest or name in rest):
                makers[name](m)
                o = m.finish()
                unwrap(o, corner, side, gap)
                mask = dye(o, m.coats, picture, name not in hanging)
                done |= mask
                here.append(o)
                low, high = ([round(f(v.co[i] for v in o.data.vertices), 2) for i in range(3)] for f in (min, max))
                print("PART", name, "삼각형", len(o.data.polygons), low, high, "채움", round(float(mask.sum()) / (SIZE * side) ** 2, 2), f"{time.time() - start:.1f}초", flush=True)
            else:
                m.add(box(0.6, 0.6, 0.6), paint("stone", 0x606060, 0x909090, 0xC0C0C0))
                o = m.finish()
                o.data.materials.clear()
                print("PART", name, "상자", flush=True)
            made.append((o, name in hanging))
        if here:
            spread(picture, done, 8)
            material = coated(f"{Path(out).stem}{number}", picture)
            for o in here:
                o.data.materials.clear()
                o.data.materials.append(material)
                o.data.polygons.foreach_set("material_index", [0] * len(o.data.polygons))
    for name in bare:
        m = Model(name)
        makers[name](m)
        o = m.finish()
        o.data.materials.clear()
        print("PART", name, "삼각형", len(o.data.polygons), "흰 모양", flush=True)
        made.append((o, False))
    for o, _ in made:
        # 여기까지는 게임 좌표다. Blender는 z가 위라서 돌려야 내보낼 때 제자리로 온다.
        stand(o)
        o.select_set(True)
    bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, use_selection=False, export_animations=False,
                              export_image_format="JPEG", export_image_quality=90)
    print("GLB", out, round(Path(out).stat().st_size / 1e6, 2), "MB")
    if view:
        preview([m for m in made if not rest or m[0].name in rest], view)


def stand(o):
    """법선까지 함께 돌린다."""
    turn = Matrix.Rotation(math.pi / 2, 4, "X")
    normal = read(o.data.corner_normals, "vector", 3)
    o.data.transform(turn)
    o.data.normals_split_custom_set(normal @ np.array(turn.to_3x3(), np.float32).T)


# ---- 미리보기

def preview(made, path):
    """모형들을 줄 세우고 줄마다 주인공을 곁에 둔다. 해와 하늘빛은 게임 셰이더의 값이다."""
    scene = bpy.context.scene
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(Path(__file__).parents[1] / "fab/one.glb"))
    hero = bpy.data.objects["One"]
    # 주인공의 앞은 -z이고 배 가운데가 원점이다. 줄마다 하나씩 놓으려고 뼈대에서 떼어 낸다.
    body = bpy.data.meshes.new_from_object(hero.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    body.transform(Matrix.Translation((0, 0, 0.56)) @ Matrix.Rotation(math.pi, 4, "Z") @ hero.matrix_world)
    for o in set(bpy.data.objects) - before:
        bpy.data.objects.remove(o)

    def lit(material):
        # 게임은 텍스처 색에 1.3을 곱한다.
        tree = material.node_tree
        shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
        base = shader.inputs["Base Color"]
        plain, more = tree.nodes.new("ShaderNodeBsdfDiffuse"), tree.nodes.new("ShaderNodeVectorMath")
        more.operation = "SCALE"
        more.inputs["Scale"].default_value = 1.3
        if base.links:
            tree.links.new(base.links[0].from_node.outputs[0], more.inputs[0])
        else:
            more.inputs[0].default_value = base.default_value[:3]
        tree.links.new(more.outputs[0], plain.inputs[0])
        tree.links.new(plain.outputs[0], next(n for n in tree.nodes if n.type == "OUTPUT_MATERIAL").inputs[0])
    for material in {m for o in [body] + [o.data for o, _ in made] for m in o.materials}:
        lit(material)

    for o in bpy.data.objects:
        o.hide_render = o not in [m for m, _ in made]
    # 게임처럼 위에서 내려다보고, 뒷줄이 앞줄 위로 보이게 줄을 앞뒤로 벌린다.
    lean = math.radians(26)
    lines = max(1, round(len(made) / 4))
    per = math.ceil(len(made) / lines)
    depth, wide = 0.0, 0.0
    for row in range(lines):
        items = made[row * per:row * per + per]
        hero = bpy.data.objects.new("Hero", body)
        scene.collection.objects.link(hero)
        items.insert(len(items) // 2, (hero, False))
        x, tall = 0.0, 0.0
        for o, hang in items:
            p = read(o.data.vertices, "co", 3)
            low, high = p.min(0), p.max(0)
            o.location.x = x - low[0]
            o.location.z = -low[2] if hang else 0
            x += high[0] - low[0] + 0.35
            tall = max(tall, high[2] - low[2] if hang else high[2])
        depth -= (tall * math.cos(lean) + 0.5) / math.sin(lean) if row else 0
        for o, _ in items:
            o.location.x -= (x - 0.35) / 2
            o.location.y = depth
        if row == 0:
            top = tall * math.cos(lean) + 0.3
        wide = max(wide, x + 0.2)
    bottom = depth * math.sin(lean) - 0.7
    bpy.ops.mesh.primitive_plane_add(size=400)
    ground = bpy.data.materials.new("Ground")
    ground.use_nodes = True
    next(n for n in ground.node_tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"].default_value = (0.13, 0.30, 0.055, 1)
    bpy.context.object.data.materials.append(ground)
    camera = bpy.data.objects.new("Camera", bpy.data.cameras.new("Camera"))
    scene.collection.objects.link(camera)
    camera.data.type = "ORTHO"
    camera.rotation_euler = (math.pi / 2 - lean, 0, 0)
    middle = (top + bottom) / 2
    camera.location = (0, -60 * math.cos(lean) + middle * math.sin(lean), 60 * math.sin(lean) + middle * math.cos(lean))
    scene.camera = camera
    ratio = wide / (top - bottom)
    scene.render.resolution_x = round(min(2000, 1600 * ratio))
    scene.render.resolution_y = round(scene.render.resolution_x / ratio)
    camera.data.ortho_scale = max(wide, top - bottom)
    sun = bpy.data.objects.new("Sun", bpy.data.lights.new("Sun", "SUN"))
    scene.collection.objects.link(sun)
    sun.data.energy, sun.data.color, sun.data.angle = 0.84 * math.pi, (1, 0.88, 0.67), 0.02
    sun.rotation_euler = Vector((0.42, -0.43, 0.80)).to_track_quat("Z", "Y").to_euler()
    world = scene.world or bpy.data.worlds.new("World")
    scene.world = world
    world.use_nodes = True
    sky = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
    sky.inputs[0].default_value = (0.44, 0.50, 0.60, 1)
    scene.view_settings.view_transform = "Standard"
    scene.cycles.samples = 24
    scene.cycles.use_denoising = True
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)
    print("VIEW", path)
