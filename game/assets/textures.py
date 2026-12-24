"""지형 텍스처를 만든다. python3 game/assets/textures.py game/assets/textures

모두 이어 붙여도 이음매가 없다. 풀과 나무는 게임이 색을 곱하므로 밝은 회색이다.
`*_relief`는 색이 아니다. 빨강과 초록은 가로세로의 기울기, 파랑은 돌이나 널빤지마다 다른 번호다.
지금 게임은 풀, 절벽, 돌, 나무, 벽돌을 사진으로 만든 것(`photo.py`)으로 쓴다. 사진의 파랑은 높이다. 이 스크립트를 같은 폴더에 돌리면 그것을 덮어쓴다.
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


def relief(name, height, mark, meters):
    """`height`는 높이(m), `meters`는 그림 한 변이 덮는 길이. 셰이더의 크기와 같아야 한다."""
    step = 2 * meters / SIZE
    across = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) / step
    down = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) / step
    data = np.clip(np.stack([across / 2 + 0.5, down / 2 + 0.5, mark], -1), 0, 1)
    # GPU가 sRGB로 풀어 읽으므로 미리 되돌려 둔다.
    coded = np.where(data < 0.0031308, data * 12.92, 1.055 * data ** (1 / 2.4) - 0.055)
    image = Image.fromarray((coded * 255 + 0.5).astype(np.uint8))
    image.save(Path(sys.argv[1]) / f"{name}_relief.jpg", quality=88, subsampling=0)


def soften(field, radius):
    """이음매를 지키며 흐린다."""
    pad = int(radius * 3) + 1
    wide = Image.fromarray(np.pad(field, pad, mode="wrap").astype(np.float32))
    # 실수 그림은 GaussianBlur가 받지 않는다.
    kernel = np.exp(-np.arange(-pad, pad + 1) ** 2 / (2 * radius**2))
    kernel /= kernel.sum()
    data = np.asarray(wide)
    for axis in (0, 1):
        data = np.apply_along_axis(np.convolve, axis, data, kernel, "same")
    return data[pad:-pad, pad:-pad]


def grass():
    clump = noise(7, 3)
    base = color((176, 192, 150), (222, 228, 194), clump * 1.8 - 0.4)
    image = Image.fromarray(base.astype(np.uint8))
    height = Image.fromarray((clump * 90).astype(np.uint8))
    draw, rise = ImageDraw.Draw(image), ImageDraw.Draw(height)
    # 포기마다 모여 나고 같은 쪽으로 눕는다. 아래쪽 잎이 위쪽 포기를 덮는다.
    for y in np.sort(rng.uniform(0, SIZE, 2600)):
        x = rng.uniform(0, SIZE)
        lush = clump[int(y), int(x)]
        lean, light = rng.uniform(-16, 16), rng.uniform(-24, 16) + (lush - 0.5) * 60
        warm = rng.uniform(-1, 1)
        for blade in range(rng.integers(3, 7)):
            bx, by = x + rng.uniform(-11, 11), y + rng.uniform(-5, 5)
            tall, bent = rng.uniform(16, 40), lean + rng.uniform(-9, 9)
            glow = light + blade * 5
            low = tuple(int(np.clip(c + glow - 8, 0, 255)) for c in (198 + warm * 10, 210, 172 - warm * 14))
            tip = tuple(int(np.clip(c + glow + 16, 0, 255)) for c in (214 + warm * 12, 222, 180 - warm * 16))
            up = int(np.clip(90 + lush * 60 + blade * 14, 0, 255))
            for ox in (-SIZE, 0, SIZE):
                for oy in (-SIZE, 0, SIZE):
                    a, b = bx + ox, by + oy
                    if -60 < a < SIZE + 60 and -60 < b < SIZE + 60:
                        mid = (a + bent * 0.35, b - tall * 0.55)
                        draw.polygon([(a - 1.6, b), (a + 1.6, b), (mid[0] + 2.4, mid[1]), (mid[0] - 2.4, mid[1])], fill=low)
                        draw.polygon([(mid[0] - 2.4, mid[1]), (mid[0] + 2.4, mid[1]), (a + bent, b - tall)], fill=tip)
                        rise.polygon([(a - 3, b), (a + 3, b), (a + bent, b - tall)], fill=up)
    save("grass", np.asarray(image, float))
    relief("grass", soften(np.asarray(height, float) / 255, 1.6) * 0.09, clump, 5)


def stones(name, columns, rows, jitter, dark, light, gap):
    edge, owner = cells(columns, rows, jitter)
    mark = rng.random(columns * rows)
    tone = mark[owner]
    wear, fine = noise(10), noise(34, 3)
    face = color(dark, light, 0.25 + tone * 0.5 + (wear - 0.5) * 0.9 + (fine - 0.5) * 0.35)
    # 돌마다 빛깔이 조금씩 따뜻하거나 차갑다.
    warm = rng.uniform(-1, 1, columns * rows)[owner][..., None]
    face = face * (1 + warm * np.array([0.05, 0.0, -0.06]))
    # 이 빠진 가장자리는 둥글게 파인다.
    chip = np.clip((noise(22, 2) - 0.62) / 0.12, 0, 1) * np.clip(1 - edge / 0.30, 0, 1)
    rise = np.clip((edge - 0.05 - chip * 0.16) / 0.20, 0, 1)
    # 몇몇 돌에는 금이 간다.
    vein = np.abs(noise(5, 4) - 0.5)
    crack = np.clip(1 - vein / 0.007, 0, 1) * (rng.random(columns * rows) < 0.3)[owner] * np.clip(edge / 0.12, 0, 1)
    crack = crack * np.clip((noise(7, 2) - 0.48) / 0.05, 0, 1)
    height = np.sin(rise * np.pi / 2) * 0.055 + (wear - 0.5) * 0.05 + (fine - 0.5) * 0.016 - crack * 0.018
    height = soften(height, 1.8)
    # 돌 윗모서리는 밝고 틈은 어둡다.
    slope = np.roll(rise, 5, 0) - np.roll(rise, -5, 0)
    face = face * (0.80 + 0.20 * rise[..., None]) - slope[..., None] * 34
    # 닳은 모서리를 따라 밝은 붓자국이 남는다.
    worn = np.exp(-(((rise - 0.62) / 0.20) ** 2)) * np.clip((wear - 0.42) / 0.2, 0, 1) * (slope < 0.04)
    face = face * (1 + 0.16 * worn[..., None]) * (1 - 0.45 * crack[..., None])
    seam = np.clip((edge - 0.035 - 0.03 * wear) / 0.05, 0, 1)[..., None]
    save(name, np.array(gap) * (1 - seam) + face * seam)
    relief(name, height, tone, 5)


def laid(columns, heights, meters, wobble, round_off, halved):
    """줄마다 이음새를 엇갈려 쌓은 네모난 돌. `halved`는 위아래로 나눈 돌의 비율. 가장자리까지의 거리(m), 번호, 돌 안에서의 자리(-1~1)."""
    v, u = np.meshgrid(np.arange(SIZE) / SIZE, np.arange(SIZE) / SIZE, indexing="ij")
    # 손으로 다듬은 모서리는 반듯하지 않다.
    u = (u + (noise(26, 3) - 0.5) * wobble / meters) % 1
    v = (v + (noise(20, 3) - 0.5) * wobble / meters) % 1
    ends = np.cumsum(heights) / np.sum(heights)
    row = np.minimum(np.searchsorted(ends, v, side="right"), len(heights) - 1)
    tops = np.concatenate([[0], ends[:-1]])
    edge, owner = np.zeros((SIZE, SIZE)), np.zeros((SIZE, SIZE), int)
    inside = np.zeros((SIZE, SIZE, 2))
    first = 0
    for r, many in enumerate(columns):
        here = row == r
        cuts = np.sort((np.arange(many) + r % 2 * 0.5 + rng.uniform(-0.16, 0.16, many)) / many)
        x = (u[here] - cuts[0]) % 1
        cuts = np.append(cuts - cuts[0], 1)
        n = np.clip(np.searchsorted(cuts, x, side="right") - 1, 0, many - 1)
        left, right = (x - cuts[n]) * meters, (cuts[n + 1] - x) * meters
        up, down = (v[here] - tops[r]) * meters, (ends[r] - v[here]) * meters
        # 나눈 돌의 아래쪽 반은 번호가 따로다.
        half = np.where(rng.random(many) < halved, rng.uniform(0.38, 0.62, many), 0)[n] * (up + down)
        low = (half > 0) & (up > half)
        up, down = np.where(low, up - half, up), np.where((half > 0) & ~low, half - up, down)
        a, b = np.minimum(left, right), np.minimum(up, down)
        corner = round_off - np.hypot(np.maximum(round_off - a, 0), np.maximum(round_off - b, 0))
        edge[here] = np.where((a < round_off) & (b < round_off), corner, np.minimum(a, b))
        owner[here] = first + n + low * sum(columns)
        inside[here] = np.stack([(left - right) / (left + right), (up - down) / (up + down)], -1)
        first += many
    return edge, owner, inside


def masonry(name, columns, heights, meters, joint, worn, plain=(), halved=0.0):
    """벽돌과 판석. 셰이더가 색을 곱하므로 밝은 회색이다. `joint`는 줄눈의 반 너비(m), `worn`은 닳은 정도."""
    edge, owner, inside = laid(columns, heights, meters, 0.034, joint + 0.03, halved)
    many = sum(columns) * 2
    mark = rng.random(many)
    wear, fine, grit = noise(9), noise(40, 3), noise(150, 2)
    # 이 빠진 모서리
    chip = np.clip((noise(24, 3) - 0.56) / 0.10, 0, 1)
    rise = np.clip((edge - joint - chip * (0.036 - 0.018 * worn) - (fine - 0.5) * 0.012) / 0.028, 0, 1)
    # 가마 안의 자리에 따라 검게 타거나 덜 익은 것이 섞인다.
    tone = 0.80 + (mark - 0.5) * 0.30 * (1 - worn)
    fired = rng.random(many)
    tone = np.where(fired < 0.10 * (1 - worn), tone * 0.70, np.where(fired > 0.92, tone * 1.12, tone))
    warm = rng.uniform(-1, 1, many) * (1 - worn * 0.6)
    face = np.stack([tone * (1 + warm * 0.05), tone * (1 - warm * 0.03), tone * (1 - warm * 0.12)], -1)
    # 시작 화면의 성처럼 밝은 황토 벽돌이 드문드문 섞인다.
    ochre = (fired > 0.76) & (fired < 0.92) & (worn == 0)
    face = np.where(ochre[:, None], face * np.array([1.10, 1.24, 1.32]), face)[owner]
    # 사이사이 다듬은 돌을 한 줄 두른다.
    first = np.cumsum([0, *columns])
    dressed = np.isin(owner, [n for r in plain for n in range(first[r], first[r + 1])])[..., None]
    face = np.where(dressed, face * np.array([0.84, 0.90, 1.00]) + 0.05, face)
    pit = np.clip((noise(70, 3) - 0.60) / 0.22, 0, 1) * rise
    face = face * (1 + (wear - 0.5) * 0.42 + (fine - 0.5) * 0.30 + (grit - 0.5) * 0.22 - pit * 0.22)[..., None]
    # 벽돌마다 조금씩 다르게 기울어 빛을 달리 받는다.
    lean = rng.normal(0, 0.0075 * (1 - worn * 0.7), (many, 2))[owner]
    height = np.sin(rise * np.pi / 2) * 0.026 + (lean * inside).sum(-1) + (wear - 0.5) * 0.022 + (fine - 0.5) * 0.013 - pit * 0.005
    if worn:
        vein = np.abs(noise(4, 4) - 0.5)
        crack = np.clip(1 - vein / 0.006, 0, 1) * (rng.random(many) < 0.35)[owner] * rise
        height -= crack * 0.012
        face = face * (1 - 0.4 * crack[..., None])
    # 윗모서리는 밝고 아랫모서리는 어둡다.
    slope = np.roll(rise, 3, 0) - np.roll(rise, -3, 0)
    face = face * (0.74 + 0.26 * rise[..., None]) * (1 - slope[..., None] * 0.17)
    sand = np.array([0.33, 0.31, 0.33]) * (0.8 + 0.5 * fine[..., None])
    seam = np.clip(rise * 2.2, 0, 1)[..., None]
    save(name, (sand * (1 - seam) + face * seam) * 235)
    relief(name, soften(height, 1.0), mark[owner], meters)


def wood():
    planks = 6
    v = np.arange(SIZE) * planks / SIZE
    row = v.astype(int)
    tone = rng.uniform(-14, 14, planks)[row][:, None]
    grain, fine = noise(4, 3), noise(24, 2)
    u = np.arange(SIZE) / SIZE
    at = (np.repeat(v[:, None], SIZE, 1) * 6 + grain * 5 + row[:, None] * 1.7) * 2 * np.pi
    lines = np.sin(at)
    # 나뭇결을 따라 가늘고 짙은 골이 있다.
    groove = np.clip(np.sin(at * 2 + fine * 5) * 2 - 1.1, 0, 1) * np.clip((noise(9, 2) - 0.35) * 4, 0, 1)
    shade = 210 + tone + lines * 10 + (fine - 0.5) * 30 - groove * 34
    side = np.minimum(v % 1, 1 - v % 1)[:, None]
    offset = (u[None, :] - (row[:, None] * 0.37 % 1) + 0.5) % 1 - 0.5
    joint = np.abs(offset)
    gap = np.clip(np.minimum(side / 0.05, joint / 0.005), 0, 1)
    shade = shade * (0.36 + 0.64 * gap)
    # 닳아서 밝아진 모서리와, 이음매 양쪽의 못.
    rim = np.exp(-(((np.minimum(side, joint * 12) - 0.085) / 0.03) ** 2))
    shade = shade * (1 + 0.10 * rim * (grain > 0.45))
    nail = np.hypot((joint - 0.022) * SIZE, (np.abs(v[:, None] % 1 - 0.5) - 0.27) * SIZE / planks)
    shade = np.where(nail < 5, 92 + 60 * (nail < 2.2), shade)
    save("wood", shade[..., None] * np.array([1.0, 0.95, 0.88]))
    round_edge = np.sin(np.clip(np.minimum(side / 0.12, joint / 0.012), 0, 1) * np.pi / 2)
    height = round_edge * 0.014 + lines * 0.0009 - groove * 0.0035 + (fine - 0.5) * 0.005 + np.clip(1 - nail / 6, 0, 1) * 0.004
    relief("wood", soften(height, 1.2), np.repeat(rng.permutation(planks)[row][:, None] / planks + 0.08, SIZE, 1), 3)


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
wood()
paint()
masonry("stone", [4, 4, 5, 4], [1.40, 1.15, 0.95, 1.50], 5, 0.009, 1.0, halved=0.35)
masonry("brick", [8, 8, 8, 8, 5, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8], [1.0] * 16, 5.6, 0.011, 0.0, plain=(4,))
