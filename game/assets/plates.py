"""`castle.py`가 그린 성을 게임이 읽는 그림으로 바꾼다.

blender --background --factory-startup --python game/assets/castle.py -- --out <폴더>
python3 game/assets/plates.py <폴더> game/assets/title

줄여 읽어도 가장자리가 검어지지 않도록 달빛 그림에는 투명도를 미리 곱한다.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

source, out = map(Path, sys.argv[1:])
SIZE = (2048, 2048)
moon = np.asarray(Image.open(source / "base.png").convert("RGBA").resize(SIZE), float) / 255
color, alpha = moon[..., :3], moon[..., 3:]
linear = np.where(color <= 0.04045, color / 12.92, ((color + 0.055) / 1.055) ** 2.4) * alpha
color = np.where(linear <= 0.0031308, linear * 12.92, 1.055 * np.maximum(linear, 1e-9) ** (1 / 2.4) - 0.055)
Image.fromarray((np.concatenate([color, alpha], -1) * 255).round().astype(np.uint8)).save(out / "moon.png", optimize=True)
for name, to in (("torch", "torch"), ("flash", "bolt")):
    Image.open(source / f"{name}.png").convert("RGB").resize(SIZE).save(out / f"{to}.jpg", quality=92, subsampling=0)
