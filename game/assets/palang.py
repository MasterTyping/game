"""팔랑. 한 발 장대로 선 허수아비다. 바닥은 -1.8이다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/palang.py -- \
    game/assets/palang.glb [미리보기.png]

눈과 눈썹, 손에 든 바람개비는 게임이 뼈에 붙여 그린다.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *

BONES = {
    "Hips": (None, (0, -0.6, 0)),
    # 외다리 장대. 뛰거나 웅크릴 때 휜다.
    "Peg": ("Hips", (0, -0.95, 0)), "Foot": ("Peg", (0, -1.4, 0)),
    "CoatR": ("Hips", (0.55, -0.6, 0)), "CoatB": ("Hips", (0, -0.6, 0.45)), "CoatL": ("Hips", (-0.55, -0.6, 0)), "CoatF": ("Hips", (0, -0.6, -0.45)),
    "Spine": ("Hips", (0, -0.35, 0)), "Chest": ("Spine", (0, 0.05, 0)),
    "Scarf1": ("Chest", (-0.22, 0.38, -0.42)), "Scarf2": ("Scarf1", (-0.29, 0.08, -0.56)),
    "Head": ("Chest", (0, 0.58, 0)),
    "Hat": ("Head", (0, 1.5, 0)), "Hat2": ("Hat", (0.02, 1.92, 0.05)), "Hat3": ("Hat2", (0.12, 2.24, 0.2)),
}
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {"Arm" + end: ("Chest", (s * 0.32, 0.24, 0)), "Fore" + end: ("Arm" + end, (s * 0.95, 0.15, 0)), "Hand" + end: ("Fore" + end, (s * 1.55, 0.11, 0))}


def stitches(k, path, color=0x3A2A2E, size=0.028):
    for a, b in zip(path, path[1:]):
        a, b = v(*a), v(*b)
        k.add(tube(k.p, [a + (b - a) * 0.2, b - (b - a) * 0.2], [size, size]), color)


def palang(k):
    p = k.p
    bark = k.mix(0x6B4226, 0xA9743F, 0.12)
    k.limb("Spine", "Hips", "Peg", "Foot", soft=0.18)
    k.add(tube(p, [(0, -1.95, 0), (0.05, -1.2, 0.02), (0, 0.5, 0)], [0.17, 0.13, 0.13]) + 0.018 * np.sin(np.arctan2(p[:, 2], p[:, 0]) * 7 + p[:, 1] * 4), bark)
    k.on("Hips")
    straw = k.mix(0xB98532, 0xF3CE6C, 0.09)
    for i in range(22):
        a = math.tau * i / 22 + 0.1 * math.sin(i * 5)
        r, low = 0.5 + 0.12 * math.sin(i * 7), -1.35 - 0.16 * math.sin(i * 3.3)
        k.add(tube(p, [(0.35 * math.cos(a), -0.6, 0.3 * math.sin(a)), (r * math.cos(a), -1.05, r * 0.85 * math.sin(a)), ((r + 0.1) * math.cos(a), low, (r + 0.1) * 0.85 * math.sin(a))], [0.12, 0.1, 0.02]), straw, 0.03)
    # 해진 외투. 자락은 둘레의 네 뼈를 따른다.
    k.skirt("Hips", "CoatR", "CoatB", "CoatL", "CoatF", top=-0.45, low=-1.15)
    if k.bones:
        # 허리 위는 가슴까지 이어진 등뼈를 따른다.
        order, up, chest = list(k.bones), smooth(-0.55, -0.2, p[:, 1]), smooth(-0.1, 0.25, p[:, 1])
        k.hold[:, order.index("Hips")] *= 1 - up
        k.hold[:, order.index("Spine")] = up * (1 - chest)
        k.hold[:, order.index("Chest")] = up * chest
    a = np.arctan2(p[:, 2], p[:, 0])
    hem = -1.12 + 0.10 * np.sin(a * 7) + 0.07 * np.sin(a * 13 + 1)
    coat = lathe(p, [(0.30, 0.55), (0.44, 0.38), (0.55, 0.0), (0.66, -0.45), (0.95, -1.3)], 0.82, 9, 0.06, 0.3, -1.1)
    coat = np.maximum(coat, hem - p[:, 1])
    k.add(coat, k.mix(0x274F86, 0x4F8FC4, 0.35))
    k.paint(smooth(0.13, 0.09, p[:, 1] - hem) * (coat < 0.03), 0xD9A441)
    # 앞섶과 단추, 기운 자리
    k.paint(smooth(0.03, 0.015, np.abs(p[:, 0])) * (p[:, 2] < 0) * (p[:, 1] < 0.35) * (coat < 0.03), 0x1D3558)
    for y, z in ((0.12, -0.47), (-0.22, -0.55), (-0.56, -0.66)):
        k.on("Chest" if y > 0 else "Spine" if y > -0.5 else "Hips")
        k.add(ball(p, (0.10, y, z), (0.15, 0.15, 0.09)), 0xE8B23E)
    for x, y, w, color in ((-0.36, -0.55, 0.17, 0xB94A44), (0.42, -0.80, 0.15, 0x6D9C4A)):
        near = np.maximum(np.abs(p[:, 0] - x), np.abs(p[:, 1] - y)) - w
        k.skirt("Hips", "CoatR", "CoatB", "CoatL", "CoatF", top=-0.45, low=-1.15)
        k.add(np.maximum(np.maximum(coat - 0.022, near), p[:, 2]), color)
        k.paint(smooth(0.02, 0.0, np.abs(near + 0.035)) * (np.sin((p[:, 0] + p[:, 1]) * 60) > 0) * (p[:, 2] < 0) * (coat < 0.03), 0xF0E0B8)
    # 팔과 소매, 바람개비 자루를 쥔 지푸라기 손
    for s in (-1, 1):
        end = "L" if s < 0 else "R"
        k.limb("Chest", "Arm" + end, "Fore" + end, "Hand" + end, soft=0.14)
        k.add(tube(p, [(s * 0.3, 0.22, 0), (s * 0.8, 0.16, 0), (s * 1.75, 0.1, 0)], [0.1, 0.09, 0.08]), bark)
        for i in range(7):
            t = math.tau * i / 7
            k.add(tube(p, [(s * 1.1, 0.14, 0), (s * 1.45, 0.13 + 0.17 * math.cos(t), 0.17 * math.sin(t))], [0.1, 0.02]), straw, 0.03)
        sleeve = tube(p, [(s * 0.28, 0.26, 0), (s * 0.7, 0.14, 0), (s * 1.16, 0.12, 0)], [0.24, 0.23, 0.31]) + 0.025 * np.sin(p[:, 0] * 17 + p[:, 1] * 4)
        k.add(np.maximum(sleeve, np.abs(p[:, 0]) - 1.2 - 0.04 * np.sin(p[:, 1] * 22 + p[:, 2] * 15)), k.mix(0x274F86, 0x4F8FC4, 0.3), 0.1)
    for s in (-1, 1):
        k.on("HandL" if s < 0 else "HandR")
        k.add(ball(p, (s * 1.66, 0.1, 0), (0.34, 0.34, 0.32)) + 0.012 * np.sin(p[:, 1] * 60), straw, 0.05)
        for i in range(4):
            k.add(tube(p, [(s * 1.66, 0.22 - i * 0.075, -0.1), (s * (1.84 - 0.02 * i), 0.21 - i * 0.085, -0.13), (s * 1.8, 0.2 - i * 0.085, -0.3)], [0.055, 0.05, 0.03]), straw, 0.02)
    # 자루 머리
    k.on("Head")
    sack = ball(p, (0, 1.08, 0), (1.42, 1.22, 1.28)) + 0.02 * noise(p, 0.16)
    k.add(np.minimum(sack, lathe(p, [(0.18, 0.9), (0.3, 0.62), (0.42, 0.42)], 1, 9, 0.03, 0.8, 0.4)), k.mix(0xB98F5A, 0xE9CFA0, 0.3, 0.3), 0.04)
    weave = np.sin(p[:, 0] * 75) * np.sin(p[:, 1] * 75)
    k.paint(0.16 * smooth(0.2, 0.9, weave) * (sack < 0.03), 0x7E5A34)
    stitches(k, [(0.05 * math.sin(i * 2), 1.62 - i * 0.05, -0.36 - 0.27 * math.sin(i / 7 * 1.4)) for i in range(8)])
    # 꿰맨 입
    mouth = [(x, 0.76 + 0.45 * x * x, -0.585 + 0.35 * x * x) for x in np.linspace(-0.36, 0.36, 9)]
    k.add(tube(p, mouth, [0.02] * 9), 0x3A2A2E)
    for x, y, z in mouth[1:-1]:
        k.add(tube(p, [(x, y - 0.06, z), (x, y + 0.06, z - 0.01)], [0.016, 0.016]), 0x3A2A2E)
    for s in (-1, 1):
        k.paint(0.65 * smooth(0.18, 0.05, np.linalg.norm(p - v(s * 0.46, 0.9, -0.46), axis=1)), 0xD9695A)
        for i in range(6):
            z = -0.2 + i * 0.12
            k.add(tube(p, [(s * 0.55, 1.4, z), (s * 0.76, 1.12, z * 1.2), (s * (0.74 + 0.05 * math.sin(i * 4)), 0.82 - 0.06 * (i % 3), z * 1.3)], [0.07, 0.05, 0.012]), straw, 0.02)
    k.add(tube(p, [(0, 1.0, -0.55), (0.02, 0.99, -0.82), (0.05, 0.93, -1.05)], [0.13, 0.085, 0.025]) + 0.008 * np.sin(p[:, 2] * 60), 0xE07B2E)
    # 목도리
    k.on("Chest")
    k.add(tube(p, [(0.42 * math.cos(t), 0.47 + 0.04 * math.sin(t * 2), 0.36 * math.sin(t)) for t in np.linspace(0, math.tau, 16)], [0.15] * 16) + 0.02 * np.sin(np.arctan2(p[:, 2], p[:, 0]) * 14 + p[:, 1] * 12), k.mix(0x9E2B33, 0xDD4F45, 0.2))
    k.limb("Chest", "Scarf1", "Scarf2", soft=0.1)
    k.add(tube(p, [(-0.2, 0.42, -0.36), (-0.3, 0.1, -0.56), (-0.22, -0.25, -0.62)], [0.12, 0.11, 0.13]) + 0.02 * np.sin(p[:, 0] * 40), k.mix(0x9E2B33, 0xDD4F45, 0.2))
    # 처진 밀짚모자
    k.on("Hat")
    r, a = np.hypot(p[:, 0], p[:, 2]), np.arctan2(p[:, 2], p[:, 0])
    lift = 1.52 + 0.07 * np.sin(a * 3 + 0.6) - 0.10 * r * r + 0.03 * np.sin(a * 11)
    brim = np.maximum(np.abs(p[:, 1] - lift) - 0.05, r - 1.12 - 0.05 * np.sin(a * 9) - 0.03 * np.sin(a * 23)) * 0.75
    hat = k.mix(0xB9842F, 0xEDC566, 0.14)
    k.add(brim, hat)
    k.limb("Hat", "Hat2", "Hat3", soft=0.12)
    k.add(tube(p, [(0, 1.5, 0), (0.02, 1.95, 0.05), (0.12, 2.3, 0.22), (0.34, 2.42, 0.42)], [0.58, 0.36, 0.17, 0.05]) + 0.012 * np.sin(p[:, 1] * 55), hat, 0.08)
    woven = np.where(np.abs(p[:, 1] - lift) < 0.12, np.sin(r * 70), np.sin(p[:, 1] * 55))
    k.paint(0.35 * smooth(0.3, 0.95, woven) * (p[:, 1] > 1.38) * (r < 1.25), 0x8A5F22)
    k.on("Hat")
    k.add(ring(p, (0, 1.68, 0), (0, 1, 0), 0.53, 0.075, 1.5), 0xB23338)
    k.add(tube(p, [(0.5, 1.7, -0.2), (0.62, 1.95, -0.1), (0.6, 2.25, 0.05)], [0.02, 0.06, 0.01]), 0x3E8E6B)


out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("Palang", palang, (-2.2, -2.3, -1.5), (2.2, 2.9, 1.5), 0.026, 26000, BONES)
export(out)
if view:
    picture(view[0], {"Palang": (0, 0)}, (0.35, 1.6, 3.4))
