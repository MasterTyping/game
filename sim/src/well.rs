//! 새 층들을 잇는 "우물 마당". 설계는 `docs/REMAKE.md` 6장이고, 다른 층이 다 될 때까지 `--place=Well`로만 연다.
//!
//! 두 탑 사이의 둥근 우물이다. 두 계단이 벽을 반대로 감아 오르다 발코니에서 만난다. 1층은 첫 발코니의 문으로 나가고, 이기면 둘째 발코니로 돌아온다. 2층은 둘째 발코니의 문으로 나가고, 이기면 셋째로 돌아온다.
//! 이긴 식구가 밧줄을 놓으면 덮개가 하나 열려 빛이 한 층 더 내려오고, 같은 밧줄에 매였던 두레박이 풀려 바닥까지 내려가는 지름길이 된다.
//! 둘째 덮개의 밧줄에는 셋째 계단 둘도 매달려 있다. 제자리에는 벽에 박은 들보만 남았고, 덮개가 떨어지면 계단이 그 위로 내려앉아 셋째 발코니까지 이어진다.
//! 셋째 덮개의 밧줄에는 벽 쪽의 넷째 계단 둘이 똑같이 매달려 있다. 3층을 이기면 넷째 발코니로 돌아오고, 떨어진 덮개가 멈춤줄을 놓아 두레박도 거기까지 오르내린다.
//! 4층을 이기면 바닥의 문으로 올라온다. 밥상에서 털어놓는 긴 밤(`Scene::Supper`)이 지나야 넷째 덮개가 열린다. 그 밤에 식구들이 떨어진 덮개의 널로 다섯째 계단 둘을 놓는다.
//! 5층은 다섯째 발코니의 문으로 나가고, 이기면 그 옆의 문 앞으로 돌아온다. 다섯째 덮개까지 열려 우물 위가 다 하늘이다. 화면은 돌아온 둘을 다섯째 계단과 두레박으로 바닥의 상까지 데려가고, 거기서 볕뉘가 국을 푼다.
//! 이어서 서기가 상에 등 덮개 둘을 놓는다. 둘을 다 챙기면 다섯째 발코니의 돌아온 문이 안에서 열리고 그 옆의 등이 켜진다. 문 안은 남탑 꼭대기로 오르는 짐칸이고 장여가 물레에 손을 얹고 있다. 끝 층에서 중간에 나오면 그 문 앞에, 다 걸어 내려오면 바닥의 문에 선다.
//! 서기의 좌판에는 식구들의 살림이 나와 있다. 값은 새 층들이 주는 동전에 맞췄다(`WARES`).
//! 두레박의 규칙은 하나다: 사람이 타면 내려가고, 비면 추에 끌려 도로 올라온다. 둘째 발코니의 틈 앞에 사람이 서면 거기서 멎는다. 줄이 팽팽한 동안에만 난간의 줄도 팽팽해 사람을 붙든다.
//! 자리는 가운데 `AXIS`에서 잰다. 각은 동쪽이 0도이고 남쪽(+z)으로 잰다. 남쪽을 도는 계단이 오른쪽 계단이다.

use std::sync::LazyLock;

use glam::{Quat, Vec2, Vec3};

use crate::camera::{Camera, Shot, View, Way, nearest};
use crate::castle::{Door, Good, Place};
use crate::folk::{Pose, Stand, Who};
use crate::keep::tale::Frame;
use crate::level::{Block, Level, Look};
use crate::roof::{THICK, board};
use crate::rooms::Bot;
use crate::rpg::{BOULDER as EARTH, Event, FAN, HOPPER, STAR, Ware};
use crate::story::{Scene, Speaker};
use crate::works::Deed;
use crate::{Input, Player, RADIUS, World};

pub const AXIS: Vec3 = Vec3::new(24.0, 0.0, 0.0);
/// 벽 안쪽의 반지름과 우물의 깊이.
pub const WALL: f32 = 17.5;
pub const CROWN: f32 = 48.0;
/// 한 층의 높이. 발코니는 이만큼마다 하나씩, 0도와 180도에 번갈아 달렸다.
pub const STOREY: f32 = 8.0;
/// 발코니의 안쪽 끝과 반각. `SHALLOW`는 안쪽 계단과 벽 쪽 계단의 경계다.
pub const RIM: f32 = 9.8;
pub const SHALLOW: f32 = 13.2;
pub const WIDE: f32 = 18.0;
/// 두 계단의 길 가운데와 반폭. 홀수째 계단은 안쪽을, 짝수째 계단은 벽을 따라 돌아 서로를 뚫지 않는다.
pub const INNER: [f32; 2] = [11.4, 1.6];
pub const OUTER: [f32; 2] = [15.2, 2.0];
/// 첫 계단이 땅에서 시작하는 각과, 둘째 계단이 둘째 발코니에 닿는 각.
pub const FOOT: f32 = 120.0;
pub const LANDING: f32 = 162.0;
/// 계단 한 토막의 각.
pub const STEP: f32 = 6.0;
/// 셋째와 넷째 계단이 매달려 있는 높이. 두 번 뛰어 닿는 5.99보다 높아야 자물쇠가 된다.
pub const LIFT: f32 = 7.0;
/// 첫 두 발코니를 받친 돌기둥의 반지름과 각과 반폭. 문에서 나와 도는 화면을 가리지 않게 안쪽 끝에서 물러섰다.
pub const PIER: [f32; 3] = [13.2, 17.0, 0.45];
/// 난간의 높이. 돌난간과 나무 난간이 같다.
pub const PARAPET: f32 = 0.9;

/// 1층의 문과, 이기고 돌아오는 문의 각과 높이. 문은 벽에 났다.
pub const OUT: [f32; 2] = [0.0, STOREY];
pub const BACK: [f32; 2] = [189.0, STOREY * 2.0];
/// 2층의 문. 돌아온 문 바로 옆이고, 1층을 이기면 막은 널이 걷힌다.
pub const UPPER: [f32; 2] = [171.0, STOREY * 2.0];
/// 2층을 이기고 돌아오는 문과, 그 옆의 3층의 문. 막은 널은 2층을 이기면 걷힌다.
pub const HOME: [f32; 2] = [9.0, STOREY * 3.0];
pub const THIRD: [f32; 2] = [-9.0, STOREY * 3.0];
/// 3층을 이기고 돌아오는 문과, 그 옆의 4층의 문. 둘째 발코니의 둘과 같은 각이다.
pub const HIGH: [f32; 2] = [189.0, STOREY * 4.0];
pub const FOURTH: [f32; 2] = [171.0, STOREY * 4.0];
/// 다섯째 발코니의 두 문: 5층에서 돌아오고 끝 층으로 나가는 문과, 5층의 문.
pub const LAST: [[f32; 2]; 2] = [[9.0, STOREY * 5.0], [-9.0, STOREY * 5.0]];
/// 두레박의 각과 반지름과 반폭, 바닥과 둘째 발코니에서의 윗면. 3층을 이기면 `TOP`까지 오른다.
pub const BUCKET: [f32; 5] = [190.0, 8.3, 1.3, 0.3, STOREY * 2.0];
pub const TOP: f32 = STOREY * 4.0;
/// 지나가는 두레박과 머무는 두레박을 가르는 빠르기. 지나가는 동안에는 둘째 발코니의 줄이 처지지 않는다.
const PASSING: f32 = 0.03;
/// 둘째와 넷째 발코니의 틈 앞에 한 사람씩 서서 둘 다 기다릴 때, 한쪽에 머무는 틱.
const TURNS: u32 = 480;
/// 사람이 타거나 내린 뒤 두레박이 기다리는 틱. 짝이 함께 탈 틈이다.
const REST: u32 = 50;
/// 밑에 선 짝이 이만큼 비키지 않으면 내려오는 두레박이 짝을 우물 가운데로 밀어낸다.
const PATIENCE: u32 = 180;
/// 나란히 가는 둘의 어깨 사이.
const SHOULDER: f32 = 1.1;
/// 두레박이 한 틱에 가는 가장 긴 거리와, 그만큼 빨라지는 정도.
const HASTE: [f32; 2] = [0.055, 0.0012];
/// 그렝이에게서 받은 도르래를 끼운 뒤의 가장 긴 거리.
const SWIFT: f32 = 0.09;
/// 돌아온 문 앞의 화면이 자리를 잡는 틱.
const SETTLE: u32 = 50;
/// 두레박이 발코니나 바닥에서 이만큼 떨어지면 그쪽 난간의 줄이 팽팽하다.
pub const TAUT: f32 = 0.25;

/// 상의 윗면 가운데와 반. 의자 둘은 z로 `SEAT`만큼 떨어졌다.
pub const TABLE: (Vec3, Vec2) = (Vec3::new(26.0, 0.78, -3.5), Vec2::new(3.25, 0.5));
pub const SEAT: f32 = 1.05;
/// 솥이 걸린 불의 자리와, 서기의 좌판.
pub const POT: Vec3 = Vec3::new(20.8, 0.0, -3.9);
pub const STALL: [f32; 2] = [13.4, 210.0];
/// 널길 밑의 잠자리와 첫 발코니 밑의 톱질 모탕의 각, 쌓아 둔 기와와 장작의 반지름과 각.
pub const BUNK: f32 = 140.0;
pub const BENCH: f32 = -1.0;
pub const PILE: [f32; 2] = [15.9, -130.0];
pub const LOGS: [f32; 2] = [16.2, 124.4];

/// 이긴 뒤에 너새가 서는 상머리와, 당목이 무릎을 꿇고 앉는 상의 뒤쪽.
const SUPPER: Vec3 = Vec3::new(21.7, 0.0, -2.0);
pub const KNEEL: Vec3 = Vec3::new(27.6, 0.0, -5.7);
/// 반짝이 서는 상의 동쪽 끝. 의자가 그 무게를 견디지 못한다. 두 사람이 다니는 길과 첫 계단에서 떨어졌다.
pub const STONE: Vec3 = Vec3::new(30.5, 0.0, -1.6);

/// 4층을 이긴 뒤 장여가 처음으로 앉는 벽 쪽 걸상과, 그렝이가 앉는 바닥 문 곁의 돌.
pub const SEATED: Vec3 = Vec3::new(25.5, 0.0, TABLE.0.z - SEAT);
pub const BOULDER: Vec3 = Vec3::new(12.8, 0.0, 5.8);
/// 5층을 이긴 뒤 볕뉘가 서서 국을 푸는, 솥과 상머리 사이.
pub const LADLE: Vec3 = Vec3::new(22.0, 0.0, -5.3);

/// 5층을 이긴 뒤 서기가 상에 놓는 두 덮개의 고리. 차례로 버팀과 매듭이 차고 갈 것이다. 그때 서기는 상의 남쪽에 나와 선다.
pub const LAID_OUT: [Vec3; 2] = [Vec3::new(24.1, 1.03, -3.2), Vec3::new(25.35, 1.03, -3.2)];
const OFFERING: Vec3 = Vec3::new(26.5, 0.0, -1.7);
/// 덮개에 손이 닿는 거리.
const GRASP: f32 = 2.1;
/// 끝 층의 문 옆에 선 물레의 가운데 각과 반지름, 그 앞에 선 장여의 발.
pub const WINCH: [f32; 2] = [16.3, 14.9];
pub const WINCHMAN: [f32; 2] = [13.4, 14.9];
/// 두 덮개를 챙긴 뒤 문이 열리기 시작할 때까지의 틱과, 문이 다 열려 등이 켜질 때까지의 틱.
const UNBAR: u32 = 30;
pub const SWING: u32 = 50;

/// 좌판에 나온 물건과 값과 자리. 자리는 좌판과 그 옆의 걸대에서 잰 옆으로 간 거리와 높이다.
/// 새 층에서 줍는 동전은 지붕의 것뿐이고 나머지는 이긴 상이라 다섯 층에 모두 백 닢 남짓이다. 한 번씩 사는 것을 다 사고도 꿀빵 하나가 남게 매겼다.
/// 숨은 발판이 없어 돋보기는 팔지 않고, 층마다 뜀의 높이로 길을 맞춰 놓아 용수철 장화도 팔지 않는다.
pub const WARES: [(Ware, u32, [f32; 2]); 6] = [(Ware::Basket, 12, [-0.95, 0.99]), (Ware::Cake, 25, [0.48, 0.99]), (Ware::Weapon(FAN), 8, [-1.2, 1.25]), (Ware::Weapon(HOPPER), 10, [-0.4, 1.25]), (Ware::Weapon(STAR), 15, [0.4, 1.25]), (Ware::Weapon(EARTH), 20, [1.2, 1.25])];
/// 무기를 건 걸대의 가운데 각과 반지름.
pub const RACK: [f32; 2] = [224.5, 14.2];

/// `WARES[n]`이 놓인 자리. 앞의 둘은 좌판에, 나머지는 걸대에 있다.
fn shelf(n: usize) -> Vec3 {
    let [x, y] = WARES[n].2;
    let [a, r] = if n < 2 { [STALL[1], STALL[0] - 1.0] } else { RACK };
    spot(r, a, y) + turn(a) * Vec3::Z * x
}

/// 창이 난 각과, 창문턱과 꼭대기의 높이와 반폭.
pub const WINDOW: [f32; 4] = [-90.0, 13.5, 20.0, 4.2];
/// 덮개가 풀려 다 떨어질 때까지의 틱.
pub const FALL: u32 = 46;
/// 해의 맞은편 각. 덮개는 이쪽부터 열린다.
pub const SUN: f32 = 24.2;
/// 나무 덮개 한 장의 폭. 첫 장은 해의 맞은편, 벽 위쪽에만 볕을 들인다.
pub const LEAF: f32 = WALL * 2.0 / 5.0;

/// 이기면 차례로 덮개를 여는 층.
pub const LEAVES: [Place; 5] = [Place::Roof, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple];
/// 그 가운데 4층의 차례. 덮개가 열리기 전에 밥상의 밤이 있다.
pub const NIGHT: usize = 3;
/// 밧줄이 풀린 위의 계단이 내려앉을 때까지의 틱.
pub const SINK: u32 = 76;

/// 떨어지는 덮개가 멎는 소리와, 풀린 두레박이 움직이는 소리와, 위의 계단이 내려앉는 소리의 `Event::Cue`.
pub const SLAM: u8 = 0;
pub const LOOSE: u8 = 1;
pub const LAID: u8 = 2;
/// 바닥 문 밑에서 새어 나오는 돌 쪼는 소리. 3층을 이긴 뒤부터 그렝이를 이길 때까지 난다.
pub const TAP: u8 = 3;
/// 끝 층의 문 너머에서 짐칸의 줄이 삐걱이는 소리. 5층을 이긴 뒤부터 그 문 가까이에서 난다.
pub const CREAK: u8 = 4;
/// 상에서 덮개를 집는 소리와, 끝 층의 문이 열리고 등이 켜지는 소리.
pub const TAKE: u8 = 5;
pub const UNLATCH: u8 = 6;

/// `Floor::well`에 놓인다. 저장하지 않는다. 덮개는 이긴 층의 목록에서 되살아난다.
#[derive(Clone, Default, Debug)]
pub struct Works {
    /// 막 이긴 층의 덮개의 밧줄이 풀린 틱과, 그것이 몇째 덮개인지. 이번에 막 이기고 온 것이 아니면 없다.
    pub fell: Option<u32>,
    pub leaf: usize,
    /// 그 덮개에 함께 매달린 계단의 밧줄이 풀린 틱. 이번에 막 풀린 것이 아니면 없다.
    pub freed: Option<u32>,
    /// 막 이기고 돌아왔다. 장면이 시작될 때까지다.
    came: bool,
    /// 이기고 돌아와 아직 아무도 바닥에 닿지 않았다. 이 동안 둘을 벌린다.
    homing: bool,
    /// 비추는 차례: 1은 창, 2는 덮개, 3은 내려앉는 계단, 4는 볕이 닿은 상. `OPENING`은 따로, 열리는 끝 층의 문이다.
    pub(crate) scene: u8,
    /// 끝 층의 문이 열리기 시작한 틱. 이번에 막 열린 것이 아니면 없다.
    pub swung: Option<u32>,
    /// 두레박이 가는 높이와, 움직이기까지 더 서 있을 틱과, 지금 빠르기.
    goal: f32,
    rest: u32,
    speed: f32,
    /// 탄 사람이 밑에 선 짝 위에서 기다린 틱.
    stuck: u32,
    /// 두레박의 네 난간과, 두 발코니의 틈을 막는 난간의 상자.
    rails: Vec<usize>,
    /// 셋째와 넷째와 다섯째 계단마다, 발코니의 두 끝을 막은 줄과 내려앉은 뒤에 밟는 계단. 앞의 것과 뒤의 것 가운데 하나만 제자리에 있다.
    gates: [Vec<usize>; 3],
    stairs: [Vec<usize>; 3],
    pub laid: [bool; 3],
    /// 화면이 안내하는 위의 계단의 수. 두레박을 타는 발코니에서 깨어난 사람이 거기를 떠날 때까지는 두레박 쪽만 본다. 그보다 큰 것은 5층을 이긴 다음이다: `HOMEWARD`는 상으로 내려가는 길, `SERVED`는 상의 덮개 앞, `UPWARD`는 끝 층의 문이다. `BEGUN`은 1층만 이겼을 때다.
    guided: usize,
}

pub fn spot(r: f32, a: f32, y: f32) -> Vec3 {
    let (sin, cos) = a.to_radians().sin_cos();
    AXIS + Vec3::new(r * cos, y, r * sin)
}

/// 상자의 x가 바깥을, z가 각이 커지는 쪽을 보게 돌린다.
pub fn turn(a: f32) -> Quat {
    Quat::from_rotation_y(-a.to_radians())
}

/// 둘레의 `at`에서 가운데를 보는 쪽.
pub fn inward(at: Vec3) -> Vec3 {
    (AXIS - at).with_y(0.0).normalize_or(Vec3::Z)
}

/// `n`번째(0부터) 발코니의 각과 높이와 안쪽 끝.
pub fn balcony(n: usize) -> [f32; 3] {
    [if n % 2 == 0 { 0.0 } else { 180.0 }, STOREY * (n + 1) as f32, RIM]
}

/// `side`(남쪽이 1) 계단의 토막마다의 끝점. 첫째는 땅에서 첫 발코니까지, 둘째는 거기서 둘째 발코니까지다.
pub fn flights(side: f32) -> [Vec<Vec3>; 2] {
    let run = |r: f32, from: f32, to: f32, low: f32| {
        let count = ((to - from).abs() / STEP).round() as usize;
        (0..=count).map(|k| { let t = k as f32 / count as f32; spot(r, side * (from + (to - from) * t), low + STOREY * t) }).collect()
    };
    [run(INNER[0], FOOT, WIDE, 0.0), run(OUTER[0], WIDE, LANDING, STOREY)]
}

/// `side` 쪽 셋째 계단의 토막마다의 끝점. 둘째 발코니에서 셋째 발코니까지다.
pub fn climb(side: f32) -> Vec<Vec3> {
    let count = ((LANDING - WIDE) / STEP).round() as usize;
    (0..=count).map(|k| { let t = k as f32 / count as f32; spot(INNER[0], side * (LANDING + (WIDE - LANDING) * t), STOREY * (2.0 + t)) }).collect()
}

/// `side` 쪽 넷째 계단. 셋째 발코니에서 넷째 발코니까지, 둘째 계단의 두 층 위에서 벽을 따라 돈다.
pub fn reach(side: f32) -> Vec<Vec3> {
    flights(side)[1].iter().map(|p| p + Vec3::Y * STOREY * 2.0).collect()
}

/// `side` 쪽 다섯째 계단. 셋째 계단의 두 층 위에서 안쪽을 돈다.
pub fn last(side: f32) -> Vec<Vec3> {
    climb(side).iter().map(|p| p + Vec3::Y * STOREY * 2.0).collect()
}

/// 오르는 길 여섯: 문에서 오른쪽 계단으로 첫 문까지, 두레박이 내려앉는 데서 왼쪽 계단으로 첫 문까지, 첫 발코니에서 둘째 발코니까지의 둘, 거기서 돌아 셋째 발코니까지의 둘. 저마다 내려오는 차례도 적는다. 셋째 계단을 내려온 사람은 두레박 앞으로 간다.
static LINES: LazyLock<[[Vec<Vec3>; 2]; 6]> = LazyLock::new(|| {
    let on = |x: f32, z: f32| AXIS + Vec3::new(x, 0.0, z);
    let ([low, high], [left, over]) = (flights(1.0), flights(-1.0));
    let up = |x: f32, z: f32| on(x, z) + Vec3::Y * STOREY;
    let first = [on(-14.5, 0.5), on(-11.0, 0.7), on(-8.8, 2.2), on(-7.4, 5.0), on(-6.7, 8.2)].into_iter().chain(low).chain([up(12.0, 1.8), up(13.6, 0.6), up(16.4, 0.0)]).collect();
    let second = [on(-8.2, -2.8), on(-8.2, -8.6)].into_iter().chain(left).chain([up(12.0, -1.8), up(13.6, -0.6), up(16.4, 0.0)]).collect();
    let [right, wrong] = [1.0, -1.0].map(|side| turned(side, doorstep(side, STOREY * 3.0).into()));
    let [first, second, high, over] = [first, second, high, over].map(|line: Vec<Vec3>| { let back = line.iter().rev().copied().collect(); [line, back] });
    [first, second, high, over, right, wrong]
});

/// 셋째 계단이 이어진 뒤의 길. 이미 이긴 첫 문으로 가지 않고, 첫 발코니에서 벽 쪽으로 돌아 둘째 발코니로 이어 오른다.
static LINKED: LazyLock<[[Vec<Vec3>; 2]; 5]> = LazyLock::new(|| {
    let [first, second, _, _, right, wrong] = LINES.clone();
    let on = |[line, _]: [Vec<Vec3>; 2], side: f32| {
        let up: Vec<Vec3> = line[..line.len() - 3].iter().copied().chain(hair(side, STOREY)).chain(flights(side)[1].iter().copied()).collect();
        let down = up.iter().rev().copied().collect();
        [up, down]
    };
    // 이긴 첫 문 앞에서 깨어난 사람은 어느 쪽을 보든 내려가지 않고 위의 계단으로 돈다.
    let door: Vec<Vec3> = [[16.1, 0.0], [14.2, 0.6], [13.4, 1.8], [13.9, 3.3], [14.46, 4.7]].map(|[x, z]| AXIS + Vec3::new(x, STOREY, z)).into();
    [on(first, 1.0), on(second, -1.0), right, wrong, [door.clone(), door]]
});

/// 1층을 이기고 바닥에 내려온 뒤의 길. 이미 이긴 첫 문을 지나 둘째 발코니의 2층 문까지 오른다.
static SECOND: LazyLock<[[Vec<Vec3>; 2]; 3]> = LazyLock::new(|| {
    let [first, second, _, _, door] = LINKED.clone();
    let on = |[up, _]: [Vec<Vec3>; 2], side: f32| {
        let up: Vec<Vec3> = up.into_iter().chain(across_to(side, STOREY * 2.0)).collect();
        let down = up.iter().rev().copied().collect();
        [up, down]
    };
    [on(first, 1.0), on(second, -1.0), door]
});

/// 넷째 계단까지 이어진 뒤의 길. 셋째 발코니에서도 벽 쪽으로 돌아 넷째 발코니의 4층 문까지 간다.
static HIGHER: LazyLock<[[Vec<Vec3>; 2]; 6]> = LazyLock::new(|| {
    let [first, second, _, _, door] = LINKED.clone();
    let [right, wrong] = [1.0, -1.0].map(|side| {
        turned(side, hair(side, STOREY * 3.0).into_iter().chain(reach(side)).chain(across_to(side, TOP)).collect())
    });
    [first, second, right, wrong, door, onward()]
});

/// 다섯째 계단까지 이어진 뒤의 길. 넷째 발코니에서도 안쪽으로 돌아 다섯째 발코니의 5층 문 앞까지 간다.
static HIGHEST: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let [first, second, _, _, door] = LINKED.clone();
    let [right, wrong] = [1.0, -1.0].map(|side| {
        turned(side, hair(side, STOREY * 3.0).into_iter().chain(reach(side)).chain(bend(side, TOP)).chain(last(side)).chain(doorstep(side, STOREY * 5.0)).collect())
    });
    let way = |line: [[f32; 2]; 3], y: f32| { let line = line.map(|[x, z]| AXIS + Vec3::new(x, y, z)).to_vec(); [line.clone(), line] };
    // 바닥의 문을 마주 보던 사람은 돌아선다.
    let back = way([[-17.0, 0.2], [-14.5, 0.5], [-12.5, 0.6]], 0.0);
    // 안쪽 계단의 바깥 난간을 미는 사람은 그 끝을 돌아 나온다.
    let corners = [1, 2, 4].into_iter().flat_map(|n| [1.0, -1.0].map(|s| way(if n % 2 == 0 { [[-13.1, 5.4 * s], [-13.15, 4.8 * s], [-13.0, 4.3 * s]] } else { [[11.1, 5.2 * s], [11.5, 4.7 * s], [12.0, 4.0 * s]] }, STOREY * n as f32)));
    [first, second, right, wrong, door, onward()].into_iter().chain([back]).chain(corners).collect()
});

/// 5층을 이기고 돌아온 사람을 다섯째 계단으로 내려 두레박에 태우는 길. 앞의 것은 발코니에서 어느 쪽을 보든 계단으로 돈다.
static DOWNWARD: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let on = |x: f32, z: f32| AXIS + Vec3::new(x, STOREY * 5.0, z);
    let top = last(1.0);
    let home = vec![on(16.4, 1.7), on(12.6, 2.0), on(11.2, 2.8), top[top.len() - 1], top[top.len() - 2]];
    let stairs = [1.0, -1.0].map(|side| {
        let up: Vec<Vec3> = last(side);
        let down = up.iter().rev().copied().chain(GATE[1][usize::from(side < 0.0)][0][1..].iter().copied()).collect();
        [up, down]
    });
    [[home.clone(), home]].into_iter().chain(stairs).chain(HIGHEST.iter().cloned()).collect()
});

/// 상에 놓인 덮개를 챙길 때까지의 길. 위에서는 `DOWNWARD`처럼 내려오고, 바닥과 첫 두 계단에서는 어디서든 덮개 앞으로 간다.
static ASIDE: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let on = |line: &[[f32; 2]]| -> Vec<Vec3> { line.iter().map(|[x, z]| AXIS + Vec3::new(*x, 0.0, *z)).collect() };
    let [first, second] = [0, 1].map(|n| LINKED[n][1].clone());
    let down = |line: Vec<Vec3>, foot: usize, on: Vec<Vec3>| -> Vec<Vec3> { line[..line.len() - foot].iter().copied().chain(on).collect() };
    let lines = [
        on(&[[-17.0, 0.2], [-14.5, 0.5], [-8.3, 0.4], [-3.0, 0.9], [0.0, 0.5], [0.8, -0.6], [0.8, -1.75]]),
        on(&[[15.0, 0.0], [8.0, 0.8], [2.6, 0.9], [1.0, 0.2], [0.8, -0.6], [0.8, -1.75]]),
        down(first, 5, on(&[[-5.6, 7.2], [-1.6, 3.0], [0.4, 0.9], [0.8, -0.6], [0.8, -1.75]])),
        down(second, 2, on(&[[-6.9, -7.6], [-6.6, -2.4], [-3.0, 0.9], [0.0, 0.5], [0.8, -0.6], [0.8, -1.75]])),
    ];
    DOWNWARD[..3].iter().cloned().chain(lines.map(|l| [l.clone(), l])).chain(HIGHEST[2..].iter().cloned()).collect()
});

/// 덮개를 챙긴 뒤의 길. 상에서 물러나 일찍 돌아, 땅에서 처음 오르던 길로 첫 계단의 발치에 들고, 다섯째 발코니의 끝 층의 문까지 오른다. 그 발코니에서는 어느 쪽을 보든 문으로 간다.
static ROOFWARD: LazyLock<Vec<[Vec<Vec3>; 2]>> = LazyLock::new(|| {
    let out = [[0.8, -1.75], [0.8, -0.4], [-0.6, 0.7], [-4.0, 0.9], [-6.8, 1.6], [-7.9, 3.1], [-7.4, 5.0], [-6.7, 8.2], [-5.7, 9.87]].map(|[x, z]| AXIS + Vec3::new(x, 0.0, z)).to_vec();
    // 마당의 동쪽으로 벗어난 사람도 같은 발치로 데려온다.
    let east = [[15.0, 0.0], [8.0, 0.8], [2.6, 0.9]].map(|[x, z]| AXIS + Vec3::new(x, 0.0, z)).into_iter().chain(out[2..].iter().copied()).collect();
    let near = [[10.6, 1.0], [12.6, 1.3], [14.4, 1.9], [15.9, 2.5]].map(|[x, z]| AXIS + Vec3::new(x, STOREY * 5.0, z)).to_vec();
    let mut lines = HIGHEST.clone();
    for (line, side) in lines[2..4].iter_mut().zip([1.0, -1.0]) {
        let last = doorstep(-side, STOREY * 5.0).map(|p| p * Vec3::new(1.0, 1.0, -1.0));
        let n = line[0].len();
        line[0][n - last.len()..].copy_from_slice(&last);
        line[1] = line[1].iter().copied().skip(last.len()).collect();
        line[1].splice(0..0, last.into_iter().rev());
    }
    [out, east, near].map(|l: Vec<Vec3>| [l.clone(), l]).into_iter().chain(lines).collect()
});

/// 이긴 3층의 문 앞에서 깨어난 사람이 도로 내려가지 않고 벽 쪽 계단으로 도는 길.
fn onward() -> [Vec<Vec3>; 2] {
    let line: Vec<Vec3> = [[10.6, 1.7], [12.4, 1.9], [13.9, 3.3], [14.46, 4.7]].map(|[x, z]| AXIS + Vec3::new(x, STOREY * 3.0, z)).into();
    [line.clone(), line]
}

/// 동쪽 발코니에 안쪽 계단으로 올라온 사람이 -9도의 문 앞으로 가는 자리.
fn doorstep(side: f32, y: f32) -> [Vec3; 4] {
    [[11.6, side * 1.6], [13.0, side * 0.5], [14.4, -1.6], [15.9, -2.5]].map(|[x, z]| AXIS + Vec3::new(x, y, z))
}

/// 서쪽 발코니에서 벽 쪽 계단을 올라온 사람이 안쪽 계단으로 도는 자리.
fn bend(side: f32, y: f32) -> [Vec3; 4] {
    [[-14.46, 4.7], [-13.9, 3.3], [-12.6, 2.9], [-11.6, 3.1]].map(|[x, z]| AXIS + Vec3::new(x, y, side * z))
}

/// 서쪽 발코니에 벽 쪽 계단으로 올라온 사람이 171도의 문 앞으로 가는 자리.
fn across_to(side: f32, y: f32) -> impl Iterator<Item = Vec3> {
    let gate: &[[f32; 2]] = if side > 0.0 { &[[-15.9, 2.5]] } else { &[[-13.9, -3.0], [-13.2, -0.6], [-14.2, 1.5], [-15.9, 2.5]] };
    gate.iter().map(move |[x, z]| AXIS + Vec3::new(*x, y, *z))
}

/// 동쪽 발코니에서 안쪽 계단을 올라온 사람이 벽 쪽 계단으로 도는 자리.
fn hair(side: f32, y: f32) -> [Vec3; 3] {
    [[11.6, 3.1], [12.6, 2.9], [13.9, 3.3]].map(|[x, z]| AXIS + Vec3::new(x, y, side * z))
}

/// 둘째 발코니에서 2층의 문 앞에 선 사람과, 넷째 발코니에서 4층의 문 앞에 선 사람의 길. 어느 쪽을 보고 들어서든 문으로 가고, 앞만 눌러도 문 앞에 머문다.
static THRESHOLD: LazyLock<[[[Vec<Vec3>; 2]; 1]; 2]> = LazyLock::new(|| {
    [STOREY * 2.0, TOP].map(|y| { let line = vec![AXIS + Vec3::new(-10.6, y, 2.5), AXIS + Vec3::new(-15.9, y, 2.5)]; [[line.clone(), line]] })
});

/// 둘째 발코니에서 돌아 `side` 쪽 셋째 계단을 오르고 `on`으로 이어지는 길과, 그 길을 내려와 두레박 앞으로 가는 길.
fn turned(side: f32, on: Vec<Vec3>) -> [Vec<Vec3>; 2] {
    let up: Vec<Vec3> = bend(side, STOREY * 2.0).into_iter().chain(climb(side)).chain(on).collect();
    let down = up[4..].iter().rev().copied().chain(gate(side).into_iter().skip(1)).collect();
    [up, down]
}

/// 셋째 계단의 발치에서 난간의 틈을 지나 두레박까지.
fn gate(side: f32) -> Vec<Vec3> {
    let near = if side > 0.0 { [-10.9, 0.6] } else { [-10.9, -2.4] };
    [climb(side)[0] - AXIS, Vec3::new(near[0], STOREY * 2.0, near[1]), Vec3::new(-10.4, STOREY * 2.0, -1.5), Vec3::new(-8.3, STOREY * 2.0, -1.45)].map(|p| AXIS + p).into()
}

/// 위의 계단이 이어진 뒤 난간의 틈 앞에서만 쓰는 길. 어느 쪽을 보고 들어서든 두레박으로 간다. 뒤의 것은 넷째 발코니의 것이다.
static GATE: LazyLock<[[[Vec<Vec3>; 2]; 2]; 2]> = LazyLock::new(|| {
    [0.0, STOREY * 2.0].map(|up| [1.0, -1.0].map(|side| { let line: Vec<Vec3> = gate(side).into_iter().map(|p| p + Vec3::Y * up).collect(); [line.clone(), line] }))
});

const SHOT: Shot = Shot { back: 6.5, up: 3.4, ahead: 5.0, aim: 1.0, lens: 64.0, solid: true };

/// 두레박을 타는 두 발코니에서, 이기고 돌아온 문 위에서 우물 건너와 두레박의 밧줄을 내다본다. 등 뒤가 벽이라 눈은 문 위에 머물고 사람 쪽으로 고개를 돌린다.
/// 앞이 두레박 쪽이라, 앞만 누르면 난간의 틈으로 가서 탄다.
const fn across(y: f32) -> View {
    View::Rail { run: [Vec3::new(12.0, y, -5.4), Vec3::new(12.0, y, 2.6)], eye: [Vec3::new(7.2, y + 4.2, -3.4), Vec3::new(7.2, y + 4.2, 0.6)], look: [Vec3::new(17.0, y, -3.4), Vec3::new(17.0, y, 0.6)], lens: 68.0 }
}
/// 두레박을 탄 사람. 우물의 둘레를 따라 큰 창 쪽을 보며 함께 내려간다. 발코니와 돌기둥은 화면의 등 뒤와 오른쪽 밖에 있다.
const RIDE: View = View::Chase { way: Way::Line(Vec3::new(-0.275, 0.0, -0.961)), shot: Shot { back: 6.4, up: 2.9, ahead: 2.0, aim: 0.2, lens: 62.0, solid: false } };

/// 큰 창. 이길 때마다 늘 이 화면 하나다. 둘 다 멈춘 화면이라 흔들림을 줄인 설정에서도 비춘다.
const PANE: View = View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(24.0, 16.8, -12.4); 2], look: [Vec3::new(24.0, 19.6, -60.0); 2], lens: 50.0 };
/// 덮개를 바로 밑에서 올려다본다. 널이 이쪽으로 떨어지고 그 뒤로 하늘이 열린다.
const DROP: [View; 5] = [
    View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(32.0, 25.4, -1.0); 2], look: [Vec3::new(36.0, 44.0, 5.0); 2], lens: 72.0 },
    View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(25.0, 25.4, -2.0); 2], look: [Vec3::new(30.0, 44.0, 3.0); 2], lens: 72.0 },
    View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(18.5, 27.0, -5.0); 2], look: [Vec3::new(23.5, 44.0, 0.0); 2], lens: 72.0 },
    View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(20.5, 1.9, -0.6); 2], look: [Vec3::new(18.6, 30.0, -2.0); 2], lens: 74.0 },
    // 마지막 덮개는 바로 밑의 벽 쪽에서 본다. 가운데에서는 먼저 떨어져 매달린 두 장이 가린다.
    View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(9.2, 33.0, -7.6); 2], look: [Vec3::new(15.5, 48.0, -3.8); 2], lens: 80.0 },
];
/// 넷째 덮개까지 열려 처음으로 볕이 닿은 상.
const SUNLIT: View = View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(27.6, 2.9, 2.6); 2], look: [Vec3::new(25.2, 1.5, -3.6); 2], lens: 58.0 };
/// 두 덮개를 다 챙기자 장여가 여는 다섯째 발코니의 문. 우물 쪽에서 문과 짐칸과 물레를 함께 본다.
const UNBARRED: View = View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(33.2, 42.3, -0.6); 2], look: [Vec3::new(40.0, 41.5, 3.1); 2], lens: 58.0 };
/// 매달렸던 두 계단이 들보 위로 내려앉는 것을 우물 건너에서 본다. 둘째 것은 셋째 발코니 쪽이고, 셋째 것은 밤새 놓은 다섯째 계단이 넷째 발코니에서 오르는 것이다.
const STAIRS: [View; 3] = [
    View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(27.0, 21.5, 0.0); 2], look: [Vec3::new(12.0, 19.4, 0.0); 2], lens: 64.0 },
    View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(21.0, 29.5, 0.0); 2], look: [Vec3::new(36.0, 27.4, 0.0); 2], lens: 64.0 },
    View::Rail { run: [Vec3::ZERO; 2], eye: [Vec3::new(31.5, 36.2, 0.0); 2], look: [Vec3::new(14.0, 35.6, 0.0); 2], lens: 72.0 },
];

/// `lamps`의 이 번호부터 여섯씩은 셋째와 넷째와 다섯째 계단의 들보에 선 등이다.
const BEAMS: usize = 19;
/// 켜진 등의 발. 첫 문의 양옆, 두 계단의 발치, 상의 끝, 좌판, 돌아오는 문의 옆, 벽을 감고 오르는 널길, 첫 문 안의 층계참, 연장 시렁의 옆, 두 돌계단의 뒤, 셋째와 넷째와 다섯째 발코니의 돌아오는 문 옆, 셋째 계단의 바깥 들보, 넷째 계단의 안쪽 들보, 다섯째 계단의 바깥 들보다.
pub fn lamps() -> [Vec3; 37] {
    let [r, a] = STALL;
    let walk = |a: f32| spot(17.0, a, STOREY * (1.0 + (a.abs() - WIDE) / (LANDING - WIDE)));
    // 화면이 난간 위를 지나가므로 난간 밖, 벽에 박은 들보 위에 선다.
    let over = |a: f32| spot(14.9, a, STOREY * (2.0 + (LANDING - a.abs()) / (LANDING - WIDE)) - 0.33);
    let high = |a: f32| over(a) + Vec3::Y * STOREY * 2.0;
    let under = |a: f32| (walk(a) + Vec3::Y * (STOREY * 2.0 - 0.33)) - inward(walk(a)) * (12.8 - 17.0);
    [walk(52.0), walk(-52.0), walk(118.0), walk(-126.0), spot(16.9, 7.0, STOREY), spot(16.9, -5.2, STOREY), spot(13.7, FOOT + 3.0, 0.0), spot(13.7, -FOOT - 3.0, 0.0), TABLE.0.with_y(0.0) + Vec3::new(4.1, 0.0, 0.5), spot(r - 0.6, a - 9.5, 0.0), spot(16.9, 196.0, STOREY * 2.0), spot(16.6, 166.5, 0.0), spot(22.7, 2.4, STOREY + 0.8), spot(16.7, -13.5, 0.0), spot(16.9, 90.0, 0.0), spot(16.9, -92.0, 0.0), spot(16.9, 15.8, STOREY * 3.0), spot(16.9, 196.0, TOP), spot(16.9, 15.8, STOREY * 5.0), over(132.0), over(-132.0), over(84.0), over(-84.0), over(36.0), over(-36.0), under(48.0), under(-48.0), under(96.0), under(-96.0), under(144.0), under(-144.0), high(132.0), high(-132.0), high(84.0), high(-84.0), high(36.0), high(-36.0)]
}

/// `n`번째 덮개의 밧줄을 맨 말뚝의 각. 그 층의 문 옆 벽에 박혔다.
pub fn peg(n: usize) -> f32 {
    (match n { 1 => UPPER[0], 2 => THIRD[0], 3 => FOURTH[0], 4 => LAST[1][0], _ => balcony(n)[0] }) - 7.5
}

/// 이정표마다 옆에서 깨어나는 자리: 땅, 첫 문 앞, 네 층에서 돌아오는 문 앞.
/// 땅의 것은 등 뒤의 벽이 화면을 들어 올리지 않을 만큼 바닥의 문에서 떨어졌다.
const CAMPS: [Vec3; 6] = [Vec3::new(15.5, 0.0, 0.7), Vec3::new(37.6, STOREY, 0.0), Vec3::new(10.6, STOREY * 2.0, -1.4), Vec3::new(35.8, STOREY * 3.0, 1.7), Vec3::new(10.6, TOP, -1.4), Vec3::new(35.8, STOREY * 5.0, 1.7)];

pub(crate) fn level() -> Level {
    let v = Vec3::new;
    let mut l = Level::rooms(Place::Well, &[[0.0, 48.0]], 48.0);
    // 가운데에서 `r`, 각 `a`에 돌려 놓는 상자.
    let put = |l: &mut Level, at: Vec3, half: Vec3, a: f32, look: Look| {
        l.blocks.push(Block { center: at, half, rot: turn(a), look });
        l.blocks.len() - 1
    };
    l.disc(AXIS, WALL + 0.4, 0.0, 2.0);
    for a in (0..60).map(|n| n as f32 * STEP + STEP / 2.0) {
        put(&mut l, spot(WALL + 0.5, a, 25.0), v(0.5, 27.0, (WALL + 1.0) * 3f32.to_radians().tan()), a, Look::Stage);
    }
    for side in [1.0, -1.0] {
        let [low, high] = flights(side);
        for (n, ends) in low.windows(2).enumerate() {
            board(&mut l, [ends[0], ends[1]], INNER[1], 0.0, Look::Stage);
            let a = side * (FOOT - STEP * (n as f32 + 0.5));
            // 돌계단의 밑은 땅까지 찼다.
            let top = ends[0].y - 0.12;
            put(&mut l, spot(INNER[0], a, top / 2.0 - 0.5), v(INNER[1], top / 2.0 + 0.5, INNER[0] * 3f32.to_radians().tan()), a, Look::Stage);
        }
        for ends in high.windows(2) {
            board(&mut l, [ends[0], ends[1]], OUTER[1], 0.0, Look::Stage);
        }
        // 돌난간은 화면도 막아, 눈이 계단 너머에 서서 난간이 사람을 가리는 일이 없다.
        for (rails, r, look) in [(&low, INNER[0] - INNER[1] + 0.15, Look::Stage), (&low, INNER[0] + INNER[1] - 0.15, Look::Stage), (&high, OUTER[0] - OUTER[1] + 0.1, Look::Unseen)] {
            for ends in rails.windows(2) {
                let out = |p: Vec3| p - inward(p) * (r - (p - AXIS).with_y(0.0).length()) + Vec3::Y * PARAPET;
                let rail = board(&mut l, [out(ends[0]), out(ends[1])], 0.13, 0.0, look);
                let b = &mut l.blocks[rail];
                (b.center, b.half.y) = (b.center - Vec3::Y * (PARAPET - THICK) / 2.0, PARAPET / 2.0);
            }
        }
    }
    // 셋째 위의 계단은 이어질 때까지 땅속에 두고, 발코니의 두 끝에는 줄을 친다.
    let (mut gates, mut stairs) = ([const { vec![] }; 3], [const { vec![] }; 3]);
    for (n, [r, half], from, y) in [(0, INNER, LANDING, STOREY * 2.0), (1, OUTER, WIDE, STOREY * 3.0), (2, INNER, LANDING, TOP)] {
        for side in [1.0, -1.0] {
            let line = [climb, reach, last][n](side);
            for ends in line.windows(2).map(|w| [w[0], w[1]]) {
                stairs[n].push(board(&mut l, ends, half, 0.0, Look::Stage));
                // 넷째 계단의 바깥은 벽이다.
                for r in [r - half + 0.1, r + half - 0.1].into_iter().take(2 - n % 2) {
                    let out = |p: Vec3| p - inward(p) * (r - (p - AXIS).with_y(0.0).length()) + Vec3::Y * PARAPET;
                    let rail = board(&mut l, ends.map(out), 0.1, 0.0, Look::Unseen);
                    let b = &mut l.blocks[rail];
                    (b.center, b.half.y) = (b.center - Vec3::Y * (PARAPET - THICK) / 2.0, PARAPET / 2.0);
                    stairs[n].push(rail);
                }
            }
            gates[n].push(put(&mut l, spot(r, side * from, y + PARAPET / 2.0), v(half, PARAPET / 2.0, 0.13), side * from, Look::Unseen));
        }
    }
    for n in 0..5 {
        let [a, y, rim] = balcony(n);
        let count = (WIDE * 2.0 / STEP) as usize;
        for k in 0..count {
            let at = a - WIDE + STEP * (k as f32 + 0.5);
            // 두 끝의 판은 계단의 비탈 위로 넘지 않는다.
            let over = if k == 0 || k + 1 == count { 0.0 } else { 0.2 };
            put(&mut l, spot((rim + WALL) / 2.0, at, y - THICK / 2.0), v((WALL - rim) / 2.0, THICK / 2.0, (rim + WALL) / 2.0 * 3f32.to_radians().tan() + over), at, Look::Stage);
            // 두레박을 타고 내리는 데만 난간이 없다.
            if n % 2 == 0 || !(BUCKET[0] - 6.0..BUCKET[0] + 6.0).contains(&at) {
                put(&mut l, spot(rim + 0.15, at, y + PARAPET / 2.0), v(0.15, PARAPET / 2.0, rim * 3f32.to_radians().tan() + 0.02), at, Look::Unseen);
            }
        }
        if n < 2 {
            for side in [-1.0, 1.0] {
                let at = a + side * PIER[1];
                put(&mut l, spot(PIER[0], at, (y - THICK) / 2.0), v(PIER[2], (y - THICK) / 2.0, PIER[2]), at, Look::Stage);
            }
        }
    }
    // 다섯째 발코니의 두 끝에서 계단이 닿지 않는 벽 쪽은 가름대가 막는다.
    for a in [-WIDE, WIDE] {
        put(&mut l, spot(OUTER[0], a, STOREY * 5.0 + PARAPET / 2.0), v(OUTER[1], PARAPET / 2.0, 0.13), a, Look::Unseen);
    }

    let (top, half) = TABLE;
    l.wall(v(top.x - half.x, 0.0, top.z - half.y), v(top.x + half.x, top.y, top.z + half.y), Look::Unseen);
    for z in [-SEAT, SEAT] {
        l.wall(v(top.x - half.x, 0.0, top.z + z - 0.18), v(top.x + half.x, 0.46, top.z + z + 0.18), Look::Unseen);
    }
    l.wall(POT - v(0.8, 0.0, 0.8), POT + v(0.8, 1.0, 0.8), Look::Unseen);
    let [r, a] = STALL;
    put(&mut l, spot(r - 1.0, a, 0.5), v(0.4, 0.5, 1.3), a, Look::Unseen);
    // 잠자리는 벽을 따라 휘어 칸마다 상자를 둔다. 사람의 키보다 높아 화면도 막는다.
    for a in [BUNK - 6.8, BUNK, BUNK + 6.8] {
        put(&mut l, spot(16.95, a, 1.3), v(0.6, 1.3, 1.05), a, Look::Stage);
    }
    // 잠자리의 끝과 벽 사이에 사람이 끼지 않게 장작을 쌓았다.
    put(&mut l, spot(LOGS[0], LOGS[1], 0.6), v(1.2, 0.6, 1.4), LOGS[1], Look::Unseen);
    put(&mut l, spot(WALL - 1.2, BENCH, 0.5), v(0.6, 0.5, 1.8), BENCH, Look::Unseen);
    put(&mut l, spot(PILE[0], PILE[1], 0.3), v(1.0, 0.3, 1.3), PILE[1], Look::Unseen);
    let [a, r] = RACK;
    put(&mut l, spot(r, a, 0.9), v(0.12, 0.9, 1.75), a, Look::Unseen);
    // 큰 솥 곁에 앉은 사람과 좌판 뒤의 서기는 부딪히지 않는다. 자리만 비워 둔다.
    let [a, r, half, _, high] = BUCKET;
    // 자리는 `step`이 정하므로 두 끝을 같은 데에 둔다.
    l.mover(spot(r, a, high), spot(r, a, high), Vec2::splat(half * 2.0), 1.0, 0.0);
    let block = l.floor_mut().movers[0].block;
    l.blocks[block].rot = turn(a);
    let deck = spot(r, a, high + PARAPET / 2.0);
    let rail = |l: &mut Level, x: f32, z: f32, half: Vec3| put(l, deck + turn(a) * v(x, 0.0, z), half, a, Look::Unseen);
    let long = v(half, PARAPET / 2.0, 0.08);
    let rails = vec![rail(&mut l, 0.08 - half, 0.0, v(long.z, long.y, long.x)), rail(&mut l, 0.0, half - 0.08, long), rail(&mut l, 0.0, 0.08 - half, long), rail(&mut l, half - 0.08, 0.0, v(long.z, long.y, long.x)), rail(&mut l, RIM + 0.15 - r, 0.0, v(0.15, long.y, 1.05)), rail(&mut l, RIM + 0.15 - r, 0.0, v(0.15, long.y, 1.05))];
    l.blocks[rails[5]].center.y += TOP - high;
    l.floor_mut().well.rails = rails;

    // 등의 기둥과 덮개의 밧줄을 맨 말뚝은 몸이 뚫고 지나가지 않는다.
    for (n, at) in lamps().into_iter().enumerate() {
        l.wall(at - v(0.1, 0.0, 0.1), at + v(0.1, 2.2, 0.1), Look::Unseen);
        // 위의 계단의 들보에 선 등은 그 계단이 내려앉기 전에는 디딜 것이 되지 않는다.
        if let Some(stairs) = n.checked_sub(BEAMS).and_then(|n| stairs.get_mut(n / 6)) {
            stairs.push(l.blocks.len() - 1);
        }
    }
    stairs.iter().flatten().for_each(|&n| l.blocks[n].center.y -= 1000.0);
    (l.floor_mut().well.gates, l.floor_mut().well.stairs) = (gates, stairs);
    for n in 0..5 {
        put(&mut l, spot(WALL - 0.3, peg(n), balcony(n)[1] + 0.6), v(0.45, 0.6, 0.15), peg(n), Look::Unseen);
    }

    // 발코니의 테를 넘어서자마자 돌아, 두레박이 움직이기 전에 자리를 잡는다. 바닥에서 뛴 사람의 화면은 돌리지 않게 높은 데까지만 둔다.
    l.shot(v(14.7, 7.0, -3.1), v(17.4, TOP + 2.5, 0.2), RIDE);
    // 넷째 발코니의 문 쪽 절반에서는 문을 본다. 두레박 쪽 화면은 문을 등진다.
    l.shot(v(6.0, TOP - 0.5, 0.9), v(13.0, TOP + STOREY - 1.0, 4.6), View::Chase { way: Way::Stairs(&THRESHOLD[1]), shot: SHOT });
    l.shot(v(6.0, STOREY * 2.0 - 0.5, -4.2), v(14.8, STOREY * 3.0 - 1.0, 4.2), across(STOREY * 2.0));
    l.shot(v(6.0, TOP - 0.5, -4.2), v(14.8, TOP + STOREY - 1.0, 4.2), across(TOP));
    let walk = View::Chase { way: Way::Stairs(&LINES[..4]), shot: SHOT };
    l.shot(v(0.0, -3.0, -24.0), v(48.0, 60.0, 24.0), walk);
    let wake = CAMPS[0] + Vec3::Y * RADIUS;
    let play = walk.pose(wake, Vec3::X);
    let floor = l.floor_mut();
    floor.doors = [(Place::Roof, OUT), (Place::Belfry, UPPER), (Place::Glass, THIRD), (Place::Keep, FOURTH), (Place::Steeple, LAST[1])].map(|(to, [a, y])| Door { to, pos: spot(16.1, a, y) }).into();
    // 흙 대롱은 그렝이를 이긴 뒤에 나온다(`stand`).
    floor.goods = (0..WARES.len() - 1).map(good).collect();
    // 다시 시작하는 사람은 이정표에서 (1.4, 1.0) 떨어져 선다.
    floor.camps = CAMPS.map(|at| at - v(1.4, 0.0, 1.0)).to_vec();
    floor.camp = Some(0);
    // 건너편 높이 불 켜진 첫 문을 보고 나서 깨어난 두 사람의 등 뒤로 내려온다.
    floor.reveals.push((0, View::Rail { run: [Vec3::ZERO; 2], eye: [AXIS + v(-7.5, 12.5, 1.0), play.eye], look: [AXIS + v(17.0, 9.5, 0.0), play.target], lens: play.lens }));
    l
}

fn good(n: usize) -> Good {
    Good { ware: WARES[n].0, pos: shelf(n), price: WARES[n].1 }
}

/// `zones`에서 4층 문 앞과, 두레박을 타는 두 틈과, 나머지 마당의 차례.
const GATEWAY: usize = 1;
const GAPS: std::ops::Range<usize> = 2..4;
const WALK: usize = 4;

/// `guided`의 값. 5층을 이긴 뒤 한 사람이 바닥에 내려서 볕뉘의 말을 들을 때까지다.
const HOMEWARD: usize = NIGHT + 1;
/// 서기가 덮개를 놓은 뒤 둘을 다 챙길 때까지와, 그 뒤다.
const SERVED: usize = NIGHT + 2;
const UPWARD: usize = NIGHT + 3;
/// 1층만 이겨 아직 이어진 위의 계단이 없을 때다. 바닥에서 둘째 문으로 오른다.
const BEGUN: usize = NIGHT + 4;
/// `Works::scene`에서 열리는 끝 층의 문.
const OPENING: u8 = 9;

/// `LEAVES[leaf]`에서 나온 사람이 서는 이정표.
fn home(leaf: usize, won: bool) -> usize {
    if leaf == NIGHT && won { 0 } else { (leaf + 1 + usize::from(won)).min(CAMPS.len() - 1) }
}

/// 층을 이겼으면 한 층 위의 발코니에, 도중에 나왔으면 떠난 문 앞에 선다. 4층을 이기면 바닥의 문으로 올라오고, 5층은 이기든 나오든 같은 발코니다.
/// 끝 층에서 도중에 나오면 그 발코니의 문 앞이고, 다 걸어 내려왔으면 바닥의 문이다. 덮개는 이미 다 열려 아무 장면도 되풀이하지 않는다.
pub fn arrive(l: &mut Level, from: Place, won: bool) {
    if from == Place::Summit {
        let floor = l.floor_mut();
        floor.camp = Some(if won { 0 } else { CAMPS.len() - 1 });
        floor.visited[0] = true;
        return;
    }
    let Some(leaf) = LEAVES.iter().position(|p| *p == from) else { return };
    let floor = l.floor_mut();
    floor.camp = Some(home(leaf, won));
    floor.visited[0] = true;
    (floor.well.came, floor.well.homing, floor.well.leaf) = (won, won, leaf);
}

/// 확인용. `LEAVES[n]`까지 막 이기고 돌아온 마당이다. 옛 성을 지나온 두 사람은 이름을 알고 등을 바꿔 찼다.
pub fn win(w: &mut World, n: usize) {
    w.party.cleared.extend(&LEAVES[..=n]);
    w.told.extend((0..4).filter(|_| n >= NIGHT).map(Scene::Cellar));
    w.told.extend([Scene::Supper, Scene::Chat(Speaker::Greng, 0), Scene::Won(Place::Steeple)].into_iter().filter(|_| n > NIGHT));
    arrive(&mut w.level, LEAVES[n], true);
}

/// `n`번째 위의 계단이 내려앉아 다음 발코니까지 길이 이어진다.
fn lay(l: &mut Level, n: usize) {
    let works = std::mem::take(&mut l.floor_mut().well);
    works.gates[n].iter().for_each(|&n| l.blocks[n].center.y -= 1000.0);
    works.stairs[n].iter().for_each(|&n| l.blocks[n].center.y += 1000.0);
    l.floor_mut().well = works;
    l.floor_mut().well.laid[n] = true;
}

/// 화면도 이어진 길을 안다.
fn guide(floor: &mut crate::castle::Floor, count: usize) {
    floor.well.guided = count;
    let shot = |lines| View::Chase { way: Way::Stairs(lines), shot: SHOT };
    if count > NIGHT && count != BEGUN {
        let lines = match count { HOMEWARD => &DOWNWARD[..], SERVED => &ASIDE[..], _ => &ROOFWARD[..] };
        floor.zones[GATEWAY..=WALK].iter_mut().for_each(|z| z.view = shot(lines));
        if count == UPWARD {
            return;
        }
        // 넷째 발코니에서는 4층의 문 앞에서도 두레박으로 간다.
        floor.zones[GATEWAY].view = shot(&GATE[1]);
        floor.zones[GAPS.end - 1].view = shot(&GATE[1]);
        return;
    }
    // 난간의 틈 앞에서는 두레박으로, 거기까지는 이어진 계단을 따라 안내한다. 올라와 위의 계단으로 도는 사람은 틈 앞의 바깥으로 지난다.
    if count == BEGUN {
        // 아직 갈 수 없는 넷째 발코니의 구역을 둘째 발코니로 옮겨 쓴다.
        let gate = &mut floor.zones[GATEWAY];
        (gate.low.y, gate.high.y, gate.view) = (STOREY * 2.0 - 0.5, STOREY * 3.0 - 1.0, shot(&THRESHOLD[0]));
    }
    for (near, lines) in floor.zones[GAPS].iter_mut().zip(GATE.iter()).take(match count { NIGHT => 0, BEGUN => 1, _ => count }) {
        (near.low, near.high, near.view) = (near.low.with_x(12.2).with_z(-2.2), near.high.with_z(2.2), shot(lines));
    }
    floor.zones[WALK].view = shot(if count == BEGUN { &SECOND[..] } else { [&LINKED[..], &LINKED[..], &HIGHER[..], &HIGHEST[..]][count] });
    if count == NIGHT {
        // 계단이 끝까지 이어졌다. 이미 이긴 4층의 문에 멎지도, 두레박을 타고 도로 내려가지도 않는다.
        let up = floor.zones[WALK].view;
        floor.zones[GATEWAY..WALK].iter_mut().for_each(|z| z.view = up);
    }
}

impl Works {
    /// 이긴 장면을 기다리거나 보고 있다. 그동안 사람은 서 있다.
    pub(crate) fn holds(&self) -> bool {
        self.came || self.scene > 0
    }

    /// 두레박이 발코니를 지나가지 않고 거기 머무는 빠르기인지.
    pub fn docks(&self) -> bool {
        self.speed < PASSING
    }
}

/// 바닥에 내려온 두 사람에게 볕뉘가 먼저 하는 말. 이 말과 함께 도르래를 바꾼다.
const WELCOMED: Scene = Scene::Chat(Speaker::Byeotnwi, 0);

/// 이어서 서기가 상에 덮개 둘을 놓으며 하는 말.
const COVERS: Scene = Scene::Chat(Speaker::Seogi, 0);
/// 끝 층의 문 옆에서 장여가 하는 말.
const WINDING: Scene = Scene::Chat(Speaker::Gatekeeper, 2);
/// 두 덮개를 하나씩 챙긴 표. 저장에 남는다.
const TAKEN: [Scene; 2] = [Scene::Sight(Place::Well, 0), Scene::Sight(Place::Well, 1)];

/// 볕이 다 든다는 너새의 첫마디. 다 열린 하늘에서 볕이 닿은 상으로 내려온다.
pub(crate) fn frame(scene: Scene, line: usize) -> Option<Frame> {
    (scene == WELCOMED && line == 0).then_some(Frame { eye: [Vec3::new(28.2, 1.6, 3.4), Vec3::new(27.6, 2.6, 2.4)], look: [Vec3::new(22.6, 21.0, -3.0), Vec3::new(22.4, 1.7, -4.2)], lens: [76.0, 58.0], all: 110 })
}

impl World {
    /// 두레박의 도르래를 볕뉘의 것으로 바꾸고 그렝이의 것을 돌려받았다.
    pub fn traded(&self) -> bool {
        self.told.contains(&WELCOMED)
    }

    /// 상에 놓였거나 이미 챙긴 `k`번째 덮개. 챙겼으면 `true`다.
    pub fn cover(&self, k: usize) -> Option<bool> {
        self.told.contains(&COVERS).then(|| self.told.contains(&TAKEN[k]))
    }

    /// 두 덮개를 다 챙겨 끝 층의 문이 열렸다.
    pub fn readied(&self) -> bool {
        [0, 1].iter().all(|&k| self.cover(k) == Some(true))
    }
}

/// `i`가 지금 집을 상의 덮개. 제 것이 먼저고, 제 것을 챙겼으면 짝의 것도 집는다. 쉬는 짝을 기다리지 않는다.
pub fn grasp(w: &World, i: usize) -> Option<usize> {
    let p = w.players[i].as_ref().filter(|p| p.active() && w.place() == Place::Well)?;
    [i, 1 - i].into_iter().find(|&k| w.cover(k) == Some(false)).filter(|&k| p.pos.distance(LAID_OUT[k]) < GRASP)
}

/// 좌판이나 걸대 앞에 멎은 사람은 우물 쪽에서 물건을 마주 본다. 등 뒤의 화면은 물건을 거꾸로 비추고 걸대에 사람이 가린다. 지나가는 사람의 화면은 돌리지 않는다.
pub(crate) fn counter(w: &World, i: usize) -> Option<View> {
    let (p, c) = (w.players[i].as_ref().filter(|p| p.active() && w.place() == Place::Well)?, &w.cameras[i]);
    let good = w.level.floor.as_ref()?.offer(p.pos, &w.party).filter(|_| p.held.stick == Vec2::ZERO || c.counter && !c.held)?;
    let hung = matches!(good.ware, Ware::Weapon(_));
    let ([a, r], far) = if hung { (RACK, 5.6) } else { ([STALL[1], STALL[0] - 1.0], 5.2) };
    let along = turn(a) * Vec3::Z;
    let on = |r: f32, x: [f32; 2], y: f32| x.map(|x| spot(r, a, y) + along * x);
    Some(View::Rail { run: on(r, [-1.2, 1.2], 0.0), eye: on(r - far, if hung { [0.4, 2.0] } else { [-1.6, 0.0] }, 2.5), look: on(r, [-0.9, 0.9], 0.9), lens: 56.0 })
}

/// 상의 덮개를 집는다. 마지막 것을 집으면 다섯째 발코니의 문이 열리는 것을 비춘다.
pub(crate) fn deed(w: &mut World, i: usize, deed: Deed) -> bool {
    let Some(k) = (deed == Deed::Special).then(|| grasp(w, i)).flatten() else { return false };
    w.told.push(TAKEN[k]);
    w.notify(Event::Cue(TAKE), LAID_OUT[k]);
    if w.readied() {
        let tick = w.tick;
        let works = &mut w.level.floor_mut().well;
        (works.scene, works.swung) = (OPENING, Some(tick + UNBAR));
        w.reveal = Some((UNBARRED, 0, [100, 130]));
        w.cameras.iter_mut().for_each(|c| c.cut = true);
    }
    true
}

pub(crate) fn step(w: &mut World) {
    stand(w);
    let tick = w.tick;
    let (glass, keep) = (w.party.cleared.contains(&Place::Glass), w.party.cleared.contains(&Place::Keep));
    let sill = spot(WALL, 180.0, 0.4);
    if glass && !keep && [0, 41, 82].contains(&(tick % 420)) && w.players.iter().flatten().any(|p| p.pos.distance(sill) < 9.0) {
        w.notify(Event::Cue(TAP), sill);
    }
    let steeple = w.party.cleared.contains(&Place::Steeple);
    let landed = w.players.iter().flatten().any(|p| p.pos.y < 1.0);
    let readied = w.readied();
    let works = &mut w.level.floor_mut().well;
    works.homing &= !landed;
    // 덮개를 챙긴 다음은 다시 오르는 길이다. 옆으로 벌리면 한 사람이 계단 발치의 등에 걸린다.
    let wide = steeple && !readied || works.homing;
    abreast(w, wide);
    let shut = spot(WALL, LAST[0][0], LAST[0][1] + 1.5);
    if w.readied() && w.level.floor_mut().doors.iter().all(|d| d.to != Place::Summit) {
        w.level.floor_mut().doors.push(Door { to: Place::Summit, pos: spot(16.1, LAST[0][0], LAST[0][1]) });
    }
    if w.level.floor_mut().well.swung == Some(tick) {
        w.notify(Event::Cue(UNLATCH), shut);
    }
    if steeple && tick % 540 == 0 && w.players.iter().flatten().any(|p| p.pos.distance(shut) < 6.0) {
        w.notify(Event::Cue(CREAK), shut);
    }
    // 밥상의 밤을 아직 보지 않았으면, 어디서 이어 하든 거기서부터다.
    let supper = w.story && keep && !w.told.contains(&Scene::Supper);
    if supper {
        let works = &mut w.level.floor_mut().well;
        (works.came, works.leaf) = (true, NIGHT);
    }
    // 문에서 걸어 나온 화면이 등 뒤에 자리 잡은 다음에 창으로 자른다.
    let settled = w.time() > SETTLE;
    if supper && settled {
        w.tell(Scene::Supper);
        return;
    }
    let works = &mut w.level.floor_mut().well;
    let leaf = works.leaf;
    let open = w.party.cleared.contains(&LEAVES[leaf]);
    let won = settled && std::mem::take(&mut works.came) && open;
    let (scene, over) = (works.scene, w.reveal.is_none());
    // 첫 두 덮개는 뜯어 다섯째 계단에 썼다. 그 층을 다시 이기고 오면 창만 본다.
    let spent = keep && leaf < 2;
    if won {
        // 창에서 성과 마을을 먼저 보고, 이어서 풀려 떨어지는 덮개를 본다.
        works.fell = (!spent).then_some(u32::MAX);
        works.freed = ((1..NIGHT).contains(&leaf) && !spent).then_some(u32::MAX);
        works.scene = 1;
        w.reveal = Some((PANE, 0, [100, 120]));
        if leaf == NIGHT {
            // 상에서 일어나 바닥 문을 등지고 선다. 옛 저장에서 넷째 발코니에 있던 사람도 여기서부터다.
            w.level.floor_mut().camp = Some(0);
            for (p, z) in w.players.iter_mut().flatten().zip([1.0, -1.0]).filter(|(p, _)| p.pos.distance(CAMPS[0]) > 3.0) {
                p.seat(CAMPS[0] + Vec3::new(0.0, RADIUS, z), Vec3::X);
            }
        }
        w.cameras.iter_mut().for_each(|c| c.cut = true);
    } else if scene == OPENING && over {
        works.scene = 0;
        w.cameras.iter_mut().for_each(|c| c.cut = true);
    } else if scene > 0 && over {
        works.scene = (scene + 1) % if spent { 2 } else { [3, 4, 4, 5, 3][leaf] };
        if works.scene == 2 {
            works.fell = Some(tick + 20);
            w.reveal = Some((DROP[leaf], 0, [100, 130]));
        } else if works.scene == 3 {
            works.freed = (leaf < NIGHT).then_some(tick + 16);
            w.reveal = Some((STAIRS[leaf - 1], 0, [110, 130]));
        } else if works.scene == 4 {
            w.reveal = Some((SUNLIT, 0, [110, 130]));
        } else if leaf > 0 {
            if leaf == NIGHT {
                // 볕이 상에 닿은 것을 보고 그렝이가 먼저 입을 연다.
                w.tell(Scene::Chat(Speaker::Greng, 0));
            }
            // 문을 등지고 우물 쪽을 보며 시작한다.
            let ahead = inward(CAMPS[home(leaf, true)]).with_z(0.0).normalize();
            w.cameras.iter_mut().for_each(|c| (c.dir, c.heading) = (ahead, ahead));
        }
        w.cameras.iter_mut().for_each(|c| c.cut = true);
    }
    // 바닥에 먼저 내려선 사람에게 볕뉘가 말을 건다. 뛰어내렸어도, 마당의 어디에 섰어도 부른다. 한 번뿐이다.
    // 내려가는 두레박에서는 다 닿을 때까지 기다린다.
    let hung = |p: Vec3| (p - spot(BUCKET[1], BUCKET[0], p.y)).length() < 3.0;
    let landed = w.players.iter().flatten().any(|p| p.active() && p.ground.is_some() && p.pos.y < if hung(p.pos) { 1.2 } else { STOREY / 2.0 });
    let works = &w.level.floor_mut().well;
    if steeple && !supper && !works.holds() && w.reveal.is_none() && w.cover(0).is_none() && landed {
        // 여기서 쉬었다 이어 하면 다시 내려오지 않고 상 곁에서 깨어난다.
        w.level.floor_mut().camp = Some(0);
        if !w.story {
            w.told.push(COVERS);
        } else if w.tell(if w.traded() { COVERS } else { WELCOMED }) {
            return;
        }
    }

    // 문 앞에서는 버튼이 문을 열므로, 장여는 다가온 사람에게 먼저 말을 꺼낸다. 한 번뿐이다.
    let winchman = spot(WINCHMAN[1], WINCHMAN[0], LAST[0][1]);
    if w.readied() && w.reveal.is_none() && w.players.iter().flatten().any(|p| p.active() && p.ground.is_some() && p.pos.distance(winchman) < 5.0) && w.tell(WINDING) {
        return;
    }

    let aim = if !steeple { NIGHT } else if w.cover(0).is_none() { HOMEWARD } else if !w.readied() { SERVED } else { UPWARD };
    let works = &w.level.floor_mut().well;
    let (landed, laid) = (works.fell.map(|t| t.saturating_add(FALL)), works.freed.map(|t| t.saturating_add(SINK)));
    let (down, came) = (landed.is_none_or(|t| tick >= t), works.came);
    if w.party.cleared.contains(&Place::Roof) && (leaf != 0 || down) {
        // 셋째 덮개가 떨어져야 멈춤줄이 풀려 넷째 발코니까지 오른다.
        ride(w, glass && (leaf != 2 || down && !came));
    }
    if landed == Some(tick) {
        w.notify(Event::Cue(SLAM), spot(WALL - LEAF, SUN, CROWN - LEAF) - turn(SUN) * Vec3::X * LEAF * leaf.min(NIGHT) as f32);
        if matches!(leaf, 0 | 2) {
            w.notify(Event::Cue(LOOSE), spot(BUCKET[1], BUCKET[0], BUCKET[4]));
        }
    }
    for n in 0..NIGHT {
        let fresh = leaf == n + 1;
        if w.level.floor_mut().well.laid[n] || !w.party.cleared.contains(&LEAVES[n + 1]) || fresh && (came || laid.is_some_and(|t| tick < t)) {
            continue;
        }
        lay(&mut w.level, n);
        if fresh && laid.is_some() {
            [1.0, -1.0].into_iter().for_each(|side| w.notify(Event::Cue(LAID), [climb, reach, last][n](side)[1]));
        }
    }
    let begun = w.party.cleared.contains(&Place::Roof) && !w.party.cleared.contains(&Place::Belfry);
    let floor = w.level.floor_mut();
    let count = floor.well.laid.iter().filter(|l| **l).count();
    let near = |p: Vec3| floor.zones[GAPS].iter().any(|z| p.cmpge(z.low).all() && p.cmple(z.high).all());
    let people = || w.players.iter().flatten();
    let guided = floor.well.guided;
    // 한 사람이라도 내려섰으면 둘 다 상으로 안내한다. 쉬는 짝을 기다리면 내려간 사람이 두레박을 맴돈다.
    let goal = if count == NIGHT { aim } else if count == 0 && begun { BEGUN } else { count };
    if guided != goal && people().next().is_some() && (count == NIGHT || people().all(|p| !near(p.pos))) {
        guide(floor, goal);
    }
}

/// 같은 길을 함께 가는 둘이 한 몸처럼 포개지지 않게, 걷는 사람을 옆으로 조금씩 벌린다. 쉬는 사람은 밀지 않는다.
/// 문과 난간의 틈으로 모여드는 발코니와 그 가까운 계단에서 옆으로 벌리면 한 사람이 틈을 지나쳐 두레박을 놓친다. 거기서는 뒤의 사람이 조금 늦추어 한 줄로 간다. 두레박 위에서는 서 있어도 나란히 비켜선다.
/// `wide`가 아니면 오르는 계단의 머리마다 난간의 끝이 있으므로 모두 한 줄로 간다.
fn abreast(w: &mut World, wide: bool) {
    let [Some(p), Some(q)] = &mut w.players else { return };
    let off = q.pos - p.pos;
    let funnel = |p: Vec3| (1..6).any(|n| (-0.3..2.5).contains(&(p.y - RADIUS - STOREY * n as f32))) && (p - AXIS).with_y(0.0).length() > RIM - 0.5;
    if !p.active() || !q.active() || p.coyote == 0 || q.coyote == 0 || off.length() > SHOULDER * 1.5 {
        return;
    }
    let wish = |p: &Player, c: &Camera| c.heading * p.held.stick.y + c.heading.cross(Vec3::Y) * p.held.stick.x;
    let mut ahead = (wish(p, &w.cameras[0]) + wish(q, &w.cameras[1])).with_y(0.0);
    if ahead.length() < 0.1 {
        ahead = w.cameras[0].heading.with_y(0.0);
    }
    let walks = p.held.stick != Vec2::ZERO && q.held.stick != Vec2::ZERO;
    let file = funnel(p.pos) || funnel(q.pos) || !wide;
    // 다른 데로 가는 둘은 서로 지나가고, 쉬는 사람은 길을 막지 않는다.
    if walks && wish(p, &w.cameras[0]).normalize_or_zero().dot(wish(q, &w.cameras[1]).normalize_or_zero()) < if wide { 0.0 } else { 0.7 } || file && !walks && !wide {
        return;
    }
    let Some(way) = if file { ahead } else { ahead.cross(Vec3::Y) }.try_normalize() else { return };
    let gap = off.dot(way);
    // 좁은 데서 둘 다 걸으면 몸이 닿기 전에 뒤의 사람이 선다. 앞사람이 쉬고 있으면 비켜 지날 수 있게 늦추기만 한다.
    let firm = if file && walks { 0.4 } else { 0.1 };
    let by = way * 1f32.copysign(gap) * ((SHOULDER - gap.abs()) * firm).max(0.0);
    let aboard = [p.pos, q.pos].iter().all(|p| (*p - spot(BUCKET[1], BUCKET[0], p.y)).length() < BUCKET[2] * 1.5);
    for (p, by, last) in [(p, -by, gap >= 0.0), (q, by, gap < 0.0)] {
        if (last || !file) && (aboard || p.held.stick != Vec2::ZERO) {
            // 걸어온 만큼만 늦춘다. 더 밀면 문 앞에 멎은 사람의 뒤에서 앞뒤로 떤다.
            p.pos += if file && walks && !wide { by.clamp_length_max(p.pos.distance(p.prev_pos)) } else { by };
        }
    }
}

/// 사람이 탄 두레박은 내려가고, 빈 두레박은 올라온다. `free`면 넷째 발코니까지 오르되, 둘째 발코니의 틈 앞에서 기다리는 사람이 있으면 거기서 멎는다.
fn ride(w: &mut World, free: bool) {
    let [a, _, half, low, mid] = BUCKET;
    let tick = w.tick;
    let floor = w.level.floor_mut();
    let deck = floor.movers[0].block;
    let b = &w.level.blocks[deck];
    let top = b.center.y + b.half.y;
    let over = |p: Vec3| { let off = b.rot.inverse() * (p - b.center); off.x.abs().max(off.z.abs()) < half + RADIUS };
    let people = || w.players.iter().flatten().filter(|p| p.active());
    let laden = people().any(|p| over(p.pos) && (-0.1..PARAPET + 0.6).contains(&(p.pos.y - RADIUS - top)));
    // 내려서는 데에 사람이 있으면 그 머리 위에서 기다린다.
    let under = people().any(|p| over(p.pos) && (0.0..1.8).contains(&(top - p.pos.y)));
    let stuck = if laden && under { w.level.floor.as_ref().map_or(0, |f| f.well.stuck) + 1 } else { 0 };
    let calls = |y: f32| people().any(|p| (p.pos - Vec3::Y * RADIUS).distance(spot(RIM + 1.0, a, y)) < 1.6);
    let dock = if !free || calls(mid) && (!calls(TOP) || tick / TURNS % 2 == 0) { mid } else { TOP };
    let goal = if laden { low } else { dock };
    if stuck > PATIENCE {
        let (b, half) = (w.level.blocks[deck].clone(), half + RADIUS);
        for p in w.players.iter_mut().flatten().filter(|p| p.active() && (0.0..1.8).contains(&(top - p.pos.y)) && (b.rot.inverse() * (p.pos - b.center)).with_y(0.0).abs().max_element() < half) {
            (p.vel, p.thrown, p.dash) = ((inward(b.center) * 3.0).with_y(p.vel.y.min(0.0)), 2, 0);
        }
    }
    let most = if w.party.cleared.contains(&Place::Keep) { SWIFT } else { HASTE[0] };
    let works = &mut w.level.floor_mut().well;
    works.stuck = stuck;
    // 이어 하는 마당의 두레박은 이미 제자리에 와 있다.
    let top = if works.goal == 0.0 && works.fell.is_none() { dock } else { top };
    if works.goal != goal {
        (works.goal, works.rest) = (goal, REST);
    }
    works.rest = works.rest.saturating_sub(1);
    let left = (goal - top).abs();
    let most = if works.rest > 0 || goal < top && under { 0.0 } else { most.min(left * 0.05 + 0.002).min(left) };
    works.speed = most.min(works.speed + HASTE[1]);
    let (to, slow) = (top + works.speed * (goal - top).signum(), works.speed < PASSING);
    let rails = works.rails.clone();
    let mover = &mut w.level.floor_mut().movers[0];
    (mover.from.y, mover.to.y) = (to - 0.35, to - 0.35);
    // 바닥에 닿으면 두레박의 난간이 모두, 발코니에 닿으면 마주 선 둘이 늘어진다. 늘어진 줄은 막지 않는다.
    for (n, rail) in rails.into_iter().enumerate() {
        let landed = to - low < TAUT;
        let docked = [mid, TOP].map(|y| slow && (y - to).abs() < TAUT);
        let (up, taut) = match n {
            0..3 => (to, !landed),
            3 => (to, !landed && docked == [false; 2]),
            _ => ([mid, TOP][n - 4], !docked[n - 4]),
        };
        w.level.blocks[rail].center.y = up + PARAPET / 2.0 - if taut { 0.0 } else { 1000.0 };
    }
}

/// 좌판의 서기와 첫 문 옆의 장여와, 이긴 뒤 상으로 돌아온 너새와 당목과 반짝. 4층을 이기면 장여는 상에, 그렝이는 바닥 문 곁의 돌에 앉는다. 5층을 이기면 볕뉘가 상머리에서 국을 푸고, 장여는 끝 층의 문 옆에서 물레를 잡고, 반짝은 먼저 거중기의 바구니로 가 그릇만 남는다. 서기는 덮개를 다 챙길 때까지 상에 나와 있다. 서기와 장여는 가까이 온 사람을 돌아본다. 다른 장면이 자세를 바꿔 두었으면 그대로 둔다.
fn stand(w: &mut World) {
    let steeple = w.party.cleared.contains(&Place::Steeple);
    let winchman = spot(WINCHMAN[1], WINCHMAN[0], STOREY * 5.0);
    let (place, turner) = if steeple { (Place::Steeple, winchman) } else { (Place::Keep, SEATED) };
    for (place, who, pos, half) in [(Place::Roof, Speaker::Boss(Place::Roof), SUPPER, 0.4), (Place::Belfry, Speaker::Boss(Place::Belfry), KNEEL, 0.7), (Place::Glass, Speaker::Boss(Place::Crystal), STONE, 0.8), (place, Speaker::Gatekeeper, turner, 0.3), (Place::Keep, Speaker::Greng, BOULDER, 0.9), (Place::Steeple, Speaker::Byeotnwi, LADLE, 0.45)] {
        let gone = steeple && who == Speaker::Boss(Place::Crystal);
        if w.party.cleared.contains(&place) && !gone && w.level.floor_mut().folks.iter().all(|f| f.who != who) {
            w.level.wall(pos - Vec3::new(half, 0.0, half), pos + Vec3::new(half, 2.0, half), Look::Unseen);
            w.level.floor_mut().folks.push(crate::chat::Folk { who, pos });
            if who == Speaker::Gatekeeper && steeple {
                // 장여가 잡은 물레.
                let at = spot(WINCH[1], WINCH[0], STOREY * 5.0 + 0.6);
                w.level.blocks.push(Block { center: at, half: Vec3::new(0.9, 0.6, 0.3), rot: turn(WINCH[0]), look: Look::Unseen });
            }
        }
    }
    let [r, a] = STALL;
    let keep = w.party.cleared.contains(&Place::Keep);
    if keep && w.level.floor_mut().goods.len() < WARES.len() {
        w.level.floor_mut().goods.push(good(WARES.len() - 1));
    }
    let served = steeple && !w.readied();
    let seogi = if !served { (Who::Seogi, spot(r, a, 0.0), Pose::Write) } else if w.cover(0).is_none() { (Who::Seogi, OFFERING, Pose::Offer) } else { (Who::Seogi, OFFERING, Pose::Rest) };
    let jangyeo = if steeple { (Who::Jangyeo, winchman, Pose::Pull) } else if keep { (Who::Jangyeo, SEATED, Pose::Sit) } else { (Who::Jangyeo, spot(15.6, -11.0, STOREY), Pose::Rest) };
    let all = [seogi, jangyeo, (Who::Greng, BOULDER, Pose::Sit), (Who::Byeotnwi, LADLE, Pose::Ladle)];
    for (who, feet, rest) in all.into_iter().take(if steeple { 4 } else if keep { 3 } else { 2 }) {
        if rest == Pose::Sit {
            // 앉은 사람은 일어나지 않는다.
            if w.folk.iter().all(|s| s.who != who) {
                let facing = if who == Who::Jangyeo { Vec3::Z } else { inward(feet) };
                w.folk.push(Stand { who, feet, facing, pose: rest, since: w.tick });
            }
            continue;
        }
        let near = w.players.iter().flatten().any(|p| p.pos.distance(feet) < 4.0);
        // 국자를 든 볕뉘는 그대로 푸면서 고개만 돌린다.
        let pose = if near && ![Pose::Ladle, Pose::Pull, Pose::Offer].contains(&rest) { Pose::Look } else { rest };
        // 상에 나온 서기는 덮개 쪽을, 장여는 물레를 본다.
        let facing = match who {
            Who::Seogi if served => (LAID_OUT[1] - feet).with_y(0.0).normalize(),
            Who::Jangyeo if steeple => turn(WINCHMAN[0]) * Vec3::Z,
            _ => inward(feet),
        };
        match w.folk.iter_mut().find(|s| s.who == who) {
            None => w.folk.push(Stand { who, feet, facing, pose, since: w.tick }),
            // 밥상의 밤에서 제자리로 돌아온다.
            Some(s) if s.feet != feet => *s = Stand { who, feet, facing, pose, since: w.tick },
            Some(s) if s.pose != pose && [rest, Pose::Look, Pose::Offer].contains(&s.pose) => (s.pose, s.since) = (pose, w.tick),
            Some(_) => {}
        }
    }
    if keep {
        // 혼자면 지하실에서 깨어난 짝이 제 몸으로 상에 앉아 있다.
        let (feet, facing) = crate::keep::supper::seat(usize::from(w.players[0].is_some()));
        crate::keep::shade(w, feet, facing, Pose::Sit);
    }
}

/// 이기기 전에는 첫 문으로, 이긴 뒤에는 바닥으로 걸어간다. 짝은 반대쪽 계단으로 간다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let Some(p) = &w.players[i] else { return Input::default() };
    let down = w.party.cleared.contains(&Place::Roof);
    if down && w.level.floor.as_ref().is_some_and(|f| f.well.laid[NIGHT - 1] || !f.well.homing) {
        // 바닥을 밟은 다음은 아직 이기지 못한 문으로 오르는 길이다. 앞만 눌러 오르고, 5층을 이기고 돌아왔으면 상까지 내려가 덮개를 챙긴다.
        let next = w.level.door(p.pos).is_some_and(|d| !w.party.cleared.contains(&d.to) && d.to.open(&w.party));
        return Input { stick: Vec2::Y, special: (next || grasp(w, i).is_some()) && w.tick % 30 == 0, ..Input::IDLE };
    }
    let b = Bot::new(w, i, p);
    let feet = b.feet();
    let flat = feet - AXIS;
    let a = flat.z.atan2(flat.x).to_degrees();
    let side = if i == 0 { 1.0 } else { -1.0 };
    let above = w.party.cleared.contains(&Place::Glass) && feet.y > STOREY * 2.0 + 0.1;
    if above || down && feet.y < STOREY * 2.0 + 0.1 {
        // 두레박을 타는 발코니에서는 두레박을 탄다. 실린 동안에는 서 있는다.
        // 둘이면 저마다 반쪽에 선다. 틈을 지나기 전에는 가운데로 가야 난간의 끝에 걸리지 않는다.
        let half = if flat.with_y(0.0).length() < RIM - 0.4 { b.lane * 3.8 } else { 0.0 };
        let (deck, gate) = (spot(BUCKET[1], BUCKET[0] + half, 0.0), spot(RIM + 1.1, BUCKET[0], 0.0));
        let (far, back) = ((feet - deck).with_y(0.0).length(), (feet - gate).with_y(0.0).length());
        if far < 0.5 && feet.y > BUCKET[3] + 0.1 {
            return Input::IDLE;
        }
        if feet.y > if above { TOP } else { STOREY * 2.0 } - 0.1 {
            return b.walk(if far < 2.2 || back < 0.8 { deck } else { gate });
        }
        if far < 2.0 && feet.y < 1.0 {
            // 바닥에서는 두레박을 비워 주어야 짝이 탄다.
            return b.walk(spot(9.6, 211.0, 0.0));
        }
    }
    if (STOREY * 2.0 - 0.1..STOREY * 2.0 + 0.3).contains(&feet.y) {
        // 난간을 비켜 벽 쪽의 길로 간다.
        let gate = spot(OUTER[0], side * (LANDING + 2.0), 0.0);
        return b.walk(if (feet - gate).with_y(0.0).length() < 1.5 || a.abs() < LANDING + 2.0 && flat.with_y(0.0).length() > SHALLOW { spot(OUTER[0], side * (LANDING - 6.0), 0.0) } else { gate });
    }
    if (feet.y - STOREY).abs() < 0.4 && a.abs() < WIDE + 2.0 {
        let door = spot(16.0, OUT[0], OUT[1]);
        let here = !down && w.level.door(p.pos).is_some();
        // 벽 쪽 계단에서 내려온 사람은 두 계단 사이의 난간을 돌아 나와서 아래 계단에 든다.
        let past = flat.with_y(0.0).length() < INNER[0] + 1.0;
        return if down { b.walk(spot(INNER[0], side * if past { WIDE + 5.0 } else { 6.0 }, 0.0)) } else { Input { special: here && w.tick % 30 == 0, ..b.walk(door) } };
    }
    let near = LINES.iter().map(|line| (line, nearest(&line[0], feet)));
    let Some((n, (line, (leg, at)))) = near.enumerate().min_by(|a, b| a.1.1.1.distance(feet).total_cmp(&b.1.1.1.distance(feet))) else { return Input::default() };
    // 위의 두 계단은 언제나 내려간다.
    let ends = if down || n > 1 { [leg, leg.saturating_sub(1)] } else { [leg + 1, (leg + 2).min(line[0].len() - 1)] };
    let [next, after] = ends.map(|k| line[0][k]);
    b.walk(if (next - at).with_y(0.0).length() < 1.2 { after } else { next })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::DOOR_REACH;

    const UP: Input = Input { stick: Vec2::Y, ..Input::IDLE };

    /// `camp` 옆에서 옆으로 `off`만큼 비켜 시작한다. `won`이면 1층을 이긴 뒤다.
    /// 셋째와 넷째 발코니에서 시작하면 거기로 돌아오는 층까지 이긴 뒤다.
    fn wake(players: &[usize], camp: usize, off: f32, won: bool) -> World {
        let mut w = World::new(Level::of(Place::Well));
        w.story = false;
        w.level.floor_mut().camp = Some(camp);
        w.level.floor_mut().visited[0] = camp > 0;
        if won || camp > 2 {
            w.party.cleared.extend(&LEAVES[..camp.max(2) - 1]);
        }
        for &i in players {
            w.join(i);
            let p = w.players[i].as_mut().unwrap();
            p.seat(p.pos + Vec3::Z * off, Vec3::X);
        }
        w
    }

    fn at(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos - AXIS
    }

    fn door() -> Vec3 {
        spot(16.1, OUT[0], OUT[1]) - AXIS
    }

    /// 눈에서 가슴까지 가리는 것이 있는지. 등의 기둥은 가늘어 몸을 가리지 않는다.
    fn hidden(w: &World, i: usize) -> Option<Vec3> {
        let (chest, eye) = (w.players[i].as_ref().unwrap().pos + Vec3::Y * 0.3, w.cameras[i].eye());
        let hit = w.level.blocks.iter().filter(|b| b.solid() && b.half.x.max(b.half.z) > 0.12).find(|b| b.ray(eye, chest - eye).is_some_and(|(t, _)| t < 1.0) || b.push_out(eye, 0.05).is_some());
        hit.map(|b| b.center - AXIS)
    }

    /// 앞만 누르면 땅에서 첫 문까지 오른다. 그동안 화면은 부드럽게 돌고 몸은 가리지 않는다.
    #[test]
    fn forward_alone_climbs_to_the_first_door() {
        for (players, calm, off) in [(vec![0], false), (vec![1], true), (vec![0, 1], false)].into_iter().flat_map(|(p, c)| [-1.5, 0.0, 1.5].map(|off| (p.clone(), c, off))) {
            let mut w = wake(&players, 0, off, false);
            w.calm = calm;
            let (mut run, mut turned, mut moved) = ([0; 2], 0f32, 0f32);
            while players.iter().any(|&i| at(&w, i).distance(door()) > DOOR_REACH) {
                let opening = w.reveal.is_some();
                w.step([0, 1].map(|n| if players.contains(&n) { UP } else { Input::IDLE }));
                assert!(w.time() < 60 * 20, "{players:?} {off} {} {}", at(&w, players[0]), at(&w, players[players.len() - 1]));
                for &i in &players {
                    let (new, old) = (w.cameras[i].pose(), w.prev_cameras[i].pose());
                    if !opening {
                        turned = turned.max((new.target - new.eye).angle_between(old.target - old.eye));
                        moved = moved.max(new.eye.distance(old.eye));
                    }
                    let hides = hidden(&w, i).filter(|_| !opening);
                    run[i] = if hides.is_some() { run[i] + 1 } else { 0 };
                    assert!(run[i] <= 20, "{players:?} {off} {} 눈 {} {hides:?}", at(&w, i), new.eye - AXIS);
                }
            }
            println!("{players:?} {calm} {off}: {:.1}초, 돎 {turned:.3}, 눈 {moved:.2}", w.time() as f32 / 60.0);
            assert!(turned < 0.085 && moved < 1.5, "{players:?} {off} {turned} {moved}");
            assert!(w.falls == 0 && w.players.iter().flatten().all(|p| p.active()));
        }
    }

    /// 어느 이정표에서든, 혼자서도 둘이서도 첫 문과 바닥에 닿는다.
    #[test]
    fn every_camp_leads_to_the_door_and_the_ground() {
        for (players, camp, won) in [vec![0], vec![1], vec![0, 1]].into_iter().flat_map(|p| [0, 1, 2].map(|c| (p.clone(), c))).flat_map(|(p, c)| [false, true].map(|w| (p.clone(), c, w))).chain([vec![0], vec![1], vec![0, 1]].into_iter().flat_map(|p| [3, 4].map(|c| (p.clone(), c, true)))) {
            let mut w = wake(&players, camp, 0.0, won);
            w.level.floor_mut().well.homing = won;
            let mut lost = [0; 2];
            let there = |w: &World| players.iter().all(|&i| if won { at(w, i).y < 1.0 } else { at(w, i).distance(door()) < DOOR_REACH });
            while !there(&w) && w.fade.is_none() {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.time() < 60 * 40, "{players:?} {camp} {won} {}", at(&w, players[0]));
                for &i in &players {
                    // 가슴이 화면의 가장자리에서 떨어져 담긴다. 갈라진 화면은 폭이 좁다.
                    let (pose, wide) = (w.cameras[i].pose(), if players.len() == 2 { 1.1 } else { 16.0 / 9.0 });
                    let (to, look) = (w.players[i].as_ref().unwrap().pos - pose.eye, (pose.target - pose.eye).normalize());
                    let right = look.cross(Vec3::Y).normalize();
                    let half = to.dot(look) * (pose.lens / 2.0).to_radians().tan() * 0.92;
                    let seen = w.reveal.is_some() || to.dot(right).abs() < half * wide && to.dot(right.cross(look)).abs() < half;
                    lost[i] = if seen { 0 } else { lost[i] + 1 };
                    assert!(lost[i] < 10, "{players:?} {camp} {won} {} 화면 밖", at(&w, i));
                }
            }
            assert_eq!(w.falls, 0);
        }
    }

    /// 첫 문에서 특수 버튼을 누르면 1층이다.
    #[test]
    fn the_lit_door_leads_to_the_roof() {
        let mut w = wake(&[0], 1, 0.0, false);
        for _ in 0..60 * 20 {
            w.step([w.bot(0), Input::IDLE]);
            if w.place() == Place::Roof {
                return assert!(w.folk.is_empty());
            }
        }
        panic!("{}", at(&w, 0));
    }

    /// 이기고 나오면 둘째 발코니에, 도중에 나오면 떠난 문 앞에 선다. 이긴 채로 저장해도 마당에서 이어진다.
    #[test]
    fn a_win_brings_you_back_one_storey_higher() {
        for won in [false, true] {
            let mut w = World::new(Level::of(Place::Roof));
            w.story = false;
            (0..2).for_each(|i| w.join(i));
            if won {
                w.finished = Some(0);
                w.party.cleared.push(Place::Roof);
                let mut again = World::new(Level::of(Place::Roof));
                assert!(again.restore(&w.save()) && again.place() == Place::Well);
            } else {
                assert!(w.can_go_home());
            }
            w.go(crate::shop::Way::Floor(Place::Well), Vec3::INFINITY, Vec3::Z);
            (0..400).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.place() == Place::Well && !w.can_go_home());
            for i in 0..2 {
                assert!((at(&w, i).y - RADIUS - if won { STOREY * 2.0 } else { STOREY }).abs() < 0.1, "{won} {}", at(&w, i));
            }
        }
    }

    /// 2층을 이기면 셋째 문이 3층으로 이어진다. 도중에 나오면 그 문 앞에, 이기면 넷째 발코니에 선다. 다시 이어 해도 같다.
    #[test]
    fn the_glass_hall_is_reached_and_left() {
        let mut w = wake(&[0], 2, 0.0, true);
        w.party.cleared.push(Place::Belfry);
        w.players[0].as_mut().unwrap().seat(spot(15.6, THIRD[0], THIRD[1] + RADIUS), Vec3::NEG_X);
        (0..240).for_each(|t| w.step([Input { special: t % 30 == 0, ..Input::IDLE }, Input::IDLE]));
        assert_eq!(w.place(), Place::Glass);
        for won in [false, true] {
            if won {
                w.party.cleared.push(Place::Glass);
                w.finished = Some(0);
            }
            let mut again = World::new(Level::of(Place::Roof));
            assert!(again.restore(&w.save()) && again.place() == if won { Place::Well } else { Place::Glass });
            // 이긴 뒤에는 그 자리에서, 도중에 나올 때는 이어 한 놀이에서 돌아온다.
            if won {
                again = std::mem::replace(&mut w, World::new(Level::of(Place::Roof)));
            } else {
                again.story = false;
                again.join(0);
                assert!(again.can_go_home());
            }
            again.go(crate::shop::Way::Floor(Place::Well), Vec3::INFINITY, Vec3::Z);
            (0..400).for_each(|_| again.step([Input::IDLE; 2]));
            assert!(again.place() == Place::Well && (at(&again, 0).y - RADIUS - if won { HIGH[1] } else { THIRD[1] }).abs() < 0.1, "{won} {}", at(&again, 0));
        }
    }

    /// 3층을 이기고 돌아와 덮개와 계단이 내려앉는 것을 보고, 바닥까지 내려갔다가 앞만 눌러 둘째 발코니에서 4층의 문까지 오른다. 단계마다 저장했다가 이어 한다. 4층에서 나오면 그 문 앞이다.
    #[test]
    fn the_whole_way_from_the_glass_hall_to_the_old_keep() {
        for i in 0..2 {
            let again = |w: &World| {
                let text = serde_json::to_string(&w.save()).unwrap();
                let mut n = World::new(Level::of(Place::Roof));
                assert!(n.restore(&serde_json::from_str(&text).unwrap()));
                n.story = false;
                n.join(i);
                n
            };
            let mut hall = World::new(Level::of(Place::Glass));
            hall.party.cleared.extend(&LEAVES[..NIGHT]);
            hall.finished = Some(0);
            let mut w = again(&hall);
            let mut seen = [0; 4];
            for _ in 0..60 * 14 {
                w.step([Input::IDLE; 2]);
                seen[w.level.floor_mut().well.scene as usize] += 1;
            }
            assert!(w.place() == Place::Well && seen[1..].iter().all(|n| *n > 90) && w.reveal.is_none(), "{seen:?}");
            assert!((at(&w, i).y - RADIUS - TOP).abs() < 0.1 && (deck(&w) - TOP).abs() < 0.1, "{} {}", at(&w, i), deck(&w));
            while at(&w, i).y > 1.0 {
                w.step([UP; 2]);
                assert!(w.time() < 60 * 40, "{}", at(&w, i));
            }
            // 땅에서 저장해도 두레박과 계단은 풀린 채다.
            let mut w = again(&w);
            (0..60).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.level.floor_mut().well.laid == [true, true, false] && (deck(&w) - TOP).abs() < 0.1);
            let side = if i == 0 { 1.0 } else { -1.0 };
            let way = Vec3::new(-(side * 30f32).to_radians().sin(), 0.0, (side * 30f32).to_radians().cos()) * side;
            w.players[i].as_mut().unwrap().seat(spot(OUTER[0], side * 30.0, STOREY + 0.8 + RADIUS), way);
            (w.cameras[i].dir, w.cameras[i].heading) = (way, way);
            let (from, mut run) = (w.tick, 0);
            while at(&w, i).distance(spot(16.1, FOURTH[0], FOURTH[1]) - AXIS) > DOOR_REACH {
                w.step([UP; 2]);
                run = if w.tick > from + 60 && hidden(&w, i).is_some() { run + 1 } else { 0 };
                assert!(run <= 20 && w.tick < from + 60 * 45, "{i} {} {:?}", at(&w, i), hidden(&w, i));
            }
            // 문 앞에서 계속 앞을 눌러도 지나치지 않고, 화면은 문과 발을 함께 담는다.
            for t in 0..60 * 8 {
                w.step([UP; 2]);
                assert!(at(&w, i).distance(spot(16.1, FOURTH[0], FOURTH[1]) - AXIS) < DOOR_REACH, "{i} {t} {}", at(&w, i));
                let pose = w.cameras[i].pose();
                assert!(t < 90 || pose.frames(w.players[i].as_ref().unwrap().pos - Vec3::Y * RADIUS) && pose.frames(spot(17.0, FOURTH[0], TOP + 1.5)), "{i} {t} {:?}", pose);
            }
            assert_eq!(w.falls, 0);
            (0..240).for_each(|t| w.step([Input { special: t % 30 == 0, ..Input::IDLE }; 2]));
            assert_eq!(w.place(), Place::Keep);
            let mut w = again(&w);
            assert!(w.place() == Place::Keep && w.can_go_home());
            w.go(crate::shop::Way::Floor(Place::Well), Vec3::INFINITY, Vec3::Z);
            (0..400).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.place() == Place::Well && w.reveal.is_none() && (at(&w, i).y - RADIUS - TOP).abs() < 0.1, "{}", at(&w, i));
        }
    }

    /// 4층을 이기면 바닥의 문으로 올라와, 밥상의 밤을 보고, 덮개가 열린 뒤 앞만 눌러 다섯째 발코니의 문으로 5층에 든다. 이기고 돌아오면 앞만 눌러 상까지 내려가 볕뉘의 말을 듣고, 덮개를 챙겨 끝 층까지 오른다. 이름이 다 올라가면 바닥의 문으로 돌아온다. 단계마다 저장했다가 이어 한다.
    /// 밤을 보기 전의 옛 저장은 어느 발코니의 것이든 같은 밤을 보고 땅에서 시작한다.
    #[test]
    fn the_whole_way_from_the_old_keep_through_the_steeple() {
        use crate::story::Speaker::{One, Two};
        for (i, old) in [(0, None), (1, None), (0, Some(4)), (1, Some(1))] {
            let again = |w: &World| {
                let text = serde_json::to_string(&w.save()).unwrap();
                let mut n = World::new(Level::of(Place::Roof));
                assert!(n.restore(&serde_json::from_str(&text).unwrap()));
                n.story = true;
                n.join(i);
                n
            };
            let mut keep = World::new(Level::of(if old.is_some() { Place::Well } else { Place::Keep }));
            keep.party.cleared.extend(&LEAVES[..=NIGHT]);
            keep.told = LEAVES[..=NIGHT].iter().copied().map(Scene::Won).chain((0..4).map(Scene::Cellar)).collect();
            keep.finished = old.is_none().then_some(0);
            keep.level.floor_mut().camp = old.or(keep.level.floor_mut().camp);
            let mut w = again(&keep);
            let laid = |w: &mut World| w.level.floor_mut().well.laid;
            assert!(w.place() == Place::Well && (old.is_some() || at(&w, i).y < 1.0));
            let supper = |w: &mut World| {
                let mut t = 0;
                while w.supping().is_none() { w.step([UP; 2]); t += 1; assert!(t < 300 && !laid(w)[2]); }
            };
            supper(&mut w);
            assert!(w.night());
            let press = |t: u32| [Input { jump: t % 8 == 0, ..UP }; 2];
            (0..).take_while(|t| { w.step(press(*t)); w.supping().is_some_and(|s| s.0 < 6) }).for_each(drop);
            // 말하는 도중에 끄면 처음부터 다시 듣는다.
            let mut w = again(&w);
            supper(&mut w);
            assert_eq!(w.supping().unwrap().0, 0);
            let (mut mute, mut lines) = (0, 0);
            for t in 0.. {
                w.step(press(t));
                let Some((line, hush)) = w.supping() else { break };
                lines = lines.max(line);
                mute += u32::from(hush.is_some());
                let talk = w.talk.as_ref().unwrap();
                let (feet, _) = crate::keep::supper::seat(i);
                assert!((at(&w, i) + AXIS - feet).with_y(0.0).length() < 0.1 && (at(&w, i).y - RADIUS).abs() < 0.1);
                assert!(w.folk.iter().filter(|s| s.who == Who::Seogi).count() == 1 && w.shade().is_some(), "{line}");
                // 말하는 사람의 얼굴이 화면에 있다.
                let who = match talk.line().who { One => 0, Two => 1, _ => continue };
                let face = crate::keep::supper::seat(who).0 + Vec3::Y * 1.1;
                assert!(hush.is_some() || w.cameras[i].pose().frames(face), "{line} {:?}", w.cameras[i].pose());
            }
            // 침묵은 눌러서 건너뛰지 못한다.
            assert!(lines == 11 && mute > 1000, "{lines} {mute}");
            let mut seen = [0; 5];
            for _ in 0..60 * 14 {
                w.step([UP; 2]);
                seen[w.level.floor_mut().well.scene as usize] += 1;
                if w.talk.as_ref().is_some_and(|t| t.scene == Scene::Chat(Speaker::Greng, 0)) { break; }
            }
            assert!(seen[1..].iter().all(|n| *n > 90) && w.talk.is_some() && at(&w, i).y < 1.0, "{seen:?}");
            (0..400).for_each(|t| w.step([Input { jump: t % 8 == 0, ..Input::IDLE }; 2]));
            let mut w = again(&w);
            (0..60).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.talk.is_none() && w.reveal.is_none() && !w.night() && w.hooded() && at(&w, i).y < 1.0 && laid(&mut w) == [true; 3]);
            let end = |w: &World| at(w, i).distance(spot(16.1, LAST[1][0], LAST[1][1]) - AXIS) < DOOR_REACH;
            let (mut run, mut top, from) = (0, 0f32, w.tick);
            while !end(&w) {
                w.step([UP; 2]);
                run = if hidden(&w, i).is_some() { run + 1 } else { 0 };
                top = top.max(at(&w, i).y);
                // 두레박에 실려 도로 내려가지 않고 한 번에 오른다.
                assert!(w.tick - from < 60 * 32 && run <= 20 && at(&w, i).y > top - 2.0, "{i} {old:?} {} {:?}", at(&w, i), hidden(&w, i));
            }
            let enter = |w: &mut World| {
                (0..240).for_each(|t| w.step([Input { special: t % 30 == 0, ..Input::IDLE }; 2]));
                assert!(w.place() == Place::Steeple && w.falls == 0);
            };
            enter(&mut w);
            // 도중에 나오면 그 문 앞이고, 아무것도 떨어지지 않는다.
            let mut w = again(&w);
            assert!(w.place() == Place::Steeple && w.can_go_home());
            w.go(crate::shop::Way::Floor(Place::Well), Vec3::INFINITY, Vec3::Z);
            (0..400).for_each(|_| w.step([Input::IDLE; 2]));
            let door = |w: &World| (at(w, i).y - RADIUS - LAST[0][1]).abs() < 0.1 && at(w, i).x > 10.0;
            assert!(w.place() == Place::Well && w.reveal.is_none() && door(&w) && laid(&mut w) == [true; 3], "{}", at(&w, i));
            // 이기고 바로 저장했다가 이어 해도, 그대로 나와도 같은 데 선다.
            let mut tower = World::new(Level::of(Place::Steeple));
            (tower.party.cleared, tower.told) = (LEAVES.to_vec(), w.told.clone());
            tower.told.push(Scene::Won(Place::Steeple));
            tower.finished = Some(0);
            let mut w = again(&tower);
            let mut seen = [0; 5];
            for _ in 0..60 * 6 {
                w.step([UP; 2]);
                seen[w.level.floor_mut().well.scene as usize] += 1;
                if w.level.floor_mut().well.scene == 0 && seen[2] > 0 { break; }
            }
            assert!(seen[1] > 90 && seen[2] > 90 && seen[3] == 0 && door(&w), "{seen:?} {}", at(&w, i));
            // 내려가는 도중에 저장해도 바닥까지 간다.
            (0..120).for_each(|_| w.step([UP; 2]));
            let mut w = again(&w);
            let (mut run, from) = (0, w.tick);
            while w.talk.is_none() {
                w.step([UP; 2]);
                run = if hidden(&w, i).is_some() { run + 1 } else { 0 };
                assert!(run <= 20 && w.tick - from < 60 * 45, "{i} {} {:?}", at(&w, i), hidden(&w, i));
            }
            assert!(w.talk.as_ref().is_some_and(|t| t.scene == Scene::Chat(Speaker::Byeotnwi, 0)) && at(&w, i).y < 1.2 && w.falls == 0);
            (0..600).for_each(|t| w.step([Input { jump: t % 8 == 0, ..Input::IDLE }; 2]));
            let mut w = again(&w);
            (0..60).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.talk.is_none() && w.folk.iter().any(|s| s.who == Who::Byeotnwi && s.feet == LADLE));
            // 서기가 덮개를 놓았다. 챙기기 전에는 끝 층의 문이 없고, 앞만 눌러 그 앞에 선다.
            let open = |w: &mut World| w.level.floor_mut().doors.iter().any(|d| d.to == Place::Summit);
            for k in [0, 1] {
                assert!(w.cover(i) == Some(k > 0) && w.cover(1 - i) == Some(false) && !open(&mut w));
                let from = w.tick;
                while grasp(&w, i).is_none() {
                    w.step([UP; 2]);
                    assert!(w.tick - from < 60 * 12 && w.talk.is_none(), "{}", at(&w, i));
                }
                // 혼자여도 둘 다 챙긴다. 첫 번째 것을 집고 저장해도 남는다.
                let first = grasp(&w, i).unwrap();
                w.step([Input { special: true, ..Input::IDLE }; 2]);
                assert!(w.cover(first) == Some(true) && first == if k == 0 { i } else { 1 - i });
                if k == 0 {
                    w = again(&w);
                }
            }
            // 문이 열리는 것을 비추고, 그때 꺼도 문은 열려 있다.
            assert!(w.readied() && w.reveal.is_some());
            (0..60 * 5).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(open(&mut w) && w.reveal.is_none() && !w.level.floor_mut().well.holds());
            let mut w = again(&w);
            let end = |w: &World| at(w, i).distance(spot(16.1, LAST[0][0], LAST[0][1]) - AXIS) < DOOR_REACH;
            let climb = |w: &mut World| {
                let (mut run, mut t) = (0, 0);
                while !end(w) || w.talk.is_some() {
                    t += 1;
                    // 처음 올랐을 때 장여가 먼저 말을 꺼낸다.
                    w.step([Input { jump: w.talk.is_some() && t % 8 == 0, ..UP }; 2]);
                    assert!(w.talk.as_ref().is_none_or(|t| t.scene == WINDING));
                    run = if hidden(w, i).is_some() && w.talk.is_none() { run + 1 } else { 0 };
                    assert!(t < 60 * 50 && run <= 20, "{} {:?}", at(w, i), hidden(w, i));
                }
                (0..240).for_each(|t| w.step([Input { special: t % 30 == 0, ..Input::IDLE }; 2]));
                assert!(w.place() == Place::Summit && w.falls == 0 && w.told.contains(&WINDING));
            };
            climb(&mut w);
            // 도중에 나오면 그 문 앞이고, 덮개는 그대로다.
            let mut w = again(&w);
            assert!(w.place() == Place::Summit && w.can_go_home());
            w.go(crate::shop::Way::Floor(Place::Well), Vec3::INFINITY, Vec3::Z);
            (0..400).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.place() == Place::Well && w.reveal.is_none() && door(&w) && w.readied(), "{}", at(&w, i));
            let mut w = again(&w);
            climb(&mut w);
            // 이름이 올라가는 동안 꺼도, 끝까지 보아도 바닥의 문이다. 볕뉘를 이긴 장면은 되풀이되지 않는다.
            w.talk = None;
            w.finished = Some(w.tick - w.entered);
            let mut shut = again(&w);
            for _ in 0..crate::summit::CREDITS + 400 {
                w.step([Input::IDLE; 2]);
            }
            for w in [&mut w, &mut shut] {
                for _ in 0..200 {
                    w.step([Input::IDLE; 2]);
                    let works = &w.level.floor_mut().well;
                    assert!(works.scene == 0 && !works.came);
                }
                assert!(w.place() == Place::Well && w.talk.is_none() && at(w, i).y < 1.0 && w.readied() && open(w), "{}", at(w, i));
            }
            climb(&mut w);
        }
    }

    /// 5층을 이긴 뒤 둘이 함께 앞만 눌러도 저마다 계단을 내려와 두레박을 타고, 바닥에서는 상의 덮개로, 저마다 제 것을 챙기면 끝 층의 문으로 안내한다.
    #[test]
    fn forward_after_the_steeple_goes_down_to_the_table() {
        for (players, calm) in [vec![0], vec![1], vec![0, 1]].into_iter().flat_map(|p| [false, true].map(|c| (p.clone(), c))) {
            let mut w = wake(&[], 5, 0.0, true);
            w.calm = calm;
            win(&mut w, 4);
            players.iter().for_each(|&i| w.join(i));
            let (mut run, mut close) = ([0; 2], 0);
            while players.iter().any(|&i| at(&w, i).y > 1.0) {
                w.step([UP; 2]);
                // 둘은 양쪽 계단으로 갈라져 내려오고, 두레박에도 나란히 선다.
                close += u32::from(players.len() == 2 && at(&w, 0).distance(at(&w, 1)) < 0.6);
                assert!(w.time() < 60 * 60, "{players:?} {calm} {} {}", at(&w, players[0]), at(&w, players[players.len() - 1]));
                for &i in &players {
                    let hides = hidden(&w, i).filter(|_| w.reveal.is_none());
                    run[i] = if hides.is_some() { run[i] + 1 } else { 0 };
                    assert!(run[i] <= 20 && w.players[i].as_ref().unwrap().vel.y > -6.0, "{players:?} {calm} {} {hides:?}", at(&w, i));
                }
            }
            println!("{players:?} {calm} {}초 {close}", w.time() / 60);
            // 난간의 틈 앞에서만 잠깐 겹친다.
            assert!(close < 240, "{close}");
            (0..3).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.level.floor_mut().well.guided == SERVED && w.falls == 0);
            // 그대로 누르고 있으면 둘 다 덮개를 챙겨 끝 층의 문까지 오른다.
            let (from, mut still) = (w.tick, [0; 2]);
            while players.iter().any(|&i| at(&w, i).distance(spot(16.1, LAST[0][0], LAST[0][1]) - AXIS) > DOOR_REACH) {
                let was = [0, 1].map(|i| w.players[i].as_ref().map(|p| p.pos));
                w.step([w.bot(0), w.bot(1)]);
                // 계단 발치의 등에 걸려 제자리걸음을 하지 않는다. 문 앞에서는 멎어 짝을 기다린다.
                for &i in players.iter().filter(|_| w.readied() && w.reveal.is_none()) {
                    still[i] += u32::from(at(&w, i).y < STOREY * 5.0 && w.players[i].as_ref().unwrap().pos.distance(was[i].unwrap()) < 0.02);
                    assert!(still[i] < 90, "{players:?} {calm} {i} {}", at(&w, i));
                }
                assert!(w.tick - from < 60 * 40, "{players:?} {calm} {} {}", at(&w, players[0]), at(&w, players[players.len() - 1]));
            }
        }
    }

    /// 5층을 이기고 돌아와 덮개가 다 떨어진 마당. 말도 한다.
    fn returned(players: &[usize]) -> World {
        let mut w = wake(&[], 5, 0.0, true);
        win(&mut w, 4);
        w.story = true;
        players.iter().for_each(|&i| w.join(i));
        (0..60 * 6).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(w.reveal.is_none() && w.talk.is_none() && !w.traded());
        w
    }

    /// 한 사람이 다섯째 발코니에서 쉬고 있어도, 내려간 사람은 말을 듣고 나서 두 덮개를 다 챙겨, 두레박을 맴돌지 않고 끝 층의 문까지 오른다. 쉬던 짝도 그다음에는 같은 문으로 간다.
    #[test]
    fn an_idle_partner_never_sends_anyone_in_circles() {
        for idle in 0..2 {
            let mut w = returned(&[0, 1]);
            let end = |w: &World, i: usize| at(w, i).distance(spot(16.1, LAST[0][0], LAST[0][1]) - AXIS) < DOOR_REACH;
            let (from, mut t) = (w.tick, 0);
            while !(w.traded() && end(&w, 1 - idle)) {
                t += 1;
                let input = if w.talk.is_some() { Input { jump: t % 8 == 0, ..UP } } else { w.bot(1 - idle) };
                w.step([0, 1].map(|i| if i == idle { Input::IDLE } else { input }));
                assert!(w.tick - from < 60 * 60, "{idle} {}", at(&w, 1 - idle));
            }
            let from = w.tick;
            while !(end(&w, 0) && end(&w, 1)) {
                w.step([UP; 2]);
                assert!(w.tick - from < 60 * 20, "{idle} {} {}", at(&w, 0), at(&w, 1));
            }
        }
    }

    /// 두레박을 타지 않고 뛰어내려 마당의 어디에 내려서도 볕뉘의 말을 듣고, 그다음에 위로 간다.
    #[test]
    fn the_welcome_reaches_anyone_who_leaps_down() {
        for (a, r) in (0..12).map(|n| n as f32 * 30.0).flat_map(|a| [3.0, 9.0, 16.0].map(|r| (a, r))) {
            let mut w = returned(&[0]);
            w.players[0].as_mut().unwrap().seat(spot(r, a, 6.0), Vec3::X);
            let from = w.tick;
            while !w.traded() {
                w.step([UP; 2]);
                assert!(w.tick - from < 60 * 40, "{a} {r} {}", at(&w, 0));
            }
        }
    }

    /// 계단과 난간의 모서리에 내려서거나 바닥의 문을 마주 보고 서도, 앞만 누르면 5층의 문까지 간다.
    #[test]
    fn forward_leaves_every_corner() {
        for (at_, way) in [([-13.05, 32.4, 4.74], 1.0), ([-13.05, 32.4, -4.74], 1.0), ([-13.16, 32.46, -4.46], 1.0), ([11.33, 8.3, -4.54], 1.0), ([11.33, 8.3, 4.54], 1.0), ([-17.02, 0.5, 0.03], -1.0)] {
            let mut w = wake(&[0], 5, 0.0, true);
            w.party.cleared = LEAVES[..=NIGHT].to_vec();
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            w.players[0].as_mut().unwrap().seat(AXIS + Vec3::from(at_), Vec3::X * way);
            (w.cameras[0].dir, w.cameras[0].heading) = (Vec3::X * way, Vec3::X * way);
            let from = w.tick;
            while at(&w, 0).distance(spot(16.1, LAST[1][0], LAST[1][1]) - AXIS) > DOOR_REACH {
                w.step([UP; 2]);
                assert!(w.tick - from < 60 * 50, "{at_:?} {}", at(&w, 0));
            }
        }
    }

    /// 떨어지는 덮개는 제 장면의 화면 안에 있고, 먼저 떨어져 매달린 덮개에 가리지 않는다.
    #[test]
    fn the_last_lid_falls_in_plain_sight() {
        let View::Rail { eye: [eye, _], look: [look, _], lens, .. } = DROP[NIGHT + 1] else { panic!() };
        let ahead = (look - eye).normalize();
        let sunward = |p: Vec3| turn(SUN).inverse() * (p - AXIS);
        let hinge = LEAF - WALL - 0.4;
        // 닫혔을 때와 반쯤, 다 떨어졌을 때의 바깥 끝과 가운데.
        for (fall, out, z) in [0.0f32, 0.8, 1.5].into_iter().flat_map(|f| [0.5, 0.95].map(|o| (f, o))).flat_map(|(f, o)| [-4.0, 0.0, 4.0].map(|z| (f, o, z))) {
            let p = AXIS + Vec3::Y * (CROWN - out * LEAF * fall.sin()) + turn(SUN) * Vec3::new(hinge - out * LEAF * fall.cos(), 0.0, z);
            assert!((p - eye).angle_between(ahead) < (lens / 2.0).to_radians(), "{fall} {out} {z} 화면 밖");
            let (from, to) = (sunward(eye), sunward(p));
            for n in 2..4 {
                let x = WALL - LEAF * (n + 1) as f32;
                let s = (x - from.x) / (to.x - from.x);
                assert!(!(0.0..1.0).contains(&s) || from.lerp(to, s).y < CROWN - LEAF, "{fall} {out} {z} {n}째 뒤");
            }
        }
    }

    /// 밥상의 밤을 지나기 전에는 5층의 문에 닿을 계단이 없고, 덮개는 이긴 만큼만 열려 있다.
    #[test]
    fn the_fifth_door_waits_for_the_supper() {
        for (count, story) in [(3, false), (4, true)] {
            let mut w = wake(&[0], 4, 0.0, true);
            w.party.cleared = LEAVES[..count].to_vec();
            w.story = story;
            (0..40).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!w.level.floor_mut().well.laid[NIGHT - 1], "{count}");
            (0..60).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.night() == story);
        }
        assert!(!Place::Steeple.open(&wake(&[], 4, 0.0, true).party) && Place::Steeple.open(&wake(&[], 5, 0.0, true).party));
    }

    /// 다 이긴 마당의 땅에서 깨어나든 돌아온 문 앞에서 깨어나든, 앞만 누르고 있으면 이긴 문에 멎지 않고 4층의 문까지 올라 거기 머문다. 2층까지 이겼으면 3층의 문이고, 4층까지 이겼으면 널로 막힌 5층의 문이다.
    #[test]
    fn forward_from_anywhere_ends_at_the_new_door() {
        for (players, camp, count) in [vec![0], vec![1], vec![0, 1]].into_iter().flat_map(|p| [(0, 3), (2, 3), (3, 3), (4, 3), (0, 2), (1, 2), (1, 3), (0, 4), (1, 4), (2, 4), (3, 4), (4, 4)].map(|(camp, count)| (p.clone(), camp, count))) {
            let mut w = wake(&[], camp, 0.0, true);
            w.party.cleared = LEAVES[..count].to_vec();
            players.iter().for_each(|&i| w.join(i));
            let door = [THIRD, FOURTH, LAST[1]][count - 2];
            let there = |w: &World| players.iter().all(|&i| at(w, i).distance(spot(16.1, door[0], door[1]) - AXIS) < DOOR_REACH);
            let mut top = 0f32;
            while !there(&w) {
                w.step([UP; 2]);
                let low = players.iter().map(|&i| at(&w, i).y).fold(f32::INFINITY, f32::min);
                top = top.max(low);
                // 계단이 끝까지 이어진 뒤에는 어디서도 도로 내려가지 않는다.
                assert!(w.time() < 60 * if count == 4 { 50 } else { 140 } && (count < 4 || low > top - 2.0), "{players:?} {camp} {count} {} {}", at(&w, players[0]), at(&w, players[players.len() - 1]));
            }
            (0..60 * 8).for_each(|_| w.step([UP; 2]));
            assert!(there(&w) && w.falls == 0, "{players:?} {camp} {count} {}", at(&w, players[0]));
        }
    }

    /// 3층을 이기기 전에는 셋째 발코니에서 두 번 뛰어도 매달린 계단에 닿지 못하고, 4층의 문도 열리지 않는다.
    #[test]
    fn the_last_stairs_hang_until_the_third_leaf_falls() {
        for (side, late) in [1.0f32, -1.0].into_iter().flat_map(|s| [0, 25, 50].map(|t| (s, t))) {
            let mut w = wake(&[0], 3, 0.0, true);
            (0..2).for_each(|_| w.step([Input::IDLE; 2]));
            w.players[0].as_mut().unwrap().seat(spot(OUTER[0], side * 6.0, THIRD[1] + RADIUS + 0.1), Vec3::X);
            let mut top = 0f32;
            for t in 0..300 {
                let p = at(&w, 0);
                let to = (spot(OUTER[0], side * (p.z.atan2(p.x).to_degrees().abs() + 8.0), 0.0) - AXIS - p).with_y(0.0).normalize();
                let ahead = w.cameras[0].heading.with_y(0.0).normalize();
                let jump = (20 + late..36 + late).contains(&t) || (40 + late..60 + late).contains(&t);
                w.step([Input { stick: Vec2::new(to.dot(ahead.cross(Vec3::Y)), to.dot(ahead)), jump, ..Input::IDLE }, Input::IDLE]);
                if w.players[0].as_ref().unwrap().ground.is_some() { top = top.max(at(&w, 0).y); }
            }
            assert!(top < STOREY * 3.0 + 2.5, "{side} {late} {top}");
        }
        assert!(!Place::Keep.open(&wake(&[], 3, 0.0, true).party) && Place::Keep.open(&wake(&[], 4, 0.0, true).party));
    }

    /// 둘째 발코니의 틈 앞에 서면 두레박이 거기로 오고, 넷째에서 탄 사람은 거기를 그냥 지난다. 두 틈에 따로 서서 기다려도 둘 다 탈 차례가 온다.
    #[test]
    fn the_bucket_serves_both_balconies() {
        let [a, r, _, low, mid] = BUCKET;
        let wait = |y: f32| spot(RIM + 1.1, a, y + RADIUS);
        let mut w = wake(&[0, 1], 4, 0.0, true);
        w.players[0].as_mut().unwrap().seat(wait(mid), Vec3::X);
        w.players[1].as_mut().unwrap().seat(spot(4.0, 90.0, RADIUS), Vec3::X);
        (0..600).for_each(|_| w.step([Input::IDLE; 2]));
        assert!((deck(&w) - mid).abs() < 0.02, "{}", deck(&w));
        // 부른 사람이 그대로 서 있어도, 위에서 기다리는 사람에게도 온다.
        w.players[1].as_mut().unwrap().seat(wait(TOP), Vec3::X);
        let (mut up, mut down) = (false, false);
        (0..TURNS * 4).for_each(|_| { w.step([Input::IDLE; 2]); up |= deck(&w) > TOP - 0.02; down |= up && deck(&w) < mid + 0.02; });
        assert!(up && down);
        // 짝이 둘째 발코니에서 기다려도 탄 사람은 바닥까지 간다.
        let mut w = wake(&[0, 1], 4, 0.0, true);
        (0..10).for_each(|_| w.step([Input::IDLE; 2]));
        w.players[1].as_mut().unwrap().seat(wait(mid), Vec3::X);
        let aboard = spot(r, a, deck(&w) + RADIUS);
        w.players[0].as_mut().unwrap().seat(aboard, Vec3::X);
        for _ in 0..60 * 14 {
            w.step([Input::IDLE; 2]);
            assert!((w.players[0].as_ref().unwrap().pos - spot(r, a, 0.0)).with_y(0.0).length() < 1.0, "{}", at(&w, 0));
        }
        assert!(at(&w, 0).y - RADIUS < low + 0.1);
    }

    /// 상 끝에 선 반짝은 어느 길도 막지 않는다.
    #[test]
    fn the_stone_guest_blocks_no_road() {
        let off = |line: &[Vec3]| line.iter().filter(|p| p.y < 3.0).map(|p| (p - STONE).with_y(0.0).length()).fold(f32::INFINITY, f32::min);
        assert!(HIGHER.iter().flatten().all(|line| off(line) > 3.0));
        assert!((STONE - AXIS).length() + 0.9 < INNER[0] - INNER[1] - 1.0);
    }

    /// 1층을 이겨야 둘째 문이 열리고, 2층에서 도중에 나오면 그 문 앞으로, 이기면 셋째 발코니로 돌아온다.
    #[test]
    fn the_second_door_leads_to_the_belfry_and_back() {
        for won in [false, true] {
            let mut w = wake(&[0], 2, 0.0, won);
            w.players[0].as_mut().unwrap().seat(spot(15.6, UPPER[0], UPPER[1] + RADIUS), Vec3::NEG_X);
            (0..240).for_each(|t| w.step([Input { special: t % 30 == 0, ..Input::IDLE }, Input::IDLE]));
            assert_eq!(w.place(), if won { Place::Belfry } else { Place::Well });
        }
        for won in [false, true] {
            let mut w = World::new(Level::of(Place::Belfry));
            w.story = false;
            w.party.cleared.push(Place::Roof);
            w.join(0);
            if won {
                w.party.cleared.push(Place::Belfry);
                w.finished = Some(0);
                let mut again = World::new(Level::of(Place::Roof));
                assert!(again.restore(&w.save()) && again.place() == Place::Well);
                again.join(0);
                assert!((at(&again, 0).y - RADIUS - HOME[1]).abs() < 0.1);
            }
            if won {
                // 1층을 다시 이기고 저장하면 2층이 아니라 1층에서 돌아온 자리다.
                let mut roof = World::new(Level::of(Place::Roof));
                (roof.party.cleared, roof.finished) = (LEAVES[..2].to_vec(), Some(0));
                let mut again = World::new(Level::of(Place::Roof));
                assert!(again.restore(&roof.save()));
                again.join(0);
                assert!((at(&again, 0).y - RADIUS - BACK[1]).abs() < 0.1);
            }
            assert!(w.can_go_home());
            w.go(crate::shop::Way::Floor(Place::Well), Vec3::INFINITY, Vec3::Z);
            (0..700).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.place() == Place::Well && w.reveal.is_none() && (at(&w, 0).y - RADIUS - if won { HOME[1] } else { UPPER[1] }).abs() < 0.1, "{won} {}", at(&w, 0));
        }
    }

    fn deck(w: &World) -> f32 {
        let b = &w.level.blocks[w.level.floor.as_ref().unwrap().movers[0].block];
        b.center.y + b.half.y
    }

    /// 두레박은 덮개가 열릴 때까지 매여 있다. 풀린 뒤에는 사람이 타면 바닥까지 내려가고, 내리면 도로 올라와 기다린다. 어느 틱에 들어와도 같다.
    #[test]
    fn the_bucket_goes_down_with_a_rider_and_comes_back_empty() {
        let [a, r, _, low, high] = BUCKET;
        for tick in [0, 777] {
            let mut w = wake(&[0], 2, 0.0, false);
            w.tick = tick;
            w.players[0].as_mut().unwrap().seat(spot(r, a, high + RADIUS), Vec3::X);
            (0..900).for_each(|_| { w.step([Input::IDLE; 2]); assert!((deck(&w) - high).abs() < 0.02, "{tick} {}", deck(&w)); });
            let mut w = wake(&[0, 1], 2, 0.0, true);
            w.tick = tick;
            (0..300).for_each(|_| { w.step([Input::IDLE; 2]); assert!((deck(&w) - high).abs() < 0.02, "빈 두레박은 기다린다"); });
            w.players[0].as_mut().unwrap().seat(spot(r, a, high + RADIUS), Vec3::X);
            // 짝이 바로 밑에 서 있으면 그 머리 위에서 멎는다.
            w.players[1].as_mut().unwrap().seat(spot(r, a, RADIUS), Vec3::X);
            let mut held = 0;
            while (at(&w, 1) - (spot(r, a, 0.0) - AXIS)).with_y(0.0).length() < 1.0 {
                w.step([Input::IDLE; 2]);
                held += u32::from((0.0..2.5).contains(&(deck(&w) - at(&w, 1).y)));
                assert!(w.time() < 60 * 30 && at(&w, 1).y > RADIUS - 0.05 && deck(&w) - at(&w, 1).y > 1.0, "{tick} {}", at(&w, 1));
            }
            // 그래도 비키지 않으면 3초쯤 뒤에 밀려난다.
            assert!((PATIENCE..PATIENCE * 2).contains(&held), "{held}");
            (0..300).for_each(|_| w.step([Input::IDLE; 2]));
            assert!((at(&w, 0).y - RADIUS - low).abs() < 0.1, "{tick} {}", at(&w, 0));
            w.players[0].as_mut().unwrap().seat(spot(4.0, 60.0, RADIUS), Vec3::X);
            (0..500).for_each(|_| w.step([Input::IDLE; 2]));
            assert!((deck(&w) - high).abs() < 0.1, "{tick} {}", deck(&w));
        }
    }

    /// 이기고 돌아온 때부터 앞만 누르고 있으면, 이긴 장면이 끝난 뒤 두레박을 타고 바닥에 내려선다. 떨어지지도, 가려지지도 않는다.
    #[test]
    fn forward_after_a_win_rides_the_bucket_down() {
        for (players, calm, leaf) in [vec![0], vec![1], vec![0, 1]].into_iter().flat_map(|p| [false, true].map(|c| (p.clone(), c))).flat_map(|(p, c)| [0, 1, 2].map(|leaf| (p.clone(), c, leaf))) {
            let mut w = wake(&[], 2 + leaf, 0.0, true);
            w.calm = calm;
            (w.level.floor_mut().well.came, w.level.floor_mut().well.leaf) = (true, leaf);
            players.iter().for_each(|&i| w.join(i));
            let start: Vec<Vec3> = players.iter().map(|&i| at(&w, i)).collect();
            let mut run = [0; 2];
            while players.iter().any(|&i| at(&w, i).y > 1.0) {
                w.step([UP; 2]);
                assert!(w.time() < 60 * if leaf == 0 { 25 } else { 45 }, "{players:?} {calm} {leaf} {} {}", at(&w, players[0]), deck(&w));
                for (n, &i) in players.iter().enumerate() {
                    let p = w.players[i].as_ref().unwrap();
                    assert!(w.reveal.is_none() || at(&w, i).distance(start[n]) < 0.5, "보이지 않는 채로 걸었다");
                    assert!(p.vel.y > -6.0, "{players:?} {calm} {leaf} {} 떨어졌다", at(&w, i));
                    let pose = w.cameras[i].pose();
                    let hides = hidden(&w, i).filter(|_| w.reveal.is_none());
                    let hides = hides.or_else(|| (w.reveal.is_none() && !pose.frames(p.pos)).then_some(pose.eye - AXIS));
                    run[i] = if hides.is_some() { run[i] + 1 } else { 0 };
                    assert!(run[i] <= 20, "{players:?} {calm} {leaf} {} {hides:?}", at(&w, i));
                }
            }
            // 그대로 누르고 있으면 상 옆의 계단을 올라 첫 발코니에 닿는다.
            while players.iter().any(|&i| at(&w, i).y < STOREY) {
                w.step([UP; 2]);
                assert!(w.time() < 60 * if leaf == 0 { 45 } else { 70 }, "{players:?} {calm} {} {}", at(&w, players[0]), at(&w, players[players.len() - 1]));
            }
        }
    }

    /// 1층을 이기고 바닥에 내려선 뒤로도 앞만 누르면, 이긴 첫 문에 멎지 않고 둘째 문까지 올라 거기 머문다. 떨어지지도 가려지지도 않는다.
    #[test]
    fn forward_after_the_first_win_finds_the_second_door() {
        let end = |w: &World, i: usize| at(w, i).distance(spot(16.1, UPPER[0], UPPER[1]) - AXIS) < DOOR_REACH;
        for players in [&[0][..], &[1], &[0, 1]] {
            let mut w = wake(players, 2, 0.0, true);
            let (mut run, mut stay) = ([0; 2], 0);
            while stay < 120 {
                w.step([UP; 2]);
                stay = if players.iter().all(|&i| end(&w, i)) { stay + 1 } else { 0 };
                assert!(w.time() < 60 * 70 && w.falls == 0, "{players:?} {}", at(&w, players[0]));
                for &i in players {
                    run[i] = if w.reveal.is_none() && hidden(&w, i).is_some() { run[i] + 1 } else { 0 };
                    assert!(run[i] <= 20, "{players:?} {} {:?}", at(&w, i), hidden(&w, i));
                }
            }
        }
    }

    /// 2층을 이긴 뒤 첫 발코니에서 앞만 누르면, 둘째 발코니에서 돌아 셋째 발코니의 문까지 오른다. 이기기 전에는 계단이 없어 발코니의 끝에 선다.
    #[test]
    fn forward_climbs_past_the_laid_bridge() {
        for (i, side, won) in [(0, 1.0, true), (1, -1.0, true), (0, 1.0, false), (1, -1.0, false)] {
            let mut w = wake(&[i], if won { 3 } else { 2 }, 0.0, true);
            w.step([Input::IDLE; 2]);
            let along = |a: f32| Vec3::new(-a.to_radians().sin(), 0.0, a.to_radians().cos()) * side;
            let (a, r, y, way) = if won { (30.0, OUTER[0], STOREY + 0.8, 1.0) } else { (164.0, INNER[0], STOREY * 2.0 + 0.1, -1.0) };
            w.players[i].as_mut().unwrap().seat(spot(r, side * a, y + RADIUS), along(side * a) * way);
            w.cameras[i].dir = along(side * a) * way;
            w.cameras[i].heading = w.cameras[i].dir;
            let mut run = 0;
            for t in 0..60 * 20 {
                w.step([UP; 2]);
                run = if t > 60 && hidden(&w, i).is_some() { run + 1 } else { 0 };
                assert!(run <= 20, "{i} {}", at(&w, i));
                if at(&w, i).y > STOREY * 3.0 && at(&w, i).x > 12.0 { break; }
            }
            assert!((at(&w, i).y > STOREY * 3.0) == won && w.falls == 0, "{i} {won} {}", at(&w, i));
        }
    }

    /// 세 층 가운데 어느 것을 이기고 돌아와도, 같은 안내를 따르는 둘은 내려가고 두레박을 타는 동안 한 자리에 포개지지 않는다.
    #[test]
    fn two_never_stand_in_one_another() {
        for (leaf, bot, calm) in [0, 1, 2].into_iter().flat_map(|leaf| [(leaf, false, false), (leaf, false, true), (leaf, true, false)]) {
            let mut w = wake(&[], 2 + leaf, 0.0, true);
            w.calm = calm;
            let works = &mut w.level.floor_mut().well;
            (works.came, works.homing, works.leaf) = (true, true, leaf);
            [0, 1].into_iter().for_each(|i| w.join(i));
            let (mut close, mut aboard) = (0, 0);
            while (0..2).any(|i| at(&w, i).y > 1.0) {
                w.step([0, 1].map(|i| if bot { w.bot(i) } else { UP }));
                let (p, q) = (at(&w, 0), at(&w, 1));
                close += u32::from(p.distance(q) < 0.6);
                aboard += u32::from([p, q].iter().all(|p| (*p - (spot(BUCKET[1], BUCKET[0], p.y) - AXIS)).length() < 1.9 && (1.2..STOREY * 2.0 - 1.0).contains(&p.y)));
                assert!(w.time() < 60 * 45, "{leaf} {bot} {calm} {p} {q}");
            }
            // 1층을 이긴 뒤의 자동 입력은 계단으로 걸어 내려간다.
            assert!(close <= 12 && w.falls == 0 && (aboard > 200 || bot && leaf == 0), "{leaf} {bot} {calm} {close} {aboard}");
        }
    }

    /// 앞만 누르는 둘은 처음 오를 때도, 바닥에 내려서서 다시 오를 때도 걷는 동안 포개지지 않고, 마주 오는 둘은 서로를 막지 않는다.
    #[test]
    fn two_walk_in_file_on_the_way_up() {
        for (leaf, calm) in [None, Some(0), Some(1), Some(2)].into_iter().flat_map(|l| [(l, false), (l, true)]) {
            let mut w = match leaf {
                None => wake(&[0, 1], 0, 0.0, false),
                Some(leaf) => {
                    let mut w = wake(&[], 2 + leaf, 0.0, true);
                    let works = &mut w.level.floor_mut().well;
                    (works.came, works.homing, works.leaf) = (true, true, leaf);
                    [0, 1].into_iter().for_each(|i| w.join(i));
                    w
                }
            };
            w.calm = calm;
            let mut close = 0;
            for _ in 0..60 * 50 {
                w.step([UP; 2]);
                let (p, q) = (at(&w, 0), at(&w, 1));
                close += u32::from(p.distance(q) < 0.5);
            }
            // 두레박의 틈 앞에서 잠깐 스치는 것은 봐준다.
            assert!(close <= 12 && w.falls == 0 && [0, 1].iter().all(|&i| at(&w, i).y > 1.0), "{leaf:?} {calm} {close} {} {}", at(&w, 0), at(&w, 1));
        }
        for i in 0..2 {
            let mut w = wake(&[0, 1], 0, 0.0, false);
            w.players[1 - i].as_mut().unwrap().seat(AXIS + door() + Vec3::NEG_X * 2.0, Vec3::NEG_X);
            w.cut_cameras();
            while at(&w, i).distance(door()) > DOOR_REACH {
                w.step([0, 1].map(|n| if n == i { UP } else { Input { stick: Vec2::NEG_Y, ..Input::IDLE } }));
                assert!(w.time() < 60 * 20, "{i} {} {}", at(&w, 0), at(&w, 1));
            }
        }
    }

    /// 1층만 이겼으면 발코니에서든 벽의 계단에서든 두 번 뛰어도 매달린 셋째 계단이나 셋째 발코니에 닿지 못한다.
    #[test]
    fn the_hoisted_stairs_cannot_be_jumped() {
        for (from, side, late) in [172.0f32, 160.0, 152.0, 144.0, 132.0, 110.0].into_iter().flat_map(|a| [1.0f32, -1.0].map(|s| (a, s))).flat_map(|(a, s)| [0, 25, 50].map(|t| (a, s, t))) {
            let mut w = wake(&[0], 2, 0.0, true);
            w.party.clear(Place::Roof);
            let (r, y) = if from > LANDING { (INNER[0], STOREY * 2.0) } else { (OUTER[0], STOREY * (1.0 + (from - WIDE) / (LANDING - WIDE))) };
            w.players[0].as_mut().unwrap().seat(spot(r, side * from, y + RADIUS + 0.1), Vec3::X);
            for t in 0..300 {
                // 셋째 계단이 놓일 길을 따라 오르며 두 번 뛴다.
                let p = at(&w, 0);
                let to = (spot(INNER[0], side * (p.z.atan2(p.x).to_degrees().abs() - 8.0), 0.0) - AXIS - p).with_y(0.0).normalize();
                let ahead = w.cameras[0].heading.with_y(0.0).normalize();
                let jump = (20 + late..36 + late).contains(&t) || (40 + late..60 + late).contains(&t);
                w.step([Input { stick: Vec2::new(to.dot(ahead.cross(Vec3::Y)), to.dot(ahead)), jump, ..Input::IDLE }, Input::IDLE]);
                let p = w.players[0].as_ref().unwrap();
                assert!(p.ground.is_none() || at(&w, 0).y < STOREY * 2.0 + 2.5, "{from} {side} {late} {}", at(&w, 0));
            }
            assert!(at(&w, 0).y < STOREY * 2.0 + 2.5, "{from} {side} {late} {}", at(&w, 0));
        }
    }

    /// 두 층을 다 이긴 뒤 둘째 발코니에서 이어 해도, 1층을 다시 이기고 와도 앞만 누르면 둘 다 두레박을 타고 바닥에 내려선다.
    #[test]
    fn forward_from_the_second_balcony_still_rides_down() {
        for (players, came) in [vec![0], vec![1], vec![0, 1]].into_iter().flat_map(|p| [false, true].map(|c| (p.clone(), c))) {
            let mut w = wake(&[], 2, 0.0, true);
            w.party.cleared.push(Place::Belfry);
            w.level.floor_mut().well.came = came;
            players.iter().for_each(|&i| w.join(i));
            while players.iter().any(|&i| at(&w, i).y > 1.0) {
                w.step([UP; 2]);
                assert!(w.time() < 60 * 30, "{players:?} {came} {} {}", at(&w, players[0]), at(&w, players[players.len() - 1]));
            }
            assert_eq!(w.falls, 0);
        }
    }

    /// 이긴 뒤에는 너새가 상머리에 서 있고 당목이 상 뒤에 앉아 있다. 다가가 특수 동작을 누르면 이야기를 두 가지 한다.
    #[test]
    fn the_family_talks_at_the_table() {
        for (i, (n, (at_table, off))) in [(SUPPER, Vec3::new(1.2, 0.0, -1.2)), (KNEEL, Vec3::new(0.0, 0.0, 3.2)), (STONE, Vec3::new(-0.6, 0.0, 1.6))].into_iter().enumerate().flat_map(|k| [(0, k), (1, k)]) {
            let mut w = wake(&[i], 1, 0.0, true);
            w.party.cleared.extend([Place::Belfry, Place::Glass]);
            w.told = LEAVES[..NIGHT].iter().map(|p| Scene::Won(*p)).collect();
            let who = Speaker::Boss([Place::Roof, Place::Belfry, Place::Crystal][n]);
            w.stand(at_table + off);
            w.story = true;
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            let first = crate::chat::GUEST * usize::from(n == 2);
            for n in first..first + if n == 2 { 1 } else { 2 } {
                w.step([Input { special: true, ..Input::IDLE }; 2]);
                assert_eq!(w.talk.as_ref().map(|t| t.scene), Some(crate::story::Scene::Chat(who, n)), "{i} {:?}", at(&w, i));
                let folk = w.level.floor.as_ref().unwrap().folks.iter().find(|f| f.who == who).unwrap();
                assert!(folk.pos != SUPPER || w.gaze(folk).dot((at(&w, i) + AXIS - folk.pos).with_y(0.0).normalize()) > 0.99);
                let mut t = 0;
                while w.talk.is_some() {
                    t += 1;
                    w.step([Input { jump: t % 90 == 0, ..Input::IDLE }; 2]);
                }
                (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            }
        }
    }

    /// 이긴 뒤에는 층을 마치기 전에 메뉴로 나오거나, 저장했다가 이어 하거나, 장면 도중에 짝이 들어와도 창과 덮개를 다 본다.
    #[test]
    fn the_win_scene_is_never_lost() {
        let mut roof = World::new(Level::of(Place::Roof));
        roof.story = false;
        roof.join(0);
        roof.party.cleared.push(Place::Roof);
        let mut left = roof;
        left.level.floor_mut().boss = crate::garden::nest::level().floor_mut().boss.clone();
        left.level.floor_mut().boss.as_mut().unwrap().hp = 0.0;
        left.go(crate::shop::Way::Floor(Place::Well), Vec3::INFINITY, Vec3::Z);
        let mut done = World::new(Level::of(Place::Roof));
        done.party.cleared.push(Place::Roof);
        done.finished = Some(0);
        let mut again = World::new(Level::of(Place::Roof));
        assert!(again.restore(&done.save()));
        again.join(0);
        for (n, mut w) in [left, again].into_iter().enumerate() {
            let mut seen = [0; 3];
            for t in 0..700 {
                w.step([Input::IDLE; 2]);
                if w.place() != Place::Well { continue; }
                seen[w.level.floor.as_ref().unwrap().well.scene as usize] += 1;
                // 하나는 장면을 기다리는 사이에, 하나는 장면 가운데에 짝이 들어온다.
                if seen[1 - n] == [60, 10][n] && w.players[1].is_none() { w.join(1); }
                assert!(w.reveal.is_none() || w.level.floor.as_ref().unwrap().well.scene > 0, "{n} {t}");
                assert!(t < 699 || (at(&w, 0).y - RADIUS - STOREY * 2.0).abs() < 0.1, "{n} {}", at(&w, 0));
            }
            assert!(w.players[1].is_some() && seen[1] >= 100 && seen[2] >= 100, "{n} {seen:?}");
        }
    }

    /// 아무렇게나 달리고 뛰어도 우물 밖이나 바닥 밑으로 나가지 않는다.
    #[test]
    fn nobody_gets_out() {
        for (camp, seed) in (0..6).flat_map(|c| [1u32, 2, 3].map(|s| (c, s * 7919 + c as u32))) {
            let mut w = wake(&[0, 1], camp, 0.0, seed % 2 == 0);
            if camp > 3 || seed % 3 == 0 {
                w.party.cleared = LEAVES.to_vec();
            }
            let mut luck = seed;
            let mut sticks = [Input::IDLE; 2];
            for t in 0..60 * 60 {
                if t % 20 == 0 {
                    sticks = [(); 2].map(|_| {
                        luck = luck.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        Input { stick: Vec2::from_angle((luck >> 16) as f32 * 0.01), jump: luck >> 30 > 0, dash: luck >> 29 == 1, ..Input::IDLE }
                    });
                }
                w.step(sticks);
                for i in 0..2 {
                    let p = at(&w, i);
                    assert!(w.players[i].as_ref().unwrap().active() && p.with_y(0.0).length() < WALL && (0.0..STOREY * 6.0).contains(&p.y), "{camp} {seed} {t} {p}");
                }
            }
        }
    }

    /// 바닥을 아무렇게나 다녀도 벽이나 기둥이 몸을 1초 넘게 가리지 않는다.
    #[test]
    fn roaming_the_ground_never_hides_the_person() {
        for (seed, calm) in (1..10u32).map(|s| (s * 7919, s % 3 == 0)) {
            let mut w = wake(&[0, 1], 0, 0.0, seed % 2 == 0);
            w.calm = calm;
            let (mut luck, mut sticks, mut run) = (seed, [Input::IDLE; 2], [0; 2]);
            for t in 0..60 * 60 {
                if t % 45 == 0 {
                    sticks = [(); 2].map(|_| {
                        luck = luck.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        Input { stick: Vec2::from_angle((luck >> 16) as f32 * 0.01), jump: luck >> 30 > 2, ..Input::IDLE }
                    });
                }
                w.step(sticks);
                for i in (0..2).filter(|_| w.reveal.is_none()) {
                    let hides = hidden(&w, i);
                    run[i] = if hides.is_some() { run[i] + 1 } else { 0 };
                    assert!(run[i] < 60, "{seed} {calm} {t} {} 눈 {} {hides:?}", at(&w, i), w.cameras[i].eye() - AXIS);
                }
            }
        }
    }

    /// 내려올 때는 화면도 내려가는 쪽을 본다.
    #[test]
    fn the_view_turns_to_look_down_the_stairs() {
        for i in 0..2 {
            let mut w = wake(&[i], 2, 0.0, true);
            w.level.floor_mut().well.homing = true;
            let side = if i == 0 { 1.0 } else { -1.0 };
            w.players[i].as_mut().unwrap().seat(flights(side)[1][20] + Vec3::Y * (RADIUS + 0.3), Vec3::X);
            let mut wrong = 0;
            while at(&w, i).y > STOREY + 2.0 {
                w.step([0, 1].map(|n| if n == i { w.bot(n) } else { Input::IDLE }));
                let p = w.players[i].as_ref().unwrap();
                wrong += u32::from(w.time() > 120 && p.speed() > 4.0 && w.cameras[i].heading.dot(p.vel.with_y(0.0).normalize()) < 0.5);
                assert!(w.time() < 60 * 30);
            }
            assert!(wrong < 30, "{i} {wrong}");
        }
    }

    /// 이기고 돌아오면 늘 같은 창을 2초 비추고, 이어서 덮개가 떨어지는 것을 비춘다. 흔들림이 적은 설정에서도 같다.
    #[test]
    fn a_win_opens_one_leaf() {
        let mut first = None;
        for (players, calm, leaf) in [(1, false, 0), (2, false, 0), (2, true, 0), (1, false, 1), (2, true, 1), (1, false, 2), (2, true, 2), (1, false, 3), (2, true, 3), (1, false, 4), (2, true, 4)] {
            let mut w = wake(&[], [2, 3, 4, 0, 5][leaf], 0.0, true);
            w.party.cleared = LEAVES[..=leaf].to_vec();
            w.calm = calm;
            (w.level.floor_mut().well.came, w.level.floor_mut().well.leaf) = (true, leaf);
            (0..players).for_each(|i| w.join(i));
            let (mut pane, mut drop, mut bridge) = (0, 0, 0);
            let mut sun = 0;
            for _ in 0..620 {
                w.step([Input::IDLE; 2]);
                let works = &w.level.floor.as_ref().unwrap().well;
                assert!(matches!(leaf, 0 | NIGHT..) || !works.laid[leaf - 1] || works.freed.is_some_and(|t| w.tick >= t + SINK));
                match works.scene {
                    1 => pane += 1,
                    2 => drop += 1,
                    3 => bridge += 1,
                    4 => sun += 1,
                    _ => {}
                }
                if pane == 60 && drop == 0 {
                    let pose = w.cameras[0].pose();
                    assert!(*first.get_or_insert(pose) == pose && w.one_screen == (players == 2));
                }
            }
            assert!((100..=121).contains(&pane) && (100..=131).contains(&drop) && (matches!(leaf, 0 | 4) && bridge == 0 || (110..=131).contains(&bridge)), "{pane} {drop} {bridge}");
            assert!(sun == 0 && leaf != NIGHT || (110..=131).contains(&sun) && leaf == NIGHT, "{sun}");
            // 위의 계단은 비추는 사이에 다 내려앉는다.
            assert!(w.level.floor.as_ref().unwrap().well.laid == [leaf > 0, leaf > 1, leaf > 2]);
            assert!(w.reveal.is_none() && w.level.floor.as_ref().unwrap().well.fell.unwrap() < w.tick);
        }
    }

    /// 첫 두 덮개를 뜯어 쓴 뒤에 그 층을 다시 이기고 오면, 없는 덮개도 이미 놓인 계단도 다시 떨어지지 않는다.
    #[test]
    fn a_spent_leaf_does_not_fall_again() {
        for leaf in [0, 1] {
            let mut w = wake(&[], leaf + 2, 0.0, true);
            w.party.cleared = LEAVES.to_vec();
            arrive(&mut w.level, LEAVES[leaf], true);
            w.join(0);
            let mut seen = [0; 5];
            for _ in 0..620 {
                w.step([Input::IDLE; 2]);
                let works = &w.level.floor.as_ref().unwrap().well;
                seen[works.scene as usize] += 1;
                assert!(works.fell.is_none() && works.freed.is_none());
            }
            assert!(seen[1] >= 100 && seen[2..] == [0; 3] && w.level.floor_mut().well.laid == [true; 3], "{leaf} {seen:?}");
        }
    }

    /// 좌판의 것은 모두 그 앞에 서서 살 수 있고, 앞에 선 사람에게는 그 물건이 나온다. 꿀빵은 몇 번이고 산다. 흙 대롱은 그렝이를 이긴 뒤에 나온다.
    #[test]
    fn everything_on_the_stall_can_be_bought() {
        for (i, keep) in [(0, false), (1, true)] {
            let mut w = wake(&[i], 0, 0.0, true);
            w.party.cleared = LEAVES[..if keep { 4 } else { 1 }].to_vec();
            w.party.purse = 1000;
            w.step([Input::IDLE; 2]);
            let count = WARES.len() - usize::from(!keep);
            assert!(w.level.floor_mut().goods.len() == count);
            for (n, (ware, price, _)) in WARES.into_iter().enumerate().take(count).chain([(1, WARES[1])]) {
                let (purse, points) = (w.party.purse, w.heroes.each_ref().map(|h| h.points));
                let front = shelf(n) + inward(shelf(n)) * if n < 2 { 1.1 } else { 0.9 };
                w.players[i].as_mut().unwrap().seat(front.with_y(RADIUS), Vec3::X);
                (0..20).for_each(|_| w.step([Input::IDLE; 2]));
                let p = w.players[i].as_ref().unwrap().pos;
                let floor = w.level.floor.as_ref().unwrap();
                assert!(floor.offer(p, &w.party).is_some_and(|g| g.ware == ware && g.price == price), "{ware:?} {} {:?}", p - AXIS, floor.offer(p, &w.party));
                // 한 닢이라도 모자라면 팔지 않는다.
                w.party.purse = price - 1;
                w.step([Input { special: true, ..Input::IDLE }; 2]);
                assert!(w.party.purse == price - 1 && w.heroes.each_ref().map(|h| h.points) == points, "{ware:?}");
                w.party.purse = purse;
                w.step([Input::IDLE; 2]);
                w.step([Input { special: true, ..Input::IDLE }; 2]);
                assert!(w.party.purse == purse - price && w.party.has(ware) == (ware != Ware::Cake), "{ware:?}");
                assert!(ware != Ware::Cake || w.heroes.each_ref().map(|h| h.points) == points.map(|p| p + 1));
                w.step([Input::IDLE; 2]);
            }
        }
    }

    /// 덮개를 챙기라는 카드가 뜬 자리에서는 어디서든 버튼이 이야기가 아니라 덮개를 챙긴다.
    #[test]
    fn the_cover_comes_before_the_talk() {
        let mut first = returned(&[0]);
        first.told.extend([WELCOMED, COVERS]);
        first.step([Input::IDLE; 2]);
        let saved = first.save();
        let (mut tried, mut beside) = (0, 0);
        for (i, x, z) in (0..2).flat_map(|i| (0..14).flat_map(move |x| (0..14).map(move |z| (i, 22.0 + x as f32 * 0.4, -6.2 + z as f32 * 0.4)))) {
            let mut w = World::new(Level::of(Place::Well));
            assert!(w.restore(&saved));
            w.story = true;
            w.join(i);
            w.players[i].as_mut().unwrap().seat(Vec3::new(x, RADIUS, z), Vec3::X);
            (0..30).for_each(|_| w.step([Input::IDLE; 2]));
            let Some(k) = grasp(&w, i).filter(|_| w.players[i].as_ref().unwrap().ground.is_some()) else { continue };
            beside += u32::from(w.neighbor(w.players[i].as_ref().unwrap().pos).is_some());
            w.step([Input { special: true, ..Input::IDLE }; 2]);
            assert!(w.cover(k) == Some(true) && w.talk.is_none(), "{i} {x} {z}");
            tried += 1;
        }
        assert!(tried > 50 && beside > 10, "{tried} {beside}");
    }

    /// 물건 앞에 멎은 사람은 물건과 제 몸을 가리는 것 없이 함께 보고, 어느 쪽으로든 밀면 그대로 물러난다. 지나가는 사람의 화면은 그대로다.
    #[test]
    fn the_stall_faces_whoever_stops_there() {
        for n in 0..WARES.len() {
            let mut w = wake(&[0], 1, 0.0, true);
            w.party.cleared = LEAVES[..4].to_vec();
            let front = shelf(n) + inward(shelf(n)) * if n < 2 { 1.1 } else { 0.9 };
            w.players[0].as_mut().unwrap().seat(front.with_y(RADIUS), Vec3::X);
            w.step([UP; 2]);
            assert!(!w.cameras[0].counter, "{n}");
            (0..90).for_each(|_| w.step([Input::IDLE; 2]));
            let (p, pose) = (w.players[0].as_ref().unwrap().pos, w.cameras[0].pose());
            assert!(w.cameras[0].counter && pose.frames(shelf(n)) && pose.frames(p) && hidden(&w, 0).is_none(), "{n} {pose:?} {:?}", hidden(&w, 0));
            assert!((shelf(n) - pose.eye).dot(inward(shelf(n))) < 0.0, "{n} 물건의 뒤에서 본다");
            let mut far = 0f32;
            for _ in 0..70 {
                w.step([Input { stick: Vec2::NEG_Y, ..Input::IDLE }; 2]);
                let now = w.players[0].as_ref().unwrap().pos.distance(shelf(n));
                assert!(now > far - 0.05, "{n} {far} {now}");
                far = far.max(now);
            }
            assert!(far > 4.0, "{n} {far}");
            (0..5).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(!w.cameras[0].counter, "{n}");
        }
    }

    /// 산 바구니는 새 이정표의 등을 켤 때마다 함께 걷는 둘의 체력을 절반씩 채운다.
    #[test]
    fn the_basket_feeds_both_at_every_lamp() {
        for own in [false, true] {
            let mut w = wake(&[0, 1], 0, 0.0, true);
            w.party.wares.extend(own.then_some(Ware::Basket));
            w.step([Input::IDLE; 2]);
            w.heroes.iter_mut().for_each(|h| h.hp = 20.0);
            w.players[0].as_mut().unwrap().seat(CAMPS[1] + Vec3::Y * RADIUS, Vec3::X);
            (0..20).for_each(|_| w.step([Input::IDLE; 2]));
            assert!(w.level.floor_mut().camp == Some(1));
            for h in &w.heroes {
                assert!((h.hp - 20.0 - if own { h.max_hp() * 0.5 } else { 0.0 }).abs() < 0.01, "{own} {}", h.hp);
            }
        }
    }

    /// 지붕을 한 번 다녀오면 무기 하나는 사고, 다섯 층을 이기면 한 번씩 사는 것을 다 사고도 꿀빵 하나가 남는다. 등롱의 상은 가장 적게 친다.
    #[test]
    fn the_new_floors_pay_for_the_stall() {
        let lying: Vec<u32> = LEAVES.iter().map(|p| Level::of(*p).floor_mut().coins.len() as u32).collect();
        let won = crate::boss::REWARD.1;
        let once: u32 = WARES.iter().filter(|w| w.0 != Ware::Cake).map(|w| w.1).sum();
        // 지붕의 동전은 놓치는 것이 있어 넷에 셋만 친다.
        assert!(lying[0] * 3 / 4 + won > WARES[2].1 + WARES[0].1, "{lying:?}");
        assert!(lying.iter().sum::<u32>() * 3 / 4 + won * 5 > once + 10, "{lying:?} {won} {once}");
        assert!(lying.iter().sum::<u32>() + (won + 5) * 5 >= once + WARES[1].1, "{lying:?} {won} {once}");
    }

    /// 마당에 선 식구는 저마다 한 사람이다.
    #[test]
    fn the_family_stands_once_each() {
        let mut w = wake(&[0], 0, 0.0, false);
        (0..600).for_each(|_| w.step([w.bot(0), Input::IDLE]));
        let count = |who| w.folk.iter().filter(|s| s.who == who).count();
        assert!(count(Who::Seogi) == 1 && count(Who::Jangyeo) == 1 && w.folk.len() == 2);
        // 5층을 이긴 뒤 장여는 끝 층의 문 옆에 있고 반짝의 자리는 비었다. 서기는 덮개를 다 챙기면 좌판으로 돌아간다.
        let mut w = returned(&[0]);
        let place = |w: &World, who| w.folk.iter().filter(|s| s.who == who).map(|s| s.feet).collect::<Vec<_>>();
        assert!(place(&w, Who::Seogi) == [OFFERING] && place(&w, Who::Jangyeo) == [spot(WINCHMAN[1], WINCHMAN[0], LAST[0][1])]);
        assert!(w.level.floor_mut().folks.iter().all(|f| f.who != Speaker::Boss(Place::Crystal)));
        w.told.extend([WELCOMED, COVERS, TAKEN[0], TAKEN[1], WINDING]);
        (0..3).for_each(|_| w.step([Input::IDLE; 2]));
        assert!(place(&w, Who::Seogi) == [spot(STALL[0], STALL[1], 0.0)] && w.talk.is_none());
    }
}
