//! 성 1층 "바람의 정원". 방을 가로로 잇고 남쪽을 틔워, 카메라가 늘 북쪽을 본다.
//!
//! 숨은 상점 | 앞뜰(시작) | 바람 뜰(열쇠) | 뒤뜰 | 출구

use glam::Vec3;

use crate::rpg::{FAN, GIANT, HOPPER, STAR};
use crate::{Input, World};
use crate::level::{Block, Course, EnemyKind, Gate, Lesson, Level, Look, Sign, Switch, SwitchKind};

/// 방을 나누는 벽의 x 좌표. 문은 모두 z = 0에 있다.
pub const WALLS: [f32; 4] = [0.0, 20.0, 41.0, 61.0];
pub const WEST: f32 = -15.0;
pub const EAST: f32 = 70.0;
pub const DEPTH: f32 = 7.0;
pub const WALL_HEIGHT: f32 = 10.0;
/// 보이지 않는 벽까지의 높이. 성벽을 넘어가지 못한다.
const SKY: f32 = 45.0;
pub const DOOR_HEIGHT: f32 = 4.5;
const HEDGE: f32 = 0.8;
/// 2단 점프로는 닿지 않는 높이.
pub const LEDGE: f32 = 7.5;
/// 숨은 발판. 앞의 둘은 차례로 밟으면 열쇠에 닿는다.
pub const STEPS: [Vec3; 3] = [Vec3::new(31.0, 0.85, -5.0), Vec3::new(27.0, 2.65, -5.0), Vec3::new(51.0, 0.85, -4.0)];
/// 적이 떨어뜨리는 동전.
pub const BOUNTY: u32 = 2;
const WIND: usize = 3;
/// 저장하는 이정표. 불이 들어온 곳에서 다시 시작한다.
pub const CAMPS: [Vec3; 4] =
    [Vec3::new(-1.8, 0.0, 3.2), Vec3::new(2.5, 0.0, -3.0), Vec3::new(22.2, 0.0, -3.0), Vec3::new(43.2, 0.0, -3.0)];
const CAMP_REACH: f32 = 2.4;
const LOCK: usize = 4;
const REACH: f32 = 1.3;
const SHOP_REACH: f32 = 2.0;

#[derive(Clone, Debug)]
pub struct Garden {
    /// 아직 줍지 않은 동전.
    pub coins: Vec<Vec3>,
    pub purse: u32,
    /// 놓여 있는 열쇠. 주우면 `None`이 된다.
    pub key: Option<Vec3>,
    pub goods: Vec<Good>,
    /// 놓여 있는 무기와 자리.
    pub finds: Vec<(Vec3, usize)>,
    pub wind: Wind,
    /// 한 번이라도 들어가 본 방. 지도에 그린다.
    pub visited: [bool; WALLS.len() + 1],
    /// 마지막으로 불을 켠 `CAMPS`의 번호.
    pub camp: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ware {
    /// 숨은 발판의 윤곽이 보인다.
    Lens,
    /// 더 높이 뛴다.
    Boots,
    Weapon(usize),
}

#[derive(Clone, Debug)]
pub struct Good {
    pub ware: Ware,
    pub pos: Vec3,
    pub price: u32,
    pub sold: bool,
}

/// 같은 번호의 발판이 눌려 있는 동안 활공하는 2P를 띄우는 바람.
#[derive(Clone, Debug)]
pub struct Wind {
    pub pos: Vec3,
    pub radius: f32,
    pub height: f32,
    pub group: usize,
    pub on: bool,
}

impl Garden {
    /// 바람이 띄워 주는 자리인지.
    pub fn lifts(&self, p: Vec3) -> bool {
        let to = p - self.wind.pos;
        self.wind.on && to.with_y(0.0).length() < self.wind.radius && (0.0..self.wind.height).contains(&to.y)
    }

    /// 다른 이정표에 닿아 불이 옮겨 붙었으면 그 자리.
    pub(crate) fn rest(&mut self, p: Vec3) -> Option<Vec3> {
        let near = CAMPS.iter().position(|c| c.distance(p) < CAMP_REACH)?;
        (self.camp.replace(near) != Some(near)).then_some(CAMPS[near])
    }

    pub fn has(&self, ware: Ware) -> bool {
        self.goods.iter().any(|g| g.ware == ware && g.sold)
    }

    /// 손이 닿는 물건 가운데 가장 가까운 것.
    pub fn offer(&self, p: Vec3) -> Option<&Good> {
        let near = self.goods.iter().filter(|g| !g.sold && g.pos.distance(p) < SHOP_REACH);
        near.min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)))
    }

    /// 앞에 있는 물건을 샀으면 무엇인지 돌려준다.
    pub fn buy(&mut self, p: Vec3) -> Option<Ware> {
        let (ware, price) = self.offer(p).map(|g| (g.ware, g.price))?;
        self.purse = self.purse.checked_sub(price)?;
        self.goods.iter_mut().find(|g| g.ware == ware)?.sold = true;
        Some(ware)
    }

    /// 손이 닿는 동전, 열쇠, 무기를 줍는다. 주운 무기를 돌려준다.
    pub fn collect(&mut self, p: Vec3) -> Option<usize> {
        let before = self.coins.len();
        self.coins.retain(|c| c.distance(p) > REACH);
        self.purse += (before - self.coins.len()) as u32;
        self.key = self.key.filter(|k| k.distance(p) > REACH);
        let found = self.finds.iter().position(|(at, _)| at.distance(p) < REACH)?;
        Some(self.finds.swap_remove(found).1)
    }
}

/// 몇 번째 방인지. 0은 상점이다.
pub fn room(p: Vec3) -> usize {
    WALLS.iter().filter(|&&x| p.x > x).count()
}

fn wall(level: &mut Level, from: Vec3, to: Vec3, look: Look) {
    level.blocks.push(Block { center: from.midpoint(to), half: (to - from) / 2.0, rot: glam::Quat::IDENTITY, look });
}

impl Level {
    pub fn garden() -> Self {
        let mut c = Course::new();
        c.yaw = -std::f32::consts::FRAC_PI_2;
        c.gap(68.0, 0.0);
        let mut l = c.level;
        let v = Vec3::new;

        // 바닥은 진행 방향으로 길게 놓아야 밑의 바위와 풀이 제대로 붙는다.
        l.blocks.push(Block {
            center: v((WEST + EAST) / 2.0, -1.0, 0.0),
            half: v(DEPTH + 0.2, 1.0, (EAST - WEST) / 2.0),
            rot: glam::Quat::from_rotation_y(c.yaw),
            look: Look::Floor,
        });
        wall(&mut l, v(WEST, -2.0, -DEPTH - 1.0), v(EAST, WALL_HEIGHT, -DEPTH), Look::Prop);
        wall(&mut l, v(WEST, WALL_HEIGHT, -DEPTH - 1.0), v(EAST, SKY, -DEPTH), Look::Unseen);
        // 카메라가 있는 남쪽은 낮은 울타리만 보인다.
        wall(&mut l, v(WEST, -2.0, DEPTH), v(EAST, HEDGE, DEPTH + 1.0), Look::Hedge);
        wall(&mut l, v(WEST, HEDGE, DEPTH), v(EAST, SKY, DEPTH + 1.0), Look::Unseen);
        // 방을 나누는 벽도 카메라 쪽은 낮은 울타리로 두어 지나가는 플레이어를 가리지 않는다.
        for x in [WEST, EAST].into_iter().chain(WALLS) {
            let (a, b) = (x - 0.5, x + 0.5);
            wall(&mut l, v(a, -2.0, -DEPTH), v(b, WALL_HEIGHT, -2.0), Look::Prop);
            wall(&mut l, v(a, WALL_HEIGHT, -DEPTH), v(b, SKY, -2.0), Look::Unseen);
            wall(&mut l, v(a, -2.0, 2.0), v(b, HEDGE, DEPTH), Look::Hedge);
            wall(&mut l, v(a, HEDGE, 2.0), v(b, SKY, DEPTH), Look::Unseen);
            if WALLS.contains(&x) {
                wall(&mut l, v(a, DOOR_HEIGHT, -2.0), v(b, DOOR_HEIGHT + 0.7, 2.0), Look::Prop);
                wall(&mut l, v(a, DOOR_HEIGHT + 0.7, -2.0), v(b, SKY, 2.0), Look::Unseen);
            } else {
                wall(&mut l, v(a, -2.0, -2.0), v(b, WALL_HEIGHT, 2.0), Look::Prop);
                wall(&mut l, v(a, WALL_HEIGHT, -2.0), v(b, SKY, 2.0), Look::Unseen);
            }
        }

        // 상점으로 가는 금 간 벽
        wall(&mut l, v(-0.45, 0.0, -2.0), v(0.45, DOOR_HEIGHT, 2.0), Look::Cracked);
        for step in STEPS {
            let half = v(1.1, 0.35, 1.1);
            wall(&mut l, step - half, step + half, Look::Ghost);
        }
        // 앞뜰의 동전 선반과 바람 뜰의 열쇠 선반
        wall(&mut l, v(13.5, 4.0, -DEPTH), v(19.5, 4.5, -3.5), Look::Prop);
        wall(&mut l, v(34.0, LEDGE - 0.5, -DEPTH), v(40.5, LEDGE, -3.0), Look::Prop);

        // 열쇠로 여는 출구
        wall(&mut l, v(60.6, 0.0, -2.0), v(61.4, DOOR_HEIGHT, 2.0), Look::Gate(LOCK));
        let closed = l.blocks[l.blocks.len() - 1].center;
        l.gates.push(Gate {
            group: LOCK,
            block: l.blocks.len() - 1,
            closed,
            open: closed - Vec3::Y * (DOOR_HEIGHT + 0.2),
            t: 0.0,
            latch: true,
            from: 60.5,
            to: 61.5,
            lane: 0.0,
        });
        for (kind, group, pos) in [(SwitchKind::Lock, LOCK, v(60.0, 0.0, 0.0)), (SwitchKind::Plate, WIND, v(24.0, 0.0, 4.0))] {
            l.switches.push(Switch { kind, group, pos, solo_pos: pos, on_until: 0, order: None });
        }
        l.add_crate(WIND, v(36.5, 0.6, 3.5));
        for (kind, at) in [
            (EnemyKind::Chaser, v(13.0, 0.6, 2.0)),
            (EnemyKind::Chaser, v(47.0, 0.6, 1.0)),
            (EnemyKind::Spiky, v(55.0, 0.6, 0.0)),
            (EnemyKind::Chaser, v(16.0, 0.6, -2.5)),
            (EnemyKind::Chaser, v(33.0, 0.6, -1.0)),
            (EnemyKind::Spiky, v(50.0, 0.6, 1.0)),
        ] {
            l.add_enemy(kind, at, Vec3::Z);
        }
        for (lesson, player, x, y, z) in [
            (Lesson::Shoot, 0, 6.5, 5.5, -6.6),
            (Lesson::Shoot, 1, 12.5, 5.5, -6.6),
            (Lesson::Buy, 0, -5.0, 7.5, -6.6),
            (Lesson::Buy, 1, -9.0, 7.5, -6.6),
            (Lesson::Throw, 0, 31.3, 6.0, -6.6),
            (Lesson::Glide, 1, 26.2, 6.0, -6.6),
        ] {
            l.signs.push(Sign { lesson, player, pos: v(x, y, z), across: Vec3::X });
        }

        for (x, z, big) in [(10.0, 4.5, false), (38.5, 5.0, true), (43.5, -5.0, false), (58.0, 5.0, true)] {
            l.add_fruit(v(x, 0.8, z), big);
        }
        let mut coins = vec![];
        for (x, y, z, count) in
            [(6.0, 0.7, 0.0, 5), (14.5, 5.2, -5.5, 3), (22.5, 0.7, -1.0, 4), (44.0, 0.7, 3.0, 4), (50.5, 8.0, -4.0, 2)]
        {
            coins.extend((0..count).map(|i| v(x + i as f32 * 1.7, y, z)));
        }
        l.garden = Some(Garden {
            coins,
            purse: 0,
            key: Some(v(38.0, LEDGE + 1.0, -5.0)),
            goods: [(-3.2, 5, Ware::Lens), (-6.0, 10, Ware::Boots), (-8.8, 6, Ware::Weapon(FAN)), (-11.6, 8, Ware::Weapon(HOPPER))]
                .map(|(x, price, ware)| Good { ware, pos: v(x, 0.5, -3.5), price, sold: false })
                .into(),
            finds: vec![(v(18.6, 5.2, -5.0), GIANT), (v(53.0, 8.0, -4.0), STAR)],
            visited: [false; 5],
            camp: None,
            wind: Wind { pos: v(29.0, 0.0, 2.0), radius: 2.0, height: 12.0, group: WIND, on: false },
        });
        l
    }
}

/// 정원을 끝까지 푸는 자동 입력. 완주 시험과 시연에 쓴다.
pub(crate) fn bot(w: &World, i: usize) -> Input {
    if let Some(talk) = &w.talk {
        // 시연을 보는 사람이 읽을 틈을 둔다.
        return Input { jump: talk.typed() && talk.ticks % 60 < 2, ..Default::default() };
    }
    let (Some(p), Some(g)) = (&w.players[i], &w.level.garden) else { return Input::default() };
    if !p.active() {
        return Input::default();
    }
    let v = Vec3::new;
    let press = w.tick % 4 < 2;
    let grounded = p.ground.is_some();
    let looks = |look: Look, at: Vec3| w.level.blocks.iter().any(|b| b.look == look && b.center.distance(at) < 0.1);
    let mut goal = v(67.0, 0.0, if i == 0 { -1.0 } else { 1.0 });
    let mut jump = false;
    let mut special = false;
    let mut attack = w.level.enemies.iter().any(|e| {
        let to = e.pos - p.pos;
        e.alive && room(e.pos) == room(p.pos) && to.length() < 14.0 && to.dot(p.facing) > 0.0
    });
    if i == 1 && g.key.is_some() {
        // 바람이 불면 새가 되어 떠오른 뒤 선반으로 건너간다.
        goal = g.wind.pos;
        if g.wind.on {
            special = !grounded;
            jump = goal.distance(p.pos) < 1.2 || !grounded;
            if p.pos.y > 11.0 || !grounded && p.pos.y > LEDGE && !g.lifts(p.pos) {
                goal = v(38.0, 0.0, -5.0);
            }
        }
    } else if i == 0 && !g.has(Ware::Lens) {
        let lens = &g.goods[0];
        let coin = g.coins.iter().filter(|c| c.y < 1.0 && room(**c) == 1);
        let nearest = coin.min_by(|a, b| a.distance(p.pos).total_cmp(&b.distance(p.pos)));
        if g.purse < lens.price && let Some(&coin) = nearest {
            goal = coin;
        } else if w.level.blocks.iter().any(|b| b.look == Look::Cracked && b.half.y > 0.0) {
            goal = v(1.5, 0.0, 0.0);
            attack = p.facing.x < -0.9;
        } else {
            goal = lens.pos + Vec3::Z;
            special = press && goal.distance(p.pos) < 1.0;
        }
    } else if i == 0 && g.key.is_some() && w.solo() {
        let [first, second, _] = STEPS;
        let above = |step: Vec3| p.pos.y > step.y && (p.pos - step).with_y(0.0).length() < 1.6;
        if looks(Look::Ghost, first) || looks(Look::Ghost, second) {
            // 서쪽에서 동쪽을 보며 낮은 것은 서서, 높은 것은 뛰면서 쏜다.
            let lined = (p.pos.z - first.z).abs() < 0.4 && p.pos.x > 21.5 && p.pos.x < 24.5;
            goal = if lined { p.pos + Vec3::X * 0.4 } else { v(22.0, 0.0, first.z) };
            attack = lined && p.facing.x > 0.95;
            jump = attack && !looks(Look::Ghost, first) && (grounded || p.vel.y > 0.0);
        } else if grounded && above(second) || !grounded && p.pos.y > 1.6 && p.facing.x > 0.7 {
            goal = v(38.0, 0.0, first.z);
            jump = p.facing.x > 0.95 && (grounded || p.vel.y > 0.0 || p.pos.y < LEDGE + 1.0 && press);
        } else if grounded && above(first) || !grounded && p.pos.y > 1.6 && p.facing.x < -0.7 {
            goal = second;
            jump = p.facing.x < -0.95 && (grounded || p.vel.y > 0.0);
        } else {
            // 북쪽 벽이 막아 주므로 남쪽에서 뛰어오른다.
            let south = first + Vec3::Z * 3.0;
            let ready = (p.pos.x - first.x).abs() < 0.5 && p.pos.z < south.z + 0.5;
            goal = if ready { first } else { south };
            jump = ready && p.facing.z < -0.95 && (grounded || p.vel.y > 0.0);
        }
    } else if i == 0 && g.key.is_some() {
        let c = &w.level.crates[0];
        let plate = v(24.0, 0.0, 4.0);
        if c.held {
            goal = p.pos + (plate - p.pos).with_y(0.0).normalize_or_zero() * 2.0;
            special = press && p.pos.x > 21.0 && p.facing.dot((goal - p.pos).normalize_or_zero()) > 0.95;
        } else if c.pos.distance(c.home) < 0.5 {
            goal = c.pos;
            special = press && c.pos.distance(p.pos) < 1.8;
        } else {
            goal = v(36.0, 0.0, 1.0);
        }
    }

    // 다른 방으로 갈 때는 사이에 있는 문을 똑바로 지난다.
    let (here, there) = (room(p.pos), room(goal));
    if here != there {
        let x = WALLS[if there > here { here } else { here - 1 }];
        let way = (there as f32 - here as f32).signum();
        goal = if p.pos.z.abs() > 1.2 { v(x - way * 2.0, 0.0, 0.0) } else { v(x + way * 1.5, 0.0, 0.0) };
    }
    let wish = ((goal - p.pos).with_y(0.0) * 0.5 - p.vel.with_y(0.0) * 0.12).clamp_length_max(1.0);
    let camera = w.cameras[i];
    Input { stick: glam::Vec2::new(wish.dot(camera.right()), wish.dot(camera.dir)), jump, attack, special, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::Scene;

    fn garden(players: usize) -> World {
        let mut w = World::new(Level::garden());
        (0..players).for_each(|i| w.join(i));
        wait(&mut w, 10);
        w
    }

    fn wait(w: &mut World, ticks: u32) {
        (0..ticks).for_each(|_| w.step([Input::default(); 2]));
    }

    fn state(w: &World) -> &Garden {
        w.level.garden.as_ref().unwrap()
    }

    fn put(w: &mut World, i: usize, x: f32, y: f32, z: f32) {
        w.players[i].as_mut().unwrap().pos = Vec3::new(x, y, z);
        wait(w, 5);
    }

    fn count(w: &World, look: Look) -> usize {
        w.level.blocks.iter().filter(|b| b.look == look && b.half.y > 0.0).count()
    }

    #[test]
    fn garden_can_be_finished_alone_and_together() {
        for (players, story) in [(1, false), (2, false), (1, true), (2, true)] {
            let mut w = garden(players);
            w.story = story;
            while w.finished.is_none() && w.tick < 60 * 90 {
                w.step([w.bot(0), w.bot(1)]);
            }
            let at: Vec<_> = w.players.iter().flatten().map(|p| p.pos).collect();
            assert!(w.finished.is_some(), "{players}인: {at:?} {:?}", state(&w));
            assert_eq!((w.falls, w.faints), (0, 0));
            assert_eq!(w.told.len(), if story { 4 } else { 0 });
            println!("{players}인 {:.1}초", w.finished.unwrap() as f32 / 60.0);
        }
    }

    #[test]
    fn shots_reveal_what_is_hidden() {
        let mut w = garden(1);
        w.level.enemies.clear();
        let shoot = Input { attack: true, ..Default::default() };
        put(&mut w, 0, 4.0, 0.5, 0.0);
        w.players[0].as_mut().unwrap().facing = Vec3::NEG_X;
        w.step([shoot, Input::default()]);
        wait(&mut w, 30);
        assert_eq!(count(&w, Look::Cracked), 0);
        // 드러나기 전의 발판은 그대로 지나간다.
        assert!(w.level.blocks.iter().filter(|b| b.look == Look::Ghost).all(|b| b.push_out(b.center, 0.5).is_none()));
        put(&mut w, 0, 26.0, 0.5, -5.0);
        w.players[0].as_mut().unwrap().facing = Vec3::X;
        w.step([shoot, Input::default()]);
        wait(&mut w, 30);
        assert_eq!((count(&w, Look::Ghost), count(&w, Look::Found)), (2, 1));
    }

    #[test]
    fn exit_needs_the_key() {
        let mut w = garden(1);
        put(&mut w, 0, 59.0, 0.5, 0.0);
        wait(&mut w, 60);
        assert_eq!(w.level.gates[0].t, 0.0);
        w.level.garden.as_mut().unwrap().key = None;
        wait(&mut w, 60);
        assert_eq!(w.level.gates[0].t, 1.0);
    }

    #[test]
    fn wind_lifts_only_the_bird_and_only_while_pressed() {
        let glide = |w: &World| Input { jump: true, special: w.players[1].as_ref().unwrap().ground.is_none(), ..Default::default() };
        for (pressed, lifted) in [(false, false), (true, true)] {
            let mut w = garden(2);
            put(&mut w, 0, if pressed { 24.0 } else { 21.5 }, 0.5, 4.0);
            put(&mut w, 1, 29.0, 0.5, 2.0);
            let mut top: f32 = 0.0;
            for _ in 0..180 {
                w.step([Input::default(), glide(&w)]);
                top = top.max(w.players[1].as_ref().unwrap().pos.y);
            }
            assert_eq!(top > LEDGE + 1.0, lifted, "{top}");
        }
    }

    #[test]
    fn key_is_out_of_reach_until_something_helps() {
        // 선반 옆에서 가장 높이 뛰어도 장화 없이는 오르지 못한다.
        for (boots, reached) in [(false, false), (true, true)] {
            let mut w = garden(1);
            w.level.garden.as_mut().unwrap().goods[1].sold = boots;
            let mut found = false;
            for again in 20..60 {
                put(&mut w, 0, 32.0, 0.5, -5.0);
                for t in 0..100 {
                    let stick = glam::Vec2::new(if t > again { 1.0 } else { 0.0 }, 0.0);
                    w.step([Input { stick, jump: t != again, ..Default::default() }, Input::default()]);
                }
                found |= state(&w).key.is_none();
            }
            assert_eq!(found, reached, "장화 {boots}");
        }
    }

    #[test]
    fn shop_takes_exactly_the_price() {
        let w = garden(1);
        let mut g = state(&w).clone();
        let at = g.goods[1].pos;
        g.purse = 9;
        assert_eq!((g.buy(at), g.purse), (None, 9));
        g.purse = 12;
        assert_eq!((g.buy(at), g.purse), (Some(Ware::Boots), 2));
        assert_eq!((g.buy(at), g.purse), (None, 2));
        // 동전을 다 모으고 적을 다 쓰러뜨리면 모두 살 수 있다.
        let all = g.coins.len() as u32 + BOUNTY * w.level.enemies.len() as u32;
        assert!(all >= g.goods.iter().map(|g| g.price).sum(), "{all}");
    }

    #[test]
    fn found_and_bought_weapons_are_equipped() {
        let mut w = garden(2);
        w.level.garden.as_mut().unwrap().purse = 6;
        put(&mut w, 1, -8.8, 0.5, -2.2);
        w.step([Input::default(), Input { special: true, ..Default::default() }]);
        assert_eq!((w.heroes[1].weapon, w.heroes[0].weapon), (FAN, 0));
        put(&mut w, 0, 18.6, 5.0, -5.0);
        assert_eq!(w.heroes[0].weapon, GIANT);
        // 무기는 함께 쓰므로 상대가 구한 것으로도 바꿀 수 있다.
        w.step([Input { swap: true, ..Default::default() }, Input::default()]);
        assert_eq!(w.heroes[0].weapon, 0);
        wait(&mut w, 1);
        w.step([Input { swap: true, ..Default::default() }, Input::default()]);
        assert_eq!(w.heroes[0].weapon, FAN);
    }

    #[test]
    fn hopper_does_not_pass_through_walls() {
        for gap in 0..15 {
            let mut w = garden(1);
            w.level.enemies.clear();
            put(&mut w, 0, 19.0 - gap as f32 * 0.1, 0.5, -4.0);
            w.heroes[0].weapon = HOPPER;
            w.players[0].as_mut().unwrap().facing = Vec3::X;
            w.step([Input { attack: true, ..Default::default() }, Input::default()]);
            assert_eq!(w.shots.len(), 1);
            while let Some(shot) = w.shots.first() {
                assert!(shot.pos.x < 20.0, "{gap}");
                wait(&mut w, 1);
            }
        }
    }

    #[test]
    fn late_friend_and_late_shop_still_get_their_scenes() {
        let mut w = World::new(Level::garden());
        w.story = true;
        w.join(0);
        wait(&mut w, 5);
        w.join(1);
        let skip = |w: &mut World| {
            let mut lines = 1;
            while w.talk.as_mut().is_some_and(|t| t.advance()) {
                lines += 1;
            }
            w.talk = None;
            lines
        };
        assert_eq!(skip(&mut w), 8);
        w.level.garden.as_mut().unwrap().key = None;
        put(&mut w, 0, -5.0, 0.5, 0.0);
        for scene in [Scene::Key, Scene::Shop] {
            wait(&mut w, 2);
            assert_eq!(w.talk.as_ref().map(|t| t.scene), Some(scene));
            skip(&mut w);
        }
    }

    #[test]
    fn talking_stops_the_world() {
        let mut w = World::new(Level::garden());
        w.story = true;
        w.join(0);
        wait(&mut w, 5);
        let (tick, hp) = (w.tick, w.heroes[0].hp);
        assert!(w.talk.is_some());
        wait(&mut w, 300);
        assert_eq!((w.tick, w.heroes[0].hp), (tick, hp));
        // 대시로 건너뛴 버튼이 대시가 되지는 않는다.
        let dash = Input { dash: true, ..Default::default() };
        w.step([dash, Input::default()]);
        w.step([dash, Input::default()]);
        assert!(w.talk.is_none() && w.players[0].as_ref().unwrap().dash == 0);
    }
}
