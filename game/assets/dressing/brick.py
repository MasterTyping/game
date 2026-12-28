"""굽은 길을 덮는 붉은 벽돌 천장. 벽돌을 하나씩 쌓아 줄눈이 길을 따라 휜다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/brick.py -- \\
    game/assets/dressing/brick.glb [미리보기.png] [만들 모형 이름 ...]
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
sys.path.insert(0, str(Path(__file__).parent))
from gothic import *
from falls import split
from kit import worn
from mason import OPEN, chip

RED = (0x8A5A48, 0x7C5042, 0x94644E, 0x6E483E, 0x83604E, 0x5A4038)
SOOT = (0x3A3230, 0x342E2E)
MOSS = (0x625A44, 0x585240)
# 길의 가운데가 도는 반지름과 한 칸의 각. `curtain.rs`의 BEND와 같고, 한 칸은 갈래의 6분의 1이다.
BEND, TURN = 26.34, 2 * math.asin(15 / 26.34) / 6
RISE = 3.6
# 양옆에서 파고든 작은 홍예의 반지름과, 벽돌 한 켜의 높이와 길이
SIDE = 1.95
COURSE, LONG = 0.35, 0.72


def place(turn, rho, y):
    """길을 따라 돈 각과 가운데에서 바깥으로 나간 거리. 원점은 한 칸의 가운데, 천장의 꼭대기다. 바깥이 -z다."""
    r = BEND + rho
    return Vector((r * math.sin(turn), y, BEND - r * math.cos(turn)))


def lay(m, frame, at, w, h, d, shade, colors=RED):
    """벽돌 한 장과 그 뒤를 메운 줄눈."""
    u, v, n = frame
    c = at - n * 0.02
    m.add(bent([tuple(c + u * x * w / 2 + v * y * h / 2) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [(0, 1, 2, 3)]), SOOT, shade=shade * 0.8)
    mossy = colors is RED and random.random() < 0.06
    chip(m, frame, at, w - 0.035, h - 0.035, random.uniform(0.02, 0.06), MOSS if mossy else colors, shade * random.uniform(0.78, 1.12))


def arc_bay(m):
    span = math.pi * RISE
    rows = round(span / COURSE)
    for j in range(rows):
        t = math.pi * (j + 0.5) / rows
        rho, high = RISE * math.cos(t), RISE * math.sin(t)
        long = (BEND + rho) * TURN
        count = round(long / LONG)
        for i in range(count + j % 2):
            # 한 줄 걸러 반 장씩 엇갈린다. 양 끝은 이웃한 칸과 맞닿는다.
            a, b = (max(0, i - j % 2 / 2), min(count, i + 1 - j % 2 / 2))
            turn = TURN * ((a + b) / 2 / count - 0.5)
            along = (BEND + rho) * turn
            if high < SIDE and abs(along) < math.sqrt(SIDE ** 2 - high ** 2) - 0.05:
                continue
            out = Vector((math.sin(turn), 0, -math.cos(turn)))
            n = -(out * math.cos(t) + UP * math.sin(t))
            v = -out * math.sin(t) + UP * math.cos(t)
            u = v.cross(n)
            # 꼭대기는 그을고, 발치는 젖어 어둡다.
            shade = 0.62 + 0.42 * math.sin(math.pi * min(1, high / RISE * 0.9 + 0.12))
            lay(m, (u, v, n), place(turn, rho, high - RISE), long / count * (b - a), span / rows, 0, shade)
    for side in (-1, 1):
        edge = side * RISE
        r = BEND + edge
        ring = round(math.pi * SIDE / COURSE)
        for k in range(ring):
            psi = math.pi * (k + 0.5) / ring
            along, high = SIDE * math.cos(psi), SIDE * math.sin(psi)
            # 작은 홍예의 안쪽. 큰 천장과 만나는 데서 겉면까지다.
            inner = math.sqrt(RISE ** 2 - high ** 2) - 0.3
            for a, b in split(inner, RISE + 0.12, max(1, round((RISE + 0.12 - inner) / 0.6)), 0.0):
                turn = along / r
                out = Vector((math.sin(turn), 0, -math.cos(turn))) * side
                way = Vector((math.cos(turn), 0, math.sin(turn)))
                n = -(way * math.cos(psi) + UP * math.sin(psi))
                v = out
                u = v.cross(n)
                lay(m, (u, v, n), place(turn, side * (a + b) / 2, high - RISE), math.pi * SIDE / ring, b - a, 0, 0.72)
            # 겉면을 두른 다듬은 돌
            turn = (SIDE + 0.24) * math.cos(psi) / r
            out = Vector((math.sin(turn), 0, -math.cos(turn))) * side
            way = Vector((math.cos(turn), 0, math.sin(turn)))
            v = way * math.cos(psi) + UP * math.sin(psi)
            lay(m, (v.cross(out), v, out), place(turn, edge + side * 0.1, (SIDE + 0.24) * math.sin(psi) - RISE), math.pi * (SIDE + 0.24) / ring, 0.5, 0, 0.9, TRIM)
        # 홍예 위를 채운 벽. 길의 밑면까지 닿는다.
        rows = round((RISE + 0.1) / COURSE)
        for j in range(rows):
            high = (RISE + 0.1) * (j + 0.5) / rows
            long = r * TURN
            count = round(long / LONG)
            for i in range(count + j % 2):
                a, b = (max(0, i - j % 2 / 2), min(count, i + 1 - j % 2 / 2))
                turn = TURN * ((a + b) / 2 / count - 0.5)
                if math.hypot(r * turn, high) < SIDE + 0.3:
                    continue
                out = Vector((math.sin(turn), 0, -math.cos(turn))) * side
                lay(m, (UP.cross(out), UP, out), place(turn, edge, high - RISE), long / count * (b - a), (RISE + 0.1) / rows, 0, 0.7 + 0.25 * high / RISE)


def foot(m):
    """칸과 칸 사이에 매달린 받침돌. 원점은 천장이 시작되는 높이다."""
    for j, (wide, deep) in enumerate(((1.35, 0.95), (1.1, 0.78), (0.82, 0.58), (0.5, 0.36))):
        for a, b in split(-wide / 2, wide / 2, 2 if j % 2 == 0 else 1, 0.02):
            m.add(worn(cube(b - a, 0.38, deep, 0.05), 0.02, 4), TRIM if j == 0 else BRICK, ((a + b) / 2, -0.4 * j - 0.2, 0), shade=random.uniform(0.8, 1.0) * (1 - 0.07 * j))


BUILD = [("BrickArc", arc_bay, OPEN), ("BrickFoot", foot, OPEN)]

if __name__ == "__main__":
    export(BUILD)
