"""수정 온실의 정령 넷. 가운데가 원점이고 발밑은 -0.6, 앞은 -z다. 몸은 너비 1.2, 높이 1.1~1.3쯤이고 장식도 원점에서 1.0을 넘지 않는다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/critters/crystal.py -- \
    game/assets/critters/crystal.glb [미리보기.png]
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from clay import *

SIDES = ((1, "R"), (-1, "L"))


# ---- 얼굴. 눈알, 눈꺼풀, 눈썹, 입은 게임이 그리고, 여기서는 그것이 얹힐 자리만 빚는다.

def seat(field, x, y):
    """표면의 자리와, 그곳에서 바깥을 보는 기울기. `crystal.rs`의 `Face`에 옮겨 적는다."""
    at = front(field, x, y)
    n = np.array([float((field(v(*at)[None] + v(*d) * 0.01) - field(v(*at)[None] - v(*d) * 0.01))[0]) for d in np.eye(3)])
    n /= np.linalg.norm(n)
    return at, (math.degrees(math.asin(n[1])), math.degrees(math.atan2(-n[0], -n[2])), 0)


def features(k, seats, size, skin, shade, blush, cheek):
    """눈두덩과 볼의 홍조. cheek은 (가로, 높이, 크기)다."""
    x, y, z = k.p.T
    for s, (at, tilt) in zip((1, -1), seats):
        mound = turned(k.p, at, tilt, lambda q: ball(q, (0, 0, 0.012), (size[0] * 1.16, size[1] * 1.08, size[0] * 0.30)))
        k.add(mound, skin, 0.05)
        k.paint(0.40 * smooth(0.035, -0.01, mound), shade)
        k.paint(0.62 * smooth(1.0, 0.25, np.hypot((s * x - cheek[0]) / cheek[2], (y - cheek[1]) / cheek[2] * 1.5)) * (z < -0.1), blush)


def pair(field, x, y):
    return seat(field, x, y), seat(field, -x, y)


# ---- 깎은 돌과 얼음

def shard(p, base, tip, r, sides=6, spin=0.0, cap=2.2):
    """끝을 뾰족하게 깎은 각기둥. cap은 뾰족한 끝의 길이를 r로 잰 것이다."""
    base, tip = v(*base), v(*tip)
    long = np.linalg.norm(tip - base)
    up = (tip - base) / long
    a = np.cross(up, v(0.3, 0.1, 1.0))
    a /= np.linalg.norm(a)
    b = np.cross(up, a)
    q = p - base
    h = q @ up
    best = -h
    for i in range(sides):
        t = spin + i * math.tau / sides
        side = q @ (a * math.cos(t) + b * math.sin(t))
        # 위로 갈수록 조금 벌어졌다가 끝에서 모인다.
        best = np.maximum(best, side * 0.995 - r * (0.86 + 0.14 * np.clip(h / long, 0, 1)))
        slope = 1 / math.hypot(1, 1 / cap)
        best = np.maximum(best, (side + (h - long) / cap) * slope)
    return best


def facets(p, at, size, count, spin=0.0):
    """고른 면으로 깎은 공."""
    r = v(*size) / 2
    q = (p - v(*at)) / r
    i = np.arange(count) + 0.5
    y, a = 1 - 2 * i / count, i * 2.39996 + spin
    n = np.stack([np.cos(a) * np.sqrt(1 - y * y), y, np.sin(a) * np.sqrt(1 - y * y)], 1).astype(np.float32)
    return ((q @ n.T).max(1) - 0.95) * r.min()


def ramp(t, *colors):
    """t(0~1)에 따라 이어지는 색."""
    t = np.clip(t, 0, 1)[:, None] * (len(colors) - 1)
    out = np.zeros((len(t), 3), np.float32)
    for i, color in enumerate(colors):
        out = out + rgb(color) * np.clip(1 - np.abs(t - i), 0, 1)
    return out


# ---- 바닷물. 마루에서 물결이 말리는 해파리다.

JELLY = {
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, 0.05, 0)),
    "Crest1": ("Body", (0, 0.48, 0.24)), "Crest2": ("Crest1", (0, 0.80, 0.12)),
    "SkirtR": ("Body", (0.46, -0.04, 0)), "SkirtL": ("Body", (-0.46, -0.04, 0)), "SkirtF": ("Body", (0, -0.04, -0.44)), "SkirtB": ("Body", (0, -0.04, 0.44)),
}
for s, end in SIDES:
    JELLY |= {"Arm" + end: ("Body", (s * 0.22, -0.18, -0.20)), "Hand" + end: ("Arm" + end, (s * 0.31, -0.40, -0.29)),
              "Tail" + end: ("Body", (s * 0.20, -0.18, 0.20)), "Tip" + end: ("Tail" + end, (s * 0.27, -0.40, 0.32))}


def bell(q):
    return ball(q, (0, 0.14, 0), (1.14, 1.00, 1.08))


JELLY_EYES = pair(bell, 0.225, 0.20)


def jelly(k):
    p = k.p
    x, y, z = p.T
    water = ramp((y + 0.35) / 1.0 + 0.10 * noise(p, 0.22), 0xA6F0EE, 0x54B8EC, 0x2E7ADC, 0x2A5CC8)
    k.on("Body")
    k.add(ball(p, (0, -0.14, 0), (0.66, 0.46, 0.62)), 0xD8C8F4)
    k.add(bell(p), water, 0.05)
    # 보름달물해파리의 고리 무늬
    for s in (1, -1):
        for back in (-0.10, 0.22):
            loop = np.hypot(s * x - 0.24, z - back)
            k.paint(0.85 * smooth(0.032, 0.014, np.abs(loop - 0.10)) * (y > 0.35), 0xC8F4FF)
    features(k, JELLY_EYES, JELLY_LIDS, water, 0x3A5CC0, 0xF08CC8, (0.37, 0.045, 0.13))
    k.add(ball(p, front(bell, 0, 0.10), (0.055, 0.04, 0.05)), water, 0.03)
    k.paint(0.6 * smooth(0.034, 0.010, np.hypot(x, (y - 0.072) * 1.6)) * (z < -0.3), 0x2448A8)
    # 물결치는 치맛단과 거품
    k.skirt("Body", "SkirtR", "SkirtB", "SkirtL", "SkirtF", top=0.0, low=-0.22)
    hem = lathe(p, [(0.42, 0.0), (0.535, -0.09), (0.60, -0.18), (0.63, -0.25), (0.59, -0.28), (0.40, -0.18), (0.2, -0.12)], 0.95, 8, 0.045, -0.06, -0.26)
    k.add(hem, ramp((y + 0.29) / 0.32, 0xE8FFFF, 0x8CE4F0, 0x4CA8E8), 0.05)
    for i in range(24):
        a = i * math.tau / 24
        fold = math.cos(a * 8) + 0.45 * math.cos(a * 13 + 1.3)
        far = 0.605 + 0.045 * fold
        k.add(ball(p, (math.cos(a) * far, -0.265 - 0.012 * (i % 3), math.sin(a) * far * 0.95), 0.085 + 0.03 * (i * 7 % 5) / 4), 0xF6FEFF, 0.03)
    # 주름진 팔 넷
    for s, end in SIDES:
        for a, b, way in (("Arm", "Hand", -1), ("Tail", "Tip", 1)):
            k.limb("Body", a + end, b + end, soft=0.07)
            path = [(s * 0.18, -0.12, way * 0.16), (s * 0.27, -0.30, way * 0.25), (s * 0.29, -0.44, way * 0.33), (s * 0.36, -0.54, way * 0.43), (s * 0.45, -0.53, way * 0.47)]
            ruffle = 0.018 * np.sin(y * 50 + s * x * 14)
            k.add(np.maximum(tube(p, path, [0.10, 0.09, 0.07, 0.05, 0.022]) + ruffle, -0.6 - y), ramp((y + 0.6) / 0.45, 0xF4E4FF, 0xB8B4F8, 0x6C9CF0), 0.05)
    # 단 끝에 늘어진 가는 촉수
    for name, a in (("SkirtF", -100), ("SkirtF", -75), ("SkirtR", -28), ("SkirtR", 12), ("SkirtB", 75), ("SkirtB", 108), ("SkirtL", 168), ("SkirtL", 208)):
        k.on(name)
        cos, sin = math.cos(math.radians(a)), math.sin(math.radians(a))
        k.add(tube(p, [(cos * 0.54, -0.22, sin * 0.51), (cos * 0.55, -0.38, sin * 0.52), (cos * 0.50, -0.52, sin * 0.48)], [0.030, 0.024, 0.016]), ramp((y + 0.55) / 0.3, 0xD8CCFF, 0x9CE4F8), 0.03)
    # 앞으로 말리는 물결
    k.limb("Body", "Crest1", "Crest2", soft=0.10)
    q = p * v(0.62, 1, 1)
    wave = tube(q, [(0, 0.46, 0.30), (0, 0.68, 0.27), (0, 0.84, 0.12), (0, 0.865, -0.04), (0, 0.80, -0.15), (0, 0.755, -0.12)], [0.21, 0.17, 0.115, 0.075, 0.045, 0.025])
    k.add(wave, ramp((y - 0.45) / 0.42 + 0.12 * np.sin(z * 30 + y * 22), 0x2E7ADC, 0x58C0F0, 0xB8F4FF), 0.10)
    k.on("Crest2")
    for i, (fx, fy, fz, r) in enumerate([(0.0, 0.765, -0.17, 0.10), (0.09, 0.775, -0.155, 0.09), (-0.10, 0.77, -0.15, 0.09), (0.15, 0.82, -0.08, 0.09), (-0.16, 0.81, -0.07, 0.10), (0.03, 0.83, -0.17, 0.09)]):
        k.add(ball(p, (fx, fy, fz), r), 0xF6FEFF, 0.03)


# ---- 모래. 등에 모래언덕을 인 아르마딜로다.

DILLO = {
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.05, 0.05)),
    "Fore": ("Body", (0, 0.05, -0.24)), "Mid": ("Body", (0, 0.05, 0.0)), "Rump": ("Body", (0, 0.05, 0.24)),
    "Head": ("Body", (0, -0.10, -0.24)), "Tail1": ("Rump", (0, -0.28, 0.58)), "Tail2": ("Tail1", (0, -0.38, 0.74)),
}
for s, end in SIDES:
    DILLO |= {"Ear" + end: ("Head", (s * 0.27, 0.20, -0.36)), "Hand" + end: ("Body", (s * 0.36, -0.36, -0.26)), "Foot" + end: ("Body", (s * 0.36, -0.36, 0.34))}


def dome(q):
    return ball(q, (0, 0.03, 0.10), (1.18, 1.08, 1.10))


def dillo_head(q):
    return np.minimum(ball(q, (0, -0.08, -0.42), (0.86, 0.72, 0.62)), tube(q, [(0, -0.15, -0.56), (0, -0.20, -0.72), (0, -0.215, -0.82)], [0.20, 0.13, 0.085]))


DILLO_EYES = pair(dillo_head, 0.215, 0.015)


def dillo(k):
    p = k.p
    x, y, z = p.T
    k.on("Body")
    k.add(ball(p, (0, -0.16, 0.08), (0.96, 0.74, 0.98)), 0xE8C088)
    for s, end in SIDES:
        k.limb("Body", "Hand" + end, soft=0.05)
        k.add(np.maximum(tube(p, [(s * 0.34, -0.32, -0.24), (s * 0.38, -0.52, -0.32)], [0.15, 0.12]), -0.6 - y), 0xC4985C, 0.05)
        k.on("Hand" + end)
        for way in (-0.075, 0.0, 0.075):
            k.add(np.maximum(tube(p, [(s * 0.38 + way, -0.54, -0.40), (s * 0.38 + way * 1.3, -0.575, -0.52 + abs(way) * 0.4)], [0.042, 0.02]), -0.6 - y), 0xFFF0D0, 0.015)
        k.limb("Body", "Foot" + end, soft=0.05)
        k.add(np.maximum(tube(p, [(s * 0.34, -0.32, 0.32), (s * 0.39, -0.54, 0.28)], [0.17, 0.12]), -0.6 - y), 0xC4985C, 0.05)
    # 띠마다 조금씩 겹친 등딱지. 바람이 새긴 물결이 띠를 따라 흐른다.
    k.limb("Fore", "Mid", "Rump", soft=0.035)
    wind = z + 0.05 * np.sin(x * 6 + 0.6) + 0.03 * np.sin(y * 7)
    turn = np.mod(wind / 0.24 + 0.02, 1.0)
    band = turn * smooth(1.0, 0.72, turn)
    ridge = tube(p, [(0.10, 0.46, -0.36), (0.02, 0.60, -0.16), (-0.07, 0.655, 0.06), (0.04, 0.60, 0.30), (0.10, 0.44, 0.50)], [0.05, 0.05, 0.055, 0.05, 0.05])
    dune = np.maximum(dome(p) + -0.045 * band + 0.02, -0.30 - y + 0.10 * np.abs(np.sin(z * 13)))
    # 볕을 받는 쪽과 그늘진 쪽
    crest = x - np.interp(z, [-0.36, -0.16, 0.06, 0.30, 0.50], [0.10, 0.02, -0.07, 0.04, 0.10])
    lit = smooth(-0.03, 0.03, crest + 0.02 * noise(p, 0.1))
    sand = rgb(0xCE9A48) * (1 - lit)[:, None] + rgb(0xF4D27A) * lit[:, None]
    k.add(dune, sand, 0.02)
    k.add(ridge, sand, 0.20)
    k.paint(0.55 * smooth(0.16, 0.02, np.abs(turn - 0.97)) * (y > -0.32) * (dune < 0.05), 0x9A5A26)
    k.paint(0.45 * smooth(0.1, 0.8, np.sin((z + 0.05 * np.sin(x * 6 + 0.6) + 0.02 * np.sin(y * 16 + x * 9)) * 52)) * smooth(-0.1, 0.2, y) * (dune < 0.05), 0xFFE6A4)
    # 꼬리
    k.limb("Rump", "Tail1", "Tail2", soft=0.05)
    k.add(tube(p, [(0, -0.22, 0.50), (0, -0.36, 0.70), (0.05, -0.42, 0.84), (0.13, -0.36, 0.93)], [0.15, 0.105, 0.07, 0.035]) + 0.012 * np.sin(z * 60), 0xCC9A50, 0.04)
    # 얼굴
    k.on("Head")
    face = k.mix(0xF8E4B4, 0xF0D49A, 0.3)
    k.add(dillo_head(p), face, 0.04)
    k.paint(0.45 * smooth(0.18, 0.05, ball(p, (0, -0.21, -0.84), (0.2, 0.18, 0.24))), 0xD89A60)
    features(k, DILLO_EYES, DILLO_LIDS, face, 0xC47A48, 0xF07A58, (0.34, -0.13, 0.13))
    # 이마를 덮은 방패꼴 비늘
    plate = turned(p, (0, 0.215, -0.52), (48, 0, 0), lambda q: np.maximum(polygon(q[:, 0], q[:, 1], [(-0.24, 0.16), (0.24, 0.16), (0.20, -0.02), (0.0, -0.17), (-0.20, -0.02)]) - 0.02, np.abs(q[:, 2]) - 0.05))
    k.add(np.maximum(plate, dillo_head(p) - 0.035), 0xDCAC58, 0.02)
    k.paint(0.5 * smooth(0.014, 0.004, np.abs(np.abs(x) - 0.10 + 0.4 * (0.25 - y))) * (plate < 0.02), 0xA8662C)
    k.add(ball(p, (0, -0.165, -0.885), (0.10, 0.065, 0.07)), 0x6A3A28, 0.012)
    for s, end in SIDES:
        k.on("Ear" + end)
        shape = lambda q: ball(q, (0, 0.15, 0), (0.18, 0.38, 0.09))
        ear = turned(p, (s * 0.28, 0.19, -0.36), (-8, -s * 14, -s * 26), shape)
        k.add(ear, 0xD09A4C, 0.03)
        k.cut(turned(p, (s * 0.28, 0.19, -0.36), (-8, -s * 14, -s * 26), lambda q: ball(q, (0, 0.155, -0.055), (0.11, 0.28, 0.09))), 0xF2A088)


# ---- 얼음. 얼음 기둥이 솟은 껍데기를 진 눈달팽이다.

SNAIL = {
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.45, 0.05)), "Tail": ("Body", (0, -0.48, 0.38)),
    "Neck": ("Body", (0, -0.36, -0.24)), "Head": ("Neck", (0, -0.12, -0.40)),
    "Shell": ("Body", (0, -0.24, 0.20)), "SpikeC": ("Shell", (0, 0.40, 0.18)), "SpikeF": ("Shell", (0, 0.36, 0.0)), "SpikeB": ("Shell", (0, 0.24, 0.52)),
}
for s, end in SIDES:
    SNAIL |= {"Horn" + end: ("Head", (s * 0.17, 0.26, -0.46)), "Spike" + end: ("Shell", (s * 0.34, 0.24, 0.20))}


def snail_head(q):
    return ball(q, (0, 0.00, -0.50), (0.84, 0.70, 0.62))


SNAIL_EYES = pair(snail_head, 0.205, 0.045)


def snail(k):
    p = k.p
    x, y, z = p.T
    snow = ramp((y + 0.6) / 0.8 + 0.12 * noise(p, 0.2), 0x5C9CE0, 0xB4D8F6, 0xF2F8FC)
    # 물결치는 발
    k.limb("Body", "Tail", soft=0.12)
    wavy = 0.025 * np.sin(z * 17)
    sole = np.maximum(ball(p, (0, -0.52, 0.02), (0.96, 0.30, 1.42)) + wavy, -0.6 - y) * 0.9
    k.add(sole, ramp((y + 0.6) / 0.2, 0x6CA8E4, 0xC4E0F8), 0.02)
    k.add(np.maximum(tube(p, [(0, -0.42, 0.2), (0, -0.52, 0.62), (0, -0.56, 0.84)], [0.22, 0.10, 0.03]), -0.6 - y), 0xB4D8F6, 0.06)
    k.limb("Body", "Neck", "Head", soft=0.08)
    k.add(np.maximum(tube(p, [(0, -0.42, -0.12), (0, -0.34, -0.34), (0, -0.12, -0.46)], [0.26, 0.27, 0.27]), -0.6 - y), snow, 0.06)
    k.add(np.maximum(ball(p, (0, -0.44, -0.30), (0.80, 0.40, 0.72)), -0.6 - y), snow, 0.14)
    # 껍데기. 옆에서는 나선이 보인다.
    k.on("Shell")
    shell = facets(p, (0, 0.06, 0.20), (1.10, 1.06, 1.04), 46)
    ice = ramp((y + 0.45) / 0.95 + 0.10 * noise(p, 0.12), 0x1E5CB0, 0x2F86D4, 0x62BCEC)
    k.add(shell, ice, 0.02)
    for s in (1, -1):
        coil = [(0.02 + 0.40 * i / 34, -2.2 - i * math.tau * 2.1 / 34) for i in range(35)]
        path = [(s * 0.545 * math.sqrt(1 - (r / 0.525) ** 2), 0.05 + r * math.sin(a), 0.20 - r * math.cos(a)) for r, a in coil]
        k.add(tube(p, path, [0.030 + 0.014 * i / 34 for i in range(35)]), 0xEAF8FF, 0.03)
    # 솟은 얼음 기둥
    spikes = [("SpikeC", (0, 0.30, 0.18), (0.02, 1.00, 0.16), 0.155, 0.2), ("SpikeF", (0, 0.34, 0.0), (-0.02, 0.86, -0.17), 0.10, 0.5),
              ("SpikeB", (0, 0.20, 0.44), (0.02, 0.66, 0.78), 0.125, 0.1), ("Shell", (0.13, 0.32, 0.36), (0.24, 0.80, 0.52), 0.09, 0.7),
              ("Shell", (-0.14, 0.32, 0.34), (-0.27, 0.86, 0.46), 0.10, 0.3)]
    for s, end in SIDES:
        spikes += [("Spike" + end, (s * 0.28, 0.20, 0.18), (s * 0.60, 0.76, 0.14), 0.125, 0.3), ("Spike" + end, (s * 0.24, 0.30, 0.02), (s * 0.38, 0.74, -0.10), 0.08, 0.9),
                   ("Spike" + end, (s * 0.34, 0.10, 0.36), (s * 0.68, 0.44, 0.56), 0.09, 0.6)]
    for name, base, tip, wide, spin in spikes:
        k.on(name)
        up = v(*tip) - v(*base)
        t = (p - v(*base)) @ up / (up @ up)
        k.add(shard(p, base, tip, wide, 6, spin), ramp(t + 0.05 * noise(p, 0.08), 0x3C98DC, 0x7CD0F4, 0xD8F6FF, 0xFFFFFF), 0.012)
    # 껍데기와 목 사이에서 턱 밑까지 두른 눈 목도리
    k.on("Neck")
    for i in range(17):
        a = i * math.tau / 17
        size = 0.20 + 0.04 * (i * 5 % 4) / 3
        k.add(np.maximum(ball(p, (math.cos(a) * 0.42, -0.09 + math.sin(a) * 0.33, -0.36 + 0.13 * math.sin(a) - 0.03 * (i % 2)), (size, size, size * 0.95)), -0.6 - y), 0xE8F2FC, 0.015)
    k.on("Head")
    k.add(snail_head(p), snow, 0.04)
    features(k, SNAIL_EYES, SNAIL_LIDS, snow, 0x88A8E0, 0xB49CF0, (0.35, -0.08, 0.12))
    k.add(ball(p, front(snail_head, 0, -0.075), (0.05, 0.035, 0.045)), snow, 0.03)
    k.paint(0.55 * smooth(0.032, 0.010, np.hypot(x, (y + 0.10) * 1.6)) * (z < -0.6), 0x6C90CC)
    # 이마의 서리
    k.on("Head")
    for fx, fy, fz, r in ((0.0, 0.33, -0.52, 0.17), (0.13, 0.32, -0.50, 0.13), (-0.14, 0.32, -0.48, 0.14)):
        k.add(ball(p, (fx, fy, fz), r), 0xFFFFFF, 0.04)
    for s, end in SIDES:
        k.on("Horn" + end)
        k.add(tube(p, [(s * 0.17, 0.24, -0.46), (s * 0.24, 0.42, -0.54), (s * 0.31, 0.54, -0.60)], [0.055, 0.036, 0.03]), snow, 0.03)
        k.add(shard(p, (s * 0.29, 0.50, -0.58), (s * 0.37, 0.70, -0.66), 0.055, 5), ramp((y - 0.5) / 0.2, 0x58B4EC, 0xF4FEFF), 0.012)
    k.cut(y + 0.6, 0x9CC4EC)


# ---- 광석. 홍옥이 등을 뚫고 나온 사슴벌레다.

BEETLE = {
    "Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, -0.12, 0.10)), "Head": ("Body", (0, -0.06, -0.28)),
}
LEGS = (("F", -0.16), ("M", 0.16), ("B", 0.46))
for s, end in SIDES:
    BEETLE |= {"Jaw" + end: ("Head", (s * 0.22, 0.22, -0.46)), "Wing" + end: ("Body", (s * 0.10, 0.34, -0.12))}
    for name, z in LEGS:
        BEETLE |= {"Leg" + name + end: ("Body", (s * 0.40, -0.24, z))}


def beetle_head(q):
    return ball(q, (0, -0.06, -0.46), (0.86, 0.66, 0.58))


BEETLE_EYES = pair(beetle_head, 0.205, -0.02)


def beetle(k):
    p = k.p
    x, y, z = p.T
    rock = ramp(0.5 + 0.5 * noise(p, 0.10) + 0.3 * y, 0x3C2A3E, 0x5C4054, 0x7A5266)
    k.on("Body")
    k.add(facets(p, (0, -0.12, 0.20), (1.06, 0.74, 1.04), 38), rock, 0.02)
    # 날개 밑에 숨은 결정
    k.add(facets(p, (0, 0.02, 0.20), (0.96, 0.80, 0.94), 30, 1.0), ramp((y + 0.1) / 0.5, 0xC01038, 0xFF4A5C, 0xFFB0A0), 0.01)
    k.add(facets(p, (0, 0.00, -0.17), (1.02, 0.80, 0.36), 26, 0.5), rock, 0.02)
    for s, end in SIDES:
        for name, at in LEGS:
            k.limb("Body", "Leg" + name + end, soft=0.05)
            knee, foot = (s * 0.68, -0.20, at * 1.25), (s * 0.71, -0.58, at * 1.18 - 0.02)
            k.add(shard(p, (s * 0.34, -0.26, at), knee, 0.085, 5, cap=0.7), rock, 0.02)
            k.add(np.maximum(shard(p, (knee[0] - s * 0.03, knee[1] + 0.07, knee[2]), (foot[0], foot[1] - 0.06, foot[2]), 0.082, 5, cap=3.4), -0.6 - y), ramp((y + 0.6) / 0.45, 0xF04058, 0x8A1C38, 0x4A3044), 0.02)
        # 갈라진 등딱지와 솟은 홍옥
        k.on("Wing" + end)
        wing = np.maximum(facets(p, (0, 0.03, 0.20), (1.16, 0.98, 1.10), 44, 0.3), np.maximum(0.018 - s * x, -0.10 - y))
        k.add(wing, ramp((y + 0.1) / 0.6 + 0.12 * noise(p, 0.12), 0x4A1A34, 0x8E1C3C, 0xB82848), 0.008)
        for base, tip, wide, spin in (((s * 0.15, 0.36, 0.02), (s * 0.24, 0.92, -0.06), 0.105, 0.2), ((s * 0.30, 0.26, 0.22), (s * 0.56, 0.80, 0.24), 0.125, 0.6),
                                      ((s * 0.16, 0.34, 0.40), (s * 0.24, 0.84, 0.56), 0.11, 0.1), ((s * 0.36, 0.12, 0.44), (s * 0.58, 0.48, 0.65), 0.085, 0.4)):
            up = v(*tip) - v(*base)
            t = (p - v(*base)) @ up / (up @ up)
            k.add(shard(p, base, tip, wide, 6, spin, 1.9), ramp(t + 0.05 * noise(p, 0.07), 0x9C0C30, 0xE4203C, 0xFF5A58, 0xFFC8B4), 0.012)
    k.on("Head")
    stone = k.mix(0xB48494, 0x966880, 0.2)
    k.add(beetle_head(p), stone, 0.03)
    features(k, BEETLE_EYES, BEETLE_LIDS, stone, 0x6A2848, 0xE04860, (0.35, -0.15, 0.11))
    k.add(ball(p, front(beetle_head, 0, -0.14), (0.06, 0.035, 0.045)), stone, 0.02)
    k.paint(0.65 * smooth(0.034, 0.010, np.hypot(x, (y + 0.165) * 1.6)) * (z < -0.6), 0x6A3048)
    # 이마의 마름모 홍옥
    k.add(shard(p, (0, 0.18, -0.52), (0, 0.44, -0.66), 0.085, 4, cap=2.0), ramp((y - 0.15) / 0.28, 0xC41838, 0xFF7068), 0.012)
    for s, end in SIDES:
        k.on("Jaw" + end)
        # 사슴벌레의 턱
        jaw = tube(p, [(s * 0.20, 0.18, -0.44), (s * 0.40, 0.32, -0.54), (s * 0.47, 0.50, -0.62), (s * 0.40, 0.66, -0.68), (s * 0.24, 0.72, -0.70)], [0.105, 0.09, 0.075, 0.055, 0.02])
        jaw = np.minimum(jaw, tube(p, [(s * 0.45, 0.47, -0.61), (s * 0.29, 0.50, -0.66)], [0.055, 0.012]))
        k.add(jaw, ramp((y - 0.2) / 0.5, 0x4A2C40, 0x7A2440, 0xE83C50), 0.02)


# 눈의 너비와 높이. `crystal.rs`의 `Face::size`와 같다.
JELLY_LIDS, DILLO_LIDS, SNAIL_LIDS, BEETLE_LIDS = (0.37, 0.28), (0.35, 0.27), (0.35, 0.26), (0.35, 0.25)

out, *view = sys.argv[sys.argv.index("--") + 1:]
# `crystal.rs`의 `Face`에 옮겨 적을 눈, 눈썹, 입의 자리와 기울기
for name, field, spots in (("SeaWater", bell, ((0.225, 0.20), (0.215, 0.395), (0, 0.0))), ("Sand", dillo_head, ((0.215, 0.015), (0.21, 0.19), (0, -0.245))),
                           ("Ice", snail_head, ((0.205, 0.045), (0.20, 0.225), (0, -0.165))), ("Mineral", beetle_head, ((0.205, -0.02), (0.20, 0.15), (0, -0.235)))):
    print(name, *(" ".join(f"{n:.3f}" for n in at) + " | " + " ".join(f"{n:.0f}" for n in tilt[:2]) for at, tilt in (seat(field, *spot) for spot in spots)), sep="  /  ")
sculpt("SeaWater", jelly, (-0.80, -0.72, -0.80), (0.80, 1.02, 0.80), 0.0115, 9000, JELLY)
sculpt("Sand", dillo, (-0.78, -0.72, -0.95), (0.78, 0.86, 1.05), 0.0115, 9000, DILLO)
sculpt("Ice", snail, (-0.85, -0.72, -0.95), (0.85, 1.10, 1.02), 0.0115, 9000, SNAIL)
sculpt("Mineral", beetle, (-0.95, -0.72, -0.95), (0.95, 1.05, 0.95), 0.0115, 9000, BEETLE)
export(out)
if view:
    picture(view[0], {o.name: (i * 1.9 - 2.85, 0) for i, o in enumerate(made)}, (0.5, 2.2))
