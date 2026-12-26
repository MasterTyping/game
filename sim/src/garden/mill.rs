//! 정원의 바람 풍차. 자리는 `docs/LEVEL_DESIGN.md` 5장의 것이고, x는 방의 서쪽 끝부터 잰다.
//! 통 하나를 옆에서 보며 47m를 오르고, 반쪽 열쇠를 쥐면 서쪽 끝의 빈 통으로 뛰어내려 맷돌 옆으로 나간다.

use glam::{Vec2, Vec3};

use super::{HALVES, MILL};
use crate::camera::{CLIMB, SECTION, Shot, View, Way};
use crate::castle::{Blade, Drop, Lamp, Mover};
use crate::level::{EnemyKind, Lesson, Level, Look, Sign, Switch, SwitchKind};
use crate::rooms::{Bot, bell, plate, slide};
use crate::rpg::Element;
use crate::spell::Spell;
use crate::{Input, World};

pub(super) const WIDE: f32 = 48.0;
/// 옆에서 보는 방이라 깊이는 우물처럼 얕다.
const DEEP: [f32; 2] = [-6.0, 6.0];
/// 들어서는 자리와 나오는 쪽.
pub(super) const ENTER: (Vec3, Vec3) = (Vec3::new(6.0, 0.0, 0.0), Vec3::X);
/// 끝난 뒤 앞마당으로 나가는 문의 자리와 나오는 쪽.
pub(super) const LEAVE: (Vec3, Vec3) = (Vec3::new(45.5, 0.0, 0.0), Vec3::NEG_X);

pub const KEY: usize = MILL + 1;
const SAILS: usize = MILL + 2;
pub const BRAKE: usize = MILL + 3;
const SCALE: usize = MILL + 4;
const GRIST: usize = MILL + 5;
const STONE: usize = MILL + 6;
const STEAM: usize = MILL + 7;
const BEAM: usize = MILL + 8;
/// 우리 속의 공이 앉을 접시와 바람개비.
const TRAY: f32 = 30.0;
const VANE: Vec3 = Vec3::new(22.5, 5.5, -1.2);
/// 솥과 그 밑의 화덕. 사람이 지나는 면보다 뒤에 있다.
const KETTLE: Vec3 = Vec3::new(22.0, 14.4, -2.5);
const STOVE: Vec3 = Vec3::new(22.0, 11.8, -2.5);
/// 저울 접시. 사람은 옆에서 보는 면을 벗어나지 못하므로 돌기둥만 누를 수 있다.
const PAN: Vec3 = Vec3::new(22.0, 35.5, -3.5);
/// 덩굴이 닿는 들보 너머.
const FAR: Vec3 = Vec3::new(39.6, 35.5, 0.0);
/// 반쪽 열쇠가 도는 자리.
pub const HALF: Vec3 = Vec3::new(7.0, 48.4, 0.0);
/// 뛰어내리는 통의 동쪽 끝.
const CHUTE: f32 = 3.8;
/// 통의 꼭대기.
const SKY: f32 = 60.0;

/// `at`은 방의 서쪽 끝 x다.
pub(super) fn build(l: &mut Level, at: f32) {
    let v = |x: f32, y: f32, z: f32| Vec3::new(at + x, y, z);
    let [north, south] = DEEP;
    // 밟는 통은 꼭대기의 폭 그대로이고, 탑이 좁아지는 것은 두꺼운 벽의 바깥이 보여 준다.
    l.ground([at, at + WIDE], DEEP);
    for (from, to, look) in [
        (v(-1.0, -2.0, north), v(0.0, SKY, south), Look::Stage), (v(WIDE, -2.0, north), v(WIDE + 1.0, SKY, south), Look::Stage),
        (v(-1.0, -2.0, north - 1.0), v(WIDE + 1.0, SKY, north), Look::Unseen), (v(-1.0, -2.0, south), v(WIDE + 1.0, SKY, south + 1.0), Look::Unseen),
    ] {
        l.wall(from, to, look);
    }
    let deck = |l: &mut Level, [west, east]: [f32; 2], y: f32| {
        l.slab(v((west + east) / 2.0, y, 0.0), Vec2::new(east - west, 12.0), Look::Stage);
    };
    let wall = |l: &mut Level, [west, east]: [f32; 2], [low, high]: [f32; 2]| l.wall(v(west, low, north), v(east, high, south), Look::Stage);

    for (span, y) in [([CHUTE, 12.0], 5.5), ([16.0, 30.6], 11.0), ([15.6, 25.2], 19.2), ([30.6, 41.4], 23.0), ([CHUTE, 16.0], 23.0), ([13.8, 24.0], 35.5), ([39.0, WIDE], 35.5), ([45.0, WIDE], 39.0), ([13.8, 44.0], 42.5), ([CHUTE, 18.0], 47.0)] {
        deck(l, span, y);
    }

    // 1 맷돌: 우리 속의 공을 회오리로 접시에 끌어다 놓고 바람개비를 돌리면 머리 위의 뚜껑이 빠진다.
    // 천장이 낮아 접시에 돌기둥은 솟지 못하고, 돌풍은 공을 더 멀리 민다.
    wall(l, [28.8, 36.0], [3.2, 3.8]);
    let cage = l.wall(v(28.8, 0.0, north), v(29.0, 3.2, south), Look::Barrier);
    slide(l, KEY, cage, Vec3::NEG_Y * 3.3, true);
    l.add_nest(EnemyKind::Chaser, v(35.2, 0.6, 0.0), Vec3::X);
    // 돌풍에 튕긴 공이 스쳐 가는 것만으로는 열리지 않게 짧게 눌린다.
    plate(l, STONE, v(TRAY, 0.0, 0.0), Some(4));
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(STONE, at * Vec3::X + VANE, Some(600)) });
    let lid = l.wall(v(12.0, 4.8, north), v(15.5, 5.5, south), Look::Gate(STONE));
    slide(l, STONE, lid, Vec3::NEG_Z * 14.0, true);
    wall(l, [15.5, 16.0], [4.8, 10.3]);

    // 2 솥: 물을 채우고 불을 지피면 김이 홈통의 뚜껑을 들어 올린다.
    for (kind, spot) in [(SwitchKind::Basin, KETTLE), (SwitchKind::Brazier, STOVE)] {
        l.switches.push(Switch { kind, ..bell(STEAM, at * Vec3::X + spot, Some(900)) });
    }
    let lid = l.wall(v(25.8, 22.3, north), v(30.6, 23.0, south), Look::Gate(STEAM));
    slide(l, STEAM, lid, Vec3::NEG_Z * 14.0, true);
    wall(l, [15.6, 16.0], [18.5, 22.3]);
    // 3 홈통: 뚜껑이 열리면 곡식이 가운데로 쏟아진다. 쏟아질 때는 벽에 붙어 미끄러지고 멎을 때 찬다. 얼려도 된다.
    // 서쪽 벽이 더 높아 다 오르면 동쪽 단에 올라선다.
    wall(l, [25.2, 25.8], [14.0, 24.6]);
    wall(l, [30.8, 31.4], [11.0, 22.3]);
    l.rough(at + 26.0, 1.0, [14.0, 22.3], DEEP);
    l.rough(at + 30.6, -1.0, [11.0, 22.3], DEEP);
    l.floor_mut().drops.push(Drop { top: v(28.3, 26.0, 0.0), floor: 11.0, period: 260, late: 0, lamp: false, when: Some((STEAM, true)), on: false, frost: Default::default() });

    // 4 날개 사이로: 두 날개가 번갈아 창을 가린다. 하나를 비킨 채로 얼려야 바람개비까지 바람이 통한다.
    for (x, phase) in [(42.4, 0.0), (43.9, 0.5)] {
        let sail = l.wall(v(x, 19.5, north), v(x + 0.4, 27.0, south), Look::Mover);
        let from = l.blocks[sail].center;
        l.floor_mut().movers.push(Mover { block: sail, from, to: from + Vec3::Y * 7.5, period: 240, phase, group: None, arm: None, frost: Default::default() });
    }
    l.switches.push(Switch { kind: SwitchKind::Vane, ..bell(SAILS, v(46.0, 25.5, 0.0), None) });
    l.wall(v(41.4, 23.0, north), v(41.7, 27.0, south), Look::Barrier);
    wall(l, [41.4, 41.7], [27.0, 34.8]);
    // 밑에서 날개 뒤로 들어가지 못하게 받친다.
    wall(l, [41.4, 41.7], [16.8, 22.3]);
    deck(l, [41.4, WIDE], 17.5);
    // 5 긴 들보. 문을 못 연 채 건너면 문 앞의 턱에 선다.
    wall(l, [13.0, 13.8], [27.0, 35.5]);
    wall(l, [13.0, 13.8], [41.8, 46.3]);
    let door = l.wall(v(13.0, 23.0, north), v(13.8, 27.0, south), Look::Gate(SAILS));
    slide(l, SAILS, door, Vec3::NEG_Z * 14.0, true);

    // 6 제동 장치: 막 너머 빈 통의 녹슨 덮개를 터뜨리면 속의 화로가 살아나 날개가 돌고 윗문이 열린다. 7 날개 위에서
    l.wall(v(CHUTE - 0.2, 4.0, north), v(CHUTE, 46.3, south), Look::Barrier);
    l.wall(v(2.4, 24.0, north), v(2.8, 27.4, south), Look::Cracked);
    l.switches.push(Switch { kind: SwitchKind::Brazier, ..bell(BRAKE, v(1.2, 25.0, 0.0), None) });
    for low in [23.4, 27.4] {
        let shelf = l.wall(v(0.0, low, north), v(2.8, low + 0.6, south), Look::Gate(KEY));
        slide(l, KEY, shelf, Vec3::NEG_Z * 14.0, true);
    }
    l.mover(v(6.4, 23.3, 0.0), v(6.4, 31.0, 0.0), Vec2::new(4.0, 6.0), 5.0, 0.0);
    l.floor_mut().movers.last_mut().expect("방금 넣었다").group = Some(BRAKE);
    let door = l.wall(v(13.0, 35.5, north), v(13.8, 41.8, south), Look::Gate(BRAKE));
    slide(l, BRAKE, door, Vec3::NEG_Z * 14.0, true);

    // 8 곡식 저울: 뒤쪽 접시에 돌기둥을 세우면 들보 너머의 문이 열리고, 그리로 덩굴을 놓아 건넌다.
    // 천장이 낮아 뛰어서는 건너지 못한다.
    l.switches.push(Switch { kind: SwitchKind::Plate, ..bell(SCALE, at * Vec3::X + PAN, Some(30)) });
    l.wall(v(24.0, 37.7, north), v(39.4, 41.8, south), Look::Stage);
    let door = l.wall(v(39.0, 35.5, north), v(39.4, 37.7, south), Look::Gate(SCALE));
    slide(l, SCALE, door, Vec3::NEG_Z * 14.0, true);
    l.anchor(at * Vec3::X + FAR, None);
    l.slab(v(31.5, 33.3, 0.0), Vec2::new(15.0, 12.0), Look::Stage);
    for x in [23.6, 39.0] {
        wall(l, [x, x + 0.4], [32.6, 34.8]);
    }
    l.bramble([at + 24.0, at + 39.0], DEEP, 33.3);
    // 먼저 건넌 사람이 짝의 다리를 영영 놓는다.
    l.switch(SwitchKind::Touch, BEAM, v(43.0, 36.5, 0.0));
    let beam = l.wall(v(24.0, 34.8, north - 14.0), v(39.0, 35.5, south - 14.0), Look::Gate(BEAM));
    slide(l, BEAM, beam, Vec3::Z * 14.0, true);

    // 10 빗장: 반쪽 열쇠 앞을 오르내리는 톱니의 밑을 지난다. 11 마지막 들보에는 등불이 오르내린다.
    l.floor_mut().blades.push(Blade { from: v(12.0, 47.9, 0.0), to: v(12.0, 51.9, 0.0), period: 200, phase: 0.0, radius: 0.8, lamp: None, frost: Default::default() });
    l.floor_mut().blades.push(Blade { from: v(25.5, 43.4, 0.0), to: v(25.5, 50.0, 0.0), period: 240, phase: 0.0, radius: 0.8, lamp: Some(Lamp { from: BEAM, until: KEY, lit: false }), frost: Default::default() });

    // 12 뛰어내리기: 열쇠를 쥐면 빈 통의 뚜껑이 북쪽 벽 뒤로 빠진다.
    l.switch(SwitchKind::Touch, KEY, at * Vec3::X + HALF);
    let lid = l.wall(v(0.0, 46.3, north), v(CHUTE, 47.0, south), Look::Gate(KEY));
    slide(l, KEY, lid, Vec3::NEG_Z * 14.0, true);

    // 13 밀가루 폭풍: 열쇠를 쥔 뒤에만 자루가 떨어진다.
    for (n, x) in [10.0, 14.0, 18.0, 22.0].into_iter().enumerate() {
        l.floor_mut().drops.push(Drop { top: v(x, 10.0 - if x < 13.0 { 5.5 } else { 0.0 }, 0.0), floor: 0.0, period: 200, late: n as u32 * 30, lamp: false, when: Some((KEY, true)), on: false, frost: Default::default() });
    }
    // 14 맷돌 접시: 밟으면 동쪽 문이 열린 채로 남는다. 앞의 문은 열쇠를 쥐어야 열린다.
    for (x, group) in [(36.0, KEY), (40.0, GRIST)] {
        wall(l, [x, x + 0.8], [4.0, 6.0]);
        let gate = l.wall(v(x, 0.0, north), v(x + 0.8, 4.0, south), Look::Gate(group));
        slide(l, group, gate, Vec3::NEG_Y * 4.1, true);
    }
    deck(l, [36.0, WIDE], 6.0);
    plate(l, GRIST, v(38.2, 0.0, 0.0), Some(30));
    l.switch(SwitchKind::Touch, MILL, v(46.0, 1.2, 0.0));
    l.switch(SwitchKind::Touch, HALVES, v(46.0, 1.2, 0.0));

    l.add_enemy(EnemyKind::Spiky, v(21.5, 11.6, 0.0), Vec3::X * 0.5);
    l.add_enemy(EnemyKind::Spiky, v(30.0, 43.1, 0.0), Vec3::X * 0.6);

    // 빈 통에는 그물이 없다.
    for top in [7.0, 18.5, 31.5] {
        l.net([at + CHUTE, at + WIDE], DEEP, top);
    }
    let floor = l.floor_mut();
    floor.coins.extend([(20.0, 12.0), (14.5, 24.0), (28.3, 20.0), (1.9, 40.0), (1.9, 32.0), (1.9, 18.0), (1.9, 10.0), (37.2, 43.5), (47.0, 7.0)].map(|(x, y)| v(x, y, 0.0)));
    // 이정표는 어느 층에서든 바로 오를 수 있는 단에 둔다.
    floor.camps.extend([(8.0, 0.0), (6.5, 5.5), (19.0, 11.0), (34.0, 23.0), (15.0, 23.0), (17.0, 35.5), (34.6, 42.5), (24.5, 0.0), (42.0, 0.0), (41.8, 35.5)].map(|(x, y)| v(x, y, 1.0)));
    for (x, y, big) in [(22.0, 0.0, false), (24.0, 11.0, false), (40.0, 23.0, true), (10.5, 23.0, false), (30.0, 42.5, false), (15.0, 47.0, true)] {
        l.add_fruit(v(x, y + 0.8, 0.0), big);
    }
    // 두 사람의 원소가 다르면 판마다 따로 적는다.
    let pairs = [([Element::Wind; 2], 19.0, 7.8), ([Element::Water, Element::Fire], 20.4, 16.7), ([Element::Wind, Element::Water], 35.6, 28.4), ([Element::Fire; 2], 8.4, 28.4), ([Element::Earth; 2], 18.9, 39.8)];
    for (pair, x, y) in pairs {
        for ((player, element), side) in pair.into_iter().enumerate().zip([-2.7, 2.7]) {
            l.signs.push(Sign { lesson: Lesson::Cast(element), player, pos: v(x + side, y, -5.2), across: Vec3::X });
        }
    }

    // 안을 드러낸 풍차라 옆에서 본다. 날개에 타면 낮은 데서 올려다보고, 뛰어내릴 때는 위에서 내려다본다.
    let sail = Shot { back: 15.0, ahead: 0.0, ..CLIMB };
    l.zone(v(CHUTE, 22.6, north), v(12.9, 34.5, south), View::Chase { way: Way::Line(Vec3::NEG_Z), shot: sail });
    l.zone(v(-1.0, 7.0, north), v(CHUTE - 0.4, 46.6, south), View::fall(Vec3::NEG_Z));
    l.floor_mut().reveals.push((4, View::glide([v(16.0, 7.0, 34.0), v(24.0, 29.0, 58.0)], [v(18.0, 5.0, 0.0), v(24.0, 26.0, 0.0)])));
    // 장치가 풀리면 멈추지 않고, 탑이 잘린 남쪽에서 푼 사람과 열린 길을 함께 담는다.
    for (group, x, y) in [(STONE, 17.0, 6.0), (STEAM, 24.0, 18.0), (SAILS, 28.0, 25.0), (BRAKE, 10.0, 31.0), (SCALE, 28.0, 38.0)] {
        l.beat(group, 75, View::glide([v(x - 2.0, y + 3.0, 29.0), v(x + 1.0, y + 2.0, 26.0)], [v(x, y, 0.0); 2]));
    }
    // 밑에서는 다가가고, 날개와 꼭대기에서는 물러서 탑 너머의 하늘까지 담는다.
    for (west, low, high, back) in [(0.0, -20.0, 10.0, 15.0), (39.0, 16.8, 33.0, 21.0), (0.0, 33.0, 60.0, 20.0), (0.0, 10.0, 33.0, SECTION.back)] {
        // 둘이 같은 높이에 있으면 똑같은 반쪽을 둘 보여 주지 않고 한 화면에 담는다.
        l.both(v(west - 1.0, low, north), v(WIDE + 1.0, high, south), View::Side { dir: Vec3::NEG_Z, at: Vec3::ZERO, shot: Shot { back: back * 0.85, up: 2.0, ..SECTION } });
    }
}

pub(super) fn goal(w: &World) -> &'static str {
    let on = |group| w.level.group_on(group, w.tick);
    match () {
        _ if on(KEY) => "빈 통으로 뛰어내려 동쪽 문으로",
        _ if on(BEAM) => "꼭대기의 반쪽 열쇠를 쥐자",
        _ if on(BRAKE) => "저울에 돌기둥을 세우고 덩굴로 건너자",
        _ if on(SAILS) => "들보를 건너 녹슨 제동 장치를 터뜨리자",
        _ if on(STEAM) => "날개 하나를 얼리고 바람개비를 돌리자",
        _ if on(STONE) => "솥에 물을 채우고 화덕에 불을 지피자",
        _ => "공을 접시에 끌어다 놓고 바람개비를 돌리자",
    }
}

/// 방 안에 있고 아직 끝내지 않았을 때의 자동 입력. 끝낸 뒤 나가는 것은 `garden::bot`이 한다.
pub(super) fn bot(bot: &Bot, at: f32) -> Input {
    let (p, w) = (bot.p, bot.w);
    let (x, y) = (p.pos.x - at, bot.feet().y);
    let air = p.ground.is_none();
    let go = |x: f32, y: f32| bot.go(at + x, y, 0.0);
    let toward = |x: f32| bot.walk(Vec3::new(at + x, 0.0, 0.0));
    let leap = |edge: f32, room: f32, x: f32, y: f32| two_step(bot, bot.leap([at + edge, 0.0, room], Vec3::new(at + x, y, 0.0)));
    let open = |group| w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0);
    let floor = w.level.floor.as_ref().expect("방 안이다");
    // 앞을 막은 적은 재우고 지나간다.
    let foe = w.level.enemies.iter().find(|e| e.alive && (e.pos.y - p.pos.y).abs() < 1.0 && (e.pos.x - p.pos.x).abs() < 9.0 && !e.nest);
    if let Some(foe) = foe.filter(|_| !air) {
        let way = Vec3::X * (foe.pos.x - p.pos.x).signum();
        let turned = p.facing.dot(way) > 0.8;
        return Input { attack: turned, ..bot.walk(p.pos + way * if turned { 0.0 } else { 0.4 }) };
    }
    if bot.on(KEY) {
        match y {
            _ if x < CHUTE && y > 5.0 => return toward(1.9),
            46.0.. => return Input { jump: bot.hop(false), ..toward(1.5) },
            _ if y < 5.0 => return go(if open(GRIST) || x > 40.4 { 46.0 } else { 38.2 }, 0.0),
            _ if y < 10.5 => return go(14.0, 0.0),
            // 그물이 밑을 막으므로, 짝이 열쇠를 쥐었을 때 위에 있었으면 마저 올라가 뛰어내린다.
            _ => {}
        }
    }
    match y {
        46.0.. => go(HALF.x, 47.0),
        41.9.. if !air || x < 24.0 => rise(bot, at, [19.2, 14.0], 46.8),
        38.6.. if x > 41.0 => rise(bot, at, [45.7, 40.0], 42.3),
        34.6.. if x > 39.8 => rise(bot, at, [43.6, 46.6], 38.8),
        34.6.. if x > 13.2 => scale(bot, at),
        22.0.. if x < 13.4 && (y > 22.5 || !air) => {
            let sail = floor.movers.iter().find(|m| m.group == Some(BRAKE)).expect("날개가 있다");
            let high = sail.at(w.tick).y + 0.35;
            if y > 26.5 || !air && y > 23.2 && x < 8.6 && bot.on(BRAKE) {
                // 다 올라왔을 때 힘껏 뛴다.
                let now = high > 30.6 || air;
                return two_step(bot, Input { jump: bot.hop(now && x > 7.6), ..toward(if now { 20.0 } else { 5.4 }) });
            }
            match () {
                _ if x > 12.6 => go(10.0, 23.0),
                _ if !bot.on(BRAKE) => brake(bot, at),
                _ if high < 24.4 => Input { jump: bot.hop(true), ..go(6.0, 23.3) },
                _ => go(10.4, 23.0),
            }
        }
        22.0.. if x < 16.6 && !air => go(10.0, 23.0),
        22.0.. if x > 30.7 && !air || y > 22.4 && x > 31.5 => if open(SAILS) { leap(30.7, 7.0, 14.6, 23.0) } else { sails(bot, at) },
        _ if y > 23.2 && x < 30.6 && open(SAILS) && p.vel.x < 0.0 => two_step(bot, Input { jump: bot.hop(false), ..toward(14.6) }),
        // 들보에서 떨어졌으면 턱을 딛고 문 쪽으로 오른다.
        18.0.. if x < 25.4 => if open(SAILS) { rise(bot, at, [17.4, 14.6], 22.8) } else { rise(bot, at, [23.6, 32.0], 24.6) },
        10.5.. if !open(STEAM) => kettle(bot, at),
        10.5.. if x > 25.3 => if air || x > 28.6 && x < 30.6 { bot.climb(if x > 29.0 { -1.0 } else { 1.0 }) } else { go(29.2, 11.0) },
        10.5.. => go(27.0, 11.0),
        // 윗단의 밑면에 머리를 부딪치지 않게 틈에서 다 올라간 다음에 넘어간다.
        5.0.. if x < 12.6 && !air => Input { jump: bot.hop(x > 11.2), ..go(13.5, 5.5) },
        5.0.. if x > 11.0 && p.vel.x > 0.0 || y > 7.0 => two_step(bot, Input { jump: bot.hop(false), ..toward(if y > 11.0 { 19.0 } else { 14.4 }) }),
        _ if !open(STONE) => stone(bot, at),
        _ => rise(bot, at, [13.2, 9.0], 3.5),
    }
}

/// 꼭대기에서 한 번 더 뛴다.
fn two_step(bot: &Bot, input: Input) -> Input {
    let p = bot.p;
    let again = p.ground.is_none() && p.wall.is_none() && p.air_jump && p.vel.y < 1.0;
    Input { jump: if again { !p.held.jump } else { input.jump }, ..input }
}

/// `foot`에서 곧게 뛰어 발이 `top`을 넘으면 `over`로 넘어간다.
fn rise(bot: &Bot, at: f32, [foot, over]: [f32; 2], top: f32) -> Input {
    let p = bot.p;
    if p.ground.is_some() && (p.pos.x - at - foot).abs() > 0.7 {
        return bot.go(at + foot, bot.feet().y, 0.0);
    }
    let x = if bot.feet().y > top { over } else { foot };
    two_step(bot, Input { jump: bot.hop(true), ..bot.walk(Vec3::new(at + x, 0.0, 0.0)) })
}

/// 이 사람이 쓸 스킬인지. 혼자면 짝의 것도 쓴다.
fn mine(bot: &Bot, spell: Spell) -> bool {
    bot.w.solo() || Spell::of(spell.element(), bot.i) == spell
}

/// `x`에 서서 `way`(1이나 -1) 쪽으로 쓴다. 물줄기는 누르고 있는다.
fn cast(bot: &Bot, x: f32, way: f32, spell: Spell) -> Input {
    let p = bot.p;
    let off = x - p.pos.x;
    // 바람개비와 물받이가 멀어 조금만 비스듬해도 빗나간다.
    let turned = p.facing.x * way >= 0.98;
    // 돌아서야 하는데 경계에 걸리면 다가가기와 돌아서기가 번갈아 제자리에 묶인다. 다가가던 중이면 마저 간다.
    if off.abs() > 0.8 || !turned && off.abs() > 0.3 && p.vel.x * off > 0.0 {
        return bot.go(x, bot.feet().y, 0.0);
    }
    if !turned {
        return bot.walk(p.pos + Vec3::X * way * 0.4);
    }
    if bot.w.element(bot.i) != Some(spell.element()) {
        return Input { pick: p.held.pick.is_none().then_some(spell.element()), ..Input::default() };
    }
    let own = Spell::of(spell.element(), bot.i) == spell;
    let press = spell == Spell::Jet || !p.held.spell && !p.held.other;
    Input { spell: own && press, other: !own && press, ..Input::default() }
}

/// 이 번호의 스위치 가운데 `kind`가 켜져 있는지.
fn lit(bot: &Bot, group: usize, kind: SwitchKind) -> bool {
    bot.w.level.switches.iter().any(|s| s.group == group && s.kind == kind && s.on_until >= bot.w.tick)
}

/// 우리 속의 적을 재워 접시로 끌어오고 바람개비를 돌린다.
fn stone(bot: &Bot, at: f32) -> Input {
    let whirl = bot.w.level.floor.as_ref().is_some_and(|f| f.spells.whirl.is_some());
    let cage = [at + 29.0, at + 36.0];
    if mine(bot, Spell::Whirl) && !lit(bot, STONE, SwitchKind::Plate) {
        return match bot.ball(cage) {
            None => bot.wrap(Vec3::new(at + 25.6, 0.0, 0.0), cage),
            Some(_) if whirl => Input::default(),
            Some(_) => cast(bot, at + 25.6, 1.0, Spell::Whirl),
        };
    }
    if mine(bot, Spell::Gust) && !lit(bot, STONE, SwitchKind::Vane) { cast(bot, at + 17.0, 1.0, Spell::Gust) } else { Input::default() }
}

/// 물을 채우고 불을 지핀다.
fn kettle(bot: &Bot, at: f32) -> Input {
    if mine(bot, Spell::Jet) && !lit(bot, STEAM, SwitchKind::Basin) {
        return cast(bot, at + 18.2, 1.0, Spell::Jet);
    }
    if mine(bot, Spell::Ember) && !lit(bot, STEAM, SwitchKind::Brazier) { cast(bot, at + 17.6, 1.0, Spell::Ember) } else { Input::default() }
}

/// 앞의 날개를 비킨 채로 얼리고, 뒤의 날개가 비킬 때 바람을 보낸다.
fn sails(bot: &Bot, at: f32) -> Input {
    let (w, floor) = (bot.w, bot.w.level.floor.as_ref().expect("방 안이다"));
    let mut pair = floor.movers.iter().filter(|m| m.group.is_none() && m.from.x > at + 40.0);
    let (Some(near), Some(rear)) = (pair.next(), pair.next()) else { return Input::default() };
    let aside = |m: &Mover| w.level.blocks[m.block].center.y - w.level.blocks[m.block].half.y > 25.6;
    let held = near.frost.left(w.tick) > 20 && aside(near);
    if mine(bot, Spell::Frost) && !held {
        let now = aside(near) && near.frost.left(w.tick) == 0;
        return if now { cast(bot, at + 39.2, 1.0, Spell::Frost) } else { bot.go(at + 39.2, 23.0, 0.0) };
    }
    if mine(bot, Spell::Gust) && held && aside(rear) { cast(bot, at + 40.3, 1.0, Spell::Gust) } else if mine(bot, Spell::Gust) { bot.go(at + 40.3, 23.0, 0.0) } else { Input::default() }
}

/// 막 너머의 덮개에 기름을 던지고 불씨로 터뜨린다.
fn brake(bot: &Bot, at: f32) -> Input {
    let oils = &bot.w.level.floor.as_ref().expect("방 안이다").spells.oils;
    let ready = oils.iter().any(|o| o.at.x < at + CHUTE);
    if mine(bot, Spell::Oil) && !ready {
        return cast(bot, at + 8.8, -1.0, Spell::Oil);
    }
    if mine(bot, Spell::Ember) && ready { cast(bot, at + 9.8, -1.0, Spell::Ember) } else { Input::default() }
}

/// 저울에 돌기둥을 세우고 덩굴이나 놓인 다리로 건넌다.
fn scale(bot: &Bot, at: f32) -> Input {
    let (w, x) = (bot.w, bot.p.pos.x - at);
    let open = |group| w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0);
    let spells = &w.level.floor.as_ref().expect("방 안이다").spells;
    if !open(SCALE) {
        return if mine(bot, Spell::Pillar) && !bot.on(SCALE) { cast(bot, at + 18.5, 1.0, Spell::Pillar) } else { Input::default() };
    }
    // 건너는 데 2초쯤 걸린다.
    let bridge = spells.vine.as_ref().is_some_and(|v| w.tick > v.born + 10 && v.until > w.tick + if x < 24.0 { 150 } else { 0 });
    if open(BEAM) || bridge {
        return bot.walk(Vec3::new(at + 43.6, 0.0, 0.0));
    }
    if mine(bot, Spell::Vine) && x < 24.0 { cast(bot, at + 23.0, 1.0, Spell::Vine) } else { bot.go(at + 22.4, 35.5, 0.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::Place;
    use crate::garden::maze::{never_waits, trial};
    use crate::rpg::Skill;

    const ROOM: (fn(&mut Level, f32), fn(&Bot, f32) -> Input, usize) = (build, bot, MILL);

    #[test]
    fn mill_is_finished_from_every_camp() {
        for players in [&[0][..], &[1], &[0, 1]] {
            for camp in [None].into_iter().chain((0..10).map(Some)) {
                let lit: &[usize] = match camp {
                    Some(7 | 8) => &[STONE, STEAM, SAILS, BRAKE, SCALE, BEAM, KEY],
                    Some(6 | 9) => &[STONE, STEAM, SAILS, BRAKE, SCALE, BEAM],
                    Some(5) => &[STONE, STEAM, SAILS, BRAKE],
                    Some(4) => &[STONE, STEAM, SAILS],
                    Some(3) => &[STONE, STEAM],
                    Some(1 | 2) => &[STONE],
                    _ => &[],
                };
                trial(ROOM, (WIDE, ENTER.0), players, (camp, lit), None);
            }
        }
    }

    #[test]
    fn nobody_alone_waits_long() {
        never_waits(ROOM, WIDE, ENTER.0);
    }

    #[test]
    fn joining_or_leaving_never_blocks_the_mill() {
        for tick in (100..4400).step_by(200) {
            for (players, i) in [(&[0, 1][..], 0), (&[0, 1], 1), (&[0], 1), (&[1], 0)] {
                trial(ROOM, (WIDE, ENTER.0), players, (None, &[]), Some((tick, i)));
            }
        }
    }

    /// `groups`가 켜져 문이 끝까지 열린 방. 사람은 `starts`의 바닥에 선다.
    fn world(starts: &[(usize, f32, f32)], groups: &[usize]) -> World {
        let mut l = Level::rooms(Place::Garden, &[[0.0, WIDE]], WIDE);
        build(&mut l, 0.0);
        l.switches.iter_mut().filter(|s| groups.contains(&s.group)).for_each(|s| s.on_until = u32::MAX);
        for g in l.gates.iter_mut().filter(|g| groups.contains(&g.group)) {
            g.t = 1.0;
            l.blocks[g.block].center = g.open;
        }
        let mut w = World::new(l);
        w.drain = false;
        w.party.skills = vec![Skill::WallKick, Skill::DoubleJump, Skill::Beast, Skill::Wind, Skill::Water, Skill::Earth, Skill::Fire];
        for &(i, x, y) in starts {
            w.join(i);
            let p = w.players[i].as_mut().unwrap();
            p.pos = Vec3::new(x, y + crate::RADIUS, 0.0);
            (p.prev_pos, p.safe, p.facing) = (p.pos, p.pos, Vec3::X);
        }
        w
    }

    fn opened(w: &World, group: usize) -> bool {
        w.level.gates.iter().any(|g| g.group == group && g.t >= 1.0)
    }

    /// `x`, `y`에서 시작한 자동 입력이 60초 안에 `group`의 문을 여는지. `without`은 쓰지 못하는 스킬이다.
    fn solves(players: &[usize], [x, y]: [f32; 2], done: &[usize], group: usize, without: Option<Spell>) -> bool {
        let starts: Vec<_> = players.iter().map(|&i| (i, x + i as f32, y)).collect();
        let mut w = world(&starts, done);
        for _ in 0..3600 {
            let solo = w.solo();
            let inputs = [0, 1].map(|i| {
                let Some(p) = w.players[i].as_ref().filter(|p| p.active()) else { return Input::default() };
                let input = bot(&Bot::new(&w, i, p), 0.0);
                let banned = |who: usize| w.element(i).is_some_and(|e| Some(Spell::of(e, who)) == without);
                Input { spell: input.spell && !banned(i), other: input.other && solo && !banned(1 - i), ..input }
            });
            w.step(inputs);
            if opened(&w, group) {
                return true;
            }
        }
        false
    }

    fn needs_both(start: [f32; 2], done: &[usize], group: usize, pair: [Spell; 2]) {
        for players in [&[0][..], &[1], &[0, 1]] {
            assert!(solves(players, start, done, group, None), "{players:?} {group}: 둘을 합쳐도 열리지 않는다");
            for spell in pair {
                assert!(!solves(players, start, done, group, Some(spell)), "{players:?} {group}: {spell:?} 없이 열렸다");
            }
        }
    }

    #[test]
    fn the_stone_needs_gust_and_whirl() {
        needs_both([20.0, 0.0], &[], STONE, [Spell::Gust, Spell::Whirl]);
        // 1P가 돌풍으로 튕기거나 돌기둥을 세워서는 접시를 오래 누르지 못한다.
        let mut w = world(&[(0, 26.0, 0.0), (1, 10.0, 0.0)], &[]);
        for t in 0..3600 {
            let p = w.players[0].as_ref().unwrap();
            let turned = p.facing.x > 0.9;
            let pick = Some(if t / 300 % 2 == 0 { Element::Wind } else { Element::Earth });
            let input = Input { attack: turned && t % 40 < 20, spell: t % 50 < 2, pick, ..Input::default() };
            w.step([input, Input::default()]);
            assert!(!opened(&w, STONE), "{t}: 1P 혼자 열었다");
        }
    }

    /// 바람개비를 먼저 켜 두고 돌풍으로 공을 튕겨, 접시를 스치게 해도 1P 혼자서는 뚜껑을 열지 못한다.
    #[test]
    fn a_rolling_ball_never_opens_the_stone() {
        let mut crossed = 0;
        for (boots, spot) in [false, true].into_iter().flat_map(|b| (0..8).map(move |n| (b, 24.4 + n as f32 * 0.5))) {
            let mut w = world(&[(0, 20.0, 0.0), (1, 9.0, 0.0)], &[]);
            if boots {
                w.party.wares.push(crate::rpg::Ware::Boots);
            }
            for t in 0..1800 {
                let input = {
                    let bot = Bot::new(&w, 0, w.players[0].as_ref().unwrap());
                    match bot.ball([29.0, 36.0]) {
                        None => bot.wrap(Vec3::new(25.6, 0.0, 0.0), [29.0, 36.0]),
                        Some(_) if !lit(&bot, STONE, SwitchKind::Vane) => cast(&bot, 17.0, 1.0, Spell::Gust),
                        // 장화를 신으면 뛰어오르며 분다.
                        Some(_) => Input { jump: boots && t % 60 < 20, ..cast(&bot, spot, 1.0, Spell::Gust) },
                    }
                };
                w.step([input, Input::default()]);
                let vane = w.level.switches.iter().any(|s| s.group == STONE && s.kind == SwitchKind::Vane && s.on_until >= w.tick);
                crossed += usize::from(vane && w.level.enemies.iter().any(|e| e.ball.as_ref().is_some_and(|b| b.grounded && b.roll.is_some()) && (e.pos.x - TRAY).abs() < 1.0));
                assert!(!opened(&w, STONE), "장화 {boots} {spot} {t}: 1P 혼자 열었다");
            }
        }
        assert!(crossed > 0, "공이 접시를 지나간 적이 없다");
    }

    #[test]
    fn the_kettle_needs_water_and_fire() {
        needs_both([19.0, 11.0], &[STONE], STEAM, [Spell::Jet, Spell::Ember]);
    }

    #[test]
    fn the_sails_need_gust_and_frost() {
        needs_both([34.0, 23.0], &[STONE, STEAM], SAILS, [Spell::Gust, Spell::Frost]);
        // 어디에 서거나 뛰어도 두 날개가 저절로 함께 비키지는 않는다.
        let mut w = world(&[(0, 34.0, 23.0)], &[STONE, STEAM]);
        for _ in 0..240 {
            w.step([Input::default(); 2]);
            for (x, y) in (0..12).flat_map(|x| (0..24).map(move |y| (37.0 + x as f32 * 0.35, 23.5 + y as f32 * 0.4))) {
                assert!(!w.level.same_room(Vec3::new(46.0, 25.5, 0.0), Vec3::new(x, y, 0.0)), "{} {x} {y}", w.tick);
            }
        }
    }

    #[test]
    fn the_brake_needs_oil_and_ember() {
        needs_both([10.0, 23.0], &[STONE, STEAM, SAILS], BRAKE, [Spell::Oil, Spell::Ember]);
    }

    #[test]
    fn the_scale_needs_pillar_and_vine() {
        let done = [STONE, STEAM, SAILS, BRAKE];
        needs_both([17.0, 35.5], &done, BEAM, [Spell::Pillar, Spell::Vine]);
        // 문이 열려 있어도 2단 점프로는 덩굴 없이 건너지 못한다.
        for (edge, again) in (0..6).flat_map(|n| (4..60).step_by(4).map(move |t| (22.6 + n as f32 * 0.3, t))) {
            let mut w = world(&[(0, 15.0, 35.5)], &[&done[..], &[SCALE]].concat());
            let mut left = None;
            for t in 0..400 {
                let p = w.players[0].as_ref().unwrap();
                left = left.or((p.pos.x > edge).then_some(t));
                let jump = left.is_some_and(|from| t - from < again || t - from > again + 1);
                w.step([Input { stick: glam::Vec2::X, jump, ..Input::default() }, Input::default()]);
                assert!(!w.level.group_on(BEAM, w.tick), "{edge} {again}: 덩굴 없이 건넜다");
            }
        }
    }

    /// 아무리 높이 떠도 앞의 장면을 풀지 않고는 다음 층에 닿지 못한다.
    #[test]
    fn every_storey_is_sealed_until_its_scene_is_done() {
        const STEP: f32 = 0.25;
        let steps = [(STONE, [8.0, 7.0]), (STEAM, [34.0, 24.5]), (SAILS, [10.0, 24.5]), (BRAKE, [17.0, 37.0]), (SCALE, [43.0, 37.0])];
        for n in 0..=steps.len() {
            let done: Vec<usize> = steps[..n].iter().map(|s| s.0).collect();
            let w = world(&[], &done);
            let free = |(x, y): (i32, i32)| !w.level.blocks.iter().any(|b| b.push_out(Vec3::new(x as f32, y as f32, 0.0) * STEP, 0.45).is_some());
            let mut seen = std::collections::HashSet::from([(24, 3)]);
            let mut next = vec![(24, 3)];
            while let Some((x, y)) = next.pop() {
                let sides = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
                next.extend(sides.into_iter().filter(|&s| s.1 < 220 && free(s) && seen.insert(s)));
            }
            let reached = |at: [f32; 2]| seen.contains(&((at[0] / STEP) as i32, (at[1] / STEP) as i32));
            for (k, (group, at)) in steps.iter().enumerate() {
                assert_eq!(reached(*at), k < n, "{done:?}를 풀었을 때 {group}의 다음 층 {at:?}");
            }
            assert_eq!(reached([HALF.x, HALF.y]), n == steps.len(), "{done:?}를 풀었을 때 열쇠");
        }
    }
}
