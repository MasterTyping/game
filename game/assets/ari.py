"""아리 공주의 몸과 머리, 보스들에게서 되찾아 걸친 것들. 셋은 뼈대가 같다. 바닥은 -1.7이고 앞은 -z다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/ari.py -- \
    game/assets/ari.glb [미리보기.png]

얼굴과 긴 머리는 AriHead이고 ari_head.blend에서 가져온다. 고치려면 Blender로 그 파일을 열어 조각을 만지고 저장한 뒤 이 스크립트를 다시 돌린다. 얼굴의 비율과 머리 뭉치의 생김은 LapaModels의 Free Chibi Dragons(CC BY)인 fab/one.glb와 fab/two.glb를 재서 본떴다. 표정은 게임이 Lid(눈꺼풀), Brow(눈썹), Lip(아랫입술과 턱), Smile(입꼬리) 뼈를 밀어 짓는다.
수정 왕관과 손에 드는 것은 게임이 뼈에 붙여 그린다. 자리(모형의 원점에서 잰 기본 자세의 좌표):
- 손아귀 (±1.165, -0.005, 0), Hand. 손바닥은 아래(-y)를 보고 자루는 앞뒤(z)로 놓이며 반지름은 0.045쯤이다.
- 등 (0, -0.1, 0.46)은 망토와 뒷머리 사이, (0, 0, 1.0)은 뒷머리 바깥. 둘 다 Chest.
- 허리 뒤 (±0.3, -0.5, 0.6)은 망토 바깥, 허리 옆 (±0.55, -0.55, 0). 둘 다 Hips.
- 머리카락 꼭대기 (0, 1.32, 0.07). 수정 왕관의 원점은 (0, 1.355, 0.07)이고 0.69배면 작은 왕관을 감싸며 금테가 머리에 조금 묻힌다. Head.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from clay import *

BONES = {
    "Hips": (None, (0, -0.5, 0)), "Spine": ("Hips", (0, -0.34, 0)), "Chest": ("Spine", (0, -0.12, 0)), "Head": ("Chest", (0, 0.2, 0)),
    "HairB1": ("Head", (0, 0.42, 0.56)), "HairB2": ("HairB1", (0, -0.05, 0.76)), "HairB3": ("HairB2", (0, -0.5, 0.92)),
    # 얼굴의 뼈. Lid는 눈꺼풀을 내리고, Lip은 아랫입술과 턱을 내린다.
    "Lip": ("Head", (0, 0.40, -0.44)),
}
# 치마는 둘레의 여섯 뼈를 따른다. 앞에서 오른쪽으로 돈다.
SKIRT = ["Skirt" + n for n in ("F", "FR", "BR", "B", "BL", "FL")]
for i, name in enumerate(SKIRT):
    BONES[name] = ("Hips", (0.34 * math.sin(math.tau * i / 6), -0.52, -0.34 * math.cos(math.tau * i / 6)))
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {"Arm" + end: ("Chest", (s * 0.3, 0.06, 0)), "Fore" + end: ("Arm" + end, (s * 0.64, 0.06, 0)), "Hand" + end: ("Fore" + end, (s * 0.97, 0.06, 0)),
              "Thigh" + end: ("Hips", (s * 0.16, -0.58, 0)), "Shin" + end: ("Thigh" + end, (s * 0.175, -1.0, 0)), "Foot" + end: ("Shin" + end, (s * 0.18, -1.44, 0.03)),
              "Hair" + end + "1": ("Head", (s * 0.54, 0.66, -0.12)), "Hair" + end + "2": ("Hair" + end + "1", (s * 0.56, 0.42, -0.12)),
              "Lid" + end: ("Head", (s * 0.197, 0.69, -0.45)), "Brow" + end: ("Head", (s * 0.185, 0.86, -0.47)), "Smile" + end: ("Head", (s * 0.057, 0.43, -0.46)),
              "Cape" + end + "1": ("Chest", (s * 0.26, 0.08, 0.24)), "Cape" + end + "2": ("Cape" + end + "1", (s * 0.42, -0.5, 0.5))}

# 머리를 짜는 자리보다 이만큼 낮게 얹는다. 주인공처럼 목이 거의 보이지 않는다.
LOW = 0.12
for name in BONES:
    if BONES[name][0] == "Head" or name in ("HairL2", "HairR2"):
        x, y, z = BONES[name][1]
        BONES[name] = BONES[name][0], (x, y - LOW, z)

RAINBOW = (0xF2808E, 0xF9AE78, 0xF7DE84, 0x93DBA0, 0x7FC0F0, 0x858CE6, 0xC294EE)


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
    k.add(lathe(p, [(0.1, 0.14), (0.21, 0.12), (0.25, 0.03), (0.19, -0.22), (0.21, -0.36)], 0.84), white, 0.03)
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


def shades(t, *stops):
    """t(0~1)를 따라 고르게 놓인 색을 잇는다."""
    t = np.asarray(t, float)
    return np.stack([np.interp(t, np.linspace(0, 1, len(stops)), channel) for channel in np.array([rgb(c) for c in stops]).T], -1)


def hue(y, last, shift=0.0):
    """머리카락의 무지개. 정수리는 분홍이고 이마 옆에서 살구, 눈높이에서 노랑, 턱에서 풀빛을 지나 끝(last)에서 보라가 된다."""
    y = np.asarray(y, float)
    t = np.interp(-y, (-1.22, -1.05, -0.90, -0.70, -0.46, -0.2, -last), (0, 0.08, 0.18, 0.34, 0.48, 0.61, 1)) + shift
    return shades(np.clip(t, 0, 1), *RAINBOW)


SCALP = v(0, 0.86, 0.06), v(0.545, 0.565, 0.585)


def roots(k):
    """머리카락 뭉치의 속. 타래가 그 위를 덮는다."""
    p = k.p + v(0, LOW, 0)
    cap = np.maximum(ball(p, SCALP[0], SCALP[1] * 1.8), 0.06 - p[:, 2])
    k.add(np.maximum(cap, 0.62 - p[:, 1]), (hue(p[:, 1], -0.9) * 0.8).astype(np.float32), 0.02)
    return k


def visage(name):
    """머리는 Blender에서 손으로 빚은 ari_head.blend의 조각을 모아 하나로 만든다. 조각은 뼈 이름의 정점 그룹과 정점 색을 지닌다."""
    with bpy.data.libraries.load(os.path.join(os.path.dirname(os.path.abspath(__file__)), "ari_head.blend")) as (_, take):
        take.collections = ["AriHead"]
    parts = list(take.collections[0].objects)
    for o in parts:
        bpy.context.collection.objects.link(o)
        o.data.materials.clear()
    with bpy.context.temp_override(active_object=parts[0], object=parts[0], selected_objects=parts, selected_editable_objects=parts):
        bpy.ops.object.join()
    thing = parts[0]
    thing.name = thing.data.name = name
    thing.parent = skeleton(BONES)
    thing.modifiers.new("Skeleton", "ARMATURE").object = thing.parent
    made.append(thing)


def head(k):
    p = k.p + v(0, LOW, 0)
    gold = k.mix(0xC98F2E, 0xFFDE82, 0.12)
    k.limb("Chest", "Head", soft=0.05)
    k.add(tube(p, [(0, 0.1, 0), (0, 0.28, -0.02), (0, 0.5, -0.04)], [0.1, 0.082, 0.1]), k.mix(0xF0B8A8, 0xFAD2C2, 0.5, 0.6))
    k.on("Head")
    roots(k)
    k.on("Head")
    # 쓸어 넘긴 머리를 여민 꽃. 꽃잎은 비스듬히 앞을 본다.
    for at, size in (((-0.570, 0.985, -0.235), 1.0), ((-0.640, 0.845, -0.12), 0.66)):
        q = turned(p, at, (0, 52, 0), lambda q: q)
        for i in range(5):
            t = math.tau * i / 5 + 0.3
            k.add(ball(q, (0.062 * size * math.sin(t), 0.062 * size * math.cos(t), -0.01), (0.085 * size, 0.085 * size, 0.05)), 0xFFFDF8, 0.008)
        k.add(ball(q, (0, 0, -0.03), 0.062 * size), 0xF3C65B, 0.008)
    # 작은 왕관. 보석은 보는 쪽에서 왼쪽부터 흙, 바람, 불, 물의 색이다. 수정 왕관이 덧씌워지므로 낮다.
    q, tilt = (p - v(0, 1.45, 0.05)) / CROWN, math.radians(8)
    q = np.stack([q[:, 0], q[:, 1] * math.cos(tilt) + q[:, 2] * math.sin(tilt), q[:, 2] * math.cos(tilt) - q[:, 1] * math.sin(tilt)], 1)
    r, b = np.hypot(q[:, 0], q[:, 2]), np.arctan2(q[:, 0], -q[:, 2])
    tall = 0.04 + 0.12 * np.abs(np.cos(b * 3.5)) ** 2.5
    k.add(np.maximum(np.maximum(np.abs(r - 0.28 - 0.1 * q[:, 1]) - 0.024, q[:, 1] - tall), -0.12 - q[:, 1]) * 0.75 * CROWN, gold, 0.006)
    k.add(ring(q, (0, -0.07, 0), (0, 1, 0), 0.275, 0.034) * CROWN, gold, 0.01)
    for i in range(7):
        t = math.tau * i / 7
        k.add(ball(q, (0.298 * math.sin(t), 0.16, -0.298 * math.cos(t)), 0.06) * CROWN, 0xFFF3C8, 0.008)
    for t, color in ((0.98, 0xB87430), (0.33, 0x4FE0B4), (-0.33, 0xFF6A2A), (-0.98, 0x2F96FF)):
        k.add(ball(q, (0.295 * math.sin(t), 0.01, -0.295 * math.cos(t)), (0.11, 0.12, 0.11)) * CROWN, color, 0.006)


# 머리에 맞춘 왕관의 배율
CROWN = 0.72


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
sculpt("Ari", ari, (-1.4, -1.76, -0.9), (1.4, 1.85, 1.45), 0.016, 12000, BONES)
visage("AriHead")
sculpt("AriArms", ari_arms, (-1.15, -1.3, -0.95), (1.15, 0.65, 1.1), 0.014, 9500, BONES)
print("모두", sum(len(f.vertices) - 2 for o in made for f in o.data.polygons), "삼각형")
export(out)
if view:
    picture(view[0], {"Ari": (0, 0), "AriHead": (0, 0), "AriArms": (4, 0)}, (0.35, 1.6, 3.4))
