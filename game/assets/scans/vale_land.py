"""끝 층에서 내려다보이는 골짜기의 땅과 그 그림을 셈한다. `sum_vale.py`가 읽어 모형으로 적는다.

python3 game/assets/scans/vale_land.py land.npz

- 원점은 남탑의 축이 성의 바닥에 닿는 데다. +x가 동쪽, +z가 남쪽이고 단위는 미터다.
- 산은 그림자 지도에 들지 않는다. 그래서 잔 굴곡과 나무와 바위가 받는 볕, 산과 성이 드리우는 그림자를 그림에 굽는다. 해의 쪽과 빛은 `weather.rs`의 `CLEAR`와 같아야 한다.
- 집의 자리는 `summit/vale.rs`의 `HOMES`를 읽는다. 창의 불이 그 표로 하나씩 꺼지기 때문이다.
"""

import math
import re
import sys
from pathlib import Path

import numpy as np
from scipy.ndimage import gaussian_filter, map_coordinates

SUN = np.array((0.56, 0.68, 0.47)) / np.linalg.norm((0.56, 0.68, 0.47))
LOW, HIGH, KEY = (np.array(c) for c in ((0.30, 0.29, 0.27), (0.42, 0.50, 0.64), (2.55, 2.25, 1.80)))
NEAR, INNER, OUTER = 330.0, 322.0, 1700.0  # 가운데 네모의 반폭, 둘레의 고리
SECTORS, SPOKES, RINGS, STEP = 8, 48, 92, 100  # 고리의 조각, 조각 하나의 살, 고리 수, 가운데의 칸
SIZE = 1024
HALF, CELLS = 1800.0, 720  # 물로 깎는 반듯한 격자
FLOOR = -6.0  # 골짜기의 바닥은 성의 언덕보다 낮다

RIVER = [(-40, -1700), (-150, -1100), (-60, -760), (-120, -520), (-70, -360), (-112, -250), (-70, -160), (-92, -70), (-82, 0), (-104, 70), (-78, 150), (-122, 250), (-90, 350), (-190, 520), (-150, 760), (-300, 1100), (-260, 1700)]
ROADS = [[(-18, -40), (-46, -44), (-70, -22), (-104, -6), (-150, -16), (-196, -4), (-246, -26), (-310, -18), (-420, -60), (-600, -40), (-900, -110), (-1700, -60)],
         [(-150, -16), (-138, -58), (-152, -104), (-140, -170), (-175, -250), (-165, -330), (-128, -420), (-160, -520), (-98, -720), (-188, -1060), (-90, -1700)], [(-176, -10), (-184, 40), (-166, 92), (-176, 160), (-215, 235), (-205, 330), (-136, 430), (-232, 560), (-190, 760), (-336, 1080), (-310, 1700)]]

ease = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))


def noise(x, z, size, seed):
    table = np.random.default_rng(seed).uniform(-1, 1, (128, 128)).astype("f4")
    # 씨마다 결을 돌려 놓아야 격자의 가로세로가 줄무늬로 비치지 않는다.
    c, s, x, z = math.cos(seed * 2.4), math.sin(seed * 2.4), np.asarray(x) / size, np.asarray(z) / size
    return map_coordinates(table, [x * c - z * s + 64, x * s + z * c + 64], order=3, mode="grid-wrap")


def fbm(x, z, size, seed, octaves=4, keep=0.5):
    return sum(keep ** k * noise(x, z, size / 2.03 ** k, seed + k) for k in range(octaves))


def solid(p, size, seed, octaves=1, keep=0.5):
    """세 축으로 읽는 얼룩. 위에서 눌러 찍은 무늬는 절벽에서 세로로 늘어지므로 바위에는 이것을 쓴다."""
    out = 0
    for k in range(octaves):
        dice = np.random.default_rng(seed + k)
        turn = np.linalg.qr(dice.normal(0, 1, (3, 3)))[0]
        out = out + keep ** k * map_coordinates(dice.uniform(-1, 1, (48, 48, 48)).astype("f4"), np.moveaxis(p @ turn * (2.03 ** k / size) + 24, -1, 0), order=2, mode="grid-wrap")
    return out


def grit(shape, seed):
    """화소만 한 알갱이. 격자에서 읽은 얼룩은 이 크기에서 천의 올처럼 비친다."""
    return np.clip(gaussian_filter(np.random.default_rng(seed).normal(0, 1, shape), 0.8) * 2.2, -1.5, 1.5)


def curve(points, step=4.0):
    """점들을 부드럽게 잇는다."""
    p = np.array([points[0], *points, points[-1]], float)
    out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        t = np.linspace(0, 1, max(2, int(np.linalg.norm(c - b) / step)), endpoint=False)[:, None]
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t ** 2 + (3 * b - a - 3 * c + d) * t ** 3))
    return np.concatenate([*out, p[-1:]])


class Field:
    """반듯한 격자에 담은 값을 아무 데서나 읽는다."""

    def __init__(self, values, half):
        self.v, self.half = values, half

    def __call__(self, x, z, order=1):
        n = self.v.shape[0]
        at = [(np.atleast_1d(k) + self.half) / (2 * self.half) * (n - 1) for k in (x, z)]
        return map_coordinates(self.v, at, order=order, mode="nearest").reshape(np.shape(x))


def square(half, n):
    c = np.linspace(-half, half, n)
    return np.meshgrid(c, c, indexing="ij")


def away(line, half, n):
    """꺾은줄에서 떨어진 거리를 담은 격자."""
    from scipy.spatial import cKDTree
    x, z = square(half, n)
    return Field(cKDTree(curve(line, 2.0)).query(np.stack([x, z], -1))[0].astype("f4"), half)


def flooded(y, base):
    """웅덩이를 물이 넘칠 때까지 메운 높이. 어디서든 `base`까지 흘러 내려갈 수 있다."""
    import heapq
    n = y.shape[0]
    h, done = y.ravel().tolist(), base.ravel().tolist()
    heap = [(h[i], i) for i in np.flatnonzero(base).tolist()]
    heapq.heapify(heap)
    around = [i * n + j for i in (-1, 0, 1) for j in (-1, 0, 1) if i or j]
    while heap:
        high, i = heapq.heappop(heap)
        for d in around:
            j = i + d
            if 0 <= j < n * n and not done[j]:
                done[j] = True
                h[j] = max(h[j], high + 0.01)
                heapq.heappush(heap, (h[j], j))
    return np.asarray(h).reshape(n, n)


def erode(y, up, base, cell, steps, cut, power=0.5, steep=1.0):
    """물이 깎은 땅(FastScape의 셈법). 비탈마다 물이 모이는 넓이를 재어 많이 흐르는 데를 깊이 판다."""
    n, y = y.shape[0], y.copy()
    near = np.array([(i, j) for i in (-1, 0, 1) for j in (-1, 0, 1) if i or j])
    dice = np.random.default_rng(21)
    far, index = np.hypot(*near.T) * cell, np.arange(n * n)
    for _ in range(steps):
        # 비탈이 반듯한 면으로 서지 않게 솟는 몫을 흩고 산등성이를 조금 무디게 한다.
        y = np.where(base, y, gaussian_filter(y, 0.45)) + up * gaussian_filter(dice.uniform(-2.5, 4.5, y.shape), 1.0)
        y = flooded(y, base)
        wide = np.pad(y, 1, constant_values=9e9)
        drop = np.stack([(y - wide[1 + i:n + 1 + i, 1 + j:n + 1 + j]) / d for (i, j), d in zip(near, far)])
        drop *= dice.uniform(0.6, 1, drop.shape)  # 골이 격자의 여덟 쪽으로만 나지 않게 한다
        best = drop.argmax(0).ravel()
        to = np.where(base.ravel(), index, index + near[best, 0] * n + near[best, 1])
        down = np.argsort(y.ravel(), kind="stable").tolist()
        water, flow = np.full(n * n, 1.0).tolist(), to.tolist()
        for i in reversed(down):
            if flow[i] != i:
                water[flow[i]] += water[i]
        water = np.asarray(water) * cell * cell
        k = (cut * water ** power / far[best]).tolist()
        h, reach = y.ravel().tolist(), (far[best] * steep).tolist()
        for i in down:
            j = flow[i]
            if j != i:
                h[i] = min((h[i] + k[i] * h[j]) / (1 + k[i]), h[j] + reach[i])
        y = np.asarray(h).reshape(n, n)
    return y, water.reshape(n, n) / 25


def land():
    """땅의 높이와 물길. 골짜기 둘레에 바위산이 세 겹으로 선다."""
    x, z = square(HALF, CELLS)
    far, a = np.hypot(x, z), np.arctan2(z, x)
    bend = far + 60 * fbm(x, z, 420, 11, 3)
    river, road = away(RIVER, HALF, CELLS).v, away(ROADS[0], HALF, CELLS).v
    lump = fbm(x, z, 380, 12, 4)
    sharp = 1 - np.abs(fbm(x, z, 300, 17, 4))
    mass = ease(285, 560, bend) * (70 + 60 * lump) + ease(520, 900, bend) * (80 + 90 * lump + 60 * sharp) + ease(900, 1350, bend) * (70 + 130 * sharp + 90 * noise(x, z, 500, 23))
    gap = np.minimum(river * 1.0, road * 1.5)
    mass = np.maximum(mass, 45 * ease(330, 600, bend)) * (0.10 + 0.90 * np.maximum(ease(40, 330 + 0.10 * far, gap + 25 * noise(x, z, 90, 24)), ease(1060, 1330, far)))  # 내와 길은 먼 산 뒤로 굽어 숨는다
    base = (bend < 270) | (far > 1760) | (river < 9) & (far < 1150)
    mass = np.where(base, 0, mass * (1 + 0.5 * fbm(x, z, 110, 25, 5)))
    # 낮은 데서 솟게 해야 골이 나뭇가지처럼 이어진다. 성긴 격자에서 큰 골을 내고 촘촘한 격자에서 잔골을 낸다.
    up, cell = np.where(base, 0, np.maximum(mass, 3)), 2 * HALF / (CELLS - 1)
    y, _ = erode(np.where(base, 0, 2 + noise(x, z, 30, 29))[::2, ::2], up[::2, ::2] * 0.05, base[::2, ::2], cell * 2, 46, 0.19, 0.5, 1.25)
    y = map_coordinates(y, np.mgrid[:CELLS, :CELLS] / 2, order=1, mode="nearest")
    y, water = erode(np.where(base, 0, y + 1.5 * noise(x, z, 14, 30)), up * 0.05, base, cell, 8, 0.19, 0.5, 1.25)
    wide = lambda a: gaussian_filter(a, 30)
    y = 0.78 * y * np.clip(wide(mass) / np.maximum(wide(y), 1), 0.2, 4.0)
    y = gaussian_filter(y, 0.7)
    # 골짜기의 바닥은 잔잔히 굽고, 성은 낮은 바위 언덕에 앉았다.
    y += FLOOR + (1.6 * fbm(x, z, 70, 26, 3) + 3.0 * ease(30, 130, river)) * ease(560, 300, bend)
    hill = np.hypot(np.maximum(np.abs(x - 96) - 120, 0), np.maximum(np.abs(z + 72) - 90, 0)) + 9 * noise(x, z, 34, 27)
    y = y + (np.maximum(y, 0) * 0 - y) * ease(30, 4, hill)
    y -= 2.4 * ease(11, 5, river) * ease(700, 500, far)
    return Field(y.astype("f4"), HALF), Field(np.log(water).astype("f4"), HALF)


def homes():
    """`vale.rs`의 표: (x, z, 보는 쪽(도), 생김새)."""
    text = (Path(__file__).parents[2] / "src/summit/vale.rs").read_text()
    table = text[text.index("pub const HOMES"):]
    return [tuple(float(v) for v in row) for row in re.findall(r"\(\s*(-?[\d.]+),\s*(-?[\d.]+),\s*(-?[\d.]+),\s*(\d)\)", table[:table.index("];")])]


# 성의 덩어리: (가운데 x, z, 반폭 x, z, 높이). 그림자만 드리운다. 모형은 `sum_vale.py`가 짓는다.
CASTLE = [(0, 0, 15, 15, 150), (0, -96, 17, 17, 102), (0, -96, 12, 12, 126), (0, -96, 6, 6, 160), (0, -48, 20, 20, 50), (92, -48, 76, 9, 53), (92, -48, 76, 21, 24), (92, -48, 9, 32, 50), (100, -104, 15, 15, 54), (204, -50, 22, 24, 32), (80, -176, 12, 12, 62)]


# 1층의 회랑이 지나는 길: 북탑에서 나와 너새의 둥근 탑을 감고 그 벽으로 든다. 모형도 이것을 읽는다.
GALLERY = [(14, -108), (34, -116), (47, -134), (52, -155)] + [(80 + r * math.cos(math.radians(a)), -176 - r * math.sin(math.radians(a))) for a, r in [(180, 27), (150, 27), (120, 27), (90, 27), (60, 27), (30, 27), (0, 27), (-30, 27), (-60, 27), (-88, 26), (-108, 22), (-124, 16), (-134, 11)]]


def shade(height, x, z, y, reach, step, blocks=None):
    """`(x, y, z)`에 해가 드는 몫(0~1). 해 쪽으로 걸어가며 가리는 것을 본다."""
    way, rise = SUN[[0, 2]] / np.hypot(SUN[0], SUN[2]), SUN[1] / np.hypot(SUN[0], SUN[2])
    out = np.ones(x.shape, "f4")
    for t in np.arange(step, reach, step):
        over = y + 0.4 + t * rise - (blocks or height)(x + way[0] * t, z + way[1] * t)
        out = np.minimum(out, np.clip(0.5 + over / (0.6 + 0.035 * t), 0, 1))
    return out


def crowns(x, z, size, seed):
    """숲의 우듬지. 나무마다의 (가운데에서 떨어진 몫, 제비)이다."""
    i, j = np.floor(x / size).astype(int), np.floor(z / size).astype(int)
    dice = np.random.default_rng(seed).random((3, 256, 256)).astype("f4")
    best, luck = np.full(x.shape, 9.0, "f4"), np.zeros(x.shape, "f4")
    for a in (-1, 0, 1):
        for b in (-1, 0, 1):
            p, q = (i + a) % 256, (j + b) % 256
            d = np.hypot(x / size - i - a - 0.15 - 0.7 * dice[0, p, q], z / size - j - b - 0.15 - 0.7 * dice[1, p, q]) / (0.62 + 0.45 * dice[2, p, q])
            near = d < best
            best, luck = np.where(near, d, best), np.where(near, dice[2, p, q], luck)
    return best, luck


class Vale:
    def __init__(self):
        self.y, self.water = land()
        self.river, self.road = away(RIVER, HALF, 1440), [away(r, HALF, 1440) for r in ROADS]
        self.wide = Field(gaussian_filter(self.y.v, 5), HALF)
        self.homes = homes()
        # 성과 집이 가리는 것까지 담은 촘촘한 높이.
        n = 1400
        x, z = square(NEAR + 20, n)
        top = self.y(x, z)
        ground = top.copy()
        for cx, cz, hx, hz, high in CASTLE:
            top = np.where((np.abs(x - cx) < hx) & (np.abs(z - cz) < hz), np.maximum(top, high), top)
        for gx, gz in curve(GALLERY, 3.0):
            top = np.where(np.hypot(x - gx, z - gz) < 5, np.maximum(top, 34), top)
        self.built = np.zeros(x.shape, "f4")
        for hx, hz, turn, kind in self.homes:
            q = math.radians(turn)
            u, w = (x - hx) * math.cos(q) - (z - hz) * math.sin(q), (x - hx) * math.sin(q) + (z - hz) * math.cos(q)
            half, deep, high = ((5.0, 3.9, 8.2), (5.5, 4.2, 10.0), (7.4, 4.6, 8.8), (5.0, 9.5, 14.0))[int(kind)]
            roof = high - np.abs(w) / deep * 4.2
            top = np.where((np.abs(u) < half) & (np.abs(w) < deep), np.maximum(top, self.y(hx, hz) + roof), top)
            self.built = np.maximum(self.built, ease(19, 7, np.hypot(u, w)))
        self.solid = Field(np.maximum(top, ground), NEAR + 20)
        self.built = Field(self.built, NEAR + 20)

    def woods(self, x, z, y=None):
        """숲이 덮은 몫. 산의 아랫도리와 골을 따라 오르고, 가파른 바위와 높은 데에는 없다."""
        y = self.y(x, z) if y is None else y
        far = np.hypot(x, z)
        steep = self.steep(x, z)
        line = 105 + 75 * noise(x, z, 210, 51) + 9 * (self.water(x, z) - 2)
        hills = ease(line + 45, line - 45, y + 24 * noise(x, z, 40, 52)) * ease(1.30, 0.92, steep) * ease(262, 320, far + 45 * noise(x, z, 75, 53))
        glade = ease(0.05, 0.30, fbm(x, z, 120, 54, 3) + 0.36)
        bank = ease(26, 14, self.river(x, z) + 9 * noise(x, z, 24, 55)) * ease(-0.15, 0.25, noise(x, z, 34, 56)) * ease(8, 10, self.river(x, z))
        grove = ease(0.50, 0.62, fbm(x, z, 88, 57, 3)) * ease(95, 130, np.abs(x + 165) + np.abs(z) * 0.4) * ease(130, 160, np.hypot(x - 60, z + 50))
        clear = np.minimum.reduce([ease(6, 11, r(x, z)) for r in self.road])
        return np.clip(np.maximum.reduce([hills * glade, bank, grove * ease(420, 300, far)]), 0, 1) * clear

    def steep(self, x, z, d=6.0):
        return np.hypot(self.y(x + d, z) - self.y(x - d, z), self.y(x, z + d) - self.y(x, z - d)) / (2 * d)

    def paint(self, x, z, mesh, fine):
        """그림 한 장. `mesh`는 모형의 법선, `fine`은 이 그림의 한 화소가 놓인 칸의 두 변(m)이다."""
        y, far = self.y(x, z, 3), np.hypot(x, z)
        river, road = self.river(x, z), np.minimum.reduce([r(x, z) for r in self.road])
        steep, wood = self.steep(x, z), self.woods(x, z, y)
        blend = lambda c, a, to: c + (np.asarray(to) - c) * a[..., None]
        fuzz, grain = fbm(x, z, 9, 61, 3), grit(x.shape, int(abs(x[0, 0]) + 3 * abs(z[0, 0])))
        # 풀밭과 밭. 밭은 큰 덩어리마다 이랑의 쪽이 다르다.
        tone = np.array((0.125, 0.120, 0.045)) * (1 + 0.30 * fbm(x, z, 46, 62, 4) + 0.16 * fuzz)[..., None]
        tone = blend(tone, ease(-0.2, 0.6, noise(x, z, 95, 63)) * 0.6, (0.190, 0.155, 0.062))
        tone = tone * (1 + 0.26 * grain)[..., None]
        block = np.round(1.4 * noise(x, z, 190, 64)) * 0.55 + 0.30
        u = (x * np.cos(block) + z * np.sin(block)) / 52 + 0.25 * noise(x, z, 130, 65)
        w = (-x * np.sin(block) + z * np.cos(block)) / 25 + 0.12 * noise(x, z, 90, 66)
        iu, iw = np.floor(u).astype(int), np.floor(w).astype(int)
        luck = np.random.default_rng(67).random((2, 64, 64))[:, iu % 64, iw % 64]
        crops = np.array(((0.34, 0.235, 0.085), (0.115, 0.075, 0.042), (0.130, 0.140, 0.045), (0.27, 0.185, 0.072), (0.155, 0.135, 0.055), (0.085, 0.100, 0.034), (0.21, 0.150, 0.065)))
        crop = crops[(luck[0] * 7).astype(int)] * (0.86 + 0.24 * luck[1] + 0.16 * fuzz + 0.14 * (luck[0] * 7 % 1 > 0.5) * np.sin((w * 25 + 1.2 * fuzz) * math.tau / 3.4) + 0.12 * grain)[..., None]
        tilled = ease(290, 235, far + 30 * noise(x, z, 60, 68)) * ease(0.16, 0.10, steep) * ease(16, 24, river) * ease(70, 105, np.hypot(np.maximum(np.abs(x - 76) - 76, 0), np.maximum(np.abs(z + 62) - 60, 0)) + 50) * (luck[1] > 0.22)
        tone = blend(tone, np.clip(tilled, 0, 1), crop)
        edge = np.minimum(np.abs(u - np.round(u)) * 52, np.abs(w - np.round(w)) * 25)
        # 밭둑의 덤불.
        open_ = ease(5, 8, road) * (1 - self.built(x, z) * (far < NEAR))
        clump, odd = crowns(x, z, 3.4, 168)
        hedge = ease(2.0, 1.0, edge + 1.3 * noise(x, z, 6, 69)) * tilled * (noise(x, z, 26, 70) > 0.05) * (clump < 0.95) * open_
        # 바위. 기운 켜가 띠로 드러나고 골에는 부서진 돌이 흘러내렸다.
        layer = (y + 0.16 * x - 0.10 * z + 7 * noise(x, z, 60, 71)) / 15
        spot = np.stack([x, y * 1.25, z], -1)
        band = 0.5 + 0.5 * np.sin(layer * math.tau + 2 * noise(x, z, 130, 72)) * np.cos(layer * 2.7)
        rock = np.array((0.152, 0.138, 0.118)) * (0.82 + 0.22 * band + 0.34 * solid(spot, 17, 73, 4) + 0.14 * grain)[..., None]
        rock = blend(rock, ease(0.0, 0.7, noise(x, z, 75, 74)) * 0.5, (0.178, 0.142, 0.100))
        scree = ease(3.0, 5.2, self.water(x, z) + 0.6 * fuzz) * ease(0.95, 0.60, steep)
        rock = blend(rock, scree * 0.75, np.array((0.200, 0.184, 0.158)))
        bare = ease(0.52, 0.84, steep + 0.20 * solid(spot, 26, 75, 4) + 0.0012 * np.maximum(y - 120, 0))
        turf = np.array((0.150, 0.130, 0.060)) * (1 + 0.25 * fuzz)[..., None]
        tone = blend(tone, ease(20, 90, y), turf)
        tone = tone + (rock - tone) * bare[..., None]
        # 길과 마당과 내.
        tone = blend(tone, self.built(x, z) * 0.75 * (far < NEAR), np.array((0.190, 0.150, 0.100)))
        tone = blend(tone, ease(4.6, 2.6, road + 0.8 * fuzz) * ease(1500, 900, far), (0.33, 0.265, 0.175))
        water = ease(7.6, 6.4, river + 0.8 * noise(x, z, 12, 76)) * ease(1200, 800, far)
        tone = blend(tone, ease(12.5, 8.5, river + 1.5 * noise(x, z, 12, 76)) * 0.7 * ease(1200, 800, far), (0.235, 0.205, 0.150))
        # 숲. 우듬지마다 볕 드는 쪽과 그늘이 있다.
        big = np.clip(0.55 * max(fine), 0, 1)  # 화소보다 작은 나무는 뭉갠다
        size = 5.2 + 3.2 * big
        gone, pick = crowns(x + 1.5 * noise(x, z, 5, 77), z + 1.5 * noise(x, z, 5, 78), size, 79)
        thick = wood > 0.35 + 0.35 * (pick - 0.5)
        kind = noise(x, z, 85, 80) + 0.9 * (pick - 0.5) + 0.004 * (y - 40)
        pine, gold = np.array((0.034, 0.046, 0.022)), np.array(((0.100, 0.076, 0.028), (0.066, 0.070, 0.026), (0.088, 0.053, 0.026), (0.122, 0.096, 0.036)))[(pick * 3.999).astype(int)]
        leaf = gold + (pine - gold) * ease(-0.25, 0.10, kind)[..., None]
        # 나무 밑은 그늘지고 빛깔이 고르다. 모형으로 세운 나무가 그 위에서 읽힌다.
        leaf = blend(leaf, np.full(x.shape, 0.55), (0.052, 0.050, 0.026)) * (0.66 + 0.30 * pick + 0.16 * fbm(x, z, 2.6, 81, 2))[..., None]
        dome = np.where(thick, 4.0 * np.sqrt(np.clip(1 - gone ** 2, 0, 1)), 0)
        forest = np.where(thick, 1.0, 0.0)
        tone = tone + (leaf - tone) * forest[..., None]
        tone = blend(tone, hedge, (0.062, 0.064, 0.028)) * (1 - 0.35 * hedge * clump)[..., None]
        # 잔 굴곡의 법선. 화소의 두 변으로 바로 잰다.
        rough = bare * (1 - forest)
        crack = 1 - np.abs(solid(spot, 52, 82, 6, 0.58))
        tone = tone * (1 - rough * ease(0.55, 0.98, crack) * 0.45)[..., None]
        cragged = -6.5 * crack * rough + 1.6 * np.abs(((layer * 2) % 1) - 0.5) * rough
        bump = y + dome + 0.25 * fuzz + 2.0 * hedge * np.sqrt(np.clip(1.05 - clump ** 2, 0, 1)) + 0.12 * grain
        p = np.stack([x, bump, z], -1) + mesh * cragged[..., None]  # 바위는 제 낯에서 파인다
        du, dv = np.gradient(p, axis=1), np.gradient(p, axis=0)
        n = np.cross(dv, du)
        n *= np.sign(n[..., 1:2])
        n /= np.linalg.norm(n, axis=-1, keepdims=True)
        vis = shade(self.y, x, z, y, 900, 9.0)
        if far.max() < 600:
            vis = np.minimum(vis, shade(self.y, x, z, y, 190, 0.9, lambda a, b: np.where(np.maximum(np.abs(a), np.abs(b)) < NEAR + 18, self.solid(a, b), -99)))
        deep = np.clip((self.wide(x, z) - y) / 40, -0.35, 0.75)
        hole = (1 - 0.62 * np.clip(deep, 0, 1)) * (1 + 0.15 * np.clip(-deep, 0, 1)) * np.where(forest > 0, 0.42 + 0.58 * np.clip(1.15 - gone, 0, 1), 1.0)
        # 숲의 북서쪽 가장자리로 그늘이 진다.
        cast = ease(0.2, 0.7, self.woods(x + 5 * SUN[0], z + 5 * SUN[2])) * (1 - forest)
        vis = vis * (1 - 0.65 * cast)
        light = lambda n, sun: (LOW + (HIGH - LOW) * (n[..., 1:2] * 0.5 + 0.5), KEY * np.maximum(n @ SUN, 0)[..., None] * sun)
        ambient, direct = light(n, vis[..., None])
        # 셰이더의 `VALE`도 해를 등지는 비탈의 볕을 같은 곡선으로 거둔다.
        dusk = ease(-0.05, 0.30, mesh @ SUN)[..., None]
        flat, full = light(mesh, dusk)
        # 모형은 해를 등졌는데 잔 굴곡만 해를 보는 데가 희게 타지 않게 누른다.
        out = tone * np.minimum((ambient * hole[..., None] + direct * dusk) / (flat + full) / 1.15, 1.45)
        # 내는 하늘을 비춘다.
        glint = np.array((0.155, 0.205, 0.240)) * (0.80 + 0.25 * noise(x, z, 14, 83) + 0.12 * fuzz)[..., None]
        out = out + (glint * (0.55 + 0.45 * vis[..., None]) - out) * water[..., None]
        return np.clip(out, 0, 1)


def normals(x, y, z):
    p = np.stack([x, y, z], -1)
    n = np.cross(np.gradient(p, axis=1), np.gradient(p, axis=0))
    n *= np.sign(n[..., 1:2])
    return n / np.linalg.norm(n, axis=-1, keepdims=True)


def spread(a, n):
    """모형의 점에 둔 값을 그림의 화소로 편다."""
    i, j = (np.linspace(0, k - 1, n) for k in a.shape[:2])
    grid = np.meshgrid(i, j, indexing="ij")
    return np.stack([map_coordinates(a[..., k], grid, order=1) for k in range(a.shape[2])], -1)


def make(path, size=SIZE):
    vale, out = Vale(), {}
    # 가운데의 네모: [남북, 동서]의 차례라 그림의 가로가 x다.
    c = np.linspace(-NEAR, NEAR, STEP + 1)
    z, x = np.meshgrid(c, c, indexing="ij")
    y = vale.y(x, z, 3)
    n = normals(x, y, z)
    out["near"] = np.stack([x, y, z], -1)
    out["near_n"] = n
    half = STEP // 2
    for k in range(4):
        i, j = k // 2, k % 2
        px = np.linspace(-NEAR + j * NEAR, j * NEAR, size)
        pz = np.linspace(-NEAR + i * NEAR, i * NEAR, size)
        gz, gx = np.meshgrid(pz, px, indexing="ij")
        out[f"near{k}"] = vale.paint(gx, gz, spread(n[i * half:(i + 1) * half + 1, j * half:(j + 1) * half + 1], size), (NEAR / size,) * 2)
        print("near", k, flush=True)
    # 둘레의 고리: [안팎, 각]의 차례다.
    turns = SECTORS * SPOKES
    ring = lambda v: INNER * (OUTER / INNER) ** v
    r, a = np.meshgrid(ring(np.linspace(0, 1, RINGS + 1)), np.arange(-2, turns + 3) * math.tau / turns, indexing="ij")
    x, z = r * np.cos(a), r * np.sin(a)
    y = vale.y(x, z, 3)
    n = normals(x, y, z)[:, 2:-2]
    out["far"] = np.stack([x, y, z], -1)[:, 2:-2]
    out["far_n"] = n
    for k in range(SECTORS):
        gr, ga = np.meshgrid(ring(np.linspace(0, 1, size)), np.linspace(k, k + 1, size) * math.tau / SECTORS, indexing="ij")
        out[f"far{k}"] = vale.paint(gr * np.cos(ga), gr * np.sin(ga), spread(n[:, k * SPOKES:(k + 1) * SPOKES + 1], size), (gr.mean() * math.tau / SECTORS / size, 1.0))
        print("far", k, flush=True)
    # 나무가 설 자리: 숲의 가장자리와 산등성이에 더 많다.
    dice, trees = np.random.default_rng(91), []
    for count, lo, hi in ((36000, 60, 330), (130000, 330, 900)):
        r, a = np.sqrt(dice.uniform(lo ** 2, hi ** 2, count)), dice.uniform(0, math.tau, count)
        x, z = r * np.cos(a), r * np.sin(a)
        y = vale.y(x, z)
        ridge = ease(1.5, 7.0, y - vale.wide(x, z))
        wood = vale.woods(x, z, y)
        keep = dice.random(count) < ease(0.35, 0.6, wood) * (0.55 if hi < 400 else 0.22 + 0.78 * ridge) * (1 if hi < 400 else 0.75)
        keep &= vale.built(x, z) < 0.2 if hi < 400 else True
        kind = noise(x, z, 85, 80) + dice.uniform(-0.45, 0.45, count) + 0.004 * (y - 40)
        trees.append(np.stack([x, y, z, kind, dice.random(count)], -1)[keep])
    # 밭둑과 마을의 나무 몇 그루.
    out["trees"] = np.concatenate(trees)
    print("나무", [len(t) for t in trees], "산", float(out["far"][..., 1].max()))
    out["homes"] = np.array([(x, float(vale.y(x, z)), z, turn, kind) for x, z, turn, kind in vale.homes])
    out["gallery"] = curve(GALLERY, 1.0)
    np.savez(path, **{k: v.astype("f4") for k, v in out.items()})


if __name__ == "__main__":
    make(sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else SIZE)
