//! 허공을 흐르는 바람길과 그 둘레의 돌. 모형은 `assets/dressing/theatre.py`가 굽는다.

use glam::{Mat4, Quat, Vec3, Vec4};
use sim::castle::Floor;
use sim::current::Current;
use sim::rooms::maw;
use sim::World;
use std::f32::consts::{PI, TAU};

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
/// 물길의 한 토막의 대강의 길이. 짧을수록 굽이가 매끄럽다.
const PIECE: f32 = 3.6;

pub(crate) fn stone(out: &mut Vec<Instance>, shape: Shape, at: Vec3, turn: Quat, size: Vec3) {
    out.push(instance(shape, at, turn, size, (hex(THEME.trim) * PALE).extend(1.0), BRICK));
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
