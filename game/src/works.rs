//! 층마다 새로 짓는 장치의 모형과 그림과 소리를 모으는 자리.
//!
//! 층을 짓는 사람은 제 층의 `works.rs`와 `Shape`의 제 칸만 고친다. 모형을 읽는 `shapes`와 소리를 만드는 `sound`,
//! 방을 꾸미는 `dressing`은 여기의 표를 차례로 훑으므로 층이 늘어도 달라지지 않는다.

use glam::Vec3;
use sim::World;
use sim::castle::Place;

use crate::render::Instance;
use crate::shapes::Shape;
use crate::sound::Note;
use crate::{belfry, clock, crystal, garden, glass, heart, hub, keep, roof, shops, steeple, summit, throne, well};

pub struct Works {
    /// 새 GLB 파일마다 `(파일, 모형들)`. 모형의 차례는 `Shape`의 제 칸에 적은 차례와 같아야 한다.
    pub kits: &'static [(&'static [u8], &'static [(Shape, &'static str)])],
    /// 벽의 기둥과 창이 비켜 설 큰 모형이 차지하는 자리. 여기 없으면 그 자리에 다른 소품이 겹칠 수 있다.
    pub standing: &'static [(Shape, [Vec3; 2])],
    /// 풀이나 돌조각처럼 가까이 되풀이되어도 티가 나지 않는 모형.
    pub plain: &'static [Shape],
    /// 벽이나 단의 옆에서 튀어나오는 모형. 딛고 설 턱으로 보이는 자리에 놓이지 않는지 시험이 본다.
    #[cfg_attr(not(test), allow(dead_code))]
    pub jutting: &'static [Shape],
    /// 매 프레임 그리는 장치. 마지막 둘은 숨 쉬고 일렁이는 것의 시각(초)과, 지난 틱에서 지금까지의 0~1이다.
    /// 돌거나 미끄러지는 세트도 여기서 그린다. 방마다의 장치 한도에 든다.
    pub scene: fn(&mut Vec<Instance>, &World, f32, f32),
    /// `Event::Cue(n)`이 난 자리에 피는 빛. 뒤의 셋은 `n`, 지난 틱, 씨앗이다. `NOTICE_TICKS` 안에 사라져야 한다.
    pub cue: fn(&mut Vec<Instance>, Vec3, u8, f32, u32),
    /// `Event::Cue(n)`의 소리: 가장 큰 값(0.2~0.7)과 음표. `n`은 이 표의 차례다. 음표가 없으면 소리가 없다.
    pub sounds: &'static [(f32, &'static [Note])],
}

/// 차례는 `Shape`의 칸과 같다.
pub static LANES: [Works; 14] = [garden::works::WORKS, clock::works::WORKS, crystal::works::WORKS, heart::works::WORKS, throne::works::WORKS, hub::works::WORKS, shops::works::WORKS, roof::WORKS, well::WORKS, belfry::WORKS, glass::WORKS, keep::WORKS, steeple::WORKS, summit::WORKS];

/// 처음부터 다시 만든 일곱 곳. 층마다 도는 시험이 함께 쓴다.
#[cfg(test)]
pub const FLOORS: [Place; 7] = [Place::Roof, Place::Well, Place::Belfry, Place::Glass, Place::Keep, Place::Steeple, Place::Summit];

/// `LANES`에서 이 층의 차례. 극장이 있는 층계는 정원의 것이다.
pub fn lane(place: Place) -> usize {
    match place {
        Place::Garden | Place::Rooms => 0,
        Place::Clock => 1,
        Place::Crystal => 2,
        Place::Heart => 3,
        Place::Throne => 4,
        Place::Hub => 5,
        Place::Shop => 6,
        Place::Roof => 7,
        Place::Well => 8,
        Place::Belfry => 9,
        Place::Glass => 10,
        Place::Keep => 11,
        Place::Steeple => 12,
        Place::Summit => 13,
    }
}

pub fn of(world: &World) -> Option<&'static Works> {
    world.level.floor.as_ref().map(|f| &LANES[lane(f.place)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 제 칸의 빛은 알림이 사라지기 전에 지고, 깨진 값을 그리지 않는다.
    #[test]
    fn every_cue_blooms_and_fades() {
        for (lane, works) in LANES.iter().enumerate() {
            for n in 0..=u8::MAX {
                for age in [0.5, 3.5, 20.5, sim::NOTICE_TICKS as f32] {
                    let mut out = vec![];
                    (works.cue)(&mut out, Vec3::ONE, n, age, 7);
                    assert!(out.iter().all(|i| i.model.is_finite() && i.color.is_finite()), "{lane} {n}");
                    assert!(age < sim::NOTICE_TICKS as f32 || out.is_empty(), "{lane} {n}: {age}틱 뒤에도 남는다");
                }
            }
        }
    }
}
