"""층마다의 가게를 이루는 기물. 상과 값표, 모리의 지하실, 한결의 홀, 서리의 온실, 그믐의 방, 마루의 보관소, 그리고 그 주인들.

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


# ---- 서리의 온실

FROST = (0x5E7486, 0xC8DAE4, 0.10)


def rime(k, amount, size=0.22):
    """모서리와 틈에 앉은 서리."""
    p = k.p
    k.paint(amount * smooth(0.10, 0.60, noise(p, size) + 0.45 * noise(p, size * 0.24)), k.mix(*FROST))


def shard(p, foot, tip, wide):
    """foot에서 tip으로 선 여섯모 수정 하나."""
    foot, tip = v(*foot), v(*tip)
    way = tip - foot
    long = np.linalg.norm(way)
    way = way / long
    q = p - foot
    h = q @ way
    side = np.cross(way, v(0.31, 0.2, 0.93))
    side = side / np.linalg.norm(side)
    a, b = q @ side, q @ np.cross(way, side)
    flat = np.max(np.stack([np.abs(a * math.cos(t) + b * math.sin(t)) for t in (0, math.pi / 3, 2 * math.pi / 3)]), 0)
    return np.maximum(np.maximum(flat - wide, (flat - wide) * 0.9 + (h - long + wide * 1.5) * 0.55), -h) * 0.9


def crystals(k, all_, tones=(0x2E5C78, 0xB4E4F4, 0.10)):
    for foot, tip, wide in all_:
        k.add(shard(k.p, foot, tip, wide), k.mix(*tones), 0.006)


def frost_stand(k):
    """서리의 상. 부러진 홈기둥에 금 간 거울돌을 얹었고 밑동에 수정이 돋았다."""
    p = k.p
    x, y, z = p.T
    r, a = np.hypot(x, z), np.arctan2(z, x)
    marble = rock(k, 0x39434E, 0xA6B2BC, 0.20)
    k.add(lathe(p, [(0.56, -0.5), (0.56, -0.40), (0.47, -0.36), (0.50, -0.29), (0.36, -0.24), (0.33, 0.08), (0.50, 0.17), (0.54, 0.22)]) + 0.020 * np.abs(np.cos(a * 9)) * (y > -0.25) * (y < 0.08) + 0.012 * noise(p, 0.09), marble, 0.01)
    edge = polygon(x, z, [(-0.84, -0.44), (-0.50, -0.62), (0.62, -0.60), (0.85, -0.20), (0.78, 0.50), (0.30, 0.63), (-0.62, 0.60), (-0.86, 0.22)])
    crack = np.minimum(np.abs(x * 0.6 - z * 0.8 + 0.12 + 0.05 * noise(p, 0.15)), np.abs(x * 0.9 + z * 0.4 - 0.30 + 0.05 * noise(p, 0.12)))
    k.add(np.maximum(edge + 0.02 * noise(p, 0.12), np.abs(y - 0.285) - 0.065) + 0.020 * smooth(0.02, 0.0, crack), k.mix(0x101A24, 0x3C5468, 0.3), 0.01)
    k.paint(0.8 * (y > 0.32) * smooth(0.020, 0.006, crack), 0xA8C4D2)
    k.paint(0.9 * (y > 0.2) * smooth(-0.10, -0.02, edge + 0.05 * noise(p, 0.10)), k.mix(*FROST))
    crystals(k, [((-0.44, -0.5, 0.34), (-0.72, 0.10, 0.52), 0.075), ((-0.50, -0.5, 0.22), (-0.86, -0.10, 0.24), 0.060), ((-0.34, -0.5, 0.44), (-0.40, -0.02, 0.66), 0.055), ((0.46, -0.5, 0.28), (0.74, -0.06, 0.44), 0.065), ((0.50, -0.5, -0.2), (0.80, -0.16, -0.30), 0.050)])
    rime(k, 0.35)


def frost_tag(k):
    """서리의 값표. 은테를 두른 검은 거울 조각에 값이 김 서린 글씨로 뜬다."""
    p = k.p
    x, y, z = p.T
    post(k, (0x2A323A, 0x8C9AA6, 0.10))
    edge = np.hypot(x / 0.96, y / 0.47) - 1
    d = edge * 0.47
    silver = k.mix(0x46525C, 0xB8C6D0, 0.10)
    k.add(np.maximum(np.maximum(np.abs(d) - 0.055, np.abs(z) - 0.055) + 0.010 * np.cos(np.arctan2(y, x) * 26), -9 * np.ones(len(p))) * 0.8, silver, 0.008)
    k.add(np.maximum(d, np.abs(z) - 0.020) * 0.8, k.mix(0x0A1016, 0x1E2C38, 0.25), 0.004)
    k.paint(0.8 * (z > 0) * smooth(-0.10, -0.03, d + 0.03 * noise(p, 0.07)) * (d < -0.05), k.mix(*FROST))
    crystals(k, [((-0.10, 0.44, 0), (-0.30, 0.78, 0.02), 0.045), ((0.0, 0.44, 0), (0.0, 0.84, 0.02), 0.055), ((0.10, 0.44, 0), (0.28, 0.72, 0.02), 0.040)])


def ring_floor(k):
    """얼어붙은 못을 두른 바닥. 카메라 쪽은 곧게 잘랐다. 자리는 sim/src/shop.rs의 `ring`과 같다. 못과 방의 가운데는 (10, 4.2)다."""
    p = k.p
    x, y, z = p[:, 0] - 10.0, p[:, 1], p[:, 2] - 4.2
    r, a = np.hypot(x, z), np.arctan2(-z, x)
    a = np.where(a < -math.pi / 2, a + math.tau, a)
    # 줄눈이 못을 따라 돌게 편 자리에서 판석을 깐다.
    k.p = np.stack([a * 7.0, y, r], 1).astype(np.float32)
    flags(k, [(-9.0, 4.5), (31.0, 4.5), (31.0, 10.05), (-9.0, 10.05)], 23, (0x28323C, 0x78868F), (0.75, 1.15), (0.9, 1.9))
    k.d = k.d * 0.6
    k.p = p
    marble = rock(k, 0x3A4652, 0x9CAAB4, 0.22)
    # 못의 테두리
    beat = (a / math.pi * 13) % 1
    joint = 0.022 * smooth(0.035, 0.0, np.minimum(beat, 1 - beat))
    lip = np.maximum(np.maximum(4.34 - r, r - 4.78), np.maximum(y - 0.045, -0.36 - y))
    k.add(lip + joint + 0.012 * noise(p, 0.12), marble * (0.82 + 0.36 * ((np.floor(a / math.pi * 13) * 0.618) % 1))[:, None], 0.01)
    # 검은 얼음. 금이 간 자리는 희고, 가장자리로 갈수록 서리가 덮인다.
    warp = 0.30 * noise(p, 1.1) + 0.10 * noise(p, 0.35)
    cracks = np.full(len(p), 9.0, np.float32)
    for t, off in ((0.35, 0.9), (1.25, -0.8), (2.2, 0.5), (2.75, -1.7), (0.85, 2.4), (1.75, 1.6)):
        cracks = np.minimum(cracks, np.abs(x * math.cos(t) + z * math.sin(t) - off + warp))
    ice = np.maximum(np.maximum(r - 4.40, y + 0.12 + 0.006 * noise(p, 0.5)), -0.36 - y)
    k.add(ice + 0.012 * smooth(0.03, 0.0, cracks), k.mix(0x07131C, 0x1E4256, 0.9), 0.004)
    on = (r < 4.36) & (y < -0.06)
    k.paint(0.75 * on * smooth(0.040, 0.008, cracks), 0x9CC4D4)
    k.paint(0.30 * on * smooth(0.22, 0.04, cracks), 0x4C7C92)
    k.paint(0.85 * on * smooth(3.5, 4.35, r + 0.4 * noise(p, 0.5)), k.mix(*FROST))
    # 벽 밑의 단. 동쪽에는 거울이 구르는 두 줄 레일이 깔렸다.
    row = (a / math.pi * 19) % 1
    kerb = np.maximum(np.maximum(9.94 - r, r - 11.8), np.maximum(y - 0.33, -0.2 - y))
    k.add(kerb + 0.024 * smooth(0.03, 0.0, np.minimum(row, 1 - row)) + 0.016 * noise(p, 0.16) + 0.05 * smooth(0.6, 0.9, noise(p, 0.6)) * smooth(10.2, 9.94, r), marble * (0.68 + 0.40 * ((np.floor(a / math.pi * 19) * 0.37) % 1))[:, None], 0.01)
    east = np.maximum(0.26 - a, a - 1.52) * 10.8
    for at in (10.56, 11.16):
        k.add(np.maximum(np.maximum(np.abs(r - at) - 0.055, np.abs(y - 0.35) - 0.045), east), k.mix(0x6A4E24, 0xD0A860, 0.10), 0.006)
    k.paint(0.55 * smooth(0.15, 0.65, noise(p, 0.7) + 0.35 * noise(p, 0.12)) * smooth(7.5, 10.5, r + 0.6 * noise(p, 0.9)), k.mix(*FROST))
    # 거울을 끌고 다닌 발길
    k.paint(0.22 * smooth(1.0, 0.3, np.abs(r - 9.0) + 0.3 * noise(p, 0.5)) * (east < 0) * (y < 0.1), 0xA8B8C2)
    k.d = np.maximum(k.d, z - 4.25)


def lancet(x, y, half, spring, bend=1.35):
    """반폭 half인 뾰족한 홍예까지의 거리. 안쪽이 음수다."""
    far = half * bend
    up = np.hypot(np.abs(x) + far - half, y - spring) - far
    return np.where(y > spring, up, np.abs(x) - half)


def frost_bay(k):
    """온실의 벽 한 칸. 폭 4, 높이 10이고 z=0이 겉면이다. 낮은 돌벽 위에 납줄을 두른 뾰족한 창이 섰다."""
    p = k.p
    x, y, z = p.T
    face, stone = ashlar(k, z, 0.29)
    hole = np.maximum(lancet(x, y, 1.42, 5.3), 1.55 - y)
    k.add(np.maximum(slabbed(k, face), -hole), stone, 0.005)
    trim = rock(k, 0x3E444A, 0x949CA2, 0.2)
    n = np.floor(np.where(y > 5.3, np.arctan2(y - 5.3, np.abs(x) + 0.5) * 2.4 + 20, y / 0.62))
    k.add(np.maximum(np.maximum(np.abs(hole - 0.10) - 0.13, np.abs(z - 0.02) - 0.14 - 0.05 * ((n * 0.618) % 1)), 1.4 - y) + 0.014 * noise(p, 0.12), trim * (0.82 + 0.34 * ((n * 0.37) % 1))[:, None], 0.01)
    # 창턱과 그 밑의 고드름
    k.add(np.maximum(np.maximum(np.abs(x) - 1.78, np.abs(y - 1.50) - 0.11), np.abs(z - 0.10) - 0.24) + 0.012 * noise(p, 0.1), trim, 0.02)
    luck = np.random.default_rng(5)
    for sx in luck.uniform(-1.6, 1.6, 13):
        long = luck.uniform(0.12, 0.42)
        k.add(tube(p, [(sx, 1.42, 0.28), (sx, 1.42 - long, 0.28)], [0.045, 0.006]), k.mix(0x6E9CB4, 0xD8F0F8, 0.08), 0.02)
    # 돌살과 무쇠 납줄
    k.add(np.maximum(np.minimum(np.abs(x) - 0.075, np.maximum(np.abs(np.hypot(x, y - 6.35) - 0.46) - 0.07, 1.5 - y)), np.maximum(np.abs(z + 0.16) - 0.10, hole)) + 0.006 * noise(p, 0.1), trim * 0.9, 0.02)
    lead = np.minimum(np.abs(((x + y * 0.62) / 0.52 + 0.5) % 1 - 0.5), np.abs(((x - y * 0.62) / 0.52 + 0.5) % 1 - 0.5)) * 0.44
    k.add(np.maximum(np.maximum(lead - 0.024, np.abs(z + 0.20) - 0.045), hole), k.mix(0x12161A, 0x3A434A, 0.1), 0.004)
    # 칸 사이의 기둥
    for s in (-1, 1):
        shaft = np.hypot(x - s * 2.0, z - 0.12)
        k.add(np.maximum(np.maximum(shaft - 0.24, np.abs(x) - 2.0), np.maximum(-0.3 - y, y - 10.0)) + 0.012 * noise(p, 0.15), trim, 0.03)
        for low, high, wide in ((-0.3, 0.7, 0.38), (0.7, 0.86, 0.32), (6.9, 7.05, 0.31), (7.05, 7.5, 0.36)):
            k.add(np.maximum(np.maximum(shaft - wide, np.abs(x) - 2.0), np.maximum(low - y, y - high)) + 0.012 * noise(p, 0.12), trim, 0.03)
    k.paint(0.45 * smooth(0.25, 0.7, noise(p * v(1, 0.10, 1), 0.30)), 0x11161B)
    # 창가와 밑동에 앉은 서리
    k.paint(0.9 * smooth(0.55, 0.0, np.abs(hole) + 0.25 * noise(p, 0.16)) * smooth(3.4, 1.5, y), k.mix(*FROST))
    k.paint(0.7 * smooth(1.1, 0.0, y + 0.5 * noise(p, 0.3)), k.mix(*FROST))


def frost_pane(k):
    """`FrostBay`의 창에 남은 유리. 빛깔은 게임이 정한다. 군데군데 깨져 나갔다."""
    p = k.p
    x, y, z = p.T
    hole = np.maximum(lancet(x, y, 1.42, 5.3), 1.55 - y)
    i, j = np.floor((x + y * 0.62) / 0.52), np.floor((x - y * 0.62) / 0.52)
    luck = (np.sin(i * 12.9 + j * 78.2) * 43758.5) % 1
    gone = luck < 0.13
    k.d = np.where(gone, 0.05, np.maximum(hole * 0.8, np.abs(z + 0.20) - 0.018)).astype(np.float32)
    # 밑에서 성에가 타고 오른다.
    t = np.clip(0.30 + 0.55 * luck + 0.45 * smooth(3.4, 1.5, y + 0.8 * noise(p, 0.4)) + 0.18 * noise(p, 0.10), 0, 1.4)[:, None]
    k.c = (rgb(0x5C8CAC) * t + rgb(0xD0E8F4) * t * t * 0.4).clip(0, 1).astype(np.float32)


def frost_rib(k):
    """온실 지붕의 무쇠 갈빗대. 벽머리에서 방의 가운데로 굽어 오른다. +z가 방의 안쪽이다."""
    p = k.p
    iron = k.mix(0x12171C, 0x46525C, 0.12)
    path = [(0, 7.2 + 5.6 * math.sin(t), 9.2 * (1 - math.cos(t))) for t in np.linspace(0, math.pi / 2, 12)]
    k.add(tube(p, path, [0.075] * 12), iron, 0.01)
    under = [(0, 6.7 + 5.4 * math.sin(t), 0.35 + 8.85 * (1 - math.cos(t))) for t in np.linspace(0, math.pi / 2, 12)]
    k.add(tube(p, under, [0.05] * 12), iron, 0.01)
    for i in range(11):
        k.add(tube(p, [path[i], under[i + 1]], [0.028, 0.028]), iron, 0.01)
    for i in range(1, 11, 2):
        k.add(tube(p, [under[i], v(*under[i]) - v(0, 0.2 + 0.12 * (i % 3), 0)], [0.045, 0.006]), k.mix(0x6E9CB4, 0xD8F0F8, 0.08), 0.01)


def lying_mirror(k):
    """꾸민 것만 비추는 거울. 레일을 구르는 깊은 옷장 꼴이고 +z를 본다. 원점은 단의 윗면이고 유리는 z=0이다. 양옆의 놋쇠 손잡이를 잡고 끈다."""
    p = k.p
    x, y, z = p.T
    oak = k.mix(0x0C0F14, 0x2C343E, 0.08)
    silver = k.mix(0x4A5660, 0xC4D0D8, 0.10)
    outer = np.maximum(lancet(x, y, 1.50, 2.35, 1.15), 0.28 - y)
    inner = np.maximum(lancet(x, y, 1.14, 2.25, 1.15), 0.62 - y)
    k.add(np.maximum(outer, np.abs(z + 0.58) - 0.56) + 0.006 * grain(k, 1), oak, 0.01)
    k.add(np.maximum(np.maximum(outer - 0.02, -inner), np.abs(z - 0.02) - 0.12) + 0.010 * np.cos(y * 26) * smooth(0.05, 0.15, inner) + 0.008 * noise(p, 0.07), silver, 0.01)
    k.d = np.maximum(k.d, -np.maximum(inner, -1.06 - z))
    k.paint((inner < 0.02) * (z < -0.10), k.mix(0x03070B, 0x0E1C28, 0.5))
    k.add(np.maximum(np.abs(inner - 0.04) - 0.030, np.abs(z - 0.13) - 0.035), k.mix(0x6A5228, 0xD8B468, 0.08), 0.006)
    # 감은 눈과 수정으로 엮은 관
    brow = np.abs(np.hypot(x, y - 4.12) - 0.42)
    k.add(np.maximum(np.maximum(brow - 0.035, y - 3.92), np.abs(z - 0.16) - 0.05), silver, 0.01)
    for i in range(5):
        t = (i - 2) * 0.32
        k.add(tube(p, [(0.42 * math.sin(t), 4.12 - 0.42 * math.cos(t), 0.17), (0.60 * math.sin(t), 4.12 - 0.60 * math.cos(t), 0.19)], [0.028, 0.008]), silver, 0.008)
    crystals(k, [((s * 0.35 * i, 3.72 - 0.30 * i, 0.0), (s * (0.44 * i + 0.05), 4.72 - 0.42 * i, 0.04), 0.09 - 0.008 * i) for i in range(4) for s in (-1, 1)])
    # 잡고 끄는 손잡이. 닳아 빛난다.
    for s in (-1, 1):
        k.add(tube(p, [(s * 1.50, 0.86, -0.10), (s * 1.74, 0.94, 0.06), (s * 1.74, 1.72, 0.06), (s * 1.50, 1.80, -0.10)], [0.050, 0.060, 0.060, 0.050]), k.mix(0x9A7430, 0xF4D080, 0.10), 0.02)
        for at in (-0.26, -0.86):
            q = np.hypot(y - 0.17, z - at)
            k.add(np.maximum(np.maximum(q - 0.17, 0.05 - q), np.abs(np.abs(x) - 1.18) - 0.05), k.mix(0x6A4E24, 0xD0A860, 0.10), 0.01)
    k.add(np.maximum(np.maximum(np.abs(x) - 1.52, np.abs(y - 0.30) - 0.07), np.abs(z + 0.52) - 0.66), silver * 0.8, 0.01)
    k.paint(0.55 * smooth(0.15, 0.6, noise(p, 0.3) + 0.4 * noise(p, 0.08)) * smooth(1.4, 0.2, y), k.mix(*FROST))


def shroud(k):
    """천을 덮은 거울. 높이 2.9. 천이 한쪽으로 흘러 검은 유리와 은테가 조금 드러났다."""
    p = k.p
    x, y, z = p.T
    q = p.copy()
    q[:, 2] += 0.16 * y
    frame = np.maximum(lancet(x, y, 0.86, 1.75, 1.2), 0.06 - y)
    silver = k.mix(0x46525C, 0xB4C2CC, 0.10)
    k.add(np.maximum(np.maximum(frame, -frame - 0.16), np.abs(q[:, 2]) - 0.07), silver, 0.01)
    k.add(np.maximum(frame, np.abs(q[:, 2]) - 0.03), k.mix(0x060A0E, 0x1A2832, 0.3), 0.004)
    # 위에서 흘러내린 천의 주름은 밑으로 갈수록 깊다.
    fall = smooth(2.6, 0.3, y)
    fold = (0.05 + 0.10 * fall) * np.sin(x * 11 + 1.6 * np.sin(y * 1.1) + 2.0 * (z > 0)) + 0.03 * np.sin(x * 27 + y)
    hem = 0.30 + 0.95 * smooth(0.10, 0.75, x) + 0.10 * np.sin(x * 9)
    body = np.maximum(np.maximum(lancet(x, y - 0.06, 0.94 + 0.08 * fall, 1.75, 1.2), np.abs(q[:, 2]) - 0.17 - fold * 0.8), np.maximum(hem - y, -(np.abs(q[:, 2]) - 0.08 - fold * 0.8)))
    top = np.maximum(np.maximum(lancet(x, y - 0.06, 0.94, 1.75, 1.2), np.abs(q[:, 2]) - 0.17 - fold * 0.5), 2.15 + 0.10 * np.sin(x * 9) - y)
    cloth = k.mix(0x5C6470, 0xB8BCC0, 0.35)
    k.add(np.minimum(body, top) * 0.6 + 0.004 * noise(p, 0.03), cloth, 0.02)
    k.paint(0.45 * smooth(-0.01, -0.09, fold) * (hem < y), 0x2A3240)
    k.add(tube(p, [(0, 1.9, -0.36), (0, 0.0, -0.95)], [0.05, 0.05]), k.mix(*OAK), 0.01)
    k.paint(0.6 * smooth(0.9, 0.1, y + 0.4 * noise(p, 0.2)), k.mix(*FROST))


def odd_chest(k):
    """궤짝의 몸통. 폭 1.36, 깊이 0.84, 높이 0.56이고 +z가 앞이다. 원점은 바닥 가운데다."""
    p = k.p
    x, y, z = p.T
    planks(k, box(p, (0, 0.30, 0), (0.66, 0.26, 0.40), 0.03), y, 0.18, 0, (0x141E28, 0x4C6476, 0.05))
    k.cut(box(p, (0, 0.44, 0), (0.58, 0.28, 0.32), 0.02), 0x05080B)
    silver = k.mix(0x4A5862, 0xC4D2DC, 0.08)
    for s in (-1, 1):
        k.add(np.maximum(np.maximum(np.abs(x - s * 0.42) - 0.055, box(p, (0, 0.30, 0), (0.68, 0.275, 0.425), 0.02)), -box(p, (0, 0.44, 0), (0.60, 0.40, 0.33))), silver, 0.006)
        for sz in (-0.36, 0.36):
            k.add(ball(p, (s * 0.60, 0.05, sz), (0.17, 0.14, 0.17)), silver, 0.01)
            k.add(np.maximum(np.maximum(np.abs(x - s * 0.655) - 0.035, np.abs(z - sz * 1.09) - 0.045), np.abs(y - 0.30) - 0.27), silver, 0.008)
    k.add(np.maximum(box(p, (0, 0.545, 0), (0.70, 0.035, 0.44), 0.01), -box(p, (0, 0.5, 0), (0.58, 0.2, 0.32))), silver, 0.006)
    k.add(np.maximum(polygon(x, y, [(-0.13, 0.54), (-0.11, 0.30), (0.0, 0.22), (0.11, 0.30), (0.13, 0.54)]), np.abs(z - 0.44) - 0.035), k.mix(0x7A5A24, 0xE0B45C, 0.05), 0.006)
    k.cut(np.maximum(np.minimum(np.hypot(x, y - 0.42) - 0.028, np.maximum(np.abs(x) - 0.012, np.abs(y - 0.36) - 0.05)), 0.44 - z), 0x050505)
    k.paint(0.6 * smooth(0.10, 0.55, noise(p, 0.18) + 0.4 * noise(p, 0.05)) * smooth(0.5, 0.0, y), k.mix(*FROST))


def odd_lid(k):
    """궤짝의 둥근 뚜껑. 원점은 뒤의 경첩이고 +z로 0.88을 덮는다."""
    p = k.p
    x, y, z = p.T
    q = np.hypot((z - 0.44) / 1.0, y / 0.92)
    shell = np.maximum(np.maximum(q - 0.43, np.abs(x) - 0.67), -y)
    planks(k, shell * 0.9, np.arctan2(y, z - 0.44), 0.52, 0, (0x141E28, 0x4C6476, 0.05))
    k.d = np.maximum(k.d, -np.maximum(np.maximum(q - 0.34, np.abs(x) - 0.58), -9 - y))
    silver = k.mix(0x4A5862, 0xC4D2DC, 0.08)
    for bx in (0.42, 0.645):
        k.add(np.maximum(np.maximum(np.abs(q - 0.435) - 0.030, np.abs(np.abs(x) - bx) - (0.055 if bx < 0.5 else 0.035)), -y), silver, 0.006)
    k.add(np.maximum(np.maximum(np.abs(x) - 0.09, np.abs(z - 0.90) - 0.03), np.abs(y - 0.02) - 0.09), k.mix(0x7A5A24, 0xE0B45C, 0.05), 0.006)
    crystals(k, [((-0.52, 0.30, 0.30), (-0.66, 0.60, 0.22), 0.045), ((-0.44, 0.33, 0.24), (-0.46, 0.56, 0.10), 0.034), ((0.55, 0.26, 0.60), (0.70, 0.44, 0.72), 0.036)])
    k.paint(0.65 * smooth(0.0, 0.5, noise(p, 0.18) + 0.4 * noise(p, 0.05)) * smooth(0.2, 0.42, y), k.mix(*FROST))


def odd_teeth(k):
    """흉내 내는 궤짝의 이빨. 뚜껑의 앞 테두리에서 밑으로 난다. 원점은 뚜껑과 같다."""
    p = k.p
    for i in range(9):
        x = (i - 4) * 0.142
        long = 0.20 + 0.07 * ((i * 5) % 3) / 2
        k.add(shard(p, (x, 0.05, 0.83 - 0.02 * abs(i - 4) / 4), (x + 0.02 * (i % 3 - 1), -long, 0.86), 0.045), k.mix(0xA8D8E8, 0xF4FEFF, 0.08), 0.004)
    for s in (-1, 1):
        for i in range(3):
            k.add(shard(p, (s * 0.60, 0.05, 0.62 - 0.17 * i), (s * 0.62, -0.17 + 0.03 * i, 0.62 - 0.17 * i), 0.038), k.mix(0xA8D8E8, 0xF4FEFF, 0.08), 0.004)


def frost_fork(k):
    """서리의 지팡이에 매단 소리굽쇠. 원점에 매달린다. 유리 종 속에 들었다."""
    p = k.p
    x, y, z = p.T
    silver = k.mix(0x5A6872, 0xE0ECF2, 0.08)
    k.add(tube(p, [(0, 0, 0), (0, -0.20, 0)], [0.014, 0.014]), silver, 0.004)
    k.add(lathe(p, [(0.05, -0.18), (0.13, -0.22), (0.15, -0.27), (0.12, -0.27)]), silver, 0.004)
    k.add(tube(p, [(-0.075, -0.86, 0), (-0.075, -0.44, 0), (0, -0.36, 0), (0.075, -0.44, 0), (0.075, -0.86, 0)], [0.026, 0.024, 0.026, 0.024, 0.026]), silver, 0.01)
    k.add(tube(p, [(0, -0.36, 0), (0, -0.24, 0)], [0.022, 0.020]), silver, 0.01)


# ---- 그믐의 방

BLACK, LEAD, WAX, PAGE = (0x0B0A0E, 0x34303A, 0.16), (0x1E1D22, 0x66646C, 0.10), (0x3E0508, 0xA01C18, 0.06), (0x6E5A3C, 0xC2A97C, 0.16)


def ledger(k, at, half, tone):
    """눕혀 쌓은 장부 한 권. 등이 앞을 본다."""
    p = k.p
    k.add(box(p, at, half, 0.012), k.mix(*tone, 0.05), 0.006)
    k.add(np.maximum(box(p, (at[0], at[1], at[2] - 0.03), (half[0] + 0.004, half[1] - 0.022, half[2]), 0.004), -9 * np.ones(len(p))), k.mix(*PAGE), 0.004)


def debt_stand(k):
    """그믐의 상. 사슬로 묶은 장부 더미에 검은 석판을 얹었다."""
    p = k.p
    x, y, z = p.T
    for i, (dx, half, tone) in enumerate(((0.02, 0.60, (0x2A0C10, 0x6A2226)), (-0.05, 0.54, (0x14141C, 0x3E3A4C)), (0.04, 0.57, (0x2A1C10, 0x6A4A2C)), (-0.02, 0.50, (0x1C1024, 0x4A2E5A)))):
        ledger(k, (dx, -0.41 + 0.165 * i, 0.02 * (i % 2)), (half, 0.080, 0.44 - 0.02 * i), tone)
    edge = polygon(x, z, [(-0.84, -0.60), (0.80, -0.62), (0.86, 0.10), (0.80, 0.60), (0.10, 0.63), (-0.80, 0.58)])
    k.add(np.maximum(edge + 0.02 * noise(p, 0.13), np.abs(y - 0.265) - 0.085), k.mix(0x0E0D12, 0x3C3844, 0.22), 0.01)
    k.paint(0.7 * (y > 0.33) * smooth(0.014, 0.005, np.abs(edge + 0.09)), 0x7A7480)
    chain = 0.018 * np.sin((x + y + z) * 46)
    for s in (-0.34, 0.36):
        k.add(np.maximum(np.abs(np.maximum(np.abs(z) - 0.62, np.abs(y - 0.0) - 0.39)) - 0.030, np.abs(x - s) - 0.035) + chain, k.mix(*LEAD), 0.01)
    # 앞에 늘어뜨린 밀랍 도장
    k.add(ball(p, (0.0, 0.10, 0.66), (0.30, 0.30, 0.10)) + 0.014 * np.sin(np.arctan2(y - 0.10, x) * 7), k.mix(*WAX), 0.01)
    for s in (-0.07, 0.07):
        k.add(np.maximum(np.abs(x - s - 0.03 * np.sin(y * 9)) - 0.045, np.maximum(np.abs(z - 0.63) - 0.012, np.abs(y + 0.16) - 0.24)), k.mix(0x3E0508, 0x7A1A1A, 0.1), 0.004)
    k.paint(0.55 * smooth(-0.2, -0.5, y + 0.1 * noise(p, 0.1)), 0x0C0A0C)


def debt_tag(k):
    """그믐의 값표. 검은 널에 못으로 박은 어음이다."""
    p = k.p
    x, y, z = p.T
    post(k)
    planks(k, box(p, (0, 0, -0.03), (0.92, 0.45, 0.035), 0.01) + 0.014 * noise(p, 0.12), y, 0.30, 0, (0x0C090A, 0x3A2C2A, 0.05))
    curl = 0.05 * smooth(0.55, 0.85, np.abs(x)) * smooth(0.0, 0.35, np.abs(y))
    edge = np.maximum(np.abs(x) - 0.80, np.abs(y) - 0.36) + 0.020 * noise(p, 0.06) + 0.05 * smooth(0.6, 0.9, noise(p, 0.17))
    k.add(np.maximum(edge, np.abs(z - 0.030 - curl) - 0.016) * 0.7, k.mix(0xA08C62, 0xDCCB9E, 0.14), 0.004)
    k.paint(0.55 * (z > 0) * smooth(-0.09, 0.0, edge + 0.04 * noise(p, 0.08)) * (edge < 0.02), 0x3E2A18)
    for sx, sy in ((-0.72, 0.29), (0.72, 0.29), (-0.70, -0.29)):
        k.add(ball(p, (sx, sy, 0.07), (0.07, 0.07, 0.05)), k.mix(*IRON) * 1.4, 0.004)
    k.add(ball(p, (0.66, -0.27, 0.06), (0.24, 0.23, 0.08)) + 0.010 * np.sin(np.arctan2(y + 0.27, x - 0.66) * 7), k.mix(*WAX), 0.006)


def prow_floor(k):
    """그믐의 세모난 방과 문간의 바닥. 자리는 sim/src/shop.rs의 `prow`와 같다. 벽에서 흘러나온 핏빛 납줄이 제단으로 모인다."""
    flags(k, [(-0.3, 7.7), (-0.3, -0.3), (4.9, -0.3), (9.7, -8.2), (10.4, -8.2), (22.2, 7.7)], 31, (0x1C1A20, 0x5A545E), (0.8, 1.3), (0.9, 1.8))
    p = k.p
    x, y, z = p.T
    line = np.full(len(p), 9.0, np.float32)
    for ex, ez in ((5.4, 2.6), (6.7, -1.6), (1.4, 5.2), (10.0, -7.2), (14.0, -2.2), (17.4, 2.2), (19.6, 6.4), (10.4, 7.6), (5.6, 7.4)):
        way = v(ex - 10.0, 0, ez - 0.3)
        long = np.linalg.norm(way)
        way = way / long
        q = p - v(10.0, 0, 0.3)
        h = q @ way
        off = np.abs(q @ np.cross(way, v(0, 1, 0)) + 0.10 * np.sin(h * 1.7 + ex))
        line = np.minimum(line, np.where((h > 0) & (h < long), off, 9.0))
    top = y > -0.12
    k.d = np.where(top, np.maximum(k.d, 0.045 - line - np.maximum(-0.055 - y, 0) * 9), k.d).astype(np.float32)
    k.paint(0.95 * top * smooth(0.095, 0.050, line), 0x5E0C0C)
    k.paint(0.6 * top * smooth(0.18, 0.09, line) * (line > 0.075), 0x6C6870)
    # 제단 앞에 무릎 꿇은 자국과, 문간에서 묻어 온 물기
    k.paint(0.35 * smooth(1.6, 0.6, np.hypot(x - 10.0, (z - 2.8) * 1.2) + 0.3 * noise(p, 0.4)), 0x8A7F86)
    k.paint(0.55 * smooth(0.45, 0.85, noise(p, 0.8) + 0.3 * noise(p, 0.15)), 0x0C0A0E)


def pact_dais(k):
    """제단을 받친 낮은 단. 윗면이 0이고 폭 4.6, 깊이 4.6이다. 원점은 윗면 가운데다."""
    p = k.p
    x, y, z = p.T
    far = np.maximum(np.maximum(np.abs(x), np.abs(z)), (np.abs(x) + np.abs(z)) * 0.60)
    n = np.floor((np.where(np.abs(x) > np.abs(z), z, x) + 3) / 0.95)
    joint = np.minimum(np.abs((np.where(np.abs(x) > np.abs(z), z, x) + 3) / 0.95 - n - 0.5) * -0.95 + 0.475, np.abs(far - 1.30))
    k.add(np.maximum(np.maximum(far - 2.3, y), -0.30 - y) + 0.022 * smooth(0.035, 0.0, joint) + 0.012 * noise(p, 0.16) + 0.03 * smooth(0.6, 0.9, noise(p, 0.4)) * smooth(2.0, 2.3, far), rock(k, 0x17151B, 0x5C5662, 0.22) * (0.8 + 0.4 * ((n * 0.618) % 1))[:, None], 0.01)
    k.paint(0.9 * (y > -0.06) * smooth(0.050, 0.020, np.abs(far - 1.98)), 0x5E0C0C)
    k.paint(0.45 * (y > -0.06) * smooth(0.25, 0.7, noise(p, 0.5)), 0x0C0A0E)


def pact_altar(k):
    """계약을 맺는 검은 제단. 폭 3.4, 깊이 0.9, 높이 1.0이고 원점은 바닥 가운데다. 윗면의 두 원에 인장을 놓는다."""
    p = k.p
    x, y, z = p.T
    stone = k.mix(0x0D0B11, 0x3E3846, 0.20)
    lead = k.mix(*LEAD)
    k.add(box(p, (0, 0.10, 0), (1.66, 0.12, 0.44), 0.03) + 0.010 * noise(p, 0.12), stone * 1.2, 0.01)
    k.add(box(p, (0, 0.50, 0), (1.46, 0.36, 0.34), 0.02) + 0.008 * noise(p, 0.10), stone, 0.02)
    top = box(p, (0, 0.92, 0), (1.70, 0.085, 0.45), 0.025)
    k.add(top + 0.010 * noise(p, 0.10) + 0.05 * smooth(0.65, 0.9, noise(p, 0.3)) * smooth(-0.06, 0.0, top), stone * 1.35, 0.01)
    # 앞면의 홍예 다섯과 그 속의 해골
    for i in range(5):
        cx = (i - 2) * 0.56
        k.cut(np.maximum(lancet(x - cx, y, 0.19, 0.52, 1.3), np.maximum(0.26 - y, 0.27 - z)), 0x060508)
        k.add(np.maximum(np.abs(lancet(x - cx, y, 0.21, 0.52, 1.3)) - 0.022, np.maximum(0.24 - y, np.abs(z - 0.35) - 0.03)), lead, 0.006)
        bone = k.mix(0x5A5046, 0xB4A68C, 0.06)
        k.add(ball(p, (cx, 0.52, 0.29), (0.21, 0.23, 0.20)), bone, 0.01)
        k.add(ball(p, (cx, 0.41, 0.31), (0.13, 0.12, 0.14)), bone, 0.02)
        for s in (-1, 1):
            k.cut(ball(p, (cx + s * 0.047, 0.505, 0.375), (0.058, 0.062, 0.08)), 0x060406)
        k.cut(ball(p, (cx, 0.455, 0.385), (0.025, 0.045, 0.06)), 0x060406)
    # 두 사람의 인장이 놓일 자리와, 그리로 흐르는 홈
    for s in (-1, 1):
        r = np.hypot(x - s * 0.8, z)
        k.cut(np.maximum(r - 0.37, 0.985 - y), 0x100C12)
        k.add(np.maximum(np.abs(r - 0.38) - 0.022, np.abs(y - 1.0) - 0.022), lead, 0.006)
        k.add(tube(p, [(s * 1.45, 1.0, 0.36), (s * 1.50, 0.80, 0.47), (s * 1.48, 0.55, 0.46)], [0.06, 0.045, 0.02]), k.mix(*WAX), 0.02)
    k.cut(np.maximum(np.maximum(np.abs(z) - 0.030, np.abs(x) - 0.44), 0.965 - y), 0x5E0C0C)
    k.paint((np.abs(z) < 0.045) * (np.abs(x) < 0.42) * (y > 0.95) * 0.9, 0x7A1210)
    # 제단을 감은 사슬
    for path in ([(-1.60, 0.02, 0.42), (-1.30, 0.42, 0.40), (-1.62, 0.86, 0.46)], [(1.62, 0.86, 0.46), (1.32, 0.40, 0.40), (1.58, 0.04, 0.44)]):
        k.add(tube(p, path, [0.045] * 3) + 0.018 * np.sin((x * 0.5 + y) * 52), k.mix(*IRON) * 1.5, 0.006)


def wax_hand(k):
    """손을 눌러 찍은 밀랍 인장. +z를 보고 반지름은 0.36이다. 빛깔은 게임이 입힌다."""
    p = k.p
    x, y, z = p.T
    r, a = np.hypot(x, y), np.arctan2(y, x)
    pale = k.mix(0x8E8E8E, 0xF0F0F0, 0.08)
    k.add(np.maximum(r - 0.33 - 0.030 * np.sin(a * 5 + 1) - 0.014 * np.sin(a * 11), np.abs(z) - 0.05) * 0.9 - 0.012, pale, 0.01)
    k.add(np.maximum(np.abs(r - 0.285) - 0.016, np.abs(z - 0.055) - 0.020), pale * 1.1, 0.01)
    palm = ball(p, (0.0, -0.055, 0.07), (0.20, 0.19, 0.10))
    for t, long, wide in ((-0.95, 0.15, 0.034), (-0.36, 0.215, 0.030), (0.0, 0.235, 0.031), (0.36, 0.215, 0.029), (0.70, 0.175, 0.025)):
        palm = np.minimum(palm, tube(p, [(0.055 * math.sin(t), -0.02, 0.066), (long * math.sin(t), -0.03 + long * math.cos(t), 0.066)], [wide * 1.1, wide]))
    k.cut(palm, 0x3A3A3A)


def deed_sheet(k):
    """꼭짓점에 걸린 계약서. 폭 3.0, 길이 4.4이고 원점은 위의 가운데이며 +z를 본다. 글은 게임이 적는다."""
    p = k.p
    x, y, z = p.T
    wave = 0.035 * np.sin(y * 2.3 + 0.6 * x) + 0.10 * (x / 1.5) ** 4 * np.sin(y * 1.9 + x)
    edge = np.maximum(np.abs(x) - 1.50 + 0.05 * noise(p * v(0, 1, 0), 0.22) + 0.07 * smooth(0.55, 0.9, noise(p, 0.45)), np.maximum(y, -4.4 - y))
    k.add(np.maximum(edge, np.abs(z - wave) - 0.026) * 0.75, k.mix(0xA8916A, 0xD8C498, 0.35), 0.004)
    on = z > wave
    k.paint(0.5 * smooth(-0.30, 0.0, edge + 0.12 * noise(p, 0.25)), 0x54391F)
    k.paint(0.35 * smooth(0.35, 0.8, noise(p, 0.6)), 0x7A5E3A)
    border = np.maximum(np.abs(np.maximum(np.abs(x) - 1.30, np.abs(y + 2.2) - 1.98)) - 0.0, 0)
    k.paint(0.8 * on * smooth(0.022, 0.010, border), 0x3A1512)
    k.paint(0.7 * on * smooth(0.012, 0.005, np.abs(border - 0.055)), 0x3A1512)


def deed_rod(k):
    """계약서를 마는 막대. x를 따라 눕고 길이는 3.7이다. 말린 종이가 감겨 있다."""
    p = k.p
    x, y, z = p.T
    r, a = np.hypot(y, z), np.arctan2(y, z)
    k.add(np.maximum(r - 0.16 - 0.010 * np.sin(a * 2 + x), np.abs(x) - 1.50), k.mix(0x8E7854, 0xC8B288, 0.3), 0.01)
    k.paint(0.6 * (np.abs(x) > 1.46) * smooth(0.010, 0.003, np.abs((r * 22 + a / math.tau) % 1 - 0.5) / 22), 0x3A2614)
    k.add(np.maximum(r - 0.065, np.abs(x) - 1.72), k.mix(*BLACK), 0.01)
    for s in (-1, 1):
        q = np.stack([x * s - 1.72, r], 1)
        k.add(polygon(q[:, 1], q[:, 0], [(-0.05, -0.10), (0.15, -0.06), (0.17, 0.0), (0.10, 0.05), (0.13, 0.14), (0.02, 0.34), (-0.05, 0.34)]), k.mix(*LEAD) * 1.2, 0.008)


def vow(k, seed, count):
    """못으로 박은 서약서들. 벽 앞으로 조금씩 떠서 말렸다."""
    p = k.p
    x, y, z = p.T
    luck = np.random.default_rng(seed)
    for i in range(count):
        at, tilt = (luck.uniform(-1.45, 1.45), 1.3 + 4.6 * (i + luck.uniform(0.1, 0.9)) / count), luck.uniform(-0.22, 0.22)
        half = (luck.uniform(0.20, 0.34), luck.uniform(0.28, 0.48))
        c, s = math.cos(tilt), math.sin(tilt)
        u, w = (x - at[0]) * c + (y - at[1]) * s, (y - at[1]) * c - (x - at[0]) * s
        curl = 0.10 + 0.10 * smooth(half[1] * 0.2, half[1], -w) * (1 + np.sin(u * 5 + i))
        edge = np.maximum(np.abs(u) - half[0], np.abs(w) - half[1]) + 0.020 * noise(p, 0.09)
        near = np.maximum(edge, np.abs(z - curl) - 0.026) * 0.7
        k.add(near, k.mix(*PAGE) * luck.uniform(0.50, 0.95), 0.003)
        on = (near < 0.02) * (z > curl)
        k.paint(0.7 * on * (np.abs(((w / 0.085) % 1) - 0.5) < 0.16) * (np.abs(u + 0.03) < half[0] * 0.70) * (w > -half[1] * 0.45) * (np.sin(u * 60 + i * 7 + w * 31) > -0.6), 0x2A1C14)
        k.add(ball(p, (at[0] - s * half[1] * -0.68, at[1] - c * half[1] * 0.68, 0.24), (0.15, 0.15, 0.07)), k.mix(*WAX), 0.006)
        k.add(ball(p, (at[0] - s * half[1] * 0.84, at[1] + c * half[1] * 0.84, 0.14), (0.055, 0.055, 0.05)), k.mix(*IRON) * 1.6, 0.004)


def vow_wall(k):
    """서약서로 덮인 검은 벽 한 칸. 폭 4, 높이 10이고 z=0이 겉면이다."""
    face, stone = ashlar(k, k.p[:, 2], 0.47)
    k.add(slabbed(k, face), stone * 0.62 * v(1.02, 0.92, 1.12), 0.005)
    y, z = k.p[:, 1], k.p[:, 2]
    for h in (0.62, 6.5):
        k.add(np.maximum(np.abs(k.p[:, 0]) - 2.0, np.maximum(np.abs(y - h) - 0.11, np.abs(z - 0.07) - 0.15)) + 0.016 * noise(k.p, 0.12), rock(k, 0x1E1C22, 0x5E5864, 0.2), 0.02)
    k.paint(0.5 * smooth(0.25, 0.7, noise(k.p * v(1, 0.10, 1), 0.30)), 0x08070A)
    vow(k, 3, 13)


def vow_niche(k):
    """성물을 모신 벽감이 있는 벽 한 칸. 뾰족한 벽감 속에 촛농에 묻힌 해골 셋이 놓였다."""
    p = k.p
    x, y, z = p.T
    face, stone = ashlar(k, z, 0.83)
    hole = np.maximum(lancet(x, y, 0.95, 3.1, 1.4), 1.2 - y)
    k.add(np.maximum(slabbed(k, face), -hole), stone * 0.62 * v(1.02, 0.92, 1.12), 0.005)
    trim = rock(k, 0x24222A, 0x6C6672, 0.2)
    k.add(np.maximum(np.maximum(hole - 0.3, np.abs(z + 0.62) - 0.12), -0.3 - y), trim * 0.35, 0.01)
    k.add(np.maximum(np.maximum(np.abs(hole - 0.13) - 0.14, np.abs(z - 0.04) - 0.17), 1.08 - y) + 0.014 * noise(p, 0.12), trim, 0.01)
    for h in (1.16, 2.35):
        k.add(np.maximum(np.maximum(np.abs(x) - (1.2 if h < 2 else 0.95), np.abs(y - h) - 0.07), np.abs(z + 0.18) - (0.42 if h < 2 else 0.30)) + 0.010 * noise(p, 0.1), trim, 0.01)
    bone = k.mix(0x5A5046, 0xB4A68C, 0.08)
    for sx, sy, size in ((-0.48, 1.44, 1.0), (0.05, 1.45, 1.1), (0.55, 1.43, 0.95), (-0.25, 2.62, 1.0), (0.32, 2.61, 1.05)):
        k.add(ball(p, (sx, sy, -0.12), (0.34 * size, 0.38 * size, 0.40 * size)), bone, 0.01)
        k.add(ball(p, (sx, sy - 0.15 * size, -0.02), (0.22 * size, 0.18 * size, 0.26 * size)), bone, 0.03)
        for s in (-1, 1):
            k.cut(ball(p, (sx + s * 0.075 * size, sy - 0.01, 0.065 * size), (0.095 * size, 0.10 * size, 0.13)), 0x050406)
    k.add(np.maximum(np.maximum(np.abs(x) - 1.15, np.abs(z - 0.14) - 0.05), np.maximum(1.10 - 0.22 * np.abs(np.sin(x * 9 + 1)) ** 3 - y, y - 1.22)), k.mix(0x8A8068, 0xD8CCA8, 0.1), 0.02)
    for h in (0.62, 6.5):
        k.add(np.maximum(np.abs(x) - 2.0, np.maximum(np.abs(y - h) - 0.11, np.abs(z - 0.07) - 0.15)) + 0.016 * noise(p, 0.12), trim, 0.02)
    k.paint(0.5 * smooth(0.25, 0.7, noise(p * v(1, 0.10, 1), 0.30)), 0x08070A)


# ---- 서리와 그믐

def seori(k, hump):
    """서리. 성에로 짠 너울에 수정 관을 쓰고 귀에 나팔을 댔다. 등에는 천을 덮은 거울을 졌다. 지팡이의 소리굽쇠는 게임이 흔든다."""
    p = k.p
    x, y, z = p.T
    a = np.arctan2(z, x)
    silver, ice = k.mix(0x46525C, 0xC4D2DC, 0.08), k.mix(0x3E7490, 0xC4ECF8, 0.08)
    lace = 0.5 + 0.5 * np.sin(a * 34) * np.sin(y * 42 + 3 * np.sin(a * 6))
    veil = k.mix(0x5E7084, 0xC2D0DA, 0.20)

    # 어깨에 세 겹으로 두른 성에 너울. 끝마다 고드름이 달렸다.
    for n, low in enumerate((-0.62, -0.28, 0.06)):
        hem = low + 0.05 * np.abs(np.sin(a * 9 + n)) + 0.04 * np.sin(a * 5)
        layer = np.maximum(np.maximum(hump - 0.075 - 0.030 * (2 - n) + 0.016 * np.sin(a * 22 + n * 2), hem - y), y - low - 0.46)
        layer = np.maximum(layer, 0.20 + 0.16 * (0.4 - y) - np.hypot(x, np.maximum(z + 0.98, 0) * 0.55))
        k.add(layer * 0.8, veil * (0.62 + 0.45 * lace)[:, None] * (0.85 + 0.12 * n), 0.008)
        for i in range(16):
            t = -math.pi + math.tau * (i + 0.5 * n) / 16
            if -2.3 < t < -0.85:
                continue
            wide = 0.66 + 0.05 * (2 - n) + (0.05 if n < 2 else -0.08)
            root = (wide * math.cos(t), low + 0.06, 0.18 + wide * 0.85 * math.sin(t))
            k.add(tube(p, [root, (root[0] * 1.02, low - 0.10 - 0.05 * (i % 3), root[2])], [0.032, 0.004]), ice, 0.02)

    # 머리에서 등으로 늘어뜨린 너울. 얼굴은 드러난다.
    skull = ball(p, (0, 0.55, -0.24), (0.88, 0.76, 0.88))
    back = tube(p, [(0, 0.62, -0.10), (0, 0.45, 0.42), (0, -0.10, 0.80), (0, -0.62, 0.92)], [0.42, 0.44, 0.46, 0.50])
    hood = np.maximum(np.minimum(skull, back) - 0.02 + 0.016 * np.sin(a * 17 + y * 6), 0.50 - y - 0.9 * (z + 0.30))
    k.add(np.maximum(hood, -(np.minimum(skull, back) + 0.045)) * 0.8, veil * (0.55 + 0.55 * lace)[:, None], 0.012)

    # 여름에도 녹지 않는 수정 관
    k.add(ring(p, (0, 0.80, -0.28), (0, 1, -0.18), 0.40, 0.030), silver, 0.008)
    for i in range(9):
        t = -math.pi / 2 + (i - 4) * 0.36
        long = (0.62, 0.40, 0.50, 0.30, 0.34)[abs(i - 4)]
        foot = v(0.40 * math.cos(t), 0.79 + 0.07 * (math.sin(t) + 1) * -1 + 0.06, -0.28 + 0.40 * math.sin(t))
        k.add(shard(p, foot, foot + v(0.26 * math.cos(t), 1.0, 0.16 * math.sin(t)) * long, 0.052 - 0.004 * abs(i - 4)), ice, 0.005)

    # 오른쪽 귀에 댄 나팔. 입이 앞을 본다.
    k.add(tube(p, [(-0.34, 0.52, -0.22), (-0.52, 0.56, -0.24), (-0.66, 0.72, -0.34), (-0.74, 0.92, -0.50)], [0.030, 0.038, 0.060, 0.100]), k.mix(0x6A5228, 0xD8B468, 0.06), 0.008)
    way = v(-0.12, 0.34, -0.30) / np.linalg.norm(v(-0.12, 0.34, -0.30))
    q = p - v(-0.74, 0.92, -0.50)
    h = q @ way
    side = np.linalg.norm(q - h[:, None] * way, axis=1)
    k.add(np.maximum(np.abs(side - 0.095 - 0.62 * np.clip(h, 0, 1) ** 1.6 * 1.5) - 0.018, np.maximum(-h, h - 0.27)) * 0.7, k.mix(0x6A5228, 0xE4C078, 0.06), 0.008)

    # 가슴의 귀 모양 걸개와 허리에 늘인 유리 방울들
    k.add(ring(p, (0, -0.04, -0.62), (0, 0.2, 1), 0.085, 0.022), silver, 0.006)
    k.add(ball(p, (0, -0.04, -0.62), (0.09, 0.09, 0.06)), ice, 0.006)
    for i in range(5):
        bx = 0.20 + 0.10 * i
        k.add(tube(p, [(bx, -0.30, -0.60 + 0.06 * i), (bx, -0.42 - 0.05 * (i % 2), -0.62 + 0.06 * i)], [0.008, 0.008]), silver, 0.003)
        k.add(ball(p, (bx, -0.48 - 0.05 * (i % 2), -0.62 + 0.06 * i), (0.10, 0.12, 0.10)), ice, 0.005)

    # 등에 진 거울 둘. 천을 덮고 끈으로 묶었다.
    for cx, tilt, half, top in ((-0.20, 0.16, 0.44, 1.36), (0.34, -0.20, 0.34, 1.12)):
        c, s = math.cos(tilt), math.sin(tilt)
        u, w = (x - cx) * c + (y - 0.4) * s, (y - 0.4) * c - (x - cx) * s
        glass = np.maximum(np.maximum(lancet(u, w, half, top - 0.75, 1.2), -1.15 - w), np.abs(z - 0.98 - 0.10 * (cx > 0)) - 0.075)
        k.add(glass, silver * 0.8, 0.01)
        fold = 0.020 * np.sin(u * 24 + 2 * np.sin(w * 3))
        k.add(np.maximum(np.maximum(lancet(u, w, half + 0.04, top - 0.72, 1.2), -0.75 + 0.14 * np.sin(u * 9) - w), np.abs(z - 0.98 - 0.10 * (cx > 0)) - 0.11 - fold) * 0.8, k.mix(0x4A5668, 0xA4B0BC, 0.2), 0.01)
    for h in (0.10, 0.62):
        k.add(tube(p, [(-0.72, h, 0.86), (-0.62, h - 0.02, 1.12), (0.60, h + 0.02, 1.20), (0.74, h, 0.90)], [0.022] * 4), k.mix(0x2A3440, 0x6E7E8C, 0.05), 0.01)


seori.eyes = 0x90D8FF
seori.tones = ((0x1A2836, 0x55708A, 0.22), (0x18222C, 0x566878, 0.09), (0x7A8A98, 0xD4DEE6, 0.05))


def geumeum(k, hump):
    """그믐. 숯빛 두건 뒤로 기울어 가는 무쇠 달을 이고, 장부와 어음 통을 사슬로 몸에 묶었다. 지팡이의 보랏빛 등은 게임이 켠다."""
    p = k.p
    x, y, z = p.T
    a = np.arctan2(z, x)
    cloth, lining = k.mix(0x08070A, 0x2A2430, 0.16), k.mix(0x1C0A20, 0x4C2454, 0.12)
    iron, lead, wax, page = k.mix(*IRON) * 1.3, k.mix(*LEAD) * 1.3, k.mix(*WAX), k.mix(0x9A8460, 0xDCC898, 0.10)

    # 바닥까지 늘어진 숯빛 망토. 단이 재처럼 삭았다.
    hem = -0.72 + 0.10 * np.sin(a * 6) + 0.07 * np.abs(np.sin(a * 13 + 1)) + 0.03 * np.sin(a * 31)
    cape = np.maximum(hump - 0.10 - 0.10 * smooth(0.2, -0.6, y) + 0.028 * np.sin(a * 12 + np.sin(y * 3)) * smooth(0.4, -0.3, y), hem - y)
    cape = np.maximum(cape, 0.24 + 0.24 * (0.35 - y) - np.hypot(x, np.maximum(z + 0.98, 0) * 0.55))
    k.add(cape * 0.85 + 0.004 * noise(p, 0.04), cloth, 0.012)
    k.paint(0.8 * smooth(0.10, 0.0, y - hem) * (cape < 0.02), 0x4A3C40)

    # 깊은 두건. 그늘 속에 눈만 탄다.
    skull = ball(p, (0, 0.54, -0.24), (0.98, 0.92, 0.98))
    peak = tube(p, [(0, 0.86, -0.42), (0, 1.02, -0.05), (0, 0.92, 0.42), (0, 0.66, 0.62)], [0.24, 0.26, 0.18, 0.05])
    shell = np.minimum(skull, peak) + 0.012 * np.sin((y - z) * 22 + 2 * np.sin(x * 5))
    face = ball(p, (0, 0.40, -0.72), (0.70, 0.74, 0.98))
    hood = np.maximum(np.maximum(shell, -(shell + 0.055)), -face)
    k.add(np.maximum(hood, -0.02 - y) * 0.85, cloth, 0.015)
    k.paint(0.9 * (np.abs(face - 0.03) < 0.045) * (hood < 0.03), lining)
    k.add(np.maximum(np.abs(face - 0.01) - 0.016, np.abs(shell + 0.01) - 0.030), lead, 0.006)

    # 머리 뒤의 기우는 달. 무쇠를 두드려 만들었고 열두 눈금이 있다.
    q = p - v(0, 1.02, 0.36)
    r = np.hypot(q[:, 0], q[:, 1])
    moon = np.maximum(r - 0.72, 0.60 - np.hypot(q[:, 0] - 0.24, q[:, 1] - 0.10))
    k.add(np.maximum(moon, np.abs(q[:, 2]) - 0.035) * 0.9 + 0.006 * noise(p, 0.05), k.mix(0x2E2A34, 0x9A92A4, 0.10), 0.01)
    for i in range(7):
        t = math.pi * 0.62 + i * 0.32
        k.add(tube(p, [(0.72 * math.cos(t), 1.02 + 0.72 * math.sin(t), 0.36), (0.86 * math.cos(t), 1.02 + 0.86 * math.sin(t), 0.36)], [0.022, 0.006]), lead, 0.006)
    k.add(tube(p, [(0, 0.55, 0.62), (0, 0.80, 0.44), (-0.40, 0.60, 0.38)], [0.04, 0.035, 0.03]), iron, 0.01)

    # 가슴을 엇갈려 묶은 사슬과 가운데의 자물쇠
    for s in (-1, 1):
        k.add(tube(p, [(s * 0.52, 0.42, -0.24), (s * 0.30, 0.10, -0.56), (0, -0.10, -0.64), (-s * 0.34, -0.34, -0.60), (-s * 0.62, -0.46, -0.34)], [0.036] * 5) + 0.013 * np.sin((y * 1.0 + x * s) * 62), iron, 0.006)
    k.add(box(p, (0, -0.14, -0.68), (0.115, 0.10, 0.05), 0.02), k.mix(0x5A4420, 0xB08C48, 0.06), 0.008)
    k.add(np.maximum(ring(p, (0, -0.03, -0.68), (0, 0, 1), 0.070, 0.018), -0.04 - y), iron, 0.006)
    k.cut(np.maximum(np.minimum(np.hypot(x, y + 0.12) - 0.022, np.maximum(np.abs(x) - 0.010, np.abs(y + 0.16) - 0.035)), z + 0.70), 0x050406)

    # 어깨에서 늘어뜨린 밀랍 도장 띠
    for s, long in ((-0.42, 0.44), (-0.30, 0.56), (0.44, 0.50)):
        k.add(np.maximum(np.maximum(np.abs(x - s - 0.02 * np.sin(y * 11)) - 0.040, np.abs(z + 0.56 + 0.10 * (0.2 - y) * (y < 0.2)) - 0.014), np.maximum(y - 0.18, 0.18 - long - y)), k.mix(0x4A0A10, 0x8C2426, 0.08), 0.004)
        k.add(ball(p, (s, 0.06, -0.60), (0.15, 0.15, 0.07)) + 0.007 * np.sin(np.arctan2(y - 0.06, x - s) * 7), wax, 0.006)

    # 등에 쌓아 묶은 장부와 어음을 넣은 가죽 통들
    for i, (dx, half, tone) in enumerate(((0.02, 0.46, (0x2A0C10, 0x6A2226)), (-0.04, 0.42, (0x18141E, 0x4A4258)), (0.03, 0.44, (0x2A1C10, 0x6A4A2C)), (0.0, 0.38, (0x1C1024, 0x4A2E5A)), (-0.03, 0.40, (0x2A0C10, 0x6A2226)))):
        at = (dx, -0.62 + 0.23 * i, 1.00 + 0.02 * (i % 2))
        k.add(box(p, at, (half, 0.105, 0.23), 0.015), k.mix(*tone, 0.05), 0.006)
        k.add(box(p, at, (half + 0.006, 0.078, 0.215), 0.005), page, 0.004)
    for s in (-0.28, 0.28):
        k.add(np.maximum(np.abs(np.maximum(np.abs(y + 0.12) - 0.66, np.abs(z - 1.0) - 0.27)) - 0.026, np.abs(x - s) - 0.032) + 0.010 * np.sin((y + z) * 60), iron, 0.006)
    for (bx, bz, lean), tone in zip(((-0.50, 0.92, -0.26), (0.48, 0.96, 0.22), (0.62, 0.78, 0.40)), ((0x3A2414, 0x7A5230), (0x2A2430, 0x5E5468), (0x3A2414, 0x7A5230))):
        end = v(bx + lean, 1.16 - abs(lean) * 0.4, bz + 0.05)
        k.add(tube(p, [(bx, -0.30, bz), end], [0.095, 0.095]), k.mix(*tone, 0.06), 0.008)
        k.add(tube(p, [end, end + v(lean * 0.16, 0.16, 0)], [0.060, 0.060]), page, 0.006)
        k.add(ring(p, end - v(lean * 0.05, 0.05, 0), (lean, 1.4, 0.05), 0.10, 0.018), lead, 0.004)
    # 지팡이에 건 등의 쇠틀. 자리는 모리의 등과 같다.
    lamp = p - v(1.07, 0.58, -0.54)
    r = np.hypot(lamp[:, 0], lamp[:, 2])
    k.add(ring(p, (1.07, 0.90, -0.54), (1, 0, 0), 0.045, 0.010), iron, 0.004)
    k.add(np.maximum(r - 0.15 + 0.7 * np.maximum(lamp[:, 1] - 0.18, 0), np.maximum(0.17 - lamp[:, 1], lamp[:, 1] - 0.32)) * 0.7, iron, 0.006)
    k.add(lathe(lamp, [(0.03, -0.32), (0.13, -0.20), (0.14, -0.16), (0.02, -0.16)]), iron, 0.006)
    for i in range(5):
        t = math.tau * i / 5
        k.add(tube(lamp, [(0.12 * math.cos(t), -0.18, 0.12 * math.sin(t)), (0.16 * math.cos(t), 0, 0.16 * math.sin(t)), (0.12 * math.cos(t), 0.19, 0.12 * math.sin(t))], [0.013] * 3), iron, 0.004)


geumeum.eyes = 0xFF5030
geumeum.tones = ((0x0C0A10, 0x342C3C, 0.2), (0x1A141E, 0x54465E, 0.08), (0x6A5E72, 0xB8AEBE, 0.05))


# ---- 마루의 보관소

WINE = (0x1E0A10, 0x5A2430, 0.12)


def trunk_stand(k):
    """마루의 상. 찾아가지 않은 여행 궤짝에 접은 외투를 깔았다."""
    p = k.p
    x, y, z = p.T
    hide = k.mix(0x20140E, 0x5E3E28, 0.12)
    k.add(box(p, (0, -0.12, 0), (0.80, 0.36, 0.52), 0.05) + 0.008 * noise(p, 0.10) + 0.012 * smooth(0.012, 0.0, np.abs(y - 0.02)), hide, 0.01)
    k.paint(0.8 * smooth(0.012, 0.004, np.abs(y - 0.02)), 0x080605)
    k.paint(0.5 * smooth(0.35, 0.8, noise(p, 0.2)), 0x7E6248)
    brass, iron = k.mix(*BRASS), k.mix(*IRON)
    for s in (-0.46, 0.46):
        k.add(np.maximum(box(p, (s, -0.12, 0), (0.062, 0.378, 0.538), 0.02), -box(p, (0, -0.12, 0), (0.78, 0.34, 0.50))), k.mix(0x140C08, 0x3C281A, 0.05), 0.006)
        k.add(np.maximum(box(p, (s, -0.02, 0.55), (0.085, 0.07, 0.025), 0.01), -box(p, (s, -0.02, 0.56), (0.05, 0.035, 0.05))), brass, 0.004)
    for sx in (-1, 1):
        for sy in (-0.45, 0.21):
            for sz in (-1, 1):
                k.add(ball(p, (sx * 0.77, sy, sz * 0.49), (0.18, 0.18, 0.18)), brass, 0.006)
        k.add(tube(p, [(sx * 0.80, -0.14, -0.16), (sx * 0.90, -0.10, -0.08), (sx * 0.90, -0.10, 0.08), (sx * 0.80, -0.14, 0.16)], [0.026] * 4), iron, 0.01)
    # 주소를 적어 붙였다가 떼지 못한 종이들
    for at, half, tilt in (((0.02, -0.16), (0.15, 0.10), 0.12), ((-0.20, -0.33), (0.10, 0.07), -0.3), ((0.22, -0.34), (0.11, 0.06), 0.2)):
        u, w = (x - at[0]) * math.cos(tilt) + (y - at[1]) * math.sin(tilt), (y - at[1]) * math.cos(tilt) - (x - at[0]) * math.sin(tilt)
        k.paint(0.8 * (z > 0.45) * smooth(0.01, 0.0, np.maximum(np.abs(u) - half[0], np.abs(w) - half[1]) + 0.02 * noise(p, 0.05)), k.mix(0x7A6A50, 0xBCAA84, 0.06))
    # 위에 깐 외투. 한쪽 소매가 앞으로 흘렀다.
    fold = 0.020 * np.sin(x * 15 + 3 * np.sin(z * 4)) + 0.010 * noise(p, 0.09)
    cloth = k.mix(*WINE) * (0.9 + 0.2 * np.sin(x * 200) * np.sin(z * 200))[:, None]
    k.add(box(p, (0.02, 0.285, 0.0), (0.72, 0.040, 0.48), 0.03) + fold, cloth, 0.02)
    k.add(tube(p, [(0.40, 0.30, 0.30), (0.52, 0.27, 0.56), (0.55, -0.08, 0.62), (0.52, -0.30, 0.61)], [0.12, 0.10, 0.085, 0.10]) + fold * 0.6, cloth, 0.03)


def claim_tag(k):
    """옷걸이에 매단 보관표 꼴의 값표. 자줏빛 칠을 한 놋쇠 방패다."""
    p = k.p
    x, y, z = p.T
    post(k, (0x2E2014, 0x7A5C34, 0.08))
    wood = k.mix(0x2A1A0E, 0x7A5636, 0.05)
    k.add(tube(p, [(-0.86, 0.46, -0.02), (-0.48, 0.60, -0.03), (0, 0.72, -0.04), (0.48, 0.60, -0.03), (0.86, 0.46, -0.02)], [0.030, 0.045, 0.050, 0.045, 0.030]), wood, 0.02)
    k.add(tube(p, [(0, 0.72, -0.04), (0, 0.86, -0.04), (0.08, 0.95, -0.04), (0.17, 0.90, -0.04), (0.16, 0.82, -0.04)], [0.018] * 5), k.mix(*IRON) * 1.6, 0.006)
    edge = polygon(x, y, [(-0.82, -0.26), (-0.62, -0.44), (0.62, -0.44), (0.82, -0.26), (0.82, 0.30), (0.70, 0.42), (-0.70, 0.42), (-0.82, 0.30)])
    k.add(np.maximum(np.abs(edge) - 0.045, np.abs(z) - 0.050) * 0.9, k.mix(*BRASS), 0.008)
    k.add(np.maximum(edge, np.abs(z) - 0.022) * 0.9, k.mix(0x16070B, 0x34121C, 0.25), 0.004)
    k.paint(0.7 * (z > 0) * smooth(0.010, 0.004, np.abs(edge + 0.085)), 0xA98444)
    k.paint(0.5 * smooth(0.45, 0.8, noise(p, 0.10)) * (edge > -0.08), 0x35584C)
    for s in (-0.56, 0.56):
        k.add(tube(p, [(s, 0.42, 0.0), (s, 0.57, -0.02)], [0.014, 0.014]), k.mix(*BRASS), 0.004)


APSE, BEAM, HOIST = (12.6, -0.6), (12.4, -1.7), (9.9, -0.9)
PEGS = (2.793, 2.269, 1.745, 1.222, 0.698)


def robe_floor(k):
    """보관소의 바닥. 반원 안은 두 단 높다. 자리는 sim/src/shop.rs의 `robery`와 같다. 등불이 떨어지는 자리와 문장 앞은 놋쇠로 표시했다."""
    p = k.p
    x, y, z = p.T
    flags(k, [(0.1, 7.6), (0.1, -1.6), (5.7, -1.6), (7.0, -4.8), (7.4, -4.8), (7.4, -0.2), (20.4, -0.2), (20.4, 7.6)], 37, (0x2C2726, 0x7E746C), (0.8, 1.15), (0.9, 1.7))
    k.paint(0.30 * smooth(1.5, 0.4, np.abs(z - 2.6) + 0.4 * noise(p, 0.6)) * (y > -0.05), 0x948A80)
    r, a = np.hypot(x - APSE[0], z - APSE[1]), np.arctan2(-(z - APSE[1]), x - APSE[0])
    wall = np.maximum(polygon(x, z, [(5.7, 0.7), (5.7, -1.4), (7.0, -4.8), (9.6, -7.0), (12.6, -7.7), (15.6, -7.0), (18.0, -4.8), (19.0, -3.4), (20.4, 0.2), (20.4, 0.7)]), -9)
    band = np.floor(r / 0.92)
    beat = (a / math.tau) * (6 + 6 * band) + 0.31 * band
    n = np.floor(beat)
    joint = np.minimum((0.5 - np.abs(beat - n - 0.5)) * math.tau * r / (6 + 6 * band), (0.5 - np.abs(r / 0.92 - band - 0.5)) * 0.92)
    luck = (band * 0.37 + n * 0.618) % 1
    stone = rock(k, 0x3C3634, 0x9A8E82, 0.28) * (0.66 + 0.50 * luck)[:, None]
    # 디딤단 둘
    for edge, top in ((0.0, 0.14), (0.4, 0.28)):
        lip = np.maximum(np.maximum(wall, 6.4 + edge - x), np.maximum(z - 0.62 + edge, np.minimum(x - 18.0, z - 0.22)))
        k.add(np.maximum(lip + 0.012 * noise(p, 0.14) + 0.05 * smooth(0.65, 0.95, noise(p, 0.5)) * smooth(-0.2, 0.0, lip), np.maximum(y - top + 0.022 * smooth(0.028, 0.0, joint) + 0.010 * luck, -0.17 - y)), stone * (1 - 0.6 * smooth(0.03, 0.0, joint))[:, None], 0.01)
        k.paint(0.35 * smooth(0.10, 0.02, np.abs(lip + 0.06)) * (y > top - 0.05), 0xB8AC9C)
    # 등불의 자리. 흰 돌에 놋쇠 살이 뻗었다.
    brass = k.mix(0x4A3416, 0xB8904A, 0.12)
    q, t = np.hypot(x - BEAM[0], z - BEAM[1]), np.arctan2(z - BEAM[1], x - BEAM[0])
    on = (y > 0.2)
    k.paint(0.75 * on * smooth(1.62, 1.56, q), k.mix(0x8A8274, 0xD2C8B4, 0.3))
    ray = np.abs(((t / math.tau * 12) % 1) - 0.5) * math.tau / 12 * q
    k.paint(on * np.maximum(smooth(0.075, 0.055, np.abs(q - 1.60)), smooth(0.05, 0.03, np.abs(q - 0.52))), brass)
    k.paint(on * (q > 0.55) * (q < 1.45) * smooth(0.02, 0.0, ray - 0.09 * (1.45 - q) / 0.9), brass)
    q = np.hypot(x - HOIST[0], z - HOIST[1])
    k.paint(on * smooth(0.055, 0.035, np.abs(q - 0.80)), brass)
    k.paint(on * smooth(0.03, 0.015, np.abs(q - 0.66)), brass)
    for t in PEGS:
        q = np.hypot(x - APSE[0] - 5.2 * math.cos(t), z - APSE[1] + 5.2 * math.sin(t))
        k.paint(on * smooth(0.05, 0.03, np.abs(q - 0.52)), brass)
    k.paint(0.55 * on * smooth(5.2, 6.4, r + 0.5 * noise(p, 0.6)), 0x15110F)


def apse_bay(k):
    """반원 벽의 한 면. 폭 4, 높이 10이고 z=0이 겉면이다. 얕은 벽감에 외투를 걸 고리가 있고, 그 위에 문장을 박을 둥근 자리가 있다."""
    p = k.p
    x, y, z = p.T
    face, stone = ashlar(k, z, 0.53)
    back, dark = ashlar(k, z + 0.40, 0.19)
    hole = np.maximum(lancet(x, y, 1.22, 3.5, 1.25), 0.95 - y)
    slit = np.maximum(lancet(x, y, 0.42, 8.0, 1.4), 6.75 - y)
    k.add(slabbed(k, np.maximum(face, -np.minimum(hole, slit))), stone * v(1.02, 0.98, 0.96), 0.005)
    # 벽감 속은 자줏빛 천을 댄 널이다.
    k.add(np.maximum(np.maximum(z + 0.34 + 0.020 * np.abs(np.sin(x * 9.5)), -0.60 - z), np.maximum(hole - 0.15, -0.3 - y)), k.mix(*WINE) * (0.62 + 0.30 * np.abs(np.sin(x * 9.5)))[:, None], 0.005)
    k.add(np.maximum(np.maximum(back + 0.1, -0.8 - z), slit - 0.15), k.mix(0x0C1018, 0x26303E, 0.3), 0.005)
    trim = rock(k, 0x3A3430, 0xA0948A, 0.2)
    k.add(np.maximum(np.maximum(np.abs(hole - 0.13) - 0.13, np.abs(z - 0.05) - 0.17), 0.80 - y) + 0.012 * noise(p, 0.12), trim, 0.01)
    k.add(np.maximum(np.abs(slit - 0.09) - 0.08, np.abs(z - 0.03) - 0.10), trim * 0.9, 0.01)
    k.add(np.maximum(np.abs(x) - 1.50, np.maximum(np.abs(y - 0.88) - 0.10, np.abs(z - 0.02) - 0.30)) + 0.014 * noise(p, 0.12), trim, 0.01)
    for h, out in ((0.30, 0.10), (6.1, 0.18), (6.32, 0.10), (9.7, 0.2)):
        k.add(np.maximum(np.abs(x) - 2.0, np.maximum(np.abs(y - h) - 0.12, np.abs(z - 0.02) - out)) + 0.016 * noise(p, 0.12), trim, 0.02)
    # 외투를 거는 가로대와 고리, 문장의 둥근 자리
    k.add(tube(p, [(-1.1, 3.32, -0.24), (1.1, 3.32, -0.24)], [0.055, 0.055]), k.mix(*OAK), 0.01)
    k.add(tube(p, [(0, 3.32, -0.24), (0, 3.34, 0.02), (0, 3.22, 0.14), (0, 3.30, 0.24)], [0.045, 0.040, 0.034, 0.020]), k.mix(*BRASS), 0.01)
    k.add(np.maximum(np.hypot(x, y - 4.42) - 0.74, np.abs(z + 0.10) - 0.16) + 0.012 * noise(p, 0.12), trim, 0.01)
    grime(k)


def apse_rib(k):
    """반원 벽의 모서리에서 가는 기둥으로 올라와 천장의 이맛돌로 모이는 갈빗대. +z가 방의 안쪽이고 이맛돌은 z=6.6이다."""
    p = k.p
    x, y, z = p.T
    stone = rock(k, 0x34302E, 0x948A80, 0.24)
    path = [(0, 6.3 + 3.7 * math.sin(t), 0.12 + 6.48 * (1 - math.cos(t))) for t in np.linspace(0, math.pi / 2, 12)]
    joint = 0.02 * smooth(0.04, 0.0, np.abs((np.where(y < 6.3, y, z * 0.9 + y) / 0.7) % 1 - 0.5) * 0.7)
    for off, wide in ((0.0, 0.17), (-0.15, 0.085), (0.15, 0.085)):
        k.add(tube(p, [(off, -0.3, 0.12 - abs(off) * 0.6)] + [(off, b, c - abs(off) * 0.6) for _, b, c in path], [wide] * 13) + joint + 0.010 * noise(p, 0.12), stone, 0.02)
    for low, high, wide in ((-0.3, 0.55, 0.34), (0.55, 0.70, 0.28), (6.0, 6.16, 0.28), (6.16, 6.42, 0.36)):
        k.add(np.maximum(np.hypot(x, z - 0.10) - wide, np.maximum(low - y, y - high)) + 0.012 * noise(p, 0.12), stone, 0.02)


def robe_wall(k):
    """못이 줄지어 박힌 보관소의 옆벽 한 칸. 폭 4, 높이 10이고 z=0이 겉면이다. 아래는 참나무 널이고 번호표가 매달렸다."""
    p = k.p
    x, y, z = p.T
    face, stone = ashlar(k, z, 0.61)
    k.add(slabbed(k, face), stone * v(1.02, 0.97, 0.95), 0.005)
    panel = np.maximum(np.maximum(np.abs(x) - 2.0, np.abs(z - 0.05) - 0.12), np.maximum(-0.3 - y, y - 3.5))
    planks(k, panel, x + 2.0, 0.40, 1, (0x20140C, 0x62442C, 0.05))
    oak = k.mix(0x180F09, 0x503622, 0.05)
    for h, tall, out in ((0.12, 0.16, 0.22), (2.02, 0.09, 0.22), (3.16, 0.09, 0.22), (3.52, 0.07, 0.34)):
        k.add(np.maximum(np.abs(x) - 2.0, np.maximum(np.abs(y - h) - tall, np.abs(z) - out)) + 0.005 * grain(k, 0), oak, 0.008)
    brass = k.mix(*BRASS)
    for i in range(6):
        cx = -1.65 + 0.66 * i
        for h in (2.02, 3.16):
            k.add(tube(p, [(cx, h, 0.18), (cx, h - 0.03, 0.36), (cx, h + 0.09, 0.44)], [0.030, 0.026, 0.034]), brass, 0.008)
        if i % 5 != 2:
            k.add(np.maximum(np.hypot(x - cx, y - 1.80) - 0.085, np.abs(z - 0.27) - 0.012), brass, 0.004)
            k.add(tube(p, [(cx, 2.00, 0.34), (cx, 1.87, 0.28)], [0.007, 0.007]), brass, 0.003)
    k.add(np.maximum(np.abs(x) - 2.0, np.maximum(np.abs(y - 6.2) - 0.13, np.abs(z - 0.04) - 0.18)) + 0.02 * noise(p, 0.12), rock(k, 0x3A3430, 0x82786C, 0.2), 0.02)
    k.paint(0.5 * smooth(0.25, 0.7, noise(p * v(1, 0.10, 1), 0.30)) * (y > 3.6), 0x141213)


def robe(p, tones, k, long=1.72):
    """옷걸이에 걸린 외투 하나의 (거리, 빛깔). 고리의 꼭대기가 원점이고 +z가 앞이다."""
    x, y, z = p.T
    a = np.arctan2(z, x)
    body = lathe(p, [(0.05, -0.20), (0.24, -0.23), (0.42, -0.34), (0.40, -0.62), (0.37, -0.90), (0.44, -1.30), (0.50, -long), (0.05, -long)], 0.46, 9, 0.045, -0.5, -long)
    body = np.maximum(body, -long + 0.05 * np.sin(a * 7) + 0.04 * np.abs(np.sin(a * 13 + 1)) - y)
    sleeves = np.minimum(*(tube(p, [(s * 0.36, -0.36, 0.0), (s * 0.50, -0.70, 0.04), (s * 0.52, -1.12, 0.09)], [0.115, 0.105, 0.120]) for s in (-1, 1)))
    d = np.minimum(body, sleeves) + 0.010 * np.sin(y * 16 + x * 9) * smooth(-0.3, -0.9, y) + 0.006 * noise(p, 0.06)
    cloth = k.mix(*tones) * (1 + 0.10 * np.sin(x * 190) * np.sin(y * 190))[:, None]
    return d, cloth


def lost_coat(k):
    """찾아가지 않은 외투. 옷걸이의 고리 꼭대기가 원점이고 1.75 밑까지 내려온다. +z가 앞이다. 빛깔은 게임이 입힌다."""
    p = k.p
    x, y, z = p.T
    d, cloth = robe(p, (0x625C54, 0x9A9284, 0.35), k)
    k.add(d, cloth, 0.01)
    on = (d < 0.03) * (z > 0)
    k.paint(0.85 * on * smooth(0.018, 0.006, np.abs(x + 0.03 + 0.03 * np.sin(y * 5))) * (y < -0.42), 0x14110F)
    k.paint(0.8 * (d < 0.03) * smooth(0.030, 0.015, np.abs(y + 1.03)) * (np.abs(x) > 0.38), 0x2A241E)
    # 젖힌 깃과 어깨에 덧댄 짧은 망토
    cape = lathe(p, [(0.05, -0.17), (0.26, -0.20), (0.47, -0.36), (0.55, -0.66), (0.50, -0.67), (0.05, -0.30)], 0.52, 11, 0.030, -0.3, -0.66)
    k.add(np.maximum(cape, 0.10 * (y < -0.30) * smooth(-0.30, -0.5, y) - np.where(z > 0, np.abs(x), 9)), cloth * 0.85, 0.01)
    for s in (-1, 1):
        k.add(np.maximum(polygon(x * s, y, [(0.02, -0.40), (0.20, -0.16), (0.30, -0.26), (0.17, -0.56)]), np.abs(z - 0.20 - 0.06 * (-0.3 - y)) - 0.030), cloth * 1.2, 0.01)
    for i in range(4):
        k.add(ball(p, (0.06, -0.62 - 0.20 * i, 0.185 + 0.012 * i), (0.06, 0.06, 0.05)), k.mix(*BRASS), 0.004)
    k.add(tube(p, [(-0.40, -0.31, 0), (0, -0.17, 0), (0.40, -0.31, 0)], [0.022, 0.030, 0.022]), k.mix(*OAK), 0.01)
    k.add(tube(p, [(0, -0.17, 0), (0, -0.08, 0), (0.055, -0.03, 0), (0.0, 0.0, 0), (-0.045, -0.035, 0)], [0.013] * 5), k.mix(*IRON) * 1.6, 0.004)


def crest(k):
    """문장의 바탕. 반지름 0.62의 둥근 쇠판이고 +z를 본다."""
    p = k.p
    x, y, z = p.T
    r, a = np.hypot(x, y), np.arctan2(y, x)
    k.add(np.maximum(r - 0.56, np.abs(z) - 0.05), k.mix(0x14100F, 0x342A28, 0.2), 0.01)
    k.add(np.maximum(np.abs(r - 0.56) - 0.055, np.abs(z - 0.02) - 0.075) + 0.008 * np.cos(a * 36), k.mix(*BRASS), 0.008)
    return x, y, z, r, a


def crest_wind(k):
    """정원의 문장. 바람에 도는 다섯 잎 꽃이다."""
    x, y, z, r, a = crest(k)
    for i in range(5):
        t = math.pi / 2 + math.tau * i / 5
        c, s = math.cos(t), math.sin(t)
        u, w = (x * c + y * s) - 0.25, (y * c - x * s) + 0.10 * (r - 0.1)
        k.add(np.maximum(np.hypot(u / 0.21, w / 0.135) - 1, 0) * 0.12 + np.abs(z - 0.09) - 0.045, k.mix(0x9A78B4, 0xF0DCF4, 0.10) * (0.75 + 0.6 * np.clip(r, 0, 0.5))[:, None], 0.006)
        t += math.pi / 5
        k.add(ball(k.p, (0.41 * math.cos(t), 0.41 * math.sin(t), 0.07), (0.17, 0.17, 0.07)), k.mix(0x2C4A1C, 0x82A44C, 0.05), 0.01)
    k.add(ball(k.p, (0, 0, 0.14), (0.19, 0.19, 0.12)), k.mix(0x9A6A1C, 0xF0C050, 0.04), 0.01)


def crest_gear(k):
    """시계탑의 문장. 톱니바퀴와 두 바늘이다."""
    x, y, z, r, a = crest(k)
    brass = k.mix(0x8A5A1C, 0xF0B850, 0.06)
    k.add(np.maximum(np.maximum(r - 0.40 - 0.055 * np.clip(np.cos(a * 10) * 2.5, -1, 1), 0.27 - r), np.abs(z - 0.10) - 0.05) * 0.85, brass, 0.006)
    for t, long, wide in ((math.pi / 2, 0.25, 0.028), (0.3, 0.18, 0.036)):
        k.add(tube(k.p, [(0, 0, 0.12), (long * math.cos(t), long * math.sin(t), 0.12)], [wide, wide * 0.6]), k.mix(0xB8AC90, 0xF0E6CC, 0.05), 0.004)
    k.add(ball(k.p, (0, 0, 0.13), (0.13, 0.13, 0.10)), brass, 0.006)


def crest_crystal(k):
    """온실의 문장. 부챗살로 선 수정 다섯이다."""
    crest(k)
    for t, long in ((0.0, 0.76), (0.50, 0.62), (-0.50, 0.62), (0.98, 0.44), (-0.98, 0.44)):
        k.add(shard(k.p, (0.05 * math.sin(t), -0.36, 0.09), (0.05 * math.sin(t) + long * math.sin(t), -0.36 + long * math.cos(t), 0.12), 0.080), k.mix(0x4A9CC4, 0xD8F6FF, 0.08), 0.004)


def crest_flame(k):
    """심장부의 문장. 심장을 품은 불꽃이다."""
    x, y, z, r, a = crest(k)
    outer = polygon(x, y, [(0.0, -0.42), (0.26, -0.34), (0.36, -0.10), (0.28, 0.16), (0.20, 0.06), (0.16, 0.28), (0.0, 0.46), (-0.04, 0.20), (-0.16, 0.30), (-0.20, 0.06), (-0.33, 0.14), (-0.36, -0.12), (-0.24, -0.34)])
    k.add(np.maximum(outer, np.abs(z - 0.09) - 0.05) * 0.9, k.mix(0xA02A10, 0xFF7A28, 0.10), 0.006)
    heart = np.minimum(np.minimum(np.hypot(x - 0.085, y + 0.10), np.hypot(x + 0.085, y + 0.10)) - 0.105, polygon(x, y, [(-0.175, -0.15), (0.0, -0.36), (0.175, -0.15), (0.0, -0.06)]))
    k.add(np.maximum(heart, np.abs(z - 0.14) - 0.05) * 0.9, k.mix(0xF0A030, 0xFFE8A0, 0.08), 0.006)


def crest_crown(k):
    """옥좌의 문장. 일곱 빛 구슬을 박은 왕관이다."""
    x, y, z, r, a = crest(k)
    gold = k.mix(0x9A6E1C, 0xFFD868, 0.06)
    k.add(np.maximum(polygon(x, y, [(-0.36, -0.28), (0.36, -0.28), (0.44, 0.20), (0.20, -0.02), (0.0, 0.34), (-0.20, -0.02), (-0.44, 0.20)]), np.abs(z - 0.09) - 0.05) * 0.9, gold, 0.006)
    k.add(np.maximum(np.maximum(np.abs(x) - 0.38, np.abs(y + 0.28) - 0.055), np.abs(z - 0.11) - 0.06), gold * 1.1, 0.008)
    for (cx, cy), tone in zip(((-0.44, 0.23), (-0.24, -0.27), (-0.08, -0.27), (0.0, 0.37), (0.08, -0.27), (0.24, -0.27), (0.44, 0.23)), (0xFF5A4A, 0xFF9A3A, 0xFFE24A, 0x5AD86A, 0x4AC0F0, 0x5A6AF0, 0xB45AF0)):
        k.add(ball(k.p, (cx, cy, 0.15), (0.12, 0.12, 0.10)), tone, 0.004)


def lamp_crane(k):
    """흔적을 비추는 등. 기둥은 원점에 섰고 팔이 -x로 2.6 뻗어 갓이 달린 등을 매단다. 줄은 게임이 매단다."""
    p = k.p
    x, y, z = p.T
    iron, brass = k.mix(*IRON) * 1.3, k.mix(*BRASS)
    k.add(lathe(p, [(0.36, 0.0), (0.36, 0.10), (0.22, 0.22), (0.13, 0.36), (0.085, 0.8), (0.075, 2.2), (0.13, 2.28), (0.075, 2.38), (0.070, 4.0), (0.12, 4.08), (0.03, 4.36), (0.01, 4.40)]), iron, 0.01)
    k.add(tube(p, [(0.35, 3.72, 0), (0, 3.95, 0), (-1.4, 4.10, -0.1), (-2.6, 3.92, -0.2)], [0.03, 0.055, 0.050, 0.040]), iron, 0.02)
    k.add(tube(p, [(0, 2.9, 0), (-0.36, 3.10, -0.03), (-0.70, 3.55, -0.05), (-1.1, 4.02, -0.08)], [0.040, 0.034, 0.034, 0.028]), iron, 0.02)
    k.add(ring(p, (-0.36, 3.62, -0.03), (0, 0, 1), 0.20, 0.026), iron, 0.01)
    q = p - v(-2.6, 0, -0.2)
    k.add(tube(q, [(0, 3.92, 0), (0, 3.60, 0)], [0.022, 0.030]), iron, 0.01)
    r = np.hypot(q[:, 0], q[:, 2])
    hood = 0.10 + 0.52 * np.clip((3.62 - y) / 0.52, 0, 1) ** 0.8
    k.add(np.maximum(np.abs(r - hood) - 0.028, np.maximum(3.10 - y, y - 3.62)) * 0.7 + 0.004 * noise(p, 0.05), brass, 0.01)
    k.paint(0.7 * smooth(0.3, 0.7, noise(p, 0.14)) * (r < 0.8) * (y < 3.7) * (y > 3.0), 0x35584C)
    k.paint(0.9 * (r < hood - 0.012) * (y < 3.6) * (y > 3.09) * (r < 0.62), 0xE8D8A8)
    k.add(ball(p, (-2.6, 3.32, -0.2), 0.24), k.mix(0xB8A880, 0xFFF0C8, 0.05), 0.01)


def pull_cord(k):
    """등불의 줄. 원점에 매달려 1.25를 내려오고 끝에 고리 손잡이와 술이 달렸다."""
    p = k.p
    x, y, z = p.T
    k.add(tube(p, [(0, 0, 0), (0, -0.92, 0)], [0.022, 0.022]) + 0.006 * np.sin(y * 70 + np.arctan2(z, x)), k.mix(0x5A2018, 0xB8503C, 0.05), 0.004)
    k.add(ring(p, (0, -1.06, 0), (0, 0, 1), 0.125, 0.030), k.mix(*BRASS) * 1.2, 0.01)
    a = np.arctan2(z, x)
    k.add(lathe(p, [(0.01, -1.18), (0.05, -1.20), (0.075, -1.42), (0.01, -1.42)], 1.0, 9, 0.012, -1.2, -1.42), k.mix(0x7A2A20, 0xD8684C, 0.05), 0.006)


def tag_bunch(k):
    """마루의 지팡이에 매단 보관표 다발. 원점에 매달린다."""
    p = k.p
    x, y, z = p.T
    k.add(ring(p, (0, -0.13, 0), (0, 0, 1), 0.115, 0.016), k.mix(*IRON) * 1.5, 0.004)
    for i, (lean, long) in enumerate(((-0.62, 0.52), (-0.28, 0.70), (0.04, 0.60), (0.34, 0.74), (0.66, 0.50))):
        c, s = math.cos(lean), math.sin(lean)
        u, w = x * c + (y + 0.22) * s, -(y + 0.22) * c + x * s
        off = z - 0.035 * (i - 2)
        tag = np.maximum(np.maximum(np.hypot(u, w - long + 0.13) - 0.125, 0.032 - np.hypot(u, w - long + 0.21)), np.abs(off) - 0.012)
        k.add(tag * 0.9, k.mix(0x7A5A24, 0xE8C068, 0.06), 0.003)
        k.add(np.maximum(np.maximum(np.abs(u) - 0.008, np.abs(off) - 0.008), np.maximum(-w, w - long + 0.24)), k.mix(*IRON), 0.002)


def maru(k, hump):
    """마루. 흰 가발과 주름 깃에 자줏빛 예복을 입고, 찾아가지 않은 외투 넷을 어깨에 건 긴 가로대에 메었다. 지팡이의 보관표 다발은 게임이 흔든다."""
    p = k.p
    x, y, z = p.T
    a = np.arctan2(z, x)
    velvet, braid = k.mix(0x1E080E, 0x5E1E2C, 0.14), k.mix(0x5A4420, 0xC8A050, 0.05)
    powder, linen = k.mix(0x9A9282, 0xD8D0C0, 0.16) * (0.82 + 0.18 * np.sin(x * 46 + 1.5 * np.sin(y * 5)))[:, None], k.mix(0x8E8674, 0xD0C8B4, 0.14)
    nap = 0.004 * np.sin(x * 170) * np.sin(y * 170) + 0.005 * noise(p, 0.05)

    # 앞이 트이고 뒤로 길게 떨어지는 예복. 단과 앞섶에 빛바랜 금줄을 둘렀다.
    low = -0.34 - 0.62 * smooth(-0.25, 0.45, z)
    coat = np.maximum(np.maximum(hump - 0.085 + 0.016 * np.sin(a * 9) * smooth(0.2, -0.5, y), low - y), 0.10 + 0.30 * (0.2 - y) - np.where(z < -0.2, np.abs(x), 9))
    k.add(coat + nap, velvet, 0.02)
    k.paint(0.95 * (np.abs(coat) < 0.03) * smooth(0.040, 0.026, np.abs(y - low - 0.07)), braid)
    k.paint(0.95 * (np.abs(coat) < 0.03) * (z < -0.2) * smooth(0.036, 0.022, np.abs(np.abs(x) - 0.17 - 0.30 * (0.2 - y))), braid)
    # 속에 받친 바랜 조끼
    vest = np.maximum(np.maximum(hump - 0.055, np.abs(x) - 0.30 - 0.2 * (0.2 - y)), np.maximum(z + 0.2, np.maximum(-0.52 - 0.12 * np.abs(x) - y, y - 0.2)))
    k.add(vest, k.mix(0x6E6450, 0xB8AA88, 0.10), 0.01)
    for i in range(4):
        k.add(ball(p, (0.0, 0.02 - 0.13 * i, -0.575 + 0.012 * i), (0.06, 0.06, 0.05)), braid, 0.004)

    # 접시처럼 넓은 주름 깃 두 겹
    q = p - v(0, 0.10, -0.30)
    tip = math.radians(20)
    h, w = q[:, 1] * math.cos(tip) - q[:, 2] * math.sin(tip), q[:, 2] * math.cos(tip) + q[:, 1] * math.sin(tip)
    r, t = np.hypot(q[:, 0], w), np.arctan2(w, q[:, 0])
    for lift, wide in ((-0.055, 0.60), (0.055, 0.52)):
        wave = 0.040 * np.sin(t * 26) * smooth(0.25, wide, r)
        k.add(np.maximum(np.maximum(r - wide - 0.012 * np.cos(t * 26), 0.22 - r), np.abs(h - lift - wave) - 0.020) * 0.6, linen * (0.80 + 0.20 * np.sin(t * 26))[:, None], 0.006)

    # 흰 가발. 이마 위로 높이 부풀리고 양옆에 세 단으로 말았으며 뒤로 땋아 내렸다.
    comb = 0.012 * np.sin(x * 46 + 1.5 * np.sin(y * 5)) + 0.004 * noise(p * v(1, 0.3, 0.3), 0.05)
    top = np.minimum(ball(p, (0, 0.84, -0.20), (0.86, 0.56, 0.78)), ball(p, (0, 1.02, -0.28), (0.60, 0.44, 0.56)))
    k.add(np.maximum(top + comb, -ball(p, (0, 0.52, -0.72), (0.62, 0.42, 0.50))), powder, 0.02)
    k.add(ball(p, (0, 0.62, 0.06), (0.74, 0.74, 0.50)) + comb, powder, 0.04)
    for s in (-1, 1):
        for i in range(3):
            cy, cz, wide = 0.45 - 0.18 * i, -0.10 + 0.03 * i, 0.105
            u, w = y - cy, np.abs(z - cz)
            spin = np.hypot(u, x - s * (0.44 + 0.035 * i))
            k.add(np.maximum(spin - wide, w - 0.26) - 0.012 + 0.010 * np.sin(z * 60), powder * (0.95 - 0.06 * i), 0.01)
            k.cut(np.maximum(spin - 0.045, 0.22 - w), 0x4A443C)
    k.add(tube(p, [(0, 0.60, 0.28), (0, 0.50, 0.52), (0, 0.16, 0.78), (0, -0.10, 0.84)], [0.16, 0.10, 0.085, 0.02]) + 0.014 * np.sin(y * 42), powder, 0.02)
    k.add(np.maximum(polygon(np.abs(x), y, [(0.0, 0.46), (0.26, 0.60), (0.22, 0.34)]), np.abs(z - 0.56) - 0.030), k.mix(*WINE), 0.01)

    # 가슴에 늘인 직분의 사슬과 열쇠 메달
    links = tube(p, [(-0.46, 0.16, -0.42), (-0.26, -0.14, -0.62), (0, -0.28, -0.68), (0.26, -0.14, -0.62), (0.46, 0.16, -0.42)], [0.030] * 5)
    k.add(links + 0.012 * np.sin((x * 1.2 + np.abs(y)) * 58), braid * 1.1, 0.006)
    k.add(np.maximum(np.hypot(x, y + 0.42) - 0.135 - 0.012 * np.cos(np.arctan2(y + 0.42, x) * 12), np.abs(z + 0.70) - 0.028), braid * 1.2, 0.006)
    k.cut(np.maximum(np.minimum(np.hypot(x, y + 0.39) - 0.036, np.maximum(np.abs(x) - 0.014, np.abs(y + 0.45) - 0.055)), z + 0.71), 0x1A0A0C)

    # 어깨에 멘 긴 가로대와 거기 걸린 외투 넷. 멀리서도 이 윤곽으로 알아본다.
    oak = k.mix(0x24160C, 0x7A5636, 0.05)
    k.add(tube(p, [(-1.36, 0.98, 0.50), (-0.6, 1.06, 0.52), (0.6, 1.06, 0.52), (1.36, 0.98, 0.50)], [0.034, 0.050, 0.050, 0.034]) + 0.004 * grain(k, 0), oak, 0.01)
    for s in (-1, 1):
        k.add(ball(p, (s * 1.38, 0.98, 0.50), 0.13), braid, 0.01)
        k.add(tube(p, [(s * 0.34, 1.05, 0.52), (s * 0.40, 0.70, 0.40), (s * 0.42, 0.40, 0.10)], [0.035, 0.040, 0.045]), k.mix(0x20140C, 0x5A3C24, 0.05), 0.01)
    for at, tones, long in ((-1.18, (0x1A2026, 0x3E4852, 0.30), 1.62), (-0.86, (0x2A2618, 0x565034, 0.30), 1.50), (0.84, (0x2E221C, 0x5E483C, 0.30), 1.54), (1.17, (0x221E28, 0x4A4254, 0.30), 1.66)):
        # 옆으로 돌려 걸어 앞에서는 얇은 옷 여러 벌로 보인다.
        lean = 0.95 * math.copysign(1, at)
        q = p - v(at, 0.99, 0.51)
        q = np.stack([q[:, 0] * math.cos(lean) + q[:, 2] * math.sin(lean), q[:, 1], q[:, 2] * math.cos(lean) - q[:, 0] * math.sin(lean)], 1)
        d, cloth = robe(q / 0.92, tones, k, long)
        k.add(d * 0.92, cloth, 0.008)
        k.add(tube(p, [(at, 1.06, 0.51), (at, 0.80, 0.51)], [0.016, 0.016]), k.mix(*IRON) * 1.5, 0.004)
    k.add(ring(p, (1.07, 0.92, -0.54), (0, 0, 1), 0.045, 0.012), k.mix(*IRON), 0.004)


maru.eyes = 0xE0B860
maru.tones = ((0x1C090E, 0x481A24, 0.2), (0x5E574E, 0xB4AA9A, 0.08), (0x9A9488, 0xE6E0D4, 0.05))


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
    ("FrostStand", frost_stand, (-1.05, -0.6, -0.85), (1.05, 0.5, 0.85), 0.013, 6500),
    ("FrostTag", frost_tag, (-1.15, -2.2, -0.25), (1.15, 0.95, 0.25), 0.012, 4000),
    ("RingFloor", ring_floor, (-2.0, -0.42, -7.75), (22.0, 0.48, 8.6), 0.036, 60000),
    ("FrostBay", frost_bay, (-2.2, -0.45, -0.7), (2.2, 10.2, 0.75), 0.034, 15000),
    ("FrostPane", frost_pane, (-1.6, 1.4, -0.35), (1.6, 8.2, -0.05), 0.022, 3500),
    ("FrostRib", frost_rib, (-0.3, 6.3, -0.3), (0.3, 13.2, 9.6), 0.034, 3000),
    ("LyingMirror", lying_mirror, (-2.05, -0.12, -1.3), (2.05, 5.0, 0.45), 0.020, 17000),
    ("Shroud", shroud, (-1.25, -0.12, -1.15), (1.25, 3.2, 0.55), 0.018, 6500),
    ("OddChest", odd_chest, (-0.85, -0.12, -0.6), (0.85, 0.75, 0.6), 0.011, 6000),
    ("OddLid", odd_lid, (-0.85, -0.25, -0.12), (0.85, 0.75, 1.05), 0.011, 6000),
    ("OddTeeth", odd_teeth, (-0.8, -0.45, 0.1), (0.8, 0.2, 1.0), 0.010, 1500),
    ("FrostFork", frost_fork, (-0.25, -1.0, -0.25), (0.25, 0.1, 0.25), 0.007, 1500),
    ("DebtStand", debt_stand, (-1.0, -0.6, -0.8), (1.0, 0.5, 0.85), 0.013, 6500),
    ("DebtTag", debt_tag, (-1.1, -2.2, -0.25), (1.1, 0.85, 0.25), 0.012, 4000),
    ("ProwFloor", prow_floor, (-0.45, -0.25, -8.35), (22.35, 0.12, 7.85), 0.034, 46000),
    ("PactDais", pact_dais, (-2.45, -0.4, -2.45), (2.45, 0.1, 2.45), 0.022, 6000),
    ("PactAltar", pact_altar, (-1.9, -0.12, -0.6), (1.9, 1.2, 0.65), 0.016, 15000),
    ("WaxHand", wax_hand, (-0.45, -0.45, -0.15), (0.45, 0.45, 0.2), 0.009, 2500),
    ("DeedSheet", deed_sheet, (-1.7, -4.5, -0.3), (1.7, 0.1, 0.3), 0.018, 12000),
    ("DeedRod", deed_rod, (-2.2, -0.25, -0.25), (2.2, 0.25, 0.25), 0.012, 3000),
    ("VowWall", vow_wall, (-2.2, -0.45, -0.7), (2.2, 10.2, 0.5), 0.034, 14000),
    ("VowNiche", vow_niche, (-2.2, -0.45, -0.95), (2.2, 10.2, 0.5), 0.034, 14000),
    ("Seori", lambda k: mole(k, seori), (-1.5, -1.4, -1.5), (1.5, 2.1, 1.6), 0.0115, 40000),
    ("Geumeum", lambda k: mole(k, geumeum), (-1.5, -1.4, -1.5), (1.5, 2.1, 1.6), 0.0115, 40000),
    ("TrunkStand", trunk_stand, (-1.0, -0.6, -0.7), (1.0, 0.45, 0.8), 0.013, 7000),
    ("ClaimTag", claim_tag, (-1.0, -2.2, -0.25), (1.0, 1.05, 0.25), 0.012, 4000),
    ("RobeFloor", robe_floor, (-0.05, -0.25, -7.85), (20.55, 0.36, 7.75), 0.034, 60000),
    ("ApseBay", apse_bay, (-2.2, -0.45, -0.9), (2.2, 10.2, 0.5), 0.034, 15000),
    ("ApseRib", apse_rib, (-0.45, -0.55, -0.45), (0.45, 10.3, 6.95), 0.034, 7000),
    ("RobeWall", robe_wall, (-2.2, -0.45, -0.7), (2.2, 10.2, 0.6), 0.032, 14000),
    ("LostCoat", lost_coat, (-0.75, -1.95, -0.45), (0.75, 0.06, 0.45), 0.013, 4000),
    ("CrestWind", crest_wind, (-0.7, -0.7, -0.12), (0.7, 0.7, 0.3), 0.011, 4000),
    ("CrestGear", crest_gear, (-0.7, -0.7, -0.12), (0.7, 0.7, 0.3), 0.011, 4000),
    ("CrestCrystal", crest_crystal, (-0.7, -0.7, -0.12), (0.7, 0.7, 0.3), 0.011, 4000),
    ("CrestFlame", crest_flame, (-0.7, -0.7, -0.12), (0.7, 0.7, 0.3), 0.011, 4000),
    ("CrestCrown", crest_crown, (-0.7, -0.7, -0.12), (0.7, 0.7, 0.3), 0.011, 4000),
    ("LampCrane", lamp_crane, (-3.4, -0.1, -1.0), (0.55, 4.55, 0.6), 0.020, 9000),
    ("PullCord", pull_cord, (-0.25, -1.55, -0.2), (0.25, 0.08, 0.2), 0.010, 2000),
    ("TagBunch", tag_bunch, (-0.65, -1.1, -0.15), (0.65, 0.05, 0.15), 0.008, 2500),
    ("Maru", lambda k: mole(k, maru), (-1.75, -1.4, -1.5), (1.75, 1.6, 1.4), 0.0115, 46000),
]

# 얼굴에 심는 젊은 털과 센 털
FURS = {"Hangyeol": (0x1C1B20, 0x8C8880), "Seori": (0x3A4854, 0xB8C6D0), "Geumeum": (0x2A2230, 0x9A8EA2), "Maru": (0x6A645C, 0xD8D4CC)}

if __name__ == "__main__":
    out, *view = sys.argv[sys.argv.index("--") + 1:]
    only = os.environ.get("ONLY", "").split()
    for name, shape, *size in PARTS:
        if not only or name in only:
            sculpt(name, shape, *size)
            if name in FURS:
                fur(made[-1], False, *FURS[name])
    export(out)
    if view:
        picture(view[0], {o.name: (i * float(os.environ.get("GAP", 3.4)), 0) for i, o in enumerate(made)}, (0.35, 2.2))
