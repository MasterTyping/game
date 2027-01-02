//! 기본 도형을 조립한 모형과 배경.

use glam::{Mat4, Quat, Vec2, Vec3, Vec3Swizzles, Vec4};
use sim::ball::BALL_WARNING;
use sim::boss::{Boss, Hazard, HazardKind, Prop, PropKind, RING_WIDTH};
use sim::castle::{self, Blade, Floor, Place};
use sim::story::{FALL, Scene, Speaker};
use sim::sign::Prize;
use sim::rpg::{ELEMENTS, Element, Event, Skill, Ware};
use sim::level::{Ball as Orb, Block, Bramble, Enemy, Hook, Level, Look, SwitchKind};
use sim::{DASH_TICKS, DT, FLIP_TICKS, Player, RADIUS, State, STOMP_HIT, STOMP_TICKS, World};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::{belfry, clock, crystal, devices, dressing, forms, fx, garden, glass, golem, hall, heart, hub, keep, roof, rooms, shops, spells, steeple, summit, punch, theatre, throne, weather, well, works, worn};
use crate::fx::{Bulk, Style};
use crate::anim::{self, Animator, Cast, FILM, FILM_RISE, RING};
use crate::critters::Critters;
use crate::folk::Folk;
use crate::forms::{Body, Form};
use crate::lang::tr;
use crate::lantern::{self, Lantern};
use crate::links::{self, Links};
use crate::hud::COLORS;
use crate::puppet::{Puppet, Stage, Troupe};
use crate::outside;
use crate::render::{BUBBLE, BURNING, CLOTH, CRYSTAL, ENERGY, FACET, FROZEN, GLOW, GRASS, HERO, Instance, LUCENT, PANE, PILLAR, PLAIN, PRICED, RUNE, SKY, SOLID, Sky, SOFT, SPRITE, STONE, TERRAIN, UNCAST, WHOLE};
use crate::shapes::Shape::{self, *};

pub(crate) const WHITE: u32 = 0xfff8ea;
pub(crate) const DARK: u32 = 0x2b2438;

/// 그림판에서 고른 색(sRGB)을 셰이더가 쓰는 선형 색으로 바꾼다.
pub(crate) fn hex(rgb: u32) -> Vec3 {
    let channel = |shift: u32| ((rgb >> shift & 0xff) as f32 / 255.0).powf(2.2);
    Vec3::new(channel(16), channel(8), channel(0))
}

/// 정점 색이 있는 모형에 곱할 색. 맞은 순간에는 하얗게 날린다.
pub(crate) fn glare(lit: bool) -> Vec3 {
    if lit { Vec3::splat(6.0) } else { Vec3::ONE }
}

/// 한 기준점을 중심으로 부품을 붙인다. 앞은 -Z다.
pub(crate) struct Rig<'a> {
    pub out: &'a mut Vec<Instance>,
    pub at: Vec3,
    pub rot: Quat,
    pub material: u32,
}

impl<'a> Rig<'a> {
    pub fn new(out: &'a mut Vec<Instance>, at: Vec3, rot: Quat) -> Self {
        Self { out, at, rot, material: PLAIN }
    }

    pub fn turned(&mut self, shape: Shape, offset: Vec3, turn: Quat, size: Vec3, color: Vec3) {
        self.out.push(instance(shape, self.at + self.rot * offset, self.rot * turn, size, color.extend(1.0), self.material));
    }

    /// 어두운 벽 앞에서도 읽히게 제 빛을 조금 더한다.
    pub fn lucent(&mut self, shape: Shape, offset: Vec3, turn: Quat, size: Vec3, color: Vec3) {
        self.out.push(Instance { form: LUCENT, ..instance(shape, self.at + self.rot * offset, self.rot * turn, size, color.extend(1.0), PLAIN) });
    }

    pub fn part(&mut self, shape: Shape, offset: [f32; 3], size: [f32; 3], color: u32) {
        self.turned(shape, offset.into(), Quat::IDENTITY, size.into(), hex(color));
    }
}

pub(crate) fn instance(shape: Shape, at: Vec3, rot: Quat, size: Vec3, color: Vec4, material: u32) -> Instance {
    let form = if material == CRYSTAL && matches!(shape, Splinter | GoldSplinter) { FACET } else if material == PLAIN { roof::form(shape).unwrap_or(0) } else { 0 };
    Instance { model: Mat4::from_scale_rotation_translation(size, rot, at), color, material, shape: shape as u32, bones: 0, form }
}

fn facing(dir: Vec3) -> Quat {
    Quat::from_rotation_y((-dir.x).atan2(-dir.z))
}

/// 코스 방향으로 놓인 물체의 회전.
fn heading(level: &Level, at: Vec3) -> Quat {
    facing(level.view(level.progress(at)))
}

/// 스위치와 그것이 움직이는 문, 고리, 상자는 같은 색이다.
pub(crate) fn group_color(group: usize) -> Vec3 {
    // 석류석, 공작석, 자수정, 월장석, 호박, 장미석영, 청금석, 뼈, 이끼, 불씨, 녹청. 색을 가리기 어려운 눈에도 갈리게 이웃한 것은 밝기를 달리한다.
    const COLORS: [u32; 11] = [
        0x921415, 0x3e6e4f, 0x615ebc, 0x7da2df, 0xd49c1c, 0xce6da1, 0x3c43d1, 0xd0bc9f, 0x709d4a, 0xdd3714, 0x33637b,
    ];
    hex(COLORS[group % COLORS.len()])
}

/// 순서 퍼즐의 성물과 그 홈의 빛과 빛깔. 색을 구별하기 어려워도 해와 첨탑과 초승달의 윤곽으로 안다.
fn relic(order: usize) -> (Shape, Shape, Vec3) {
    [(RelicSun, RelicSunGlow, hex(0xc8381c)), (RelicSpire, RelicSpireGlow, hex(0xe0a030)), (RelicMoon, RelicMoonGlow, hex(0x5a8cd8))][order % 3]
}

/// 쇠로 벼린 성물 하나. 맞으면 홈이 끓고 둘레로 불길이 샌다.
fn relics(rig: &mut Rig, order: usize, at: Vec3, lit: bool, time: f32) {
    let (shape, glow, color) = relic(order);
    rig.lucent(shape, at, Quat::IDENTITY, Vec3::splat(1.08), Vec3::ONE);
    devices::inlay(rig, glow, at, Quat::IDENTITY, Vec3::splat(1.08), color, if lit { 1.0 } else { 0.42 + 0.08 * (time * 1.7 + order as f32 * 2.0).sin() });
    let spot = rig.at + rig.rot * at;
    fx::sprite(rig.out, spot, if lit { 4.2 } else { 2.8 }, (color, if lit { 0.75 } else { 0.22 }), (0, 0.0, 0.0));
    if lit {
        // 초승달은 빈 품이 윤곽이므로 불이 등을 따라서만 핥는다.
        let fires: &[(f32, f32, f32)] = if order % 3 == 2 { &[(-0.50, -0.85, 0.75), (-0.88, -0.40, 0.70), (-0.80, 0.15, 0.55)] } else { &[(0.0, -0.55, 1.7)] };
        for (n, &(x, y, size)) in fires.iter().enumerate() {
            fx::flame(rig.out, spot + rig.rot * Vec3::new(x, y, 0.0), size, 0.55, order as u32 * 5 + n as u32);
        }
        devices::motes(rig.out, spot, 0.7, color, time, order as u32 * 17, 7);
    }
}

/// 글자를 가는 상자로 쌓아 세운다. `tall`은 글자의 높이다. 그린 너비를 돌려준다.
pub(crate) fn text(out: &mut Vec<Instance>, text: &str, center: Vec3, across: Vec3, tall: f32, color: u32) -> f32 {
    let text = tr(text);
    // 매 틱 다시 그리므로 한 번 나눈 글자는 기억해 둔다. 값표의 수는 몇십 가지뿐이다.
    thread_local!(static CUT: std::cell::RefCell<std::collections::HashMap<String, (Vec<[f32; 4]>, f32)>> = Default::default());
    let (runs, wide) = CUT.with_borrow_mut(|cut| match cut.get(text) {
        Some(known) => known.clone(),
        None => cut.entry(text.into()).or_insert_with(|| crate::ui::dotted(text)).clone(),
    });
    let dot = tall / crate::ui::DOTS;
    let mut rig = Rig::new(out, center, Quat::from_rotation_arc(Vec3::X, across));
    for [x, y, length, rows] in runs {
        let at = [(x + length / 2.0 - wide / 2.0) * dot, (crate::ui::DOTS / 2.0 - y - rows / 2.0) * dot, 0.0];
        rig.part(Box, at, [length * dot, rows * dot, 0.12], color);
    }
    wide * dot
}

/// 같은 번호면 늘 같은 0~1 사이 값.
pub(crate) fn random(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
    x = (x ^ x >> 15).wrapping_mul(0x2c1b_3c6d);
    x = (x ^ x >> 12).wrapping_mul(0x297a_2d39);
    ((x ^ x >> 15) >> 8) as f32 / (1 << 24) as f32
}

/// 떨어져 있는 방 가운데 `room`에 있는 것만 남긴다. 그러지 않으면 긴 방에서 다음 방이 보인다.
fn only(out: &mut Vec<Instance>, level: &Level, room: Option<usize>) {
    let Some((floor, n)) = level.floor.as_ref().zip(room) else { return };
    let [west, east] = floor.span(n);
    // 긴 홀은 막힌 끝 너머의 벽까지 보인다.
    // 벽을 물려 세운 방은 그만큼 더 본다. 둥근 방의 벽은 바닥의 끝보다 한참 밖에 있고, 방끼리는 42m 떨어져 있다.
    let hall = hall::of(level, room);
    let round = hall.is_some_and(|h| matches!(h.plan, hall::Plan::Round { .. }));
    let far = if round { 30.0 } else if floor.stage.hall && floor.stage.center.is_some_and(|c| floor.room(c) == n) { 20.0 } else { 1.5 + hall.map_or(0.0, |h| h.out[0].max(h.out[1])) };
    out.retain(|i| i.material == SKY || (west - far..east + far).contains(&i.model.w_axis.x));
}

/// 층마다 바뀌는 방 바깥의 날씨.
pub fn sky(level: &Level, room: Option<usize>, calm: bool) -> Sky {
    match level.floor.as_ref().map(|f| f.place) {
        Some(place) if weather::of(place).is_some() && level.floor.as_ref().zip(room).is_none_or(|(f, n)| hall::sky(f, n).is_some()) => Sky::Weather,
        Some(Place::Heart) => if calm { Sky::Hush } else { Sky::Violet },
        Some(Place::Throne) => Sky::Dawn,
        _ => Sky::Evening,
    }
}

/// 이보다 높으면 산울타리가 아니라 풀을 얹은 벽돌벽으로 그린다. 잎으로 덮은 커다란 상자는 허공에 뜬 블록으로 보인다.
const FENCE: f32 = 5.0;

/// 산울타리를 덮는 잎. 상자가 드러나지 않게 겉을 조금 넘치게 싼다. 엉겅퀴밭의 벽은 `maze`가 짓는다.
fn hedge(out: &mut Vec<Instance>, level: &Level, b: &Block) {
    let top = match b.look {
        Look::Hedge => b.center.y + b.half.y,
        Look::Low(top) => top,
        _ => return,
    };
    let floor = level.floor.as_ref();
    if floor.is_some_and(|f| theme(f.place).hedge.0 != TERRAIN || f.place == Place::Garden && garden::maze(b.center.x)) {
        return;
    }
    let side = b.half.x < b.half.z;
    let (long, thick) = if side { (b.half.z, b.half.x) } else { (b.half.x, b.half.z) };
    let tall = top - (b.center.y - b.half.y);
    if tall > FENCE {
        return;
    }
    let turn = b.rot * Quat::from_rotation_y(if side { FRAC_PI_2 } else { 0.0 });
    let mut rig = Rig::new(out, b.center.with_y(top - tall), turn);
    let count = (long / 1.2).round().max(1.0);
    for n in 0..count as u32 {
        let seed = (b.center.x * 7.0 + b.center.z * 13.0) as i32 as u32 ^ n;
        let at = Vec3::new((n as f32 * 2.0 + 1.0 - count) * long / count, 0.0, 0.0);
        let flip = Quat::from_rotation_y(if random(seed) < 0.5 { PI } else { 0.0 });
        let grown = 1.03 + random(seed.wrapping_add(900)) * 0.10;
        rig.turned(HedgeThin, at, flip, Vec3::new((long + 0.06) / count, tall / 2.2 * grown, thick * 2.0 + 0.10), hex([0xffffff, 0xe4e8da, 0xf4f0d8][n as usize % 3]));
    }
    // 끝면도 잎으로 덮는다. 다른 것에 맞닿아 보이지 않는 끝은 뺀다.
    let shut = |end: f32| {
        let p = b.center + turn * Vec3::X * end * (long + 0.2);
        level.blocks.iter().any(|o| matches!(o.look, Look::Floor | Look::Prop | Look::Hedge | Look::Low(_)) && ((o.rot.inverse() * (p - o.center)).abs() - o.half).max_element() < 0.0)
    };
    for end in [-1.0, 1.0].into_iter().filter(|&end| !shut(end)) {
        let at = Vec3::new(end * (long - 0.12), 0.0, 0.0);
        rig.turned(HedgeThin, at, Quat::from_rotation_y(FRAC_PI_2), Vec3::new(thick + 0.04, tall / 2.2 * 1.04, 0.34), Vec3::ONE);
    }
}

/// 움직이지 않는 배경. 레벨이나 `room`이 바뀔 때만 만든다.
pub fn scenery(level: &Level, room: Option<usize>) -> Vec<Instance> {
    let mut out = vec![];
    out.push(instance(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(7000.0), Vec4::ONE, SKY));
    let mut seed = 0;
    let mut next = || {
        seed += 1;
        random(seed)
    };
    for b in level.blocks.iter().filter(|b| matches!(b.look, Look::Floor | Look::Slope)) {
        let mut rig = Rig::new(&mut out, b.center, b.rot);
        let length = b.half.z * 2.0;
        // 달리는 길을 가리지 않게 가장자리에만 심는다.
        rig.material = GRASS;
        let green = level.floor.as_ref().is_none_or(|f| theme(f.place).green && f.keep == Place::Hub);
        for i in 0..if green { (length / 2.5) as u32 } else { 0 } {
            for side in [-1.0, 1.0] {
                let at = [side * (b.half.x - 0.3 - next() * 0.3), b.half.y, -b.half.z + 1.0 + i as f32 * 2.5 + next()];
                let [x, y, z] = at;
                match (next() * 6.0) as u32 {
                    0 | 1 => {
                        for lean in [-0.12, 0.0, 0.12] {
                            rig.part(Cone, [x + lean, y + 0.22, z + lean], [0.14, 0.45 - lean.abs(), 0.14], 0x4f9e3c);
                        }
                    }
                    2 => {
                        let petal = [0xffd84a, 0xff8fb0, 0xf7f4ff][(next() * 3.0) as usize % 3];
                        rig.part(Cylinder, [x, y + 0.2, z], [0.05, 0.4, 0.05], 0x4f9e3c);
                        rig.part(Ball, [x, y + 0.42, z], [0.3, 0.12, 0.3], petal);
                        rig.part(Ball, [x, y + 0.48, z], [0.12, 0.1, 0.12], 0xf2a02c);
                    }
                    3 => {
                        rig.material = STONE;
                        rig.turned(Rock, Vec3::new(x, y + 0.08, z), Quat::IDENTITY, Vec3::new(0.5, 0.35, 0.45), Vec3::ONE);
                        rig.material = GRASS;
                    }
                    _ => {}
                }
            }
        }
    }
    level.blocks.iter().for_each(|b| hedge(&mut out, level, b));
    level.brambles.iter().for_each(|b| bramble(&mut out, level, b));
    if let Some(floor) = &level.floor {
        // 새 방은 크기가 제각각이라 예전 층의 벽 장식이 맞지 않는다.
        if !floor.tall {
            castle(&mut out, floor);
        }
        match floor.place {
            Place::Hub => hub::decor(&mut out, level),
            Place::Garden => garden::decor(&mut out, level),
            Place::Clock => clock::decor(&mut out, level),
            Place::Crystal => crystal::decor(&mut out, level),
            Place::Heart => heart::decor(&mut out, level),
            Place::Throne => throne::decor(&mut out, level),
            Place::Rooms => rooms::decor(&mut out, level),
            Place::Roof => roof::decor(&mut out, level),
            Place::Well => well::decor(&mut out),
            Place::Belfry => belfry::decor(&mut out),
            Place::Glass => glass::decor(&mut out),
            Place::Keep => keep::decor(&mut out, level),
            Place::Steeple => steeple::decor(&mut out, level),
            Place::Summit => summit::decor(&mut out, level),
            Place::Shop => shops::decor(&mut out, floor.keep),
        }
    } else {
        camp(&mut out, level);
    }
    dressing::dress(&mut out, level, room);
    only(&mut out, level, room);
    let hall = hall::of(level, room);
    if let Some((hall, room)) = hall.zip(room) {
        let hidden = hall::hides(level, room, hall);
        // 활주로는 벽 가까이로 나무를 크게 돈다.
        out.retain(|i| !hidden(i) || garden::rail(i));
        hall::build(&mut out, level, room, hall);
    }
    outside::surround(&mut out, level, room, hall);
    out
}

/// 가시덩굴이 엉킨 이랑. 구멍 위에는 심지 않는다.
fn bramble(out: &mut Vec<Instance>, level: &Level, b: &Bramble) {
    const STEP: f32 = 2.2;
    // 엉겅퀴밭은 온 바닥이 가시라 제 모형을 깐다.
    if level.floor.as_ref().is_some_and(|f| f.place == Place::Garden) && garden::maze(b.low.x + 2.0) {
        return;
    }
    let (wide, tall) = (b.high - b.low, b.high.y - b.low.y);
    let (columns, rows) = ((wide.x / STEP).round() as u32, (wide.z / STEP).round() as u32);
    let green = level.floor.as_ref().is_none_or(|f| theme(f.place).green);
    let mut rig = Rig::new(out, b.low, Quat::IDENTITY);
    for n in 0..columns * rows {
        let at = Vec3::new(((n % columns) as f32 + 0.5) * wide.x / columns as f32, 0.0, ((n / columns) as f32 + 0.5) * wide.z / rows as f32);
        if level.ground_below(b.low + at + Vec3::Y * 0.5).is_none_or(|g| g.dist > 1.0) {
            continue;
        }
        let (turn, size) = (Quat::from_rotation_y(random(n + 40) * TAU), 0.8 + random(n + 90) * 0.35);
        // 돌바닥에서는 가시 사이로 판석이 보인다.
        if green {
            rig.turned(Bush, at + Vec3::Y * 0.2, turn, Vec3::new(2.0, 0.8, 2.0) * size, hex([0x64844a, 0x7a607a, 0x5a7a50][n as usize % 3]));
        }
        rig.turned(ThornClump, at, turn, Vec3::new(size, tall / 1.05, size), Vec3::ONE);
    }
}

/// 정원을 둘러싼 성의 장식. 모두 벽에 붙어 있어 부딪힐 일이 없다.
/// 층마다 다른 색과 재질.
pub(crate) struct Theme {
    pub floor: (u32, u32),
    pub wall: (u32, u32),
    pub hedge: (u32, u32),
    /// 벽 위의 성가퀴와 기둥.
    pub trim: u32,
    /// 방마다 차례로 거는 깃발.
    pub cloths: [u32; 5],
    /// 담쟁이와 꽃이 자라는지.
    pub green: bool,
}

pub(crate) fn theme(place: Place) -> &'static Theme {
    match place {
        Place::Hub | Place::Garden | Place::Rooms | Place::Shop => &garden::THEME,
        Place::Clock => &clock::THEME,
        Place::Crystal | Place::Glass => &crystal::THEME,
        Place::Heart => &heart::THEME,
        Place::Throne => &throne::THEME,
        Place::Roof | Place::Well | Place::Belfry | Place::Keep | Place::Steeple | Place::Summit => &roof::THEME,
    }
}

/// 어느 층에나 있는 성벽 장식.
fn castle(out: &mut Vec<Instance>, floor: &Floor) {
    let theme = theme(floor.place);
    let mut rig = Rig { material: STONE, ..Rig::new(out, Vec3::ZERO, Quat::IDENTITY) };
    let top = castle::WALL_HEIGHT;
    for i in 0..((floor.east() - floor.west()) / 3.0) as i32 + 1 {
        rig.turned(Box, Vec3::new(floor.west() + 1.0 + i as f32 * 3.0, top + 0.6, -7.5), Quat::IDENTITY, Vec3::new(1.6, 1.2, 1.2), hex(theme.trim));
    }
    // 방마다 기둥과 담쟁이
    let mut seed = 900;
    let mut next = || {
        seed += 1;
        random(seed)
    };
    for (n, pair) in floor.edges.windows(2).enumerate() {
        let (left, right, cloth) = (pair[0], pair[1], theme.cloths[n % 5]);
        rig.material = PLAIN;
        // 방마다 다른 색의 깃발
        for x in [left + 2.6, right - 2.6] {
            rig.part(Cylinder, [x, 8.9, -6.8], [0.12, 0.12, 0.12], 0x8a5a34);
            rig.part(Box, [x, 7.4, -6.9], [1.3, 2.8, 0.08], cloth);
            rig.part(Box, [x, 7.6, -6.86], [0.5, 0.5, 0.08], WHITE);
            rig.turned(Cone, Vec3::new(x, 5.6, -6.9), Quat::from_rotation_x(PI), Vec3::new(1.3, 0.8, 0.08), hex(cloth));
        }
        // 북쪽 벽 밑의 화단
        for i in 0..if theme.green { (right - left - 3.0) as u32 * 2 } else { 0 } {
            let at = [left + 1.8 + i as f32 * 0.5, 0.18 + next() * 0.12, -6.75 + next() * 0.2];
            let size = 0.45 + next() * 0.3;
            let green = [0x4f9e3c, 0x5fae45, 0x3f8f58][i as usize % 3];
            rig.turned(Bush, at.into(), Quat::from_rotation_y(i as f32), Vec3::new(size, size, size * 0.8), hex(green));
            if next() < 0.45 {
                let petal = [0xff8fb0, 0xf7f4ff, 0xffd84a][(next() * 3.0) as usize % 3];
                rig.turned(Flower, Vec3::new(at[0], at[1] + size * 0.5, at[2] + 0.12), Quat::from_rotation_x(-0.7), Vec3::splat(0.34), hex(petal));
            }
        }
        for x in [left + 1.0, right - 1.0] {
            rig.material = STONE;
            rig.turned(Cylinder, Vec3::new(x, top / 2.0, -6.9), Quat::IDENTITY, Vec3::new(1.1, top, 1.1), hex(theme.trim) * 0.8);
            rig.turned(Box, Vec3::new(x, top - 0.3, -6.8), Quat::IDENTITY, Vec3::new(1.6, 0.6, 1.4), hex(theme.trim) * 0.8);
            rig.material = PLAIN;
            for i in 0..if theme.green { 16 } else { 0 } {
                let at = Vec3::new(x + (next() - 0.5) * 1.6, i as f32 * 0.55 + 0.2, -6.4 + next() * 0.25);
                let size = 0.35 + next() * 0.45;
                rig.turned(Bush, at, Quat::from_rotation_z(i as f32), Vec3::new(size, size, size * 0.6), hex([0x4f9e3c, 0x3f8f58, 0x6bb04a][i % 3]));
            }
        }
    }
    // 울타리 위의 꽃
    for i in 0..if theme.green { (floor.east() - floor.west()) as i32 } else { 0 } {
        let (shape, color) = [(Flower, 0xff8fb0), (Flower, 0xf7f4ff), (Flower, 0xffd84a), (Bush, 0x5fae45), (Bush, 0x4f9e3c)][(next() * 5.0) as usize % 5];
        let at = Vec3::new(floor.west() + 0.5 + i as f32, 0.85, 7.2 + next() * 0.6);
        rig.turned(shape, at, Quat::from_rotation_x(-0.9) * Quat::from_rotation_z(i as f32), Vec3::splat(0.5), hex(color));
    }
}

/// 원소의 무기가 놓인 자리를 알리는 빛기둥.
fn beacon(out: &mut Vec<Instance>, foot: Vec3, time: f32) {
    // 원소가 없는 빛은 금색이다. 갈색 돌벽 앞에서는 원소의 색보다 이쪽이 잘 보인다.
    let mut light = |shape, at: Vec3, size: Vec3, light: f32, material, kind| {
        let form = forms::pack(None, kind, 0, 0.0);
        out.push(Instance { form, ..instance(shape, foot + at, Quat::IDENTITY, size, Vec3::ONE.extend(light), material) });
    };
    light(Box, Vec3::Y * 0.12, Vec3::new(2.4, 0.01, 2.4), 1.0, RUNE, 0);
    for (wide, tall, bright) in [(1.9, 5.5, 0.8), (0.8, 6.5, 1.0)] {
        light(Cylinder, Vec3::Y * tall / 2.0, Vec3::new(wide, tall, wide), bright, PILLAR, 0);
    }
    light(Box, Vec3::Y * 1.3, Vec3::splat(3.0 + 0.3 * (time * 2.5).sin()), 0.8, SPRITE, 0);
    for i in 0..12 {
        let rise = (time * 0.35 + i as f32 * 0.37).fract();
        let turn = Quat::from_rotation_y(i as f32 * 2.4 + time * 0.8);
        let size = 0.35 + 0.12 * (i % 3) as f32;
        light(Box, turn * Vec3::X * 0.85 + Vec3::Y * rise * 3.4, Vec3::splat(size), (rise * PI).sin(), SPRITE, 1);
    }
}

/// 먹힌 과일이 사람에게 빨려 드는 틱과, 다시 열려 다 자라는 틱.
const BITE: f32 = 9.0;
const RIPEN: f32 = 20.0;

/// 작은 것은 딸기, 큰 것은 수박. 먹으면 사람에게 빨려 들고 과육이 튄다.
fn fruits(out: &mut Vec<Instance>, world: &World, time: f32, t: f32) {
    for f in &world.level.fruits {
        let mut at = f.pos + Vec3::Y * (time * 2.2 + f.pos.x).sin() * 0.1;
        // 수박은 사람만 해서 조금 줄인다.
        let mut size = if f.big { 0.75 } else { 1.0 };
        if let Some(left) = f.ripe_at.checked_sub(world.tick).filter(|left| *left > 0) {
            let eaten = (sim::FRUIT_TICKS - left) as f32 + t;
            let (count, chip, flesh) = if f.big { (9, 0.2, 0x4f7a38) } else { (6, 0.12, 0xa02432) };
            fx::rubble(out, f.pos - Vec3::Y * 0.5, eaten, (count, chip), flesh, f.pos.x as i32 as u32);
            if f.big {
                fx::rubble(out, f.pos - Vec3::Y * 0.5, eaten, (count, chip), 0xb83440, f.pos.z as i32 as u32 + 7);
            }
            fx::splash(out, f.pos - Vec3::Y * 0.3, if f.big { 1.5 } else { 0.9 }, (f.pos.x as i32 as u32, eaten / 22.0));
            let eater = world.players.iter().flatten().map(|p| p.prev_pos.lerp(p.pos, t)).min_by(|a, b| a.distance(f.pos).total_cmp(&b.distance(f.pos)));
            let Some(eater) = eater.filter(|_| eaten < BITE) else { continue };
            at = at.lerp(eater, (eaten / BITE).powi(2));
            size *= 1.0 - 0.8 * eaten / BITE;
        } else {
            if f.ripe_at > 0 {
                // 살짝 부풀었다가 제 크기가 된다.
                let p = ((world.tick - f.ripe_at) as f32 + t).min(RIPEN) / RIPEN;
                size *= p * (1.0 + 0.6 * (1.0 - p));
            }
            shadow(out, world, at, size);
            fx::sprite(out, at, 2.2 * size, (hex(0xffc070), 0.3), (0, 0.0, 0.0));
        }
        lucent(out, if f.big { Watermelon } else { Strawberry }, at, Quat::from_rotation_y(time * 1.2), Vec3::splat(size));
    }
}

/// 쏜 것이 무기에서 제 길로 옮겨 가기까지.
const LEAVE_TICKS: f32 = 6.0;

/// 두 사람이 쏜 것. 1P는 검기, 2P는 마법이다. 빛이라서 맨 나중에 그린다.
fn shots(out: &mut Vec<Instance>, world: &World, rings: [Option<(Vec3, f32)>; 2], t: f32) {
    for shot in &world.shots {
        let age = shot.ticks as f32 + t - rings[shot.owner].map_or(0.0, |r| r.1);
        if age < 0.0 {
            continue;
        }
        let (bubble, way) = (shot.bubble, shot.pos - shot.prev_pos);
        let size = bubble.radius * 2.0 * (0.2 + age / LEAVE_TICKS).min(1.0);
        let left = ((bubble.ticks as f32 - shot.ticks as f32 - t) / 12.0).clamp(0.0, 1.0);
        let mut at = shot.prev_pos.lerp(shot.pos, t);
        if let Some((ring, _)) = rings[shot.owner] {
            // 규칙에서는 몸 가운데서 바로 떠난다. 보이는 것은 무기에서 나와 따라잡는다.
            let mouth = ring + way.normalize_or_zero() * size / 2.0;
            at = mouth.lerp(at, (age / LEAVE_TICKS).min(1.0).powi(2));
            if shot.owner == 1 && age < 9.0 {
                fx::rite(out, bubble.element, ring, way, 1.0 / bubble.count as f32, age / 9.0);
            }
        }
        if shot.owner == 0 {
            fx::wave(out, bubble, at, way, world.tick.wrapping_sub(shot.ticks), age, left);
            continue;
        }
        if bubble.element == Some(Element::Earth) {
            boulder(out, at, way, size, age);
        }
        fx::spell(out, bubble, at, way, size, age, left);
    }
}

/// 흙의 마법 속에 든 돌. 나머지는 `fx::spell`이 그린다. 날아가는 쪽이 -Z다.
fn boulder(out: &mut Vec<Instance>, at: Vec3, way: Vec3, size: f32, age: f32) {
    let mut rig = Rig::new(out, at, facing(way));
    let roll = Quat::from_rotation_x(-age * 0.16);
    rig.turned(Rock, Vec3::ZERO, roll, Vec3::new(0.66, 0.6, 0.66) * size, hex(0x5a4a40));
    for i in 0..6 {
        let turn = roll * Quat::from_rotation_z(i as f32 * 2.4) * Quat::from_rotation_x(i as f32 * 1.1);
        // 셋에 하나는 속이 달아오른 조각이다.
        rig.material = if i % 3 == 1 { GLOW } else { PLAIN };
        rig.turned(Rock, turn * Vec3::Y * size * 0.36, turn, Vec3::splat(size * (0.14 + (i % 3) as f32 * 0.05)), hex([0x332822, 0xd8701c, 0x6a5a4c][i % 3]));
    }
}

/// 제 색을 가진 GLB 소품을 그대로 놓는다.
pub(crate) fn prop(out: &mut Vec<Instance>, shape: Shape, at: Vec3, rot: Quat, size: f32) {
    out.push(instance(shape, at, rot, Vec3::splat(size), Vec4::ONE, PLAIN));
}

/// 어두운 벽돌벽 앞에서도 읽히게 제 빛을 조금 내는 소품.
pub(crate) fn lucent(out: &mut Vec<Instance>, shape: Shape, at: Vec3, rot: Quat, size: Vec3) {
    out.push(Instance { form: LUCENT, ..instance(shape, at, rot, size, Vec4::ONE, PLAIN) });
}

/// 연출의 눈이 비켜 갈 배경. 홀로 서서 뒤의 것을 가리는 바람개비와 언덕의 깃발, 다락의 기둥, 너새의 돌단의 다리다.
pub fn clutter(scenery: &[Instance]) -> Vec<Block> {
    let kinds = [(Pinwheel, Vec3::ZERO, Vec3::new(1.0, 1.0, 0.2)), (HillPennon, Vec3::new(1.6, 2.6, 2.25), Vec3::new(0.7, 0.5, 0.15))];
    let block = |i: &Instance| {
        let (_, at, half) = kinds.into_iter().find(|k| k.0 as u32 == i.shape)?;
        let (size, rot, _) = i.model.to_scale_rotation_translation();
        Some(Block { center: i.model.transform_point3(at), half: half * size, rot, look: Look::Prop })
    };
    let posts = scenery.iter().filter(|i| i.shape == LoftFrame as u32).flat_map(|_| roof::loft::clutter());
    let legs = scenery.iter().filter(|i| i.shape == RidgeTable as u32).flat_map(|i| {
        let (size, rot, _) = i.model.to_scale_rotation_translation();
        [[-1.0, -1.0], [-1.0, 1.0], [1.0, -1.0], [1.0, 1.0]].map(|[x, z]| Block { center: i.model.transform_point3(Vec3::new(x * 1.45, -1.9, z * 1.45)), half: Vec3::new(0.3, 1.6, 0.3) * size, rot, look: Look::Prop })
    });
    scenery.iter().filter_map(block).chain(posts).chain(legs).collect()
}

/// 돌문틀과 두 문짝. `angle`만큼 앞으로 열린다. 문틀의 원점은 바닥에서 1.95 위다.
fn gateway(out: &mut Vec<Instance>, foot: Vec3, turn: Quat, angle: f32) -> Vec3 {
    let at = foot + Vec3::Y * 1.95;
    let mut rig = Rig::new(out, at, turn);
    // 문틀은 모형부터 잿빛이다. 붉은 널만 잿빛 성에서 장난감처럼 떠 보이지 않게 식힌다.
    rig.turned(Portal, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    for side in [-1.0, 1.0] {
        rig.turned(DoorLeaf, Vec3::new(side * 1.2, 0.0, 0.10), Quat::from_rotation_y(side * angle), Vec3::new(-side, 1.0, 1.0), Vec3::new(0.50, 0.58, 0.72));
    }
    at
}

/// 잠긴 문. 빗장과 사슬을 걸고 문의 색으로 봉인한다. 문틀의 글자는 식어 있고 빛이 새지 않아 멀리서도 열린 문과 다르다.
fn sealed(out: &mut Vec<Instance>, foot: Vec3, turn: Quat, color: Vec3) {
    let at = gateway(out, foot, turn, 0.0);
    prop(out, DoorSeal, at, turn, 1.0);
    let mut rig = Rig::new(out, at, turn);
    rig.material = GLOW;
    rig.turned(Runes, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, color * 0.30);
    rig.material = CRYSTAL;
    rig.turned(Gem, Vec3::Z * 0.18, Quat::IDENTITY, Vec3::ONE, color);
}

/// 지날 수 있는 문. 조금 열려 빛이 새고, 사람이 다가오면 활짝 열린다.
fn doorway(out: &mut Vec<Instance>, world: &World, foot: Vec3, turn: Quat, color: Vec3, time: f32, t: f32) {
    let far = world.players.iter().flatten().map(|p| p.prev_pos.lerp(p.pos, t).distance(foot + Vec3::Y * RADIUS)).fold(f32::INFINITY, f32::min);
    let open = 1.0 - sim::camera::smooth(((far - 2.6) / 3.4).clamp(0.0, 1.0));
    let at = gateway(out, foot, turn, 0.72 + 0.94 * open);
    out.push(instance(Runes, at, turn, Vec3::ONE, (color * 1.9).extend(1.0), GLOW));
    fx::hall(out, at + turn * Vec3::Z * -0.10, turn, color);
    // 문턱을 넘어 바닥에 번지는 빛과, 그 빛에 떠도는 먼지.
    let front = turn * Vec3::Z;
    fx::sprite(out, foot + front * 0.5 + Vec3::Y * 1.5, 4.6 + 1.0 * open, (color, 0.62 + 0.10 * open), (0, 0.0, 0.0));
    for i in 0..5 {
        let life = (time * 0.16 + i as f32 / 5.0).fract();
        let side = (i as f32 * 2.4 + time * 0.4).sin() * (0.25 + 0.6 * open);
        let spot = foot + turn * Vec3::new(side, 0.5 + (i * 7 % 5) as f32 * 0.42 + life * 0.3, 0.2 + life * 1.5);
        fx::sprite(out, spot, 0.13, (color, (life * PI).sin() * 0.8), (1, 0.0, 0.0));
    }
}

/// 방과 방을 잇는 문. 스위치로 여는 문은 스위치와 같은 색이다.
fn passages(out: &mut Vec<Instance>, world: &World, floor: &Floor, time: f32, t: f32) {
    // 바위 문 사이는 저절로 건너므로 빛나는 문을 세우지 않는다.
    if matches!(floor.place, Place::Roof | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit) {
        return;
    }
    for door in &floor.passages {
        let color = door.group.map_or(hex(0x7fe9f5), group_color);
        for (at, way) in door.ends {
            let (foot, turn) = (at - way * 0.8, facing(-way));
            if world.passable(door) {
                doorway(out, world, foot, turn, color, time, t);
            } else {
                sealed(out, foot, turn, color);
            }
        }
    }
}

/// 가까운 바람 그물에 떠도는 나뭇잎. 자리마다 작은 소용돌이가 돈다.
fn nets(out: &mut Vec<Instance>, world: &World, floor: &Floor, time: f32) {
    if floor.place == Place::Roof {
        return worn::leaves(out, world, floor, time);
    }
    // 첨탑의 단마다 친 그물은 곁탑의 마루 위까지 덮고 있어, 그리면 싸우는 자리에 잎이 떠다닌다.
    if floor.place == Place::Steeple {
        return;
    }
    const STEP: f32 = 3.5;
    // 극장의 허공에는 물길의 잎만 날린다.
    for net in floor.nets.iter().filter(|n| n.group.is_none_or(|g| world.level.group_on(g, world.tick)) && !theatre::holds(floor, n)) {
        let wide = net.high - net.low;
        let count = (wide / STEP).ceil().max(Vec2::ONE);
        for n in 0..(count.x * count.y) as u32 {
            let cell = (Vec2::new((n % count.x as u32) as f32, (n / count.x as u32) as f32) + 0.5) * wide / count;
            let middle = Vec3::new(net.low.x + cell.x, net.top, net.low.y + cell.y);
            // 사람 곁에서만 보인다. 카메라 앞까지 채우면 잎이 화면을 가리고, 여러 높이에 그물을 친 곳에서는 저를 받을 것만 보인다.
            let nearer = |o: &sim::castle::Net, at: Vec3| o.group == net.group && net.top < o.top && o.top <= at.y && at.xz().cmpge(o.low).all() && at.xz().cmple(o.high).all();
            let under = |p: &&sim::Player| (0.0..15.0).contains(&(p.pos.y - net.top)) && !floor.nets.iter().any(|o| nearer(o, p.pos));
            let far = world.players.iter().flatten().filter(under).map(|p| (p.pos - middle).with_y(0.0).length()).fold(f32::INFINITY, f32::min);
            let near = ((14.0 - far) / 6.0).min(1.0);
            if near <= 0.0 {
                continue;
            }
            let mut rig = Rig::new(out, middle, Quat::IDENTITY);
            for i in 0..1 + n % 2 {
                let (a, b) = (random(n * 7 + i + 3000), random(n * 7 + i + 5000));
                let turn = Quat::from_rotation_y(a * TAU - time * (1.2 + b));
                let at = turn * Vec3::X * STEP * (0.1 + 0.5 * (i as f32 + b) / 4.0) + Vec3::Y * (time * 1.7 + a * TAU).sin() * 0.12;
                let lean = turn * Quat::from_rotation_x((time * 2.3 + b * TAU).sin() * 0.5) * Quat::from_rotation_z(a * 5.0 + time * 0.9);
                rig.turned(WindLeaf, at, lean, Vec3::splat((0.55 + b * 0.2) * near), hex([0x6e7458, 0x7c6650, 0x84785a][(n + i) as usize % 3]));
                if i < 1 {
                    // 잎이 도는 쪽으로 옅은 바람결을 끌어 어디에 바람이 있는지 보인다.
                    fx::trail(rig.out, rig.at + at, turn * Vec3::Z, (0.09, 2.6), (hex(0xcfe6ea), 0.14 * near), n + i);
                }
            }
        }
    }
}

/// 톱니의 몸. 맞는 폭만큼 두껍되 늘이면 드럼통이 되므로, 벼린 날 여럿이 검은 톱니를 문다.
fn saw(out: &mut Vec<Instance>, at: Vec3, turn: Quat, radius: f32) {
    let mut rig = Rig::new(out, at, turn);
    rig.turned(CogFine, Vec3::ZERO, Quat::IDENTITY, Vec3::new(0.8, 0.8, 0.5) * radius, hex(0x5a5148));
    // 큰 날은 사이가 벌어져 보이므로 하나를 더 끼운다.
    for side in if radius < 2.0 { [-1.0, 1.0].as_slice() } else { &[-1.0, 0.0, 1.0] } {
        rig.turned(SawIron, Vec3::Z * side * 0.7 * radius, Quat::from_rotation_z(side * 0.2), Vec3::splat(radius), Vec3::ONE);
    }
}

/// 톱니가 오가는 홈과, 돌아서는 두 끝. 바닥을 구르면 바닥에, 공중을 지나면 지나는 자리에 그린다. `at`은 지금 톱니가 있는 자리다.
fn rail(out: &mut Vec<Instance>, world: &World, blade: &Blade, (now, way): (Vec3, Vec3), t: f32) {
    let long = blade.from.distance(blade.to);
    let middle = blade.from.midpoint(blade.to);
    let under = |b: &&Block| {
        let (gap, top) = ((b.rot.inverse() * (middle - b.center)).abs(), b.center.y + b.half.y);
        matches!(b.look, Look::Floor | Look::Prop) && gap.x < b.half.x && gap.z < b.half.z && (0.0..blade.radius + 0.3).contains(&(middle.y - top))
    };
    let floor = world.level.blocks.iter().filter(under).map(|b| b.center.y + b.half.y).reduce(f32::max);
    let drop = floor.map_or(0.0, |y| middle.y - y - 0.03);
    let turn = Quat::from_rotation_arc(Vec3::X, way);
    if floor.is_some() {
        // 맞는 폭 그대로 그을린 바닥에 붉은 띠를 두른다.
        let lane = Vec3::new(long + blade.radius * 2.0, 0.02, blade.radius * 2.0);
        out.push(instance(Box, middle - Vec3::Y * drop, turn, lane, hex(0x4a0f0a).extend(0.5), GLOW));
        let mut rig = Rig::new(out, middle - Vec3::Y * (drop + 0.01), turn);
        for face in [0.0, PI] {
            let side = Quat::from_rotation_y(face);
            for (at, size) in devices::cells([lane.x, 1.0], [2.0, 1.0]) {
                // 식은 자국이었다가 톱니가 다가오면 달아오른다.
                let near = 1.0 - ((rig.at + turn * side * at - now).with_y(0.0).length() / (blade.radius * 2.0 + 2.0)).min(1.0);
                rig.lucent(RailLane, side * at, side, size.with_z(blade.radius), Vec3::splat(0.4 + 0.6 * near));
            }
        }
        // 바닥을 긁는 바깥 날의 옆에서 번갈아 불꽃이 튄다. 튄 자리에 남아 톱니의 몸에 가리지 않고, 멈춘 톱니에서는 튀지 않는다.
        for (n, face) in [-1.0, 1.0].into_iter().enumerate() {
            let beat = world.tick + n as u32 * 12;
            let born = world.tick.saturating_sub(beat % 24);
            let spot = blade.at(born);
            if spot.distance(blade.at(born.saturating_sub(1))) > 0.01 {
                let foot = spot - Vec3::Y * drop + turn * Vec3::Z * face * (blade.radius + 0.1);
                fx::sparks(out, foot, (beat % 24) as f32 + t, ((6.0 * blade.radius) as u32, 5.0 * blade.radius.sqrt()), beat / 24 * 2 + n as u32);
                // 불티는 멀리서 가늘어 묻히므로 달아오른 빛을 함께 남긴다.
                let left = 1.0 - ((beat % 24) as f32 + t) / 25.0;
                fx::sprite(out, foot + Vec3::Y * 0.25 * blade.radius, 1.3 * blade.radius, (hex(0xff7a1e), left), (0, 0.0, 0.0));
            }
        }
    }
    // 바닥에는 쇠 홈을, 허공에는 쇠막대를 이어 놓는다.
    let (shape, step) = if floor.is_some() { (RailTrack, 2.0) } else { (RailRod, 1.0) };
    let count = (long / step).round().max(1.0);
    for i in 0..count as u32 {
        let at = blade.from + way * long * (i as f32 + 0.5) / count - Vec3::Y * drop;
        out.push(instance(shape, at, turn, Vec3::new(long / count / step, 1.0, 1.0), Vec4::ONE, PLAIN));
    }
    let mut rig = Rig::new(out, Vec3::NEG_Y * drop, Quat::IDENTITY);
    for end in [blade.from, blade.to] {
        // 붉은 칠을 식은 쇠빛으로 눌러 누르는 단추로 보이지 않게 한다.
        rig.turned(RailStop, end, Quat::IDENTITY, Vec3::ONE, Vec3::new(0.16, 0.6, 0.75));
    }
}

/// 움직이는 문의 둘레에서 이는 먼지와 빛. 규칙이 멈춘 동안에도 문이 열린 정도만 보고 그린다.
fn gate_dust(out: &mut Vec<Instance>, world: &World) {
    for g in world.level.gates.iter().filter(|g| g.t > 0.0 && g.t < 1.0) {
        let half = world.level.blocks[g.block].half;
        if world.place() == Place::Roof {
            if g.group == sim::roof::NEAR {
                worn::gate_dust(out, g, half);
            }
            continue;
        }
        let color = group_color(g.group) * 0.8;
        // 떼어 놓는 순간부터 먼지가 인다. 멎는 순간의 것은 `links`가 그린다.
        let burst = 1.0 - (g.t * 2.0 - 1.0).powi(6);
        // 문이 있던 자리의 테두리가 같은 색으로 빛난다. 넓은 바닥에는 두르지 않는다.
        if half.x < 1.0 {
            fx::seam(out, g.spot(), half, color, burst);
        }
        for i in 0..28 {
            let seed = g.block as u32 * 61 + i;
            let life = (g.t * 2.0 + random(seed)).fract();
            let spot = Vec3::new((random(seed + 100) - 0.5) * 2.0, -1.0, (random(seed + 200) - 0.5) * 2.0);
            let away = Vec3::new(spot.x.signum() * (0.4 + life * 1.8), life * (0.6 + random(seed + 300) * 1.6), spot.z * life);
            let size = (0.9 + 1.1 * random(seed + 400)) * burst.sqrt();
            fx::puff(out, g.spot() + spot * half + away, size, hex([0xe6d8bd, 0xcdbb99][i as usize % 2]), (seed, life));
        }
    }
}

/// 움직이는 톱니와 보스가 만든 위험한 것.
fn dangers(out: &mut Vec<Instance>, bones: &mut Vec<Mat4>, (troupe, puppet): (&Troupe, &Puppet), world: &World, floor: &Floor, t: f32, time: f32) {
    rooms::drops(out, &floor.drops, world.tick, t, time);
    crystal::whale::scene(out, world, time, t);
    // 새 3층의 움직이는 돌은 `glass::rose`가 그린다.
    for m in floor.movers.iter().filter(|m| floor.place != Place::Glass && (floor.place.remade() || m.group.is_some_and(|g| world.level.group_on(g, world.tick)))) {
        let b = &world.level.blocks[m.block];
        if floor.place.remade() {
            worn::bucket(out, VilBucket, b);
        } else {
            rooms::bucket(out, b.center, b.half);
        }
    }
    for blade in &floor.blades {
        let at = blade.at(world.tick.saturating_sub(1)).lerp(blade.at(world.tick), t);
        if let Some(lamp) = blade.lamp {
            if lamp.lit {
                rooms::lantern(out, blade, at);
            }
            continue;
        }
        // 톱니의 옆면이 가는 쪽을 따르고 그쪽으로 굴러, 어디로 오는지 보인다.
        let way = (blade.to - blade.from).normalize_or(Vec3::X);
        let turn = Quat::from_rotation_y(if way.z.abs() > way.x.abs() { -way.z.signum() * FRAC_PI_2 } else { 0.0 });
        let ahead = if way.x < 0.0 { -1.0 } else { 1.0 };
        let roll = Quat::from_rotation_z(-(at - blade.from).dot(way) * ahead / blade.radius);
        saw(out, at, turn * roll, blade.radius);
        rail(out, world, blade, (at, way), t);
    }
    let look = match (floor.place, floor.boss.as_ref().map_or(0, |b| b.form())) {
        // 아리는 지금 든 물건의 주인이 쓰던 것을 던진다.
        (Place::Garden, _) | (Place::Throne | Place::Steeple, 0) => Danger::Leaf,
        // 당목은 판의 홈에 고인 쇳물을 튀긴다.
        (Place::Clock | Place::Belfry, _) | (Place::Heart | Place::Throne | Place::Steeple, 1) => Danger::Cog,
        (Place::Crystal, _) | (Place::Throne | Place::Steeple, 2) => Danger::Shard,
        (Place::Throne, _) => Danger::Note,
        (Place::Heart, 2..) => Danger::Tear,
        _ => Danger::Wind,
    };
    // 두건이 벗겨진 꼬마 구름이 뿌리는 것은 눈물이다.
    let color = match look {
        Danger::Tear => 0x4596b4,
        Danger::Wind => HEX,
        Danger::Leaf => theme(Place::Garden).cloths[1],
        // 불에 달군 쇠의 빛깔이다.
        Danger::Cog => 0xb8380c,
        // 골렘의 핵과 같은 금빛이다.
        Danger::Shard => golem::GOLD,
        _ => theme(floor.place).cloths[1],
    };
    let [west, east] = floor.span(floor.visited.len() - 1);
    let middle = (west + east) / 2.0;
    // 물에 잠긴 무도회장에서는 연잎 위가 바닥이다.
    let ground = floor.boss.as_ref().filter(|b| b.kind == Place::Crystal).map_or(floor.stage.ground(), sim::crystal::ballroom::ground);
    // 진 뒤에도 할 말이 남아 있으면 서 있다. 원소 도둑과 너새와 당목은 그 자리에 남고, 아리는 출구까지 함께 있다가 엔딩의 자리로 간다.
    let staying = matches!(floor.place, Place::Heart | Place::Roof | Place::Belfry | Place::Keep | Place::Steeple | Place::Summit) || floor.place == Place::Throne && world.finished.is_none() || world.falling().is_some() || world.talk.as_ref().is_some_and(|t| matches!(t.scene, Scene::Won(_)));
    let standing = floor.boss.as_ref().filter(|b| (b.hp > 0.0 || staying) && (floor.place != Place::Roof || sim::garden::nest::here(world)) && (floor.place != Place::Belfry || world.room() == Some(sim::belfry::DIAL)) && (floor.place != Place::Keep || world.room() == Some(sim::keep::FOOT)) && (floor.place != Place::Steeple || world.room() == Some(sim::steeple::STAGE)) && !glass::ours(world));
    // 빛은 깊이를 남기지 않는다. 보스의 표시와 먹구름, 바닥을 훑는 것, 날아오는 것의 차례로 그려야 맞는 것이 덮이지 않는다.
    if let Some(boss) = standing {
        let at = boss.prev_pos.lerp(boss.pos, t);
        match boss.kind {
            Place::Garden if boss.hp > 0.0 => garden::omen(out, boss, at),
            Place::Clock => clock::omen(out, boss, &floor.stage, at),
            Place::Crystal => crystal::omen(out, boss, at, time),
            Place::Heart => heart::omen(out, boss, &floor.stage, at, time),
            Place::Keep => crate::greng::omen(out, boss, floor, at, time),
            Place::Throne => throne::omen(out, boss, &floor.stage, at, time),
            Place::Steeple => crate::byeotnwi::omen(out, boss, floor, at, puppet.fist(troupe, boss, t).unwrap_or(at)),
            Place::Belfry => crate::dangmok::omen(out, boss, &floor.stage, at),
            _ => {}
        }
    }
    let low = |h: &&Hazard| matches!(h.kind, HazardKind::Ring | HazardKind::Wave);
    for h in floor.hazards.iter().filter(low).chain(floor.hazards.iter().filter(|h| !low(h))) {
        let at = h.prev_pos.lerp(h.pos, t);
        // 석공이 다루는 돌과 쇠못과 먹줄.
        if floor.place == Place::Keep && crate::greng::hazard(out, h, at, (floor, time, t)) {
            continue;
        }
        if floor.place == Place::Steeple && crate::byeotnwi::hazard(out, h, at, (floor, time, t)) {
            continue;
        }
        // 노래의 음표는 어느 모습에서나 음표이고, 오는 줄마다 빛깔이 다르다.
        let song = floor.place == Place::Throne && h.kind == HazardKind::Orb && h.wait > 0;
        let look = if song { Danger::Note } else { look };
        let lane = h.wait.clamp(1, 7) as usize - 1;
        let color = if look == Danger::Note && h.kind == HazardKind::Orb { throne::RAINBOW[lane] } else { color };
        let ray = match (floor.place, look) {
            // 도둑의 줄에는 번개가 친다.
            (Place::Heart, _) => (Bulk::Bolt, Style::Tint(hex(0xb98cff))),
            // 도는 시곗바늘만 불이고, 거울이 되쏘는 것은 갈라진 빛이다.
            (Place::Throne, _) if h.turn == 0.0 => (Bulk::Beam, Style::Rainbow),
            _ => (Bulk::Beam, look.style(color)),
        };
        if floor.place == Place::Roof && h.kind == HazardKind::Rock {
            // 너새의 기와는 손에서 떠나는 것이 보이므로 붉은 자락 없이 자리만 알린다.
            fx::mark(out, at, h.size * 2.4, (h.ticks as f32 / h.life as f32).min(1.0));
        } else if floor.place != Place::Belfry || h.kind != HazardKind::Beam {
            fx::hazard(out, h, at, hex(color), ray, ground);
        }
        if h.kind == HazardKind::Ring {
            // 고리가 처음 퍼진 자리. 보스가 땅을 구른 곳이다.
            let form = floor.boss.as_ref().map_or(0, |b| b.form());
            fx::crash(out, at, 0.9, (floor.place, form), h.ticks as f32 + t, (at.x * 7.0 + at.z * 13.0) as i32 as u32);
        }
        match h.kind {
            HazardKind::Orb if floor.place == Place::Roof => {
                // 보스의 가운데가 아니라 던진 손에서 떠난다.
                let hand = floor.boss.as_ref().filter(|b| b.act == sim::garden::act::ACE).and_then(|b| puppet.hand(troupe, b, t));
                let at = hand.map_or(at, |hand| hand.lerp(at, ((h.ticks as f32 + t) / 14.0).min(1.0)));
                garden::nest::slate(out, at, h.vel, (h.vel.x * 5.0 + h.vel.z * 7.0) as i32 as u32 % 997, time);
            }
            HazardKind::Orb if floor.place == Place::Belfry => {
                // 튄 쇳똥. 톱니가 아니라 굳다 만 덩이가 불을 끈다.
                out.push(instance(Rock, at, Quat::from_rotation_y(time * 5.0) * Quat::from_rotation_x(time * 7.0), Vec3::splat(h.size * 1.5), Vec3::new(3.4, 0.9, 0.25).extend(1.0), PLAIN));
                fx::missile(out, Style::Of(Element::Fire), at, h.vel, h.size * 0.95, ((h.vel.x * 5.0 + h.vel.z * 7.0) as i32 as u32, 0.6));
            }
            HazardKind::Beam if floor.place == Place::Belfry => {
                let fist = floor.boss.as_ref().and_then(|b| puppet.fist(troupe, b, t)).unwrap_or(at);
                crate::dangmok::rope(out, h, at, fist);
            }
            HazardKind::Orb => orb(out, h, at, look, color, time),
            HazardKind::Ring => wave(out, h, at, look, color, &floor.stage),
            // 빛줄기는 `fx::hazard`가 그린다.
            HazardKind::Beam if h.way.y > 0.0 => crystal::spear(out, h, at),
            HazardKind::Beam if look == Danger::Shard => crystal::ray(out, h, at, time),
            HazardKind::Beam => {}
            HazardKind::Wave => swell(out, h, at, look, color),
            HazardKind::Flame if h.way != Vec3::ZERO => belfry::dial::sector(out, h, &floor.stage),
            HazardKind::Flame => heart::isles::flame(out, h),
            HazardKind::Twister => garden::twister(out, h, at, time),
            HazardKind::Rock => {
                let high = Vec3::Y * h.height();
                // 물건으로 남을 것은 떨어질 때부터 그 모습이라 쓸모 있는 것을 가려낼 수 있다.
                match h.seed() {
                    Some(seed) => {
                        let first = out.len();
                        if floor.place != Place::Belfry || !belfry::dial::prop(out, &seed, seed.pos + high, time, false) {
                            made(out, &seed, seed.pos + high, time, middle);
                        }
                        if let Some(hand) = puppet.threw(h.ticks) {
                            garden::nest::thrown(&mut out[first..], hand, (h, seed.pos + high), t);
                        }
                    }
                    None => debris(out, h, at + high, look, color, time),
                }
            }
        }
    }
    for prop in &floor.props {
        let at = prop.prev_pos.lerp(prop.pos, t);
        shadow(out, world, at, prop.size * 1.6);
        if prop.kind == PropKind::Double {
            golem::double(&mut Stage { out, bones }, troupe, floor.boss.as_ref(), prop, at, time);
        } else if sim::garden::nest::net(prop) && let Some(boss) = &floor.boss {
            let hand = puppet.hand(troupe, boss, t).unwrap_or(boss.pos);
            garden::nest::bundle(out, prop, at, (boss, hand), &floor.stage, t);
        } else if floor.place == Place::Keep {
            crate::greng::prop(out, prop, at, floor, time);
        } else if floor.place == Place::Steeple {
            crate::byeotnwi::prop(out, prop, at, floor, time);
        } else if floor.place != Place::Belfry || !belfry::dial::prop(out, prop, at, time, floor.boss.as_ref().is_some_and(|b| b.dazed > 0)) {
            made(out, prop, at, time, middle);
        }
    }
    if let Some(boss) = standing {
        let at = boss.prev_pos.lerp(boss.pos, t);
        // 속임수에서는 그림자의 크기로 진짜가 드러나지 않게 가짜(크기 1.2)와 같게 그리고, 사라진 도둑은 그림자도 없다.
        let wide = match (boss.kind, boss.act) {
            (Place::Crystal, sim::crystal::act::TRICK) => 1.2,
            (Place::Heart, sim::heart::act::BLINK) if (16..sim::heart::act::SWAP).contains(&(boss.ticks % sim::heart::act::FLIT)) && boss.dazed == 0 => 0.0,
            (Place::Throne, sim::throne::act::CLOAK) if (16..sim::throne::act::SWAP).contains(&(boss.ticks % sim::throne::act::FLIT)) && boss.dazed == 0 => 0.0,
            _ => boss.radius,
        };
        if wide > 0.0 {
            shadow(out, world, at, wide * 1.6);
        }
        if let Some(n) = world.falling() {
            // 마지막 한 방에 한 번 하얗게 번쩍이고, 무너지는 동안 부들부들 떤다.
            let shake = Vec3::new((n as f32 * 2.3).sin(), 0.0, (n as f32 * 1.7).cos()) * 0.09 * (1.0 - n as f32 / FALL as f32);
            let at = boss.pos + shake;
            puppet.draw(troupe, &mut Stage { out, bones }, &Boss { flash: if n < 3 { 24 } else { 0 }, pos: at, prev_pos: at, ..boss.clone() }, t, time);
        } else {
            let first = out.len();
            puppet.draw(troupe, &mut Stage { out, bones }, boss, t, time);
            // 불 셋을 말한 뒤에는 가슴의 수정도 두 허리등과 함께 가물거린다.
            if floor.place == Place::Glass && world.lamp() < 1.0 {
                out[first..].iter_mut().filter(|i| i.material == CRYSTAL).for_each(|i| i.color *= Vec3::splat(world.lamp()).extend(1.0));
            }
        }
        if boss.guard && boss.hp > 0.0 && !matches!(floor.place, Place::Keep | Place::Steeple) {
            // 지키는 동안 도는 두 겹의 고리
            // 당목이 조인 것은 청동판이라 놋쇠빛이다.
            let color = hex(if floor.place == Place::Belfry { 0xd8903a } else { 0xcdb8ff });
            for (n, tilt) in [0.35_f32, -0.35].into_iter().enumerate() {
                let wide = boss.radius * 3.2;
                fx::bulk(out, (Bulk::Swirl, Style::Tint(color)), at, Quat::from_rotation_x(tilt), Vec3::new(wide, wide * 0.8, wide), 1.0, (n as u32 * 90, 0.0));
            }
            // 켜진 장치에서 보스에게 흐르는 빛. 무엇을 멈춰야 하는지 보인다.
            for p in floor.props.iter().filter(|p| p.kind.guards() && p.down == 0) {
                let from = p.pos + Vec3::Y * 0.4;
                let way = at - from;
                fx::beam(out, from, at, 0.07, Style::Tint(hex(0xcdb8ff)), 0.9);
                for i in 0..5 {
                    let along = (time * 0.7 + i as f32 / 5.0).fract();
                    fx::sprite(out, from + way * along, 0.9, (hex(0xf1eaff), 1.0), (1, 0.0, 0.0));
                }
            }
        }
        if boss.dazed > 0 && boss.open() && boss.hp > 0.0 {
            for n in 0..4 {
                let (s, c) = (time * 4.0 + n as f32 * FRAC_PI_2).sin_cos();
                let star = at + Vec3::new(c * boss.radius * 0.8, boss.radius + 0.7, s * boss.radius * 0.8);
                fx::sprite(out, star, 0.95, (hex(0xffe27a), 1.0), (1, 0.0, 0.0));
            }
        }
    }
}

/// 층마다 다른 위험한 것의 생김새. 맞는 크기는 같다.
#[derive(Clone, Copy, PartialEq)]
pub enum Danger {
    Leaf,
    Cog,
    Shard,
    Wind,
    Tear,
    Note,
}

/// 원소 방랑자가 던지는 저주의 빛깔.
pub const HEX: u32 = 0xc4203c;

/// 물결을 담는 상자의 높이. 마루는 이보다 조금 낮다.
const SURGE: f32 = 1.4;

impl Danger {
    fn style(self, color: u32) -> Style {
        match self {
            Danger::Cog => Style::Of(Element::Fire),
            Danger::Tear => Style::Of(Element::Water),
            Danger::Note => Style::Rainbow,
            _ => Style::Tint(hex(color)),
        }
    }
}

/// 보스가 만든 물건 하나. `middle`은 무대 가운데의 x다.
fn made(out: &mut Vec<Instance>, prop: &Prop, at: Vec3, time: f32, middle: f32) {
    match prop.kind {
        PropKind::Bale | PropKind::Pinwheel => garden::prop(out, prop, at, time),
        PropKind::Bomb | PropKind::Plate | PropKind::Gear => clock::prop(out, prop, at, time, middle),
        PropKind::Pillar | PropKind::Mirror | PropKind::Double | PropKind::Bud => crystal::prop(out, prop, at, time, middle),
        PropKind::Orbit(element) => heart::prop(out, prop, element, at, time),
    }
}

/// 날아오는 것. 어느 층에서나 빛나는 알맹이가 맞는 자리다.
fn orb(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, look: Danger, color: u32, time: f32) {
    let mut rig = Rig { material: ENERGY, ..Rig::new(out, at, facing(h.vel)) };
    let wide = h.size * 2.0;
    let spin = Quat::from_rotation_z(time * 9.0);
    // 나란히 나는 것끼리 무늬가 겹치지 않게 한다. 나는 동안 바뀌면 무늬가 튄다.
    let seed = (if h.turn == 0.0 { h.vel.x * 5.0 + h.vel.z * 7.0 } else { h.turn * 40.0 }) as i32 as u32;
    match look {
        Danger::Leaf => {
            // 어느 쪽으로 날아도 날개가 화면을 본다.
            rig.rot = Quat::IDENTITY;
            rig.material = PLAIN;
            rig.turned(Pinwheel, Vec3::ZERO, spin, Vec3::splat(wide * 0.62), Vec3::ONE);
            fx::missile(rig.out, Style::Tint(hex(color)), at, h.vel, h.size, (seed, 1.0));
        }
        Danger::Cog => {
            // 벌겋게 달군 톱니가 불을 끌고 온다.
            rig.rot = Quat::from_rotation_x(-0.5);
            rig.turned(Gear, Vec3::ZERO, spin, Vec3::new(h.size, h.size, 0.9), hex(color));
            fx::missile(rig.out, Style::Of(Element::Fire), at, h.vel, h.size * 0.95, (seed, 0.8));
        }
        Danger::Shard => {
            // 금빛을 머금은 핵 둘레로 푸른 조각이 사방으로 돋아 구른다.
            rig.material = CRYSTAL;
            let roll = spin * Quat::from_rotation_x(time * 5.0);
            rig.turned(GoldSplinter, Vec3::ZERO, roll, Vec3::new(wide * 0.5, wide * 0.9, wide * 0.5), Vec3::ONE);
            for i in 0..6 {
                let turn = roll * Quat::from_rotation_y(i as f32 * 2.4) * Quat::from_rotation_z(0.5 + i as f32 * 0.42);
                rig.turned(Splinter, turn * Vec3::Y * wide * 0.36, turn, Vec3::new(0.34, 0.8, 0.34) * wide * (0.8 + random(i) * 0.35), Vec3::ONE);
            }
        }
        Danger::Wind => {
            fx::missile(rig.out, Style::Tint(hex(color)), at, h.vel, h.size * 1.05, (seed, 0.0));
            // 공기에 말려들어 함께 도는 부스러기. 뒤로 갈수록 넓게 흩어진다.
            rig.material = PLAIN;
            for i in 0..7 {
                let luck = |n: u32| random(seed.wrapping_mul(13).wrapping_add(i * 5 + n));
                let back = (time * 1.6 + luck(0)).fract();
                let turn = Quat::from_rotation_z(-time * 11.0 + luck(1) * TAU + back * 3.0);
                let spot = turn * Vec3::X * h.size * (0.75 + 0.45 * back) + Vec3::Z * h.size * (back * 3.4 - 0.6);
                let size = Vec3::new(1.0, 0.45, 0.8) * (0.12 + 0.12 * luck(2)) * (1.0 - back);
                rig.turned(Rock, spot, turn * Quat::from_rotation_x(time * 9.0 + luck(3) * 6.0), size, hex([0x2e2826, 0x564c46][i as usize % 2]));
            }
        }
        Danger::Tear => fx::missile(rig.out, Style::Of(Element::Water), at, h.vel, h.size, (seed, 0.0)),
        Danger::Note => throne::note(rig.out, at, wide, hex(color)),
    }
}

/// 부서지고 마는 낙하물.
fn debris(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, look: Danger, color: u32, time: f32) {
    let mut rig = Rig::new(out, at, Quat::from_rotation_y(time * 3.0));
    let wide = h.size * 2.0;
    match look {
        Danger::Leaf => {
            // 잎을 프로펠러처럼 돌리며 떨어지는 씨앗
            rig.turned(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::new(wide * 0.75, wide * 0.95, wide * 0.75), hex(0xa8643a));
            rig.turned(Ball, Vec3::Y * wide * 0.28, Quat::IDENTITY, Vec3::new(wide * 0.85, wide * 0.5, wide * 0.85), hex(0x6f4526));
            for i in 0..3 {
                let turn = Quat::from_rotation_y(i as f32 * TAU / 3.0) * Quat::from_rotation_z(-1.15);
                rig.turned(Petal, Vec3::Y * wide * 0.6 + turn * Vec3::Y * wide * 0.45, turn, Vec3::new(0.9, wide, 0.9), hex(0x8fd04a));
            }
        }
        Danger::Cog => {
            let turn = Quat::from_rotation_z(time * 4.0) * Quat::from_rotation_x(0.6);
            rig.turned(Gear, Vec3::ZERO, turn, Vec3::new(h.size, h.size, 3.0), hex(color));
            rig.turned(Cylinder, Vec3::ZERO, turn * Quat::from_rotation_x(FRAC_PI_2), Vec3::new(wide * 0.4, wide * 0.5, wide * 0.4), hex(0x5b5561));
        }
        Danger::Shard => {
            rig.material = CRYSTAL;
            for i in 0..5 {
                // 뾰족한 쪽을 아래로 두고 떨어지는 수정 무더기
                let turn = Quat::from_rotation_y(i as f32 * TAU / 4.0) * Quat::from_rotation_x(if i == 4 { 0.0 } else { 0.32 });
                let long = wide * if i == 4 { 1.7 } else { 1.0 + random(i) * 0.4 };
                rig.turned(Splinter, turn * Vec3::Y * long * 0.3, turn, Vec3::new(wide * 0.48, long, wide * 0.48), Vec3::ONE);
            }
        }
        Danger::Wind | Danger::Note => fx::missile(rig.out, Style::Tint(hex(color)), at, Vec3::NEG_Y, h.size, (0, 0.0)),
        Danger::Tear => fx::missile(rig.out, Style::Of(Element::Water), at, Vec3::NEG_Y, h.size * 0.9, (0, 0.0)),
    }
}

/// 바닥을 훑는 고리. 바닥의 띠가 맞는 폭이라 아무리 커져도 넓어지지 않는다. 땅이 없는 곳은 그리지 않는다.
fn wave(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, look: Danger, color: u32, ground: &sim::arena::Stage) {
    let count = (h.size * 2.6).clamp(14.0, 56.0) as u32;
    let long = h.size * TAU / count as f32;
    for i in 0..count {
        let turn = Quat::from_rotation_y(i as f32 * TAU / count as f32);
        let spot = at + turn * Vec3::X * h.size;
        if !ground.holds(spot, 0.0) {
            continue;
        }
        if look == Danger::Cog {
            // 달아오른 바닥. 고리의 가운데에서 잰 토막의 각도만 그려 이웃과 이어진다.
            let slice = PI / count as f32;
            let size = Vec3::new(RING_WIDTH * 5.2, 0.01, 2.0 * (h.size + RING_WIDTH * 2.6) * slice.tan());
            fx::light(out, Box, spot + Vec3::Y * 0.05, turn, size, (Vec3::new(h.size, slice, RING_WIDTH), 1.0), (RUNE, forms::tinted(6, 0, 0.0)));
            // 태워서 찍은 불이 솟는다.
            for (behind, strength) in [(0.0, 0.8), (0.4, 0.5)] {
                fx::fire(out, spot + turn * Vec3::NEG_X * behind + Vec3::Y * 0.05, turn * Vec3::Z * long / 2.0, strength, i * 37 + (behind * 100.0) as u32);
            }
            soot(out, spot, turn, i, h.size);
            continue;
        }
        let odd = i % 2 == 1;
        // 이웃한 조각이 빈틈없이 맞물리는 상자. 휜 정도는 `part`로 알린다.
        let wide = RING_WIDTH * 2.6;
        let slice = 2.0 * (h.size + wide / 2.0) * (PI / count as f32).tan();
        if look == Danger::Shard {
            fx::lane(out, spot - turn * Vec3::X * RING_WIDTH, turn * Vec3::X, (RING_WIDTH * 2.0, slice / 2.0), (hex(color), 0.8), 1.0);
        } else {
            fx::bulk(out, (Bulk::Surge, look.style(color)), spot + Vec3::Y * (SURGE / 2.0 + 0.03), turn, Vec3::new(wide, SURGE, slice), 1.0, (0, h.size / 32.0));
        }
        let mut rig = Rig::new(out, spot, turn);
        match look {
            Danger::Leaf => {
                // 바람에 말려 구르는 잎
                let lean = Quat::from_rotation_z(-h.size * 2.4 - i as f32) * Quat::from_rotation_x(if odd { 0.5 } else { -0.5 });
                rig.turned(Petal, Vec3::Y * (0.4 + 0.25 * (h.size * 2.0 + i as f32 * 1.7).sin()), lean, Vec3::splat(0.6), hex(if odd { 0xf2b632 } else { 0x7fc94a }));
            }
            Danger::Shard => shards(&mut rig, Vec3::ZERO, i),
            _ => {}
        }
    }
    if matches!(look, Danger::Leaf | Danger::Wind) {
        // 토막의 수가 바뀌어도 돌이 자리를 옮기지 않게 따로 센다.
        for i in 0..40 {
            let turn = Quat::from_rotation_y(i as f32 * TAU / 40.0);
            let spot = at + turn * Vec3::X * h.size;
            if ground.holds(spot, 0.0) {
                grit(&mut Rig::new(out, spot, turn), Vec3::ZERO, i, h.size);
            }
        }
    }
}

/// 물결에 채여 튀며 구르는 돌과, 지나간 땅에 남아 피어오르는 흙먼지. `gone`은 물결이 온 거리다.
fn grit(rig: &mut Rig, at: Vec3, seed: u32, gone: f32) {
    for n in 0..2 {
        let luck = |k: u32| random(seed * 11 + n * 5 + k + 6100);
        let hop = (gone * (0.8 + luck(0) * 0.5) + luck(1)).rem_euclid(1.0);
        let size = 0.10 + 0.13 * luck(2);
        let spot = at + Vec3::new(luck(3) * 0.6 - 0.2, size * 0.4 + 2.6 * hop * (1.0 - hop) * (0.4 + luck(4)), luck(1) - 0.5);
        rig.turned(Rock, spot, Quat::from_rotation_z(-gone * 3.0 - luck(0) * 6.0) * Quat::from_rotation_x(luck(2) * 6.0), Vec3::splat(size), hex([0x4a4038, 0x625a54][n as usize]));
    }
    // 먼지는 제자리에 피고 물결만 앞서간다.
    let p = (gone * 0.5 + random(seed * 7 + 6200)).rem_euclid(1.0);
    let foot = rig.at + rig.rot * (at - Vec3::X * p * 2.0);
    fx::puff(rig.out, foot + Vec3::Y * (0.45 + 0.5 * p), 1.9, hex(0x5c534e), (seed, p));
}

/// 불의 줄 뒤로 끌리는 검은 연기. `gone`은 줄이 온 거리다.
fn soot(out: &mut Vec<Instance>, at: Vec3, ahead: Quat, seed: u32, gone: f32) {
    let p = (gone * 0.32 + random(seed * 7 + 6400)).rem_euclid(1.0);
    fx::sprite(out, at - ahead * Vec3::X * (0.1 + p * 2.2) + Vec3::Y * (0.8 + 1.5 * p), 1.7 + 1.9 * p, (hex(fx::SOOT) * 0.5, (p * PI).sin().sqrt()), (11, random(seed * 7 + 6401), p));
}

/// 물결을 따라 솟는 수정 한 무더기. 앞(+x)으로 쏠리고, 앞줄은 이제 막 돋는다.
fn shards(rig: &mut Rig, at: Vec3, seed: u32) {
    rig.material = CRYSTAL;
    for n in 0..3 {
        let luck = |k: u32| random(seed * 7 + n * 3 + k + 5200);
        let lean = Quat::from_rotation_x((luck(0) - 0.5) * 0.9) * Quat::from_rotation_z(-0.25 - 0.4 * luck(1));
        let tall = [1.25, 0.95, 0.5][n as usize] * (0.75 + 0.4 * luck(2));
        let foot = at + Vec3::new(n as f32 * 0.28 - 0.32 + (luck(3) - 0.5) * 0.12, 0.0, (luck(4) - 0.5) * 0.5);
        rig.turned(if (seed + n) % 5 == 0 { GoldSplinter } else { Splinter }, foot + lean * Vec3::Y * tall * 0.4, lean, Vec3::new(0.4, tall * 1.15, 0.4), Vec3::ONE);
    }
}

/// 바닥을 한쪽으로 쓸고 가는 물결. 맞는 폭 그대로다.
pub fn swell(out: &mut Vec<Instance>, h: &Hazard, at: Vec3, look: Danger, color: u32) {
    let long = h.way.length() * 2.0;
    // 앞(+x)이 나아가는 쪽이다.
    let ahead = Quat::from_rotation_y((-h.vel.z).atan2(h.vel.x));
    if look == Danger::Cog && long < 4.0 {
        // 짧은 줄은 토막 난 띠로 보인다. 둥근 숯 위에 크고 작은 불무더기를 뭉친다.
        fx::embers(out, at + Vec3::Y * 0.05, 2.2, 1.0, true);
        for (k, size) in [1.3, 1.6, 1.1].into_iter().enumerate() {
            fx::flame(out, at + ahead * Vec3::new(-0.1 * k as f32, 0.05, (k as f32 - 1.0) * long * 0.3), size, 1.0, k as u32 * 17);
        }
        soot(out, at, ahead, 0, at.dot(ahead * Vec3::X));
    } else if look == Danger::Cog {
        // 곧은 불의 줄은 아주 큰 고리의 한 토막이다.
        const FAR: f32 = 400.0;
        let size = Vec3::new(RING_WIDTH * 5.2, 0.01, long);
        fx::light(out, Box, at + Vec3::Y * 0.05, ahead, size, (Vec3::new(FAR, (long / 2.0 / FAR).atan(), RING_WIDTH), 1.0), (RUNE, forms::tinted(6, 0, 0.0)));
        for (behind, strength) in [(0.0, 0.8), (0.4, 0.5)] {
            fx::fire(out, at - ahead * Vec3::X * behind + Vec3::Y * 0.05, ahead * Vec3::Z * long / 2.0, strength, (behind * 100.0) as u32);
        }
        let gone = at.dot(ahead * Vec3::X);
        // 띠의 곧은 앞날을 크고 작은 불꽃이 넘나든다.
        for i in 0..(long / 1.5) as u32 {
            let spot = at + ahead * Vec3::new((random(i + 90) - 0.5) * 0.5, 0.05, (i as f32 + 0.5) * 1.5 - long / 2.0);
            fx::flame(out, spot, 0.9 + 0.8 * random(i + 40), 0.9, i * 13);
        }
        (0..(long / 1.6) as u32).for_each(|i| soot(out, at + ahead * Vec3::Z * ((i as f32 + 0.5) * 1.6 - long / 2.0), ahead, i, gone));
    } else if look != Danger::Shard {
        fx::bulk(out, (Bulk::Surge, look.style(color)), at + Vec3::Y * (SURGE / 2.0 + 0.03), ahead, Vec3::new(RING_WIDTH * 2.6, SURGE, long), 1.0, (0, 0.0));
        if matches!(look, Danger::Leaf | Danger::Wind) {
            let mut rig = Rig::new(out, at, ahead);
            let gone = at.dot(ahead * Vec3::X);
            (0..long as u32).for_each(|i| grit(&mut rig, Vec3::Z * (i as f32 + 0.5 - long / 2.0), i, gone));
        }
    } else {
        // 골렘의 물결은 바닥을 뚫고 줄지어 솟는 결정이다. 바닥의 금빛 띠가 맞는 폭이다.
        fx::lane(out, at - ahead * Vec3::X * RING_WIDTH, ahead * Vec3::X, (RING_WIDTH * 2.0, long / 2.0), (hex(color), 0.9), 1.0);
        let mut rig = Rig::new(out, at, ahead);
        let count = (long / 0.5).ceil().max(1.0);
        for i in 0..count as u32 {
            shards(&mut rig, Vec3::Z * ((i as f32 + 0.5) / count - 0.5) * long, i);
        }
    }
}

/// 상이 몇이나 되는지 늘어놓는 수와, 그 하나의 모형과 색. 글 대신 센다.
fn hoard(prize: Prize) -> Vec<(Shape, Vec3)> {
    match prize {
        Prize::Coins(coins) => vec![(Coin, Vec3::ONE); coins as usize],
        Prize::Xp(xp) => vec![(Flower, hex(0xc9a4ff)); (xp / 5) as usize],
        // 두 사람이 하나씩 받는다.
        Prize::Point => COLORS.map(|own| (Star, hex(own))).to_vec(),
    }
}

/// 앞(+Z)이 그 사람의 화면을 향하는 방향.
fn toward(world: &World, who: usize) -> Quat {
    let across = world.cameras[who].right();
    Quat::from_rotation_y((-across.z).atan2(across.x))
}

/// 보스를 이기면 떨어지는 쇠 등롱. 속에서 빛나는 것과 둘레의 수가 박힐 때 받을 상이고, 치면 통째로 돌며 다음 상으로 바뀐다.
fn spoils(out: &mut Vec<Instance>, world: &World, floor: &Floor, time: f32, t: f32) {
    let Some(sign) = &floor.sign else { return };
    let at = sign.prev_pos.lerp(sign.pos, t);
    // 상의 고리는 보는 사람 쪽을 향한다.
    let facing = world.players.iter().position(Option::is_some).map_or(Quat::IDENTITY, |i| toward(world, i));
    let since = (sign.ticks - sign.hit_at) as f32 + if floor.signed { 0.0 } else { t };
    let fresh = if sign.hits > 0 { (1.0 - since / 24.0).max(0.0) } else { 0.0 };
    let turn = Quat::from_rotation_y(TAU * fresh.powi(2)) * facing;
    if !floor.signed {
        // 빛기둥은 등롱의 밑바닥에서 끝난다.
        fx::landing(out, at.with_y(sign.foot), at.y - sign.foot - 0.7);
        // 매달려 있던 사슬이 끊긴 채 따라온다.
        devices::cord(out, CordChain, at + Vec3::Y * 1.6, at + Vec3::new((time * 5.0).sin() * 0.25, 3.0, 0.0), 1.4);
    }
    lucent(out, CageLamp, at, turn, Vec3::ONE);
    if floor.place == Place::Roof {
        // 너새가 내놓은 바람 대롱. 등롱에 실려 와, 박히면 떠올라 두 사람에게 바람을 보낸다.
        let age = world.notices.iter().rev().find(|n| matches!(n.event, Event::Prize(..))).map_or(if floor.signed { 90.0 } else { 0.0 }, |n| (world.tick - n.tick) as f32 + t);
        let up = 1.0 - (1.0 - (age / 30.0).min(1.0)).powi(3);
        let tube = at + Vec3::Y * (1.9 * up);
        let lean = Quat::from_rotation_y(time * 1.4) * Quat::from_rotation_z(0.45);
        out.push(instance(RidgeTube, tube, lean, Vec3::splat(0.85 + 1.15 * up), Vec3::splat(1.0 + 1.6 * up).extend(1.0), PLAIN));
        if floor.signed {
            fx::swirl(out, tube - Vec3::Y * 0.7, Quat::IDENTITY, 1.1 * up, 1.6, 0.6);
            fx::sprite(out, tube, 3.4, (hex(0xbfe8ee), 0.30 * up), (0, 0.0, 0.0));
        }
        fx::sprite(out, at, 3.0, (hex(0xffc46b), 0.35), (0, 0.0, 0.0));
        return;
    }
    let hoard = hoard(sign.prize);
    // 별은 불빛과 색이 겹치지 않게 희게 빛내고, 앞을 가리는 빛을 줄인다.
    let (shape, color, size, glow) = match hoard[0] {
        (Star, _) => (Star, hex(0xfff0c0) * 1.8, 1.15, 0.2),
        (shape, color) => (shape, color, 1.25, 0.55),
    };
    let mut rig = Rig::new(out, at, turn);
    rig.lucent(shape, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(size), color);
    // 치면 둘레의 것이 모였다가 다음 상으로 퍼진다.
    let far = 1.55 - 0.8 * fresh;
    for (n, &(shape, color)) in hoard.iter().enumerate() {
        let round = Quat::from_rotation_z(n as f32 / hoard.len() as f32 * TAU);
        rig.lucent(shape, round * Vec3::X * far + Vec3::Y * 0.35, Quat::IDENTITY, Vec3::splat(0.62), color);
    }
    fx::sprite(out, at, 3.4 + 2.0 * fresh, (color * hex(0xffc46b), glow + 0.45 * fresh), (0, 0.0, 0.0));
}

/// 안뜰에 놀러 온 친구들. 싸울 때보다 작게 그린다. 모리는 상점과 함께 그린다.
fn friends(out: &mut Vec<Instance>, bones: &mut Vec<Mat4>, troupe: &Troupe, world: &World, floor: &Floor, time: f32) {
    for folk in &floor.folks {
        let first = out.len();
        // 체력이 없는 보스는 화내지 않고, 반짝은 금빛 왕관도 없다.
        let calm = |place, height: f32| Boss { facing: world.gaze(folk), ..Boss::new(place, folk.pos + Vec3::Y * height, 1.0, 0.0) };
        match folk.who {
            Speaker::Boss(Place::Garden) => {
                let b = calm(Place::Garden, 1.8);
                troupe.still(&mut Stage { out, bones }, &b, b.pos, time);
            }
            Speaker::Boss(Place::Clock) => {
                let b = calm(Place::Clock, 1.4);
                troupe.still(&mut Stage { out, bones }, &b, b.pos, time);
            }
            Speaker::Boss(Place::Crystal) => {
                let b = Boss { awake: floor.place == Place::Well, ..calm(Place::Crystal, 1.7) };
                troupe.still(&mut Stage { out, bones }, &b, b.pos, time);
                // 몸의 빛깔은 어두운 홀에 맞춘 것이라, 마당의 노을빛에서는 주황 회반죽처럼 날아간다.
                if floor.place == Place::Well {
                    out[first..].iter_mut().for_each(|i| i.color *= Vec3::new(0.18, 0.25, 0.31).extend(1.0));
                }
            }
            Speaker::Boss(Place::Roof) => {
                let b = calm(Place::Roof, 1.8);
                troupe.still(&mut Stage { out, bones }, &b, b.pos, time);
            }
            Speaker::Boss(Place::Belfry) => {
                let people = world.players.iter().flatten().map(|p| p.pos);
                let near = people.min_by(|a, b| a.distance(folk.pos).total_cmp(&b.distance(folk.pos)));
                crate::well::seated(&mut Stage { out, bones }, folk.pos, near, time);
            }
            Speaker::Boss(_) => heart::friend(&mut Stage { out, bones }, troupe, folk.pos + Vec3::Y * 2.2, 0.85, time, true),
            Speaker::Princess => heart::freed(&mut Stage { out, bones }, troupe, folk.pos, time, true),
            _ => continue,
        }
        let small = Mat4::from_translation(folk.pos) * Mat4::from_scale(Vec3::splat(match folk.who { Speaker::Princess => 1.0, Speaker::Boss(Place::Roof | Place::Belfry) => 0.62, Speaker::Boss(Place::Crystal) if floor.place == Place::Well => 0.5, _ => 0.7 })) * Mat4::from_translation(-folk.pos);
        out[first..].iter_mut().for_each(|i| i.model = small * i.model);
        shadow(out, world, folk.pos + Vec3::Y * 0.1, 1.6);
    }
}

/// 동전, 열쇠, 상점, 바람기둥처럼 상태에 따라 바뀌는 것.
fn treasures(out: &mut Vec<Instance>, world: &World, floor: &Floor, time: f32, t: f32) {
    let spin = Quat::from_rotation_y(time * 2.5);
    let coin = |out: &mut Vec<Instance>, at: Vec3, size: f32| lucent(out, Coin, at, spin, Vec3::splat(size / 0.7));
    let old = floor.place.remade();
    for &at in floor.coins.iter().filter(|_| old) {
        worn::coin(out, at, time);
    }
    for &at in floor.coins.iter().filter(|_| !old) {
        coin(out, at + Vec3::Y * (time * 3.0 + at.x).sin() * 0.08, 0.7);
    }
    let key = |out: &mut Vec<Instance>, at: Vec3, size: f32| lucent(out, Key, at, spin, Vec3::splat(size));
    match floor.key {
        Some(at) => key(out, at + Vec3::Y * (time * 2.0).sin() * 0.12, 1.0),
        // 정원의 반쪽 열쇠가 하나로 맞물리면 성벽의 문을 지날 때까지 머리 위에 떠 있다.
        None if floor.place == Place::Garden && sim::garden::holds_key(world) => {
            for p in world.players.iter().flatten() {
                key(out, p.pos + Vec3::Y * 2.0, 0.5);
            }
        }
        None => {}
    }

    // 엇갈린 검과 지팡이는 옆에서 보면 하나로 겹치므로, 돌지 않고 앞을 보며 흔들린다.
    let sway = Quat::from_rotation_y(0.6 * time.sin());
    for &(at, weapon) in &floor.finds {
        let first = out.len();
        // 어느 쪽에서든 다가가므로 가까운 사람의 화면을 향한다.
        let away = |i: usize| world.players[i].as_ref().map_or(f32::INFINITY, |p| p.pos.distance(at));
        let near = usize::from(away(1) < away(0));
        crate::arms::pair(out, at + Vec3::Y * ((time * 2.0).sin() + 1.6) * 0.12, toward(world, near) * sway, weapon);
        if sim::rpg::WEAPONS[weapon].bubble.element.is_some() {
            // 멀리서도 알아보게 바닥에서부터 키운다.
            let foot = at - Vec3::Y * 0.8;
            let bigger = Mat4::from_translation(foot) * Mat4::from_scale(Vec3::splat(1.7)) * Mat4::from_translation(-foot);
            out[first..].iter_mut().for_each(|i| i.model = bigger * i.model);
            beacon(out, foot, time);
        }
    }
    let shops::Counter { stand, board, tall, ink, cloth, purse } = shops::counter(floor.keep);
    // 우물 마당의 좌판은 `well.rs`가 그린다.
    for good in floor.goods.iter().filter(|_| floor.place != Place::Well) {
        out.push(instance(stand, good.pos, Quat::IDENTITY, Vec3::ONE, Vec4::ONE, PLAIN));
        if world.party.has(good.ware) {
            continue;
        }
        let turn = Quat::from_rotation_y(time);
        match good.ware {
            Ware::Weapon(weapon) => crate::arms::pair(out, good.pos + Vec3::Y * 1.23, sway, weapon),
            Ware::Lens => prop(out, Spyglass, good.pos, turn, 1.0),
            Ware::Basket => {
                prop(out, Basket, good.pos, turn, 1.0);
                for (shape, x, z, size) in [(Strawberry, -0.2, 0.12, 0.7), (Strawberry, 0.22, 0.08, 0.6), (Watermelon, 0.0, -0.18, 0.42)] {
                    prop(out, shape, good.pos + turn * Vec3::new(x, 0.98, z), turn * Quat::from_rotation_y(x * 9.0), size);
                }
            }
            Ware::Cake => prop(out, Cake, good.pos, turn, 1.0),
            _ => prop(out, Boots, good.pos, turn, 1.0),
        }
        let price = floor.price(good, &world.party);
        let color = ink[usize::from(world.party.purse < price)];
        // 말뚝을 가판대의 뒤쪽에 꽂는다.
        let at = good.pos + Vec3::new(0.0, -0.5 + 2.05 * tall, -0.7);
        let size = tall / 1.4;
        let first = out.len();
        out.push(Instance { form: LUCENT, ..instance(board, at, Quat::IDENTITY, Vec3::splat(tall), Vec4::ONE, PLAIN) });
        text(out, &price.to_string(), at + Vec3::new(0.4, 0.0, 0.05) * size, Vec3::X, 0.7 * size, color);
        coin(out, at + Vec3::new(-0.6, 0.0, 0.3) * size, 0.6 * size);
        // 깎인 값이면 제값을 작게 적고 줄을 긋는다.
        if price < good.price {
            let old = at + Vec3::new(0.94, 0.30, 0.05) * size;
            let wide = text(out, &good.price.to_string(), old, Vec3::X, 0.42 * size, 0x9a948a);
            out.push(instance(Box, old + Vec3::Z * 0.03, Quat::from_rotation_z(0.12), Vec3::new(wide + 0.12, 0.05, 0.05), hex(0xc8553a).extend(1.0), PLAIN));
        }
        // 문가에 서면 값표가 눈과 사람 사이에 걸려 반쯤 지워졌다.
        out[first..].iter_mut().filter(|i| i.material == PLAIN).for_each(|i| i.form = PRICED);
    }
    // 가게를 보는 두더지들. 몸은 같고 옷과 짐이 다르다.
    for folk in floor.folks.iter().filter(|f| matches!(f.who, Speaker::Keeper | Speaker::Peddler(_))) {
        shops::keeper(out, world, floor, folk, time);
    }
    if floor.place == Place::Shop {
        // 가진 동전
        let (mine, turn, size) = purse;
        let turn = Quat::from_rotation_y(turn);
        out.push(instance(Banner, mine, turn, Vec3::splat(size), cloth.extend(1.0), PLAIN));
        let size = size / 1.2;
        coin(out, mine + turn * Vec3::new(-1.3, 0.0, 0.5) * size, 0.8 * size);
        text(out, &world.party.purse.to_string(), mine + turn * Vec3::new(0.5, 0.0, 0.05) * size, turn * Vec3::X, 0.8 * size, WHITE);
    }

    for (i, &at) in floor.camps.iter().enumerate() {
        // 방금 켜진 뒤 지난 틱. 이어 하는 판에서는 다 켜져 있다.
        let age = || world.notices.iter().rev().find(|n| n.event == Event::Saved && n.pos.distance(at + Vec3::Y * 2.0) < 0.5).map_or(60.0, |n| (world.tick - n.tick) as f32 + t);
        if old {
            let at = match floor.place { Place::Well => well::shrine(i, at), Place::Belfry => sim::belfry::shrine(i, at), Place::Glass => sim::glass::shrine(i, at), Place::Keep => sim::keep::shrine(i, at), Place::Steeple => sim::steeple::shrine(i, at), Place::Summit => sim::summit::shrine(i, at), _ => sim::roof::shrine(i, at) };
            // 너새의 무대의 등롱은 딛고 선 지붕과 함께 떨어진다.
            let down = if floor.place == Place::Roof && floor.room(at) == sim::garden::nest::ROOM { roof::crown::west(world) } else { Some(0.0) };
            // 내려오는 길의 것은 꺼져 있고 `summit::stair`가 세운다.
            if let Some(down) = down.filter(|_| floor.place != Place::Summit || i != 3) {
                worn::shrine(out, at + Vec3::Y * down, (floor.camp == Some(i)).then(age), time, i as u32 * 7 + 3);
            }
            continue;
        }
        let first = out.len();
        prop(out, SavePost, at, Quat::IDENTITY, 1.0);
        // 저장하기 전의 구슬은 식은 유리고, 저장하면 불이 들어와 깃발이 오른다.
        let orb = at + Vec3::Y * 1.88;
        if floor.camp == Some(i) {
            // 방금 켜졌으면 깃발이 받침 위에서 기둥을 타고 튀어 오르며 펼쳐지고 구슬에 불이 번진다. 이어 하는 판에서는 다 올라 있다.
            let age = age();
            let lit = 1.0 - (1.0 - (age / 20.0).min(1.0)).powi(3);
            let up = lit + 0.22 * (age / 26.0 * PI).min(PI).sin();
            let flash = 1.0 + 1.1 * (-age / 9.0).exp();
            let wave = Quat::from_rotation_y((time * 3.0).sin() * 0.18);
            out.push(Instance { form: CLOTH, ..instance(SaveFlag, at + Vec3::new(0.16, 0.45 + 0.35 * up, 0.0), wave, Vec3::ONE.with_x(lit), hex(0xc08a34).extend(1.0), PLAIN) });
            out.push(instance(Ball, orb, Quat::IDENTITY, Vec3::splat((0.38 + (time * 4.0).sin() * 0.03) * lit * flash), hex(0xffd98a).extend(1.0), GLOW));
            fx::sprite(out, orb, 2.2 * lit * flash, (hex(0xffb347), 0.7), (0, 0.0, 0.0));
        } else {
            out.push(instance(Ball, orb, Quat::IDENTITY, Vec3::splat(0.66), hex(0x3c4c5a).extend(1.0), PLAIN));
        }
        out.push(instance(Ball, orb, Quat::IDENTITY, Vec3::splat(0.72), Vec4::new(0.7, 0.95, 1.0, if floor.camp == Some(i) { 0.3 } else { 0.05 }), BUBBLE));
        // 되살아난 자리의 화면을 지붕과 구슬이 가리지 않게 한다.
        out[first..].iter_mut().filter(|part| part.form == 0 && part.material != SPRITE).for_each(|part| part.form = WHOLE);
    }

    match floor.place {
        Place::Garden => {
            garden::hill::scene(out, world, time);
            garden::meadow::scene(out, world, time);
        }
        Place::Clock => {
            clock::face::scene(out, world, time);
        }
        Place::Crystal | Place::Glass => crystal::ballroom::scene(out, world, time),
        Place::Heart => {
            heart::isles::scene(out, world, time);
            heart::drum::scene(out, world, time);
        }
        Place::Throne => throne::spire::scene(out, world, time),
        Place::Shop => shops::scene(out, floor, time),
        _ => {}
    }
    // 새 1층의 바람기둥은 너새의 무대에만 있다. 앞의 방에서는 그리지 않는다.
    for wind in floor.winds.iter().filter(|_| !old || floor.place == Place::Glass || sim::garden::nest::here(world)) {
        prop(out, Vent, wind.pos, Quat::IDENTITY, wind.radius / 2.0);
        let mut rig = Rig::new(out, wind.pos, Quat::IDENTITY);
        devices::inlay(&mut rig, SealRune, Vec3::Y * 0.05, Quat::IDENTITY, Vec3::new(1.2, 1.0, 1.2), wind.group.map_or(hex(0x76ccba), group_color), if wind.on { 1.0 } else { 0.9 });
        if !wind.on {
            fx::sprite(rig.out, wind.pos + Vec3::Y * 0.3, wind.radius * 1.8, (devices::kindled(wind.group.map_or(hex(0x76ccba), group_color)), 0.30), (0, 0.0, 0.0));
        }
        if wind.on {
            fx::gale(rig.out, wind.pos, wind.radius, wind.height);
            for i in 0..12 {
                let (a, b) = (random(i + 500), random(i + 600));
                let rise = (time * (0.5 + b * 0.4) + a).fract();
                let turn = Quat::from_rotation_y(a * TAU + rise * 4.0);
                let at = turn * Vec3::X * wind.radius * (0.3 + 0.65 * b) + Vec3::Y * rise * wind.height;
                rig.turned(Petal, at, turn * Quat::from_rotation_x(time * 3.0 + b * TAU), Vec3::splat(0.16), hex([0x57503a, 0x3a443c][i as usize % 2]));
            }
        }
    }
    // 보스를 이겨야 열리는 출구. 옛 성에서는 두레박이 내려오고(`keep::foot`), 첨탑에서는 지붕의 들창이 열린다(`steeple::stage`).
    if !matches!(floor.place, Place::Hub | Place::Shop | Place::Well | Place::Keep | Place::Steeple | Place::Summit) && floor.last.is_none() && floor.boss.as_ref().is_none_or(|b| b.hp <= 0.0) {
        // 옮겨 다니는 무대는 마지막 자리에 문이 선다. 가운데에서 바깥을 보고 들어간다.
        let (foot, turn) = floor.stage.gate.map_or((world.level.at(world.level.length() - 1.0), Quat::IDENTITY), |at| (at, facing(Vec3::X)));
        doorway(out, world, foot, turn, hex(0xfff2a0), time, t);
    }
    // 우물 마당의 문은 벽에 뚫린 돌문이라 `well`이 그린다.
    for door in floor.doors.iter().filter(|d| floor.place != Place::Well && world.level.shown(d)) {
        let open = door.to.open(&world.party);
        let color = if door.to == Place::Shop { 0xf2b632 } else if open { theme(door.to).cloths[1] } else { 0x3a3548 };
        let foot = door.pos - Vec3::Z * 0.8;
        if open {
            doorway(out, world, foot, Quat::IDENTITY, hex(color), time, t);
        } else {
            // 아직 갈 수 없는 문의 보석은 빛깔이 없다.
            sealed(out, foot, Quat::IDENTITY, hex(color));
        }
        // 깬 층에는 별을 단다.
        if world.party.cleared.contains(&door.to) {
            let mut rig = Rig { material: GLOW, ..Rig::new(out, door.pos + Vec3::new(0.0, 5.3, -0.8), spin) };
            rig.part(Star, [0.0; 3], [1.0; 3], 0xffc928);
        }
    }
}

/// 숨은 발판과 숨은 문의 단서. 가끔 반짝이고, 상점의 돋보기를 사면 윤곽이 보인다.
fn hints(out: &mut Vec<Instance>, world: &World, lens: bool, time: f32) {
    for (n, b) in world.level.blocks.iter().filter(|b| matches!(b.look, Look::Ghost | Look::Secret) && b.half.y > 0.0).enumerate() {
        for i in 0..3 {
            let beat = (time * 0.45 + n as f32 * 0.37 + i as f32 * 0.09).fract();
            let size = (1.0 - (beat - 0.1).abs() * 10.0).max(0.0) * 0.38;
            if size > 0.0 {
                let seed = (n * 8 + i) as u32 + 700;
                let at = Vec3::new(random(seed) - 0.5, random(seed + 100) - 0.5, random(seed + 200) - 0.5) * b.half * 1.6;
                let at = b.center + at + Vec3::X * if b.look == Look::Secret { 0.0 } else { b.half.x.min(0.5) };
                fx::sprite(out, at, size * 2.6, (hex(0xffd68a), 1.0), (1, random(seed), 0.0));
            }
        }
    }
    if lens {
        for b in world.level.blocks.iter().filter(|b| b.look == Look::Ghost || b.look == Look::Secret && b.half.y > 0.0) {
            out.push(instance(Box, b.center, b.rot, b.half * 2.0, hex(0xb07cff).extend(0.35), GLOW));
        }
    }
}

/// 출발점 옆의 작은 섬에 차린 야영지. 길 밖이라 부딪힐 일이 없다.
fn camp(out: &mut Vec<Instance>, level: &Level) {
    let s = 25.0;
    let right = level.dir(s).cross(Vec3::Y);
    let at = level.at(s) + right * 16.0;
    outside::belly(out, at - Vec3::Y * 0.6, Vec3::new(6.2, 5.0, 6.2));
    let mut rig = Rig { material: TERRAIN, ..Rig::new(out, at, facing(level.dir(s))) };
    rig.turned(Cylinder, Vec3::NEG_Y * 0.4, Quat::IDENTITY, Vec3::new(8.0, 0.8, 8.0), hex(0x8ccf55));
    rig.material = PLAIN;
    let props = [
        (Armchair, [1.2, 0.6], -0.9),
        (Telescope, [-1.4, -1.6], 0.6),
        (Suitcase, [2.2, -0.9], 0.4),
        (Backpack, [0.1, 1.7], 1.2),
        (Woodlog, [-1.3, 0.7], 0.2),
        (Woodlog, [-1.2, 1.1], 1.4),
    ];
    for (shape, [x, z], turn) in props {
        rig.turned(shape, Vec3::new(x, 0.0, z), Quat::from_rotation_y(turn), Vec3::splat(1.4), Vec3::ONE);
    }
}

/// 매 프레임 바뀌는 모든 것.
/// 움직이는 것과, 캐릭터가 쓰는 뼈의 행렬.
pub fn actors(
    world: &World,
    t: f32,
    casts: &[Cast; 2],
    animators: &[Animator; 2],
    forms: &[Form; 2],
    (troupe, puppet): (&Troupe, &Puppet),
    (critters, folk, links, lanterns): (&Critters, &Folk, &Links, &[Lantern; 2]),
    (held, idle): (&[(u32, u32)], f32),
) -> (Vec<Instance>, Vec<Mat4>) {
    let mut out = vec![];
    let mut bones = vec![];
    let time = (world.tick as f32 + t) * DT;
    // 규칙이 멈춘 연출에서도 숨 쉬고 일렁이는 것의 시각
    let alive = time + idle;
    blocks(&mut out, world, links);
    switches(&mut out, world, links, (t, time));
    puzzles(&mut out, world, (t, time));
    if let Some(floor) = &world.level.floor {
        treasures(&mut out, world, floor, alive, t);
        friends(&mut out, &mut bones, troupe, world, floor, alive);
        gate_dust(&mut out, world);
        spoils(&mut out, world, floor, alive, t);
        dangers(&mut out, &mut bones, (troupe, puppet), world, floor, t, time);
        passages(&mut out, world, floor, alive, t);
        nets(&mut out, world, floor, alive);
        match floor.place {
            Place::Hub => hub::awake(&mut out, world, alive),
            Place::Clock => clock::alive(&mut out, floor, time),
            Place::Crystal => crystal::alive(&mut out, time),
            Place::Heart => {
                let beaten = floor.boss.as_ref().is_some_and(|b| b.hp <= 0.0);
                // 이긴 뒤의 말이 끝나면 공주는 옥좌로 올라가고 구슬이 빈다.
                heart::alive(&mut Stage { out: &mut out, bones: &mut bones }, troupe, time, beaten, beaten && world.talk.is_none());
            }
            Place::Rooms => theatre::alive(&mut out, world, floor, alive, t),
            Place::Throne => throne::alive(&mut out, time, floor.boss.as_ref().is_some_and(|b| b.hp <= 0.0)),
            _ => {}
        }
        (works::LANES[works::lane(floor.place)].scene)(&mut out, world, alive, t);
        if floor.place == Place::Roof {
            roof::machines(&mut out, &mut bones, world, links, t, time);
        }
        if floor.place == Place::Belfry && world.room() == Some(sim::belfry::LODGE) {
            belfry::lodge::figures(&mut Stage { out: &mut out, bones: &mut bones }, world, casts, t);
        }
        hints(&mut out, world, world.party.has(Ware::Lens), time);
    }
    if let Some(weather) = weather::of(world.place()) {
        weather::rain(&mut out, world, weather, alive);
    }
    if let Some(shells) = world.asking().map(|_| 2).or_else(|| world.covering().map(|_| if world.calm { 2 } else { 4 })) {
        // 마당에서 창으로 내다볼 때는 벽 안쪽의 두 겹이 내리지 않는다.
        weather::pour(&mut out, shells);
    }
    fruits(&mut out, world, time, t);
    critters.draw(&mut Stage { out: &mut out, bones: &mut bones }, world, t);
    folk.draw(&mut Stage { out: &mut out, bones: &mut bones }, world, t);
    keep::cellar::sprig(&mut out, world, folk, t);
    for e in world.level.enemies.iter().filter(|e| e.nest) {
        // 다시 나오는 적의 둥지
        Rig::new(&mut out, e.home - Vec3::Y * 0.6, Quat::from_rotation_y(e.home.x)).lucent(Nest, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
    }
    let balls = || world.level.enemies.iter().enumerate().filter_map(|(n, e)| Some((n, e, e.ball.as_ref()?)));
    let players = || world.players.iter().enumerate().filter_map(|(i, p)| Some((i, p.as_ref()?)));
    let mut rings = [None; 2];
    for (i, p) in players() {
        let first = out.len();
        rings[i] = Some((player(&mut out, &mut bones, world, (i, p), t, &casts[i], (&animators[i], &forms[i], lanterns)), animators[i].wait()));
        summit::stair::bandage(&mut out, &mut bones, world, (i, p), (&casts[i], &animators[i], folk), t);
        crate::heart::model::echo(&mut out, first, world, p);
        if p.active() {
            keep::model::echo(&mut out, first, world, p.pos);
        }
    }
    // 옛 성에서 혼자 걷는 사람 곁의 짝. 등에서 비친 그림자다.
    if let (Some(stand), Some((i, ghost))) = (world.shade(), mate(world)) {
        let first = out.len();
        player(&mut out, &mut bones, world, (i, &ghost), t, &casts[i], (&animators[i], &forms[i], lanterns));
        summit::stair::bandage(&mut out, &mut bones, world, (i, &ghost), (&casts[i], &animators[i], folk), t);
        // 지하실에서 깨어난 짝은 제 몸으로 선다.
        if !world.fleshed() {
            keep::shaded(&mut out, first, &stand, world.tick);
        }
        keep::model::echo(&mut out, first, world, ghost.pos);
    }
    // 지하실의 침상에 누운 짝.
    if let (Some(i), Some((_, p))) = (world.sleeper(), players().next()) {
        let feet = sim::keep::AXIS[sim::keep::CELLAR];
        let first = out.len();
        player(&mut out, &mut bones, world, (i, &stood(p, feet, Vec3::NEG_Z, 0.0)), t, &casts[i], (&Animator::new(&casts[i]), &forms[i], lanterns));
        keep::cellar::lie(&mut out, first, i);
    }
    // 반투명한 것은 불투명한 것을 모두 그린 뒤에 그린다. 막은 버블보다 나중이다.
    shots(&mut out, world, rings, t);
    fx::notices(&mut out, world, held, t);
    links.draw(&mut out, world, t);
    spells::draw(&mut out, world, t, time);
    spells::dust(&mut out, world, t);
    spells::aim(&mut out, world, time);
    for (n, e, ball) in balls() {
        film(&mut out, e, ball, critters.curl(n), t, time);
    }
    for (_, p) in players() {
        let State::Bubble { ticks } = p.state else { continue };
        let color = Vec4::new(0.6, 0.9, 1.0, 0.2);
        // 멈칫한 사이에도 몸을 다 감싸고, 크게 부풀었다가 제 크기로 잦아든다.
        let rest = 1.0 - ((ticks as f32 + t) / 14.0).min(1.0);
        let size = 2.3 * (1.0 - rest.powi(3) * 0.3 + 0.25 * (rest * PI).sin());
        out.push(instance(Globe, p.prev_pos.lerp(p.pos, t), Quat::IDENTITY, Vec3::splat(size), color, BUBBLE));
    }
    for s in world.level.switches.iter().filter(|s| matches!(s.kind, SwitchKind::Orb(_)) && s.on_until == 0 && !matches!(world.place(), Place::Roof | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit)) {
        rooms::orb_film(&mut out, s.pos, time);
    }
    for b in world.level.blocks.iter().filter(|b| b.look == Look::Barrier && !matches!(world.place(), Place::Roof | Place::Belfry | Place::Glass | Place::Keep | Place::Steeple | Place::Summit)) {
        // 유리는 창살보다 얇아야 쇠가 뿌옇게 묻히지 않는다.
        let (turn, [wide, tall, _]) = devices::flat(b.half);
        out.push(Instance { form: PANE, ..instance(Box, b.center, b.rot * turn, Vec3::new(wide, tall, 0.04), Vec4::new(0.55, 0.78, 0.92, 0.09), GLOW) });
    }
    only(&mut out, &world.level, summit::shown(world));
    // 회랑에서 내다보는 홀의 끝은 방보다 멀다.
    glass::gallery::rose(&mut out, world, alive);
    summit::windows(&mut out, world);
    if world.place() == Place::Well {
        well::village(&mut out, world, time);
        well::supper::draw(&mut out, world, folk, alive, t);
    }
    (out, bones)
}

pub(crate) fn blocks(out: &mut Vec<Instance>, world: &World, links: &Links) {
    let theme = world.level.floor.as_ref().map(|f| theme(f.place));
    // 방을 두른 벽은 창으로 드는 달빛을 막지 않는다.
    let ground = world.room().map(|n| hall::edges(&world.level, n));
    let outer = |b: &Block| {
        let past = |[low, high]: [Vec2; 2]| { let b = dressing::bounds(b); b.high.x <= low.x + 0.01 || b.low.x >= high.x - 0.01 || b.high.z <= low.y + 0.01 || b.low.z >= high.y - 0.01 };
        matches!(b.look, Look::Prop | Look::Hedge | Look::Low(_) | Look::Secret) && ground.is_some_and(past)
    };
    for (n, b) in world.level.blocks.iter().enumerate() {
        let size = b.half * 2.0;
        let from = out.len();
        let mut rig = Rig::new(out, b.center, b.rot);
        match b.look {
            // 가게의 바닥은 `shops`가 저마다 판석을 통째로 빚어 그린다.
            Look::Floor if world.level.floor.as_ref().is_some_and(|f| f.place == Place::Shop) => {}
            Look::Floor | Look::Slope => {
                let grass = if b.look == Look::Floor { 0x8ccf55 } else { 0xb5d154 };
                let (material, grass) = theme.map_or((TERRAIN, grass), |t| t.floor);
                rig.material = material;
                rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, size, hex(grass));
            }
            Look::Prop => {
                let (material, color) = theme.map_or((STONE, Vec3::ONE), |t| (t.wall.0, hex(t.wall.1)));
                rig.material = material;
                rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, size, color);
            }
            Look::Goal => {
                rig.material = STONE;
                rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, size, hex(0x6e7276));
                (-2..=2).for_each(|i| rooms::lamp(rig.out, b.center + b.rot * Vec3::new(i as f32 * 4.0, -1.5, 0.0), b.rot, 0.5));
            }
            // 유리막은 `glass`가 납틀 창으로 그린다.
            Look::Crystal if glass::ours(world) => {}
            Look::Crystal => devices::ice(&mut rig, b.half, FROZEN),
            // 언 회오리도 돌기둥처럼 솟지만 얼음이다.
            Look::Pillar(_) if world.level.floor.as_ref().and_then(|f| f.spells.ice.as_ref()).is_some_and(|p| (p.foot - b.center).with_y(0.0).length() < 0.01) => devices::ice(&mut rig, b.half, SOLID),
            Look::Pillar(_) => spells::pillar(&mut rig, world),
            Look::Vine => spells::vine(&mut rig, b.half, world),
            Look::Ice => devices::ice(&mut rig, b.half, SOLID),
            Look::Cracked => spells::cracked(&mut rig, world, b.half, theme.map_or((STONE, Vec3::ONE), |t| (t.wall.0, hex(t.wall.1)))),
            Look::Gate(group) if crate::crystal::petal(&mut rig, world, n, group) => {}
            Look::Gate(group) if world.place() == Place::Roof => roof::bridge(&mut rig, b, group),
            Look::Gate(group) => {
                // 움직이기 시작할 때 무거운 몸이 크게 덜컥거리고, 선 문은 버티다가 점점 빨리 간다. 딛는 다리는 규칙의 자리에 그린다.
                if let Some((i, g)) = world.level.gates.iter().enumerate().find(|(_, g)| g.block == n) {
                    let (open, gone) = links.swing(i, g.t);
                    if b.half.y >= 0.6 {
                        rig.at = g.closed.lerp(g.open, open);
                    }
                    let stir = ((g.t * PI).sin() * 0.022).max(if gone > 0.0 { (0.14 - gone) * 0.5 } else { 0.0 });
                    rig.at += Vec3::new((world.tick as f32 * 2.1).sin(), 0.0, (world.tick as f32 * 2.7).cos()) * stir;
                }
                devices::gate(&mut rig, b.half, group_color(group));
            }
            // 마을의 벽에는 부러진 비계의 밑동이 박혀 있어 돌을 덧대지 않는다.
            Look::Rough if world.place() == Place::Roof => {}
            Look::Rough => devices::rough(&mut rig, b.half),
            Look::Wheel(group) => {
                // 멈추면 공이 끼던 순간의 각도 대신 날개가 반듯한 자리에 선다.
                let turn = if world.level.group_on(group, world.tick) { 0.0 } else { world.tick as f32 * DT * 1.8 };
                rooms::wheel(&mut rig, b.half, turn);
            }
            Look::Hedge => {
                let (material, color) = theme.map_or((TERRAIN, 0x5fae45), |t| t.hedge);
                let leafy = material == TERRAIN && size.y <= FENCE;
                rig.material = if leafy { GRASS } else { material };
                rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, size - if leafy { Vec3::splat(0.08) } else { Vec3::ZERO }, hex(color));
            }
            Look::Low(top) => {
                let (material, color) = theme.map_or((TERRAIN, 0x5fae45), |t| t.hedge);
                let low = b.center.y - b.half.y;
                let leafy = material == TERRAIN && top - low <= FENCE;
                rig.material = if leafy { GRASS } else { material };
                rig.turned(Box, Vec3::Y * ((low + top) / 2.0 - b.center.y), Quat::IDENTITY, size.with_y(top - low) - if leafy { Vec3::splat(0.08) } else { Vec3::ZERO }, hex(color));
            }
            Look::Found => {
                // 물을 먹은 연꽃 자리에서는 발판이 물을 밀어 올리며 솟는다.
                let born = world.notices.iter().find(|n| matches!(n.event, Event::Unseal { .. }) && n.pos == b.center).map_or(1.0, |n| ((world.tick - n.tick) as f32 / 16.0).min(1.0));
                rig.at.y -= 1.4 * (1.0 - born).powi(2);
                devices::lift(&mut rig, b.half, None);
            }
            Look::Secret => {
                // 둘레의 벽과 거의 같지만 돌의 크기와 빛깔이 조금 다르다.
                let (material, color) = theme.map_or((STONE, Vec3::ONE), |t| (t.wall.0, hex(t.wall.1)));
                rig.material = material;
                rig.turned(Box, Vec3::ZERO, Quat::IDENTITY, size, color * 0.86);
                // 벽돌로 막아 버린 옛 문
                rig.material = PLAIN;
                rig.turned(BlindDoor, Vec3::new(0.0, -b.half.y, b.half.z), Quat::IDENTITY, Vec3::new(size.x / 3.4, size.y / 3.95, 1.0), Vec3::splat(0.85));
            }
            // 두레박은 `dangers`가 그린다.
            Look::Mover if world.place().remade() => {}
            Look::Mover => {
                // 매달린 두레박에는 태엽이 없다.
                let hung = world.level.floor.as_ref().is_some_and(|f| f.movers.iter().any(|m| m.block == n && m.group.is_some()));
                devices::lift(&mut rig, b.half, (!hung).then_some(world.tick as f32 * DT));
            }
            // 뿌리가 든 돌은 `glass::rose`가 그린다.
            Look::Sprout if glass::ours(world) => {}
            Look::Sprout => devices::sprout(&mut rig, b.half, b.center.y),
            Look::Sealed(element @ (Element::Wind | Element::Fire)) => {
                devices::seal(&mut rig, element, b.half, world.tick as f32 * DT)
            }
            Look::Sealed(Element::Water) => devices::lotus(&mut rig, world.tick as f32 * DT),
            Look::Barrier if world.place() != Place::Roof && !(world.place() == Place::Keep && world.room() == Some(sim::keep::COURT)) && !glass::ours(world) && world.level.gates.iter().any(|g| g.block == n) => rooms::lattice(out, b),
            Look::Sealed(Element::Earth) | Look::Barrier | Look::Unseen | Look::Stage | Look::Tray | Look::Ghost | Look::Ball(_) => {}
        }
        if outer(b) {
            out[from..].iter_mut().filter(|i| i.material == STONE).for_each(|i| i.form = UNCAST);
        }
    }
}

fn switches(out: &mut Vec<Instance>, world: &World, links: &Links, (t, time): (f32, f32)) {
    for (n, s) in world.level.switches.iter().enumerate() {
        let on = s.on_until >= world.tick.max(1);
        let color = group_color(s.group);
        let life = (links.age(n, t).filter(|_| on), links::waning(world, s, time));
        for at in sim::spots(s, world.solo()) {
            let mut rig = Rig::new(out, at, heading(&world.level, at));
            if let Some(order) = s.order {
                // 순서를 적은 판과 같은 쪽을 보아야 윤곽이 읽힌다.
                if let Some(board) = world.level.boards.iter().find(|b| b.group == s.group) {
                    rig.rot = Quat::from_rotation_arc(Vec3::X, board.across);
                }
                relics(&mut rig, order, Vec3::ZERO, s.on_until > 0, time);
                rig.lucent(GemBezel, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
                continue;
            }
            match s.kind {
                _ if glass::ours(world) => glass::gear(rig.out, world, s, (on, links.age(n, t)), time),
                SwitchKind::Target => rooms::bell(rig.out, at, on, color, time, life),
                // 건너편의 것은 길에 가로지른 줄이라 `roof::machines`가 그린다.
                SwitchKind::Touch if world.place() == Place::Roof && s.group == sim::roof::FAR => {}
                SwitchKind::Touch if world.place() == Place::Roof => {
                    let turned = worn::cranked(links.age(n, t).filter(|_| on).unwrap_or(if on { f32::MAX } else { 0.0 }));
                    worn::winch(rig.out, (VilPost, VilWheel), (at - Vec3::Y * 0.9, roof::heading(at)), (Vec3::new(0.0, 1.05, 0.26), 0.8), (turned, on), time);
                }
                // 둘째 방의 바퀴와 셋째 방의 발걸이는 `roof::gutter`와 `roof::loft`가 그린다.
                SwitchKind::Orb(_) | SwitchKind::Vane if world.place() == Place::Roof && s.group >= sim::roof::gutter::WIND => {}
                SwitchKind::Orb(_) if world.place() == Place::Roof => roof::gear(rig.out, at, on, time),
                SwitchKind::Orb(_) | SwitchKind::Touch if world.place() == Place::Belfry => belfry::gear(rig.out, s, on, time),
                _ if world.place() == Place::Keep => keep::gear(rig.out, world, s, on.then(|| links.age(n, t).unwrap_or(f32::MAX)), time),
                _ if world.place() == Place::Steeple => steeple::gear(rig.out, world, s, on.then(|| links.age(n, t).unwrap_or(f32::MAX)), time),
                // 거중기의 것은 `summit::crane`이 모두 그린다.
                _ if world.place() == Place::Summit => {}
                SwitchKind::Touch => garden::lock(rig.out, s.group, at, on, time),
                SwitchKind::Orb(skill) => {
                    if !on {
                        beacon(rig.out, at.with_y(at.y - 1.4), time);
                        rooms::orb(rig.out, at, ELEMENTS.into_iter().find(|e| e.skill() == skill), time);
                    }
                }
                // 착지 자리의 빛은 바람길을 그릴 때 함께 그린다.
                SwitchKind::Wedge | SwitchKind::Landing => {}
                SwitchKind::Vane | SwitchKind::Basin | SwitchKind::Brazier => spells::switch(rig.out, world, s, at, heading(&world.level, at), color, time, life),
                // 아직 나오지 않은 바닥 위의 발판은 그리지 않는다.
                SwitchKind::Plate if world.level.ground_below(at + Vec3::Y).is_none_or(|g| g.dist > 2.0) => {}
                SwitchKind::Plate if world.place() == Place::Roof => {}
                SwitchKind::Plate => devices::plate(&mut rig, links.eased(n, on, t), color, time),
            }
        }
    }
}

fn puzzles(out: &mut Vec<Instance>, world: &World, (t, time): (f32, f32)) {
    for board in &world.level.boards {
        let mut rig = Rig::new(out, board.pos, Quat::from_rotation_arc(Vec3::X, board.across));
        rig.lucent(SongBoard, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, Vec3::ONE);
        // 왼쪽부터 쏠 순서다. 맞힌 것은 타오른다.
        for order in 0..3 {
            relics(&mut rig, order, Vec3::new((order as f32 - 1.0) * 2.4, 0.0, -0.28), order < world.sequence_done(board.group), time);
        }
        for (x, y) in [(-3.6, -1.24), (-3.4, -1.36), (-1.25, -1.32), (1.15, -1.24), (1.35, -1.38), (3.5, -1.28)] {
            let at = rig.at + rig.rot * Vec3::new(x, y, -0.2);
            fx::flame(rig.out, at, 0.22, 0.9, (x * 10.0) as i32 as u32);
        }
    }
    for c in &world.level.crates {
        let mut pos = c.prev_pos.lerp(c.pos, t);
        if c.held {
            // 1P의 귀와 고글을 덮지 않게 보이는 위치만 올린다.
            pos.y += 0.3;
            // 규칙은 곧바로 머리 위로 옮기지만, 팔이 드는 만큼 따라 올라간다.
            if let Some(n) = world.notices.iter().rev().find(|n| n.event == Event::Heave) {
                pos = pos.lerp(n.pos, 0.75f32.powf((world.tick - n.tick) as f32 + t));
            }
        } else {
            shadow(out, world, pos, 1.2);
            if c.vel.with_y(0.0).length() > 3.0 {
                fx::trail(out, pos, c.vel, (1.1, 2.2), (hex(0xd8cbb4), 0.35), 3);
            }
        }
        let mut rig = Rig::new(out, pos, heading(&world.level, pos));
        rig.turned(IronCrate, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, if c.held { Vec3::splat(0.62) } else { Vec3::ONE });
        devices::inlay(&mut rig, CrateEnamel, Vec3::ZERO, Quat::IDENTITY, Vec3::ONE, group_color(c.group), 0.75);
        // 든 상자는 눈앞에서도 비우지 않고, 놓인 상자는 몸통과 칠보를 함께 비운다.
        let parts = rig.out.len() - 2;
        if c.held { rig.out[parts].form = PRICED } else { rig.out[parts + 1].form = BURNING }
    }
    let aimed = world.players.each_ref().map(|p| p.as_ref().filter(|_| world.can(Skill::Hook)).and_then(|p| world.pick_hook(p.pos, p.facing)));
    for &Hook { pos, group } in &world.level.hooks {
        let state = match group {
            // 매달려 가는 동안에도 고리는 달아 있다.
            _ if world.players.iter().flatten().any(|p| p.hook.is_some_and(|h| h.0 == pos)) => devices::Hold::Aimed,
            _ if aimed.contains(&Some(pos)) => devices::Hold::Aimed,
            Some(g) if !world.level.group_on(g, world.tick) => devices::Hold::Shut(group_color(g)),
            _ => devices::Hold::Ready,
        };
        devices::hook(&mut Rig::new(out, pos, heading(&world.level, pos)), state, time);
    }
    for p in world.players.iter().flatten() {
        let Some((hook, ticks)) = p.hook else { continue };
        let from = p.prev_pos.lerp(p.pos, t);
        // 던진 줄이 뻗어 나가 쇠가 물리는 소리와 함께 닿는다.
        let tip = from.lerp(hook, ((ticks as f32 + t) / punch::LATCH as f32).min(1.0));
        devices::cord(out, CordRope, from, tip, 1.0);
        fx::sprite(out, tip, 0.5, (hex(0xffc23f), 0.9), (0, 0.0, 0.0));
    }
}

/// 3D 점프의 착지점을 읽을 수 있게 발밑에 그림자를 둔다.
pub(crate) fn shadow(out: &mut Vec<Instance>, world: &World, pos: Vec3, size: f32) {
    if let Some(ground) = world.level.ground_below(pos) {
        let size = size * (1.0 - ground.dist * 0.04).max(0.4);
        let at = pos - Vec3::Y * ground.dist + ground.normal * 0.03;
        let rot = Quat::from_rotation_arc(Vec3::Y, ground.normal);
        // 풀과 돌의 무늬가 비치게 옅게 깐다.
        out.push(instance(Cylinder, at, rot, Vec3::new(size, 0.02, size), hex(0x1c1a30).extend(0.5), PLAIN));
        out.last_mut().expect("방금 넣었다").form = SOFT;
    }
}

/// 공을 감싼 비누막. 터지기 전에는 출렁인다.
fn film(out: &mut Vec<Instance>, e: &Enemy, ball: &Orb, curl: f32, t: f32, time: f32) {
    let pos = e.prev_pos.lerp(e.pos, t);
    let ending = 1.0 - (ball.left as f32 / BALL_WARNING as f32).min(1.0);
    // 1초에 두 번 출렁이고, 막은 차츰 얇아진다. 번쩍이지는 않는다.
    let wave = (time * 2.0 * TAU).sin() * if ending > 0.0 { 0.05 + ending * 0.09 } else { 0.012 };
    // 막 잠든 몸의 뻗은 팔다리를 크게 감쌌다가 함께 조여든다.
    let soft = Vec3::new(1.0 + wave, 1.0 - wave, 1.0 + wave) * (1.0 + 0.7 * (1.0 - curl));
    let tint = hex(0xa8e6ff);
    let middle = pos + Vec3::Y * FILM_RISE;
    out.push(instance(Globe, middle, Quat::IDENTITY, soft * FILM * 2.0, tint.extend(0.26 - ending * 0.12), BUBBLE));
    // 막에 고루 붙은 빛이 함께 돌아 구르는 것을 보여 준다.
    let turn = ball.prev_turn.slerp(ball.turn, t);
    for i in 0..7 {
        let up = 1.0 - (i as f32 + 0.5) * 2.0 / 7.0;
        let at = turn * Quat::from_rotation_y(i as f32 * 2.4) * Vec3::new((1.0 - up * up).sqrt(), up, 0.0);
        out.push(instance(Ball, middle + at * soft * (FILM - 0.04), Quat::IDENTITY, Vec3::splat(0.1), hex(WHITE).extend(0.7), GLOW));
    }
}

/// 몸이 보는 쪽. 공을 밀 때는 스틱이 아니라 공을 본다.
fn turned(p: &Player, look: &crate::anim::Look) -> Quat {
    facing(p.sliding.map_or(p.facing * (1.0 - look.push.length()) + look.push, |n| -n))
}

/// 두 틱 사이의 `t`에서 `i`번째 사람의 몸을 세우는 행렬. 구르고 눕고 도는 것까지 들어 있다.
/// `p`의 몸을 `feet`에 세운 것. 하던 재주는 지운다.
fn stood(p: &Player, feet: Vec3, facing: Vec3, speed: f32) -> Player {
    let at = feet + Vec3::Y * sim::RADIUS;
    let mut body = p.clone();
    (body.pos, body.prev_pos, body.vel, body.facing, body.ground) = (at, at, facing * speed, facing, Some(Vec3::Y));
    (body.dash, body.launched, body.pounding, body.sliding, body.hook) = (0, 0, false, None, None);
    (body.flip, body.stomp, body.rolling, body.gliding, body.special) = (0, 0, false, false, if p.special == sim::Special::Glide { sim::Special::Strength } else { sim::Special::Glide });
    body
}

/// 혼자일 때 방이 곁에 세운 짝의 번호와 몸.
pub fn mate(world: &World) -> Option<(usize, Player)> {
    let stand = world.shade()?;
    let i = world.players.iter().position(Option::is_none)?;
    let speed = if stand.pose == sim::folk::Pose::Walk { 6.0 } else { 0.0 };
    Some((i, stood(world.players[1 - i].as_ref()?, stand.feet, stand.facing, speed)))
}

pub fn posture(world: &World, (i, p): (usize, &Player), t: f32, look: &crate::anim::Look) -> Mat4 {
    let time = (world.tick as f32 + t) * DT;
    let mut rot = Quat::IDENTITY;
    let cat = look.beast && i == 0;
    if cat {
        // 네 발로 달리므로 구르거나 기울지 않는다.
    } else if let Some(g) = p.grind.filter(|g| g.on || g.flip != [0.0; 2]) {
        // 비탈을 따라 눕고 옆으로 선다. 옆 가닥으로는 그쪽으로 한 바퀴 돌며 넘어간다.
        let slope = world.trip().map_or(0.0, |t| t.course.way(t.far).y.asin()).clamp(-0.8, 0.8);
        rot *= Quat::from_rotation_x(slope) * Quat::from_rotation_z(-0.4 * g.lean + TAU * (g.flip[0] + (g.flip[1] - g.flip[0]) * t)) * Quat::from_rotation_y(0.85);
    } else if p.sliding.is_some() {
        // 손과 발이 벽에 닿아 있다.
    } else if p.kicking() {
        rot *= Quat::from_rotation_x(-0.7);
    } else if p.ride.is_some() {
        // 공 위에서 기우뚱거린다.
        rot *= Quat::from_rotation_z((time * 5.0).sin() * 0.09) * Quat::from_rotation_x((time * 3.3).sin() * 0.05);
    } else if p.rolling {
        rot *= Quat::from_rotation_x(-time * p.speed() / RADIUS);
    } else if p.flip > 0 {
        // 웅크린 가운데가 가장 빠르고, 몸을 펴면서 느려진다.
        let part = 1.0 - (p.flip as f32 - t).max(0.0) / FLIP_TICKS as f32;
        rot *= Quat::from_rotation_x(-TAU * (1.0 - (1.0 - part).powf(1.9)));
    } else if p.gliding {
        // 배를 아래로 하고 바람에 흔들린다.
        rot *= Quat::from_rotation_z((time * 2.6).sin() * 0.10) * Quat::from_rotation_x(-1.05 + (time * 3.7).sin() * 0.05);
    } else if p.hook.is_some() {
        rot *= Quat::from_rotation_x(-0.8);
    } else if p.dash > 0 {
        rot *= Quat::from_rotation_x(-0.45);
    }
    look.stand(p.prev_pos.lerp(p.pos, t), turned(p, look), rot)
}

/// 1P와 2P. 구르거나 활공하면 고양이와 새로 변신한다. 모형과 뼈대는 `assets/wanderers.py`와 `assets/heroes.py`가 만든다.
/// 공격이 나올 자리를 돌려준다.
fn player(
    out: &mut Vec<Instance>,
    bones: &mut Vec<Mat4>,
    world: &World,
    (i, p): (usize, &Player),
    t: f32,
    cast: &Cast,
    (animator, form, lanterns): (&Animator, &Form, &[Lantern; 2]),
) -> Vec3 {
    let pos = p.prev_pos.lerp(p.pos, t);
    let time = (world.tick as f32 + t) * DT;
    shadow(out, world, pos, 1.1);
    let look = animator.look(cast, t);
    let face = turned(p, &look);
    if p.dash > 0 || p.launched > 0 {
        // 대시와 튀어 나가기가 끄는 빛.
        let color = hex(if p.dash > 0 { 0xffe14d } else { 0x6ff2ff });
        let back = -p.vel.normalize_or(p.facing);
        // 짧게 뻗어 나왔다가 힘이 다하는 만큼 스러진다.
        let left = if p.dash > 0 { p.dash as f32 / DASH_TICKS as f32 } else { p.launched as f32 / 25.0 };
        let grown = if p.dash > 0 { (((DASH_TICKS - p.dash) as f32 + t) / 2.0).clamp(0.3, 1.0) } else { 1.0 };
        // 카메라가 뒤에 있으므로 캐릭터를 가리지 않게 양옆에 그린다.
        for (n, side) in [-0.8, 0.8].into_iter().enumerate() {
            for (wide, long) in [(0.7, 4.4), (0.35, 3.2)] {
                fx::trail(out, pos + face * Vec3::X * side, -back, (wide, long * grown * (0.4 + 0.6 * left)), (color, left.sqrt()), n as u32 * 90);
            }
        }
        for i in 0..8 {
            let far = (time * 2.2 + i as f32 / 8.0).fract();
            let side = Vec3::new(random(i) - 0.5, random(i + 20) - 0.5, random(i + 40) - 0.5) * 1.8;
            fx::sprite(out, pos + back * (0.5 + far * 4.0) + side, 0.3, (color, (1.0 - far) * left.sqrt()), (1, 0.0, 0.0));
        }
    }
    if p.pounding || p.hook.is_some_and(|h| h.1 >= punch::LATCH) {
        // 내리꽂히거나 줄에 끌려가는 몸의 양옆으로 바람이 갈린다.
        let (color, wide, long) = if p.pounding { (0xffc890, 0.6, 4.6) } else { (0xffc23f, 0.3, 3.4) };
        for (n, side) in [-0.55, 0.55].into_iter().enumerate() {
            fx::trail(out, pos + face * Vec3::X * side, p.vel, (wide, long), (hex(color), 0.8), n as u32 * 90 + 40);
        }
    }
    if let Some(n) = p.sliding {
        // 벽을 쓸고 내려가는 손과 발에서 돌가루가 인다.
        for k in 0..3 {
            let part = (time * 2.6 + k as f32 / 3.0).fract();
            let across = n.cross(Vec3::Y) * (k as f32 - 1.0) * 0.3;
            fx::puff(out, pos - n * (RADIUS - 0.08) + across + Vec3::Y * (part * 1.1 - 0.3), 0.5, hex(0x8c8074), (k, part));
        }
    }
    for &(kind, at, size, age) in animator.steps() {
        fx::step(out, (kind, at, size, age + t));
    }
    if let Some((at, size, age)) = animator.marks().2 {
        fx::slam(out, at, size, age + t);
    }
    let part = form.part(t);
    let model = posture(world, (i, p), t, &look);
    let first = bones.len() as u32 + 1;
    bones.extend(&look.bones);
    let shape = [[One, Cat], [Two, Bird]][i][usize::from(look.beast)];
    let skeleton = if look.beast { &cast.beast } else { &cast.kid };
    let body = Body { form, part, skeleton, look: &look, shape, model, bones: first, vel: p.vel, time };
    let ground = world.level.ground_below(pos).filter(|g| g.dist < 3.0).map_or(RADIUS, |g| g.dist);
    body.change(out, pos - Vec3::Y * ground);
    // 동물이거나 두 손을 쓰는 동안에는 무기를 쥐지 않는다. 1P의 검은 그때 칼집에 있다.
    let busy = look.beast || look.palms || p.hook.is_some() || (i == 0 && world.level.crates.iter().any(|c| c.held));
    // 상에 앉으면 무기를 내려놓는다.
    let held = (!animator.sit && (!busy || i == 0 && !look.beast)).then(|| model * skeleton.weapon(&look));
    let held = if animator.slung && i == 1 { Some(model * skeleton.slung(&look.bones)) } else { held };
    // 몸이 도는 동안에는 공격이 무기를 따라 돌지 않게 몸 가운데서 나온다.
    let spinning = p.rolling || p.flip > 0 || p.grind.is_some_and(|g| g.flip != [0.0; 2]);
    let ring = held.filter(|_| !spinning && !busy).map_or(pos, |held| animator.mouth().map_or(held.transform_point3(RING), |at| pos + face * at));
    // 맞은 순간에는 붉게 달아오르고, 그 뒤 무적인 동안 깜박인다.
    let paused = world.paused();
    let struck = p.invulnerable + 12 > sim::INVULNERABLE_TICKS && p.stun > 0;
    if p.active() && !paused && !struck && p.invulnerable / 4 % 2 == 1 {
        return ring;
    }
    let first = out.len();
    body.wear(out);
    for (k, lantern) in lanterns.iter().enumerate().filter(|&(k, _)| lantern::wearer(world, k) == Some(i)) {
        lantern.draw(out, bones, (i, k), &cast.kid, model, (&look, t, world.wick(k)));
    }
    // 짝의 등에 씌울 덮개는 제 등이 있던 걸이에 걸려 있다.
    lanterns[i].draw_sling(out, bones, (i, i), &cast.kid, model, (&look, t));
    if struck {
        out[first..].iter_mut().filter(|i| i.material == HERO).for_each(|i| i.color = Vec4::new(9.0, 0.6, 0.45, 1.0));
    }
    if let Some(held) = held {
        let first = out.len();
        crate::arms::arm(out, Vec3::ZERO, Quat::IDENTITY, i, world.heroes[i].weapon);
        out[first..].iter_mut().for_each(|part| part.model = held * part.model);
    }
    let (path, life, _) = animator.marks();
    fx::slash(out, path, ((1.0 - t) * anim::PATH as f32, life), world.worn(i), i == 1);
    // 구른 발밑에서 퍼지는 먼지
    let dust = ((STOMP_TICKS - p.stomp) as f32 + t - STOMP_HIT as f32) / (STOMP_TICKS - STOMP_HIT) as f32;
    if p.stomp > 0 && p.ground.is_some() && (0.0..1.0).contains(&dust) {
        let foot = pos + face * Vec3::new(0.12, 0.08 - RADIUS, -0.12);
        for k in 0..8 {
            let way = Quat::from_rotation_y(k as f32 * TAU / 8.0) * Vec3::X;
            let at = foot + way * (0.2 + 0.6 * dust.sqrt()) + Vec3::Y * 0.15 * dust;
            fx::puff(out, at, 0.55, hex(0xf3e6c4), (k, dust));
        }
    }
    // 변신하는 순간 몸을 감싸며 퍼지는 연기.
    let puff = (look.change * PI).sin();
    if puff > 0.01 {
        let color = hex([0xd8f07a, 0xa9dcff][i]);
        fx::sprite(out, pos + Vec3::Y * 0.3, 3.0, (color, 0.7 * puff), (0, 0.0, 0.0));
        for k in 0..9 {
            let turn = Quat::from_rotation_y(k as f32 * 2.4 + look.change * 2.0);
            let at = pos + turn * Vec3::new(0.35 + 0.55 * look.change, 0.15 + (k % 3) as f32 * 0.35, 0.0);
            fx::puff(out, at, 1.1 * puff, color, (k, look.change * 0.8));
            fx::sprite(out, at + Vec3::Y * look.change * 0.5, 0.3, (color, puff), (1, 0.0, 0.0));
        }
    }
    ring
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::works::FLOORS;

    /// 한 방에서 함께 보이는 장치의 색은 적록을 가리기 어려운 눈에도 갈린다.
    #[test]
    fn groups_sharing_a_room_look_apart() {
        // 녹색약의 눈에 비치는 빛깔(Machado 2009)
        let seen = |c: Vec3| Vec3::new(c.dot(Vec3::new(0.367, 0.861, -0.228)), c.dot(Vec3::new(0.280, 0.673, 0.047)), c.dot(Vec3::new(-0.012, 0.043, 0.969)));
        let mut pairs = 0;
        for place in FLOORS {
            let level = sim::level::Level::of(place);
            let floor = level.floor.as_ref().expect("층");
            let shown: Vec<(usize, usize)> = level.switches.iter().filter(|s| s.order.is_none() && !matches!(s.kind, SwitchKind::Orb(_) | SwitchKind::Landing | SwitchKind::Wedge | SwitchKind::Touch)).map(|s| (floor.room(s.pos), s.group % 11)).collect();
            for (n, &(room, a)) in shown.iter().enumerate() {
                for &(_, b) in shown[..n].iter().filter(|o| o.0 == room && o.1 != a) {
                    let (a, b) = (group_color(a), group_color(b));
                    pairs += 1;
                    assert!(a.distance(b) > 0.08 && seen(a).distance(seen(b)) > 0.08, "{place:?} {room} {a} {b}");
                }
            }
        }
        assert!(pairs > 0);
    }

    /// 유리홀의 쐐기와 물통과 자라는 돌은 방의 파일만 그린다. 옛 종과 연잎이 섞이지 않는다.
    #[test]
    fn the_glass_rooms_draw_their_own_devices() {
        let mut world = World::new(Level::of(Place::Glass));
        world.join(0);
        assert!(glass::ours(&world));
        world.level.switches.truncate(1);
        for kind in [SwitchKind::Target, SwitchKind::Basin] {
            world.level.switches[0].kind = kind;
            let mut out = vec![];
            switches(&mut out, &world, &Links::default(), (0.0, 0.0));
            assert!(out.is_empty(), "{kind:?}");
        }
        world.level.blocks.truncate(1);
        world.level.blocks[0].look = Look::Sprout;
        let mut out = vec![];
        blocks(&mut out, &world, &Links::default());
        assert!(out.is_empty());
    }

    /// 둥근 방의 벽에 붙은 것은 남고, 다른 방의 것은 보이지 않는다.
    #[test]
    fn round_halls_keep_what_stands_at_their_walls() {
        let kept = |place: Place, room: usize, past: f32| {
            let level = Level::of(place);
            let east = level.floor.as_ref().unwrap().span(room)[1];
            let mut out = vec![instance(Box, Vec3::X * (east + past), Quat::IDENTITY, Vec3::ONE, Vec4::ONE, PLAIN)];
            only(&mut out, &level, Some(room));
            out.len() == 1
        };
        // 새 층은 벽을 30m 물려 세우고, 유리홀만 옆방의 등이 보이지 않게 바싹 자른다.
        assert!(FLOORS.into_iter().filter(|p| *p != Place::Glass).all(|p| kept(p, 0, 25.0) && !kept(p, 0, 40.0)) && !kept(Place::Glass, 0, 4.0));
        assert!(kept(Place::Throne, 3, 25.0) && !kept(Place::Throne, 3, 40.0) && !kept(Place::Clock, 1, 2.0));
    }

    /// 바닥을 훑는 고리는 맞는 곳이면 어디서나 보이고, 땅이 없는 곳에는 그리지 않는다.
    #[test]
    fn rings_show_wherever_there_is_ground() {
        for (place, look) in [(Place::Belfry, Danger::Cog), (Place::Glass, Danger::Shard), (Place::Keep, Danger::Wind), (Place::Steeple, Danger::Leaf), (Place::Roof, Danger::Wind)] {
            let level = Level::of(place);
            let stage = &level.floor.as_ref().unwrap().stage;
            let at = stage.center.unwrap_or(level.floor.as_ref().unwrap().boss.as_ref().unwrap().home);
            let ring = |size| {
                let h = Hazard { kind: HazardKind::Ring, pos: at, prev_pos: at, vel: Vec3::ZERO, size, grow: 8.0, ticks: 60, life: 200, way: Vec3::ZERO, turn: 0.0, wait: 0, reach: 1.0 };
                let mut out = vec![];
                wave(&mut out, &h, at, look, 0xffffff, stage);
                out.iter().map(|i| (i.model.w_axis.z - at.z).abs()).fold(0.0, f32::max)
            };
            assert!(ring(12.0) > 11.0, "{place:?} {}", ring(12.0));
            assert_eq!(ring(60.0), 0.0, "{place:?}");
        }
    }
}
