"""옛 성의 방0 "먹줄 마당"에만 있는 것: 창살을 낀 무너진 가로벽, 굴대에 얹힌 널다리와 걸쇠, 매달려 구르는 방과 그것을 받친 굴림대, 윗길의 회랑과 창살의 추틀.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/kee_court.py -- game/assets/scans/kee_court.glb [이름,이름]

- 연장은 `keep.py`의 것이고 그림은 `keep.glb`의 것을 함께 쓴다. 새 이름은 `Cou`로 시작한다.
- 서 있는 것(`CouCross`, `CouHall`, `CouFrame`, `CouCradle`, `CouChalk`)은 아성의 축이 원점이라 게임이 `AXIS[COURT]`에 그대로 놓는다. 자리는 `sim::keep::court`의 상수와 같다.
- 도는 것은 제 굴대가 원점이다. 방의 한 면(`CouFace`)은 바닥으로 지어 네 번 돌려 쓴다. 구르면 옆벽이 바닥이 되기 때문이다.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import keep as k  # noqa: E402
from keep import LIME, INK, beam, block, ease, g, hung, join, loft, stone, v, well  # noqa: E402

v_ = np.array
WEST, EAST, INNER, OUTER, LOW, TOP = -13.0, -11.4, 13.6, 33.4, 51.0, 74.4  # `court::CROSS`
FOOT, HALF, HIGH = 61.98, 2.5, 4.6  # `court::GRATES[0]`와 `court::GATE`
MID, END = 25.45, 6.0  # `court::HOARD`: 가로벽을 갱 쪽으로 이은 가림벽의 끝
ROOM, DEEP, RIM = 10.0, (-4.0, 2.0), 15.05  # `court::ROOM`, `slam::DEEP`, 테의 가운데
AXLE = v_((0.0, 68.4, -24.0))
LEDGE, HALL, EAVE, RIDGE, MOUTH = 64.0, 1.8, 4.5, 6.9, -17.95  # `court::HALL`과 `court::ROOF`


def lime(x0, x1, y0, y1, z, seed, much, free=lambda x, y: True):
    """z를 보는 판판한 회벽. 군데군데 떨어져 속이 드러난다."""
    x, y = np.meshgrid(np.linspace(x0, x1, max(6, round((x1 - x0) / 0.32))), np.linspace(y0, y1, max(6, round((y1 - y0) / 0.32))), indexing="ij")
    p = np.stack([x, y, x * 0], -1)
    f = much + 0.9 * g.solid_noise(p, 0.30, seed) + 0.5 * g.solid_noise(p, 1.1, seed + 1)
    f = np.where(np.vectorize(free)(x, y), f, -1.0)
    q = np.stack([30.0 + 0.05 * ease(0.35, 0.0, f), y - y0 + 2.0, x], -1)  # 안쪽을 보는 둥근 벽처럼 지어 돌린다
    return well.limed(q, x * 1.9, f, 30.0).spin(90).move(0, y0 - 2.0, z + 30.0)


def laths(x0, x1, y0, y1, z, every=0.21):
    """회벽 뒤의 외. 가는 널을 가로로 촘촘히 박았다."""
    return [block(x1 - x0, 0.13, 0.03, "Dark" if g.dice.random() < 0.4 else "Oak").move((x0 + x1) / 2, y + g.dice.normal(0, 0.012), z).tint(g.dice.uniform(0.45, 0.8)) for y in np.arange(y0 + 0.1, y1, every)]


def drawn(points, z, wide=0.035, ink=INK):
    """벽에 그은 먹줄. 점들을 잇는다."""
    out = []
    for a, c in zip(points, points[1:]):
        a, c = v_(a, float), v_(c, float)
        side = v_((-(c - a)[1], (c - a)[0])) / max(np.linalg.norm(c - a), 1e-6) * wide / 2
        q = [(*(p + s * side), z) for p, s in ((a, -1), (c, -1), (c, 1), (a, 1))]
        out.append(k.quads(q, [(0, 1, 2, 3)], "Iron", np.zeros((4, 2))).tint(*ink))
    return out


def bow(cx, cy, r, a0, a1, n=20):
    return [(cx + r * math.cos(q), cy + r * math.sin(q)) for q in np.linspace(math.radians(a0), math.radians(a1), n)]


def coil(x, y, z, r, turns=4):
    """못에 걸린 밧줄 타래. xy 평면에 걸린다."""
    q = np.linspace(0, math.tau * turns, 14 * turns)
    s = r * (1 + 0.10 * np.sin(q * 0.37 + x))
    return v.rope(np.stack([x + s * 0.8 * np.cos(q), y - r + s * 1.15 * np.sin(q), z + 0.05 * np.sin(q * 0.31)], -1), 0.035).tint(0.9, 0.78, 0.58)


def strap(a, c, wide=0.12):
    """들보의 이음을 문 쇠띠."""
    return beam(a, c, wide, 0.035, "Iron")


# --- 가로벽 -----------------------------------------------------------------------

def cross():
    """길을 가로막은 무너진 본채의 벽. 안쪽 끝은 홍예의 반쪽만 남아 갱 위로 내밀었다."""
    long = OUTER - INNER
    top = lambda s: TOP - 0.4 - 0.9 * abs(math.sin(s * 1.9)) - 3.4 * ease(13.0, long, s)  # 안쪽 끝으로 갈수록 허물어졌다
    door = lambda y: HALF + 0.05
    m = []
    for x, way in ((EAST, 1.0), (WEST, -1.0)):
        z = np.linspace(OUTER, INNER, 40) if way > 0 else np.linspace(INNER, OUTER, 40)
        path = (np.stack([np.full(40, x), z], 1), np.tile((way, 0.0), (40, 1)))
        along = (lambda q: OUTER - q) if way > 0 else (lambda q: q - INNER)
        half = lambda y: 9.3 * math.sqrt(max(0.0, 1 - ((y - LOW) / 6.4) ** 2)) if y > LOW else 9.3
        holes = [(along(MID), door, FOOT, FOOT + HIGH), (along(INNER), half, LOW - 0.1, LOW + 6.4)]
        tall = top if way > 0 else (lambda s: top(long - s))
        loose = lambda p, s=way: 0.55 + 0.8 * g.solid_noise(p, 0.17, 41 + int(s)) + 0.35 * g.solid_noise(p, 0.6, 43) - 0.5 * ease(18.0, INNER, p[:, 2])
        m += [k.backing(path, LOW, TOP - 4.2, holes), loft.clad(path, LOW, tall, loose, holes, (0.55, 0.95), (0.9, 2.1), (-0.02, 0.10))]
        m += k.tears(path, LOW + 6.6, TOP - 5, 11, lambda s, y: abs(s - along(MID)) > 3.4 or y > FOOT + HIGH + 1.6)
        # 층마다 마루를 걸었던 턱과 부러진 들보
        for z in np.arange(INNER + 2.2, OUTER - 1, 2.35):
            if abs(z - MID) < 3.3:
                continue
            m.append(beam((x - way * 0.4, 69.9, z), (x + way * g.dice.uniform(0.3, 1.5), 69.85, z), 0.36, 0.40, "Dark", detail=1))
    skin = [lime(0.4 - OUTER, -MID - 3.4, FOOT + 0.2, 69.4, 0, 61, 0.24), lime(3.4 - MID, -INNER - 2.2, FOOT - 2.8, 69.4, 0, 63, 0.02), lime(0.4 - OUTER, 3.6 - MID, 70.4, 73.2, 0, 65, 0.10)]
    m += [s.spin(90).move(EAST + 0.13, 0, 0) for s in skin]
    # 홍예와 문의 속살. 벽의 두께를 이룬 돌이다.
    deep, cx = EAST - WEST, (EAST + WEST) / 2
    ribs = np.linspace(0, math.pi / 2, 11)
    for a, c in zip(ribs, ribs[1:]):
        q = (a + c) / 2
        at = (cx, LOW + 6.4 * math.sin(q) + 0.20, INNER + 9.3 * math.cos(q) + 0.12)
        run = math.hypot(9.3 * math.sin(q), 6.4 * math.cos(q)) * (c - a)
        m.append(stone(deep + 0.25, 0.62, run - 0.03, 60, 0.04, 0.12, 6).spin(math.degrees(math.atan2(6.4 * math.cos(q), 9.3 * math.sin(q))), "x").move(*at))
    y, n = FOOT - 0.1, 0
    while y < FOOT + HIGH:
        tall = g.dice.uniform(0.55, 0.8)
        for s in (-1, 1):
            wide = 0.75 if (n + (s > 0)) % 2 else 1.15
            m.append(stone(deep + 0.22, tall - 0.02, wide, 60, 0.03, 0.10, 6).move(cx, y + tall / 2, MID + s * (HALF + wide / 2)))
        y, n = y + tall, n + 1
    for d in (-0.55, 0.55):
        m.append(beam((cx + d, FOOT + HIGH + 0.24, MID - 3.5), (cx + d, FOOT + HIGH + 0.20, MID + 3.5), 0.46, 0.50, "Oak", detail=2))
    m.append(stone(deep + 0.1, 0.5, 2 * HALF + 0.6, 90, 0.03, 0.1, 6).move(cx, FOOT - 0.28, MID))
    y = LOW + 6.8  # 안쪽 끝의 뜯긴 단면
    while y < 69.6:
        tall = g.dice.uniform(0.5, 0.85)
        m.append(stone(deep * g.dice.uniform(0.8, 1.05), tall, g.dice.uniform(0.7, 1.5), 60, 0.06, 0.2, 7).move(cx, y + tall / 2, INNER + g.dice.uniform(-0.1, 0.35)))
        y += tall
    # 추를 매단 까치발과 도르래. 추는 게임이 움직인다.
    z = MID - HALF - 1.35
    m += [beam((cx, 73.0, z), (EAST + 1.2, 73.0, z), 0.30, 0.34, "Oak", detail=1), beam((EAST - 0.1, 71.9, z), (EAST + 0.95, 72.85, z), 0.22, 0.24, "Oak", detail=1), sheave(0.30).spin(90).move(EAST + 0.72, 72.62, z)]
    m += [beam((EAST + 0.2, 66.4, z + s * 0.78), (EAST + 0.2, 72.9, z + s * 0.78), 0.16, 0.16, "Dark", detail=0) for s in (-1, 1)]
    m += hoarding()
    return k.b.sooty(k.weathered(m, 7901, LOW + 6), 7903, 0.0, 0.2)


def hoarding():
    """갱 쪽으로 무너진 가로벽의 끝을 석공들이 목재로 막은 가림벽. 돌벽 속에 박은 도리 넷을 빗장나무로 엮어 내밀었고, 두 낯에 헌 널과 외를 댔다. 끝은 부러졌다."""
    m, rows, root = [], (58.0, 62.4, 66.8, 71.2), INNER + 2.6
    studs = np.linspace(INNER + 0.3, END + 0.35, 5)
    for x, way in ((EAST - 0.28, 1), (WEST + 0.28, -1)):
        for n, y in enumerate(rows):
            m.append(beam((x, y, root), (x, y - 0.05, END - g.dice.uniform(-0.1, 0.9)), 0.34, 0.42, "Oak", detail=2))
        for n, z in enumerate(studs):
            m.append(beam((x, rows[0] - g.dice.uniform(0.2, 0.7), z), (x, rows[-1] + g.dice.uniform(0.3, 1.5), z), 0.28, 0.30, "Oak", (0, 0, 1), 2))
        for a, c in zip(studs, studs[1:]):  # 돌벽에서 끝을 치받치는 빗장나무
            for low, high in zip(rows, rows[1:]):
                m.append(beam((x, low + 0.1, a), (x, high - 0.1, c), 0.20, 0.22, "Dark", detail=1))
        face = x + way * 0.20
        z, bare = INNER + 0.2, 0
        while z > END + 0.1:
            wide = g.dice.uniform(0.30, 0.46)
            for low, high in zip(rows, rows[1:]):  # 칸마다 널을 세워 박았다. 갱 쪽일수록 많이 빠졌다
                if g.dice.random() < 0.05 + 0.16 * (INNER - z) / (INNER - END):
                    continue
                m.append(beam((face, low - g.dice.uniform(0.0, 0.35), z - wide / 2), (face, high + g.dice.uniform(-0.5, 0.25), z - wide / 2 + g.dice.normal(0, 0.03)), wide - 0.02, 0.07, "Dark" if g.dice.random() < 0.4 else "Oak", (1, 0, 0), 1).tint(g.dice.uniform(0.6, 1.0)))
            z -= wide
        for y in (rows[1] + 0.05, rows[2] + 0.05):
            m.append(beam((face + way * 0.08, y, INNER + 0.2), (face + way * 0.08, y - 0.04, END + g.dice.uniform(0.0, 0.6)), 0.24, 0.08, "Dark", (1, 0, 0), 1))
    for y in rows:  # 돌벽에 물린 쇠띠와, 두 낯을 꿴 가로대
        m += [block(0.06, 0.16, 1.7, "Iron").move(x, y, INNER + 0.5) for x in (EAST + 0.02, WEST - 0.02)]
        m += [beam((WEST - 0.15, y + 0.3, z), (EAST + 0.15, y + 0.3, z), 0.20, 0.20, "Dark", detail=0) for z in studs[1::2]]
    return m


def sheave(r):
    """홈이 팬 도르래. z축을 돈다."""
    return join([g.lathe([(-0.08, 0), (-0.08, r), (-0.03, r * 0.84), (0.03, r * 0.84), (0.08, r), (0.08, 0)], "Dark", 18), g.lathe([(-0.14, 0), (-0.14, 0.06), (0.14, 0.06), (0.14, 0)], "Iron", 8)])


# --- 널다리 -----------------------------------------------------------------------

def plank(long=7.6, half=2.7, sunk=0.6):
    """굴대에 얹힌 헌 다리판. x로 길고 들머리가 -x다. 굴대가 원점이고 윗면이 `sunk`다."""
    m, x = [], -long
    while x < long - 0.1:
        wide = min(g.dice.uniform(0.36, 0.52), long - x)
        reach = half - g.dice.uniform(0.0, 0.10)
        m.append(beam((x + wide / 2, sunk - 0.06, -reach), (x + wide / 2, sunk - 0.06, reach - g.dice.uniform(0, 0.08)), wide - 0.02, 0.13, "Dark" if g.dice.random() < 0.3 else "Oak", detail=1).tint(g.dice.uniform(0.7, 1.0)))
        x += wide
    for z in (-2.1, 0.0, 2.1):
        m.append(beam((-long + 0.05, sunk - 0.32, z), (long - 0.05, sunk - 0.32, z), 0.34, 0.38, "Oak", detail=2))
    for z in (-half + 0.12, half - 0.12):  # 양쪽 모서리를 누른 귀틀과 쇠띠
        m.append(beam((-long, sunk + 0.05, z), (long, sunk + 0.05, z), 0.20, 0.14, "Dark", detail=2))
        for x in np.arange(-long + 0.8, long, 1.7):
            m += [block(0.12, 0.62, 0.05, "Iron").move(x, sunk - 0.20, z + math.copysign(0.13, z)), block(0.12, 0.04, 0.30, "Iron").move(x, sunk + 0.13, z)]
    # 찍는 자리: 못 박은 쇠판에 분필로 겹십자를 그었다.
    m += mark(-long + 1.6, sunk + 0.02, 0.0)
    # 들린 끝에 늘어뜨린 치마널과 쇠테
    for z in np.arange(-half + 0.22, half, 0.44):
        m.append(beam((-long + 0.30, sunk - 0.2, z), (-long + 0.30, sunk - 2.1 - g.dice.uniform(-0.05, 0.22), z), 0.42, 0.10, "Dark" if g.dice.random() < 0.4 else "Oak", (1, 0, 0), 1).tint(g.dice.uniform(0.6, 0.95)))
    m += [beam((-long + 0.18, sunk - d, -half), (-long + 0.18, sunk - d, half), 0.16, 0.12, "Dark", detail=1) for d in (0.75, 1.65)]
    m += [block(0.10, 0.30, 2 * half, "Iron").move(long - 0.02, sunk - 0.22, 0)]
    m += [g.lathe([(-3.15, 0), (-3.15, 0.20), (3.15, 0.20), (3.15, 0)], "Iron", 16)] + [g.lathe([(z - 0.16, 0), (z - 0.16, 0.34), (z + 0.16, 0.34), (z + 0.16, 0)], "Dark", 16) for z in (-2.1, 0.0, 2.1)]
    return k.finish(m, 7911, 0.7, soot=0.35)


def mark(x, y, z):
    """내려찍는 자리. 닳은 쇠판과 못, 분필로 그은 둥근 금과 십자."""
    m = [block(1.9, 0.05, 1.9, "Iron").move(x, y, z).tint(1.25, 1.15, 1.0)]
    m += [block(0.10, 0.05, 0.10, "Iron").spin(45).move(x + a, y + 0.04, z + c).tint(0.7) for a in (-0.84, 0.0, 0.84) for c in (-0.84, 0.0, 0.84) if a or c]
    lines = drawn(bow(0, 0, 0.62, 0, 360, 25), 0.0, 0.06, LIME) + drawn([(-0.95, 0), (0.95, 0)], 0.002, 0.05, LIME) + drawn([(0, -0.95), (0, 0.95)], 0.002, 0.05, LIME)
    lines = join(lines)
    lines.m = np.full(len(lines.p), k.BARE)
    return m + [lines.spin(-90, "x").move(x, y + 0.036, z)]


def trip():
    """널의 끝이 치는 걸쇠. 굴대가 원점이고 x로 누운 팔의 한끝에 사슬이 걸린다."""
    m = [beam((-1.3, 0, 0), (1.3, 0, 0), 0.16, 0.20, "Oak", detail=1), block(0.30, 0.28, 0.24, "Iron"), block(0.34, 0.10, 0.34, "Iron").move(1.25, -0.10, 0), v.hoop(0.10, 0.035).move(-1.25, 0.18, 0)]
    m += [block(0.07, 0.26, 0.20, "Iron").move(x, 0, 0) for x in (-0.9, 0.8)]
    return k.finish(m, 7915, 0.4)


def weight():
    """창살을 끌어 올리는 추. 쇠띠로 묶은 다듬은 돌이고 윗고리가 원점이다."""
    m = [stone(1.05, 1.15, 0.95, 160, 0.05, 0.16, 8).move(0, -1.10, 0)]
    m += [block(1.10, 0.09, 1.00, "Iron").move(0, y, 0) for y in (-0.82, -1.38)]
    m += [block(0.10, 1.24, 1.01, "Iron").move(x, -1.10, 0) for x in (-0.28, 0.28)]
    m += [v.hoop(0.16, 0.06).move(0, -0.16, 0), block(0.36, 0.16, 0.30, "Iron").move(0, -0.42, 0), block(0.12, 0.20, 0.10, "Iron").move(0, -0.32, 0)]
    return k.finish(m, 7917, 0.35, soot=0.4)


# --- 매달린 방 --------------------------------------------------------------------

def wheel(z, half_wide, angle=(-135, -45), n=7):
    """방을 감싼 바퀴테의 사분의 하나. 두 겹으로 어긋나게 이은 나무에 쇠를 둘렀다."""
    m = []
    cut = np.radians(np.linspace(*angle, n + 1))
    point = lambda q, r, d=0.0: (r * math.cos(q), r * math.sin(q), z + d)
    for a, c in zip(cut, cut[1:]):
        q = (a + c) / 2
        out = (math.cos(q), math.sin(q), 0)
        m.append(beam(point(a - 0.012, RIM), point(c + 0.012, RIM), 2 * half_wide, 0.80, "Oak", out, 1))
        m.append(beam(point(a - 0.012, RIM + 0.46), point(c + 0.012, RIM + 0.46), 2 * half_wide + 0.08, 0.05, "Iron", out))
        for s in (-1, 1):
            m += [block(0.5, 0.10, 0.03, "Iron").spin(math.degrees(a) + 90, "z").move(*point(a, r, s * (half_wide + 0.01))) for r in (RIM - 0.2, RIM + 0.2)]
    return m


def face(kind):
    """방의 네 면 가운데 하나. 바닥으로 누워 있고 안쪽이 y -10이다. 0은 널을 촘촘히 깔았고 1은 가운데의 널이 뜯겨 외에 바른 회가 드러났다."""
    m, x = [], -10.95
    bare = lambda x: kind == 1 and (abs(x + 2.6) < 1.9 or abs(x - 3.4) < 1.5)
    while x < 10.9:
        wide = min(g.dice.uniform(0.40, 0.56), 10.95 - x)
        c = x + wide / 2
        for a, e in ([(DEEP[0], DEEP[1])] if not bare(c) else [(DEEP[0], -3.1 + g.dice.uniform(-0.2, 0.3)), (1.0 + g.dice.uniform(-0.2, 0.3), DEEP[1])]):
            m.append(beam((c, -ROOM - 0.07, a + 0.02), (c, -ROOM - 0.07, e - g.dice.uniform(0, 0.10)), wide - 0.018, 0.14, "Dark" if g.dice.random() < 0.28 else "Oak", detail=1).tint(g.dice.uniform(0.72, 1.05)))
        x += wide
    if kind:
        for c, half in ((-2.6, 2.0), (3.4, 1.6)):
            m.append(lime(c - half, c + half, -1.2, 3.2, 0, 71 + round(c), 0.20).spin(-90, "x").move(0, -ROOM - 0.12, 0))
            m += [q.spin(-90, "x").move(0, -ROOM - 0.2, 0) for q in laths(c - half, c + half, -1.2, 3.2, 0)]
    for z in (-3.6, -1.0, 1.72):  # 면을 받친 장선. 앞의 것은 끝이 보인다
        for a, e in ((-11.0, 0.3), (-0.3, 11.0)):
            m.append(beam((a, -ROOM - 0.42, z), (e, -ROOM - 0.44, z), 0.42, 0.56, "Oak", detail=2))
    m.append(block(1.4, 0.14, 0.05, "Iron").move(0, -ROOM - 0.43, 1.96))
    m.append(beam((10.5, -10.5, DEEP[0]), (10.5, -10.5, DEEP[1] - 0.02), 0.62, 0.62, "Dark", detail=2))
    for z, d in ((1.55, 0.40), (-4.52, 0.40)):
        m += wheel(z, d)
        for x in (-7.4, 0.0, 7.4):  # 테까지 뻗은 버팀살
            end = -math.sqrt(RIM ** 2 - x * x) + 0.4
            m.append(beam((x, -ROOM - 0.5, z), (x, end, z), 0.36, 0.34, "Oak", (0, 0, 1), 1))
        for a, e in ((-7.2, -0.4), (0.4, 7.2)):
            low = max(abs(a), abs(e)) == abs(a)
            m.append(beam((a if low else e, -ROOM - 0.6, z), (e if low else a, -14.4, z), 0.24, 0.26, "Dark", (0, 0, 1), 1))
    # 걸쇠를 치는 쇠뿔
    m += [block(0.55, 0.9, 0.16, "Iron").move(0, -RIM, 2.0), block(0.24, 0.5, 0.42, "Iron").move(0, -RIM - 0.1, 1.98)]
    # 줄을 거는 고리. 손때 묻은 줄을 감았다
    eye = v_((9.3, -9.3, 1.2))
    ring = [(0.42 * math.cos(q), 0.42 * math.sin(q), 0) for q in np.linspace(0, math.tau, 26)]
    m += [v.hoop(0.42, 0.085).move(*eye), v.rope(v_(ring), 0.075, True).move(*eye).tint(1.5, 1.2, 0.8)]
    m += [beam(eye + (0.2, -0.2, 0.0), (10.4, -10.4, 1.5), 0.16, 0.16, "Iron"), block(0.5, 0.5, 0.08, "Iron").spin(45, "z").move(10.4, -10.4, 1.93)]
    m += mark(8.4, -ROOM + 0.02, -1.0)
    m += [q.spin(-90, "x").move(0, -ROOM + 0.012, 0) for q in drawn([(-10.0, 1.0), (-4.0, 1.0)], 0) + drawn([(-3.6, 1.0), (2.2, 1.0)], 0) + drawn([(2.7, 1.0), (7.2, 1.0)], 0)]  # 널에 튕긴 먹줄
    return k.finish(m, 7921 + kind, 0.8, 8, soot=0.35)


def back():
    """방의 안벽. 세운 기둥 사이에 외를 엮어 회를 발랐고, 석공들이 그 위에 홍예의 본을 먹으로 떴다. 연장은 구를 때 떨어지지 않게 못과 끈으로 매어 두었다."""
    z, m = DEEP[0], []
    m.append(k.dark(20.8, 20.8, 0.12, 0, 0, z - 0.42, 0.10))
    posts = [-10.2, -6.8, -3.4, 3.4, 6.8, 10.2]
    lines = [-10.2, -6.4, -2.4, 2.4, 6.4, 10.2]
    m += [beam((x, -10.4, z - 0.06), (x, 10.4, z - 0.06), 0.36, 0.34, "Oak", (0, 0, 1), 2) for x in posts]
    m += [beam((a - 0.1, y, z - 0.08), (e + 0.1, y, z - 0.08), 0.32, 0.30, "Oak", (0, 1, 0), 1) for y in lines for a, e in zip(posts, posts[1:])]
    n = 0
    for x0, x1 in zip(posts, posts[1:]):
        for y0, y1 in zip(lines, lines[1:]):
            n += 1
            hub = x0 < 0 < x1 and y0 < 0 < y1
            m += laths(x0, x1, y0, y1, z - 0.22)
            if n % 7 == 3:  # 회가 다 떨어져 널로 막은 칸
                for c in np.arange(x0 + 0.35, x1 - 0.1, 0.52):
                    m.append(beam((c, y0 + 0.1, z - 0.12), (c + g.dice.normal(0, 0.03), y1 - g.dice.uniform(0.0, 0.5), z - 0.12), 0.48, 0.07, "Dark" if g.dice.random() < 0.5 else "Oak", (0, 0, 1), 0).tint(g.dice.uniform(0.6, 0.95)))
                continue
            m.append(lime(x0 + 0.1, x1 - 0.1, y0 + 0.1, y1 - 0.1, z - 0.17, 81 + n * 3, 0.62 if hub or 7 < n < 12 else 0.24))
            if n % 5 in (1, 4) and not hub:
                a, e = ((x0 + 0.2, y0 + 0.2), (x1 - 0.2, y1 - 0.2)) if n % 2 else ((x1 - 0.2, y0 + 0.2), (x0 + 0.2, y1 - 0.2))
                m.append(beam((*a, z - 0.10), (*e, z - 0.10), 0.28, 0.20, "Oak", (0, 0, 1), 1))
    # 먹으로 뜬 홍예의 본: 두 겹의 테와 이맛돌의 금, 재어 나눈 살
    face_ = z - 0.075
    for r in (2.55, 3.25):
        m += drawn(bow(0, -6.0, r, 4, 176, 30), face_, 0.045)
    m += [q for a in np.arange(12, 176, 15.2) for q in drawn([(r * math.cos(math.radians(a)), -6.0 + r * math.sin(math.radians(a))) for r in (2.55, 3.25)], face_, 0.035)]
    m += drawn([(-3.3, -6.0), (3.3, -6.0)], face_, 0.03) + drawn([(0, -6.3), (0, -2.6)], face_, 0.025) + drawn(bow(-5.0, 4.4, 1.2, 0, 360, 26), face_, 0.03) + drawn([(-6.4, 4.4), (-3.6, 4.4)], face_, 0.025) + drawn([(-5.0, 2.8), (-5.0, 6.0)], face_, 0.025)
    # 굴대통: 쇠를 두른 통나무 바퀴와 여덟 살
    m += [g.lathe([(z - 0.4, 0), (z - 0.4, 1.35), (z + 0.30, 1.35), (z + 0.34, 1.25), (z + 0.34, 0)], "Oak", 28)]
    m += [g.lathe([(z + a, 1.36), (z + a, 1.42), (z + a + 0.10, 1.42), (z + a + 0.10, 1.36)], "Iron", 28) for a in (-0.05, 0.18)]
    m += [g.lathe([(z + 0.3, 0), (z + 0.3, 0.55), (z + 0.62, 0.55), (z + 0.70, 0.44), (z + 0.70, 0)], "Iron", 20)]
    for q in np.arange(8) * math.pi / 4 + math.pi / 8:
        c, s = math.cos(q), math.sin(q)
        m.append(beam((1.2 * c, 1.2 * s, z + 0.05), (3.6 * c, 2.6 * s if abs(s) > 0.5 else 3.3 * s, z + 0.05), 0.30, 0.26, "Oak", (0, 0, 1), 1))
    # 시렁과 연장
    for x0, x1, y in ((3.7, 6.5, -4.7), (-6.5, -3.7, -8.0), (7.1, 9.9, 0.4)):
        m.append(beam((x0, y, z + 0.18), (x1, y - 0.03, z + 0.18), 0.44, 0.07, "Oak", detail=1))
        m += [beam((x, y - 0.42, z + 0.02), (x, y - 0.04, z + 0.34), 0.08, 0.08, "Dark") for x in (x0 + 0.3, x1 - 0.3)]
        x = x0 + 0.25
        while x < x1 - 0.3:
            w, h = g.dice.uniform(0.18, 0.5), g.dice.uniform(0.16, 0.42)
            m.append((block(w, h, 0.28, "Dark" if g.dice.random() < 0.6 else "Oak") if g.dice.random() < 0.6 else k.b.turned([(-h / 2, 0), (-h / 2, w * 0.4), (h / 3, w * 0.45), (h / 2, w * 0.25), (h / 2, 0)], "Brass", 12)).move(x + w / 2, y + 0.04 + h / 2, z + 0.16).tint(g.dice.uniform(0.6, 1.0)))
            x += w + g.dice.uniform(0.04, 0.22)
        m.append(v.rope(np.stack([np.linspace(x0, x1, 12), y + 0.22 - 0.05 * np.sin(np.linspace(0, math.pi, 12)), np.full(12, z + 0.38)], -1), 0.018).tint(0.9, 0.78, 0.58))  # 떨어지지 않게 두른 끈
    m += [coil(-8.5, -3.2, z + 0.16, 0.62), coil(-8.0, 1.6, z + 0.16, 0.48), coil(8.4, 5.6, z + 0.16, 0.58), coil(4.4, 1.9, z + 0.16, 0.42)]
    for x, y, h in ((5.2, 1.9, 1.5), (5.8, 1.9, 1.7), (6.3, 1.9, 1.3)):  # 끌과 메
        m += [beam((x, y, z + 0.12), (x + 0.05, y - h, z + 0.12), 0.05, 0.05, "Oak"), block(0.30, 0.16, 0.16, "Iron").move(x, y - 0.05, z + 0.12)]
    # 곱자와 본뜬 널
    m += [beam((-9.6, -5.4, z + 0.1), (-9.6, -8.6, z + 0.1), 0.18, 0.05, "Oak", (0, 0, 1)), beam((-9.7, -8.6, z + 0.1), (-7.4, -8.6, z + 0.1), 0.18, 0.05, "Oak", (0, 0, 1))]
    arc = bow(8.4, -9.4, 2.4, 55, 125, 9)
    m += [beam((*a, z + 0.10), (*e, z + 0.10), 0.34, 0.06, "Oak", (0, 0, 1)).tint(1.15, 1.05, 0.85) for a, e in zip(arc, arc[1:])]
    return k.finish(m, 7931, 0.9, 8, soot=0.4)


def cradle():
    """구르는 방을 받친 것. 뒤의 굴대는 아성의 벽에 박혔고, 바퀴테는 옛 마루에 세운 네 굴림대에 얹혔다."""
    x, y, z = AXLE
    m = [g.lathe([(-34.6, 0), (-34.6, 0.52), (z + DEEP[0] - 0.3, 0.52), (z + DEEP[0] - 0.3, 0)], "Oak", 20).move(x, y, 0)]
    m += [g.lathe([(q, 0.53), (q, 0.60), (q + 0.16, 0.60), (q + 0.16, 0.53)], "Iron", 20).move(x, y, 0) for q in (-33.2, -31.0, -28.9)]
    m += [stone(2.6, 0.7, 1.3, 90, 0.05, 0.14, 7).move(x, y + s, -33.7) for s in (-0.95, 0.95)] + [stone(0.8, 1.4, 1.3, 80, 0.05, 0.14, 7).move(x + s, y, -33.7) for s in (-1.05, 1.05)]
    for s in (-1, 1):
        q = s * 5.87
        m += [beam((q, 51.25, -33.9), (q, 51.2, -21.3), 0.52, 0.56, "Oak", detail=2), beam((q, 46.8, -33.9), (q, 50.9, -23.8), 0.40, 0.42, "Dark", detail=2)]
        for at in (z + 1.55, z - 4.52):
            for d in (-0.62, 0.62):
                m += [beam((q - 0.95, 51.4, at + d), (q - 0.08, 53.5, at + d), 0.26, 0.28, "Oak", (0, 0, 1), 1), beam((q + 0.95, 51.4, at + d), (q + 0.08, 53.5, at + d), 0.26, 0.28, "Oak", (0, 0, 1), 1), block(0.40, 0.34, 0.14, "Iron").move(q, 53.25, at + d)]
        m.append(beam((-6.6, 51.65, z + 1.5 * s - 1.4), (6.6, 51.65, z + 1.5 * s - 1.4), 0.36, 0.36, "Dark", detail=1))
    return k.finish(m, 7941, 1.0, 10, soot=0.3)


def roller():
    """바퀴테를 받치는 굴림대. z축을 돈다."""
    m = [g.lathe([(-0.44, 0), (-0.44, 0.70), (-0.40, 0.74), (0.40, 0.74), (0.44, 0.70), (0.44, 0)], "Dark", 22), g.lathe([(-0.72, 0), (-0.72, 0.10), (0.72, 0.10), (0.72, 0)], "Iron", 10)]
    m += [g.lathe([(q, 0.74), (q, 0.78), (q + 0.10, 0.78), (q + 0.10, 0.74)], "Iron", 22) for q in (-0.36, 0.26)]
    m += [block(1.1, 0.12, 0.03, "Iron").spin(a, "z").move(0, 0, 0.45) for a in (0, 90)]
    return k.finish(m, 7945, 0.6, 8)


# --- 윗길의 회랑 -------------------------------------------------------------------

HIGHWAY = [(-13.2, -20.5), (-16.5, -20.0), (-19.5, -20.1), (-23.0, -20.3), (34.0 * math.cos(math.radians(145)), -34.0 * math.sin(math.radians(145)))]  # `court::parts`의 윗길


def highway():
    """`sim::glass::curve`와 같은 굽은 길을 회랑의 어귀부터 문까지 고르게 나눈 것."""
    p, out = v_(HIGHWAY), []
    for i in range(1, 4):
        a, b_, c, d = p[i - 1], p[i], p[i + 1], p[i + 2] if i + 2 < 5 else 2 * p[4] - p[3]
        for t in np.arange(0, 1, 0.02):
            out.append((b_ * 2 + (c - a) * t + (a * 2 - b_ * 5 + c * 4 - d) * t * t + (b_ * 3 - a - c * 3 + d) * t ** 3) / 2)
    out = v_([q for q in out if q[0] <= MOUTH] + [p[4]])
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(out, axis=0), axis=1))])
    s = np.linspace(0, run[-1], 6)
    return np.stack([np.interp(s, run, out[:, q]) for q in (0, 1)], 1)


def hall():
    """벽에 매달린 헌 회랑. 북쪽은 외에 회를 바른 벽이고, 갱 쪽은 살창이라 빛이 든다. 지붕널은 군데군데 빠졌다."""
    road, m = highway(), []
    way = np.gradient(road, axis=0)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    side = np.stack([way[:, 1], -way[:, 0]], 1)  # 서쪽으로 가는 사람의 오른손, 북쪽
    at = lambda n, by, y: v_((road[n][0] + side[n][0] * by, LEDGE + y, road[n][1] + side[n][1] * by))
    last = len(road) - 1
    for n in range(len(road)):
        for s in (-1, 1):
            m.append(beam(at(n, s * HALL, -0.5), at(n, s * HALL, EAVE), 0.30, 0.30, "Oak", (1, 0, 0), 2))
            m.append(beam(at(n, s * HALL, EAVE - 1.2), at(n, s * (HALL - 1.0), EAVE + 0.05), 0.16, 0.18, "Oak", detail=0))  # 귀에 댄 버팀
            m.append(beam(at(n, s * (HALL + 0.62), EAVE - 0.18), at(n, 0, RIDGE - 0.12), 0.22, 0.24, "Oak", detail=1))
        m.append(beam(at(n, -HALL - 0.3, EAVE + 0.05), at(n, HALL + 0.3, EAVE + 0.05), 0.26, 0.30, "Oak", detail=1))
        m.append(beam(at(n, 0, EAVE), at(n, 0, RIDGE - 0.2), 0.20, 0.20, "Oak", (1, 0, 0), 0))
    for n in range(last):
        a, e = at(n, 0, 0), at(n + 1, 0, 0)
        long, turn = np.linalg.norm(e - a), math.degrees(math.atan2(-(e - a)[2], (e - a)[0]))  # 칸의 x가 길을 따른다
        put = lambda q, by: q.spin(turn).move(*((a + e) / 2 + v_((side[n][0], 0, side[n][1])) * by))
        for s in (-1, 1):
            for y, tall in ((-0.10, 0.30), (EAVE - 0.05, 0.28)):
                m.append(beam(at(n, s * HALL, y), at(n + 1, s * HALL, y), 0.26, tall, "Oak", detail=1))
        # 북쪽: 외와 회
        wall = laths(-long / 2, long / 2, 0.05, EAVE - 0.1, -0.08) + [lime(-long / 2 + 0.1, long / 2 - 0.1, 0.05, EAVE - 0.15, -0.02, 201 + n * 5, (0.30, 0.02, 0.36, 0.12, 0.30)[n])]
        if n % 2:
            wall += [beam((-long / 2 + 0.2, 0.2, 0.0), (long / 2 - 0.2, EAVE - 0.3, 0.0), 0.20, 0.16, "Oak", (0, 0, 1), 1)]
        m.append(put(join(wall), HALL).move(0, 0, 0))
        m.append(put(join([k.dark(long, EAVE, 0.10, 0, EAVE / 2, -0.20, 0.30)] + laths(-long / 2, long / 2, 0.05, EAVE - 0.1, -0.28)), HALL))
        # 갱 쪽: 허리널과 살창
        low = [beam((x, 0.0, 0), (x + g.dice.normal(0, 0.02), 1.18 - g.dice.uniform(0, 0.05), 0), 0.30, 0.07, "Dark" if g.dice.random() < 0.4 else "Oak", (0, 0, 1), 0).tint(g.dice.uniform(0.6, 0.95)) for x in np.arange(-long / 2 + 0.2, long / 2, 0.32)]
        low += [beam((-long / 2, 1.22, 0), (long / 2, 1.22, 0), 0.20, 0.14, "Oak", detail=0)]
        low += [beam((x, 1.25, 0), (x, EAVE - 0.2, 0), 0.07, 0.07, "Dark", (0, 0, 1), 0) for x in np.arange(-long / 2 + 0.3, long / 2 - 0.1, 0.34) if g.dice.random() > 0.12]
        low += [beam((-long / 2, y, 0.02), (long / 2, y, 0.02), 0.07, 0.06, "Dark", detail=0) for y in (2.2, 3.2)]
        m.append(put(join(low), -HALL))
        # 지붕널
        for s in (-1, 1):
            for row, q in enumerate(np.linspace(0.02, 0.98, 8)):
                by, y = (HALL + 0.75) * (1 - q), EAVE - 0.22 + (RIDGE - EAVE + 0.32) * q
                for c in np.arange(-long / 2, long / 2 - 0.1, 0.55):
                    if g.dice.random() < 0.07:
                        continue
                    w = min(0.55, long / 2 - c)
                    slope = math.degrees(math.atan2(RIDGE - EAVE + 0.32, HALL + 0.75))
                    m.append(put(block(w - 0.015, 0.045, 0.52, "Dark" if g.dice.random() < 0.5 else "Oak").spin(slope * -s + g.dice.normal(0, 1.5), "x").move(c + w / 2 + g.dice.normal(0, 0.01), y + 0.10 + 0.02 * g.dice.random(), 0).tint(g.dice.uniform(0.55, 0.95)), s * by))
    m.append(beam(at(0, 0, RIDGE), at(last, 0, RIDGE), 0.24, 0.28, "Oak", detail=2))
    # 박공
    for x in np.arange(-HALL + 0.2, HALL, 0.36):
        m.append(beam(at(0, x, EAVE + 0.2), at(0, x, EAVE + 0.2 + (RIDGE - EAVE - 0.4) * (1 - abs(x) / (HALL + 0.4))), 0.34, 0.07, "Dark" if g.dice.random() < 0.4 else "Oak", (way[0][0], 0, way[0][1]), 0).tint(g.dice.uniform(0.6, 0.9)))
    # 문틀과 회랑 사이를 메운 돌기둥. 아성의 벽에 물려 쌓았고, 밑은 벽으로 물러나는 받침돌이다.
    turn = math.degrees(math.atan2(-way[last][0], -way[last][1]))
    for s in (-1, 1):
        pier, y, n = [], -4.2, 0
        while y < 6.7:
            tall = g.dice.uniform(0.42, 0.74)
            deep = 1.9 - (0.36 * (3 - n) if n < 3 else 0.0) - (0.30 * (y - 5.4) if y > 5.4 else 0.0)
            cut = g.dice.uniform(-0.45, 0.45) if n % 3 else 1.1
            for a, e in ((-1.14, cut), (cut, 1.14)):
                if e - a > 0.1:
                    pier.append(stone(e - a - 0.02, tall - 0.02, deep + g.dice.uniform(-0.06, 0.06), 60, 0.04, 0.13, 7).move((a + e) / 2, y + tall / 2, -deep / 2))
            y, n = y + tall, n + 1
        pier += [lime(-1.0, 1.0, 1.9, 5.3, 0.05, 251 + s, 0.42)]
        c = at(last, s * (HALL + 1.0), 0) - v_((way[last][0], 0, way[last][1])) * 0.62
        m.append(join(pier).spin(turn).move(*c))
    return k.finish(m, 7951, 0.8, 8, soot=0.3)


def frame():
    """회랑의 어귀에 선 추틀. 두 기둥 사이로 창살이 오르내리고 꼭대기에 도르래 둘과 걸쇠의 굴대가 있다. 창살의 가운데(발치)가 아성의 축에서 (-17.6, 64, -20.05)이다."""
    x, z, top, m = -17.6, -20.05, 78.2, []
    for s in (-1, 1):
        m.append(beam((x, LEDGE - 2.6, z + s * 2.12), (x, top + 0.5, z + s * 2.12), 0.40, 0.40, "Oak", (1, 0, 0), 2))
        m.append(beam((x - 0.1, LEDGE - 2.4, z + s * 2.12), (-24.0, LEDGE - 6.4, z + s * 1.4 - 4.5), 0.30, 0.32, "Dark", detail=1))
        m.append(beam((x - 0.1, top - 0.6, z + s * 2.12), (-23.6, 73.2, -25.6 + s * 0.8), 0.28, 0.30, "Oak", detail=1))
    for y in (LEDGE + 4.75, 72.6, top):
        m.append(beam((x + 0.36, y, z - 2.5), (x + 0.36, y, z + 3.4), 0.30, 0.34, "Oak", detail=1))
    m += [beam((x, 73.0, z - 2.1), (x, top - 0.2, z + 2.0), 0.20, 0.22, "Dark", (1, 0, 0), 1)]
    m += [sheave(0.34).spin(90).move(x, top + 0.55, q) for q in (z, -17.0)] + [block(0.5, 0.12, 0.3, "Iron").move(x, top + 0.22, q) for q in (z, -17.0)]
    # 추가 타고 내리는 두 살
    m += [beam((x + d, 70.2, -16.9), (x + d, top - 0.1, -16.9), 0.14, 0.16, "Dark", (0, 0, 1), 1) for d in (-0.72, 0.72)]
    m += [beam((x - 0.8, 70.2, -16.9), (x + 0.8, 70.2, -16.9), 0.2, 0.2, "Oak"), beam((x, 70.2, -17.0), (x, 69.4, -17.95), 0.2, 0.2, "Oak")]
    # 걸쇠의 굴대
    m += [block(0.5, 0.6, 0.5, "Iron").move(-17.15, 77.6, -22.0), g.lathe([(-0.5, 0), (-0.5, 0.10), (0.5, 0.10), (0.5, 0)], "Iron", 10).move(-17.0, 77.6, -21.8)]
    return k.finish(m, 7961, 0.9, 8, soot=0.3)


def pawl():
    """방의 쇠뿔이 쳐올리는 걸쇠. 굴대가 원점이고 팔이 x로 뻗어 끝이 갈고리다. 꼬리에 추의 고리를 문 사슬이 걸린다."""
    m = [beam((-1.5, 0.05, 0), (3.6, 0, 0), 0.26, 0.32, "Oak", detail=2), block(0.36, 0.42, 0.34, "Iron")]
    m += [block(0.5, 0.40, 0.30, "Iron").move(3.6, -0.05, 0), block(0.22, 0.42, 0.28, "Iron").move(3.72, -0.36, 0)] + [block(0.08, 0.38, 0.31, "Iron").move(q, 0.01, 0) for q in (-1.1, 1.0, 2.3)]
    m += [v.hoop(0.12, 0.04).move(-1.42, 0.28, 0)]
    return k.finish(m, 7965, 0.5)


def chalk():
    """난간길의 마루에 분필로 그린 것: 덩굴을 던질 사람의 두 발자국과, 고리 쪽을 가리키는 금."""
    out = []
    for s in (-1, 1):
        sole = [(0.13 * math.cos(q) * (1.0 if math.sin(q) > 0 else 0.8), 0.24 * math.sin(q)) for q in np.linspace(0, math.tau, 15)]
        out += drawn([(x + s * 0.24, y) for x, y in sole], 0.0, 0.045, LIME)
    out += drawn(bow(0, 0, 0.72, 0, 360, 25), 0.0, 0.05, LIME) + drawn([(0, 0.85), (0, 1.75)], 0, 0.06, LIME) + drawn([(-0.26, 1.42), (0, 1.80), (0.26, 1.42)], 0, 0.06, LIME)
    m = join(out)
    m.m = np.full(len(m.p), k.BARE)
    return m.spin(-90, "x")


MODELS = {
    "CouCross": cross, "CouLeaf": plank, "CouTrip": trip, "CouWeight": weight,
    "CouFace0": lambda: face(0), "CouFace1": lambda: face(1), "CouBack": back, "CouCradle": cradle, "CouRoller": roller,
    "CouHall": hall, "CouFrame": frame, "CouPawl": pawl, "CouChalk": chalk,
}

if __name__ == "__main__":
    well.PIPES = ()
    keep_ = k.build
    keep_(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
