"""바람의 정령 팔랑. 날개를 망토처럼 두르고, 다리 대신 회오리로 떠 있는 작은 새 정령이다. 바닥은 -1.8이다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/palang.py -- \
    game/assets/palang.glb [미리보기.png]

머리 위의 고리, 몸을 도는 바람, 꽃은 게임이 뼈에 붙여 그린다. 날개는 편 채로 빚고 게임이 접는다.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *

WHITE, PALE, SKY, MINT, TEAL, CORAL = 0xF7FCFF, 0xCDEBFA, 0x6CC4F2, 0x72EBCF, 0x2FAEB4, 0xF2705C
SKIN, LASH = 0xFFE4D6, 0x1D4A66

BONES = {
    "Hips": (None, (0, -0.55, 0)),
    "Tail1": ("Hips", (0, -0.85, 0)), "Tail2": ("Tail1", (0, -1.17, 0.02)), "Tail3": ("Tail2", (0.03, -1.47, 0.08)),
    "SkirtR": ("Hips", (0.4, -0.5, 0)), "SkirtB": ("Hips", (0, -0.5, 0.36)), "SkirtL": ("Hips", (-0.4, -0.5, 0)), "SkirtF": ("Hips", (0, -0.5, -0.36)),
    "Spine": ("Hips", (0, -0.32, 0)), "Chest": ("Spine", (0, 0.0, 0)),
    "Head": ("Chest", (0, 0.4, 0)),
    "Crest": ("Head", (0, 1.66, -0.12)),
    "Hair1": ("Head", (0, 1.05, 0.5)), "Hair2": ("Hair1", (0, 0.45, 0.8)), "Hair3": ("Hair2", (0, -0.15, 0.92)),
}
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {
        "Lid" + end: ("Head", (s * 0.275, 0.965, -0.315)), "Brow" + end: ("Head", (s * 0.29, 1.24, -0.5)),
        "Arm" + end: ("Chest", (s * 0.27, 0.19, 0)), "Fore" + end: ("Arm" + end, (s * 0.64, 0.14, 0)), "Hand" + end: ("Fore" + end, (s * 1.0, 0.12, 0)),
        "Wing" + end: ("Chest", (s * 0.2, 0.16, 0.3)), "Tip" + end: ("Wing" + end, (s * 0.98, 0.62, 0.42)), "Plume" + end: ("Tip" + end, (s * 1.62, 0.72, 0.46)),
        "Lock" + end: ("Head", (s * 0.64, 1.0, -0.12)), "Curl" + end: ("Lock" + end, (s * 0.78, 0.48, -0.12)),
        "Sash" + end: ("Spine", (s * 0.1, -0.24, 0.4)), "Bow" + end: ("Sash" + end, (s * 0.32, -0.68, 0.62)),
    }


def feather(p, root, tip, wide, thick=0.034, face=(0, 0, 1)):
    """뿌리가 좁고 끝이 둥근 납작한 깃. face가 얇은 쪽이다. 거리와 뿌리에서 끝까지의 비율을 돌려준다."""
    root, way = v(*root), v(*tip) - v(*root)
    long = np.linalg.norm(way)
    way = way / long
    thin = v(*face) - way * (v(*face) @ way)
    thin /= np.linalg.norm(thin)
    q = p - root
    along, over, side = q @ way, q @ thin, q @ np.cross(way, thin)
    t = np.clip(along / long, 0, 1)
    half = wide * np.sqrt(np.clip(1 - np.abs(2 * t**0.8 - 1) ** 2.4, 0, 1)) * (0.72 + 0.28 * t)
    out = np.hypot(np.maximum(np.abs(side) - half, 0), np.maximum(np.maximum(-along, along - long), 0))
    return np.hypot(out, over) - thick * (1 - 0.35 * t), t, np.abs(side)


def plume(k, root, tip, wide, colors=(WHITE, SKY, MINT), **how):
    """뿌리에서 끝으로 물드는 깃 하나."""
    d, t, side = feather(k.p, root, tip, wide, **how)
    a, b, c = (rgb(x) for x in colors)
    low, high = smooth(0.05, 0.6, t)[:, None], smooth(0.6, 1.0, t)[:, None]
    tone = (a * (1 - low) + b * low) * (1 - high) + c * high
    k.add(d, tone, 0.008)
    # 깃대
    k.paint(0.55 * smooth(0.022, 0.006, side) * (d < 0.02), WHITE)


def wing(k, s, end):
    """세 마디 날개. 깃은 저마다 뼈 하나를 따라, 접으면 겹치고 펴면 부채처럼 벌어진다."""
    p = k.p
    z = 0.44
    for bone, feathers in (
        ("Wing", [(0.34, 0.26, 0.42, -0.62, 0.15), (0.52, 0.36, 0.68, -0.72, 0.16), (0.70, 0.46, 0.96, -0.80, 0.17), (0.88, 0.55, 1.24, -0.82, 0.17)]),
        ("Tip", [(1.04, 0.62, 1.52, -0.76, 0.17), (1.20, 0.65, 1.78, -0.64, 0.17), (1.36, 0.68, 2.02, -0.48, 0.17), (1.52, 0.70, 2.24, -0.28, 0.17)]),
        ("Plume", [(1.66, 0.72, 2.46, -0.04, 0.17), (1.74, 0.74, 2.62, 0.26, 0.165), (1.78, 0.77, 2.70, 0.60, 0.16), (1.80, 0.80, 2.68, 0.96, 0.15)]),
    ):
        k.on(bone + end)
        for i, (x, y, tx, ty, w) in enumerate(feathers):
            plume(k, (s * x, y, z + 0.05 * (i % 2)), (s * tx, ty, z + 0.10 + 0.05 * (i % 2)), w)
    # 윗줄의 짧은 덮깃
    for bone, feathers in (
        ("Wing", [(0.30, 0.30, 0.44, -0.14), (0.50, 0.42, 0.66, -0.12), (0.70, 0.52, 0.90, -0.06), (0.88, 0.60, 1.12, 0.02)]),
        ("Tip", [(1.06, 0.68, 1.36, 0.06), (1.24, 0.71, 1.58, 0.14), (1.42, 0.74, 1.80, 0.24)]),
        ("Plume", [(1.62, 0.78, 2.04, 0.40), (1.72, 0.82, 2.14, 0.62), (1.74, 0.86, 2.12, 0.86)]),
    ):
        k.on(bone + end)
        for i, (x, y, tx, ty) in enumerate(feathers):
            plume(k, (s * x, y, z - 0.07), (s * tx, ty, z - 0.05 - 0.03 * (i % 2)), 0.15, (WHITE, WHITE, PALE))
    # 앞 가장자리
    k.limb("Chest", "Wing" + end, "Tip" + end, "Plume" + end, soft=0.1)
    k.add(tube(p, [(s * 0.16, 0.14, 0.26), (s * 0.55, 0.46, 0.4), (s * 0.98, 0.69, 0.42), (s * 1.62, 0.81, 0.44), (s * 1.86, 0.90, 0.46)], [0.09, 0.11, 0.105, 0.09, 0.05]), k.mix(WHITE, PALE, 0.2), 0.05)


def palang(k):
    p = k.p
    # 회오리 다리. 골이 나선으로 감긴다.
    k.limb("Hips", "Tail1", "Tail2", "Tail3", soft=0.12)
    bend = 0.10 * smooth(-1.1, -1.8, p[:, 1])
    x, z = p[:, 0] - bend, p[:, 2] - 1.6 * bend
    around = np.arctan2(z, x)
    t = np.clip((-0.6 - p[:, 1]) / 1.22, 0, 1)
    wide = 0.50 * (1 - t) ** 0.85 + 0.03
    groove = np.sin(around * 2 + p[:, 1] * 15)
    d = np.maximum(np.hypot(x, z) - wide * (1 + 0.17 * groove), np.maximum(p[:, 1] + 0.5, -1.82 - p[:, 1])) * 0.62
    low = t[:, None]
    k.add(d, rgb(SKY) * (1 - low) + rgb(MINT) * low, 0.02)
    k.paint(0.85 * smooth(0.35, 0.95, groove) * (d < 0.03), WHITE)
    # 몸을 감는 바람 자락
    for y, r, turn, bone in ((-1.02, 0.56, 0.4, "Tail1"), (-1.27, 0.43, 2.6, "Tail2"), (-1.52, 0.28, 4.4, "Tail3")):
        k.on(bone)
        path = [(r * math.cos(turn + a) + 0.03, y + 0.05 * a / 2, r * math.sin(turn + a) + 0.04) for a in np.linspace(0, 4.6, 14)]
        k.add(tube(p, path, [0.012] + [0.052] * 12 + [0.012]), k.mix(WHITE, PALE, 0.2), 0.01)

    # 꽁지깃. 뒤로 부채처럼 펼쳐진다.
    k.on("Hips")
    for x in (-0.62, 0.62, -0.32, 0.32, 0.0):
        plume(k, (x * 0.25, -0.52, 0.3), (x, -1.22 + abs(x) * 0.25, 0.98 - abs(x) * 0.2), 0.15, (PALE, SKY, MINT), face=(0, 0.75, 0.65))

    # 유리 풍경을 엎은 치마
    k.skirt("Hips", "SkirtR", "SkirtB", "SkirtL", "SkirtF", top=-0.45, low=-0.88)
    a = np.arctan2(p[:, 2], p[:, 0])
    bell = lathe(p, [(0.24, -0.22), (0.44, -0.31), (0.63, -0.48), (0.73, -0.68), (0.72, -0.86)], 0.94)
    # 속을 비워 회오리가 밑으로 나온다.
    bell = np.maximum(bell, -lathe(p, [(0.05, -0.54), (0.48, -0.60), (0.63, -0.74), (0.63, -1.3)], 0.94))
    bell = np.maximum(bell, -0.84 + 0.045 * np.cos(a * 9) - p[:, 1])
    fade = smooth(-0.3, -0.82, p[:, 1])[:, None]
    k.add(bell, rgb(WHITE) * (1 - fade) + rgb(0x8AD6F5) * fade, 0.02)
    k.paint(smooth(0.075, 0.05, p[:, 1] + 0.84 - 0.045 * np.cos(a * 9)) * (bell < 0.03), TEAL)
    # 유리의 반짝임
    shine = smooth(0.10, 0.05, np.abs(a + 2.25)) * smooth(-0.76, -0.7, p[:, 1]) * smooth(-0.40, -0.46, p[:, 1])
    k.paint(0.9 * shine * (bell < 0.03), WHITE)

    # 윗옷과 깃털 목깃
    k.limb("Hips", "Spine", "Chest", soft=0.12)
    k.add(tube(p, [(0, -0.4, 0), (0, -0.1, 0), (0, 0.14, 0)], [0.27, 0.25, 0.24]), k.mix(WHITE, PALE, 0.3), 0.06)
    k.on("Chest")
    k.add(tube(p, [(0, 0.15, 0), (0, 0.45, 0)], [0.14, 0.13]), SKIN, 0.04)
    for row, (y, r, count, drop) in enumerate(((0.12, 0.29, 12, 0.24), (0.24, 0.24, 11, 0.21))):
        for i in range(count):
            t = math.tau * (i + row * 0.5) / count
            c, s = math.cos(t), math.sin(t)
            plume(k, (c * (r - 0.1), y + 0.1, s * (r - 0.1)), (c * (r + 0.12), y - drop, s * (r + 0.12)), 0.095, (WHITE, WHITE, (MINT, PALE)[row]), thick=0.04, face=(c, 0.45, s))
    # 허리띠와 등의 리본
    k.on("Spine")
    k.add(ring(p, (0, -0.25, 0), (0, 1, 0), 0.265, 0.05, 1.7), CORAL, 0.02)
    k.add(ball(p, (0, -0.24, 0.37), (0.17, 0.17, 0.14)), 0xD9503F, 0.02)
    for s, end in ((1, "R"), (-1, "L")):
        k.on("Spine")
        plume(k, (s * 0.03, -0.24, 0.38), (s * 0.5, -0.10, 0.46), 0.15, (CORAL, CORAL, 0xFF9B84), thick=0.045, face=(0, 0.2, 1))
        k.limb("Spine", "Sash" + end, "Bow" + end, soft=0.1)
        plume(k, (s * 0.04, -0.26, 0.4), (s * 0.5, -1.12, 0.78), 0.10, (CORAL, CORAL, 0xFFB09C), face=(0, 0.4, 1))
    k.on("Chest")
    k.add(ball(p, (0, 0.10, -0.38), (0.17, 0.19, 0.11)), 0x3FE0D2, 0.01)
    k.paint(smooth(0.05, 0.02, np.linalg.norm(p - v(-0.03, 0.14, -0.43), axis=1)), 0xFFFFFF)

    # 팔. 소매 끝이 작은 날개깃처럼 벌어진다.
    for s, end in ((1, "R"), (-1, "L")):
        k.limb("Chest", "Arm" + end, "Fore" + end, "Hand" + end, soft=0.09)
        k.add(tube(p, [(s * 0.24, 0.18, 0), (s * 0.64, 0.14, 0), (s * 1.02, 0.12, 0)], [0.09, 0.08, 0.07]), SKIN, 0.03)
        k.add(tube(p, [(s * 0.62, 0.14, 0), (s * 0.98, 0.12, 0)], [0.10, 0.16]), k.mix(WHITE, PALE, 0.25), 0.02)
        k.on("Fore" + end)
        for i in range(8):
            t = math.tau * i / 8
            c, q = math.cos(t), math.sin(t)
            plume(k, (s * 0.80, 0.13 + c * 0.10, q * 0.10), (s * 1.10, 0.12 + c * 0.24, q * 0.24), 0.085, (WHITE, SKY, MINT), face=(-s * 0.5, c, q))
        k.on("Hand" + end)
        k.add(ball(p, (s * 1.10, 0.12, 0), (0.21, 0.19, 0.17)), SKIN, 0.03)
        for y, zz in ((0.05, -0.02), (0.0, -0.03), (-0.05, -0.02)):
            k.add(tube(p, [(s * 1.14, 0.12 + y, zz), (s * 1.25, 0.12 + y * 1.3, zz)], [0.038, 0.032]), SKIN, 0.015)
        k.add(tube(p, [(s * 1.07, 0.15, -0.06), (s * 1.13, 0.19, -0.13)], [0.038, 0.03]), SKIN, 0.015)

    for s, end in ((1, "R"), (-1, "L")):
        wing(k, s, end)

    k.on("Head")
    # 머리카락. 뿌리는 하늘색, 끝은 민트색이다.
    def hair(path, radii, tint=0.0):
        ends = smooth(path[0][1], path[-1][1], p[:, 1])[:, None]
        tone = rgb(SKY) * (1 - ends) + rgb(MINT) * ends
        d = tube(p, path, radii)
        strand = 0.010 * np.sin(np.arctan2(p[:, 2], p[:, 0]) * 26 + p[:, 1] * 3)
        k.add(d + strand, tone * (1 - tint) + rgb(WHITE) * tint, 0.035)

    cap = np.maximum(ball(p, (0, 1.10, 0.08), (1.50, 1.40, 1.42)), -ball(p, (0, 0.86, -0.72), (1.18, 1.14, 1.05)))
    k.add(cap + 0.012 * np.sin(np.arctan2(p[:, 0], p[:, 2] - 0.1) * 22), k.mix(0x59BDEB, 0x8BE3EA, 0.3), 0.03)
    for i, (x, low, bend) in enumerate(((-0.52, 1.10, -0.10), (0.52, 1.10, 0.10), (-0.33, 1.29, -0.10), (0.36, 1.28, 0.12), (-0.12, 1.33, -0.05), (0.13, 1.27, 0.09))):
        hair([(x * 0.25, 1.72, -0.22), (x * 0.8, 1.52, -0.56 + 0.35 * x * x), (x + bend, low, -0.63 + 0.62 * x * x)], [0.17, 0.15, 0.02], 0.06 * (i % 3))
    for s, end in ((1, "R"), (-1, "L")):
        k.limb("Head", "Lock" + end, "Curl" + end, soft=0.14)
        hair([(s * 0.55, 1.35, -0.18), (s * 0.70, 0.95, -0.18), (s * 0.72, 0.50, -0.20), (s * 0.90, 0.16, -0.16), (s * 1.10, 0.02, -0.22)], [0.13, 0.13, 0.115, 0.08, 0.018], 0.05)
    k.limb("Head", "Hair1", "Hair2", "Hair3", soft=0.2)
    for i, (x, far, low) in enumerate(((0.05, 1.22, -1.12), (-0.40, 1.14, -0.86), (0.40, 1.10, -0.92), (-0.72, 0.86, -0.46), (0.72, 0.84, -0.54))):
        hair([(x * 0.7, 1.35, 0.42), (x, 0.80, 0.68), (x * 1.15, 0.10, far * 0.86), (x * 0.95, (low + 0.1) / 2, far), (x * 1.75 + 0.1, low, far * 0.94 + 0.3)], [0.26, 0.25, 0.20, 0.14, 0.015], 0.05 * (i % 2))

    # 귀 자리의 깃과 정수리의 볏
    k.on("Head")
    for s in (-1, 1):
        for x, y, z, w in ((1.02, 1.62, 0.34, 0.12), (1.12, 1.34, 0.36, 0.125), (1.04, 1.06, 0.34, 0.11)):
            plume(k, (s * 0.62, 1.20, 0.02), (s * x, y, z), w, (WHITE, PALE, SKY), thick=0.04, face=(-s * 0.3, 0, 1))
        k.add(ball(p, (s * 0.69, 1.19, -0.03), (0.13, 0.16, 0.16)), CORAL, 0.02)
    k.on("Crest")
    for x, y, z, w in ((-0.30, 2.06, 0.20, 0.10), (0.32, 2.04, 0.20, 0.10), (0.03, 2.30, 0.12, 0.12)):
        plume(k, (x * 0.2, 1.62, -0.14), (x, y, z), w, (SKY, MINT, WHITE), thick=0.045, face=(0, -0.3, 1))
    # 이마의 새 부리 모양 장식
    k.on("Head")
    k.add(tube(p, [(0, 1.60, -0.50), (0, 1.48, -0.68), (0, 1.36, -0.76)], [0.10, 0.075, 0.018]), 0xF5B93C, 0.01)


# 눈알의 자리와 반지름.
EYE, EYE_WIDE = (0.275, 0.965, -0.315), 0.26


# 눈의 반너비, 눈 가운데에서 위아래 눈꺼풀까지의 높이, 바깥쪽 끝이 올라간 각도
OPEN, LIDS, SLANT = 0.205, (0.172, 0.118), 0.20


def lid(x, side):
    """눈 가운데서 옆으로 `x`인 곳의 눈꺼풀 높이. 위(1)는 크고 둥글게, 아래(-1)는 완만하게 휜다."""
    u = np.clip(x / OPEN, -1, 1)
    u = np.abs((u - 0.12) / (1 - 0.12 * u))
    return LIDS[0] * (1 - u**2.4) ** 0.72 if side > 0 else LIDS[1] * (1 - u**2.2)


def almond(x, y):
    """공주처럼 크고 둥근 눈의 윤곽. 오른눈을 앞에서 본 거리다."""
    x, y = x - 0.285, y - 0.955
    c, n = math.cos(SLANT), math.sin(SLANT)
    x, y = x * c + y * n, y * c - x * n
    out = []
    for side in (1, -1):
        steep = np.clip((lid(x + 0.002, side) - lid(x - 0.002, side)) / 0.004, -6, 6)
        out.append((y * side - lid(x, side)) / np.sqrt(1 + steep**2))
    past = np.abs(x) - OPEN
    return np.where(past > 0, np.hypot(past, y), np.maximum(*out))


# 턱 쪽으로 좁아지는 모양 둘, 턱을 앞으로 내미는 길이, 앞면의 통통함, 이마 아래의 길이, 얼굴의 반너비, 눈두덩을 잇는 넓이
JAW = 2.5, 1.5, 0.30, 2.8, 0.71, 0.57, 0.16


def egg(p):
    """두상에서 턱 끝까지 한 면으로 이어지는 얼굴. 볼이나 턱을 덧붙이면 그 사이가 패인다."""
    a, b, lean, full, long, wide, _ = JAW

    def inside(x, y, z):
        y = 1.12 - y
        under = y > 0
        s = np.abs(y) / np.where(under, long, 0.57)
        x, z = np.abs(x) / wide, (z - 0.03 + np.where(under, lean, 0) * s * s) / 0.59
        # 앞면만 넓적하게 해서 두 눈 아래가 꺼지지 않게 한다.
        m = 2 + (full - 2) * smooth(-0.10, 0.18, y) * smooth(0.0, -0.4, z)
        r = (x**m + np.abs(z) ** m + 1e-9) ** (1 / m)
        # 1/k 제곱을 해야 위아래가 만나는 높이에서 값이 튀지 않는다.
        k = np.where(under, b, 2.0)
        return (r**k + s ** np.where(under, a, 2.0)) ** (1 / k) - 1

    q, e = p.astype(np.float64).T, 1e-4
    steep = np.sqrt(sum((inside(*(q + d)) - inside(*(q - d))) ** 2 for d in np.eye(3)[:, :, None] * e)) / (2 * e)
    return (inside(*q) / np.maximum(steep, 0.8)).astype(np.float32)


def skin(k):
    """큰 두상이 작은 턱으로 좁아지는 얼굴의 바탕."""
    p = k.p
    k.on("Head")
    k.add(egg(p), SKIN, 0.03)
    k.add(tube(p, [(0, 0.62, 0.04), (0, 0.36, 0.02)], [0.12, 0.10]), SKIN, 0.03)
    for s in (-1, 1):
        # 눈두덩. 눈알보다 조금 큰 껍질이다.
        k.add(ball(p, (s * EYE[0], EYE[1], EYE[2]), EYE_WIDE * 2 + 0.045), SKIN, JAW[-1])
    # 낮은 콧대와 끝이 살짝 들린 작은 코
    k.add(tube(p, [(0, 0.96, -0.52), (0, 0.88, -0.545), (0, 0.825, -0.585)], [0.026, 0.024, 0.024]), SKIN, 0.10)
    k.add(ball(p, (0, 0.822, -0.602), (0.076, 0.062, 0.070)), SKIN, 0.035)
    for s in (-1, 1):
        k.add(ball(p, (s * 0.029, 0.808, -0.576), (0.044, 0.038, 0.052)), SKIN, 0.03)


DEPTHS = np.arange(-0.85, 0.0, 0.002, np.float32)


def on_skin(x, y, out=0.0):
    """앞에서 본 (x, y)의 살갗에서 `out`만큼 앞으로 나온 자리."""
    clay = Clay(np.stack([np.full_like(DEPTHS, x), np.full_like(DEPTHS, y), DEPTHS], 1))
    skin(clay)
    assert (clay.d < 0).any(), f"({x}, {y})에는 살갗이 없다"
    return (x, y, float(DEPTHS[np.argmax(clay.d < 0)]) - out)


def rim(u, side, out=0.0, lift=0.0):
    """위(1)나 아래(-1) 눈꺼풀 선 위의 자리. u는 안쪽 눈꼬리(-1)에서 바깥쪽(1)까지다."""
    x, y = OPEN * u, side * float(lid(OPEN * u, side)) + lift
    c, n = math.cos(SLANT), math.sin(SLANT)
    return on_skin(0.285 + x * c - y * n, 0.955 + x * n + y * c, out)


def face(k):
    """눈꺼풀이 감싼 눈구멍에 눈알이 들어앉고, 입술이 살갗 위에 얹힌다."""
    p = k.p
    skin(k)
    mid = np.linalg.norm((p - v(0, 0.81, -0.63)), axis=1)
    k.paint(0.30 * smooth(0.06, 0.01, mid), 0xFF9C98)
    for s in (-1, 1):
        k.paint(0.55 * smooth(0.15, 0.02, np.linalg.norm((p - v(*on_skin(s * 0.36, 0.745))) * v(1, 1.4, 1), axis=1)), 0xFF9C98)
    # 입술. 가운데가 도톰하고 끝이 살짝 올라간다.
    lip = 0xF7A9A0
    line = lambda spots, out: [on_skin(x, y, out) for x, y in spots]
    k.add(tube(p, line([(-0.085, 0.692), (-0.03, 0.690), (0, 0.685), (0.03, 0.690), (0.085, 0.692)], 0.0), [0.005, 0.014, 0.012, 0.014, 0.005]), lip, 0.012)
    k.add(tube(p, line([(-0.06, 0.674), (-0.022, 0.661), (0.022, 0.661), (0.06, 0.674)], 0.0), [0.006, 0.018, 0.018, 0.006]), lip, 0.012)
    for s in (-1, 1):
        # 눈꺼풀의 옅은 화장
        shade = almond(p[:, 0] * s, p[:, 1])
        k.paint(0.42 * smooth(0.075, 0.0, shade) * smooth(0.93, 1.02, p[:, 1]) * (p[:, 2] < -0.2), 0xC48FB4)
        # 눈구멍
        k.cut(np.maximum(almond(p[:, 0] * s, p[:, 1]), p[:, 2] + 0.30), 0xF3C4BA)


def cap(at, way, wide, rings, tint):
    """`at`이 가운데인 공의 겉에서 `way` 쪽을 덮는 둥근 조각. rings의 이웃한 두 값 사이마다 띠를 따로 만들어 색의 경계가 번지지 않는다. 값 대신 각도마다의 반지름을 주는 함수도 된다."""
    way = way / np.linalg.norm(way)
    right = np.cross(v(0, 1, 0), way)
    right /= np.linalg.norm(right)
    up = np.cross(way, right)
    around, points, out, colors, quads = 72, [], [], [], []
    turns = np.linspace(0, math.tau, around, endpoint=False)
    rings = [[r(t) if callable(r) else r for t in turns] for r in rings]
    for n, (a, b) in enumerate(zip(rings, rings[1:])):
        first, steps = len(points), 9
        for part in np.linspace(0, 1, steps):
            for t, near, far in zip(turns, a, b):
                r = near + (far - near) * part
                x, y = r * math.cos(t), r * math.sin(t)
                turn = math.hypot(x, y) / wide
                side = (right * math.cos(t) + up * math.sin(t)) * math.sin(turn)
                normal = way * math.cos(turn) + side
                points.append(v(*at) + normal * wide)
                out.append(normal)
                colors.append(tint(n, x, y))
        for i in range(steps - 1):
            for k in range(around):
                l = (k + 1) % around
                quads.append((first + i * around + k, first + i * around + l, first + (i + 1) * around + l, first + (i + 1) * around + k))
    return points, out, colors, quads


def oval(wide, high, tilt=0.0):
    return lambda t: 1 / math.hypot(math.cos(t - tilt) / wide, math.sin(t - tilt) / high)


def eyeball(s):
    """동공, 꽃잎 무늬, 홍채, 짙은 테, 흰자가 빈틈없이 맞물리고 반짝임만 위에 얹힌다."""
    at, way = (s * EYE[0], EYE[1], EYE[2]), v(s * 0.065, 0.065, -1)
    way /= np.linalg.norm(way)
    up = lambda a, b, y: float(smooth(a, b, np.float32(y)))

    def white(n, x, y):
        # 윗눈꺼풀이 드리운 그늘
        return rgb(0xFFFFFF) * (1 - up(0.03, 0.13, y)) + rgb(0xA9C6E2) * up(0.03, 0.13, y)

    def iris(n, x, y):
        deep, glow = up(-0.03, 0.11, y), up(-0.02, -0.12, y)
        color = rgb(0x16A6CC) * (1 - deep) + rgb(0x0C3F78) * deep
        color = color * (1 - glow) + rgb(0x7DFFE0) * glow
        # 아래에 고인 초승달 빛
        moon = up(0.024, 0.0, abs(math.hypot(x / 0.95, y) - 0.112)) * up(-0.035, -0.085, y)
        return color * (1 - 0.8 * moon) + rgb(0xE6FFF6) * 0.8 * moon

    def petals(n, x, y):
        t = up(0.07, -0.08, y)
        return rgb(0x1273AE) * (1 - t) + rgb(0x35D8DC) * t

    petal = lambda t: 0.078 + 0.024 * abs(math.cos(4 * t)) ** 0.7
    tints = [lambda *_: rgb(0x04142C), petals, iris, lambda *_: rgb(0x08294A), white]
    parts = [cap(at, way, EYE_WIDE, [0.0, oval(0.060, 0.070), petal, oval(0.139, 0.147), oval(0.149, 0.157), 0.40], lambda n, x, y: tints[n](n, x, y))]
    for x, y, a, b, tilt in ((-0.050, 0.052, 0.036, 0.047, -0.5), (0.052, -0.060, 0.021, 0.025, -0.5), (0.050, 0.046, 0.011, 0.011, 0)):
        parts.append(cap(at, way + v(x, y, 0) / EYE_WIDE, EYE_WIDE + 0.006, [0.0, oval(a, b, tilt)], lambda *_: rgb(0xFFFFFF)))
    return parts


def strand(path, radii, color, sides=10):
    """점들을 부드럽게 이은 끝이 뾰족한 가닥."""
    line = np.array([(*q, r) for q, r in zip(path, radii)], np.float32)
    for _ in range(2):
        a, b = line[:-1], line[1:]
        line = np.concatenate([line[:1], np.stack([a * 0.75 + b * 0.25, a * 0.25 + b * 0.75], 1).reshape(-1, 4), line[-1:]])
    points, out, quads = [], [], []
    for i, (*q, r) in enumerate(line):
        way = line[min(i + 1, len(line) - 1), :3] - line[max(i - 1, 0), :3]
        over = np.cross(way, v(0, 0, -1))
        over /= np.linalg.norm(over)
        front = np.cross(over, way / np.linalg.norm(way))
        for k in range(sides):
            normal = over * math.cos(math.tau * k / sides) + front * math.sin(math.tau * k / sides)
            points.append(v(*q) + normal * r)
            out.append(normal)
            if i:
                a, b = i * sides, (i - 1) * sides
                quads.append((b + k, b + (k + 1) % sides, a + (k + 1) % sides, a + k))
    return points, out, [rgb(color)] * len(points), quads


def lashes(s):
    """윗선은 바깥으로 갈수록 굵어져 위로 휘고, 그 끝에 긴 속눈썹이 모인다. 아래는 바깥쪽만 가늘게 두른다."""
    side = lambda path: [(x * s, y, z) for x, y, z in path]

    def beyond(u, x, y, out):
        """얼굴 옆선에 가까워지면 살갗을 따르지 않고 비스듬히 뒤로 뻗는다."""
        x, y = np.array(rim(u, 1)[:2]) + (x, y)
        flat = min(x, 0.47)
        return (x, y, on_skin(flat, y, out)[2] + (x - flat) * 0.9)

    turn = lambda a, b, n: np.sin(np.linspace(a, b, n) * math.pi / 2)
    # 눈꼬리까지 말려 내려가지 않고, 윗선이 휘던 방향 그대로 뻗어 나간다.
    main = [rim(u, 1, 0.012) for u in turn(-0.92, 0.50, 16)] + [beyond(1, x, y, 0.017) for x, y in ((-0.030, 0.062), (0.008, 0.044), (0.046, 0.052), (0.084, 0.080), (0.108, 0.114))]
    parts = [strand(side(main), [0.003, *np.linspace(0.007, 0.018, 15), 0.021, 0.021, 0.016, 0.009, 0.001], LASH)]
    # 윗선에서 눈꼬리까지는 가늘게 잇는다.
    parts.append(strand(side([rim(u, 1, 0.012) for u in turn(0.45, 1.0, 9)]), np.linspace(0.016, 0.005, 9), LASH))
    for u, x, y in ((0.60, 0.060, 0.058), (0.80, 0.078, 0.092)):
        path = [rim(u, 1, 0.012), beyond(u, x * 0.45, y * 0.25, 0.017), beyond(u, x * 0.82, y * 0.60, 0.019), beyond(u, x, y, 0.020)]
        parts.append(strand(side(path), [0.013, 0.011, 0.006, 0.001], LASH))
    parts.append(strand(side([rim(u, -1, 0.004) for u in np.linspace(0.25, 0.98, 9)]), np.linspace(0.001, 0.006, 9), 0x3B6F8E))
    return parts


def crease(s):
    """쌍꺼풀 선."""
    path = [rim(u, 1, 0.002, 0.040) for u in np.linspace(-0.62, 0.80, 13)]
    return strand([(x * s, y, z) for x, y, z in path], [0.001, *[0.005] * 11, 0.001], 0xC98A92)


def brow(s):
    """안쪽이 도톰하고 바깥으로 가늘어지는 아치."""
    path = [on_skin(x, y - 0.034, 0.030) for x, y in ((0.135, 1.238), (0.19, 1.256), (0.26, 1.270), (0.34, 1.266), (0.41, 1.242), (0.465, 1.206))]
    return strand([(x * s, y, z) for x, y, z in path], [0.005, 0.012, 0.014, 0.012, 0.008, 0.001], 0x4596BC)


def eyelid(s):
    """눈을 감은 자리의 눈꺼풀. 아래 가장자리가 속눈썹이고, 게임이 위로 돌려 눈을 뜬다."""
    up = math.radians(26)
    edge = EYE_WIDE * math.radians(66)
    return cap((s * EYE[0], EYE[1], EYE[2]), v(0, math.sin(up), -math.cos(up)), EYE_WIDE + 0.016, [0.0, edge - 0.024, edge], lambda n, *_: rgb(LASH if n else SKIN))


def smile():
    """두 입술 사이의 가는 선."""
    xs = np.linspace(-0.118, 0.118, 25)
    path = [v(*on_skin(x, 0.6775 + 2.1 * x * x, 0.0)) for x in xs]
    # 도톰한 입술보다 앞에 오게 한다.
    path = [q + v(0, 0, -0.012 * (1 - (x / 0.118) ** 2) - 0.002) for q, x in zip(path, xs)]
    return strand(path, 0.0085 * (1 - 0.75 * np.abs(xs / 0.118) ** 3), 0xB24C58)


out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("Palang", palang, (-3.0, -2.1, -1.0), (3.0, 2.6, 1.8), 0.024, 34000, BONES)
sculpt("PalangFace", face, (-0.8, 0.15, -0.8), (0.8, 1.8, 0.8), 0.010, 20000, BONES, face=((0, 0.95, -0.35), (1.3, 0.8, 0.8)), shine=0.25)
# 눈과 속눈썹은 게임이 그늘 없이 그리고, 눈꺼풀과 입은 살갗처럼 빛을 받는다.
detail("PalangEyes", [("Head", part) for s in (1, -1) for part in eyeball(s) + lashes(s)], BONES)
detail("PalangLids", [("LidR", eyelid(1)), ("LidL", eyelid(-1)), ("BrowR", brow(1)), ("BrowL", brow(-1)), *(("Head", part) for part in (crease(1), crease(-1), smile()))], BONES)
export(out)
if view:
    picture(view[0], {"Palang": (0, -0.2), "PalangFace": (0, -0.2), "PalangEyes": (0, -0.2), "PalangLids": (0, -0.2)}, (0.0, 0.5, 1.57, 3.14))
