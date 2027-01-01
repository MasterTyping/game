"""옛 성의 방1 "천장 위"에만 있는 것. 궁륭의 등과 구멍의 테, 구르는 통(답차)의 면과 돌짐, 돌지 않는 두 끝벽, 감개와 도르래, 닻.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/kee_attic.py -- game/assets/scans/kee_attic.glb [이름,이름]

- 연장은 `keep.py`의 것이고 그림은 `keep.glb`의 것을 함께 쓴다. 새 이름은 `Att`로 시작한다.
- 통의 치수는 `sim/src/heart/drum.rs`의 `LONG`, `HALF`, `DOOR`, `FURNITURE`를 따른다. 면과 돌짐은 윗면이나 밑면의 가운데가 원점이고 x가 굴대를 따른다.
- 끝벽, 감개, 도르래는 z가 통의 안쪽을 본다. 벽은 통 바닥의 가운데가, 감개는 굴대가 원점이다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import keep  # noqa: E402
from keep import b, beam, block, ease, g, join, skinned, stone, v, well  # noqa: E402

LONG, HALF, EAVES = 30.0, 13.0, 22.0  # 통의 길이, 굴대에서 면까지, 윗문의 문지방
DOOR = (3.2, 4.2)
CRIBS = [(5.0, 1.8, 5.0), (3.0, 1.0, 3.0), (4.6, 3.8, 4.6), (4.0, 1.9, 4.0), (6.0, 1.8, 3.0), (8.0, 1.6, 3.4), (3.0, 3.0, 3.0)]
REEL = 2.8  # 감개의 반지름. 반의반 바퀴에 밧줄 4.4를 감아 창살의 높이와 같다
CHALK = (0.86, 0.84, 0.76)


def wood(m, seed, size=0.9, soot=0.35):
    """발과 돌에 닳은 참나무. 통 속의 등불에 결이 보이게 밝힌다."""
    m = keep.finish(m, seed, size, 8, moss=0.0, soot=soot)
    m.c = np.clip(m.c * (1.55, 1.38, 1.14), 0, 1)
    return m


def board(a, c, w, h, up=(0, 1, 0)):
    return beam(a, c, w, h, "Dark" if g.dice.random() < 0.3 else "Oak", up, 0).tint(g.dice.uniform(0.62, 1.0))


def face():
    """통의 면 한 토막, 굴대를 따라 10에 폭 26. 세로로 깐 널 위에 돌짐이 미끄러지지 않게 디딤 널을 가로 박았다. 두 모서리는 통나무다."""
    m, wide = [], 0.52
    for k in range(50):
        z = -HALF + 0.26 + wide * k
        cut = g.dice.uniform(-2.5, 2.5)
        y = -0.07 + g.dice.uniform(-0.02, 0.0)
        m += [board((-5.0, y, z), (cut - 0.01, y, z), wide - 0.02, 0.12), board((cut + 0.01, y, z), (5.0, y, z), wide - 0.02, 0.12)]
    for z in np.arange(-11.4, 11.5, 1.9):
        m.append(beam((-4.9, 0.02, z), (4.9, 0.02, z), 0.15, 0.09, "Dark", (0, 1, 0), 0))
    for z in (-HALF + 0.18, HALF - 0.18):
        m.append(beam((-5.0, 0.12, z), (5.0, 0.12, z), 0.52, 0.52, "Oak", (0, 1, 0), 1))
        m += [block(0.14, 0.60, 0.60, "Iron").move(x, 0.10, z) for x in (-3.3, 0.0, 3.3)]
    for x in (-4.0, 1.0):
        m.append(block(0.16, 0.03, 2 * HALF - 0.8, "Iron").move(x, 0.005, 0))
        m += [block(0.08, 0.05, 0.08, "Iron").spin(45).move(x, 0.02, z) for z in np.arange(-12, 12.1, 1.5)]
    m += [beam((x, -0.38, -HALF), (x, -0.38, HALF), 0.34, 0.46, "Dark", (0, 1, 0), 1) for x in (-4.2, -1.4, 1.4, 4.2)]
    return wood(m, 7100, 1.3)


def feet(w, d):
    """면에 못 박은 쇠꺾쇠. 바닥이 벽이 되어도 떨어지지 않는 까닭이다."""
    out = []
    for s in (-1, 1):
        for q in np.linspace(-0.32, 0.32, 2):
            out += [block(0.16, 0.34, 0.05, "Iron").move(q * w, 0.17, s * (d / 2 - 0.02)), block(0.05, 0.34, 0.16, "Iron").move(s * (w / 2 - 0.02), 0.17, q * d)]
    return out


def crib(k):
    """통에 못 박힌 돌짐 하나. 밑면의 가운데가 원점이고 윗면은 디딜 수 있게 널로 덮었다. 살 사이로 실린 돌이 보인다."""
    w, h, d = CRIBS[k]
    m = []
    lid = 0.14
    bench = k in (4, 5)
    # 네 모서리의 기둥과 테
    for x in (-1, 1):
        for z in (-1, 1):
            m.append(beam((x * (w / 2 - 0.16), 0, z * (d / 2 - 0.16)), (x * (w / 2 - 0.16), h - lid, z * (d / 2 - 0.16)), 0.30, 0.30, "Oak", (0, 0, 1), 1))
    for y in (0.16, h - lid - 0.14):
        m += [beam((-w / 2 + 0.05, y, s * (d / 2 - 0.13)), (w / 2 - 0.05, y, s * (d / 2 - 0.13)), 0.24, 0.24, "Oak", (0, 1, 0), 1) for s in (-1, 1)]
        m += [beam((s * (w / 2 - 0.13), y, -d / 2 + 0.05), (s * (w / 2 - 0.13), y, d / 2 - 0.05), 0.24, 0.24, "Oak", (0, 1, 0), 1) for s in (-1, 1)]
    if bench:  # 대패대: 다리 사이가 비고 밑에 시렁과 말아 둔 널이 있다
        m.append(skinned(v.refine(block(w - 0.9, 0.5, d - 1.0), 0.8), "Rubble").tint(0.10).move(0, h * 0.45, 0))
        for s in (-1, 1):
            m += [board((-w / 2 + 0.3, y, s * (d / 2 - 0.35)), (w / 2 - 0.3, y, s * (d / 2 - 0.35)), 0.34, 0.10, (0, 0, 1)) for y in (0.55, 0.98)]
            m.append(beam((-w / 2 + 0.3, 0.25, s * (d / 2 - 0.08)), (w / 2 - 0.3, h - 0.4, s * (d / 2 - 0.08)), 0.16, 0.12, "Dark", (0, 0, 1), 1))
        m += [block(0.34, 0.62, 0.14, "Oak").move(w / 2 - 0.9, h - 0.42, d / 2 + 0.02), b.turned([(0, 0.05), (0.5, 0.05), (0.5, 0.0)], "Iron", 10).spin(90, "x").move(w / 2 - 0.9, h - 0.45, d / 2 - 0.12)]
    else:  # 돌을 쟁인 궤
        m.append(skinned(v.refine(block(w - 0.9, h - 0.3, d - 0.9), 0.8), "Rubble").tint(0.12).move(0, h / 2 - 0.1, 0))
        for side in range(4):
            far, near = (w, d) if side % 2 == 0 else (d, w)
            y = 0.30
            while y < h - lid - 0.3:
                tall = min(g.dice.uniform(0.42, 0.72), h - lid - 0.12 - y)
                x = -far / 2 + 0.34
                while x < far / 2 - 0.5:
                    long = min(g.dice.uniform(0.5, 1.25), far / 2 - 0.34 - x)
                    if long > 0.2:
                        m.append(stone(long - 0.02, tall - 0.02, 0.42, 36, 0.04, 0.14, 5, "Hewn" if g.dice.random() < 0.7 else "Mossy").tint(*(g.dice.uniform(0.8, 1.1) * np.array((1.0, 0.86, 0.66)))).move(x + long / 2, y + tall / 2, near / 2 - 0.44 + g.dice.uniform(-0.05, 0.05)).spin(90 * side))
                    x += long
                y += tall
            for q in np.linspace(-0.5, 0.5, max(2, round(far / 1.5)) + 1)[1:-1]:
                m.append(beam((q * far, 0.1, near / 2 - 0.10), (q * far, h - lid - 0.05, near / 2 - 0.10), 0.20, 0.13, "Dark", (0, 0, 1), 0).spin(90 * side))
            if h > 1.5:
                m.append(block(far - 0.1, 0.10, 0.03, "Iron").move(0, h * 0.52, near / 2 - 0.02).spin(90 * side))
    n = round(d / 0.42)
    for j in range(n):
        z = d * ((j + 0.5) / n - 0.5)
        m.append(board((-w / 2, h - lid / 2, z), (w / 2, h - lid / 2, z), d / n - 0.02, lid))
    m += [block(0.10, 0.02, d - 0.1, "Iron").move(s * (w / 2 - 0.35), h + 0.002, 0) for s in (-1, 1)]
    return wood(m + feet(w, d), 7120 + k, 0.8)


def end(doors):
    """통의 돌지 않는 끝벽, 39 x 39. 참나무 뼈대에 널을 대고, 널이 떨어진 데는 욋가지에 회를 발랐다. 서쪽에는 위아래로 문이 났고 동쪽에는 굴대 높이에 둥근 바람창이 있다."""
    wide, low, high = 19.5, HALF - 19.5, HALF + 19.5
    dw, dh = DOOR
    gaps = [(0.0, dh), (EAVES, 2 * HALF)] if doors else []
    eye = 3.3
    open_ = lambda x, y: any(abs(x) < dw and lo < y < hi for lo, hi in gaps) or (not doors and math.hypot(x, y - HALF) < eye)
    sill = [low, -0.15, 4.45, 8.9, 13.0, 17.4, 21.75, 26.25, high]
    m = []
    cuts = np.linspace(-wide, wide, 61)
    for x0, x1 in zip(cuts, cuts[1:]):
        x = (x0 + x1) / 2
        for y0, y1 in zip(sill, sill[1:]):
            y = (y0 + y1) / 2
            if doors and open_(x, y):
                continue
            pieces = [(y0, y1)]
            if not doors and abs(x) < eye and y1 > HALF - eye and y0 < HALF + eye:
                lift = math.sqrt(eye ** 2 - x * x)
                pieces = [(y0, min(y1, HALF - lift)), (max(y0, HALF + lift), y1)]
            for p0, p1 in pieces:
                if p1 - p0 > 0.1:
                    m.append(board((x, p0, -0.5 + g.dice.uniform(-0.03, 0.03)), (x, p1, -0.5), x1 - x0 - 0.008, 0.22, (0, 0, 1)))
    posts = [-19.2, -16.0, -12.9, -9.7, -6.6, -3.45, 3.45, 6.6, 9.7, 12.9, 16.0, 19.2]
    for z in (-0.16, -0.84):
        for x in posts:
            m += [beam((x, a, z), (x, c, z), 0.42, 0.32, "Oak", (0, 0, 1), 0) for a, c in ((low, 9.0), (9.0, high))]
        for y in sill:
            sides = [(-wide, wide)]
            if not doors and abs(y - HALF) < eye:
                sides = [(-wide, -eye), (eye, wide)]
            for a, c in sides:
                cut = np.linspace(a, c, max(2, round((c - a) / 9.0) + 1))
                m += [beam((p, y, z), (q, y, z), 0.40, 0.34, "Oak", (0, 1, 0), 0) for p, q in zip(cut, cut[1:])]
        for k, (x0, x1) in enumerate(zip(posts, posts[1:])):  # 비스듬한 버팀대
            for j, (y0, y1) in enumerate(zip(sill, sill[1:])):
                if (k * 3 + j * 5) % 4 == 1 and x1 - x0 < 4 and 0 < j < 7:
                    flip = (k + j) % 2
                    m.append(beam((x0 if flip else x1, y0, z * 1.02), (x1 if flip else x0, y1, z * 1.02), 0.26, 0.22, "Dark", (0, 0, 1), 0))
    # 떨어진 널 자리에 바른 회
    path = (np.array([(-wide, 0.0), (wide, 0.0)]), np.tile((0.0, 1.0), (2, 1)))
    for side in (1, -1):
        for k, (x0, x1) in enumerate(zip(posts, posts[1:])):
            for j, (y0, y1) in enumerate(zip(sill, sill[1:])):
                if (k * 5 + j * 3 + (side > 0)) % 5 > 1 or open_((x0 + x1) / 2, (y0 + y1) / 2) or not doors and abs(x0 + x1) / 2 < 5 and abs(y0 + y1 - 2 * HALF) < 10 or x1 - x0 > 4:
                    continue
                x, y = np.meshgrid(np.linspace(x0 + 0.15, x1 - 0.15, 12), np.linspace(y0 + 0.15, y1 - 0.15, 12), indexing="ij")
                p = np.stack([x, y, np.zeros_like(x)], -1)
                f = 0.35 + 0.9 * g.solid_noise(p, 0.5, 7150 + k * 9 + j) + 0.4 * g.solid_noise(p, 1.7, 7151)
                p[..., 2] = -0.30 - 0.06 * ease(0.3, 0.0, f) if side > 0 else -0.70 + 0.06 * ease(0.3, 0.0, f)
                t = well.limed(p, x, f, 57.3, side < 0)
                if t.n[:, 0, 2].mean() * side < 0:
                    t = v.Mesh(t.p[:, ::-1], -t.n[:, ::-1], t.u[:, ::-1], t.m, t.c[:, ::-1])
                m.append(t.tint(0.80, 0.72, 0.58))
    if doors:
        for lo, hi in gaps:
            for s in (-1, 1):
                m.append(beam((s * (dw + 0.22), lo - 0.3, -0.5), (s * (dw + 0.22), hi + 0.4, -0.5), 0.44, 1.16, "Oak", (0, 0, 1), 2))
                m += [block(0.50, 0.12, 1.22, "Iron").move(s * (dw + 0.22), y, -0.5) for y in (lo + 0.5, hi - 0.4)]
            m.append(beam((-dw - 0.9, hi + 0.24, -0.5), (dw + 0.9, hi + 0.24, -0.5), 0.48, 1.24, "Oak", (0, 1, 0), 2))
        # 아랫문의 문지방: 창살이 내려가는 홈의 두 쇠
        m += [beam((-dw, -0.10, z), (dw, -0.10, z), 0.22, 0.18, "Dark", (0, 1, 0), 1) for z in (-0.18, -0.82)]
    else:
        ring = lambda r0, r1, z0, z1, slot: g.lathe([(z0, r0), (z0, r1), (z1, r1), (z1, r0), (z0, r0)], slot, 40).move(0, HALF, 0)
        m += [ring(eye - 0.05, eye + 0.36, -0.95, -0.05, "Oak"), ring(eye - 0.10, eye + 0.02, -0.98, -0.02, "Iron")]
        for k in range(9):
            y = -2.8 + 0.7 * k
            half = math.sqrt(eye ** 2 - y * y) - 0.05
            if k != 5:
                m.append(board((-half, HALF + y, -0.5), (half, HALF + y + (0.5 if k == 2 else 0), -0.5), 0.52, 0.07, (0, 0.55, 0.83)))
        m.append(beam((0, HALF - eye, -0.5), (0, HALF + eye, -0.5), 0.26, 0.26, "Oak", (0, 0, 1), 1))
    m = wood(m, 7200 + doors, 4.0, 0.3)
    g.blend(m, ease(0.15, 0.8, g.solid_noise(m.p * (1, 0.07, 1), 0.8, 7205)) * 0.45, (0.55, 0.54, 0.50))
    return m


def reel():
    """통의 굴대에 물린 큰 감개. 네 살이 통의 네 모서리까지 뻗어 통과 함께 돈다. 바깥 테에는 멈춤쇠가 무는 쇠이가 박혔다."""
    m = []
    for k in range(4):
        q = math.radians(45 + 90 * k)
        way = np.array((math.cos(q), math.sin(q), 0))
        m.append(beam(way * 0.5 + (0, 0, 0.24), way * 18.1 + (0, 0, 0.24), 0.46, 0.30, "Oak", (0, 0, 1), 2))
        m += [block(0.56, 0.12, 0.38, "Iron").spin(math.degrees(q) - 90, "z").move(way[0] * r, way[1] * r, 0.24) for r in (3.5, 8.0, 12.5, 17.0)]
    ring = lambda r0, r1, z0, z1, slot: g.lathe([(z0, r0), (z0, r1), (z1, r1), (z1, r0), (z0, r0)], slot, 48)
    m += [ring(REEL - 0.34, REEL + 0.30, z, z + 0.12, "Oak") for z in (0.44, 1.14)]
    m += [ring(REEL + 0.28, REEL + 0.34, z - 0.01, z + 0.13, "Iron") for z in (0.44, 1.14)]
    for k in range(28):
        q = math.tau * k / 28
        r = REEL - 0.08
        m.append(board((r * math.cos(q), r * math.sin(q), 0.52), (r * math.cos(q), r * math.sin(q), 1.18), math.tau * r / 28 - 0.01, 0.12, (math.cos(q), math.sin(q), 0)))
    for k in range(8):
        q = math.radians(45 * k + 22.5)
        m += [beam((0.35 * math.cos(q), 0.35 * math.sin(q), z), (2.6 * math.cos(q), 2.6 * math.sin(q), z), 0.24, 0.16, "Oak", (0, 0, 1), 1) for z in (0.52, 1.18)]
    for k in range(24):
        q = math.degrees(math.tau * k / 24)
        m.append(block(0.24, 0.20, 0.14, "Iron").move(REEL + 0.40, 0, 1.20).spin(q, "z"))
    m += [g.lathe([(0.0, 0.0), (0.0, 0.46), (1.55, 0.46), (1.62, 0.38), (1.62, 0.0)], "Oak", 18), ring(0.44, 0.52, 0.10, 0.34, "Iron"), ring(0.44, 0.52, 1.28, 1.48, "Iron")]
    return wood(m, 7300, 0.9)


def coil(turns=6):
    """감개에 이미 감긴 밧줄. 굴대가 원점이다."""
    m = []
    for k in range(turns):
        z = 0.62 + 0.085 * k
        m.append(g.lathe([(z - 0.045, REEL - 0.02), (z, REEL + 0.055), (z + 0.045, REEL - 0.02)], "Canvas", 48).tint(g.dice.uniform(0.75, 0.95)))
    return keep.finish(m, 7320, 0.8, 8, moss=0.0)


def pawl():
    """테의 이를 무는 멈춤쇠. 굴대가 원점이고 x로 0.95 뻗는다."""
    m = [block(0.95, 0.16, 0.14, "Iron").move(0.42, 0, 0), block(0.16, 0.30, 0.16, "Iron").move(0.86, -0.12, 0), g.lathe([(-0.14, 0.0), (-0.14, 0.14), (0.14, 0.14), (0.14, 0.0)], "Iron", 14), block(0.5, 0.10, 0.10, "Iron").move(-0.30, 0.02, 0)]
    return b.oiled(v.refine(join(m), 0.2), 7330, 0.5)


def cheek():
    """도르래를 물고 벽에 박힌 쇠테. 도르래의 굴대가 원점이고 벽은 z -0.42다."""
    m = [block(0.16, 1.30, 0.07, "Iron").move(s, 0, z) for s in (0,) for z in (-0.20, 0.20)]
    m += [block(0.16, 0.10, 0.62, "Iron").move(0, y, -0.12) for y in (-0.62, 0.62)] + [block(0.62, 1.7, 0.07, "Oak").move(0, 0, -0.38)]
    m += [block(0.10, 0.10, 0.06, "Iron").spin(45, "z").move(x, y, -0.33) for x in (-0.2, 0.2) for y in (-0.72, 0.72)]
    m.append(g.lathe([(-0.26, 0.0), (-0.26, 0.09), (0.28, 0.09), (0.28, 0.0)], "Iron", 12))
    return b.oiled(v.refine(join(m), 0.25), 7340, 0.5)


def sheave():
    """골이 파인 놋 도르래. 굴대가 원점이고 z를 본다. 반지름 0.45."""
    m = [g.lathe([(-0.12, 0.0), (-0.12, 0.48), (-0.04, 0.42), (0.04, 0.42), (0.12, 0.48), (0.12, 0.0)], "Brass", 24)]
    m += [block(0.34, 0.07, 0.03, "Brass").move(0.24, 0, 0.13).spin(60 * k, "z").tint(0.6) for k in range(6)]
    return b.oiled(v.refine(join(m), 0.3), 7350, 0.6)


def seat():
    """닻이 앉는 쇠테. 디디는 면의 가운데가 원점이다."""
    m = [b.turned([(-0.02, 1.34), (0.05, 1.34), (0.07, 1.26), (0.05, 1.16), (-0.02, 1.16)], "Iron", 28)]
    m += [block(0.34, 0.05, 0.22, "Iron").move(1.42, 0.02, 0).spin(90 * k + 45) for k in range(4)]
    return b.oiled(v.refine(join(m), 0.4), 7360, 0.5)


def tread():
    """밟으면 내려앉는 닻. 쇠를 두른 둥근 참나무 판에 석공이 백묵으로 두 발을 그려 놓았다."""
    m = []
    for k in range(6):
        z = -0.90 + 0.36 * k
        half = math.sqrt(max(1.10 ** 2 - z * z, 0.05))
        m.append(board((-half, -0.05, z), (half, -0.05, z), 0.35, 0.10))
    m.append(b.turned([(-0.10, 1.13), (0.012, 1.13), (0.02, 1.05), (-0.10, 1.05)], "Iron", 28))
    m += [block(0.14, 0.02, 2.1, "Iron").move(x, 0.006, 0) for x in (-0.72, 0.72)]
    m += [b.turned([(-0.55, 0.0), (-0.55, 0.16), (-0.10, 0.16), (-0.10, 0.0)], "Iron", 12)]
    m = wood(m, 7370, 0.35, 0.2)
    print_ = []
    for s in (-1, 1):  # 발자국 둘
        for cz, rx, rz in ((-0.10, 0.115, 0.20), (0.24, 0.085, 0.10)):
            ring = [(s * 0.24 + rx * math.cos(q), 0.022, cz + rz * math.sin(q)) for q in np.arange(10) * math.tau / 10]
            f = v.quads([(s * 0.24, 0.022, cz), *ring], [(0, (k + 1) % 10 + 1, k + 1) for k in range(10)], "Plaster", np.zeros((11, 2)))
            f.m = np.full(len(f.p), keep.BARE)
            print_.append(f.tint(*CHALK))
    return join([m, *print_])


def lamp():
    """모서리의 통나무에 걸린 짐벌 등. 두 겹의 쇠고리가 돌아 통이 굴러도 등은 늘 바로 선다. 불의 가운데가 원점이다."""
    m = [b.turned([(y - 0.02, r), (y - 0.02, r + 0.035), (y + 0.02, r + 0.035), (y + 0.02, r)], "Iron", 16) for y, r in ((-0.27, 0.15), (0.25, 0.15))]
    m += [b.turned([(0.25, 0.17), (0.40, 0.10), (0.44, 0.0)], "Iron", 14), b.turned([(-0.33, 0.0), (-0.33, 0.17), (-0.26, 0.17)], "Iron", 14)]
    m += [g.rod((0.175 * math.cos(q), -0.28, 0.175 * math.sin(q)), (0.175 * math.cos(q), 0.27, 0.175 * math.sin(q)), 0.012) for q in np.arange(6) * math.pi / 3]
    m += [v.hoop(0.58, 0.035), v.hoop(0.50, 0.03).spin(90)]
    return b.oiled(v.refine(join(m), 0.25), 7380, 0.5)


def glass():
    return keep.globe().move(0, 0.57, -0.95)


def web():
    """궁륭의 등 한 줄, 폭 6.4에 길이 2.2. 가운데가 조금 솟고 두 옆은 둥글게 내려간다. 막돌을 엇물려 쌓고 회를 부어 굳힌 위로 석공들이 다닌 자국이 있다. 길의 윗면보다 0.05 낮다."""
    m = []
    drop = lambda x: -0.05 - 0.02 * abs(x) / 3 - 1.5 * max(abs(x) - 3.05, 0) ** 1.35
    for k in range(4):
        z = -1.1 + 0.55 * (k + 0.5)
        cut = np.concatenate([[-4.5], np.sort(np.linspace(-3.9, 3.9, 13) + g.dice.uniform(-0.18, 0.18, 13)), [4.5]])
        for a, c in zip(cut, cut[1:]):
            x = (a + c) / 2
            tilt = math.degrees(math.atan2(drop(c) - drop(a), c - a))
            lift = g.dice.uniform(-0.03, 0.0)
            m.append(stone((c - a) / math.cos(math.radians(tilt)) - 0.015, 0.26, 0.535, 30, 0.04, 0.10, 4, "Hewn" if g.dice.random() < 0.6 else "Mossy").spin(tilt, "z").move(x, drop(x) - 0.13 + lift, z).tint(*(g.dice.uniform(0.82, 1.12) * np.array((1.04, 0.90, 0.70)))))
    x, z = np.meshgrid(np.linspace(-3.5, 3.5, 30), np.linspace(-1.12, 1.12, 11), indexing="ij")  # 부어 굳힌 회가 줄눈과 낮은 데에 남았다
    y = np.vectorize(drop)(x)
    p = np.stack([x, y, z], -1)
    f = 0.16 + 0.8 * g.solid_noise(p, 0.9, 7401) * ease(1.12, 0.7, np.abs(z)) - 0.3 * ease(0.7, 1.12, np.abs(z)) + 0.3 * g.solid_noise(p, 2.6, 7402)
    p[..., 1] = y + 0.035 * ease(-0.1, 0.35, f) - 0.02
    k = lambda i, j: i * 11 + j
    show = np.maximum.reduce([f[:-1, :-1], f[1:, :-1], f[:-1, 1:], f[1:, 1:]]) > 0
    t = v.smooth(v.quads(p.reshape(-1, 3), [(k(i, j), k(i, j + 1), k(i + 1, j + 1), k(i + 1, j)) for i, j in zip(*np.nonzero(show))], "Plaster", np.stack([x / 3.4, z / 3.4], -1).reshape(-1, 2)), 70)
    m.append(t.tint(0.74, 0.64, 0.50))
    return keep.finish(m, 7410, 0.9, 8, moss=0.10, soot=0.15)


def rib():
    """길을 가로질러 궁륭을 짊어진 갈비. 등 위로 조금 드러난 다듬은 돌의 줄이고 두 옆으로 내려간다."""
    m = []
    for x in np.arange(-4.2, 4.21, 0.7):
        y = -0.03 - 1.5 * max(abs(x) - 3.05, 0) ** 1.35
        m.append(stone(0.68, 0.40, 0.62, 60, 0.04, 0.14, 7, "Hewn").tint(1.05, 0.92, 0.72).spin(-math.copysign(min(60, 62 * max(abs(x) - 3.0, 0)), x), "z").move(x, y - 0.20, 0))
    return keep.finish(m, 7420, 0.6, 8, moss=0.1, soot=0.15)


def rim(k):
    """본당으로 꺼진 구멍의 테 30도. 구멍의 가운데가 원점이고 0도(x)에 놓인다. 두께 1.4의 궁륭이 층층이 깨져 나간 낯이고, 1에는 부러진 갈비가 허공으로 내민다."""
    m = []
    for row, (y, r0) in enumerate(((-0.25, 6.9), (-0.72, 6.5), (-1.15, 6.95))):
        a = -15.0
        while a < 14.6:
            step = g.dice.uniform(5.0, 8.5)
            step = min(step, 15.0 - a)
            r = r0 + g.dice.uniform(-0.35, 0.55)
            m.append(b.hung(stone(math.radians(step) * (r + 0.5) - 0.02, 0.46, 1.5 + g.dice.uniform(-0.2, 0.3), 60, 0.05, 0.20, 7, "Hewn" if g.dice.random() < 0.6 else "Rubble").tint(*(g.dice.uniform(0.8, 1.05) * np.array((1.0, 0.87, 0.68)))).spin(g.dice.normal(0, 3)), a + step / 2, y + g.dice.uniform(-0.05, 0.05), r + 0.75))
            a += step
    if k:
        for n in range(3):
            m.append(b.hung(stone(0.72, 0.62, 0.74, 70, 0.05, 0.18, 8, "Hewn").tint(1.0, 0.88, 0.70).spin(-6 * n, "x"), 2, -0.62 - 0.12 * n * n, 6.3 - 0.72 * n))
        m += [beam(keep.at(7.6, 5 + 3 * s, 0.15), keep.at(5.2 - s, 5 + 3 * s, 0.05 - 0.3 * s), 0.26, 0.20, "Dark", detail=2) for s in (0, 1)]
    for _ in range(7):
        s = g.dice.uniform(0.15, 0.42)
        m.append(b.hung(stone(1.4 * s, 0.8 * s, s, 20, 0.05, 0.16, 4).spin(g.dice.uniform(0, 360)), g.dice.uniform(-14, 14), 0.05 + 0.3 * s, g.dice.uniform(7.3, 8.4)))
    return keep.finish(m, 7430 + k, 0.6, 10, moss=0.25, soot=0.1)


MODELS = {
    "AttFace": face, **{f"AttCrib{k}": (lambda k=k: crib(k)) for k in range(7)}, "AttWest": lambda: end(True), "AttEast": lambda: end(False),
    "AttReel": reel, "AttCoil": coil, "AttPawl": pawl, "AttCheek": cheek, "AttSheave": sheave, "AttSeat": seat, "AttTread": tread,
    "AttLamp": lamp, "AttLampGlass": glass, "AttWeb": web, "AttRib": rib, "AttRim0": lambda: rim(0), "AttRim1": lambda: rim(1),
}

if __name__ == "__main__":
    keep.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
