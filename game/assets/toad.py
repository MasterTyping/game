"""째깍. 태엽으로 움직이는 두꺼비다. 바닥은 -1.4다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/toad.py -- \
    game/assets/toad.glb [미리보기.png]

팔다리는 관절이 깨끗이 굽도록 반쯤 편 채로 빚는다. 앉은 자세는 게임이 접어서 만든다.
눈과 눈썹, 배의 시계, 등의 태엽, 갑옷은 게임이 뼈에 붙여 그린다. 관절의 자리는 `src/toad.rs`의 다리 계산도 함께 쓴다.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *

BONES = {
    "Hips": (None, (0, -0.75, 0.4)), "Spine": ("Hips", (0, -0.5, 0.3)), "Belly": ("Spine", (0, -0.7, -0.1)),
    "Chest": ("Spine", (0, -0.15, 0.2)), "Key": ("Chest", (0, 0.05, 1.0)),
    "Head": ("Chest", (0, 0.2, 0.25)),
    "EyeR": ("Head", (0.72, 0.85, -0.25)), "EyeL": ("Head", (-0.72, 0.85, -0.25)),
    "CheekR": ("Head", (1.0, 0.3, -0.6)), "CheekL": ("Head", (-1.0, 0.3, -0.6)),
    "Jaw": ("Head", (0, 0.2, 0.0)), "Throat": ("Jaw", (0, -0.1, -0.55)),
    # 입안에 납작하게 누운 혀. 뼈 사이를 고르게 나눠 따르므로 멀리 뻗어도 고르게 늘어난다.
    "Tongue1": ("Jaw", (0, 0.17, -0.45)), "Tongue2": ("Tongue1", (0, 0.17, -0.75)), "Tongue3": ("Tongue2", (0, 0.17, -1.05)),
}
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {
        "Arm" + end: ("Chest", (s * 0.85, -0.3, -0.35)), "Fore" + end: ("Arm" + end, (s * 1.4, -0.5, -0.3)), "Hand" + end: ("Fore" + end, (s * 1.8, -0.88, -0.55)),
        "Thigh" + end: ("Hips", (s * 0.75, -0.7, 0.5)), "Shin" + end: ("Thigh" + end, (s * 1.5, -0.5, 0.42)), "Foot" + end: ("Shin" + end, (s * 1.85, -1.1, 0.85)),
    }

SKIN = (0x2F7257, 0x6CBF8E)
BRASS = (0x8A5A1E, 0xE0A53C)


def warts(k, spots):
    for x, y, z, size in spots:
        k.add(ball(k.p, (x, y, z), (size, size * 0.8, size)), 0x2F6A55, 0.1)
        k.paint(0.7 * smooth(size * 0.42, size * 0.1, np.linalg.norm(k.p - v(x, y + size * 0.25, z), axis=1)), 0x9AD596)


def paw(k, at, size, sole):
    """구리 장화. 발가락 셋이 앞을 본다. sole은 바닥의 높이다."""
    x, y, z = at
    shoe = k.mix(0x7E3F22, 0xC9764A, 0.2)
    k.add(tube(k.p, [(x, y, z), (x, sole + 0.17 * size, z - 0.2 * size)], [0.2 * size, 0.24 * size]), shoe, 0.05)
    k.add(ball(k.p, (x, sole + 0.15 * size, z - 0.3 * size), (0.62 * size, 0.3 * size, 0.8 * size)), shoe, 0.1)
    for i in (-1, 0, 1):
        tip = (x + i * 0.31 * size, sole + 0.145 * size, z - (0.78 - 0.1 * abs(i)) * size)
        k.add(tube(k.p, [(x, sole + 0.14 * size, z - 0.25 * size), tip], [0.13 * size, 0.1 * size]), shoe, 0.06)
        k.add(ball(k.p, tip, 0.29 * size), k.mix(0xA85B34, 0xE8A070, 0.2), 0.05)
    k.add(ring(k.p, (x, y + 0.02, z), (0, 1, 0), 0.19 * size, 0.055 * size, 1.4), 0xD79B35, 0.02)


def toad(k):
    p = k.p
    x, y, z = p.T
    skin, brass = k.mix(*SKIN, 0.4, 0.2), k.mix(*BRASS, 0.13)
    cream = k.mix(0xD9B878, 0xFBEBC0, 0.5, 0.8)
    # 등과 배
    k.limb("Hips", "Spine", "Chest", soft=0.22)
    back = ball(p, (0, -0.48, 0.35), (2.35, 1.66, 1.95))
    k.add(back, skin)
    k.on("Belly")
    belly = ball(p, (0, -0.68, -0.12), (2.1, 1.3, 1.95))
    k.add(belly, cream, 0.22)
    ribs = smooth(0.0, -0.4, z) * smooth(0.06, 0.0, belly)
    k.d += 0.016 * np.sin(y * 27 + np.cos(x * 2) * 2) * ribs
    k.paint(0.35 * smooth(0.3, -0.9, np.sin(y * 27 + np.cos(x * 2) * 2)) * ribs * (k.d < 0.05), 0xB98A52)
    # 태엽을 꽂는 자리
    k.on("Key")
    k.add(lathe((p - v(0, 0.0, 0.95)) @ np.array([[1, 0, 0], [0, 0.72, -0.69], [0, 0.69, 0.72]], np.float32), [(0.36, 0.46), (0.46, 0.34), (0.46, -0.2)]), brass, 0.03)

    # 머리. 입술 선 위는 머리, 아래는 턱을 따른다.
    lip = 0.13 + 0.09 * x * x + 0.02 * np.cos(x * 6)
    k.on("Head")
    if k.bones:
        order = list(k.bones)
        jaw = smooth(0.015, -0.015, y - lip) * smooth(0.12, -0.25, z)
        k.hold[:, order.index("Head")] = 1 - jaw
        k.hold[:, order.index("Jaw")] = jaw
    face = k.hold
    k.add(ball(p, (0, 0.52, -0.3), (2.86, 1.36, 2.3)), skin, 0.12)
    k.add(ball(p, (0, 0.13, -0.38), (2.6, 0.78, 2.12)), skin, 0.1)
    chin = smooth(0.03, -0.03, y - lip) * smooth(-0.1, -0.45, z)
    k.paint(chin * (y > -0.4), cream)
    # 울음주머니
    k.on("Throat")
    k.add(ball(p, (0, -0.13, -0.72), (1.55, 0.56, 1.2)), cream, 0.16)
    for s in (-1, 1):
        end = "L" if s < 0 else "R"
        k.on("Eye" + end)
        k.add(ball(p, (s * 0.72, 1.06, -0.4), (1.12, 1.1, 1.02)), skin, 0.2)
        k.on("Cheek" + end)
        # 볼이 입술 아래로 처지면 턱에 딸려 가므로 입술 선에서 자른다.
        k.add(np.maximum(ball(p, (s * 1.08, 0.46, -0.82), (0.72, 0.5, 0.66)), (lip + 0.04 - y) * 0.9), skin, 0.12)
        k.paint(0.65 * smooth(0.3, 0.06, np.linalg.norm(p - v(s * 1.2, 0.44, -1.12), axis=1)), 0xEE8570)
        k.on("Head")
        k.add(ball(p, (s * 0.15, 0.72, -1.4), (0.09, 0.07, 0.1)), 0x1C3630)
    k.on("Head")
    warts(k, [(0.1, 1.12, 0.1, 0.3), (-0.35, 0.98, 0.45, 0.36), (0.55, 0.85, 0.6, 0.3), (-0.95, 0.75, 0.35, 0.3), (1.12, 0.62, 0.25, 0.26), (0.2, 1.1, -0.45, 0.17), (-0.18, 1.12, -0.3, 0.14)])
    # 진짜로 벌어지는 입. 두 입술이 이어 붙지 않게 조금 벌려 빚고, 다물기는 게임이 턱을 들어 한다. 안으로 갈수록 넓다.
    deep = smooth(0.05, 0.22, -k.d)
    slit = np.maximum(np.abs(y - lip) - 0.034 - 0.03 * smooth(-0.3, -1.3, z) - 0.13 * deep, z + 0.3)
    k.cut(slit, k.mix(0x8E2236, 0xC2404E, 0.3))
    if k.w is not None:
        near = smooth(0.05, 0.02, slit)[:, None]
        k.w = k.w * (1 - near) + face * near
    # 혀
    if k.bones:
        k.hold = np.zeros((len(p), len(k.bones)), np.float32)
        along = np.clip((-0.45 - z) / 0.3, 0, 2)
        for i in range(3):
            k.hold[:, order.index(f"Tongue{i + 1}")] = np.clip(1 - np.abs(along - i), 0, 1)
    q = (p - v(0, 0.13, 0)) * v(1, 3, 1)
    k.add(tube(q, [(0, 0, -0.42), (0, 0, -0.75), (0, 0, -0.92)], [0.2, 0.25, 0.29]) / 3, k.mix(0xF0708A, 0xFFA8B4, 0.2), 0.01)
    # 턱의 경첩
    for s in (-1, 1):
        k.on("Head")
        k.add(ball(p, (s * 1.37, 0.3, -0.12), (0.16, 0.3, 0.3)), brass, 0.02)

    for s in (-1, 1):
        end = "L" if s < 0 else "R"
        # 뒷다리
        k.limb("Hips", "Thigh" + end, "Shin" + end, "Foot" + end, soft=0.13)
        k.add(tube(p, [(s * 0.72, -0.72, 0.52), (s * 1.08, -0.6, 0.48), (s * 1.5, -0.5, 0.42)], [0.38, 0.45, 0.27]), skin, 0.12)
        k.add(tube(p, [(s * 1.5, -0.5, 0.42), (s * 1.7, -0.84, 0.66), (s * 1.85, -1.1, 0.85)], [0.25, 0.2, 0.15]), skin, 0.08)
        warts(k, [(s * 1.1, -0.18, 0.5, 0.26), (s * 1.38, -0.25, 0.42, 0.18), (s * 1.2, -0.35, 0.8, 0.2)])
        k.on("Foot" + end)
        paw(k, (s * 1.85, -1.1, 0.85), 1.08, -1.38)
        # 앞다리
        k.limb("Chest", "Arm" + end, "Fore" + end, "Hand" + end, soft=0.11)
        k.add(tube(p, [(s * 0.8, -0.28, -0.32), (s * 1.4, -0.5, -0.3), (s * 1.8, -0.88, -0.55)], [0.25, 0.2, 0.15]), skin, 0.1)
        k.on("Hand" + end)
        paw(k, (s * 1.8, -0.88, -0.55), 0.78, -1.1)

    # 놋쇠 띠와 못. 다리에 딸려 늘어나지 않게 다리 다음에 두른다.
    k.limb("Hips", "Spine", "Chest", soft=0.22)
    strap = np.maximum(ball(p, (0, -0.44, 0.35), (2.62, 1.84, 2.22)), np.abs(z - 0.66) - 0.17)
    rim = smooth(0.03, 0.01, np.abs(np.abs(z - 0.66) - 0.13)) * (strap < k.d + 0.01) * (strap < 0.03)
    k.add(strap, brass, 0.02)
    k.paint(rim, 0x5E3A16)
    for a in np.radians((-4, 20, 44, 136, 160, 184)):
        k.add(ball(p, (1.27 * math.cos(a), -0.44 + 0.89 * math.sin(a), 0.66), 0.17), 0xF7D27A, 0.01)


out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("Toad", toad, (-2.5, -1.6, -1.8), (2.5, 1.9, 1.6), 0.026, 32000, BONES, face=((0, -0.35, -0.75), (2.7, 1.9, 1.5)))
export(out)
if view:
    picture(view[0], {"Toad": (0, 0)}, (0.35, 1.6, 3.4))
