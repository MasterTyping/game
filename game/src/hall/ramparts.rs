//! 정원의 무너진 쪽: 지붕이 반쯤 내려앉은 신자석, 지붕이 사라진 엉겅퀴밭, 하늘로 오르는 성벽.

use super::*;

/// 골짜기의 바퀴 방, 무너진 신자석, 지붕이 내려앉은 자리, 높은 성가대석. 좁은 토막은 길의 바로 옆까지 벽을 당긴다.
pub const MEADOW: Hall = Hall {
    sections: &[
        section(0.0, 204.0, 29.0, 38.0, 2, Kind::Broken),
        section(204.0, 314.0, 29.0, 38.0, 2, Kind::Open),
        section(314.0, END, 42.0, 52.0, 1, Kind::Broken).narrow(21.3, 0.0),
    ],
    step: 15.67, shut: 0.6, pit: -24.0, lights: 0.0, lit: Some(2), glass: [1.0, 1.8, 1.0, 0.35], ..HALL
};
/// 지붕이 모두 내려앉아 달빛이 고루 드는 마당과, 남은 벽.
pub const MAZE: Hall = Hall { sections: &[section(0.0, END, 17.0, 26.0, 2, Kind::Open)], step: 8.5, moon: Moon::Open, shine: 0.7, shut: 0.35, pit: -12.0, lights: 0.0, ..HALL };
/// 하늘로 감아 오르는 성벽. 벽도 지붕도 없이 달빛과 안개 속에 선다.
pub const WALL: Hall = Hall { sections: &[section(0.0, END, 70.0, 80.0, 1, Kind::Open)], step: 14.0, bare: [true; 4], moon: Moon::Open, shine: 0.8, shut: 0.0, pit: -26.0, lights: 0.0, ..HALL };

#[cfg(test)]
mod tests {
    use super::*;
    use sim::level::Level;

    /// 손으로 놓은 촛대는 땅에 서고, 문과 스위치와 이정표를 가리지 않는다.
    #[test]
    fn stands_keep_off_the_way() {
        let level = Level::of(Place::Garden);
        let floor = level.floor.as_ref().unwrap();
        for room in [2, 3, 5] {
            for i in crate::models::scenery(&level, Some(room)).iter().filter(|i| i.shape == IronCandelabrum as u32) {
                let at = i.model.w_axis.truncate();
                let x = at.x - floor.span(room)[0];
                let ground = level.ground_below(at + Vec3::Y * 0.5).map(|g| g.dist);
                assert!(ground.is_some_and(|d| (d - 0.5).abs() < 0.12), "{room}: {x} {at} {ground:?}");
                let busy = level.switches.iter().map(|s| s.pos).chain(floor.camps.iter().copied()).chain(floor.coins.iter().copied());
                let near = busy.filter(|p| (p.y - at.y).abs() < 3.0).map(|p| (p - at).with_y(0.0).length()).fold(f32::MAX, f32::min);
                assert!(near > 1.8, "{room}: {x} {at} {near}");
            }
        }
    }
}
