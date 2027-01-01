//! 보스의 뼈대와 동작. 뼈대와 모형은 `assets/palang.py` 같은 스크립트가 만들고, 동작은 보스마다의 파일이 규칙의 틱에 맞춰 정한다.
//!
//! 한 틱의 자세는 `pose`가 (동작, 틱)으로 정하고, 여기서 앞 동작과 섞고, 몸이 돌고 움직이는 만큼 늘어진 곳을 뒤따르게 한다.

use glam::{EulerRot, Mat4, Quat, Vec3};
use sim::DT;
use sim::boss::Boss;
use sim::castle::Place;
use sim::folk::Who;
use sim::garden::nest::{FALL, TIGHTEN};

use crate::garden::nest;
use crate::models::{Rig, glare};
use crate::render::{GLOW, Instance, PLAIN};
use crate::shapes::{self, Shape};
use crate::{ari, byeotnwi, dangmok, folk, fx, golem, greng, jekkak, neosae, neosae_moves, palang, thief};

/// 모형의 원점에서 잰 관절. 모든 관절의 축은 모형의 축과 같아서, 회전을 모형의 x, y, z로 적으면 된다.
pub struct Bones {
    pub names: Vec<String>,
    /// 부모는 항상 자신보다 앞에 있다.
    parents: Vec<Option<usize>>,
    at: Vec<Vec3>,
}

impl Bones {
    /// `mesh`가 따르는 뼈대를 읽는다.
    pub fn load(glb: &[u8], mesh: &str) -> Self {
        let file = gltf::Gltf::from_slice(glb).expect("GLB를 읽을 수 없습니다");
        let thing = file.nodes().find(|n| n.mesh().is_some_and(|m| m.name() == Some(mesh)));
        let skin = thing.and_then(|n| n.skin()).unwrap_or_else(|| panic!("GLB에 {mesh}의 뼈대가 없습니다"));
        let nodes: Vec<_> = skin.joints().collect();
        let binds = skin.reader(|_| file.blob.as_deref()).read_inverse_bind_matrices().expect("뼈대의 기본 자세가 없습니다");
        let bones = Self {
            names: nodes.iter().map(|n| n.name().expect("이름 없는 뼈").to_owned()).collect(),
            parents: nodes.iter().map(|n| nodes.iter().position(|p| p.children().any(|c| c.index() == n.index()))).collect(),
            at: binds.map(|b| Mat4::from_cols_array_2d(&b).inverse().w_axis.truncate()).collect(),
        };
        assert!(bones.parents.iter().enumerate().all(|(i, p)| p.is_none_or(|p| p < i)), "뼈의 순서가 맞지 않습니다");
        bones
    }

    pub fn find(&self, name: &str) -> usize {
        self.names.iter().position(|n| n == name).unwrap_or_else(|| panic!("{name} 뼈가 없습니다"))
    }

    pub fn rest(&self) -> Pose {
        Pose { bones: vec![Bone { turn: Quat::IDENTITY, shift: Vec3::ZERO, size: Vec3::ONE }; self.names.len()], dials: [0.0; DIALS] }
    }

    /// 관절마다 자세를 잡은 뒤의 자리.
    pub fn place(&self, pose: &Pose) -> Vec<Mat4> {
        let mut world: Vec<Mat4> = Vec::with_capacity(self.at.len());
        for (i, bone) in pose.bones.iter().enumerate() {
            let from = self.parents[i].map_or(Vec3::ZERO, |p| self.at[p]);
            let local = Mat4::from_scale_rotation_translation(bone.size, bone.turn, self.at[i] - from + bone.shift);
            world.push(self.parents[i].map_or(local, |p| world[p] * local));
        }
        world
    }
}

#[derive(Clone, Copy)]
struct Bone {
    turn: Quat,
    shift: Vec3,
    size: Vec3,
}

/// 표정처럼 뼈가 아닌 값의 수. 뜻은 보스마다 정한다.
const DIALS: usize = 6;

#[derive(Clone)]
pub struct Pose {
    bones: Vec<Bone>,
    pub dials: [f32; DIALS],
}

impl Pose {
    pub fn mix(&self, to: &Pose, t: f32) -> Pose {
        Pose { dials: std::array::from_fn(|i| self.dials[i] + (to.dials[i] - self.dials[i]) * t), ..self.mix_by(to, |_| t) }
    }

    /// 뼈마다 다른 비율로 섞는다. `dials`는 그대로다.
    pub fn mix_by(&self, to: &Pose, part: impl Fn(usize) -> f32) -> Pose {
        let bones = self.bones.iter().zip(&to.bones).enumerate().map(|(i, (a, b))| {
            let t = part(i);
            Bone { turn: a.turn.slerp(b.turn, t), shift: a.shift.lerp(b.shift, t), size: a.size.lerp(b.size, t) }
        });
        Pose { bones: bones.collect(), dials: self.dials }
    }
}

/// 동작 한 토막의 한 순간. 앞의 순간에서 `ease`의 빠르기로 넘어온다.
#[derive(Clone, Copy)]
pub struct Key {
    at: f32,
    to: [f32; 3],
    ease: Ease,
}

#[derive(Clone, Copy)]
enum Ease {
    /// 부드럽게 떠나 부드럽게 멈춘다.
    Soft,
    /// 점점 빨라져 부딪치듯 멎는다.
    Hit,
    /// 튀어 나가 조금 지나쳤다가 돌아온다.
    Pop,
}

pub const fn k(at: f32, x: f32, y: f32, z: f32) -> Key {
    Key { at, to: [x, y, z], ease: Ease::Soft }
}

pub const fn hit(at: f32, x: f32, y: f32, z: f32) -> Key {
    Key { at, to: [x, y, z], ease: Ease::Hit }
}

pub const fn pop(at: f32, x: f32, y: f32, z: f32) -> Key {
    Key { at, to: [x, y, z], ease: Ease::Pop }
}

/// 뼈 하나를 어떻게 움직이는지. 이름 끝이 `*`이면 오른쪽(R)은 그대로, 왼쪽(L)은 거울에 비춰 함께 움직인다.
pub enum Track {
    /// x, y, z축으로 도는 각도(도). z, y, x의 차례로 돈다. -x는 앞으로 숙이기, +y는 왼쪽으로 돌기, +z는 왼쪽으로 기울기다.
    Turn(&'static str, &'static [Key]),
    /// 옮기는 거리(미터).
    Shift(&'static str, &'static [Key]),
    /// 배율. 자식도 함께 커진다.
    Size(&'static str, &'static [Key]),
    /// `Pose::dials`의 값. x만 쓴다.
    Dial(usize, &'static [Key]),
}

pub fn sample(keys: &[Key], t: f32) -> Vec3 {
    let next = keys.partition_point(|key| key.at <= t);
    if next == 0 || next == keys.len() {
        return keys[next.min(keys.len() - 1)].to.into();
    }
    let (a, b) = (keys[next - 1], keys[next]);
    let x = (t - a.at) / (b.at - a.at);
    let x = match b.ease {
        Ease::Soft => x * x * (3.0 - 2.0 * x),
        Ease::Hit => x * x,
        Ease::Pop => 1.0 + 2.7 * (x - 1.0).powi(3) + 1.7 * (x - 1.0).powi(2),
    };
    Vec3::from(a.to).lerp(b.to.into(), x)
}

/// 규칙에는 없고 동작만 쓰는 사정.
#[derive(Clone, Default)]
pub struct Moves {
    /// 늘 흐르는 초. 대화로 멈춘 동안에도 숨은 쉰다.
    pub clock: f32,
    /// 지금 동작으로 바뀐 뒤 흐른 초.
    pub since: f32,
    /// 몸을 기준으로 한 속도(초당 미터). x가 오른쪽, -z가 앞이다.
    pub go: Vec3,
    /// 왼쪽으로 도는 빠르기(초당 라디안).
    pub turn: f32,
    /// 몸이 지금 보는 쪽(라디안). `Boss::facing`을 늦게 따라간다. 0이 북쪽, 왼쪽으로 돌면 커진다.
    pub yaw: f32,
    /// 규칙이 새로 겨눈 뒤 몸이 지금까지 돈 각도(라디안). 다 돌면 0이다. 긴 바늘이 몸에 딸려 가지 않게 되돌리는 데 쓴다.
    pub swung: f32,
    /// 대화 중.
    pub talk: bool,
    /// 싸우러 온 것이 아니라 놀러 온 친구다.
    pub guest: bool,
    /// 방금 맞은 정도. 1에서 0으로 준다.
    pub flinch: f32,
    /// `Hands::rates`의 빠르기로 계속 도는 두 각도. 빠르기가 바뀌어도 튀지 않는다.
    pub spin: [f32; 2],
    /// 줄이 끊긴 너새가 넘어졌다 일어나는 동작의 틱. 틈이 짧아지거나 길어져도 끝이 맞는다(`neosae::fall`).
    pub fell: f32,
    /// 앞으로 걸은 거리(m). 물러나면 준다. 빠르면 보폭이 커지는 만큼 덜 센다.
    pub far: f32,
    /// 지고 나서 흐른 초.
    pub down: f32,
}

/// 자세를 쌓는 손. 부르는 차례대로 덧돌린다.
pub struct Hands<'a> {
    pub bones: &'a Bones,
    pub pose: Pose,
    /// `Moves::spin`이 도는 빠르기(초당 라디안).
    pub rates: [f32; 2],
}

fn degrees(turn: Vec3) -> Quat {
    Quat::from_euler(EulerRot::XYZ, turn.x.to_radians(), turn.y.to_radians(), turn.z.to_radians())
}

impl Hands<'_> {
    /// `name`이 가리키는 뼈와, 거울에 비추는지.
    fn each(&self, name: &str) -> Vec<(usize, bool)> {
        match name.strip_suffix('*') {
            Some(stem) => vec![(self.bones.find(&format!("{stem}R")), false), (self.bones.find(&format!("{stem}L")), true)],
            None => vec![(self.bones.find(name), false)],
        }
    }

    /// 도(度)로 덧돌린다. `name`의 뜻은 `Track`과 같다.
    pub fn turn(&mut self, name: &str, x: f32, y: f32, z: f32) {
        for (i, mirror) in self.each(name) {
            let side = if mirror { -1.0 } else { 1.0 };
            self.pose.bones[i].turn *= degrees(Vec3::new(x, y * side, z * side));
        }
    }

    /// 지금까지 앞뒤로 돈 각도(도). +면 늘어진 뼈의 끝이 앞에 있다.
    pub fn pitch(&self, name: &str) -> f32 {
        self.pose.bones[self.bones.find(name)].turn.to_euler(EulerRot::XYZ).0.to_degrees()
    }

    /// `name`이 부모의 회전을 `weight`만큼 따르지 않게 한다. 고개를 숙여도 긴 머리카락은 등을 따라 늘어진다.
    pub fn loosen(&mut self, name: &str, weight: f32) {
        let i = self.bones.find(name);
        let turn = self.bones.parents[i].map_or(Quat::IDENTITY, |p| self.pose.bones[p].turn);
        self.pose.bones[i].turn = Quat::IDENTITY.slerp(turn.inverse(), weight) * self.pose.bones[i].turn;
    }

    pub fn shift(&mut self, name: &str, x: f32, y: f32, z: f32) {
        for (i, mirror) in self.each(name) {
            self.pose.bones[i].shift += Vec3::new(if mirror { -x } else { x }, y, z);
        }
    }

    pub fn size(&mut self, name: &str, x: f32, y: f32, z: f32) {
        for (i, _) in self.each(name) {
            self.pose.bones[i].size *= Vec3::new(x, y, z);
        }
    }

    /// 뼈가 지금 있는 자리의 행렬. 모형의 좌표다.
    pub fn place(&self, name: &str) -> Mat4 {
        self.bones.place(&self.pose)[self.bones.find(name)]
    }

    /// 지금까지 돈 정도.
    pub fn turned(&self, name: &str) -> Quat {
        self.pose.bones[self.bones.find(name)].turn
    }

    /// 지금까지 옮긴 거리.
    pub fn moved(&self, name: &str) -> Vec3 {
        self.pose.bones[self.bones.find(name)].shift
    }

    /// 기본 자세에서 `sole`이던 발바닥이 `to`만큼 옮긴 자리에 오게 뼈를 민다. 몸이 기울고 틀어도 디딘 발은 바닥에 남는다.
    pub fn plant(&mut self, name: &str, sole: Vec3, to: Vec3, weight: f32) {
        for (i, mirror) in self.each(name) {
            let sole = if mirror { sole * Vec3::new(-1.0, 1.0, 1.0) } else { sole };
            let body = self.bones.parents[i].map_or(Mat4::IDENTITY, |p| self.bones.place(&self.pose)[p]);
            let bone = &mut self.pose.bones[i];
            bone.turn = bone.turn.slerp(body.to_scale_rotation_translation().1.inverse() * bone.turn, weight);
            let now = self.bones.place(&self.pose)[i].transform_point3(sole - self.bones.at[i]);
            self.pose.bones[i].shift += body.inverse().transform_vector3(sole + to - now) * weight;
        }
    }

    /// 동작 토막을 `t`에서 `weight`만큼 덧댄다. `t`의 단위는 토막을 적은 단위이고, 끝난 뒤에는 마지막 순간에 머문다.
    pub fn play(&mut self, clip: &[Track], t: f32, weight: f32) {
        for track in clip {
            match track {
                Track::Turn(name, keys) => {
                    let to = sample(keys, t);
                    for (i, mirror) in self.each(name) {
                        let side = if mirror { -1.0 } else { 1.0 };
                        let turn = degrees(to * Vec3::new(1.0, side, side));
                        self.pose.bones[i].turn *= Quat::IDENTITY.slerp(turn, weight);
                    }
                }
                Track::Shift(name, keys) => {
                    let to = sample(keys, t) * weight;
                    self.shift(name, to.x, to.y, to.z);
                }
                Track::Size(name, keys) => {
                    let to = Vec3::ONE.lerp(sample(keys, t), weight);
                    self.size(name, to.x, to.y, to.z);
                }
                Track::Dial(n, keys) => self.pose.dials[*n] += (sample(keys, t).x - self.pose.dials[*n]) * weight,
            }
        }
    }
}

/// 몸을 뒤늦게 따라가는 뼈. `tip`은 관절에서 끝까지의 길이와 방향이다. 부모를 자식보다 앞에 적는다.
pub struct Sway {
    pub bone: &'static str,
    pub tip: [f32; 3],
    /// 제자리로 당기는 힘과 출렁임을 줄이는 힘. 60과 6이면 천, 200과 14면 단단한 모자쯤이다.
    pub stiff: f32,
    pub damp: f32,
    /// 이보다 크게 꺾이지 않는다(도).
    pub most: f32,
}

/// 뼈대가 다른 배역.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Palang,
    Jekkak,
    Golem,
    Thief,
    Cloud,
    Ari,
    Neosae,
    Dangmok,
    Greng,
    Byeotnwi,
}

const ROLES: [Role; 10] = [Role::Palang, Role::Jekkak, Role::Golem, Role::Thief, Role::Cloud, Role::Ari, Role::Neosae, Role::Dangmok, Role::Greng, Role::Byeotnwi];

impl Role {
    pub fn of(b: &Boss) -> Self {
        match b.kind {
            Place::Garden => Role::Palang,
            Place::Clock => Role::Jekkak,
            Place::Crystal | Place::Glass => Role::Golem,
            Place::Throne => Role::Ari,
            Place::Roof => Role::Neosae,
            Place::Belfry => Role::Dangmok,
            Place::Keep => Role::Greng,
            Place::Steeple => Role::Byeotnwi,
            // 두건이 벗겨지면 꼬마 구름이다.
            _ if b.act >= 20 => Role::Cloud,
            _ => Role::Thief,
        }
    }

    fn glb(self) -> &'static [u8] {
        match self {
            Role::Palang => shapes::PALANG,
            Role::Jekkak => shapes::JEKKAK,
            Role::Golem => shapes::GOLEM,
            Role::Thief => shapes::THIEF,
            Role::Cloud => shapes::CLOUD,
            Role::Ari => shapes::ARI,
            Role::Neosae => shapes::NEOSAE,
            Role::Dangmok => shapes::PACKS[Who::Dangmok as usize][0].0,
            Role::Greng => shapes::PACKS[Who::Greng as usize][0].0,
            Role::Byeotnwi => shapes::PACKS[Who::Byeotnwi as usize][0].0,
        }
    }

    fn sways(self) -> &'static [Sway] {
        match self {
            Role::Palang => palang::SWAYS,
            Role::Jekkak => jekkak::SWAYS,
            Role::Golem => golem::SWAYS,
            Role::Thief => thief::SWAYS,
            Role::Cloud => thief::CLOUD_SWAYS,
            Role::Ari => ari::SWAYS,
            Role::Neosae => neosae_moves::SWAYS,
            Role::Dangmok => folk::DANGMOK,
            Role::Greng => folk::GRENG,
            Role::Byeotnwi => folk::BYEOTNWI,
        }
    }

    fn pose(self, b: &Boss, m: &Moves, h: &mut Hands) {
        match self {
            Role::Palang => palang::pose(b, m, h),
            Role::Jekkak => jekkak::pose(b, m, h),
            Role::Golem => golem::pose(b, m, h),
            Role::Thief => thief::pose(b, m, h),
            Role::Cloud => thief::cloud(b, m, h),
            Role::Ari => ari::pose(b, m, h),
            Role::Neosae => neosae::pose(b, m, h),
            Role::Dangmok => {
                dangmok::pose(b, m, h);
                crate::well::offer(b, h);
            }
            Role::Greng => greng::pose(b, m, h),
            Role::Byeotnwi => byeotnwi::pose(b, m, h),
        }
    }

    fn draw(self, s: &mut Stage, b: &Boss, look: &Look, time: f32) {
        match self {
            Role::Palang => palang::draw(s, b, look, time),
            Role::Jekkak => jekkak::draw(s, b, look, time),
            Role::Golem => golem::draw(s, b, look, time),
            Role::Thief => thief::draw(s, b, look, time),
            Role::Cloud => thief::draw_cloud(s, b, look, time),
            Role::Ari => ari::draw(s, b, look, time),
            Role::Neosae => neosae::draw(s, b, look, time),
            Role::Dangmok => {
                let first = s.out.len();
                dangmok::draw(s, b, look);
                crate::well::hand_over(s, b, look, first);
            }
            Role::Greng => greng::draw(s, b, look),
            Role::Byeotnwi => byeotnwi::draw(s, b, look),
        }
    }
}

/// 배역마다의 뼈대.
pub struct Troupe([Bones; ROLES.len()]);

impl Troupe {
    pub fn load() -> Self {
        Self(ROLES.map(|role| Bones::load(role.glb(), &format!("{role:?}"))))
    }

    fn of(&self, role: Role) -> &Bones {
        &self.0[role as usize]
    }

    fn strike(&self, role: Role, b: &Boss, m: &Moves) -> (Pose, [f32; 2]) {
        let bones = self.of(role);
        let mut hands = Hands { bones, pose: bones.rest(), rates: [0.0; 2] };
        role.pose(b, m, &mut hands);
        (hands.pose, hands.rates)
    }

    /// 규칙이 움직이지 않는 보스. 가짜 골렘과 안뜰에 놀러 온 친구들이다. 친구의 `awake`는 웃지 않고 털어놓는 중이라는 뜻이다.
    pub fn still(&self, s: &mut Stage, b: &Boss, at: Vec3, clock: f32) {
        let role = Role::of(b);
        let mut m = Moves { clock, since: clock, guest: b.max <= 0.0, talk: b.max <= 0.0 && b.awake, yaw: yaw(b.facing), ..Default::default() };
        let (pose, rates) = self.strike(role, b, &m);
        m.spin = rates.map(|rate| rate * clock);
        let look = Look::new(self.of(role), &pose, m.spin, Mat4::from_rotation_translation(Quat::from_rotation_y(yaw(b.facing)), at));
        role.draw(s, b, &look, clock);
    }
}

/// 그림이 쌓이는 곳. 뼈의 행렬은 따로 모은다.
pub struct Stage<'a> {
    pub out: &'a mut Vec<Instance>,
    pub bones: &'a mut Vec<Mat4>,
}

/// 한 순간에 그릴 모습.
pub struct Look<'a> {
    bones: &'a Bones,
    /// 기본 자세의 점을 자세에 맞는 곳으로 옮기는 행렬. 뼈 번호 순서다.
    pub skin: Vec<Mat4>,
    pub dials: [f32; DIALS],
    pub spin: [f32; 2],
    /// 모형을 무대에 놓는 행렬.
    pub model: Mat4,
}

impl<'a> Look<'a> {
    pub fn new(bones: &'a Bones, pose: &Pose, spin: [f32; 2], model: Mat4) -> Self {
        let skin = bones.place(pose).iter().zip(&bones.at).map(|(m, at)| *m * Mat4::from_translation(-*at)).collect();
        Self { bones, skin, dials: pose.dials, spin, model }
    }

    /// 뼈를 따르는 몸을 그린다. 같은 뼈대의 모형을 여럿 그려도 된다.
    pub fn body(&self, s: &mut Stage, shapes: &[Shape], lit: bool, tint: Vec3) {
        self.coat(s, shapes, if lit { glare(true) } else { tint }, (if lit { GLOW } else { PLAIN }, 0));
    }

    /// `body`와 같되 재질과 `Instance::form`을 정한다.
    pub fn coat(&self, s: &mut Stage, shapes: &[Shape], tint: Vec3, (material, form): (u32, u32)) {
        let first = s.bones.len() as u32 + 1;
        s.bones.extend(&self.skin);
        for &shape in shapes {
            s.out.push(Instance { model: self.model, color: tint.extend(1.0), material, shape: shape as u32, bones: first, form });
        }
    }

    /// 뼈에 붙은 부품을 그린다. 자리는 기본 자세의 모형 좌표로 적는다.
    pub fn on(&self, s: &mut Stage, bone: &str, build: impl FnOnce(&mut Rig)) {
        let pose = self.frame(bone);
        let first = s.out.len();
        build(&mut Rig::new(s.out, Vec3::ZERO, Quat::IDENTITY));
        s.out[first..].iter_mut().for_each(|part| part.model = pose * part.model);
    }

    /// 기본 자세에서 `at`이던 점이 지금 있는 무대의 자리.
    pub fn spot(&self, bone: &str, at: Vec3) -> Vec3 {
        self.frame(bone).transform_point3(at)
    }

    /// 관절에서 `at`만큼 떨어진 곳에 쥔 것의 틀.
    fn grip(&self, bone: &str, at: Vec3) -> Mat4 {
        self.frame(bone) * Mat4::from_translation(self.bones.at[self.bones.find(bone)] + at)
    }

    /// 기본 자세의 점을 뼈를 따라 무대로 옮기는 행렬.
    pub fn frame(&self, bone: &str) -> Mat4 {
        self.model * self.skin[self.bones.find(bone)]
    }
}

/// 앞(-z)에서 왼쪽으로 돈 각도.
pub fn yaw(facing: Vec3) -> f32 {
    (-facing.x).atan2(-facing.z)
}

/// `a`에서 `b`까지 가까운 쪽으로 도는 각도.
pub fn around(a: f32, b: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    (b - a + tau / 2.0).rem_euclid(tau) - tau / 2.0
}

#[derive(Clone)]
struct Frame {
    pose: Pose,
    yaw: f32,
    spin: [f32; 2],
    /// 맞아서 뒤로 밀린 정도.
    lean: f32,
    /// 너새의 손에서 얼레의 줄이 늘어진 정도.
    slack: f32,
}

/// 싸우는 보스의 동작 상태. 규칙(sim)에는 영향을 주지 않는다.
#[derive(Default)]
pub struct Puppet {
    acting: Option<Acting>,
}

struct Acting {
    role: Role,
    /// 동작의 번호, 비틀거림, 쓰러짐, 대화, 너새의 몸짓. 바뀌면 앞의 자세에서 섞어 넘어간다.
    scene: (u32, bool, bool, bool, neosae::Way),
    ticks: u32,
    /// 섞기 시작한 자세와 남은 틱.
    from: Pose,
    fade: u32,
    hp: f32,
    dazed: u32,
    at: Vec3,
    /// 지난 틱에 규칙이 겨눈 쪽.
    aim: Vec3,
    /// 늘어진 끝의 자리와 속도. 무대의 좌표다.
    tips: Vec<(Vec3, Vec3)>,
    /// 너새가 막 던진 기와가 손을 떠난 자리와, 떨어질 것의 `Hazard::ticks`.
    thrown: Vec<(Vec3, u32)>,
    moves: Moves,
    now: Frame,
    before: Frame,
}

const FADE: u32 = 10;
/// 몸이 한 틱에 도는 가장 큰 각도. 뒤를 돌아볼 때도 팔이 홱 지나가지 않는다.
pub const SPIN: f32 = 0.2;
/// 한 틱에 이보다 멀리 가면 옮겨 간 것이다.
pub const JUMP: f32 = 1.2;
/// 온전히 움찔하는 피해. 물줄기처럼 조금씩 이어지는 것에는 덜 움찔한다.
const HEAVY: f32 = 5.0;

impl Puppet {
    /// 규칙이 한 틱 나아간 뒤와, 대화로 멈춘 동안 틱마다 부른다. `burst`면 쓰러지는 몸이 다시 터진 틱이다.
    pub fn tick(&mut self, troupe: &Troupe, boss: Option<&Boss>, (talk, burst): (bool, bool)) {
        let Some(b) = boss else {
            self.acting = None;
            return;
        };
        let role = Role::of(b);
        let bones = troupe.of(role);
        let scene = (if role == Role::Greng { greng::scene(b) } else { b.act }, b.dazed > 0, b.hp <= 0.0, talk, neosae::way(b));
        let mut a = self.acting.take().filter(|a| a.role == role).unwrap_or_else(|| {
            let frame = Frame { pose: bones.rest(), yaw: yaw(b.facing), spin: [0.0; 2], lean: 0.0, slack: 0.0 };
            Acting { role, scene, ticks: b.ticks, from: frame.pose.clone(), fade: 0, hp: b.hp, dazed: b.dazed, at: b.pos, aim: b.facing, tips: vec![], thrown: vec![], moves: Moves::default(), now: frame.clone(), before: frame }
        });
        // 같은 동작을 다시 시작해도 처음 자세로 튀지 않게 섞는다.
        // 너새는 비틀거리다 또 맞으면 처음부터 다시 휘청이고, 틈이 짧아지면 동작을 건너뛴다.
        let fell = neosae::fall(b, a.moves.fell);
        let daze = scene.4 == neosae::Way::Daze;
        let skip = fell > a.moves.fell + 2.0 || daze && b.dazed + 1 < a.dazed;
        // 그렝이는 크고 느려 더 천천히 몸을 고쳐 잡는다.
        let fade = if role == Role::Greng { greng::FADE } else { FADE };
        let fresh = scene != a.scene || b.ticks < a.ticks || daze && b.dazed > a.dazed;
        if fresh || skip {
            (a.scene, a.from, a.fade) = (scene, a.now.pose.clone(), fade);
        }
        if fresh {
            a.moves.since = 0.0;
        }
        if role == Role::Neosae && !talk {
            a.thrown.iter_mut().for_each(|h| h.1 += 1);
            a.thrown.retain(|h| h.1 <= nest::ALOFT);
            if matches!(scene.4, neosae::Way::Tiles | neosae::Way::Drop) && nest::throws(b) {
                // 지난 틱에 쥐고 있던 자리에서 떠나야 손에서 튀지 않는다.
                let look = Look::new(bones, &a.now.pose, a.now.spin, Mat4::from_rotation_translation(Quat::from_rotation_y(a.now.yaw), a.at));
                a.thrown.push((look.grip("HandR", neosae_moves::TILE).w_axis.truncate(), 1));
            }
        }
        a.ticks = b.ticks;
        let moved = b.pos - a.at;
        a.at = b.pos;
        let far = moved.length() > JUMP;
        let left = around(a.now.yaw, yaw(b.facing));
        // 말을 꺼낼 때는 화면도 잘리므로, 너새가 등을 보인 채 첫마디를 하지 않게 곧바로 돌아서 있다.
        let turn = if far || role == Role::Neosae && fresh && talk { left } else { (left * 0.25).clamp(-SPIN, SPIN) };
        let heading = a.now.yaw + turn;
        let m = &mut a.moves;
        m.clock += DT;
        m.since += DT;
        m.talk = talk;
        if b.facing != a.aim || left.abs() < 0.01 {
            (a.aim, m.swung) = (b.facing, 0.0);
        }
        m.swung += turn;
        m.yaw = heading;
        // 빠르기는 조금 뭉개서, 섰다 가는 몸이 뚝뚝 끊기지 않게 한다.
        let go = Quat::from_rotation_y(-heading) * if far || talk { Vec3::ZERO } else { moved / DT };
        m.go += (go - m.go) * 0.2;
        m.turn += (turn / DT - m.turn) * 0.3;
        // 걷는 것보다 빠르면 보폭도 커진다. 그러지 않으면 큰 몸이 종종걸음을 친다.
        m.far -= go.z * DT / (go.z.abs() / 3.0).sqrt().max(1.0);
        m.down = if b.hp > 0.0 { 0.0 } else { m.down + DT };
        // 번쩍임은 눈을 위해 드물게 하지만, 몸은 맞을 때마다 움찔한다. 지키는 동안에는 버틴다.
        let hit = if b.guard { 0.0 } else { ((a.hp - b.hp) / HEAVY).clamp(0.0, 1.0).sqrt() };
        let hit = if burst || b.dazed > a.dazed { 1.0 } else { hit };
        m.flinch = (m.flinch * 0.86).max(hit);
        (a.hp, a.dazed) = (b.hp, b.dazed);
        m.fell = fell;
        // 주저앉은 몸은 통째로 젖히면 지붕에 묻힌다.
        let lean = m.flinch * (1.0 - (fell - 17.0) / 11.0).clamp(0.0, 1.0);

        let (mut pose, rates) = troupe.strike(role, b, m);
        for (spin, rate) in m.spin.iter_mut().zip(rates) {
            *spin += rate * DT;
        }
        if a.fade > 0 {
            a.fade -= 1;
            let t = 1.0 - a.fade as f32 / fade as f32;
            let t = t * t * (3.0 - 2.0 * t);
            let mixed = a.from.mix(&pose, t);
            // 무릎을 굽힌 자세끼리 각도로 섞으면 디딘 발이 지붕에 묻힌다. 묻힌 만큼 몸을 든다.
            let sunk = |foot: &str| {
                let [from, to, now] = [&a.from, &pose, &mixed].map(|p| bones.place(p)[bones.find(foot)].w_axis.y);
                from + (to - from) * t - now
            };
            let lift = if role == Role::Neosae { sunk("ToesR").max(sunk("ToesL")).max(0.0) } else { 0.0 };
            pose = mixed;
            if lift > 0.0 {
                pose.bones[bones.find("Hips")].shift.y += lift;
            }
        }
        // 섞기 시작하는 자세에 출렁임이 두 번 들어가지 않게, 출렁임은 섞은 뒤에 더한다.
        let steady = pose.clone();
        let root = Mat4::from_rotation_translation(Quat::from_rotation_y(heading), b.pos);
        trail(bones, role.sways(), &mut pose, root, &mut a.tips, far);
        if a.fade == 0 {
            a.from = steady;
        }
        let spin = m.spin;
        // 놓친 줄은 한 번에 처지지 않고 제 무게로 늘어지고, 일어나며 되감는다.
        let slack = (a.now.slack + 1.0 / FALL as f32).min(b.dazed as f32 / TIGHTEN as f32).min(1.0);
        a.before = std::mem::replace(&mut a.now, Frame { pose, yaw: heading, spin, lean, slack });
        self.acting = Some(a);
    }

    /// 지금 자세의 `Moves::fell`과 뼈의 자리.
    #[cfg(test)]
    pub fn bones(&self, troupe: &Troupe) -> (f32, Vec<Vec3>) {
        let a = self.acting.as_ref().expect("동작");
        (a.moves.fell, troupe.of(a.role).place(&a.now.pose).iter().map(|m| m.w_axis.truncate()).collect())
    }

    /// 떨어지기 시작한 지 `ticks`틱인 기와가 너새의 손을 떠난 자리. 겹친 동작으로 던졌거나 날면서 떨군 것은 없다.
    pub fn threw(&self, ticks: u32) -> Option<Vec3> {
        self.acting.as_ref()?.thrown.iter().find(|h| h.1 == ticks).map(|h| h.0)
    }

    /// 두 틱 사이의 `t`에서의 모습.
    fn look<'a>(&self, troupe: &'a Troupe, b: &Boss, t: f32) -> Option<(&Acting, Look<'a>)> {
        let a = self.acting.as_ref().filter(|a| a.role == Role::of(b))?;
        let pose = a.before.pose.mix(&a.now.pose, t);
        let spin = std::array::from_fn(|i| a.before.spin[i] + (a.now.spin[i] - a.before.spin[i]) * t);
        let heading = a.before.yaw + (a.now.yaw - a.before.yaw) * t;
        // 어느 동작을 하던 중이든 몸이 통째로 뒤로 밀리며 젖혀진다.
        let lean = a.before.lean + (a.now.lean - a.before.lean) * t;
        let turn = Quat::from_rotation_y(heading);
        let at = b.prev_pos.lerp(b.pos, t) + turn * Vec3::Z * lean * 0.22;
        Some((a, Look::new(troupe.of(a.role), &pose, spin, Mat4::from_rotation_translation(turn * Quat::from_rotation_x(lean * 0.16), at))))
    }

    /// 너새의 오른손이 지금 있는 자리. 그물 줄과 던진 기와가 여기서 나온다.
    pub fn hand(&self, troupe: &Troupe, b: &Boss, t: f32) -> Option<Vec3> {
        let (_, look) = self.look(troupe, b, t).filter(|l| l.0.role == Role::Neosae)?;
        Some(look.grip("HandR", neosae_moves::TILE).w_axis.truncate())
    }

    /// 당목이 밧줄을 감아쥔 왼손의 자리와, 볕뉘가 지팡이를 쥔 데.
    pub fn fist(&self, troupe: &Troupe, b: &Boss, t: f32) -> Option<Vec3> {
        let (a, look) = self.look(troupe, b, t)?;
        if a.role == Role::Byeotnwi {
            return Some(look.spot("Staff", byeotnwi::GRIP));
        }
        let look = Some(look).filter(|_| a.role == Role::Dangmok)?;
        Some(look.grip("CurlL", Vec3::ZERO).w_axis.truncate())
    }

    /// 두 틱 사이의 `t`에서 그린다.
    pub fn draw(&self, troupe: &Troupe, s: &mut Stage, b: &Boss, t: f32, time: f32) {
        let at = b.prev_pos.lerp(b.pos, t);
        let Some((a, look)) = self.look(troupe, b, t) else {
            return troupe.still(s, b, at, time);
        };
        a.role.draw(s, b, &look, time);
        if a.role == Role::Neosae {
            // 넘어지면 손의 얼레도 몸을 따라 눕는다.
            let body = look.frame("Hips").to_scale_rotation_translation().1;
            let slack = a.before.slack + (a.now.slack - a.before.slack) * t;
            // 말하는 동안에는 줄을 늦춘다. 팽팽한 줄은 얼굴을 가로지른다.
            let slack = if a.moves.talk { 1.0 } else { slack };
            nest::reel(s.out, b, look.grip("HandL", neosae_moves::GRIP).w_axis.truncate(), body, slack * slack);
            if matches!(a.scene.4, neosae::Way::Tiles | neosae::Way::Drop | neosae::Way::Net) && !a.scene.3 {
                nest::held(s.out, b, look.grip("HandR", neosae_moves::TILE));
            }
            // 엉덩방아를 찧은 자리에서 먼지가 낮게 인다.
            let age = a.moves.fell + t - neosae::SEATED;
            if age >= 0.0 {
                let foot = at.with_y(at.y - b.home.y + 0.05) - b.facing * (1.25 - neosae::AHEAD);
                fx::slam(s.out, foot, 1.4, age);
                fx::rubble(s.out, foot, age, (10, 0.3), fx::GRIT, 9);
            }
        }
    }
}

/// 늘어진 뼈의 끝을 용수철로 매달아 몸을 뒤따르게 한다.
pub fn trail(bones: &Bones, sways: &[Sway], pose: &mut Pose, root: Mat4, tips: &mut Vec<(Vec3, Vec3)>, reset: bool) {
    for (n, sway) in sways.iter().enumerate() {
        let i = bones.find(sway.bone);
        let world = root * bones.place(pose)[i];
        let (from, tip) = (world.w_axis.truncate(), world.transform_point3(sway.tip.into()));
        if n >= tips.len() || reset {
            tips.truncate(n);
            tips.push((tip, Vec3::ZERO));
        }
        let (at, speed) = &mut tips[n];
        *speed += ((tip - *at) * sway.stiff - *speed * sway.damp) * DT;
        *at += *speed * DT;
        let (still, now) = ((tip - from).normalize_or(Vec3::Y), (*at - from).normalize_or(Vec3::Y));
        let (axis, angle) = Quat::from_rotation_arc(still, now).to_axis_angle();
        let turn = Quat::from_axis_angle(axis, angle.min(sway.most.to_radians()));
        if angle > sway.most.to_radians() {
            // 끝도 한계에 붙잡아 두어, 관절 반대쪽을 지나며 머리카락이 휙 뒤집히지 않게 한다.
            *at = from + turn * still * (tip - from).length();
        }
        let (_, spun, _) = world.to_scale_rotation_translation();
        pose.bones[i].turn *= spun.inverse() * turn * spun;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::{Meshes, build};
    use sim::World;
    use sim::level::Level;

    /// 어느 세기의 어느 동작에서도 자세가 깨지지 않고, 한 틱 사이에 `most`보다 멀리 튀지 않는다.
    fn smooth(place: Place, acts: std::ops::Range<u32>, most: f32) {
        let troupe = Troupe::load();
        // 마을에는 너새가 없어서 무대를 따로 연다.
        let world = World::new(if place == Place::Roof { sim::garden::nest::level() } else { Level::of(place) });
        let start = world.level.floor.as_ref().and_then(|f| f.boss.clone()).expect("보스");
        let mut jumps = vec![];
        for (act, level) in acts.flat_map(|act| (1..=3).map(move |level| (act, level))) {
            let mut b = Boss { act, level, ..start.clone() };
            let mut puppet = Puppet::default();
            let mut last: Option<(Role, Vec<Vec3>)> = None;
            for (dazed, hp, long) in [(0, b.max, 700), (60, b.max, 120), (0, 0.0, 120)] {
                (b.dazed, b.hp) = (dazed, hp);
                for tick in 1..long {
                    b.ticks = tick;
                    puppet.tick(&troupe, Some(&b), (false, false));
                    let a = puppet.acting.as_ref().expect("동작");
                    let bones = troupe.of(a.role);
                    let now: Vec<Vec3> = bones.place(&a.now.pose).iter().map(|m| m.w_axis.truncate()).collect();
                    assert!(now.iter().all(|p| p.is_finite() && p.length() < 12.0), "{place:?} {act} {tick}: 뼈가 날아갔다");
                    if let Some((_, last)) = last.as_ref().filter(|l| l.0 == a.role) {
                        let far = now.iter().zip(last).map(|(p, q)| p.distance(*q)).enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).expect("뼈");
                        if far.1 > most {
                            jumps.push(format!("동작 {act} 세기 {level} 틱 {tick}: {} {:.2}", bones.names[far.0], far.1));
                        }
                    }
                    last = Some((a.role, now));
                }
            }
        }
        assert!(jumps.is_empty(), "{place:?}에서 뼈가 튀었다\n{}", jumps.join("\n"));
    }

    #[test]
    fn palang_moves_smoothly() {
        smooth(Place::Garden, 0..11, 0.7);
    }

    #[test]
    fn neosae_moves_smoothly() {
        // 날개가 다른 보스보다 길어 끝이 멀리 간다.
        smooth(Place::Roof, 0..11, 1.1);
    }

    #[test]
    fn jekkak_moves_smoothly() {
        smooth(Place::Clock, 0..12, 0.7);
    }

    #[test]
    fn dangmok_moves_smoothly() {
        // 긴 망치의 끝이 멀리 간다.
        smooth(Place::Belfry, 0..12, 1.3);
    }

    #[test]
    fn greng_moves_smoothly() {
        // 긴 곱자의 끝과 등의 짐이 멀리 간다.
        smooth(Place::Keep, 0..20, 0.9);
    }

    #[test]
    fn byeotnwi_moves_smoothly() {
        // 긴 자의 끝에 맨 등이 멀리 간다.
        smooth(Place::Steeple, 0..sim::throne::act::SILL + 1, 0.9);
    }

    #[test]
    fn golem_moves_smoothly() {
        // 팔꿈치가 몸에서 멀어, 돌기 시작할 때 멀리 간다.
        smooth(Place::Crystal, 0..12, 0.9);
    }

    #[test]
    fn thief_moves_smoothly() {
        smooth(Place::Heart, 0..29, 0.7);
    }

    #[test]
    fn ari_moves_smoothly() {
        // 팔이 다른 보스보다 길어 같은 각도를 휘둘러도 손끝이 멀리 간다.
        smooth(Place::Throne, 0..13, 1.1);
    }

    /// 정점의 뼈 번호가 뼈대 안에 있고 비율의 합이 1이다.
    #[test]
    fn skins_follow_the_bones() {
        let Meshes { vertices, ranges, .. } = build();
        let troupe = Troupe::load();
        for (role, shape) in [(Role::Palang, Shape::Palang), (Role::Palang, Shape::PalangFace), (Role::Palang, Shape::PalangHair), (Role::Palang, Shape::PalangArms), (Role::Palang, Shape::PalangGold), (Role::Jekkak, Shape::Jekkak), (Role::Jekkak, Shape::JekkakFace), (Role::Jekkak, Shape::JekkakEyes), (Role::Jekkak, Shape::JekkakEmber), (Role::Golem, Shape::Golem), (Role::Golem, Shape::GolemCrystal), (Role::Golem, Shape::GolemCore), (Role::Golem, Shape::GolemCrown), (Role::Thief, Shape::Thief), (Role::Thief, Shape::ThiefArmor), (Role::Thief, Shape::ThiefRunes), (Role::Thief, Shape::ThiefEyes), (Role::Cloud, Shape::Cloud), (Role::Ari, Shape::Ari), (Role::Ari, Shape::AriHead), (Role::Ari, Shape::AriArms), (Role::Neosae, Shape::NeosaeHead), (Role::Neosae, Shape::Neosae), (Role::Neosae, Shape::NeosaeWings), (Role::Neosae, Shape::NeosaeNeedle), (Role::Neosae, Shape::NeosaeReel)] {
            let count = troupe.of(role).names.len();
            for vertex in &vertices[ranges[shape as usize].start as usize..ranges[shape as usize].end as usize] {
                assert!(vertex.joints.iter().all(|&j| usize::from(j) < count), "{shape:?}");
                assert!(vertex.weights.iter().map(|&w| u32::from(w)).sum::<u32>() == 255, "{shape:?}: {:?}", vertex.weights);
            }
        }
    }
}
