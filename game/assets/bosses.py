"""보스가 쓰는 물건과 일반 적, 모리, 톱니바퀴와 식물 같은 소품의 모형을 만든다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/bosses.py -- \
    game/assets/bosses.glb [미리보기.png]

빚는 방법과 좌표는 clay.py에 있다. 표정과 움직이는 곳은 게임이 따로 그린다.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *


# ---- 보스의 물건. 몸은 palang.py, toad.py, queen.py, thief.py, cloud.py가 만든다.

def pinwheel(k):
    """원점에서 도는 바람개비. 앞은 -z다."""
    p = k.p
    for i, (a, b) in enumerate(((0xB93A35, 0xF2836A), (0xC9942B, 0xF8DC74), (0x3C8A56, 0x8AD28E), (0xC9B38E, 0xFFF4DA))):
        t = math.tau * i / 4
        q = np.stack([p[:, 0] * math.cos(t) + p[:, 1] * math.sin(t), -p[:, 0] * math.sin(t) + p[:, 1] * math.cos(t), p[:, 2]], 1)
        flat = polygon(q[:, 0], q[:, 1], [(0.0, 0.05), (0.52, 0.30), (0.42, 0.92), (0.05, 1.02)])
        curl = -0.05 - 0.30 * smooth(0.1, 0.6, q[:, 0]) + 0.05 * np.sin(q[:, 1] * 5)
        k.add(np.maximum(flat - 0.03, np.abs(q[:, 2] - curl) - 0.035) * 0.75, k.mix(a, b, 0.3))
        k.paint(smooth(0.03, 0.0, np.abs(flat + 0.05)) * 0.8 * (np.abs(q[:, 2] - curl) < 0.08) * (flat < 0.05), 0xFFF4DA)
    k.add(ball(p, (0, 0, -0.08), (0.3, 0.3, 0.3)), 0xE8B23E)
    k.add(ball(p, (0, 0, -0.24), (0.12, 0.12, 0.08)), 0x8A5F22)


def wind_key(k):
    """나비 모양 태엽 손잡이. y축으로 돈다."""
    brass = k.mix(0x8A5A1E, 0xEDB548, 0.14)
    k.add(tube(k.p, [(0, -1.4, 0), (0, 0, 0)], [0.14, 0.14]), k.mix(0x4B4552, 0x8E8794, 0.12))
    for s in (-1, 1):
        q = k.p - v(s * 0.62, 0.08, 0)
        k.add(np.hypot(np.hypot(q[:, 0] / 1.1, q[:, 1]) - 0.42, q[:, 2] * 0.85) - 0.13, brass, 0.08)
    k.add(ball(k.p, (0, 0, 0), (0.5, 0.55, 0.42)), brass, 0.1)
    k.add(ball(k.p, (0, 0, -0.2), 0.16), 0xC2433B)


def petal(k):
    """길이 1인 꽃잎. 뿌리가 -0.5, 끝이 +0.5이고 가운데가 앞(-z)으로 오목하다."""
    p = k.p
    t = np.clip(p[:, 1] + 0.5, 0, 1)
    wide = 0.05 + 0.43 * np.clip(np.sin(t ** 1.25 * math.pi), 0, 1) ** 0.85 * (1 - 0.12 * t)
    curve = 0.32 * p[:, 0] ** 2 * 2 + 0.22 * (t - 0.4) ** 2 + 0.02 * np.sin(p[:, 0] * 22 + p[:, 1] * 7)
    d = np.maximum(np.maximum(np.abs(p[:, 0]) - wide, np.abs(p[:, 1]) - 0.5), np.abs(p[:, 2] + curve - 0.1) - 0.03) * 0.75
    shade = (0.50 + 0.62 * smooth(0, 1, t))[:, None] * np.ones(3, np.float32)
    k.add(d, shade.astype(np.float32))
    vein = np.exp(-(p[:, 0] / 0.016) ** 2) + 0.6 * np.exp(-(((np.abs(p[:, 0]) * 1.1 - p[:, 1]) % 0.16 - 0.08) / 0.012) ** 2)
    k.paint(0.4 * vein * (wide - np.abs(p[:, 0]) > 0.03), 0x9A8AA8)
    k.paint(0.6 * smooth(0.05, 0.0, wide - np.abs(p[:, 0])), 0xFFFFFF)


def crown(k):
    """원점은 왕관 테의 한가운데다."""
    p = k.p
    iron = k.mix(0x5E6880, 0xB7C2D8, 0.12)
    a = np.arctan2(p[:, 0], p[:, 2])
    r = np.hypot(p[:, 0], p[:, 2])
    tall = 0.02 + 0.36 * np.abs(np.cos(a * 3)) ** 3
    flare = 0.36 + 0.14 * np.clip(p[:, 1], -0.2, 0.5)
    k.add(np.maximum(np.maximum(np.abs(r - flare) - 0.045, p[:, 1] - tall), -0.13 - p[:, 1]) * 0.7, iron)
    k.add(ring(p, (0, -0.11, 0), (0, 1, 0), 0.36, 0.055), 0xD79B35)
    for i in range(6):
        t = math.tau * i / 6
        k.add(ball(p, (0.42 * math.sin(t), 0.40, 0.42 * math.cos(t)), 0.13), 0xF0508E)
        k.add(ball(p, (0.41 * math.sin(t), 0.04, 0.41 * math.cos(t)), (0.12, 0.15, 0.12)), 0x4FD8CC)


def hand_mirror(k):
    """원점은 손. 거울 유리의 한가운데는 높이 0.65다."""
    gold = k.mix(0x9A6A1E, 0xF3C65B, 0.1)
    k.add(tube(k.p, [(0, -0.16, 0), (0, 0.05, 0), (0, 0.3, 0)], [0.065, 0.045, 0.06]), gold)
    k.add(ring(k.p, (0, 0.65, 0), (0, 0, 1), 0.29, 0.065), gold, 0.05)
    k.add(np.maximum(np.linalg.norm(k.p[:, :2] - v(0, 0.65), axis=1) - 0.29, np.abs(k.p[:, 2]) - 0.035), gold)
    for i in range(7):
        t = math.tau * i / 7
        k.add(ball(k.p, (0.35 * math.sin(t), 0.65 + 0.35 * math.cos(t), 0), 0.13), (0xF0508E, gold)[i % 2])


def thief_wheel(k):
    """등 뒤의 톱니바퀴. z축으로 돈다."""
    p = k.p
    brass = k.mix(0x7E4F1A, 0xD9983A, 0.2)
    r, a = np.hypot(p[:, 0], p[:, 1]), np.arctan2(p[:, 1], p[:, 0])
    rim = 1.55 + 0.17 * np.clip(np.cos(a * 11) * 3, -1, 1)
    k.add(np.maximum(np.maximum(r - rim, 1.16 - r), np.abs(p[:, 2]) - 0.13) * 0.8, brass)
    for i in range(5):
        t = math.tau * i / 5
        k.add(tube(p, [(0, 0, 0), (1.25 * math.cos(t), 1.25 * math.sin(t), 0)], [0.13, 0.1]), brass, 0.12)
        k.add(ball(p, (1.36 * math.cos(t), 1.36 * math.sin(t), -0.14), 0.15), 0xF7D27A)
    k.add(ball(p, (0, 0, 0), (0.6, 0.6, 0.42)), 0x5E5866, 0.05)


# ---- 일반 적

def mushroom(k):
    """원점은 바닥이고 얼굴은 +z를 본다."""
    p = k.p
    k.add(tube(p, [(0, 0.12, 0), (0, 0.35, 0), (0, 0.75, 0)], [0.33, 0.35, 0.3]), k.mix(0xC9A878, 0xF6E6C6, 0.2, 0.3))
    for s in (-1, 1):
        k.add(ball(p, (s * 0.2, 0.06, 0.08), (0.28, 0.2, 0.38)), k.mix(0x7E5A34, 0xB98A58, 0.15), 0.04)
        k.paint(0.6 * smooth(0.1, 0.03, np.linalg.norm(p - v(s * 0.24, 0.33, 0.26), axis=1)), 0xE8806A)
    r = np.hypot(p[:, 0], p[:, 2])
    cap = np.maximum(ball(p, (0, 0.72, 0), (1.62, 1.15, 1.62)), 0.66 - p[:, 1] - 0.05 * np.sin(np.arctan2(p[:, 2], p[:, 0]) * 5) - 0.1 * r)
    k.add(cap, k.mix(0x5E2F86, 0xA562CC, 0.25), 0.05)
    k.paint(smooth(0.02, -0.02, p[:, 1] - 0.66) * (r > 0.33) * (0.6 + 0.4 * np.sin(np.arctan2(p[:, 2], p[:, 0]) * 36)), 0xE2C49A)
    for x, z, size in ((0.45, 0.3, 0.32), (-0.4, 0.38, 0.28), (0.02, -0.5, 0.34), (0.05, 0.05, 0.3), (-0.55, -0.2, 0.22), (0.55, -0.25, 0.2), (0.05, 0.6, 0.2)):
        y = 0.72 + 0.575 * math.sqrt(max(0, 1 - (x * x + z * z) / 0.656))
        k.add(ball(p, (x, y - 0.02, z), (size, size * 0.6, size)), k.mix(0xD9C6A8, 0xFFF6E2, 0.1), 0.02)


def urchin(k):
    p = k.p
    k.add(ball(p, (0, 0, 0), 0.86) + 0.012 * noise(p, 0.06), k.mix(0x2A2140, 0x5C4A7E, 0.15))
    for i in range(22):
        y = 1 - (i + 0.5) / 11
        a, flat = i * 2.399963, math.sqrt(1 - y * y)
        way = v(math.cos(a) * flat, y, math.sin(a) * flat)
        far = p @ way
        k.add(tube(p, [way * 0.32, way * 0.8], [0.13, 0.012]), rgb(0x54203A) + (rgb(0xF0604A) - rgb(0x54203A)) * smooth(0.42, 0.74, far)[:, None], 0.05)


# ---- 소품. 회색인 것은 게임에서 색을 입힌다.

def gear(k):
    """이가 열둘인 회색 톱니바퀴. 이를 뺀 반지름은 1이고 z축으로 돈다."""
    p = k.p
    metal = k.mix(0xE6E2DC, 0xFFFFFF, 0.3)
    r, a = np.hypot(p[:, 0], p[:, 1]), np.arctan2(p[:, 1], p[:, 0])
    rim = 1.06 + 0.13 * np.clip(np.cos(a * 12) * 2.5, -1, 1)
    k.add(np.maximum(np.maximum(r - rim, 0.70 - r), np.abs(p[:, 2]) - 0.15 + 0.045 * smooth(0.05, 0.03, np.abs(r - 0.82))) * 0.8, metal)
    k.paint(0.55 * smooth(0.06, 0.03, np.abs(r - 0.82)), 0x6E665E)
    for i in range(5):
        t = math.tau * i / 5
        c, s = math.cos(t), math.sin(t)
        k.add(tube(p, [(0.1 * c, 0.1 * s, 0), (0.76 * c, 0.76 * s, 0)], [0.13, 0.085]), k.mix(0xD0CAC2, 0xFFFAF4, 0.25), 0.08)
    k.add(np.maximum(r - 0.27, np.abs(p[:, 2]) - 0.21) * 0.9, 0xB8B0A8, 0.05)
    k.add(ball(p, (0, 0, 0), (0.24, 0.24, 0.54)), 0xF4EFE8)


def saw(k):
    """움직이는 톱니. 이의 끝이 반지름 1.06이고 z축으로 돈다. 이는 도는 쪽으로 휜다."""
    p = k.p
    r = np.hypot(p[:, 0], p[:, 1])
    teeth = [(far * math.cos(t), far * math.sin(t)) for i in range(10) for far, t in ((0.76, math.tau * i / 10), (0.93, math.tau * (i + 0.55) / 10), (1.062, math.tau * (i + 1.06) / 10))]
    k.add(np.maximum(polygon(p[:, 0], p[:, 1], teeth), np.abs(p[:, 2]) - 0.15 + 0.10 * smooth(0.66, 1.0, r)) * 0.85, k.mix(0x6F7A8A, 0xB4BFCC, 0.2))
    k.paint(smooth(0.76, 0.84, r), 0xF6FAFF)
    k.paint(0.8 * smooth(0.04, 0.02, np.abs(r - 0.70)), 0x3A4150)
    for i in range(5):
        t = math.tau * i / 5
        k.cut(tube(p * v(1, 1, 0), [(0.44 * math.cos(t), 0.44 * math.sin(t), 0), (0.58 * math.cos(t + 0.35), 0.58 * math.sin(t + 0.35), 0)], [0.055, 0.04]), 0x2A2E3A)
    k.add(np.maximum(r - 0.30, np.abs(p[:, 2]) - 0.22) * 0.9, k.mix(0xC4262E, 0xF2473F, 0.2), 0.04)
    k.add(ball(p, (0, 0, 0), (0.22, 0.22, 0.56)), 0xE8EDF3)


def bush(k):
    """지름이 1쯤인 회색 잎 뭉치."""
    p = k.p
    k.add(ball(p, (0, 0, 0), 0.66), 0x787878)
    for i in range(15):
        y = 1 - (i + 0.5) / 7.5
        a, flat = i * 2.399963, math.sqrt(1 - y * y)
        way = v(math.cos(a) * flat, y, math.sin(a) * flat)
        side = np.cross(way, v(math.sin(i * 5), math.cos(i * 3), math.sin(i * 2 + 1)))
        side /= np.linalg.norm(side)
        # 잎끝이 들려야 뭉치의 윤곽이 삐죽해진다.
        along = np.cross(side, way) * 0.8 + way * 0.6
        q = p - way * 0.31
        u, w, n = q @ along, q @ side, q @ np.cross(side, along)
        t = np.clip((u + 0.2) / 0.42, 0, 1)
        leaf = np.maximum(np.maximum(np.abs(w) - 0.30 * t ** 0.6 * (1 - t) ** 0.7 * 1.3, np.abs(u - 0.01) - 0.21), np.abs(n + 0.5 * w * w) - 0.035) * 0.7
        k.add(leaf, (0.45 + 0.75 * smooth(0.1, 0.8, t))[:, None] * np.ones(3, np.float32), 0.01)


def flower(k):
    """지름 1인 작은 꽃. +z를 본다. 꽃잎은 흰색이다."""
    p = k.p
    r, a = np.hypot(p[:, 0], p[:, 1]), np.arctan2(p[:, 1], p[:, 0])
    lobe = np.abs(np.cos(a * 2.5))
    k.add(np.maximum(r - 0.27 - 0.23 * lobe ** 0.6, np.abs(p[:, 2] - 0.7 * r * r + 0.05 * lobe) - 0.05) * 0.65, (0.65 + 0.35 * smooth(0.1, 0.35, r) * smooth(0.0, 0.4, lobe))[:, None] * np.ones(3, np.float32))
    k.add(ball(p, (0, 0, 0.05), (0.30, 0.30, 0.22)), 0xFFC02E)


def strawberry(k):
    p = k.p
    r = np.hypot(p[:, 0], p[:, 2])
    k.add(ball(p, (0, 0.09, 0), (0.60, 0.46, 0.60)), k.mix(0xE8283F, 0xFF6A66, 0.2))
    wide = lambda y: 0.30 * (1 - np.clip((0.09 - y) / 0.44, 0, 1) ** 1.7) ** 0.75
    k.add(np.maximum(r - wide(p[:, 1]), p[:, 1] - 0.09) * 0.7, k.mix(0xE0243F, 0xFF5A60, 0.2), 0.03)
    for i in range(22):
        y, a = 0.12 - 0.38 * (i + 0.5) / 22, i * 2.399963
        far = wide(y) - 0.005
        k.add(ball(p, (far * math.cos(a), y, far * math.sin(a)), (0.045, 0.065, 0.045)), 0xFFE08A, 0.01)
    green = k.mix(0x2F8A3A, 0x7CCB52, 0.12)
    for i in range(6):
        c, s = math.cos(math.tau * i / 6), math.sin(math.tau * i / 6)
        k.add(tube(p, [(0.03 * c, 0.33, 0.03 * s), (0.19 * c, 0.32, 0.19 * s), (0.31 * c, 0.21, 0.31 * s)], [0.05, 0.055, 0.012]), green, 0.02)
    k.add(tube(p, [(0, 0.32, 0), (0.03, 0.43, 0.01)], [0.035, 0.028]), green, 0.03)


def watermelon(k):
    p = k.p
    a = np.arctan2(p[:, 2], p[:, 0])
    k.add(ball(p, (0, 0, 0), (1.15, 1.0, 1.15)) - 0.008 * np.cos(a * 9), k.mix(0x3FA548, 0x86D45C, 0.2))
    k.paint(smooth(-0.1, 0.25, np.cos(a * 9 + 0.9 * np.sin(p[:, 1] * 15) + 0.4 * np.sin(p[:, 1] * 37))), 0x145A30)
    k.add(ball(p, (0, 0.49, 0), (0.22, 0.08, 0.22)), 0x9AA84A, 0.04)
    k.add(tube(p, [(0, 0.47, 0), (0.02, 0.57, 0), (0.10, 0.63, 0.02), (0.17, 0.60, 0.05)], [0.045, 0.035, 0.03, 0.022]), 0x8A6A34, 0.03)


def bloom(k):
    """커다란 회색 꽃. 반지름이 1쯤이고 +z를 본다. 빛나는 가운데는 게임이 그린다."""
    for sides, long, lean, back, tone in ((7, 0.98, 0.18, 0.0, 1.3), (6, 0.66, 0.55, 0.05, 1.7)):
        for i in range(sides):
            t = math.tau * (i + 0.5 * (sides == 6)) / sides
            along, out = v(math.sin(t) * math.cos(lean), math.cos(t) * math.cos(lean), math.sin(lean)), v(-math.sin(t) * math.sin(lean), -math.cos(t) * math.sin(lean), math.cos(lean))
            q = k.p - along * 0.52 * long - v(0, 0, back)
            leaf = Clay(np.stack([q @ np.cross(along, out) * 1.25, q @ along, -(q @ out)], 1) / long)
            petal(leaf)
            k.paint(0.5 * smooth(0.06, 0.0, leaf.d * long), 0x5A5058)
            k.add(leaf.d * long * 0.8, np.minimum(leaf.c * tone, 1), 0.005)
    k.add(ball(k.p, (0, 0, 0), (0.42, 0.42, 0.26)), 0x8A8A8A, 0.05)


def mole(k):
    """상점 주인 모리. 바닥은 -1.22다."""
    p = k.p
    fur = k.mix(0x6E4428, 0xAD7643, 0.16)
    k.add(ball(p, (0, -0.62, 0), (1.3, 1.2, 1.05)), fur)
    k.add(ball(p, (0, 0.24, 0), (1.0, 0.92, 0.88)), fur, 0.1)
    for s in (-1, 1):
        k.add(ball(p, (s * 0.5, 0.33, -0.04), (0.2, 0.22, 0.12)), fur, 0.04)
        k.add(ball(p, (s * 0.17, 0.09, -0.32), (0.44, 0.38, 0.4)), fur, 0.08)
    k.add(ball(p, (0, 0.12, -0.46), (0.42, 0.32, 0.36)), fur, 0.08)
    k.d += 0.008 * noise(p, 0.05)
    cream = k.mix(0xEFC48A, 0xFFE4B4, 0.2)
    k.paint(smooth(0.03, -0.03, ball(p, (0, 0.06, -0.55), (0.80, 0.42, 0.7))), cream)
    k.paint(smooth(0.03, -0.03, ball(p, (0, -0.68, -0.5), (0.86, 0.95, 0.6))), cream)
    # 팔은 배 위에 모으고, 발은 앞으로 내민다.
    for s in (-1, 1):
        k.add(tube(p, [(s * 0.52, -0.42, -0.08), (s * 0.64, -0.68, -0.26), (s * 0.40, -0.76, -0.52)], [0.15, 0.15, 0.12]), fur, 0.04)
        k.add(ball(p, (s * 0.34, -0.76, -0.56), (0.27, 0.24, 0.2)), k.mix(0xD98C80, 0xF7B8A8, 0.1), 0.03)
        k.add(ball(p, (s * 0.33, -1.12, -0.36), (0.42, 0.20, 0.58)), k.mix(0xD98C80, 0xF7B8A8, 0.1), 0.03)
        for i in (-1, 0, 1):
            k.add(tube(p, [(s * 0.32 + i * 0.075, -0.80, -0.62), (s * 0.30 + i * 0.08, -0.90, -0.67)], [0.035, 0.012]), 0xFFF3DC, 0.01)
            k.add(ball(p, (s * 0.33 + i * 0.12, -1.14, -0.62), (0.12, 0.12, 0.16)), 0xFFF3DC, 0.01)
    # 코, 볼, 입, 안경 속의 눈
    k.add(ball(p, (0, 0.2, -0.66), (0.22, 0.17, 0.17)), 0xF0707E)
    for s in (-1, 1):
        k.paint(smooth(0.13, 0.07, np.linalg.norm(p - v(s * 0.36, 0.09, -0.44), axis=1)), 0xF08A84)
        k.paint(smooth(0.16, 0.14, np.linalg.norm(p[:, :2] - v(s * 0.2, 0.335), axis=1)) * (p[:, 2] < -0.2), 0xFFECC4)
        k.add(ball(p, (s * 0.2, 0.335, -0.42), (0.135, 0.17, 0.11)), 0x1E1214)
        k.add(ball(p, (s * 0.2 + 0.024, 0.375, -0.468), (0.05, 0.05, 0.03)), 0xFFFFFF, 0.001)
        k.add(ring(p, (s * 0.2, 0.335, -0.49), (0, 0, 1), 0.158, 0.024), 0xE8AE3A)
        k.add(tube(p, [(s * 0.355, 0.35, -0.48), (s * 0.49, 0.36, -0.08)], [0.018, 0.018]), 0xE8AE3A)
    k.add(tube(p, [(-0.05, 0.36, -0.5), (0.05, 0.36, -0.5)], [0.02, 0.02]), 0xE8AE3A)
    k.add(tube(p, [(x, 0.0 + 3.2 * x * x, -0.632 + 1.4 * x * x) for x in np.linspace(-0.13, 0.13, 7)], [0.016] * 7), 0x5A2A28)
    # 챙이 눈을 가리지 않게 뒤로 젖힌 밀짚모자
    lean = math.radians(14)
    q = p - v(0, 0.62, 0.08)
    y, z = q[:, 1] * math.cos(lean) + q[:, 2] * math.sin(lean), q[:, 2] * math.cos(lean) - q[:, 1] * math.sin(lean)
    r, a = np.hypot(q[:, 0], z), np.arctan2(z, q[:, 0])
    straw = k.mix(0xC08A34, 0xF6D473, 0.12)
    brim = np.maximum(np.abs(y + 0.09 * r * r - 0.02 * np.sin(a * 3)) - 0.035, r - 0.72 - 0.015 * np.sin(a * 17)) * 0.85
    crown = np.maximum(ball(np.stack([q[:, 0], y, z], 1), (0, 0.06, 0), (0.82, 0.68, 0.78)), -0.02 - y)
    k.add(brim, straw)
    k.add(crown, straw, 0.05)
    k.paint(0.4 * smooth(0.2, 0.9, np.where(y < 0.05, np.sin(r * 75), np.sin(y * 75))) * (np.minimum(brim, crown) < 0.02), 0x8A5F22)
    k.add(np.maximum(crown - 0.03, np.abs(y - 0.085) - 0.045), 0xC8413A)
    # 두 번 감고 한쪽 끝을 늘어뜨린 목도리
    knit = k.mix(0x2A7A3E, 0x5CC46E, 0.16)
    for h, wide, slant in ((-0.27, 0.47, 0.05), (-0.15, 0.42, -0.05)):
        k.add(tube(p, [(wide * math.cos(t), h + slant * math.cos(t), wide * math.sin(t) - 0.03) for t in np.linspace(0, math.tau, 18)], [0.1] * 18) + 0.012 * np.sin(np.arctan2(p[:, 2], p[:, 0]) * 18 + p[:, 1] * 14), knit)
    k.add(ball(p, (0.2, -0.24, -0.5), (0.24, 0.22, 0.2)), knit)
    k.add(np.maximum(tube(p * v(1, 1, 1.7), [(0.2, -0.26, -0.92), (0.24, -0.48, -1.0), (0.29, -0.72, -1.05)], [0.1, 0.11, 0.13]) * 0.6, -0.72 - p[:, 1] - 0.02 * np.sin(p[:, 0] * 70)), knit, 0.02)


PARTS = [
    ("Pinwheel", pinwheel, (-1.4, -1.4, -0.75), (1.4, 1.4, 0.5), 0.018, 5000),
    ("WindKey", wind_key, (-1.55, -1.9, -0.7), (1.55, 1.0, 0.7), 0.02, 4000),
    ("Petal", petal, (-0.9, -0.9, -0.8), (0.9, 0.9, 0.6), 0.014, 1500),
    ("Crown", crown, (-0.9, -0.55, -0.9), (0.9, 0.85, 0.9), 0.013, 5000),
    ("HandMirror", hand_mirror, (-0.8, -0.6, -0.5), (0.8, 1.4, 0.5), 0.013, 3000),
    ("ThiefWheel", thief_wheel, (-2.15, -2.15, -0.6), (2.15, 2.15, 0.6), 0.024, 6000),
    ("Mushroom", mushroom, (-1.2, -0.4, -1.2), (1.2, 1.7, 1.2), 0.02, 4500),
    ("Urchin", urchin, (-1.2, -1.2, -1.2), (1.2, 1.2, 1.2), 0.018, 5000),
    ("Gear", gear, (-1.3, -1.3, -0.4), (1.3, 1.3, 0.4), 0.018, 4000),
    ("Saw", saw, (-1.2, -1.2, -0.4), (1.2, 1.2, 0.4), 0.014, 4000),
    ("Bush", bush, (-0.75, -0.75, -0.75), (0.75, 0.75, 0.75), 0.018, 360),
    ("Flower", flower, (-0.65, -0.65, -0.3), (0.65, 0.65, 0.45), 0.014, 360),
    ("Strawberry", strawberry, (-0.45, -0.5, -0.45), (0.45, 0.6, 0.45), 0.01, 2000),
    ("Watermelon", watermelon, (-0.75, -0.65, -0.75), (0.75, 0.8, 0.75), 0.015, 3000),
    ("Bloom", bloom, (-1.3, -1.3, -0.4), (1.3, 1.3, 0.9), 0.018, 6000),
    ("Mole", mole, (-0.95, -1.4, -1.0), (0.95, 1.2, 1.0), 0.013, 16000),
]


out, *view = sys.argv[sys.argv.index("--") + 1:]
for name, shape, *box in PARTS:
    sculpt(name, shape, *box, fluffy=shape is bush)
export(out)
if view:
    picture(view[0], {o.name: ((i % 7 - 3) * 3.2, 5 - i // 7 * 3.4) for i, o in enumerate(made)})
