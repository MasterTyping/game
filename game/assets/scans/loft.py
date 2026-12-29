"""새 1층의 셋째 방, 그물 짓는 다락의 돌과 나무와 그물.

blender -t 6 --background --factory-startup --python-exit-code 1 --python game/assets/scans/loft.py -- \\
    elderbloom_hollow.glb glb_abandoned_mountain_surrounded_village_blend.glb game/assets/scans/loft.glb [이름,이름]

- 연장은 `village.py`와 `gutter.py`의 것이고, 그림도 같은 스캔에서 뜬다. 끝에 이름을 주면 그것만 짓는다.
- 길이는 m, 위는 +y다. 방의 자리는 방의 가운데에서 잰 것이고 spot(r, a, y) = (r cos a, y, -r sin a)다.
- 문과 틀과 그물처럼 문으로 가는 축에 놓는 것은 +z가 문 쪽(각 156도)이고 +x가 그 왼쪽(각 246도)이다.
- 정점 색은 그림에 곱하는 그늘과 그을음과 먼지다. 지붕 밑이라 이끼와 물기는 없다.
- `Bark` 칸은 `v.rope`가 읽는 이름이고, 여기서는 삼이다. 왼쪽 끝의 띠는 꼰 삼실, 나머지는 삼베다.
- 치수는 `sim/src/roof/loft.rs`에서 바뀌면 여기의 것도 고친다.
"""

import json
import math
import struct
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import gutter as g  # noqa: E402
import village as v  # noqa: E402
from village import TAU, Mesh, block, ease, join, noise, quads, smooth  # noqa: E402

# --- 치수 ------------------------------------------------------------------------

NET = (4.0, 5.0, 0.265)  # 큰 그물의 반폭과 반길이, 그물코 하나
TWINE = 0.0085  # 그물실의 반지름
BONES = 9  # 큰 그물의 한 변에 선 뼈. 번호는 x가 먼저다
SCREEN = (4.0, 3.0)  # 늘어뜨린 그물 한 폭
CELLS = (6, 5, 1.5)  # 그물 그림 한 장의 가로와 세로의 코, 실제 크기
COARSE = 1.6  # 막은 멀리서도 뒤가 보이게 굵은 실과 큰 코로 짠다

FLOOR, WALL, HEAD, SILL, TAUT = -6.0, 27.0, 32.0, 23.1, 13.6  # 바닥, 벽 안쪽의 반지름, 벽머리, 문턱, 팽팽한 그물의 높이
PEAK = 9.6  # 벽머리에서 지붕 꼭대기까지
KEY = ((-358, 18), (-300, 15), (-250, 18), (-204, 18.5), (-158, 15), (-108, 14.5), (-39, 17.2), (-8, 19))  # 고리의 각과 반지름
BEND = 5.5  # 고리의 끝이 문 쪽으로 굽는 반지름
DECKS = ((0, 9, 0, 0), (9, 19, 3.4, 3.4), (32.5, 60, 3.8, 4.6), (65, 76, 8.2, 8.2), (76, 81, 8.2, 8.2), (81, 91, 12.2, 14.6), (91, 110, 14.6, 14.6))  # 토막의 두 끝의 s와 높이
HALF = 2.4  # 길의 반폭
PORCH, BEND_IN = -26.4, 6.0  # 널길이 시작하는 자리(문 쪽 축)와 거기서 고리로 굽는 반지름
PLANK = (30.5, 32.8)  # 긴 틈 건너편에서 벽 쪽만 길게 남은 널
POSTS = (0.6, 6, 12, 18.4, 33.2, 39, 45, 51, 59.4, 65.8, 71, 75.8, 82, 88, 94, 98.5)  # 널길을 받친 기둥의 s
TIED = set(POSTS) - {0.6, 33.2}  # 그 가운데 벽으로 들보가 건너간 데
CLEAR = {94, 98.5}  # 밑으로 첫 길이 지나 벽 쪽 기둥을 세우지 않은 데
HOIST = 14.0  # 작은 뭉치를 매단 기둥의 꼭대기
LOOPS = (3.0, 2.55)  # 뜀 고리를 건 팔의 s와 높이
FACE = (4.8, 5.2, 0.6)  # 매끈한 턱
SLITS = ((172.7, 9.5, 0.60), (141.8, 8.8, 0.60), (122.2, 14.7, 0.85))  # 볕이 드는 창의 각과 높이와 바깥 반폭. 저녁 해가 문으로 드는 쪽 그대로 들어 길의 s 37과 53과 65에 떨어진다
BLIND = ((66, 6), (30, 18), (88, 17), (232, 13), (262, 6), (275, 19), (310, 14), (358, 11))  # 막힌 창
LEDGES = (10.6, 21.4)  # 옛 층마루가 얹혔던 턱
STUMPS = ((198, 178, 17.0, 20.2), (112, 132, 16.8, 20.0), (80, 100, 11.6, 14.8))  # 부러진 돌층계의 두 끝의 각과 높이. 모두 문으로 오르던 것이다
ARCH = (2.85, 8.0, 14.0)  # 홍예의 반폭과 높이, 굴의 길이
DOOR = (2.85, 8.4)  # 짐문의 반폭과 높이
# 큰 그물의 틀. 원점이 팽팽한 그물의 가운데다
POST = (4.4, (-5.0, 5.4), (0.2, 8.9))  # 기둥의 x와 앞뒤의 z, 앞뒤의 꼭대기
SIDE_BEAM = -1.0  # 옆 들보. 돌아보는 화면에서 그물에 선 사람을 가리지 않게 낮다
EAVE = (0.22, 2.0, -1.25)  # 옆 막의 앞과 뒤의 꼭대기, 밑단
RAIL = 4.2  # 장갑이 걸린 들보
PEGS = lambda k: (0.78 * (3.5 - k), RAIL - 0.02, POST[1][1] - 0.30)  # 장갑 일곱 켤레의 못. 왼쪽이 가장 헌 것이고, 앞 막의 가운데 밧줄에 가리지 않게 반 칸 비켰다
CUP = (1.6, -1.4, 6.4, 7.7)  # 뭉치 받침의 반폭과 윗면, 뭉치의 z와 받침 끝의 z
AXLE, ROLLER = (-0.13, 5.25), (3.0, 0.26)  # 굴대의 y와 z, 길이와 지름. 뒤의 뭉치를 가리지 않게 가늘다
SILL_DECK = (4.0, 13.5)  # 문 앞 마루의 반폭과 길이
SMALL = (2.4, 2.5)  # 작은 그물의 반폭과 반길이
HALF_NET, SPOOL, OFF = (4.0, 5.0), (-1.25, -4.30), 0.30  # 짜다 만 그물, 실패를 건 못, 벽에서 띄운 만큼
STAIN = (160, 6.9, 4.1)  # 짜다 만 그물이 걸린 벽의 그을린 자리의 각과 높이와 반지름

v.SLOTS[:] = ["Hewn", "Rubble", "Oak", "Dark", "Iron", "Bark", "Net", "Mossy"]  # `gutter.py`가 고르는 이끼 돌은 적기 전에 `Hewn`으로 바꾼다
v.CUT = ("Net",)
LAY = 0.125  # `Bark`에서 꼰 실이 차지한 띠의 폭
GREY = np.array((0.80, 0.89, 1.0))  # 비를 맞지 않고 여러 해를 묵은 참나무는 잿빛이다
DRY = ("LoftFrame", "LoftSill", *(f"LoftDeck{k}" for k in range(5)))  # `game/src/roof/loft.rs`가 마른 나무의 빛깔을 곱하는 것들
DRY_TINT = (1.40, 1.20, 1.0)  # 그 빛깔. 거기에 든 돌과 쇠에서는 미리 나누어 잿빛으로 남긴다
dice = np.random.default_rng(30)


# --- 실과 밧줄 -------------------------------------------------------------------

def strings(paths, r, tone=1.0, sides=3):
    """길이 같은 길 여럿(줄, 점, 3)을 가는 실로 짠다. 끝은 매듭이 덮으므로 막지 않는다."""
    paths = np.asarray(paths, float)
    n, k = paths.shape[:2]
    ahead = np.gradient(paths, axis=1)
    ahead /= np.maximum(np.linalg.norm(ahead, axis=2, keepdims=True), 1e-9)
    side = np.cross(ahead, np.where(np.abs(ahead[..., 1:2]) > 0.8, (1.0, 0, 0), (0, 1.0, 0)))
    side /= np.linalg.norm(side, axis=2, keepdims=True)
    up = np.cross(side, ahead)
    q = TAU * np.arange(sides + 1) / sides
    out = side[:, :, None] * np.cos(q)[:, None] + up[:, :, None] * np.sin(q)[:, None]
    p = paths[:, :, None] + out * r
    run = np.concatenate([np.zeros((n, 1)), np.linalg.norm(np.diff(paths, axis=1), axis=2).cumsum(1)], 1) + dice.random((n, 1))
    u = np.stack(np.broadcast_arrays((0.05 + 0.90 * np.arange(sides + 1) / sides) * LAY, run[..., None] / 0.40), -1)
    shade = np.asarray(tone) * dice.uniform(0.72, 1.0, (n, 1, 1, 1)) * np.ones((n, k, sides + 1, 3))
    take = lambda a: np.stack([a[:, :-1, :-1], a[:, 1:, :-1], a[:, 1:, 1:], a[:, :-1, :-1], a[:, 1:, 1:], a[:, :-1, 1:]], 3).reshape(-1, 3, a.shape[-1])
    m = Mesh(take(p), take(out), take(u), v.SLOTS.index("Bark"), take(shade))
    if ((m.p[:, 1] - m.p[:, 0])[0] @ np.cross((m.p[:, 2] - m.p[:, 0])[0], m.n[0, 0])) < 0:
        m = Mesh(m.p[:, ::-1], m.n[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1])
    return m


def knots(at, r, tone=1.0):
    """실이 엇걸린 매듭. 여덟 면의 덩이를 저마다 비틀었다."""
    at = np.asarray(at, float)
    n = len(at)
    axes = np.array([(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)], float) * (1.25, 0.8, 1.0)
    faces = np.array([(0, 2, 4), (4, 2, 1), (1, 2, 5), (5, 2, 0), (4, 3, 0), (1, 3, 4), (5, 3, 1), (0, 3, 5)])
    a = dice.uniform(0, TAU, n)
    c, s, o = np.cos(a), np.sin(a), np.zeros(n)
    turn = np.stack([np.stack([c, o, s], 1), np.stack([o, o + 1, o], 1), np.stack([-s, o, c], 1)], 1)
    out = np.einsum("nij,kj->nki", turn, axes)
    p = at[:, None] + out * r * dice.uniform(0.85, 1.25, (n, 1, 1))
    normal = out / np.linalg.norm(out, axis=2, keepdims=True)
    u = np.stack([(0.5 + 0.35 * axes[:, 0]) * LAY, 0.5 + 0.06 * axes[:, 2] + 0.03 * axes[:, 1]], 1)
    m = Mesh(p[:, faces].reshape(-1, 3, 3), normal[:, faces].reshape(-1, 3, 3), np.tile(u[faces], (n, 1, 1)) + np.repeat(dice.random((n, 1)), 8, 0)[:, None] * (0, 1), v.SLOTS.index("Bark"))
    flip = ((np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0])) * m.n.sum(1)).sum(1) < 0
    for k in "pnu":
        getattr(m, k)[flip] = getattr(m, k)[flip][:, ::-1]
    m.c = np.repeat(dice.uniform(0.6, 0.9, n), 8)[:, None, None] * tone * np.ones_like(m.p)
    return m


def tubed(wide, long, cell, r, slack=0.014, mends=()):
    """손으로 맺은 네모 코의 그물. 가운데가 원점이고 xz에 눕는다. `mends`는 굵은 새 실로 기운 (x, z, 반지름)이다."""
    nx, nz = round(2 * wide / cell), round(2 * long / cell)
    x, z = np.meshgrid(np.linspace(-wide, wide, nx + 1), np.linspace(-long, long, nz + 1), indexing="ij")
    inside = ((np.abs(x) < wide - 1e-6) & (np.abs(z) < long - 1e-6))[..., None]
    at = np.stack([x, 0 * x, z], -1) + dice.normal(0, 1, (nx + 1, nz + 1, 3)) * (0.013, 0.006, 0.013) * inside
    pairs = [(at[:-1].reshape(-1, 3), at[1:].reshape(-1, 3)), (at[:, :-1].reshape(-1, 3), at[:, 1:].reshape(-1, 3))]
    a, b = (np.concatenate(p) for p in zip(*pairs))
    middle = (a + b) / 2 + dice.normal(0, 1, a.shape) * (0.008, 0.004, 0.008) - (0, slack, 0)
    fresh = np.zeros(len(a), bool)
    for x_, z_, r_ in mends:
        fresh |= np.hypot((middle[:, 0] - x_) * 1.25, middle[:, 2] - z_) < r_ * dice.uniform(0.75, 1.1, len(a))
    worn = 0.86 + 0.20 * noise(middle[:, 0] * 0.7 + 20, middle[:, 2] * 0.7 + 20, 301)  # 손때가 든 데와 바랜 데
    bow = np.stack([a, middle, b], 1)
    loose = ~fresh & (dice.random(len(a)) < 0.2)  # 처진 실은 다섯에 하나고, 나머지는 곧게 당겨졌다
    out = [strings(bow[pick][:, ::step], r, worn[pick, None, None, None] * (1, 0.99, 0.97)) for pick, step in ((loose, 1), (~fresh & ~loose, 2))] + [knots(at.reshape(-1, 3), r * 1.9, 0.9)]
    if fresh.any():
        out.append(strings(bow[fresh] + (0, 0.004, 0), r * 1.35, (1.30, 1.24, 1.12)))
    return join(out)


def cord(path, r, closed=False, step=0.13):
    """멀리서만 보는 긴 밧줄. 꼬임은 그림이 보여 준다."""
    path = np.array([*path, path[0]] if closed else path, float)
    run = np.concatenate([[0], np.linalg.norm(np.diff(path, axis=0), axis=1).cumsum()])
    at = np.linspace(0, run[-1], round(run[-1] / step) + 1)
    return strings([np.stack([np.interp(at, run, path[:, k]) for k in range(3)], 1)], r, 1.1, 6)


def wrapped(at, along, radius, r, turns=4):
    """두 줄을 한데 감아 맨 자리."""
    a, b = v.basis(along)[:, 0], v.basis(along)[:, 2]
    along = np.asarray(along, float) / np.linalg.norm(along)
    q = np.linspace(0, TAU * turns, turns * 7 + 1)
    return strings([np.asarray(at) + np.outer(np.cos(q) * radius, a) + np.outer(np.sin(q) * radius, b) + np.outer((q / q[-1] - 0.5) * 2.1 * r * turns, along)], r, 0.8)


def net():
    """큰 그물. 원점은 팽팽할 때의 가운데고, 늘어진 모양은 뼈가 만든다."""
    wide, long, cell = NET
    out = [tubed(wide, long, cell, TWINE, mends=((-1.6, 1.9, 0.5), (1.9, -2.6, 0.38), (0.6, 3.4, 0.32)))]
    x, z = wide - 0.02, long - 0.02
    out.append(cord([(-x, 0, -z), (0, 0, -z - 0.01), (x, 0, -z), (x + 0.01, 0, 0), (x, 0, z), (0, 0, z + 0.01), (-x, 0, z), (-x - 0.01, 0, 0)], 0.034, True))
    # 테의 밧줄에 코를 둘 걸러 하나씩 동여맸다
    for s in (-1, 1):
        out += [wrapped((s * x, 0, k), (0, 0, 1), 0.040, 0.0075, 2) for k in np.arange(-long + 0.5, long - 0.1, 0.75)]
        out += [wrapped((k, 0, s * z), (1, 0, 0), 0.040, 0.0075, 2) for k in np.arange(-wide + 0.5, wide - 0.1, 0.75)]
    return dusty(join(out), 300, soot=0)


def draped(x, y, seed, deep=0.10):
    """매달린 그물의 주름. 위의 가운데가 원점이다."""
    k = ease(0, 0.6, -y)
    return deep * k * (0.6 * noise(x * 0.9 + 9, y * 0.18 + 9, seed) + 0.4 * np.sin(x * 2.6 + 0.8 * noise(x * 0.5, y * 0.4 + 5, seed + 1) + seed)) + 0.02 * noise(x * 3 + 5, y * 2 + 5, seed + 2)


def hung(x0, x1, y0, y1, bend, step=0.20):
    """알파로 오린 그물. `bend(x, y)`는 앞뒤로 나온 만큼이다."""
    nx, ny = max(2, round((x1 - x0) / step)), max(2, round((y1 - y0) / step))
    x, y = np.meshgrid(np.linspace(x0, x1, nx + 1), np.linspace(y0, y1, ny + 1), indexing="ij")
    p = np.stack([x, y, bend(x, y)], -1).reshape(-1, 3)
    uv = np.stack([x, -y], -1).reshape(-1, 2) / CELLS[2]
    at = lambda i, j: i * (ny + 1) + j
    return smooth(quads(p, [(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)) for i in range(nx) for j in range(ny)], "Net", uv), 90)


def screen():
    """늘어뜨린 그물 한 폭. 위의 가운데가 원점이다. 옆과 아래로 이어 붙인다."""
    w, h = SCREEN
    edge = lambda x, y: ease(0, 0.5, h + y) * ease(0, 0.4, w / 2 - np.abs(x))  # 이어 붙는 가장자리는 곧다
    bend = lambda x, y: draped(x, y, 310, 0.20) * edge(x, y)
    m = hung(-w / 2, w / 2, -h, 0, bend)
    x, y = m.p[..., 0], m.p[..., 1]
    k = edge(x, y) * ease(0, 0.3, -y)
    warp = np.stack([noise(x * 1.1 + 9, y * 1.1 + 9, s) + 0.5 * noise(x * 2.7 + 9, y * 2.7 + 9, s + 5) for s in (312, 313)], -1)
    m.u = m.u / COARSE + warp * (0.03 * k)[..., None]  # 당겨진 데는 코가 성기고 처진 데는 촘촘하다
    sag = lambda x: 0.035 * np.sin(math.pi * (x / 0.5 % 1)) ** 2  # 맨 자리 사이로 처진 머릿줄
    m.p[..., 1] -= sag(x) * ease(-0.6, 0, y)
    out = [m]
    x = np.linspace(-w / 2, w / 2, 33)
    out.append(v.rope(v.curve(np.stack([x, -sag(x), 0 * x], 1), 66), 0.028))
    for s in (-1, 1):
        out.append(cord(v.curve([(s * (w / 2 - 0.012), -y, 0.01 * math.sin(3 * y)) for y in np.linspace(0, h, 7)], 40), 0.016))
    out += [wrapped((a, -sag(a), 0), (1, 0, 0), 0.034, 0.0065, 3) for a in np.arange(-w / 2 + 0.125, w / 2, 0.25)]
    hang = lambda x, y: np.array((x, y, float(bend(np.array(x), np.array(y))) + 0.012))
    for _ in range(9):  # 풀려 늘어진 실
        x, y = dice.uniform(-w / 2 + 0.2, w / 2 - 0.2), dice.uniform(-h + 0.6, -0.2)
        a, long = hang(x, y), dice.uniform(0.10, 0.34)
        out.append(strings([[a, a + (0.02, -long * 0.4, 0.03), a + (dice.normal(0, 0.03), -long, 0.02)]], 0.0055))
    return dusty(join(out), 311, soot=0)


def sides():
    """큰 그물의 두 옆에 늘어뜨린 막. 원점은 `LoftFrame`과 같다. 머릿줄이 낮은 앞기둥에서 뒷기둥으로 올라간다."""
    x, (z0, z1), _ = POST
    front, back, low = EAVE
    out = []
    for s in (-1, 1):
        head = lambda z: front + (back - front) * (z - z0) / (z1 - z0) - 0.55 * ((z - z0) * (z1 - z) / ((z1 - z0) / 2) ** 2) * 0.35 - 0.03 * np.sin(math.pi * (z / 0.5 % 1)) ** 2
        away = lambda z, y: x - 0.27 + 0.6 * draped(z, y - 2.0, 314 + s, 0.16) * ease(0, 0.8, z - z0) * ease(0, 0.8, z1 - z)
        n, k = 52, 10
        z, q = np.meshgrid(np.linspace(z0 + 0.1, z1 - 0.1, n + 1), np.linspace(0, 1, k + 1), indexing="ij")
        y = head(z) + (low + 0.12 * noise(z * 0.8 + 9, z * 0 + 4, 316) - head(z)) * q
        warp = 0.03 * np.stack([noise(z * 1.1 + 9, y * 1.1 + 9, c + s) for c in (317, 320)], -1)
        m = quads(np.stack([s * away(z, y), y, z], -1).reshape(-1, 3), [(i * (k + 1) + j, (i + 1) * (k + 1) + j, (i + 1) * (k + 1) + j + 1, i * (k + 1) + j + 1) for i in range(n) for j in range(k)], "Net", (np.stack([z, -y], -1) / CELLS[2] / COARSE + warp).reshape(-1, 2))
        out.append(smooth(m, 90))
        line = np.linspace(z0 + 0.1, z1 - 0.1, 41)
        out.append(cord([(s * x, front - 0.12, z0), *np.stack([s * away(line, head(line)), head(line), line], 1), (s * x, back + 0.03, z1)], 0.028, step=0.16))
        out.append(cord(np.stack([s * away(line, 0 * line + low), low + 0.12 * noise(line * 0.8 + 9, line * 0 + 4, 316), line], 1), 0.016, step=0.25))
        out += [wrapped((s * float(away(a, head(a))), float(head(a)), a), (0, 0, 1), 0.033, 0.0065, 3) for a in np.arange(z0 + 0.35, z1 - 0.2, 0.25)]
        for a in np.arange(z0 + 0.8, z1 - 0.3, 1.1):  # 밑단을 옆 들보에 맨 줄
            out.append(strings([[(s * float(away(a, low)), low, a), (s * (x - 0.16), SIDE_BEAM - 0.17, a + 0.03), (s * (x + 0.15), SIDE_BEAM - 0.17, a + 0.05), (s * (x + 0.15), SIDE_BEAM + 0.17, a + 0.06), (s * (x - 0.16), SIDE_BEAM + 0.17, a + 0.08), (s * float(away(a, low)), low + 0.02, a + 0.05)]], 0.010, 0.95))
    return dusty(join(out), 315, soot=0)


# --- 세월 ------------------------------------------------------------------------

def dusty(m, seed, soot=0.6, dust=0.5, **shade):
    """그늘과, 위에 앉은 먼지와, 천장 쪽의 그을음."""
    m = m[(np.linalg.norm(m.n, axis=2) > 0.5).all(1)]  # 뾰족한 끝의 넓이 없는 조각은 그늘을 잴 쪽이 없다
    if shade:
        m = g.shaded(m, **shade)
    x, y, z = np.moveaxis(m.p, 2, 0)
    up = m.n[..., 1]
    along = x * 0.9 + z * 1.1
    wide = noise(along * 0.45 + 11, y * 0.45 + 0.3 * (x - z), seed)
    fine = noise(along * 2.3 + 7, y * 2.3 + (x - z), seed + 1)
    g.blend(m, 0.5 + 0.4 * wide + 0.2 * fine, (0.80, 0.79, 0.77))
    g.blend(m, ease(0.45, 0.95, up) * ease(-0.5, 0.5, wide + 0.6 * fine) * dust, (1.22, 1.20, 1.15))
    g.blend(m, ease(0.1, 0.9, -up) * soot, (0.52, 0.49, 0.46))
    m.c = np.clip(m.c, 0, 1)
    return m


# --- 그림 ------------------------------------------------------------------------

def bumped(height, scale):
    """높이의 그림에서 법선의 xy를 0..1로 잰다."""
    x = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) * scale
    y = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) * scale
    k = 1 / np.sqrt(1 + x * x + y * y)
    return np.stack([0.5 - 0.5 * x * k, 0.5 + 0.5 * y * k], -1)


def hemp(a):
    """건초 더미를 싼 삼베에서 뜬 삼. 왼쪽 띠는 세 가닥으로 꼰 실이다."""
    base, skin = a.surface("MI_Round_Hay_Bale_rlCay_2K")
    sheet = g.stamp((base, skin), ((66, 650, 316, 880), (384, 600, 664, 836), (724, 600, 984, 900)), 260, 51)
    color = sheet[..., :3]
    light = (color @ (0.3, 0.59, 0.11))[..., None]
    even = np.clip(light.mean() / v.soften(light[..., 0], 40), 0.6, 1.6)[..., None]
    color = (light + (color - light) * 0.42) * even
    color = np.clip(color * (np.array((0.405, 0.375, 0.318)) / color.reshape(-1, 3).mean(0)), 0, 1)
    skin = sheet[..., 3:].copy()
    skin[..., 2] = 0.93
    n = round(LAY * v.SIZE)
    row, col = np.mgrid[:v.SIZE, :n]
    turn = (3 * col / n + 21 * row / v.SIZE + 0.10 * v.weave(9, 52)[:, :n]) % 1
    ply = np.sin(math.pi * turn)
    back = (np.floor(3 * col / n + 21 * row / v.SIZE) * 37).astype(int)
    fibre = color[(row * 2 + back) % v.SIZE, 200 + (turn * 120).astype(int) + back % 500]
    color[:, :n] = fibre * (0.30 + 0.92 * ply[..., None] ** 0.6)
    tall = np.zeros((v.SIZE, v.SIZE))
    tall[:, :n] = np.sqrt(np.maximum(ply, 0)) * 7 + 2.2 * fibre.mean(2) * 4
    skin[:, 1:n - 1, :2] = bumped(tall, 0.42)[:, 1:n - 1]
    return np.dstack([color, np.ones((v.SIZE, v.SIZE))]), skin


def meshwork(bark):
    """마름모 코의 그물 한 장. 실마다 휘고 매듭마다 비뚤다. 끝과 끝이 이어진다."""
    roll = np.random.default_rng(61)
    n, (nx, ny, size) = v.SIZE, CELLS
    dot = n / size
    cloth = bark[0][:, round(LAY * n) + 8:, :3]
    height, color, alpha = np.zeros((n, n)), np.zeros((n, n, 3)), np.zeros((n, n))
    shake = roll.normal(0, 0.011 * dot, (2 * ny, nx, 2))
    node = lambda i, j: np.array(((j + 0.5 * (i % 2)) * n / nx, i * n / (2 * ny))) + shake[i % (2 * ny), (j % nx)]

    def ink(line, r, tone, twisted=True, solid=1.0):
        line = np.asarray(line, float)
        lo, hi = np.floor(line.min(0) - r - 3).astype(int), np.ceil(line.max(0) + r + 3).astype(int)
        y, x = np.mgrid[lo[1]:hi[1], lo[0]:hi[0]]
        p = np.stack([x, y], -1)[..., None, :] + 0.5
        a, d = line[:-1], np.diff(line, axis=0)
        t = np.clip(((p - a) * d).sum(-1) / (d * d).sum(1), 0, 1)
        off = p - a - t[..., None] * d
        far = np.linalg.norm(off, axis=-1)
        k = far.argmin(-1)[..., None]
        run = np.concatenate([[0], np.linalg.norm(d, axis=1).cumsum()])
        pick = lambda q: np.take_along_axis(q, k, -1)[..., 0]
        long = pick(run[:-1] + t * np.linalg.norm(d, axis=1))
        across = pick(off[..., 0] * d[:, 1] - off[..., 1] * d[:, 0]) / np.linalg.norm(d, axis=1)[k[..., 0]] / r
        far = far.min(-1)
        wobble = r * (1 + 0.10 * np.sin(long * 0.21 + line[0, 0]))
        cover = np.clip(wobble - far + 0.5, 0, 1) * solid
        round_ = np.sqrt(np.maximum(1 - np.minimum(far / wobble, 1) ** 2, 0))
        ply = np.abs(np.sin(math.pi * (long / (r * 2.0) + 0.55 * across))) if twisted else 1.0
        tall = r * (round_ * (0.75 + 0.25 * ply)) + 1
        i, j = y % n, x % n
        over = (cover > 0) & (tall > height[i, j])
        fibre = cloth[(long * 1.0 + line[0, 0]).astype(int) % n, (260 + across * r * 1.2 + 60 * roll.random()).astype(int) % cloth.shape[1]]
        paint = fibre * tone * ((0.42 + 0.66 * ply) * (0.62 + 0.45 * round_))[..., None]
        color[i[over], j[over]] = paint[over]
        height[i[over], j[over]] = tall[over]
        alpha[i, j] = np.maximum(alpha[i, j], cover)
    r = 0.0088 * dot
    for i in range(2 * ny):
        for j in range(nx):
            for side in (0, 1):
                a, b = node(i, j), node(i + 1, j + side - 1 + i % 2)
                bow = (a + b) / 2 + roll.normal(0, 0.010 * dot, 2) + (0, 0.006 * dot)
                t = np.linspace(0, 1, 14)[:, None]
                ink(a * (1 - t) ** 2 + bow * 2 * t * (1 - t) + b * t * t, r * roll.uniform(0.86, 1.10), roll.uniform(0.80, 1.12))
    for i in range(2 * ny):  # 매듭: 한 실이 다른 실을 감아 넘었다
        for j in range(nx):
            at = node(i, j)
            q = np.linspace(-0.6, 0.6, 7)[:, None]
            lean = roll.uniform(-0.35, 0.35)
            for turn, o, k in ((0.75 + lean, -0.5, 1.0), (-0.75 + lean, 0.45, 1.05), (0.1 + lean, 0.0, 1.1)):
                d = np.array((math.cos(turn), math.sin(turn)))
                line = at + d * q * r * 2.4 + np.array((-d[1], d[0])) * (o * r + 0.5 * r * (q / 0.6) ** 2)
                ink(line, r * 0.95 * k, roll.uniform(0.85, 1.1))
                height[:] = np.where(height > 0, height + 0.02, 0)
    for _ in range(170):  # 닳아 일어난 보풀
        at = node(int(roll.integers(2 * ny)), int(roll.integers(nx))) + roll.normal(0, 0.05 * dot, 2)
        if alpha[int(at[1]) % n, int(at[0]) % n] < 0.5:
            continue
        d = roll.normal(0, 1, 2)
        d *= roll.uniform(0.010, 0.026) * dot / np.linalg.norm(d)
        ink([at, at + d * 0.5 + roll.normal(0, 1.5, 2), at + d + (0, 3)], 1.1, 1.0, False, 0.8)
    base = np.dstack([color, alpha])
    skin = np.dstack([bumped(height, 0.32), np.full((n, n), 0.93)])
    return v.bleed(base), skin


def sheets(a):
    out = g.sheets(a)
    base, skin = out["Hewn"]  # 넓은 벽에서 같은 구멍과 흰 얼룩이 되풀이되어 보이지 않게 누른다
    light = base[..., :3] @ (0.3, 0.59, 0.11)
    flat = np.clip(light * np.clip(light.mean() / v.soften(light, 9), 0.5, 2.6) ** 0.8, 0.62 * light.mean(), 1.5 * light.mean())
    base[..., :3] = np.clip(base[..., :3] * (flat / np.maximum(light, 0.02))[..., None], 0, 1)
    skin[..., :2] = 0.5 + (skin[..., :2] - 0.5) * 0.75
    out["Bark"] = hemp(a)
    out["Net"] = meshwork(out["Bark"])
    return {k: out[k] for k in v.SLOTS}


# --- 자리 ------------------------------------------------------------------------

def line():
    """고리의 가운데 선. 규칙의 `LINE`과 같다. (s, x와 z)를 준다."""
    a = -39.0 - 0.4 * np.arange(800)
    k = np.clip(np.searchsorted([p[0] for p in KEY], a), 1, len(KEY) - 1)
    (a0, r0), (a1, r1) = np.array(KEY)[k - 1].T, np.array(KEY)[k].T
    p = g.spot(r0 + (r1 - r0) * ease(0, 1, (a - a0) / (a1 - a0)), a)[:, [0, 2]]
    way = np.diff(p, axis=0)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    done = (-a[:-1] - 39 > 289) & (-p[:-1] @ SIDE <= BEND * (1 - way @ GOAL))
    n = int(done.argmax())
    p, way = p[:n], way[n - 2]
    turn = math.acos(way @ GOAL)
    right = np.array((-way[1], way[0]))
    middle = p[-1] + right * BEND
    q = -turn * np.arange(1, 25) / 24
    o = p[-1] - middle
    p = np.concatenate([p, middle + np.stack([o[0] * np.cos(q) + o[1] * np.sin(q), -o[0] * np.sin(q) + o[1] * np.cos(q)], 1)])
    return np.concatenate([[0], np.linalg.norm(np.diff(p, axis=0), axis=1).cumsum()]), p


GOAL = np.array((math.cos(math.radians(156)), -math.sin(math.radians(156))))
SIDE = np.array((GOAL[1], -GOAL[0]))
LINE = line()
END = LINE[0][-1]


def level(s):
    """`s`에서 길의 높이. 끊긴 데는 앞 토막의 것이다."""
    s = np.asarray(s, float)
    out = np.zeros_like(s)
    for a, b, low, high in DECKS:
        out = np.where(s >= a, low + (high - low) * np.clip((s - a) / (b - a), 0, 1), out)
    return out


def on(s):
    """`s`에서 길 가운데의 (x, z)와, 앞과 벽 쪽의 단위 벡터."""
    at = lambda q: np.stack([np.interp(q, LINE[0], LINE[1][:, k]) + (LINE[1][-1] - LINE[1][-2])[k] / (END - LINE[0][-2]) * np.maximum(q - END, 0) + (LINE[1][1] - LINE[1][0])[k] / LINE[0][1] * np.minimum(q, 0) for k in (0, 1)], -1)
    s = np.asarray(s, float)
    front = at(s + 0.4) - at(s - 0.4)
    front = front / np.linalg.norm(front, axis=-1, keepdims=True)
    return at(s), front, np.stack([front[..., 1], -front[..., 0]], -1)


def bent(m, rise):
    """곧게 지은 것(x 벽 쪽, z가 `s`)을 고리에 굽혀 놓는다."""
    at, front, left = on(m.p[..., 2])
    p = at + left * m.p[..., :1]
    n = left * m.n[..., :1] + front * m.n[..., 2:]
    return Mesh(np.stack([p[..., 0], m.p[..., 1] + rise(m.p[..., 2]), p[..., 1]], -1), np.stack([n[..., 0], m.n[..., 1], n[..., 1]], -1), m.u, m.m, m.c)


def reach(s, x, y):
    """고리의 (s, x, 높이)를 방의 자리로."""
    at, _, left = on(s)
    return np.array((at[0] + left[0] * x, y, at[1] + left[1] * x))


# --- 나무 ------------------------------------------------------------------------

def timber(a, b, w, h, slot=None, up=(0, 1, 0), detail=1, tone=None):
    """헌 들보 하나. 넷에 하나는 다른 나무다."""
    slot = slot or ("Dark" if dice.random() < 0.25 else "Oak")
    return v.beam(a, b, w, h, slot, up, detail).tint(*(GREY * (tone or dice.uniform(0.66, 1.0))))


def plank(a, b, w, h=0.085):
    """밟는 널 하나. 휘고 비틀리고 끝이 갈라졌다. 발이 닿는 가운데는 닳아 밝다. 결은 다 같은 참나무다."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    long = np.linalg.norm(b - a)
    at = np.array([0, 0.30, 0.70, 1.0]) * long
    x = np.concatenate([np.stack([-half, 0.012 - half, half - 0.012, half, half - 0.006, 0.006 - half], 1) for half in (w / 2 - np.array([dice.uniform(0, 0.02), 0, 0, dice.uniform(0, 0.02)]) - dice.uniform(0, 0.007, 4),)]).ravel()
    twist, cup = dice.normal(0, 0.012), dice.uniform(-0.004, 0.006)
    y = np.tile((-0.010, 0, 0, -0.010, -h, -h), 4) + np.repeat(dice.uniform(-0.005, 0.003, 4), 6) + x * np.repeat(np.linspace(-1, 1, 4), 6) * twist + np.abs(x) * cup
    p = np.stack([x, y, np.repeat(at, 6)], 1)
    n = np.tile(np.array([(-0.8, 0.6, 0), (-0.2, 1, 0), (0.2, 1, 0), (0.8, 0.6, 0), (0.8, -0.6, 0), (-0.8, -0.6, 0)]), (4, 1))
    f = [(i * 6 + k, i * 6 + (k + 1) % 6, (i + 1) * 6 + (k + 1) % 6, (i + 1) * 6 + k) for i in range(3) for k in range(6)]
    tri = np.array([t for q in f for t in ((q[2], q[1], q[0]), (q[3], q[2], q[0]))])
    m = Mesh(p[tri], n[tri], np.zeros((len(tri), 3, 2)), v.SLOTS.index("Oak"))
    if np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0])[2] @ m.n[2, 0] < 0:
        m = Mesh(m.p[:, ::-1], m.n[:, ::-1], m.u, m.m)
    ends = quads(p, [(0, 1, 2, 3), (0, 3, 4, 5), (21, 20, 19, 18), (23, 22, 21, 18)])
    if ends.n[0, 0, 2] > 0:
        ends = Mesh(ends.p[:, ::-1], -ends.n[:, ::-1], ends.u, ends.m)
    tread = np.where((np.abs(np.concatenate([m.p, ends.p])[..., 2] / long - 0.5) < 0.3) & (np.concatenate([m.p, ends.p])[..., 1] > -h / 2), 1.0, 0.80)
    m = v.wood(join([m, ends]), "Oak", "z")
    m.c = m.c * tread[..., None] * GREY * dice.uniform(0.78, 0.96)
    for end in (0, 1):  # 끝에서 안으로 갈라진 금
        if dice.random() < 0.28:
            c, l = dice.uniform(-0.3, 0.3) * w, dice.uniform(0.25, 0.8)
            z = (0, l) if end == 0 else (long, long - l)
            crack = quads([(c - 0.007, 0.003, z[0]), (c + 0.007, 0.003, z[0]), (c + 0.02, 0.002, z[1])], [(0, 1, 2)], "Dark", [(0.1, 0.1)] * 3)
            if crack.n[0, 0, 1] < 0:
                crack = Mesh(crack.p[:, ::-1], -crack.n, crack.u, crack.m)
            m = join([m, crack.tint(0.12)])
    d = (b - a) / long
    side = np.cross((0, 1, 0), d)
    side /= np.linalg.norm(side)
    return m.turn(np.stack([side, np.cross(d, side), d], 1), a + (0, 0.0425, 0))


def strap(at, along, w, h, wide=0.075, thick=0.009, up=(0, 1, 0)):
    """들보를 두른 쇠띠와 못. `at`은 들보의 가운데다."""
    a, b = w / 2 + 0.010, h / 2 + 0.010
    out = [block(2 * a + thick, wide, thick, "Iron").move(0, 0, s * b) for s in (-1, 1)] + [block(thick, wide, 2 * b, "Iron").move(s * a, 0, 0) for s in (-1, 1)]
    out += [block(0.030, 0.030, 0.016, "Iron").spin(45, "z").move(s * w * 0.24, 0, s * (b + 0.008)) for s in (-1, 1)]
    return join(out).turn(v.basis(along, up), at)


def splinters(b, along, w, h, long=0.45, count=6, up=(0, 1, 0)):
    """부러진 끝의 가시. 결을 따라 길고 짧게 쪼개졌다."""
    out = []
    for k in range(count):
        a, c = w / count * 1.7, h * dice.uniform(0.35, 0.95)
        x, z = (k + 0.5) / count * w - w / 2, dice.uniform(-1, 1) * (h - c) / 2
        high = long * dice.uniform(0.15, 1.0)
        m = block(a, high + 0.25, c, "Oak").move(0, (high + 0.25) / 2 - 0.25, 0)
        t = np.clip(m.p[..., 1:2] / high, 0, 1)
        lean = np.array((dice.normal(0, 0.12) * high, 0, dice.uniform(-0.5, 0.5) * c))
        m.p = m.p * (1 - t * (0.85, 0, 0.88)) + t * lean + (x, 0, z)
        out.append(smooth(m, 30).tint(*(GREY * dice.uniform(0.85, 1.25))))
    return join(out).turn(v.basis(along, up), b)


def snapped(a, b, w, h, long=0.45, up=(0, 1, 0), **more):
    """`b` 쪽이 부러진 들보."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    return join([timber(a, b, w, h, up=up, **more), splinters(b, b - a, w * 0.96, h * 0.96, long, up=up)])


def mast(foot, top, w, up=(0, 0, 1), pad=True):
    """바닥에서 솟은 기둥. 5m마다 비스듬히 잇고 쇠띠로 묶었다."""
    foot, top = np.asarray(foot, float), np.asarray(top, float)
    d = top - foot
    long = np.linalg.norm(d)
    n = max(1, round(long / 6.0))
    out = []
    for k in range(n):
        a, b = foot + d * k / n, foot + d * (k + 1) / n
        out.append(timber(a - d / long * 0.04 * (k > 0), b, w * (1 - 0.03 * (k % 2)), w, "Oak", up, 0))
        if k:
            out += [strap(a + d / long * o, d, w, w, up=up) for o in (-0.22, 0.22)]
    if pad:
        out += [g.stone(w + 0.42, 0.34, w + 0.40, 60).spin(dice.uniform(0, 90)).move(foot[0], foot[1] + 0.08, foot[2]), block(w + 0.05, 0.20, w + 0.05, "Iron").move(foot[0], foot[1] + 0.36, foot[2])]
    return join(out)


# --- 널길 ------------------------------------------------------------------------

def boards(s0, s1, x0, x1, broken=(False, False)):
    """가로로 깐 헌 널. 곧게 짓고, 밟은 가운데는 닳아 매끈하다. `broken`인 끝에서는 저마다 다르게 부러졌다."""
    out, s = [], s0
    while s < s1 - 0.02:
        w = min(dice.uniform(0.24, 0.37), s1 - s)
        w = w if s1 - s - w > 0.12 else s1 - s
        near = (broken[0] and s - s0 < 0.5) or (broken[1] and s1 - s - w < 0.3)
        a, b = x0 - dice.uniform(-0.02, 0.17), x1 + dice.uniform(-0.02, 0.17)
        y = -0.045 + dice.uniform(-0.012, 0.004)
        tilt = dice.normal(0, 0.004)
        way = dice.random() < 0.5
        ends = ((a, y - tilt, s + w / 2), (b, y + tilt, s + w / 2 + dice.normal(0, 0.008)))
        if near and dice.random() < 0.65:  # 반만 남은 널
            keep = dice.uniform(0.45, 0.8)
            p, q = (np.array(e) for e in (ends if way else ends[::-1]))
            out.append(snapped(p, p + (q - p) * keep, w - 0.014, 0.085, 0.35, slot="Oak", tone=dice.uniform(0.72, 0.9)))
        elif dice.random() < 0.35 and b - a > 3:  # 짧은 널 두 장을 이은 줄
            k = dice.uniform(0.25, 0.75)
            c = np.array(ends[0]) * (1 - k) + np.array(ends[1]) * k
            out += [plank(e, c + (o, dice.uniform(-0.008, 0.004), 0), w - dice.uniform(0.008, 0.022)) for e, o in zip(ends, (-0.008, 0.008))]
        else:
            out.append(plank(*(ends if way else ends[::-1]), w - dice.uniform(0.008, 0.022)))
        for x in (-1.95, -0.65, 0.65, 1.95):  # 못
            if a < x < b and dice.random() < 0.55 and not near:
                out.append(g.quads([(x + 0.014 * c, 0.0045, s + w / 2 + 0.014 * e) for c, e in ((-1, -1), (-1, 1), (1, 1), (1, -1))], [(0, 1, 2, 3)], "Iron", [(0.1, 0.1), (0.1, 0.13), (0.13, 0.13), (0.13, 0.1)]).tint(0.5))
        s += w
    return join(out)


def carried(s0, s1, spots, broken=(False, False)):
    """널을 받친 장선과 가로 들보. 부러진 끝에서는 장선이 저마다 다른 길이로 튀어나왔다."""
    out = []
    cuts = sorted({s0, *(s for s in spots if s0 + 0.5 < s < s1 - 0.5), s1})
    cuts = [c for a, b in zip(cuts, cuts[1:]) for c in np.linspace(a, b, max(1, math.ceil((b - a) / 3.2)) + 1)[:-1]] + [s1]
    for x in (-2.05, -0.70, 0.70, 2.05):
        for k, (a, b) in enumerate(zip(cuts, cuts[1:])):
            w, y = dice.uniform(0.15, 0.19), -0.225 + dice.normal(0, 0.008)
            first, last = broken[0] and k == 0, broken[1] and k == len(cuts) - 2
            p, q = np.array((x + dice.normal(0, 0.02), y, a - 0.12)), np.array((x + dice.normal(0, 0.02), y, b + 0.12))
            if first:
                p[2] -= dice.uniform(0.0, 0.9)
                p[1] -= 0.05
                out.append(snapped(q, p, w, 0.26))
            elif last:
                q[2] += dice.uniform(0.0, 0.9)
                q[1] -= 0.05
                out.append(snapped(p, q, w, 0.26))
            else:
                out.append(timber(p, q, w, 0.27, detail=3))
    for s in spots:
        out.append(timber((-2.75, -0.50, s), (2.75, -0.50, s + dice.normal(0, 0.02)), 0.27, 0.30, "Oak", detail=0))
        out += [strap((x, -0.50, s), (1, 0, 0), 0.27, 0.30) for x in (-2.2, 2.2)]
    return join(out)


def deck(s0, s1, broken=(False, False), piers=(), extra=()):
    """고리의 널길 한 토막. 원점은 방의 가운데다. 기둥과 들보의 자리는 규칙의 `posts`와 `beams`다."""
    spots = [s for s in POSTS if s0 - 0.5 < s < s1 + 0.5]
    rise = lambda s: level(np.clip(s, s0, s1 - 1e-6))  # 튀어나온 장선이 다음 토막의 높이로 뛰지 않는다
    parts = [bent(boards(s0, s1, -HALF, HALF, broken), rise), bent(carried(s0, s1, spots, broken), rise)]
    for s in spots:
        y = float(rise(s))
        _, front, left = on(s)
        for x in (-2.2, 2.2)[:1 if s in CLEAR else 2]:
            foot, top = reach(s, x, FLOOR), reach(s, x, y - 0.45)
            parts.append(mast(foot, top, 0.30, (front[0], 0, front[1])))
            for e in (-1, 1):  # 까치발
                if s0 < s + e * 1.3 < s1 and dice.random() < 0.8:
                    parts.append(timber(reach(s, x, y - 1.75), reach(s + e * 1.2, x * 0.97, float(rise(s + e * 1.2)) - 0.42), 0.13, 0.15, detail=0))
        if s in TIED:
            a = reach(s, HALF - 0.6, y - 0.52)
            r = math.hypot(a[0], a[2])
            b = np.array((a[0] / r * (WALL + 0.3), a[1], a[2] / r * (WALL + 0.3)))
            parts += [timber(a, b, 0.25, 0.29, "Oak", detail=0), strap(a + (b - a) * 0.12, b - a, 0.25, 0.29)]
            out = np.array((b[0], 0, b[2])) / (WALL + 0.3)
            parts.append(timber(b - out * 1.9 + (0, -0.08, 0), b - out * 0.35 - (0, 1.75, 0), 0.17, 0.19))
            parts.append(g.set_(g.stone(0.62, 0.36, 0.70, 60), b - out * 0.42 - (0, 1.92, 0), np.cross((0, 1, 0), out)))
            parts.append(g.set_(g.stone(0.56, 0.24, 0.60, 60), b - out * 0.40 - (0, 0.28, 0), np.cross((0, 1, 0), out)))
    for s, top in piers:  # 매끈한 턱을 받친 돌기둥
        parts.append(pier(s, top))
    parts += list(extra)
    return dusty(join(parts), 320 + round(s0), soot=0.35, far=0.7, rays=20, dark=0.22)


def pier(s, top):
    """턱의 밑에서 바닥까지 내려온 돌기둥."""
    _, front, left = on(s + 0.2)
    turn = np.array(((left[0], 0, front[0]), (0, 1, 0), (left[1], 0, front[1])))
    at = reach(s, 0, 0)
    high, out = top - FLOOR, []
    w, d = 2.36, 1.75
    v.COURSE, v.STONE = 0.62, 0.75
    path = v.line((-w, 0.05), (-w, d), (w, d), (w, 0.05), (-w, 0.05))
    path = (path[0][::-1], -path[1][::-1]) if path[1][1] @ (path[0][1] - (0, d / 2)) < 0 else path
    out.append(g.core(path, 0, lambda s: high, 330 + round(s), 0.5, 0))
    at_ = g.run(path)
    bends = [at_[k] for k in range(1, len(at_) - 1) if (path[0][k] - path[0][k - 1]) @ (path[0][k + 1] - path[0][k]) < 1e-3]
    out.append(clad(path, 0.02, lambda s: high, course=(0.55, 0.85), long=(0.7, 1.5), breaks=bends))  # 위의 턱과 같은 돌이다
    m = join(out)
    m.p[..., 1] = np.minimum(m.p[..., 1], high)
    return m.move(0, FLOOR, 0).turn(turn, at)


def first_deck():
    """홍예의 턱에서 첫 널길까지. 뜀 고리가 걸린 팔이 벽 쪽에서 나왔다."""
    s = LOOPS[0]
    arm = LOOPS[1]
    post = [timber((2.62, -0.6, s), (2.62, arm + 0.45, s), 0.17, 0.17, "Oak", (0, 0, 1)), timber((2.95, arm, s), (-0.25, arm + 0.05, s), 0.13, 0.16, "Oak"),
            timber((2.62, arm - 1.0, s), (1.55, arm - 0.02, s), 0.09, 0.10), strap((2.62, arm, s), (0, 1, 0), 0.17, 0.17, 0.10, up=(0, 0, 1)), strap((0.0, arm + 0.045, s), (1, 0, 0), 0.13, 0.16)]
    p0, front, left = on(0.0)  # 홍예에서 고리로 굽어 드는 데는 부챗살로 깐다
    turn = math.acos(front @ GOAL)
    middle = p0 + left * BEND_IN
    out = []
    n = round(turn * (BEND_IN + 1.6) / 0.30)
    for k in range(n):
        q = turn * (k + 0.5) / n
        d = p0 - middle
        d = np.array((d[0] * math.cos(q) - d[1] * math.sin(q), d[0] * math.sin(q) + d[1] * math.cos(q)))
        d = d / np.linalg.norm(d)
        side = np.array((-d[1], d[0]))
        wide = (BEND_IN + HALF) * turn / n
        y = -0.045 + dice.uniform(-0.012, 0.003)
        m = plank((0, 0, 0), (2 * HALF + dice.uniform(0.05, 0.2), 0, 0), wide - 0.014)
        m.p[..., 2] *= (BEND_IN - HALF + m.p[..., 0]) / (BEND_IN + HALF)
        out.append(m.turn(np.array(((d[0], 0, -side[0]), (0, 1, 0), (d[1], 0, -side[1]))) if d[0] * -side[1] + side[0] * d[1] > 0 else np.array(((d[0], 0, side[0]), (0, 1, 0), (d[1], 0, side[1]))), (*(middle + d * (BEND_IN - HALF - 0.05)), 0)[:1] + (y,) + ((middle + d * (BEND_IN - HALF - 0.05))[1],)))
    start = p0 - middle
    start = np.array((start[0] * math.cos(turn) - start[1] * math.sin(turn), start[0] * math.sin(turn) + start[1] * math.cos(turn))) + middle
    goal = np.array((GOAL[0], 0, GOAL[1]))
    side = np.array((SIDE[0], 0, SIDE[1]))
    base = np.array((start[0], 0, start[1]))
    gone, reach_ = 0.0, start @ GOAL - PORCH
    while gone < reach_ - 0.02:  # 곧은 데
        w = min(dice.uniform(0.25, 0.36), reach_ - gone)
        c = base - goal * (gone + w / 2) + (0, -0.045 + dice.uniform(-0.012, 0.003), 0)
        out.append(plank(c - side * (HALF + dice.uniform(0, 0.14)), c + side * (HALF + dice.uniform(0, 0.14)), w - 0.014))
        gone += w
    for x in (-2.0, -0.7, 0.7, 2.0):  # 굽이를 따라 이은 장선
        path = [base - goal * reach_ + side * x + (0, -0.225, 0), base + side * x + (0, -0.225, 0)]
        for q in np.linspace(turn, 0, 4)[1:]:
            d = p0 - middle
            d = np.array((d[0] * math.cos(q) - d[1] * math.sin(q), d[0] * math.sin(q) + d[1] * math.cos(q)))
            path.append(np.array(((middle + d * (1 - x / BEND_IN))[0], -0.225, (middle + d * (1 - x / BEND_IN))[1])))
        out += [timber(a, b + (b - a) * 0.03, 0.17, 0.27) for a, b in zip(path, path[1:])]
    c = base - (0, 0.50, 0)
    out.append(timber(c - side * 2.75, c + side * 2.75, 0.27, 0.30, "Oak"))
    for s_ in (-2.2, 2.2):
        out.append(mast(base + side * s_ + (0, FLOOR, 0), base + side * s_ - (0, 0.45, 0), 0.30, goal))
    return deck(0.0, DECKS[0][1], extra=[*out, bent(join(post), level)])


def third_deck():
    """긴 틈의 건너편에서 끊긴 층계까지. 벽 쪽 널은 더 길게 남았다."""
    a, b = PLANK
    more = [boards(a, DECKS[2][0], 0.0, HALF, (True, False)), *[snapped((x, -0.225, DECKS[2][0] + 0.4), (x, -0.27, a - e), 0.18, 0.26) for x, e in ((0.35, 0.1), (1.25, 0.5), (2.15, 0.25))]]
    more.append(timber((-0.15, -0.44, 31.4), (2.75, -0.44, 31.4), 0.20, 0.18, "Oak"))
    return deck(DECKS[2][0], DECKS[2][1], (True, True), extra=[bent(join(more), lambda s: np.full_like(s, DECKS[2][2]))])


def fourth_deck():
    """두 번째 턱의 위. 작은 뭉치가 걸린 높은 기둥이 안쪽 허공에 섰다."""
    s = 80.0
    foot, top = reach(s, -4.8, FLOOR), reach(s, -4.8, HOIST)
    _, front, left = on(s)
    over = reach(s, -3.15, HOIST - 0.18)
    up = (front[0], 0, front[1])
    back = np.array((-left[0], 0, -left[1]))
    parts = [mast(foot, top, 0.32, up), timber(top + back * 0.7 - (0, 0.18, 0), over, 0.18, 0.24, "Oak"), timber(top - (0, 1.55, 0), top - back * 1.0 - (0, 0.30, 0), 0.12, 0.13), strap(top - (0, 0.18, 0), (0, 1, 0), 0.32, 0.32, 0.28, up=up)]
    axle = reach(s, -3.4, HOIST - 0.42)
    sheave = join([g.lathe([(-0.035, 0), (-0.035, 0.13), (-0.012, 0.105), (0.012, 0.105), (0.035, 0.13), (0.035, 0)], "Oak", 16)] + [block(0.05, 0.42, 0.016, "Iron").move(0, 0.10, z) for z in (-0.055, 0.055)] + [g.rod((0, 0, -0.08), (0, 0, 0.08), 0.017)])
    parts.append(sheave.turn(np.array(((left[0], 0, front[0]), (0, 1, 0), (left[1], 0, front[1]))), axle))
    # 줄을 매는 쇠와, 기둥에서 널길로 건너간 버팀목
    for y in (3.0, 7.55):
        parts.append(timber(reach(s, -4.8, y), reach(s, -2.2, y - 0.1 if y > 5 else 6.2), 0.16, 0.18))
    return deck(DECKS[3][0], DECKS[3][1], piers=((DECKS[3][0], 3.0),), extra=parts)


def last_deck():
    """비탈과, 허공으로 난 뛰어내리는 마루."""
    a, b = DECKS[5][0], END
    return deck(a, b, piers=((a, 7.5),))


def face():
    """두 번 뛰어야 오르는 매끈한 돌턱. 발치의 가운데가 원점이고 오는 사람(-z)을 본다."""
    w, h, d = FACE
    out, y = [], 0.0
    for k, tall in enumerate(np.diff(g.split(h - 0.30, 0.55, 0.85))):
        for a, b in zip((x := g.split(w, 0.7, 1.5) - w / 2), x[1:]):
            out.append(g.stone(b - a - 0.007, tall - 0.006, d - 0.05, 80, 0.012, 0.05, 4, "Hewn").move((a + b) / 2, y + tall / 2, d / 2 - 0.05 - 0.18 + dice.uniform(-0.006, 0.006) + 0.02))
        y += tall
    for a, b in zip((x := g.split(w, 0.9, 1.7) - w / 2), x[1:]):  # 발에 닳은 갓돌
        m = g.stone(b - a - 0.008, 0.31, d + 0.05, 150, 0.045, 0.10, 6, "Hewn").move((a + b) / 2, h - 0.165, d / 2 - 0.18)
        m.p[..., 1] -= 0.035 * np.exp(-(((m.p[..., 0] - 0.2) / 1.1) ** 2)) * (m.p[..., 1] > h - 0.1)
        out.append(m)
    out.append(g.skinned(block(w - 0.1, h - 0.1, d - 0.25), "Rubble").move(0, h / 2, d / 2 - 0.15).tint(0.5))
    return dusty(join(out), 340, soot=0, dust=0.5, far=0.5, dark=0.3)


# --- 탑 --------------------------------------------------------------------------

def inward(a0, a1, r=None):
    """벽의 안낯을 따라가는 길. 안에서 볼 때 왼쪽에서 오른쪽으로 돈다."""
    p, w = g.arc(r or WALL, a0, a1)
    return p[::-1], -w[::-1]


def on_wall(a, y, deep=0.0, r=None):
    """벽 안낯의 자리와, 안을 보는 쪽과, 안에서 본 오른쪽."""
    way = g.spot(1.0, a)
    return way * ((r or WALL) + deep) + (0, y, 0), -way, np.cross((0, 1, 0), -way)


def clad(path, base, top, keep=None, holes=(), course=(0.40, 0.84), long=(0.65, 1.8), deep=(0.0, 0.04), breaks=(), shut=False):
    """닳은 돌을 단으로 쌓은 겉돌. 돌 하나가 세모 열이다. `path`는 (자리, 겉을 보는 쪽)이고 `shut`이면 처음과 끝이 맞물린다.

    `keep(자리)`가 0보다 작은 돌은 떨어져 나갔고 0에 가까우면 깨져 들어갔다. `holes`는 (s, 높이에서의 반폭, y0, y1)이다."""
    at = g.run(path)
    total, cells, y = at[-1], [], base
    folds = [0, *breaks, total]
    while y < max(top(s) for s in at):
        high = dice.uniform(*course)
        cuts = [g.split(total, *long) + dice.uniform(0, total)] if shut else [a + g.split(b - a, *long) for a, b in zip(folds, folds[1:])]
        for cut_ in cuts:
            for s0, s1 in zip(cut_, cut_[1:]):
                split_ = (y + high * dice.uniform(0.4, 0.6),) if high > 0.5 and dice.random() < 0.10 else ()
                cells += [(s0, s1, a, b) for a, b in zip((y, *split_), (*split_, y + high))]
        y += high
    s0, s1, y0, y1 = np.array(cells).T
    y1 = np.minimum(y1, [top(q % total) for q in (s0 + s1) / 2])
    for s, half, low, up in holes:  # 뚫린 데로 비어져 나온 돌은 그 테에서 잘린다
        c = (s0 + s1) / 2
        turn = np.round((c - s) / total) * total * shut
        s0, s1, c = s0 - turn, s1 - turn, c - turn
        w = np.array([half(q) for q in y0])
        hit = (y1 > low) & (y0 < up)
        s0, s1 = np.where(hit & (c >= s), np.maximum(s0, s + w), s0), np.where(hit & (c < s), np.minimum(s1, s - w), s1)
    fine = (s1 - s0 > 0.16) & (y1 - y0 > 0.10)
    s0, s1, y0, y1 = s0[fine], s1[fine], y0[fine], y1[fine]
    n = len(s0)
    place = lambda s, k: np.stack([np.interp(s % total if shut else s, at, path[k][:, c]) for c in (0, 1)], -1)
    left = np.ones(n) if keep is None else keep(np.insert(place((s0 + s1) / 2, 0), 1, (y0 + y1) / 2, axis=1))
    a, b = np.array((-1.0, 1, 1, -1)), np.array((-1.0, -1, 1, 1))
    s, y = np.where(a < 0, s0[:, None], s1[:, None]), np.where(b < 0, y0[:, None], y1[:, None])
    size = np.minimum(s1 - s0, y1 - y0)[:, None]
    soft = lambda: np.minimum(dice.uniform(0.008, 0.034, (n, 4)) + (dice.random((n, 4)) < 0.18) * dice.uniform(0.02, 0.13, (n, 4)), size * 0.3)  # 귀가 떨어진 돌
    o = dice.uniform(*deep, (n, 1)) + dice.normal(0, 0.007, (n, 4)) - ((left < 0.14) * dice.uniform(0.02, 0.09, n))[:, None]
    s = np.concatenate([s - a * soft(), s - a * 0.004], 1)
    y = np.concatenate([y - b * soft(), y - b * 0.004], 1)
    o = np.concatenate([o, np.full((n, 4), -0.085)], 1)
    a, b = np.tile(a, 2), np.tile(b, 2)
    way, xz = place(s, 1), place(s, 0)
    way = way / np.linalg.norm(way, axis=-1, keepdims=True)
    p = np.stack([xz[..., 0] + way[..., 0] * o, y, xz[..., 1] + way[..., 1] * o], -1)
    p[..., 1] += 0.06 * g.solid_noise(p, 0.19, 301) + 0.02 * g.solid_noise(p, 0.8, 302)  # 벽이 내려앉아 단이 물결친다
    along = place(s + 0.05, 0) - place(s - 0.05, 0)
    along /= np.maximum(np.linalg.norm(along, axis=-1, keepdims=True), 1e-9)
    rim = np.arange(8) > 3
    out, over = np.where(rim, 0.5, 1.0)[:, None], np.where(rim, 0.85, 0.13)
    lean = dice.normal(0, 0.04, (n, 1, 2))
    normal = np.insert(way * out + along * (a * over + lean[..., 0])[..., None], 1, b * over + lean[..., 1], axis=2)
    normal /= np.linalg.norm(normal, axis=-1, keepdims=True)
    # 돌마다 그림의 다른 데를, 저마다 돌리고 뒤집어 쓴다
    flat, turn = np.stack([s + a * rim * 0.08, -y - b * rim * 0.08], -1) / g.SCALE["Hewn"], dice.integers(0, 4, n) * math.pi / 2
    flat[..., 0] *= dice.choice((-1, 1), (n, 1))
    c, d = np.round(np.cos(turn))[:, None], np.round(np.sin(turn))[:, None]
    uv = np.stack([flat[..., 0] * c - flat[..., 1] * d, flat[..., 0] * d + flat[..., 1] * c], -1) + dice.random((n, 1, 2))
    warm = dice.normal(0, 0.02, n)
    shade = (dice.uniform(0.70, 0.88, n) * np.where(dice.random(n) < 0.06, 0.82, 1))[:, None, None] * np.stack([1 + warm, 1 + 0 * warm, 1 - warm], 1)[:, None] * np.where(rim, 0.60, 1.0)[:, None]
    tri = np.array([(0, 1, 2), (0, 2, 3)] + [t for k in range(4) for t in ((k + 4, (k + 1) % 4 + 4, (k + 1) % 4), (k + 4, (k + 1) % 4, k))])
    take = lambda q: q[left > 0][:, tri].reshape(-1, 3, q.shape[-1])
    m = Mesh(take(p), take(normal), take(uv), v.SLOTS.index("Hewn"), take(shade))
    if (np.cross(m.p[0, 1] - m.p[0, 0], m.p[0, 2] - m.p[0, 0]) @ m.n[0, 0]) < 0:
        for key in "pnuc":
            setattr(m, key, getattr(m, key)[:, ::-1])
    return m


SHELL = None


def shell():
    """탑의 벽 한 바퀴의 속과 겉돌. 네 쪽으로 나누어도 돌이 맞물리게 한 번에 짓는다. (속, 겉돌)을 준다."""
    global dice
    mine, dice = dice, np.random.default_rng(1503)
    path = inward(45.0, 405.0)
    s_of = lambda a: (405 - a if a > 45 else 45 - a) / 360 * g.run(path)[-1]
    # 홍예돌의 둥근 겉까지 벽의 돌이 다가선다
    curve = lambda r, y0, w: lambda y: w if y < y0 else math.sqrt(max(r * r - (y - y0) ** 2, 0))
    spring = ARCH[1] - ARCH[0]
    doors = [(s_of(336), curve(3.36, spring, 3.62), -0.3, spring + 3.36), (s_of(156), curve(3.40, SILL + 5.48, 3.66), SILL - 0.1, SILL + 8.88)]
    small = [(s_of(a), y, 0, w + 0.24) for a, y, w in SLITS] + [(s_of(a), y, 2, 0.62) for a, y in BLIND]
    # 속벽은 칸으로만 비므로, 남은 칸이 문으로 비어져 나오지 않게 반 칸 넓게 비우고 문틀의 뒤채움이 메운다
    holes = [(s_of(156) - 3.8, s_of(156) + 3.8, SILL - 0.5, SILL + 8.5, 0), (s_of(336) - 3.7, s_of(336) + 3.7, -0.7, 8.5, 0)]
    v.STONE, v.COURSE = 1.25, 1.0
    holes += [(s - w, s + w, y - 1.15, y + 1.2, k) for s, y, k, w in small]
    core = g.core(path, FLOOR - 0.1, lambda s: HEAD + 0.4, 350, 0.9, 0, holes)
    v.STONE, v.COURSE = 1.41, 2.0  # 바깥 낯은 거의 보이지 않아 성기다
    back = g.arc(WALL + 0.9, 45.0, 405.0)
    total = g.run(back)[-1]
    core = join([core, g.core(back, FLOOR - 0.1, lambda s: HEAD + 0.4, 349, 0.5, 0, [(total * (1 - b / g.run(path)[-1]), total * (1 - a / g.run(path)[-1]), y0, y1, 0) for a, b, y0, y1, k in holes if k == 0])])
    stain = g.spot(WALL, STAIN[0], STAIN[1])  # 짜다 만 그물의 뒤는 성한 벽이다
    core.c = np.where(core.c.max((1, 2), keepdims=True) < 0.2, core.c, 0.8)  # 칸마다 다른 색을 지우면 이웃한 정점이 합쳐진다. 얼룩은 `sooty`가 칠한다
    keep = lambda p: 0.52 + 2 * ease(5.0, 3.0, np.linalg.norm(p - stain, axis=1)) + 0.80 * g.solid_noise(p, 0.16, 351) + 0.40 * g.solid_noise(p, 0.55, 352) + dice.normal(0, 0.05, len(p)) - (dice.random(len(p)) < 0.012)
    stones = clad(path, FLOOR, lambda s: HEAD + 0.2, keep, doors + [(s, lambda q, w=w + 0.18: w, y - 1.42, y + 1.52) for s, y, _, w in small], (0.30, 0.98), (0.55, 2.3), shut=True)
    dice = mine
    return core, stones


def wall(middle):
    """탑의 벽 한 쪽. 원점은 방의 가운데의 높이 12다. 안팎의 두 낯이 다 있다."""
    global SHELL
    SHELL = SHELL or shell()
    a0, a1 = middle - 45.0, middle + 45.0
    mine = lambda p: np.abs((np.degrees(np.arctan2(-p[:, 2], p[:, 0])) - middle + 180) % 360 - 180) <= 45
    core, stones = SHELL
    parts = [core[mine(core.p.mean(1))], stones[np.repeat(mine(stones.p.reshape(-1, 30, 3).mean(1)), 10)]]
    slits = [s for s in SLITS if a0 < s[0] < a1]
    blind = [(y, a) for a, y in BLIND if a0 < (a - middle + 180) % 360 - 180 + middle < a1]  # 막힌 창: 밖이 벽이라 어둡다
    v.STONE, v.COURSE = 0.72, 0.56
    parts += [slit(*s) for s in slits]
    for y, a in blind:
        c, way, right = on_wall(a, y)
        for side in (-1, 1):
            for k in range(3):
                parts.append(g.set_(g.stone(0.34 + 0.2 * (k % 2), 0.74, 0.5, 30), c + right * side * (0.72 + 0.1 * (k % 2)) + (0, -0.75 + 0.75 * k, 0) - way * 0.16, right))
        parts += [g.set_(g.stone(1.9, 0.36, 0.55, 40), c + (0, 1.32, 0) - way * 0.15, right), g.set_(g.stone(1.8, 0.26, 0.7, 40), c - (0, 1.28, 0) - way * 0.12, right)]
    # 옛 층마루가 얹혔던 내민돌 줄과, 그 밑의 들보 구멍과, 썩다 남은 들보
    lit = lambda a, y: any(abs((a - q + 180) % 360 - 180) * WALL * TAU / 360 < 2.2 and abs(y - h) < 2.0 for q, h, _ in SLITS)
    for y in LEDGES:
        a = a0 + dice.uniform(0.6, 1.4)
        while a < a1 - 0.4:
            w = dice.uniform(1.0, 1.9)
            step = math.degrees(w / WALL)
            c, way, right = on_wall(a + step / 2, y)
            a += step
            if dice.random() < 0.14 or any(abs((a - 156 + 180) % 360 - 180) * WALL * TAU / 360 < 4.4 and SILL - 1 < y for _ in (0,)) or any(abs((a - 336 + 180) % 360 - 180) * WALL * TAU / 360 < 4.6 and y < 9.5 for _ in (0,)) or lit(a - step / 2, y):
                continue
            parts.append(g.set_(g.stone(w - 0.015, 0.27, 0.62, 30, 0.03, 0.12), c + way * (0.02 + dice.uniform(-0.03, 0.02)), right))
        for a in np.arange(a0 + 2, a1 - 1, 5.5):
            a += dice.uniform(-0.7, 0.7)
            c, way, right = on_wall(a, y - 0.42)
            if any(abs((a - q + 180) % 360 - 180) * WALL * TAU / 360 < 5 for q in (156, 336)) or lit(a, y):
                continue
            if dice.random() < 0.55:
                parts.append(g.set_(g.skinned(block(0.36, 0.40, 0.10), "Rubble").tint(0.06), c + way * 0.02, right))
            else:
                parts.append(snapped(c - way * 0.4, c + way * dice.uniform(0.08, 0.5) - (0, dice.uniform(0, 0.08), 0), 0.27, 0.30, 0.13, slot="Oak", tone=1.0, detail=0))
    # 문으로 오르던 돌층계의 그루터기
    for q0, q1, y0, y1 in STUMPS:
        for k, (q, y) in enumerate(zip(np.linspace(q0, q1, 11), np.linspace(y0, y1, 11))):
            if not a0 <= q < a1:
                continue
            c, way, right = on_wall(q, y)
            out = dice.uniform(0.32, 0.46) if dice.random() < 0.9 else 0.05
            m = g.stone(1.06, 0.33, out + 0.5, 90, 0.03, 0.20, 9)
            parts.append(g.set_(m, c + way * (out - 0.5) / 2, right))
            if k % 3 == 1:
                parts.append(g.set_(g.stone(0.34, 0.34, 0.34, 36), c + way * 0.04 - (0, 0.28, 0), right))
    m = join(parts)
    return sooty(m).move(0, -12.0, 0)


def slit(a, y, neck):
    """볕이 드는 창. 안은 넓고 밖은 좁으며, 볕이 옆낯에 걸리지 않게 해 쪽으로 비스듬히 뚫렸다. 창의 가운데가 (a, y)다."""
    c, way, right = on_wall(a, y)
    up = np.array((0, 1.0, 0))
    wide, far = neck + 0.20, 0.80  # 안의 반폭과 깊이
    sun = -np.array((GOAL[0], 0, GOAL[1]))
    lean = -right * (sun @ right) / (sun @ way)  # 한 걸음 나갈 때마다 해 쪽으로 비키는 만큼
    out = [g.set_(g.stone(5.6, 5.4, 1.7, 220, 0.25, 0.8, 16, "Rubble"), c + (lean - way) * 3.6 - up * 2.9, right).tint(0.9)]  # 창 너머의 바위. 볕은 그 위로 든다
    for side in (-1, 1):  # 안으로 벌어진 옆낯
        near, off = c + right * side * wide, c + right * side * neck + (lean - way) * far
        long = np.linalg.norm(off - near)
        d = (off - near) / long
        for h0, h1 in zip((q := g.split(2.3, 0.4, 0.65) - 1.2), q[1:]):
            face_ = np.cross(up, d) * side
            face_ = face_ if face_ @ right * side < 0 else -face_
            out.append(g.set_(g.stone(long + 0.12, h1 - h0 - 0.01, 0.30, 36, 0.02, 0.06), (near + off) / 2 + up * (h0 + h1) / 2 - face_ * 0.15, d))
    out += [g.set_(g.stone(2 * wide + 1.0, 0.24, far + 0.1, 40, 0.03, 0.08), c + up * h + (lean - way) * far / 2, right) for h in (-1.12, 1.16)]
    for side in (-1, 1):
        h = -1.2
        k = 0
        while h < 1.1:
            tall = min(dice.uniform(0.40, 0.60), 1.2 - h)
            w = 0.62 if k % 2 else 0.40
            out.append(g.set_(g.stone(w, tall - 0.01, 0.42, 50), c + right * side * (wide + w / 2) + up * (h + tall / 2) - way * 0.12, right))
            h, k = h + tall, k + 1
    out += [g.set_(g.stone(2 * wide + 0.8, 0.42, 0.5, 60), c + up * 1.38 - way * 0.15, right), g.set_(g.stone(2 * wide + 0.6, 0.22, 0.72, 60, 0.04), c - up * 1.28 - way * 0.08, right)]
    # 바깥벽을 메워 창만 남긴다
    for x0, x1, h0, h1 in ((-2.6, -neck, -2.0, 2.0), (neck, 2.6, -2.0, 2.0), (-neck, neck, 0.98, 2.0), (-neck, neck, -2.0, -0.98)):
        out.append(g.set_(g.skinned(block(x1 - x0, h1 - h0, 0.30), "Rubble").tint(0.6), c + right * (x0 + x1) / 2 + up * (h0 + h1) / 2 + (lean - way) * 0.86, right))
    bars = c + (lean - way) * 0.62  # 창살
    out += [g.rod(bars + up * h - right * (neck + 0.2), bars + up * h + right * (neck + 0.2), 0.022) for h in (-0.36, 0.36)] + [g.rod(bars - up * 1.05, bars + up * 1.05, 0.022)]
    return join(out)


def sooty(m):
    """벽의 세월: 새어 흐른 물자국, 넓은 얼룩, 바닥과 천장으로 갈수록 짙은 때. 네 벽의 이음매에서 끊기지 않게 공간에서 잰다."""
    y = m.p[..., 1]
    wide, some = 1.5 * g.solid_noise(m.p, 0.14, 360), 1.4 * g.solid_noise(m.p, 0.5, 361)
    run = 1.0 * g.solid_noise(m.p * (1, 0.07, 1), 0.9, 362) + 0.6 * g.solid_noise(m.p * (1, 0.05, 1), 2.6, 363)
    side = 1 - ease(0.4, 0.8, np.abs(m.n[..., 1]))
    g.blend(m, 0.5 + 0.55 * wide + 0.25 * some, (0.74, 0.73, 0.72))
    g.blend(m, ease(0.05, 0.7, run) * side * 0.75, (0.45, 0.44, 0.42))
    g.blend(m, ease(0.3, 0.85, -run) * side * 0.4, (1.22, 1.20, 1.14))
    g.blend(m, ease(22, 33, y) * 0.7, (0.62, 0.59, 0.56))
    g.blend(m, 1 - ease(FLOOR, FLOOR + 5, y + 1.5 * some), (0.60, 0.59, 0.55))
    g.blend(m, ease(0.5, 0.95, m.n[..., 1]) * 0.6, (1.2, 1.18, 1.12))
    # 부러진 돌층계의 뒤에 남은 자국과, 등잔 그을음이 밴 자리
    a = np.degrees(np.arctan2(-m.p[..., 2], m.p[..., 0])) % 360
    for q0, q1, y0, y1 in STUMPS:
        t = (a - q0) / (q1 - q0)
        off = y - (y0 + (y1 - y0) * t) + 0.35 * some
        g.blend(m, ease(-0.08, 0.0, t) * ease(1.08, 1.0, t) * ease(-0.75, -0.35, off) * ease(1.5, 0.5, off) * 0.85, (0.46, 0.45, 0.43))
    away = np.hypot(np.radians(a - STAIN[0]) * WALL, (y - STAIN[1]) * 0.95) + 0.5 * some
    g.blend(m, ease(STAIN[2] + 0.6, STAIN[2] - 2.6, away) * 0.50, (0.50, 0.49, 0.46))
    m.c = np.clip(m.c, 0, 1)
    return m


def roof(half):
    """원뿔 지붕의 반쪽 속. 원점은 방의 가운데의 높이 32다. 서까래와 두 겹의 도리와 널이 보이고, 겉도 막혔다."""
    q0 = 0.0 if half == 0 else 180.0
    at = lambda r, a, lift=0.0: g.spot(r, a, 0.15 + PEAK * (1 - r / (WALL + 0.6)) + lift)
    parts, n = [], 16
    step = 180 / n
    rows = [WALL + 0.6]
    while rows[-1] > 0.9:
        rows.append(max(rows[-1] - dice.uniform(0.42, 0.60), 0.4))
    p, uv, tone, faces = [], [], [], []
    for k in range(n):  # 서까래 사이에 가로로 댄 지붕널
        for r0, r1 in zip(rows, rows[1:]):
            if r0 < 3 and k % 2:
                continue
            wide = step * (2 if r0 < 3 else 1)
            a, b = q0 + k * step, q0 + k * step + wide
            lift, sag, first = dice.uniform(0.30, 0.335), dice.uniform(0, 0.02), len(p)
            gap = 0.012
            for r, y in ((r0 - gap, lift), (r1, lift + 0.012)):
                for c in (a, (a + b) / 2, b):
                    p.append(at(r, c, y - (c == (a + b) / 2) * sag))
            along, up = r0 * math.radians(wide), (r0 - r1) * 1.07
            s = dice.random(2)
            uv += [(s[0] + h / 0.66, s[1] + t * along / 0.60 * 0.45) for h in (0, up) for t in (0, 0.5, 1)]
            faces += [(first, first + 1, first + 4, first + 3), (first + 1, first + 2, first + 5, first + 4)]
            tone += [dice.uniform(0.45, 0.95)] * 4
    m = quads(p, faces, "Dark", uv)
    m.c *= np.array(tone)[:, None, None]
    down = m.n[:, 0, 1] > 0
    for key in "pnu":
        getattr(m, key)[down] = getattr(m, key)[down][:, ::-1] * (-1 if key == "n" else 1)
    parts.append(m)
    rings = [WALL + 1.3, 18, 9, 0.02]  # 널 위의 검은 속과 겉
    for lift, tone_, flip in ((0.40, 0.05, True), (0.62, 0.55, False)):
        points = [at(r, q0 + 180 * k / n, lift) for r in rings for k in range(n + 1)]
        f = [(j * (n + 1) + k, j * (n + 1) + k + 1, (j + 1) * (n + 1) + k + 1, (j + 1) * (n + 1) + k) for j in range(3) for k in range(n)]
        m = quads(points, f, "Dark", [(c[0] / 0.66, c[2] / 0.6) for c in points])
        wrong = (m.n[:, 0, 1] > 0) == flip
        for key in "pnu":
            getattr(m, key)[wrong] = getattr(m, key)[wrong][:, ::-1] * (-1 if key == "n" else 1)
        parts.append(m.tint(tone_))
    for k in range(n):  # 서까래. 하나 걸러 하나만 꼭대기에 닿는다
        a = q0 + (k + 0.5) * step
        top = 0.7 if k % 4 == 1 else 5.2 if k % 2 else 9.6
        cut = np.linspace(WALL + 0.35, top, 3 if top > 5 else 4)
        parts += [timber(at(r, a, 0.14), at(s, a, 0.14), 0.26, 0.34, "Oak", detail=3) for r, s in zip(cut, cut[1:])]
    for r in (20.0, 13.0, 6.2):  # 도리
        for k in range(n):
            parts.append(timber(at(r, q0 + (k - 0.02) * step, -0.13), at(r, q0 + (k + 1.02) * step, -0.13), 0.24, 0.26, "Oak", detail=3))
    for k in range(n // 2):  # 벽머리에서 서까래를 받친 버팀목
        a = q0 + (2 * k + 0.5) * step
        c, way, right = on_wall(a, -2.6)
        parts.append(timber(c - way * 0.2, at(23.2, a, 0.0), 0.20, 0.24, "Oak"))
        parts.append(timber(c + (0, -1.4, 0) + way * 0.12, c + (0, 2.6, 0) + way * 0.12, 0.22, 0.24, "Oak", way))
        parts.append(g.set_(g.stone(0.5, 0.42, 0.7, 40), c - (0, 1.6, 0), right))
        parts.append(strap(at(23.2, a, 0.14), at(20, a) - at(23, a), 0.24, 0.32, 0.09))
    if half == 0:  # 꼭대기에서 내려온 기둥과 그것을 물린 들보
        parts += [timber((0, 5.4, 0), (0, PEAK - 0.1, 0), 0.42, 0.42, "Oak", (0, 0, 1), 2), strap((0, 6.1, 0), (0, 1, 0), 0.42, 0.42, 0.12, up=(0, 0, 1))]
        parts += [timber(at(6.2, a, -0.1), (0.15 * math.cos(math.radians(a)), 5.9, -0.15 * math.sin(math.radians(a))), 0.18, 0.2, "Oak") for a in range(20, 380, 60)]
    m = join(parts)
    m = dusty(m, 370 + half, soot=0.7, dust=0.3, far=1.1, rays=16, dark=0.25)
    g.blend(m, np.ones(m.p.shape[:2]) * 0.8, (0.86, 0.82, 0.78))
    return m


def floor():
    """탑의 바닥. 원점은 가운데의 높이 -6이다. 판석과, 무너져 내린 층계와, 삭은 그물 더미."""
    parts, z = [], -WALL - 0.3
    disc = [(0, -0.35, 0)] + [tuple(g.spot(WALL + 0.8, a, -0.35)) for a in range(0, 360, 10)]
    m = quads(disc, [(0, k + 1, (k + 1) % 36 + 1) for k in range(36)], "Rubble", [(c[0] / 3, c[2] / 3) for c in disc])
    parts.append(v.refine(m, 3.0).tint(0.45))
    p, uv, tone = [], [], []
    warp = lambda q: q + 0.34 * np.stack([noise(q[:, 0] * 0.19 + 9, q[:, 1] * 0.19 + 9, k) for k in (383, 384)], 1)  # 줄이 자로 그은 듯 곧지 않다
    low = lambda q: 0.10 * noise(q[:, 0] * 0.16 + 20, q[:, 1] * 0.16 + 20, 385)  # 땅이 꺼지고 솟았다
    while z < WALL + 0.3:
        d = dice.uniform(0.9, 1.9)
        half = math.sqrt(max((WALL + 0.5) ** 2 - min(abs(z), abs(z + d)) ** 2, 0))
        x = -half
        while x < half:
            w = dice.uniform(0.8, 2.6)
            if dice.random() < 0.95 and math.hypot(x + w / 2, z + d / 2) < WALL + 0.5:
                gap = dice.uniform(0.015, 0.05)
                a = np.array([(x + gap, z + gap), (x + w - gap, z + gap), (x + w - gap, z + d - gap), (x + gap, z + d - gap)]) + dice.normal(0, 0.035, (4, 2))
                parts_ = [a]
                if dice.random() < 0.16:  # 갈라져 따로 꺼진 판석
                    t, r = dice.uniform(0.25, 0.75, 2)
                    e, f_ = a[0] + (a[1] - a[0]) * t, a[3] + (a[2] - a[3]) * r
                    o = np.array((0.012, 0.0))
                    parts_ = [np.array((a[0], e - o, f_ - o, a[3])), np.array((e + o, a[1], a[2], f_ + o))]
                s, turn, shade, sunk = dice.random(2), dice.random() < 0.5, dice.uniform(0.44, 0.60), -dice.uniform(0.03, 0.09) * (dice.random() < 0.15)
                for a in parts_:
                    c = a.mean(0)
                    lean = dice.normal(0, 0.012, 2)
                    y = low(warp(a)) + sunk + dice.uniform(-0.02, 0.02) + (a - c) @ lean
                    top = np.insert(warp(a), 1, y, axis=1)
                    p += [tuple(q) for q in top[::-1]]
                    uv += [np.array((q[2], q[0]) if turn else (q[0], q[2])) / 1.25 + s for q in top[::-1]]
                    tone.append(shade)
            x += w
        z += d
    m = quads(p, [(k, k + 1, k + 2, k + 3) for k in range(0, len(p), 4)], "Hewn", uv)
    m.c *= np.repeat(tone, 2)[:, None, None]
    parts.append(m)
    # 줄눈을 메우고 판석을 덮은 흙먼지. 벽 밑에는 바람에 몰려 쌓였다
    n, rows = 96, 34
    r, q = np.meshgrid(np.sqrt(np.linspace(0.0004, 1, rows)) * (WALL + 0.4), TAU * np.arange(n + 1) / n, indexing="ij")
    at = np.stack([r * np.cos(q), r * np.sin(q)], -1).reshape(-1, 2)
    fine = 0.6 * noise(at[:, 0] * 0.33 + 20, at[:, 1] * 0.33 + 20, 386) + 0.4 * noise(at[:, 0] * 1.1 + 20, at[:, 1] * 1.1 + 20, 387)
    pile = ease(WALL - 2.6, WALL + 0.2, r.ravel()) * (0.30 + 0.22 * noise(np.cos(q).ravel() * 4 + 9, np.sin(q).ravel() * 4 + 9, 388))
    m = quads(np.insert(at, 1, low(at) - 0.024 + 0.085 * fine + pile, axis=1), [((i + 1) * (n + 1) + k, i * (n + 1) + k, i * (n + 1) + k + 1, (i + 1) * (n + 1) + k + 1) for i in range(rows - 1) for k in range(n)], "Hewn", at / 1.9)
    if m.n[..., 1].mean() < 0:
        m = Mesh(m.p[:, ::-1], -m.n[:, ::-1], m.u[:, ::-1], m.m)
    parts.append(smooth(m, 80).tint(0.42, 0.385, 0.33))
    heap_ = lambda x, z: 1.05 * math.exp(-((x / 2.1) ** 2 + (z / 1.7) ** 2))
    c = np.append(GOAL * 6.0, 0)[[0, 2, 1]]
    # 끊긴 두 틈의 밑에 떨어진 널과 돌
    for s0, s1, count in ((19.5, 30.5, 26), (60.3, 64.7, 16)):
        for k in range(count):
            at = reach(dice.uniform(s0, s1), dice.normal(0, 1.7), 0.04)
            q = dice.uniform(0, TAU)
            d = np.array((math.cos(q), 0, math.sin(q))) * dice.uniform(0.5, 1.9)
            if k % 3 == 0:
                w = dice.uniform(0.25, 0.8)
                parts.append(g.stone(w, w * 0.45, w * dice.uniform(0.6, 0.9), 44, 0.03, 0.15, 7).spin(dice.normal(0, 14), "x").spin(dice.uniform(0, 360)).move(*(at + (0, 0.10, 0))))
            else:
                parts.append(snapped(at - d + (0, dice.uniform(0.02, 0.30), 0), at + d + (0, 0.03, 0), dice.uniform(0.18, 0.32), 0.075, 0.3, slot="Oak", detail=3))
    # 무너진 층계의 돌과 부러진 널
    for k in range(34):
        r, a = dice.uniform(0.5, 5.5), dice.uniform(0, TAU)
        x, zz = r * math.cos(a), r * math.sin(a)
        if k % 2:
            m = g.stone(dice.uniform(0.5, 1.0), 0.20, dice.uniform(0.4, 0.9), 60, 0.03, 0.2, 8)
            parts.append(m.spin(dice.normal(0, 14), "x").spin(dice.uniform(0, 360)).move(*(c + (x, 0.12 + 0.8 * heap_(x, zz), zz))))
        else:
            d = np.array((math.cos(a * 3), 0, math.sin(a * 3))) * dice.uniform(0.6, 1.5)
            p0 = c + (x, 0.10 + 0.7 * heap_(x, zz), zz)
            parts.append(snapped(p0 - d + (0, dice.uniform(0, 0.35), 0), p0 + d, dice.uniform(0.2, 0.3), 0.07, 0.3, detail=0))
    parts.append(heaped(2.9, 1.05).move(*c))
    m = join(parts)
    x, y, z = np.moveaxis(m.p, 2, 0)
    r = np.hypot(x, z)
    m = dusty(m, 380, soot=0, dust=0.6, far=0.8, rays=18, dark=0.2)
    g.blend(m, ease(20, 26.5, r) * 0.8, (0.62, 0.61, 0.58))
    return m


def heaped(r, high):
    """삭은 그물 더미. 검은 속 위에 그물 세 겹과 밧줄이 엉켰다."""
    n, k = 22, 8
    q, t = np.meshgrid(TAU * np.arange(n + 1) / n, np.linspace(0, 1, k + 1), indexing="ij")
    x, z = np.cos(q) * t * r, np.sin(q) * t * r * 0.8
    out = []
    for layer, (lift, slot, tone) in enumerate(((0.0, "Bark", 0.35), (0.05, "Net", 0.75), (0.10, "Net", 0.9), (0.16, "Net", 0.95))):
        wild = 0.30 * noise(x * 1.5 + 20, z * 1.5 + 20, 391) + (0.04 + 0.10 * (layer > 0)) * noise(x * 3.1 + 20, z * 3.1 + 20, 392 + layer)
        size = 1 + 0.10 * layer * noise(np.cos(q) * 2 + 9, np.sin(q) * 2 + 9, 396 + layer)
        p = np.stack([x * size, np.maximum(high * (1 - t ** 1.6) * (0.85 + wild) + lift * (1 - 0.5 * t), 0.012 + 0.01 * layer), z * size], -1)
        uv = np.stack([x, z], -1) / (1.5 if slot == "Net" else 3.2) @ v.rotation(37 * layer)[::2, ::2]
        uv = uv if slot == "Net" else 0.56 + 0.8 * uv * 0.4
        m = quads(p.reshape(-1, 3), [(i * (k + 1) + j, i * (k + 1) + j + 1, (i + 1) * (k + 1) + j + 1, (i + 1) * (k + 1) + j) for i in range(n) for j in range(k)], slot, uv.reshape(-1, 2))
        if m.n[..., 1].mean() < 0:
            m = Mesh(m.p[:, ::-1], -m.n[:, ::-1], m.u[:, ::-1], m.m)
        out.append(smooth(m, 80).tint(tone))
    for _ in range(5):
        a, s = dice.uniform(0, TAU), dice.uniform(0.4, 0.95)
        path = [((s * r + 0.3 * math.sin(5 * b)) * math.cos(a + b), 0, 0.8 * (s * r + 0.25 * math.cos(4 * b)) * math.sin(a + b)) for b in np.linspace(0, 2.2, 12)]
        path = [(px, max(0.04, high * (1 - (math.hypot(px, pz / 0.8) / r) ** 1.6) + 0.10), pz) for px, _, pz in path]
        out.append(strings([v.curve(path, 24)], 0.028, 0.9, 6))
    return join(out)


def paved(x0, x1, z0, z1, top=0.0, thick=0.26, tris=44):
    """닳은 바닥돌."""
    out = []
    for a, b in zip((z := g.split(z1 - z0, 0.7, 1.15) + z0), z[1:]):
        for c, d in zip((x := g.split(x1 - x0, 0.8, 1.7) + x0), x[1:]):
            out.append(g.stone(d - c - dice.uniform(0.008, 0.02), thick, b - a - dice.uniform(0.008, 0.02), tris, 0.025, 0.09, 6).move((c + d) / 2, top - thick / 2 - dice.uniform(0, 0.014), (a + b) / 2))
    return out


def arch():
    """들어온 홍예와 그 뒤의 굴. 원점은 벽의 안낯(문 쪽 축에서 -27)의 발치 가운데고 +z가 방이다."""
    half, high, long = ARCH
    spring = high - half
    v.COURSE, v.STONE = 0.56, 0.72
    parts = g.arcade((-half, 0), (half, 0), (high + 0.9, high + 0.9), spring, half, long, half, (0, 1), 70)
    parts += [g.skinned(block(1.75, high + 2.9, 0.75), "Rubble").move(s * (half + 0.99), (high + 0.3) / 2, -0.55).tint(0.7) for s in (-1, 1)]  # 홍예 어깨
    parts.append(g.skinned(block(2 * half + 0.6, 0.9, 0.8), "Rubble").move(0, high + 1.15, -0.52).tint(0.7))
    parts += [g.skinned(block(0.5, high + 1.0 - spring - 1.6, 0.75), "Rubble").move(s * (half + 0.10), (high + 1.0 + spring + 1.6) / 2, -0.53).tint(0.7) for s in (-1, 1)]
    # 천장이 옆벽에 앉은 자리의 뒤와 바닥돌의 밑을 메워 줄눈으로 하늘이 새지 않는다
    parts += [g.skinned(block(0.8, 3.7, long), "Rubble").move(s * (half + 0.43), spring + 1.35, -long / 2 - 0.1).tint(0.5) for s in (-1, 1)]
    parts.append(g.skinned(block(2 * half + 1.6, 0.3, long), "Rubble").move(0, high + 0.2, -long / 2 - 0.1).tint(0.5))
    parts.append(g.skinned(block(2 * half + 3.7, 1.2, long + 0.1), "Rubble").move(0, -0.76, -long / 2).tint(0.4))
    path = v.line((-half, 0.0), (-half, -long + 0.2), (half, -long + 0.2), (half, 0.0))
    inside = g.core(path, -0.56, lambda s: high + 0.6 if long - 0.4 < s < long + 2 * half + 0.2 else spring + 0.45, 400, 0.5, 0)
    inside.p[..., 1] = np.where(np.abs(inside.p[..., 2] + long) > 0.6, np.minimum(inside.p[..., 1], spring + 0.02), inside.p[..., 1])
    parts.append(inside)
    k = [q for q in g.run(path) if abs(q - long + 0.2) < 1e-6 or abs(q - long + 0.2 - 2 * half) < 1e-6]
    parts.append(clad(path, 0, lambda s: spring if s < k[0] or s > k[1] else high, lambda p: 0.55 + 0.9 * g.solid_noise(p, 0.5, 401), [((k[0] + k[1]) / 2, lambda y: 1.75, -1, 3.7)], (0.30, 0.60), (0.42, 1.25), (0.0, 0.022), k))
    for z in (-3.1, -6.6, -10.1):  # 천장을 건 홍예 테
        for k in range(11):
            q = math.pi * (k + 0.5) / 11
            d = np.array((math.cos(q), math.sin(q), 0))
            m = g.wedge(g.stone(math.pi * (half - 0.12) / 11 - 0.008, 0.34, 0.5, 32), half - 0.1)
            parts.append(g.set_(m, d * (half - 0.10) + (0, spring, z), (d[1], -d[0], 0), d))
        parts += [g.stone(0.36, 0.52, 0.56, 50).move(s * (half - 0.08), spring - 0.30, z) for s in (-1, 1)]
    for s in (-1, 1):  # 문설주
        y, k = -0.1, 0
        while y < spring - 0.05:
            h = min(dice.uniform(0.40, 0.62), spring - y)
            w = 0.95 if k % 2 else 0.62
            parts.append(g.stone(w, h - 0.012, 0.78, 90).move(s * (half + w / 2 - 0.05), y + h / 2, -0.30))
            y, k = y + h, k + 1
    parts += paved(-half, half, -long + 0.2, PORCH + WALL + 0.02)
    leaf_ = join([g.leaf(1.42, 3.5).move(s * 0.72, 0.02, 0) for s in (-1, 1)]).spin(180).move(0, 0, -long + 0.35)
    parts += [leaf_, *[m.move(0, 0, 0) for m in g.framed_door(-long + 0.32, 1.46, 3.55)]]
    m = join(parts)
    v.COURSE = 0.56
    return dusty(v.refine(m, 1.2), 402, soot=0.6, far=1.1, rays=22, dark=0.2)


def doorway():
    """해가 드는 짐문. 원점은 벽의 안낯의 문지방 가운데고 +z가 밖이다."""
    half, high = DOOR
    rise = 2.3
    spring = high - rise
    parts = g.arcade((half, 0), (-half, 0), (high + 0.55, high + 0.55), spring, rise, 1.15, half, (0, -1), 70)
    parts += g.arcade((-half, 1.12), (half, 1.12), (high + 0.55, high + 0.55), spring, rise, 0.3, half, (0, 1), 50)
    parts += [g.skinned(block(1.75, high + 0.55 - spring + 0.2, 1.0), "Rubble").move(s * (half + 0.875), (high + 0.55 + spring) / 2 - 0.1, 0.56).tint(0.7) for s in (-1, 1)]  # 홍예 어깨
    for s in (-1, 1):
        y, k = -0.3, 0
        while y < spring - 0.05:
            h = min(dice.uniform(0.44, 0.70), spring - y)
            w = 1.05 if k % 2 else 0.66
            for z, d in ((0.24, 0.62), (0.84, 0.58)):
                parts.append(g.stone(w, h - 0.012, d - 0.01, 72, 0.035, 0.13, 7).move(s * (half + w / 2 - 0.02), y + h / 2, z))
            parts.append(g.skinned(block(1.72, h + 0.02, 0.9), "Rubble").move(s * (half + 0.90), y + h / 2, 0.58).tint(0.5))
            y, k = y + h, k + 1
        for y in (1.2, 4.6):  # 돌쩌귀
            parts += [g.rod((s * (half - 0.02), y - 0.12, 1.24), (s * (half - 0.02), y + 0.16, 1.24), 0.028), block(0.20, 0.06, 0.06, "Iron").move(s * (half + 0.06), y - 0.10, 1.22)]
    parts += [timber((s * (half + 0.03), -0.05, 1.22), (s * (half + 0.03), spring + 0.1, 1.22), 0.36, 0.20, "Oak", (0, 0, 1), 1) for s in (-1, 1)]  # 문짝이 달린 문선. 문설주와 문짝 사이의 틈을 막는다
    parts.append(g.skinned(block(2 * half + 1.6, 0.5, 1.0), "Rubble").move(0, -0.45, 0.6).tint(0.4))
    parts += paved(-half - 0.1, half + 0.1, 0.0, 1.16, 0.0, 0.42, 120)
    # 바깥으로 열어젖힌 큰 문짝. 층계참의 난간에 닿지 않을 만큼만 열렸다
    for s, turn, lean in ((-1, 82, 0), (1, 85, -0.8)):
        parts.append(join([g.leaf(2.75, 5.7).tint(*GREY * 0.9), block(2.6, 5.5, 0.03, "Dark").move(0, 2.8, 0).tint(0.5)]).move(1.375 * -s, 0, 0).spin(lean, "z").spin(s * turn).move(s * (half - 0.08), 0.05, 1.34))
    m = dusty(join(parts), 410, soot=0.3, far=0.9, rays=24, dark=0.25)
    return m


def landing():
    """문 밖의 돌 층계참. 원점은 문과 같다. 허리 높이의 난간이 막고, 그 너머로 다음 방의 버팀도리가 뻗어 나간다."""
    half = DOOR[0]
    z0, z1, far = 1.12, 5.0, 13.0
    parts = paved(-half, half, z0, z1 + 0.1, 0.0, 0.34, 60)
    v.COURSE, v.STONE = 0.55, 0.75
    body = v.line((half + 0.45, z0), (half + 0.45, z1 + 0.45), (-half - 0.45, z1 + 0.45), (-half - 0.45, z0))
    if body[1][0][0] < 0:
        body = (body[0][::-1], -body[1][::-1])
    if body[1][1][0] * body[0][1][0] < 0:
        body = (body[0], -body[1])
    parts += [g.core(body, -2.75, lambda s: -0.05, 420, 0.8, 0), g.facing(body, -2.6, lambda s: -0.02, lambda s, y: dice.random() < 0.8)]
    rail = [((s * (half + 0.22), z0 + 0.1), (s * (half + 0.22), z1 + 0.45)) for s in (-1, 1)] + [((-half - 0.4, z1 - 0.08), (half + 0.4, z1 - 0.08))]
    for (ax, az), (bx, bz) in rail:  # 난간: 두 단의 돌과 닳은 갓돌
        d = np.array((bx - ax, 0, bz - az))
        long = np.linalg.norm(d)
        d /= long
        parts.append(g.set_(g.skinned(block(long - 0.1, 0.84, 0.24), "Rubble").tint(0.5), np.array((ax, 0.42, az)) + d * long / 2, d))  # 줄눈으로 하늘이 새지 않는다
        for y, tall, deep, lo, hi in ((0.0, 0.42, 0.40, 0.5, 1.2), (0.42, 0.40, 0.38, 0.6, 1.3), (0.82, 0.20, 0.50, 0.8, 1.5)):
            cut = g.split(long, lo, hi)
            for a, b in zip(cut, cut[1:]):
                if y > 0.8 and dice.random() < 0.10:
                    continue
                parts.append(g.set_(g.stone(b - a - 0.012, tall - 0.01, deep, 56, 0.035, 0.12, 6), np.array((ax, y + tall / 2, az)) + d * (a + b) / 2, d))
    # 버팀도리: 층계참에서 비스듬히 내려가는 반쪽 홍예
    top = lambda z: -0.35 - 0.55 * (z - z1)
    n = 9
    for k in range(n):
        a, b = z1 + 0.3 + (far - z1 - 0.3) * k / n, z1 + 0.3 + (far - z1 - 0.3) * (k + 1) / n
        slope = math.degrees(math.atan(0.55))
        for x in (-0.55, 0.55):
            parts.append(g.stone(1.08, 0.40, (b - a) * 1.13 - 0.01, 70, 0.04, 0.14).spin(slope, "x").move(x, top((a + b) / 2) - 0.2, (a + b) / 2))
        low = lambda z: -5.6 + 4.2 * math.sqrt(max(1 - ((z - z1 - 0.2) / 11.5 - 0.0) ** 2, 0)) - 0.62 * (z - z1)
        for x in (-0.45, 0.45):
            parts.append(g.stone(0.92, 0.62, (b - a) * 1.2, 60).spin(slope + 6 * k / n, "x").move(x, low((a + b) / 2), (a + b) / 2))
        tall = top((a + b) / 2) - 0.35 - low((a + b) / 2) - 0.25
        if tall > 0.05:
            m = g.skinned(block(1.5, tall + 0.3, b - a + 0.02), "Rubble")
            m.p[..., 1] -= 0.55 * m.p[..., 2]
            parts.append(m.move(0, (top((a + b) / 2) + low((a + b) / 2)) / 2, (a + b) / 2).tint(0.8))
    m = join(parts)
    v.COURSE, v.STONE = 0.56, 0.72
    return g.aged(m, 421, moss=0.5, streak=0.5, far=0.9, rays=22, dark=0.28)


# --- 틀과 문턱 -------------------------------------------------------------------

def frame():
    """큰 그물을 맨 틀. 원점은 팽팽한 그물의 가운데다. 뒤의 두 기둥은 문 앞 마루까지 받친다."""
    x, (z0, z1), (near, far) = POST[0], POST[1], POST[2]
    low = FLOOR - TAUT
    parts = []
    for s in (-1, 1):
        parts += [mast((s * x, low, z0), (s * x, near, z0), 0.36), mast((s * x, low, z1), (s * x, far, z1), 0.40)]
        parts.append(timber((s * x, SIDE_BEAM, z0 - 0.35), (s * x, SIDE_BEAM, z1 + 0.3), 0.27, 0.30, "Oak", detail=1))
        parts += [strap((s * x, SIDE_BEAM, z), (0, 0, 1), 0.27, 0.30, 0.10) for z in (z0 + 0.35, z1 - 0.4)]
        parts += [timber((s * x, SIDE_BEAM - 1.75, z), (s * x, SIDE_BEAM - 0.15, z + d), 0.15, 0.17) for z, d in ((z0, 1.5), (z1, -1.5))]
        # 밑을 엇갈려 버틴 나무
        parts += [timber((s * x, low + 1.2, z0 + 0.1), (s * x, low + 10.2, z1 - 0.1), 0.17, 0.20, "Oak"), timber((s * (x + 0.16), low + 10.0, z0 + 0.1), (s * (x + 0.16), low + 1.4, z1 - 0.1), 0.17, 0.20, "Oak")]
        parts += [timber((s * x, y, z1), (s * (x - d), y + d, z1), 0.17, 0.19) for y, d in ((RAIL - 1.5, 1.35), (-3.4, 1.5))]
        parts.append(timber((s * x, -4.0, z0), (s * (x - 1.5), -2.5, z0), 0.15, 0.17))
        parts.append(g.lathe([(0, 0), (0, 0.20), (0.03, 0.22), (0.05, 0.21), (0.09, 0.05), (0.10, 0)], "Iron", 12).spin(-90, "x").move(s * x, near, z0))
    parts.append(timber((-x - 0.4, -2.4, z0), (x + 0.4, -2.4, z0), 0.24, 0.28, "Oak", detail=1))
    parts.append(timber((-x - 0.45, RAIL, z1), (x + 0.45, RAIL, z1), 0.24, 0.28, "Oak", detail=1))
    parts += [strap((s * x, RAIL, z1), (1, 0, 0), 0.24, 0.28, 0.12) for s in (-1, 1)] + [strap((s * x, -2.4, z0), (1, 0, 0), 0.24, 0.28, 0.12) for s in (-1, 1)]
    for k in range(7):  # 장갑을 거는 못
        px, py, pz = PEGS(k)
        parts.append(g.rod((px, py - 0.03, z1 - 0.10), (px, py + 0.02, pz - 0.03), 0.017, "Oak"))
        parts.append(g.lathe([(0, 0), (0, 0.022), (0.018, 0.024), (0.03, 0)], "Oak", 8).spin(180, "x").move(px, py + 0.02, pz - 0.02))
    for s in (-1, 1):  # 그물의 네 귀를 기둥에 맨 줄
        for z, c in ((z0, -NET[1] + 0.02), (z1, NET[1] - 0.02)):
            parts.append(cord([(s * (NET[0] - 0.02), 0, c), (s * (x - 0.22), 0.0, z - 0.21), (s * (x + 0.22), 0.01, z - 0.21), (s * (x + 0.22), 0.02, z + 0.21), (s * (x - 0.22), 0.03, z + 0.21), (s * (NET[0] - 0.02), 0, c)], 0.030, step=0.10))
            parts += [cord([(s * x + a, 0.05 + 0.055 * k, z + b) for a, b in ((-0.215, -0.215), (0.215, -0.215), (0.215, 0.215), (-0.215, 0.215))], 0.028, True) for k in (-1, 0, 1)]
    # 뭉치의 받침과 굴대의 자리
    y = CUP[1]
    parts.append(timber((-x, y - 0.42, z1), (x, y - 0.42, z1), 0.28, 0.30, "Oak"))
    parts.append(timber((-x, y - 3.6, z1), (x, y - 3.6, z1), 0.24, 0.26, "Oak"))
    for s in (-1, 1):
        parts.append(timber((s * 1.25, y - 0.18, z1 - 0.35), (s * 1.25, y - 0.18, CUP[3] + 0.1), 0.20, 0.22, "Oak"))
        parts.append(timber((s * 1.25, y - 3.6, z1 + 0.05), (s * 1.25, y - 0.30, CUP[3] - 0.45), 0.17, 0.19, "Oak"))
        parts.append(strap((s * 1.25, y - 0.18, CUP[3] - 0.5), (0, 0, 1), 0.20, 0.22))
        bx, by, bz = s * (ROLLER[0] / 2 + 0.10), *AXLE  # 굴대를 받친 기둥
        parts += [timber((bx, y - 0.30, bz), (bx, by + 0.12, bz), 0.15, 0.22, "Oak", (0, 0, 1)), block(0.16, 0.05, 0.26, "Iron").move(bx, by + 0.07, bz), block(0.17, 0.20, 0.03, "Iron").move(bx, by, bz - 0.125)]
        parts.append(timber((s * 1.55, y - 0.045 - 0.02, z1 + 0.1), (s * 1.55, y - 0.065, CUP[3]), 0.10, 0.10))
    zs = g.split(CUP[3] - z1 + 0.05, 0.22, 0.34) + z1 - 0.05
    parts += [timber((-1.6 - dice.uniform(0, 0.05), y - 0.045, (a + b) / 2), (1.6 + dice.uniform(0, 0.05), y - 0.045, (a + b) / 2), b - a - 0.012, 0.085, detail=0) for a, b in zip(zs, zs[1:])]
    for k in range(9):  # 뭉치가 앉은 우묵한 둘레. 문 쪽은 닳아 낮다
        q = TAU * (k + 0.5) / 9
        d = np.array((math.cos(q), 0, math.sin(q)))
        tall = 0.20 - 0.10 * max(d[2], 0)
        m = timber((-0.23, 0, 0), (0.23, 0, 0), 0.15, tall, "Dark", detail=0)
        parts.append(g.set_(m.spin(18, "x"), d * 0.60 + (0, y + tall / 2 - 0.01, CUP[2]), np.cross((0, 1, 0), d)))
    m = join(parts)
    return dusty(v.refine(m, 1.0), 430, soot=0.3, far=0.7, rays=22, dark=0.25)


def sill():
    """문 앞의 마루. 원점은 문지방이고 -z로 뻗었다. 앞의 귀틀이 해를 먼저 받는다."""
    w, long = SILL_DECK
    parts, z = [], -long + 0.42
    while z < -0.02:
        d = min(dice.uniform(0.25, 0.38), -z)
        cut = dice.uniform(-0.6, 0.6)
        for a, b in ((-w - dice.uniform(0, 0.08), cut), (cut + 0.01, w + dice.uniform(0, 0.08))):
            y = -0.045 + dice.uniform(-0.012, 0.003)
            parts.append(plank((a, y, z + d / 2), (b, y, z + d / 2), d - dice.uniform(0.01, 0.02)))
        z += d
    parts.append(block(2 * w, 0.02, long - 0.5, "Dark").move(0, -0.10, -long / 2 + 0.2).tint(0.45))  # 밑에 덧댄 널이 틈으로 새는 빛을 막는다
    edge = timber((-w - 0.25, -0.215, -long + 0.21), (w + 0.25, -0.215, -long + 0.21), 0.42, 0.43, "Oak", detail=2, tone=1.0)
    edge = v.refine(edge, 0.14)
    front = 1 - ease(-long, -long + 0.25, edge.p[..., 2])
    for x in (-1.7, -0.55, 0.62, 1.9):  # 밧줄이 갈아 낸 홈
        edge.p[..., 1] -= 0.045 * np.exp(-((edge.p[..., 0] - x) / 0.07) ** 2) * front * ease(-0.12, 0.0, edge.p[..., 1])
        edge.c *= (1 + 0.25 * np.exp(-((edge.p[..., 0] - x) / 0.07) ** 2) * front)[..., None]
    parts.append(smooth(edge, 45))
    parts += [strap((x, -0.215, -long + 0.21), (1, 0, 0), 0.42, 0.43, 0.09) for x in (-w + 0.35, w - 0.35)]
    for x in (-w + 0.2, -1.9, 0, 1.9, w - 0.2):
        for a, b in ((-long + 0.35, -long / 2), (-long / 2 - 0.3, -0.02)):
            parts.append(timber((x + dice.normal(0, 0.02), -0.25, a), (x, -0.25, b), 0.22, 0.32, "Oak"))
    for z in (-long + 1.55, -7.4, -3.4):
        parts.append(timber((-w - 0.1, -0.55, z), (w + 0.1, -0.55, z), 0.28, 0.30, "Oak", detail=1))
    for s in (-1, 1):
        a, b = np.array((s * 3.6, -0.72, 15.0 - 27.0)), np.array((s * 3.6, 14.8 - SILL, -0.35))
        parts += [timber(a, (a + b) / 2 + (b - a) * 0.02, 0.30, 0.34, "Oak", detail=1), timber((a + b) / 2 - (b - a) * 0.02, b, 0.30, 0.34, "Oak", detail=1)]
        parts += [strap((a + b) / 2 + (b - a) * k, b - a, 0.30, 0.34, 0.09) for k in (-0.03, 0.03)]
        parts.append(g.stone(0.85, 0.62, 0.95, 160, 0.04, 0.14).move(s * 3.6, 14.8 - SILL - 0.30, -0.22))
        parts.append(timber((s * 3.6, -0.7, -3.4), a + (b - a) * 0.72, 0.18, 0.20))
        # 벽에 박은 받침돌
        parts += [g.stone(0.45, 0.34, 0.8, 60).move(s * x, -0.60, -0.28) for x in (0.95, 2.7)]
    m = join(parts)
    m = dusty(m, 440, soot=0.45, far=0.8, rays=22, dark=0.25)
    return m


# --- 그물의 살림 -----------------------------------------------------------------

def laced(x, r_beam, along, r, n):
    """그물의 테와 들보를 번갈아 감은 줄. x쪽의 들보는 (x, -0.15)에 있고 `along`은 z의 자리들이다."""
    out = []
    s = np.sign(x)
    for z0, z1 in zip(along, along[1:]):
        w = r_beam + r
        path = [(s * (NET[0] - 0.03), 0.04, z0), (x - s * w, 0.03, z0 + 0.02), (x - s * w * 0.8, w - 0.13, z0 + 0.03), (x + s * w * 0.8, w - 0.13, z0 + 0.05), (x + s * w, -0.15, z0 + 0.06), (x + s * w * 0.8, -0.17 - w, z0 + 0.07), (x - s * w * 0.8, -0.17 - w, z0 + 0.09), (x - s * w, -0.10, z0 + 0.10), (s * (NET[0] - 0.03), -0.045, z0 + 0.13), (s * (NET[0] - 0.075), 0.0, (z0 + z1) / 2), (s * (NET[0] - 0.03), 0.04, z1)]
        out.append(strings([path], r, 0.95, 4))
    return join(out)


def small_net():
    """길의 폭을 채운 팽팽한 작은 그물과 그 테. 원점은 가운데고 +z가 앞이다."""
    w, long = SMALL
    parts = [tubed(w - 0.10, long - 0.12, 0.235, TWINE * 1.05, 0.004, ((0.9, -0.7, 0.3),))]
    x, z = w - 0.10, long - 0.12
    parts.append(cord([(-x, 0, -z), (0, 0, -z), (x, 0, -z), (x, 0, 0), (x, 0, z), (0, 0, z), (-x, 0, z), (-x, 0, 0)], 0.030, True))
    wood = []
    for s in (-1, 1):
        wood.append(timber((s * (w + 0.12), -0.16, -long - 0.15), (s * (w + 0.12), -0.16, long + 0.15), 0.20, 0.24, "Oak", detail=2))
        for k in np.arange(-long + 0.3, long - 0.1, 0.48):
            parts.append(strings([[(s * x, 0.035, k), (s * (w + 0.02), -0.03, k + 0.02), (s * (w + 0.24), -0.03, k + 0.04), (s * (w + 0.24), -0.29, k + 0.05), (s * (w + 0.0), -0.29, k + 0.07), (s * (w - 0.0), -0.12, k + 0.08), (s * x, -0.035, k + 0.10)]], 0.011, 0.95))
        for k in np.arange(-w + 0.35, w, 0.48):
            parts.append(strings([[(k, 0.035, s * z), (k + 0.02, -0.02, s * (long + 0.02)), (k + 0.03, -0.14, s * (long + 0.14)), (k + 0.05, -0.32, s * (long + 0.02)), (k + 0.07, -0.18, s * (long - 0.06)), (k + 0.08, -0.03, s * z)]], 0.011, 0.95))
    for z_ in (-long, long):
        wood.append(timber((-w - 0.3, -0.24, z_ + 0.02), (w + 0.3, -0.24, z_ + 0.02), 0.16, 0.18, "Oak"))
    wood += [strap((s * (w + 0.12), -0.16, z_), (0, 0, 1), 0.20, 0.24) for s in (-1, 1) for z_ in (-long + 0.2, long - 0.2)]
    # 뭉치로 이어지는 줄은 안쪽(-x) 테의 이 고리에서 나간다
    parts.append(v.rope([(-w - 0.12 + 0.17 * math.cos(q), -0.16 + 0.19 * math.sin(q), 1.5 + 0.02 * math.sin(q)) for q in np.linspace(0, TAU, 17)[:-1]], 0.026, True))
    return dusty(join(parts + wood), 450, soot=0, far=0.4, rays=20, dark=0.35)


def half_net():
    """짜다 만 그물. 위의 가운데가 원점이고 -z를 등지고 벽에 걸린다. 마지막 줄의 실이 풀려 늘어지고 바늘이 하나 꽂혔다."""
    w, h = HALF_NET
    thick = 1.75  # 벽에서 떨어져 보이게 굵은 실과 큰 코로 짠다
    edge = lambda x: -3.05 - 0.42 * np.sin(x * 1.1 + 0.6) - 0.22 * noise(np.asarray(x) * 1.9 + 7, np.asarray(x) * 0 + 3, 461)
    bend = lambda x, y: 0.10 + OFF + draped(x, y, 462, 0.22)
    m = hung(-w / 2 + 0.05, w / 2 - 0.05, -3.9, 0, bend, 0.125)
    m.u /= thick
    middle = m.p.mean(1)
    # 코 하나를 다 지은 데서 그친다
    cell, tall = thick * CELLS[2] / CELLS[0], thick * CELLS[2] / CELLS[1] / 2
    last = lambda x: np.round(edge(np.round(x / cell) * cell) / tall) * tall
    keep = middle[:, 1] > last(middle[:, 0])
    parts = [m[keep]]
    parts.append(v.log((-w / 2 - 0.25, 0.03, 0.10 + OFF), (w / 2 + 0.25, 0.05, 0.10 + OFF), 0.065, "Oak", 1))
    parts += [wrapped((a, 0.04, 0.10 + OFF), (1, 0, 0), 0.080, 0.011, 3) for a in np.arange(-w / 2 + 0.125, w / 2, 0.25)]
    for s in (-1, 1):  # 벽의 쇠못에 건 줄
        parts.append(v.rope(v.curve([(s * 1.5, 0.02, 0.17 + OFF), (s * 1.5, 0.12, 0.11 + OFF), (s * 1.48, 0.30, 0.05 + OFF), (s * 1.48, 0.42, 0.02 + OFF)], 10), 0.022))
        parts += [g.rod((s * 1.48, 0.42, -0.25), (s * 1.48, 0.45, 0.10 + OFF), 0.024)]
    needle = None
    for a in np.arange(-w / 2 + cell / 2, w / 2, cell / 2):  # 마지막 줄에서 늘어진 실
        top = float(last(a))
        long = dice.uniform(0.35, 1.0) if dice.random() < 0.8 else dice.uniform(1.1, 1.6)
        z = float(bend(np.array(a), np.array(top)))
        sway = dice.normal(0, 0.05, 2)
        q = np.linspace(0, 1, 7)
        parts.append(strings([np.stack([a + sway[0] * q ** 1.5 + 0.018 * np.sin(q * 9 + a * 7), top + 0.03 - long * q, z + sway[1] * q + 0.012 * np.sin(q * 7 + a * 5)], 1)], 0.0125, 1.25))
        if needle is None and a > 0.5:
            needle = (a, top - long * 0.55, z + 0.05)
    # 그물바늘: 끝이 뾰족하고 뒤가 갈라진 나무쪽에 실이 감겼다
    shape = [(-0.030, 0.0), (-0.032, 0.16), (-0.020, 0.27), (0.0, 0.33), (0.020, 0.27), (0.032, 0.16), (0.030, 0.0), (0.012, 0.0), (0.010, 0.05), (-0.010, 0.05), (-0.012, 0.0)]
    n = len(shape)
    points = [(x, y, z) for z in (0.006, -0.006) for x, y in shape]
    fan = [(0, 1, 9), (0, 9, 10), (1, 2, 5), (2, 3, 4), (2, 4, 5), (1, 5, 9), (9, 5, 8), (5, 6, 8), (6, 7, 8)]
    body = quads(points, [f[::-1] for f in fan] + [tuple(k + n for k in f) for f in fan] + [(k, (k + 1) % n, (k + 1) % n + n, k + n) for k in range(n)], "Oak")
    body = join([v.wood(body, "Oak", "y"), *[wrapped((0, 0.10 + 0.004 * k, 0), (0.15, 1, 0.1 * (-1) ** k), 0.030, 0.006, 4).scale(1, 1.6, 0.42) for k in range(3)]])
    parts.append(body.scale(2.1).spin(168, "z").spin(24).move(*needle))
    # 못에 건 실패
    x, y = SPOOL
    done, parts = parts, []
    parts += [g.rod((x, y, -0.25), (x, y + 0.02, 0.34), 0.026, "Oak"), g.lathe([(0.05, 0), (0.05, 0.17), (0.075, 0.175), (0.08, 0.10), (0.24, 0.10), (0.245, 0.112), (0.27, 0.106), (0.27, 0)], "Oak", 18).move(x, y, 0)]
    q = np.linspace(0, TAU * 15, 15 * 14)
    parts.append(strings([np.stack([x + (0.128 + 0.004 * np.sin(q * 1.31)) * np.cos(q), y + (0.128 + 0.004 * np.sin(q * 1.31)) * np.sin(q), 0.16 + 0.066 * np.sin(q / 9.4)], 1)], 0.0085, 1.05, 4))
    parts.append(g.lathe([(0.082, 0), (0.082, 0.122), (0.238, 0.122), (0.238, 0)], "Dark", 16).move(x, y, 0).tint(0.5))
    tail = v.curve([(x + 0.13, y, 0.18), (x + 0.15, y - 0.35, 0.17), (x + 0.10, y - 0.62, 0.15), (x + 0.24, y - 0.80, 0.13)], 14)
    parts.append(strings([tail], 0.0085, 1.05))
    parts = [*done, join(parts).move(-x, -y, 0).scale(1.7).move(x, y, 0)]
    return dusty(join(parts), 463, soot=0, dust=0.3)


def bale():
    """돌돌 말아 동여맨 그물 한 필. 가운데가 원점이고 x로 누웠다. 줄은 꼭대기의 고리에 맨다."""
    n, k = 32, 18
    # 허리를 감은 셋과 길이로 두른 둘: 줄이 놓인 평면의 법선과 가운데에서 비킨 거리
    ties = [(np.array(d) / np.linalg.norm(d), o) for d, o in (((1, 0.10, 0.16), -0.42), ((1, -0.08, -0.14), 0.03), ((1, 0.06, 0.20), 0.45), ((0.04, 0.10, 1), 0.0), ((0.08, 1, -0.12), -0.06))]

    def skin(d, out=0.0, wild=0.0, seed=0):
        """방향 d에서 겉까지의 자리. 줄이 조인 데는 패고 밑은 제 무게로 퍼졌다."""
        r = ((np.abs(d[..., 0]) / 0.80) ** 4 + (np.hypot(d[..., 1], d[..., 2]) / 0.71) ** 4) ** -0.25
        p = d * r[..., None]
        r = r + 0.035 * g.solid_noise(d, 2.2, 471) + 0.018 * g.solid_noise(d, 5.5, 472) + wild * g.solid_noise(d, 7.5, 473 + seed)
        for t, o in ties:
            r = r - 0.055 * np.exp(-((p @ t - o) / 0.075) ** 2)
        p = d * (r + out)[..., None]
        p[..., 1] = np.where(p[..., 1] < -0.45, -0.45 + (p[..., 1] + 0.45) * 0.80, p[..., 1])
        return p

    def onto(d, out, *planes):
        """방향 d에서 시작해 겉에서 그 평면들 위인 자리."""
        for _ in range(12):
            p = skin(d, out)
            for t, o in planes:
                p = p - np.multiply.outer(p @ t - o, t)
            d = p / np.linalg.norm(p, axis=-1, keepdims=True)
        return skin(d, out)

    def ball(out, slot, scale, tone, wild, seed):
        q, t = np.meshgrid(TAU * np.arange(n + 1) / n, np.pi * (np.arange(k + 1) / k), indexing="ij")
        d = np.stack([np.cos(t), np.cos(q) * np.sin(t), np.sin(q) * np.sin(t)], -1)
        p = skin(d, out, wild, seed)
        uv = np.stack([q / TAU * scale[0], t / np.pi * scale[1]], -1) + (0, 0.3 * seed)
        if slot == "Bark":
            uv = np.stack([0.2 + 0.75 * np.abs((4 * q / np.pi) % 2 - 1), 2 * t / np.pi], -1)
        f = [(i * (k + 1) + j, (i + 1) * (k + 1) + j, (i + 1) * (k + 1) + j + 1, i * (k + 1) + j + 1) for i in range(n) for j in range(k)]
        m = quads(p.reshape(-1, 3), f, slot, uv.reshape(-1, 2))
        if (m.n[:, 0] * m.p.mean(1)).sum() < 0:
            m = Mesh(m.p[:, ::-1], -m.n[:, ::-1], m.u[:, ::-1], m.m)
        return smooth(m, 80).tint(tone)
    parts = [ball(-0.02, "Bark", (1, 1), 0.72, 0.05, 0), *(ball(0.008 * k, "Net", (4 - k % 2, 2 + k % 2), 0.85 + 0.05 * k, 0.05, 1 + k) for k in range(6))]
    # 겹겹이 말린 그물의 결: 뭉치를 도는 실타래. 두 끝에서는 말린 켜가 동그랗게 보인다
    lines = []
    for _ in range(130):
        axis = np.array((1.0, dice.normal(0, 0.12), dice.normal(0, 0.12)))
        axis /= np.linalg.norm(axis)
        a = np.cross(axis, (0, 1, 0.1))
        a /= np.linalg.norm(a)
        b = np.cross(axis, a)
        off, start, long = dice.uniform(-0.98, 0.98), dice.uniform(0, TAU), dice.uniform(1.2, 4.0)
        q = start + np.linspace(0, long, 11)
        d = (np.cos(q)[:, None] * a + np.sin(q)[:, None] * b) * math.sqrt(1 - off ** 2) + axis * (off + 0.05 * np.sin(q * 5 + start))[:, None]
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        lines.append(skin(d, dice.uniform(0.0, 0.05)))
    parts.append(strings(lines, 0.012, 1.35))
    for x, z, spin in ((0.24, 0.66, 0), (-0.16, 0.68, 180)):  # 덜 말려 늘어진 그물 자락
        parts.append(hung(-0.26, 0.26, -0.52, 0, lambda x, y: draped(x * 3, y * 3, 475 + spin, 0.05) - 0.10 * y, 0.09).move(x, 0.02, z).spin(spin))
    net_, parts = parts, []
    # 엇갈려 동여맨 밧줄. 타르를 먹여 검고, 옅은 그물 위에서 도드라진다
    for t, o in ties:
        a = np.cross(t, (0, 1, 0.01) if abs(t[1]) < 0.9 else (1, 0, 0.01))
        a /= np.linalg.norm(a)
        q = np.linspace(0, TAU, 41)[:-1]
        parts.append(v.rope(onto(np.cos(q)[:, None] * a + np.sin(q)[:, None] * np.cross(t, a), 0.045, (t, o)), 0.040, True))
    for t, o in ties[:3]:  # 줄이 엇갈린 데의 매듭
        for long in ties[3:]:
            c = np.cross(t, long[0])
            for d in (c / np.linalg.norm(c), -c / np.linalg.norm(c)):
                at = onto(d, 0.060, (t, o), long)
                parts.append(v.rope([at + np.cross(d, t) * a + t * b + d * 0.02 for a, b in v.girdle(0.055, 0.055, 0.9)[::3]], 0.022, True))
    parts = [*net_, join(parts).tint(0.34, 0.31, 0.28)]
    # 그물 끝에 매달린 돌추
    for j in range(11):
        q = TAU * j / 11 + dice.normal(0, 0.12)
        low = dice.uniform(-0.62, -0.15)
        d = np.array((math.cos(q), low, math.sin(q)))
        d /= np.linalg.norm(d)
        at = skin(d, 0.055)
        s = dice.uniform(0.085, 0.12)
        m = g.stone(s * 1.5, s * 1.15, s, 120, s * 0.40, 0.02, 3, "Hewn").tint(1.15)
        right = np.cross((0, 1, 0), d)
        parts.append(g.set_(m, at, right, np.cross(d, right)))
        parts.append(wrapped(at, right, s * 0.62, 0.0075, 3))
    # 꼭대기의 고리
    top = skin(np.array((0.0, 1.0, 0.0)), 0.0)[1]
    parts.append(v.rope([(0.085 * math.cos(q) * (1 + 0.15 * math.sin(q)), top + 0.085 + 0.125 * math.sin(q), 0.01 * math.cos(3 * q)) for q in np.linspace(0, TAU, 25)[:-1]], 0.030, True))
    parts += [v.rope([(a, top + 0.02 + 0.045 * j, b) for a, b in v.girdle(0.075, 0.060, 0.8)[::3]], 0.018, True) for j in range(3)]
    for _ in range(16):  # 풀려 늘어진 실
        q, low = dice.uniform(0, TAU), dice.uniform(-0.7, 0.2)
        d = np.array((math.cos(q), low, math.sin(q)))
        d /= np.linalg.norm(d)
        at = skin(d, 0.05)
        parts.append(strings([[at, at + d * 0.04 - (0, 0.06, 0), at + d * dice.uniform(0.02, 0.06) - (0, dice.uniform(0.14, 0.34), 0)]], 0.0085, 1.05))
    return dusty(join(parts), 474, soot=0.25, dust=0.4, far=0.25, rays=24, dark=0.42)


def roller():
    """밧줄이 넘는 굴대. 가운데가 원점이고 축은 x다. 가운데가 밧줄에 패었다."""
    long, wide = ROLLER
    r = wide / 2
    z = np.array([-0.5, -0.485, -0.44, -0.36, -0.22, -0.09, -0.05, -0.02, 0.02, 0.05, 0.09, 0.22, 0.36, 0.44, 0.485, 0.5]) * long
    worn = np.array([0.90, 0.98, 1.0, 0.985, 0.98, 0.965, 0.89, 0.865, 0.865, 0.885, 0.965, 0.98, 0.985, 1.0, 0.98, 0.90]) * r
    m = g.lathe([(z[0], 0), *zip(z, worn), (z[-1], 0)], "Oak", 28)
    q = np.arctan2(m.p[..., 1], m.p[..., 0])
    m.p[..., :2] *= (1 + 0.012 * noise(q * 2.5 + 9, m.p[..., 2] * 0.8 + 9, 481))[..., None]
    parts = [m]
    for k in range(14):  # 마른 나무의 갈라진 금
        a, z0, l = dice.uniform(0, TAU), dice.uniform(-1.3, 0.7), dice.uniform(0.25, 0.8)
        d, t = np.array((math.cos(a), math.sin(a), 0)), np.array((-math.sin(a), math.cos(a), 0))
        s = np.linspace(0, 1, 6)
        rr = np.interp(z0 + l * s, z, worn) + 0.003
        wob = 0.010 * noise(s * 4 + k, s * 0 + 3, 482)
        points = [p for i in range(6) for p in (d * rr[i] + t * (wob[i] - 0.006 * math.sin(math.pi * s[i])) + (0, 0, z0 + l * s[i]), d * rr[i] + t * (wob[i] + 0.006 * math.sin(math.pi * s[i])) + (0, 0, z0 + l * s[i]))]
        parts.append(quads(points, [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(5)], "Dark", [(0.1, 0.1)] * 12).tint(0.12))
    for s in (-1, 1):
        parts.append(g.lathe([(s * 1.36 - 0.03, r * 0.9), (s * 1.36 - 0.03, r + 0.008), (s * 1.36 + 0.03, r + 0.008), (s * 1.36 + 0.03, r * 0.9)], "Iron", 28))
        parts.append(g.lathe([(s * long / 2 - 0.05, 0), (s * long / 2 - 0.05, 0.045), (s * long / 2 + 0.21, 0.042), (s * long / 2 + 0.21, 0)] if s > 0 else [(-long / 2 - 0.21, 0), (-long / 2 - 0.21, 0.042), (-long / 2 + 0.05, 0.045), (-long / 2 + 0.05, 0)], "Iron", 14))
    return dusty(join(parts).spin(90), 483, soot=0, far=0.3, dark=0.4)


def loops():
    """높은 데로 뛰던 이의 디딤 고리 둘. 밧줄 두 가닥 끝에 발판을 꿰었다. 매단 데가 원점이다."""
    parts = []
    for x, tilt, long in ((-0.135, -3.0, 0.98), (0.135, 4.0, 1.05)):
        m = []
        for s in (-1, 1):
            m.append(v.rope(v.curve([(0.012 * s, 0.03, 0), (0.020 * s, -0.10, 0.006 * s), (0.05 * s, -0.40, 0), (0.098 * s, -long + 0.10, 0), (0.108 * s, -long, 0), (0.104 * s, -long - 0.05, 0)], 50), 0.017))
            m.append(v.rope([(0.108 * s + a, -long - 0.045, b) for a, b in v.girdle(0.026, 0.026, 0.9)[::4]], 0.017, True))  # 발판 밑의 매듭
            m += [strings([[(0.108 * s, -long - 0.05, 0.012 * k), (0.108 * s + 0.012 * k, -long - 0.10, 0.012), (0.108 * s + 0.022 * k, -long - dice.uniform(0.12, 0.17), 0.018)]], 0.006) for k in (-1, 1)]
        tread = v.refine(v.beam((-0.150, -long, 0), (0.150, -long, 0), 0.115, 0.036, "Oak", detail=2), 0.06)
        tread.p[..., 1] -= 0.010 * np.exp(-(tread.p[..., 0] / 0.07) ** 2) * (tread.p[..., 1] > -long)  # 발이 닳린 자리
        m.append(smooth(tread, 40).tint(*GREY * 0.95))
        m.append(wrapped((0, -0.125, 0), (0, 1, 0), 0.034, 0.008, 4))
        m.append(wrapped((0, -0.04, 0), (0.3, 1, 0), 0.030, 0.008, 3))
        parts.append(join(m).spin(tilt, "z").spin(dice.uniform(-24, 24)).move(x, 0, 0))
    parts.append(g.rod((-0.25, 0.022, 0), (0.25, 0.022, 0), 0.016))
    return dusty(join(parts), 490, soot=0)


def gloves(kind):
    """그물 짓는 이의 가죽장갑 한 켤레. 소매 끝의 고리로 못에 걸려 손가락이 밑으로 처졌다. 0은 해지고 바랬고 2는 거의 새것이다."""
    cell = 0.0052
    lo, hi = np.array((-0.115, -0.42, -0.075)), np.array((0.125, 0.012, 0.085))
    axes = [np.arange(a, b, cell, "f4") for a, b in zip(lo, hi)]
    parts = []
    tone = ((0.80, 0.74, 0.64), (0.33, 0.275, 0.22), (0.135, 0.11, 0.085))[kind]
    for hand in (-1, 1):
        s = np.stack(np.meshgrid(*axes, indexing="ij"), -1)
        ball, limb, slab_, sheet, add, cut = g.tools(s)
        curl = dice.uniform(0.6, 1.2)
        palm = ball((0, -0.225, 0.0), (0.047, 0.060, 0.021))
        palm = add(palm, limb(((0, -0.155, 0), 0.030), ((0, -0.21, 0), 0.034), wide=1.25), 0.03)
        for k, (x, long, r) in enumerate(((-0.034, 0.088, 0.0125), (-0.0115, 0.108, 0.0135), (0.012, 0.102, 0.0135), (0.0345, 0.080, 0.0120))):
            if kind == 0 and k == 3 and hand > 0:
                long *= 0.45  # 새끼손가락은 닳아 끊겼다
            bend_, out_ = curl * dice.uniform(0.010, 0.030), x * dice.uniform(0.20, 0.42)
            palm = add(palm, limb(((x, -0.262, 0.0), r * 1.12), ((x + out_ * 0.5, -0.275 - long * 0.5, bend_ * 0.4), r * 1.06), ((x + out_, -0.275 - long, bend_ + 0.004), r * 0.90)), 0.010)
        palm = add(palm, limb(((-0.034, -0.195, 0.004), 0.021), ((-0.066, -0.238, 0.016), 0.0175), ((-0.082, -0.292, 0.028), 0.0135)), 0.016)
        # 넓은 소매. 속이 비었다
        flare = 0.062 if kind else 0.056
        cuff = limb(((0, -0.160, 0), 0.036), ((0, -0.03, 0.0), flare), ((0, 0.05, 0), flare + 0.004), wide=1.18)
        hole = limb(((0, -0.115, 0), 0.026), ((0, -0.03, 0.0), flare - 0.0085), ((0, 0.05, 0), flare - 0.004), wide=1.18)
        rim = s[..., 1] + 0.010 + (0.012 if kind == 0 else 0.004) * np.sin(s[..., 0] * 70 + kind)
        body = np.maximum(add(palm, cuff, 0.02), rim)
        # 접힌 주름과 손등의 결
        crease = 0.0032 * np.sin(s[..., 1] * 210 + 6 * g.solid_noise(s, 16, 495 + kind)) * np.exp(-((s[..., 1] + 0.155) / 0.055) ** 2) + 0.0030 * g.solid_noise(s, 32, 496 + kind) + 0.0016 * g.solid_noise(s, 75, 497)
        body = np.maximum(body + crease, -hole)
        if kind == 0:  # 손바닥이 뚫렸다
            body = cut(body, ball((0.006, -0.225, 0.028), (0.020, 0.026, 0.020)), 0.004)
        m = g.shell_of(np.clip(body, -0.05, 0.05), lo, cell)
        out = np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0])
        if (m.p.mean(1) * out).sum() < 0:
            m.p = m.p[:, ::-1]
        m = smooth(m, 180, 1100)
        m = v.fit(m, "Bark", (0.24, 0.1, 0.62, 0.62))
        k = 0.5 + 0.5 * g.solid_noise(m.p, 22, 498)
        m.c = (0.72 + 0.40 * k)[..., None] * np.array(tone)
        g.blend(m, (1 - ease(-0.36, -0.28, m.p[..., 1])) * 0.6, (0.62, 0.56, 0.50))  # 손끝의 때
        bits = [m]
        # 소매의 단과 손등의 바느질
        ring = [(math.cos(q) * flare * 1.19, -0.024, math.sin(q) * (flare + 0.0015)) for q in np.linspace(0, TAU, 33)]
        light = np.array(tone) * 1.5
        bits.append(strings([ring], 0.0042, light, 4))
        for x in (-0.018, 0.0, 0.019):
            bits.append(strings([[(x, y, 0.0225 + 0.004 * math.sin((y + 0.26) * 30)) for y in np.linspace(-0.25, -0.175, 5)]], 0.0022, light))
        bits.append(v.rope([(0.020 * math.cos(q), 0.002 + 0.034 * math.sin(q), -flare + 0.004) for q in np.linspace(0, TAU, 13)[:-1]], 0.0065, True))
        m = join(bits)
        if hand > 0:
            m = m.turn(np.diag((-1.0, 1, 1)))
        parts.append(m.spin(hand * dice.uniform(14, 30)).spin(hand * -dice.uniform(4, 8), "z").move(hand * 0.072, -0.012, 0.012 * hand))
    m = join(parts)
    m = g.shaded(m, far=0.12, rays=24, dark=0.35).scale(1.3)  # 막 너머 다섯 걸음 밖에서도 장갑으로 읽히는 크기
    return m


# --- 뼈 --------------------------------------------------------------------------

def boned(path, name):
    """`v.write`가 적은 파일에 뼈를 따르는 비율을 덧붙인다. 정점마다 둘레의 네 뼈를 자리로 잰다."""
    data = Path(path).read_bytes()
    size = struct.unpack("<I", data[12:16])[0]
    head, blob = json.loads(data[20:20 + size]), bytearray(data[28 + size:])
    mesh = next((m for m in head["meshes"] if m["name"] == name), None)
    for part in mesh["primitives"] if mesh else ():
        a = head["accessors"][part["attributes"]["POSITION"]]
        p = np.frombuffer(blob, "<f4", a["count"] * 3, head["bufferViews"][a["bufferView"]]["byteOffset"]).reshape(-1, 3).copy()
        at = np.clip((p[:, [0, 2]] / NET[:2] + 1) / 2, 0, 1) * (BONES - 1)
        low = np.minimum(at.astype(int), BONES - 2)
        f = at - low
        corner = np.array([(0, 0), (1, 0), (0, 1), (1, 1)])
        joint = ((low[:, None, 0] + corner[:, 0]) + (low[:, None, 1] + corner[:, 1]) * BONES).astype("u1")
        weight = np.where(corner[:, 0], f[:, None, 0], 1 - f[:, None, 0]) * np.where(corner[:, 1], f[:, None, 1], 1 - f[:, None, 1])
        for key, values, code in (("JOINTS_0", joint, 5121), ("WEIGHTS_0", weight.astype("<f4"), 5126)):
            blob.extend(b"\0" * (-len(blob) % 4))
            head["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": values.nbytes, "target": 34962})
            blob.extend(values.tobytes())
            head["accessors"].append({"bufferView": len(head["bufferViews"]) - 1, "componentType": code, "count": len(p), "type": "VEC4"})
            part["attributes"][key] = len(head["accessors"]) - 1
    blob.extend(b"\0" * (-len(blob) % 4))
    head["buffers"][0]["byteLength"] = len(blob)
    text = json.dumps(head, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    Path(path).write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(blob)) + struct.pack("<I4s", len(text), b"JSON") + text + struct.pack("<I4s", len(blob), b"BIN\0") + blob)


MODELS = {
    "LoftNet": net, "LoftScreen": screen, "LoftSides": sides,
    **{f"LoftWall{k}": (lambda a=a: wall(a)) for k, a in enumerate((336, 246, 156, 66))},
    "LoftRoof0": lambda: roof(0), "LoftRoof1": lambda: roof(1), "LoftFloor": floor,
    "LoftArch": arch, "LoftDoor": doorway, "LoftLanding": landing,
    "LoftDeck0": first_deck, "LoftDeck1": lambda: deck(*DECKS[1][:2], (False, True)), "LoftDeck2": third_deck, "LoftDeck3": fourth_deck, "LoftDeck4": last_deck,
    "LoftFace": face, "LoftFrame": frame, "LoftSill": sill, "LoftNetSmall": small_net, "LoftNetHalf": half_net,
    "LoftBale": bale, "LoftRoller": roller, "LoftLoops": loops,
    **{f"LoftGloves{k}": (lambda k=k: gloves(k)) for k in range(3)},
}


def main(hollow, abandoned, path, only=""):
    global dice
    v.bpy.ops.wm.read_factory_settings(use_empty=True)
    a = v.Source(hollow)

    def unit(m):
        m = m.foot()
        lo, hi = m.bounds()
        return m.scale(*(1 / (hi - lo)))
    beam, pole = a.mesh("S_Worn_Wooden_Beam"), a.mesh("S_Modular_Fence_ufflaitdw_lod3_Var1")
    v.BEAMS = [unit(smooth(beam, 50, n)) for n in (64, 170, 420, 30)]
    v.LOGS = [unit(smooth(pole, 60, n)) for n in (80, 260, 900)]
    meshes, total = {}, 0
    for seed, (name, make) in enumerate(MODELS.items()):
        if only and name not in only.split(","):
            continue
        dice = np.random.default_rng(1500 + seed)  # 하나를 고쳐도 나머지가 달라지지 않는다
        g.dice, v.rng = np.random.default_rng(1600 + seed), np.random.default_rng(1700 + seed)
        m = meshes[name] = make()
        m.c[m.m == v.SLOTS.index("Iron")] *= (0.38, 0.54, 0.70)  # 처마 밑의 녹은 붉지 않고 검다
        if name in DRY:
            m.c[np.isin(m.m, [v.SLOTS.index(k) for k in ("Hewn", "Mossy", "Rubble", "Iron")])] /= DRY_TINT
        m.m = np.where(m.m == v.SLOTS.index("Mossy"), v.SLOTS.index("Hewn"), m.m)
        lo, hi = m.bounds()
        total += len(m.p)
        assert np.abs(m.p).max() < 33 and np.isfinite(m.p).all() and np.isfinite(m.n).all() and np.isfinite(m.u).all() and np.isfinite(m.c).all(), (name, lo, hi)
        print(f"{name:14} {len(m.p):6} {lo.round(2).tolist()} {hi.round(2).tolist()} {[v.SLOTS[k] for k in np.unique(m.m)]}", flush=True)
    v.SLOTS.remove("Mossy")
    v.write(path, meshes, sheets(a))
    boned(path, "LoftNet")
    size = Path(path).stat().st_size
    print("삼각형", total, "크기", round(size / 1e6, 1), "MB")
    assert size < 21_500_000, size


if __name__ == "__main__":
    main(*sys.argv[sys.argv.index("--") + 1:][:4])
