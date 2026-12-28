//! 갈라진 고리: 쉬어 가는 방. 깊은 우물을 두른 길이 둘로 갈라져 서쪽은 솟고 동쪽은 가라앉으며, 서로를 우물 너머로 보면서 반 바퀴를 돈다.
//!
//! 장치도 적도 없다. 누구든 제 길의 끝에 닿으면 두 끝의 도개교가 함께 내려와 북쪽 문 앞에서 만난다.

use glam::{Mat3, Quat, Vec3};

use super::layout::{MEET, PIT, RING, coins, unseen};
use super::slam::{DROPPED, LOOSE};
use crate::camera::{ORBIT, Pose, Shot, View, Way};
use crate::level::{Block, Level, Look, Switch, SwitchKind};
use crate::rooms::bell;
use crate::rpg::Event;
use crate::turn::Motion;
use crate::{Player, World};

pub const MID: Vec3 = Vec3::new(RING + 34.0, 0.0, 0.0);
/// 길의 안쪽과 바깥쪽 반지름.
pub const WIDE: [f32; 2] = [22.0, 34.0];
/// 남쪽 층계참과 북쪽 문 앞의 높이. 서쪽은 여기서 `SWING`만큼 솟았다가, 동쪽은 가라앉았다가 돌아온다.
pub const LEVEL: f32 = 6.0;
const SWING: f32 = 6.0;
/// 남쪽에서 잰 각도(도): 갈라지는 자리, 길의 끝, 도개교가 달린 문 앞의 끝.
pub const ARC: [f32; 3] = [14.0, 146.0, 166.0];
/// 도개교의 길이와 세워 둔 각도(라디안).
pub const LEAF: f32 = 7.4;
/// 비스듬한 길의 끝과 곧은 다리 사이를 메우는 문턱의 길이. 여기 선 사람은 내려오는 다리에 깔리지 않는다.
pub const SILL: f32 = 2.3;
pub const RAISED: f32 = 1.4;
/// 도개교가 내려오는 틱.
const DROP: u32 = 80;
pub const PIECES: usize = 28;

/// `side`(서쪽 -1, 동쪽 1)로 `deg`만큼 돈 자리.
pub fn at(side: f32, deg: f32, r: f32) -> Vec3 {
    let (sin, cos) = deg.to_radians().sin_cos();
    MID + Vec3::new(side * sin * r, height(side, deg), cos * r)
}

fn height(side: f32, deg: f32) -> f32 {
    // 문턱에 걸리지 않게 끝에 닿기 조금 전에 다시 반듯해진다.
    let part = ((deg - ARC[0]) / (ARC[1] - 7.0 - ARC[0])).clamp(0.0, 1.0);
    LEVEL - side * SWING * (part * std::f32::consts::PI).sin()
}

/// 길을 이루는 돌판들: 윗면의 가운데, 기울기, 길이. x가 길을 따라가고 z가 우물의 지름 쪽이다.
pub fn road() -> Vec<(Vec3, Quat, f32)> {
    let [from, to, north] = ARC;
    let step = (to - from) / PIECES as f32;
    let slopes = [-1.0, 1.0].into_iter().flat_map(|side| (0..PIECES).map(move |n| (side, from + step * n as f32, from + step * (n + 1) as f32)));
    let flat = |mid: f32, half: f32| (-3..3).map(move |n| (1.0, mid + half * n as f32 / 3.0, mid + half * (n + 1) as f32 / 3.0));
    slopes.chain(flat(0.0, from)).chain(flat(180.0, 180.0 - north)).map(|(side, a, b)| plate(at(side, a, middle()), at(side, b, middle()), (b - a).to_radians())).collect()
}

fn middle() -> f32 {
    (WIDE[0] + WIDE[1]) / 2.0
}

/// 두 자리를 잇는 돌판. 바깥쪽 가장자리에도 틈이 없게 조금 길다.
fn plate(from: Vec3, to: Vec3, turn: f32) -> (Vec3, Quat, f32) {
    let mid = from.midpoint(to);
    let out = (mid - MID).with_y(0.0).normalize();
    let way = (to - from).normalize();
    let up = way.cross(out) * way.cross(out).y.signum();
    (mid, Quat::from_mat3(&Mat3::from_cols(way, up, way.cross(up))), 2.0 * WIDE[1] * (turn / 2.0).sin() + 0.04)
}

/// 내려온 도개교의 윗면 가운데와 방향. x가 문 앞에서 길 쪽이다.
pub fn leaf(side: f32) -> (Vec3, Quat) {
    let hinge = at(side, ARC[2], middle());
    let way = (at(side, ARC[1], middle()) - hinge).with_y(0.0).normalize();
    (hinge.lerp(at(side, ARC[1], middle()), 0.5), Quat::from_mat3(&Mat3::from_cols(way, Vec3::Y, way.cross(Vec3::Y))))
}

pub(super) fn build(l: &mut Level) {
    for (at, turn, long) in road() {
        l.blocks.push(Block { center: at - turn * Vec3::Y * 0.4, half: Vec3::new(long / 2.0, 0.4, (WIDE[1] - WIDE[0]) / 2.0), rot: turn, look: Look::Stage });
    }
    // 우물 쪽과 벽 쪽의 난간. 위로도 넘지 못해 쉬는 동안 아무도 떨어지지 않는다.
    for r in [WIDE[0] - 0.2, WIDE[1] + 0.2] {
        for n in 0..36 {
            let turn = Quat::from_rotation_y((n as f32 * 10.0 + 5.0).to_radians());
            let half = Vec3::new(r * 5f32.to_radians().tan() + 0.1, 37.0, 0.2);
            l.blocks.push(Block { center: MID + turn * Vec3::Z * r + Vec3::Y * (PIT + 37.0), half, rot: turn, look: Look::Unseen });
        }
    }
    for side in [-1.0, 1.0] {
        let (top, turn) = leaf(side);
        for (off, half) in [(-(LEAF + SILL) / 2.0 - 0.02, Vec3::new(SILL / 2.0, 0.4, 5.8)), ((LEAF + SILL) / 2.0 + 0.02, Vec3::new(SILL / 2.0, 0.4, 5.8)), (0.0, Vec3::new(LEAF / 2.0, 0.2, 5.2))] {
            l.blocks.push(Block { center: top + turn * Vec3::X * off - Vec3::Y * half.y, half, rot: turn, look: Look::Stage });
        }
        let hinge = top - turn * Vec3::X * LEAF / 2.0 - Vec3::Y * 0.2;
        let block = l.blocks.len() - 1;
        let set = l.turning(&[block], Motion::Turn { at: hinge, axis: turn * Vec3::Z, angle: RAISED }, at(side, 130.0, 28.0));
        // 값이 1이면 세워져 있고 0이면 내려와 있다.
        let floor = l.floor_mut();
        (floor.sets[set].value, floor.sets[set].was) = (1.0, 1.0);
        floor.heart.leaves.push(set);
        l.switches.push(Switch { kind: SwitchKind::Landing, ..bell(MEET, at(side, ARC[1] - 4.0, 28.0), None) });
        for deg in [60.0, 100.0] {
            coins(l, at(side, deg, 28.0) + Vec3::Y * 0.8, at(side, deg + 5.0, 28.0) - at(side, deg, 28.0), 3);
        }
        l.add_fruit(at(side, 80.0, 25.0) + Vec3::Y * 0.8, side > 0.0);
    }
    unseen(l, MID + Vec3::new(-36.0, PIT + 74.0, -36.0), MID + Vec3::new(36.0, PIT + 74.4, 36.0));
    l.floor_mut().camps.push(at(1.0, 0.0, 29.0));
    // 저마다 제 길을 비스듬히 뒤에서 보며 돈다. 우물 너머로 짝의 길이 보인다. 헤어지고 만나는 가운데에서는 북쪽을 본다.
    let half = |turn: f32| View::Chase { way: Way::Round { axis: MID, turn }, shot: Shot { back: 13.0, up: 5.5, ahead: 4.0, lens: 60.0, ..ORBIT } };
    let v = |x: f32, y: f32, z: f32| Vec3::new(RING + x, y, z);
    l.zone(v(25.0, -20.0, -36.0), v(43.0, 60.0, 36.0), View::follow(Vec3::NEG_Z));
    l.zone(v(-2.0, -20.0, -36.0), v(34.0, 60.0, 36.0), half(0.72));
    l.zone(v(34.0, -20.0, -36.0), v(70.0, 60.0, 36.0), half(-0.72));
    l.floor_mut().reveals.push((4, View::Fixed(Pose { lens: 68.0, ..Pose::new(v(34.0, 31.0, 33.0), v(34.0, 3.0, -8.0)) })));
    // 길의 끝에 선 사람의 화면에는 제 앞의 다리가 가득 서 있다가 누우며 그 너머의 문을 드러낸다. 우물 위로 눈을 옮기면 석상과 난간이 앞을 막고 사람은 점이 되므로 따로 비추지 않는다.
    l.beat(MEET, 0, View::follow(Vec3::NEG_Z));
}

/// 누구든 길의 끝에 닿으면 두 도개교가 함께 내려온다. 한 번 내려오면 다시 서지 않는다.
pub(super) fn step(w: &mut World) {
    if w.room() != Some(4) {
        return;
    }
    let tick = w.tick;
    let pads: Vec<usize> = (0..w.level.switches.len()).filter(|&s| w.level.switches[s].group == MEET).collect();
    // 끝의 어디에 서든 닿은 것이다. 다리 너머까지 날아가 버린 사람도 마찬가지다.
    let there = |p: &Player| p.active() && p.ground.is_some() && (p.pos.x - MID.x).abs().atan2(p.pos.z).to_degrees() > ARC[1] - 9.0;
    if !w.level.group_on(MEET, tick) && w.players.iter().flatten().any(there) {
        pads.iter().for_each(|&s| w.level.switches[s].on_until = u32::MAX);
    }
    if w.level.group_on(MEET, tick) {
        for (side, set) in [-1.0, 1.0].into_iter().zip(w.level.floor_mut().heart.leaves.clone()) {
            let before = w.level.floor_mut().sets[set].value;
            if before == 0.0 {
                continue;
            }
            // 누울수록 빨라진다. 끝이 한 틱에 0.3m를 넘지 않게 두 배까지만이다.
            let down = w.turn_to(set, 0.0, (DROP as f32 * (0.5 + before / 2.0)) as u32);
            if before == 1.0 && w.level.floor_mut().sets[set].value < 1.0 {
                w.notify(Event::Cue(LOOSE), at(side, ARC[2], middle()) + Vec3::Y * LEAF);
            }
            if down {
                w.notify(Event::Cue(DROPPED), at(side, ARC[1], middle()));
            }
        }
    }
}
