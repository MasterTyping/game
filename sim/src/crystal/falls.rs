//! 계단 폭포. 달빛을 길로 얼려 골짜기를 건너고, 길을 깨어 그 빛으로 문의 눈을 깨우고, 떠다니는 연잎의 거울까지 빛을 따라 돌린다.
//!
//! 첫 골짜기는 뛰어넘어도 된다. 다음 허공은 쏟아지는 폭포가 뜬 몸을 모두 쓸어내려, 언 빛 위로만 지난다.
//! 두 문은 외눈의 얼굴이 문 입이고, 눈에 빛이 닿은 동안만 벌어진다. 누가 지나면 그대로 열려 있어 짝이 갇히지 않는다.

use glam::{Quat, Vec3};

use super::floor::{FALLS, SPANS, at, reach};
use super::light::{self, Lamp};
use super::works;
use crate::camera::{BEHIND, Pose, Shot, View, Way};
use crate::level::{Block, Lesson, Level, Look, Sign, SwitchKind};
use crate::rooms::{Bot, slide};
use crate::rpg::{Element, Event};
use crate::{DT, Input, RADIUS, World};

/// 두 눈이 여는 두 문과, 첫 문을 지난 사람이 켜는 다리. 두 눈은 색이 같다.
pub const EYES: [usize; 2] = [47, 58];
pub const CROSSED: usize = 48;

/// 부채꼴 단의 축과 반지름. 남쪽으로 펼친 것이 셋, 북쪽으로 펼친 것이 셋이고, 북쪽의 뒤 둘은 문 앞이다.
pub const DECK: f32 = 24.0;
pub const BASIN: (Vec3, f32) = (Vec3::new(14.0, 30.0, -78.0), 12.0);
pub const TERRACE: (Vec3, f32) = (Vec3::new(18.0, 27.0, -46.4), 8.6);
pub const NEAR: (Vec3, f32) = (Vec3::new(12.0, DECK, -46.0), 12.4);
pub const FAR: (Vec3, f32) = (Vec3::new(14.0, DECK, -15.5), 7.2);
pub const LEDGE: (Vec3, f32) = (Vec3::new(14.0, 20.0, -15.0), 11.0);
pub const BANK: (Vec3, f32) = (Vec3::new(14.0, 16.0, 15.0), 7.2);
/// 부채 한 칸의 각. 다섯 칸이다.
pub const FAN: f32 = 30.0;
/// 폭포가 떨어지는 z와, 물이 쏟아지는 둑의 밑면.
pub const FALL: [f32; 2] = [-29.9, -26.9];
pub const SLUICE: f32 = 34.0;
/// 문이 선 두 벽: 바닥의 높이와 벽의 z. 두께의 절반, 문의 x와 바닥에서 잰 꼭대기, 벽의 꼭대기, 눈은 둘이 같다.
pub const GATES: [(f32, f32); 2] = [(DECK, FAR.0.z), (BANK.0.y, BANK.0.z)];
const THICK: f32 = 0.5;
pub const DOOR: ([f32; 2], f32) = ([11.6, 16.4], 4.4);
const CREST: f32 = 7.5;
pub const PUPIL: Vec3 = Vec3::new(14.0, 6.6, -0.95);
/// 첫 문 밖으로 내려서는 계단과, 골짜기 건너의 단에서 내려서는 계단: 밑면 가운데. 폭 10, 높이 2, 깊이 2다.
pub const STAIRS: [Vec3; 2] = [Vec3::new(14.0, 20.0, -14.0), Vec3::new(18.0, 24.0, -45.4)];
/// 거울의 밑동들. 넷째는 연잎의 가운데에서 잰다.
pub const MIRRORS: [Vec3; 5] = [Vec3::new(16.5, 30.0, -70.0), Vec3::new(12.0, DECK, -39.5), Vec3::new(18.9, DECK, -19.6), Vec3::new(14.0, 20.0, -7.0), Vec3::new(0.0, 0.35, 1.2)];
/// 등의 유리. 받침은 3.9m 밑이다.
pub const SOURCES: [Vec3; 3] = [Vec3::new(9.0, 33.9, -71.5), Vec3::new(3.2, DECK + 3.9, -38.0), Vec3::new(21.5, 23.9, -11.5)];
/// 달을 새긴 돌과, 벽에서 내민 두 동전 단의 윗면 가운데. 폭 3.4, 깊이 3.2다.
pub const STELE: Vec3 = Vec3::new(19.5, 27.0, -49.5);
pub const SHELVES: [Vec3; 2] = [Vec3::new(1.7, 30.0, -60.0), Vec3::new(26.3, DECK, -31.9)];
/// 연잎이 오가는 두 끝의 윗면과 폭.
pub const LILY: ([Vec3; 2], f32) = ([Vec3::new(8.0, 20.0, 2.5), Vec3::new(20.0, 20.0, 2.5)], 5.0);
/// 물미끄럼에 남은 기둥 밑동의 x와 z.
pub const ISLES: [[f32; 2]; 4] = [[9.4, 27.5], [19.0, 32.0], [8.2, 41.5], [19.8, 51.0]];
/// 물보라가 떨어진 사람을 받는 높이와, 그 사람이 돌아갈 자리.
const MIST: [f32; 2] = [16.0, 11.0];
const SHORES: [Vec3; 2] = [Vec3::new(10.0, DECK, -42.0), Vec3::new(9.5, 20.0, -9.5)];
/// 솟아오르는 다리의 돌: 윗면 가운데의 x와 z, 돌린 각.
pub const STONES: [[f32; 3]; 4] = [[12.2, -32.2, 4.0], [12.8, -29.0, -5.0], [13.3, -25.8, 3.0], [13.8, -22.6, -4.0]];
pub const STONE: Vec3 = Vec3::new(1.9, 0.5, 1.72);
const SUNK: f32 = 24.0;

/// 폭포에 쓸리는 빠르기(m/s).
const WASH: f32 = 15.0;
/// `Event::Cue`의 번호. 빛의 것 다음이다.
pub const SPLASH: u8 = 4;
pub const OPENED: u8 = 5;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    at(FALLS, x, y, z)
}

/// 방 안의 자리로 적은 것을 층의 자리로 옮긴다.
pub fn spot(p: Vec3) -> Vec3 {
    v(p.x, p.y, p.z)
}

/// `n`번째 문의 눈동자.
pub fn pupil(n: usize) -> Vec3 {
    spot(PUPIL + Vec3::new(0.0, GATES[n].0, GATES[n].1))
}

/// 거울의 유리가 있는 자리.
fn glass(n: usize) -> Vec3 {
    spot(MIRRORS[n]) + Vec3::Y * light::SKIM
}

fn lamps(w: &World) -> &[Lamp] {
    light::of(w, FALLS).1
}

pub(crate) fn build(l: &mut Level) {
    let [west, east] = SPANS[FALLS];
    l.casting(FALLS);
    let stage = |l: &mut Level, low: Vec3, high: Vec3| _ = l.wall(low, high, Look::Stage);
    for ((axis, long), south) in [(BASIN, true), (TERRACE, false), (NEAR, true), (FAR, false), (LEDGE, true), (BANK, false)] {
        for n in -2..=2 {
            let half = Vec3::new(long * (FAN / 2.0).to_radians().tan(), 0.8, long / 2.0);
            let rot = Quat::from_rotation_y((n as f32 * FAN + if south { 0.0 } else { 180.0 }).to_radians());
            l.blocks.push(Block { center: spot(axis) + rot * Vec3::Z * long / 2.0 - Vec3::Y * 0.8, half, rot, look: Look::Stage });
        }
    }
    for foot in STAIRS {
        stage(l, spot(foot) - Vec3::new(5.0, 0.0, 1.0), spot(foot) + Vec3::new(5.0, 2.0, 1.0));
    }
    for top in SHELVES {
        stage(l, spot(top) - Vec3::new(1.7, 1.2, 1.6), spot(top) + Vec3::new(1.7, 0.0, 1.6));
        coins(l, spot(top) + Vec3::new(0.0, 0.8, -1.0), Vec3::Z);
    }
    stage(l, spot(STELE) - Vec3::new(0.9, 0.2, 0.45), spot(STELE) + Vec3::new(0.9, 4.6, 0.45));
    // 등과, 손잡이가 어느 쪽에서든 닿는 거울의 받침. 연잎의 거울에는 연잎과 함께 가는 상자가 없다.
    for foot in &MIRRORS[..4] {
        stage(l, spot(*foot) - Vec3::new(0.55, 0.0, 0.55), spot(*foot) + Vec3::new(0.55, 2.2, 0.55));
    }
    for source in SOURCES {
        stage(l, spot(source) - Vec3::new(0.5, 3.9, 0.5), spot(source) + Vec3::new(0.5, 0.6, 0.5));
    }
    // 물이 쏟아지는 둑. 그 위로는 넘지 못한다.
    stage(l, v(0.0, SLUICE, FALL[0] - 0.3), v(28.0, 37.7, FALL[1] + 0.3));
    l.wall(v(0.0, 37.7, FALL[0]), v(28.0, 60.0, FALL[1]), Look::Unseen);

    // 문을 문 얼굴이 새겨진 두 벽
    let ([left, right], head) = DOOR;
    for (n, (y, z)) in GATES.into_iter().enumerate() {
        let (a, b, foot, top) = (z - THICK, z + THICK, y - 26.0, y + CREST);
        for (x, y) in [([0.0, left], [foot, top]), ([right, 28.0], [foot, top]), ([left, right], [foot, y]), ([left, right], [y + head, top])] {
            stage(l, v(x[0], y[0], a), v(x[1], y[1], b));
        }
        l.wall(v(0.0, top, a), v(28.0, 60.0, b), Look::Unseen);
        let gate = l.wall(v(left, y, z - 0.2), v(right, y + head, z + 0.2), Look::Gate(EYES[n]));
        slide(l, EYES[n], gate, Vec3::NEG_Y * (head + 0.6), false);
        l.switch(SwitchKind::Landing, EYES[n], pupil(n));
    }
    for [x, z, turn] in STONES {
        let rot = Quat::from_rotation_y(turn.to_radians());
        l.blocks.push(Block { center: v(x, DECK - STONE.y - SUNK, z), half: STONE, rot, look: Look::Stage });
        slide(l, CROSSED, l.blocks.len() - 1, Vec3::Y * SUNK, true);
    }
    l.switch(SwitchKind::Landing, CROSSED, v(14.0, DECK - 2.0, -14.0));

    // 돌연잎. 제 모형으로 그린다.
    l.mover(spot(LILY.0[0]), spot(LILY.0[1]), glam::Vec2::splat(LILY.1), 6.0, 0.0);
    let lily = l.blocks.len() - 1;
    l.blocks[lily].look = Look::Stage;
    // 물살을 가르는 기둥 밑동
    for [x, z] in ISLES {
        stage(l, v(x - 0.95, slope(z) - 1.0, z - 0.95), v(x + 0.95, slope(z) + 1.9, z + 0.95));
    }

    let aim = |foot: Vec3, to: Vec3| { let d = to - foot; d.x.atan2(d.z).to_degrees() };
    let moon = spot(STELE) + Vec3::Y * (3.0 + light::SKIM);
    // 달을 새긴 돌에서 비껴 있어, 한 사람이 돌리는 동안 한 사람이 얼릴 채비를 한다.
    let mut first = Lamp::new(spot(SOURCES[0]), spot(MIRRORS[0]), [-66.0, 40.0], aim(spot(MIRRORS[0]), moon) - 26.0);
    first.rests = vec![moon, spot(SHELVES[0])];
    // 처음에는 동전이 있는 동쪽 벽을 비춘다.
    let mut near = Lamp::new(spot(SOURCES[1]), spot(MIRRORS[1]), [-66.0, 64.0], 60.0);
    near.rests = vec![glass(2)];
    let mut lily_side = Lamp::new(spot(SOURCES[2]), spot(MIRRORS[3]), [-72.0, 72.0], -68.0);
    lily_side.rests = vec![glass(3)];
    // 앞의 거울이 보낸 빛을 눈으로 올려 보내는 두 거울
    let base = l.floor_mut().crystal.lamps.len();
    let relay = |foot: Vec3, eye: usize, from: usize, angle: f32| Lamp::relay(foot, [-110.0, 110.0], angle, base + from, &[(EYES[eye], pupil(eye))]);
    let far = relay(spot(MIRRORS[2]), 0, 1, 50.0);
    let middle = spot(LILY.0[0].lerp(LILY.0[1], 0.25));
    let mut afloat = relay(middle + Vec3::Z * MIRRORS[4].z, 1, 3, -80.0);
    afloat.ride = Some((lily, MIRRORS[4]));
    l.floor_mut().crystal.lamps.extend([first, near, far, lily_side, afloat]);

    // 두 사람의 판을 한자리에 세운다. 그리는 쪽이 둘 가운데 하나만 보인다.
    for (lesson, pos) in [(Lesson::Freeze, v(23.0, 33.4, -56.0)), (Lesson::Grip, v(3.6, 30.6, -31.4))] {
        l.signs.extend([0, 1].map(|player| Sign { lesson, player, pos, across: Vec3::NEG_X }));
    }

    let (low, high) = (|y: f32, z: f32| Vec3::new(west - 1.0, y, z), |z: f32| Vec3::new(east + 1.0, 60.0, z));
    let behind = |back: f32, up: f32, ahead: f32, aim: f32| View::Chase { way: Way::Line(Vec3::Z), shot: Shot { back, up, ahead, aim, ..BEHIND } };
    let still = |eye: Vec3, target: Vec3, lens: f32| View::Fixed(Pose { lens, ..Pose::new(eye, target) });
    // 문에서 막 나오면 눈이 문 너머에 있으므로, 문 위로 넘겨다본다.
    l.shot(low(26.0, -79.0), high(-73.4), behind(6.0, 12.0, 4.0, BEHIND.aim));
    // 빛이 가로지르는 골짜기를 한눈에 본다. 움직이지 않는 화면은 둘이면 함께 본다.
    l.both(low(28.6, -73.4), high(-58.0), still(v(8.5, 40.0, -80.5), v(15.6, 28.0, -58.0), 62.0));
    l.shot(low(12.0, -73.4), high(-46.6), behind(9.0, 6.5, 2.0, -1.0));
    // 등과 거울과 폭포와 얼굴을 모두 담는다. 앞의 단은 어디에 서도 이 안에 든다.
    // 한 화면은 구역을 6m 벗어나야 나뉜다. 문을 나선 사람이 벽 뒤로 사라지기 전에 나뉘게 문 앞에서 끝낸다.
    l.both(low(12.0, -46.6), high(GATES[0].1 - 7.1), View::fixed(v(9.6, 37.0, -56.0), v(13.4, 25.3, -26.0)));
    // 폭포를 지난 사람은 물을 등지고 거울과 얼굴을 올려다본다.
    l.shot(low(12.0, GATES[0].1 - 7.1), high(GATES[0].1 + 0.6), View::Chase { way: Way::Line(Vec3::Z), shot: Shot { back: 7.6, up: 2.4, ahead: 3.0, aim: 2.2, lens: 66.0, ..BEHIND } });
    // 문 밖의 단에서는 벽을 등지고 바짝 선다.
    l.shot(low(12.0, GATES[0].1 + 0.6), high(-10.4), behind(9.0, 6.5, BEHIND.ahead, -1.0));
    // 거울과 연잎과 둘째 얼굴
    l.both(low(8.0, -10.4), high(BANK.0.z + 0.4), still(v(11.4, 27.4, -13.8), v(14.3, 18.3, 2.6), 72.0));
}

fn coins(l: &mut Level, from: Vec3, step: Vec3) {
    l.floor_mut().coins.extend((0..3).map(|i| from + step * i as f32));
}

/// 물미끄럼 바닥의 높이.
pub fn slope(z: f32) -> f32 {
    16.0 * (1.0 - (z - 20.0) / 40.0)
}

/// 폭포와 물보라와, 문을 지난 사람이 남기는 길.
pub(crate) fn step(w: &mut World) {
    let tick = w.tick;
    let west = SPANS[FALLS][0];
    let here = |p: Vec3| (west..west + 28.0).contains(&p.x);
    for (n, (y, z)) in GATES.into_iter().enumerate() {
        let through = |p: &crate::Player| p.active() && here(p.pos) && (z + 0.9..z + 9.0).contains(&p.pos.z) && p.pos.y < y + 6.0;
        if w.level.switches.iter().any(|s| s.group == EYES[n] && s.on_until != u32::MAX) && w.players.iter().flatten().any(through) {
            w.level.switches.iter_mut().filter(|s| s.group == EYES[n] || n == 0 && s.group == CROSSED).for_each(|s| s.on_until = u32::MAX);
            if n == 0 {
                // 남은 사람은 제 화면에서 다리가 솟는 것을 보므로, 놀이를 멈추고 비추지 않는다.
                w.cinema.shown.push(CROSSED);
                w.notify(Event::Cue(OPENED), v(13.0, DECK, -28.0));
            }
        }
    }
    // 누가 첫 골짜기를 건넜으면 그 빛은 녹지 않는다. 얼릴 줄 모르는 짝이 홀로 남지 않는다.
    if w.players.iter().flatten().any(|p| p.active() && here(p.pos) && p.pos.z > -56.0) {
        let (n, lamps) = light::of(w, FALLS);
        let mut lamp = lamps[0].clone();
        // 짝이 동전 쪽으로 언 빛 위에 서 있으면 내려올 때까지 기다린다.
        let stood = !lamp.faces(lamp.rests[0]) && w.players.iter().flatten().any(|p| p.active() && lamp.bears(p.pos));
        if !stood && lamp.ice.as_ref().is_none_or(|ice| ice.until != u32::MAX) {
            lamp.keep(&mut w.level, tick);
            w.level.floor_mut().crystal.lamps[n] = lamp;
        }
    }
    // 들어서면 어두운 문가에서 빛을 따라 골짜기로 나아가고, 물미끄럼의 끝에서는 낮게 곁을 스치며 못까지 내다본다.
    let all = |z: std::ops::Range<f32>| w.room() == Some(FALLS) && w.players.iter().flatten().all(|p| z.contains(&p.pos.z));
    let (enter, lip) = (all(-78.0..-72.5), all(24.0..30.0));
    works::once(w, 3, enter, View::glide([v(8.6, 33.6, -77.4), v(11.0, 33.0, -76.2)], [v(16.0, 30.4, -66.0), v(18.5, 29.4, -52.0)]), 84);
    works::once(w, 4, lip, View::track([v(6.5, 19.5, 17.0), v(7.0, 15.4, 27.5)], [v(14.0, 14.5, 28.0), v(14.0, 10.0, 39.0)]), 45);
    let open = w.level.group_on(CROSSED, tick);
    let done = w.level.switches.iter().any(|s| s.group == EYES[1] && s.on_until == u32::MAX);
    let solo = w.solo();
    let mut splash = vec![];
    for i in 0..2 {
        let Some(p) = w.players[i].as_mut().filter(|p| p.active() && here(p.pos)) else { continue };
        let floor = w.level.floor.as_ref().expect("층 안이다");
        let lamps = &floor.crystal.lamps;
        if !open && p.ground.is_none() && (FALL[0]..FALL[1]).contains(&p.pos.z) && p.pos.y < SLUICE && !lamps.iter().any(|l| l.bears(p.pos)) {
            // 물은 뛰는 몸도 나는 몸도 똑같이 곧장 끌어내린다.
            if p.vel.y > -WASH * 0.9 {
                splash.push(p.pos);
            }
            (p.vel, p.thrown, p.coyote, p.jump_buffer, p.dash) = (Vec3::NEG_Y * WASH, 2, 0, 0, 0);
            (p.air_jump, p.dash_ready, p.hook, p.gliding) = (false, false, None, false);
            // 날개를 편 몸은 규칙이 느리게 내리므로 모자란 만큼 여기서 내린다.
            p.pos.y -= if p.held.special { (WASH - 3.0) * DT } else { 0.0 };
        }
        // 물보라가 떨어진 사람을 받는다. 문이 열리기 전에는 늘 그 문의 첫 거울로 데려가, 건너편에 홀로 남은 사람도 뛰어내리면 돌아온다.
        let z = p.pos.z;
        let n = usize::from(z > GATES[0].1);
        if p.pos.y < MIST[n] && (-67.0..GATES[1].1).contains(&z) {
            if if n == 0 { !open && z > -34.0 } else { !done } {
                p.safe = spot(SHORES[n]) + Vec3::new(i as f32 * 1.6, RADIUS, 0.0);
            }
            splash.push(p.pos);
            p.catch(solo);
        }
    }
    splash.into_iter().for_each(|at| w.notify(Event::Cue(SPLASH), at));
}

/// 손잡이를 잡고 거울이 `goal`을 보게 돌린다.
pub(super) fn swing(b: &Bot, lamp: &Lamp, goal: Vec3) -> Input {
    let p = b.p;
    if !light::within(lamp, p.pos) {
        return b.walk(lamp.foot + (p.pos - lamp.foot).with_y(0.0).normalize_or(Vec3::NEG_Z) * 1.4);
    }
    // 들어올 때 누르고 있던 버튼은 새로 누른 것이 아니라 한 번 뗀다.
    Input { special: lamp.grips[b.i] || !p.held.special, ..b.walk(p.pos + light::way(lamp.toward(goal)) * 5.0) }
}

/// 빛을 마주 보고 얼리는 숨을 분다.
pub(super) fn breathe(b: &Bot, lamp: &Lamp) -> Input {
    let line = light::way(lamp.angle);
    if b.p.facing.dot(line) < 0.95 {
        return b.walk(b.p.pos + line * 0.6);
    }
    let own = b.i == 1;
    Input { pick: Some(Element::Water), spell: own && !b.p.held.spell, other: !own && !b.p.held.other, ..Input::default() }
}

/// 거울의 뒤에서 동쪽으로 돌아 앞으로 나가는 길. 받침에 비비지 않게 먼저 한 걸음 물러난다.
fn around(b: &Bot, lamp: &Lamp) -> Vec3 {
    let off = b.p.pos - lamp.foot;
    lamp.foot + if off.x > 1.4 { Vec3::new(2.6, 0.0, 1.4) } else if off.z > -1.5 && off.z < 0.6 && off.x > -1.1 { off.with_z(-2.2) } else { Vec3::new(2.6, 0.0, -1.9) }
}

/// 언 빛의 가운데를 따라간다. 거울은 돌아 나간다.
fn along(b: &Bot, lamp: &Lamp, ice: &light::Ice) -> Input {
    let p = b.p;
    let line = (ice.to - ice.from).normalize();
    if p.pos.z < lamp.foot.z + 0.9 && (p.pos.x - lamp.foot.x).abs() < 2.2 {
        return b.walk(around(b, lamp));
    }
    let far = (p.pos - ice.from).dot(line);
    b.walk(if far < -1.0 && (p.pos - ice.from - line * far).with_y(0.0).length() > 0.8 { ice.from } else { ice.from + line * (far + 3.0) })
}

/// 첫 골짜기: 2P가 얼리고 함께 건넌다. 혼자면 스스로 얼린다.
fn over_chasm(b: &Bot) -> Option<Input> {
    let (w, p) = (b.w, b.p);
    let lamp = &lamps(w)[0];
    if p.pos.z > -58.0 {
        // 달을 새긴 돌의 서쪽으로 돌아 내려선다.
        return Some(b.walk(v(14.0, 27.0, if p.pos.x > v(15.0, 0.0, 0.0).x { -53.0 } else { -43.0 })));
    }
    if let Some(ice) = lamp.ice.as_ref().filter(|_| lamp.faces(lamp.rests[0])) {
        return Some(along(b, lamp, ice));
    }
    if p.pos.z > -65.0 || p.ground.is_none() {
        return Some(b.walk(v(16.0, 27.0, -50.0)));
    }
    if !lamp.faces(lamp.rests[0]) && (w.solo() || b.i == 0) {
        return Some(swing(b, lamp, lamp.rests[0]));
    }
    let wait = lamp.foot + if b.i == 0 { Vec3::new(-3.2, 0.0, 0.2) } else { Vec3::new(-1.6, 0.0, 1.6) };
    if (p.pos - wait).with_y(0.0).length() > 0.8 {
        return Some(b.walk(wait));
    }
    Some(if (w.solo() || b.i == 1) && lamp.faces(lamp.rests[0]) { breathe(b, lamp) } else { Input::default() })
}

/// 폭포: 1P가 거울을 돌리고 2P가 얼려 함께 건넌 뒤, 먼저 닿은 사람이 얼음을 깨고 눈을 깨운다.
fn over_falls(b: &Bot) -> Option<Input> {
    let (w, p) = (b.w, b.p);
    let z = p.pos.z;
    let [lamp, relay] = [&lamps(w)[1], &lamps(w)[2]];
    let through = || b.walk(v(14.0, DECK, if z > -20.0 { -12.0 } else { -18.5 }));
    if b.on(CROSSED) {
        // 돌다리를 따라간다.
        let next = STONES.iter().find(|s| s[1] > z + 0.8).map_or(v(14.0, DECK, -18.5), |s| v(s[0], DECK, s[1]));
        return Some(if z > -21.5 { through() } else { b.walk(next) });
    }
    let over = |p: &crate::Player| p.pos.z > -23.0 && p.pos.y > DECK - 0.5;
    let friend = w.players[1 - b.i].as_ref();
    if over(p) {
        let left = w.level.switches.iter().find(|s| s.group == EYES[0])?.on_until.saturating_sub(w.tick);
        return Some(if left > 40 {
            through()
        } else if friend.is_some_and(over) && b.i == 1 {
            b.walk(v(12.5, DECK, -18.6))
        } else if lamp.ice.is_none() && !lamp.faces(relay.glass()) && friend.is_none_or(over) {
            // 빛이 비껴 있으면 물로 뛰어내려 첫 거울로 돌아간다.
            b.walk(v(14.0, DECK, -28.0))
        } else {
            swing(b, relay, pupil(0))
        });
    }
    if let Some(ice) = lamp.ice.as_ref().filter(|i| lamp.faces(relay.glass()) && (lamp.bears(p.pos) || i.until > w.tick + 150)) {
        return Some(along(b, lamp, ice));
    }
    if p.ground.is_none() {
        return Some(Input::default());
    }
    let ahead = friend.is_some_and(over);
    if (w.solo() || b.i == 0 || ahead) && !lamp.faces(relay.glass()) {
        return Some(swing(b, lamp, relay.glass()));
    }
    let frost = w.solo() || b.i == 1;
    Some(if ahead || !frost || !lamp.faces(relay.glass()) || lamp.ice.is_some() {
        // 거울을 맡은 사람은 손잡이 곁에 남고, 얼릴 사람은 물가에서 빛을 기다린다.
        b.walk(if frost { v(15.0, DECK, -38.0) } else { lamp.foot + Vec3::new(-1.0, 0.0, -1.0) })
    } else {
        breathe(b, lamp)
    })
}

/// 연잎: 1P가 뭍의 거울로 연잎을 쫓는 동안 2P가 연잎의 거울로 눈을 비춘다. 혼자면 뭍의 거울은 저절로 따라 돈다.
fn over_lily(b: &Bot) -> Option<Input> {
    let (w, p) = (b.w, b.p);
    let (z, y) = (p.pos.z, b.feet().y);
    let [lamp, relay] = [&lamps(w)[3], &lamps(w)[4]];
    let boat = |later: u32| w.level.floor.as_ref().expect("층 안이다").movers[0].at(w.tick + later);
    let left = w.level.switches.iter().find(|s| s.group == EYES[1])?.on_until.saturating_sub(w.tick);
    if z > 6.8 {
        // 닫힌 문 앞에 내려섰으면 뛰어내려 되돌아간다.
        return Some(b.walk(v(14.0, 16.0, if left > 0 || p.ground.is_none() { 19.0 } else { 0.0 })));
    }
    let on = (p.pos - boat(0)).with_y(0.0).abs().max_element() < 2.7 && y > 18.5;
    if on && left < 70 {
        return Some(swing(b, relay, pupil(1)));
    }
    if on || z > -3.0 && p.ground.is_none() {
        // 문이 열렸으면 건너편으로, 아직이면 뜬 채로도 연잎을 쫓는다.
        return Some(reach(b, if left > 0 { v((p.pos.x - SPANS[FALLS][0]).clamp(12.4, 15.6), 16.0, 11.0) } else { boat(10).with_y(20.0) }));
    }
    let first = w.solo() || b.i == 0;
    if first && left < u32::MAX / 2 && (!w.solo() || !lamp.faces(relay.glass())) && z < -3.0 {
        // 둘이면 짝이 문을 지날 때까지 붙들고 쫓는다.
        return Some(swing(b, lamp, relay.glass()));
    }
    let edge = v(15.4, 20.0, -4.9);
    if p.ground.is_some() && (z < -5.6 || (p.pos.x - edge.x).abs() > 1.0) {
        return Some(b.walk(if z > -6.2 { edge } else { around(b, lamp) }));
    }
    let near = boat(30).x - p.pos.x;
    Some(if near.abs() < 1.3 || p.ground.is_none() { reach(b, boat(20).with_y(20.0)) } else { b.walk(edge) })
}

pub(crate) fn bot(b: &Bot) -> Option<Input> {
    let (z, y) = (b.p.pos.z, b.feet().y);
    if z < -46.4 {
        return over_chasm(b);
    }
    if z < GATES[0].1 + 1.6 {
        return (y < DECK + 2.0).then(|| over_falls(b)).flatten();
    }
    // 첫 문의 계단은 그냥 내려간다.
    (z < GATES[1].1 && (z > -12.4 || y < 20.6)).then(|| over_lily(b)).flatten()
}

/// 지금 할 일.
pub(crate) fn goal(w: &World) -> Option<&'static str> {
    let who = || w.players.iter().flatten().filter(|p| p.active());
    let any = |z: std::ops::Range<f32>| who().any(|p| z.contains(&p.pos.z));
    let lamps = lamps(w);
    let sunk = |n: usize| w.level.switches.iter().any(|s| s.group == EYES[n] && s.on_until == u32::MAX);
    // 빛이 비껴 가는데 아무도 앞의 거울 곁에 없으면 돌아갈 길을 알린다.
    let lost = |feed: usize, bank: f32| !lamps[feed + 1].lit && lamps[feed].ice.is_none() && who().all(|p| p.pos.z > bank);
    if any(-78.0..-56.0) && !any(-56.0..70.0) {
        Some("빛을 얼려 골짜기를 건너자")
    } else if any(-56.0..GATES[0].1) && !sunk(0) {
        Some(if !any(-23.0..GATES[0].1) {
            "거울로 빛을 돌리고, 얼려서 폭포를 건너자"
        } else if lost(1, -23.0) {
            "물에 뛰어들어 첫 거울로 돌아가자"
        } else {
            "거울을 비틀어 빛을 깨우고, 문의 눈을 비추자"
        })
    } else if any(GATES[0].1..GATES[1].1) && !sunk(1) {
        Some(if lost(3, 6.0) { "물에 뛰어들어 첫 거울로 돌아가자" } else { "떠다니는 거울에 빛을 대고, 문의 눈을 비추자" })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::castle::Place;
    use crate::rpg::{Skill, Ware};

    const IDLE: Input = Input::IDLE;
    const FROST: Input = Input { spell: true, pick: Some(Element::Water), ..Input::IDLE };
    const WHO: [&[usize]; 3] = [&[0], &[1], &[0, 1]];
    /// 첫 단, 첫 거울의 단, 연잎 앞의 단에 있는 이정표.
    const CAMPS: [usize; 3] = [4, 6, 7];

    fn world(players: &[usize], camp: usize) -> World {
        let mut w = World::new(Level::of(Place::Crystal));
        w.level.enemies.clear();
        w.drain = false;
        w.level.floor_mut().camp = Some(camp);
        players.iter().for_each(|&i| w.join(i));
        w.step([IDLE; 2]);
        w
    }

    /// `feet`는 방 안의 자리다.
    fn put(w: &mut World, i: usize, feet: Vec3, facing: Vec3) {
        w.players[i].as_mut().unwrap().seat(spot(feet) + Vec3::Y * RADIUS, facing);
        w.step([IDLE; 2]);
    }

    fn lamp(w: &mut World, n: usize) -> &mut Lamp {
        let base = light::of(w, FALLS).0;
        &mut w.level.floor_mut().crystal.lamps[base + n]
    }

    fn pos(w: &World, i: usize) -> Vec3 {
        w.players[i].as_ref().unwrap().pos - Vec3::X * SPANS[FALLS][0]
    }

    /// 모두 물미끄럼에 닿았거나 다음 방으로 갔는지.
    fn past(w: &World) -> bool {
        w.players.iter().flatten().all(|p| p.pos.z > 19.0 || (p.pos.x - SPANS[FALLS][0] - 14.0).abs() > 14.0)
    }

    /// 낮춘 벽은 적힌 높이까지만 그린다.
    fn drawn(b: &Block, at: Vec3) -> bool {
        !matches!(b.look, Look::Low(top) if at.y > top)
    }

    fn run(w: &mut World, ticks: u32, inputs: [Input; 2]) {
        (0..ticks).for_each(|_| w.step(inputs));
    }

    /// `n`번째 거울이 `at`을 보게 한다.
    fn aim(w: &mut World, n: usize, at: Vec3) {
        let angle = lamp(w, n).toward(at);
        lamp(w, n).angle = angle;
        w.step([IDLE; 2]);
    }

    /// 손잡이를 잡고 `way`로 기울인다.
    fn hold(w: &World, i: usize, way: Vec3) -> Input {
        let p = w.players[i].as_ref().unwrap();
        Input { special: true, ..Bot::new(w, i, p).walk(p.pos + way * 9.0) }
    }

    fn pull(w: &mut World, i: usize, way: Vec3, ticks: u32) {
        for _ in 0..ticks {
            let mut inputs = [IDLE; 2];
            inputs[i] = hold(w, i, way);
            w.step(inputs);
        }
    }

    const BEHIND_MIRROR: Vec3 = Vec3::new(12.0, DECK, -41.4);
    const BESIDE_RELAY: Vec3 = Vec3::new(17.4, DECK, -20.2);

    /// 손으로 잡고 스틱을 기울인 쪽으로 돌고, 놓으면 그 자리에 남는다. 가까운 눈과 거울에는 저절로 가 붙는다.
    #[test]
    fn the_mirror_turns_by_hand_and_stays() {
        for i in 0..2 {
            let mut w = world(&[i], CAMPS[1]);
            let start = lamp(&mut w, 1).angle;
            put(&mut w, i, BEHIND_MIRROR, Vec3::Z);
            run(&mut w, 60, [IDLE; 2]);
            assert_eq!(lamp(&mut w, 1).angle, start, "손대지 않았는데 돌았다");
            let from = pos(&w, i);
            pull(&mut w, i, Vec3::NEG_X, 31);
            assert!(lamp(&mut w, 1).grips[i] && pos(&w, i).distance(from) < 0.05, "{i} {}", pos(&w, i));
            let turned = start - lamp(&mut w, 1).angle;
            assert!((0.4..0.55).contains(&turned), "{turned}");
            for at in [spot(SHELVES[1]), glass(2)] {
                let way = light::way(lamp(&mut w, 1).toward(at) + 0.06);
                pull(&mut w, i, way, 200);
                run(&mut w, 40, [IDLE; 2]);
                assert!((lamp(&mut w, 1).toward(at) - lamp(&mut w, 1).angle).abs() < if at == glass(2) { 0.001 } else { 0.1 }, "{i} {at}");
            }
            // 점프하면 손을 놓는다.
            run(&mut w, 2, [Input { special: true, jump: true, ..IDLE }; 2]);
            assert!(!lamp(&mut w, 1).grips[i] && w.players[i].as_ref().unwrap().ground.is_none());
        }
    }

    /// 빛은 돌과 돌기둥에서 멎고, 유리는 지나고, 거울에서 꺾이고, 24m를 넘지 않는다.
    #[test]
    fn light_stops_at_stone_and_passes_glass_and_bends_at_a_mirror() {
        let mut w = world(&[0], CAMPS[1]);
        aim(&mut w, 1, glass(2));
        assert!(lamp(&mut w, 2).lit && lamp(&mut w, 1).end == glass(2));
        let pane = w.level.wall(v(8.0, DECK, -36.0), v(18.0, 30.0, -35.8), Look::Barrier);
        w.step([IDLE; 2]);
        assert!(lamp(&mut w, 2).lit);
        aim(&mut w, 2, pupil(0));
        assert!(w.level.group_on(EYES[0], w.tick), "{}", lamp(&mut w, 2).end);
        w.level.blocks[pane].look = Look::Pillar(false);
        w.step([IDLE; 2]);
        assert!(!lamp(&mut w, 2).lit && lamp(&mut w, 1).end.distance(lamp(&mut w, 1).glass()) < 5.0);
        for a in -66..=64 {
            lamp(&mut w, 1).angle = (a as f32).to_radians();
            w.step([IDLE; 2]);
            assert!(lamp(&mut w, 1).end.distance(lamp(&mut w, 1).glass()) < 25.0);
        }
    }

    /// 언 빛은 몸을 받치고 뒤의 거울을 어둡게 한다. 앞뒤의 어느 거울을 비틀어도 깨지지만 누가 서 있으면 버틴다.
    #[test]
    fn a_frozen_beam_is_a_road_and_goes_dark() {
        let mut w = world(&[0, 1], CAMPS[1]);
        aim(&mut w, 1, glass(2));
        aim(&mut w, 2, pupil(0));
        assert!(w.level.group_on(EYES[0], w.tick));
        for (n, stand) in [(1, BEHIND_MIRROR), (2, BESIDE_RELAY)] {
            aim(&mut w, 1, glass(2));
            let along = light::way(lamp(&mut w, 1).angle);
            put(&mut w, 1, Vec3::new(15.5, DECK, -36.8), along);
            put(&mut w, 0, stand, Vec3::Z);
            run(&mut w, 1, [IDLE, FROST]);
            run(&mut w, 130, [IDLE; 2]);
            assert!(lamp(&mut w, 1).ice.is_some() && !lamp(&mut w, 2).lit && !w.level.group_on(EYES[0], w.tick), "{n} 언 빛 뒤의 눈이 뜨여 있다");
            let ice = lamp(&mut w, 1).ice.clone().unwrap();
            put(&mut w, 1, ice.from.lerp(ice.to, 0.6) - spot(Vec3::ZERO), Vec3::X);
            pull(&mut w, 0, Vec3::NEG_X, 30);
            assert!(lamp(&mut w, 1).ice.is_some() && w.players[1].as_ref().unwrap().ground.is_some(), "{n} 선 사람 밑에서 얼음이 깨졌다");
            put(&mut w, 1, SHORES[0], Vec3::Z);
            w.step([IDLE; 2]);
            pull(&mut w, 0, Vec3::NEG_X, 30);
            let (grips, at) = (lamp(&mut w, n).grips, pos(&w, 0));
            assert!(lamp(&mut w, 1).ice.is_none(), "{n} {grips:?} {at}");
        }
        // 둔 채로 녹으면 돌아올 자리는 단단한 단이다.
        aim(&mut w, 1, glass(2));
        put(&mut w, 1, Vec3::new(15.5, DECK, -36.8), Vec3::Z);
        run(&mut w, 1, [IDLE, FROST]);
        run(&mut w, 2, [IDLE; 2]);
        let ice = lamp(&mut w, 1).ice.clone().unwrap();
        put(&mut w, 1, ice.from.lerp(ice.to, 0.5) - spot(Vec3::ZERO), Vec3::X);
        let left = ice.until - w.tick;
        run(&mut w, left - 2, [IDLE; 2]);
        assert!(pos(&w, 1).y > DECK, "{}", pos(&w, 1));
        run(&mut w, 200, [IDLE; 2]);
        assert!(pos(&w, 1).y > DECK && pos(&w, 1).z < -36.0 && w.falls == 0, "{}", pos(&w, 1));
    }

    /// 어느 쪽에서든 혼자서도 빛을 얼린다. 혼자인 1P는 짝의 스킬 버튼으로 분다.
    #[test]
    fn either_can_freeze_alone() {
        for i in 0..2 {
            let mut w = world(&[i], CAMPS[1]);
            aim(&mut w, 1, glass(2));
            put(&mut w, i, Vec3::new(14.0, DECK, -37.0), Vec3::Z);
            let mut inputs = [IDLE; 2];
            inputs[i] = Input { spell: i == 1, other: i == 0, pick: Some(Element::Water), ..IDLE };
            w.step(inputs);
            w.step([IDLE; 2]);
            assert!(lamp(&mut w, 1).ice.is_some(), "{i}");
        }
    }

    /// 혼자면 놓은 거울이 연잎을 저절로 쫓고, 둘이면 붙들고 있어야 쫓는다. 연잎의 거울은 늘 눈을 놓치지 않는다.
    #[test]
    fn light_follows_the_lily_by_hand_or_alone() {
        for who in WHO {
            let mut w = world(who, CAMPS[2]);
            let i = who[0];
            put(&mut w, i, Vec3::new(12.4, 20.0, -7.8), Vec3::Z);
            let at = lamp(&mut w, 4).glass();
            aim(&mut w, 3, at);
            aim(&mut w, 4, pupil(1));
            for held in [false, true] {
                let mut lit = 0;
                for _ in 0..360 {
                    let way = light::way(lamp(&mut w, 3).angle);
                    if held { pull(&mut w, i, way, 1) } else { w.step([IDLE; 2]) }
                    lit += u32::from(lamp(&mut w, 4).lit);
                    let l = lamp(&mut w, 4);
                    assert!(l.faces(pupil(1)) && (!l.lit || l.end.distance(pupil(1)) < 1.5), "{who:?} {held} {}", l.end);
                }
                let (grips, angle, at) = (lamp(&mut w, 3).grips, lamp(&mut w, 3).angle, pos(&w, i));
                assert!(if who.len() == 2 && !held { lit < 200 } else { lit > 350 }, "{who:?} {held} {lit} {grips:?} {angle} {at}");
                let at = lamp(&mut w, 4).glass();
                aim(&mut w, 3, at);
            }
        }
    }

    /// 혼자여도 둘이어도 세 장면을 지나 물미끄럼에 닿는다. 몸은 늘 화면 안에 있고 혼자서 5초 넘게 기다리지 않는다.
    #[test]
    fn the_falls_are_crossed_alone_and_together() {
        for (players, calm) in WHO.into_iter().flat_map(|p| [(p, false), (p, true)]) {
            let mut w = world(players, CAMPS[0]);
            w.calm = calm;
            let mut hidden = [[0u32; 4]; 2];
            let mut still = ([Vec3::ZERO; 2], [0u32; 2], 0);
            let mut marks = [0; 3];
            while !past(&w) {
                w.step([w.bot(0), w.bot(1)]);
                assert!(w.time() < 90 * 60, "{players:?} {:?}", players.iter().map(|&i| pos(&w, i)).collect::<Vec<_>>());
                for (n, z) in [-46.0, GATES[0].1, GATES[1].1].into_iter().enumerate() {
                    marks[n] = if w.players.iter().flatten().all(|p| p.pos.z > z) { marks[n] } else { w.time() };
                }
                for &i in players {
                    let p = w.players[i].as_ref().unwrap();
                    let busy = p.held.special || p.pos.distance(still.0[i]) > 0.02;
                    still.1[i] = if busy || w.paused() { 0 } else { still.1[i] + 1 };
                    if still.1[i] == 200 {
                        if std::env::var("SEE").is_ok() { println!("오래 섰다 {players:?} {} {i} {}", w.tick, pos(&w, i)); }
                    }
                    (still.0[i], still.2) = (p.pos, still.2.max(still.1[i]));
                    if w.paused() || !p.active() {
                        continue;
                    }
                    let c = &w.cameras[i];
                    let (eye, head) = (c.eye(), p.pos + Vec3::Y * 0.5);
                    let out = !crate::camera::report::sees([eye, c.target()], c.pose().lens, if w.solo() || w.one_screen { 16.0 / 9.0 } else { 637.0 / 720.0 }, p.pos);
                    let shut = out || w.level.blocks.iter().filter(|b| b.solid() && b.look != Look::Unseen).any(|b| b.ray(head, eye - head).is_some_and(|(t, _)| t < 1.0 && drawn(b, head.lerp(eye, t))));
                    if shut && std::env::var("SEE").is_ok() {
                        let by: Vec<_> = w.level.blocks.iter().filter(|b| b.solid() && b.look != Look::Unseen && b.ray(head, eye - head).is_some_and(|(t, _)| t < 1.0)).map(|b| (b.look, b.center - spot(Vec3::ZERO), b.half)).collect();
                        println!("{players:?} {} {i} {} 밖 {out} 눈 {} {by:?}", w.tick, pos(&w, i), eye - spot(Vec3::ZERO));
                    }
                    let [all, bad, run, most] = &mut hidden[i];
                    (*all, *bad, *run) = (*all + 1, *bad + u32::from(shut), if shut { *run + 1 } else { 0 });
                    *most = (*run).max(*most);
                }
            }
            println!("{players:?} {calm} {:.1}초 {marks:?}, 가장 길게 선 틱 {}, 가려짐 {hidden:?} 떨어짐 {}", w.time() as f32 / 60.0, still.2, w.falls);
            assert_eq!(w.falls, 0);
            assert!(still.2 < 300, "{players:?} {}", still.2);
            assert!(hidden.iter().all(|[all, bad, _, most]| bad * 100 <= *all && *most <= 20), "{players:?} {hidden:?}");
        }
    }

    /// 어느 때 나가고 들어와도, 어느 쪽이 남아도 건넌다.
    #[test]
    fn leaving_midway_never_strands_the_one_who_stays() {
        for (gone, cut, back) in (0..2).flat_map(|g| (0..30).flat_map(move |c| [200, 900].map(move |b| (g, 20 + c * 40, b)))) {
            let mut w = world(&[0, 1], CAMPS[0]);
            for t in 0.. {
                if t == cut {
                    w.leave(gone);
                }
                if t == cut + back {
                    w.join(gone);
                }
                w.step([w.bot(0), w.bot(1)]);
                if past(&w) {
                    break;
                }
                assert!(t < 100 * 60, "{gone} {cut} {back} {:?}", (0..2).filter(|&i| w.players[i].is_some()).map(|i| pos(&w, i)).collect::<Vec<_>>());
            }
        }
    }

    /// 닫힌 문 앞에 홀로 남으면, 뛰어내려 그 문의 첫 거울로 돌아온다.
    #[test]
    fn the_water_brings_a_stranded_one_back() {
        for (i, n) in (0..2).flat_map(|i| [(i, 0), (i, 1)]) {
            let mut w = world(&[i], CAMPS[1 + n]);
            let (y, z) = GATES[n];
            put(&mut w, i, Vec3::new(14.0, y, z - 3.0), Vec3::NEG_Z);
            for _ in 0..300 {
                // 날고 뛰며 되돌아가려 해도 같다.
                let input = Input { jump: w.tick % 40 < 20, special: w.tick % 40 > 20, ..Bot::new(&w, i, w.players[i].as_ref().unwrap()).walk(v(14.0, y, z - 40.0)) };
                w.step([input; 2]);
            }
            assert!(pos(&w, i).z < [FALL[0], -4.0][n] && pos(&w, i).y > SHORES[n].y, "{i} {n} {}", pos(&w, i));
        }
    }

    /// 짝이 먼저 건너도, 동전 쪽으로 언 빛 위에 선 사람의 발밑은 바뀌지 않는다. 내려오면 길이 놓인다.
    #[test]
    fn the_first_road_waits_for_whoever_stands_on_another() {
        let mut w = world(&[0, 1], CAMPS[0]);
        aim(&mut w, 0, spot(SHELVES[0]));
        let way = light::way(lamp(&mut w, 0).angle);
        put(&mut w, 1, Vec3::new(14.6, 30.0, -69.4), way);
        run(&mut w, 1, [IDLE, FROST]);
        run(&mut w, 1, [IDLE; 2]);
        let ice = lamp(&mut w, 0).ice.clone().expect("얼었다");
        put(&mut w, 1, ice.from.lerp(ice.to, 0.5) - spot(Vec3::ZERO), Vec3::X);
        put(&mut w, 0, Vec3::new(17.0, 27.0, -51.0), Vec3::Z);
        run(&mut w, 60, [IDLE; 2]);
        assert!(pos(&w, 1).y > 29.5 && lamp(&mut w, 0).ice.as_ref().unwrap().to == ice.to, "{}", pos(&w, 1));
        put(&mut w, 1, Vec3::new(14.0, 30.0, -74.0), Vec3::Z);
        run(&mut w, 2, [IDLE; 2]);
        assert_eq!(lamp(&mut w, 0).ice.as_ref().unwrap().until, u32::MAX);
    }

    /// 거울들이 어디에 멎어 있어도, 얼어 있어도, 그 자리에서 다시 시작해 건널 수 있다.
    #[test]
    fn every_rest_of_the_mirrors_leaves_the_way_open() {
        for (i, a, camp) in (0..2).flat_map(|i| (-66..=64).step_by(13).flat_map(move |a| CAMPS.map(|c| (i, a, c)))) {
            for frozen in [false, true] {
                let mut w = world(&[i], camp);
                for n in 0..5 {
                    let [low, high] = lamp(&mut w, n).arc;
                    lamp(&mut w, n).angle = (a as f32).to_radians().clamp(low, high);
                }
                w.step([IDLE; 2]);
                if frozen {
                    let until = w.tick + 480;
                    for n in [0, 1, 3] {
                        let mut l = lamp(&mut w, n).clone();
                        l.freeze_now(&mut w.level, until);
                        *lamp(&mut w, n) = l;
                    }
                }
                while !past(&w) {
                    w.step([w.bot(0), w.bot(1)]);
                    assert!(w.time() < 60 * 90, "{i} {a} {camp} {frozen} {}", pos(&w, i));
                }
            }
        }
    }

    /// 온실에 처음 올 때 가질 수 있는 모든 능력과 장화로 휘저어도, 얼리지 않고는 폭포를, 눈을 깨우지 않고는 두 문을 지나지 못한다.
    #[test]
    fn nothing_passes_the_falls_but_a_road_or_a_gate_but_a_key() {
        let all = [Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire, Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Hook, Skill::Dash, Skill::Pound];
        let at = Vec3::new;
        // 폭포 앞에서는 얼리지 않고, 두 문 앞에서는 문의 거울에 손대지 않고 휘젓는다.
        let plays: [(usize, f32, &[Vec3]); 3] = [
            (1, FALL[1], &[at(12.0, 27.0, -47.0), at(12.0, DECK, -34.2), at(4.0, DECK, -38.0), at(21.0, DECK, -37.5)]),
            (1, GATES[0].1, &[at(14.0, DECK, -20.0), at(12.0, DECK, -34.2), at(18.0, DECK, -21.0)]),
            (2, GATES[1].1, &[at(14.0, 20.0, -5.5), at(14.0, 16.0, 10.0), at(18.0, 16.0, 11.0), at(9.0, 22.0, 2.0)]),
        ];
        for (n, (camp, wall, starts)) in plays.into_iter().enumerate() {
            for (who, seed) in WHO.into_iter().flat_map(|who| (0..24u32).map(move |s| (who, s))) {
                let mut w = world(who, CAMPS[camp]);
                w.party.skills = all.into();
                w.party.wares.push(Ware::Boots);
                who.iter().for_each(|&i| put(&mut w, i, starts[seed as usize % starts.len()] + Vec3::X * i as f32, Vec3::Z));
                if n > 0 {
                    aim(&mut w, 1, glass(2));
                }
                let mut dice = seed * 7919 + who.len() as u32 * 131 + who[0] as u32 * 31 + n as u32 * 977 + 1;
                let mut roll = |n: u32| { dice ^= dice << 13; dice ^= dice >> 17; dice ^= dice << 5; dice % n };
                let mut inputs = [IDLE; 2];
                for t in 0..60 * 30 {
                    for &i in who.iter().filter(|_| t % 12 == 0) {
                        let to = Vec2::from_angle((roll(9) as f32 - 4.0) * 0.3 + std::f32::consts::FRAC_PI_2) * if roll(6) == 0 { -1.0 } else { 1.0 };
                        let wish = Vec3::new(to.x, 0.0, to.y);
                        let camera = w.cameras[i];
                        let picks = if n > 0 { &[Element::Wind, Element::Earth, Element::Water, Element::Fire][..] } else { &[Element::Wind, Element::Earth, Element::Fire] };
                        let pick = picks[roll(picks.len() as u32) as usize];
                        inputs[i] = Input { stick: Vec2::new(wish.dot(camera.right()), wish.dot(camera.heading)), jump: roll(3) > 0, dash: roll(4) == 0, special: roll(4) == 0, roll: roll(9) == 0, spell: roll(4) == 0, other: roll(4) == 0, attack: roll(5) == 0, pick: Some(pick), ..IDLE };
                    }
                    let by = |p: &crate::Player| n > 0 && [2, 4].iter().any(|&k| light::within(&lamps(&w)[k], p.pos));
                    let now = std::array::from_fn(|i| Input { special: inputs[i].special && !w.players[i].as_ref().is_some_and(by), ..inputs[i] });
                    w.step(now);
                    for &i in who {
                        let p = pos(&w, i);
                        assert!(p.z < wall, "{n} {who:?} {seed} {p}");
                    }
                }
            }
        }
    }

    /// 건너간 다음에는 저장했다 이어도 다리와 두 문이 그대로다.
    #[test]
    fn a_crossed_fall_stays_crossed_after_loading() {
        // 적의 수가 다르면 다른 배치로 보아 처음부터 시작한다.
        let mut w = World::new(Level::of(Place::Crystal));
        w.level.floor_mut().camp = Some(CAMPS[1]);
        w.join(1);
        w.step([IDLE; 2]);
        while !past(&w) {
            w.step([w.bot(0), w.bot(1)]);
        }
        let mut again = World::new(Level::of(Place::Crystal));
        assert!(again.restore(&w.save()));
        again.join(0);
        again.level.enemies.clear();
        put(&mut again, 0, Vec3::new(12.0, DECK, -36.0), Vec3::Z);
        assert!([CROSSED, EYES[0], EYES[1]].into_iter().all(|g| again.level.group_on(g, again.tick)));
        for _ in 0..1200 {
            again.step([again.bot(0), IDLE]);
        }
        assert!(past(&again) && again.falls == 0, "{}", pos(&again, 0));
    }
}
