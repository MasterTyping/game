"""수정 골렘 반짝. 온실의 돌을 단단히 쌓고 이어 붙인 자리에 금과 이끼를 채운 몸에, 받은 모형에서 떼어 낸 수정을 한쪽 어깨에만 심는다.

받은 모형(CREDITS.md)은 저장소에 두지 않는다. 팔다리의 굵기와 수정의 모양만 재어 쓰고, 근육과 얼굴과 온몸의 가시는 쓰지 않는다.
Blender MCP의 `execute_blender_code_for_cli`에서 이 파일을 `__file__`과 함께 `exec`하고 `carve(받은_모형.glb, 중간.blend)`와 `finish(중간.blend, golem.glb)`를 따로 부른다. 한 번에 부르면 120초를 넘는다. 대화의 얼굴은 `portraits(golem.glb, portraits/)`가 찍는다.
좌표는 게임의 것(위가 y, 앞이 -z, 오른손이 +x, 단위는 미터)이다. 뼈의 자리는 `golem.rs`의 상수와 같아야 한다.
"""
import math
import os
import sys

import bmesh
import bpy
import numpy as np
import openvdb as vdb
from mathutils import Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cast

FLOOR, TALL, STEP = -1.7, 3.75, 0.0115
# 굽기는 키가 1쯤인 모형에 맞춰져 있다(`cast.py`).
SMALL = 0.25
CORE, EYE = (0.0, 0.42, -0.34), (0.0, 1.47, -0.74)
BONES = {
    "Hips": (None, (0, -0.1, 0)), "Chest": ("Hips", (0, 0.15, 0.12)), "Head": ("Chest", (0, 1.25, -0.25)), "Core": ("Chest", CORE),
    "Eye": ("Head", EYE), "Lid": ("Head", EYE),
    "Shard1": ("Chest", (-1.42, 2.25, 0.05)), "Shard2": ("Chest", (-0.42, 2.72, 0.30)), "Shard3": ("Chest", (0.86, 1.98, 0.30)),
}
for s, e in ((1, "R"), (-1, "L")):
    BONES |= {"Arm" + e: ("Chest", (s * 1.05, 1.08, 0.05)), "Fore" + e: ("Arm" + e, (s * 1.45, 0.52, 0.05)),
              "Thigh" + e: ("Hips", (s * 0.48, -0.22, 0.0)), "Shin" + e: ("Thigh" + e, (s * 0.60, -0.82, 0.02)), "Foot" + e: ("Hips", (s * 0.62, -1.36, 0.06))}


def rgb(c):
    v = np.array([c >> 16 & 255, c >> 8 & 255, c & 255]) / 255
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4)


def mix(a, b, t):
    return a + (b - a) * np.clip(t, 0, 1)[..., None]


def noise(p, size, seed):
    """0에서 1까지의 부드러운 얼룩."""
    q = p / size + seed * 7.31
    cell = np.floor(q).astype(np.int64)
    f = (q - cell).astype(np.float32)
    f = f * f * (3 - 2 * f)
    out = np.zeros(p.shape[:-1], np.float32)
    for corner in np.ndindex(2, 2, 2):
        c = cell + np.array(corner)
        h = (c[..., 0] * 73856093 ^ c[..., 1] * 19349663 ^ c[..., 2] * 83492791 ^ seed * 2654435) & 0xFFFFFF
        h = (h * 1103515245 + 12345) >> 7 & 0xFFFF
        out += np.prod(np.where(np.array(corner) == 1, f, 1 - f), axis=-1) * (h / 65535.0).astype(np.float32)
    return out


# ---- 받은 모형에서 재는 것

class Source:
    def __init__(self, path):
        o = cast.bring(path)
        p = cast.read(o.data.vertices, "co", 3)
        o.data.calc_loop_triangles()
        t = np.empty(len(o.data.loop_triangles) * 3, np.int32)
        o.data.loop_triangles.foreach_get("vertices", t)
        self.t = t.reshape(-1, 3)
        self.p = np.c_[p[:, 0], p[:, 2] - p[:, 2].min(), -p[:, 1]] * TALL + (0, FLOOR, 0)
        bpy.data.objects.remove(o)

    def girth(self, low, high, inner, outer):
        """오른쪽 팔다리 한 단의 (가운데 x, 반폭, 가운데 z, 반폭). 튀어나온 가시는 빼고 잰다."""
        x, y, z = self.p.T
        on = (y >= low) & (y < high) & (x > inner) & (x < outer)
        a, b = np.percentile(self.p[on][:, [0, 2]], (6, 94), axis=0)
        return (a[0] + b[0]) / 2, (b[0] - a[0]) / 2, (a[1] + b[1]) / 2, (b[1] - a[1]) / 2

    def spikes(self, count):
        """몸에서 솟은 수정을 큰 것부터 떼어, 뿌리가 원점이고 끝이 (0, 1, 0)인 점들로 돌려준다."""
        step, thin = 0.016, 0.10
        def level(v, tris, quads):
            return vdb.FloatGrid.createLevelSetFromPolygons(v.astype("f4"), triangles=tris.astype("u4"), quads=quads.astype("u4"), transform=vdb.createLinearTransform(step), halfWidth=thin / step + 3)
        none = np.zeros((0, 3), "u4"), np.zeros((0, 4), "u4")
        v, _, q = level(self.p, self.t, none[1]).convertToPolygons(isovalue=-thin)
        v, _, q = level(v, none[0], q).convertToPolygons(isovalue=thin)
        low = np.floor(self.p.min(0) / step).astype(int) - 2
        size = np.ceil(self.p.max(0) / step).astype(int) + 3 - low
        far = np.empty(size, "f4")
        level(v, none[0], q).copyToArray(far, ijk=tuple(int(i) for i in low))
        at = (self.p / step).round().astype(int) - low
        out = far[at[:, 0], at[:, 1], at[:, 2]] > 0.03
        e = np.concatenate([self.t[:, :2], self.t[:, 1:], self.t[:, [2, 0]]])
        e = e[out[e].all(1)]
        label = np.arange(len(self.p))
        while True:
            floor = np.minimum(label[e[:, 0]], label[e[:, 1]])
            new = label.copy()
            np.minimum.at(new, label[e[:, 0]], floor)
            np.minimum.at(new, label[e[:, 1]], floor)
            while (new[new] != new).any():
                new = new[new]
            if (new == label).all():
                break
            label = new
        found = []
        for k, n in zip(*np.unique(label[out], return_counts=True)):
            if n < 120:
                continue
            q = self.p[(label == k) & out]
            h = far[tuple(((q / step).round().astype(int) - low).T)]
            tip, root = q[h.argmax()], q[h < h.min() + 0.02].mean(0)
            long = np.linalg.norm(tip - root)
            way = (tip - root) / long
            side = np.cross(way, (0.31, 0.2, 0.93))
            side /= np.linalg.norm(side)
            local = (q - root) @ np.c_[side, way, np.cross(side, way)] / long
            wide = np.percentile(np.hypot(local[:, 0], local[:, 2]), 90)
            # 짧고 뭉툭한 것은 여러 개가 붙은 덩어리다.
            if 0.12 < wide < 0.42:
                found.append((long, local))
        found.sort(key=lambda f: -f[0])
        assert len(found) >= count, len(found)
        return [local for _, local in found[:count]]


# ---- 돌

class Stone:
    """모서리를 고르지 않게 쳐 낸 돌 하나."""

    def __init__(self, at, half, seed, turn=0.0, tilt=0.0):
        r = np.random.default_rng(seed)
        self.at, self.half, self.seed = np.array(at, float), np.array(half, float), seed
        a, b, c = np.radians(r.uniform(-2.6, 2.6, 3)) + (0, turn, tilt)
        rx = np.array([[1, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]])
        ry = np.array([[math.cos(b), 0, math.sin(b)], [0, 1, 0], [-math.sin(b), 0, math.cos(b)]])
        rz = np.array([[math.cos(c), -math.sin(c), 0], [math.sin(c), math.cos(c), 0], [0, 0, 1]])
        self.turn = rz @ ry @ rx
        small = self.half.min()
        # 귀퉁이 여덟과 모서리 열둘을 깎는 깊이
        self.cuts = []
        for x, y, z in np.ndindex(3, 3, 3):
            n = np.array((x, y, z)) - 1.0
            if np.abs(n).sum() < 2:
                continue
            deep = r.uniform(0.012, 0.045) if np.abs(n).sum() == 2 else r.uniform(0.03, 0.10)
            if r.random() < 0.14:
                deep *= 2.6
            n /= np.linalg.norm(n)
            self.cuts.append((n, np.abs(n) @ self.half - min(deep, small * 0.6)))

    def sdf(self, p):
        """(거리, 모서리에 가까운 정도)."""
        q = (p - self.at) @ self.turn
        d = np.full(p.shape[:-1], -9.0, "f4")
        second = d.copy()
        planes = [(n * s, self.half[i]) for i, n in enumerate(np.eye(3)) for s in (1, -1)] + self.cuts
        for n, w in planes:
            h = (q @ n - w).astype("f4")
            second = np.maximum(second, np.minimum(d, h))
            d = np.maximum(d, h)
        return d, np.clip(1 + (second - d) / 0.035, 0, 1)


class Part:
    """뼈 하나에 붙는 덩어리. 돌 사이는 안쪽 돌심이 메워 속이 비치지 않는다."""

    def __init__(self, gilt):
        self.stones, self.cores, self.cuts, self.gold, self.gilt, self.box = [], [], [], [], gilt, None

    def course(self, low, high, x, w, z, d, across=1, deep=1, seed=0, shift=0.0, gap=0.024):
        """한 단. across와 deep은 옆과 앞뒤로 나눈 돌의 수이고, shift는 줄눈을 어긋나게 하는 비율이다."""
        r = np.random.default_rng(seed)
        self.cores.append(((x, (low + high) / 2, z), (w - 0.065, (high - low) / 2 + 0.01, d - 0.065)))
        for k in range(deep):
            cut = np.r_[0, np.sort(np.clip((np.arange(1, across) + shift + r.uniform(-0.12, 0.12, across - 1)) / across, 0.12, 0.88)), 1]
            for i in range(across):
                a, b = x - w + 2 * w * cut[i], x - w + 2 * w * cut[i + 1]
                c, e = z - d + 2 * d * k / deep, z - d + 2 * d * (k + 1) / deep
                push = r.uniform(-0.022, 0.03)
                front = -1 if k == 0 else 1
                self.stones.append(Stone(((a + b) / 2, (low + high) / 2, (c + e) / 2 + front * push), ((b - a - gap) / 2, (high - low - gap) / 2, (e - c - gap) / 2), seed * 31 + k * 7 + i))

    def stone(self, at, half, seed, turn=0.0, tilt=0.0):
        self.stones.append(Stone(at, half, seed, math.radians(turn), math.radians(tilt)))

    @staticmethod
    def pits(p):
        """정 자국과 실금. 파인 깊이(미터)다."""
        crack = 1 - np.clip(np.abs(noise(p, 0.21, 21) - 0.5) * 14, 0, 1)
        return noise(p * (1, 2.6, 1), 0.075, 4) * 0.018 + noise(p, 0.028, 9) * 0.009 + crack * np.clip(noise(p, 0.3, 22) * 3 - 1.2, 0, 1) * 0.022

    def sdf(self, p, paint=False):
        """몸의 겉까지의 거리. 안이 음수다. paint면 돌, 돌심, 금, 파낸 자리까지의 거리와 모서리의 정도와 돌의 번호를 돌려준다."""
        shape, p = p.shape[:-1], p.reshape(-1, 3)
        near, edge, which = np.full(len(p), 9.0, "f4"), np.zeros(len(p), "f4"), np.zeros(len(p), int)
        for i, stone in enumerate(self.stones):
            on = np.nonzero(((p - stone.at) ** 2).sum(-1) < (np.linalg.norm(stone.half) + 0.08) ** 2)[0]
            d, e = stone.sdf(p[on])
            closer = d < near[on]
            on = on[closer]
            near[on], edge[on], which[on] = d[closer], e[closer], i
        joint = np.full(len(p), 9.0, "f4")
        for at, half in self.cores:
            joint = np.minimum(joint, (np.abs(p - np.array(at)) - np.array(half)).max(-1))
        if self.cores:
            # 맨 위와 맨 밑의 단에서는 돌심이 드러나지 않게 물러난다.
            low, high = min(a[1] - h[1] for a, h in self.cores) + 0.08, max(a[1] + h[1] for a, h in self.cores) - 0.08
            joint = np.maximum(joint, np.maximum(p[:, 1] - high, low - p[:, 1])).astype("f4")
        on = np.nonzero(np.minimum(near, joint) < 0.12)[0]
        q = p[on]
        # 겉은 정으로 쪼은 듯 울퉁불퉁하고, 모서리는 군데군데 이가 빠졌다.
        near[on] += noise(q, 0.16, 3) * 0.026 + self.pits(q) - 0.026 + np.clip(noise(q, 0.10, 5) - 0.58, 0, 1) * edge[on] * 0.20
        joint[on] += noise(q, 0.07, 6) * 0.018
        gold, cut = np.full(len(p), 9.0, "f4"), np.full(len(p), 9.0, "f4")
        for f in self.gold:
            gold = np.minimum(gold, f(p))
        for f in self.cuts:
            cut = np.minimum(cut, f(p))
        out = (near, joint, gold, cut, edge, which) if paint else (np.maximum(np.minimum(np.minimum(near, joint), gold), -cut),)
        out = [a.reshape(shape) for a in out]
        return out if paint else out[0]


def lancet(p, w, sill, spring, front, back):
    """가슴에 파낸 뾰족 홍예의 벽감. 안이 음수다."""
    x, y, z = np.abs(p[..., 0]), p[..., 1], p[..., 2]
    arch = np.hypot(x + w * 0.6, np.maximum(y - spring, 0)) - w * 1.6
    return np.maximum(np.maximum(arch, sill - y), np.maximum(z - back, front - z))


def ball(p, at, r):
    return np.linalg.norm((p - np.array(at)) / np.array(r), axis=-1) * min(r) - min(r)


def parts(source):
    out = {}
    hips = out["Hips"] = Part(0.55)
    hips.course(-0.38, -0.12, 0, 0.42, 0.04, 0.36, 1, 1, 11)
    hips.course(-0.12, 0.10, 0, 0.66, 0.04, 0.46, 2, 1, 12, 0.2)
    chest = out["Chest"] = Part(0.85)
    chest.course(0.13, 0.48, 0, 0.82, 0.05, 0.52, 3, 2, 21)
    chest.course(0.48, 0.96, 0, 1.00, 0.05, 0.62, 2, 2, 22)
    chest.course(0.96, 1.36, 0, 1.06, 0.10, 0.62, 3, 2, 23)
    # 등은 굽었고, 수정이 뿌리내린 쪽은 돌이 밀려 올라갔다.
    chest.stone((-0.56, 1.50, 0.34), (0.46, 0.24, 0.42), 25, 10, 13)
    chest.stone((0.02, 1.44, 0.52), (0.34, 0.20, 0.28), 26, -6, 6)
    chest.stone((0.60, 1.42, 0.30), (0.38, 0.15, 0.38), 27, -7, -5)
    chest.stone((-0.10, 1.02, 0.72), (0.52, 0.26, 0.14), 28, 3, 4)
    wide, spring = 0.37, 0.50
    chest.cuts.append(lambda p: lancet(p, wide, 0.10, spring, -2, 0.06))
    # 벽감을 두른 홍예석과 그 안쪽의 금테
    for s in (1, -1):
        for k, a in enumerate((8, 29, 50)):
            c, n = math.cos(math.radians(a)), math.sin(math.radians(a))
            far = wide * 1.6 + 0.13
            chest.stone((s * (far * c - wide * 0.6), spring + far * n, -0.64), (0.115, 0.108, 0.12), 210 + k + 10 * (s > 0), 0, s * a)
        chest.stone((s * (wide + 0.13), 0.30, -0.59), (0.115, 0.18, 0.12), 230 + s)
    chest.stone((0, 1.05, -0.65), (0.11, 0.15, 0.14), 240)

    def molding(p):
        d = lancet(p, wide, 0.10, spring, -9, 9)
        return np.maximum(np.hypot(d - 0.018, p[..., 2] + 0.73) - 0.036, 0.15 - p[..., 1])
    chest.gold.append(molding)

    # 머리는 둥근 창 하나를 낸 돌 틀이다. 위는 처마처럼 나온 두 상인방, 아래는 턱 노릇을 하는 창턱이다.
    head = out["Head"] = Part(0.75)
    head.course(1.14, 1.86, 0, 0.50, -0.42, 0.40, 1, 1, 31)
    for s in (1, -1):
        head.stone((s * 0.30, 1.88, -0.56), (0.34, 0.12, 0.44), 32 + s, s * -5, s * 9)
        head.stone((s * 0.46, 1.48, -0.56), (0.15, 0.25, 0.38), 36 + s, s * 4)
    head.stone((0.0, 1.10, -0.60), (0.44, 0.12, 0.38), 39)
    head.stone((0.0, 1.98, -0.36), (0.30, 0.10, 0.34), 40, 6)
    head.cuts.append(lambda p: ball(p, EYE, (0.36, 0.36, 0.42)))

    def bezel(p):
        r = np.hypot(p[..., 0] - EYE[0], p[..., 1] - EYE[1])
        return np.hypot(r - 0.37, p[..., 2] + 0.92) - 0.036
    head.gold.append(bezel)

    # 금박을 입힌 눈꺼풀. 감은 채 만들고, 뜨면 위로 돌아 이마 속에 숨는다.
    lid = out["Lid"] = Part(1.0)
    lid.box = np.array(EYE) - 0.36, np.array(EYE) + 0.36

    def shell(p):
        q = p - np.array(EYE)
        low, back = math.radians(-30), math.radians(100)
        wedge = np.maximum(-q[..., 1] * math.cos(low) - q[..., 2] * math.sin(low), q[..., 1] * math.cos(back) + q[..., 2] * math.sin(back))
        return np.maximum(np.abs(np.linalg.norm(q, axis=-1) - 0.332) - 0.018, wedge)
    lid.gold.append(shell)

    for s, e in ((1, "R"), (-1, "L")):
        far = 0 if s > 0 else 100

        def limb(part, low, high, inner, outer, wide, thick, x, z, seed, **split):
            """받은 모형의 그 높이를 재어 돌 한 단으로 바꾼다. wide와 thick은 굵기의 배율이다."""
            cx, w, cz, d = source.girth(low, high, inner, outer)
            part.course(low, high, s * (cx + x), w * wide, cz + z, d * thick, seed=seed + far, **split)
        arm = out["Arm" + e] = Part(0.6)
        arm.stone((s * 1.40, 1.12, 0.05), (0.38, 0.36, 0.44), 41 + far, 0, s * -5)
        arm.stone((s * 1.46, 1.52, 0.06), (0.34, 0.11, 0.40), 42 + far, s * 4, s * -9)
        arm.course(0.46, 0.84, s * 1.46, 0.27, 0.05, 0.29, seed=43 + far)
        arm.cuts.append(lambda p, c=chest: c.sdf(p) - 0.03)
        fore = out["Fore" + e] = Part(0.45)
        limb(fore, 0.12, 0.50, 1.0, 1.9, 1.02, 1.05, 0.12, 0.12, 51)
        limb(fore, -0.36, 0.12, 1.0, 1.9, 1.24, 1.30, 0.17, 0.18, 52, across=1, deep=2)
        limb(fore, -0.80, -0.36, 1.0, 1.9, 1.42, 1.40, 0.14, 0.22, 53, across=1)
        # 주먹. 손가락도 저마다 돌 하나다.
        fore.stone((s * 1.57, -1.02, -0.02), (0.45, 0.20, 0.42), 54 + far)
        for i in range(4):
            fore.stone((s * (1.235 + i * 0.225), -1.12 + 0.03 * (i % 2), -0.44 + 0.03 * abs(i - 1.5)), (0.110, 0.20, 0.12), 55 + i + far, 0, s * (i - 1.5) * 2)
            fore.stone((s * (1.235 + i * 0.225), -1.30, -0.22), (0.107, 0.10, 0.26), 60 + i + far)
        fore.stone((s * 1.08, -1.10, -0.16), (0.12, 0.20, 0.18), 65 + far, 0, s * 12)
        fore.cuts.append(lambda p, a=arm: a.sdf(p) - 0.03)

        thigh = out["Thigh" + e] = Part(0.3)
        limb(thigh, -0.84, -0.48, 0.2, 1.0, 1.22, 1.02, 0.03, 0.20, 71)
        limb(thigh, -0.48, -0.04, 0.2, 0.9, 1.36, 1.10, 0.12, 0.10, 72)
        thigh.cuts.append(lambda p, h=hips: h.sdf(p) - 0.03)
        shin = out["Shin" + e] = Part(0.2)
        limb(shin, -1.14, -0.84, 0.2, 1.0, 1.36, 1.12, 0.05, 0.12, 73, across=2)
        limb(shin, -1.42, -1.14, 0.2, 1.0, 1.34, 1.22, 0.05, 0.06, 74)
        foot = out["Foot" + e] = Part(0.15)
        limb(foot, -1.70, -1.44, 0.2, 1.1, 1.38, 0.95, 0.02, 0.10, 75)
        for i in range(3):
            foot.stone((s * (0.47 + i * 0.25), -1.57, -0.54 + 0.05 * abs(i - 1)), (0.12, 0.12, 0.17), 76 + i + far)
        foot.cuts.append(lambda p: p[..., 1] - FLOOR)
        foot.cuts.append(lambda p, k=shin: k.sdf(p) - 0.03)
    return out


# 홀이 온통 짙은 청록이라 몸은 볕에 바랜 따뜻한 돌이다. 빛깔과 밝기가 모두 갈려야 멀리서 읽힌다.
NIGHT, DEEP, STONE, PALE, MOSS, FERN = [rgb(c) for c in (0x1C1220, 0x6E5346, 0xC4A58C, 0xF2E2CA, 0x3A4A1A, 0x7C8A38)]
GOLD = [rgb(c) for c in (0x7A4A12, 0xDFA436, 0xFFE08A)]


def painted(part, p, seed):
    """돌은 바랜 살굿빛, 닳은 모서리는 옅고, 줄눈은 위쪽일수록 금이고 아래쪽은 이끼다."""
    near, joint, gold, cut, edge, which = part.sdf(p, True)
    tone = np.random.default_rng(seed).uniform(0, 1, 64)[which % 64]
    grain = noise(p, 0.35, 11) * 0.5 + noise(p, 0.09, 12) * 0.3 + noise(p, 0.03, 13) * 0.2
    col = mix(DEEP, STONE, tone * 0.75 + (grain - 0.5) * 2.2 + 0.15)
    col = col * (1.45 - np.clip(Part.pits(p) / 0.028, 0, 1) * 1.05)[..., None]
    # 물이 흘러내린 자국
    streak = noise(p * (1, 0.12, 1), 0.06, 14)
    col = mix(col, DEEP * 0.7, np.clip(streak - 0.58, 0, 1) * 2.2)
    col = mix(col, PALE, edge ** 3 * np.clip((noise(p, 0.12, 19) - 0.35) * 2.2, 0, 1) * 0.55)
    # 줄눈은 돌의 모서리까지 넘쳐, 멀리서도 단마다 갈려 보인다.
    seam = np.clip((near - joint + 0.022) / 0.01 + 0.5, 0, 1)
    gilt = np.clip((part.gilt - noise(p, 0.45, 15)) * 6 + 0.5, 0, 1)
    metal = mix(mix(GOLD[0], GOLD[1], grain * 1.7), GOLD[2], (noise(p, 0.05, 16) - 0.55) * 2)
    moss = mix(MOSS, FERN, (noise(p, 0.03, 17) - 0.3) * 1.6)
    col = mix(col, mix(moss, metal, gilt), seam)
    # 이끼는 줄눈에서 돌 위로 번진다.
    spread = np.clip(1 - (joint + 0.02) / 0.07, 0, 1) * (1 - gilt) * np.clip((noise(p, 0.13, 18) - 0.42) * 5, 0, 1)
    col = mix(col, moss, spread * (1 - seam))
    # 파낸 속은 그늘진 돌이라 그 안의 수정이 도드라진다.
    col = mix(col, mix(NIGHT, DEEP, grain * 0.4), np.clip((0.02 - cut) / 0.01, 0, 1))
    return mix(col, metal, np.clip((np.minimum(near, joint) - gold) / 0.008 + 0.5, 0, 1))


def meshed(name, part, seed):
    low, high = part.box if part.box is not None else (
        np.min([a.at - np.linalg.norm(a.half) for a in part.stones], 0), np.max([a.at + np.linalg.norm(a.half) for a in part.stones], 0))
    size = np.ceil((high - low) / STEP).astype(int)
    grid = np.stack(np.meshgrid(*[low[i] + STEP * np.arange(size[i], dtype="f4") for i in range(3)], indexing="ij"), -1).astype("f4")
    d = np.empty(size, "f4")
    for k in range(0, size[0], 24):
        d[k:k + 24] = part.sdf(grid[k:k + 24])
    d[[0, -1]] = d[:, [0, -1]] = d[:, :, [0, -1]] = 3 * STEP
    level = vdb.FloatGrid(3 * STEP)
    level.gridClass = vdb.GridClass.LEVEL_SET
    level.copyFromArray(np.clip(d, -3 * STEP, 3 * STEP), tolerance=0)
    p, _, q = level.convertToPolygons(isovalue=0)
    p, q = p * STEP + low, q[:, ::-1]
    o = thing(name, p, q.tolist())
    # 떨어져 나온 부스러기를 버린다.
    b = bmesh.new()
    b.from_mesh(o.data)
    left, groups = set(b.verts), []
    while left:
        stack, group = [left.pop()], []
        while stack:
            v = stack.pop()
            group.append(v)
            for e in v.link_edges:
                w = e.other_vert(v)
                if w in left:
                    left.remove(w)
                    stack.append(w)
        groups.append(group)
    bmesh.ops.delete(b, geom=[v for g in groups if len(g) < 400 for v in g], context="VERTS")
    b.to_mesh(o.data)
    b.free()
    p = cast.read(o.data.vertices, "co", 3)
    p = np.c_[p[:, 0], p[:, 2], -p[:, 1]]
    color = np.concatenate([painted(part, p[k:k + 60000], seed) for k in range(0, len(p), 60000)])
    layer = o.data.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
    layer.data.foreach_set("color", np.c_[color, np.ones(len(color))].astype("f4").ravel())
    o.data.polygons.foreach_set("use_smooth", np.ones(len(o.data.polygons), bool))
    return o


def thing(name, points, faces):
    """게임의 좌표를 Blender의 것으로 바꿔 모형을 만든다."""
    m = bpy.data.meshes.new(name)
    m.from_pydata([(x, -z, y) for x, y, z in np.asarray(points, float).tolist()], [], faces)
    o = bpy.data.objects.new(name, m)
    bpy.context.scene.collection.objects.link(o)
    return o


# ---- 수정과 금붙이

VIOLET, IRIS, AQUA, ICE = [rgb(c) for c in (0x2A1466, 0x5B46C8, 0x4FE0D2, 0xD8FFF6)]
# 기둥과 창은 물과 바닥의 청록에 묻히면 안 되므로 몸의 수정보다 푸르다.
SPLINTER = [rgb(c) for c in (0x24189C, 0x1F55E4, 0x4C9AFF)]


def planes(points, most=11):
    """받은 모형의 수정에서 넓은 면만 골라 (법선, 거리)로 적는다. 뿌리는 아래로 늘인다."""
    b = bmesh.new()
    for v in points:
        b.verts.new(v)
    bmesh.ops.convex_hull(b, input=b.verts[:])
    b.normal_update()
    middle = points.mean(0)
    faces = [(np.array(f.normal) * (1 if np.array(f.normal) @ (np.array(f.verts[0].co) - middle) > 0 else -1), f.calc_area()) for f in b.faces]
    b.free()
    n, area = np.array([f[0] for f in faces]), np.array([f[1] for f in faces])
    side = n[:, 1] > -0.35
    n, area, out = n[side], area[side], []
    while len(out) < most and area.sum() > 1e-6:
        near = n @ n[(((n @ n.T) > 0.92) * area).sum(1).argmax()] > 0.90
        way = (n[near] * area[near, None]).sum(0)
        way /= np.linalg.norm(way)
        out.append((way, np.percentile(points @ way, 98.5)))
        n, area = n[~near], area[~near]
    return out + [(np.array((0, -1.0, 0)), 0.25)]


def solid(faces):
    """면들이 둘러싼 볼록한 덩어리의 꼭짓점."""
    n, w = np.array([f[0] for f in faces]), np.array([f[1] for f in faces])
    out = []
    for i in range(len(n)):
        for j in range(i):
            for k in range(j):
                m = n[[i, j, k]]
                if abs(np.linalg.det(m)) > 1e-3:
                    q = np.linalg.solve(m, w[[i, j, k]])
                    if (n @ q <= w + 1e-5).all():
                        out.append(q)
    return np.array(out)


class Heap:
    """볼록한 덩어리를 모아 한 모형으로 낸다. 덩어리마다 뼈 하나에 붙고, 모서리는 깎아 밝은 줄로 둔다."""

    def __init__(self, name):
        self.name, self.at, self.faces, self.color, self.bone = name, [], [], [], []

    def add(self, points, bone, paint, line=0.0, light=ICE):
        b = bmesh.new()
        for q in points:
            b.verts.new(q)
        bmesh.ops.convex_hull(b, input=b.verts[:])
        bmesh.ops.delete(b, geom=[v for v in b.verts if not v.link_faces], context="VERTS")
        # 깎을 폭보다 짧은 모서리가 하나라도 남으면 clamp_overlap이 밝은 줄을 모두 실처럼 좁혀 멀리서 점선으로 끊긴다.
        bmesh.ops.remove_doubles(b, verts=b.verts[:], dist=max(0.004, line))
        bmesh.ops.dissolve_limit(b, angle_limit=math.radians(4), verts=b.verts[:], edges=b.edges[:])
        shine = b.faces.layers.int.new("line")
        if line:
            for f in bmesh.ops.bevel(b, geom=b.edges[:], offset=line, offset_type="OFFSET", segments=1, affect="EDGES", clamp_overlap=True)["faces"]:
                f[shine] = 1
        bmesh.ops.recalc_face_normals(b, faces=b.faces[:])
        b.verts.index_update()
        base = len(self.at)
        self.at += [tuple(v.co) for v in b.verts]
        for f in b.faces:
            if f.calc_area() > 1e-8:
                p = np.array([v.co for v in f.verts])
                col = paint(p, np.array(f.normal))
                self.faces.append([base + v.index for v in f.verts])
                self.color.append(mix(col, light, np.full(len(p), 0.55)) if f[shine] else col)
                self.bone.append(bone)
        b.free()

    def thing(self):
        o = thing(self.name, self.at, self.faces)
        m = o.data
        layer = m.color_attributes.new("Color", "FLOAT_COLOR", "CORNER")
        color = np.concatenate(self.color)
        layer.data.foreach_set("color", np.c_[color, np.ones(len(color))].astype("f4").ravel())
        m.materials.append(bpy.data.materials.get("Plain") or bpy.data.materials.new("Plain"))
        for bone in sorted(set(self.bone) - {""}):
            o.vertex_groups.new(name=bone).add(sorted({v for f, n in zip(self.faces, self.bone) if n == bone for v in f}), 1, "REPLACE")
        return o


def gem(root, way, long, seed, tones=(VIOLET, IRIS, AQUA)):
    """뿌리에서 끝으로 갈수록 보라에서 옥빛으로 맑아진다."""
    r = np.random.default_rng(seed)

    def paint(p, n):
        up = (p - np.array(root)) @ way / long
        return mix(mix(tones[0], tones[1], up * 2.4 + 0.15), tones[2], up * 1.3 - 0.42 + r.uniform(-0.30, 0.26) + 0.10 * n[1])
    return paint


def crystals(kinds):
    out = Heap("GolemCrystal")
    # (뼈, 뿌리, 가는 쪽, 길이, 굵기의 배율). 큰 무리는 왼쪽 어깨와 등에서 바깥으로 기운다.
    rows = [
        ("Chest", (-0.60, 1.42, 0.46), (-0.52, 1, 0.34), 1.72, 0.72), ("Chest", (-0.26, 1.42, 0.58), (-0.10, 1, 0.42), 1.28, 0.80),
        ("Chest", (-0.88, 1.36, 0.42), (-1.0, 0.92, 0.28), 1.22, 0.85), ("Chest", (-0.60, 1.50, 0.14), (-0.42, 1, -0.06), 0.82, 1.1),
        ("Chest", (-0.52, 1.18, 0.78), (-0.35, 0.62, 1.0), 1.02, 1.0), ("Chest", (0.04, 1.30, 0.72), (0.22, 0.80, 0.8), 0.62, 1.1),
        ("Chest", (-0.92, 1.08, 0.60), (-0.9, 0.30, 0.9), 0.70, 1.1), ("Chest", (-0.30, 1.56, 0.28), (0.02, 1, 0.02), 0.52, 1.1),
        ("Chest", (-0.20, 1.00, 0.82), (0.05, 0.25, 1.0), 0.48, 1.1),
        ("ArmL", (-1.46, 1.52, 0.10), (-0.62, 1, 0.12), 0.62, 1.1), ("ArmL", (-1.70, 1.36, -0.06), (-1, 0.62, -0.2), 0.40, 1.2),
        ("Chest", (0.78, 1.46, 0.40), (0.34, 1, 0.3), 0.34, 1.3), ("ForeR", (1.92, -0.02, 0.20), (1, 0.75, 0.3), 0.44, 1.2), ("ForeR", (1.90, -0.22, 0.02), (1, 0.35, -0.2), 0.27, 1.3),
        ("ThighL", (-0.92, -0.28, -0.12), (-1, 0.6, -0.4), 0.30, 1.3), ("FootR", (0.94, -1.55, 0.05), (1, 0.8, 0.1), 0.26, 1.3),
    ]
    for i, (bone, root, way, long, fat) in enumerate(rows):
        way = np.array(way, float) / np.linalg.norm(way)
        side = np.cross(way, (0.3, 0.1, 0.95))
        side /= np.linalg.norm(side)
        turn = i * 2.1
        u, w = side * math.cos(turn) + np.cross(way, side) * math.sin(turn), np.cross(way, side) * math.cos(turn) - side * math.sin(turn)
        q = solid(kinds[i % len(kinds)])
        out.add(np.array(root) + (q * (fat, 1, fat)) @ np.array([u, way, w]) * long, bone, gem(root, way, long, 70 + i), 0.018 + 0.012 * long)
    for i, (name, long) in enumerate((("Shard1", 0.30), ("Shard2", 0.36), ("Shard3", 0.24))):
        way, at = np.array((0.2 * (i - 1), 1, 0.1)), np.array(BONES[name][1])
        way /= np.linalg.norm(way)
        q = pointed(kinds[i + 3])
        out.add(at + q * (0.42 * long, long, 0.42 * long), name, gem(at - way * long * 0.6, way, long * 1.1, 90 + i), 0.008)
    return out


def pointed(kind):
    """두 끝이 뾰족한 결정. 한 변이 1인 상자를 채운다."""
    q = solid(kind)
    q = np.concatenate([q[q[:, 1] > 0.02], [(0, -0.55, 0)]])
    q -= (q.max(0) + q.min(0)) / 2
    return q / (np.ptp(q, axis=0) * 1.002)


def lens(at, r, deep):
    """보석처럼 깎은 눈알. 앞(-z)에 판판한 눈동자 면이 있다."""
    out = []
    for n, k, z, o in ((8, 0.36, -0.92, 0), (8, 0.74, -0.68, 0.5), (12, 1.0, -0.10, 0), (8, 0.7, 0.62, 0.5)):
        out += [(at[0] + r * k * math.cos((i + o) / n * math.tau), at[1] + r * k * math.sin((i + o) / n * math.tau), at[2] + deep * z) for i in range(n)]
    return np.array(out)


def hearts(kinds):
    out = Heap("GolemCore")
    core = np.array(CORE)
    q = pointed(kinds[1]) * (0.40, 0.72, 0.40)
    out.add(core + q, "Core", lambda p, n: mix(mix(IRIS, AQUA, np.full(len(p), 0.45 + 0.5 * n[1])), ICE, 0.75 - np.linalg.norm(p - core, axis=1) * 1.6), 0.012)
    eye, r = np.array(EYE), np.random.default_rng(4)

    def iris(p, n):
        off = np.linalg.norm((p - eye)[:, :2], axis=1) / 0.29
        if n[2] < -0.97:
            return np.repeat(ICE[None], len(p), 0)
        return mix(mix(AQUA, IRIS, (off - 0.45) * 1.5 + r.uniform(-0.2, 0.2)), VIOLET, (off - 0.82) * 4)
    out.add(lens(EYE, 0.29, 0.29), "Eye", iris, 0.008)
    # 어느 쪽을 보는지 멀리서도 읽히는 세로로 긴 눈동자
    slit = np.array([(x * 0.052, y * 0.125, z) for x, y in ((0, 1), (0.8, 0.45), (0.8, -0.45), (0, -1), (-0.8, -0.45), (-0.8, 0.45)) for z in (-0.284, -0.20)])
    out.add(eye + slit, "Eye", lambda p, n: np.repeat(VIOLET[None] * 0.25, len(p), 0))
    return out


def crown():
    """선물 받은 금관. 머리에 비해 작아 비뚜름하게 얹혔고, 앞의 꽃대만 높다."""
    out = Heap("GolemCrown")
    c, a = math.cos(math.radians(9)), math.sin(math.radians(9))
    set_ = lambda q: np.asarray(q) @ np.array([(c, a, 0), (-a, c, 0), (0, 0, 1)]) + (0.06, 2.06, -0.46)
    r = np.random.default_rng(2)
    gold = lambda p, n: mix(mix(GOLD[0], GOLD[1], np.full(len(p), 0.45 + 0.6 * n[1] - 0.45 * n[2] - 0.35 * n[0] + r.uniform(-0.15, 0.15))), GOLD[2], np.full(len(p), 0.5 * max(n[1], 0)))
    around = lambda t, far, y: (far * math.sin(t), y, -far * math.cos(t))
    count = 12
    for i in range(count):
        t = [(i + k) / count * math.tau for k in (-0.5, 0.5)]
        out.add(set_([around(k, far, y) for k in t for far, y in ((0.31, 0), (0.37, 0), (0.33, 0.15), (0.39, 0.15))]), "Head", gold, 0.006, GOLD[2])
        out.add(set_([around(k, far, y) for k in t for far, y in ((0.38, 0.13), (0.42, 0.13), (0.38, 0.18), (0.42, 0.18), (0.36, 0.155), (0.44, 0.155))]), "Head", gold)
    for i, tall in enumerate((0.92, 0.46, 0.34, 0.30, 0.30, 0.30, 0.34, 0.46)):
        t = i / 8 * math.tau
        wide = 0.085 + 0.05 * (tall > 0.5)
        side, way = np.array((math.cos(t), 0, math.sin(t))), np.array((math.sin(t), 0, -math.cos(t)))
        foot = way * 0.37 + (0, 0.12, 0)
        leaf = [foot + side * x * wide + way * z * 0.045 + (0, y * tall, 0) + way * 0.10 * y * tall for x, y, z in ((0, 0, 1), (0, 0, -1), (0.4, 0, 0), (-0.4, 0, 0), (1, 0.42, 0), (-1, 0.42, 0), (0, 0.42, 1), (0, 0.42, -1), (0, 1, 0))]
        out.add(set_(leaf), "Head", gold, 0.006, GOLD[2])
        jewel = foot + way * 0.045 - (0, 0.045, 0)
        out.add(set_([jewel + d * 0.036 for d in (side, -side, way, -way, np.array((0, 1.3, 0)), np.array((0, -1.3, 0)))]), "Head", lambda p, n: mix(IRIS, AQUA, np.full(len(p), 0.7 + 0.5 * n[1])))
    return out


def carve(source, blend):
    """돌을 깎고 수정을 골라 중간 파일에 담는다."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    raw = Source(source)
    kinds = [planes(q) for q in raw.spikes(14)]
    for i, (name, part) in enumerate(parts(raw).items()):
        meshed(name, part, i)
    bpy.context.scene["kinds"] = [float(v) for kind in kinds for n, w in kind + [(np.zeros(3), 0)] for v in (*n, w)]
    bpy.ops.wm.save_as_mainfile(filepath=blend)


def finish(blend, out, count=26000):
    """덩어리를 줄이고 텍스처를 구운 뒤 수정과 금관과 뼈대를 더해 낸다."""
    bpy.ops.wm.open_mainfile(filepath=blend)
    kinds, kind = [], []
    for *n, w in np.array(bpy.context.scene["kinds"]).reshape(-1, 4):
        if any(n):
            kind.append((np.array(n), w))
        else:
            kinds.append(kind)
            kind = []
    chunks = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    total, lows = sum(len(o.data.polygons) for o in chunks), []
    for o in chunks:
        low = o.copy()
        low.data = o.data.copy()
        bpy.context.scene.collection.objects.link(low)
        cast.modify(low, "TRIANGULATE")
        cast.modify(low, "DECIMATE", ratio=count * len(o.data.polygons) / total / len(low.data.polygons))
        low.vertex_groups.new(name=o.name).add(range(len(low.data.vertices)), 1, "REPLACE")
        low.data.color_attributes.remove(low.data.color_attributes[0])
        lows.append(low)
    for group in (chunks, lows):
        cast.only(*group)
        bpy.ops.object.join()
    high, body = chunks[0], lows[0]
    high.name, body.name, body.data.name = "High", "Golem", "Golem"
    material = bpy.data.materials.new("Stone")
    material.use_nodes = True
    tree = material.node_tree
    node = tree.nodes.new("ShaderNodeVertexColor")
    node.layer_name = "Color"
    tree.links.new(node.outputs[0], next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"])
    high.data.materials.clear()
    high.data.materials.append(material)
    for o in (high, body):
        o.data.transform(Matrix.Scale(SMALL, 4))
    left, used = cast.unwrap(body, np.array((EYE[0], -EYE[2] + 0.1, EYE[1], 0.55)) * SMALL)
    cast.shade(high, body)
    cast.bake(high, body, 0.006)
    body.data.transform(Matrix.Scale(1 / SMALL, 4))
    bpy.data.objects.remove(high)

    things = [body] + [h.thing() for h in (crystals(kinds), hearts(kinds), crown())]
    # 이펙트와 소품에 쓰는 결정
    bits = []
    for name, paint in (("Splinter", gem((0, -0.6, 0), (0, 1, 0), 1.0, 33, SPLINTER)), ("GoldSplinter", lambda p, n: mix(mix(GOLD[0], GOLD[1], p[:, 1] + 0.7 + 0.3 * n[0]), GOLD[2], p[:, 1] + 0.3 * n[1]))):
        bit = Heap(name)
        bit.add(pointed(kinds[1]), "", paint, 0.05, ICE if name == "Splinter" else GOLD[2])
        bits.append(bit.thing())
    data = bpy.data.armatures.new("Skeleton")
    rig = bpy.data.objects.new("Skeleton", data)
    bpy.context.scene.collection.objects.link(rig)
    cast.only(rig)
    bpy.ops.object.mode_set(mode="EDIT")
    for name, (parent, (x, y, z)) in BONES.items():
        bone = data.edit_bones.new(name)
        bone.head, bone.tail = (x, -z, y), (x, -z, y + 0.05)
        bone.parent = data.edit_bones[parent] if parent else None
    bpy.ops.object.mode_set(mode="OBJECT")
    for o in things:
        o.parent = rig
        o.modifiers.new("Skeleton", "ARMATURE").object = rig
    cast.only(rig, *things, *bits)
    bpy.ops.export_scene.gltf(filepath=out, use_selection=True, export_format="GLB", export_yup=True, export_animations=False, export_image_format="JPEG", export_jpeg_quality=93,
                              export_vertex_color="ACTIVE", export_all_vertex_colors=False, export_active_vertex_color_when_no_material=True)
    report = {o.name: sum(len(f.vertices) - 2 for f in o.data.polygons) for o in things + bits} | {"overlapping": left, "used": round(used, 3)}
    assert left < count * 0.01, report
    return report


# ---- 머그샷

# 표정마다 눈꺼풀을 뜬 각도와 기울기, 눈동자가 향한 쪽(오른쪽, 위), 고개를 기울인 정도, 눈의 빛깔과 밝기
MOODS = {
    "": (62, 0, 0, 0, 0, 0xFFFFFF, 0.9), "_happy": (36, 0, 0, 10, 5, 0xFFF0D0, 1.2), "_sad": (30, 16, -6, -16, -5, 0x9FC0FF, 0.6),
    "_angry": (44, -20, 0, 0, 0, 0xFFD0B0, 1.6), "_shy": (40, 8, 24, -8, 7, 0xFFC8E8, 0.9), "_sly": (24, -8, -22, 0, -7, 0xFFFFFF, 1.1),
    "_mad": (82, 0, 0, 0, -3, 0xFF3A5A, 2.4), "_lost": (74, 10, 14, 20, 9, 0xFFFFFF, 0.8), "_eased": (20, 6, 0, -8, 4, 0xE0FFF0, 0.9),
}


def portraits(glb, folder, only=None):
    """모형의 얼굴을 표정마다 찍는다. 먹선은 Freestyle이 긋는다."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=glb)
    scene, things = bpy.context.scene, {}
    for o in list(scene.objects):
        if o.type == "MESH" and o.name in ("Golem", "GolemCrystal", "GolemCore", "GolemCrown"):
            things[o.name] = o
            o.modifiers.clear()
        elif o.type == "MESH":
            bpy.data.objects.remove(o)
    core = things["GolemCore"]
    shine = {}
    for name, o in things.items():
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        tree = m.node_tree
        shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
        if name == "Golem":
            source = tree.nodes.new("ShaderNodeTexImage")
            source.image = next(n for n in o.data.materials[0].node_tree.nodes if n.type == "TEX_IMAGE").image
        else:
            source = tree.nodes.new("ShaderNodeVertexColor")
            source.layer_name = o.data.color_attributes[0].name
        tint = tree.nodes.new("ShaderNodeMix")
        tint.data_type, tint.blend_type = "RGBA", "MULTIPLY"
        tint.inputs["Factor"].default_value = 1
        tint.inputs["B"].default_value = (1, 1, 1, 1) if name != "Golem" else (1.25, 1.15, 1.0, 1)
        tree.links.new(source.outputs[0], tint.inputs["A"])
        tree.links.new(tint.outputs["Result"], shader.inputs["Base Color"])
        tree.links.new(tint.outputs["Result"], shader.inputs["Emission Color"])
        shader.inputs["Emission Strength"].default_value = {"Golem": 0.15, "GolemCrown": 0.45}.get(name, 0.6)
        shader.inputs["Roughness"].default_value = 0.3 if name in ("GolemCrystal", "GolemCrown") else 0.8
        o.data.materials.clear()
        o.data.materials.append(m)
        shine[name] = (shader, tint)
    scene.render.engine, scene.cycles.samples, scene.cycles.device = "CYCLES", 32, "CPU"
    scene.view_settings.view_transform = "Standard"
    scene.render.film_transparent = True
    scene.render.resolution_x = scene.render.resolution_y = 384
    scene.world = bpy.data.worlds.new("w")
    scene.world.use_nodes = True
    scene.world.node_tree.nodes["Background"].inputs[0].default_value = (0.35, 0.42, 0.62, 1)
    for way, power, color in (((-0.6, 1.0, 0.9), 4.0, (1, 0.96, 0.9)), ((0.9, -0.5, 0.6), 3.0, (0.55, 0.9, 1.0))):
        sun = bpy.data.objects.new("Sun", bpy.data.lights.new("Sun", "SUN"))
        sun.data.energy, sun.data.color = power, color
        sun.rotation_euler = (-Vector(way)).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(sun)
    eye = bpy.data.objects.new("Eye", bpy.data.cameras.new("Eye"))
    eye.data.type, eye.data.ortho_scale = "ORTHO", 2.45
    scene.collection.objects.link(eye)
    scene.camera = eye
    scene.render.use_freestyle = True
    layer = bpy.context.view_layer
    lines = layer.freestyle_settings.linesets[0] if layer.freestyle_settings.linesets else layer.freestyle_settings.linesets.new("Ink")
    layer.freestyle_settings.crease_angle = math.radians(120)
    lines.select_silhouette = lines.select_border = lines.select_crease = True
    lines.linestyle = lines.linestyle or bpy.data.linestyles.new("Ink")
    lines.linestyle.color, lines.linestyle.thickness = (0.02, 0.03, 0.08), 1.6
    middle = np.array((EYE[0], -EYE[2], EYE[1]))
    rest = {}
    for name, bone in (("Golem", "Lid"), ("GolemCore", "Eye")):
        o = things[name]
        k = o.vertex_groups[bone].index
        on = np.array([any(g.group == k for g in v.groups) for v in o.data.vertices])
        rest[name] = cast.read(o.data.vertices, "co", 3), on
    for mood, (lid, slant, right, up, lean, tone, power) in MOODS.items():
        if only is not None and mood not in only:
            continue
        # 보는 사람 쪽에서 본 오른쪽은 골렘의 왼쪽이다.
        turns = {"Golem": Matrix.Rotation(math.radians(slant), 3, "Y") @ Matrix.Rotation(math.radians(lid), 3, "X"),
                 "GolemCore": Matrix.Rotation(math.radians(right), 3, "Z") @ Matrix.Rotation(math.radians(up), 3, "X")}
        for name, turn in turns.items():
            p, on = rest[name]
            q = p.copy()
            q[on] = (p[on] - middle) @ np.array(turn).T + middle
            things[name].data.vertices.foreach_set("co", q.astype("f4").ravel())
            things[name].data.update()
        shine["GolemCore"][1].inputs["B"].default_value = (*rgb(tone), 1)
        shine["GolemCore"][0].inputs["Emission Strength"].default_value = power
        way = Vector((0.16, 1, 0.04)).normalized()
        eye.location = Vector((0.04, 0.6, 1.83)) + way * 10
        eye.rotation_euler = ((-way).to_track_quat("-Z", "Y").to_matrix() @ Matrix.Rotation(math.radians(lean * 0.5), 3, "Z")).to_euler()
        scene.render.filepath = folder + "golem" + mood + ".png"
        bpy.ops.render.render(write_still=True)
