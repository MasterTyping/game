"""성의 심장의 정령 넷. 가운데가 원점이고 발밑은 -0.6, 앞은 -z다. 몸은 너비 1.2, 높이 1.1~1.3쯤이고 장식도 원점에서 1.0을 넘지 않는다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/critters/heart.py -- \
    game/assets/critters/heart.glb [미리보기.png]
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from clay import *

# ---- 얼굴. 눈은 살을 아몬드 꼴로 파낸 자리이고, 눈알과 선은 게임이 그 속과 위에 놓는다. 숫자는 `heart.rs`의 `Face`와 같아야 한다.


def follow(k, bone, how):
    """이미 붙인 덩어리가 how(0~1)만큼 이 뼈를 따르게 한다."""
    if k.w is not None:
        k.on(bone)
        k.w = k.w * (1 - how[:, None]) + k.hold * how[:, None]


def sheet(k, upper, lower, t):
    """팔다리 사이에 친 막처럼 두 줄기의 뼈를 t(0이면 lower)로 섞어 따른다."""
    if k.bones:
        k.limb(*lower)
        low = k.hold
        k.limb(*upper)
        k.hold = low * (1 - t[:, None]) + k.hold * t[:, None]


def lids(face):
    """눈꺼풀이 붙은 뼈의 자리. 감으면 아래 눈꺼풀 쪽으로 모인다."""
    (at, size), (x, y), _, (_, low), _ = face
    return {"Eye" + end: ("Head", front(lambda q: ball(q, at, size), s * x, y - low * 0.5)) for s, end in ((1, "R"), (-1, "L"))}


def eyes(k, face, dark):
    p = k.p
    (at, size), (ex, ey), wide, (up, low), tilt = face
    ahead = p[:, 2] < at[2]
    edge = [(u, up * (1 - abs(u) ** 2.4)) for u in np.linspace(-1, 1, 13)] + [(u, -low * (1 - u * u)) for u in np.linspace(1, -1, 13)[1:-1]]
    edge = [(float(ex + u * wide), float(ey + v_ + tilt * u * wide)) for u, v_ in edge]
    for s, end in ((1, "R"), (-1, "L")):
        x, y = s * p[:, 0], p[:, 1]
        follow(k, "Eye" + end, smooth(1.0, 0.62, np.hypot((x - ex) / (wide * 1.7), (y - ey) / (up * 2.4))) * ahead)
        k.cut(np.maximum(np.maximum(polygon(x, y, edge), -ball(p, at, size) - 0.085), p[:, 2] - at[2]), dark)


def blush(k, face, color, much=0.6):
    (at, size), (ex, ey), wide, (_, low), _ = face
    x, y = np.abs(k.p[:, 0]), k.p[:, 1]
    k.paint(much * smooth(1.0, 0.15, np.hypot((x - ex - wide * 0.45) / (wide * 1.15), (y - ey + low + 0.07) / 0.105)) * (k.p[:, 2] < at[2]), color)


# ---- 바람. 막을 돛처럼 펴고 떠다니는 하늘다람쥐다. 꼬리가 회오리처럼 말려 있다.

AIR_FACE = ((0, 0.14, -0.08), (1.04, 0.90, 0.90)), (0.235, 0.11), 0.165, (0.120, 0.080), -0.06
AIR = {"Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.10, 0.05)), "Head": ("Body", (0, 0.05, 0.0)),
       "Curl": ("Head", (0.0, 0.55, -0.10)), "Tail1": ("Body", (0, -0.22, 0.38)), "Tail2": ("Tail1", (0.14, 0.14, 0.56))} | lids(AIR_FACE)
for s, end in ((1, "R"), (-1, "L")):
    AIR |= {"Ear" + end: ("Head", (s * 0.33, 0.47, -0.02)), "Arm" + end: ("Body", (s * 0.36, 0.08, 0.04)),
            "Hand" + end: ("Arm" + end, (s * 0.66, 0.20, 0.08)), "Leg" + end: ("Body", (s * 0.26, -0.34, 0.06))}


def air(k):
    p = k.p
    x, y, z = p.T
    back = rgb(0x7C94E0) * (1 - smooth(-0.3, 0.6, y))[:, None] + rgb(0xA08AE2) * smooth(-0.3, 0.6, y)[:, None]
    k.on("Body")
    k.add(ball(p, (0, -0.20, 0.08), (0.92, 0.82, 0.86)), back)
    k.paint(smooth(0.40, 0.26, np.hypot(x, (y + 0.22) * 0.9)) * (z < 0), 0xF6F0FC)
    k.on("Head")
    k.add(ball(p, *AIR_FACE[0]), back, 0.06)
    # 하얀 얼굴. 이마로 두 봉우리가 솟는다.
    mask = np.minimum(np.hypot((np.abs(x) - 0.22) / 0.27, (y - 0.12) / 0.27), np.hypot(x / 0.36, (y + 0.03) / 0.26))
    k.paint(smooth(1.06, 0.94, mask) * (z < -0.1), 0xFBF4FA)
    k.add(ball(p, (0, 0.035, -0.525), (0.06, 0.045, 0.05)), 0xC98FB8, 0.03)
    blush(k, AIR_FACE, 0xF29BB8, 0.75)
    k.on("Curl")
    k.add(tube(p, [(0, 0.54, -0.14), (0.02, 0.66, -0.20), (0.10, 0.74, -0.20), (0.18, 0.70, -0.18), (0.16, 0.63, -0.18)], [0.055, 0.05, 0.04, 0.028, 0.018]), 0xE6F2FF, 0.05)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Ear" + end)
        ear = turned(p, (s * 0.40, 0.56, -0.02), (-8, -s * 14, -s * 30), lambda q: np.maximum(ball(q, (0, 0, 0), (0.27, 0.38, 0.13)), -ball(q, (0, 0.0, -0.075), (0.18, 0.28, 0.10))))
        k.add(ear, back, 0.05)
        k.paint((ear < 0.02) * turned(p, (s * 0.40, 0.56, -0.02), (-8, -s * 14, -s * 30), lambda q: smooth(1.0, 0.8, np.hypot(q[:, 0] / 0.10, q[:, 1] / 0.15)) * (q[:, 2] < 0)), 0xF3BBD6)
        # 손목에서 발목까지 친 막
        sail = polygon(s * x, y, [(0.25, 0.26), (0.55, 0.33), (0.90, 0.36), (0.79, 0.18), (0.72, -0.05), (0.69, -0.28), (0.71, -0.50), (0.45, -0.50), (0.2, -0.45)])
        high = np.clip((y + 0.5) / 0.86, 0, 1)
        bow = 0.07 + 0.15 * np.sin(math.pi * high) * smooth(0.35, 0.65, s * x)
        sheet(k, ("Body", "Arm" + end, "Hand" + end), ("Body", "Leg" + end), smooth(0.2, 0.75, high))
        k.add(np.maximum(sail, np.abs(z - bow) - 0.030) * 0.85, k.mix(0xA9D8F2, 0xC4B4F4, 0.4), 0.05)
        ray = np.abs((np.arctan2(y - 0.05, s * x - 0.15) * 3.2) % 1 - 0.5)
        k.paint(0.55 * smooth(0.10, 0.03, ray) * (s * x > 0.42) * (np.abs(z - bow) < 0.06), 0x7F92DC)
        k.paint(0.85 * smooth(-0.055, -0.035, sail) * (s * x > 0.42) * (np.abs(z - bow) < 0.06), 0xF2F8FF)
        k.limb("Body", "Arm" + end, "Hand" + end, soft=0.08)
        k.add(tube(p, [(s * 0.32, 0.10, 0.02), (s * 0.62, 0.22, 0.05), (s * 0.84, 0.33, 0.04)], [0.11, 0.075, 0.07]), back, 0.05)
        k.on("Hand" + end)
        k.add(ball(p, (s * 0.865, 0.345, 0.02), (0.15, 0.14, 0.14)), 0xFBF4FA, 0.03)
        k.on("Leg" + end)
        k.add(tube(p, [(s * 0.26, -0.38, 0.05), (s * 0.48, -0.49, 0.04), (s * 0.64, -0.52, 0.02)], [0.13, 0.085, 0.065]), back, 0.05)
        k.add(ball(p, (s * 0.67, -0.525, -0.01), (0.15, 0.12, 0.18)), 0xFBF4FA, 0.03)
    # 회오리 꼬리. 비스듬히 서 있어 앞에서도 옆에서도 말린 것이 보인다.
    k.on("Tail1")
    k.add(tube(p, [(0, -0.24, 0.36), (0.05, -0.18, 0.56), (0.14, 0.06, 0.60)], [0.12, 0.13, 0.125]), back, 0.06)
    k.on("Tail2")
    curl = []
    for i in range(23):
        t = i / 22
        a, r = -2.2 - t * 8.6, 0.29 - 0.23 * t
        curl.append((0.30 + 0.78 * r * math.cos(a), 0.36 + r * math.sin(a), 0.46 - 0.45 * r * math.cos(a)))
    whirl = tube(p, [(0.10, 0.0, 0.60)] + curl, [0.12] + [0.115 - 0.055 * i / 22 for i in range(23)])
    k.add(whirl, back, 0.04)
    k.paint(0.8 * smooth(0.07, 0.03, tube(p, curl[8:], [0.02] * 15)), 0xF2F8FF)
    eyes(k, AIR_FACE, 0x4A3C66)


# ---- 흙. 지층이 겹친 언덕을 등에 진 거북이다.

EARTH_FACE = ((0, 0.02, -0.46), (0.84, 0.70, 0.70)), (0.195, 0.045), 0.140, (0.088, 0.072), -0.10
EARTH = {"Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.24, 0.14)), "Head": ("Body", (0, -0.08, -0.24)),
         "Sprout1": ("Body", (0.06, 0.56, 0.16)), "Sprout2": ("Sprout1", (0.09, 0.74, 0.14)), "Tail": ("Body", (0, -0.32, 0.66))} | lids(EARTH_FACE)
for s, end in ((1, "R"), (-1, "L")):
    EARTH |= {"Arm" + end: ("Body", (s * 0.42, -0.30, -0.16)), "Leg" + end: ("Body", (s * 0.40, -0.30, 0.46))}

LAYERS = [(-0.20, 0x5E4238), (-0.05, 0xA9603A), (0.07, 0xD49A52), (0.15, 0xEBD09A), (0.30, 0x7A4C34), (9, 0x7FA63C)]


def earth(k):
    p = k.p
    x, y, z = p.T
    k.on("Body")
    # 켜마다 조금씩 물결치고, 켜와 켜 사이가 패인다.
    level = y + 0.045 * noise(p, 0.38) + 0.05 * x
    gap = np.minimum.reduce([np.abs(level - top) for top, _ in LAYERS[:-1]])
    hill = np.maximum(ball(p, (0, -0.04, 0.17), (1.26, 1.16, 1.12)), -0.37 - y) + 0.024 * smooth(0.03, 0.0, gap)
    soil = np.zeros((len(p), 3), np.float32) + rgb(LAYERS[0][1])
    for (top, _), (_, color) in zip(LAYERS, LAYERS[1:]):
        t = smooth(-0.006, 0.006, level - top)[:, None]
        soil = soil * (1 - t) + rgb(color) * t
    k.add(hill, soil * (1 + 0.16 * noise(p, 0.05))[:, None])
    # 켜 속에 박힌 돌과 소라 화석
    for at, size, color in (((-0.52, -0.02, -0.08), 0.13, 0xF4E6C4), ((0.55, 0.10, 0.06), 0.11, 0xB9A690), ((0.58, -0.13, 0.36), 0.14, 0xCDBBA2), ((-0.50, 0.12, 0.42), 0.15, 0xB9A690), ((0.1, 0.02, 0.72), 0.14, 0xCDBBA2)):
        k.add(ball(p, at, size), color, 0.02)
    k.paint(0.8 * smooth(0.012, 0.004, np.abs(ring(p, (-0.585, -0.02, -0.10), (-1, 0.1, -0.35), 0.035, 0.0))), 0xA06A44)
    # 푹신한 이끼 지붕과 흘러내린 자락
    for i in range(19):
        a, r = i * 2.4, 0.105 * math.sqrt(i)
        px, pz = r * math.cos(a), 0.17 + r * 0.9 * math.sin(a)
        py = -0.04 + 0.58 * math.sqrt(max(0, 1 - (px / 0.63) ** 2 - ((pz - 0.17) / 0.56) ** 2)) - 0.03
        k.add(ball(p, (px, py, pz), (0.24, 0.17 if i % 4 else 0.24, 0.24)), k.mix(0x6E9C38, 0xA9C850, 0.12), 0.04)
    # 고개를 넣는 구멍의 두툼한 테
    k.add(ring(p, (0, -0.06, -0.30), (0, 0.12, 1), 0.36, 0.075), 0x5E4238, 0.05)
    k.on("Head")
    tan = k.mix(0xCF9C68, 0xDDB27C, 0.3)
    k.add(tube(p, [(0, -0.10, -0.05), (0, -0.04, -0.40)], [0.25, 0.27]), tan, 0.03)
    k.add(ball(p, *EARTH_FACE[0]), tan, 0.04)
    near = ball(p, *EARTH_FACE[0]) < 0.03
    k.paint(0.85 * smooth(0.16, 0.24, y + 0.6 * x * x) * near, 0x9A6440)
    k.paint(0.55 * smooth(-0.10, -0.24, y) * near, 0xF2D9AA)
    for at, size in (((0, 0.355, -0.52), 0.15), ((0.15, 0.335, -0.46), 0.11), ((-0.15, 0.335, -0.46), 0.11)):
        k.add(ball(p, at, (size, size * 0.6, size)), 0x7A4C34, 0.02)
    k.add(ball(p, (0, -0.045, -0.80), (0.07, 0.045, 0.05)), 0xA06A44, 0.03)
    blush(k, EARTH_FACE, 0xE0644A, 0.6)
    for s, end in ((1, "R"), (-1, "L")):
        for name, pz, wide in (("Arm", -0.18, 0.17), ("Leg", 0.46, 0.16)):
            k.on(name + end)
            k.add(np.maximum(tube(p, [(s * 0.40, -0.26, pz), (s * 0.50, -0.50, pz - 0.05)], [wide, wide * 0.95]), -0.6 - y), 0xB98656, 0.03)
            for way in (-0.095, 0.0, 0.095):
                k.add(np.maximum(ball(p, (s * 0.51 + way, -0.55, pz - 0.19 + abs(way) * 0.4), (0.095, 0.11, 0.09)), -0.6 - y), 0xF0E2C6, 0.015)
    k.on("Tail")
    k.add(tube(p, [(0, -0.30, 0.60), (0, -0.38, 0.78), (0.03, -0.34, 0.86)], [0.10, 0.06, 0.025]), 0xB98656, 0.04)
    # 꼭대기의 새싹
    k.limb("Sprout1", "Sprout2", soft=0.04)
    k.add(tube(p, [(0.05, 0.50, 0.16), (0.06, 0.66, 0.16), (0.09, 0.76, 0.14)], [0.035, 0.026, 0.024]), 0x8FBF3E, 0.03)
    k.on("Sprout2")
    for s, lean in ((1, 24), (-1, 34)):
        k.add(turned(p, (0.09 + s * 0.125, 0.80, 0.12), (24, 0, s * lean), lambda q: ball(q, (0, 0, 0), (0.29, 0.055, 0.17))), 0xB6DC52, 0.02)
    eyes(k, EARTH_FACE, 0x4A2A20)


# ---- 폭풍. 먹구름 털에 번개 뿔이 솟은 산양이다. 뒷몸은 회오리로 풀린다.

STORM_FACE = ((0, 0.07, -0.36), (0.74, 0.76, 0.62)), (0.178, 0.10), 0.140, (0.070, 0.062), 0.26
STORM = {"Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.06, 0.12)), "Head": ("Body", (0, 0.06, -0.16)),
         "Crest": ("Body", (0, 0.36, 0.22)), "Funnel1": ("Body", (0, -0.26, 0.18)), "Funnel2": ("Funnel1", (0.02, -0.45, 0.16))} | lids(STORM_FACE)
for s, end in ((1, "R"), (-1, "L")):
    STORM |= {"Horn" + end: ("Head", (s * 0.17, 0.38, -0.30)), "Ear" + end: ("Head", (s * 0.34, 0.22, -0.26)),
              "Arm" + end: ("Body", (s * 0.27, -0.24, -0.22)), "Hoof" + end: ("Arm" + end, (s * 0.29, -0.38, -0.40))}


def bolt(p, path, wide):
    """납작하고 각진 번개."""
    return tube(p, path, [wide * (1 - 0.80 * i / (len(path) - 1)) for i in range(len(path))])


def storm(k):
    p = k.p
    x, y, z = p.T
    k.on("Body")
    dark = smooth(-0.45, 0.45, y + 0.10 * noise(p, 0.2))[:, None]
    wool = rgb(0x1C1E46) * (1 - dark) + rgb(0x44569C) * dark
    k.add(ball(p, (0, 0.03, 0.14), (1.02, 0.74, 0.92)), wool)
    for at, size in (((0.42, 0.10, 0.02), 0.44), ((-0.42, 0.06, 0.04), 0.46), ((0.42, -0.10, 0.18), 0.38), ((-0.42, -0.10, 0.16), 0.38), ((0.26, 0.30, 0.16), 0.42), ((-0.26, 0.30, 0.14), 0.44),
                     ((0.38, 0.12, 0.40), 0.42), ((-0.38, 0.10, 0.42), 0.40), ((0.0, 0.32, 0.36), 0.42), ((0.0, 0.05, 0.52), 0.46), ((0.22, -0.13, 0.44), 0.36), ((-0.22, -0.13, 0.42), 0.36), ((0, -0.18, -0.14), 0.40)):
        k.add(ball(p, at, size), wool, 0.045)
    k.on("Head")
    k.add(ball(p, *STORM_FACE[0]), k.mix(0x7F92CC, 0x93A4D8, 0.3), 0.03)
    k.paint(0.55 * smooth(-0.08, -0.30, y) * (ball(p, *STORM_FACE[0]) < 0.03), 0xD6DEF6)
    blush(k, STORM_FACE, 0x7A5CC8, 0.55)
    # 이마를 덮은 구름 앞머리와 턱수염
    for at, size in (((0, 0.42, -0.36), 0.26), ((0.17, 0.37, -0.38), 0.24), ((-0.17, 0.37, -0.38), 0.24), ((0.32, 0.22, -0.24), 0.28), ((-0.32, 0.22, -0.24), 0.28), ((0.36, 0.02, -0.20), 0.26), ((-0.36, 0.02, -0.20), 0.26), ((0.0, 0.34, -0.12), 0.40)):
        k.add(ball(p, at, size), wool, 0.03)
    k.add(tube(p, [(0, -0.26, -0.54), (0.01, -0.38, -0.56), (0.05, -0.47, -0.50)], [0.085, 0.055, 0.018]), 0x3A3F78, 0.04)
    k.add(ball(p, (0, -0.035, -0.665), (0.075, 0.05, 0.05)), 0x4A4C88, 0.03)
    gold = rgb(0xFFB52E) * (1 - smooth(0.42, 0.80, y))[:, None] + rgb(0xFFF6B8) * smooth(0.42, 0.80, y)[:, None]
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Ear" + end)
        k.add(turned(p, (s * 0.50, 0.20, -0.30), (0, -s * 12, -s * 14), lambda q: ball(q, (0, 0, 0), (0.32, 0.12, 0.09))), 0x4A5698, 0.03)
        k.paint(turned(p, (s * 0.51, 0.20, -0.32), (0, -s * 12, -s * 14), lambda q: smooth(1.0, 0.7, np.hypot(q[:, 0] / 0.11, q[:, 1] / 0.032)) * (q[:, 2] < 0.01)), 0xA89AE0)
        k.on("Horn" + end)
        k.add(bolt(p, [(s * 0.15, 0.36, -0.30), (s * 0.33, 0.55, -0.29), (s * 0.22, 0.60, -0.27), (s * 0.40, 0.75, -0.25), (s * 0.33, 0.78, -0.24), (s * 0.42, 0.89, -0.20)], 0.085), gold, 0.02)
        # 앞다리는 몸 밑에 접고 허공을 디딘다.
        k.limb("Body", "Arm" + end, "Hoof" + end, soft=0.05)
        k.add(tube(p, [(s * 0.25, -0.20, -0.16), (s * 0.28, -0.35, -0.38), (s * 0.29, -0.52, -0.33)], [0.12, 0.075, 0.06]), 0x3A3F78, 0.03)
        k.on("Hoof" + end)
        k.add(np.maximum(ball(p, (s * 0.29, -0.54, -0.345), (0.17, 0.17, 0.18)), -0.60 - y), 0xFFCB4A, 0.02)
    k.on("Crest")
    for at, lean, tall in (((0.0, 0.42, 0.08), 0.02, 0.46), ((-0.14, 0.38, 0.28), -0.05, 0.43), ((0.15, 0.38, 0.32), 0.05, 0.40), ((0.0, 0.34, 0.50), 0.0, 0.36)):
        bx, by, bz = at
        k.add(bolt(p, [(bx, by, bz), (bx + lean + 0.06, by + tall * 0.42, bz + 0.02), (bx + lean - 0.05, by + tall * 0.52, bz + 0.03), (bx + lean + 0.02, by + tall, bz + 0.06)], 0.075), gold, 0.02)
    k.limb("Body", "Funnel1", "Funnel2", soft=0.07)
    deep = np.hypot(x, z - 0.17)
    twist = 0.030 * np.sin(2 * np.arctan2(z - 0.17, x) + y * 24) * smooth(0.0, 0.22, deep)
    k.add((lathe(p - v(0, 0, 0.17), [(0.01, -0.10), (0.42, -0.14), (0.37, -0.30), (0.22, -0.46), (0.09, -0.62), (0.01, -0.63)]) + twist) * 0.75, 0x5468B0, 0.05)
    k.paint(0.75 * smooth(0.0, 0.02, twist) * (y < -0.27) * (deep < 0.45) * (z > -0.10), 0xB4C4F6)
    eyes(k, STORM_FACE, 0x1C1C3C)


# ---- 안개. 안개 속에 웅크린 호저다. 등의 가시는 서리 맺힌 풀잎처럼 끝이 빛난다.

FOG_FACE = ((0, -0.10, -0.32), (0.90, 0.68, 0.70)), (0.210, -0.045), 0.152, (0.070, 0.070), 0.20
FOG = {"Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.24, 0.12)), "Head": ("Body", (0, -0.12, -0.12)),
       "QuillA": ("Body", (0, 0.12, 0.02)), "QuillB": ("Body", (0, 0.12, 0.22)), "QuillC": ("Body", (0, 0.02, 0.42)),
       "Tail1": ("Body", (0, -0.36, 0.52)), "Tail2": ("Tail1", (0.02, -0.44, 0.72))} | lids(FOG_FACE)
for s, end in ((1, "R"), (-1, "L")):
    FOG |= {"Ear" + end: ("Head", (s * 0.36, 0.08, -0.26)), "Paw" + end: ("Body", (s * 0.27, -0.36, -0.30)), "Wisp" + end: ("Body", (s * 0.34, -0.38, 0.14))}


def fog(k):
    p = k.p
    x, y, z = p.T
    low = smooth(-0.02, -0.48, y + 0.08 * noise(p, 0.18))[:, None]
    smoke = rgb(0x46585E) * (1 - low) + rgb(0xC6D6CE) * low
    k.on("Body")
    k.add(ball(p, (0, -0.14, 0.14), (1.10, 0.82, 1.04)), smoke)
    # 가시. 앞줄은 서고 뒷줄은 눕는다.
    for bone, pz, lean, tall, sides in (("QuillA", -0.02, 0.02, 0.92, (-62, -36, -12, 12, 36, 62)), ("QuillB", 0.18, 0.30, 0.95, (-74, -48, -24, 0, 24, 48, 74)), ("QuillC", 0.36, 0.72, 0.95, (-66, -40, -14, 14, 40, 66))):
        k.on(bone)
        for i, side in enumerate(sides):
            a = math.radians(side)
            far = tall * (1 - 0.10 * (i % 2)) * (1 - 0.14 * abs(math.sin(a)))
            way = np.array([math.sin(a), math.cos(a), lean])
            root = np.array([0.40 * way[0], -0.16 + 0.40 * way[1], pz])
            tip = root + way * 0.62
            tip *= far / np.linalg.norm(tip)
            mid = (root + tip) / 2 + np.array([0, 0.03, -0.02])
            spike = tube(p, [root, mid, tip], [0.075, 0.055, 0.012])
            t = np.clip(((p - root) @ (tip - root)) / ((tip - root) @ (tip - root)), 0, 1)
            band = smooth(0.42, 0.50, t)
            k.add(spike, rgb(0x26343A) * (1 - band)[:, None] + rgb(0xD9F59A) * band[:, None], 0.025)
    k.on("Head")
    k.add(ball(p, *FOG_FACE[0]), smoke, 0.05)
    k.paint(0.92 * smooth(1.05, 0.85, np.hypot(x / 0.40, (y + 0.13) / 0.25)) * (z < -0.35), 0xBACBC4)
    blush(k, FOG_FACE, 0x6FA088, 0.5)
    k.add(ball(p, (0, -0.145, -0.665), (0.08, 0.05, 0.05)), 0x2C3C40, 0.03)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Ear" + end)
        k.add(turned(p, (s * 0.41, 0.12, -0.28), (0, -s * 20, -s * 52), lambda q: np.maximum(ball(q, (0, 0, 0), (0.20, 0.30, 0.12)), -ball(q, (0, 0.0, -0.07), (0.12, 0.20, 0.09)))), 0x3C4E54, 0.03)
        # 안개에서 삐져나온 앞발
        k.on("Paw" + end)
        k.add(tube(p, [(s * 0.26, -0.36, -0.22), (s * 0.28, -0.51, -0.46)], [0.12, 0.10]), smoke, 0.04)
        for way in (-0.06, 0.0, 0.06):
            k.add(tube(p, [(s * 0.28 + way, -0.53, -0.53 + abs(way) * 0.3), (s * 0.28 + way * 1.2, -0.575, -0.63 + abs(way) * 0.3)], [0.034, 0.012]), 0x26343A, 0.015)
    # 바닥에 깔리며 퍼지는 안개 자락. 두 뼈가 양옆을 나눠 든다.
    if k.bones:
        k.on("WispL")
        left, side = k.hold, smooth(-0.25, 0.25, x)[:, None]
        k.on("WispR")
        k.hold = left * (1 - side) + k.hold * side
    k.add(lathe(p - v(0, 0, 0.16), [(0.01, -0.12), (0.42, -0.20), (0.49, -0.38), (0.57, -0.50), (0.67, -0.565), (0.61, -0.60), (0.01, -0.58)], folds=7, deep=0.055, top=-0.22, low=-0.60) * 0.85, smoke, 0.10)
    k.limb("Body", "Tail1", "Tail2", soft=0.06)
    k.add(tube(p, [(0, -0.32, 0.46), (0.01, -0.46, 0.66), (0.08, -0.44, 0.80), (0.20, -0.32, 0.84), (0.24, -0.20, 0.78)], [0.19, 0.13, 0.09, 0.055, 0.02]), smoke, 0.06)
    eyes(k, FOG_FACE, 0x18262A)


BOX = (-1.03, -0.70, -1.03), (1.03, 1.03, 1.03)
out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("Air", air, *BOX, 0.0115, 9000, AIR)
sculpt("Earth", earth, *BOX, 0.0115, 9000, EARTH)
sculpt("Storm", storm, *BOX, 0.0115, 9000, STORM)
sculpt("Fog", fog, *BOX, 0.0115, 9000, FOG)
for thing in made:
    # 삼각형을 줄이다 겹친 면을 버린다.
    thing.data.validate(clean_customdata=False)
export(out)
if view:
    picture(view[0], {o.name: (i * 1.9 - 2.85, 0) for i, o in enumerate(made)}, (0.5, 2.2))
