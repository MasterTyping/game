//! 뼈대와 동작. 동작은 `assets/heroes.py`가 GLB에 담고, 여기서 캐릭터의 상태에 맞게 고르고 섞는다.

use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use gltf::animation::util::ReadOutputs;
use sim::{DT, Player, STOMP_HIT, STOMP_TICKS, Special};
use std::f32::consts::{PI, TAU};

/// GLB에 담긴 동작의 이름과 같다.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Clip {
    Idle,
    Walk,
    Jog,
    Sprint,
    /// 한쪽 무릎을 든 점프.
    Air,
    /// 두 무릎을 모은 점프.
    Tuck,
    Land,
    Dance,
    Glide,
    Hang,
    Curl,
}

const CLIPS: [Clip; 11] = [
    Clip::Idle,
    Clip::Walk,
    Clip::Jog,
    Clip::Sprint,
    Clip::Air,
    Clip::Tuck,
    Clip::Land,
    Clip::Dance,
    Clip::Glide,
    Clip::Hang,
    Clip::Curl,
];

struct Joint {
    name: String,
    /// 부모는 항상 자신보다 앞에 있다.
    parent: Option<usize>,
    at: Vec3,
    turn: Quat,
    inverse_bind: Mat4,
}

enum Keys {
    Move(Vec<Vec3>),
    Turn(Vec<Quat>),
}

struct Track {
    joint: usize,
    times: Vec<f32>,
    keys: Keys,
}

struct Motion {
    length: f32,
    tracks: Vec<Track>,
}

pub struct Skeleton {
    joints: Vec<Joint>,
    /// `Clip` 순서와 같다.
    motions: Vec<Motion>,
}

/// 관절마다 부모에 대한 회전. 위치는 맨 위 관절인 엉덩이만 움직인다.
#[derive(Clone)]
struct Pose {
    hips: Vec3,
    turns: Vec<Quat>,
}

impl Pose {
    fn mix(&self, to: &Pose, t: f32) -> Pose {
        self.mix_by(to, |_| t)
    }

    fn mix_by(&self, to: &Pose, weight: impl Fn(usize) -> f32) -> Pose {
        Pose {
            hips: self.hips.lerp(to.hips, weight(0)),
            turns: self.turns.iter().zip(&to.turns).enumerate().map(|(i, (a, b))| a.slerp(*b, weight(i))).collect(),
        }
    }
}

impl Skeleton {
    pub fn load(glb: &[u8]) -> Self {
        let file = gltf::Gltf::from_slice(glb).expect("GLB를 읽을 수 없습니다");
        let blob = file.blob.as_deref();
        let skin = file.skins().next().expect("GLB에 뼈대가 없습니다");
        let nodes: Vec<_> = skin.joints().collect();
        let binds = skin.reader(|_| blob).read_inverse_bind_matrices().expect("뼈대의 기본 자세가 없습니다");
        let joints: Vec<_> = nodes
            .iter()
            .zip(binds)
            .map(|(node, bind)| {
                let (at, turn, _) = node.transform().decomposed();
                Joint {
                    name: node.name().expect("이름 없는 뼈").to_owned(),
                    parent: nodes.iter().position(|n| n.children().any(|c| c.index() == node.index())),
                    at: at.into(),
                    turn: Quat::from_array(turn),
                    inverse_bind: Mat4::from_cols_array_2d(&bind),
                }
            })
            .collect();
        assert!(joints.iter().enumerate().all(|(i, j)| j.parent.is_none_or(|p| p < i)), "뼈의 순서가 맞지 않습니다");
        let motions = CLIPS
            .iter()
            .map(|clip| {
                let name = format!("{clip:?}");
                // 변신한 모습은 자기가 쓰는 동작만 담고 있다. 없는 동작은 기본 자세가 된다.
                let motion = file.animations().find(|a| a.name() == Some(&name));
                let tracks: Vec<_> = motion
                    .iter()
                    .flat_map(|motion| motion.channels())
                    .filter_map(|channel| {
                        let joint = nodes.iter().position(|n| n.index() == channel.target().node().index())?;
                        let reader = channel.reader(|_| blob);
                        let keys = match reader.read_outputs()? {
                            ReadOutputs::Rotations(r) => Keys::Turn(r.into_f32().map(Quat::from_array).collect()),
                            ReadOutputs::Translations(t) if joint == 0 => Keys::Move(t.map(Vec3::from).collect()),
                            _ => return None,
                        };
                        Some(Track { joint, times: reader.read_inputs()?.collect(), keys })
                    })
                    .collect();
                Motion { length: tracks.iter().filter_map(|t| t.times.last()).fold(DT, |a, &b| a.max(b)), tracks }
            })
            .collect();
        Self { joints, motions }
    }

    /// `Look::bones`에서 그 뼈의 자리.
    pub fn joint(&self, name: &str) -> usize {
        self.joints.iter().position(|j| j.name == name).expect("없는 뼈")
    }

    fn length(&self, clip: Clip) -> f32 {
        self.motions[clip as usize].length
    }

    fn sample(&self, clip: Clip, time: f32) -> Pose {
        let mut pose = Pose { hips: self.joints[0].at, turns: self.joints.iter().map(|j| j.turn).collect() };
        for track in &self.motions[clip as usize].tracks {
            let next = track.times.partition_point(|&t| t <= time).clamp(1, track.times.len().max(2) - 1);
            let (a, b) = (next - 1, next.min(track.times.len() - 1));
            let span = track.times[b] - track.times[a];
            let t = if span > 0.0 { ((time - track.times[a]) / span).clamp(0.0, 1.0) } else { 0.0 };
            match &track.keys {
                Keys::Move(keys) => pose.hips = keys[a].lerp(keys[b], t),
                Keys::Turn(keys) => pose.turns[track.joint] = keys[a].slerp(keys[b], t),
            }
        }
        pose
    }

    fn looped(&self, clip: Clip, cycles: f32) -> Pose {
        self.sample(clip, cycles.rem_euclid(1.0) * self.length(clip))
    }

    /// 기본 자세의 정점을 자세에 맞는 곳으로 옮기는 행렬. 정점이 가리키는 뼈 번호 순서다.
    fn matrices(&self, pose: &Pose) -> Vec<Mat4> {
        self.world(pose).iter().zip(&self.joints).map(|(m, j)| *m * j.inverse_bind).collect()
    }

    /// 자세를 잡은 관절의 자리.
    fn world(&self, pose: &Pose) -> Vec<Mat4> {
        let mut world: Vec<Mat4> = Vec::with_capacity(self.joints.len());
        for (i, joint) in self.joints.iter().enumerate() {
            let at = if i == 0 { pose.hips } else { joint.at };
            let local = Mat4::from_rotation_translation(pose.turns[i], at);
            world.push(joint.parent.map_or(local, |p| world[p] * local));
        }
        world
    }

    /// 대롱을 쥔 오른팔을 들어 고리를 입 앞에 댄 자세. 머리를 따라 움직인다.
    fn blowing(&self, pose: &Pose) -> Pose {
        let head = self.joint("Head");
        let face = self.world(pose)[head] * self.joints[head].inverse_bind;
        // 기본 자세의 팔은 +x로 뻗어 있다. 엄지 쪽(-z)이 대롱의 끝, 손끝(+x)이 부는 쪽이 된다.
        let tip = Vec3::new(-0.3, 0.9, -0.3).normalize();
        let ahead = Vec3::NEG_Z.reject_from_normalized(tip).normalize();
        let grip = Quat::from_mat4(&face) * Quat::from_mat3(&Mat3::from_cols(ahead, ahead.cross(tip), -tip));
        self.reach(pose, "R", face.transform_point3(WRIST), grip)
    }

    /// 몸을 숙이고 두 손바닥을 공에 댄 자세. `ball`은 앞(-z)을 보고 선 몸에서 공의 가운데까지다.
    fn pushing(&self, pose: &Pose, ball: Vec3) -> Pose {
        let mut pose = pose.clone();
        // 팔이 짧아 몸을 공 쪽으로 붙인다. 공의 귀퉁이를 밀 때는 더 멀다.
        pose.hips.z -= (-ball.z - 1.17).clamp(0.0, 0.4);
        for (name, lean) in [("Spine", -0.3), ("Chest", -0.16), ("Head", 0.5)] {
            let i = self.joint(name);
            pose.turns[i] = Quat::from_rotation_x(lean) * pose.turns[i];
        }
        for (side, s) in [("L", -1.0), ("R", 1.0)] {
            // 손끝은 위로, 손바닥은 앞으로, 엄지는 안쪽으로 둔다.
            let grip = Quat::from_mat3(&Mat3::from_cols(Vec3::Y * s, Vec3::Z * s, Vec3::X));
            pose = self.reach(&pose, side, palm(ball, s) + Vec3::new(0.0, -0.06, 0.06), grip);
        }
        pose
    }

    /// 오른발을 `knee`(0~1)만큼 든 자세. 들 때는 몸을 젖히고 내리찍으면 숙인다.
    fn stomping(&self, pose: &Pose, knee: f32) -> Pose {
        let mut pose = pose.clone();
        let hold = 1.0 - knee;
        for (name, bend) in [("ThighR", 1.7 * knee + 0.25 * hold), ("ShinR", -1.5 * knee - 0.25 * hold), ("FootR", 0.3 * knee)] {
            let i = self.joint(name);
            pose.turns[i] = Quat::from_rotation_x(bend) * self.joints[i].turn;
        }
        for (name, lean) in [("Spine", 0.22 * knee - 0.24 * hold), ("Chest", 0.12 * knee - 0.14 * hold), ("Head", 0.2 * hold - 0.2 * knee)] {
            let i = self.joint(name);
            pose.turns[i] = Quat::from_rotation_x(lean) * pose.turns[i];
        }
        pose
    }

    /// 한 팔(`L`이나 `R`)을 굽혀 손목을 `to`에 두고 손을 `grip`으로 돌린 자세.
    fn reach(&self, pose: &Pose, side: &str, to: Vec3, grip: Quat) -> Pose {
        let mut pose = pose.clone();
        let [arm, fore, hand] = ["Arm", "Fore", "Hand"].map(|part| self.joint(&format!("{part}{side}")));
        let out = if side == "R" { Vec3::X } else { Vec3::NEG_X };
        let world = self.world(&pose);
        let rest = |i: usize| self.joints[i].inverse_bind.inverse();
        let (upper, lower) = ((rest(fore).w_axis - rest(arm).w_axis).length(), (rest(hand).w_axis - rest(fore).w_axis).length());

        let way = to - world[arm].w_axis.truncate();
        let far = way.length().clamp(0.05, (upper + lower) * 0.99);
        let way = way.normalize_or(Vec3::NEG_Z);
        // 팔꿈치는 아래 바깥쪽으로 굽힌다.
        let bend = (out * 0.5 - Vec3::Y).reject_from_normalized(way).normalize_or(out);
        let along = (upper * upper + far * far - lower * lower) / (2.0 * upper * far);
        let elbow = way * along + bend * (1.0 - along * along).max(0.0).sqrt();
        let wrist = (way * far - elbow * upper).normalize();

        let mut parent = Quat::from_mat4(&world[self.joints[arm].parent.expect("어깨의 부모")]);
        for (i, turn) in [(arm, Quat::from_rotation_arc(out, elbow)), (fore, Quat::from_rotation_arc(out, wrist)), (hand, grip)] {
            let turned = turn * Quat::from_mat4(&rest(i));
            pose.turns[i] = parent.inverse() * turned;
            parent = turned;
        }
        pose
    }

    /// 오른손에 쥔 대롱의 자리. `bones`는 `Look::bones`다.
    pub fn wand(&self, bones: &[Mat4]) -> Mat4 {
        let hand = self.joint("HandR");
        let palm = self.joints[hand].inverse_bind.inverse().w_axis.truncate() + Vec3::X * 0.05;
        let turn = Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_Y, Vec3::NEG_Z, Vec3::X));
        bones[hand] * Mat4::from_scale_rotation_translation(Vec3::splat(WAND_SIZE), turn, palm) * Mat4::from_translation(Vec3::Y * 0.3)
    }
}

/// 공을 짚는 손바닥의 자리. `s`는 왼쪽이 -1, 오른쪽이 1이다.
fn palm(ball: Vec3, s: f32) -> Vec3 {
    let at = Vec3::new(s * 0.13, 0.42, 0.0);
    let side = (at - ball - Vec3::Y * FILM_RISE).with_z(0.0);
    at.with_z(ball.z + (FILM * FILM - side.length_squared()).max(0.0).sqrt())
}

/// 공을 감싼 비누막의 반지름. 밟고 선 발이 조금 잠길 만큼 크다.
pub const FILM: f32 = 0.78;
/// 막이 바닥에 묻히지 않게 공의 가운데보다 올린 높이.
pub const FILM_RISE: f32 = 0.06;
/// 불 때 손목의 자리. 기본 자세에서 잰 좌표다.
const WRIST: Vec3 = Vec3::new(0.076, 0.512, -0.144);
/// 바꾸면 고리가 입에 닿게 `WRIST`도 옮긴다.
const WAND_SIZE: f32 = 0.35;
/// 대롱의 고리 한가운데. `Skeleton::wand`의 좌표다.
pub const RING: Vec3 = Vec3::new(0.0, 0.45, 0.0);

#[derive(Clone, Copy, PartialEq)]
enum State {
    Move,
    Air,
    Land,
    Curl,
    Glide,
    Hang,
    /// 거친 벽에 붙어 미끄러진다.
    Slide,
    /// 벽을 박찬다.
    Kick,
    /// 구르는 공 위에서 발을 놀린다.
    Ride,
    Dance,
}

/// 목표를 쫓아가며 출렁이는 값.
#[derive(Clone, Copy, Default)]
struct Spring {
    value: Vec2,
    speed: Vec2,
}

impl Spring {
    fn tick(&mut self, target: Vec2, stiffness: f32, damping: f32) {
        self.speed += ((target - self.value) * stiffness - self.speed * damping) * DT;
        self.value += self.speed * DT;
    }
}

/// 한 틱의 결과. 두 틱 사이는 섞어서 그린다.
#[derive(Clone)]
struct Frame {
    pose: Pose,
    beast: Pose,
    change: f32,
    stretch: f32,
    push: Vec3,
}

/// 한 캐릭터의 두 모습.
pub struct Cast {
    pub kid: Skeleton,
    /// 변신한 모습. 1P는 고양이, 2P는 새.
    pub beast: Skeleton,
}

/// 화면에 그릴 모습 하나.
pub struct Look {
    pub beast: bool,
    pub bones: Vec<Mat4>,
    /// 위아래로 늘어난 정도.
    pub stretch: f32,
    /// 변신하는 동안 작아졌다 커진다.
    pub size: f32,
    /// 변신이 진행된 정도. 0은 아이, 1은 동물이다.
    pub change: f32,
    /// 밀고 있는 공 쪽. 길이는 그쪽으로 돌아선 정도다.
    pub push: Vec3,
    /// 두 손으로 공을 짚어 대롱을 쥘 수 없다.
    pub palms: bool,
}

/// 캐릭터 하나의 동작 상태. 규칙(sim)에는 영향을 주지 않는다.
pub struct Animator {
    state: State,
    /// 지금 상태가 된 뒤 흐른 시간.
    clock: f32,
    /// 걸음의 위치. 1이 두 걸음이다.
    stride: f32,
    /// 바뀌기 전의 자세와, 거기서 넘어오는 남은 틱.
    from: Pose,
    fade: u32,
    /// 마지막으로 방울을 분 뒤 흐른 시간.
    blown: f32,
    /// 대롱을 입 앞으로 올린 정도.
    raise: f32,
    /// 상자를 들어 팔을 올린 정도.
    lift: f32,
    /// 공을 짚고 버티는 정도와, 마지막으로 짚은 공의 가운데까지.
    brace: f32,
    ball: Vec3,
    /// 변신을 유지할 남은 틱.
    wild: u32,
    /// 고양이가 뛰어오른 정도.
    leap: f32,
    airborne: u32,
    fall: f32,
    facing: Vec3,
    pub cooldown: u32,
    stretch: Spring,
    /// x는 위아래, y는 좌우.
    tail: Spring,
    now: Frame,
    before: Frame,
}

const FADE: u32 = 8;
/// 잠깐 발이 뜬 것은 점프로 보지 않는다.
const GRACE: u32 = 4;
/// 변신이 풀리기 전에 버티는 틱. 짧게 끊어 눌러도 깜박이지 않게 한다.
const HOLD: u32 = 14;
const CHANGE_TICKS: f32 = 10.0;

impl Animator {
    pub fn new(cast: &Cast) -> Self {
        let pose = cast.kid.sample(Clip::Idle, 0.0);
        let frame = Frame { pose: pose.clone(), beast: cast.beast.sample(Clip::Idle, 0.0), change: 0.0, stretch: 0.0, push: Vec3::ZERO };
        Self {
            state: State::Move,
            clock: 0.0,
            stride: 0.0,
            from: pose,
            fade: 0,
            blown: f32::MAX,
            raise: 0.0,
            lift: 0.0,
            brace: 0.0,
            ball: Vec3::NEG_Z,
            wild: 0,
            leap: 0.0,
            airborne: 0,
            fall: 0.0,
            facing: Vec3::NEG_Z,
            cooldown: 0,
            stretch: Spring::default(),
            tail: Spring::default(),
            now: frame.clone(),
            before: frame,
        }
    }

    /// 규칙이 한 틱 나아간 뒤에 부른다.
    pub fn tick(&mut self, cast: &Cast, p: &Player, carrying: bool, won: bool) {
        let skeleton = &cast.kid;
        // 공을 미는 사람은 공에 막혀 속도가 0이고, 공이 몸을 옮긴다.
        let speed = if p.push.is_some() { (p.pos - p.prev_pos).with_y(0.0).length() / DT } else { p.speed() };
        if p.ground.is_some() {
            if self.airborne > GRACE {
                // 세게 떨어질수록 납작해진다.
                self.stretch.speed.x -= (self.fall * 0.45).min(7.0);
            }
            self.airborne = 0;
        } else {
            if self.airborne == 0 && p.vel.y > 4.0 {
                self.stretch.speed.x += 3.5;
            }
            self.airborne += 1;
            self.fall = -p.vel.y;
        }
        let flying = self.airborne > GRACE || (self.airborne > 0 && p.vel.y > 2.0);
        let landing = (self.state == State::Air && !flying) || (self.state == State::Land && self.clock < 0.45);

        let state = if p.sliding.is_some() {
            State::Slide
        } else if p.kicking() {
            State::Kick
        } else if p.ride.is_some() {
            State::Ride
        } else if p.rolling || p.pounding || p.flip > 0 {
            State::Curl
        } else if p.hook.is_some() {
            State::Hang
        } else if p.gliding {
            State::Glide
        } else if flying {
            State::Air
        } else if speed < 1.0 && landing {
            State::Land
        } else if speed < 1.0 && won {
            State::Dance
        } else {
            State::Move
        };
        self.clock += DT;
        if state != self.state {
            self.state = state;
            self.clock = 0.0;
            self.from = self.now.pose.clone();
            self.fade = FADE;
        }

        let name = |i: usize| skeleton.joints[i].name.as_str();
        let is_arm = |i: usize| ["Arm", "Fore", "Hand"].iter().any(|part| name(i).starts_with(part));
        // 빠를수록 자주 딛지만, 다리가 헛돌아 보이지 않게 한계를 둔다.
        self.stride += (0.6 + speed * 0.125).min(2.5) * DT;
        let mut pose = match state {
            State::Move => self.locomotion(skeleton, speed),
            // 올라갈 때는 한쪽 무릎을 들고, 떨어질 때는 두 무릎을 모은다.
            State::Air => {
                let falling = ((4.0 - p.vel.y) / 10.0).clamp(0.0, 1.0);
                skeleton.looped(Clip::Air, self.clock).mix(&skeleton.looped(Clip::Tuck, self.clock), falling)
            }
            // 앞부분의 웅크린 순간부터 쓴다.
            State::Land => skeleton.sample(Clip::Land, 0.12 + self.clock * 1.6),
            State::Curl => skeleton.sample(Clip::Curl, 0.0),
            State::Glide => skeleton.sample(Clip::Glide, 0.0),
            State::Hang => skeleton.sample(Clip::Hang, 0.0),
            // 팔로 벽을 짚고 무릎을 모은다.
            State::Slide => skeleton.sample(Clip::Tuck, 0.0).mix(&skeleton.sample(Clip::Hang, 0.0), 0.5),
            // 다리를 가장 크게 벌린 순간
            State::Kick => skeleton.looped(Clip::Sprint, 0.25),
            // 공의 윗면은 앞으로 구르므로 뒤로 걷는다. 두 팔은 벌려 균형을 잡는다.
            State::Ride => skeleton.looped(Clip::Jog, -self.clock * 2.4).mix_by(&skeleton.sample(Clip::Glide, 0.0), |i| if is_arm(i) { 1.0 } else { 0.0 }),
            State::Dance => skeleton.looped(Clip::Dance, self.clock / skeleton.length(Clip::Dance)),
        };
        if self.fade > 0 {
            self.fade -= 1;
            let t = 1.0 - self.fade as f32 / FADE as f32;
            pose = self.from.mix(&pose, t * t * (3.0 - 2.0 * t));
        }

        // 다리는 그대로 두고 팔만 바꾼다.
        self.lift += (f32::from(u8::from(carrying)) - self.lift) * 0.25;
        if self.lift > 0.01 {
            pose = pose.mix_by(&skeleton.sample(Clip::Hang, 0.0), |i| if is_arm(i) { self.lift } else { 0.0 });
        }
        // 다리는 그대로 걷고 몸과 팔로 공을 민다.
        let push = p.push.filter(|_| state == State::Move && !carrying);
        self.brace += (f32::from(u8::from(push.is_some())) - self.brace) * 0.25;
        // 밀던 공에서 옆의 공으로 옮겨 갈 때 몸이 홱 돌지 않게 한다.
        self.ball = push.map_or(self.ball, |to| self.ball.lerp(to, (1.0 - self.brace).max(0.15)));
        if self.brace > 0.01 {
            let ahead = Vec3::new(0.0, self.ball.y, -self.ball.with_y(0.0).length());
            pose = pose.mix(&skeleton.pushing(&pose, ahead), self.brace);
        }
        if p.stomp > 0 && matches!(state, State::Move | State::Land) {
            // 번쩍 들어 쿵 찍고, 찍은 뒤에는 잠깐 버티다 푼다. 달리고 있으면 발이 끌리지 않게 바로 푼다.
            const UP: f32 = STOMP_HIT as f32 / 2.0;
            let age = (STOMP_TICKS - p.stomp) as f32;
            let knee = if age < UP { age / UP } else { (1.0 - ((age - UP) / UP).powi(2)).max(0.0) };
            let left = (p.stomp as f32 / 12.0).min(1.0);
            let hold = if age <= STOMP_HIT as f32 { (age / UP).min(1.0) } else { left * (1.0 - speed / 8.0).max(0.0) };
            pose = pose.mix(&skeleton.stomping(&pose, knee), hold);
            if p.stomp == STOMP_TICKS - STOMP_HIT {
                self.stretch.speed.x -= 4.0;
            }
        }
        self.blown += DT;
        if p.cooldown > self.cooldown {
            self.blown = 0.0;
        }
        self.cooldown = p.cooldown;
        // 이어서 부는 동안에는 대롱을 내리지 않는다. 두 손을 쓰는 동안에는 대롱이 없다.
        self.raise += if self.blown < 0.45 && !carrying && p.hook.is_none() { (1.0 - self.raise) * 0.5 } else { -self.raise * 0.15 };
        if self.raise > 0.01 {
            // 훅 부는 순간 고개를 내민다.
            const PUFF: f32 = 0.2;
            let puff = ((self.blown / PUFF).min(1.0) * PI).sin();
            let head = skeleton.joint("Head");
            pose.turns[head] = Quat::from_rotation_x(-0.22 * puff) * pose.turns[head];
            pose = pose.mix_by(&skeleton.blowing(&pose), |i| if is_arm(i) && name(i).ends_with('R') { self.raise } else { 0.0 });
        }

        // 꼬리와 귀는 몸을 뒤늦게 따라간다.
        let turning = self.facing.cross(p.facing).y / DT;
        self.facing = p.facing;
        let wag = if state == State::Move { (self.stride * TAU).sin() * 0.22 } else { 0.0 };
        let target = Vec2::new((speed * 0.035).min(0.6) + (p.vel.y * 0.035).clamp(-0.7, 0.5), wag - (turning * 0.12).clamp(-0.9, 0.9));
        self.tail.tick(target, 90.0, 9.0);
        trail(skeleton, &mut pose, self.tail.value);

        let rest = if flying { (p.vel.y * 0.008).clamp(-0.06, 0.12) } else { 0.0 };
        self.stretch.tick(Vec2::new(rest, 0.0), 320.0, 17.0);

        // 1P는 구르거나 대시할 때 고양이로, 2P는 활공할 때 새로 변신한다.
        let changing = match p.special {
            Special::Strength => p.rolling || p.dash > 0,
            Special::Glide => p.gliding,
        };
        self.wild = if changing {
            HOLD
        } else if carrying || p.hook.is_some() || p.pounding || !p.active() {
            0
        } else {
            self.wild.saturating_sub(1)
        };
        let step = if self.wild > 0 { 1.0 } else { -1.0 } / CHANGE_TICKS;
        let change = (self.now.change + step).clamp(0.0, 1.0);
        let mut beast = match p.special {
            Special::Strength => {
                self.leap += (f32::from(u8::from(flying)) - self.leap) * 0.2;
                cast.beast.looped(Clip::Sprint, self.stride).mix(&cast.beast.sample(Clip::Air, 0.0), self.leap)
            }
            Special::Glide => cast.beast.looped(Clip::Glide, self.clock / cast.beast.length(Clip::Glide)),
        };
        trail(&cast.beast, &mut beast, self.tail.value * 0.6);
        let frame = Frame { pose, beast, change, stretch: self.stretch.value.x.clamp(-0.35, 0.3), push: self.ball.with_y(0.0).normalize_or_zero() * self.brace };
        self.before = std::mem::replace(&mut self.now, frame);
    }

    /// 서기, 걷기, 조깅, 질주를 속도에 맞춰 섞는다. 걸음의 위치가 같아서 섞어도 발이 꼬이지 않는다.
    fn locomotion(&self, skeleton: &Skeleton, speed: f32) -> Pose {
        let gaits = [(0.0, Clip::Idle), (3.0, Clip::Walk), (7.5, Clip::Jog), (14.0, Clip::Sprint)];
        let pose = |clip| match clip {
            Clip::Idle => skeleton.looped(clip, self.clock / skeleton.length(clip)),
            _ => skeleton.looped(clip, self.stride),
        };
        let faster = gaits.iter().position(|g| g.0 > speed).unwrap_or(gaits.len() - 1);
        let ((low, slow), (high, fast)) = (gaits[faster - 1], gaits[faster]);
        pose(slow).mix(&pose(fast), ((speed - low) / (high - low)).min(1.0))
    }

    /// 두 틱 사이의 `t`에서 그릴 모습.
    pub fn look(&self, cast: &Cast, t: f32) -> Look {
        let (a, b) = (&self.before, &self.now);
        let change = a.change + (b.change - a.change) * t;
        let beast = change >= 0.5;
        let bones = if beast { cast.beast.matrices(&a.beast.mix(&b.beast, t)) } else { cast.kid.matrices(&a.pose.mix(&b.pose, t)) };
        Look {
            beast,
            bones,
            stretch: a.stretch + (b.stretch - a.stretch) * t,
            size: 0.3 + 0.7 * (2.0 * change - 1.0).abs(),
            change,
            push: a.push.lerp(b.push, t),
            palms: self.brace > 0.5 && self.raise < 0.1,
        }
    }
}

/// 꼬리와 귀가 몸을 뒤늦게 따라가게 한다. x는 위아래, y는 좌우다.
fn trail(skeleton: &Skeleton, pose: &mut Pose, sway: Vec2) {
    for (joint, turn) in skeleton.joints.iter().zip(&mut pose.turns) {
        let (pitch, yaw) = match joint.name.as_str() {
            "Tail1" => (0.5, 0.5),
            "Tail2" | "Tail3" => (0.35, 0.45),
            "EarL" | "EarR" => (0.55, 0.0),
            _ => continue,
        };
        *turn = Quat::from_rotation_y(sway.y * yaw) * Quat::from_rotation_x(sway.x * pitch) * *turn;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::{BIRD, CAT, ONE, TWO};

    #[test]
    fn blowing_holds_the_ring_at_the_mouth() {
        for glb in [ONE, TWO] {
            let skeleton = Skeleton::load(glb);
            for clip in [Clip::Idle, Clip::Jog, Clip::Sprint, Clip::Air] {
                for i in 0..=10 {
                    let bones = skeleton.matrices(&skeleton.blowing(&skeleton.looped(clip, i as f32 / 10.0)));
                    let ring = skeleton.wand(&bones).transform_point3(RING);
                    // 머리가 움직인 만큼 되돌려 얼굴을 기준으로 잰다.
                    let ring = bones[skeleton.joint("Head")].inverse().transform_point3(ring);
                    assert!(ring.distance(Vec3::new(0.0, 0.72, -0.27)) < 0.12, "{clip:?} {i}: 고리가 {ring}에 있다");
                }
            }
        }
    }

    #[test]
    fn pushing_puts_both_palms_on_the_ball() {
        // 똑바로 밀 때와, 옆으로 비켜서 밀 때
        for (glb, far) in [ONE, TWO].into_iter().flat_map(|glb| [(glb, 1.3), (glb, 1.55)]) {
            let skeleton = Skeleton::load(glb);
            let ball = Vec3::new(0.0, 0.2, -far);
            for clip in [Clip::Idle, Clip::Walk, Clip::Jog] {
                for i in 0..=10 {
                    let bones = skeleton.matrices(&skeleton.pushing(&skeleton.looped(clip, i as f32 / 10.0), ball));
                    for (side, s) in [("L", -1.0), ("R", 1.0)] {
                        let hand = skeleton.joint(&format!("Hand{side}"));
                        let wrist = skeleton.joints[hand].inverse_bind.inverse().w_axis.truncate();
                        let gap = bones[hand].transform_point3(wrist + Vec3::X * s * 0.06).distance(palm(ball, s));
                        assert!(gap < 0.2, "{far} {clip:?} {i} {side}: 손이 공에서 {gap} 떨어졌다");
                    }
                }
            }
        }
    }

    #[test]
    fn clips_fit_the_models() {
        for (glb, clips) in [(ONE, &CLIPS[..]), (TWO, &CLIPS), (CAT, &[Clip::Sprint, Clip::Air]), (BIRD, &[Clip::Glide])] {
            let skeleton = Skeleton::load(glb);
            // 기본 자세의 정점은 제자리에 있어야 한다.
            let rest = Pose { hips: skeleton.joints[0].at, turns: skeleton.joints.iter().map(|j| j.turn).collect() };
            assert!(skeleton.matrices(&rest).iter().all(|m| m.abs_diff_eq(Mat4::IDENTITY, 1e-3)));
            for &clip in clips {
                assert!(!skeleton.motions[clip as usize].tracks.is_empty(), "{clip:?} 동작이 없다");
            }
            if clips.len() < CLIPS.len() {
                continue;
            }
            let sole = Vec3::new(0.066, -0.49, 0.0);
            let foot = |side| skeleton.joints.iter().position(|j| j.name == format!("Foot{side}")).unwrap();
            for clip in [Clip::Idle, Clip::Walk, Clip::Jog, Clip::Sprint, Clip::Land, Clip::Dance] {
                for i in 0..=20 {
                    let bones = skeleton.matrices(&skeleton.looped(clip, i as f32 / 20.0));
                    let right = bones[foot("R")].transform_point3(sole).y;
                    let left = bones[foot("L")].transform_point3(sole * Vec3::new(-1.0, 1.0, 1.0)).y;
                    let low = right.min(left);
                    assert!((-0.62..-0.25).contains(&low), "{clip:?} {i}: 발이 {low}에 있다");
                }
            }
        }
    }
}
