"""대화창 머그샷(배경이 투명한 512x512 PNG)을 한국 웹툰 풍으로 그린다.

python3 game/assets/faces.py game/assets/portraits [이름 ...]

선은 굵기가 변하는 가는 먹선, 색은 차분하고 그늘은 옅은 한 단이다. 머리카락은 광택 대신 가는 펜 선으로 결을 낸다. 빛은 왼쪽 위에서 온다.
좌표는 512 기준이고 네 배로 그려 줄인다.

지금 게임의 그림은 다른 도구로 그린 384x384다. 여기서는 공주와 옥좌의 아리만 그 크기로 뽑으므로 늘 이름을 골라 부른다:
princess princess_happy princess_sad princess_angry ari ari_happy ari_sad ari_angry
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
    return mix(c, c * (0.76 + 0.12 * warm, 0.70 - 0.02 * warm, 0.84 - 0.18 * warm), k)


def ink(c):
    """먹선. 면의 색이 아주 조금 남은 검은 갈색이다."""
    return rgb(c) * (0.13, 0.09, 0.11) + (26, 14, 18)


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
        width = 0.5 + width * 0.6 if width < 9 else width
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
        # 붓에 힘을 준 것처럼 빛을 등진 쪽이 뚜렷이 굵다.
        w = min(width, 0.5 + width * 0.46) * (0.86 + 0.5 * (out @ (0.6, 0.8)))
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
                self.paint(shift(m, shade[0] * deep, shade[1] * deep), dark(low if not isinstance(low, tuple) else low[0]), 0.3)
        if rim is not None:
            self.paint(shift(m, 4, -2), rim, 0.3)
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

        # 물감을 덜 탄 색처럼 채도를 낮춘다.
        a = np.asarray(out).astype(float)
        a[..., :3] += (a[..., :3] @ (0.3, 0.59, 0.11))[..., None] * 0.16 - a[..., :3] * 0.16
        out = Image.fromarray(a.clip(0, 255).astype(np.uint8), "RGBA")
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
    a.paint(m, (mix(root, ink(root), 0.5), root, mid[0], mid[len(mid) // 3]))
    fade = a.mask(whole[(np.arange(len(whole)) > len(mid) // 4) & (np.arange(len(whole)) < len(whole) - len(mid) // 4)])
    a.paint(fade, (mix(root, ink(root), 0.12), mix(root, tip, 0.85), mid[len(mid) // 4], mid[-1]), clip=m)
    a.paint(shift(m, w * 0.26, w * 0.10), (dark(root), dark(tip), mid[len(mid) // 4], mid[-1]), 0.5)
    # 결. 짧은 선은 뿌리에 몰아 짙게 하고, 긴 선은 드문드문 두어 면이 시원하게 남는다.
    color, n = ink(mix(root, tip, 0.3)), len(mid)
    dice = np.random.default_rng(int(abs(pts[0][0] * 7 + pts[-1][1] * 13 + w)))
    for q in range(max(3, round(w / 9))):
        k = dice.uniform(0.1, 0.9)
        at = left * (1 - k) + right * k
        a.line(at[int(n * 0.02):int(n * dice.uniform(0.16, 0.34))], dice.uniform(2.2, 3.8), color, (0.1, 0.9), 0.8, raw=True)
    for k in np.linspace(0.3, 0.72, max(2, round(w / 26)) + strands - 1):
        k += dice.uniform(-0.08, 0.08)
        at = left * (1 - k) + right * k
        i = int(n * dice.uniform(0.3, 0.5))
        a.line(at[i:int(n * dice.uniform(0.75, 0.95))], dice.uniform(1.6, 2.6), color, (0.5, 0.6), 0.7, raw=True)
    if shine:
        at = left * 0.72 + right * 0.28
        a.line(at[int(n * 0.36):int(n * 0.66)], w * 0.09, lite(mix(root, tip, 0.7), 0.55), (0.5, 0.6), 0.55, raw=True)
    for side in (left, right):
        a.line(side, width, color, (0.25, 0.3), raw=True)
    return whole


# ---- 얼굴 ----

SKIN = 0xfde6d8
SKIN_LOW = 0xf0bfae
SKIN_INK = 0x5a2a2a


def spark(x, y, r):
    return np.array([(x + cos(n * pi / 4) * r * (0.32 if n % 2 else 1), y + sin(n * pi / 4) * r * (0.32 if n % 2 else 1.25)) for n in range(8)])


def eye(a, x, y, s, colors, mood, lash=0.5, lashes=0, size=1.0, white=0xffffff, slit=False, star=False, fold=SKIN_INK):
    """가로로 긴 눈. `s`는 바깥쪽 방향(-1 왼쪽, 1 오른쪽), `colors`는 홍채의 (위, 아래)."""
    top, low = colors
    tone = mix(ink(top), 0x1c0e10, 0.6)
    a.push(x, y, sx=s * size, sy=size)
    if mood == "wince":
        a.line([(-27, -5), (-12, 5), (6, 8), (22, 4), (31, -4)], 7, tone, (0.4, 0.4))
        a.line([(-24, -14), (-10, -8), (6, -7)], 3, fold if fold is not None else tone, (0.5, 0.6), 0.8)
        for x0, x1 in ((14, 18), (23, 30)):
            a.line([(x0, 7), (x1, 14)], 3.2, tone, (0.1, 0.9))
        a.pop()
        return
    # 웃으면 아래 눈꺼풀이 올라와 가늘어지고, 슬프면 바깥쪽이 처진다.
    up, down, sag = {"happy": (-10, 8, 3), "sad": (-9, 12, 5)}.get(mood, (-13, 13, 1))
    lid = [(-27, 6), (-17, up * 0.62), (0, up), (17, up * 0.72 + sag), (28, 3 + sag)]
    ball = curve([(*lid[0], 1), *lid[1:4], (*lid[4], 1), (17, down * 0.9 + sag), (0, down), (-16, down * 0.8)])
    m = a.mask(ball)
    a.paint(m, white)
    a.paint(shift(m, 0, -5), 0xc9b4b8, 0.6)
    a.pop()
    a.push(x, y, sx=size, sy=size)
    # 둘 다 살짝 오른쪽을 본다.
    ix = 3
    iris = a.mask(oval(ix, -1, 14.5, 16))
    a.paint(iris, mix(ink(top), top, 0.35), clip=m)
    a.paint(a.mask(oval(ix, 0, 12.8, 14.4)), (mix(ink(top), top, 0.65), mix(top, low, 0.75), (ix, -10), (ix, 13)), clip=m)
    a.paint(a.mask(curve([(ix, -15, 1), (ix + 4, 0), (ix, 14, 1), (ix - 4, 0)]) if slit else oval(ix, -1, 5.6, 8)), 0x1c0e10, 0.92, m)
    a.paint(a.mask(oval(ix, up - 1, 26, 8)), tone, 0.35, m)
    a.paint(a.mask(oval(ix - 5, -6, 3.6, 4.2)), 0xffffff, clip=m)
    a.paint(a.mask(oval(ix + 5, 6, 2, 2.4)), 0xffffff, 0.8, m)
    if star:
        a.paint(a.mask(oval(ix + 1, 9, 6, 2.6)), lite(low, 0.6), 0.8, m)
    a.pop()
    a.push(x, y, sx=s * size, sy=size)
    a.line([*lid, (32 + 2 * lash, 4 + sag)], 5.6 + 2.2 * lash, tone, (0.6, 0.35))
    for n in range(lashes):
        a.line([(20 + n * 6, up * 0.5 + sag + n * 4), (31 + n * 5, up * 0.5 - 4 + sag + n * 5)], 3.2, tone, (0.1, 0.9))
    a.line([(-4, down + 1), (12, down + sag * 0.6), (24, 7 + sag)], 3.2, fold if fold is not None else tone, (0.7, 0.3), 0.85)
    if fold is not None:
        a.line([(-20, up - 2), (-2, up - 9), (18, up - 5 + sag), (30, -5 + sag)], 2.8, fold, (0.5, 0.5), 0.8)
    a.pop()


def brow(a, x, y, s, color, mood, wide=1.0):
    a.push(x, y, sx=s)
    if mood in ("sad", "wince"):
        pts = [(-24, -10), (-4, -6), (26, 6)]
    else:
        rise = -4 if mood == "happy" else 0
        pts = [(-25, 2 + rise), (4, -5 + rise), (30, 4 + rise)]
    a.line(pts, 8.4 * wide, color, (0.3, 0.8), 0.95)
    a.line([(p[0], p[1] - 2) for p in pts], 3.4 * wide, mix(color, 0x1c0e10, 0.5), (0.3, 0.8), 0.6)
    a.pop()


def mouth(a, x, y, mood, size=1.0, line=SKIN_INK):
    a.push(x, y, sx=size, sy=size)
    if mood == "happy":
        shape = curve([(-25, -8, 1), (-8, -5), (4, -4), (24, -10, 1), (17, 6), (2, 14), (-14, 8)])
        m = a.mask(shape)
        a.paint(m, 0x8e3a40)
        a.paint(a.mask(oval(2, 15, 15, 8)), 0xe88a88, clip=m)
        a.paint(a.mask(curve([(-26, -10, 1), (25, -12, 1), (18, -3), (2, 0), (-16, -2)])), 0xffffff, clip=m)
        a.edge(shape, 3.4, line)
        a.line([(-31, -11), (-26, -8), (-22, -7)], 4, line, (0.5, 0.4))
        a.line([(29, -13), (25, -10), (21, -9)], 4, line, (0.5, 0.4))
    elif mood == "sad":
        shape = curve([(-15, 7, 1), (-7, -3), (4, -4), (14, 0), (18, 8, 1), (6, 6), (-5, 7)])
        a.paint(a.mask(shape), 0x8e3a40)
        a.edge(shape, 3.4, line)
    else:
        a.line([(-18, -2), (-7, 2), (2, 1), (10, 2), (20, -5)], 4.6, line, (0.35, 0.4))
        a.line([(-4, 11), (3, 12), (9, 10.5)], 2.6, 0xe0a598, (0.5, 0.5))
    a.pop()


def blush(a, x, y, clip=None, color=0xf58a86, size=1.0):
    a.glow(x, y, 34 * size, 19 * size, color, 0.5, clip, 1.0)
    for n in range(4):
        a.line([(x - 9 * size + n * 7 * size, y - 6 * size), (x - 15 * size + n * 7 * size, y + 6 * size)], 2.4, 0xd9605f, (0.4, 0.5), 0.7, clip)


def face(a, mood, eyes, brows, shadow, half=None, lashes=0, gap=50, y=312, size=1.0, star=False, lash=0.8):
    """살짝 오른쪽을 보는 갸름한 얼굴. `shadow`는 앞머리가 이마에 드리울 모양들이다."""
    m = a.form([(256, 150), (332, 176), (362, 240), (360, 290), (356, 330), (336, 368), (297, 400), (268, 409), (242, 405), (198, 380), (168, 342), (156, 292), (157, 240), (178, 178)], SKIN, None, width=4.2, line=SKIN_INK)
    a.paint(shift(m, 7, 3), SKIN_LOW, 0.6)
    a.push(3, 9)
    a.paint(a.mask(*shadow), SKIN_LOW, 0.8, m)
    a.pop()
    x = 265
    strong = 1.12 if mood == "happy" else 0.95
    blush(a, x - gap - 17, y + 36, m, size=strong)
    blush(a, x + gap + 7, y + 36, m, size=strong * 0.86)
    left, right = ("sad", "wince") if mood == "hurt" else (mood, mood)
    # 고개를 돌린 쪽 눈이 조금 좁다.
    eye(a, x - gap - 4, y, -1, eyes, left, lash, lashes, size * 1.2, star=star)
    eye(a, x + gap - 1, y, 1, eyes, right, lash, lashes, size * 1.1, star=star)
    a.line([(x + 7, y + 12), (x + 11, y + 28), (x + 14, y + 37), (x + 7, y + 41)], 3.6, SKIN_INK, (0.75, 0.3), 0.75)
    a.line([(x - 5, y + 40), (x - 1, y + 42)], 3.2, SKIN_INK, (0.4, 0.4), 0.7)
    mouth(a, x + 3, y + 66, "sad" if mood == "hurt" else mood)
    return lambda: (brow(a, x - gap - 3, y - 36, -1, brows, left), brow(a, x + gap, y - 36, 1, brows, right))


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

# 분홍, 살구, 노랑, 연두, 하늘, 남보라, 보라. 모형처럼 뿌리에서 끝으로 흐른다.
RAINBOW = np.array([rgb(c) for c in (0xf58295, 0xfba67c, 0xf8d684, 0x9cdcaa, 0x80c8f2, 0x8f9bec, 0xc49aee)])
WIDE = 384  # 여기부터의 좌표는 게임에 들어가는 그림 크기다.
TILT = 6
NECK = (190, 300)
LILAC = 0xd9cdf2
GOLD = 0xe8b23e


def layer(draw):
    """`draw(a)`가 게임 그림의 좌표로 그린 것."""
    a = Art()
    a.push(sx=512 / WIDE, sy=512 / WIDE)
    draw(a)
    side = M * S
    return a.img.crop((side, side, N - side, N - side)).resize((WIDE, WIDE), Image.Resampling.BOX)


def dye(h, tone):
    """무지개의 `h`(0~1) 자리 색. `tone`은 0 먹색, 1 짙은 그늘, 2 그늘, 3 제 색, 4 빛이다."""
    h = np.clip(h, 0, 1) * (len(RAINBOW) - 1)
    c = np.stack([np.interp(h, range(len(RAINBOW)), RAINBOW[:, k]) for k in range(3)], -1)
    low = c * (0.90, 0.76, 0.86)
    steps = np.stack([c * (0.22, 0.13, 0.22) + (22, 10, 22), low * (0.72, 0.60, 0.76), low, c, c * 0.42 + 148])
    tone = np.clip(tone, 0, 3.999)
    n = tone.astype(int)
    f = (tone - n)[..., None]
    pick = np.arange(len(c))
    return steps[n, pick] * (1 - f) + steps[n + 1, pick] * f


def evenly(pts, count):
    p = curve(pts, closed=False, steps=30)
    d = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]
    t = np.linspace(0, d[-1], count)
    return np.stack([np.interp(t, d, p[:, 0]), np.interp(t, d, p[:, 1])], 1)


def mane(a, guides, locks, hue=(0, 1), tone=3.0, ring=None, seed=1, tip=0.2, ink_wide=1.15, curl=1.0, wave=1.0):
    """`guides` 사이를 흐르는 머리. 가닥마다 그늘과 결이 있고 끝은 뾰족하게 모인다. `ring`은 빛 띠의 자리."""
    dice = np.random.default_rng(seed)
    count, fine = 90, 14
    lines = np.stack([evenly(g, count) for g in guides])
    t = np.linspace(0, 1, count)
    draw = ImageDraw.Draw(a.img)

    def path(u):
        k = np.clip(u, 0, 1) * (len(guides) - 1)
        i = np.minimum(k.astype(int), len(guides) - 2)
        f = (k - i)[:, None]
        row = np.arange(count)
        return lines[i, row] * (1 - f) + lines[i + 1, row] * f

    def fill(p, q, color):
        p, q = ((a.at(v) + M) * S for v in (p, q))
        for n in range(count - 1):
            draw.polygon([*map(tuple, (p[n], p[n + 1], q[n + 1], q[n]))], fill=(*color[n], 255))

    def stroke(p, wide, h, deep=0.95):
        o = normals(p) * wide[:, None] / 2
        fill(p - o, p + o, dye(h, np.full(count, deep)).clip(0, 255).astype(int))
    cuts = np.r_[0, np.cumsum(dice.uniform(0.6, 1.4, locks))]
    cuts /= cuts[-1]
    for n in dice.permutation(locks):
        lo, hi = cuts[n], cuts[n + 1]
        mid, half = (lo + hi) / 2, (hi - lo) / 2 * (1.0 if locks == 1 else 1.12)
        end = 1 if locks == 1 else dice.uniform(1 - tip * 0.5, 1)
        taper = np.clip((end - t) / tip, 0, 1) ** 0.6
        sway, phase = dice.uniform(1, 4) * wave, dice.uniform(0, 2 * pi)
        core = path(np.full(count, mid))
        drift = normals(core) * (sway * np.clip((t - 0.35) / 0.4, 0, 1) * np.sin(t * 9 + phase))[:, None]
        lane = lambda v: path(mid + (v * 2 - 1) * half * taper) + drift
        h = hue[0] + (hue[1] - hue[0]) * t + dice.uniform(-0.05, 0.05)
        # 물결이 튀어나온 곳은 밝고 들어간 곳은 어둡다.
        way = np.unwrap(np.arctan2(*np.gradient(lane(np.full(count, 0.5)), axis=0).T))
        bend = np.gradient(way)
        bend = np.convolve(np.pad(bend, 6, "edge"), np.ones(13) / 13, "valid")
        bend = bend / (np.abs(bend).max() + 1e-6) * curl
        spot = dice.uniform(-0.03, 0.03)
        body = tone + dice.uniform(-0.28, 0.12)
        grain = dice.uniform(-0.12, 0.12, fine)
        jag = dice.uniform(-0.035, 0.035, fine)
        for j in range(fine):
            v = (j + 0.5) / fine
            edge = np.clip((v - 0.66 + 0.16 * bend) / 0.2, 0, 1)
            level = body - 0.85 * edge + grain[j] + 0.5 * bend
            if ring is not None:
                near = np.abs(t - ring - spot - jag[j]) / 0.05
                level += 0.85 * np.clip(1.5 - near, 0, 1) * (0.12 < v < 0.66)
            level -= 0.5 * np.clip(1 - t / 0.07, 0, 1)
            fill(lane(np.full(count, j / fine)), lane(np.full(count, min(1, (j + 1.25) / fine))), dye(h + grain[j] * 0.12, level).clip(0, 255).astype(int))
        for v in (0, 1):
            stroke(lane(np.full(count, float(v))), ink_wide * (0.35 + 0.65 * np.sin(np.clip(t / end, 0, 1) * pi) ** 0.5) * (t <= end), h)
        for _ in range(3):
            v, start, long = dice.uniform(0.15, 0.92), dice.choice([0.0, 0.0, 0.3, 0.5]) + dice.uniform(0, 0.12), dice.uniform(0.18, 0.4)
            stroke(lane(np.full(count, v)), ink_wide * 0.62 * np.sin(np.clip((t - start) / long, 0, 1) * pi), h, 1.4)
    if ring is not None:
        for u in (0, 1):
            stroke(path(np.full(count, float(u))), 2.1 * np.clip((0.86 - t) / 0.2, 0, 1) * np.clip(t / 0.1, 0, 1), hue[0] + (hue[1] - hue[0]) * t, 0.45)


# 표정마다 (안쪽 눈썹, 바깥 눈썹, 윗눈꺼풀, 아랫눈꺼풀, 바깥 꼬리)의 내려온 만큼
LOOKS = {"": (-3, 0, 0, 0, 0), "happy": (-5, -3, 2.5, -4.5, 0), "sad": (-14, 6, 3, 0, 3), "angry": (3.5, -5, 3, -2, -2)}


def gaze(a, x, y, s, cool, mood, wide=1.0):
    """속눈썹이 긴 아몬드 눈. `s`는 바깥쪽 방향, `cool`은 옥좌의 아리인가."""
    _, _, up, low, tail = LOOKS[mood]
    ink_, frown = 0x2a1428, 5 if mood == "angry" else 0
    up += 3 * cool
    tail -= 1.5 * cool
    shut = curve([(-23, 5.5, 1), (-15.5, -4.5 + up * 0.7 + frown), (-4, -12.2 + up + frown * 0.45), (10, -13 + up), (20, -8.5 + up * 0.5 + tail), (26, -2.5 + tail, 1)], closed=False)
    under = curve([(26, -2.5 + tail, 1), (18, 7.5 + low + tail * 0.5), (5, 12.6 + low), (-10, 11.6 + low * 0.8), (-23, 5.5, 1)], closed=False)
    a.push(x, y, sx=s * wide, sy=wide * 1.08)
    # 눈두덩의 옅은 색
    a.glow(8, -13 + up, 27, 13, 0x9a62b8 if cool else 0xd987a8, 0.42 if cool else 0.28, soft=1.2)
    a.glow(18, 8, 14, 7, 0xe08a9a, 0.25, soft=1.2)
    ball = a.mask(np.r_[shut, under])
    a.paint(ball, 0xfffafc)
    a.pop()
    a.push(x, y, sx=wide, sy=wide * 1.08)
    ix, iy = 1.5, -1.8 + (2 if mood == "sad" else 0)
    iris = ImageChops.multiply(a.mask(oval(ix, iy, 14.8, 15.6)), ball)
    a.paint(iris, 0x3a1c66)
    a.paint(a.mask(oval(ix, iy + 0.4, 13.4, 14.4)), (0x4a2390, 0xb98af6, (ix, iy - 9), (ix, iy + 12)), clip=iris)
    a.glow(ix, iy + 8, 9.5, 6.5, 0xe6c4ff, 0.85, iris, 0.9)
    for n in range(15):
        k = radians(n * 24 + 8)
        a.line([(ix + cos(k) * 6, iy + sin(k) * 7), (ix + cos(k) * 11.8, iy + sin(k) * 12.2)], 1.2, 0x5b2fa6, (0.3, 0.6), 0.45, iris)
    a.paint(a.mask(oval(ix, iy, 5.8, 7)), 0x1f0d38, clip=iris)
    a.pop()
    a.push(x, y, sx=s * wide, sy=wide * 1.08)
    # 눈꺼풀이 눈알에 드리운 그늘
    a.paint(a.mask(np.r_[shut, (shut + np.c_[np.zeros(len(shut)), 5 * np.sin(np.linspace(0, pi, len(shut)))])[::-1]]).filter(ImageFilter.GaussianBlur(5)), 0x4a2c66, 0.5, ball)
    a.pop()
    a.push(x, y, sx=wide, sy=wide * 1.08)
    a.paint(a.mask(oval(ix - 5, iy - 6 + up * 0.5, 4, 4.8, 15)), 0xffffff, clip=ball)
    a.paint(a.mask(oval(ix + 5.6, iy + 6.4, 1.9, 2.2)), 0xffffff, 0.95, ball)
    a.pop()
    a.push(x, y, sx=s * wide, sy=wide * 1.08)
    if mood == "sad":
        a.line(under[8:-8] - (0, 1.8), 4.5, 0xe8f6ff, (0.4, 0.4), 0.9, raw=True)
    # 안쪽은 가늘고 바깥으로 두꺼워지다 꼬리로 빠지는 아이라인
    line = np.r_[shut, curve([(26, -2.5 + tail), (30.5, -6 + tail), (35, -11 + tail)], closed=False)[1:]]
    k = np.linspace(0, 1, len(line))
    fat = 0.7 + 3.7 * np.sin(np.clip(k / 0.82, 0, 1) * pi / 2) ** 1.4 * np.clip((1 - k) / 0.3, 0, 1) ** 0.8
    a.paint(a.mask(np.r_[line + (0, 0.6), (line - np.stack([-k, np.ones(len(k))], 1) * fat[:, None])[::-1]]), ink_)
    for u, dx, dy in ((0.5, 1.5, -5), (0.62, 3.5, -6.5), (0.74, 6.5, -7), (0.87, 9.5, -7.5)):
        px, py = shut[int(u * (len(shut) - 1))] - (0, 2)
        a.line([(px - 1, py + 1), (px + dx * 0.62, py + dy * 0.45), (px + dx, py + dy)], 2.8, ink_, (0.02, 0.98))
    a.line(under[2:-14] + (0, 0.5), 1.5, 0x7a3a52, (0.3, 0.7), 0.85, raw=True)
    for u, dx, dy in ((0.16, 3.5, 3), (0.28, 2.5, 3.6)):
        px, py = under[int(u * (len(under) - 1))]
        a.line([(px, py), (px + dx, py + dy)], 1.6, 0x4a2038, (0.02, 0.98), 0.9)
    # 쌍꺼풀
    a.line([(-15, -9 + up + frown), (-3, -17.8 + up + frown * 0.4), (12, -18.6 + up), (25, -11 + tail + up * 0.4)], 1.7, 0x9a4f62, (0.5, 0.4), 0.8)
    a.pop()


def arch(a, x, y, s, cool, mood, wide=1.0):
    """활처럼 굽은 가는 눈썹."""
    inner, outer, *_ = LOOKS[mood]
    a.push(x, y, sx=s * wide, sy=1)
    p = curve([(-23, 2 + 2 * cool + inner), (-8, -3 + cool + inner * 0.5), (9, -7 + outer * 0.3 - cool), (22, -4 + outer * 0.7 - 2 * cool), (32, 4 + outer - 2 * cool)], closed=False)
    k = np.linspace(0, 1, len(p))
    fat = 4.6 * np.clip(k / 0.2 + 0.35, 0, 1) * (1 - k**2.2) + 0.4
    a.paint(a.mask(np.r_[p - np.c_[k * 0, fat / 2], (p + np.c_[k * 0, fat / 2])[::-1]]), (0xb0647e, 0x5e2a48, (-23, 0), (14, 0)))
    a.pop()


def lips(a, x, y, cool, mood):
    """윗입술의 굴곡과 도톰한 아랫입술."""
    rose, deep = (0xd0587c, 0x8a2748) if cool else (0xec8d92, 0xa8485a)
    a.push(x, y)
    if mood == "happy":
        top = [(-21, -5, 1), (-10, -5), (-3.5, -7), (0, -5.6), (3.5, -7), (10, -5.6), (20, -7, 1)]
        gap = curve([(-18, -4, 1), (-8, -2), (0, -1.6), (9, -2.4), (17.5, -5.4, 1), (12, 5), (1, 10), (-10, 6)])
        a.paint(a.mask(curve([*top, (14, 7), (1, 14.5), (-13, 8)])), (rose, lite(rose, 0.25), (0, -6), (0, 14)))
        m = a.mask(gap)
        a.paint(m, 0x7a2638)
        a.paint(a.mask(oval(0, 9, 10, 5)), 0xea8790, clip=m)
        a.paint(a.mask(curve([(-19, -6, 1), (18, -8, 1), (12, 0.6), (0, 2.4), (-11, 1.6)])), 0xffffff, clip=m)
        a.edge(gap, 1.4, deep)
        a.line([(-5, 12), (1, 12.8), (6, 11.8)], 2, 0xffe2e2, (0.4, 0.4), 0.8)
        for q in ([(-24, -7), (-20, -4.6), (-17, -3.8)], [(23, -9.5), (19.5, -6.4), (16, -5)]):
            a.line(q, 2, deep, (0.6, 0.4))
    elif mood == "angry" and not cool:
        gap = curve([(-15, 5, 1), (-9, -3), (0, -5), (9, -4), (15, 3, 1), (8, 6.5), (0, 7), (-8, 7)])
        a.paint(a.mask(curve([(-17, 5.5, 1), (-9, -5.5), (0, -7), (9, -6.5), (17, 3.5, 1), (8, 10), (0, 11), (-8, 10.5)])), rose)
        m = a.mask(gap)
        a.paint(m, 0xffffff)
        a.line([(-15, 3), (0, 1.4), (15, 1)], 1.4, 0xb98a94, (0, 0), clip=m)
        for x in (-8, -3, 2.5, 8):
            a.line([(x, -6), (x, 8)], 1, 0xb98a94, (0, 0), 0.7, m)
        a.edge(gap, 1.5, deep)
    else:
        # (왼 끝, 오른 끝, 가운데)의 높이
        l, r, c = {"": (-2.2, -6 if cool else -3.4, 1.6), "sad": (4, 3.6, -1.6), "angry": (4.5, 3, -1)}[mood]
        half = {"": 16, "sad": 12, "angry": 14}[mood]
        seam = [(-half, l), (-half * 0.4, c * 0.6), (0, c + 0.7), (half * 0.4, c * 0.6), (half, r)]
        a.paint(a.mask(curve([(-half, l, 1), (-half * 0.5, c - 2.8), (-3.2, c - 4.4), (0, c - 3.2), (3.2, c - 4.4), (half * 0.5, c - 3.2), (half, r, 1), (half * 0.4, c + 1), (0, c + 1.4), (-half * 0.4, c + 1)])), rose)
        m = a.mask(curve([(-half * 0.86, l * 0.8 + c * 0.2, 1), (0, c), (half * 0.86, r * 0.8 + c * 0.2, 1), (half * 0.42, c + 4.8), (0, c + 6.8), (-half * 0.42, c + 5)]))
        a.paint(m, (rose, lite(rose, 0.35), (0, c), (0, c + 8)))
        a.glow(1.5, c + 3.6, 4, 1.6, 0xffffff, 0.75, m, 0.8)
        a.line(seam, 2, deep, (0.35, 0.35))
        a.line([(-4, c + 9.6), (0, c + 10.2), (4, c + 9.6)], 1.4, 0xc98f84, (0.5, 0.5), 0.8)
    a.pop()


FACE = [(190, 100), (232, 108), (258, 138), (267, 180), (266, 216), (256, 245), (234, 271), (209, 291), (198, 295), (187, 292), (156, 272), (130, 244), (117, 212), (114, 175), (122, 134), (148, 106)]
EYES = ((154, 208, -1, 1.13), (236, 208, 1, 1.03))


def visage(a, cool, mood):
    skin, low, line = 0xfde9dc, 0xf2c3b6, 0x7a3f42
    m = a.form(FACE, skin, None, width=2.6, line=0x5e2c30)
    a.paint(shift(m, 6, 4).filter(ImageFilter.GaussianBlur(5)), low, 0.5, m)
    # 앞머리가 이마에 드리운 그늘
    a.paint(a.mask(curve([(100, 90), (290, 90), (290, 230), (264, 200), (254, 156), (226, 126), (172, 118), (140, 134), (122, 166), (117, 220), (90, 220)])).filter(ImageFilter.GaussianBlur(9)), 0xe3a3a6 if not cool else 0xcb9cb8, 0.5, m)
    a.paint(a.mask(curve([(150, 90), (290, 90), (290, 260), (276, 246), (268, 214), (254, 180), (226, 154), (184, 139), (153, 128), (138, 138), (127, 158), (119, 194), (118, 230), (100, 240), (100, 90)])).filter(ImageFilter.GaussianBlur(2)), low, 0.75, m)
    pink = 0.62 if mood == "happy" else 0.42
    for x, y, r in ((139, 239, 22), (249, 238, 17)):
        a.glow(x, y, r, 11, 0xf4848c, pink * (0.7 if cool else 1), m, 1.3)
        for n in range(4 if not cool else 0):
            a.line([(x - 6 + n * 5, y - 4), (x - 10 + n * 5, y + 4)], 1.1, 0xe07078, (0.4, 0.5), 0.55, m)
    for x, y, s, wide in EYES:
        gaze(a, x, y, s, cool, mood, wide)
        arch(a, x, y - 35, s, cool, mood, wide * 0.92)
    # 콧대의 그늘, 살짝 들린 코끝, 콧구멍
    a.paint(a.mask(curve([(204, 220, 1), (208, 233), (211, 243), (204, 248, 1), (204, 238)])).filter(ImageFilter.GaussianBlur(7)), low, 0.85)
    a.line([(209, 236), (212.5, 243), (208, 247.5)], 1.9, line, (0.6, 0.4), 0.85)
    a.line([(196, 247), (199, 248.6), (202, 248)], 1.7, line, (0.4, 0.4), 0.8)
    a.glow(204, 240, 3.4, 3, 0xffffff, 0.8, soft=0.9)
    lips(a, 201, 264, cool, mood)
    if mood == "sad":
        for x, y in ((146, 231), (246, 229)):
            a.line([(x, y - 9), (x - 1, y + 4), (x - 0.5, y + 16)], 5, 0xbfe6ff, (0.7, 0.2), 0.75)
            a.paint(a.mask(curve([(x - 0.5, y + 8, 1), (x + 4, y + 18), (x - 0.5, y + 23), (x - 5, y + 18)])), 0xd6f1ff)
            a.edge(curve([(x - 0.5, y + 8, 1), (x + 4, y + 18), (x - 0.5, y + 23), (x - 5, y + 18)]), 1.3, 0x5f9ccc)
            a.paint(a.mask(oval(x - 2, y + 17, 1.3, 2)), 0xffffff)
    if mood == "angry":
        a.line([(191, 180), (194, 187), (193, 193)], 1.6, line, (0.4, 0.6), 0.7)
        a.line([(206, 181), (203.5, 187), (204, 192)], 1.6, line, (0.4, 0.6), 0.7)


def bust(a):
    """가는 목과 드러난 어깨, 흰 연보라 드레스."""
    skin, low, line = 0xfde9dc, 0xefb9ad, 0x7a3f42
    m = a.form([(166, 268), (167, 308), (158, 330), (110, 346), (60, 372), (50, 420), (340, 420), (330, 372), (274, 346), (226, 330), (218, 308), (222, 268)], skin, None, width=2.2, line=line)
    a.paint(a.mask(curve([(160, 260), (228, 260), (224, 300), (212, 326, 1), (196, 312), (164, 296)])).filter(ImageFilter.GaussianBlur(3)), 0xdf9a92, 0.9, m)
    for p in ([(134, 352), (160, 350), (182, 360)], [(252, 352), (226, 350), (204, 360)]):
        a.line(p, 1.8, line, (0.5, 0.5), 0.6)


# 왕관 띠가 지나는 자리
BAND = [(104, 124), (122, 100), (152, 82), (190, 75), (228, 82), (258, 100), (277, 124)]


def tresses(a):
    """앞으로 흘러내린 물결 머리. 옆가르마에서 두 갈래로 부풀어 넘어간다."""
    mane(a, [[(152, 119), (138, 128), (123, 154), (114, 190), (112, 226), (98, 262), (94, 300), (110, 340), (92, 440)],
             [(154, 88), (118, 92), (94, 134), (88, 186), (84, 232), (60, 276), (54, 318), (74, 356), (40, 446)],
             [(162, 36), (116, 38), (74, 90), (64, 152), (64, 206), (34, 256), (14, 304), (32, 350), (-16, 440)]], 6, (-0.14, 1), ring=0.24, seed=4)
    mane(a, [[(152, 119), (184, 129), (230, 142), (261, 174), (273, 214), (279, 250), (294, 286), (280, 332), (300, 440)],
             [(154, 86), (216, 66), (272, 104), (296, 164), (300, 224), (320, 270), (332, 312), (314, 354), (350, 446)],
             [(162, 36), (222, 18), (294, 66), (318, 138), (322, 206), (350, 256), (372, 306), (356, 350), (412, 440)]], 8, (-0.14, 1), ring=0.24, seed=9)


def wisps(a):
    """얼굴 옆으로 흐르는 잔 가닥."""
    for seed, p in ((3, [(138, 124), (120, 152), (110, 190), (111, 226), (124, 262), (117, 292)]), (5, [(216, 134), (254, 158), (270, 196), (270, 230), (258, 262), (266, 294)])):
        mane(a, [p, [(x + 5, y - 1) for x, y in p]], 1, (0.0, 0.45), seed=seed, tip=0.7, ink_wide=1.1, wave=0)


def nape(a):
    """목 뒤로 넘어간 머리."""
    mane(a, [[(130, 150), (110, 220), (70, 280), (20, 320), (-10, 372)], [(160, 150), (150, 240), (130, 310), (104, 350), (90, 410)], [(196, 150), (194, 250), (196, 320), (200, 370), (196, 420)],
             [(230, 150), (240, 240), (264, 310), (290, 350), (300, 410)], [(264, 150), (290, 220), (326, 280), (372, 320), (398, 372)]], 9, (0.35, 1), 1.75, seed=2, tip=0.2)


def flower(a, x, y, r=13):
    for n in range(5):
        a.push(x, y, n * 72 + 10)
        a.form([(0, 0, 1), (-r * 0.62, -r * 0.7), (-r * 0.3, -r * 1.25), (0, -r * 1.1), (r * 0.3, -r * 1.25), (r * 0.62, -r * 0.7)], (0xf0d8f6, 0xffffff, (0, 0), (0, -r)), (2, 1), width=1.9, line=0x7a5a94)
        a.line([(0, -r * 0.3), (0, -r * 0.8)], 1, 0xc79ad8, (0.2, 0.8), 0.8)
        a.pop()
    a.form(oval(x, y, r * 0.34, r * 0.34), 0xf6c544, (1.5, 1.5), width=1.8, raw=True)


def coronet(a):
    """공주의 금 왕관."""
    band = curve(BAND, closed=False)
    at = lambda k: band[int(k * (len(band) - 1))]
    out = normals(band)
    tall = lambda k: 1 if k == 0.5 else 0.72 if abs(k - 0.5) < 0.3 else 0.5
    top = []
    for k in np.linspace(0.06, 0.94, 9):
        i = int(k * (len(band) - 1))
        peak = round((k - 0.06) / 0.11) % 2 == 0
        rise = (47 - 60 * abs(k - 0.5)) if peak else 12
        top.append((*(band[i] - out[i] * -rise if out[i][1] < 0 else band[i] - out[i] * rise), 1))
    shape = curve([*[(*p, 1) for p in band[:: 6]], (*band[-1], 1), *top[::-1]], steps=6)
    m = a.form(shape, (0xffe49a, 0xd99a34, (190, 30), (190, 110)), (4, 3), 0xfff6d0, width=2.4, line=0x5a3216)
    for p, c in zip(top[::2], (0x8fb8f4, 0x8ed89a, 0xf0508e, 0xf6b45c, 0xb98af6)):
        q = a.form(oval(p[0], p[1] - 1, 4.4, 4.4), c, (1.5, 1.5), width=1.9, raw=True)
        a.paint(a.mask(oval(p[0] - 1.4, p[1] - 2.4, 1.2, 1.2)), 0xffffff, clip=q)
    hoop(a, band)
    for k in (0.28, 0.5, 0.72):
        x, y = at(k)
        i = int(k * (len(band) - 1))
        o = out[i] * (-1 if out[i][1] > 0 else 1)
        c = np.array([x, y]) + o * 14
        g = a.form(oval(*c, 4.6, 6.6), 0xe0457c if k == 0.5 else 0x9a62e0, (1.6, 1.6), width=2, raw=True, line=0x5a3216)
        a.paint(a.mask(oval(c[0] - 1.4, c[1] - 2.6, 1.3, 1.8)), 0xffffff, clip=g)


def hoop(a, band):
    a.line(band, 10.5, ink(GOLD), (0, 0), raw=True)
    a.line(band, 9, GOLD, (0, 0), raw=True)
    a.line(band - (0, 2), 2.6, 0xfff0b8, (0.1, 0.1), 0.9, raw=True)
    for x, y in (band[0], band[-1]):
        a.form(oval(x, y, 6, 6), GOLD, (2, 2), 0xfff0b8, width=2, raw=True)


def silver(a):
    """옥좌의 왕관. 게임의 모형처럼 은빛 꼭지마다 분홍 구슬을 얹고 옥빛 보석을 박았다."""
    band = curve(BAND, closed=False)
    for at, high, wide, lean in ((0.1, 38, 17, -34), (0.9, 38, 17, 34), (0.29, 50, 21, -17), (0.71, 50, 21, 17), (0.5, 60, 23, 0)):
        x, y = band[int(at * (len(band) - 1))]
        a.push(x, y, lean)
        a.form([(-wide, 4, 1), (-wide * 0.55, -high * 0.45), (-3, -high, 1), (3, -high, 1), (wide * 0.55, -high * 0.45), (wide, 4, 1)], (0xdfe4f4, 0x7f88ae, (-wide, 0), (wide, 0)), (3, 2), 0xffffff, width=2.4, line=0x33406e)
        for cx, cy, r, c in ((0, -high - 2, 5.6, 0xf0508e), (0, -13, 5.4, 0x4fd8cc)):
            m = a.form(oval(cx, cy, r, r), c, (2, 2), width=2, raw=True)
            a.paint(a.mask(oval(cx - 1.8, cy - 1.8, 1.6, 1.8)), 0xffffff, clip=m)
        a.pop()
    hoop(a, band)


def gown(a):
    """공주의 드레스 깃."""
    a.form([(30, 420, 1), (54, 372, 1), (92, 366), (130, 372), (166, 376), (192, 384, 1), (218, 376), (256, 372), (300, 366), (334, 372, 1), (360, 420, 1)], (0xffffff, LILAC, (190, 366), (190, 400)), (4, 3), width=2.4, line=0x5a4a7a)


def behind(a):
    """어깨 뒤의 바람개비, 태엽 열쇠, 도둑의 망토 깃."""
    gold = 0xe8b23e
    a.line([(54, 132), (78, 250), (96, 340)], 9, ink(0x9a6a3a), (0, 0))
    a.line([(54, 132), (78, 250), (96, 340)], 5.5, 0xb9854a, (0, 0))
    for n, c in enumerate((0xf2836a, 0xf8dc74, 0x8ad28e, 0xfff4da)):
        a.push(54, 132, 12 + 90 * n)
        m = a.form([(0, 0, 1), (-3, -47, 1), (22, -44), (35, -30, 1), (22, -14)], c, (5, 0), width=2.8)
        a.form([(0, 0, 1), (35, -30, 1), (20, -30), (6, -16)], lite(c, 0.45), None, width=2)
        a.pop()
    a.form(oval(54, 132, 7, 7), gold, (2, 2), width=2.6, raw=True)
    # 등에 꽂힌 열쇠의 손잡이
    a.line([(290, 190), (344, 170)], 13, ink(gold), (0, 0))
    a.line([(290, 190), (344, 170)], 8, gold, (0, 0))
    for y, t in ((144, -14), (196, 14)):
        a.form(oval(352, y, 23, 27, t), gold, (5, 5), 0xfff2d8, width=3, raw=True)
        a.form(oval(353, y, 10, 13, t), 0x4a3466, None, width=2.4, raw=True)
    a.form(oval(346, 170, 9, 9), 0xc98f34, (2, 2), width=2.6, raw=True)
    robe = 0x6a48b8
    for p in ([(110, 384), (60, 330), (30, 280), (12, 226, 1), (60, 236), (110, 290)], [(270, 384), (330, 330), (356, 280), (374, 226, 1), (326, 236), (280, 290)]):
        a.form(p, dark(robe), (5, 0), 0xb9f6ff, width=3)


def cloak(a):
    """브로치로 여미는 망토."""
    robe = 0x6a48b8
    a.form([(-20, 420, 1), (-20, 356, 1), (50, 344), (120, 336), (178, 350, 1), (184, 420, 1)], robe, (8, 4), 0xb9f6ff, width=3)
    a.form([(184, 420, 1), (180, 350, 1), (244, 340), (320, 350), (404, 362, 1), (404, 420, 1)], robe, (8, 4), 0xb9f6ff, width=3)
    for p in ([(70, 350), (84, 368), (82, 390)], [(128, 346), (138, 366), (134, 390)], [(244, 350), (232, 368), (236, 390)], [(312, 356), (296, 372), (298, 390)]):
        a.line(p, 2.8, ink(robe), (0.2, 0.5), 0.75)


def clasp(a):
    """브로치와 빈 유리구슬."""
    gold = GOLD
    a.form([(150, 344), (181, 338), (212, 344), (209, 366), (181, 372), (153, 366)], gold, (4, 4), 0xfff2d8, width=3)
    m = a.form(oval(181, 355, 11, 11), 0x52e8ff, (3, 3), width=2.8, raw=True)
    a.paint(a.mask(oval(177, 351, 3.4, 3.4)), 0xffffff, clip=m)
    # 빈 유리구슬
    a.glow(64, 306, 44, 44, 0xbfefff, 0.5, soft=0.8)
    m = a.mask(oval(64, 306, 31, 31))
    a.paint(m, (0xe4f8ff, 0x86a8ea, (48, 280), (82, 336)), 0.9)
    a.line(oval(64, 306, 23, 23, 0, 185, 265, 16), 6, 0xffffff, raw=True)
    a.paint(a.mask(oval(78, 320, 4, 4)), 0xffffff)
    a.edge(oval(64, 306, 31, 31), 3, 0x33406e)


def drops(a):
    """머리 사이로 보이는 귀걸이."""
    for x, y in ((117, 250), (263, 246)):
        a.line([(x, y), (x, y + 9)], 1.6, ink(GOLD), (0, 0))
        m = a.form([(x, y + 7, 1), (x + 4.6, y + 19), (x, y + 25), (x - 4.6, y + 19)], (0xe6c9ff, 0x8a62e0, (x, y + 8), (x, y + 24)), (1.5, 1), width=2, line=0x3f2a70)
        a.paint(a.mask(oval(x - 1.4, y + 17, 1.1, 2.4)), 0xffffff, clip=m)


def choker(a):
    """목걸이."""
    p = curve([(163, 318), (176, 333), (194, 339), (212, 333), (224, 318)], closed=False)
    a.line(p, 4, ink(GOLD), (0, 0), raw=True)
    a.line(p, 2, GOLD, (0, 0), raw=True)
    m = a.form([(194, 337, 1), (200, 347), (194, 355), (188, 347)], (0xe6c9ff, 0x8a62e0, (194, 338), (194, 354)), (2, 1), width=2.2, line=0x3f2a70)
    a.paint(a.mask(oval(192, 345, 1.4, 2.6)), 0xffffff, clip=m)


def ari_or(a, cool, mood):
    if cool:
        behind(a)
    head = lambda: a.push(2, 4, TILT, about=NECK)
    head()
    nape(a)
    a.pop()
    bust(a)
    choker(a)
    (cloak if cool else gown)(a)
    head()
    visage(a, cool, mood)
    drops(a)
    wisps(a)
    tresses(a)
    (silver if cool else coronet)(a)
    flower(a, 291, 158)
    flower(a, 300, 180, 8)
    a.pop()
    if cool:
        clasp(a)


def princess(_, mood):
    """무지개 머리의 아리."""
    return layer(lambda a: ari_or(a, False, mood))


def ari(_, mood):
    """옥좌의 아리. 보스들에게 준 선물을 모두 걸쳤다."""
    return layer(lambda a: ari_or(a, True, mood))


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
        eye(a, x, 276, s, (0x5a3420, 0xe8a860), mood, size=1.4, white=0xfffaf0, fold=line)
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
        eye(a, lock_x + 3, 296, s, (0x4a7a2a, 0xe2f06a), mood, size=1.5, white=0xfffaf0, fold=line)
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
        eye(a, -s * 2, 2, s, (0x8a4a12, 0xffc83f), mood, size=1.22, white=0xfffdf2, fold=None)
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
    bangs = [([(x, y + (y - 104) * 0.16) for x, y in p], w) for p, w in bangs]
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
        eye(a, x, 280, s, (0x4a3aa8, 0xa8d8ff), how, size=1.65, fold=line)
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
        eye(a, x, 280, s, (0x4f8f1e, 0xe6ff6a), "", size=1.7, slit=True, white=0xf4ffd8, fold=0x2a2140)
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
        eye(a, x, 272, s, (0x5a2a9c, 0xe0a8ff), "", size=1.65, fold=0x2a3a78)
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
FEELINGS = ["", "_happy", "_sad", "_angry"]
OTHERS = [("princess", princess, FEELINGS), ("ari", ari, FEELINGS), ("keeper", keeper, PAIR), ("shadow", shadow, MOODS[:1]), ("palang", palang, PAIR), ("toad", toad, PAIR),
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
    # 공주와 아리는 다 된 384 그림을 돌려준다.
    done = draw(art, *how)
    done.save(path, optimize=True) if done else art.save(path)


if __name__ == "__main__":
    folder, *names = sys.argv[1:]
    all_ = cast()
    assert set(names) <= set(all_), f"없는 이름: {set(names) - set(all_)}"
    with Pool() as pool:
        pool.map(make, [(Path(folder) / f"{name}.png", all_[name]) for name in names or all_], 1)
