"""층마다의 가게를 이루는 기물. 상과 값표, 모리의 지하실, 한결의 홀, 그리고 한결.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/shops.py -- \\
    game/assets/dressing/shops.glb [미리보기.png]

ONLY="이름 이름"을 주면 그 모형만 만든다. 빚는 방법은 clay.py, 몸은 bosses.py의 mole이다. y가 위고, 벽에 붙는 것은 +z를 본다.
상(`*Stand`)의 원점은 바닥에서 0.5 위, 값표(`*Tag`)의 원점은 판의 가운데이고 말뚝은 2.05 밑에서 바닥에 닿는다.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from bosses import *

IRON, BRASS, OAK = (0x101114, 0x3C3B3E, 0.10), (0x3E2C14, 0xA98444, 0.10), (0x1C120A, 0x5A4028, 0.05)
PHI = (1 + math.sqrt(5)) / 2


def box(p, at, half, r=0.0):
    q = np.abs(p - v(*at)) - v(*half) + r
    return np.linalg.norm(np.maximum(q, 0), axis=1) + np.minimum(q.max(1), 0) - r


def grain(k, along, size=0.05):
    """along(0~2) 축으로 긴 나뭇결."""
    q = k.p.copy()
    q[:, along] *= 0.12
    return noise(q, size)


def planks(k, d, coord, wide, along, tones=OAK):
    """coord를 wide마다 끊은 널. 이음매가 패고 널마다 빛깔이 다르다."""
    n = np.floor(coord / wide)
    gap = np.abs(coord / wide - n - 0.5) * wide
    tone = k.mix(*tones) * (0.75 + 0.5 * ((n * 0.618) % 1))[:, None] * (1 + 0.35 * grain(k, along))[:, None]
    k.add(d + 0.020 * smooth(wide / 2 - 0.022, wide / 2, gap) + 0.004 * grain(k, along, 0.03), tone, 0.006)


def rock(k, low, high, size):
    """얼룩이 심하지 않은 돌빛."""
    t = (0.5 + 0.28 * noise(k.p, size) + 0.16 * noise(k.p, size * 0.22))[:, None]
    return rgb(low) * (1 - t) + rgb(high) * t


def moss(k, amount, low, high):
    p = k.p
    on = smooth(0.05, 0.5, noise(p, 0.26) + 0.5 * noise(p, 0.07)) * smooth(high, low, p[:, 1])
    k.paint(amount * on, k.mix(0x18200F, 0x4C5A32, 0.05))


# ---- 상

def cask_stand(k):
    """모리의 상. 술통에 두꺼운 널을 얹었다."""
    p = k.p
    x, y, z = p.T
    a = np.arctan2(z, x)
    r = np.hypot(x, z)
    planks(k, np.maximum(r - 0.50 - 0.11 * (1 - ((y + 0.14) / 0.38) ** 2), np.abs(y + 0.14) - 0.36) * 0.9, a * 0.55, 0.19, 1)
    for h in (-0.40, -0.22, 0.02):
        hoop = 0.515 + 0.11 * (1 - ((h + 0.14) / 0.38) ** 2)
        k.add(np.maximum(np.abs(r - hoop) - 0.014, np.abs(y - h) - 0.036), k.mix(0x17120F, 0x4E3A2C, 0.08), 0.006)
    warp = 0.010 * np.sin(x * 3 + np.floor(z / 0.31) * 2) + 0.008 * noise(p, 0.2)
    ends = 0.84 + 0.03 * np.sin(np.floor(z / 0.31) * 5.1)
    planks(k, np.maximum(np.maximum(np.abs(x) - ends, np.abs(z) - 0.62), np.abs(y - 0.29 + warp) - 0.055) * 0.9, z, 0.31, 0, (0x2A1C10, 0x74573A, 0.05))
    for sx in (-0.66, 0.66):
        k.add(np.maximum(np.abs(x - sx) - 0.035, np.maximum(np.abs(z) - 0.635, np.abs(y - 0.29) - 0.068)), k.mix(*IRON), 0.006)
        for sz in (-0.46, -0.15, 0.16, 0.47):
            k.add(ball(p, (sx, 0.355, sz), (0.05, 0.03, 0.05)), k.mix(*IRON), 0.005)
    # 촛농이 흐른 자국
    k.paint(0.7 * (y > 0.3) * smooth(0.12, 0.09, np.hypot(x + 0.62, z + 0.42) + 0.03 * noise(p, 0.05)), 0xA89C80)


def root_stand(k):
    """달래의 상. 무너진 난간돌에 우물 덮개를 얹었고 뿌리가 감았다."""
    p = k.p
    x, y, z = p.T
    rough = 0.020 * noise(p, 0.14) + 0.008 * noise(p, 0.04)
    stone = rock(k, 0x2C3032, 0x767A74, 0.16)
    for i, (at, half) in enumerate((((-0.24, -0.36, 0.05), (0.40, 0.17, 0.44)), ((0.36, -0.35, -0.06), (0.24, 0.18, 0.38)), ((0.02, -0.04, 0.0), (0.52, 0.15, 0.40)))):
        k.add(box(p, at, half, 0.06) + rough, stone * (0.85 + 0.15 * i), 0.01)
    slab = np.maximum(polygon(x, z, [(-0.82, -0.60), (0.55, -0.64), (0.84, -0.36), (0.80, 0.46), (0.52, 0.62), (-0.60, 0.60), (-0.86, 0.30)]), np.abs(y - 0.235) - 0.115)
    edge = smooth(-0.12, 0.0, polygon(x, z, [(-0.82, -0.60), (0.55, -0.64), (0.84, -0.36), (0.80, 0.46), (0.52, 0.62), (-0.60, 0.60), (-0.86, 0.30)]))
    split = np.abs(x * 0.8 + z * 0.35 - 0.30 + 0.06 * noise(p, 0.18))
    k.add(slab + rough * 0.6 + 0.03 * edge * smooth(0.2, 0.8, noise(p, 0.21)) + 0.03 * smooth(0.022, 0.0, split) - 0.01, rock(k, 0x3A3E3E, 0x8C8E84, 0.22), 0.01)
    bark = k.mix(0x1A130C, 0x54402C, 0.05)
    twist = 0.010 * np.sin(y * 34 + x * 20)
    for path, wide in (([(-0.95, -0.49, 0.30), (-0.80, -0.20, 0.52), (-0.74, 0.16, 0.60), (-0.66, 0.37, 0.42), (-0.30, 0.38, 0.52)], 0.055), ([(0.92, -0.49, 0.10), (0.72, -0.12, 0.44), (0.50, 0.10, 0.62), (0.26, 0.02, 0.62), (0.05, -0.30, 0.56), (0.12, -0.49, 0.62)], 0.050), ([(-0.60, -0.49, 0.66), (-0.40, -0.16, 0.56), (-0.12, -0.02, 0.55), (0.05, 0.12, 0.62)], 0.036)):
        k.add(tube(p, path, [wide * (1.2 - 0.9 * i / (len(path) - 1)) for i in range(len(path))]) + twist, bark, 0.02)
    moss(k, 0.85, 0.05, 0.75)


def gear_stand(k):
    """한결의 상. 무쇠 기둥에 멎은 톱니바퀴를 눕히고 판을 끼웠다."""
    p = k.p
    x, y, z = p.T
    r, a = np.hypot(x, z), np.arctan2(z, x)
    iron, brass = k.mix(*IRON), k.mix(*BRASS)
    k.add(lathe(p, [(0.46, -0.5), (0.44, -0.42), (0.26, -0.34), (0.15, -0.20), (0.12, 0.0), (0.16, 0.12), (0.34, 0.20), (0.36, 0.24)]) + 0.010 * np.cos(a * 10) * (y < 0.15) * (y > -0.3), iron, 0.01)
    for i in range(4):
        t = math.tau * (i + 0.5) / 4
        c, s = math.cos(t), math.sin(t)
        k.add(tube(p, [(0.16 * c, -0.16, 0.16 * s), (0.42 * c, -0.30, 0.42 * s), (0.58 * c, -0.46, 0.58 * s)], [0.045, 0.040, 0.055]), iron, 0.02)
    rim = 0.78 + 0.065 * np.clip(np.cos(a * 22) * 2.5, -1, 1)
    k.add(np.maximum(np.maximum(r - rim, 0.60 - r), np.abs(y - 0.29) - 0.062) * 0.85, brass, 0.006)
    k.add(np.maximum(r - 0.61, np.abs(y - 0.29) - 0.040), k.mix(0x14181C, 0x39434A, 0.12), 0.006)
    k.paint((y > 0.3) * smooth(0.012, 0.004, np.abs(r - 0.50)), 0x9A7638)
    k.paint(0.5 * (y > 0.3) * smooth(0.010, 0.003, np.abs((a / math.tau * 12 + 0.5) % 1 - 0.5) * 0.4) * (np.abs(r - 0.545) < 0.03), 0x9A7638)
    # 녹청
    k.paint(0.55 * smooth(0.2, 0.7, noise(p, 0.13)) * (r > 0.6) * (y > 0.2), 0x3E6A5C)


# ---- 값표

def post(k, tones=IRON):
    """판을 꽂은 휜 쇠막대."""
    k.add(tube(k.p, [(0, -2.05, -0.02), (0.02, -1.2, -0.03), (-0.02, -0.5, -0.045), (0, 0.45, -0.05), (0.03, 0.62, -0.04)], [0.034, 0.030, 0.028, 0.026, 0.012]) + 0.004 * noise(k.p, 0.05), k.mix(*tones), 0.01)


def slate_tag(k):
    """쇠갈고리에 매단 석판. 값은 게임이 분필로 적는다."""
    p = k.p
    x, y, z = p.T
    post(k)
    iron = k.mix(*IRON)
    k.add(tube(p, [(-0.70, 0.50, -0.03), (-0.45, 0.60, -0.04), (0.0, 0.55, -0.05), (0.45, 0.61, -0.04), (0.70, 0.50, -0.03)], [0.012, 0.022, 0.028, 0.022, 0.012]), iron, 0.01)
    chip = 0.030 * noise(p, 0.17) + 0.014 * noise(p, 0.05)
    edge = polygon(x, y, [(-0.88, -0.38), (-0.66, -0.43), (0.70, -0.42), (0.90, -0.22), (0.87, 0.36), (0.40, 0.40), (-0.86, 0.39)]) + chip
    k.add(np.maximum(edge, np.abs(z - 0.004 * noise(p, 0.3)) - 0.030) * 0.8, k.mix(0x14191D, 0x343C42, 0.25) * (1 + 0.25 * noise(p * v(0.3, 1, 1), 0.035))[:, None], 0.006)
    # 문질러 지운 분필
    k.paint(0.16 * (z > 0) * smooth(-0.1, 0.6, noise(p * v(0.4, 1, 1), 0.22)) * smooth(-0.03, -0.14, edge), 0xB8B4A4)
    for s in (-0.56, 0.56):
        for h in (0.36, 0.43, 0.50):
            k.add(ring(p, (s, h, 0.0), (1, 0, 0) if h == 0.43 else (0, 0, 1), 0.030, 0.010), iron, 0.003)


def flip_tag(k):
    """값이 넘어가는 한결의 숫자판. 위아래로 나뉜 검은 판을 놋쇠 틀이 물었다."""
    p = k.p
    x, y, z = p.T
    post(k)
    brass = k.mix(*BRASS)
    k.add(np.maximum(box(p, (0, 0, 0), (0.92, 0.46, 0.06), 0.05), -box(p, (0, 0, 0.06), (0.80, 0.35, 0.09), 0.02)), brass, 0.005)
    for s in (-1, 1):
        k.add(box(p, (0, s * 0.178, 0.0), (0.79, 0.168, 0.028), 0.012), k.mix(0x0E1012, 0x23272C, 0.2), 0.002)
        k.add(np.maximum(np.hypot(y, z) - 0.055, np.abs(np.abs(x) - 0.86) - 0.05), brass, 0.006)
        for h in (-0.36, 0.36):
            k.add(ball(p, (s * 0.84, h, 0.06), (0.07, 0.07, 0.04)), k.mix(*IRON), 0.004)
    for cx, cy, wide, teeth in ((0.52, 0.55, 0.20, 12), (0.18, 0.50, 0.13, 9)):
        q, t = np.hypot(x - cx, y - cy), np.arctan2(y - cy, x - cx)
        k.add(np.maximum(np.maximum(q - wide - 0.022 * np.clip(np.cos(t * teeth) * 2, -1, 1), 0.35 * wide - q), np.abs(z + 0.045) - 0.022) * 0.8, brass * 0.8, 0.004)
    k.paint(0.5 * smooth(0.3, 0.8, noise(p, 0.12)) * (np.abs(y) > 0.36), 0x3E6A5C)


# ---- 바닥

def flags(k, outline, seed, tones, rows=(0.62, 1.05), long=(0.8, 1.7), holes=()):
    """줄을 지어 깐 판석. 윗면은 0이고 저마다 꺼지고 금이 갔다. holes는 뚫린 네모 (x, z, 반폭)이다."""
    p = k.p
    x, y, z = p.T
    luck = np.random.default_rng(seed)
    xs, zs = zip(*outline)
    height, color = np.full(len(p), -0.10, np.float32), np.tile(rgb(0x121310), (len(p), 1))
    warp = 0.020 * noise(p, 0.28) + 0.009 * noise(p, 0.09)
    low = min(zs)
    while low < max(zs):
        high = low + luck.uniform(*rows)
        cuts = [min(xs) - luck.uniform(0, 1)]
        while cuts[-1] < max(xs):
            cuts.append(cuts[-1] + luck.uniform(*long))
        cuts = np.array(cuts)
        who = np.clip(np.searchsorted(cuts, x) - 1, 0, len(cuts) - 2)
        near, far, n = x - cuts[who], cuts[who + 1] - x, len(cuts)
        inside = np.minimum(np.minimum(z - low, high - z), np.minimum(near, far)) - 0.020 + warp
        sunk, lean, tone, warm = luck.uniform(-0.040, 0.0, n), luck.uniform(-0.026, 0.026, (n, 2)), luck.uniform(0.60, 1.12, n), luck.uniform(-0.05, 0.08, n)
        top = sunk[who] + lean[who, 0] * (near - far) / 2 + lean[who, 1] * (z - low - 0.4) - 0.055 * smooth(0.07, 0.0, inside) + 0.007 * noise(p, 0.14) - 0.022 * smooth(0.55, 0.9, noise(p, 0.45))
        split = np.abs(near - 0.55 - 0.6 * (z - low) + 0.06 * noise(p, 0.16))
        broken = np.isin(who, luck.choice(n, max(1, n // 4), replace=False))
        top = np.minimum(top, 0.0) - 0.045 * broken * smooth(0.035, 0.0, split)
        on = inside > 0
        height = np.where(on, np.maximum(height, top), height)
        t = (0.5 + 0.5 * noise(p, 0.33))[:, None]
        stone = (rgb(tones[0]) * (1 - t) + rgb(tones[1]) * t) * (tone[who] * (1 + 0.25 * noise(p, 0.05)))[:, None] * np.stack([1 + warm[who], np.ones(len(p)), 1 - warm[who]], 1)
        stone = stone * (1 - 0.6 * broken * smooth(0.05, 0.0, split))[:, None]
        w = smooth(0.0, 0.03, inside)[:, None]
        color = color * (1 - w) + stone * w
        low = high
    d = np.maximum(polygon(x, z, list(outline)), np.maximum((y - height) * 0.75, -0.17 - y))
    for hx, hz, half in holes:
        d = np.maximum(d, half - np.maximum(np.abs(x - hx), np.abs(z - hz)))
    k.d, k.c = d.astype(np.float32), np.clip(color, 0, 1).astype(np.float32)


def cellar_floor(k):
    """모리의 ㄱ자 지하실의 바닥. 자리는 sim/src/shop.rs의 `cellar`와 같다."""
    flags(k, [(-0.3, -2.9), (8.7, -2.9), (8.7, -8.3), (16.7, -8.3), (20.3, -4.7), (20.3, 7.6), (-0.3, 7.6)], 5, (0x2E2A28, 0x7A7068), holes=[(14.2, 0.6, 2.2)])
    p = k.p
    # 통에서 샌 술과 물이 밴 자리, 벽 밑의 검은 때
    for sx, sz, wide in ((17.8, -1.0, 1.6), (4.6, 2.8, 1.2), (10.4, -6.2, 1.4)):
        k.paint(0.5 * smooth(wide, wide * 0.4, np.hypot(p[:, 0] - sx, p[:, 2] - sz) + 0.4 * noise(p, 0.5)), 0x171412)


def clock_floor(k):
    """한결의 좁아지는 홀의 바닥. 문에서 태엽까지 발길에 닳았다."""
    flags(k, [(0.0, 7.5), (0.0, 4.4), (5.0, -7.4), (15.0, -7.4), (20.0, 4.4), (20.0, 7.5)], 11, (0x282C32, 0x6C727A), (0.9, 1.25), (1.0, 2.1))
    p = k.p
    k.paint(0.30 * smooth(1.6, 0.5, np.abs(p[:, 0] - 10.0) + 0.3 * noise(p, 0.6)) * (p[:, 1] > -0.05) * smooth(1.0, 0.0, p[:, 2]), 0x8C9098)
    # 기계에서 튄 기름
    k.paint(0.55 * smooth(0.55, 0.85, noise(p, 0.7) + 0.3 * noise(p, 0.15)), 0x121110)


# ---- 모리의 지하실

def dice_pit(k):
    """주사위 판. 돌 테두리 안의 꺼진 바닥에 좀먹은 모직을 깔았다. 원점은 둘레 바닥의 높이다."""
    p = k.p
    x, y, z = p.T
    ax, az = np.abs(x), np.abs(z)
    far = np.maximum(np.maximum(ax, az), (ax + az) * 0.56)
    ring_at = np.where(ax > az, z, x) + 2.7
    stone = rock(k, 0x34302C, 0x8E857A, 0.22)
    n = np.floor(ring_at / 0.9)
    joint = np.abs(ring_at / 0.9 - n - 0.5) * 0.9
    side = np.where(ax > az, np.sign(x) * 2, np.sign(z)) + 3
    tone = 0.8 + 0.4 * ((n * 0.618 + side * 0.37) % 1)
    kerb = np.maximum(np.maximum(far - 2.62, 2.02 - np.maximum(ax, az)), np.maximum(y - 0.07, -0.62 - y))
    k.add(kerb + 0.030 * smooth(0.40, 0.45, joint) + 0.014 * noise(p, 0.12) + 0.05 * smooth(0.5, 0.85, noise(p, 0.33)) * smooth(2.3, 2.62, far) - 0.012, stone * tone[:, None], 0.01)
    # 테두리에 새긴 스무 눈금. 다섯마다 길다.
    a = (np.arctan2(z, x) / math.tau * 20) % 1
    mark = np.minimum(a, 1 - a) * math.tau / 20 * 2.35
    five = np.round(np.arctan2(z, x) / math.tau * 20) % 5 == 0
    k.d = np.maximum(k.d, -np.maximum(np.maximum(mark - 0.022, np.abs(far - 2.34) - np.where(five, 0.17, 0.08)), 0.045 - y))
    k.paint((mark < 0.035) * (np.abs(far - 2.34) < np.where(five, 0.18, 0.09)) * (y > 0.0), 0x14110F)
    felt = np.maximum(np.maximum(ax, az) - 2.05, np.maximum(y + 0.45 + 0.02 * noise(p, 0.5) - 0.05 * smooth(1.6, 2.05, np.maximum(ax, az)), -0.62 - y))
    worn = smooth(0.35, 0.65, noise(p, 0.42) + 0.35 * noise(p, 0.10) - 0.10)
    wool = k.mix(0x10201A, 0x2C4A38, 0.3) * (1 + 0.16 * np.sin(x * 160) * np.sin(z * 160))[:, None]
    k.add(felt + 0.012 * worn, wool * (1 - worn)[:, None] + rgb(0x3A3028) * worn[:, None], 0.01)
    k.paint(0.55 * (y < -0.4) * smooth(1.2, 0.2, np.hypot(x, z) + 0.3 * noise(p, 0.3)), 0x5A6A54)


def die_ways():
    """스무 면의 바깥쪽. 게임의 `shops::sides`와 같은 차례다."""
    out = [(x, y, z) for x in (1, -1) for y in (1, -1) for z in (1, -1)]
    for a in (1, -1):
        for b in (1, -1):
            out += [(0, a / PHI, b * PHI), (a / PHI, b * PHI, 0), (b * PHI, 0, a / PHI)]
    return np.array(out, np.float32) / math.sqrt(3)


def haggle_die(k):
    """값을 깎는 스무 면의 돌. 면까지의 거리가 0.6이다. 수는 게임이 새긴다."""
    p = k.p
    reach = np.sort(p @ die_ways().T, axis=1)
    top, next_ = reach[:, -1], reach[:, -2]
    edge = top - next_
    chip = 0.022 * smooth(0.035, 0.0, edge) * (0.5 + 1.4 * smooth(-0.1, 0.8, noise(p, 0.13)))
    groove = 0.012 * smooth(0.013, 0.004, np.abs(edge - 0.050))
    k.add(top - 0.60 + chip + groove + 0.004 * noise(p, 0.06), rock(k, 0x9A8F7C, 0xD6CBB4, 0.18), 0.01)
    k.paint(0.75 * smooth(0.018, 0.008, np.abs(edge - 0.050)), 0x3A2E20)
    k.paint(0.45 * smooth(0.3, 0.75, noise(p, 0.20) + 0.3 * noise(p, 0.05)), 0x5E5240)


def cellar_pier(k):
    """ㄱ자가 꺾이는 모서리의 땅딸막한 기둥. 높이 6.2."""
    p = k.p
    x, y, z = p.T
    r, a = np.hypot(x, z), np.arctan2(z, x)
    row = np.floor(y / 0.52)
    beat = (a / math.tau * 7 + 0.5 * (row % 2)) % 1
    joint = np.minimum(np.minimum(beat, 1 - beat) * math.tau / 7 * 0.8, np.abs(y / 0.52 - row - 0.5) * -0.52 + 0.26)
    stone = rock(k, 0x2E2A28, 0x857B70, 0.22) * (0.78 + 0.44 * ((np.floor(a / math.tau * 7 + 0.5 * (row % 2)) * 0.37 + row * 0.23) % 1))[:, None]
    k.add(np.maximum(r - 0.82 + 0.030 * smooth(0.035, 0.0, joint) + 0.016 * noise(p, 0.14) + 0.06 * smooth(0.55, 0.9, noise(p, 0.5)), np.maximum(-0.3 - y, y - 6.2)), stone, 0.01)
    k.add(lathe(p, [(1.12, -0.3), (1.12, 0.30), (1.02, 0.42), (1.05, 0.55), (0.86, 0.72), (0.7, 0.72)]) + 0.016 * noise(p, 0.15), rock(k, 0x34302C, 0x8E857A, 0.2), 0.02)
    k.add(lathe(p, [(0.80, 4.9), (0.95, 4.96), (0.95, 5.10), (0.84, 5.16), (0.98, 5.5), (1.32, 5.9), (1.36, 6.2), (0.7, 6.2)]) - 0.05 * np.maximum(np.cos(a * 8), 0) * smooth(5.2, 5.5, y) * smooth(5.95, 5.8, y), rock(k, 0x34302C, 0x8E857A, 0.2), 0.02)
    moss(k, 0.7, 0.2, 1.8)
    for h in (1.55, 1.75):
        k.add(np.maximum(np.abs(r - 0.835) - 0.022, np.abs(y - h) - 0.035), k.mix(0x17120F, 0x4E3A2C, 0.08), 0.005)
    k.add(ring(p, (0, 1.48, 0.90), (0.2, 0.2, 1), 0.11, 0.020), k.mix(*IRON), 0.006)


def ashlar(k, d, seed):
    """크기가 들쭉날쭉한 막돌로 쌓은 벽의 겉. d는 벽의 면까지의 거리다."""
    p = k.p
    x, y, z = p.T
    tall = 0.50
    lift = y + 0.05 * noise(p * v(1, 0, 0), 0.9)
    row = np.floor(lift / tall)
    long = 0.62 + 0.50 * ((row * 0.618 + seed) % 1)
    beat = x / long + (row * 0.37 + seed) % 1
    n = np.floor(beat)
    joint = np.minimum((0.5 - np.abs(beat - n - 0.5)) * long, (0.5 - np.abs(lift / tall - row - 0.5)) * tall) + 0.015 * noise(p, 0.10)
    luck = (row * 0.37 + n * 0.618 + seed) % 1
    face = d + 0.050 * smooth(0.045, 0.0, joint) - 0.07 * ((luck * 7.3) % 1) + 0.022 * noise(p, 0.16) + 0.13 * smooth(0.70, 0.95, noise(p, 0.75)) + 0.035
    stone = rock(k, 0x2C2826, 0x786E64, 0.25) * (0.64 + 0.60 * luck)[:, None] * np.stack([1 + 0.10 * (luck - 0.5), np.ones(len(p)), 1 - 0.12 * (luck - 0.5)], 1)
    return face, stone * (1 - 0.65 * smooth(0.035, 0.0, joint))[:, None]


def grime(k):
    """밑동의 이끼와 위에서 흘러내린 물때."""
    p = k.p
    k.paint(0.5 * smooth(0.25, 0.7, noise(p * v(1, 0.10, 1), 0.30)), 0x141413)
    k.paint(0.75 * smooth(0.15, 0.6, noise(p, 0.30) + 0.3 * noise(p, 0.08)) * smooth(1.5, 0.1, p[:, 1]), k.mix(0x18200F, 0x424E2C, 0.05))


def slabbed(k, d):
    p = k.p
    return np.maximum(np.maximum(d, -0.45 - p[:, 2]), np.maximum(np.abs(p[:, 0]) - 2.0, np.maximum(-0.3 - p[:, 1], p[:, 1] - 10.0)))


def cellar_wall(k):
    """지하실의 벽 한 칸. 폭 4, 높이 10이고 z=0이 겉면이다."""
    face, stone = ashlar(k, k.p[:, 2], 0.13)
    k.add(slabbed(k, face), stone, 0.005)
    y, z = k.p[:, 1], k.p[:, 2]
    k.add(np.maximum(np.abs(k.p[:, 0]) - 2.0, np.maximum(np.abs(y - 6.1 - 0.05 * noise(k.p, 0.4)) - 0.13, np.abs(z - 0.08) - 0.16)) + 0.02 * noise(k.p, 0.12), rock(k, 0x3A3430, 0x82786C, 0.2), 0.02)
    grime(k)


def cellar_niche(k):
    """막힌 홍예가 있는 벽 한 칸. 속으로 0.4 들어간다."""
    p = k.p
    x, y, z = p.T
    face, stone = ashlar(k, z, 0.71)
    back, dark = ashlar(k, z + 0.42, 0.37)
    side = np.where(y > 2.7, np.hypot(np.abs(x) + 0.35, y - 2.7) - 1.65, np.abs(x) - 1.30)
    k.add(slabbed(k, np.maximum(face, -side)), stone, 0.005)
    k.add(np.maximum(np.maximum(back, -0.88 - z), np.maximum(side - 0.2, -0.3 - y)), dark * 0.62, 0.005)
    # 홍예를 두른 쐐기돌
    turn = np.where(y > 2.7, np.arctan2(y - 2.7, np.abs(x) + 0.35) * 1.8, (y - 2.7))
    n = np.floor(turn / 0.40)
    gap = 0.030 * smooth(0.17, 0.20, np.abs(turn / 0.40 - n - 0.5) * 0.40)
    luck = (n * 0.618 + (x > 0) * 0.31) % 1
    k.add(np.maximum(np.maximum(np.abs(side - 0.17) - 0.17, np.abs(z - 0.02) - 0.16 - 0.03 * luck), -0.3 - y) + gap + 0.018 * noise(p, 0.13), rock(k, 0x3A3430, 0x8A8074, 0.2) * (0.8 + 0.35 * luck)[:, None], 0.01)
    k.add(np.maximum(np.abs(x) - 2.0, np.maximum(np.abs(y - 6.1 - 0.05 * noise(p, 0.4)) - 0.13, np.abs(z - 0.08) - 0.16)) + 0.02 * noise(p, 0.12), rock(k, 0x3A3430, 0x82786C, 0.2), 0.02)
    grime(k)


def tun(k):
    """누운 큰 술통. 지름 2.2, 벽에서 1.7 나온다. 받침 다리까지 있고 +z를 본다."""
    p = k.p
    x, y, z = p.T
    q = p - v(0, 1.42, 0)
    r, a = np.hypot(q[:, 0], q[:, 1]), np.arctan2(q[:, 1], q[:, 0])
    belly = 0.98 + 0.12 * (1 - ((z - 0.85) / 0.85) ** 2)
    planks(k, np.maximum(r - belly, np.abs(z - 0.85) - 0.82), a, math.tau / 20, 2, (0x20140B, 0x6A4A2C, 0.06))
    k.cut(np.maximum(r - 0.88, 1.58 - z), 0x1A110A)
    planks(k, np.maximum(r - 0.89, np.abs(z - 1.50) - 0.08), x, 0.26, 1, (0x24170D, 0x745232, 0.06))
    for h in (0.10, 0.42, 1.28, 1.60):
        hoop = 0.985 + 0.12 * (1 - ((h - 0.85) / 0.85) ** 2)
        k.add(np.maximum(np.abs(r - hoop - 0.006) - 0.016, np.abs(z - h) - 0.045), k.mix(0x17120F, 0x553C2A, 0.08), 0.006)
    k.add(np.maximum(np.maximum(np.abs(q[:, 1] - 0.02) - 0.10, np.abs(x) - 0.88), np.abs(z - 1.60) - 0.05), k.mix(*OAK), 0.01)
    k.add(tube(p, [(0, 0.78, 1.55), (0, 0.78, 1.82)], [0.05, 0.035]), k.mix(*BRASS), 0.01)
    k.add(tube(p, [(0, 0.78, 1.75), (0, 0.66, 1.80)], [0.032, 0.028]), k.mix(*BRASS), 0.01)
    k.add(tube(p, [(-0.08, 0.86, 1.72), (0.08, 0.86, 1.72)], [0.02, 0.02]), k.mix(*BRASS), 0.01)
    for s in (0.32, 1.38):
        k.add(np.maximum(box(p, (0, 0.26, s), (0.98, 0.28, 0.11), 0.02), 1.06 - r), k.mix(*OAK), 0.01)
    # 새어 흐른 자국
    k.paint(0.6 * (z > 1.4) * smooth(0.16, 0.03, np.abs(x + 0.02 * np.sin(y * 9)) ) * smooth(0.9, 0.5, y), 0x120A08)


# ---- 한결의 홀

def rib(p):
    """안쪽 반폭 5, 어깨 높이 5.5, 꼭대기 10인 홍예까지의 거리와, 홍예를 따라간 길이."""
    x, y = np.abs(p[:, 0]), p[:, 1]
    up = y > 5.5
    q = np.where(up, np.hypot(x - 0.475, y - 5.5) - 4.525, x - 5.0)
    return q, np.where(up, 5.5 + np.arctan2(y - 5.5, x - 0.475) * 4.525, y)


def shop_rib(k):
    """좁아지는 홀의 홍예 하나. 폭은 늘이거나 줄여 쓴다. 반폭 5, 꼭대기 10이고 원점은 바닥 가운데다."""
    p = k.p
    x, y, z = p.T
    q, long = rib(p)
    n = np.floor(long / 0.74)
    joint = 0.026 * smooth(0.335, 0.365, np.abs(long / 0.74 - n - 0.5) * 0.74)
    stone = rock(k, 0x2C3036, 0x868C92, 0.25) * (0.80 + 0.40 * ((n * 0.618) % 1))[:, None]
    rough = 0.016 * noise(p, 0.16) + 0.05 * smooth(0.6, 0.9, noise(p, 0.6))
    section = np.minimum(np.hypot(q - 0.02, z) - 0.24, np.maximum(np.abs(q - 0.34) - 0.30, np.abs(z) - 0.40))
    for s in (-1, 1):
        section = np.minimum(section, np.hypot(q - 0.14, np.abs(z) - 0.33) - 0.125)
    k.add(np.maximum(section + joint + rough, -0.3 - y), stone, 0.01)
    for low, high, wide in ((-0.3, 0.85, 0.20), (0.85, 1.02, 0.12), (5.05, 5.22, 0.10), (5.22, 5.62, 0.19)):
        k.add(np.maximum(np.maximum(np.abs(q - 0.20) - 0.34 - wide, np.abs(z) - 0.40 - wide), np.maximum(low - y, y - high)) + rough * 0.7 - 0.01, stone * 1.05, 0.02)
    # 꼭대기를 문 놋쇠 이맛돌
    k.add(np.maximum(np.hypot(x, y - 9.86) - 0.42 - 0.05 * np.clip(np.cos(np.arctan2(x, y - 9.86) * 12) * 2, -1, 1), np.abs(z) - 0.46) * 0.9, k.mix(0x2E2212, 0x7E6234, 0.12), 0.01)
    moss(k, 0.35, 0.0, 1.0)


def shop_web(k):
    """홍예와 홍예 사이의 벽과 천장 한 겹. 깊이는 1.3이고, 풀무의 주름처럼 겹겹이 좁혀 세운다."""
    p = k.p
    x, y, z = p.T
    q, long = rib(p)
    row = np.floor(long / 0.56)
    beat = z / 0.92 + 0.5 * (row % 2)
    n = np.floor(beat)
    joint = np.minimum((0.5 - np.abs(beat - n - 0.5)) * 0.92, (0.5 - np.abs(long / 0.56 - row - 0.5)) * 0.56)
    luck = (row * 0.37 + n * 0.618 + (x > 0) * 0.29) % 1
    stone = rock(k, 0x23272D, 0x6E747A, 0.3) * (0.68 + 0.55 * luck)[:, None]
    proud = 0.045 * ((luck * 7.3) % 1)
    face = 0.30 - q + 0.035 * smooth(0.035, 0.0, joint) - proud + 0.018 * noise(p, 0.17) + 0.10 * smooth(0.75, 0.95, noise(p, 0.8))
    k.d = np.maximum(np.maximum(face, q - 1.0), np.maximum(np.abs(z) - 0.68, -0.3 - y)).astype(np.float32)
    k.c = np.clip(stone * (1 - 0.6 * smooth(0.03, 0.0, joint))[:, None], 0, 1).astype(np.float32)
    # 틈으로 배어 흐른 물때
    k.paint(0.45 * smooth(0.25, 0.7, noise(p * v(1, 0.12, 1), 0.32)) * (y < 6.5), 0x15191A)


def price_dial(k):
    """값을 재는 문자판. 반지름 2.1, +z를 본다. 오른쪽 반 바퀴를 위에서 아래로 내려갈수록 금이 두꺼워진다."""
    p = k.p
    x, y, z = p.T
    r, a = np.hypot(x, y), np.arctan2(x, y)
    fall = a / math.pi
    k.add(np.maximum(r - 1.90, np.abs(z - 0.08) - 0.10), k.mix(0x141A20, 0x36424C, 0.35), 0.01)
    iron = k.mix(*IRON)
    k.add(np.maximum(np.maximum(np.abs(r - 1.98) - 0.14, np.abs(z - 0.13) - 0.19) - 0.02, -np.ones(len(p)) * 9) + 0.010 * noise(p, 0.12), rock(k, 0x2A2D32, 0x7A7F84, 0.2), 0.02)
    for i in range(12):
        t = math.tau * i / 12
        k.add(ball(p, (2.0 * math.sin(t), 2.0 * math.cos(t), 0.34), (0.17, 0.17, 0.12)), k.mix(*BRASS), 0.01)
    # 값의 띠. 여섯 토막이 아래로 갈수록 두껍고 밝다.
    step = np.clip(np.floor(fall * 6), 0, 5)
    gap = np.abs(fall * 6 - np.floor(fall * 6) - 0.5)
    wide = 0.09 + 0.075 * step
    band = np.maximum(np.maximum(np.abs(r - 1.70 + wide / 2) - wide / 2, (gap - 0.46) * 0.5), np.maximum(np.abs(z - 0.185) - 0.035, -a * r + 0.02))
    t = (step / 5)[:, None]
    k.add(band * 0.8, (rgb(0x54422A) * (1 - t) + rgb(0xE8B04A) * t) * (1 + 0.2 * noise(p, 0.1))[:, None], 0.004)
    # 바닥의 멈춤쇠. 바늘이 여기 닿으면 덧문이 닫힌다.
    k.add(np.maximum(polygon(x, y, [(-0.20, -1.78), (-0.02, -1.30), (0.02, -1.30), (0.16, -1.78)]), np.abs(z - 0.22) - 0.10), k.mix(0x3A100C, 0x8A2E20, 0.1), 0.01)
    # 왼쪽 반에는 기우는 달을 박았다.
    for i in range(7):
        t = -math.pi * (i + 0.5) / 7
        k.add(np.maximum(np.hypot(x - 1.50 * math.sin(t), y - 1.50 * math.cos(t)) - 0.10, np.abs(z - 0.18) - 0.03), k.mix(0x6A7078, 0xB4BAC0, 0.1) * (0.35 + 0.65 * abs(i - 3) / 3), 0.004)
    # 깎인 몫이 뜨는 창. 수는 게임이 적는다.
    k.add(np.maximum(box(p, (-0.86, 0.0, 0.19), (0.56, 0.34, 0.06), 0.03), -box(p, (-0.86, 0.0, 0.26), (0.48, 0.26, 0.05), 0.01)), k.mix(*BRASS) * 0.8, 0.004)
    k.paint(box(p, (-0.86, 0.0, 0.20), (0.48, 0.26, 0.08)) < 0, 0x0C0E11)
    k.paint(0.5 * (z > 0.1) * smooth(0.010, 0.004, np.abs(np.abs(r - 1.22) - 0.03)), 0xA98444)
    k.add(np.maximum(r - 0.17, np.abs(z - 0.24) - 0.12), k.mix(*BRASS), 0.01)
    k.paint(0.45 * smooth(0.25, 0.7, noise(p, 0.22)) * (r > 1.8), 0x35584C)
    k.paint(0.4 * smooth(0.2, 0.8, noise(p * v(1, 0.15, 1), 0.2)) * (r < 1.9), 0x0C0F12)


def price_hand(k):
    """값의 바늘. 원점에서 돌고 +y로 1.62까지 뻗는다. 끝이 창처럼 날카롭고 뒤에 추가 달렸다."""
    p = k.p
    x, y, z = p.T
    pale = k.mix(0x9A8E76, 0xF0E6CC, 0.12)
    lace = np.minimum(polygon(x, y, [(-0.05, -0.1), (-0.035, 1.0), (-0.12, 1.12), (0.0, 1.62), (0.12, 1.12), (0.035, 1.0), (0.05, -0.1)]), np.abs(np.hypot(x, y - 0.72) - 0.13) - 0.03)
    k.add(np.maximum(lace, np.abs(z) - 0.035) * 0.9, pale, 0.006)
    k.add(np.maximum(np.minimum(np.hypot(x, y + 0.30) - 0.11, np.maximum(np.abs(x) - 0.045, np.abs(y + 0.15) - 0.15)), np.abs(z) - 0.045), pale * 0.8, 0.006)
    k.add(ball(p, (0, 0, 0.04), (0.26, 0.26, 0.16)), k.mix(*BRASS), 0.01)


def dial_leaf(k):
    """문자판의 덧문 한 짝. 경첩이 원점이고 +x로 2.12를 뻗는 반원이다. 닫으면 +z가 앞이다."""
    p = k.p
    x, y, z = p.T
    half = np.maximum(np.hypot(x - 2.14, y) - 2.12, x - 2.13)
    bump = 0.030 * smooth(0.03, 0.0, np.abs((x / 0.42) % 1 - 0.5) * 0.42)
    k.add(np.maximum(half, np.abs(z) - 0.05) + 0.006 * noise(p, 0.07) + bump * 0.5, k.mix(0x191B1F, 0x4A4C50, 0.2), 0.01)
    k.paint(0.65 * smooth(0.15, 0.7, noise(p, 0.3) + 0.3 * noise(p, 0.06)), k.mix(0x2A140C, 0x6A3A22, 0.07))
    for h in (-1.15, 0.0, 1.15):
        reach = 2.12 - math.sqrt(2.12**2 - h**2)
        k.add(np.maximum(np.maximum(np.abs(y - h) - 0.075, reach + 0.02 - x), np.maximum(x - 2.12, np.abs(z) - 0.085)), k.mix(*IRON), 0.008)
        for i in range(4):
            for s in (-1, 1):
                k.add(ball(p, (reach + 0.25 + i * (1.75 - reach) / 3, h, s * 0.09), (0.09, 0.09, 0.05)), k.mix(*IRON) * 1.6, 0.006)
    k.add(np.maximum(np.abs(np.hypot(x - 2.14, y) - 2.06) - 0.06, np.maximum(np.abs(z) - 0.075, x - 2.13)), k.mix(*IRON), 0.008)


def key_post(k):
    """바늘을 잡는 태엽 기둥. 높이 1.3. 양옆의 축에 열쇠를 하나씩 꽂는다."""
    p = k.p
    x, y, z = p.T
    r, a = np.hypot(x, z), np.arctan2(z, x)
    iron, brass = k.mix(*IRON), k.mix(*BRASS)
    k.add(lathe(p, [(0.62, 0.0), (0.62, 0.12), (0.48, 0.20), (0.36, 0.34), (0.30, 0.42), (0.30, 0.92), (0.36, 1.00), (0.36, 1.12), (0.2, 1.22), (0.1, 1.24)]) + 0.012 * np.cos(a * 12) * (np.abs(y - 0.67) < 0.24), iron, 0.01)
    # 몸통에 감긴 태엽이 틈으로 보인다.
    k.add(np.maximum(np.abs(r - 0.31) - 0.03, np.maximum(np.abs(y - 0.67) - 0.19, 0.5 * np.abs((y * 16) % 1 - 0.5) / 16 - 0.007)), k.mix(0x5A4420, 0xD0A050, 0.1), 0.004)
    for h, wide, teeth in ((1.06, 0.44, 18), (0.24, 0.55, 22)):
        k.add(np.maximum(np.maximum(r - wide - 0.03 * np.clip(np.cos(a * teeth) * 2, -1, 1), 0.2 - r), np.abs(y - h) - 0.035) * 0.8, brass, 0.004)
    for s in (-1, 1):
        k.add(tube(p, [(0, 0.67, 0), (s * 0.62, 0.67, 0)], [0.10, 0.085]), brass, 0.02)
        k.add(np.maximum(np.maximum(np.hypot(y - 0.67, z) - 0.13, 0.055 - np.hypot(y - 0.67, z)), np.abs(np.abs(x) - 0.60) - 0.05), iron, 0.01)
    k.add(ball(p, (0, 1.30, 0), 0.17), brass, 0.02)
    k.paint(0.5 * smooth(0.25, 0.7, noise(p, 0.14)) * (y < 0.4), 0x35584C)


def key_ring(k):
    """바닥에 박은 놋쇠 고리. 안쪽에 서면 열쇠를 잡는다. 바깥 반지름 2.3."""
    p = k.p
    x, y, z = p.T
    r, a = np.hypot(x, z), np.arctan2(z, x)
    brass = k.mix(0x4A3416, 0xB8904A, 0.12)
    flat = np.abs(y) - 0.022 - 0.004 * noise(p, 0.1)
    teeth = 0.06 * np.clip(np.cos(a * 48) * 2, -1, 1)
    k.add(np.maximum(np.maximum(r - 2.24 - teeth, 2.02 - r), flat) * 0.8, brass, 0.004)
    k.add(np.maximum(np.maximum(np.abs(r - 1.86) - 0.02, flat), -np.ones(len(p)) * 9), brass, 0.003)
    # 앞뒤로 도는 두 화살. 서쪽은 재촉하고 동쪽은 되돌린다.
    for s in (-1, 1):
        q = np.stack([x * s, z], 1)
        t = np.arctan2(q[:, 1], q[:, 0])
        band = np.maximum(np.abs(np.hypot(*q.T) - 1.45) - 0.05, np.abs(t) - 0.55)
        tip = polygon(q[:, 0], q[:, 1], [(1.45 * math.cos(0.55) - 0.17, 1.45 * math.sin(0.55) - 0.08), (1.45 * math.cos(0.55) + 0.17, 1.45 * math.sin(0.55) + 0.06), (1.45 * math.cos(0.78), 1.45 * math.sin(0.78))])
        k.add(np.maximum(np.minimum(band, tip), flat) * 0.9, brass, 0.003)
    k.paint(0.4 * smooth(0.25, 0.8, noise(p, 0.18)), 0x35584C)


def bob(k):
    """한결의 지팡이에 매단 진자. 원점에 매달리고 길이는 1.05다."""
    p = k.p
    x, y, z = p.T
    k.add(tube(p, [(0, 0, 0), (0, -0.86, 0)], [0.013, 0.013]), k.mix(*IRON), 0.004)
    k.add(ball(p, (0, -0.86, 0), (0.42, 0.42, 0.13)), k.mix(0x6A4A1C, 0xD8A850, 0.08), 0.01)
    k.add(ring(p, (0, -0.86, 0), (0, 0, 1), 0.20, 0.016), k.mix(*IRON), 0.004)
    k.add(tube(p, [(0, -1.05, 0), (0, -1.14, 0)], [0.020, 0.008]), k.mix(*IRON), 0.006)


# ---- 한결

def hangyeol(k, hump):
    """한결. 단추를 끝까지 채운 긴 외투에 높은 군모를 쓰고, 멎은 시계의 속을 등에 졌다. 지팡이의 진자는 게임이 흔든다."""
    p = k.p
    x, y, z = p.T
    a = np.arctan2(z, x)
    cloth, trim = k.mix(0x0C1119, 0x2C384A, 0.16), k.mix(*BRASS)
    iron = k.mix(*IRON)
    pressed = 0.004 * np.sin(x * 190) * np.sin(y * 190) + 0.005 * noise(p, 0.05)

    # 어깨가 각진 반코트. 앞을 두 줄 단추로 여몄다.
    low = -0.46 - 0.22 * smooth(-0.2, 0.5, z)
    coat = np.maximum(hump - 0.085 + 0.018 * np.abs(np.sin(a * 6)) * smooth(0.3, -0.3, y), low - y + 0.012 * np.sin(a * 19))
    k.add(coat + pressed, cloth, 0.02)
    k.paint(0.9 * smooth(0.030, 0.018, np.abs(y - low - 0.05)) * (hump < 0.13) * (hump > 0.05), trim)
    front = v(0, -0.06, -0.52)
    for s in (-1, 1):
        for i in range(4):
            at = (s * (0.15 + 0.02 * i), 0.10 - 0.15 * i, -0.545 + 0.02 * abs(i - 1.5))
            k.add(ball(p, at, (0.085, 0.085, 0.06)), k.mix(0x7A5A24, 0xE0B45C, 0.05), 0.008)
        # 견장 대신 얹은 톱니바퀴
        q = p - v(s * 0.60, 0.36, 0.06)
        flat = q @ v(s * 0.45, 0.89, 0.0)
        side = np.linalg.norm(q - flat[:, None] * v(s * 0.45, 0.89, 0.0), axis=1)
        spin = np.arctan2(q[:, 2], q[:, 0])
        k.add(np.maximum(np.maximum(side - 0.24 - 0.028 * np.clip(np.cos(spin * 13) * 2, -1, 1), 0.10 - side), np.abs(flat) - 0.030) * 0.8, trim, 0.006)
        for i in range(5):
            t = -0.9 + 0.45 * i
            root = v(s * 0.60 + 0.20 * s * math.cos(t), 0.28, 0.06 + 0.22 * math.sin(t))
            k.add(tube(p, [root, root + v(s * 0.05, -0.17, 0)], [0.018, 0.012]), trim, 0.006)
    # 턱까지 세운 깃
    collar = np.hypot(x, (z + 0.26) * 0.92)
    k.add(np.maximum(np.abs(collar - 0.40 - 0.10 * (y - 0.1)) - 0.035, np.maximum(y - 0.34 - 0.10 * smooth(-0.4, 0.2, z), 0.02 - y)) * 0.85, cloth * 1.15, 0.02)
    k.paint(0.9 * smooth(0.03, 0.015, np.abs(y - 0.31 - 0.10 * smooth(-0.4, 0.2, z))) * (np.abs(collar - 0.43) < 0.08), trim)

    # 가슴에서 허리로 늘인 시곗줄과 배에 건 큰 회중시계
    chain = tube(p, [(-0.30, 0.02, -0.60), (-0.16, -0.16, -0.68), (0.10, -0.22, -0.70), (0.30, -0.06, -0.62)], [0.018] * 4)
    k.add(chain + 0.007 * np.sin((x + y) * 120), trim, 0.004)
    q = p - v(0.34, -0.52, -0.70)
    wide, turn = np.hypot(q[:, 0], q[:, 1]), np.arctan2(q[:, 0], q[:, 1])
    k.add(np.maximum(wide - 0.20, np.abs(q[:, 2]) - 0.055) - 0.012, k.mix(0x7A5A24, 0xE0B45C, 0.06), 0.008)
    face = (wide < 0.165) * (q[:, 2] < 0)
    k.paint(face, 0xD8D0B8)
    k.paint(face * (np.abs((turn / math.tau * 12 + 0.5) % 1 - 0.5) < 0.07) * (np.abs(wide - 0.135) < 0.02), 0x14110E)
    for t, far, thick in ((0.0, 0.12, 0.011), (-0.52, 0.08, 0.014)):
        k.paint(face * (np.hypot(q[:, 0] - math.sin(t) * np.clip(q[:, 0] * math.sin(t) + q[:, 1] * math.cos(t), 0, far), q[:, 1] - math.cos(t) * np.clip(q[:, 0] * math.sin(t) + q[:, 1] * math.cos(t), 0, far)) < thick), 0x14110E)
    k.add(tube(p, [(0.34, -0.30, -0.69), (0.36, -0.10, -0.63)], [0.022, 0.014]), trim, 0.006)

    # 한쪽 눈에 낀 세 겹 확대경
    for far, r in ((0.0, 0.125), (0.075, 0.105), (0.14, 0.085)):
        k.add(ring(p, (0.172, 0.552, -0.715 - far), (0.18, 0, 1), r, 0.020), k.mix(0x6A4A1C, 0xD8A850, 0.05), 0.004)
    k.add(tube(p, [(0.27, 0.57, -0.70), (0.39, 0.60, -0.36), (0.40, 0.62, -0.10)], [0.014, 0.014, 0.014]), iron, 0.004)

    # 높고 곧은 군모. 챙은 짧고, 멎은 시곗바늘 둘을 깃처럼 꽂았다.
    lean = math.radians(6)
    h = p - v(0, 0.80, -0.22)
    hy, hz = h[:, 1] * math.cos(lean) + h[:, 2] * math.sin(lean), h[:, 2] * math.cos(lean) - h[:, 1] * math.sin(lean)
    r, t = np.hypot(h[:, 0], hz), np.arctan2(hz, h[:, 0])
    k.add(np.maximum(r - 0.385 - 0.035 * hy, np.maximum(-0.06 - hy, hy - 0.62 - 0.03 * np.sin(t))) * 0.9 + pressed, k.mix(0x10141C, 0x303B4C, 0.14), 0.01)
    k.add(np.maximum(np.abs(hy + 0.03 + 0.10 * np.maximum(-hz, 0) * (hz < 0)) - 0.022, np.maximum(r - 0.60, hz + 0.12)) * 0.8, k.mix(0x0C0C0E, 0x2C2A2C, 0.1), 0.01)
    for at, wide in ((0.02, 0.045), (0.57, 0.030)):
        k.add(np.maximum(np.abs(r - 0.395 - 0.035 * hy) - 0.016, np.abs(hy - at - 0.03 * np.sin(t) * (at > 0.5)) - wide), trim, 0.004)
    hat = np.stack([h[:, 0], hy, hz], 1)
    badge, spin = np.hypot(hat[:, 0], hat[:, 1] - 0.27), np.arctan2(hat[:, 1] - 0.27, hat[:, 0])
    k.add(np.maximum(np.maximum(badge - 0.135 - 0.020 * np.clip(np.cos(spin * 12) * 2, -1, 1), 0.055 - badge), np.maximum(np.abs(hz + 0.405) - 0.035, hz)) * 0.8, k.mix(0x7A5A24, 0xE0B45C, 0.05), 0.004)
    for tip, wide in (((-0.52, 1.02, 0.02), 0.030), ((-0.62, 0.66, 0.06), 0.036)):
        root = v(-0.36, 0.10, -0.10)
        way = v(*tip) - root
        k.add(tube(hat, [root, root + way * 0.72, root + way * 0.80, v(*tip)], [0.014, wide * 0.6, wide * 1.3, 0.004]), k.mix(0x9A8E76, 0xE8DCC0, 0.05), 0.005)

    # 등에 진 시계의 속. 무쇠 틀에 큰 톱니바퀴와 추 둘이 달렸다.
    for s in (-1, 1):
        k.add(tube(p, [(s * 0.50, -0.80, 0.92), (s * 0.50, 1.02, 0.90)], [0.045, 0.045]), iron, 0.01)
        k.add(tube(p, [(s * 0.50, 0.70, 0.88), (s * 0.48, 0.60, 0.30), (s * 0.46, 0.34, -0.26)], [0.035, 0.045, 0.040]), k.mix(0x20140C, 0x5A3C24, 0.05), 0.01)
        k.add(tube(p, [(s * 0.30, 0.10, 1.10), (s * 0.30, -0.30 - 0.16 * s, 1.10)], [0.010, 0.010]), iron, 0.004)
        k.add(np.maximum(np.hypot(x - s * 0.30, z - 1.10) - 0.085, np.abs(y + 0.48 + 0.16 * s) - 0.18) - 0.01, trim, 0.006)
        k.add(ball(p, (s * 0.50, 1.08, 0.90), 0.14), trim, 0.01)
    for h_ in (-0.70, 0.10, 0.98):
        k.add(tube(p, [(-0.5, h_, 0.92), (0.5, h_, 0.92)], [0.035, 0.035]), iron, 0.01)
    for cx, cy, cz, wide, teeth in ((-0.06, 0.78, 1.02, 0.50, 20), (0.34, 0.24, 1.02, 0.24, 12)):
        r, t = np.hypot(x - cx, y - cy), np.arctan2(y - cy, x - cx)
        k.add(np.maximum(np.maximum(r - wide - 0.045 * np.clip(np.cos(t * teeth) * 2, -1, 1), 0.74 * wide - r), np.abs(z - cz) - 0.045) * 0.8, trim, 0.004)
        for i in range(5):
            b = math.tau * i / 5 + 0.3
            k.add(tube(p, [(cx, cy, cz), (cx + wide * 0.8 * math.cos(b), cy + wide * 0.8 * math.sin(b), cz)], [0.045, 0.030]), trim, 0.008)
        k.add(ball(p, (cx, cy, cz + 0.03), (0.15, 0.15, 0.14)), iron, 0.01)
    # 허리에 찬 장부
    k.add(box(p, (-0.56, -0.48, -0.46), (0.13, 0.17, 0.06), 0.015), k.mix(0x2A0E0C, 0x6A2A22, 0.07), 0.01)
    k.add(box(p, (-0.56, -0.48, -0.46), (0.115, 0.175, 0.045), 0.005), 0xB8AC8C, 0.004)
    # 진자를 매다는 고리
    k.add(ring(p, (1.07, 0.92, -0.54), (0, 0, 1), 0.045, 0.012), iron, 0.004)


hangyeol.eyes = 0xFFE0A0
hangyeol.tones = ((0x0A0E15, 0x262F3E, 0.2), (0x141318, 0x48464C, 0.08), (0x6A6864, 0xB4AEA4, 0.05))


PARTS = [
    ("CaskStand", cask_stand, (-1.0, -0.6, -0.8), (1.0, 0.5, 0.8), 0.014, 7000),
    ("RootStand", root_stand, (-1.1, -0.62, -0.85), (1.1, 0.5, 0.85), 0.014, 7000),
    ("GearStand", gear_stand, (-1.0, -0.6, -1.0), (1.0, 0.5, 1.0), 0.013, 7000),
    ("SlateTag", slate_tag, (-1.1, -2.2, -0.25), (1.1, 0.85, 0.25), 0.012, 3500),
    ("FlipTag", flip_tag, (-1.1, -2.2, -0.25), (1.1, 0.95, 0.25), 0.012, 4000),
    ("CellarFloor", cellar_floor, (-0.45, -0.25, -8.45), (20.45, 0.12, 7.75), 0.034, 44000),
    ("ClockFloor", clock_floor, (-0.15, -0.25, -7.55), (20.15, 0.12, 7.65), 0.034, 40000),
    ("DicePit", dice_pit, (-2.85, -0.75, -2.85), (2.85, 0.25, 2.85), 0.024, 22000),
    ("HaggleDie", haggle_die, (-0.9, -0.9, -0.9), (0.9, 0.9, 0.9), 0.016, 6000),
    ("CellarPier", cellar_pier, (-1.6, -0.45, -1.6), (1.6, 6.35, 1.6), 0.032, 14000),
    ("Tun", tun, (-1.3, -0.15, -0.1), (1.3, 2.75, 2.0), 0.022, 12000),
    ("ShopRib", shop_rib, (-6.0, -0.45, -0.75), (6.0, 11.0, 0.75), 0.045, 12000),
    ("ShopWeb", shop_web, (-6.4, -0.45, -0.85), (6.4, 11.4, 0.85), 0.045, 12000),
    ("CellarWall", cellar_wall, (-2.2, -0.45, -0.7), (2.2, 10.2, 0.5), 0.040, 11000),
    ("CellarNiche", cellar_niche, (-2.2, -0.45, -0.95), (2.2, 10.2, 0.5), 0.040, 12000),
    ("PriceDial", price_dial, (-2.4, -2.4, -0.2), (2.4, 2.4, 0.6), 0.020, 22000),
    ("PriceHand", price_hand, (-0.4, -0.8, -0.2), (0.4, 1.8, 0.25), 0.010, 2500),
    ("DialLeaf", dial_leaf, (-0.2, -2.35, -0.25), (2.35, 2.35, 0.25), 0.018, 8000),
    ("KeyPost", key_post, (-0.9, -0.12, -0.8), (0.9, 1.5, 0.8), 0.012, 9000),
    ("KeyRing", key_ring, (-2.5, -0.12, -2.5), (2.5, 0.12, 2.5), 0.016, 12000),
    ("Bob", bob, (-0.35, -1.25, -0.15), (0.35, 0.1, 0.15), 0.008, 1500),
    ("Hangyeol", lambda k: mole(k, hangyeol), (-1.4, -1.32, -1.4), (1.45, 1.95, 1.4), 0.0115, 40000),
]

if __name__ == "__main__":
    out, *view = sys.argv[sys.argv.index("--") + 1:]
    only = os.environ.get("ONLY", "").split()
    for name, shape, *size in PARTS:
        if not only or name in only:
            sculpt(name, shape, *size)
            if name == "Hangyeol":
                fur(made[-1], False, 0x1C1B20, 0x8C8880)
    export(out)
    if view:
        picture(view[0], {o.name: (i * float(os.environ.get("GAP", 3.4)), 0) for i, o in enumerate(made)}, (0.35, 2.2))
