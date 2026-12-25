"""두건이 벗겨진 꼬마 구름. 얼굴 자리가 어둠으로 빈 작은 뇌운의 정령이다. 바닥은 -1.9다.

Blender MCP의 execute_blender_code로 돌리거나 다음처럼 뽑는다:
blender --background --factory-startup --python-exit-code 1 --python game/assets/cloud.py -- \
    game/assets/cloud.glb [미리보기.png]

빛나는 눈과 입은 게임이 `thief.rs`에서 그린다.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *

BONES = {
    "Hips": (None, (0, -1.15, 0)), "Body": ("Hips", (0, -1.0, 0)), "Head": ("Body", (0, -0.62, 0.05)),
    "Top": ("Head", (0, 0.6, 0.1)), "Curl": ("Head", (0.0, 0.55, 0.9)), "Stem": ("Top", (0, 0.9, 0.05)),
    "Scarf1": ("Body", (0.5, -0.82, -0.52)), "Scarf2": ("Scarf1", (0.62, -1.15, -0.66)),
}
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {"Puff" + end: ("Head", (s * 0.7, -0.05, 0.1)), "Sprout" + end: ("Stem", (s * 0.52, 0.92, 0.05)),
              "Arm" + end: ("Body", (s * 0.6, -0.9, -0.05)), "Fore" + end: ("Arm" + end, (s * 1.0, -0.9, -0.05)), "Hand" + end: ("Fore" + end, (s * 1.32, -0.9, -0.05)),
              "Foot" + end: ("Hips", (s * 0.24, -1.35, 0))}


def face(p):
    """어둠으로 빈 얼굴 자리"""
    return ball(p, (0, -0.05, -1.06), (1.74, 1.30, 1.18))


def cloud(k):
    p = k.p
    x, y, z = p.T
    # 크고 작은 뭉게가 겹쳐 부푼 겉과 그 사이의 골
    big, mid, small = (np.abs(noise(p + v(0.3, 0.1, 0.7), size)) for size in (0.40, 0.19, 0.09))
    swell = 0.16 * big + 0.045 * mid + 0.026 * small
    deep = smooth(0.16, 0.0, big) * 0.6 + smooth(0.14, 0.0, mid) * 0.4
    t = np.clip(0.55 * smooth(-0.9, 1.3, y) + 0.45 * smooth(0.05, 0.5, big) + 0.2 * mid - 0.35 * deep, 0, 1)[:, None]
    storm = rgb(0x08070C) * (1 - t) + rgb(0x454456) * t

    def lump(spots, blend=0.10):
        for lx, ly, lz, size in spots:
            k.add(ball(p, (lx, ly, lz), (size, size * 0.90, size)) - swell * min(1, size), storm, blend)

    # 두건처럼 얼굴을 덮은 앞쪽만 빚는다. 뒤로 솟는 먹구름은 게임이 부피로 그린다.
    k.on("Head")
    lump([(0, 0.02, 0.0, 1.62), (0, 0.28, 0.28, 1.25), (0, -0.32, 0.25, 0.95), (0, 0.46, -0.42, 0.90)])
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Puff" + end)
        lump([(s * 0.70, -0.20, -0.16, 0.86), (s * 0.74, 0.12, 0.10, 0.70), (s * 0.58, 0.40, -0.32, 0.76)])
    k.on("Top")
    lump([(-0.40, 0.68, 0.06, 0.74), (0.40, 0.68, 0.06, 0.74), (0.02, 0.74, 0.20, 0.72)])
    # 뒤통수
    k.on("Curl")
    lump([(0.05, 0.40, 0.62, 0.80)])
    if k.bones:
        # 턱 밑은 차츰 몸을 따라, 고개를 젖혀도 목도리에서 찢어지지 않는다.
        k.on("Body")
        chin = smooth(-0.3, -0.72, y)[:, None]
        k.w = k.w * (1 - chin) + k.hold * chin
    # 뭉게 사이로 새는 번갯불과, 어둠으로 빈 얼굴
    k.paint(0.55 * smooth(0.05, 0.0, big) * smooth(0.25, -0.35, y), 0x5A4AB0)
    hollow = face(p) + 0.04 * big + 0.03 * mid
    k.cut(hollow, 0x040308)
    k.paint(0.8 * smooth(0.10, 0.0, hollow) * (z < -0.3), 0x0A0812)
    k.on("Body")
    lump([(0, -1.02, 0.06, 1.05), (0.44, -0.84, 0.08, 0.64), (-0.44, -0.84, 0.08, 0.64)], 0.08)
    # 찢긴 수의가 연기로 풀린다.
    k.on("Hips")
    a = np.arctan2(z, x)
    shroud = lathe(p, [(0.36, -0.92), (0.50, -1.10), (0.58, -1.38), (0.52, -1.70), (0.05, -1.70)], 0.9, 6, 0.05, -0.95, -1.6) - 0.35 * swell
    k.add(np.maximum(shroud, -1.50 + 0.17 * np.sin(a * 5 + 1) + 0.07 * np.sin(a * 13) - y), storm * 0.7, 0.08)
    for tx, tz, long in ((0.0, 0.16, 1.86), (0.05, -0.18, 1.74)):
        k.add(tube(p, [(tx, -1.35, tz), (tx + 0.07, -1.62, tz + 0.05), (tx - 0.04, -long, tz + 0.18)], [0.17, 0.10, 0.006]) - 0.2 * swell, storm * 0.6, 0.06)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Foot" + end)
        for dx, dz, long, thick in ((0.0, 0.0, 1.90, 0.17), (0.13, 0.10, 1.76, 0.11)):
            k.add(tube(p, [(s * (0.22 + dx), -1.32, dz), (s * (0.30 + dx), -1.60, dz - 0.05), (s * (0.24 + dx), -long, dz + 0.10)], [thick, thick * 0.62, 0.006]) - 0.2 * swell, storm * 0.6, 0.06)
        # 가는 팔과 연기로 된 발톱
        k.limb("Body", "Arm" + end, "Fore" + end, "Hand" + end, soft=0.12)
        k.add(tube(p, [(s * 0.42, -0.90, -0.02), (s * 0.95, -0.9, -0.05), (s * 1.34, -0.9, -0.05)], [0.20, 0.135, 0.10]) - 0.30 * swell, storm, 0.05)
        k.on("Hand" + end)
        k.add(ball(p, (s * 1.45, -0.9, -0.06), (0.36, 0.24, 0.34)) - 0.15 * swell, storm * 0.7, 0.05)
        claw = rgb(0x0A090F) * (1 - smooth(1.62, 2.0, s * x))[:, None] + rgb(0x8E86B8) * smooth(1.62, 2.0, s * x)[:, None]
        for dz, dy, long in ((-0.13, 0.02, 1.96), (-0.02, 0.05, 2.04), (0.10, 0.02, 1.95)):
            k.add(tube(p, [(s * 1.50, -0.88, -0.06 + dz), (s * 1.74, -0.84 + dy, -0.08 + dz * 1.3), (s * long, -0.97, -0.10 + dz * 1.5)], [0.066, 0.05, 0.006]), claw, 0.03)
        k.add(tube(p, [(s * 1.42, -0.86, -0.18), (s * 1.54, -0.80, -0.38), (s * 1.66, -0.88, -0.50)], [0.06, 0.045, 0.006]), claw, 0.03)
        # 벼락 맞은 나무 같은 뿔
        k.on("Sprout" + end)
        bark = k.mix(0x0B0A0D, 0x3A3438, 0.05)
        for path, radii in (
            ([(0.42, 0.80, 0.02), (0.72, 1.18, 0.02), (0.78, 1.52, 0.10), (1.02, 1.82, 0.06), (1.04, 2.14, 0.16)], [0.13, 0.10, 0.075, 0.05, 0.005]),
            ([(0.72, 1.18, 0.02), (1.06, 1.32, -0.06), (1.26, 1.58, -0.04)], [0.075, 0.05, 0.005]),
            ([(0.78, 1.52, 0.10), (0.58, 1.76, 0.12), (0.62, 1.98, 0.08)], [0.06, 0.04, 0.005]),
        ):
            k.add(tube(p, [(s * bx, by, bz) for bx, by, bz in path], radii) + 0.014 * np.sin(y * 30 + a * 3) * noise(p, 0.07), bark, 0.03)
        k.paint(0.8 * smooth(1.75, 2.1, y), 0x8A80B4)
    # 사락일 때부터 두르던 목도리. 해지고 끝이 찢겼다.
    scarf = k.mix(0x18060B, 0x4A101C, 0.12)
    k.on("Body")
    for h, wide, slant in ((-0.70, 0.60, 0.05), (-0.82, 0.55, -0.05)):
        k.add(tube(p, [(wide * math.cos(u), h + slant * math.cos(u) + 0.03 * math.sin(u * 3), 0.03 + wide * 0.95 * math.sin(u)) for u in np.linspace(0, math.tau, 20)], [0.105] * 20) + 0.018 * np.sin(a * 17 + y * 22) + 0.006 * noise(p, 0.04), scarf, 0.02)
    k.limb("Body", "Scarf1", "Scarf2", soft=0.1)
    tail = tube(p * v(1, 1, 1.8), [(0.40, -0.76, -0.52 * 1.8), (0.58, -1.12, -0.64 * 1.8), (0.54, -1.66, -0.60 * 1.8)], [0.12, 0.15, 0.18]) * 0.55
    k.add(np.maximum(tail + 0.014 * np.sin(x * 40), -1.56 + 0.07 * np.sin(x * 34) + 0.05 * np.sin(x * 71) - y), scarf, 0.02)


out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("Cloud", cloud, (-2.2, -2.1, -1.6), (2.2, 2.35, 1.9), 0.022, 36000, BONES, shine=0.25)
# 모서리 빛까지 지워 얼굴 속을 온통 검게 한다.
spot, _, tint = skin_of(made[-1])
black = smooth(0.03, -0.01, face(spot) + 0.02)[:, None] * (spot[:, 2:] < -0.3)
made[-1].data.color_attributes["Color"].data.foreach_set("color", np.concatenate([tint * (1 - black) + 0.0008 * black, np.ones((len(spot), 1))], 1).astype(np.float32).ravel())
export(out)
if view:
    picture(view[0], {"Cloud": (0, 0)}, (0.35, 1.6, 3.4))
