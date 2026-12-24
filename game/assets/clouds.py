"""방 바깥 하늘의 그림 textures/clouds.png를 만든다. 셰이더가 구름바다와 하늘의 구름, 먼 산줄기로 쓴다.

python3 game/assets/clouds.py game/assets/textures/clouds.png

- 빨강: 구름바다의 높이. 크고 작은 뭉치가 겹쳐 봉긋하고 골은 깊다.
- 초록: 하늘에 흩어진 구름의 두께
- 파랑: 산줄기의 높이. 가로 한 줄이 한 바퀴의 능선이다.

네 변이 이어진다. 그림은 sRGB로 읽히므로 읽은 값이 곧 높이가 되게 거꾸로 굽는다.
"""

import sys

import numpy as np
from PIL import Image

N = 1024
rng = np.random.default_rng(7)
Y, X = np.mgrid[0:N, 0:N] / N


def value(cells, x=X, y=Y, tall=None):
    """이어지는 매끈한 잡음. cells는 한 변의 칸 수다."""
    tall = tall or cells
    grid = rng.random((tall, cells))
    u, v = x * cells, y * tall
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    fu, fv = u - i, v - j
    fu, fv = (f * f * f * (f * (f * 6 - 15) + 10) for f in (fu, fv))
    at = lambda a, b: grid[(j + b) % tall, (i + a) % cells]
    return (at(0, 0) * (1 - fu) + at(1, 0) * fu) * (1 - fv) + (at(0, 1) * (1 - fu) + at(1, 1) * fu) * fv


def layered(cells, count, x=X, y=Y, fade=0.5):
    total = sum(value(cells << k, x, y) * fade**k for k in range(count))
    return total / sum(fade**k for k in range(count))


def puffs(cells, x, y):
    """칸마다 하나씩 놓인 둥근 뭉치 가운데 가장 높은 것"""
    middle, tall = rng.random((cells, cells, 2)) * 0.8 + 0.1, rng.random((cells, cells)) * 0.55 + 0.45
    u, v = x * cells, y * cells
    i, j = np.floor(u).astype(int), np.floor(v).astype(int)
    best = np.zeros_like(x)
    for a in range(-1, 2):
        for b in range(-1, 2):
            c = middle[(j + b) % cells, (i + a) % cells]
            far = (i + a + c[..., 0] - u) ** 2 + (j + b + c[..., 1] - v) ** 2
            best = np.maximum(best, tall[(j + b) % cells, (i + a) % cells] * np.sqrt(np.maximum(1 - far / 1.1, 0)))
    return best


def even(a):
    low, high = np.percentile(a, (0.5, 99.5))
    return np.clip((a - low) / (high - low), 0, 1)


def bent(x, y, cells, much):
    return x + (layered(cells, 4) - 0.5) * much, y + (layered(cells, 4) - 0.5) * much


# 뭉치 위에 작은 뭉치가 얹힌다. 큰 물결이 골과 언덕을 나눈다.
sea = value(3) * 0.55 + value(6) * 0.35
for cells, much, warp in ((9, 0.62, 0.06), (21, 0.30, 0.03), (47, 0.15, 0.016), (101, 0.07, 0.008)):
    sea = sea + puffs(cells, *bent(X, Y, cells // 2, warp)) * much * (0.4 + 0.9 * even(sea))
sea = even(sea) ** 1.15

x, y = bent(X, Y, 4, 0.35)
x, y = x + (layered(16, 4) - 0.5) * 0.05, y + (layered(16, 4) - 0.5) * 0.05
high = even(layered(4, 7, x, y, 0.55))

# 뾰족한 봉우리. 세로로는 천천히 바뀌어 어느 줄을 읽어도 능선이 된다.
ridge, share = np.zeros_like(X), 1.0
for k in range(7):
    cells = 5 << k
    ridge += (1 - np.abs(value(cells, X, Y, 8) * 2 - 1)) ** 1.5 * share * (0.3 + 0.7 * even(ridge) if k else 1)
    share *= 0.46
ridge = even(ridge)

planes = np.stack([sea, high, ridge], -1)
coded = np.where(planes <= 0.0031308, planes * 12.92, 1.055 * np.maximum(planes, 1e-9) ** (1 / 2.4) - 0.055)
Image.fromarray((coded * 255).round().astype(np.uint8)).save(sys.argv[1], optimize=True)
