"""지형 텍스처를 만든다. python3 game/assets/textures.py game/assets/textures

모두 이어 붙여도 이음매가 없다. 풀과 나무는 게임이 색을 곱하므로 밝은 회색이다.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

SIZE = 1024
rng = np.random.default_rng(7)


def noise(cells, octaves=4):
    """이음매 없는 0~1 잡음."""
    total, weight = np.zeros((SIZE, SIZE)), 0
    for o in range(octaves):
        n = cells * 2**o
        grid = np.pad(rng.random((n, n)), (0, 1), mode="wrap")
        t = np.arange(SIZE) * n / SIZE
        i, f = t.astype(int), t % 1
        f = f * f * (3 - 2 * f)
        top = grid[i][:, i] * (1 - f) + grid[i][:, i + 1] * f
        low = grid[i + 1][:, i] * (1 - f) + grid[i + 1][:, i + 1] * f
        total += (top * (1 - f[:, None]) + low * f[:, None]) / 2**o
        weight += 1 / 2**o
    return total / weight


def cells(columns, rows, jitter):
    """이음매 없는 보로노이. 가장자리까지의 거리와 칸 번호."""
    gx, gy = np.meshgrid(np.arange(columns), np.arange(rows))
    x = (gx + 0.5 + (gy % 2) * 0.5 + rng.uniform(-jitter, jitter, gx.shape)) / columns
    y = (gy + 0.5 + rng.uniform(-jitter, jitter, gx.shape)) / rows
    u = np.arange(SIZE) / SIZE
    first, second = np.full((SIZE, SIZE), 9.0), np.full((SIZE, SIZE), 9.0)
    owner = np.zeros((SIZE, SIZE), int)
    for k, (px, py) in enumerate(zip(x.ravel(), y.ravel())):
        dx = np.abs((u - px + 0.5) % 1 - 0.5) * columns
        dy = np.abs((u - py + 0.5) % 1 - 0.5) * rows
        d = np.maximum(dx[None, :], dy[:, None]) * 0.65 + np.hypot(dx[None, :], dy[:, None]) * 0.35
        closer = d < first
        second = np.where(closer, first, np.minimum(second, d))
        owner = np.where(closer, k, owner)
        first = np.minimum(first, d)
    return second - first, owner


def color(a, b, t):
    t = np.clip(t, 0, 1)[..., None]
    return np.array(a) * (1 - t) + np.array(b) * t


def save(name, pixels):
    image = Image.fromarray(np.clip(pixels, 0, 255).astype(np.uint8))
    image.save(Path(sys.argv[1]) / f"{name}.jpg", quality=90)


def grass():
    base = color((196, 206, 176), (226, 232, 204), noise(5) * 1.8 - 0.4)
    image = Image.fromarray(base.astype(np.uint8))
    draw = ImageDraw.Draw(image)
    for _ in range(5200):
        x, y = rng.uniform(0, SIZE, 2)
        tall, lean = rng.uniform(16, 38), rng.uniform(-9, 9)
        light = rng.uniform(-26, 30)
        tone = tuple(int(np.clip(c + light, 0, 255)) for c in (212, 222, 188))
        for ox in (-SIZE, 0, SIZE):
            for oy in (-SIZE, 0, SIZE):
                a, b = x + ox, y + oy
                if -40 < a < SIZE + 40 and -40 < b < SIZE + 40:
                    draw.polygon([(a - 3, b), (a + 3, b), (a + lean, b - tall)], fill=tone)
    save("grass", np.asarray(image, float))


def stones(name, columns, rows, jitter, dark, light, gap):
    edge, owner = cells(columns, rows, jitter)
    tone = rng.random(columns * rows)[owner]
    wear = noise(10)
    face = color(dark, light, 0.25 + tone * 0.5 + (wear - 0.5) * 0.6)
    # 돌 윗모서리는 밝고 틈은 어둡다.
    rise = np.clip(edge / 0.22, 0, 1)
    slope = np.roll(rise, 5, 0) - np.roll(rise, -5, 0)
    face = face * (0.86 + 0.14 * rise[..., None]) - slope[..., None] * 42
    seam = np.clip((edge - 0.035 - 0.03 * wear) / 0.05, 0, 1)[..., None]
    save(name, np.array(gap) * (1 - seam) + face * seam)


def wood():
    planks = 6
    v = np.arange(SIZE) * planks / SIZE
    row = v.astype(int)
    tone = rng.uniform(-14, 14, planks)[row][:, None]
    grain = noise(4, 3)
    u = np.arange(SIZE) / SIZE
    lines = np.sin((np.repeat(v[:, None], SIZE, 1) * 6 + grain * 5 + row[:, None] * 1.7) * 2 * np.pi)
    shade = 208 + tone + lines * 9 + (noise(24, 2) - 0.5) * 26
    side = np.minimum(v % 1, 1 - v % 1)[:, None]
    joint = np.abs((u[None, :] - (row[:, None] * 0.37 % 1) + 0.5) % 1 - 0.5)
    shade = shade * (0.42 + 0.58 * np.clip(np.minimum(side / 0.05, joint / 0.005), 0, 1))
    save("wood", shade[..., None] * np.array([1.0, 0.95, 0.88]))


def paint():
    """단색 부품에 입히는 붓질. 캐릭터 텍스처처럼 얼룩과 굵은 획이 있다."""
    base = 205 + (noise(4) - 0.5) * 95
    image = Image.fromarray(np.clip(base, 0, 255).astype(np.uint8))
    under = np.asarray(image, float)
    draw = ImageDraw.Draw(image)
    for _ in range(2600):
        x, y = rng.uniform(0, SIZE, 2)
        long, wide, angle = rng.uniform(30, 95), rng.uniform(5, 15), rng.normal(0.9, 0.45)
        dx, dy = np.cos(angle) * long / 2, np.sin(angle) * long / 2
        nx, ny = -np.sin(angle) * wide / 2, np.cos(angle) * wide / 2
        tone = int(np.clip(under[int(y), int(x)] + rng.normal(0, 17), 110, 255))
        for ox in (-SIZE, 0, SIZE):
            for oy in (-SIZE, 0, SIZE):
                a, b = x + ox, y + oy
                if -60 < a < SIZE + 60 and -60 < b < SIZE + 60:
                    draw.polygon([(a - dx, b - dy), (a + nx, b + ny), (a + dx, b + dy), (a - nx, b - ny)], fill=tone)
    soft = np.pad(np.asarray(image), 8, mode="wrap")
    soft = np.asarray(Image.fromarray(soft).filter(ImageFilter.GaussianBlur(1.2)), float)[8:-8, 8:-8]
    save("paint", np.repeat(soft[..., None], 3, 2))


Path(sys.argv[1]).mkdir(parents=True, exist_ok=True)
grass()
stones("cliff", 5, 7, 0.36, (112, 74, 54), (178, 126, 88), (66, 44, 38))
stones("stone", 6, 8, 0.16, (142, 138, 146), (206, 200, 196), (88, 82, 94))
wood()
paint()
