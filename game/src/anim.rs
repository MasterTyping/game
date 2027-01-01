//! 뼈대와 동작. 동작은 `assets/wanderers.py`와 `heroes.py`가 GLB에 담고, 여기서 캐릭터의 상태에 맞게 고르고 섞는다.

use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use gltf::animation::util::ReadOutputs;
use sim::{DT, MORPH_BURST, MORPH_TICKS, Player, RADIUS, STOMP_HIT, STOMP_TICKS, Special};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::fx::Step;
use crate::punch::LATCH;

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
    /// 낮게 감았다 왼쪽 위로 올려 베기.
    Rise,
    /// 왼쪽에서 오른쪽 위로 되받아 베기.
    Back,
    /// 한 바퀴 돌아 낮게 가르기.
    Whirl,
    /// 머리 위에서 내리찍기.
    Chop,
    /// 몸을 실어 오른쪽에서 크게 휘두르기.
    Hook,
    /// 무기를 겨누고 선 자세.
    Guard,
    /// 맞고 날아가는 순간.
    Struck,
    /// 한 발을 내밀어 미끄러지며 버티기.
    Skid,
    /// 웅크렸다 뛰어오르기.
    Spring,
    /// 몸을 던져 내리던지기. 끝은 한 무릎을 꿇은 자세다.
    Throw,
}

const CLIPS: [Clip; 21] = [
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
    Clip::Rise,
    Clip::Back,
    Clip::Whirl,
    Clip::Chop,
    Clip::Hook,
    Clip::Guard,
    Clip::Struck,
    Clip::Skid,
    Clip::Spring,
    Clip::Throw,
];

/// 한 번 휘두르는 동작. 숫자는 동작 안의 장면(1초에 30장)이다.
struct Strike {
    clip: Clip,
    /// 앞의 동작이 끝날 무렵 `from`에서 감기 시작해 `coil`에서 멈춘다.
    from: f32,
    coil: f32,
    /// 공격이 떠나는 장면과, 휘두른 힘이 다하는 장면.
    hit: f32,
    end: f32,
    /// 휘두른 힘으로 온몸이 좌우로 도는 바퀴 수.
    spin: f32,
    /// 솟는 높이와 내딛는 거리. 그림만 움직인다.
    hop: f32,
    lunge: f32,
    /// 두 손으로 쥐고 내리찍는다. 받은 동작 대신 `Skeleton::heaving`을 쓴다.
    both: bool,
    /// 땅을 내리찍는다.
    slam: bool,
}

const STRIKE: Strike = Strike { clip: Clip::Hook, from: 2.0, coil: 6.0, hit: 7.7, end: 10.5, spin: 0.0, hop: 0.0, lunge: 0.0, both: false, slam: false };

/// 2P의 주문. 네 동작 모두 6장까지 감고 8장에 주문이 떠난다.
const SPELL: Strike = Strike { from: 2.0, coil: 6.0, hit: 8.0, end: 12.0, ..STRIKE };

/// 1P는 땅을 딛고 온몸의 무게를 싣는다. 2P는 지팡이 머리를 내지르고, 넓게 쓸고, 머리 위로 돌리며 돌고, 지팡이의 발로 땅을 찧는다.
const COMBO: [[Strike; 4]; 2] = [
    [
        Strike { lunge: 0.16, ..STRIKE },
        Strike { clip: Clip::Rise, from: 2.0, coil: 5.6, hit: 7.15, end: 12.0, lunge: 0.12, ..STRIKE },
        Strike { clip: Clip::Whirl, from: 2.0, coil: 18.6, hit: 20.2, end: 27.0, lunge: 0.16, ..STRIKE },
        Strike { clip: Clip::Chop, from: 5.0, coil: 10.5, hit: 12.9, end: 18.0, hop: 0.14, lunge: 0.2, both: true, slam: true, ..STRIKE },
    ],
    [
        Strike { clip: Clip::Rise, lunge: 0.14, ..SPELL },
        Strike { clip: Clip::Back, hop: 0.05, lunge: 0.08, ..SPELL },
        Strike { clip: Clip::Hook, spin: 1.0, hop: 0.16, lunge: 0.1, ..SPELL },
        Strike { clip: Clip::Chop, hop: 0.16, slam: true, ..SPELL },
    ],
];

/// 규칙의 공격은 누른 틱에 떠난다. 무기는 이만큼 뒤에 앞을 가른다.
const WHIP: f32 = 2.0;
/// 칼집에 든 검을 뽑느라 첫 베기가 더 늦는 틱.
const DRAW: f32 = 6.0;
/// 미룬 공격의 검기를 감춰 두는 틱.
const OVERDUE: u32 = 4;
/// 칼집을 따라 곧게 뽑는 길이. 팔이 짧아 칼끝은 휘두르면서 빠져나온다.
const PULL: f32 = 0.45;
/// 칼자루를 쥔 손이 검의 날에서 돌아간 각과, 검을 넣기 전에 칼끝을 앞에서 뒤로 돌리는 각.
const ROLL: f32 = 1.3;
const SWEEP: f32 = 2.6;
/// 서서 검을 넣는 틱과, 다른 일을 하며 얼른 넣는 틱.
const SHEATHE: [f32; 2] = [46.0, 12.0];
/// 검을 넣는 동안(`Animator::away`) 날이 칼집에 다 들어가는 때.
const HOME: f32 = 0.78;
/// 뽑는 동안 공격이 나오는 자리. 첫 베기가 앞을 가를 때 날이 지나는 곳이다.
const AHEAD: Vec3 = Vec3::new(0.05, 0.5, -0.62);
/// 쿨타임이 끝나고도 이만큼 쉬면 처음부터 다시 잇는다.
const LAPSE: f32 = 36.0;
/// 싸울 자세로 버티는 틱.
const READY: f32 = 130.0;
/// 이보다 빠르게 떨어지면 한 손을 짚고 내려선다.
const HEAVY: f32 = 19.0;
/// 몸의 자취가 남는 틱.
pub const MARK: f32 = 48.0;
const CRASH_TICKS: f32 = 30.0;
const TUMBLE_TICKS: u32 = 20;
const HURT_TICKS: u32 = 20;
const BRAKE_TICKS: u32 = 16;
/// 무기의 자취를 한 틱에 나누는 수.
pub const PATH: usize = 12;

/// 0에서 1로 부드럽게 오른다.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 무거운 무기일수록 1에 가깝다.
fn heavy(beat: f32) -> f32 {
    ((beat - 15.0) / 23.0).clamp(0.0, 1.0)
}

impl Strike {
    /// 내리찍은 무기가 땅에 닿는 틱.
    fn land(&self, beat: f32) -> f32 {
        (beat * 0.25 + 2.5).round()
    }

    /// 지팡이의 발로 땅을 찧는다.
    fn stakes(&self) -> bool {
        self.slam && !self.both
    }
}

struct Joint {
    name: String,
    /// 부모는 항상 자신보다 앞에 있다.
    parent: Option<usize>,
    at: Vec3,
    turn: Quat,
    /// 모든 관절이 `turn`인 자세, 곧 두 팔을 옆으로 뻗고 곧게 선 자세에서 뼈의 자리.
    rest: Mat4,
    /// 정점을 묶은 자세에서 뼈의 자리. 주인공은 팔을 내리고 한 발을 내디딘 채 묶여 있어 `rest`와 다르다.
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
        let mut joints: Vec<_> = nodes
            .iter()
            .zip(binds)
            .map(|(node, bind)| {
                let (at, turn, _) = node.transform().decomposed();
                let parent = nodes.iter().position(|n| n.children().any(|c| c.index() == node.index()));
                Joint {
                    name: node.name().expect("이름 없는 뼈").to_owned(),
                    parent,
                    at: at.into(),
                    turn: if parent.is_none() { Quat::from_array(turn) } else { Quat::IDENTITY },
                    rest: Mat4::IDENTITY,
                    inverse_bind: Mat4::from_cols_array_2d(&bind),
                }
            })
            .collect();
        assert!(joints.iter().enumerate().all(|(i, j)| j.parent.is_none_or(|p| p < i)), "뼈의 순서가 맞지 않습니다");
        for i in 0..joints.len() {
            let local = Mat4::from_rotation_translation(joints[i].turn, joints[i].at);
            joints[i].rest = joints[i].parent.map_or(local, |p| joints[p].rest * local);
        }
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

    /// 곧게 선 자세에서 잰 자리를 `Look::bones`가 옮기는 자리로 바꾼다.
    pub fn bound(&self, joint: usize) -> Mat4 {
        self.joints[joint].inverse_bind.inverse() * self.joints[joint].rest.inverse()
    }

    /// 곧게 선 자세에서 관절의 자리.
    fn rest(&self, name: &str) -> Vec3 {
        self.joints[self.joint(name)].rest.w_axis.truncate()
    }

    /// 직접 만든 자세는 엉덩이 0.24, 발목 -0.41, 어깨 0.60인 몸에서 쟀다. 이 몸에 맞는 엉덩이 높이.
    fn seat(&self, y: f32) -> f32 {
        (y + 0.5) * (self.joints[0].at.y + 0.5) / 0.74 - 0.5
    }

    /// 그 몸에서 잰 발목의 자리를 이 몸에 맞춘다.
    fn sole(&self, at: Vec3) -> Vec3 {
        at + Vec3::Y * (self.rest("FootR").y + 0.41)
    }

    /// 그 몸에서 잰 손의 자리를 이 몸에 맞춘다.
    fn arm(&self, at: Vec3) -> Vec3 {
        at + Vec3::Y * (self.rest("ArmR").y - 0.60)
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

    /// 동작의 `at`번째 장면.
    fn still(&self, clip: Clip, at: f32) -> Pose {
        self.sample(clip, at / 30.0)
    }

    /// 휘두르는 몸 `act`를 지금의 자세에 얹는다. 다리가 달리고 있어도 가슴은 휘두르는 쪽을 본다.
    fn over(&self, base: &Pose, act: &Pose, [body, hips, legs]: [f32; 3]) -> Pose {
        let mut pose = base.mix_by(act, |i| match self.joints[i].name.as_str() {
            "Hips" => body * hips,
            name if ["Thigh", "Shin", "Foot"].iter().any(|part| name.starts_with(part)) => body * legs,
            _ => body,
        });
        pose.hips = base.hips.lerp(act.hips, body * legs);
        let spine = self.joint("Spine");
        let aim = (base.turns[0] * base.turns[spine]).slerp(act.turns[0] * act.turns[spine], body);
        let twist = pose.turns[0].inverse() * aim;
        // 허리는 이만큼까지만 비튼다.
        let angle = twist.to_axis_angle().1;
        let angle = angle.min(TAU - angle);
        pose.turns[spine] = Quat::IDENTITY.slerp(twist, (1.0 / angle.max(0.01)).min(1.0));
        pose
    }

    /// 휘두르는 동작의 `at`번째 장면.
    fn play(&self, strike: &Strike, at: f32) -> Pose {
        if !strike.both {
            return self.still(strike.clip, at);
        }
        let part = if at < strike.hit { (at - strike.coil) / (strike.hit - strike.coil) } else { 1.0 + (at - strike.hit) / (strike.end - strike.hit) };
        self.heaving(part.clamp(0.0, 2.0))
    }

    /// 두 손으로 무기를 치켜들어(0) 앞으로 넘기고(1) 땅까지 내리찍은(2) 자세.
    fn heaving(&self, part: f32) -> Pose {
        let key = |a: Vec3, b: Vec3, c: Vec3| if part < 1.0 { a.lerp(b, part) } else { b.lerp(c, part - 1.0) };
        let v = Vec3::new;
        let mut pose = self.still(Clip::Guard, 0.0);
        pose.hips = key(v(0.0, 0.17, 0.06), v(0.0, 0.12, -0.04), v(0.0, -0.04, -0.08));
        pose.hips.y = self.seat(pose.hips.y);
        // 엉덩이, 허리, 가슴, 머리를 앞뒤로 젖힌 정도와, 허리를 튼 정도.
        let bend = key(v(0.10, 0.30, 0.0), v(-0.14, -0.10, 0.0), v(-0.28, -0.34, 0.0));
        let twist = key(Vec3::X * -0.25, Vec3::ZERO, Vec3::X * 0.2).x;
        for (name, turn) in [("Hips", bend.x), ("Spine", bend.y * 0.8), ("Chest", bend.y * 0.6), ("Head", -(bend.x + bend.y) * 0.9)] {
            let i = self.joint(name);
            pose.turns[i] = Quat::from_rotation_y(if name == "Spine" { twist } else { 0.0 }) * Quat::from_rotation_x(turn) * self.joints[i].turn;
        }
        self.step(&mut pose, "L", self.sole(key(v(-0.13, -0.41, -0.06), v(-0.13, -0.34, -0.24), v(-0.14, -0.41, -0.30))));
        self.step(&mut pose, "R", self.sole(key(v(0.14, -0.41, 0.16), v(0.14, -0.40, 0.20), v(0.15, -0.36, 0.28))));
        // 손은 가슴을 따라 움직인다.
        let chest = self.matrices(&pose)[self.joint("Chest")];
        let turn = Quat::from_mat4(&chest);
        let wrist = key(v(0.05, 0.90, -0.20), v(0.04, 0.60, -0.33), v(0.03, 0.40, -0.31));
        let tip = key(v(0.20, 0.95, 0.10), v(0.0, 0.45, -0.90), v(0.0, 0.14, -1.0)).normalize();
        let ahead = (wrist - v(0.0, 0.62, 0.0) - Vec3::Y * 0.2).reject_from_normalized(tip).normalize();
        let grip = turn * Quat::from_mat3(&Mat3::from_cols(ahead, ahead.cross(tip), -tip));
        // 팔이 길어진 만큼 더 앞을 찍는다.
        let wrist = self.arm(wrist) * v(1.0, 1.0, 1.3);
        let pose = self.reach(&pose, "R", chest.transform_point3(wrist), grip);
        // 왼손은 바로 밑을 쥔다. 왼손의 손끝은 -x다.
        let left = turn * Quat::from_mat3(&Mat3::from_cols(-ahead, tip.cross(ahead), -tip));
        self.reach(&pose, "L", chest.transform_point3(wrist - tip * 0.085 - v(0.02, 0.0, 0.0)), left)
    }

    /// 두 발목의 자리.
    fn ankles(&self, pose: &Pose) -> [Vec3; 2] {
        let world = self.world(pose);
        ["FootL", "FootR"].map(|name| world[self.joint(name)].w_axis.truncate())
    }

    /// 가장 낮은 발이 땅에 닿게 몸을 올리거나 내린다.
    fn settle(&self, pose: &mut Pose, hold: f32) {
        pose.hips.y += (-0.5 - self.low(pose)) * hold;
    }

    /// 땅속으로 들어간 발만 땅 위로 올린다. 달리며 떠 있는 발은 그대로 둔다.
    fn lift(&self, pose: &mut Pose) {
        pose.hips.y += (-0.5 - self.low(pose)).max(0.0);
    }

    /// 두 발바닥에서 가장 낮은 곳.
    fn low(&self, pose: &Pose) -> f32 {
        soles(self, pose).map(|p| p.y).into_iter().fold(f32::MAX, f32::min)
    }

    /// 발목을 `to`에 둔다. 무릎은 굽던 쪽으로 굽고 발바닥의 기울기는 그대로다.
    fn step(&self, pose: &mut Pose, side: &str, to: Vec3) {
        let [thigh, shin, foot] = ["Thigh", "Shin", "Foot"].map(|part| self.joint(&format!("{part}{side}")));
        let world = self.world(pose);
        let at = |i: usize| world[i].w_axis.truncate();
        let turn = |i: usize| Quat::from_mat4(&world[i]);
        let (upper, lower) = (at(shin).distance(at(thigh)), at(foot).distance(at(shin)));
        let way = to - at(thigh);
        let far = way.length().clamp(0.1, (upper + lower) * 0.995);
        let way = way.normalize_or(Vec3::NEG_Y);
        let bend = (at(shin) - at(thigh)).reject_from_normalized(way) + turn(0) * Vec3::NEG_Z * 0.02;
        let bend = bend.reject_from_normalized(way).normalize_or(Vec3::NEG_Z);
        let along = ((upper * upper + far * far - lower * lower) / (2.0 * upper * far)).clamp(-1.0, 1.0);
        let knee = way * along + bend * (1.0 - along * along).sqrt();
        let calf = (way * far - knee * upper).normalize();
        let thigh_turn = Quat::from_rotation_arc((at(shin) - at(thigh)).normalize(), knee) * turn(thigh);
        let shin_turn = Quat::from_rotation_arc((at(foot) - at(shin)).normalize(), calf) * turn(shin);
        pose.turns[thigh] = turn(self.joints[thigh].parent.expect("엉덩이")).inverse() * thigh_turn;
        pose.turns[shin] = thigh_turn.inverse() * shin_turn;
        pose.turns[foot] = shin_turn.inverse() * turn(foot);
    }

    /// 한 주먹으로 땅을 짚고 무릎을 꿇은 자세. 오른손은 뒤로 치켜든다.
    fn kneeling(&self) -> Pose {
        let mut pose = self.still(Clip::Throw, 15.0);
        for (name, turn) in [("Hips", Quat::from_rotation_x(-0.5)), ("Spine", Quat::from_rotation_x(-0.6)), ("Head", Quat::from_rotation_x(0.8))] {
            let i = self.joint(name);
            pose.turns[i] = turn * if name == "Head" { pose.turns[i] } else { self.joints[i].turn };
        }
        let chest = self.joint("Chest");
        pose.turns[chest] = Quat::from_rotation_y(-0.5) * Quat::from_rotation_x(-0.5);
        pose.hips = Vec3::new(0.0, self.seat(-0.20), 0.14);
        self.step(&mut pose, "L", self.sole(Vec3::new(-0.13, -0.41, -0.16)));
        self.step(&mut pose, "R", self.sole(Vec3::new(0.16, -0.36, 0.30)));
        let fist = Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::NEG_X, Vec3::Z));
        let pose = self.reach(&pose, "L", Vec3::new(-0.10, -0.42, -0.34), fist);
        let up = Quat::from_mat3(&Mat3::from_cols(Vec3::new(0.6, 0.5, 0.6).normalize(), Vec3::Y, Vec3::Z));
        self.reach(&pose, "R", Vec3::new(0.42, 0.36, 0.22), Quat::from_rotation_arc(Vec3::X, up * Vec3::X))
    }

    /// 한 무릎이 꺾여 주저앉은 자세. 고개를 떨구고 왼손은 세운 무릎을, 오른손은 허리의 등을 짚는다.
    fn sagging(&self) -> Pose {
        let mut pose = self.still(Clip::Idle, 0.0);
        for (name, turn) in [("Hips", -0.10), ("Spine", -0.18), ("Chest", -0.12), ("Head", -0.18)] {
            let i = self.joint(name);
            pose.turns[i] = Quat::from_rotation_x(turn) * self.joints[i].turn;
        }
        pose.hips = Vec3::new(0.0, self.seat(-0.20), 0.10);
        self.step(&mut pose, "L", self.sole(Vec3::new(-0.13, -0.41, -0.26)));
        self.step(&mut pose, "R", self.sole(Vec3::new(0.14, -0.36, 0.30)));
        let palm = Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::NEG_X, Vec3::Z));
        let pose = self.reach(&pose, "L", Vec3::new(-0.13, -0.15, -0.24), palm);
        self.reach(&pose, "R", Vec3::new(0.13, -0.14, -0.08), Quat::from_rotation_x(-0.6) * Quat::from_rotation_y(0.6))
    }

    /// 걸상에 걸터앉아 두 손을 무릎에 얹은 자세. 걸상의 높이는 0.46이다.
    fn sitting(&self, lean: f32, breath: f32) -> Pose {
        let mut pose = self.still(Clip::Idle, 0.0);
        for (name, turn) in [("Spine", -0.24 - 0.10 * lean), ("Chest", -0.20 - 0.10 * lean + 0.012 * breath), ("Head", 0.30 + 0.12 * lean - 0.008 * breath)] {
            let i = self.joint(name);
            pose.turns[i] = Quat::from_rotation_x(turn) * self.joints[i].turn;
        }
        pose.hips = Vec3::new(0.0, self.seat(0.05), 0.0);
        self.step(&mut pose, "L", self.sole(Vec3::new(-0.12, -0.41, -0.40)));
        self.step(&mut pose, "R", self.sole(Vec3::new(0.11, -0.41, -0.33)));
        let palm = Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::NEG_X, Vec3::Z));
        let pose = self.reach(&pose, "L", Vec3::new(-0.12, 0.10, -0.30), palm);
        self.reach(&pose, "R", Vec3::new(0.12, 0.10, -0.30), Quat::from_rotation_y(FRAC_PI_2))
    }

    /// 한 다리로 땅을 박차고 몸을 던진 자세. 오른손은 뒤로 끈다.
    fn darting(&self) -> Pose {
        let pose = self.still(Clip::Whirl, 22.0);
        let back = Quat::from_rotation_y(-0.9);
        self.reach(&pose, "R", self.arm(Vec3::new(0.34, 0.36, 0.30)), back)
    }

    /// 거친 벽(-z)에 왼손과 두 발을 붙이고 미끄러지는 자세.
    fn clinging(&self) -> Pose {
        let mut pose = self.still(Clip::Tuck, 0.0);
        pose.turns[0] = Quat::from_rotation_y(-0.35) * Quat::from_rotation_x(0.12);
        pose.hips = Vec3::new(0.0, self.seat(0.16), -0.06);
        self.step(&mut pose, "L", Vec3::new(-0.10, -0.32, -0.40));
        self.step(&mut pose, "R", Vec3::new(0.14, -0.02, -0.40));
        for side in ["L", "R"] {
            // 발바닥이 벽을 딛는다.
            let [shin, foot] = ["Shin", "Foot"].map(|part| self.joint(&format!("{part}{side}")));
            let parent = Quat::from_mat4(&self.world(&pose)[shin]);
            pose.turns[foot] = parent.inverse() * Quat::from_rotation_x(1.05) * self.joints[foot].turn;
        }
        let flat = Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_Y, Vec3::NEG_Z, Vec3::X));
        let pose = self.reach(&pose, "L", self.arm(Vec3::new(-0.14, 0.78, -0.40)), flat);
        self.reach(&pose, "R", Vec3::new(0.44, 0.42, 0.10), Quat::from_rotation_z(-0.5) * Quat::from_rotation_y(-0.5))
    }

    /// 몸을 숙이고 두 손바닥을 공에 댄 자세. `ball`은 앞(-z)을 보고 선 몸에서 공의 가운데까지다.
    fn pushing(&self, pose: &Pose, ball: Vec3) -> Pose {
        let mut pose = pose.clone();
        // 팔이 짧아 몸을 공 쪽으로 붙인다. 공의 귀퉁이를 밀 때는 더 멀다.
        pose.hips.z -= (-ball.z - 1.09).clamp(0.0, 0.48);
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

    /// 웅크려 두 손으로 가슴을 움켜쥔 자세(0)에서, 고개를 젖히고 두 팔을 활짝 펼친 자세(1)까지.
    fn roaring(&self, open: f32) -> Pose {
        let v = Vec3::new;
        let mut pose = self.still(Clip::Guard, 0.0);
        let mix = |a: f32, b: f32| a + (b - a) * open;
        pose.hips = v(0.0, self.seat(mix(0.10, 0.20)), mix(0.06, -0.05));
        for (name, turn) in [("Hips", mix(-0.22, 0.10)), ("Spine", mix(-0.36, 0.26)), ("Chest", mix(-0.30, 0.28)), ("Head", mix(-0.40, 0.55))] {
            let i = self.joint(name);
            pose.turns[i] = Quat::from_rotation_x(turn) * self.joints[i].turn;
        }
        self.step(&mut pose, "L", self.sole(v(-0.17, -0.41, -0.10)));
        self.step(&mut pose, "R", self.sole(v(0.17, -0.41, 0.10)));
        let chest = self.matrices(&pose)[self.joint("Chest")];
        let turn = Quat::from_mat4(&chest);
        for (side, s, low) in [("L", -1.0, 0.02), ("R", 1.0, -0.03)] {
            // 손가락과 손바닥이 가리키는 쪽으로 손을 돌린다.
            let grip = |fingers: Vec3, palm: Vec3| {
                let x = fingers.normalize() * s;
                let y = -palm.reject_from_normalized(x).normalize();
                Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
            };
            let clutch = grip(v(-s, 0.35, 0.0), Vec3::Z);
            let spread = grip(v(s, 0.45, 0.15), v(0.0, 0.4, -1.0));
            // 두 손은 가슴 앞을 지나 바깥으로 벌어진다.
            let from = v(0.09 * s, 0.60 + low, -0.21);
            let to = v(0.50 * s, 0.80, 0.06);
            let wrist = self.arm(from.lerp(to, open)) - Vec3::Z * (open * PI).sin() * 0.12;
            pose = self.reach(&pose, side, chest.transform_point3(wrist), turn * clutch.slerp(spread, open));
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
        let rest = |i: usize| self.joints[i].rest;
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

    /// 오른손이 칼집에서 `pull`만큼 뽑힌 칼자루를 쥔 자세. 칼끝은 뒤에서 왼쪽을 지나 앞으로 `sweep`만큼 돌아가 있다.
    fn gripping(&self, pose: &Pose, pull: f32, sweep: f32) -> Pose {
        let blade = self.sheathed(&self.matrices(pose), pull);
        let turn = Quat::from_rotation_y(-sweep) * blade.to_scale_rotation_translation().1;
        let grip = turn * Quat::from_rotation_y(-roll(sweep)) * hold().inverse();
        self.reach(pose, "R", blade.transform_point3(Vec3::Y * -0.3) - grip * PALM, grip)
    }

    /// 칼집에서 `pull`만큼 뽑힌 검의 자리.
    fn sheathed(&self, bones: &[Mat4], pull: f32) -> Mat4 {
        let hips = self.joint("Hips");
        bones[hips] * self.bound(hips) * Mat4::from_translation(self.rest("Hips")) * scabbard(pull)
    }

    /// 엉덩이 관절에서 `at`만큼 떨어진 허리띠의 틀. `bones`는 `Look::bones`다.
    pub fn belt(&self, bones: &[Mat4], at: Vec3) -> Mat4 {
        let hips = self.joint("Hips");
        bones[hips] * self.bound(hips) * Mat4::from_translation(self.rest("Hips") + at)
    }

    /// `side` 손의 손목의 틀. 곧게 서서 두 팔을 벌린 몸의 축을 따른다.
    pub fn wrist(&self, bones: &[Mat4], side: &str) -> Mat4 {
        let hand = self.joint(&format!("Hand{side}"));
        bones[hand] * self.bound(hand) * Mat4::from_translation(self.joints[hand].rest.w_axis.truncate())
    }

    /// 곧게 섰을 때의 `Look::bones`.
    pub fn upright(&self) -> Vec<Mat4> {
        self.joints.iter().map(|j| j.rest * j.inverse_bind).collect()
    }

    /// 오른손에 쥔 무기의 자리. `bones`는 `Look::bones`다.
    pub fn wand(&self, bones: &[Mat4]) -> Mat4 {
        let hand = self.joint("HandR");
        bones[hand] * self.bound(hand) * Mat4::from_scale_rotation_translation(Vec3::splat(WAND_SIZE), hold(), self.rest("HandR") + PALM) * Mat4::from_translation(Vec3::Y * 0.3)
    }

    /// 등에 멘 지팡이의 자리. 머리는 오른쪽 어깨 너머, 발은 왼쪽 허리 밑이다.
    pub fn slung(&self, bones: &[Mat4]) -> Mat4 {
        let chest = self.joint("Chest");
        let turn = Quat::from_rotation_y(0.1) * Quat::from_rotation_z(-0.95);
        bones[chest] * self.bound(chest) * Mat4::from_scale_rotation_translation(Vec3::splat(WAND_SIZE), turn, self.rest("Chest") + Vec3::new(0.0, 0.02, 0.165)) * Mat4::from_translation(Vec3::Y * 0.18)
    }

    /// 무기의 자리. 검은 다 뽑기 전에는 칼집에 있다.
    pub fn weapon(&self, look: &Look) -> Mat4 {
        if look.pull < PULL { self.sheathed(&look.bones, look.pull) } else { self.wand(&look.bones) * Mat4::from_rotation_y(look.roll) }
    }
}

/// 손목에서 무기를 쥔 손바닥까지와, 편 손에서 무기가 향하는 쪽.
const PALM: Vec3 = Vec3::new(0.06 * GROW, 0.0, 0.0);
fn hold() -> Quat {
    Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_Y, Vec3::NEG_Z, Vec3::X))
}

/// 칼끝이 `sweep`만큼 돌아 있을 때 쥔 손이 날에서 돌아간 각. 칼끝을 앞에 두면 손과 날이 나란하다.
fn roll(sweep: f32) -> f32 {
    ROLL * (1.0 - sweep / SWEEP)
}

/// 엉덩이에서 잰, 칼집에 `pull`만큼 뽑힌 검의 자리. 칼집은 `wanderers.py`의 `blade`가 짓는다.
fn scabbard(pull: f32) -> Mat4 {
    const SIZE: f32 = 1.42 * GROW;
    // 검은 등 쪽에 가운데를 둔 이 반지름의 원으로 휘어 있어, 그 원을 따라 미끄러진다.
    const BEND: f32 = 12.68;
    let turn = Quat::from_rotation_x(-PI / 2.0) * Quat::from_rotation_z(8f32.to_radians()) * Quat::from_rotation_x(204f32.to_radians());
    let middle = Vec3::new(0.0, -0.057, -BEND);
    Mat4::from_scale_rotation_translation(Vec3::splat(WAND_SIZE), turn, Vec3::new(-0.098, 0.065, -0.155) * SIZE)
        * Mat4::from_translation(Vec3::Y * 0.746 + middle)
        * Mat4::from_rotation_x(pull / (BEND * WAND_SIZE))
        * Mat4::from_translation(-middle)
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
/// 다리를 줄인 몸을 다시 키운 배율. 몸에 닿는 것도 함께 커진다. `wanderers.py`의 `GROW`와 같다.
const GROW: f32 = 1.12;
const WAND_SIZE: f32 = 0.35 * GROW;
/// 공격이 떠나는, 무기의 한 점. `Skeleton::wand`의 좌표다.
pub const RING: Vec3 = Vec3::new(0.0, 0.45, 0.0);
/// 지팡이의 발. 곧게 서서 팔을 다 내려 쥐면 땅에 닿는 길이라, 지팡이 모형도 여기서 끝나야 한다.
pub const FOOT: Vec3 = Vec3::new(0.0, -2.06, 0.0);

#[derive(Clone, Copy, PartialEq)]
enum State {
    Move,
    Air,
    Land,
    /// 높은 곳에서 떨어져 한 손을 짚었다.
    Crash,
    /// 무릎이 꺾여 한 손으로 땅을 짚었다.
    Sag,
    Sit,
    /// 달리던 쪽을 거슬러 발을 버틴다.
    Skid,
    Dash,
    /// 맞고 날아간다.
    Hurt,
    /// 내려찍는다.
    Pound,
    Curl,
    Glide,
    Hang,
    /// 거친 벽에 붙어 미끄러진다.
    Slide,
    /// 벽을 박찬다.
    Kick,
    /// 구르는 공 위에서 발을 놀린다.
    Ride,
    /// 레일을 옆으로 서서 미끄러진다.
    Grind,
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

/// 동작이 바뀔 때 앞 동작의 자세와 빠르기를 이어받아, 새 동작 위에 얹었다가 부드럽게 없앤다.
struct Carry {
    /// 관절마다 새 동작에서 벗어난 회전(축에 각을 곱한 값)과 그 빠르기. 맨 끝은 엉덩이의 자리다.
    off: Vec<[Vec3; 2]>,
    /// 지난 두 틱의 결과. 뒤가 가깝다.
    last: [Pose; 2],
    rate: f32,
}

/// `from`에서 `to`로 가는 가장 짧은 회전.
fn between(from: Quat, to: Quat) -> Vec3 {
    let turn = (to * from.inverse()).normalize();
    if turn.w < 0.0 { -turn } else { turn }.to_scaled_axis()
}

impl Carry {
    fn new(pose: &Pose) -> Self {
        Self { off: vec![[Vec3::ZERO; 2]; pose.turns.len() + 1], last: [pose.clone(), pose.clone()], rate: 20.0 }
    }

    /// 지금 모습에서 `pose`로 넘어가기 시작한다. `rate`가 클수록 빨리 잡는다.
    fn start(&mut self, pose: &Pose, rate: f32) {
        // 이어받는 빠르기가 지나치면 관절이 꺾인다.
        const FASTEST: f32 = 9.0;
        let [old, now] = &self.last;
        for (i, off) in self.off.iter_mut().enumerate() {
            *off = match pose.turns.get(i) {
                Some(&turn) => [between(turn, now.turns[i]), (between(old.turns[i], now.turns[i]) / DT).clamp_length_max(FASTEST)],
                None => [now.hips - pose.hips, ((now.hips - old.hips) / DT).clamp_length_max(1.5)],
            };
        }
        self.rate = rate;
    }

    fn tick(&mut self, pose: &mut Pose) {
        let fade = (-self.rate * DT).exp();
        for (i, [off, speed]) in self.off.iter_mut().enumerate() {
            // 넘치지 않고 멎는 용수철의 정확한 풀이.
            let pull = *speed + *off * self.rate;
            (*off, *speed) = ((*off + pull * DT) * fade, (*speed - pull * self.rate * DT) * fade);
            match pose.turns.get_mut(i) {
                Some(turn) => *turn = Quat::from_scaled_axis(*off) * *turn,
                None => pose.hips += *off,
            }
        }
        self.last.swap(0, 1);
        self.last[1] = pose.clone();
    }
}

/// 한 틱의 결과. 두 틱 사이는 섞어서 그린다.
#[derive(Clone)]
struct Frame {
    pose: Pose,
    beast: Pose,
    change: f32,
    stretch: f32,
    /// `Look`의 것과 같다.
    pull: f32,
    roll: f32,
    push: Vec3,
    lean: Vec2,
    spin: Vec2,
    hop: Vec3,
}

/// 한 캐릭터의 두 모습.
pub struct Cast {
    pub kid: Skeleton,
    /// 변신한 모습. 1P는 고양이, 2P는 새.
    pub beast: Skeleton,
    paces: Vec<f32>,
}

impl Cast {
    pub fn new([kid, beast]: [Skeleton; 2]) -> Self {
        Self { paces: paces(&kid), kid, beast }
    }

    /// 두 손을 `hands`(왼손, 오른손)로 뻗은 몸. `walk`는 걸음의 몇 바퀴째인지이고, 없으면 꼼짝 않고 서 있다.
    pub fn bearing(&self, hands: [Vec3; 2], walk: Option<f32>) -> Vec<Mat4> {
        let mut pose = walk.map_or_else(|| self.kid.still(Clip::Idle, 0.0), |turns| self.kid.looped(Clip::Walk, turns));
        for (side, s, to) in [("L", -1.0, hands[0]), ("R", 1.0, hands[1])] {
            pose = self.kid.reach(&pose, side, to, Quat::from_mat3(&Mat3::from_cols(Vec3::Y * s, Vec3::Z * s, Vec3::X)));
        }
        self.kid.lift(&mut pose);
        self.kid.matrices(&pose)
    }

    fn pace(&self, speed: f32) -> f32 {
        let at = (speed / PACED.0).clamp(0.0, self.paces.len() as f32 - 1.001);
        let (i, t) = (at as usize, at.fract());
        self.paces[i] + (self.paces[i + 1] - self.paces[i]) * t
    }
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
    /// 검을 칼집에서 뽑은 길이와, 손에 쥔 검이 손에서 돌아간 각.
    pub pull: f32,
    pub roll: f32,
    /// 두 손으로 공을 짚거나 다른 것을 쥐어 무기를 쥘 수 없다.
    pub palms: bool,
    /// 발을 축으로 기운 정도와, 몸 가운데를 축으로 돈 정도와, 제자리에서 벗어난 만큼.
    pub lean: Quat,
    pub spin: Quat,
    pub hop: Vec3,
}

impl Look {
    /// 몸을 세우는 행렬. `face`는 보는 쪽이고 `tilt`만큼 더 돈다. 발밑을 기준으로 늘어난다.
    pub fn stand(&self, pos: Vec3, face: Quat, tilt: Quat) -> Mat4 {
        let (middle, feet) = (Vec3::Y * 0.30, Vec3::NEG_Y * RADIUS);
        let wide = self.size / (1.0 + self.stretch).sqrt();
        Mat4::from_rotation_translation(face * self.lean, pos + feet)
            * Mat4::from_rotation_translation(tilt * self.spin, self.hop + middle - feet)
            * Mat4::from_translation(feet - middle)
            * Mat4::from_scale(Vec3::new(wide, self.size * (1.0 + self.stretch), wide))
            * Mat4::from_translation(-feet)
    }
}

/// 딛고 선 발. 자세가 바뀌면 끌리지 않고 들어서 옮긴다.
#[derive(Clone, Copy)]
struct Foot {
    at: Vec3,
    from: Vec3,
    /// 옮기는 정도. 1이면 딛고 있다.
    part: f32,
}

/// 캐릭터 하나의 동작 상태. 규칙(sim)에는 영향을 주지 않는다.
pub struct Animator {
    state: State,
    /// 지금 상태가 된 뒤 흐른 시간.
    clock: f32,
    /// 걸음의 위치. 1이 두 걸음이다.
    stride: f32,
    carry: Carry,
    /// 도는 쪽을 먼저 보는 머리와 가슴의 각도.
    gaze: Spring,
    /// 이어 휘두르는 차례와, 마지막으로 휘두른 뒤 흐른 틱과, 그때의 쿨타임.
    step: usize,
    blown: f32,
    beat: f32,
    /// 이번에 검을 뽑느라 늦는 틱과, 검을 칼집에 넣은 정도. 1이면 다 넣었다.
    late: f32,
    away: f32,
    /// 검을 넣느라 튼 허리를 엉덩이가 따라간 정도.
    twist: f32,
    /// 아직 벨 수 없어 미룬 공격의 쿨타임. 0이면 미룬 것이 없다.
    due: u32,
    /// 검기가 벌써 떠나 보인 뒤에야 미룬 공격을 벤다.
    left: bool,
    /// 휘두르기 시작할 때의 자세와, 공중이었는지.
    old: Pose,
    aloft: bool,
    /// 휘두르는 몸을 얹은 정도.
    raise: f32,
    /// 레일 위에서 몸을 낮춘 정도.
    crouch: f32,
    feet: [Foot; 2],
    /// 무기가 지나온 자리. 뒤가 지금이고, 손 쪽과 무기 끝과 진하기다.
    path: Vec<(Vec3, Vec3, f32)>,
    /// 공격이 떠난 자리. 몸이 보는 쪽(-z)을 기준으로 잰다.
    mouth: Vec3,
    /// 땅을 세게 친 자리와 세기와 그 뒤 흐른 틱.
    slam: Option<(Vec3, f32, f32)>,
    /// 뛰고 내리고 찬 자리와 세기와 지난 틱.
    steps: Vec<(Step, Vec3, f32, f32)>,
    /// 지난 틱의 공중제비와 벽차기와 붙어 있던 벽.
    turns: (u32, u32, Vec3),
    /// 맞은 뒤와, 고리를 놓고 공중제비를 도는 남은 틱.
    hurt: u32,
    blow: Vec3,
    tumble: u32,
    /// 대시가 끝나고 발을 버티는 남은 틱.
    brake: u32,
    hooked: bool,
    safe: u32,
    /// 발을 굴러 뛰어올랐다.
    sprung: bool,
    pounded: bool,
    /// 홱 돌아선 몸이 따라오는 각도.
    heading: f32,
    vel: Vec3,
    /// x는 앞뒤, y는 좌우로 기운 정도.
    lean: Spring,
    /// 상자를 들어 팔을 올린 정도.
    lift: f32,
    /// 공을 짚고 버티는 정도와, 마지막으로 짚은 공의 가운데까지.
    brace: f32,
    ball: Vec3,
    /// 다시 만드는 층에서는 구르거나 날 때도 사람의 모습 그대로다.
    pub human: bool,
    /// 등이 가물거려 무릎이 꺾였다.
    pub sag: bool,
    /// 걸상에 앉아 있다.
    pub sit: bool,
    /// 오른손과 왼손을 뻗을 자리(세상)와 뻗은 몫. 등을 내밀고 받는다.
    pub give: [(Vec3, f32); 2],
    /// 그 두 손바닥을 돌린 정도. 없으면 손등을 위로 하고 내민다.
    pub palms: Option<[Quat; 2]>,
    /// 허리를 굽힌 각도(라디안). 음수면 뒤로 젖힌다.
    pub stoop: f32,
    /// 무릎을 굽힌 각도(라디안). 발은 그 자리에 두고 몸만 낮춘다.
    pub squat: f32,
    /// 두 손을 써야 하는 층이라 지팡이를 등에 메고 다닌다.
    pub slung: bool,
    /// 변신을 유지할 남은 틱.
    wild: u32,
    /// 고양이가 뛰어오른 정도.
    leap: f32,
    airborne: u32,
    fall: f32,
    facing: Vec3,
    pub cooldown: u32,
    /// 원소를 바꾸며 포효하는 중이면 시작한 뒤 흐른 틱.
    pub roar: Option<u32>,
    stretch: Spring,
    /// x는 위아래, y는 좌우.
    tail: Spring,
    now: Frame,
    before: Frame,
}

/// 잠깐 발이 뜬 것은 점프로 보지 않는다.
const GRACE: u32 = 4;
/// 변신이 풀리기 전에 버티는 틱. 짧게 끊어 눌러도 깜박이지 않게 한다.
const HOLD: u32 = 14;
const CHANGE_TICKS: f32 = 10.0;

impl Animator {
    pub fn new(cast: &Cast) -> Self {
        let pose = cast.kid.sample(Clip::Idle, 0.0);
        let frame = Frame { pose: pose.clone(), beast: cast.beast.sample(Clip::Idle, 0.0), change: 0.0, stretch: 0.0, pull: PULL, roll: 0.0, push: Vec3::ZERO, lean: Vec2::ZERO, spin: Vec2::ZERO, hop: Vec3::ZERO };
        let feet = cast.kid.ankles(&pose).map(|at| Foot { at, from: at, part: 1.0 });
        Self {
            state: State::Move,
            clock: 0.0,
            stride: 0.0,
            carry: Carry::new(&pose),
            gaze: Spring::default(),
            step: 0,
            blown: 1e6,
            beat: 15.0,
            late: 0.0,
            away: 1.0,
            twist: 0.0,
            due: 0,
            left: false,
            old: pose,
            aloft: false,
            raise: 0.0,
            crouch: 0.0,
            feet,
            path: vec![],
            mouth: Vec3::NEG_Z * 0.5,
            slam: None,
            steps: vec![],
            turns: (0, 0, Vec3::ZERO),
            hurt: 0,
            blow: Vec3::ZERO,
            tumble: 0,
            brake: 0,
            hooked: false,
            safe: 0,
            sprung: false,
            pounded: false,
            heading: 0.0,
            vel: Vec3::ZERO,
            lean: Spring::default(),
            lift: 0.0,
            brace: 0.0,
            ball: Vec3::NEG_Z,
            human: false,
            sag: false,
            sit: false,
            give: [(Vec3::ZERO, 0.0); 2],
            palms: None,
            stoop: 0.0,
            squat: 0.0,
            slung: false,
            wild: 0,
            leap: 0.0,
            airborne: 0,
            fall: 0.0,
            facing: Vec3::NEG_Z,
            cooldown: 0,
            roar: None,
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
        let mut crash = false;
        let sole = p.pos - Vec3::Y * RADIUS;
        self.steps.iter_mut().for_each(|s| s.3 += 1.0);
        self.steps.retain(|s| s.3 < MARK);
        if p.flip > self.turns.0 {
            self.steps.push((Step::Flip, sole, 1.0, 0.0));
        }
        if p.kick > self.turns.1 {
            let out = if self.turns.2 == Vec3::ZERO { p.facing } else { self.turns.2 };
            self.steps.push((Step::Wall, p.prev_pos - out * RADIUS, 1.0, 0.0));
        }
        if let Some((at, _)) = p.hook.filter(|h| h.1 == LATCH) {
            self.steps.push((Step::Latch, at, 1.0, 0.0));
        }
        self.turns = (p.flip, p.kick, p.sliding.unwrap_or(Vec3::ZERO));
        if p.ground.is_some() {
            if self.airborne > GRACE {
                // 세게 떨어질수록 납작해진다.
                self.stretch.speed.x -= (self.fall * 0.45).min(7.0);
                if self.fall > HEAVY || self.pounded {
                    crash = speed < 5.0;
                    self.slam = Some((sole, if self.pounded { 2.9 } else { 1.0 }, 0.0));
                } else if self.fall > 5.0 {
                    self.steps.push((Step::Land, sole, self.fall / HEAVY, 0.0));
                }
            }
            self.airborne = 0;
            self.pounded = false;
            (self.hurt, self.tumble) = (0, 0);
        } else {
            if self.airborne == 0 {
                self.sprung = p.vel.y > 4.0;
                self.stretch.speed.x += if self.sprung { 3.5 } else { 0.0 };
                if self.sprung && p.hook.is_none() && p.grind.is_none() {
                    self.steps.push((Step::Hop, p.prev_pos - Vec3::Y * RADIUS, 0.4, 0.0));
                }
            }
            // 내려찍다 끊기면 다음 착지는 여느 착지다.
            self.pounded = p.pounding;
            self.airborne += 1;
            self.fall = -p.vel.y;
        }
        let flying = self.airborne > GRACE || (self.airborne > 0 && p.vel.y > 2.0);
        // 가볍게 내리면 곧 일어선다.
        let rest = 0.24 + (self.fall * 0.012).clamp(0.0, 0.2);
        let landing = (matches!(self.state, State::Air | State::Curl | State::Hurt | State::Pound) && !flying) || (self.state == State::Land && self.clock < rest);
        // 미뤄 둔 공격이 있으면 짚고 버티지 않고 바로 벤다.
        let crash = self.due == 0 && (crash || self.state == State::Crash && self.clock < CRASH_TICKS * DT && speed < 2.0);
        // 지난 틱에서 바뀐 속도. 무엇에 부딪히거나 자리를 옮긴 틱은 세지 않는다.
        let flat = p.vel.with_y(0.0);
        let pull = (flat - self.vel) / DT;
        let pull = if pull.length() < 200.0 { pull } else { Vec3::ZERO };
        self.vel = flat;
        let brake = -pull.dot(flat.normalize_or_zero());
        let skidding = p.push.is_none() && speed > if self.state == State::Skid { 1.0 } else { 4.0 } && brake > 22.0 && brake > pull.length() * 0.97;

        // 맞으면 무적이 새로 차고 맞은 쪽에서 튕겨 난다.
        if p.invulnerable > self.safe && p.active() && p.vel.y > 2.0 && speed > 3.0 {
            (self.hurt, self.blow) = (HURT_TICKS, flat.normalize());
            self.hooked = false;
            self.tumble = 0;
        }
        self.safe = p.invulnerable;
        if self.hooked && p.hook.is_none() && p.active() && p.vel.y > 0.0 {
            self.tumble = TUMBLE_TICKS;
            self.steps.push((Step::Swing, p.pos, 1.0, 0.0));
        }
        self.hooked = p.hook.is_some();
        self.hurt = self.hurt.saturating_sub(1);
        self.tumble = if p.pounding || p.gliding || self.hooked || p.dash > 0 { 0 } else { self.tumble.saturating_sub(1) };

        self.brake = if self.state == State::Dash && p.dash == 0 { BRAKE_TICKS } else { self.brake.saturating_sub(1) };
        let braking = self.brake > 0 && speed > 2.0 && p.push.is_none();

        self.crouch += (f32::from(u8::from(p.grind.is_some_and(|g| g.duck))) - self.crouch) * 0.3;
        let state = if let Some(g) = p.grind {
            if g.flip != [0.0; 2] { State::Curl } else if g.on { State::Grind } else { State::Air }
        } else if p.sliding.is_some() {
            State::Slide
        } else if p.kicking() {
            State::Kick
        } else if p.ride.is_some() {
            State::Ride
        } else if self.hurt > 0 {
            State::Hurt
        } else if p.pounding {
            State::Pound
        } else if p.hook.is_some() {
            State::Hang
        } else if p.dash > 0 && !p.rolling {
            State::Dash
        } else if p.rolling || p.flip > 0 || self.tumble > 0 {
            State::Curl
        } else if p.gliding {
            State::Glide
        } else if flying {
            State::Air
        } else if crash {
            State::Crash
        } else if skidding || braking {
            State::Skid
        } else if p.stun > 0 && p.ground.is_some() && speed > 1.0 {
            // 그물에 끌려간다. 발로 버티며 미끄러진다.
            State::Skid
        } else if self.sit {
            State::Sit
        } else if self.sag {
            State::Sag
        } else if speed < 1.0 && landing {
            State::Land
        } else if speed < 1.0 && won {
            State::Dance
        } else {
            State::Move
        };
        self.clock += DT;
        let changed = state != self.state;
        if changed {
            self.state = state;
            self.clock = 0.0;
            if state == State::Skid && p.ground.is_some() {
                self.steps.push((Step::Hop, sole + flat * 0.03, 0.5, 0.0));
            }
            if state == State::Dash {
                // 고양이는 낮고 길게, 아이는 기운 몸을 따라 길게 늘어난다.
                self.stretch.speed.x += if p.special == Special::Strength { -4.0 } else { 5.0 };
            }
        }

        let name = |i: usize| skeleton.joints[i].name.as_str();
        let is_arm = |i: usize| ["Arm", "Fore", "Hand"].iter().any(|part| name(i).starts_with(part));
        self.stride += cast.pace(speed) * DT;
        let mut pose = match state {
            State::Move => {
                let mut pose = running(skeleton, speed, self.clock, self.stride);
                skeleton.lift(&mut pose);
                pose
            }
            // 올라갈 때는 한쪽 무릎을 들고, 떨어질 때는 두 무릎을 모은다.
            State::Air => {
                let falling = ((4.0 - p.vel.y) / 10.0).clamp(0.0, 1.0);
                let air = skeleton.looped(Clip::Air, self.clock).mix(&skeleton.looped(Clip::Tuck, self.clock), falling);
                // 웅크린 몸이 발끝까지 펴지며 솟는다.
                let spring = if self.sprung { 1.0 - ease((self.clock - 0.08) / 0.26) } else { 0.0 };
                air.mix(&skeleton.still(Clip::Spring, 2.0 + self.clock * 30.0), spring)
            }
            // 앞부분의 웅크린 순간부터 쓴다.
            State::Land => skeleton.sample(Clip::Land, 0.12 + self.clock * if self.fall > 15.0 { 1.6 } else { 2.4 }),
            // 짚은 채 잠깐 버티다 일어선다.
            State::Crash => {
                let up = ease((self.clock * 60.0 - 11.0) / (CRASH_TICKS - 11.0));
                skeleton.kneeling().mix(&skeleton.looped(Clip::Idle, 0.0), up)
            }
            State::Sag => skeleton.sagging(),
            // 상 위로 손을 뻗으면 허리도 그만큼 굽는다.
            State::Sit => skeleton.sitting(self.palms.map_or(0.0, |_| self.give[1].1), (self.clock * 1.5).sin()),
            State::Skid => skeleton.still(Clip::Skid, 1.0 + (self.clock * 14.0).min(3.0)),
            State::Dash => skeleton.darting(),
            // 앞에서 맞으면 뒤로 젖혀지고, 뒤에서 맞으면 앞으로 엎어진다.
            State::Hurt if self.blow.dot(p.facing) > 0.3 => skeleton.still(Clip::Whirl, 21.0),
            State::Hurt => skeleton.still(Clip::Struck, 2.5 + (self.clock * 12.0).min(2.0)),
            // 팔을 치켜들고 웅크렸다가 두 발로 내리꽂힌다.
            State::Pound => {
                let coil = skeleton.sample(Clip::Curl, 0.0).mix_by(&skeleton.sample(Clip::Hang, 0.0), |i| if is_arm(i) { 1.0 } else { 0.0 });
                coil.mix(&skeleton.still(Clip::Chop, 15.0).mix_by(&skeleton.sample(Clip::Tuck, 0.0), |i| if is_arm(i) { 0.0 } else { 0.8 }), ease((self.clock * 60.0 - 3.0) / 4.0))
            }
            // 공중제비의 끝에서는 몸을 편다.
            State::Curl => {
                let left = if p.flip > 0 { p.flip } else { self.tumble };
                let open = if p.rolling { 0.0 } else { 1.0 - ease(left as f32 / 8.0) };
                skeleton.sample(Clip::Curl, 0.0).mix(&skeleton.still(Clip::Spring, 3.0), open)
            }
            State::Glide => skeleton.sample(Clip::Glide, 0.0),
            // 한 손을 뻗어 몸을 던지고, 줄이 당기면 두 손으로 매달린다.
            State::Hang => {
                let thrown = 1.0 - ease((self.clock - 0.08) / 0.15);
                skeleton.sample(Clip::Hang, 0.0).mix_by(&skeleton.still(Clip::Whirl, 22.0), |i| if ["ArmR", "ForeR", "HandR"].contains(&name(i)) { 0.0 } else { thrown })
            }
            State::Slide => skeleton.clinging(),
            // 벽을 민 다리는 뒤로 곧게 뻗고 앞 무릎을 끌어 올린다.
            State::Kick => skeleton.still(Clip::Whirl, 21.0),
            // 공의 윗면은 앞으로 구르므로 뒤로 걷는다. 두 팔은 벌려 균형을 잡는다.
            State::Ride => skeleton.looped(Clip::Jog, -self.clock * 2.4).mix_by(&skeleton.sample(Clip::Glide, 0.0), |i| if is_arm(i) { 1.0 } else { 0.0 }),
            // 무릎을 굽히고 두 팔을 벌려 균형을 잡는다. 숙이면 한 무릎까지 낮춘다.
            State::Grind => {
                let stand = skeleton.still(Clip::Skid, 2.5 + (self.clock * 5.0).sin() * 0.3).mix_by(&skeleton.sample(Clip::Glide, 0.0), |i| if is_arm(i) { 0.75 } else { 0.0 });
                stand.mix(&skeleton.kneeling(), self.crouch)
            }
            State::Dance => skeleton.looped(Clip::Dance, self.clock / skeleton.length(Clip::Dance)),
        };
        if changed {
            // 튀어 나가고 부딪는 자세는 한순간에 잡고, 푸는 쪽은 천천히 푼다.
            self.carry.start(&pose, match state {
                State::Crash | State::Kick | State::Hurt | State::Dash => 70.0,
                State::Air => 22.0,
                State::Land | State::Pound | State::Skid | State::Slide => 34.0,
                _ => 18.0,
            });
        }
        self.carry.tick(&mut pose);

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
        if self.squat > 0.0 {
            let [thigh, shin] = ["ShinR", "FootR"].map(|n| skeleton.joints[skeleton.joint(n)].at.length());
            let back = (thigh * self.squat.sin() / shin).asin();
            pose.hips.y -= thigh * (1.0 - self.squat.cos()) + shin * (1.0 - back.cos());
            for (name, by) in [("Thigh", self.squat), ("Shin", -self.squat - back), ("Foot", back)] {
                for i in ["R", "L"].map(|side| skeleton.joint(&format!("{name}{side}"))) {
                    pose.turns[i] = Quat::from_rotation_x(by) * pose.turns[i];
                }
            }
        }
        if self.stoop != 0.0 {
            // 고개는 허리보다 덜 숙여 하는 일을 본다.
            for (name, part) in [("Spine", 0.5), ("Chest", 0.35), ("Head", 0.15)] {
                let i = skeleton.joint(name);
                pose.turns[i] = Quat::from_rotation_x(-self.stoop * part) * pose.turns[i];
            }
        }
        for (n, (at, much)) in self.give.into_iter().enumerate().filter(|g| g.1.1 > 0.0) {
            // 팔꿈치를 조금 굽혀 내민다.
            let to = Quat::from_rotation_y(-crate::puppet::yaw(p.facing)) * (at - p.pos);
            let palm = self.palms.map_or(Quat::from_rotation_y([FRAC_PI_2, -FRAC_PI_2][n]), |p| p[n]);
            pose = pose.mix(&skeleton.reach(&pose, ["R", "L"][n], to, palm), much);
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
        let who = usize::from(p.special == Special::Glide);
        let still = 1.0 - ease((speed - 0.8) / 3.0);
        self.blown += 1.0;
        // 매달리거나 상자를 든 손은 놓지 않는다.
        if p.cooldown > self.cooldown && !carrying && p.hook.is_none() {
            self.due = p.cooldown;
            if who == 0 && self.now.pull < PULL {
                self.mouth = AHEAD;
            }
        }
        self.cooldown = p.cooldown;
        // 두 손을 쓰거나 고양이일 때는 검이 바로 칼집에 있다.
        let stowed = who == 0 && (carrying || p.hook.is_some() || self.roar.is_some() || self.brace > 0.1 || p.rolling || p.dash > 0 || self.now.change >= 0.5);
        // 그때나 몸을 못 가눌 때 누른 1P의 공격은 쿨타임이 도는 동안, 내려찍는 중이면 땅에 닿을 때까지 미뤄 둔다.
        if self.due > 0 && !stowed && p.active() && (who == 1 || !matches!(state, State::Hurt | State::Pound | State::Crash)) {
            self.left = self.overdue();
            let beat = std::mem::take(&mut self.due) as f32;
            self.late = if who == 0 && self.now.pull < PULL { DRAW.min(beat - 4.0) } else { 0.0 };
            self.away = 0.0;
            // 새로 뽑거나 오래 쉬었거나 땅과 공중을 오갔으면 처음부터 잇는다.
            let anew = self.late > 0.0 || self.blown > self.beat + LAPSE || self.aloft != flying;
            self.step = if anew { 0 } else { (self.step + 1) % 4 };
            (self.blown, self.beat, self.aloft) = (0.0, beat, flying);
            self.old = self.now.pose.clone();
            self.raise = 1.0;
        }
        if p.cooldown == 0 && state != State::Pound {
            self.due = 0;
        }
        let strike = &COMBO[who][self.step];
        // 땅에 선 채로는 한동안 겨누고 있고, 달리거나 다른 일을 하면 곧 거둔다.
        let ready = matches!(state, State::Move | State::Land) && still > 0.5 && !won;
        // 1P는 벽에서도 오른팔로 뽑아 벤다.
        let cutting = who == 0 && matches!(state, State::Slide | State::Kick) && self.blown < self.late + WHIP + 3.0;
        let busy = carrying || p.hook.is_some() || self.roar.is_some() || !cutting && matches!(state, State::Slide | State::Kick | State::Glide | State::Hurt | State::Pound | State::Crash | State::Sag | State::Dash);
        let over = busy || stowed || self.blown > self.beat + if ready && self.brace < 0.1 { READY } else { 8.0 };
        let sheathing = self.away > 0.0 && self.away < 1.0;
        if stowed {
            (self.away, self.late) = (1.0, 0.0);
        } else if who == 0 && self.away < 1.0 && matches!(state, State::Slide | State::Kick) {
            // 벽을 짚은 몸은 허리를 틀지 못해 손이 칼집에 닿지 않는다. 검을 쥐고 있다가 벽을 떠난 뒤에 넣고, 넣던 검은 바로 밀어 넣고 손을 뗀다. 막 넣기 시작한 검은 도로 쥔다.
            self.away = if self.away < 0.1 { 0.0 } else { (self.away.max(HOME) + 1.0 / SHEATHE[1]).min(1.0) };
        } else if over {
            self.away = (self.away + 1.0 / SHEATHE[usize::from(!ready || busy)]).min(1.0);
        }
        // 1P는 검을 넣는 동안 겨눈 발을 떼지 않는다.
        if over && (who == 1 || !ready || busy || self.away > 0.8) {
            self.raise *= if ready && !busy { 0.94 } else { 0.75 };
            // 다른 몸짓이 끼어들면 이어지지 않는다.
            self.blown = if busy && self.raise < 0.1 { 1e6 } else { self.blown };
        }
        let mut spin = Vec2::ZERO;
        let mut hop = Vec3::ZERO;
        let grounded = matches!(state, State::Move | State::Land);
        let stance = if grounded { still * (1.0 - self.brace) } else { 0.0 };
        if self.raise > 0.01 {
            let mut act = self.swing(skeleton, who);
            if self.blown < WHIP {
                act = self.old.mix(&act, [0.6, 0.9][self.blown as usize]);
            }
            let hips = if grounded { stance.max(if strike.slam { 0.8 } else { 0.3 }) } else if state == State::Air || cutting { 0.7 } else { 0.0 };
            pose = if state == State::Slide {
                // 벽을 짚은 손과 발은 떼지 않는다.
                pose.mix_by(&act, |i| if ["ArmR", "ForeR", "HandR"].contains(&name(i)) { self.raise } else { 0.0 })
            } else {
                skeleton.over(&pose, &act, [self.raise, hips, stance])
            };
            let gone = ((self.blown - WHIP) / (self.beat * 0.6)).clamp(0.0, 1.0);
            // 마무리는 달리면서도 온몸으로 뛰어 찍는다.
            let whole = if state == State::Air { 1.0 } else if strike.slam && grounded { 1.0 - self.brace } else { stance };
            if gone < 1.0 {
                spin.y = strike.spin * TAU * (1.0 - (1.0 - gone).powf(1.8)) * whole;
            }
            let up = (self.blown / if strike.stakes() { strike.land(self.beat) } else { self.beat * 0.6 + 1.0 }).min(1.0);
            let back = ease((self.blown / self.beat - 0.5) * 2.0);
            let lunge = -strike.lunge * ease((self.blown - self.late + 1.0) / 4.0) * (1.0 - back) * stance;
            hop = if grounded { Vec3::new(0.0, strike.hop * 4.0 * up * (1.0 - up) * whole, lunge) * self.raise } else { Vec3::ZERO };
        }
        let (drawn, sweep, grasp) = if who == 0 { self.scabbard() } else { (PULL, 0.0, 0.0) };
        // 넣는 도중에 내려서거나 뛰어올라도 다리가 튀지 않게 한다. 멈춰 선 발은 겨눈 자세가 바로 잡는다.
        let aloft = f32::from(u8::from(state == State::Air));
        self.twist = if sheathing { self.twist + (aloft - self.twist) * stance.max(0.25) } else { aloft };
        if grasp > 0.0 && self.blown > self.late && !busy {
            // 허리를 틀어야 칼집에 손이 닿는다. 떠 있는 몸은 칼집이 곧추서 칼자루가 머리로 오지 않게 엉덩이까지 튼다.
            pose = skeleton.over(&pose, &skeleton.still(Clip::Hook, COMBO[0][0].coil * drawn / PULL), [grasp, self.twist, 0.0]);
        }
        // 뛰어 내리찍는 동작은 발이 땅에 닿는 순간에 친다. 달리는 사람의 지팡이는 땅에 닿지 않는다.
        let struck = strike.slam && grounded && (!strike.stakes() || stance > 0.5) && self.raise > 0.5 && self.brace < 0.5 && self.blown == strike.land(self.beat);
        if struck {
            self.stretch.speed.x -= 3.0;
        }
        let mut firm = 0.0;
        if let Some(age) = self.roar {
            let (age, burst) = (age as f32, MORPH_BURST as f32);
            if age == burst {
                self.stretch.speed.x += 4.5;
            }
            // 움켜쥔 채 더 웅크리다가 단숨에 젖히고, 내지르는 동안 온몸이 떨린다.
            let open = ease((age - burst + 3.0) / 6.0);
            let shiver = (age * 2.4).sin() * 0.02 * if open < 1.0 { age / burst } else { 1.0 };
            let mut act = skeleton.roaring(open);
            let chest = skeleton.joint("Chest");
            act.turns[chest] = Quat::from_rotation_x(shiver) * act.turns[chest];
            firm = ease(age / 7.0) * (1.0 - ease((age - MORPH_TICKS as f32 + 13.0) / 12.0));
            pose = pose.mix(&act, firm);
        }
        self.slam = self.slam.map(|(at, size, age)| (at, size, age + 1.0)).filter(|s| s.2 < 60.0);
        let standing = if matches!(state, State::Crash | State::Skid) { 1.0 } else { (stance * self.raise).max(firm) };
        // 떠오른 만큼 발을 놓아, 내려설 때 몸이 튀지 않게 한다.
        skeleton.settle(&mut pose, standing * (1.0 - ease(hop.y / 0.12)));
        self.plant(skeleton, &mut pose, hop, if hop.y < 0.02 && spin == Vec2::ZERO && speed < 0.8 { standing } else { 0.0 });

        // 꼬리와 귀는 몸을 뒤늦게 따라간다.
        let turning = self.facing.cross(p.facing).y / DT;
        let about = self.facing.cross(p.facing).y.atan2(self.facing.dot(p.facing));
        self.facing = p.facing;
        // 뒤로 홱 돌아서도 몸은 발을 축으로 돌아 따라온다.
        let left = self.heading - if about.abs() > 0.7 && p.active() { about } else { 0.0 };
        let left = left - (left / TAU).round() * TAU;
        // 버티는 동안 미리 돌아서서, 뒤로 뻗은 발로 미끄러진다.
        self.heading = if state == State::Skid && !braking { left + (PI - left) * 0.4 } else { left * if speed < 0.7 { 0.94 } else { 0.72 } };
        // 도는 안쪽으로, 빨라지는 앞쪽으로 기운다. 맞은 몸은 밀린 쪽으로 꺾인다.
        let bank = match state {
            State::Move | State::Skid | State::Dash => Vec2::new((-pull.dot(p.facing) * 0.009).clamp(-0.16, 0.24), (turning * speed * 0.010).clamp(-0.34, 0.34)),
            State::Hurt => {
                let side = p.facing.cross(Vec3::Y);
                Vec2::new(-self.blow.dot(p.facing), -self.blow.dot(side)) * 0.6 * (self.hurt as f32 / HURT_TICKS as f32)
            }
            _ => Vec2::ZERO,
        };
        self.lean.tick(bank * (1.0 - self.brace), 260.0, 24.0);
        if state == State::Curl && self.tumble > 0 && p.flip == 0 {
            spin.x -= TAU * ease(1.0 - self.tumble as f32 / TUMBLE_TICKS as f32);
        }
        spin.y += self.heading;
        let wag = if state == State::Move { (self.stride * TAU).sin() * 0.22 } else { 0.0 };
        let target = Vec2::new((speed * 0.035).min(0.6) + (p.vel.y * 0.035).clamp(-0.7, 0.5), wag - (turning * 0.12).clamp(-0.9, 0.9));
        self.tail.tick(target, 90.0, 9.0);
        trail(skeleton, &mut pose, self.tail.value);
        // 머리가 먼저 돌고 가슴이 따라 돈다.
        self.gaze.tick(Vec2::Y * if state == State::Move { (turning * 0.09).clamp(-0.45, 0.45) } else { 0.0 }, 140.0, 20.0);
        for (joint, part) in [("Chest", 0.35), ("Head", 0.65)] {
            let i = skeleton.joint(joint);
            pose.turns[i] = Quat::from_rotation_y(self.gaze.value.y * part) * pose.turns[i];
        }

        if grasp > 0.0 {
            let held = skeleton.gripping(&pose, drawn, sweep);
            pose = pose.mix_by(&held, |i| if ["ArmR", "ForeR", "HandR"].contains(&name(i)) { grasp } else { 0.0 });
        }

        let rest = if flying { (p.vel.y * 0.008).clamp(-0.06, 0.12) } else { 0.0 };
        self.stretch.tick(Vec2::new(rest, 0.0), 320.0, 17.0);

        // 1P는 구르거나 대시할 때 고양이로, 2P는 활공할 때 새로 변신한다.
        let changing = match p.special {
            Special::Strength => p.rolling || p.dash > 0,
            Special::Glide => p.gliding,
        };
        self.wild = if self.human {
            0
        } else if changing {
            // 대시한 고양이는 곧 아이로 돌아와 발을 버틴다.
            if p.rolling || p.gliding { HOLD } else { 2 }
        } else if carrying || p.hook.is_some() || p.pounding || self.roar.is_some() || !p.active() || self.due > 0 {
            0
        } else {
            self.wild.saturating_sub(1)
        };
        // 벨 것을 미뤄 두었으면 얼른 아이로 돌아온다.
        let step = if self.wild > 0 { 1.0 } else if self.due > 0 { -2.0 } else { -1.0 } / CHANGE_TICKS;
        let change = (self.now.change + step).clamp(0.0, 1.0);
        let mut beast = match p.special {
            Special::Strength => {
                self.leap += (f32::from(u8::from(flying)) - self.leap) * 0.2;
                cast.beast.looped(Clip::Sprint, self.stride).mix(&cast.beast.sample(Clip::Air, 0.0), self.leap)
            }
            Special::Glide => cast.beast.looped(Clip::Glide, self.clock / cast.beast.length(Clip::Glide)),
        };
        trail(&cast.beast, &mut beast, self.tail.value * 0.6);
        let frame = Frame { pose, beast, change, stretch: self.stretch.value.x.clamp(-0.35, 0.3), pull: drawn, roll: if grasp > 0.0 { roll(sweep) * grasp } else { 0.0 }, push: self.ball.with_y(0.0).normalize_or_zero() * self.brace, lean: self.lean.value, spin, hop };
        self.before = std::mem::replace(&mut self.now, frame);
        // 한 바퀴를 다 돈 각도는 0과 같다. 두 틱 사이에서 거꾸로 풀리지 않게 한다.
        let turned = (self.before.spin - self.now.spin) / TAU;
        self.before.spin -= turned.round() * TAU;

        // 날이 지나온 자리를 남긴다. 한 틱에 크게 돌므로 잘게 나눈다.
        let hot = if self.raise > 0.5 && !busy && self.blown >= self.late && p.flip == 0 && !p.rolling && !p.pounding { ease(1.5 - (self.blown - self.late) / (self.beat * 0.45).min(9.0)) } else { 0.0 };
        if self.path.last().is_some_and(|l| l.0.distance(p.pos) > 4.0) {
            self.path.clear();
        }
        let face = Quat::from_rotation_y((-p.facing.x).atan2(-p.facing.z));
        for n in 1..=PATH {
            let t = n as f32 / PATH as f32;
            let look = self.look(cast, t);
            if look.beast {
                self.path.clear();
                break;
            }
            let weapon = look.stand(p.prev_pos.lerp(p.pos, t), face, Quat::IDENTITY) * skeleton.weapon(&look);
            // 검은 코등이에서 칼끝까지다.
            let [near, tip] = [[-0.05, 1.77], [-0.15, 0.78]][who].map(|y| weapon.transform_point3(Vec3::Y * y));
            self.path.push((near, tip, hot));
        }
        if self.blown <= WHIP && self.late == 0.0 {
            let weapon = self.look(cast, 1.0).stand(Vec3::ZERO, Quat::IDENTITY, Quat::IDENTITY) * skeleton.wand(&skeleton.matrices(&self.now.pose));
            self.mouth = weapon.transform_point3(RING);
        }
        if struck {
            // 검 끝이, 지팡이라면 그 발이 닿은 땅이 튄다.
            let tip = self.path.last().map_or(p.pos + p.facing * 0.6, |m| if strike.stakes() { m.0.lerp(m.1, (FOOT.y + 0.15) / (0.78 + 0.15)) } else { m.1 });
            self.slam = Some((tip.with_y(p.pos.y - RADIUS), 0.4 + 0.2 * stance, 0.0));
        }
        let old = self.path.len().saturating_sub(PATH * (self.life() as usize + 1) + 1);
        self.path.drain(..old);
    }

    /// 검을 칼집에서 뽑은 길이와, `Skeleton::gripping`의 `sweep`과, 오른손이 칼자루를 쥔 정도.
    fn scabbard(&self) -> (f32, f32, f32) {
        if self.away >= 1.0 {
            return (0.0, 0.0, 0.0);
        }
        if self.away == 0.0 {
            // 쥐고, 점점 빠르게 뽑는다. 넣다 말았으면 거기서부터 뽑는다.
            let part = ((self.blown - 2.0) / (self.late - 2.0)).clamp(0.0, 1.0);
            let grasp = if self.late > 0.0 && self.blown <= self.late { ease((self.blown + 1.5) / 3.5) } else { 0.0 };
            return if self.blown < self.late { ((PULL * part.powf(1.5)).max(self.now.pull), 0.0, grasp) } else { (PULL, 0.0, grasp) };
        }
        // 칼끝을 뒤로 돌려 입에 대고, 밀어 넣고, 손을 뗀다.
        let sweep = SWEEP * (1.0 - ease(self.away / 0.35));
        let pull = PULL * (1.0 - ease((self.away - 0.38) / (HOME - 0.38)));
        (pull, sweep, ease(self.away / 0.2) * (1.0 - ease((self.away - 0.82) / 0.18)))
    }

    /// 지금 휘두르고 있는 온몸의 자세. 휘두른 뒤에는 잠깐 버티다 다음 동작을 감고, 더 잇지 않으면 겨눈 자세로 돌아온다.
    fn swing(&self, skeleton: &Skeleton, who: usize) -> Pose {
        let (now, next) = (&COMBO[who][self.step], &COMBO[who][(self.step + 1) % 4]);
        let (age, beat) = (self.blown - self.late, self.beat);
        let at = if age < 0.0 {
            now.coil * self.scabbard().0 / PULL
        } else if age < WHIP {
            now.coil + (now.hit - now.coil) * (age + 1.0) / (WHIP + 1.0)
        } else {
            // 느린 무기일수록 휘두른 힘이 오래 남고, 지팡이는 내려서는 틱에 땅을 찧는다.
            let part = if now.stakes() { ((age - WHIP) / (now.land(beat) - WHIP)).min(1.0).powi(2) } else { 1.0 - (-(age - WHIP) / (1.4 + beat * 0.06)).exp() };
            now.hit + (now.end - now.hit) * part
        };
        let mut pose = skeleton.play(now, at);
        // 무거운 무기는 일찍부터 곧장 오래 끌어 올리고, 찍은 자세는 잠깐 버틴다.
        let heavy = heavy(beat);
        let start = (beat * (0.5 - 0.2 * heavy)).max(if now.slam { now.land(beat) + 3.0 } else { 0.0 }).max(self.late + WHIP + 3.0).min(beat - 2.0);
        // 휘두른 무게에 끌려 몸이 가라앉았다 들린다. 땅을 짚은 지팡이는 몸을 받치고, 내리찍은 검은 땅에 박히지 않을 만큼만 가라앉는다.
        let sag = if now.stakes() { 0.0 } else if now.slam { heavy * 0.2 } else { heavy } * (((age - WHIP) / (start + 8.0)).clamp(0.0, 1.0) * PI).sin();
        for (name, turn) in [("Spine", -0.20), ("Chest", -0.14), ("Head", 0.16)] {
            let i = skeleton.joint(name);
            pose.turns[i] = Quat::from_rotation_x(turn * sag) * pose.turns[i];
        }
        let wind = ((self.blown - start) / (beat - start)).clamp(0.0, 1.0);
        if wind > 0.0 {
            let coil = skeleton.play(next, next.coil - (next.coil - next.from) * (1.0 - ease(wind)) * (1.0 - heavy));
            pose = pose.mix(&coil, ease(wind * 2.0) * (1.0 - heavy) + (ease(wind) + wind) * 0.5 * heavy);
        }
        let calm = ease((self.blown - beat - 6.0) / 16.0);
        if calm > 0.0 {
            let guard = skeleton.looped(Clip::Guard, age * DT / skeleton.length(Clip::Guard));
            // 2P는 곧게 선다.
            let guard = guard.mix(&skeleton.looped(Clip::Idle, 0.0), [0.0, 0.45][who]);
            pose = pose.mix(&guard, calm);
        }
        pose
    }

    /// 딛고 선 발을 제자리에 두고, 자세가 멀리 바꾼 발은 들어서 옮긴다. `hold`가 0이면 자세를 그대로 따른다.
    fn plant(&mut self, skeleton: &Skeleton, pose: &mut Pose, hop: Vec3, hold: f32) {
        // 발은 내디딘 몸이 아니라 땅에 붙어 있다.
        let goals = skeleton.ankles(pose).map(|at| at + hop);
        let swift = self.blown < 5.0;
        for (n, side) in ["L", "R"].into_iter().enumerate() {
            let (goal, other) = (goals[n], self.feet[1 - n].part);
            let foot = &mut self.feet[n];
            // 처음부터 높이 든 발은 차거나 도는 발이다.
            if hold < 0.3 || goal.y > -0.2 {
                *foot = Foot { at: goal, from: goal, part: 1.0 };
                continue;
            }
            if foot.part < 1.0 {
                foot.part = (foot.part + if swift { 0.34 } else { 0.2 }).min(1.0);
                let t = ease(foot.part);
                foot.at = foot.from.lerp(goal, t) + Vec3::Y * (foot.part * PI).sin() * foot.from.distance(goal) * 0.3;
            } else if foot.at.with_y(0.0).distance(goal.with_y(0.0)) > 0.07 && (swift || other >= 1.0) {
                (foot.from, foot.part) = (foot.at, 0.0);
            } else {
                foot.at.y = goal.y;
            }
            skeleton.step(pose, side, goal.lerp(foot.at, hold) - hop);
        }
    }

    /// 공격이 떠난 자리. 무기가 지나간 뒤에도 거기서 앞으로 간다.
    pub fn mouth(&self) -> Option<Vec3> {
        (self.due > 0 || (self.blown > WHIP || self.late > 0.0) && self.blown < 12.0 + self.late).then_some(self.mouth)
    }

    /// 미룬 지 오래되어 검기를 더는 감춰 두지 않는다.
    fn overdue(&self) -> bool {
        self.due.saturating_sub(self.cooldown) > OVERDUE
    }

    /// 검을 뽑아 베는 동안, 막 쏜 것을 감춰 둘 틱. 날이 앞을 가를 때 검기가 나와 제자리를 따라잡는다.
    pub fn wait(&self) -> f32 {
        if self.due > 0 && !self.overdue() {
            // 곧 벨 수 있으면 그 날에서 나오게 감춰 둔다.
            return OVERDUE as f32 + 1.0;
        }
        if self.late > 0.0 && !self.left && self.blown < self.late + 20.0 { self.late + WHIP - 1.0 } else { 0.0 }
    }

    /// 자취가 남는 틱. 느린 무기는 큰 공격이 비킨 뒤에도 보이게 오래 남는다.
    fn life(&self) -> f32 {
        7.0 + (heavy(self.beat) * 10.0).round()
    }

    /// 무기가 지나온 자리와 그것이 남는 틱과, 땅을 친 자리.
    #[allow(clippy::type_complexity)]
    pub fn marks(&self) -> (&[(Vec3, Vec3, f32)], f32, Option<(Vec3, f32, f32)>) {
        (&self.path, self.life(), self.slam)
    }

    pub fn steps(&self) -> &[(Step, Vec3, f32, f32)] {
        &self.steps
    }

    /// 두 틱 사이의 `t`에서 그릴 모습.
    pub fn look(&self, cast: &Cast, t: f32) -> Look {
        let (a, b) = (&self.before, &self.now);
        let change = a.change + (b.change - a.change) * t;
        let beast = change >= 0.5;
        let (lean, spin) = (a.lean.lerp(b.lean, t), a.spin.lerp(b.spin, t));
        let bones = if beast { cast.beast.matrices(&a.beast.mix(&b.beast, t)) } else { cast.kid.matrices(&a.pose.mix(&b.pose, t)) };
        Look {
            beast,
            bones,
            stretch: a.stretch + (b.stretch - a.stretch) * t,
            size: 0.3 + 0.7 * (2.0 * change - 1.0).abs(),
            change,
            // 다 뽑은 뒤에는 손을 따라간다.
            pull: if a.pull.min(b.pull) < PULL { a.pull + (b.pull - a.pull) * t } else { PULL },
            roll: a.roll + (b.roll - a.roll) * t,
            push: a.push.lerp(b.push, t),
            palms: self.brace > 0.5 && self.raise < 0.1 || self.palms.is_some(),
            lean: Quat::from_rotation_z(lean.y) * Quat::from_rotation_x(lean.x),
            spin: Quat::from_rotation_y(spin.y) * Quat::from_rotation_x(spin.x),
            hop: a.hop.lerp(b.hop, t),
        }
    }
}

/// 걸음마다 가장 어울리는 속도(m/s).
const GAITS: [(f32, Clip); 4] = [(0.0, Clip::Idle), (1.3, Clip::Walk), (5.0, Clip::Jog), (16.0, Clip::Sprint)];
/// 보폭을 재어 둔 속도의 사이와 가장 빠른 속도.
const PACED: (f32, f32) = (0.5, 20.0);
/// 이보다 자주 딛으면 다리가 헛돌아 보인다.
const PACE: f32 = 2.4;

/// 빨리 달릴수록 자주 딛는 대신 다리를 크게 벌린다. 허벅지가 흔들리는 폭에 곱한다.
fn stretch(speed: f32) -> f32 {
    1.0 + 0.32 * ease((speed - 4.0) / 8.0)
}

/// `speed`에서 섞을 두 걸음과 섞는 정도.
fn gait(speed: f32) -> (Clip, Clip, f32) {
    let faster = GAITS.iter().position(|g| g.0 > speed).unwrap_or(GAITS.len() - 1);
    let ((low, slow), (high, fast)) = (GAITS[faster - 1], GAITS[faster]);
    (slow, fast, ((speed - low) / (high - low)).clamp(0.0, 1.0))
}

/// 두 발바닥의 앞뒤 네 자리.
fn soles(skeleton: &Skeleton, pose: &Pose) -> [Vec3; 4] {
    let world = skeleton.world(pose);
    [("FootL", -0.13), ("FootL", 0.05), ("FootR", -0.13), ("FootR", 0.05)].map(|(name, z)| {
        let foot = skeleton.joint(name);
        let sole = skeleton.rest(name).with_y(-0.49) + Vec3::Z * z;
        (world[foot] * skeleton.joints[foot].rest.inverse()).transform_point3(sole)
    })
}

/// 땅을 딛은 발이 한 바퀴에 몸을 밀고 가는 거리들. 가장 낮은 자리를 딛은 자리로 본다.
fn pushes(skeleton: &Skeleton, speed: f32) -> Vec<f32> {
    let at = |stride: f32| {
        let mut pose = running(skeleton, speed, 0.0, stride);
        skeleton.lift(&mut pose);
        soles(skeleton, &pose)
    };
    let step = |i: usize| {
        let (now, next) = (at(i as f32 / 60.0), at(i as f32 / 60.0 + 0.01));
        let low = (0..4).min_by(|&a, &b| now[a].y.total_cmp(&now[b].y)).expect("발이 있다");
        (now[low].y < -0.46).then(|| (next[low].z - now[low].z) / 0.01)
    };
    let mut all: Vec<f32> = (0..60).filter_map(step).collect();
    all.sort_by(f32::total_cmp);
    all
}

/// `PACED`의 속도마다 발이 끌리지 않게 1초에 도는 바퀴 수.
fn paces(skeleton: &Skeleton) -> Vec<f32> {
    let pace = |i: usize| {
        let speed = i as f32 * PACED.0;
        // 거의 선 사람의 보폭은 0에 가까우므로 느린 걸음의 박자를 지킨다.
        let all = pushes(skeleton, speed.max(GAITS[1].0));
        let middle = &all[all.len() / 4..all.len() * 3 / 4];
        (speed.max(GAITS[1].0) / (middle.iter().sum::<f32>() / middle.len() as f32)).min(PACE)
    };
    (0..=(PACED.1 / PACED.0) as usize).map(pace).collect()
}

/// 서기, 걷기, 조깅, 질주를 속도에 맞춰 섞는다. 걸음의 위치가 같아서 섞어도 발이 꼬이지 않는다.
fn running(skeleton: &Skeleton, speed: f32, clock: f32, stride: f32) -> Pose {
    let pose = |clip| match clip {
        Clip::Idle => skeleton.looped(clip, clock / skeleton.length(clip)),
        // 앞뒤의 순간을 섞어 무릎이 채이지 않게 한다.
        _ => skeleton.looped(clip, stride - 0.025).mix(&skeleton.looped(clip, stride + 0.025), 0.5),
    };
    let (slow, fast, part) = gait(speed);
    let mut pose = pose(slow).mix(&pose(fast), part);
    for name in ["ThighL", "ThighR"] {
        let i = skeleton.joint(name);
        let rest = skeleton.joints[i].turn;
        pose.turns[i] = Quat::from_scaled_axis(between(rest, pose.turns[i]) * stretch(speed)) * rest;
    }
    pose
}

/// 꼬리와 귀와 외투 자락이 몸을 뒤늦게 따라가게 한다. x는 위아래, y는 좌우다.
fn trail(skeleton: &Skeleton, pose: &mut Pose, sway: Vec2) {
    drape(skeleton, pose, sway);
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

/// 외투의 뒷자락은 뒤로 간 다리에, 옆자락은 제 쪽 다리에 밀린다. 달리면 뒤로 날리고 떨어지면 들린다.
fn drape(skeleton: &Skeleton, pose: &mut Pose, sway: Vec2) {
    if !skeleton.joints.iter().any(|j| j.name == "CoatB1") {
        return;
    }
    // 다리가 앞으로 나간 각과 오른쪽으로 벌어진 각. 관절에서는 y가 앞이고 z가 위다.
    let [left, right] = ["ThighL", "ThighR"].map(|name| {
        let way = pose.turns[skeleton.joint(name)] * Vec3::NEG_Z;
        Vec2::new(way.y.atan2(-way.z).clamp(-1.3, 1.3), way.x.clamp(-1.0, 1.0).asin())
    });
    let blown = sway.x.abs() * 0.8;
    let flare = (-sway.x).max(0.0) * 0.5;
    let swing = sway.y * 0.35;
    let back = left.x.min(right.x).min(0.0) * 0.9 - blown;
    let side = |leg: Vec2, out: f32| Vec2::new(leg.x * 0.55 - blown * 0.8, (leg.y * out).max(0.0) * out * 0.8 + out * flare);
    for (panel, turn) in [("B", Vec2::new(back, 0.0)), ("L", side(left, -1.0)), ("R", side(right, 1.0))] {
        for (n, part) in [("1", 0.7), ("2", 0.45)] {
            // y축으로 돌리면 자락이 왼쪽으로 간다.
            pose.turns[skeleton.joint(&format!("Coat{panel}{n}"))] = Quat::from_rotation_y((swing - turn.y) * part) * Quat::from_rotation_x(turn.x * part);
        }
    }
    // 바닥이나 앞의 벽을 뚫을 자락은 몸 바깥쪽으로 펼쳐 놓는다.
    const HEM: f32 = -0.44;
    const WALL: f32 = -0.36;
    for (panel, out) in [("B", Vec3::Z), ("L", Vec3::new(-0.8, 0.0, 0.6)), ("R", Vec3::new(0.8, 0.0, 0.6))] {
        let [first, second] = ["1", "2"].map(|n| skeleton.joint(&format!("Coat{panel}{n}")));
        let world = skeleton.world(pose);
        let (root, knee) = (world[first].w_axis.truncate(), skeleton.joints[second].rest.w_axis.truncate());
        let end = Vec3::new(knee.x, HEM, knee.z) + out * 0.16;
        let hang = (world[second] * skeleton.joints[second].rest.inverse()).transform_point3(end) - root;
        let long = hang.length();
        let mut to = hang;
        to.z = to.z.max(WALL - root.z);
        let deep = ((HEM - root.y - to.y) / 0.15).clamp(0.0, 1.0);
        if deep > 0.0 {
            to.y = (HEM - root.y).max(-long);
            let flat = Vec3::new(to.x, 0.0, to.z + (to.z.max(0.0) - to.z) * deep) + out * 0.1 * deep;
            to = flat.normalize_or(out) * (long * long - to.y * to.y).max(0.0).sqrt() + Vec3::Y * to.y;
        }
        let up = Quat::from_mat4(&world[skeleton.joints[first].parent.expect("엉덩이")]);
        let push = Quat::from_rotation_arc(hang / long, to.normalize());
        pose.turns[first] = up.inverse() * push * up * pose.turns[first];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::{BIRD, CAT, ONE, TWO};

    /// 가만히 선 사람과 그의 뼈대. 0은 1P, 1은 2P다.
    fn stage(who: usize) -> (Player, Cast, Animator) {
        let mut world = sim::World::new(sim::level::Level::greybox());
        world.join(0);
        world.join(1);
        let mut p = world.players[who].clone().unwrap();
        (p.pos, p.prev_pos, p.vel, p.facing) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec3::NEG_Z);
        (p.ground, p.cooldown, p.invulnerable) = (Some(Vec3::Y), 0, 0);
        let cast = Cast::new([[ONE, CAT], [TWO, BIRD]][who].map(Skeleton::load));
        let animator = Animator::new(&cast);
        (p, cast, animator)
    }

    fn go(p: &mut Player, cast: &Cast, animator: &mut Animator) {
        animator.tick(cast, p, false, false);
        p.cooldown = p.cooldown.saturating_sub(1);
        let look = animator.look(cast, 0.5);
        assert!(look.bones.iter().all(|b| b.is_finite()), "뼈가 깨졌다");
        assert!(animator.marks().0.iter().all(|m| m.0.is_finite() && m.1.is_finite()), "자취가 깨졌다");
    }

    #[test]
    fn strikes_follow_one_another_and_start_over() {
        for who in 0..2 {
            let (mut p, cast, mut animator) = stage(who);
            let mut strike = |p: &mut Player, rest: u32| {
                p.cooldown = 15;
                (0..15 + rest).for_each(|_| go(p, &cast, &mut animator));
                animator.step
            };
            assert_eq!([0; 5].map(|_| strike(&mut p, 0)), [0, 1, 2, 3, 0]);
            assert_eq!(strike(&mut p, 20), 1);
            // 조금 쉰 것은 이어지고, 오래 쉬면 처음부터 한다.
            assert_eq!(strike(&mut p, LAPSE as u32 + 4), 2);
            assert_eq!(strike(&mut p, 0), 0);
            // 뛰어오르면 처음부터 한다.
            (p.ground, p.vel) = (None, Vec3::Y * 9.0);
            assert_eq!([strike(&mut p, 0), strike(&mut p, 0)], [0, 1]);
        }
    }

    #[test]
    fn the_weapon_is_ahead_when_the_attack_leaves() {
        // 가장 빠른 무기부터 가장 느린 무기까지
        let mut beats: Vec<u32> = sim::rpg::WEAPONS.iter().map(|w| w.cooldown).collect();
        beats.push(8);
        for (who, beat, how) in (0..2).flat_map(|who| beats.iter().flat_map(move |&beat| (0..3).map(move |how| (who, beat, how)))) {
            let (mut p, cast, mut animator) = stage(who);
            match how {
                0 => {}
                1 => p.vel = Vec3::NEG_Z * 12.0,
                _ => p.ground = None,
            }
            (0..20).for_each(|_| go(&mut p, &cast, &mut animator));
            for step in 0..4 {
                p.cooldown = beat;
                for tick in 0..beat {
                    go(&mut p, &cast, &mut animator);
                    // 칼집에서 뽑는 첫 베기는 그만큼 늦다.
                    if tick as f32 == animator.late + WHIP {
                        let look = animator.look(&cast, 1.0);
                        let ring = (look.stand(Vec3::ZERO, Quat::IDENTITY, Quat::IDENTITY) * cast.kid.wand(&look.bones)).transform_point3(RING);
                        assert_eq!(animator.step, step);
                        assert!(ring.z < -0.35 && ring.x.abs() < 0.75 && ring.y > -0.45, "{who} {beat} {how} {step}: 무기가 {ring}에 있다");
                    }
                }
            }
        }
    }

    /// 원점에 선 사람이 쥔 무기의 자리.
    fn held(animator: &Animator, cast: &Cast) -> Mat4 {
        let look = animator.look(cast, 1.0);
        look.stand(Vec3::ZERO, Quat::IDENTITY, Quat::IDENTITY) * cast.kid.wand(&look.bones)
    }

    /// 1P는 무기의 머리로, 2P는 지팡이의 발로 땅을 친다.
    #[test]
    fn a_finisher_hits_the_ground() {
        for (who, beat, speed) in (0..2).flat_map(|who| [8, 15, 38].into_iter().flat_map(move |beat| [0.0, 12.0].map(|speed| (who, beat, speed)))) {
            let (mut p, cast, mut animator) = stage(who);
            p.vel = Vec3::NEG_Z * speed;
            (0..20).for_each(|_| go(&mut p, &cast, &mut animator));
            let mut hits = 0;
            for tick in 0..beat * 4 {
                if tick % beat == 0 {
                    p.cooldown = beat;
                }
                go(&mut p, &cast, &mut animator);
                if animator.slam.is_some_and(|s| s.2 == 0.0) {
                    hits += 1;
                    let (hit, high) = if who == 1 { (held(&animator, &cast).transform_point3(FOOT), -0.44) } else { (animator.path.last().unwrap().1, if speed > 0.0 { 0.25 } else { -0.1 }) };
                    assert!(hit.z < -0.2 && hit.y < high, "{who} {beat} {speed}: 친 끝이 {hit}에 있다");
                    let slam = animator.slam.unwrap().0;
                    assert!((slam - hit).with_y(0.0).length() < 0.02, "{who} {beat} {speed}: {hit}을 쳤는데 {slam}이 튄다");
                }
            }
            // 달리는 2P의 지팡이는 땅에 닿지 않으므로 땅도 튀지 않는다.
            assert_eq!(hits, u32::from(who == 0 || speed == 0.0), "{who} {beat} {speed}");
        }
    }

    /// 선 채로 내리찍은 검은 땅에 닿되 박히지 않는다.
    #[test]
    fn no_sword_sinks_into_the_ground() {
        for weapon in &sim::rpg::WEAPONS {
            let (mut p, cast, mut animator) = stage(0);
            (0..20).for_each(|_| go(&mut p, &cast, &mut animator));
            let mut low = f32::MAX;
            for tick in 0..weapon.cooldown * 4 + 60 {
                if tick % weapon.cooldown == 0 && tick < weapon.cooldown * 4 {
                    p.cooldown = weapon.cooldown;
                }
                go(&mut p, &cast, &mut animator);
                low = low.min(animator.path.last().unwrap().1.y);
            }
            assert!((-0.53..-0.47).contains(&low), "{}: 칼끝이 {low}까지 내려간다", weapon.names[0]);
        }
    }

    /// 가만히 선 2P의 지팡이는 땅을 짚는다. 숨을 쉬는 동안에도 뜨거나 박히지 않는다.
    #[test]
    fn the_resting_staff_stands_on_the_ground() {
        let (mut p, cast, mut animator) = stage(1);
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for tick in 0..600 {
            go(&mut p, &cast, &mut animator);
            if tick >= 60 {
                let foot = held(&animator, &cast).transform_point3(FOOT).y;
                (low, high) = (low.min(foot), high.max(foot));
            }
        }
        assert!(low > -0.51 && high < -0.48, "지팡이의 발이 {low}에서 {high} 사이에 있다");
    }

    /// 주문을 외는 지팡이는 땅속에도 고깔 속에도 몸속에도 들어가지 않는다.
    #[test]
    fn the_staff_clears_the_ground_and_the_body() {
        for (beat, speed) in [8, 15, 38].into_iter().flat_map(|beat| [0.0, 12.0].map(|speed| (beat, speed))) {
            let (mut p, cast, mut animator) = stage(1);
            p.vel = Vec3::NEG_Z * speed;
            (0..40).for_each(|_| go(&mut p, &cast, &mut animator));
            let mut last = f32::MAX;
            for tick in 0..beat * 8 + 60 {
                if tick % beat == 0 && tick < beat * 8 {
                    p.cooldown = beat;
                }
                go(&mut p, &cast, &mut animator);
                let look = animator.look(&cast, 1.0);
                let stand = look.stand(Vec3::ZERO, Quat::IDENTITY, Quat::IDENTITY);
                let head = cast.kid.joint("Head");
                // 고깔은 뒤통수 위의 둥근 자리로 본다.
                let hat = (stand * look.bones[head] * cast.kid.bound(head)).transform_point3(cast.kid.rest("Head") + Vec3::Y * 0.26);
                let staff = held(&animator, &cast);
                let (ring, heel) = (staff.transform_point3(RING), staff.transform_point3(FOOT));
                assert!(heel.y > -0.53, "{beat} {speed} {tick}: 지팡이의 발이 {heel}에 있다");
                assert!(ring.distance(hat) > 0.2, "{beat} {speed} {tick}: 지팡이 머리가 모자에서 {}", ring.distance(hat));
                let [hips, spine, chest] = ["Hips", "Spine", "Chest"].map(|name| {
                    let i = cast.kid.joint(name);
                    (stand * look.bones[i] * cast.kid.bound(i)).transform_point3(cast.kid.rest(name))
                });
                let trunk = |(a, b): (Vec3, Vec3)| (0..=60).map(move |n| ring.lerp(heel, n as f32 / 60.0)).map(|at| at.distance(a.lerp(b, ((at - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0)))).fold(f32::MAX, f32::min);
                let gap = [(hips, spine), (spine, chest)].map(trunk).into_iter().fold(f32::MAX, f32::min);
                // 빠르게 후리는 한 틱은 스쳐도 보이지 않는다.
                assert!(gap.max(last) > 0.12, "{beat} {speed} {tick}: 지팡이가 몸통에서 {gap}");
                last = gap;
            }
        }
    }

    /// 칼집에 든 검은 칼집의 한가운데를 따라 놓이고, 코등이가 입에 닿는다.
    #[test]
    fn the_sheathed_sword_lies_in_the_scabbard() {
        let skeleton = Skeleton::load(ONE);
        let file = gltf::Gltf::from_slice(ONE).unwrap();
        // 받은 자세 그대로면 뼈의 행렬이 모두 항등이다.
        let sword = skeleton.sheathed(&vec![Mat4::IDENTITY; skeleton.joints.len()], 0.0).inverse();
        let (mut low, mut high, mut count) = (f32::MAX, f32::MIN, 0);
        for part in file.meshes().flat_map(|m| m.primitives()).filter(|p| p.material().name().is_some_and(|n| n.starts_with("Blade"))) {
            for at in part.reader(|_| file.blob.as_deref()).read_positions().unwrap() {
                let at = sword.transform_point3(at.into());
                // 칼자루 끝에서 잰 거리로 고쳐 휜 만큼을 뺀다. 안은 날보다 넓고 겉은 얇다.
                let d = (at.y + 0.3) / 4.057 + 0.11;
                let off = Vec2::new(at.x, at.z + 0.16 * (d - 0.17).powi(2) * 4.057) / 4.057;
                assert!(off.x.abs() < 0.0102 && off.y.abs() < 0.0137, "{d}: 칼집이 검에서 {off}만큼 벗어났다");
                (low, high, count) = (low.min(d), high.max(d), count + 1);
            }
        }
        assert!(count > 100 && (low - 0.1715).abs() < 0.001 && (high - 0.632).abs() < 0.001, "{count} {low} {high}");
    }

    /// 1P의 네 번의 베기는 날이 앞서고 손목이 꺾이지 않는다.
    #[test]
    fn the_edge_leads_every_cut() {
        for (beat, how) in [10, 15, 38].into_iter().flat_map(|beat| [0, 1, 2].map(|how| (beat, how))) {
            let (mut p, cast, mut animator) = stage(0);
            match how {
                0 => {}
                1 => p.vel = Vec3::NEG_Z * 12.0,
                _ => p.ground = None,
            }
            (0..20).for_each(|_| go(&mut p, &cast, &mut animator));
            let place = |animator: &Animator, t: f32| {
                let look = animator.look(&cast, t);
                let stand = look.stand(Vec3::ZERO, Quat::IDENTITY, Quat::IDENTITY);
                let at = |name: &str| (look.bones[cast.kid.joint(name)] * cast.kid.bound(cast.kid.joint(name))).transform_point3(cast.kid.rest(name));
                let fingers = (look.bones[cast.kid.joint("HandR")] * cast.kid.bound(cast.kid.joint("HandR"))).transform_vector3(Vec3::X);
                (stand * cast.kid.weapon(&look), fingers.angle_between(at("HandR") - at("ForeR")).to_degrees())
            };
            // 뽑아 벤 뒤 네 번을 더 이어, 뽑은 채로 하는 첫 베기까지 본다.
            for n in 0..5 {
                p.cooldown = beat;
                for tick in 0..beat {
                    go(&mut p, &cast, &mut animator);
                    if tick as f32 == animator.late + WHIP {
                        assert_eq!(animator.late > 0.0, n == 0);
                        let ((old, _), (now, wrist)) = (place(&animator, 0.5), place(&animator, 1.0));
                        let mid = Vec3::Y * 1.2;
                        let way = (now.transform_point3(mid) - old.transform_point3(mid)).reject_from(now.transform_vector3(Vec3::Y));
                        let lead = way.normalize().dot(now.transform_vector3(Vec3::Z).normalize());
                        assert!(lead > 0.8, "{beat} {how} {n}: 날이 {lead}만큼만 앞선다");
                        assert!(wrist < 85.0, "{beat} {how} {n}: 손목이 {wrist}도 꺾였다");
                    }
                }
            }
        }
    }

    /// 첫 공격에 칼집을 따라 뽑고, 싸움이 끝나면 넣고, 두 손을 쓰면 바로 넣는다.
    #[test]
    fn the_sword_leaves_and_returns_to_the_scabbard() {
        let (mut p, cast, mut animator) = stage(0);
        // 손이 칼자루를 쥐고 있는지와, 뽑은 길이.
        let hold = |animator: &Animator| {
            let look = animator.look(&cast, 1.0);
            let [sword, hand] = [cast.kid.weapon(&look), cast.kid.wand(&look.bones)].map(|m| m.transform_point3(Vec3::Y * -0.3));
            (look.pull, sword.distance(hand) < 0.05)
        };
        (0..20).for_each(|_| go(&mut p, &cast, &mut animator));
        assert_eq!(hold(&animator), (0.0, false));
        p.cooldown = 15;
        let mut last = 0.0;
        for tick in 0..=DRAW as u32 {
            go(&mut p, &cast, &mut animator);
            let (pull, held) = hold(&animator);
            assert!(pull >= last && (tick < 2 || held), "{tick}: {pull} {held}");
            last = pull;
        }
        assert_eq!(last, PULL);
        // 겨누고 있다가 다시 치면 또 뽑지 않는다.
        (0..60).for_each(|_| go(&mut p, &cast, &mut animator));
        p.cooldown = 15;
        go(&mut p, &cast, &mut animator);
        assert!(animator.late == 0.0 && hold(&animator) == (PULL, true));
        // 가만히 두면 손으로 밀어 넣는다.
        for tick in 0..(15.0 + READY + SHEATHE[0]) as u32 + 2 {
            go(&mut p, &cast, &mut animator);
            let (pull, held) = hold(&animator);
            assert!(pull == 0.0 || held, "{tick}: 칼자루를 놓쳤다");
        }
        assert_eq!(hold(&animator), (0.0, false));
        // 달려가면 얼른 넣고, 고리를 잡으면 바로 넣는다.
        for hook in [false, true] {
            p.cooldown = 15;
            (0..12).for_each(|_| go(&mut p, &cast, &mut animator));
            assert_eq!(hold(&animator).0, PULL);
            if hook {
                (p.ground, p.hook) = (None, Some((Vec3::Y * 5.0, 5)));
                go(&mut p, &cast, &mut animator);
            } else {
                p.vel = Vec3::NEG_Z * 10.0;
                (0..30).for_each(|_| go(&mut p, &cast, &mut animator));
            }
            assert_eq!(hold(&animator).0, 0.0, "{hook}");
        }
    }

    /// 첫 검기는 날이 앞을 가를 때까지 감추고, 이어 베거나 지팡이로 쏠 때는 바로 보인다.
    #[test]
    fn the_first_wave_waits_for_the_blade() {
        for (who, first) in [(0, DRAW + WHIP - 1.0), (1, 0.0)] {
            let (mut p, cast, mut animator) = stage(who);
            (0..5).for_each(|_| go(&mut p, &cast, &mut animator));
            for wait in [first, 0.0] {
                p.cooldown = 15;
                go(&mut p, &cast, &mut animator);
                assert_eq!(animator.wait(), wait, "{who}");
                (0..15).for_each(|_| go(&mut p, &cast, &mut animator));
            }
        }
    }

    /// 고양이였거나 벽에 붙어 있어도 누른 공격은 칼집에서 뽑아 벤다.
    #[test]
    fn attacks_pressed_in_the_middle_of_a_move_still_cut() {
        for (how, after) in [("dash", 0), ("dash", 1), ("roll", 1), ("roll", 6), ("push", 1), ("slide", 0), ("kick", 0), ("pound", 0), ("crash", 0)] {
            let (mut p, cast, mut animator) = stage(0);
            (0..5).for_each(|_| go(&mut p, &cast, &mut animator));
            let act = |p: &mut Player, on: bool| match how {
                "dash" => p.dash = u32::from(on),
                "roll" => p.rolling = on,
                "push" => p.push = on.then_some(Vec3::NEG_Z),
                "slide" => (p.ground, p.sliding) = (None, Some(Vec3::Z)),
                "kick" => (p.ground, p.kick) = (None, 34),
                "pound" => (p.ground, p.pounding) = (None, true),
                _ => (p.ground, p.pounding, p.vel.y) = if on { (None, true, -20.0) } else { (Some(Vec3::Y), false, 0.0) },
            };
            for _ in 0..20 {
                act(&mut p, true);
                go(&mut p, &cast, &mut animator);
            }
            (0..after).for_each(|_| {
                act(&mut p, false);
                go(&mut p, &cast, &mut animator);
            });
            p.cooldown = 15;
            let (mut last, mut most, mut hot) = (animator.now.pull, 0f32, 0f32);
            for tick in 0..15 {
                act(&mut p, false);
                go(&mut p, &cast, &mut animator);
                let pull = animator.now.pull;
                assert!(pull - last < PULL * 0.7, "{how} {tick}: 검이 {last}에서 {pull}로 튀었다");
                (last, most) = (pull, most.max(pull));
                hot = animator.path.last().map_or(hot, |l| hot.max(l.2));
            }
            // 내려찍는 동안에는 검이 칼집에 그대로 있다.
            let cuts = how != "pound";
            assert_eq!((most, hot > 0.9), if cuts { (PULL, true) } else { (0.0, false) }, "{how} {after}");
        }
    }

    /// 내려찍으며 누른 공격은 쿨타임이 끝났어도 땅에 닿자마자 벤다. 땅에 닿지 못하고 방울에 싸이면 잊는다.
    #[test]
    fn an_attack_pressed_in_a_pound_cuts_on_landing() {
        for (fall, lands) in [(0, true), (3, true), (25, true), (25, false)] {
            let (mut p, cast, mut animator) = stage(0);
            (p.ground, p.pounding) = (None, true);
            (0..10).for_each(|_| go(&mut p, &cast, &mut animator));
            p.cooldown = 15;
            (0..=fall).for_each(|_| go(&mut p, &cast, &mut animator));
            assert!(animator.due > 0 && animator.now.pull == 0.0, "{fall}");
            assert_eq!(animator.wait() > fall as f32, fall < 4, "{fall}");
            p.pounding = false;
            if lands {
                p.ground = Some(Vec3::Y);
            } else {
                p.state = sim::State::Bubble { ticks: 0 };
            }
            go(&mut p, &cast, &mut animator);
            assert_eq!((animator.due, animator.blown == 0.0), (0, lands), "{fall}");
            // 벌써 날아간 검기는 다시 감추지 않는다.
            assert_eq!(animator.wait() > 0.0, lands && fall < 4, "{fall}");
            let hot = (0..15).fold(0f32, |hot, _| {
                go(&mut p, &cast, &mut animator);
                hot.max(animator.path.last().unwrap().2)
            });
            assert_eq!(hot > 0.9, lands, "{fall}");
        }
    }

    /// 벽에 붙어 벤 검은 손에 쥐고 있다가 벽을 떠난 뒤에 넣는다. 그동안 칼자루가 머리로 오지 않고, 넣다가 벽에 붙으면 마저 넣되 막 넣기 시작했으면 도로 쥔다.
    #[test]
    fn the_sword_stays_in_hand_on_a_wall() {
        // 넣기 시작하자마자부터 다 넣은 때까지 다시 벽에 붙어 본다.
        for ticks in 1..=SHEATHE[1] as u32 {
            let (mut p, cast, mut animator) = stage(0);
            (p.ground, p.sliding) = (None, Some(Vec3::Z));
            (0..20).for_each(|_| go(&mut p, &cast, &mut animator));
            p.cooldown = 15;
            (0..DRAW as u32 + 2).for_each(|_| go(&mut p, &cast, &mut animator));
            for tick in 0..100 {
                go(&mut p, &cast, &mut animator);
                assert_eq!(animator.now.pull, PULL, "{tick}");
            }
            p.sliding = None;
            for tick in 0..ticks {
                go(&mut p, &cast, &mut animator);
                let look = animator.look(&cast, 1.0);
                let head = cast.kid.joint("Head");
                let face = (look.bones[head] * cast.kid.bound(head)).transform_point3(cast.kid.rest("Head") + Vec3::Y * 0.1);
                let grip = cast.kid.weapon(&look).transform_point3(Vec3::Y * -0.3);
                assert!(grip.distance(face) > 0.35, "{tick}: 칼자루가 머리에서 {}", grip.distance(face));
            }
            assert!(animator.away > 0.0);
            p.sliding = Some(Vec3::Z);
            for tick in 0..12 {
                go(&mut p, &cast, &mut animator);
                assert_eq!(animator.now.pull, if ticks == 1 { PULL } else { 0.0 }, "{ticks} {tick}");
            }
            assert_eq!(animator.away, if ticks == 1 { 0.0 } else { 1.0 }, "{ticks}");
        }
    }

    /// 떠서 검을 넣다가 달리며 내려서거나 공중제비를 돌아도 무릎과 발이 튀지 않는다.
    #[test]
    fn sheathing_never_jerks_the_legs() {
        for lands in [true, false] {
            let (mut p, cast, mut animator) = stage(0);
            p.ground = None;
            (0..20).for_each(|_| go(&mut p, &cast, &mut animator));
            p.cooldown = 15;
            (0..60).take_while(|_| {
                go(&mut p, &cast, &mut animator);
                !(0.2..1.0).contains(&animator.away)
            }).count();
            assert!((0.2..0.3).contains(&animator.away));
            if lands {
                (p.ground, p.vel) = (Some(Vec3::Y), Vec3::NEG_Z * 8.0);
            } else {
                p.flip = 20;
            }
            let legs = |animator: &Animator| ["ShinL", "ShinR", "FootL", "FootR"].map(|name| {
                let i = cast.kid.joint(name);
                (animator.look(&cast, 1.0).bones[i] * cast.kid.bound(i)).transform_point3(cast.kid.rest(name))
            });
            let old = legs(&animator);
            go(&mut p, &cast, &mut animator);
            let most = old.iter().zip(legs(&animator)).map(|(a, b)| a.distance(b)).fold(0.0, f32::max);
            assert!(most < 0.04, "{lands}: {most}");
        }
    }

    #[test]
    fn a_heavy_swing_never_freezes() {
        for who in 0..2 {
            let (mut p, cast, mut animator) = stage(who);
            let (mut last, mut still) = (Vec3::ZERO, 0);
            for tick in 0..38 * 5 {
                if tick % 38 == 0 {
                    p.cooldown = 38;
                }
                go(&mut p, &cast, &mut animator);
                let ring = animator.path.last().unwrap().1;
                still = if ring.distance(last) < 0.006 { still + 1 } else { 0 };
                assert!(still <= 5, "{who} {tick}: 멈춰 있다");
                last = ring;
            }
        }
    }

    #[test]
    fn broken_off_moves_leave_nothing_behind() {
        for who in 0..2 {
            // 내려찍다 끊긴 뒤의 착지는 가볍다.
            let (mut p, cast, mut animator) = stage(who);
            (p.ground, p.pounding) = (None, true);
            (0..10).for_each(|_| go(&mut p, &cast, &mut animator));
            p.pounding = false;
            (0..10).for_each(|_| go(&mut p, &cast, &mut animator));
            p.ground = Some(Vec3::Y);
            go(&mut p, &cast, &mut animator);
            assert!(animator.slam.is_none() && animator.state != State::Crash);
            // 매달린 손은 쏘아도 고리를 놓지 않는다.
            (p.ground, p.hook) = (None, Some((Vec3::Y * 5.0, 5)));
            (0..20).for_each(|_| go(&mut p, &cast, &mut animator));
            p.cooldown = 15;
            go(&mut p, &cast, &mut animator);
            assert_eq!(animator.raise, 0.0);
            // 맞아서 놓치면 돌지 않고 젖혀진다.
            (p.hook, p.vel, p.invulnerable) = (None, Vec3::new(0.0, 6.0, 8.0), 90);
            go(&mut p, &cast, &mut animator);
            assert!(animator.state == State::Hurt && animator.tumble == 0);
            assert!(animator.steps().iter().all(|s| s.0 == Step::Land));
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
                        let wrist = skeleton.rest(&format!("Hand{side}"));
                        let gap = (bones[hand] * skeleton.bound(hand)).transform_point3(wrist + Vec3::X * s * 0.06).distance(palm(ball, s));
                        assert!(gap < 0.1, "{far} {clip:?} {i} {side}: 손이 공에서 {gap} 떨어졌다");
                    }
                }
            }
        }
    }

    /// 동작이 바뀌는 틱에도 관절이 튀지 않는다.
    #[test]
    fn moves_flow_into_each_other() {
        for who in 0..2 {
            let (mut p, cast, mut animator) = stage(who);
            let mut worst = 0f32;
            for t in 0..300 {
                p.prev_pos = p.pos;
                // 달리다 뛰고, 내려서 계속 달리다 선다.
                let speed = if t < 220 { (t as f32 * 0.17).min(12.0) } else { (12.0 - (t - 220) as f32 * 0.3).max(0.0) };
                p.vel = Vec3::NEG_Z * speed;
                p.ground = (!(100..140).contains(&t)).then_some(Vec3::Y);
                if p.ground.is_none() {
                    p.vel.y = 12.0 - (t - 100) as f32 * 0.6;
                }
                go(&mut p, &cast, &mut animator);
                let turns = |f: &Frame| f.pose.turns.clone();
                let jump = turns(&animator.before).iter().zip(turns(&animator.now)).map(|(a, b)| between(*a, b).length()).fold(0.0, f32::max);
                if t > 0 && jump > worst {
                    worst = jump;
                }
            }
            println!("{who} {worst:.2}");
            assert!(worst < 0.65, "{who}: 관절이 한 틱에 {worst} 돌았다");
        }
    }

    #[test]
    fn feet_keep_up_with_the_ground() {
        for who in 0..2 {
            let cast = stage(who).1;
            for speed in [1.3, 1.8, 2.3, 3.0, 4.2, 5.0, 6.7, 8.0, 10.0, 12.0] {
                let all = pushes(&cast.kid, speed);
                let slip = 1.0 - all[all.len() / 2] * cast.pace(speed) / speed;
                assert!(slip.abs() < 0.25, "{speed}: 발이 땅에서 {slip}만큼 미끄러진다");
                for i in 0..60 {
                    let mut pose = running(&cast.kid, speed, 0.0, i as f32 / 60.0);
                    cast.kid.lift(&mut pose);
                    assert!(cast.kid.low(&pose) > -0.505, "{speed}: 발이 땅속에 있다");
                }
            }
        }
    }

    #[test]
    fn the_coat_stays_behind_the_legs() {
        for glb in [ONE, TWO] {
            let skeleton = Skeleton::load(glb);
            for (clip, speed) in [(Clip::Walk, 0.0), (Clip::Jog, 0.2), (Clip::Sprint, 0.5)] {
                for i in 0..20 {
                    let mut pose = skeleton.looped(clip, i as f32 / 20.0);
                    trail(&skeleton, &mut pose, Vec2::X * speed);
                    let world = skeleton.world(&pose);
                    let at = |name| world[skeleton.joint(name)].w_axis.truncate();
                    let knee = at("ShinL").z.max(at("ShinR").z);
                    assert!(at("CoatB2").z > knee - 0.06, "{clip:?} {i}: 자락 {}이 무릎 {knee}을 뚫었다", at("CoatB2").z);
                }
            }
        }
    }

    /// 무릎을 꿇거나 버티거나 벽을 타도 외투가 바닥과 벽을 뚫지 않고, 짚은 주먹은 바닥에 닿는다.
    #[test]
    fn the_coat_stays_out_of_the_ground() {
        for (who, glb) in [ONE, TWO].into_iter().enumerate() {
            let skeleton = Skeleton::load(glb);
            let file = gltf::Gltf::from_slice(glb).unwrap();
            let mut skin = vec![];
            for part in file.meshes().flat_map(|m| m.primitives()) {
                let reader = part.reader(|_| file.blob.as_deref());
                let (joints, weights) = (reader.read_joints(0).unwrap().into_u16(), reader.read_weights(0).unwrap().into_f32());
                skin.extend(reader.read_positions().unwrap().map(Vec3::from).zip(joints.zip(weights)));
            }
            let of = |name: &str| skeleton.joints.iter().map(|j| j.name.starts_with(name)).collect::<Vec<_>>();
            let (coat, fist) = (of("Coat"), of("HandL"));
            let mut poses = vec![("Crash".to_owned(), skeleton.kneeling()), ("Slide".to_owned(), skeleton.clinging())];
            poses.extend((0..=6).map(|i| (format!("Skid {i}"), skeleton.still(Clip::Skid, i as f32))));
            poses.extend((0..=8).map(|i| (format!("Land {i}"), skeleton.still(Clip::Land, i as f32 * 2.0))));
            for (name, pose) in poses {
                for sway in [Vec2::ZERO, Vec2::new(0.4, 0.0), Vec2::new(-0.5, 0.3)] {
                    let mut pose = pose.clone();
                    if name != "Slide" {
                        skeleton.settle(&mut pose, 1.0);
                    }
                    trail(&skeleton, &mut pose, sway);
                    let bones = skeleton.matrices(&pose);
                    let lowest = |part: &[bool], axis: Vec3| {
                        skin.iter().filter(|(_, (j, w))| (0..4).map(|k| if part[j[k] as usize] { w[k] } else { 0.0 }).sum::<f32>() > 0.5)
                            .map(|(at, (j, w))| (0..4).map(|k| bones[j[k] as usize].transform_point3(*at) * w[k]).sum::<Vec3>().dot(axis)).fold(f32::MAX, f32::min)
                    };
                    let low = lowest(&coat, if name == "Slide" { Vec3::Z } else { Vec3::Y });
                    assert!(low > -0.6, "{who} {name} {sway}: 자락이 {low}까지 뚫고 들어갔다");
                    if name == "Crash" {
                        let fist = lowest(&fist, Vec3::Y);
                        assert!((-0.55..-0.42).contains(&fist), "{who}: 짚은 주먹이 {fist}에 있다");
                    }
                }
            }
        }
    }

    #[test]
    fn clips_fit_the_models() {
        for (glb, clips) in [(ONE, &CLIPS[..]), (TWO, &CLIPS), (CAT, &[Clip::Sprint, Clip::Air]), (BIRD, &[Clip::Glide])] {
            let skeleton = Skeleton::load(glb);
            // 곧게 선 자세에서 두 다리는 바닥에 닿고, 묶은 자세와는 회전만 다르다.
            let rest = Pose { hips: skeleton.joints[0].at, turns: skeleton.joints.iter().map(|j| j.turn).collect() };
            for (i, m) in skeleton.matrices(&rest).iter().enumerate() {
                assert!((*m * skeleton.bound(i)).abs_diff_eq(Mat4::IDENTITY, 1e-3), "{}", skeleton.joints[i].name);
            }
            for &clip in clips {
                assert!(!skeleton.motions[clip as usize].tracks.is_empty(), "{clip:?} 동작이 없다");
            }
            if clips.len() < CLIPS.len() {
                continue;
            }
            for clip in [Clip::Idle, Clip::Walk, Clip::Jog, Clip::Sprint, Clip::Land, Clip::Dance] {
                for i in 0..=20 {
                    let low = skeleton.low(&skeleton.looped(clip, i as f32 / 20.0));
                    assert!((-0.62..-0.2).contains(&low), "{clip:?} {i}: 발이 {low}에 있다");
                }
            }
        }
    }
}
