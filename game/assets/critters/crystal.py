"""수정 온실의 정령 넷. 가운데가 원점이고 발밑은 -0.6, 앞은 -z다. 몸은 너비 1.2, 높이 1.1~1.3쯤이고 장식도 원점에서 1.0을 넘지 않는다.

blender --background --factory-startup --python-exit-code 1 --python game/assets/critters/crystal.py -- \
    game/assets/critters/crystal.glb [미리보기.png]
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from clay import *

# ---- 아직 빚지 않은 정령의 자리. 모형을 만들면 지운다.

STUB = {"Root": (None, (0, -0.6, 0)), "Body": ("Root", (0, 0, 0))}


def stub(color):
    def shape(k):
        k.on("Body")
        k.add(ball(k.p, (0, 0, 0), (1.2, 1.2, 1.1)), color)
    return shape


BOX = (-1.05, -0.75, -1.05), (1.05, 1.05, 1.05)
out, *view = sys.argv[sys.argv.index("--") + 1:]
sculpt("SeaWater", stub(0xA9C8EE), *BOX, 0.03, 1500, dict(STUB))
sculpt("Sand", stub(0xF2B84A), *BOX, 0.03, 1500, dict(STUB))
sculpt("Ice", stub(0xDDEAF6), *BOX, 0.03, 1500, dict(STUB))
sculpt("Mineral", stub(0xB82438), *BOX, 0.03, 1500, dict(STUB))
export(out)
if view:
    picture(view[0], {o.name: (i * 1.9 - 2.85, 0) for i, o in enumerate(made)}, (0.5, 2.2))
