"""종탑의 둘째 방 "쇳물 저울 우물"에만 있는 것. 아직 모형이 없다. 이 방을 짓는 사람이 채운다.

blender -t 4 --background --factory-startup --python-exit-code 1 --python game/assets/scans/bel_scale.py -- game/assets/scans/bel_scale.glb [이름,이름]

- 연장은 `belfry.py`의 것이고 그림은 `belfry.glb`의 것을 함께 쓴다. 새 이름은 `Sca`로 시작한다.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import belfry as b  # noqa: E402

MODELS = {}

if __name__ == "__main__":
    b.build(sys.argv[sys.argv.index("--") + 1], MODELS, *sys.argv[sys.argv.index("--") + 2:][:1], own=False)
