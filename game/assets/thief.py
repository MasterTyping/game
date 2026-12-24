"""원소 도둑과, 훔친 쇠붙이로 만든 갑옷. 둘은 뼈대가 같다. 바닥은 -1.9다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/thief.py -- \
    game/assets/thief.glb [미리보기.png]
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *

BONES = {
    "Hips": (None, (0, -0.55, 0)), "Spine": ("Hips", (0, -0.35, 0)), "Chest": ("Spine", (0, -0.05, 0)), "Head": ("Chest", (0, 0.32, 0)),
    "Hood1": ("Head", (0.02, 1.72, 0.5)), "Hood2": ("Hood1", (0.12, 2.12, 1.05)),
    "Pouch": ("Hips", (0.66, -0.46, -0.52)),
    "Scarf1": ("Chest", (0.42, 0.2, 0.55)), "Scarf2": ("Scarf1", (0.62, 0.22, 1.12)), "Scarf3": ("Scarf2", (0.7, 0.14, 1.72)),
    "Tail1": ("Chest", (0.18, 0.16, 0.62)), "Tail2": ("Tail1", (0.12, -0.12, 1.08)),
}
# 옷자락은 둘레의 여섯 뼈를 따른다. 앞에서 오른쪽으로 돈다.
ROBE = ["Robe" + n for n in ("F", "FR", "BR", "B", "BL", "FL")]
for i, name in enumerate(ROBE):
    BONES[name] = ("Hips", (0.8 * math.sin(math.tau * i / 6), -0.6, -0.72 * math.cos(math.tau * i / 6)))
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {"Arm" + end: ("Chest", (s * 0.5, 0.02, 0)), "Fore" + end: ("Arm" + end, (s * 1.02, 0.02, 0)), "Hand" + end: ("Fore" + end, (s * 1.5, 0.02, 0)),
              "Foot" + end: ("Hips", (s * 0.36, -1.3, 0))}


def torso(k):
    """이제부터 붙이는 덩어리는 가슴에서 엉덩이까지 등뼈를 따르고, 그 아래는 옷자락의 뼈를 따른다."""
    k.skirt("Hips", *ROBE, top=-0.5, low=-1.3)
    if k.bones:
        order, y = list(k.bones), k.p[:, 1]
        up, chest = smooth(-0.55, -0.22, y), smooth(-0.2, 0.12, y)
        k.hold[:, order.index("Hips")] *= 1 - up
        k.hold[:, order.index("Spine")] = up * (1 - chest)
        k.hold[:, order.index("Chest")] = up * chest


def thief(k):
    p = k.p
    a = np.arctan2(p[:, 2], p[:, 0])
    cloth = k.mix(0x2A1E5C, 0x5E45A8, 0.35)
    gold = k.mix(0x8A5A1E, 0xE9B546, 0.12)
    # 옷자락 밑으로 나온 장화
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Foot" + end)
        leather = k.mix(0x5A3420, 0xA9683A, 0.14)
        k.add(tube(p, [(s * 0.32, -1.0, 0), (s * 0.36, -1.62, 0.02)], [0.17, 0.19]), leather)
        k.add(np.maximum(ball(p, (s * 0.37, -1.68, -0.14), (0.52, 0.5, 0.86)), -1.9 - p[:, 1]), leather, 0.08)
        k.add(ball(p, (s * 0.38, -1.52, -0.58), 0.17), gold, 0.03)
        k.add(ring(p, (s * 0.36, -1.44, 0.01), (0, 1, 0), 0.2, 0.05, 1.3), gold)
    # 품이 넓은 옷
    torso(k)
    hem = -1.42 + 0.16 * np.sin(a * 6) + 0.10 * np.sin(a * 11 + 1.0)
    robe = lathe(p, [(0.30, 0.55), (0.56, 0.22), (0.72, -0.3), (1.0, -0.95), (1.36, -1.9)], 0.9, 8, 0.09, 0.2, -1.5)
    robe = np.maximum(robe, hem - p[:, 1])
    # 속을 비워 옷자락이 날릴 때 안감이 보이게 한다.
    robe = np.maximum(robe, -(lathe(p, [(0.05, -0.8), (0.88, -1.0), (1.27, -2.0)], 0.9, 8, 0.09, 0.2, -1.5)))
    k.add(robe, cloth)
    k.paint(0.8 * smooth(0.22, 0.0, p[:, 1] - hem) * (robe < 0.03), 0x1A1238)
    k.paint(smooth(0.03, 0.015, np.abs(p[:, 1] - hem - 0.13)) * (robe < 0.03), 0xD9A441)
    for x, y, w in ((-0.5, -0.8, 0.19), (0.42, -1.02, 0.16)):
        near = np.maximum(np.abs(p[:, 0] - x), np.abs(p[:, 1] - y)) - w
        k.add(np.maximum(np.maximum(robe - 0.025, near), p[:, 2]), 0x3E8FA0)
        k.paint(smooth(0.02, 0.0, np.abs(near + 0.035)) * (np.sin((p[:, 0] + p[:, 1]) * 55) > 0) * (p[:, 2] < 0) * (robe < 0.03), 0xCDE8E4)
    # 허리끈과 훔친 원소 주머니
    torso(k)
    k.add(ring(p, (0, -0.42, 0), (0.05, 1, 0), 0.76, 0.075, 1.2), k.mix(0x6E4322, 0xB87A44, 0.12))
    k.add(ball(p, (0.0, -0.44, -0.76), (0.34, 0.3, 0.14)), 0xE8B23E)
    k.on("Pouch")
    sack = k.mix(0x7E5A34, 0xC99C60, 0.15)
    k.add(ball(p, (0.7, -0.76, -0.62), (0.5, 0.56, 0.46)), sack, 0.03)
    k.add(tube(p, [(0.69, -0.56, -0.6), (0.68, -0.42, -0.58)], [0.1, 0.17]), sack, 0.05)
    k.add(ring(p, (0.685, -0.52, -0.595), (0, 1, 0), 0.11, 0.04), 0xC2433B)
    # 넓은 소매와 큰 흰 장갑
    glove = k.mix(0xB9A9D6, 0xF7F0FF, 0.2)
    for s, end in ((1, "R"), (-1, "L")):
        arm, x = s * p[:, 0], p[:, 0]
        k.limb("Chest", "Arm" + end, "Fore" + end, soft=0.16)
        around = np.arctan2(p[:, 2], p[:, 1])
        sleeve = tube(p, [(s * 0.3, 0.04, 0), (s * 0.75, 0.02, 0), (s * 1.1, 0.01, 0), (s * 1.58, -0.05, 0)], [0.27, 0.25, 0.31, 0.47]) + 0.02 * np.cos(around * 7) * smooth(0.7, 1.4, arm)
        sleeve = np.maximum(sleeve, arm - 1.52)
        inside = np.maximum(tube(p, [(s * 1.05, 0.0, 0), (s * 1.6, -0.05, 0)], [0.16, 0.4]), 1.1 - arm)
        sleeve = np.maximum(sleeve, -inside)
        k.add(sleeve, cloth, 0.12)
        k.paint((inside < 0.03) * (arm < 1.505) * (sleeve < 0.03), 0x1A1238)
        k.paint(smooth(0.05, 0.03, np.abs(arm - 1.47)) * (sleeve < 0.03) * (inside > 0.03), 0xE0A53C)
        k.limb("Fore" + end, "Hand" + end, soft=0.1)
        k.add(tube(p, [(s * 1.08, 0.0, 0), (s * 1.6, 0.02, 0)], [0.13, 0.17]), glove)
        k.on("Hand" + end)
        k.add(ring(p, (s * 1.56, 0.02, 0), (1, 0, 0), 0.2, 0.065), gold)
        k.add(ball(p, (s * 1.82, 0.02, 0), (0.58, 0.44, 0.6)), glove, 0.05)
        for z, far in ((-0.19, 2.18), (0.0, 2.26), (0.19, 2.18)):
            k.add(tube(p, [(s * 1.95, 0.02, z * 0.8), (s * far, -0.04, z * 1.15)], [0.13, 0.115]), glove, 0.05)
        k.add(tube(p, [(s * 1.72, 0.0, -0.2), (s * 1.92, -0.03, -0.42)], [0.13, 0.105]), glove, 0.06)
        k.paint(0.7 * smooth(0.025, 0.01, np.minimum(np.abs(p[:, 2] - 0.09), np.abs(p[:, 2] + 0.09))) * (p[:, 1] > 0.12) * (np.abs(arm - 1.82) < 0.14), 0x8A78B0)
    # 목도리와 나부끼는 두 끝
    scarf = k.mix(0x9A2A5C, 0xE8639A, 0.2)
    k.on("Chest")
    k.add(tube(p, [(0.62 * math.cos(t), 0.2 + 0.05 * math.sin(t * 3), 0.58 * math.sin(t)) for t in np.linspace(0, math.tau, 20)], [0.2] * 20) + 0.025 * np.sin(a * 16 + p[:, 1] * 9), scarf)
    k.limb("Chest", "Scarf1", "Scarf2", "Scarf3", soft=0.16)
    k.add(tube(p, [(0.38, 0.2, 0.5), (0.62, 0.24, 1.12), (0.7, 0.14, 1.72), (0.86, 0.2, 2.35)], [0.17, 0.17, 0.2, 0.13]) + 0.02 * np.sin(p[:, 2] * 22), scarf, 0.05)
    k.paint(smooth(0.05, 0.03, np.abs(p[:, 2] - 2.12)) * (p[:, 0] > 0.55) * (p[:, 1] < 0.6), 0xF7D27A)
    k.limb("Chest", "Tail1", "Tail2", soft=0.14)
    k.add(tube(p, [(0.18, 0.18, 0.55), (0.12, -0.1, 1.08), (0.16, -0.16, 1.62)], [0.15, 0.16, 0.11]) + 0.015 * np.sin(p[:, 2] * 24), scarf, 0.05)
    # 두건. 앞을 도려내 그늘진 얼굴을 만든다.
    hood = ball(p, (0, 1.0, 0.08), (2.0, 1.84, 1.92)) + 0.02 * np.sin(np.arctan2(p[:, 0], p[:, 1] - 0.9) * 12 + p[:, 2] * 5) * smooth(0.5, 0.9, p[:, 1])
    rim = tube(p, [(0.74 * math.sin(t), 0.93 + 0.68 * math.cos(t), -0.68 - 0.06 * math.cos(t)) for t in np.linspace(0, math.tau, 24)], [0.09] * 24)
    # 두건을 몸에서 떼어 목도리 위에 얹는다. 붙어 있으면 고개를 젖힐 때 턱 밑이 혀처럼 늘어난다.
    k.cut(np.minimum(hood, rim) - 0.07, 0x1A1238)
    k.on("Head")
    k.add(hood, cloth)
    k.limb("Head", "Hood1", "Hood2", soft=0.2)
    k.add(tube(p, [(0, 1.42, 0.22), (0.02, 1.9, 0.58), (0.12, 2.14, 1.05), (0.24, 1.92, 1.5), (0.28, 1.66, 1.68)], [0.64, 0.38, 0.23, 0.13, 0.08]) + 0.02 * np.sin(p[:, 1] * 16 + p[:, 2] * 12), cloth, 0.3)
    k.on("Hood2")
    bell = np.linalg.norm(p - v(0.29, 1.5, 1.72), axis=1)
    k.add(bell - 0.19, 0xE8B23E)
    k.paint(smooth(0.04, 0.02, np.abs(p[:, 1] - 1.46)) * (bell < 0.23), 0x5E3A16)
    k.on("Head")
    k.cut(ball(p, (0, 0.92, -0.95), (1.44, 1.32, 1.3)), 0x120B26)
    k.add(ball(p, (0, 0.92, -0.32), (1.3, 1.2, 0.96)), 0x120B26)
    k.add(rim, gold, 0.04)


def thief_armor(k):
    """훔친 쇠붙이. 도둑의 옷 위에 덧입는다."""
    p = k.p
    iron = k.mix(0x4E5A6E, 0xA9B8CA, 0.16)
    gold = k.mix(0x8A5A1E, 0xE0A53C, 0.1)
    # 투구와 훔친 왕관
    k.on("Head")
    helm = np.maximum(ball(p, (0, 1.02, 0.08), (2.16, 2.0, 2.08)), 1.34 - p[:, 1] - 0.12 * np.cos(p[:, 0] * 4))
    k.add(np.maximum(helm, -ball(p, (0, 1.02, 0.08), (1.96, 1.82, 1.9))), iron)
    for i in range(5):
        t = math.pi * (i + 0.5) / 5
        k.add(tube(p, [(0.75 * math.cos(t), 1.62, -0.58 * math.sin(t)), (0.98 * math.cos(t), 2.22, -0.78 * math.sin(t))], [0.15, 0.02]), gold, 0.05)
    k.add(ball(p, (0, 1.6, -0.82), (0.24, 0.28, 0.16)), 0xC2433B)
    for s, end in ((1, "R"), (-1, "L")):
        # 어깨를 덮고 팔을 따라 도는 세 겹 판
        k.on("Arm" + end)
        for i in range(3):
            plate = ball(p, (s * (0.58 + i * 0.17), 0.02, 0), (0.86 - i * 0.08, 0.92 - i * 0.12, 0.98 - i * 0.12))
            inner = ball(p, (s * (0.58 + i * 0.17), 0.0, 0), (0.74 - i * 0.08, 0.78 - i * 0.12, 0.84 - i * 0.12))
            k.add(np.maximum(np.maximum(plate, -0.02 - p[:, 1]), np.maximum(-inner, s * (s * 0.42 - p[:, 0]))), iron)
        for z in (-0.2, 0.2):
            k.add(tube(p, [(s * 0.62, 0.42, z), (s * 0.7, 0.8, z * 1.5)], [0.1, 0.012]), 0xC2433B, 0.02)
        # 소매를 조인 쇠고리
        k.on("Fore" + end)
        k.add(ring(p, (s * 1.24, -0.01, 0), (1, 0, 0), 0.37, 0.07, 1.8), iron)
        for i in range(6):
            t = math.tau * i / 6
            k.add(ball(p, (s * 1.24, 0.43 * math.sin(t), 0.43 * math.cos(t)), 0.1), gold)
        k.on("Foot" + end)
        toe = ball(p, (s * 0.37, -1.67, -0.15), (0.6, 0.58, 0.94))
        k.add(np.maximum(np.maximum(toe, p[:, 2] + 0.2), -1.9 - p[:, 1]), iron)
    torso(k)
    chest = np.maximum(np.maximum(np.abs(p[:, 0]) - 0.5 + 0.12 * (p[:, 1] + 0.4) ** 2, np.abs(p[:, 1] + 0.4) - 0.42), np.abs(p[:, 2] + 0.86 - 0.35 * p[:, 0] ** 2) - 0.09) * 0.85
    k.add(chest, iron)
    k.add(ball(p, (0, -0.4, -0.94), 0.36), 0xC2433B)
    k.add(ring(p, (0, -0.4, -0.94), (0, 0, 1), 0.23, 0.055), gold)
    for x in (-0.38, 0.38):
        for y in (-0.1, -0.7):
            k.add(ball(p, (x, y, -0.93 + 0.35 * x * x), 0.11), 0xE0A53C)


out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("Thief", thief, (-2.6, -2.2, -1.5), (2.6, 2.7, 2.8), 0.028, 22000, BONES)
sculpt("ThiefArmor", thief_armor, (-1.8, -2.1, -1.5), (1.8, 2.6, 1.5), 0.024, 10000, BONES)
export(out)
if view:
    picture(view[0], {"Thief": (0, 0), "ThiefArmor": (6, 0)}, (0.35, 1.6, 3.4))
