//! 소리. 음악과 효과음을 시작할 때 계산해 만들고, 따로 도는 스레드에서 섞어 내보낸다.

use std::array::from_fn;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel};
use std::sync::{Arc, OnceLock, LazyLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const RATE: f32 = 48_000.0;
/// 한 번에 내보내는 양. 10ms다.
const BLOCK: usize = 480;
/// 함께 울리는 효과음 수.
const VOICES: usize = 32;
/// 같은 효과음은 40ms 안에 다시 울리지 않는다.
const REPEAT: u64 = 1920;
/// 음악이 바뀌는 데 걸리는 시간(초).
const FADE: f32 = 0.8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Effect {
    Jump,
    DoubleJump,
    /// 거친 벽을 찬다.
    Kick,
    /// 매끈한 벽을 차려 했다.
    Slip,
    /// 아직 배우지 않은 능력.
    Locked,
    /// 적이 방울 속에서 잠든다.
    Lull,
    /// 공을 찬다.
    Boot,
    /// 공이 벽에 튕긴다. 터질 때가 가까울수록 높아진다.
    Bounce(usize),
    /// 공이 굴러가는 동안 되풀이한다.
    Rumble,
    /// 공이 곧 터진다.
    Wobble,
    Dash,
    /// 쏜 사람과 `WEAPONS`의 번호. 1P는 검, 2P는 지팡이다.
    Shoot(usize, usize),
    /// 쏜 것이 맞거나 다해 스러진다. 값은 쏜 사람이다.
    Spent(usize),
    Pop,
    Hit,
    Weak,
    Hurt,
    Heal,
    /// 잇달아 주울수록 높아진다.
    Coin(usize),
    Key,
    Buy,
    Save,
    LevelUp,
    Switch,
    Gate,
    Hook,
    /// 고리에 닿아 튀어 오른다.
    Unhook,
    /// 팽팽하던 줄이 끊긴다.
    Snap,
    Transform,
    /// 원소의 옷으로 갈아입는다. 원소를 벗으면 `None`이다.
    Element(Option<sim::rpg::Element>),
    /// 발이 땅에 닿는다. 세게 떨어질수록 크다.
    Land(usize),
    /// 내려찍는다.
    Slam,
    /// 어둠 속의 성문이 삐걱이며 열린다.
    Creak,
    /// 시작 화면에서 성으로 날아갈 때의 번개.
    Thunder,
    /// 말소리 한 음절. 1P, 2P, 모리, 원소 도둑, 보스, 공주, 달래, 한결 순서다.
    Talk(usize),
    Select,
    BossAppear,
    Fanfare,
    Faint,
    Portal,
    /// 원소 스킬을 쓴다.
    Cast(Spell),
    /// 스킬이 들을 자리가 아니다.
    Fizzle,
    /// 기름이나 쓰러지는 보스의 몸이 터진다.
    Blast,
    /// 대시로 얼음이 깨진다.
    Shatter,
    /// 원소의 봉인이 풀린다.
    Unseal(sim::rpg::Element),
    /// 문이 끝까지 가서 멎거나 상자가 떨어진다.
    Thud,
    /// 보스를 지키는 막에 튕겼다.
    Clang,
    /// 보스를 지키던 막이 깨졌다.
    Sunder,
    /// 보스가 땅에 떨어졌다.
    Quake,
    /// 작은 적이 흩어졌다.
    Slain,
    /// 물줄기를 뿜는 동안 되풀이한다.
    Spray,
    /// 스킬의 원소를 바꾼다.
    Pick(Option<sim::rpg::Element>),
    /// 상이 든 등롱이 떨어지는 휘파람.
    Whistle,
    /// 등롱을 친다. 칠수록 높아진다.
    Knock(usize),
    /// 층의 장치가 내는 소리. `works::LANES`의 차례와 그 층의 `sounds`의 차례다.
    Cue(usize, usize),
    /// 종이 하나도 울리지 않는 곳에서 나는 소리. `plain`의 그 차례의 것에서 종을 나무로 바꾼다.
    Dull(usize),
}

use Effect::*;
use sim::rpg::Element::*;
use sim::spell::Spell;

use crate::works::LANES;

const EFFECTS: [Effect; 113] = [
    Cast(Spell::Gust), Cast(Spell::Whirl), Cast(Spell::Pillar), Cast(Spell::Vine), Cast(Spell::Jet), Cast(Spell::Frost), Cast(Spell::Oil), Cast(Spell::Ember),
    Fizzle, Blast, Shatter, Clang, Sunder, Quake, Slain, Unseal(Wind), Unseal(Water), Unseal(Fire), Thud, Spray, Pick(None), Pick(Some(Wind)), Pick(Some(Water)), Pick(Some(Earth)), Pick(Some(Fire)),
    Jump, DoubleJump, Kick, Slip, Locked, Lull, Boot, Rumble, Wobble, Dash, Pop, Hit,
    Shoot(0, 0), Shoot(0, 1), Shoot(0, 2), Shoot(0, 3), Shoot(0, 4), Shoot(0, 5), Shoot(0, 6), Shoot(0, 7),
    Shoot(1, 0), Shoot(1, 1), Shoot(1, 2), Shoot(1, 3), Shoot(1, 4), Shoot(1, 5), Shoot(1, 6), Shoot(1, 7), Spent(0), Spent(1),
    Weak, Hurt, Heal, Coin(0), Coin(1), Coin(2), Coin(3), Coin(4), Key, Buy, Save, LevelUp, Switch, Gate, Hook, Unhook, Snap, Transform, Land(0), Land(1), Land(2), Slam, Bounce(0), Bounce(1), Bounce(2), Creak, Thunder, Talk(0), Talk(1), Talk(2),
    Talk(3), Talk(4), Talk(5), Talk(6), Talk(7), Talk(8), Talk(9), Talk(10), Select, BossAppear, Fanfare, Faint, Portal, Element(None), Element(Some(Earth)),
    Element(Some(Wind)), Element(Some(Fire)), Element(Some(Water)), Whistle,
    Knock(0), Knock(1), Knock(2), Knock(3), Knock(4), Knock(5), Knock(6), Knock(7), Knock(8),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Track {
    Title,
    Hub,
    Garden,
    Clock,
    Crystal,
    Heart,
    Boss,
    Finale,
    Ending,
}

// ---- 악기 ----

enum Shape {
    Sine,
    Triangle,
    /// 값은 한 주기에서 켜져 있는 비율.
    Pulse(f32),
    Saw,
    /// 주파수마다 새 값을 고르는 잡음.
    Noise,
}

pub struct Voice {
    shape: Shape,
    /// 겹쳐 울리는 소리의 주파수 비율과 크기.
    partials: &'static [(f32, f32)],
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    vibrato: f32,
    /// 이보다 높은 소리를 줄인다(Hz).
    tone: f32,
    /// 울림이 잦아들면서 높은 소리부터 닫힌다. 뜯는 줄과 금관이 그렇다.
    closing: bool,
    /// 목과 통이 울려 주는 주파수(Hz)와 크기. 비어 있으면 파형 그대로 낸다.
    formants: &'static [(f32, f32)],
    /// -1은 왼쪽, 1은 오른쪽.
    pan: f32,
    /// 겹친 소리를 좌우로 벌리는 정도. 첫 배음은 가운데에 둔다.
    spread: f32,
}

const ONE: &[(f32, f32)] = &[(1.0, 1.0)];
/// 다른 악기의 바탕.
const SINE: Voice = Voice { shape: Shape::Sine, partials: ONE, attack: 0.004, decay: 0.3, sustain: 0.5, release: 0.05, vibrato: 0.0, tone: 9000.0, closing: false, formants: &[], pan: 0.0, spread: 0.0 };
/// 나무 피리. 숨소리 없이 어둡게.
pub const FLUTE: Voice = Voice { partials: &[(1.0, 0.85), (2.0, 0.16), (3.0, 0.07)], attack: 0.05, sustain: 0.8, release: 0.16, vibrato: 0.005, tone: 4000.0, pan: 0.05, ..SINE };
pub const VIOLIN: Voice = Voice { shape: Shape::Saw, partials: &[(1.0, 0.75), (1.004, 0.2), (0.9965, 0.2)], attack: 0.045, decay: 0.4, sustain: 0.8, release: 0.16, vibrato: 0.005, tone: 2600.0, pan: 0.12, spread: 0.25, ..SINE };
pub const CELLO: Voice = Voice { shape: Shape::Saw, partials: &[(1.0, 0.75), (1.003, 0.2), (0.9975, 0.2)], attack: 0.08, decay: 0.5, sustain: 0.85, release: 0.25, vibrato: 0.004, tone: 1300.0, pan: -0.15, spread: 0.2, ..SINE };
/// 여럿이 켜는 낮은 현.
pub const STRINGS: Voice = Voice { shape: Shape::Saw, partials: &[(0.994, 0.3), (1.005, 0.3), (0.5, 0.25), (1.002, 0.3)], attack: 0.14, decay: 0.6, sustain: 0.8, release: 0.4, vibrato: 0.002, tone: 1100.0, spread: 0.7, ..SINE };
/// "아" 하고 부르는 합창. 겹친 소리의 크기가 같으면 서로 지워 음이 울컥거리므로 하나를 앞세운다.
pub const CHOIR: Voice = Voice { shape: Shape::Saw, partials: &[(1.0, 0.9), (1.006, 0.3), (0.993, 0.3)], attack: 0.16, decay: 0.8, sustain: 0.9, release: 0.45, vibrato: 0.006, tone: 5000.0, formants: &[(620.0, 1.0), (1050.0, 0.55), (2600.0, 0.16)], spread: 0.8, ..SINE };
pub const BRASS: Voice = Voice { shape: Shape::Saw, partials: &[(1.0, 0.8), (1.004, 0.2)], attack: 0.04, decay: 0.5, sustain: 0.7, release: 0.16, vibrato: 0.002, tone: 1900.0, closing: true, pan: -0.1, ..SINE };
pub const ORGAN: Voice = Voice { partials: &[(0.5, 0.3), (1.0, 0.5), (2.0, 0.28), (3.0, 0.14), (4.0, 0.1), (6.0, 0.05)], attack: 0.03, decay: 1.0, sustain: 0.95, release: 0.18, tone: 5000.0, spread: 0.4, ..SINE };
pub const HARPSICHORD: Voice = Voice { shape: Shape::Pulse(0.12), attack: 0.002, decay: 0.32, sustain: 0.0, release: 0.12, tone: 5200.0, closing: true, pan: -0.35, ..SINE };
pub const HARP: Voice = Voice { shape: Shape::Triangle, partials: &[(1.0, 0.8), (2.0, 0.2)], attack: 0.003, decay: 0.45, sustain: 0.0, release: 0.4, tone: 3200.0, pan: 0.35, ..SINE };
pub const BELL: Voice = Voice { partials: &[(0.5, 0.45), (1.0, 0.5), (2.76, 0.18), (5.4, 0.05)], attack: 0.002, decay: 0.6, sustain: 0.0, release: 0.8, tone: 9000.0, pan: 0.3, ..SINE };
/// 종탑의 큰 종. 단3도 배음이 음산하다.
pub const TOLL: Voice = Voice { partials: &[(0.5, 0.5), (1.0, 0.5), (1.19, 0.4), (1.5, 0.22), (2.0, 0.3), (2.66, 0.14), (4.1, 0.07)], attack: 0.003, decay: 1.3, sustain: 0.0, release: 1.8, tone: 5000.0, pan: -0.2, spread: 0.3, ..SINE };
pub const BASS: Voice = Voice { shape: Shape::Saw, partials: &[(1.0, 0.7), (1.004, 0.5)], attack: 0.012, sustain: 0.6, release: 0.09, tone: 900.0, ..SINE };
/// 두드리는 소리와 효과음의 바탕.
pub const DRUM: Voice = Voice { attack: 0.002, decay: 0.09, sustain: 0.0, ..SINE };
pub const TAIKO: Voice = Voice { partials: &[(1.0, 0.6), (1.6, 0.4), (2.3, 0.3), (3.6, 0.2)], attack: 0.002, decay: 0.28, sustain: 0.0, release: 0.4, ..SINE };
pub const WOOD: Voice = Voice { partials: &[(1.0, 0.7), (2.6, 0.3)], decay: 0.025, pan: 0.3, ..DRUM };
/// 모루와 쇠붙이.
pub const IRON: Voice = Voice { partials: &[(1.0, 0.5), (1.47, 0.4), (2.09, 0.35), (2.56, 0.25), (3.39, 0.2)], attack: 0.001, decay: 0.14, sustain: 0.0, release: 0.3, tone: 7000.0, pan: 0.3, spread: 0.3, ..SINE };
pub const HISS: Voice = Voice { shape: Shape::Noise, attack: 0.002, decay: 0.06, sustain: 0.0, release: 0.04, tone: 7000.0, pan: 0.15, ..SINE };
pub const WIND: Voice = Voice { shape: Shape::Noise, attack: 0.06, decay: 0.4, release: 0.18, tone: 3500.0, ..SINE };
/// 쏟아지는 물. 서서히 커졌다 잦아들어, 같은 것을 반씩 겹쳐 틀면 끊기지 않고 이어진다.
pub const TORRENT: Voice = Voice { shape: Shape::Noise, partials: &[(1.0, 0.7), (0.37, 0.8), (2.3, 0.35)], attack: 1.2, decay: 9.0, sustain: 1.0, release: 1.2, tone: 4200.0, spread: 0.7, ..SINE };
/// 틈새로 우는 바람과 숨.
pub const MOAN: Voice = Voice { shape: Shape::Noise, partials: &[(1.0, 0.6), (0.7, 0.6)], attack: 0.12, decay: 0.8, sustain: 0.7, release: 0.35, tone: 5000.0, formants: &[(420.0, 1.0), (880.0, 0.6)], spread: 0.6, ..SINE };
/// 지팡이의 수정. 연달아 쏘아도 뭉치지 않게 종보다 빨리 잦아든다.
const CHIME: Voice = Voice { decay: 0.14, release: 0.14, tone: 5000.0, ..BELL };
pub const BLOOP: Voice = Voice { partials: &[(1.0, 0.85), (2.0, 0.15)], release: 0.04, tone: 5000.0, ..SINE };
/// 말소리. 음절이 0.1초마다 이어지므로 짧게 끊는다.
const SPEAK: Voice = Voice { attack: 0.012, release: 0.05, ..CELLO };
const HUSH: Voice = Voice { attack: 0.012, release: 0.05, ..MOAN };
const PRINCESS: Voice = Voice { attack: 0.012, release: 0.05, ..CHOIR };
/// 짐승과 괴물의 목.
pub const GROWL: Voice = Voice { shape: Shape::Saw, partials: &[(1.0, 0.6), (1.06, 0.4), (0.5, 0.5)], attack: 0.01, sustain: 0.6, release: 0.08, vibrato: 0.03, tone: 1400.0, formants: &[(340.0, 1.0), (900.0, 0.5)], spread: 0.2, ..SINE };

/// 한 음. 시각과 길이는 초, 높이는 `from`에서 `to`까지 미끄러진다(Hz).
#[derive(Clone, Copy)]
pub struct Note {
    voice: &'static Voice,
    at: f32,
    len: f32,
    from: f32,
    to: f32,
    gain: f32,
}

impl Note {
    /// 층마다의 `sounds`에 적는 음표: 악기, 시각과 길이(초), 처음과 끝의 높이(Hz), 크기.
    #[allow(dead_code, reason = "층마다의 장치가 쓴다")]
    pub const fn new(voice: &'static Voice, at: f32, len: f32, from: f32, to: f32, gain: f32) -> Self {
        Self { voice, at, len, from, to, gain }
    }
}

/// 끝을 넘은 소리는 앞으로 돌아 이어지므로 되풀이할 때 끊기지 않는다.
fn strike(out: &mut [[f32; 2]], note: &Note) {
    let v = note.voice;
    let start = (note.at * RATE) as usize;
    let hold = note.len * RATE;
    let total = hold + v.release * RATE;
    let slide = (note.to / note.from).powf(1.0 / hold);
    let smooth = 1.0 - (-TAU * v.tone / RATE).exp();
    let mut seed = start as u32 | 1;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    for (j, &(ratio, amount)) in v.partials.iter().enumerate() {
        let pan = (v.pan + v.spread * [0.0, 1.0, -1.0][if j == 0 { 0 } else { 1 + j % 2 }]).clamp(-1.0, 1.0);
        let sides = [((1.0 - pan) / 2.0).sqrt(), ((1.0 + pan) / 2.0).sqrt()];
        // 높은 배음이 먼저 사라져야 종과 줄이 자연스럽다.
        let fall = (-ratio.max(1.0) / (v.decay * RATE)).exp();
        let (mut freq, mut phase, mut level, mut low) = (note.from * ratio, 0.0, 1.0, [0.0; 2]);
        let mut throat = [[0.0; 2]; 3];
        let mut grain = [0.0, random()];
        for i in 0..total as usize {
            let t = i as f32;
            let sway = if v.vibrato > 0.0 { 1.0 + v.vibrato * (TAU * 5.5 * t / RATE).sin() } else { 1.0 };
            let step = freq * sway / RATE;
            let wave = match v.shape {
                Shape::Sine => (TAU * phase).sin(),
                Shape::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
                Shape::Saw => 2.0 * phase - 1.0 - corner(phase, step),
                Shape::Pulse(duty) => {
                    let level = if phase < duty { 1.0 } else { -1.0 };
                    level + corner(phase, step) - corner((phase - duty).rem_euclid(1.0), step) + 1.0 - 2.0 * duty
                }
                Shape::Noise => grain[0] + (grain[1] - grain[0]) * phase,
            };
            phase += step;
            if phase >= 1.0 {
                phase = phase.fract();
                grain = [grain[1], random()];
            }
            if t < hold {
                freq *= slide;
            }
            level *= fall;
            let open = if v.closing { smooth * (0.2 + 0.8 * (v.sustain + (1.0 - v.sustain) * level)) } else { smooth };
            low[0] += (wave - low[0]) * open;
            low[1] += (low[0] - low[1]) * open;
            let voiced = if v.formants.is_empty() { low[1] } else { resonate(&mut throat, v.formants, low[1]) };
            let gate = (t / (v.attack * RATE)).min(1.0) * ((total - t) / (v.release * RATE)).min(1.0);
            let sample = voiced * gate * (v.sustain + (1.0 - v.sustain) * level) * amount * note.gain;
            let slot = (start + i) % out.len();
            for (side, share) in out[slot].iter_mut().zip(sides) {
                *side += sample * share;
            }
        }
    }
}

/// 목이나 통의 울림. 정해진 주파수 둘레만 남긴다.
fn resonate(state: &mut [[f32; 2]; 3], formants: &[(f32, f32)], x: f32) -> f32 {
    const WIDTH: f32 = 0.22;
    state.iter_mut().zip(formants).map(|([low, band], &(hz, gain))| {
        let f = TAU * hz / RATE;
        *low += f * *band;
        *band += f * (x - *low - WIDTH * *band);
        *band * WIDTH * 2.5 * gain
    }).sum()
}

/// 돌로 지은 큰 방의 울림. 서로 섞이는 여덟 갈래 메아리이고, 돌수록 높은 소리부터 잦아든다.
/// `laps`가 2면 끝에서 넘친 울림이 첫머리로 이어진다. 한 바퀴를 더 돌려 둘째 바퀴를 쓴다.
fn hall(out: &mut [[f32; 2]], (amount, seconds): (f32, f32), laps: usize) {
    const LENGTHS: [usize; 8] = [1433, 1777, 2203, 2731, 3251, 3761, 4217, 4783];
    // 첫 메아리들이 따로따로 들리지 않게 먼저 잘게 흩는다.
    let mut scatter = [[142, 107, 379, 277], [151, 113, 397, 263]].map(|side| side.map(|n| vec![0.0f32; n]));
    let mut lines = LENGTHS.map(|n| vec![0.0f32; n]);
    let keep = LENGTHS.map(|n| 0.001f32.powf(n as f32 / (seconds * RATE)));
    let (mut damp, mut rumble) = ([0.0f32; 8], [0.0f32; 2]);
    let dry = out.to_vec();
    for t in 0..dry.len() * laps {
        let i = t % dry.len();
        // 낮은 소리까지 울리면 뭉개진다.
        let enter: [f32; 2] = from_fn(|side| {
            rumble[side] += (dry[i][side] - rumble[side]) * 0.025;
            scatter[side].iter_mut().fold(dry[i][side] - rumble[side], |x, line| {
                let n = line.len();
                let held = &mut line[t % n];
                let y = *held - 0.6 * x;
                *held = x + 0.6 * y;
                y
            })
        });
        for (j, line) in lines.iter().enumerate() {
            damp[j] += (line[t % line.len()] - damp[j]) * 0.42;
        }
        let shared = damp.iter().sum::<f32>() / 4.0;
        for (j, line) in lines.iter_mut().enumerate() {
            let n = line.len();
            line[t % n] = enter[j % 2] * 0.35 + (damp[j] - shared) * keep[j];
        }
        out[i] = from_fn(|side| dry[i][side] + amount * (0..4).map(|k| damp[2 * k + side] * [1.0, -1.0, 1.0, -1.0][k]).sum::<f32>());
    }
}

/// 각진 파형의 모서리를 다듬어 높은 음이 지글거리지 않게 한다.
fn corner(phase: f32, step: f32) -> f32 {
    if phase < step {
        let t = phase / step;
        2.0 * t - t * t - 1.0
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        t * t + 2.0 * t + 1.0
    } else {
        0.0
    }
}

/// 1을 넘지 않게 부드럽게 누른다.
fn limit(x: f32) -> f32 {
    let over = x.abs() - 0.7;
    if over <= 0.0 { x } else { (0.7 + 0.3 * (over / 0.3).tanh()).copysign(x) }
}

/// 넘치는 동안 전체를 함께 줄인다. 파형만 누르면 효과음이 겹칠 때마다 음악이 찌그러진다.
/// 2ms 만에 줄이고 0.2초에 걸쳐 되돌린다. 그 사이에 넘친 끝은 `limit`이 누른다.
fn duck(gain: &mut f32, frame: [f32; 2]) -> [f32; 2] {
    let goal = (0.7 / frame[0].abs().max(frame[1].abs())).min(1.0);
    let time = if goal < *gain { 0.002 } else { 0.2 };
    *gain += (goal - *gain) / (time * RATE);
    frame.map(|x| limit(x * *gain))
}

// ---- 악보 ----

/// `c#5`, `bb4` 같은 이름을 음 번호로 바꾼다.
fn key(name: &str) -> i32 {
    let (letter, rest) = name.split_at(1);
    let base = [9, 11, 0, 2, 4, 5, 7][(letter.as_bytes()[0] - b'a') as usize];
    let shift = rest.matches('#').count() as i32 - rest.matches('b').count() as i32;
    let octave: i32 = rest.trim_start_matches(['#', 'b']).parse().expect("음 이름은 c5처럼 적는다");
    base + shift + 12 * (octave + 1)
}

fn hertz(key: i32) -> f32 {
    440.0 * ((key - 69) as f32 / 12.0).exp2()
}

/// 가락을 (시작 칸, 길이, 음)으로 읽는다. `-`는 앞 음을 늘이고 `.`은 쉰다. 쉼표는 한 칸을 나눈다.
fn read(line: &str) -> Vec<(f32, f32, i32)> {
    let mut notes: Vec<(f32, f32, i32)> = vec![];
    for (i, cell) in line.split_whitespace().filter(|c| *c != "|").enumerate() {
        let share = 1.0 / cell.split(',').count() as f32;
        for (j, name) in cell.split(',').enumerate() {
            match name {
                "." => {}
                "-" => notes.last_mut().expect("늘일 음이 앞에 있다").1 += share,
                _ => notes.push((i as f32 + j as f32 * share, share, key(name))),
            }
        }
    }
    notes
}

/// `F#m`, `G7` 같은 화음의 근음과 구성음. 구성음은 가까운 자리에 모아 화음이 부드럽게 이어진다.
fn chord(name: &str) -> (i32, Vec<i32>) {
    let split = 1 + name[1..].starts_with(['#', 'b']) as usize;
    let root = key(&format!("{}{}2", name[..1].to_lowercase(), &name[1..split]));
    let steps: &[i32] = match &name[split..] {
        "" => &[0, 4, 7],
        "m" => &[0, 3, 7],
        "7" => &[0, 4, 7, 10],
        "dim" => &[0, 3, 6],
        other => panic!("모르는 화음: {other}"),
    };
    let mut tones: Vec<_> = steps.iter().map(|s| 55 + (root + s - 55).rem_euclid(12)).collect();
    tones.sort();
    (root, tones)
}

/// 여덟 마디 안팎의 한 대목.
#[derive(Clone, Copy)]
struct Phrase {
    /// 마디는 `|`로 나누고, 한 마디에 여럿이면 똑같이 나눈다.
    chords: &'static str,
    lead: &'static str,
    counter: &'static str,
    drums: bool,
}

struct Beat {
    voice: &'static Voice,
    from: f32,
    to: f32,
    gain: f32,
    pattern: &'static str,
}

struct Song {
    /// 한 칸은 8분음표다.
    tempo: f32,
    bar: usize,
    phrases: [Phrase; 3],
    lead: (&'static Voice, f32),
    counter: (&'static Voice, f32),
    /// 화음을 나누어 치는 모양. 숫자는 아래에서 몇 번째 구성음인지, `x`는 모두 함께다.
    comps: &'static [(&'static Voice, f32, &'static str)],
    /// 숫자는 근음, 5도, 옥타브다.
    bass: (f32, &'static str),
    beats: &'static [Beat],
    /// 방이 울리는 크기와 잦아드는 시간(초).
    hall: (f32, f32),
}

const fn beat(voice: &'static Voice, hz: f32, gain: f32, pattern: &'static str) -> Beat {
    Beat { voice, from: hz * 1.25, to: hz, gain, pattern }
}

const fn taiko(gain: f32, pattern: &'static str) -> Beat {
    beat(&TAIKO, 72.0, gain, pattern)
}

const fn snare(gain: f32, pattern: &'static str) -> Beat {
    beat(&HISS, 4200.0, gain, pattern)
}

/// 멀리서 우는 종. 음이 미끄러지지 않는다.
const fn toll(hz: f32, gain: f32, pattern: &'static str) -> Beat {
    Beat { voice: &TOLL, from: hz, to: hz, gain, pattern }
}

/// 으뜸음에서 5도를 뛰고 단6도에 닿았다 내려오는 첫 마디가 이 성의 주제다. 끝판에 다시 나오고, 끝 장면에서만 장조가 된다.
static SONGS: [Song; 9] = [
    // 시작 화면: 폭풍 치는 밤, 종이 우는 성을 멀리서 바라본다.
    Song {
        tempo: 84.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "Dm | Bb | Gm | A | Dm | F | Gm A | Dm",
                lead: "d4 a4 g4 a4 bb4 - f4 - | d4 - - e4 f4 - d4 - | g4 bb4 a4 bb4 d5 - g4 - | e4 - - - c#4 - e4 - |
                       d4 a4 g4 a4 d5 - a4 - | c5 - bb4 a4 f4 - - . | bb4 - d5 bb4 a4 - g4 e4 | d4 - - - - - . .",
                counter: "",
                drums: false,
            };
            let b = Phrase {
                chords: "Bb | F | Gm | Dm | Eb | Gm | A | A",
                lead: "d5 - - c5 bb4 - f4 - | c5 - - bb4 a4 - f4 - | bb4 - d5 - g5 - f5 d5 | f5 - e5 d5 a4 - - . |
                       g5 - - f5 eb5 - bb4 - | d5 - - c5 bb4 - g4 - | a4 - c#5 - e5 - g5 - | a5 - - - - - . .",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                counter: "a4 - - - f4 - - - | f4 - - - bb4 - - - | d5 - - - bb4 - - - | c#5 - - - a4 - - - |
                          f5 - - - d5 - - - | a4 - - - c5 - - - | d5 - - - c#5 - - - | a4 - - - - - - -",
                drums: true,
                ..a
            };
            [a, b, last]
        },
        lead: (&CELLO, 0.5),
        counter: (&CHOIR, 0.17),
        comps: &[(&HARP, 0.2, "1.2.3.2."), (&STRINGS, 0.2, "x-------")],
        bass: (0.32, "1---5---"),
        beats: &[taiko(0.8, "x.....x."), toll(146.8, 0.5, "x...............x...............................................")],
        hall: (0.5, 3.6),
    },
    // 성의 안뜰: 횃불 아래서 숨을 고르는 느린 춤곡.
    Song {
        tempo: 92.0,
        bar: 6,
        phrases: {
            let a = Phrase {
                chords: "Am | G | F | E | Am | Dm | E | Am",
                lead: "a4 - b4 c5 - e5 | d5 - b4 g4 - . | a4 - c5 f5 - e5 | e5 - d5 b4 - g#4 |
                       a4 - b4 c5 - e5 | f5 - e5 d5 - a4 | b4 - g#4 e4 - b4 | a4 - - - - .",
                counter: "",
                drums: false,
            };
            let b = Phrase {
                chords: "F | C | Dm | Am | F | C | Dm | E",
                lead: "c5 - f5 a5 - g5 | g5 - e5 c5 - . | f5 - e5 d5 - f5 | e5 - - c5 - a4 |
                       a4 - c5 f5 - a5 | g5 - f5 e5 - c5 | d5 - f5 a5 - f5 | e5 - - g#5 - .",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                counter: "e4 - - c4 - - | d4 - - b3 - - | c4 - - a3 - - | b3 - - e4 - - |
                          c4 - - e4 - - | d4 - - f4 - - | e4 - - g#3 - - | a3 - - - - -",
                drums: true,
                ..a
            };
            [a, b, last]
        },
        lead: (&FLUTE, 0.42),
        counter: (&CELLO, 0.4),
        comps: &[(&HARP, 0.26, "1.23.2"), (&STRINGS, 0.16, "x-----")],
        bass: (0.26, "1-----"),
        beats: &[taiko(0.45, "x..x.x")],
        hall: (0.4, 2.6),
    },
    // 바람의 정원: 저주받은 정원을 바람에 쫓기며 달린다.
    Song {
        tempo: 132.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "Em | C | D | B | Em | G | Am | B",
                lead: "e5 - b4 e5 g5 - f#5 e5 | g5 - e5 - c5 - . c5 | d5 f#5 . d5 a5 - f#5 - | f#5 - d#5 - b4 - - . |
                       e5 - b4 e5 g5 - b5 - | b5 a5 g5 - d5 - g5 - | c6 - b5 a5 e5 - a5 - | f#5 - - - d#5 - b4 -",
                counter: "",
                drums: true,
            };
            let b = Phrase {
                chords: "Am | Em | F | C | Dm | Am | F | B",
                lead: "a5 - - g5 e5 - c5 - | b5 - - a5 g5 - e5 - | a5 - g5 f5 c5 - f5 - | g5 - e5 - c5 - - . |
                       f5 - a5 - d6 - c6 a5 | c6 - a5 e5 c5 - e5 - | f5 - a5 - c6 - a5 f5 | f#5 - d#5 - b5 - - .",
                counter: "c5 - - - e4 - - - | g4 - - - b4 - - - | f4 - - - a4 - - - | e4 - - - g4 - - - |
                          d4 - - - f4 - - - | e4 - - - a4 - - - | c5 - - - f4 - - - | d#4 - - - f#4 - - -",
                drums: true,
            };
            let last = Phrase {
                chords: "Em | C | D | B | Em | G | Am B | Em",
                lead: "e5 - b4 e5 g5 - f#5 e5 | g5 - e5 - c5 - . c5 | d5 f#5 . d5 a5 - f#5 - | f#5 - d#5 - b4 - - . |
                       e5 - b4 e5 g5 - b5 - | b5 a5 g5 - d5 - g5 - | c6 - b5 a5 f#5 - d#5 - | e5 - - - - - . .",
                counter: "g4 - - - b4 - - - | e4 - - - g4 - - - | f#4 - - - a4 - - - | d#4 - - - f#4 - - - |
                          g4 - - - e4 - - - | d4 - - - b4 - - - | a4 - - - b4 - - - | g4 - - - - - - -",
                drums: true,
            };
            [a, b, last]
        },
        lead: (&VIOLIN, 0.42),
        counter: (&CHOIR, 0.22),
        comps: &[(&HARPSICHORD, 0.17, "1232123212321234"), (&STRINGS, 0.07, "x-------")],
        bass: (0.36, "1.1.5.1."),
        beats: &[taiko(0.6, "x..x..x."), snare(0.13, "....x.......x.xx")],
        hall: (0.32, 2.2),
    },
    // 태엽 탑: 멈추지 않는 톱니와 모루 소리.
    Song {
        tempo: 120.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "Cm | Cm | Ab | G | Cm | Fm | Db | G",
                lead: "c5 . g5 . eb5 . g5 . | f#5 . g5 . eb5 . c5 . | c5 . eb5 . ab5 . g5 eb5 | d5 . b4 . g4 - . . |
                       c5 . g5 . eb5 . c6 . | ab5 . f5 . c5 . f5 . | db5 . f5 . ab5 - f5 . | g5 . d5 . b4 - . .",
                counter: "",
                drums: true,
            };
            let b = Phrase {
                chords: "Ab | Eb | Fm | Cm | Db | Ab | G | G",
                lead: "eb5 - c5 . ab4 . eb5 . | g5 - eb5 . bb4 . g5 . | ab5 - f5 . c5 . ab5 . | g5 - - - eb5 - . . |
                       f5 - db5 . ab5 . f5 . | eb5 - c5 . ab5 . eb5 . | d5 f5 b5 . d5 f5 b5 . | g5 - f5 - d5 - b4 .",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                counter: "eb4 - - - g4 - - - | c4 - - - eb4 - - - | ab4 - - - c5 - - - | b4 - - - d5 - - - |
                          g4 - - - eb4 - - - | f4 - - - ab4 - - - | f4 - - - ab4 - - - | g4 - - - b4 - - -",
                ..a
            };
            [a, b, last]
        },
        lead: (&HARPSICHORD, 0.6),
        counter: (&CHOIR, 0.32),
        comps: &[(&ORGAN, 0.05, "x-------"), (&HARP, 0.18, "1.3.2.3.")],
        bass: (0.36, "1...5..."),
        beats: &[
            beat(&WOOD, 1500.0, 0.14, "x...x..."),
            beat(&WOOD, 1050.0, 0.14, "..x...x."),
            taiko(0.55, "x..x...."),
            beat(&IRON, 620.0, 0.13, "....x......x...."),
            toll(130.8, 0.13, "x..............................."),
        ],
        hall: (0.34, 2.4),
    },
    // 수정 온실: 얼어붙은 왈츠. 유리 종 뒤에서 누가 노래한다.
    Song {
        tempo: 104.0,
        bar: 6,
        phrases: {
            let a = Phrase {
                chords: "C#m | A | F#m | G# | C#m | E | D | G#",
                lead: "c#5 - e5 - g#5 - | a5 - - - e5 - | a5 - f#5 - c#5 - | d#5 - - - - . |
                       c#5 - e5 - c#6 - | b5 - g#5 - e5 - | a5 - f#5 - d5 - | d#5 - g#5 - c5 -",
                counter: "",
                drums: false,
            };
            let b = Phrase {
                chords: "A | E | F#m | C#m | A | E | D | G#",
                lead: "c#5 e5 a5 - - e5 | b4 e5 g#5 - - e5 | a4 c#5 f#5 - - a5 | g#5 - - - e5 - |
                       c#5 e5 a5 - c#6 - | b5 - g#5 - e5 - | d5 f#5 a5 - f#5 - | g#5 - - - - -",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                chords: "C#m | A | F#m | G# | C#m | A | G# | C#m",
                lead: "c#5 - e5 - g#5 - | a5 - - - e5 - | a5 - f#5 - c#5 - | d#5 - - - - . |
                       c#5 - e5 - c#6 - | a5 - e5 - c#5 - | d#5 - c5 - g#4 - | c#5 - - - . .",
                counter: "g#4 - - - e4 - | c#5 - - - a4 - | a4 - - - f#4 - | g#4 - - - c5 - |
                          e5 - - - g#4 - | a4 - - - e4 - | g#4 - - - d#4 - | e4 - - - - -",
                drums: true,
            };
            [a, b, last]
        },
        lead: (&BELL, 0.5),
        counter: (&CHOIR, 0.26),
        comps: &[(&STRINGS, 0.2, "x-----"), (&HARP, 0.15, ".32323")],
        bass: (0.26, "1-----"),
        beats: &[beat(&IRON, 1900.0, 0.03, "..x.x."), taiko(0.3, "x.....")],
        hall: (0.6, 4.2),
    },
    // 성의 심장: 오르간과 합창이 끌고 가는 장송 행진.
    Song {
        tempo: 96.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "Fm | Db | Bbm | C | Fm | Ab | Gb | C",
                lead: "c4 - f4 - g4 - ab4 - | f4 - - - - - ab4 bb4 | db5 - - c5 bb4 - f4 - | e4 - - - g4 - - . |
                       c5 - - bb4 ab4 - f4 - | eb5 - - db5 c5 - ab4 - | bb4 - db5 - gb5 - db5 - | c5 - - - e5 - g4 -",
                counter: "",
                drums: true,
            };
            let b = Phrase {
                chords: "Db | Eb | Ab | Fm | Bbm | Eb | C | C",
                lead: "f4 - ab4 - db5 - - c5 | bb4 - - ab4 g4 - eb4 - | c5 - - - eb5 - c5 - | ab4 - - - f4 - c4 - |
                       db4 - f4 - bb4 - - ab4 | g4 - bb4 - eb5 - db5 - | c5 - - - bb4 - g4 - | e4 - - - - - . .",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                counter: "ab4 - - - c5 - - - | ab4 - - - f4 - - - | f4 - - - db5 - - - | g4 - - - c5 - - - |
                          ab4 - - - c5 - - - | c5 - - - eb5 - - - | db5 - - - bb4 - - - | g4 - - - c5 - - -",
                ..a
            };
            [a, b, last]
        },
        lead: (&BRASS, 0.55),
        counter: (&CHOIR, 0.17),
        comps: &[(&ORGAN, 0.11, "x-------"), (&STRINGS, 0.18, "x-------")],
        bass: (0.4, "1..11.5."),
        beats: &[taiko(0.7, "x.....xx"), snare(0.09, "....x..x"), toll(87.3, 0.8, "x...............................")],
        hall: (0.48, 3.4),
    },
    // 보스: 이빨을 드러낸 추격. 반음 위 화음이 목을 죈다.
    Song {
        tempo: 160.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "Dm | Dm | Eb | Eb | Dm | Bb | Gm | A",
                lead: "d5 . d5 f5 . e5 d5 . | a4 . d5 . g#4 . a4 . | eb5 . g5 . bb5 . g5 eb5 | g5 . f5 eb5 bb4 - - . |
                       d5 . d5 f5 . a5 f5 . | f5 . d5 . bb4 - - . | bb4 . g4 bb4 d5 . bb4 d5 | c#5 - e5 - a5 - g5 e5",
                counter: "",
                drums: true,
            };
            let b = Phrase {
                chords: "Bb | C | Dm | Dm | Bb | C | A | A",
                lead: "f5 - - - d5 - bb4 - | g5 - - - e5 - c5 - | a5 - - g5 f5 - d5 - | f5 - e5 - d5 - - . |
                       bb5 - - - f5 - d5 - | c6 - - - g5 - e5 - | a5 - c#6 - e5 - g5 - | a5 . a5 . a5 a5 a5 .",
                counter: "d4 - - - f4 - - - | e4 - - - g4 - - - | f4 - - - a4 - - - | d4 - - - a4 - - - |
                          f4 - - - bb4 - - - | g4 - - - c5 - - - | e4 - - - a4 - - - | c#5 - - - - - . .",
                drums: true,
            };
            let last = Phrase {
                counter: "a4 - - - f4 - - - | f4 - - - d4 - - - | g4 - - - bb4 - - - | bb4 - - - eb4 - - - |
                          f4 - - - a4 - - - | d4 - - - f4 - - - | d4 - - - g4 - - - | e4 - - - c#5 - - -",
                ..a
            };
            [a, b, last]
        },
        lead: (&VIOLIN, 0.42),
        counter: (&CHOIR, 0.21),
        comps: &[(&BRASS, 0.13, "x..x..x."), (&CELLO, 0.12, "12121312")],
        bass: (0.3, "11811181"),
        beats: &[taiko(0.6, "x..x..x.x..x.xxx"), snare(0.15, "....x.......x.xx"), beat(&IRON, 480.0, 0.13, "x...............")],
        hall: (0.28, 2.0),
    },
    // 마지막 결전: 시작 화면의 주제가 합창과 오르간을 이끌고 돌아온다.
    Song {
        tempo: 144.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "Dm | Bb | Gm | A | Dm | F | Gm | A",
                lead: "d5 a5 g5 a5 bb5 - f5 - | d5 - - e5 f5 - d5 - | g5 bb5 a5 bb5 d6 - g5 - | e5 - - - c#5 - e5 - |
                       d5 a5 g5 a5 d6 - a5 - | c6 - bb5 a5 f5 - - . | bb5 - g5 bb5 d6 - bb5 - | a5 - - - c#6 - e5 -",
                counter: "",
                drums: true,
            };
            let b = Phrase {
                chords: "Bb | C | Am | Dm | Gm | Eb | A | A",
                lead: "bb5 - - a5 f5 - d5 - | c6 - - bb5 g5 - e5 - | a5 - e5 a5 c6 - a5 - | a5 - - - f5 - d5 - |
                       bb5 - - a5 g5 - d5 - | g5 - bb5 - eb6 - bb5 - | a5 - - - e5 - c#5 - | e5 - g5 - a5 - c#6 -",
                counter: "d5 - - - f4 - - - | e5 - - - g4 - - - | c5 - - - e4 - - - | d5 - - - a4 - - - |
                          g4 - - - bb4 - - - | bb4 - - - eb5 - - - | c#5 - - - a4 - - - | e4 - - - a4 - - -",
                drums: true,
            };
            let last = Phrase {
                counter: "f4 - - - d5 - - - | bb4 - - - d4 - - - | d5 - - - bb4 - - - | c#5 - - - a4 - - - |
                          a4 - - - f4 - - - | a4 - - - c5 - - - | d5 - - - g4 - - - | e4 - - - a4 - - -",
                ..a
            };
            [a, b, last]
        },
        lead: (&VIOLIN, 0.44),
        counter: (&CHOIR, 0.21),
        comps: &[(&ORGAN, 0.08, "x-------"), (&HARPSICHORD, 0.13, "1232123212321234"), (&BRASS, 0.1, "x..x..x.")],
        bass: (0.34, "1.151.58"),
        beats: &[taiko(0.65, "x..xx.x.x..xx.xx"), snare(0.14, "....x.......x.xx"), toll(146.8, 0.6, "x...............................")],
        hall: (0.34, 2.6),
    },
    // 끝 장면: 주제가 처음으로 장조가 된다. 밤이 다 가시지는 않아 가운데에서 한 번 그늘이 진다.
    Song {
        tempo: 84.0,
        bar: 6,
        phrases: {
            let a = Phrase {
                chords: "D | Bm | G | A | D | F#m | G A | D",
                lead: "d4 - a4 - g4 a4 | b4 - - - f#4 - | g4 - b4 - a4 g4 | e4 - - - - . |
                       f#4 - a4 - g4 a4 | c#5 - - - a4 - | b4 - g4 a4 - c#4 | d4 - - - . .",
                counter: "",
                drums: false,
            };
            let b = Phrase {
                chords: "G | D | Em | Bm | Gm | D | Em | A",
                lead: "b4 - d5 - b4 - | a4 - - - f#4 - | g4 - b4 - g4 - | f#4 - - - d4 - |
                       g4 - bb4 - d5 - | f#5 - - - d5 - | e5 - b4 - g4 - | a4 - - - c#5 -",
                counter: "d4 - - - g4 - | f#4 - - - d4 - | e4 - - - b3 - | d4 - - - b3 - |
                          bb3 - - - g4 - | a4 - - - f#4 - | g4 - - - e4 - | e4 - - - a3 -",
                drums: true,
            };
            let last = Phrase {
                counter: "f#4 - - - d4 - | d4 - - - b3 - | b3 - - - d4 - | c#4 - - - a3 - |
                          d4 - - - f#4 - | a3 - - - c#4 - | d4 - - c#4 - - | a3 - - - - -",
                drums: true,
                ..a
            };
            [a, b, last]
        },
        lead: (&CELLO, 0.5),
        counter: (&CHOIR, 0.25),
        comps: &[(&BELL, 0.1, "1.2.3."), (&HARP, 0.18, "1.3.2."), (&STRINGS, 0.2, "x-----")],
        bass: (0.26, "1-----"),
        beats: &[taiko(0.25, "x.....")],
        hall: (0.5, 3.4),
    },
];

impl Song {
    fn step(&self) -> f32 {
        30.0 / self.tempo
    }

    fn steps(&self) -> usize {
        self.phrases.iter().map(|p| p.chords.split('|').count() * self.bar).sum()
    }

    fn notes(&self) -> Vec<Note> {
        let step = self.step();
        let mut notes = vec![];
        let mut add = |voice, at: f32, len: f32, from: f32, to: f32, gain| {
            notes.push(Note { voice, at: at * step, len: len * step, from, to, gain });
        };
        let mut start = 0;
        for phrase in &self.phrases {
            for (line, (voice, gain)) in [(phrase.lead, self.lead), (phrase.counter, self.counter)] {
                for (at, len, key) in read(line) {
                    add(voice, start as f32 + at, len, hertz(key), hertz(key), gain);
                }
            }
            for bar in phrase.chords.split('|') {
                let chords: Vec<_> = bar.split_whitespace().map(chord).collect();
                let width = self.bar / chords.len();
                for i in 0..self.bar {
                    let (root, tones) = &chords[i / width];
                    let at = (start + i) as f32;
                    for &(voice, gain, pattern) in self.comps {
                        let Some((mark, len)) = struck(pattern, start + i, width) else { continue };
                        let keys = if mark == b'x' {
                            tones.clone()
                        } else {
                            let n = (mark - b'1') as usize;
                            vec![tones[n % tones.len()] + 12 * (1 + n / tones.len()) as i32]
                        };
                        for key in keys {
                            add(voice, at, len, hertz(key), hertz(key), gain);
                        }
                    }
                    if let Some((mark, len)) = struck(self.bass.1, start + i, width) {
                        let above = match mark {
                            b'5' => 7,
                            b'8' => 12,
                            _ => 0,
                        };
                        let pitch = hertz(root + above);
                        add(&BASS, at, len * 0.9, pitch, pitch, self.bass.0);
                    }
                    for beat in self.beats.iter().filter(|_| phrase.drums) {
                        if beat.pattern.as_bytes()[(start + i) % beat.pattern.len()] == b'x' {
                            add(beat.voice, at, 0.12 / step, beat.from, beat.to, beat.gain);
                        }
                    }
                }
                start += self.bar;
            }
        }
        notes
    }

    fn render(&self) -> Vec<[i16; 2]> {
        let mut out = vec![[0.0; 2]; (self.steps() as f32 * self.step() * RATE) as usize];
        self.notes().iter().for_each(|note| strike(&mut out, note));
        hall(&mut out, self.hall, 2);
        // 곡마다 악기 수가 달라도 비슷한 크기로 들리게 맞춘다.
        let power = out.iter().flatten().map(|x| x * x).sum::<f32>() / (out.len() * 2) as f32;
        let gain = LOUDNESS / power.sqrt();
        out.into_iter().map(|frame| frame.map(|x| (limit(x * gain) * i16::MAX as f32) as i16)).collect()
    }
}

/// 반주 무늬의 이 칸에서 치는 표시와 늘이는 길이. 화음이 바뀌는 칸에서는 늘이던 음도 새로 친다.
fn struck(pattern: &str, at: usize, width: usize) -> Option<(u8, f32)> {
    let cell = |i: usize| pattern.as_bytes()[i % pattern.len()];
    let mark = match cell(at) {
        b'-' if at.is_multiple_of(width) => (0..at).rev().map(cell).find(|&c| c != b'-')?,
        mark => mark,
    };
    let held = (at + 1..(at / width + 1) * width).take_while(|&i| cell(i) == b'-').count();
    (mark != b'-' && mark != b'.').then_some((mark, 1.0 + held as f32))
}

/// 볕뉘의 싸움에서 연장을 꺼낼 때마다 `Track::Boss`에 얹히는 악기: 바람 피리, 큰북, 유리, 돌 쪼는 박자. 두 마디가 되풀이된다.
static LAYERS: [&[Note]; 4] = {
    // `SONGS`에서 그 곡의 한 칸(초).
    const S: f32 = 30.0 / 160.0;
    [
        &[Note::new(&MOAN, 0.0, S * 5.0, 700.0, 1180.0, 0.5), Note::new(&MOAN, S * 6.0, S * 4.0, 1180.0, 880.0, 0.4), Note::new(&MOAN, S * 11.0, S * 4.0, 880.0, 590.0, 0.4)],
        &[Note::new(&TAIKO, 0.0, 0.7, 62.0, 38.0, 1.0), Note::new(&TAIKO, S * 6.0, 0.5, 62.0, 40.0, 0.7), Note::new(&TAIKO, S * 8.0, 0.7, 62.0, 38.0, 0.9), Note::new(&TAIKO, S * 14.0, 0.3, 74.0, 46.0, 0.6)],
        &[Note::new(&BELL, S * 2.0, 0.8, 1760.0, 1758.0, 0.5), Note::new(&BELL, S * 7.0, 0.8, 2349.0, 2345.0, 0.4), Note::new(&BELL, S * 12.0, 0.6, 1760.0, 1758.0, 0.4)],
        &[
            Note::new(&IRON, S * 1.0, 0.06, 1900.0, 1700.0, 0.6),
            Note::new(&IRON, S * 3.0, 0.06, 1900.0, 1700.0, 0.5),
            Note::new(&IRON, S * 4.0, 0.06, 2100.0, 1800.0, 0.8),
            Note::new(&IRON, S * 9.0, 0.06, 1900.0, 1700.0, 0.6),
            Note::new(&IRON, S * 11.0, 0.06, 1900.0, 1700.0, 0.5),
            Note::new(&IRON, S * 12.0, 0.06, 2100.0, 1800.0, 0.8),
        ],
    ]
};

/// `LAYERS` 하나의 소리. 꼬리는 앞으로 이어져 되풀이해도 끊기지 않는다.
fn layer(notes: &[Note]) -> Vec<[f32; 2]> {
    let song = &SONGS[Track::Boss as usize];
    let mut out = vec![[0.0; 2]; (2.0 * song.bar as f32 * song.step() * RATE) as usize];
    notes.iter().for_each(|note| strike(&mut out, note));
    hall(&mut out, song.hall, 2);
    let top = out.iter().flatten().fold(0.0f32, |top, x| top.max(x.abs()));
    out.iter_mut().flatten().for_each(|x| *x *= 0.16 / top);
    out
}

/// 음악의 평균 크기(RMS).
const LOUDNESS: f32 = 0.1;

// ---- 효과음 ----

/// 효과음의 가장 큰 값과 음표.
fn recipe(effect: Effect) -> (f32, Vec<Note>) {
    let n = |voice, at, len, from, to, gain| Note { voice, at, len, from, to, gain };
    // 가락은 한 칸의 길이(초)와 함께 적는다.
    let tune = |voice, step: f32, gain, line: &str| -> Vec<Note> {
        read(line).into_iter().map(|(at, len, key)| n(voice, at * step, len * step, hertz(key), hertz(key), gain)).collect()
    };
    match effect {
        // 몸이 내는 소리는 천, 가죽, 숨이다.
        Jump => (0.32, vec![n(&WIND, 0.0, 0.1, 700.0, 2600.0, 1.0), n(&DRUM, 0.0, 0.07, 130.0, 210.0, 0.6)]),
        DoubleJump => (0.4, vec![n(&WIND, 0.0, 0.16, 900.0, 5200.0, 1.1), n(&FLUTE, 0.0, 0.14, 220.0, 440.0, 0.35), n(&DRUM, 0.0, 0.06, 170.0, 260.0, 0.4)]),
        Kick => (0.5, vec![n(&TAIKO, 0.0, 0.06, 210.0, 115.0, 0.7), n(&WOOD, 0.0, 0.05, 560.0, 340.0, 1.2), n(&HISS, 0.0, 0.08, 4200.0, 1500.0, 2.0)]),
        Slip => (0.24, vec![n(&HISS, 0.0, 0.12, 5200.0, 1800.0, 1.0), n(&IRON, 0.0, 0.03, 1300.0, 1150.0, 0.2)]),
        Locked => (0.26, vec![n(&IRON, 0.0, 0.05, 310.0, 290.0, 0.8), n(&IRON, 0.08, 0.05, 260.0, 245.0, 0.6), n(&WIND, 0.0, 0.25, 1200.0, 500.0, 1.0)]),
        Lull => {
            let mut notes = tune(&BELL, 0.11, 0.5, "a5 f5 d5 - -");
            notes.extend([n(&MOAN, 0.0, 0.45, 1800.0, 700.0, 1.2), n(&FLUTE, 0.12, 0.4, 294.0, 220.0, 0.4)]);
            (0.36, notes)
        }
        Boot => (0.5, vec![n(&TAIKO, 0.0, 0.1, 230.0, 105.0, 1.0), n(&HISS, 0.0, 0.05, 3600.0, 1400.0, 2.0)]),
        // 물이 든 가죽 공이 돌벽을 친다.
        Bounce(count) => {
            let high = 1.0 + count as f32 * 0.35;
            (0.4, vec![n(&TAIKO, 0.0, 0.07, 170.0 * high, 95.0 * high, 1.0), n(&BLOOP, 0.0, 0.09, 200.0 * high, 420.0 * high, 0.9)])
        }
        Rumble => (0.24, vec![n(&TAIKO, 0.0, 0.1, 95.0, 72.0, 0.8), n(&WIND, 0.0, 0.1, 460.0, 340.0, 1.8)]),
        Wobble => (0.24, vec![n(&GROWL, 0.0, 0.1, 150.0, 185.0, 0.9), n(&GROWL, 0.1, 0.1, 185.0, 150.0, 0.8)]),
        Dash => (0.38, vec![n(&WIND, 0.0, 0.18, 1300.0, 7500.0, 1.8), n(&MOAN, 0.0, 0.16, 3000.0, 5000.0, 0.8), n(&DRUM, 0.0, 0.08, 120.0, 65.0, 0.6)]),
        // 마른 칼바람과 짧은 쇳소리. 자주 나므로 짧게 끝낸다.
        Shoot(0, weapon) => {
            let notes = match weapon {
                1 => [0.0, 0.04, 0.08].map(|at| [n(&WIND, at, 0.05, 2000.0 + at * 9000.0, 5200.0, 1.0), n(&IRON, at, 0.02, 980.0 + at * 2600.0, 960.0 + at * 2600.0, 0.16)]).concat(),
                2 => vec![n(&WIND, 0.0, 0.2, 420.0, 1700.0, 1.4), n(&TAIKO, 0.02, 0.1, 130.0, 70.0, 0.6), n(&IRON, 0.03, 0.08, 392.0, 380.0, 0.3)],
                3 => vec![n(&WIND, 0.0, 0.06, 1700.0, 5000.0, 1.1), n(&WIND, 0.07, 0.06, 4600.0, 1800.0, 0.9), n(&IRON, 0.07, 0.03, 1175.0, 1150.0, 0.26)],
                4 => vec![n(&WIND, 0.0, 0.12, 2600.0, 4800.0, 0.9), n(&IRON, 0.02, 0.05, 1245.0, 1320.0, 0.3)],
                5 => vec![n(&WIND, 0.0, 0.15, 1000.0, 6200.0, 1.3), n(&IRON, 0.02, 0.03, 1046.0, 1030.0, 0.14)],
                6 => vec![n(&WIND, 0.0, 0.1, 1100.0, 3400.0, 1.0), n(&GROWL, 0.0, 0.1, 140.0, 95.0, 0.7), n(&HISS, 0.04, 0.08, 3600.0, 1500.0, 0.7)],
                7 => vec![n(&WIND, 0.0, 0.1, 1300.0, 3800.0, 1.0), n(&BLOOP, 0.02, 0.08, 170.0, 300.0, 0.6), n(&IRON, 0.02, 0.03, 784.0, 770.0, 0.2)],
                _ => vec![n(&WIND, 0.0, 0.09, 1500.0, 5000.0, 1.2), n(&HISS, 0.0, 0.04, 4200.0, 2600.0, 0.5), n(&IRON, 0.02, 0.04, 932.0, 915.0, 0.26)],
            };
            (0.36, notes)
        }
        // 수정이 짧게 울리고 마법이 빠져나간다.
        Shoot(_, weapon) => {
            let notes = match weapon {
                1 => [(0.0, 587.3), (0.035, 698.5), (0.07, 880.0)].map(|(at, hz)| n(&CHIME, at, 0.03, hz, hz, 0.7)).to_vec(),
                2 => vec![n(&CHIME, 0.0, 0.1, 146.8, 146.8, 1.0), n(&TAIKO, 0.0, 0.1, 140.0, 80.0, 0.6), n(&WIND, 0.0, 0.16, 400.0, 1100.0, 0.9)],
                3 => vec![n(&CHIME, 0.0, 0.04, 440.0, 587.3, 0.8), n(&CHIME, 0.06, 0.04, 587.3, 440.0, 0.7)],
                4 => vec![n(&CHIME, 0.0, 0.03, 698.5, 698.5, 0.6), n(&CHIME, 0.04, 0.05, 1046.5, 1046.5, 0.5)],
                5 => vec![n(&WIND, 0.0, 0.15, 900.0, 4600.0, 1.1), n(&CHIME, 0.0, 0.05, 523.3, 587.3, 0.5)],
                6 => vec![n(&GROWL, 0.0, 0.1, 140.0, 95.0, 0.9), n(&HISS, 0.0, 0.08, 3600.0, 1500.0, 0.5), n(&CHIME, 0.0, 0.05, 392.0, 440.0, 0.5)],
                7 => vec![n(&BLOOP, 0.0, 0.1, 130.0, 240.0, 0.9), n(&CHIME, 0.02, 0.05, 523.3, 466.2, 0.5)],
                _ => vec![n(&CHIME, 0.0, 0.05, 587.3, 587.3, 0.8), n(&CHIME, 0.03, 0.05, 880.0, 880.0, 0.4), n(&WIND, 0.0, 0.1, 1200.0, 3000.0, 0.5)],
            };
            (0.36, notes)
        }
        Spent(0) => (0.36, vec![n(&HISS, 0.0, 0.05, 5600.0, 1700.0, 1.8), n(&IRON, 0.0, 0.03, 880.0, 830.0, 0.3)]),
        Spent(_) => (0.36, vec![n(&CHIME, 0.0, 0.03, 880.0, 698.5, 0.6), n(&CHIME, 0.03, 0.04, 587.3, 466.2, 0.5), n(&HISS, 0.0, 0.06, 3200.0, 1400.0, 0.9)]),
        Pop => (0.38, vec![n(&BLOOP, 0.0, 0.05, 620.0, 240.0, 0.8), n(&HISS, 0.0, 0.06, 5200.0, 1600.0, 1.6)]),
        // 살과 뼈에 닿는 둔한 타격.
        Hit => (0.58, vec![n(&TAIKO, 0.0, 0.06, 260.0, 120.0, 0.8), n(&HISS, 0.0, 0.08, 5200.0, 1800.0, 2.6), n(&WOOD, 0.0, 0.04, 640.0, 380.0, 1.1)]),
        Weak => {
            let blade = [n(&IRON, 0.0, 0.16, 740.0, 720.0, 0.8), n(&IRON, 0.03, 0.2, 1110.0, 1090.0, 0.5)];
            (0.56, [&blade[..], &[n(&TAIKO, 0.0, 0.12, 240.0, 90.0, 0.9), n(&HISS, 0.0, 0.14, 7000.0, 1800.0, 2.4)]].concat())
        }
        Hurt => (0.66, vec![n(&GROWL, 0.0, 0.2, 260.0, 120.0, 1.1), n(&TAIKO, 0.0, 0.08, 190.0, 95.0, 0.5), n(&HISS, 0.0, 0.08, 4200.0, 1600.0, 1.4)]),
        Heal => {
            let mut notes = tune(&CHOIR, 0.12, 0.6, "a4 - d5 - - -");
            notes.extend(tune(&BELL, 0.12, 0.4, "d5 a5 f#5 d6 -"));
            (0.38, notes)
        }
        // 닳은 금화 두 닢이 부딪힌다.
        Coin(step) => {
            let high = [1.0, 1.122, 1.26, 1.335, 1.498][step];
            (0.36, vec![n(&IRON, 0.0, 0.05, 1480.0 * high, 1480.0 * high, 0.6), n(&IRON, 0.06, 0.12, 1975.0 * high, 1975.0 * high, 0.7)])
        }
        Key => {
            let mut notes = tune(&TOLL, 0.16, 0.5, "d5 a5 g5 a5 bb5 - - -");
            notes.extend(tune(&CHOIR, 0.16, 0.5, "d4 - - - g4 - - -"));
            notes.push(n(&IRON, 0.0, 0.05, 900.0, 900.0, 0.3));
            (0.45, notes)
        }
        Buy => (0.5, vec![
            n(&IRON, 0.0, 0.04, 1320.0, 1320.0, 0.6), n(&IRON, 0.07, 0.04, 1760.0, 1760.0, 0.6), n(&IRON, 0.12, 0.1, 1480.0, 1480.0, 0.5),
            n(&WOOD, 0.2, 0.05, 330.0, 240.0, 1.2), n(&DRUM, 0.2, 0.07, 130.0, 85.0, 0.8),
        ]),
        Save => {
            let mut notes = tune(&CHOIR, 0.2, 0.5, "a4 bb4 a4 - -");
            notes.extend(tune(&CHOIR, 0.2, 0.4, "d4 g4 f#4 - -"));
            notes.extend(tune(&TOLL, 0.2, 0.35, "d4 . . . ."));
            (0.4, notes)
        }
        LevelUp => {
            let mut notes = tune(&BRASS, 0.12, 0.6, "d4 a4 g4 a4 d5 - - - -");
            notes.extend(tune(&CHOIR, 0.12, 0.5, "f4 - d4 - f#4 - - - -"));
            notes.extend([0.0, 0.24, 0.48].map(|at| n(&TAIKO, at, 0.15, 80.0, 55.0, 1.0)));
            notes.push(n(&BELL, 0.48, 0.5, 293.7, 293.7, 0.4));
            (0.62, notes)
        }
        // 돌 속의 걸쇠가 맞물린다.
        Switch => (0.45, vec![n(&TAIKO, 0.0, 0.05, 190.0, 110.0, 0.7), n(&IRON, 0.07, 0.08, 480.0, 460.0, 1.2), n(&HISS, 0.0, 0.06, 2200.0, 1000.0, 1.0)]),
        Gate => {
            let chain = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5].map(|at| n(&IRON, at, 0.04, 360.0 + at * 90.0, 340.0 + at * 90.0, 0.3));
            (0.52, [&chain[..], &[n(&WIND, 0.0, 0.6, 620.0, 340.0, 2.4), n(&GROWL, 0.0, 0.55, 58.0, 74.0, 0.9)]].concat())
        }
        Hook => (0.4, vec![
            n(&IRON, 0.0, 0.03, 700.0, 760.0, 0.4), n(&IRON, 0.04, 0.03, 820.0, 880.0, 0.4), n(&IRON, 0.08, 0.03, 940.0, 1000.0, 0.4),
            n(&WIND, 0.0, 0.12, 1500.0, 5000.0, 0.7), n(&IRON, 0.13, 0.1, 560.0, 540.0, 0.9),
        ]),
        Unhook => (0.34, vec![n(&IRON, 0.0, 0.08, 880.0, 840.0, 0.8), n(&IRON, 0.05, 0.05, 620.0, 600.0, 0.4), n(&WIND, 0.0, 0.16, 1200.0, 4200.0, 0.9)]),
        // 섬유가 뜯기다 툭 끊기고, 남은 줄이 휙 풀려 나간다.
        Snap => (0.55, vec![
            n(&HISS, 0.0, 0.05, 2600.0, 1800.0, 0.4), n(&HISS, 0.09, 0.05, 3000.0, 2000.0, 0.5), n(&WOOD, 0.17, 0.05, 520.0, 260.0, 1.3),
            n(&TAIKO, 0.17, 0.22, 150.0, 62.0, 1.1), n(&HISS, 0.18, 0.3, 4200.0, 700.0, 0.9),
        ]),
        Transform => {
            let mut notes = tune(&CHOIR, 0.12, 0.6, "d4 f4 a4 - -");
            notes.extend(tune(&BELL, 0.06, 0.3, "d5 f5 a5 c#6 d6 -"));
            notes.extend([n(&MOAN, 0.0, 0.5, 900.0, 4500.0, 1.4), n(&TAIKO, 0.36, 0.2, 90.0, 45.0, 1.0)]);
            (0.45, notes)
        }
        Element(element) => {
            // 아래의 시각은 0.65초에 터지는 것으로 적고, 끝에서 포효하는 순간에 맞춰 당긴다.
            let (climb, chord, own) = match element {
                None => return (0.35, [tune(&CHOIR, 0.14, 0.5, "a4 f4 d4 -"), vec![n(&MOAN, 0.0, 0.5, 3000.0, 900.0, 1.0)]].concat()),
                Some(Earth) => ("c3 eb3 g3 c4 eb4 g4 ab4 b4", ["c3", "g3", "eb4", "c5"], vec![
                    n(&TAIKO, 0.0, 0.2, 62.0, 46.0, 1.1), n(&TAIKO, 0.3, 0.2, 70.0, 50.0, 1.1), n(&TAIKO, 0.66, 0.4, 82.0, 36.0, 1.9),
                    n(&WIND, 0.0, 0.6, 150.0, 380.0, 1.4), n(&WOOD, 0.45, 0.04, 360.0, 280.0, 0.8), n(&WOOD, 0.55, 0.04, 480.0, 390.0, 0.8),
                ]),
                Some(Wind) => ("d4 f4 a4 d5 e5 f5 a5 c#6", ["d4", "a4", "f5", "d6"], vec![
                    n(&MOAN, 0.0, 0.6, 1200.0, 6000.0, 1.8), n(&WIND, 0.0, 0.6, 700.0, 6500.0, 0.8), n(&WIND, 0.62, 0.7, 6000.0, 900.0, 0.8),
                ]),
                Some(Fire) => ("e3 g3 b3 e4 f4 g4 b4 d#5", ["e3", "b3", "g4", "e5"], vec![
                    n(&WIND, 0.0, 0.65, 220.0, 3200.0, 1.4), n(&HISS, 0.64, 0.3, 5200.0, 800.0, 1.0), n(&TAIKO, 0.64, 0.4, 95.0, 38.0, 1.8),
                    n(&HISS, 0.15, 0.03, 5000.0, 2600.0, 0.6), n(&HISS, 0.27, 0.03, 6500.0, 3200.0, 0.6), n(&HISS, 0.42, 0.03, 4600.0, 2500.0, 0.6),
                ]),
                Some(Water) => ("f4 ab4 c5 f5 g5 ab5 c6 e6", ["f3", "c4", "ab4", "f5"], vec![
                    n(&BLOOP, 0.0, 0.09, 150.0, 420.0, 0.8), n(&BLOOP, 0.16, 0.09, 190.0, 560.0, 0.8), n(&BLOOP, 0.34, 0.09, 170.0, 500.0, 0.8),
                    n(&BLOOP, 0.5, 0.11, 230.0, 760.0, 0.8), n(&WIND, 0.6, 0.7, 4200.0, 500.0, 1.1),
                ]),
            };
            let mut notes = tune(&HARP, 0.08, 0.5, climb);
            notes.extend(own);
            for (i, note) in chord.into_iter().enumerate() {
                let held = format!("{note} - - -");
                for (voice, gain) in [(&BRASS, 0.3), (&CHOIR, 0.5), (&TOLL, 0.14)] {
                    // 낮은 음부터 살짝 굴려 울린다.
                    notes.extend(tune(voice, 0.17, gain, &held).into_iter().map(|n| Note { at: n.at + 0.65 + i as f32 * 0.03, ..n }));
                }
            }
            const ROAR: f32 = sim::MORPH_BURST as f32 * sim::DT;
            for note in &mut notes {
                let early = note.at < 0.6;
                (note.at, note.len) = if early { (note.at * ROAR / 0.65, note.len * ROAR / 0.65) } else { (note.at + ROAR - 0.65, note.len) };
            }
            // 숨을 들이켰다가 목청껏 내지른다.
            notes.extend([n(&MOAN, 0.0, ROAR, 500.0, 1500.0, 0.8), n(&GROWL, ROAR - 0.02, 0.5, 190.0, 110.0, 1.6), n(&MOAN, ROAR, 0.45, 1500.0, 600.0, 1.4)]);
            (0.5, notes)
        }
        Land(step) => {
            let (peak, deep) = [(0.2, 1.15), (0.3, 1.0), (0.46, 0.7)][step];
            (peak, vec![n(&TAIKO, 0.0, 0.05 / deep, 165.0 * deep, 85.0 * deep, 0.8), n(&HISS, 0.0, 0.06, 2600.0, 1100.0, 1.6)])
        }
        // 돌바닥이 꺼지고 부스러기가 뒤따라 떨어진다.
        Slam => (0.62, vec![
            n(&TAIKO, 0.0, 0.32, 92.0, 38.0, 1.8), n(&TAIKO, 0.0, 0.06, 210.0, 90.0, 0.8), n(&HISS, 0.0, 0.14, 3400.0, 700.0, 2.2),
            n(&WIND, 0.03, 0.35, 700.0, 180.0, 1.2), n(&WOOD, 0.14, 0.04, 300.0, 210.0, 0.4), n(&WOOD, 0.21, 0.03, 380.0, 260.0, 0.3),
        ]),
        Creak => {
            // 녹슨 경첩이 걸렸다 미끄러지기를 되풀이하고, 밑에서 돌 문턱이 끌린다.
            let mut notes: Vec<_> = (0..11).map(|i| {
                let i = i as f32;
                let high = 150.0 + 40.0 * (i * 1.9).sin() + 7.0 * i;
                n(&GROWL, 0.02 + i * 0.062 + 0.018 * (i * 2.7).sin(), 0.05, high, high * 1.16, 0.9)
            }).collect();
            notes.extend([n(&TAIKO, 0.0, 0.25, 82.0, 42.0, 1.2), n(&WOOD, 0.0, 0.05, 300.0, 210.0, 0.6), n(&WIND, 0.05, 0.95, 220.0, 480.0, 1.2), n(&TAIKO, 0.72, 0.4, 56.0, 32.0, 1.0)]);
            (0.55, notes)
        }
        Thunder => (0.48, vec![
            n(&HISS, 0.0, 0.2, 7000.0, 1400.0, 3.0), n(&WIND, 0.04, 1.6, 1100.0, 150.0, 2.8),
            n(&TAIKO, 0.06, 0.9, 80.0, 40.0, 1.2), n(&TAIKO, 0.42, 0.8, 50.0, 28.0, 1.0), n(&TAIKO, 0.9, 0.7, 44.0, 26.0, 0.7),
        ]),
        Talk(who) => {
            let notes = match who {
                0 => vec![n(&SPEAK, 0.0, 0.06, 262.0, 294.0, 1.0)],
                1 => vec![n(&FLUTE, 0.0, 0.06, 440.0, 392.0, 1.0)],
                2 => vec![n(&GROWL, 0.0, 0.06, 130.0, 112.0, 1.0)],
                3 => vec![n(&HUSH, 0.0, 0.05, 2600.0, 3600.0, 1.4), n(&SPEAK, 0.0, 0.06, 185.0, 165.0, 0.6)],
                5 => vec![n(&PRINCESS, 0.0, 0.08, 523.0, 587.0, 1.0)],
                // 단지 주둥이를 스치는 바람처럼 끝이 올라간다.
                6 => vec![n(&FLUTE, 0.0, 0.07, 208.0, 262.0, 0.8), n(&HUSH, 0.0, 0.05, 1500.0, 2100.0, 0.7)],
                // 태엽이 물리듯 또박또박 끊는다.
                7 => vec![n(&SPEAK, 0.0, 0.05, 156.0, 156.0, 0.9), n(&WOOD, 0.0, 0.025, 780.0, 740.0, 0.5)],
                // 언 유리잔의 테두리를 문지른 듯 가늘고 맑다.
                8 => vec![n(&PRINCESS, 0.0, 0.08, 349.0, 330.0, 0.7), n(&TOLL, 0.0, 0.05, 1397.0, 1397.0, 0.16)],
                // 텅 빈 금고 속에서 울리듯 낮게 가라앉는다.
                9 => vec![n(&SPEAK, 0.0, 0.08, 117.0, 98.0, 1.0), n(&HUSH, 0.0, 0.05, 700.0, 420.0, 0.8)],
                // 빈 홀에서 나직이 읊듯 느리게 가라앉는다.
                10 => vec![n(&SPEAK, 0.0, 0.10, 147.0, 131.0, 0.9), n(&CELLO, 0.0, 0.09, 73.0, 65.0, 0.5)],
                _ => vec![n(&GROWL, 0.0, 0.09, 82.0, 66.0, 1.2)],
            };
            (0.3, notes)
        }
        Select => (0.36, vec![n(&WOOD, 0.0, 0.03, 520.0, 480.0, 0.8), n(&IRON, 0.0, 0.05, 880.0, 880.0, 0.35)]),
        BossAppear => {
            let mut notes = tune(&BRASS, 0.18, 0.6, "d3 . d3 eb3 - d3 - g#2 - - -");
            notes.extend(tune(&CHOIR, 0.18, 0.6, "a3 - - bb3 - a3 - d4 - - -"));
            notes.extend([0.0, 0.36, 0.54, 1.26].map(|at| n(&TAIKO, at, 0.3, 78.0, 42.0, 1.4)));
            notes.extend([n(&GROWL, 1.2, 0.8, 74.0, 44.0, 1.0), n(&TOLL, 0.0, 0.6, 73.4, 73.4, 0.5)]);
            (0.65, notes)
        }
        Fanfare => {
            // 성의 주제를 짧게 외치고, 마지막 화음에서만 빛이 든다.
            let mut notes = tune(&BRASS, 0.14, 0.6, "d4 a4 g4 a4 bb4 - f4 - a4 - d5 - - - -");
            notes.extend(tune(&CHOIR, 0.14, 0.5, "d4 - - - g4 - d4 - e4 - f#4 - - - -"));
            notes.extend(tune(&CHOIR, 0.14, 0.4, "a3 - - - d4 - bb3 - c#4 - a4 - - - -"));
            notes.extend([0.0, 0.56, 0.84, 1.12, 1.4].map(|at| n(&TAIKO, at, 0.25, 82.0, 48.0, 1.1)));
            notes.push(n(&BELL, 1.4, 0.6, 146.8, 146.8, 0.5));
            (0.6, notes)
        }
        Faint => {
            let mut notes = tune(&CELLO, 0.17, 0.7, "a4 - f4 e4 d4 - c#4 -");
            notes.extend([n(&TOLL, 0.0, 0.5, 110.0, 110.0, 0.5), n(&TOLL, 1.02, 0.5, 73.4, 73.4, 0.6), n(&MOAN, 0.7, 0.8, 1500.0, 500.0, 1.2)]);
            (0.6, notes)
        }
        Portal => {
            let mut notes = tune(&CHOIR, 0.18, 0.5, "d4 eb4 g4 a4 - -");
            notes.extend(tune(&HARP, 0.07, 0.4, "d4 a4 d5 eb5 g5 a5 d6 -"));
            notes.extend([n(&MOAN, 0.0, 0.9, 700.0, 5000.0, 1.8), n(&TAIKO, 0.0, 0.4, 50.0, 80.0, 0.7)]);
            (0.45, notes)
        }
        Cast(spell) => match spell {
            Spell::Gust => (0.42, vec![n(&WIND, 0.0, 0.3, 500.0, 4600.0, 1.2), n(&MOAN, 0.0, 0.25, 2000.0, 4500.0, 1.0)]),
            Spell::Whirl => (0.4, vec![n(&WIND, 0.0, 0.5, 350.0, 3600.0, 1.0), n(&MOAN, 0.0, 0.25, 1500.0, 4500.0, 1.2), n(&MOAN, 0.22, 0.3, 2000.0, 5500.0, 1.2)]),
            Spell::Pillar => (0.52, vec![n(&TAIKO, 0.0, 0.3, 66.0, 96.0, 1.0), n(&WIND, 0.0, 0.28, 900.0, 380.0, 2.6), n(&TAIKO, 0.24, 0.1, 120.0, 60.0, 1.0), n(&WOOD, 0.24, 0.05, 230.0, 130.0, 0.9)]),
            Spell::Vine => (0.4, [0.0, 0.07, 0.14, 0.21].map(|at| n(&GROWL, at, 0.06, 95.0 + at * 300.0, 130.0 + at * 380.0, 0.9)).into_iter().chain([n(&HISS, 0.0, 0.25, 1800.0, 2800.0, 0.7)]).collect()),
            Spell::Jet => (0.35, vec![n(&HISS, 0.0, 0.18, 900.0, 3800.0, 1.0), n(&BLOOP, 0.0, 0.1, 150.0, 400.0, 0.7)]),
            Spell::Frost => (0.38, [tune(&BELL, 0.05, 0.4, "eb6 b5 g5 -"), vec![n(&HISS, 0.0, 0.22, 7000.0, 2500.0, 0.7), n(&IRON, 0.05, 0.1, 1700.0, 1650.0, 0.25)]].concat()),
            Spell::Oil => (0.42, vec![n(&BLOOP, 0.0, 0.12, 210.0, 115.0, 1.0), n(&BLOOP, 0.28, 0.14, 170.0, 85.0, 1.0), n(&HISS, 0.0, 0.3, 900.0, 500.0, 0.8)]),
            Spell::Ember => (0.42, vec![n(&WIND, 0.0, 0.26, 280.0, 2800.0, 1.4), n(&HISS, 0.02, 0.14, 5000.0, 1300.0, 0.8), n(&DRUM, 0.0, 0.1, 100.0, 55.0, 0.7)]),
        },
        Fizzle => (0.22, vec![n(&HISS, 0.0, 0.14, 2400.0, 700.0, 1.6), n(&DRUM, 0.02, 0.08, 190.0, 110.0, 0.6)]),
        Blast => (0.5, vec![n(&TAIKO, 0.0, 0.5, 115.0, 42.0, 1.4), n(&HISS, 0.0, 0.4, 5200.0, 700.0, 3.0), n(&WIND, 0.03, 0.6, 2400.0, 260.0, 2.0)]),
        // 두꺼운 얼음이 쩍 갈라지고, 유리 같은 조각이 흩어지며 바닥에 떨어진다.
        Shatter => {
            let crack = [n(&TAIKO, 0.0, 0.16, 170.0, 62.0, 1.3), n(&HISS, 0.0, 0.12, 7000.0, 2600.0, 3.0), n(&WOOD, 0.0, 0.05, 900.0, 420.0, 1.2)];
            let shards = [(0.02, 2350.0), (0.06, 3100.0), (0.09, 1850.0), (0.15, 2750.0), (0.21, 3600.0), (0.30, 2200.0), (0.38, 3250.0), (0.47, 2650.0)];
            let fall = shards.map(|(at, high)| n(&IRON, at, 0.07, high, high * 0.97, 0.55 - at * 0.6));
            (0.56, [&crack[..], &fall[..], &[n(&HISS, 0.22, 0.3, 6200.0, 3200.0, 1.1)]].concat())
        }
        Unseal(element) => match element {
            // 쇠가 휘어 무너지고 쇳물이 치익 식는다.
            Fire => (0.54, vec![
                n(&TAIKO, 0.0, 0.4, 105.0, 40.0, 1.4), n(&IRON, 0.0, 0.3, 230.0, 150.0, 0.9), n(&IRON, 0.16, 0.25, 310.0, 190.0, 0.6),
                n(&IRON, 0.34, 0.12, 420.0, 400.0, 0.5), n(&HISS, 0.05, 0.6, 5400.0, 1100.0, 2.4), n(&GROWL, 0.0, 0.4, 90.0, 48.0, 0.8),
            ]),
            // 갇혔던 바람이 빠져나가며 멀리서 우르릉거린다.
            Wind => (0.5, vec![n(&WIND, 0.0, 0.7, 380.0, 5200.0, 1.6), n(&MOAN, 0.05, 0.6, 1400.0, 5200.0, 1.3), n(&TAIKO, 0.1, 0.6, 62.0, 34.0, 1.0), n(&HISS, 0.0, 0.1, 3200.0, 1200.0, 1.4)]),
            // 연꽃이 물을 뿜고 발판이 솟는다.
            _ => (0.46, [0.0, 0.09, 0.17, 0.24].map(|at| n(&BLOOP, at, 0.1, 150.0 + at * 700.0, 380.0 + at * 1500.0, 0.8)).into_iter().chain([n(&HISS, 0.0, 0.4, 1200.0, 4200.0, 1.2), n(&TAIKO, 0.26, 0.2, 110.0, 60.0, 0.8)]).collect()),
        },
        Thud => (0.52, vec![n(&TAIKO, 0.0, 0.25, 125.0, 56.0, 1.4), n(&IRON, 0.0, 0.1, 190.0, 180.0, 0.5), n(&HISS, 0.0, 0.09, 1900.0, 700.0, 1.6)]),
        // 쇠를 친 듯 높고 길게 울려, 듣지 않는 공격임을 알린다.
        Clang => (0.46, vec![n(&IRON, 0.0, 0.2, 1040.0, 1020.0, 1.0), n(&IRON, 0.0, 0.26, 1560.0, 1545.0, 0.6), n(&HISS, 0.0, 0.05, 6800.0, 3600.0, 1.2), n(&TAIKO, 0.0, 0.05, 300.0, 190.0, 0.4)]),
        Sunder => {
            // 무거운 것이 먼저 치고 유리 조각이 흩어져 떨어진다.
            let shards = [(0.02, 1480.0), (0.07, 2210.0), (0.11, 1760.0), (0.17, 2640.0), (0.24, 1975.0), (0.33, 2350.0), (0.45, 1660.0)].map(|(at, hz)| n(&BELL, at, 0.08, hz, hz * 0.98, 0.45 - at * 0.6));
            (0.62, [&shards[..], &[n(&TAIKO, 0.0, 0.3, 170.0, 52.0, 1.5), n(&HISS, 0.0, 0.3, 7000.0, 2400.0, 3.0), n(&IRON, 0.0, 0.12, 620.0, 560.0, 0.6)]].concat())
        }
        Quake => (0.6, vec![n(&TAIKO, 0.0, 0.35, 98.0, 34.0, 1.8), n(&WOOD, 0.0, 0.06, 240.0, 120.0, 1.0), n(&HISS, 0.0, 0.16, 2600.0, 500.0, 2.0), n(&WIND, 0.04, 0.45, 900.0, 180.0, 1.6)]),
        Slain => (0.56, vec![n(&BLOOP, 0.0, 0.09, 430.0, 110.0, 0.9), n(&TAIKO, 0.0, 0.12, 200.0, 80.0, 1.0), n(&HISS, 0.0, 0.12, 4600.0, 900.0, 2.4), n(&WOOD, 0.09, 0.04, 480.0, 300.0, 0.6), n(&WOOD, 0.16, 0.04, 380.0, 260.0, 0.4)]),
        Spray => (0.22, vec![n(&HISS, 0.0, 0.15, 2900.0, 2400.0, 0.6)]),
        Pick(element) => {
            let (note, high) = match element {
                None => (262.0, 311.0),
                Some(Wind) => (294.0, 440.0),
                Some(Water) => (349.0, 523.0),
                Some(Earth) => (196.0, 262.0),
                Some(Fire) => (247.0, 370.0),
            };
            (0.36, vec![n(&HARP, 0.0, 0.08, note, note, 0.8), n(&HARP, 0.06, 0.16, high, high, 0.8), n(&IRON, 0.0, 0.03, high * 4.0, high * 4.0, 0.15)])
        }
        Whistle => (0.35, vec![n(&MOAN, 0.0, 1.4, 5000.0, 900.0, 1.6)]),
        Knock(step) => {
            let pitch = 294.0 * [1.0, 1.125, 1.2, 1.333, 1.5, 1.6, 1.875, 2.0, 2.25][step];
            (0.42, vec![n(&WOOD, 0.0, 0.05, 420.0, 260.0, 1.0), n(&TAIKO, 0.0, 0.05, 120.0, 70.0, 0.7), n(&TOLL, 0.0, 0.25, pitch, pitch, 0.6)])
        }
        Cue(lane, n) => {
            let (peak, notes) = LANES[lane].sounds[n];
            (peak, notes.to_vec())
        }
        Dull(n) => {
            let (peak, mut notes) = recipe(plain()[n]);
            notes.iter_mut().filter(|n| rings(n)).for_each(|n| *n = Note { voice: &WOOD, len: n.len.min(0.06), from: n.from * 0.4, to: n.to * 0.4, ..*n });
            (peak, notes)
        }
    }
}

/// 종의 소리인지. 배음이 같으면 길이만 다른 같은 종이다.
fn rings(note: &Note) -> bool {
    [BELL.partials, TOLL.partials].contains(&note.voice.partials)
}

/// 종소리가 든 효과음이면 그것을 나무로 바꾼 것.
pub fn dull(effect: Effect) -> Effect {
    static BELLS: LazyLock<Vec<(Effect, usize)>> = LazyLock::new(|| plain().into_iter().enumerate().filter(|(_, e)| recipe(*e).1.iter().any(rings)).map(|(n, e)| (e, n)).collect());
    BELLS.iter().find(|b| b.0 == effect).map_or(effect, |b| Dull(b.1))
}

/// 효과음이 방에 울리는 크기와 시간(초). 자주 나는 소리는 짧게 끝내 서로 뭉개지지 않게 한다.
fn room(effect: Effect) -> (f32, f32) {
    match effect {
        Dull(n) => room(plain()[n]),
        BossAppear | Fanfare | Faint | Portal | Key | Save | LevelUp | Element(_) | Creak | Gate | Transform | Heal | Thunder => (0.5, 0.9),
        Weak | Blast | Shatter | Sunder | Slam | Quake | Unseal(_) | Thud | Lull | Switch | Hook | Knock(_) | Cast(_) | Cue(..) => (0.35, 0.5),
        Talk(_) | Rumble | Spray => (0.0, 0.0),
        _ => (0.22, 0.25),
    }
}

/// 가장 긴 효과음(초). 넘치는 울림은 줄이며 끝낸다.
const LONGEST: f32 = 2.9;

/// 종을 나무로 바꾼 것까지 모든 효과음.
fn effects() -> Vec<Effect> {
    let all = plain();
    let dull = all.iter().map(|&e| dull(e)).filter(|e| matches!(e, Dull(_))).collect::<Vec<_>>();
    all.into_iter().chain(dull).collect()
}

/// 층마다의 것까지, 있는 그대로의 효과음.
fn plain() -> Vec<Effect> {
    let cues = LANES.iter().enumerate().flat_map(|(lane, w)| (0..w.sounds.len()).filter(|&n| !w.sounds[n].1.is_empty()).map(move |n| Cue(lane, n)));
    EFFECTS.into_iter().chain(cues).collect()
}

fn render(effect: Effect) -> Vec<[f32; 2]> {
    let ((peak, notes), (amount, tail)) = (recipe(effect), room(effect));
    let end = notes.iter().map(|n| n.at + n.len + n.voice.release).fold(0.0, f32::max);
    let mut out = vec![[0.0; 2]; ((end + tail) * RATE) as usize + 1];
    notes.iter().for_each(|note| strike(&mut out, note));
    if tail > 0.0 {
        hall(&mut out, (amount, tail * 1.6), 1);
        out.truncate((LONGEST * RATE) as usize);
        // 남은 울림이 뚝 끊기지 않게 줄이며 끝낸다.
        let fade = (tail * RATE) as usize;
        out.iter_mut().rev().take(fade).enumerate().for_each(|(i, frame)| *frame = frame.map(|x| x * i as f32 / fade as f32));
    }
    let top = out.iter().flatten().fold(0.0f32, |top, x| top.max(x.abs()));
    out.iter_mut().flatten().for_each(|x| *x *= peak / top);
    out
}

// ---- 섞기 ----

/// 게임과 소리 스레드가 함께 보는 값.
struct Shared {
    /// 듣고 싶은 곡의 번호. 아직 고르지 않았으면 `SONGS`의 길이다.
    track: AtomicUsize,
    /// `LAYERS`에서 얹을 악기의 수.
    layers: AtomicUsize,
    /// 음악과 효과음의 크기. `f32`의 비트로 담는다.
    volumes: [AtomicU32; 2],
    songs: [OnceLock<Vec<[i16; 2]>>; SONGS.len()],
    /// 효과음의 차례. `effects`와 `Mixer::ready`가 같은 차례다.
    list: Vec<Effect>,
    effects: OnceLock<Vec<Vec<[f32; 2]>>>,
    loops: OnceLock<Vec<Vec<[f32; 2]>>>,
}

impl Shared {
    fn new() -> Self {
        Self {
            track: AtomicUsize::new(SONGS.len()),
            layers: AtomicUsize::new(0),
            volumes: from_fn(|_| AtomicU32::new(1.0f32.to_bits())),
            songs: from_fn(|_| OnceLock::new()),
            list: effects(),
            effects: OnceLock::new(),
            loops: OnceLock::new(),
        }
    }

    /// 지금 필요한 곡을 먼저 만든다. 다 만들었으면 `false`.
    fn prepare(&self) -> bool {
        let missing = |&i: &usize| self.songs.get(i).is_some_and(|s| s.get().is_none());
        let wanted = Some(self.track.load(Relaxed)).filter(missing);
        let Some(i) = wanted.or_else(|| (0..SONGS.len()).find(missing)) else { return false };
        self.songs[i].get_or_init(|| SONGS[i].render());
        true
    }
}

struct Mixer {
    shared: Arc<Shared>,
    queue: Receiver<Effect>,
    /// 곡마다 읽는 자리와 크기.
    decks: [(usize, f32); SONGS.len()],
    /// 얹은 악기마다의 크기.
    layers: [f32; LAYERS.len()],
    /// 울리고 있는 효과음과 읽는 자리.
    voices: [Option<(usize, usize)>; VOICES],
    clock: u64,
    /// 효과음마다 다시 울릴 수 있는 때.
    ready: Vec<u64>,
    volumes: [f32; 2],
    /// 넘치지 않게 줄인 크기.
    gain: f32,
}

impl Mixer {
    fn new(shared: Arc<Shared>, queue: Receiver<Effect>) -> Self {
        Self {
            ready: vec![0; shared.list.len()],
            shared,
            queue,
            decks: [(0, 0.0); SONGS.len()],
            layers: [0.0; LAYERS.len()],
            voices: [None; VOICES],
            clock: 0,
            volumes: [0.0; 2],
            gain: 1.0,
        }
    }

    /// 다음 소리를 채운다. 게임이 `Sound`를 버렸으면 `false`.
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let open = loop {
            match self.queue.try_recv() {
                Ok(effect) => self.start(effect),
                Err(e) => break e == TryRecvError::Empty,
            }
        };
        let wanted = self.shared.track.load(Relaxed);
        let targets = self.shared.volumes.each_ref().map(|v| f32::from_bits(v.load(Relaxed)));
        let effects = self.shared.effects.get();
        let (layers, loops) = (self.shared.layers.load(Relaxed), self.shared.loops.get());
        for frame in out.iter_mut() {
            // 크기를 바꿀 때 튀는 소리가 나지 않게 조금씩 옮긴다.
            for (volume, target) in self.volumes.iter_mut().zip(targets) {
                *volume += (target - *volume) * 0.002;
            }
            let mut sum = [0.0; 2];
            for (i, (at, gain)) in self.decks.iter_mut().enumerate() {
                let Some(song) = self.shared.songs[i].get() else { continue };
                // 들을 곡이 없으면 뚝 끊긴다.
                let change = if wanted < SONGS.len() { 1.0 } else { 4.0 } / (FADE * RATE);
                *gain = (*gain + if i == wanted { change } else { -change }).clamp(0.0, 1.0);
                if *gain == 0.0 {
                    *at = 0;
                    continue;
                }
                for (sum, x) in sum.iter_mut().zip(song[*at]) {
                    *sum += x as f32 / i16::MAX as f32 * *gain * self.volumes[0];
                }
                for (n, level) in self.layers.iter_mut().enumerate().filter(|_| i == Track::Boss as usize) {
                    *level = (*level + if n < layers { change } else { -change }).clamp(0.0, 1.0);
                    if let Some(own) = loops.map(|l| &l[n]).filter(|_| *level > 0.0) {
                        for (sum, x) in sum.iter_mut().zip(own[*at % own.len()]) {
                            *sum += x * *level * *gain * self.volumes[0];
                        }
                    }
                }
                *at = (*at + 1) % song.len();
            }
            for voice in &mut self.voices {
                let (Some((i, at)), Some(effects)) = (voice.as_mut(), effects) else { continue };
                for (sum, x) in sum.iter_mut().zip(effects[*i][*at]) {
                    *sum += x * self.volumes[1];
                }
                *at += 1;
                if *at == effects[*i].len() {
                    *voice = None;
                }
            }
            *frame = duck(&mut self.gain, sum);
        }
        self.clock += out.len() as u64;
        open
    }

    fn start(&mut self, effect: Effect) {
        let Some(i) = self.shared.list.iter().position(|&e| e == effect) else { return };
        if self.clock < self.ready[i] {
            return;
        }
        self.ready[i] = self.clock + REPEAT;
        // 자리가 없으면 곧 끝날 것을 바꾼다. 긴 소리를 중간에 자르면 끊겨 들린다.
        let effects = self.shared.effects.get();
        let left = |&(i, at): &(usize, usize)| effects.map_or(1, |e| e[i].len() - at);
        let slot = self.voices.iter_mut().min_by_key(|v| v.as_ref().map_or(0, left));
        *slot.expect("자리는 늘 있다") = Some((i, 0));
    }
}

/// 게임이 쓰는 손잡이. 버리면 소리가 멎고 장치를 닫는다.
pub struct Sound {
    shared: Arc<Shared>,
    queue: Option<SyncSender<Effect>>,
    thread: Option<JoinHandle<()>>,
}

impl Sound {
    /// 소리 스레드를 만들 수 없으면 `None`. 장치는 나중에 연결해도 된다. 게임은 소리 없이 돈다.
    pub fn new() -> Option<Self> {
        let shared = Arc::new(Shared::new());
        let (queue, effects) = sync_channel(64);
        let mut mixer = Mixer::new(shared.clone(), effects);
        let thread = thread::Builder::new().name("sound".into()).spawn(move || {
            let mut output = Output::open();
            let mut block = [[0.0; 2]; BLOCK];
            while mixer.fill(&mut block) {
                // 이어폰을 뽑는 등 장치가 없으면 열릴 때까지 기다린다.
                while !output.as_mut().is_some_and(|o| o.write(&block)) {
                    thread::sleep(Duration::from_millis(500));
                    if !mixer.fill(&mut block) {
                        return;
                    }
                    if let Some(again) = Output::open() {
                        output = Some(again);
                    }
                }
            }
            // 뚝 끊기지 않게 마지막 조각을 줄이며 끝낸다.
            for (i, frame) in block.iter_mut().enumerate() {
                *frame = frame.map(|x| x * (1.0 - i as f32 / BLOCK as f32));
            }
            if let Some(mut output) = output {
                output.write(&block);
                output.finish();
            }
        });
        let thread = thread.ok()?;
        // 효과음은 따로 만들어 첫 곡이 기다리지 않게 한다.
        let effects = Arc::downgrade(&shared);
        thread::spawn(move || {
            let shared = effects.upgrade()?;
            shared.effects.get_or_init(|| shared.list.iter().map(|&e| render(e)).collect());
            Some(shared.loops.get_or_init(|| LAYERS.iter().map(|l| layer(l)).collect()).len())
        });
        // 게임이 끝나면 곡을 만들던 스레드도 하던 곡까지만 하고 멈춘다.
        let work = Arc::downgrade(&shared);
        thread::spawn(move || while work.upgrade().is_some_and(|shared| shared.prepare()) {});
        Some(Self { shared, queue: Some(queue), thread: Some(thread) })
    }

    pub fn play(&self, effect: Effect) {
        if let Some(queue) = &self.queue {
            // 밀려서 가득 찼으면 이미 늦은 소리이므로 버린다.
            _ = queue.try_send(effect);
        }
    }

    /// 같은 곡이면 그대로 이어지므로 틱마다 불러도 된다. 곡이 없으면 조용하고, `layers`는 `Track::Boss`에 얹을 악기의 수다.
    pub fn music(&self, track: Option<Track>, layers: usize) {
        self.shared.track.store(track.map_or(SONGS.len(), |t| t as usize), Relaxed);
        self.shared.layers.store(layers, Relaxed);
    }

    /// 0에서 1까지.
    pub fn volume(&self, music: f32, effects: f32) {
        for (volume, value) in self.shared.volumes.iter().zip([music, effects]) {
            volume.store(value.clamp(0.0, 1.0).to_bits(), Relaxed);
        }
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        self.queue = None;
        if let Some(thread) = self.thread.take() {
            _ = thread.join();
        }
    }
}

// ---- 장치 ----

/// ALSA로 내보낸다. 라이브러리가 없는 컴퓨터에서도 게임이 켜지도록 실행할 때 연다.
#[cfg(not(any(windows, target_os = "macos")))]
mod device {
    use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
    use std::ptr;

    use libloading::Library;

    use super::RATE;

    type Pcm = *mut c_void;

    pub struct Output {
        library: Library,
        pcm: Pcm,
        write: unsafe extern "C" fn(Pcm, *const [f32; 2], c_ulong) -> c_long,
        recover: unsafe extern "C" fn(Pcm, c_int, c_int) -> c_int,
    }

    impl Output {
        pub fn open() -> Option<Self> {
            // 안전: 이름과 형은 alsa/pcm.h의 선언과 같고, 함수는 `library`가 살아 있는 동안만 부른다.
            unsafe {
                let library = Library::new("libasound.so.2").ok()?;
                let open: unsafe extern "C" fn(*mut Pcm, *const c_char, c_int, c_int) -> c_int = *library.get(b"snd_pcm_open").ok()?;
                let set: unsafe extern "C" fn(Pcm, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int =
                    *library.get(b"snd_pcm_set_params").ok()?;
                let write = *library.get(b"snd_pcm_writei").ok()?;
                let recover = *library.get(b"snd_pcm_recover").ok()?;
                let mut pcm = ptr::null_mut();
                // 앞의 0은 재생, 뒤의 0은 자리가 날 때까지 기다리며 쓰기다.
                if open(&mut pcm, c"default".as_ptr(), 0, 0) < 0 {
                    return None;
                }
                let output = Self { library, pcm, write, recover };
                // 리틀 엔디언 f32(14), 좌우를 번갈아 쓰기(3), 늦어짐 100ms.
                // 소리 서버가 한 번에 43ms까지 가져가므로 50ms로는 조금만 밀려도 끊긴다.
                (set(pcm, 14, 3, 2, RATE as c_uint, 1, 100_000) >= 0).then_some(output)
            }
        }

        /// 장치가 사라졌으면 `false`.
        pub fn write(&mut self, mut block: &[[f32; 2]]) -> bool {
            while !block.is_empty() {
                // 안전: `block`은 좌우 한 쌍씩 `len`개이고 `pcm`은 열려 있다.
                let wrote = unsafe { (self.write)(self.pcm, block.as_ptr(), block.len() as c_ulong) };
                if wrote >= 0 {
                    block = &block[wrote as usize..];
                } else if unsafe { (self.recover)(self.pcm, wrote as c_int, 1) } < 0 {
                    return false;
                }
            }
            true
        }

        /// 넣어 둔 소리가 다 나올 때까지 기다린다.
        pub fn finish(self) {
            self.end(b"snd_pcm_drain");
        }

        fn end(&self, name: &[u8]) {
            // 안전: 두 함수 모두 `int (snd_pcm_t *)`이고 `pcm`은 아직 닫지 않았다.
            unsafe {
                if let Ok(end) = self.library.get::<unsafe extern "C" fn(Pcm) -> c_int>(name) {
                    end(self.pcm);
                }
            }
        }
    }

    impl Drop for Output {
        fn drop(&mut self) {
            self.end(b"snd_pcm_close");
        }
    }
}

/// AudioQueue로 내보낸다. 장치의 표본율이 다르거나 기본 출력이 바뀌어도 macOS가 맞춰 준다.
#[cfg(target_os = "macos")]
mod device {
    use std::ffi::c_void;
    use std::ptr::{NonNull, from_ref, null, null_mut};
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::thread::sleep;
    use std::time::Duration;

    use objc2_audio_toolbox::*;
    use objc2_core_audio_types::*;

    use super::{BLOCK, RATE};

    /// 미리 넣어 두는 조각 수. 100ms다.
    const BUFFERS: usize = 10;
    const BYTES: u32 = size_of::<[[f32; 2]; BLOCK]>() as u32;

    pub struct Output {
        queue: AudioQueueRef,
        /// 다 나와서 다시 채워도 되는 버퍼.
        free: Receiver<AudioQueueBufferRef>,
        /// `played`가 다른 스레드에서 주소로 찾아 쓰므로 `queue`를 닫을 때까지 둔다.
        _done: Box<Sender<AudioQueueBufferRef>>,
    }

    /// 버퍼 하나가 다 나오면 macOS가 자기 스레드에서 부른다.
    unsafe extern "C-unwind" fn played(done: *mut c_void, _: AudioQueueRef, buffer: AudioQueueBufferRef) {
        // 안전: `open`이 넘긴 주소이고, `Output`이 큐를 닫은 뒤에야 풀린다.
        _ = unsafe { &*done.cast::<Sender<AudioQueueBufferRef>>() }.send(buffer);
    }

    impl Output {
        pub fn open() -> Option<Self> {
            let mut format = AudioStreamBasicDescription {
                mSampleRate: RATE.into(),
                mFormatID: kAudioFormatLinearPCM,
                mFormatFlags: kAudioFormatFlagIsFloat | kAudioFormatFlagIsPacked,
                mBytesPerPacket: 8,
                mFramesPerPacket: 1,
                mBytesPerFrame: 8,
                mChannelsPerFrame: 2,
                mBitsPerChannel: 32,
                mReserved: 0,
            };
            let (done, free) = channel();
            let done = Box::new(done);
            let mut queue = null_mut();
            let user = from_ref(&*done).cast_mut().cast();
            // 안전: `format`과 `queue`는 부르는 동안 살아 있고, `done`은 상자에 담겨 옮겨지지 않는다.
            if unsafe { AudioQueueNewOutput(NonNull::from(&mut format), Some(played), user, None, None, 0, NonNull::from(&mut queue)) } != 0 {
                return None;
            }
            let mut output = Self { queue, free, _done: done };
            // 조용한 조각으로 채우고 시작해야 첫 소리부터 끊기지 않는다.
            for _ in 0..BUFFERS {
                let mut buffer = null_mut();
                // 안전: 큐는 열려 있고, 버퍼는 큐를 닫을 때 함께 풀린다.
                if unsafe { AudioQueueAllocateBuffer(queue, BYTES, NonNull::from(&mut buffer)) } != 0
                    || !output.put(buffer, &[[0.0; 2]; BLOCK])
                {
                    return None;
                }
            }
            // 안전: 큐는 열려 있고, 시각이 없으면 곧바로 시작한다.
            (unsafe { AudioQueueStart(queue, null()) } == 0).then_some(output)
        }

        /// `buffer`는 이 큐의 것이고 지금 큐에 들어 있지 않아야 한다.
        fn put(&mut self, buffer: AudioQueueBufferRef, block: &[[f32; 2]; BLOCK]) -> bool {
            // 안전: 버퍼는 `BYTES`만큼 잡았고, 큐에 넣기 전에는 macOS가 읽지 않는다.
            unsafe {
                (*buffer).mAudioData.cast().write(*block);
                (*buffer).mAudioDataByteSize = BYTES;
                AudioQueueEnqueueBuffer(self.queue, buffer, 0, null()) == 0
            }
        }

        /// 장치가 사라졌으면 `false`. 1초가 지나도 빈 버퍼가 없으면 사라진 것이다.
        pub fn write(&mut self, block: &[[f32; 2]; BLOCK]) -> bool {
            self.free.recv_timeout(Duration::from_secs(1)).is_ok_and(|buffer| self.put(buffer, block))
        }

        /// 넣어 둔 소리가 다 나올 때까지 기다린다.
        pub fn finish(self) {
            // 안전: 큐는 열려 있다. `false`는 넣어 둔 것을 다 내보낸 뒤에 멈추라는 뜻이다.
            unsafe { AudioQueueStop(self.queue, false) };
            for _ in 0..500 {
                let (mut running, mut size) = (0u32, size_of::<u32>() as u32);
                let data = NonNull::from(&mut running).cast();
                // 안전: 이 속성은 `u32` 하나이고, 두 값은 부르는 동안 살아 있다.
                let failed = unsafe { AudioQueueGetProperty(self.queue, kAudioQueueProperty_IsRunning, data, NonNull::from(&mut size)) } != 0;
                if failed || running == 0 {
                    break;
                }
                sleep(Duration::from_millis(2));
            }
        }
    }

    impl Drop for Output {
        fn drop(&mut self) {
            // 안전: `true`면 곧바로 멈추고 버퍼까지 푼다. 돌아온 뒤에는 `played`를 부르지 않는다.
            unsafe { AudioQueueDispose(self.queue, true) };
        }
    }
}

/// waveOut으로 내보낸다. 장치의 표본율이 달라도 윈도우가 맞춰 준다.
#[cfg(windows)]
mod device {
    use std::ptr::{addr_of, null_mut};
    use std::thread::sleep;
    use std::time::Duration;

    use windows_sys::Win32::Media::Audio::*;

    use super::{BLOCK, RATE};

    /// 미리 넣어 두는 조각 수. 100ms다.
    const BUFFERS: usize = 10;
    const HEADER: u32 = size_of::<WAVEHDR>() as u32;

    struct Buffer {
        header: WAVEHDR,
        data: [[f32; 2]; BLOCK],
    }

    pub struct Output {
        device: HWAVEOUT,
        /// 윈도우가 주소를 기억하므로 옮기지 않는다.
        buffers: Box<[Buffer; BUFFERS]>,
        next: usize,
    }

    impl Output {
        pub fn open() -> Option<Self> {
            // 3은 f32 표본이다.
            let format = WAVEFORMATEX {
                wFormatTag: 3,
                nChannels: 2,
                nSamplesPerSec: RATE as u32,
                nAvgBytesPerSec: RATE as u32 * 8,
                nBlockAlign: 8,
                wBitsPerSample: 32,
                cbSize: 0,
            };
            let mut device = null_mut();
            // 안전: `format`과 `device`는 부르는 동안 살아 있고, 되부름은 쓰지 않는다.
            if unsafe { waveOutOpen(&mut device, WAVE_MAPPER, &format, 0, 0, CALLBACK_NULL) } != 0 {
                return None;
            }
            let buffers = Box::new(std::array::from_fn(|_| Buffer { header: WAVEHDR::default(), data: [[0.0; 2]; BLOCK] }));
            let mut output = Self { device, buffers, next: 0 };
            for buffer in output.buffers.iter_mut() {
                buffer.header.lpData = buffer.data.as_mut_ptr().cast();
                buffer.header.dwBufferLength = BLOCK as u32 * 8;
                // 안전: 상자에 담긴 버퍼는 `drop`에서 되돌릴 때까지 옮겨지지 않는다.
                if unsafe { waveOutPrepareHeader(device, &mut buffer.header, HEADER) } != 0 {
                    return None;
                }
                buffer.header.dwFlags |= WHDR_DONE;
            }
            Some(output)
        }

        /// 버퍼가 다 나올 때까지 기다린다. 1초가 지나도 그대로면 장치가 사라진 것이다.
        fn wait(&self, i: usize) -> bool {
            let flags = addr_of!(self.buffers[i].header.dwFlags);
            (0..500).any(|_| {
                // 안전: 윈도우가 다른 스레드에서 바꾸는 값이라 매번 새로 읽는다. 머리표는 빈틈없이 채운 구조라 정렬을 믿지 않는다.
                let done = unsafe { flags.read_volatile() } & WHDR_DONE != 0;
                if !done {
                    sleep(Duration::from_millis(2));
                }
                done
            })
        }

        /// 장치가 사라졌으면 `false`.
        pub fn write(&mut self, block: &[[f32; 2]; BLOCK]) -> bool {
            if !self.wait(self.next) {
                return false;
            }
            let buffer = &mut self.buffers[self.next];
            self.next = (self.next + 1) % BUFFERS;
            buffer.data = *block;
            // 안전: 준비한 머리표이고, 다 나올 때까지 `wait`가 다시 쓰지 못하게 막는다.
            unsafe { waveOutWrite(self.device, &mut buffer.header, HEADER) == 0 }
        }

        /// 넣어 둔 소리가 다 나올 때까지 기다린다.
        pub fn finish(self) {
            (0..BUFFERS).all(|i| self.wait(i));
        }
    }

    impl Drop for Output {
        fn drop(&mut self) {
            // 안전: 되돌린 뒤에는 윈도우가 버퍼를 더 읽지 않으므로 그다음에 풀어도 된다.
            unsafe {
                waveOutReset(self.device);
                for buffer in self.buffers.iter_mut() {
                    waveOutUnprepareHeader(self.device, &mut buffer.header, HEADER);
                }
                waveOutClose(self.device);
            }
        }
    }
}

use device::Output;

#[cfg(test)]
mod tests {
    use super::*;

    /// 당목이 처음 종 기둥에 박히기 전에는 2층에서 어떤 신호와 곡에도 종소리가 없다.
    #[test]
    fn no_bell_before_he_is_stuck() {
        let all = plain();
        assert!(all.iter().any(|e| recipe(*e).1.iter().any(rings)));
        assert!(all.iter().all(|&e| effects().contains(&dull(e)) && !recipe(dull(e)).1.iter().any(rings)));
        let song = &SONGS[Track::Garden as usize];
        assert!([song.lead.0, song.counter.0].into_iter().chain(song.comps.iter().map(|c| c.0)).all(|v| ![BELL.partials, TOLL.partials].contains(&v.partials)));
    }

    const TRACKS: [Track; 9] = [
        Track::Title,
        Track::Hub,
        Track::Garden,
        Track::Clock,
        Track::Crystal,
        Track::Heart,
        Track::Boss,
        Track::Finale,
        Track::Ending,
    ];

    #[test]
    fn scores_fill_their_bars() {
        for (song, track) in SONGS.iter().zip(TRACKS) {
            for phrase in &song.phrases {
                let bars = phrase.chords.split('|').count();
                for line in [phrase.lead, phrase.counter].into_iter().filter(|l| !l.is_empty()) {
                    assert_eq!(line.split('|').count(), bars, "{track:?}");
                    for bar in line.split('|') {
                        assert_eq!(bar.split_whitespace().count(), song.bar, "{track:?}: {bar}");
                    }
                }
            }
        }
    }

    #[test]
    fn songs_are_whole_and_loop_without_a_click() {
        for (song, track) in SONGS.iter().zip(TRACKS) {
            let audio = song.render();
            let seconds = audio.len() as f32 / RATE;
            let expected = song.steps() as f32 * 30.0 / song.tempo;
            assert!((seconds - expected).abs() < 0.001 && (30.0..=75.0).contains(&seconds), "{track:?}: {seconds}초");
            let peak = audio.iter().flatten().map(|x| x.unsigned_abs()).max().unwrap() as f32 / i16::MAX as f32;
            assert!((0.2..1.0).contains(&peak), "{track:?}: {peak}");
            // 이음매는 곡 안의 다른 곳보다 거칠지 않다.
            let jump = |a: [i16; 2], b: [i16; 2]| (0..2).map(|side| a[side].abs_diff(b[side])).max();
            let mut jumps: Vec<_> = audio.windows(2).map(|w| jump(w[0], w[1])).collect();
            jumps.sort();
            let seam = jump(audio[audio.len() - 1], audio[0]);
            assert!(seam <= jumps[jumps.len() * 99 / 100], "{track:?}: {seam:?}");
        }
    }

    #[test]
    fn effects_are_short_and_audible() {
        for effect in effects() {
            let audio = render(effect);
            let peak = audio.iter().flatten().fold(0.0f32, |top, x| top.max(x.abs()));
            assert!(audio.iter().flatten().all(|x| x.is_finite()) && (0.2..=0.7).contains(&peak), "{effect:?}: {peak}");
            assert!(audio.len() < 3 * RATE as usize, "{effect:?}");
            for edge in [audio[0], audio[audio.len() - 1]] {
                assert!(edge.iter().all(|x| x.abs() < 0.02), "{effect:?}: {edge:?}");
            }
        }
        assert_eq!(EFFECTS.iter().filter(|e| matches!(e, Shoot(..))).count(), 2 * sim::rpg::WEAPONS.len());
    }

    fn mixer() -> (SyncSender<Effect>, Mixer) {
        let shared = Shared::new();
        shared.effects.get_or_init(|| shared.list.iter().map(|&e| render(e)).collect());
        for track in [Track::Title, Track::Boss] {
            shared.songs[track as usize].get_or_init(|| vec![[i16::MAX; 2]; 1000]);
        }
        let (queue, effects) = sync_channel(EFFECTS.len());
        (queue, Mixer::new(Arc::new(shared), effects))
    }

    #[test]
    fn mix_never_passes_one_and_fades_between_songs() {
        let (queue, mut mixer) = mixer();
        let mut block = [[0.0; 2]; BLOCK];
        mixer.shared.track.store(Track::Title as usize, Relaxed);
        for i in 0..300 {
            if i == 150 {
                mixer.shared.track.store(Track::Boss as usize, Relaxed);
            }
            EFFECTS.iter().for_each(|&e| queue.try_send(e).unwrap());
            assert!(mixer.fill(&mut block));
            assert!(block.iter().flatten().all(|x| x.abs() <= 1.0));
        }
        assert_eq!((mixer.decks[Track::Title as usize], mixer.decks[Track::Boss as usize].1), ((0, 0.0), 1.0));
        drop(queue);
        assert!(!mixer.fill(&mut block));
    }

    /// 얹는 악기는 곡의 두 마디에 꼭 맞고, 곡이 없으면 모두 금세 끊긴다.
    #[test]
    fn layers_join_the_boss_song_and_all_stop_at_once() {
        let song = &SONGS[Track::Boss as usize];
        assert!(song.tempo == 160.0 && song.steps().is_multiple_of(2 * song.bar));
        for notes in LAYERS {
            let audio = layer(notes);
            assert!(notes.iter().all(|n| n.at < 2.0 * song.bar as f32 * song.step()) && audio.iter().flatten().all(|x| x.abs() < 0.17));
        }
        let (_queue, mut mixer) = mixer();
        mixer.shared.loops.get_or_init(|| LAYERS.iter().map(|l| layer(l)).collect());
        let mut block = [[0.0; 2]; BLOCK];
        mixer.shared.track.store(Track::Boss as usize, Relaxed);
        mixer.shared.layers.store(2, Relaxed);
        (0..150).for_each(|_| _ = mixer.fill(&mut block));
        assert_eq!(mixer.layers, [1.0, 1.0, 0.0, 0.0]);
        mixer.shared.track.store(SONGS.len(), Relaxed);
        (0..40).for_each(|_| _ = mixer.fill(&mut block));
        assert!(block.iter().flatten().all(|&x| x == 0.0));
    }

    #[test]
    fn same_effect_waits_before_repeating() {
        let (queue, mut mixer) = mixer();
        let mut block = [[0.0; 2]; BLOCK];
        for expected in [1, 1, 1, 1, 2] {
            queue.try_send(Key).unwrap();
            queue.try_send(Key).unwrap();
            mixer.fill(&mut block);
            assert_eq!(mixer.voices.iter().flatten().count(), expected);
        }
    }

    #[test]
    fn long_effect_is_not_cut_by_many_short_ones() {
        let (queue, mut mixer) = mixer();
        let mut block = [[0.0; 2]; BLOCK];
        let long = EFFECTS.iter().position(|&e| e == Fanfare).unwrap();
        queue.try_send(Fanfare).unwrap();
        for _ in 0..100 {
            // 둘이 보스를 연타할 때 나는 소리들이다.
            [Shoot(0, 1), Shoot(1, 6), Spent(0), Hit, Weak, Coin(0), Hurt, Jump].into_iter().for_each(|e| queue.try_send(e).unwrap());
            mixer.fill(&mut block);
        }
        assert!(mixer.voices.iter().flatten().any(|&v| v == (long, 100 * BLOCK)));
    }

    #[test]
    fn overload_turns_down_without_bending_the_wave() {
        let mut gain = 1.0;
        let wave = |i: usize| 1.4 * (TAU * 220.0 * i as f32 / RATE).sin();
        let heard: Vec<_> = (0..24_000).map(|i| duck(&mut gain, [wave(i); 2])[0]).collect();
        let ratios = (12_000..24_000).filter(|&i| wave(i).abs() > 0.3).map(|i| heard[i] / wave(i));
        let (low, high) = ratios.fold((1.0f32, 0.0f32), |(low, high), r| (low.min(r), high.max(r)));
        assert!(high < 0.65 && low / high > 0.9, "{low} {high}");
    }
}
