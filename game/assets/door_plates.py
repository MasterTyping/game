"""`door.py`가 그린 성문을 게임이 읽는 그림으로 바꾸고, 가는 곳마다 다른 문장을 새긴다.

python3 game/assets/door_plates.py <door.py의 폴더> game/assets/door

빛마다 문짝과 문틀의 왼쪽, 오른쪽을 한 장씩 쓴다. `*_form.png`는 빨강이 깊이(0이면 뚫린 곳), 초록이 문장의 빛이다.
`crests.png`는 `Place` 여덟의 문장을 가로 넷, 세로 둘로 놓고, 새긴 가장자리까지의 거리를 담는다. 0.5보다 밝으면 안쪽이다.
"""

import sys
from math import cos, pi, sin
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt

source, out = map(Path, sys.argv[1:])
out.mkdir(exist_ok=True)
SIDE, FORM = 1536, 1024


def read(name):
    return Image.open(source / f"{name}.png").convert("RGBA")


def halves(picture):
    w, h = picture.size
    return {"left": picture.crop((0, 0, w // 2, h)), "right": picture.crop((w - w // 2, 0, w, h))}


for light in ("moon", "torch", "crest"):
    parts = {"leaf": read(f"leaf_{light}"), **halves(read(f"frame_{light}"))}
    depth = {"leaf": read("leaf_depth"), **halves(read("frame_depth"))}
    for name, picture in parts.items():
        a = np.asarray(picture, float) / 255
        flat = Image.fromarray((a[..., :3] * a[..., 3:] * 255).round().astype(np.uint8))
        if light != "crest":
            flat.resize((SIDE, SIDE), Image.LANCZOS).save(out / f"{name}_{light}.jpg", quality=88)
            continue
        d = np.asarray(depth[name], float) / 255
        form = [Image.fromarray(np.where(d[..., 3] > 0.5, d[..., 0] * 255, 0).round().astype(np.uint8)).resize((FORM, FORM), Image.BILINEAR),
                flat.convert("L").resize((FORM, FORM), Image.LANCZOS)]
        Image.merge("RGB", [*form, Image.new("L", (FORM, FORM))]).save(out / f"{name}_form.png", optimize=True)

# ---- 문장 ----
BIG, TILE = 1024, 256


class Crest:
    """가운데가 (0, 0)이고 위가 +y인 반지름 1의 둥근 판"""

    def __init__(self):
        self.image = Image.new("L", (BIG, BIG))
        self.pen = ImageDraw.Draw(self.image)

    def at(self, points):
        return [((x * 0.94 + 1) * BIG / 2, (1 - y * 0.94) * BIG / 2) for x, y in points]

    def fill(self, points, ink=255):
        self.pen.polygon(self.at(points), fill=ink)

    def disc(self, x, y, r, ink=255):
        self.fill([(x + r * cos(a), y + r * sin(a)) for a in np.linspace(0, 2 * pi, 60)], ink)

    def line(self, points, wide, end=None, ink=255):
        """굵기가 `wide`에서 `end`로 바뀌는 붓질"""
        n = 160
        points = np.asarray(points, float)
        long = np.r_[0, np.cumsum(np.hypot(*np.diff(points, axis=0).T))]
        for t in np.linspace(0, 1, n):
            x, y = (np.interp(t * long[-1], long, points[:, i]) for i in (0, 1))
            self.disc(x, y, (wide + ((end if end is not None else wide) - wide) * t) / 2, ink)

    def arc(self, x, y, r, a, b, wide, end=None, ink=255, shrink=0.0):
        t = np.linspace(0, 1, 90)
        q = r * (1 - shrink * t)
        turn = np.radians(a + (b - a) * t)
        self.line(np.c_[x + q * np.cos(turn), y + q * np.sin(turn)], wide, end, ink)


def bezier(*p):
    t = np.linspace(0, 1, 40)[:, None]
    a, b, c, d = map(np.array, p)
    return (1 - t) ** 3 * a + 3 * (1 - t) ** 2 * t * b + 3 * (1 - t) * t**2 * c + t**3 * d


def flame(c, x, y, s, ink=255):
    left = np.r_[bezier((0, -0.62), (-0.62, -0.6), (-0.62, 0.0), (-0.30, 0.26)), bezier((-0.30, 0.26), (-0.28, 0.02), (-0.10, 0.0), (-0.12, 0.30)), bezier((-0.12, 0.30), (-0.10, 0.62), (0.10, 0.72), (0.06, 1.0))]
    right = np.r_[bezier((0.06, 1.0), (0.42, 0.62), (0.18, 0.40), (0.36, 0.22)), bezier((0.36, 0.22), (0.42, 0.34), (0.38, 0.42), (0.40, 0.5)), bezier((0.40, 0.5), (0.72, 0.1), (0.62, -0.6), (0, -0.62))]
    c.fill([(x + p[0] * s, y + p[1] * s) for p in np.r_[left, right]], ink)


def drop(c, x, y, s, ink=255):
    c.fill([(x + p[0] * s, y + p[1] * s) for p in np.r_[bezier((0, 1), (-0.12, 0.5), (-0.6, 0.2), (-0.6, -0.25)), bezier((-0.6, -0.25), (-0.6, -0.8), (0.6, -0.8), (0.6, -0.25)), bezier((0.6, -0.25), (0.6, 0.2), (0.12, 0.5), (0, 1))]], ink)


def leaf(c, x, y, s, turn, ink=255):
    a = np.radians(turn)
    for part, k in ((np.r_[bezier((-1, 0), (-0.4, 0.62), (0.4, 0.5), (1, 0)), bezier((1, 0), (0.4, -0.5), (-0.4, -0.62), (-1, 0))], ink), (np.array([(-1.0, 0.035), (0.6, 0.02), (0.6, -0.02), (-1.0, -0.035)]), 255 - ink)):
        c.fill([(x + s * (p[0] * cos(a) - p[1] * sin(a)), y + s * (p[0] * sin(a) + p[1] * cos(a))) for p in part], k)


def star(c, x, y, r, ink=255):
    c.fill([(x + r * (1 if i % 2 == 0 else 0.26) * cos(i * pi / 4), y + r * (1 if i % 2 == 0 else 0.26) * sin(i * pi / 4)) for i in range(8)], ink)


def hub(c):
    c.disc(0.02, 0.34, 0.56)
    c.disc(0.24, 0.46, 0.50, 0)
    for x, w, h in ((-0.42, 0.20, 0.10), (0.42, 0.20, 0.0), (0.0, 0.26, 0.34)):
        c.fill([(x - w / 2 - 0.05, -0.66), (x + w / 2 + 0.05, -0.66), (x + w / 2 + 0.05, h), (x - w / 2 - 0.05, h)], 0)
        c.fill([(x - w / 2, -0.62), (x + w / 2, -0.62), (x + w / 2, h - 0.04), (x - w / 2, h - 0.04)])
        c.fill([(x - w / 2 - 0.07, h), (x + w / 2 + 0.07, h), (x, h + 0.42)])
        c.fill([(x - 0.035, h - 0.32), (x + 0.035, h - 0.32), (x + 0.035, h - 0.18), (x, h - 0.12), (x - 0.035, h - 0.18)], 0)
    c.fill([(-0.62, -0.72), (0.62, -0.72), (0.62, -0.30), (-0.62, -0.30)])
    for x in (-0.24, 0.24):
        c.fill([(x - 0.06, -0.26), (x + 0.06, -0.26), (x + 0.06, -0.20), (x - 0.06, -0.20)])
    c.fill([(-0.12, -0.72), (0.12, -0.72), (0.12, -0.52), (0, -0.40), (-0.12, -0.52)], 0)
    star(c, -0.62, 0.62, 0.15)
    star(c, 0.60, 0.70, 0.12)


def garden(c):
    for x, y, r, w in ((-0.02, 0.36, 0.34, 0.15), (0.34, -0.08, 0.27, 0.13), (-0.02, -0.52, 0.21, 0.11)):
        c.line([(-0.82 + abs(y) * 0.25, y - r), (x, y - r)], 0.03, w)
        c.arc(x, y, r, -90, 210, w, 0.05, shrink=0.52)
    leaf(c, -0.56, 0.42, 0.22, 35)
    leaf(c, 0.66, 0.52, 0.18, -40)
    leaf(c, 0.52, -0.66, 0.20, 20)


def clock(c):
    ring = [(r * cos(a), r * sin(a)) for i in range(12) for r, a in ((0.76, (i - 0.30) * pi / 6), (0.96, (i - 0.20) * pi / 6), (0.96, (i + 0.20) * pi / 6), (0.76, (i + 0.30) * pi / 6))]
    c.fill(ring)
    c.disc(0, 0, 0.62, 0)
    flame(c, 0, -0.10, 0.52)
    flame(c, 0.0, -0.22, 0.24, 0)
    for i in range(12):
        a = i * pi / 6 + pi / 12
        c.disc(0.70 * cos(a), 0.70 * sin(a), 0.035, 0)


def crystal(c):
    drop(c, 0, 0.18, 0.66)
    c.fill([(0, 0.58), (-0.22, 0.10), (0, -0.16), (0.22, 0.10)], 0)
    c.fill([(0, 0.44), (-0.12, 0.12), (0, -0.02), (0.12, 0.12)])
    for y, w in ((-0.46, 0.10), (-0.68, 0.08)):
        x = np.linspace(-0.80, 0.80, 80) * (1 - (abs(y) - 0.46) * 1.1)
        c.line(np.c_[x, y + 0.07 * np.sin(x * 11)], w + 0.10, ink=0)
        c.line(np.c_[x, y + 0.07 * np.sin(x * 11)], w)


def heart(c):
    for a in range(4):
        c.disc(0.50 * cos(a * pi / 2), 0.50 * sin(a * pi / 2), 0.43)
    for a in range(4):
        c.disc(0.50 * cos(a * pi / 2), 0.50 * sin(a * pi / 2), 0.36, 0)
    flame(c, 0, 0.44, 0.28)
    drop(c, 0, -0.54, 0.28)
    c.arc(-0.47, 0.02, 0.17, -90, 210, 0.08, 0.03, shrink=0.55)
    c.line([(-0.76, -0.15), (-0.47, -0.15)], 0.02, 0.08)
    c.fill([(0.24, -0.18), (0.44, 0.20), (0.54, 0.02), (0.62, 0.12), (0.76, -0.18)])
    c.disc(0, 0, 0.17, 0)
    star(c, 0, 0, 0.26)


def rooms(c):
    for a in range(5):
        t = a * 2 * pi / 5 + pi / 2
        c.disc(0.30 * cos(t), 0.26 + 0.30 * sin(t), 0.235)
    for a in range(5):
        t = a * 2 * pi / 5 + pi / 2
        c.line([(0.12 * cos(t + pi / 5), 0.26 + 0.12 * sin(t + pi / 5)), (0.5 * cos(t + pi / 5), 0.26 + 0.5 * sin(t + pi / 5))], 0.035, ink=0)
    c.disc(0, 0.26, 0.15, 0)
    c.disc(0, 0.26, 0.10)
    for i, w in enumerate((0.42, 0.62, 0.80)):
        y = -0.40 - i * 0.17
        c.fill([(-w, y), (w, y), (w, y + 0.11), (-w, y + 0.11)] if i < 2 else [(-w * 0.8, y), (w * 0.8, y), (w * 0.8, y + 0.11), (-w * 0.8, y + 0.11)])


def shop(c):
    c.arc(0, 0.72, 0.13, 0, 360, 0.07)
    c.fill([(-0.10, 0.56), (0.10, 0.56), (0.42, 0.30), (-0.42, 0.30)])
    c.fill([(-0.34, 0.24), (0.34, 0.24), (0.40, -0.48), (-0.40, -0.48)])
    c.fill([(-0.25, 0.16), (0.25, 0.16), (0.30, -0.40), (-0.30, -0.40)], 0)
    c.fill([(-0.46, -0.52), (0.46, -0.52), (0.40, -0.68), (-0.40, -0.68)])
    flame(c, 0, -0.18, 0.24)
    for s in (-1, 1):
        for a in (-24, 6, 36):
            t = np.radians(a)
            c.line([(s * 0.56 * cos(t), 0.0 + 0.56 * sin(t)), (s * 0.84 * cos(t), 0.0 + 0.84 * sin(t))], 0.06, 0.02)


def throne(c):
    for r in (0.86, 0.68, 0.50):
        c.arc(0, -0.06, r, 8, 172, 0.10)
    c.fill([(-0.46, -0.10), (-0.24, -0.34), (0.0, 0.10), (0.24, -0.34), (0.46, -0.10), (0.38, -0.60), (-0.38, -0.60)])
    c.fill([(-0.38, -0.66), (0.38, -0.66), (0.38, -0.76), (-0.38, -0.76)])
    for x, y in ((-0.46, -0.04), (0, 0.18), (0.46, -0.04)):
        c.disc(x, y, 0.07)
    c.disc(0, -0.44, 0.07, 0)


sheet = Image.new("L", (TILE * 4, TILE * 2))
# `door.rs`의 `crest`와 차례가 같아야 한다.
for n, draw in enumerate((hub, garden, clock, crystal, heart, rooms, shop, throne)):
    c = Crest()
    draw(c)
    inside = np.asarray(c.image) > 127
    far = distance_transform_edt(inside) - distance_transform_edt(~inside)
    # 반지름의 1/8까지 담는다.
    tile = Image.fromarray((np.clip(far / (BIG / 2) * 8, -1, 1) * 127 + 128).round().astype(np.uint8)).resize((TILE, TILE), Image.BOX)
    sheet.paste(tile, (n % 4 * TILE, n // 4 * TILE))
sheet.save(out / "crests.png", optimize=True)
