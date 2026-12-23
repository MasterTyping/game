# 바람의 성

둘이서 함께, 또는 혼자서 하는 3D 액션 게임입니다. Rust와 wgpu로 만들었습니다.

어느 운영체제든 준비를 마치면 명령은 같습니다.

```sh
git clone https://github.com/MasterTyping/game.git
cd game
cargo run --release
```

그림, 글꼴, 모델은 실행 파일에 모두 들어갑니다. 첫 빌드는 라이브러리까지 컴파일하느라 오래 걸리고, 그다음부터는 바뀐 것만 다시 컴파일합니다.

## 준비

Rust 1.90 이상이 필요합니다. [rustup](https://rustup.rs)으로 설치하고, 이미 있으면 `rustup update`로 올립니다.

| 운영체제 | 확인한 것 |
|---|---|
| 리눅스 (Ubuntu 24.04) | 빌드, 실행, 테스트 |
| 윈도우 (x86_64) | 리눅스에서 윈도우용으로 컴파일 검사만 했습니다. 실행은 확인하지 못했습니다 |
| macOS | 확인하지 못했습니다. 소리는 나지 않습니다 |

### 윈도우

1. [Visual Studio Build Tools](https://visualstudio.microsoft.com/ko/visual-cpp-build-tools/)에서 **C++를 사용한 데스크톱 개발**을 설치합니다.
2. [Git](https://git-scm.com/download/win)과 Rust를 설치합니다.
3. PowerShell을 새로 열고 위의 명령을 실행합니다.

### 리눅스

Ubuntu와 Debian에서는 다음을 설치합니다. `libudev-dev`는 게임패드에 쓰입니다.

```sh
sudo apt install build-essential pkg-config libudev-dev
```

실행하려면 Vulkan이나 OpenGL ES를 쓸 수 있는 그래픽 드라이버가 있어야 합니다. 소리는 `libasound.so.2`로 내고, 이 파일이 없으면 소리 없이 켜집니다.

### macOS

```sh
xcode-select --install
```

소리 출력은 윈도우와 리눅스용만 있어서, macOS에서는 소리 없이 켜집니다.

## 실행 파일

`cargo build --release`로 만들면 `target/release/game`(윈도우는 `target\release\game.exe`)에 생깁니다.

## 조작

| 동작 | 1P | 2P |
|---|---|---|
| 이동 | W A S D | 방향키 |
| 점프 | Space | Enter |
| 구르기 | 왼쪽 Shift | 오른쪽 Shift |
| 공격 | F | . |
| 특수 동작 | G | / |
| 대시 | E | , |
| 무기 바꾸기 | Q | ; |
| 메뉴 | Tab | Backspace |

게임패드도 쓸 수 있습니다.

## 확인용 실행

`--` 뒤에 붙입니다. 이렇게 켜면 진행 상황을 저장하지 않습니다.

| 옵션 | 하는 일 |
|---|---|
| `--place=Garden` | 그 층에서 시작합니다. `Garden`, `Clock`, `Crystal`, `Heart` |
| `--boss=1` ~ `--boss=10` | 그 층의 보스를 해당 단계부터 싸웁니다 |
| `--demo` | 자동으로 플레이합니다 |

```sh
cargo run --release -- --place=Crystal --boss=10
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
