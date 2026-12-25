"""보스가 쓰는 물건과 모리, 톱니바퀴와 식물 같은 소품의 모형을 만든다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/bosses.py -- \
    game/assets/bosses.glb [미리보기.png]

빚는 방법과 좌표는 clay.py에 있다. 표정과 움직이는 곳은 게임이 따로 그린다.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *


# ---- 보스의 물건. 몸은 palang.py, jekkak.py, golem.py, thief.py, cloud.py가 만든다.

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
    k.add(ball(p, (0, 0.09, 0), (0.60, 0.46, 0.60)), k.mix(0xA31A2A, 0xDE4A44, 0.2))
    wide = lambda y: 0.30 * (1 - np.clip((0.09 - y) / 0.44, 0, 1) ** 1.7) ** 0.75
    k.add(np.maximum(r - wide(p[:, 1]), p[:, 1] - 0.09) * 0.7, k.mix(0x9A1828, 0xD8423F, 0.2), 0.03)
    k.d += 0.006 * noise(p, 0.06) * smooth(-0.34, -0.2, p[:, 1])
    for i in range(22):
        y, a = 0.12 - 0.38 * (i + 0.5) / 22, i * 2.399963
        far = wide(y) - 0.005
        k.add(ball(p, (far * math.cos(a), y, far * math.sin(a)), (0.045, 0.065, 0.045)), 0xDDB45C, 0.01)
    green = k.mix(0x35602C, 0x7E9A48, 0.12)
    for i in range(6):
        c, s = math.cos(math.tau * i / 6), math.sin(math.tau * i / 6)
        k.add(tube(p, [(0.03 * c, 0.33, 0.03 * s), (0.19 * c, 0.32, 0.19 * s), (0.31 * c, 0.21, 0.31 * s)], [0.05, 0.055, 0.012]), green, 0.02)
    k.add(tube(p, [(0, 0.32, 0), (0.03, 0.43, 0.01)], [0.035, 0.028]), 0x7A6238, 0.03)


def watermelon(k):
    p = k.p
    a = np.arctan2(p[:, 2], p[:, 0])
    k.add(ball(p, (0, 0, 0), (1.15, 1.0, 1.15)) - 0.008 * np.cos(a * 9), k.mix(0x3F7A3C, 0x86A854, 0.2))
    k.paint(smooth(-0.1, 0.25, np.cos(a * 9 + 0.9 * np.sin(p[:, 1] * 15) + 0.4 * np.sin(p[:, 1] * 37))), 0x173F28)
    k.d += 0.010 * noise(p, 0.09)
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


def mole(k, kin=None):
    """상점 주인 모리. 굽은 등에 해진 망토를 두르고 등불 지팡이를 짚은 늙은 두더지다. 바닥은 -1.22다.

    kin을 주면 몸만 같은 다른 형제다. 모리의 안경, 수염, 모자, 등불을 빼고 kin(k, 몸)이 제 것을 입힌다. 모습은 peddlers.py에 있다."""
    p = k.p
    x, y, z = p.T
    a = np.arctan2(z, x)
    coat, wool = k.mix(0x141714, 0x31352A, 0.22), k.mix(0x100E10, 0x2C262A, 0.16)
    pelt, grey = k.mix(0x120D0B, 0x3E3028, 0.09), k.mix(0x57504A, 0xA79C8C, 0.05)
    if kin:
        coat, pelt, grey = (k.mix(*tones) for tones in kin.tones)
    bone, iron = k.mix(0x6E5E44, 0xC9B78E, 0.12), k.mix(0x15161A, 0x43444A, 0.08)
    weave = 0.003 * np.sin(x * 210) * np.sin(y * 210) + 0.006 * noise(p, 0.045)
    # 결을 따라 아래로 길게 늘인 잔털
    hair = 0.006 * noise(p * v(1, 0.28, 0.6), 0.022) + 0.005 * noise(p, 0.05)

    def torn(edge, deep, seed):
        """아랫단이 edge 근처에서 들쭉날쭉 찢긴 천."""
        return edge + deep * (0.5 * np.sin(a * 7 + seed) + 0.6 * np.abs(np.sin(a * 11.5 + seed * 2)) + 0.4 * np.sin(a * 29 + seed)) - y

    # 바닥에 끌리는 외투와 그 앞을 덮은 가죽 앞치마
    robe = lathe(p - v(0, 0, 0.08), [(0.10, 0.52), (0.44, 0.34), (0.58, 0.0), (0.62, -0.5), (0.74, -0.95), (0.86, -1.21), (0.1, -1.21)], 0.92, 8, 0.05, 0.2, -1.2)
    k.add(np.maximum(robe, torn(-1.17, 0.05, 1.0)) + weave, coat)
    k.paint(0.7 * smooth(-0.75, -1.2, y + 0.12 * noise(p, 0.12)), 0x211A12)
    apron = np.maximum(np.maximum(np.abs(robe + 0.0) - 0.035, np.abs(x) - 0.33 - 0.10 * (0.1 - y)), np.maximum(z + 0.1, np.maximum(y - 0.15, -0.98 - y + 0.03 * np.sin(x * 23))))
    k.add(apron + 0.004 * noise(p, 0.03), k.mix(0x1E120B, 0x4A2E1C, 0.12), 0.01)
    # 허리띠와 열쇠 꾸러미
    k.add(np.maximum(np.abs(robe) - 0.05, np.abs(y + 0.30 + 0.03 * np.sin(a)) - 0.045), 0x24160E, 0.01)
    k.add(np.maximum(ring(p, (0.0, -0.30, -0.56), (0, 0, 1), 0.065, 0.017), -9 * np.ones(len(p))), 0x8A6A32, 0.005)
    k.add(ring(p, (-0.30, -0.44, -0.555), (0.3, 0, 1), 0.085, 0.012), iron, 0.004)
    for i, (dx, long) in enumerate(((-0.055, 0.20), (0.0, 0.26), (0.05, 0.17))):
        top = v(-0.30 + dx, -0.52, -0.58 - 0.012 * i)
        k.add(tube(p, [top, top - v(-dx * 0.4, long, 0)], [0.013, 0.012]), [iron, 0x7A5C2C, iron][i], 0.004)
        k.add(ball(p, top - v(-dx * 0.4 - 0.022, long - 0.015, 0), (0.055, 0.04, 0.018)), [iron, 0x7A5C2C, iron][i], 0.004)

    # 등이 굽은 어깨에 겹쳐 두른 망토
    hump = np.minimum(ball(p, (0, 0.16, 0.18), (1.30, 1.02, 1.08)), ball(p, (0, 0.42, 0.26), (0.92, 0.7, 0.8)))
    folds = 0.022 * np.sin(a * 13 + 2 * np.sin(y * 4)) * smooth(0.4, -0.2, y)
    k.add(np.maximum(hump - 0.02 + folds, torn(-0.20, 0.11, 0.3)) + weave, wool, 0.02)
    k.add(np.maximum(hump - 0.055 + folds * 0.7, torn(0.10, 0.09, 2.1)) + weave, coat, 0.015)
    # 어깨에 앉은 이끼와 버섯
    if not kin:
        moss = smooth(0.0, 0.35, noise(p, 0.16) + 0.5 * noise(p, 0.05)) * smooth(0.12, 0.45, y) * smooth(-0.15, 0.1, z)
        k.d -= 0.014 * moss * (hump < 0.12)
        k.paint(0.8 * moss * (hump < 0.12), k.mix(0x1C2814, 0x485430, 0.05))
        for mx, mz, tall in ((0.40, 0.28, 0.13), (0.49, 0.20, 0.09), (0.31, 0.38, 0.08)):
            base = 0.62 - 0.55 * (mx - 0.2)
            k.add(tube(p, [(mx, base - 0.12, mz), (mx * 1.04, base + tall, mz)], [0.022, 0.014]), 0x9A9078, 0.02)
            k.add(np.maximum(ball(p, (mx * 1.04, base + tall, mz), (tall, tall * 0.8, tall)), base + tall - 0.01 - y), k.mix(0x4A3A44, 0x8A7480, 0.04), 0.006)

    # 앞으로 내민 머리. 주둥이가 길고 끝이 처진다.
    skull = ball(p, (0, 0.50, -0.30), (0.74, 0.64, 0.74))
    k.add(skull + hair, pelt, 0.06)
    k.add(tube(p, [(0, 0.44, -0.42), (0, 0.36, -0.72), (0, 0.27, -0.98)], [0.27, 0.165, 0.085]) + hair * 0.8, pelt, 0.10)
    for s in (-1, 1):
        k.add(ball(p, (s * 0.13, 0.29, -0.72), (0.24, 0.20, 0.36)) + hair, grey, 0.07)
        k.add(ball(p, (s * 0.22, 0.44, -0.52), (0.24, 0.17, 0.24)) + hair, pelt, 0.06)
    k.paint(0.75 * smooth(-0.62, -0.95, z) * (y > 0.1), grey)
    # 콧등의 주름과 헐벗은 코
    k.d += 0.007 * np.sin(z * 95) * smooth(0.14, 0.02, np.abs(x)) * smooth(-0.55, -0.7, z) * smooth(-0.98, -0.9, z) * (y > 0.3)
    k.add(ball(p, (0, 0.285, -1.03), (0.155, 0.13, 0.13)), k.mix(0x120A0B, 0x38242A, 0.03), 0.03)
    for s in (-1, 1):
        k.cut(ball(p, (s * 0.038, 0.275, -1.092), (0.04, 0.032, 0.05)), 0x080405)
    # 다문 입
    k.add(ball(p, (0, 0.19, -0.74), (0.24, 0.15, 0.40)) + hair, grey, 0.02)
    # 움푹한 눈구멍 속에서 타는 작은 눈, 그을린 안경
    for s in (-1, 1):
        k.cut(ball(p, (s * 0.165, 0.555, -0.665), (0.20, 0.17, 0.16)), 0x080506)
        k.add(ball(p, (s * 0.165, 0.553, -0.60), (0.082, 0.082, 0.07)), kin.eyes if kin else 0xFF9A2A, 0.004)
        if not kin:
            k.add(ring(p, (s * 0.168, 0.55, -0.705), (s * 0.22, 0, 1), 0.112, 0.014), k.mix(0x3A2A14, 0x9A7434, 0.04), 0.004)
            k.add(tube(p, [(s * 0.28, 0.56, -0.68), (s * 0.375, 0.575, -0.36)], [0.012, 0.012]), 0x5A4320, 0.004)
            # 눈을 덮는 센 눈썹
            for i in range(5):
                bx = s * (0.07 + 0.05 * i)
                k.add(tube(p, [(bx, 0.655 - 0.006 * i * i, -0.60 + 0.012 * i), (bx + s * 0.05, 0.665 - 0.012 * i * i, -0.70 + 0.02 * i), (bx + s * 0.09, 0.60 - 0.016 * i * i, -0.73 + 0.03 * i)], [0.035, 0.026, 0.005]), grey, 0.015)
        # 볼에서 늘어진 구레나룻
        for i in range(5):
            r = 0.31 - 0.035 * i
            k.add(tube(p, [(s * r, 0.36, -0.40 - 0.07 * i), (s * (r + 0.03), 0.16, -0.46 - 0.075 * i), (s * (r - 0.03), -0.04 - 0.03 * i, -0.50 - 0.05 * i)], [0.075, 0.05, 0.006]) + hair * 0.7, grey if i > 1 else pelt, 0.03)
    if not kin:
        k.add(tube(p, [(-0.05, 0.565, -0.71), (0, 0.585, -0.725), (0.05, 0.565, -0.71)], [0.012] * 3), 0x5A4320, 0.004)
        # 가슴까지 내려온 수염
        for i in range(9):
            t = (i - 4) / 4
            k.add(tube(p, [(t * 0.12, 0.20, -0.66 - 0.10 * (1 - t * t)), (t * 0.19 + 0.02 * math.sin(i * 2.1), -0.04, -0.68 - 0.06 * (1 - t * t)), (t * 0.13 + 0.03 * math.sin(i * 1.7), -0.32 + 0.12 * abs(t) - 0.03 * (i % 2), -0.62)], [0.07, 0.055, 0.006]) + hair * 0.8, grey, 0.025)

    # 지팡이와 등불. 불빛은 게임이 `MORI_LAMP`에 그린다.
    wood = k.mix(0x1A110B, 0x4C3726, 0.05)
    twist = 0.012 * np.sin(y * 26 + a * 2)
    k.add(tube(p, [(0.80, -1.21, -0.56), (0.76, -0.60, -0.60), (0.79, 0.0, -0.58), (0.74, 0.60, -0.56), (0.80, 1.02, -0.54), (0.93, 1.16, -0.54), (1.06, 1.08, -0.54), (1.07, 0.96, -0.54)], [0.045, 0.04, 0.046, 0.042, 0.05, 0.045, 0.032, 0.016]) + twist, wood)
    k.add(tube(p, [(0.77, 0.80, -0.55), (0.66, 0.98, -0.52), (0.68, 1.10, -0.50)], [0.034, 0.024, 0.006]) + twist * 0.5, wood, 0.04)
    if not kin:
        k.add(ring(p, (1.07, 0.90, -0.54), (1, 0, 0), 0.045, 0.010), iron, 0.004)
        lamp = p - v(1.07, 0.60, -0.54)
        r = np.hypot(lamp[:, 0], lamp[:, 2])
        k.add(np.maximum(r - 0.145 + 0.9 * np.maximum(lamp[:, 1] - 0.16, 0), np.maximum(0.15 - lamp[:, 1], lamp[:, 1] - 0.27)) * 0.7, iron, 0.006)
        k.add(np.maximum(r - 0.135, np.abs(lamp[:, 1] + 0.17) - 0.03), iron, 0.006)
        for i in range(6):
            t = math.tau * i / 6
            k.add(tube(lamp, [(0.12 * math.cos(t), -0.16, 0.12 * math.sin(t)), (0.135 * math.cos(t), 0, 0.135 * math.sin(t)), (0.12 * math.cos(t), 0.17, 0.12 * math.sin(t))], [0.011] * 3), iron, 0.004)

    # 소매와 흙을 파던 손. 한 손은 지팡이를 쥐고 한 손은 허리띠를 짚는다.
    for path, palm, out, down in (
        ([(0.46, 0.16, -0.10), (0.68, -0.12, -0.28), (0.74, -0.10, -0.50)], (0.77, -0.06, -0.60), v(-0.25, 0.02, -1), v(-0.55, -0.12, 0.1)),
        ([(-0.46, 0.16, -0.10), (-0.66, -0.20, -0.30), (-0.40, -0.26, -0.60)], (-0.22, -0.27, -0.70), v(0.35, -0.15, -1), v(0.75, -0.65, 0.15)),
    ):
        k.add(tube(p, path, [0.17, 0.19, 0.15]) + 0.014 * np.sin((x + y - z) * 30) + weave, coat, 0.03)
        k.add(ball(p, palm, (0.25, 0.23, 0.22)) + hair * 0.8, k.mix(0x20140F, 0x553C32, 0.05), 0.03)
        out, down = out / np.linalg.norm(out), down / np.linalg.norm(down)
        side = np.cross(out, down)
        for i in range(5):
            t = (i - 2) / 2
            root = v(*palm) + side * t * 0.095 + out * 0.07 * (1 - 0.3 * t * t)
            tip = root + down * (0.27 - 0.06 * t * t) + side * t * 0.05
            k.add(tube(p, [root, (root + tip) / 2 + out * 0.055, tip], [0.036, 0.026, 0.004]), bone, 0.012)
    for s in (-1, 1):
        k.add(ball(p, (s * 0.26, -1.13, -0.68), (0.34, 0.17, 0.40)) + hair, pelt, 0.03)
        for i in (-1, 0, 1):
            k.add(tube(p, [(s * 0.26 + i * 0.095, -1.13, -0.82), (s * 0.26 + i * 0.105, -1.12, -0.93), (s * 0.26 + i * 0.11, -1.195, -1.02)], [0.036, 0.028, 0.005]), bone, 0.01)

    if kin:
        return kin(k, hump)
    # 공주가 봄마다 챙을 기워 주던 모자. 올해는 뜯긴 채다.
    lean = math.radians(-7)
    q = p - v(0, 0.83, -0.20)
    hy, hz = q[:, 1] * math.cos(lean) - q[:, 2] * math.sin(lean), q[:, 2] * math.cos(lean) + q[:, 1] * math.sin(lean)
    r, t = np.hypot(q[:, 0], hz), np.arctan2(hz, q[:, 0])
    felt = k.mix(0x16100D, 0x40301F, 0.14)
    droop = 0.24 * r * r * (1 - 0.75 * smooth(0.2, 0.9, -np.sin(t))) + 0.045 * np.sin(t * 3 + 0.6) * r + 0.02 * np.sin(t * 7)
    rim = 0.80 - 0.05 * np.abs(np.sin(t * 6.5)) - 0.035 * np.sin(t * 17 + 1)
    # 오른쪽 앞이 깊게 찢겼다.
    rim = rim - 0.30 * np.exp(-((t + 0.95) / 0.07) ** 2) - 0.18 * np.exp(-((t - 2.2) / 0.06) ** 2)
    brim = np.maximum(np.abs(hy + droop) - 0.024, r - rim) * 0.75
    hat = np.stack([q[:, 0], hy, hz], 1)
    # 꼭대기가 주저앉아 뒤로 접힌 운두
    top = tube(hat, [(0, 0.02, 0.02), (0.0, 0.17, 0.04), (0.02, 0.30, 0.12), (0.05, 0.31, 0.30), (0.06, 0.20, 0.44)], [0.375, 0.325, 0.235, 0.15, 0.05])
    top = np.maximum(top + 0.016 * np.sin(hy * 30 + 3 * np.sin(t * 2)) * smooth(0.12, 0.3, hy) + 0.05 * np.exp(-((q[:, 0] - 0.02) / 0.09) ** 2) * smooth(0.22, 0.4, hy), -0.06 - hy)
    k.add(np.minimum(brim, top) + 0.005 * noise(p, 0.03), felt, 0.015)
    k.add(np.maximum(top - 0.022, np.abs(hy - 0.07 - 0.012 * np.sin(t * 5)) - 0.045), k.mix(0x2A0A0C, 0x5E1A1C, 0.06), 0.008)
    # 기운 자국
    near = np.abs(hy + droop) < 0.06
    k.paint(near * smooth(0.014, 0.006, np.abs(np.abs((t * 16) % 1 - 0.5) * r / 16 * math.tau - 0.02)) * (np.abs(r - 0.63) < 0.045) * (np.sin(t * 2 + 1) > 0.1), 0xB9A070)
    # 띠에 꽂은 마른 꽃
    for i, (fx, fy, fz) in enumerate(((-0.33, 0.20, -0.19), (-0.38, 0.13, -0.10), (-0.28, 0.13, -0.27))):
        k.add(ball(hat, (fx, fy, fz), (0.095, 0.085, 0.085)) + 0.012 * np.sin(np.arctan2(hat[:, 1] - fy, hat[:, 0] - fx) * 5), k.mix(0x241618, 0x5A443C, 0.02), 0.01)


def fur(thing, chin=True, young=0x2A1F19, aged=0x8F867A):
    """모리의 얼굴과 수염과 손등에 털을 심는다. 머리의 앞쪽에서 살과 털인 곳만 고른다. chin을 끄면 수염이 없다."""
    (p, out, _), luck = skin_of(thing), np.random.default_rng(7)
    x, y, z = p.T
    beard = chin & (y < 0.30) & (y > -0.30) & (z < -0.50) & (np.abs(x) < 0.36 - 0.35 * np.maximum(0.05 - y, 0))
    muzzle = (y >= 0.16) & (y < 0.47) & (z < -0.52) & (z > -0.97) & (np.abs(x) < 0.36)
    cheek = (y > 0.10) & (y < 0.62) & (z < -0.18) & (z > -0.60) & (np.abs(x) > 0.27) & (np.abs(x) < 0.42)
    # 안경과 눈, 앞치마는 비운다.
    lens = np.minimum(np.hypot(x - 0.168, y - 0.55), np.hypot(x + 0.168, y - 0.55)) < 0.15
    spots = np.flatnonzero((beard | muzzle | cheek) & ~(lens & (z < -0.5)) & ~((y > 0.36) & (np.abs(x) < 0.10)))
    spots = luck.choice(spots, 2600)
    # 이웃한 꼭짓점 사이로 흩뿌려 가닥이 한 점에서 나지 않게 한다.
    root = p[spots] + luck.normal(0, 0.008, (len(spots), 3))
    long = np.where(muzzle[spots], 0.075 + 0.09 * np.clip((-0.55 - z[spots]) * -2 + 0.5, 0, 1), 0.16) * luck.uniform(0.7, 1.4, len(spots))
    long = np.where(beard[spots] & ~muzzle[spots], 0.20 * luck.uniform(0.6, 1.4, len(spots)), long)
    flow = np.stack([np.sign(x[spots]) * 0.25, np.full(len(spots), -0.75), np.where(muzzle[spots], 0.75, 0.05)], 1)
    ways = out[spots] * 0.55 + flow + luck.normal(0, 0.16, (len(spots), 3))
    old = np.clip(smooth(-0.35, -0.6, z[spots]) + luck.normal(0, 0.2, len(spots)), 0, 1)[:, None]
    colors = (rgb(young) * (1 - old) + rgb(aged) * old) * luck.uniform(0.55, 1.35, (len(spots), 1))
    strands(thing, root, ways, long, 0.0065 * luck.uniform(0.7, 1.3, len(spots)), colors)


PARTS = [
    ("Pinwheel", pinwheel, (-1.4, -1.4, -0.75), (1.4, 1.4, 0.5), 0.018, 5000),
    ("WindKey", wind_key, (-1.55, -1.9, -0.7), (1.55, 1.0, 0.7), 0.02, 4000),
    ("Petal", petal, (-0.9, -0.9, -0.8), (0.9, 0.9, 0.6), 0.014, 1500),
    ("Crown", crown, (-0.9, -0.55, -0.9), (0.9, 0.85, 0.9), 0.013, 5000),
    ("HandMirror", hand_mirror, (-0.8, -0.6, -0.5), (0.8, 1.4, 0.5), 0.013, 3000),
    ("ThiefWheel", thief_wheel, (-2.15, -2.15, -0.6), (2.15, 2.15, 0.6), 0.024, 6000),
    ("Gear", gear, (-1.3, -1.3, -0.4), (1.3, 1.3, 0.4), 0.018, 4000),
    ("Saw", saw, (-1.2, -1.2, -0.4), (1.2, 1.2, 0.4), 0.014, 4000),
    ("Bush", bush, (-0.75, -0.75, -0.75), (0.75, 0.75, 0.75), 0.018, 360),
    ("Flower", flower, (-0.65, -0.65, -0.3), (0.65, 0.65, 0.45), 0.014, 360),
    ("Strawberry", strawberry, (-0.45, -0.5, -0.45), (0.45, 0.6, 0.45), 0.01, 2000),
    ("Watermelon", watermelon, (-0.75, -0.65, -0.75), (0.75, 0.8, 0.75), 0.015, 3000),
    ("Bloom", bloom, (-1.3, -1.3, -0.4), (1.3, 1.3, 0.9), 0.018, 6000),
    ("Mole", mole, (-1.15, -1.32, -1.25), (1.35, 1.6, 0.95), 0.0115, 42000),
]


if __name__ == "__main__":
    out, *view = sys.argv[sys.argv.index("--") + 1:]
    for name, shape, *box in PARTS:
        sculpt(name, shape, *box, fluffy=shape is bush)
    fur(made[-1])
    export(out)
    if view:
        picture(view[0], {o.name: ((i % 7 - 3) * 3.2, 5 - i // 7 * 3.4) for i, o in enumerate(made)})
