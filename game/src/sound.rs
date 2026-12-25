//! 소리. 음악과 효과음을 시작할 때 계산해 만들고, 따로 도는 스레드에서 섞어 내보낸다.

use std::array::from_fn;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel};
use std::sync::{Arc, OnceLock};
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
    /// 공이 굴러가는 동안 되풀이한다.
    Rumble,
    /// 공이 곧 터진다.
    Wobble,
    Dash,
    /// `WEAPONS`의 번호.
    Shoot(usize),
    Pop,
    Hit,
    Weak,
    Hurt,
    Heal,
    Coin,
    Key,
    Buy,
    Save,
    LevelUp,
    Switch,
    Gate,
    Hook,
    Transform,
    /// 원소의 옷으로 갈아입는다. 원소를 벗으면 `None`이다.
    Element(Option<sim::rpg::Element>),
    Land,
    /// 어둠 속의 성문이 삐걱이며 열린다.
    Creak,
    /// 시작 화면에서 성으로 날아갈 때의 번개.
    Thunder,
    /// 말소리 한 음절. 1P, 2P, 상점 두더지, 원소 도둑, 보스, 공주 순서다.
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
    /// 기름이 터진다.
    Blast,
    /// 물줄기를 뿜는 동안 되풀이한다.
    Spray,
    /// 스킬의 원소를 바꾼다.
    Pick(Option<sim::rpg::Element>),
    /// 팻말이 떨어지는 휘파람.
    Whistle,
    /// 팻말을 친다. 칠수록 높아진다.
    Knock(usize),
}

use Effect::*;
use sim::rpg::Element::*;
use sim::spell::Spell;

const EFFECTS: [Effect; 77] = [
    Cast(Spell::Gust), Cast(Spell::Whirl), Cast(Spell::Pillar), Cast(Spell::Vine), Cast(Spell::Jet), Cast(Spell::Frost), Cast(Spell::Oil), Cast(Spell::Ember),
    Fizzle, Blast, Spray, Pick(None), Pick(Some(Wind)), Pick(Some(Water)), Pick(Some(Earth)), Pick(Some(Fire)),
    Jump, DoubleJump, Kick, Slip, Locked, Lull, Boot, Rumble, Wobble, Dash, Shoot(0), Shoot(1), Shoot(2), Shoot(3), Shoot(4), Shoot(5), Shoot(6), Shoot(7), Pop, Hit,
    Weak, Hurt, Heal, Coin, Key, Buy, Save, LevelUp, Switch, Gate, Hook, Transform, Land, Creak, Thunder, Talk(0), Talk(1), Talk(2),
    Talk(3), Talk(4), Talk(5), Select, BossAppear, Fanfare, Faint, Portal, Element(None), Element(Some(Earth)),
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

struct Voice {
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
    /// -1은 왼쪽, 1은 오른쪽.
    pan: f32,
}

const ONE: &[(f32, f32)] = &[(1.0, 1.0)];
const FLUTE: Voice = Voice { shape: Shape::Sine, partials: &[(1.0, 0.8), (2.0, 0.22), (3.0, 0.08)], attack: 0.03, decay: 0.3, sustain: 0.75, release: 0.12, vibrato: 0.004, tone: 9000.0, pan: 0.05 };
const REED: Voice = Voice { shape: Shape::Sine, partials: &[(1.0, 0.7), (3.0, 0.3), (5.0, 0.14), (7.0, 0.05)], attack: 0.015, decay: 0.2, sustain: 0.65, release: 0.07, vibrato: 0.002, tone: 8000.0, pan: -0.1 };
const CHIP: Voice = Voice { shape: Shape::Pulse(0.25), partials: ONE, attack: 0.004, decay: 0.15, sustain: 0.5, release: 0.06, vibrato: 0.003, tone: 5000.0, pan: 0.08 };
const TOY: Voice = Voice { shape: Shape::Pulse(0.12), partials: ONE, attack: 0.002, decay: 0.12, sustain: 0.15, release: 0.05, vibrato: 0.0, tone: 6000.0, pan: 0.1 };
const HORN: Voice = Voice { shape: Shape::Saw, partials: &[(1.0, 0.6), (1.003, 0.4)], attack: 0.025, decay: 0.2, sustain: 0.7, release: 0.1, vibrato: 0.003, tone: 2200.0, pan: -0.05 };
const STRINGS: Voice = Voice { shape: Shape::Saw, partials: &[(0.996, 0.5), (1.004, 0.5)], attack: 0.12, decay: 0.5, sustain: 0.8, release: 0.3, vibrato: 0.002, tone: 1600.0, pan: -0.3 };
const BELL: Voice = Voice { shape: Shape::Sine, partials: &[(1.0, 0.7), (2.76, 0.25), (5.4, 0.1)], attack: 0.002, decay: 0.45, sustain: 0.0, release: 0.7, vibrato: 0.0, tone: 14000.0, pan: 0.3 };
const PLUCK: Voice = Voice { shape: Shape::Triangle, partials: &[(1.0, 0.8), (2.0, 0.2)], attack: 0.002, decay: 0.13, sustain: 0.0, release: 0.15, vibrato: 0.0, tone: 7000.0, pan: -0.35 };
const BASS: Voice = Voice { shape: Shape::Triangle, partials: &[(1.0, 0.8), (2.0, 0.25)], attack: 0.005, decay: 0.35, sustain: 0.4, release: 0.05, vibrato: 0.0, tone: 2500.0, pan: 0.0 };
/// 두드리는 소리와 효과음의 바탕.
const DRUM: Voice = Voice { shape: Shape::Sine, partials: ONE, attack: 0.002, decay: 0.09, sustain: 0.0, release: 0.05, vibrato: 0.0, tone: 9000.0, pan: 0.0 };
const HISS: Voice = Voice { shape: Shape::Noise, partials: ONE, attack: 0.002, decay: 0.06, sustain: 0.0, release: 0.04, vibrato: 0.0, tone: 16000.0, pan: 0.2 };
const BLOOP: Voice = Voice { shape: Shape::Sine, partials: &[(1.0, 0.85), (2.0, 0.15)], attack: 0.004, decay: 0.3, sustain: 0.5, release: 0.04, vibrato: 0.0, tone: 9000.0, pan: 0.0 };
const SQUARE: Voice = Voice { shape: Shape::Pulse(0.5), partials: ONE, attack: 0.004, decay: 0.2, sustain: 0.5, release: 0.05, vibrato: 0.0, tone: 3500.0, pan: 0.0 };
const WIND: Voice = Voice { shape: Shape::Noise, partials: ONE, attack: 0.06, decay: 0.4, sustain: 0.5, release: 0.15, vibrato: 0.0, tone: 5000.0, pan: 0.0 };

/// 한 음. 시각과 길이는 초, 높이는 `from`에서 `to`까지 미끄러진다(Hz).
#[derive(Clone, Copy)]
struct Note {
    voice: &'static Voice,
    at: f32,
    len: f32,
    from: f32,
    to: f32,
    gain: f32,
}

/// 끝을 넘은 소리는 앞으로 돌아 이어지므로 되풀이할 때 끊기지 않는다.
fn strike(out: &mut [[f32; 2]], note: &Note) {
    let v = note.voice;
    let start = (note.at * RATE) as usize;
    let hold = note.len * RATE;
    let total = hold + v.release * RATE;
    let slide = (note.to / note.from).powf(1.0 / hold);
    let smooth = 1.0 - (-TAU * v.tone / RATE).exp();
    let sides = [((1.0 - v.pan) / 2.0).sqrt(), ((1.0 + v.pan) / 2.0).sqrt()];
    let mut seed = start as u32 | 1;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    for &(ratio, amount) in v.partials {
        // 높은 배음이 먼저 사라져야 종과 줄이 자연스럽다.
        let fall = (-ratio.max(1.0) / (v.decay * RATE)).exp();
        let (mut freq, mut phase, mut level, mut low) = (note.from * ratio, 0.0, 1.0, 0.0);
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
            low += (wave - low) * smooth;
            let gate = (t / (v.attack * RATE)).min(1.0) * ((total - t) / (v.release * RATE)).min(1.0);
            let sample = low * gate * (v.sustain + (1.0 - v.sustain) * level) * amount * note.gain;
            let slot = (start + i) % out.len();
            for (side, share) in out[slot].iter_mut().zip(sides) {
                *side += sample * share;
            }
        }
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
    /// 메아리가 돌아오는 칸 수와 크기.
    echo: (f32, f32),
}

const fn kick(gain: f32, pattern: &'static str) -> Beat {
    Beat { voice: &DRUM, from: 150.0, to: 48.0, gain, pattern }
}

const fn snare(gain: f32, pattern: &'static str) -> Beat {
    Beat { voice: &HISS, from: 9000.0, to: 5000.0, gain, pattern }
}

const fn hat(gain: f32, pattern: &'static str) -> Beat {
    Beat { voice: &HAT, from: 40000.0, to: 40000.0, gain, pattern }
}

const fn wood(hz: f32, gain: f32, pattern: &'static str) -> Beat {
    Beat { voice: &WOOD, from: hz * 1.1, to: hz, gain, pattern }
}

const fn timpani(gain: f32, pattern: &'static str) -> Beat {
    Beat { voice: &TIMPANI, from: 98.0, to: 80.0, gain, pattern }
}

const HAT: Voice = Voice { decay: 0.02, release: 0.02, tone: 20000.0, pan: -0.25, ..HISS };
const WOOD: Voice = Voice { decay: 0.025, partials: &[(1.0, 0.7), (2.6, 0.3)], pan: 0.35, ..DRUM };
const TIMPANI: Voice = Voice { decay: 0.3, release: 0.35, partials: &[(1.0, 0.8), (1.5, 0.3)], ..DRUM };

/// 으뜸음에서 5도를 뛰고 6도에 닿았다 내려오는 첫 마디가 이 성의 주제다. 끝판과 끝 장면에 다시 나온다.
static SONGS: [Song; 9] = [
    // 시작 화면: 햇볕 드는 성을 처음 바라본다.
    Song {
        tempo: 104.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "G | D | Em | C | G | Bm | C | D",
                lead: "g4 d5 c5 d5 e5 - b4 - | a4 - - b4 a4 - f#4 - | g4 b4 a4 b4 d5 - g4 - | e4 - - - . . g4 a4 |
                       b4 d5 c5 d5 g5 - d5 - | f#5 - e5 d5 b4 - - . | c5 e5 d5 c5 b4 - a4 g4 | a4 - - - . . d4 f#4",
                counter: "",
                drums: false,
            };
            let b = Phrase {
                chords: "Em | Bm | C | G | Am | G | C D | G",
                lead: "g5 - f#5 e5 b4 - e5 - | d5 - f#5 - d5 - b4 - | c5 - d5 e5 g5 - e5 - | d5 - - - b4 - g4 - |
                       a4 c5 b4 c5 e5 - c5 - | b4 - d5 - g5 - - f#5 | e5 - g5 - f#5 - d5 - | g5 - - - - - . .",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                counter: "b4 - - - g4 - - - | f#4 - - - d4 - - - | e4 - - - b4 - - - | g4 - - - c5 - - - |
                          d5 - - - b4 - - - | b4 - - - f#4 - - - | g4 - - - e4 - - - | f#4 - - - a4 - - -",
                drums: true,
                ..a
            };
            [a, b, last]
        },
        lead: (&FLUTE, 0.5),
        counter: (&STRINGS, 0.3),
        comps: &[(&BELL, 0.16, "1.2.3.2."), (&STRINGS, 0.07, "x-------")],
        bass: (0.4, "1---5---"),
        beats: &[kick(0.4, "x.....x."), hat(0.1, "..x...x.")],
        echo: (3.0, 0.25),
    },
    // 성의 안뜰: 산책하듯 느긋하게.
    Song {
        tempo: 112.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "F | Dm | Bb | C | F | Am | Gm C | F",
                lead: "c5 - a4 c5 f5 - e5 d5 | d5 - a4 - f4 - . a4 | bb4 - d5 bb4 f5 - d5 - | e5 - c5 - g4 - . . |
                       a4 - c5 a4 f4 - a4 c5 | e5 - - d5 c5 - a4 - | bb4 - a4 g4 c5 - bb4 g4 | a4 - f4 - . . . .",
                counter: "",
                drums: true,
            };
            let b = Phrase {
                chords: "Bb | F | Gm | Dm | Bb | F | G7 | C7",
                lead: "d5 f5 . d5 bb4 - . . | c5 f5 . c5 a4 - . . | bb4 d5 g5 - f5 - d5 - | f5 - e5 d5 a4 - - . |
                       d5 f5 . d5 bb5 - . a5 | a5 - f5 - c5 - f5 - | d5 - g5 f5 d5 - b4 - | c5 - - - e5 - g4 -",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                counter: "f4 - - - a4 - - - | f4 - d4 - a4 - - - | d4 - - - bb4 - - - | g4 - - - e4 - - - |
                          c4 - - - f4 - - - | c5 - - - e4 - - - | d4 - - - e4 - - - | c4 - - - . . . .",
                ..a
            };
            [a, b, last]
        },
        lead: (&REED, 0.5),
        counter: (&FLUTE, 0.32),
        comps: &[(&PLUCK, 0.2, "..x...x."), (&BELL, 0.07, "....3.4.")],
        bass: (0.45, "1.-.5.-."),
        beats: &[kick(0.4, "x...x..."), snare(0.13, "..x...x...x...xx"), hat(0.08, "x.xxx.xx")],
        echo: (2.0, 0.15),
    },
    // 바람의 정원: 바람을 등지고 달린다.
    Song {
        tempo: 138.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "D | A | Bm | G | D | A | G | A",
                lead: "f#5 - d5 f#5 a5 - f#5 d5 | e5 - c#5 - a4 - . a4 | b4 d5 . b4 f#5 - d5 - | g5 - f#5 e5 d5 - b4 - |
                       a4 d5 . f#5 a5 - - . | b5 a5 - e5 c#5 - e5 - | d5 - g5 - b5 - a5 g5 | a5 - - - . . a4 c#5",
                counter: "",
                drums: true,
            };
            let b = Phrase {
                chords: "G | D | Em | Bm | C | G | A | A",
                lead: "b5 - - a5 g5 - d5 - | f#5 - - e5 d5 - a4 - | g5 - f#5 e5 b4 - e5 - | f#5 - d5 - b4 - - . |
                       e5 - g5 - c6 - b5 g5 | b5 - g5 d5 b4 - d5 - | c#5 - e5 - a5 - g5 e5 | a5 - - - - - . .",
                counter: "d5 - - - b4 - - - | a4 - - - f#4 - - - | b4 - - - g4 - - - | d5 - - - - - - - |
                          g4 - - - e5 - - - | d5 - - - g4 - - - | a4 - - - c#5 - - - | e5 - - - c#5 - a4 -",
                drums: true,
            };
            let last = Phrase {
                chords: "D | A | Bm | G | D | A | G A | D",
                lead: "f#5 - d5 f#5 a5 - f#5 d5 | e5 - c#5 - a4 - . a4 | b4 d5 . b4 f#5 - d5 - | g5 - f#5 e5 d5 - b4 - |
                       a4 d5 . f#5 a5 - - . | b5 a5 - e5 c#5 - e5 - | d5 - g5 b5 a5 - c#5 e5 | d5 - - - . . a4 d5",
                counter: "d5 - - - c#5 - d5 - | c#5 - - - e5 - - - | d5 - - - f#4 - - - | b4 - - - g4 - - - |
                          f#4 - a4 - d5 - - - | e5 - - - a4 - - - | b4 - - - c#5 - - - | a4 - - - . . . .",
                drums: true,
            };
            [a, b, last]
        },
        lead: (&CHIP, 0.42),
        counter: (&FLUTE, 0.3),
        comps: &[(&PLUCK, 0.2, "1232123212321234"), (&STRINGS, 0.06, "x-------")],
        bass: (0.45, "1.5.8.5."),
        beats: &[kick(0.5, "x...x.x."), snare(0.2, "..x...x...x...x...x...x...x..xx"), hat(0.09, "xxxxxxxx")],
        echo: (3.0, 0.18),
    },
    // 태엽 탑: 똑딱거리는 톱니 사이로 까치발을 든다.
    Song {
        tempo: 126.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "Am | Am | D | D | F | G | Am | E",
                lead: "a4 . e5 . a4 . e5 d5 | c5 . b4 . a4 - . . | a4 . f#5 . a4 . f#5 e5 | d5 . c5 . a4 - . . |
                       c5 . f5 . a5 . f5 . | b4 . d5 . g5 . d5 . | c5 b4 a4 b4 c5 d5 e5 . | g#4 . b4 . e5 - . .",
                counter: "",
                drums: true,
            };
            let b = Phrase {
                chords: "C | G | Dm | Am | F | C | Dm | E",
                lead: "g5 - e5 . c5 . e5 . | d5 - b4 . g4 . b4 . | f5 - d5 . a4 . d5 . | e5 - - - c5 - . . |
                       a5 - f5 . c5 . f5 . | g5 - e5 . c5 . g4 . | f5 e5 d5 . f5 e5 d5 . | e5 - g#5 - b5 - . .",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                counter: "c4 - - - e4 - - - | a4 - - - - - g4 - | f#4 - - - a4 - - - | d4 - - - f#4 - - - |
                          a4 - - - c5 - - - | b4 - - - d5 - - - | c5 - - - e4 - - - | b4 - - - g#4 - - -",
                ..a
            };
            [a, b, last]
        },
        lead: (&TOY, 0.55),
        counter: (&REED, 0.3),
        comps: &[(&PLUCK, 0.22, "1.3.2.3."), (&BELL, 0.08, ".......4")],
        bass: (0.45, "1...5..."),
        beats: &[
            wood(1900.0, 0.18, "x...x..."),
            wood(1300.0, 0.18, "..x...x."),
            kick(0.4, "x..x...."),
            snare(0.1, "....x......xx.xx"),
        ],
        echo: (1.0, 0.2),
    },
    // 수정 온실: 유리와 물방울의 느린 왈츠.
    Song {
        tempo: 120.0,
        bar: 6,
        phrases: {
            let a = Phrase {
                chords: "E | F# | E | B | C#m | A | F#m | B",
                lead: "b4 - e5 - g#5 - | a#5 - - - f#5 - | g#5 - b5 - e5 - | f#5 - - - - . |
                       e5 - g#5 - c#6 - | b5 - a5 - e5 - | a5 - g#5 f#5 c#5 - | d#5 - f#5 - b4 -",
                counter: "",
                drums: false,
            };
            let b = Phrase {
                chords: "A | E | F#m | C#m | A | E | F#m | B",
                lead: "c#5 e5 a5 - - e5 | b4 e5 g#5 - - e5 | a4 c#5 f#5 - - g#5 | g#5 - - - e5 - |
                       c#5 e5 a5 - c#6 - | b5 - g#5 - e5 - | a5 g#5 f#5 - c#5 - | f#5 - - - - -",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                chords: "E | F# | E | B | C#m | A | B | E",
                lead: "b4 - e5 - g#5 - | a#5 - - - f#5 - | g#5 - b5 - e5 - | f#5 - - - - . |
                       e5 - g#5 - c#6 - | b5 - a5 - e5 - | a5 - f#5 - d#5 - | e5 - - - . .",
                counter: "g#4 - - - - - | f#4 - - - a#4 - | b4 - - - - - | d#5 - - - b4 - |
                          g#4 - - - e4 - | c#5 - - - a4 - | f#4 - - - b4 - | g#4 - - - - -",
                drums: true,
            };
            [a, b, last]
        },
        lead: (&BELL, 0.6),
        counter: (&FLUTE, 0.34),
        comps: &[(&STRINGS, 0.09, "x-----"), (&PLUCK, 0.13, ".32343")],
        bass: (0.4, "1-----"),
        beats: &[wood(2600.0, 0.1, "..x.x."), hat(0.07, "x..x..")],
        echo: (3.0, 0.38),
    },
    // 성의 심장: 끝을 앞둔 묵직한 행진. 태엽과 수정 소리가 섞인다.
    Song {
        tempo: 120.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "Cm | Ab | Eb | Bb | Cm | Fm | Ab | G",
                lead: "g4 - c5 - d5 - eb5 - | c5 - - - - - bb4 ab4 | bb4 - eb5 - f5 - g5 - | f5 - - - d5 - - . |
                       g5 - - f5 eb5 - c5 - | ab5 - - g5 f5 - c5 - | eb5 - d5 - c5 - ab4 - | b4 - - - d5 - g4 -",
                counter: "",
                drums: true,
            };
            let b = Phrase {
                chords: "Ab | Bb | Eb | Cm | Fm | Bb | G | G",
                lead: "c5 - eb5 - ab5 - - g5 | f5 - - eb5 d5 - bb4 - | g5 - - - bb5 - g5 - | eb5 - - - c5 - g4 - |
                       ab4 - c5 - f5 - - eb5 | d5 - f5 - bb5 - ab5 - | g5 - - - f5 - d5 - | b4 - - - - - . .",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                counter: "eb4 - - - g4 - - - | ab4 - - - eb4 - - - | g4 - - - bb4 - - - | bb4 - - - f4 - - - |
                          c5 - - - g4 - - - | c5 - - - ab4 - - - | c5 - - - eb4 - - - | d4 - - - g4 - b4 -",
                ..a
            };
            [a, b, last]
        },
        lead: (&HORN, 0.5),
        counter: (&REED, 0.3),
        comps: &[(&BELL, 0.11, "12343234"), (&STRINGS, 0.1, "x-------")],
        bass: (0.45, "1..11.5."),
        beats: &[timpani(0.35, "x.....xx"), wood(1900.0, 0.12, "x...x..."), wood(1300.0, 0.12, "..x...x."), snare(0.13, "....x...")],
        echo: (3.0, 0.25),
    },
    // 보스: 겁주지만 장난스럽다.
    Song {
        tempo: 160.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "Em | Em | C | D | Em | Em | Am | B7",
                lead: "e5 . e5 g5 . f#5 e5 . | b4 . e5 . bb4 . b4 . | c5 . e5 . g5 . e5 c5 | d5 . f#5 . a5 - - . |
                       e5 . e5 g5 . b5 g5 . | f#5 . e5 . b4 - - . | c5 . a4 c5 e5 . c5 e5 | d#5 - f#5 - b5 - a5 f#5",
                counter: "",
                drums: true,
            };
            let b = Phrase {
                chords: "C | D | Em | Em | C | D | B7 | B7",
                lead: "g5 - - - e5 - c5 - | a5 - - - f#5 - d5 - | b5 - - a5 g5 - e5 - | g5 - f#5 - e5 - - . |
                       c6 - - - g5 - e5 - | d6 - - - a5 - f#5 - | b5 - d#6 - f#5 - a5 - | b5 . b5 . b5 b5 b5 .",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                counter: "b4 - - - g4 - - - | g4 - - - e4 - - - | g4 - - - c5 - - - | a4 - - - d5 - - - |
                          g4 - - - e5 - - - | b4 - - - g4 - - - | a4 - - - e4 - - - | f#4 - - - d#5 - - -",
                ..a
            };
            [a, b, last]
        },
        lead: (&CHIP, 0.45),
        counter: (&HORN, 0.32),
        comps: &[(&PLUCK, 0.2, "x..x..x."), (&STRINGS, 0.07, "x-------")],
        bass: (0.5, "11811181"),
        beats: &[kick(0.55, "x...x.x."), snare(0.24, "..x...x...x...x...x...x...x.xxxx"), hat(0.1, "x.xxx.xx"), timpani(0.3, "x...............")],
        echo: (3.0, 0.14),
    },
    // 마지막 결전: 시작 화면의 주제가 힘차게 돌아온다.
    Song {
        tempo: 150.0,
        bar: 8,
        phrases: {
            let a = Phrase {
                chords: "C | G | Am | F | C | Em | F | G",
                lead: "c5 g5 f5 g5 a5 - e5 - | d5 - - e5 d5 - b4 - | c5 e5 d5 e5 a5 - e5 - | f5 - - e5 c5 - a4 - |
                       e5 g5 f5 g5 c6 - g5 - | b5 - a5 g5 e5 - - . | a5 - f5 a5 c6 - a5 - | b5 - - - g5 - d5 -",
                counter: "",
                drums: true,
            };
            let b = Phrase {
                chords: "F | G | Em | Am | F | G | Ab | Bb",
                lead: "a5 - - g5 f5 - c5 - | b5 - - a5 g5 - d5 - | g5 - e5 g5 b5 - g5 - | a5 - - - e5 - c5 - |
                       a5 - - g5 f5 - a5 - | b5 - d6 - b5 - g5 - | c6 - - - ab5 - eb5 - | d6 - - - bb5 - f5 -",
                counter: "",
                drums: true,
            };
            let last = Phrase {
                counter: "e4 - - - c5 - - - | b4 - - - g4 - - - | a4 - - - c5 - - - | a4 - - - f4 - - - |
                          g4 - - - e5 - - - | g4 - - - b4 - - - | c5 - - - f5 - - - | d5 - - - b4 - - -",
                ..a
            };
            [a, b, last]
        },
        lead: (&HORN, 0.5),
        counter: (&FLUTE, 0.38),
        comps: &[(&TOY, 0.12, "1232123212321234"), (&STRINGS, 0.08, "x-------"), (&BELL, 0.08, "4...3...")],
        bass: (0.45, "1.151.58"),
        beats: &[kick(0.5, "x..xx..."), snare(0.22, "..x...x...x...x...x...x...x..xxx"), hat(0.09, "xxxxxxxx"), timpani(0.35, "x.............xx")],
        echo: (3.0, 0.18),
    },
    // 끝 장면: 같은 주제가 왈츠가 되어 집으로 데려다준다.
    Song {
        tempo: 100.0,
        bar: 6,
        phrases: {
            let a = Phrase {
                chords: "G | Em | C | D | G | Bm | C D | G",
                lead: "g4 - d5 - c5 d5 | e5 - - - b4 - | c5 - e5 - d5 c5 | a4 - - - - . |
                       b4 - d5 - c5 d5 | f#5 - - - d5 - | e5 - c5 d5 - f#4 | g4 - - - . .",
                counter: "",
                drums: false,
            };
            let b = Phrase {
                chords: "C | G | Am | Em | C | G | Am | D",
                lead: "e5 - g5 - e5 - | d5 - - - b4 - | c5 - e5 - c5 - | b4 - - - g4 - |
                       c5 - e5 - g5 - | b5 - - - g5 - | a5 - e5 - c5 - | d5 - - - f#5 -",
                counter: "g4 - - - c5 - | b4 - - - g4 - | a4 - - - e4 - | g4 - - - e4 - |
                          e4 - - - c5 - | d5 - - - b4 - | c5 - - - a4 - | a4 - - - d4 -",
                drums: true,
            };
            let last = Phrase {
                counter: "b4 - - - g4 - | g4 - - - e4 - | e4 - - - g4 - | f#4 - - - d4 - |
                          g4 - - - b4 - | d4 - - - f#4 - | g4 - - f#4 - - | d4 - - - - -",
                drums: true,
                ..a
            };
            [a, b, last]
        },
        lead: (&FLUTE, 0.5),
        counter: (&REED, 0.26),
        comps: &[(&BELL, 0.16, "1.2.3."), (&PLUCK, 0.14, "..x.x."), (&STRINGS, 0.08, "x-----")],
        bass: (0.4, "1-----"),
        beats: &[kick(0.3, "x....."), hat(0.07, "..x.x.")],
        echo: (2.0, 0.25),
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
        let mut dry = vec![[0.0; 2]; (self.steps() as f32 * self.step() * RATE) as usize];
        self.notes().iter().for_each(|note| strike(&mut dry, note));
        // 두 바퀴 돌려 첫머리에도 끝에서 넘어온 메아리가 남게 한다. 좌우를 바꿔 가며 돌아온다.
        let (back, amount) = (dry.len() - (self.echo.0 * self.step() * RATE) as usize, self.echo.1);
        let mut wet = dry.clone();
        for i in (0..dry.len()).chain(0..dry.len()) {
            let [left, right] = wet[(i + back) % dry.len()];
            wet[i] = [dry[i][0] + right * amount, dry[i][1] + left * amount];
        }
        // 곡마다 악기 수가 달라도 비슷한 크기로 들리게 맞춘다.
        let power = wet.iter().flatten().map(|x| x * x).sum::<f32>() / (wet.len() * 2) as f32;
        let gain = LOUDNESS / power.sqrt();
        wet.into_iter().map(|frame| frame.map(|x| (limit(x * gain) * i16::MAX as f32) as i16)).collect()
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
        Jump => (0.28, vec![n(&SQUARE, 0.0, 0.13, 300.0, 640.0, 0.6), n(&BLOOP, 0.0, 0.13, 300.0, 640.0, 0.6)]),
        DoubleJump => (0.34, vec![n(&SQUARE, 0.0, 0.12, 460.0, 980.0, 0.5), n(&BLOOP, 0.05, 0.14, 700.0, 1500.0, 0.7)]),
        Kick => (0.34, vec![n(&WOOD, 0.0, 0.04, 620.0, 420.0, 1.0), n(&HISS, 0.0, 0.05, 7000.0, 3000.0, 0.4), n(&BLOOP, 0.02, 0.12, 420.0, 900.0, 0.7)]),
        Slip => (0.2, vec![n(&WOOD, 0.0, 0.03, 1100.0, 900.0, 0.8), n(&HISS, 0.01, 0.06, 5000.0, 2500.0, 0.4)]),
        Locked => (0.2, vec![n(&WIND, 0.0, 0.25, 1800.0, 900.0, 1.0)]),
        Lull => {
            let mut notes = tune(&BELL, 0.08, 0.5, "e6 c6 g5 - -");
            notes.extend([n(&BLOOP, 0.0, 0.22, 260.0, 720.0, 0.9), n(&FLUTE, 0.16, 0.3, 523.0, 392.0, 0.4)]);
            (0.4, notes)
        }
        Boot => (0.4, vec![n(&DRUM, 0.0, 0.08, 240.0, 90.0, 1.0), n(&BLOOP, 0.0, 0.14, 240.0, 620.0, 0.9)]),
        Rumble => (0.2, vec![n(&DRUM, 0.0, 0.09, 95.0, 70.0, 1.0), n(&BLOOP, 0.0, 0.08, 150.0, 210.0, 0.5)]),
        Wobble => (0.2, vec![n(&BLOOP, 0.0, 0.1, 620.0, 540.0, 0.8), n(&BLOOP, 0.1, 0.1, 540.0, 640.0, 0.6)]),
        Dash => (0.38, vec![n(&WIND, 0.0, 0.16, 2500.0, 14000.0, 1.0), n(&SQUARE, 0.0, 0.1, 240.0, 420.0, 0.25)]),
        Shoot(weapon) => {
            let notes = match weapon {
                1 => [0.0, 0.03, 0.06].map(|at| n(&BLOOP, at, 0.05, 520.0 + at * 3000.0, 1050.0 + at * 3000.0, 0.8)).to_vec(),
                2 => vec![n(&BLOOP, 0.0, 0.16, 170.0, 420.0, 1.0), n(&BLOOP, 0.03, 0.1, 340.0, 700.0, 0.4)],
                3 => vec![n(&BLOOP, 0.0, 0.05, 400.0, 760.0, 1.0), n(&BLOOP, 0.06, 0.05, 760.0, 400.0, 0.7)],
                4 => vec![n(&BLOOP, 0.0, 0.05, 700.0, 1200.0, 0.7), n(&BELL, 0.03, 0.06, 1760.0, 1760.0, 0.6)],
                5 => vec![n(&WIND, 0.0, 0.14, 1800.0, 9000.0, 1.0), n(&BLOOP, 0.0, 0.1, 380.0, 800.0, 0.5)],
                6 => vec![n(&SQUARE, 0.0, 0.05, 220.0, 440.0, 0.6), n(&SQUARE, 0.05, 0.08, 440.0, 220.0, 0.6)],
                7 => vec![n(&BLOOP, 0.0, 0.1, 260.0, 390.0, 1.0), n(&DRUM, 0.0, 0.05, 700.0, 350.0, 0.5)],
                _ => vec![n(&BLOOP, 0.0, 0.07, 440.0, 950.0, 1.0)],
            };
            (0.3, notes)
        }
        Pop => (0.35, vec![n(&BLOOP, 0.0, 0.035, 800.0, 2100.0, 1.0), n(&HISS, 0.02, 0.02, 20000.0, 20000.0, 0.5)]),
        Hit => (0.45, vec![n(&SQUARE, 0.0, 0.07, 330.0, 130.0, 0.6), n(&HISS, 0.0, 0.05, 9000.0, 4000.0, 0.7)]),
        Weak => {
            let mut notes = tune(&BELL, 0.05, 0.6, "d6 a6 d7");
            notes.extend([n(&SQUARE, 0.0, 0.12, 440.0, 110.0, 0.7), n(&HISS, 0.0, 0.1, 14000.0, 4000.0, 0.8)]);
            (0.55, notes)
        }
        Hurt => {
            let cry = [n(&SQUARE, 0.0, 0.09, 520.0, 300.0, 0.7), n(&SQUARE, 0.09, 0.16, 400.0, 150.0, 0.7)];
            (0.5, [&cry[..], &[n(&HISS, 0.0, 0.06, 7000.0, 3000.0, 0.5)]].concat())
        }
        Heal => (0.4, tune(&BELL, 0.07, 0.7, "e5 a5 c#6 e6 -")),
        Coin => (0.35, tune(&BELL, 0.05, 0.7, "g6 b6 d7 -")),
        Key => (0.45, tune(&BELL, 0.09, 0.7, "e5 b5 a5 b5 c#6 - g#6 - -")),
        Buy => {
            let mut notes = tune(&BELL, 0.07, 0.7, ". c6 g6 e6 c7 -");
            notes.extend([n(&HISS, 0.0, 0.03, 20000.0, 20000.0, 0.6), n(&WOOD, 0.0, 0.03, 1500.0, 1400.0, 0.6)]);
            (0.4, notes)
        }
        Save => {
            let mut notes = tune(&FLUTE, 0.14, 0.5, "f5 g5 c6 - -");
            notes.extend(tune(&BELL, 0.14, 0.4, ". a5 f6 a6 -"));
            (0.4, notes)
        }
        LevelUp => {
            let mut notes = tune(&CHIP, 0.075, 0.6, "c5 e5 g5 e5 a5 c6 e6 - - g6 - - -");
            notes.extend(tune(&BELL, 0.075, 0.4, "c6 . e6 . g6 . c7 . . e7 - - -"));
            (0.5, notes)
        }
        Switch => {
            let click = [n(&WOOD, 0.0, 0.03, 900.0, 850.0, 1.0), n(&WOOD, 0.07, 0.03, 1400.0, 1350.0, 0.9)];
            (0.45, [&click[..], &[n(&BELL, 0.08, 0.1, 1175.0, 1175.0, 0.4)]].concat())
        }
        Gate => {
            let slide = [n(&WIND, 0.0, 0.55, 500.0, 260.0, 1.0), n(&SQUARE, 0.0, 0.5, 55.0, 75.0, 0.25)];
            (0.5, [&slide[..], &[n(&TIMPANI, 0.55, 0.1, 110.0, 55.0, 1.2)]].concat())
        }
        Hook => {
            let zip = [n(&CHIP, 0.0, 0.12, 500.0, 1900.0, 0.5), n(&HISS, 0.0, 0.1, 6000.0, 20000.0, 0.3)];
            (0.4, [&zip[..], &[n(&BELL, 0.12, 0.05, 1568.0, 1568.0, 0.6)]].concat())
        }
        Transform => {
            let mut notes = tune(&BELL, 0.04, 0.5, "d5 a5 b5 e6 f#6 a6 b6 e7 -");
            notes.extend([n(&WIND, 0.0, 0.3, 2000.0, 16000.0, 0.5), n(&BLOOP, 0.0, 0.3, 300.0, 1200.0, 0.4)]);
            (0.45, notes)
        }
        Element(element) => {
            // 앞의 0.6초는 빛이 차오르고, 새 옷이 나타나는 0.65초쯤에 화음이 터진다.
            let (climb, chord, own) = match element {
                None => return (0.35, [tune(&BELL, 0.09, 0.5, "c6 g5 e5 c5 -"), vec![n(&WIND, 0.0, 0.5, 6000.0, 1500.0, 0.3)]].concat()),
                Some(Earth) => ("c4 e4 g4 c5 e5 g5 a5 b5", ["c4", "g4", "e5", "c6"], vec![
                    n(&TIMPANI, 0.0, 0.2, 70.0, 55.0, 1.1), n(&TIMPANI, 0.3, 0.2, 80.0, 60.0, 1.0), n(&TIMPANI, 0.66, 0.4, 98.0, 49.0, 1.6),
                    n(&WIND, 0.0, 0.6, 180.0, 420.0, 1.0), n(&WOOD, 0.45, 0.04, 500.0, 420.0, 0.7), n(&WOOD, 0.55, 0.04, 700.0, 600.0, 0.7),
                ]),
                Some(Wind) => ("d5 f#5 a5 d6 e6 f#6 a6 b6", ["d5", "a5", "f#6", "d7"], vec![
                    n(&WIND, 0.0, 0.6, 900.0, 14000.0, 1.0), n(&WIND, 0.62, 0.7, 12000.0, 1500.0, 0.8), n(&FLUTE, 0.1, 0.5, 440.0, 1175.0, 0.4),
                ]),
                Some(Fire) => ("e4 g#4 b4 e5 f#5 g#5 b5 d#6", ["e4", "b4", "g#5", "e6"], vec![
                    n(&WIND, 0.0, 0.65, 250.0, 5000.0, 1.0), n(&HISS, 0.64, 0.3, 9000.0, 1200.0, 0.9), n(&TIMPANI, 0.64, 0.3, 120.0, 50.0, 1.4),
                    n(&HISS, 0.15, 0.03, 9000.0, 5000.0, 0.5), n(&HISS, 0.27, 0.03, 12000.0, 6000.0, 0.5), n(&HISS, 0.42, 0.03, 8000.0, 5000.0, 0.5),
                ]),
                Some(Water) => ("f5 a5 c6 f6 g6 a6 c7 e7", ["f4", "c5", "a5", "f6"], vec![
                    n(&BLOOP, 0.0, 0.08, 300.0, 900.0, 0.7), n(&BLOOP, 0.16, 0.08, 400.0, 1200.0, 0.7), n(&BLOOP, 0.34, 0.08, 350.0, 1100.0, 0.7),
                    n(&BLOOP, 0.5, 0.1, 500.0, 1700.0, 0.7), n(&WIND, 0.6, 0.7, 7000.0, 900.0, 0.9),
                ]),
            };
            let mut notes = tune(&BELL, 0.08, 0.45, climb);
            notes.extend(own);
            for (i, note) in chord.into_iter().enumerate() {
                let held = format!("{note} - - -");
                for (voice, gain) in [(&HORN, 0.3), (&STRINGS, 0.25), (&BELL, 0.4)] {
                    // 낮은 음부터 살짝 굴려 울린다.
                    notes.extend(tune(voice, 0.17, gain, &held).into_iter().map(|n| Note { at: n.at + 0.65 + i as f32 * 0.03, ..n }));
                }
            }
            (0.5, notes)
        }
        Land => (0.3, vec![n(&DRUM, 0.0, 0.07, 170.0, 70.0, 1.0), n(&HISS, 0.0, 0.03, 4000.0, 2000.0, 0.4)]),
        Creak => {
            // 녹슨 경첩이 걸렸다 미끄러지기를 되풀이하고, 밑에서 돌 문턱이 끌린다.
            let mut notes: Vec<_> = (0..11).map(|i| {
                let i = i as f32;
                let high = 190.0 + 46.0 * (i * 1.9).sin() + 9.0 * i;
                n(&REED, 0.02 + i * 0.062 + 0.018 * (i * 2.7).sin(), 0.05, high, high * 1.16, 0.45)
            }).collect();
            notes.extend([n(&TIMPANI, 0.0, 0.25, 92.0, 48.0, 1.2), n(&WOOD, 0.0, 0.05, 300.0, 210.0, 0.6), n(&WIND, 0.05, 0.95, 260.0, 620.0, 0.9), n(&TIMPANI, 0.72, 0.4, 60.0, 34.0, 0.9)]);
            (0.55, notes)
        }
        Thunder => (0.6, vec![
            n(&HISS, 0.0, 0.14, 7000.0, 900.0, 0.6), n(&WIND, 0.04, 1.9, 700.0, 90.0, 1.4),
            n(&TIMPANI, 0.06, 0.9, 64.0, 33.0, 1.3), n(&TIMPANI, 0.42, 0.8, 52.0, 30.0, 0.9), n(&TIMPANI, 0.95, 0.9, 46.0, 28.0, 0.6),
        ]),
        Talk(who) => {
            let notes = match who {
                0 => vec![n(&REED, 0.0, 0.045, 480.0, 540.0, 1.0)],
                1 => vec![n(&FLUTE, 0.0, 0.045, 720.0, 640.0, 1.0)],
                2 => vec![n(&REED, 0.0, 0.06, 210.0, 180.0, 1.0)],
                3 => vec![n(&HISS, 0.0, 0.05, 3000.0, 5000.0, 0.4), n(&SQUARE, 0.0, 0.05, 330.0, 290.0, 0.8)],
                5 => vec![n(&FLUTE, 0.0, 0.05, 880.0, 990.0, 0.9)],
                _ => vec![n(&HORN, 0.0, 0.07, 130.0, 105.0, 1.0)],
            };
            (0.25, notes)
        }
        Select => (0.3, vec![n(&WOOD, 0.0, 0.03, 1000.0, 1000.0, 0.7), n(&BELL, 0.0, 0.04, 1319.0, 1319.0, 0.5)]),
        BossAppear => {
            let mut notes = tune(&HORN, 0.16, 0.6, "e3 . e3 g3 - f3 - e3 - - -");
            notes.extend(tune(&HORN, 0.16, 0.4, "b3 . b3 c#4 - c4 - bb3 - - -"));
            notes.extend([0.0, 0.32, 0.48, 1.12].map(|at| n(&TIMPANI, at, 0.15, 98.0, 78.0, 1.0)));
            (0.65, notes)
        }
        Fanfare => {
            // 성의 주제를 짧게 외친다.
            let mut notes = tune(&HORN, 0.13, 0.6, "c5 . g5 f5 g5 - a5 - e5 g5 c6 - - - -");
            notes.extend(tune(&HORN, 0.13, 0.4, "e4 . e5 d5 e5 - f5 - c5 d5 g5 - - - -"));
            notes.extend(tune(&BELL, 0.13, 0.3, ". . . . . . . . . . c6 e6 g6 c7 -"));
            notes.extend([0.0, 0.52, 0.78, 1.3].map(|at| n(&TIMPANI, at, 0.15, 98.0, 80.0, 0.8)));
            (0.6, notes)
        }
        Faint => {
            let mut notes = tune(&REED, 0.14, 0.7, "a5 - e5 f5 d5 -");
            notes.push(n(&REED, 0.84, 0.5, 440.0, 200.0, 0.7));
            (0.45, notes)
        }
        Portal => {
            let mut notes = tune(&BELL, 0.08, 0.5, "g5 b5 d6 f#6 e6 g6 b6 d7 - -");
            notes.push(n(&WIND, 0.0, 0.8, 1200.0, 12000.0, 0.6));
            (0.45, notes)
        }
        Cast(spell) => match spell {
            Spell::Gust => (0.42, vec![n(&WIND, 0.0, 0.28, 900.0, 7000.0, 1.2), n(&FLUTE, 0.0, 0.14, 330.0, 740.0, 0.35)]),
            Spell::Whirl => (0.4, vec![n(&WIND, 0.0, 0.5, 500.0, 5200.0, 1.0), n(&FLUTE, 0.04, 0.12, 440.0, 660.0, 0.3), n(&FLUTE, 0.18, 0.2, 587.0, 988.0, 0.3)]),
            Spell::Pillar => (0.5, vec![n(&TIMPANI, 0.0, 0.3, 58.0, 82.0, 1.5), n(&HISS, 0.0, 0.25, 700.0, 300.0, 0.6), n(&WOOD, 0.22, 0.05, 260.0, 150.0, 1.0)]),
            Spell::Vine => (0.4, [0.0, 0.07, 0.14, 0.21].map(|at| n(&PLUCK, at, 0.12, 196.0 + at * 1400.0, 262.0 + at * 1500.0, 0.6)).to_vec()),
            Spell::Jet => (0.35, vec![n(&HISS, 0.0, 0.16, 1200.0, 5200.0, 0.8), n(&BLOOP, 0.0, 0.1, 300.0, 820.0, 0.6)]),
            Spell::Frost => (0.38, [tune(&BELL, 0.05, 0.4, "e7 b6 g#6 -"), vec![n(&HISS, 0.0, 0.2, 14000.0, 5000.0, 0.5)]].concat()),
            Spell::Oil => (0.42, vec![n(&BLOOP, 0.0, 0.1, 220.0, 130.0, 1.0), n(&BLOOP, 0.28, 0.12, 180.0, 90.0, 1.0)]),
            Spell::Ember => (0.4, vec![n(&WIND, 0.0, 0.22, 400.0, 4200.0, 1.0), n(&HISS, 0.02, 0.12, 7000.0, 2200.0, 0.6)]),
        },
        Fizzle => (0.22, vec![n(&HISS, 0.0, 0.1, 1800.0, 500.0, 0.6), n(&BLOOP, 0.02, 0.1, 260.0, 150.0, 0.6)]),
        Blast => (0.62, vec![n(&TIMPANI, 0.0, 0.5, 92.0, 38.0, 1.8), n(&HISS, 0.0, 0.35, 5000.0, 400.0, 1.0), n(&WIND, 0.03, 0.5, 2600.0, 200.0, 0.8)]),
        Spray => (0.22, vec![n(&HISS, 0.0, 0.15, 3600.0, 3000.0, 0.6)]),
        Pick(element) => {
            let (note, high) = match element {
                None => (523.0, 659.0),
                Some(Wind) => (587.0, 880.0),
                Some(Water) => (698.0, 1047.0),
                Some(Earth) => (392.0, 523.0),
                Some(Fire) => (494.0, 740.0),
            };
            (0.25, vec![n(&BELL, 0.0, 0.08, note, note, 0.7), n(&BELL, 0.06, 0.16, high, high, 0.7)])
        }
        Whistle => (0.35, vec![n(&FLUTE, 0.0, 1.4, 1760.0, 440.0, 0.8)]),
        Knock(step) => {
            let pitch = 523.0 * [1.0, 1.125, 1.25, 1.333, 1.5, 1.667, 1.875, 2.0, 2.25][step];
            (0.4, vec![n(&WOOD, 0.0, 0.05, 700.0, 450.0, 1.0), n(&BELL, 0.0, 0.3, pitch, pitch, 0.8)])
        }
    }
}

fn render(effect: Effect) -> Vec<[f32; 2]> {
    let (peak, notes) = recipe(effect);
    let end = notes.iter().map(|n| n.at + n.len + n.voice.release).fold(0.0, f32::max);
    let mut out = vec![[0.0; 2]; (end * RATE) as usize + 1];
    notes.iter().for_each(|note| strike(&mut out, note));
    let top = out.iter().flatten().fold(0.0f32, |top, x| top.max(x.abs()));
    out.iter_mut().flatten().for_each(|x| *x *= peak / top);
    out
}

// ---- 섞기 ----

/// 게임과 소리 스레드가 함께 보는 값.
struct Shared {
    /// 듣고 싶은 곡의 번호. 아직 고르지 않았으면 `SONGS`의 길이다.
    track: AtomicUsize,
    /// 음악과 효과음의 크기. `f32`의 비트로 담는다.
    volumes: [AtomicU32; 2],
    songs: [OnceLock<Vec<[i16; 2]>>; SONGS.len()],
    effects: OnceLock<[Vec<[f32; 2]>; EFFECTS.len()]>,
}

impl Shared {
    fn new() -> Self {
        Self {
            track: AtomicUsize::new(SONGS.len()),
            volumes: from_fn(|_| AtomicU32::new(1.0f32.to_bits())),
            songs: from_fn(|_| OnceLock::new()),
            effects: OnceLock::new(),
        }
    }

    /// 효과음과 지금 필요한 곡을 먼저 만든다. 다 만들었으면 `false`.
    fn prepare(&self) -> bool {
        self.effects.get_or_init(|| EFFECTS.map(render));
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
    /// 울리고 있는 효과음과 읽는 자리.
    voices: [Option<(usize, usize)>; VOICES],
    clock: u64,
    /// 효과음마다 다시 울릴 수 있는 때.
    ready: [u64; EFFECTS.len()],
    volumes: [f32; 2],
    /// 넘치지 않게 줄인 크기.
    gain: f32,
}

impl Mixer {
    fn new(shared: Arc<Shared>, queue: Receiver<Effect>) -> Self {
        Self {
            shared,
            queue,
            decks: [(0, 0.0); SONGS.len()],
            voices: [None; VOICES],
            clock: 0,
            ready: [0; EFFECTS.len()],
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
        for frame in out.iter_mut() {
            // 크기를 바꿀 때 튀는 소리가 나지 않게 조금씩 옮긴다.
            for (volume, target) in self.volumes.iter_mut().zip(targets) {
                *volume += (target - *volume) * 0.002;
            }
            let mut sum = [0.0; 2];
            for (i, (at, gain)) in self.decks.iter_mut().enumerate() {
                let Some(song) = self.shared.songs[i].get() else { continue };
                let change = 1.0 / (FADE * RATE);
                *gain = (*gain + if i == wanted { change } else { -change }).clamp(0.0, 1.0);
                if *gain == 0.0 {
                    *at = 0;
                    continue;
                }
                for (sum, x) in sum.iter_mut().zip(song[*at]) {
                    *sum += x as f32 / i16::MAX as f32 * *gain * self.volumes[0];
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
        let Some(i) = EFFECTS.iter().position(|&e| e == effect) else { return };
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

    /// 같은 곡이면 그대로 이어지므로 틱마다 불러도 된다.
    pub fn music(&self, track: Track) {
        self.shared.track.store(track as usize, Relaxed);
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
            assert!((seconds - expected).abs() < 0.001 && (30.0..=60.0).contains(&seconds), "{track:?}: {seconds}초");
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
        for effect in EFFECTS {
            let audio = render(effect);
            let peak = audio.iter().flatten().fold(0.0f32, |top, x| top.max(x.abs()));
            assert!(audio.iter().flatten().all(|x| x.is_finite()) && (0.2..=0.7).contains(&peak), "{effect:?}: {peak}");
            assert!(audio.len() < 3 * RATE as usize, "{effect:?}");
            for edge in [audio[0], audio[audio.len() - 1]] {
                assert!(edge.iter().all(|x| x.abs() < 0.02), "{effect:?}: {edge:?}");
            }
        }
        assert_eq!(EFFECTS.iter().filter(|e| matches!(e, Shoot(_))).count(), sim::rpg::WEAPONS.len());
    }

    fn mixer() -> (SyncSender<Effect>, Mixer) {
        let shared = Shared::new();
        shared.effects.get_or_init(|| EFFECTS.map(render));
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
            [Shoot(1), Shoot(6), Pop, Hit, Weak, Coin, Hurt, Jump].into_iter().for_each(|e| queue.try_send(e).unwrap());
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
