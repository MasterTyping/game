//! 원소의 옷. 들고 있는 원소에 따라 겉모습이 바뀌고, 바뀔 때 빛이 몸을 감싼다. 규칙(`sim`)에는 영향을 주지 않는다.

use glam::{EulerRot, Mat3, Mat4, Quat, Vec3, Vec4};
use sim::rpg::Element;
use sim::{MORPH_BURST, MORPH_TICKS};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::anim::{Look, Skeleton};
use crate::models::{hex, random};
use crate::render::{AURA, FIN, FLAME, GLOW, HERO, Instance, PILLAR, PLAIN, RIBBON, RUNE, SPRITE};
use crate::shapes::Shape::{self, *};

/// 원소를 벗을 때는 짧고 차분하다.
const REST_TICKS: u32 = 48;
/// 포효하지 않고 옷만 갈아입으면 놀이를 가리지 않게 빨리 끝낸다.
const QUICK_TICKS: u32 = 24;
/// 가슴을 펼치며 포효하는 순간. 연출의 길이를 1로 본다.
const BURST: f32 = MORPH_BURST as f32 / MORPH_TICKS as f32;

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

/// 한 사람이 입고 있는 옷.
#[derive(Clone, Copy, Default)]
pub struct Form {
    pub old: Option<Element>,
    pub now: Option<Element>,
    /// 가슴을 움켜쥐었다가 포효하며 갈아입는다.
    grand: bool,
    /// 갈아입기 시작한 뒤 흐른 틱.
    pub age: Option<u32>,
}

impl Form {
    /// 연출 없이 바로 입는다. 층을 옮기거나 저장한 것을 이어 할 때 쓴다.
    pub fn wearing(now: Option<Element>) -> Self {
        Self { old: now, now, ..Self::default() }
    }

    /// 대화로 멈춘 동안에도 부른다. 이번 틱에 갈아입기 시작했으면 `true`.
    /// `hold`인 동안은 기다리고, `grand`면 하던 연출을 끊고 포효하며 갈아입는다.
    pub fn tick(&mut self, want: Option<Element>, hold: bool, grand: bool) -> bool {
        self.age = self.age.map(|a| a + 1).filter(|a| *a < self.length());
        if want == self.now || hold || self.age.is_some() && !grand {
            return false;
        }
        (self.old, self.now, self.age, self.grand) = (self.now, want, Some(0), grand && want.is_some());
        true
    }

    fn length(&self) -> u32 {
        if self.grand { MORPH_TICKS } else if self.now.is_some() { QUICK_TICKS } else { REST_TICKS }
    }

    /// 포효 없이 옷만 갈아입는지.
    pub fn quick(&self) -> bool {
        !self.grand && self.now.is_some()
    }

    /// 포효하며 갈아입는 연출이 시작된 뒤 흐른 틱.
    pub fn roar(&self) -> Option<u32> {
        self.age.filter(|_| self.grand)
    }

    /// 연출이 얼마나 지났는지(0~1). 갈아입는 중이 아니면 없다.
    pub fn part(&self, t: f32) -> Option<f32> {
        self.age.map(|a| ((a as f32 + t) / self.length() as f32).min(1.0))
    }

    /// 지금 보이는 옷. 포효하는 순간이나, 빛이 가장 밝은 절반에서 바뀐다.
    pub fn shown(&self) -> Option<Element> {
        let turn = if self.grand { MORPH_BURST } else { self.length() / 2 };
        if self.age.is_some_and(|a| a < turn) { self.old } else { self.now }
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
            // 2P의 머리 장식은 고깔의 챙 위에 얹는다.
            head: if let Two = shape { spot("Head", [0.0, 0.80, 0.0], none, 0.42) } else { spot("Head", [0.0, 0.89, 0.0], none, 0.38) },
            back: spot("Chest", [0.0, 0.55, 0.11], none, 0.7),
            waist: spot("Hips", [0.0, 0.38, 0.0], none, 0.66),
            arms: [spot("Chest", [-0.14, 0.66, 0.04], none, 0.5), spot("Chest", [0.14, 0.66, 0.04], none, 0.5)],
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
        let joint = self.skeleton.joint(spot.joint);
        let frame = self.model * self.look.bones[joint] * self.skeleton.bound(joint) * Mat4::from_scale_rotation_translation(Vec3::splat(spot.size), spot.turn, spot.at);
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
        let joint = self.skeleton.joint(spot.joint);
        self.model * self.look.bones[joint] * self.skeleton.bound(joint) * Mat4::from_translation(spot.at)
    }

    /// 몸의 가운데.
    fn middle(&self) -> Vec3 {
        self.model.transform_point3(Vec3::Y * 0.25)
    }

    /// 빛이 가슴으로 모여들었다가 포효와 함께 터지는 변신. `ground`는 마법진을 그릴 발밑이다.
    pub fn change(&self, out: &mut Vec<Instance>, ground: Vec3) {
        let Some(p) = self.part else { return };
        let element = self.form.now;
        let middle = self.middle() + Vec3::Y * 0.2;
        let base = Vec3::new(middle.x, ground.y, middle.z);
        let skin = |out: &mut Vec<Instance>, thick: u32, light: f32| {
            let color = Vec4::new(1.0, 1.0, 1.0, light);
            out.push(Instance { model: self.model, color, material: AURA, shape: self.shape as u32, bones: self.bones, form: pack(element, 0, thick, p) });
        };

        if !self.form.grand {
            // 움직이는 중에도 갈아입으므로 발밑과 몸에만 잠깐 스친다.
            let run = 1.0 - (1.0 - p).powi(3);
            self.light(out, Box, base + Vec3::Y * 0.06, Vec3::new(2.6 * run, 0.01, 2.6 * run), 1.0 - p, (RUNE, pack(element, 1, 0, p)));
            skin(out, 50, 0.7 * (p * PI).sin());
            return;
        }

        let chest = self.frame(&spots(self.shape).back).transform_point3(Vec3::new(0.0, 0.06, -0.26));
        // 움켜쥔 가슴 속에서 빛이 차오르다 터진다.
        let gather = ease(0.02, BURST, p);
        let after = ((p - BURST) / (1.0 - BURST)).clamp(0.0, 1.0);
        let fade = 1.0 - ease(0.0, 0.8, after);
        // 몸짓이 보이게 몸을 덮는 빛은 옅게 두고, 옷이 바뀌는 순간에만 번쩍인다.
        let flash = ease(0.85, 1.0, gather) * (1.0 - ease(0.0, 0.2, after));
        self.sprite(out, element, chest, 0.25 + 0.4 * gather + 1.8 * after, (0, 0.0), (0.35 * gather + 0.4 * flash) * fade);
        skin(out, 50, 0.12 * gather * fade + 0.5 * flash);
        self.light(out, Box, base + Vec3::Y * 0.05, Vec3::new(3.2, 0.01, 3.2) * (0.6 + 0.4 * gather), gather * (1.0 - ease(0.5, 1.0, after)), (RUNE, pack(element, 0, 0, p)));
        self.particles(out, element, p, base, chest);
        if after > 0.0 {
            // 포효가 하늘로 솟고 땅으로 퍼진다.
            let wide = 0.5 + 0.9 * after.sqrt();
            for (size, light) in [(1.0, 0.16), (2.4, 0.16)] {
                self.light(out, Cylinder, base + Vec3::Y * 3.25, Vec3::new(size * wide, 6.5, size * wide), light * fade, (PILLAR, pack(element, 0, 0, p)));
            }
            for (start, reach, lift) in [(0.0, 7.0, 0.08), (0.12, 4.6, 0.9)] {
                let run = (after - start) / (1.0 - start);
                if run > 0.0 {
                    let wide = reach * (1.0 - (1.0 - run).powi(3));
                    self.light(out, Box, base + Vec3::Y * lift, Vec3::new(wide, 0.01, wide), (1.0 - run) * (1.0 - run) * 1.3, (RUNE, pack(element, 1, 0, p)));
                }
            }
        }
    }

    /// 사방에서 가슴으로 곧게 빨려 들었다가 포효와 함께 위로 흩어지는 것들. 원소마다 다르다.
    fn particles(&self, out: &mut Vec<Instance>, element: Option<Element>, p: f32, base: Vec3, chest: Vec3) {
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
        const COUNT: u32 = 36;
        for n in 0..COUNT {
            let start = BURST * 0.5 * random(n * 3 + 1);
            let run = (p - start) / (BURST - start);
            if run > 0.0 && run < 1.0 {
                let turn = random(n * 3 + 2) * TAU;
                let from = base + Vec3::new(turn.cos(), 0.0, turn.sin()) * (1.5 + 0.7 * random(n * 5)) + Vec3::Y * (0.1 + 1.6 * random(n * 7));
                draw(from.lerp(chest, run * run), n, turn, 0.7 * (run * PI).sin() * (1.0 - run * run));
            }
        }
        let run = (p - BURST) / (1.0 - BURST);
        if run > 0.0 {
            let fast = 1.0 - (1.0 - run).powi(3);
            for n in 0..COUNT {
                let (turn, lift) = (n as f32 * 2.4, random(n * 11) * 1.6);
                let dir = Vec3::new(turn.cos(), lift, turn.sin()).normalize();
                let fall = if element == Some(Element::Fire) { 0.7 } else { -0.8 };
                let at = chest + dir * (0.9 + fast * (1.5 + random(n * 13))) + Vec3::Y * fall * run * run;
                draw(at, n, turn, 0.8 * (1.0 - run).sqrt());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const GUST: Option<Element> = Some(Element::Wind);
    const FIRE: Option<Element> = Some(Element::Fire);

    #[test]
    fn clothes_change_at_the_roar() {
        let mut form = Form::wearing(None);
        assert!(!form.tick(GUST, true, false) && form.tick(GUST, false, true));
        (0..MORPH_BURST - 1).for_each(|_| _ = form.tick(GUST, false, true));
        assert_eq!((form.shown(), form.roar()), (None, Some(MORPH_BURST - 1)));
        form.tick(GUST, false, true);
        assert_eq!(form.shown(), GUST);
        (MORPH_BURST..MORPH_TICKS).for_each(|_| _ = form.tick(GUST, false, true));
        assert_eq!(form.part(0.0), None);
    }

    #[test]
    fn taking_an_element_off_is_calm() {
        let mut form = Form::wearing(GUST);
        assert!(form.tick(None, false, true) && form.roar().is_none() && !form.quick());
        (0..REST_TICKS / 2).for_each(|_| _ = form.tick(None, false, false));
        assert_eq!((form.shown(), form.part(0.0)), (None, Some(0.5)));
    }

    /// 뛰면서 갈아입던 것도 땅에서 새로 고르면 포효로 바뀐다.
    #[test]
    fn a_roar_cuts_a_quick_change_short() {
        let mut form = Form::wearing(None);
        assert!(form.tick(GUST, false, false) && form.quick() && !form.tick(FIRE, false, false));
        assert!(form.tick(FIRE, false, true) && form.roar() == Some(0));
    }
}
