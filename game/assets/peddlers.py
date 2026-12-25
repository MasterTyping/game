"""모리의 형제들과 그 가게의 기물. 몸은 bosses.py의 mole을 함께 쓰고, 옷과 짐과 빛깔은 저마다 다르다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/peddlers.py -- \
    game/assets/peddlers.glb [미리보기.png [머그샷 폴더]]
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bosses import *

CLOTH, STRAW = (0x4E4638, 0xA89C80, 0.12), (0x3C3018, 0x8E7A4C, 0.05)


def jar(k, p, size, sealed):
    """바람을 담은 오지 단지. 원점은 바닥이고 어깨가 넓다. p는 단지에서 잰 자리다."""
    p = p / size
    r, y, a = np.hypot(p[:, 0], p[:, 2]), p[:, 1], np.arctan2(p[:, 2], p[:, 0])
    body = lathe(p, [(0.21, 0.0), (0.27, 0.05), (0.40, 0.34), (0.42, 0.50), (0.34, 0.68), (0.20, 0.77), (0.19, 0.83), (0.245, 0.88), (0.235, 0.92), (0.16, 0.91), (0.15, 0.78)])
    glaze = Clay(p).mix(0x2A3A36, 0x7E958A, 0.16)
    k.add((body + 0.004 * noise(p, 0.05)) * size, glaze, 0.004)
    on = k.d > body * size - 0.01
    # 유약이 흘러내리다 멎은 자리 밑으로는 거친 흙이 드러난다.
    k.paint(on * smooth(0.02, -0.02, y - 0.24 - 0.05 * np.sin(a * 5) - 0.03 * np.sin(a * 13)), Clay(p).mix(0x2E1D14, 0x6A4630, 0.08))
    # 어깨에 새긴 소용돌이
    k.paint(on * 0.7 * smooth(0.016, 0.006, np.abs((a / math.tau * 6 + y * 5) % 1 - 0.5) * 0.12) * (np.abs(y - 0.52) < 0.09), 0x141C1A)
    k.paint(on * smooth(0.012, 0.004, np.abs(np.abs(y - 0.52) - 0.10)), 0x141C1A)
    k.cut(np.maximum(r - 0.15, 0.55 - y) * size, 0x060807)
    if sealed:
        cap(k, p * size, size)


def cap(k, p, size):
    """주둥이를 덮어 끈으로 동여매고 밀랍으로 봉한 천."""
    p = p / size
    r, y, a = np.hypot(p[:, 0], p[:, 2]), p[:, 1], np.arctan2(p[:, 2], p[:, 0])
    frill = 0.030 * np.sin(a * 11) + 0.018 * np.sin(a * 19 + 1)
    hood = np.maximum(ball(p, (0, 0.86, 0), (0.58, 0.30, 0.58)), 0.86 - y)
    skirt = np.maximum(np.abs(r - 0.265 - 0.42 * np.maximum(0.80 - y, 0) - frill * smooth(0.84, 0.70, y)) - 0.018, np.maximum(y - 0.90, 0.66 + 0.02 * np.sin(a * 7) - y)) * 0.7
    k.add(np.minimum(hood, skirt) * size, Clay(p).mix(0x4E4634, 0xA89B78, 0.09), 0.01)
    k.add(ring(p, (0, 0.82, 0), (0, 1, 0), 0.272, 0.022) * size, 0x5A2018, 0.004)
    wax = ball(p, (0, 1.0, 0), (0.25, 0.10, 0.22)) + 0.012 * np.sin(a * 5)
    k.add(wax * size, Clay(p).mix(0x4A0E12, 0x8E2A26, 0.05), 0.008)
    for turn in (0.5, 2.6):
        end = v(math.cos(turn) * 0.40, 0.42, math.sin(turn) * 0.40)
        k.add(tube(p, [(math.cos(turn) * 0.27, 0.82, math.sin(turn) * 0.27), (math.cos(turn) * 0.40, 0.66, math.sin(turn) * 0.40), end * v(1.1, 1, 1.1)], [0.014, 0.013, 0.018]) * size, 0x5A2018, 0.003)


def dallae(k, hump):
    """달래. 빗질하지 않은 짚 도롱이에 바랜 머릿수건을 쓰고, 바람 단지를 얹은 지게를 졌다. 지팡이 끝의 바람개비는 게임이 돌린다."""
    p = k.p
    x, y, z = p.T
    a = np.arctan2(z, x)
    linen, wood, rope = k.mix(*CLOTH), k.mix(0x20140B, 0x5E4428, 0.05), k.mix(0x3A2A16, 0x84683C, 0.03)

    # 도롱이. 짚을 네 단으로 엮어 겹치고, 단마다 끝이 들쭉날쭉하다.
    fray = 0.030 * np.sin(a * 23) + 0.022 * np.sin(a * 41 + 1) + 0.016 * np.sin(a * 67 + 2)
    for n, low in enumerate((-0.52, -0.26, 0.0, 0.26)):
        wide = 0.065 + 0.075 * smooth(low + 0.36, low, y) + (0.10 - 0.02 * n) * smooth(0.0, -0.5, y)
        layer = np.maximum(np.maximum(hump - wide + 0.010 * np.sin(a * 58 + n) , low + fray - y), y - low - 0.42)
        # 앞은 여며지지 않아 외투가 보인다.
        layer = np.maximum(layer, 0.30 + 0.10 * (0.4 - y) - np.hypot(x, np.maximum(z + 0.98, 0) * 0.55))
        straw = k.mix(*STRAW) * (0.55 + 0.75 * smooth(low - 0.05, low + 0.30, y) * (0.75 + 0.25 * np.sin(a * 58 + n)))[:, None]
        k.add(layer * 0.8, straw, 0.006)
    # 어깨에 자란 이끼
    moss = smooth(0.1, 0.45, noise(p, 0.17) + 0.4 * noise(p, 0.05)) * smooth(0.05, 0.4, y) * smooth(-0.1, 0.15, z) * (hump < 0.2)
    k.paint(0.6 * moss, k.mix(0x26341A, 0x6A7A44, 0.05))

    # 목에 두 번 감아 수염 없는 턱을 가린 목도리와 늘어뜨린 끝
    scarf = k.mix(0x1A2616, 0x495A34, 0.10)
    for h, wide, thick in ((0.08, 0.40, 0.085), (0.19, 0.37, 0.075)):
        around = np.hypot(x, (z + 0.32) * 0.92) - wide + 0.02 * np.sin(a * 9 + h * 30)
        k.add(np.hypot(around, (y - h - 0.05 * np.sin(a * 2)) * 0.8) - thick, scarf, 0.03)
    k.add(tube(p, [(0.17, 0.06, -0.70), (0.22, -0.16, -0.78), (0.20, -0.46, -0.74), (0.24, -0.62, -0.76)], [0.075, 0.085, 0.10, 0.07]) + 0.012 * np.sin(y * 40 + x * 60), scarf, 0.03)

    # 이마를 감싸 뒤에서 묶은 머릿수건. 꼬리가 등으로 늘어진다.
    skull = ball(p, (0, 0.55, -0.24), (0.86, 0.72, 0.86))
    crease = 0.014 * np.sin((y * 1.0 - z * 0.7) * 34 + 2 * np.sin(x * 5))
    wrap = np.maximum(skull + crease, 0.60 + 0.34 * (z + 0.62) * (z > -0.62) - 0.34 * np.clip(z + 0.25, 0, 1) * 1.9 - y)
    k.add(wrap * 0.85, linen, 0.012)
    k.add(tube(p, [(-0.34, 0.66, -0.52), (0.0, 0.76, -0.68), (0.34, 0.66, -0.52), (0.42, 0.58, -0.22)], [0.045, 0.055, 0.045, 0.03]) + crease * 0.6, k.mix(0x3E2014, 0x84492A, 0.05), 0.012)
    k.add(tube(p, [(-0.34, 0.66, -0.52), (-0.42, 0.58, -0.22)], [0.045, 0.03]) + crease * 0.6, k.mix(0x3E2014, 0x84492A, 0.05), 0.012)
    k.add(ball(p, (0.40, 0.60, -0.14), (0.17, 0.15, 0.20)) + crease, linen, 0.02)
    for dx, dz in ((0.10, 0.02), (0.16, 0.14)):
        k.add(tube(p, [(0.42, 0.58, -0.12), (0.46 + dx, 0.46, -0.06 + dz), (0.50 + dx, 0.18, -0.02 + dz), (0.46 + dx, 0.02, 0.0 + dz)], [0.05, 0.06, 0.065, 0.03]) + crease, linen, 0.02)
    # 수건에 꽂은 달래꽃. 가는 줄기 끝에 둥근 꽃송이가 흔들린다.
    for i, (bx, ex, ey, ez, wide) in enumerate(((-0.22, -0.52, 1.20, -0.56, 0.17), (-0.15, -0.24, 1.32, -0.62, 0.20), (-0.27, -0.66, 0.98, -0.44, 0.13))):
        k.add(tube(p, [(bx, 0.72, -0.56), (bx * 1.15, 0.95 - 0.05 * i, -0.60), (ex, ey, ez)], [0.020, 0.015, 0.012]), k.mix(0x2C3A1C, 0x5E7638, 0.05), 0.006)
        q = p - v(ex, ey, ez)
        k.add(ball(p, (ex, ey, ez), wide) + 0.016 * np.sin(q[:, 0] * 90) * np.sin(q[:, 1] * 90) * np.sin(q[:, 2] * 90) * 2, k.mix(0x4C3A58, 0xA494AE, 0.05), 0.004)

    # 지게. 두 기둥과 가로대에 단지 셋을 밧줄로 묶었다.
    for s in (-1, 1):
        k.add(tube(p, [(s * 0.46, -0.98, 0.98), (s * 0.40, -0.1, 0.92), (s * 0.34, 0.9, 0.88), (s * 0.30, 1.66, 0.84)], [0.05, 0.046, 0.042, 0.034]) + 0.007 * np.sin(y * 30 + s), wood, 0.01)
        k.add(tube(p, [(s * 0.38, 0.70, 0.86), (s * 0.44, 0.76, 1.06), (s * 0.45, 0.88, 1.16)], [0.036, 0.032, 0.018]), wood, 0.02)
        k.add(tube(p, [(s * 0.34, 0.82, 0.84), (s * 0.44, 0.74, 0.30), (s * 0.46, 0.44, -0.24), (s * 0.44, 0.16, -0.42)], [0.030, 0.042, 0.046, 0.04]), rope, 0.01)
    for h, half in ((0.78, 0.42), (1.18, 0.36), (1.58, 0.33)):
        k.add(tube(p, [(-half, h, 0.87), (half, h + 0.02, 0.87)], [0.032, 0.032]) + 0.005 * np.sin(x * 40), wood, 0.008)
    k.add(np.maximum(np.maximum(np.abs(x) - 0.44, np.abs(y - 0.80) - 0.022), np.abs(z - 0.92) - 0.20), wood, 0.01)
    for (jx, jy, jz), size in (((-0.22, 0.82, 0.92), 0.46), ((0.23, 0.82, 0.94), 0.44), ((0.0, 1.22, 0.92), 0.40)):
        jar(k, p - v(jx, jy, jz), size, True)
    for h in (1.02, 1.40):
        k.add(ring(p, (0, h, 0.92), (0, 1, 0.05), 0.42 if h < 1.2 else 0.19, 0.014), rope, 0.004)

    # 허리에 찬 씨앗 주머니와 표주박
    for bx, bz, wide, tone in ((0.42, -0.58, 0.20, (0x4A2A1A, 0x8E5C34)), (0.58, -0.42, 0.17, (0x3A3E24, 0x7C8050))):
        k.add(ball(p, (bx, -0.44, bz), (wide, wide * 1.15, wide)) + 0.008 * np.sin(x * 60), k.mix(*tone, 0.06), 0.02)
        k.add(ring(p, (bx, -0.44 + wide * 0.48, bz), (0, 1, 0), wide * 0.24, 0.013), 0x2A1A10, 0.004)
    k.add(ball(p, (-0.52, -0.56, -0.56), (0.21, 0.23, 0.21)), k.mix(0x6A4C22, 0xB08A48, 0.07), 0.05)
    k.add(ball(p, (-0.52, -0.40, -0.55), (0.12, 0.16, 0.12)), k.mix(0x6A4C22, 0xB08A48, 0.07), 0.05)
    # 지팡이 끝에 바람개비를 꽂는 못
    k.add(tube(p, [(1.06, 1.06, -0.54), (1.07, 0.94, -0.60), (1.07, 0.94, -0.72)], [0.030, 0.026, 0.020]), k.mix(0x15161A, 0x43444A, 0.08), 0.01)


# 외투, 털, 센 털의 빛깔과 눈빛
dallae.eyes = 0xA8E070
dallae.tones = ((0x11180F, 0x38442C, 0.22), (0x2A1810, 0x6E4A30, 0.09), (0x5A4430, 0xB89A74, 0.05))


def wind_jar(k):
    """봉인을 뗀 단지. 원점은 바닥이다."""
    jar(k, k.p, 1.0, False)


def jar_cap(k):
    """단지의 봉인. 원점은 `WindJar`와 같다."""
    cap(k, k.p, 1.0)


def well(k):
    """마른 우물의 여덟모 돌 난간과 쇠살. 안쪽 반지름 0.95, 바깥 1.4, 높이 0.75다."""
    p = k.p
    x, y, z = p.T
    r, a = np.hypot(x, z), np.arctan2(z, x)
    # 여덟모의 변까지 잰 거리
    side = np.abs((a / (math.tau / 8) + 0.5) % 1 - 0.5) * math.tau / 8
    flat = r * np.cos(side)
    stone = k.mix(0x3A3E40, 0x8A8E88, 0.22)
    for n, (low, high, bulge) in enumerate(((-0.4, 0.20, 0.03), (0.22, 0.42, 0.0), (0.44, 0.60, 0.0))):
        # 줄마다 어긋나게 쌓은 돌. 이음매가 패어 있다.
        beat = (a / math.tau * 16 + 0.5 * (n % 2)) % 1
        joint = 0.022 * smooth(0.05, 0.0, np.minimum(beat, 1 - beat))
        course = np.maximum(np.maximum(flat - 1.34 - bulge, 0.97 - flat), np.maximum(low - y, y - high))
        k.add(course - 0.010 + joint + 0.012 * noise(p, 0.10) + 0.006 * noise(p, 0.035), stone * (0.85 + 0.3 * ((np.floor(a / math.tau * 16 + 0.5 * (n % 2)) * 0.37 + n * 0.21) % 1))[:, None], 0.01)
    coping = np.maximum(np.maximum(flat - 1.44, 0.90 - flat), np.abs(y - 0.68) - 0.055)
    beat = (a / math.tau * 8) % 1
    k.add(coping - 0.018 + 0.03 * smooth(0.03, 0.0, np.minimum(beat, 1 - beat)) + 0.014 * noise(p, 0.12) + 0.05 * smooth(0.55, 0.8, noise(p, 0.30)) * smooth(1.30, 1.44, flat), k.mix(0x4A4E4C, 0xA4A69C, 0.25), 0.01)
    # 이끼와, 오래 문질린 안쪽 모서리
    moss = smooth(0.0, 0.5, noise(p, 0.28) + 0.5 * noise(p, 0.07)) * smooth(0.75, 0.0, y)
    k.paint(0.75 * moss, k.mix(0x1C2814, 0x54643A, 0.05))
    # 녹슨 쇠살. 안을 들여다볼 수 있게 성기다.
    iron = k.mix(0x14110F, 0x5A3A26, 0.06)
    for i in range(-2, 3):
        reach = math.sqrt(1.0 - (i * 0.36) ** 2)
        k.add(tube(p, [(i * 0.36, 0.70, -reach), (i * 0.36, 0.71, reach)], [0.026, 0.026]) + 0.004 * noise(p, 0.03), iron, 0.01)
        if i % 2 == 0:
            k.add(tube(p, [(-reach, 0.735, i * 0.36), (reach, 0.735, i * 0.36)], [0.022, 0.022]) + 0.004 * noise(p, 0.03), iron, 0.01)


def paving(k):
    """우물을 겹겹이 두른 판석의 네 쪽 가운데 하나. 윗면은 0이고 돌려 이으면 맞물린다. 삼백 년 밟혀 저마다 꺼지고 금이 갔다."""
    p = k.p
    x, y, z = p.T
    r, a = np.hypot(x, z), np.arctan2(z, x) / (math.pi / 2)
    luck = np.random.default_rng(23)
    height, color = np.full(len(p), -0.09, np.float32), np.tile(rgb(0x181B16), (len(p), 1))
    # 무늬는 돌리면 어긋나므로 이웃한 쪽과 맞닿는 데서 잦아들게 한다.
    calm = smooth(0.02, 0.5, np.minimum(np.abs(x), np.abs(z)))
    grain = lambda size: calm * noise(p, size)
    warp = 0.022 * grain(0.28) + 0.010 * grain(0.09)
    edges = (1.10, 1.98, 2.78, 3.72, 4.62, 5.58, 6.50, 7.45)
    for low, high, count in zip(edges, edges[1:], (3, 4, 6, 7, 9, 10, 12)):
        # 한 바퀴의 넷 가운데 하나마다 같은 이음매가 되풀이되어야 쪽끼리 맞는다.
        cuts = np.sort((np.arange(count) + luck.uniform(-0.24, 0.24, count)) / count + luck.uniform(0, 1 / count))
        turn = (a[:, None] - cuts) % 1
        who = turn.argmin(1)
        near = turn.min(1)
        far = ((cuts[(who + 1) % count] - cuts[who]) % 1) - near
        side = np.minimum(near, far) * math.pi / 2 * r
        inside = np.minimum(np.minimum(r - low, high - r), side) - 0.020 + warp
        sunk, lean, tone = luck.uniform(-0.035, 0.0, count), luck.uniform(-0.022, 0.022, count), luck.uniform(0.62, 1.12, count)
        warm = luck.uniform(-0.06, 0.08, count)
        top = sunk[who] + lean[who] * (r - low - 0.45) - 0.055 * smooth(0.06, 0.0, inside) + 0.007 * grain(0.14) - 0.020 * smooth(0.55, 0.9, grain(0.45))
        # 몇 장은 가로질러 깨졌다.
        split = np.abs(near * r * 1.57 - 0.32 - 0.5 * (r - low) + 0.05 * grain(0.16))
        broken = np.isin(who, luck.choice(count, max(1, count // 4), replace=False))
        top = top - 0.045 * broken * smooth(0.035, 0.0, split)
        on = inside > 0
        height = np.where(on, np.maximum(height, top), height)
        stone = (rgb(0x34383A) * (0.5 - 0.5 * grain(0.33))[:, None] + rgb(0x767A74) * (0.5 + 0.5 * grain(0.33))[:, None]) * (tone[who] * (1 + 0.25 * grain(0.05)))[:, None] * np.stack([1 + warm[who], np.ones(len(p)), 1 - warm[who]], 1)
        stone = stone * (1 - 0.6 * broken * smooth(0.05, 0.0, split))[:, None]
        w = smooth(0.0, 0.03, inside)[:, None]
        color = color * (1 - w) + stone * w
    # 이음매에서 번진 이끼는 벽 쪽으로 갈수록 짙다.
    moss = smooth(0.15, 0.6, grain(0.5) + 0.6 * grain(0.12)) * smooth(2.0, 6.0, r)
    k.d = np.maximum(np.maximum(np.maximum(np.abs(x), np.abs(z)), (np.abs(x) + np.abs(z)) * 0.7071) - 6.62, np.maximum((y - height) * 0.75, -0.16 - y))
    k.d = np.maximum(np.maximum(k.d, 1.2 - r), np.maximum(-0.06 - x, -0.06 - z)).astype(np.float32)
    k.c = np.clip(color, 0, 1).astype(np.float32)
    k.paint(0.55 * moss, k.mix(0x1A2412, 0x4C5C30, 0.06))


PARTS = [
    ("Dallae", lambda k: mole(k, dallae), (-1.4, -1.32, -1.4), (1.45, 1.85, 1.5), 0.0115, 46000),
    ("WindJar", wind_jar, (-0.5, -0.1, -0.5), (0.5, 1.02, 0.5), 0.009, 5000),
    ("JarCap", jar_cap, (-0.55, 0.3, -0.55), (0.55, 1.15, 0.55), 0.009, 3500),
    ("WellHead", well, (-1.7, -0.5, -1.7), (1.7, 0.95, 1.7), 0.016, 9000),
    ("WellPaving", paving, (-0.2, -0.25, -0.2), (6.75, 0.2, 6.75), 0.024, 34000),
]


if __name__ == "__main__":
    out, *view = sys.argv[sys.argv.index("--") + 1:]
    only = os.environ.get("ONLY")
    for name, shape, *box in PARTS:
        if only is None or name in only:
            sculpt(name, shape, *box)
            if name == "Dallae":
                fur(made[-1], False, 0x4A2E1C, 0xA88A64)
    export(out)
    if view:
        picture(view[0], {o.name: (i * 3.4 - 3.4, 0.6 if i == 0 else -0.5) for i, o in enumerate(made)}, (0.35, 2.2))
