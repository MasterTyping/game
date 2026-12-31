"""새 1층의 다섯째 방, 용마루 달리기의 지붕과 탑. 너새의 탑을 감은 성벽 회랑의 긴 기와지붕과, 그 용마루에 깔린 세 가닥 썰매길을 짓는다.

blender -t 6 --background --factory-startup --python-exit-code 1 --python game/assets/scans/ridge.py -- \\
    game/assets/scans/ridge.glb [이름,이름]

- 돌을 다듬는 연장은 `gutter.py`, 지붕을 이는 연장은 `village.py`의 것이다. 그림은 먼저 지은 `gutter.glb`와 `village.glb`에서 꺼내 써서 스캔 원본이 없어도 짓는다.
- 길의 가운데 선은 `ridge.txt`다. `sim::roof::ridge::tests::chart`가 규칙에서 적는다. 길이 바뀌면 그것부터 다시 뜬다.
- `RidgeRun*`은 그 선을 같은 길이로 나눈 토막이고 원점은 토막의 한가운데의 레일 윗면이다. 돌려 놓지 않는다.
- 끊긴 데와 뜰의 치수는 `sim/src/roof/ridge.rs`에서 바뀌면 여기의 것도 고친다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import gutter as g  # noqa: E402
import village as v  # noqa: E402
from gutter import aged, arc, capped, core, facing, framed, patchy, quoins, run, set_, skinned, stone  # noqa: E402
from village import beam, block, join, noise, quads, smooth  # noqa: E402

APART = 2.2  # 가닥 사이
GAPS = ((48, 5), (190, 6), (270, 6), (404, 6))  # 용마루가 통째로 내려앉은 데의 처음과 길이
SPLITS = ((130, 46), (320, 46))  # 가운데만 내려앉은 데
YARD, PORCH = (110.0, 89.0, 4.2, 30.0), (20.0, 10.0, 4.2, 20.0)
DEEP = -12.0
GATE = 3.4  # 들머리의 문루가 선 깊이
RUNS = 12
CREST, EDGE = 3.3, -0.40  # 평평한 용마루의 반폭과, 레일에서 비탈이 시작하는 데까지의 높이
TILT, REACH = 0.74, 4.1  # 비탈의 기울기와 옆으로 나간 길이
WALL = CREST + REACH - 0.55  # 벽의 겉
EAVE = EDGE - TILT * REACH

v.SLOTS[:] = ["Hewn", "Mossy", "Rubble", "Oak", "Dark", "Iron", "Bark", "Slate"]

CHART = np.loadtxt(Path(__file__).with_name("ridge.txt"))
FAR = CHART[:, 0]
LINE = g.Way(CHART[:, 1:])
LONG = FAR[-1]
along = lambda far: float(np.interp(far, FAR, LINE.at))  # 규칙의 거리를 바닥에서 잰 거리로
ROOF = (along(3.2), along(LONG - 3.4))  # 회랑의 두 끝


def inside(s, spans, pad=0.0):
    return any(along(a) - pad < s < along(a + long) + pad for a, long in spans)


def placed(points, faces, slot, uv, tone=1.0):
    """길을 따라 (s, 바닥에서 잰 높이, z)로 적은 면."""
    m = quads(points, faces, slot, uv).tint(tone)
    return LINE.lay(m, 0.0, flat=True)


def runners(s0, s1):
    """참나무 썰매길 세 가닥. 윗면에 닳은 쇠띠를 박았다."""
    out = []
    for lane in (-1, 0, 1):
        s = s0
        while s < s1 - 0.05:
            e = min(s + 1.5, s1)
            cut = GAPS + (SPLITS if lane == 0 else ())
            ends = [(along(a), along(a + long)) for a, long in cut]
            for a, b in ends:
                if a - 0.02 < s < b - 0.02:
                    s = e = b
                elif s <= a - 0.02 < e:
                    e = a
            if e - s < 0.05:
                s = max(e, s + 0.05)
                continue
            k = LINE.stretch((s + e) / 2, lane * APART)
            long = (e - s) * k + 0.01
            torn = any(abs(e - a) < 0.02 or abs(s - b) < 0.02 for a, b in ends)
            m = [beam((-long / 2, -0.115, 0), (long / 2, -0.115, 0), 0.24, 0.20, "Oak", detail=1), block(long, 0.018, 0.13, "Iron").move(0, -0.009, 0)]
            if torn:  # 부러진 끝은 고개를 숙이고 갈라졌다
                q = 1 if any(abs(e - a) < 0.02 for a, _ in ends) else -1
                m += [beam((q * (long / 2 - 0.1), -0.10 + 0.05 * d, d * 0.07), (q * (long / 2 + g.dice.uniform(0.3, 0.8)), -0.22 - g.dice.uniform(0, 0.12), d * 0.10), 0.06, 0.07, "Oak") for d in (-1, 0, 1)]
                m.append(block(0.7, 0.016, 0.12, "Iron").spin(-q * 14, "z").move(q * (long / 2 + 0.3), 0.06, 0))
            out.append(LINE.lay(v.refine(join(m), 0.8).move(0, 0, lane * APART), (s + e) / 2))
            s = e
    return out


def deck(s0, s1):
    """용마루의 널과 침목, 두 가의 덮개돌. 내려앉은 데는 비고, 가운데가 빈 데는 두 가만 남는다."""
    out, s = [], s0
    while s < s1:
        wide = g.dice.uniform(0.26, 0.36)
        gone = inside(s, GAPS, g.dice.uniform(-0.1, 0.5))
        split = inside(s, SPLITS, g.dice.uniform(-0.1, 0.4))
        if not gone and g.dice.random() > 0.06:
            for z0, z1 in (((-CREST, -1.15 - g.dice.uniform(-0.15, 0.25)), (1.15 + g.dice.uniform(-0.15, 0.25), CREST)) if split else ((-CREST, CREST),)):
                m = v.wood(block(wide * 1.02, 0.06, z1 - z0, "Dark"), "Dark", "z").tint(g.dice.uniform(0.55, 1.0)).spin(g.dice.normal(0, 0.5))
                out.append(LINE.lay(v.refine(m, 1.7).move(0, -0.36 + g.dice.uniform(-0.012, 0.012), (z0 + z1) / 2), s + wide / 2))
        s += wide
    for s in np.arange(s0 + 0.5, s1, 1.15):
        if inside(s, GAPS, 0.1):
            continue
        for z0, z1 in ((-3.0, -1.3), (1.3, 3.0)) if inside(s, SPLITS, 0.1) else ((-3.0, 3.0),):
            out.append(LINE.lay(beam((0, -0.27, z0), (0, -0.27, z1), 0.20, 0.13, "Oak").tint(g.dice.uniform(0.7, 1)), s))
    for side in (-1, 1):
        s = s0
        while s < s1 - 0.1:
            long = min(g.dice.uniform(0.7, 1.2), s1 - s)
            if not inside(s + long / 2, GAPS, -0.2) and g.dice.random() > 0.05:
                k = LINE.stretch(s + long / 2, side * CREST)
                m = stone(long * k - 0.02, 0.26, 0.46, 34, 0.035, 0.13, 6, slot="Mossy" if g.dice.random() < 0.4 else "Hewn").spin(g.dice.normal(0, 1.2))
                out.append(LINE.lay(m.move(0, EDGE + 0.05 + g.dice.uniform(-0.02, 0.02), side * CREST), s + long / 2))
            s += long
    return out


def slopes(s0, s1):
    """두 비탈의 슬레이트. 내려앉은 데에서는 서까래와 다락이 드러난다."""
    out, count = [], max(1, round((s1 - s0) / 3.6))
    cuts, long = np.linspace(s0, s1, count + 1), math.hypot(REACH, REACH * TILT)
    down = v.fall(TILT, 1)
    for a, b in zip(cuts, cuts[1:]):
        mid = (a + b) / 2
        for side in (1, -1):
            z = side * (CREST + REACH / 2)
            wide = (b - a) * LINE.stretch(mid, z) + 0.05
            holes = []
            for at, gap in GAPS:
                x = (along(at + gap / 2) - mid) * LINE.stretch(mid, z) * side
                if abs(x) < wide / 2 + gap:
                    holes.append((x, 0.1, gap * (0.52 if side > 0 else 0.44)))
            for at, gap in SPLITS:
                for q in (0.24, 0.71) if side > 0 else (0.42, 0.88):
                    x = (along(at + gap * q) - mid) * LINE.stretch(mid, z) * side
                    if abs(x) < wide / 2 + 1.5:
                        holes.append((x, 1.2, 0.95))
            if v.rng.random() < 0.10:
                holes.append((v.rng.uniform(-0.8, 0.8), v.rng.uniform(2.2, 3.6), v.rng.uniform(0.3, 0.6)))
            half = [v.slope("Slate", wide, long, holes)]
            if holes:
                half += v.boards(wide, long, holes)
            else:
                under = v.refine(quads([(-wide / 2, -0.05, 0), (wide / 2, -0.05, 0), (wide / 2, -0.05, long), (-wide / 2, -0.05, long)], [(3, 2, 1, 0)], "Dark", [(0, 0), (wide, 0), (wide, long), (0, long)]), 1.0)
                half.append(under.tint(0.6))
            for x in np.arange(-wide / 2 + 0.4, wide / 2, 0.85):
                if g.dice.random() < 0.9:
                    half.append(block(0.10, 0.13, 0.8, "Dark").move(x, -0.16, long - 0.42))
            for _ in range(round(wide * 0.9)):
                x, d = v.rng.uniform(-wide / 2 + 0.2, wide / 2 - 0.2), long * v.rng.random() ** 0.6
                if d < long - 0.2 and not v.opened(x, d, holes, 1.3):
                    half.append(v.stray("Slate").spin(v.rng.uniform(-40, 40)).spin(v.rng.uniform(1, 5), "x").move(x, 0.03, d))
            m = join(half).turn(down).move(0, EDGE, CREST)
            out.append(LINE.lay(m.spin(180) if side < 0 else m, mid))
    return out


def attic(s0, s1):
    """내려앉은 데로 보이는 다락: 어두운 널바닥, 들보, 떨어진 돌과 기와."""
    out = []
    for at, gap in (*GAPS, *SPLITS):
        a, b = max(along(at) - 3.0, s0), min(along(at + gap) + 3.0, s1)
        if b - a < 0.2:
            continue
        n = max(1, round(b - a))
        s = np.linspace(a, b, n + 1)
        y = [LINE.height(k) + EAVE + 0.1 for k in s]
        for i in range(n):
            q = [(s[i], y[i], -WALL), (s[i], y[i], WALL), (s[i + 1], y[i + 1], WALL), (s[i + 1], y[i + 1], -WALL)]
            out.append(placed(q, [(0, 1, 2, 3)], "Dark", [(z / 1.6, k) for k, _, z in q], 0.42))
        for k in np.arange(a + 0.6, b, 2.4):
            out.append(LINE.lay(join([beam((0, -1.75, -4.9), (0, -1.75, 4.9), 0.22, 0.26, "Oak"), beam((0, EAVE + 0.1, -0.05), (0, -1.75, -0.05), 0.2, 0.2, "Oak"), beam((0, EAVE + 0.3, -4.2), (0, -0.75, -1.9), 0.16, 0.16, "Oak"), beam((0, EAVE + 0.3, 4.2), (0, -0.75, 1.9), 0.16, 0.16, "Oak")]).tint(0.72), k))
        for _ in range(round((b - a) * 2.2)):
            w, z = g.dice.uniform(0.25, 0.6), g.dice.uniform(-2.6, 2.6)
            m = stone(w, w * 0.6, w * 0.8, 24, 0.05, 0.15, 5).spin(g.dice.uniform(0, 360)).spin(g.dice.normal(0, 12), "z")
            out.append(LINE.lay(m.move(0, EAVE + 0.1 + w * 0.25, z), g.dice.uniform(a + 0.3, b - 0.3)))
        for _ in range(round((b - a) * 5)):
            out.append(LINE.lay(v.tumble(v.stray("Slate")).move(0, EAVE + 0.16, g.dice.uniform(-3.4, 3.4)), g.dice.uniform(a + 0.3, b - 0.3)))
    return out


BAY = 7.2


def walls(s0, s1, last):
    """회랑의 두 벽. 칸마다 버팀벽이 서고 그 사이에 좁은 창이 났다. 밑은 골짜기의 바닥에 박혔다."""
    out = []
    n = max(1, round((s1 - s0) / 1.2))
    s = np.linspace(s0, s1, n + 1)
    for side in (-1, 1):
        points, uv = [], []
        for a, b in zip(s, s[1:]):
            tops = [LINE.height(k) + EAVE + 0.12 for k in (a, b)]
            rows = max(2, round((tops[0] - DEEP) / 3))
            for i in range(rows):
                y = lambda k, r: DEEP - 1 + (tops[k] - DEEP + 1) * r / rows
                q = [(a, y(0, i)), (b, y(1, i)), (b, y(1, i + 1)), (a, y(0, i + 1))]
                q = q if side > 0 else q[::-1]
                points += [(k, h, side * WALL) for k, h in q]
                uv += [(k / 3 + 0.37 * side, -h / 3) for k, h in q]
        out.append(placed(points, [(k, k + 1, k + 2, k + 3) for k in range(0, len(points), 4)], "Rubble", uv, 0.92))
        first = math.ceil((s0 - ROOF[0]) / BAY - 1e-6)
        for k in range(first, 1 + math.floor((s1 - ROOF[0]) / BAY - 1e-6)):
            c = ROOF[0] + k * BAY
            if c >= s1 - 1e-6 and not last:
                continue
            tall = LINE.height(c) + EAVE - 1.1 - DEEP + 1
            low = EAVE - 1.1 - tall
            piece = [skinned(block(1.05, tall, 1.0), "Rubble").move(0, EAVE - 1.1 - tall / 2, WALL + 0.45)]
            piece += quoins(-0.58, 0.58, WALL + 0.0, WALL + 1.0, max(low, EAVE - 7.5), EAVE - 1.1, ((0, 1), (1, 1)), 26)
            for i in range(3):  # 비스듬한 머리
                piece.append(stone(1.22, 0.34, 0.95 - 0.25 * i, 40).spin(24, "x").move(0, EAVE - 0.98 + 0.30 * i, WALL + 0.52 - 0.17 * i))
            m = join(piece)
            out.append(LINE.lay(m if side > 0 else m.spin(180), c))
            w = c + BAY / 2
            if w > min(s1, ROOF[1] - 2):
                continue
            path = v.line((1.6, WALL), (-1.6, WALL))
            if path[1][0] @ (0, 1) < 0:
                path = v.line((-1.6, WALL), (1.6, WALL))
            y = EAVE - 4.0
            hole = quads([(-0.55, y, WALL + 0.03), (0.55, y, WALL + 0.03), (0.55, y + 2.35, WALL + 0.03), (-0.55, y + 2.35, WALL + 0.03)], [(0, 1, 2, 3)], "Dark", [(0, 0), (0.3, 0), (0.3, 0.6), (0, 0.6)]).tint(0.10)
            m = join([framed(path, run(path)[-1] / 2, y, 0.48, 1.75, 26).move(0, 0, 0.10), hole])
            out.append(LINE.lay(m if side > 0 else m.spin(180), w))
    return out


def stretch(n):
    """길의 한 토막."""
    f0, f1 = LONG * n / RUNS, LONG * (n + 1) / RUNS
    s0, s1 = along(f0), along(f1)
    wood = runners(s0, s1)
    a, b = max(s0, ROOF[0]), min(s1, ROOF[1])
    wood += deck(a, b)
    tiles = slopes(a, b) + attic(a, b)
    rest = walls(a, b, n == RUNS - 1)
    m = join([aged(join(wood), 620 + n, moss=0.45, streak=0.2, far=0.6, rays=14, dark=0.35),
              aged(join(tiles), 640 + n, moss=0.75, streak=0.25, far=0.7, rays=14, dark=0.3),
              aged(join(rest), 660 + n, moss=0.8, streak=0.8, far=1.6, rays=14)])
    mid = np.array([np.interp(LONG * (n + 0.5) / RUNS, FAR, CHART[:, k]) for k in (1, 2, 3)])
    return m.move(*-mid)


# --- 길에 놓인 것 --------------------------------------------------------------------

def chimney(seed):
    """용마루로 쓰러진 굴뚝. 원점은 가닥의 윗면이고 +x가 길이다."""
    out = []
    for k in range(34):
        r = g.dice.random() ** 0.7
        a = g.dice.uniform(0, 2 * math.pi)
        w = g.dice.uniform(0.34, 0.62)
        x, z = 1.05 * r * math.cos(a), 0.88 * r * math.sin(a)
        y = -0.30 + 1.35 * (1 - r) * g.dice.uniform(0.55, 1.0) + w * 0.2
        out.append(stone(w, w * 0.62, w * 0.8, 60, 0.04, 0.15, 7, slot="Mossy" if g.dice.random() < 0.35 else "Hewn").spin(g.dice.uniform(0, 360)).spin(g.dice.normal(0, 16), "z").move(x, y, z))
    core_ = [stone(0.95, 0.40, 0.92, 90, 0.03, 0.14, 9).spin(8 * (-1) ** i).spin(11 + 5 * i, "z").move(0.10 - 0.15 * i, 0.16 + 0.38 * i, 0.04) for i in range(4)]  # 아직 쌓인 채 기운 굴뚝의 몸
    out += core_
    out += [v.tumble(v.stray("Slate")).move(g.dice.uniform(-1.3, 1.3), g.dice.uniform(-0.24, 0.35), g.dice.uniform(-1.0, 1.0)) for _ in range(26)]
    out.append(beam((-1.2, 0.1, -0.5), (0.7, 1.35, 0.55), 0.13, 0.15, "Oak"))
    return aged(join(out), 680 + seed, moss=0.8, far=0.5, dark=0.3)


def fallen():
    """길을 가로질러 낮게 걸친 들보. 밑면이 레일에서 1.05m 위다. 한쪽은 돌더미에, 다른 쪽은 부러진 기둥에 얹혔다. z가 길을 가로지른다."""
    out = [beam((0.05, 1.27, -4.1), (-0.05, 1.23, 4.1), 0.40, 0.42, "Oak", detail=2)]
    out.append(beam((0.5, 1.60, -3.7), (-0.35, 1.56, 3.1), 0.20, 0.22, "Dark", detail=1))
    y = -0.55
    while y < 1.0:
        h = min(g.dice.uniform(0.28, 0.42), 1.03 - y)
        if h < 0.08:
            break
        out.append(stone(g.dice.uniform(0.85, 1.0), h - 0.01, 0.7, 70).spin(g.dice.normal(0, 5)).move(0, y + h / 2, 3.72))
        y += h
    out += [beam((0, -0.7, -3.72), (0, 1.05, -3.72), 0.30, 0.30, "Oak", (1, 0, 0), 1), beam((0.0, -0.5, -4.5), (0, 0.8, -3.75), 0.16, 0.16, "Oak", (1, 0, 0))]
    for z in np.linspace(-3.3, 3.3, 13):  # 들보에 매달린 부러진 널과 기왓장. 밑으로만 지나갈 수 있음을 알린다
        long = g.dice.uniform(0.7, 1.5)
        out.append(beam((g.dice.normal(0, 0.05), 1.36, z), (g.dice.normal(0, 0.10), 1.36 + long, z + g.dice.normal(0, 0.10)), 0.16, 0.05, "Dark", (1, 0, 0)))
    return aged(v.refine(join(out), 0.5), 690, moss=0.5, far=0.5, dark=0.35)


def gantry():
    """두 창살을 매단 틀. 원점은 가운데 가닥의 윗면이고 z가 길을 가로지른다. 가운데는 내려앉아 기둥이 두 가에만 선다."""
    out = []
    for s in (-1, 1):
        out.append(beam((0, -0.9, s * 3.75), (0, 5.6, s * 3.75), 0.32, 0.32, "Oak", (1, 0, 0), 2))
        out += [beam((q * 1.5, -0.7, s * 3.75), (0, 2.3, s * 3.75), 0.16, 0.18, "Oak", (0, 0, 1), 1) for q in (-1, 1)]
        out.append(beam((0, 3.9, s * 3.75), (0, 5.25, s * 2.4), 0.16, 0.18, "Oak", (1, 0, 0), 1))
        out += [beam((q * 0.17, 5.3, s * 1.12), (q * 0.17, 2.25, s * 1.12), 0.07, 0.12, "Oak", (1, 0, 0)) for q in (-1, 1)]
        out += [block(0.40, 0.12, 0.40, "Iron").move(0, y, s * 3.75) for y in (0.4, 3.7)]
    out.append(beam((0, 5.42, -4.3), (0, 5.42, 4.3), 0.34, 0.38, "Oak", (1, 0, 0), 2))
    return aged(v.refine(join(out), 0.5), 691, moss=0.4, far=0.5, dark=0.35)


def leaf():
    """가닥을 막은 창살 한 짝. 원점은 가닥의 윗면이다."""
    out = [beam((0, 0.02, z), (0, 2.35, z), 0.13, 0.13, "Oak", (1, 0, 0), 1) for z in np.linspace(-0.92, 0.92, 6)]
    out += [beam((0.09, y, -1.0), (0.09, y, 1.0), 0.13, 0.10, "Oak", (1, 0, 0), 1) for y in (0.45, 1.25, 2.1)]
    out += [block(0.035, 0.07, 2.0, "Iron").move(0.155, y, 0) for y in (0.45, 1.25, 2.1)]
    for z in np.linspace(-0.92, 0.92, 6):
        q = quads([(-0.06, 0.03, z - 0.06), (0.06, 0.03, z - 0.06), (0.06, 0.03, z + 0.06), (-0.06, 0.03, z + 0.06), (0, -0.16, z)], [(1, 0, 4), (2, 1, 4), (3, 2, 4), (0, 3, 4)], "Iron")
        out.append(q)
        out += [block(0.03, 0.06, 0.06, "Iron").spin(45, "x").move(0.18, y, z) for y in (0.45, 1.25, 2.1)]
    return aged(v.refine(join(out), 0.4), 692, moss=0.3, far=0.4, dark=0.4)


# --- 뜰과 탑 -------------------------------------------------------------------------

def pavement(x0, x1, z0, z1, tris=60):
    out, rows = [], g.split(z1 - z0, 0.6, 1.0) + z0
    for a, b in zip(rows, rows[1:]):
        x = g.split(x1 - x0, 0.8, 1.6) + x0
        out += [stone(q - p - 0.014, 0.26, b - a - 0.014, tris, 0.028, 0.12, 8, slot="Mossy" if g.dice.random() < 0.3 else "Hewn").move((p + q) / 2, -0.13 + g.dice.uniform(-0.016, 0.010), (a + b) / 2) for p, q in zip(x, x[1:])]
    return out


def terrace(dims, seed, face):
    """뜰 하나와 그것을 인 몸. +x가 탑의 반대쪽이고 원점은 탑의 가운데의 뜰 높이다(MODELS가 앞 끝으로 옮긴다). `face`인 끝(0 안쪽, 1 바깥쪽)은 회랑이 닿아 비운다."""
    far, near, half, high = dims
    out = pavement(near - 0.2, far, -half, half)
    path = v.line((near, half + 0.25), (far, half + 0.25), (far, -half - 0.25), (near, -half - 0.25), (near, half + 0.25))
    if (path[1][0] @ (0, 1)) < 0:
        path = v.line((near, half + 0.25), (near, -half - 0.25), (far, -half - 0.25), (far, half + 0.25), (near, half + 0.25))
    deep = DEEP - high - 1
    out.append(core(path, max(deep, -16), lambda s: -0.32, seed, 0.4, 0))
    out.append(facing(path, max(deep, -15.5), lambda s: -0.32, patchy(seed + 1, 0.75), lambda s, y: y > -5, course=(0.36, 0.70), long=(0.6, 1.6)))
    if deep < -16:
        out.append(skinned(block(far - near - 0.2, -15.5 - deep, 2 * half + 0.3), "Rubble").move((far + near) / 2, (deep - 15.5) / 2, 0).tint(0.8))
    for s in (-1, 1):
        for a, b in zip((c := g.split(far - near, 0.8, 1.4) + near), c[1:]):  # 난간
            out.append(stone(b - a - 0.012, 0.36, 0.55, 60).move((a + b) / 2, -0.16, s * (half + 0.15)))
            if g.dice.random() < 0.93:
                out.append(stone(b - a - 0.012, 0.62, 0.40, 60).move((a + b) / 2, 0.32, s * (half + 0.10)))
                out.append(stone(b - a + 0.03, 0.18, 0.52, 60).move((a + b) / 2, 0.72, s * (half + 0.10)))
    x = near if face == 0 else far
    for a, b in zip((c := g.split(2 * half + 0.7, 0.7, 1.2) - half - 0.35), c[1:]):
        out.append(stone(0.50, 0.40, b - a - 0.012, 60).move(x + (0.1 if face == 0 else -0.1), -0.21, (a + b) / 2))
    return aged(join(out), seed + 2, far=1.2, rays=20, streak=0.75)


def around(m, r, a, y):
    """+x가 밖을 보는 것을 탑의 가운데에서 `r`만큼 떨어진 각 `a`(라디안)에 놓는다."""
    return m.spin(math.degrees(a)).move(r * math.cos(a), y, -r * math.sin(a))


def keep():
    """너새의 탑. 원점은 탑의 가운데의 뜰 높이이고 +x가 들머리를 본다. 문과 그 위의 창에 불이 켜졌다. 꼭대기의 바닥부터는 너새의 무대라 `game/src/roof/crown.rs`가 얹는다."""
    radius, top = PORCH[1], 20.0
    path = arc(radius, -180, 180)
    long = run(path)[-1]
    place = lambda a: round(math.radians(a + 180) * radius / v.STONE) * v.STONE
    holes, frames = [], []
    s = place(0)
    holes.append((s - 1.46, s + 1.46, -0.1, 4.5, 0))
    frames.append(framed(path, s, 0, 1.42, 3.0, 90))
    frames.append(framed((path[0] + path[1] * 0.35, path[1]), s, 0, 1.95, 2.9, 70))
    holes.append((s - 0.86, s + 0.86, 6.4, 9.1, 2))
    frames.append(framed(path, s, 6.5, 0.82, 1.6, 90))
    holes.append((s - 0.86, s + 0.86, 13.4, 16.1, 2))
    frames.append(framed(path, s, 13.5, 0.82, 1.6, 90))
    for a in range(-150, 180, 30):
        if abs(a) < 40:
            continue
        s = place(a)
        for y, half, high in ((13.4, 0.6, 2.2), (6.4, 0.6, 2.2), (-5.5, 0.45, 2.0) if a % 60 else (-1.0, 0.45, 2.4)):
            holes.append((s - half - 0.02, s + half + 0.02, y, y + high + half + 0.05, 2))
            frames.append(framed(path, s, y, half, high, 34))
    clear = lambda s, y: all(not (h[0] - 0.55 - 0.5 * (h[4] == 0) < s < h[1] + 0.55 + 0.5 * (h[4] == 0) and h[2] - 0.35 < y < h[3] + 0.45 + 0.5 * (h[4] == 0)) for h in holes)
    base = DEEP - PORCH[3] - 1
    out = [core(path, -14, lambda s: top - 0.6, 700, 1.0, 4, holes)]
    out.append(facing(path, -13.8, lambda s: top - 0.6, patchy(701, 0.72), lambda s, y: False, clear, course=(0.36, 0.74), long=(0.6, 1.7)))
    out += frames
    ring = np.linspace(0, 2 * math.pi, 41)
    points = [(radius * 0.99 * math.cos(a), y, -radius * 0.99 * math.sin(a)) for y in (base, -7 + base / 2, -13.6) for a in ring]
    k = np.arange(len(points)).reshape(3, 41)
    faces = [(k[i, j], k[i, j + 1], k[i + 1, j + 1], k[i + 1, j]) for i in range(2) for j in range(40)]
    out.append(quads(points, faces, "Rubble", [(a * radius / 3, -y / 3) for y in (base, -7 + base / 2, -13.6) for a in ring]).tint(0.85))
    for y, r, n in ((-1.0, radius + 0.05, 62), (5.2, radius + 0.05, 62), (12.2, radius + 0.05, 62)):  # 돌림띠
        for i in range(n):
            a = 2 * math.pi * i / n
            if y < 0 and abs(math.remainder(a, 2 * math.pi)) * radius < 4.6 or abs(math.remainder(a, 2 * math.pi)) * radius < 2.2 and y < 5:
                continue
            out.append(around(stone(0.5, 0.30, 2 * math.pi * r / n - 0.012, 40), r, a, y))
    for x, z0, z1 in ((6.0, -1.5, 1.5),):  # 문 안의 막다른 방이 불빛을 받는다
        q = [(x, 0, z1), (x, 0, z0), (x, 4.6, z0), (x, 4.6, z1)]
        out.append(quads(q, [(0, 1, 2, 3)], "Rubble", [(z / 3, -y / 3) for _, y, z in q]))
        for z, flip in ((z0, 1), (z1, -1)):
            q = [(x, 0, z), (radius - 0.2, 0, z), (radius - 0.2, 4.6, z), (x, 4.6, z)][::flip]
            out.append(quads(q, [(0, 1, 2, 3)], "Rubble", [(a / 3, -y / 3) for a, y, _ in q]))
        q = [(x, 0, z0), (x, 0, z1), (radius + 0.2, 0, z1), (radius + 0.2, 0, z0)]
        out.append(quads(q, [(0, 1, 2, 3)], "Hewn", [(a, z) for a, _, z in q]).tint(0.7))
    return aged(join(out), 702, far=1.5, rays=18, streak=0.8)


def stand():
    """바람바퀴를 받친 참나무 틀. 원점은 굴대이고 +x가 길의 앞이다. 발은 처마의 비탈에 박혔고, 위의 팔에 짝에게 건너가는 밧줄이 걸린다."""
    out = [beam((0.62, -3.4, s * 0.30), (0.62, 1.35, s * 0.10), 0.17, 0.19, "Oak", (1, 0, 0), 1) for s in (-1, 1)]
    out += [beam((0.62, -2.6, s * 0.28), (1.75, -3.35, s * 0.28), 0.13, 0.14, "Oak", (0, 0, 1), 1) for s in (-1, 1)]
    out += [beam((0.62, y, -0.42), (0.62, y, 0.42), 0.14, 0.15, "Oak", (1, 0, 0), 1) for y in (-1.5, -0.12)]
    out.append(beam((0.62, 1.32, -0.35), (0.62, 1.32, 0.35), 0.18, 0.18, "Oak", (1, 0, 0), 1))
    out += [g.rod((0.10, 0, 0), (0.80, 0, 0), 0.036), block(0.14, 0.14, 0.40, "Iron").move(0.62, 0, 0)]
    return aged(v.refine(join(out), 0.4), 693, moss=0.4, far=0.4, dark=0.35)


def pile(seed):
    """썰매에 싣다 만 기와 더미. 첫 뜰에 남아 이 길이 무엇이었는지 말해 준다."""
    out = []
    for i in range(5):
        for j in range(2):
            y = 0.0
            for _ in range(int(g.dice.integers(9, 17))):
                m = v.fit(block(0.36, 0.034, 0.52), "Slate", (0.225, 0.105, 0.325, 0.215)).tint(g.dice.uniform(0.6, 1)).spin(g.dice.normal(0, 3))
                out.append(m.move(i * 0.44 - 0.9 + g.dice.normal(0, 0.01), y + 0.02, j * 0.60 - 0.3 + g.dice.normal(0, 0.012)))
                y += 0.036
    out += [v.tumble(v.stray("Slate")).move(g.dice.uniform(-1.4, 1.4), 0.03, g.dice.uniform(-0.95, 0.95)) for _ in range(16)]
    return aged(join(out), 710 + seed, moss=0.6, far=0.4, dark=0.35)


def sled():
    """기와를 싣던 썰매. 원점은 레일 두 가닥의 가운데이고 +x가 앞이다. 폭은 두 가닥에 걸친다."""
    out = []
    for z in (-1.1, 1.1):
        out.append(beam((-1.1, 0.11, z), (1.0, 0.11, z), 0.15, 0.20, "Oak", detail=1))
        out.append(beam((0.95, 0.12, z), (1.45, 0.42, z), 0.13, 0.15, "Oak", detail=1))
        out += [beam((x, 0.2, z), (x, 0.55, z), 0.10, 0.10, "Oak", (1, 0, 0)) for x in (-0.9, 0.0, 0.85)]
    out += [beam((x, 0.55, -1.25), (x, 0.55, 1.25), 0.12, 0.10, "Oak", detail=1) for x in (-0.9, 0.0, 0.85)]
    out += [beam((-1.15, 0.63, z), (1.1, 0.63, z), 0.27, 0.05, "Dark") for z in np.linspace(-1.05, 1.05, 7)]
    out += [m.move(-0.1 + 0.0, 0.66, 0) for m in [pile(9)]]
    out.append(v.rope(v.curve([(-1.0, 0.7, -0.9), (-0.5, 1.28, -0.3), (0.3, 1.25, 0.3), (0.9, 0.7, 0.95)], 30), 0.022))
    return aged(v.refine(join(out), 0.5), 712, moss=0.4, far=0.4, dark=0.4)


# --- 탑의 꼭대기 -----------------------------------------------------------------------
# 원점은 탑의 가운데의 지붕 바닥이고 +x가 밖이다. 여섯째 방에서는 1.5배로 커진다(`game/src/roof/crown.rs`).

EDGE_AT, FLUE = 16.67, 12.67  # 바깥 지붕의 끝과, 굴뚝과 돌단이 선 거리


def eave():
    """탑의 벽 밖으로 내민 바깥 지붕의 여덟째 토막. 벽에 박은 버팀목이 들보를 받치고, 들보 위의 널에 돌을 깔았다."""
    out = []
    for q in (-11.25, 11.25):  # 토막의 가는 두 번 꺾인다
        half = lambda r: r * math.tan(math.radians(11.25))
        cut = []
        for r0, r1 in zip(c := np.linspace(9.9, EDGE_AT, 8), c[1:]):
            z = g.split(2 * half(r1), 0.8, 1.5) - half(r1)
            for a, b in zip(z, z[1:]):
                m = stone(r1 - r0 - 0.014, 0.26, b - a - 0.014, 30, 0.03, 0.12, 6, slot="Mossy" if g.dice.random() < 0.3 else "Hewn")
                cut.append(m.move((r0 + r1) / 2, -0.13 + g.dice.uniform(-0.02, 0.0), (a + b) / 2))
        for r in np.arange(10.1, EDGE_AT, 0.36):
            cut.append(v.wood(block(0.345, 0.07, 2 * half(r) + 0.05, "Dark"), "Dark", "z").tint(g.dice.uniform(0.6, 1)).move(r, -0.30 + g.dice.uniform(-0.01, 0.01), 0))
        sheet = [(9.9, -0.10, -half(9.9)), (9.9, -0.10, half(9.9)), (EDGE_AT - 0.1, -0.10, half(EDGE_AT)), (EDGE_AT - 0.1, -0.10, -half(EDGE_AT))]
        cut.append(quads(sheet, [(0, 1, 2, 3)], "Rubble", [(x / 3, z / 3) for x, _, z in sheet]).tint(0.6))  # 돌 틈을 메운 흙
        for r in (12.6, 15.6):  # 버팀목의 머리를 잇는 도리
            cut.append(beam((r, -0.95, -half(r) - 0.1), (r, -0.95, half(r) + 0.1), 0.26, 0.28, "Oak", (1, 0, 0), 1))
        out += [m.spin(q) for m in cut]
    for q in (-17, 0, 17):
        rib = [beam((9.6, -0.60, 0), (16.75, -0.60, 0), 0.30, 0.38, "Oak", detail=2)]
        rib.append(beam((9.8, -6.4, 0), (15.5, -0.95, 0), 0.34, 0.36, "Oak", detail=2))
        rib.append(beam((9.8, -3.6, 0), (12.5, -0.95, 0), 0.24, 0.26, "Oak", detail=1))
        rib += [stone(1.0, 0.5, 0.8, 60).move(10.15, y, 0) for y in (-6.75, -3.95)]
        rib.append(block(0.06, 0.5, 0.42, "Iron").spin(-44, "z").move(14.6, -1.75, 0))
        out += [m.spin(q) for m in rib]
    return aged(v.refine(join(out), 1.2), 740, moss=0.6, far=1.0, rays=16, dark=0.3)


def kerb():
    """지붕의 끝에 선 난간돌의 한 칸. 원점은 난간의 가운데의 바닥이고 z가 난간을 따른다. 이가 빠졌다."""
    out = [stone(0.52, 0.42, 1.30, 90).move(0, 0.02, 0)]
    out += [stone(0.44, h, w - 0.02, 80, 0.04, 0.15, 8, slot=k).move(0.02, 0.22 + h / 2, z) for z, w, h, k in ((-0.36, 0.58, 0.34, "Mossy"), (0.27, 0.66, 0.24, "Hewn"))]
    return aged(join(out), 741, far=0.5)


def corbelled(low, bend, outline, high, long, seed, lid):
    """탑의 벽에서 내쌓아 올린 돌몸. `outline(k)`는 벽에서 나온 만큼(0..1)의 둘레를 도는 점들과 밖의 방향이다. 탑 속에 드는 돌은 뺀다. `lid`는 꼭대기를 막은 것이다."""
    out, y = lid, low
    ys = np.linspace(low + 0.1, -0.3, 16)  # 돌 틈으로 하늘이 비치지 않게 막돌로 속을 채운다
    rings = [(p - w * 0.42, h) for h in ys for p, w in [outline(min(1.0, (h - low) / (bend - low)))]]
    n = len(rings[0][0])
    points = [(x, h, z) for ring, h in rings for x, z in ring]
    out.append(quads(points, [(i * n + j, i * n + j + 1, i * n + n + j + 1, i * n + n + j) for i in range(15) for j in range(n - 1)], "Rubble", [(j * 0.2, -h / 3) for _, h in rings for j in range(n)]).tint(0.6))
    while y < -0.12:
        h = min(g.dice.uniform(*high), -0.08 - y)
        path = outline(min(1.0, (y + h - low) / (bend - low)))
        at = run(path)
        cuts = g.split(at[-1], *long) + g.dice.uniform(0, 0.5)
        for a, b in zip(cuts, cuts[1:]):
            s = (a + b) / 2 % at[-1]
            c, w = (np.array([np.interp(s, at, q[:, k]) for k in (0, 1)]) for q in path)
            w = w / np.linalg.norm(w)
            if math.hypot(*c) < 9.8:
                continue
            m = stone(b - a - 0.012, h - 0.012, 0.62, 38, 0.03, 0.12, 6, slot="Mossy" if g.dice.random() < 0.3 else "Hewn")
            out.append(set_(m, (c[0] - w[0] * 0.27, y + h / 2, c[1] - w[1] * 0.27), np.cross((0, 1, 0), (w[0], 0, w[1]))))
        y += h
    return aged(join(out), seed, far=1.2, rays=16, streak=0.8)


def flue():
    """바람이 솟는 둥근 굴뚝. 탑의 벽에서 내쌓아 지붕까지 올렸다."""
    def outline(k):
        a = np.linspace(0, 2 * math.pi, 49)
        way = np.stack([np.cos(a), -np.sin(a)], 1)
        return way * (0.35 + 0.92 * k) + (9.75 + (FLUE - 9.75) * k, 0), way

    ring = [(FLUE + 0.95 * math.cos(a), -1.6, -0.95 * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 16, endpoint=False)]
    throat = quads([(FLUE, -1.6, 0), *ring], [(0, k + 1, (k + 1) % 16 + 1) for k in range(16)], "Dark", [(0, 0)] * 17).tint(0.12)  # 굴뚝의 목은 어둡다
    return corbelled(-9.6, -4.2, outline, (0.36, 0.50), (0.5, 0.85), 742, [throat])


def pier():
    """돌단을 인 네모난 부벽. 굴뚝처럼 벽에서 내쌓았다."""
    def outline(k):
        far, half = 10.0 + (FLUE + 1.73 - 10.0) * k, 1.25 + 0.48 * k
        near = 9.6
        p, w = [], []
        for a, b, n in (((near, half), (far, half), (0, 1)), ((far, half), (far, -half), (1, 0)), ((far, -half), (near, -half), (0, -1))):
            for t in np.linspace(0.02, 0.98, 9):
                p.append(np.array(a) + (np.array(b) - a) * t)
                w.append(n)
        return np.array(p), np.array(w, float)

    lid = pavement(FLUE - 1.6, FLUE + 1.6, -1.6, 1.6, 30)
    return corbelled(-9.4, -3.4, outline, (0.42, 0.62), (0.7, 1.2), 743, lid)


def stair():
    """탑 속에서 올라온 층계의 머리. 벽을 뚫고 나온 널집 층계가 지붕의 끝까지 비스듬히 오르고, 끝에서 돌아서면 하늘로 트인 디딤돌이 지붕으로 올라선다. 둘레의 돌은 허리에 못 미쳐, 뒤에서 보는 눈과 올라오는 사람 사이를 가리지 않는다."""
    out, front, back, wide = [], 16.35, 19.4, 1.38
    for s in (-1, 1):
        for y, h, slot in ((-1.62, 0.52, None), (-1.10, 0.50, None), (-0.60, 0.56, None), (-0.04, 0.42, "Mossy")):  # 층계를 낀 두 벽
            for a, b in zip(c := g.split(back - front + 0.2, 0.6, 1.1) + front - 0.1, c[1:]):
                out.append(stone(b - a - 0.012, h - 0.010, 0.44, 46, slot=slot).move((a + b) / 2, y + h / 2, s * wide))
        out.append(skinned(block(back - front, 1.66, 0.20), "Rubble").move((front + back) / 2, -0.80, s * (wide + 0.02)).tint(0.7))  # 돌 틈으로 하늘이 비치지 않는다
    for y, h, slot in ((-1.62, 0.52, None), (-1.10, 0.50, None), (-0.60, 0.56, None), (-0.04, 0.42, "Mossy")):  # 뒷벽
        for a, b in zip(z := g.split(2 * wide + 0.4, 0.6, 1.1) - wide - 0.2, z[1:]):
            out.append(stone(0.42, h - 0.010, b - a - 0.012, 46, slot=slot).move(back - 0.12, y + h / 2, (a + b) / 2))
    out.append(skinned(block(0.20, 1.66, 2 * wide), "Rubble").move(back - 0.10, -0.80, 0).tint(0.7))
    for i in range(6):  # 밑으로 내려가는 디딤돌
        out.append(stone(0.50, 0.30, 2.3, 60, 0.03, 0.10, 6, slot="Mossy" if i % 3 == 1 else "Hewn").move(front + 0.42 + 0.42 * i, -0.16 - 0.26 * i, 0).tint(1 - 0.07 * i))
    # 벽에서 나와 비스듬히 오르는 널집
    a, b = np.array((9.7, -7.4)), np.array((back - 0.1, -1.9))
    way = (b - a) / np.linalg.norm(b - a)
    for s in (-1, 1):
        for k in np.arange(0.1, np.linalg.norm(b - a), 0.33):
            x, y = a + way * k
            high = min(y + 2.75, -0.55) - y
            out.append(v.wood(block(0.32, high, 0.06, "Dark"), "Dark", "y").tint(g.dice.uniform(0.6, 1)).move(x, y + high / 2, s * (wide + g.dice.uniform(-0.01, 0.02))))
        out.append(beam((*a, s * wide), (*b, s * wide), 0.28, 0.30, "Oak", detail=2))
        out.append(beam((9.8, -4.9, s * (wide + 0.06)), (14.6, -0.8, s * (wide + 0.06)), 0.18, 0.12, "Oak", detail=1))
        out.append(stone(1.1, 0.6, 0.7, 60).move(10.2, -7.75, s * wide))
        out.append(beam((back - 0.2, -2.1, s * wide), (back - 0.2, -0.5, s * wide), 0.26, 0.26, "Oak", (1, 0, 0), 1))
    for k in np.arange(0.2, np.linalg.norm(b - a), 0.36):
        x, y = a + way * k
        out.append(v.wood(block(0.35, 0.06, 2 * wide, "Dark"), "Dark", "z").tint(g.dice.uniform(0.6, 1)).spin(math.degrees(math.atan2(way[1], way[0])), "z").move(x, y - 0.12, 0))
    out += [v.wood(block(0.06, 0.33, 2 * wide, "Dark"), "Dark", "z").tint(g.dice.uniform(0.6, 1)).move(back - 0.08, y, 0) for y in np.arange(-1.9, -0.5, 0.34)]
    return aged(v.refine(join(out), 1.0), 744, moss=0.6, far=0.8, rays=18, dark=0.25)


def floor():
    """무대의 안쪽 바닥. 가운데의 탑을 도는 돌길로, 바깥 지붕이 떨어져도 남는다."""
    out = []
    for r0, r1 in zip(c := np.linspace(2.0, 10.0, 10), c[1:]):
        a = g.split(2 * math.pi, 1.0 / r1, 1.7 / r1)
        for p, q in zip(a, a[1:]):
            m = stone(r1 - r0 - 0.014, 0.40, (q - p) * r1 - 0.014, 40, 0.03, 0.12, 6, slot="Mossy" if g.dice.random() < 0.3 else "Hewn")
            m.p[..., 2] *= ((r0 + r1) / 2 + m.p[..., 0]) / r1  # 안쪽 변이 짧다
            out.append(around(m, (r0 + r1) / 2, (p + q) / 2, -0.20 + g.dice.uniform(-0.02, 0.0)))
    rim = np.linspace(0, 2 * math.pi, 33)
    soil = [(r * math.cos(a), -0.10, -r * math.sin(a)) for r in (1.6, 9.95) for a in rim]
    out.append(v.refine(quads(soil, [(k, k + 33, k + 34, k + 1) for k in range(32)], "Rubble", [(x / 3, z / 3) for x, _, z in soil]).tint(0.6), 1.2))  # 돌 틈을 메운 흙
    return aged(join(out), 745, far=0.8, rays=14)


def table():
    """기와를 올려놓던 돌단. 원점은 윗면의 가운데다. 참나무 다리와 들보에 널을 깔고 닳은 돌을 얹었다."""
    half, high, out = 1.73, 3.47, pavement(-1.73, 1.73, -1.73, 1.73)
    out += [v.wood(block(0.33, 0.07, 2 * half - 0.06, "Dark"), "Dark", "z").tint(g.dice.uniform(0.6, 1)).move(x, -0.30, 0) for x in np.arange(-half + 0.18, half, 0.345)]
    for s in (-1, 1):
        out.append(beam((-half - 0.12, -0.46, s * 1.45), (half + 0.12, -0.46, s * 1.45), 0.26, 0.28, "Oak", detail=1))
        out.append(beam((s * 1.45, -0.70, -half - 0.12), (s * 1.45, -0.70, half + 0.12), 0.24, 0.26, "Oak", (1, 0, 0), 1))
        for t in (-1, 1):
            out.append(beam((s * 1.45, -high - 0.5, t * 1.45), (s * 1.45, -0.58, t * 1.45), 0.32, 0.32, "Oak", (1, 0, 0), 2))
            out.append(beam((s * 1.45, -1.65, t * 1.45), (s * 0.62, -0.62, t * 1.45), 0.17, 0.19, "Oak", detail=1))
            out.append(beam((s * 1.45, -1.85, t * 1.45), (s * 1.45, -0.84, t * 0.62), 0.17, 0.19, "Oak", (1, 0, 0), 1))
            out.append(stone(0.62, 0.34, 0.62, 60, slot="Mossy").move(s * 1.45, -high + 0.10, t * 1.45))
    return aged(v.refine(join(out), 0.8), 746, moss=0.6, far=0.8, rays=16, dark=0.3)


def shaft():
    """무대의 가운데에 선 권양대. 줄을 감는 바퀴를 인 참나무 틀이 허리 높이의 둥근 돌 밑동에 섰다. 원점은 바닥이다. 속이 트여, 뒤에 선 사람을 가리지 않는다."""
    radius, low, top = 2.10, 1.14, 9.1
    out = []
    for r, hold in ((radius, True), (radius - 0.55, False)):
        y = -0.30
        for h in (0.42, 0.36, 0.38) if hold else (1.20,):
            n = round(2 * math.pi * r / 0.72)
            shift = g.dice.uniform(0, 1)
            out += [around(stone(0.50 if hold else 0.62, h - 0.012, 2 * math.pi * r / n - 0.012, 44, slot="Mossy" if g.dice.random() < 0.3 else "Hewn"), r - 0.27, 2 * math.pi * (i + shift) / n, y + h / 2) for i in range(n)]
            y += h
    n = 15  # 밑동의 갓돌
    out += [around(stone(0.72, 0.30, 2 * math.pi * radius / n - 0.012, 60, slot="Mossy" if i % 3 == 1 else "Hewn"), radius - 0.30, 2 * math.pi * i / n, low - 0.15) for i in range(n)]
    out.append(skinned(block(2.9, 0.3, 2.9), "Rubble").move(0, low - 0.24, 0).tint(0.7))
    foot = lambda k, y: np.array(((1.72 - 0.05 * y) * math.cos(math.pi * (k + 0.5) / 3), y, -(1.72 - 0.05 * y) * math.sin(math.pi * (k + 0.5) / 3)))
    for k in range(6):
        out.append(beam(foot(k, low - 0.1), foot(k, top), 0.27, 0.27, "Oak", detail=2))
        for y in (4.7, 7.0, top - 0.12):  # 기둥을 두른 도리
            out.append(beam(foot(k, y), foot(k + 1, y), 0.20, 0.24, "Oak", detail=1))
        out.append(beam(foot(k, 4.8), foot(k + 1, 6.9), 0.13, 0.15, "Oak", detail=1))
        out.append(beam(foot(k + 1, 7.1), foot(k, 8.9), 0.13, 0.15, "Oak", detail=1))
    out.append(beam((0, low - 0.1, 0), (0, top, 0), 0.34, 0.34, "Oak", detail=2))  # 줄을 감은 굴대
    for y in np.arange(low + 0.5, low + 1.9, 0.10):
        a = np.linspace(0, 2 * math.pi, 15)
        out.append(v.rope([(0.33 * math.cos(q), y + 0.10 * q / (2 * math.pi), 0.33 * math.sin(q)) for q in a], 0.052))
    for a in (0, 90):  # 굴대를 미는 가로대
        out.append(beam((-1.35, low + 0.32, 0), (1.35, low + 0.32, 0), 0.15, 0.15, "Oak", detail=1).spin(a + 20))
    return aged(v.refine(join(out), 0.8), 747, moss=0.6, far=0.8, rays=16, dark=0.3)


def tube():
    """바람 대롱. 쇠테를 두른 참나무 대롱에 삼줄을 매었다. 원점은 한가운데이고 길이는 1이다."""
    n, out = 14, []
    for r0, r1, lo, hi, slot in ((0.150, 0.135, -0.5, 0.5, "Oak"), (0.168, 0.168, -0.44, -0.36, "Iron"), (0.168, 0.168, 0.36, 0.44, "Iron"), (0.160, 0.160, -0.05, 0.03, "Iron")):
        a = np.linspace(0, 2 * math.pi, n + 1)
        rim = lambda r, y: [(r * math.cos(q), y, r * math.sin(q)) for q in a]
        inner = 0.105 if slot == "Oak" else 0.13
        loops = [rim(r0, lo), rim(r1, hi), rim(inner, hi), rim(inner, lo), rim(r0, lo)]
        points = [p for loop in loops for p in loop]
        k = np.arange(len(points)).reshape(5, n + 1)
        faces = [(k[i, j], k[i + 1, j], k[i + 1, j + 1], k[i, j + 1]) for i in range(4) for j in range(n)]
        out.append(quads(points, faces, slot, [(q * 0.3, p[1]) for loop in loops for q, p in zip(a, loop)]))
    out.append(v.rope(v.curve([(0.16, 0.40, 0), (0.42, 0.62, 0.05), (0.52, 0.05, 0.10), (0.40, -0.50, 0.05), (0.16, -0.40, 0)], 24), 0.020))
    return aged(smooth(join(out), 40), 751, moss=0.0, far=0.4, rays=16)


def lit():
    """탑의 문 안. 불빛 속으로 오르는 돌층계다. 원점은 `RidgeKeep`과 같고, 그림은 제 빛으로 밝힌다."""
    out, back, front, half = [], 5.98, 9.75, 1.47
    for i in range(9):
        x = front - 0.42 * (i + 0.5)
        out.append(stone(0.46, 0.30 + 0.24 * i, 2 * half, 70, 0.03, 0.10, 6).move(x, 0.12 * i - 0.03, 0).tint(1 - 0.04 * i))
    for s in (-1, 1):  # 두 벽
        y = -0.1
        while y < 4.6:
            h = g.dice.uniform(0.36, 0.52)
            for a, b in zip(c := g.split(3.1, 0.6, 1.1) + back, c[1:]):  # 문설주의 돌 틈으로 비치지 않게 문에서 물러난다
                out.append(stone(b - a - 0.012, h - 0.012, 0.30, 30).move((a + b) / 2, y + h / 2, s * (half + 0.13)))
            y += h
    y = 1.9
    while y < 4.7:
        h = g.dice.uniform(0.36, 0.52)
        for a, b in zip(c := g.split(2 * half, 0.6, 1.1) - half, c[1:]):
            out.append(stone(0.30, h - 0.012, b - a - 0.012, 30).move(back, y + h / 2, (a + b) / 2))
        y += h
    out.append(skinned(block(front - back, 0.2, 2 * half + 0.3), "Rubble").move((front + back) / 2, 4.72, 0))
    return aged(join(out), 750, moss=0.0, far=1.0, rays=18)


MODELS = {
    **{f"RidgeRun{n}": (lambda n=n: stretch(n)) for n in range(RUNS)},
    "RidgeHeapA": lambda: chimney(0), "RidgeHeapB": lambda: chimney(1), "RidgeBeam": fallen, "RidgeGantry": gantry, "RidgeLeaf": leaf, "RidgeStand": stand,
    "RidgeYard": lambda: terrace((YARD[0] + GATE, *YARD[1:]), 720, 0).move(-YARD[0], 0, 0), "RidgePorch": lambda: terrace(PORCH, 730, 1).move(-PORCH[0], 0, 0), "RidgeKeep": keep, "RidgePile": lambda: pile(0), "RidgeSled": sled,
    "RidgeEave": eave, "RidgeKerb": kerb, "RidgeFlue": flue, "RidgePier": pier, "RidgeStair": stair,
    "RidgeFloor": floor, "RidgeTable": table, "RidgeShaft": shaft, "RidgeLit": lit, "RidgeTube": tube,
}


def kept(path):
    """먼저 지은 GLB에 담긴 그림을 되읽는다."""
    a = v.Source(path)
    out = {}
    for m in a.gltf["materials"]:
        if "normalTexture" in m:
            base, skin = a.picture(m["pbrMetallicRoughness"]["baseColorTexture"]), a.picture(m["normalTexture"])
            out[m["name"]] = (np.dstack([base[..., :3], np.ones(base.shape[:2])]), v.decode(skin[..., :3]))
    return out


def hewn(rows, seed):
    """자귀로 깎은 헌 들보. 폭과 두께와 길이가 1이다. 모서리는 고르지 않게 닳고 두 끝은 비스듬히 잘렸다."""
    dice = np.random.default_rng(seed)
    points = []
    for i in range(rows + 1):
        cut = dice.uniform(0.06, 0.17, 4)
        mid, half = dice.normal(0, 0.012, 2), 0.5 - np.abs(dice.normal(0, 0.018, 2))
        for (x, z), c in zip(((1, 1), (-1, 1), (-1, -1), (1, -1)), cut):
            for q in ((x, z * (1 - 2 * c)), (x * (1 - 2 * c), z)) if x * z > 0 else ((x * (1 - 2 * c), z), (x, z * (1 - 2 * c))):
                points.append((mid[0] + q[0] * half[0], np.clip(i / rows + (dice.normal(0, 0.006) if i % rows == 0 else 0), 0, 1), mid[1] + q[1] * half[1]))
    faces = [(8 * i + j, 8 * i + 8 + j, 8 * i + 8 + (j + 1) % 8, 8 * i + (j + 1) % 8) for i in range(rows) for j in range(8)]
    top = 8 * rows
    faces += [(0, 1, 2, 3), (0, 3, 4, 7), (4, 5, 6, 7)] + [tuple(top + k for k in q) for q in ((3, 2, 1, 0), (7, 4, 3, 0), (7, 6, 5, 4))]
    m = quads(points, faces, "Oak", [(p[0], p[1]) for p in points])
    if ((m.p.mean(1) - (0, 0.5, 0)) * m.n[:, 0] * (1, 0, 1)).sum() < 0:
        for k in "pnu":
            getattr(m, k)[:] = getattr(m, k)[:, ::-1] * (-1 if k == "n" else 1)
    return smooth(m, 50)


def main(path, only=""):
    v.bpy.ops.wm.read_factory_settings(use_empty=True)
    here = Path(__file__).parent
    v.BEAMS = [hewn(3, 1), hewn(8, 2), hewn(16, 3)]
    meshes, total = {}, 0
    for seed, (name, make) in enumerate(MODELS.items()):
        if only and name not in only.split(","):
            continue
        g.dice, v.rng = np.random.default_rng(2500 + seed), np.random.default_rng(2700 + seed)
        m = meshes[name] = make()
        lo, hi = m.bounds()
        total += len(m.p)
        assert np.isfinite(m.p).all() and np.isfinite(m.u).all(), name
        print(f"{name:12} {len(m.p):6} {lo.round(2).tolist()} {hi.round(2).tolist()} {[v.SLOTS[k] for k in np.unique(m.m)]}", flush=True)
    v.write(path, meshes, kept(here / "gutter.glb") | {"Slate": kept(here / "village.glb")["Slate"]})
    print("삼각형", total, "크기", round(Path(path).stat().st_size / 1e6, 1), "MB")


if __name__ == "__main__":
    main(*sys.argv[sys.argv.index("--") + 1:][:2])
