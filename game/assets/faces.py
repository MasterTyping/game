"""대화창 머그샷(배경이 투명한 512x512 PNG)을 일본 애니메이션 풍으로 그린다.

python3 game/assets/faces.py game/assets/portraits [이름 ...]

선은 검정 대신 면의 색을 어둡게 한 것, 그늘은 경계가 딱 떨어지는 한두 단이다. 빛은 왼쪽 위, 테두리 빛은 오른쪽에서 온다.
좌표는 512 기준이고 네 배로 그려 줄인다.
"""

import sys
from math import cos, radians, sin, pi
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

S = 4  # 이만큼 크게 그려 줄인다.
M = 40  # 화면 밖으로 이어지는 면의 그늘이 가장자리에서 끊기지 않게 두는 여백
N = (512 + 2 * M) * S


# ---- 색 ----

def rgb(c):
    return np.array([c >> 16 & 255, c >> 8 & 255, c & 255], float) if isinstance(c, int) else np.array(c, float)


def mix(a, b, t):
    return rgb(a) * (1 - t) + rgb(b) * t


def dark(c, k=1.0):
    """그늘. 어두워지면서 보랏빛으로, 노랑과 주황은 탁해지지 않게 붉은빛으로 기운다."""
    c = rgb(c)
    warm = max(0, c[0] - c[2]) / 255
    return mix(c, c * (0.70 + 0.16 * warm, 0.64 - 0.02 * warm, 0.84 - 0.25 * warm), k)


def ink(c):
    """선. 면의 색이 남은 어두운 색이다."""
    return rgb(c) * (0.34, 0.27, 0.42) + (12, 4, 18)


def lite(c, t=0.5):
    return mix(c, 0xffffff, t)


# ---- 모양 ----

def curve(pts, closed=True, steps=14):
    """점을 지나는 매끄러운 선. 셋째 값이 있는 점은 뾰족하게 꺾인다."""
    p = np.array([q[:2] for q in pts], float)
    sharp = [len(q) > 2 for q in pts]
    n = len(p)
    out = []
    for i in range(n if closed else n - 1):
        a, b = p[i], p[(i + 1) % n]
        before = None if sharp[i] or (not closed and i == 0) else p[i - 1]
        after = None if sharp[(i + 1) % n] or (not closed and i == n - 2) else p[(i + 2) % n]
        size = np.hypot(*(b - a)) + 1e-6

        def slope(u, v, w):
            # 간격이 다른 점 사이에서 고리가 생기지 않게 거리로 나눈다.
            d, e = np.hypot(*(v - u)) + 1e-6, np.hypot(*(w - v)) + 1e-6
            return ((v - u) / d * e + (w - v) / e * d) / (d + e) * size
        end = None if after is None else slope(a, b, after)
        start = None if before is None else slope(before, a, b)
        start = (b - a if end is None else 1.5 * (b - a) - end / 2) if start is None else start
        end = 1.5 * (b - a) - start / 2 if end is None else end
        t = np.linspace(0, 1, steps, endpoint=False)[:, None]
        out.append(a * (2 * t**3 - 3 * t**2 + 1) + start * (t**3 - 2 * t**2 + t) + b * (3 * t**2 - 2 * t**3) + end * (t**3 - t**2))
    if not closed:
        out.append(p[-1:])
    return np.concatenate(out)


def oval(x, y, rx, ry, turn=0, start=0, end=360, n=60):
    t = np.radians(np.linspace(start, end, n, endpoint=(end - start) % 360 != 0))
    c, s = cos(radians(turn)), sin(radians(turn))
    u, v = np.cos(t) * rx, np.sin(t) * ry
    return np.stack([x + u * c - v * s, y + u * s + v * c], 1)


def flip(pts, x=256):
    return [(2 * x - p[0], *p[1:]) for p in pts][::-1]


def both(half, x=256):
    """왼쪽 절반(위에서 아래로)을 거울처럼 이어 닫힌 모양을 만든다."""
    return half + flip(half, x)


def normals(p):
    d = np.gradient(p, axis=0)
    return np.stack([-d[:, 1], d[:, 0]], 1) / (np.hypot(d[:, 0], d[:, 1])[:, None] + 1e-6)


def shift(mask, x, y):
    """밝은 쪽으로 옮긴 것과 겹치지 않는 자리가 그늘이나 테두리 빛이 된다."""
    x, y = round(x * S), round(y * S)
    return ImageChops.subtract(mask, mask.crop((x, y, x + N, y + N)))


class Art:
    def __init__(self):
        self.img = Image.new("RGBA", (N, N))
        self.turns = [np.eye(3)]

    # 머리를 기울이거나 좌우로 뒤집을 때 그 안의 점을 모두 옮긴다.
    def push(self, x=0, y=0, turn=0, sx=1.0, sy=1.0, about=(0, 0)):
        c, s = cos(radians(turn)), sin(radians(turn))
        ax, ay = about
        m = np.array([[c * sx, -s * sy, x + ax], [s * sx, c * sy, y + ay], [0, 0, 1]]) @ [[1, 0, -ax], [0, 1, -ay], [0, 0, 1]]
        self.turns.append(self.turns[-1] @ m)

    def pop(self):
        self.turns.pop()

    def at(self, pts):
        m = self.turns[-1]
        return np.asarray(pts, float) @ m[:2, :2].T + m[:2, 2]

    def mask(self, *polys):
        m = Image.new("L", (N, N))
        for p in polys:
            ImageDraw.Draw(m).polygon([tuple(q) for q in (self.at(p) + M) * S], fill=255)
        return m

    def paint(self, mask, color, opacity=1.0, clip=None):
        """`color`는 한 색이거나 (색, 색, 시작점, 끝점)인 그러데이션이다."""
        if clip is not None:
            mask = ImageChops.multiply(mask, clip)
        box = mask.getbbox()
        if not box:
            return
        mask = mask.crop(box)
        if opacity < 1:
            mask = mask.point(lambda v: round(v * opacity))
        if isinstance(color, tuple) and len(color) == 4:
            a, b, p, q = color
            p, q = (self.at([p, q]) + M) * S
            y, x = np.mgrid[box[1]:box[3], box[0]:box[2]]
            d = q - p
            t = np.clip(((x - p[0]) * d[0] + (y - p[1]) * d[1]) / (d @ d), 0, 1)[..., None]
            top = Image.fromarray((rgb(a) * (1 - t) + rgb(b) * t).clip(0, 255).astype(np.uint8), "RGB").convert("RGBA")
        else:
            top = Image.new("RGBA", mask.size, tuple(int(v) for v in rgb(color).clip(0, 255)))
        top.putalpha(mask)
        self.img.alpha_composite(top, box[:2])

    def line(self, pts, width, color, taper=(0.35, 0.35), opacity=1.0, clip=None, raw=False):
        """양 끝이 가늘어지는 펜 선."""
        p = pts if raw else curve(pts, closed=False)
        d = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]
        t = d / d[-1]
        w = np.ones(len(t))
        for u, k in ((t, taper[0]), (1 - t, taper[1])):
            if k:
                w = np.minimum(w, np.sin(np.clip(u / k, 0, 1) * pi / 2))
        o = normals(p) * (width / 2 * w)[:, None]
        self.paint(self.mask(np.r_[p + o, (p - o)[::-1]]), color, opacity, clip)

    def edge(self, p, width, color, clip=None):
        """닫힌 모양의 테두리. 빛을 등진 오른쪽 아래가 굵다."""
        p = np.r_[p, p[:1]]
        n = normals(p)
        area = np.sum(p[:-1, 0] * p[1:, 1] - p[1:, 0] * p[:-1, 1])
        out = -n if area > 0 else n
        w = width * (0.78 + 0.36 * (out @ (0.6, 0.8)))
        o = n * (w / 2)[:, None]
        m = Image.new("L", (N, N))
        draw = ImageDraw.Draw(m)
        q = (self.at(np.stack([p + o, p - o], 1).reshape(-1, 2)) + M) * S
        for a in range(0, len(q) - 2, 2):
            draw.polygon([tuple(q[a]), tuple(q[a + 1]), tuple(q[a + 3]), tuple(q[a + 2])], fill=255)
        c = (self.at(p) + M) * S
        size = abs(np.linalg.det(self.turns[-1])) ** 0.5
        for (x, y), r in zip(c, w * size * S / 2):
            draw.ellipse((x - r, y - r, x + r, y + r), fill=255)
        self.paint(m, color, 1.0, clip)

    def form(self, pts, color, shade=(9, 8), rim=None, width=4.2, line=None, clip=None, deep=None, raw=False):
        """면, 그늘, 테두리 빛, 선을 차례로 그리고 그 안에 더 그릴 때 쓸 자리를 돌려준다."""
        p = pts if raw else curve(pts)
        m = self.mask(p)
        if clip is not None:
            m = ImageChops.multiply(m, clip)
        base = color[0] if isinstance(color, tuple) else color
        self.paint(m, color)
        if shade:
            low = tuple([dark(color[0]), dark(color[1]), *color[2:]]) if isinstance(color, tuple) else dark(color)
            self.paint(shift(m, *shade), low)
            if deep:
                self.paint(shift(m, shade[0] * deep, shade[1] * deep), dark(low if not isinstance(low, tuple) else low[0]), 0.55)
        if rim is not None:
            self.paint(shift(m, 5, -2.5), rim, 0.85)
        if width:
            self.edge(p, width, ink(base) if line is None else line, clip)
        return m

    def glow(self, x, y, rx, ry, color, opacity, clip=None, soft=0.4):
        """부드러운 빛이나 홍조."""
        m = self.mask(oval(x, y, rx * (1 - soft / 2), ry * (1 - soft / 2)))
        self.paint(m.filter(ImageFilter.GaussianBlur(min(rx, ry) * soft * S / 2)), color, opacity, clip)

    def save(self, path):
        side = M * S
        out = self.img.crop((side, side, N - side, N - side)).resize((512, 512), Image.Resampling.BOX)

        # 눈에 띄지 않는 끝 두 비트를 버리면 파일이 작아진다.
        Image.fromarray(np.asarray(out) & 0xFC | np.asarray(out) >> 6).save(path, optimize=True)


# ---- 머리카락 ----

def spine(pts, w, steps=78):
    """뿌리에서 부풀었다가 끝이 뾰족해지는 가닥의 (왼쪽, 가운데, 오른쪽)."""
    p = curve(pts, closed=False, steps=max(4, steps // (len(pts) - 1)))
    t = np.linspace(0, 1, len(p))
    wide = w / 2 * (0.82 + 0.45 * np.sin(np.minimum(t * 1.5, 1) * pi)) * (1 - t**2.2)
    o = normals(p) * wide[:, None]
    return p + o, p, p - o


def lock(a, pts, w, hair, rim=None, shine=True, strands=1, width=3.6):
    """머리카락 한 가닥. `hair`는 (뿌리 색, 끝 색)."""
    left, mid, right = spine(pts, w)
    whole = np.r_[left, right[::-1]]
    m = a.mask(whole)
    root, tip = hair
    a.paint(m, (root, tip, mid[len(mid) // 4], mid[-1]))
    # 가운데 줄기의 오른쪽 아래를 그늘로 둔다.
    a.paint(shift(m, w * 0.20, w * 0.13), (dark(root), dark(tip), mid[len(mid) // 4], mid[-1]))
    if shine:
        n = len(mid)
        i, j, u = round(n * 0.26), round(n * 0.44), n // 26
        # 위아래가 뾰족한 광택이 가닥마다 이어져 머리에 띠를 두른 것처럼 보인다.
        def across(at, k):
            return tuple(left[at] * (1 - k) + right[at] * k)
        band = curve([(*across(i - 2 * u, 0.2), 1), across((i + j) // 2, 0.10), (*across(j + u, 0.24), 1), across((i + j) // 2 + u, 0.36),
                      (*across(j - u, 0.52), 1), across((i + j) // 2 - u, 0.58), (*across(i + u, 0.5), 1), across(i + 2 * u, 0.35)])
        a.paint(a.mask(band), lite(mix(root, tip, 0.5), 0.5), 0.9, m)
    if rim is not None:
        a.paint(shift(m, 3.4, -1.5), rim, 0.8)
    color = ink(mix(root, tip, 0.3))
    for s in range(strands):
        k = 0.30 + 0.4 * s
        at = left * (1 - k) + right * k
        a.line(at[len(at) // 6: -len(at) // 5], width * 0.55, color, (0.5, 0.7), 0.75, raw=True)
    for side in (left, right):
        a.line(side, width, color, (0.25, 0.12), raw=True)
    return whole


# ---- 얼굴 ----

SKIN = 0xffe3d0
SKIN_LOW = 0xf3b3a4
SKIN_INK = 0x8a4650


def spark(x, y, r):
    return np.array([(x + cos(n * pi / 4) * r * (0.32 if n % 2 else 1), y + sin(n * pi / 4) * r * (0.32 if n % 2 else 1.25)) for n in range(8)])


def eye(a, x, y, s, colors, mood, lash=0.5, lashes=0, size=1.0, white=0xffffff, slit=False, star=False, fold=SKIN_INK):
    """`s`는 바깥쪽 방향(-1 왼쪽, 1 오른쪽), `colors`는 홍채의 (위, 아래). 반사광은 양쪽이 같은 방향이다."""
    top, low = colors
    tone = mix(ink(top), 0x2a1526, 0.45)
    a.push(x, y, sx=s * size, sy=size)
    if mood == "happy":
        a.line([(-31, 9), (-18, -11), (0, -18), (19, -10), (33, 11)], (6.5 + 3 * lash), tone, (0.45, 0.32))
        if lash > 0.5:
            a.line([(27, 0), (37, -1), (45, -7)], 5.5, tone, (0.1, 0.8))
        for n in range(lashes):
            a.line([(19 + n * 7, -10 + n * 6), (30 + n * 7, -15 + n * 6)], 4.5, tone, (0.1, 0.9))
        a.pop()
        return
    if mood == "wince":
        for end in ((-27, -20), (-25, 21)):
            a.line([end, (0, end[1] * 0.42 + 1), (27, 2)], (6 + 3 * lash), tone, (0.4, 0.05))
        a.paint(a.mask(oval(26, 2, 4.4, 4.4)), tone)
        a.pop()
        return
    drop = 11 if mood == "sad" else 0
    ball = curve([(-28, 8), (-23, -20 + drop), (-3, -37 + drop), (18, -31 + drop), (30, -7 + drop / 2), (26, 17), (11, 34), (-10, 34), (-24, 22)])
    m = a.mask(ball)
    a.paint(m, white)
    a.paint(shift(m, 0, -13), 0xb9b2dc, 0.75)
    a.pop()
    a.push(x, y, sx=size, sy=size)
    # 살짝 오른쪽 앞을 본다.
    ix = 2 - s * 2
    iris = a.mask(oval(ix, 1, 24.5, 35))
    a.paint(iris, mix(ink(top), top, 0.25), clip=m)
    a.paint(a.mask(oval(ix, 1.5, 21.5, 32)), (mix(ink(top), top, 0.45), low, (ix, -26), (ix, 26)), clip=m)
    a.paint(a.mask(oval(ix, 22, 16, 9.5)), lite(low, 0.45), 0.9, m)
    a.paint(a.mask(oval(ix, 9, 16, 13)), mix(top, low, 0.7), 1.0, m)
    a.paint(a.mask(curve([(ix, -30, 1), (ix + 7, 0), (ix, 28, 1), (ix - 7, 0)]) if slit else oval(ix, 0, 10.5, 16)), mix(ink(top), 0x180a20, 0.5), clip=m)
    # 속눈썹이 눈동자에 드리운 그늘
    a.paint(a.mask(oval(ix, -34 + drop, 30, 15)), mix(ink(top), 0x180a20, 0.4), 0.75, ImageChops.multiply(iris, m))
    a.paint(a.mask(oval(ix - 9, -13 + drop * 0.7, 8.6, 11, 18)), 0xffffff, clip=m)
    a.paint(a.mask(oval(ix + 10.5, 15, 4.6, 5.6)), 0xffffff, clip=m)
    a.paint(a.mask(oval(ix - 10, 18, 2.3, 2.8)), 0xffffff, 0.9, m)
    if star:
        a.paint(a.mask(spark(ix + 9, 13, 11)), 0xffffff, clip=m)
        a.paint(a.mask(spark(ix - 11, 19, 6)), 0xffe9ff, clip=m)
    a.pop()
    a.push(x, y, sx=s * size, sy=size)
    k = 6 * lash
    a.paint(a.mask(curve([(-31, 6, 1), (-25, -22 + drop), (-4, -38 - k + drop), (20, -34 - k + drop), (34, -17 + drop * 0.7), (35 + 8 * lash, -14 - 7 * lash + drop * 0.6, 1), (36, -8 + drop * 0.5), (31, 1, 1),
                          (27, -10 + drop * 0.6), (17, -27 + drop), (-2, -34 + drop), (-19, -21 + drop)])), tone)
    for n in range(lashes):
        a.line([(24 + n * 7, -30 + n * 10), (38 + n * 6, -38 + n * 12), (47 + n * 5, -50 + n * 14)], 6, tone, (0.05, 0.9))
    a.line([(-9, 36), (8, 37), (23, 25)], 3.0, mix(tone, SKIN_INK, 0.4), (0.5, 0.5))
    # 쌍꺼풀. 눈썹이 바로 위에 있는 얼굴에서는 겹쳐 지저분해진다.
    if fold is not None:
        a.line([(-19, -39 + drop), (0, -50 + drop), (21, -45 + drop), (32, -33 + drop)], 2.4, fold, (0.5, 0.5), 0.65)
    a.pop()


def brow(a, x, y, s, color, mood, wide=1.0):
    a.push(x, y, sx=s)
    rise = {"happy": -7, "sad": -4, "wince": 0}.get(mood, 0)
    if mood in ("sad", "wince"):
        pts = [(-22, -14), (-4, -10), (20, 4)]
    else:
        pts = [(-22, 3 + rise), (0, -7 + rise), (24, 1 + rise)]
    a.line(pts, 7.5 * wide, color, (0.25, 0.8), 0.92)
    a.pop()


def mouth(a, x, y, mood, size=1.0, line=SKIN_INK):
    a.push(x, y, sx=size, sy=size)
    if mood == "happy":
        shape = curve([(-27, -8, 1), (0, -3), (27, -8, 1), (20, 14), (0, 24), (-20, 14)])
        m = a.mask(shape)
        a.paint(m, 0x9c2f48)
        a.paint(a.mask(oval(0, 24, 18, 13)), 0xff8f94, clip=m)
        a.paint(a.mask(curve([(-28, -10, 1), (28, -10, 1), (22, 0), (0, 3.5), (-22, 0)])), 0xffffff, clip=m)
        a.edge(shape, 3.6, 0x7a2a3e)
        a.line([(-32, -11), (-27, -8), (-24, -5)], 3.4, line, (0.6, 0.3))
        a.line([(32, -11), (27, -8), (24, -5)], 3.4, line, (0.6, 0.3))
    elif mood == "sad":
        shape = curve([(-17, 9, 1), (-9, -4), (3, -6), (14, -1), (18, 10, 1), (7, 6), (-6, 8)])
        a.paint(a.mask(shape), 0x9c2f48)
        a.edge(shape, 3.6, 0x7a2a3e)
    else:
        a.line([(-17, -4), (-8, 3), (1, 4.5), (11, 2), (19, -6)], 4.4, line, (0.4, 0.35))
        a.line([(-4, 13), (6, 12.5)], 3.0, SKIN_LOW, (0.5, 0.5))
    a.pop()


def blush(a, x, y, clip=None, color=0xff7d86, size=1.0):
    a.glow(x, y, 27 * size, 14 * size, color, 0.5, clip, 0.9)
    for n in range(3):
        a.line([(x - 8 * size + n * 9 * size, y - 5 * size), (x - 13 * size + n * 9 * size, y + 6 * size)], 2.6, 0xe85c70, (0.4, 0.4), 0.75, clip)


def face(a, mood, eyes, brows, shadow, half=None, lashes=0, gap=53, y=304, size=1.08, star=False, lash=0.8):
    """얼굴 바탕과 이목구비. `shadow`는 앞머리가 이마에 드리울 모양들이다."""
    m = a.form(both(half or [(256, 150), (172, 178), (150, 250), (148, 304), (158, 346), (193, 383), (236, 401)]), SKIN, None, width=4.2, line=SKIN_INK)
    a.paint(shift(m, 9, 3), SKIN_LOW, 0.7)
    a.push(4, 12)
    a.paint(a.mask(*shadow), SKIN_LOW, 0.95, m)
    a.pop()
    x = 261
    blush(a, x - gap - 25, y + 44, m)
    blush(a, x + gap + 21, y + 44, m)
    left, right = ("sad", "wince") if mood == "hurt" else (mood, mood)
    eye(a, x - gap, y, -1, eyes, left, lash, lashes, size, star=star)
    eye(a, x + gap - 1, y, 1, eyes, right, lash, lashes, size * 0.97, star=star)
    a.line([(x + 1, y + 39), (x + 5, y + 43), (x, y + 45)], 3.2, 0xc9736f, (0.4, 0.4))
    a.paint(a.mask(oval(x - 3, y + 36, 2.6, 3.4)), 0xffffff, 0.8)
    mouth(a, x, y + 64, "sad" if mood == "hurt" else mood)
    return lambda: (brow(a, x - gap, y - 58, -1, brows, left), brow(a, x + gap, y - 58, 1, brows, right))


def sweat(a, x, y, size=1.0):
    a.push(x, y, sx=size, sy=size)
    p = [(0, -26, 1), (11, -3), (13, 9), (0, 20), (-13, 9), (-11, -3)]
    m = a.form(p, 0xa8e4ff, (5, 4), width=3.4, line=0x2f6f9e)
    a.paint(a.mask(oval(-5, 6, 3.5, 6, 15)), 0xffffff, clip=m)
    a.pop()


# ---- 원소의 옷 ----

ELEMENTS = [None, "earth", "wind", "fire", "water"]
GLOW = {None: 0xfff0c0, "earth": 0xffd27a, "wind": 0xc9fff0, "fire": 0xffc04a, "water": 0x9fe8ff}


def leaf(a, x, y, size, turn, color=0x6fbf4a):
    a.push(x, y, turn, size, size)
    m = a.form([(0, 0, 1), (13, -14), (13, -36), (0, -58, 1), (-14, -36), (-12, -13)], color, (6, 0), width=3.6 / size)
    a.line([(0, 6), (1, -24), (0, -48)], 3 / size, ink(color), (0.1, 0.7), 0.8)
    a.paint(a.mask(curve([(-9, -18), (-10, -33), (-3, -45), (-4, -30)])), lite(color), 0.8, m)
    a.pop()


def stone(a, x, y, size, turn, color=0xb08a62):
    a.push(x, y, turn, size, size)
    m = a.form([(-19, 4, 1), (-13, -26, 1), (3, -40, 1), (18, -20, 1), (20, 6, 1), (0, 14, 1)], color, None, width=4 / size)
    a.paint(a.mask([(3, -40), (18, -20), (20, 6), (0, 14), (4, -14)]), dark(color), clip=m)
    a.paint(a.mask([(-13, -26), (3, -40), (4, -14), (-8, -8)]), lite(color, 0.45), clip=m)
    a.edge(np.array([(-19, 4), (-13, -26), (3, -40), (18, -20), (20, 6), (0, 14)], float), 4 / size, ink(color))
    a.pop()


def feather(a, x, y, size, turn):
    a.push(x, y, turn, size, size)
    # 깃가지가 갈라진 자리가 있어야 잎으로 보이지 않는다.
    p = [(0, 4, 1), (13, -12), (20, -36), (21, -46, 1), (14, -44, 1), (21, -64), (17, -84), (2, -108, 1), (-12, -84), (-15, -66, 1), (-9, -62, 1), (-17, -48), (-17, -30, 1), (-11, -27, 1), (-13, -12)]
    m = a.form(p, (0xffffff, 0x8feccd, (0, -44), (0, -108)), (6, 0), width=3.6 / size, line=0x2d6a68)
    a.line([(0, 14), (3, -34), (3, -86)], 3 / size, 0x2d8a80, (0.1, 0.7), 0.9)
    a.line([(3, -52), (12, -72)], 2.4 / size, 0x2d8a80, (0.2, 0.6), 0.6, m)
    a.pop()


def swirl(a, pts, w, color, line):
    """바람 띠. 가장자리에 선이 있는 납작한 리본이다."""
    p = curve(pts, closed=False)
    a.line(p, w + 6, line, (0.3, 0.3), raw=True)
    a.line(p, w, color, (0.3, 0.3), raw=True)
    a.line(p - (0, w * 0.18), w * 0.35, 0xffffff, (0.3, 0.3), 0.9, raw=True)


def flame(a, x, y, size, turn=0):
    a.push(x, y, turn, size, size)
    p = [(0, 6), (-24, -4), (-24, -32), (-12, -52), (-14, -72, 1), (4, -56), (10, -100, 1), (28, -56), (30, -24), (20, 0)]
    a.form(p, (0xffb52e, 0xf0382a, (0, 0), (0, -80)), None, width=4 / size, line=0x8f1f2a)
    a.paint(a.mask(curve([(0, 0), (-13, -8), (-12, -30), (-2, -40, 1), (4, -34), (11, -56, 1), (18, -24), (12, -4)])), (0xfff6b8, 0xffc53a, (0, 0), (0, -50)))
    a.pop()


def drop(a, x, y, size, turn=0, color=0x4db9ff):
    a.push(x, y, turn, size, size)
    p = [(0, -40, 1), (14, -12), (19, 6), (0, 24), (-19, 6), (-14, -12)]
    m = a.form(p, (lite(color, 0.45), color, (0, -30), (0, 18)), (7, 5), width=4 / size, line=0x1d4f93)
    a.paint(a.mask(oval(-7, 4, 4.5, 8.5, 18)), 0xffffff, clip=m)
    a.paint(a.mask(oval(8, 13, 3, 3)), 0xffffff, 0.8, m)
    a.pop()


def fin(a, x, y, size, turn, s=1, color=(0x3f86e8, 0x9ff4ff)):
    a.push(x, y, turn, size * s, size)
    p = [(0, -26, 1), (34, -50), (76, -58, 1), (60, -34), (80, -16, 1), (56, -4), (66, 24, 1), (34, 20), (0, 22, 1)]
    m = a.form(p, (*color, (6, 0), (74, -14)), (0, 10), width=4 / size)
    for end in ((70, -52), (73, -15), (60, 20)):
        a.line([(4, -4), (end[0] * 0.5, end[1] * 0.42 - 3), end], 3.4 / size, ink(color[0]), (0.1, 0.6), 0.85, m)
    a.pop()


def bubble(a, x, y, r):
    m = a.mask(oval(x, y, r, r))
    a.paint(m, 0xc8f3ff, 0.45)
    a.edge(oval(x, y, r, r), 2.8, 0x2f7fc4)
    a.line(oval(x, y, r * 0.66, r * 0.66, 0, 185, 265, 16), r * 0.26, 0xffffff, raw=True)
    a.paint(a.mask(oval(x + r * 0.42, y + r * 0.42, r * 0.14, r * 0.14)), 0xffffff)


def ember(a, x, y, r):
    a.glow(x, y, r * 2.6, r * 2.6, 0xff8a2a, 0.6, soft=0.9)
    a.paint(a.mask([(x, y - r * 1.5), (x + r * 0.8, y), (x, y + r * 1.2), (x - r * 0.8, y)]), 0xffe27a)


# ---- 1P: 검은 고양이 두건 ----

# (머리 뿌리, 머리 끝, 눈 위, 눈 아래, 두건, 목도리)
ONE = {
    None: (0x1a8e9c, 0x4fd6d0, 0x127f96, 0x7ff5e6, 0x4c4763, 0xb9d6f2),
    "earth": (0x8a4f2c, 0xe9b04c, 0xa84e10, 0xffd84a, 0x5d4a42, 0x9cc56a),
    "wind": (0x4cc9ac, 0xeafff6, 0x1f9c86, 0xb8ffe2, 0x4d6470, 0xf2fffa),
    "fire": (0xc92a30, 0xffb934, 0xc23018, 0xffd84a, 0x4f3444, 0xff8a3c),
    "water": (0x2456c4, 0x72e2ff, 0x1c55d0, 0x86f0ff, 0x37466f, 0x8fdcff),
}


def goggle_cat(a, x, y, el):
    gold = {None: 0xf2b83c, "earth": 0xd99a3a, "wind": 0xe6d27a, "fire": 0xff9a30, "water": 0xe8c860}[el]
    glass = {None: 0xb9d93a, "earth": 0xffc23f, "wind": 0x86efc0, "fire": 0xff7a35, "water": 0x5cc8ff}[el]
    a.form(oval(x, y, 47, 38), gold, (6, 6), raw=True)
    a.line(oval(x, y, 41, 32, 0, 190, 280, 20), 4, lite(gold, 0.7), raw=True)
    m = a.form(oval(x, y, 35, 27), (dark(glass, 0.8), lite(glass, 0.25), (x, y - 24), (x, y + 24)), None, width=3.6, line=ink(gold), raw=True)
    a.paint(a.mask(curve([(x, y - 25, 1), (x + 8, y), (x, y + 25, 1), (x - 8, y)])), 0x241b33, clip=m)
    a.paint(a.mask(oval(x - 16, y - 9, 8, 6.5, -25)), 0xffffff, clip=m)
    a.paint(a.mask(oval(x + 17, y + 11, 4, 3.4)), 0xffffff, 0.9, m)


def zoom(a, mood, size=1.12, down=6):
    """머리를 크게 잡고, 표정에 따라 갸웃한다. 몸은 기울지 않게 `tilt`를 따로 부른다."""
    a.push(0, down, sx=size, sy=size, about=(256, 372))
    return lambda: a.push(turn={"happy": -4, "hurt": 3}.get(mood, -2), about=(256, 440))


def one(a, mood, el):
    root, tip, top, low, hood, scarf = ONE[el]
    rim = GLOW[el]
    hair = (root, tip)
    tilt = zoom(a, mood)
    tilt()
    # 뒷머리
    back = (dark(root), mix(root, tip, 0.45))
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        for p, w in (([(100, 230), (150, 330), (176, 412), (222, 446)], 62), ([(84, 260), (124, 360), (128, 440), (162, 492)], 66), ([(60, 300), (84, 400), (76, 500)], 70)):
            lock(a, p, w, back, shine=False)
        a.pop()
    a.pop()
    # 어깨와 목도리
    a.form([(60, 560, 1), (84, 478), (150, 436), (256, 424), (362, 436), (428, 478), (452, 560, 1)], hood, (14, 0), rim)
    a.form([(222, 380), (290, 380), (296, 450), (216, 450)], SKIN_LOW, None, line=SKIN_INK)
    a.form([(150, 446), (196, 420), (256, 436), (316, 420), (362, 446), (344, 484), (256, 506), (168, 484)], scarf, (0, 12), rim)
    a.line([(176, 452), (226, 474), (292, 470)], 3.4, ink(scarf), opacity=0.7)
    a.line([(330, 446), (310, 466), (270, 484)], 3.4, ink(scarf), opacity=0.7)
    tilt()
    # 두건 안쪽
    a.form([(134, 290), (124, 200), (180, 120), (256, 100), (332, 120), (388, 200), (378, 290), (256, 330)], dark(dark(hood)), None)
    bangs = [([(214, 190), (170, 222), (150, 256), (141, 312)], 48), ([(330, 190), (354, 226), (366, 262), (372, 312)], 44),
             ([(222, 186), (192, 214), (174, 240), (166, 277)], 50), ([(318, 186), (338, 216), (348, 242), (349, 276)], 46),
             ([(296, 184), (310, 212), (314, 240), (303, 272)], 50), ([(238, 184), (216, 212), (207, 242), (217, 275)], 50),
             ([(268, 182), (273, 208), (270, 236), (256, 266)], 48)]
    finish = face(a, mood, (top, low), mix(ink(root), root, 0.3), [np.r_[l, r[::-1]] for l, _, r in (spine(p, w) for p, w in bangs)])
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        lock(a, [(104, 214), (124, 290), (112, 366), (134, 432)], 46, hair, rim if s > 0 else None)
        lock(a, [(116, 220), (146, 290), (146, 352), (190, 398)], 44, hair, rim if s > 0 else None)
        a.pop()
    for p, w in bangs:
        lock(a, p, w, hair)
    finish()
    # 두건과 귀. 얼굴이 크게 보이도록 낮게 눌러 쓴다.
    a.push(sy=0.84, about=(256, 214))
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        a.form([(38, 86), (66, 34), (112, 4, 1), (134, 62), (136, 130)], hood, (10 * s, 4), rim if s > 0 else None)
        a.form([(66, 78), (82, 46), (108, 24, 1), (118, 64), (118, 108)], 0xf08a92, (8 * s, 6), width=3.4)
        a.pop()
    cap = a.form([(114, 262), (104, 196), (130, 116), (186, 68), (256, 54), (326, 68), (382, 116), (408, 196), (398, 262), (378, 276, 1), (364, 232), (322, 204), (256, 194), (190, 204), (148, 232), (134, 276, 1)], hood, (12, 9), rim, deep=1.9)
    a.line([(256, 56), (250, 76), (252, 96)], 3.6, ink(hood), (0.1, 0.8), 0.8)
    a.paint(a.mask(curve([(146, 124), (182, 86), (226, 72), (190, 94), (162, 126)])), lite(hood, 0.35), 0.8, cap)
    a.line([(133, 254), (156, 218), (196, 195), (256, 185), (316, 195), (356, 218), (379, 254)], 3, lite(hood, 0.3), opacity=0.8)
    # 고글
    a.form([(108, 158), (180, 132), (256, 126), (332, 132), (404, 158), (406, 180), (332, 154), (256, 148), (180, 154), (106, 180)], 0x8a5a34, (0, 8), clip=cap)
    a.form([(232, 128), (280, 128), (280, 150), (232, 150)], 0xf2b83c, (4, 5), width=3.6)
    goggle_cat(a, 196, 141, el)
    goggle_cat(a, 316, 141, el)
    crown(a, el)
    a.pop()
    charms(a, el)
    if mood == "hurt":
        sweat(a, 404, 300, 1.15)
    a.pop()
    a.pop()


def crown(a, el):
    """두건 꼭대기의 원소 장식."""
    if el == "earth":
        for x, y, z, t in ((160, 84, 1.0, -34), (198, 62, 1.25, -14), (352, 84, 1.0, 34), (314, 62, 1.25, 14)):
            stone(a, x, y, z, t)
        for t in (-58, 58, 0):
            leaf(a, 256, 68, 0.95, t)
        a.form(oval(256, 70, 13, 13), 0xffb52e, (4, 4), raw=True)
    elif el == "wind":
        for t, z in ((-46, 0.72), (46, 0.72), (-17, 0.85), (17, 0.85)):
            feather(a, 256 + t * 0.5, 84, z, t)
        a.form(oval(256, 80, 15, 15), 0x9ff5da, (4, 4), raw=True)
    elif el == "fire":
        flame(a, 212, 80, 0.66, -14)
        flame(a, 302, 80, 0.66, 16)
        flame(a, 256, 80, 0.82)
    elif el == "water":
        for x, y, z, t in ((170, 82, 0.72, -34), (210, 58, 0.9, -16), (302, 58, 0.9, 16), (342, 82, 0.72, 34), (256, 48, 1.12, 0)):
            drop(a, x, y, z, t)


def charms(a, el):
    """얼굴 양옆과 둘레에 떠도는 원소."""
    if el == "earth":
        leaf(a, 392, 244, 1.05, 128)
        leaf(a, 398, 236, 0.95, 80, 0xa5cf4a)
        leaf(a, 122, 240, 0.9, -112, 0xa5cf4a)
        for x, y, z, t in ((50, 330, 0.5, 20), (468, 330, 0.55, -30), (474, 150, 0.45, 40)):
            stone(a, x, y, z, t)
    elif el == "wind":
        swirl(a, [(398, 206), (446, 216), (468, 256), (446, 290), (420, 272), (436, 252)], 13, 0x9ff5da, 0x2d7a72)
        swirl(a, [(112, 206), (64, 224), (46, 272), (72, 302), (94, 280), (76, 264)], 12, 0x9ff5da, 0x2d7a72)
        for x, t, z in ((388, 28, 0.9), (388, 64, 0.72), (124, -28, 0.9), (124, -64, 0.72)):
            feather(a, x, 210, z, t)
        for x in (388, 124):
            a.form(oval(x, 208, 13, 13), 0xe6fff6, (4, 4), raw=True)
    elif el == "fire":
        for x, y, r in ((52, 250, 6), (464, 210, 8), (446, 110, 6), (64, 130, 7), (478, 330, 5), (34, 372, 5)):
            ember(a, x, y, r)
    elif el == "water":
        fin(a, 394, 226, 0.95, 0)
        fin(a, 118, 226, 0.95, 0, -1)
        for x, y, r in ((52, 336, 13), (464, 336, 11), (462, 118, 15), (52, 120, 11)):
            bubble(a, x, y, r)


# ---- 2P: 가시 돋은 용 투구 ----

# (왼머리 뿌리, 끝, 오른머리 뿌리, 끝, 눈 위, 눈 아래, 투구, 가시, 목도리)
TWO = {
    None: (0x6fb52e, 0xd6f06a, 0x1a8f9a, 0x55dcd0, 0x3a50b8, 0x9cc8ff, 0x6b6590, 0x8a55d8, 0xff8a2e),
    "earth": (0x9a7a22, 0xf4dc6a, 0x7a4526, 0xd98f48, 0x6e7a18, 0xe4f06a, 0x7a6650, 0xa9794a, 0x7db84a),
    "wind": (0x5fd0a4, 0xf4fff0, 0x3fb4c0, 0xd8fff8, 0x2a96a8, 0xb4fff0, 0x6b8794, 0x8fe8d0, 0xe8fff6),
    "fire": (0xe0621c, 0xffe05a, 0xc02638, 0xff8f3a, 0xb82a1c, 0xffc04a, 0x6a4256, 0xff5a2e, 0xffb52e),
    "water": (0x2e8ae0, 0xa4f6ff, 0x3048c0, 0x68c0ff, 0x2440c8, 0x7ee6ff, 0x4d5e96, 0x3f8cf0, 0x66d4f4),
}


def crest(a, el, color, rim):
    """투구 뒤로 뻗은 갈기. 원소마다 가시, 돌, 깃털, 불꽃, 지느러미로 바뀐다."""
    if el is None:
        for s in (-1, 1):
            fin(a, 256 + s * 138, 224, 1.0, 0, s, (0x7a48cc, 0xc9a4ff))
    for turn, tall in ((-80, 0.95), (80, 0.95), (-58, 1.1), (58, 1.1), (-30, 1.15), (30, 1.15), (0, 1.15)):
        x, y = 256 + sin(radians(turn)) * 128, 196 - cos(radians(turn)) * 126
        if el == "earth":
            stone(a, x, y, tall * 1.7, turn, 0xb98d5e)
        elif el == "wind":
            feather(a, x, y + 6, tall * 0.92, turn)
        elif el == "fire":
            flame(a, x, y + 8, tall * 0.92, turn)
        else:
            a.push(x, y, turn, tall, tall)
            m = a.form([(-30, 16, 1), (-15, -22), (4, -76, 1), (20, -24), (30, 16, 1)], (color, lite(color, 0.45), (0, -10), (0, -74)), (9, 0), rim)
            if el == "water":
                for k in (-0.5, 0, 0.5):
                    a.line([(k * 34, 10), (k * 20, -26), (4 + k * 4, -60)], 3, ink(color), (0.1, 0.7), 0.7, m)
            a.pop()


def goggle_red(a, x, y, el):
    red = {None: 0xee4a4a, "earth": 0xc9782e, "wind": 0x3fc0a4, "fire": 0xffa02e, "water": 0x3a78e8}[el]
    lens = {None: 0x3d3560, "earth": 0x5a4326, "wind": 0x2f6a78, "fire": 0x6a1c2e, "water": 0x23347c}[el]
    box = lambda w, h, c: curve([(x - w, y - h + c), (x - w + c, y - h), (x + w - c, y - h), (x + w, y - h + c), (x + w, y + h - c), (x + w - c, y + h), (x - w + c, y + h), (x - w, y + h - c)])
    a.form(box(52, 38, 17), red, (6, 7), raw=True)
    a.line([(x - 45, y - 12), (x - 40, y - 28), (x - 20, y - 32), (x + 6, y - 32)], 4, lite(red, 0.65))
    m = a.form(box(37, 24, 12), (lens, lite(lens, 0.32), (x, y - 20), (x, y + 24)), None, width=3.6, raw=True)
    a.paint(a.mask([(x - 26, y + 26), (x - 6, y - 26), (x + 8, y - 26), (x - 12, y + 26)]), 0xffffff, 0.75, m)
    a.paint(a.mask([(x - 2, y + 26), (x + 18, y - 26), (x + 23, y - 26), (x + 3, y + 26)]), 0xffffff, 0.5, m)


def two(a, mood, el):
    l0, l1, r0, r1, top, low, helm, spike, scarf = TWO[el]
    rim = GLOW[el]
    left, right = (l0, l1), (r0, r1)
    tilt = zoom(a, mood)
    tilt()
    for s, (root, tip) in ((-1, left), (1, right)):
        a.push(256, 0, sx=s)
        for p, w in (([(70, 280), (110, 360), (112, 420), (140, 456)], 62), ([(96, 250), (140, 320), (158, 372), (204, 396)], 62), ([(100, 230), (150, 280), (178, 318), (222, 322)], 52)):
            lock(a, p, w, (dark(root), mix(root, tip, 0.5)), shine=False)
        a.pop()
    a.pop()
    a.form([(52, 560, 1), (80, 484), (146, 446), (256, 430), (366, 446), (432, 484), (460, 560, 1)], 0x3f78c8 if el != "fire" else 0x8a3040, (14, 0), rim)
    a.form([(222, 380), (290, 380), (296, 450), (216, 450)], SKIN_LOW, None, line=SKIN_INK)
    # 앞에서 여민 세모 목도리
    a.form([(136, 446), (184, 418), (256, 436), (328, 418), (376, 446), (352, 486), (300, 512), (262, 556, 1), (214, 512), (160, 486)], scarf, (4, 12), rim)
    a.line([(150, 456), (204, 484), (262, 490)], 3.6, ink(scarf), opacity=0.7)
    a.line([(362, 456), (318, 482), (252, 492)], 3.6, ink(scarf), opacity=0.7)
    a.line([(256, 492), (250, 512), (258, 536)], 3.2, ink(scarf), opacity=0.7)
    tilt()
    a.push(sy=0.86, about=(256, 214))
    crest(a, el, spike, rim)
    a.pop()
    a.form([(134, 290), (124, 200), (180, 120), (256, 100), (332, 120), (388, 200), (378, 290), (256, 330)], dark(dark(helm)), None)
    bangs = [([(350, 200), (366, 232), (374, 268), (384, 316)], 44, right), ([(196, 196), (166, 226), (148, 262), (134, 326)], 50, left),
             ([(318, 186), (346, 216), (356, 244), (352, 282)], 48, right), ([(226, 186), (190, 214), (170, 246), (164, 290)], 54, left),
             ([(296, 184), (318, 212), (322, 240), (310, 274)], 48, right), ([(258, 182), (222, 210), (202, 238), (202, 276)], 54, left),
             ([(286, 180), (262, 212), (246, 236), (246, 272)], 52, left)]
    finish = face(a, mood, (top, low), mix(ink(l0), l0, 0.35), [np.r_[l, r[::-1]] for l, _, r in (spine(p, w) for p, w, _ in bangs)])
    for s, hair in ((-1, left), (1, right)):
        a.push(256, 0, sx=s)
        lock(a, [(108, 214), (128, 284), (112, 344), (150, 412)], 48, hair, rim if s > 0 else None)
        lock(a, [(118, 214), (152, 272), (160, 326), (208, 352)], 44, hair, rim if s > 0 else None)
        a.pop()
    for p, w, hair in bangs:
        lock(a, p, w, hair)
    finish()
    a.push(sy=0.86, about=(256, 214))
    # 뿔과 투구
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        m = a.form([(70, 72, 1), (98, 58), (116, 30), (116, -6, 1), (142, 34), (138, 78), (104, 106, 1)], 0xfff0cf, (7 * s, 8), rim if s > 0 else None)
        for x, y in ((106, 62), (122, 34)):
            a.line([(x - 10, y - 10), (x + 6, y + 2), (x + 24, y + 6)], 3, 0x9a7650, (0.3, 0.3), 0.7, m)
        a.pop()
    cap = a.form([(116, 262), (104, 196), (130, 116), (186, 68), (256, 54), (326, 68), (382, 116), (408, 196), (396, 262), (384, 296, 1), (360, 240), (322, 206), (284, 200), (256, 216, 1), (228, 200), (190, 206), (152, 240), (128, 296, 1)], helm, (12, 9), rim, deep=1.9)
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        a.line([(0, 56), (22, 78), (30, 104)], 3.6, ink(helm), (0.1, 0.6), 0.85)
        a.line([(142, 150), (118, 176), (112, 214)], 3.6, ink(helm), (0.2, 0.6), 0.85)
        # 용의 윗니
        a.form([(52, 200, 1), (76, 208, 1), (68, 236, 1)], 0xfff6e0, (4 * s, 0), width=3.2)
        a.form([(84, 212, 1), (102, 224, 1), (100, 246, 1)], 0xfff6e0, (4 * s, 0), width=3.2)
        a.pop()
    a.paint(a.mask(curve([(146, 124), (182, 86), (226, 72), (190, 94), (162, 126)])), lite(helm, 0.35), 0.8, cap)
    a.form([(108, 158), (180, 132), (256, 126), (332, 132), (404, 158), (406, 184), (332, 158), (256, 152), (180, 158), (106, 184)], 0x4a3a5c, (0, 8), clip=cap)
    a.form([(236, 130), (276, 130), (276, 152), (236, 152)], 0x4a3a5c, (4, 5), width=3.6)
    goggle_red(a, 194, 146, el)
    goggle_red(a, 318, 146, el)
    a.pop()
    charms(a, el)
    if mood == "hurt":
        sweat(a, 408, 306, 1.15)
    a.pop()
    a.pop()


# ---- 아리 공주 ----

def princess(a, mood):
    hair = (0xffb3d6, 0xcdb4ff)
    rim = 0xfff2d8
    line = 0x7a3f86
    gold = 0xffcf5a
    tilt = zoom(a, mood, 1.03, 8)
    tilt()
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        for p, w in (([(70, 130), (142, 230), (138, 340), (176, 430), (160, 520), (196, 590)], 104), ([(80, 150), (124, 290), (108, 400), (136, 480), (120, 590)], 104), ([(110, 170), (176, 280), (186, 350), (236, 402)], 62)):
            lock(a, p, w, (dark(hair[0], 0.55), dark(hair[1], 0.35)), shine=False, strands=2)
        a.pop()
    a.pop()
    # 드레스와 목
    a.form([(66, 560, 1), (112, 484), (182, 456), (256, 470), (330, 456), (400, 484), (446, 560, 1)], 0xfdf3ff, (12, 4), rim, line=line)
    a.form([(222, 380), (290, 380), (298, 460), (256, 494), (214, 460)], SKIN, (4, 0), line=SKIN_INK)
    a.paint(a.mask(curve([(222, 384), (290, 384), (290, 424), (256, 436), (222, 418)])), SKIN_LOW)
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        a.form([(0, 494, 1), (40, 452), (98, 440), (128, 470, 1), (104, 478), (92, 502, 1), (64, 496), (48, 520, 1), (24, 508)], 0xcfb2ff, (6 * s, 7), line=line)
        a.pop()
    a.form(spark(256, 496, 24), gold, (4, 4), raw=True)
    a.form(oval(256, 496, 8, 8), 0xff8fc4, None, width=2.6, raw=True)
    tilt()
    a.form([(256, 82), (176, 96), (124, 160), (116, 250), (150, 330), (362, 330), (396, 250), (388, 160), (336, 96)], hair[0], (12, 6), rim)
    bangs = [([(236, 104), (166, 140), (136, 210), (142, 318)], 66), ([(262, 104), (346, 136), (378, 210), (370, 318)], 62),
             ([(240, 100), (190, 146), (166, 206), (168, 276)], 66), ([(256, 100), (322, 140), (350, 204), (346, 274)], 64),
             ([(244, 98), (214, 150), (200, 206), (212, 268)], 60), ([(252, 98), (290, 148), (306, 200), (300, 262)], 56)]
    eyes = (0x6a3fc4, 0xf0a8ff)
    finish = face(a, mood, eyes, 0xb0609c, [np.r_[l, r[::-1]] for l, _, r in (spine(p, w) for p, w in bangs)], lashes=2, star=True, lash=1.0)
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        lock(a, [(104, 160), (134, 260), (114, 350), (150, 430), (136, 510)], 58, hair, rim if s > 0 else None, strands=2)
        lock(a, [(112, 210), (126, 290), (104, 350), (118, 428)], 34, hair, None)
        a.pop()
    dome = a.mask(curve([(256, 82), (176, 96), (124, 160), (120, 230), (392, 230), (388, 160), (336, 96)]))
    for p, w in bangs:
        lock(a, p, w, hair, shine=False)
    # 정수리를 두르는 광택
    a.paint(a.mask(curve([(142, 196, 1), (160, 170), (178, 172, 1), (196, 154), (212, 160, 1), (232, 146), (250, 154, 1), (272, 146), (292, 158, 1), (312, 154), (328, 170, 1), (348, 170), (368, 196, 1),
                          (350, 186), (334, 192, 1), (314, 172), (296, 180, 1), (274, 164), (250, 174, 1), (230, 164), (210, 182, 1), (194, 172), (174, 196, 1), (160, 188)])), 0xfff0fa, 0.7, dome)
    finish()
    # 작은 왕관. 보석 넷은 흙, 바람, 불, 물이다.
    band = [(176, 104), (256, 84), (336, 104), (330, 126, 1), (256, 106), (182, 126, 1)]
    a.form([(180, 112, 1), (166, 62, 1), (204, 84), (222, 40, 1), (256, 70), (290, 40, 1), (308, 84), (346, 62, 1), (332, 112, 1), (256, 92)], gold, (6, 6), rim)
    a.form(band, gold, (3, 6), rim)
    for x, y, c in ((166, 58, 0xc98a3c), (222, 36, 0x6fe8c0), (290, 36, 0xff6a2a), (346, 58, 0x3fa9ff)):
        m = a.form(oval(x, y, 12, 13), c, (4, 4), width=3.6, raw=True)
        a.paint(a.mask(oval(x - 4, y - 4, 3.4, 4)), 0xffffff, clip=m)
    a.form([(256, 66, 1), (268, 86), (256, 106, 1), (244, 86)], 0xffd9f2, (4, 4), width=3.4, line=line)
    a.pop()
    a.pop()


# ---- 사람이 아닌 이들 ----

def keeper(a, mood):
    """두더지 모리. 밀짚모자와 동그란 안경."""
    fur, cream, line = 0x9a6a48, 0xffe6c4, 0x4f2c2c
    rim = 0xffedc0
    a.form([(58, 560, 1), (76, 450), (150, 398), (256, 388), (362, 398), (436, 450), (454, 560, 1)], fur, (14, 0), rim, line=line)
    a.form([(150, 560, 1), (172, 470), (256, 440), (340, 470), (362, 560, 1)], cream, (8, 0), line=line)
    a.push(turn=-5 if mood else -2, about=(256, 430))
    m = a.form([(256, 118), (160, 136), (100, 206), (84, 300), (124, 384), (200, 424), (256, 430), (312, 424), (388, 384), (428, 300), (412, 206), (352, 136)], fur, (15, 12), rim, line=line, deep=1.8)
    a.paint(a.mask(curve([(110, 220), (140, 190), (256, 206), (372, 190), (402, 220), (398, 250), (256, 238), (114, 250)])), dark(fur), clip=m)
    muzzle = a.form([(256, 292), (206, 300), (160, 340), (172, 394), (256, 420), (340, 394), (352, 340), (306, 300)], cream, (8, 8), width=0, clip=m)
    for x, s in ((186, -1), (326, 1)):
        eye(a, x, 276, s, (0x5a3420, 0xe8a860), mood, size=0.98, white=0xfffaf0, fold=line)
        a.form(oval(x, 276, 55, 53), 0xffffff, None, width=0, clip=a.mask(), raw=True)
        ring = oval(x, 276, 56, 54)
        a.edge(ring, 15, line)
        a.edge(ring, 8.5, 0xffcc4a)
        a.paint(a.mask([(x - 40, 262), (x - 18, 236), (x - 8, 233), (x - 44, 276)]), 0xffffff, 0.55)
        blush(a, x + s * 34, 346, m, size=1.05)
    a.line([(238, 264), (256, 256), (274, 264)], 15, line, (0, 0))
    a.line([(238, 264), (256, 256), (274, 264)], 8, 0xffcc4a, (0, 0))
    n = a.form(oval(257, 326, 31, 22), 0xff8d9c, (5, 6), line=0x8a3048, raw=True)
    a.paint(a.mask(oval(247, 317, 9, 5.5, -15)), 0xffffff, 0.95, n)
    a.line([(257, 348), (257, 362)], 4, line, (0, 0))
    mouth(a, 257, 374, mood, 1.1, line)
    if not mood:
        a.line([(257, 361), (246, 374), (232, 372)], 4.4, line, (0.1, 0.4))
    # 밀짚모자
    straw = 0xf0bd5e
    a.form([(142, 160), (152, 70), (200, 26), (256, 18), (316, 28), (362, 74), (372, 160)], straw, (14, 6), rim, line=0x7a4a24)
    for y, w in ((58, 74), (92, 92)):
        a.line([(256 - w, y + 14), (256, y), (256 + w, y + 14)], 3, 0xb87d34, opacity=0.8)
    a.form([(140, 124), (256, 106), (374, 124), (378, 160), (256, 142), (136, 160)], 0x4f9a4a, (0, 8), line=0x24482c)
    hat = a.form([(22, 196), (70, 150), (150, 142), (256, 134), (362, 142), (442, 150), (492, 196), (432, 214), (340, 196), (256, 190), (172, 196), (82, 214)], straw, (0, 14), rim, line=0x7a4a24)
    for x in range(60, 470, 32):
        a.line([(256 + (x - 256) * 0.72, 142), (x, 212)], 2.8, 0xb87d34, (0.4, 0.4), 0.75, hat)
    leaf(a, 356, 134, 1.05, 34)
    leaf(a, 350, 138, 0.9, 82, 0x9ccb4a)
    a.pop()
    scarf = 0x55b05a
    a.form([(126, 410), (180, 424), (256, 440), (332, 424), (386, 410), (400, 446), (330, 482), (256, 490), (182, 482), (112, 446)], scarf, (3, 12), rim)
    a.form([(300, 466, 1), (346, 458, 1), (372, 560, 1), (304, 560, 1)], scarf, (9, 0), rim)
    a.line([(150, 436), (220, 460), (300, 458)], 3.6, ink(scarf), opacity=0.7)
    if mood:
        a.form([(396, 560, 1), (400, 452), (388, 400), (424, 372), (474, 380), (490, 420), (478, 560, 1)], fur, (9, 6), rim, line=line)
        for x, y, t in ((400, 384, -24), (428, 368, -5), (458, 370, 12), (482, 390, 32)):
            a.push(x, y, t)
            a.form([(-11, 8), (-9, -14), (1, -36, 1), (10, -14), (11, 8)], 0xfff1d6, (4, 0), width=3.6, line=line)
            a.pop()
        a.form(oval(438, 420, 22, 18), 0xffb0a8, None, width=0, raw=True)


def shadow(a, _):
    """원소 도둑. 두건 속은 눈빛만 보인다."""
    robe, rim = 0x6a48b8, 0xb9f6ff
    a.form([(40, 560, 1), (66, 440), (136, 370), (256, 350), (376, 370), (446, 440), (472, 560, 1)], robe, (14, 0), rim, deep=1.8)
    for x, y in ((120, 430), (392, 430), (90, 500), (424, 500)):
        a.line([(x, y - 30), (x + (256 - x) * 0.12, y + 20), (x - 4, y + 90)], 4, ink(robe), (0.4, 0.5), 0.75)
    a.push(turn=-4, about=(256, 420))
    hood = a.form([(256, 430), (150, 412), (92, 330), (84, 220), (126, 120), (196, 58), (250, 34), (330, 30), (402, 74), (420, 116, 1), (372, 94), (352, 98), (404, 160), (430, 250), (414, 340), (358, 412)], robe, (17, 10), rim, deep=1.9)
    a.paint(a.mask(curve([(112, 210), (150, 126), (214, 74), (186, 130), (150, 190), (134, 250)])), lite(robe, 0.3), 0.8, hood)
    a.line([(330, 60), (300, 74), (290, 104)], 4, ink(robe), (0.1, 0.7), 0.8)
    a.form([(256, 412), (174, 392), (130, 322), (128, 244), (168, 168), (256, 138), (344, 168), (384, 244), (382, 322), (338, 392)], dark(robe, 0.9), None)
    void = a.form([(256, 396), (188, 378), (148, 316), (146, 250), (182, 184), (256, 158), (330, 184), (366, 250), (364, 316), (324, 378)], (0x170c2c, 0x3d2470, (256, 190), (256, 396)), None)
    for x, s in ((203, -1), (313, 1)):
        a.glow(x, 286, 62, 52, 0x52e8ff, 0.55, void, 0.9)
        p = curve([(x - s * 34, 292, 1), (x - s * 16, 270), (x + s * 14, 262), (x + s * 40, 258, 1), (x + s * 32, 288), (x + s * 8, 308), (x - s * 18, 304)])
        m = a.mask(p)
        a.paint(m, (0x3fd8f4, 0xd8ffff, (x, 260), (x, 308)))
        a.edge(p, 4, 0x0e5f8a)
        a.paint(a.mask(oval(x + 2, 284, 9, 15)), 0x0c4a78, clip=m)
        a.paint(a.mask(oval(x - 6, 276, 7, 7)), 0xffffff, clip=m)
        a.paint(a.mask(oval(x + 9, 296, 3.5, 3.5)), 0xffffff, clip=m)
        blush(a, x + s * 14, 330, void, 0x8a5cff, 0.9)
    a.pop()
    # 훔친 원소의 기운이 두건을 감돈다.
    swirl(a, [(506, 420), (420, 466), (310, 476), (200, 494), (112, 484), (100, 428), (146, 402), (184, 430), (166, 466), (138, 456)], 15, 0x9ff5ea, 0x2d6a86)
    a.form([(206, 420), (256, 408), (306, 420), (300, 452), (256, 462), (212, 452)], 0xffcf5a, (6, 6), rim)
    m = a.form(oval(256, 435, 15, 15), 0x52e8ff, (4, 4), width=3.6, raw=True)
    a.paint(a.mask(oval(251, 430, 4.5, 4.5)), 0xffffff, clip=m)


def palang(a, mood):
    """허수아비 팔랑."""
    sack, straw, line, rim = 0xf0cf98, (0xe09a2c, 0xffdf78), 0x6a3f2c, 0xf2ffd8
    red = 0xe8503f
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        for p, w in (([(150, 420), (190, 440), (240, 420)], 34), ([(150, 440), (200, 474), (250, 476)], 36), ([(140, 456), (180, 500), (214, 530)], 36)):
            lock(a, p, w, straw, shine=False)
        a.pop()
    a.form([(110, 560, 1), (126, 470), (180, 440), (332, 440), (386, 470), (402, 560, 1)], 0x4a78d0, (12, 0), rim)
    a.push(turn=-5 if mood else 2, about=(256, 430))
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        for p, w in (([(110, 180), (166, 270), (150, 372), (186, 420)], 50), ([(120, 190), (182, 250), (188, 330), (224, 372)], 44)):
            lock(a, p, w, straw, rim if s > 0 else None)
        a.pop()
    m = a.form([(256, 140), (160, 160), (118, 240), (122, 330), (170, 400), (256, 424), (342, 400), (390, 330), (394, 240), (352, 160)], sack, (12, 10), rim, line=line, deep=1.8)
    for x0, y0, x1, y1 in ((130, 280, 158, 300), (356, 370, 380, 340), (180, 396, 206, 404)):
        a.line([(x0, y0), (x1, y1)], 2.6, 0xb98a58, opacity=0.8, clip=m)
    for s in (-1, 1):
        lock_x = 256 + s * 58
        blush(a, 256 + s * 98, 346, m, size=1.1)
        eye(a, lock_x + 3, 296, s, (0x4a7a2a, 0xe2f06a), mood, size=1.08, white=0xfffaf0, fold=None)
        brow(a, lock_x, 238, s, 0xb8742a, mood, 1.4)
    n = a.form([(236, 330), (258, 318), (284, 326), (318, 350, 1), (276, 354), (242, 350)], 0xff8c32, (0, 8), line=0x8a3c1c)
    a.line([(262, 324), (264, 334)], 3, 0x8a3c1c, clip=n)
    a.line([(280, 330), (281, 340)], 3, 0x8a3c1c, clip=n)
    if mood:
        mouth(a, 257, 374, "happy", 1.15, line)
    else:
        a.line([(196, 368), (226, 384), (262, 388), (300, 382), (326, 364)], 4.6, line, (0.2, 0.2))
    for x, y in (((196, 366), (318, 366)) if mood else ((206, 373), (232, 385), (262, 388), (292, 383), (316, 371))):
        a.line([(x - 3, y - 10), (x + 3, y + 10)], 4, line, (0.3, 0.3))
    # 앞머리 지푸라기와 모자
    for x, t, h in ((150, -22, 100), (186, -8, 70), (226, 6, 56), (292, -4, 58), (332, 10, 72), (366, 22, 98)):
        lock(a, [(256 + (x - 256) * 0.9, 176), (x, 176 + h * 0.6), (x + t, 180 + h)], 42, straw)
    felt = 0xdca043
    a.form([(150, 160), (166, 86), (214, 48), (262, 44), (312, 26), (362, 30, 1), (342, 62), (352, 100), (366, 160)], felt, (14, 6), rim)
    a.form([(258, 66, 1), (292, 62, 1), (296, 92, 1), (264, 96, 1)], 0x7fae4a, None, width=3.4)
    for x, y in ((258, 70), (292, 66), (294, 90), (264, 94)):
        a.line([(x - 6, y - 4), (x + 6, y + 4)], 3, 0xfff0c8, (0.2, 0.2))
    a.form([(148, 126), (256, 110), (364, 126), (370, 164), (256, 150), (142, 164)], red, (0, 9), rim)
    brim = a.form([(30, 214), (84, 164), (170, 150), (256, 144), (342, 150), (428, 164), (482, 214), (420, 214), (340, 200), (256, 196), (172, 200), (92, 214)], felt, (0, 12), rim)
    for x in range(66, 470, 32):
        a.line([(256 + (x - 256) * 0.72, 152), (x, 220)], 2.8, 0xa86a28, (0.4, 0.4), 0.75, brim)
    leaf(a, 160, 138, 1.15, -40)
    leaf(a, 166, 144, 0.95, -84, 0xa5cf4a)
    a.pop()
    a.form([(126, 420), (180, 412), (256, 426), (332, 412), (386, 420), (394, 460), (330, 488), (256, 496), (182, 488), (118, 460)], red, (3, 12), rim)
    for x in range(144, 384, 26):
        y = 452 + 12 * (1 - ((x - 256) / 130) ** 2)
        a.line([(x, y - 20), (x + 9, y), (x + 2, y + 24)], 3.2, dark(dark(red)), opacity=0.7)


def cog(a, x, y, r, color, teeth=8, turn=0):
    p = [(x + cos(t) * k, y + sin(t) * k, 1) for n in range(teeth) for d, k in ((-0.30, r * 0.8), (-0.19, r), (0.19, r), (0.30, r * 0.8)) for t in [(n + d) * 2 * pi / teeth + radians(turn)]]
    a.form([q[:2] + (1,) for q in p], color, (r * 0.12, r * 0.12))
    a.edge(oval(x, y, r * 0.56, r * 0.56), 3.6, ink(color))


def toad(a, mood):
    """태엽 두꺼비 째깍."""
    green, brass, line, rim = 0x6cbc4c, 0xeeb240, 0x23482c, 0xffe9b0
    for s in (-1, 1):
        cog(a, 256 + s * 190, 446, 68, 0xc98a3a, 9, 10)
    a.form([(74, 560, 1), (96, 450), (170, 400), (342, 400), (416, 450), (438, 560, 1)], green, (14, 0), rim, line=line)
    belly = a.form([(126, 560, 1), (142, 460), (200, 410), (312, 410), (370, 460), (386, 560, 1)], 0xffefc6, (10, 0), line=line)
    for y in (446, 474, 502):
        a.line([(130, y + 2), (256, y + 12), (382, y + 2)], 3.6, 0xc9a070, clip=belly)
    a.push(turn=-3 if mood else 2, about=(256, 420))
    m = a.form([(256, 156), (196, 160), (160, 118), (100, 122), (70, 176), (72, 236), (46, 300), (62, 370), (130, 420), (256, 436), (382, 420), (450, 370), (466, 300), (440, 236), (442, 176), (412, 122), (352, 118), (316, 160)], green, (15, 13), rim, line=line, deep=1.8)
    a.paint(a.mask(curve([(84, 196), (96, 146), (136, 130), (118, 160), (104, 204)])), lite(green, 0.45), 0.85, m)
    a.paint(a.mask(curve([(70, 330), (160, 352), (256, 358), (352, 352), (444, 330), (440, 380), (370, 424), (256, 440), (140, 424), (72, 380)])), 0xc6e88a, clip=m)
    a.paint(a.mask(curve([(200, 442), (256, 424), (330, 416), (400, 390), (452, 336), (470, 380), (400, 440)])), dark(0xc6e88a), 0.9, m)
    for x, y, r in ((224, 206, 9), (262, 194, 7), (292, 210, 8), (76, 292, 7), (438, 286, 8), (424, 306, 5)):
        a.paint(a.mask(oval(x, y, r, r * 0.8)), dark(green), clip=m)
    for s in (-1, 1):
        x = 256 + s * 98
        a.push(x, 238, sx=1.42, sy=1.42)
        a.form(oval(0, 0, 41, 42), lite(green, 0.18), None, width=3, line=line, raw=True)
        eye(a, -s * 2, 2, s, (0x8a4a12, 0xffc83f), mood, size=0.98, white=0xfffdf2, fold=None)
        a.pop()
        a.line([(x - 7 * s, 178), (x + 20 * s, 172), (x + 46 * s, 190)] if not mood else [(x - 22 * s, 170), (x + 10 * s, 160), (x + 40 * s, 172)], 11, 0x3f7a34, (0.3, 0.8))
        blush(a, 256 + s * 164, 334, m, size=1.25)
        a.paint(a.mask(oval(256 + s * 14, 292, 5, 7, s * 20)), line, 0.85)
    if mood:
        shape = curve([(128, 332, 1), (200, 350), (256, 352), (312, 350), (384, 332, 1), (358, 386), (300, 414), (256, 418), (212, 414), (154, 386)])
        g = a.mask(shape)
        a.paint(g, 0x9c2f48)
        a.paint(a.mask(oval(256, 420, 70, 36)), 0xff8f94, clip=g)
        a.line([(256, 392), (257, 416)], 3.4, 0xd85f74, clip=g)
        a.edge(shape, 4.6, 0x5a2030)
    else:
        a.line([(92, 322), (150, 350), (214, 352), (256, 344), (298, 352), (362, 350), (420, 322)], 5.2, line, (0.2, 0.2))
        a.line([(84, 316), (92, 324), (92, 334)], 4, line, (0.4, 0.4))
        a.line([(428, 316), (420, 324), (420, 334)], 4, line, (0.4, 0.4))
    # 이마 위로 올린 톱니 안경과 태엽
    a.form([(238, 70), (274, 70), (282, 150), (230, 150)], 0x9aa2ba, (6, 0), rim)
    a.form([(256, 66), (228, 82), (196, 60), (196, 28), (226, 14), (256, 40), (286, 14), (316, 28), (316, 60), (284, 82)], brass, (7, 7), rim)
    for s in (-1, 1):
        a.form(oval(256 + s * 33, 46, 13, 12), 0x8a5a34, None, width=3.4, raw=True)
    cog(a, 256, 136, 40, brass, 8, 22)
    g = a.form(oval(256, 136, 19, 19), 0xff5a4a, (5, 5), width=3.6, raw=True)
    a.paint(a.mask(oval(249, 129, 5.5, 5.5)), 0xffffff, clip=g)
    a.pop()


def queen(a, mood):
    """수정 꽃의 여왕 반짝."""
    hair, line, rim = (0xd63a92, 0xff9ad0), 0x6a1f5c, 0xd8fff8
    aqua = 0x74e4dc
    tilt = zoom(a, mood, 1.04, 10)
    tilt()
    # 머리 뒤로 핀 꽃잎
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        for x, y, t, z, c in ((112, 210, 48, 1.9, aqua), (128, 290, 88, 2.0, 0xff9fb8), (116, 366, 122, 1.8, aqua)):
            a.push(x, y, t, z, z)
            m = a.form([(-16, 10, 1), (-27, -26), (-16, -54), (0, -66, 1), (16, -54), (27, -26), (16, 10, 1)], (c, lite(c, 0.6), (0, 0), (0, -62)), (6, 2), rim if s > 0 else None, width=2.4)
            a.line([(0, 0), (1, -28), (0, -48)], 2, ink(c), (0.1, 0.8), 0.6, m)
            a.pop()
        for p, w in (([(90, 200), (142, 300), (120, 400), (160, 500)], 76), ([(100, 220), (110, 330), (90, 420), (110, 540)], 70)):
            lock(a, p, w, (dark(hair[0]), mix(*hair, 0.4)), shine=False)
        a.pop()
    a.pop()
    a.form([(222, 380), (290, 380), (298, 460), (214, 460)], SKIN_LOW, None, line=SKIN_INK)
    a.form([(90, 560, 1), (130, 480), (256, 440), (382, 480), (422, 560, 1)], 0x8a4ac8, (12, 0), rim)
    for x, t in ((130, -58), (170, -34), (212, -16), (300, 16), (342, 34), (382, 58), (256, 0)):
        leaf(a, x + (256 - x) * 0.2, 436, 1.35, 180 - t, 0x5cc06a)
    tilt()
    a.form([(256, 92), (176, 104), (126, 166), (120, 250), (150, 320), (362, 320), (392, 250), (386, 166), (336, 104)], hair[0], (12, 6), rim)
    bangs = [([(246, 110), (166, 146), (138, 210), (140, 306)], 62), ([(262, 110), (346, 142), (376, 210), (372, 306)], 60),
             ([(300, 108), (330, 150), (344, 204), (326, 268)], 62), ([(226, 106), (180, 150), (166, 206), (180, 270)], 62),
             ([(276, 104), (296, 152), (296, 206), (274, 260)], 60), ([(244, 104), (222, 152), (216, 206), (232, 264)], 60)]
    finish = face(a, mood, (0xb0207a, 0x8ff6ea), 0xa03080, [np.r_[l, r[::-1]] for l, _, r in (spine(p, w) for p, w in bangs)], lashes=2, star=True, lash=1.0)
    for s in (-1, 1):
        a.push(256, 0, sx=s)
        lock(a, [(110, 190), (136, 280), (112, 360), (134, 446)], 54, hair, rim if s > 0 else None)
        a.pop()
    for p, w in bangs:
        lock(a, p, w, hair)
    finish()
    # 수정 왕관
    ice = 0x9fd4ff
    for x, y, t, z in ((160, 124, -36, 1.0), (352, 124, 36, 1.0), (204, 104, -17, 1.3), (308, 104, 17, 1.3), (256, 98, 0, 1.6)):
        a.push(x, y, t, z, z)
        c = 0xff8fd0 if t == 0 else ice
        a.form([(-14, 8, 1), (-16, -30, 1), (0, -54, 1), (16, -30, 1), (14, 8, 1)], c, None, rim, width=4 / z, line=line)
        a.paint(a.mask([(0, -52), (15, -30), (13, 7), (2, 7), (4, -24)]), dark(c, 0.8))
        a.paint(a.mask([(-14, -29), (0, -52), (4, -24), (-6, -18)]), lite(c, 0.75))
        a.pop()
    a.form([(144, 146), (196, 116), (256, 106), (316, 116), (368, 146), (362, 168), (312, 138), (256, 128), (200, 138), (150, 168)], 0xffcf5a, (0, 8), rim, line=0x7a4030)
    for s in (-1, 1):
        x = 256 + s * 124
        for n in range(5):
            t = radians(n * 72 - 90 + s * 12)
            a.form(oval(x + cos(t) * 19, 214 + sin(t) * 19, 17, 13, n * 72 - 90 + s * 12), 0xfff2a8, (4, 4), width=3.4, line=0x9a5a28, raw=True)
        a.form(oval(x, 214, 11, 11), 0xff9a3c, (3, 3), width=3.2, raw=True)
    a.pop()
    a.pop()


def cloud(a, mood):
    """꼬마 구름."""
    white, line, rim = 0xffffff, 0x6a5a9c, 0xfff0c8
    a.push(turn=-4 if mood else 2, about=(256, 420))
    a.push(sx=1.02, sy=1.02, about=(256, 300))
    leaf(a, 262, 84, 1.3, 44, 0x7ed06a)
    leaf(a, 254, 84, 1.15, -46, 0x9fdc6a)
    # 몽실몽실한 몸은 둥근 덩이를 합친 것이다.
    puffs = [(256, 150, 84), (166, 178, 74), (346, 178, 74), (104, 262, 70), (408, 262, 70), (120, 352, 72), (392, 352, 72), (196, 392, 74), (316, 392, 74), (256, 408, 66), (256, 280, 160)]
    fat = a.mask(*[oval(x, y, r + 2.6, r + 2.6) for x, y, r in puffs])
    body = a.mask(*[oval(x, y, r - 2.2, r - 2.2) for x, y, r in puffs])
    a.paint(fat, line)
    a.paint(body, white)
    a.paint(shift(body, 14, 16), 0xd3ccf6)
    a.paint(shift(body, 7, 8), 0xb3a8ea, 0.75)
    a.paint(shift(body, 5, -3), rim, 0.9)
    t = np.linspace(0, 2.6 * 2 * pi / 2, 40)
    a.line(np.stack([256 + np.cos(t + 0.6) * (5 + t * 4.4), 148 + np.sin(t + 0.6) * (4 + t * 3.9)], 1), 7, 0x8fb8ff, (0.1, 0.5), raw=True)
    how = "happy" if mood else ""
    for s in (-1, 1):
        x = 256 + s * 76
        blush(a, x + s * 36, 338, size=1.25)
        eye(a, x, 280, s, (0x4a3aa8, 0xa8d8ff), how, size=1.2, fold=None)
        if mood:
            brow(a, x, 214, s, 0x9a8ad8, "happy", 1.2)
        else:
            brow(a, x, 216, s, 0x9a8ad8, "sad", 1.2)
            # 글썽이는 눈물
            a.form([(x + s * 26, 306, 1), (x + s * 38, 318), (x + s * 36, 336), (x + s * 24, 338), (x + s * 16, 324)], 0x9fe0ff, (3, 3), width=3, line=0x3f7ab8)
            a.paint(a.mask(oval(x + s * 24, 322, 3, 4)), 0xffffff)
    if mood:
        mouth(a, 257, 344, "happy", 1.2, line)
    else:
        a.line([(238, 352), (247, 344), (257, 349), (267, 344), (276, 353)], 5, line, (0.3, 0.3))
    a.pop()
    a.pop()
    pink = 0xf2689c
    a.form([(100, 418), (170, 426), (256, 436), (342, 426), (412, 418), (420, 456), (344, 482), (256, 490), (168, 482), (92, 456)], pink, (3, 12), rim)
    a.form([(130, 466, 1), (186, 474, 1), (178, 560, 1), (116, 560, 1)], pink, (8, 0), rim)
    for x in range(118, 412, 28):
        y = 450 + 10 * (1 - ((x - 256) / 150) ** 2)
        a.line([(x, y - 18), (x + 9, y), (x + 2, y + 22)], 3.2, dark(dark(pink)), opacity=0.65)
    for s in (-1, 1):
        x, y = (256 + s * 190, 420) if mood else (256 + s * 42, 482)
        a.form(oval(x, y, 38, 35), white, (8, 9), rim, line=line, raw=True)


def fur_ear(a, s, fur, inner, rim):
    a.push(256, 0, sx=s)
    a.form([(40, 140), (76, 66), (146, 6, 1), (164, 96), (152, 200)], fur, (10 * s, 4), rim if s > 0 else None)
    a.form([(78, 128), (98, 80), (138, 36, 1), (146, 100), (132, 160)], inner, (8 * s, 8), width=3.6)
    a.pop()


def cat(a, _):
    """고양이가 된 1P."""
    fur, rim = 0x4a4260, 0xffe6a8
    a.form([(70, 560, 1), (100, 460), (170, 410), (342, 410), (412, 460), (442, 560, 1)], fur, (14, 0), rim)
    a.push(turn=-3, about=(256, 420))
    for s in (-1, 1):
        fur_ear(a, s, fur, 0xf08a92, rim)
    m = a.form([(256, 104), (168, 118), (104, 180), (82, 270), (52, 300, 1), (86, 318), (70, 350, 1), (112, 356), (160, 406), (256, 424), (352, 406), (400, 356), (442, 350, 1), (426, 318), (460, 300, 1), (430, 270), (408, 180), (344, 118)], fur, (15, 12), rim, deep=1.8)
    a.paint(a.mask(curve([(120, 200), (160, 146), (214, 126), (176, 160), (140, 214)])), lite(fur, 0.35), 0.8, m)
    a.paint(a.mask(curve([(330, 116), (402, 170), (440, 260), (396, 236), (366, 200, 1), (350, 176)])), 0xc9854a, clip=m)
    a.paint(a.mask(curve([(256, 330), (204, 338), (176, 372), (200, 420), (256, 440), (312, 420), (336, 372), (308, 338)])), 0xf6ead8, clip=m)
    a.form(spark(256, 176, 22), 0xffcf5a, None, width=3.4, raw=True)
    for s in (-1, 1):
        x = 256 + s * 74
        eye(a, x, 280, s, (0x4f8f1e, 0xe6ff6a), "", size=1.32, slit=True, white=0xf4ffd8, fold=0x2a2140)
        blush(a, x + s * 34, 346, m, 0xff7d9a, 1.1)
        for y in (0, 22):
            a.line([(256 + s * 122, 346 + y), (256 + s * 168, 340 + y * 1.4), (256 + s * 214, 342 + y * 1.9)], 4, 0xfff4e0, (0.1, 0.7))
    a.form([(238, 342), (256, 337), (274, 342), (257, 358, 1)], 0xff8d9c, None, width=3.4)
    a.line([(224, 366), (240, 378), (257, 360, 1), (274, 378), (290, 366)], 4.6, 0x6a3f4c, (0.3, 0.3))
    a.form([(248, 379), (257, 374), (266, 379), (257, 394)], 0xff8f94, None, width=3)
    a.pop()
    a.form([(136, 418), (196, 414), (256, 430), (316, 414), (376, 418), (380, 452), (256, 482), (132, 452)], 0xb9d6f2, (3, 11), rim)
    a.form(oval(256, 482, 23, 23), 0xffc93f, (6, 6), raw=True)
    a.line([(236, 482), (276, 482)], 3.6, ink(0xffc93f), (0, 0))
    a.paint(a.mask(oval(256, 492, 5, 5)), ink(0xffc93f))


def bird(a, _):
    """새가 된 2P."""
    blue, rim, spike = 0x4f9cf0, 0xfff0c0, 0x8a55d8
    a.form([(60, 560, 1), (96, 450), (170, 400), (342, 400), (416, 450), (452, 560, 1)], blue, (14, 0), rim)
    a.push(turn=-3, about=(256, 420))
    for t, z in ((-72, 1.2), (72, 1.2), (-48, 1.45), (48, 1.45), (-23, 1.6), (23, 1.6), (0, 1.75)):
        a.push(256 + sin(radians(t)) * 150, 262 - cos(radians(t)) * 150, t, z, z)
        a.form([(-24, 14, 1), (-13, -20), (3, -56, 1), (16, -20), (24, 14, 1)], (spike, 0xc9a4ff, (0, 0), (0, -56)), (7, 0), rim, width=3)
        a.pop()
    m = a.form([(256, 104), (160, 124), (96, 200), (86, 300), (130, 390), (256, 428), (382, 390), (426, 300), (416, 200), (352, 124)], blue, (15, 12), rim, deep=1.8)
    a.paint(a.mask(curve([(118, 220), (156, 156), (214, 128), (176, 170), (140, 234)])), lite(blue, 0.5), 0.85, m)
    a.paint(a.mask(curve([(256, 300), (190, 250), (128, 270), (104, 330), (150, 410), (256, 440), (362, 410), (408, 330), (384, 270), (322, 250)])), 0xe4f4ff, clip=m)
    a.paint(a.mask(curve([(256, 440), (360, 402), (412, 330), (430, 380), (340, 450)])), 0xb0b8ec, clip=m)
    for s in (-1, 1):
        x = 256 + s * 84
        eye(a, x, 272, s, (0x5a2a9c, 0xe0a8ff), "", size=1.28, fold=None)
        brow(a, x, 204, s, 0x2a55a8, "", 1.3)
        blush(a, x + s * 30, 344, m, size=1.15)
    # 벌어진 부리
    a.form([(212, 340), (256, 334), (300, 340), (284, 384), (256, 396), (228, 384)], 0x9c2f48, None, line=0x7a3418)
    a.paint(a.mask(oval(256, 384, 18, 11)), 0xff8f94)
    a.form([(256, 398), (226, 384), (216, 356, 1), (256, 382), (296, 356, 1), (286, 384)], 0xf07a24, (4, 5), line=0x7a3418)
    k = a.form([(188, 338, 1), (222, 312), (256, 296), (290, 312), (324, 338, 1), (290, 348), (256, 366, 1), (222, 348)], 0xffa42e, (3, 10), line=0x7a3418)
    a.paint(a.mask(curve([(216, 326), (246, 308), (258, 308), (236, 324)])), 0xffe0a0, clip=k)
    for s in (-1, 1):
        a.line([(256 + s * 13, 320), (256 + s * 18, 327)], 4, 0x7a3418, (0.3, 0.3))
    a.pop()
    a.form([(130, 414), (190, 412), (256, 428), (322, 412), (382, 414), (366, 460), (306, 486), (258, 536, 1), (208, 486), (146, 460)], 0xff8a2e, (4, 12), rim)
    a.line([(150, 430), (206, 456), (262, 462)], 3.6, ink(0xff8a2e), opacity=0.7)
    a.line([(362, 430), (318, 454), (252, 464)], 3.6, ink(0xff8a2e), opacity=0.7)


MOODS = ["", "_happy", "_hurt"]
PAIR = MOODS[:2]
OTHERS = [("princess", princess, PAIR), ("keeper", keeper, PAIR), ("shadow", shadow, MOODS[:1]), ("palang", palang, PAIR), ("toad", toad, PAIR),
          ("queen", queen, PAIR), ("cloud", cloud, PAIR), ("cat", cat, MOODS[:1]), ("bird", bird, MOODS[:1])]


def cast():
    """이름마다 (그리는 함수, 표정, 원소)."""
    out = {}
    for name, draw in (("one", one), ("two", two)):
        for el in ELEMENTS:
            for mood in MOODS:
                out[name + (f"_{el}" if el else "") + mood] = (draw, mood[1:], el)
    return out | {name + mood: (draw, mood[1:]) for name, draw, moods in OTHERS for mood in moods}


def make(job):
    path, (draw, *how) = job
    art = Art()
    draw(art, *how)
    art.save(path)


if __name__ == "__main__":
    folder, *names = sys.argv[1:]
    all_ = cast()
    assert set(names) <= set(all_), f"없는 이름: {set(names) - set(all_)}"
    with Pool() as pool:
        pool.map(make, [(Path(folder) / f"{name}.png", all_[name]) for name in names or all_], 1)
