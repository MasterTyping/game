"""하늘로 감아 오르는 성벽. 성벽 길의 토막과 버팀벽과 끊긴 끝, 바람개비 탑의 앞벽, 덩굴 벼랑, 굽이의 축에 선 큰 탑, 무대로 나가는 문, 멀리 보이는 바람 언덕을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/rampart.py -- \\
    game/assets/dressing/rampart.glb [미리보기.png] [만들 모형 이름 ...]

돌을 쌓는 도구는 theatre.py와 gallery.py의 것이다. 자리와 크기는 sim/src/garden/wall.rs의 수와 같아야 한다.
- 성벽 길의 토막은 원점이 가운데 선의 윗면이고 x로 10m 뻗는다. -z가 축 쪽(높은 성가퀴), +z가 카메라 쪽(낮은 성가퀴)이다. 게임은 비스듬한 길에 맞춰 x만 기울인다.
- 끊긴 끝은 +x로 비어져 나온다. 앞벽과 문은 -x를 본다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from gallery import *

DEEP = -24.0


def wall(m, a, b, low, high, tall=0.72, wide=1.5, hole=lambda x, y: False, deep=0.7, fade=0.012, trim=9):
    """(x, z)의 a에서 b까지 어긋나게 쌓은 돌벽. 진행의 오른쪽이 바깥이다. hole이 참인 돌은 빠져 있다."""
    a, b = Vector((a[0], 0, a[1])), Vector((b[0], 0, b[1]))
    long = (b - a).length
    turn = -math.degrees(math.atan2(b.z - a.z, b.x - a.x))
    way = (b - a).normalized()
    out = Vector((-way.z, 0, way.x))
    rows = max(1, round((high - low) / tall))
    tall = (high - low) / rows
    for j in range(rows):
        y = high - (j + 1) * tall
        for s, e in split(0.0, long, max(1, round(long / wide) + j % 2), 0.0):
            if hole((s + e) / 2, y + tall / 2):
                continue
            proud = random.uniform(0.0, 0.09)
            p = a + way * (s + e) / 2 + out * (proud - deep / 2)
            m.add(worn(cube(e - s - 0.03, tall - 0.02, deep + proud, 0.03), 0.02, 2) if y > -6 else cube(e - s - 0.03, tall - 0.02, deep + proud, 0), TRIM if j % trim == trim - 1 else OLD, (p.x, y, p.z), (0, turn, 0), shade=random.uniform(0.84, 1.08) + min(0.0, (y + 8) * fade))


def corbels(m, long, z, side, count, y=-0.5, low=3):
    """성가퀴를 받친 까치발의 줄"""
    m.add(mould([(-long / 2, y), (long / 2, y)], [(0.0, 0.0), (0.0, 0.30), (0.12, 0.44), (0.26, 0.42), (0.42, 0.2), (0.42, 0.0)]), TRIM, (0, 0, side * z), (0, 0 if side > 0 else 180, 0))
    for k in range(count):
        x = -long / 2 + long * (k + 0.5) / count
        if random.random() < 0.9:
            for j in range(low):
                m.add(cube(0.34, 0.36, 0.44 - 0.12 * j, 0.03), TRIM, (x, y - 0.36 * (j + 1), side * (z + 0.2 - 0.06 * j)), shade=1.04 - 0.07 * j)


def walk(seed):
    def make(m):
        random.seed(seed)
        m.add(cube(10.0, 4.4, 9.0, 0), OLD, (0, -4.7, 0), shade=0.5)
        m.add(cube(10.0, 21.0, 7.2, 0), DARK, (0, DEEP, 0))
        paving(m, 10.0, 9.2, 1.45)
        # 막힌 홍예 둘과 그 사이의 화살 구멍
        for side in (-1, 1):
            arch_ = lambda x, y: any(abs(x - c) < 1.75 and y < -5.2 + 1.9 * math.sqrt(max(1 - ((x - c) / 1.75) ** 2, 0)) for c in (2.5, 7.5))
            slit = lambda x, y: abs(x - 5.0) < 0.5 and -5.4 < y < -3.6
            ends = ((-5.0, 4.75), (5.0, 4.75)) if side > 0 else ((5.0, -4.75), (-5.0, -4.75))
            wall(m, *ends, DEEP, -0.5, hole=lambda x, y: arch_(x, y) or slit(x, y))
            back = [(x, z - side * 0.55) for x, z in ends]
            wall(m, *back, DEEP, -2.8, 0.9, 1.9, deep=0.5, fade=0.016, trim=99)
            for c in (-2.5, 2.5):
                path = [(1.75 * s, -5.2 + 1.9 * math.sqrt(1 - s * s)) for s in (-1, -0.92, -0.74, -0.45, -0.15, 0.15, 0.45, 0.74, 0.92, 1)]
                for (a, p), (b, q) in zip(path, path[1:]):
                    grow = lambda x, y: (x * 1.22, -5.2 + (y + 5.2) * 1.2 + 0.05)
                    points = [(c + x, y, side * z) for z in (4.3, 4.92) for x, y in ((a, p), (b, q), grow(b, q), grow(a, p))]
                    m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.92, 1.12))
            corbels(m, 10.0, 4.8, side, 10)
        # 바깥쪽의 낮은 성가퀴. 군데군데 갓돌이 떨어져 나갔다.
        m.add(cube(10.0, 0.5, 0.62, 0.02), OLD, (0, -0.45, 4.8), shade=0.95)
        lost = random.uniform(-3.5, 3.5)
        for a, b in split(-5.0, 5.0, 7, 0.0):
            m.add(worn(cube(b - a - 0.03, 0.56, 0.46, 0.03), 0.02, 2), OLD, ((a + b) / 2, 0.02, 4.78), shade=random.uniform(0.9, 1.1))
            if abs((a + b) / 2 - lost) > 0.9:
                m.add(worn(cube(b - a - 0.02, 0.2, 0.62, 0.04), 0.015, 2), TRIM, ((a + b) / 2, 0.58, 4.78), shade=random.uniform(1.0, 1.15))
        # 축 쪽의 높은 성가퀴와 요철
        for j in range(2):
            for a, b in split(-5.0, 5.0, 7 + j, 0.0):
                m.add(worn(cube(b - a - 0.03, 0.6, 0.6, 0.03), 0.02, 2), OLD, ((a + b) / 2, 0.6 * j, -4.75), shade=random.uniform(0.86, 1.08))
        broken = random.randrange(5)
        for k in range(5):
            x = -4.0 + 2.0 * k
            for j in range(1 if k == broken else 2):
                m.add(worn(cube(1.24, 0.5, 0.6, 0.04), 0.025, 2), OLD, (x, 1.2 + 0.5 * j, -4.75), shade=random.uniform(0.9, 1.1))
            if k != broken:
                m.add(worn(cube(1.42, 0.2, 0.78, 0.05), 0.02, 2), TRIM, (x, 2.2, -4.75), shade=1.1)
        for _ in range(4):
            m.add(rock(random.uniform(0.2, 0.5), 0.24, random.uniform(0.2, 0.4), 1, 8), OLD, (random.uniform(-4.5, 4.5), -0.02, random.choice((-4.1, 4.3))), (0, random.uniform(0, 360), 0))
    return make


def rib(m):
    """두 토막의 이음매를 덮는 버팀벽. 원점은 가운데 선의 윗면이다."""
    for a, b in split(-4.5, 4.55, 6, 0.0):
        m.add(cube(1.5, 0.3, b - a - 0.03, 0.03), TRIM, (0, -0.27, (a + b) / 2), shade=random.uniform(0.9, 1.1))
    for side in (-1, 1):
        for low, high, out, w in ((DEEP, -13.0, 1.7, 2.0), (-13.0, -5.8, 1.2, 1.7), (-5.8, -0.5, 0.75, 1.4)):
            y = high
            while y > low + 0.2:
                tall = random.uniform(0.62, 0.86)
                m.add(worn(cube(w + random.uniform(-0.05, 0.05), tall - 0.02, out + 0.6, 0.04 if y > -9 else 0), 0.03, 2), OLD, (0, y - tall, side * (4.4 + out / 2)), shade=random.uniform(0.86, 1.08) + min(0.0, (y + 8) * 0.012))
                y -= tall
            # 물이 흘러내리게 비스듬한 어깨돌
            z, lean = 4.4 + out / 2, 0.62
            points = [(x, py, side * pz) for x in (-w / 2 - 0.08, w / 2 + 0.08) for py, pz in ((high - 0.12, z - 0.4 - out / 2), (high - 0.12, z + 0.42 + out / 2), (high + 0.05, z + 0.42 + out / 2), (high + lean, z - 0.4 - out / 2))]
            if high < -1:
                m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=1.05)
    # 이음매에 선 두 기둥
    for z, tall, w in ((4.78, 0.95, 0.74), (-4.78, 2.3, 0.92)):
        y = -0.5
        while y < tall:
            m.add(worn(cube(w + 0.5, 0.48, w, 0.04), 0.02, 2), OLD, (0, y, z), shade=random.uniform(0.9, 1.08))
            y += 0.5
        m.add(cube(w + 0.72, 0.16, w + 0.2, 0.04), TRIM, (0, y, z), shade=1.1)
        m.add(solid([(x, y + 0.16, z + k) for x in (-w / 2 - 0.2, w / 2 + 0.2) for k in (-w / 2, w / 2)] + [(0, y + 0.55, z)], [(0, 1, 3, 2), (0, 1, 4), (1, 3, 4), (3, 2, 4), (2, 0, 4)]), TRIM, shade=1.08)


def torn(m):
    """성벽이 끊긴 자리. 원점은 끊긴 면의 윗면 가운데이고 폭은 10이다. 딛는 높이에서는 거의 나오지 않는다."""
    for j in range(26):
        y = -0.24 - 0.62 * (j + 1) if j else -0.3
        reach = 0.4 if j == 0 else 1.1 + 1.3 * math.sin(j * 0.62) * math.exp(-j * 0.07) + 0.05 * j
        for a, b in split(-4.95, 4.95, 8 + j % 2, 0.03):
            bite = noise.noise(Vector((a * 0.35, j * 0.28, 3.0)))
            long = max(0.0, reach * (0.75 + 1.3 * bite)) + (random.uniform(-0.25, 0.5) if j else random.uniform(-0.3, 0.0))
            if long > 0.08:
                shape = cube(long + 0.9, 0.6, b - a, 0) if j > 14 else rock(long + 0.9, 0.66, b - a, 2, 9, 0.05, 0.0) if j > 1 and random.random() < 0.3 else worn(cube(long + 0.9, 0.6 if j else 0.28, b - a, 0.05), 0.05, 2)
                m.add(shape, TRIM if j == 0 else OLD, (long / 2 - 0.45, y, (a + b) / 2), (random.uniform(-2, 2), random.uniform(-4, 4), random.uniform(-3, 3) if j else 0), shade=1.0 + min(0.0, (y + 6) * 0.014))
    m.add(cube(0.5, 18.0, 9.0, 0), DARK, (-0.5, -18.6, 0))
    for z, tall in ((-4.75, 1.5), (4.78, 0.7)):
        for k in range(3):
            m.add(rock(random.uniform(0.5, 1.0), tall * random.uniform(0.4, 0.8), 0.6, 2, 9), OLD, (-0.5 - 0.6 * k, 0, z), (0, random.uniform(-15, 15), 0))


def terrace(m, west, east, y, half, low, ends=None):
    """네모난 축대. 원점에서 잰 west~east, 윗면 y, 남북의 반폭 half. ends는 서쪽과 동쪽 낯이 내려가는 높이로, 이웃에 가린 낯은 짧다."""
    ends_ = ends or (low, low)
    long = east - west
    x = (west + east) / 2
    patch = type("Shifted", (), {"add": lambda _, bm, colors, spot=(0, 0, 0), *rest, **more: m.add(bm, colors, (spot[0] + x, spot[1] + y, spot[2]), *rest, **more)})()
    paving(patch, long - 1.2, half * 2 - 1.36, 1.6)
    m.add(cube(long - 1.0, y - low - 0.3, half * 2 - 1.2, 0), DARK, (x, low, 0))
    # 옆 낯은 버팀벽 사이마다 막힌 홍예로 물러난다.
    bays = max(1, round(long / 5.0))
    wide = long / bays
    arch_ = lambda s, h: abs((s % wide) - wide / 2) < wide * 0.33 and h < y - 4.6 + 1.7 * math.sqrt(max(1 - (((s % wide) - wide / 2) / (wide * 0.33)) ** 2, 0))
    flat = lambda s, h: False
    for a, b, hole, foot in (((west, half), (east, half), arch_, low), ((east, -half), (west, -half), arch_, low), ((west, -half), (west, half), flat, ends_[0]), ((east, half), (east, -half), flat, ends_[1])):
        wall(m, a, b, foot, y - 0.35, 0.8, 1.7, hole, fade=0.008)
    for side in (-1, 1):
        ends = ((west, half - 0.6), (east, half - 0.6)) if side > 0 else ((east, 0.6 - half), (west, 0.6 - half))
        wall(m, *ends, low, y - 2.2, 1.0, 2.1, deep=0.4, fade=0.012, trim=99)
        for k in range(bays + 1):
            for bottom, high, out in ((low, y - 11.0, 1.2), (max(low, y - 11.0), y - 2.0, 0.7)):
                if high <= bottom:
                    continue
                h = high
                while h > bottom + 0.1:
                    tall = min(random.uniform(0.7, 0.95), h - bottom)
                    m.add(cube(1.3, tall - 0.02, out + 0.3, 0.03 if h > y - 8 else 0), OLD, (west + k * wide, h - tall, side * (half + out / 2 - 0.15)), shade=random.uniform(0.88, 1.08) + min(0.0, (h - y + 8) * 0.008))
                    h -= tall
                points = [(west + k * wide + x, h, side * z) for x in (-0.72, 0.72) for h, z in ((high - 0.06, half - 0.2), (high - 0.06, half + out + 0.08), (high + 0.1, half + out + 0.08), (high + 0.8, half - 0.2))]
                m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]), TRIM, shade=1.06)
            if k < bays:
                c, w = west + (k + 0.5) * wide, wide * 0.33
                path = [(w * q, y - 4.6 + 1.7 * math.sqrt(1 - q * q)) for q in (-1, -0.9, -0.68, -0.35, 0, 0.35, 0.68, 0.9, 1)]
                for (a, p), (b, q) in zip(path, path[1:]):
                    grow = lambda x, h: (x * 1.24, y - 4.6 + (h - y + 4.6) * 1.24 + 0.05)
                    points = [(c + x, h, side * z) for z in (half - 0.5, half + 0.14) for x, h in ((a, p), (b, q), grow(b, q), grow(a, p))]
                    m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]), TRIM, shade=random.uniform(0.95, 1.12))
        m.add(mould([(-long / 2, y - 0.9), (long / 2, y - 0.9)], [(0.0, 0.0), (0.0, 0.2), (0.14, 0.36), (0.28, 0.3), (0.36, 0.0)]), TRIM, (west + long / 2, 0, side * half), (0, 0 if side > 0 else 180, 0))
    for side in (-1, 1):
        for a, b in split(west, east, max(2, round(long / 1.6)), 0.03):
            m.add(worn(cube(b - a, 0.36, 0.7, 0.04), 0.015, 2), TRIM, ((a + b) / 2, y - 0.36, side * (half - 0.3)), shade=random.uniform(0.95, 1.12))
    for x in (west, east):
        way = 1 if x == west else -1
        for a, b in split(-half, half, 8, 0.03):
            m.add(worn(cube(0.6, 0.36, b - a, 0.04), 0.015, 2), TRIM, (x + way * 0.27, y - 0.36, (a + b) / 2), shade=random.uniform(0.95, 1.12))


def cliff_foot(m):
    """벼랑의 밑. 원점은 서쪽 끝의 윗면(높이 12)이고 동으로 24m 뻗으며 두 번 반 뼘씩 낮아진다."""
    terrace(m, 0.0, 6.8, 0.0, 7.0, -26.0, (-26.0, -1.2))
    terrace(m, 6.8, 11.0, -0.5, 7.0, -26.0, (-1.8, -1.8))
    terrace(m, 11.0, 24.0, -1.0, 7.0, -26.0, (-2.2, -2.2))


def cliff(m):
    """덩굴이 걸리는 벼랑 위의 망루. 원점은 윗면의 서쪽 끝이고 동으로 15m, 남북 14m이다."""
    terrace(m, 0.0, 15.0, 0.0, 7.0, -32.0)
    # 서쪽 낯의 모서리돌과 막힌 큰 홍예. 덩굴이 붙는 가운데가 물러나 있다.
    for z in (-6.7, 6.7):
        y = -0.5
        while y > -14:
            m.add(worn(cube(0.9, 0.7, 1.3 if round(y) % 2 else 0.9, 0.05), 0.02, 2), TRIM, (0.18, y - 0.72, z * (1 if round(y) % 2 else 1.02)), shade=random.uniform(0.95, 1.12))
            y -= 0.74
    for k in range(11):
        z = -5.6 + 1.12 * k
        for j in range(3):
            m.add(cube(0.5 - 0.13 * j, 0.4, 0.4, 0.03), TRIM, (-0.12 + 0.07 * j, -0.75 - 0.4 * j, z), shade=1.05 - 0.07 * j)
    # 벽을 타고 내린 마른 뿌리. 덩굴이 붙을 자리를 알린다.
    for z in (-1.6, -0.9, 0.7, 1.5):
        path = [(-0.1, -0.2, z), (-0.32, -1.6, z + 0.2), (-0.24, -4.0, z - 0.3), (-0.3, -7.0, z + 0.25), (-0.22, -9.5, z), (-0.3, -11.8 - z * 0.3, z + 0.4)]
        m.add(tube(path, [0.12, 0.15, 0.13, 0.11, 0.08, 0.03], 6, 3, 0.02), (0x4A4038, 0x54483C))
    # 동쪽 끝의 무너진 망루
    for a, b in (((15.0, -6.9), (4.0, -6.9)),):
        top = lambda x: 3.4 + 2.6 * noise.noise(Vector((x * 0.5, 2.0, 0)))
        wall(m, a, b, 0.0, 5.6, 0.7, 1.5, hole=lambda x, y: y > top(x) or abs(x - 5.5) < 0.9 and 1.2 < y < 3.6, deep=0.55)


def gate_front(m):
    """바람개비 탑의 앞벽. 원점은 벽의 가운데 바닥이고 -x가 앞이다. 문은 z 2.6~6, 높이 4이고 벽은 11까지 오른다."""
    door = lambda z, y: 2.6 < z < 6.0 and y < 4.0
    crown = lambda z: 4.0 + 0.9 * math.sqrt(max(1 - ((z - 4.3) / 1.7) ** 2, 0))
    for way in (-1, 1):
        a, b = ((0.45 * way, -7.0), (0.45 * way, 7.0)) if way < 0 else ((0.45 * way, 7.0), (0.45 * way, -7.0))
        real = (lambda s: s - 7.0) if way < 0 else (lambda s: 7.0 - s)
        wall(m, a, b, 0.0, 11.0, 0.62, 1.35, hole=lambda s, y: door(real(s), y), deep=0.42, fade=0, trim=7)
    m.add(cube(0.5, 7.0, 13.6, 0), DARK, (0, 4.1, 0))
    m.add(cube(0.5, 4.1, 9.4, 0), DARK, (0, 0, -2.2))
    # 문의 굽은 테와 문설주
    path = [(4.3 + 1.7 * s, 3.3 + 1.0 * math.sqrt(1 - s * s)) for s in (-1, -0.93, -0.76, -0.5, -0.17, 0.17, 0.5, 0.76, 0.93, 1)]
    for (a, p), (b, q) in zip(path, path[1:]):
        grow = lambda z, y: (4.3 + (z - 4.3) * 1.3, 3.3 + (y - 3.3) * 1.55 + 0.04)
        points = [(x, y, z) for x in (-0.72, 0.72) for z, y in ((a, p + 0.72), (b, q + 0.72), (grow(b, q)[0], grow(b, q)[1] + 0.55), (grow(a, p)[0], grow(a, p)[1] + 0.55))]
        m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.95, 1.12))
    for z in (2.35, 6.25):
        for x in (-0.6, 0.6):
            m.add(lathe([(0, 0), (0.32, 0), (0.32, 0.3), (0.22, 0.45), (0.19, 0.6), (0.19, 3.5), (0.27, 3.6), (0.2, 3.7), (0.34, 4.05), (0, 4.05)], 9, wear=0), TRIM, (x, 0, z))
    # 양 끝의 둥근 모탑
    for z in (-7.4, 7.4):
        y, j = -12.0, 0
        while y < 12.6:
            tall = 0.8
            for k in range(9):
                t = 40 * k + 20 * (j % 2)
                if y > 10.6 and random.random() < 0.35:
                    continue
                piece = curb((1.0, 1.62 + random.uniform(0, 0.05)), (y + 0.012, y + tall), (t + 0.6, t + 39.4), 0.02, 14)
                m.add(piece, TRIM if j % 9 == 5 else OLD, (0, 0, z), shade=random.uniform(0.86, 1.08))
            y += tall
            j += 1
        m.add(lathe([(0, -12), (1.2, -12), (1.2, 12.2), (0, 12.2)], 10, wear=0), DARK, (0, 0, z))
    # 까치발과 요철
    for way in (-1, 1):
        for k in range(12):
            z = -6.05 + 1.1 * k
            if way > 0 or not -2.6 < z < 2.6:
                for j in range(2):
                    m.add(cube(0.42 - 0.14 * j, 0.34, 0.34, 0.03), TRIM, (way * (0.55 - 0.05 * j), 10.3 - 0.34 * j, z), shade=1.02)
    m.add(cube(1.5, 0.26, 12.6, 0.04), TRIM, (0, 10.75, 0), shade=1.06)
    for k in range(6):
        if k != 4:
            m.add(worn(cube(1.1, 1.15 if k != 1 else 0.6, 1.25, 0.05), 0.03, 2), OLD, (0, 11.0, -5.3 + 2.12 * k), shade=random.uniform(0.92, 1.08))
    # 높은 바람개비를 품은 내민창. 서쪽과 남쪽이 트여 바람개비가 보인다.
    m.add(worn(cube(4.0, 0.4, 4.5, 0.05), 0.012, 2), TRIM, (-2.4, 4.6, 0), shade=1.05)
    for z in (-1.7, -0.55, 0.55, 1.7):
        for j, long in enumerate((2.9, 2.0, 1.1)):
            m.add(cube(long, 0.5, 0.42, 0.05), TRIM, (-0.4 - long / 2, 4.1 - 0.5 * j, z), shade=1.02 - 0.06 * j)
    wall(m, (-0.4, -2.2), (-4.0, -2.2), 5.0, 10.0, 0.6, 1.2, deep=0.4, fade=0)
    for x, z in ((-4.15, 1.95), (-4.15, -1.95), (-0.7, 1.95)):
        m.add(lathe([(0, 5.0), (0.2, 5.0), (0.2, 5.25), (0.12, 5.4), (0.1, 9.4), (0.2, 9.9), (0, 9.9)], 8, wear=0), TRIM, (x, 0, z))
    m.add(cube(4.5, 0.26, 4.9, 0.04), TRIM, (-2.35, 9.9, 0), shade=1.05)
    m.add(solid([(-4.55, 10.16, -2.4), (-4.55, 10.16, 2.4), (-0.4, 10.16, 2.4), (-0.4, 10.16, -2.4), (-0.4, 12.4, 0.0), (-2.4, 12.4, 0.0)], [(0, 1, 2, 3), (0, 1, 5), (1, 2, 4, 5), (3, 0, 5, 4), (2, 3, 4)]), (0x3E464C, 0x464E54))


def sill(m):
    """별을 얹은 무너진 창벽. 원점은 길의 높이에서 창턱 한가운데 밑이고, 턱은 5.6 위에서 길 쪽으로 나와 있다."""
    top = lambda x: 11.0 + 1.6 * noise.noise(Vector((x * 0.6, 7.0, 0))) - 0.25 * abs(x - 3)
    crown = lambda x: 7.6 + 1.7 * math.sqrt(max(1 - (x / 1.5) ** 2, 0))
    wall(m, (-4.0, -0.85), (4.0, -0.85), -14.0, 12.0, 0.66, 1.3, hole=lambda s, y: y > top(s) or abs(s - 4.0) < 1.5 and 5.6 < y < crown(s - 4.0), deep=0.8, fade=0.01)
    for a, b in split(-2.5, 2.5, 4, 0.02):
        m.add(worn(cube(b - a, 0.4, 1.6, 0.05), 0.02, 2), TRIM, ((a + b) / 2, 5.2, 0), shade=random.uniform(1.0, 1.14))
    for x in (-2.0, -0.7, 0.7, 2.0):
        for j in range(3):
            m.add(cube(0.42, 0.42, 1.2 - 0.36 * j, 0.04), TRIM, (x, 4.8 - 0.42 * j, -0.2 - 0.16 * j), shade=1.0 - 0.06 * j)
    path = [(1.5 * s, 7.6 + 1.7 * math.sqrt(1 - s * s)) for s in (-1, -0.9, -0.6, -0.2, 0.2, 0.6, 0.9, 1)]
    for (a, p), (b, q) in zip(path, path[1:]):
        grow = lambda x, y: (x * 1.28, 7.6 + (y - 7.6) * 1.24 + 0.04)
        points = [(x, y, z) for z in (-1.6, -0.7) for x, y in ((a, p), (b, q), grow(b, q), grow(a, p))]
        m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.95, 1.1))


# ---- 굽이의 축에 선 큰 탑. 반지름 15의 몸통을 22m씩 쌓고 머리를 얹는다.

def drum(m):
    r, y, j = 15.0, 0.0, 0
    window = lambda t, y: any(abs((t - c + 180) % 360 - 180) < 3.4 and (4.0 < y < 9.6 or 14.4 < y < 19.4) for c in range(0, 360, 45))
    while y < 21.9:
        tall = 1.1
        for k in range(48):
            t = 7.5 * (k + 0.5 * (j % 2))
            if not window(t, y + tall / 2):
                m.add(curb((r - 0.7, r + random.uniform(0, 0.14)), (y + 0.02, y + tall), (t - 3.68, t + 3.68), 0.03, 8), OLD if j % 7 else TRIM, shade=random.uniform(0.84, 1.08))
        y += tall
        j += 1
    m.add(lathe([(0, 0), (r - 0.9, 0), (r - 0.9, 22), (0, 22)], 24, wear=0), DARK)
    for c in range(8):
        # 창 사이의 버팀벽과 창의 테
        t = 45 * c + 22.5
        for low, high, out in ((0.0, 13.0, 1.5), (13.0, 22.0, 1.0)):
            for k in range(round((high - low) / 1.6)):
                y = low + 1.6 * k
                m.add(curb((r - 0.2, r + out), (y + 0.02, min(high, y + 1.6)), (t - 3.2, t + 3.2), 0.04, 8), TRIM if k % 4 == 3 else OLD, shade=random.uniform(0.86, 1.05))
        for foot, top in ((4.0, 9.6), (14.4, 19.4)):
            path = [(3.6 * s, top - 1.9 + 2.1 * math.sqrt(1 - s * s)) for s in (-1, -0.85, -0.5, 0, 0.5, 0.85, 1)]
            for (a, p), (b, q) in zip(path, path[1:]):
                points = [at(rr, yy, 45 * c + tt) for rr in (r - 0.6, r + 0.3) for tt, yy in ((a, p), (b, q), (b * 1.3, q + 0.6), (a * 1.3, p + 0.6))]
                m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=1.05)
            m.add(curb((r - 0.5, r + 0.5), (foot - 0.4, foot), (45 * c - 4.4, 45 * c + 4.4), 0.01, 5), TRIM, shade=1.08)
    for y in (0.0, 11.4):
        m.add(loft([[tuple(at(a, b, t * 10)) for a, b in ((r, y), (r + 0.4, y), (r + 0.62, y + 0.24), (r + 0.62, y + 0.5), (r + 0.2, y + 0.9), (r, y + 0.9), (r, y))] for t in range(37)], caps=False), TRIM)


def crown(m):
    """탑의 머리. 까치발과 성가퀴를 두르고, 반쯤 내려앉은 뾰족지붕의 서까래가 드러나 있다. 원점은 몸통의 윗면이다."""
    r = 15.0
    m.add(lathe([(0, 0), (r + 1.2, 1.8), (r + 1.2, 2.2), (0, 2.2)], 36, wear=0), DARK)
    for k in range(48):
        for j in range(3):
            m.add(curb((r - 0.3, r + 0.55 + 0.5 * j), (0.1 + 0.62 * j, 0.72 + 0.62 * j), (7.5 * k - 1.5, 7.5 * k + 1.5), 0.0, 9), TRIM, shade=0.9 + 0.06 * j)
    for j in range(3):
        for k in range(44):
            t = 360 / 44 * (k + 0.5 * (j % 2))
            m.add(curb((r + 0.8, r + 1.75), (2.0 + 0.8 * j, 2.78 + 0.8 * j), (t - 4.0, t + 4.0), 0.03, 9), OLD if j else TRIM, shade=random.uniform(0.88, 1.08))
    for k in range(22):
        t = 360 / 22 * k
        ruin = 0.5 + 0.5 * noise.noise(Vector((math.cos(math.radians(t)) * 1.4, math.sin(math.radians(t)) * 1.4, 1.0)))
        if ruin > 0.32:
            for j in range(2 if ruin > 0.5 else 1):
                m.add(curb((r + 0.85, r + 1.72), (4.4 + 0.9 * j, 5.28 + 0.9 * j), (t - 4.4, t + 4.4), 0.04, 9), OLD, shade=random.uniform(0.9, 1.08))
    # 지붕: 남은 슬레이트의 두 면과 앙상한 서까래
    slate = (0x343C44, 0x3C444C, 0x2E363E)
    peak = 25.0
    for k in range(24):
        t = 15 * k
        whole = noise.noise(Vector((math.cos(math.radians(t)) * 1.1, math.sin(math.radians(t)) * 1.1, 6.0))) > -0.12
        slope = lambda f: (13.2 * (1 - f) + 0.3, 3.0 + (peak - 3.0) * f ** 1.12)
        rows = 11
        for j in range(rows):
            if whole and random.random() < 0.93 or j < 2 and random.random() < 0.6:
                (a, p), (b, q) = slope(j / rows), slope((j + 1) / rows)
                points = [at(rr, yy, tt) for rr, yy in ((a + 0.3, p - 0.1), (a + 0.05, p - 0.35), (b, q), (b + 0.2, q + 0.12)) for tt in (t - 7.6, t + 7.6)]
                m.add(solid(points, [(0, 1, 3, 2), (2, 3, 5, 4), (4, 5, 7, 6), (6, 7, 1, 0), (0, 2, 4, 6), (1, 3, 5, 7)]), slate, shade=random.uniform(0.85, 1.15))
        if k % 2 == 0:
            end = 1.0 if whole else random.uniform(0.35, 0.8)
            m.add(tube([at(*slope(end * f / 3), t) for f in range(4)], [0.3, 0.28, 0.24, 0.16], 5, 1), (0x4A4038,))
    m.add(lathe([(0, 23), (0.7, 23), (0.5, 25), (0.18, 25.6), (0.12, 29), (0, 29.2)], 8, wear=0), (0x3E4148,))


def end_gate(m):
    """무대로 나가는 큰 문. 원점은 문턱의 가운데이고 -x가 앞이다. 폭 18, 높이 20이고 두 둥근 탑이 지킨다."""
    door = lambda z, y: abs(z) < 3.4 and y < 6.2 + 2.4 * math.sqrt(max(1 - (z / 3.4) ** 2, 0))
    wall(m, (0.0, -9.0), (0.0, 9.0), -14.0, 18.0, 0.78, 1.5, hole=lambda s, y: door(s - 9.0, y), deep=0.9, fade=0.01)
    m.add(cube(0.6, 9.6, 7.4, 0), DARK, (2.1, 0, 0))
    wall(m, (1.2, -3.7), (1.2, 3.7), 0.0, 9.0, 0.7, 1.4, deep=0.4, fade=0)
    m.add(cube(1.0, 32.0, 5.2, 0), DARK, (1.2, -14.0, 6.2))
    m.add(cube(1.0, 32.0, 5.2, 0), DARK, (1.2, -14.0, -6.2))
    for ring, (grow, x) in enumerate(((1.0, -0.12), (1.14, -0.34), (1.28, -0.56))):
        path = [(3.4 * grow * s, 6.2 + 2.4 * grow * math.sqrt(1 - s * s)) for s in (-1, -0.94, -0.8, -0.58, -0.3, 0, 0.3, 0.58, 0.8, 0.94, 1)]
        for (a, p), (b, q) in zip(path, path[1:]):
            points = [(xx, y, z) for xx in (x, 0.5) for z, y in ((a, p), (b, q), (b * 1.12, 6.2 + (q - 6.2) * 1.12 + 0.03), (a * 1.12, 6.2 + (p - 6.2) * 1.12 + 0.03))]
            m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k) for k in range(4)]), TRIM, shade=random.uniform(0.95, 1.12))
        for side in (-1, 1):
            m.add(lathe([(0, 0), (0.36, 0), (0.36, 0.4), (0.24, 0.6), (0.2, 0.8), (0.2, 5.4), (0.3, 5.5), (0.22, 5.65), (0.4, 6.25), (0, 6.25)], 9, wear=0), TRIM, (x - 0.1, 0, side * 3.65 * grow))
    # 문 위의 장미창과 돌림띠
    for r, w in ((2.2, 0.3), (1.2, 0.16)):
        m.add(hollow([(r - w, -0.3), (r - w, 0.2), (r + w, 0.2), (r + w, -0.3)], 28), TRIM, (-0.2, 12.6, 0), (0, 0, 90), shade=1.1)
    for k in range(12):
        a = math.tau * k / 12
        m.add(tube([(-0.25, 12.6 + 0.4 * math.sin(a), 0.4 * math.cos(a)), (-0.25, 12.6 + 2.1 * math.sin(a), 2.1 * math.cos(a))], [0.09, 0.09], 6, 1), TRIM)
    for y in (9.6, 16.2):
        m.add(mould([(-6.4, y), (6.4, y)], [(0.0, 0.0), (0.05, 0.3), (0.25, 0.46), (0.4, 0.36), (0.5, 0.0)]), TRIM, tilt=(0, -90, 0))
    for side in (-1, 1):
        z = side * 7.8
        y, j = -14.0, 0
        while y < 20.0:
            tall = 0.95
            for k in range(12):
                t = 30 * (k + 0.5 * (j % 2))
                if (y < 17.5 or random.random() < 0.7) and not (abs((t - 180 + 180) % 360 - 180) < 14 and (3.4 < y < 6.0 or 10.4 < y < 13.0)):
                    m.add(curb((1.9, 2.75 + random.uniform(0, 0.08)), (y + 0.015, y + tall), (t - 14.7, t + 14.7), 0.025, 12), TRIM if j % 8 == 7 else OLD, (0.0, 0, z), shade=random.uniform(0.86, 1.08) + min(0.0, (y + 3) * 0.01))
            y += tall
            j += 1
        m.add(lathe([(0, -14), (2.1, -14), (2.1, 19), (0, 19)], 14, wear=0), DARK, (0, 0, z))


# ---- 바람 언덕

GRASS = (0x465240,)


def hill(m):
    """성벽 끝 너머의 바람 언덕. 원점은 꼭대기의 가운데이고 발은 30m 밑의 어둠에 잠긴다. 선돌이 무대를 두르고 부러진 풍차가 섰다."""
    # 갈라진 바위의 몸통 위에 풀이 덮였다.
    def lump(profile, sides, wild, seed):
        rings = []
        for r, y in profile:
            ring = []
            for k in range(sides):
                a = math.tau * k / sides
                c, s = math.cos(a), math.sin(a)
                n = noise.noise(Vector((c * 2.2, s * 2.2, y * 0.11 + seed))) + 0.5 * noise.noise(Vector((c * 6.0, s * 6.0, y * 0.3 + seed)))
                ring.append((r * (1 + wild * n) * c, y + (3.0 * wild * noise.noise(Vector((c * 4, s * 4, seed))) if y < -0.3 else 0.0), r * (1 + wild * n) * s))
            rings.append(ring)
        return loft(rings[::-1], 0.0)
    m.add(worn(lump([(11.4, -0.9), (13.2, -2.2), (14.6, -4.5), (16.0, -7.0), (17.6, -10.0), (19.0, -13.0), (20.6, -16.5), (22.0, -20.0), (23.4, -24.0), (25.0, -30.0)], 72, 0.24, 0.0), 0.3, 0.5), (0x5C6064,), shade=0.95)
    m.add(worn(lump([(3.0, 0.02), (7.0, 0.0), (11.6, -0.1), (13.4, -1.0), (14.9, -2.8), (15.8, -5.2), (16.4, -8.0), (15.0, -9.0)], 72, 0.2, 0.3), 0.12, 0.6), GRASS)
    for k in range(60):
        a, f = random.uniform(0, math.tau), random.random()
        r, y = 13.0 + 11.0 * f, -1.0 - 21.0 * f
        m.add(rock(random.uniform(2.0, 5.0), random.uniform(2.0, 4.6), random.uniform(1.6, 3.6), 2, 11), OLD, (r * math.cos(a), y - 1.6, r * math.sin(a)), (0, -math.degrees(a) + 90, 0), shade=random.uniform(0.8, 1.0) - 0.25 * f)
    # 감아 오르는 옛길
    for k in range(34):
        f = k / 34
        t = 200 - 330 * f
        r, y = 22.5 - 9.5 * f, -16.5 + 16.0 * f
        m.add(curb((r - 0.6, r + 2.2), (y - 1.6, y), (t - 4.6, t + 4.6), 0.08, 5), TRIM if k % 3 else OLD, shade=random.uniform(0.9, 1.12))
    for k in range(13):
        if k not in (3, 9):
            a = math.tau * k / 13
            tall = random.uniform(3.0, 5.4)
            m.add(worn(cube(1.3, tall, 0.8, 0.12), 0.08, 1.4), TRIM, (10.0 * math.cos(a), -0.2, 10.0 * math.sin(a)), (random.uniform(-6, 6), -math.degrees(a) + 90, random.uniform(-5, 5)), shade=random.uniform(0.9, 1.1))
    # 풍차의 몸통
    y, j = 0.0, 0
    while y < 15.0:
        tall, r = 0.95, 4.2 - y * 0.1
        for k in range(14):
            t = 360 / 14 * (k + 0.5 * (j % 2))
            if y < 13 or random.random() < 0.55:
                m.add(curb((r - 0.7, r + random.uniform(0, 0.09)), (y + 0.02, y + tall), (t - 12.6, t + 12.6), 0.03, 13), OLD if j % 6 else TRIM, (0, 0, -3.0), shade=random.uniform(0.88, 1.1))
        y += tall
        j += 1
    m.add(lathe([(0, 0), (3.2, 0), (2.0, 14.5), (0, 14.5)], 14, wear=0), DARK, (0, 0, -3.0))
    m.add(lathe([(3.3, 14.4), (3.4, 14.8), (2.5, 17.6), (0.9, 19.4), (0, 19.6)], 14, wear=0.02), (0x343C44, 0x3C444C), (0, 0, -3.0))
    m.add(tube([(0, 14.6, -2.0), (0, 14.9, 2.4)], [0.4, 0.34], 8, 1), (0x4A4038,))


# ---- 발밑에 펼쳐진 성의 지붕들

SLATE = (0x343C44, 0x3C444C, 0x2E363E)
PANES = {}


def roofs(seed):
    """사방 34m를 채운 지붕들. 원점은 가운데의 처마 높이이고 가장 높은 데도 8을 넘지 않는다. 창에 켜진 불은 lights가 따로 만든다."""
    def make(m):
        random.seed(seed)
        panes = PANES[seed] = []
        for i in range(3):
            for j in range(3):
                x, z = -11.3 + 11.3 * i + random.uniform(-1.0, 1.0), -11.3 + 11.3 * j + random.uniform(-1.0, 1.0)
                y, turn = random.uniform(-6.0, 0.5), random.choice((0, 90)) + random.uniform(-7, 7)
                spin = Matrix.Rotation(math.radians(turn), 3, "Y")
                put = lambda p: tuple(spin @ Vector(p) + Vector((x, y, z)))
                if random.random() < 0.24:
                    # 둥근 모탑
                    r = random.uniform(2.6, 3.6)
                    m.add(lathe([(0, -16), (r, -16), (r, -0.6), (r + 0.4, -0.2), (r + 0.4, 0.3), (0, 0.3)], 12, wear=0.03), OLD, put((0, 0, 0)))
                    m.add(lathe([(r + 0.7, 0.2), (r * 0.72, 2.6), (r * 0.36, 5.2), (0.1, 7.4), (0, 7.4)], 12, wear=0.04), SLATE, put((0, 0, 0)))
                    for a in range(0, 360, 60):
                        if random.random() < 0.5:
                            panes.append((put((r * math.sin(math.radians(a)), -2.4, r * math.cos(math.radians(a)))), turn + a, 0.7, 1.5))
                    continue
                long, wide, high = random.uniform(8.0, 12.0), random.uniform(6.0, 8.4), random.uniform(3.4, 5.2)
                m.add(cube(long, 16, wide, 0), OLD, put((0, -16, 0)), (0, turn, 0), shade=0.9)
                m.add(cube(long + 0.3, 0.4, wide + 0.3, 0), TRIM, put((0, -0.4, 0)), (0, turn, 0))
                # 앞뒤의 박공
                for side in (-1, 1):
                    m.add(solid([put((side * (long / 2 - k), yy, zz)) for k in (0.0, 0.5) for yy, zz in ((0, -wide / 2), (0, wide / 2), (high + 0.4, 0.0))], [(0, 1, 2), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)]), OLD)
                    if random.random() < 0.7:
                        panes.append((put((side * (long / 2 + 0.03), 0.9, 0)), turn + 90 * side, 0.9, 1.5))
                # 비늘처럼 겹친 슬레이트. 몇 장은 떨어져 나갔다.
                rows = 5
                for side in (-1, 1):
                    for k in range(rows):
                        a, b = k / rows, (k + 1) / rows
                        for s, e in split(-long / 2 - 0.3, long / 2 + 0.3, 5, 0.04):
                            if random.random() < 0.95:
                                line = lambda f, up: (high * f + up, side * (wide / 2 + 0.45) * (1 - f))
                                points = [put((xx, yy, zz)) for xx in (s, e) for yy, zz in (line(a, 0.26), line(a, 0.02), line(b, 0.0), line(b, 0.12))]
                                m.add(solid(points, [(0, 1, 2, 3), (4, 5, 6, 7)] + [(q, (q + 1) % 4, 4 + (q + 1) % 4, 4 + q) for q in range(4)]), SLATE, shade=random.uniform(0.8, 1.2))
                    for k in range(3):
                        if random.random() < 0.55:
                            panes.append((put((long * (k - 1) / 3.2, -2.2, side * (wide / 2 + 0.03))), turn + (0 if side > 0 else 180), 0.8, 1.6))
                m.add(cube(long + 0.5, 0.24, 0.4, 0), TRIM, put((0, high, 0)), (0, turn, 0))
                m.add(cube(1.1, high + 1.8, 0.9, 0.04), OLD, put((long * random.uniform(-0.35, 0.35), 0, wide * 0.2)), (0, turn, 0), shade=1.05)
    return make


def lights(seed):
    """roofs의 같은 씨가 남긴 창의 불빛"""
    def make(m):
        if seed not in PANES:
            roofs(seed)(type("Nowhere", (), {"add": lambda *_, **__: None})())
        for at_, turn, w, h in PANES[seed]:
            m.add(cube(w, h, 0.08, 0), (0xFFFFFF,), at_, (0, turn, 0))
    return make


BUILD = [
    ("CastleRoofsA", roofs(5), OPEN), ("CastleRoofsB", roofs(17), OPEN), ("CastleLightsA", lights(5), {"glow": True}), ("CastleLightsB", lights(17), {"glow": True}),
    ("WallWalkA", walk(11), OPEN), ("WallWalkB", walk(29), OPEN), ("WallRib", rib, OPEN), ("WallTorn", torn, OPEN),
    ("CliffFoot", cliff_foot, OPEN), ("CliffKeep", cliff, OPEN), ("GateFront", gate_front, OPEN), ("StarSill", sill, OPEN),
    ("GreatDrum", drum, OPEN), ("GreatCrown", crown, OPEN), ("EndGate", end_gate, OPEN), ("WindHill", hill, {"wall": False, "deep": 1.6}),
]

if __name__ == "__main__":
    export(BUILD)
