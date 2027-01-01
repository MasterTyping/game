//! 싸우는 볕뉘의 몸. 때와 자리는 `sim::steeple::duel`이 정하고, 자세는 `assets/folk/byeotnwi-*.txt`에 있다.

use std::sync::LazyLock;

use glam::Vec3;
use sim::boss::Boss;
use sim::folk::Who;
use sim::throne::act;

use crate::folk::{kit, read, walk};
use crate::fx;
use crate::models::hex;
use crate::puppet::{Hands, Look, Moves, Pose, Stage};
use crate::render::{DRY, Instance, PLAIN};
use crate::shapes::Shape::{self, *};
use crate::steeple::{QUIET, Sound, WHITE};

const BODY: [Shape; 6] = [ByeotnwiHead, Byeotnwi, ByeotnwiGear, ByeotnwiStaff, ByeotnwiLamp, ByeotnwiRing];
/// 모형의 원점은 발바닥에서 1.8 위인데 규칙은 1.7 위에 둔다.
const SINK: f32 = 0.1;
/// 자에 매단 등의 불꽃. 기본 자세의 자리다.
const WICK: Vec3 = Vec3::new(1.237, 1.505, -0.502);
/// 자를 치켜드는 초와, 내리긋는 초.
const RAISE: f32 = 0.55;
const SWEEP: f32 = 0.35;

static STANCES: LazyLock<[Pose; 3]> = LazyLock::new(|| {
    [include_str!("../assets/folk/byeotnwi-raise.txt"), include_str!("../assets/folk/byeotnwi-sweep.txt"), include_str!("../assets/folk/byeotnwi-kneel.txt")]
        .map(|text| read(&kit(Who::Byeotnwi).bones, text, |joint, by| Some((joint.to_owned(), by))))
});

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

// shortcut: 동작마다의 몸짓 없이 치켜들고 내리긋기만 한다, 싸움을 짓는 갈래가 연장마다의 자세를 붙인다
pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    let [raise, sweep, kneel] = &*STANCES;
    let rest = h.bones.rest();
    let going = soft(m.go.with_y(0.0).length() / 1.4);
    let gait = || kit(Who::Byeotnwi).gait.as_ref().map_or_else(|| rest.clone(), |gait| rest.mix(&walk(kit(Who::Byeotnwi), gait, m.far), going));
    h.pose = if b.hp <= 0.0 {
        rest.mix(kneel, soft(m.down / 0.9))
    } else if b.dazed > 0 {
        kneel.mix(&rest, soft((26.0 - b.dazed as f32) / 26.0))
    } else if m.talk || !b.awake {
        rest
    } else if b.act == act::CHANGE {
        gait()
    } else {
        let up = gait().mix(raise, soft(m.since / RAISE));
        up.mix(sweep, soft((m.since - RAISE) / SWEEP)).mix(&gait(), soft((m.since - RAISE - SWEEP - 0.5) / 0.6))
    };
    let breath = (m.clock * 1.5).sin();
    h.turn("Chest", breath * 0.5, 0.0, 0.0);
    h.shift("Hips", 0.0, SINK, 0.0);
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look) {
    if b.flash > 21 {
        look.body(s, &BODY, true, Vec3::ONE);
    } else {
        look.coat(s, &BODY, Vec3::ONE, (PLAIN, DRY));
    }
    let wick = look.spot("Lamp", WICK);
    fx::flame(s.out, wick - Vec3::Y * 0.06, 0.16, 1.0, 71);
    fx::sprite(s.out, wick, 2.4, (hex(WHITE), 0.7), (0, 0.0, 0.0));
}

/// `Event::Cue(72 + n)`의 소리.
pub const SOUNDS: [Sound; 8] = [QUIET; 8];

/// `Event::Cue(72 + n)`이 난 자리에 피는 빛. `n`은 0에서 7까지다.
pub fn cue(_: &mut Vec<Instance>, _: Vec3, _: u8, _: f32, _: u32) {}
