//! 1층 보스 너새의 모습과 자세. 모형과 뼈대는 블렌더에서 구운 `assets/neosae.glb` 하나이고, 원점은 발바닥에서 1.8 위다.

use glam::Vec3;
use sim::DT;
use sim::boss::Boss;
use sim::castle::Place;
use sim::garden::{CLIMB, SWEEP, act};
use sim::garden::nest::{BUNDLE, CUT, FELL};

use crate::neosae_moves::{self as moves, act as strike};
use crate::puppet::{Hands, Look, Moves, Stage};
use crate::render::{DRY, PLAIN};
use crate::shapes::Shape::{self, *};

pub const BODY: [Shape; 5] = [NeosaeHead, Neosae, NeosaeWings, NeosaeNeedle, NeosaeReel];

/// `moves::fall`에서 두 발이 땅을 떠나기 전의 끝, 뒷걸음을 다 디딘 때, 엉덩이가 땅에 닿는 때, 다 주저앉은 때, 일어나기 시작하는 때.
const ROOTED: f32 = 7.0;
const STEPPED: f32 = 22.0;
pub const SEATED: f32 = 41.0;
const DOWN: f32 = 46.0;
const RISE: f32 = 147.0;
/// 주저앉은 몸을 맞는 자리 쪽으로 당기는 거리.
pub const AHEAD: f32 = 0.5;

/// 지금의 몸짓. 바뀌면 앞의 자세에서 섞어 넘어간다.
#[derive(Clone, Copy, PartialEq)]
pub enum Way {
    /// 싸우지 않거나, 졌거나, 아직 제 자세가 없는 동작.
    Calm,
    Stand,
    Tiles,
    Daze,
    Fall,
    /// 그물을 던지고 당긴다.
    Net,
    /// 두 날개로 바람을 일으킨다.
    Wind,
    /// 높은 데로 떠오르거나 자리를 잡는다.
    Hover,
    /// 엎드려 낮게 가로지른다.
    Swoop,
    /// 높이 가로지르며 기와를 던진다.
    Drop,
    /// 높이 떠서 노려 던진다.
    Pelt,
}

pub fn way(b: &Boss) -> Way {
    match b.act {
        _ if b.kind != Place::Roof || !b.awake => Way::Calm,
        _ if b.dazed > 0 && b.level == FELL => Way::Fall,
        _ if b.hp <= 0.0 => Way::Calm,
        act::SEEDS => Way::Tiles,
        act::DRIFT if b.dazed > 0 => Way::Daze,
        act::DRIFT => Way::Stand,
        BUNDLE => Way::Net,
        act::GALE => Way::Wind,
        act::SWOOP if b.ticks <= 30 => Way::Hover,
        act::SWOOP => Way::Swoop,
        act::BOMBER | act::ACE if b.ticks < CLIMB => Way::Hover,
        act::BOMBER => Way::Drop,
        act::ACE => Way::Pelt,
        _ => Way::Calm,
    }
}

/// 한 틱 뒤의 `Moves::fell`: `moves::fall`의 몇 틱째인지. 틈이 끝날 때 200이 되도록 주저앉은 동안에 늦거나 이른 만큼을 맞춘다.
pub fn fall(b: &Boss, fell: f32) -> f32 {
    if way(b) != Way::Fall {
        return 0.0;
    }
    // 진 너새는 일어나지 않는다.
    let due = if b.hp <= 0.0 { DOWN } else { CUT.saturating_sub(b.dazed) as f32 };
    if due >= RISE && due > fell + 8.0 && (fell >= STEPPED || due > 178.0) {
        // 틈이 짧아졌다. 뒷걸음만 딛고 버티거나, 앉던 자리에서 곧장 일어난다. 자세는 `Puppet`이 섞는다.
        due
    } else if fell < DOWN {
        // 하늘에서는 손만 튕기고, 뒷걸음은 지붕이나 돌단에 내려선 다음에 딛는다.
        let air = b.prev_pos.y - b.pos.y > 0.2;
        if air && fell < STEPPED { (fell + 1.0).min(ROOTED) } else { fell + 1.0 }
    } else if fell >= RISE && due < RISE {
        // 일어나다 또 맞아 틈이 길어지면 도로 주저앉는다.
        (fell - 2.0).max(RISE)
    } else {
        fell + (due - fell).clamp(0.5, 1.5)
    }
}

pub fn pose(b: &Boss, m: &Moves, h: &mut Hands) {
    let (clock, now) = (m.clock / DT, m.since / DT);
    match way(b) {
        // 말을 거는 동안에는 던지려던 것을 멈추고 선다. 진 다음에는 주저앉은 그대로다.
        _ if m.talk && b.hp > 0.0 => calm(m, h),
        Way::Calm => {
            calm(m, h);
            if b.hp <= 0.0 {
                // 공중에서 졌으면 날개로 내려온다.
                soar(b, m, h, |_| true);
            }
        }
        Way::Stand => {
            strike(h, [0.0; 3], |late| moves::stand(clock - late));
            soar(b, m, h, |_| true);
        }
        Way::Tiles => {
            strike(h, [0.0; 3], |late| moves::tiles(b.ticks as f32 - late, 22.0, b.level * 2 + 1));
            soar(b, m, h, wing);
        }
        Way::Net => {
            strike(h, [0.0; 3], |late| moves::net(b.ticks as f32 - late));
            // 큰 그물 위에 떠서 던질 때는 날개가 몸을 떠받치고 다리는 늘어진다.
            let over = b.form() > 0;
            soar(b, m, h, |bone| !over || wing(bone) || leg(bone));
        }
        Way::Wind => {
            strike(h, [0.0; 3], |late| moves::wind(b.ticks as f32 - late));
            let blows = b.ticks >= 60;
            soar(b, m, h, |bone| !blows || leg(bone));
        }
        Way::Hover => strike(h, [0.0; 3], |late| moves::hover(clock - late)),
        // `SWEEP`은 1틱부터 센다.
        Way::Swoop => strike(h, [0.0; 3], |late| moves::swoop(b.ticks as f32 - 1.0 - late, SWEEP as f32)),
        Way::Drop => strike(h, [0.0; 3], |late| moves::drop(b.ticks as f32 - late)),
        Way::Pelt => strike(h, [0.0; 3], |late| moves::pelt(b.ticks as f32 - CLIMB as f32 - late)),
        Way::Daze => strike(h, [0.0; 3], |late| moves::daze(now - late, now + b.dazed as f32)),
        Way::Fall => {
            // 동작은 1.25 뒤에 주저앉지만 맞는 자리는 그대로라, 때린 것이 헛나가 보이지 않게 앞으로 당긴다.
            // 디딘 발은 미끄러지지 않게, 발마다 표에서 땅을 떠나 있는 동안에만 옮긴다.
            let near = |t: f32| t.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * t.clamp(0.0, 1.0));
            let ahead = [[4.0, 28.0, 156.0, 196.0], [17.0, 28.0, 159.0, 170.0], [7.0, 17.0, 181.0, 196.0]];
            let ahead = ahead.map(|[off, on, up, down]| AHEAD * near((m.fell - off) / (on - off)) * near((down - m.fell) / (down - up)));
            strike(h, ahead, |late| moves::fall(m.fell - late));
            // 앉은 몸은 젖히면 지붕에 묻히므로 고개만 움찔한다.
            h.turn("Head", 12.0 * m.flinch * near((m.fell - 17.0) / 11.0), 0.0, 0.0);
        }
    }
}

fn wing(bone: &str) -> bool {
    ["Wing", "Elbow", "Wrist", "Ray", "Bow", "Tip"].iter().any(|w| bone.starts_with(w))
}

fn leg(bone: &str) -> bool {
    ["Seat", "Thigh", "Knee", "Shin", "Foot", "Toes"].iter().any(|w| bone.starts_with(w))
}

/// 높이 떠서 옮겨 다닐 때는 `part`인 뼈를 날개를 편 자세로 섞는다.
fn soar(b: &Boss, m: &Moves, h: &mut Hands, part: impl Fn(&str) -> bool) {
    let high = ((b.pos.y - b.home.y - 0.3) / 1.2).clamp(0.0, 1.0);
    if high > 0.0 {
        let mut fly = Hands { bones: h.bones, pose: h.bones.rest(), rates: h.rates };
        strike(&mut fly, [0.0; 3], |late| moves::hover(m.clock / DT - late));
        h.pose = h.pose.mix_by(&fly.pose, |i| if part(&h.bones.names[i]) { high * high * (3.0 - 2.0 * high) } else { 0.0 });
    }
}

/// 팔과 허벅지와 정강이를 돌린다. `half`는 그 앞의 반쪽 관절(Clav, Seat, Knee)이다. 둘이 똑같이 나누어 돌아야 어깨와 엉덩이와 무릎의 옷이 접히지 않는다.
fn limb(h: &mut Hands, half: &str, whole: &str, x: f32, y: f32, z: f32) {
    h.turn(half, x / 2.0, y / 2.0, z / 2.0);
    h.turn(whole, x / 2.0, y / 2.0, z / 2.0);
}

/// 왼손을 앞에 내려 두고 가만히 서서 숨을 쉰다. 두 발은 기본 자세 그대로 땅에 있다.
fn calm(m: &Moves, h: &mut Hands) {
    let c = m.clock;
    let breath = (c * 1.6).sin();
    h.size("Chest", 1.0 + breath * 0.006, 1.0 + breath * 0.008, 1.0 + breath * 0.012);
    h.turn("Chest", breath * 0.6, 0.0, 0.0);
    h.turn("Head", -2.0 - breath * 0.6, 0.0, 0.0);
    limb(h, "ClavL", "ArmL", 22.0 - breath * 0.6, 0.0, 8.0);
    h.turn("ForeL", 32.0, 0.0, 16.0);
    h.turn("HandL", -12.0, 0.0, 0.0);
    limb(h, "ClavR", "ArmR", -breath * 0.6, 0.0, 0.0);
    // 날개는 숨보다 조금 늦게 들썩인다.
    h.turn("Wing*", 0.0, 0.0, (c * 1.6 - 0.7).sin() * 0.8);
    for (n, bone) in ["Tail3", "Tail4", "Tail5", "Tail6", "Tail7"].into_iter().enumerate() {
        h.turn(bone, 0.0, (c * 0.9 - n as f32 * 0.6).sin() * 2.0, 0.0);
    }
}

pub fn draw(s: &mut Stage, b: &Boss, look: &Look, _: f32) {
    if b.flash > 21 {
        look.body(s, &BODY, true, Vec3::ONE);
    } else {
        look.coat(s, &BODY, Vec3::ONE, (PLAIN, DRY));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::puppet::{Puppet, Troupe};
    use crate::shapes::{Meshes, build};
    use sim::castle::Place;

    /// 동작이 부르는 관절이 모두 있고, 반쪽 관절은 제 팔다리의 바로 앞에 있다.
    #[test]
    fn joints_answer_to_their_names() {
        let bones = crate::puppet::Bones::load(crate::shapes::NEOSAE, "Neosae");
        assert_eq!(bones.names.len(), 79);
        let mut h = Hands { bones: &bones, pose: bones.rest(), rates: [0.0; 2] };
        for bone in ["Hips", "Spine", "Neck", "Hair3", "Knot", "Net2", "Reel", "Tail1", "Ear*", "Lock*", "Fore*", "Hand*", "Fing*", "Thumb*", "Foot*", "Toes*", "Elbow*", "Wrist*", "Ray1*", "Bow1*", "Tip1*", "Ray4*", "Tip4*", "Apron*", "Lap*", "Hem*", "Edge*"] {
            h.turn(bone, 0.0, 0.0, 0.0);
        }
        for (half, whole) in [("Clav", "Arm"), ("Seat", "Thigh"), ("Knee", "Shin")] {
            for side in ["R", "L"] {
                let mut h = Hands { bones: &bones, pose: bones.rest(), rates: [0.0; 2] };
                let at = h.place(&format!("{whole}{side}")).w_axis;
                limb(&mut h, &format!("{half}{side}"), &format!("{whole}{side}"), 40.0, 0.0, 0.0);
                let now = h.place(&format!("{whole}{side}"));
                assert!(now.w_axis.distance(at) < 1e-4, "{half}{side}와 {whole}{side}의 자리가 다르다");
                assert!((now.to_scale_rotation_translation().1.to_axis_angle().1.to_degrees() - 40.0).abs() < 0.1);
            }
        }
    }

    /// 줄이 끊긴 틈이 짧아지거나 막바지에 길어져도, 하늘에서 끊겨도 뼈는 한 틱에 튀지 않고, 지붕에 묻히지 않고, 틈이 끝날 때 서 있다.
    #[test]
    fn she_falls_and_rises_without_a_jump() {
        let troupe = Troupe::load();
        let names = crate::puppet::Bones::load(crate::shapes::NEOSAE, "Neosae").names;
        let [hips, right, left] = ["Hips", "ToesR", "ToesL"].map(|bone| names.iter().position(|n| n == bone).expect("뼈"));
        for (name, cut, high, deck, again) in [("그대로", CUT, 0, 0.0, None), ("처음부터 짧음", 40, 0, 0.0, None), ("하늘에서", CUT, 10, 0.0, None), ("높은 하늘에서", CUT, 25, 0.0, None), ("돌단 위에", CUT, 10, 5.2, None), ("일어나다 길어짐", CUT, 0, 0.0, Some(10)), ("앉아서 길어짐", CUT, 0, 0.0, Some(60)), ("하늘에서 짧음", 40, 10, 0.0, None)] {
            let mut b = Boss { level: FELL, awake: true, ..Boss::new(Place::Roof, Vec3::Y * 1.8, 1.0, 1.0) };
            let (mut puppet, mut again, mut last) = (Puppet::default(), again, None::<Vec<Vec3>>);
            b.pos.y += high as f32 * 0.25 + deck;
            b.prev_pos = b.pos;
            // 서 있다가 휘청이는 도중에 끊긴다.
            for t in 0..65u32 {
                (b.level, b.dazed) = (1, if t < 30 { 0 } else { 105 - t });
                puppet.tick(&troupe, Some(&b), (false, false));
            }
            (b.level, b.dazed) = (FELL, CUT);
            let mut t = 0;
            while b.dazed > 0 {
                puppet.tick(&troupe, Some(&b), (false, false));
                let (fell, now) = puppet.bones(&troupe);
                let up = b.pos.y - b.home.y - deck;
                if let Some(last) = &last {
                    let far = now.iter().zip(last).map(|(p, q)| p.distance(*q)).fold(0.0, f32::max);
                    assert!(far < 0.75, "{name} {t}: {far} (토막 {fell})");
                    // 틈이 온전하면 디딘 발은 제자리에 있다.
                    let still = |foot: usize| (now[foot] - last[foot]).with_y(0.0).length() < 0.03;
                    let whole = cut == CUT && again.is_none() && up == 0.0;
                    assert!(!whole || !(19.0..149.0).contains(&fell) && !(156.0..181.0).contains(&fell) || still(left), "{name} {t}: 왼발이 미끄러졌다 (토막 {fell})");
                    assert!(!whole || !(42.0..159.0).contains(&fell) && !(171.0..199.0).contains(&fell) || still(right), "{name} {t}: 오른발이 미끄러졌다 (토막 {fell})");
                }
                // 뼈의 원점은 발바닥에서 1.8 위다.
                let seat = now[hips].y + b.pos.y - deck;
                assert!([right, left].iter().all(|&foot| now[foot].y + b.pos.y - deck > 0.02), "{name} {t}: 발이 묻혔다 (토막 {fell})");
                assert!(seat > 0.1, "{name} {t}: 엉덩이 {seat}");
                assert!(up < 0.3 || fell <= ROOTED, "{name} {t}: 하늘에서 디뎠다");
                assert!(b.dazed > 1 || fell > 195.0, "{name}: 틈이 끝났는데 토막은 {fell}");
                last = Some(now);
                b.dazed = (b.dazed - 1).min(cut);
                if again == Some(b.dazed) {
                    (b.dazed, again) = (70, None);
                }
                t += 1;
                b.prev_pos = b.pos;
                b.pos.y = b.pos.y.min(b.home.y + deck + (high as f32 - t as f32).max(0.0) * 0.25);
            }
        }
    }

    /// 손으로 던진 기와는 서서든 날면서든 모두 손에서 떠난다.
    #[test]
    fn only_thrown_tiles_leave_her_hand() {
        let troupe = Troupe::load();
        for act in [act::SEEDS, act::BOMBER] {
            let mut w = sim::World::new(sim::garden::nest::level());
            w.story = false;
            w.face_boss(0);
            w.join(0);
            let (mut puppet, mut seen, mut left) = (Puppet::default(), 0, 0);
            for t in 0..260 {
                if t == 100 {
                    let b = w.level.floor.as_mut().and_then(|f| f.boss.as_mut()).expect("보스");
                    (b.act, b.ticks, b.level, b.beat, b.dazed) = (act, 0, 1, 1, 0);
                    b.over.clear();
                    w.level.floor.as_mut().unwrap().hazards.clear();
                }
                w.step([sim::Input::IDLE; 2]);
                let floor = w.level.floor.as_ref().unwrap();
                let b = floor.boss.as_ref().expect("보스");
                puppet.tick(&troupe, Some(b), (false, false));
                for h in floor.hazards.iter().filter(|h| t >= 100 && b.act == act && h.seed().is_some() && h.ticks == 1) {
                    seen += 1;
                    if let Some(hand) = puppet.threw(h.ticks) {
                        assert!(hand.distance(b.pos) < 3.0);
                        left += 1;
                    }
                }
            }
            assert!(seen >= 3 && left == seen, "{act}: {seen} {left}");
        }
    }

    /// 어느 동작에서도 발과 날개와 꼬리가 지붕에 묻히지 않는다.
    #[test]
    fn she_never_sinks_into_the_roof() {
        let Meshes { vertices, ranges, .. } = build();
        let troupe = Troupe::load();
        let mut sunk = vec![];
        for (act, long) in [(act::SEEDS, 120), (BUNDLE, 200), (act::GALE, 262), (act::SWOOP, 300), (act::BOMBER, 200), (act::ACE, 200)] {
            let mut w = sim::World::new(sim::garden::nest::level());
            w.story = false;
            w.face_boss(0);
            w.join(0);
            let mut puppet = Puppet::default();
            for t in 0..100 + long {
                let b = w.level.floor.as_mut().and_then(|f| f.boss.as_mut()).expect("보스");
                if t == 100 {
                    (b.act, b.ticks, b.level, b.beat, b.dazed) = (act, 0, if act == act::SWOOP { 2 } else { 1 }, 1, 0);
                    b.over.clear();
                }
                w.step([sim::Input::IDLE; 2]);
                let b = w.level.floor.as_ref().and_then(|f| f.boss.as_ref()).expect("보스");
                puppet.tick(&troupe, Some(b), (false, false));
                if t < 100 || t % 5 > 0 || b.act != act {
                    continue;
                }
                let (mut out, mut bones) = (vec![], vec![]);
                puppet.draw(&troupe, &mut Stage { out: &mut out, bones: &mut bones }, b, 1.0, 0.0);
                let floor = b.home.y - 1.8;
                let low = out.iter().filter(|i| i.bones > 0).flat_map(|i| {
                    let range = &ranges[i.shape as usize];
                    let bones = &bones;
                    vertices[range.start as usize..range.end as usize].iter().step_by(3).map(move |v| {
                        let at: Vec3 = v.joints.iter().zip(v.weights).map(|(&j, w)| bones[i.bones as usize - 1 + usize::from(j)].transform_point3(v.position) * f32::from(w) / 255.0).sum();
                        i.model.transform_point3(at).y - floor
                    })
                }).fold(f32::MAX, f32::min);
                if low < -0.1 {
                    sunk.push(format!("동작 {act} 틱 {}: {low:.2}", b.ticks));
                }
            }
        }
        assert!(sunk.is_empty(), "{}", sunk.join("\n"));
    }

    /// 숨을 쉬는 내내 그려질 정점이 깨지지 않고, 두 발은 땅에 있고, 키와 날개의 폭이 그럴듯하다.
    #[test]
    fn she_stands_on_the_ground_and_breathes() {
        let Meshes { vertices, ranges, .. } = build();
        let troupe = Troupe::load();
        let b = Boss { facing: Vec3::NEG_Z, ..Boss::new(Place::Roof, Vec3::Y * 1.8, 1.0, 1.0) };
        for clock in [0.0, 0.7, 1.9, 3.1, 60.0] {
            let (mut out, mut bones) = (vec![], vec![]);
            troupe.still(&mut Stage { out: &mut out, bones: &mut bones }, &b, b.pos, clock);
            assert_eq!(out.iter().map(|i| (i.material, i.form)).collect::<Vec<_>>(), [(PLAIN, DRY); 5]);
            let (mut low, mut high, mut soles) = (Vec3::MAX, Vec3::MIN, [f32::MAX; 2]);
            for i in &out {
                let range = &ranges[i.shape as usize];
                for v in &vertices[range.start as usize..range.end as usize] {
                    // `Instance::bones`는 1부터 센다.
                    let at: Vec3 = v.joints.iter().zip(v.weights).map(|(&j, w)| bones[i.bones as usize - 1 + usize::from(j)].transform_point3(v.position) * f32::from(w) / 255.0).sum();
                    let at = i.model.transform_point3(at);
                    assert!(at.is_finite() && v.normal.is_finite() && v.uv.is_finite());
                    (low, high) = (low.min(at), high.max(at));
                    let foot = &mut soles[usize::from(v.position.x < 0.1)];
                    if i.shape == Neosae as u32 {
                        *foot = foot.min(at.y);
                    }
                }
            }
            assert!(soles.iter().all(|y| y.abs() < 0.03), "{clock}: 발바닥 {soles:?}");
            let size = high - low;
            assert!((4.0..4.3).contains(&size.y) && (3.8..4.2).contains(&size.x), "{clock}: 크기 {size}");
        }
    }
}
