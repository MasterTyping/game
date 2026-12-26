"""들고 부는 대롱. 깎은 나무 자루와, 벼린 놋쇠 고리, 고리에 박힌 유리알을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/wands.py -- \\
    game/assets/dressing/wands.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 자루는 y를 따라 -0.6에서 0.2까지 서고, 고리는 xy면에 서며 바깥 지름이 1이다.
게임이 고리를 0.3배에서 0.8배로 줄여 쓴다. 유리알은 희게 굽고 게임이 무기의 빛깔로 물들인다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import hoop

OAK = (0x4C3220, 0x5A3C26)
HIDE = (0x6A4830, 0x5C3E2A)
BRASS = (0xA07C3E, 0x8E6C34)


def stem(m):
    m.add(lathe([(0.0, -0.60), (0.034, -0.585), (0.046, -0.55), (0.034, -0.515), (0.0, -0.50)], 8, wear=0), BRASS)
    m.add(lathe([(0.030, -0.52), (0.044, -0.47), (0.038, -0.40), (0.040, -0.18), (0.046, -0.12), (0.034, -0.06), (0.042, 0.02), (0.028, 0.10), (0.026, 0.17)], 9, wear=0), OAK)
    # 손에 쥐는 데에 감은 가죽끈
    m.add(tube([(math.cos(k * 1.05) * 0.041, -0.42 + k * 0.0115, math.sin(k * 1.05) * 0.041) for k in range(22)], 0.010, 4, 1), HIDE)
    for y in (-0.12, 0.02):
        m.add(hoop(0.040, 0.030, 0.012, 9, 0), BRASS, (0, y, 0))
    m.add(lathe([(0.030, 0.12), (0.048, 0.15), (0.036, 0.19), (0.030, 0.23), (0.0, 0.24)], 8, wear=0), BRASS)


def loop(m):
    """두 줄을 꼬아 벼린 고리."""
    for turn in (0, math.pi):
        path = []
        for k in range(48):
            a = math.tau * k / 48
            r, z = 0.44 + 0.028 * math.cos(a * 8 + turn), 0.028 * math.sin(a * 8 + turn)
            path.append((r * math.cos(a), r * math.sin(a), z))
        m.add(tube(path + path[:1], 0.030, 5, 1), BRASS)
    for k in range(8):
        a = math.tau * (k + 0.5) / 8
        m.add(lathe([(0.0, -0.062), (0.052, -0.045), (0.060, 0.0), (0.052, 0.045), (0.0, 0.062)], 6, wear=0), BRASS, (0.44 * math.cos(a), 0.44 * math.sin(a), 0), (90, 0, 0))


def beads(m):
    """고리의 앞뒤로 내민 여덟 유리알."""
    for k in range(8):
        a = math.tau * (k + 0.5) / 8
        m.add(lathe([(0.0, -0.088), (0.034, -0.066), (0.046, 0.0), (0.034, 0.066), (0.0, 0.088)], 6, wear=0), (0xFFFFFF,), (0.44 * math.cos(a), 0.44 * math.sin(a), 0), (90, 0, 0), shade=1.0)


BUILD = [("WandStem", stem, {"wall": False, "deep": 0.1}), ("WandLoop", loop, {"wall": False, "deep": 0.1}), ("WandBeads", beads, {"glow": True})]

if __name__ == "__main__":
    export(BUILD)
