"""화면에 쓰는 아이콘을 그려 skin.png를 만든다. 틀, 막대, 받침은 `ui.wgsl`이 그린다.

python3 skin.py <out.png>
옛 지도의 삽화처럼 펜으로 윤곽과 빗금을 긋고 바랜 물감을 얹는다. 128픽셀 칸이 8x8개다. 렌더러는 정사각형 그림만 받는다. 순서는 `ui.rs`의 `Icon`과 같아야 한다.
"""

import sys
from math import cos, pi, sin

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

CELL = 128
COLUMNS = 8
# 이만큼 크게 그린 뒤 줄인다. 도형의 자리는 -1~1로 적는다.
SIDE = CELL * 4

# 그늘, 바탕, 빛.
GOLD = ("#3a240d", "#bd8f48", "#fff0bd")
STEEL = ("#1d2028", "#717885", "#eef1f4")
IRON = ("#15141a", "#3f3e49", "#8f8d9c")
BONE = ("#4b3f33", "#c3b597", "#fbf3dc")
BLOOD = ("#25030a", "#87101a", "#f0644e")
WOOD = ("#1e120c", "#5b3a24", "#a87a4c")
VOID = ("#050407", "#121017", "#2a2632")
MOSS = ("#16240f", "#4f7a35", "#b4d886")
# 원소의 색. `forms.rs`의 `color`와 같은 계열이다.
FIRE = ("#7a1406", "#ff6a1e", "#ffe28a")
WATER = ("#0b2660", "#2f86e6", "#d2f0ff")
EARTH = ("#3a2208", "#c98a26", "#ffe08a")
GLASS = ("#070d18", "#2b4560", "#d9efff")


def rgb(code):
    return np.array([int(code[i:i + 2], 16) for i in (1, 3, 5)], float)


def grime():
    """오래되어 고르지 않은 때."""
    noise = np.random.default_rng(7)
    layers = [np.asarray(Image.fromarray(noise.random((n, n)).astype("float32")).resize((SIDE, SIDE), Image.Resampling.BICUBIC)) for n in (7, 15, 31)]
    return (0.72 + 0.5 * np.mean(layers, 0))[..., None]


GRIME = grime()
INK = "#2a180c"
PAPER = "#d8c396"
# 빗금은 왼쪽 아래로 눕고, 가장 어두운 곳에서는 반대로 한 번 더 긋는다. 손으로 그은 것처럼 조금씩 휜다.
ROWS, LINES = np.mgrid[0:SIDE, 0:SIDE]
WAVER = 5 * np.sin(ROWS / 61) + 4 * np.sin(LINES / 43)
HATCH = [np.abs(((ROWS + way * LINES + WAVER) / 25) % 1 - 0.5) * 2 for way in (1, -1)]


class Art:
    """재질마다 겹쳐 칠하고, 겹마다 가장자리를 깎아 빛을 넣는다."""

    def __init__(self):
        self.color = np.zeros((SIDE, SIDE, 3))
        self.alpha = np.zeros((SIDE, SIDE))

    def lay(self, stuff, *shapes, cut=(), bevel=0.05, rim=True):
        mask = Image.new("L", (SIDE, SIDE))
        pen = ImageDraw.Draw(mask)
        for value, group in ((255, shapes), (0, cut)):
            for shape in group:
                shape(pen, value)
        solid = np.asarray(mask, float) / 255
        # 흐린 마스크를 높이로 보고 왼쪽 위에서 비춘다.
        high = np.asarray(mask.filter(ImageFilter.GaussianBlur(SIDE * bevel)), float) / 255
        down, right = np.gradient(high * SIDE * bevel * 2.2)
        light = (right + down) * 0.72 / np.sqrt(1 + right ** 2 + down ** 2)
        slope = np.linspace(0.16, -0.2, SIDE)[:, None]
        light = np.clip(light + slope + (high - 0.8) * 0.18, -1, 1)[..., None]
        dark, body, bright = map(rgb, stuff)
        color = np.where(light < 0, body + (dark - body) * -light, body + (bright - body) * light)
        # 물감은 바랬고 종이가 비친다.
        color = (color * 0.66 + color.mean(-1, keepdims=True) * 0.34) * 0.76 + rgb(PAPER) * 0.24
        color = color * GRIME
        deep = -light[..., 0]
        pen = np.maximum(np.clip((HATCH[0] - 1.02 + deep * 1.15) * 6, 0, 1), np.clip((HATCH[1] - 1.25 + deep * 1.1) * 6, 0, 1))
        color += (rgb(INK) - color) * pen[..., None] * 0.62
        # 겹마다 가장자리에 가는 펜 선이 남는다.
        inner = np.asarray(mask.filter(ImageFilter.MinFilter(9)).filter(ImageFilter.GaussianBlur(1.5)), float) / 255
        color += (rgb(INK) - color) * (1 - inner)[..., None] * 0.8
        if rim:
            self.blend(np.asarray(mask.filter(ImageFilter.MaxFilter(11)).filter(ImageFilter.GaussianBlur(1.5)), float) / 255, rgb(INK))
        self.blend(solid, color)
        return self

    def blend(self, cover, color):
        over = cover + self.alpha * (1 - cover)
        mix = (color * cover[..., None] + self.color * (self.alpha * (1 - cover))[..., None]) / np.maximum(over, 1e-6)[..., None]
        self.color, self.alpha = np.where(over[..., None] > 0, mix, rgb(INK)), over

    def done(self):
        """투명한 곳까지 색을 채운 뒤 알파를 곱해 줄인다."""
        out = np.dstack([self.color * self.alpha[..., None], self.alpha * 255]).reshape(CELL, 4, CELL, 4, 4).mean((1, 3))
        alpha = out[..., 3:] / 255
        out[..., :3] = np.where(alpha > 0, out[..., :3] / np.maximum(alpha, 1e-6), rgb(INK))
        return Image.fromarray(np.clip(out, 0, 255).round().astype("uint8"), "RGBA")


def px(p):
    return tuple((v + 1) / 2 * SIDE for v in p)


def poly(*points):
    return lambda pen, value: pen.polygon([px(p) for p in points], fill=value)


def disc(x, y, r, high=None):
    high = high or r
    return lambda pen, value: pen.ellipse([*px((x - r, y - high)), *px((x + r, y + high))], fill=value)


def box(x, y, right, bottom):
    return poly((x, y), (right, y), (right, bottom), (x, bottom))


def stroke(points, wide):
    """끝이 둥근 굵은 선."""
    def draw(pen, value):
        pen.line([px(p) for p in points], fill=value, width=round(wide * SIDE / 2), joint="curve")
        for p in points:
            disc(*p, wide / 2)(pen, value)
    return draw


def arc(x, y, r, start, end, high=None):
    return [(x + r * cos(a * pi / 180), y + (high or r) * sin(a * pi / 180)) for a in np.linspace(start, end, 40)]


def spikes(n, out, inside, x=0, y=0, turn=-90):
    return poly(*[(x + r * cos(a), y + r * sin(a)) for i in range(n * 2) for r, a in [((out, inside)[i % 2], (turn + i * 180 / n) * pi / 180)]])


def bend(*points):
    """점들을 지나는 매끈한 윤곽."""
    p = np.array(points, float)
    out = []
    for i in range(len(p)):
        a, b, c, d = p[i - 1], p[i], p[(i + 1) % len(p)], p[(i + 2) % len(p)]
        for t in np.linspace(0, 1, 12, endpoint=False):
            out.append(tuple(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3)))
    return poly(*out)


def heart(size, x=0.0, y=0.0):
    points = [(16 * sin(a) ** 3, -(13 * cos(a) - 5 * cos(2 * a) - 2 * cos(3 * a) - cos(4 * a))) for a in np.linspace(0, 2 * pi, 80)]
    return poly(*[(x + px * size / 17, y + (py - 2) * size / 17) for px, py in points])


def drop(size, x=0.0, y=0.0):
    return bend(*[(x + a * size, y + b * size) for a, b in [(0, -1), (0.2, -0.55), (0.58, 0.1), (0.5, 0.68), (0, 0.92), (-0.5, 0.68), (-0.58, 0.1), (-0.2, -0.55)]])


def arch(wide, top, bottom):
    """위가 뾰족한 고딕 문."""
    side = [(wide * (1 - t ** 2.1), top + (1 - t) * wide * 1.25) for t in np.linspace(0, 1, 16)]
    return poly((-wide, bottom), *[(-x, y) for x, y in side], *side[::-1], (wide, bottom))


def staff(art, top):
    """대롱의 자루. 맺힌 것은 `top` 위에 온다."""
    return art.lay(WOOD, stroke([(0, top), (0, 0.9)], 0.17)).lay(GOLD, box(-0.17, top - 0.02, 0.17, top + 0.12), box(-0.13, 0.8, 0.13, 0.94))


def gear():
    teeth = [poly(*[(r * cos(a), r * sin(a)) for r, a in [(0.6, m - 0.24), (0.9, m - 0.15), (0.9, m + 0.15), (0.6, m + 0.24)]]) for m in np.arange(8) * pi / 4]
    return Art().lay(STEEL, disc(0, 0, 0.68), *teeth, cut=[disc(0, 0, 0.3)]).lay(GOLD, disc(0, 0, 0.42), cut=[disc(0, 0, 0.27)], bevel=0.02)


FLAME = [(0.05, -0.95), (0.2, -0.5), (0.5, -0.3), (0.52, -0.55), (0.68, 0.1), (0.5, 0.62), (0, 0.8), (-0.52, 0.6), (-0.68, 0.08), (-0.46, -0.4), (-0.36, -0.05), (-0.12, -0.45)]


def flame(size, y):
    return bend(*[(a * size, y + b * size) for a, b in FLAME])


ICONS = {
    "Coin": lambda: Art().lay(GOLD, disc(0, 0, 0.86)).lay(("#2a1a08", "#8a6126", "#d9ac5c"), disc(0, 0, 0.66), rim=False, bevel=0.02)
        .lay(GOLD, spikes(4, 0.52, 0.17), bevel=0.03, rim=False),
    "Key": lambda: Art().lay(GOLD, spikes(4, 0.62, 0.3, -0.5, 0, 0), disc(-0.5, 0, 0.36), box(-0.25, -0.1, 0.92, 0.1), box(0.45, 0, 0.6, 0.42), box(0.75, 0, 0.92, 0.5),
        cut=[disc(-0.5, 0, 0.19)], bevel=0.03),
    "Star": lambda: Art().lay(GOLD, spikes(4, 0.6, 0.2, turn=-45)).lay(GOLD, spikes(4, 0.96, 0.24)).lay(BLOOD, spikes(4, 0.3, 0.2), bevel=0.02),
    "Clock": lambda: Art().lay(GLASS, poly((-0.52, -0.72), (0.52, -0.72), (0.09, 0), (0.52, 0.72), (-0.52, 0.72), (-0.09, 0)))
        .lay(EARTH, poly((-0.27, -0.36), (0.27, -0.36), (0, -0.02)), poly((-0.44, 0.68), (0, 0.24), (0.44, 0.68)), rim=False, bevel=0.03)
        .lay(GOLD, box(-0.72, -0.92, 0.72, -0.7), box(-0.72, 0.7, 0.72, 0.92), bevel=0.03),
    "Flag": lambda: Art().lay(BLOOD, poly((-0.5, -0.76), (0.86, -0.7), (0.56, -0.32), (0.86, 0.12), (-0.5, 0.16)))
        .lay(GOLD, stroke([(-0.56, -0.8), (-0.56, 0.9)], 0.14), spikes(4, 0.24, 0.1, -0.56, -0.76)),
    "Foe": lambda: Art().lay(IRON, bend((-0.34, -0.46), (-0.72, -0.5), (-0.92, -0.92), (-0.98, -0.3), (-0.5, 0.02)), bend((0.34, -0.46), (0.72, -0.5), (0.92, -0.92), (0.98, -0.3), (0.5, 0.02)))
        .lay(BONE, disc(0, -0.12, 0.6, 0.56), box(-0.32, 0.2, 0.32, 0.8), bevel=0.06)
        .lay(VOID, disc(-0.26, -0.04, 0.19), disc(0.26, -0.04, 0.19), poly((0, 0.14), (0.1, 0.36), (-0.1, 0.36)), box(-0.13, 0.55, -0.07, 0.84), box(0.07, 0.55, 0.13, 0.84), rim=False)
        .lay(FIRE, disc(-0.26, -0.02, 0.08), disc(0.26, -0.02, 0.08), rim=False, bevel=0.02),
    "Berry": lambda: Art().lay(BLOOD, bend((0, -0.42), (0.55, -0.52), (0.78, 0), (0.42, 0.66), (0, 0.9), (-0.42, 0.66), (-0.78, 0), (-0.55, -0.52)), bevel=0.1)
        .lay(EARTH, *[disc(x, y, 0.055, 0.08) for x, y in [(-0.4, -0.1), (0, 0.02), (0.4, -0.1), (-0.22, 0.32), (0.22, 0.32), (0, 0.62)]], rim=False, bevel=0.01)
        .lay(MOSS, spikes(5, 0.56, 0.17, 0, -0.48), stroke([(0, -0.5), (0.1, -0.9)], 0.11)),
    "Power": lambda: Art().lay(STEEL, poly((0.94, -0.94), (0.84, -0.54), (-0.28, 0.5), (-0.5, 0.28), (0.54, -0.84)), bevel=0.035)
        .lay(WOOD, stroke([(-0.42, 0.42), (-0.78, 0.78)], 0.17)).lay(GOLD, stroke([(-0.72, 0.06), (-0.06, 0.72)], 0.17), disc(-0.82, 0.82, 0.16), bevel=0.03),
    "Vigor": lambda: Art().lay(GOLD, poly((-0.09, 0.1), (0.09, 0.1), (0.14, 0.66), (-0.14, 0.66)), disc(0, 0.34, 0.17, 0.12), bend((-0.52, 0.92), (-0.46, 0.76), (0, 0.6), (0.46, 0.76), (0.52, 0.92)), bevel=0.03)
        .lay(GOLD, bend((-0.68, -0.72), (0.68, -0.72), (0.62, -0.1), (0.3, 0.2), (0, 0.26), (-0.3, 0.2), (-0.62, -0.1)), bevel=0.09).lay(BLOOD, disc(0, -0.68, 0.56, 0.17), rim=False, bevel=0.03)
        .lay(BLOOD, spikes(4, 0.24, 0.12, 0, -0.18), rim=False, bevel=0.02),
    "Breath": lambda: Art().lay(BONE, stroke([(-0.9, -0.12), (0.35, -0.12)] + arc(0.35, -0.42, 0.3, 90, -150), 0.17), stroke([(-0.9, 0.2), (0.5, 0.2)] + arc(0.5, 0.48, 0.28, -90, 140), 0.17),
        stroke([(-0.62, -0.44), (-0.2, -0.44)] + arc(-0.2, -0.64, 0.2, 90, -120), 0.13), bevel=0.025),
    "Home": lambda: Art().lay(IRON, box(-0.4, -0.24, 0.4, 0.92), poly((-0.62, 0.94), (-0.42, 0.5), (0.42, 0.5), (0.62, 0.94)), bevel=0.06)
        .lay(STEEL, box(-0.52, -0.42, 0.52, -0.16), *[box(x, -0.56, x + 0.2, -0.38) for x in (-0.52, -0.1, 0.32)], bevel=0.03).lay(GLASS, poly((-0.5, -0.5), (0, -0.98), (0.5, -0.5)), bevel=0.06)
        .lay(VOID, box(-0.06, -0.04, 0.06, 0.22), arch(0.15, 0.5, 0.94), rim=False),
    "Door": lambda: Art().lay(STEEL, arch(0.7, -0.96, 0.92), bevel=0.04).lay(WOOD, arch(0.5, -0.66, 0.92), rim=False, bevel=0.06)
        .lay(IRON, box(-0.5, -0.02, 0.5, 0.1), box(-0.5, 0.54, 0.5, 0.66), box(-0.03, -0.6, 0.03, 0.92), rim=False, bevel=0.02).lay(GOLD, disc(0.2, 0.32, 0.12), cut=[disc(0.2, 0.32, 0.05)], bevel=0.02),
    "WandPlain": lambda: Art().lay(WOOD, stroke([(0, 0.4), (0, 0.9)], 0.2)).lay(GOLD, disc(0, -0.22, 0.72), box(-0.2, 0.42, 0.2, 0.58)).lay(GLASS, disc(0, -0.22, 0.5), rim=False, bevel=0.14)
        .lay(("#8fb4cc", "#dfeaf2", "#ffffff"), stroke(arc(0, -0.22, 0.34, 170, 260), 0.12), rim=False, bevel=0.02),
    "WandFan": lambda: Art().lay(GOLD, stroke([(0, 0.5), (-0.6, -0.1)], 0.13), stroke([(0, 0.5), (0.6, -0.1)], 0.13), stroke([(0, 0.9), (0, -0.4)], 0.15))
        .lay(GOLD, disc(-0.62, -0.18, 0.33), disc(0.62, -0.18, 0.33), disc(0, -0.58, 0.36)).lay(GLASS, disc(-0.62, -0.18, 0.23), disc(0.62, -0.18, 0.23), disc(0, -0.58, 0.26), rim=False, bevel=0.07),
    "WandEarth": lambda: staff(Art(), 0.42).lay(IRON, poly((-0.52, 0.42), (-0.78, 0.02), (-0.5, -0.36), (-0.24, 0.1)), poly((0.52, 0.42), (0.78, 0.02), (0.56, -0.28), (0.24, 0.1)), bevel=0.04)
        .lay(EARTH, poly((0, -0.96), (0.36, -0.42), (0.26, 0.36), (0, 0.52), (-0.26, 0.36), (-0.36, -0.42)), bevel=0.07).lay(("#5b3a10", "#e0b458", "#fff0bd"), poly((0, -0.8), (0.06, -0.3), (0, 0.4), (-0.18, 0.28), (-0.26, -0.38)), rim=False, bevel=0.02),
    "WandHopper": lambda: staff(Art(), 0.5).lay(STEEL, *[poly((side * 0.1, 0.0), (side * 0.36, -0.72), (side * 0.96, -0.86), (side * 0.78, -0.42), (side * 0.98, -0.1), (side * 0.66, -0.04), (side * 0.7, 0.34), (side * 0.3, 0.3)) for side in (-1, 1)], bevel=0.04)
        .lay(GOLD, disc(0, 0.1, 0.4)).lay(GLASS, disc(0, 0.1, 0.27), rim=False, bevel=0.08),
    "WandStar": lambda: Art().lay(IRON, stroke([(0, 0.2), (0, 0.9)], 0.16)).lay(GOLD, spikes(4, 0.5, 0.2, 0, -0.16, -45)).lay(STEEL, spikes(4, 0.82, 0.2, 0, -0.16)).lay(WATER, spikes(4, 0.27, 0.17, 0, -0.16), bevel=0.03),
    "WandWind": lambda: Art().lay(("#12342e", "#6fae9b", "#e6fff6"), *[poly(*[(r * cos(a), r * sin(a)) for a, r in [(turn + t * 2.1, 0.2 + 0.72 * t ** 0.7) for t in np.linspace(0, 1, 24)]],
        *[(r * cos(a), r * sin(a)) for a, r in [(turn + 0.75 + t * 1.35, 0.12 + 0.8 * t) for t in np.linspace(1, 0, 24)]]) for turn in (0.3, 0.3 + 2 * pi / 3, 0.3 + 4 * pi / 3)], bevel=0.04),
    "WandFire": lambda: Art().lay(FIRE, flame(0.98, 0.02), bevel=0.12).lay(("#d8480c", "#ffb63a", "#fff6cf"), flame(0.56, 0.28), rim=False, bevel=0.09),
    "WandWater": lambda: Art().lay(WATER, drop(0.96), bevel=0.12).lay(("#5aa8f0", "#bfe4ff", "#ffffff"), bend((-0.3, 0.1), (-0.2, 0.42), (0, 0.6), (-0.26, 0.52), (-0.4, 0.3)), rim=False, bevel=0.02),
    "Gear": gear,
    "Sound": lambda: Art().lay(GOLD, bend((0, -0.8), (0.4, -0.6), (0.5, 0.1), (0.8, 0.5), (0, 0.56), (-0.8, 0.5), (-0.5, 0.1), (-0.4, -0.6)), disc(0, -0.8, 0.14), bevel=0.06).lay(IRON, disc(0, 0.68, 0.2)),
    "Screen": lambda: Art().lay(GOLD, arch(0.66, -0.98, 0.72), box(-0.78, 0.66, 0.78, 0.92), bevel=0.04).lay(GLASS, arch(0.46, -0.66, 0.6), rim=False, bevel=0.12)
        .lay(("#7f9db8", "#a9c4d8", "#ffffff"), poly((-0.3, 0.3), (0.2, -0.36), (0.32, -0.26), (-0.2, 0.44)), rim=False, bevel=0.02),
    "Exit": lambda: Art().lay(STEEL, arch(0.7, -0.96, 0.92), bevel=0.04).lay(VOID, arch(0.5, -0.66, 0.92), rim=False).lay(GOLD, poly((-0.3, 0.06), (0.3, 0.06), (0.3, -0.24), (0.92, 0.24), (0.3, 0.72), (0.3, 0.42), (-0.3, 0.42)), bevel=0.04),
    "Horn": lambda: Art().lay(BONE, bend((-0.92, -0.52), (-0.6, -0.1), (0, 0.16), (0.5, -0.1), (0.62, -0.66), (0.96, -0.5), (0.9, 0.2), (0.3, 0.68), (-0.4, 0.46), (-0.86, -0.1)), bevel=0.08)
        .lay(GOLD, poly((0.5, -0.72), (0.98, -0.62), (0.96, -0.36), (0.5, -0.46)), poly((-0.2, 0.08), (0, 0.14), (-0.08, 0.62), (-0.3, 0.54)), bevel=0.03),
    "Eye": lambda: Art().lay(GOLD, bend((-0.96, 0), (-0.5, -0.46), (0, -0.62), (0.5, -0.46), (0.96, 0), (0.5, 0.46), (0, 0.62), (-0.5, 0.46)))
        .lay(BONE, bend((-0.76, 0), (-0.4, -0.32), (0, -0.44), (0.4, -0.32), (0.76, 0), (0.4, 0.32), (0, 0.44), (-0.4, 0.32)), rim=False).lay(BLOOD, disc(0, 0, 0.36), rim=False).lay(VOID, disc(0, 0, 0.13, 0.28), rim=False, bevel=0.02),
    "Lens": lambda: Art().lay(WOOD, stroke([(0.3, 0.3), (0.82, 0.82)], 0.24)).lay(GOLD, stroke([(0.24, 0.24), (0.4, 0.4)], 0.26), bevel=0.03)
        .lay(GOLD, disc(-0.2, -0.2, 0.68), bevel=0.03).lay(GLASS, disc(-0.2, -0.2, 0.52), rim=False, bevel=0.14)
        .lay(("#7f9db8", "#a9c4d8", "#ffffff"), stroke(arc(-0.2, -0.2, 0.36, 175, 265), 0.1), rim=False, bevel=0.02),
    "Boots": lambda: Art().lay(STEEL, *[stroke([(x, y), (x + 0.26, y + 0.1)], 0.08) for x in (-0.5, 0.2) for y in (0.56, 0.72)], bevel=0.02)
        .lay(WOOD, bend((-0.52, -0.86), (0.12, -0.86), (0.14, -0.2), (0.32, 0.04), (0.8, 0.14), (0.88, 0.46), (0.5, 0.52), (-0.5, 0.5), (-0.56, 0)), bevel=0.08)
        .lay(IRON, box(-0.6, 0.44, 0.88, 0.58), box(-0.6, 0.82, 0.78, 0.93), bevel=0.03).lay(GOLD, box(-0.58, -0.9, 0.18, -0.66), box(-0.54, -0.12, 0.2, 0.0), bevel=0.03),
    "Basket": lambda: Art().lay(WOOD, stroke(arc(0, 0.02, 0.62, 180, 360, 0.86), 0.12), bevel=0.03)
        .lay(BLOOD, disc(-0.36, -0.02, 0.26), disc(0.34, -0.04, 0.27), bevel=0.07).lay(MOSS, disc(0, -0.1, 0.28), bevel=0.07)
        .lay(EARTH, poly((-0.86, 0.06), (0.86, 0.06), (0.62, 0.88), (-0.62, 0.88)), bevel=0.07)
        .lay(WOOD, *[stroke([(x, 0.2), (x * 0.76, 0.84)], 0.05) for x in (-0.6, -0.3, 0, 0.3, 0.6)], *[stroke([(-0.78 + n * 0.07, 0.34 + n * 0.22), (0.78 - n * 0.07, 0.34 + n * 0.22)], 0.05) for n in range(3)], rim=False, bevel=0.01)
        .lay(WOOD, box(-0.92, 0.0, 0.92, 0.17), bevel=0.03),
}


def main(out):
    skin = Image.new("RGBA", (CELL * COLUMNS, CELL * COLUMNS))
    for i, art in enumerate(ICONS.values()):
        skin.paste(art().done(), (i % COLUMNS * CELL, i // COLUMNS * CELL))
    skin.save(out, optimize=True)


if __name__ == "__main__":
    main(sys.argv[1])
