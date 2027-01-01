"""새 층들을 잇는 우물 마당의 벽과 계단과 발코니, 상과 좌판, 창밖의 성.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/well.py -- game/assets/scans/well.glb [이름,이름]

- 연장은 `gutter.py`, `loft.py`, `village.py`, `ridge.py`의 것이고 그림은 먼저 지은 GLB에서 꺼내 쓴다. 스캔 원본이 없어도 짓는다.
- 자리는 우물의 가운데에서 잰다. `sim::well`처럼 각은 동쪽이 0도이고 남쪽(+z)으로 잰다. 연장들의 각은 그 반대라 부호를 바꾸어 넘긴다.
- 벽에 붙는 것은 x가 각이 커지는 쪽, z가 우물의 가운데를 보게 짓고 `hung`이 세운다.
- 치수는 `sim/src/well.rs`에서 바뀌면 여기의 것도 고친다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import gutter as g  # noqa: E402
import loft  # noqa: E402
import village as v  # noqa: E402
from gutter import aged, framed, patchy, set_, skinned, stone  # noqa: E402
from ridge import hewn, kept  # noqa: E402
from village import TAU, bar, beam, block, ease, join, noise, quads, smooth  # noqa: E402

v.SLOTS[:] = ["Hewn", "Mossy", "Rubble", "Oak", "Dark", "Iron", "Slate", "Plaster", "Canvas", "Bark"]
WAYS = ((0, 8), (189, 16), (9, 24), (189, 32))  # 길이 이어지는 문. 1층으로 나가는 문과, 세 층을 이기고 돌아오는 문이다
UNDER = (180, 0)  # 4층의 밑에서 올라오는 바닥의 문. 굴은 늘 깊고, 닫힌 문짝과 빗장은 `hatch`가 따로 짓는다
CAGE = (9, 40)  # 끝 층으로 오르는 짐칸이 드나드는 문. 굴이 깊고, 두 문짝은 `gate`가 따로 짓는다
GLOW = len(v.SLOTS)  # 그림이 없는 칸. 불 켜진 창이 쓴다

WALL, CROWN, STOREY = 17.5, 48.0, 8.0
RIM, SHALLOW, WIDE = 9.8, 13.2, 18
INNER, OUTER, FOOT, LANDING = (11.4, 1.6), (15.2, 2.0), 120, 162
PARAPET, THICK = 0.9, 0.5
PIER = (13.2, 17.0)
LIFT = 7.0  # 위의 두 계단이 매달린 높이
# 셋째와 넷째 계단의 밧줄을 맨 각과, 거기서 도르래를 단 팔까지의 높이. 셋째의 팔은 넷째가 내려앉는 길을 비켜 더 높거나 낮다. `game/src/well.rs`의 `HUNG`과 같다
HUNG = (((148, 5.9), (118, 14.4), (76, 12.6), (30, 5.9)), ((150, 5.9), (94, 5.9), (72, 5.9), (38, 5.9)))
DOORS = ((0, 8, 1.25, 2.3), (189, 16, 1.10, 2.2), (171, 16, 1.10, 2.2), (9, 24, 1.10, 2.2), (-9, 24, 1.10, 2.2), (189, 32, 1.10, 2.2), (171, 32, 1.10, 2.2), (9, 40, 1.10, 2.2), (-9, 40, 1.10, 2.2), (180, 0, 1.6, 2.2))  # 각, 바닥, 반폭, 홍예가 시작하는 높이
LIGHTS = ((-99.2, 13.6), (-90, 13.6), (-80.8, 13.6))  # 큰 창의 세 칸
PANE = (1.12, 5.0)
BLIND = ((48, 13), (75, 21), (112, 20.2), (140, 12), (-40, 22), (-130, 25), (-35, 34), (45, 33), (90, 38), (-90, 33), (-140, 37), (140, 40), (28, 4.5), (-28, 4.5), (152, 4.5), (-150, 5))  # 막힌 창
BUCKET = (184, 196)  # 두레박을 타는 데
SUN = 24.2  # 해의 맞은편. 덮개는 이쪽부터 열린다


def at(r, a, y=0.0):
    return g.spot(r, -np.asarray(a, float), y)


def hung(m, a, y, r=WALL):
    """x가 각이 커지는 쪽, z가 가운데를 보게 둘레에 세운다."""
    s, c = math.sin(math.radians(a)), math.cos(math.radians(a))
    return m.turn(np.array([(-s, 0, -c), (0, 1, 0), (c, 0, -s)]), at(r, a, y))


def bent(m, r, a, y, rise=0.0):
    """x를 반지름 `r`의 둘레로 말고 `rise`만큼 기울인다. z가 가운데를 본다."""
    q, deep = np.radians(a) + m.p[..., 0] / r, r - m.p[..., 2]
    s, c = np.sin(q), np.cos(q)
    n = np.stack([-s * m.n[..., 0] - c * m.n[..., 2], m.n[..., 1], c * m.n[..., 0] - s * m.n[..., 2]], -1)
    p = np.stack([deep * c, y + m.p[..., 1] + rise * m.p[..., 0], deep * s], -1)
    return v.Mesh(p, n, m.u, m.m, m.c)


def flat_path(w):
    return np.array([(-w, 0.0), (w, 0.0)]), np.array([(0.0, 1.0), (0.0, 1.0)])


def stained(m, seed, low=0.0):
    """벽의 세월. 새어 흐른 물자국과 넓은 얼룩과, 바닥 가까이의 이끼."""
    y = m.p[..., 1]
    wide, some = 1.5 * g.solid_noise(m.p, 0.13, seed), 1.4 * g.solid_noise(m.p, 0.5, seed + 1)
    run = 1.0 * g.solid_noise(m.p * (1, 0.06, 1), 0.8, seed + 2) + 0.6 * g.solid_noise(m.p * (1, 0.05, 1), 2.4, seed + 3)
    side = 1 - ease(0.4, 0.8, np.abs(m.n[..., 1]))
    g.blend(m, 0.5 + 0.55 * wide + 0.25 * some, (0.70, 0.70, 0.70))
    g.blend(m, ease(0.05, 0.7, run) * side * 0.8, (0.42, 0.42, 0.39))
    g.blend(m, ease(0.3, 0.85, -run) * side * 0.45, (1.22, 1.20, 1.12))
    green = ease(0.0, 0.7, some + 0.4 * wide) * (1 - ease(low + 1.5, low + 9, y + 2 * wide)) + 0.5 * ease(0.5, 0.9, m.n[..., 1])
    g.blend(m, green * 0.85, (0.62, 0.74, 0.42))
    m.c = np.clip(m.c, 0, 1)
    return m


# --- 벽 --------------------------------------------------------------------------

SHELL = None


def shell():
    path = loft.inward(45.0, 405.0, WALL)
    total = g.run(path)[-1]
    s_of = lambda a: ((405 + a) % 360) / 360 * total
    round_ = lambda half, spring, y: lambda q: half + 0.36 if q < y + spring else math.sqrt(max((half + 0.40) ** 2 - (q - y - spring) ** 2, 0))
    holes = [(s_of(a), round_(half, spring, y), y - 0.2, y + spring + half + 0.40) for a, y, half, spring in DOORS]
    holes += [(s_of(a), round_(PANE[0], PANE[1], y), y - 0.2, y + PANE[1] + PANE[0] + 0.40) for a, y in LIGHTS]
    holes += [(s_of(a), round_(0.55, 1.5, y), y - 0.2, y + 2.45) for a, y in BLIND]
    v.STONE, v.COURSE = 1.0, 0.8
    deep = [(s_of(a) - half - 0.1, s_of(a) + half + 0.1, y - 0.3, y + spring + half + 0.1, 0) for a, y, half, spring in DOORS]
    deep.append((s_of(-99.2) - 1.2, s_of(-80.8) + 1.2, 13.3, 20.1, 0))
    deep += [(s_of(a) - 0.6, s_of(a) + 0.6, y - 0.1, y + 2.1, 2) for a, y in BLIND]
    core = g.core(path, -0.6, lambda s: CROWN + 2.6, 900, 0.9, 0, deep)
    back = g.arc(WALL + 1.2, 45.0, 405.0)
    v.STONE, v.COURSE = 2.2, 2.0
    n = len(back[0]) - 1
    solid = np.ones((n, 27), int)
    outer = v.masonry(back, -1.0, solid, 0.4, 0.0, 901, 0, -1.0)
    mid = np.degrees(np.arctan2(outer.p[..., 2].mean(1), outer.p[..., 0].mean(1)))
    h = outer.p[..., 1].mean(1)
    gone = (np.abs(mid + 90) < 16) & (h > 12) & (h < 21)  # 창으로는 밖이 보이고
    for a, y in WAYS + (UNDER, CAGE):  # 이어지는 문의 굴은 겉벽을 지나 이어진다
        gone |= (np.abs((mid - a + 180) % 360 - 180) < 7) & (h > y - 1.2) & (h < y + 5)
    outer = outer[~gone]
    v.STONE, v.COURSE = 0.72, 0.56
    core.c = np.where(core.c.max((1, 2), keepdims=True) < 0.2, core.c, 0.75)
    keep = lambda p: 0.60 + 0.8 * g.solid_noise(p, 0.15, 903) + 0.4 * g.solid_noise(p, 0.55, 904) + loft.dice.normal(0, 0.05, len(p)) - (loft.dice.random(len(p)) < 0.02)
    return join([core, outer]), loft.clad(path, -0.1, lambda s: CROWN + 2.4, keep, holes, (0.34, 0.86), (0.6, 2.1), (0.0, 0.09), shut=True)


def recess(half, high, deep, tone=0.75):
    """문 안의 굴. 옆과 천장과 바닥과 막다른 벽이다."""
    w, out = half + 0.28, []
    for x0, x1, y0, y1, z0, z1 in ((-w - 0.3, -w, 0, high, -deep, -0.3), (w, w + 0.3, 0, high, -deep, -0.3), (-w - 0.3, w + 0.3, high, high + 0.3, -deep, -0.3), (-w - 0.3, w + 0.3, -0.3, 0, -deep, 0.1), (-w - 0.3, w + 0.3, 0, high, -deep - 0.3, -deep)):
        out.append(skinned(v.refine(block(x1 - x0, y1 - y0, z1 - z0), 0.6), "Rubble").tint(tone).move((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2))
    return out


def passage(half, high):
    """문 안의 길. 열린 두 문짝 뒤로 계단 넷을 올라 층계참에서 옆으로 꺾인다."""
    w, top = half + 0.28, high + 0.8
    side = lambda x0, x1, y0, y1, z0, z1, tone=0.75: skinned(v.refine(block(x1 - x0, y1 - y0, z1 - z0), 0.6), "Rubble").tint(tone).move((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)
    out = [side(w, w + 0.3, -0.3, top, -6.2, -0.3), side(-w - 0.3, -w, -0.3, top, -3.9, -0.3), side(-w - 3.6, w + 0.3, 0.5, top, -6.5, -6.2), side(-w - 3.6, -w, 0.5, top, -3.9, -3.6), side(-w - 3.9, -w - 3.6, 0.5, top, -6.5, -3.6, 0.4),
           side(-w - 0.3, w + 0.3, high, high + 0.3, -2.2, -0.3), side(-w - 0.3, w + 0.3, high, top + 0.3, -2.5, -2.2), side(-w - 3.9, w + 0.3, top, top + 0.3, -6.5, -2.2), side(-w, w, -0.3, 0, -2.3, 0.1), side(-w - 0.3, w + 0.3, -1.4, -0.24, -2.3, -0.28)]
    for k in range(4):
        out += [stone(x1 - x0 - 0.012, 0.24, 0.56, 60, 0.03, 0.12, 7).move((x0 + x1) / 2, 0.08 + 0.2 * k, -2.35 - 0.42 * k) for cut in [g.split(2 * w, 0.9, 1.6) - w] for x0, x1 in zip(cut, cut[1:])]
    out.append(side(-w, w, -0.3, 0.60, -3.9, -3.5))
    for z0, z1 in ((-4.75, -3.75), (-5.5, -4.75), (-6.25, -5.5)):
        cut = g.split(2 * w + 3.6, 0.8, 1.5) - w - 3.6
        out += [stone(x1 - x0 - 0.012, 0.24, z1 - z0 - 0.012, 44, 0.028, 0.11, 6).move((x0 + x1) / 2, 0.68, (z0 + z1) / 2) for x0, x1 in zip(cut, cut[1:]) if x0 > -w - 0.9 or z1 < -3.7]
    lean = math.radians(24)
    for s in (-1, 1):
        out.append(g.leaf(half - 0.02, high - 0.12).spin(s * (90 - 24) + 180 * (s > 0)).move(s * (half + 0.10 - math.sin(lean) * half / 2), 0.02, -0.62 - math.cos(lean) * half / 2))
    return out


def boards(half, high):
    """문을 막은 비계목 셋."""
    out = []
    out.append(beam((-half - 0.75, 0.05, 0.42), (half + 0.35, high - 0.35, 0.10), 0.24, 0.20, "Oak", (0, 0, 1), 1))
    out.append(beam((half + 0.75, 0.05, 0.34), (-half - 0.30, high - 0.75, 0.16), 0.22, 0.20, "Oak", (0, 0, 1), 1))
    out.append(beam((-half - 0.6, 1.25, 0.20), (half + 0.6, 1.32, 0.20), 0.20, 0.18, "Oak", (0, 1, 0), 1))
    out += [block(0.09, 0.09, 0.05, "Iron").spin(45, "z").move(s * (half + 0.2), 1.28, 0.32) for s in (-1, 1)]
    return out


def opening(a, y, half, spring):
    out = [framed(flat_path(4), 4, y * 0, half, spring, 60)]
    high = spring + half + 0.15
    if (a, y) in WAYS:
        out += passage(half, high)
    elif (a, y) == UNDER:
        out += recess(half, high, 3.0, 0.42)
    elif (a, y) == CAGE:
        out += recess(half, high, 3.0, 0.62)
    else:
        out += recess(half, high, 0.9)
        out.append(g.leaf(2 * half + 0.3, high).move(0, 0, 0).spin(180).move(0, 0, -0.62))
    m = join(out)
    return hung(m, a, y)


def wall(middle):
    """벽의 한 쪽. 원점은 우물 가운데의 높이 24다."""
    global SHELL
    SHELL = SHELL or shell()
    away = lambda a: np.abs((a - middle + 180) % 360 - 180)
    ang = lambda p: np.degrees(np.arctan2(p[:, 2], p[:, 0]))
    core, stones = SHELL
    out = [core[away(ang(core.p.mean(1))) <= 45], stones[np.repeat(away(ang(stones.p.reshape(-1, 30, 3).mean(1))) <= 45, 10)]]
    for a, y, half, spring in DOORS:
        if away(a) < 45:
            out.append(opening(a, y, half, spring))
    for a, y in BLIND:
        if away(a) < 45:
            out.append(hung(framed(flat_path(3), 3, 0, 0.55, 1.5, 34), a, y))
    clear = lambda a, y, r=3.2: all(abs((a - q + 180) % 360 - 180) * WALL / 57.3 > r + half - 1 or not h - 0.6 < y < h + 4.2 for q, h, half, _ in DOORS) and not (abs((a + 90 + 180) % 360 - 180) < 17 and 12.8 < y < 20.6)
    # 돌림띠
    for y in (15.55, 23.55, 31.55, 39.55, 47.3):
        a = middle - 45 + g.dice.uniform(0, 1)
        while a < middle + 45:
            w = g.dice.uniform(0.9, 1.7)
            q = a + math.degrees(w / 2 / WALL)
            a += math.degrees(w / WALL)
            if g.dice.random() > 0.10 and clear(q, y) and a <= middle + 45.3:
                out.append(bent(stone(w - 0.015, 0.28, 0.44, 30, 0.03, 0.12).move(0, 0, 0.02), WALL, q, y))
    return stained(join(out), 910, 0).move(0, -24, 0)


def hatch(shut):
    """바닥의 문의 두 문짝과 참나무 빗장 둘. 닫혀 있을 때는 마당 쪽에서 빗장을 질렀고, 열리면 문짝은 안쪽으로 젖혀지고 들어낸 빗장은 문 옆 벽에 기대섰다."""
    half, high = 1.6, 3.95
    out, turn = [], 0 if shut else 78
    for s in (-1, 1):
        a = math.radians(turn)
        out.append(g.leaf(half + 0.10, high).spin(-s * turn + 180 * (s > 0)).move(s * (half + 0.12 - math.cos(a) * half / 2), 0.02, -0.66 - math.sin(a) * half / 2))
        out += [block(0.12, 0.26, 0.34, "Iron").move(s * (half + 0.34), h, 0.02) for h in (0.86, 1.86)]  # 빗장을 거는 꺾쇠
    if shut:
        out += [beam((-half - 0.5, h, -0.16), (half + 0.5, h, -0.16), 0.22, 0.2, "Oak", (0, 1, 0), 1) for h in (0.9, 1.9)]
    else:
        out += [beam((-half - q, 0.0, 0.62 + 0.1 * k), (-half - q - 0.35, 3.1, 0.16), 0.22, 0.2, "Oak", (0, 0, 1), 1) for k, q in enumerate((0.95, 1.35))]
    return hung(aged(v.refine(join(out), 0.8), 1460 + shut, moss=0.1, far=0.5, dark=0.3), *UNDER).move(0, 0, 0)


def hood():
    """마을의 등에 씌우는 헌 천 덮개. 원점은 불꽃의 자리이고, 끈으로 묶은 밑은 자락이 들쭉날쭉하다."""
    n, rows = 30, ((0.02, 0.47), (0.10, 0.45), (0.19, 0.36), (0.235, 0.20), (0.25, 0.02), (0.235, -0.13), (0.215, -0.19), (0.27, -0.27), (0.33, -0.40))
    p = []
    for k, (r, y) in enumerate(rows):
        for i in range(n):
            a = TAU * i / n
            fold = 1 + (0.03 + 0.13 * (k > 6) + 0.05 * (k > 2)) * math.sin(5 * a + 0.7 * math.sin(2 * a)) + 0.05 * math.sin(11 * a + k)
            p.append((r * fold * math.cos(a), y + (0.05 * math.sin(7 * a) if k == len(rows) - 1 else 0) + 0.012 * math.sin(3 * a + k), r * fold * math.sin(a)))
    faces = [(k * n + i, k * n + (i + 1) % n, (k + 1) * n + (i + 1) % n, (k + 1) * n + i) for k in range(len(rows) - 1) for i in range(n)]
    uv = [(q[0] * 1.3 + q[2], q[1] * 1.6) for q in p]
    # 안쪽 낯은 겹치지 않게 조금 좁혀 따로 세운다.
    out, back = smooth(quads(p, [f[::-1] for f in faces], "Canvas", uv), 50), smooth(quads([(x * 0.96, y, z * 0.96) for x, y, z in p], faces, "Canvas", uv), 50)
    return join([join([out, back]).tint(0.80, 0.72, 0.58), v.hoop(0.235, 0.022).spin(90, "x").move(0, -0.18, 0)])


def window():
    """큰 창의 세 칸. 돌기둥 둘이 칸을 나누고 위에는 둥근 살이 남았다."""
    out = []
    for a, y in LIGHTS:
        m = [framed(flat_path(4), 4, 0, PANE[0], PANE[1], 90)]
        for s in (-1, 1):  # 안으로 벌어진 옆낯
            for h0, h1 in zip((q := g.split(PANE[1] + 0.9, 0.4, 0.7) - 0.1), q[1:]):
                m.append(stone(0.32, h1 - h0 - 0.01, 0.95, 44).move(s * (PANE[0] + 0.12), (h0 + h1) / 2, -0.8))
        m.append(stone(2 * PANE[0] + 0.6, 0.30, 1.4, 90).spin(4, "x").move(0, -0.16, -0.5))
        if a == -90:  # 가운데 칸의 살은 삭아 떨어지고 밑동과 끝만 남았다. 성이 가리지 않고 보인다
            m += [g.rod((x, 0, -0.75), (x + d, h, -0.75), 0.020) for x, d, h in ((-0.56, 0.02, 0.42), (0, -0.05, 0.22), (0.56, 0.01, 0.55))]
            m += [g.rod((x, PANE[1] + 0.9 - h, -0.75), (x, PANE[1] + 0.9, -0.75), 0.020) for x, h in ((-0.56, 0.5), (0.56, 0.35))]
        else:
            m += [g.rod((x, 0, -0.75), (x, PANE[1] + 0.9 - 0.25 * abs(k), -0.75), 0.020) for k, x in ((-1, -0.56), (0, 0), (1, 0.56))]
            m += [g.rod((-PANE[0], h, -0.75), (PANE[0], h, -0.75), 0.022) for h in (0.9, 2.1, 3.3, 4.5)]
        out.append(hung(join(m), a, y))
    for a in (-94.6, -85.4):  # 칸 사이의 벽을 뒤에서 메운다
        out.append(hung(skinned(v.refine(block(0.62, 7.0, 1.1), 0.7), "Rubble").tint(0.7).move(0, 3.3, -0.8), a, 13.6))
    for s, a in ((-1, -99.2), (1, -80.8)):
        out.append(hung(skinned(v.refine(block(0.9, 7.6, 1.1), 0.7), "Rubble").tint(0.7).move(s * (PANE[0] + 0.72), 3.3, -0.85), a, 13.6))
    for a, w in ((-99.2, 3.0), (-90, 3.4), (-80.8, 3.0)):
        out.append(hung(skinned(v.refine(block(w, 0.9, 1.1), 0.7), "Rubble").tint(0.7).move(0, PANE[1] + PANE[0] + 0.62, -0.85), a, 13.6))
        out.append(hung(skinned(v.refine(block(w, 0.9, 1.1), 0.7), "Rubble").tint(0.7).move(0, -0.72, -0.85), a, 13.6))
    return aged(join(out), 920, moss=0.4, far=0.8, rays=12).move(0, -16, 0)


# --- 반짝이 맞춘 것 ---------------------------------------------------------------

def leadwork():
    """`glass.py`의 납줄과 유리를 만드는 연장. 그것이 바꾸는 그림 칸의 차례는 되돌린다."""
    slots = list(v.SLOTS)
    import glass
    v.SLOTS[:] = slots
    glass.BARE = GLOW
    return glass


def pieces(outline, size):
    """테 안에 짜 맞춘 조각."""
    w = leadwork()
    cut = [w.trimmed(p, outline) for p in w.patchwork(outline, size)]
    return [p for p in cut if len(p) > 2 and abs(np.cross(p, np.roll(p, -1, 0)).sum()) > 0.004]


def patch(_):
    """주워 온 조각의 빛깔. 대개 흐린 민유리이고, 더러 옛 채색 창의 것이 섞였다."""
    w = leadwork()
    if g.dice.random() < 0.34:
        return np.array(((0.52, 0.20, 0.22), (0.20, 0.34, 0.58), (0.72, 0.52, 0.24), (0.28, 0.48, 0.34), (0.66, 0.60, 0.42))[g.dice.integers(5)]) * g.dice.uniform(0.8, 1.2)
    grey = np.array((0.62, 0.66, 0.60))
    return (w.tone() * 0.45 + grey * 0.55) * g.dice.uniform(0.75, 1.1)


def mended():
    """큰 창의 오른쪽 칸을 메운 조각 유리. 마당의 깨진 창들에서 주워 맞춰 조각마다 빛깔이 다르다. 원점은 창턱의 가운데이고 z가 안이다."""
    g.dice = np.random.default_rng(3970)
    w, (half, spring) = leadwork(), PANE
    outline = w.arched(half, spring)
    cut = pieces(outline, 0.30)
    # 맞는 조각을 못 찾은 칸. 둘은 널과 헝겊으로 막고 나머지는 뚫린 채다.
    holes = ((-0.45, 1.05), (0.55, 3.55), (0.30, 2.15), (-0.75, 4.35), (0.80, 0.55))
    full = [p for p in cut if all(np.hypot(*(p.mean(0)[:2] - q)) > r for q, r in zip(holes, (0.34, 0.34, 0.17, 0.17, 0.17)))]
    lead = [w.leaded(cut), v.sweep(np.concatenate([outline, outline[:1]])[1:], 0.05, 0.05, "Iron").move(0, 0, -0.025)]
    lead += [g.rod((-half, y, 0.03), (half, y, 0.03), 0.014) for y in (1.5, 3.0, 4.5)]
    # 납땜이 뭉친 자리
    lead += [skinned(block(0.05, 0.05, 0.035), "Iron", 0.5).spin(float(g.dice.uniform(0, 90)), "z").move(*p[0][:2], 0.012) for p in cut[::3]]
    lead += [beam((-0.84 + x, 1.05 + y - t, 0.07 + 0.012 * k), (-0.06 + x, 1.05 + y + t, 0.07 + 0.012 * k), 0.17, 0.03, "Oak", detail=0) for k, (t, x, y) in enumerate(((0.04, 0.02, -0.19), (-0.03, -0.03, 0.0), (0.06, 0.0, 0.18)))]
    lead.append(skinned(v.refine(block(0.74, 0.78, 0.012), 0.2), "Canvas", 1.3).tint(0.62, 0.55, 0.44).spin(-7, "z").move(0.55, 3.55, 0.05))
    # 남의 창에서 잘라 온 조각은 칸에 맞지 않아 이웃 위로 겹친다.
    odd = []
    for x, y in ((-0.62, 2.55), (0.18, 4.55), (0.45, 1.30), (-0.20, 3.35), (-0.35, 0.35), (0.62, 2.75)):
        turn, count = g.dice.uniform(0, TAU), int(g.dice.integers(3, 6))
        odd.append(np.array([(x + g.dice.uniform(0.15, 0.25) * math.cos(turn + TAU * k / count), y + g.dice.uniform(0.15, 0.25) * math.sin(turn + TAU * k / count)) for k in range(count)]))
    lead.append(w.leaded(odd).move(0, 0, 0.022))
    panes = v.refine(join([w.glazed(full, 7, spring + half, patch), w.glazed(odd, 11, spring + half, patch).move(0, 0, 0.022)]), 0.22)
    # 비바람에 전 때. 밑과 테 쪽이 짙다.
    x, y = panes.p[..., 0], panes.p[..., 1]
    grime = 0.5 + 0.9 * g.solid_noise(panes.p, 2.2, 1463) + 0.8 * ease(0.55, 1.1, np.abs(x)) + 0.9 * (1 - ease(0, 1.6, y))
    g.blend(panes, np.clip(grime, 0, 1) * 0.75, (0.34, 0.31, 0.24))
    return aged(v.refine(join(lead), 0.8), 1460, moss=0.0, far=0.3, rays=8, dark=0.2), panes


def teeth():
    """맞추기 전 같은 칸에 남은 이 빠진 유리. 납틀의 가장자리에만 붙어 있다."""
    g.dice = np.random.default_rng(3970)
    w, (half, spring) = leadwork(), PANE
    outline = w.arched(half, spring)
    left = []
    for p in pieces(outline, 0.30):
        edge = [q for q in p if abs(abs(q[0]) - half) < 0.02 or q[1] < 0.02 or q[1] > spring and abs(math.hypot(q[0], q[1] - spring) - half) < 0.03]
        if len(edge) > 1 and g.dice.random() < 0.6:
            a, b = edge[0], edge[-1]
            tip = (a + b) / 2 + (p.mean(0) - (a + b) / 2) * g.dice.uniform(0.6, 1.5)
            left.append(np.array([a, b, tip]) if np.cross(b - a, tip - a) > 0 else np.array([b, a, tip]))
    return w.glazed(left, 9, spring + half, patch)


def gift():
    """반짝의 그릇. 같은 조각 유리를 여덟 모로 모아 납으로 이었다. 원점은 밑이고 나무 그릇과 크기가 같다."""
    w, lead, glass = leadwork(), [], []
    ring = lambda r, y: [np.array((r * math.cos(TAU * k / 8), y, r * math.sin(TAU * k / 8))) for k in range(8)]
    rows = [ring(0.052, 0.006), ring(0.096, 0.045), ring(0.122, 0.104)]
    for low, high in zip(rows, rows[1:]):
        for k in range(8):
            a, b, c, d = low[k], low[(k + 1) % 8], high[(k + 1) % 8], high[k]
            out, tone = np.cross(d - a, b - a), patch(k)
            out /= np.linalg.norm(out)
            p = np.array([(a, c, b), (a, d, c)])
            m = v.Mesh(p, np.broadcast_to(out, p.shape).copy(), np.zeros((2, 3, 2)), GLOW, np.broadcast_to(tone, p.shape).copy())
            glass += [m, v.Mesh(p[:, ::-1] - out * 0.003, -m.n, m.u, m.m, m.c)]
            lead += [g.rod(a, d, 0.0035), g.rod(d, c, 0.0035)]
    lead += [g.rod(a, b, 0.004) for a, b in zip(rows[0], rows[0][1:] + rows[0][:1])]
    lead.append(lathed([(0.0, 0.0), (0.0, 0.052), (0.008, 0.052), (0.008, 0.0)], "Iron", 8))
    return join(lead).tint(*w.LEAD), join(glass)


def tread():
    """먼지에 찍힌 돌발 자국. 금을 따라 네 덩이로 갈라진 발바닥이며 +z가 앞이다. 서로 겹치지 않아 비치는 빛깔로 칠할 수 있다."""
    dice, out = np.random.default_rng(1480), []
    for block in (
        [(-0.17, -0.46), (0.02, -0.50), (0.18, -0.43), (0.21, -0.20), (0.24, 0.02), (0.02, 0.07), (-0.24, 0.00), (-0.20, -0.22)],
        [(-0.26, 0.04), (-0.10, 0.08), (-0.12, 0.26), (-0.13, 0.40), (-0.25, 0.36), (-0.31, 0.20)],
        [(-0.07, 0.09), (0.02, 0.11), (0.10, 0.09), (0.11, 0.30), (0.10, 0.47), (-0.02, 0.50), (-0.09, 0.43), (-0.08, 0.26)],
        [(0.14, 0.08), (0.26, 0.05), (0.32, 0.20), (0.27, 0.35), (0.16, 0.41), (0.15, 0.26)],
    ):
        # 모서리가 으스러져 테가 반듯하지 않다.
        edge = [np.array(a) + (np.array(b) - a) * t + dice.normal(0, 0.007, 2) for a, b in zip(block, block[1:] + block[:1]) for t in np.arange(0, 1, 0.2)]
        middle = np.mean(edge, 0)
        flat = lambda q: (q[0], 0.0, q[1])
        out += [[flat(middle), flat(b), flat(a)] for a, b in zip(edge, edge[1:] + edge[:1])]
    p = np.array(out)
    return v.Mesh(p, np.broadcast_to((0.0, 1.0, 0.0), p.shape).copy(), np.zeros((len(p), 3, 2)), GLOW, np.ones_like(p))


# --- 바닥 ------------------------------------------------------------------------

ROAD = np.array([(-14.5, 0.5), (-11, 0.7), (-8.8, 2.2), (-7.4, 5.0), (-6.7, 8.2), (-5.7, 9.9)])


def floor():
    """둥근 조약돌 바닥. 가운데의 물빠짐 돌에서 고리로 퍼지고, 다니는 길은 닳아 번들거리며 구석에는 흙과 이끼가 앉았다."""
    out, r = [], 0.95
    keep = lambda p: 0.75 + 0.9 * g.solid_noise(p * (1, 0, 1), 0.35, 930) + 0.3 * g.solid_noise(p, 1.3, 931)
    while r < WALL + 0.1:
        w = loft.dice.uniform(0.30, 0.52)
        mid, long = r + w / 2, TAU * (r + w / 2)
        path = np.array([(0.0, 0.0), (long, 0.0)]), np.array([(0.0, 1.0), (0.0, 1.0)])
        m = loft.clad(path, r, lambda s, top=r + w: top, None, (), (w + 0.01, w + 0.02), (0.32, 0.78), (0.0, 0.05))
        r += w
        m.p[..., 1] = np.clip(m.p[..., 1], 0.3, WALL + 0.3)
        q = m.p[..., 0] / mid
        s, c = np.sin(q), np.cos(q)
        p = np.stack([m.p[..., 1] * c, m.p[..., 2], m.p[..., 1] * s], -1)
        n = np.stack([m.n[..., 1] * c - m.n[..., 0] * s, m.n[..., 2], m.n[..., 1] * s + m.n[..., 0] * c], -1)
        m = v.Mesh(p, n, m.u, m.m, m.c)
        if (np.cross(m.p[:, 1] - m.p[:, 0], m.p[:, 2] - m.p[:, 0]) * m.n.mean(1)).sum() < 0:
            m = v.Mesh(m.p[:, ::-1], m.n[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1])
        left = keep(m.p.reshape(-1, 30, 3).mean(1)) > 0
        out.append(m[np.repeat(left, 10)])
    # 돌이 빠진 데로 드러난 흙
    n, rows = 96, 22
    rr, qq = np.meshgrid(np.linspace(0, WALL + 0.4, rows + 1), np.arange(n + 1) * TAU / n, indexing="ij")
    y = -0.055 + 0.028 * noise(rr * np.cos(qq) * 0.9 + 9, rr * np.sin(qq) * 0.9 + 9, 932)
    p = np.stack([rr * np.cos(qq), y, rr * np.sin(qq)], -1).reshape(-1, 3)
    k = lambda i, j: i * (n + 1) + j
    m = smooth(quads(p, [(k(i, j), k(i, j + 1), k(i + 1, j + 1), k(i + 1, j)) for i in range(rows) for j in range(n)], "Rubble", p[:, [0, 2]] / 2.2), 60)
    out.append(m.tint(0.42, 0.37, 0.29))
    out.append(join([m for i in range(7) for m in [stone(0.62, 0.2, 0.62, 60).move(0.62, -0.11, 0).spin(i * TAU / 7 * 57.3)]]))
    out.append(join([block(0.9, 0.03, 0.05, "Iron").move(0, 0.0, 0.11 * k) for k in range(-3, 4)]))
    m = join(out)
    d = np.full(m.p.shape[:2], 1e9)
    for a, b in zip(ROAD, ROAD[1:]):
        t = np.clip(((m.p[..., [0, 2]] - a) @ (b - a)) / ((b - a) @ (b - a)), 0, 1)
        d = np.minimum(d, np.linalg.norm(m.p[..., [0, 2]] - a - t[..., None] * (b - a), axis=-1))
    far = np.hypot(m.p[..., 0], m.p[..., 2])
    some, wide = 1.4 * g.solid_noise(m.p, 0.55, 933), 1.5 * g.solid_noise(m.p, 0.16, 934)
    g.blend(m, 0.5 + 0.5 * wide, (0.72, 0.72, 0.70))
    g.blend(m, ease(0.8, 2.6, d + some) * ease(-0.5, 0.6, some + 0.5 * wide + ease(9, 17, far) * 0.9), (0.60, 0.68, 0.40))
    g.blend(m, ease(1.6, 0.3, d + 0.5 * some) * 0.5, (1.25, 1.22, 1.15))
    m.c = np.clip(m.c, 0, 1)
    return m


# --- 계단 ------------------------------------------------------------------------

def rail(r, a0, a1, y0, y1, face, tris=46):
    """낮은 돌난간. 밑돌 위에 덮개돌을 얹고 계단과 함께 기운다. `face`는 겉이 보는 쪽(가운데 1)이다."""
    out, sign = [], 1 if a1 > a0 else -1
    long = math.radians(abs(a1 - a0)) * r
    slope = (y1 - y0) / long * sign
    for h, tall, deep, low, high in ((0.32, 0.66, 0.30, 0.6, 1.15), (0.78, 0.22, 0.44, 0.8, 1.5)):
        cut = g.split(long, low, high)
        for s0, s1 in zip(cut, cut[1:]):
            q = (s0 + s1) / 2
            a = a0 + sign * math.degrees(q / r)
            m = stone(s1 - s0 - 0.012, tall, deep, tris, 0.03, 0.12, 6)
            out.append(bent(m, r, a, y0 + (y1 - y0) * q / long + h, slope))
    return out


def flight(side):
    """땅에서 첫 발코니까지의 돌계단. 밑은 땅까지 찼다."""
    r, half = INNER
    out, rise = [], STOREY / 40
    span = FOOT - WIDE
    for k in range(40):
        a = FOOT - span * (k + 0.5) / 40
        run_ = math.radians(span / 40) * r
        cuts = g.split(2 * half - 0.5, 0.9, 1.7) - half + 0.25
        for z0, z1 in zip(cuts, cuts[1:]):
            m = stone(run_ * (1 + (r - (z0 + z1) / 2 - r) / r) + 0.10, 0.26, z1 - z0 - 0.012, 40, 0.035, 0.10, 6, slot="Mossy" if g.dice.random() < 0.12 else "Hewn")
            m.p[..., 1] -= 0.035 * (1 - np.clip(np.abs(m.p[..., 2] + (z0 + z1) / 2) / 1.1, 0, 1) ** 2) * (m.p[..., 1] > 0)  # 가운데가 닳았다
            m = m.move(0, 0, (z0 + z1) / 2)
            out.append(bent(m, r, side * a, rise * (k + 0.5) - 0.12 + g.dice.uniform(-0.008, 0.008)))
    out += rail(r - half + 0.15, side * FOOT, side * WIDE, 0, STOREY, 1)
    out += rail(r + half - 0.15, side * FOOT, side * WIDE, 0, STOREY, -1)
    for q, inner in ((r - half, True), (r + half, False)):
        a, b = sorted((-side * FOOT, -side * WIDE))
        path = loft.inward(a, b, q) if inner else g.arc(q, a, b)
        total = g.run(path)[-1]
        up = lambda s: STOREY * np.clip(((s / total) if (side > 0) != inner else 1 - s / total), 0, 1)
        # 길의 처음과 끝 가운데 어느 쪽이 높은지는 끝점의 각으로 안다
        first = abs(math.degrees(math.atan2(path[0][0][1], path[0][0][0])))
        up = (lambda s, t=total: STOREY * s / t) if first > 90 else (lambda s, t=total: STOREY * (1 - s / t))
        clad = loft.clad(path, -0.1, lambda s: max(up(s) - 0.02, 0.02), None, (), (0.30, 0.62), (0.45, 1.3), (0.0, 0.07))
        out.append(clad)
        n = 34  # 겉돌 뒤의 속
        s = np.linspace(0, total, n + 1)
        xz = np.stack([np.interp(s, g.run(path), path[0][:, c]) - np.interp(s, g.run(path), path[1][:, c]) * 0.07 for c in (0, 1)], 1)
        p = [(x, y, z) for (x, z), k in zip(xz, s) for y in (-0.3, up(k))]
        out.append(quads(p, [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(n)], "Rubble", [(k / 3, -y / 3) for k in s for y in (0, up(k))]).tint(0.55))
    # 맨 밑의 두 기둥
    for q in (r - half + 0.12, r + half - 0.12):
        for k, (h, w) in enumerate(((0.35, 0.62), (0.98, 0.56), (1.32, 0.74))):
            out.append(hung(stone(w, 0.68 if k < 2 else 0.22, w, 90, 0.04, 0.14, 8), side * (FOOT + 1.2), h, q))
    return join([aged(join(out), 940 + side, moss=0.7, far=0.9, rays=12, streak=0.7), skirt(side, True), skirt(side, False)]).move(0, -4, 0)


def walk(side):
    """첫 발코니에서 둘째 발코니까지 벽에 매단 널계단. 벽에 박은 들보와 비스듬한 버팀목이 받친다."""
    r, half = OUTER
    out, span = [], LANDING - WIDE
    count = 124
    y = lambda a: STOREY + STOREY * (a - WIDE) / span
    for k in range(count):
        a = WIDE + span * (k + 0.5) / count
        w = math.radians(span / count) * r
        for z0, z1 in ((-half + 0.02 - g.dice.uniform(0, 0.10), half + 0.06),):
            m = beam((0, 0, z0), (0, 0, z1), w * 1.0 - 0.012, 0.075, "Dark" if g.dice.random() < 0.45 else "Oak", detail=0).tint(g.dice.uniform(0.6, 1.0)).spin(g.dice.normal(0, 0.5))
            # 바깥쪽은 부챗살로 벌어진다
            m.p[..., 0] *= 1 - m.p[..., 2] / r
            out.append(hung(m, side * a, y(a) - 0.045 + g.dice.uniform(-0.008, 0.008), r))
    for q in (r - half + 0.25, r + half - 0.7):  # 널을 인 세로 들보
        for a in np.arange(WIDE, LANDING - 1, 12):
            p0, p1 = at(q, side * (a - 0.3), y(a) - 0.24), at(q, side * (a + 12.3), y(a + 12) - 0.24)
            mid = at(q, side * (a + 6), y(a + 6) - 0.24)
            out += [beam(p0, mid, 0.18, 0.26, "Oak", detail=1), beam(mid, p1, 0.18, 0.26, "Oak", detail=1)]
    for a in np.arange(WIDE + 6, LANDING, 12):
        h = y(a) - 0.48
        out.append(beam(at(r - half + 0.05, side * a, h), at(WALL + 0.4, side * a, h), 0.24, 0.26, "Oak", detail=1))
        out.append(beam(at(r - half + 0.55, side * a, h - 0.05), at(WALL + 0.1, side * a, h - 2.5), 0.20, 0.20, "Oak", detail=1))
        out.append(hung(stone(0.56, 0.44, 0.9, 60, 0.04, 0.14, 7).move(0, 0, -0.1), side * a, h - 2.7))
    q = r - half + 0.12
    for a in np.arange(WIDE + 1.0, LANDING - 0.5, 6):  # 난간
        out.append(beam(at(q, side * a, y(a) - 0.30), at(q, side * a, y(a) + 0.98), 0.12, 0.12, "Oak", at(1, side * a), 1))
        b = min(a + 6, LANDING - 0.4)
        for h, w in ((0.92, 0.13), (0.48, 0.09)):
            out.append(beam(at(q, side * (a - 0.4), y(a) + h + g.dice.uniform(-0.015, 0.015)), at(q, side * (b + 0.4), y(b) + h + g.dice.uniform(-0.015, 0.015)), w, 0.10, "Oak", detail=1))
    return aged(v.refine(join(out), 0.9), 950 + side, moss=0.35, far=0.7, rays=12, dark=0.3, streak=0.3).move(0, -12, 0)


def rises(n, a):
    """밧줄에 매달렸던 위의 계단의 높이. 0은 둘째에서 셋째 발코니까지 안쪽을, 1은 셋째에서 넷째까지 벽을 따라 돈다."""
    return (2 + n) * STOREY + STOREY * ((a - WIDE) if n else (LANDING - a)) / (LANDING - WIDE)


def climb(side, n=0):
    """위의 널계단 `n`의 `side` 쪽. 아래의 널계단과 엇갈려 돈다. 풀릴 때까지 밧줄에 매달려 있으므로 계단만 짓고, 받치는 것은 `rests`가 짓는다."""
    r, half = (INNER, OUTER)[n]
    out, count = [], 124
    y = lambda a: rises(n, a)
    low, high = (r - half, r + half) if n == 0 else (r - half, WALL - 0.16)
    long = math.radians((LANDING - WIDE) / count) * r
    for k in range(count):
        a = WIDE + (LANDING - WIDE) * (k + 0.5) / count
        m = beam((0, 0, r - high - (g.dice.uniform(0, 0.10) if n == 0 else 0)), (0, 0, half + g.dice.uniform(0, 0.10)), long - 0.012, 0.075, "Dark" if g.dice.random() < 0.45 else "Oak", detail=0).tint(g.dice.uniform(0.6, 1.0)).spin(g.dice.normal(0, 0.5))
        m.p[..., 0] *= 1 - m.p[..., 2] / r
        out.append(hung(m, side * a, y(a) - 0.045 + g.dice.uniform(-0.008, 0.008), r))
    for q in (r - half + 0.25, r + half - 0.25):  # 널을 인 세로 들보
        for a in np.arange(WIDE, LANDING - 1, 6):
            b = min(a + 6.3, LANDING)
            out.append(beam(at(q, side * (a - 0.3), y(a - 0.3) - 0.24), at(q, side * b, y(b) - 0.24), 0.18, 0.26, "Oak", detail=1))
    for a, _ in HUNG[n]:  # 밧줄을 맨 가로대. 안쪽의 쇠고리는 난간 밖으로 나오고, 벽 쪽의 것은 벽과 널 사이에 있다
        out.append(beam(at(low - 0.22, side * a, y(a) - 0.20), at(high + (0.22 if n == 0 else 0), side * a, y(a) - 0.20), 0.18, 0.16, "Oak", detail=1))
        out += [hung(v.hoop(0.10, 0.028), side * a, y(a) - 0.04 + 0.1 * (q > r) * n, q) for q in (low - 0.15, high + 0.15 - 0.27 * n)]
    for q in (r - half + 0.10, r + half - 0.10)[:2 - n]:  # 난간. 벽 쪽에는 없다
        for a in np.arange(WIDE + 0.6, LANDING, 6):
            out.append(beam(at(q, side * a, y(a) - 0.30), at(q, side * a, y(a) + 0.98), 0.12, 0.12, "Oak", at(1, side * a), 1))
            b = min(a + 6, LANDING - 0.4)
            for h, w in ((0.92, 0.13), (0.48, 0.09)):
                out.append(beam(at(q, side * (a - 0.4), y(a) + h + g.dice.uniform(-0.015, 0.015)), at(q, side * (b + 0.2), y(b) + h + g.dice.uniform(-0.015, 0.015)), w, 0.10, "Oak", detail=1))
    return aged(v.refine(join(out), 0.9), 1440 + side + 4 * n, moss=0.35, far=0.7, rays=12, dark=0.3, streak=0.3).move(0, -20 - STOREY * n, 0)


def jibs(side, n):
    """매달렸던 계단 위로 벽에서 뻗은, 도르래를 단 팔."""
    r, out = (INNER, OUTER)[n][0], []
    for a, high in HUNG[n]:
        h = rises(n, a) + LIFT + high
        out.append(beam(at(r - 0.5, side * a, h), at(WALL + 0.4, side * a, h), 0.26, 0.34, "Oak", detail=1))
        out.append(beam(at(r + (2.4, 0.9)[n], side * a, h - 0.1), at(WALL + 0.1, side * a, h - (2.6, 1.7)[n]), 0.22, 0.24, "Oak", detail=1))
        out += [hung(stone(0.62, 0.50, 0.9, 60, 0.04, 0.14, 7).move(0, 0, -0.1), side * a, h - e) for e in (0.42, (2.8, 1.9)[n])]
        out += [hung(block(0.34, 0.42, 0.05, "Iron"), side * a, h - 0.1, r - 0.5), hung(block(0.10, 0.5, 0.10, "Iron"), side * a, h - 0.35, r)]
    return out


def rests(side, hung_=True):
    """셋째 계단이 내려앉는 자리와 매달린 데. `hung_`이 거짓이면 두 층 위의 다섯째 계단의 것이다. 그 계단은 매단 적이 없어 팔이 없다. 낮은 데는 아래 널길에 선 기둥이, 높은 데는 벽에 박은 긴 들보와 버팀목이 받친다. 그 위에는 도르래를 단 팔이 벽에서 뻗는다."""
    r, half = INNER
    out = []
    y = lambda a: rises(0, a)
    under = lambda a: STOREY + STOREY * (a - WIDE) / (LANDING - WIDE)
    for a in np.arange(WIDE + 6, LANDING, 12):
        h = y(a) - 0.50
        inner = at(r - half - 0.05, side * a, h)
        if a > 118:  # 아래 널길의 안쪽 들보에 세운 기둥
            foot = under(a) - 0.55
            out += [beam(at(13.14, side * a, foot), at(13.14, side * a, h + 0.1), 0.20, 0.20, "Oak", at(1, side * a), 1), beam(at(13.10, side * a, max(foot + 0.1, h - 2.4)), at(r - half + 0.7, side * a, h - 0.05), 0.17, 0.18, "Oak", detail=1)]
        if a > 138:
            out.append(beam(inner, at(13.30, side * a, h), 0.24, 0.26, "Oak", detail=1))
            continue
        out.append(beam(inner, at(WALL + 0.4, side * a, h), 0.26, 0.30, "Oak", detail=1))
        out.append(hung(stone(0.56, 0.44, 0.9, 60, 0.04, 0.14, 7).move(0, 0, -0.1), side * a, h - 0.36))
        if a > 118:
            continue
        if side < 0 and 80 < a < 100 and hung_:  # 큰 창 앞에서는 버팀목 대신 위의 벽에서 쇠막대로 당긴다
            out += [g.rod(at(WALL + 0.05, side * a + s, h + 3.7), at(12.95, side * a + s, h + 0.12), 0.028) for s in (-0.5, 0.5)]
            out.append(hung(block(0.62, 0.30, 0.08, "Iron"), side * a, h + 3.7))
        else:
            out.append(beam(at(12.7, side * a, h - 0.05), at(WALL + 0.1, side * a, h - 3.3), 0.22, 0.22, "Oak", detail=1))
            out.append(hung(stone(0.56, 0.44, 0.9, 60, 0.04, 0.14, 7).move(0, 0, -0.1), side * a, h - 3.5))
    out += jibs(side, 0) if hung_ else []
    return aged(v.refine(join(out), 0.9), 1442 + side, moss=0.35, far=0.7, rays=12, dark=0.3, streak=0.3).move(0, -20, 0)


def stays(side):
    """넷째 계단이 내려앉는 벽의 들보와 버팀목. 셋째 계단의 들보와 가까운 데에서는 버팀목이 짧다. 등이 서는 들보는 난간 밖으로 길다."""
    r, half = OUTER
    out = []
    for a in np.arange(WIDE + 6, LANDING, 12):
        h = rises(1, a) - 0.48
        out.append(beam(at(12.55 if a in (48, 96, 144) else r - half - 0.05, side * a, h), at(WALL + 0.4, side * a, h), 0.24, 0.26, "Oak", detail=1))
        room = h - (rises(0, a) - 0.50) if a < 142 else 9
        drop = min(2.5, room - 0.45)
        if drop > 1.0:
            out.append(beam(at(r - half + 0.55, side * a, h - 0.05), at(WALL + 0.1, side * a, h - drop), 0.20, 0.20, "Oak", detail=1))
            out.append(hung(stone(0.56, 0.44, 0.9, 60, 0.04, 0.14, 7).move(0, 0, -0.1), side * a, h - drop - 0.2))
        else:  # 밑의 들보에 세운 기둥
            out.append(beam(at(r, side * a, h - room), at(r, side * a, h), 0.22, 0.22, "Oak", at(1, side * a), 1))
    out += jibs(side, 1)
    return aged(v.refine(join(out), 0.9), 1446 + side, moss=0.35, far=0.7, rays=12, dark=0.3, streak=0.3).move(0, -28, 0)


def clapper():
    """벽에 건 종추. 원점은 기둥에 박은 못이고 아래로 늘어진다. 굵은 삼줄 고리에 꿰어 걸었다."""
    out = [g.rod((0, 0.02, -0.25), (0, 0.06, 0.20), 0.030), v.hoop(0.05, 0.02).move(0, 0.07, 0.20)]
    out += [v.rope([(s * 0.02, 0.05, 0.13), (s * 0.11, -0.18, 0.14), (0, -0.40, 0.14)], 0.018) for s in (-1, 1)]
    out.append(v.hoop(0.085, 0.028).move(0, -0.45, 0.14))
    out.append(lathed([(0.0, 0.0), (0.0, 0.040), (0.10, 0.052), (0.62, 0.062), (0.70, 0.085), (0.78, 0.150), (0.90, 0.175), (1.02, 0.150), (1.09, 0.085), (1.16, 0.060), (1.24, 0.066), (1.25, 0.0)], "Iron", 22).spin(180, "x").move(0, -0.52, 0.14))
    out.append(block(0.16, 0.05, 0.05, "Iron").move(0, -0.52, 0.14))
    return aged(v.refine(join(out), 0.3), 1450, moss=0.0, far=0.3, dark=0.2)


def balcony(rim, gap, deep, ends=(), bars=(SHALLOW, WALL)):
    """발코니 하나. x가 각이 커지는 쪽이고 z가 가운데를 본다. 원점은 우물의 가운데의 바닥 높이다. `gap`은 난간이 없는 각, `deep`은 기둥이 내려간 깊이다."""
    out, r = [], rim
    while r < WALL - 0.05:
        w = min(g.dice.uniform(0.75, 1.15), WALL + 0.05 - r)
        if WALL - r - w < 0.4:
            w = WALL + 0.05 - r
        cut = g.split(math.radians(2 * WIDE) * (r + w / 2), 0.8, 1.6)
        for s0, s1 in zip(cut, cut[1:]):
            a = -WIDE + math.degrees((s0 + s1) / 2 / (r + w / 2))
            m = stone(s1 - s0 - 0.012, 0.24, w - 0.014, 44, 0.028, 0.11, 6, slot="Mossy" if g.dice.random() < 0.15 else "Hewn")
            out.append(bent(m, r + w / 2, a, -0.12 + g.dice.uniform(-0.012, 0.008)))
        r += w
    for a in range(-WIDE, WIDE, 9):  # 바닥돌 밑에 깐 널. 돌 틈으로 아래가 비치지 않는다
        q = np.linspace(a, a + 9, 5)
        p = [at(r, b, -0.20) for r in (rim + 0.05, WALL + 0.05) for b in q]
        out.append(quads(p, [t for i in range(4) for t in ((i, i + 1, i + 6), (i, i + 6, i + 5), (i, i + 6, i + 1), (i, i + 5, i + 6))], "Dark", [(b[0] / 2, b[2] / 2) for b in p]).tint(0.35))
    for a0, a1 in ((-WIDE, WIDE),) if not gap else ((-WIDE, gap[0]), (gap[1], WIDE)):
        out += rail(rim + 0.16, a0, a1, 0, 0, 1, 70)
    if gap:
        for a in gap:
            out.append(hung(stone(0.42, 1.25, 0.46, 110, 0.04, 0.12, 8), a, 0.5, rim + 0.2))
    for s in ends:  # 계단이 닿지 않는 데를 막은 가름대
        for h in (0.42, 0.86):
            out.append(beam(at(bars[0] - 0.1, s * (WIDE - 0.3), h), at(bars[1] + 0.1, s * (WIDE - 0.3), h), 0.14, 0.12, "Oak", detail=1))
        out += [beam(at(q, s * (WIDE - 0.3), -0.3), at(q, s * (WIDE - 0.3), 1.02), 0.15, 0.15, "Oak", at(1, 0), 1) for q in (bars[0], (bars[0] + bars[1]) / 2, bars[1] - 0.2)]
    for a in np.linspace(-WIDE + 1.2, WIDE - 1.2, 7):  # 바닥돌을 인 들보
        out.append(beam(at(rim + 0.05, a, -0.40), at(WALL + 0.3, a, -0.40), 0.28, 0.30, "Oak", detail=1))
    low = PIER[0] - 0.2 if deep else WALL - 0.3
    drop = 5.6 if not deep and rim < SHALLOW else 3.6  # 깊은 발코니의 버팀목은 더 밑에서 뻗는다
    for q in (rim + 0.7, (rim + low) / 2 + 0.4):  # 가로 들보
        for a in range(-WIDE, WIDE, 9):
            out.append(beam(at(q, a - 0.3, -0.68), at(q, a + 9.3, -0.68), 0.28, 0.28, "Oak", detail=1))
    for a in (-PIER[1], PIER[1]) if deep else (-14, 0, 14):  # 안쪽 끝까지 뻗은 버팀목
        foot = at(low - 0.1, a, -3.9 if deep else -drop)
        out.append(beam(foot, at(rim + 0.6, a, -0.75), 0.30, 0.32, "Oak", detail=1))
        out.append(beam(foot + (0, 1.6 + drop - 3.6, 0), at((rim + low) / 2 + 0.3, a, -0.75), 0.24, 0.24, "Oak", detail=1))
        if not deep:
            out.append(hung(stone(0.62, 0.55, 1.0, 70, 0.04, 0.14, 7), a, -drop - 0.25))
            out.append(beam(at(WALL - 0.16, a, 0.1 - drop), at(WALL - 0.16, a, -0.5), 0.26, 0.26, "Oak", at(1, a), 1))
    if deep:
        for a in (-PIER[1], PIER[1]):  # 땅에 선 돌기둥. 네 낯의 귀돌이 엇물린다
            y, k = -deep - 0.1, 0
            while y < -0.95:
                h = min(g.dice.uniform(0.42, 0.70), -0.9 - y)
                for x in (-1, 1):
                    w, d = (1.06, 0.54) if k % 2 else (0.54, 1.06)
                    out.append(hung(stone(w if k % 2 else 0.53, h - 0.012, 0.53 if k % 2 else d, 64, 0.03, 0.13, 7).move(0 if k % 2 else x * 0.265, 0, x * 0.265 if k % 2 else 0), a, y + h / 2, PIER[0]))
                y, k = y + h, k + 1
            out.append(hung(stone(1.45, 0.34, 1.45, 150, 0.04, 0.14, 9), a, -0.98, PIER[0]))
            out.append(hung(stone(1.5, 0.5, 1.5, 150, 0.05, 0.16, 9), a, -deep + 0.2, PIER[0]))
            out.append(beam(at(PIER[0], a, -1.0), at(WALL + 0.3, a, -1.0), 0.32, 0.34, "Oak", detail=1))
    return aged(v.refine(join(out), 1.2), 960 + int(rim * 3) + int(deep), moss=0.45, far=1.0, rays=12, streak=0.5, dark=0.24).move(0, deep / 2, 0)


# --- 덮개 ------------------------------------------------------------------------

LEAF = WALL * 2 / 5


def across(d0, d1, seed, lost=0.03):
    """해를 등진 쪽(+x)으로 d0에서 d1까지 덮은 널. 널은 x를 따라 눕고 가로 들보 셋이 받친다."""
    out, z = [], -WALL
    while z < WALL:
        w = g.dice.uniform(0.34, 0.52)
        far = math.sqrt(max((WALL + 0.35) ** 2 - (abs(z) + w / 2) ** 2, 0))
        x0, x1 = max(d0 + 0.05, -far), min(d1 - 0.05, far)
        if x1 - x0 > 0.35 and g.dice.random() > lost:
            out.append(beam((x0, 0.06, z + w / 2), (x1, 0.06, z + w / 2), w - 0.015, 0.09, "Dark" if g.dice.random() < 0.6 else "Oak", detail=0).tint(g.dice.uniform(0.6, 1.0)))
        z += w
    for x in np.linspace(d0 + 0.6, d1 - 0.8, 3):
        far = math.sqrt(max((WALL + 0.2) ** 2 - x * x, 0))
        for a, b in zip((q := np.linspace(-far, far, 6)), q[1:]):
            out.append(beam((x, -0.10, a - 0.1), (x, -0.10, b + 0.1), 0.22, 0.24, "Oak", detail=1))
    return aged(v.refine(join(out), 2.0), seed, moss=0.3, far=0.6, rays=10, dark=0.35)


def leaf(k=0):
    """`k`째(0부터) 열리는 덮개. 원점은 돌쩌귀의 가운데이고 +x로 뻗는다. 바깥 끝의 쇠고리에 밧줄이 매인다."""
    inner = WALL - LEAF * (k + 1)
    m = across(inner, WALL + 0.4 if k == 0 else inner + LEAF, 970 if k == 0 else 973 + k, 0)
    iron = [block(5.8, 0.03, 0.16, "Iron").move(inner + 3.0, -0.0, z) for z in (-9, -3, 3, 9)] + [v.hoop(0.22, 0.05).move(inner + LEAF - 1.0, -0.36, 0), block(0.10, 0.35, 0.10, "Iron").move(inner + LEAF - 1.0, -0.15, 0)]
    return join([m, *iron]).move(-inner, 0, 0)


def end():
    """다섯째로 열리는 마지막 덮개. 바깥이 둥근 벽이라 안쪽의 들보에 돌쩌귀를 달았다. 원점은 그 가운데이고 -x로 뻗는다."""
    inner = -WALL + LEAF
    iron = [block(long, 0.03, 0.16, "Iron").move(inner - long / 2 - 0.05, 0.0, z) for z, long in ((-8, 3.6), (-3, 5.6), (3, 5.6), (8, 3.6))]
    hoop = [v.hoop(0.22, 0.05).move(-WALL + 1.2, -0.36, 0), block(0.10, 0.35, 0.10, "Iron").move(-WALL + 1.2, -0.15, 0)]
    return join([across(-WALL - 0.02, inner, 971, 0), *iron, *hoop]).move(-inner, 0, 0)


def crown():
    """우물의 테. 칸마다 걸친 겹들보에 덮개의 돌쩌귀와 도르래가 매달렸다. +x가 해의 맞은편이다."""
    rest = []
    for k in range(1, 5):
        x = -WALL + LEAF * k
        far = math.sqrt(WALL ** 2 - x * x) + 0.4
        for a, b in zip((q := np.linspace(-far, far, 7)), q[1:]):
            rest += [beam((x + s * 0.24, -0.52, a - 0.15), (x + s * 0.24, -0.52, b + 0.15), 0.30, 0.52, "Oak", detail=1) for s in (-1, 1)]
        for s in (-1, 1):  # 벽에 박힌 데의 받침돌
            rest.append(stone(1.3, 0.6, 1.2, 60, 0.05, 0.16, 8).move(x, -1.1, s * (far - 0.9)))
    return aged(v.refine(join(rest), 1.4), 976, moss=0.3, far=0.8, rays=10, dark=0.3)


# --- 상과 좌판 -------------------------------------------------------------------

def table():
    """여럿이 앉는 긴 상과 의자 둘. 원점은 상의 발밑 가운데다."""
    out = []
    for z in np.linspace(-0.40, 0.40, 4):
        x = -3.25
        while x < 3.2:
            e = min(x + g.dice.uniform(1.8, 3.4), 3.25)
            e = 3.25 if 3.25 - e < 0.7 else e
            out.append(beam((x + 0.004, 0.745, z), (e - 0.004, 0.745, z), 0.196, 0.07, "Oak" if g.dice.random() < 0.7 else "Dark", detail=1).tint(g.dice.uniform(0.75, 1)))
            x = e
    for x in (-2.7, -0.9, 0.9, 2.7):
        for s in (-1, 1):
            out.append(beam((x, 0, s * 0.42), (x, 0.70, s * 0.20), 0.12, 0.11, "Oak", (1, 0, 0), 1))
        out += [beam((x, 0.66, -0.45), (x, 0.66, 0.45), 0.12, 0.10, "Oak", detail=1), beam((x, 0.25, -0.36), (x, 0.25, 0.36), 0.09, 0.08, "Oak", detail=0)]
    out.append(beam((-2.7, 0.27, 0), (2.7, 0.27, 0), 0.10, 0.08, "Oak", detail=1))
    for s in (-1, 1):
        z = s * 1.05
        out += [beam((-3.2, 0.425, z + d), (3.2, 0.425, z + d + g.dice.uniform(-0.01, 0.01)), 0.17, 0.07, "Oak", detail=2) for d in (-0.09, 0.09)]
        for x in (-2.6, 0, 2.6):
            out += [beam((x + q * 0.12, 0, z + 0.02 * q), (x, 0.40, z), 0.11, 0.24, "Oak", (0, 0, 1), 1) for q in (-1, 1)]
    out += [m.move(1.05, 0.78, 0.12) for m in (lathed([(0, 0), (0, 0.10), (0.05, 0.13), (0.22, 0.12), (0.27, 0.08), (0.30, 0.09)], "Dark"),)]
    out += [skinned(v.refine(block(0.30, 0.13, 0.17), 0.05), "Hewn").tint(0.9, 0.68, 0.42).spin(20).move(0.55, 0.85, -0.02), beam((0.15, 0.80, 0.16), (0.42, 0.80, 0.22), 0.03, 0.012, "Iron")]
    return aged(v.refine(join(out), 0.5), 980, moss=0.0, far=0.4, dark=0.35, streak=0.2)


def lathed(profile, slot, sides=20):
    return g.lathe(profile, slot, sides).spin(-90, "x")


def dish():
    """빈 나무 그릇. 원점은 밑이다."""
    return lathed([(0.0, 0.0), (0.0, 0.052), (0.012, 0.060), (0.045, 0.104), (0.100, 0.122), (0.102, 0.112), (0.055, 0.094), (0.028, 0.050), (0.026, 0.0)], "Oak", 24).tint(0.9, 0.82, 0.72)


def soup():
    """그릇에 담긴 국의 낯. 원점은 그릇의 밑이다."""
    def pool(r, y, x=0, z=0, n=24):
        ring = [(x + r * math.cos(TAU * k / n), y, z + r * math.sin(TAU * k / n)) for k in range(n)]
        m = quads([*ring, (x, y + r * 0.05, z)], [(n, (k + 1) % n, k) for k in range(n)])
        m.m[:] = GLOW
        return m
    bits = ((0.03, 0.045, 0.020, 7, (0.19, 0.095, 0.04)), (-0.05, 0.01, 0.024, 5, (0.20, 0.155, 0.095)), (0.015, -0.05, 0.016, 6, (0.07, 0.10, 0.03)), (0.066, -0.012, 0.017, 7, (0.17, 0.085, 0.04)), (-0.03, -0.055, 0.013, 5, (0.20, 0.155, 0.095)), (-0.055, 0.055, 0.012, 6, (0.07, 0.10, 0.03)))
    return join([pool(0.105, 0.081).tint(0.115, 0.078, 0.042)] + [pool(q, 0.087, x, z, n).tint(*c) for x, z, q, n, c in bits])


def bowl(full=False):
    """나무 그릇. 원점은 밑이다. 먹은 그릇에는 숟가락이 걸쳐 있고, 손대지 않은 그릇(`full`)에는 국이 가득하고 숟가락이 옆에 놓였다."""
    if full:
        return join([dish(), soup(), beam((0.155, 0.012, -0.10), (0.150, 0.012, 0.05), 0.016, 0.010, "Dark"), lathed([(0.004, 0.0), (0.004, 0.018), (0.014, 0.026), (0.016, 0.022), (0.009, 0.0)], "Dark", 12).move(0.149, 0, 0.065)])
    return join([dish(), beam((0.02, 0.036, 0.0), (0.150, 0.128, 0.03), 0.018, 0.012, "Dark")])


def scoop(r, long, thick, slot):
    """숟가락과 국자. 원점은 자루 끝이고 -z로 뻗어 `long`에서 오목한 머리의 가운데에 닿는다. 머리의 아가리는 +y다."""
    n, rows = 14, [(0.0, -0.62), (0.45, -0.55), (0.82, -0.30), (1.0, 0.0), (0.90, 0.0), (0.72, -0.26), (0.38, -0.45), (0.0, -0.50)]
    head = lathed([(y * r, max(q, 0.01) * r) for q, y in rows], slot, n).move(0, 0, -long)
    neck = [(0, 0, 0), (0, 0.004, -0.5 * long), (0, 0.0, -(long - 0.95 * r))]
    return join([head] + [beam(a, b, thick * (1 - 0.15 * k), thick * 0.7, slot) for k, (a, b) in enumerate(zip(neck, neck[1:]))])


def stall():
    """서기의 좌판. 원점은 판의 발밑 가운데이고 z가 손님 쪽이다. 장부와 저울이 놓이고, 뒤의 기둥에 살림 상자가 쌓였다."""
    out = []
    for x in (-1.2, 1.2):
        out += [beam((x, 0, z), (x, 0.92, z), 0.11, 0.11, "Oak", (1, 0, 0), 1) for z in (-0.32, 0.32)]
        out += [beam((x, 0.25, -0.32), (x, 0.25, 0.32), 0.08, 0.08, "Oak", detail=0)]
    out += [beam((-1.4, 0.96, z), (1.4, 0.96 + g.dice.uniform(-0.004, 0.004), z), 0.192, 0.06, "Oak" if k % 3 else "Dark", detail=2) for k, z in enumerate(np.linspace(-0.40, 0.40, 5))]
    out += [beam((-1.28, y, 0.36), (1.28, y, 0.36), 0.05, 0.26, "Dark", (0, 1, 0), 1) for y in (0.36, 0.66)]
    for x in (-1.55, 1.55):  # 처마를 인 기둥
        out.append(beam((x, 0, -0.62), (x, 2.75, -0.62), 0.13, 0.13, "Oak", (1, 0, 0), 2))
        out.append(beam((x, 0, 0.55), (x, 2.35, 0.55), 0.12, 0.12, "Oak", (1, 0, 0), 2))
        out.append(beam((x, 2.85, -0.95), (x, 2.28, 0.95), 0.12, 0.13, "Oak", detail=1))
    out += [beam((-1.8, y, z), (1.8, y, z), 0.12, 0.12, "Oak", detail=1) for y, z in ((2.72, -0.62), (2.36, 0.55))]
    tilt = math.degrees(math.atan2(0.57, 1.9))
    for k, x in enumerate(np.arange(-1.9, 1.9, 0.31)):  # 너와
        for z in (-0.48, 0.42):
            if k == 9 and z > 0:
                continue
            out.append(beam((x + 0.15, 0, z - 0.52), (x + 0.15 + g.dice.normal(0, 0.012), 0, z + 0.52), 0.30, 0.035, "Dark", detail=0).tint(g.dice.uniform(0.6, 1)).move(0, 0.03 * (z < 0) + g.dice.uniform(0, 0.01), 0).spin(tilt, "x").move(0, 2.66, 0))
    # 장부. 펼친 두 쪽과 가죽 등
    page = lambda s: [quads([(s * 0.01, 0.045, -0.17), (s * 0.13, 0.055, -0.17), (s * 0.26, 0.03, -0.17), (s * 0.01, 0.045, 0.17), (s * 0.13, 0.055, 0.17), (s * 0.26, 0.03, 0.17)], [(0, 3, 4, 1), (1, 4, 5, 2)] if s > 0 else [(1, 4, 3, 0), (2, 5, 4, 1)], "Hewn", [(0.1, 0.1), (0.15, 0.1), (0.2, 0.1), (0.1, 0.2), (0.15, 0.2), (0.2, 0.2)])]
    book = join([m.tint(1.0, 0.92, 0.74) for s in (-1, 1) for m in page(s)] + [block(0.56, 0.022, 0.38, "Dark").tint(0.45, 0.3, 0.2).move(0, 0.011, 0)] + [skinned(block(0.25, 0.018, 0.33), "Hewn").tint(0.8, 0.72, 0.56).move(s * 0.13, 0.030, 0) for s in (-1, 1)])
    out.append(book.spin(188).move(-0.25, 0.99, -0.08))
    # 묵은 장부는 물건을 놓을 자리를 내주고 뒤의 상자에 얹었다
    out += [block(0.34, 0.05 + 0.02 * (k % 2), 0.25, "Dark").tint(*c).spin(6 * k).move(-0.95, 0.92 + 0.062 * k, -0.98) for k, c in enumerate(((0.35, 0.22, 0.15), (0.22, 0.27, 0.22), (0.40, 0.30, 0.17)))]
    # 저울
    out += [lathed([(0, 0), (0, 0.10), (0.02, 0.10), (0.03, 0.02), (0.42, 0.014), (0.44, 0.0)], "Iron", 12).move(0.95, 0.99, 0.02), g.rod((0.70, 1.40, 0.02), (1.20, 1.43, 0.02), 0.009)]
    for x, y in ((0.70, 1.40), (1.20, 1.43)):
        out += [g.rod((x, y, 0.02), (x + q, y - 0.24, 0.02 + z), 0.003) for q, z in ((0.07, 0.0), (-0.04, 0.06), (-0.04, -0.06))]
        out.append(lathed([(0, 0), (0, 0.05), (0.02, 0.085), (0.024, 0.08), (0.006, 0.0)], "Iron", 14).move(x, y - 0.255, 0.02))
    # 뒤에 쌓인 상자
    for x, y, z, w, h in ((-1.0, 0, -0.95, 0.8, 0.5), (-0.95, 0.5, -0.98, 0.6, 0.38), (1.1, 0, -0.95, 0.7, 0.6)):
        out += [beam((x - w / 2, y + h * q, z + s * 0.26), (x + w / 2, y + h * q, z + s * 0.26), 0.03, h / 3 - 0.006, "Dark", (0, 1, 0), 0) for q in (1 / 6, 0.5, 5 / 6) for s in (-1, 1)]
        out += [block(0.03, h, 0.5, "Dark").move(x + s * w / 2, y + h / 2, z) for s in (-1, 1)] + [block(w, 0.03, 0.54, "Oak").move(x, y + h, z)]
    return aged(v.refine(join(out), 0.6), 985, moss=0.12, far=0.5, dark=0.35, streak=0.25)


# --- 살림 ------------------------------------------------------------------------

# 벽 뒤의 방들이 안마당으로 내민 나무 방(각, 바닥, 폭)과, 덧문을 단 불 켜진 창(`BLIND`의 것)과, 처마 밑의 말림 회랑(각, 바닥)
ORIELS = ((37, 15.6, 3.6), (-46, 16.6, 3.0), (128, 21.4, 3.4), (-124, 20.2, 3.8), (106, 39.2, 3.2), (-104, 39.4, 3.6))
WARM = ((75, 21), (112, 20.2), (-130, 25), (28, 4.5), (-28, 4.5), (152, 4.5), (-150, 5), (-35, 34))
LOFTS = ((66, 35.8), (-66, 35.8), (147.5, 20.4), (-147.5, 20.4))
PIPES = (60, -64, 118, -112, 163)  # 덮개에 떨어진 빗물을 땅의 물통까지 내리는 홈통
# 회를 바른 데: 각의 처음과 끝, 높이의 처음과 끝. 사람이 자고 일하는 데의 벽은 습기를 막느라 발랐다. 맨 위의 것은 첫 도편수 때 바르고 다시 손대지 않았다
COATS = ((18, 126, -0.5, 6.4), (-126, -18, -0.5, 5.6), (124, 174, -0.5, 7.0), (186, 236, -0.5, 6.6), (-19, 19, -0.5, 7.4), (-24, 22, 7.8, 14.6), (24, 62, 10.5, 15.5), (-72, -26, 11.0, 16.0), (160, 210, 15.0, 22.0), (50, 98, 16.5, 26.0), (98, 150, 17.5, 23.0), (100, 130, 24.0, 31.5), (-148, -110, 17.5, 30.0), (-68, -24, 21.5, 26.5), (-40, 40, 23.4, 30.0), (138, 222, 31.4, 37.5),
         (-27, 21, 15.6, 22.6), (44, 128, 33.0, 38.5), (-150, -58, 31.5, 37.0), (-52, 30, 33.0, 38.0), (30, 118, 40.5, 46.0), (128, 206, 39.5, 45.5), (-140, -66, 39.5, 46.0), (-60, 18, 41.0, 46.5))


def coat():
    """돌벽에 바른 헌 회. 가장자리는 벽 속으로 잦아들어 돌이 고르지 않게 드러난다."""
    da, dy = 1.0, 0.32
    a, y = np.meshgrid(np.arange(0, 360 + da / 2, da), np.arange(-0.3, 47, dy), indexing="ij")
    off = lambda q: (a - q + 180) % 360 - 180
    p = at(WALL, a, y)
    f = np.full(a.shape, -9.0)
    for a0, a1, y0, y1 in COATS + tuple((q - 9.5, q + 9.5, h - 1.6, h + 4.4) for q, h, _ in ORIELS):
        edge = (a1 - a0) / 2 - np.abs(off((a0 + a1) / 2))
        f = np.maximum(f, np.minimum(edge * WALL / 57.3, np.minimum(y - y0, y1 - y)))
    f = np.minimum(f, 1.4) + 1.5 * g.solid_noise(p, 0.42, 990) + 0.7 * g.solid_noise(p, 1.3, 991) + 0.05
    hole = lambda q, h, half, high: np.maximum(np.abs(off(q)) * WALL / 57.3 - half, np.maximum(h - y, y - h - high))
    for q, h, half, spring in DOORS:
        f = np.minimum(f, 3 * (hole(q, h - 0.3, half + 0.45, spring + half + 0.9) - 0.15))
    for q, h in BLIND:
        f = np.minimum(f, 3 * (hole(q, h - 0.3, 1.0, 3.0) - 0.15))
    f = np.minimum(f, 3 * (hole(-90, 12.6, 5.2, 8.4) - 0.15))
    k = ease(0.0, 0.45, f)
    r = WALL + 0.10 - 0.24 * k - 0.025 * g.solid_noise(p, 0.9, 992)
    p = at(1, a, 0) * r[..., None]
    p[..., 1] = y
    return limed(p, a, f, WALL).move(0, -24, 0)


def skirt(side, inner):
    """돌계단의 옆에 바른 회. 마당을 보는 벽이라 함께 발랐다. 디딤돌 밑까지만 오른다."""
    a, y = np.meshgrid(np.linspace(WIDE - 1, FOOT + 1, 90), np.arange(-0.3, STOREY, 0.32), indexing="ij")
    way, r = (-1, INNER[0] - INNER[1]) if inner else (1, INNER[0] + INNER[1])
    up = STOREY * (FOOT - a) / (FOOT - WIDE)
    p = at(r, side * a, y)
    f = np.minimum(np.minimum((a - WIDE + 1) * r / 57.3, y + 0.9), up - y - 0.1)
    f = np.minimum(f, 1.2) + 1.3 * g.solid_noise(p, 0.42, 981) + 0.6 * g.solid_noise(p, 1.3, 982) + 0.05
    f = np.minimum(f, 3 * (up - y - 0.25))
    p = at(1, side * a, 0) * (r + way * (0.24 * ease(0.0, 0.45, f) - 0.10))[..., None]
    p[..., 1] = y
    return limed(p, side * a, f, r, inner)


def limed(p, a, f, r, inward=True):
    """각 `a`와 높이로 짠 그물 `p`에서 `f`가 0보다 큰 데에 바른 헌 회. 얼룩과 물때와 밑의 이끼가 들었다."""
    y = p[..., 1]
    n, m_ = a.shape
    k = lambda i, j: i * m_ + j
    show = np.maximum.reduce([f[:-1, :-1], f[1:, :-1], f[:-1, 1:], f[1:, 1:]]) > -0.05
    uv = np.stack([a * r / 57.3 / 5.2 + 0.06 * noise(a * 0.11, y * 0.35 + 9, 997), -y / 5.2 + 0.06 * noise(a * 0.11 + 7, y * 0.35, 998)], -1).reshape(-1, 2)
    m = smooth(quads(p.reshape(-1, 3), [(k(i, j), k(i + 1, j), k(i + 1, j + 1), k(i, j + 1)) for i, j in zip(*np.nonzero(show))], "Plaster", uv), 80)
    if ((m.n[:, 0] * m.p[:, 0] * (1, 0, 1)).sum() > 0) == inward:  # 겉이 가운데를 보거나 등진다
        m = v.Mesh(m.p[:, ::-1], -m.n[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1])
    h = m.p[..., 1]
    wide, some = g.solid_noise(m.p, 0.12, 993), g.solid_noise(m.p, 0.5, 994)
    g.blend(m, 0.5 + 1.2 * wide, (0.96, 0.86, 0.70))
    run = g.solid_noise(m.p * (1, 0.06, 1), 1.0, 995) + 0.6 * g.solid_noise(m.p * (1, 0.05, 1), 2.6, 996)
    g.blend(m, ease(0.15, 0.8, run) * 0.6, (0.58, 0.54, 0.46))
    q = np.degrees(np.arctan2(m.p[..., 2], m.p[..., 0]))
    for a_ in PIPES:  # 새는 이음새 밑의 물때
        d = np.abs((q - a_ + 180) % 360 - 180) * WALL / 57.3
        g.blend(m, ease(1.1, 0.1, d + 0.5 * some) * 0.8, (0.42, 0.46, 0.33))
    g.blend(m, ease(1.6, 0.0, h + 1.3 * some) * 0.8, (0.52, 0.58, 0.36))
    m.c = np.clip(m.c, 0, 1)
    return m


def sheet(x0, x1, y0, y1, tone=(1, 1, 1), z=0.0, size=0.7):
    """z를 보는 회벽 한 칸."""
    m = v.refine(quads([(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)], [(0, 1, 2, 3)], "Plaster", [(x / 2.6 + y0, -y / 2.6) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]), size)
    return m.tint(*tone)


def shutter(w, h, x, y, z, lean):
    """돌쩌귀에서 `lean`도 열린 널 덧문. 돌쩌귀가 x에 있고 부호가 여는 쪽이다."""
    s = 1 if lean > 0 else -1
    m = [beam((s * (k + 0.5) * w / 3, 0, 0), (s * (k + 0.5) * w / 3, h, 0), w / 3 - 0.012, 0.045, "Dark" if k % 2 else "Oak", (0, 0, 1), 0).tint(g.dice.uniform(0.7, 1)) for k in range(3)]
    m += [block(w - 0.06, 0.09, 0.03, "Oak").move(s * w / 2, q * h, 0.035) for q in (0.2, 0.8)]
    return join(m).spin(-lean).move(x, y, z)


GLASS = []  # 불 켜진 창유리. `panes`가 모은다


def lit(x, y, w, h, z, put):
    """불 켜진 창 하나: 유리와 그 앞의 창살과 테. 유리는 따로 모아 밝게 그린다."""
    q = [(x - w / 2, y, z), (x + w / 2, y, z), (x + w / 2, y + h, z), (x - w / 2, y + h, z)]
    pane = v.refine(quads(q, [(0, 1, 2, 3)], "Plaster", [(0, 1), (1, 1), (1, 0), (0, 0)]), 0.3)
    pane.m[:] = GLOW
    # 등이 방 안쪽 아래에 있어 위와 가장자리가 어둡고, 그을음이 앉았다
    dx, dy = (pane.p[..., 0] - x) / w, (pane.p[..., 1] - y) / h
    k = np.exp(-((dx * 1.5) ** 2 + (dy - 0.32) ** 2 * 2.2))
    pane.c = np.stack([k, k * (0.60 + 0.18 * k), k * (0.24 + 0.22 * k)], -1)
    GLASS.append(put(pane))
    out = [block(0.035, h, 0.04, "Dark").move(x + d * w, y + h / 2, z + 0.03) for d in (-1 / 6, 1 / 6)]
    out += [block(w, 0.03, 0.035, "Dark").move(x, y + d * h, z + 0.03) for d in (0.25, 0.5, 0.75)]
    out += [beam((x + s * (w / 2 + 0.04), y - 0.08, z + 0.05), (x + s * (w / 2 + 0.04), y + h + 0.08, z + 0.05), 0.10, 0.12, "Oak", (0, 0, 1), 0) for s in (-1, 1)]
    out += [beam((x - w / 2 - 0.16, y + d, z + 0.06), (x + w / 2 + 0.16, y + d, z + 0.06), 0.16 if d < 0 else 0.12, 0.10, "Oak", detail=0) for d in (-0.07, h + 0.05)]
    return out


def shingled(x0, x1, y0, z0, y1, z1):
    """너와를 얹은 외쪽지붕. (y0, z0)이 벽 쪽 위, (y1, z1)이 처마다."""
    long = math.hypot(y1 - y0, z1 - z0)
    top = v.refine(quads([(x0, y1, z1), (x1, y1, z1), (x1, y0, z0), (x0, y0, z0)], [(0, 1, 2, 3)], "Slate", [(x0 / 2, long / 2), (x1 / 2, long / 2), (x1 / 2, 0), (x0 / 2, 0)]), 0.8).tint(0.95, 0.90, 0.82)
    out = [top, v.Mesh(top.p[:, ::-1] - (0, 0.07, 0), -top.n[:, ::-1], top.u[:, ::-1], np.full_like(top.m, v.SLOTS.index("Dark")), top.c[:, ::-1] * 0.5)]
    for k, x in enumerate(np.arange(x0 + 0.14, x1, 0.28)):  # 처마 끝에서 들쭉날쭉한 너와의 마구리
        out.append(block(0.26, 0.045, 0.24 + g.dice.uniform(0, 0.10), "Dark").tint(g.dice.uniform(0.6, 1)).spin(math.degrees(math.atan2(y0 - y1, z1 - z0)), "x").move(x, y1 + 0.01, z1))
    out += [beam((x, y0 - 0.12, z0), (x, y1 - 0.10, z1 + 0.04), 0.09, 0.11, "Oak", detail=0) for x in np.linspace(x0 + 0.15, x1 - 0.15, max(3, round((x1 - x0) / 0.8)))]
    return out


def oriel(a, y, w):
    """벽 뒤의 방이 안마당으로 내민 나무 방. 들보와 버팀목이 받치고, 가운데 창에 불이 켜졌다. 원점은 벽면의 바닥이다."""
    d, h, x = 1.10, 2.55, w / 2
    put = lambda m: hung(m, a, y)
    out = [beam((q, -0.13, -0.5), (q, -0.13, d + 0.16), 0.20, 0.22, "Oak", detail=1) for q in np.linspace(-x + 0.12, x - 0.12, 5)]
    for q in (-x + 0.12, 0, x - 0.12):
        out += [beam((q, -1.55, 0.02), (q, -0.22, d - 0.08), 0.17, 0.18, "Oak", detail=1), beam((q, -1.75, 0.10), (q, -0.2, 0.10), 0.18, 0.16, "Oak", (0, 0, 1), 1), stone(0.44, 0.34, 0.62, 60, 0.04, 0.14, 7).move(q, -1.86, 0.08)]
    out += [beam((q, -0.02, 0.0), (q, -0.02, d + 0.02), (2 * x - 0.02) / 9, 0.06, "Dark", detail=0) for q in np.linspace(-x + x / 9, x - x / 9, 9)]
    # 앞의 틀
    posts = (-x + 0.08, -x * 0.36, x * 0.36, x - 0.08)
    out += [beam((q, 0, d), (q, h, d), 0.17, 0.16, "Oak", (0, 0, 1), 1) for q in posts]
    out += [beam((-x - 0.05, k, d + 0.01), (x + 0.05, k, d + 0.01), 0.18, 0.18, "Oak", detail=1) for k in (0.06, h - 0.02)]
    out += [beam((p, 0.86, d), (q, 0.86, d), 0.13, 0.12, "Oak", detail=0) for p, q in zip(posts, posts[1:])]
    out += [beam((s * (x - 0.16), 0.95, d), (s * x * 0.42, h - 0.12, d), 0.12, 0.11, "Oak", (0, 0, 1), 0) for s in (-1, 1)]
    tone = np.array((1.0, 0.93, 0.80)) * g.dice.uniform(0.86, 1.0)
    out += [sheet(-x + 0.08, x - 0.08, 0.05, 0.86, tone, d - 0.03)] + [sheet(min(s * x * 0.36, s * (x - 0.08)), max(s * x * 0.36, s * (x - 0.08)), 0.86, h, tone, d - 0.03) for s in (-1, 1)] + [sheet(-x * 0.36, x * 0.36, 2.02, h, tone, d - 0.03)]
    out += lit(0, 0.96, x * 0.72 - 0.18, 1.04, d - 0.05, put)
    out += [shutter(x * 0.36, 1.10, s * (x * 0.36 + 0.02), 0.93, d + 0.10, s * (14 + g.dice.uniform(0, 16))) for s in (-1, 1)]
    for s in (-1, 1):  # 옆
        side = [sheet(-d - 0.05, 0.08, 0, h + 0.55, tone * 0.9), *[beam((-d, k, 0.03), (0.05, k, 0.03), 0.13, 0.12, "Oak", detail=0) for k in (0.06, 0.86, h)], beam((-0.02, 0.9, 0.03), (-d + 0.05, h - 0.1, 0.03), 0.11, 0.10, "Oak", (0, 0, 1), 0)]
        m = join(side)
        out.append((m if s > 0 else v.Mesh((m.p * (-1, 1, 1))[:, ::-1], (m.n * (-1, 1, 1))[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1])).spin(s * 90).move(s * (x - 0.06), 0, 0))
    out += shingled(-x - 0.28, x + 0.28, h + 1.15, -0.05, h + 0.02, d + 0.46)
    return put(aged(join(out), 1000 + int(a) % 97, moss=0.25, far=0.8, rays=12, dark=0.3, streak=0.4))


def loft_(a, y):
    """널을 깐 말림 회랑. 비를 맞지 않는 처마 밑에 그물과 이불을 넌다. 벽을 따라 휜다."""
    w, d, h, out = 7.4, 1.35, 2.35, []
    x = w / 2
    for q in np.linspace(-x + 0.15, x - 0.15, 7):
        out += [beam((q, -0.18, -0.5), (q, -0.18, d + 0.14), 0.18, 0.20, "Oak", detail=1), beam((q, -1.35, 0.04), (q, -0.26, d - 0.15), 0.15, 0.16, "Oak", detail=1)]
    for z in np.linspace(0.12, d - 0.04, 6):
        cut = g.split(w, 1.1, 1.9) - x
        out += [beam((p + 0.005, -0.05, z), (q - 0.005, -0.05, z), 0.235, 0.06, "Dark" if g.dice.random() < 0.5 else "Oak", detail=0).tint(g.dice.uniform(0.6, 1)) for p, q in zip(cut, cut[1:])]
    grid = np.linspace(-x + 0.10, x - 0.10, 5)
    out += [beam((q, -0.3, d), (q, h, d), 0.14, 0.14, "Oak", (0, 0, 1), 1) for q in grid]
    for p, q in zip(grid, grid[1:]):
        out += [beam((p, k, d), (q, k, d), 0.11, 0.09, "Oak", detail=0) for k in (0.50, 0.98)] + [beam((p - 0.05, h, d), (q + 0.05, h, d), 0.15, 0.16, "Oak", detail=0)]
        out += [beam((e, h - 0.55, d), (e + s * 0.5, h - 0.05, d), 0.10, 0.10, "Oak", (0, 0, 1), 0) for e, s in ((p, 1), (q, -1))]
    for p, q, z, long, c in ((-3.2, -2.1, d, 0.85, (0.62, 0.70, 0.86)), (-1.5, -0.2, d, 0.75, (1.0, 0.94, 0.80)), (2.1, 3.3, d, 0.95, (0.88, 0.70, 0.46))):  # 난간에 걸친 이불
        out += drape(p, q, 1.04, z, long, c)
    cut = np.linspace(-x - 0.2, x + 0.2, 6)
    for p, q in zip(cut, cut[1:]):
        out += shingled(p, q, h + 1.0, -0.05, h + 0.04, d + 0.42)
    m = v.refine(join(out), 0.9)
    return bent(aged(m, 1100 + int(a) % 97, moss=0.2, far=0.8, rays=12, dark=0.3, streak=0.3), WALL, a, y)


def cloth(p, uv, color, seed):
    """점의 격자 `p`(가로, 세로, 3)로 짠 두 겹의 천."""
    nx, ny = p.shape[0] - 1, p.shape[1] - 1
    k = lambda i, j: i * (ny + 1) + j
    m = smooth(quads(p.reshape(-1, 3), [(k(i, j), k(i, j + 1), k(i + 1, j + 1), k(i + 1, j)) for i in range(nx) for j in range(ny)], "Canvas", uv.reshape(-1, 2)), 85).tint(*color)
    g.blend(m, 0.5 + noise(m.p[..., 0] * 3 + 5, m.p[..., 1] * 1.3 + 5, seed), (0.72, 0.70, 0.66))
    return [m, v.Mesh(m.p[:, ::-1] - m.n[:, ::-1] * 0.008, -m.n[:, ::-1], m.u[:, ::-1], m.m, m.c[:, ::-1])]


def drape(x0, x1, y, z, long, color):
    """가로대에 걸쳐 앞뒤로 늘어진 이불."""
    s, q = np.meshgrid(np.linspace(0, 1, 12), np.linspace(-0.4, long, 14), indexing="ij")
    seed = int(g.dice.integers(1 << 20))
    x = x0 + (x1 - x0) * s + 0.02 * noise(s * 3, q * 2 + 5, seed)
    fold = 0.035 * np.sin(s * 17 + 2 * noise(s * 2, q + 3, seed + 1)) * ease(0.05, 0.6, np.abs(q))
    front = np.where(q > 0, 1, -1) * 0.075 * ease(0, 0.10, np.abs(q))
    down = -np.maximum(np.abs(q) - 0.05, 0) + 0.03 * (np.abs(q) < 0.05)
    return cloth(np.stack([x, y + down, z + front + fold], -1), np.stack([s, q], -1), color, seed)


def pipe(a):
    """덮개의 빗물을 받아 땅의 통까지 내리는 홈통. 이음새마다 쇠띠가 벽을 문다."""
    out, y = [], CROWN - 1.2
    out.append(beam((0, y + 0.5, -0.1), (0, y + 0.1, 0.30), 0.34, 0.30, "Oak", detail=0))
    while y > 1.35:
        z = max(y - g.dice.uniform(2.6, 3.4), 1.3)
        z = 1.3 if z < 2.4 else z
        out += [g.rod((g.dice.normal(0, 0.012), z, 0.20), (0, y, 0.20), 0.075).tint(g.dice.uniform(0.8, 1)), g.rod((0, y - 0.10, 0.20), (0, y + 0.02, 0.20), 0.10), block(0.34, 0.06, 0.03, "Iron").move(0, y - 0.2, 0.10)]
        y = z
    out.append(g.rod((0, 1.36, 0.18), (0, 1.12, 0.52), 0.075))
    return hung(aged(v.refine(join(out), 1.0), 1200 + a % 97, moss=0.2, far=0.4, rays=8), a, 0)


def life(middle):
    """벽의 한 쪽에 붙은 살림. 벽과 같은 쪽을 나누어 보이지 않으면 함께 그리지 않는다."""
    near = lambda a: -45 <= (a - middle + 180) % 360 - 180 < 45
    out = [oriel(a, y, w) for a, y, w in ORIELS if near(a)] + [loft_(a, y) for a, y in LOFTS if near(a)] + [pipe(a) for a in PIPES if near(a)]
    for a, y in WARM:
        if near(a):
            put = lambda m, a=a, y=y: hung(m, a, y)
            m = lit(0, 0.05, 0.98, 1.72, -0.16, put) + [shutter(0.52, 1.75, s * 0.60, 0.02, 0.14, s * 24) for s in (-1, 1)]
            m += [beam((-0.75, -0.02, 0.22), (0.75, -0.02, 0.22), 0.34, 0.07, "Oak", detail=0)] + shingled(-0.95, 0.95, 2.75, -0.05, 2.32, 0.62)
            m += [beam((s * 0.72, 1.85, 0.05), (s * 0.72, 2.30, 0.50), 0.08, 0.09, "Oak", detail=0) for s in (-1, 1)]
            out.append(hung(aged(join(m), 1250, moss=0.2, far=0.5, rays=8), a, y))
    return join(out).move(0, -24, 0)


def panes():
    if not GLASS:
        [life(90 * n) for n in range(4)]
    return join(GLASS).move(0, -24, 0)


def shirt(t):
    """저고리의 반폭. t는 어깨에서 밑단까지 0~1이다."""
    return np.where(t < 0.30, 0.50 - 0.25 * t, 0.25 + 0.05 * t)


def wash(kind):
    """버팀목 사이의 빨랫줄 하나. 줄의 가운데가 원점이고 x로 4.4 m다. 옷은 작업복이고 이불은 침상에서 걷은 것이다."""
    q = np.linspace(-2.2, 2.2, 13)
    sag = lambda x: -0.16 * (1 - (x / 2.2) ** 2)
    out = [v.rope(np.stack([q, sag(q), 0 * q], 1), 0.013)]
    linen, blue, ochre, moss, brown = (1.0, 0.95, 0.83), (0.52, 0.62, 0.82), (0.96, 0.74, 0.44), (0.62, 0.70, 0.46), (0.66, 0.50, 0.38)
    wears = (("coat", -1.65, blue), ("legs", -0.80, brown), ("coat", 0.10, linen), ("rag", 0.80, ochre), ("coat", 1.55, moss)) if kind == 0 else (("bed", -1.30, linen), ("rag", -0.20, blue), ("rag", 0.25, linen), ("bed", 1.25, ochre))
    for n, (what, x0, color) in enumerate(wears):
        high = {"coat": 0.92, "legs": 0.98, "rag": 0.52, "bed": 1.45}[what]
        seed = 1300 + 10 * kind + n
        def piece(left, right, count=9):
            s, t = np.meshgrid(np.linspace(0, 1, count), np.linspace(0, 1, 13), indexing="ij")
            x = left(t) + (right(t) - left(t)) * s
            fold = 0.045 * np.sin(x * 21 + 2.5 * noise(x * 3 + 9, t * 2 + 5, seed)) * ease(0, 0.7, t) + 0.05 * noise(x * 2 + 5, t * 2 + 9, seed + 1) * t
            hem = 0.05 * noise(x * 4 + 5, t * 0 + 1, seed + 2) * t
            return cloth(np.stack([x0 + x, sag(x0 + x) - high * t + hem, fold], -1), np.stack([x, t * high], -1), color, seed)
        if what == "coat":
            out += piece(lambda t: -shirt(t), lambda t: shirt(t), 13)
        elif what == "legs":
            out += piece(lambda t: -0.24 - 0.03 * t, lambda t: 0.02 - 0.05 * ease(0.2, 1, t), 6) + piece(lambda t: 0.0 + 0.05 * ease(0.2, 1, t), lambda t: 0.24 + 0.03 * t, 6)
        else:
            half = 0.27 if what == "rag" else 0.72
            out += piece(lambda t: 0 * t - half, lambda t: 0 * t + half, 8 if what == "rag" else 15)
        half = {"coat": 0.4, "legs": 0.2, "rag": 0.2, "bed": 0.6}[what]
        out += [block(0.03, 0.10, 0.035, "Oak").move(x0 + s * half, sag(x0 + s * half) + 0.01, 0) for s in (-1, 1)]  # 집게
    return join(out)


def bunk():
    """걸음 계단 밑의 잠자리 셋. 아래위 두 층이고, 반쯤 걷은 돛천이 바람을 막는다. 벽을 따라 휜다. 원점은 벽 밑이다."""
    out, x, d = [], 3.15, 1.02
    grid = (-x, -1.05, 1.05, x)
    for q in grid:
        out += [beam((q, 0, z), (q, 2.62, z), 0.13, 0.13, "Oak", (0, 0, 1), 1) for z in (0.10, d)]
        out += [beam((q, k, 0.08), (q, k, d + 0.02), 0.10, 0.12, "Oak", detail=0) for k in (0.42, 1.52, 2.58)]
    for p, q in zip(grid, grid[1:]):
        for k in (0.42, 1.52, 2.60):
            out += [beam((p, k, z), (q, k, z), 0.07, 0.16, "Oak", detail=0) for z in (0.10, d)]
            out += [beam((p + 0.05, k + 0.02, z), (q - 0.05, k + 0.02, z), 0.16, 0.04, "Dark", detail=0) for z in np.linspace(0.18, d - 0.08, 5)]
        for k in (0.42, 1.52):  # 짚을 넣은 자루와 이불과 베개
            s, t = np.meshgrid(np.linspace(0, 1, 12), np.linspace(0, 1, 8), indexing="ij")
            seed = int(g.dice.integers(1 << 20))
            puff = lambda e: ease(0, 0.12, np.minimum(s, 1 - s)) ** 0.5 * ease(0, 0.2, np.minimum(t, 1 - t)) ** 0.5 * e
            xs, zs = p + 0.12 + (q - p - 0.24) * s, 0.14 + (d - 0.22) * t
            out += cloth(np.stack([xs, k + 0.06 + puff(0.14) + 0.03 * noise(xs * 3 + 5, zs * 4 + 5, seed), zs], -1)[:, ::-1], np.stack([s * 2, t], -1), (0.92, 0.84, 0.66), seed)
            color = ((0.55, 0.64, 0.82), (0.86, 0.68, 0.44), (0.62, 0.68, 0.48), (0.95, 0.90, 0.78))[g.dice.integers(4)]
            wide = 0.62
            out += cloth(np.stack([p + 0.10 + (q - p - 0.2) * wide * s, k + 0.09 + puff(0.17) - 0.34 * ease(0.86, 1, t) + 0.03 * noise(xs * 4 + 9, zs * 4 + 5, seed + 1), 0.12 + (d + 0.03) * t], -1)[:, ::-1], np.stack([s * 1.4, t], -1), color, seed + 3)
            s2, t2 = np.meshgrid(np.linspace(0, 1, 7), np.linspace(0, 1, 7), indexing="ij")
            lump = np.sqrt(np.maximum(1 - (2 * s2 - 1) ** 4, 0) * np.maximum(1 - (2 * t2 - 1) ** 4, 0))
            out += cloth(np.stack([q - 0.52 + 0.38 * s2, k + 0.12 + 0.18 * lump, 0.24 + 0.58 * t2], -1)[:, ::-1], np.stack([s2, t2], -1), (1.0, 0.95, 0.84), seed + 5)
    out += [beam((q, 2.56, d), (q, 2.56, d + 0.26), 0.07, 0.08, "Oak", detail=0) for q in grid]
    out += [g.rod((-x, 2.50, d + 0.22), (x, 2.50, d + 0.22), 0.016)]
    for x0, x1, color in ((-3.1, -2.2, (0.86, 0.80, 0.66)), (-0.95, -0.35, (0.70, 0.72, 0.62)), (1.2, 2.75, (0.86, 0.80, 0.66))):  # 한쪽으로 걷은 돛천
        s, t = np.meshgrid(np.linspace(0, 1, 26), np.linspace(0, 1, 12), indexing="ij")
        tight = 0.055 if x1 - x0 < 1 else 0.035
        out += cloth(np.stack([x0 + (x1 - x0) * s, 2.50 - 2.2 * t, d + 0.23 + tight * np.sin(s * (x1 - x0) * 26 + 1.2 * noise(s * 4 + 5, t * 2 + 5, 1400))], -1), np.stack([s * 1.6, t * 1.4], -1), color, 1401)
    out += [beam((0.55, 0, d + 0.42), (0.55, 1.75, d + 0.06), 0.06, 0.05, "Oak", (0, 0, 1), 0), beam((0.95, 0, d + 0.42), (0.95, 1.75, d + 0.06), 0.06, 0.05, "Oak", (0, 0, 1), 0)] + [beam((0.55, h, d + 0.42 - 0.36 * h / 1.75), (0.95, h, d + 0.42 - 0.36 * h / 1.75), 0.05, 0.04, "Oak", detail=0) for h in (0.35, 0.70, 1.05, 1.40)]  # 사다리
    m = aged(join(out), 1410, moss=0.0, far=0.7, rays=12, dark=0.28, streak=0.1)
    return bent(m, WALL, 0, 0)


def bench():
    """벽에 붙인 연장 시렁과 그 앞의 톱질 모탕. 원점은 벽 밑이고 z가 가운데 쪽이다."""
    out = [beam((-1.9, y, 0.05), (1.9, y, 0.05), 0.16, 0.06, "Oak", (0, 1, 0), 1) for y in (1.05, 1.75)]
    out += [beam((x, 0.9, 0.03), (x, 1.95, 0.03), 0.12, 0.05, "Dark", (0, 0, 1), 0) for x in (-1.6, 0, 1.6)]
    out += [g.rod((x, y, 0.06), (x, y + 0.04, 0.17), 0.012) for y in (1.05, 1.75) for x in np.linspace(-1.75, 1.75, 11)]
    def hand(x, y, long, r=0.016):
        return [beam((x, y - long, 0.13), (x + g.dice.normal(0, 0.02), y, 0.12), 2 * r, 2 * r, "Oak", (0, 0, 1), 0)]
    for x in (-1.75, -1.40):  # 자귀와 망치
        out += hand(x, 1.80, 0.62) + [block(0.22, 0.09, 0.07, "Iron").move(x, 1.82, 0.14)]
    out += hand(-1.05, 1.82, 0.70) + [block(0.26, 0.15, 0.15, "Oak").move(-1.05, 1.86, 0.15)]
    # 틀톱
    out += [beam((-0.65, 1.12, 0.14), (-0.65, 1.78, 0.14), 0.04, 0.03, "Oak", (0, 0, 1), 0), beam((0.45, 1.12, 0.14), (0.45, 1.78, 0.14), 0.04, 0.03, "Oak", (0, 0, 1), 0), beam((-0.65, 1.46, 0.14), (0.45, 1.46, 0.14), 0.04, 0.03, "Oak", detail=0), block(1.12, 0.09, 0.008, "Iron").tint(1.0).move(-0.1, 1.15, 0.14), g.rod((-0.65, 1.75, 0.14), (0.45, 1.75, 0.14), 0.007)]
    # 삽 둘과 흙손
    for x in (0.85, 1.15):
        out += hand(x, 1.80, 1.22, 0.018) + [block(0.23, 0.32, 0.02, "Iron").tint(0.9).move(x, 0.46, 0.14)]
    for q, x in enumerate((1.50, 1.74)):  # 감아 건 밧줄
        t = np.linspace(0, 3 * TAU, 70)
        out.append(v.rope(np.stack([x + (0.10 + 0.004 * t) * np.cos(t), 1.42 + 0.30 * np.sin(t) - 0.05 * q, 0.13 + 0.006 * t], 1), 0.016))
    # 모탕 둘과 켜다 만 들보, 그 밑의 톱밥과 토막
    for x in (-1.0, 0.7):
        for z in (0.75, 1.35):
            out += [beam((x - 0.10, 0, z), (x + 0.16, 0.86, 2.10 - z), 0.08, 0.08, "Oak", (1, 0, 0), 0)]
        out.append(beam((x + 0.03, 0.55, 0.72), (x + 0.03, 0.55, 1.38), 0.07, 0.07, "Oak", detail=0))
    out += [beam((-1.75, 0.80, 1.05), (1.45, 0.80, 1.05), 0.24, 0.20, "Oak", detail=1), block(0.012, 0.22, 0.25, "Iron").tint(0.1).move(0.98, 0.83, 1.05)]
    out += [block(0.9, 0.11, 0.010, "Iron").spin(90).move(0.98, 0.93, 1.25), beam((0.98, 0.86, 1.68), (0.98, 1.06, 1.72), 0.04, 0.05, "Oak", (0, 0, 1), 0)]
    for _ in range(9):
        out.append(beam(p := np.array((g.dice.uniform(0.4, 1.7), 0.06, g.dice.uniform(0.6, 1.6))), p + (g.dice.uniform(-0.25, 0.25), 0, g.dice.uniform(0.1, 0.3)), 0.13, 0.10, "Oak", detail=0).tint(1.0, 0.88, 0.70))
    # 벽에 기대 말리는 널
    for k, x in enumerate(np.linspace(2.25, 3.35, 5)):
        out.append(beam((x, 0, 0.62 + 0.05 * (k % 2)), (x + 0.12, 3.2 + g.dice.uniform(-0.4, 0.5), 0.10 + 0.05 * (k % 2)), 0.25, 0.05, "Dark" if k % 2 else "Oak", (0, 0, 1), 1))
    return aged(v.refine(join(out), 0.7), 1420, moss=0.1, far=0.5, rays=12, dark=0.3, streak=0.2)


def pool():
    """통에서 넘쳐 고인 물 한 장. 물가는 들쭉날쭉하고 돌 틈으로 잦아든다."""
    n, rings = 56, (0.0, 0.5, 0.86, 1.0)
    q = np.arange(n) * TAU / n
    shore = 1 + 0.40 * noise(np.cos(q) * 1.1 + 3, np.sin(q) * 1.1, 985) + 0.12 * noise(np.cos(q) * 3.4, np.sin(q) * 3.4 + 5, 986)
    p = np.array([(1.75 * k * s * math.cos(t), -0.07 * (k == 1.0), 0.95 * k * s * math.sin(t)) for k in rings for t, s in zip(q, shore)])
    faces = [(i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j) for i in range(len(rings) - 1) for j in range(n)]
    return smooth(quads(p, faces, "Rubble", p[:, [0, 2]]), 60)


def weight():
    """두레박의 추. 널받침에 얹은 막돌 네 덩이를 쇠고리에 맸다. 원점은 고리다."""
    out = [v.hoop(0.14, 0.04).move(0, 0, 0)]
    for x, z in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
        out += [v.rope([(0, -0.12, 0), (x * 0.46, -0.95, z * 0.46), (x * 0.50, -1.78, z * 0.50)], 0.020)]
    out += [beam((-0.62, -1.84, z), (0.62, -1.84, z), 0.20, 0.08, "Oak", detail=0) for z in (-0.44, -0.15, 0.15, 0.44)] + [beam((x, -1.93, -0.55), (x, -1.93, 0.55), 0.12, 0.10, "Oak", detail=0) for x in (-0.4, 0.4)]
    for x, y, z, w, h, d in ((-0.24, -1.60, -0.22, 0.44, 0.40, 0.46), (0.24, -1.62, -0.20, 0.46, 0.36, 0.50), (0.0, -1.62, 0.27, 0.86, 0.36, 0.42), (-0.02, -1.26, 0.02, 0.66, 0.32, 0.56)):
        out.append(stone(w, h, d, 130, 0.05, 0.18, 9).spin(g.dice.uniform(-8, 8)).move(x, y, z))
    return aged(v.refine(join(out), 0.5), 1430, moss=0.3, far=0.5, rays=12)


def gate():
    """짐칸 문의 한 짝. 돌쩌귀가 원점이고 +x로 뻗는다. 낯은 -z다."""
    wide = 1.10 + 0.14
    return aged(v.refine(g.leaf(wide, 3.40).move(wide / 2, 0, 0), 0.4), 1460, moss=0.05, far=0.5, dark=0.3, streak=0.3)


def rack():
    """무기를 거는 걸대. 생나무 갈래기둥 둘에 장대를 얹고 삼줄로 동였다. 원점은 발밑 가운데, z가 손님 쪽이다."""
    out = []
    for s in (-1, 1):
        out += [beam((s * 1.72, 0, q * 0.42), (s * 1.66, 2.02, -q * 0.05), 0.085, 0.085, "Dark" if q > 0 else "Oak", (1, 0, 0), 1) for q in (-1, 1)]
        out.append(beam((s * 1.71, 0.45, -0.34), (s * 1.71, 0.45, 0.34), 0.06, 0.05, "Oak", detail=0))
        out += [v.rope([(s * 1.66 + 0.07 * math.cos(q), 1.90 + 0.005 * q, 0.10 * math.sin(q)) for q in np.linspace(0, TAU * 3, 40)], 0.016)]
    out += [g.rod((-1.95, 1.97, 0), (1.98, 1.93, 0), 0.042, "Dark")]
    for x in (-1.2, -0.4, 0.4, 1.2):
        out += [v.rope([(x + d + 0.055 * math.cos(q), 1.95 + 0.055 * math.sin(q), 0) for q in np.linspace(0, TAU, 16)], 0.010) for d in (-0.10, 0.10)]
    return aged(v.refine(join(out), 0.4), 1470, moss=0.1, far=0.4, dark=0.3, streak=0.25)


def wrap():
    """걸대의 무기를 먼지와 비에서 감싼 기름 먹인 천. 어긋나게 감아 올려 세 군데를 삼줄로 동였다. 원점은 밑이고 +y로 1.26m다."""
    rings, sides = 64, 14
    rows = []
    for k in range(rings + 1):
        y = k / rings * 1.26
        fold = (y / 0.115) % 1.0  # 감긴 자락마다 밑이 두껍게 겹친다
        r = 0.043 + 0.011 * (1 - fold) ** 2 + 0.004 * math.sin(y * 23)
        r *= min(1.0, 0.55 + y * 9, 0.35 + (1.26 - y) * 7)
        r -= 0.010 * max(0.0, 1 - min(abs(y - t) for t in (0.14, 0.62, 1.08)) / 0.035)
        rows += [(1.25 * r * (1 + 0.07 * math.sin(3 * q + y * 9)) * math.cos(q), y + 0.030 * math.sin(q), r * (1 + 0.07 * math.sin(3 * q + y * 9)) * math.sin(q)) for q in np.linspace(0, TAU, sides, endpoint=False)]
    faces = [(k * sides + n, (k + 1) * sides + n, (k + 1) * sides + (n + 1) % sides, k * sides + (n + 1) % sides) for k in range(rings) for n in range(sides)]
    cloth = smooth(quads(rows, faces, "Canvas", [(n % sides / sides * 0.35, k / rings * 1.26) for k in range(rings + 1) for n in range(sides)]))
    fold = (cloth.p[..., 1] / 0.115) % 1.0
    cloth = cloth.tint(0.62, 0.52, 0.40)
    g.blend(cloth, 1 - ease(0.0, 0.22, fold), (0.45, 0.42, 0.38))
    ties = [v.rope([(0.058 * math.cos(q), y + 0.004 * q, 0.046 * math.sin(q)) for q in np.linspace(0, TAU * 3, 34)], 0.008) for y in (0.10, 0.58, 1.04)]
    return aged(join([cloth] + ties), 1475, moss=0.05, far=0.2, dark=0.3, streak=0.2)


def tag():
    """노끈으로 매단 값패. 헌 널을 깎아 낯을 밀었다. 원점은 낯의 가운데이고 z가 손님 쪽이다."""
    m = [beam((-0.20, 0, -0.012), (0.20, 0, -0.012), 0.022, 0.21, "Oak", (0, 1, 0), 1).tint(1.75, 1.60, 1.30)]
    return join(m + [v.rope([(s * 0.14, 0.09, 0.004), (s * 0.13, 0.20, 0), (s * 0.02, 0.34, -0.02)], 0.007) for s in (-1, 1)])


def loaf():
    """꿀을 발라 구운 둥근 빵과 꿀단지. 도마에 놓였다. 원점은 도마의 밑이다."""
    out = [block(0.50, 0.03, 0.34, "Oak").tint(1.1, 0.95, 0.8).move(0, 0.015, 0)]
    dome = [(0.0, 0.0), (0.0, 0.125), (0.02, 0.148), (0.055, 0.153), (0.09, 0.135), (0.115, 0.09), (0.128, 0.04), (0.130, 0.0)]
    bread = skinned(v.refine(lathed(dome, "Dark", 28), 0.03), "Hewn")
    x, y, z = np.moveaxis(bread.p, 2, 0)
    bread = bread.tint(0.98, 0.60, 0.28)
    g.blend(bread, ease(0.05, 0.12, y), (0.72, 0.52, 0.40))  # 위는 더 탔다
    cut = np.minimum(np.abs(x - 0.35 * z), np.abs(z + 0.25 * x))
    g.blend(bread, (1 - ease(0.006, 0.016, cut)) * ease(0.06, 0.10, y), (1.7, 1.75, 1.9))  # 칼집 사이로 흰 속이 터졌다
    out.append(bread.move(-0.07, 0.03, 0.0))
    out += [lathed([(0, 0), (0, 0.045), (0.03, 0.062), (0.09, 0.060), (0.115, 0.045), (0.125, 0.050), (0.130, 0.044), (0.112, 0.036), (0.108, 0.0)], "Dark", 18).tint(1.1, 0.75, 0.5).move(0.155, 0.03, -0.06)]
    out += [g.rod((0.155, 0.10, -0.06), (0.20, 0.25, -0.03), 0.007, "Oak")]
    return join(out)


def creel():
    """그물 깁는 이가 짠 과일 바구니. 버들 골조에 그물을 씌우고 배와 사과를 담았다. 원점은 밑이다."""
    out, r = [], lambda y: 0.15 + 0.10 * math.sin(min(y / 0.20, 1.0) * 1.35)
    out += [v.rope([(r(y) * math.cos(q), y, r(y) * math.sin(q)) for q in np.linspace(0, TAU, 36)], 0.012).tint(*([0.62, 0.46, 0.30] if k % 2 else [0.80, 0.62, 0.42])) for k, y in enumerate(np.linspace(0.012, 0.20, 9))]
    out += [beam((r(0) * math.cos(q), 0, r(0) * math.sin(q)), (r(0.2) * math.cos(q), 0.215, r(0.2) * math.sin(q)), 0.014, 0.014, "Dark", detail=0) for q in np.linspace(0, TAU, 17)[:-1]]
    out += [v.rope([(0.245 * math.cos(q), 0.215, 0.245 * math.sin(q)) for q in np.linspace(0, TAU, 40)], 0.017)]
    out += [v.rope([(0.24 * math.cos(q), 0.215 + 0.25 * math.sin(q), 0) for q in np.linspace(0, math.pi, 24)], 0.015)]
    out += [lathed([(0, 0), (0, 0.15)], "Dark", 14).spin(180, "x").move(0, 0.01, 0)]
    fruit = [(0.0, 0.0), (0.006, 0.030), (0.03, 0.056), (0.065, 0.058), (0.095, 0.038), (0.105, 0.010), (0.100, 0.0)]
    pear = [(0.0, 0.0), (0.006, 0.030), (0.035, 0.054), (0.075, 0.050), (0.115, 0.028), (0.138, 0.016), (0.143, 0.0)]
    for n, (x, z, y, kind) in enumerate(((-0.11, 0.07, 0.15, 0), (0.05, 0.12, 0.155, 1), (0.13, 0.0, 0.15, 0), (0.03, -0.11, 0.15, 1), (-0.10, -0.07, 0.155, 1), (0.01, 0.01, 0.195, 0), (-0.14, 0.0, 0.13, 0))):
        m = skinned(lathed(pear if kind else fruit, "Dark", 16), "Hewn").tint(*((0.62, 0.72, 0.22) if kind else (0.80, 0.16, 0.10)))
        out += [m.spin(18 - 7 * n, "z").spin(50 * n).move(x, y, z)]
    for q in np.linspace(0, TAU, 9)[:-1]:  # 테 밖으로 늘어진 그물
        for s in (-1, 1):
            out.append(v.rope([(0.255 * math.cos(q + s * t * 0.39), 0.215 - 0.11 * t, 0.255 * math.sin(q + s * t * 0.39)) for t in np.linspace(0, 1, 5)], 0.005))
    return join(out)


def lift():
    """끝 층으로 오르는 짐칸. 꼭대기의 `sum_ramp.py`가 지은 `SumCage`와 같은 것이라 치수를 함께 고친다. +z가 트였고 줄은 (0, 2.7, 0)의 고리에 맨다."""
    m = [beam((-0.95, -0.05, z), (0.95, -0.05, z), 0.28, 0.09, "Oak", detail=0).tint(g.dice.uniform(0.6, 1)) for z in np.arange(-0.8, 0.9, 0.29)]
    m += [beam((x, -0.16, z), (x, 2.3, z), 0.13, 0.13, "Oak", (0, 0, 1), 1) for x in (-0.95, 0.95) for z in (-0.9, 0.9)]
    for y in (0.25, 0.6, 0.95):
        m.append(beam((-1.02, y, -0.9), (1.02, y, -0.9), 0.20, 0.05, "Oak", (0, 0, 1)))
        m += [beam((s * 0.95, y, -0.9), (s * 0.95, y, 0.9), 0.20, 0.05, "Oak", (1, 0, 0)) for s in (-1, 1)]
    m += [beam((-1.05, 2.3, z), (1.05, 2.3, z), 0.14, 0.14, "Oak", detail=1) for z in (-0.9, 0.9)] + [beam((0, 2.42, -1.0), (0, 2.42, 1.0), 0.18, 0.16, "Oak", detail=1)]
    m += [v.hoop(0.11, 0.04).move(0, 2.62, 0)] + [block(0.18, 0.18, 0.18, "Iron").move(x, 2.3, z) for x in (-0.95, 0.95) for z in (-0.9, 0.9)]
    return aged(v.refine(join(m), 0.5), 1480, moss=0.05, far=0.5, dark=0.3, streak=0.3)


def winch():
    """짐칸의 줄을 감는 물레. 굴대가 x이고 원점이 그 가운데다. 통과 두 손잡이와 톱니바퀴와 감긴 줄이 함께 돈다. 받침은 게임이 세운다."""
    drum = [(-0.35, 0.0), (-0.35, 0.22), (-0.31, 0.22), (-0.31, 0.13), (0.31, 0.13), (0.31, 0.22), (0.35, 0.22), (0.35, 0.0)]
    m = [g.lathe(drum, "Oak", 20).spin(90), g.rod((-0.56, 0, 0), (0.56, 0, 0), 0.028)]
    for s in (-1, 1):
        m += [g.rod((s * 0.55, 0, 0), (s * 0.55, s * 0.27, 0), 0.020), g.rod((s * 0.54, s * 0.26, 0), (s * 0.72, s * 0.26, 0), 0.026, "Oak")]
    m += [v.rope([(x, 0.15 * math.cos(q), 0.15 * math.sin(q)) for x, q in zip(np.linspace(-0.28, 0.28, 130), np.linspace(0, TAU * 13, 130))], 0.019)]
    m += [g.lathe([(0.39, 0.0), (0.39, 0.235), (0.43, 0.235), (0.43, 0.0)], "Iron", 24).spin(90)]
    m += [block(0.04, 0.07, 0.055, "Iron").spin(24, "x").move(-0.41, 0.25, 0).spin(a, "x") for a in np.arange(0, 360, 22.5)]
    return aged(v.refine(join(m), 0.2), 1490, moss=0.0, far=0.4, dark=0.3, streak=0.1)


# --- 창밖의 성 -------------------------------------------------------------------

BODY, HIGH = 13.4, 4  # 두 탑의 네모난 몸의 높이와 층


def slab_(x0, x1, y0, y1, z0, z1, tone=0.85):
    return skinned(v.refine(block(x1 - x0, y1 - y0, z1 - z0), 1.2), "Rubble", 3.0).tint(tone * g.dice.uniform(0.88, 1.08)).move((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)


def dark(w, y0, y1, tone=0.10):
    """뾰족한 홍예창의 어두운 면. 벽에서 살짝 떠 있고 z를 본다."""
    rise = w * 1.1
    p = [(-w, y0, 0), (w, y0, 0), (w, y1 - rise, 0), (w * 0.62, y1 - rise * 0.42, 0), (0, y1, 0), (-w * 0.62, y1 - rise * 0.42, 0), (-w, y1 - rise, 0)]
    return quads(p, [(0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 5), (0, 5, 6)], "Rubble", [(x / 3, y / 3) for x, y, _ in p]).tint(tone)


def pinnacle(x, y, z, w, h):
    p = [(-w, 0, -w), (w, 0, -w), (w, 0, w), (-w, 0, w), (0, h, 0)]
    return quads(p, [(1, 0, 4), (2, 1, 4), (3, 2, 4), (0, 3, 4)], "Rubble", [(0, 0), (0.3, 0), (0.6, 0), (0.9, 0), (0.45, 0.8)]).tint(0.72).move(x, y, z)


def turret(cx, whole):
    """서쪽 앞의 탑 하나. 층마다 물러서며 오르고 네 귀에 버팀벽과 작은 뾰족탑이 섰다."""
    out, half, y = [], 2.15, 0.0
    cz = 7.6
    for k in range(HIGH):
        h = (4.0, 3.6, 3.2, 2.6)[k]
        q = half - 0.10 * k
        out.append(slab_(cx - q, cx + q, y, y + h, cz - q, cz + q))
        out.append(slab_(cx - q - 0.12, cx + q + 0.12, y + h - 0.16, y + h + 0.06, cz - q - 0.12, cz + q + 0.12, 1.0))
        for turn_ in range(4):
            face = [slab_(-0.10, 0.10, y, y + h - 0.2, q, q + 0.16, 0.95)]
            for s in (-1, 1):
                face.append(dark(0.48, y + 0.45, y + h - 0.35).move(s * 0.82, 0, q + 0.03))
                face += [slab_(s * 0.82 - 0.035, s * 0.82 + 0.035, y + 0.45, y + h - 0.7, q, q + 0.08, 0.9)]
                reach = 0.62 - 0.11 * k  # 버팀벽
                face.append(slab_(s * (q - 0.30) - 0.26, s * (q - 0.30) + 0.26, y, y + h * 0.92, q, q + reach, 0.92))
                face.append(pinnacle(s * (q - 0.30), y + h * 0.92, q + reach / 2, 0.20, 0.9 + 0.15 * k))
            out.append(join(face).spin(90 * turn_).move(cx, 0, cz))
        y += h
    octagon = lambda r, y0, y1, tone: [join([slab_(-r * 0.40, r * 0.40, y0, y1, r * 0.90, r * 0.98, tone), dark(r * 0.24, y0 + 0.3, y1 - 0.25).move(0, 0, r * 0.98 + 0.03), slab_(-r * 0.44, -r * 0.34, y0, y1 + 0.2, r * 0.94, r * 1.08, 1.0)]).spin(45 * j).move(cx, 0, cz) for j in range(8)]
    if whole:
        out += octagon(1.85, y, y + 3.0, 0.88)
        for sx in (-1, 1):
            for sz in (-1, 1):
                out += [slab_(cx + sx * 1.55 - 0.24, cx + sx * 1.55 + 0.24, y, y + 2.3, cz + sz * 1.55 - 0.24, cz + sz * 1.55 + 0.24), pinnacle(cx + sx * 1.55, y + 2.3, cz + sz * 1.55, 0.28, 1.9)]
        y += 3.0
        r, top = 1.72, 26.0
        p = lambda j, t: np.array((cx + r * (1 - t) * math.cos(TAU * j / 8), y + (top - y) * t, cz + r * (1 - t) * math.sin(TAU * j / 8)))
        for j in range(8):  # 속이 비치는 뾰족지붕: 살 여덟과 띠와 그 사이의 엇살
            out += [bar(p(j, t0), p(j, t1), 0.26 - 0.16 * t0, "Dark") for t0, t1 in zip(np.linspace(0, 1, 6), np.linspace(0, 1, 6)[1:])]
            for t in (0.02, 0.16, 0.30, 0.44, 0.57, 0.69, 0.80):
                out.append(bar(p(j, t), p(j + 1, t), 0.13, "Dark"))
                if t < 0.6:
                    out.append(bar(p(j, t), p(j + 1, t + 0.13), 0.08, "Dark"))
            out += [pinnacle(*(p(j, t) + (0.10 * math.cos(TAU * j / 8), 0, 0.10 * math.sin(TAU * j / 8))), 0.09, 0.30) for t in np.arange(0.1, 0.85, 0.15)]
        out[-1:] = [out[-1], slab_(cx - 0.07, cx + 0.07, top - 0.3, top + 0.7, cz - 0.07, cz + 0.07), slab_(cx - 0.26, cx + 0.26, top + 0.2, top + 0.32, cz - 0.06, cz + 0.06)]
        m = join(out)
        m.m[m.m == v.SLOTS.index("Dark")] = v.SLOTS.index("Rubble")
    else:
        # 짓다 만 팔각의 밑동. 낯마다 멈춘 높이가 다르다
        for j, h in enumerate((1.9, 2.4, 1.3, 0.7, 1.1, 2.1, 2.6, 1.5)):
            out.append(join([slab_(-0.74, 0.74, y, y + h, 1.66, 1.82, 0.9), *([dark(0.42, y + 0.3, y + h - 0.2).move(0, 0, 1.85)] if h > 1.4 else [])]).spin(45 * j).move(cx, 0, cz))
        m = join([join(out), v.scaffold(cx, cz, 2.55, y - 3.4, y + 2.6, 61).tint(0.8)])
    return m


def crane():
    """남탑 위에 멈춘 거중기. 널집을 인 기둥에서 긴 팔이 나와 추를 매단 채 섰다. 마감돌은 꼭대기에 내려놓았다."""
    cx, y, cz = 2.6, 13.4, 7.6
    out = [beam((cx, y - 0.6, cz), (cx, y + 5.4, cz), 0.42, 0.42, "Oak", (1, 0, 0), 1)]
    out += [beam((cx + a * 1.2, y + 0.2, cz + b * 1.2), (cx, y + 3.2, cz), 0.22, 0.22, "Oak", (0, 0, 1)) for a, b in ((1, 1), (1, -1), (-1, 1), (-1, -1))]
    tip, tail = np.array((cx + 5.6, y + 6.5, cz + 1.8)), np.array((cx - 2.9, y + 4.2, cz - 0.9))
    out += [beam(tail, tip, 0.34, 0.38, "Oak", detail=1), beam((cx, y + 3.0, cz), tail + (tip - tail) * 0.72, 0.22, 0.24, "Oak"), beam((cx, y + 7.2, cz), (cx, y + 5.0, cz), 0.26, 0.26, "Oak", (1, 0, 0))]
    out += [bar((cx, y + 7.1, cz), tip, 0.07), bar((cx, y + 7.1, cz), tail, 0.07), bar(tip, tip - (0, 2.9, 0), 0.06)]
    # 팔 끝의 추. 바람에 팔이 돌지 않게 달아 둔, 쇠테 셋을 두른 긴 궤다. 돌로 보이지 않게 길쭉하고 검다
    low = tip - (0, 4.5, 0)
    out += [lathed([(0, 0), (0, 0.30), (0.10, 0.36), (1.22, 0.30), (1.32, 0.10), (1.50, 0.06), (1.62, 0.0)], "Dark", 10).tint(0.55).move(*low)]
    out += [lathed([(y0, 0.28), (y0, 0.43 - 0.05 * y0), (y0 + 0.13, 0.43 - 0.05 * y0), (y0 + 0.13, 0.28)], "Iron", 10).tint(0.5).move(*low) for y0 in (0.08, 0.55, 1.03)]
    house = [slab_(-1.0, 1.0, 0, 1.3, -0.8, 0.8).tint(0.5)]
    house += [quads([(-1.2, 1.2, s * 1.0), (1.2, 1.2, s * 1.0), (1.2, 2.2, 0), (-1.2, 2.2, 0)][::s], [(0, 1, 2, 3)], "Slate", [(0, 0.8), (0.8, 0.8), (0.8, 0.4), (0, 0.4)][::s]) for s in (1, -1)]
    house += [quads([(s * 1.0, 1.3, -0.8), (s * 1.0, 1.3, 0.8), (s * 1.0, 2.1, 0)][::-s], [(0, 1, 2)], "Dark", [(0, 0), (1, 0), (0.5, 1)]).tint(0.6) for s in (1, -1)]
    out.append(join(house).spin(-18).move(cx - 1.4, y + 4.5, cz - 0.5))
    return v.refine(join(out), 1.5).tint(0.8).move(0, -13, 0)


def nave():
    """본당. 높은 가운데칸과 낮은 옆칸, 가파른 지붕, 한쪽에 일곱씩 뛰어넘는 부벽, 둥근 뒤쪽."""
    out = []
    z0, z1, w, side, eave, ridge = -7.0, 5.6, 2.1, 4.3, 9.0, 12.6
    out.append(slab_(-w, w, 0, eave, z0, z1))
    out += [slab_(s * side if s < 0 else w, s * w if s < 0 else side, 0, 4.0, z0, z1) for s in (-1, 1)]
    bays = np.linspace(z0, z1, 8)
    tile = lambda pts: v.refine(quads(pts, [(0, 1, 2, 3)], "Slate", [(p[2] / 3, 1 - (p[1] + abs(p[0])) / 5) for p in pts]), 1.2).tint(g.dice.uniform(0.7, 0.9))
    for a, b in zip(bays, bays[1:]):
        out += [tile([(w + 0.15, eave - 0.1, b), (w + 0.15, eave - 0.1, a), (0, ridge, a), (0, ridge, b)]), tile([(-w - 0.15, eave - 0.1, a), (-w - 0.15, eave - 0.1, b), (0, ridge, b), (0, ridge, a)])]
        out += [tile([(side + 0.1, 3.9, b), (side + 0.1, 3.9, a), (w, 5.2, a), (w, 5.2, b)]), tile([(-side - 0.1, 3.9, a), (-side - 0.1, 3.9, b), (-w, 5.2, b), (-w, 5.2, a)])]
        for s in (-1, 1):
            c = (a + b) / 2
            out += [m.spin(90 * s).move(s * x, 0, c) for m, x in ((dark(0.55, 5.4, 8.6), w + 0.03), (dark(0.50, 0.9, 3.5), side + 0.03))]
            out.append(join([slab_(-0.03, 0.03, 5.4, 8.0, 0, 0.06)]).spin(90 * s).move(s * (w + 0.03), 0, c))
            q = np.array([(-0.7, eave - 0.05, 0), (0.7, eave - 0.05, 0), (0, eave + 1.2, 0)])  # 창마다 선 작은 박공
            out.append(quads(q, [(0, 1, 2), (2, 1, 0)], "Rubble", [(0, 0), (0.5, 0), (0.25, 0.5)]).tint(0.9).spin(90 * s).move(s * (w + 0.1), 0, c))
    for z in bays:
        for s in (-1, 1):
            out += buttress(s * 1.0, z)
    out += [slab_(-0.05, 0.05, ridge - 0.02, ridge + 0.28, a + 0.1, a + 0.5) for a in np.arange(z0, z1, 0.8)]
    # 가로칸
    out += [slab_(-5.6, 5.6, 0, eave, -1.6, 1.4)]
    for s in (-1, 1):
        out += [tile([p for p in q][::s]) for q in ([(s * 5.7, eave - 0.1, 1.55), (s * 0.5, eave - 0.1, 1.55), (s * 0.5, ridge - 0.1, -0.1), (s * 5.7, ridge - 0.1, -0.1)][::-1], [(s * 0.5, eave - 0.1, -1.75), (s * 5.7, eave - 0.1, -1.75), (s * 5.7, ridge - 0.1, -0.1), (s * 0.5, ridge - 0.1, -0.1)][::-1])]
        gable = quads([(-1.6, eave - 0.1, 0), (1.6, eave - 0.1, 0), (0, ridge + 0.2, 0)], [(0, 1, 2), (2, 1, 0)], "Rubble", [(0, 0), (1, 0), (0.5, 1)]).tint(0.85)
        out += [gable.spin(90 * s).move(s * 5.62, 0, -0.1), dark(0.95, 2.6, 8.4).spin(90 * s).move(s * 5.64, 0, -0.1)]
        out += [slab_(s * 5.7 - 0.28, s * 5.7 + 0.28, 0, 9.6, z - 0.28, z + 0.28) for z in (-1.7, 1.5)] + [pinnacle(s * 5.7, 9.6, z, 0.26, 1.7) for z in (-1.7, 1.5)]
    # 만나는 데의 가는 첨탑
    out += [slab_(-0.45, 0.45, ridge - 0.8, ridge + 0.9, -0.55, 0.35), pinnacle(0, ridge + 0.9, -0.1, 0.5, 4.2)]
    # 서쪽 앞: 두 탑 사이의 박공과 큰 문
    out += [slab_(-0.9, 0.9, 0, 10.2, 5.4, 8.9), dark(0.62, 5.0, 9.4).move(0, 0, 8.93), dark(0.7, 0, 3.6, 0.05).move(0, 0, 8.94), pinnacle(0, 10.2, 8.7, 0.6, 2.6)]
    # 둥근 뒤쪽
    n = 7
    for r, top, k in ((w, eave, 0), (side, 4.0, 1)):
        for j in range(n):
            a = math.pi * (j + 0.5) / n
            wide = 2 * r * math.tan(math.pi / 2 / n)
            face = join([slab_(-wide / 2, wide / 2, 0, top, r - 0.5, r), dark(wide * 0.30, top * (0.60 if k == 0 else 0.2), top - 0.35).move(0, 0, r + 0.03)])
            out.append(face.spin(90 + math.degrees(a)).move(0, 0, z0))
            p = lambda q, r_, y: (r_ * math.cos(q), y, z0 - r_ * math.sin(q))
            q0, q1 = math.pi * j / n, math.pi * (j + 1) / n
            ends = ((r + 0.15, top - 0.1), (0.02, ridge)) if k == 0 else ((r + 0.15, top - 0.1), (w, 5.2))
            out.append(tile([p(q0, *ends[0]), p(q1, *ends[0]), p(q1, *ends[1]), p(q0, *ends[1])]))
            if k == 0 and j:
                out += [m.move(0, 0, -z0).spin(math.degrees(q0)).move(0, 0, z0) for m in buttress(1.0, z0)]
    m = join(out)
    return m


def buttress(s, z):
    """높은 벽을 밖에서 버티는 부벽 하나: 바깥 기둥과 뾰족탑, 두 겹의 홍예 다리."""
    x0, x1 = 5.35, 2.1
    out = [slab_(s * x0 - 0.42, s * x0 + 0.42, 0, 5.2, z - 0.20, z + 0.20), slab_(s * x0 - 0.30, s * x0 + 0.30, 5.2, 7.2, z - 0.17, z + 0.17), pinnacle(s * x0, 7.2, z, 0.24, 1.7)]
    for low, high in ((5.6, 7.4), (4.2, 5.9)):
        n = 6
        t = np.linspace(0, 1, n + 1)
        x, under = x0 - 0.25 + (x1 - x0 + 0.25) * t, low + (high - low) * np.sin(t * math.pi / 2)
        over = low + 0.55 + (high - low + 0.1) * t
        p = [(s * a, b, z + d) for d in (-0.10, 0.10) for a, b in zip([*x, *x[::-1]], [*under, *over[::-1]])]
        k = 2 * n + 2
        faces = [(i, i + 1, k - 2 - i, k - 1 - i) for i in range(n)]
        faces = faces + [tuple(q + k for q in f[::-1]) for f in faces] + [(i, i + k, i + k + 1, i + 1) for i in range(n)] + [(n + 1 + i, n + 1 + i + k, n + 2 + i + k, n + 2 + i) for i in range(n)]
        m = quads(p, faces, "Rubble", [(a / 3, -b / 3) for a, b, _ in p])
        if s > 0:
            m = v.Mesh(m.p[:, ::-1], -m.n[:, ::-1], m.u[:, ::-1], m.m)
        out.append(m.tint(0.95))
    return out


def lights():
    """성에 켜진 몇 안 되는 불. 남탑과 옆칸의 창 다섯이 통째로 밝다."""
    out = []
    for k, side, s in ((1, 0, -1), (2, 90, 1), (1, 90, -1)):
        h, y, q = (4.0, 3.6, 3.2)[k], (0.0, 4.0, 7.6)[k], 2.15 - 0.10 * k
        out.append(dark(0.42, y + 0.55, y + h - 0.45, 1).move(s * 0.82, 0, q + 0.05).spin(side).move(2.6, 0, 7.6))
    for z in (3.8, -3.4):
        out.append(dark(0.44, 1.0, 3.4, 1).spin(90).move(4.35, 0, z))
    m = join(out)
    m.m[:] = GLOW
    return m.move(0, -13, 0)


def far(m, seed):
    """멀리서 보는 돌. 위로 갈수록 바랬고 물길 밑은 검다."""
    m = m.tint(0.95, 0.95, 0.97)
    x, y, z = np.moveaxis(m.p, 2, 0)
    g.blend(m, ease(0.0, 0.8, noise((x - z) * 1.3 + 5, y * 0.12, seed) + 0.2), (0.62, 0.62, 0.62))
    g.blend(m, 1 - ease(0, 5, y + noise(x, z, seed + 1)), (0.66, 0.72, 0.52))
    m.c = np.clip(m.c, 0, 1)
    return m.move(0, -13, 0)


MODELS = {
    **{f"WellWall{n}": (lambda a=90 * n: wall(a)) for n in range(4)},
    "WellWindow": window, "WellFloor": floor,
    "WellFlight": lambda: flight(1), "WellFlightB": lambda: flight(-1), "WellWalk": lambda: walk(1), "WellWalkB": lambda: walk(-1),
    "WellBalconyA": lambda: balcony(RIM, None, 8), "WellBalconyB": lambda: balcony(RIM, (BUCKET[0] - 180, BUCKET[1] - 180), 16), "WellGallery": lambda: balcony(RIM, None, 0, (-1, 1)),
    "WellCrown": crown, "WellCover": leaf, "WellTable": table, "WellBowl": bowl, "WellFull": lambda: bowl(True), "WellStall": stall,
    "CastleSouth": lambda: far(turret(2.6, False), 81), "CastleNorth": lambda: far(turret(-2.6, True), 82), "CastleNave": lambda: far(nave(), 83), "CastleCrane": crane, "CastleLights": lights,
    **{f"WellLife{n}": (lambda a=90 * n: life(a)) for n in range(4)},
    "WellPanes": panes, "WellCoat": coat, "WellWashA": lambda: wash(0), "WellWashB": lambda: wash(1), "WellBunk": bunk, "WellBench": bench, "WellPool": pool, "WellWeight": weight,
    "WellBar": lambda: hung(join(boards(1.10, 3.45)), 171, 0),
    "WellClimb": lambda: climb(1), "WellClimbB": lambda: climb(-1), "WellRests": lambda: rests(1), "WellRestsB": lambda: rests(-1), "WellBalconyC": lambda: balcony(RIM, None, 0), "WellCoverB": lambda: leaf(1), "WellClapper": clapper,
    "WellBalconyD": lambda: balcony(RIM, (BUCKET[0] - 180, BUCKET[1] - 180), 0),
    "WellReach": lambda: climb(1, 1), "WellReachB": lambda: climb(-1, 1), "WellStays": lambda: stays(1), "WellStaysB": lambda: stays(-1), "WellCoverC": lambda: leaf(2),
    "WellMendLead": lambda: mended()[0], "WellMendGlass": lambda: mended()[1], "WellTeeth": teeth, "WellGiftLead": lambda: gift()[0], "WellGiftGlass": lambda: gift()[1], "WellTread": tread,
    "WellHolds": lambda: rests(1, False), "WellHoldsB": lambda: rests(-1, False), "WellCoverD": lambda: leaf(3), "WellShut": lambda: hatch(True), "WellAjar": lambda: hatch(False), "WellHood": hood,
    "WellDish": dish, "WellSoup": soup, "WellSpoon": lambda: scoop(0.030, 0.20, 0.013, "Dark"), "WellLadle": lambda: scoop(0.060, 0.56, 0.022, "Dark"),
    "WellCoverE": end,
    "WellGate": gate, "WellRack": rack, "WellTag": tag, "WellLoaf": loaf, "WellCreel": creel, "WellLift": lift, "WellWinch": winch, "WellWrap": wrap,
}


def plain(sheets):
    """회벽 그림의 벗겨진 데와 등의 유리가 빌려 쓰는 흰 칸을 같은 그림의 성한 회로 메운다. 그대로 깔면 벽 가득 같은 얼룩이 되풀이된다. 벗겨진 데는 `coat`가 벽마다 다르게 낸다."""
    size = len(sheets[0])
    soft = lambda q, n: np.mean([np.roll(q, (i * n // 4, j * n // 4), (0, 1)) for i in range(-4, 5) for j in range(-4, 5)], axis=0)
    c = sheets[0][..., :3]
    worn = (soft(c.mean(-1), size // 200) < 0.385) | (c.max(-1) - c.min(-1) > 0.16)
    worn[: size * 9 // 100, : size * 9 // 100] = True
    worn = soft(worn.astype(np.float32), size // 40) > 0.12
    k = np.clip(soft(worn.astype(np.float32), size // 80)[..., None] * 2 - 1, 0, 1)
    fresh, left = [s.copy() for s in sheets], worn.copy()
    for shift in ((0.5, 0), (0.5, 0.3), (0.35, 0.55), (0.62, 0.8), (0.25, 0.1), (0.4, 0.7), (0.15, 0.45), (0.7, 0.2), (0.3, 0.9)):
        step = tuple(round(q * size) for q in shift)
        fine = left & ~np.roll(worn, step, (0, 1))
        for f, s in zip(fresh, sheets):
            f[fine] = np.roll(s, step, (0, 1))[fine]
        left &= ~fine
    print("성한 회를 찾지 못한 넓이", left.mean())
    for f, s in zip(fresh, sheets):
        s[:] = s * (1 - k) + f * k


def main(path, only=""):
    v.bpy.ops.wm.read_factory_settings(use_empty=True)
    here = Path(__file__).parent
    v.BEAMS = [hewn(3, 1), hewn(8, 2), hewn(16, 3)]
    meshes, total = {}, 0
    for seed, (name, make) in enumerate(MODELS.items()):
        if only and name not in only.split(","):
            continue
        # 벽의 네 쪽은 한 번에 지은 껍데기를 나누므로 돌의 씨앗도 함께 쓴다
        g.dice, v.rng, loft.dice = (np.random.default_rng(k + seed) for k in (3100, 3300, 3500))
        m = meshes[name] = make()
        lo, hi = m.bounds()
        total += len(m.p)
        assert np.isfinite(m.p).all() and np.isfinite(m.u).all(), name
        assert max(-lo.min(), hi.max()) < 33, name
        print(f"{name:12} {len(m.p):6} {lo.round(2).tolist()} {hi.round(2).tolist()}", flush=True)
    village = kept(here / "village.glb")
    plain(village["Plaster"])
    v.write(path, meshes, kept(here / "gutter.glb") | {k: village[k] for k in ("Slate", "Plaster")} | {"Canvas": kept(here / "flyer.glb")["Canvas"]})
    print("삼각형", total, "크기", round(Path(path).stat().st_size / 1e6, 1), "MB")


if __name__ == "__main__":
    main(*sys.argv[sys.argv.index("--") + 1:][:2])
