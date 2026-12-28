//! 부딪치는 순간의 무게. 규칙은 그대로 두고 화면을 잠깐 멈추고 흔들며 패드를 울린다.
//!
//! 세기는 `weigh`와 `felt` 두 곳에서만 정한다. 그림은 `fx.rs`가, 소리는 `effects`가 맡는다.

use gilrs::ff::{BaseEffect, BaseEffectType, Effect, EffectBuilder, Repeat, Replay, Ticks};
use gilrs::{GamepadId, Gilrs};
use glam::Vec3;
use sim::camera::Pose;
use sim::rpg::{Element, Event};
use sim::{DT, Input, State, World};

use crate::Before;

/// 한 번의 부딪침.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Blow {
    /// 멈칫하는 틱.
    pub stop: u32,
    /// 14m 떨어진 눈이 흔들리는 폭(m).
    pub shake: f32,
    /// 패드가 우는 세기(0~1)와 틱.
    pub buzz: (f32, u32),
}

const fn blow(stop: u32, shake: f32, buzz: f32, ticks: u32) -> Option<Blow> {
    Some(Blow { stop, shake, buzz: (buzz, ticks) })
}

/// 규칙이 알린 일의 무게. 자주 일어나는 것은 가볍게 둔다.
fn weigh(event: Event) -> Option<Blow> {
    match event {
        Event::Damage(_) => blow(2, 0.05, 0.25, 4),
        Event::Weak(_) => blow(4, 0.13, 0.5, 6),
        Event::Guarded => blow(0, 0.03, 0.2, 2),
        Event::Broken | Event::Downed => blow(8, 0.32, 0.9, 18),
        Event::Fanfare => blow(14, 0.45, 1.0, 36),
        Event::Hurt(_) => blow(4, 0.2, 0.8, 12),
        Event::Blast => blow(4, 0.3, 0.9, 16),
        Event::Crash(size) => Some(Blow { stop: 0, shake: (0.06 + size * 0.08).min(0.25), buzz: (0.5, 9) }),
        Event::Kick => blow(2, 0.05, 0.5, 5),
        Event::Knock(_) => blow(3, 0.07, 0.5, 6),
        Event::Prize(..) | Event::LevelUp | Event::Learned(_) => blow(0, 0.0, 0.4, 14),
        Event::Secret => blow(0, 0.1, 0.4, 16),
        Event::Cast(_) | Event::Uncork => blow(0, 0.0, 0.3, 5),
        Event::Saved => blow(0, 0.0, 0.35, 9),
        Event::Heal(_) => blow(0, 0.0, 0.2, 8),
        Event::Shatter { .. } => blow(5, 0.26, 0.85, 12),
        Event::Unseal { element: Element::Fire, .. } => blow(4, 0.2, 0.7, 14),
        Event::Unseal { .. } => blow(0, 0.1, 0.45, 12),
        Event::Struck => blow(2, 0.0, 0.35, 6),
        Event::Heave => blow(0, 0.0, 0.3, 5),
        Event::Thud(_) => blow(0, 0.08, 0.5, 7),
        Event::Pick => blow(0, 0.0, 0.15, 2),
        Event::Slip | Event::Fizzle | Event::Locked(_) => blow(0, 0.0, 0.15, 3),
        Event::Cue(_) | Event::Pop(_) | Event::Bought | Event::Sleep | Event::Whistle => None,
    }
}

/// 문이 끝까지 가서 멎을 때의 무게.
const STOPPED: Blow = Blow { stop: 0, shake: 0.13, buzz: (0.5, 8) };

/// 이보다 빠르게(m/s) 떨어지면 무릎이 꺾인다.
const HEAVY: f32 = 19.0;

/// 몸이 스스로 느끼는 것. 그 사람의 화면과 패드에만 온다.
fn felt(old: &sim::Player, new: &sim::Player) -> Option<Blow> {
    let landed = new.ground.is_some() && old.ground.is_none();
    if new.state != State::Active {
        (old.state == State::Active).then_some(Blow { stop: 6, shake: 0.2, buzz: (0.7, 30) })
    } else if old.pounding && landed {
        blow(4, 0.24, 0.8, 10)
    } else if landed && old.vel.y < -HEAVY {
        blow(0, 0.09, 0.45, 6)
    } else if landed && old.vel.y < -6.0 {
        blow(0, 0.0, 0.12, 2)
    } else if new.kick > old.kick {
        blow(0, 0.04, 0.35, 4)
    } else if new.dash > old.dash {
        blow(0, 0.0, 0.35, 5)
    } else if new.flip > old.flip {
        blow(0, 0.0, 0.15, 3)
    } else {
        None
    }
}

/// 이보다 가까우면 온전히 흔들리고, 먼 쪽에서는 흔들리지 않는다(m).
const NEAR: f32 = 9.0;
const FAR: f32 = 34.0;
/// 한 번 흔들리는 틱과 1초에 떨리는 빠르기.
const SHAKING: u32 = 20;
const SPEED: f32 = 78.0;
/// 여럿이 겹쳐도 이보다 크게 흔들리지 않는다.
const MOST: f32 = 0.5;
/// 가벼운 멈칫은 이만큼 쉬었다가 다시 온다. 둘이 쉬지 않고 쏘아도 놀이가 느려지지 않는다.
const REST: u32 = 24;
const LIGHT: u32 = 3;

struct Jolt {
    /// 없으면 `who`의 화면에서만 흔들린다.
    at: Option<Vec3>,
    who: usize,
    shake: f32,
    age: u32,
}

#[derive(Default)]
pub struct Punch {
    /// 앞으로 멈춰 있을 틱.
    stop: u32,
    /// 마지막으로 멈칫한 뒤의 틱.
    since: u32,
    /// 방금의 틱을 건너뛰었다. 화면도 두 틱 사이를 오가지 않는다.
    pub still: bool,
    jolts: Vec<Jolt>,
    /// 멈춘 사이에 눌린 버튼. 다음 틱에 넘겨 짧게 누른 것도 놓치지 않는다.
    kept: [Input; 2],
    /// 우는 패드. 놓으면 그친다.
    buzz: [Option<Effect>; 2],
    buzzing: [(f32, u32); 2],
}

impl Punch {
    /// 이번 틱을 건너뛸지. 건너뛰면 눌린 버튼만 적어 둔다.
    pub fn hold(&mut self, now: [Input; 2]) -> bool {
        self.still = self.stop > 0;
        self.since += 1;
        self.jolts.iter_mut().for_each(|j| j.age += 1);
        self.jolts.retain(|j| j.age < SHAKING);
        self.buzzing.iter_mut().for_each(|b| b.1 = b.1.saturating_sub(1));
        if self.still {
            self.stop -= 1;
            self.kept = [0, 1].map(|i| press(self.kept[i], now[i]));
        }
        self.still
    }

    /// 멈춘 사이에 눌린 것을 얹은 입력.
    pub fn after(&mut self, now: [Input; 2]) -> [Input; 2] {
        let kept = std::mem::take(&mut self.kept);
        [0, 1].map(|i| press(now[i], kept[i]))
    }

    /// 층이나 방이 바뀌면 남은 흔들림을 버린다.
    pub fn clear(&mut self) {
        (self.stop, self.still) = (0, false);
        self.jolts.clear();
    }

    /// 이번 틱에 일어난 일을 느낀다. 돌려주는 것은 사람마다 울릴 세기와 틱이다. `calm`이면 화면은 그대로 두고 패드만 울린다.
    pub(crate) fn feel(&mut self, before: &Before, world: &World, calm: bool) -> [Option<(f32, u32)>; 2] {
        let mut buzz = [None; 2];
        if world.place() != before.place {
            return buzz;
        }
        let mut stop = 0;
        let near = |at: Vec3| world.players.iter().flatten().map(|p| p.pos.distance(at)).fold(f32::MAX, f32::min);
        let mut ring = |i: usize, (much, ticks): (f32, u32)| {
            if much > 0.04 && buzz[i].is_none_or(|b: (f32, u32)| b.0 < much) {
                buzz[i] = Some((much, ticks));
            }
        };
        // 문은 규칙을 멈춘 연출에서도 멎는다. 그때는 둘 다 그 문을 보고 있다. 여럿이 함께 멎어도 한 번만 흔든다.
        if let Some(at) = before.stops(world).min_by(|a, b| near(*a).total_cmp(&near(*b))) {
            self.jolts.push(Jolt { at: Some(at), who: 0, shake: STOPPED.shake, age: 0 });
            for (i, p) in world.players.iter().enumerate() {
                let much = if world.paused() { 1.0 } else { p.as_ref().map_or(0.0, |p| fade(p.pos.distance(at))) };
                ring(i, (STOPPED.buzz.0 * much, STOPPED.buzz.1));
            }
        }
        if world.tick == before.tick {
            self.jolts.retain(|j| j.shake > 0.0 && !calm);
            return buzz;
        }
        let bodies = world.players.iter().map(|p| p.as_ref());
        for notice in world.notices.iter().filter(|n| n.tick + n.event.late() == world.tick) {
            let Some(blow) = weigh(notice.event) else { continue };
            // 다친 것은 다친 사람만 크게 느낀다.
            let own = matches!(notice.event, Event::Hurt(_) | Event::Pick | Event::Heal(_) | Event::Locked(_) | Event::Slip | Event::Cast(_) | Event::Heave);
            let away = |i: usize| world.players[i].as_ref().map_or(f32::MAX, |p| p.pos.distance(notice.pos));
            let whose = usize::from(away(1) < away(0));
            stop = stop.max(if away(whose) < FAR { blow.stop } else { 0 });
            self.jolts.push(Jolt { at: (!own).then_some(notice.pos), who: whose, shake: blow.shake, age: 0 });
            for i in 0..2 {
                if !own || i == whose {
                    ring(i, (blow.buzz.0 * fade(away(i)), blow.buzz.1));
                }
            }
        }
        for (i, (old, new)) in before.players.iter().zip(bodies).enumerate() {
            let Some(blow) = old.as_ref().zip(new).and_then(|(old, new)| felt(old, new)) else { continue };
            stop = stop.max(blow.stop);
            self.jolts.push(Jolt { at: None, who: i, shake: blow.shake, age: 0 });
            ring(i, blow.buzz);
        }
        self.jolts.retain(|j| j.shake > 0.0 && !calm);
        if !calm && !world.paused() && (stop > LIGHT || self.since > REST) && stop > 0 {
            (self.stop, self.since) = (stop, 0);
        }
        buzz
    }

    /// 흔들린 화면. `share`면 둘이 한 화면을 본다. `t`는 두 틱 사이의 위치다.
    pub fn shaken(&self, pose: Pose, (i, share): (usize, bool), body: Option<Vec3>, t: f32) -> Pose {
        let far = pose.eye.distance(pose.target);
        let mut off = Vec3::ZERO;
        for (n, j) in self.jolts.iter().enumerate() {
            let away = |at: Vec3| at.distance(pose.target).min(body.map_or(f32::MAX, |b| b.distance(at)));
            let much = match j.at {
                Some(at) => j.shake * fade(away(at)),
                None if share || j.who == i => j.shake,
                None => 0.0,
            };
            let age = j.age as f32 + t;
            let left = (1.0 - age / SHAKING as f32).max(0.0).powi(2);
            let beat = age * DT * SPEED;
            // 처음에는 아래로 덜컥 내려앉고, 그다음은 옆으로도 떤다.
            off += Vec3::new((beat * 0.83 + n as f32).sin() * 0.6, -(beat + 0.9).sin(), 0.0) * much * left;
        }
        // 멀리서 보는 화면도 같은 만큼 흔들려 보인다.
        let off = off.clamp_length_max(MOST) * (far / 14.0).clamp(0.4, 3.0);
        let look = (pose.target - pose.eye).normalize_or(Vec3::NEG_Z);
        let right = look.cross(pose.up()).normalize_or(Vec3::X);
        let off = right * off.x + right.cross(look) * off.y;
        // 눈을 조금만 옮기고 바라보는 곳을 더 옮겨, 좁은 데서 눈이 벽을 뚫지 않게 한다.
        Pose { eye: pose.eye + off * 0.4, target: pose.target + off, ..pose }
    }

    /// 패드를 울린다. 더 세게 울고 있으면 그대로 둔다. 떨지 못하는 패드에서는 아무 일도 없다.
    pub fn buzz(&mut self, i: usize, pad: GamepadId, pads: Option<&mut Gilrs>, (much, ticks): (f32, u32)) {
        let Some(pads) = pads else { return };
        if self.buzzing[i].1 > 0 && self.buzzing[i].0 > much {
            return;
        }
        let long = Ticks::from_ms((ticks * 1000 / 60).max(50));
        let magnitude = (much.min(1.0) * f32::from(u16::MAX)) as u16;
        let part = |kind| BaseEffect { kind, scheduling: Replay { play_for: long, ..Default::default() }, envelope: Default::default() };
        // 가벼운 것은 잔떨림만, 무거운 것은 묵직한 쪽도 울린다.
        let mut effect = EffectBuilder::new();
        effect.add_effect(part(BaseEffectType::Weak { magnitude }));
        if much > 0.3 {
            effect.add_effect(part(BaseEffectType::Strong { magnitude }));
        }
        let effect = effect.repeat(Repeat::For(long)).gamepads(&[pad]).finish(pads).ok();
        if effect.as_ref().is_some_and(|e| e.play().is_ok()) {
            (self.buzz[i], self.buzzing[i]) = (effect, (much, ticks));
        }
    }
}

/// 거리에 따라 남는 세기.
fn fade(away: f32) -> f32 {
    ((FAR - away) / (FAR - NEAR)).clamp(0.0, 1.0)
}

/// `now`에 `more`에서 눌린 버튼을 얹는다. 스틱과 둘러보기는 `now`의 것이다.
fn press(now: Input, more: Input) -> Input {
    Input {
        center: now.center || more.center,
        jump: now.jump || more.jump,
        roll: now.roll || more.roll,
        attack: now.attack || more.attack,
        special: now.special || more.special,
        dash: now.dash || more.dash,
        swap: now.swap || more.swap,
        menu: now.menu || more.menu,
        spell: now.spell || more.spell,
        other: now.other || more.other,
        next: now.next || more.next,
        pick: now.pick.or(more.pick),
        ..now
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::level::Level;
    use sim::rpg::Notice;

    fn after(event: Event, calm: bool) -> (Punch, [Option<(f32, u32)>; 2]) {
        let mut world = World::new(Level::greybox());
        world.join(0);
        let before = Before::of(&world);
        world.tick += 1;
        let pos = world.players[0].as_ref().unwrap().pos;
        world.notices = vec![Notice { event, pos, tick: world.tick }];
        let mut punch = Punch { since: 999, ..Default::default() };
        let buzz = punch.feel(&before, &world, calm);
        (punch, buzz)
    }

    /// 무거운 일은 정한 틱만큼만 멈추고, 그 사이에 잠깐 누른 버튼을 다음 틱에 넘긴다.
    #[test]
    fn a_stop_ends_and_keeps_the_buttons() {
        let (mut punch, buzz) = after(Event::Broken, false);
        assert!(buzz[0].is_some() && buzz[1].is_none());
        let tap = Input { jump: true, ..Input::IDLE };
        let held = (0..60).take_while(|n| punch.hold([if *n == 1 { tap } else { Input::IDLE }; 2])).count();
        assert_eq!(held, 8);
        assert!(punch.after([Input::IDLE; 2])[0].jump);
        assert!(!punch.after([Input::IDLE; 2])[0].jump);
    }

    /// 흔들림은 1초 안에 멎고 정한 폭을 넘지 않으며, 흔들림이 적은 설정에서는 멈추지도 흔들리지도 않는다.
    #[test]
    fn a_shake_settles_and_calm_is_still() {
        let pose = Pose::new(Vec3::new(0.0, 6.0, 12.0), Vec3::ZERO);
        let (mut punch, _) = after(Event::Fanfare, false);
        let off = |p: &Punch| p.shaken(pose, (0, true), Some(Vec3::ZERO), 0.5).target.length();
        punch.jolts.iter_mut().for_each(|j| j.at = Some(Vec3::ZERO));
        assert!(off(&punch) > 0.02);
        for _ in 0..60 {
            assert!(off(&punch) <= MOST * 3.0);
            punch.hold([Input::IDLE; 2]);
        }
        assert_eq!(off(&punch), 0.0);
        let (mut calm, buzz) = after(Event::Fanfare, true);
        assert!(!calm.hold([Input::IDLE; 2]) && off(&calm) == 0.0 && buzz[0].is_some());
    }

    /// 쉬지 않고 맞혀도 놀이의 1할 넘게 멈추지 않는다.
    #[test]
    fn steady_fire_does_not_slow_the_game() {
        let mut world = World::new(Level::greybox());
        world.join(0);
        let mut punch = Punch::default();
        let mut held = 0;
        for n in 0..600 {
            if punch.hold([Input::IDLE; 2]) {
                held += 1;
                continue;
            }
            let before = Before::of(&world);
            world.tick += 1;
            if n % 8 == 0 {
                world.notices = vec![Notice { event: Event::Damage(5.0), pos: world.players[0].as_ref().unwrap().pos, tick: world.tick }];
            }
            punch.feel(&before, &world, false);
        }
        assert!(held > 0 && held <= 60, "{held}");
    }
}
