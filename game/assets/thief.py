"""원소 도둑. 두 귀가 솟은 긴 두건을 쓴 검은 고양이다. 금실로 수놓은 어두운 망토를 두르고, 빛나는 글자를 새긴 긴 목도리를 끈다. 바닥은 -1.9다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/thief.py -- game/assets/thief.glb [posed]

옷을 짓는 도구는 `jekkak.py`의 것을 쓴다. 뼈대의 비율도 같은 공주 모형에서 왔다. `posed`를 붙이면 팔을 내린 미리보기 모형을 뽑는다.
좌표는 게임의 것(y 위, -z 앞)이고, 옷은 팔을 내린 자세로 지은 뒤 기본 자세로 되돌린다.
"""

import math
import os
import sys

import bpy
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
ARGS = sys.argv[sys.argv.index("--") + 1:]
sys.argv = sys.argv[:1]
import jekkak as j
from jekkak import Mesh, cloth, curve, rgb, slab, smooth, tube, turned, unit

# 공주의 비율(CREDITS.md)을 바닥 -1.9에 맞춰 1.3배로 키웠다.
SHOULDER, HIP, KNEE, ANKLE = 0.752, -0.067, -0.947, -1.673
ARM, ELBOW, WRIST = 0.30, 0.78, 1.26
FACE = np.array([0, 1.34, 0.0])
NIGHT, PLUM, GOLD, BRIGHT, WORN = 0x150D2A, 0x8A2450, 0xC89A4E, 0xEBCB8A, 0x6E4C24
PALE = 0x6E6690

ROBE = ["Robe" + n for n in ("F", "FR", "BR", "B", "BL", "FL")]
BONES = {
    "Hips": (None, (0, -0.05, 0)), "Spine": ("Hips", (0, 0.16, 0)), "Chest": ("Spine", (0, 0.42, 0)), "Head": ("Chest", (0, 1.04, 0)),
    "Hood1": ("Head", (0, 1.0, 0.34)), "Hood2": ("Hood1", (0, 0.55, 0.48)), "Pouch": ("Hips", (0.30, -0.02, -0.16)),
    "EyeR": ("Head", (0.115, 1.395, -0.24)), "EyeL": ("Head", (-0.115, 1.395, -0.24)),
}
TAIL = np.array([(0, -0.10, 0.22), (0.05, -0.42, 0.52), (0.02, -0.62, 0.95), (-0.10, -0.42, 1.36), (-0.12, 0.02, 1.52)])
for i in range(4):
    BONES[f"Tail{i + 1}"] = (f"Tail{i}" if i else "Hips", tuple(TAIL[i]))
BONES |= {"EarR": ("Head", (0.17, 1.90, 0.0)), "EarL": ("Head", (-0.17, 1.90, 0.0))}
for i, name in enumerate(ROBE):
    BONES[name] = ("Chest", (0.50 * math.sin(math.tau * i / 6), 0.66, -0.34 * math.cos(math.tau * i / 6)))
TRAIL = np.array([(0.10, 0.86, 0.50), (0.18, 0.34, 0.82), (0.12, -0.34, 1.00), (0.20, -0.98, 1.40), (0.44, -1.30, 2.02), (0.80, -1.18, 2.72), (1.10, -0.82, 3.30)])
for i in range(5):
    BONES[f"Scarf{i + 1}"] = (f"Scarf{i}" if i else "Chest", tuple(TRAIL[i]))
for name, turn in (("LashR", 1.75), ("LashB", math.pi), ("LashL", -1.75)):
    way = np.array([math.sin(turn), 0, -math.cos(turn)])
    host = {"LashR": "RobeBR", "LashB": "RobeB", "LashL": "RobeBL"}[name]
    BONES[name + "1"] = (host, tuple(way * [0.80, 0, 0.60] + [0, -0.36, 0]))
    BONES[name + "2"] = (name + "1", tuple(way * [0.98, 0, 0.86] + [0, -0.86, 0]))
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {
        "Arm" + end: ("Chest", (s * ARM, SHOULDER, 0)), "Fore" + end: ("Arm" + end, (s * ELBOW, SHOULDER, 0)), "Hand" + end: ("Fore" + end, (s * WRIST, SHOULDER, 0)),
        "Thigh" + end: ("Hips", (s * 0.165, HIP, 0)), "Shin" + end: ("Thigh" + end, (s * 0.175, KNEE, 0)), "Foot" + end: ("Shin" + end, (s * 0.18, ANKLE, 0.02)),
    }
j.BONES.clear()
j.BONES.update(BONES)
j.SHOULDER, j.ARM, j.ELBOW, j.WRIST = SHOULDER, ARM, ELBOW, WRIST
j.CUT = {1: (-56, 10, 16), -1: (56, -10, -16)}
j.CUTS = {s: j.cut(s) for s in j.CUT}


# ---- 자수 ----

def ink(color, mark, tone):
    mark = np.clip(mark, 0, 1)[..., None]
    return color * (1 - mark) + (np.array([tone >> 16, tone >> 8 & 255, tone & 255]) / 255) * mark


def line(d, w=0.0035):
    return smooth(w * 1.5, w * 0.7, np.abs(d))


def star(x, y, r):
    """네 끝이 뾰족한 별까지의 거리. 안쪽이 음수다."""
    return (np.sqrt(np.abs(x)) + np.sqrt(np.abs(y))) ** 2 - r


def mantle_cloth(u, v):
    """가로 네 번 되풀이한다. 세로는 목(0)에서 단(1)까지다. 단 둘레에 봉우리와 별, 구름 소용돌이를 수놓는다."""
    satin = 0.94 + 0.06 * np.sin((u * 96 + v * 30) * math.tau) * np.sin(v * 220 * math.tau)
    tint = lambda c: np.array([c >> 16, c >> 8 & 255, c & 255]) / 255
    color = (tint(0x43357C) * (1 - v[..., None]) + tint(0x2C2058) * v[..., None]) * satin[..., None]
    x = (u * 5) % 1 - 0.5
    y = (v - 0.60) / 0.40
    band = (y > 0).astype(float)
    color = ink(color, band * 0.90, 0x1A1034)
    for at in (0.0, 0.055, 0.985):
        color = ink(color, line(y - at, 0.011 if at < 0.9 else 0.02), GOLD)
    dots = np.hypot(((u * 40) % 1 - 0.5) * 0.35, (y - 0.0275) / 0.4 * 6) < 0.09
    color = ink(color, dots * 1.0, BRIGHT)
    # 봉우리 두 겹
    peak = np.abs(x) * 1.75
    for at, w in ((0.98, 0.022), (0.90, 0.010)):
        color = ink(color, line(y - (at - 0.42 * (1 - peak)), w) * (peak < 1) * (y > 0.08), GOLD)
    small = np.abs(((u * 5 + 0.5) % 1) - 0.5) * 3.4
    color = ink(color, line(y - (0.98 - 0.22 * (1 - small)), 0.014) * (small < 1), GOLD)
    # 별과, 별 사이를 말아 도는 구름
    color = ink(color, smooth(0.004, -0.004, star(x, (y - 0.31) * 0.62, 0.17)), BRIGHT)
    color = ink(color, smooth(0.004, -0.004, star(x, (y - 0.78) * 0.62, 0.075)), GOLD)
    z = (u * 5 + 0.5) % 1 - 0.5
    dx, dy = z, (y - 0.40) * 0.62
    r, a = np.hypot(dx, dy), np.arctan2(dy, dx)
    color = ink(color, line(((r - 0.028 * a / math.pi) * 1.0 + 0.028) % 0.056 - 0.028, 0.0085) * (r < 0.135), GOLD)
    # 위쪽 바탕을 세로로 가르는 가는 솔기
    seam = np.abs((u * 2 + 0.5) % 1 - 0.5)
    color = ink(color, line(seam, 0.006) * (v < 0.60) * (v > 0.12), GOLD)
    return color


def band_cloth(u, v):
    """목도리. 가로가 폭, 세로가 길이(반 미터마다 되풀이)다. 계단무늬 테두리 안에 글자가 앉을 어두운 칸이 있다."""
    twill = 0.93 + 0.07 * np.sign(np.sin((u * 60 + v * 60) * math.tau))
    color = np.array([0.46, 0.11, 0.27]) * twill[..., None]
    x, y = np.abs(u - 0.5) * 2, v
    steps = np.floor(np.abs(y - 0.5) * 2 * 9) / 9
    cell = (x < 0.80 - 0.62 * np.clip(steps - 0.42, 0, 1) * 1.7).astype(float)
    color = ink(color, 1 - cell, GOLD)
    inner = (x < 0.70 - 0.62 * np.clip(np.floor(np.abs(y - 0.5) * 2 * 9 + 0.6) / 9 - 0.42, 0, 1) * 1.7).astype(float)
    color = ink(color, cell * 0.35, 0x3E1234)
    color = ink(color, inner * 0.88, 0x1C0C2A)
    color = ink(color, (np.abs(x - 0.95) < 0.022) * 1.0, WORN)
    return color


# ---- 몸의 단면 ----

def oval(turn, wide, fore, back, y, n=2.2):
    s, c = math.sin(turn), math.cos(turn)
    d = fore if c > 0 else back
    return np.array([wide * math.copysign(abs(s) ** (2 / n), s), y, -d * math.copysign(abs(c) ** (2 / n), c)])


BODY = ([-0.62, -0.34, -0.10, 0.10, 0.24, 0.45, 0.66, 0.80, 0.92, 1.05], [0.44, 0.375, 0.325, 0.265, 0.240, 0.285, 0.310, 0.270, 0.120, 0.095],
        [0.36, 0.300, 0.250, 0.200, 0.180, 0.215, 0.205, 0.170, 0.105, 0.095], [0.42, 0.340, 0.280, 0.205, 0.175, 0.200, 0.200, 0.170, 0.110, 0.095])


def body(turn, y, out=0.0):
    wide, fore, back = (float(curve(y, BODY[0], row)) + out for row in BODY[1:])
    return oval(turn, wide, fore, back, y)


def body_hold(p):
    y = p[:, 1]
    chest, spine = smooth(0.30, 0.54, y), smooth(0.02, 0.26, y)
    return {"Hips": 1 - spine, "Spine": spine * (1 - chest), "Chest": chest}


def tunic_hold(p):
    """허리 아래 자락은 허벅지에 얹힌다."""
    hold = body_hold(p)
    low = 0.62 * smooth(-0.10, -0.55, p[:, 1])
    right = smooth(-0.10, 0.10, p[:, 0])
    hold["Hips"] = hold["Hips"] * (1 - low)
    return hold | {"ThighR": low * right, "ThighL": low * (1 - right)}


# 망토의 옆모습: 높이, 옆 반지름, 앞 반지름, 뒤 반지름
DRAPE = np.array([(1.00, 0.190, 0.185, 0.205), (0.93, 0.300, 0.250, 0.285), (0.85, 0.440, 0.310, 0.350), (0.74, 0.560, 0.360, 0.405), (0.55, 0.660, 0.415, 0.460), (0.20, 0.780, 0.500, 0.555), (-0.20, 0.900, 0.590, 0.670), (-0.75, 1.060, 0.700, 0.820)])


def hem(turn):
    """망토의 단. 두 옆이 길게 늘어지고 앞과 뒤 가운데가 짧다."""
    side = abs(math.sin(turn)) ** 1.6
    front = max(math.cos(turn), 0)
    return -0.14 - 0.46 * side + 0.12 * front ** 2 - 0.035 * math.cos(turn * 7 + 0.6)


def drape(turn, v, out=0.0):
    """망토의 한 점. v는 목(0)에서 단(1)까지다. 단으로 갈수록 깊은 주름이 잡힌다."""
    y = 1.0 + (hem(turn) - 1.0) * (0.42 * v + 0.58 * v**1.5)
    k = [float(curve(-y, -DRAPE[:, 0], DRAPE[:, i])) for i in (1, 2, 3)]
    deep = float(smooth(0.22, 0.95, v))
    fold = deep * (0.085 * math.cos(turn * 11 + 0.7 * math.sin(turn * 3)) + 0.036 * math.sin(turn * 5 + 1.0))
    p = oval(turn, k[0] + fold + out, k[1] + fold * 0.8 + out, k[2] + fold + out, y)
    # 앞은 가운데가 살짝 벌어져 속옷이 보인다.
    return p


def robe_hold(p):
    """어깨 아래의 망토는 둘레의 여섯 뼈를 나눠 따르고, 옆자락은 팔을 들면 함께 들린다."""
    x, y, z = p.T
    hang = smooth(0.80, 0.30, y)
    at = (np.arctan2(x / 1.45, -z) / math.tau * 6) % 6
    low = np.floor(at).astype(int)
    f = smooth(0, 1, at - low)
    hold = {name: np.zeros(len(p)) for name in ROBE}
    for i, name in enumerate(ROBE):
        hold[name] = hang * ((low == i) * (1 - f) + ((low + 1) % 6 == i) * f)
    lift = 0.62 * smooth(0.20, 0.52, np.abs(x)) * smooth(0.95, 0.70, y)
    hold = {k: w * (1 - lift) for k, w in hold.items()}
    hold["Chest"] = (1 - hang) * (1 - lift)
    return hold | {"ArmR": lift * (x > 0), "ArmL": lift * (x < 0)}


def mantle(m, silk):
    turns, rows = np.linspace(-math.pi, math.pi, 193), np.linspace(0, 1, 40)
    split = 0.09
    keep = [t for t in turns if abs(t) >= split]
    keep = [-math.pi] + keep[1:-1] + [math.pi]
    # 앞섶을 튼다: 앞(0)에서 갈라 한 바퀴 돈다.
    around = sorted([t if t >= 0 else t + math.tau for t in keep])
    edge = lambda t, v: t + (0.05 * v if t < 1 else -0.05 * v if t > math.tau - 1 else 0) * float(smooth(0.8, 0.09, min(t, math.tau - t)))
    for out, inside in ((0.0, False), (-0.018, True)):
        points = [[drape(edge(t, v), v, out) for t in around] for v in rows]
        tones = np.array([rgb(NIGHT) * 1.4 if inside else np.ones(3) for v in rows for _ in around])
        uv = [(t / math.tau * 4, v) for v in rows for t in around]
        m.grid(points, tones, cloth=None if inside else silk, uv=uv, bone=robe_hold, way=-1 if inside else 1)
    # 단과 앞섶을 두르는 금빛 가선
    rim = [drape(edge(t, 1), 1.0) for t in around]
    tube(m, rim, [0.013] * len(rim), GOLD, count=8, bone=robe_hold)
    for t in (around[0], around[-1]):
        side = [drape(edge(t, v), v, 0.004) for v in np.linspace(0.12, 1, 40)]
        tube(m, side, [0.011] * 40, GOLD, count=8, bone=robe_hold)


# ---- 두건 ----

RIDGE, COLLAR = 1.98, 0.78
# 높이, 옆, 앞, 뒤
COWL = np.array([(1.98, 0.165, 0.0, 0.0), (1.92, 0.215, 0.085, 0.110), (1.80, 0.272, 0.200, 0.240), (1.62, 0.326, 0.300, 0.340), (1.40, 0.352, 0.335, 0.375), (1.18, 0.338, 0.310, 0.372), (1.02, 0.338, 0.285, 0.372), (0.90, 0.420, 0.315, 0.395), (0.78, 0.560, 0.385, 0.435)])


def mouth(y):
    """얼굴을 내놓은 구멍의 반각."""
    return 0.98 * float(smooth(1.72, 1.44, y) * smooth(0.98, 1.20, y)) ** 0.5


def cowl(turn, y, out=0.0):
    k = [float(curve(-y, -COWL[:, 0], COWL[:, i])) for i in (1, 2, 3)]
    p = oval(turn, k[0] + out, k[1] + out * 0.9, k[2] + out, y, 2.1)
    # 두 귀. 꼭대기의 양 끝이 뿔처럼 솟는다.
    near = float(smooth(1.62, 2.0, y))
    horn = abs(math.sin(turn)) ** 5 * near**2.2
    p[1] += 0.21 * horn
    p[0] += math.copysign(0.050, p[0]) * horn
    # 볼과 정수리의 접힌 결
    ply = 0.014 * math.sin(turn * 6 + (2.0 - y) * 6) * float(smooth(1.95, 1.7, y)) * float(smooth(0.9, 1.5, abs(turn)))
    p[0] += ply * math.sin(turn)
    p[2] -= ply * math.cos(turn)
    # 뒤로 늘어진 천의 주름
    slack = float(smooth(1.5, 0.9, y)) * max(-math.cos(turn), 0)
    p[2] += slack * 0.030 * math.sin(turn * 9 + y * 5)
    return p


def back_hem(turn):
    """두건의 단. 뒤는 등 한가운데까지 뾰족하게 내려온다."""
    b = abs(turn) / math.pi
    return COLLAR - 0.98 * float(smooth(0.36, 1.0, b)) ** 1.25


def hood_at(turn, y):
    if y >= COLLAR + 0.06:
        return cowl(turn, y)
    # 어깨 아래는 망토의 등판 위에 얹힌다.
    k = [float(curve(-y, -DRAPE[:, 0], DRAPE[:, i])) for i in (1, 2, 3)]
    lay = oval(turn, k[0] + 0.05, k[1] + 0.05, k[2] + 0.075, y)
    f = float(smooth(COLLAR + 0.06, COLLAR - 0.14, y))
    lay[2] += 0.018 * math.sin(turn * 8) * f
    return cowl(turn, max(y, COLLAR)) * [1, 0, 1] * (1 - f) + lay * [1, 0, 1] * f + np.array([0, y, 0])


def hood_hold(p):
    x, y, z = p.T
    fall = smooth(1.12, 0.72, y)
    back = smooth(-0.05, 0.22, z)
    tip = smooth(0.70, 0.35, y) * back
    collar = fall * (1 - back)
    ear = smooth(1.90, 2.04, y)
    return {"Head": (1 - fall) * (1 - ear), "EarR": ear * (x > 0), "EarL": ear * (x <= 0), "Chest": collar, "Hood1": fall * back * (1 - tip), "Hood2": fall * back * tip}


def hood(m, short=False):
    """short이면 목 위만 짓는다. 벗겨져 날아가는 두건이다."""
    hem = (lambda t: 0.93) if short else back_hem
    rows = np.linspace(0, 1, 60)
    f = np.linspace(0, 1, 81)
    top, low = rgb(0x35296A), rgb(0x4A3A88)
    for out, inside in ((0.0, False), (0.016, True)):
        points, tones = [], []
        for u in rows:
            row = []
            for k in f:
                # 앞 가운데에서 갈라 뒤로 한 바퀴 돈다. 얼굴이 있는 높이에서는 그만큼 벌린다.
                y = RIDGE + (COLLAR - RIDGE) * u
                gap = mouth(y)
                t = gap + (math.tau - 2 * gap) * k
                t = t if t <= math.pi else t - math.tau
                y = RIDGE + (hem(t) - RIDGE) * u
                if inside:
                    p = hood_at(t, y)
                    p = p - unit(p - np.array([0, min(y, 1.7), 0.0])) * out
                else:
                    p = hood_at(t, y)
                row.append(p)
                shine = 0.5 + 0.5 * math.sin(t * 5 + u * 7)
                tones.append(rgb(0x120B2C) if inside else (top * (1 - u) + low * u) * (0.86 + 0.20 * shine))
            points.append(row)
        points = np.array(points)
        m.grid(points, np.array(tones), bone=hood_hold, way=-1 if inside else 1)
        if not inside:
            shape = points
    # 얼굴 구멍과 단을 두르는 금빛 가선
    ring = [i for i, u in enumerate(rows) if mouth(RIDGE + (COLLAR - RIDGE) * u) > 0.02]
    loop = np.concatenate([shape[ring, 0], shape[ring[::-1], -1]])
    loop = np.concatenate([loop, loop[:1]])
    tube(m, loop, [0.024] * len(loop), GOLD, count=10, up=(0, 0, 1), bone=hood_hold, caps=False)
    tube(m, shape[-1], [0.015] * len(f), GOLD, count=8, bone=hood_hold)
    # 귀 끝에 씌운 금
    for s in (1, -1):
        tip = cowl(s * math.pi / 2, RIDGE)
        tube(m, [tip - [s * 0.030, 0.085, 0], tip - [s * 0.012, 0.035, 0], tip + [s * 0.006, 0.020, 0]], [0.036, 0.022, 0.004], BRIGHT, count=10, squash=(1.0, 0.8), up=(0, 0, 1), bone="Ear" + ("R" if s > 0 else "L"))
    # 이마에 드리운 표식
    at = cowl(0.0, 1.80) + [0, 0, -0.012]
    turned(m, [(0.050, 0.02), (0.050, -0.008), (0.030, -0.022), (0.0, -0.026)], at, [GOLD, GOLD, BRIGHT, BRIGHT], count=4, bone="Head", flip=True)
    if short:
        return
    # 뒤끝의 둥근 표식
    at = hood_at(math.pi, back_hem(math.pi) + 0.20)
    turned(m, [(0.0, 0.026), (0.060, 0.022), (0.066, 0.016), (0.080, 0.016), (0.080, 0.0)], at, [BRIGHT, BRIGHT, WORN, GOLD, GOLD], count=32, bone="Hood2")


# ---- 검은 고양이의 얼굴 ----

SKULL, LOOK = np.array([0, 1.375, 0.0]), (0.415, 0.075)
FUR, SHEEN = 0x15121E, 0x6A6290


def cat(az, el, out=0.0):
    """얼굴의 한 점. az는 앞에서 +x쪽으로, el은 위로 돈 각도다."""
    near = lambda a, e, wa, we: math.exp(-((az - a) / wa) ** 2 - ((el - e) / we) ** 2)
    r = 1.0 + out / 0.28
    # 주둥이, 수염 자리 둘, 콧등, 볼, 눈두덩, 턱
    r += 0.13 * near(0, -0.34, 0.34, 0.26) + 0.085 * (near(0.15, -0.36, 0.15, 0.15) + near(-0.15, -0.36, 0.15, 0.15)) + 0.05 * near(0, -0.02, 0.13, 0.30)
    r += 0.09 * (near(0.95, -0.25, 0.32, 0.36) + near(-0.95, -0.25, 0.32, 0.36))
    r -= 0.045 * (near(LOOK[0], LOOK[1], 0.26, 0.20) + near(-LOOK[0], LOOK[1], 0.26, 0.20))
    r += 0.035 * (near(LOOK[0], 0.38, 0.30, 0.12) + near(-LOOK[0], 0.38, 0.30, 0.12)) + 0.05 * near(0, -0.72, 0.20, 0.14)
    way = np.array([0.305 * math.cos(el) * math.sin(az), 0.285 * math.sin(el), -0.265 * math.cos(el) * math.cos(az)])
    return SKULL + way * r


def fur_cloth(u, v):
    """코에서 바깥으로 흐르는 검은 털. 콧등과 볼에 보랏빛 윤이 돈다."""
    az, el = (u - 0.5) * math.tau, (v - 0.5) * math.pi
    way, far = np.arctan2(el + 0.2, az), np.hypot(az, el + 0.2)
    dice = np.random.default_rng(8).random((512, 64))
    glow = np.zeros_like(u)
    for many, long, much in ((150, 5.0, 0.55), (260, 9.0, 0.45)):
        lane = (way / math.tau + 0.5) * many + 0.35 * np.sin(far * 9)
        i = np.floor(lane).astype(int) % 512
        step = far * long + dice[i, 63] * 7
        k = np.floor(step).astype(int) % 63
        glow += much * dice[i, k] * (1 - np.abs(lane % 1 - 0.5) * 1.7) * (1 - 0.8 * (step % 1))
    glow *= 0.45 + 0.75 * smooth(-0.7, 0.9, el) + 0.6 * smooth(0.30, 0.05, np.abs(az)) * smooth(-0.35, 0.1, el)
    # 눈가는 검게 비운다
    eye = np.hypot((np.abs(az) - LOOK[0]) / 0.36, (el - LOOK[1]) / 0.30)
    glow *= smooth(0.85, 1.35, eye)
    glow = np.clip(glow, 0, 1)[..., None]
    tint = lambda c: np.array([c >> 16, c >> 8 & 255, c & 255]) / 255
    return tint(FUR) * (1 - glow) + tint(SHEEN) * glow


def face(m, fur):
    a, b = np.linspace(-math.pi, math.pi, 81), np.linspace(-1.45, 1.5, 41)
    m.grid([[cat(t, e) for t in a] for e in b], 0xFFFFFF, cloth=fur, uv=[(t / math.tau + 0.5, e / math.pi + 0.5) for e in b for t in a], bone="Head", way=1)
    # 코와 입
    nose = lambda x, y: cat(x, y, 0.010)
    m.grid([[nose(x * w, y) + [0, 0, -0.010 * (1 - x * x)] for x in np.linspace(-1, 1, 7)] for y, w in ((-0.165, 0.055), (-0.185, 0.082), (-0.215, 0.066), (-0.250, 0.020), (-0.262, 0.004))], np.repeat([rgb(c) for c in (0x6A3E4E, 0x9A5E6E, 0x8A5060, 0x5A3040, 0x3A2030)], 7, 0), bone="Head")
    line = [cat(0, y, 0.004) for y in np.linspace(-0.26, -0.40, 5)]
    tube(m, line, [0.0045] * 5, 0x050308, count=6, up=(0, 0, 1), bone="Head")
    for s in (1, -1):
        tube(m, [cat(s * 0.26 * u, -0.40 - 0.075 * math.sin(math.pi * u * 0.85), 0.004) for u in np.linspace(0, 1, 12)], [0.0045] * 11 + [0.002], 0x050308, count=6, bone="Head")
        # 작은 송곳니와 수염
        tooth = cat(s * 0.105, -0.462, 0.003)
        tube(m, [tooth + [0, 0.008, 0], tooth + [0, -0.012, -0.002], tooth + [0, -0.030, 0.0]], [0.0085, 0.007, 0.001], 0xF4EEDF, count=7, up=(0, 0, 1), bone="Head")
        for k, (e, up) in enumerate(((-0.27, 0.10), (-0.35, -0.02), (-0.43, -0.15))):
            root = cat(s * (0.25 + 0.02 * k), e, -0.004)
            way = unit(np.array([s * 0.86, up, -0.46]))
            tube(m, [root + way * 0.34 * u + np.array([0, -0.055, 0.10]) * u * u for u in np.linspace(0, 1, 9)], np.linspace(0.0038, 0.0009, 9), 0xD8D2E4, count=5, bone="Head")


def eyes():
    """빛나는 고양이 눈. 뼈의 세로 크기로 감고, 게임이 원소의 색을 곱한다."""
    m = Mesh("ThiefEyes")
    for s, end in ((1, "R"), (-1, "L")):
        def put(x, y, out):
            # 바깥 끝이 치켜 올라간 아몬드 모양
            return cat(s * (LOOK[0] + 0.245 * x), LOOK[1] + 0.200 * y + 0.055 * x, out)
        for size, slit, tones, out in ((1.0, 1.0, (0xFFF0A0, 0xF0A020, 0x8A3E08), 0.012), (0.86, 0.155, (0x07040A, 0x07040A, 0x07040A), 0.024)):
            rows, color = [], []
            for f in np.linspace(0, 1, 7):
                for t in np.linspace(0, math.tau, 37):
                    x, y = math.cos(t), math.sin(t)
                    if slit == 1.0:
                        y *= 1 - 0.45 * abs(x) ** 2.2
                    rows.append(put(x * f * size * slit, y * f * size * (0.94 if slit < 1 else 1), out + 0.016 * (1 - f * f)))
                    color.append(rgb(tones[0]) * max(1 - 2 * f, 0) + rgb(tones[1]) * (1 - abs(2 * f - 1)) + rgb(tones[2]) * max(2 * f - 1, 0))
            m.grid(np.array(rows).reshape(7, 37, 3), np.array(color), bone="Eye" + end, flip=s > 0)
        # 눈빛
        for x, y, r in ((-0.30, 0.38, 0.17), (0.28, -0.36, 0.09)):
            x *= s
            m.grid([[put(x + r * 0.8 * f * math.cos(t), y + r * f * math.sin(t), 0.046) for t in np.linspace(0, math.tau, 17)] for f in (0, 1)], 0xFFFFFF, bone="Eye" + end, flip=s > 0)
    return m


# ---- 몸 ----

def tunic(m):
    a = np.linspace(-math.pi, math.pi, 61)
    ys = np.linspace(1.04, -0.60, 46)
    low = lambda t: -0.52 - 0.10 * abs(math.sin(t * 1.5)) - 0.03 * math.cos(t * 6)
    points, tones = [], []
    for u in np.linspace(0, 1, 46):
        for t in a:
            y = 1.04 + (low(t) - 1.04) * u
            fold = 0.022 * math.cos(t * 10) * float(smooth(0.0, -0.45, y))
            points.append(body(t, y, fold))
            shine = 0.94 + 0.06 * math.cos(t * 10)
            tones.append((rgb(PALE) * (1 - u) + rgb(0x4C4474) * u) * shine if y - low(t) > 0.035 else rgb(GOLD))
    m.grid(np.array(points).reshape(46, 61, 3), np.array(tones), bone=tunic_hold, way=1)
    m.grid([[body(t, 1.04 + (low(t) - 1.04) * u, 0.022 * math.cos(t * 10) * float(smooth(0.0, -0.45, 1.04 + (low(t) - 1.04) * u)) - 0.014) for t in a] for u in np.linspace(0.62, 1, 10)], NIGHT, bone=tunic_hold, way=-1)
    # 허리띠 두 겹과 금 고리
    for y, h, tone, out in ((0.215, 0.085, 0x20153E, 0.012), (0.235, 0.030, PLUM, 0.024)):
        m.grid([[body(t, y + dy, out + o) + [0, 0.02 * math.sin(t), 0] for t in a] for dy, o in ((h, -0.012), (h * 0.8, 0), (-h * 0.8, 0), (-h, -0.012))], tone, bone=body_hold, way=1)
    at = body(0.0, 0.235, 0.030)
    turned(m, [(0.040, 0.0), (0.040, -0.014), (0.062, -0.018), (0.070, -0.010), (0.070, 0.004)], at, [WORN, GOLD, BRIGHT, GOLD, WORN], count=28, bone="Spine", flip=True)


def legs(m):
    a = np.linspace(0, math.tau, 33)
    ys = np.linspace(HIP + 0.10, ANKLE + 0.10, 50)
    for s, end in ((1, "R"), (-1, "L")):
        def hold(p, end=end):
            y = p[:, 1]
            hip, knee, ankle = smooth(HIP + 0.08, HIP - 0.18, y), smooth(KNEE + 0.14, KNEE - 0.14, y), smooth(ANKLE + 0.12, ANKLE - 0.02, y)
            return {"Hips": 1 - hip, "Thigh" + end: hip * (1 - knee), "Shin" + end: knee * (1 - ankle), "Foot" + end: ankle}

        points, tones = [], []
        for y in ys:
            r = float(curve(-y, [0.0, 0.25, 0.60, 0.947, 1.20, 1.45, 1.60], [0.165, 0.170, 0.150, 0.122, 0.120, 0.085, 0.080]))
            for t in a:
                sag = 0.012 * math.sin((y + 1.6) * 24 + 1.7 * math.cos(t + s)) * float(smooth(-0.8, -1.4, y))
                points.append((s * (0.165 + 0.012 * float(smooth(-0.2, -1.2, y))) + (r + sag) * math.sin(t), y, (r * 1.05 + sag) * math.cos(t) - 0.02 * float(smooth(-0.6, -0.95, y) * smooth(-1.25, -0.95, y))))
                tones.append(rgb(0x4E4672) * (1 - 0.35 * float(smooth(-0.9, -1.6, y))))
        m.grid(np.array(points).reshape(50, 33, 3), np.array(tones), bone=hold)
        # 앞코가 들린 무른 가죽신. 발목을 띠로 감았다.
        cx = s * 0.18
        stops = [0.130, 0.128, 0.11, 0.05, -0.03, -0.12, -0.21, -0.30, -0.37, -0.42, -0.445]
        wide = [0.0, 0.045, 0.076, 0.094, 0.090, 0.095, 0.098, 0.082, 0.056, 0.030, 0.0]
        high = [0.0, 0.10, 0.16, 0.215, 0.205, 0.150, 0.115, 0.095, 0.075, 0.055, 0.0]
        lift = [0, 0, 0, 0, 0, 0, 0.0, 0.012, 0.045, 0.095, 0.135]
        q = np.linspace(0, len(stops) - 1, 44)
        points, tones = [], []
        for i in q:
            z, w, h, up = (float(np.interp(i, range(len(stops)), k)) for k in (stops, wide, high, lift))
            for t in np.linspace(0, math.tau, 25):
                y = math.sin(t)
                points.append((cx + math.cos(t) * w - s * 0.05 * min(z, 0), -1.89 + up + (h * y**0.8 if y > 0 else 0.02 * y * (w > 0)), z))
                tones.append(rgb(0x1B1230) if y > -0.1 else rgb(WORN))
        m.grid(np.array(points).reshape(44, 25, 3), np.array(tones), bone="Foot" + end)
        shaft = [(0.108, -1.735), (0.112, -1.60), (0.122, -1.47), (0.130, -1.42), (0.124, -1.405)]
        turned(m, shaft, np.array([cx, 0, 0.0]), [0x1B1230, 0x1B1230, 0x241840, GOLD, GOLD], axis="y", count=32, bone=hold)
        for y in (-1.66, -1.56):
            tube(m, [np.array([cx + 0.118 * math.sin(t), y + 0.03 * math.cos(t * 1.0), 0.118 * math.cos(t)]) for t in np.linspace(0, math.tau, 25)], [0.012] * 25, PLUM, count=6, bone=hold, caps=False)


def arms(m):
    """손목으로 갈수록 넓어지는 소매. 재단한 자세로 짓는다."""
    a = np.linspace(0, math.tau, 41)
    last = WRIST - 0.05
    for s, end in ((1, "R"), (-1, "L")):
        xs = np.linspace(0.20, last, 46)
        hold = lambda q, end=end: {"Chest": 1 - smooth(0.20, 0.36, q), "Arm" + end: smooth(0.20, 0.36, q) * (1 - smooth(ELBOW - 0.13, ELBOW + 0.13, q)), "Fore" + end: smooth(ELBOW - 0.13, ELBOW + 0.13, q)}
        r = lambda x: float(curve(x, [0.20, 0.36, 0.60, ELBOW, 1.0, last], [0.120, 0.130, 0.112, 0.105, 0.128, 0.190]))
        wave = lambda x, t: 0.016 * math.cos(t * 7) * float(smooth(0.85, last, x))
        hang = lambda x, t: 0.07 * max(-math.cos(t), 0) * float(smooth(0.9, last, x))
        rows = [[j.tunnel(s, x, t, r(x) + wave(x, t) + hang(x, t))[0] for t in a] for x in xs]
        tones = [(rgb(PALE) * 0.98 if x < last - 0.10 else rgb(GOLD) if x > last - 0.028 or abs(x - last + 0.085) < 0.012 else rgb(0x20153E)) for x in xs for _ in a]
        m.grid(rows, np.array(tones), bone=lambda p: hold(np.repeat(xs, 41)), flip=s > 0)
        ins = np.array([last, last - 0.10, last - 0.25])
        m.grid([[j.tunnel(s, x, t, (r(x) + wave(x, t) + hang(x, t) - 0.012) * k)[0] for t in a] for x, k in zip(ins, (1, 0.9, 0.55))], NIGHT, bone=lambda p: hold(np.repeat(ins, 41)), flip=s > 0)


def hands():
    """손등에 금장식이 있는 검은 장갑. 관을 이어 붙인 뒤 한 겹으로 녹인다."""
    out = []
    for s, end in ((1, "R"), (-1, "L")):
        m = Mesh("Hand" + end)
        at = lambda x, y, z: (s * (WRIST + x * 1.22), SHOULDER + y * 1.22, z * 1.22)
        tube(m, [at(-0.16, 0, 0), at(-0.03, 0, 0), at(0.04, 0, 0)], [0.070, 0.066, 0.080], squash=(1.05, 0.8))
        tube(m, [at(0.03, 0, 0), at(0.17, -0.004, 0)], [0.096, 0.100], squash=(1.0, 0.50))
        for z, far in ((-0.066, 0.165), (-0.022, 0.195), (0.022, 0.182), (0.063, 0.145)):
            tube(m, [at(0.17, 0, z), at(0.17 + far * 0.45, -0.010, z * 1.15), at(0.17 + far * 0.8, -0.040, z * 1.20), at(0.17 + far, -0.078, z * 1.18)], [0.036, 0.034, 0.030, 0.020], count=10)
        tube(m, [at(0.06, -0.01, -0.06), at(0.14, -0.03, -0.125), at(0.21, -0.055, -0.150)], [0.041, 0.036, 0.026], count=10)
        thing = m.thing(bones=False)
        bpy.context.view_layer.objects.active = thing
        thing.modifiers.new("one", "REMESH").voxel_size = 0.010
        soft = thing.modifiers.new("soft", "SMOOTH")
        soft.factor, soft.iterations = 0.5, 4
        thing.modifiers.new("fewer", "DECIMATE").ratio = 0.25
        mesh = bpy.data.meshes.new_from_object(thing.evaluated_get(bpy.context.evaluated_depsgraph_get()))
        bpy.data.objects.remove(thing)
        mesh.validate()
        out.append((np.array([(v.co.x, v.co.z, -v.co.y) for v in mesh.vertices]), [list(f.vertices) for f in mesh.polygons], "Hand" + end))
    return out


# ---- 띠와 목도리 ----

def strip(m, path, wide, face, colors, cloth=None, repeat=0.5, bone="Chest", back=None):
    """path를 따라가는 얇은 천. face는 폭이 향할 쪽이고, colors는 폭을 따라 칠할 색이다. 앞뒤 두 겹이다."""
    path = np.array(path, float)
    way = np.gradient(path, axis=0)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    long = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    across = np.linspace(-1, 1, len(colors))
    sides = []
    side = np.array(face, float)
    for w in way:
        side = unit(side - w * (side @ w))
        sides.append(side)
    out = np.cross(way, sides)
    for sign in (1, -1):
        rows = [[p + s * w * c + n * 0.0035 * sign for c in across] for p, s, w, n in zip(path, sides, wide, out)]
        m.grid(rows, np.tile([rgb(c) for c in colors], (len(path), 1)) if back is None or sign > 0 else np.tile([rgb(back)] * len(colors), (len(path), 1)), cloth=cloth,
               uv=[(c * 0.5 + 0.5, l / repeat) for l in long for c in across], bone=bone, flip=sign > 0)
        m.starts[-1] = (m.starts[-1][0], 0)
        m.fixed.append(len(m.starts) - 1)
    return path, np.array(sides), out, long


def spline(points, count):
    points = np.array(points, float)
    t = np.linspace(0, len(points) - 1, count)
    return np.stack([curve(t, range(len(points)), points[:, k]) for k in range(3)], 1)


def chain_hold(root, bones, joints):
    """긴 천이 마디를 차례로 따른다. root는 첫 마디 앞의 무게다."""
    joints = np.array(joints, float)
    long = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(joints, axis=0), axis=1))])

    def hold(p):
        # 가장 가까운 마디 위의 길이
        best, at = np.full(len(p), 1e9), np.zeros(len(p))
        for a, b, l in zip(joints, joints[1:], long):
            t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
            d = np.linalg.norm(p - a - t[:, None] * (b - a), axis=1)
            at = np.where(d < best, l + t * np.linalg.norm(b - a), at)
            best = np.minimum(best, d)
        steps = [smooth(l - 0.16, l + 0.16, at) for l in long[:len(bones)]]
        weights = {root: 1 - steps[0]}
        for i, bone in enumerate(bones):
            weights[bone] = steps[i] * (1 - (steps[i + 1] if i + 1 < len(bones) else 0))
        return weights
    return hold


def lashes(m):
    """망토 단에 달려 바람에 날리는 가는 띠들."""
    rng = np.random.default_rng(5)
    for name, middle in (("LashR", 1.75), ("LashB", math.pi), ("LashL", -1.75)):
        joints = [BONES[name + "1"][1], BONES[name + "2"][1]]
        joints.append(tuple(np.array(joints[1]) * 2.4 - np.array(joints[0]) * 1.4))
        host = BONES[name + "1"][0]
        for k in (-1.5, -0.75, 0, 0.75, 1.5) if name != "LashB" else (-0.8, 0.8):
            turn = middle + k * 0.42 + rng.uniform(-0.05, 0.05)
            root = drape(turn, 0.985, 0.004)
            out = unit(np.array([math.sin(turn), 0, -math.cos(turn)]))
            aside = np.array([out[2], 0, -out[0]])
            long = rng.uniform(0.75, 1.25)
            bend = rng.uniform(-0.18, 0.18)
            path = [root + out * (0.10 * u + 0.42 * u**2) * long + aside * bend * math.sin(u * 4.5) + np.array([0, -1.0, 0]) * long * (u - 0.16 * u**3) for u in np.linspace(0, 1, 7)]
            hold = lambda p, name=name, host=host, joints=joints: chain_hold(host, [name + "1", name + "2"], joints)(p)
            path = spline(path, 20)
            wide = 0.030 * (1 - 0.25 * np.linspace(0, 1, 20))
            strip(m, path, wide, aside, (GOLD, GOLD, PLUM, 0x5C1838, PLUM, GOLD, GOLD), bone=hold)


# 획으로 적은 글자. 이 게임이 지은 모양으로, 바람과 불과 물과 흙을 뜻한다.
GLYPHS = [
    [(-1, .6, 1, .6), (-1, 0, .5, 0), (.5, 0, .5, -.6), (.5, -.6, -.3, -.6)],
    [(0, 1, 0, -.2), (-1, .3, -1, -.8), (1, .3, 1, -.8), (-1, -.8, 1, -.8)],
    [(-1, 1, -1, 0), (-1, 0, 0, 0), (0, 0, 0, -.8), (0, -.8, 1, -.8), (1, 1, 1, .2)],
    [(-1, .8, 1, .8), (-1, .8, -1, -.8), (1, .8, 1, -.8), (-.4, 0, .4, 0), (0, 0, 0, -.8)],
]


def scarf(m, runes, band):
    # 목에 두 번 감은 부분
    for r, y, wide, tone in ((0.350, 1.000, 0.115, 0x641C40), (0.400, 0.905, 0.140, PLUM)):
        loop = [(r * 1.10 * math.sin(t), y + 0.030 * math.sin(t * 2 + r * 9) - 0.03 * math.cos(t), -r * 0.93 * math.cos(t) + 0.03) for t in np.linspace(math.pi, 3 * math.pi, 49)]
        rows = []
        for p in np.array(loop):
            out = unit(p * [1, 0, 1])
            rows.append([p + out * wide * 0.52 * math.cos(q) * (1 + 0.10 * math.sin(q * 5 + p[0] * 9)) + np.array([0, wide * 0.72 * math.sin(q), 0]) for q in np.linspace(0, math.tau, 17)])
        tones = np.array([rgb(tone) * (0.88 + 0.16 * math.sin(q * 5 + i / 48 * math.tau * 4)) if abs(math.sin(q)) < 0.86 else rgb(GOLD) for i in range(49) for q in np.linspace(0, math.tau, 17)])
        m.grid(rows, tones, bone=lambda p: {"Chest": np.ones(len(p))})
    path = spline(np.concatenate([[(0.04, 0.96, 0.42)], TRAIL]), 72)
    u = np.linspace(0, 1, 72)
    wide = 0.105 + 0.045 * smooth(0.0, 0.25, u)
    hold = chain_hold("Chest", [f"Scarf{i}" for i in range(1, 6)], TRAIL)
    path, side, out, long = strip(m, path, wide, (1, 0, 0), (0xFFFFFF,) * 9, cloth=band, bone=hold)
    # 반 미터마다 어두운 칸 한가운데에 앉는 글자
    n = 0
    at = 0.75
    while at < long[-1] - 0.1:
        glyph = GLYPHS[n % len(GLYPHS)]
        for x0, y0, x1, y1 in glyph:
            a, b = np.array([x0, y0]) * [0.050, 0.062], np.array([x1, y1]) * [0.050, 0.062]
            d = unit(b - a)
            q = np.array([-d[1], d[0]]) * 0.0095
            a, b = a - d * 0.0095, b + d * 0.0095
            for sign in (1, -1):
                quad = []
                for corner in (a + q, a - q, b + q, b - q):
                    l = at + corner[1]
                    c, s, o = (np.array([np.interp(l, long, k[:, i]) for i in range(3)]) for k in (path, side, out))
                    quad.append(c + s * corner[0] + o * 0.0085 * sign)
                runes.grid([[quad[0], quad[1]], [quad[2], quad[3]]], 0xFFFFFF, bone=hold, flip=sign > 0)
        at += 0.5
        n += 1


def tail(m):
    """망토 밑으로 나온 긴 꼬리. 끝으로 갈수록 털이 부푼다."""
    path = spline(TAIL, 40)
    u = np.linspace(0, 1, 40)
    radii = curve(u, [0, 0.15, 0.6, 0.85, 0.97, 1.0], [0.050, 0.058, 0.070, 0.078, 0.045, 0.012])
    a = np.linspace(0, math.tau, 15)
    way = np.gradient(path, axis=0)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    rows, tones = [], []
    for i, (p, w, r) in enumerate(zip(path, way, radii)):
        side = unit(np.cross([1, 0, 0.2], w))
        top = np.cross(w, side)
        for t in a:
            hair = 0.5 + 0.5 * math.sin(t * 7 + i * 2.3)
            rows.append(p + r * (1 + 0.10 * hair) * (math.cos(t) * side + math.sin(t) * top))
            tones.append(rgb(FUR) * (0.9 - 0.4 * hair) + rgb(SHEEN) * (0.10 + 0.25 * hair))
    m.grid(np.array(rows).reshape(40, 15, 3), np.array(tones), bone=chain_hold("Hips", [f"Tail{i}" for i in range(1, 5)], TAIL))


def pouch(m):
    """훔친 원소를 담은 작은 유리병 주머니."""
    x, z = 0.335, -0.215
    turned(m, [(0.0, -0.36), (0.070, -0.345), (0.105, -0.27), (0.098, -0.185), (0.055, -0.125), (0.046, -0.095), (0.064, -0.070)], np.array([x, 0, z]), [0x20153E, 0x20153E, 0x3E2C70, 0x3E2C70, GOLD, GOLD, 0x3E2C70], axis="y", count=24, bump=lambda i, t: 0.05 * math.cos(t * 6), bone="Pouch")
    tube(m, [(x, -0.10, z), (0.31, 0.0, -0.21), (0.28, 0.17, -0.18)], [0.010] * 3, GOLD, count=6, bone=lambda p: {"Pouch": smooth(0.16, -0.02, p[:, 1]), "Spine": 1 - smooth(0.16, -0.02, p[:, 1])})


# ---- 갑옷 ----

def armor():
    """원소를 부릴 때 덧입는 금빛 장식. 훔친 왕관과 어깨판, 팔찌, 정강이받이다."""
    m = Mesh("ThiefArmor")
    m.fixed = []
    # 두건 이마에 두른 관
    for k in range(-2, 3):
        t = k * 0.42
        root = cowl(t, 1.74, 0.012)
        tall = 0.34 - 0.07 * abs(k)
        lean = unit(np.array([math.sin(t) * 0.5, 1.0, -0.35 * math.cos(t)]))
        side = unit(np.cross(lean, [math.sin(t), 0, -math.cos(t)]))
        rows = [[root + lean * tall * u + side * w * c - np.array([math.sin(t), 0, -math.cos(t)]) * -0.016 * (1 - abs(c)) for c in (-1, 0, 1)] for u, w in ((-0.12, 0.030), (0.10, 0.052), (0.45, 0.034), (1.0, 0.002))]
        m.grid(rows, np.repeat([rgb(c) for c in (WORN, GOLD, GOLD, BRIGHT)], 3, 0), bone="Head")
        m.grid(np.array(rows)[:, ::-1] - np.array([math.sin(t), 0, -math.cos(t)]) * 0.003, np.repeat([rgb(c) for c in (WORN, GOLD, GOLD, GOLD)], 3, 0), bone="Head")
    tube(m, [cowl(t, 1.735, 0.014) for t in np.linspace(-1.5, 1.5, 40)], [0.024] * 40, GOLD, count=10, bone="Head")
    # 어깨를 덮는 세 겹 날개판
    for s, end in ((1, "R"), (-1, "L")):
        for k in range(3):
            # 위 판이 아래 판을 덮는다. 단 가운데가 뾰족하다.
            c, size = np.array([s * 0.36, 0.44, 0.0]), 0.415 - 0.016 * k
            rows, tones = [], []
            for u in np.linspace(0, 1, 9):
                for q in np.linspace(-1, 1, 29):
                    ang = 0.34 + 0.34 * k + (0.40 + 0.16 * (1 - abs(q)) ** 1.4) * u
                    lip = 0.018 * float(smooth(0.8, 1.0, u))
                    rows.append(c + (size + lip) * np.array([s * math.sin(ang) * math.cos(q * 1.15), math.cos(ang), 1.05 * math.sin(ang) * math.sin(q * 1.15)]))
                    ridge = abs(abs(q) - 0.5) < 0.04 or abs(q) < 0.04
                    tones.append(rgb(BRIGHT) if u > 0.86 or abs(q) > 0.95 else rgb(GOLD) if ridge else rgb(0x2E2440))
            grid = np.array(rows).reshape(9, 29, 3)
            m.grid(grid, np.array(tones), bone="Arm" + end, flip=s < 0)
            m.fixed.append(len(m.starts) - 1)
            m.grid(grid - [0, 0.016, 0], NIGHT, bone="Arm" + end, flip=s > 0)
            m.fixed.append(len(m.starts) - 1)
        # 팔찌와 정강이받이
        rows = [[j.tunnel(s, x, t, r)[0] for t in np.linspace(0, math.tau, 33)] for x, r in ((0.86, 0.128), (0.865, 0.146), (0.90, 0.150), (0.985, 0.158), (1.02, 0.172), (1.025, 0.150))]
        m.grid(rows, np.repeat([rgb(c) for c in (WORN, BRIGHT, 0x2E2440, 0x2E2440, BRIGHT, WORN)], 33, 0), bone="Fore" + end)
        ys = [KNEE + 0.02, KNEE - 0.030, KNEE - 0.032, KNEE - 0.22, KNEE - 0.222, KNEE - 0.25, KNEE - 0.252, KNEE - 0.43, KNEE - 0.432, KNEE - 0.47]
        shin = [[(s * 0.177 + (0.140 + b) * math.sin(t * w), y, -(0.150 + b) * math.cos(t * w)) for t in np.linspace(-1.25, 1.25, 15)] for y in ys for w, b in [(float(np.interp(KNEE - y, [-0.02, 0.06, 0.25, 0.47], [0.35, 0.9, 1.0, 0.85])), float(np.interp(KNEE - y, [-0.02, 0.06, 0.25, 0.47], [0.02, 0.012, 0.0, -0.016])))]]
        m.grid(shin, np.repeat([rgb(c) for c in (BRIGHT, BRIGHT, 0x2E2440, 0x2E2440, GOLD, GOLD, 0x2E2440, 0x2E2440, BRIGHT, BRIGHT)], 15, 0), bone="Shin" + end, way=1)
    # 가슴의 커다란 걸쇠
    at = drape(0.0, 0.40, 0.03) + [0, 0, -0.01]
    turned(m, [(0.0, -0.055), (0.050, -0.045), (0.056, -0.020), (0.080, -0.022), (0.110, -0.032), (0.125, -0.018), (0.125, 0.02)], at, [0xFF8FC8, 0xE04A96, WORN, GOLD, BRIGHT, GOLD, WORN], count=8, bone="Chest")
    return m


def face_out(m):
    """스스로 앞뒤를 정한 조각은 두고 나머지만 바깥을 보게 돌린다."""
    keep = {i: m.faces[m.starts[i][0]:(m.starts + [(len(m.faces), 0)])[i + 1][0]] for i in m.fixed}
    m.face_out()
    for i, faces in keep.items():
        m.faces[m.starts[i][0]:m.starts[i][0] + len(faces)] = faces


def build(out, posed):
    for data in (bpy.data.objects, bpy.data.meshes, bpy.data.materials, bpy.data.images, bpy.data.armatures):
        for one in list(data):
            data.remove(one)
    silk, band, fur = cloth("Mantle", mantle_cloth), cloth("Band", band_cloth), cloth("Fur", fur_cloth)
    m, runes = Mesh("Thief", [silk, band, fur]), Mesh("ThiefRunes")
    m.fixed, runes.fixed = [], []
    tunic(m)
    legs(m)
    arms(m)
    mantle(m, silk)
    hood(m)
    face(m, fur)
    tail(m)
    pouch(m)
    m.face_out()
    # 앞뒤 두 겹인 띠는 스스로 바깥을 정했다.
    scarf(m, runes, band)
    lashes(m)
    base_hands = hands()
    for at, faces, bone in base_hands:
        base, s = len(m.at), 1 if bone[-1] == "R" else -1
        turn, shift = j.CUTS[s]["Hand"]
        m.at += list(at @ turn.T + shift)
        m.uv += [(0, 0)] * len(at)
        m.color += [rgb(0x17131F)] * len(at)
        m.hold += [{bone: 1.0}] * len(at)
        m.faces += [[base + i for i in f] for f in faces]
        m.kind += [0] * len(faces)
    plate = armor()
    face_out(plate)
    things = []
    look, off = eyes(), Mesh("ThiefHood", [fur])
    hood(off, True)
    face(off, fur)
    off.face_out()
    for part in (m, plate, runes, look, off):
        flat = [j.moved(h) for h in part.hold]
        rest = np.array([np.linalg.solve(turn, p - shift) for p, (turn, shift) in zip(np.array(part.at), flat)])
        thing = part.thing()
        things.append((thing, rest, flat))
    for thing, *_ in things[1:]:
        thing.hide_render = True
    j.shade([things[0][0]])
    things[1][0].hide_render = False
    j.shade([things[1][0]])
    for thing, *_ in things[2:]:
        thing.hide_render = False
    if not posed:
        for thing, rest, flat in things:
            j.unbend(thing, rest, flat)
    rig = j.skeleton()
    for thing, *_ in things:
        thing.parent = rig
        thing.modifiers.new("Skeleton", "ARMATURE").object = rig
    bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", export_yup=True, export_animations=False, export_vertex_color="ACTIVE", export_all_vertex_colors=False,
                              export_active_vertex_color_when_no_material=True, export_image_format="JPEG", export_jpeg_quality=90)
    return {thing.name: sum(len(p.vertices) - 2 for p in thing.data.polygons) for thing, *_ in things}


print(build(ARGS[0], "posed" in ARGS))
