"""너새의 지붕의 땅(yard.glb). 마을의 길은 `sim::roof::ROAD`를 따라 진흙이고, 걷는 데는 평평하다.
다시 짓기: python3 game/assets/scans/yard.py  (치수가 `sim/src/roof.rs`에서 바뀌면 여기의 것도 고친다)
정점 색: 빨강 1은 진흙, 초록 1은 맨 바위.
"""
import json, struct, sys
from pathlib import Path

import numpy as np

AXIS, WALL, RIM = np.array([24.0, 0.0]), 26.0, 44.0


def spot(x, z, r, a):
    a = np.radians(a)
    return np.stack([x + r * np.cos(a), z - r * np.sin(a)], -1)


def noise(p, size, seed):
    """값 잡음. 칸의 모서리마다 정한 값을 매끄럽게 잇는다."""
    q = p / size
    cell = np.floor(q).astype(int)
    f = q - cell
    f = f * f * (3 - 2 * f)
    table = np.random.default_rng(seed).random((128, 128))
    at = lambda i, j: table[(cell[..., 0] + i) % 128, (cell[..., 1] + j) % 128]
    return (at(0, 0) * (1 - f[..., 0]) + at(1, 0) * f[..., 0]) * (1 - f[..., 1]) + (at(0, 1) * (1 - f[..., 0]) + at(1, 1) * f[..., 0]) * f[..., 1]


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def away(p, line):
    """꺾은선까지의 거리."""
    best = np.full(len(p), 1e9)
    for a, b in zip(line[:-1], line[1:]):
        d = b - a
        t = np.clip(((p - a) @ d) / max(d @ d, 1e-9), 0, 1)
        best = np.minimum(best, np.linalg.norm(p - a - t[:, None] * d, axis=1))
    return best


def main():
    road = np.concatenate([[[-18.5, -6.8]], spot(-13.5, 8.4, 5.4, np.linspace(38, 0, 9)), spot(-3.1, 15.1, 5.0, np.linspace(180, 300, 13)), spot(0, 0, 16.5, np.array([300.0]))])
    # 헛간과 집 앞을 지나 마을 밖으로 나가던 옛 길과, 우물로 가는 길
    old = spot(0, 0, 21.5, np.linspace(300, 440, 18))
    well = np.array([[-18.5, -6.8], [-15.5, -9.0], [-13.0, -10.0]])
    away_west = np.array([[-18.5, -6.8], [-26.0, -9.0], [-36.0, -7.0], [-44.0, -10.0]])

    rings = np.concatenate([np.arange(0, 28, 0.32), np.linspace(28, RIM, 34)])
    spokes = 288
    turn = np.arange(spokes) * 2 * np.pi / spokes
    p = np.concatenate([[[0.0, 0.0]], (rings[1:, None, None] * np.stack([np.cos(turn), np.sin(turn)], -1)[None]).reshape(-1, 2)])
    r = np.linalg.norm(p, axis=1)
    rough = noise(p + 300, 1.3, 1) * 0.6 + noise(p + 300, 0.45, 2) * 0.4
    big = noise(p + 300, 5.5, 3)

    mud = 1 - smooth(1.1, 2.7, away(p, road) + (rough - 0.5) * 2.2)
    for line, half in [(old, 1.0), (well, 0.7), (away_west, 1.2)]:
        mud = np.maximum(mud, 0.85 * (1 - smooth(half * 0.5, half + 1.2, away(p, line) + (rough - 0.5) * 2.4)))
    fire = np.linalg.norm(p - [-11.2, -5.6], axis=1)
    mud = np.maximum(mud, 0.9 * (1 - smooth(1.4, 3.2, fire + (rough - 0.5) * 2.0)))
    # 풀밭 군데군데도 헐벗었다.
    mud = np.maximum(mud, 0.6 * smooth(0.66, 0.86, big * 0.6 + rough * 0.4))
    bare = np.clip(0.30 + 0.5 * smooth(30, 42, r) + 0.5 * (big - 0.5), 0, 1)

    # 걷는 데는 발이 묻히지 않게 바닥보다 조금만 낮고, 숲부터는 산자락으로 오른다.
    rise = smooth(26.5, RIM, r)
    y = -0.05 * rough * (r < WALL + 1) - 0.03 * mud + rise * (1.6 * (noise(p + 300, 7.0, 4) - 0.25) + 1.2 * (rough - 0.5) * 0.4) * (1 - smooth(41, RIM, r))

    n = len(rings) - 1
    face = [[0, 1 + (k + 1) % spokes, 1 + k] for k in range(spokes)]
    for i in range(n - 1):
        a, b = 1 + i * spokes, 1 + (i + 1) * spokes
        for k in range(spokes):
            j = (k + 1) % spokes
            face += [[a + k, a + j, b + k], [a + j, b + j, b + k]]
    face = np.array(face, np.uint32)
    at = np.stack([p[:, 0], y, p[:, 1]], -1).astype(np.float32)
    cross = np.cross(at[face[:, 1]] - at[face[:, 0]], at[face[:, 2]] - at[face[:, 0]])
    assert (cross[:, 1] > 0).all(), "아래를 보는 면이 있다"
    normal = np.zeros_like(at)
    for c in range(3):
        np.add.at(normal, face[:, c], cross)
    normal /= np.linalg.norm(normal, axis=1, keepdims=True)
    color = (np.stack([mud, bare, np.zeros_like(mud), np.ones_like(mud)], -1).clip(0, 1) * 255).round().astype(np.uint8)

    parts = [face.reshape(-1).tobytes(), at.tobytes(), normal.astype(np.float32).tobytes(), color.tobytes()]
    views, blob = [], b""
    for part, target in zip(parts, [34963, 34962, 34962, 34962]):
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(part), "target": target})
        blob += part + b"\0" * (-len(part) % 4)
    kinds = [(5125, face.size, "SCALAR", {}), (5126, len(at), "VEC3", {"min": at.min(0).tolist(), "max": at.max(0).tolist()}), (5126, len(at), "VEC3", {}), (5121, len(at), "VEC4", {"normalized": True})]
    doc = {
        "asset": {"version": "2.0"}, "buffers": [{"byteLength": len(blob)}], "bufferViews": views,
        "accessors": [{"bufferView": i, "componentType": c, "count": int(n), "type": t, **more} for i, (c, n, t, more) in enumerate(kinds)],
        "meshes": [{"name": "VilYard", "primitives": [{"indices": 0, "attributes": {"POSITION": 1, "NORMAL": 2, "COLOR_0": 3}}]}],
        "nodes": [{"mesh": 0, "name": "VilYard"}], "scenes": [{"nodes": [0]}], "scene": 0,
    }
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    body = struct.pack("<II", len(text), 0x4E4F534A) + text + struct.pack("<II", len(blob), 0x004E4942) + blob
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).with_name("yard.glb")
    out.write_bytes(struct.pack("<4sII", b"glTF", 2, 12 + len(body)) + body)
    print(out, len(at), "정점", len(face), "면")


if __name__ == "__main__":
    main()
