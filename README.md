# 구름 위의 성 (Elemental Secret Castle)

둘이서 함께, 또는 혼자서 하는 3D 액션 게임입니다. Rust와 wgpu로 만들었습니다.

어느 운영체제든 준비를 마치면 명령은 같습니다.

```sh
git lfs install
git clone https://github.com/MasterTyping/game.git
cd game
cargo run --release
```

모델 파일(`*.glb`)은 [Git LFS](https://git-lfs.com)로 받습니다. 먼저 설치해 두지 않으면 모델 대신 짧은 글만 받아져서, 빌드는 되어도 게임이 제대로 켜지지 않습니다. 이미 받아 둔 폴더에서는 `git lfs install`과 `git lfs pull`을 차례로 한 번 실행합니다.

그림, 글꼴, 모델은 실행 파일에 모두 들어갑니다. 첫 빌드는 라이브러리까지 컴파일하느라 오래 걸리고, 그다음부터는 바뀐 것만 다시 컴파일합니다.

## 준비

Rust 1.90 이상이 필요합니다. [rustup](https://rustup.rs)으로 설치하고, 이미 있으면 `rustup update`로 올립니다.

| 운영체제 | 확인한 것 |
|---|---|
| 리눅스 (Ubuntu 24.04) | 빌드, 실행, 테스트 |
| 윈도우 (x86_64) | 리눅스에서 윈도우용으로 컴파일 검사만 했습니다. 실행은 확인하지 못했습니다 |
| macOS (애플 실리콘, 인텔) | 리눅스에서 macOS용으로 컴파일 검사만 했습니다. 실행과 소리는 확인하지 못했습니다 |

### 윈도우

1. [Visual Studio Build Tools](https://visualstudio.microsoft.com/ko/visual-cpp-build-tools/)에서 **C++를 사용한 데스크톱 개발**을 설치합니다.
2. [Git](https://git-scm.com/download/win)과 [Git LFS](https://git-lfs.com), Rust를 설치합니다.
3. PowerShell을 새로 열고 위의 명령을 실행합니다.

### 리눅스

Ubuntu와 Debian에서는 다음을 설치합니다. `libudev-dev`는 게임패드에 쓰입니다.

```sh
sudo apt install build-essential pkg-config libudev-dev git-lfs
```

실행하려면 Vulkan이나 OpenGL ES를 쓸 수 있는 그래픽 드라이버가 있어야 합니다. 소리는 `libasound.so.2`로 내고, 이 파일이 없으면 소리 없이 켜집니다.

### macOS

```sh
xcode-select --install
```

Git LFS는 [git-lfs.com](https://git-lfs.com)에서 받거나, Homebrew가 있으면 `brew install git-lfs`로 설치합니다.

그래픽은 Metal, 소리는 AudioToolbox로 냅니다. 둘 다 macOS에 들어 있어 따로 설치할 것이 없습니다.

## Steam

Steam 연동은 켜야 들어갑니다. SDK의 라이브러리는 `steamworks` 크레이트에 들어 있어 따로 받지 않습니다.

```sh
cargo run --release --features steam
```

- Steam을 켜고 로그인해 두어야 연결됩니다. 연결하지 못해도 게임은 그대로 켜집니다.
- 지금 하는 일은 Steam에 연결하고, Steam 창을 열면 게임을 멈추는 것뿐입니다.
- 개발할 때는 명령을 실행하는 폴더에 앱 번호만 적은 `steam_appid.txt`를 둡니다. 앱을 등록하기 전에는 Valve의 예제 번호 `480`을 씁니다. 이 파일은 배포하지 않습니다.
- 실행 파일만 따로 옮길 때는 `target/release/build/steamworks-sys` 아래의 `steam_api64.dll`(윈도우)이나 `libsteam_api.so`(리눅스)가 필요합니다. 윈도우는 실행 파일 옆에 두고, 리눅스는 그 폴더를 `LD_LIBRARY_PATH`에 넣습니다.

## 실행 파일

`cargo build --release`로 만들면 `target/release/game`(윈도우는 `target\release\game.exe`)에 생깁니다.

## 조작

| 동작 | 1P | 2P | 2P 숫자 키패드 |
|---|---|---|---|
| 이동 | W A S D | 방향키 | 8 4 5 6 |
| 둘러보기 | 마우스 | | |
| 시점 되돌리기 | C, 마우스 가운데 버튼 | | |
| 점프 | Space | Enter | 0, Enter |
| 구르기 | 왼쪽 Shift | 오른쪽 Shift | + |
| 공격 | F, 마우스 왼쪽 버튼 | . | 1 |
| 특수 동작 | G, 마우스 오른쪽 버튼 | / | 2 |
| 대시 | E | , | 3 |
| 무기 바꾸기 | Q | ; | 7 |
| 원소 스킬 | R | ' | 9 |
| 다음 원소 | T | [ | * |
| 원소 바로 고르기 (바람, 물, 흙, 불) | 1 2 3 4 | 7 8 9 0 | |
| 짝의 스킬 (혼자일 때) | V | \ | / |
| 메뉴 (설정) | Tab | Backspace | - |
| 능력치와 가방 | I | = | . |

카메라는 등 뒤에서 따라오며 갈 길을 저절로 비춥니다. 마우스나 오른쪽 스틱으로 돌리면 그 방향을 지키고, 되돌리기를 누르거나 방을 옮기면 다시 저절로 따라옵니다. 마우스는 키보드를 쓰는 사람의 것이고, 둘 다 키보드면 1P의 것입니다. 메뉴나 능력치 창을 열면 마우스가 풀립니다. 보스전에서는 둘이 한 화면을 봅니다.

원소 스킬은 같은 원소라도 1P와 2P가 다릅니다. 지금은 바람의 정원에서만 쓰며, 여덟 스킬의 설명은 [원소 스킬](docs/ELEMENTS.md)에 있습니다.

숫자 키패드는 2P 키와 함께 쓸 수 있습니다. 이동은 방향키로, 나머지는 키패드로 해도 됩니다. Num Lock은 켜져 있든 꺼져 있든 같습니다.

### 시작 화면

위아래로 고르고 Space, Enter, 패드 A로 누릅니다. Esc나 패드 B는 뒤로 가기이고, 첫 메뉴에서는 게임을 끝냅니다. 시작을 누른 장치가 1P가 됩니다.

- **설정:** 음악, 효과음, 흔들림이 적은 화면
- **그래픽:** 전체 화면, 3D 해상도, 그림자, 계단 현상 줄이기, 빛 번짐, 구석 그늘, 수직 동기화. 느리면 3D 해상도부터 낮춥니다.
- **언어 / Language:** 한국어와 영어

값은 왼쪽과 오른쪽으로 바꾸며 바로 적용되고 저장됩니다.

### 컨트롤러

USB나 블루투스로 운영체제에 연결하면 됩니다. 게임을 켠 뒤에 연결해도 되고, A나 Start를 누르면 빈자리에 들어옵니다.

연결됐는지 보거나 버튼을 바꾸려면 시작 화면이나 게임 안의 메뉴에서 **조작**을 엽니다. 두 키보드 자리의 키도 같은 표에 있습니다.

- **연결 확인:** 연결된 컨트롤러의 이름, 자리(1P, 2P, 대기), 배터리가 보입니다. 맨 윗줄에서 버튼을 누르면 그 버튼이 하는 일이 켜지고, 막대를 기울이면 오른쪽의 점이 움직입니다.
- **버튼 바꾸기:** 동작을 고르고 A를 누른 뒤 새 버튼을 누릅니다. 이미 쓰는 버튼이면 두 동작을 맞바꿉니다. Esc나 Select로 그만둡니다.
- 바꾼 버튼은 바로 저장되고 모든 컨트롤러에 함께 적용됩니다. 시작 화면에서 고르는 A와 B, 빈자리에 들어오는 A와 Start, 능력치 창을 열고 메뉴에서 2P가 나가는 Select는 바뀌지 않습니다. Select가 없는 컨트롤러는 메뉴에서 무기 바꾸기를 누르면 능력치 창으로 건너갑니다.

처음 값은 이렇습니다.

| 동작 | Xbox | PlayStation |
|---|---|---|
| 이동 | 왼쪽 스틱 | 왼쪽 스틱 |
| 둘러보기 | 오른쪽 스틱 | 오른쪽 스틱 |
| 시점 되돌리기 | 오른쪽 스틱 누르기 | R3 |
| 점프 | A | ✕ |
| 공격 | X | □ |
| 특수 동작 | B | ○ |
| 무기 바꾸기 | Y | △ |
| 대시 | RB | R1 |
| 구르기 | RT | R2 |
| 메뉴 (설정) | Start | Options |
| 능력치와 가방 | Back | Create/Share |
| 원소 스킬 | LB | L1 |
| 다음 원소 | LT를 짧게 | L2를 짧게 |
| 원소 바로 고르기 (바람, 물, 흙, 불) | LT를 누른 채 Y, X, A, B 또는 십자 버튼 | L2를 누른 채 △, □, ✕, ○ 또는 십자 버튼 |
| 짝의 스킬 (혼자일 때) | 왼쪽 스틱 누르기 | L3 |
| 2P 나가기 | 메뉴를 연 뒤 Back | 메뉴를 연 뒤 Create/Share |

블루투스는 먼저 컨트롤러를 짝짓기 상태로 둡니다.

- **Xbox:** 위쪽의 짝짓기 버튼을 불빛이 빠르게 깜빡일 때까지 누릅니다.
- **PlayStation:** Create(Share)와 PS 버튼을 불빛이 깜빡일 때까지 함께 누릅니다.

그다음 윈도우는 **설정 > Bluetooth 및 장치 > 장치 추가**에서, 리눅스는 블루투스 설정이나 아래 명령으로 짝짓습니다.

```sh
bluetoothctl
scan on            # 컨트롤러의 주소가 나올 때까지 기다린다
pair 주소
trust 주소         # 다음부터 저절로 연결된다
connect 주소
```

## 확인용 실행

`--` 뒤에 붙입니다. 이렇게 켜면 진행 상황을 저장하지 않습니다.

| 옵션 | 하는 일 |
|---|---|
| `--place=Garden` | 그 층에서 시작합니다. `Garden`, `Clock`, `Crystal`, `Heart`, `Throne`, 다시 만드는 `Roof`와 `Well` |
| `--boss=1` ~ `--boss=10` | 그 층의 보스를 해당 단계부터 싸웁니다 |
| `--room=3` | 그 층의 해당 방에서 시작합니다. 방은 서쪽부터 0번입니다 |
| `--folk=Seogi,Talk,8,0,-3.6,190` | 식구 한 사람(`Seogi`, `Jangyeo`, `Dangmok`, `Byeotnwi`)을 그 자세로 그 발자리에 세우고 왼쪽으로 돌립니다(도). 여러 번 적을 수 있습니다 |
| `--near=1,150,2.5,0.8` | `--shot`과 함께 씁니다. 1P(0), 2P(1), 세운 식구(2부터)를 앞에서 오른쪽으로 돈 각도, 거리, 높이에서 가까이 봅니다 |
| `--critters=Folk --shot=60` | 네 식구의 앞, 옆, 뒤, 얼굴과 자세를 한 장에 찍습니다. `Seogi`처럼 적으면 한 사람을 크게 찍습니다 |
| `--film=20` | `--demo`와 함께 쓰면 그 방을 지나는 동안의 화면 스무 장을 film.png 한 장에 모으고 끝냅니다 |
| `--demo` | 두 캐릭터가 자동으로 플레이합니다. Esc로 끝냅니다 |

```sh
cargo run --release -- --place=Crystal --boss=10
```

2인 플레이는 `cargo demo`로 바로 볼 수 있습니다. 위의 옵션을 그대로 덧붙입니다.

```sh
cargo demo                          # 바람의 정원, 두 화면
cargo demo --place=Clock --room=3   # 태엽 탑의 시계판, 한 화면을 함께 보는 방
cargo demo --place=Crystal --room=4 # 온실의 유리 갱, 두 화면
```

테스트는 `cargo test --workspace`로 돌립니다.

## 저장 파일

| 운영체제 | 위치 |
|---|---|
| 윈도우 | `%APPDATA%\wind-castle` |
| 리눅스, macOS | `~/.local/share/wind-castle` (`XDG_DATA_HOME`이 있으면 그 아래) |

게임이 멈추면 같은 폴더에 `crash.txt`가 남습니다.

## 에셋

출처와 사용 조건은 [game/assets/CREDITS.md](game/assets/CREDITS.md)에 있습니다. 다시 배포할 수 없는 에셋이 들어 있으니 저장소의 파일을 따로 나누어 주지 마세요.
