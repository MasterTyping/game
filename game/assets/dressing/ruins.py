"""성의 심장과 무지개 옥좌의 석물과 쇠붙이. 난간, 공중에 뜬 성의 조각, 옥좌, 화로, 찢긴 걸개처럼 층마다 되풀이해 놓는 것이다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/ruins.py -- \\
    game/assets/dressing/ruins.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위, +z가 앞.
- 이어 놓는 것: Balustrade, Cornice, Runner는 너비 2, Conduit은 4마다 되풀이된다.
- 크기를 맞춰 쓰는 것: Isle은 윗면의 반지름이 1, Claw는 원점에 뜬 지름 1의 구슬을 받치고, Medallion은 반지름이 1이다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import box, hoop

# 폭풍에 씻긴 바위와, 색이 바랜 천
ROCK = (0x4A5464, 0x3E4756, 0x5A6474, 0x475062)
OAK = (0x5A3C26, 0x4C3220, 0x664630)
PLUM = (0x5A2140, 0x521D3A)
EMBER = (0xFF9A3C, 0xE8602A, 0xFFC060)
PARCH = (0xC9B78E, 0xB8A47C, 0xD6C69E)
# 그늘을 굽지 않는 납작한 것에 쓰는 빛깔
FLAG = (0x8C869C, 0x7E788E, 0x9A94A6, 0x868094)
PALE = (0xC2BCC0, 0xB6B0B8)
DUSK = (0x55506A, 0x4C4862)
GILT = (0x9A7A44, 0x8C6E3C)


def slab(m, outline, y, colors, shade=1.0, loose=False):
    """(x, z) 윤곽을 높이 y에 눕힌 판. 위에서만 보인다."""
    area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1]))
    m.add(bent([(x, y, z) for x, z in outline], [range(len(outline)) if area < 0 else range(len(outline))[::-1]]), colors, shade=shade, loose=loose)


# ---- 난간과 테두리

def balustrade(m):
    """낮은 담의 갓돌과, 담의 겉면에 새긴 난간. 원점은 담의 윗모서리이고 담은 z -1까지다."""
    edge = [(-0.20, 0.0), (-0.17, 0.07), (-0.10, 0.09), (-0.06, 0.15), (0.01, 0.16), (0.045, 0.12), (0.05, 0.05), (0.035, 0.03), (0.05, 0.01), (0.05, -1.01), (0.045, -1.12), (0.01, -1.16), (-0.06, -1.15), (-0.10, -1.09), (-0.17, -1.07), (-0.20, -1.0)]
    m.add(mould([(-1, 0), (1, 0)], edge), TRIM, shade=1.05)
    m.add(block(2.0, 0.60, 0.012, 0), TRIM, (0, -0.78, 0), shade=0.42)
    for x in (-0.75, -0.25, 0.25, 0.75):
        m.add(drum([(0.085, -0.72), (0.085, -0.68), (0.04, -0.655), (0.06, -0.61), (0.088, -0.53), (0.075, -0.45), (0.038, -0.37), (0.034, -0.33), (0.06, -0.30), (0.05, -0.27), (0.08, -0.23), (0.08, -0.20)], 6, 1.2), TRIM, (x, 0, 0.01), shade=1.1)
    for x in (-0.5, 0.0, 0.5):
        # 난간 기둥 사이의 뾰족한 홍예
        m.add(mould([(px + x, y) for px, y in arch(0.19, -0.34, -0.34, 0.26, 3)], [(0, 0.012), (0, 0.075), (0.045, 0.09), (0.075, 0.012)]), TRIM)
    for x in (-0.95, 0.95):
        m.add(block(0.10, 0.60, 0.13, 0.015), TRIM, (x, -0.79, 0), shade=0.96)
    m.add(mould([(-1, -0.80), (1, -0.80)], [(-0.07, 0.0), (-0.05, 0.13), (0.02, 0.16), (0.07, 0.10), (0.08, 0.0)]), TRIM, shade=0.95)


def gem_mount(m):
    """갓돌 위의 보석 받침. 보석의 가운데는 y 0.56이다."""
    m.add(lathe([(0.27, 0), (0.27, 0.07), (0.20, 0.11), (0.15, 0.19), (0.21, 0.25), (0.22, 0.30), (0.12, 0.33)], 8, wear=0.004, turn=22.5), TRIM)
    m.add(hoop(0.115, 0.05, 0.03, 10, 0), GOLD, (0, 0.35, 0), shade=1.1)
    for k in range(4):
        m.add(tube([(0.11, 0.33, 0), (0.20, 0.44, 0), (0.205, 0.58, 0), (0.13, 0.72, 0), (0.145, 0.78, 0)], [0.028, 0.022, 0.018, 0.008], 5, 2), IRON, tilt=(0, 45 + 90 * k, 0), shade=1.5)


def cornice(m):
    """떠 있는 바닥의 옆면에 두르는 돌띠. 원점은 바닥의 윗모서리다. 맨 위의 놋쇠 줄이 끝을 알린다."""
    m.add(mould([(-1, 0), (1, 0)], [(-0.46, 0.0), (-0.43, 0.05), (-0.33, 0.06), (-0.30, 0.02), (-0.20, 0.03), (-0.17, 0.10), (-0.10, 0.12), (-0.10, 0.02)]), TRIM)
    m.add(mould([(-1, 0), (1, 0)], [(-0.10, 0.02), (-0.09, 0.12), (-0.015, 0.12), (0.0, 0.09), (0.0, -0.08)]), GOLD, shade=1.35)
    for k in range(8):
        m.add(block(0.13, 0.095, 0.095, 0.012), TRIM, (-0.875 + 0.25 * k, -0.295, 0), shade=1.08)


# ---- 공중에 뜬 성의 조각

def isle(m):
    """무너진 성에서 떨어져 나온 덩어리. 윗면은 포석, 옆은 벽돌, 밑은 갈라진 바위다. 원점은 윗면의 가운데다."""
    m.add(lathe([(0.93, -0.11), (1.0, -0.085), (1.0, -0.02), (0.975, 0.0)], 18, wear=0), TRIM, shade=0.95)
    for k in range(16):
        a = math.tau * k / 16
        m.add(cube(0.13, 0.12, 0.16, 0), TRIM, (0.86 * math.sin(a), -0.225, 0.86 * math.cos(a)), (0, math.degrees(a), 0))
    for j in range(4):
        r, n = 0.86 - 0.05 * j - 0.02 * j * j, 14 - j
        for k in range(n):
            # 밑으로 갈수록 벽돌이 떨어져 나갔다.
            if random.random() < 0.02 + 0.17 * j:
                continue
            a = math.tau * (k + 0.5 * (j % 2)) / n
            w = math.tau * r / n * 0.96
            out = r - 0.09 + random.uniform(-0.015, 0.025)
            m.add(cube(w, 0.115, 0.2, 0), BRICK, (out * math.sin(a), -0.345 - 0.125 * j, out * math.cos(a)), (random.uniform(-2, 2), math.degrees(a), random.uniform(-2, 2)))
    sides = 11
    lean = [random.uniform(0.86, 1.1) for _ in range(sides)]
    rings = []
    for y, r in ((-0.20, 0.72), (-0.50, 0.71), (-0.66, 0.76), (-0.74, 0.60), (-0.98, 0.52), (-1.06, 0.40), (-1.32, 0.29), (-1.40, 0.19), (-1.75, 0.02)):
        rings.append([(r * lean[k] * random.uniform(0.86, 1.14) * math.sin(math.tau * k / sides), y + random.uniform(-0.05, 0.05) * (r > 0.1), r * lean[k] * random.uniform(0.86, 1.14) * math.cos(math.tau * k / sides)) for k in range(sides)])
    m.add(loft(rings, caps=False), ROCK, loose=True)
    for a, r, y, long in ((0.4, 0.50, -0.72, 0.50), (2.2, 0.46, -0.78, 0.42), (3.9, 0.52, -0.70, 0.56), (5.3, 0.36, -0.95, 0.40)):
        shard = [[(s * math.cos(t) * random.uniform(0.8, 1.2), h, s * math.sin(t) * random.uniform(0.8, 1.2)) for t in (math.tau * k / 6 for k in range(6))] for h, s in ((0.12, 0.10), (0.0, 0.16), (-long * 0.55, 0.10), (-long, 0.005))]
        m.add(loft(shard, caps=False), ROCK, (r * math.sin(a), y, r * math.cos(a)), loose=True)


def claw(m):
    """원점에 뜬 지름 1의 구슬을 받치는 쇠 받침. 밑판은 y -0.72이다."""
    m.add(lathe([(0.30, -0.72), (0.30, -0.69), (0.20, -0.66), (0.08, -0.62), (0.055, -0.57), (0.10, -0.545), (0.055, -0.52), (0.05, -0.47), (0.0, -0.47)], 12, wear=0), IRON, shade=1.4)
    m.add(hoop(0.355, 0.05, 0.03, 28, 0), IRON, (0, -0.37, 0), shade=1.5)
    m.add(hoop(0.375, 0.018, 0.022, 28, 0), GOLD, (0, -0.37, 0), shade=1.2)
    for k in range(6):
        tall = k % 2 == 0
        way = [(0.03, -0.55, 0), (0.22, -0.53, 0), (0.37, -0.39, 0), (0.50, -0.16, 0)] + ([(0.525, 0.06, 0), (0.60, 0.17, 0)] if tall else [(0.56, -0.10, 0)])
        m.add(tube(way, [0.026, 0.024, 0.022, 0.010], 5, 3), IRON, tilt=(0, 60 * k, 0), shade=1.5)
        if tall:
            m.add(leaf(0.17, 0.12, 0.6, 0.3, 3), GOLD, (0.52 * math.cos(math.radians(60 * k)), -0.02, -0.52 * math.sin(math.radians(60 * k))), (-70, 60 * k + 90, 0), shade=1.1)
        else:
            m.add(tube([(0.37, -0.40, 0), (0.45, -0.52, 0), (0.40, -0.60, 0), (0.35, -0.54, 0)], [0.016, 0.012], 4, 3), IRON, tilt=(0, 60 * k, 0), shade=1.5)


def turret(m):
    """여덟 모의 벽돌 망루. 지름 2, 높이 3이고 지붕은 Spire다."""
    k8 = 1 / math.cos(math.pi / 8)
    corner = [Vector((math.sin(a), math.cos(a))) * k8 * 0.92 for a in (math.radians(45 * k + 22.5) for k in range(9))]
    for p, q in zip(corner, corner[1:]):
        way = (q - p)
        face = Vector((way.y, -way.x)).normalized()
        face = face if face.dot(p) > 0 else -face
        for j in range(10):
            cuts = [0, 0.36, 1] if j % 2 else [0, 0.64, 1]
            for a, b in zip(cuts, cuts[1:]):
                s, e = p + way * (a + 0.012), p + way * (b - 0.012)
                far = face * random.uniform(0.0, 0.03)
                y0, y1 = 0.36 + 0.225 * j, 0.36 + 0.225 * j + 0.215
                points = [(*(v + far), y) for y in (y0, y1) for v in (s, e)] + [(*(v - face * 0.03), y) for y in (y0, y1) for v in (s, e)]
                points = [(x, y, z) for x, z, y in points]
                quads = [(0, 1, 3, 2), (2, 3, 7, 6), (1, 0, 4, 5), (0, 2, 6, 4), (3, 1, 5, 7)]
                bm = bent(points, quads)
                bm.normal_update()
                if next(iter(bm.faces)).normal.dot(Vector((face.x, 0, face.y))) < 0:
                    bmesh.ops.reverse_faces(bm, faces=bm.faces)
                m.add(bm, BRICK)
        m.add(tube([(p.x, 0.3, p.y), (p.x, 2.65, p.y)], 0.05, 5, 1), TRIM)
    eight = lambda profile, shade=1.0: m.add(lathe([(r * k8, y) for r, y in profile], 8, wear=0, turn=22.5), TRIM, shade=shade)
    eight([(1.0, 0), (1.0, 0.16), (0.95, 0.22), (0.98, 0.30), (0.92, 0.38)])
    eight([(0.92, 1.92), (0.97, 1.96), (0.97, 2.02), (0.92, 2.06)])
    eight([(0.90, 2.52), (0.99, 2.66), (0.97, 2.72), (1.08, 2.84), (1.08, 3.0), (0.6, 3.0)], 1.05)
    for k in range(8):
        a = math.radians(45 * k)
        at = lambda r, y: (r * math.sin(a), y, r * math.cos(a))
        frame = arch(0.17, 0.80, 1.38, 0.30, 4)
        turn = (0, 45 * k, 0)
        m.add(mould(frame, [(0, -0.02), (0, 0.05), (0.05, 0.08), (0.08, 0.0)]), TRIM, at(0.92, 0), turn, shade=1.1)
        m.add(bent([(x, y, 0.035) for x, y in frame], [range(len(frame))[::-1]]), EMBER[2:] if k % 2 == 0 else DARK, at(0.92, 0), turn)
        m.add(block(0.46, 0.08, 0.12, 0.015), TRIM, at(0.91, 0.72), turn)


# ---- 바닥에 까는 것. 그늘을 굽지 않고 겹치지 않게 나눈다.

def medallion(m):
    """금 간 돌바닥의 둥근 새김. 반지름 1."""
    ring = lambda r0, r1, a, b, n: [(r1 * math.sin(t), r1 * math.cos(t)) for t in (a + (b - a) * k / n for k in range(n + 1))] + [(r0 * math.sin(t), r0 * math.cos(t)) for t in (b - (b - a) * k / n for k in range(n + 1))]
    y = 0.012
    slab(m, [(math.sin(math.tau * k / 48), math.cos(math.tau * k / 48)) for k in range(48)], 0.004, DUSK)
    for k in range(24):
        a, b = math.tau * k / 24, math.tau * (k + 1) / 24
        if k not in (5, 17):
            slab(m, ring(0.945, 0.995, a, b - 0.004, 2), y, FLAG, 1.08)
        if k not in (9, 10, 20):
            slab(m, ring(0.80, 0.93, a + 0.012, b - 0.004, 2), y, PALE if k % 2 else FLAG)
    for k in range(16):
        slab(m, ring(0.765, 0.782, math.tau * k / 16 + 0.01, math.tau * (k + 1) / 16, 2), y, GILT)
    # 바탕의 쐐기돌 여덟
    for k in range(8):
        a = math.tau * k / 8
        slab(m, ring(0.17, 0.75, a + 0.012, a + math.tau / 8 - 0.012, 4), 0.008, FLAG, 0.82)
    # 네 방향으로 긴 여덟 갈래 별. 빛 받는 쪽과 그늘진 쪽이 갈린다.
    for k in range(8):
        a, long, wide = math.tau * k / 8, (0.75, 0.50)[k % 2], (0.105, 0.075)[k % 2]
        way, side = Vector((math.sin(a), math.cos(a))), Vector((math.cos(a), -math.sin(a)))
        for s, colors in ((1, PALE), (-1, DUSK)):
            slab(m, [tuple(way * 0.10), tuple(way * 0.24 + side * wide * s), tuple(way * long)], y + 0.004 * (k % 2 == 0), colors)
        # 갈래 사이의 세 잎
        b = a + math.tau / 16
        for x, z, r in ((0, 0.655, 0.042), (-0.045, 0.585, 0.042), (0.045, 0.585, 0.042)):
            c = Vector((math.sin(b), math.cos(b))) * z + Vector((math.cos(b), -math.sin(b))) * x
            slab(m, [(c.x + r * math.sin(t), c.y + r * math.cos(t)) for t in (math.tau * n / 8 for n in range(8))], y, GILT)
    slab(m, [(0.11 * math.sin(math.tau * k / 12), 0.11 * math.cos(math.tau * k / 12)) for k in range(12)], y + 0.008, GILT)
    slab(m, [(0.07 * math.sin(math.tau * k / 12), 0.07 * math.cos(math.tau * k / 12)) for k in range(12)], y + 0.012, DUSK)
    # 돌을 가로지른 금
    for start in ((0.98, 0.35), (-0.55, -0.85), (-0.9, 0.3)):
        p, a = Vector(start), math.atan2(-start[1], -start[0]) + 0.3
        for n in range(6):
            q = p + Vector((math.cos(a), math.sin(a))) * random.uniform(0.10, 0.17)
            side = (q - p).normalized().orthogonal() * (0.010 - 0.0013 * n)
            slab(m, [tuple(p + side), tuple(q + side * 0.8), tuple(q - side * 0.8), tuple(p - side)], y + 0.018, (0x2E2A3C,))
            p, a = q, a + random.uniform(-0.7, 0.7)


BANDS = (0xC23A4A, 0xC8762E, 0xC9A636, 0x3E9A58, 0x2E82B8, 0x4450B8, 0x8A48B4)


def runner(m):
    """일곱 빛깔 띠를 짠 벨벳 길. x로 2마다 되풀이되고 폭은 2.6이다."""
    strip = lambda z0, z1, y, colors, shade=1.0, n=8: [slab(m, [(-1 + 2 * k / n, z0), (-1 + 2 * (k + 1) / n, z0), (-1 + 2 * (k + 1) / n, z1), (-1 + 2 * k / n, z1)], y, colors, shade) for k in range(n)]
    strip(-1.30, 1.30, 0.012, (0x3A0E20, 0x3E1024), 1.0, 10)
    for side in (-1, 1):
        for z0, z1 in ((1.17, 1.21), (0.86, 0.90)):
            strip(*sorted((side * z0, side * z1)), 0.016, GILT)
        for k in range(8):
            x = -0.875 + 0.25 * k
            slab(m, [(x - 0.09, side * 1.035), (x, side * 1.035 - 0.075), (x + 0.09, side * 1.035), (x, side * 1.035 + 0.075)], 0.016, GILT if k % 2 else (0x7C4468,))
    for n, color in enumerate(BANDS):
        z = (n - 3) * 0.225
        strip(z - 0.100, z + 0.100, 0.016, (color,), 1.0, 12)
        for k in range(8):
            # 띠에 수놓은 점선
            x = -0.875 + 0.25 * k
            slab(m, [(x - 0.05, z - 0.012), (x + 0.05, z - 0.012), (x + 0.05, z + 0.012), (x - 0.05, z + 0.012)], 0.021, (color,), 1.6)


def pages(m):
    """바닥에 흩어진 양피지. 귀퉁이가 말렸다."""
    for k in range(6):
        w, h, n = random.uniform(0.24, 0.34), random.uniform(0.34, 0.46), 4
        curl = random.uniform(0.03, 0.09)
        y = lambda u, v: 0.012 + 0.006 * k + curl * max(0, abs(u + v * 0.6) - 0.55) ** 1.5
        points = [((i / n - 0.5) * w, y(2 * i / n - 1, 2 * j / n - 1), (j / n - 0.5) * h) for j in range(n + 1) for i in range(n + 1)]
        at, turn = (random.uniform(-0.55, 0.55), 0, random.uniform(-0.55, 0.55)), (0, random.uniform(0, 360), 0)
        m.add(bent(points, [(j * 5 + i, (j + 1) * 5 + i, (j + 1) * 5 + i + 1, j * 5 + i + 1) for j in range(n) for i in range(n)]), PARCH, at, turn, shade=0.7)
        for line in range(5):
            half, z = w * random.uniform(0.22, 0.34), (line - 2) * h * 0.14
            m.add(bent([(-w * 0.34, y(0, 0) + 0.004, z), (-w * 0.34, y(0, 0) + 0.004, z + 0.012), (half, y(0, 0) + 0.004, z + 0.012), (half, y(0, 0) + 0.004, z)], [(0, 1, 2, 3)]), (0x4A3628,), at, turn)


# ---- 걸개

def tapestry(m):
    """밑이 찢긴 문장 걸개. 원점은 봉의 가운데이고 벽은 z 0이다."""
    m.add(tube([(-0.92, 0, 0.12), (0.92, 0, 0.12)], [0.035, 0.035], 7, 1), OAK, shade=1.2)
    for side in (-1, 1):
        m.add(lathe([(0, 0), (0.07, 0.03), (0.035, 0.08), (0.06, 0.14), (0, 0.26)], 6, wear=0), GOLD, (side * 0.92, 0, 0.12), (0, 0, -90 * side), shade=1.1)
        m.add(tube([(side * 0.60, 0.10, 0.0), (side * 0.60, 0.12, 0.08), (side * 0.60, 0.03, 0.14)], [0.024, 0.018], 5, 2), IRON, shade=1.8)
    columns, rows, wide, tall = 22, 30, 1.5, 2.75
    wave = lambda x, y: 0.12 + (0.035 * math.sin(x * 8.5 + 0.8 + math.sin(y * 1.7) * 0.7) + 0.012 * math.sin(x * 19)) * min(1, 0.2 - y * 0.6)
    ends = [rows - int(max(0, 1.6 + 2.6 * noise.noise(Vector((i * 0.42, 3.3, 0))) + 2.2 * noise.noise(Vector((i * 1.3, 7.1, 0))))) for i in range(columns)]
    ends[15] = 22
    ends[16] = 24
    n = columns + 1
    points = [((i / columns - 0.5) * wide, -tall * j / rows, wave((i / columns - 0.5) * wide, -tall * j / rows)) for j in range(rows + 1) for i in range(n)]
    holes = {(18, 12), (18, 13), (19, 12), (3, 19), (4, 19)}
    areas = {}
    for j in range(rows):
        for i in range(columns):
            if j >= ends[i] or (i, j) in holes:
                continue
            rim = min(i, columns - 1 - i, j)
            kind = "gold" if rim in (1, 3) else "dark" if rim == 2 else "cloth"
            if kind == "dark" and (i + j) % 3 == 0:
                kind = "gold"
            areas.setdefault(kind, []).append((j * n + i, (j + 1) * n + i, (j + 1) * n + i + 1, j * n + i + 1))
    for kind, faces in areas.items():
        m.add(bent(points, faces), {"gold": (0x8A6C3C,), "dark": (0x2E2440,), "cloth": PLUM}[kind], shade={"gold": 0.95}.get(kind, 1.0))

    def patch(outline, colors, up, shade=1.0):
        """천의 물결을 따라 붙인 조각. 볼록한 윤곽만 된다."""
        bm = bent([(x, y, 0) for x, y in outline], [range(len(outline))])
        for axis in range(5):
            bmesh.ops.bisect_plane(bm, geom=list(bm.verts) + list(bm.edges) + list(bm.faces), plane_co=((axis - 2) * 0.11, 0, 0), plane_no=(1, 0, 0))
        for v in bm.verts:
            v.co.z = wave(v.co.x, v.co.y) + up
        m.add(bm, colors, shade=shade)
    shield = [(-0.38, -0.62), (-0.38, -1.10), (-0.30, -1.36), (-0.16, -1.54), (0, -1.64), (0.16, -1.54), (0.30, -1.36), (0.38, -1.10), (0.38, -0.62)]
    patch(shield, (0xA88A50,), 0.012)
    patch([(x * 0.86, (y + 1.08) * 0.88 - 1.08) for x, y in shield], (0x2C3658,), 0.020)
    # 방패 속의 탑: 몸, 성가퀴, 문, 양쪽의 작은 탑
    for x0, x1, y0, y1 in ((-0.10, 0.10, -1.36, -0.92), (-0.14, 0.14, -0.92, -0.84), (-0.14, -0.07, -0.84, -0.77), (-0.035, 0.035, -0.84, -0.77), (0.07, 0.14, -0.84, -0.77), (-0.23, -0.13, -1.30, -1.06), (0.13, 0.23, -1.30, -1.06)):
        patch([(x0, y1), (x0, y0), (x1, y0), (x1, y1)], (0xC0B498,), 0.028)
    patch([(-0.045, -1.36), (0.045, -1.36), (0.045, -1.22), (0, -1.14), (-0.045, -1.22)], (0x2C3658,), 0.034)
    for x in (-0.18, 0.18):
        patch([(x - 0.06, -1.06), (x + 0.06, -1.06), (x, -0.95)], (0xC0B498,), 0.028)
    for x, y in ((-0.40, -1.90), (0.0, -1.98), (0.40, -1.90), (-0.2, -0.45), (0.2, -0.45)):
        patch([(x - 0.07, y), (x, y - 0.10), (x + 0.07, y), (x, y + 0.10)], (0xA88A50,), 0.014)


# ---- 쇠붙이와 가구

def candles(m):
    """녹아내린 초 무더기. 불꽃의 자리는 src/dressing/heart.rs의 STUBS와 같다."""
    m.add(lathe([(0.25, 0), (0.24, 0.015), (0.15, 0.028), (0.0, 0.03)], 14, wear=0.012), WAX, shade=0.75)
    for (x, z), r, tall in (((-0.07, -0.05), 0.055, 0.34), ((0.09, -0.03), 0.048, 0.24), ((0.0, 0.09), 0.050, 0.16), ((-0.13, 0.06), 0.036, 0.10)):
        m.add(lathe([(r * 1.35, 0.01), (r * 1.08, 0.04), (r, tall * 0.5), (r * 0.96, tall - 0.012), (r * 0.75, tall), (0, tall - 0.014)], 9, wear=0.005), WAX, (x, 0, z), shade=0.86)
        for k in range(3):
            a = k * 2.2 + x * 20
            m.add(tube([(r * math.sin(a), tall - 0.01, r * math.cos(a)), (r * 1.05 * math.sin(a), tall * random.uniform(0.3, 0.7), r * 1.05 * math.cos(a))], [0.008, 0.013], 4, 1), WAX, (x, 0, z), shade=0.9)
        m.add(tube([(0, tall - 0.02, 0), (0.004, tall + 0.025, 0)], 0.004, 3, 1), DARK, (x, 0, z))


def brazier(m):
    """세 다리로 선 쇠 화로. 숯의 윗면은 y 1.16이다."""
    for k in range(3):
        m.add(tube([(0.30, 0.02, 0), (0.27, 0.05, 0), (0.12, 0.45, 0), (0.13, 0.72, 0), (0.30, 0.88, 0)], [0.035, 0.026, 0.026, 0.024], 6, 3), IRON, tilt=(0, 120 * k + 30, 0), shade=1.5)
        m.add(cube(0.12, 0.05, 0.09, 0.015), IRON, (0.33 * math.cos(math.radians(120 * k + 30)), 0, -0.33 * math.sin(math.radians(120 * k + 30))), (0, 120 * k + 30, 0), shade=1.4)
    m.add(hoop(0.105, 0.05, 0.022, 14, 0), GOLD, (0, 0.47, 0))
    m.add(lathe([(0.0, 0.74), (0.10, 0.75), (0.26, 0.84), (0.33, 0.94), (0.31, 0.94), (0.24, 0.87), (0.0, 0.80)], 14, wear=0), IRON, shade=1.4)
    for y, r in ((0.955, 0.33), (1.17, 0.385)):
        m.add(hoop(r, 0.045, 0.022, 20, 0), IRON, (0, y, 0), shade=1.6)
    for k in range(10):
        m.add(tube([(0.335, 0.93, 0), (0.375, 1.06, 0), (0.395, 1.20, 0), (0.44, 1.31 if k % 2 else 1.25, 0)], [0.016, 0.016, 0.006], 4, 2), IRON, tilt=(0, 36 * k, 0), shade=1.6)
    for k in range(17):
        r, a = 0.30 * math.sqrt((k + 0.5) / 17), k * 2.4
        s = random.uniform(0.09, 0.14)
        m.add(cube(s, s * 0.8, s, 0.02), EMBER if k % 3 else DARK, (r * math.sin(a), 1.02 + random.uniform(0, 0.06) - r * 0.1, r * math.cos(a)), (random.uniform(-40, 40), k * 50, random.uniform(-40, 40)), shade=0.9)


def fallen_chandelier(m):
    """떨어져 찌그러진 샹들리에. 바닥에 기울어 누웠고 끊긴 사슬이 늘어졌다."""
    tilt = (9, 0, -7)
    spot = lambda x, y, z: (x, y + 0.17, z)
    for r, y, w in ((0.92, 0.0, 0.13), (0.50, 0.24, 0.08)):
        rim = [[((r + dx) * math.cos(t) * (1 + 0.05 * math.sin(2 * t)), y + dy, (r + dx) * math.sin(t)) for dx, dy in ((-0.02, 0), (0.025, 0), (0.025, w), (-0.02, w))] for t in (math.tau * k / 26 for k in range(27))]
        m.add(loft(rim, caps=False), IRON, spot(0, 0, 0), tilt, shade=1.5)
    m.add(hoop(0.945, 0.025, 0.014, 26, 0), GOLD, spot(0, 0.03, 0), tilt, shade=0.95)
    for k in range(4):
        m.add(tube([(0.92, 0.10, 0), (0.70, 0.12, 0), (0.50, 0.28, 0), (0.06, 0.46, 0)], [0.022, 0.018], 5, 3), IRON, spot(0, 0, 0), (9, 90 * k + 20, -7), shade=1.5)
    m.add(lathe([(0, 0.34), (0.05, 0.36), (0.10, 0.44), (0.05, 0.52), (0.035, 0.60), (0, 0.61)], 8, wear=0), IRON, spot(0, 0, 0), tilt, shade=1.6)
    turn = Matrix.Rotation(math.radians(-7), 3, "Z") @ Matrix.Rotation(math.radians(9), 3, "X")
    for k in range(8):
        a = math.tau * k / 8 + 0.2
        at = turn @ Vector((0.93 * math.cos(a), 0.13, 0.93 * math.sin(a))) + Vector((0, 0.17, 0))
        m.add(lathe([(0.03, -0.03), (0.10, 0.02), (0.10, 0.04), (0.04, 0.03), (0.0, 0.03)], 8, wear=0), IRON, at, tilt, shade=1.6)
        if k not in (2, 6):
            m.add(lathe([(0.045, 0.02), (0.042, 0.12 + 0.05 * (k % 3)), (0.0, 0.14 + 0.05 * (k % 3))], 7, wear=0.004), WAX, at, (9 + random.uniform(-12, 12), 0, -7 + random.uniform(-12, 12)), shade=0.85)
    m.add(chain([(0.02, 0.76, 0.02), (0.22, 0.60, 0.20), (0.42, 0.10, 0.42), (0.72, 0.045, 0.62), (1.02, 0.045, 0.52)], 0.14, 0.014, 4), IRON, shade=1.5)
    for x, z, a in ((-0.45, 0.30, 70), (0.25, -0.35, 20), (-1.05, 0.55, 130)):
        m.add(lathe([(0.04, 0), (0.038, 0.17), (0, 0.18)], 7, wear=0.004), WAX, (x, 0.04, z), (90, a, 0), shade=0.8)
    for x, z, s in ((-0.75, 0.75, 0.22), (0.45, 0.95, 0.15), (-0.2, 0.62, 0.12)):
        m.add(cube(s * 1.3, s * 0.8, s, 0.03), TRIM, (x, -0.02, z), (random.uniform(-10, 10), random.uniform(0, 180), random.uniform(-10, 10)))


def high_chair(m):
    """뾰족한 등받이의 참나무 의자. 앞은 +z, 높이 2.35."""
    for x in (-0.40, 0.40):
        m.add(cube(0.10, 0.92, 0.10, 0.015), OAK, (x, 0, 0.36))
        m.add(lathe([(0.075, 0.90), (0.03, 0.95), (0.065, 1.0), (0.0, 1.07)], 8, wear=0), GOLD, (x, 0, 0.36), shade=0.95)
        m.add(cube(0.11, 1.92, 0.10, 0.015), OAK, (x, 0, -0.36))
        m.add(lathe([(0.085, 1.90), (0.085, 1.96), (0.05, 1.99), (0.0, 2.32)], 4, wear=0, turn=45), OAK, (x, 0, -0.36), shade=1.15)
        m.add(cube(0.13, 0.07, 0.86, 0.02), OAK, (x, 0.80, 0.0), shade=1.15)
        for z in (-0.12, 0.12):
            m.add(lathe([(0.035, 0.52), (0.035, 0.57), (0.02, 0.60), (0.032, 0.68), (0.02, 0.75), (0.035, 0.80)], 6, wear=0), OAK, (x, 0, z))
    m.add(cube(0.92, 0.12, 0.84, 0.02), OAK, (0, 0.42, 0))
    for z in (-0.36, 0.36):
        m.add(cube(0.76, 0.07, 0.06, 0.01), OAK, (0, 0.14, z))
    m.add(box(0.76, 0.12, 0.68, 0.045, 0.006, 3), PLUM, (0, 0.53, 0.03), shade=1.25)
    # 등받이: 벨벳 판, 뾰족한 틀, 세 잎 장식
    path = arch(0.345, 0.60, 1.52, 0.56, 6)
    m.add(bent([(x, y, -0.35) for x, y in path], [range(len(path))[::-1]]), PLUM, shade=1.2)
    m.add(mould(path, [(-0.06, -0.33), (-0.05, -0.29), (0.0, -0.28), (0.05, -0.30), (0.06, -0.41)]), OAK, shade=1.25)
    top = peak(0.345, 1.52, 0.56)
    for x in (-1, 1):
        m.add(mould([(x * 0.40, 1.60), (0, 2.12)][::x], [(-0.04, -0.41), (-0.03, -0.30), (0.03, -0.30), (0.04, -0.41)]), OAK, shade=1.3)
    m.add(bar(foils(0, 1.60, 0.17, 3, 0.5, 4), 0.035, -0.35, -0.29, True), GOLD)
    finial(m, (0, 2.08, -0.35), 0.52, GOLD)
    for x in (-0.2, 0.0, 0.2):
        for y in (0.84, 1.10):
            m.add(lathe([(0.018, 0), (0, 0.014)], 6, wear=0), GOLD, (x, y, -0.35), (90, 0, 0))


def high_seat(m):
    """무지개 옥좌. 원점은 단의 밑 가운데이고 높이 9.6. 등받이의 일곱 관은 게임이 수정으로 그린다."""
    # 세 단의 발코니. 턱마다 네 잎을 새겼다.
    for n, (w, d) in enumerate(((8.0, 5.2), (6.6, 4.4), (5.2, 3.6))):
        y, z = 0.42 * n, -0.6
        m.add(cube(w - 0.16, 0.34, d - 0.16, 0), TRIM, (0, y, z), shade=0.85)
        m.add(cube(w, 0.10, d, 0.03), TRIM, (0, y + 0.32, z), shade=1.12)
        m.add(cube(w - 0.04, 0.07, d - 0.04, 0.02), TRIM, (0, y, z), shade=0.95)
        front = z + d / 2 - 0.08
        count = round((w - 0.3) / 0.62)
        for k in range(count):
            x = (k - (count - 1) / 2) * 0.62
            if abs(x) > 1.15:
                m.add(bar(foils(x, y + 0.19, 0.115, 4, 0.44, 3, 45), 0.035, front, front + 0.035, True), TRIM)
        # 단을 타고 내려오는 벨벳
        m.add(cube(1.9, 0.025, 0.62, 0), PLUM, (0, y + 0.415, z + d / 2 - 0.29))
        m.add(cube(1.9, 0.42, 0.025, 0), PLUM, (0, y + 0.01, z + d / 2 + 0.012), shade=0.8)
        for side in (-1, 1):
            m.add(cube(0.07, 0.03, 0.62, 0), GOLD, (side * 0.86, y + 0.418, z + d / 2 - 0.29))
            m.add(cube(0.07, 0.42, 0.03, 0), GOLD, (side * 0.86, y + 0.012, z + d / 2 + 0.014), shade=0.85)
    f = 1.26
    m.add(cube(1.9, 0.02, 1.6, 0), PLUM, (0, f, 0.25))
    # 앉는 자리
    m.add(cube(3.0, 0.16, 2.0, 0.04), TRIM, (0, f, -0.95), shade=1.05)
    m.add(cube(2.7, 0.76, 1.75, 0.03), OAK, (0, f + 0.16, -0.95))
    for x in (-0.88, 0.0, 0.88):
        panel = [(px + x, y) for px, y in arch(0.34, f + 0.26, f + 0.56, 0.46, 4)]
        m.add(mould(panel, [(-0.06, -0.08), (-0.05, -0.03), (0.02, -0.02), (0.04, -0.08)]), GOLD)
        m.add(bent([(px, y, -0.068) for px, y in panel], [range(len(panel))[::-1]]), PLUM, shade=0.8)
    m.add(box(2.2, 0.30, 1.6, 0.11, 0.01, 4), PLUM, (0, f + 0.92, -0.90), shade=1.35)
    for side in (-1, 1):
        x = side * 1.36
        m.add(cube(0.36, 0.72, 1.62, 0.03), OAK, (x, f + 0.86, -1.0))
        m.add(cube(0.46, 0.13, 1.86, 0.04), OAK, (x, f + 1.56, -0.92), shade=1.25)
        m.add(tube([(x, f + 1.60, 0.0), (x, f + 1.66, 0.10), (x, f + 1.54, 0.20), (x, f + 1.40, 0.12), (x, f + 1.46, 0.02)], [0.14, 0.13, 0.11, 0.09, 0.05], 8, 3), GOLD)
        m.add(lathe([(0.14, 0.0), (0.14, 0.10), (0.08, 0.16), (0.075, 1.16), (0.13, 1.26), (0.13, 1.34)], 8, wear=0), GOLD, (x, f + 0.16, 0.02), shade=0.9)
        # 등받이 양옆의 작은 첨탑
        x = side * 2.55
        m.add(cube(0.62, 0.5, 0.62, 0.04), TRIM, (x, f, -1.95))
        for y0, y1, w in ((0.5, 2.5, 0.50), (2.5, 4.4, 0.42)):
            m.add(cube(w, y1 - y0, w, 0.03), TRIM, (x, f + y0, -1.95), shade=0.98)
            m.add(cube(w + 0.12, 0.10, w + 0.12, 0.03), TRIM, (x, f + y1 - 0.05, -1.95), shade=1.12)
            slot = [(px + x, y) for px, y in arch(w * 0.24, f + y0 + 0.35, f + y1 - 0.55, w * 0.36, 3)]
            m.add(mould(slot, [(0, -1.95 + w / 2 - 0.01), (0.005, -1.90 + w / 2), (0.05, -1.90 + w / 2), (0.06, -1.95 + w / 2)]), TRIM, shade=1.1)
            m.add(bent([(px, y, -1.945 + w / 2) for px, y in slot], [range(len(slot))[::-1]]), DARK)
        m.add(lathe([(0.32, 0), (0.24, 0.10), (0.012, 1.95), (0.0, 1.96)], 4, wear=0, turn=45), SLATE, (x, f + 4.45, -1.95), shade=1.1)
        for e in range(4):
            a = math.radians(45 + 90 * e)
            for k in range(4):
                r = 0.23 * (1 - k / 4.6)
                m.add(lathe([(0, -0.05), (0.055, 0.0), (0.03, 0.06), (0, 0.08)], 5, wear=0), TRIM, (x + r * math.cos(a), f + 4.62 + 0.40 * k, -1.95 + r * math.sin(a)))
        finial(m, (x, f + 6.30, -1.95), 0.8, GOLD)
    # 관을 담은 뾰족아치와 그 위의 박공
    a, spring, r = 2.12, 5.0, 3.0
    path = arch(a, f, spring, r, 10, 2)
    m.add(bent([(x, y, -2.24) for x, y in path], [range(len(path))[::-1]]), DARK, shade=1.5)
    m.add(mould(path, [(0, -2.24), (0, -1.86), (0.05, -1.78), (0.10, -1.84), (0.15, -1.72), (0.22, -1.70), (0.27, -1.78), (0.28, -2.2)]), TRIM, shade=1.08)
    m.add(mould(arch(a - 0.03, spring - 0.1, spring, r, 10), [(-0.03, -1.86), (0.0, -1.76), (0.05, -1.80)]), GOLD)
    inner = arch(a, spring, spring, r, 10)
    for p in inner[1:-1:2]:
        # 아치 안쪽에 늘어선 뾰족한 잎
        v = Vector(p) - Vector((0, spring))
        m.add(lathe([(0.10, 0), (0.05, 0.12), (0, 0.30)], 5, wear=0), TRIM, (p[0], p[1], -1.84), (0, 0, math.degrees(math.atan2(-v.y, -v.x)) - 90))
    top = 9.3
    for side in (-1, 1):
        p, q = (side * 2.45, 5.75), (0, top)
        m.add(mould([p, q][::-side], [(-0.10, -2.24), (-0.10, -1.84), (-0.04, -1.74), (0.08, -1.74), (0.13, -1.84), (0.13, -2.24)]), TRIM, shade=1.12)
        crockets(m, p, q, -1.92, 7, 0.20, flip=-side)
    m.add(bent([(-2.35, 5.85, -2.25), (2.35, 5.85, -2.25), (0, top - 0.05, -2.25)], [(0, 1, 2)]), TRIM, shade=0.7)
    m.add(bar(arc(0, 8.32, 0.36, 360, 0, 16)[:-1], 0.10, -2.1, -1.86, True), TRIM, shade=1.1)
    m.add(bar(foils(0, 8.32, 0.30, 4, 0.44, 4, 45), 0.05, -2.1, -1.9, True), GOLD)
    finial(m, (0, top + 0.02, -1.95), 1.1, GOLD)
    # 관을 묶은 놋쇠 띠와 관마다의 아가리
    m.add(cube(3.95, 0.16, 0.12, 0.02), GOLD, (0, 3.6, -1.62))
    for k in range(7):
        x = (k - 3) * 0.56
        y = 6.9 - x * x * 0.42
        m.add(lathe([(0.24, 0), (0.27, 0.05), (0.27, 0.14), (0.20, 0.18), (0.0, 0.18)], 10, wear=0), GOLD, (x, y, -1.9))
        m.add(lathe([(0.27, 0), (0.27, 0.10), (0.23, 0.14)], 10, wear=0), GOLD, (x, 2.95, -1.9))


# ---- 태엽과 관

def conduit(m):
    """벽에 붙은 놋쇠 관 4m. 원점은 관의 가운데를 벽에 댄 자리다."""
    m.add(tube([(-2, 0, 0.2), (2, 0, 0.2)], [0.095, 0.095], 9, 1), GOLD, shade=0.62)
    for x in (-1.96, 0.0, 1.96):
        m.add(lathe([(0.10, -0.07), (0.155, -0.06), (0.155, 0.06), (0.10, 0.07)], 10, wear=0), IRON, (x, 0, 0.2), (0, 0, 90), shade=1.7)
    for x in (-1.0, 1.0):
        m.add(hoop(0.09, 0.07, 0.025, 10, 0), IRON, (x, 0, 0.2), (0, 0, 90), shade=1.5)
        m.add(block(0.09, 0.42, 0.05, 0.01), IRON, (x, -0.21, 0), shade=1.5)
        m.add(cube(0.05, 0.05, 0.12, 0), IRON, (x, -0.025, 0.06), shade=1.4)
        for y in (-0.16, 0.16):
            m.add(lathe([(0.025, 0), (0, 0.025)], 6, wear=0), GOLD, (x, y, 0.05), (90, 0, 0))
    for x in (-1.5, 0.6):
        # 이음매에 낀 푸른 녹
        m.add(hoop(0.096, 0.16, 0.004, 9, 0), SLATE, (x, 0, 0.2), (0, 0, 90), shade=0.8)


def cog(m):
    """이의 끝이 반지름 1인 낡은 톱니바퀴. z축을 감고 뒤는 벽이다."""
    teeth, outer, inner = 18, [], []
    for k in range(teeth):
        for part, r in ((0.0, 0.87), (0.16, 0.87), (0.26, 1.0), (0.56, 1.0), (0.66, 0.87)):
            t = -math.tau * (k + part) / teeth
            outer.append((r * math.cos(t), r * math.sin(t)))
            inner.append((0.70 * math.cos(t), 0.70 * math.sin(t)))
    n = len(outer)
    points = [(*p, z) for ring, z in ((outer, 0.0), (outer, 0.13), (inner, 0.13), (inner, 0.0)) for p in ring]
    m.add(bent(points, [(j * n + k, j * n + (k + 1) % n, (j + 1) * n + (k + 1) % n, (j + 1) * n + k)[::-1] for j in range(3) for k in range(n)]), GOLD, shade=0.62)
    m.add(hoop(0.76, 0.03, 0.035, 36, 0), IRON, (0, 0, 0.135), (90, 0, 0), shade=1.6)
    for k in range(6):
        a = math.radians(60 * k)
        # 살 사이가 물고기 부레 모양으로 트인다.
        spoke = curve([(0.12, 0.0, 0), (0.42, 0.07, 0), (0.73, 0.0, 0)], 4)
        turn = Matrix.Rotation(a, 2)
        m.add(bar([turn @ Vector((p.x, p.y)) for p in spoke], 0.13, 0.0, 0.11), GOLD, shade=0.6)
        m.add(lathe([(0.035, 0), (0.03, 0.02), (0, 0.03)], 6, wear=0), IRON, (0.79 * math.cos(a + 0.5), 0.79 * math.sin(a + 0.5), 0.13), (90, 0, 0), shade=1.6)
    m.add(lathe([(0.24, 0), (0.24, 0.12), (0.18, 0.16), (0.12, 0.16), (0.10, 0.24), (0.0, 0.25)], 14, wear=0), GOLD, tilt=(90, 0, 0), shade=0.75)


RUINS = [
    ("Balustrade", balustrade, {"deep": 0.3}), ("GemMount", gem_mount, {"wall": False, "deep": 0.2}), ("Cornice", cornice, {"deep": 0.2}),
    ("Isle", isle, {"wall": False}), ("Claw", claw, {"wall": False, "deep": 0.15}), ("Turret", turret, {"wall": False, "deep": 0.3}),
    ("Medallion", medallion, {"glow": True}), ("Runner", runner, {"glow": True}), ("Pages", pages, {"glow": True}),
    ("Tapestry", tapestry, {"deep": 0.15}), ("Candles", candles, {"wall": False, "deep": 0.15}), ("Brazier", brazier, {"wall": False, "deep": 0.2}),
    ("FallenChandelier", fallen_chandelier, {"wall": False, "deep": 0.25}), ("HighChair", high_chair, {"wall": False, "deep": 0.3}),
    ("HighSeat", high_seat, {"wall": False}), ("Conduit", conduit, {"deep": 0.2}), ("Cog", cog, {"deep": 0.2}),
]

export(RUINS)
