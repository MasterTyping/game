"""두건이 벗겨진 꼬마 구름. 바닥은 -1.9다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/cloud.py -- \
    game/assets/cloud.glb [미리보기.png]
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *

BONES = {
    "Hips": (None, (0, -1.15, 0)), "Body": ("Hips", (0, -1.0, 0)), "Head": ("Body", (0, -0.62, 0.05)),
    "Top": ("Head", (0, 0.6, 0.1)), "Curl": ("Head", (0.0, 0.9, -0.72)), "Stem": ("Top", (0, 1.45, 0.1)),
    "Scarf1": ("Body", (0.5, -0.82, -0.62)), "Scarf2": ("Scarf1", (0.62, -1.15, -0.82)),
}
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {"Puff" + end: ("Head", (s * 0.7, -0.05, 0.1)), "Sprout" + end: ("Stem", (s * 0.03, 1.84, 0.1)),
              "Arm" + end: ("Body", (s * 0.6, -0.9, -0.05)), "Fore" + end: ("Arm" + end, (s * 1.0, -0.9, -0.05)), "Hand" + end: ("Fore" + end, (s * 1.32, -0.9, -0.05)),
              "Foot" + end: ("Hips", (s * 0.34, -1.42, 0))}


def cloud(k):
    p = k.p
    puff = k.mix(0xC9C2EE, 0xFFFFFF, 0.6, 0.4)

    def lump(spots, blend=0.14):
        for x, y, z, size in spots:
            k.add(ball(p, (x, y, z), (size, size * 0.93, size)), puff, blend)

    # 머리만 한 뭉게구름과 그 밑의 작은 몸
    k.on("Head")
    lump([(0, 0.1, 0, 2.15), (0, 0.25, 0.65, 1.6), (0, -0.3, 0.45, 1.2)])
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Puff" + end)
        lump([(s * 0.92, -0.08, 0.12, 1.12), (s * 1.2, 0.28, 0.12, 0.78), (s * 0.78, 0.22, 0.72, 1.1)])
    k.on("Top")
    lump([(-0.62, 0.72, 0.15, 1.15), (0.6, 0.78, 0.1, 1.2), (0, 1.04, 0.1, 1.15)])
    k.paint(0.55 * smooth(-0.2, -0.75, p[:, 1]), 0xA79BDC)
    if k.bones:
        # 턱 밑은 차츰 몸을 따라, 고개를 젖혀도 목도리에서 찢어지지 않는다.
        k.on("Body")
        chin = smooth(-0.3, -0.72, p[:, 1])[:, None]
        k.w = k.w * (1 - chin) + k.hold * chin
    k.on("Body")
    k.add(ball(p, (0, -1.08, 0.04), (1.3, 0.98, 1.16)), puff, 0.06)
    k.on("Hips")
    lump([(0.28, -1.28, 0.06, 0.74), (-0.28, -1.28, 0.06, 0.74), (0, -1.2, 0.42, 0.6)], 0.12)
    k.paint(0.6 * smooth(-1.0, -1.6, p[:, 1]), 0xA79BDC)
    for s, end in ((1, "R"), (-1, "L")):
        # 대롱거리는 발과 통통한 팔
        k.on("Foot" + end)
        k.add(ball(p, (s * 0.35, -1.68, -0.1), (0.46, 0.42, 0.62)), k.mix(0xB9AEE6, 0xF4F0FF, 0.3, 0.2), 0.08)
        k.limb("Body", "Arm" + end, "Fore" + end, "Hand" + end, soft=0.12)
        k.add(tube(p, [(s * 0.5, -0.92, -0.05), (s * 0.95, -0.9, -0.05), (s * 1.3, -0.9, -0.05)], [0.25, 0.27, 0.22]), puff, 0.05)
        k.on("Hand" + end)
        k.add(ball(p, (s * 1.5, -0.9, -0.05), (0.62, 0.56, 0.6)), puff, 0.05)
        k.add(ball(p, (s * 1.46, -0.82, -0.3), (0.24, 0.24, 0.26)), puff, 0.06)
        for z in (-0.13, 0.06, 0.24):
            k.add(ball(p, (s * 1.72, -0.91, z - 0.08), (0.24, 0.24, 0.2)), puff, 0.06)
    # 소용돌이 앞머리와 볼
    k.on("Curl")
    # 눈썹 위에서 이마의 둥근 면을 따라 작게 말려 붙는다.
    swirl = [((0.04 + 0.027 * i) * math.cos(i * 0.62), 0.9 + (0.04 + 0.027 * i) * math.sin(i * 0.62)) for i in range(10)]
    swirl = [(x, y, -max(0.04 + math.sqrt(max(0, 1.1**2 - x * x - (y - 0.1) ** 2)), math.sqrt(0.58**2 - x * x - (y - 1.04) ** 2) - 0.1)) for x, y in swirl]
    k.add(tube(p, swirl, [0.04, *[0.065] * 8, 0.04]), puff, 0.06)
    for s in (-1, 1):
        k.paint(0.7 * smooth(0.25, 0.06, np.linalg.norm(p - v(s * 0.74, -0.15, -0.8), axis=1)), 0xF286AC)
    # 도둑일 때부터 두르던 목도리
    scarf = k.mix(0x9A2A5C, 0xE8639A, 0.2)
    a = np.arctan2(p[:, 2], p[:, 0])
    k.on("Body")
    k.add(tube(p, [(0.68 * math.cos(t), -0.74 + 0.04 * math.sin(t * 3), 0.03 + 0.66 * math.sin(t)) for t in np.linspace(0, math.tau, 20)], [0.16] * 20) + 0.022 * np.sin(a * 16 + p[:, 1] * 9), scarf)
    k.limb("Body", "Scarf1", "Scarf2", soft=0.1)
    k.add(tube(p, [(0.46, -0.78, -0.58), (0.6, -1.12, -0.82), (0.56, -1.55, -0.86)], [0.14, 0.14, 0.17]) + 0.02 * np.sin(p[:, 0] * 36), scarf)
    k.paint(smooth(0.045, 0.025, np.abs(p[:, 1] + 1.48)) * (p[:, 2] < -0.62) * (p[:, 0] > 0.3), 0xF7D27A)
    # 머리에 돋은 새싹
    k.on("Stem")
    k.add(tube(p, [(0, 1.45, 0.1), (0.03, 1.7, 0.1), (0, 1.92, 0.1)], [0.06, 0.045, 0.04]), 0x4F9E3C)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Sprout" + end)
        leaf = tube(p, [(s * 0.03, 1.88, 0.1), (s * 0.28, 2.08, 0.08), (s * 0.58, 2.1, 0.05)], [0.04, 0.15, 0.015])
        k.add(np.maximum(leaf, np.abs(p[:, 2] - 0.08) - 0.05), k.mix(0x5FB23E, 0xA6E06A, 0.2), 0.02)


out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("Cloud", cloud, (-2.1, -2.1, -1.5), (2.1, 2.5, 1.8), 0.026, 20000, BONES)
export(out)
if view:
    picture(view[0], {"Cloud": (0, 0)}, (0.35, 1.6, 3.4))
