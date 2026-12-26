//! 숨은 상점과, 문으로 장면을 바꾸는 연출. 상점은 바깥 층과 따로 있는 방이고, 그동안 바깥은 멈춘 채 남아 있다.

use glam::{Quat, Vec3};

use crate::camera::View;
use crate::castle::{Door, Floor, Good, HEDGE, Place, Wind};
use crate::cinema::{GRACE, pressed};
use crate::chat::{CHAT_REACH, Folk};
use crate::level::{Block, Level, Look};
use crate::rpg::{Event, Party, Ware};
use crate::story::{Scene, Speaker};
use crate::works::Deed;
use crate::{Camera, DT, Input, Player, RADIUS, Special, State, World};

/// 어두워지기 시작하고, 다 어두워지고, 장면이 바뀌고, 어둠 속의 문이 열리기 시작하고, 그 문을 다 지나고, 화면이 자리를 잡아 놓아주는 틱.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Beats {
    pub dim: u32,
    pub shut: u32,
    pub swap: u32,
    pub open: u32,
    pub clear: u32,
    pub done: u32,
}

/// 층을 옮길 때와, 상점을 드나들 때. 문이 다 드러나 멎은 뒤에 장면을 바꿔 새 층을 만드느라 멈칫해도 보이지 않는다.
pub(crate) const GRAND: Beats = Beats { dim: 34, shut: 60, swap: 90, open: 134, clear: 206, done: 236 };
const LIGHT: Beats = Beats { dim: 28, shut: 48, swap: 56, open: 74, clear: 132, done: 156 };
/// 자주 드나드는 방 문은 짧다.
pub(crate) const ROOM: Beats = Beats { dim: 24, shut: 38, swap: 42, open: 52, clear: 102, done: 126 };
/// 문으로 걸어 들어가는 가장 빠른 빠르기와, 함께 걷는 거리.
const STROLL: f32 = 4.5;
pub(crate) const NEAR: f32 = 7.0;
/// 문턱에서 멎는 자리와, 나란히 지나는 폭의 반. 문짝 사이는 2.4m다.
const SILL: f32 = 0.7;
const ASIDE: f32 = 0.55;
/// 새 방의 문턱에서 걸어 나오는 거리.
const EMERGE: f32 = 1.3;
/// 바깥으로 돌아온 뒤 다치지 않는 틱.
const SAFE: u32 = 90;

/// 가게 하나. 누구의 가게인지에 따라 방과 주인과 놀이가 다르다.
pub struct Shop {
    /// 이 가게의 문이 있는 층. 표에 없는 층은 첫 줄의 가게로 들어간다.
    keep: Place,
    pub name: &'static str,
    who: Speaker,
    /// 주인이 선 자리와 나가는 문.
    stand: Vec3,
    exit: Vec3,
    /// 방 전체가 담기는 화면과, 처음 들어섰을 때 거기까지 오는 화면.
    view: View,
    entry: Option<View>,
    goods: [Vec3; 4],
    /// 놀이로 이 값까지의 물건 하나를 거저 얻는다.
    pub gift: Option<u32>,
    trick: Option<Trick>,
    build: fn(&mut Level),
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// 달래의 우물 한가운데.
pub const WELL: Vec3 = v(10.0, 0.0, 0.0);
/// 우물방의 가운데에서 여덟 벽까지의 거리와, 벽 하나의 반.
pub const WELL_WIDE: f32 = 6.5;
const SIDE: f32 = 2.7;
/// 우물 속을 곧게 내려다보던 눈이 남쪽 벽 너머로 물러나 앉는다. 남동쪽과 남서쪽 벽의 안쪽에 있어야 그 벽이 보인다.
const WELL_EYE: [Vec3; 2] = [v(10.0, 8.6, 1.4), v(10.0, 7.5, 7.9)];
const WELL_LOOK: [Vec3; 2] = [v(10.0, -6.0, 0.0), v(10.0, 0.6, -1.7)];

static SHOPS: &[Shop] = &[
    Shop {
        keep: Place::Hub,
        name: "모리의 상점",
        who: Speaker::Keeper,
        stand: v(6.0, 0.0, -1.6),
        exit: v(2.6, 0.0, -5.4),
        view: View::fixed(v(10.0, 6.4, 12.6), v(10.0, 2.9, -4.0)),
        entry: None,
        goods: [v(16.2, 0.5, -3.5), v(13.4, 0.5, -3.5), v(10.6, 0.5, -3.5), v(7.8, 0.5, -3.5)],
        gift: None,
        trick: None,
        build: |l| l.chamber([0.0, 20.0], [-7.0, 4.5], [11.0, 11.0, 11.0, HEDGE]),
    },
    Shop {
        keep: Place::Garden,
        name: "달래의 바람 가게",
        who: Speaker::Peddler(Place::Garden),
        stand: v(14.4, 0.0, -2.9),
        exit: v(10.0, 0.0, -4.9),
        view: View::fixed(WELL_EYE[1], WELL_LOOK[1]),
        entry: Some(View::glide(WELL_EYE, WELL_LOOK)),
        goods: [v(4.8, 0.5, 1.7), v(4.7, 0.5, -2.3), v(7.0, 0.5, -4.3), v(15.2, 0.5, 1.8)],
        gift: Some(8),
        trick: Some(Trick { gale: None, left: 0 }),
        build: well,
    },
];

pub fn row(keep: Place) -> &'static Shop {
    SHOPS.iter().find(|s| s.keep == keep).unwrap_or(&SHOPS[0])
}

/// 이 물건의 값. 값표와 안내와 실제로 받는 돈이 모두 이 값이다. 놀이로 딴 물건은 거저다. 가게마다의 깎아 주는 셈은 여기에 더한다.
pub(crate) fn price(floor: &Floor, good: &Good, party: &Party) -> u32 {
    let won = row(floor.keep).gift.is_some_and(|most| good.price <= most) && party.deals.contains(&(floor.keep, false));
    if won { 0 } else { good.price }
}

/// 마른 우물을 여덟 벽이 두른 방. 보이는 벽은 `hall`의 껍데기가 세운다.
fn well(l: &mut Level) {
    for n in 0..8 {
        let rot = Quat::from_rotation_y(n as f32 * std::f32::consts::FRAC_PI_4);
        let mut block = |at: Vec3, half: Vec3, look: Look| l.blocks.push(Block { center: WELL + rot * at, half, rot, look });
        // 바닥은 우물을 비워 두고 두른다.
        block(v(0.0, -0.45, -(WELL_WIDE + 0.95) / 2.0), v(SIDE, 0.45, (WELL_WIDE - 0.95) / 2.0), Look::Floor);
        block(v(0.0, 28.0, -WELL_WIDE - 0.5), v(SIDE + 0.5, 30.0, 0.5), Look::Unseen);
        // 우물의 난간과 쇠살. 올라서도 빠지지 않는다.
        block(v(0.0, 0.36, -0.7), v(0.58, 0.36, 0.7), Look::Unseen);
    }
    // 화면 밑으로 벗어나는 남쪽 끝에는 서지 못한다.
    l.wall(v(3.0, -1.0, 4.9), v(17.0, 58.0, 6.0), Look::Unseen);
    for (_, at) in GALES {
        l.wall(at - v(0.3, 0.0, 0.3), at + v(0.3, 1.1, 0.3), Look::Unseen);
    }
    // 물건을 얹은 상 속에 서지 않는다.
    for at in row(Place::Garden).goods {
        l.wall(at - v(0.75, 0.5, 0.6), at + v(0.75, 0.4, 0.6), Look::Unseen);
    }
    let stand = row(Place::Garden).stand;
    l.wall(stand - v(0.7, 0.0, 0.7), stand + v(0.7, 3.0, 0.7), Look::Unseen);
}

/// 단지에 담긴 바람. 성을 띄우던 것은 `Lift`다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gale {
    /// 우물에서 솟아 누구든 띄운다.
    Lift,
    /// 한쪽으로 떠민다.
    Push,
    /// 우물을 감아 돈다.
    Whirl,
    /// 아무것도 움직이지 않는다.
    Hush,
}

/// 단지마다 든 바람과 놓인 자리.
pub const GALES: [(Gale, Vec3); 4] = [(Gale::Lift, v(7.7, 0.0, 1.9)), (Gale::Push, v(12.3, 0.0, -0.4)), (Gale::Whirl, v(7.3, 0.0, -0.6)), (Gale::Hush, v(12.3, 0.0, 1.9))];

/// 달래의 놀이. 단지를 열면 그 바람이 한동안 분다. 부는 동안 달래의 곁에서 답한다.
#[derive(Clone, Copy, Debug)]
pub struct Trick {
    pub gale: Option<Gale>,
    pub left: u32,
}

/// 바람이 부는 틱. 혼자면 단지를 열고 달래에게까지 가야 하므로 두 배다.
pub const BLOW: u32 = 180;
/// 떠미는 바람과 감아 도는 바람의 빠르기. 달리는 것보다 느려 어디로든 갈 수 있다.
const DRIFT: f32 = 4.0;
pub const DRIFT_WAY: Vec3 = v(-0.96, 0.0, 0.28);
const JAR_REACH: f32 = 1.5;

/// 가게 안. 화면 하나에 다 들어온다.
pub(crate) fn level(keep: Place, wares: &[(Ware, u32)]) -> Level {
    let mut l = Level::rooms(Place::Shop, &[[0.0, 20.0]], 18.0);
    let shop = row(keep);
    (shop.build)(&mut l);
    l.zone(v(-1.0, -5.0, -8.0), v(21.0, 60.0, 8.0), shop.view);
    let goods = wares.iter().zip(shop.goods).map(|(&(ware, price), pos)| Good { ware, pos, price }).collect();
    let floor = l.floor_mut();
    floor.shared.push((0, shop.view));
    floor.reveals.extend(shop.entry.map(|view| (0, view)));
    *floor = Floor { keep: shop.keep, trick: shop.trick, goods, doors: vec![Door { to: Place::Shop, pos: shop.exit, hidden: None }], folks: vec![Folk { who: shop.who, pos: shop.stand }], ..floor.clone() };
    l
}

/// 문을 지나 가는 곳.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Way {
    /// 같은 층의 방 문과 나갈 쪽.
    Passage(usize, usize),
    Floor(Place),
    Shop,
    Back,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Fade {
    ticks: u32,
    pub(crate) way: Way,
    /// 두드린 문의 자리와 나오는 쪽.
    door: Vec3,
    out: Vec3,
    /// 버튼을 새로 눌러 서두른다.
    hurry: bool,
}

/// 멈춘 채 기다리는 바깥.
pub(crate) struct Outside {
    pub(crate) level: Level,
    /// 각자 돌아갈 자리와 바라보던 쪽.
    spots: [Option<(Vec3, Vec3)>; 2],
    tick: u32,
    entered: u32,
    ways: Vec<bool>,
}

/// 문을 지나는 동안 화면을 덮는 어둠과 그 속의 문.
#[derive(Clone, Copy, Debug)]
pub struct Curtain {
    pub ticks: u32,
    /// 지난 틱의 `ticks`. 서두르면 한 번에 두 틱을 간다.
    pub before: u32,
    pub beats: Beats,
    /// 가는 곳.
    pub to: Place,
    /// 같은 층의 다른 방으로 간다.
    pub room: bool,
}

impl Curtain {
    /// 화면을 다 덮었다.
    pub fn covers(&self) -> bool {
        (self.beats.shut..=self.beats.open).contains(&self.ticks)
    }
}

impl Way {
    fn beats(self) -> Beats {
        match self {
            Way::Passage(..) => ROOM,
            Way::Floor(_) => GRAND,
            Way::Shop | Way::Back => LIGHT,
        }
    }
}

impl World {
    pub(crate) fn go(&mut self, way: Way, door: Vec3, out: Vec3) {
        if self.fade.is_none() {
            self.fade = Some(Fade { ticks: 0, way, door, out, hurry: false });
            let take = self.walk_in(door, out, way.beats().shut);
            self.film(take);
        }
    }

    /// 어둠 속의 문이 열리며 지금 층이 나오게 한다. 시작 화면이 다 어두워진 다음에 쓴다.
    pub fn unveil(&mut self) {
        self.fade = Some(Fade { ticks: GRAND.swap, way: Way::Floor(self.place()), door: Vec3::INFINITY, out: Vec3::Z, hurry: false });
        self.cut_cameras();
        self.settle();
        self.arrive(GRAND);
    }

    /// 확인용. 문 앞에 서지 않고 다른 장면으로 떠난다. 지금 있는 곳을 적으면 `door`번 방 문으로 들어간다.
    pub fn depart(&mut self, to: Place, door: usize) {
        let way = match to {
            Place::Shop if self.place() == Place::Shop => Way::Back,
            Place::Shop => Way::Shop,
            _ if to == self.place() => Way::Passage(door, 1),
            _ => Way::Floor(to),
        };
        self.go(way, Vec3::INFINITY, Vec3::Z);
    }

    /// 문을 지나는 중이면 `true`. 화면이 다 가려졌을 때 옮긴다.
    pub(crate) fn step_fade(&mut self, inputs: [Input; 2]) -> bool {
        let Some(Fade { ticks: before, way, door, out, hurry }) = self.fade else { return false };
        let beats = way.beats();
        let hurry = hurry || before > GRACE && pressed(&self.players, inputs);
        let ticks = before + if hurry { 2 } else { 1 };
        // 서둘러도 장면을 바꾸는 틱은 건너뛰지 않는다.
        let ticks = if before < beats.swap { ticks.min(beats.swap) } else { ticks };
        self.fade = Some(Fade { ticks, way, door, out, hurry });
        self.hold(inputs);
        self.roll(ticks - before);
        if ticks <= beats.shut {
            self.stroll(door, out, beats.shut + 1 - ticks);
        }
        if ticks == beats.swap {
            let paused = self.menu;
            match way {
                Way::Passage(door, side) => self.pass(door, side),
                Way::Floor(place) if place == Place::Rooms || self.place() == Place::Rooms && place == Place::Garden => self.cross(place),
                Way::Floor(place) => self.enter(place),
                Way::Shop => self.go_in(door),
                Way::Back => self.go_out(),
            }
            // 새 층을 열면 하던 전환과 그사이 창을 떠나 멈춘 것이 지워진다. 새로 선 사람에게도 누르고 있던 버튼을 알린다.
            self.menu = paused;
            self.fade = Some(Fade { ticks, way, door, out, hurry });
            self.hold(inputs);
            self.settle();
        }
        // 그림이 새 자리의 소품을 세운 다음 틱에 눈의 자리를 고른다. 아직 어둡다.
        if before == beats.swap {
            self.arrive(beats);
        }
        if ticks > beats.swap && !matches!(way, Way::Floor(_)) {
            self.emerge(1.0 - ((ticks as f32 - beats.open as f32) / (beats.clear - beats.open) as f32).clamp(0.0, 1.0));
        }
        if ticks >= beats.done {
            self.fade = None;
        }
        true
    }

    /// 새 자리의 문에서 나와 놀던 화면으로 물러나는 컷을 건다.
    fn arrive(&mut self, beats: Beats) {
        let late = beats.open - beats.swap + 8;
        let take = self.walk_out(late, beats.done - beats.swap - late);
        self.film(take);
    }

    /// 새 자리에 조금 떠서 선 사람을 땅에 내려놓는다. 멈춘 동안 비추므로 떨어지는 모습으로 굳으면 안 된다.
    fn settle(&mut self) {
        for p in self.players.iter_mut().flatten().filter(|p| p.active()) {
            let Some(ground) = self.level.ground_below(p.pos).filter(|g| g.dist < 2.0) else { continue };
            p.pos.y += RADIUS - ground.dist;
            (p.prev_pos, p.vel, p.ground) = (p.pos, Vec3::ZERO, Some(ground.normal));
        }
    }

    /// 문턱에서 제자리까지 걸어 나온다. `left`는 남은 길의 비율이다. 상점 문에서 멀리 있던 사람은 그대로 선다.
    fn emerge(&mut self, left: f32) {
        let floor = self.level.floor.as_ref();
        let ends: Vec<Vec3> = floor.iter().flat_map(|f| f.passages.iter().flat_map(|d| d.ends.map(|e| e.0)).chain(f.doors.iter().map(|d| d.pos))).collect();
        for p in self.players.iter_mut().flatten().filter(|p| p.active() && ends.iter().any(|e| e.distance(p.safe) < 2.5)) {
            p.prev_pos = p.pos;
            p.pos = p.safe - p.facing * EMERGE * left;
            p.ground = Some(Vec3::Y);
            p.vel = if left > 0.0 { p.facing * 2.0 } else { Vec3::ZERO };
        }
    }

    /// 문 가까이 있는 사람은 `left`틱 동안 문으로 걸어 들어간다.
    fn stroll(&mut self, door: Vec3, out: Vec3, left: u32) {
        for p in self.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_some()) {
            let across = out.cross(Vec3::Y);
            let sill = door - out * SILL + across * (p.pos - door).dot(across).clamp(-ASIDE, ASIDE);
            let way = (sill - p.pos).with_y(0.0);
            p.prev_pos = p.pos;
            if way.length() < 0.05 || way.length() > NEAR || (door.y - p.pos.y).abs() > 1.5 {
                p.vel = Vec3::ZERO;
                continue;
            }
            p.facing = way.normalize();
            p.vel = p.facing * (way.length() / (left as f32 * DT)).min(STROLL);
            p.pos += (p.vel * DT).clamp_length_max(way.length());
        }
        // 들고 있던 상자도 함께 간다.
        if let Some(p) = self.players.iter().flatten().find(|p| p.special == Special::Strength && p.active()) {
            for c in self.level.crates.iter_mut().filter(|c| c.held) {
                (c.prev_pos, c.pos) = (c.pos, p.pos + Vec3::Y * 1.3);
            }
        }
    }

    /// 문으로 걸어 들어가거나 나오는 중인지. 규칙은 멈췄지만 몸은 움직인다.
    pub fn strolling(&self) -> bool {
        self.fade.is_some_and(|f| f.ticks <= f.way.beats().shut || f.ticks > f.way.beats().swap)
    }

    /// 문을 지나는 중이면 화면을 덮은 것. 같은 층의 방 문도 들어간다.
    pub fn curtain(&self) -> Option<Curtain> {
        let Fade { ticks, way, hurry, .. } = self.fade?;
        let beats = way.beats();
        let to = match way {
            Way::Passage(..) => self.place(),
            Way::Floor(place) => place,
            Way::Back => self.main_level().floor.as_ref()?.place,
            _ => Place::Shop,
        };
        Some(Curtain { ticks, before: ticks.saturating_sub(if hurry { 2 } else { 1 }), beats, to, room: matches!(way, Way::Passage(..)) })
    }

    fn go_in(&mut self, door: Vec3) {
        let (keep, wares) = self.level.floor.as_ref().map_or((Place::Hub, vec![]), |f| (f.place, f.wares.clone()));
        self.level.crates.iter_mut().for_each(|c| c.held = false);
        // 문으로 걸어 들어온 사람은 나올 때 그 문 앞에 선다.
        let spots = std::array::from_fn(|i| {
            let p = self.players[i].as_ref()?;
            let front = door + Vec3::new([-0.9, 0.9][i], RADIUS, 1.2);
            Some(if !p.active() { (p.safe, p.facing) } else if p.pos.distance(door) < 1.5 { (front, Vec3::Z) } else { (p.pos, p.facing) })
        });
        let level = std::mem::replace(&mut self.level, level(keep, &wares));
        self.outside = Some(Outside { level, spots, tick: self.tick, entered: self.entered, ways: std::mem::take(&mut self.ways) });
        self.clean();
        let floor = self.level.floor_mut();
        // 주인과 인사한 뒤에는 방을 다시 둘러보이지 않는다.
        floor.visited[0] = [Scene::Meet(floor.keep), Scene::Late(floor.keep)].iter().any(|s| self.told.contains(s));
        let exit = floor.doors[0].pos;
        for (p, side) in self.players.iter_mut().zip([-0.9, 0.9]) {
            if let Some(p) = p {
                p.seat(exit + Vec3::new(side, RADIUS, 1.6), Vec3::Z);
            }
        }
        self.reset_cameras();
    }

    fn go_out(&mut self) {
        let Some(outside) = self.outside.take() else { return };
        (self.level, self.tick, self.entered, self.ways) = (outside.level, outside.tick, outside.entered, outside.ways);
        self.clean();
        let mut new = vec![];
        for (i, spot) in outside.spots.into_iter().enumerate() {
            match (&mut self.players[i], spot) {
                (Some(p), Some((at, facing))) => {
                    p.seat(at, facing);
                    p.invulnerable = SAFE;
                }
                // 상점에서 들어온 사람은 바깥에 자리가 없다.
                (Some(_), None) => new.push(i),
                _ => {}
            }
        }
        new.iter().for_each(|&i| self.players[i] = None);
        new.into_iter().for_each(|i| self.join(i));
        self.reset_cameras();
    }

    /// 떠나온 곳의 방울과 알림을 지운다.
    fn clean(&mut self) {
        self.shots.clear();
        self.notices.clear();
        self.cinema.drop_cues();
    }

    fn reset_cameras(&mut self) {
        for i in 0..2 {
            let Some(p) = &self.players[i] else { continue };
            self.cameras[i] = Camera::new(p.pos, self.level.view(self.level.progress(p.pos)));
            self.prev_cameras[i] = self.cameras[i];
        }
        self.cut_cameras();
    }

    /// 확인용. 모두 `at`에 발을 딛고 북쪽을 보고 선다.
    pub fn stand(&mut self, at: Vec3) {
        for (p, side) in self.players.iter_mut().zip([-0.8, 0.8]) {
            if let Some(p) = p {
                p.seat(at + Vec3::new(side, RADIUS, 0.0), Vec3::NEG_Z);
            }
        }
        self.reset_cameras();
    }

    /// 가는 곳의 이름. 상점은 어느 층의 문인지에 따라 다르다.
    pub fn title(&self, to: Place) -> &'static str {
        match &self.level.floor {
            Some(f) if to == Place::Shop => row(if f.place == Place::Shop { f.keep } else { f.place }).name,
            _ => to.name(),
        }
    }

    /// 손이 닿는, 아직 불고 있지 않은 단지.
    pub fn jar(&self, pos: Vec3) -> Option<(Gale, Vec3)> {
        let floor = self.level.floor.as_ref()?;
        let trick = floor.trick.filter(|_| floor.offer(pos, &self.party).is_none())?;
        let near = |at: Vec3| (at - pos).with_y(0.0).length();
        // 주인이 더 가까우면 말을 건 것이다.
        let free = |at: Vec3| floor.folks.iter().all(|f| near(f.pos) > near(at));
        GALES.into_iter().filter(|&(gale, at)| trick.gale != Some(gale) && near(at) < JAR_REACH && pos.y < 1.5 && free(at)).min_by(|a, b| near(a.1).total_cmp(&near(b.1)))
    }

    /// 지금 부는 바람을 가게 주인에게 답할 수 있는 자리면 그 바람. 맞힌 뒤에는 묻지 않는다.
    pub fn asked(&self, pos: Vec3) -> Option<Gale> {
        let floor = self.level.floor.as_ref()?;
        let gale = floor.trick?.gale?;
        let near = floor.folks.iter().any(|f| f.pos.distance(pos) < CHAT_REACH);
        (near && self.talk.is_none() && floor.offer(pos, &self.party).is_none() && !self.party.deals.iter().any(|d| d.0 == floor.keep)).then_some(gale)
    }

    /// 주인에게 말을 걸기 전에 가게의 놀이에 먼저 답한다. 놀이가 받았으면 `true`.
    pub(crate) fn haggle(&mut self, pos: Vec3) -> bool {
        self.answer(pos) || self.uncork(pos)
    }

    /// 가게에서 살 것도 말 걸 사람도 앞에 없을 때의 몸짓.
    pub(crate) fn shop_deed(&mut self, _i: usize, _deed: Deed) -> bool {
        false
    }

    /// 값이 `list`인 물건을 `price`에 팔았다. 깎아 준 몫을 적어 둔다.
    pub(crate) fn sold(&mut self, list: u32, price: u32) {
        if price < list {
            let keep = self.level.floor_mut().keep;
            self.party.deals.iter_mut().for_each(|d| d.1 |= d.0 == keep);
        }
    }

    /// 앞의 단지를 열었으면 `true`. 불던 바람은 그치고 새 바람이 분다.
    pub(crate) fn uncork(&mut self, pos: Vec3) -> bool {
        let Some((gale, at)) = self.jar(pos) else { return false };
        let left = if self.solo() { BLOW * 2 } else { BLOW };
        let floor = self.level.floor_mut();
        floor.trick = Some(Trick { gale: Some(gale), left });
        floor.winds = if gale == Gale::Lift { vec![Wind { pos: WELL, radius: 2.4, height: 4.4, group: None, on: true, anyone: true }] } else { vec![] };
        self.notify(Event::Uncork, at + Vec3::Y);
        true
    }

    /// 가게 주인에게 답했으면 `true`. 맞히면 물건 하나가 거저가 되고, 틀리면 바람이 그칠 뿐이다.
    pub(crate) fn answer(&mut self, pos: Vec3) -> bool {
        let Some(gale) = self.asked(pos) else { return false };
        let floor = self.level.floor_mut();
        let (keep, most) = (floor.keep, row(floor.keep).gift.unwrap_or(0));
        let mut scene = gale as usize;
        if gale == Gale::Lift {
            // 거저 줄 물건을 이미 다 가졌으면 그만큼의 동전을 준다.
            let spent = floor.goods.iter().all(|g| g.price > most || self.party.has(g.ware));
            self.party.deals.push((keep, spent));
            if spent {
                self.party.purse += most;
                scene = GALES.len();
            }
            self.notify(Event::Pick, pos + Vec3::Y);
        } else {
            self.hush();
        }
        self.again(Scene::Deal(keep, scene));
        true
    }

    /// 불던 바람을 그친다.
    fn hush(&mut self) {
        let floor = self.level.floor_mut();
        floor.trick = floor.trick.map(|_| Trick { gale: None, left: 0 });
        floor.winds.clear();
    }

    /// 단지에서 나온 바람이 몸을 옮긴다. 벽은 다음 틱에 `step_player`가 막는다.
    pub(crate) fn step_shop(&mut self) {
        let Some(trick) = self.level.floor.as_mut().and_then(|f| f.trick.as_mut()) else { return };
        let Some(gale) = trick.gale else { return };
        trick.left -= 1;
        let done = trick.left == 0;
        for p in self.players.iter_mut().flatten().filter(|p| p.active()) {
            let out = (p.pos - WELL).with_y(0.0);
            p.pos += DT * DRIFT * match gale {
                Gale::Push => DRIFT_WAY,
                Gale::Whirl => out.normalize_or_zero().cross(Vec3::NEG_Y),
                Gale::Lift | Gale::Hush => Vec3::ZERO,
            };
        }
        if done {
            self.hush();
        }
    }

    /// 상점에 있으면 멈춰 있는 바깥 층, 아니면 지금 층.
    pub(crate) fn main_level(&self) -> &Level {
        self.outside.as_ref().map_or(&self.level, |o| &o.level)
    }
}

impl Player {
    /// 하던 일을 모두 멈추고 `at`에 세운다. 버블에 싸인 사람은 그대로 싸인 채 옮긴다.
    pub(crate) fn seat(&mut self, at: Vec3, facing: Vec3) {
        if self.active() {
            self.enter_bubble();
            self.state = State::Active;
        }
        (self.pos, self.prev_pos, self.safe, self.stood, self.facing) = (at, at, at, at.y - RADIUS, facing);
        (self.launch_window, self.launched, self.stun, self.flip) = (0, 0, 0, 0);
    }
}

/// 가게에 든 봇. 살 것을 정해 두지 않으므로 바로 나간다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    let (Some(p), Some(floor)) = (&w.players[i], &w.level.floor) else { return Input::default() };
    let goal = floor.doors[0].pos + Vec3::Z;
    Input { stick: crate::castle::walk(w, i, goal), special: w.tick % 30 < 2 && goal.distance(p.pos) < 1.4, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::castle::{BOUNTY, PLACES};
    use crate::rpg::{Event, FAN, HOPPER};

    const IDLE: Input = Input::IDLE;
    const PRESS: Input = Input { special: true, ..IDLE };

    fn run(w: &mut World, ticks: u32, inputs: [Input; 2]) {
        (0..ticks).for_each(|_| w.step(inputs));
    }

    /// 문이 열리는 동안 보이던 화면이 다 열린 다음에 다른 곳으로 건너뛰지 않는다.
    #[test]
    fn opening_doors_already_show_the_first_view() {
        for (place, title) in PLACES.map(|p| (p, false)).into_iter().chain([(Place::Garden, true)]) {
            let mut w = World::new(Level::of(if title { place } else { Place::Rooms }));
            w.join(0);
            if title { w.unveil() } else { w.depart(place, 0) }
            while w.curtain().is_none_or(|c| c.ticks < GRAND.done - 1) {
                w.step([IDLE; 2]);
            }
            let seen = w.cameras[0].eye();
            run(&mut w, 4, [IDLE; 2]);
            assert!(w.cameras[0].eye().distance(seen) < 1.5, "{place:?} {seen} {}", w.cameras[0].eye());
        }
    }

    /// 화면이 어두워지는 동안 창을 떠나도 새 층은 멈춘 채로 열린다.
    #[test]
    fn a_pause_during_the_doors_holds_on_the_other_side() {
        for ticks in [1, GRAND.swap - 1, GRAND.swap + 1] {
            let mut w = World::new(Level::of(Place::Hub));
            w.join(0);
            w.depart(Place::Garden, 0);
            run(&mut w, ticks, [IDLE; 2]);
            w.pause();
            run(&mut w, GRAND.done + 5, [IDLE; 2]);
            assert!(w.place() == Place::Garden && w.menu.is_some() && w.curtain().is_none(), "{ticks}");
        }
    }

    /// 문을 지나는 동안 한 사람이 떠나도 남은 사람이 건너편에서 이어 간다.
    #[test]
    fn a_partner_leaving_during_the_doors_does_not_hold_them() {
        for ticks in [1, ROOM.swap - 1, ROOM.swap + 1, ROOM.open + 1] {
            for gone in 0..2 {
                let mut w = World::new(Level::of(Place::Garden));
                w.join(0);
                w.join(1);
                let end = w.level.floor.as_ref().unwrap().passages[0].ends[1].0;
                w.depart(Place::Garden, 0);
                run(&mut w, ticks, [IDLE; 2]);
                w.leave(gone);
                run(&mut w, ROOM.done, [IDLE; 2]);
                let left = w.players[1 - gone].as_ref().unwrap();
                assert!(w.curtain().is_none() && left.pos.distance(end) < 4.0, "{ticks} {gone} {}", left.pos);
            }
        }
    }

    fn shop_door(w: &World) -> Option<Door> {
        w.level.floor.as_ref().unwrap().doors.iter().find(|d| d.to == Place::Shop).cloned()
    }

    /// 드러난 상점 문 앞에 모두 선다.
    fn at_door(place: Place, players: usize) -> World {
        let mut w = World::new(Level::of(place));
        w.drain = false;
        (0..players).for_each(|i| w.join(i));
        let door = shop_door(&w).unwrap();
        door.hidden.into_iter().for_each(|b| w.level.blocks[b].reveal());
        for (i, p) in w.players.iter_mut().flatten().enumerate() {
            p.seat(door.pos + Vec3::new(i as f32 - 0.5, RADIUS, 1.2), Vec3::NEG_Z);
        }
        w.level.enemies.clear();
        run(&mut w, 5, [IDLE; 2]);
        w
    }

    #[test]
    fn shop_keeps_the_outside_exactly_as_it_was() {
        for place in PLACES {
            let probe = World::new(Level::of(place));
            if shop_door(&probe).is_none() {
                continue;
            }
            for players in [1, 2] {
                let mut w = at_door(place, players);
                let (tick, saved) = (w.tick, serde_json::to_value(w.save().progress).unwrap());
                w.step([PRESS, IDLE]);
                run(&mut w, LIGHT.done + 2, [IDLE; 2]);
                assert_eq!(w.place(), Place::Shop, "{place:?}");
                assert_eq!(serde_json::to_value(w.save().progress).unwrap(), saved);
                run(&mut w, 300, [IDLE; 2]);
                assert!(!w.paused() && w.finished.is_none());
                w.step([PRESS, IDLE]);
                run(&mut w, LIGHT.done + 1, [IDLE; 2]);
                assert!(w.place() == place && w.tick <= tick + 5 && w.outside.is_none(), "{place:?}");
                assert_eq!(serde_json::to_value(w.save().progress).unwrap(), saved);
                let door = shop_door(&w).unwrap().pos;
                assert!(w.players.iter().flatten().all(|p| p.pos.distance(door) < 2.5));
            }
        }
    }

    /// 화면이 다 가려진 다음에야 장면이 바뀐다.
    #[test]
    fn scene_changes_only_behind_shut_doors() {
        let mut w = at_door(Place::Hub, 2);
        w.step([PRESS, IDLE]);
        let (mut before, mut last) = (w.place(), false);
        while let Some(c) = w.curtain() {
            if w.place() != before {
                assert!(last && c.covers() && c.to == w.place());
                before = w.place();
            }
            last = c.covers();
            w.step([IDLE; 2]);
        }
        assert_eq!(before, Place::Shop);
    }

    /// 새 층이 준비된 뒤에 새로 누른 버튼만 문을 빨리 열고, 그 버튼은 아무 일도 하지 않는다.
    #[test]
    fn a_fresh_press_hurries_only_the_opening() {
        let held = [Input { jump: true, special: true, ..IDLE }; 2];
        let ticks = |inputs: &dyn Fn(u32) -> [Input; 2]| {
            let mut w = at_door(Place::Hub, 2);
            w.depart(Place::Garden, 0);
            let n = (1..).find(|&n| {
                w.step(inputs(n));
                w.curtain().is_none()
            });
            w.step(inputs(n.unwrap()));
            assert!(w.place() == Place::Garden && w.players.iter().flatten().all(|p| p.vel.y <= 0.0) && w.shots.is_empty());
            n.unwrap()
        };
        assert_eq!(ticks(&|_| [IDLE; 2]), GRAND.done);
        assert_eq!(ticks(&|_| held), GRAND.done, "누르고 있던 버튼");
        assert_eq!(ticks(&|n| if n < GRAND.swap - 5 { held } else { [IDLE; 2] }), GRAND.done, "어두워지는 동안 누른 버튼");
        let fast = ticks(&|n| if n > GRAND.swap + 5 { held } else { [IDLE; 2] });
        assert!((GRAND.swap + 40..GRAND.done - 30).contains(&fast), "{fast}");
    }

    /// 시작 화면의 어둠을 이어받아, 다 열린 다음에야 이야기가 시작된다.
    #[test]
    fn the_first_story_waits_until_the_doors_are_open() {
        let mut w = World::new(Level::of(Place::Garden));
        w.story = true;
        w.join(0);
        w.unveil();
        assert!(w.curtain().is_some_and(|c| c.covers() && c.to == Place::Garden));
        while w.curtain().is_some() {
            assert!(w.talk.is_none() && w.tick == 0);
            w.step([IDLE; 2]);
        }
        run(&mut w, 3, [IDLE; 2]);
        assert!(w.talk.is_some());
    }

    /// 벽을 쏘기 전에는 문이 없다.
    #[test]
    fn hidden_doors_appear_when_shot() {
        for place in PLACES {
            let mut w = World::new(Level::of(place));
            // 앞의 층을 깨야 열리는 층의 기록도 불러올 수 있다.
            PLACES.into_iter().filter(|&p| p != place).for_each(|p| w.party.clear(p));
            w.join(0);
            let Some(Door { pos, hidden: Some(block), .. }) = shop_door(&w) else { continue };
            w.level.enemies.iter_mut().for_each(|e| e.alive = false);
            w.players[0].as_mut().unwrap().seat(pos + Vec3::new(0.0, RADIUS, 1.5), Vec3::NEG_Z);
            run(&mut w, 5, [IDLE; 2]);
            assert!(w.level.door(pos + Vec3::Y).is_none() && w.level.blocks[block].look == Look::Secret, "{place:?}");
            w.players[0].as_mut().unwrap().facing = Vec3::NEG_Z;
            w.step([Input { attack: true, ..IDLE }, IDLE]);
            run(&mut w, 60, [IDLE; 2]);
            assert!(w.level.door(pos + Vec3::Y).is_some(), "{place:?}");
            // 저장했다 불러와도 드러난 채다.
            let mut again = World::new(Level::of(place));
            assert!(again.restore(&w.save()) && again.level.door(pos + Vec3::Y).is_some());
        }
    }

    /// 정원의 상점에 들어간 한 사람. 첫 이야기는 이미 들었다.
    fn inside(story: bool) -> World {
        let mut w = at_door(Place::Garden, 1);
        w.story = story;
        w.told = vec![Scene::Start];
        w.step([PRESS, IDLE]);
        run(&mut w, LIGHT.done + 2, [IDLE; 2]);
        w
    }

    #[test]
    fn shop_takes_exactly_the_price() {
        let mut w = inside(false);
        let at = |w: &World, ware: Ware| w.level.floor.as_ref().unwrap().goods.iter().find(|g| g.ware == ware).unwrap().pos;
        let mut buy = |ware: Ware, purse: u32| {
            w.party.purse = purse;
            let spot = at(&w, ware).with_y(RADIUS) + Vec3::Z * 1.3;
            w.players[0].as_mut().unwrap().seat(spot, Vec3::NEG_Z);
            run(&mut w, 5, [IDLE; 2]);
            w.step([PRESS, IDLE]);
            (w.party.has(ware), w.party.purse, w.heroes[0].weapon)
        };
        assert_eq!(buy(Ware::Boots, 9), (false, 9, 0));
        assert_eq!(buy(Ware::Boots, 12), (true, 2, 0));
        assert_eq!(buy(Ware::Boots, 12), (true, 12, 0));
        assert_eq!(buy(Ware::Weapon(FAN), 6), (true, 0, FAN));
    }

    /// 동전을 다 모으고 적을 다 쓰러뜨리면 그 층의 물건을 모두 살 수 있다.
    #[test]
    fn every_shop_is_affordable() {
        for place in PLACES.into_iter().filter(|p| *p != Place::Hub) {
            let l = Level::of(place);
            let f = l.floor.as_ref().unwrap();
            let all = f.coins.len() as u32 + BOUNTY * l.enemies.len() as u32;
            assert!(all >= f.wares.iter().map(|w| w.1).sum(), "{place:?} {all}");
        }
    }

    /// 방을 둘러보이는 동안은 기다렸다가 인사하고, 다시 오면 둘러보이지도 인사하지도 않는다.
    #[test]
    fn keeper_says_hello_the_first_time() {
        for calm in [false, true] {
            let mut w = at_door(Place::Garden, 1);
            (w.story, w.told, w.calm) = (true, vec![Scene::Start], calm);
            w.step([PRESS, IDLE]);
            let (mut toured, mut last) = (0, w.reveal.is_some());
            while w.talk.is_none() {
                last = w.reveal.is_some();
                toured += u32::from(last && w.place() == Place::Shop && w.curtain().is_none());
                w.step([IDLE; 2]);
            }
            assert_eq!((toured > 30, last && !calm), (!calm, false), "{calm} {toured}");
            assert_eq!(w.talk.take().map(|t| t.scene), Some(Scene::Meet(Place::Garden)));
            for _ in 0..2 {
                w.depart(Place::Shop, 0);
                run(&mut w, LIGHT.done + 2, [IDLE; 2]);
            }
            assert!(w.place() == Place::Shop && w.reveal.is_none() && w.talk.is_none());
        }
    }

    /// 정원을 이미 깬 기록으로 처음 들르면 도둑을 묻지 않고, 그 인사도 한 번뿐이다.
    #[test]
    fn a_late_guest_hears_a_shorter_hello_once() {
        let mut w = at_door(Place::Garden, 1);
        (w.story, w.told) = (true, vec![Scene::Start]);
        w.party.cleared.push(Place::Garden);
        w.step([PRESS, IDLE]);
        while w.talk.is_none() {
            w.step([IDLE; 2]);
        }
        assert_eq!(w.talk.take().map(|t| t.scene), Some(Scene::Late(Place::Garden)));
        for _ in 0..2 {
            w.depart(Place::Shop, 0);
            run(&mut w, LIGHT.done + 2, [IDLE; 2]);
        }
        assert!(w.place() == Place::Shop && w.reveal.is_none() && w.talk.is_none());
    }

    /// 화면은 우물 위에서 시작해, 놀던 화면의 자리에서 끝난다.
    #[test]
    fn the_entry_shot_ends_on_the_resting_view() {
        let shop = row(Place::Garden);
        let (Some(View::Rail { eye, look, .. }), View::Fixed(rest)) = (shop.entry, shop.view) else { panic!("움직이는 화면과 멎은 화면이어야 한다") };
        assert!((eye[1], look[1]) == (rest.eye, rest.target) && (eye[0] - WELL).with_y(0.0).length() < 2.0);
    }

    /// 정원의 문만 달래의 가게로 가고, 나머지는 모리의 상점으로 간다.
    #[test]
    fn only_the_garden_door_opens_dallae_s_shop() {
        for place in PLACES.into_iter().filter(|&p| shop_door(&World::new(Level::of(p))).is_some()) {
            let mut w = at_door(place, 1);
            let name = w.title(Place::Shop);
            w.step([PRESS, IDLE]);
            run(&mut w, LIGHT.done + 2, [IDLE; 2]);
            let garden = place == Place::Garden;
            let floor = w.level.floor.as_ref().unwrap();
            assert_eq!(floor.folks[0].who, if garden { Speaker::Peddler(Place::Garden) } else { Speaker::Keeper }, "{place:?}");
            assert!(floor.keep == if garden { Place::Garden } else { Place::Hub } && floor.trick.is_some() == garden);
            assert!(w.title(Place::Shop) == name && (name == "달래의 바람 가게") == garden);
        }
    }

    /// `i`가 단지를 열고, `who`가 달래에게 가서 답한다. 길은 봇처럼 걷는 대신 옮겨 세우되, 바람이 부는 시간은 그대로 흐른다.
    fn play(w: &mut World, gale: Gale, i: usize, who: usize) {
        let jar = GALES.into_iter().find(|g| g.0 == gale).unwrap().1;
        let mut act = |i: usize, at: Vec3, wait: u32| {
            w.players[i].as_mut().unwrap().seat(at.with_y(RADIUS), Vec3::NEG_Z);
            run(w, wait, [IDLE; 2]);
            let mut input = [IDLE; 2];
            input[i] = PRESS;
            w.step(input);
            w.step([IDLE; 2]);
        };
        act(i, jar + (jar - WELL).normalize() * 1.1, 2);
        act(who, row(Place::Garden).stand + v(-1.2, 0.0, 1.6), 2);
    }

    /// `alone`이면 그 번호의 사람만 남아 정원의 상점에 있다.
    fn party(players: usize, alone: usize) -> World {
        let mut w = at_door(Place::Garden, 2);
        w.step([PRESS, IDLE]);
        run(&mut w, LIGHT.done + 2, [IDLE; 2]);
        if players == 1 {
            w.leave(1 - alone);
        }
        // 문 앞의 동전을 주웠을 수 있다.
        w.party.purse = 0;
        w
    }

    fn cost(w: &World, ware: Ware) -> u32 {
        let floor = w.level.floor.as_ref().unwrap();
        floor.price(floor.goods.iter().find(|g| g.ware == ware).unwrap(), &w.party)
    }

    fn take(w: &mut World, ware: Ware) {
        let at = w.level.floor.as_ref().unwrap().goods.iter().find(|g| g.ware == ware).unwrap().pos;
        let i = usize::from(w.players[0].is_none());
        w.players[i].as_mut().unwrap().seat(at.with_y(RADIUS) + Vec3::Z * 1.3, Vec3::NEG_Z);
        run(w, 5, [IDLE; 2]);
        // 짝은 문 앞에 서 있을 수 있어, 사는 사람만 누른다.
        let mut inputs = [IDLE; 2];
        inputs[i] = PRESS;
        w.step(inputs);
        w.step([IDLE; 2]);
    }

    /// 혼자서도, 누가 단지를 열고 누가 답해도 이길 수 있다. 상은 한 번뿐이고 저장했다 불러와도, 나갔다 와도 그대로다.
    #[test]
    fn the_right_wind_wins_one_thing_once() {
        for (players, i, who) in [(1, 0, 0), (1, 1, 1), (2, 0, 1), (2, 1, 0), (2, 0, 0), (2, 1, 1)] {
            let mut w = party(players, i);
            assert_eq!([Ware::Lens, Ware::Weapon(HOPPER), Ware::Boots].map(|g| cost(&w, g)), [5, 8, 10]);
            play(&mut w, Gale::Lift, i, who);
            assert_eq!(w.party.deals, [(Place::Garden, false)], "{players} {i} {who}");
            // 다시 맞혀도 더 받지 않는다.
            play(&mut w, Gale::Lift, i, who);
            assert_eq!((w.party.deals.len(), w.party.purse), (1, 0));
            let mut again = World::new(Level::of(Place::Garden));
            assert!(again.restore(&serde_json::from_str(&serde_json::to_string(&w.save()).unwrap()).unwrap()));
            assert_eq!(again.party.deals, w.party.deals);
            for _ in 0..2 {
                w.depart(Place::Shop, 0);
                run(&mut w, LIGHT.done + 2, [IDLE; 2]);
            }
            w.party.purse = 0;
            assert_eq!([Ware::Lens, Ware::Weapon(HOPPER), Ware::Boots].map(|g| cost(&w, g)), [0, 0, 10]);
            // 장화는 여덟 닢이 넘어 돈이 있어야 한다.
            take(&mut w, Ware::Boots);
            assert!(!w.party.has(Ware::Boots));
            take(&mut w, Ware::Weapon(HOPPER));
            assert!(w.party.has(Ware::Weapon(HOPPER)) && w.party.purse == 0 && w.party.deals == [(Place::Garden, true)], "{players} {i} {who}");
            assert_eq!(cost(&w, Ware::Lens), 5);
            play(&mut w, Gale::Lift, i, who);
            assert_eq!(w.party.deals, [(Place::Garden, true)]);
            let mut again = World::new(Level::of(Place::Garden));
            assert!(again.restore(&w.save()) && again.party.deals == [(Place::Garden, true)]);
        }
    }

    /// 혼자 걸어서도 바람이 그치기 전에 달래에게 닿는다.
    #[test]
    fn one_player_can_walk_the_answer_in_time() {
        for i in [0, 1] {
            let mut w = party(1, i);
            w.players[i].as_mut().unwrap().seat(GALES[0].1.with_y(RADIUS) + Vec3::Z * 1.2, Vec3::NEG_Z);
            run(&mut w, 3, [IDLE; 2]);
            let mut inputs = [IDLE; 2];
            inputs[i] = PRESS;
            w.step(inputs);
            // 난간과 단지를 남쪽으로 돌아간다.
            let mut path = [v(10.0, 0.0, 3.6), v(13.8, 0.0, 3.4), v(13.9, 0.0, -1.5)].into_iter().peekable();
            while let Some(&goal) = path.peek() {
                let mut inputs = [IDLE; 2];
                inputs[i].stick = crate::castle::walk(&w, i, goal);
                w.step(inputs);
                if w.players[i].as_ref().unwrap().pos.distance(goal.with_y(RADIUS)) < 0.6 {
                    path.next();
                }
                assert!(w.level.floor.as_ref().unwrap().trick.unwrap().gale.is_some(), "바람이 먼저 그쳤다: {goal}");
            }
            let mut inputs = [IDLE; 2];
            inputs[i] = PRESS;
            w.step(inputs);
            assert_eq!(w.party.deals, [(Place::Garden, false)]);
        }
    }

    /// 틀려도 바람이 그칠 뿐이고 동전도 체력도 그대로다. 맞히지 않아도 제값에 살 수 있다.
    #[test]
    fn a_wrong_wind_costs_nothing_and_list_price_always_works() {
        for gale in [Gale::Push, Gale::Whirl, Gale::Hush] {
            let mut w = party(2, 0);
            w.party.purse = 29;
            let before = (w.party.clone(), w.heroes.each_ref().map(|h| h.hp));
            play(&mut w, gale, 0, 1);
            let trick = w.level.floor.as_ref().unwrap().trick.unwrap();
            assert!(trick.gale.is_none(), "{gale:?}");
            assert!((&w.party, w.heroes.each_ref().map(|h| h.hp)) == (&before.0, before.1), "{gale:?}");
            for (ware, left) in [(Ware::Lens, 24), (Ware::Boots, 14), (Ware::Weapon(FAN), 8), (Ware::Weapon(HOPPER), 0)] {
                take(&mut w, ware);
                assert!(w.party.has(ware) && w.party.purse == left, "{gale:?} {ware:?} {}", w.party.purse);
            }
            assert!(w.party.deals.is_empty());
        }
    }

    /// 거저 줄 물건을 다 가졌으면 그 값만큼 동전을 준다.
    #[test]
    fn winning_with_nothing_left_to_take_pays_coins() {
        let mut w = party(1, 0);
        w.party.wares.push(Ware::Lens);
        [FAN, HOPPER].into_iter().for_each(|n| w.party.own(n));
        play(&mut w, Gale::Lift, 0, 0);
        assert_eq!((w.party.purse, &w.party.deals[..]), (8, &[(Place::Garden, true)][..]));
        assert_eq!(cost(&w, Ware::Boots), 10);
    }

    /// 바람마다 몸을 다르게 움직이고, 정해진 때에 그친다. 벽과 화면 밖으로 밀어내지 않는다.
    #[test]
    fn each_wind_moves_a_body_its_own_way() {
        for (players, long) in [(1, BLOW * 2), (2, BLOW)] {
            for (gale, jar) in GALES {
                let mut w = party(players, 0);
                w.players[0].as_mut().unwrap().seat(jar.with_y(RADIUS) + (jar - WELL).normalize() * 1.1, Vec3::NEG_Z);
                run(&mut w, 3, [IDLE; 2]);
                w.step([PRESS, IDLE]);
                assert!(w.notices.iter().any(|n| n.event == Event::Uncork) && w.level.floor.as_ref().unwrap().trick.unwrap().gale == Some(gale), "{gale:?}");
                // 우물 바로 앞에 선다.
                let from = WELL + v(0.0, RADIUS, 1.9);
                w.players[0].as_mut().unwrap().seat(from, Vec3::NEG_Z);
                let (mut high, mut far, mut swept, mut ticks) = (0.0f32, 0.0f32, 0.0f32, 1);
                while w.level.floor.as_ref().unwrap().trick.unwrap().gale.is_some() {
                    w.step([IDLE; 2]);
                    ticks += 1;
                    let p = w.players[0].as_ref().unwrap();
                    assert!(p.active() && (p.pos - WELL).with_y(0.0).length() < 7.0 && p.pos.z < 5.0, "{gale:?} {}", p.pos);
                    (high, far, swept) = (high.max(p.pos.y), far.max(p.pos.distance(from)), swept.min(p.pos.z));
                }
                assert!((ticks as i32 - long as i32).abs() <= 1, "{gale:?} {ticks}");
                let moved = [high > 2.5, high < 1.5 && far > 3.0, swept < -1.0, far < 0.3];
                assert!(moved[gale as usize], "{gale:?} {high} {far} {swept}");
                run(&mut w, 90, [IDLE; 2]);
                assert!(w.level.floor.as_ref().unwrap().winds.is_empty() && w.players[0].as_ref().unwrap().ground.is_some());
            }
        }
    }

    /// 단지와 물건과 문과 주인의 자리가 겹쳐 엉뚱한 일을 하지 않는다.
    #[test]
    fn every_spot_in_dallae_s_shop_does_its_own_thing() {
        let mut w = World::new(Level::shop(Place::Garden));
        w.join(0);
        w.story = true;
        let floor = w.level.floor.clone().unwrap();
        let up = Vec3::Y * RADIUS;
        for (gale, at) in GALES {
            for n in 0..8 {
                let p = at + up + Quat::from_rotation_y(n as f32) * Vec3::X * 0.9;
                assert!(w.level.door(p).is_none() && w.jar(p).is_some_and(|j| j.0 == gale), "{gale:?} {p}");
            }
        }
        for good in &floor.goods {
            let p = good.pos.with_y(RADIUS) + Vec3::Z * 1.3;
            assert!(w.level.door(p).is_none() && w.jar(p).is_none() && floor.offer(p, &w.party).is_some_and(|g| g.ware == good.ware), "{:?}", good.ware);
        }
        let p = floor.folks[0].pos + v(-1.0, RADIUS, 1.3);
        assert!(w.level.door(p).is_none() && w.jar(p).is_none() && w.neighbor(p).is_some());
    }

    /// 정원에서 모리가 알려 주던 실마리를 달래가 모두 말한다.
    #[test]
    fn dallae_carries_every_clue_mori_gave() {
        let lines: String = crate::chat::meet(Place::Garden).iter().map(|l| l.text).collect();
        for clue in ["두건 쓴 그림자", "창밖", "노래가 끝나기 전에", "멎었소", "창에 바짝", "흙의 원소", "나선 나무 위쪽"] {
            assert!(lines.contains(clue), "{clue}");
        }
    }

    /// 상점의 상을 모르던 때의 저장 파일도 열리고, 모리의 인사를 들은 기록도 남아 있다.
    #[test]
    fn saves_from_before_the_shops_still_open() {
        let mut w = at_door(Place::Garden, 1);
        w.told = vec![Scene::Start, Scene::Shop, Scene::Chat(Speaker::Keeper, 2)];
        let mut old = serde_json::to_value(w.save()).unwrap();
        assert!(old["progress"]["party"].as_object_mut().unwrap().remove("deals").is_some());
        let mut again = World::new(Level::of(Place::Garden));
        assert!(again.restore(&serde_json::from_value(old).unwrap()));
        assert!(again.party.deals.is_empty() && again.told == w.told);
    }

    /// 빚은 과일을 반만 듣게 하고, 저장되며, 보스가 쓰러지면 갚는다. 예전 저장에는 빚이 없다.
    #[test]
    fn a_debt_halves_fruit_until_a_boss_falls() {
        let healed = |debt: u32| {
            let mut w = at_door(Place::Garden, 1);
            (w.party.debt, w.heroes[0].hp) = (debt, 10.0);
            let at = w.players[0].as_ref().unwrap().pos;
            w.level.fruits = vec![crate::level::Fruit { pos: at, ..w.level.fruits[0].clone() }];
            w.step([IDLE; 2]);
            w.heroes[0].hp - 10.0
        };
        let (full, half) = (healed(0), healed(30));
        assert!(full > 1.0 && (half * 2.0 - full).abs() < 0.2, "{full} {half}");

        let mut w = at_door(Place::Garden, 1);
        w.party.debt = 30;
        let mut old = serde_json::to_value(w.save()).unwrap();
        let mut again = World::new(Level::of(Place::Garden));
        assert!(again.restore(&serde_json::from_value(old.clone()).unwrap()) && again.party.debt == 30);
        assert!(old["progress"]["party"].as_object_mut().unwrap().remove("debt").is_some());
        assert!(again.restore(&serde_json::from_value(old).unwrap()) && again.party.debt == 0);

        w = World::new(Level::of(Place::Garden));
        w.join(0);
        w.party.debt = 30;
        let boss = w.level.floor_mut().boss.as_mut().unwrap();
        (boss.awake, boss.shield, boss.hp, boss.phase) = (true, 0, 1.0, boss.turns().len() as u32);
        let at = boss.pos;
        assert!(w.strike_boss(1e6, None, at) && w.party.cleared == [Place::Garden] && w.party.debt == 0);
    }

    #[test]
    fn someone_who_joins_or_faints_in_the_shop_comes_out_too() {
        let mut w = at_door(Place::Garden, 1);
        w.step([PRESS, IDLE]);
        run(&mut w, LIGHT.done + 2, [IDLE; 2]);
        w.join(1);
        run(&mut w, 5, [IDLE; 2]);
        let exit = shop_door(&w).unwrap().pos;
        w.players[0].as_mut().unwrap().seat(exit + Vec3::new(0.0, RADIUS, 1.2), Vec3::Z);
        run(&mut w, 5, [IDLE; 2]);
        w.step([PRESS, IDLE]);
        run(&mut w, LIGHT.done + 5, [IDLE; 2]);
        assert_eq!(w.place(), Place::Garden);
        assert!(w.players.iter().flatten().filter(|p| p.active()).count() == 2);
    }
}
