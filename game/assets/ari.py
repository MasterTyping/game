"""아리 공주와, 보스들에게서 되찾아 걸친 것들. 둘은 뼈대가 같다. 바닥은 -1.7이고 앞은 -z다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/ari.py -- \
    game/assets/ari.glb [미리보기.png]

눈과 입, 수정 왕관과 손에 드는 것은 게임이 뼈에 붙여 그린다. 자리(모형의 원점에서 잰 기본 자세의 좌표):
- 눈 (±0.236, 0.71, -0.524), 바깥으로 0.38라디안 돌아간다. 입 (0, 0.49, -0.58). 둘 다 Head.
- 손아귀 (±1.165, -0.005, 0), Hand. 손바닥은 아래(-y)를 보고 자루는 앞뒤(z)로 놓이며 반지름은 0.045쯤이다.
- 등 (0, -0.1, 0.46)은 망토와 뒷머리 사이, (0, 0, 1.02)는 뒷머리 바깥. 둘 다 Chest.
- 허리 뒤 (±0.3, -0.5, 0.6)은 망토 바깥, 허리 옆 (±0.55, -0.55, 0). 둘 다 Hips.
- 머리카락 꼭대기 (0, 1.55, 0.07). 수정 왕관의 원점은 (0, 1.7, -0.02)이고 0.95배면 작은 왕관을 감싼다. Head.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *

BONES = {
    "Hips": (None, (0, -0.5, 0)), "Spine": ("Hips", (0, -0.34, 0)), "Chest": ("Spine", (0, -0.12, 0)), "Head": ("Chest", (0, 0.2, 0)),
    "HairB1": ("Head", (0, 0.42, 0.64)), "HairB2": ("HairB1", (0, -0.05, 0.8)), "HairB3": ("HairB2", (0, -0.5, 0.94)),
}
# 치마는 둘레의 여섯 뼈를 따른다. 앞에서 오른쪽으로 돈다.
SKIRT = ["Skirt" + n for n in ("F", "FR", "BR", "B", "BL", "FL")]
for i, name in enumerate(SKIRT):
    BONES[name] = ("Hips", (0.34 * math.sin(math.tau * i / 6), -0.52, -0.34 * math.cos(math.tau * i / 6)))
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {"Arm" + end: ("Chest", (s * 0.3, 0.06, 0)), "Fore" + end: ("Arm" + end, (s * 0.64, 0.06, 0)), "Hand" + end: ("Fore" + end, (s * 0.97, 0.06, 0)),
              "Thigh" + end: ("Hips", (s * 0.16, -0.58, 0)), "Shin" + end: ("Thigh" + end, (s * 0.175, -1.0, 0)), "Foot" + end: ("Shin" + end, (s * 0.18, -1.44, 0.03)),
              "Hair" + end + "1": ("Head", (s * 0.63, 0.46, -0.38)), "Hair" + end + "2": ("Hair" + end + "1", (s * 0.58, 0.08, -0.46)),
              "Cape" + end + "1": ("Chest", (s * 0.26, 0.08, 0.24)), "Cape" + end + "2": ("Cape" + end + "1", (s * 0.42, -0.5, 0.5))}

RAINBOW = (0xF2808E, 0xF9AE78, 0xF7DE84, 0x93DBA0, 0x7FC0F0, 0x858CE6, 0xC294EE)


def rainbow(k, start, end):
    """머리카락은 높이 start에서 end로 내려가며 빨강에서 보라로 물든다."""
    p = k.p
    t = np.clip((start - p[:, 1]) / (start - end) + 0.05 * noise(p * v(1, 0.3, 1), 0.16), 0, 1) * (len(RAINBOW) - 1)
    hair = np.stack([np.interp(t, range(len(RAINBOW)), channel) for channel in np.array([rgb(c) for c in RAINBOW]).T], 1)
    strand = smooth(-0.5, 0.8, noise(p * v(1, 0.22, 1), 0.07))[:, None] * 0.3
    return (hair * (1 - strand) + rgb(0xFFF4EE) * strand).astype(np.float32)


def torso(k):
    """이제부터 붙이는 덩어리는 가슴에서 엉덩이까지 등뼈를 따르고, 그 아래는 치마의 뼈를 따른다."""
    k.skirt("Hips", *SKIRT, top=-0.45, low=-0.95)
    if k.bones:
        order, y = list(k.bones), k.p[:, 1]
        up, chest = smooth(-0.44, -0.24, y), smooth(-0.22, 0.0, y)
        k.hold[:, order.index("Hips")] *= 1 - up
        k.hold[:, order.index("Spine")] = up * (1 - chest)
        k.hold[:, order.index("Chest")] = up * chest


def dress(k):
    """흰 드레스 위에 앞이 열린 연보라 겉치마. 앞자락이 짧아 다리와 구두가 보인다."""
    p = k.p
    a, r = np.arctan2(p[:, 0], -p[:, 2]), np.hypot(p[:, 0], p[:, 2])
    gold = k.mix(0xC98F2E, 0xFFDE82, 0.12)
    white = k.mix(0xEDE6FA, 0xFFFDF8, 0.2, 0.3)
    hem = lambda a: -1.22 + 0.15 * np.maximum(np.cos(a), 0) ** 2
    shape = [(0.15, -0.22), (0.2, -0.32), (0.4, -0.48), (0.57, -0.78), (0.7, -1.1), (0.76, -1.34)]
    torso(k)
    k.add(np.maximum(lathe(p, shape, 0.92, 14, 0.018, -0.4, -1.2), hem(a) - p[:, 1]), white)
    for i in range(26):
        t = math.tau * i / 26
        y = hem(t)
        wide = 0.735 + (-1.22 - y) * 0.25
        k.add(ball(p, (wide * math.sin(t), y + 0.02, -0.92 * wide * math.cos(t)), (0.17, 0.12, 0.17)), white, 0.03)
    low = np.clip((-0.36 - p[:, 1]) / 0.8, 0, 1)[:, None]
    lilac = (rgb(0xD9C6FA) * (1 - low) + rgb(0x9474D8) * low).astype(np.float32)
    end = hem(a) + 0.15 + 0.035 * np.abs(np.sin(a * 7))
    gap = 0.2 + 0.55 * np.clip((-0.36 - p[:, 1]) / 0.75, 0, 1)
    over = lathe(p, [(x + 0.045, y) for x, y in shape], 0.92, 9, 0.028, -0.4, -1.2, 0.4)
    rim = np.maximum((gap - np.abs(a)) * r, end - p[:, 1])
    k.add(np.maximum(over, rim), lilac, 0.012)
    # 칠하면 번지므로 금빛 단은 살짝 도드라지게 붙인다.
    k.add(np.maximum(np.maximum(over - 0.014, np.abs(rim + 0.024) - 0.022), p[:, 1] + 0.34), gold, 0.005)
    # 속을 비워 다리가 움직일 자리를 만든다.
    k.cut(lathe(p, [(0.05, -0.5), (0.33, -0.56), (0.5, -0.8), (0.635, -1.1), (0.7, -1.4)], 0.92, 14, 0.018, -0.4, -1.2), 0xB9A2E8)
    torso(k)
    k.add(lathe(p, [(0.1, 0.23), (0.22, 0.16), (0.25, 0.03), (0.19, -0.22), (0.21, -0.36)], 0.84), white, 0.03)
    k.paint(smooth(0.03, 0.015, np.abs(p[:, 0]) - 0.035 - 0.42 * np.clip(p[:, 1] + 0.25, 0, 1)) * (p[:, 1] > -0.27) * (p[:, 1] < 0.12) * (p[:, 2] < 0) * (r < 0.3), 0xC9B2F5)
    k.add(ring(p, (0, -0.29, 0), (0, 1, 0), 0.19, 0.04, 1.4), 0x9474D8)
    # 허리 뒤의 리본
    k.on("Hips")
    for s in (-1, 1):
        k.add(tube(p, [(0, -0.3, 0.23), (s * 0.18, -0.2, 0.3), (s * 0.27, -0.33, 0.32), (0, -0.33, 0.25)], [0.03, 0.06, 0.055, 0.03]), 0x9474D8, 0.03)


def leg(k, s, end):
    p = k.p
    x = s * 0.18
    k.limb("Hips", "Thigh" + end, "Shin" + end, "Foot" + end, soft=0.09)
    d = tube(p, [(s * 0.15, -0.5, 0), (s * 0.175, -1.0, 0), (x, -1.16, 0.02), (x, -1.5, 0.03)], [0.125, 0.09, 0.094, 0.07])
    k.add(d, k.mix(0xF9C8B8, 0xFFE3D5, 0.4, 0.6), 0.03)
    # 흰 양말과 끈 달린 구두
    k.add(np.maximum(d - 0.012, p[:, 1] + 1.14), k.mix(0xE6D8FB, 0xF8F0FF, 0.2, 0.3), 0.01)
    k.add(ring(p, (x, -1.14, 0.018), (0, 1, 0), 0.1, 0.024), 0xB79BEA)
    k.on("Foot" + end)
    shoe = k.mix(0x8A68D0, 0xB596F0, 0.15)
    foot = np.minimum(ball(p, (x, -1.61, -0.1), (0.27, 0.23, 0.45)), ball(p, (x, -1.6, 0.05), (0.22, 0.24, 0.25)))
    k.add(np.maximum(foot, -1.695 - p[:, 1]), shoe, 0.04)
    k.add(np.maximum(np.maximum(foot - 0.014, p[:, 1] + 1.655), -1.7 - p[:, 1]), 0xF3C65B, 0.008)
    k.add(ring(p, (x, -1.44, 0.03), (0, 1, 0.15), 0.08, 0.022, 1.4), 0x8A68D0, 0.01)
    k.add(ball(p, (x, -1.44, -0.08), (0.09, 0.09, 0.06)), 0xF3C65B, 0.005)


def arm(k, s, end):
    p = k.p
    # 손은 모서리가 많아 밝게 뜨므로 얼굴보다 조금 짙다.
    skin = k.mix(0xEDB5A2, 0xF7D0C0, 0.4, 0.6)
    white = k.mix(0xEADFFC, 0xFFF9FF, 0.2, 0.3)
    k.limb("Chest", "Arm" + end, "Fore" + end, "Hand" + end, soft=0.08)
    k.add(tube(p, [(s * 0.22, 0.05, 0), (s * 0.64, 0.06, 0), (s * 1.0, 0.06, 0)], [0.095, 0.08, 0.06]), skin, 0.03)
    # 손목에서 나팔처럼 벌어지는 소매
    x, flare = s * p[:, 0], np.hypot(p[:, 1] - 0.06, p[:, 2])
    turn = np.arctan2(p[:, 2], p[:, 1] - 0.06)
    lip = 0.945 + 0.02 * np.cos(turn * 7)
    sleeve = np.maximum(np.maximum(np.abs(flare - 0.09 - 0.42 * np.clip(x - 0.66, 0, 1) ** 1.3) - 0.02, 0.6 - x), x - lip) * 0.8
    k.add(sleeve, k.mix(0xC9B2F5, 0xE9DDFF, 0.18), 0.01)
    k.add(np.maximum(np.maximum(np.abs(flare - 0.09 - 0.42 * np.clip(x - 0.66, 0, 1) ** 1.3) - 0.03, lip - 0.035 - x), x - lip) * 0.8, 0xF3C65B, 0.004)
    # 봉긋한 어깨
    k.on("Arm" + end)
    k.add(ball(p, (s * 0.35, 0.06, 0), (0.33, 0.34, 0.34)) + 0.011 * np.sin(np.arctan2(p[:, 2], p[:, 1] - 0.06) * 9), white, 0.03)
    k.add(ring(p, (s * 0.5, 0.06, 0), (1, 0, 0), 0.095, 0.026), 0x9474D8, 0.008)
    # 손바닥은 아래를 보고, 앞뒤(z)로 놓인 자루를 쥐듯 손가락을 살짝 말았다.
    k.limb("Fore" + end, "Hand" + end, soft=0.04)
    k.add(ball(p, (s * 1.08, 0.07, 0), (0.22, 0.13, 0.21)), skin, 0.04)
    for i, long in enumerate((0.0, 0.018, 0.014, -0.01)):
        z = -0.078 + i * 0.052
        k.add(tube(p, [(s * 1.14, 0.075, z), (s * (1.215 + long), 0.055, z * 1.1), (s * (1.235 + long), -0.02, z * 1.1), (s * (1.19 + long), -0.07, z * 1.05)], [0.04, 0.038, 0.034, 0.027]), skin, 0.012)
    k.add(tube(p, [(s * 1.03, 0.05, -0.07), (s * 1.07, 0.0, -0.14), (s * 1.12, -0.045, -0.13)], [0.042, 0.038, 0.029]), skin, 0.02)


def lock(p, path, radii, fine=4):
    """꺾인 곳을 둥글린 머리카락 가닥."""
    knots = np.array([(*at, r) for at, r in zip(path, radii)])
    knots = np.vstack([2 * knots[0] - knots[1], knots, 2 * knots[-1] - knots[-2]])
    out = [((2 * b) + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t**3) / 2
           for a, b, c, d in zip(knots, knots[1:], knots[2:], knots[3:]) for t in np.arange(fine) / fine] + [knots[-2]]
    return tube(p, [q[:3] for q in out], [max(q[3], 0.008) for q in out])


def head(k):
    p = k.p
    a = np.arctan2(p[:, 0], -p[:, 2])
    gold = k.mix(0xC98F2E, 0xFFDE82, 0.12)
    skin = k.mix(0xF9C8B8, 0xFFE3D5, 0.5, 0.6)
    k.limb("Chest", "Head", soft=0.05)
    k.add(tube(p, [(0, 0.1, 0), (0, 0.34, 0)], [0.1, 0.1]), skin)
    # 얼굴. 볼이 통통하고 턱이 갸름하다.
    k.on("Head")
    k.add(ball(p, (0, 0.82, 0), (1.2, 1.16, 1.12)), skin, 0.02)
    k.add(ball(p, (0, 0.59, -0.15), (0.92, 0.68, 0.8)), skin, 0.24)
    k.add(ball(p, (0, 0.65, -0.566), (0.07, 0.06, 0.07)), skin, 0.06)
    for s in (-1, 1):
        k.add(ball(p, (s * 0.584, 0.7, 0), (0.1, 0.22, 0.16)), skin, 0.04)
        k.paint(0.55 * smooth(0.15, 0.03, np.linalg.norm((p - v(s * 0.35, 0.57, -0.46)) * v(1, 1.5, 1), axis=1)), 0xF58CA0)
    hair = rainbow(k, 1.5, -0.9)
    cap = np.maximum(ball(p, (0, 0.89, 0.07), (1.4, 1.32, 1.32)), -ball(p, (0, 0.6, -0.68), (1.04, 1.24, 1.12)))
    k.add(cap + 0.008 * np.sin(a * 34), hair, 0.02)
    # 뒷머리는 굽이치며 치마 끝까지 내려온다. 등과의 틈으로 망토가 지나간다.
    k.limb("Head", "HairB1", "HairB2", "HairB3", soft=0.2)
    for i in range(9):
        s = (i - 4) / 4
        path = []
        for n in range(9):
            t = n / 8
            path.append((s * (0.5 + 0.14 * t) + 0.07 * math.sin(t * 7 + i * 1.9) * t, 0.88 - (1.86 - 0.3 * abs(s) + 0.1 * math.sin(i * 2.3)) * t,
                         0.54 * math.sqrt(1 - 0.6 * s * s) + 0.5 * t * (1 - 0.2 * s * s) + 0.05 * math.cos(t * 6 + i)))
        path.append((path[-1][0] + 0.08 * s, path[-1][1] - 0.13, path[-1][2] - 0.02))
        k.add(tube(p, path, [0.2, 0.2, 0.185, 0.18, 0.17, 0.155, 0.13, 0.1, 0.06, 0.008]), hair, 0.05)
    # 얼굴 옆으로 흘러내린 가닥
    near = rainbow(k, 1.5, -0.2)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Head")
        k.add(lock(p, [(s * 0.6, 1.08, -0.16), (s * 0.71, 0.7, -0.1), (s * 0.68, 0.46, -0.1), (s * 0.73, 0.27, -0.13)], [0.14, 0.125, 0.085, 0.012]), near, 0.024)
        k.limb("Head", "Hair" + end + "1", "Hair" + end + "2", soft=0.12)
        k.add(lock(p, [(s * 0.48, 1.24, -0.32), (s * 0.65, 0.88, -0.34), (s * 0.62, 0.52, -0.38), (s * 0.55, 0.24, -0.43), (s * 0.61, -0.04, -0.46), (s * 0.52, -0.3, -0.48)], [0.1, 0.124, 0.116, 0.1, 0.075, 0.012]), near, 0.024)
    # 앞머리
    k.on("Head")
    for x, y, lean, wide in ((-0.43, 0.78, -0.07, 0.1), (-0.28, 0.95, -0.11, 0.116), (-0.12, 0.88, -0.1, 0.1), (0.02, 1.01, -0.06, 0.09), (0.16, 0.92, 0.09, 0.11), (0.31, 0.97, 0.11, 0.11), (0.45, 0.76, 0.07, 0.096)):
        z = -0.57 * math.sqrt(1 - (x / 0.72) ** 2)
        k.add(tube(p, [(x * 0.35 + 0.04, 1.48, -0.2), (x * 0.8, 1.32, z * 0.82 - 0.03), (x, 1.12, z - 0.03), (x + lean, y, z - 0.024)], [0.1, wide * 1.05, wide, 0.012]), near, 0.016)
    # 양옆의 꽃
    for s in (-1, 1):
        for i in range(5):
            t = math.tau * i / 5 + 0.3
            k.add(ball(p, (s * 0.69, 1.11 + 0.084 * math.cos(t), -0.23 + 0.084 * math.sin(t)), (0.09, 0.12, 0.12)), 0xFFFDF8, 0.01)
        k.add(ball(p, (s * 0.72, 1.11, -0.23), 0.08), 0xF3C65B, 0.01)
    # 작은 왕관. 보석은 보는 쪽에서 왼쪽부터 흙, 바람, 불, 물의 색이다. 수정 왕관이 덧씌워지므로 낮다.
    q, tilt = p - v(0, 1.6, -0.05), math.radians(8)
    q = np.stack([q[:, 0], q[:, 1] * math.cos(tilt) + q[:, 2] * math.sin(tilt), q[:, 2] * math.cos(tilt) - q[:, 1] * math.sin(tilt)], 1)
    r, b = np.hypot(q[:, 0], q[:, 2]), np.arctan2(q[:, 0], -q[:, 2])
    tall = 0.04 + 0.12 * np.abs(np.cos(b * 3.5)) ** 2.5
    k.add(np.maximum(np.maximum(np.abs(r - 0.28 - 0.1 * q[:, 1]) - 0.024, q[:, 1] - tall), -0.12 - q[:, 1]) * 0.75, gold, 0.006)
    k.add(ring(q, (0, -0.07, 0), (0, 1, 0), 0.275, 0.034), gold, 0.01)
    for i in range(7):
        t = math.tau * i / 7
        k.add(ball(q, (0.298 * math.sin(t), 0.16, -0.298 * math.cos(t)), 0.06), 0xFFF3C8, 0.008)
    for t, color in ((0.98, 0xB87430), (0.33, 0x4FE0B4), (-0.33, 0xFF6A2A), (-0.98, 0x2F96FF)):
        k.add(ball(q, (0.295 * math.sin(t), 0.01, -0.295 * math.cos(t)), (0.11, 0.12, 0.11)), color, 0.006)


def ari(k):
    dress(k)
    for s, end in ((1, "R"), (-1, "L")):
        leg(k, s, end)
        arm(k, s, end)
    head(k)


def cog(p, at, axis, wide, teeth, thick):
    """axis(0은 x, 2는 z)를 보는 톱니바퀴."""
    q = p - v(*at)
    h, x, y = q[:, axis], q[:, 2 - axis], q[:, 1]
    r, t = np.hypot(x, y), np.arctan2(y, x)
    edge = r - wide * (0.86 + 0.14 * np.clip(np.cos(t * teeth) * 3, -1, 1))
    return np.maximum(np.maximum(edge, wide * 0.42 - r), np.abs(h) - thick) * 0.8


def ari_arms(k):
    """도둑의 망토, 팔랑의 구슬 띠, 째깍의 톱니, 반짝의 꽃잎. 공주의 옷 위에 덧입는다."""
    p = k.p
    y = p[:, 1]
    gold = k.mix(0x8A5A1E, 0xF0BE55, 0.14, 0.2)
    # 망토. 등의 두 뼈가 양쪽 자락을 이끈다.
    k.on("Chest")
    if k.bones:
        order = list(k.bones)
        loose, far, right = smooth(0.14, -0.1, y), smooth(-0.25, -0.75, y), smooth(-0.2, 0.2, p[:, 0])
        k.hold[:, order.index("Chest")] = 1 - loose
        for end, share in (("R", right), ("L", 1 - right)):
            k.hold[:, order.index("Cape" + end + "1")] = loose * share * (1 - far)
            k.hold[:, order.index("Cape" + end + "2")] = loose * share * far
    a = np.arctan2(p[:, 0], p[:, 2])
    shape = [(0.2, 0.22), (0.31, 0.12), (0.43, -0.2), (0.68, -0.55), (0.96, -0.95), (1.14, -1.25)]
    side = (np.abs(a) - 0.95 - 0.55 * smooth(0.1, -1.0, y)) * np.hypot(p[:, 0], p[:, 2])
    hem = -1.02 - 0.12 * np.abs(np.sin(a * 3.2)) - y
    outer = lathe(p, shape, 0.8, 9, 0.03, 0.1, -1.1)
    inner = lathe(p, [(r - 0.05, h) for r, h in shape], 0.8, 9, 0.03, 0.1, -1.1)
    rim = np.maximum(side, hem)
    k.add(np.maximum(np.maximum(outer, -inner), rim), k.mix(0x2A1E5C, 0x5E45A8, 0.35))
    k.paint((inner < 0.012) * (outer < 0.0), 0x9A2A5C)
    k.add(np.maximum(np.maximum(outer - 0.012, -inner - 0.012), np.abs(rim + 0.025) - 0.025), gold, 0.006)
    # 어깨를 감싼 깃과 두건을 여미던 브로치
    k.on("Chest")
    for s in (-1, 1):
        k.add(tube(p, [(s * 0.1, 0.18, 0.24), (s * 0.25, 0.17, 0.12), (s * 0.23, 0.16, -0.1), (0, 0.07, -0.25)], [0.07, 0.07, 0.06, 0.05]), k.mix(0x2A1E5C, 0x5E45A8, 0.2), 0.03)
    k.add(ring(p, (0, 0.06, -0.29), (0, 0.1, 1), 0.085, 0.03), gold)
    k.add(ball(p, (0, 0.06, -0.3), (0.14, 0.14, 0.1)), 0xE8486A)
    # 팔랑의 구슬 띠. 왼어깨에서 오른쪽 허리로 두른다.
    torso(k)
    loop = [(0.3 * math.cos(t), -0.12 - 0.2 * math.cos(t), -0.28 * math.sin(t)) for t in np.linspace(0, math.tau, 21)]
    k.add(tube(p, loop, [0.02] * 21), 0x8A5A2C)
    for i, at in enumerate(loop[:-1]):
        k.add(ball(p, at, 0.105 if i % 2 else 0.07), (0xFF7A4A, 0x4FB4FF, 0x5FE0B0, 0xF3C65B)[i // 2 % 4] if i % 2 else 0xFFF3D8, 0.006)
    for s, end in ((1, "R"), (-1, "L")):
        # 째깍의 톱니 어깨 장식
        k.on("Arm" + end)
        for i in range(2):
            at = (s * (0.39 + i * 0.13), 0.07, 0)
            plate = ball(p, at, (0.42 - i * 0.06, 0.46 - i * 0.08, 0.48 - i * 0.08))
            hole = ball(p, (at[0], 0.03, 0), (0.36 - i * 0.06, 0.38 - i * 0.08, 0.4 - i * 0.08))
            k.add(np.maximum(np.maximum(plate, -hole), 0.06 - y), k.mix(0x7A4A24, 0xD08B4A, 0.14))
        k.add(cog(p, (s * 0.6, 0.27, 0), 2, 0.24, 9, 0.04), gold)
        k.add(cog(p, (s * 0.4, 0.13, -0.25), 2, 0.13, 8, 0.028), gold)
        k.add(ball(p, (s * 0.4, 0.13, -0.25), (0.1, 0.1, 0.09)), 0x4FD8CC)
    # 반짝의 수정 꽃잎. 앞은 드레스가, 뒤는 망토가 차지한다.
    k.skirt("Hips", *SKIRT, top=-0.42, low=-0.95)
    k.add(ring(p, (0, -0.35, 0), (0, 1, 0), 0.25, 0.05, 1.2), gold)
    for t in (0.85, 1.55, -0.85, -1.55):
        c, s = math.sin(t), -math.cos(t)
        out, across, down = p[:, 0] * c + p[:, 2] * s, p[:, 0] * s - p[:, 2] * c, (-0.34 - y) / 0.5
        wide = 0.2 * np.sqrt(np.clip(down * 1.25, 0, 1)) * np.sqrt(np.clip((1.05 - down) * 1.6, 0, 1))
        leaf = np.maximum(np.maximum(np.abs(out - 0.29 - 0.46 * np.clip(down, 0, 1.2) ** 0.8 + across**2 * 1.2) - 0.03, np.abs(across) - wide), np.maximum(-down, down - 1.05) * 0.5) * 0.7
        glow = np.clip(down, 0, 1)[:, None]
        k.add(leaf, (rgb(0xF27CB8) * (1 - glow) + rgb(0xA8F0EA) * glow).astype(np.float32), 0.01)
    k.on("Hips")
    k.add(ball(p, (0, -0.35, -0.28), (0.16, 0.18, 0.1)), 0x4FD8CC)


out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("Ari", ari, (-1.4, -1.76, -0.9), (1.4, 1.95, 1.45), 0.016, 25000, BONES, face=((0, 0.72, -0.4), (1.12, 1.12, 0.8)))
sculpt("AriArms", ari_arms, (-1.15, -1.3, -0.95), (1.15, 0.65, 1.1), 0.014, 11000, BONES)
export(out)
if view:
    picture(view[0], {"Ari": (0, 0), "AriArms": (4, 0)}, (0.35, 1.6, 3.4))
