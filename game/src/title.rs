//! 시작 화면의 배경. 해가 막 진 골짜기에서 올려다보는, 짓다 만 성.
//!
//! 성은 우물 마당의 창밖에 선 그 모형이고, 언덕과 길과 빈 갈고리는 `assets/scans/title.py`가 짓는다. 집과 나무와 등의 자리도 거기서 `title.txt`에 적는다.

use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

use glam::{Quat, Vec2, Vec3, Vec4};
use sim::camera::Pose;

use crate::door::FLIGHT;
use crate::fx::sprite;
use crate::hall::{Lamp, Mood, Tone};
use crate::models::{Rig, hex, instance, random};
use crate::render::{EARTH, GLOW, Instance, PLAIN, SKY};
use crate::roof::{FLAME, put};
use crate::shapes::Shape::{self, *};
use crate::weather::{DUSK, Weather};

pub const PARTS: &[(Shape, &str)] = &[(TitleHill, "TitleHill"), (TitleRange, "TitleRange"), (TitleCrane, "TitleCrane"), (TitleGate, "TitleGate"), (TitleHook, "TitleHook"), (TitlePane, "TitlePane")];

const CROW: u32 = 0x0b0b0e;
const WARM: u32 = 0xffa850;

/// 언덕과 산줄기의 모형을 키운 만큼, 성이 선 마당의 높이, 팔 끝의 도르래와 불 켜진 창의 가운데(성의 모형에서 잰다). `title.py`와 같다.
const LAND: f32 = 6.2;
const AFAR: f32 = 34.0;
const TOP: f32 = 19.0;
const TIP: Vec3 = Vec3::new(8.6, 7.0, 9.3);
const PANE: Vec3 = Vec3::new(1.78, -3.75, 9.62);
/// 성을 키운 만큼과 돌린 각. 짓다 만 남탑과 본당의 옆이 함께 보인다.
const SIZE: f32 = 3.5;
const WAY: f32 = -0.42;

/// 해가 산 너머로 막 내려간 저녁. 빛은 오른쪽 뒤에서 낮게 들어 남탑의 모서리와 본당의 옆만 비춘다.
static EVENING: Weather = Weather {
    tone: Tone { low: [0.150, 0.145, 0.165], high: [0.330, 0.345, 0.430], key: [2.30, 1.15, 0.52], mist: [0.235, 0.190, 0.200], density: 0.0018, wet: 0.0 },
    sun: [0.74, 0.14, -0.62],
    // 이만큼 트이면 셰이더가 하늘에 산을 그리지 않는다.
    far: 2100.0,
    horizon: [0.62, 0.36, 0.22],
    zenith: [0.050, 0.075, 0.150],
    shade: [0.085, 0.085, 0.130],
    crest: [0.44, 0.26, 0.21],
    glow: [0.62, 0.28, 0.08],
    cover: 0.42,
    wind: 0.8,
    ..DUSK
};

/// 언덕 위에 놓인 것들: 모형, 발자리, 돈 각, 크기.
static SPOTS: LazyLock<Vec<(Shape, Vec3, f32, f32)>> = LazyLock::new(|| {
    let kinds = [VilHouse, VilHouseFar, VilBarnFar, VilCottageFar, VilStableFar, VilTreeFar, VilTreeBFar, VilDeadTree, VilSapling, VilWeeds, VilBoulder, VilCrag0, VilCrag1, VilCrag2, VilCastleCrag, VilLamp, VilStoneWall, VilStoneWallB, VilStoneHeap];
    include_str!("../assets/scans/title.txt").lines().map(|line| {
        let (name, rest) = line.split_once(' ').expect("title.txt의 줄은 이름으로 시작한다");
        let [x, y, z, turn, size] = std::array::from_fn(|n| rest.split(' ').nth(n).and_then(|v| v.parse::<f32>().ok()).expect("title.txt의 줄에는 수가 다섯이다"));
        (*kinds.iter().find(|k| format!("{k:?}") == name).expect("title.txt의 모형을 모른다"), Vec3::new(x, y, z), turn.to_radians(), size)
    }).collect()
});

/// 성의 모형에서 잰 자리.
fn on_castle(at: Vec3) -> Vec3 {
    Vec3::Y * (TOP + 13.0 * SIZE) + Quat::from_rotation_y(WAY) * at * SIZE
}

/// 움직이지 않는 전경. 한 번만 만든다.
pub fn scenery() -> Vec<Instance> {
    let mut out = vec![
        instance(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(7000.0), Vec4::ONE, SKY),
    ];
    out.extend([(TitleHill, LAND), (TitleRange, AFAR)].map(|(shape, size)| Instance { form: EARTH, ..instance(shape, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size), Vec4::ONE, PLAIN) }));
    let way = Quat::from_rotation_y(WAY);
    for shape in [CastleSouth, CastleNorth, CastleNave, TitleCrane, TitleGate] {
        put(&mut out, shape, on_castle(Vec3::ZERO), way, Vec3::splat(SIZE));
    }
    out.push(instance(TitlePane, on_castle(Vec3::ZERO), way, Vec3::splat(SIZE), (hex(0xff9c48) * 1.7).extend(1.0), GLOW));
    // 오래 비운 성의 벽을 타고 오른 담쟁이. 뿌리의 자리와, 거기서 본 쪽과, 오른 높이다. 줄기마다 비껴 오르며 가늘어진다.
    for (n, (x, z, side, high)) in [(4.0, 9.7, 0.0, 15), (3.5, 9.7, 0.0, 8), (2.9, 9.7, 0.0, 4), (-3.9, 9.7, 0.0, 12), (-3.1, 9.7, 0.0, 7), (4.4, -3.0, PI / 2.0, 6)].into_iter().enumerate() {
        let luck = |m: u32| random(n as u32 * 41 + m + 18100);
        let lean = (luck(0) - 0.5) * 0.5;
        for k in 0..high {
            let turn = way * Quat::from_rotation_y(side);
            let size = (4.4 - 2.6 * k as f32 / high as f32) * (0.75 + 0.5 * luck(k * 2 + 1));
            let at = on_castle(Vec3::new(x, -13.0, z)) + turn * Vec3::new(lean * k as f32 + (luck(k * 2 + 2) - 0.5) * 2.2, k as f32 * 1.7 - 1.0, 0.7);
            put(&mut out, VilIvy, at, turn * Quat::from_rotation_z((luck(k + 31) - 0.5) * 0.9), Vec3::new(size, size, size * 0.5));
        }
    }
    for &(shape, at, turn, size) in SPOTS.iter() {
        put(&mut out, shape, at, Quat::from_rotation_y(turn), Vec3::splat(size));
        if shape == VilLamp {
            out.push(instance(VilLampGlass, at, Quat::from_rotation_y(turn), Vec3::splat(size), (hex(0xffb060) * 2.2).extend(1.0), GLOW));
        }
    }
    out
}

/// 저녁의 하늘과 빛.
pub fn mood() -> Mood {
    let Weather { tone, sun, far, .. } = &EVENING;
    Mood { low: tone.low.into(), high: tone.high.into(), key: tone.key.into(), mist: tone.mist.into(), density: tone.density, wet: tone.wet, sun: Vec3::from(*sun), far: *far, weather: Some(&EVENING), ..Mood::OPEN }
}

/// 길가의 등과 켜진 창이 둘레를 비추는 빛.
pub fn lamps() -> Vec<Lamp> {
    let out = Quat::from_rotation_y(WAY) * Vec3::Z;
    let pane = Lamp { at: on_castle(PANE) + out * 2.5, radius: 13.0, color: hex(WARM) * 14.0, seed: 0.0 };
    SPOTS.iter().filter(|s| s.0 == VilLamp).map(|s| Lamp { at: s.1 + FLAME * s.3, radius: 15.0, color: hex(WARM) * 13.0, seed: s.1.x }).chain([pane]).collect()
}

/// 불빛과 안개와 새처럼 움직이는 것. 프레임마다 그린다.
pub fn alive(out: &mut Vec<Instance>, time: f32) {
    // 돌을 걸지 못한 갈고리가 바람에 천천히 흔들린다.
    let swing = Quat::from_rotation_z((time * 0.83).sin() * 0.045) * Quat::from_rotation_x((time * 0.61).sin() * 0.03);
    put(out, TitleHook, on_castle(TIP), Quat::from_rotation_y(WAY) * swing * Quat::from_rotation_y((time * 0.23).sin() * 0.5), Vec3::splat(SIZE));
    let mut rig = Rig::new(out, Vec3::ZERO, Quat::IDENTITY);
    for i in 0..7 {
        // 첨탑을 맴도는 까마귀
        let turn = time * 0.16 + i as f32 * 0.33 + (i % 3) as f32 * 2.1;
        let at = on_castle(Vec3::new(-2.6, 6.0, 7.6)) + Vec3::new(turn.cos() * 21.0, (i % 4) as f32 * 3.0 + (time * 0.7 + i as f32).sin(), turn.sin() * 17.0);
        bird(&mut rig, at, Quat::from_rotation_y(-turn), (time * 6.0 + i as f32 * 1.3).sin() * 0.6, 0.62);
    }
    for (i, &(_, at, _, size)) in SPOTS.iter().filter(|s| s.0 == VilLamp).enumerate() {
        let beat = 0.9 + 0.1 * (time * 2.3 + i as f32 * 2.4).sin();
        sprite(out, at + FLAME * size, 3.4, (hex(WARM), 0.55 * beat), (0, 0.0, 0.0));
    }
    let front = Quat::from_rotation_y(WAY) * Vec3::Z;
    sprite(out, on_castle(PANE) + front, 15.0, (hex(WARM), 0.34 * (0.95 + 0.05 * (time * 1.7).sin())), (0, 0.0, 0.0));
    // 골짜기에 고여 천천히 흐르는 저녁 안개
    for i in 0..26 {
        let r = |n: u32| random(i * 7 + n + 3000);
        let part = (r(0) + time * (0.003 + r(1) * 0.003)).fract();
        let z = 20.0 - 90.0 * r(3);
        let at = Vec3::new((part - 0.5) * 300.0, 6.0 + r(2) * 10.0, z);
        sprite(out, at, 34.0 + r(4) * 30.0, (Vec3::new(0.30, 0.235, 0.235), 0.20 * (part * PI).sin()), (11, r(5) * TAU, 0.12));
    }
}

/// 날개를 펼친 새의 검은 그림자. `flap`은 날개를 든 정도다.
fn bird(rig: &mut Rig, at: Vec3, turn: Quat, flap: f32, size: f32) {
    rig.material = PLAIN;
    rig.turned(Ball, at, turn, Vec3::new(0.42, 0.36, 1.3) * size, hex(CROW));
    rig.turned(Box, at + turn * Vec3::Z * 0.8 * size, turn, Vec3::new(0.5, 0.06, 0.6) * size, hex(CROW));
    for side in [-1.0, 1.0] {
        // 팔꿈치에서 한 번 꺾인다.
        let inner = turn * Quat::from_rotation_z(side * (flap + 0.15));
        let outer = turn * Quat::from_rotation_z(side * (flap * 0.4 - 0.25)) * Quat::from_rotation_y(side * -0.35);
        let elbow = at + inner * Vec3::X * side * 1.1 * size;
        rig.turned(Box, at + inner * Vec3::X * side * 0.55 * size, inner, Vec3::new(1.15, 0.07, 0.75) * size, hex(CROW));
        rig.turned(Box, elbow + outer * Vec3::X * side * 0.6 * size, outer, Vec3::new(1.3, 0.05, 0.5) * size, hex(CROW));
    }
}

/// 1280×720에서 메뉴가 차지하는 왼쪽의 너비.
pub const COLUMN: f32 = 430.0;

/// 메뉴를 성 옆에 둘 만큼 넓은 창인지. 좁으면 성을 가운데 두고 위아래에 글을 쓴다.
pub fn beside(size: Vec2) -> bool {
    size.x >= size.y * 1.3
}

/// 시작 화면의 글과 틀에 곱할 값.
pub fn fit(size: Vec2) -> f32 {
    let base = if beside(size) { Vec2::new(1280.0, 720.0) } else { Vec2::new(560.0, 900.0) };
    (size / base).min_element()
}

/// 눈과 바라보는 곳. 마을 어귀에서 올려다보아 길이 눈앞에서 성문까지 이어진다.
pub fn view(time: f32, size: Vec2) -> Pose {
    let sway = Quat::from_rotation_y((time * 0.09).sin() * 0.02);
    let far = if beside(size) { 182.0 * (1.5 * size.y / size.x).max(1.0) } else { 232.0 };
    let eye = sway * Vec3::new(-2.0, 40.0 + (time * 0.15).sin() * 0.6, far);
    let castle = Vec3::Y * if beside(size) { 44.0 } else { 25.0 };
    // 메뉴가 없는 쪽의 한가운데에 성이 오도록 고개를 왼쪽으로 돌린다.
    let aside = if beside(size) { COLUMN * fit(size) / size.x * 0.86 } else { 0.0 };
    let turn = (aside * crate::render::half(sim::camera::LENS) * size.x / size.y).atan();
    Pose::new(eye, eye + Quat::from_rotation_y(turn) * (castle - eye))
}

/// 시작을 누르고 `now`틱이 지났을 때의 화면. 성문을 향해 점점 빠르게 날아든다.
pub fn dive(from: Pose, now: f32) -> Pose {
    let part = (now / FLIGHT as f32).min(1.0);
    let gate = on_castle(Vec3::new(0.0, -11.2, 11.0));
    let near = gate + Quat::from_rotation_y(WAY) * Vec3::new(0.0, 1.0, 13.0);
    // 옆으로 치우쳤던 눈길을 먼저 문에 맞추고 나아간다.
    let look = from.target.lerp(gate, sim::camera::smooth((part * 1.5).min(1.0)));
    Pose { target: look, ..Pose::new(from.eye.lerp(near, part.powf(1.8)) + Vec3::Y * 9.0 * (part * PI).sin(), look) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::view_proj;

    /// 떠다니는 동안 성과 거중기와 켜진 창이 화면과 글자에 잘리지 않고, 눈이 무엇에도 파묻히지 않는다.
    #[test]
    fn the_whole_castle_stays_in_view() {
        let still = scenery();
        // 첨탑의 끝, 팔의 끝과 흔들리는 갈고리, 본당의 뒤, 성문, 켜진 창
        let edges = [Vec3::new(-2.6, 13.7, 7.6), TIP + Vec3::X * 0.5, TIP - Vec3::Y * 4.9, Vec3::new(5.98, -13.0, -12.67), Vec3::new(-5.98, -13.0, 9.3), Vec3::new(0.0, -13.0, 12.0), PANE].map(on_castle);
        for time in (0..240).map(|t| t as f32) {
            let mut all = still.clone();
            alive(&mut all, time);
            assert!(all.len() < 900, "{}", all.len());
            let around: Vec<_> = all.iter().filter(|i| i.material != SKY && ![TitleHill, TitleRange].map(|s| s as u32).contains(&i.shape)).map(|i| {
                let size = (0..3).map(|n| i.model.col(n).truncate().length()).fold(0.0, f32::max);
                (i.model.w_axis.truncate(), size, i.shape)
            }).collect();
            for size in [Vec2::new(700.0, 900.0), Vec2::new(1024.0, 768.0), Vec2::new(1280.0, 720.0), Vec2::new(2100.0, 700.0), Vec2::new(2100.0, 900.0)] {
                let pose = view(time, size);
                for (at, size, shape) in &around {
                    assert!(pose.eye.distance(*at) > size + 1.0, "{time}초에 {shape}번 도형");
                }
                // 넓은 창에서는 메뉴의 오른쪽, 좁은 창에서는 제목과 메뉴의 사이다.
                let menu = COLUMN * fit(size) / size.x * 2.0 - 1.0;
                let (left, low, high) = if beside(size) { (menu, -0.98, 0.98) } else { (-0.98, -0.42, 0.62) };
                // 좁은 창에서도 성문 앞의 마지막 굽이가 메뉴 위로 보인다.
                for edge in edges.into_iter().chain([Vec3::new(11.0, 17.8, 52.0)]) {
                    let at = view_proj(pose, size).project_point3(edge);
                    assert!((left..0.98).contains(&at.x) && (low..high).contains(&at.y), "{time}초 {size} {edge} -> {at}");
                }
            }
        }
    }
}
