//! 새 방의 첫 80m인 무너진 둥근 극장과 그 허공을 흐르는 바람길. 모형은 `assets/dressing/theatre.py`가 굽고, 자리는 모두 `sim::rooms`의 수에서 잰다.

use glam::{Mat4, Quat, Vec3, Vec3Swizzles, Vec4};
use sim::castle::{Floor, Net};
use sim::current::Current;
use sim::level::{Level, Look, SwitchKind};
use sim::rooms::{APRON, BOWL_AXIS, DELIVERED, EXIT, HALL, SEATS, SPANS, STUMP, TIERS, maw, round, wedges};
use sim::World;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::forms;
use crate::fx::{self, Bulk, Style};
use crate::garden::THEME;
use crate::hud::COLORS;
use crate::models::{hex, instance, random};
use crate::render::{BRICK, Instance, PLAIN, STREAM};
use crate::shapes::Shape::{self, *};

/// 땅과 겹치는 단의 모형을 이만큼 띄워 깜박이지 않게 한다. 바닥에 그리는 빛은 이보다 높다.
pub(crate) const PROUD: f32 = 0.025;
/// 모형의 돌빛이 어두워 이만큼 밝힌다.
const PALE: f32 = 1.9;
/// 어둠 속에 가라앉은 옛 무대의 높이.
const STAGE: f32 = -17.0;
/// 물길의 한 토막의 대강의 길이. 짧을수록 굽이가 매끄럽다.
const PIECE: f32 = 3.6;

pub(crate) fn stone(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, (hex(THEME.trim) * PALE).extend(1.0), BRICK));
}

fn slice(out: &mut Vec<Instance>, shape: Shape, y: f32, a: f32) {
    stone(out, shape, BOWL_AXIS.with_y(y), Quat::from_rotation_y(a.to_radians()), Vec3::ONE);
}

/// 극장과 회랑의 허공을 받치는 그물인지.
pub fn holds(floor: &Floor, net: &Net) -> bool {
    !floor.currents.is_empty() && (net.low.x == APRON[0] || net.high.x == SPANS[0][1])
}

pub fn decor(out: &mut Vec<Instance>, level: &Level) {
    let Some(floor) = &level.floor else { return };
    let paths: Vec<Vec3> = floor.currents.iter().flat_map(|c| c.lines.iter().flat_map(|l| l.iter().step_by(3).copied())).collect();
    for (n, ([inner, outer], top, span)) in TIERS.into_iter().enumerate() {
        let shape = [TierA, TierA, TierB, TierC][n];
        wedges(span).for_each(|[a, _]| slice(out, shape, if top > 0.0 { top } else { PROUD }, a));
        let (middle, wide) = ((inner + outer) / 2.0, outer - inner);
        for (a, way) in [(span[0], -1.0), (span[1], 1.0)] {
            // 앞마당에 이어진 끝에는 끊긴 자리가 없다.
            if a > -2.0 && a < 180.0 {
                let turn = Quat::from_rotation_y(a.to_radians()) * Quat::from_rotation_y(if way > 0.0 { PI } else { 0.0 });
                stone(out, TierBreak, round(middle, a, top), turn, Vec3::new(wide / 5.8, 1.0, 1.0));
            }
        }
        // 물길이 지나지 않는 데에만 기둥을 받친다. 나머지는 부서진 밑이 허공에 드러난다.
        let mut last = f32::MIN;
        for k in 0..=((span[1] - span[0]) / 4.0) as u32 {
            let a = span[0] + 4.0 + k as f32 * 4.0;
            let foot = round(middle, a, top - 1.2);
            let clear = paths.iter().all(|p| p.y > top || (*p - foot).xz().length() > 3.4) && TIERS.iter().all(|&([near, far], y, [from, to])| y >= top || !(near - 1.0..far + 1.0).contains(&middle) || !(from - 3.0..to + 3.0).contains(&a));
            // C단의 밑은 화면이 지나는 데라 비워 둔다.
            if clear && n != 3 && a < span[1] - 3.0 && a - last >= 16.0 {
                stone(out, TierPier, foot, Quat::from_rotation_y(a.to_radians()), Vec3::new(1.0, (top - 1.2 - STAGE) / 18.0, 1.0));
                last = a;
            }
        }
    }
    for (n, [a, _]) in wedges(SEATS).enumerate() {
        slice(out, if n % 3 == 1 { SeatStair } else { SeatBroken }, PROUD, a);
        slice(out, [BayTorn, BayHigh, BayHigh, BayLow, BayTorn, BayHigh, BayHigh, BayHigh, BayTorn, BayLow, BayHigh, BayTorn][n % 12], 0.0, a);
    }
    stone(out, PropStump, STUMP.0, Quat::IDENTITY, Vec3::ONE);
    stone(out, Orchestra, BOWL_AXIS.with_y(STAGE), Quat::IDENTITY, Vec3::splat(1.25));

    // 나가는 벽. 폭 4.4m의 칸이 문의 양옆에 선다.
    let turn = Quat::from_rotation_y(FRAC_PI_2);
    let count = ((-4.0 - HALL) / 4.4).round() as u32;
    let wide = (-4.0 - HALL) / count as f32;
    (0..count).for_each(|n| stone(out, ScreenBay, Vec3::new(EXIT, 0.0, HALL + (n as f32 + 0.5) * wide), turn, Vec3::new(wide / 4.4, 1.0, 1.0)));
    stone(out, ScreenBay, Vec3::new(EXIT, 0.0, 6.0), turn, Vec3::new(4.0 / 4.4, 1.0, 1.0));
    stone(out, ScreenPortal, Vec3::new(EXIT, 0.0, 0.0), turn, Vec3::ONE);

    for c in &floor.currents {
        let (at, turn) = maw(c);
        stone(out, StoneBeast, at, turn, Vec3::ONE);
        // 회오리를 세울 자리는 바람이 새어 오르는 쇠살 덮인 구멍이고, 내려앉을 자리에는 바람 고리를 새겼다.
        if let Some(at) = c.lift {
            stone(out, WellHead, at - Vec3::Y * 0.02, Quat::IDENTITY, Vec3::new(1.0, 0.3, 1.0));
        }
    }
    for s in level.switches.iter().filter(|s| s.kind == SwitchKind::Landing) {
        stone(out, WindRing, s.pos, Quat::from_rotation_y(0.5), Vec3::ONE);
    }
}

/// 움직이는 것: 떠올라 이어지는 단, 물길, 바람 고리의 빛.
pub fn alive(out: &mut Vec<Instance>, world: &World, floor: &Floor, time: f32, t: f32) {
    for g in world.level.gates.iter().filter(|g| g.group == DELIVERED) {
        let b = &world.level.blocks[g.block];
        if b.look == Look::Stage {
            let off = b.center - BOWL_AXIS;
            slice(out, TierA, b.center.y + b.half.y + PROUD, (-off.z).atan2(off.x).to_degrees());
        }
    }
    winds(out, world, floor, None, time, t);
}

/// 물길들과 탄 사람들. `room`이 있으면 그 방의 물길만 그린다.
pub(crate) fn winds(out: &mut Vec<Instance>, world: &World, floor: &Floor, room: Option<usize>, time: f32, t: f32) {
    let glow = hex(forms::color(Some(sim::rpg::Element::Wind)));
    for (n, c) in floor.currents.iter().enumerate().filter(|(_, c)| room.is_none_or(|r| floor.room(c.at(0, 0.0)) == r)) {
        // 지금 탈 것만 또렷하고 나머지는 물러나, 사람과 단이 바람에 묻히지 않는다.
        // 타고 가는 사람에게는 제 물길만 남는다.
        let near = world.players.iter().flatten().map(|p| p.stream.map_or(p.pos.distance(c.at(0, 2.0)), |r| if r.current == n || c.flight { 0.0 } else { f32::INFINITY })).fold(f32::INFINITY, f32::min);
        let riders: Vec<f32> = world.players.iter().flatten().filter_map(|p| p.stream).filter(|r| r.current == n).map(|r| r.far).collect();
        stream(out, c, n as u32, time, 0.12 + 0.88 * ((22.0 - near) / 10.0).clamp(0.0, 1.0), &riders);
        // 이어지는 토막에는 입도 끝도 없다.
        if c.onward() {
            continue;
        }
        let (at, turn) = maw(c);
        // 잠든 석수도 목 깊은 데서 옅게 숨 쉰다.
        let breath = if c.flight { 0.0 } else { 0.25 + 0.75 * c.flow };
        fx::sprite(out, at - turn * Vec3::Z * 0.7, 2.6, (glow, 0.45 * breath), (0, 0.0, 0.0));
        let done = c.arrive.is_some_and(|g| world.level.group_on(g, world.tick));
        // 이어달리기에서는 건너편의 구멍으로도 부른다.
        for at in c.lift.into_iter().chain(c.relay.map(|r| r.1)).filter(|_| !done) {
            draught(out, at, glow, time, c.flow);
        }
        // 이어진 물길의 입에는 실어 갈 사람의 색이 고인다.
        for i in (0..2).filter(|&i| c.relay.is_some() && c.line > 0 && world.players[i].is_some() && world.carries(c, i)) {
            fx::floor(out, (c.at(0, 2.6)).with_y(at.y - 1.0), 2.6 - 0.5 * i as f32, (hex(COLORS[i]), 0.8 * c.flow), (3, 0.0));
        }
        // 돌기둥을 세울 자리는 흙빛으로 피어오른다.
        if let Some(at) = c.stop.filter(|_| !done) {
            draught(out, at, hex(forms::color(Some(sim::rpg::Element::Earth))), time, c.flow);
        }
        let end = c.seen(1.0);
        if let Some(ground) = world.level.ground_below(end + Vec3::Y * 0.3).filter(|g| g.dist < 2.5) {
            let at = (end + Vec3::Y * 0.3).with_y(end.y + 0.3 - ground.dist);
            fx::floor(out, at + Vec3::Y * 0.17, 4.2, (glow, 0.4 * c.flow), (3, 0.0));
        }
    }
    // 탄 사람의 몸 뒤로 바람이 갈라진다. 화면의 표시와 같은 저마다의 색이라 멀리서도 누구인지 보인다.
    for (i, p) in world.players.iter().enumerate().filter_map(|(i, p)| Some((i as u32, p.as_ref()?))) {
        let Some(ride) = p.stream else { continue };
        let at = p.prev_pos.lerp(p.pos, t);
        let way = floor.currents[ride.current].way(ride.line, ride.far);
        let own = hex(COLORS[i as usize]);
        fx::sprite(out, at, 3.4, (own, 0.9), (0, 0.0, 0.0));
        // 몸을 감아 도는 바람은 빛에 씻기지 않는 제 색이다.
        for (far, wide) in [(-0.9, 1.5), (-1.7, 1.15)] {
            fx::bulk(out, (Bulk::Swirl, Style::Tint(own)), at + way * far + Vec3::Y * 0.2, Quat::from_rotation_arc(Vec3::Y, way), Vec3::new(wide, 0.5, wide) * 1.5, 1.4, (i, 0.0));
        }
        for k in 0..4 {
            let side = Quat::from_axis_angle(way, k as f32 * TAU / 4.0 + time * 2.0) * way.cross(Vec3::Y).normalize_or(Vec3::X);
            fx::trail(out, at + side * 0.75 - way * 0.3, way, (0.34, 5.2), (own, 1.6), i * 40 + k * 9);
        }
    }
}

/// 회오리를 세울 자리에서 감아 오르는 바람. 누운 고리인 착지 자리와 달리 서 있다.
fn draught(out: &mut Vec<Instance>, at: Vec3, glow: Vec3, time: f32, flow: f32) {
    fx::swirl(out, at + Vec3::Y * 1.7, Quat::IDENTITY, 0.8, 3.2, 0.5 * flow);
    for k in 0..12 {
        let t = (time * 0.55 + k as f32 / 12.0).fract();
        let turn = Quat::from_rotation_y(-(k as f32 * TAU / 3.0 + t * 5.0));
        let spot = at + turn * Vec3::X * (0.55 + 0.5 * t) + Vec3::Y * (0.3 + 3.4 * t);
        let way = (turn * Vec3::NEG_Z * 0.8 + Vec3::Y).normalize();
        fx::trail(out, spot, way, (0.12, 1.2), (glow, flow * (t * PI).sin()), k * 13);
    }
}

/// 물길 하나. 휜 관을 토막마다 이차 비스플라인으로 이어 솔기가 없고, 잎이 흐름을 따라 난다.
pub(crate) fn stream(out: &mut Vec<Instance>, c: &Current, n: u32, time: f32, near: f32, riders: &[f32]) {
    let long = c.seen_length();
    // 잠든 물길도 어디로 이어지는지 옅게 비친다.
    // 비행의 관은 두 배로 넓고 서로 겹치니 그만큼 옅다.
    let strength = (0.16 + 0.84 * c.flow) * near * if c.flight { 0.62 } else { 1.0 };
    let count = (long / PIECE).ceil().max(3.0) as usize;
    let node = |k: usize| c.seen(k as f32 / count as f32);
    for k in 1..count {
        let from = if k == 1 { node(0) } else { node(k - 1).midpoint(node(k)) };
        let to = if k + 1 == count { node(count) } else { node(k).midpoint(node(k + 1)) };
        let mark = |k: f32| k * long / count as f32;
        let (start, end) = (if k == 1 { 0.0 } else { mark(k as f32 - 0.5) }, if k + 1 == count { long } else { mark(k as f32 + 0.5) });
        // 탄 사람의 둘레는 옅게 비워 몸이 바람빛에 묻히지 않는다. 끝에서는 잘린 자리가 보이지 않게 스러진다.
        let shown = |far: f32| riders.iter().map(|r| ((far - r).abs() / 7.0).min(1.0)).fold(if c.onward() { 1.0 } else { ((long - far) / PIECE).min(1.0) }, |a: f32, b| a.min(0.25 + 0.75 * b * b));
        let form = [start, end].map(|far| (shown(far) * 255.0) as u32);
        // 입에서는 좁게 뿜고 곧 제 굵기가 된다. 토막의 굵기는 하나라 두 겹으로 겹쳐 그 차이를 감춘다.
        let middle = node(k);
        let model = Mat4::from_cols((from - middle).extend(0.0), Vec4::ZERO, (to - middle).extend(0.0), middle.extend(1.0));
        for (wide, bright) in [(c.radius() * 0.86, 0.72), (c.radius() * 0.42, 0.42)] {
            out.push(Instance { model, color: Vec3::new(start, end - start, wide).extend(strength * bright), material: STREAM, bones: 0, form: form[0] | form[1] << 8, shape: StreamTube as u32 });
        }
    }
    let count = (long / 6.0) as u32;
    for k in 0..count {
        let luck = |m: u32| random(n * 977 + k * 31 + m);
        let pace = c.speed * (0.85 + 0.3 * luck(0));
        let far = (luck(1) * long + time * pace * c.flow) % long;
        let way = (c.seen(((far + 1.0) / long).min(1.0)) - c.seen((far - 1.0).max(0.0) / long)).normalize_or(Vec3::X);
        let right = way.cross(Vec3::Y).normalize_or(Vec3::X);
        let spin = Quat::from_axis_angle(way, luck(2) * TAU + time * (1.0 + luck(3)));
        let at = c.seen(far / long) + spin * right * c.radius() * (0.25 + 0.5 * luck(4));
        let ends = (far.min(long - far) / 3.0).min(1.0) * strength;
        let lean = Quat::from_axis_angle(right, time * (2.0 + 3.0 * luck(5))) * spin;
        out.push(instance(WindLeaf, at, lean, Vec3::splat((0.24 + 0.16 * luck(6)) * ends), hex([0x8a9a60, 0x9a7a4c, 0xa8a070][k as usize % 3]).extend(1.0), PLAIN));
        fx::trail(out, at, way, (0.05, 1.6), (hex(0xd8f4ea), 0.12 * ends), k * 17);
    }
}
