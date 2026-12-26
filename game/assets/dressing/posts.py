"""풍차의 뒷벽에 기댄 큰 기둥들. 도형은 늘 끝에 덧붙이므로 먼저 있던 mill.glb와 따로 굽는다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/dressing/posts.py -- \\
    game/assets/dressing/posts.glb [미리보기.png] [만들 모형 이름 ...]
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from mill import *

# 뒷벽에 기대어 꼭대기로 모이는 큰 기둥들. 0, 17, 34, 50m에서의 x이고 창을 비켜 간다.
POSTS = ((-27.0, -23.5, -20.3, -17.0), (-14.0, -11.8, -11.9, -9.5), (5.6, 5.0, 4.1, 3.0), (25.5, 21.6, 19.6, 16.6))
FLOORS = (0.0, 17.0, 34.0, 50.0)


def posts(low):
    """원점은 탑의 가운데에서 `low`보다 12.5m 위다. 기둥이 기울어 모여 탑이 좁아지는 것이 읽힌다."""
    def lean(xs, y):
        n = max(k for k in range(3) if FLOORS[k] <= y)
        return xs[n] + (xs[n + 1] - xs[n]) * (y - FLOORS[n]) / (FLOORS[n + 1] - FLOORS[n])
    def on(x, y, off=0.95):
        w, d = reach(y)
        return Vector((x, y - low - 12.5, -d * math.sqrt(max(1 - (x / w) ** 2, 0.02)) + off))
    def make(m):
        random.seed(90 + int(low))
        for xs in POSTS:
            ys = [low + 25.0 * k / 8 for k in range(9)]
            m.add(tube([on(lean(xs, y) + random.uniform(-0.08, 0.08) * (0 < k < 8), y) for k, y in enumerate(ys)], [0.62 - 0.2 * y / 50 for y in ys], 8, 8), WOOD, shade=1.25)
            for y in ys[1::3]:
                p = on(lean(xs, y), y)
                m.add(lathe([(0, -0.16), (0.74 - 0.2 * y / 50, -0.16), (0.74 - 0.2 * y / 50, 0.16), (0, 0.16)], 10, wear=0), RUST, tuple(p), shade=1.3)
        # 기둥을 잇는 가로대와 버팀목
        for y in [f for f in (15.6, 32.6, 46.5) if low < f < low + 25.0]:
            ends = [lean(xs, y) for xs in POSTS]
            path = [on(ends[0] + (ends[-1] - ends[0]) * k / 12, y, 0.75) for k in range(13)]
            m.add(tube(path, [0.36] * 13, 6, 1), WOOD, shade=1.15)
            for xs in POSTS:
                x = lean(xs, y - 3.4)
                for side in (-1, 1):
                    a, b = on(x, y - 3.4, 0.9), on(x + side * 3.2, y, 0.8)
                    m.add(tube([a, a.lerp(b, 0.5) + Vector((side * 0.35, -0.35, 0)), b], [0.24, 0.26, 0.22], 6, 4), WOOD, shade=1.1)
    return make


BUILD = [("MillPostsA", posts(0.0), FREE), ("MillPostsB", posts(25.0), FREE)]

if __name__ == "__main__":
    export(BUILD)
