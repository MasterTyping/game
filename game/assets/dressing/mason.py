"""온실의 방마다 놓인 상자에 돌을 쌓는다. 윗면에는 판석과 턱돌을, 옆면에는 돌벽을, 허공에 뜬 밑면에는 무너진 속돌을 붙인다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/mason.py -- \\
    game/assets/dressing/mason.glb [미리보기.png] [만들 모형 이름 ...]

상자의 목록 mason.json은 `STONES=1 cargo test -p sim the_masonry_follows_the_layout`이 배치에서 적는다. 좌표는 방의 한가운데에서 잰다.
"""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
sys.path.insert(0, str(Path(__file__).parent))
from falls import OLD, WET, BRASS, crescent, ring, split
from gothic import *
from kit import rock, solid, worn
from mathutils import Quaternion

ROOMS = json.loads((Path(__file__).parent / "mason.json").read_text())


class Slab:
    def __init__(self, row):
        self.at, self.half = Vector(row[:3]), Vector(row[3:6])
        self.turn = Quaternion((row[9], *row[6:9])).to_matrix()
        self.back = self.turn.transposed()

    def holds(self, p, by=0.0):
        q = self.back @ (p - self.at)
        return all(abs(q[k]) < self.half[k] + by for k in range(3))

    def spot(self, x, y, z):
        return self.at + self.turn @ Vector((x, y, z))


def chip(m, frame, at, w, h, d, colors, shade, bevel=0.03):
    """frame의 두 축을 따라 놓고 셋째 축으로 d만큼 나온 돌. 뒤와 줄눈 속은 보이지 않아 비운다."""
    u, v, n = frame
    b = min(bevel, w * 0.2, h * 0.2)
    j = lambda: random.uniform(-0.012, 0.012)
    low = [(-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2)]
    points = [at + u * x + v * y - n * 0.09 for x, y in low]
    points += [at + u * (x - math.copysign(b, x) + j()) + v * (y - math.copysign(b, y) + j()) + n * (d + random.uniform(-0.014, 0.014)) for x, y in low]
    m.add(bent([tuple(p) for p in points], [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)] + [(4, 5, 6, 7)]), colors, shade=shade)


def face(m, slabs, s, n, u, v, tall, wide, colors, top=False, shade=1.0, kerb=True, sunk=9.0):
    """상자의 한 면. n, u, v는 상자의 축에 부호를 붙인 것이고, u × v = n이다."""
    size = lambda a: sum(abs(a[k]) * s.half[k] for k in range(3))
    [N, U, V] = [s.turn @ a for a in (n, u, v)]
    hn, hu, hv = size(n), size(u), size(v)
    if min(hu, hv) < 0.08:
        return
    others = [o for o in slabs if o is not s and (o.at - s.at).length < o.half.length + s.half.length + 0.5]
    # 단단한 면만 잇는다. 윗면이 거의 같은 이웃과는 이어진 바닥이다.
    shut = lambda p: any(o.holds(p) for o in others)
    base = s.at + N * hn
    frame = (U, V, N)
    if not top:
        deep = min(2 * hv, sunk)
        rows = max(1, round(deep / tall))
        step = deep / rows
        for j in range(rows):
            y = hv - (j + 0.5) * step
            cuts = split(-hu, hu, max(1, round(2 * hu / wide)), 0.018) if j % 2 else split(-hu, hu, max(1, round(2 * hu / wide + 0.45)), 0.018)
            for a, b in cuts:
                p = base + U * (a + b) / 2 + V * y
                if b - a > 0.06 and not shut(p + N * 0.1):
                    trim = j == 0 and kerb
                    chip(m, frame, p, b - a, step - 0.016, random.uniform(0.04, 0.09) if trim else random.uniform(-0.015, 0.045), TRIM if trim or random.random() < 0.07 else colors, shade * random.uniform(0.78, 1.08) * (1 - 0.035 * min(j, 12)))
        return
    # 드러난 가장자리에는 턱돌을 두르고, 그 안을 판석으로 채운다.
    lip = min(0.5, hu * 0.45, hv * 0.45)
    level = lambda p: any(o.holds(p + N * -0.35) for o in others) and not shut(p + N * 0.6)
    def edge(a, at, way, long, out):
        for lo, hi in split(-long, long, max(1, round(long * 2 / 1.25)), 0.02):
            p = at + way * (lo + hi) / 2
            if level(p + out * (lip * 0.5 + 0.12)) or shut(p + N * 0.1):
                continue
            chip(m, frame, p, hi - lo if a else lip - 0.01, lip - 0.01 if a else hi - lo, random.uniform(-0.012, 0.018), TRIM, random.uniform(0.9, 1.12), 0.045)
            taken.append(((lo, hi) if a else at_u, at_v if a else (lo, hi)))
    taken = []
    for sign in (-1, 1):
        at_v = tuple(sorted((sign * hv, sign * (hv - lip))))
        at_u = None
        edge(True, base + V * sign * (hv - lip / 2), U, hu, V * sign)
        at_u = tuple(sorted((sign * hu, sign * (hu - lip))))
        edge(False, base + U * sign * (hu - lip / 2), V, hv, U * sign)
    rows = split(-hv, hv, max(1, round(2 * hv / 1.05)), 0.0)
    for lo, hi in rows:
        for a, b in split(-hu, hu, max(1, round(2 * hu / random.uniform(1.15, 1.6))), 0.0):
            # 턱돌과 겹친 만큼 잘라 낸다.
            x0, x1, y0, y1 = a, b, lo, hi
            for (p0, p1), (q0, q1) in taken:
                if p1 - p0 > q1 - q0 or q1 - q0 < lip + 0.01:
                    if min(x1, p1) - max(x0, p0) > 0.05 and min(y1, q1) - max(y0, q0) > 0:
                        if q0 < -hv + 0.01: y0 = max(y0, q1)
                        elif q1 > hv - 0.01: y1 = min(y1, q0)
                if q1 - q0 > p1 - p0 or p1 - p0 < lip + 0.01:
                    if min(y1, q1) - max(y0, q0) > 0.05 and min(x1, p1) - max(x0, p0) > 0:
                        if p0 < -hu + 0.01: x0 = max(x0, p1)
                        elif p1 > hu - 0.01: x1 = min(x1, p0)
            if x1 - x0 < 0.12 or y1 - y0 < 0.12:
                continue
            p = base + U * (x0 + x1) / 2 + V * (y0 + y1) / 2
            first = slabs.index(s)
            # 이웃과 겹친 데는 먼저 깐 쪽만 남긴다. 귀퉁이까지 다 덮인 돌만 빼야 틈이 벌어지지 않는다.
            under = lambda q: any(o.holds(q + N * 0.08) or (slabs.index(o) < first and o.holds(q - N * 0.1) and not o.holds(q + N * 0.3)) for o in others)
            if all(under(p + U * (x1 - x0) * i * 0.44 + V * (y1 - y0) * j * 0.44) for i, j in ((0, 0), (1, 1), (1, -1), (-1, 1), (-1, -1))):
                continue
            chip(m, frame, p, x1 - x0 - 0.018, y1 - y0 - 0.018, random.uniform(-0.05, -0.008), TRIM if random.random() < 0.16 else colors, shade * random.uniform(0.74, 1.08))


def hang(m, slabs, s):
    """허공에 뜬 밑면에서 가운데로 갈수록 깊이 남은 속돌."""
    hx, hy, hz = s.half
    if s.turn[1][1] < 0.8 or min(hx, hz) < 0.9:
        return
    nx, nz = max(1, round(hx * 2 / 1.5)), max(1, round(hz * 2 / 1.5))
    for i in range(nx):
        for k in range(nz):
            x, z = -hx + 2 * hx * (i + random.uniform(0.3, 0.7)) / nx, -hz + 2 * hz * (k + random.uniform(0.3, 0.7)) / nz
            p = s.spot(x, -hy, z)
            if any(o.holds(p + Vector((0, -0.5, 0))) for o in slabs if o is not s):
                continue
            near = min(hx - abs(x), hz - abs(z))
            tall = random.uniform(0.6, 1.0) * min(0.5 + near * 0.85, 3.0)
            m.add(rock(random.uniform(1.3, 2.0), tall, random.uniform(1.3, 2.0), 1, 8, sink=0.0), WET, tuple(p + Vector((0, 0.15, 0))), (180, random.uniform(0, 360), 0), shade=0.9)


def scree(m, slabs, s, count):
    """윗면의 구석에 떨어져 있는 돌조각"""
    hx, hy, hz = s.half
    for _ in range(count):
        side = random.random() < 0.5
        x = random.uniform(-hx, hx) if side else random.choice((-1, 1)) * (hx - random.uniform(0.1, 0.5))
        z = random.choice((-1, 1)) * (hz - random.uniform(0.1, 0.5)) if side else random.uniform(-hz, hz)
        p = s.spot(x, hy, z)
        size = random.uniform(0.1, 0.3)
        if not any(o.holds(p + Vector((0, 0.1, 0))) for o in slabs if o is not s):
            m.add(rock(size * 1.4, size, size, 1, 7), OLD, tuple(p - Vector((0, 0.03, 0))), (0, random.uniform(0, 360), 0))


X, Y, Z = Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1))


def build(m, name="", part=0, rows=None, loose=True, high=0.0, sunk=9.0, hung=True):
    """방을 서쪽부터 나눈 `part`번째 토막. 원점은 토막의 가운데에서 `high`만큼 위다. 이웃한 토막의 상자도 가려진 면을 가리는 데 쓴다."""
    room = ROOMS[name] if name else {"long": 99.0, "parts": 1, "boxes": rows}
    wide = room["long"] / room["parts"]
    middle = wide * (part + 0.5) - room["long"] / 2
    slabs = [Slab([row[0] - middle, row[1] - high, *row[2:]]) for row in room["boxes"]]
    for s in slabs:
        if room["parts"] > 1 and not -wide / 2 <= s.at.x < wide / 2:
            continue
        core = [s.spot(*(c * (h - 0.1) for c, h in zip(corner, s.half))) for corner in ((-1, -1, -1), (1, -1, -1), (1, 1, -1), (-1, 1, -1), (-1, -1, 1), (1, -1, 1), (1, 1, 1), (-1, 1, 1))]
        m.add(solid([tuple(p) for p in core], [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (2, 3, 7, 6), (1, 2, 6, 5), (0, 3, 7, 4)]), WET, shade=0.6)
        slim = min(s.half.x, s.half.z) < 0.9 and s.half.y > 1.0
        face(m, slabs, s, Y, Z, X, 0, 0, TRIM if slim else OLD, top=True)
        for n, u in ((X, -Z), (-X, Z), (Z, X), (-Z, -X)):
            face(m, slabs, s, n, u, Y, 0.56, 1.25, OLD if s.half.y > 0.8 else TRIM, sunk=sunk)
        if hung and not slim and s.half.y < 3.0 and s.at.y + high - s.half.y > -2.2:
            hang(m, slabs, s)
        if loose and not slim:
            scree(m, slabs, s, round(s.half.x * s.half.z * 0.12))


# ---- 달의 눈금판

def moon(m):
    build(m, "Moon")
    c = (0.0, 0.0, 0.0)
    # 가운데 단과 둘레에 박은 놋쇠 고리와 달의 모양
    for r, w, y in ((3.9, 0.06, 0.02), (3.4, 0.03, 0.02), (10.75, 0.07, 0.02), (13.2, 0.04, 0.02), (14.0, 0.06, 0.92)):
        m.add(ring(r, w, 0.03, 72, -0.03), BRASS, (c[0], y, c[2]), shade=1.15)
    for k in range(48):
        a = math.tau * k / 48
        long = 0.9 if k % 6 == 0 else 0.42
        m.add(cube(long, 0.05, 0.07, 0), BRASS, (c[0] + (11.0 + long / 2) * math.cos(a), -0.012, -(11.0 + long / 2) * math.sin(a)), (0, math.degrees(a), 0), shade=1.15)
    for k in range(8):
        a = math.tau * (k + 0.5) / 8
        for q, r in ((2.6, 0.34),):
            crescent(m, (c[0] + q * math.cos(a), 0.0, -q * math.sin(a)), r, math.degrees(a))


    rotunda(m)


# hall/mod.rs의 CUT과 같은 차례다. 무너진 원형 벽이 쪽마다 남은 높이의 비율이고, 북쪽부터 서쪽으로 돈다.
CUT = (1.0, 0.93, 1.0, 0.6, 0.47, 0.8, 1.0, 1.0, 0.87, 1.0, 0.7, 1.0, 1.0, 0.47, 0.4, 0.73)


def rotunda(m):
    """눈금판을 두른 원형 벽. 껍데기 앞에 기둥과 막힌 홍예를 붙이고, 무너진 벽머리에 두꺼운 속돌을 드러낸다. 화면에 가까운 남쪽은 허리 높이만 남았다."""
    far, floor = 17.8, 0.9
    wide = far * math.tan(math.pi / 16)
    def put(bm, colors, n, u, y, r, shade=1.0, lean=0.0, spin=0.0):
        a = math.pi / 2 + n * math.tau / 16
        x, z = r * math.cos(a) + u * math.sin(a), -r * math.sin(a) + u * math.cos(a)
        m.add(bm, colors, (x, y, z), (0, math.degrees(a) - 90 + spin, lean), shade=shade)
    for n in range(16):
        low = n in (7, 8, 9)
        door = n in (4, 12)
        top = 15.0 * CUT[n]
        if low:
            # 허물어진 난간. 안팎이 다 보이므로 통째로 쌓는다.
            y, j = -3.0, 0
            while y < 2.6:
                for a, b in split(-wide - 0.5, wide + 0.5, 5 + j % 2, 0.02):
                    if y < floor or random.random() < 1.5 - (y - floor) * 0.75:
                        put(worn(cube(b - a, 0.58, 1.5, 0.05), 0.03, 4), OLD if y < 1.4 else TRIM, n, (a + b) / 2, y + 0.29, far + 0.75 + random.uniform(-0.06, 0.06), random.uniform(0.7, 1.0), spin=random.uniform(-1.5, 1.5))
                y, j = y + 0.6, j + 1
            continue
        # 벽머리의 두꺼운 속돌. 위에서 내려다보면 벽이 종이가 아니라 돌더미다.
        for k in range(3):
            for a, b in split(-wide - 0.2, wide + 0.2, 6, 0.03):
                if k and random.random() < 0.3 + k * 0.25:
                    continue
                put(worn(cube(b - a, 0.62, 1.7 - k * 0.3, 0.06), 0.05, 3), OLD, n, (a + b) / 2, top - 0.25 + k * 0.58, far + 0.72, random.uniform(0.7, 1.0), random.uniform(-3, 3), random.uniform(-3, 3))
        # 발치의 굽과 허리띠
        for y, h, d in ((floor + 0.22, 0.46, 0.34), (floor + 0.6, 0.3, 0.2), (min(top - 0.8, 8.6), 0.34, 0.36)):
            for a, b in split(-wide, wide, 4, 0.02):
                if not (door and abs((a + b) / 2) < 2.6 and y < 5):
                    put(cube(b - a, h, d, 0.04), TRIM, n, (a + b) / 2, y, far - d / 2, random.uniform(0.85, 1.1))
        # 막힌 홍예. 두 겹의 홍예돌 속이 어둡게 꺼진다.
        half, spring = (2.75, 4.6) if door else (2.3, 4.2)
        if top > 8.5 or door:
            for grow, deep, colors in ((0.0, 0.26, OLD), (0.4, 0.42, TRIM)):
                path = arch(half + grow, floor + 0.7, spring + floor, (half + grow) * 1.25, 6, 5)
                for bm in stones(path, 0.0, 0.38, deep):
                    put(bm, colors, n, 0.0, 0.0, far, random.uniform(0.8, 1.1))
        if door:
            for bm in stones(arch(2.35, 5.2, 5.2, 2.9, 5, 1), 0.0, 0.3, 0.3):
                put(bm, BRASS, n, 0.0, 0.0, far, 0.8)
    # 모퉁이의 묶음기둥. 이웃한 벽에서 낮은 쪽보다 조금 위까지 섰다.
    for n in range(16):
        if n in (7, 8):
            continue
        a = n + 0.5
        high = 15.0 * min(CUT[n], CUT[(n + 1) % 16]) + random.uniform(-0.5, 0.9)
        if n in (6, 9):
            high = 4.4
        r = far / math.cos(math.pi / 16) - 0.32
        put(worn(cube(1.35, 0.9, 1.0, 0.07), 0.03, 4), TRIM, a, 0, floor + 0.45, r)
        put(lathe([(0.62, 0), (0.62, 0.16), (0.5, 0.34), (0.44, 0.5)], 8, wear=0), TRIM, a, 0, floor + 0.9, r)
        y = floor + 1.4
        while y < high:
            put(worn(cube(0.86, 0.72, 0.72, 0.09), 0.02, 4), OLD, a, 0, y + 0.36, r, random.uniform(0.8, 1.05), spin=random.uniform(-1, 1))
            for side in (-0.47, 0.47):
                put(lathe([(0.15, 0), (0.15, 0.74)], 8, wear=0), TRIM, a, side, y, r - 0.2, 0.95)
            y += 0.74
        put(worn(cube(1.25, 0.3, 1.0, 0.06), 0.04, 4), TRIM, a, 0, y + 0.1, r, 1.0, random.uniform(-5, 5))
    # 벽 밖의 어둠: 무너져 흘러내린 돌비탈
    rows = [(18.0, -2.4), (19.6, 0.3), (22.0, -0.6), (27.0, -2.2), (32.5, -3.0)]
    points = [(r * math.cos(math.tau * k / 48), y + (random.uniform(-0.3, 0.3) if i else 0), r * math.sin(math.tau * k / 48)) for i, (r, y) in enumerate(rows) for k in range(48)]
    m.add(bent(points, [(i * 48 + k, i * 48 + (k + 1) % 48, i * 48 + 48 + (k + 1) % 48, i * 48 + 48 + k) for i in range(len(rows) - 1) for k in range(48)]), WET, shade=0.22)
    for _ in range(150):
        a, r = random.uniform(-math.pi, 0), 19.2 + 9 * random.random() ** 1.6
        size = random.uniform(0.5, 1.7)
        m.add(rock(size * 1.3, size, size, 1, 8), OLD, (r * math.cos(a), 0.2 - (r - 19.2) * 0.28, -r * math.sin(a)), (random.uniform(-20, 20), random.uniform(0, 360), 0), shade=random.uniform(0.35, 0.6))


def moon_ring(m):
    """도는 고리. 원점은 가운데다. 판석 사이로 놋쇠 띠가 지난다."""
    rows = []
    for n in range(16):
        q = Quaternion((0, 1, 0), n * math.tau / 16)
        at = q @ Vector((6.75, 0, 0))
        rows.append([at.x, -0.55, at.z, 2.05, 0.55, 8.8 * math.tan(math.pi / 16), q.x, q.y, q.z, q.w])
    build(m, rows=rows, loose=False)
    for r, w in ((5.15, 0.07), (8.35, 0.09)):
        m.add(ring(r, w, 0.05, 72, -0.03), BRASS, shade=1.25)
    for k in range(32):
        a = math.tau * k / 32
        m.add(lathe([(0, 0), (0.09, 0), (0.07, 0.07), (0, 0.09)], 8, wear=0), GOLD, (8.35 * math.cos(a), 0.0, 8.35 * math.sin(a)))
    # 달이 차고 기우는 여덟 모양
    for k in range(8):
        a = math.tau * k / 8
        crescent(m, (6.7 * math.cos(a), 0.0, 6.7 * math.sin(a)), 0.45, math.degrees(-a) + 45 * k)


def undercroft(m):
    """유리 갱의 바닥 밑으로 이어지는 지하 납골당의 앞면. 옆에서 볼 때 화면의 아래쪽을 채운다."""
    build(m, "Glass", high=18.0, sunk=50.0)
    top, deep, z = -20.0, 12.5, 4.7
    m.add(cube(57.0, deep, 0.4, 0), WET, (0, top - deep, z - 1.5), shade=0.3)
    step = 7.0
    for k in range(9):
        x = -28.0 + step * k
        y = 0.0
        # 층마다 조금씩 물린 부벽
        while y < deep:
            out = 0.35 * int(y / 3.4)
            m.add(worn(cube(1.7 + out * 0.4, 0.62, 1.5 + out, 0.06), 0.03, 4), OLD if y > 0.7 else TRIM, (x + random.uniform(-0.03, 0.03), top - y - 0.31, z - 0.55 + out / 2), shade=random.uniform(0.6, 0.95) * (1 - y * 0.045))
            y += 0.64
        if k == 8:
            continue
        mid = x + step / 2
        for grow, thick, colors in ((0.0, 0.5, OLD), (0.42, 0.75, TRIM)):
            for bm in stones(arch(2.05 + grow, top - deep, top - 4.6, (2.05 + grow) * 1.3, 6, 12), 0.0, 0.4, thick):
                m.add(bm, colors, (mid, 0, z - 0.75), shade=random.uniform(0.6, 0.95))
        # 홍예 위의 벽
        for j in range(3):
            for a, b in split(mid - 2.65, mid + 2.65, 4 + j % 2, 0.02):
                m.add(cube(b - a, 0.6, 0.5 - j * 0.02, 0.03), OLD, ((a + b) / 2, top - 0.34 - j * 0.62, z - 0.62), shade=random.uniform(0.6, 0.95))
        # 휘고 부러진 쇠창살
        for i in range(5):
            u = -1.5 + i * 0.75
            low = random.choice((0.0, 0.0, 0.0, 3.5)) if i else 0.0
            m.add(tube([(mid + u, top - deep + low, z - 1.0), (mid + u + random.uniform(-0.12, 0.12), top - 7, z - 0.95), (mid + u, top - 3.6 - abs(u) * 0.7, z - 1.0)], 0.06, 6, 2), IRON)
        for y in (6.6, 9.8):
            m.add(cube(4.2, 0.1, 0.12, 0), IRON, (mid, top - y, z - 0.98))


OPEN = {"wall": False, "deep": 0.9}


# ---- 눈이 박힌 얼굴

def watcher(m, stands=True):
    """벽 앞에 선 외눈의 돌얼굴. +z를 보고 원점은 눈동자다. 서 있는 것은 밑이 어깨까지 이어져 단에 묻히고, 벽에 건 것은 얼굴만 있다."""
    g = lambda t: math.exp(-t * t)

    def deep(x, y):
        dome = math.sqrt(max(0.0, 1 - (x / 1.35) ** 2 - ((y + 0.1) / 1.75) ** 2))
        z = 0.72 * dome ** 0.75
        z -= 0.62 * math.exp(-((x / 0.80) ** 2 + (y / 0.52) ** 2) ** 2)
        z += 0.30 * g((y - 0.66 + 0.18 * x * x) / 0.17) * math.exp(-(x / 1.1) ** 4)
        z += 0.16 * g((y + 0.60 - 0.1 * x * x) / 0.12) * math.exp(-(x / 0.8) ** 4)
        z += 0.10 * g((y + 1.10) / 0.12) * math.exp(-(x / 0.55) ** 4) - 0.12 * g((y + 1.24) / 0.05) * math.exp(-(x / 0.6) ** 4)
        z += 0.05 * noise.noise(Vector((x * 2.4, y * 2.4, 3)))
        return max(z, 0.0)
    nx, ny = 46, 58
    points = [(x, y, deep(x, y) - 0.35) for y in (-1.95 + 3.7 * j / ny for j in range(ny + 1)) for x in (-1.45 + 2.9 * i / nx for i in range(nx + 1))]
    s = nx + 1
    first = len(m.bm.faces)
    keep = lambda i, j: max(points[(j + b) * s + i + a][2] for a in (0, 1) for b in (0, 1)) > -0.34
    m.add(bent(points, [(j * s + i, j * s + i + 1, (j + 1) * s + i + 1, (j + 1) * s + i) for j in range(ny) for i in range(nx) if keep(i, j)]), (0x8E948E,))
    m.bm.faces.ensure_lookup_table()
    for f in m.bm.faces[first:]:
        for l in f.loops:
            x, y = l.vert.co.x, l.vert.co.y
            around = sum(deep(x + 0.2 * math.cos(a), y + 0.2 * math.sin(a)) for a in (math.tau * k / 6 for k in range(6))) / 6
            high = max(0.25, min(1.5, 1.0 + 4.5 * (deep(x, y) - around)))
            l[m.paint] = tuple(c * high for c in l[m.paint][:3]) + (1.0,)
    for y, w, d in () if not stands else ((-3.2, 2.5, 1.1), (-2.55, 2.2, 0.95), (-1.95, 1.9, 0.8)):
        m.add(worn(cube(w, 0.66, d, 0.05), 0.03, 4), OLD, (random.uniform(-0.04, 0.04), y, -0.42), (0, random.uniform(-2, 2), 0), shade=random.uniform(0.85, 1.05))
    for j in range(7):
        y = -1.3 + 0.46 * j
        w = 1.5 * math.sqrt(max(0.1, 1 - (y / 2.3) ** 2))
        m.add(worn(cube(2 * w, 0.45, 0.7, 0.05), 0.03, 4), OLD, (0, y, -0.68), (0, random.uniform(-2, 2), 0), shade=random.uniform(0.8, 1.0))
    # 이마에 얹은 초승달
    crescent(m, (0, 1.75, -0.2), 0.42, 0, BRASS, 90)


# ---- 호수의 고래

HIDE, SCAR = (0x4A5E66, 0x44565E, 0x526870), (0x9AA8A4, 0x8A9894, 0xA8B0A6)


def hull(rows, sides=36, rough=0.07, power=2.4):
    """(x, 위, 아래, 반폭) 단면을 매끄럽게 이은 몸."""
    def at(x):
        k = next((i for i in range(len(rows) - 2) if x < rows[i + 1][0]), len(rows) - 2)
        p = [rows[max(0, min(len(rows) - 1, k + d))] for d in (-1, 0, 1, 2)]
        t = (x - p[1][0]) / (p[2][0] - p[1][0])
        return [0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3) for a, b, c, d in zip(*[r[1:] for r in p])]
    x0, x1 = rows[0][0], rows[-1][0]
    count = round((x1 - x0) / 0.32)
    points, cut = [], lambda c: math.copysign(abs(c) ** (2 / power), c)
    for i in range(count + 1):
        x = x0 + (x1 - x0) * i / count
        top, low, wide = at(x)
        for k in range(sides):
            a = math.tau * k / sides
            y, z = (top + low) / 2 + (top - low) / 2 * cut(math.sin(a)), wide * cut(math.cos(a))
            bump = rough * (noise.noise(Vector((x * 0.7, y * 0.9, z * 0.9))) + 0.5 * noise.noise(Vector((x * 2.3, y * 2.3, z * 2.3))))
            points.append((x, y + bump * math.sin(a), z + bump * math.cos(a)))
    faces = [(i * sides + k, i * sides + (k + 1) % sides, (i + 1) * sides + (k + 1) % sides, (i + 1) * sides + k) for i in range(count) for k in range(sides)]
    faces += [tuple(range(sides)), tuple(count * sides + k for k in range(sides))]
    return solid(points, faces), at


def whale(m):
    """몸. +x가 앞이고, 원점은 등에 얹은 단의 윗면 가운데다."""
    body, at = hull([(-9.6, -1.75, -2.9, 0.75), (-7.2, -0.75, -4.1, 2.3), (-4.0, -0.36, -5.3, 3.9), (1.0, -0.36, -5.9, 4.6), (6.0, -0.36, -5.7, 4.4), (8.6, -0.02, -5.2, 3.8), (10.8, -0.12, -4.5, 3.0), (12.6, -0.85, -3.8, 2.0), (13.7, -2.0, -3.1, 0.7)])
    m.add(body, HIDE)
    # 물 밖에 드러난 살갗에 붙은 따개비와 흉터
    for _ in range(170):
        x = random.choice((random.uniform(7.4, 12.6), random.uniform(-8.8, 12.0)))
        top, low, wide = at(x)
        a = random.uniform(0.12, 0.95) if abs(x) < 7.2 else random.uniform(0.12, 1.5)
        side = random.choice((-1, 1))
        y = (top + low) / 2 + (top - low) / 2 * math.sin(a) ** (2 / 2.4)
        z = side * wide * max(0.0, math.cos(a)) ** (2 / 2.4)
        r = random.uniform(0.07, 0.2)
        m.add(lathe([(r, -0.05), (r * 0.62, r * 0.8), (r * 0.36, r * 0.72)], 7, wear=0.01), SCAR, (x, y, z), (side * math.degrees(math.pi / 2 - a), random.uniform(0, 360), 0), shade=random.uniform(0.6, 1.0))
    # 등에 얹은 옛 다리의 돌바닥. 닳고 가장자리가 부서져, 그 사이로 살갗이 보인다.
    x = -7.1
    while x < 6.9:
        wide = random.uniform(0.95, 1.45)
        z = -3.35 + random.uniform(-0.1, 0.25)
        while z < 3.1:
            deep = random.uniform(0.8, 1.5)
            edge = abs(z + deep / 2) > 2.4 or abs(x + wide / 2) > 6.2
            if not (edge and random.random() < 0.12):
                m.add(worn(cube(wide - 0.06, 0.4, deep - 0.06, 0.05), 0.04, 4), OLD if random.random() < 0.7 else TRIM, (x + wide / 2, -0.2 - (0.06 * random.random() if edge else 0.0), z + deep / 2), (random.uniform(-1, 1), random.uniform(-3, 3) if edge else 0, random.uniform(-1, 1)), shade=random.uniform(0.75, 1.1))
            z += deep
        x += wide
    # 양옆에 남은 난간의 밑동
    for side in (-1, 1):
        for x in (-6.2, -3.9, -1.2, 2.1, 4.3, 6.3):
            tall = random.uniform(0.25, 0.8)
            m.add(worn(cube(0.5, tall, 0.34, 0.05), 0.06, 4), TRIM, (x, tall / 2 - 0.1, side * 3.3), (random.uniform(-4, 4), random.uniform(-9, 9), random.uniform(-4, 4)), shade=random.uniform(0.8, 1.0))
    # 등의 단을 묶은 쇠띠
    for x in (-5.4, 0.0, 5.4):
        top, low, wide = at(x)
        path = [(x, (top + low) / 2 + (top - low + 0.12) / 2 * math.copysign(abs(math.sin(a)) ** (2 / 2.4), math.sin(a)), (wide + 0.06) * math.copysign(abs(math.cos(a)) ** (2 / 2.4), math.cos(a))) for a in (math.tau * k / 40 for k in range(41))]
        for shift in (-0.17, 0.17):
            m.add(tube([(p[0] + shift, p[1], p[2]) for p in path], 0.09, 6, 1), BRASS, shade=0.7)
    # 반쯤 감은 눈의 눈두덩
    for side in (-1, 1):
        for y, tall in ((-0.72, 1.0), (-1.32, 0.8)):
            m.add(worn(cube(1.15, 0.24 * tall, 0.5, 0.08), 0.05, 3), HIDE, (10.35, y, side * 2.98), (0, side * -22, 0), shade=0.75)
    # 등줄기를 따라 돋은 돌비늘
    for k in range(6):
        x = -7.4 - 0.4 * k
        m.add(rock(0.5, 0.75 - 0.08 * k, 0.24, 1, 8), HIDE, (x, at(x)[0] - 0.12, 0), (0, 0, 14), shade=0.8)


def fluke(m):
    """꼬리. 원점은 몸에 붙은 데고 -x로 뻗는다."""
    body, _ = hull([(-7.4, 0.02, -0.4, 0.5), (-5.0, 0.12, -1.0, 0.75), (-2.0, 0.42, -1.4, 1.15), (0.8, 0.5, -1.5, 1.7), (1.6, 0.2, -1.2, 1.2)], 20, 0.05)
    m.add(body, HIDE)
    for side in (-1, 1):
        # 초승달 모양으로 뒤로 휜 지느러미
        points, n = [], 14
        for i in range(n + 1):
            t = i / n
            front, back = -6.2 - 2.3 * t * t, -7.9 - 1.5 * t + 1.1 * math.sin(t * math.pi) * (1 - t) - 0.25 * noise.noise(Vector((t * 9, side, 0)))
            back = min(back, front - 0.12)
            thick = 0.2 * (1 - t) + 0.04
            z = side * (0.1 + 3.9 * t)
            middle = (front + back) / 2
            points += [(front, -0.15, z), (middle, -0.15 + thick, z), (back, -0.15, z), (middle, -0.15 - thick, z)]
        faces = [(i * 4 + k, i * 4 + (k + 1) % 4, i * 4 + 4 + (k + 1) % 4, i * 4 + 4 + k) for i in range(n) for k in range(4)] + [(0, 1, 2, 3), tuple(n * 4 + k for k in range(4))]
        m.add(solid(points, faces), HIDE, shade=0.9)


def fin(m):
    """가슴지느러미. 원점은 어깨고 +z로 뻗는다."""
    points, n = [], 14
    for i in range(n + 1):
        t = i / n
        front = 1.1 - 2.6 * t * t
        back = front - 2.1 * (1 - t) ** 0.6 - 0.25 - 0.12 * math.sin(t * 21)
        thick = 0.3 * (1 - t) + 0.05
        points += [(front, 0, 5.8 * t), ((front + back) / 2 + 0.2, thick, 5.8 * t), (back, 0, 5.8 * t), ((front + back) / 2 + 0.2, -thick, 5.8 * t)]
    m.add(solid(points, [(i * 4 + k, i * 4 + (k + 1) % 4, i * 4 + 4 + (k + 1) % 4, i * 4 + 4 + k) for i in range(n) for k in range(4)] + [(0, 1, 2, 3), tuple(n * 4 + k for k in range(4))]), HIDE)


# ---- 빗물 수로를 받치는 다리

BAY, DEEP = 8.0, 4.1


def bay(m):
    """기둥 사이의 홍예 한 칸. 원점은 물길 바닥의 밑면 가운데고, 양 끝이 기둥의 한가운데다."""
    half, spring = BAY / 2 - 1.25, -4.4
    path = arch(half, spring, spring, half * 1.12, 7, 1)
    for side in (-1, 1):
        turn = (0, 0 if side > 0 else 180, 0)
        for bm in stones(path, 0.0, 0.5, 0.3):
            m.add(bm, TRIM, (0, 0, side * (DEEP - 0.22)), turn, shade=random.uniform(0.75, 1.05))
        # 홍예 위를 채운 돌. 홍예에 걸리는 돌은 뺀다.
        rows = 9
        for j in range(rows):
            y = -0.62 * (j + 0.5)
            for a, b in split(-BAY / 2, BAY / 2, 7 + j % 2, 0.02):
                x = (a + b) / 2
                if abs(x) > half + 0.25 or y > peak(half, spring, half * 1.12) + 0.75 or any(math.hypot(px * 1.0 - x, py - y) < 0.62 and y > py for px, py in path):
                    m.add(cube(b - a, 0.6, 0.4, 0), OLD, (x, y - 0.3, side * (DEEP - 0.25 + random.uniform(-0.03, 0.03))), shade=random.uniform(0.7, 1.05) * (1 - 0.03 * j))
        # 물길 밑을 두른 턱과 까치발
        for a, b in split(-BAY / 2, BAY / 2, 6, 0.02):
            m.add(worn(cube(b - a, 0.42, 0.7, 0.05), 0.02, 4), TRIM, ((a + b) / 2, -0.4, side * (DEEP + 0.28)), shade=random.uniform(0.85, 1.1))
            m.add(cube(0.34, 0.5, 0.5, 0.05), OLD, ((a + b) / 2, -0.88, side * (DEEP + 0.14)), shade=random.uniform(0.7, 0.95))
    # 홍예의 안쪽
    for p, q in zip(path, path[1:]):
        for a, b in split(-DEEP + 0.1, DEEP - 0.1, 4, 0.03):
            m.add(bent([(*p, b), (*q, b), (*q, a), (*p, a)], [(3, 2, 1, 0)]), OLD, shade=random.uniform(0.45, 0.65))


def pier(m):
    """물길을 받친 기둥 한 토막. 원점은 윗면 가운데고 4.2m 밑에서 다음 토막이 이어진다."""
    for j in range(4):
        y = -1.05 * (j + 1)
        out = 0.22 if j == 0 else 0.0
        for side in (-1, 1):
            for a, b in split(-1.2 - out, 1.2 + out, 2 + j % 2, 0.02):
                m.add(cube(b - a, 1.03, 0.5, 0), TRIM if j == 0 else OLD, ((a + b) / 2, y, side * (DEEP - 0.3 + out)), shade=random.uniform(0.68, 1.02))
            # 물살을 가르는 모난 앞
            m.add(cube(1.15, 1.03, 1.15, 0), TRIM if j == 0 else OLD, (random.uniform(-0.03, 0.03), y, side * (DEEP + out)), (0, 45, 0), shade=random.uniform(0.75, 1.05))
            for a, b in split(-DEEP + 0.3, DEEP - 0.3, 4 + j % 2, 0.02):
                m.add(cube(0.5, 1.03, b - a, 0), TRIM if j == 0 else OLD, (side * (0.95 + out), y, (a + b) / 2), shade=random.uniform(0.68, 1.02))


# ---- 커튼 회랑의 옆 복도에 걸쳐 있던 홍예

def ruined(m):
    """마루가 빠진 뾰족 홍예. x로 8.2m를 건너고 +x가 바깥벽이다. 원점은 바닥 가운데다."""
    half, spring, rise = 3.9, 3.6, 3.7
    path = arch(half, spring, spring, rise, 8, 1)
    for grow, thick, colors in ((0.0, 0.95, TRIM), (0.5, 0.7, OLD)):
        row = list(stones(path, grow, 0.5, thick))
        for n, bm in enumerate(row):
            t = (n + 0.5) / len(row)
            # 벽에 붙은 쪽은 마루를 넘겨 남고, 기둥 쪽은 일찍 끊겼다.
            if 0.24 - grow * 0.2 < t < 0.44 + grow * 0.12:
                continue
            m.add(bm, colors, (0, 0, 0), shade=random.uniform(0.75, 1.08))
    for j in range(12):
        y = 0.62 * j
        # 바깥벽의 부벽. 위로 갈수록 물러난다.
        wide = 1.15 - 0.05 * j
        m.add(worn(cube(wide, 0.6, 1.25 - 0.04 * j, 0.06), 0.03, 4), TRIM if j in (0, 6) else OLD, (4.35 - wide / 2, y + 0.3, 0), (0, random.uniform(-2, 2), 0), shade=random.uniform(0.75, 1.05))
    for j in range(6):
        # 홍예 어깨를 채우다 무너진 돌
        y = spring + 1.0 + 0.62 * j
        west = 1.2 + 0.18 * j * j - 0.3 * j
        for a, b in split(max(west, half * (1 - (y - spring) / rise) ** 0.6 + 0.65 if y < spring + rise else west), 4.2, 3, 0.02):
            if b > a:
                m.add(cube(b - a, 0.6, 0.62, 0.04), OLD, ((a + b) / 2, y + 0.3, random.uniform(-0.03, 0.03)), shade=random.uniform(0.7, 1.0))
    # 밑에 떨어져 박힌 홍예돌
    for x, z, size, turn in ((-0.9, 0.5, 0.62, 20), (0.5, -0.7, 0.75, 65), (1.5, 0.4, 0.5, -30)):
        m.add(worn(cube(size * 1.3, size, size, 0.07), 0.05, 4), TRIM, (x, size * 0.36, z), (random.uniform(-16, 16), turn, random.uniform(-14, 14)), shade=0.9)


# ---- 바닥 밑의 갱에 떨어져 낀 색유리

LONG, WIDE, THICK = 25.0, 5.0, 0.7
ROSES = (3.6, 21.0)


def tracery():
    """누운 창의 돌살이 지나는 길: (x, z)의 길과 굵기."""
    n = lambda c, r, k=28: [(c + r * math.cos(math.tau * i / k), r * math.sin(math.tau * i / k)) for i in range(k + 1)]
    out = [([(0.0, z), (LONG, z)], 0.62) for z in (-WIDE + 0.31, WIDE - 0.31)]
    out += [([(x, -WIDE), (x, WIDE)], 0.62) for x in (0.31, LONG - 0.31, 7.6, 16.9)]
    out += [([(7.6, z), (16.9, z)], 0.34) for z in (-1.7, 1.7)] + [([(x, -WIDE), (x, WIDE)], 0.2) for x in (10.7, 13.8)]
    for c in ROSES:
        out += [(n(c, 3.35), 0.42), (n(c, 1.2, 18), 0.3)]
        out += [([(c + 1.2 * math.cos(a), 1.2 * math.sin(a)), (c + 3.35 * math.cos(a), 3.35 * math.sin(a))], 0.24) for a in (math.tau * i / 8 for i in range(8))]
    return out


def pane(m):
    """창의 돌틀과 납살. 원점은 높은 끝의 윗면 가운데고 +x로 눕는다."""
    for path, wide in tracery():
        lead = wide < 0.3
        for (x0, z0), (x1, z1) in zip(path, path[1:]):
            long = math.hypot(x1 - x0, z1 - z0)
            count = max(1, round(long / 1.5))
            for k in range(count):
                t = (k + 0.5) / count
                m.add(cube(long / count - (0.02 if count > 1 else -0.05), 0.4 if lead else THICK - 0.06, wide, 0.03), IRON if lead else TRIM, (x0 + (x1 - x0) * t, -0.4 if lead else -THICK + random.uniform(0.05, 0.075), z0 + (z1 - z0) * t), (0, -math.degrees(math.atan2(z1 - z0, x1 - x0)), 0), shade=random.uniform(0.85, 1.12))
    # 부러진 가장자리에 매달려 남은 돌살
    for _ in range(26):
        x, side = random.uniform(0.6, LONG - 0.6), random.choice((-1, 1))
        size = random.uniform(0.35, 0.8)
        m.add(rock(size, size * 1.5, size * 0.8, 1, 8, sink=0.0), OLD, (x, -THICK + 0.12, side * (WIDE - 0.35)), (180, random.uniform(0, 360), 0), shade=0.85)


def panes_glass(m):
    """돌살 사이에 낀 색유리 조각. 밝기만 다르고 빛깔은 놓을 때 준다."""
    tones = (0xFFFFFF, 0xD8E4EC, 0xB4C4D4, 0xF0E6D0, 0x90A8C0)
    step = 0.78
    nx, nz = round(LONG / step), round(2 * WIDE / step)
    spot = {(i, k): (LONG * i / nx + (random.uniform(-0.24, 0.24) if 0 < i < nx else 0), -WIDE + 2 * WIDE * k / nz + (random.uniform(-0.24, 0.24) if 0 < k < nz else 0)) for i in range(nx + 1) for k in range(nz + 1)}
    for i in range(nx):
        for k in range(nz):
            four = [spot[i, k], spot[i + 1, k], spot[i + 1, k + 1], spot[i, k + 1]]
            for tri in (((0, 1, 2), (0, 2, 3)) if random.random() < 0.6 else ((0, 1, 2, 3),)):
                c = [sum(four[t][a] for t in tri) / len(tri) for a in (0, 1)]
                at = [tuple(c[a] + (four[t][a] - c[a]) * 0.95 for a in (0, 1)) for t in tri]
                y = random.uniform(-0.16, -0.1)
                n = len(at)
                m.add(solid([(x, y, z) for x, z in at] + [(x, y - 0.12, z) for x, z in at], [tuple(range(n)), tuple(range(n, 2 * n)), *((q, (q + 1) % n, n + (q + 1) % n, n + q) for q in range(n))]), (random.choice(tones),))


# 이름, 만드는 일, 그늘
BUILD = [("MoonStone", moon, OPEN), ("MoonRing", moon_ring, OPEN), ("Watcher", watcher, {"wall": False, "deep": 0.6}),
         ("Visage", lambda m: watcher(m, False), {"wall": False, "deep": 0.6}), *((f"YardStone{'AB'[n]}", lambda m, n=n: build(m, "Yard", n), OPEN) for n in range(2)),
         *((f"CurtainStone{'ABC'[n]}", lambda m, n=n: build(m, "Curtain", n, high=8.0, sunk=5.6), OPEN) for n in range(3)),
         ("GlassStone", undercroft, OPEN),
         *((f"RoseStone{'ABC'[n]}", lambda m, n=n: build(m, "Rose", n, high=10.0), OPEN) for n in range(3)),
         *((f"UnderStone{'AB'[n]}", lambda m, n=n: build(m, "Under", n, high=17.0, sunk=20.0), OPEN) for n in range(2)),
         *((f"RainStone{'ABC'[n]}", lambda m, n=n: build(m, "Rain", n, high=12.0, hung=False), OPEN) for n in range(3)),
         ("Whale", whale, OPEN), ("WhaleTail", fluke, OPEN), ("WhaleFin", fin, OPEN),
         # 방 밖의 장식은 원점이 방 안에 있어야 남으므로 동쪽 모서리에서 잰다.
         ("UnderRim", lambda m: m.add(cube(16.0, 46.0, 8.0, 0), WET, (-8.0, -23.0, 0.0), shade=0.6), OPEN),
         ("UnderStoneC", lambda m: build(m, "Under", 2, high=17.0, sunk=20.0), OPEN), *((f"RainStone{'DE'[n]}", lambda m, n=n: build(m, "Rain", n + 3, high=12.0, hung=False), OPEN) for n in range(2)),
         ("RainBay", bay, OPEN), ("RainPier", pier, OPEN), ("WellPane", pane, OPEN), ("WellGlass", panes_glass, {"wall": False, "deep": 0.0}), ("CurtainArch", ruined, OPEN)]

if __name__ == "__main__":
    export(BUILD)
