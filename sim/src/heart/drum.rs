//! 거꾸로 선 성의 동쪽 끝에 놓인 구르는 방. 두 닻을 함께 밟으면 방이 옆으로 반의반 바퀴 굴러, 벽이던 면이 바닥이 된다.
//!
//! 위쪽 문으로 떨어져 들어가 두 번 굴리면 아래쪽 문의 창살이 내려간다. 문은 돌지 않는 양 끝 벽에 있어
//! 언제 들어와도 지금의 바닥에 내려선다.

use std::f32::consts::FRAC_PI_2;

use glam::{Quat, Vec3};

use super::layout::{EAVES, INVERT};
use crate::{RADIUS, World};
use crate::level::{Level, Look, SwitchKind};

/// 방의 서쪽 끝과 길이, 축에서 면까지. 축의 높이도 이만큼이라 바닥은 0이다.
pub const WEST: f32 = INVERT + 137.0;
pub const LONG: f32 = 30.0;
pub const HALF: f32 = 13.0;
pub const AXIS: Vec3 = Vec3::new(WEST, HALF, 0.0);
/// 반의반 바퀴를 구르는 틱.
pub const TURN: u32 = 160;
/// 굴려야 하는 횟수.
pub const TURNS: u32 = 2;
/// 문의 반쪽 너비와 아래쪽 문의 높이.
pub const DOOR: [f32; 2] = [3.2, 4.2];
/// 면마다 놓인 가구: 바닥이 되었을 때 밑면 가운데의 x와 z, 크기. 모서리에 고이는 사람을 찧지 않게 가운데 쪽에 둔다.
pub const FURNITURE: [&[(f32, f32, Vec3)]; 4] = [
    &[(8.0, 6.0, Vec3::new(5.0, 1.8, 5.0)), (24.0, -6.0, Vec3::new(5.0, 1.8, 5.0)), (16.0, 0.0, Vec3::new(3.0, 1.0, 3.0))],
    &[(6.0, 5.5, Vec3::new(4.6, 3.8, 4.6)), (10.3, 5.5, Vec3::new(4.0, 1.9, 4.0)), (24.0, -5.5, Vec3::new(4.6, 3.8, 4.6)), (19.7, -5.5, Vec3::new(4.0, 1.9, 4.0))],
    &[(21.0, -5.0, Vec3::new(6.0, 1.8, 3.0)), (21.0, 5.0, Vec3::new(6.0, 1.8, 3.0))],
    &[(10.0, 0.0, Vec3::new(8.0, 1.6, 3.4)), (22.0, 3.0, Vec3::new(3.0, 3.0, 3.0))],
];
/// 구를 때마다 두 닻이 놓이는 가구의 번호. 첫째는 바닥에, 둘째는 남쪽 벽이던 면에 있다.
const ANCHORS: [[usize; 2]; TURNS as usize] = [[0, 1], [0, 2]];

#[derive(Clone, Debug)]
pub struct Drum {
    /// 서쪽 끝 바닥의 가운데. 굴대는 이보다 `HALF` 높다.
    pub at: Vec3,
    /// 두 닻의 번호.
    pub group: usize,
    /// 함께 구르는 상자와 처음 자리.
    blocks: Vec<(usize, Vec3, Quat)>,
    /// 아래쪽 문을 막은 창살과 처음 자리.
    pub bars: (usize, Vec3),
    switches: [usize; 2],
    /// 다 구른 횟수와, 구르는 중이면 지난 틱.
    pub turned: u32,
    pub ticks: u32,
}

impl Drum {
    /// 지금까지 구른 각도(라디안).
    pub fn angle(&self) -> f32 {
        let t = self.ticks as f32 / TURN as f32;
        (self.turned as f32 + t * t * (3.0 - 2.0 * t)) * FRAC_PI_2
    }

    /// 지금 두 닻이 놓인 자리. 구르는 중이거나 다 굴렸으면 없다.
    pub(crate) fn anchors(&self) -> Option<[Vec3; 2]> {
        (self.ticks == 0 && self.turned < TURNS).then(|| spots(self.at, self.turned))
    }
}

/// `face`번 면이 바닥이 되었을 때의 좌표를 처음 자리로 돌린다.
pub fn lay(face: usize) -> Quat {
    Quat::from_rotation_x(face as f32 * -FRAC_PI_2)
}

fn spots(west: Vec3, turn: u32) -> [Vec3; 2] {
    ANCHORS[turn as usize].map(|n| {
        let (x, z, size) = FURNITURE[turn as usize][n];
        west + Vec3::new(x, size.y, z)
    })
}

/// `west`는 서쪽 끝 바닥의 가운데, `group`은 두 닻의 번호다. 윗문은 바닥에서 `EAVES`만큼 높다.
pub(crate) fn build(l: &mut Level, west: Vec3, group: usize) {
    let v = |x: f32, y: f32, z: f32| west + Vec3::new(x, y, z);
    let axis = west + Vec3::Y * HALF;
    let mut blocks = vec![];
    for (face, items) in FURNITURE.into_iter().enumerate() {
        let rot = lay(face);
        let floor = (Vec3::new(LONG / 2.0, -HALF - 0.5, 0.0), Vec3::new(LONG / 2.0, 0.5, HALF + 1.0));
        let items = items.iter().map(|&(x, z, size)| (Vec3::new(x, size.y / 2.0 - HALF, z), size / 2.0));
        for (at, half) in [floor].into_iter().chain(items) {
            let n = l.wall(axis + at - half, axis + at + half, Look::Stage);
            let block = &mut l.blocks[n];
            (block.center, block.rot) = (axis + rot * at, rot);
            blocks.push((n, block.center, rot));
        }
    }
    // 돌지 않는 양 끝의 벽. 서쪽에는 들어오는 문과 나가는 문이 위아래로 있다.
    let (wide, [door, high]) = (HALF * 1.5, DOOR);
    let (low, top) = (HALF - wide, HALF + wide);
    for (from, to) in [
        (v(-1.0, low, -wide), v(0.0, top, -door)),
        (v(-1.0, low, door), v(0.0, top, wide)),
        (v(-1.0, low, -door), v(0.0, 0.0, door)),
        (v(-1.0, high, -door), v(0.0, EAVES, door)),
        (v(-1.0, HALF * 2.0, -door), v(0.0, top, door)),
        (v(LONG, low, -wide), v(LONG + 1.0, top, wide)),
    ] {
        l.wall(from, to, Look::Stage);
    }
    let bars = l.wall(v(-1.4, 0.0, -door), v(-1.0, high, door), Look::Stage);
    let bars = (bars, l.blocks[bars].center);
    let first = l.switches.len();
    spots(west, 0).into_iter().for_each(|at| l.switch(SwitchKind::Plate, group, at));
    l.floor_mut().drum = Some(Drum { at: west, group, blocks, bars, switches: [first, first + 1], turned: 0, ticks: 0 });
}

/// 두 번 다 구른 채로 놓는다. 이미 푼 방을 이정표에서 되살릴 때 쓴다.
pub(crate) fn settle(l: &mut Level) {
    let Some(drum) = l.floor.as_mut().and_then(|f| f.drum.as_mut()) else { return };
    drum.turned = TURNS;
    let (axis, turn, d) = (drum.at + Vec3::Y * HALF, Quat::from_rotation_x(drum.angle()), drum.clone());
    for (n, at, rot) in d.blocks {
        (l.blocks[n].center, l.blocks[n].rot) = (axis + turn * (at - axis), turn * rot);
    }
    l.blocks[d.bars.0].center = d.bars.1 - Vec3::Y * (DOOR[1] + 0.2);
    for n in d.switches {
        (l.switches[n].pos, l.switches[n].solo_pos) = (Vec3::NEG_Y * 1000.0, Vec3::NEG_Y * 1000.0);
    }
}

impl World {
    /// 두 닻이 함께 눌리면 구르기 시작한다. 바닥에 선 사람은 싣고 가다가, 가팔라지면 미끄러져 다음 바닥으로 간다.
    pub(crate) fn step_drum(&mut self) {
        let Some(group) = self.level.floor.as_ref().and_then(|f| f.drum.as_ref()).map(|d| d.group) else { return };
        let on = self.level.group_on(group, self.tick);
        let Some(drum) = self.level.floor.as_mut().and_then(|f| f.drum.as_mut()) else { return };
        let (west, axis) = (drum.at, drum.at + Vec3::Y * HALF);
        if drum.ticks == 0 && !(on && drum.turned < TURNS) {
            return;
        }
        let was = drum.angle();
        drum.ticks += 1;
        if drum.ticks == TURN {
            (drum.turned, drum.ticks) = (drum.turned + 1, 0);
        }
        let now = drum.angle();
        // 구르는 동안에는 닻을 치워 둔다.
        let next = drum.anchors().unwrap_or([Vec3::NEG_Y * 1000.0; 2]);
        for (&n, at) in drum.switches.iter().zip(next) {
            let s = &mut self.level.switches[n];
            (s.pos, s.solo_pos, s.on_until) = (at, at, 0);
        }
        let (turn, step) = (Quat::from_rotation_x(now), Quat::from_rotation_x(now - was));
        for p in self.players.iter_mut().flatten().filter(|p| p.active() && p.ground.is_some()) {
            if drum.blocks.iter().any(|b| self.level.blocks[b.0].holds(p.pos)) {
                p.pos = axis + step * (p.pos - axis);
            }
        }
        for &(n, at, rot) in &drum.blocks {
            let block = &mut self.level.blocks[n];
            (block.center, block.rot) = (axis + turn * (at - axis), turn * rot);
        }
        // 창살은 마지막에 구를 때만 내려간다. 반만 내리면 뛰어넘는다.
        let open = (now / FRAC_PI_2 - (TURNS - 1) as f32).max(0.0);
        self.level.blocks[drum.bars.0].center = drum.bars.1 - Vec3::Y * (DOOR[1] + 0.2) * open;
        // 방울에 든 사람이 돌아갈 자리는 어느 면에도 가구가 없는 문 앞이다.
        for p in self.players.iter_mut().flatten().filter(|p| !p.active() && (west.x..west.x + LONG).contains(&p.safe.x)) {
            p.safe = west + Vec3::new(2.2, RADIUS, 0.0);
        }
    }
}
