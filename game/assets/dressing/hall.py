"""성 안의 벽과 천장. 둥근 천장의 갈비뼈와 판, 벽기둥, 큰 창, 막힌 홍예, 큰 샹들리에를 만든다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/hall.py -- \\
    game/assets/dressing/hall.glb [미리보기.png] [만들 모형 이름 ...]
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1]))
from gothic import *

GREY = (0xA0A2A6,)


def vault(s):
    """가운데 0에서 1, 끝 1에서 0인 뾰족한 홍예의 높이."""
    return math.sqrt(max(4 - (abs(s) + 1) ** 2, 0) / 3)


def web(m):
    n = 6
    s = [-math.cos(math.pi / 2 * k / n) if k < n else 0.0 for k in range(n)] + [0.0] + [math.cos(math.pi / 2 * (n - k) / n) for k in range(1, n + 1)]
    points = [(4 * u, 4.5 * (max(vault(u), vault(v)) - 1), 6 * v) for v in s for u in s]
    w = len(s)
    faces = []
    for j in range(w - 1):
        for i in range(w - 1):
            a, b, c, d = j * w + i, j * w + i + 1, (j + 1) * w + i + 1, (j + 1) * w + i
            faces += [(a, b, c), (a, c, d)] if (i < n) == (j < n) else [(a, b, d), (b, c, d)]
    m.add(bent(points, faces), GREY)


def flat(m, outline):
    m.add(bent([(x, y, 0) for x, y in outline], [range(len(outline))]), GREY)


def crate(w, h, d, y=0.0, z=0.0):
    return lambda m: m.add(cube(w, h, d, 0), GREY, (0, y, z))


def stub_ribs(m):
    for a, b in (((-4, -6), (4, 6)), ((4, -6), (-4, 6)), ((-4, -6), (-4, 6)), ((4, -6), (4, 6)), ((-4, -6), (4, -6)), ((-4, 6), (4, 6))):
        way = [Vector(a).lerp(Vector(b), k / 10) for k in range(11)]
        m.add(tube([(p.x, 4.5 * (max(vault(p.x / 4), vault(p.y / 6)) - 1) - 0.15, p.y) for p in way], 0.18, 5, 1), GREY)


HALL = [
    ("HallSheet", lambda m: flat(m, [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]), {"glow": True}),
    ("HallLunette", lambda m: flat(m, [(-4 * u, 4.5 * vault(u)) for u in [1 - k / 8 for k in range(17)]][::-1]), {"glow": True}),
    ("HallBase", crate(1.3, 0.9, 0.7, 0, 0.35), {}),
    ("HallShaft", crate(1.0, 3.0, 0.5, 0, 0.25), {}),
    ("HallCapital", crate(1.4, 0.9, 0.75, -0.9, 0.375), {}),
    ("HallCorbel", crate(1.2, 1.4, 0.6, -1.4, 0.3), {}),
    ("HallWindow", crate(4.2, 9.0, 0.3, 0, 0.15), {}),
    ("HallGlass", lambda m: flat(m, [(-1.5, 0.9), (1.5, 0.9), (1.5, 6), (0, 8.2), (-1.5, 6)]), {"glow": True}),
    ("HallArcade", crate(8.0, 4.0, 0.25, 0, 0.125), {}),
    ("HallTriforium", crate(8.0, 3.0, 0.25, 0, 0.125), {}),
    ("HallRibs", stub_ribs, {"wall": False}),
    ("HallWeb", web, {"glow": True}),
    ("HallBroken", web, {"glow": True}),
    ("HallRing", lambda m: m.add(tube([(0, 6 * (vault(k / 8) - 1) - 0.15, -6 * k / 8) for k in range(9)], 0.18, 5, 1), GREY), {"wall": False}),
    ("HallPendant", crate(1.4, 2.2, 1.4, -6.7), {"wall": False}),
    ("HallGreatChandelier", crate(3.2, 1.8, 3.2, -6.8), {"wall": False}),
    ("HallGreatFlames", crate(3.0, 0.2, 3.0, -4.9), {"glow": True}),
    ("IronCandelabrum", crate(0.7, 1.8, 0.7), {"wall": False}),
    ("CandelabrumFlames", crate(0.6, 0.15, 0.6, 1.8), {"glow": True}),
    ("HoodedStatue", crate(1.0, 2.6, 1.0), {"wall": False}),
    ("Bookcase", crate(2.4, 4.0, 0.6, 0, 0.3), {}),
]

if __name__ == "__main__":
    export(HALL)
