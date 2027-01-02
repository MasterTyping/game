//! 정원의 쌍둥이 나선 나무. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이다. 이미 2단 점프를 하므로 위로 갈수록 단을 더 높였다.

use glam::{Vec2, Vec3};

use super::TREE;
use crate::camera::{Shot, View, Way};
use crate::castle::{HEDGE, Swap, Wind, sees_enemy};
use crate::current::Current;
use crate::level::{EnemyKind, Level, Look, Switch, SwitchKind};
use crate::rooms::{Bot, bell, plate, slide};
use crate::rpg::{BOULDER, Skill};
use crate::spell::{Spell, Whirl};
use crate::tips::Tip;
use crate::{Input, Player, RADIUS, World};

pub(super) const WIDE: f32 = 48.0;
const DEEP: [f32; 2] = [-24.0, 24.0];
/// 줄기의 가운데. 아래의 자리는 모두 여기서부터 잰다.
pub(super) const AXIS: f32 = 24.0;
/// 들어서는 자리와 나오는 쪽.
pub(crate) const ENTER: (Vec3, Vec3) = (Vec3::new(AXIS - 5.0, 0.0, 20.5), Vec3::X);
/// 끝난 뒤 앞마당으로 나가는 문의 자리와 나오는 쪽. 나무 꼭대기에 있다.
pub(super) const LEAVE: (Vec3, Vec3) = (Vec3::new(AXIS + 3.0, 50.0, -4.4), Vec3::Z);

/// 줄기 밑의 흙 구슬.
const ORB: usize = TREE + 1;
/// 돌기둥이 누르는 동안 첫 뿌리에 말뚝이 핀다.
const SEED: usize = TREE + 2;
/// 첫 뿌리에 닿으면 남은 사람이 오를 뿌리가 나온다.
const ROOTED: usize = TREE + 3;
/// 돌풍으로 돌리면 옹이 웅덩이가 찬다.
const VANE: usize = TREE + 4;
/// 웅덩이를 건너면 그 자리에 가지가 자란다.
const LEAP: usize = TREE + 5;
/// 떠올라야 보이는 물받이. 막이 걷히고 위로 가는 가지가 나온다.
const CUP: usize = TREE + 6;
/// 남쪽 막 너머의 발판. 누르는 동안 북쪽 웅덩이가 찬다.
const PRESS: usize = TREE + 7;
/// 북쪽 끝에 닿으면 남쪽의 남은 가지가 나온다.
const HIGH: usize = TREE + 8;
/// 남쪽 끝의 물받이. 꼭대기를 덮은 것이 걷히고 말뚝이 핀다.
const CROWN: usize = TREE + 9;
/// 덩굴로 꼭대기에 닿으면 남쪽의 마지막 가지가 나온다.
const LAST: usize = TREE + 10;
/// 줄기를 도는 바람길이 돌기둥에 걸려 사람을 내려놓으면, 갈라지는 두 가지가 나온다.
const HELD: usize = TREE + 11;

const ORB_SPOT: Vec3 = Vec3::new(0.0, 1.4, 11.0);
const SEED_SPOT: Vec3 = Vec3::new(11.6, 0.0, 19.0);
const VANE_SPOT: Vec3 = Vec3::new(8.5, 21.9, -2.0);
const CUP_SPOT: Vec3 = Vec3::new(-14.0, 30.4, 17.0);
const PRESS_SPOT: Vec3 = Vec3::new(6.4, 35.0, 19.3);
const CROWN_SPOT: Vec3 = Vec3::new(8.5, 43.5, 0.0);
/// 덩굴이 붙는 자리. 안쪽에 두면 바닥의 모서리가 덩굴 위로 솟아 발이 걸린다. 바닥에서는 너무 가파르거나 멀고, 돌기둥이나 북쪽 끝에서만 걸린다.
const ROOT_STAKE: Vec3 = Vec3::new(-1.95, 12.4, 14.6);
const TOP_STAKE: Vec3 = Vec3::new(0.0, 50.0, -6.05);

/// 바람길이 스치고 지나는 옹이 턱에서 돌기둥을 세울 자리.
pub const SNAG: Vec3 = Vec3::new(-5.5, 30.6, -8.3);

/// 가지의 윗면 가운데와 폭. 남쪽 계단이 앞에, 북쪽 계단이 뒤에 온다.
const SPOTS: [(Vec3, Vec2); 20] = [
    (Vec3::new(0.0, 0.0, 20.5), Vec2::new(48.0, 48.0)),
    (Vec3::new(-8.0, 4.2, 6.0), Vec2::new(4.0, 4.0)),
    (Vec3::new(-13.5, 8.3, 6.5), Vec2::new(4.0, 4.0)),
    (Vec3::new(-6.5, 12.4, 13.5), Vec2::new(9.0, 7.0)),
    (Vec3::new(10.0, 12.4, 11.0), Vec2::new(7.0, 7.0)),
    (Vec3::new(16.5, 12.4, 6.3), Vec2::new(5.0, 4.6)),
    (Vec3::new(16.0, 20.4, 0.0), Vec2::new(8.0, 8.0)),
    (Vec3::new(2.0, 23.7, -12.5), Vec2::new(8.0, 6.0)),
    (Vec3::new(-13.0, 27.0, -11.0), Vec2::new(7.5, 7.0)),
    (Vec3::new(-16.0, 28.0, 3.0), Vec2::new(8.0, 7.0)),
    (Vec3::new(-6.2, 30.6, -8.2), Vec2::new(7.0, 5.0)),
    (Vec3::new(-15.0, 35.0, 13.0), Vec2::new(8.0, 7.0)),
    (Vec3::new(1.0, 35.0, 16.0), Vec2::new(6.0, 6.0)),
    (Vec3::new(12.0, 38.5, 12.0), Vec2::new(6.0, 6.0)),
    (Vec3::new(17.0, 42.0, 0.0), Vec2::new(7.0, 7.0)),
    (Vec3::new(10.0, 46.2, 0.0), Vec2::new(4.0, 6.0)),
    (Vec3::new(0.0, 50.0, 0.0), Vec2::new(12.0, 12.0)),
    (Vec3::new(-17.0, 35.0, 3.0), Vec2::new(6.0, 6.0)),
    (Vec3::new(-11.0, 38.0, -10.0), Vec2::new(7.0, 6.0)),
    (Vec3::new(1.5, 40.4, -20.5), Vec2::new(5.0, 5.0)),
];
const GROUND: usize = 0;
const ROOT: usize = 3;
const SHAFT: usize = 5;
const EAST: usize = 6;
/// 채우고 얼려서 디디는 웅덩이. 건넌 뒤에는 같은 자리에 가지가 있다.
const KNOT: usize = 7;
const WEST_HIGH: usize = 8;
const WEST: usize = 9;
/// 바람길을 막을 옹이 턱.
const BURL: usize = 10;
const FORTH: usize = 11;
const SOUTH: [usize; 4] = [12, 13, 14, 15];
const TOP: usize = 16;
const NORTH: [usize; 3] = [17, 18, 19];
/// 줄기 속에 숨어 있다가 같은 번호가 켜지면 나오는 가지.
const HIDDEN: [(usize, usize); 11] = [(1, ROOTED), (2, ROOTED), (KNOT, LEAP), (BURL, CUP), (FORTH, CUP), (SOUTH[0], HELD), (NORTH[0], HELD), (NORTH[1], HIGH), (SOUTH[1], HIGH), (SOUTH[2], HIGH), (SOUTH[3], LAST)];
/// 흙의 룬이 있는 선반. 돌기둥으로는 닿으므로 물받이를 채울 때까지 덮어 둔다.
const SHELF: Vec3 = Vec3::new(20.0, 31.6, 14.0);

/// `at`은 방의 서쪽 끝 x다.
pub(super) fn build(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + AXIS + x, y, z);
    let shift = Vec3::X * (at + AXIS);
    // 카메라가 나무 바깥을 돌므로 네 면 모두 낮은 울타리다.
    l.chamber([at, at + WIDE], DEEP, [HEDGE; 4]);
    l.wall(v(-5.0, 0.0, -5.0), v(5.0, 49.3, 5.0), Look::Stage);
    // 늘 있는 가지와 줄기 속에 숨은 가지. 위의 것이 모두 숨어 있어 단을 건너뛸 수 없다.
    for n in [ROOT, 4, SHAFT, EAST, WEST_HIGH, WEST, TOP, NORTH[2]] {
        l.slab(SPOTS[n].0 + shift, SPOTS[n].1, Look::Stage);
    }
    for (n, group) in HIDDEN {
        let (top, wide) = SPOTS[n];
        // 북쪽 첫 가지는 서쪽 가지 위를 비스듬히 지난다. 가지가 지날 자리에는 돌기둥이 서지 않아 물받이를 회오리로만 채운다.
        let from = Vec3::Y * if n == NORTH[0] { 29.0 } else { top.y };
        let block = l.slab(from + shift, wide, Look::Stage);
        slide(l, group, block, top - from, true);
    }

    // 1 돌기둥과 덩굴: 발판에 솟은 기둥 위에서만 첫 뿌리의 말뚝에 덩굴이 걸린다.
    l.switch(SwitchKind::Orb(Skill::Earth), ORB, ORB_SPOT + shift);
    plate(l, SEED, SEED_SPOT + shift, None);
    l.anchor(ROOT_STAKE + shift, Some(SEED));
    l.switch(SwitchKind::Touch, ROOTED, v(-6.5, 13.4, 13.5));
    // 뿌리의 밑에서 뛰어 바람개비를 건드리지 못하게 한다.
    l.wall(v(-11.0, 9.7, 10.0), v(-2.0, 11.7, 17.0), Look::Unseen);
    l.add_enemy(EnemyKind::Chaser, v(10.0, 13.0, 10.0), Vec3::X);
    // 2 뿌리 사이 갱
    l.wall(v(12.0, 12.4, 3.2), v(20.0, 19.7, 3.8), Look::Prop);
    l.wall(v(13.5, 15.4, 8.8), v(19.5, 22.4, 9.6), Look::Prop);
    l.wall(v(12.0, 12.4, 3.8), v(20.0, 19.7, 4.0), Look::Rough);
    l.wall(v(13.5, 15.4, 8.6), v(19.5, 21.7, 8.8), Look::Rough);
    // 3 돌풍과 얼리기: 바람개비가 채운 옹이 웅덩이를 얼려 딛고 건넌다. 넓어서 그냥은 닿지 않는다.
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(VANE, VANE_SPOT + shift, None) });
    l.slab(v(8.5, 20.15, -2.0), Vec2::splat(2.4), Look::Stage);
    l.pool(SPOTS[KNOT].0 + shift, SPOTS[KNOT].1, 1.2, Some(VANE));
    l.switch(SwitchKind::Touch, LEAP, v(-13.0, 28.0, -11.0));
    l.add_enemy(EnemyKind::Spiky, v(-14.5, 27.6, -12.5), Vec3::X);
    // 4 물줄기와 회오리: 물받이 앞의 턱이 높아 막의 천장까지 떠오른 사람만 채운다.
    // 천장이 낮아 뛰어서는 머리를 부딪고 바로 떨어지고, 그동안 물이 샌다.
    l.switches.push(Switch { kind: SwitchKind::Basin, ..bell(CUP, CUP_SPOT + shift, None) });
    l.wall(v(-19.5, 29.0, 10.6), v(-8.5, 29.4, 18.4), Look::Stage);
    l.wall(v(-19.5, 29.0, 10.4), v(-8.5, 31.45, 10.6), Look::Prop);
    for (from, to, look) in [
        (v(-24.0, 21.0, 6.6), v(-5.0, 33.2, 6.8), Look::Barrier),
        (v(-24.0, 33.0, -3.0), v(-5.0, 33.2, 6.6), Look::Barrier),
        // 천장 위로 올라서도 넘겨 뿌리지 못한다.
        (v(-24.0, 33.2, -3.0), v(-5.0, 60.0, 6.8), Look::Unseen),
    ] {
        let veil = l.wall(from, to, look);
        slide(l, CUP, veil, Vec3::Y * 120.0, true);
    }
    // 줄기의 옹이에서 깨어난 바람이 나무를 한 바퀴 감는다. 그대로 두면 제자리로 되돌아오고, 돌기둥에 걸리면 솟구쳐 다음 가지에 내려놓는다.
    let round = [v(-5.4, 29.5, -2.2), v(-8.4, 29.2, -1.6), v(-11.4, 29.1, 0.4), v(-12.7, 29.1, 4.0), v(-10.6, 29.5, 7.6), v(-5.6, 30.1, 9.4), v(0.0, 30.6, 9.8), v(5.4, 31.0, 8.6), v(9.2, 31.4, 4.8), v(10.2, 31.8, -0.4), v(8.6, 32.1, -5.4), v(4.6, 32.4, -8.8), v(0.4, 32.6, -10.0)];
    let past = [v(-3.4, 32.6, -9.4), v(-7.2, 32.5, -7.6), v(-10.8, 32.2, -5.4), v(-14.2, 31.2, -3.2), v(-16.4, 29.8, 0.0), v(-16.8, 28.65, 3.8)];
    let flung = [v(-2.2, 33.6, -9.6), v(-4.6, 35.2, -8.6), v(-7.4, 36.4, -5.8), v(-10.0, 37.4, -1.4), v(-11.6, 37.6, 4.0), v(-12.8, 37.0, 8.4), v(-14.6, 35.65, 13.0)];
    l.current(Current { speed: 12.0, wakes: Some(CUP), stop: Some(SNAG + shift), arrive: Some(HELD), ..Current::new(&[&[&round[..], &past].concat(), &[&round[..], &flung].concat()]) });
    // 5 돌기둥과 얼리기: 1P가 남쪽에서 막 너머의 발판을 누르는 동안 2P가 북쪽에서 물을 얼려 건넌다.
    let cage = |x: f32, y: f32, z: f32| PRESS_SPOT + shift + Vec3::new(x, y, z);
    plate(l, PRESS, cage(0.0, 0.0, 0.0), None);
    l.slab(cage(0.0, 0.0, 0.0), Vec2::splat(3.0), Look::Stage);
    for side in [-1.0, 1.0] {
        l.wall(cage(side * 1.4 - 0.1, 0.0, -1.5), cage(side * 1.4 + 0.1, 4.3, 1.5), Look::Barrier);
        l.wall(cage(-1.3, 0.0, side * 1.4 - 0.1), cage(1.3, 4.3, side * 1.4 + 0.1), Look::Barrier);
    }
    l.wall(cage(-1.5, 4.3, -1.5), cage(1.5, 4.5, 1.5), Look::Barrier);
    l.pool(SPOTS[NORTH[1]].0 + shift, SPOTS[NORTH[1]].1, 1.2, Some(PRESS));
    // 닿는 거리가 3 m라, 밑이나 가장자리에서 뛰어오른 사람에게 닿지 않게 안쪽 구석에 둔다.
    l.switch(SwitchKind::Touch, HIGH, v(3.0, 41.4, -21.5));
    // 6 보아 둔 선반과 덩굴 승강기. 승강기에서 아래 단으로 건너뛰지 못하게 위까지 와야 움직인다.
    l.slab(SHELF + shift, Vec2::new(6.0, 5.0), Look::Stage);
    l.mover(v(15.5, 31.9, 17.5), v(15.5, 35.9, 17.5), Vec2::splat(3.0), 7.0, 0.0);
    l.floor_mut().movers.last_mut().expect("방금 넣었다").group = Some(CUP);
    l.floor_mut().finds.push((v(21.0, 32.4, 14.0), BOULDER));
    // 7 물줄기와 덩굴: 1P가 물받이를 채우면 꼭대기가 열리고, 2P가 북쪽 끝에서 덩굴로 올라 1P의 마지막 가지를 내놓는다.
    l.switches.push(Switch { kind: SwitchKind::Basin, ..bell(CROWN, CROWN_SPOT + shift, None) });
    l.slab(CROWN_SPOT + shift - Vec3::Y, Vec2::splat(2.6), Look::Stage);
    l.anchor(TOP_STAKE + shift, Some(CROWN));
    let lid = l.wall(v(-6.6, 46.4, -6.6), v(6.6, 60.0, 6.6), Look::Unseen);
    slide(l, CROWN, lid, Vec3::Y * 40.0, true);
    // 닫혀 있는 것이 보이게 꼭대기를 막으로 덮는다. 걷히면 바닥 속으로 꺼진다.
    let film = l.wall(v(-5.9, 50.2, -5.9), v(5.9, 50.4, 5.9), Look::Barrier);
    slide(l, CROWN, film, Vec3::NEG_Y * 0.6, true);
    // 남쪽에서는 짝이 먼저 오른 뒤에야 건넌다.
    let side = l.wall(v(6.6, 45.0, -24.0), v(7.0, 60.0, 24.0), Look::Unseen);
    slide(l, LAST, side, Vec3::Y * 40.0, true);
    // 북쪽 끝에서 뛰어서는 닿지 않고 올라선 다음에만 닿는다.
    l.switch(SwitchKind::Touch, LAST, v(0.0, 51.0, -3.0));
    // 8 꼭대기에서 만나기
    l.switch(SwitchKind::Touch, TREE, v(-3.5, 51.0, 1.0));

    for top in [10.5, 21.0, 31.5, 40.5] {
        l.net([at, at + WIDE], DEEP, top);
    }

    let floor = l.floor_mut();
    // 마른 그루터기: 변신을 배운 뒤 다시 오면 날아올라 구멍에 든다. 혼자면 누구든 태운다.
    // 첫 뿌리로 질러가지 못하게, 구멍을 덮은 것이 걷힐 때까지 잠들어 있다.
    floor.winds.push(Wind { pos: v(-16.5, 0.0, 12.0), radius: 2.2, height: 26.0, group: Some(CUP), on: false, anyone: false });
    floor.swaps.push(Swap::Wind(floor.winds.len() - 1, true));
    let hollow = v(-21.5, 24.0, 17.0);
    floor.coins.extend([(-10.0, 1.5, 0.0), (0.0, 1.5, -11.0), (10.0, 1.5, 0.0), (4.7, 9.4, 16.8), (-0.6, 13.0, 15.0), (10.0, 13.4, 11.0), (1.0, 24.9, -12.5), (3.0, 24.9, -12.5), (-17.0, 36.0, 11.0), (17.0, 43.0, 2.0), (0.0, 47.0, -12.5), (15.8, 37.0, 14.5), (17.6, 34.8, 14.2), (19.0, 32.9, 14.0)].map(|(x, y, z)| v(x, y, z)));
    floor.coins.extend([-1.6, -0.8, 0.0, 0.8, 1.6].map(|x| hollow + Vec3::new(x, 1.0, 0.0)));
    floor.camps.extend([(3.0, 0.0, 21.0), (-9.5, 12.4, 11.5), (13.5, 20.4, 1.0), (-18.5, 28.0, 0.5), (-17.5, 35.0, 11.0), (0.5, 40.4, -21.8), (16.5, 42.0, 1.0), (3.0, 50.0, 3.0)].map(|(x, y, z)| v(x, y, z)));
    for (spot, big) in [(v(-20.0, 0.8, 18.0), false), (v(18.0, 21.2, -2.5), false), (v(-10.5, 27.8, -13.0), false), (v(-12.5, 35.8, 11.0), true), (v(-3.0, 50.8, 4.0), false), (hollow + Vec3::new(-1.0, 0.8, 1.5), true)] {
        l.add_fruit(spot, big);
    }
    l.slab(hollow, Vec2::splat(5.0), Look::Stage);
    // 앞의 장면을 풀기 전에 돌기둥으로 질러가지 못하게 덮어 둔다.
    for (group, from, to) in [
        // 물받이의 방: 뿌리에서 구멍을 거치거나 막의 동쪽 끝을 돌아 들지 못한다.
        (CUP, v(-24.0, 22.6, 6.8), v(-5.0, 23.2, 24.0)),
        (CUP, v(-5.0, 22.6, 6.6), v(-4.8, 60.0, 24.0)),
        // 선반과 승강기. 모서리에 발이 걸리지 않게 넉넉히 두른다.
        (CUP, v(13.6, 30.5, 11.1), v(23.4, 60.0, 19.4)),
        // 옹이 턱의 돌기둥에서 북쪽 끝으로 건너뛰지 못한다. 북쪽 웅덩이에서 건너는 길은 비워 둔다.
        (HIGH, v(-6.9, 30.0, -12.8), v(6.0, 60.0, -12.4)),
        // 남쪽 끝의 물받이와 턱
        (HIGH, v(6.8, 41.6, -1.7), v(10.2, 60.0, 1.7)),
    ] {
        let cover = l.wall(from, to, Look::Unseen);
        slide(l, group, cover, Vec3::Y * 120.0, true);
    }
    // 돌기둥은 문이 지나는 자리에 서지 않는다. 바닥 속의 좁쌀이 두 귀퉁이 사이를 비스듬히 지나, 장면이 풀릴 때까지 그 위를 비운다.
    for (group, from, to) in [
        (LEAP, v(7.4, 19.8, -4.0), v(20.0, 60.0, 4.0)),
        (HIGH, v(-9.3, 26.5, -14.4), v(-20.0, 60.0, 6.5)),
        (LAST, v(4.0, 40.0, -23.0), v(-14.5, 60.0, -7.0)),
    ] {
        let mote = l.wall(from, from + Vec3::splat(0.02), Look::Unseen);
        slide(l, group, mote, to - from, true);
    }

    // 갱은 바깥에서 옆으로 본다. 나머지는 줄기를 가운데 두고 오르는 사람을 따라 돌고, 꼭대기에서는 물러나 하늘까지 담는다.
    l.zone(v(13.0, 11.9, 3.8), v(20.0, 22.0, 8.8), View::side(Vec3::NEG_X, v(16.5, 0.0, 0.0)));
    l.shot(v(-6.5, 49.5, -6.5), v(6.5, 60.0, 6.5), View::far(Vec3::NEG_Z, 19.0, 9.0, 1.0));
    // 줄기만 보면 다음 가지가 화면 옆으로 밀려나므로, 오르며 도는 쪽을 비스듬히 본다. 북쪽 계단은 거꾸로 돈다.
    let around = Shot { back: 12.5, up: 6.0, ahead: 3.0, aim: 2.0, lens: 62.0, solid: true };
    l.shot(v(-25.0, 34.9, -25.0), v(5.0, 49.4, 7.5), View::Chase { way: Way::Round { axis: shift, turn: 0.35 }, shot: around });
    l.shot(v(-25.0, -20.0, -25.0), v(25.0, 60.0, 25.0), View::Chase { way: Way::Round { axis: shift, turn: -0.6 }, shot: around });
    l.floor_mut().reveals.push((1, View::fixed(v(26.0, 4.0, 56.0), v(0.0, 25.0, 0.0))));
    // 깨어난 바람을 따라 눈이 줄기를 돌고, 걸린 바람이 닿은 데에서는 건너편에서 두 가지를 담고, 꼭대기에서는 올라온 길을 내려다본다.
    l.beat(CUP, 90, View::glide([v(-25.0, 36.0, 16.0), v(4.0, 38.0, 27.0)], [v(-10.0, 29.6, 5.0), v(6.0, 31.0, 6.0)]));
    l.beat(HELD, 90, View::glide([v(-27.0, 45.0, 22.0), v(-20.0, 47.0, 28.0)], [v(-9.0, 35.0, 6.0), v(-7.0, 35.0, 8.0)]));
    l.beat(TREE, 74, View::glide([v(6.0, 55.0, 17.0), v(14.0, 63.0, 25.0)], [v(0.0, 51.0, 0.0), v(0.0, 44.0, -3.0)]));
}

/// 지금 할 일. 나무는 한 줄로 이어지므로 멀리 있어도 알린다.
pub(crate) fn tip(w: &World, i: usize) -> Option<Tip> {
    let Some(floor) = &w.level.floor else { return None };
    let shift = Vec3::X * (super::SPANS[1][0] + AXIS);
    let on = |group| w.level.group_on(group, w.tick);
    let held = floor.currents.iter().any(|c| c.stop == Some(SNAG + shift) && c.delivers());
    let full = |n: usize| floor.pools.iter().any(|p| p.top == SPOTS[n].0 + shift && p.full());
    let whirled = floor.spells.whirl.is_some();
    let say = |at: Vec3, spell| Some(Tip { at: at + shift, spell });
    if !on(ORB) {
        say(ORB_SPOT, None)
    } else if !on(ROOTED) {
        if on(SEED) {
            say(ROOT_STAKE, Some(Spell::Vine))
        } else if w.own(i, Spell::Pillar) {
            say(SEED_SPOT, Some(Spell::Pillar))
        } else {
            say(SEED_SPOT, None)
        }
    } else if !on(LEAP) {
        if full(KNOT) { say(SPOTS[KNOT].0, Some(Spell::Frost)) } else { say(VANE_SPOT, Some(Spell::Gust)) }
    } else if !on(CUP) {
        if whirled { say(CUP_SPOT, Some(Spell::Jet)) } else { say(CUP_SPOT, Some(Spell::Whirl)) }
    } else if !on(HELD) {
        if held { say(SPOTS[WEST].0, None) } else { say(SNAG, Some(Spell::Pillar)) }
    } else if !on(HIGH) {
        if on(PRESS) || full(NORTH[1]) { say(SPOTS[NORTH[1]].0, Some(Spell::Frost)) } else { say(PRESS_SPOT, Some(Spell::Pillar)) }
    } else if !on(CROWN) {
        say(CROWN_SPOT, Some(Spell::Jet))
    } else if !on(LAST) {
        say(TOP_STAKE, Some(Spell::Vine))
    } else if !on(TREE) {
        say(Vec3::new(-3.5, 51.0, 1.0), None)
    } else {
        None
    }
}

/// 다음에 디딜 가지. 갈라진 뒤에는 `goal`이 있는 계단으로, 아니면 갈림길로 돌아간다.
fn next(here: usize, goal: usize) -> usize {
    let ways = [(0..=FORTH).chain(SOUTH).chain([TOP]).collect::<Vec<_>>(), (0..=FORTH).chain(NORTH).collect()];
    for way in ways {
        let find = |n: usize| way.iter().position(|&m| m == n);
        if let (Some(from), Some(to)) = (find(here), find(goal)) {
            return way[if to > from { from + 1 } else { from.saturating_sub(1).max(to) }];
        }
    }
    let side = if SOUTH.contains(&here) { &SOUTH[..] } else { &NORTH };
    side.iter().position(|&n| n == here).filter(|&n| n > 0).map_or(FORTH, |n| side[n - 1])
}

/// 디디고 선 가지. 떠 있거나 곧 사라질 것을 디뎠으면 마지막으로 디딘 가지다.
fn perch(p: &Player, shift: Vec3) -> usize {
    let spot = |of: Vec3| {
        let on = |&(_, &(top, wide)): &(usize, &(Vec3, Vec2))| (top.y - of.y).abs() < 1.8 && (of.x - top.x).abs() < wide.x / 2.0 + 0.6 && (of.z - top.z).abs() < wide.y / 2.0 + 0.6;
        SPOTS.iter().enumerate().find(on).map(|s| s.0)
    };
    let foot = shift + Vec3::Y * RADIUS;
    p.ground.and_then(|_| spot(p.pos - foot)).or_else(|| spot(p.safe - foot)).unwrap_or(GROUND)
}

/// 북쪽 웅덩이를 채우는 발판이 눌렸거나 이미 찼는지.
fn pressed(w: &World) -> bool {
    let north = SPOTS[NORTH[1]].0 + Vec3::X * (super::SPANS[1][0] + AXIS);
    w.level.group_on(PRESS, w.tick) || w.level.floor.iter().flat_map(|f| &f.pools).any(|p| p.top.distance(north) < 0.1 && p.full())
}

/// 지금 가야 할 가지. 갈라진 뒤에는 1P가 남쪽, 2P가 북쪽을 맡는다. 혼자면 두 계단을 오간다.
fn target(w: &World, i: usize) -> usize {
    let on = |group| w.level.group_on(group, w.tick);
    let duo = !w.solo();
    let first = !duo || i == 0;
    if !on(LEAP) {
        WEST_HIGH
    } else if !on(CUP) {
        WEST
    } else if !on(HIGH) {
        if first && !(pressed(w) && !duo) { SOUTH[0] } else { NORTH[2] }
    } else if !on(CROWN) {
        if first { SOUTH[2] } else { NORTH[2] }
    } else if duo && first {
        if on(LAST) { TOP } else { SOUTH[2] }
    } else {
        NORTH[2]
    }
}

/// `i`번 사람이 다음에 뛰어오를 가지의 윗면 가운데와 폭. 아직 나오지 않았거나 다 왔으면 없다.
pub fn step(w: &World, i: usize) -> Option<(Vec3, Vec2)> {
    let shift = Vec3::X * (super::SPANS[1][0] + AXIS);
    let p = w.players[i].as_ref().filter(|p| p.active() && p.stream.is_none())?;
    let on = |group| w.level.group_on(group, w.tick);
    if !on(ROOTED) || on(TREE) {
        return None;
    }
    let (here, goal) = (perch(p, shift), target(w, i));
    let to = Some(next(here, goal)).filter(|_| here != goal)?;
    // 바람길이 데려가는 사이는 뛰어서 건너지 못한다.
    let ridden = (here, to) == (BURL, FORTH) || (here, to) == (WEST, FORTH);
    let out = !HIDDEN.iter().any(|&(n, group)| n == to && !w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0));
    (out && !ridden).then_some((SPOTS[to].0 + shift, SPOTS[to].1))
}

/// 이 스킬을 맡은 사람인지. 혼자면 둘 다 쓴다.
fn mine(bot: &Bot, spell: Spell) -> bool {
    bot.w.solo() || Spell::of(spell.element(), bot.i) == spell
}

/// 원소를 고르고 스킬을 쓴다. 물줄기는 누르고 있는다.
fn cast(bot: &Bot, spell: Spell) -> Input {
    let (p, element) = (bot.p, spell.element());
    if bot.w.element(bot.i) != Some(element) {
        return Input { pick: Some(element).filter(|_| p.held.pick.is_none()), ..Input::default() };
    }
    let own = Spell::of(element, bot.i) == spell;
    let press = spell == Spell::Jet || p.spell_wait == 0 && !if own { p.held.spell } else { p.held.other };
    Input { spell: own && press, other: !own && press, ..Input::default() }
}

/// `stand`에 서서 `at`을 보고 스킬을 쓴다.
fn aimed(bot: &Bot, stand: Vec3, at: Vec3, spell: Spell) -> Input {
    let p = bot.p;
    let way = (at - p.pos).with_y(0.0).normalize_or_zero();
    if (stand - p.pos).with_y(0.0).length() > 0.7 {
        bot.walk(stand)
    } else if p.facing.dot(way) < 0.95 {
        bot.walk(p.pos + way * 0.4)
    } else {
        cast(bot, spell)
    }
}

/// 웅덩이를 얼려 딛고 `far`로 건넌다. 물이 덜 찼으면 `stand`에서 기다린다.
fn cross(bot: &Bot, shift: Vec3, n: usize, far: usize, stand: Vec3) -> Input {
    let (w, p) = (bot.w, bot.p);
    let (top, wide) = SPOTS[n];
    let top = top + shift;
    let Some(pool) = w.level.floor.as_ref().and_then(|f| f.pools.iter().find(|p| p.top == top)) else { return Input::default() };
    let on_ice = p.ground.is_some() && p.pos.y > top.y && w.level.ground_below(p.pos).is_some_and(|g| g.look == Look::Ice);
    // 뜬 채로 웅덩이의 가운데를 지났으면 건너편으로 간다.
    let ahead = (SPOTS[far].0 + shift - p.pos).with_y(0.0).length() < (SPOTS[far].0 + shift - top).with_y(0.0).length();
    if on_ice || p.ground.is_none() && ahead {
        return spring(bot, SPOTS[far].0 + shift, SPOTS[far].1);
    }
    if p.ground.is_none() || pool.until > w.tick + 150 {
        return spring(bot, top, wide);
    }
    if pool.level >= 0.95 && !pool.frozen(w.tick) && mine(bot, Spell::Frost) { aimed(bot, stand, top, Spell::Frost) } else { bot.walk(stand) }
}

/// 방 안에 있고 아직 끝내지 않았을 때의 자동 입력. 끝낸 뒤 나가는 것은 `garden::bot`이 한다.
pub(super) fn bot(bot: &Bot, at: f32) -> Input {
    let (w, p) = (bot.w, bot.p);
    let shift = Vec3::X * (at + AXIS);
    let q = p.pos - shift;
    let on = |group| bot.on(group);
    let here = perch(p, shift);
    let foe = |input: Input| Input { attack: input.attack || sees_enemy(w, bot.i) && w.level.enemies.iter().any(|e| e.alive && e.pos.distance(p.pos) < 9.0 && (e.pos.y - p.pos.y).abs() < 1.5), ..input };
    let spells = &w.level.floor.as_ref().expect("방 안이다").spells;
    let under = w.level.ground_below(p.pos).filter(|g| g.dist < 4.0).map(|g| g.look);

    if q.y > if p.ground.is_some() { 49.0 } else { 50.3 } {
        // 다음 방으로는 함께 가므로 둘 다 오른 뒤에 다가간다.
        let all = w.players.iter().flatten().all(|p| p.ground.is_some() && p.pos.y > 50.0);
        return bot.walk(if !on(LAST) { Vec3::new(0.0, 50.0, -3.5) } else if all { Vec3::new(-3.5, 50.0, 1.0) } else { Vec3::new(2.0, 50.0, 1.0) } + shift);
    }
    // 놓은 덩굴이 있으면 끝까지 달린다.
    let bridge = spells.vine.as_ref().filter(|v| (v.foot - p.pos).with_y(0.0).length() < 1.8 || under == Some(Look::Vine));
    if let Some(v) = bridge.filter(|v| v.tip.y > q.y - 1.0) {
        return bot.walk(v.tip + (v.tip - v.foot).with_y(0.0).normalize() * 2.5);
    }

    if !on(ROOTED) && q.y > SPOTS[ROOT].0.y {
        return bot.walk(SPOTS[ROOT].0 + shift);
    }
    if here == GROUND {
        return foe(if !on(ORB) {
            around(bot, q, ORB_SPOT, shift)
        } else if !on(ROOTED) {
            first_root(bot, shift, under)
        } else {
            let (top, wide) = SPOTS[1];
            let near = around(bot, q, top, shift);
            if (top - q).with_y(0.0).length() < 9.0 { spring(bot, top + shift, wide) } else { near }
        });
    }
    let goal = target(w, bot.i);
    if here == goal {
        return match goal {
            WEST => cup(bot, shift, spells.whirl.as_ref()),
            n if n == SOUTH[0] => {
                // 짝이 웅덩이 앞에 온 다음에 누른다.
                let stand = Vec3::new(2.6, 35.0, 17.4) + shift;
                let ready = w.players[1 - bot.i].as_ref().is_none_or(|m| (m.pos - shift - SPOTS[NORTH[0]].0).length() < 4.0);
                if !on(PRESS) && ready { aimed(bot, stand, PRESS_SPOT + shift, Spell::Pillar) } else { bot.walk(stand) }
            }
            n if n == SOUTH[2] && !on(CROWN) => aimed(bot, Vec3::new(15.0, 42.0, 0.0) + shift, CROWN_SPOT + shift, Spell::Jet),
            n if n == NORTH[2] && on(CROWN) => aimed(bot, SPOTS[n].0 + shift, TOP_STAKE + shift, Spell::Vine),
            WEST_HIGH => foe(bot.walk(SPOTS[WEST_HIGH].0 + shift)),
            n => bot.walk(SPOTS[n].0 + shift),
        };
    }
    let to = next(here, goal);
    if [(WEST, BURL), (BURL, FORTH)].contains(&(here, to)) {
        return if goal == WEST { bot.walk(SPOTS[WEST].0 + shift) } else { snag(bot, shift, here) };
    }
    if to == KNOT && !on(LEAP) {
        let stand = Vec3::new(13.2, 20.4, if bot.i == 0 { -1.0 } else { -3.0 }) + shift;
        return if on(VANE) { cross(bot, shift, KNOT, WEST_HIGH, stand) } else if mine(bot, Spell::Gust) { aimed(bot, stand, VANE_SPOT + shift, Spell::Gust) } else { bot.walk(stand) };
    }
    if to == NORTH[1] && !on(HIGH) {
        return cross(bot, shift, NORTH[1], NORTH[2], Vec3::new(-15.2, 35.0, 1.2) + shift);
    }
    let (top, wide) = SPOTS[to];
    if HIDDEN.iter().any(|&(n, group)| n == to && !w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0)) {
        return bot.walk(SPOTS[here].0 + shift);
    }
    if (here, to) == (SHAFT, EAST) { shaft(bot, q) } else { foe(spring(bot, top + shift, wide)) }
}

/// 줄기를 돌아 `goal`로 간다.
fn around(bot: &Bot, q: Vec3, goal: Vec3, shift: Vec3) -> Input {
    let turn = |a: Vec3| a.x.atan2(a.z);
    let gap = (turn(goal) - turn(q) + 3.0 * std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    if gap.abs() < 1.2 {
        return bot.walk(goal + shift);
    }
    let ahead = turn(q) + 0.5 * gap.signum();
    bot.walk(Vec3::new(ahead.sin(), 0.0, ahead.cos()) * 13.0 + shift)
}

/// 발판에 돌기둥을 세우고 그 위에서 첫 뿌리에 덩굴을 건다. 둘이면 2P가 발판에 서서 기둥을 타고 오른다.
fn first_root(bot: &Bot, shift: Vec3, under: Option<Look>) -> Input {
    let (w, p) = (bot.w, bot.p);
    let plate = SEED_SPOT + shift;
    let pillar = w.level.floor.as_ref().and_then(|f| f.spells.pillar.as_ref()).filter(|p| p.foot.distance(plate) < 0.5);
    if matches!(under, Some(Look::Pillar(_))) && p.ground.is_some() && mine(bot, Spell::Vine) {
        let up = p.pos.y > 3.3;
        return if up { aimed(bot, plate, ROOT_STAKE + shift, Spell::Vine) } else { bot.walk(plate) };
    }
    let stand = plate + Vec3::new(-4.0, 0.0, 1.0);
    match pillar {
        Some(post) if mine(bot, Spell::Vine) && post.until > w.tick + 200 => spring(bot, post.tip, Vec2::splat(2.0)),
        None if mine(bot, Spell::Pillar) => {
            let ready = w.players[1 - bot.i].as_ref().is_none_or(|m| m.ground.is_some() && (m.pos - plate).length() < 1.1);
            if ready { aimed(bot, stand, plate, Spell::Pillar) } else { bot.walk(stand) }
        }
        None => bot.walk(plate),
        _ => bot.walk(stand),
    }
}

/// 2P의 회오리에 떠서 1P가 물받이를 채운다.
fn cup(bot: &Bot, shift: Vec3, whirl: Option<&Whirl>) -> Input {
    let p = bot.p;
    let cup = CUP_SPOT + shift;
    let stand = Vec3::new(-15.4, 28.0, 3.0) + shift;
    let Some(whirl) = whirl.filter(|c| c.until > bot.w.tick + 60) else {
        return if p.ground.is_some() && mine(bot, Spell::Whirl) { aimed(bot, stand, cup, Spell::Whirl) } else { bot.walk(stand - Vec3::X * 2.0) };
    };
    if !mine(bot, Spell::Jet) {
        return bot.walk(stand);
    }
    let way = (cup - p.pos).with_y(0.0).normalize();
    let turned = p.facing.dot(way) > 0.8;
    Input { stick: bot.walk(whirl.wind.pos + way * 0.9).stick, ..if turned { cast(bot, Spell::Jet) } else { Input::default() } }
}

/// 옹이 턱에 돌기둥을 세우고, 서쪽 가지로 돌아가 바람길을 탄다. 둘이면 2P가 바람길 앞에서 기다린다.
fn snag(bot: &Bot, shift: Vec3, here: usize) -> Input {
    let p = bot.p;
    if p.stream.is_some() {
        return Input::default();
    }
    let floor = bot.w.level.floor.as_ref().expect("방 안이다");
    let long = floor.spells.pillar.as_ref().is_some_and(|p| p.until > bot.w.tick + 330);
    let set = bot.on(HELD) || floor.currents.iter().any(|c| c.stop == Some(SNAG + shift) && c.delivers()) && long;
    let (burl, wide) = SPOTS[BURL];
    if set || !mine(bot, Spell::Pillar) {
        let aside = if set { Vec3::new(-12.7, 28.0, 3.6) } else { Vec3::new(-16.0, 28.0, 2.0) };
        return if here == BURL { spring(bot, SPOTS[WEST].0 + shift, SPOTS[WEST].1) } else { bot.walk(aside + shift) };
    }
    if here == BURL { aimed(bot, Vec3::new(-8.1, 30.6, -8.3) + shift, SNAG + shift, Spell::Pillar) } else { spring(bot, burl + shift, wide) }
}

/// 뿌리 사이를 남북으로 차며 오른다.
fn shaft(bot: &Bot, q: Vec3) -> Input {
    let p = bot.p;
    let feet = q.y - RADIUS;
    let middle = Vec3::new(bot.p.pos.x - q.x + 16.5, 0.0, 6.3);
    if feet > 19.8 || q.z < 3.8 {
        return Input { jump: p.vel.y > 0.0, ..bot.walk(middle.with_z(0.0)) };
    }
    if p.ground.is_some() && (middle - p.pos).with_y(0.0).length() > 1.0 {
        return bot.walk(middle);
    }
    let way = if p.vel.z.abs() > 0.5 { p.vel.z.signum() } else { p.wall.map_or(-1.0, |(n, _)| n.z) };
    let jump = if p.wall.is_some() || p.ground.is_some() { !p.held.jump } else { p.vel.y > 0.0 };
    let camera = bot.w.cameras[bot.i];
    Input { stick: Vec2::new(camera.right().z, camera.heading.z) * way, jump, ..Default::default() }
}

/// 윗면이 `goal`이고 폭이 `wide`인 자리로 뛰어 건넌다. 한 번으로 모자라면 꼭대기에서 한 번 더 뛴다.
pub(super) fn spring(bot: &Bot, goal: Vec3, wide: Vec2) -> Input {
    let p = bot.p;
    let feet = p.pos.y - RADIUS;
    let to = (goal - p.pos).with_y(0.0);
    // 자리의 가장자리까지
    let gap = (Vec2::new(to.x, to.z).abs() - wide / 2.0).max(Vec2::ZERO).length();
    let dir = to.normalize_or_zero();
    if p.ground.is_some() && gap < 0.6 && goal.y > feet + 1.0 {
        // 바로 밑에서 뛰면 머리를 부딪친다.
        return bot.walk(p.pos - to.normalize_or(Vec3::Z) * 3.0);
    }
    let jump = if p.ground.is_some() {
        let edge = bot.w.level.ground_below(p.pos + dir * (0.5 + p.speed() * 0.03)).is_none_or(|g| g.dist > RADIUS + 1.0);
        !p.held.jump && gap > 0.0 && (edge && goal.y > feet - 6.0 || goal.y > feet + 0.4 && gap < 3.0)
    } else if p.vel.y > 1.5 {
        true
    } else {
        let high = feet - goal.y;
        let fall = p.vel.y * p.vel.y + 60.0 * high;
        let time = if fall > 0.0 { (p.vel.y + fall.sqrt()) / 30.0 } else { 0.0 };
        p.air_jump && !p.held.jump && (high < 0.3 || p.speed() * time < gap + 0.6)
    };
    // 아직 자리의 밑면보다 낮으면 그 밑으로 들어가지 않는다.
    let low = p.ground.is_none() && feet + 1.2 < goal.y && gap < 2.5;
    Input { jump, ..bot.walk(if low { p.pos + dir * (gap - 0.7) } else { goal }) }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{State, World};
    use crate::castle::Place;
    use crate::rpg::{Element, Ware};

    /// 방 하나만 있는 층.
    pub(crate) fn alone(wide: f32, last: usize, build: fn(&mut Level, f32)) -> Level {
        let mut l = Level::rooms(Place::Garden, &[[0.0, wide]], wide);
        build(&mut l, 0.0);
        l.floor_mut().last = Some(last);
        l
    }

    /// 끝날 때까지 돌리고 틱을 돌려준다. `flip`의 틱마다 그 사람이 들어오거나 나간다.
    pub(crate) fn finish(w: &mut World, bot: fn(&Bot, f32) -> Input, last: usize, flip: Option<(&[u32], usize)>, seconds: u32) -> u32 {
        let mut walked = 0.0;
        let (mut stay, mut most) = ((Vec3::ZERO, 0), (Vec3::ZERO, 0));
        // 0틱에는 모든 스위치가 켜진 것으로 보인다.
        w.step([Input::default(); 2]);
        let start = w.tick;
        while !w.level.group_on(last, w.tick) {
            assert!(w.tick - start < seconds * 60, "{seconds}초 안에 못 끝냈다: {flip:?} {:?}", w.players.iter().flatten().map(|p| (p.pos, p.vel)).collect::<Vec<_>>());
            if let Some((_, i)) = flip.filter(|f| f.0.contains(&w.tick)) {
                if w.players[i].is_some() { w.leave(i) } else { w.join(i) }
            }
            let inputs = std::array::from_fn(|i| match &w.players[i] {
                Some(p) if p.state == State::Active => bot(&Bot::new(w, i, p), 0.0),
                _ => Input::default(),
            });
            w.step(inputs);
            walked += w.players.iter().flatten().next().map_or(0.0, |p| p.pos.distance(p.prev_pos).min(1.0));
            // 한자리에 머문 동안. 장면으로 멈춘 틱은 세지 않는다.
            if let Some(p) = w.players.iter().flatten().next().filter(|_| !w.paused()) {
                stay = if p.pos.distance(stay.0) > 1.5 { (p.pos, 0) } else { (stay.0, stay.1 + 1) };
                most = if stay.1 > most.1 { stay } else { most };
            }
        }
        let ticks = w.tick - start;
        println!("{:.0}초, {walked:.0}m, 떨어짐 {}, 기절 {}, 머문 {:.1}초 {:.0}", ticks as f32 / 60.0, w.falls, w.faints, most.1 as f32 / 60.0, most.0);
        // 혼자서는 기다리지 않는다. 가장 오래 머무는 데는 비탈 앞에서 공이 될 적과 싸우는 5.4초다.
        assert!(!w.solo() || flip.is_some() || ![TREE, super::super::MEADOW].contains(&last) || most.1 < 330, "{most:?}");
        ticks
    }

    /// 이정표까지 오며 켠 것.
    const DONE: [&[usize]; 8] = [
        &[],
        &[ORB, ROOTED],
        &[ORB, ROOTED],
        &[ORB, ROOTED, VANE, LEAP],
        &[ORB, ROOTED, VANE, LEAP, CUP, HELD],
        &[ORB, ROOTED, VANE, LEAP, CUP, HELD, HIGH],
        &[ORB, ROOTED, VANE, LEAP, CUP, HELD, HIGH],
        &[ORB, ROOTED, VANE, LEAP, CUP, HELD, HIGH, CROWN, LAST],
    ];

    fn from_camp(players: &[usize], camp: Option<usize>) -> World {
        let mut w = World::new(alone(WIDE, TREE, build));
        [Skill::WallKick, Skill::DoubleJump, Skill::Wind, Skill::Water].into_iter().for_each(|s| w.party.learn(s));
        w.level.floor_mut().camp = camp;
        let done = DONE[camp.unwrap_or(0)];
        if done.contains(&ORB) {
            w.party.learn(Skill::Earth);
        }
        w.level.switches.iter_mut().filter(|s| done.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        w.level.gates.iter_mut().filter(|g| done.contains(&g.group)).for_each(|g| g.t = 1.0);
        players.iter().for_each(|&i| w.join(i));
        w
    }

    #[test]
    fn everyone_climbs_the_tree_from_every_camp() {
        for players in [&[0][..], &[1], &[0, 1]] {
            for camp in 0..DONE.len() {
                print!("{players:?} {camp}: ");
                finish(&mut from_camp(players, Some(camp)), bot, TREE, None, 180);
            }
        }
    }

    #[test]
    fn joining_or_leaving_never_blocks_the_tree() {
        for tick in (200..6000).step_by(400) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                // 바뀐 채로 끝까지 가기도 하고, 곧 되돌리기도 한다.
                for ticks in [&[tick][..], &[tick, tick + 400]] {
                    print!("{players:?} {ticks:?}: ");
                    finish(&mut from_camp(players, Some(0)), bot, TREE, Some((ticks, i)), 240);
                }
            }
        }
    }

    /// `camp`까지 온 뒤의 방에서 `on`도 켜 둔다. 장화를 신어 가장 높이 뛴다.
    fn before(camp: usize, on: &[usize]) -> World {
        let mut w = from_camp(&[0, 1], Some(camp));
        w.party.wares.push(Ware::Boots);
        w.level.switches.iter_mut().filter(|s| on.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        w.level.gates.iter_mut().filter(|g| on.contains(&g.group)).for_each(|g| g.t = 1.0);
        w
    }

    /// `from`의 곳곳에서 `lift`만큼 뜬 채로 `to`의 곳곳으로 두 번 뛰어 `group`이 켜지는지 본다.
    fn leaps(w: &mut World, from: (Vec3, Vec2), lift: f32, to: (Vec3, Vec2), group: usize) -> bool {
        let shift = Vec3::X * AXIS;
        let edge = |(top, wide): (Vec3, Vec2), x: f32, z: f32| top + shift + Vec3::new(x * (wide.x / 2.0 - 0.1), 0.0, z * (wide.y / 2.0 - 0.1));
        let grid = [-1.0, 0.0, 1.0];
        let all = || grid.iter().flat_map(|&x| grid.map(|z| (x, z)));
        all().any(|(x, z)| {
            all().any(|(tx, tz)| {
                [8, 16, 24, 32, 44].iter().any(|&wait| {
                    let p = w.players[0].as_mut().unwrap();
                    p.pos = edge(from, x, z) + Vec3::Y * (RADIUS + lift);
                    (p.vel, p.air_jump, p.state, p.held) = (Vec3::ZERO, true, State::Active, Input::IDLE);
                    (0..140).any(|t| {
                        let p = w.players[0].as_ref().unwrap();
                        let first = if lift > 0.0 { 0 } else { 2 };
                        // 뜬 곳에서는 땅에서처럼 뛰어오르게 한다.
                        let jump = t >= first && t < first + wait - 1 || t > first + wait;
                        let input = Input { jump, ..Bot::new(w, 0, p).walk(edge(to, tx, tz)) };
                        if t == 0 && lift > 0.0 {
                            w.players[0].as_mut().unwrap().vel.y = 16.2;
                        }
                        w.step([input, Input::default()]);
                        w.level.group_on(group, w.tick)
                    })
                })
            })
        })
    }

    /// 장화를 신고 도움닫기를 해서 휘어 돌며 두 번 뛰기를 `tries`번 해서 `to`에 내려서거나 `group`을 켜는지. `by`는 도는 자리다.
    /// `cast`면 `from`의 가운데에서 그쪽을 보고 세운 돌기둥이나 회오리에서 뛴다. 붙들어 두지만, 한 번에 3초가 안 걸리므로 둘일 때 남는 시간 안에 든다.
    fn roams(w: &mut World, i: usize, from: (Vec3, Vec2), cast: Option<Vec3>, by: Option<Vec3>, to: (Vec3, Vec2), group: usize, tries: usize) -> bool {
        let shift = Vec3::X * AXIS;
        let mut seed = 7u64;
        let mut roll = move |low: f32, high: f32| {
            [13, -7, 17].iter().for_each(|&n: &i32| seed ^= if n > 0 { seed << n } else { seed >> -n });
            low + (high - low) * (seed >> 40) as f32 / (1 << 24) as f32
        };
        w.level.enemies.clear();
        w.drain = false;
        let put = |w: &mut World, at: Vec3| {
            let p = w.players[i].as_mut().unwrap();
            (p.pos, p.prev_pos, p.safe, p.stood) = (at + Vec3::Y * RADIUS, at + Vec3::Y * RADIUS, at + Vec3::Y * RADIUS, at.y);
            (p.vel, p.state, p.held, p.spell_wait, p.air_jump) = (Vec3::ZERO, State::Active, Input::IDLE, 0, true);
            w.heroes = Default::default();
            w.step([Input::IDLE; 2]);
        };
        let mut spot = |(top, wide): (Vec3, Vec2), out: f32| top + Vec3::new(roll(-0.5, 0.5) * (wide.x + out), 0.0, roll(-0.5, 0.5) * (wide.y + out));
        let mut start = (from.0, from.1 - 0.1);
        if let Some(way) = cast {
            put(w, from.0 + shift);
            use_spell(w, i, from.0, way.normalize(), [Element::Earth, Element::Wind][i]);
            let spells = &mut w.level.floor_mut().spells;
            // 돌기둥은 꼭대기에서, 회오리는 쓴 자리에서 시작한다.
            start = match (&mut spells.pillar, &mut spells.whirl) {
                (Some(p), _) => { p.until = u32::MAX; (p.tip - shift, Vec2::splat(2.0)) }
                (_, Some(c)) => { c.until = u32::MAX; (from.0, Vec2::splat(0.5)) }
                _ => return false,
            };
            (0..40).for_each(|_| w.step([Input::IDLE; 2]));
        }
        (0..tries).any(|n| {
            // 도는 자리의 반대쪽 끝에서 도움닫기를 한다.
            let goal = spot(to, 0.0) + shift;
            let line = start.0.lerp(to.0, 0.5 + spot((Vec3::ZERO, Vec2::ONE), 0.0).x);
            let bend = spot((by.unwrap_or(line), Vec2::ZERO), if by.is_some() { 3.0 } else { 16.0 }) + shift;
            let half = Vec3::new(start.1.x, 0.0, start.1.y) / 2.0;
            let back = (start.0 - bend + shift).with_y(0.0).normalize_or_zero() * 9.0;
            put(w, spot((start.0 + back.clamp(-half, half), Vec2::ZERO), 0.4) + shift);
            // 회오리로 만든 자리에서는 먼저 그 안으로 들어가 떠오른다.
            let rise = w.level.floor.as_ref().unwrap().spells.whirl.as_ref().map(|c| (c.wind.pos, spot((Vec3::ZERO, Vec2::ONE), 0.0).x * 60.0 + 50.0));
            let [first, second] = [spot((Vec3::ZERO, Vec2::ONE), 0.0).x + 0.5, spot((Vec3::ZERO, Vec2::ONE), 0.0).x + 0.5];
            let (mut turned, mut jumped) = (by.is_none() && n % 3 == 0, None);
            for t in 0..240 {
                let p = w.players[i].as_ref().unwrap();
                turned |= (bend - p.pos).with_y(0.0).length() < 1.0;
                let aim = match rise { Some((eye, wait)) if (t as f32) < wait => eye, _ if turned => goal, _ => bend };
                let way = (aim - p.pos).with_y(0.0).normalize_or_zero();
                // 가장자리에서 뛰거나 아무 때나 뛴다.
                let edge = w.level.ground_below(p.pos + way * 0.35).is_none_or(|g| g.dist > 1.2);
                let ready = rise.is_none_or(|(_, wait)| t as f32 >= wait);
                if jumped.is_none() && ready && (edge || n % 4 == 0 && t as f32 > first * 40.0) {
                    jumped = Some(t);
                }
                let again = 30 + (second * 35.0) as i32;
                let jump = jumped.is_some_and(|f| t < f + again - 2 || t >= f + again);
                let mut inputs = [Input::IDLE; 2];
                // 멀면 스틱을 끝까지 민다.
                let far = if (aim - p.pos).with_y(0.0).length() > 2.5 { way * 40.0 } else { aim - p.pos };
                inputs[i] = Input { jump, ..Bot::new(w, i, p).walk(p.pos + far) };
                w.step(inputs);
                let p = w.players[i].as_ref().unwrap();
                let q = p.pos - shift - Vec3::Y * RADIUS - to.0;
                if w.level.group_on(group, w.tick) || p.ground.is_some() && q.y.abs() < 0.2 && q.with_y(0.0).length() < 8.0 {
                    return true;
                }
                if p.state != State::Active || p.pos.y < start.0.y.min(to.0.y) - 1.0 {
                    return false;
                }
            }
            false
        })
    }

    /// `i`가 한 번 스킬을 쓴다.
    fn use_spell(w: &mut World, i: usize, at: Vec3, face: Vec3, element: Element) {
        let p = w.players[i].as_mut().unwrap();
        (p.pos, p.vel, p.facing) = (at + Vec3::new(AXIS, RADIUS, 0.0), Vec3::ZERO, face);
        for input in [Input { pick: Some(element), swift: true, ..Input::IDLE }, Input::IDLE, Input { spell: true, ..Input::IDLE }, Input::IDLE] {
            let mut inputs = [Input::IDLE; 2];
            inputs[i] = input;
            w.step(inputs);
        }
    }

    #[test]
    fn the_first_root_needs_a_pillar_and_a_vine() {
        // 바닥에서도, 돌기둥 위에서 뛰어도 첫 뿌리에 닿지 않는다.
        for lift in [0.0, 3.0] {
            let ring = (Vec3::new(-6.5, 0.0, 14.0), Vec2::new(16.0, 14.0));
            assert!(!leaps(&mut before(0, &[ORB]), ring, lift, SPOTS[ROOT], ROOTED), "{lift}");
        }
        // 발판에 서서 말뚝을 켜도 바닥에서는 덩굴이 걸리지 않는다.
        let mut w = before(0, &[ORB, SEED]);
        w.party.learn(Skill::Earth);
        for x in -2..12 {
            for z in 8..24 {
                let at = Vec3::new(x as f32 * 2.0, 0.0, z as f32);
                use_spell(&mut w, 1, at, (ROOT_STAKE - at).with_y(0.0).normalize(), Element::Earth);
                assert!(w.level.floor.as_ref().unwrap().spells.vine.is_none(), "{at}");
            }
        }
    }

    #[test]
    fn the_knot_needs_a_gust_and_frost() {
        for lift in [0.0, 1.6] {
            // 물이 차 있어도 얼리지 않으면 건너지 못한다.
            for on in [&[][..], &[VANE]] {
                let mut w = before(2, on);
                (0..100).for_each(|_| w.step([Input::IDLE; 2]));
                for to in [WEST_HIGH, KNOT] {
                    assert!(!leaps(&mut w, SPOTS[EAST], lift, SPOTS[to], LEAP), "{lift} {on:?} {to}");
                }
            }
        }
        // 뛰거나 때려서는 바람개비가 돌지 않는다.
        assert!(!leaps(&mut before(2, &[]), SPOTS[EAST], 0.0, (VANE_SPOT, Vec2::splat(2.0)), VANE));
    }

    #[test]
    fn the_cup_needs_a_whirl_under_the_jet() {
        // 뛰면서 뿌려서는 새는 물이 더 많다.
        for boots in [false, true] {
            for beat in 1..50 {
                let mut w = before(3, &[]);
                if !boots {
                    w.party.wares.clear();
                }
                let feet = Vec3::new(-15.0, 28.0, 5.8);
                let to = (CUP_SPOT - feet).with_y(0.0).normalize();
                let p = w.players[0].as_mut().unwrap();
                (p.pos, p.vel, p.facing) = (feet + Vec3::new(AXIS, RADIUS, 0.0), Vec3::ZERO, to);
                w.step([Input { pick: Some(Element::Water), swift: true, ..Input::IDLE }, Input::IDLE]);
                for t in 0..1200 {
                    let input = Input { spell: true, jump: t % (beat + 3) < beat, ..Input::IDLE };
                    w.step([input, Input::IDLE]);
                }
                assert!(!w.level.group_on(CUP, w.tick), "장화 {boots} {beat}");
            }
        }
        // 돌기둥은 서지 않는다.
        for x in -20..-12 {
            for z in 0..7 {
                let mut w = before(3, &[]);
                use_spell(&mut w, 0, Vec3::new(x as f32 + 0.5, 28.0, z as f32 - 0.2), Vec3::Z, Element::Earth);
                use_spell(&mut w, 0, Vec3::new(x as f32 + 0.5, 28.0, z as f32 - 0.2), Vec3::NEG_Z, Element::Earth);
                assert!(w.level.floor.as_ref().unwrap().spells.pillar.as_ref().is_none_or(|p| p.foot.y < 27.9), "{x} {z}");
            }
        }
        // 막 안에서 물받이로 뛰어들거나 천장을 넘지도 못한다.
        for from in [SPOTS[WEST_HIGH], SPOTS[WEST]] {
            for to in [(CUP_SPOT, Vec2::new(9.0, 9.0)), SPOTS[10]] {
                let mut w = before(3, &[]);
                w.level.switches.iter_mut().filter(|s| s.group == CUP).for_each(|s| s.kind = SwitchKind::Touch);
                assert!(!leaps(&mut w, from, 1.6, to, CUP), "{to:?}");
            }
        }
    }

    /// 바람길은 돌기둥에 걸려야만 다음 가지에 내려놓고, 그러지 않으면 제자리로 돌아온다. 걸린 뒤에는 짝도 그리로 온다.
    #[test]
    fn the_stream_needs_a_pillar_in_its_way() {
        let lap = |w: &mut World, i: usize| {
            let at = Vec3::new(AXIS - 12.7, 28.0 + RADIUS, 3.6);
            let p = w.players[i].as_mut().unwrap();
            (p.pos, p.prev_pos, p.safe, p.vel, p.adrift) = (at, at, at, Vec3::ZERO, 0);
            let mut rode = false;
            for _ in 0..600 {
                w.step([Input::IDLE; 2]);
                let p = w.players[i].as_ref().unwrap();
                rode |= p.stream.is_some();
                if rode && p.ground.is_some() {
                    break;
                }
            }
            assert!(rode && w.falls == 0);
            w.players[i].as_ref().unwrap().pos - Vec3::X * AXIS
        };
        for (i, element) in [(0, None), (1, Some(Element::Wind)), (1, Some(Element::Earth)), (0, Some(Element::Wind)), (0, Some(Element::Earth))] {
            let mut w = before(3, &[CUP]);
            (0..100).for_each(|_| w.step([Input::IDLE; 2]));
            if let Some(element) = element {
                use_spell(&mut w, i, Vec3::new(-8.1, 30.6, -8.3), Vec3::X, element);
                (0..50).for_each(|_| w.step([Input::IDLE; 2]));
            }
            let held = (i, element) == (0, Some(Element::Earth));
            let end = lap(&mut w, 1 - i);
            let to = SPOTS[if held { FORTH } else { WEST }].0;
            assert!((end - to).length() < 5.0 && w.level.group_on(HELD, w.tick) == held, "{i} {element:?}: {end}");
            if held {
                w.level.floor_mut().spells.pillar = None;
                assert!((lap(&mut w, i) - to).length() < 5.0);
            }
        }
        // 뛰어서 다음 가지에 올라도 갈라지는 가지는 나오지 않고, 거기서 건너갈 데도 없다.
        let v = |x: f32, z: f32| Some(Vec3::new(x, 0.0, z));
        let burl = at(-8.1, 30.6, -8.3);
        nobody_alone(&[
            ("바람길에 걸리지 않고 남쪽 턱", 3, &[CUP], 0, SPOTS[FORTH], None, None, LEDGE, HIGH, 300),
            ("바람길에 걸리지 않고 북쪽 끝", 3, &[CUP], 0, SPOTS[FORTH], None, None, SPOTS[NORTH[2]], HIGH, 300),
            ("옹이 턱의 돌기둥에서 북쪽 끝", 3, &[CUP], 0, burl, v(1.0, 0.0), None, SPOTS[NORTH[2]], HIGH, 400),
            ("옹이 턱의 회오리에서 북쪽 끝", 3, &[CUP], 1, burl, v(1.0, 0.0), None, SPOTS[NORTH[2]], HIGH, 300),
            ("갈라진 뒤 옹이 턱의 돌기둥에서 북쪽 끝", 4, &[PRESS], 0, burl, v(1.0, 0.0), None, SPOTS[NORTH[2]], HIGH, 400),
            ("돌아서 옹이 턱의 돌기둥에서 북쪽 끝", 4, &[PRESS], 0, burl, v(1.0, 0.0), v(-7.0, -13.5), SPOTS[NORTH[2]], HIGH, 400),
        ]);
    }

    #[test]
    fn the_twin_stairs_need_a_pillar_and_frost() {
        // 막을 친 발판은 밟을 수 없다.
        assert!(!leaps(&mut before(4, &[]), SPOTS[SOUTH[0]], 0.0, (PRESS_SPOT, Vec2::splat(2.6)), PRESS));
        // 북쪽 끝은 물이 차 있어도 뛰어서는 닿지 않는다.
        for lift in [0.0, 1.6] {
            for from in [NORTH[0], WEST_HIGH] {
                let mut w = before(4, &[PRESS]);
                (0..100).for_each(|_| w.step([Input::IDLE; 2]));
                for to in [NORTH[1], NORTH[2]] {
                    assert!(!leaps(&mut w, SPOTS[from], lift, SPOTS[to], HIGH), "{lift} {from} {to}");
                }
            }
        }
    }

    #[test]
    fn the_top_needs_a_jet_and_a_vine() {
        let high = |on: &[usize]| {
            let mut w = before(6, on);
            w.level.switches.iter_mut().filter(|s| on.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
            (0..60).for_each(|_| w.step([Input::IDLE; 2]));
            w
        };
        for lift in [0.0, 1.6] {
            // 물받이를 채우기 전에는 덮여 있고, 채운 뒤에도 덩굴 없이는 닿지 않는다.
            for (on, from) in [(&[][..], SOUTH[2]), (&[][..], NORTH[2]), (&[CROWN][..], NORTH[2])] {
                for group in [LAST, TREE] {
                    assert!(!leaps(&mut high(on), SPOTS[from], lift, SPOTS[TOP], group), "{lift} {on:?} {from}");
                }
            }
        }
        // 돌기둥에 올라도 남쪽에서는 짝보다 먼저 오르지 못한다.
        for lift in [0.0, 3.0] {
            assert!(!leaps(&mut high(&[CROWN]), SPOTS[SOUTH[2]], lift, SPOTS[TOP], TREE), "{lift}");
        }
    }

    /// 길이 아니지만 디딜 수 있는 자리.
    const LEDGE: (Vec3, Vec2) = (Vec3::new(8.5, 42.5, 0.0), Vec2::new(2.6, 2.6));
    const ROOF: (Vec3, Vec2) = (Vec3::new(6.4, 39.5, 19.3), Vec2::new(3.0, 3.0));

    /// 혼자서 되는지 본다. 이름, 이정표, 켜 둔 것, 사람, 떠나는 자리, 스킬을 쓰는 쪽, 도는 자리, 닿을 자리, 켜질 것, 횟수.
    type Try<'a> = (&'a str, usize, &'a [usize], usize, (Vec3, Vec2), Option<Vec3>, Option<Vec3>, (Vec3, Vec2), usize, usize);

    fn nobody_alone(tries: &[Try]) {
        let open: Vec<&str> = tries.iter().filter(|&&(_, camp, on, i, from, cast, by, to, group, count)| {
            let mut w = before(camp, on);
            (0..100).for_each(|_| w.step([Input::IDLE; 2]));
            roams(&mut w, i, from, cast, by, to, group, count)
        }).map(|t| t.0).collect();
        assert!(open.is_empty(), "혼자 지나간다: {open:?}");
    }

    /// 한 점에 선다.
    const fn at(x: f32, y: f32, z: f32) -> (Vec3, Vec2) {
        (Vec3::new(x, y, z), Vec2::ONE)
    }

    #[test]
    fn a_running_jump_does_not_cross_the_knot_or_the_twin_stairs() {
        let v = |x: f32, z: f32| Some(Vec3::new(x, 0.0, z));
        nobody_alone(&[
            ("바람개비 턱의 돌기둥", 2, &[], 0, at(9.5, 20.15, -2.0), v(-0.95, -0.33), v(2.0, -7.5), SPOTS[WEST_HIGH], LEAP, 400),
            ("동쪽 가지의 돌기둥", 2, &[], 0, at(14.5, 20.4, -3.0), v(-2.43, -0.94), None, SPOTS[WEST_HIGH], LEAP, 400),
            ("동쪽 가지의 회오리", 2, &[], 1, at(14.0, 20.4, -3.0), v(-1.0, -0.3), v(2.0, -7.5), SPOTS[WEST_HIGH], LEAP, 300),
            ("동쪽 가지", 2, &[], 0, SPOTS[EAST], None, v(3.0, -8.0), SPOTS[WEST_HIGH], LEAP, 300),
            ("북쪽 첫 가지의 돌기둥", 4, &[PRESS], 0, at(-17.5, 35.0, 2.1), v(1.7, -2.0), None, SPOTS[NORTH[2]], HIGH, 200),
            ("북쪽 첫 가지의 회오리", 4, &[PRESS], 1, at(-16.5, 35.0, 2.1), v(1.7, -2.0), None, SPOTS[NORTH[2]], HIGH, 300),
            ("북쪽 첫 가지", 4, &[PRESS], 0, SPOTS[NORTH[0]], None, None, SPOTS[NORTH[2]], HIGH, 900),
            ("서쪽 높은 가지의 돌기둥", 4, &[PRESS], 0, at(-13.0, 27.0, -11.5), v(1.0, -0.4), None, SPOTS[NORTH[2]], HIGH, 400),
        ]);
        // 길목의 어디에도 돌기둥은 서지 않는다.
        for (camp, (top, wide)) in [(2, SPOTS[EAST]), (2, at(8.5, 20.15, -2.0)), (4, SPOTS[WEST_HIGH]), (4, SPOTS[WEST]), (4, SPOTS[NORTH[0]])] {
            let mut w = before(camp, &[]);
            for (x, z) in [-0.45, -0.2, 0.0, 0.2, 0.45].iter().flat_map(|&x| [-0.45, -0.2, 0.0, 0.2, 0.45].map(|z| (x, z))) {
                for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                    w.players[0].as_mut().unwrap().spell_wait = 0;
                    use_spell(&mut w, 0, top + Vec3::new(x * wide.x, 0.0, z * wide.y), way, Element::Earth);
                    assert!(w.level.floor.as_ref().unwrap().spells.pillar.as_ref().is_none_or(|p| p.foot.y < top.y - 0.4), "{top} {x} {z} {way}");
                }
            }
        }
    }

    #[test]
    fn shelves_and_roofs_are_not_shortcuts() {
        let v = |x: f32, z: f32| Some(Vec3::new(x, 0.0, z));
        let shelf = (SHELF, Vec2::new(6.0, 5.0));
        let bed = (Vec3::new(-14.0, 29.4, 14.5), Vec2::new(11.0, 7.8));
        nobody_alone(&[
            ("동쪽 가지에서 선반", 2, &[], 0, at(17.0, 20.4, 0.0), v(0.0, 1.0), None, shelf, CUP, 200),
            ("건넌 뒤 동쪽 가지에서 선반", 3, &[], 0, at(17.0, 20.4, 0.0), v(0.0, 1.0), None, shelf, CUP, 400),
            ("뿌리에서 구멍", 2, &[], 0, at(-7.5, 12.4, 14.5), v(-1.0, 0.0), None, (Vec3::new(-21.5, 24.0, 17.0), Vec2::splat(5.0)), CUP, 400),
            ("막을 돌아 물받이", 3, &[], 0, SPOTS[WEST], None, v(-4.3, 6.5), bed, CUP, 400),
            ("우리 지붕에서 물받이 턱", 4, &[], 0, ROOF, None, None, LEDGE, HIGH, 400),
            ("남쪽 첫 가지에서 물받이 턱", 4, &[], 0, at(0.5, 35.0, 18.5), v(1.0, -0.3), None, LEDGE, HIGH, 300),
        ]);
    }

    #[test]
    fn a_running_jump_does_not_reach_the_top() {
        let v = |x: f32, z: f32| Some(Vec3::new(x, 0.0, z));
        let lip = (Vec3::new(3.5, 50.0, -5.6), Vec2::new(3.0, 0.6));
        nobody_alone(&[
            ("남쪽 끝", 5, &[CROWN], 0, SPOTS[SOUTH[2]], None, v(8.0, -8.0), lip, LAST, 300),
            ("물받이 턱", 5, &[CROWN], 0, LEDGE, None, v(8.0, -8.0), lip, LAST, 700),
            ("남쪽 끝의 돌기둥", 5, &[CROWN], 0, at(16.5, 42.0, -1.0), v(-2.0, -1.5), v(7.4, -8.0), lip, LAST, 200),
            ("남쪽 둘째 가지의 돌기둥", 5, &[CROWN], 0, at(12.0, 38.5, 12.0), v(-1.0, -1.0), None, SPOTS[TOP], LAST, 500),
            ("북쪽 끝", 5, &[CROWN], 0, SPOTS[NORTH[2]], None, None, SPOTS[TOP], LAST, 500),
            ("북쪽 끝의 돌기둥", 5, &[CROWN], 0, (SPOTS[NORTH[2]].0 - Vec3::Z * 0.6, Vec2::ONE), v(0.0, 1.0), None, SPOTS[TOP], LAST, 300),
            ("북쪽 둘째 가지의 돌기둥", 5, &[CROWN], 0, at(-9.8, 38.0, -9.4), v(1.0, 1.0), None, SPOTS[TOP], LAST, 500),
        ]);
    }

    /// 그루터기의 바람은 물받이를 채울 때까지 혼자인 1P를 태우지 않고, 태운 뒤에도 다음 장면으로 질러 주지 않는다.
    #[test]
    fn the_stump_wind_is_no_shortcut_for_one() {
        let shift = Vec3::X * AXIS;
        let press = (PRESS_SPOT, Vec2::splat(3.0));
        let cases = [(0, None, ROOTED, [SPOTS[ROOT], SPOTS[WEST], press]), (3, Some(CUP), HELD, [SPOTS[FORTH], SPOTS[NORTH[0]], press])];
        for (camp, lit, next, spots) in cases {
            let mut w = from_camp(&[0], Some(camp));
            w.party.wares.push(Ware::Boots);
            w.level.enemies.clear();
            w.drain = false;
            w.level.switches.iter_mut().filter(|s| lit == Some(s.group)).for_each(|s| s.on_until = u32::MAX);
            w.level.gates.iter_mut().filter(|g| lit == Some(g.group)).for_each(|g| g.t = 1.0);
            let mut top = 0.0f32;
            for (spot, wide) in spots {
                for (high, x, z) in [12.0, 16.0, 19.0, 21.0, 22.0].iter().flat_map(|&h| [-0.4, 0.0, 0.4].map(|x| (h, x))).flat_map(|(h, x)| [-0.4, 0.0, 0.4].map(|z| (h, x, z))) {
                    for (first, second) in [(0, 20), (0, 32), (12, 40), (24, 60)] {
                        let at = Vec3::new(-16.5, RADIUS, 12.0) + shift;
                        let p = w.players[0].as_mut().unwrap();
                        (p.pos, p.prev_pos, p.safe, p.vel, p.state, p.air_jump, p.held) = (at, at, at, Vec3::ZERO, State::Active, true, Input::IDLE);
                        let mut left = None;
                        for t in 0..360 {
                            let p = w.players[0].as_ref().unwrap();
                            top = top.max(p.pos.y);
                            if left.is_none() && (p.pos.y > high || t == 200) {
                                left = Some(t);
                            }
                            let goal = if left.is_some() { spot + shift + Vec3::new(x * wide.x, 0.0, z * wide.y) } else { at };
                            let since = left.map_or(-1, |l| t - l);
                            let jump = since >= first && since < second - 2 || since >= second;
                            let input = Input { jump, ..Bot::new(&w, 0, p).walk(goal) };
                            w.step([input, Input::IDLE]);
                            let p = w.players[0].as_ref().unwrap();
                            let off = p.pos - shift - Vec3::Y * RADIUS - spot;
                            assert!(!(p.ground.is_some() && off.y.abs() < 0.3 && off.x.abs() < wide.x / 2.0 + 0.5 && off.z.abs() < wide.y / 2.0 + 0.5), "{spot} {high} {first} {second}");
                            if since > 0 && (p.ground.is_some() || p.state != State::Active) {
                                break;
                            }
                        }
                    }
                }
            }
            assert!(!w.level.group_on(next, w.tick), "{lit:?}: 다음 장면을 풀었다");
            assert_eq!(top > 20.0, lit.is_some(), "{lit:?}: {top}");
        }
    }
}
