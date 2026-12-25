"""바람의 정령 팔랑. 공주의 얼굴과 팔에 깃옷을 입히고, 다리 대신 회오리로 떠 있게 한다. 바닥은 -1.8이고 앞은 -z다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/palang.py -- game/assets/palang.glb

얼굴과 팔은 ari_base.blend에서 가져와 눈과 장갑의 색을 바꾼다. 머리카락과 깃은 한 가닥씩 면으로 엮고, 몸옷과 회오리는 찰흙으로 빚는다.
머리 위의 고리, 몸을 도는 바람, 꽃은 게임이 뼈에 붙여 그린다. 날개는 편 채로 만들고 게임이 접는다.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from princess import *

WHITE, PALE, SKY, MINT, TEAL, CORAL, GOLD = 0xF7FCFF, 0xCDEBFA, 0x6CC4F2, 0x72EBCF, 0x2FAEB4, 0xF2705C, 0xF2C04A

BONES = {
    "Hips": (None, (0, 0.36, -0.04)),
    "Tail1": ("Hips", (0, 0.05, 0)), "Tail2": ("Tail1", (0, -0.6, 0.02)), "Tail3": ("Tail2", (0.03, -1.2, 0.06)),
    "SkirtR": ("Hips", (0.24, 0.38, -0.05)), "SkirtB": ("Hips", (0, 0.38, 0.17)), "SkirtL": ("Hips", (-0.24, 0.38, -0.05)), "SkirtF": ("Hips", (0, 0.38, -0.27)),
    "Spine": ("Hips", (0, 0.56, -0.1)), "Chest": ("Spine", (0, 0.84, -0.06)),
    "Head": ("Chest", (0, 1.37, 0.1)),
    "Crest": ("Head", (0, 1.96, -0.06)),
    "Hair1": ("Head", (0, 1.5, 0.3)), "Hair2": ("Hair1", (0, 1.0, 0.46)), "Hair3": ("Hair2", (0, 0.45, 0.62)),
}
for s, end in ((1, "R"), (-1, "L")):
    BONES |= {
        "Arm" + end: ("Chest", (s * 0.255, 1.19, 0.095)), "Fore" + end: ("Arm" + end, (s * 0.74, 1.19, 0.095)), "Hand" + end: ("Fore" + end, (s * 1.225, 1.19, 0.095)),
        "Wing" + end: ("Chest", (s * 0.14, 1.04, 0.26)), "Tip" + end: ("Wing" + end, (s * 0.98, 1.54, 0.42)), "Plume" + end: ("Tip" + end, (s * 1.66, 1.68, 0.46)),
        "Lock" + end: ("Head", (s * 0.27, 1.42, -0.05)), "Curl" + end: ("Lock" + end, (s * 0.32, 0.98, -0.16)),
        "Sash" + end: ("Spine", (s * 0.08, 0.46, 0.2)), "Bow" + end: ("Sash" + end, (s * 0.24, 0.0, 0.4)),
    }


# ---- 한 가닥씩 엮기

class Weave:
    """가닥과 깃을 모아 한 물체로 만든다. 저마다 뼈를 따르는 비율이 있다."""

    def __init__(self):
        self.points, self.normals, self.colors, self.faces, self.holds = [], [], [], [], []

    def sheet(self, grid, color, hold, out):
        """(줄, 칸, 3)의 점을 잇는 면. 가운데가 out 쪽을 본다."""
        rows, across = grid.shape[:2]
        up, over = np.gradient(grid, axis=0), np.gradient(grid, axis=1)
        normal = np.cross(up, over)
        normal /= np.maximum(np.linalg.norm(normal, axis=2, keepdims=True), 1e-9)
        # 끝이 한 점으로 모이면 방향이 없으므로 앞줄의 것을 쓴다.
        for r in range(rows):
            if np.linalg.norm(over[r], axis=1).max() < 1e-6:
                normal[r] = normal[1 if r == 0 else r - 1]
        flip = np.sum(normal * out) < 0
        first = sum(map(len, self.points))
        for r in range(rows - 1):
            for i in range(across - 1):
                a, b = first + r * across + i, first + (r + 1) * across + i
                self.faces.append((a, a + 1, b + 1, b) if flip else (a, b, b + 1, a + 1))
        self.normals.append((-normal if flip else normal).reshape(-1, 3))
        self.points.append(grid.reshape(-1, 3))
        self.colors.append(color.reshape(-1, 3))
        self.holds.append(hold)

    def add(self, grid, color, hold, out):
        clay = Clay(grid.reshape(-1, 3).astype(np.float32), BONES)
        hold(clay)
        self.sheet(grid, color, clay.hold, out)

    def done(self, name, rig):
        at, out, color, hold = (np.concatenate(a) for a in (self.points, self.normals, self.colors, self.holds))
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata([(x, -z, y) for x, y, z in at.tolist()], [], self.faces)
        mesh.shade_smooth()
        mesh.normals_split_custom_set_from_vertices([(x, -z, y) for x, y, z in out.tolist()])
        paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
        paint.data.foreach_set("color", np.concatenate([np.clip(color, 0, 1), np.ones((len(at), 1))], 1).astype(np.float32).ravel())
        mesh.color_attributes.active_color = paint
        thing = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(thing)
        hold = np.where(hold < np.sort(hold, 1)[:, -4][:, None], 0, hold)
        hold /= hold.sum(1, keepdims=True)
        for n, bone in enumerate(BONES):
            group = thing.vertex_groups.new(name=bone)
            for i in np.nonzero(hold[:, n] > 0.01)[0]:
                group.add([int(i)], float(hold[i, n]), "REPLACE")
        thing.parent = rig
        thing.modifiers.new("Skeleton", "ARMATURE").object = rig
        made.append(thing)


def unit(a):
    return a / np.maximum(np.linalg.norm(a, axis=-1, keepdims=True), 1e-9)


def curve(path, count):
    """점들을 모두 지나는 매끈한 곡선."""
    p = np.array(path, float)
    p = np.concatenate([[2 * p[0] - p[1]], p, [2 * p[-1] - p[-2]]])
    out = []
    for u in np.linspace(0, len(path) - 1, count):
        i = min(int(u), len(path) - 2)
        a, b, c, d = p[i:i + 4]
        t = u - i
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t**3))
    return np.array(out)


def shades(t, colors):
    """0에서 1까지 고르게 놓인 색들 사이."""
    stops = np.array([rgb(c) for c in colors])
    return np.stack([np.interp(t, np.linspace(0, 1, len(colors)), stops[:, i]) for i in range(3)], -1)


def feather(w, root, tip, wide, hold, colors=(WHITE, SKY, MINT), face=(0, 0, -1), bend=0.0, sag=(0, 0, 0), rows=9, back=True):
    """깃 하나. face 쪽으로 볼록하고, 끝이 bend만큼 face 쪽으로 휜다. sag는 가운데가 처지는 쪽이다."""
    root, tip, face = (np.array(a, float) for a in (root, tip, face))
    long = np.linalg.norm(tip - root)
    t = np.linspace(0, 1, rows)[:, None]
    line = root + (tip - root) * t + np.array(sag) * (4 * t * (1 - t)) + unit(face) * bend * long * t**2
    way = unit(np.gradient(line, axis=0))
    out = unit(face - way * (way @ face)[:, None])
    side = np.cross(way, out)
    # 뿌리는 좁고, 끝은 둥글다가 살짝 뾰족하다.
    half = wide * np.sqrt(np.clip(1 - np.abs(2 * t**0.72 - 1) ** 2.6, 0, 1)) * (0.78 + 0.22 * t)
    half[0] = wide * 0.22
    for u, lift, facing in ((np.linspace(-1, 1, 5), 0.012, 1), (np.linspace(-1, 1, 3), 0.004, -1)):
        if facing < 0 and not back:
            continue
        # 깃대가 솟고 두 깃가지가 비스듬히 눕는다.
        arch = 0.012 * (1 - t) * np.exp(-((u / 0.2) ** 2)) - 0.26 * half * np.abs(u) ** 1.5
        grid = line[:, None] + side[:, None] * (half * u)[..., None] + out[:, None] * (arch + facing * lift * (1 - u**2))[..., None]
        color = shades(np.broadcast_to(t, (rows, len(u))), colors)
        # 겹쳐 덮이는 뿌리는 그늘지고, 가장자리는 밝다.
        color = color * (0.60 + 0.40 * smooth(0.0, 0.45, t))[..., None] * (0.90 + 0.14 * np.abs(u))[None, :, None]
        shaft = np.exp(-((u / 0.18) ** 2))[None, :, None] * 0.45 * (1 - 0.6 * t)[..., None]
        color = color * (1 - shaft) + rgb(WHITE) * shaft
        w.add(grid, color * (1 if facing > 0 else 0.72), hold, out[rows // 2] * facing)


def lock(w, path, wide, hold, colors, thick=0.42, seed=0.0, rows=15, axis=(0, 0.08), root=0.55):
    """머리카락 한 뭉치. 겉에 결이 파이고, 뿌리와 끝이 가늘다. axis는 머리가 도는 축의 (x, z)다."""
    line = curve(path, rows)
    t = np.linspace(0, 1, rows)
    way = unit(np.gradient(line, axis=0))
    out = line - np.array([axis[0], 0, axis[1]])
    # 정수리에서는 위가 바깥이다.
    out[:, 1] = np.maximum(line[:, 1] - 1.70, 0) * 1.4
    out = unit(out - way * np.sum(out * way, 1)[:, None])
    side = np.cross(way, out)
    girth = wide * (root + (1 - root) * smooth(0, 0.35, t)) * np.sqrt(np.clip(1 - smooth(0.5, 1.02, t) ** 1.5, 0, 1))
    girth[-1] = 0
    sides = 12
    a = np.linspace(0, math.tau, sides + 1)
    groove = np.where(np.arange(sides + 1) % 2 == 0, 1.0, 0.80)
    ring = np.cos(a)[None, :, None] * side[:, None] + np.sin(a)[None, :, None] * out[:, None] * thick
    grid = line[:, None] + ring * (girth[:, None] * groove)[..., None]
    color = shades(np.broadcast_to(t[:, None], grid.shape[:2]), colors)
    glow = 0.5 + 0.5 * np.sin(a)
    # 결의 골과 안쪽은 어둡고, 휘어 넘어가는 자리는 윤이 난다.
    color = color * (np.where(groove < 1, 0.62, 1.04) * (0.55 + 0.45 * glow))[None, :, None]
    shine = 0.30 * np.exp(-(((t - 0.22 - 0.03 * math.sin(seed * 7)) / 0.07) ** 2))[:, None] * (groove == 1) * glow
    color = color * (1 - shine[..., None]) + rgb(0xE6FBFF) * shine[..., None]
    # 관의 겉은 저마다 바깥을 본다.
    half = sides // 2
    w.add(grid[:, : half + 1], color[:, : half + 1], hold, np.broadcast_to(out[:, None], grid[:, : half + 1].shape))
    w.add(grid[:, half:], color[:, half:], hold, np.broadcast_to(-out[:, None], grid[:, half:].shape))


# ---- 머리카락

SKULL, ROUND = np.array([0, 1.695, 0.02]), np.array([0.252, 0.300, 0.268])


def on_skull(turn, down, puff=1.0):
    """정수리에서 down도 내려오고 앞에서 turn도 돌아간 두상 위의 자리."""
    turn, down = math.radians(turn), math.radians(down)
    return SKULL + ROUND * puff * np.array([math.sin(down) * math.sin(turn), math.cos(down), -math.sin(down) * math.cos(turn)])


def hair(w):
    """가운데 가르마에서 갈라져 이마를 비켜 흐르고, 바람에 물결치며 등을 덮는다."""
    tone = (0x4AA6E4, 0x63BDEE, 0x6CCBE8, 0x6FDCD6, 0x7CF0CB)
    pale = (0x62B8EC, 0x86D2F4, 0x8CE0EC, 0x8AEBDA, 0xA4F8DC)
    for s, end in ((1, "R"), (-1, "L")):
        # 앞머리: 가르마에서 솟았다가 관자놀이로 넘어가, 어깨 앞으로 길게 흐른다.
        front = lambda k: k.limb("Head", "Lock" + end, "Curl" + end, soft=0.16)
        for i, (turn, wide, low, away, lead, tint) in enumerate((
            (62, 0.066, 1.38, 0.10, 0.0, pale), (72, 0.078, 0.62, 0.17, 0.02, tone), (82, 0.076, 0.44, 0.24, 0.05, pale), (92, 0.080, 0.70, 0.32, 0.10, tone),
        )):
            root = np.array([s * 0.006, 1.975 - 0.004 * i, -0.105 + 0.05 * i])
            path = [root, on_skull(s * (18 + 12 * i), 34, 1.05), on_skull(s * (turn - 14), 66, 1.05), on_skull(s * turn, 96, 1.02)]
            if i == 0:
                # 뺨 옆에서 바깥으로 휘어 끝나는 짧은 가닥
                path += [(s * 0.232, 1.50, -0.135), (s * 0.300, low, -0.185)]
            else:
                wave = 0.035
                path += [(s * (0.245 + 0.01 * i), 1.42, -0.09 + lead), (s * (0.275 + wave), 1.18, -0.13 + lead), (s * (0.275 + away * 0.3), 0.95, -0.21 + lead), (s * (0.30 + away * 0.75), (0.95 + low) / 2 - 0.05, -0.20 + lead), (s * (0.27 + away * 1.5), low, -0.26 + lead)]
            lock(w, path, wide, front, tint, seed=i + s, rows=11 if i == 0 else 20)
        # 뒷머리: 두상을 덮고 내려와 끝에서 바깥으로 말린다.
        back = lambda k: k.limb("Head", "Hair1", "Hair2", "Hair3", soft=0.2)
        for row, (count, puff, wide, low, reach) in enumerate(((7, 1.0, 0.105, 0.02, 0.0), (6, 1.05, 0.092, 0.28, 0.05), (4, 1.09, 0.070, 0.55, 0.09))):
            for i in range(count):
                q = (i + 0.5 * (row % 2) + 0.15) / count
                turn = 98 + 80 * q
                wave = 0.05 * math.sin(i * 2.1 + row)
                x = math.sin(math.radians(turn)) * 0.9 + 0.08
                drop = low + 0.30 * (1 - q) + 0.10 * math.sin(i * 1.7 + row * 2 + s)
                path = [(s * 0.008, 1.985 - 0.02 * q, -0.02 + 0.14 * q), on_skull(s * (turn * 0.8), 36, puff), on_skull(s * turn, 72, puff), on_skull(s * turn, 104, puff),
                        (s * (0.23 * x + 0.03), 1.32, 0.24 + 0.08 * q + reach), (s * (0.25 * x + 0.05 + wave), 1.02, 0.36 + 0.10 * q + reach),
                        (s * (0.36 * x + 0.05 - wave), 0.68, 0.44 + 0.12 * q + reach), (s * (0.46 * x + 0.06 + wave), 0.68 - (0.68 - drop) * 0.62, 0.50 + 0.14 * q + reach), (s * (0.62 * x + 0.14 + wave), drop, 0.64 + 0.18 * q + reach)]
                lock(w, path, wide, back, (tone, pale)[(i + row) % 2], thick=0.5, seed=i + row * 3 + s, rows=21)
        # 귀 위의 작은 날개
        for i, (x, y, z, wide) in enumerate(((0.62, 1.70, 0.24, 0.042), (0.63, 1.82, 0.23, 0.048), (0.60, 1.95, 0.20, 0.050), (0.53, 2.07, 0.16, 0.050), (0.43, 2.15, 0.11, 0.044))):
            feather(w, (s * 0.262, 1.63 + 0.022 * i, -0.005), (s * x, y, z), wide, lambda k: k.on("Head"), (WHITE, WHITE, PALE), face=(s * 0.55, 0.1, -1), sag=(s * 0.02, -0.03, -0.02), bend=-0.05)
        for i, (x, y, z) in enumerate(((0.44, 1.68, 0.06), (0.45, 1.77, 0.06), (0.42, 1.86, 0.05), (0.36, 1.92, 0.03))):
            feather(w, (s * 0.262, 1.62 + 0.025 * i, -0.03), (s * x, y, z), 0.040, lambda k: k.on("Head"), (WHITE, WHITE, WHITE), face=(s * 0.55, 0.1, -1), back=False)
    # 정수리의 볏
    for x, y, z, wide in ((-0.17, 2.13, 0.03, 0.050), (0.17, 2.13, 0.03, 0.050), (-0.09, 2.22, 0.02, 0.055), (0.09, 2.22, 0.02, 0.055), (0, 2.29, -0.02, 0.060)):
        feather(w, (x * 0.25, 1.95, -0.09), (x, y, z), wide, lambda k: k.on("Crest"), (WHITE, WHITE, PALE), face=(x, 0.1, -1), bend=-0.08)


# ---- 깃옷

def ring_of(count, shift=0.0):
    """앞에서부터 도는 각도의 (옆, 앞뒤)."""
    return [(math.sin(a), -math.cos(a)) for a in (math.tau * (i + shift) / count for i in range(count))]


def dress(w):
    """어깨 깃과 목깃, 소맷부리, 꽃잎처럼 겹친 깃치마와 등의 리본."""
    chest = lambda k: k.on("Chest")
    for row, (y, wide, deep, drop, out, count, size, colors) in enumerate((
        (1.215, 0.150, 0.125, 0.235, 0.130, 20, 0.050, (WHITE, PALE, SKY)), (1.255, 0.115, 0.105, 0.185, 0.115, 18, 0.046, (WHITE, WHITE, PALE)), (1.290, 0.085, 0.085, 0.130, 0.095, 16, 0.040, (WHITE, WHITE, WHITE)),
    )):
        for c, d in ring_of(count, 0.5 * (row % 2)):
            # 가슴 쪽은 앞으로 나온 몸을 따라 덮는다.
            lean = 0.05 + (-0.115 if d < 0 else 0.0) * abs(d)
            feather(w, (c * wide, y, 0.075 + d * deep), (c * (wide + out), y - drop, lean + d * (deep + out * (1.0 if d < 0 else 0.7))), size, chest, colors, face=(c, 0.55, d), sag=(c * 0.03, 0.035, d * 0.03), rows=7, back=False)
    for c, d in ring_of(13):
        # 목을 두르고 바깥으로 젖혀지는 깃. 턱에 닿지 않게 앞은 낮다.
        high = 0.125 - 0.075 * max(-d, 0)
        feather(w, (c * 0.095, 1.30, 0.075 + d * 0.085), (c * 0.180, 1.33 + high, 0.085 + d * 0.165), 0.034, chest, (WHITE, WHITE, PALE), face=(c, 0.1, d), bend=0.10, rows=7)
    for s, end in ((1, "R"), (-1, "L")):
        fore = lambda k: k.limb("Arm" + end, "Fore" + end, "Hand" + end, soft=0.06)
        for row, (x, r, out, long, count, colors) in enumerate(((0.52, 0.072, 0.095, 0.19, 10, (WHITE, SKY, MINT)), (0.54, 0.070, 0.055, 0.13, 9, (WHITE, WHITE, PALE)))):
            for c, d in ring_of(count, 0.5 * row):
                feather(w, (s * x, 1.18 + c * r, 0.092 + d * r), (s * (x - long), 1.175 + c * (r + out), 0.092 + d * (r + out)), 0.036, fore, colors, face=(s * 0.3, c, d), rows=7)
        # 등의 리본. 두 갈래가 길게 나부낀다.
        sash = lambda k: k.limb("Spine", "Sash" + end, "Bow" + end, soft=0.1)
        feather(w, (s * 0.02, 0.46, 0.22), (s * 0.30, 0.60, 0.34), 0.085, lambda k: k.on("Spine"), (CORAL, CORAL, 0xFF9B84), face=(0, 0.1, 1), sag=(0, 0.05, 0.03), rows=7)
        feather(w, (s * 0.03, 0.44, 0.22), (s * 0.44, -0.52, 0.62), 0.062, sash, (CORAL, CORAL, 0xFFB09C), face=(0, 0.4, 1), sag=(s * -0.03, 0, 0.08), rows=12)
    skirt = lambda k: k.skirt("Hips", "SkirtR", "SkirtB", "SkirtL", "SkirtF", top=0.36, low=-0.35)
    for row, (count, low, out, wide, colors) in enumerate(((15, -0.62, 0.30, 0.105, (SKY, SKY, MINT)), (14, -0.30, 0.31, 0.092, (WHITE, SKY, MINT)), (13, 0.02, 0.24, 0.078, (WHITE, WHITE, SKY)))):
        for i, (c, d) in enumerate(ring_of(count, 0.5 * (row % 2))):
            # 뒤로 갈수록 길어 옷자락이 된다.
            long = low - 0.22 * max(d, 0) - 0.04 * (i % 2)
            top = np.array([c * (0.195 + 0.012 * row), 0.41, -0.055 + d * (0.185 + 0.012 * row)])
            feather(w, top, (c * (0.20 + out), long, -0.03 + d * (0.20 + out + 0.12 * max(d, 0))), wide, skirt, colors, face=(c, 0.35, d), sag=(c * 0.085, 0.02, d * 0.085), bend=0.05, rows=10)


def wing(w, s, end):
    """세 마디 날개. 깃은 저마다 뼈 하나를 따라, 접으면 겹치고 펴면 부채처럼 벌어진다."""
    arm = np.array([(0.14, 1.04, 0.28), (0.55, 1.33, 0.40), (0.98, 1.54, 0.42), (1.36, 1.63, 0.44), (1.66, 1.68, 0.46), (1.90, 1.80, 0.46)])
    place = lambda q: curve(arm, 61)[int(round(q * 60))]
    bone_of = lambda q: "Wing" if q < 0.4 else "Tip" if q < 0.78 else "Plume"
    # 큰 깃, 가운뎃깃, 덮깃. 뒤로 갈수록 길다.
    for row, (count, long, wide, deep, colors) in enumerate((
        (17, 1.0, 0.098, 0.05, (PALE, SKY, 0x58B8EE, MINT)), (15, 0.62, 0.086, 0.015, (WHITE, PALE, SKY, SKY)), (15, 0.36, 0.076, -0.02, (WHITE, WHITE, WHITE, PALE)), (14, 0.20, 0.062, -0.05, (WHITE, WHITE, WHITE, WHITE)),
    )):
        for i in range(count):
            q = 0.10 + 0.90 * (i + 0.25 * row) / (count - 1 + 0.25 * row)
            q = min(q, 1.0)
            # 몸 쪽은 아래로, 끝은 바깥 위로 뻗는다.
            a = math.radians(-74 + 118 * q**1.75)
            size = long * (0.98 + 0.22 * math.sin(q * math.pi * 0.9)) * (1.0 if row == 0 else 0.95)
            at = place(q) + (0, -0.02, deep + 0.012 * (i % 2))
            tip = at + size * np.array([math.cos(a), math.sin(a), 0.10])
            name = bone_of(q)
            feather(w, at * (s, 1, 1), tip * (s, 1, 1), wide, lambda k: k.on(name + end), colors, face=(0, 0.12, -1), sag=(s * 0.05 * size, -0.05 * size, 0), rows=10 if row == 0 else 7, back=row < 2)


def spiral(w):
    """회오리를 감아 오르는 바람 자락."""
    follow = lambda k: k.limb("Hips", "Tail1", "Tail2", "Tail3", soft=0.16)
    for n in range(4):
        t = np.linspace(0, 1, 34)
        a = n * math.tau / 4 + t * 9.0
        y = -0.35 - 1.38 * t
        wide = whirl(y) * 1.13 + 0.02
        middle = np.stack([wander(y)[0] + np.cos(a) * wide, y, wander(y)[1] + np.sin(a) * wide], 1)
        tall = 0.055 * np.sin(np.pi * t) ** 0.6 * (1.1 - 0.5 * t)
        out = np.stack([np.cos(a), np.zeros_like(a), np.sin(a)], 1)
        u = np.array([-1.0, 0.0, 1.0])
        grid = middle[:, None] + (tall[:, None] * u)[..., None] * np.array([0, 1.0, 0]) + out[:, None] * (0.022 * (1 - u**2))[None, :, None]
        color = shades(np.broadcast_to(t[:, None], grid.shape[:2]), (WHITE, WHITE, PALE, 0xB8F6E6))
        w.add(grid, color, follow, np.broadcast_to(out[:, None], grid.shape))
        w.add(grid - out[:, None] * 0.012, color * 0.7, follow, np.broadcast_to(-out[:, None], grid.shape))


def whirl(y):
    """높이 y에서 회오리의 반지름."""
    return np.interp(y, (-1.80, -1.6, -1.2, -0.7, -0.2, 0.2, 0.42), (0.012, 0.06, 0.155, 0.255, 0.30, 0.235, 0.17))


def wander(y):
    """회오리의 가운데. 끝이 휘어 돈다."""
    low = np.clip((-0.6 - y) / 1.2, 0, 1)
    return 0.12 * low**2 * np.cos(low * 2.4), -0.05 * (y > 0) + 0.02 + 0.16 * low**2


def body(k):
    """몸옷과 허리띠, 보석, 회오리의 심."""
    p = k.p
    x, y, z = p.T
    k.limb("Hips", "Tail1", "Tail2", "Tail3", soft=0.16)
    mx, mz = wander(y)
    around, r = np.arctan2(z - mz, x - mx), np.hypot(x - mx, z - mz)
    low = np.clip((0.1 - y) / 1.9, 0, 1)
    groove = np.sin(around * 5 + y * 11 + 2.5 * low)
    wide = whirl(y) * (1 + 0.10 * groove)
    d = np.maximum(r - wide, np.maximum(y - 0.30, -1.80 - y)) * 0.6
    k.add(d, shades(low, (PALE, SKY, 0x5FD0E0, MINT)).astype(np.float32), 0.02)
    k.paint(0.75 * smooth(0.3, 0.95, groove) * (d < 0.03), WHITE)

    # 몸에 맞춘 깃빛 몸옷
    k.limb("Hips", "Spine", "Chest", soft=0.12)
    levels = (0.30, 0.44, 0.56, 0.68, 0.80, 0.92, 1.02, 1.12, 1.22, 1.30)
    half = np.interp(y, levels, (0.225, 0.205, 0.185, 0.182, 0.212, 0.240, 0.240, 0.215, 0.150, 0.088))
    front = np.interp(y, levels, (-0.275, -0.285, -0.290, -0.295, -0.318, -0.345, -0.330, -0.235, -0.110, -0.045))
    rear = np.interp(y, levels, (0.185, 0.140, 0.090, 0.075, 0.125, 0.185, 0.215, 0.232, 0.220, 0.180))
    across, along = x / half, (z - (front + rear) / 2) / ((rear - front) / 2)
    n = (np.abs(across) ** 2.3 + np.abs(along) ** 2.3 + 1e-9) ** (1 / 2.3)
    d = np.maximum((n - 1) * np.minimum(half, (rear - front) / 2), np.maximum(0.32 - y, y - 1.29)) * 0.8
    a = np.arctan2(x, -(z - (front + rear) / 2))
    k.add(d, k.mix(WHITE, PALE, 0.35), 0.02)
    # 앞의 세모꼴 하늘빛 천과 금실
    seam = np.abs(a) - np.interp(y, (0.36, 0.62, 0.98, 1.2), (0.16, 0.36, 0.66, 0.9))
    k.paint(smooth(0.01, -0.01, seam) * (d < 0.03), SKY)
    k.paint(smooth(0.030, 0.012, np.abs(seam)) * (d < 0.03), GOLD)
    for turn in (1.35, 2.0, 2.7):
        k.paint(0.75 * smooth(0.025, 0.008, np.abs(np.abs(a) - turn)) * (d < 0.03), TEAL)

    # 허리띠와 매듭
    k.on("Hips")
    loop = [(0.232 * math.sin(t), 0.425 - 0.035 * math.cos(t), -0.062 - 0.232 * math.cos(t)) for t in np.linspace(0, math.tau, 25)]
    k.add(tube(p, loop, [0.036] * 25), CORAL, 0.015)
    for lift in (-0.034, 0.034):
        k.add(tube(p, [(c * 1.03, q + lift, f * 1.03 + 0.002) for c, q, f in loop], [0.011] * 25), GOLD, 0.004)
    k.add(ball(p, (0, 0.390, -0.310), (0.15, 0.15, 0.07)), GOLD, 0.01)
    k.add(ball(p, (0, 0.390, -0.330), (0.105, 0.105, 0.08)), 0x35D6C4, 0.004)
    k.add(ball(p, (0, 0.46, 0.20), (0.11, 0.12, 0.10)), 0xD9503F, 0.01)
    # 목깃 앞의 옥구슬
    k.on("Chest")
    k.add(ball(p, (0, 1.255, -0.128), (0.135, 0.145, 0.060)), GOLD, 0.006)
    k.add(ball(p, (0, 1.255, -0.145), (0.098, 0.108, 0.070)), 0x35D6B8, 0.004)
    k.paint(smooth(0.024, 0.010, np.linalg.norm(p - v(-0.018, 1.278, -0.175), axis=1)), WHITE)
    # 날개의 뼈대
    for s, end in ((1, "R"), (-1, "L")):
        k.limb("Chest", "Wing" + end, "Tip" + end, "Plume" + end, soft=0.1)
        k.add(tube(p, [(s * 0.10, 0.98, 0.20), (s * 0.55, 1.33, 0.36), (s * 0.98, 1.55, 0.385), (s * 1.66, 1.69, 0.42), (s * 1.92, 1.81, 0.44)], [0.055, 0.058, 0.055, 0.045, 0.018]), WHITE, 0.03)
    # 머리카락 밑의 두상과 이마의 금강석
    k.on("Head")
    skull = ball(p, SKULL, ROUND * 1.94)
    k.add(np.maximum(skull, -ball(p, (0, 1.60, -0.24), (0.47, 0.50, 0.40))), 0x4AA0DA, 0.01)
    gem = np.abs(x) / 0.030 + np.abs(y - 1.760) / 0.052 + np.abs(z + 0.212) / 0.030 - 1
    k.add(gem * 0.022, 0xFFCF3E, 0.002)


# ---- 공주에게서 가져온 얼굴과 팔

def hsv(c):
    top, low = c.max(-1), c.min(-1)
    turn = np.degrees(np.arctan2(math.sqrt(3) * (c[..., 1] - c[..., 2]), 2 * c[..., 0] - c[..., 1] - c[..., 2])) % 360
    return turn, (top - low) / np.maximum(top, 1e-3), top


def sr(color):
    return np.array([(color >> s & 0xFF) / 255 for s in (16, 8, 0)], np.float32)


def over(a, b, t):
    t = np.clip(t, 0, 1)[..., None]
    return a * (1 - t) + b * t


SKIN = 0xF3C6B8


def tint_face(at, color):
    """눈동자는 옥빛, 눈썹은 푸른빛으로. 귀걸이와 목걸이와 뭉친 속눈썹은 살빛으로 지운다."""
    x, y, z = at.T
    side = np.abs(x)
    turn, full, light = hsv(color)
    skin = sr(SKIN) * (1.0 + 0.05 * smooth(1.45, 1.75, y) - 0.02)[:, None]
    tone = color * np.array([1.0, 1.02, 1.05], np.float32)
    gold = (turn > 27) & (turn < 80) & (full > 0.25) & (light < 0.95)
    tone = over(tone, skin, 1.0 * (gold | (y < 1.395) | (y < 1.545) & (z > 0.02)))
    # 눈꺼풀 선은 눈을 감싸는 타원 안에만 남긴다.
    e = ((side - 0.104) / 0.070) ** 2 + ((y - 1.596) / 0.050) ** 2
    tone = over(tone, skin, smooth(1.0, 1.16, e) * smooth(2.6, 2.1, e) * (z < -0.03))
    tone = over(tone, skin, smooth(0.70, 0.50, light) * ((np.abs(y - 1.652) < 0.012) & (side > 0.115) & (z < 0)))
    blue = (turn > 180) & (turn < 252) & (full > 0.22) & (np.abs(y - 1.592) < 0.05) & (side < 0.19)
    glow = np.clip((light - 0.22) / 0.62 + 0.30 * smooth(1.60, 1.565, y), 0, 1)
    tone = np.where(blue[:, None], over(over(np.tile(sr(0x07505E), (len(at), 1)), sr(0x1FB9B8), glow * 1.7), sr(0x9CFFE2), (glow - 0.58) * 2.2), tone)
    tone = over(tone, sr(0x3C7FA8), smooth(0.84, 0.49, light) * ((y > 1.655) & (y < 1.73) & (z < -0.04)))
    # 눈두덩의 옅은 하늘빛 화장과 볼의 홍조
    lid = np.exp(-(((side - 0.112) / 0.05) ** 2 + ((y - 1.648) / 0.012) ** 2)) * (z < -0.04) * smooth(0.6, 0.8, light)
    tone = over(tone, sr(0x8CCFE8), 0.42 * lid)
    return over(tone, sr(0xF08F88), 0.32 * np.exp(-(((side - 0.118) / 0.042) ** 2 + ((y - 1.512) / 0.022) ** 2)) * (z < -0.05))


def tint_arms(at, color):
    """장갑은 손목으로 갈수록 하늘빛이 되고, 보라와 금빛 띠는 옥빛이 된다."""
    side = np.abs(at[:, 0])
    turn, full, light = hsv(color)
    glove = (side > 0.44) & (side < 1.20) & ~((turn < 32) | (turn > 335))
    grey = np.clip(light * 1.12, 0, 1)[:, None]
    cloth = grey * over(np.tile(sr(0xFAFDFF), (len(at), 1)), sr(0x8FD6F4), smooth(0.62, 1.2, side))
    tone = np.where(glove[:, None], cloth, color * np.array([1.0, 1.02, 1.05], np.float32))
    band = (turn > 225) & (turn < 330) & (full > 0.22) | (turn > 30) & (turn < 75) & (full > 0.3)
    return np.where(band[:, None], np.clip(light * 1.3, 0, 1)[:, None] * sr(0x57CFCB), tone)


def only(o, keep):
    """keep인 정점만 남긴다."""
    import bmesh
    m = bmesh.new()
    m.from_mesh(o.data)
    m.verts.ensure_lookup_table()
    bmesh.ops.delete(m, geom=[m.verts[int(i)] for i in np.nonzero(~keep)[0]], context="VERTS")
    m.to_mesh(o.data)
    m.free()


def hang(o, rig):
    """공주의 뼈대에서 팔랑의 뼈대로 옮긴다. 이름이 같은 뼈는 자리도 같다."""
    o.parent = rig
    o.modifiers["Skeleton"].object = rig
    for group in [g for g in o.vertex_groups if g.name not in BONES]:
        o.vertex_groups.remove(group)


out, = sys.argv[sys.argv.index("--") + 1:]
rig = skeleton(BONES)
base = princess()
girl, arms = base["AriFace"], base["AriBody"]
p = points(girl)
only(girl, p[:, 1] > 1.27)
p = points(girl)
# 귀걸이는 턱선 안으로 밀어 넣는다.
drop = (p[:, 1] < 1.535) & (p[:, 2] > 0.03)
p[drop, 0] = np.clip(p[drop, 0], -0.150, 0.150)
girl.data.vertices.foreach_set("co", np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1).ravel())
girl.data.update()
p = points(arms)
only(arms, (p[:, 1] > 1.0) & (np.abs(p[:, 0]) > 0.17))
dye(girl, tint_face)
dye(arms, tint_arms)
hang(girl, rig)
hang(arms, rig)
sculpt("Palang", body, (-2.1, -1.95, -0.62), (2.1, 2.2, 0.75), 0.016, 15000, BONES)
join("PalangFace", visage(girl, rig, (0xEFB9AE, 0xE4BDBB, 0xD3C3CB, 0xCBC8D4, 0xE0C3C3, 0xF0BFB3, 0x1A2C40, 0x12202E)), rig)
join("PalangArms", [arms], rig)
strands = Weave()
hair(strands)
dress(strands)
spiral(strands)
for s, end in ((1, "R"), (-1, "L")):
    wing(strands, s, end)
strands.done("PalangHair", rig)
bpy.data.objects.remove(base["AriHair"])
bpy.data.objects.remove(base["Skeleton"])
export_dressed(out)
