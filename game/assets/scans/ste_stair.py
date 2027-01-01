"""첨탑의 방1 "엇갈린 계단"에만 있는 것. 아직 모형이 없다. 이 방을 짓는 사람이 채운다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/ste_stair.py -- game/assets/scans/ste_stair.glb [이름,이름]

- 연장은 `steeple.py`의 것이고 그림은 `steeple.glb`의 것을 함께 쓴다. 이름은 `StePillar`처럼 계약서(CONTRACT.md)에 적힌 것을 쓴다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import steeple  # noqa: E402

MODELS = {}

if __name__ == "__main__":
    steeple.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
