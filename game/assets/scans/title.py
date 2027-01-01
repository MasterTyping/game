"""시작 화면의 골짜기: 성이 선 언덕과 그리로 굽이쳐 오르는 길, 둘러선 산줄기, 성문의 현관, 빈 갈고리가 매달린 거중기, 남탑에 하나 켜진 창.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/title.py -- game/assets/scans/title.glb

- 그림은 담지 않고 재질의 이름으로 먼저 실린 GLB의 것을 빌린다.
- 언덕(`TitleHill`)은 성의 축이 원점이고 `title.rs`의 `LAND`배로 키워 놓는다. 정점의 빨강은 진흙 길, 초록은 맨 바위다.
- 산줄기(`TitleRange`)는 언덕의 가장자리 밑에서 나와 `title.rs`의 `AFAR`배로 커진다. 칠도 언덕과 같다.
- 거중기와 현관과 창은 `well.py`의 성과 원점과 크기가 같다. 갈고리는 팔 끝이 원점이다.
- 집과 나무와 등과 담의 자리는 언덕의 높이를 따라 `title.txt`에 적는다. 줄마다 무엇, x, y, z, 돈 각(도), 크기다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import gutter as g  # noqa: E402
import village as v  # noqa: E402
import well as w  # noqa: E402
from ridge import hewn  # noqa: E402
from village import bar, beam, block, ease, join, noise, quads  # noqa: E402

LAND = 6.2  # `title.rs`와 같다
TOP = 19.0  # 성이 선 마당의 높이
AFAR = 34.0  # `title.rs`와 같다
SIZE, TURN = 3.5, -0.42  # 성을 키운 만큼과 돌린 각. `title.rs`와 같다
TIP, MAST = np.array((8.6, 7.3, 9.3)), np.array((2.6, 0.4, 7.6))  # 거중기의 팔 끝과 기둥의 발
# 골짜기 어귀에서 성문 앞까지 (x, z, 높이)
ROAD = np.array([(-4, 214, 2.0), (-2, 170, 2.0), (3, 140, 2.2), (13, 125, 2.8), (29, 114, 4.0), (35, 100, 5.8), (24, 87, 7.8), (4, 82, 9.8), (-21, 77, 11.6), (-31, 65, 13.4), (-21, 57, 15.0), (1, 57, 16.6), (11, 52, 17.8), (0, 47, 18.7), (-12, 47, 19.0), (-17.6, 42, 19.0)], float)


def curve(points, step=1.0):
    """점들을 지나는 매끄러운 길."""
    p = np.concatenate([[2 * points[0] - points[1]], points, [2 * points[-1] - points[-2]]])
    out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        t = np.linspace(0, 1, max(2, int(np.linalg.norm(c - b) / step)), endpoint=False)[:, None]
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    return np.concatenate(out)


WAY = curve(ROAD)


def near(x, z):
    """길까지의 거리와, 거기서 길의 높이."""
    d = np.hypot(x[..., None] - WAY[:, 0], z[..., None] - WAY[:, 1])
    k = d.argmin(-1)
    return d.min(-1), WAY[k, 2]


def height(x, z):
    """땅의 높이와, 길의 짙기와, 맨 바위."""
    rough = noise(x / 31 + 9, z / 31, 1) * 0.6 + noise(x / 13, z / 13, 2) * 0.3 + noise(x / 5.5, z / 5.5, 3) * 0.14
    # 성이 선 자리는 뒤로 길다. 앞은 비탈이고 옆과 뒤는 벼랑이다.
    out = np.hypot(x * 1.02, np.where(z > 0, z * 0.92, z * 0.72)) + 5.0 * rough - 42
    front = ease(-0.25, 0.75, z / np.maximum(np.hypot(x, z), 1))
    fall = ease(0, 24 + 52 * front, out)
    ledge = noise(x / 6, z / 6, 5) * 2.0 + np.abs(noise(x / 11, z / 11, 6)) * 4.0
    y = TOP * (1 - fall) + ledge * np.sin(np.pi * fall) * (1 - 0.35 * front) + (2.2 + 2.6 * rough) * fall
    y += 30 * ease(95, 250, np.hypot(x, z * 0.8)) * ease(0.1, 0.9, 0.5 + rough) * (1 - 0.8 * ease(60, 120, z))  # 골짜기의 둘레는 산자락으로 오른다
    far, high = near(x, z)
    y = y * ease(4.2, 11.0, far) + high * (1 - ease(4.2, 11.0, far))
    mud = 1 - ease(2.7, 4.4, far + 0.9 * noise(x / 2.3, z / 2.3, 7))
    bare = np.clip(0.9 * np.sin(np.pi * fall) * (1 - 0.7 * front) + 0.5 * noise(x / 9, z / 9, 8), 0, 1)
    return y, mud, bare


def grid(low, high, fine, dense, wide):
    """가운데 `dense` 안은 `fine`마다, 밖은 `wide`까지 성겨지는 눈금."""
    at, out = low, [low]
    while at < high - 12:
        off = max(dense[0] - at, at - dense[1], 0)
        at += fine + (wide - fine) * min(off / 110, 1)
        out.append(at)
    return np.array(out)


def sheet(x, y, z, mud, bare, size):
    """눈금을 이어 한 장의 땅을 짠다."""
    p = np.stack([x, y, z], -1)
    n = np.cross(np.gradient(p, axis=0), np.gradient(p, axis=1))
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    c = np.stack([mud, bare, 0 * mud], -1)
    a, b, d, e = (np.s_[:-1, :-1], np.s_[1:, :-1], np.s_[1:, 1:], np.s_[:-1, 1:])
    tri = lambda q: np.concatenate([np.stack([q[i].reshape(-1, 3) for i in t], 1) for t in ((a, b, d), (a, d, e))])
    flat = tri(p)
    return v.Mesh(flat / size, tri(n), np.zeros(flat.shape[:2] + (2,)), len(v.SLOTS), tri(c))


def hill():
    xs, zs = grid(-262, 262, 1.5, (-48, 52), 12), grid(-262, 214, 1.5, (18, 150), 12)
    x, z = np.meshgrid(xs, zs)
    return sheet(x, *(lambda y, mud, bare: (y, z, mud, bare))(*height(x, z)), LAND)


def range_():
    """골짜기를 두른 산줄기. 물에 깎인 등성이가 겹겹이 물러나며 높아진다."""
    a, r = np.meshgrid(np.radians(np.linspace(-112, 112, 470)), np.geomspace(240, 1450, 62))
    x, z = np.sin(a) * r, -np.cos(a) * r
    u, w_ = x + 70 * noise(x / 260, z / 260, 21), z + 70 * noise(x / 260, z / 260, 22)
    y, much, wide, kept = 0 * x, 1.0, 400.0, 1.0
    for n in range(5):
        crest = (1 - np.abs(noise(u / wide + 5, w_ / wide, 30 + n))) ** 2
        y, kept, much, wide = y + much * crest * kept, crest, much * 0.5, wide / 2.1
    y = 4 + (18 + 200 * ease(260, 1050, r) * (1 - ease(1120, 1440, r))) * (y - 0.35)  # 끝에서는 등 뒤로 내려가 잘린 자리가 보이지 않는다
    near_, _, _ = height(x, z)
    out = ease(258, 350, np.maximum(np.abs(x), np.abs(z)))
    y = (near_ - 1.5) * (1 - out) + y * out
    return sheet(x, y, z, 0 * x, np.clip(0.35 + 0.6 * noise(x / 60, z / 60, 40), 0, 1) * out, AFAR)


def crane():
    """남탑 위에 멈춘 거중기. 사람이 들어가 걷는 바퀴와, 밧줄이 끝의 도르래로 넘어가는 긴 팔."""
    foot, tip = MAST, TIP
    head, tail = foot + (0, 7.4, 0), foot + np.array((-3.4, 3.9, -1.0))
    neck = foot + (0, 5.4, 0)
    m = [beam(foot - (0, 1.0, 0), head, 0.42, 0.42, "Oak", (1, 0, 0), 1)]
    m += [beam(foot + (a * 1.35, -0.2, b * 1.35), foot + (0, 3.4, 0), 0.22, 0.22, "Oak", (0, 0, 1), 1) for a in (-1, 1) for b in (-1, 1)]
    m += [beam(foot + (a * 1.35, -0.2, -1.6), foot + (a * 1.35, -0.2, 1.6), 0.24, 0.24, "Oak", detail=1) for a in (-1, 1)]
    way = (tip - tail) / np.linalg.norm(tip - tail)
    side = np.cross(way, (0, 1, 0)) / np.linalg.norm(np.cross(way, (0, 1, 0)))
    rise = np.cross(side, way)
    # 위의 큰 나무와 아래의 가는 나무 사이를 엇살로 묶은 팔
    low = lambda t: tail + (tip - tail) * t - rise * 1.15 * math.sin(math.pi * min(max(t, 0), 1)) ** 0.6
    top = lambda t: tail + (tip - tail) * t
    q = np.linspace(0.0, 1.0, 10)
    m.append(beam(tail, tip, 0.30, 0.34, "Oak", detail=1))
    for k, (s, t) in enumerate(zip(q, q[1:])):
        m.append(bar(low(s), low(t), 0.17, "Oak"))
        m.append(bar(low(s) if k % 2 else top(s), top(t) if k % 2 else low(t), 0.10, "Oak"))
        m.append(bar(low(t), top(t), 0.09, "Oak"))
    m += [bar(head, p, 0.07) for p in (tip, tail, top(0.6))]
    # 팔 끝의 도르래와, 거기서 바퀴로 내려가는 밧줄
    wheel = foot + np.array((-2.0, 2.0, -0.6))
    m += [g.rod(tip - side * 0.20 - (0, 0.05, 0), tip + side * 0.20 - (0, 0.05, 0), 0.34, "Oak"), bar(tip + (0, 0.28, 0), top(0.25) + rise * 0.35, 0.05), bar(top(0.25) + rise * 0.35, wheel + (0, 1.3, 0), 0.05)]
    spin = np.linspace(0, math.tau, 17)
    rim = lambda a, r, s: wheel + (math.cos(a) * r, math.sin(a) * r, s)
    for s in (-0.42, 0.42):
        m += [bar(rim(a, 1.35, s), rim(b, 1.35, s), 0.14, "Oak") for a, b in zip(spin, spin[1:])]
        m += [bar(rim(a, 1.35, s), rim(a + math.pi, 1.35, s), 0.10, "Oak") for a in spin[:4:1] * 2]
    m += [bar(rim(a, 1.35, -0.42), rim(a, 1.35, 0.42), 0.12) for a in spin[:-1]]
    m += [beam(foot + (-2.0, -0.3, -0.6 + s), wheel + (0, 0.1, s), 0.2, 0.2, "Oak", (1, 0, 0), 1) for s in (-0.7, 0.7)]
    m += [beam(foot + (-2.0, -0.2, -0.6 + s), foot + (1.3, -0.2, -0.6 + s), 0.2, 0.2, "Oak", detail=1) for s in (-0.7, 0.7)]
    return join([v.refine(join(m), 1.5).tint(0.8), brackets()])


def brackets():
    """남탑을 두른 비계의 발. 벽에서 내민 나무와 그 밑의 버팀목이 기둥을 받친다. 기둥의 자리는 `village.scaffold`에서 잰다."""
    m, y = [], 10.0
    for k, (x, z) in enumerate(((-1, -1), (-0.33, -1), (0.33, -1), (1, -1), (1, -0.33), (1, 0.33), (1, 1), (0.33, 1), (-0.33, 1), (-1, 1), (-1, 0.33), (-1, -0.33))):
        foot = np.array((2.55 * x + 0.22 * math.sin(y * 0.5 + k), 0, 2.55 * z + 0.22 * math.cos(y * 0.43 + 2 * k)))
        wall = np.clip(foot, -1.85, 1.85)
        tip = foot + (foot - wall) * 0.3
        m.append(bar(wall + (0, y, 0), tip + (0, y, 0), 0.24, "Oak"))
        if abs(x) == 1 or z < 0:  # 서쪽 낯에서는 버팀목이 켜진 창을 가로지르므로 내민 나무만 둔다
            m.append(bar(wall + (0, y - 1.3, 0), foot + (0, y - 0.05, 0), 0.15, "Oak"))
    return join(m).tint(0.75).move(2.6, -13, 7.6)


def arch(half, spring=2.0, n=8):
    """뾰족한 홍예의 안쪽 선. 왼쪽 밑에서 꼭대기를 지나 오른쪽 밑까지다."""
    a = np.linspace(0, math.pi / 3, n)
    left = [(-half, 0.0)] + [(half - 2 * half * math.cos(t), spring + 2 * half * math.sin(t)) for t in a]
    return left + [(-x, y) for x, y in left[-2::-1]]


def stony(m):
    """나무로 짠 막대를 돌로 바꾼다."""
    m.m[:] = v.SLOTS.index("Rubble")
    return m


def strip(a, b, toward):
    """나란한 두 선 사이의 돌. 겉은 `toward`가 가리키는 쪽이다."""
    m = []
    for p in zip(a, a[1:], b[1:], b):
        p = np.array(p, float)
        n = np.cross(p[1] - p[0], p[2] - p[0]) + np.cross(p[2] - p[0], p[3] - p[0])
        if np.linalg.norm(n) > 1e-9:
            p = p if n @ toward(p.mean(0)) > 0 else p[::-1]
            m.append(quads(p, [(0, 1, 2, 3)], "Rubble", [((q[0] + q[2]) / 3, q[1] / 3) for q in p]))
    return join(m)


def gate():
    """서쪽 앞으로 내민 성문의 현관. 세 겹으로 물러나는 홍예 속에 나무 문이 반쯤 열린 채 버려졌다."""
    front, back, side, eave, top = 11.7, 8.8, 2.0, 3.5, 6.9
    rows = [(1.20, front), (1.02, front - 0.24), (0.84, front - 0.48)]
    line = arch(rows[0][0])
    half = (len(line) - 1) // 2
    edge = [(-side, 0.0)] + [(-side * (1 - t), eave + (top - eave) * t) for t in np.linspace(0, 1, half)]
    edge += [(-x, y) for x, y in edge[-2::-1]]
    at = lambda q, z: [(x, y, z) for x, y in q]
    m = [strip(at(edge, front), at(line, front), lambda _: np.array((0, 0, 1.0)))]
    for k, (wide, z) in enumerate(rows):
        deep = rows[k + 1][1] if k < 2 else back + 0.6
        m.append(strip(at(arch(wide), z), at(arch(wide), deep), lambda p: np.array((0, 1.6, p[2])) - p).tint(1.0 if k < 2 else 0.35))
        if k < 2:
            m.append(strip(at(arch(wide), deep), at(arch(rows[k + 1][0]), deep), lambda _: np.array((0, 0, 1.0))).tint(0.85 - 0.1 * k))
        m += [stony(bar((*p, z + 0.02), (*q, z + 0.02), 0.11, "Oak")).tint(1.1) for p, q in zip(arch(wide), arch(wide)[1:])]
    m.append(w.dark(1.0, 0, 4.0, 0.04).move(0, 0, back + 0.62))
    for s in (-1, 1):
        m.append(w.slab_(min(s * side, s * (side - 0.3)), max(s * side, s * (side - 0.3)), 0, eave, back, front - 0.02))
        # 모서리의 버팀벽과 뾰족탑, 박공의 갓돌
        m += [w.slab_(s * side - 0.27, s * side + 0.27, 0, 2.2, front - 0.3, front + 0.50), w.slab_(s * side - 0.22, s * side + 0.22, 2.2, 3.9, front - 0.3, front + 0.26), w.pinnacle(s * side, 3.9, front - 0.02, 0.24, 1.7)]
        m.append(stony(beam((s * (side + 0.14), eave - 0.16, front + 0.02), (0, top + 0.10, front + 0.02), 0.34, 0.20, "Oak", (0, 0, 1))))
        roof = [(s * (side + 0.12), eave - 0.2, front), (s * (side + 0.12), eave - 0.2, back), (0, top, back), (0, top, front)][::s]
        m.append(quads(roof, [(0, 1, 2, 3)], "Slate", [(q[2] / 3, 1 - 0.8 * (q[1] == top)) for q in roof]).tint(0.8))
        # 널로 짠 문짝. 왼쪽은 닫혔고 오른쪽은 안으로 밀려 열렸다
        leaf, wide = [], rows[2][0]
        for x in np.linspace(0.07, wide - 0.07, 6):
            a = math.acos((wide + x) / (2 * wide))
            leaf.append(block(0.135, 1.78 + 2 * wide * math.sin(a), 0.07, "Oak").tint(g.dice.uniform(0.9, 1.25)).move(x, 0.24 + (1.78 + 2 * wide * math.sin(a)) / 2, 0))
        leaf += [block(wide, 0.10, 0.10, "Iron").move(wide / 2, h, 0.01) for h in (0.7, 1.7, 2.5)]
        leaf = join(leaf).move(-wide, 0, 0).spin(48 if s > 0 else 0).move(wide, 0, 0)
        m.append(leaf.spin(0 if s > 0 else 180).move(0, 0, front - 0.60))
    m += [w.slab_(-side + 0.28, side - 0.28, 0, h, back + 0.6, z) for h, z in ((0.24, front + 0.20), (0.16, front + 0.55), (0.08, front + 0.90))]
    m += [w.dark(0.26, 4.55, 5.7, 0.08).move(0, 0, front + 0.02), w.pinnacle(0, top, front - 0.05, 0.16, 1.1)]
    return w.far(v.refine(join(m), 1.0), 84)


def hook():
    """빈 갈고리. 도르래 토막 밑에 쇠고리가 매달리고 곁에 돌을 걸던 사슬 둘이 늘어졌다."""
    m = [bar((s, 0, 0), (s * 0.8, -3.05, 0), 0.045) for s in (-0.13, 0.13)]
    m += [block(0.46, 0.62, 0.26).move(0, -3.3, 0), g.rod((0, -3.3, -0.19), (0, -3.3, 0.19), 0.17, "Iron"), bar((0, -3.55, 0), (0, -3.95, 0), 0.10, "Iron")]
    a = np.radians(np.linspace(95, -165, 12))
    p = [(0.34 * math.cos(t), -4.28 + 0.34 * math.sin(t), 0) for t in a]
    m += [bar(q, r, 0.13 - 0.006 * n, "Iron") for n, (q, r) in enumerate(zip(p, p[1:]))]
    return join(m).tint(0.55)


def pane():
    """남탑의 불 켜진 창. 세로 살과 가로 살이 나눈 네 칸이다."""
    k = 2
    h, y, q = 3.2, 7.6, 2.15 - 0.10 * k
    low, high, wide = y + 0.52, y + h - 0.42, 0.40
    m = []
    for s in (-1, 1):
        x0, x1 = s * 0.05, s * wide
        split = low + 1.15
        arch = [(x0, split + 0.05), (x1, split + 0.05), (x1, high - 0.44), (x1 * 0.62, high - 0.18), (x0, high - 0.03)]
        for face in ([(x0, low), (x1, low), (x1, split - 0.05), (x0, split - 0.05)], arch):
            p = [(x, y_, 0) for x, y_ in face][::s]
            m.append(quads(p, [(0, n, n + 1) for n in range(1, len(p) - 1)], v.SLOTS[0], [(0, 0)] * len(p)))
    m = join(m).move(2.6 - 0.82, -13, 7.6 + q + 0.07)
    m.m[:] = len(v.SLOTS)
    return m


def spots():
    """언덕 위에 놓을 것들. 길과 서로를 비켜 놓는다."""
    dice, rows, taken = np.random.default_rng(41), [], []
    ground = lambda x, z: float(height(np.array([x]), np.array([z]))[0][0])

    def put(what, x, z, turn, size, room, sink=0.0):
        taken.append((x, z, room))
        rows.append(f"{what} {x:.2f} {ground(x, z) - sink:.2f} {z:.2f} {turn:.0f} {size:.2f}")

    # 길을 따라 선 집들. 길 쪽을 본다
    for what, x, z in (("VilHouse", 49, 109), ("VilBarnFar", 66, 98), ("VilCottageFar", 50, 86), ("VilHouseFar", 84, 112), ("VilStableFar", 86, 88), ("VilCottageFar", -14, 108), ("VilHouseFar", -30, 96), ("VilCottageFar", -48, 88), ("VilHouseFar", 56, 64), ("VilStableFar", 10, 103)):
        k = np.hypot(WAY[:, 0] - x, WAY[:, 1] - z).argmin()
        put(what, x, z, math.degrees(math.atan2(WAY[k, 0] - x, WAY[k, 1] - z)), 1.15, 6.5, 0.35)
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(WAY, axis=0), axis=1))])
    spot = lambda far: [np.interp(far, run, WAY[:, k]) for k in (0, 1)]
    ahead = lambda far: np.subtract(spot(far + 0.5), spot(far - 0.5))
    # 길가의 등과, 벼랑 쪽의 무너진 담
    for n, far in enumerate(np.linspace(66, run[-1] - 15, 17)):
        (x, z), (a, b) = spot(far), ahead(far)
        s = 1 if n % 2 else -1
        put("VilLamp", x - b * 3.9 * s, z + a * 3.9 * s, 0, 1.6, 1.0, 0.05)
    for s in (-3.0, 3.0):  # 성문의 두 옆
        x, z = s * SIZE, 12.4 * SIZE
        put("VilLamp", x * math.cos(TURN) + z * math.sin(TURN), z * math.cos(TURN) - x * math.sin(TURN), 0, 2.0, 1.0, 0.05)
    # 성벽의 발치에 무너져 쌓인 돌
    for n in range(34):
        a = math.tau * n / 34
        q = np.array((math.copysign(min(abs(math.cos(a)) * 1.5, 1) * 18, math.cos(a)), math.copysign(min(abs(math.sin(a)) * 1.5, 1) * 38, math.sin(a)) - 5))
        x, z = q[0] * math.cos(TURN) + q[1] * math.sin(TURN), q[1] * math.cos(TURN) - q[0] * math.sin(TURN)
        if near(np.array([x]), np.array([z]))[0][0] > 5:
            put("VilBoulder" if n % 3 else "VilStoneHeap", x, z, dice.uniform(0, 360), dice.uniform(1.0, 2.2) * (1 if n % 3 else 2), 1.5, 0.3)
    for far in np.arange(92, run[-1] - 8, 3.3):
        (x, z), (a, b) = spot(far), ahead(far)
        lower = [x + b * 4.2 * s for s in (1, -1)], [z - a * 4.2 * s for s in (1, -1)]
        s = int(np.argmin([ground(x + b * 9 * s, z - a * 9 * s) for s in (1, -1)]))
        if dice.random() < 0.24:
            put("VilStoneHeap", lower[0][s], lower[1][s], dice.uniform(0, 360), 1.3, 1.0, 0.1)
        else:
            put("VilStoneWallB" if dice.random() < 0.4 else "VilStoneWall", lower[0][s], lower[1][s], math.degrees(math.atan2(-b, a)), 1.1, 1.0, 0.15)
    # 성의 발치를 받친 바위와 비탈에 솟은 바위
    for what, x, z, turn, size, sink in (("VilCastleCrag", 27, 4, 40, 1.0, 8), ("VilCastleCrag", -27, 2, 200, 1.0, 9), ("VilCastleCrag", 16, -34, 110, 1.1, 8), ("VilCrag2", 24, 62, 70, 1.3, 4), ("VilCrag2", -46, 56, 160, 1.5, 3), ("VilCrag1", 52, 52, 20, 1.4, 4), ("VilCrag0", 68, 34, 250, 1.5, 5)):
        put(what, x, z, turn, size, 7.0 * size, sink)
    clear = lambda x, z, room: near(np.array([x]), np.array([z]))[0][0] > 3.5 + room and all(math.hypot(x - a, z - b) > room + r for a, b, r in taken) and math.hypot(x, z * 0.85) > 46
    taken.append((-24, 44, 8))  # 성문 앞은 비운다
    many = 0
    while many < 330:
        x, z = dice.uniform(-150, 150), dice.uniform(-70, 160)
        # 눈앞은 비워 길이 보이게 한다.
        # 나무가 뒤의 길을 가리지 않는다.
        if not clear(x, z, 2.4) or any(near(np.array([x * (1 - k / 182)]), np.array([z - k]))[0][0] < 3 for k in (8, 14, 20, 26)) or z > 122 and abs(x - 6) < 38 or noise(np.array([x / 24]), np.array([z / 24]), 12)[0] < -0.15:
            continue
        what, size = (("VilTreeFar", 1.0), ("VilTreeBFar", 1.1), ("VilDeadTree", 1.3), ("VilBoulder", 2.2), ("VilTreeBFar", 0.9))[many % 5]
        put(what, x, z, dice.uniform(0, 360), size * dice.uniform(0.75, 1.3), 2.0 if many % 3 else 1.0, 0.2)
        many += 1
    # 낮은 덤불과 잔 바위는 비탈 어디에나 있다
    many = 0
    while many < 120:
        x, z = dice.uniform(-60, 80), dice.uniform(45, 128)
        if clear(x, z, 0.8):
            what, size = (("VilSapling", 1.5), ("VilWeeds", 2.0), ("VilBoulder", 0.9), ("VilSapling", 1.1), ("VilDeadTree", 0.45))[many % 5]
            put(what, x, z, dice.uniform(0, 360), size * dice.uniform(0.7, 1.3), 0.6, 0.1)
            many += 1
    Path(__file__).with_suffix(".txt").write_text("\n".join(rows) + "\n")
    print(len(rows), "자리")


MODELS = {"TitleHill": hill, "TitleRange": range_, "TitleCrane": crane, "TitleGate": gate, "TitleHook": hook, "TitlePane": pane}

if __name__ == "__main__":
    v.bpy.ops.wm.read_factory_settings(use_empty=True)
    v.BEAMS = [hewn(3, 1), hewn(8, 2), hewn(16, 3)]
    g.dice, v.rng = np.random.default_rng(13100), np.random.default_rng(13200)
    meshes = {name: make() for name, make in MODELS.items()}
    for name, m in meshes.items():
        print(name, len(m.p), *(q.round(2).tolist() for q in m.bounds()), flush=True)
    v.write(sys.argv[sys.argv.index("--") + 1], meshes, {})
    spots()
