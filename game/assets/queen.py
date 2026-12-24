"""반짝. 수정꽃 여왕이다. 바닥은 -1.7이고 발끝은 그 위에 떠 있다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/queen.py -- \
    game/assets/queen.glb [미리보기.png]

눈과 눈썹과 입, 치마와 얼굴 뒤의 꽃잎, 왕관과 손거울은 게임이 뼈에 붙여 그린다.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *

# 왕관의 축은 머리 한가운데라, 기울면 머리카락 위를 미끄러질 뿐 들뜨지 않는다.
BONES = {
    "Hips": (None, (0, -0.25, 0)),
    # 꽃잎 치마의 두 겹. 게임이 붙이는 꽃잎이 이 뼈를 따라 저마다 늦게 기운다.
    "Skirt1": ("Hips", (0, -0.3, 0)), "Skirt2": ("Skirt1", (0, -0.3, 0)),
    "Spine": ("Hips", (0, 0.0, 0)), "Chest": ("Spine", (0, 0.22, 0)), "Head": ("Chest", (0, 0.6, 0)), "Crown": ("Head", (0, 1.2, 0.04)),
    "HairB1": ("Head", (0, 0.86, 0.46)), "HairB2": ("HairB1", (0, 0.34, 0.6)),
}
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {"Arm" + end: ("Chest", (s * 0.34, 0.42, 0)), "Fore" + end: ("Arm" + end, (s * 0.76, 0.4, 0)), "Hand" + end: ("Fore" + end, (s * 1.17, 0.38, 0)),
              "Cuff" + end: ("Fore" + end, (s * 1.03, 0.3, 0)),
              "Thigh" + end: ("Hips", (s * 0.14, -0.4, 0)), "Shin" + end: ("Thigh" + end, (s * 0.145, -0.86, 0)), "Foot" + end: ("Shin" + end, (s * 0.145, -1.32, 0.02)),
              "Hair" + end + "1": ("Head", (s * 0.6, 1.04, 0.08)), "Hair" + end + "2": ("Hair" + end + "1", (s * 0.68, 0.66, 0.1)), "Hair" + end + "3": ("Hair" + end + "2", (s * 0.67, 0.28, 0.08))}


def leg(k, s, end):
    p = k.p
    x = s * 0.145
    k.limb("Hips", "Thigh" + end, "Shin" + end, "Foot" + end, soft=0.07)
    k.add(tube(p, [(s * 0.13, -0.34, 0), (x, -0.62, -0.01), (x, -0.86, -0.01), (x, -1.04, 0.025), (x, -1.34, 0.02)], [0.12, 0.1, 0.075, 0.08, 0.052]), k.mix(0xF3C2D4, 0xFFEAF0, 0.2, 0.3), 0.03)
    # 허벅지의 꽃 띠
    k.add(ring(p, (x, -0.78, -0.01), (0, 1, 0), 0.082, 0.02), 0xF3C65B)
    # 뾰족구두. 발끝은 앞을 보고, 발목 끈에 수정이 달렸다.
    k.on("Foot" + end)
    shoe = k.mix(0x9E2F78, 0xEE6FB0, 0.12)
    k.add(tube(p, [(x, -1.38, 0.05), (x, -1.43, -0.1), (x, -1.47, -0.24), (x, -1.45, -0.4)], [0.075, 0.075, 0.05, 0.014]), shoe, 0.03)
    k.add(tube(p, [(x, -1.4, 0.09), (x, -1.53, 0.11)], [0.045, 0.02]), 0xF3C65B)
    k.add(ring(p, (x, -1.3, 0.02), (0, 1, 0), 0.055, 0.02), 0xF3C65B)
    k.add(ball(p, (x, -1.31, -0.06), (0.08, 0.1, 0.07)), 0x4FD8CC)


def arm(k, s, end):
    p = k.p
    skin = k.mix(0xF9CFCB, 0xFFEDE3, 0.4, 0.6)
    k.limb("Chest", "Arm" + end, "Fore" + end, "Hand" + end, soft=0.08)
    k.add(tube(p, [(s * 0.3, 0.42, 0), (s * 0.76, 0.4, 0), (s * 1.19, 0.38, 0)], [0.09, 0.075, 0.055]), skin, 0.03)
    k.add(np.maximum(tube(p, [(s * 0.3, 0.42, 0), (s * 0.76, 0.4, 0), (s * 0.94, 0.39, 0)], [0.105, 0.095, 0.1]) + 0.008 * np.sin(p[:, 0] * 50), np.abs(p[:, 0]) - 0.94), k.mix(0x5A3AA6, 0x9A6FE0, 0.2), 0.03)
    # 나팔꽃 소매. 아래쪽은 따로 늘어진다.
    x, down = np.abs(p[:, 0]), smooth(0.42, 0.12, p[:, 1])
    a, r = np.arctan2(p[:, 2], p[:, 1] - 0.39), np.hypot(p[:, 1] - 0.39, p[:, 2])
    wide = 0.085 + (0.15 + 0.06 * down) * smooth(0.8, 1.15, x) + 0.012 * np.cos(a * 7)
    lip = 1.11 + 0.035 * np.cos(a * 7) + 0.07 * down
    if k.bones:
        order, loose = list(k.bones), down * smooth(0.87, 1.07, x) * 0.9
        k.hold *= (1 - loose)[:, None]
        k.hold[:, order.index("Cuff" + end)] = loose
    cuff = np.maximum(np.maximum(np.abs(r - wide) - 0.024, x - lip), 0.82 - x) * 0.8
    cuff = np.where(p[:, 0] * s > 0, cuff, 9.0)
    k.add(cuff, k.mix(0xC2447F, 0xF9A3CB, 0.15), 0.02)
    k.paint(smooth(0.05, 0.035, lip - x) * (cuff < 0.02), 0xF3C65B)
    # 봉긋한 어깨
    k.on("Arm" + end)
    k.add(ball(p, (s * 0.38, 0.41, 0), (0.4, 0.38, 0.4)) + 0.016 * np.sin(np.arctan2(p[:, 2], p[:, 1] - 0.41) * 9), k.mix(0xC2447F, 0xF58DBC, 0.15), 0.04)
    k.add(ring(p, (s * 0.555, 0.408, 0), (1, 0, 0), 0.115, 0.026), 0xE8B23E)
    k.limb("Fore" + end, "Hand" + end, soft=0.04)
    if s > 0:
        # 거울 자루(x 1.29, z -0.08)를 감아쥔 손
        k.add(ball(p, (1.24, 0.38, -0.01), (0.22, 0.25, 0.19)), skin, 0.05)
        for i, far in enumerate((0.0, 0.018, 0.014, -0.006)):
            y = 0.468 - i * 0.06
            k.add(tube(p, [(1.26, y, 0.02), (1.35 + far, y, -0.02), (1.355 + far, y, -0.11), (1.3, y, -0.165), (1.23, y, -0.15)], [0.04, 0.041, 0.038, 0.035, 0.028]), skin, 0.02)
        k.add(tube(p, [(1.19, 0.42, -0.06), (1.2, 0.485, -0.13), (1.27, 0.5, -0.17)], [0.05, 0.042, 0.032]), skin, 0.03)
    else:
        # 우아하게 편 손. 손바닥은 아래를 본다.
        k.add(ball(p, (-1.26, 0.38, 0), (0.24, 0.13, 0.22)), skin, 0.04)
        for i, long in enumerate((0.17, 0.2, 0.19, 0.14)):
            z = -0.078 + i * 0.053
            k.add(tube(p, [(-1.31, 0.385, z), (-1.33 - long * 0.5, 0.4, z * 1.25), (-1.33 - long, 0.375 + 0.012 * i, z * 1.5)], [0.042, 0.037, 0.024]), skin, 0.014)
        k.add(tube(p, [(-1.20, 0.375, -0.06), (-1.27, 0.36, -0.16), (-1.35, 0.35, -0.19)], [0.045, 0.038, 0.026]), skin, 0.02)


def queen(k):
    p = k.p
    around = np.arctan2(p[:, 2], p[:, 0])
    # 속치마와 꽃받침. 꽃잎 치마와 함께 기운다.
    k.on("Skirt1")
    k.add(lathe(p, [(0.2, -0.22), (0.34, -0.34), (0.46, -0.6)], 0.9, 12, 0.03, -0.25, -0.6), k.mix(0xE9A9D6, 0xFFE3F2, 0.12))
    for s, end in ((1, "R"), (-1, "L")):
        leg(k, s, end)
    k.limb("Hips", "Spine", "Chest", soft=0.12)
    dress = lathe(p, [(0.15, 0.62), (0.3, 0.47), (0.31, 0.36), (0.225, 0.08), (0.3, -0.16), (0.37, -0.34)], 0.85, 10, 0.025, 0.1, -0.35)
    k.add(dress, k.mix(0x5A3AA6, 0x9A6FE0, 0.25), 0.03)
    k.paint(smooth(0.03, 0.01, np.abs(p[:, 0]) - 0.02 - 0.02 * (np.sin(p[:, 1] * 40) > 0)) * (p[:, 2] < 0) * (p[:, 1] < 0.42) * (dress < 0.02), 0xF3C65B)
    k.add(ring(p, (0, 0.07, 0), (0, 1, 0), 0.225, 0.05), 0xE8B23E)
    k.add(ball(p, (0, 0.07, -0.25), (0.17, 0.2, 0.1)), 0x4FD8CC)
    k.on("Skirt1")
    for i in range(9):
        a = math.tau * i / 9 + 0.17
        c, s = math.cos(a), math.sin(a)
        k.add(tube(p, [(0.24 * c, -0.2, 0.21 * s), (0.4 * c, -0.28, 0.36 * s), (0.55 * c, -0.47, 0.5 * s)], [0.07, 0.085, 0.012]), k.mix(0x23705E, 0x58B58A, 0.15), 0.02)
    # 목과 꽃받침 깃
    k.limb("Chest", "Head", soft=0.05)
    k.add(tube(p, [(0, 0.45, 0), (0, 0.75, 0)], [0.12, 0.12]), k.mix(0xF9CFCB, 0xFFEDE3, 0.4, 0.6))
    k.on("Chest")
    for i in range(10):
        a = math.tau * i / 10
        c, s = math.cos(a), math.sin(a)
        k.add(tube(p, [(0.14 * c, 0.5, 0.12 * s), (0.36 * c, 0.55, 0.32 * s), (0.5 * c, 0.46, 0.45 * s)], [0.075, 0.07, 0.015]), k.mix(0x23705E, 0x58B58A, 0.15), 0.02)
    for s, end in ((1, "R"), (-1, "L")):
        arm(k, s, end)
    # 얼굴
    k.on("Head")
    face = ball(p, (0, 1.12, -0.03), (1.12, 1.04, 0.98))
    k.add(face, k.mix(0xF9CFCB, 0xFFEDE3, 0.4, 0.6))
    for s in (-1, 1):
        k.paint(0.6 * smooth(0.17, 0.03, np.linalg.norm(p - v(s * 0.38, 0.97, -0.42), axis=1)), 0xE8648A)
        k.paint(0.55 * smooth(0.19, 0.06, np.linalg.norm((p - v(s * 0.27, 1.24, -0.46)) * v(1, 1.3, 1), axis=1)), 0x8D5FC4)
    k.add(ball(p, (0, 1.03, -0.52), (0.09, 0.08, 0.08)), 0xF3B9B4, 0.05)
    # 물결치는 머리카락
    hair = k.mix(0xA93A78, 0xF07FB4, 0.18)
    k.limb("Head", "HairB1", "HairB2", soft=0.14)
    for i in range(7):
        t = (i - 3) / 3
        lock = [(t * (0.42 + 0.05 * n) + 0.05 * math.sin(n * 1.3 + i), 1.25 - n * 0.2, 0.62 - 0.26 * t * t + 0.05 * math.cos(n * 1.4 + i * 2) + 0.02 * n) for n in range(8 - abs(i - 3) // 2)]
        thick = [0.15, 0.17, 0.17, 0.16, 0.15, 0.13, 0.09, 0.02][8 - len(lock):]
        k.add(tube(p, lock, thick) + 0.012 * np.sin(p[:, 0] * 46 + 3 * np.sin(p[:, 1] * 5)), hair, 0.05)
    k.on("Head")
    cap = np.maximum(ball(p, (0, 1.2, 0.07), (1.32, 1.22, 1.16)), -ball(p, (0, 1.02, -0.62), (1.04, 1.16, 0.9)))
    k.add(cap + 0.02 * np.sin(p[:, 0] * 24 + p[:, 1] * 6), hair, 0.05)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Head")
        k.add(tube(p, [(s * 0.02, 1.68, -0.34), (s * 0.34, 1.58, -0.50), (s * 0.57, 1.28, -0.40), (s * 0.60, 0.98, -0.24)], [0.10, 0.12, 0.09, 0.05]), hair, 0.05)
        k.limb("Head", *("Hair" + end + n for n in "123"), soft=0.1)
        lock = [(s * (0.6 + 0.09 * math.sin(i * 0.95)), 1.12 - i * 0.145, 0.08 + 0.08 * math.cos(i * 1.1)) for i in range(9)]
        k.add(tube(p, lock, [0.14, 0.16, 0.16, 0.15, 0.14, 0.13, 0.11, 0.08, 0.02]) + 0.014 * np.sin(p[:, 1] * 30 + p[:, 0] * 12), hair, 0.05)
        k.on("Head")
        k.add(ball(p, (s * 0.62, 1.42, -0.12), 0.24), 0x4FD8CC)
        for i in range(5):
            t = math.tau * i / 5
            k.add(ball(p, (s * 0.63, 1.42 + 0.14 * math.cos(t), -0.10 + 0.14 * math.sin(t)), (0.16, 0.17, 0.17)), 0xF7D27A)


out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("Queen", queen, (-1.7, -1.7, -0.75), (1.7, 2.0, 1.05), 0.018, 32000, BONES, face=((0, 1.08, -0.2), (1.1, 0.9, 1.0)))
export(out)
if view:
    picture(view[0], {"Queen": (0, 0)}, (0.35, 1.6, 3.4))
