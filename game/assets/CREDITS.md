# 외부 에셋

| 파일 | 이름 | 제작 | 라이선스 |
|---|---|---|---|
| `fab/camp.glb` | [Stylized Library — 48 Cozy Interior Props](https://www.fab.com/listings/6150cf8e-8105-4da0-9209-3edbc2afb673) 중 5개 | Daria Borovleva | Fab 스탠다드 |
| `fab/one.glb`, `fab/two.glb` | [Free Chibi Dragons](https://www.fab.com/listings/7bdfe683-38e6-4e7d-8af3-4307d5b8c9f7) | LapaModels | CC BY, AI 생성 |
| `fab/cat.glb`, `fab/one.glb`의 꼬리 | [Free cat](https://www.fab.com/listings/cd7afb1b-ae96-4c99-bd4f-9f9af1528471) | LapaModels | CC BY, AI 생성 |
| `fab/bird.glb` | [Yellow Canary](https://www.fab.com/listings/6f93aa0a-f450-440f-897a-9389d05c34d5) | Kilutica 3d | Fab 스탠다드 (Personal) |
| `fab/one.glb`, `fab/two.glb`의 동작 9개 | [Universal Animation Library](https://opengameart.org/content/universal-animation-library), [2](https://opengameart.org/content/universal-animation-library-2) | Quaternius | CC0 |
| `props.glb`, `skin.png` | [UI Pack - Pixel Adventure](https://kenney.nl/assets/ui-pack-pixel-adventure)의 그림을 바탕으로 다시 만듦 | Kenney | CC0 |

네 캐릭터는 `heroes.py`로 고쳤다. 삼각형을 줄이고, 뼈대와 팔을 새로 붙이고, 비율과 색을 바꾸고, 귀, 발톱, 깃 등을 더했다.

나머지는 이 폴더의 스크립트로 직접 만들었다.

## 글꼴과 머그샷

- `fonts/NanumSquareRoundEB.ttf`: 나눔스퀘어라운드, © 2017 NAVER Corporation. `fonts/LICENSE.txt`는 이 PC의 Debian 꾸러미에 든 SIL OFL 1.1이다. 글꼴 파일 자체에는 라이선스 표시가 없으므로 출시 전에 네이버 글꼴 페이지에서 확인한다.
- `portraits/one*.png`, `two*.png`, `cat.png`, `bird.png`: 위의 캐릭터 모형을 `portraits.py`로 그린 밑그림에 `pixel_faces.py`로 표정과 도트를 새로 찍었다. 옷과 털은 모형에서 왔으므로 각 모형의 출처와 조건을 그대로 따른다.
- `portraits/keeper*.png`, `shadow.png`, `palang*.png`, `toad*.png`, `queen*.png`, `cloud*.png`: `portraits.py`와 `pixel_faces.py`에서 직접 만들었다.
