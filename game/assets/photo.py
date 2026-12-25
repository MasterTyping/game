"""사진 텍스처를 게임의 형식으로 바꾼다. python3 game/assets/photo.py <원본 폴더> game/assets/textures

원본은 Poly Haven(CC0)의 1K JPG다. 이름은 `<에셋>_<Diffuse|nor_gl|Displacement|AO>.jpg`.
`brick`은 갈비뼈와 기둥과 창틀에 입히는 줄눈 없는 다듬은 돌이다. 그런 사진이 없어 돌담 사진의 돌 속만 이어 붙인다.
색은 게임이 도형의 색을 곱하므로 평균을 `MEAN`에 맞춘다. `*_relief`의 빨강과 초록은 가로세로의 기울기, 파랑은 높이다.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

# 게임의 이름: 원본, 맞출 평균 색, 남길 채도, 대비, 90도 돌릴지
SET = {
    "brick": ("medieval_blocks_03", (170, 170, 170), 0.25, 0.85, False),
    "stone": ("medieval_blocks_03", (178, 178, 178), 0.45, 1.05, False),
    "cliff": ("rock_face_03", (118, 88, 68), 0.8, 1.05, False),
    "grass": ("leafy_grass", (200, 206, 172), 0.9, 0.9, False),
    "wood": ("weathered_planks", (190, 182, 170), 0.6, 1.0, True),
}


def read(name, kind):
    return np.asarray(Image.open(Path(sys.argv[1]) / f"{name}_{kind}.jpg").convert("RGB")).astype(float) / 255


# 돌담 사진에서 줄눈이 없는 돌 속 (왼쪽, 위, 오른쪽, 아래)
FACES = [(163, 22, 465, 182), (497, 22, 780, 182), (62, 228, 268, 396), (312, 228, 662, 396), (42, 438, 366, 606), (608, 438, 1000, 606), (20, 652, 300, 812), (340, 652, 750, 812), (212, 858, 508, 1006), (672, 858, 1000, 1006)]


def ripple(rng, size, low, high, fall):
    """이어 붙여도 금이 없는 얼룩. 평균 0, 퍼짐 1."""
    far = np.hypot(np.fft.fftfreq(size)[:, None], np.fft.fftfreq(size)[None]) * size
    wave = np.fft.fft2(rng.normal(size=(size, size))) * np.where((far >= low) & (far <= high), np.maximum(far, 1) ** -fall, 0)
    out = np.fft.ifft2(wave).real
    return out / out.std()


def smooth(a, reach):
    far = np.fft.fftfreq(a.shape[0])[:, None] ** 2 + np.fft.fftfreq(a.shape[1])[None] ** 2
    return np.fft.ifft2(np.fft.fft2(a, axes=(0, 1)) * np.exp(-2 * (np.pi * reach) ** 2 * far)[..., None], axes=(0, 1)).real


def seam(cost):
    """cost의 위에서 아래로 가장 싼 길. 길의 오른쪽이 True다."""
    total = cost.copy()
    for y in range(1, len(cost)):
        before = np.pad(total[y - 1], 1, constant_values=np.inf)
        total[y] += np.minimum(np.minimum(before[:-2], before[1:-1]), before[2:])
    keep, x = np.zeros(cost.shape, bool), int(total[-1].argmin())
    for y in range(len(cost) - 1, -1, -1):
        if y < len(cost) - 1:
            low = max(x - 1, 0)
            x = low + int(total[y, low:x + 2].argmin())
        keep[y, x:] = True
    return keep


def dressed(maps, step=64, lap=40, size=1024):
    """돌 속에서 떼어 낸 조각을 가장 티 나지 않는 금을 따라 이어 붙인다. maps는 채널을 모두 쌓은 그림이고 앞의 셋이 색이다."""
    rng, wide = np.random.default_rng(7), step + lap
    # 돌마다 다른 밝기는 걷어 내고 결만 쓴다.
    faces = []
    for x0, y0, x1, y1 in FACES:
        part = maps[y0:y1, x0:x1].copy()
        for k in range(part.shape[2]):
            part[..., k] += maps[..., k].mean() - part[..., k].mean()
        faces.append(part)
    used = []
    out, done = np.zeros((size, size, maps.shape[2])), np.zeros((size, size), bool)
    for y in range(0, size, step):
        for x in range(0, size, step):
            at = np.ix_(np.arange(y, y + wide) % size, np.arange(x, x + wide) % size)
            old, had = out[at], done[at]
            best = None
            for _ in range(160):
                n = rng.integers(len(faces))
                face = faces[n]
                v, u = (rng.integers(face.shape[k] - wide + 1) for k in (0, 1))
                piece = face[v:v + wide, u:u + wide]
                # 같은 흠집이 줄지어 보이지 않게 이미 쓴 자리는 멀리한다.
                again = sum(n == k and abs(v - b) + abs(u - a) < 60 for k, b, a in used)
                miss = (((piece - old)[..., :3] ** 2).sum(2) * had).sum() * (1 + again) + again
                if best is None or miss < best[0]:
                    best = miss, piece, (n, v, u)
            piece = best[1]
            used.append(best[2])
            cost = ((piece - old)[..., :3] ** 2).sum(2)
            take = np.ones((wide, wide), bool)
            # 이미 놓인 이웃과 겹치는 네 띠
            for turn, near in enumerate((had[step // 2, 0], had[0, step // 2], had[step // 2, -1], had[-1, step // 2])):
                if near:
                    face, mask = np.rot90(cost, turn), np.ones((wide, wide), bool)
                    mask[:, :lap] = seam(face[:, :lap])
                    take &= np.rot90(mask, -turn)
            take |= ~had
            soft = smooth(take[..., None].astype(float), 1.2)
            soft = np.where(had[..., None], np.clip(soft, 0, 1), 1.0)
            out[at] = old * (1 - soft) + piece * soft
            done[at] = True
    return out


for name, (source, mean, color, contrast, turn) in SET.items():
    base, normal, high, open_ = (read(source, k) for k in ("Diffuse", "nor_gl", "Displacement", "AO"))
    if name == "brick":
        whole = dressed(np.dstack((base, normal, open_)))
        base, normal, open_ = whole[..., :3], whole[..., 3:6], whole[..., 6:]
        # 끌로 다듬은 면이라 바탕은 담의 돌보다 판판하고, 큰 얼룩이 넓은 면을 가른다.
        normal = 0.5 + (normal - normal.mean((0, 1))) * 0.75
        rng = np.random.default_rng(3)
        base = base * (1 + 0.075 * ripple(rng, 1024, 2, 60, 1.3) + 0.03 * ripple(rng, 1024, 10, 200, 0.8))[..., None]
    base = base * (0.35 + 0.65 * open_)
    gray = base.mean(2, keepdims=True)
    # 색은 밝기에 대한 비율로 눌러야 어두운 줄눈이 뜨지 않는다.
    base = gray * (1 + (base / np.maximum(gray, 0.02) - 1) * color)
    base = base / base.mean((0, 1)) * np.array(mean) / 255
    middle = np.array(mean) / 255
    base = middle * (np.maximum(base, 0) / middle) ** contrast
    # 밝은 쪽은 하얗게 끊기지 않게 부드럽게 누른다.
    base = np.where(base > 0.8, 0.8 + 0.2 * np.tanh((base - 0.8) / 0.2), base)
    # 높이가 비어 있는 원본도 있다. 그때는 틈이 어두운 그늘 그림으로 대신한다.
    height = high[..., 0] if np.ptp(high) > 0.1 else open_[..., 0]
    low, top = np.percentile(height, (2, 98))
    height = np.clip((height - low) / max(top - low, 1e-3), 0, 1)
    # 법선은 오른쪽과 위를 향하고, 게임은 오른쪽과 아래로 높아지는 기울기를 쓴다.
    relief = np.dstack((1 - normal[..., 0], normal[..., 1], height))
    if turn:
        base, relief = np.rot90(base), np.rot90(relief)
        # 그림을 돌리면 기울기의 방향도 함께 돈다.
        relief = np.dstack((relief[..., 1], 1 - relief[..., 0], relief[..., 2]))
    # GPU가 sRGB로 풀어 읽으므로 굴곡은 미리 되돌려 둔다.
    relief = np.clip(relief, 0, 1)
    relief = np.where(relief < 0.0031308, relief * 12.92, 1.055 * relief ** (1 / 2.4) - 0.055)
    for kind, pixels in (("", base), ("_relief", relief)):
        image = Image.fromarray((np.clip(pixels, 0, 1) * 255).astype(np.uint8))
        image.save(Path(sys.argv[2]) / f"{name}{kind}.jpg", quality=90, subsampling=0)
    print(name, (base.mean((0, 1)) * 255).round(), (base.std((0, 1)) * 255).round())
