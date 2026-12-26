//! 성의 앞면을 오르는 쌍둥이 계단과 둥근 망루들. 두 사람이 샘 앞에서 갈라져 저마다 한쪽을 오르고, 층마다의 발코니에서 만난다.
//! 그림은 `game/assets/dressing/hub.py`가 이 수를 그대로 옮겨 굽는다. 고치면 그쪽도 고친다.

use glam::{Quat, Vec2, Vec3};
use std::f32::consts::PI;

use crate::level::{Block, Level, Look};

/// 계단의 폭과 난간의 두께, 디딤돌의 두께.
pub const WIDE: f32 = 4.0;
pub const RAIL: f32 = 0.4;
pub const THICK: f32 = 0.7;
/// 매달린 탑의 몸통 위로 막는 뾰족지붕의 높이.
const ROOF: f32 = 6.0;
/// 밑이 이보다 낮으면 사람이 끼지 않게 메운다.
const LOW: f32 = 2.2;

/// 위에서 보면 남쪽으로 휜 계단. `from`에서 `to`까지 고르게 오른다.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub from: Vec3,
    pub to: Vec3,
    /// 가운데가 남쪽으로 나온 만큼.
    pub bow: f32,
    /// 밑을 받친 바닥의 남쪽 끝. 기둥은 이 안에만 선다.
    pub edge: f32,
    /// 기둥이 선 자리. 처음부터 끝까지를 0~1로 잰다.
    pub piers: &'static [f32],
}

impl Flight {
    /// `t`(0~1)만큼 오른 자리.
    pub fn at(&self, t: f32) -> Vec3 {
        self.from.lerp(self.to, t) + Vec3::Z * self.bow * 4.0 * t * (1.0 - t)
    }

    /// 고르게 나눈 자리들.
    pub fn steps(&self, count: usize) -> impl Iterator<Item = Vec3> + use<'_> {
        (0..=count).map(move |n| self.at(n as f32 / count as f32))
    }

    /// 기둥의 북쪽과 남쪽 면. 테라스에 선 것은 벽 쪽에 걸어 지날 틈을 남긴다.
    pub fn pier(&self, t: f32) -> (f32, f32) {
        let z = self.at(t).z;
        if self.edge > 0.0 { (z - 1.8, z + 1.8) } else { (z - 0.9, self.edge) }
    }

    /// 밑면이 바닥에서 `LOW`보다 높아지는 자리.
    pub fn open(&self) -> f32 {
        ((LOW + THICK) / (self.to.y - self.from.y)).min(1.0)
    }
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// 샘에서 두 망루로 갈라지는 날개 둘, 두 탑의 테라스로 가는 짧은 둘, 가운데 발코니에서 다시 만나는 둘, 꼭대기로 가는 하나.
/// 서쪽 날개는 정원의 문을, 동쪽 날개는 처마와 쇠문을 홍예 사이에 비워 둔다.
pub const FLIGHTS: [Flight; 7] = [
    Flight { from: v(67.5, 0.0, -1.0), to: v(38.6, 12.0, -5.4), bow: 2.0, edge: 99.0, piers: &[0.37, 0.69] },
    Flight { from: v(72.5, 0.0, -1.0), to: v(101.4, 12.0, -5.4), bow: 2.0, edge: 99.0, piers: &[0.6] },
    Flight { from: v(31.6, 12.0, -9.9), to: v(19.8, 16.5, -9.9), bow: 0.3, edge: -8.0, piers: &[] },
    Flight { from: v(108.4, 12.0, -9.9), to: v(120.2, 16.5, -9.9), bow: 0.3, edge: -8.0, piers: &[] },
    Flight { from: v(36.5, 12.0, -9.9), to: v(66.6, 24.0, -12.2), bow: 2.5, edge: -8.2, piers: &[0.42, 0.72] },
    Flight { from: v(103.5, 12.0, -9.9), to: v(73.4, 24.0, -12.2), bow: 2.5, edge: -8.2, piers: &[0.42, 0.72] },
    Flight { from: v(97.5, 24.0, -16.4), to: v(67.2, 36.0, -17.9), bow: 2.2, edge: -14.2, piers: &[0.4, 0.62] },
];

/// 벽에서 둥글게 나온 망루와 발코니: 윗면의 가운데, 반지름, 밑의 높이. 위에 서거나 지나간다.
pub const BAYS: [(Vec3, f32, f32); 6] = [
    (v(34.6, 12.0, -7.5), 4.6, 0.0),
    (v(105.4, 12.0, -7.5), 4.6, 0.0),
    (v(4.7, 16.5, -8.4), 4.6, 0.0),
    (v(131.0, 16.5, -8.4), 5.2, 0.0),
    (v(70.0, 24.0, -14.0), 4.0, 12.0),
    (v(64.4, 36.0, -20.0), 3.6, 24.0),
];

/// 벽의 모서리에 매달린 작은 탑: 몸통 밑의 가운데와 반지름, 몸통의 높이. 지붕까지 막는다.
pub const TURRETS: [(Vec3, f32, f32); 4] = [
    (v(20.0, 21.5, -14.0), 2.2, 24.0),
    (v(120.0, 21.5, -14.0), 2.2, 18.0),
    (v(38.0, 28.5, -14.4), 2.0, 5.0),
    (v(102.0, 28.5, -14.4), 2.0, 5.0),
];

/// 귀퉁이의 탑의 높이. 천장의 홍예가 갈라져 나오는 자리보다 낮다.
pub const KEEP: f32 = 45.0;
/// 마당의 남쪽 귀퉁이를 둥글게 메운 큰 탑의 가운데와 반지름.
pub const CORNERS: [(Vec3, f32); 2] = [(v(1.2, 0.0, 24.8), 7.0), (v(138.8, 0.0, 24.8), 7.0)];

/// 남쪽 벽에 붙은 반달 모양의 두 단 객석: 가운데의 x와 단마다의 반지름과 높이.
pub const TRIBUNES: [f32; 2] = [45.0, 95.0];
/// 객석의 가운데 z. 부채의 끝 살이 벽 밖으로 나가지 않게 벽에서 1m 띄웠다.
pub const STAND: f32 = 25.0;
pub const TIERS: [[f32; 2]; 2] = [[13.0, 1.9], [8.0, 3.8]];

/// 가운데에서 `count`개의 상자를 부채처럼 편 기둥. 남쪽이 0이고 양쪽으로 `half`(라디안)까지다.
fn fan(l: &mut Level, at: Vec3, radius: f32, [low, high]: [f32; 2], (toward, half): (f32, f32), look: Look) {
    let count = (half * 16.0 / PI).ceil();
    let slice = half * 2.0 / count;
    for n in 0..count as u32 {
        let rot = Quat::from_rotation_y(toward - half + (n as f32 + 0.5) * slice);
        let center = at.with_y(low.midpoint(high)) + rot * Vec3::Z * radius / 2.0;
        l.blocks.push(Block { center, half: Vec3::new(radius * (slice / 2.0).tan(), (high - low) / 2.0, radius / 2.0), rot, look });
    }
}

pub(super) fn build(l: &mut Level) {
    for f in &FLIGHTS {
        const PARTS: usize = 12;
        let base = f.from.y;
        let spots: Vec<Vec3> = f.steps(PARTS).collect();
        for (n, w) in spots.windows(2).enumerate() {
            let line = w[1] - w[0];
            let level = Quat::from_rotation_y((-line.x).atan2(-line.z));
            let rot = level * Quat::from_rotation_x((line.y / line.with_y(0.0).length()).atan());
            let middle = w[0].midpoint(w[1]);
            let mut push = |center: Vec3, half: Vec3, rot: Quat| l.blocks.push(Block { center, half, rot, look: Look::Stage });
            let long = line.length() / 2.0 + 0.05;
            push(middle - rot * Vec3::Y * THICK / 2.0, Vec3::new(WIDE / 2.0, THICK / 2.0, long), rot);
            for side in [-1.0, 1.0] {
                push(middle + rot * Vec3::new(side * (WIDE - RAIL) / 2.0, 0.39, 0.0), Vec3::new(RAIL / 2.0, 0.39, long), rot);
            }
            // 낮은 데는 속이 찬 돌이다.
            let top = w[0].y - THICK;
            if (n as f32) < f.open() * PARTS as f32 && top > base + 0.05 {
                push(middle.with_y(base.midpoint(top)), Vec3::new(WIDE / 2.0, (top - base) / 2.0, line.with_y(0.0).length() / 2.0), level);
            }
        }
        for &t in f.piers {
            let at = f.at(t);
            let (north, south) = f.pier(t);
            l.wall(v(at.x - 0.55, base, north), v(at.x + 0.55, at.y - THICK, south), Look::Stage);
        }
    }
    for (top, radius, low) in BAYS {
        fan(l, top, radius, [low, top.y], (0.0, PI * 0.55), Look::Stage);
    }
    for (at, radius, tall) in TURRETS {
        fan(l, at, radius, [at.y - 1.5, at.y + tall + ROOF], (0.0, PI), Look::Stage);
    }
    for (at, radius) in CORNERS {
        let way = if at.x < 70.0 { PI * 0.75 } else { PI * 1.25 };
        fan(l, at, radius, [0.0, KEEP], (way, PI / 4.0), Look::Stage);
    }
    for (x, [radius, top]) in TRIBUNES.into_iter().flat_map(|x| TIERS.map(|t| (x, t))) {
        fan(l, v(x, 0.0, STAND), radius, [0.0, top], (PI, PI / 2.0), Look::Stage);
    }
}

/// 걸어서 닿는 길의 그물. 줄마다 차례로 이어지고, 같은 자리를 지나는 줄끼리 만난다.
pub(super) fn paths() -> Vec<Vec<Vec3>> {
    let flight = |n: usize, tail: &[Vec3]| FLIGHTS[n].steps(12).chain(tail.iter().copied()).collect::<Vec<_>>();
    let line = |y: f32, spots: &[[f32; 2]]| spots.iter().map(|&[x, z]| v(x, y, z)).collect::<Vec<_>>();
    // 마당의 한길. 두 날개의 남쪽 턱과 샘의 사이를 지난다.
    let lane = line(0.0, &[[4.0, 2.0], [11.0, 2.0], [18.0, 2.0], [24.0, 2.0], [31.0, 2.0], [38.0, 2.0], [45.0, 2.0], [52.0, 2.0], [59.0, 2.0], [66.0, 2.0], [70.0, 2.0], [74.0, 2.0], [80.0, 2.0], [85.5, 2.0], [92.0, 2.0], [98.0, 2.0], [105.0, 2.0], [113.0, 2.0], [122.0, 2.0], [130.0, 2.0], [137.0, 2.0]]);
    let mut all = vec![
        lane,
        line(0.0, &[[24.0, 2.0], [24.0, -2.0], [24.0, -5.6]]),
        line(0.0, &[[52.0, 2.0], [52.0, -2.0], [52.0, -5.6]]),
        // 두 날개의 뒤는 홍예 밑으로 나온다.
        line(0.0, &[[62.0, -6.2], [57.0, -6.0], [52.0, -5.6], [46.5, -6.3], [41.0, -7.0]]),
        line(0.0, &[[77.0, -6.0], [81.0, -5.8], [85.5, -5.4], [91.0, -6.2], [98.0, -6.6]]),
        line(0.0, &[[85.5, -5.4], [85.5, -2.0], [85.5, 2.0]]),
        line(0.0, &[[70.0, 2.0], [70.0, -2.0], [70.0, -6.0]]),
        line(0.0, &[[122.0, 2.0], [119.0, -4.0]]),
        line(0.0, &[[74.0, 2.0], [80.0, 9.0], [80.0, 13.0], [80.0, 19.0], [80.0, 24.0]]),
        line(0.0, &[[66.0, 2.0], [62.0, 9.0], [60.0, 13.0], [60.0, 19.0], [60.0, 24.0]]),
        // 두 날개의 발치
        vec![v(70.0, 0.0, -2.0), FLIGHTS[0].from],
        vec![v(70.0, 0.0, -2.0), FLIGHTS[1].from],
        // 2층 테라스. 꼭대기의 계단 밑과 가운데의 둥근 벽을 돌아간다.
        line(12.0, &[[34.6, -7.5], [34.0, -11.0], [35.0, -12.9], [41.0, -12.9], [47.0, -12.9], [53.0, -12.9], [59.0, -12.9], [63.0, -11.5], [66.0, -9.0], [70.0, -8.9], [74.0, -9.0], [77.0, -11.5], [81.0, -12.9], [87.0, -12.9], [93.0, -12.9], [99.0, -12.9], [105.0, -12.9], [106.0, -11.0], [105.4, -7.5]]),
        line(12.0, &[[21.5, -12.9], [31.0, -12.9], [34.0, -11.0]]),
        line(12.0, &[[118.5, -12.9], [109.0, -12.9], [106.0, -11.0]]),
        // 두 탑의 테라스
        line(16.5, &[[18.0, -9.9], [13.0, -10.5], [8.0, -11.6]]),
        line(16.5, &[[122.0, -9.9], [127.0, -10.5], [132.0, -11.6]]),
        // 3층. 꼭대기의 망루 밑을 돌아간다.
        line(24.0, &[[41.0, -17.0], [46.0, -17.0], [52.0, -17.0], [58.0, -16.4], [61.0, -15.4], [64.5, -16.0], [66.5, -15.6], [68.0, -14.8], [70.0, -14.0], [71.5, -16.2], [75.0, -18.0], [81.0, -18.6], [87.0, -18.6], [93.0, -19.3], [99.0, -19.0], [100.5, -16.6]]),
        // 꼭대기
        line(36.0, &[[62.4, -23.0], [65.0, -19.8], [66.4, -21.4], [68.0, -22.6]]),
        line(36.0, &[[58.0, -22.5], [62.4, -23.0], [65.2, -23.0], [68.0, -22.6], [74.0, -23.0], [81.0, -22.5]]),
    ];
    for (n, foot, head) in [(0, None, v(34.6, 12.0, -7.5)), (1, None, v(105.4, 12.0, -7.5)), (2, Some(v(34.6, 12.0, -7.5)), v(18.0, 16.5, -9.9)), (3, Some(v(105.4, 12.0, -7.5)), v(122.0, 16.5, -9.9)), (4, Some(v(34.0, 12.0, -11.0)), v(70.0, 24.0, -14.0)), (5, Some(v(106.0, 12.0, -11.0)), v(70.0, 24.0, -14.0)), (6, Some(v(100.5, 24.0, -16.6)), v(65.0, 36.0, -19.8))] {
        all.push(foot.into_iter().chain(flight(n, &[head])).collect());
    }
    all
}

/// 수평으로 잰 거리.
pub(super) fn flat(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}
