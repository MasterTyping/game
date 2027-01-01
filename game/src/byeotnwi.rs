//! 싸우는 볕뉘의 몸과, 혼자 드는 네 사람의 연장과, 그것이 일으키는 일의 그림. 때와 자리는 `sim::steeple::duel`이 정하고, 자세는 `assets/folk/byeotnwi-*.txt`에 있다.
//! 부채는 왼 허리에, 유리는 오른 허리에, 망치와 곱자는 등에 지고 있다가 쓸 때 왼손에 쥔다. 쥔 것의 자리는 빈다.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

use glam::{Mat3, Mat4, Quat, Vec3};
use sim::arena::Stage as Ground;
use sim::boss::{Boss, Hazard, HazardKind, Prop, PropKind, RING_WIDTH};
use sim::castle::{Floor, Place};
use sim::folk::Who;
use sim::World;
use sim::steeple::duel::{BACK, act, hung};
use sim::steeple::{AXIS, STAGE};
use sim::throne::spire::COURT;

use crate::devices::cord;
use crate::folk::{kit, read, walk};
use crate::fx::{self, Bulk, DANGER, Style};
use crate::glass::{beam, facing, glass, pane};
use crate::models::{hex, instance, random};
use crate::puppet::{Hands, Look, Moves, Pose, Stage};
use crate::render::{DRY, Instance, PLAIN};
use crate::roof::put;
use crate::shapes::Shape::{self, *};
use crate::sound::{BELL, IRON, Note, TAIKO, WIND, WOOD};
use crate::steeple::{Sound, WHITE};

const BODY: [Shape; 5] = [ByeotnwiHead, Byeotnwi, ByeotnwiGear, ByeotnwiStaff, ByeotnwiRing];
/// 모형의 원점은 발바닥에서 1.8 위인데 규칙은 1.7 위에 둔다.
const SINK: f32 = 0.1;
/// 기본 자세의 자리들: 자에 매단 등의 불꽃과 고리, 왼 주먹의 속, 지팡이를 쥔 손.
const WICK: Vec3 = Vec3::new(1.237, 1.505, -0.502);
const HOOK: Vec3 = Vec3::new(1.232, 1.75, -0.502);
const FIST: Vec3 = Vec3::new(-1.0, 0.40, 0.0);
pub const GRIP: Vec3 = Vec3::new(0.82, 0.93, -0.26);
/// 거중기 둘: 탑의 축에서 잰 밑동, 기둥 꼭대기의 높이, 팔의 길이. 팔은 길이가 같아 가까운 데를 가리킬수록 높이 선다.
const CRANES: [(Vec3, f32, f32); 2] = [(Vec3::new(-34.0, -30.0, -34.0), 33.0, 56.0), (Vec3::new(38.0, -30.0, 40.0), 28.0, 45.0)];

/// 먼지와 회와 먹과 새벽빛.
const DUST: u32 = 0xb8a68a;
const LIME: u32 = 0xe4dccb;
const INK: u32 = 0x14110f;
const DAWN: u32 = 0xffd9a0;

const STANCES: [(&str, &str); 8] = [
    ("call", include_str!("../assets/folk/byeotnwi-call.txt")),
    ("cover", include_str!("../assets/folk/byeotnwi-cover.txt")),
    ("drop", include_str!("../assets/folk/byeotnwi-drop.txt")),
    ("hang", include_str!("../assets/folk/byeotnwi-hang.txt")),
    ("kneel", include_str!("../assets/folk/byeotnwi-kneel.txt")),
    ("raise", include_str!("../assets/folk/byeotnwi-raise.txt")),
    ("snap", include_str!("../assets/folk/byeotnwi-snap.txt")),
    ("sweep", include_str!("../assets/folk/byeotnwi-sweep.txt")),
];

fn stance(name: &str) -> &'static Pose {
    static ALL: LazyLock<Vec<Pose>> = LazyLock::new(|| STANCES.iter().map(|(_, text)| read(&kit(Who::Byeotnwi).bones, text, |joint, by| Some((joint.to_owned(), by)))).collect());
    &ALL[STANCES.iter().position(|s| s.0 == name).unwrap_or_else(|| panic!("볕뉘에게 {name} 자세가 없다"))]
}

/// `phase`에 거중기 `n`의 팔 끝이 서는 데. 벽에 내민 단에서는 지붕에 줄이 걸리지 않게 바깥쪽에 선다.
fn berth(n: usize, phase: u32) -> Vec3 {
    match (n, phase) {
        (0, 3) => Vec3::X * -27.0,
        (0, 4) => Vec3::Z * -30.0,
        (0, _) => Vec3::ZERO,
        (_, ..3) => COURT,
        _ => Vec3::X * 27.0,
    }
}

/// 거중기 `n`의 팔 끝. 자리를 옮기는 동안 다음 자리로 돈다.
fn tip(b: &Boss, n: usize) -> Vec3 {
    let (foot, top, long) = CRANES[n];
    let turned = if b.act == act::CHANGE { soft(b.ticks as f32 / 90.0) } else { 1.0 };
    let over = berth(n, b.phase.saturating_sub(1)).lerp(berth(n, b.phase), turned);
    let far = (over - foot).with_y(0.0).length();
    AXIS[STAGE] + over.with_y(top + (long * long - far * far).max(0.0).sqrt())
}

/// 볕뉘가 타는 줄이 내려오는 데.
fn pulley(b: &Boss) -> Vec3 {
    tip(b, usize::from(matches!(b.phase, 0..3 | 5)))
}

/// 꺼낸 연장의 수. 그만큼 곡에 악기가 얹힌다.
pub fn tools(world: &World) -> usize {
    let phase = world.level.floor.as_ref().and_then(Floor::fighting).filter(|b| b.kind == Place::Steeple).map(|b| b.phase);
    phase.map_or(0, |phase| 1 + [3, 6, 7].iter().filter(|&&n| phase >= n).count())
}

/// 등이 바닥에 구르는 동안인지.
pub fn hush(world: &World) -> bool {
    let b = world.level.floor.as_ref().and_then(|f| f.boss.as_ref()).filter(|b| b.kind == Place::Steeple);
    b.is_some_and(|b| b.chain.is_some() || b.hp <= 0.0 && b.ticks <= BACK && world.talk.is_some())
}

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

// --- 몸짓 -------------------------------------------------------------------------

/// 네 사람의 연장.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Tool {
    /// 너새의 부채.
    Fan,
    /// 당목의 망치.
    Maul,
    /// 반짝의 유리.
    Glass,
    /// 그렝이의 곱자.
    Square,
}
const TOOLS: [Tool; 4] = [Tool::Fan, Tool::Maul, Tool::Glass, Tool::Square];

/// 내리찍은 망치가 바닥에 박혀 비틀거리는 중인지. 그때만 보인 자리에 서 있다.
fn stuck(b: &Boss) -> bool {
    b.dazed > 0 && b.chain.is_none() && (b.pos - b.mark).with_y(0.0).length() < 0.2
}

/// 지금 왼손에 쥔 것.
fn held(b: &Boss) -> Option<Tool> {
    match b.act {
        _ if b.hp <= 0.0 || !b.awake => None,
        _ if b.dazed > 0 => stuck(b).then_some(Tool::Maul),
        act::FAN | act::WHIRL => Some(Tool::Fan),
        act::ROPE if b.ticks % act::FLIT > act::SWAP + 4 => Some(Tool::Fan),
        act::MAUL | act::TOLL => Some(Tool::Maul),
        act::GLINT | act::PANE => Some(Tool::Glass),
        act::LINES | act::SILL => Some(Tool::Square),
        _ => None,
    }
}

/// 되풀이하는 몸짓이 닿는 첫 틱과 사이와 횟수.
fn beats(b: &Boss) -> Option<[u32; 3]> {
    Some(match b.act {
        act::FAN => [act::CUT_AT, act::CUT, b.level],
        act::WHIRL => [26, 1, 1],
        act::ROPE => [act::SLASH, act::FLIT, b.level],
        act::MAUL => [act::BLOW_AT, act::BLOW, b.level],
        act::LINES => [41, 80 - 6 * b.level, b.level + 1],
        act::TOLL => [41, 100 - 8 * b.level, b.level + 1],
        _ => return None,
    })
}

/// 치켜든 정도와 내리친 정도(0~1).
fn stroke(b: &Boss) -> [f32; 2] {
    let Some([first, every, count]) = beats(b).filter(|_| b.dazed == 0) else { return [0.0; 2] };
    let since = |n: u32| b.ticks as f32 - (first + n * every) as f32;
    (0..count).map(since).find(|s| (-34.0..22.0).contains(s)).map_or([0.0; 2], |s| {
        let back = 1.0 - soft((s - 8.0) / 14.0);
        [soft((s + 34.0) / 22.0) * back, ((s + 6.0) / 6.0).clamp(0.0, 1.0).powi(2) * back]
    })
}

/// 몸은 그대로 두고 왼팔만 `arm`을 따른다.
fn lend(h: &Hands, body: &Pose, arm: &Pose) -> Pose {
    const PARTS: [&str; 9] = ["ClavL", "ArmL", "ElbowL", "ForeL", "HandL", "FingL", "CurlL", "ThumbL", "SleeveL"];
    body.mix_by(arm, |i| f32::from(u8::from(PARTS.iter().any(|p| h.bones.names[i].starts_with(p)))))
}

pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    let rest = h.bones.rest();
    let speed = m.go.with_y(0.0).length();
    let gait = match &kit(Who::Byeotnwi).gait {
        Some(gait) if hung(b) < 0.05 => rest.mix(&walk(kit(Who::Byeotnwi), gait, m.far), soft(speed / 1.4)),
        _ => rest.clone(),
    };
    let [up, hit] = stroke(b);
    let up_in = soft(b.ticks as f32 / 22.0);
    let sway = (m.clock * 2.2).sin();
    h.pose = match b.act {
        // 등을 놓치고, 스스로 무릎을 꿇고, 돌아온 등에 제 손으로 덮개를 씌운다.
        _ if b.hp <= 0.0 => stance("drop").mix(stance("kneel"), soft((m.down - 1.0) / 1.1)).mix(stance("cover"), soft(covering(b) / 0.5)),
        _ if m.talk || !b.awake => rest,
        _ if b.chain.is_some() => stance("drop").mix(&rest, soft((26.0 - b.dazed as f32) / 26.0)),
        _ if stuck(b) => {
            // 박힌 망치를 잡아당긴다.
            let pull = 0.16 + 0.16 * (b.dazed as f32 * 0.42).sin();
            stance("drop").mix(stance("raise"), pull).mix(&rest, soft((16.0 - b.dazed as f32) / 16.0))
        }
        _ if b.dazed > 0 => stance("kneel").mix(&rest, soft((26.0 - b.dazed as f32) / 26.0)),
        act::MAUL => gait.mix(stance("hang"), up).mix(stance("drop"), hit),
        act::FAN | act::TOLL => gait.mix(&lend(h, stance("raise"), stance("hang")), up).mix(&lend(h, stance("sweep"), stance("drop")), hit),
        act::ROPE if b.ticks % act::FLIT > act::SWAP => gait.mix(&lend(h, stance("raise"), stance("hang")), up).mix(&lend(h, stance("sweep"), stance("drop")), hit),
        act::WHIRL => gait.mix(&lend(h, stance("raise"), stance("hang")), up_in).mix(stance("sweep"), 0.5 * hit),
        // 먹줄을 집어 올렸다가 놓는다.
        act::LINES => gait.mix(stance("snap"), up_in.min(soft((41 + (80 - 6 * b.level) * b.level + 24).saturating_sub(b.ticks) as f32 / 20.0))).mix(&lend(h, stance("snap"), stance("raise")), 0.22 * up * (1.0 - hit)),
        act::SILL => gait.mix(stance("snap"), up_in.min(soft((40 * b.level + 20).saturating_sub(b.ticks) as f32 / 18.0))),
        act::GLINT | act::PANE | act::PAIR => gait.mix(stance("call"), up_in),
        act::CHAIN => gait.mix(&lend(h, stance("raise"), stance("drop")), up_in),
        _ => gait,
    };
    // 매달린 만큼 줄을 잡는다. 망치를 든 동안에는 등의 띠가 걸려 두 팔이 빈다.
    if (b.hp <= 0.0 || b.act != act::MAUL && b.dazed == 0) && hung(b) > 0.0 {
        h.pose = h.pose.mix(stance("hang"), soft(hung(b) / 0.9));
    }
    if b.dazed == 0 && hung(b) > 0.0 {
        // 줄이 비스듬하면 몸도 그 줄을 따라 기운다.
        let way = Quat::from_rotation_y(-m.yaw) * (pulley(b) - b.pos);
        let lean = |x: f32| x.atan2(way.y.max(1.0)).to_degrees().clamp(-24.0, 24.0) * soft(hung(b) / 0.9);
        h.turn("Hips", lean(way.z), 0.0, -lean(way.x));
    }
    if held(b).is_some() || b.act == act::CHAIN {
        h.pose = h.pose.mix_by(stance("hang"), |i| f32::from(u8::from(["FingL", "CurlL", "ThumbL"].contains(&h.bones.names[i].as_str()))));
    }
    if b.dazed == 0 && b.hp > 0.0 {
        match b.act {
            act::WHIRL | act::CHAIN => h.turn("Chest", 1.5 * sway, 4.0 * (b.ticks as f32 * 0.16).sin(), 0.0),
            act::PAIR => h.turn("Chest", 1.2 * sway, 0.0, 0.0),
            _ if hung(b) > 0.3 => h.turn("Hips", 7.0 * (b.ticks as f32 * 0.07).sin(), 0.0, 4.0 * sway),
            _ => {}
        }
    }
    let breath = (m.clock * 1.5).sin();
    h.turn("Chest", breath * 0.5, 0.0, 0.0);
    h.shift("Hips", 0.0, SINK, 0.0);
    h.pose.dials[0] = m.down;
}

// --- 연장 -------------------------------------------------------------------------

/// `shape`의 점 `grip`을 `at`에 놓는다.
fn fixed(out: &mut Vec<Instance>, shape: Shape, (at, rot): (Vec3, Quat), size: f32, grip: Vec3) {
    put(out, shape, at - rot * grip * size, rot, Vec3::splat(size));
}

/// 아래(-y)가 `down`을, 오른쪽(x)이 되도록 `side`를 보는 방향.
fn hanging(down: Vec3, side: Vec3) -> Quat {
    let y = -down.normalize_or(Vec3::NEG_Y);
    let x = (side - y * side.dot(y)).normalize_or(y.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}

/// 너새의 부채. 낡은 돛천 일곱 폭을 살에 댔다. 손잡이가 `at`이고 `rot`의 위쪽으로 `open`만큼 펴진다.
fn fan(out: &mut Vec<Instance>, (at, rot): (Vec3, Quat), open: f32) {
    for n in 0..7 {
        let turn = rot * Quat::from_rotation_z((n as f32 - 3.0) * (0.035 + 0.235 * open)) * Quat::from_rotation_y(0.25 - 0.5 * (n % 2) as f32);
        beam(out, at, at + turn * Vec3::Y * 1.45, 0.09);
        // 뒤집어 대어 볕을 등지므로 천을 밝게 물들인다.
        out.push(instance(FlyGreat, at + turn * Vec3::new(0.0, 0.42, 0.012 * n as f32), turn * Quat::from_rotation_x(PI), Vec3::new(0.030 + 0.046 * open, 0.205, 0.10), Vec3::new(3.0, 2.7, 2.3).extend(1.0), PLAIN));
    }
    beam(out, at - rot * Vec3::Y * 0.22, at + rot * Vec3::Y * 0.12, 0.28);
}

/// 반짝의 유리. 납테를 두른 둥근 은유리에 짧은 자루가 있다.
fn mirror(out: &mut Vec<Instance>, (at, rot): (Vec3, Quat), size: f32, lit: f32) {
    put(out, GlaMirror, at, rot, Vec3::splat(size));
    glass(out, GlaSilver, at, rot, Vec3::splat(size), 0.35 + 0.65 * lit, 1.0);
}

/// 연장 하나. `grip`은 손이나 몸에 걸린 자리, `down`은 끝이 향하는 쪽, `side`는 옆이다. 등에 진 것은 쥔 것보다 조금 작게 접힌다.
fn tool(out: &mut Vec<Instance>, kind: Tool, grip: Vec3, (down, side): (Vec3, Vec3), open: f32) {
    let rot = hanging(down, side);
    match kind {
        Tool::Fan => fan(out, (grip, rot * Quat::from_rotation_x(PI)), open),
        Tool::Maul => fixed(out, DangmokHammer, (grip, rot), 0.86, Vec3::new(1.20, 0.85, -0.55)),
        Tool::Square => fixed(out, GrengSquare, (grip, rot), 0.66, Vec3::new(1.23, 0.9, -0.5)),
        Tool::Glass => {
            beam(out, grip - rot * Vec3::NEG_Y * 0.14, grip + rot * Vec3::NEG_Y * 0.3, 0.16);
            mirror(out, (grip + rot * Vec3::NEG_Y * 0.55, rot), 0.8, open);
        }
    }
}

/// 몸에 지닌 자리: 뼈, 기본 자세의 점, 끝이 향하는 쪽, 옆.
fn pocket(kind: Tool) -> (&'static str, Vec3, [Vec3; 2]) {
    let v = Vec3::new;
    match kind {
        Tool::Fan => ("Hips", v(-0.50, 0.40, 0.10), [v(-0.28, -1.0, 0.42), Vec3::Z]),
        Tool::Glass => ("Hips", v(0.44, 0.34, 0.30), [v(0.30, -1.0, 0.30), v(0.5, 0.0, -1.0)]),
        Tool::Maul => ("Ring", v(-0.62, 1.95, 0.86), [v(0.62, -1.0, 0.05), v(1.0, 0.6, 0.0)]),
        Tool::Square => ("Ring", v(0.62, 1.95, 0.96), [v(-0.62, -1.0, 0.05), v(-1.0, 0.6, 0.0)]),
    }
}

/// 쥔 연장의 끝이 향하는 쪽. 몸을 기준으로 하고 앞이 -z다.
fn aim(b: &Boss, kind: Tool) -> [Vec3; 2] {
    let v = Vec3::new;
    let [up, hit] = if stuck(b) { [1.0, 1.0] } else { stroke(b) };
    let swing = |low: Vec3, high: Vec3, end: Vec3| low.lerp(high, up).lerp(end, hit).normalize_or(Vec3::NEG_Y);
    match kind {
        Tool::Maul => [swing(v(-0.3, -1.0, -0.5), v(-0.15, 0.55, 0.85), v(0.05, -1.0, -0.42)), Vec3::NEG_Z],
        Tool::Fan if b.act == act::WHIRL => {
            let turn = b.ticks as f32 * 0.32;
            [v(0.55 * turn.sin(), 1.0, 0.55 * turn.cos()), v(turn.cos(), 0.0, -turn.sin())]
        }
        Tool::Fan => [swing(v(-0.6, 0.5, -0.5), v(-0.35, 1.0, 0.35), v(0.1, -0.25, -1.0)), v(1.0, 0.3, 0.0)],
        Tool::Glass => [v(-0.10, 1.0, -0.05), Vec3::X],
        Tool::Square => [v(0.25, -0.35, -1.0), Vec3::X],
    }
}

/// 이긴 뒤 덮개를 씌우기 시작한 뒤의 초. 그 앞이면 0이다.
fn covering(b: &Boss) -> f32 {
    b.ticks.saturating_sub(BACK) as f32 / 60.0
}

/// 손에서 떨어진 등이 `s`초에 있는 자리와 구른 각. 몸을 기준으로 하고, 바닥에서는 반지름만큼 떠 있다.
fn rolled(s: f32) -> (Vec3, f32) {
    let (hook, low) = (Vec3::new(1.33, 0.45, -1.50), -1.68 + 0.12);
    let fall = (s / 0.42).min(1.0);
    let bounce = if s < 0.42 { 0.0 } else { 0.26 * (1.0 - (s - 0.42) / 0.5).max(0.0) * ((s - 0.42) * 11.0).sin().abs() };
    // 바닥에서는 조금 비탈진 데를 따라 반원을 그리며 느려진다.
    let run = 1.0 - (-(s - 0.3).max(0.0) * 1.1).exp();
    let turn = Quat::from_rotation_y(1.25 * run);
    (Vec3::new(0.0, hook.y + (low - hook.y) * fall * fall + bounce, 0.0) + turn * hook.with_y(0.0) * (1.0 + 0.75 * run), run * 15.0)
}

/// 볕뉘의 등. `at`은 불꽃의 자리다.
fn lamp(out: &mut Vec<Instance>, at: Vec3, rot: Quat) {
    fixed(out, ByeotnwiLamp, (at, rot), 1.0, WICK);
    fx::flame(out, at - Vec3::Y * 0.06, 0.16, 1.0, 71);
}

/// 처진 줄. 가운데가 `sag`만큼 늘어지고 `low`보다 낮아지지 않는다.
fn slack(out: &mut Vec<Instance>, from: Vec3, to: Vec3, (sag, low): (f32, f32)) {
    let on = |k: u32| {
        let p = from.lerp(to, k as f32 / 10.0) - Vec3::Y * sag * (k as f32 / 10.0 * PI).sin();
        p.with_y(p.y.max(low))
    };
    (0..10).for_each(|k| cord(out, CordRope, on(k), on(k + 1), 0.45));
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look) {
    if b.flash > 21 {
        look.body(s, &BODY, true, Vec3::ONE);
    } else {
        look.coat(s, &BODY, Vec3::ONE, (PLAIN, DRY));
    }
    let turn = look.model.to_scale_rotation_translation().1;
    let fist = look.spot("CurlL", FIST);
    let hand = held(b);
    for kind in TOOLS.into_iter().filter(|&k| hand != Some(k)) {
        let (bone, at, ways) = pocket(kind);
        let frame: Mat4 = look.frame(bone);
        tool(s.out, kind, frame.transform_point3(at), (frame.transform_vector3(ways[0]), frame.transform_vector3(ways[1])), 0.0);
    }
    if let Some(kind) = hand {
        let [down, side] = aim(b, kind);
        tool(s.out, kind, fist, (turn * down, turn * side), 1.0);
    }
    // 매달린 줄. 손으로 탈 때는 줄 끝의 막대를 쥐고, 망치를 들 때는 등의 띠에 걸린다.
    if b.dazed == 0 && hung(b) > 0.02 {
        let (end, tip) = (if b.act == act::MAUL { look.spot("Ring", Vec3::new(0.0, 1.02, 0.52)) } else { fist }, pulley(b));
        if b.act != act::MAUL {
            let bar = look.frame("HandL").transform_vector3(Vec3::new(0.25, 0.1, 1.0)).normalize_or(Vec3::X) * 0.34;
            beam(s.out, end - bar, end + bar, 0.20);
            for side in [bar, -bar] {
                cord(s.out, CordRope, end + side * 0.85, end + Vec3::Y * 0.75, 0.5);
            }
            cord(s.out, CordRope, end + Vec3::Y * 0.75, tip, 1.0);
        } else {
            cord(s.out, CordRope, end, tip, 1.0);
        }
    }
    if b.hp > 0.0 && b.dazed == 0 && b.act == act::CHAIN {
        // 말뚝 머리의 고리를 줄로 잡아 돌린다.
        cord(s.out, CordRope, fist, b.mark + Vec3::Y * 0.35, 0.8);
    }
    let hook = look.spot("Lamp", HOOK);
    let swung = || look.frame("Lamp").to_scale_rotation_translation().1;
    let down = look.dials[0];
    let loose = if b.hp <= 0.0 { b.ticks < BACK } else { b.chain.is_some() };
    if !loose {
        let hid = if b.hp <= 0.0 { soft((covering(b) - 0.5) / 1.1) } else { 0.0 };
        let wick = look.spot("Lamp", WICK);
        lamp(s.out, wick, swung());
        fx::sprite(s.out, wick, 2.4 - 1.3 * hid, (hex(WHITE), 0.7 - 0.38 * hid), (0, 0.0, 0.0));
        if b.hp <= 0.0 && covering(b) > 0.1 {
            // 왼손에 쥔 천 덮개가 등 위에서 내려앉는다. 덮여도 올의 틈으로 빛이 샌다.
            let at = (fist - Vec3::Y * 0.10).lerp(wick + Vec3::Y * 0.02, hid);
            hood(s.out, at, hid);
        }
        return;
    }
    let since = if b.hp <= 0.0 { down } else { (240 - b.dazed.min(240)) as f32 / 60.0 };
    let (spot, angle) = rolled(since);
    let ground = look.model.transform_point3(spot);
    // 이긴 사람이 줄을 던져 걸면, 그 줄과 손의 줄에 끌려 바닥을 미끄러져 와 고리에 도로 걸린다.
    let part = if b.hp <= 0.0 { b.ticks as f32 / BACK as f32 } else { 0.0 };
    let back = soft((part - 0.25) / 0.75);
    let home = hook - Vec3::Y * 0.25;
    let at = ground.lerp(home, back) - Vec3::Y * 0.7 * (PI * back).sin().max(0.0) * (home.y - ground.y).max(0.0) * 0.5;
    let lying = turn * Quat::from_rotation_y(angle * 0.12) * Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(angle);
    let fall = soft(since / 0.4);
    lamp(s.out, at, swung().slerp(lying, fall * (1.0 - back)));
    // 등은 꺼지지 않는다. 낮게 누운 동안에는 둥근 빛 대신 마루를 비춘다.
    let low = look.model.transform_point3(Vec3::Y * -1.78).y;
    let high = ((at.y - low) / 1.3).clamp(0.0, 1.0);
    fx::sprite(s.out, at + Vec3::Y * 0.12, 0.6 + 1.8 * high, (hex(WHITE), 0.8), (0, 0.0, 0.0));
    fx::floor(s.out, at.with_y(low + 0.03), 4.4, (hex(WHITE), 0.75 * (1.0 - high)), (0, 0.0));
    // 등의 줄은 지팡이를 쥔 손에서 풀려 나간다.
    slack(s.out, look.spot("Staff", GRIP), at + Vec3::Y * 0.1, (0.9 * (1.0 - back) * fall, low + 0.03));
    let thrown = (part.min(1.0 - part) * 4.0).clamp(0.0, 1.0);
    if thrown > 0.0 {
        slack(s.out, b.mark, b.mark.lerp(at + Vec3::Y * 0.1, thrown), (1.1 - 0.6 * back, low + 0.03));
    }
}

/// 손으로 씌우는 천 덮개. 올이 성겨 덮은 뒤에도 빛이 밑자락과 천에 밴다.
fn hood(out: &mut Vec<Instance>, at: Vec3, hid: f32) {
    let cloth = Vec3::new(1.0, 0.74, 0.50) * (4.0 + 1.5 * hid);
    out.push(instance(WellHood, at, Quat::IDENTITY, Vec3::splat(0.46), cloth.extend(1.0), PLAIN));
    fx::sprite(out, at - Vec3::Y * 0.2, 0.5, (hex(WHITE), 0.35 * hid), (0, 0.0, 0.0));
}

// --- 닥칠 일과 공격 ---------------------------------------------------------------

/// 바닥에 그은 회. 때가 가까울수록(`near`) 붉어진다.
fn chalk(out: &mut Vec<Instance>, from: Vec3, to: Vec3, wide: f32, near: f32) {
    let way = to - from;
    let color = (hex(LIME) * 0.7).lerp(hex(DANGER) * 1.3, near * near);
    out.push(instance(Box, from.midpoint(to) + Vec3::Y * 0.07, Quat::from_rotation_arc(Vec3::Z, way.normalize_or(Vec3::Z)), Vec3::new(wide, 0.012, way.length().max(0.01)), color.extend(1.0), crate::render::GLOW));
}

/// 떨어질 자리. 안쪽 동그라미가 바깥에 닿을 때 떨어진다.
fn compass(out: &mut Vec<Instance>, spot: Vec3, wide: f32, near: f32) {
    let on = |i: u32, n: u32, r: f32| spot + Quat::from_rotation_y(i as f32 * TAU / n as f32) * Vec3::X * r;
    for (n, r, thick) in [((wide * 14.0).clamp(12.0, 28.0) as u32, wide, 0.10), ((wide * 9.0).clamp(8.0, 20.0) as u32, wide * near, 0.07)] {
        (0..n).for_each(|i| chalk(out, on(i, n, r), on(i + 1, n, r), thick, near));
    }
}

/// 위험이 지날 띠. 두 금의 사이가 맞는 폭이다.
fn strip(out: &mut Vec<Instance>, foot: Vec3, way: Vec3, half: f32, near: f32) {
    let side = way.cross(Vec3::Y).normalize_or(Vec3::X) * half;
    for s in [side, -side] {
        chalk(out, foot + s, foot + s + way, 0.09, near);
    }
}

/// 땅에서 `from`을 지나 `way` 쪽으로 이어진 데의 두 끝.
fn chord(ground: &Ground, from: Vec3, way: Vec3) -> Option<[Vec3; 2]> {
    let on: Vec<f32> = (-110..=110).map(|n| n as f32 / 2.0).filter(|&n| ground.holds(from + way * n, 0.1)).collect();
    Some([from + way * *on.first()?, from + way * *on.last()?])
}

/// 하늘에 선 거중기, 지붕의 유리 받침, 몸이 벌이는 일의 예고, 바람개비와 유리에서 지팡이(`staff`)로 이어진 줄.
pub fn omen(out: &mut Vec<Instance>, b: &Boss, floor: &Floor, at: Vec3, staff: Vec3) {
    (0..CRANES.len()).for_each(|n| crane(out, n, tip(b, n)));
    let low = floor.stage.ground();
    let acts = || b.over.iter().map(|o| (o.act, o.level, o.ticks)).chain((b.dazed == 0).then_some((b.act, b.level, b.ticks)));
    if b.phase >= 6 && b.act != act::CHANGE {
        // 네 귀퉁이에 세워 둔 유리. 되쏠 때만 해를 마주 본다.
        let lit = acts().filter(|a| a.0 == act::GLINT).map(|a| a.1 as usize + 1).max().unwrap_or(0);
        for (n, spot) in sim::throne::mirrors(&floor.stage, 3).enumerate() {
            let inward = (floor.stage.field(b.phase).map_or(spot, |f| f.mid) - spot).with_y(0.0).normalize_or(Vec3::Z);
            let (spot, rot) = (spot.with_y(low + 1.25), facing(inward));
            put(out, GlaStand, spot, rot, Vec3::ONE);
            let on = if n < lit && b.hp > 0.0 { 1.0 } else { 0.0 };
            mirror(out, (spot, rot * Quat::from_rotation_x(0.9 * (1.0 - on))), 1.2, on);
            if on > 0.0 {
                fx::sprite(out, spot + inward * 0.2, 1.7, (hex(DAWN), 0.8), (1, 0.0, 0.0));
            }
        }
    }
    if b.hp <= 0.0 || b.dazed > 0 {
        return;
    }
    if b.guard {
        // 줄 둘이 지팡이에 매여 있어 셋이 한 묶음인 것이 보인다.
        for p in floor.props.iter().filter(|p| p.kind.guards()) {
            let from = p.pos.with_y(low + 2.1);
            let sag = if p.down > 0 { 1.1 } else { 0.12 };
            let on = |k: u32| from.lerp(staff, k as f32 / 8.0) - Vec3::Y * sag * (k as f32 / 8.0 * PI).sin();
            (0..8).for_each(|k| cord(out, CordRope, on(k), on(k + 1), 0.9));
        }
    }
    let strike = |t: u32| (t as f32 / act::SWAP as f32).min(1.0);
    match b.act {
        act::FAN if (sim::throne::AIMED..act::CUT_AT).contains(&(b.ticks % act::CUT)) && b.ticks < act::CUT * b.level => {
            gust(out, &floor.stage, at, b.facing, (b.ticks % act::CUT - sim::throne::AIMED) as f32 / (act::CUT_AT - sim::throne::AIMED) as f32);
        }
        act::MAUL if b.ticks < act::BLOW * b.level && (1..act::BLOW_AT).contains(&(b.ticks % act::BLOW)) => {
            compass(out, b.mark.with_y(low), b.radius * 1.3, (b.ticks % act::BLOW) as f32 / act::BLOW_AT as f32);
        }
        act::ROPE if b.ticks < act::FLIT * b.level => match b.ticks % act::FLIT {
            // 내릴 데의 널이 먼저 눌려 먼지가 인다.
            t if t < act::SWAP => {
                let spot = b.mark.with_y(low);
                compass(out, spot, 1.2, strike(t) * 0.6);
                for k in 0..4 {
                    fx::puff(out, spot + Quat::from_rotation_y(k as f32 * FRAC_PI_2) * Vec3::X * 1.1 + Vec3::Y * 0.2, 0.9, hex(DUST), (k, (strike(t) * 2.0 + k as f32 * 0.25).fract()));
                }
            }
            t if t < act::SLASH => gust(out, &floor.stage, at, b.facing, (t - act::SWAP) as f32 / (act::SLASH - act::SWAP) as f32),
            _ => {}
        },
        act::TOLL => {
            // 세 다리에 매단 무쇠 추. 밧줄이 마루의 널로 내려가 있어 칠 때마다 널이 들린다.
            let (foot, up) = (b.mark.with_y(low), soft(b.ticks as f32 / 16.0));
            let swing = Quat::from_rotation_x(0.10 * stroke(b)[1] * (b.ticks as f32 * 0.9).sin());
            let top = foot + Vec3::Y * 1.75 * up;
            for k in 0..3 {
                let way = Quat::from_rotation_y(k as f32 * TAU / 3.0 + 0.5) * Vec3::X;
                beam(out, foot + way * 0.85, top + Vec3::Y * 0.12 - way * 0.06, 0.7);
                cord(out, CordRope, foot + way * 2.1, top - Vec3::Y * 1.2 * up, 0.7);
            }
            cord(out, CordChain, top, top - Vec3::Y * 0.3, 1.0);
            put(out, GlaWeight, top - Vec3::Y * 0.3, facing(b.facing) * swing, Vec3::new(2.4, 1.6, 2.4) * up.max(0.05));
        }
        _ => {}
    }
}

/// 부채질에 앞서 바닥을 쓸고 가는 먼지 줄. 두 가장자리의 금이 바람이 지날 폭이다.
fn gust(out: &mut Vec<Instance>, ground: &Ground, at: Vec3, way: Vec3, near: f32) {
    let foot = at.with_y(ground.ground()) + way * 1.5;
    let Some([_, far]) = chord(ground, foot, way) else { return };
    let (long, side) = (foot.distance(far), way.cross(Vec3::Y) * sim::heart::SLASH_HALF);
    for s in [side, -side] {
        chalk(out, foot + s, foot + s + way * long * (near * 2.0).min(1.0), 0.09, near);
    }
    for k in 0..(long / 1.3) as u32 {
        let p = (near * 1.6 + random(k)).fract();
        fx::puff(out, foot + way * (k as f32 + p) * 1.3 + side * (random(k + 31) * 1.8 - 0.9) + Vec3::Y * 0.15, 0.8, hex(DUST), (k, 0.35 + 0.65 * p));
    }
}

// shortcut: 통나무로만 엮은 거중기다, 무대를 짓는 갈래가 `SteCrane`을 세우면 `tip`에 팔 끝을 맞추고 이것을 걷는다
fn crane(out: &mut Vec<Instance>, n: usize, tip: Vec3) {
    let (foot, top) = (AXIS[STAGE] + CRANES[n].0, CRANES[n].1);
    let inward = (tip - foot).with_y(0.0).normalize();
    let side = inward.cross(Vec3::Y);
    let leg = |s: f32, y: f32| foot.with_y(y) + side * s * (4.2 - 3.0 * (y - foot.y) / (top - foot.y));
    let step = (top - foot.y) / 10.0;
    for n in 0..10 {
        let y = foot.y + step * n as f32;
        for s in [-1.0, 1.0] {
            beam(out, leg(s, y), leg(s, y + step), 2.4);
        }
        beam(out, leg(-1.0, y), leg(1.0, y), 1.5);
        beam(out, leg(if n % 2 == 0 { 1.0 } else { -1.0 }, y), leg(if n % 2 == 0 { -1.0 } else { 1.0 }, y + step), 1.2);
    }
    // 팔은 기둥 꼭대기에서 볕뉘가 싸우는 데 위로 뻗고, 뒤에서 줄이 당긴다.
    let head = foot.with_y(top);
    let on = |k: u32| head.lerp(tip, k as f32 / 8.0);
    (0..8).for_each(|k| beam(out, on(k), on(k + 1), 2.2));
    let king = head + Vec3::Y * 9.0;
    beam(out, head, king, 1.8);
    for to in [tip, on(4), leg(1.0, top - step * 4.0) - inward * 1.0] {
        cord(out, CordRope, king, to, 1.4);
    }
    put(out, SteSheave, tip, facing(side), Vec3::splat(2.0));
}

/// 날아오고 떨어지고 훑는 것. 여기서 다 그렸으면 `true`다.
pub fn hazard(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, (floor, time, t): (&Floor, f32, f32)) -> bool {
    let ground = floor.stage.ground();
    let seed = (h.vel.x * 5.0 + h.vel.z * 7.0 + h.pos.y) as i32 as u32 % 997;
    let now = h.ticks as f32 + t;
    match h.kind {
        HazardKind::Orb if h.wait > 0 => ink(out, h, at, &floor.stage, seed),
        HazardKind::Orb => {
            // 줄에서 떨군 회 자루. 손에서 떨어져 마루에 부딪고, 튀며 굴러간다. 떨어지는 동안에는 아무도 맞지 않는다.
            let (fall, high) = ((now / 18.0).min(1.0), floor.boss.as_ref().map_or(at.y, |b| b.pos.y) - ground);
            let bounce = 0.30 * (((now - 18.0) * 0.19).sin().abs()) * (1.0 - ((now - 18.0) / 90.0).min(1.0));
            let at = at.with_y(ground + 0.45 + if fall < 1.0 { (high - 0.45).max(0.0) * (1.0 - fall * fall) } else { bounce });
            let roll = Quat::from_rotation_arc(Vec3::X, h.vel.with_y(0.0).normalize_or(Vec3::X)) * Quat::from_rotation_z(-now * 0.13 - seed as f32);
            out.push(instance(Sacks, at - roll * Vec3::Y * 0.35, roll, Vec3::splat(0.62), Vec3::new(0.85, 0.80, 0.70).extend(1.0), PLAIN));
            fx::sprite(out, at, h.size * 3.2, (hex(DANGER), 0.30), (0, 0.0, 0.0));
            for k in 0..4 {
                let p = ((now + k as f32 * 5.0) % 20.0) / 20.0;
                fx::puff(out, at - h.vel * sim::DT * 20.0 * p - Vec3::Y * 0.25 * p, 0.6 + 0.9 * p, hex(LIME), (seed + k, p));
            }
        }
        HazardKind::Beam if h.life < h.wait => {
            // 치지 않는 줄. 곧 무언가 들이칠 자리다.
            let near = (now / h.wait as f32).min(1.0);
            let foot = at.with_y(ground);
            strip(out, foot, h.way, 0.5, near);
            for k in 0..(h.way.length() / 1.5) as u32 {
                fx::puff(out, foot + h.way.normalize_or(Vec3::X) * (k as f32 + 0.5) * 1.5 + Vec3::Y * 0.2, 1.0, hex(DUST), (k, (near * 2.0 + random(k)).fract()));
            }
        }
        HazardKind::Beam if h.way.y > 0.0 => frame(out, h, at.with_y(ground), now),
        HazardKind::Beam if h.turn != 0.0 => chain(out, h, at, ground, now),
        HazardKind::Beam => ray(out, h, at, ground, now),
        HazardKind::Ring => heave(out, h, at.with_y(ground), &floor.stage, t),
        HazardKind::Wave if h.way.length() > 15.0 => ripple(out, h, at.with_y(ground), &floor.stage),
        HazardKind::Wave => {
            // 부채로 그은 바람. 먼지가 벽으로 서서 밀려온다.
            let (foot, side, way) = (at.with_y(ground), h.way, h.vel.normalize_or(Vec3::X));
            for (off, wide) in [(RING_WIDTH, 0.15), (-RING_WIDTH, 0.08)] {
                chalk(out, foot + way * off - side, foot + way * off + side, wide, 1.0);
            }
            for k in 0..(side.length() * 10.0) as u32 {
                let p = (now / 22.0 + random(k)).fract();
                // 앞은 낮고 짙게 구르고, 뒤로 갈수록 높이 흩어진다.
                let spot = foot + side * (random(k + 90) * 2.0 - 1.0) + way * (0.45 - 1.9 * p);
                fx::puff(out, spot + Vec3::Y * (0.3 + 1.1 * p * (0.5 + random(k + 50))), 1.5 + 0.7 * p, hex(DUST) * 1.5, (k, 0.55 * p + 0.45 * p * p));
            }
            for k in 0..(side.length() * 0.8) as u32 {
                // 바람에 쓸려 구르는 대팻밥.
                let spin = Quat::from_rotation_y(k as f32) * Quat::from_rotation_x(now * 0.4 + k as f32);
                put(out, SteBoard, foot + side * (random(k + 11) * 2.0 - 1.0) + Vec3::Y * (0.25 + 0.35 * (now * 0.2 + k as f32).sin().abs()), spin, Vec3::new(0.10, 0.5, 0.12));
            }
        }
        HazardKind::Twister => twister(out, h, at.with_y(ground), time),
        HazardKind::Rock => {
            // 거중기 줄에 매단 유리 짐이 내려온다.
            let near = (now / h.life as f32).min(1.0);
            compass(out, at.with_y(ground), h.size * 1.2, near);
            let high = at + Vec3::Y * h.height();
            crates(out, high, at.x, 1.0);
            cord(out, CordRope, high + Vec3::Y * 1.5, high + Vec3::Y * 9.0, 0.8);
        }
        HazardKind::Flame => return false,
    }
    true
}

/// 튕긴 먹줄. 줄은 땅의 끝에서 끝까지 팽팽하고, 튄 마디가 그 위를 달린다. 마디가 닿는 데만 아프다.
fn ink(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, ground: &Ground, seed: u32) {
    let way = h.vel.normalize_or(Vec3::X);
    let Some([from, to]) = chord(ground, at, way) else { return };
    let color = hex(INK).extend(1.0);
    let line = |out: &mut Vec<Instance>, a: Vec3, b: Vec3, thick: f32| out.push(instance(Cylinder, a.midpoint(b), Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y)), Vec3::new(thick, a.distance(b).max(0.01), thick), color, PLAIN));
    for end in [from, to] {
        beam(out, end.with_y(ground.ground()), end + Vec3::Y * 0.12, 0.24);
    }
    let (back, front) = ((at - way * 1.5).clamp(from.min(to), from.max(to)), (at + way * 1.1).clamp(from.min(to), from.max(to)));
    line(out, from, back, 0.05);
    line(out, front, to, 0.05);
    // 등에서 부풀어 앞뒤로 가늘어지는 마디 하나와 그 그림자 같은 반대쪽 마디.
    let on = |k: u32| back.lerp(front, k as f32 / 18.0) + Vec3::Y * 0.62 * (k as f32 / 18.0 * PI).sin().powi(2) * (k as f32 / 18.0 * TAU * 1.5).cos();
    (0..18).for_each(|k| line(out, on(k), on(k + 1), 0.08));
    fx::sprite(out, at, h.size * 3.6, (hex(DANGER), 0.45), (0, 0.0, 0.0));
    for k in 0..4 {
        let p = (h.ticks as f32 / 22.0 + k as f32 / 4.0).fract();
        fx::puff(out, at - h.vel * 0.35 * p - Vec3::Y * 0.5 * p, 0.7 + 0.5 * p, hex(0x2c2622), (seed + k, p));
    }
}

/// 유리가 되쏜 새벽빛. 유리에서 마루로 비스듬히 내려와 널을 훑고, 그 밑의 두 금이 맞는 폭이다.
fn ray(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, ground: f32, now: f32) {
    let (near, way) = ((now / h.wait.max(1) as f32).min(1.0), h.way * h.reach);
    strip(out, at.with_y(ground), way, h.size, near);
    // 네 귀퉁이의 유리는 마루에서 1.25 위에 있다.
    let (from, to) = (at.with_y(ground + 1.25), (at + way).with_y(ground + 0.25));
    let knee = from.lerp(to, (3.0 / way.length().max(3.0)).min(1.0)).with_y(ground + 0.3);
    let thick = if near < 1.0 { 0.03 + 0.04 * near } else { h.size };
    for (a, b) in [(from, knee), (knee, to)] {
        fx::streak(out, (Bulk::Beam, Style::Tint(hex(DAWN))), a, b, thick, (if near < 1.0 { 0.35 + 0.35 * near } else { 1.0 }, 1.0));
    }
    if near >= 1.0 {
        fx::sparks(out, to, (h.ticks % 24) as f32, (8, 3.5), h.ticks / 24);
    }
}

/// 마루에 난 들창이 벌떡 선다. 누워 있을 때는 마루의 널과 같다가, 밑에서 당긴 줄에 젖혀지면 컴컴한 구멍과 안쪽에 댄 창살이 드러난다.
fn frame(out: &mut Vec<Instance>, h: &Hazard, foot: Vec3, now: f32) {
    let near = (now / h.wait as f32).min(1.0);
    let up = soft((now - h.wait as f32 + 3.0) / 6.0).min(soft((h.life as f32 - now) / 5.0));
    let n = (foot.x * 1.7 + foot.z * 7.3).abs() as u32;
    let luck = |k: u32| random(n * 5 + k);
    // 마루의 널과 결을 맞춘다. 경첩은 왼쪽이나 오른쪽이다.
    let way = Quat::from_rotation_y(FRAC_PI_2 * if n % 2 == 0 { 1.0 } else { -1.0 });
    let rattle = 0.03 * (now * 1.3).sin().abs() * ((near - 0.5) * 2.0).max(0.0) * (1.0 - up);
    let open = way * Quat::from_rotation_x((0.10 + 0.20 * luck(0)) * up - FRAC_PI_2 * (1.0 - up) + rattle);
    let hinge = foot + Vec3::Y * 0.01;
    let tall = h.way.y * (0.88 + 0.14 * luck(1));
    compass(out, foot, h.size * 1.25, near);
    let grain = open * Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::Z, Vec3::X));
    for k in 0..3 {
        // 낡은 것은 널 한 장이 짧게 부러졌다.
        let long = if k == n % 5 { tall * 0.62 } else { tall };
        put(out, SteBoard, hinge + open * Vec3::new((k as f32 - 1.0) * 0.48, long / 2.0, 0.015), grain, Vec3::new(long / 2.62, 1.0, 0.95));
    }
    if up > 0.0 {
        // 창살을 댄 것, 가로대만 댄 것이 섞여 있다.
        if n % 3 == 0 {
            pane(out, hinge - open * Vec3::Z * 0.05, open, [0.66, tall * 0.94], &[]);
        } else {
            for y in [0.25, 0.75] {
                beam(out, hinge + open * Vec3::new(-0.66, tall * y, -0.05), hinge + open * Vec3::new(0.66, tall * y, -0.05), 0.5);
            }
        }
        out.push(instance(Box, foot + way * Vec3::NEG_Z * tall / 2.0 + Vec3::Y * 0.025, way, Vec3::new(1.4, 0.01, tall), (hex(INK) * 0.2).extend(1.0), crate::render::GLOW));
        cord(out, CordRope, hinge + open * Vec3::new(0.0, tall * 0.9, 0.0), foot + way * Vec3::NEG_Z * tall * 0.9, 0.6);
    }
    if up > 0.0 {
        for k in 0..3 {
            fx::puff(out, foot + way * Vec3::new(k as f32 * 0.6 - 0.6, 0.2, 0.3), 1.0, hex(DUST), (k, (1.0 - up * 0.6).clamp(0.0, 1.0)));
        }
    }
}

/// 말뚝에 걸어 돌리는 사슬과 그 끝의 종추.
fn chain(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, ground: f32, now: f32) {
    let near = (now / h.wait.max(1) as f32).min(1.0);
    let (way, long) = (h.way.normalize_or(Vec3::X), h.way.length() * h.reach);
    let foot = at.with_y(ground);
    let rise = soft(now / 20.0);
    beam(out, foot - Vec3::Y * 0.1, foot + Vec3::Y * 1.05 * rise, 1.5);
    for k in 0..4 {
        let on = |i: u32| foot + Vec3::new((i as f32 * TAU / 6.0).cos() * 0.3, (0.52 + 0.1 * k as f32) * rise, (i as f32 * TAU / 6.0).sin() * 0.3);
        (0..6).for_each(|i| cord(out, CordRope, on(i), on(i + 1), 0.8));
    }
    // 바닥에 늘어져 있다가 팽팽해지며 뜬다.
    let high = |r: f32| ground + 0.10 + (at.y - ground - 0.10) * if near < 1.0 { soft((near - 0.55) / 0.45) * r.max(0.2) } else { 1.0 };
    let count = long.ceil().max(1.0) as u32;
    let on = |k: u32| {
        let r = k as f32 / count as f32;
        let slack = (1.0 - near) * 0.5 * (r * 14.0).sin();
        (foot + way * long * r + way.cross(Vec3::Y) * slack).with_y(high(r))
    };
    (0..count).for_each(|k| cord(out, CordChain, on(k), on(k + 1), 1.5));
    let bob = on(count);
    out.push(instance(GlaWeight, bob, Quat::from_rotation_arc(Vec3::NEG_Y, (way * near + Vec3::NEG_Y * (1.0 - near * 0.9)).normalize()), Vec3::splat(1.7), Vec3::ONE.extend(1.0), PLAIN));
    strip(out, foot, way * long, h.size.max(0.3), near);
    if near >= 1.0 {
        fx::sprite(out, bob, 1.5, (hex(DANGER), 0.35), (0, 0.0, 0.0));
    }
}

/// 널 한 장이 들썩인 모습.
fn plank(out: &mut Vec<Instance>, spot: Vec3, way: Quat, lift: f32, n: u32) {
    let pose = way * Quat::from_rotation_z((0.9 + 0.4 * random(n + 7)) * lift) * Quat::from_rotation_x(0.3 * (random(n + 3) - 0.5) * lift);
    put(out, SteBoard, spot + Vec3::Y * (0.03 + 0.6 * lift), pose, Vec3::new(0.52, 1.0, 0.95));
}

/// 망치에 맞아 퍼지는 고리. 마루의 널이 차례로 튀어 오른다. 맞는 데는 두 금 사이다.
fn heave(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, stage: &Ground, t: f32) {
    const ROW: f32 = 1.0;
    let reach = h.size + h.grow * sim::DT * t;
    for row in ((reach - 2.0) / ROW).max(0.0) as u32..=((reach + 1.0) / ROW) as u32 {
        let r = (row as f32 + 0.5) * ROW;
        let count = (r * TAU / 1.5).round().max(4.0);
        // 앞에서는 벌떡 서고 지나간 뒤에는 천천히 눕는다.
        let off = reach - r;
        let up = soft(if off < 0.0 { 1.0 + off / 0.7 } else { 1.0 - (off - 0.4).max(0.0) / 1.1 });
        for k in 0..if up > 0.0 { count as u32 } else { 0 } {
            let n = row * 131 + k;
            let turn = Quat::from_rotation_y((k as f32 + row as f32 * 0.37) * TAU / count);
            let spot = at + turn * Vec3::X * r;
            if stage.holds(spot, 0.3) {
                plank(out, spot, turn, up * (0.7 + 0.5 * random(n)), n);
                if k % 3 == 0 {
                    fx::puff(out, spot + Vec3::Y * 0.4, 1.2, hex(DUST), (n, (1.0 - up * 0.7).clamp(0.0, 1.0)));
                }
            }
        }
    }
    let count = (reach * 4.0).clamp(28.0, 88.0) as u32;
    for i in 0..count {
        let on = |i: u32, r: f32| at + Quat::from_rotation_y(i as f32 * TAU / count as f32) * Vec3::X * r.max(0.0);
        if stage.holds(on(i, reach), 0.0) {
            chalk(out, on(i, reach + RING_WIDTH), on(i + 1, reach + RING_WIDTH), 0.15, 1.0);
            chalk(out, on(i, reach - RING_WIDTH), on(i + 1, reach - RING_WIDTH), 0.08, 0.6);
        }
    }
}

/// 쇳덩이를 친 떨림이 마루를 끝에서 끝으로 지나간다. 널이 한 줄씩 들렸다 눕는다.
fn ripple(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, stage: &Ground) {
    let (way, side) = (h.vel.normalize_or(Vec3::X), h.way.normalize_or(Vec3::Z));
    let turn = Quat::from_rotation_y((-way.z).atan2(way.x));
    // 널은 제자리에 있고 들리는 줄만 옮겨 간다.
    let along = at.dot(way);
    let half = (h.way.length() / 1.35) as i32;
    for row in -2..=2 {
        let here = (along.floor() + row as f32 + 0.5) - along;
        let up = soft(if here > 0.0 { 1.0 - here / 0.9 } else { 1.0 + here / 2.0 });
        for k in if up > 0.0 { -half..=half } else { 0..=-1 } {
            let spot = at + way * here + side * (k as f32 * 1.35);
            if stage.holds(spot, 0.2) {
                let n = (k + 60) as u32 + 131 * (along.floor() as i32 + row).unsigned_abs();
                plank(out, spot, turn * Quat::from_rotation_y(if k % 2 == 0 { 0.0 } else { PI }), up * (0.75 + 0.4 * random(n)), n);
                if row == 0 && k % 2 == 0 {
                    fx::puff(out, spot + Vec3::Y * 0.5, 1.3, hex(DUST), (n, 0.3 + 0.5 * random(n)));
                }
            }
        }
    }
    for (off, wide) in [(RING_WIDTH, 0.15), (-RING_WIDTH, 0.08)] {
        if let Some([a, b]) = chord(stage, at + way * off, side) {
            chalk(out, a, b, wide, 1.0);
        }
    }
}

/// 부채가 푼 회오리. 마루의 먼지와 대팻밥과 널조각이 감겨 돈다.
fn twister(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, time: f32) {
    let grown = (h.ticks as f32 / h.wait as f32).min(1.0).min((h.life - h.ticks) as f32 / 20.0).max(0.0);
    // 물을 머금을수록 짙어진다. 다 젖으면 얼릴 수 있다.
    let wet = 1.0 - h.reach;
    let (wide, tall) = (h.size * 2.74 * grown, 2.9 * (0.35 + 0.65 * grown));
    compass(out, at, h.size * 1.2, 1.0);
    // 갈 쪽을 가리키는 촉.
    let way = h.way.normalize_or(Vec3::X);
    let point = at + way * (h.size * 1.2 + 0.9);
    for s in [0.55, -0.55] {
        chalk(out, point, point - way * 0.6 + way.cross(Vec3::Y) * s, 0.10, 1.0);
    }
    let seed = (h.way.x * 40.0 + h.way.z * 90.0) as i32 as u32;
    fx::bulk(out, (Bulk::Twister, Style::Tint(hex(DUST).lerp(hex(0x4f7384), wet))), at + Vec3::Y * (tall / 2.0 + 0.03), Quat::IDENTITY, Vec3::new(wide, tall, wide), 1.0, (seed, 0.0));
    for n in 0..12 {
        let luck = random(n + 6300);
        let up = (time * (0.4 + 0.4 * luck) + luck * 7.0).fract();
        let turn = Quat::from_rotation_y(-time * (6.0 + 3.0 * luck) + n as f32 * 2.4);
        let size = grown * ((1.0 - up) * 5.0).min(1.0) * (0.10 + 0.14 * random(n + 40));
        put(out, SteBoard, at + turn * Vec3::X * wide * (0.25 + 0.25 * up) + Vec3::Y * (0.1 + up * tall * 0.9), turn * Quat::from_rotation_x(time * 6.0 + luck * 9.0), Vec3::new(size, 0.5, size * 0.9));
        if n % 2 == 0 {
            fx::puff(out, at + turn * Vec3::X * wide * 0.5 + Vec3::Y * 0.25, 1.0 * grown, hex(DUST), (n, up));
        }
    }
}

// --- 바닥에 남아 있는 것 -----------------------------------------------------------

/// 널로 짠 궤 둘. 윗것에 유리판이 꽂혀 있다.
fn crates(out: &mut Vec<Instance>, foot: Vec3, seed: f32, tall: f32) {
    let rot = Quat::from_rotation_y(seed * 1.7);
    for (n, high) in [0.0, 0.74].into_iter().enumerate() {
        put(out, PuzCrate, foot + Vec3::Y * high * tall, rot * Quat::from_rotation_y(0.22 * n as f32), Vec3::new(1.25, 1.05 * tall, 1.5));
    }
    glass(out, PuzCrateGlass, foot + Vec3::Y * 0.74 * tall, rot * Quat::from_rotation_y(0.22), Vec3::new(1.25, 1.05 * tall, 1.5), 0.7, 0.9);
}

/// 남아 있는 것: 유리 짐과, 지팡이에 줄로 매인 바람개비와 유리.
pub fn prop(out: &mut Vec<Instance>, p: &Prop, at: Vec3, floor: &Floor, time: f32) {
    let foot = at.with_y(floor.stage.ground());
    let up = soft(p.ticks as f32 / 22.0);
    match p.kind {
        PropKind::Pillar if p.flung.is_some() => crates(out, at - Vec3::Y * 0.6, time * 4.0, 1.0),
        PropKind::Pillar => crates(out, foot, p.pos.x, (p.life.saturating_sub(p.ticks) as f32 / 20.0).clamp(0.05, 1.0)),
        PropKind::Pinwheel => {
            // 너새의 바람개비: 네 폭의 돛을 단 나무 바퀴.
            let hub = foot + Vec3::Y * 2.1 * up;
            beam(out, foot - Vec3::Y * 0.1, hub + Vec3::Y * 0.1, 0.9);
            for k in 0..3 {
                let out_ = Quat::from_rotation_y(k as f32 * TAU / 3.0) * Vec3::X;
                beam(out, foot + out_ * 0.9, foot + Vec3::Y * 0.9 * up, 0.6);
            }
            let spin = if p.down == 0 { time * 7.0 } else { 0.4 + if p.down < 40 { 0.07 * (time * 30.0).sin() } else { 0.0 } };
            beam(out, hub - Vec3::Z * 0.2, hub + Vec3::Z * 0.45, 0.7);
            for k in 0..4 {
                let turn = Quat::from_rotation_z(spin + k as f32 * FRAC_PI_2);
                let arm = hub + Vec3::Z * 0.34;
                beam(out, arm, arm + turn * Vec3::Y * 1.25 * up, 0.35);
                put(out, FlyGreat, arm + turn * Vec3::new(0.32, 1.2 * up, 0.0), turn * Quat::from_rotation_y(0.35), Vec3::new(0.11, 0.20 * up, 0.35));
            }
            signal(out, p, hub + Vec3::Z * 0.5);
        }
        PropKind::Mirror => {
            let spot = foot + Vec3::Y * 1.95 * up;
            put(out, GlaStand, spot, Quat::IDENTITY, Vec3::splat(1.5) * up.max(0.05));
            let turn = if p.down == 0 { time * 1.8 } else { 0.5 + if p.down < 40 { 0.07 * (time * 30.0).sin() } else { 0.0 } };
            mirror(out, (spot, Quat::from_rotation_y(turn)), 1.7 * up.max(0.05), if p.down == 0 { 1.0 } else { 0.0 });
            signal(out, p, spot);
        }
        _ => {}
    }
}

/// 아직 도는 것에는 새벽빛이 걸린다. 멈추면 꺼지고 먼지가 가라앉는다.
fn signal(out: &mut Vec<Instance>, p: &Prop, at: Vec3) {
    if p.down == 0 {
        fx::sprite(out, at, 3.0, (hex(DAWN), 0.5), (0, 0.0, 0.0));
    } else {
        let q = (p.down % 50) as f32 / 50.0;
        fx::puff(out, at - Vec3::Y * (1.0 - q), 1.0, hex(DUST), (1, 1.0 - q));
    }
}

// --- 알림 -------------------------------------------------------------------------

/// `Event::Cue(72 + n)`의 소리.
pub const SOUNDS: [Sound; 8] = [
    // 부채가 바람을 민다.
    (0.4, &[Note::new(&WIND, 0.0, 0.5, 260.0, 1100.0, 0.9), Note::new(&WIND, 0.18, 0.5, 900.0, 300.0, 0.6), Note::new(&WOOD, 0.0, 0.1, 520.0, 380.0, 0.3)]),
    // 줄이 몸무게를 받아 삐걱거리고 도르래가 돈다.
    (0.35, &[Note::new(&WOOD, 0.0, 0.4, 130.0, 205.0, 0.7), Note::new(&IRON, 0.12, 0.07, 520.0, 500.0, 0.3), Note::new(&IRON, 0.26, 0.07, 540.0, 520.0, 0.3), Note::new(&WIND, 0.05, 0.6, 380.0, 760.0, 0.5)]),
    // 망치가 마루에 박힌다.
    (0.65, &[Note::new(&TAIKO, 0.0, 0.8, 70.0, 34.0, 1.0), Note::new(&WOOD, 0.01, 0.35, 170.0, 88.0, 0.9), Note::new(&WOOD, 0.10, 0.3, 240.0, 140.0, 0.4)]),
    // 사슬이 팽팽해진다.
    (0.45, &[Note::new(&IRON, 0.0, 0.1, 380.0, 350.0, 0.6), Note::new(&IRON, 0.11, 0.1, 430.0, 400.0, 0.5), Note::new(&IRON, 0.22, 0.1, 470.0, 440.0, 0.5), Note::new(&IRON, 0.34, 0.4, 240.0, 228.0, 0.8), Note::new(&WIND, 0.3, 0.6, 200.0, 420.0, 0.5)]),
    // 유리가 빛을 받아 운다.
    (0.35, &[Note::new(&BELL, 0.0, 0.7, 1480.0, 1470.0, 0.6), Note::new(&BELL, 0.06, 0.6, 2220.0, 2200.0, 0.35), Note::new(&WOOD, 0.0, 0.08, 700.0, 520.0, 0.4)]),
    // 먹줄을 튕기고, 그 자리의 돌이 밀려 올라온다.
    (0.45, &[Note::new(&WOOD, 0.0, 0.18, 420.0, 210.0, 1.0), Note::new(&WOOD, 0.03, 0.25, 630.0, 300.0, 0.5), Note::new(&TAIKO, 0.06, 0.4, 96.0, 60.0, 0.6)]),
    // 쇳덩이를 친 소리가 마루를 지나간다.
    (0.6, &[Note::new(&BELL, 0.0, 1.0, 196.0, 194.0, 0.9), Note::new(&IRON, 0.0, 0.2, 392.0, 380.0, 0.6), Note::new(&TAIKO, 0.02, 0.7, 62.0, 40.0, 0.8), Note::new(&WOOD, 0.2, 0.4, 120.0, 90.0, 0.4)]),
    // 등이 떨어져 구른다.
    (0.5, &[Note::new(&WOOD, 0.0, 0.1, 300.0, 180.0, 0.5), Note::new(&IRON, 0.40, 0.25, 620.0, 560.0, 1.0), Note::new(&IRON, 0.58, 0.18, 700.0, 640.0, 0.5), Note::new(&IRON, 0.80, 0.12, 660.0, 630.0, 0.3), Note::new(&WIND, 0.5, 0.9, 500.0, 260.0, 0.3)]),
];

/// `Event::Cue(72 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(out: &mut Vec<Instance>, at: Vec3, n: u8, age: f32, seed: u32) {
    let part = age / 50.0;
    if part >= 1.0 {
        return;
    }
    // 알림의 자리는 몸의 가운데다. 턱이 솟은 데만 바닥이다.
    let foot = at - Vec3::Y * 1.5;
    let around = |k: u32, count: f32| Quat::from_rotation_y((k as f32 + random(seed + k)) * TAU / count) * Vec3::X;
    let dust = |out: &mut Vec<Instance>, from: Vec3, count: u32, far: f32, color: u32| {
        for k in 0..count {
            fx::puff(out, from + around(k, count as f32) * (0.5 + far * part.sqrt()) + Vec3::Y * 0.7 * part, 1.2, hex(color), (seed + k, part));
        }
    };
    match n {
        0 | 1 => dust(out, foot, 7, 1.6, DUST),
        2 => {
            dust(out, foot, 14, 3.4, DUST);
            for k in 0..9 {
                // 마루에서 튄 나뭇조각.
                let fly = around(k, 9.0) * (0.6 + 3.2 * part) + Vec3::Y * 6.0 * part * (1.0 - part) * (0.6 + random(seed + k));
                put(out, SteBoard, foot + fly, Quat::from_rotation_y(k as f32) * Quat::from_rotation_x(age * 0.3), Vec3::new(0.16, 0.6, 0.3) * (1.0 - part));
            }
        }
        3 => fx::sparks(out, at, age, (8, 3.0), seed),
        4 => fx::sprite(out, at + Vec3::Y * 1.2, 2.6 * (1.0 - part), (hex(DAWN), 0.8 * (1.0 - part)), (1, 0.0, 0.0)),
        5 => dust(out, at.with_y(at.y.min(foot.y + 1.5)), 8, 1.8, LIME),
        6 => {
            fx::sparks(out, foot + Vec3::Y * 0.6, age, (10, 4.0), seed);
            dust(out, foot, 8, 2.6, DUST);
        }
        _ => dust(out, foot, 5, 1.0, DUST),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::puppet::{Puppet, Troupe};
    use sim::castle::Place;

    /// 네 연장은 늘 하나씩 몸에 있고, 쥔 것의 자리는 빈다. 등은 떨어져도 사라지지 않는다.
    #[test]
    fn she_carries_all_four_and_never_loses_the_lamp() {
        let (troupe, mut puppet) = (Troupe::load(), Puppet::default());
        let mut b = Boss::new(Place::Steeple, Vec3::Y * 1.7, 1.0, 1.0);
        (b.awake, b.home) = (true, b.pos);
        let mut count = |b: &Boss| {
            (0..30).for_each(|_| puppet.tick(&troupe, Some(b), (false, false)));
            let (mut out, mut bones) = (vec![], vec![]);
            puppet.draw(&troupe, &mut Stage { out: &mut out, bones: &mut bones }, b, 1.0, 0.0);
            assert!(out.iter().all(|i| i.model.is_finite()));
            assert!(BODY.iter().all(|s| out.iter().any(|i| i.shape == *s as u32)));
            // 부채는 천 일곱 폭이다.
            assert_eq!(out.iter().filter(|i| i.shape == FlyGreat as u32).count(), 7);
            [DangmokHammer, GrengSquare, GlaMirror, ByeotnwiLamp].map(|s| out.iter().filter(|i| i.shape == s as u32).count())
        };
        for n in 0..act::SILL + 1 {
            (b.act, b.ticks, b.level) = (n, 30, 1);
            assert_eq!(count(&b), [1; 4], "{n}");
        }
        (b.act, b.dazed, b.chain) = (act::DRIFT, 200, Some(b.pos));
        assert_eq!(count(&b), [1; 4]);
        b.hp = 0.0;
        for _ in 0..20 {
            assert_eq!(count(&b), [1; 4]);
        }
        for (name, _) in STANCES {
            let bones = &kit(Who::Byeotnwi).bones;
            assert!(bones.place(stance(name)).iter().all(|m| m.w_axis.is_finite() && m.w_axis.truncate().length() < 6.0), "{name}");
        }
    }

    /// 어느 단에서 매달려도 줄은 탑과 지붕을 뚫지 않고 내려온다. 지붕과 같은 높이에서 잡은 줄은 그 밖으로 나간 다음부터 본다.
    #[test]
    fn the_rope_clears_the_roof() {
        use sim::throne::spire::{CROWN, LANDINGS, ROOF, SPIRE};
        for (phase, (mid, turn)) in (3..).zip(LANDINGS) {
            let mut b = Boss::new(Place::Steeple, Vec3::ZERO, 1.0, 1.0);
            (b.phase, b.act) = (phase, act::DRIFT);
            for (x, z) in [-9.0, -4.0, 0.0, 4.0, 9.0].into_iter().flat_map(|x| [-5.0, 0.0, 5.0].map(|z| (x, z))) {
                let hand = mid + Quat::from_rotation_y(turn) * Vec3::new(x, 5.5, z);
                let way = pulley(&b) - AXIS[STAGE] - hand;
                for p in (0..400).map(|k| hand + way * k as f32 / 400.0) {
                    let (r, inside) = (p.with_y(0.0).length(), hand.y > ROOF - 3.0);
                    assert!(r > SPIRE && (inside || r > CROWN || !(ROOF - 3.0..ROOF).contains(&p.y)), "{phase} {hand} {p}");
                }
            }
        }
    }
}
