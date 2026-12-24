"""`castle.py`가 그린 성을 게임이 읽는 그림으로 바꾼다.

blender --background --factory-startup --python game/assets/castle.py -- --out <폴더>
python3 game/assets/plates.py <폴더> game/assets/title

줄여 읽어도 가장자리가 검어지지 않도록 달빛 그림에는 투명도를 미리 곱한다.
작은 창에서도 돌과 조각이 갈라져 보이도록 둘레와의 밝기 차이를 조금 키운다.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

source, out = map(Path, sys.argv[1:])
SIZE = (2048, 2048)
moon = np.asarray(Image.open(source / "base.png").convert("RGBA").resize(SIZE), float) / 255
color, alpha = moon[..., :3], moon[..., 3:]


def blurred(a, radius):
    planes = [Image.fromarray((a[..., i] * 255).round().astype(np.uint8)).filter(ImageFilter.GaussianBlur(radius)) for i in range(a.shape[-1])]
    return np.stack([np.asarray(p, float) for p in planes], -1) / 255


def crisp(color, alpha):
    # 투명한 곳의 검은색이 섞이지 않게 투명도로 나눈다.
    for radius, much in ((14, 0.22), (2, 0.35)):
        around = blurred(color * alpha, radius) / np.maximum(blurred(alpha, radius), 0.02)
        color = np.clip(color + (color - around) * much, 0, 1)
    return color


color = crisp(color, alpha)
linear = np.where(color <= 0.04045, color / 12.92, ((color + 0.055) / 1.055) ** 2.4) * alpha
color = np.where(linear <= 0.0031308, linear * 12.92, 1.055 * np.maximum(linear, 1e-9) ** (1 / 2.4) - 0.055)
Image.fromarray((np.concatenate([color, alpha], -1) * 255).round().astype(np.uint8)).save(out / "moon.png", optimize=True)
for name, to in (("torch", "torch"), ("flash", "bolt")):
    light = np.asarray(Image.open(source / f"{name}.png").convert("RGB").resize(SIZE), float) / 255
    Image.fromarray((crisp(light, np.ones_like(light[..., :1])) * 255).round().astype(np.uint8)).save(out / f"{to}.jpg", quality=92, subsampling=0)
