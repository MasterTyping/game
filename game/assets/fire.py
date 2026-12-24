"""째깍의 불을 유체 시뮬레이션으로 태워 `fire.jpg`에 담는다.

    blender --background --factory-startup --python game/assets/fire.py -- <빈 폴더> ring   # 머리의 불
    blender --background --factory-startup --python game/assets/fire.py -- <빈 폴더> line   # 훑는 바늘의 불
    python game/assets/fire.py <빈 폴더>    # numpy와 Pillow. 두 불을 fire.jpg로 묶는다.

그림은 가로 8칸, 세로 12칸이고 한 칸이 512픽셀이다. 앞의 64장이 머리, 뒤의 32장이 바늘이며 1초에 30장으로 되풀이한다.
"""
import math
import random
import sys
from pathlib import Path

import numpy as np

# 태울 상자의 크기와 가운데 높이, 해상도, 장면 수, 앞에서 버릴 장면, 쓸 장면, 이음매를 섞을 장면, 그림에 담을 자리(왼쪽, 오른쪽, 밑, 위)
FIRES = {
    "ring": ((4.6, 1.9, 5.2), 1.35, 168, 120, 42, 64, 14, (-2.1, 2.1, -1.2, 3.0)),
    "line": ((5.4, 1.3, 2.4), 0.95, 192, 76, 34, 32, 10, (-2.5, 2.5, -0.2, 1.9)),
}


def burn(folder, kind):
    import bpy
    import openvdb

    size, middle, detail, frames = FIRES[kind][:4]
    random.seed(4 if kind == "ring" else 9)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.frame_start, scene.frame_end, scene.render.fps = 1, frames, 30

    bpy.ops.mesh.primitive_cube_add(size=1, location=(0, 0, middle))
    box = bpy.context.object
    box.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    fluid = box.modifiers.new("fluid", "FLUID")
    fluid.fluid_type = "DOMAIN"
    air = fluid.domain_settings
    cache = Path(folder, kind).resolve()
    ring = kind == "ring"
    for key, value in dict(
        domain_type="GAS", resolution_max=detail, cache_directory=str(cache), cache_type="ALL", cache_data_format="OPENVDB",
        cache_frame_start=1, cache_frame_end=frames, use_adaptive_domain=False, use_noise=False,
        burning_rate=0.38 if ring else 0.6, flame_smoke=0, flame_vorticity=0.6, flame_ignition=1.5, flame_max_temp=3,
        vorticity=0.15, alpha=1, beta=10 if ring else 8, time_scale=1.2, cfl_condition=4, timesteps_max=6,
        use_dissolve_smoke=True, dissolve_speed=8,
    ).items():
        setattr(air, key, value)
    for side in ("front", "back", "left", "right", "top", "bottom"):
        setattr(air, "use_collision_border_" + side, False)

    def embers(spots, fuel, up, out):
        """한 물체로 묶은 불씨 여럿. 제 박자로 세졌다 약해진다."""
        balls = []
        for x, y, z, r in spots:
            bpy.ops.mesh.primitive_uv_sphere_add(segments=10, ring_count=6, radius=r, location=(x, y, z))
            balls.append(bpy.context.object)
        for ball in balls:
            ball.select_set(True)
        bpy.ops.object.join()
        bpy.ops.object.transform_apply(location=True)
        flow = bpy.context.object.modifiers.new("fluid", "FLUID")
        flow.fluid_type = "FLOW"
        flow = flow.flow_settings
        flow.flow_type, flow.flow_behavior, flow.surface_distance, flow.subframes = "FIRE", "INFLOW", 0.5, 1
        flow.use_initial_velocity, flow.velocity_coord[2], flow.velocity_normal, flow.temperature = True, up, out, 1.5
        at = random.uniform(-8, 0)
        while at < frames + 8:
            flow.fuel_amount = fuel * random.choice((0, 0.35, 0.8, 1.3))
            flow.keyframe_insert("fuel_amount", frame=at)
            at += random.uniform(4, 10)
        bpy.ops.object.select_all(action="DESELECT")

    if ring:
        # 불이 시계의 테두리를 돌아 나가게 막는 몸통
        bpy.ops.mesh.primitive_cylinder_add(vertices=48, radius=0.72, depth=0.5, rotation=(math.pi / 2, 0, 0))
        bpy.context.object.modifiers.new("fluid", "FLUID").fluid_type = "EFFECTOR"
        bpy.ops.object.select_all(action="DESELECT")
        # 옆과 위에 몰려 있고 밑에는 드물다.
        turns = (-128, -104, -84, -68, -52, -38, -24, -11, 0, 11, 24, 38, 52, 68, 84, 104, 128)
        turns = [math.radians(90 + turn * random.uniform(0.85, 1.15)) for turn in turns]
        random.shuffle(turns)
        for i in range(6):
            embers([(math.cos(a) * 0.84, random.uniform(-0.2, 0.2), math.sin(a) * 0.84, random.uniform(0.08, 0.13) * (1.15 if math.sin(a) > 0 else 0.7)) for a in turns[i::6]], 1.2, 0.5, 1.5)
    else:
        places = [-2.2 + 4.4 * (i + random.random()) / 30 for i in range(30)]
        random.shuffle(places)
        for i in range(6):
            embers([(x, random.uniform(-0.05, 0.05), 0, random.uniform(0.05, 0.09)) for x in places[i::6]], 1, 0.4, 0.2)

    # 함께 떠오르며 불을 휘감는 바람
    bpy.ops.object.effector_add(type="TURBULENCE")
    wind = bpy.context.object
    wind.field.strength, wind.field.size, wind.field.flow, wind.field.noise = 2, 0.9 if ring else 0.7, 0, 0
    wind.keyframe_insert("location", frame=1)
    wind.location = (1.5, 0.7, (4 if ring else 2) * frames / 30)
    wind.keyframe_insert("location", frame=frames)
    for curve in wind.animation_data.action.layers[0].strips[0].channelbags[0].fcurves:
        for key in curve.keyframe_points:
            key.interpolation = "LINEAR"

    bpy.context.view_layer.objects.active = box
    bpy.ops.fluid.bake_all()

    shots = []
    for file in sorted(cache.glob("data/*.vdb")):
        grid = openvdb.read(str(file), "flame")
        voxel = grid.transform.voxelSize()[0]
        flame = np.zeros([round(side / voxel) for side in size], np.float32)
        grid.copyToArray(flame)
        shots.append((flame**2).sum(1).T[::-1] * voxel)
    np.savez_compressed(cache.with_suffix(".npz"), shots=np.array(shots), voxel=voxel)


def pack(folder):
    from PIL import Image

    ramp = np.linspace(0, 1, 512)
    rim = np.minimum(1, np.minimum(ramp, ramp[::-1]) * 14)
    rim = np.minimum.outer(rim, rim)
    rim = rim * rim * (3 - 2 * rim)
    tiles = []
    for kind, (size, middle, _, _, start, count, blend, (left, right, low, high)) in FIRES.items():
        file = np.load(Path(folder, kind + ".npz"))
        shots, voxel = file["shots"], float(file["voxel"])
        film = shots[start : start + count].copy()
        # 끝의 몇 장을 처음의 바로 앞 장면과 섞어 이음매를 없앤다.
        for i in range(blend):
            part = (i + 1) / (blend + 1)
            film[count - blend + i] = film[count - blend + i] * (1 - part) + shots[start - blend + i] * part
        top = middle + size[2] / 2
        view = ((left + size[0] / 2) / voxel, (top - high) / voxel, (right + size[0] / 2) / voxel, (top - low) / voxel)
        film = np.array([np.asarray(Image.fromarray(shot.astype(np.float32)).transform((512, 512), Image.EXTENT, view, Image.BICUBIC)) for shot in film]).clip(0) * rim
        # 어두운 곳을 아끼는 값으로 담는다. 셰이더의 `film`이 푼다.
        film = np.minimum(film / np.percentile(film.max((1, 2)), 60), 1) ** (1 / 2.2 / 1.25)
        tiles.extend((film * 255 + 0.5).astype(np.uint8))
    sheet = np.array(tiles).reshape(12, 8, 512, 512).swapaxes(1, 2).reshape(12 * 512, 8 * 512)
    Image.fromarray(sheet).save(Path(__file__).with_name("fire.jpg"), quality=86, optimize=True)


if "--" in sys.argv:
    burn(*sys.argv[sys.argv.index("--") + 1 :])
else:
    pack(sys.argv[1])
