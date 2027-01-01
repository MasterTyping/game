//! 장면에 서 있는 식구들. `World::folk`에 적힌 사람을 적힌 자리에 적힌 자세로 그린다.
//!
//! 자세 표는 `assets/folk/<사람>-<자세>.txt`다. 한 줄에 관절 하나를 `관절 x y z`(도)로 적고, `shift`는 엉덩이를, 이름 뒤의 `+`는 그 관절을 옮기는 거리(m)다.
//! 모형은 부를 때만 올린다(`shapes::PACKS`). 뼈대와 자세는 `kit`이 한 번만 읽으므로, 당목과 볕뉘가 보스가 되어도 같은 것을 쓴다.

pub mod duo;
mod scene;
pub mod sheet;

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::OnceLock;

use glam::{EulerRot, Mat4, Quat, Vec2, Vec3};
use sim::castle::Place;
use sim::folk::{Pose as Act, Stand, Who};
use sim::{DT, World};

use crate::critters::step;
use crate::fx;
use crate::hall::Lamp;
use crate::models::{hex, shadow};
use crate::neosae_moves::{PERCH, act as strike, bend, facing, spin};
use crate::puppet::{Bones, Hands, JUMP, Key, Look, Pose, SPIN, Stage, Sway, around, k, sample, trail, yaw};
use crate::render::{DRY, PLAIN};
use crate::well::supper::{Hold, hold};
use crate::shapes::{self, BELFRY, GLASS, KEEP, LAMPS, PACKS, STEEPLE, SUMMIT, Shape};

/// 사람마다 다른 것. 차례는 `Who`와 같다.
struct Kin {
    who: Who,
    /// 발바닥에서 모형의 원점까지의 높이(m).
    high: f32,
    /// 발밑 그늘의 폭(m).
    shade: f32,
    /// 눈꺼풀 관절이 있는지.
    lids: bool,
    /// 고개를 옆으로 돌리는 한계(라디안). 긴 앞머리가 가슴에 묻히지 않는 데까지다.
    gaze: f32,
    sways: &'static [Sway],
    /// 가진 자세. 없는 자세면 `Rest`로 선다. `Look`은 표가 늘 한쪽만 보므로 여기서 고개를 돌린다.
    acts: &'static [(Act, &'static str)],
}

static CAST: [Kin; 6] = [
    Kin {
        who: Who::Seogi,
        high: 0.5,
        shade: 1.1,
        lids: true,
        gaze: 0.87,
        sways: SEOGI,
        acts: &[
            (Act::Talk, include_str!("../assets/folk/seogi-talk.txt")),
            (Act::Walk, include_str!("../assets/folk/seogi-walk.txt")),
            (Act::Write, include_str!("../assets/folk/seogi-write.txt")),
            (Act::Offer, include_str!("../assets/folk/seogi-offer.txt")),
            (Act::Bow, include_str!("../assets/folk/seogi-bow.txt")),
            (Act::Cup, include_str!("../assets/folk/seogi-cup.txt")),
            (Act::Sip, include_str!("../assets/folk/seogi-sip.txt")),
        ],
    },
    Kin {
        who: Who::Jangyeo,
        high: 0.5,
        shade: 1.1,
        lids: false,
        gaze: 0.87,
        sways: JANGYEO,
        acts: &[
            (Act::Walk, include_str!("../assets/folk/jangyeo-walk.txt")),
            (Act::Offer, include_str!("../assets/folk/jangyeo-offer.txt")),
            (Act::Bow, include_str!("../assets/folk/jangyeo-bow.txt")),
            (Act::Kneel, include_str!("../assets/folk/jangyeo-kneel.txt")),
            (Act::Pull, include_str!("../assets/folk/jangyeo-lever.txt")),
            (Act::Sit, include_str!("../assets/folk/jangyeo-sit.txt")),
        ],
    },
    Kin { who: Who::Dangmok, high: 1.4, shade: 2.6, lids: false, gaze: 0.87, sways: DANGMOK, acts: &[(Act::Kneel, include_str!("../assets/folk/dangmok-kneel.txt"))] },
    Kin {
        who: Who::Byeotnwi,
        high: 1.8,
        shade: 2.6,
        lids: true,
        gaze: 0.45,
        sways: BYEOTNWI,
        acts: &[(Act::Walk, include_str!("../assets/folk/byeotnwi-walk.txt")), (Act::Kneel, include_str!("../assets/folk/byeotnwi-kneel.txt")), (Act::Ladle, include_str!("../assets/folk/byeotnwi-ladle.txt")), (Act::Bind, include_str!("../assets/folk/byeotnwi-bind.txt"))],
    },
    Kin {
        who: Who::Greng,
        high: 1.4,
        shade: 2.6,
        lids: false,
        gaze: 0.87,
        sways: GRENG,
        acts: &[
            (Act::Walk, include_str!("../assets/folk/greng-walk.txt")),
            (Act::Kneel, include_str!("../assets/folk/greng-kneel.txt")),
            (Act::Measure, include_str!("../assets/folk/greng-measure.txt")),
            (Act::Stamp, include_str!("../assets/folk/greng-stamp.txt")),
            (Act::Pull, include_str!("../assets/folk/greng-pull.txt")),
            (Act::Sit, include_str!("../assets/folk/greng-sit.txt")),
        ],
    },
    // 걸터앉는 자세는 글이 아니라 싸우는 몸의 표(`neosae_moves::PERCH`)다.
    Kin { who: Who::Neosae, high: 1.8, shade: 2.6, lids: false, gaze: 0.87, sways: crate::neosae_moves::SWAYS, acts: &[] },
];

/// 사람의 모형과 그 도형들. 너새는 보스로 늘 올려 두는 묶음에 있어 `PACKS`에 없다.
fn model(who: Who) -> (&'static [u8], Vec<Shape>) {
    if who == Who::Neosae { (shapes::NEOSAE, crate::neosae::BODY.to_vec()) } else { (PACKS[who as usize][0].0, PACKS[who as usize][0].1.iter().map(|p| p.0).collect()) }
}

const SEOGI: &[Sway] = &[
    Sway { bone: "Tail1", tip: [0.01, -0.06, 0.05], stiff: 90.0, damp: 8.0, most: 9.0 },
    Sway { bone: "Tail2", tip: [0.0, -0.09, -0.01], stiff: 90.0, damp: 8.0, most: 9.0 },
    Sway { bone: "Tail3", tip: [0.0, -0.13, -0.02], stiff: 90.0, damp: 8.0, most: 9.0 },
    Sway { bone: "Cape1", tip: [0.0, -0.11, 0.03], stiff: 80.0, damp: 8.0, most: 10.0 },
    Sway { bone: "Cape2", tip: [0.0, -0.12, 0.03], stiff: 80.0, damp: 8.0, most: 10.0 },
    Sway { bone: "CapeR", tip: [0.05, -0.2, 0.0], stiff: 80.0, damp: 8.0, most: 10.0 },
    Sway { bone: "CapeL", tip: [-0.05, -0.2, 0.0], stiff: 80.0, damp: 8.0, most: 10.0 },
    Sway { bone: "CoatR1", tip: [0.07, -0.27, -0.02], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "CoatR2", tip: [0.03, -0.2, 0.0], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "CoatL1", tip: [-0.07, -0.27, 0.0], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "CoatL2", tip: [-0.03, -0.2, 0.0], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "CoatB1", tip: [0.0, -0.24, 0.06], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "CoatB2", tip: [0.0, -0.2, 0.03], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "Box", tip: [0.0, -0.15, 0.05], stiff: 120.0, damp: 10.0, most: 4.0 },
];
const JANGYEO: &[Sway] = &[
    Sway { bone: "HairR", tip: [0.02, -0.12, 0.0], stiff: 90.0, damp: 8.0, most: 14.0 },
    Sway { bone: "HairL", tip: [-0.02, -0.12, 0.0], stiff: 90.0, damp: 8.0, most: 14.0 },
    Sway { bone: "HairB", tip: [0.0, -0.12, 0.04], stiff: 90.0, damp: 8.0, most: 14.0 },
    Sway { bone: "Cape1", tip: [-0.01, -0.2, 0.03], stiff: 80.0, damp: 8.0, most: 10.0 },
    Sway { bone: "Cape2", tip: [0.0, -0.25, 0.03], stiff: 80.0, damp: 8.0, most: 10.0 },
    Sway { bone: "CapeF", tip: [0.0, -0.2, -0.02], stiff: 80.0, damp: 8.0, most: 10.0 },
    Sway { bone: "CoatR", tip: [0.03, -0.3, 0.0], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "BackR", tip: [0.03, -0.3, 0.05], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "CoatL", tip: [-0.03, -0.3, 0.0], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "BackL", tip: [-0.03, -0.3, 0.05], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "Ring", tip: [-0.03, -0.11, -0.03], stiff: 60.0, damp: 3.0, most: 18.0 },
    Sway { bone: "Key", tip: [0.0, -0.1, 0.0], stiff: 60.0, damp: 3.0, most: 18.0 },
];
pub const DANGMOK: &[Sway] = &[
    Sway { bone: "Beard", tip: [0.0, -0.3, -0.05], stiff: 90.0, damp: 8.0, most: 14.0 },
    Sway { bone: "Mane1", tip: [0.0, -0.23, 0.13], stiff: 90.0, damp: 8.0, most: 14.0 },
    Sway { bone: "Mane2", tip: [0.0, -0.3, 0.05], stiff: 90.0, damp: 8.0, most: 14.0 },
    Sway { bone: "TongueR", tip: [-0.01, -0.5, 0.01], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "Tongue2R", tip: [0.0, -0.4, 0.0], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "TongueL", tip: [0.0, -0.55, 0.03], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "Tongue2L", tip: [0.0, -0.4, 0.0], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "LapR", tip: [0.0, -0.6, 0.05], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "LapL", tip: [-0.09, -0.71, 0.08], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "LapL2", tip: [0.0, -0.4, 0.03], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "Clapper", tip: [0.0, -0.3, 0.0], stiff: 60.0, damp: 3.0, most: 18.0 },
    Sway { bone: "Tail1", tip: [-0.03, -0.32, 0.09], stiff: 90.0, damp: 9.0, most: 8.0 },
    Sway { bone: "Tail2", tip: [-0.12, -0.31, 0.06], stiff: 90.0, damp: 9.0, most: 8.0 },
    Sway { bone: "Tail3", tip: [-0.2, -0.22, 0.12], stiff: 90.0, damp: 9.0, most: 8.0 },
    Sway { bone: "Tail4", tip: [-0.26, -0.11, 0.1], stiff: 90.0, damp: 9.0, most: 8.0 },
    Sway { bone: "Tail5", tip: [-0.22, 0.01, 0.17], stiff: 90.0, damp: 9.0, most: 8.0 },
    Sway { bone: "Tail6", tip: [-0.2, 0.0, 0.15], stiff: 90.0, damp: 9.0, most: 8.0 },
];
pub const BYEOTNWI: &[Sway] = &[
    Sway { bone: "HairR1", tip: [0.0, -0.31, -0.15], stiff: 90.0, damp: 8.0, most: 14.0 },
    Sway { bone: "HairR2", tip: [0.0, -0.3, -0.05], stiff: 90.0, damp: 8.0, most: 14.0 },
    Sway { bone: "HairL1", tip: [-0.01, -0.31, -0.2], stiff: 90.0, damp: 8.0, most: 14.0 },
    Sway { bone: "HairL2", tip: [0.0, -0.3, -0.05], stiff: 90.0, damp: 8.0, most: 14.0 },
    Sway { bone: "HairB1", tip: [0.0, -0.37, 0.05], stiff: 90.0, damp: 8.0, most: 7.0 },
    Sway { bone: "HairB2", tip: [0.0, -0.43, -0.01], stiff: 90.0, damp: 8.0, most: 7.0 },
    Sway { bone: "HairB3", tip: [0.0, -0.43, -0.01], stiff: 90.0, damp: 8.0, most: 7.0 },
    Sway { bone: "HairB4", tip: [0.0, -0.4, 0.0], stiff: 90.0, damp: 8.0, most: 7.0 },
    Sway { bone: "Panel1", tip: [0.0, -0.74, -0.06], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "Panel2", tip: [0.0, -0.5, 0.0], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "SleeveR1", tip: [-0.05, -0.57, 0.15], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "SleeveR2", tip: [-0.02, -0.51, 0.03], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "SleeveR3", tip: [0.0, -0.4, 0.03], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "SleeveL1", tip: [0.02, -0.54, 0.05], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "SleeveL2", tip: [0.03, -0.51, 0.07], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "SleeveL3", tip: [0.0, -0.4, 0.03], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "SkirtR1", tip: [0.11, -0.62, -0.1], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "SkirtR2", tip: [0.0, -0.6, 0.0], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "TrainR1", tip: [0.19, -0.59, 0.14], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "TrainR2", tip: [0.1, -0.62, 0.2], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "TrainR3", tip: [0.0, -0.5, 0.15], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "SkirtL1", tip: [-0.19, -0.62, -0.05], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "SkirtL2", tip: [0.0, -0.6, 0.0], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "TrainL1", tip: [-0.19, -0.59, 0.16], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "TrainL2", tip: [-0.14, -0.62, 0.19], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "TrainL3", tip: [0.0, -0.5, 0.15], stiff: 80.0, damp: 7.0, most: 12.0 },
    Sway { bone: "Lamp", tip: [0.0, -0.25, 0.0], stiff: 60.0, damp: 3.0, most: 18.0 },
];
/// 그렝이의 넝마와 앞치마, 등에 진 돌짐, 짐 끝에 걸린 등과 허리의 도르래.
pub const GRENG: &[Sway] = &[
    Sway { bone: "Cape1", tip: [0.0, -0.78, 0.11], stiff: 70.0, damp: 7.0, most: 12.0 },
    Sway { bone: "Cape2", tip: [0.0, -0.59, 0.0], stiff: 70.0, damp: 7.0, most: 12.0 },
    Sway { bone: "Cape3", tip: [0.0, -0.5, 0.0], stiff: 70.0, damp: 7.0, most: 12.0 },
    Sway { bone: "SideR1", tip: [0.04, -0.7, 0.0], stiff: 70.0, damp: 7.0, most: 10.0 },
    Sway { bone: "SideR2", tip: [0.0, -0.6, 0.0], stiff: 70.0, damp: 7.0, most: 10.0 },
    Sway { bone: "SideL1", tip: [-0.06, -0.71, 0.0], stiff: 70.0, damp: 7.0, most: 10.0 },
    Sway { bone: "SideL2", tip: [0.0, -0.6, 0.0], stiff: 70.0, damp: 7.0, most: 10.0 },
    Sway { bone: "ApronR1", tip: [0.04, -0.69, -0.03], stiff: 90.0, damp: 8.0, most: 8.0 },
    Sway { bone: "ApronR2", tip: [0.0, -0.55, 0.0], stiff: 90.0, damp: 8.0, most: 8.0 },
    Sway { bone: "ApronL1", tip: [-0.04, -0.69, -0.03], stiff: 90.0, damp: 8.0, most: 8.0 },
    Sway { bone: "ApronL2", tip: [0.0, -0.55, 0.0], stiff: 90.0, damp: 8.0, most: 8.0 },
    Sway { bone: "SkirtR", tip: [0.08, -0.78, -0.16], stiff: 90.0, damp: 8.0, most: 8.0 },
    Sway { bone: "Skirt2R", tip: [0.0, -0.6, 0.0], stiff: 90.0, damp: 8.0, most: 8.0 },
    Sway { bone: "SkirtL", tip: [-0.06, -0.78, -0.16], stiff: 90.0, damp: 8.0, most: 8.0 },
    Sway { bone: "Skirt2L", tip: [0.0, -0.6, 0.0], stiff: 90.0, damp: 8.0, most: 8.0 },
    Sway { bone: "Load", tip: [0.0, 0.5, 0.25], stiff: 260.0, damp: 16.0, most: 3.0 },
    Sway { bone: "Lamp", tip: [0.0, -0.35, 0.0], stiff: 60.0, damp: 2.5, most: 24.0 },
    Sway { bone: "Pulley", tip: [0.0, -0.35, 0.0], stiff: 60.0, damp: 3.0, most: 18.0 },
];
/// 자세가 바뀔 때 섞는 틱. 허리를 굽히고 무릎을 꿇는 것은 더 천천히 한다.
const FADE: u32 = 18;
const SLOW: u32 = 30;
/// 고개를 돌려 보는 거리(m)와, 고개를 들고 숙이는 한계(라디안). `BEHIND`보다 뒤는 보지 않는다.
const SIGHT: f32 = 9.0;
const NOD: f32 = 0.21;
const BEHIND: f32 = 1.92;

/// 한 번 읽어 함께 쓰는 뼈대와 자세.
pub struct Kit {
    pub bones: Bones,
    acts: Vec<(Act, Pose)>,
    /// 왼발과 오른발을 앞에 둔 순간의 윗몸과 옷자락. 다리는 `walk`가 걸음마다 새로 놓는다.
    pub gait: Option<[Pose; 2]>,
}

pub fn kit(who: Who) -> &'static Kit {
    static KITS: [OnceLock<Kit>; CAST.len()] = [const { OnceLock::new() }; CAST.len()];
    KITS[who as usize].get_or_init(|| {
        let bones = Bones::load(model(who).0, &format!("{who:?}"));
        let acts = CAST[who as usize].acts;
        let gait = acts.iter().find(|a| a.0 == Act::Walk).map(|(_, text)| [read(&bones, text, |name, by| (!strides(name)).then(|| (name.to_owned(), by))), read(&bones, text, |name, by| (!strides(name)).then(|| across(name, by)))]);
        // 말하는 동안의 턱은 `step`이 움직인다.
        let mut acts: Vec<_> = acts.iter().filter(|a| a.0 != Act::Walk).map(|&(act, text)| (act, read(&bones, text, |name, by| (act != Act::Talk || name != "Jaw").then(|| (name.to_owned(), by))))).collect();
        if who == Who::Neosae {
            let mut h = Hands { bones: &bones, pose: bones.rest(), rates: [0.0; 2] };
            strike(&mut h, [0.0; 3], |_| (&PERCH, 0.0));
            acts.push((Act::Sit, h.pose));
        }
        Kit { bones, acts, gait }
    })
}

/// 자세 표를 읽는다. `reachR`과 `reachL`은 앞의 줄들로 몸을 굽힌 뒤 그 손목을 모형의 자리로 뻗고, `palmR`과 `palmL`은 그 손을 모형의 축에서 돌려 놓는다. `keep`은 줄마다 관절과 값을 고치거나 버린다.
pub fn read(bones: &Bones, text: &str, keep: impl Fn(&str, Vec3) -> Option<(String, Vec3)>) -> Pose {
    let mut h = Hands { bones, pose: bones.rest(), rates: [0.0; 2] };
    for line in text.lines() {
        let mut words = line.split_whitespace();
        let name = words.next().expect("관절의 이름");
        let by: Vec<f32> = words.map(|v| v.parse().expect("자세 표의 숫자")).collect();
        let Some((name, by)) = keep(name, Vec3::from_slice(&by)) else { continue };
        if let Some(side) = name.strip_prefix("reach") {
            arm(&mut h, side, by);
            continue;
        }
        if let Some(side) = name.strip_prefix("palm") {
            let turn = facing(&h, &format!("Fore{side}")).inverse() * Quat::from_euler(EulerRot::XYZ, by.x.to_radians(), by.y.to_radians(), by.z.to_radians());
            spin(&mut h, &format!("Hand{side}"), turn);
            continue;
        }
        match name.strip_suffix('+') {
            Some(joint) => h.shift(joint, by.x, by.y, by.z),
            None if name == "shift" => h.shift("Hips", by.x, by.y, by.z),
            None => h.turn(&name, by.x, by.y, by.z),
        }
    }
    h.pose
}

/// 국자나 부목을 든 손에는 자도 등도 없고, 잔을 두 손으로 든 서기는 장부를 내려놓았다.
fn away(act: Act) -> &'static [Shape] {
    match act {
        Act::Ladle | Act::Bind => &[Shape::ByeotnwiStaff, Shape::ByeotnwiLamp, Shape::ByeotnwiRing],
        Act::Cup | Act::Sip => &[Shape::SeogiLedger],
        _ => &[],
    }
}

/// 부목을 매는 손이 팔 둘레의 맨 오른쪽에서 위를 넘어 왼쪽까지 갔다 오는 길(m). 자세 표의 손은 그 한가운데 팔의 줄기에 있다.
fn wind(clock: f32) -> Vec3 {
    let (up, side) = (FRAC_PI_2 * (clock * 2.6).sin()).sin_cos();
    Vec3::new(0.15 * up, 0.13 * side, 0.0)
}

/// `side`의 손목을 모형의 자리 `to`에 둔다. 팔꿈치는 아래로 처진다.
fn arm(h: &mut Hands, side: &str, to: Vec3) {
    let name = |stem: &str| format!("{stem}{side}");
    bend(h, "Chest", [&name("Clav"), &name("Arm"), &name("Elbow"), &name("Fore")], &name("Hand"), to, Vec3::new(0.0, 1.0, -0.4), 1.0);
}

/// `walk`가 걸음마다 새로 놓는 것.
fn strides(name: &str) -> bool {
    ["shift", "Thigh", "Shin", "Foot", "Toes", "Seat", "Knee"].iter().any(|stem| name.starts_with(stem))
}

/// 다른 발을 앞에 둔 순간으로 뒤집는다. 다리를 덮는 자락은 좌우를 맞바꾸고 몸통은 반대로 틀며, 든 것이 흔들리지 않게 손은 그대로 둔다.
fn across(name: &str, by: Vec3) -> (String, Vec3) {
    let mirror = by * Vec3::new(1.0, -1.0, -1.0);
    if let Some((stem, rest)) = ["Coat", "Back", "Tasset", "Skirt", "Train"].iter().find_map(|stem| Some((stem, name.strip_prefix(stem)?))) {
        // 뒤 가운데의 자락에는 짝이 없다.
        return match rest.split_at(1) {
            ("R", n) => (format!("{stem}L{n}"), mirror),
            ("L", n) => (format!("{stem}R{n}"), mirror),
            _ => (name.to_owned(), mirror),
        };
    }
    match name {
        "Hips" | "Spine" | "Chest" | "Neck" | "Head" => (name.to_owned(), mirror),
        "ArmR" | "ArmL" | "ClavR" | "ClavL" => (name.to_owned(), by * Vec3::new(-1.0, 1.0, 1.0)),
        _ => (name.to_owned(), by),
    }
}

/// 발이 땅에 닿아 있는 몫.
const CONTACT: f32 = 0.62;
/// 걸음의 어디쯤에서 발끝을 든 각도(도). 뒤꿈치부터 딛고 발끝으로 민다.
const ROLL: &[Key] = &[k(0.0, 14.0, 0.0, 0.0), k(0.1, 0.0, 0.0, 0.0), k(0.36, 0.0, 0.0, 0.0), k(0.62, -34.0, 0.0, 0.0), k(0.8, -14.0, 0.0, 0.0), k(1.0, 14.0, 0.0, 0.0)];

/// 걷는 동안 골반이 낮아지는 몫. 더 높으면 뻗은 발이 정강이에서 떨어지고, 더 낮으면 무릎을 굽히고 살금살금 걷는다.
const LOW: f32 = 0.012;

/// `far`m를 걸은 순간의 자세. 나아간 거리로만 걸음을 넘겨 발이 미끄러지지 않는다.
pub fn walk(kit: &Kit, [left, right]: &[Pose; 2], far: f32) -> Pose {
    let bones = &kit.bones;
    let rest = bones.place(&bones.rest());
    let at = |name: &str| rest[bones.find(name)].w_axis.truncate();
    let long = at("Hips").y - at("FootR").y;
    // 두 걸음에 나아가는 거리.
    let pace = long * 1.05;
    let phase = far / pace;
    let mut h = Hands { bones, pose: right.mix(left, 0.5 + 0.5 * (phase * TAU).cos()), rates: [0.0; 2] };
    // 두 발을 다 디뎠을 때 몸이 가장 낮다.
    h.shift("Hips", 0.0, -LOW * long - 0.012 * long * (phase * TAU * 2.0).cos(), 0.0);
    for (side, late) in [("L", 0.0), ("R", 0.5)] {
        let name = |stem: &str| format!("{stem}{side}");
        let (hip, ankle, ball) = (at(&name("Thigh")), at(&name("Foot")), at(&name("Toes")));
        let p = (phase + late).rem_euclid(1.0);
        let (z, lift) = step(p, CONTACT, pace);
        let roll = sample(ROLL, p).x;
        // 서 있을 때는 짝다리라, 걷는 발은 골반 밑으로 모은다.
        let by = Vec3::new(hip.x * 1.1 - ankle.x, lift * 0.07 * long, hip.z - ankle.z + z);
        // 뒤꿈치를 들면 발끝이, 발끝을 들면 뒤꿈치가 땅에 남는다.
        let pivot = if roll < 0.0 { ball } else { ankle + (ankle - ball) * 0.4 }.with_y(ball.y);
        let to = pivot + by + Quat::from_rotation_x(roll.to_radians()) * (ankle - pivot);
        bend(&mut h, "Hips", [&name("Seat"), &name("Thigh"), &name("Knee"), &name("Shin")], &name("Foot"), to, (ball - ankle).with_y(0.0), -1.0);
        h.turn(&name("Foot"), roll, 0.0, 0.0);
        h.plant(&name("Foot"), ankle, to - ankle, 1.0);
        h.turn(&name("Toes"), -roll.min(0.0), 0.0, 0.0);
    }
    h.pose
}

#[derive(Clone)]
struct Frame {
    pose: Pose,
    yaw: f32,
    feet: Vec3,
}

/// 한 사람의 동작 상태. 규칙(sim)에는 영향을 주지 않는다.
struct Actor {
    act: (Act, u32),
    /// 늘 흐르는 초. 사람마다 다른 때에서 시작해 함께 숨 쉬지 않는다.
    clock: f32,
    /// 섞기 시작한 자세, 남은 틱과 섞는 길이, 고개와 출렁임을 더하기 전의 지금 자세.
    from: Pose,
    fade: (u32, u32),
    steady: Pose,
    tips: Vec<(Vec3, Vec3)>,
    /// 걷는 정도와 걸은 거리(m).
    run: f32,
    stride: f32,
    /// 고개를 돌리고 든 각도(라디안).
    gaze: Vec2,
    /// 입을 움직이는 정도.
    voice: f32,
    now: Frame,
    before: Frame,
}

impl Actor {
    fn new(s: &Stand) -> Self {
        let pose = kit(s.who).bones.rest();
        let now = Frame { pose: pose.clone(), yaw: yaw(s.facing), feet: s.feet };
        let mut a = Self { act: (s.pose, s.since), clock: s.who as u32 as f32 * 1.3, from: pose.clone(), fade: (0, 1), steady: pose, tips: vec![], run: 0.0, stride: 0.0, gaze: Vec2::ZERO, voice: 0.0, now: now.clone(), before: now };
        // 나올 때부터 그 자세로 서 있다.
        a.step(s, None, false, &|_, _| None);
        a.before = a.now.clone();
        a
    }

    /// `face`는 바라볼 얼굴이고, `speaking`이면 말하는 중이다. `grasp`는 선 자리와 몸의 각에서 두 손이 잡을 데를 준다.
    fn step(&mut self, s: &Stand, face: Option<Vec3>, speaking: bool, grasp: &dyn Fn(Vec3, f32) -> Option<Hold>) {
        let (kin, kit) = (&CAST[s.who as usize], kit(s.who));
        let bones = &kit.bones;
        self.clock += DT;
        let moved = (s.feet - self.now.feet).with_y(0.0).length();
        let far = s.feet.distance(self.now.feet) > JUMP;
        let left = around(self.now.yaw, yaw(s.facing));
        let heading = self.now.yaw + if far { left } else { (left * 0.25).clamp(-SPIN, SPIN) };
        if self.act != (s.pose, s.since) {
            let long = if [s.pose, self.act.0].iter().any(|a| matches!(a, Act::Bow | Act::Kneel | Act::Bind)) { SLOW } else { FADE };
            (self.act, self.from, self.fade) = ((s.pose, s.since), self.steady.clone(), (long, long));
        }
        if far {
            self.fade.0 = 0;
        } else {
            self.stride += moved;
        }
        // 걷는 자세여도 멈춰 있으면 두 발을 모으고 선다.
        self.run += (f32::from(u8::from(s.pose == Act::Walk && moved > 0.002 && !far)) - self.run) * 0.15;
        self.voice += (f32::from(u8::from(speaking)) - self.voice) * 0.25;

        let pose = match &kit.gait {
            Some(gait) if s.pose == Act::Walk => bones.rest().mix(&walk(kit, gait, self.stride), self.run),
            _ => kit.acts.iter().find(|a| a.0 == s.pose).map_or_else(|| bones.rest(), |a| a.1.clone()),
        };
        let mut h = Hands { bones, pose, rates: [0.0; 2] };
        let c = self.clock;
        let b = (c * 1.6).sin();
        h.size("Chest", 1.0 + b * 0.004, 1.0 + b * 0.006, 1.0 + b * 0.008);
        h.turn("Chest", b * 0.4, 0.0, 0.0);
        h.turn("Head", -b * 0.4 + 1.5 * self.voice * (c * 2.1).sin(), 2.0 * self.voice * (c * 1.3).sin(), 0.0);
        // 음절과 낱말의 빠르기가 겹쳐 입이 고르게 뻐끔거리지 않는다.
        if kin.who != Who::Neosae {
            h.turn("Jaw", -self.voice * (1.5 + 5.0 * (0.5 + 0.5 * (c * 17.0).sin()) * (0.5 + 0.5 * (c * 6.3 + 1.0).sin())), 0.0, 0.0);
        }
        if kin.lids {
            let shut = (1.0 - (c % 3.7 - 0.1).abs() / 0.1).clamp(0.0, 1.0);
            h.turn("LidR", -19.0 * shut, 0.0, 0.0);
            h.turn("LidL", -19.0 * shut, 0.0, 0.0);
        }
        if s.pose == Act::Bind {
            // 오른손은 무명을 팔 위로 넘겼다가 되감아 당기고, 왼손은 밑에서 받친 채 따라 조금 돈다.
            let at = h.place("HandR").w_axis.truncate();
            for bone in ["ClavR", "ArmR", "ElbowR", "ForeR"] {
                let turned = h.turned(bone);
                spin(&mut h, bone, turned.inverse());
            }
            arm(&mut h, "R", at + wind(c));
        }
        if self.fade.0 > 0 {
            self.fade.0 -= 1;
            let t = 1.0 - self.fade.0 as f32 / self.fade.1 as f32;
            h.pose = self.from.mix(&h.pose, t * t * (3.0 - 2.0 * t));
        }
        self.steady = h.pose.clone();

        let root = Mat4::from_rotation_translation(Quat::from_rotation_y(heading), s.feet + Vec3::Y * kin.high);
        if let Some(held) = grasp(s.feet, heading) {
            h.turn("Spine", -11.0 * held.lean, 0.0, 0.0);
            h.turn("Chest", -6.0 * held.lean, 0.0, 0.0);
            for (side, hand) in ["R", "L"].into_iter().zip(held.hands) {
                let Some((at, much)) = hand else { continue };
                let wrist = h.place(&format!("Hand{side}")).w_axis.truncate();
                arm(&mut h, side, wrist.lerp(root.inverse().transform_point3(at), much));
            }
        }
        let eyes = root.transform_point3(h.place("Head").w_axis.truncate());
        let aim = face.filter(|_| matches!(s.pose, Act::Look | Act::Ladle)).map(|p| p - eyes).filter(|to| to.length() < SIGHT).map_or(Vec2::ZERO, |to| {
            let side = around(heading, yaw(to));
            if side.abs() > BEHIND { Vec2::ZERO } else { Vec2::new(side.clamp(-kin.gaze, kin.gaze), to.y.atan2(to.with_y(0.0).length()).clamp(-NOD, NOD)) }
        });
        self.gaze += (aim - self.gaze) * 0.12;
        let turn = self.gaze * 1f32.to_degrees();
        for (joint, part) in [("Neck", 0.38), ("Head", 0.62)] {
            h.turn(joint, turn.y * part, turn.x * part, 0.0);
        }
        if kin.who == Who::Byeotnwi {
            // 가슴까지 늘어진 앞머리는 고개를 다 따라 돌지 않고 제자리에 처진다.
            for lock in ["HairR1", "HairL1"] {
                h.turn(lock, -turn.y, -turn.x * 0.8, 0.0);
            }
        }
        trail(bones, kin.sways, &mut h.pose, root, &mut self.tips, far);
        self.before = std::mem::replace(&mut self.now, Frame { pose: h.pose, yaw: heading, feet: s.feet });
        if far {
            self.before = self.now.clone();
        }
    }

    /// 두 틱 사이의 `t`의 모습. `high`는 `Kin::high`다.
    fn look(&self, who: Who, t: f32) -> Look<'static> {
        let (a, b) = (&self.before, &self.now);
        let at = a.feet.lerp(b.feet, t) + Vec3::Y * CAST[who as usize].high;
        Look::new(&kit(who).bones, &a.pose.mix(&b.pose, t), [0.0; 2], Mat4::from_rotation_translation(Quat::from_rotation_y(a.yaw + (b.yaw - a.yaw) * t), at))
    }

    /// 볕뉘가 든 자에 매단 등불의 불꽃.
    fn flame(&self, t: f32) -> Vec3 {
        let look = self.look(Who::Byeotnwi, t);
        (look.model * look.skin[kit(Who::Byeotnwi).bones.find("Lamp")]).transform_point3(Vec3::new(1.237, 1.505, -0.502))
    }

    /// `covered`면 볕뉘의 등에 덮개가 씌워져 있다.
    fn draw(&self, who: Who, s: &mut Stage, (t, covered): (f32, bool)) {
        let shapes = model(who).1;
        let look = self.look(who, t);
        let away = away(self.act.0);
        let shapes: Vec<Shape> = shapes.into_iter().filter(|s| !away.contains(s)).collect();
        look.coat(s, &shapes, Vec3::ONE, (PLAIN, DRY));
        if matches!(self.act.0, Act::Ladle | Act::Bind) {
            return;
        }
        if who == Who::Byeotnwi && covered {
            crate::well::hood(s.out, self.flame(t), Quat::IDENTITY, 0.42);
        } else if who == Who::Byeotnwi {
            fx::sprite(s.out, self.flame(t), 0.42, (hex(0xffb060), 0.55), (0, 0.0, 0.0));
        }
    }
}

/// 지금 층에 나온 사람들의 동작.
#[derive(Default)]
pub struct Folk {
    actors: [Option<Actor>; CAST.len()],
    place: Option<Place>,
    /// 이 층에서 올려 둘 묶음과, 이미 그릴 수 있는 묶음.
    pub wanted: [bool; PACKS.len()],
    pub ready: [bool; PACKS.len()],
}

impl Folk {
    /// 규칙이 한 틱 나아간 뒤와, 대화로 멈춘 동안 틱마다 부른다.
    pub fn tick(&mut self, world: &World) {
        if self.place != Some(world.place()) {
            *self = Self { place: Some(world.place()), ..Self::default() };
            // 이 층의 첫 장면에 서 있는 사람은 층에 들어서며 미리 부른다.
            self.wanted[Who::Seogi as usize] = world.place().remade();
            self.wanted[LAMPS] = world.place().remade();
            self.wanted[BELFRY] = world.place() == Place::Belfry;
            self.wanted[GLASS] = matches!(world.place(), Place::Glass | Place::Keep | Place::Steeple | Place::Summit);
            // 첨탑의 싸움에서는 그렝이의 턱이 솟는다.
            self.wanted[KEEP] = matches!(world.place(), Place::Keep | Place::Steeple | Place::Summit);
            self.wanted[STEEPLE] = matches!(world.place(), Place::Steeple | Place::Summit);
            self.wanted[SUMMIT] = world.place() == Place::Summit;
            // 당목은 종탑의 보스이고, 숙소의 놋쇠도 그 몸이다. 첨탑에서는 볕뉘가 그의 망치와 그렝이의 곱자를 든다.
            self.wanted[Who::Dangmok as usize] = matches!(world.place(), Place::Belfry | Place::Steeple) || world.place() == Place::Well && world.party.cleared.contains(&Place::Belfry);
            self.wanted[Who::Greng as usize] = matches!(world.place(), Place::Keep | Place::Steeple | Place::Summit) || world.place() == Place::Well && world.party.cleared.contains(&Place::Keep);
            self.wanted[Who::Byeotnwi as usize] = matches!(world.place(), Place::Steeple | Place::Summit) || world.place() == Place::Well && world.party.cleared.contains(&Place::Steeple);
        }
        for (kin, slot) in CAST.iter().zip(&mut self.actors) {
            let Some(s) = world.folk.iter().find(|s| s.who == kin.who) else {
                *slot = None;
                continue;
            };
            if kin.who != Who::Neosae {
                self.wanted[kin.who as usize] = true;
            }
            let faces = world.players.iter().flatten().filter(|p| p.active()).map(|p| p.pos + Vec3::Y * 0.45);
            let face = faces.min_by(|a, b| a.distance(s.feet).total_cmp(&b.distance(s.feet)));
            let speaking = s.pose == Act::Talk && world.talk.as_ref().is_none_or(|t| t.wait == 0 && !t.typed());
            slot.get_or_insert_with(|| Actor::new(s)).step(s, face, speaking, &|feet, yaw| hold(world, s.who, feet, yaw));
        }
    }

    fn ready(&self, who: Who) -> bool {
        who == Who::Neosae || self.ready[who as usize]
    }

    /// `who`가 `side`(`R`이나 `L`) 손으로 가는 것을 집는 자리.
    pub fn pinch(&self, who: Who, side: &str, t: f32) -> Option<Vec3> {
        let a = self.actors[who as usize].as_ref().filter(|_| self.ready(who))?;
        let (bones, look) = (&kit(who).bones, a.look(who, t));
        let rest = bones.place(&bones.rest());
        let at = |name: &str| { let n = bones.find(name); (look.model * look.skin[n]).transform_point3(rest[n].w_axis.truncate()) };
        Some(at(&format!("Curl{side}")).midpoint(at(&format!("Thumb{side}"))))
    }

    /// 식구가 지금 그려지는 발의 자리와 몸의 각.
    pub fn stands(&self, who: Who, t: f32) -> Option<(Vec3, f32)> {
        self.actors[who as usize].as_ref().map(|a| (a.before.feet.lerp(a.now.feet, t), a.before.yaw + (a.now.yaw - a.before.yaw) * t))
    }

    /// 식구가 든 등불이 내는 빛.
    pub fn lights(&self, t: f32) -> impl Iterator<Item = Lamp> + '_ {
        let who = Who::Byeotnwi;
        self.actors[who as usize].iter().filter(move |_| self.ready[who as usize]).filter(|_| !matches!(self.place, Some(Place::Well | Place::Summit))).map(move |a| Lamp { at: a.flame(t), radius: 4.5, color: hex(0xffb060) * 1.2, seed: 5.1 })
    }

    pub fn draw(&self, s: &mut Stage, world: &World, t: f32) {
        for (kin, actor) in CAST.iter().zip(&self.actors) {
            if let Some(a) = actor.as_ref().filter(|_| self.ready(kin.who)) {
                shadow(s.out, world, a.before.feet.lerp(a.now.feet, t) + Vec3::Y * kin.high, kin.shade);
                let first = s.out.len();
                a.draw(kin.who, s, (t, world.place() == Place::Well));
                if world.place() == Place::Summit {
                    // 마감돌이 놓인 뒤라 켜진 등은 없다. 볕뉘와 그렝이는 자를 내려놓고 두 손을 비웠다.
                    let away = |i: &crate::render::Instance| [Shape::ByeotnwiStaff, Shape::ByeotnwiLamp, Shape::ByeotnwiRing, Shape::GrengSquare, Shape::GrengLampGlow].iter().any(|s| *s as u32 == i.shape) || i.material == crate::render::SPRITE && kin.who == Who::Byeotnwi;
                    let drawn = s.out.split_off(first);
                    s.out.extend(drawn.into_iter().filter(|i| !away(i)));
                }
                if world.place() == Place::Well && world.party.cleared.contains(&Place::Keep) {
                    // 그렝이의 도르래는 두레박에 끼웠고, 장여의 빗장은 바닥의 문 곁에 세워 두었다.
                    // 국자나 덮개를 든 사람의 손에는 늘 쥐던 것이 없다.
                    let busy = world.serving().is_some() || world.asking().is_some() || world.covering().is_some();
                    let away = |shape: u32| [Shape::GrengPulley, Shape::JangyeoBar].iter().any(|s| *s as u32 == shape) || busy && [Shape::JangyeoKey, Shape::SeogiMug, Shape::SeogiLedger].iter().any(|s| *s as u32 == shape);
                    let drawn = s.out.split_off(first);
                    s.out.extend(drawn.into_iter().filter(|i| !away(i.shape)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Instance;
    use crate::shapes::{Meshes, pack, packed};

    const ACTS: [Act; 11] = [Act::Rest, Act::Look, Act::Talk, Act::Walk, Act::Write, Act::Offer, Act::Bow, Act::Kneel, Act::Cup, Act::Sip, Act::Bind];

    fn stand(who: Who, pose: Act, since: u32) -> Stand {
        Stand { who, feet: Vec3::ZERO, facing: Vec3::NEG_Z, pose, since }
    }

    /// 네 사람을 모두 읽고, 뒤에 보스가 쓸 것까지 모든 자세 표의 관절이 뼈대에 있다.
    #[test]
    fn everyone_loads_and_every_named_joint_exists() {
        let mut read_all = 0;
        for kin in &CAST {
            let kit = kit(kin.who);
            for sway in kin.sways {
                kit.bones.find(sway.bone);
            }
            let name = format!("{:?}-", kin.who).to_lowercase();
            for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/folk")).unwrap().map(|f| f.unwrap().path()) {
                if file.file_name().unwrap().to_str().unwrap().starts_with(&name) {
                    read(&kit.bones, &std::fs::read_to_string(&file).unwrap(), |name, by| Some((name.to_owned(), by)));
                    read_all += 1;
                }
            }
        }
        assert_eq!(read_all, 52);
    }

    /// 정점마다 (도형, 딛는 발의 뼈를 따르는지, 지금 자리).
    fn posed(meshes: &Meshes, who: Who, a: &Actor) -> Vec<(Shape, bool, Vec3)> {
        let look = a.look(who, 1.0);
        let names = &kit(who).bones.names;
        model(who).1.into_iter().zip(&meshes.ranges).flat_map(|(shape, r)| {
            let look = &look;
            meshes.vertices[r.start as usize..r.end as usize].iter().map(move |v| {
                let at: Vec3 = v.joints.iter().zip(v.weights).map(|(&j, w)| look.skin[usize::from(j)].transform_point3(v.position) * f32::from(w) / 255.0).sum();
                let sole = v.joints.iter().zip(v.weights).all(|(&j, w)| w == 0 || names[usize::from(j)].starts_with("Foot") || names[usize::from(j)].starts_with("Toes"));
                (shape, sole, look.model.transform_point3(at))
            })
        }).collect()
    }

    /// 어느 자세로 서 있어도, 걷는 동안에도 발은 땅에 닿아 있고 아무것도 땅에 묻히지 않는다.
    #[test]
    fn feet_are_on_the_ground_in_every_pose() {
        let mut wrong = vec![];
        for kin in CAST.iter().filter(|k| k.who != Who::Neosae) {
            let meshes = pack(kin.who as usize);
            let most = if kin.high > 1.0 { 0.06 } else { 0.03 };
            for act in ACTS {
                let mut s = stand(kin.who, act, 0);
                let mut a = Actor::new(&s);
                for n in 0..180 {
                    if act == Act::Walk {
                        s.feet.z -= 0.02 * kin.high.max(1.0);
                    }
                    a.step(&s, None, false, &|_, _| None);
                    if n < 90 || n % 9 > 0 || act != Act::Walk && n > 99 {
                        continue;
                    }
                    let mut all = posed(&meshes, kin.who, &a);
                    all.retain(|v| !away(act).contains(&v.0));
                    assert!(all.iter().all(|v| v.2.is_finite()));
                    let low = |sole: bool| all.iter().filter(|v| v.1 == sole).min_by(|a, b| a.2.y.total_cmp(&b.2.y)).copied().unwrap();
                    let (feet, rest) = (low(true), low(false));
                    if feet.2.y.abs() > most || rest.2.y < -most {
                        wrong.push(format!("{:?} {act:?} {n}: 발 {:.3}, 나머지 {:.3} {:?}", kin.who, feet.2.y, rest.2.y, rest.0));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// 너새는 두 발을 땅에 대고 `SILL` 높이에 걸터앉는다.
    #[test]
    fn neosae_sits_on_a_sill() {
        let mut meshes = shapes::build();
        meshes.ranges = model(Who::Neosae).1.iter().map(|s| meshes.ranges[*s as usize].clone()).collect();
        let s = stand(Who::Neosae, Act::Sit, 0);
        let mut a = Actor::new(&s);
        (0..60).for_each(|_| a.step(&s, None, false, &|_, _| None));
        let all = posed(&meshes, Who::Neosae, &a);
        let low = |on: &dyn Fn(&(Shape, bool, Vec3)) -> bool| all.iter().filter(|v| on(v)).map(|v| v.2.y).fold(f32::MAX, f32::min);
        let (feet, seat) = (low(&|v| v.1), low(&|v| v.0 == Shape::Neosae && v.2.x.abs() < 0.3 && (0.2..0.5).contains(&v.2.z) && v.2.y > 0.8));
        assert!(feet.abs() < 0.06 && (seat - crate::neosae_moves::SILL).abs() < 0.06, "발 {feet}, 앉은 데 {seat}");
    }

    /// 걷는 다리는 늘어나지 않고, 디딘 발은 미끄러지지 않는다.
    #[test]
    fn walking_feet_neither_stretch_nor_slide() {
        for kin in &CAST {
            let kit = kit(kin.who);
            let Some(gait) = &kit.gait else { continue };
            let place = |pose: &Pose, name: &str| kit.bones.place(pose)[kit.bones.find(name)].w_axis.truncate();
            let rest = kit.bones.rest();
            let mut last: Option<[Vec3; 2]> = None;
            for n in 0..240 {
                let far = n as f32 * 0.02;
                let pose = walk(kit, gait, far);
                let now = ["L", "R"].map(|side| {
                    let long = |pose: &Pose| place(pose, &format!("Shin{side}")).distance(place(pose, &format!("Foot{side}")));
                    assert!((long(&pose) / long(&rest) - 1.0).abs() < 0.03, "{:?} {n} {side}: {}", kin.who, long(&pose) / long(&rest));
                    place(&pose, &format!("Toes{side}")) - Vec3::Z * far
                });
                if let Some(last) = last {
                    let slid = now.iter().zip(last).map(|(a, b)| a.distance(b)).fold(f32::MAX, f32::min);
                    assert!(slid < 0.004 * kin.high.max(1.0), "{:?} {n}: {slid}", kin.who);
                }
                last = Some(now);
            }
        }
    }

    /// 자세가 어떻게 바뀌어도 뼈는 한 틱에 튀지 않는다.
    #[test]
    fn a_change_of_pose_does_not_jump() {
        for kin in &CAST {
            let bones = &kit(kin.who).bones;
            for (from, to) in ACTS.iter().flat_map(|a| ACTS.iter().map(move |b| (*a, *b))) {
                let mut a = Actor::new(&stand(kin.who, from, 0));
                let mut last: Option<Vec<Vec3>> = None;
                for t in 0..70u32 {
                    let s = if t < 20 { stand(kin.who, from, 0) } else { stand(kin.who, to, 1) };
                    a.step(&s, Some(Vec3::new(3.0, 1.0, -2.0)), s.pose == Act::Talk, &|_, _| None);
                    let now: Vec<Vec3> = bones.place(&a.now.pose).iter().map(|m| m.w_axis.truncate()).collect();
                    let far = last.map_or(0.0, |last| now.iter().zip(last).map(|(p, q)| p.distance(q)).fold(0.0, f32::max));
                    assert!(far < 0.16 * kin.high.max(1.0), "{:?} {from:?}에서 {to:?} {t}: {far}", kin.who);
                    last = Some(now);
                }
            }
        }
    }

    /// 사람이 왼쪽에 있으면 왼쪽을, 오른쪽에 있으면 오른쪽을 보고, 멀어지면 고개를 되돌린다. 등 뒤는 보지 않는다.
    #[test]
    fn heads_follow_whoever_is_near() {
        for kin in &CAST {
            let s = stand(kin.who, Act::Look, 0);
            let mut a = Actor::new(&s);
            // 얼굴이 향한 쪽의 x. 왼쪽이 -x다.
            let mut see = |face: Vec3| {
                (0..90).for_each(|_| a.step(&s, Some(face), false, &|_, _| None));
                let bones = &kit(kin.who).bones;
                bones.place(&a.now.pose)[bones.find("Head")].transform_vector3(Vec3::NEG_Z).x
            };
            let (left, right) = (see(Vec3::new(-3.0, 1.0, -2.0)), see(Vec3::new(3.0, 1.0, -2.0)));
            assert!(left < -0.3 && right > 0.3, "{:?} {left} {right}", kin.who);
            assert!(see(Vec3::new(0.0, 1.0, -30.0)).abs() < 0.05 && see(Vec3::new(1.0, 1.0, 5.0)).abs() < 0.05, "{:?}", kin.who);
        }
    }

    /// 아무도 없으면 아무것도 부르지 않고, 나온 사람만 부르며, 다 읽기 전에는 그늘도 그리지 않는다.
    #[test]
    fn only_those_on_stage_are_fetched() {
        let mut w = World::new(sim::level::Level::of(Place::Roof));
        let mut folk = Folk::default();
        folk.tick(&w);
        assert_eq!(folk.wanted[..5], [true, false, false, false, false]);
        w.folk.push(stand(Who::Dangmok, Act::Rest, 0));
        folk.tick(&w);
        assert_eq!(folk.wanted[..5], [true, false, true, false, false]);
        let draw = |folk: &Folk| {
            let (mut out, mut bones): (Vec<Instance>, _) = (vec![], vec![]);
            folk.draw(&mut Stage { out: &mut out, bones: &mut bones }, &w, 1.0);
            out.iter().filter_map(|i| packed(i.shape)).map(|p| p.0).collect::<Vec<_>>()
        };
        assert!(draw(&folk).is_empty());
        folk.ready[2] = true;
        assert_eq!(draw(&folk), [2; 6]);
    }
}
