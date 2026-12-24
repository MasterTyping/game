# 외부 에셋

| 파일 | 이름 | 제작 | 라이선스 |
|---|---|---|---|
| `fab/camp.glb` | [Stylized Library — 48 Cozy Interior Props](https://www.fab.com/listings/6150cf8e-8105-4da0-9209-3edbc2afb673) 중 5개 | Daria Borovleva | Fab 스탠다드 |
| `fab/one.glb`, `fab/two.glb` | [Free Chibi Dragons](https://www.fab.com/listings/7bdfe683-38e6-4e7d-8af3-4307d5b8c9f7) | LapaModels | CC BY, AI 생성 |
| `jekkak.glb`의 관절 비율 | [Long-Haired Princess - Image to 3D - SupaVoxel](https://sketchfab.com/3d-models/long-haired-princess-image-to-3d-supavoxel-120bc5b0a87a4fb285c1d42cefd24a69) | inessato93 | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), AI 생성. 관절의 자리만 재어 옮겼고 면과 텍스처는 쓰지 않았다 |
| `fab/cat.glb`, `fab/one.glb`의 꼬리 | [Free cat](https://www.fab.com/listings/cd7afb1b-ae96-4c99-bd4f-9f9af1528471) | LapaModels | CC BY, AI 생성 |
| `fab/bird.glb` | [Yellow Canary](https://www.fab.com/listings/6f93aa0a-f450-440f-897a-9389d05c34d5) | Kilutica 3d | Fab 스탠다드 (Personal) |
| `fab/one.glb`, `fab/two.glb`의 동작 9개 | [Universal Animation Library](https://opengameart.org/content/universal-animation-library), [2](https://opengameart.org/content/universal-animation-library-2) | Quaternius | CC0 |
| `props.glb`, `skin.png` | [UI Pack - Pixel Adventure](https://kenney.nl/assets/ui-pack-pixel-adventure)의 그림을 바탕으로 다시 만듦 | Kenney | CC0 |

네 캐릭터는 `heroes.py`로 고쳤다. 삼각형을 줄이고, 뼈대와 팔을 새로 붙이고, 비율과 색을 바꾸고, 귀, 발톱, 깃 등을 더했다.

나머지는 이 폴더의 스크립트로 직접 만들었다.

## 글꼴과 머그샷

- `fonts/Hahmlet-Bold.ttf`: [Hahmlet](https://github.com/hyper-type/hahmlet), © 2020 The Hahmlet Project Authors, SIL OFL 1.1(`fonts/LICENSE.txt`). Google Fonts의 가변 글꼴에서 굵기 700만 뽑고, 글자 높이가 예전 글꼴과 같도록 줄의 위아래 높이를 0.85와 -0.255로 고쳤다.
- `portraits/*.png`: 이 PC의 이미지 생성 모델로 그리고 표정과 원소 장식을 스크립트로 더했다. 모델은 WAI-NSFW-illustrious-SDXL v14, 화풍 견본은 h94의 IP-Adapter Plus(SDXL)로 넣었다. 견본은 사용자가 준 웹툰 그림 세 장이며 게임에는 들어 있지 않다. 모델의 이용 조건과 견본 그림의 권리는 확인하지 않았으므로 출시 전에 확인한다. 공주의 무지개 머리와 아리 네 장의 장식은 `faces.py`가 git 기록의 예전 공주 그림에 더한다. 다른 사람은 예전 그림으로 덮어쓰므로 `princess`나 `ari`로 시작하는 이름을 골라 실행한다.
