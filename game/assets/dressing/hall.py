"""성 안의 벽과 천장. 둥근 천장의 갈비뼈와 판, 벽기둥, 큰 창, 막힌 홍예, 큰 샹들리에와 바닥에 놓는 촛대, 석상, 책장을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/hall.py -- \\
    game/assets/dressing/hall.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위, +z가 앞.
- HallSheet부터 HallGreatFlames까지는 게임이 뒷면을 그리지 않는다. 얇은 잎이나 천을 한 겹으로 두면 뒤에서 사라진다.
- 이어 놓는 것: HallShaft는 높이 3, HallArcade와 HallTriforium은 너비 8, 천장은 8 x 12마다 되풀이된다.
- HallBase는 밑, HallCapital과 HallCorbel은 윗면이 원점이고 셋 다 HallShaft를 감싼다. HallCapital의 윗면이 홍예가 시작되는 높이다.
- 천장은 꼭대기가 원점이고 y -4.5에서 시작한다. x ±4와 z ±6의 갈비뼈는 반쪽이라 이웃한 칸의 반쪽과 만나 하나가 된다.
- 벽과 천장의 판은 흰빛에 그늘만 담는다. 층의 돌빛은 게임이 곱한다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import slim, worn

WHITE = (0xFFFFFF,)
BLACK = (0x2A2D33, 0x32363D)
LEATHER = (0x4A2620, 0x2A332E, 0x2A2E3A, 0x4E3A24, 0x3A2A24, 0x5A4C38, 0x2E2630, 0x3E4044, 0x33241E)
OAK = (0x3E2C20, 0x483426, 0x35261C)


def tint(m, first, group, much=0.10):
    """first 뒤의 면을 group개씩 한 돌로 보고 돌마다 조금씩 다르게 칠한다."""
    faces = m.bm.faces
    faces.ensure_lookup_table()
    k = 1.0
    for i, f in enumerate(faces[first:]):
        if i % group == 0:
            k = random.uniform(1 - much, 1 + much)
        for l in f.loops:
            c = l[m.paint]
            l[m.paint] = (c[0] * k, c[1] * k, c[2] * k, 1)


def moulded(m, path, section, closed=False, stone=2, shade=1.0, colors=TRIM, at=(0, 0, 0)):
    """홍예돌 두 마디마다 돌빛이 바뀌는 쇠시리"""
    first = len(m.bm.faces)
    m.add(mould(path, section, closed), colors[:1], at, shade=shade)
    tint(m, first, stone * (len(section) - 1))


def rod(wide, low, high):
    """창살의 단면. 앞은 둥근 등, 옆은 오목한 골이다."""
    w = wide / 2
    middle = low + (high - low) * 0.55
    return [(-w, low), (-w, middle - 0.02), (-w * 0.42, middle + 0.02), (-w * 0.34, high), (w * 0.34, high), (w * 0.42, middle + 0.02), (w, middle - 0.02), (w, low)]


def slim_rod(wide, low, high):
    w = wide / 2
    return [(-w, low), (-w * 0.4, high), (w * 0.4, high), (w, low)]


def plate(m, outer, inner, z, low, shade=1.0, closed=False, colors=TRIM):
    """테두리 outer와 잎 모양 inner 사이를 메운 얇은 돌판. 안쪽 옆면이 low까지 내려간다. 길은 mould와 같은 쪽으로 돈다."""
    n = len(outer)
    points = [(*p, z) for p in outer] + [(*p, z) for p in inner] + [(*p, low) for p in inner]
    faces = []
    for k in range(n if closed else n - 1):
        j = (k + 1) % n
        for a, b in ((0, n), (n, 2 * n)):
            quad = [a + k, b + k, b + j, a + j]
            # 잎의 끝에서 두 길이 만나는 자리는 세모다.
            spots = [Vector(points[i]) for i in quad]
            keep = [quad[i] for i in range(4) if (spots[i] - spots[i - 1]).length > 1e-4]
            if len(keep) > 2:
                faces.append(keep)
    m.add(bent(points, faces), colors, shade=shade)


def trefoil(x, a, spring, r, steps=4):
    """뾰족한 홍예와 그 안을 세 잎으로 판 길. 왼쪽 밑에서 오른쪽 밑으로 간다."""
    outer, inner = [], []
    c = r - a
    for k in range(4 * steps + 1):
        t = math.pi * (1 - k / (4 * steps))
        u, v = math.cos(t), math.sin(t)
        # 홍예의 가운데에서 t 쪽으로 뻗어 바깥 원에 닿는 거리
        far = -c * abs(u) + math.sqrt(r * r - (c * v) ** 2)
        off = (t + math.pi / 4) % (math.pi / 2) - math.pi / 4
        leaf_ = 0.53 * math.cos(off) + math.sqrt(0.47 ** 2 - (0.53 * math.sin(off)) ** 2)
        leaf_ *= a * (1 + 0.30 * v ** 6)
        outer.append((x + far * u, spring + far * v))
        inner.append((x + min(leaf_, far * 0.98) * u, spring + min(leaf_, far * 0.98) * v))
    return outer, inner


def leafed(x, y, r, count, deep, turn=90, steps=4):
    """여러 잎으로 판 둥근 창의 바깥 원과 안쪽 잎. 시계 방향으로 돈다."""
    outer, inner = [], []
    c, R = r * (1 - deep), r * deep
    for k in range(count * steps):
        # 잎이 만나는 뾰족한 끝에 마디를 모아 끝이 무뎌지지 않게 한다.
        part = k % steps / steps * 2
        part = part ** 1.25 if part <= 1 else 2 - (2 - part) ** 1.25
        a = -math.tau * (k // steps + part / 2 + 0.5) / count
        off = (a + math.pi / count) % (math.tau / count) - math.pi / count
        far = c * math.cos(off) + math.sqrt(max(R * R - (c * math.sin(off)) ** 2, 0))
        t = a + math.radians(turn)
        outer.append((x + r * math.cos(t), y + r * math.sin(t)))
        inner.append((x + far * math.cos(t), y + far * math.sin(t)))
    return outer, inner


# ---- 벽

def flat(m, outline):
    m.add(bent([(x, y, 0) for x, y in outline], [range(len(outline))]), WHITE)


def whiten(m, light):
    """판의 꼭짓점마다 light(위치)로 그늘을 담는다."""
    for f in m.bm.faces:
        for l in f.loops:
            k = min(max(light(l.vert.co), 0), 1)
            l[m.paint] = (k ** 1.03, k ** 1.02, k, 1)


def sheet(m):
    flat(m, [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)])
    whiten(m, lambda p: 1)


def vault(s):
    """가운데 0에서 1, 끝 1에서 0인 뾰족한 홍예의 높이. 정삼각형 위에 그린 홍예다."""
    return math.sqrt(max(4 - (abs(s) + 1) ** 2, 0) / 3)


def spans(n):
    """-1에서 1까지, 호를 고르게 나눈 자리. 갈비뼈와 판이 같은 자리에서 꺾여야 틈이 없다."""
    half = [2 * math.cos(math.pi / 3 * k / n) - 1 for k in range(n)]
    return [-s for s in half] + [0.0] + half[::-1]


def lunette(m):
    """원점은 밑변의 가운데다."""
    s = spans(6)[::-1]
    rim = [(4 * u, 4.5 * vault(u), 0) for u in s]
    inner = [(x * 0.82, y * 0.86, 0) for x, y, _ in rim]
    n = len(rim)
    m.add(bent(rim + inner, [(k, k + 1, n + k + 1, n + k) for k in range(n - 1)] + [range(n, 2 * n)]), WHITE)
    whiten(m, lambda p: 0.52 if any((p - Vector(q)).length < 1e-3 for q in rim[1:-1]) else 0.95)


# 벽기둥의 평면. 굵은 기둥 하나와 가는 기둥 둘, 사이는 오목하다.
SHAFT = [(-0.50, 0), (-0.50, 0.07), (-0.455, 0.09)] + arc(-0.335, 0.15, 0.125, 195, 10, 4) + arc(0, 0.27, 0.215, 205, -25, 6) + arc(0.335, 0.15, 0.125, 170, -15, 4) + [(0.455, 0.09), (0.50, 0.07), (0.50, 0)]


def shaft(m):
    """3m마다 되풀이되는 벽기둥. 밑에 고리를 두른다."""
    m.add(column(SHAFT, [(0, 1.0), (0.035, 1.09), (0.105, 1.09), (0.14, 1.0), (3.0, 1.0)]), TRIM)


def base(m):
    """벽기둥의 밑동. 벽에서 0.72 나온다."""
    foot = [(-0.66, 0), (-0.66, 0.34), (-0.52, 0.48), (-0.34, 0.48), (-0.24, 0.70), (0.24, 0.70), (0.34, 0.48), (0.52, 0.48), (0.66, 0.34), (0.66, 0)]
    m.add(crisp(worn(column(foot, [(0, 1.0), (0.40, 1.0), (0.47, 0.90)]), 0.010, 5)), TRIM, shade=0.92)
    # 기둥마다 두른 다락식 밑받침
    for x, z, r in ((-0.335, 0.15, 0.125), (0, 0.27, 0.215), (0.335, 0.15, 0.125)):
        k = 1 if r > 0.2 else 0.8
        ring = [(r + 0.13 * k, 0.45), (r + 0.155 * k, 0.51), (r + 0.12 * k, 0.58), (r + 0.045 * k, 0.63), (r + 0.09 * k, 0.70), (r + 0.06 * k, 0.76), (r + 0.01, 0.80)]
        m.add(drum(ring, 8 if r > 0.2 else 6), TRIM, (x, 0, z), shade=1.06)
    m.add(column(SHAFT, [(0.45, 1.02), (0.90, 1.005)]), TRIM)


def crocket(size, sides=5):
    """기둥머리에서 말려 나온 잎. 뿌리가 원점이고 +z로 뻗어 끝이 안으로 말린다."""
    path = [(-0.06, -0.06, 0.05, 0.04), (0.30, 0.03, 0.25, 0.09), (0.74, 0.14, 0.27, 0.07), (0.98, 0.36, 0.19, 0.08), (0.90, 0.60, 0.17, 0.14), (0.68, 0.56, 0.06, 0.06)]
    rings = []
    for i, (y, z, w, t) in enumerate(path):
        a, b = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]
        way = Vector((b[0] - a[0], b[1] - a[1])).normalized()
        out = Vector((-way.y, way.x))
        rings.append([tuple(size * c for c in (w * math.cos(q), y + out.x * t * math.sin(q), z + out.y * t * math.sin(q))) for q in (math.tau * (k + 0.25) / sides for k in range(sides))])
    bm = loft(rings, caps=False)
    return bm


def crisp(bm, angle=30):
    """둥글게 이어 칠하는 모형에서 이 조각의 모서리는 날을 세운다."""
    bm.normal_update()
    for e in bm.edges:
        e.smooth = not (e.is_manifold and e.calc_face_angle() > math.radians(angle))
    return bm


def around(t, r, squash=1.0):
    """벽기둥 앞을 도는 자리. t는 -1(왼쪽)에서 1(오른쪽)."""
    a = math.radians(90 - 78 * t)
    return r * math.cos(a), r * math.sin(a) * squash, 90 - math.degrees(a)


def capital(m):
    """원점은 윗면이고 홍예가 시작되는 높이다. 두 줄로 말린 잎이 받침돌을 떠받친다."""
    m.add(column(SHAFT, [(-0.90, 1.0), (-0.88, 1.10), (-0.83, 1.12), (-0.79, 1.02), (-0.60, 1.04), (-0.36, 1.14), (-0.22, 1.28)]), TRIM)
    top = [(-0.70, 0), (-0.70, 0.30), (-0.50, 0.50), (-0.30, 0.52), (-0.22, 0.74), (0.22, 0.74), (0.30, 0.52), (0.50, 0.50), (0.70, 0.30), (0.70, 0)]
    m.add(crisp(column(top, [(-0.24, 0.84), (-0.18, 0.94), (-0.13, 0.94), (-0.11, 1.0), (-0.02, 1.0), (0.0, 0.97), (0.0, 0.0)])), TRIM, shade=1.08)
    for y, size, spots in ((-0.80, 0.34, (-0.92, -0.46, 0.0, 0.46, 0.92)), (-0.60, 0.40, (-1.0, -0.66, -0.23, 0.23, 0.66, 1.0))):
        for t in spots:
            x, z, turn = around(t, 0.44)
            # 가운데 굵은 기둥이 앞으로 나온 만큼 잎도 나온다.
            z = z if abs(t) < 0.5 else z * 0.8
            m.add(crocket(size * random.uniform(0.94, 1.06)), TRIM, (x, y, z), (0, turn, 0), shade=1.12)


def corbel_foot(m):
    """벽기둥이 벽 중간에서 시작할 때 받치는 까치발. 원점은 윗면이다."""
    m.add(crisp(column([(-0.6, 0), (-0.6, 0.30), (-0.42, 0.50), (-0.22, 0.58), (0.22, 0.58), (0.42, 0.50), (0.6, 0.30), (0.6, 0)], [(-0.30, 0.80), (-0.24, 0.94), (-0.18, 0.94), (-0.14, 1.0), (-0.04, 1.0), (0.0, 0.94), (0.0, 0.0)])), TRIM, shade=1.08)
    m.add(drum([(0.0, -1.40), (0.07, -1.35), (0.10, -1.28), (0.06, -1.20), (0.10, -1.12), (0.17, -0.90), (0.28, -0.62), (0.45, -0.34), (0.50, -0.26)], 8, 0.92), TRIM)
    for t in (-0.75, -0.25, 0.25, 0.75):
        x, z, turn = around(t, 0.21)
        m.add(crocket(0.52), TRIM, (x, -0.84, z * 0.92), (0, turn, 0), shade=1.12)


# ---- 창. 돌틀과 유리는 원점이 같다. 유리 앞으로 0.55 나온 겹겹의 쇠시리가 깊은 창문턱처럼 보인다.

A, SILL, SPRING, R = 1.55, 1.0, 5.35, 3.10
SIDE = 1.033
EYES = [(0, 7.05, 0.80, 6, 0.36), (-0.926, 6.14, 0.50, 4, 0.44), (0.926, 6.14, 0.50, 4, 0.44)]


def lights():
    """세 갈래 창의 (가운데, 반폭, 홍예가 시작되는 높이)"""
    return (-SIDE, 0.49, 4.62), (0.0, 0.49, 5.28), (SIDE, 0.49, 4.62)


def window(m):
    path = arch(A, SILL, SPRING, R, 8, 2)
    moulded(m, path, [(-0.02, 0.03), (-0.02, 0.17), (0.05, 0.20), (0.10, 0.15), (0.16, 0.27), (0.23, 0.29), (0.28, 0.23), (0.35, 0.44), (0.42, 0.51), (0.49, 0.49), (0.54, 0.38), (0.54, 0.0)], shade=1.0)
    # 빗물막이 돌띠와 그 끝을 받친 매듭
    hood = arch(A, SPRING - 0.25, SPRING, R, 8)
    moulded(m, hood, [(0.52, 0.30), (0.54, 0.52), (0.60, 0.56), (0.66, 0.46), (0.67, 0.0)], shade=1.08)
    for side in (-1, 1):
        m.add(lathe([(0, -0.26), (0.05, -0.22), (0.12, -0.10), (0.14, 0.0), (0.10, 0.08), (0, 0.10)], 7, wear=0.012), TRIM, (side * (A + 0.60), SPRING - 0.30, 0.32), shade=1.06)
        # 문설주의 가는 기둥
        m.add(drum([(0.125, SILL), (0.125, SILL + 0.16), (0.085, SILL + 0.24), (0.062, SILL + 0.32), (0.062, SPRING - 0.34), (0.095, SPRING - 0.30), (0.07, SPRING - 0.25), (0.13, SPRING - 0.06), (0.14, SPRING)], 6), TRIM, (side * (A + 0.29), 0, 0.27), shade=1.1)
    # 물이 흐르는 창턱과 그 밑의 돌띠
    sill = [(-1.0, 0.0), (-0.96, 0.16), (-0.88, 0.20), (-0.80, 0.14), (-0.74, 0.20), (-0.66, 0.52), (-0.58, 0.60), (-0.50, 0.58), (0.0, 0.10), (0.02, 0.03)]
    n = len(sill)
    ends = [(x, SILL + u, z) for x in (-2.1, 2.1) for u, z in sill]
    m.add(bent(ends, [(k, n + k, n + k + 1, k + 1) for k in range(n - 1)] + [range(n), range(n, 2 * n)[::-1]]), TRIM, shade=1.05)
    # 세 갈래 창살
    for side in (-1, 1):
        moulded(m, [(side * SIDE / 2, SILL), (side * SIDE / 2, 5.30)], rod(0.15, 0.03, 0.19), shade=1.04)
    for x, a, y in lights():
        moulded(m, [(x + px, py) for px, py in arch(a, y, y, a * 1.55, 4)], slim_rod(0.10, 0.03, 0.17), stone=4, shade=1.06)
        outer, inner = trefoil(x, a, y, a * 1.55, 4)
        plate(m, outer, inner, 0.11, 0.03)
        if x:
            side = math.copysign(1, x)
            m.add(mould([(x + side * 0.49, SILL), (x + side * 0.49, y)], slim_rod(0.10, 0.03, 0.17)), TRIM, shade=1.04)
    for x, y, r, count, deep in EYES:
        outer, inner = leafed(x, y, r - 0.03, count, deep, 90 if count == 6 else 45, 4)
        moulded(m, arc(x, y, r, 360, 0, 24 if r > 0.6 else 16)[:-1], slim_rod(0.13 if r > 0.6 else 0.11, 0.03, 0.185), True, shade=1.06)
        plate(m, outer, inner, 0.12, 0.03, closed=True)
    # 유리를 붙드는 쇠막대
    for y in (2.1, 3.2, 4.3):
        m.add(mould([(-A, y), (A, y)], [(-0.022, 0.04), (-0.022, 0.075), (0.022, 0.075), (0.022, 0.04)]), IRON, shade=0.7)


def glass(m):
    """달빛이 비치는 유리. 납틀은 셰이더가 그리므로 구름처럼 번지는 빛깔만 담는다."""
    z, wide = 0.045, A + 0.02
    rows = [SILL - 0.02 + (SPRING - SILL) * k / 7 for k in range(8)]
    n = 9
    points = [(wide * (2 * i / (n - 1) - 1), y, z) for y in rows for i in range(n)]
    faces = [(j * n + i, j * n + i + 1, (j + 1) * n + i + 1, (j + 1) * n + i) for j in range(len(rows) - 1) for i in range(n - 1)]
    m.add(bent(points, faces), WHITE)
    # 창머리는 바닥줄에서 홍예의 윤곽까지 세 줄로 좁아진다.
    rim = [(0, rows[-1])] + [(x, y) for x, y in arch(wide, SPRING, SPRING, R, 8)]
    middle = Vector((0, 6.2))
    head = [Vector(p) for p in rim[1:]]
    ring = [middle + (p - middle) * 0.5 for p in head]
    k = len(head)
    m.add(bent([(*p, z) for p in head + ring] + [(*middle, z)], [(i, k + i, k + i + 1, i + 1) for i in range(k - 1)] + [(k + i, 2 * k, k + i + 1) for i in range(k - 1)] + [(k - 1, 2 * k - 1, k, 0), (2 * k - 1, 2 * k, k)]), WHITE)

    def color(p):
        # 달은 창의 위쪽에 있고, 둘레는 때가 끼어 어둡다.
        glow = 1.05 - 0.55 * min((Vector((p.x * 1.5, p.y - 5.6)).length / 5.6) ** 1.3, 1)
        glow *= 1 + 0.22 * noise.noise(Vector((p.x * 0.8, p.y * 0.5, 2.0))) + 0.16 * noise.noise(Vector((p.x * 2.3, p.y * 1.4, 5.0)))
        glow *= 0.72 if abs(p.x) > A - 0.05 else 1.0
        hue = noise.noise(Vector((p.x * 1.1 + 4, p.y * 0.7, 8.0)))
        return (glow * (0.80 + 0.16 * hue), glow * (0.89 + 0.04 * hue), glow)
    for f in m.bm.faces:
        for l in f.loops:
            l[m.paint] = (*(min(max(c, 0), 1) for c in color(l.vert.co)), 1)


# ---- 막힌 홍예와 어두운 회랑

def course(m, y, section, shade=1.05):
    m.add(mould([(-4, y), (4, y)], section), TRIM, shade=shade)


def pillarets(m, spots, foot, top, r, z):
    """홍예를 받친 가는 기둥. 양 끝의 것은 이웃한 칸과 반씩 나눈다."""
    for x in spots:
        bm = drum([(r * 2.0, foot), (r * 1.8, foot + r * 1.2), (r, foot + r * 2.8), (r, top - r * 5), (r * 1.35, top - r * 4.2), (r * 2.2, top)], 5)
        if abs(x) > 3.99:
            side = -1 if x > 0 else 1
            bmesh.ops.bisect_plane(bm, geom=[*bm.verts, *bm.edges, *bm.faces], plane_co=(0, 0, 0), plane_no=(side, 0, 0), clear_inner=True)
        m.add(bm, TRIM, (x, 0, z), shade=1.1)


def wall_plate(m, curves, top, z, shade=0.98):
    """홍예 위를 메운 벽판"""
    for path in curves:
        n = len(path)
        points = [(*p, z) for p in path] + [(p[0], top, z) for p in path]
        faces = [(k, k + 1, n + k + 1, n + k) for k in range(n - 1)]
        m.add(bent(points, faces), TRIM, shade=shade)


def arcade_blind(m):
    """벽 아래에 두른 막힌 홍예 넷. 밑은 걸터앉는 돌턱, 위는 돌띠다."""
    section = [(-0.01, 0.15), (0.0, 0.25), (0.06, 0.29), (0.13, 0.17)]
    curves = []
    for k in range(4):
        x = -3 + 2 * k
        path = [(x + px, py) for px, py in arch(0.86, 2.25, 2.25, 1.32, 4)]
        curves.append([(x - 1, 2.25)] + path + [(x + 1, 2.25)])
        m.add(bent([(px, py, 0.012) for px, py in [(x - 0.9, 0.5), *[(a, b) for a, b in path], (x + 0.9, 0.5)]], [range(11)[::-1]]), BRICK, shade=0.92)
        moulded(m, path, section, shade=1.06)
        outer, inner = trefoil(x, 0.86, 2.25, 1.32, 4)
        plate(m, outer, inner, 0.15, 0.02, 0.95)
    wall_plate(m, curves, 3.62, 0.17)
    pillarets(m, (-4, -2, 0, 2, 4), 0.50, 2.27, 0.062, 0.13)
    course(m, 0.0, [(0.0, 0.40), (0.34, 0.40), (0.40, 0.45), (0.47, 0.42), (0.50, 0.33), (0.50, 0.0)], 0.95)
    course(m, 3.62, [(0.0, 0.17), (0.05, 0.27), (0.12, 0.29), (0.20, 0.22), (0.38, 0.0)], 1.08)


def triforium(m):
    """벽 위쪽의 어두운 회랑. 홍예마다 작은 홍예 둘과 네 잎 창이 들었다."""
    for k in range(4):
        x = -3 + 2 * k
        path = [(x + px, py) for px, py in arch(0.80, 1.35, 1.35, 1.12, 5)]
        back = [(x - 0.80, 0.30), *path, (x + 0.80, 0.30)]
        m.add(bent([(*p, 0.012) for p in back], [range(len(back))[::-1]]), DARK, shade=0.35)
        moulded(m, path, [(0.0, 0.015), (0.0, 0.26), (0.06, 0.31), (0.12, 0.20)], shade=1.08)
        wall_plate(m, [[(x - 1, 1.35)] + path + [(x + 1, 1.35)]], 2.64, 0.20)
        for side in (-1, 1):
            small = [(x + side * 0.40 + px, py) for px, py in arch(0.37, 1.18, 1.18, 0.56, 3)]
            m.add(mould(small, [(-0.045, 0.02), (0.0, 0.16), (0.045, 0.02)]), TRIM, shade=1.0)
        outer, inner = leafed(x, 1.98, 0.25, 4, 0.44, 45, 2)
        plate(m, outer, inner, 0.13, 0.02, closed=True)
        # 작은 홍예와 큰 홍예 사이의 돌판
        for side in (-1, 1):
            m.add(bent([(x + side * 0.04, 1.62, 0.10), (x + side * 0.40, 1.60, 0.10), (x + side * 0.62, 1.72, 0.10), (x + side * 0.30, 1.98, 0.10)], [(0, 1, 2, 3) if side > 0 else (3, 2, 1, 0)]), TRIM, shade=0.8)
    pillarets(m, (-4, -2, 0, 2, 4), 0.30, 1.37, 0.07, 0.14)
    pillarets(m, (-3, -1, 1, 3), 0.30, 1.20, 0.045, 0.07)
    course(m, 0.0, [(0.0, 0.0), (0.03, 0.22), (0.10, 0.30), (0.17, 0.27), (0.21, 0.32), (0.28, 0.32), (0.32, 0.18), (0.32, 0.0)])
    course(m, 2.64, [(0.0, 0.20), (0.05, 0.30), (0.12, 0.32), (0.20, 0.24), (0.36, 0.0)], 1.08)


# ---- 천장

RIB = [(0.19, -0.22), (0.19, 0.11), (0.10, 0.20), (0.125, 0.32), (0.04, 0.42)]
HALF = [(0.21, -0.12), (0.21, 0.11), (0.115, 0.20), (0.14, 0.35), (0.0, 0.46)]


def rib(path, across, section):
    """공간의 길을 따라가는 갈비뼈. section은 (옆, 판에서 나온 깊이)를 +across 쪽에서 -across 쪽으로 적는다."""
    path, across = [Vector(p) for p in path], Vector(across).normalized()
    points = []
    for i, p in enumerate(path):
        before = (p - path[i - 1]).normalized() if i else None
        after = (path[i + 1] - p).normalized() if i < len(path) - 1 else None
        way = ((before or after) + (after or before)).normalized()
        out = way.cross(across)
        out = -out if out.y > 0 or (abs(out.y) < 1e-6 and out.dot(p) > 0) else out
        points += [p + across * u + out * v for u, v in section]
    k = len(section)
    faces = [(i * k + j, i * k + j + 1, (i + 1) * k + j + 1, (i + 1) * k + j) for i in range(len(path) - 1) for j in range(k - 1)]
    bm = bent(points, faces)
    # 길의 방향에 따라 안팎이 뒤집힌다. 갈비뼈의 등마루는 판의 반대쪽을 본다.
    bm.normal_update()
    middle = path[len(path) // 2]
    down = Vector((0, -1, 0))
    ridge = max(bm.faces, key=lambda f: (f.calc_center_median() - middle).dot(down) if (f.calc_center_median() - middle).length < 2.5 else -9)
    if ridge.normal.dot(down) < 0:
        bmesh.ops.reverse_faces(bm, faces=bm.faces)
    return bm


FULL = RIB + [(-u, v) for u, v in RIB[::-1]]


def bones(m, ends=(6, 6, 6, 6), n=6):
    """한 칸의 갈비뼈. ends는 네 귀퉁이에서 올라온 대각선 갈비뼈가 끊기는 마디다."""
    s = spans(n)
    for (a, b), stop in zip(((-1, -1), (1, -1), (1, 1), (-1, 1)), ends):
        half = [(4 * a * u, 4.5 * (vault(u) - 1), 6 * b * u) for u in [-v for v in s[:n + 1]]][:stop + 1]
        first = len(m.bm.faces)
        m.add(rib(half, (6 * b, 0, -4 * a), FULL), TRIM[:1], shade=1.04)
        tint(m, first, len(FULL) - 1)
        if stop < n:
            # 부러진 갈비뼈의 거친 끝
            p, q = Vector(half[-1]), Vector(half[-2])
            m.add(worn(cube(0.34, 0.42, 0.34, 0.06), 0.05, 5), BRICK, tuple(p + (p - q) * 0.02 - Vector((0, 0.34, 0))), (random.uniform(-15, 15), 40, 20), shade=0.9)
    for side in (-1, 1):
        for path, across in (([(side * 4, 4.5 * (vault(u) - 1), 6 * u) for u in s], (-side, 0, 0)), ([(4 * u, 4.5 * (vault(u) - 1), side * 6) for u in s], (0, 0, -side))):
            first = len(m.bm.faces)
            m.add(rib(path, across, HALF), TRIM[:1], shade=1.02)
            tint(m, first, len(HALF) - 1)


def boss(m):
    """갈비뼈가 만나는 머릿돌. 겹겹이 돌려 깎았다."""
    m.add(lathe([(0.0, -0.70), (0.13, -0.68), (0.19, -0.60), (0.16, -0.55), (0.40, -0.50), (0.45, -0.42), (0.34, -0.34), (0.34, 0.05)], 10, wear=0.006), TRIM, shade=1.1)


def ribs(m):
    bones(m)
    boss(m)
    veil = Part("veil")
    cells(veil, 6)
    m.veil = veil.bm


def cells(m, n, gone=lambda x, z: False):
    s = spans(n)
    points = [(4 * u, 4.5 * (max(vault(u), vault(v)) - 1), 6 * v) for v in s for u in s]
    w = len(s)
    faces = []
    for j in range(w - 1):
        for i in range(w - 1):
            a, b, c, d = j * w + i, j * w + i + 1, (j + 1) * w + i + 1, (j + 1) * w + i
            # 네모를 대각선 갈비뼈와 나란히 갈라야 골이 곧다.
            if not gone(*((points[a][q] + points[c][q]) / 2 for q in (0, 2))):
                faces += [(a, b, c), (a, c, d)] if (i < n) == (j < n) else [(a, b, d), (b, c, d)]
    m.add(bent(points, faces), WHITE)


def dusk(p):
    """갈비뼈 곁과 기둥 위의 구석이 어두운 판의 그늘"""
    u, v = abs(p.x) / 4, abs(p.z) / 6
    seam = min(abs(u - v), 1 - max(u, v))
    return (0.50 + 0.46 * min(seam / 0.22, 1)) * (0.80 + 0.20 * min(-4.5 - p.y, 0) / -2.2 if p.y < -2.3 else 1.0) * (1 + 0.10 * noise.noise(p * 0.7 + Vector((3, 1, 7))))


def web(m):
    cells(m, 6)
    whiten(m, dusk)


def broken(m):
    """뚫린 천장. 판의 두께가 보이는 들쭉날쭉한 구멍과 끊긴 갈비뼈다. 갈비뼈까지 담장 돌로 그리므로, 판이 어두운 만큼 층의 돌빛을 1.8배로 곱한다."""
    def edge(x, z):
        a = math.atan2(z - 0.6, x + 0.3)
        return math.hypot((x + 0.3) / 2.5, (z - 0.6) / 3.7) < 1 + 0.30 * noise.noise(Vector((math.cos(a) * 1.7, math.sin(a) * 1.7, 4.0))) + 0.16 * noise.noise(Vector((x * 1.4, z * 1.4, 9.0)))
    cells(m, 8, edge)
    bm = m.bm
    rim = [v for v in bm.verts if any(e.is_boundary for e in v.link_edges) and abs(v.co.x) < 3.9 and abs(v.co.z) < 5.9]
    for v in rim:
        v.co.x += random.uniform(-0.16, 0.16)
        v.co.z += random.uniform(-0.2, 0.2)
    bm.normal_update()
    whiten(m, lambda p: 0.36 * (1 + 0.10 * noise.noise(p * 0.7)))
    first = len(bm.faces)
    # 구멍의 둘레를 위로 세워 돌의 두께를 보인다.
    sides = []
    for e in bm.edges:
        if e.is_boundary and all(abs(v.co.x) < 3.9 and abs(v.co.z) < 5.9 for v in e.verts):
            a, b = (e.link_loops[0].vert.co.copy(), e.link_loops[0].link_loop_next.vert.co.copy())
            sides.append((b, a))
    for a, b in sides:
        lift = [p + Vector((random.uniform(-0.05, 0.05), 0.34, random.uniform(-0.05, 0.05))) for p in (b, a)]
        m.add(bent([a, b, *lift], [(0, 1, 2, 3)]), BRICK, shade=random.uniform(0.8, 1.15))
    bones(m, (4, 5, 3, 4))
    bm.faces.ensure_lookup_table()
    for f in bm.faces[first:]:
        for l in f.loops:
            c = l[m.paint]
            l[m.paint] = (c[0] * 2.1, c[1] * 2.1, c[2] * 2.1, 1)


def ring(m):
    """둥근 방의 반쪽 갈비뼈. 꼭대기가 원점이고 -z로 내려간다."""
    s = [-u for u in spans(8)[:9]][::-1]
    path = [(0, 6 * (vault(u) - 1), -6 * u) for u in s]
    first = len(m.bm.faces)
    m.add(rib(path, (1, 0, 0), [(u * 1.25, v * 1.25) for u, v in FULL]), TRIM[:1])
    tint(m, first, len(FULL) - 1)


def pendant(m):
    """두 줄의 천장이 만나는 자리에 매달린 돌. 갈비뼈의 발이 모두 여기 모인다."""
    m.add(crisp(lathe([(0.45, -4.96), (0.60, -4.84), (0.60, -4.78), (0.68, -4.72), (0.68, -4.56), (0.62, -4.48), (0.48, -4.42), (0.48, -4.2)], 8, wear=0, turn=22.5)), TRIM, shade=1.06)
    m.add(lathe([(0.0, -6.70), (0.08, -6.62), (0.10, -6.54), (0.045, -6.44), (0.06, -6.34), (0.15, -6.22), (0.17, -6.14), (0.11, -6.06), (0.14, -5.90), (0.21, -5.70), (0.29, -5.62), (0.29, -5.55), (0.23, -5.48), (0.26, -5.20), (0.42, -4.90)], 10, wear=0.004), TRIM)
    for k in range(8):
        a = math.radians(45 * k)
        m.add(crocket(0.58), TRIM, (0.24 * math.sin(a), -5.46, 0.24 * math.cos(a)), (0, 45 * k, 0), shade=1.12)


# ---- 쇠붙이

def candle(m, at, tall, r=0.038):
    """쇠 접시에 세운 초. at은 접시의 밑이다. 불꽃이 붙는 높이를 돌려준다."""
    x, y, z = at
    m.add(lathe([(0.02, -0.03), (r * 2.5, 0.03), (0.0, 0.05)], 6, wear=0), BLACK, at, shade=1.5)
    m.add(lathe([(r * 1.2, 0.04), (r * 0.92, 0.05 + tall), (0, 0.045 + tall)], 5, wear=0.003), WAX, at)
    return x, y + 0.05 + tall, z


def flame(m, at, size=1.0, sides=5):
    m.add(lathe([(0.0, -0.01), (0.030, 0.045), (0.020, 0.11), (0.0, 0.20)], sides, wear=0), GLASS, at, size=size)


# (반지름, 높이, 초의 수)
TIERS = ((1.48, -6.30, 12), (0.80, -5.55, 6))


def wicks():
    out = []
    for r, y, count in TIERS:
        for k in range(count):
            a = math.tau * (k + 0.5) / count
            out.append(((r * math.cos(a), y + 0.13, r * math.sin(a)), 0.20 + 0.045 * (k * 5 % 4)))
    return out


def great_chandelier(m):
    """검은 쇠고리 두 층에 초 열여덟을 꽂은 큰 샹들리에. 원점은 천장의 고리다."""
    m.add(chain([(0, -0.2, 0), (0, -4.72, 0)], 0.46, 0.034, 3), BLACK, shade=1.2)
    m.add(lathe([(0, -6.96), (0.05, -6.88), (0.03, -6.80), (0.13, -6.68), (0.15, -6.60), (0.05, -6.50), (0.05, -5.30), (0.12, -5.20), (0.15, -5.05), (0.06, -4.92), (0.05, -4.74), (0, -4.70)], 8, wear=0), BLACK, shade=1.4)
    for r, y, count in TIERS:
        n = 28 if r > 1 else 18
        m.add(loft([[((r + u) * math.cos(t), y + v, (r + u) * math.sin(t)) for u, v in ((-0.025, -0.09), (0.025, -0.09), (0.025, 0.09), (-0.025, 0.09))] for t in (math.tau * k / n for k in range(n + 1))], caps=False), BLACK, shade=1.4)
        arms = count // 2
        for k in range(arms):
            a = math.degrees(math.tau * k / arms)
            # 가운데 대에서 흘러나와 고리를 받치는 S자 팔
            m.add(tube([(0.04, y - 0.12, 0), (r * 0.40, y - 0.34, 0), (r * 0.78, y - 0.22, 0), (r, y - 0.05, 0)], [0.030, 0.024], 4, 1), BLACK, tilt=(0, a, 0), shade=1.3)
        if r > 1:
            for k in range(6):
                a = math.tau * k / 6
                m.add(tube([(0.10 * math.cos(a), -5.02, 0.10 * math.sin(a)), (r * math.cos(a), y + 0.06, r * math.sin(a))], [0.016, 0.016], 3, 1), BLACK, shade=1.3)
        for k in range(0, count, 2):
            # 고리 밑의 창끝
            a = math.tau * k / count
            m.add(lathe([(0.03, 0.0), (0.05, 0.05), (0.0, 0.17)], 4, wear=0), BLACK, ((r + 0.02) * math.cos(a), y - 0.09, (r + 0.02) * math.sin(a)), (0, 0, 180), shade=1.5)
    for (x, y, z), tall in wicks():
        candle(m, (x, y, z), tall)


def great_flames(m):
    for (x, y, z), tall in wicks():
        flame(m, (x, y + 0.05 + tall, z), 1.15, 4)


def branches():
    """촛대의 초 일곱: 가운데 하나와 두 층의 여섯. (자리, 길이)"""
    out = [((0, 1.56, 0), 0.17)]
    for k in range(6):
        a = math.tau * k / 6
        r, y = (0.34, 1.36) if k % 2 else (0.24, 1.47)
        out.append(((r * math.cos(a), y, r * math.sin(a)), 0.14 + 0.035 * (k % 3)))
    return out


def candelabrum(m):
    """세 발로 선 쇠 촛대. 원점은 발의 가운데다."""
    m.add(lathe([(0.0, 0.20), (0.05, 0.22), (0.07, 0.28), (0.035, 0.34), (0.022, 0.42), (0.020, 0.66), (0.045, 0.70), (0.05, 0.74), (0.022, 0.79), (0.018, 1.10), (0.055, 1.15), (0.06, 1.20), (0.025, 1.26), (0.020, 1.54), (0.0, 1.56)], 8, wear=0), BLACK, shade=1.4)
    for k in range(3):
        turn = 120 * k + 30
        # 바닥에서 말려 오르는 발
        m.add(tube([(0.03, 0.27, 0), (0.16, 0.30, 0), (0.27, 0.12, 0), (0.36, 0.02, 0), (0.42, 0.06, 0), (0.39, 0.11, 0)], [0.028, 0.024, 0.022, 0.014], 4, 2), BLACK, tilt=(0, turn, 0), shade=1.4)
        m.add(tube([(0.02, 0.50, 0), (0.12, 0.46, 0), (0.15, 0.36, 0), (0.09, 0.32, 0), (0.07, 0.38, 0)], [0.013, 0.009], 4, 2), BLACK, tilt=(0, turn, 0), shade=1.3)
    for k, ((x, y, z), tall) in enumerate(branches()):
        if k:
            r, turn = math.hypot(x, z), -math.degrees(math.atan2(z, x))
            m.add(tube([(0.02, 1.17 if r > 0.3 else 1.24, 0), (r * 0.55, y - 0.24, 0), (r * 0.98, y - 0.17, 0), (r, y - 0.01, 0)], [0.017, 0.014], 4, 2), BLACK, tilt=(0, turn, 0), shade=1.3)
        candle(m, (x, y, z), tall, 0.026)


def candelabrum_flames(m):
    for (x, y, z), tall in branches():
        flame(m, (x, y + 0.05 + tall, z), 0.8)


# ---- 석상과 책장

def fused(pieces, holes, voxel, count):
    """겹친 덩어리들을 한 돌로 녹여 붙이고, 구멍을 파고, 삼각형을 count개로 줄인다."""
    def thing(bms):
        whole = bmesh.new()
        for bm in bms:
            merge(whole, bm)
        mesh = bpy.data.meshes.new("fused")
        whole.to_mesh(mesh)
        whole.free()
        o = bpy.data.objects.new("fused", mesh)
        bpy.context.collection.objects.link(o)
        return o

    def apply(o, kind, **how):
        mod = o.modifiers.new("m", kind)
        for k, v in how.items():
            setattr(mod, k, v)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.modifier_apply(modifier=mod.name)

    body, cut = thing(pieces), thing(holes)
    apply(body, "REMESH", mode="VOXEL", voxel_size=voxel)
    apply(body, "BOOLEAN", operation="DIFFERENCE", object=cut, solver="EXACT")
    apply(body, "REMESH", mode="VOXEL", voxel_size=voxel)
    apply(body, "SMOOTH", factor=0.5, iterations=2)
    apply(body, "DECIMATE", ratio=min(1, count / sum(len(p.vertices) - 2 for p in body.data.polygons)))
    out = bmesh.new()
    out.from_mesh(body.data)
    for o in (body, cut):
        bpy.data.objects.remove(o)
    return out


def lump(at, size, tilt=0.0):
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=4, radius=1)
    bm.transform(Matrix.Translation(at) @ Matrix.Rotation(math.radians(tilt), 4, "X") @ Matrix.Diagonal((*size, 1)))
    return bm


def robe(levels, folds, sides=132):
    """주름진 옷자락. levels는 (높이, 옆 반지름, 앞뒤 반지름, 앞으로 기운 거리, 주름의 깊이 m)."""
    rings = []
    for a, b in zip(levels, levels[1:]):
        for t in (k / 5 for k in range(5)):
            rings.append([p + (q - p) * t for p, q in zip(a, b)])
    rings.append(levels[-1])
    out = []
    for y, rx, rz, lean, deep in rings:
        row = []
        for k in range(sides):
            a = math.tau * k / sides
            # 등이 둥글고 골이 좁은 주름. 굵은 것 사이에 잔 것이 섞인다.
            turn = a * folds + 0.9 * math.sin(a * 2 + 1.0) + 0.35 * math.sin(y * 2.6 + a * 3)
            fold = abs(math.sin(turn / 2)) ** 0.7 - 0.62 + 0.22 * abs(math.sin(turn * 1.1 + 1.3))
            row.append(((rx + deep * fold) * math.cos(a), y, (rz + deep * fold) * math.sin(a) + lean))
        out.append(row)
    return loft(out)


def hooded_statue(m):
    """두 손으로 칼을 짚고 고개를 숙인, 두건 쓴 석상"""
    pale = (0x9A9EA2,)
    k8 = 1 / math.cos(math.pi / 8)
    m.add(crisp(lathe([(0.50 * k8, 0), (0.50 * k8, 0.11), (0.43 * k8, 0.17), (0.405 * k8, 0.20), (0.405 * k8, 0.41), (0.47 * k8, 0.47), (0.47 * k8, 0.53), (0.45 * k8, 0.56)], 8, wear=0.006, turn=22.5)), TRIM)
    pieces = [
        # 바닥에 고인 긴 옷
        robe([(0.54, 0.350, 0.330, 0.00, 0.075), (0.64, 0.325, 0.305, 0.00, 0.075), (0.95, 0.285, 0.255, 0.00, 0.062), (1.25, 0.245, 0.205, 0.00, 0.045), (1.45, 0.225, 0.180, 0.01, 0.030), (1.70, 0.250, 0.180, 0.02, 0.012), (1.90, 0.255, 0.165, 0.03, 0.0), (2.03, 0.180, 0.135, 0.05, 0.0), (2.16, 0.085, 0.09, 0.08, 0.0)], 15),
        # 어깨를 덮고 앞이 짧은 두건의 자락
        robe([(1.72, 0.345, 0.235, 0.02, 0.028), (1.82, 0.338, 0.225, 0.03, 0.022), (1.96, 0.290, 0.190, 0.045, 0.012), (2.08, 0.185, 0.155, 0.065, 0.0), (2.22, 0.130, 0.140, 0.085, 0.0), (2.30, 0.10, 0.10, 0.09, 0.0)], 13),
        # 숙인 머리를 감싼 두건. 뒤는 뾰족하게 처지고 앞은 이마를 덮는다.
        lump((0, 2.315, 0.105), (0.148, 0.195, 0.185), 24),
        lump((0, 2.38, 0.175), (0.125, 0.115, 0.135), 30),
        tube([(0, 2.44, 0.08), (0, 2.43, -0.08), (0, 2.33, -0.17)], [0.095, 0.075, 0.03], 16, 6),
        # 칼자루 위에 포갠 손
        lump((0.028, 1.475, 0.405), (0.058, 0.042, 0.046)), lump((-0.028, 1.515, 0.405), (0.058, 0.042, 0.046)),
    ]
    for side in (-1, 1):
        pieces.append(tube([(side * 0.255, 1.92, 0.04), (side * 0.335, 1.72, 0.08), (side * 0.325, 1.55, 0.18), (side * 0.19, 1.475, 0.32), (side * 0.06, 1.485, 0.39)], [0.085, 0.10, 0.105, 0.10, 0.045], 20, 6))
        # 팔목에서 늘어진 넓은 소매
        pieces.append(tube([(side * 0.215, 1.47, 0.29), (side * 0.25, 1.30, 0.255), (side * 0.27, 1.10, 0.22), (side * 0.275, 0.98, 0.20)], [0.095, 0.085, 0.055, 0.012], 16, 6))
    holes = [lump((0, 2.285, 0.265), (0.088, 0.135, 0.135), 20)]
    m.add(fused(pieces, holes, 0.011, 1950), pale)
    # 두건 속으로 얼핏 보이는 턱과 코
    m.add(slim(lump((0, 2.265, 0.155), (0.062, 0.092, 0.055), 20), 60), pale, shade=0.55)
    blade = [(-0.047, 0), (0, 0.020), (0.047, 0), (0, -0.020)]
    m.add(crisp(loft([[(x * k, y, 0.425 + z * k) for x, z in blade] for y, k in ((0.56, 0.2), (0.68, 0.85), (1.30, 1.0))])), pale, shade=1.05)
    m.add(tube([(-0.18, 1.275, 0.425), (-0.10, 1.31, 0.425), (0, 1.315, 0.425), (0.10, 1.31, 0.425), (0.18, 1.275, 0.425)], [0.030, 0.022, 0.026, 0.022, 0.030], 6, 1), pale, shade=1.08)
    m.add(tube([(0, 1.30, 0.425), (0, 1.56, 0.425)], [0.021, 0.021], 6, 1), pale)
    m.add(lathe([(0, 1.545), (0.040, 1.58), (0.036, 1.605), (0, 1.625)], 8, wear=0), pale, (0, 0, 0.425), shade=1.08)


def bookcase(m):
    """벽에 세운 떡갈나무 책장. 뒤는 벽이라 비운다."""
    deep = 0.03
    m.add(bent([(-1.12, 0.3, deep), (1.12, 0.3, deep), (1.12, 3.4, deep), (-1.12, 3.4, deep)], [(0, 1, 2, 3)]), OAK, shade=0.35)
    m.add(block(2.4, 0.36, 0.54, 0.02), OAK, shade=0.85)
    m.add(mould([(-1.2, 0.34), (1.2, 0.34)], [(0, 0.54), (0.03, 0.59), (0.07, 0.56), (0.08, 0.0)]), OAK, shade=1.15)
    for x in (-1.12, 0.0, 1.12):
        m.add(block(0.13, 3.0, 0.49, 0.018), OAK, (x, 0.42, 0))
        m.add(drum([(0.05, 0.46), (0.05, 0.56), (0.028, 0.62), (0.028, 2.60), (0.05, 2.66), (0.05, 2.74), (0.03, 2.80), (0.03, 3.20)], 5), OAK, (x, 0, 0.49), shade=1.25)
    for k in range(6):
        # 밑판에 새긴 뾰족 홍예
        x = -0.95 + 0.38 * k
        m.add(mould(arch(0.13, 0.06, 0.16, 0.20, 2), [(-0.012, 0.541), (0.008, 0.565), (0.028, 0.541)]), OAK, (x, 0, 0), shade=1.2)
    levels = [0.42, 1.04, 1.62, 2.18, 2.72, 3.24]
    for j, y in enumerate(levels[:5]):
        for side in (-1, 1):
            if j:
                m.add(block(0.99, 0.05, 0.47, 0.008), OAK, (side * 0.56, y - 0.05, 0), shade=1.1)
            x, end = side * 0.56 - 0.485, side * 0.56 + 0.485
            room = levels[j + 1] - y - 0.09
            hue, run = LEATHER[0], 0
            while x < end - 0.045:
                luck = random.random()
                if luck < 0.045 and end - x > 0.36:
                    # 눕혀 쌓은 책
                    up = y
                    for _ in range(random.randint(2, 4)):
                        thick, long = random.uniform(0.04, 0.075), random.uniform(0.24, 0.31)
                        m.add(block(long, thick, random.uniform(0.33, 0.40), 0.008), (random.choice(LEATHER),), (x + 0.17, up, 0), (0, random.uniform(-5, 5), 0), shade=0.6)
                        up += thick
                    x += 0.35
                    continue
                if luck < 0.10:
                    x += random.uniform(0.03, 0.10)
                    continue
                if not run:
                    # 같은 가죽으로 묶은 전집이 몇 권씩 잇는다.
                    hue, run, tall = random.choice(LEATHER), random.randint(1, 5), room * random.uniform(0.72, 0.96)
                run -= 1
                wide = min(random.uniform(0.038, 0.085), end - x)
                h, far = tall * random.uniform(0.97, 1.0), random.uniform(0.36, 0.41)
                lean = random.choice((-6, 5)) if luck > 0.95 and end - x > 0.25 else 0
                s = [(-1, 0.05), (-1, far - 0.018), (-0.55, far), (0.55, far), (1, far - 0.018), (1, 0.05)]
                points = [(u * wide / 2, v, z) for v in (0, h) for u, z in s]
                m.add(bent(points, [(k, k + 1, k + 7, k + 6) for k in (1, 2, 3)] + [(7, 8, 9, 10)]), (hue,), (x + wide / 2, y, 0), (0, 0, lean), shade=0.62)
                if luck > 0.55 and wide > 0.05:
                    m.add(bent([(sx * wide * 0.27, h * sy, far + 0.002) for sx, sy in ((-1, 0.72), (1, 0.72), (1, 0.80), (-1, 0.80))], [(0, 1, 2, 3)]), GOLD, (x + wide / 2, y, 0), (0, 0, lean), shade=0.5)
                x += wide + 0.003 + abs(lean) * 0.004
    m.add(mould([(-1.2, 3.42), (1.2, 3.42)], [(-0.16, 0.48), (-0.12, 0.53), (0.0, 0.53), (0.04, 0.58), (0.10, 0.58), (0.13, 0.50), (0.13, 0.0)]), OAK, shade=1.15)
    for side in (-1, 1):
        x = side * 0.56
        # 맨 위 칸을 두른 홍예와 뾰족한 박공
        outer, inner = trefoil(x, 0.495, 2.70, 0.545, 3)
        top = [(px, 3.28) for px, _ in outer]
        m.add(bent([(*p, 0.47) for p in outer + top], [(k, k + 1, 13 + k + 1, 13 + k) for k in range(12)]), OAK, shade=0.8)
        plate(m, outer, inner, 0.455, 0.42, 1.0, colors=OAK)
        m.add(mould(outer, slim_rod(0.05, 0.44, 0.505)), OAK, shade=1.25)
        m.add(bent([(x - 0.50, 3.55, 0.40), (x + 0.50, 3.55, 0.40), (x, 3.98, 0.40)], [(0, 1, 2)]), OAK, shade=0.8)
        m.add(mould([(x - 0.54, 3.50), (x, 3.96), (x + 0.54, 3.50)], [(0, 0.40), (0.0, 0.47), (0.05, 0.49), (0.08, 0.42), (0.08, 0.0)]), OAK, shade=1.25)
        outer, inner = leafed(x, 3.70, 0.12, 3, 0.5, 90, 3)
        plate(m, outer, inner, 0.44, 0.40, 1.2, True, OAK)
    for x in (-1.12, 0.0, 1.12):
        m.add(lathe([(0.055, 0), (0.055, 0.10), (0.03, 0.14), (0.05, 0.19), (0.02, 0.26), (0.0, 0.42)], 6, wear=0), OAK, (x, 3.55, 0.44), shade=1.25)


HALL = [
    ("HallSheet", sheet, {"glow": True}), ("HallLunette", lunette, {"glow": True}), ("HallBase", base, {"smooth": 50}), ("HallShaft", shaft, {"smooth": 55}),
    ("HallCapital", capital, {"smooth": 80}), ("HallCorbel", corbel_foot, {"smooth": 80}), ("HallWindow", window, {}), ("HallGlass", glass, {"glow": True}),
    ("HallArcade", arcade_blind, {}), ("HallTriforium", triforium, {}), ("HallRibs", ribs, {"wall": False}), ("HallWeb", web, {"glow": True}),
    ("HallBroken", broken, {"wall": False}), ("HallRing", ring, {"wall": False}), ("HallPendant", pendant, {"wall": False, "smooth": 80}),
    ("HallGreatChandelier", great_chandelier, {"wall": False, "deep": 0.2}), ("HallGreatFlames", great_flames, {"glow": True}),
    ("IronCandelabrum", candelabrum, {"wall": False, "deep": 0.2}), ("CandelabrumFlames", candelabrum_flames, {"glow": True}),
    ("HoodedStatue", hooded_statue, {"wall": False, "smooth": 60}), ("Bookcase", bookcase, {"deep": 0.4}),
]

if __name__ == "__main__":
    export(HALL)
