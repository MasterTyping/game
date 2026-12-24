"""아리 공주의 몸과 머리, 보스들에게서 되찾아 걸친 것들. 셋은 뼈대가 같다. 바닥은 -1.7이고 앞은 -z다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/ari.py -- \
    game/assets/ari.glb [미리보기.png]

얼굴과 긴 머리는 AriHead다. 표정은 게임이 Lid(눈꺼풀), Brow(눈썹), Lip(아랫입술과 턱), Smile(입꼬리) 뼈를 밀어 짓는다.
수정 왕관과 손에 드는 것은 게임이 뼈에 붙여 그린다. 자리(모형의 원점에서 잰 기본 자세의 좌표):
- 손아귀 (±1.165, -0.005, 0), Hand. 손바닥은 아래(-y)를 보고 자루는 앞뒤(z)로 놓이며 반지름은 0.045쯤이다.
- 등 (0, -0.1, 0.46)은 망토와 뒷머리 사이, (0, 0, 1.0)은 뒷머리 바깥. 둘 다 Chest.
- 허리 뒤 (±0.3, -0.5, 0.6)은 망토 바깥, 허리 옆 (±0.55, -0.55, 0). 둘 다 Hips.
- 머리카락 꼭대기 (0, 1.44, 0.07). 수정 왕관의 원점은 (0, 1.475, 0.07)이고 0.69배면 작은 왕관을 감싸며 금테가 머리에 조금 묻힌다. Head.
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
    "Lip": ("Head", (0, 0.45, -0.44)),
}
# 치마는 둘레의 여섯 뼈를 따른다. 앞에서 오른쪽으로 돈다.
SKIRT = ["Skirt" + n for n in ("F", "FR", "BR", "B", "BL", "FL")]
for i, name in enumerate(SKIRT):
    BONES[name] = ("Hips", (0.34 * math.sin(math.tau * i / 6), -0.52, -0.34 * math.cos(math.tau * i / 6)))
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {"Arm" + end: ("Chest", (s * 0.3, 0.06, 0)), "Fore" + end: ("Arm" + end, (s * 0.64, 0.06, 0)), "Hand" + end: ("Fore" + end, (s * 0.97, 0.06, 0)),
              "Thigh" + end: ("Hips", (s * 0.16, -0.58, 0)), "Shin" + end: ("Thigh" + end, (s * 0.175, -1.0, 0)), "Foot" + end: ("Shin" + end, (s * 0.18, -1.44, 0.03)),
              "Hair" + end + "1": ("Head", (s * 0.52, 0.46, -0.3)), "Hair" + end + "2": ("Hair" + end + "1", (s * 0.5, 0.08, -0.45)),
              "Lid" + end: ("Head", (s * 0.205, 0.72, -0.44)), "Brow" + end: ("Head", (s * 0.21, 0.89, -0.46)), "Smile" + end: ("Head", (s * 0.07, 0.48, -0.45)),
              "Cape" + end + "1": ("Chest", (s * 0.26, 0.08, 0.24)), "Cape" + end + "2": ("Cape" + end + "1", (s * 0.42, -0.5, 0.5))}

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


def bend(q, s, extra=0):
    """점들을 부드럽게 지나는 곡선의 s번째 자리. extra면 s의 모든 축을 q의 앞 축과 짝지어 잰다."""
    if extra:
        q = np.moveaxis(q, -2, 0)
    q = np.concatenate([2 * q[:1] - q[1:2], q, 2 * q[-1:] - q[-2:-1]])
    i = np.clip(np.floor(s).astype(int), 0, len(q) - 4)
    t = (s - i)[..., None]
    if extra:
        a, b, c, d = (np.take_along_axis(q, (i + j)[None, ..., None], 0)[0] for j in range(4))
    else:
        a, b, c, d = (q[i + j] for j in range(4))
        t = t.reshape(t.shape[:-1] + (1,) * (q.ndim - 1))
    return (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3) / 2


def flow(knots, n):
    """점들을 부드럽게 지나는 곡선을 n토막으로 잰다."""
    return bend(np.array(knots, float), np.linspace(0, len(knots) - 1, n + 1))


# 얼굴을 높이마다 자른 단면: 높이, 반너비, 중심 z, 앞으로 나온 깊이. 갸름하게 좁아지는 턱이 여기서 나온다.
OVAL = flow([
    (0.300, 0.0, -0.27, 0.0), (0.308, 0.062, -0.27, 0.085), (0.332, 0.112, -0.25, 0.155), (0.37, 0.165, -0.22, 0.203), (0.42, 0.228, -0.17, 0.262),
    (0.50, 0.308, -0.10, 0.345), (0.60, 0.388, -0.04, 0.422), (0.70, 0.438, 0.0, 0.472), (0.80, 0.47, 0.01, 0.49), (0.92, 0.475, 0.02, 0.505),
    (1.04, 0.455, 0.03, 0.497), (1.15, 0.395, 0.035, 0.44), (1.24, 0.285, 0.04, 0.32), (1.29, 0.16, 0.04, 0.18), (1.31, 0.0, 0.04, 0.0)], 420)
EYE = (0.212, 0.722)
MOUTH = 0.478


def bump(x, y, at, size):
    return np.exp(-(((np.abs(x) - at[0]) / size[0]) ** 2) - ((y - at[1]) / size[1]) ** 2)


def relief(x, y):
    """얼굴에서 앞으로 도드라진 높이. 콧대와 코끝, 볼, 입술 언덕, 턱 끝, 그리고 얕게 팬 눈구멍."""
    ridge = np.interp(y, (0.585, 0.62, 0.70, 0.78, 0.86), (0, 0.034, 0.019, 0.006, 0.004)) * np.exp(-((x / 0.028) ** 2))
    return (ridge + 0.037 * bump(x, y, (0, 0.612), (0.029, 0.023)) + 0.012 * bump(x, y, (0.032, 0.6), (0.016, 0.014))
            + 0.016 * bump(x, y, (0.25, 0.59), (0.12, 0.09)) + 0.018 * bump(x, y, (0, MOUTH), (0.085, 0.042))
            - 0.010 * bump(x, y, (0, 0.425), (0.06, 0.018)) + 0.019 * bump(x, y, (0, 0.358), (0.065, 0.036))
            - 0.030 * bump(x, y, (0.17, 0.785), (0.1, 0.055)) - 0.010 * bump(x, y, (0, 0.775), (0.05, 0.05)) + 0.008 * bump(x, y, (0.15, 0.9), (0.2, 0.04)))


def front_z(x, y):
    """(x, y)에서 얼굴 앞면의 z."""
    w, c, f = (np.interp(y, OVAL[:, 0], OVAL[:, n]) for n in (1, 2, 3))
    return c - f * np.clip(1 - np.abs(x / np.maximum(w, 1e-4)) ** 2.2, 0, 1) ** (1 / 2.2) - relief(x, y)


def front_normal(x, y, e=0.006):
    n = np.stack([front_z(x + e, y) - front_z(x - e, y), front_z(x, y + e) - front_z(x, y - e), np.full_like(x, -2 * e)], -1)
    n = n / np.linalg.norm(n, axis=-1, keepdims=True) + v(0, 0.25, -0.9)
    return n / np.linalg.norm(n, axis=-1, keepdims=True)


class Skin:
    """격자를 모아 뼈를 따르는 모형 하나로 만든다."""

    def __init__(self):
        self.p, self.n, self.c, self.w, self.f, self.count = [], [], [], [], [], 0

    def grid(self, p, n, c, w, loop=False):
        """p는 (줄, 칸, 3)이다. w는 {뼈: (줄, 칸)}이고 나머지는 Head가 맡는다. loop면 칸의 끝이 처음과 이어진다."""
        rows, cols = p.shape[:2]
        i = np.arange(rows * cols).reshape(rows, cols)
        if loop:
            i = np.hstack([i, i[:, :1]])
        a, b, d, e = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, 1:].ravel(), i[1:, :-1].ravel()
        faces = np.concatenate([np.stack([a, b, d], 1), np.stack([a, d, e], 1)])
        flat, normal = p.reshape(-1, 3), n.reshape(-1, 3)
        one, two, three = (flat[faces[:, j]] for j in range(3))
        out = np.cross(two - one, three - one)
        faces, out = faces[np.linalg.norm(out, axis=1) > 1e-9], out[np.linalg.norm(out, axis=1) > 1e-9]
        back = (out * normal[faces].sum(1)).sum(1) < 0
        faces[back] = faces[back][:, ::-1]
        hold = np.zeros((rows * cols, len(BONES)), np.float32)
        for bone, how in w.items():
            hold[:, list(BONES).index(bone)] = np.broadcast_to(how, (rows, cols)).ravel()
        hold[:, list(BONES).index("Head")] += 1 - hold.sum(1)
        self.p.append(flat), self.n.append(normal), self.c.append(np.broadcast_to(c, p.shape).reshape(-1, 3)), self.w.append(hold)
        self.f.append(faces + self.count)
        self.count += rows * cols

    def decal(self, x, y, lift, c, w={}):
        """얼굴 앞면에 얇게 얹는 조각."""
        x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float))
        self.grid(np.stack([x, y, front_z(x, y) - lift], -1), front_normal(x, y, 0.02), c, w)

    def done(self, name):
        p, n, c, w = (np.concatenate(part) for part in (self.p, self.n, self.c, self.w))
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(p.tolist(), [], np.concatenate(self.f).tolist())
        mesh.shade_smooth()
        mesh.normals_split_custom_set_from_vertices(n.tolist())
        paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
        paint.data.foreach_set("color", np.concatenate([np.clip(c, 0, 1), np.ones((len(p), 1))], 1).astype(np.float32).ravel())
        mesh.color_attributes.active_color = paint
        mesh.transform(Matrix.Rotation(math.pi / 2, 4, "X"))
        thing = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(thing)
        for i, bone in enumerate(BONES):
            group = thing.vertex_groups.new(name=bone)
            for j in np.nonzero(w[:, i] > 0.004)[0]:
                group.add([int(j)], float(w[j, i]), "REPLACE")
        thing.parent = skeleton(BONES)
        thing.modifiers.new("Skeleton", "ARMATURE").object = thing.parent
        made.append(thing)
        print(name, len(mesh.polygons), "삼각형", p.min(0).round(2), p.max(0).round(2))


def shades(t, *stops):
    """t(0~1)를 따라 고르게 놓인 색을 잇는다."""
    t = np.asarray(t, float)
    return np.stack([np.interp(t, np.linspace(0, 1, len(stops)), channel) for channel in np.array([rgb(c) for c in stops]).T], -1)


def tint(c, how, color):
    how = np.clip(how, 0, 1)[..., None]
    return c * (1 - how) + rgb(color) * how


def almond(u):
    """눈의 모양. u는 안쪽 -1에서 바깥쪽 1이고, (위 테두리, 아래 테두리, 눈이 열린 비율)을 준다. 바깥 꼬리가 살짝 올라간다."""
    axis = 0.017 * u
    arch = np.clip(1 - np.abs(u + 0.06 * (1 - u * u)) ** 2.3, 0, 1) ** 0.72
    under = np.clip(1 - np.abs(u - 0.12 * (1 - u * u)) ** 2.2, 0, 1) ** 0.8
    return EYE[1] + axis + 0.108 * arch, EYE[1] + axis - 0.068 * under, (0.108 * arch + 0.068 * under) / 0.176


WIDE = 0.132
# 눈꺼풀은 Lid를 이 비율로 따른다. 남은 몫으로 속눈썹 끝이 더 내려가, 감으면 아래로 눕는다.
LID = 0.65


def face(skin):
    hair = lambda q: roots(Clay(q.astype(np.float32)))
    # 살. 옆과 뒤는 머리카락 속이라 앞만 촘촘하다.
    y = np.concatenate([np.linspace(0, 1, 9)[:-1] ** 1.6 * 0.07 + 0.3, np.linspace(0.37, 0.92, 42), 1.31 - np.linspace(1, 0, 11)[1:] ** 1.7 * 0.39])
    turn = np.concatenate([np.linspace(-1.9, -0.36, 14)[:-1], np.linspace(-0.36, 0.36, 27), np.linspace(0.36, 1.9, 14)[1:]])
    y, turn = np.meshgrid(y, turn, indexing="ij")
    w, c, f = (np.interp(y, OVAL[:, 0], OVAL[:, n]) for n in (1, 2, 3))
    x = w * np.sin(turn)
    z = np.where(np.cos(turn) > 0, front_z(np.where(np.cos(turn) > 0, x, 0), y), c - f * np.cos(turn))
    p = np.stack([x, y, z], -1)
    across, down = np.gradient(p, axis=1), np.gradient(p, axis=0)
    n = np.cross(across, down)
    n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-9)
    n[(n * (p - v(0, 0.8, 0))).sum(-1) < 0] *= -1
    n[0], n[-1] = (0, -1, 0), (0, 1, 0)
    color = flesh(x, y)
    bent = n
    # 턱 밑과, 머리카락이 드리운 그늘
    color = tint(color, 0.5 * smooth(0.0, -0.8, n[..., 1]) * smooth(0.46, 0.38, y), 0xE09488)
    color = tint(color, 0.3 * smooth(0.45, 0.95, np.abs(n[..., 0])), 0xF0A090)
    near = hair((p + n * 0.03).reshape(-1, 3)).d.reshape(x.shape)
    color = tint(color, 0.5 * smooth(0.05, -0.03, near), 0xD08A8E)
    line = np.interp(np.abs(x), (0, 0.15, 0.3, 0.4, 0.45, 0.48), (1.15, 1.14, 1.07, 0.95, 0.8, 0.6)) - (z > 0.07) * 9
    scalp = smooth(-0.025, 0.03, y - line)[..., None]
    color = color * (1 - scalp) + hue(y, -0.9) * 0.8 * scalp
    # 볕이 이마에만 몰리지 않게 결을 앞으로 모은다. 굴곡은 칠한 그늘이 보여 준다.
    n = bent + v(0, 0.25, -0.9)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    skin.grid(p, n, color, {"Lip": 0.42 * np.exp(-((x / 0.17) ** 2)) * smooth(0.465, 0.38, y) * (z < 0)})
    for s, end in ((1, "R"), (-1, "L")):
        eye(skin, s, end)
    lips(skin)


def flesh(x, y):
    """살빛에 볼연지와 옅은 아이섀도, 코의 그늘을 물들인다."""
    c = np.broadcast_to(rgb(0xFFD9CE), (*x.shape, 3))
    c = tint(c, 0.42 * bump(x, y, (0.285, 0.585), (0.1, 0.07)), 0xF58A9C)
    c = tint(c, 0.62 * bump(x, y, (0.225, 0.805), (0.125, 0.05)), 0xC78CCB)
    c = tint(c, 0.34 * bump(x, y, (0.095, 0.785), (0.04, 0.05)), 0xDE9AA8)
    # 콧대는 한쪽에만 그늘이 진다. 콧방울과 콧구멍, 코끝의 빛.
    c = tint(c, 0.42 * np.exp(-(((x + 0.034) / 0.014) ** 2)) * smooth(0.585, 0.63, y) * smooth(0.80, 0.66, y), 0xE98F8C)
    c = tint(c, 0.55 * bump(x, y, (0.0, 0.584), (0.034, 0.007)), 0xE48078)
    c = tint(c, 0.75 * bump(x, y, (0.0195, 0.588), (0.0085, 0.005)), 0xA84C54)
    c = tint(c, 0.40 * bump(x, y, (0.044, 0.602), (0.007, 0.013)), 0xE08480)
    c = tint(c, 0.7 * np.exp(-(((x - 0.004) / 0.010) ** 2) - ((y - 0.626) / 0.013) ** 2), 0xFFFAF6)
    c = tint(c, 0.35 * np.exp(-(((x - 0.004) / 0.008) ** 2)) * smooth(0.64, 0.67, y) * smooth(0.80, 0.72, y), 0xFFF3EC)
    c = tint(c, 0.22 * bump(x, y, (0.0, 0.535), (0.010, 0.018)), 0xE08C88)
    return tint(c, 0.32 * bump(x, y, (0.0, 0.424), (0.045, 0.009)), 0xC97076)


def eye(skin, s, end):
    dark = 0x43123F
    lid = "Lid" + end
    spot = lambda u: s * (EYE[0] + WIDE * u)
    # 눈알처럼 살짝 볼록하다.
    round_ = lambda x, y: 0.010 * np.clip(1 - ((np.abs(x) - EYE[0]) / 0.145) ** 2 - ((y - EYE[1]) / 0.13) ** 2, 0, 1)
    u, t = np.meshgrid(np.linspace(-1, 1, 23), np.linspace(0, 1, 7), indexing="ij")
    top, low, arch = almond(u)
    # 흰자. 윗눈꺼풀이 드리운 그늘이 진다.
    x, y = spot(u), low + (top - low) * t
    white = tint(shades(t, 0xFFFBFF, 0xFFFBFF, 0xF3EAFB, 0xB9A3DA), 0.5 * smooth(-0.8, -1, u), 0xF0A0A8)
    skin.decal(x, y, 0.004 + round_(x, y), white)
    # 홍채와 눈동자. 위가 짙고 아래가 밝다.
    ring_ = np.array([0, 0.40, 0.43, 0.6, 0.78, 0.88, 0.93, 1.0])
    r, a = np.meshgrid(ring_, np.linspace(0, math.tau, 33), indexing="ij")
    cx, cy = s * (EYE[0] - 0.004), EYE[1] + 0.018
    ix, iy = cx + 0.082 * r * np.cos(a), cy + 0.092 * r * np.sin(a)
    top, low, _ = almond(np.clip((np.abs(ix) - EYE[0]) / WIDE, -1, 1))
    iy = np.clip(iy, low + 0.003, top)
    glow = shades(0.5 - 0.5 * r * np.sin(a), 0x3A1688, 0x5A28B8, 0x8A4CE8, 0xC08CFF, 0xE6C4FF)
    color = np.where((r < 0.41)[..., None], rgb(0x1A0A3C), np.where((r > 0.9)[..., None], tint(glow, np.full(r.shape, 0.8), 0x2A1060), glow))
    skin.decal(ix, iy, 0.009 + round_(ix, iy), color)
    for dx, dy, size in ((-0.028, 0.036, 0.0235), (0.031, -0.034, 0.0115)):
        r, a = np.meshgrid([0, 1.0], np.linspace(0, math.tau, 15), indexing="ij")
        x, y = cx + dx + size * r * np.cos(a), cy + dy + size * 1.15 * r * np.sin(a)
        skin.decal(x, y, 0.013 + round_(x, y), rgb(0xFFFFFF))
    # 윗눈꺼풀. 주름선에서 테두리까지이고, 감으면 아래로 늘어난다.
    top, low, arch = almond(u)
    fold = top + 0.006 + 0.026 * arch
    x, y = spot(u), fold + (top - fold) * t
    shade = tint(flesh(x, y), 0.75 * t**1.5, 0xB878B8)
    skin.decal(x, y, 0.002 + 0.014 * t**0.4, shade, {lid: LID * arch * t**0.75})
    # 쌍꺼풀 선
    x, y = spot(u[:, :2]), fold[:, :2] + (t[:, :2] > 0) * 0.0055 * arch[:, :2]
    skin.decal(x, y, 0.004, rgb(0xB9738F))
    # 아이라인. 바깥으로 갈수록 굵어져 한 줄기 꼬리로 빠진다.
    u = np.concatenate([np.linspace(-1.02, 0.94, 26), np.linspace(1.0, 1.42, 8)])
    top, _, arch = almond(np.clip(u, -1, 1))
    past = np.clip(u - 0.94, 0, 1)
    top = top + past * 0.07 + past**2 * 0.30
    thick = np.interp(u, (-1.02, -0.6, 0.2, 0.75, 1.0, 1.2, 1.42), (0.002, 0.011, 0.021, 0.030, 0.027, 0.015, 0.0))
    side = np.array([-0.25, 0.4, 1.0])
    y = top[:, None] + thick[:, None] * side
    skin.decal(spot(u)[:, None], y, 0.017, rgb(dark), {lid: LID * arch[:, None]})
    # 아랫눈썹 선
    u = np.linspace(-0.55, 1.02, 18)
    _, low, _ = almond(np.clip(u, -1, 1))
    thick = np.interp(u, (-0.55, 0.5, 1.02), (0.001, 0.0045, 0.008))
    skin.decal(spot(u)[:, None], low[:, None] + thick[:, None] * np.array([-0.7, 0.3]), 0.012, rgb(0x7A4470))
    # 눈썹. 하나의 활이다.
    q = np.linspace(0, 1, 18)
    arc = flow([(0.098, 0.892), (0.17, 0.917), (0.262, 0.927), (0.362, 0.886)], 17)
    thick = np.interp(q, (0, 0.1, 0.4, 0.75, 1), (0.004, 0.0125, 0.012, 0.006, 0.0))
    skin.decal(s * arc[:, :1], arc[:, 1:] + thick[:, None] * np.array([-1, 0, 1]), 0.01, shades(q, 0x9C5480, 0x74346A)[:, None], {"Brow" + end: 1.0})


def lips(skin):
    u, t = np.meshgrid(np.linspace(-1, 1, 25), np.linspace(0, 1, 5), indexing="ij")
    x, far = 0.088 * u, np.abs(u)
    seam = MOUTH + 0.015 * far**2.2 - 0.004 * np.exp(-((u / 0.2) ** 2))
    peak = 0.0215 * (1 - far**1.7) * (1 - 0.3 * np.exp(-((u / 0.17) ** 2)))
    full = 0.031 * np.clip(1 - far**2.3, 0, 1) ** 0.85
    corner = {"Smile" + end: far**2 * (s * u > 0) for s, end in ((1, "R"), (-1, "L"))}
    drop = {"Lip": 1 - far**2, **corner}
    # 입속. 다물면 납작해진다. 앞니는 윗입술에 붙어 아랫입술 뒤에 숨는다.
    skin.decal(x, seam - 0.004 * t, 0.0062, shades(t, 0x3E0A2A, 0x561036, 0xC85878), {"Lip": (1 - far**2) * t, **corner})
    row = slice(6, -6)
    skin.decal(x[row], seam[row] - 0.003 - 0.008 * t[row] * (1 - (far[row] / 0.52) ** 2), 0.0078, rgb(0xF6E6E8), {bone: how[row] for bone, how in corner.items()})
    puff = np.sin(t * math.pi)
    skin.decal(x, seam + peak * t, 0.008 + 0.007 * puff * (1 - far**2), shades(t, 0x9C2C50, 0xBE4468, 0xC95674), corner)
    lower = tint(shades(t, 0xAE3858, 0xD96684, 0xD86480, 0xBE4C6A), 0.55 * bump(x, t, (0.016, 0.42), (0.02, 0.2)), 0xFFD0D0)
    skin.decal(x, seam - full * t, 0.009 + 0.011 * puff * (1 - far**2), lower, drop)
    skin.decal(x[:, :2], seam[:, :2] + (t[:, :2] > 0) * 0.004 * (1.1 - far[:, :2]), 0.0165, rgb(0x8A2A48), {bone: how[:, :2] for bone, how in corner.items()})


def hue(y, last, shift=0.0):
    """머리카락의 무지개. 정수리는 분홍이고 이마 옆에서 살구, 눈높이에서 노랑, 턱에서 풀빛을 지나 끝(last)에서 보라가 된다."""
    y = np.asarray(y, float)
    t = np.interp(-y, (-1.22, -1.05, -0.90, -0.70, -0.46, -0.2, -last), (0, 0.08, 0.18, 0.34, 0.48, 0.61, 1)) + shift
    return shades(np.clip(t, 0, 1), *RAINBOW)


SCALP = v(0, 0.86, 0.06), v(0.545, 0.565, 0.585)


def roots(k):
    """머리카락 뭉치의 속. 타래가 그 위를 덮는다."""
    cap = np.maximum(ball(k.p, SCALP[0], SCALP[1] * 1.8), 0.06 - k.p[:, 2])
    k.add(np.maximum(cap, 0.62 - k.p[:, 1]), (hue(k.p[:, 1], -0.9) * 0.8).astype(np.float32), 0.02)
    return k


# 머리의 결. 뿌리에서 끝까지 열 점으로 적은 길잡이를 왼쪽 이마에서 뒤통수를 돌아 오른쪽 귀까지 늘어놓았다.
# 앞(FALL)은 이마를 쓸고 귀를 지나 어깨 앞으로 내려오고, 나머지(MANE)는 귀 뒤로 넘어가 등에 드리운다.
FALL = np.array([
    [(0.17, 1.16, -0.40), (0.01, 1.215, -0.45), (-0.225, 1.135, -0.41), (-0.405, 0.98, -0.31), (-0.48, 0.79, -0.15), (-0.495, 0.59, -0.03), (-0.49, 0.40, -0.07), (-0.46, 0.18, -0.29), (-0.37, -0.10, -0.47), (-0.42, -0.45, -0.46)],
    [(0.16, 1.27, -0.29), (-0.04, 1.36, -0.30), (-0.28, 1.25, -0.28), (-0.46, 1.04, -0.19), (-0.54, 0.80, -0.05), (-0.53, 0.59, 0.04), (-0.56, 0.41, 0.02), (-0.61, 0.20, -0.16), (-0.61, -0.09, -0.36), (-0.63, -0.54, -0.38)]])
MANE = np.array([
    [(0.16, 1.27, -0.29), (-0.04, 1.36, -0.30), (-0.28, 1.25, -0.28), (-0.46, 1.04, -0.19), (-0.54, 0.80, -0.05), (-0.51, 0.58, 0.08), (-0.47, 0.34, 0.20), (-0.52, 0.06, 0.36), (-0.47, -0.24, 0.50), (-0.52, -0.58, 0.60)],
    [(0.13, 1.37, -0.12), (-0.08, 1.44, -0.10), (-0.35, 1.32, -0.05), (-0.52, 1.07, 0.03), (-0.56, 0.80, 0.12), (-0.51, 0.55, 0.21), (-0.42, 0.30, 0.31), (-0.46, 0.02, 0.44), (-0.40, -0.30, 0.56), (-0.46, -0.68, 0.68)],
    [(0.10, 1.41, 0.05), (-0.08, 1.45, 0.10), (-0.31, 1.33, 0.24), (-0.43, 1.07, 0.38), (-0.43, 0.80, 0.47), (-0.35, 0.52, 0.45), (-0.27, 0.26, 0.45), (-0.29, -0.03, 0.56), (-0.23, -0.36, 0.68), (-0.28, -0.76, 0.80)],
    [(0.07, 1.42, 0.08), (0.05, 1.44, 0.20), (0.02, 1.32, 0.44), (0.0, 1.07, 0.60), (0.0, 0.80, 0.63), (0.0, 0.51, 0.54), (0.0, 0.24, 0.50), (0.0, -0.06, 0.62), (0.0, -0.40, 0.74), (0.0, -0.82, 0.88)],
    [(0.10, 1.41, 0.05), (0.21, 1.43, 0.10), (0.36, 1.30, 0.24), (0.43, 1.06, 0.38), (0.43, 0.80, 0.47), (0.35, 0.52, 0.45), (0.27, 0.26, 0.45), (0.29, -0.03, 0.56), (0.23, -0.36, 0.68), (0.28, -0.76, 0.80)],
    [(0.14, 1.35, -0.12), (0.26, 1.39, -0.10), (0.42, 1.25, -0.05), (0.52, 1.04, 0.04), (0.55, 0.80, 0.14), (0.49, 0.56, 0.23), (0.40, 0.30, 0.31), (0.44, 0.02, 0.44), (0.38, -0.30, 0.56), (0.44, -0.66, 0.68)],
    [(0.17, 1.16, -0.40), (0.26, 1.18, -0.38), (0.365, 1.06, -0.33), (0.455, 0.93, -0.20), (0.505, 0.77, -0.02), (0.475, 0.59, 0.10), (0.42, 0.34, 0.20), (0.48, 0.06, 0.35), (0.42, -0.24, 0.49), (0.48, -0.54, 0.60)]])


def comb(guides, u, w):
    """길잡이 사이 u번째 결에서 w(0~1)만큼 내려온 자리. 이마와 정수리에서는 머리통에 붙고 아래에서는 함께 굽이친다."""
    loose = smooth(0.48, 0.85, w)
    u = u + 0.2 * loose * np.sin(w * 8.2 + 0.6)
    p = bend(bend(guides, u), w * (guides.shape[1] - 1), 1)
    q = (p - SCALP[0]) / SCALP[1]
    snug = SCALP[0] + q / np.linalg.norm(q, axis=-1, keepdims=True) * SCALP[1]
    p = p + (snug - p) * smooth(0.52, 0.82, p[..., 1])[..., None]
    return p + loose[..., None] * v(0.012, 0, 0.022) * np.sin(w * 13 + u * 1.3)[..., None]


def lock(skin, guides, way, wide, bones, seed, end=1.0, lift=0.0, thick=1.0, n=26, m=7, shift=0.0, root=1.0, last=-0.85, sharp=0.55, full=1.0):
    """머리카락 한 타래. 결 위의 way(뿌리, 끝)를 따라 wide만큼 차지한다. 이웃과 가장자리를 맞대므로 서로 파고들지 않고, 끝은 한 점으로 모인다."""
    q = np.linspace(0, 1, n + 1) ** 0.94
    s = np.linspace(-1, 1, m)
    close = np.interp(q, (0, 0.18, sharp, 0.5 + sharp / 2, 0.93, 1), (root, 1, 1, 0.74, 0.3, 0.0))[:, None]
    close = close * (1 + (full - 1) * smooth(0.5, 0.75, q))[:, None]
    along = way[0] + (way[1] - way[0]) * smooth(0, 0.9, q) + 0.4 * wide * math.sin(seed * 2.7) * smooth(sharp, 1, q)
    u, w = along[:, None] + wide * close * s, np.broadcast_to(q[:, None] * end, (n + 1, m))
    # 맨 앞 결은 가르마 끝의 한 점에서 갈라진다. 그래야 양쪽 이마선이 어긋나지 않는다.
    u = np.where(u < 0, u * smooth(0, 0.3, q)[:, None], u)
    p, e = comb(guides, u, w), 0.02
    side = comb(guides, u + e, w) - comb(guides, u - e, w)
    side /= np.linalg.norm(side, axis=-1, keepdims=True)
    down = comb(guides, u, np.minimum(w + e, 1)) - comb(guides, u, np.minimum(w + e, 1) - 2 * e)
    out = np.cross(side, down)
    out /= np.linalg.norm(out, axis=-1, keepdims=True)
    axis = np.stack([0 * p[..., 0], np.clip(p[..., 1], 0.2, 0.86), np.interp(p[..., 1], (-0.6, 0.6), (0.2, 0.04))], -1)
    out *= np.sign(((p - axis) * out).sum(-1))[..., None]
    half = np.linalg.norm(p[:, -1] - p[:, 0], axis=-1)[:, None] / 2
    tall = thick * np.minimum(0.3 * half + 0.006, 0.05)
    # 굵은 타래에는 얕은 골이 있어 잔가닥이 모인 것으로 보인다.
    groove = 1 - 0.14 * (np.cos(s * 5.2 + seed) > 0.4)
    # 가르마에서는 납작하게 누워 정수리가 매끈하다.
    calm = np.interp(q, (0, 0.10, 0.32), (0.3, 0.45, 1))[:, None]
    tall = tall * calm
    rise = tall * np.sqrt(np.clip(1 - 0.96 * s * s, 0, 1)) * groove - 0.4 * tall + lift * np.sin(np.clip(q * 1.12, 0, 1) * math.pi)[:, None] ** 0.6
    # 뿌리는 가르마의 골로 둥글게 말려 들어간다.
    rise = rise - 0.026 * (1 - smooth(0, 0.07, q))[:, None]
    top = p + out * rise[..., None]
    lean = np.radians(66) * (s * calm)[..., None]
    normal = out * np.cos(lean) + side * np.sin(lean)
    middle = m // 2
    under = p[:, middle:middle + 1] + out[:, middle:middle + 1] * (rise[:, middle:middle + 1] - 1.7 * tall)[..., None]
    c = hue(top[..., 1], last, shift + 0.03 * math.sin(seed * 4.1))
    # 골은 제 빛깔로 짙어지고 마루는 옅게 빛난다.
    c = c * (1 - (0.34 * np.abs(s) ** 3 + 0.10 * (groove < 1)) * calm)[..., None] ** v(0.7, 1.15, 0.9)
    shine = 0.34 * np.exp(-(((top[..., 1] - 1.15 - 0.025 * math.sin(seed * 3)) / 0.055) ** 2)) + 0.16 * np.exp(-(((top[..., 1] - 0.42 - 0.04 * math.sin(seed)) / 0.09) ** 2)) + 0.10
    c = tint(c, shine * np.clip(1 - s * s, 0, 1), 0xFFF8F2)
    p, normal = np.concatenate([top, under], 1), np.concatenate([normal, -out[:, middle:middle + 1]], 1)
    c = np.concatenate([c, hue(under[..., 1], last, shift) * 0.55], 1)
    # 높이로만 나눠, 옆머리의 뼈가 정수리 쪽까지 들추지 않게 한다.
    past = [smooth(BONES[b][1][1] + 0.12, BONES[b][1][1] - 0.22, p[..., 1]) for b in bones[1:]] + [0]
    skin.grid(p, normal, c, {bone: a * (1 - b) for bone, a, b in zip(bones[1:], past, past[1:])}, loop=True)


def tresses(skin):
    """옆가르마에서 갈라져 귀 뒤로 넘긴 긴 물결. 왼쪽이 풍성하고 몇 타래만 어깨 앞으로 흐른다."""
    back, left, right = ("Head", "HairB1", "HairB2", "HairB3"), ("Head", "HairL1", "HairL2"), ("Head", "HairR1", "HairR2")
    # 굵기가 다른 타래를 빈틈없이 잇는다.
    def row(guides, sizes, bones, seed, **more):
        at = np.concatenate([[0], np.cumsum(sizes)]) / sum(sizes) * (len(guides) - 1)
        at[0] -= 0.26
        for i, (a, b) in enumerate(zip(at, at[1:])):
            j = i + seed
            lock(skin, guides, ((a + b) / 2,) * 2, (b - a) / 2, bones, j, 0.93 + 0.07 * math.sin(j * 2.3), shift=(0, 0.05, -0.03, 0.02, -0.05)[j % 5], **more)
    row(FALL, (0.8, 1.2, 1.0), left, 3, n=36, m=8, last=-0.55, sharp=0.72, full=1.5)
    row(MANE, (1.5, 0.6, 1.7, 0.7, 1.9, 0.6, 1.2, 1.7, 0.5, 1.4, 0.7, 1.8, 0.6, 1.4, 0.7, 1.3), back, 1, m=8, sharp=0.72, full=1.25)
    # 그 위로 비껴 흐르는 가는 가닥. 한 뼘 떠 있어 아래 타래와 엉키지 않는다.
    for guides, way, bones, seed in ((FALL, (0.55, 0.2), left, 2), (MANE, (0.5, 1.1), back, 5), (MANE, (1.5, 2.3), back, 1), (MANE, (2.5, 3.3), back, 4), (MANE, (3.4, 4.1), back, 7), (MANE, (4.7, 4.3), back, 3), (MANE, (5.7, 5.2), back, 6)):
        lock(skin, guides, way, 0.085, bones, seed, 0.95, 0.03, 0.9, 30, 5, 0.07 * math.cos(seed * 2), 0.0, -0.5 if guides is FALL else -0.85, 0.4)
    for i, (path, wide) in enumerate(WISPS):
        strand(skin, path, wide, ("Head", "HairL1" if path[-1][0] < 0 else "HairR1", "HairL2" if path[-1][0] < 0 else "HairR2"), i)


# 이마를 비스듬히 덮는 앞머리와 볼 옆으로 흘러내린 잔가닥
WISPS = (
    ([(0.165, 1.17, -0.41), (0.03, 1.195, -0.455), (-0.18, 1.122, -0.452), (-0.37, 0.975, -0.365), (-0.465, 0.79, -0.24), (-0.485, 0.62, -0.12), (-0.455, 0.45, -0.13), (-0.46, 0.26, -0.30), (-0.40, 0.08, -0.42)], 0.055),
    ([(0.18, 1.165, -0.41), (0.27, 1.10, -0.44), (0.375, 0.97, -0.37), (0.45, 0.80, -0.27), (0.45, 0.63, -0.24), (0.415, 0.47, -0.30), (0.43, 0.30, -0.38), (0.385, 0.14, -0.42)], 0.030),
    ([(0.18, 1.17, -0.40), (0.31, 1.12, -0.39), (0.45, 0.97, -0.22), (0.515, 0.78, 0.0), (0.51, 0.58, 0.09), (0.52, 0.36, 0.0), (0.53, 0.13, -0.33), (0.44, -0.12, -0.46), (0.50, -0.42, -0.42)], 0.115),
)


def strand(skin, path, wide, bones, seed, n=30):
    """제 길로 흐르는 가는 가닥."""
    at = flow(path, n)
    q = np.linspace(0, 1, n + 1)
    along = np.gradient(at, axis=0)
    along /= np.linalg.norm(along, axis=1, keepdims=True)
    out = at - np.stack([0 * q, np.clip(at[:, 1], 0.2, 0.85), 0 * q], 1)
    out -= (out * along).sum(1, keepdims=True) * along
    out /= np.linalg.norm(out, axis=1, keepdims=True)
    side = np.cross(along, out)
    a = np.append(np.radians(np.linspace(-95, 95, 6)), math.pi)
    taper = np.interp(q, (0, 0.2, 0.55, 0.85, 1), (0.25, 0.9, 1, 0.5, 0.0))[:, None]
    p = at[:, None] + (side[:, None] * np.sin(a)[:, None] + out[:, None] * 0.42 * np.cos(a)[:, None]) * (wide * taper)[..., None]
    normal = side[:, None] * np.sin(a)[:, None] * 0.5 + out[:, None] * np.cos(a)[:, None]
    normal = np.broadcast_to(normal / np.linalg.norm(normal, axis=-1, keepdims=True), p.shape)
    c = hue(p[..., 1], min(path[-1][1], 0.0) - 0.1, (0.0, 0.04, 0.0)[seed])
    c = tint(c * (1 - 0.3 * smooth(0.6, 1.8, np.abs(a)))[None, :, None], 0.22 * np.clip(np.cos(a), 0, 1) ** 2 * np.ones((n + 1, 1)), 0xFFF8F2)
    past = [smooth(BONES[b][1][1] + 0.12, BONES[b][1][1] - 0.22, p[..., 1]) for b in bones[1:]] + [0]
    skin.grid(p, normal, c, {bone: a * (1 - b) for bone, a, b in zip(bones[1:], past, past[1:])}, loop=True)


def ears(skin):
    """귀 뒤로 넘긴 머리 사이로 보이는 귀와 귀걸이."""
    b, a = np.meshgrid(np.linspace(0, math.pi / 2, 7), np.linspace(0, math.tau, 17)[:-1], indexing="ij")
    ball_ = np.stack([np.cos(b), np.sin(b) * np.cos(a), np.sin(b) * np.sin(a)], -1)
    turn, whole = np.meshgrid(np.linspace(0, math.tau, 11)[:-1], np.linspace(0, math.pi, 7), indexing="xy")
    drop = np.stack([np.sin(whole) * np.cos(turn), np.cos(whole), np.sin(whole) * np.sin(turn)], -1)
    for s in (1, -1):
        n = ball_ / v(1, 1.6, 1.1) * v(s, 1, 1)
        n = n / np.linalg.norm(n, axis=-1, keepdims=True)
        p = v(s * 0.425, 0.665, 0.0) + ball_ * v(s * 0.05, 0.088, 0.056) + ball_[..., 1:2] * v(s * 0.012, 0, 0.022)
        rim = smooth(0.9, 0.5, np.sin(b))
        skin.grid(p, n, tint(np.broadcast_to(rgb(0xFFD3C6), p.shape), 0.55 * rim, 0xDC8480), {}, loop=True)
        skin.grid(v(s * 0.452, 0.525, -0.012) + drop * v(0.02, 0.038, 0.02) * (1 - 0.35 * drop[..., 1:2]), drop, tint(np.broadcast_to(rgb(0x9A63E6), drop.shape), smooth(0.2, 1, drop[..., 1]), 0xF0DCFF), {}, loop=True)


def visage(name):
    """매끈한 얼굴과 그림처럼 또렷한 눈매, 긴 머리. 결이 뭉개지지 않게 찰흙이 아니라 면으로 바로 짠다."""
    skin = Skin()
    face(skin)
    ears(skin)
    tresses(skin)
    skin.done(name)


def head(k):
    p = k.p
    gold = k.mix(0xC98F2E, 0xFFDE82, 0.12)
    k.limb("Chest", "Head", soft=0.05)
    k.add(tube(p, [(0, 0.1, 0), (0, 0.28, -0.02), (0, 0.5, -0.04)], [0.1, 0.082, 0.1]), k.mix(0xF0B8A8, 0xFAD2C2, 0.5, 0.6))
    k.on("Head")
    roots(k)
    k.on("Head")
    # 쓸어 넘긴 머리를 여민 꽃. 꽃잎은 비스듬히 앞을 본다.
    for at, size in (((-0.505, 0.955, -0.165), 1.0), ((-0.555, 0.815, -0.06), 0.66)):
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
print("모두", sum(len(o.data.polygons) for o in made), "삼각형")
export(out)
if view:
    picture(view[0], {"Ari": (0, 0), "AriHead": (0, 0), "AriArms": (4, 0)}, (0.35, 1.6, 3.4))
