"""사진 텍스처를 게임의 형식으로 바꾼다. python3 game/assets/photo.py <원본 폴더> game/assets/textures

원본은 Poly Haven(CC0)의 1K JPG다. 이름은 `<에셋>_<Diffuse|nor_gl|Displacement|AO>.jpg`.
색은 게임이 도형의 색을 곱하므로 평균을 `MEAN`에 맞춘다. `*_relief`의 빨강과 초록은 가로세로의 기울기, 파랑은 높이다.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

# 게임의 이름: 원본, 맞출 평균 색, 남길 채도, 대비, 90도 돌릴지
SET = {
    "brick": ("castle_brick_02_red", (158, 157, 156), 0.55, 1.0, False),
    "stone": ("medieval_blocks_03", (178, 178, 178), 0.45, 1.05, False),
    "cliff": ("rock_face_03", (118, 88, 68), 0.8, 1.05, False),
    "grass": ("leafy_grass", (200, 206, 172), 0.9, 0.9, False),
    "wood": ("weathered_planks", (190, 182, 170), 0.6, 1.0, True),
}


def read(name, kind):
    return np.asarray(Image.open(Path(sys.argv[1]) / f"{name}_{kind}.jpg").convert("RGB")).astype(float) / 255


for name, (source, mean, color, contrast, turn) in SET.items():
    base, normal, high, open_ = (read(source, k) for k in ("Diffuse", "nor_gl", "Displacement", "AO"))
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
