//! 정원의 무너진 쪽: 지붕이 반쯤 내려앉은 신자석, 지하 서고인 미로, 성벽의 긴 회랑.

use super::*;

/// 골짜기의 바퀴 방, 무너진 신자석, 지붕이 내려앉은 자리, 높은 성가대석. 좁은 토막은 길의 바로 옆까지 벽을 당긴다.
pub const MEADOW: Hall = Hall {
    sections: &[
        section(0.0, 95.0, 22.0, 32.0, 1, Kind::Broken).narrow(21.3, 6.3),
        section(95.0, 204.0, 29.0, 38.0, 2, Kind::Broken),
        section(204.0, 314.0, 29.0, 38.0, 2, Kind::Open),
        section(314.0, END, 42.0, 52.0, 1, Kind::Broken).narrow(21.3, 0.0),
    ],
    step: 15.67, shut: 0.6, pit: -24.0, lights: 0.0, lit: Some(3), glass: [1.0, 1.8, 1.0, 0.35], ..HALL
};
/// 가운데 새장 위의 구멍으로 달빛이 떨어지는 지하 서고와, 책장 사이의 긴 통로.
/// 위에서 보는 카메라의 눈보다 천장이 낮아야 사람을 가리지 않는다.
pub const MAZE: Hall = Hall {
    sections: &[section(0.0, 65.0, 16.0, 24.0, 3, Kind::Broken), section(65.0, END, 12.0, 18.0, 1, Kind::Vault).narrow(25.3, 25.3)],
    step: 8.0, moon: Moon::Oculus { at: Vec2::new(44.6, 12.9), radius: 7.0 }, lights: 48.0, ..HALL
};
/// 긴 회랑, 두 줄 다리의 홀, 큰 탑의 밑, 무너지는 회랑.
pub const WALL: Hall = Hall {
    sections: &[
        section(0.0, 184.0, 14.0, 22.0, 3, Kind::Broken),
        section(184.0, 367.0, 25.0, 35.0, 3, Kind::Broken),
        section(367.0, 388.0, 51.0, 61.0, 3, Kind::Vault),
        section(388.0, END, 38.0, 48.0, 3, Kind::Broken),
    ],
    step: 14.0, shut: 0.6, pit: -20.0, lights: 0.0, lit: Some(3), glass: [1.0, 1.8, 1.0, 0.35], ..HALL
};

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
