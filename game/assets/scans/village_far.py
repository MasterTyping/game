"""우물 마당의 큰 창으로 70m 밖에 내다보이는 집 넷과 나무 둘. `village.glb`의 집에서 바깥에서 보이지 않는 면을 버리고 나머지를 줄였다. 나무는 잎 뭉치를 하나 걸러 두고 그만큼 키웠다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/village_far.py -- game/assets/scans/village_far.glb

- 그림은 담지 않고 재질의 이름으로 `village.glb`의 것을 빌린다. 원점과 크기도 같다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import village as v  # noqa: E402
from mathutils import Vector  # noqa: E402
from mathutils.bvhtree import BVHTree  # noqa: E402
from mathutils.kdtree import KDTree  # noqa: E402

WHOLE = ("Field", "Plants", "Slate")  # 오려 낸 잎과 낱장의 너와는 줄이면 찢어지므로 가리기만 한다
TILES, REST = 8000, 3500  # 기와와 나머지를 줄인 세모의 수


def read(source, name):
    """정점의 빛깔까지 그대로 읽는다."""
    mesh = next(m for m in source.gltf["meshes"] if m["name"] == name)
    parts = []
    for p in mesh["primitives"]:
        index = source.array(p["indices"])[:, 0].astype(int).reshape(-1, 3)
        at = {k: source.array(a)[index] for k, a in p["attributes"].items()}
        parts.append(v.Mesh(at["POSITION"], at["NORMAL"], at["TEXCOORD_0"], p["material"], at["COLOR_0"][..., :3]))
    return v.join(parts)


def outside(mesh):
    """둘레의 어느 쪽에서든 내려다보아 한 번이라도 드러나는 세모."""
    tree = BVHTree.FromPolygons(mesh.p.reshape(-1, 3).tolist(), np.arange(len(mesh.p) * 3).reshape(-1, 3).tolist())
    ways = [Vector((math.cos(a) * math.cos(t), math.sin(t), math.sin(a) * math.cos(t))) for t in (0.06, 0.35, 0.8) for a in np.arange(12) * math.tau / 12 + t]
    middle = mesh.p.mean(1, keepdims=True)
    spots = np.concatenate([middle, mesh.p * 0.8 + middle * 0.2], 1)
    seen = lambda at: any(tree.ray_cast(at + way * 0.004, way)[0] is None for way in ways)
    return np.array([any(seen(Vector(at)) for at in four) for four in spots])


def painted(thin, mesh):
    """줄인 세모에 가장 가까운 원래 정점의 빛깔을 옮긴다."""
    points, paint = mesh.p.reshape(-1, 3), mesh.c.reshape(-1, 3)
    tree = KDTree(len(points))
    for k, at in enumerate(points):
        tree.insert(at, k)
    tree.balance()
    thin.c = np.array([paint[tree.find(at)[1]] for at in thin.p.reshape(-1, 3)]).reshape(-1, 3, 3)
    return thin


def far(source, name):
    whole = read(source, name)
    mesh = whole[outside(whole)]
    of = lambda *slots: np.isin(mesh.m, [v.SLOTS.index(s) for s in slots])
    parts = [mesh[of(*WHOLE)]]
    for pick, target in ((of("Tile"), TILES), (~of("Tile", *WHOLE), REST)):
        if pick.any():
            parts.append(painted(v.smooth(mesh[pick], 40, target), mesh[pick]))
    out = v.join(parts)
    print(name, len(whole.p), "->", len(mesh.p), "->", len(out.p), flush=True)
    return out


def tree(source, name):
    whole = read(source, name)
    leaves = whole.m == v.SLOTS.index("Leaves")
    crown, kept = whole[leaves], []
    label = v.pieces(crown)
    for k in range(0, label.max() + 1, 2):
        card = crown[label == k]
        middle = card.p.reshape(-1, 3).mean(0)
        card.p = (card.p - middle) * 1.36 + middle
        kept.append(card)
    bark = whole[~leaves]
    out = v.join([painted(v.smooth(bark, 60, 700), bark)] + kept)
    print(name, len(whole.p), "->", len(out.p), flush=True)
    return out


if __name__ == "__main__":
    v.bpy.ops.wm.read_factory_settings(use_empty=True)
    village = v.Source(Path(__file__).parent / "village.glb")
    v.SLOTS[:] = [m["name"] for m in village.gltf["materials"]][:-1]
    v.write(sys.argv[sys.argv.index("--") + 1], {name + "Far": far(village, name) for name in ("VilHouse", "VilBarn", "VilCottage", "VilStable")} | {name + "Far": tree(village, name) for name in ("VilTree", "VilTreeB")}, {})
