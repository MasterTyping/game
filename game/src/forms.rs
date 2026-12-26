//! 원소의 옷. 들고 있는 원소에 따라 겉모습이 바뀌고, 바뀔 때 빛이 몸을 감싼다. 규칙(`sim`)에는 영향을 주지 않는다.

use glam::{EulerRot, Mat3, Mat4, Quat, Vec3, Vec4};
use sim::World;
use sim::rpg::{Element, WEAPONS};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::anim::{Look, Skeleton};
use crate::models::{hex, random};
use crate::render::{AURA, FIN, FLAME, GLOW, HERO, Instance, PILLAR, PLAIN, RIBBON, RUNE, SPRITE};
use crate::shapes::Shape::{self, *};

/// 변신 연출의 길이(틱).
pub const CHANGE_TICKS: u32 = 80;
/// 원소를 벗을 때는 짧고 차분하다.
const REST_TICKS: u32 = 48;
/// 고리를 빠르게 돌리는 동안 옷을 갈아입지 않게, 이만큼 머물러야 바뀐다.
const SETTLE_TICKS: u32 = 12;
/// 원소 스킬을 고르면 놀이를 가리지 않게 빨리 갈아입는다.
const QUICK_TICKS: u32 = 24;

/// 원소를 나타내는 색. 화면, 옷, 빛이 모두 이 색을 쓴다.
pub fn color(element: Option<Element>) -> u32 {
    match element {
        None => 0xffe9a8,
        Some(Element::Earth) => 0xc4cc3e,
        Some(Element::Wind) => 0x7ff0c8,
        Some(Element::Fire) => 0xff6a2a,
        Some(Element::Water) => 0x3fa9ff,
    }
}

pub fn name(element: Element) -> &'static str {
    match element {
        Element::Earth => "흙",
        Element::Wind => "바람",
        Element::Fire => "불",
        Element::Water => "물",
    }
}

/// 입을 옷. 원소 스킬을 쓰는 곳에서는 고른 원소이고, 나머지에서는 대롱의 원소다.
pub fn worn(world: &World, i: usize) -> Option<Element> {
    world.element(i).or(WEAPONS[world.heroes[i].weapon].bubble.element)
}

/// 한 사람이 입고 있는 옷.
#[derive(Clone, Copy, Default)]
pub struct Form {
    pub old: Option<Element>,
    pub now: Option<Element>,
    want: Option<Element>,
    wait: u32,
    quick: bool,
    /// 갈아입기 시작한 뒤 흐른 틱.
    pub age: Option<u32>,
}

impl Form {
    /// 연출 없이 바로 입는다. 층을 옮기거나 저장한 것을 이어 할 때 쓴다.
    pub fn wearing(now: Option<Element>) -> Self {
        Self { old: now, now, want: now, ..Self::default() }
    }

    /// 대화로 멈춘 동안에도 부른다. 이번 틱에 갈아입기 시작했으면 `true`.
    /// `quick`이면 스킬로 고른 것이라 곧바로 갈아입고, 아니면 `choosing`인 동안 고리를 놓을 때까지 기다린다.
    pub fn tick(&mut self, want: Option<Element>, quick: bool, choosing: bool) -> bool {
        self.age = self.age.map(|a| a + 1).filter(|a| *a < self.length());
        self.wait = if want == self.want && (quick || !choosing) { self.wait + 1 } else { 0 };
        self.want = want;
        if want == self.now || self.wait < if quick { 1 } else { SETTLE_TICKS } || self.age.is_some() {
            return false;
        }
        (self.old, self.now, self.age, self.quick) = (self.now, want, Some(0), quick);
        true
    }

    fn length(&self) -> u32 {
        if self.quick { QUICK_TICKS } else if self.now.is_some() { CHANGE_TICKS } else { REST_TICKS }
    }

    pub fn quick(&self) -> bool {
        self.quick
    }

    /// 연출이 얼마나 지났는지(0~1). 갈아입는 중이 아니면 없다.
    pub fn part(&self, t: f32) -> Option<f32> {
        self.age.map(|a| ((a as f32 + t) / self.length() as f32).min(1.0))
    }

    /// 지금 보이는 옷. 빛이 가장 밝은 절반에서 바뀐다.
    pub fn shown(&self) -> Option<Element> {
        if self.age.is_some_and(|a| a < self.length() / 2) { self.old } else { self.now }
    }
}

/// 셰이더가 쓰는 원소 번호.
fn code(element: Option<Element>) -> u32 {
    element.map_or(0, |e| e as u32 + 1)
}

/// `Instance::form`에 담는 값. `part`는 0~1, `seed`는 0~255다.
pub(crate) fn pack(element: Option<Element>, kind: u32, seed: u32, part: f32) -> u32 {
    code(element) | kind << 4 | (seed & 255) << 8 | ((part.clamp(0.0, 1.0) * 65535.0) as u32) << 16
}

/// 원소 대신 `Instance::color`의 색으로 빛나게 한다.
pub(crate) fn tinted(kind: u32, seed: u32, part: f32) -> u32 {
    5 | pack(None, kind, seed, part)
}

/// 0에서 1로 부드럽게 오른다.
fn ease(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 캐릭터 하나를 그리는 데 쓰는 것.
pub struct Body<'a> {
    pub form: &'a Form,
    /// 연출이 지난 정도. `Form::part`의 값이다.
    pub part: Option<f32>,
    pub skeleton: &'a Skeleton,
    pub look: &'a Look,
    pub shape: Shape,
    pub model: Mat4,
    /// `Frame::bones`에서 첫 뼈의 자리 + 1.
    pub bones: u32,
    pub vel: Vec3,
    pub time: f32,
}

/// 부품을 붙이는 자리. 기본 자세의 좌표다.
struct Spot {
    joint: &'static str,
    at: Vec3,
    /// 몸에서 바깥쪽이 +z, 머리 쪽이 +y가 되게 돌린다.
    turn: Quat,
    size: f32,
}

struct Spots {
    head: Spot,
    back: Spot,
    waist: Spot,
    arms: [Spot; 2],
}

fn spots(shape: Shape) -> Spots {
    let spot = |joint, at: [f32; 3], turn, size| Spot { joint, at: at.into(), turn, size };
    let none = Quat::IDENTITY;
    match shape {
        // 네발로 선 고양이는 등이 위를 본다.
        Cat => {
            let lying = Quat::from_rotation_x(-FRAC_PI_2);
            Spots {
                head: spot("Head", [0.0, 0.40, -0.36], none, 0.62),
                back: spot("Chest", [0.0, 0.20, -0.02], lying, 0.75),
                waist: spot("Hips", [0.0, 0.05, 0.22], lying, 0.62),
                arms: [spot("ArmL", [-0.14, 0.12, -0.18], none, 0.6), spot("ArmR", [0.14, 0.12, -0.18], none, 0.6)],
            }
        }
        Bird => Spots {
            head: spot("Head", [0.0, 0.72, -0.06], none, 0.9),
            back: spot("Chest", [0.0, 0.10, 0.14], none, 0.9),
            waist: spot("Hips", [0.0, -0.14, -0.04], none, 0.95),
            arms: [spot("ArmL", [-0.30, 0.16, 0.0], none, 0.8), spot("ArmR", [0.30, 0.16, 0.0], none, 0.8)],
        },
        _ => Spots {
            head: spot("Head", [0.0, 0.86, 0.02], none, 0.52),
            back: spot("Chest", [0.0, 0.50, 0.09], none, 0.7),
            waist: spot("Hips", [0.0, 0.24, 0.0], none, 0.72),
            arms: [spot("Chest", [-0.12, 0.60, 0.0], none, 0.55), spot("Chest", [0.12, 0.60, 0.0], none, 0.55)],
        },
    }
}

/// 한 자리를 기준으로 부품을 붙인다.
struct Pin<'a> {
    out: &'a mut Vec<Instance>,
    frame: Mat4,
    /// 옷이 돋아난 정도.
    grow: f32,
}

impl Pin<'_> {
    fn put(&mut self, shape: Shape, at: Vec3, turn: Quat, size: Vec3, color: Vec3, (material, form): (u32, u32)) {
        let model = self.frame * Mat4::from_scale_rotation_translation(size * self.grow, turn, at * (0.4 + 0.6 * self.grow));
        // 불꽃의 끝은 비쳐 보인다. 1보다 작아야 불투명한 것 뒤에 그린다.
        let cover = if material == FLAME { 0.99 } else { 1.0 };
        self.out.push(Instance { model, color: color.extend(cover), material, shape: shape as u32, bones: 0, form });
    }

    /// 뿌리가 `at`에 있는 꽃잎. `turn`이 끝의 방향(+y)을 정한다.
    fn petal(&mut self, at: Vec3, turn: Quat, size: Vec3, color: Vec3, look: (u32, u32)) {
        self.put(Petal, at + turn * Vec3::Y * size.y * 0.5 * self.grow, turn, size, color, look);
    }
}

impl Body<'_> {
    /// 갈아입기 전의 옷은 줄어들고 새 옷은 튀어 오르며 돋아난다.
    fn grow(&self) -> f32 {
        let Some(part) = self.part else { return 1.0 };
        if part < 0.5 {
            return 1.0 - ease(0.15, 0.4, part);
        }
        let t = (((part - 0.54) / 0.28).clamp(0.0, 1.0)) - 1.0;
        1.0 + 2.9 * t * t * t + 1.9 * t * t
    }

    fn pin<'a>(&self, out: &'a mut Vec<Instance>, spot: &Spot) -> Pin<'a> {
        let bone = self.look.bones[self.skeleton.joint(spot.joint)];
        let frame = self.model * bone * Mat4::from_scale_rotation_translation(Vec3::splat(spot.size), spot.turn, spot.at);
        Pin { out, frame, grow: self.grow() }
    }

    fn sprite(&self, out: &mut Vec<Instance>, element: Option<Element>, at: Vec3, size: f32, (kind, roll): (u32, f32), light: f32) {
        let seed = (roll / TAU).rem_euclid(1.0) * 256.0;
        self.light(out, Box, at, Vec3::splat(size), light, (SPRITE, pack(element, kind, seed as u32, 0.0)));
    }

    fn light(&self, out: &mut Vec<Instance>, shape: Shape, at: Vec3, size: Vec3, light: f32, (material, form): (u32, u32)) {
        let model = Mat4::from_scale_rotation_translation(size, Quat::IDENTITY, at);
        out.push(Instance { model, color: Vec4::new(1.0, 1.0, 1.0, light), material, shape: shape as u32, bones: 0, form });
    }

    /// 물든 몸과, 몸에 붙은 원소의 옷.
    pub fn wear(&self, out: &mut Vec<Instance>) {
        let element = self.form.shown();
        let kind = match self.shape {
            Cat => 1,
            Bird => 2,
            _ => 0,
        };
        // 0은 연출이 없다는 뜻이다.
        let part = self.part.map_or(0.0, |p| p.max(0.001));
        // 멀리서 두르는 윤곽의 빛깔은 누구인지를 따른다.
        let second = u32::from(matches!(self.shape, Two | Bird)) << 4;
        let form = pack(element, kind, code(self.form.now) | second, part);
        out.push(Instance { model: self.model, color: Vec4::ONE, material: HERO, shape: self.shape as u32, bones: self.bones, form });
        if self.grow() < 0.01 {
            return;
        }
        match element {
            None => {}
            Some(Element::Earth) => self.earth(out),
            Some(Element::Wind) => self.wind(out),
            Some(Element::Fire) => self.fire(out),
            Some(Element::Water) => self.water(out),
        }
    }

    /// 바위 어깨와 돌판 치마, 몸에 돋은 호박 수정, 머리의 새싹, 몸을 도는 돌.
    fn earth(&self, out: &mut Vec<Instance>) {
        let Spots { head, back, waist, arms } = spots(self.shape);
        let (look, lit) = ((PLAIN, 0), (GLOW, 0));
        // 풀과 돌벽 앞에서 묻히지 않게 바탕은 아주 어둡고 수정은 아주 밝다.
        let (rock, dark, amber, leaf) = (hex(0x5e4032), hex(0x38241e), hex(0xc8741c), hex(0x5f7034));
        for (arm, side) in arms.iter().zip([-1.0, 1.0]) {
            let mut pin = self.pin(out, arm);
            let lean = Quat::from_rotation_z(-side * 0.5);
            pin.put(Rock, Vec3::new(side * 0.10, 0.03, 0.0), lean, Vec3::new(0.38, 0.32, 0.38), rock, look);
            pin.put(Rock, Vec3::new(side * 0.04, 0.12, 0.10), Quat::from_rotation_y(1.0), Vec3::new(0.22, 0.22, 0.20), dark, look);
            for (x, z, turn, long) in [(0.10, -0.03, 0.35, 0.34), (0.19, 0.04, 0.95, 0.27), (0.13, -0.13, 0.7, 0.21)] {
                pin.put(Rock, Vec3::new(side * x, 0.17, z), Quat::from_rotation_z(-side * turn), Vec3::new(0.12, long, 0.12), amber, lit);
            }
        }
        let mut pin = self.pin(out, &waist);
        for i in 0..8 {
            let around = Quat::from_rotation_y(i as f32 * TAU / 8.0);
            let hang = around * Quat::from_rotation_x(PI - 0.55 + (self.time * 2.0 + i as f32).sin() * 0.04);
            let (color, long) = if i % 2 == 0 { (rock, 0.32) } else { (amber * 0.8, 0.25) };
            pin.petal(around * Vec3::new(0.0, 0.08, 0.19), hang, Vec3::new(0.30, long, 0.30), color, look);
        }
        let mut pin = self.pin(out, &head);
        let sway = Quat::from_rotation_z((self.time * 2.3).sin() * 0.10);
        let top = Vec3::new(0.0, 0.33, 0.0);
        pin.put(Cylinder, top + sway * Vec3::Y * 0.08, sway, Vec3::new(0.05, 0.22, 0.05), hex(0x5d8c2e), look);
        for (turn, long) in [(-0.95, 0.34), (0.85, 0.40)] {
            pin.petal(top + sway * Vec3::Y * 0.17, sway * Quat::from_euler(EulerRot::YXZ, 0.25, -0.15, turn), Vec3::new(0.30, long, 0.5), leaf, look);
        }
        // 머리 양옆에 박힌 돌과 수정.
        for side in [-1.0, 1.0] {
            pin.put(Rock, Vec3::new(side * 0.32, 0.13, 0.06), Quat::from_rotation_z(-side * 0.8), Vec3::new(0.18, 0.20, 0.20), rock, look);
            pin.put(Rock, Vec3::new(side * 0.38, 0.20, 0.06), Quat::from_rotation_z(-side * 0.8), Vec3::new(0.10, 0.26, 0.10), amber, lit);
        }
        let mut pin = self.pin(out, &back);
        for (x, y, size) in [(-0.10, 0.02, 0.20), (0.09, 0.05, 0.24), (0.0, -0.13, 0.19)] {
            pin.put(Rock, Vec3::new(x, y, 0.05), Quat::from_rotation_x(1.3), Vec3::new(size, size * 1.3, size), rock, look);
            pin.put(Rock, Vec3::new(x, y + 0.03, 0.17), Quat::from_rotation_x(0.9), Vec3::new(0.10, size * 1.3, 0.10), amber, lit);
        }
        let (middle, grow) = (self.middle(), self.grow());
        for i in 0..5 {
            let turn = self.time * 1.5 + i as f32 * TAU / 5.0;
            let at = middle + Vec3::new(turn.cos() * 0.95, (turn * 2.0 + i as f32).sin() * 0.16 - 0.15, turn.sin() * 0.95) * (0.3 + 0.7 * grow);
            let spin = Quat::from_euler(EulerRot::YXZ, self.time * 2.0 + i as f32, i as f32, 0.0);
            let size = grow * (0.14 + 0.05 * (i % 3) as f32);
            let (color, material) = if i % 2 == 0 { (rock, PLAIN) } else { (amber, GLOW) };
            out.push(crate::models::instance(Rock, at, spin, Vec3::new(size, size * 1.15, size), color.extend(1.0), material));
        }
    }

    /// 깃털 날개와 나부끼는 목도리, 발밑의 소용돌이.
    fn wind(&self, out: &mut Vec<Instance>) {
        let Spots { head, back, .. } = spots(self.shape);
        let grow = self.grow();
        // 바람길에서는 둘 다 바람빛에 물들므로, 깃 끝은 저마다의 색으로 갈라 멀리서도 누구인지 보인다.
        let (white, [mint, deep]) = (hex(0xa9bdb8), if matches!(self.shape, One | Cat) { [0xb8803c, 0x7a4416] } else { [0x6f97b0, 0x2a5a86] }.map(hex));
        // 새는 제 날개가 있으므로 작게 단다.
        let wide = if self.shape == Bird { 0.6 } else { 1.0 };
        let mut pin = self.pin(out, &back);
        let flap = (self.time * if self.vel.y.abs() > 2.0 { 16.0 } else { 4.0 }).sin();
        for side in [-1.0, 1.0] {
            let wing = Quat::from_rotation_y(side * (-0.38 + 0.20 * flap));
            for i in 0..6 {
                let i = i as f32;
                let turn = wing * Quat::from_rotation_z(-side * (0.55 + i * 0.30 + 0.06 * flap));
                let long = [0.62, 0.86, 0.84, 0.70, 0.54, 0.40][i as usize] * wide;
                let root = Vec3::new(side * 0.06, 0.06 - i * 0.025, 0.05 + i * 0.012);
                pin.petal(root, turn, Vec3::new(0.27, long, 0.35), if i % 2.0 == 0.0 { white } else { mint }, (GLOW, 0));
                // 뿌리를 덮는 짧은 깃.
                pin.petal(root + wing * Vec3::Z * 0.035, turn, Vec3::new(0.22, long * 0.5, 0.4), if i % 2.0 == 0.0 { deep } else { white }, (GLOW, 0));
            }
        }
        let mut pin = self.pin(out, &head);
        for side in [-1.0, 1.0] {
            for i in 0..3 {
                let i = i as f32;
                let turn = Quat::from_euler(EulerRot::YXZ, side * 0.5, 0.75, -side * (0.95 - i * 0.38));
                pin.petal(Vec3::new(side * 0.34, 0.02 + i * 0.05, 0.02), turn, Vec3::new(0.17, 0.44 - i * 0.06, 0.3), if i == 1.0 { mint } else { white }, (GLOW, 0));
            }
        }
        // 두 갈래 목도리. 달리면 뒤로 뻗고 서 있으면 늘어진다.
        let neck = self.frame(&back).transform_point3(Vec3::new(0.0, 0.10, 0.06));
        let behind = self.model.transform_vector3(Vec3::Z).normalize_or(Vec3::Z);
        let flow = (behind * 1.6 - self.vel * 0.45 - Vec3::Y * 0.5).normalize_or(behind);
        let across = Vec3::Y.cross(flow).normalize_or(Vec3::X);
        let turn = Quat::from_mat3(&Mat3::from_cols(across, flow, across.cross(flow)));
        for (side, long) in [(-1.0, 1.05), (1.0, 1.35)] {
            let turn = turn * Quat::from_rotation_z(side * -0.16);
            let model = Mat4::from_scale_rotation_translation(Vec3::new(0.32, long, 0.3) * grow, turn, neck + turn * Vec3::Y * long * 0.5 * grow);
            let form = pack(self.form.shown(), 0, if side > 0.0 { 40 } else { 0 }, 0.0);
            out.push(Instance { model, color: Vec4::ONE, material: FIN, shape: Petal as u32, bones: 0, form });
        }
        let feet = self.middle() - Vec3::Y * 0.42;
        self.light(out, Ball, feet, Vec3::new(1.7, 0.55, 1.7) * grow, 0.8, (RIBBON, pack(self.form.shown(), 3, 0, 0.0)));
        for i in 0..3 {
            let life = (self.time * 0.5 + i as f32 / 3.0).fract();
            let turn = i as f32 * 2.1 + self.time * 1.6;
            let at = self.middle() + Vec3::new(turn.cos() * 0.75, life * 1.5 - 0.5, turn.sin() * 0.75) - self.vel * life * 0.12;
            self.sprite(out, self.form.shown(), at, 0.26, (3, turn * 1.3), (life * PI).sin() * grow);
        }
    }

    /// 불꽃 갈기와 어깨의 불, 달아오른 금, 흩날리는 불티.
    fn fire(&self, out: &mut Vec<Instance>) {
        let Spots { head, back, arms, .. } = spots(self.shape);
        let element = self.form.shown();
        let mut n = 0;
        let mut flame = |pin: &mut Pin, at: Vec3, turn: Quat, size: Vec3| {
            n += 41;
            pin.petal(at, turn, size, Vec3::ONE, (FLAME, pack(element, 0, n, 0.0)));
        };
        let mut pin = self.pin(out, &head);
        // 이마에서 뒤통수로 이어지는 갈기.
        for (i, long) in [0.40, 0.50, 0.50, 0.42].into_iter().enumerate() {
            let along = i as f32 * 0.50 - 0.15;
            let at = Quat::from_rotation_x(along) * Vec3::Y * 0.36;
            flame(&mut pin, at, Quat::from_rotation_x(along * 0.7 + 0.5), Vec3::new(0.46, long, 0.5));
            for side in [-1.0, 1.0] {
                let out = Quat::from_euler(EulerRot::XYZ, along * 0.7 + 0.6, 0.0, -side * 0.6);
                flame(&mut pin, Quat::from_euler(EulerRot::XYZ, along, 0.0, -side * 0.42) * Vec3::Y * 0.34, out, Vec3::new(0.38, long * 0.85, 0.45));
            }
        }
        for (arm, side) in arms.iter().zip([-1.0, 1.0]) {
            let mut pin = self.pin(out, arm);
            for (lean, long) in [(0.5, 0.30), (1.2, 0.32)] {
                flame(&mut pin, Vec3::new(side * 0.03, 0.04, 0.02), Quat::from_euler(EulerRot::XYZ, 0.35, 0.0, -side * lean), Vec3::new(0.36, long, 0.4));
            }
        }
        // 등에서 갈라지는 불꽃 망토.
        let mut pin = self.pin(out, &back);
        for (lean, long) in [(-0.55, 0.44), (0.0, 0.56), (0.55, 0.44)] {
            flame(&mut pin, Vec3::new(lean * 0.18, 0.06, 0.03), Quat::from_euler(EulerRot::XYZ, PI - 0.75, 0.0, lean), Vec3::new(0.46, long, 0.5));
        }
        let (middle, grow) = (self.middle(), self.grow());
        for i in 0..12u32 {
            let clock = self.time * 0.85 + i as f32 / 12.0;
            let (life, seed) = (clock.fract(), i * 71 + clock as u32 * 13);
            let start = Vec3::new(random(seed) - 0.5, random(seed + 1) * 1.1 - 0.5, random(seed + 2) - 0.5) * 0.9;
            // 지나온 길에 남는다.
            let at = middle + start + Vec3::Y * life * 0.9 - self.vel * life * 0.35;
            let light = (life * PI).sin() * grow;
            if i % 3 == 0 {
                self.sprite(out, element, at, 0.34, (4, 0.0), light);
            } else {
                self.sprite(out, element, at, 0.20, (1, 0.8), light);
            }
        }
        self.sprite(out, element, middle + Vec3::Y * 0.3, 2.5, (0, 0.0), 0.30 * grow);
    }

    /// 투명한 지느러미 귀와 등지느러미, 물방울 관, 몸을 도는 물방울.
    fn water(&self, out: &mut Vec<Instance>) {
        let Spots { head, back, arms, waist } = spots(self.shape);
        let element = self.form.shown();
        let mut n = 0;
        let mut fin = |pin: &mut Pin, at: Vec3, turn: Quat, size: Vec3| {
            n += 23;
            pin.petal(at, turn, size, Vec3::ONE, (FIN, pack(element, 0, n, 0.0)));
        };
        let mut pin = self.pin(out, &head);
        for side in [-1.0, 1.0] {
            for (lean, long) in [(0.50, 0.50), (0.98, 0.66), (1.48, 0.60), (1.95, 0.42)] {
                fin(&mut pin, Vec3::new(side * 0.30, 0.06, 0.04), Quat::from_euler(EulerRot::YXZ, side * -0.45, 0.0, -side * lean), Vec3::new(0.34, long, 0.4));
            }
        }
        // 이마 위의 물방울 관.
        for i in 0..7 {
            let around = Quat::from_rotation_y((i as f32 - 3.0) * 0.42);
            let tall = [0.15, 0.20, 0.25, 0.34, 0.25, 0.20, 0.15][i as usize];
            let bob = (self.time * 3.0 + i as f32 * 0.9).sin() * 0.02;
            let at = around * Vec3::new(0.0, 0.40 + bob, -0.30);
            pin.put(Ball, at, around, Vec3::new(tall * 0.55, tall * 0.55, tall * 0.45), hex(0x4a90b0), (GLOW, 0));
            pin.put(Cone, at + Vec3::Y * tall * 0.42, around, Vec3::new(tall * 0.47, tall * 0.75, tall * 0.38), hex(0x86bcd0), (GLOW, 0));
        }
        let mut pin = self.pin(out, &back);
        for (lean, long) in [(-0.95, 0.62), (-0.50, 0.84), (0.0, 0.94), (0.50, 0.84), (0.95, 0.62)] {
            fin(&mut pin, Vec3::new(lean * 0.12, 0.10, 0.05), Quat::from_euler(EulerRot::XYZ, PI - 0.62, 0.0, lean), Vec3::new(0.44, long, 0.5));
        }
        let mut pin = self.pin(out, &waist);
        for i in 0..6 {
            let around = Quat::from_rotation_y(i as f32 * TAU / 6.0 + 0.5);
            fin(&mut pin, around * Vec3::new(0.0, 0.06, 0.18), around * Quat::from_rotation_x(PI - 0.8), Vec3::new(0.34, 0.30, 0.4));
        }
        for (arm, side) in arms.iter().zip([-1.0, 1.0]) {
            let mut pin = self.pin(out, arm);
            fin(&mut pin, Vec3::new(side * 0.10, 0.02, 0.04), Quat::from_euler(EulerRot::XYZ, 0.9, 0.0, -side * 0.5), Vec3::new(0.26, 0.36, 0.4));
        }
        let (middle, grow) = (self.middle(), self.grow());
        for i in 0..7 {
            let turn = -self.time * 1.7 + i as f32 * TAU / 7.0;
            let at = middle + Vec3::new(turn.cos(), 0.15 * (turn * 3.0).sin() + 0.02 * i as f32, turn.sin()) * (0.35 + 0.6 * grow);
            self.sprite(out, element, at, 0.18 + 0.05 * (i % 3) as f32, (5, 0.0), grow);
        }
    }

    fn frame(&self, spot: &Spot) -> Mat4 {
        self.model * self.look.bones[self.skeleton.joint(spot.joint)] * Mat4::from_translation(spot.at)
    }

    /// 몸의 가운데.
    fn middle(&self) -> Vec3 {
        self.model.transform_point3(Vec3::Y * 0.25)
    }

    /// 빛이 몸을 감싸는 변신. `ground`는 마법진을 그릴 발밑이다.
    pub fn change(&self, out: &mut Vec<Instance>, ground: Vec3) {
        let Some(p) = self.part else { return };
        let element = self.form.now;
        // 원소를 벗을 때는 부드러운 띠와 반짝임만 남긴다.
        let full = element.is_some();
        let middle = self.middle() + Vec3::Y * 0.2;
        let base = Vec3::new(middle.x, ground.y, middle.z);
        let rise = ease(0.0, 0.15, p) * (1.0 - ease(0.80, 1.0, p));

        if self.form.quick {
            // 뛰는 중에도 바꾸므로 발밑과 몸에만 잠깐 스친다.
            let run = 1.0 - (1.0 - p).powi(3);
            self.light(out, Box, base + Vec3::Y * 0.06, Vec3::new(2.6 * run, 0.01, 2.6 * run), 1.0 - p, (RUNE, pack(element, 1, 0, p)));
            let color = Vec4::new(1.0, 1.0, 1.0, 0.7 * (p * PI).sin());
            out.push(Instance { model: self.model, color, material: AURA, shape: self.shape as u32, bones: self.bones, form: pack(element, 0, 50, p) });
            return;
        }

        self.sprite(out, element, middle, 4.0, (0, 0.0), 0.45 * ease(0.05, 0.45, p) * (1.0 - ease(0.6, 0.95, p)));
        let wide = 3.6 * ease(-0.05, 0.22, p) * (1.0 + 0.25 * ease(0.8, 1.0, p));
        self.light(out, Box, base + Vec3::Y * 0.05, Vec3::new(wide, 0.01, wide) * if full { 1.0 } else { 0.6 }, rise, (RUNE, pack(element, 0, 0, p)));
        if full {
            let glow = ease(0.12, 0.42, p) * (1.0 - ease(0.52, 0.85, p));
            for (size, light) in [(1.0, 0.55), (1.7, 0.35)] {
                let size = Vec3::new(size * (0.5 + 0.6 * glow), 6.5, size * (0.5 + 0.6 * glow));
                self.light(out, Cylinder, base + Vec3::Y * 3.25, size, light * glow, (PILLAR, pack(element, 0, 0, p)));
            }
        }
        // 몸에 붙어 타오르는 껍질 두 겹.
        let skin = ease(0.06, 0.30, p) * (1.0 - ease(0.72, 0.98, p));
        for (thick, light) in [(50, 0.8), (125, 0.35)] {
            let color = Vec4::new(1.0, 1.0, 1.0, light * skin);
            out.push(Instance { model: self.model, color, material: AURA, shape: self.shape as u32, bones: self.bones, form: pack(element, 0, thick, p) });
        }
        // 땅에서 감아올라 몸을 덮는 띠. 안쪽 띠가 뒤따른다.
        let strands: &[(f32, f32, f32, u32)] = if full { &[(2.5, 3.0, 0.02, 3), (1.7, 2.7, 0.16, 2), (3.3, 2.2, 0.36, 2)] } else { &[(2.0, 2.4, 0.05, 2)] };
        for &(wide, tall, start, count) in strands {
            let run = (p - start) / 0.62;
            if run > 0.0 && run < 1.0 {
                let squeeze = 1.0 - 0.22 * (run * PI).sin();
                let at = base + Vec3::Y * (tall * 0.5 - 0.1);
                self.light(out, Ball, at, Vec3::new(wide * squeeze, tall, wide * squeeze), 1.0, (RIBBON, pack(element, count, 0, run.max(0.002))));
            }
        }
        self.particles(out, element, p, base, middle);
        // 새 옷이 다 나타나면 고리가 터져 나간다.
        for (start, reach, lift) in [(0.70, 6.0, 0.08), (0.76, 4.2, 0.9)] {
            let run = (p - start) / (1.0 - start);
            if run > 0.0 && (full || lift < 0.5) {
                let wide = reach * (1.0 - (1.0 - run).powi(3)) * if full { 1.0 } else { 0.6 };
                self.light(out, Box, base + Vec3::Y * lift, Vec3::new(wide, 0.01, wide), (1.0 - run) * (1.0 - run) * 1.3, (RUNE, pack(element, 1, 0, p)));
            }
        }
        // 마무리 반짝임 하나.
        let wink = ease(0.70, 0.78, p) * (1.0 - ease(0.80, 0.98, p));
        self.sprite(out, element, middle + Vec3::Y * 0.75, 1.5 * wink, (1, p * 1.5), wink);
    }

    /// 모여들며 감아 오르다가 끝에 흩어지는 것들. 원소마다 다르다.
    fn particles(&self, out: &mut Vec<Instance>, element: Option<Element>, p: f32, base: Vec3, middle: Vec3) {
        // 그림의 번호, 크기, 돌면서 나는지.
        let kinds: [(u32, f32, bool); 3] = match element {
            None => [(1, 0.24, false), (1, 0.16, false), (0, 0.30, false)],
            Some(Element::Earth) => [(6, 0.34, true), (2, 0.36, true), (6, 0.22, true)],
            Some(Element::Wind) => [(3, 0.46, true), (7, 0.55, true), (1, 0.20, false)],
            Some(Element::Fire) => [(4, 0.60, false), (1, 0.26, false), (4, 0.38, false)],
            Some(Element::Water) => [(5, 0.32, false), (8, 0.36, false), (5, 0.20, false)],
        };
        let bubble = |out: &mut Vec<Instance>, at, size, light: f32| {
            let color = hex(0x5c8ea4).extend(0.22 * light);
            out.push(crate::models::instance(Ball, at, Quat::IDENTITY, Vec3::splat(size), color, crate::render::BUBBLE));
        };
        let mut draw = |at: Vec3, n: u32, turn: f32, light: f32| {
            let (kind, size, spins) = kinds[n as usize % 3];
            let size = size * (0.75 + 0.5 * random(n + 7)) * (0.4 + 0.6 * light);
            if kind == 8 {
                bubble(out, at, size, light);
            } else if kind == 6 {
                // 빛에 녹지 않는 진짜 돌이라야 불과 헷갈리지 않는다.
                let spin = Quat::from_euler(EulerRot::YXZ, turn, n as f32, 0.0);
                out.push(crate::models::instance(Rock, at, spin, Vec3::new(0.8, 1.2, 0.8) * size * light, hex(0x3a302a).extend(1.0), PLAIN));
            } else {
                // 불꽃은 조금씩만 기운다.
                self.sprite(out, element, at, size, (kind, if spins { turn } else { (turn * 3.0).sin() * 0.35 }), light);
            }
        };
        let count = if element.is_some() { 36 } else { 14 };
        for n in 0..count {
            let start = 0.02 + 0.45 * random(n * 3 + 1);
            let run = (p - start) / 0.42;
            if run > 0.0 && run < 1.0 {
                let turn = random(n * 3 + 2) * TAU + run * 5.5;
                let far = 1.75 - 1.05 * run + 0.35 * random(n * 5);
                let at = base + Vec3::new(turn.cos() * far, 0.1 + run * run * 2.3 + 0.3 * random(n * 7), turn.sin() * far);
                draw(at, n, turn * 1.5, (run * PI).sin());
            }
        }
        let run = (p - 0.66) / 0.34;
        if run > 0.0 {
            let fast = 1.0 - (1.0 - run).powi(3);
            for n in 0..count * 2 / 3 {
                let (turn, lift) = (n as f32 * 2.4, random(n * 11) * 1.5 - 0.35);
                let dir = Vec3::new(turn.cos(), lift, turn.sin()).normalize();
                let fall = if element == Some(Element::Fire) { 0.7 } else { -0.8 };
                let at = middle + dir * (0.5 + fast * (1.3 + random(n * 13))) + Vec3::Y * fall * run * run;
                draw(at, n, turn + run * 4.0, (1.0 - run).sqrt());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const GUST: Option<Element> = Some(Element::Wind);
    const FLAME: Option<Element> = Some(Element::Fire);

    #[test]
    fn spinning_past_an_element_does_not_wear_it() {
        let mut form = Form::wearing(None);
        assert!(!(0..5).any(|_| form.tick(GUST, false, false)) && !(0..99).any(|_| form.tick(GUST, false, true)));
        let started = (0..100).filter(|_| form.tick(FLAME, false, false)).count();
        assert_eq!((started, form.now, form.part(0.0)), (1, Some(Element::Fire), None));
    }

    #[test]
    fn clothes_change_halfway() {
        let mut form = Form::wearing(None);
        while !form.tick(GUST, false, false) {}
        assert_eq!(form.shown(), None);
        (0..CHANGE_TICKS / 2).for_each(|_| _ = form.tick(GUST, false, false));
        assert_eq!(form.shown(), Some(Element::Wind));
    }

    #[test]
    fn taking_an_element_off_is_shorter() {
        let mut form = Form::wearing(GUST);
        while !form.tick(None, false, false) {}
        (0..REST_TICKS / 2).for_each(|_| _ = form.tick(None, false, false));
        assert_eq!((form.shown(), form.part(0.0)), (None, Some(0.5)));
        (0..REST_TICKS / 2).for_each(|_| _ = form.tick(None, false, false));
        assert_eq!(form.part(0.0), None);
    }

    /// 스킬의 원소는 고리를 기다리지 않고 곧바로, 짧게 갈아입는다.
    #[test]
    fn a_chosen_skill_dresses_at_once() {
        let mut form = Form::wearing(GUST);
        assert!(!form.tick(FLAME, true, true) && form.tick(FLAME, true, true));
        (0..QUICK_TICKS).for_each(|_| _ = form.tick(FLAME, true, true));
        assert_eq!((form.shown(), form.part(0.0)), (Some(Element::Fire), None));
    }
}
