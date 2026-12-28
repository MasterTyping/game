"""오르골의 방. 도는 놋쇠 통과 그 이, 통의 돌기를 튕기는 쇠 빗, 돌지 않는 뚜껑, 벽을 두른 단을 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/chime.py -- \\
    game/assets/dressing/chime.glb [미리보기.png] [만들 모형 이름 ...]

도구와 빛깔은 gothic.py의 것이라 텍스처가 없다. 좌표도 같다: y가 위다. 치수는 sim/src/clock/tune.rs의 수와 같아야 한다.
통에 붙은 것과 벽에 붙은 것은 +x가 축에서 바깥으로 뻗는 쪽이다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *
from kit import worn
from dial import BRASS, BRIGHT, BRONZE, OAK, OLD

PATINA = (0x6E5C38, 0x7A6438, 0x645232)
VERDIGRIS = (0x5E6248, 0x565E46)
STEEL = (0x5A6470, 0x66717C, 0x4E5762)
OPEN = {"wall": False, "deep": 0.8}

HALF, HIGH, SEGMENT = 7.0, 40.0, 8.0
# 통에 박은 세 가락. 수는 음의 높이이고 빈 자리는 쉰다.
TUNE = ((0, 1, 2, 3, 4, None, 3, None, 4, 3, 2, 1, 0, None, None, None), (2, None, 3, None, 4, 3, 2, None, 1, None, 0, None, 1, None, 2, None), (4, 3, 2, 1, 0, None, 1, 2, 3, None, 4, None, None, None, None, None))


def polar(r, t, y):
    a = math.radians(t)
    return (r * math.cos(a), y, -r * math.sin(a))


def curl(r0, r1, t0, t1, y0, y1, n=6):
    """축을 두른 굽은 돌: 반지름 r0에서 r1, 각도 t0에서 t1, 높이 y0에서 y1."""
    points = [polar(r, t0 + (t1 - t0) * k / n, y) for k in range(n + 1) for r, y in ((r0, y0), (r1, y0), (r1, y1), (r0, y1))]
    faces = [(k * 4 + a, k * 4 + (a + 1) % 4, k * 4 + 4 + (a + 1) % 4, k * 4 + 4 + a) for k in range(n) for a in range(4)]
    bm = bent(points, faces + [(0, 1, 2, 3)[::-1], tuple(n * 4 + k for k in range(4))])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def barrel(m):
    """통의 한 토막. 반지름 7, 높이 8이고 다섯을 쌓는다. 놋쇠 판을 징으로 이었고, 닳은 자리마다 녹청이 앉았다."""
    for row in range(4):
        y0, y1 = row * 2.0 + 0.10, row * 2.0 + 1.90
        for k in range(16):
            t = 22.5 * k + (11.25 if row % 2 else 0)
            colors = VERDIGRIS if random.random() < 0.12 else PATINA
            m.add(curl(6.5, 6.86 + random.uniform(-0.02, 0.03), t + 0.25, t + 22.25, y0, y1, 2), colors, shade=random.uniform(0.78, 1.12))
    m.add(lathe([(6.7, 0), (6.7, SEGMENT)], 48, wear=0), DARK)
    for y, wide, far in ((0.0, 0.42, 7.0), (4.0, 0.26, 6.97), (8.0, 0.42, 7.0)):
        m.add(lathe([(6.7, y - wide / 2), (far, y - wide / 2 + 0.04), (far, y + wide / 2 - 0.04), (6.7, y + wide / 2)], 48, wear=0), BRONZE)
    for k in range(32):
        for y in (0.0, 4.0):
            x, h, z = polar(7.0, 11.25 * k, y)
            m.add(lathe([(0.10, -0.02), (0.07, 0.05), (0, 0.07)], 6, wear=0), BRASS, (x, h, z), (0, 11.25 * k, -90))
    # 음을 튕기는 돌기. 아무렇게나가 아니라 노랫말처럼 줄지어 오르내린다. 세 가락이 통을 한 바퀴 돌며 되풀이된다.
    for k in range(48):
        for voice, tune in enumerate(TUNE):
            step = tune[k % len(tune)]
            if step is not None:
                t = 7.5 * k
                m.add(lathe([(0.24, 0), (0.24, 0.05), (0.15, 0.08), (0.12, 0.27), (0.16, 0.31), (0.13, 0.40), (0, 0.44)], 8, wear=0), BRIGHT, polar(6.86, t, 0.72 + 2.5 * voice + 0.42 * step), (0, t, -90))


def tread(half, rest):
    """통에 박힌 이. 반지름 6.7에서 13까지이고 원점은 9.85, 윗면이 y=0, 두께 0.5다."""
    def make(m):
        low, high = -3.15, 3.15
        count = 7 if rest else 9
        for k in range(count):
            x = low + 0.12 + (k + 0.5) * (high - low - 0.24) / count
            if rest:
                # 쉬는 이는 놋쇠 테 안에 흰 돌을 깔아 멀리서도 다르다.
                for s in (-1, 1):
                    m.add(worn(cube(0.80, 0.16, half - 0.22, 0.025), 0.008, 3), (0xA8ACA8, 0x9CA09E, 0xB2B4AE), (x, -0.16, s * (half - 0.14) / 2), shade=random.uniform(0.92, 1.1))
            else:
                m.add(worn(cube(0.64, 0.14, half * 2 - 0.24, 0.02), 0.012, 3), OAK, (x, -0.14, 0), shade=random.uniform(0.85, 1.25))
        for s in (-1, 1):
            m.add(cube(6.3, 0.36, 0.16, 0.035), BRONZE, (0, -0.38, s * (half - 0.08)))
            m.add(cube(6.3, 0.07, 0.10, 0.015), BRASS, (0, -0.06, s * (half - 0.05)))
            for k in range(6):
                m.add(lathe([(0.07, 0), (0.05, 0.04), (0, 0.05)], 6, wear=0), BRASS, (-2.7 + k * 1.05, -0.20, s * half), (90 * s, 0, 0))
        m.add(cube(0.18, 0.42, half * 2, 0.035), BRASS, (high - 0.09, -0.44, 0))
        # 끝의 말린 코와, 통에서 뻗어 받치는 휜 팔
        m.add(tube([(high, -0.3, -half * 0.7), (high + 0.14, -0.42, 0), (high, -0.3, half * 0.7)], 0.10, 6, 3), BRASS)
        for s in ((-1, 1) if rest else (0,)):
            m.add(tube([(low, -2.0, s * 1.4), (low + 1.4, -1.55, s * 1.4), (low + 3.6, -0.85, s * 1.4), (high - 0.7, -0.45, s * 1.4)], [0.28, 0.22, 0.17, 0.12], 8, 4), BRONZE)
            m.add(tube([(low + 1.0, -0.5, s * 1.4), (low + 1.7, -1.0, s * 1.4), (low + 1.1, -1.35, s * 1.4), (low + 0.6, -1.0, s * 1.4)], 0.09, 6, 4), IRON)
            m.add(cube(0.3, 1.1, 0.9, 0.06), IRON, (low + 0.1, -2.3, s * 1.4))
    return make


def comb(m):
    """빗 하나. 원점은 축 위, 첫 이의 윗면 높이다. 네 이가 7.3에서 14.5까지 뻗고, 뒤의 등은 벽까지 간다."""
    rise, low, high = 2.5, 0.32, 1.85
    for k in range(4):
        y = k * rise
        path = [(7.3, y + low + 0.42), (7.5, y + low), (14.5, y + low), (14.5, y + high), (8.6, y + high), (7.5, y + low + 0.86)]
        n = len(path)
        for d, colors, shrink in ((0.46, STEEL, 0.0), (0.56, IRON, 0.13)):
            c = (11, y + (low + high) / 2)
            ps = [(c[0] + (px - c[0]) * (1 - shrink), c[1] + (py - c[1]) * (1 - shrink * 2)) for px, py in path]
            points = [(px, py, s * d / 2) for s in (-1, 1) for px, py in ps]
            bm = bent(points, [tuple(range(n))[::-1], tuple(range(n, 2 * n))] + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)])
            bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
            m.add(worn(bm, 0.01, 2), colors, shade=random.uniform(0.9, 1.1))
        # 튕기는 끝의 납 무게와 닳은 날
        m.add(cube(0.5, 0.36, 0.62, 0.06), BRONZE, (9.0, y + high - 0.52, 0))
        for x in (12.2, 13.2):
            m.add(lathe([(0.14, 0), (0.10, 0.06), (0, 0.08)], 8, wear=0), BRASS, (x, y + (low + high) / 2, 0.29), (90, 0, 0))
            m.add(lathe([(0.14, 0), (0.10, 0.06), (0, 0.08)], 8, wear=0), BRASS, (x, y + (low + high) / 2, -0.29), (-90, 0, 0))
    foot, top = -1.0, rise * 3 + 2.6
    for k in range(7):
        h = (top - foot) / 7
        m.add(worn(cube(1.9, h - 0.05, 1.0, 0.08), 0.015, 1.5), IRON, (15.45, foot + k * h, 0), shade=random.uniform(0.9, 1.15))
    m.add(cube(3.4, 0.5, 0.86, 0.06), BRONZE, (17.9, foot + 0.4, 0))
    m.add(cube(3.4, 0.5, 0.86, 0.06), BRONZE, (17.9, top - 0.9, 0))
    m.add(tube([(16.2, foot + 0.9, 0), (18.0, (foot + top) / 2, 0), (16.2, top - 1.0, 0)], 0.24, 8, 4), BRONZE)
    for y in (foot, top - 0.36):
        m.add(cube(2.1, 0.36, 1.16, 0.08), BRASS, (15.45, y, 0))


def lid(m):
    """통이 돌아도 서 있는 뚜껑. 반지름 7, 윗면이 y=0이고 별 하나를 새겼다. 테두리에 음의 자리 열둘이 있다."""
    m.add(lathe([(0, -0.6), (6.98, -0.6), (7.04, -0.5), (7.04, -0.14), (6.9, -0.06), (0, -0.06)], 48, wear=0), BRONZE)
    tiles = (0x5C6064, 0x6A6E72, 0x52575C)
    pale = (0xA8A290, 0x9C9684)
    for row, (a, b, n) in enumerate(((0.0, 1.5, 12), (1.6, 3.0, 24), (3.1, 4.6, 24), (4.7, 6.1, 36))):
        for k in range(n):
            t = 360 / n
            star = row == 1 and k % 3 == 0 or row == 2 and k % 6 == 0
            m.add(curl(max(a, 0.05), b, t * k + 0.25, t * (k + 1) - 0.25, -0.1, random.uniform(-0.012, 0.0), 2), pale if star else tiles, shade=random.uniform(0.85, 1.12))
    for r in (1.55, 3.05, 4.65, 6.2):
        m.add(curl(r - 0.05, r + 0.05, 0, 359.9, -0.1, 0.008, 48), BRASS)
    for k in range(12):
        m.add(curl(6.3, 6.8, 30 * k - 11, 30 * k + 11, -0.1, 0.0, 4), PATINA, shade=random.uniform(0.85, 1.1))
        x, y, z = polar(6.92, 30 * k + 15, -0.1)
        m.add(lathe([(0.12, -0.3), (0.16, 0.0), (0.08, 0.12), (0, 0.2)], 8, wear=0), BRASS, (x, y, z))


def rim(m):
    """벽을 두른 단의 한 토막. 반지름 15에서 19.8, 22.5도, 윗면이 y=0이고 앞에 디딤돌 하나를 둔다. 원점은 축이고 토막의 가운데가 +x다."""
    half = 11.25
    for row, (a, b, n) in enumerate(((15.02, 16.0, 4), (16.03, 17.4, 3), (17.43, 18.8, 4), (18.83, 20.0, 3))):
        for k in range(n):
            t = 22.5 / n
            m.add(curl(a, b, -half + t * k + 0.06, -half + t * (k + 1) - 0.06, -0.2, random.uniform(-0.03, 0.0), 2), TRIM if row == 0 else OLD, shade=random.uniform(0.82, 1.12))
    m.add(curl(15.1, 20.0, -half, half, -1.25, -0.18, 4), OLD, shade=0.7)
    m.add(curl(14.86, 15.2, -half, half, -0.24, -0.02, 6), TRIM)
    for k in range(5):
        m.add(curl(14.98, 15.3, -half + 4.5 * k + 0.1, -half + 4.5 * k + 4.4, -0.92, -0.26, 1), OLD, shade=random.uniform(0.8, 1.1))
    for k in range(4):
        m.add(curl(14.3, 15.05, -half + 5.62 * k + 0.1, -half + 5.62 * k + 5.5, -1.25, -0.62, 1), TRIM, shade=random.uniform(0.82, 1.05))


def ledge(m):
    """벽에 붙은 쉬는 단. 반지름 13.6에서 19.6, 폭 5.2이고 원점은 16.6, 윗면이 y=0이다. 석상의 손 같은 까치발이 받친다."""
    for i in range(4):
        for k in range(4):
            m.add(worn(cube(1.46, 0.3, 1.26, 0.04), 0.014, 2.2), TRIM if (i + k) % 3 else OLD, (-2.24 + i * 1.5, -0.3, -1.95 + k * 1.3), shade=random.uniform(0.84, 1.1))
    m.add(cube(6.0, 0.52, 5.2, 0.07), OLD, (0, -0.8, 0))
    m.add(cube(0.14, 0.12, 5.24, 0.02), BRASS, (-3.0, -0.12, 0))
    for z in (-1.7, 1.7):
        for k in range(5):
            w = 4.9 - k * 0.98
            m.add(worn(cube(w, 0.66, 0.9 - k * 0.07, 0.07), 0.02, 2), TRIM, (3.0 - w / 2, -1.44 - k * 0.66, z), shade=random.uniform(0.82, 1.12))
        finial(m, (2.7, -5.1, z), 1.6)


def crown(m):
    """통의 발치에서 함께 도는 누운 톱니. 반지름 8.4, 높이 1이다. 태엽통이 이것을 문다."""
    m.add(curl(6.9, 7.8, 0, 359.9, 0.1, 0.7, 60), BRONZE)
    for k in range(48):
        m.add(curl(7.78, 8.4, 7.5 * k - 2.1, 7.5 * k + 2.1, 0.16, 0.64, 1), BRASS, shade=random.uniform(0.85, 1.1))
    m.add(curl(6.9, 7.4, 0, 359.9, 0.68, 0.84, 60), BRASS)


def spring(m):
    """바닥에 누운 태엽통. 반지름 2.2, 높이 1.3이고 위가 트여 감긴 태엽이 보인다."""
    m.add(lathe([(0, 0), (2.2, 0), (2.25, 0.2), (2.1, 0.3), (2.1, 1.0), (2.25, 1.1), (2.2, 1.25), (1.95, 1.25), (1.95, 0.4), (0, 0.4)], 32, wear=0), BRONZE)
    points = [(r * math.cos(a), r * math.sin(a)) for a, r in ((k * 0.42, 0.35 + k * 0.021) for k in range(72))]
    ps = [Vector((x, 0, z)) for x, z in points]
    m.add(tube([tuple(p + Vector((0, 0.9, 0))) for p in ps], 0.055, 4, 1), STEEL)
    for k, (p, q) in enumerate(zip(ps, ps[1:])):
        m.add(bent([(p.x, 0.4, p.z), (q.x, 0.4, q.z), (q.x, 0.92, q.z), (p.x, 0.92, p.z)], [(0, 1, 2, 3)]), STEEL)
        m.add(bent([(p.x, 0.4, p.z), (q.x, 0.4, q.z), (q.x, 0.92, q.z), (p.x, 0.92, p.z)], [(3, 2, 1, 0)]), STEEL)
    m.add(lathe([(0.32, 0.3), (0.32, 1.3), (0.2, 1.45), (0, 1.5)], 10, wear=0), BRASS)
    for k in range(36):
        x, y, z = polar(2.2, 10 * k, 0.5)
        m.add(cube(0.4, 0.4, 0.2, 0.02), BRASS, (x, y, z), (0, 10 * k, 0))


def fly(m):
    """통의 빠르기를 고르는 바람개비. 축은 y이고 높이 3, 날개 넷이 반지름 1.5까지 뻗는다."""
    m.add(lathe([(0, 0), (0.5, 0), (0.4, 0.2), (0.12, 0.3), (0.10, 2.9), (0.2, 3.0), (0, 3.2)], 10, wear=0), BRASS)
    for k in range(4):
        m.add(worn(cube(1.25, 1.5, 0.05, 0.01), 0.02, 2), STEEL, (0.85 * math.cos(math.pi / 2 * k), 1.2, -0.85 * math.sin(math.pi / 2 * k)), (0, 90 * k, 0))
        m.add(cube(1.3, 0.12, 0.1, 0.02), BRONZE, (0.75 * math.cos(math.pi / 2 * k), 1.95, -0.75 * math.sin(math.pi / 2 * k)), (0, 90 * k, 0))
    for k in range(3):
        m.add(lathe([(0.0, 0.34 + k * 0.2), (0.42 - k * 0.08, 0.36 + k * 0.2), (0.42 - k * 0.08, 0.48 + k * 0.2), (0, 0.5 + k * 0.2)], 14, wear=0), BRONZE)


def note(m):
    """꼭대기에 매달린 음의 종. 윗고리가 원점이고 높이 1.5, 두드릴 사람의 빛은 게임이 안에 켠다."""
    m.add(lathe([(0.62, -1.42), (0.70, -1.40), (0.66, -1.25), (0.46, -0.85), (0.38, -0.45), (0.30, -0.26), (0.12, -0.18), (0, -0.16)], 18, wear=0), BRASS)
    m.add(lathe([(0, -0.24), (0.24, -0.32), (0.32, -0.48), (0.40, -0.88), (0.58, -1.26), (0.60, -1.42)][::-1], 18, wear=0), DARK)
    m.add(tube([(-0.12, -0.2, 0), (-0.12, 0.0, 0), (0, 0.1, 0), (0.12, 0.0, 0), (0.12, -0.2, 0)], 0.05, 6, 4), IRON)
    m.add(lathe([(0.49, -0.92), (0.54, -0.98), (0.51, -1.04)], 18, wear=0), BRIGHT)


BUILD = [
    ("ChimeBarrel", barrel, {"wall": False, "deep": 0.4}), ("ChimeTread", tread(1.7, False), OPEN), ("ChimeRest", tread(2.3, True), OPEN), ("ChimeComb", comb, OPEN),
    ("ChimeLid", lid, {"wall": False, "deep": 0.4}), ("ChimeRim", rim, {"wall": False, "deep": 0.5}), ("ChimeLedge", ledge, OPEN), ("ChimeCrown", crown, OPEN),
    ("ChimeSpring", spring, OPEN), ("ChimeFly", fly, OPEN), ("ChimeNote", note, {"wall": False, "deep": 0.3}),
]

if __name__ == "__main__":
    export(BUILD)
