"""정원의 정령 넷. 가운데가 원점이고 발밑은 -0.6, 앞은 -z다. 몸은 너비 1.2, 높이 1.1~1.3쯤이고 장식도 원점에서 1.0을 넘지 않는다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/critters/garden.py -- \
    game/assets/critters/garden.glb [미리보기.png]
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from clay import *

# ---- 아직 빚지 않은 정령의 자리. 모형을 만들면 지운다.

STUB = {"Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, 0, 0))}


def stub(color):
    def shape(k):
        k.on("Body")
        k.add(ball(k.p, (0, 0, 0), (1.2, 1.2, 1.1)), color)
    return shape


# ---- 민물. 말랑하고 맑은 개구리다.

FROG = {
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.34, 0.02)), "Head": ("Body", (0, 0.08, 0.04)),
    "Tongue1": ("Head", (-0.05, 0.085, -0.50)), "Tongue2": ("Tongue1", (-0.09, 0.0, -0.585)),
}
for s, end in ((1, "R"), (-1, "L")):
    FROG |= {"Eye" + end: ("Head", (s * 0.35, 0.26, -0.33)),
             "Arm" + end: ("Body", (s * 0.50, 0.04, -0.16)), "Hand" + end: ("Arm" + end, (s * 0.50, -0.42, -0.30)),
             "Leg" + end: ("Body", (s * 0.34, -0.36, 0.26)), "Foot" + end: ("Leg" + end, (s * 0.46, -0.52, 0.20))}


def frog(k):
    p = k.p
    x, y, z = p.T

    def round_body(q):
        # 배와, 그 위에 뚜껑처럼 얹힌 머리. 머리가 조금 나와 입술이 된다.
        return ball(q, (0, -0.08, 0.02), (1.17, 1.02, 1.08)), ball(q, (0, 0.17, -0.005), (1.09, 0.80, 1.09))

    belly, dome = round_body(p)
    # 오른쪽 위는 잿빛 초록, 왼쪽 아래는 연두로 물든다.
    lime = smooth(-0.55, 0.65, -x * 0.7 - y * 0.8 + 0.10 * noise(p, 0.25))
    skin = rgb(0x4F8A6C) * (1 - lime)[:, None] + rgb(0xA6D858) * lime[:, None]
    k.on("Body")
    k.add(belly, skin)
    # 입 밑의 깊은 물빛과 배 밑에 고인 밝은 빛
    k.paint(0.88 * smooth(0.42, 0.08, np.hypot(x * 0.85, y + 0.08)) * (z < 0), 0x1C5A42)
    k.paint(0.75 * smooth(0.05, 0.0, np.abs(np.hypot(x, (y + 0.08) * 1.12) - 0.44)) * smooth(-0.22, -0.40, y) * (z < 0), 0xE4F59A)
    k.on("Head")
    k.add(np.maximum(dome, 0.045 - y - 0.65 * x * x), skin, 0.05)
    k.paint(0.40 * smooth(0.20, 0.52, y), 0x9DB8A0)
    # 가운데가 높고 양 끝이 처진 입
    mouth = [front(lambda q: np.minimum(*round_body(q)), sx, 0.080 - 0.45 * sx * sx) for sx in np.linspace(-0.40, 0.40, 13)]
    k.cut(tube(p, mouth, [0.008] + [0.02] * 11 + [0.008]), 0x1E4436)
    for s, end in ((1, "R"), (-1, "L")):
        # 옆으로 붙은 눈의 테. 눈알은 게임이 붙인다.
        k.on("Eye" + end)
        k.add(turned(p, (s * 0.355, 0.265, -0.355), (12, -s * 40, s * 26), lambda q: ball(q, (0, 0, 0), (0.29, 0.37, 0.20))), skin * 0.9, 0.05)
        k.paint(smooth(0.022, 0.010, np.abs(turned(p, (s * 0.375, 0.27, -0.38), (12, -s * 40, s * 26), lambda q: ball(q, (0, 0, 0), (0.26, 0.345, 0.40))))), 0x1E4234)
        # 머리 위의 두 점
        k.on("Head")
        k.add(ball(p, (s * 0.155, 0.575, -0.12), (0.075, 0.075, 0.075)), 0x1C2A24, 0.015)
        # 잎처럼 넓적하게 늘어진 앞다리와 발가락 셋
        k.limb("Body", "Arm" + end, "Hand" + end, soft=0.09)
        arm = tube(p, [(s * 0.47, 0.13, -0.10), (s * 0.545, -0.12, -0.17), (s * 0.54, -0.34, -0.25), (s * 0.48, -0.50, -0.33)], [0.05, 0.155, 0.13, 0.08])
        k.add(arm, skin * 1.03, 0.035)
        k.paint(0.55 * smooth(0.03, -0.02, arm) * smooth(0.035, 0.012, np.abs(s * x - 0.50 + 0.25 * (y + 0.14) ** 2)) * (z < -0.12) * (y < 0.02), 0x55805E)
        k.on("Hand" + end)
        for way in (-0.09, 0.0, 0.09):
            k.add(np.maximum(tube(p, [(s * 0.485, -0.51, -0.35), (s * 0.47 + way, -0.565, -0.445 + abs(way) * 0.35)], [0.05, 0.036]), -0.6 - y), skin * 0.82, 0.03)
        # 접은 뒷다리와 물갈퀴
        k.limb("Body", "Leg" + end, "Foot" + end, soft=0.08)
        k.add(ball(p, (s * 0.40, -0.36, 0.24), (0.36, 0.38, 0.48)), skin * 0.95, 0.06)
        k.on("Foot" + end)
        for way in (-0.12, 0.0, 0.12):
            k.add(np.maximum(tube(p, [(s * 0.44, -0.53, 0.20), (s * 0.54 + way * 0.8, -0.565, 0.02 + abs(way) * 0.5)], [0.065, 0.04]), -0.6 - y), skin * 0.8, 0.05)
    # 왼쪽으로 빼문 혀끝
    k.limb("Tongue1", "Tongue2", soft=0.05)
    tongue = np.minimum(turned(p, (-0.09, -0.015, -0.575), (-6, 0, -16), lambda q: ball(q, (0, 0, 0), (0.21, 0.27, 0.085))), ball(p, (-0.06, 0.075, -0.51), (0.24, 0.12, 0.16)))
    k.add(tongue, k.mix(0x3F9C78, 0x86D8A6, 0.3), 0.02)
    k.paint(0.7 * smooth(0.016, 0.004, np.abs(x + 0.075 - 0.28 * y)) * (y > -0.07) * (tongue < 0.02), 0x246A5E)


BOX = (-1.05, -0.75, -1.05), (1.05, 1.05, 1.05)
out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("FreshWater", frog, (-0.85, -0.72, -0.85), (0.85, 0.75, 0.75), 0.0115, 9000, FROG)
sculpt("Nature", stub(0x8CC070), *BOX, 0.03, 1500, dict(STUB))
sculpt("Electricity", stub(0x1F6B4A), *BOX, 0.03, 1500, dict(STUB))
sculpt("Energy", stub(0xA8E4F4), *BOX, 0.03, 1500, dict(STUB))
export(out)
if view:
    picture(view[0], {o.name: (i * 1.9 - 2.85, 0) for i, o in enumerate(made)}, (0.5, 2.2))
