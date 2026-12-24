"""땅을 친 자리에서 피는 흙먼지와 튀는 물을 시뮬레이션해 `dust.jpg`에 담는다.

    blender --background --factory-startup --python game/assets/dust.py -- <빈 폴더>
    python game/assets/dust.py <빈 폴더>    # numpy, scipy, Pillow. 먼지와 물을 dust.jpg로 묶는다.

그림은 가로 8칸, 세로 6칸이고 한 칸이 512픽셀이다. 차례로 먼지의 짙기 16장, 먼지가 받는 빛 16장, 튀는 물 16장이다.
"""
import random
import sys
from pathlib import Path

import numpy as np

# 연기를 담을 상자의 크기(m), 해상도, 장면 수, 담을 장면
SIZE, DETAIL, FRAMES = (5.2, 5.2, 3.6), 176, 64
SHOTS = [2, 3, 5, 7, 9, 11, 13, 16, 19, 22, 26, 30, 34, 39, 44, 50]


def blow(folder):
    import bpy
    import openvdb

    random.seed(11)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.frame_start, scene.frame_end, scene.render.fps = 1, FRAMES, 30
    bpy.ops.mesh.primitive_cube_add(size=1, location=(0, 0, SIZE[2] / 2))
    box = bpy.context.object
    box.scale = SIZE
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    fluid = box.modifiers.new("fluid", "FLUID")
    fluid.fluid_type = "DOMAIN"
    air = fluid.domain_settings
    cache = Path(folder, "dust").resolve()
    for key, value in dict(
        domain_type="GAS", resolution_max=DETAIL, cache_directory=str(cache), cache_type="ALL", cache_data_format="OPENVDB",
        cache_frame_start=1, cache_frame_end=FRAMES, use_adaptive_domain=False, use_noise=False,
        vorticity=0.12, alpha=0.25, beta=0.35, time_scale=1.0, cfl_condition=4, timesteps_max=6,
        use_dissolve_smoke=True, dissolve_speed=75, use_dissolve_smoke_log=True,
    ).items():
        setattr(air, key, value)
    for side in ("front", "back", "left", "right", "top"):
        setattr(air, "use_collision_border_" + side, False)
    air.use_collision_border_bottom = True
    # 한순간 사방으로 뿜는 흙. 덩어리마다 세기가 달라 고르지 않게 뭉친다.
    for i in range(46):
        turn = i / 46 * 6.283 + random.uniform(-0.15, 0.15)
        far = random.uniform(0.05, 0.6)
        speed = random.uniform(0.6, 4.6)
        up = random.uniform(0.6, 5.2)
        way = (np.cos(turn), np.sin(turn))
        bpy.ops.mesh.primitive_uv_sphere_add(segments=12, ring_count=8, radius=random.uniform(0.06, 0.17), location=(way[0] * far, way[1] * far, 0.18))
        flow = bpy.context.object.modifiers.new("fluid", "FLUID")
        flow.fluid_type = "FLOW"
        flow = flow.flow_settings
        flow.flow_type, flow.flow_behavior, flow.surface_distance, flow.subframes = "SMOKE", "INFLOW", 0.6, 2
        flow.density, flow.temperature, flow.use_initial_velocity = random.uniform(0.4, 1.3), 0.5, True
        flow.velocity_coord = (way[0] * speed, way[1] * speed, up)
        flow.use_inflow = True
        flow.keyframe_insert("use_inflow", frame=1)
        flow.use_inflow = False
        flow.keyframe_insert("use_inflow", frame=random.randint(3, 6))
        bpy.context.object.hide_render = True
    bpy.ops.object.effector_add(type="TURBULENCE")
    wind = bpy.context.object
    wind.field.strength, wind.field.size, wind.field.flow, wind.field.noise = 2.4, 0.7, 0, 1
    bpy.context.view_layer.objects.active = box
    bpy.ops.fluid.bake_all()
    files = sorted(cache.glob("data/*.vdb"))
    print("FILES", len(files))
    shots = []
    for n in SHOTS:
        grid = openvdb.read(str(files[n - 1]), "density")
        voxel = grid.transform.voxelSize()[0]
        smoke = np.zeros([round(side / voxel) for side in SIZE], np.float32)
        grid.copyToArray(smoke)
        shots.append(smoke.astype(np.float16))
    np.savez_compressed(cache.with_suffix(".npz"), shots=np.array(shots), voxel=voxel)


def lit(smoke, voxel):
    """왼쪽 위 앞에서 오는 빛으로 연기의 짙기와 밝기를 그린다. 연기가 제 그늘을 진다."""
    from scipy.ndimage import gaussian_filter, map_coordinates

    thick = smoke * voxel * 13
    # 빛은 위에서 내려오며 막힌다. 비스듬한 빛은 옆으로 민 자리를 더해 흉내 낸다.
    shade = np.zeros_like(thick)
    for (dx, dy), weight in {(0.0, 0.0): 0.3, (-0.7, -0.5): 0.5, (0.5, 0.4): 0.2}.items():
        block = np.zeros(thick.shape[:2], np.float32)
        x, y = np.meshgrid(np.arange(thick.shape[0], dtype=np.float32), np.arange(thick.shape[1], dtype=np.float32), indexing="ij")
        for z in range(thick.shape[2] - 1, -1, -1):
            shade[:, :, z] += np.exp(-block * 2.0) * weight
            block = map_coordinates(block + thick[:, :, z], (x + dx, y + dy), order=1)
    light = 0.16 + 0.84 * gaussian_filter(shade, 1.0)
    open_, sum_ = np.ones(thick.shape[::2], np.float32), np.zeros(thick.shape[::2], np.float32)
    for y in range(thick.shape[1]):
        cover = 1 - np.exp(-thick[:, y] * 1.2)
        sum_ += open_ * cover * light[:, y]
        open_ *= 1 - cover
    cover = 1 - open_
    return cover.T[::-1], (sum_ / np.maximum(cover, 1e-3)).T[::-1]


def splash():
    """물이 튀는 16장. 방울은 저마다의 길로 날고, 이어진 물줄기는 날며 끊긴다."""
    from scipy.ndimage import gaussian_filter

    rng = np.random.default_rng(5)
    count, big = 620, 1024
    turn = rng.uniform(0, 2 * np.pi, count)
    rise = rng.beta(1.6, 2.2, count) * 5.4 + 0.5
    out = rng.beta(1.5, 2.6, count) * 2.6
    size = rng.lognormal(-0.2, 0.6, count) * 0.0085
    late = rng.uniform(0, 0.10, count)
    wave = 0.75 + 0.5 * np.sin(turn * 5 + 1.0) * np.sin(turn * 3)
    shots = []
    for n in range(16):
        now = 0.03 + n / 15 * 0.86
        canvas = np.zeros((big, big), np.float32)
        fine = np.zeros((big, big), np.float32)
        for i in range(count):
            # 줄기 하나는 이어서 떠난 물 여럿이다. 늦게 떠난 것일수록 느리다.
            for k in range(26):
                t = now - late[i] - k * 0.0035
                if t <= 0:
                    continue
                slow = 1 - k * 0.013
                drag = (1 - np.exp(-1.1 * t)) / 1.1
                x = np.cos(turn[i]) * (0.16 + out[i] * wave[i] * slow * drag)
                z = rise[i] * slow * drag - 4.9 * t * t
                if z < 0:
                    continue
                r = size[i] * (1.25 - k / 26) * (1 - 0.35 * now)
                wob = 0.012 * np.sin(k * 0.9 + i) * t * 4
                # 날수록 줄기의 가운데가 끊겨 방울이 된다.
                if np.sin(k * 1.7 + i * 2.3) < now * 2.2 - 0.9:
                    continue
                px, py, pr = (x + wob + 1.05) / 2.1 * big, big * (0.94 - z / 2.1), max(r / 2.1 * big, 0.8)
                a, b, c, d = int(px - pr - 1), int(px + pr + 2), int(py - pr - 1), int(py + pr + 2)
                if a < 0 or c < 0 or b >= big or d >= big:
                    continue
                yy, xx = np.mgrid[c:d, a:b]
                ball = np.clip(pr - np.hypot(xx - px, yy - py) + 0.5, 0, 1)
                canvas[c:d, a:b] = np.maximum(canvas[c:d, a:b], ball * (0.55 + 0.45 * (i % 3) / 2))
            t = now - late[i]
            if t > 0:
                # 부서진 잔방울이 낀 물안개
                for _ in range(9):
                    drag = (1 - np.exp(-3.0 * t)) / 3.0
                    x = np.cos(turn[i] + rng.normal(0, 0.12)) * (0.16 + out[i] * 1.3 * drag) + rng.normal(0, 0.04 + 0.06 * t)
                    z = rise[i] * 0.8 * drag - 1.6 * t * t + rng.normal(0, 0.05)
                    px, py = int((x + 1.05) / 2.1 * big), int(big * (0.94 - z / 2.1))
                    if z > 0 and 0 <= px < big and 0 <= py < big:
                        fine[py, px] += 1
        mist = gaussian_filter(fine, 0.9) * 2.6 + gaussian_filter(fine, 7) * 22 + gaussian_filter(fine, 18) * 26
        shot = 1 - (1 - np.clip(canvas, 0, 1)) * np.exp(-mist * 0.30 * (1 - n / 22))
        shots.append(shot.reshape(512, 2, 512, 2).mean((1, 3)) * min(1.0, (15 - n) / 4))
    return shots


def pack(folder):
    from PIL import Image

    file = np.load(Path(folder, "dust.npz"))
    shots, voxel = file["shots"].astype(np.float32), float(file["voxel"])
    ramp = np.linspace(0, 1, 512)
    rim = np.clip(np.minimum(ramp, ramp[::-1]) * 5, 0, 1)
    side = rim * rim * (3 - 2 * rim)
    edge = np.minimum.outer(np.where(ramp > 0.5, 1, side), side)
    covers, lights = [], []
    for smoke in shots:
        cover, light = lit(smoke, voxel)
        # 가로 4.8m, 세로 3.4m를 담고 바닥은 칸의 밑에서 6%에 둔다.
        high = SIZE[2] / voxel
        middle = SIZE[0] / voxel / 2
        view = (middle - 2.4 / voxel, high - 3.2 / voxel, middle + 2.4 / voxel, high + 0.2 / voxel)
        cut = lambda a, fill: np.asarray(Image.fromarray(a.astype(np.float32)).transform((512, 512), Image.EXTENT, view, Image.BICUBIC, fillcolor=fill)).clip(0, 1)
        covers.append(cut(cover, 0) * edge)
        lights.append(cut(light, 0.2))
    film = np.array(covers + lights + [s * edge for s in splash()])
    # 어두운 곳을 아끼는 값으로 담는다. 셰이더의 `film`이 푼다.
    film = film ** (1 / 2.2 / 1.25)
    sheet = (film * 255 + 0.5).astype(np.uint8).reshape(6, 8, 512, 512).swapaxes(1, 2).reshape(6 * 512, 8 * 512)
    Image.fromarray(sheet).save(Path(__file__).with_name("dust.jpg"), quality=86, optimize=True)


if "--" in sys.argv:
    blow(sys.argv[sys.argv.index("--") + 1])
else:
    pack(sys.argv[1])
