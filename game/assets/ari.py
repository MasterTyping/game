"""아리 공주에게 표정을 지을 뼈와 눈꺼풀과 입속을 붙이고, 보스들에게서 되찾은 것을 걸친다. 셋은 뼈대가 같다. 바닥은 -1.7이고 앞은 -z다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/ari.py -- game/assets/ari.glb

몸과 얼굴과 머리카락은 ari_base.blend에서 가져온다. 내려받은 모형을 ari_base.py가 줄이고 뼈대를 심은 것이다.
표정은 princess.py가 심는다.
수정 왕관과 손에 드는 것은 게임이 뼈에 붙여 그린다.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from princess import *

SKIRT = ["Skirt" + n for n in ("F", "FR", "BR", "B", "BL", "FL")]


def cog(p, at, axis, wide, teeth, thick):
    """axis(0은 x, 2는 z)를 보는 톱니바퀴."""
    q = p - v(*at)
    h, x, y = q[:, axis], q[:, 2 - axis], q[:, 1]
    r, t = np.hypot(x, y), np.arctan2(y, x)
    edge = r - wide * (0.86 + 0.14 * np.clip(np.cos(t * teeth) * 3, -1, 1))
    return np.maximum(np.maximum(edge, wide * 0.42 - r), np.abs(h) - thick) * 0.8


def ari_arms(k):
    """도둑의 브로치, 팔랑의 구슬 띠, 째깍의 톱니, 반짝의 꽃잎. 공주의 옷 위에 덧입는다."""
    p = k.p
    y = p[:, 1]
    gold = k.mix(0x8A5A1E, 0xF0BE55, 0.14, 0.2)
    # 두건을 여미던 브로치
    k.on("Chest")
    k.add(ring(p, (0, 0.985, -0.345), (0, 0, 1), 0.05, 0.02), gold)
    k.add(ball(p, (0, 0.985, -0.35), (0.085, 0.085, 0.06)), 0xE8486A)
    # 팔랑의 구슬 띠. 엉덩이에 비스듬히 두른다.
    k.on("Hips")
    loop = [(0.375 * math.cos(t), 0.4 - 0.06 * math.cos(t), -0.03 - 0.35 * math.sin(t)) for t in np.linspace(0, math.tau, 25)]
    k.add(tube(p, loop, [0.013] * 25), 0x8A5A2C)
    for i, at in enumerate(loop[:-1]):
        k.add(ball(p, at, 0.08 if i % 2 else 0.055), (0xFF7A4A, 0x4FB4FF, 0x5FE0B0, 0xF3C65B)[i // 2 % 4] if i % 2 else 0xFFF3D8, 0.005)
    for s, end in ((1, "R"), (-1, "L")):
        # 째깍의 톱니 어깨 장식
        k.on("Arm" + end)
        for i in range(2):
            at = (s * (0.30 + i * 0.1), 1.2, 0.095)
            plate = ball(p, at, (0.30 - i * 0.04, 0.33 - i * 0.05, 0.33 - i * 0.05))
            hole = ball(p, (at[0], 1.17, 0.095), (0.26 - i * 0.04, 0.27 - i * 0.05, 0.27 - i * 0.05))
            k.add(np.maximum(np.maximum(plate, -hole), 1.2 - y), k.mix(0x7A4A24, 0xD08B4A, 0.14))
        k.add(cog(p, (s * 0.45, 1.34, 0.095), 2, 0.15, 9, 0.028), gold)
        k.add(cog(p, (s * 0.31, 1.25, -0.07), 2, 0.085, 8, 0.02), gold)
        k.add(ball(p, (s * 0.31, 1.25, -0.07), (0.07, 0.07, 0.06)), 0x4FD8CC)
    # 반짝의 수정 꽃잎. 앞은 다리가, 뒤는 머리카락이 차지한다.
    k.skirt("Hips", *SKIRT, top=0.384, low=0.064)
    for t in (1.25, 1.95, -1.25, -1.95):
        c, s = math.sin(t), -math.cos(t)
        out, across, down = p[:, 0] * c + (p[:, 2] + 0.03) * s, p[:, 0] * s - (p[:, 2] + 0.03) * c, (0.38 - y) / 0.42
        wide = 0.13 * np.sqrt(np.clip(down * 1.25, 0, 1)) * np.sqrt(np.clip((1.05 - down) * 1.6, 0, 1))
        leaf = np.maximum(np.maximum(np.abs(out - 0.375 - 0.17 * np.clip(down, 0, 1.2) ** 0.8 + across**2 * 1.2) - 0.02, np.abs(across) - wide), np.maximum(-down, down - 1.05) * 0.4) * 0.7
        glow = np.clip(down, 0, 1)[:, None]
        k.add(leaf, (rgb(0xF27CB8) * (1 - glow) + rgb(0xA8F0EA) * glow).astype(np.float32), 0.01)


out, = sys.argv[sys.argv.index("--") + 1:]
base = princess()
rig = base["Skeleton"]
# 색은 그대로 두고, 줄여 볼 때 이음매로 배어 나오는 빈칸의 검은빛만 메운다.
for name in ("AriFace", "AriHair", "AriBody"):
    dye(base[name], lambda at, color: color)
join("AriHead", visage(base["AriFace"], rig) + [base["AriHair"]], rig)
join("Ari", [base["AriBody"]], rig)
BONES = {b.name: (b.parent and b.parent.name, (b.head_local.x, b.head_local.z, -b.head_local.y)) for b in rig.data.bones}
rigs[id(BONES)] = rig
sculpt("AriArms", ari_arms, (-0.8, -0.2, -0.62), (0.8, 1.6, 0.55), 0.0095, 8000, BONES)
export_dressed(out)
