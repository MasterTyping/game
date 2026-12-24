"""태엽 탑의 정령 넷. 가운데가 원점이고 발밑은 -0.6, 앞은 -z다. 몸은 너비 1.2, 높이 1.1~1.3쯤이고 장식도 원점에서 1.0을 넘지 않는다.
눈, 눈썹, 코, 입은 게임이 붙인다. 얼굴이 되는 공(FACE)의 자리와 크기는 `clock.rs`의 `Face::ball`과 같아야 한다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/critters/clock.py -- \
    game/assets/critters/clock.glb [미리보기.png]
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from clay import *


def bend(a, b, c, n=7):
    """b 쪽으로 휜 곡선 위의 점들."""
    return [tuple((1 - t) ** 2 * v(*a) + 2 * t * (1 - t) * v(*b) + t * t * v(*c)) for t in np.linspace(0, 1, n)]


def lick(p, a, b, c, fat):
    """끝이 뾰족하게 휘는 불의 혀. 밑동에서 끝까지의 0~1도 준다."""
    path, r = bend(a, b, c), [fat * (1 - t) ** 0.75 + 0.008 for t in np.linspace(0, 1, 7)]
    way = v(*c) - v(*a)
    return tube(p, path, r), np.clip((p - v(*a)) @ way / (way @ way), 0, 1)


def shard(p, a, b, r, sides=5):
    """b가 뾰족한 각진 조각."""
    a, b = v(*a), v(*b)
    long = np.linalg.norm(b - a)
    axis = (b - a) / long
    u = np.cross(axis, v(0.3, 0.1, 1))
    u /= np.linalg.norm(u)
    w, q = np.cross(axis, u), p - a
    h = q @ axis
    around = [(q @ u) * math.cos(t) + (q @ w) * math.sin(t) for t in np.arange(sides) * math.tau / sides]
    side = (np.max(around, 0) - r * (1 - h / long)) / math.hypot(1, r / long)
    return np.maximum(side, -h - r)


def fade(t, *colors):
    """t가 0에서 1로 가며 바뀌는 색."""
    at = np.linspace(0, 1, len(colors))
    table = np.stack([rgb(c) for c in colors])
    return np.stack([np.interp(t, at, table[:, i]) for i in range(3)], 1).astype(np.float32)


def blush(k, x, y, color, strength=0.5, size=0.13):
    for s in (1, -1):
        k.paint(strength * smooth(1.0, 0.15, np.hypot((k.p[:, 0] - s * x) / size, (k.p[:, 1] - y) / size / 0.62)) * (k.p[:, 2] < 0), color)


# ---- 불씨. 제 꼬리로 몸을 데우는 다람쥐다. 꼬리가 타오르는 불이다.

EMBER_FACE = (0, 0.12, -0.10), (1.12, 0.84, 0.90)
EMBER = {
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.36, 0.10)), "Head": ("Body", (0, -0.10, 0.0)),
    "Tail1": ("Body", (0.02, -0.38, 0.44)), "Tail2": ("Tail1", (0.14, -0.06, 0.69)), "Tail3": ("Tail2", (0.18, 0.32, 0.62)), "Tail4": ("Tail3", (0.06, 0.66, 0.38)),
}
for s, end in ((1, "R"), (-1, "L")):
    EMBER |= {"Ear" + end: ("Head", (s * 0.32, 0.44, -0.06)), "Arm" + end: ("Body", (s * 0.32, -0.20, -0.26)),
              "Leg" + end: ("Body", (s * 0.32, -0.40, 0.12))}


def ember(k):
    p = k.p
    x, y, z = p.T
    k.limb("Tail1", "Tail2", "Tail3", "Tail4", soft=0.12)
    path = [(0, -0.40, 0.32), (0.05, -0.35, 0.54), (0.12, -0.16, 0.68), (0.18, 0.12, 0.69), (0.17, 0.39, 0.59), (0.07, 0.63, 0.45), (-0.09, 0.77, 0.30), (-0.24, 0.72, 0.24)]
    glow = fade((y + 0.4) / 1.25 + 0.10 * noise(p, 0.16), 0xC8451C, 0xEE7A22, 0xFBB23A, 0xFFE27C)
    k.add(tube(p, path, [0.12, 0.15, 0.19, 0.22, 0.235, 0.21, 0.13, 0.03]), glow)
    # 꼬리에서 갈라져 나오는 불의 혀
    for a, b, c, fat in [((0.26, 0.02, 0.70), (0.50, 0.10, 0.70), (0.56, 0.38, 0.58), 0.14), ((0.27, 0.40, 0.57), (0.54, 0.52, 0.48), (0.50, 0.78, 0.30), 0.14),
                         ((0.04, -0.12, 0.71), (-0.14, -0.02, 0.76), (-0.22, 0.24, 0.70), 0.13), ((0.04, 0.26, 0.64), (-0.16, 0.36, 0.67), (-0.26, 0.58, 0.54), 0.13),
                         ((0.16, 0.62, 0.42), (0.30, 0.82, 0.40), (0.20, 0.98, 0.22), 0.13), ((-0.05, 0.74, 0.32), (-0.02, 0.92, 0.30), (-0.14, 0.99, 0.12), 0.09)]:
        d, t = lick(p, a, b, c, fat)
        k.add(d, fade(t * 0.75 + 0.25, 0xEE7A22, 0xFBB23A, 0xFFE27C, 0xFFF3BE), 0.09)
    k.on("Body")
    fur = fade(smooth(-0.5, 0.45, y), 0xE9812E, 0xF6A848)
    k.add(ball(p, (0, -0.24, 0.06), (0.92, 0.70, 0.80)), fur, 0.05)
    k.paint(smooth(0.30, 0.20, np.hypot(x, (y + 0.32) * 0.9)) * (z < 0), 0xFFE9BE)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Leg" + end)
        k.add(ball(p, (s * 0.35, -0.37, 0.12), (0.36, 0.40, 0.50)), fur * 0.96, 0.05)
        k.add(np.maximum(ball(p, (s * 0.33, -0.545, -0.12), (0.22, 0.15, 0.36)), -0.6 - y), rgb(0xB9501F) * np.ones_like(p), 0.05)
    k.on("Head")
    k.add(ball(p, *EMBER_FACE), fur, 0.07)
    # 볼주머니와, 눈 위까지 이어지는 밝은 낯
    for s in (1, -1):
        k.add(ball(p, (s * 0.33, -0.05, -0.20), (0.44, 0.40, 0.44)), fur, 0.10)
    k.paint(0.9 * smooth(0.03, -0.05, np.minimum(ball(p, (0.20, 0.08, -0.5), (0.52, 0.52, 0.9)), ball(p, (-0.20, 0.08, -0.5), (0.52, 0.52, 0.9)))) * (z < -0.05), 0xFFE3AE)
    blush(k, 0.36, -0.06, 0xF0683C, 0.75, 0.17)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Ear" + end)
        k.add(turned(p, (s * 0.38, 0.47, -0.06), (0, 0, -s * 32), lambda q: ball(q, (0, 0, 0), (0.29, 0.31, 0.16))), fur * 0.95, 0.05)
        k.paint(smooth(0.02, -0.02, turned(p, (s * 0.38, 0.47, -0.13), (0, 0, -s * 32), lambda q: ball(q, (0, 0, 0), (0.20, 0.19, 0.12)))), 0xC9502A)
        k.on("Arm" + end)
        k.add(tube(p, [(s * 0.33, -0.22, -0.26), (s * 0.29, -0.33, -0.38), (s * 0.16, -0.33, -0.46)], [0.085, 0.08, 0.075]), fur * 0.97, 0.03)
        k.paint(smooth(0.24, 0.17, s * x) * smooth(-0.22, -0.27, y) * smooth(-0.36, -0.41, z), 0xB9501F)


# ---- 김. 뭉게구름을 등에 진 달팽이다. 꼭대기의 굴뚝으로 김을 뿜는다.

STEAM_FACE = (0, -0.10, -0.32), (0.90, 0.80, 0.72)
STEAM = {
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.46, 0.08)), "Head": ("Body", (0, -0.26, -0.14)), "Tail": ("Body", (0, -0.50, 0.44)),
    "Shell": ("Body", (0, -0.16, 0.20)), "Top": ("Shell", (0, 0.40, 0.20)), "PuffR": ("Shell", (0.36, 0.12, 0.20)), "PuffL": ("Shell", (-0.36, 0.12, 0.20)),
}
for s, end in ((1, "R"), (-1, "L")):
    STEAM |= {"Stalk" + end: ("Head", (s * 0.19, 0.20, -0.42)), "Bud" + end: ("Stalk" + end, (s * 0.25, 0.42, -0.50))}


def steam(k):
    p = k.p
    x, y, z = p.T
    skin = fade(smooth(-0.55, 0.30, y), 0xB9747C, 0xE2A79C, 0xF0C4AE)
    k.limb("Body", "Tail", soft=0.14)
    # 물결치는 발
    hem = 0.022 * np.sin(np.arctan2(z - 0.05, x) * 13)
    k.add(np.maximum(ball(p, (0, -0.46, 0.06), (0.94, 0.32, 1.34)) - hem * smooth(-0.40, -0.52, y), -0.6 - y), skin)
    k.add(np.maximum(tube(p, [(0, -0.48, 0.40), (0, -0.52, 0.68), (0.05, -0.50, 0.84)], [0.17, 0.09, 0.03]), -0.6 - y), skin, 0.08)
    # 구름 껍데기. 큰 덩이에 작은 덩이가 겹겹이 붙는다.
    cloud = fade(smooth(-0.35, 0.60, y + 0.08 * noise(p, 0.2)), 0x8E7CA4, 0xC2A9BC, 0xDCC8C6, 0xE8DDD0)
    k.on("Shell")
    k.add(ball(p, (0, 0.10, 0.22), (0.96, 0.92, 0.84)), cloud, 0.03)
    for at, size in [((0, 0.32, -0.08), 0.44), ((0.26, 0.30, -0.02), 0.36), ((-0.26, 0.30, -0.02), 0.36), ((0.0, 0.08, 0.58), 0.46), ((0.26, 0.28, 0.46), 0.40), ((-0.26, 0.28, 0.46), 0.40),
                     ((0.24, -0.14, 0.50), 0.38), ((-0.24, -0.14, 0.50), 0.38)]:
        k.add(ball(p, at, size), cloud, 0.025)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Puff" + end)
        k.add(ball(p, (s * 0.44, 0.08, 0.20), (0.36, 0.58, 0.58)), cloud, 0.03)
        # 옆구리에 말린 소용돌이
        a, r = np.arctan2(y - 0.08, (z - 0.20) * -1), np.hypot(y - 0.08, z - 0.20)
        coil = np.abs(((r / 0.105 - a / math.tau) + 0.5) % 1 - 0.5) * 0.105
        k.add(ball(p, (s * 0.545, 0.08, 0.20), (0.24, 0.50, 0.50)) + 0.030 * smooth(0.026, 0.006, coil), cloud, 0.02)
        k.paint(0.75 * smooth(0.024, 0.006, coil) * smooth(0.25, 0.20, r) * (s * x > 0.48), 0xA982A8)
        k.add(ball(p, (s * 0.46, -0.16, 0.10), 0.30), cloud, 0.025)
    k.on("Top")
    for at, size in [((0, 0.50, 0.20), 0.46), ((0.17, 0.46, 0.14), 0.28), ((-0.17, 0.46, 0.24), 0.28)]:
        k.add(ball(p, at, size), cloud, 0.03)
    # 놋쇠 굴뚝
    k.add(np.maximum(tube(p, [(0, 0.62, 0.20), (0, 0.80, 0.20)], [0.10, 0.125]), y - 0.80), 0xC98A45, 0.02)
    k.cut(tube(p, [(0, 0.72, 0.20), (0, 0.95, 0.20)], [0.055, 0.085]), 0x6A3B34)
    k.on("Head")
    k.add(ball(p, *STEAM_FACE), skin, 0.06)
    k.paint(0.7 * smooth(0.36, 0.12, np.hypot(x, (y + 0.24) * 1.3)) * (z < -0.4), 0xFBE0C6)
    blush(k, 0.31, -0.20, 0xE0607A, 0.7, 0.13)
    for s, end in ((1, "R"), (-1, "L")):
        k.limb("Head", "Stalk" + end, "Bud" + end, soft=0.05)
        k.add(tube(p, [(s * 0.18, 0.16, -0.40), (s * 0.22, 0.34, -0.47), (s * 0.27, 0.46, -0.52)], [0.07, 0.048, 0.045]), skin, 0.05)
        k.on("Bud" + end)
        k.add(ball(p, (s * 0.28, 0.50, -0.53), 0.17), 0xFFF1E2, 0.02)


# ---- 들불. 뿔과 갈기가 타오르는 염소다. 위는 온통 날 선 불이다.

GOAT_FACE = (0, 0.06, -0.22), (0.92, 0.82, 0.76)
GOAT = {
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.16, 0.22)), "Head": ("Body", (0, -0.02, -0.02)),
    "Crest": ("Head", (0, 0.40, -0.18)), "Mane": ("Body", (0, 0.14, 0.34)), "Tail": ("Body", (0, 0.0, 0.62)), "Beard": ("Head", (0, -0.28, -0.44)),
}
for s, end in ((1, "R"), (-1, "L")):
    GOAT |= {"Horn" + end: ("Head", (s * 0.22, 0.36, -0.20)), "Tip" + end: ("Horn" + end, (s * 0.42, 0.60, -0.16)), "Ear" + end: ("Head", (s * 0.42, 0.14, -0.14)),
             "Fore" + end: ("Body", (s * 0.25, -0.26, 0.02)), "Hind" + end: ("Body", (s * 0.25, -0.26, 0.44))}


def goat(k):
    p = k.p
    x, y, z = p.T
    hide = fade(smooth(-0.45, 0.40, y + 0.05 * noise(p, 0.15)), 0x3A0E0C, 0x8E1D18, 0xCB3524)
    flame = (0xC42A1C, 0xF25A1E, 0xFF9A2A, 0xFFE070)
    k.on("Body")
    k.add(ball(p, (0, -0.08, 0.24), (0.86, 0.66, 0.90)), hide)
    k.on("Mane")
    for a, b, c, fat in [((0, 0.16, 0.14), (0, 0.44, 0.10), (0, 0.66, 0.34), 0.13), ((0, 0.12, 0.40), (0, 0.38, 0.42), (0, 0.48, 0.70), 0.12),
                         ((0.20, 0.12, 0.26), (0.32, 0.32, 0.26), (0.36, 0.48, 0.48), 0.11), ((-0.20, 0.12, 0.26), (-0.32, 0.32, 0.26), (-0.36, 0.48, 0.48), 0.11)]:
        d, t = lick(p, a, b, c, fat)
        k.add(d, fade(t, *flame), 0.05)
    k.on("Tail")
    for a, b, c, fat in [((0, -0.04, 0.58), (0, 0.02, 0.84), (0.02, 0.26, 0.86), 0.11), ((0, -0.08, 0.60), (0.06, -0.10, 0.84), (0.10, 0.06, 0.92), 0.08)]:
        d, t = lick(p, a, b, c, fat)
        k.add(d, fade(t, *flame), 0.05)
    for s, end in ((1, "R"), (-1, "L")):
        for name, at in (("Fore", 0.0), ("Hind", 0.46)):
            k.on(name + end)
            k.add(tube(p, [(s * 0.25, -0.22, at + 0.02), (s * 0.27, -0.40, at - 0.01), (s * 0.27, -0.50, at)], [0.15, 0.085, 0.075]), hide, 0.05)
            k.add(np.maximum(tube(p, [(s * 0.27, -0.49, at), (s * 0.27, -0.62, at - 0.02)], [0.085, 0.115]), -0.6 - y), 0x260A06, 0.012)
    k.on("Head")
    face = fade(smooth(-0.35, 0.38, y), 0xE8552A, 0xD93A22, 0xB4231F)
    k.add(ball(p, *GOAT_FACE), face, 0.05)
    k.add(ball(p, (0, -0.20, -0.22), (0.50, 0.40, 0.46)), face, 0.08)
    k.paint(0.55 * smooth(0.30, 0.06, np.hypot(x, (y + 0.16) * 1.2)) * (z < -0.3), 0xFF9448)
    # 눈가에서 귀로 치켜 올라간 그을음
    for s in (1, -1):
        k.paint(0.75 * smooth(0.055, 0.0, tube(p, [(s * 0.30, 0.10, -0.52), (s * 0.46, 0.26, -0.30)], [0.01, 0.05])), 0x5A1220)
    blush(k, 0.32, -0.08, 0xFF5A30, 0.6, 0.12)
    k.on("Beard")
    for s in (1, -1, 0):
        d, t = lick(p, (s * 0.06, -0.34, -0.36), (s * 0.10, -0.44, -0.46), (s * 0.10, -0.57 + abs(s) * 0.07, -0.40), 0.065)
        k.add(d, fade(t, *flame), 0.04)
    k.on("Crest")
    for a, b, c, fat in [((0, 0.38, -0.32), (0, 0.62, -0.42), (0.03, 0.80, -0.24), 0.10), ((0, 0.40, -0.12), (0, 0.72, -0.20), (0.0, 0.94, 0.02), 0.13), ((0, 0.32, 0.06), (0, 0.60, 0.06), (0, 0.76, 0.26), 0.11),
                         ((0.09, 0.38, -0.20), (0.16, 0.60, -0.24), (0.13, 0.74, -0.08), 0.08), ((-0.09, 0.38, -0.20), (-0.16, 0.60, -0.24), (-0.13, 0.74, -0.08), 0.08)]:
        d, t = lick(p, a, b, c, fat)
        k.add(d, fade(t, *flame), 0.05)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Ear" + end)
        d, t = lick(p, (s * 0.38, 0.14, -0.14), (s * 0.64, 0.20, -0.14), (s * 0.78, 0.04, -0.08), 0.10)
        k.add(d, fade(t, 0xB4231F, 0x7A1712, 0x3A0E0A), 0.05)
        # 숯이 된 뿔. 위로 갈수록 달아올라 끝이 희다.
        k.limb("Head", "Horn" + end, "Tip" + end, soft=0.07)
        path = bend((s * 0.20, 0.32, -0.20), (s * 0.60, 0.50, -0.26), (s * 0.40, 0.90, -0.06), 9)
        horn = tube(p, path, [0.125, 0.12, 0.108, 0.094, 0.08, 0.064, 0.046, 0.028, 0.008])
        k.add(horn + 0.007 * np.cos((y + abs(x) * 0.8) * 62), fade(smooth(0.34, 0.90, y), 0x34100C, 0x6E1A12, 0xF2541C, 0xFFD25A), 0.03)


# ---- 용암. 굳은 등딱지에 날 선 돌을 두른 게다. 틈으로 속불이 샌다.

CRAB_FACE = (0, -0.14, -0.10), (1.06, 0.72, 0.88)
CRAB = {"Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.22, 0.10)), "Shell": ("Body", (0, 0.06, 0.40))}
for s, end in ((1, "R"), (-1, "L")):
    CRAB |= {"Arm" + end: ("Body", (s * 0.46, -0.24, -0.16)), "Claw" + end: ("Arm" + end, (s * 0.66, -0.24, -0.34)), "Pinch" + end: ("Claw" + end, (s * 0.66, -0.14, -0.50))}
    CRAB |= {f"Leg{n}{end}": ("Body", (s * 0.44, -0.30, z)) for n, z in ((1, 0.06), (2, 0.26), (3, 0.44))}


def crab(k):
    p = k.p
    x, y, z = p.T
    rock = k.mix(0x2C110C, 0x4E2218, 0.16)
    # 굳은 껍질의 금
    crack = smooth(0.085, 0.02, np.abs(noise(p + v(0.3, 0.1, 0.2), 0.21)))
    ember = fade(smooth(-0.45, 0.25, y), 0xD8501E, 0xC23A20, 0x92242A)
    k.on("Body")
    k.add(ball(p, *CRAB_FACE), ember)
    k.add(np.maximum(ball(p, (0, -0.22, 0.14), (1.10, 0.62, 0.90)), -0.47 - y), ember * 0.7, 0.05)
    k.paint(0.55 * smooth(0.34, 0.08, np.hypot(x * 0.8, (y + 0.26) * 1.3)) * (z < -0.3), 0xFF8A34)
    blush(k, 0.36, -0.20, 0xFF5226, 0.6, 0.12)
    k.on("Shell")
    # 깎아 낸 면이 모여 돌이 된다. 앞은 눈 위에서 처마처럼 나온다.
    shell = ball(p, (0, 0.02, 0.12), (1.26, 0.82, 1.18))
    for n in [(0.5, 0.8, 0.3), (-0.55, 0.75, 0.25), (0.85, 0.35, 0.3), (-0.8, 0.4, 0.35), (0.25, 0.7, -0.6), (-0.3, 0.72, -0.55), (0.0, 0.6, 0.8), (0.7, 0.5, -0.45), (-0.72, 0.5, -0.4), (0.5, 0.2, 0.85), (-0.5, 0.25, 0.85)]:
        n = v(*n) / np.linalg.norm(n)
        reach = np.linalg.norm(n * v(0.63, 0.41, 0.59)) - 0.022
        shell = np.maximum(shell, (p - v(0, 0.02, 0.12)) @ n - reach)
    lip = 0.10 + 0.045 * np.abs(((x / 0.21) + 0.5) % 1 - 0.5) * 2 - 0.30 * smooth(-0.35, 0.25, z)
    k.add(np.maximum(shell, lip - y), rock, 0.015)
    k.paint(crack * (shell < 0.02) * (y > lip - 0.01), fade(smooth(0.05, 0.42, y), 0xFF7A1E, 0xFFC04A))
    for a, b, r in [((0, 0.30, 0.02), (0.02, 0.92, 0.0), 0.17), ((0.27, 0.24, -0.04), (0.44, 0.76, -0.12), 0.14), ((-0.27, 0.24, -0.04), (-0.42, 0.80, -0.10), 0.14), ((0.45, 0.12, 0.18), (0.80, 0.46, 0.20), 0.13),
                    ((-0.45, 0.12, 0.18), (-0.82, 0.42, 0.22), 0.13), ((0.18, 0.24, 0.36), (0.28, 0.68, 0.52), 0.14), ((-0.19, 0.24, 0.36), (-0.26, 0.64, 0.56), 0.14), ((0, 0.08, 0.60), (0, 0.34, 0.90), 0.12)]:
        t = np.clip((p - v(*a)) @ (v(*b) - v(*a)) / ((v(*b) - v(*a)) @ (v(*b) - v(*a))), 0, 1)
        k.add(shard(p, a, b, r), fade(t, 0xFF8A24, 0xC23A1C, 0x40160E, 0x2A100C, 0x582418), 0.02)
    for s, end in ((1, "R"), (-1, "L")):
        for n, at, out, wide in ((1, 0.06, -0.12, 0.78), (2, 0.26, 0.05, 0.78), (3, 0.44, 0.12, 0.66)):
            k.on(f"Leg{n}{end}")
            foot = (s * wide, -0.62, at + out)
            k.add(np.maximum(tube(p, [(s * 0.40, -0.32, at), (s * (wide - 0.14), -0.26, at + out * 0.5), foot], [0.085, 0.075, 0.022]), -0.6 - y), rock, 0.02)
            k.paint(smooth(0.06, 0.03, np.hypot(s * x - wide + 0.14, y + 0.26)) * 0.8, 0xFF7A1E)
        k.limb("Arm" + end, "Claw" + end, soft=0.05)
        k.add(tube(p, [(s * 0.44, -0.24, -0.14), (s * 0.64, -0.30, -0.24), (s * 0.66, -0.24, -0.36)], [0.10, 0.085, 0.08]), ember, 0.02)
        # 집게. 아랫니는 손목에, 윗니는 따로 움직인다.
        k.on("Claw" + end)
        k.add(ball(p, (s * 0.64, -0.20, -0.44), (0.30, 0.34, 0.32)), rock, 0.02)
        k.add(tube(p, bend((s * 0.66, -0.28, -0.50), (s * 0.68, -0.34, -0.68), (s * 0.54, -0.22, -0.75), 5), [0.10, 0.085, 0.065, 0.04, 0.012]), rock, 0.03)
        k.on("Pinch" + end)
        k.add(tube(p, bend((s * 0.66, -0.12, -0.48), (s * 0.70, 0.06, -0.64), (s * 0.52, -0.06, -0.76), 5), [0.12, 0.10, 0.075, 0.045, 0.012]), rock, 0.03)
        k.paint(crack * 0.9 * (s * x > 0.49) * (z < -0.30), 0xFF8A24)


BOX = (-1.0, -0.72, -1.0), (1.0, 1.02, 1.0)
out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("WarmFire", ember, *BOX, 0.0125, 8800, EMBER)
sculpt("Steam", steam, *BOX, 0.0125, 8800, STEAM)
sculpt("WildFire", goat, *BOX, 0.0125, 8800, GOAT)
sculpt("Magma", crab, *BOX, 0.0125, 8800, CRAB)
export(out)
if view:
    picture(view[0], {o.name: (i * 1.9 - 2.85, 0) for i, o in enumerate(made)}, (0.5, 2.2))
