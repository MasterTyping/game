"""정원의 정령 넷. 가운데가 원점이고 발밑은 -0.6, 앞은 -z다. 몸은 너비 1.2, 높이 1.1~1.3쯤이고 장식도 원점에서 1.0을 넘지 않는다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/critters/garden.py -- \
    game/assets/critters/garden.glb [미리보기.png]
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from clay import *

# 눈, 눈썹, 코, 입은 게임이 얼굴의 타원체 위에 눕혀 그린다. (자리, 지름)은 garden.rs의 Face::skull과 같아야 한다.
LAMB_FACE = (0, 0.0, -0.33), (0.84, 0.70, 0.60)
NEWT_FACE = (0, 0.02, -0.20), (1.04, 0.74, 0.86)
QUILL_FACE = (0, -0.12, -0.34), (0.80, 0.62, 0.62)
FISH_FACE = (0, -0.06, -0.10), (0.98, 0.86, 0.96)


def pairs(bones, sides):
    """이름 끝에 R과 L을 붙여 양쪽에 둔다. 부모 이름의 `*`도 같은 쪽을 가리킨다."""
    for name, (parent, (x, y, z)) in sides.items():
        for s, end in ((1, "R"), (-1, "L")):
            bones[name + end] = (parent.replace("*", end), (s * x, y, z))
    return bones


def leaf(q, long, wide, thick, bend=0.0):
    """뿌리가 원점이고 +y로 자라는, 양 끝이 뾰족한 잎. bend만큼 끝이 +z로 휜다."""
    half = long / 2
    r = (half * half + wide * wide / 4) / wide
    x, y, z = np.abs(q[:, 0]), q[:, 1] - half, q[:, 2] - bend * (q[:, 1] / long) ** 2
    return np.maximum(np.hypot(x + r - wide / 2, y) - r, np.abs(z) - thick * (1 - 0.6 * x / wide)) * 0.8


def blush(k, face, x, y, size, color, deep=0.6):
    for s in (1, -1):
        spot = front(lambda q: ball(q, *face), s * x, y)
        k.paint(deep * smooth(1.0, 0.0, np.linalg.norm((k.p - v(*spot)) / v(size, size * 0.62, size), axis=1)), color)


# ---- 잎. 이끼 털을 두른 새끼 양이다. 뿔은 돌돌 말린 고사리 순이다.

LAMB = pairs({
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.28, 0.10)), "Head": ("Body", (0, -0.02, -0.12)),
    "Sprout": ("Head", (0, 0.44, -0.16)), "Tail": ("Body", (0, -0.06, 0.52)),
}, {
    "Ear": ("Head", (0.37, 0.06, -0.26)), "EarTip": ("Ear*", (0.60, -0.02, -0.28)), "Leaf": ("Sprout", (0.02, 0.56, -0.16)),
    "Leg": ("Body", (0.21, -0.34, -0.16)), "Hind": ("Body", (0.24, -0.34, 0.30)),
})


def lamb(k):
    p = k.p
    x, y, z = p.T
    # 높은 카메라에서 풀밭에 묻히지 않게 털은 크림색이고, 이끼는 군데군데만 끼었다.
    moss = k.mix(0xF3E6BE, 0xFFF8E2, 0.13, 0.05)
    k.on("Body")
    k.add(ball(p, (0, -0.10, 0.12), (1.02, 0.86, 0.94)), moss)
    # 뭉게뭉게한 털. 크고 작은 뭉치가 섞이고, 아래로 갈수록 그늘진 이끼색이다.
    for i in range(46):
        high = 1 - 1.62 * (i + 0.5) / 46
        a, flat = i * 2.39996, math.sqrt(1 - high * high)
        way = (flat * math.cos(a), high, flat * math.sin(a))
        if way[2] > -0.62:
            k.add(ball(p, (0.47 * way[0], -0.08 + 0.41 * way[1], 0.13 + 0.45 * way[2]), 0.21 + 0.10 * (i * 7 % 5) / 4), moss * (0.90 + 0.22 * (i * 3 % 4) / 3), 0.045)
    k.paint(0.65 * smooth(0.35, 0.65, noise(p + 1.7, 0.19)), 0xA9CF52)
    k.paint(0.55 * smooth(-0.10, -0.44, y), 0x5E8A44)
    k.on("Tail")
    k.add(ball(p, (0, -0.04, 0.60), (0.25, 0.27, 0.24)), 0xFFF8E2, 0.04)
    for s, end in ((1, "R"), (-1, "L")):
        for bone, at in (("Leg", -0.17), ("Hind", 0.31)):
            k.on(bone + end)
            k.add(tube(p, [(s * 0.21, -0.32, at), (s * 0.23, -0.50, at)], [0.10, 0.085]), 0xC49A4C, 0.03)
            k.add(np.maximum(ball(p, (s * 0.235, -0.545, at - 0.015), (0.215, 0.20, 0.23)), -0.6 - y), 0x5A4630, 0.012)
    k.on("Head")
    k.add(ball(p, *LAMB_FACE), 0xE9BE58, 0.03)
    k.paint(0.85 * smooth(0.27, 0.12, np.hypot(x, (y + 0.20) * 1.35)) * (z < -0.3), 0xFBEFC0)
    blush(k, LAMB_FACE, 0.27, -0.10, 0.15, 0xF0825A)
    # 이마로 흘러내린 털
    for at, size in (((0, 0.33, -0.36), 0.34), ((0.19, 0.31, -0.30), 0.31), ((-0.20, 0.30, -0.31), 0.32), ((0.33, 0.21, -0.20), 0.28), ((-0.33, 0.20, -0.20), 0.28), ((0.05, 0.38, -0.14), 0.40), ((-0.08, 0.27, -0.49), 0.17), ((0.07, 0.26, -0.505), 0.14)):
        k.add(ball(p, at, size), moss * 1.08, 0.03)
    for s, end in ((1, "R"), (-1, "L")):
        # 고사리 순이 말린 뿔
        k.on("Head")
        curl = [(s * (0.49 + r * math.cos(a)), 0.38 + r * math.sin(a), -0.17 - 0.012 * i) for i in range(16) for a, r in [(math.radians(215 - i * 36), 0.205 - 0.0110 * i)]]
        horn = tube(p, [(s * 0.24, 0.20, -0.14)] + curl, [0.075] + [0.070 - 0.0020 * i for i in range(16)])
        k.add(horn, k.mix(0xA97C45, 0x8A6238, 0.09), 0.02)
        k.limb("Ear" + end, "EarTip" + end, soft=0.07)
        ear = turned(p, (s * 0.33, 0.06, -0.24), (0, s * 14, -s * 102), lambda q: leaf(q, 0.58, 0.27, 0.030, 0.07))
        k.add(ear, 0x6FB040, 0.025)
        rib = turned(p, (s * 0.33, 0.06, -0.24), (0, s * 14, -s * 102), lambda q: np.abs(q[:, 0]))
        k.paint(0.8 * smooth(0.020, 0.006, rib) * (ear < 0.02), 0xCFE88A)
        # 정수리의 떡잎
        k.on("Leaf" + end)
        blade = turned(p, (0, 0.54, -0.16), (-14, s * 10, -s * 56), lambda q: leaf(q, 0.34, 0.19, 0.022, 0.05))
        k.add(blade, 0xA6D84E, 0.012)
        k.paint(0.7 * smooth(0.016, 0.005, turned(p, (0, 0.54, -0.16), (-14, s * 10, -s * 56), lambda q: np.abs(q[:, 0]))) * (blade < 0.02), 0xE6F5A0)
    k.on("Sprout")
    k.add(tube(p, [(0, 0.42, -0.16), (0.012, 0.50, -0.17), (0, 0.57, -0.16)], [0.03, 0.024, 0.026]), 0x7DB23E, 0.02)
    # 털에 핀 들꽃
    for bone, at, way, size, petal in (("Body", (0.555, 0.06, 0.06), (8, -80, 0), 0.115, 0xFFE07A), ("Body", (-0.42, 0.24, 0.24), (32, 78, 0), 0.140, 0xF58FB4), ("Body", (0.16, 0.41, 0.26), (74, -20, 0), 0.150, 0xF58FB4), ("Body", (0.30, 0.13, 0.54), (22, -150, 0), 0.105, 0xFFFFFF), ("Body", (-0.18, 0.02, 0.66), (4, 164, 0), 0.105, 0xFFE07A), ("Body", (-0.57, -0.12, 0.14), (-4, 86, 0), 0.105, 0xFFFFFF)):
        k.on(bone)
        for i in range(5):
            a = i * math.tau / 5
            k.add(turned(p, at, way, lambda q: ball(q, (size * 0.62 * math.cos(a), size * 0.62 * math.sin(a), 0), (size, size, 0.05))), petal, 0.008)
        k.add(turned(p, at, way, lambda q: ball(q, (0, 0, -0.015), (size * 0.8, size * 0.8, 0.07))), 0xF6B72E, 0.008)


# ---- 민물. 연잎을 쓴 흰 비단잉어 빛깔의 도롱뇽이다. 굵은 꼬리를 옆으로 감았다.

NEWT = pairs({
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.30, 0.16)), "Head": ("Body", (0, -0.12, 0.02)),
    "Leaf": ("Head", (0, 0.36, -0.06)), "Bud": ("Leaf", (-0.18, 0.48, 0.02)),
    "Tail1": ("Body", (0.02, -0.34, 0.46)), "Tail2": ("Tail1", (0.30, -0.36, 0.68)), "Tail3": ("Tail2", (0.60, -0.28, 0.56)),
}, {
    "Brim": ("Leaf", (0.30, 0.42, -0.06)), "Arm": ("Body", (0.34, -0.30, -0.16)), "Leg": ("Body", (0.34, -0.36, 0.34)),
})


def newt(k):
    p = k.p
    x, y, z = p.T
    skin = k.mix(0xF1E6D2, 0xFFFBF2, 0.3)
    spot = smooth(0.22, 0.40, noise(p + 3.1, 0.17))
    k.on("Body")
    k.add(ball(p, (0, -0.27, 0.18), (0.88, 0.66, 0.84)), skin)
    way = np.array([(0, -0.32, 0.36, 0.25), (0.13, -0.36, 0.60, 0.205), (0.36, -0.38, 0.69, 0.165), (0.58, -0.33, 0.58, 0.13), (0.71, -0.18, 0.40, 0.085), (0.74, 0.02, 0.30, 0.025)])
    at = np.linspace(0, 5, 21)
    # 마디가 꺾여 보이지 않게 점 사이를 부드럽게 잇는다.
    curve = np.array([sum(way[i] * w for i, w in zip(np.clip([n - 1, n, n + 1, n + 2], 0, 5), (-0.5 * t + t * t - 0.5 * t**3, 1 - 2.5 * t * t + 1.5 * t**3, 0.5 * t + 2 * t * t - 1.5 * t**3, -0.5 * t * t + 0.5 * t**3))) for u in at for n in [min(int(u), 4)] for t in [u - n]])
    tail = [tuple(c[:3]) for c in curve]
    k.limb("Tail1", "Tail2", "Tail3", soft=0.10)
    k.add(tube(p, tail, curve[:, 3]), skin, 0.06)
    # 꼬리 위의 지느러미
    fin = np.maximum(tube(p, [(a, b + 0.10, c) for a, b, c in tail[4::4]], [0.13, 0.15, 0.16, 0.16, 0.10]), np.abs(np.hypot(x - 0.36, z - 0.33) - 0.36) - 0.026)
    k.add(fin, 0xF9BE94, 0.03)
    k.on("Body")
    k.paint(0.75 * spot * smooth(-0.30, -0.10, y) * (z > 0.05), 0xF07A3C)
    k.on("Head")
    k.add(ball(p, *NEWT_FACE), skin, 0.05)
    k.paint(0.85 * spot * smooth(0.10, 0.22, y + np.abs(x) * 0.35), 0xF07A3C)
    # 턱에서 배까지 희다.
    k.paint(smooth(-0.06, -0.20, y - 0.25 * x * x) * smooth(0.10, -0.12, z), 0xCFEFEA)
    blush(k, NEWT_FACE, 0.32, -0.09, 0.15, 0xF5907F, 0.55)
    for s, end in ((1, "R"), (-1, "L")):
        for bone, at, big in (("Arm", (0.33, -0.36, -0.18), 1.0), ("Leg", (0.36, -0.38, 0.32), 1.1)):
            k.on(bone + end)
            a, b, c = at
            k.add(tube(p, [(s * a, b + 0.06, c), (s * (a + 0.10), b - 0.08, c - 0.04), (s * (a + 0.09), -0.53, c - 0.08)], [0.10 * big, 0.095 * big, 0.075]), skin * 1.05, 0.05)
            for way in (-0.085, 0.0, 0.085):
                k.add(np.maximum(tube(p, [(s * (a + 0.09), -0.54, c - 0.08), (s * (a + 0.10) + way, -0.56, c - 0.19 + abs(way) * 0.5)], [0.06, 0.042]), -0.6 - y), 0xF7B99A, 0.025)

    # 뒤로 젖혀 쓴 연잎. 가장자리가 너울거리고 뒤가 한 군데 갈라졌다.
    def rim(q):
        a = np.arctan2(q[:, 0], -q[:, 2])
        r = np.hypot(q[:, 0], q[:, 2])
        high = 0.16 * r + 0.42 * r**3 + 0.05 * np.sin(a * 5 + 0.6) * (r / 0.6) ** 2
        cut = 0.60 + 0.025 * np.sin(a * 5 + 2) - 0.40 * np.exp(-((np.abs(a) - math.pi) / 0.16) ** 2)
        return np.maximum(np.abs(q[:, 1] - high) - 0.024, r - cut) * 0.62, a, r

    plate, a, r = turned(p, (0, 0.425, -0.03), (11, 0, -5), rim)
    k.on("Leaf")
    k.add(tube(p, [(0, 0.35, -0.05), (0, 0.44, -0.03)], [0.055, 0.04]), 0x7DB848, 0.015)
    k.add(plate, k.mix(0x4FA03A, 0x86C44C, 0.22), 0.012)
    k.paint(0.75 * smooth(0.030, 0.006, np.abs(np.sin(a * 4.5)) * r / 4.5) * smooth(0.05, 0.12, r) * (plate < 0.02), 0xBFE07A)
    k.paint(0.8 * smooth(0.10, 0.05, r) * (plate < 0.02), 0xD6EC96)
    k.paint(0.7 * smooth(0.545, 0.60, r) * (plate < 0.02), 0xE6EC8C)
    if k.bones:
        # 양쪽 가장자리만 늦게 펄럭인다.
        k.hold = np.zeros((len(p), len(k.bones)), np.float32)
        order = list(k.bones)
        side = smooth(0.22, 0.52, np.abs(x))
        k.hold[:, order.index("Leaf")] = 1 - side
        k.hold[:, order.index("BrimR")] = side * (x > 0)
        k.hold[:, order.index("BrimL")] = side * (x <= 0)
        k.w = np.where((plate < 0.012)[:, None], k.hold, k.w)
    # 연꽃 봉오리
    k.on("Bud")
    k.add(tube(p, [(-0.18, 0.44, 0.02), (-0.22, 0.54, 0.03), (-0.24, 0.62, 0.02)], [0.028, 0.022, 0.03]), 0x6FA846, 0.015)
    for turn in range(5):
        k.add(turned(p, (-0.24, 0.60, 0.02), (0, turn * 72, 0), lambda q: turned(q, (0, 0, -0.035), (-9, 0, 0), lambda q: leaf(q, 0.29, 0.17, 0.028, 0.03))), k.mix(0xF7A9C0, 0xFBD3DC, 0.08), 0.008)
    k.paint(0.7 * smooth(0.76, 0.88, y), 0xE4668E)


# ---- 번개. 등에 번개 가시를 세운 호저다.

QUILL = pairs({
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.28, 0.10)), "Head": ("Body", (0, -0.14, -0.14)),
    "Fore": ("Body", (0, 0.20, -0.08)), "Mid": ("Body", (0, 0.24, 0.16)), "Rear": ("Body", (0, 0.10, 0.42)),
}, {
    "Side": ("Body", (0.32, 0.12, 0.14)), "Ear": ("Head", (0.27, 0.10, -0.26)),
    "Leg": ("Body", (0.25, -0.38, -0.18)), "Hind": ("Body", (0.29, -0.38, 0.30)),
})


def quill(k):
    p = k.p
    x, y, z = p.T
    fur = k.mix(0x123E36, 0x1E5A46, 0.14)
    k.on("Body")
    k.add(ball(p, (0, -0.12, 0.12), (1.08, 0.86, 1.04)), fur)
    for s, end in ((1, "R"), (-1, "L")):
        for bone, at in (("Leg", (0.27, -0.20)), ("Hind", (0.32, 0.30))):
            k.on(bone + end)
            a, c = at
            k.add(tube(p, [(s * a, -0.38, c), (s * (a + 0.03), -0.51, c - 0.02)], [0.13, 0.10]), 0x17473A, 0.04)
            for way in (-0.07, 0.0, 0.07):
                k.add(tube(p, [(s * (a + 0.03) + way, -0.54, c - 0.08), (s * (a + 0.03) + way * 1.2, -0.575, c - 0.19)], [0.040, 0.010]), 0xD9E86A, 0.012)
    k.on("Head")
    k.add(ball(p, *QUILL_FACE), 0x5E8F6C, 0.05)
    # 눈가를 두른 어두운 가면과 밝은 주둥이
    k.paint(0.75 * smooth(0.03, 0.14, y + 0.5 * np.abs(x) - 0.02) * (z < -0.1), 0x1A4A3C)
    k.paint(0.8 * smooth(0.24, 0.10, np.hypot(x, (y + 0.28) * 1.25)) * (z < -0.4), 0xB4CFA0)
    blush(k, QUILL_FACE, 0.27, -0.21, 0.11, 0xE8D24A, 0.55)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Ear" + end)
        k.add(turned(p, (s * 0.25, 0.08, -0.30), (10, -s * 22, -s * 34), lambda q: leaf(q, 0.27, 0.19, 0.045, -0.02)), 0x17473A, 0.03)
        k.paint(0.8 * smooth(0.03, 0.0, turned(p, (s * 0.262, 0.115, -0.335), (10, -s * 22, -s * 34), lambda q: leaf(q, 0.18, 0.10, 0.04, -0.02))), 0xC8D85A)

        k.on("Head")
        for n, (low, long) in enumerate(((0.02, 0.26), (-0.12, 0.30), (-0.25, 0.24))):
            k.add(turned(p, (s * 0.30, low - 0.02, -0.24), (0, s * 26, -s * (82 + n * 22)), lambda q: leaf(q, long, 0.12, 0.024)), 0xBFE070, 0.02)

    def bolt(bone, at, way, long):
        """번개 모양의 납작한 칼날. 뿌리는 어둡고 끝은 환하다."""
        at, way = v(*at), v(*way) / np.linalg.norm(way)
        face = v(0, 0, 1) if abs(way[2]) < 0.75 else v(0, 1, 0)
        over = np.cross(way, face)
        over /= np.linalg.norm(over)
        if at[0] < 0:
            over = -over
        q = p - at
        t, o, deep = q @ way / long, q @ over, np.abs(q @ np.cross(over, way))
        edge = [(-0.085, -0.15), (0.085, -0.15), (0.105, 0.36), (0.050, 0.34), (0.095, 0.66), (0.036, 0.64), (0.020, 1.0), (-0.050, 0.58), (-0.004, 0.60), (-0.078, 0.28), (-0.022, 0.30)]
        flat = polygon(o, t * long, [(a, b * long) for a, b in edge])
        shape = np.maximum(flat, deep - 0.048 * (1 - 0.72 * np.clip(t, 0, 1))) * 0.9
        k.on(bone)
        t = np.clip(t, 0, 1)[:, None]
        k.add(shape, (rgb(0x1F6A48) * (1 - t) + rgb(0x8FE03A) * t) * (1 - smooth(0.30, 0.62, t)) + rgb(0xFFF06A) * smooth(0.30, 0.62, t), 0.012)

    for bone, at, way, long in (
        ("Fore", (0, 0.20, -0.14), (0.05, 1, -0.10), 0.62), ("Fore", (0.17, 0.16, -0.12), (0.42, 1, -0.12), 0.54), ("Fore", (-0.17, 0.16, -0.12), (-0.46, 1, -0.08), 0.56),
        ("Mid", (0.09, 0.24, 0.10), (0.16, 1, 0.22), 0.66), ("Mid", (-0.11, 0.24, 0.12), (-0.22, 1, 0.20), 0.64), ("Mid", (0.0, 0.20, 0.30), (0.0, 1, 0.55), 0.62),
        ("Rear", (0.16, 0.12, 0.44), (0.28, 0.8, 0.8), 0.54), ("Rear", (-0.16, 0.12, 0.44), (-0.28, 0.8, 0.8), 0.54), ("Rear", (0.0, -0.02, 0.56), (0.04, 0.75, 1), 0.50),
        ("SideR", (0.34, 0.12, 0.04), (0.95, 0.95, 0.0), 0.58), ("SideR", (0.36, 0.08, 0.28), (0.95, 0.75, 0.50), 0.56), ("SideR", (0.46, -0.08, 0.16), (1, 0.28, 0.22), 0.46),
        ("SideL", (-0.34, 0.12, 0.04), (-0.98, 0.92, 0.0), 0.58), ("SideL", (-0.36, 0.08, 0.28), (-0.95, 0.75, 0.50), 0.56), ("SideL", (-0.46, -0.08, 0.16), (-1, 0.28, 0.22), 0.46),
    ):
        bolt(bone, at, way, long)


# ---- 기운. 등지느러미가 칼날처럼 선 쏠배감펭이다. 땅에 닿지 않고 헤엄친다.

FISH = pairs({
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.08, 0.06)),
    "Fore": ("Body", (0, 0.26, -0.16)), "Mid": ("Body", (0, 0.30, 0.06)), "Rear": ("Body", (0, 0.22, 0.28)),
    "Tail1": ("Body", (0, -0.06, 0.40)), "Tail2": ("Tail1", (0, -0.04, 0.60)),
}, {"Fin": ("Body", (0.42, -0.12, -0.02)), "FinTip": ("Fin*", (0.66, -0.10, 0.02)), "Keel": ("Body", (0.16, -0.40, 0.04))})


def fish(k):
    p = k.p
    x, y, z = p.T
    k.on("Body")
    k.add(ball(p, *FISH_FACE), 0xBDEEF6)
    k.add(ball(p, (0, -0.06, 0.18), (0.78, 0.74, 0.74)), 0xBDEEF6, 0.08)
    # 몸을 두른 짙은 줄과, 속에서 배로 새어 나오는 따뜻한 빛
    k.paint(0.85 * smooth(0.10, 0.45, np.sin((z + 0.35 * y * y) * 21 + 0.6)) * smooth(-0.30, -0.16, z) * smooth(-0.34, -0.10, y), 0x6656C8)
    k.paint(0.9 * smooth(-0.14, -0.40, y - 0.15 * np.abs(x)), 0xFFE9A0)
    blush(k, FISH_FACE, 0.30, -0.17, 0.12, 0xF49AB0, 0.55)
    k.limb("Tail1", "Tail2", soft=0.08)
    k.add(tube(p, [(0, -0.06, 0.40), (0, -0.05, 0.62)], [0.21, 0.08]), 0xA4E2F2, 0.07)
    k.on("Tail2")
    for up in (62, 30, 0, -30, -62):
        way = math.radians(up)
        k.add(turned(p, (0, -0.04, 0.60), (90 - up, 0, 0), lambda q: leaf(np.stack([q[:, 2], q[:, 1], q[:, 0]], 1), 0.42, 0.20, 0.020)), 0xD6F8FA if up % 60 else 0x8878E0, 0.02)

    def spine(bone, at, way, long, wide):
        """등에 선 칼날. 뿌리에서 끝으로 갈수록 하얗게 달아오른다."""
        at, way = v(*at), v(*way) / np.linalg.norm(way)
        t = np.clip((p - at) @ way / long, 0, 1)[:, None]
        band = smooth(0.2, 0.6, np.sin(t * 17))
        k.on(bone)
        k.add(tube(p, [at, at + way * long * 0.45 + v(0, 0, 0.03), at + way * long], [wide, wide * 0.72, 0.004]),
              (rgb(0x5A4CC0) * (1 - band) + rgb(0xBDEEF8) * band) * (1 - smooth(0.5, 0.85, t)) + rgb(0xFFE88A) * smooth(0.5, 0.85, t), 0.03)

    for bone, at, way, long, wide in (
        ("Fore", (0, 0.28, -0.20), (0, 1, -0.16), 0.54, 0.080), ("Fore", (0.15, 0.25, -0.16), (0.40, 1, -0.10), 0.50, 0.070), ("Fore", (-0.15, 0.25, -0.16), (-0.40, 1, -0.10), 0.50, 0.070),
        ("Mid", (0, 0.30, 0.04), (0, 1, 0.10), 0.66, 0.088), ("Mid", (0.20, 0.24, 0.06), (0.62, 1, 0.10), 0.60, 0.076), ("Mid", (-0.20, 0.24, 0.06), (-0.62, 1, 0.10), 0.60, 0.076),
        ("Rear", (0, 0.24, 0.26), (0, 1, 0.55), 0.58, 0.080), ("Rear", (0.15, 0.20, 0.28), (0.55, 1, 0.70), 0.52, 0.068), ("Rear", (-0.15, 0.20, 0.28), (-0.55, 1, 0.70), 0.52, 0.068),
    ):
        spine(bone, at, way, long, wide)
    for s, end in ((1, "R"), (-1, "L")):
        # 부채처럼 펼친 가슴지느러미. 살마다 끝이 뾰족하다.
        k.limb("Fin" + end, "FinTip" + end, soft=0.08)
        for i, up in enumerate((38, 14, -10, -34, -58)):
            long = 0.56 - 0.035 * abs(i - 1.5)
            ray = turned(p, (s * 0.38, -0.12, -0.02), (0, s * 24, -s * (90 - up)), lambda q: leaf(q, long, 0.17, 0.020, 0.05))
            k.add(ray, 0x8878E0 if i % 2 else 0xD6F8FA, 0.018)
        k.paint(smooth(0.72, 0.88, np.hypot(x, y)) * (s * x > 0.6), 0xFFE88A)
        k.on("Keel" + end)
        k.add(turned(p, (s * 0.15, -0.38, 0.0), (-28, 0, s * 158), lambda q: leaf(np.stack([q[:, 2], q[:, 1], q[:, 0]], 1), 0.25, 0.14, 0.020)), 0x8878E0, 0.02)


BOX = (-1.05, -0.72, -1.0), (1.05, 1.02, 1.08)
out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("Nature", lamb, *BOX, 0.0115, 9000, LAMB)
sculpt("FreshWater", newt, *BOX, 0.0115, 9000, NEWT)
sculpt("Electricity", quill, *BOX, 0.0115, 9000, QUILL)
sculpt("Energy", fish, *BOX, 0.0115, 9000, FISH)
export(out)
if view:
    picture(view[0], {o.name: (i * 1.9 - 2.85, 0) for i, o in enumerate(made)}, (0.5, 2.2))
