//! 에피소드마다의 날씨와 시각. 새 층은 `of`에 한 줄을 더해 아래의 표에서 하나를 고른다.
//! 방의 빛(`hall::shine`), 하늘과 안개와 비와 잎(`shader.wgsl`의 `Scene::air`), 떠도는 것(`roof_air`)이 모두 이 표만 읽는다.

use std::sync::LazyLock;

use glam::{Quat, Vec3, Vec4};
use sim::World;
use sim::castle::Place;

use crate::fx;
use crate::hall::Tone;
use crate::models::{instance, random};
use crate::render::{GLOW, Instance, POUR};
use crate::shapes::Shape::Ball;

#[derive(PartialEq, Debug)]
pub struct Weather {
    /// 아래와 위에서 고루 비추는 빛, 해나 달의 빛, 안개의 빛깔과 1m마다의 짙기, 물기.
    pub tone: Tone,
    /// 해나 달이 있는 쪽. 그림자도 하늘의 해도 이 자리를 따른다.
    pub sun: [f32; 3],
    /// 먼 것이 하늘빛에 다 잠기는 거리(m).
    pub far: f32,
    pub horizon: [f32; 3],
    pub zenith: [f32; 3],
    /// 구름의 그늘진 쪽과 볕 드는 쪽.
    pub shade: [f32; 3],
    pub crest: [f32; 3],
    /// 해나 달의 둘레에 번지는 빛.
    pub glow: [f32; 3],
    /// 해나 달의 얼굴. w가 0이면 구름에 가려 없고, 1이면 해, 2면 얼룩이 있는 달이다.
    pub disc: [f32; 4],
    /// 검은 옷이 어두운 배경에서 떨어져 보이게 사람의 윤곽에 두르는 빛. 넷째는 멀리 있는 사람에게 저마다의 빛깔을 두르는 세기다.
    pub rim: [f32; 4],
    pub stars: f32,
    /// 구름이 덮은 정도. 0은 맑음, 1은 온통이다.
    pub cover: f32,
    /// 해 질 녘을 1로 친 바람. 잎과 구름과 연기와 빗줄기가 따른다. 1.65를 넘으면 잎이 `render::touches`의 몫을 벗어난다.
    pub wind: f32,
    /// 비의 세기. 0은 오지 않는다.
    pub rain: f32,
    /// 드물게 치는 번개.
    pub bolts: bool,
}

/// 비가 갠 해 질 녘. 빛이 바래고 쓸쓸하다.
pub static DUSK: Weather = Weather {
    tone: Tone { low: [0.250, 0.238, 0.245], high: [0.460, 0.480, 0.540], key: [3.30, 2.25, 1.36], mist: [0.46, 0.42, 0.40], density: 0.0012, wet: 0.75 },
    sun: [-0.80, 0.42, -0.36],
    far: 900.0,
    horizon: [0.60, 0.53, 0.48],
    zenith: [0.150, 0.200, 0.290],
    shade: [0.190, 0.195, 0.235],
    crest: [0.66, 0.57, 0.52],
    glow: [0.42, 0.23, 0.08],
    disc: [0.98, 0.80, 0.56, 1.0],
    rim: [0.42, 0.38, 0.36, 1.0],
    stars: 0.0,
    cover: 0.46,
    wind: 1.0,
    rain: 0.0,
    bolts: false,
};

/// 우물 마당의 저녁. `DUSK`보다 하늘이 붉고 어두워 마을의 등이 보이고, 해는 높다. 위에서 드는 볕이 이길 때마다 한 층씩 더 깊이 내려간다.
pub static WELL: Weather = Weather {
    tone: Tone { low: [0.530, 0.465, 0.415], high: [0.860, 0.800, 0.790], key: [4.00, 2.70, 1.60], mist: [0.40, 0.31, 0.25], density: 0.0022, wet: 0.75 },
    sun: [-0.60, 0.743, -0.27],
    far: 900.0,
    horizon: [0.56, 0.39, 0.27],
    zenith: [0.080, 0.110, 0.180],
    shade: [0.120, 0.115, 0.150],
    crest: [0.58, 0.38, 0.27],
    glow: [0.42, 0.23, 0.08],
    disc: [0.98, 0.80, 0.56, 1.0],
    rim: [0.30, 0.27, 0.25, 1.0],
    stars: 0.0,
    cover: 0.58,
    wind: 1.0,
    rain: 0.0,
    bolts: false,
};

/// 구름이 낮게 깔린 아침. 산이 켜켜이 안개에 녹는다.
pub static FOG: Weather = Weather {
    tone: Tone { low: [0.300, 0.310, 0.320], high: [0.620, 0.650, 0.680], key: [0.42, 0.41, 0.38], mist: [0.50, 0.53, 0.55], density: 0.0100, wet: 0.65 },
    sun: [0.45, 0.70, -0.55],
    far: 420.0,
    horizon: [0.60, 0.625, 0.635],
    zenith: [0.42, 0.455, 0.485],
    shade: [0.50, 0.53, 0.555],
    crest: [0.67, 0.69, 0.70],
    glow: [0.10, 0.095, 0.080],
    disc: [0.0; 4],
    rim: [0.30, 0.33, 0.36, 1.0],
    stars: 0.0,
    cover: 0.85,
    wind: 0.35,
    rain: 0.0,
    bolts: false,
};

/// 달이 밝은 밤. 젖은 데가 번득이고 등불이 따뜻하다.
pub static MOON: Weather = Weather {
    tone: Tone { low: [0.050, 0.062, 0.095], high: [0.105, 0.140, 0.215], key: [0.62, 0.80, 1.18], mist: [0.050, 0.075, 0.120], density: 0.0022, wet: 0.85 },
    sun: [0.52, 0.56, -0.64],
    far: 1100.0,
    horizon: [0.095, 0.145, 0.225],
    zenith: [0.012, 0.024, 0.062],
    shade: [0.020, 0.032, 0.060],
    crest: [0.200, 0.265, 0.360],
    glow: [0.10, 0.14, 0.20],
    disc: [0.95, 0.98, 1.0, 2.0],
    rim: [0.34, 0.46, 0.66, 1.0],
    stars: 1.0,
    cover: 0.22,
    wind: 0.6,
    rain: 0.0,
    bolts: false,
};

/// 밤의 폭풍. 비가 들이치고 구름이 달리며, 드물게 번개가 친다.
pub static STORM: Weather = Weather {
    tone: Tone { low: [0.070, 0.082, 0.105], high: [0.150, 0.180, 0.230], key: [0.34, 0.42, 0.56], mist: [0.095, 0.118, 0.150], density: 0.0065, wet: 1.0 },
    sun: [0.40, 0.78, -0.48],
    far: 620.0,
    horizon: [0.135, 0.165, 0.205],
    zenith: [0.030, 0.040, 0.060],
    shade: [0.110, 0.135, 0.168],
    crest: [0.165, 0.198, 0.245],
    glow: [0.02, 0.03, 0.04],
    disc: [0.0; 4],
    rim: [0.40, 0.50, 0.64, 1.0],
    stars: 0.0,
    cover: 0.92,
    wind: 1.65,
    rain: 1.0,
    bolts: true,
};

/// 폭풍이 걷히는 새벽. 갈라진 구름 사이로 첫 볕이 든다.
pub static DAWN: Weather = Weather {
    tone: Tone { low: [0.185, 0.175, 0.210], high: [0.330, 0.350, 0.450], key: [2.30, 1.42, 0.88], mist: [0.42, 0.35, 0.37], density: 0.0030, wet: 0.95 },
    sun: [0.86, 0.27, -0.43],
    far: 700.0,
    horizon: [0.70, 0.49, 0.41],
    zenith: [0.090, 0.130, 0.260],
    shade: [0.115, 0.115, 0.170],
    crest: [0.80, 0.52, 0.42],
    glow: [0.62, 0.30, 0.10],
    disc: [1.0, 0.80, 0.52, 1.0],
    rim: [0.46, 0.38, 0.40, 1.0],
    stars: 0.0,
    cover: 0.62,
    wind: 0.8,
    rain: 0.0,
    bolts: false,
};

/// 갠 다음 날의 밝은 아침.
pub static CLEAR: Weather = Weather {
    tone: Tone { low: [0.270, 0.265, 0.250], high: [0.360, 0.425, 0.540], key: [1.56, 1.42, 1.20], mist: [0.52, 0.62, 0.74], density: 0.0008, wet: 0.35 },
    sun: [0.56, 0.68, 0.47],
    far: 1600.0,
    horizon: [0.60, 0.71, 0.82],
    zenith: [0.080, 0.210, 0.500],
    shade: [0.50, 0.56, 0.65],
    crest: [0.95, 0.95, 0.94],
    glow: [0.22, 0.19, 0.12],
    disc: [1.0, 0.97, 0.88, 1.0],
    rim: [0.30, 0.34, 0.40, 0.3],
    stars: 0.0,
    cover: 0.24,
    wind: 0.7,
    rain: 0.0,
    bolts: false,
};

const PRESETS: [(&str, &Weather); 6] = [("dusk", &DUSK), ("fog", &FOG), ("moon", &MOON), ("storm", &STORM), ("dawn", &DAWN), ("clear", &CLEAR)];

/// 확인용. `--weather=fog`: 표를 따르는 층의 날씨를 바꾼다.
static ASKED: LazyLock<Option<&Weather>> = LazyLock::new(|| {
    let name = std::env::args().find_map(|a| a.strip_prefix("--weather=").map(str::to_owned))?;
    Some(PRESETS.iter().find(|p| p.0 == name).expect("--weather에는 dusk, fog, moon, storm, dawn, clear 가운데 하나를 적어 주세요").1)
});

/// 이 에피소드의 날씨. 없으면 예전 층이라 `hall::tone`의 빛을 그대로 쓴다.
pub fn of(place: Place) -> Option<&'static Weather> {
    let own = match place {
        Place::Roof => &DUSK,
        Place::Well => &WELL,
        Place::Belfry => &FOG,
        // 무대만은 옛 온실의 빛을 쓴다(`hall::sky`).
        Place::Glass => &MOON,
        Place::Keep => &STORM,
        Place::Steeple => &DAWN,
        Place::Summit => &CLEAR,
        _ => return None,
    };
    Some(ASKED.unwrap_or(own))
}

/// 하늘의 번개가 자리를 바꾸는 간격(초). 셰이더의 `STRIKE`와 같아야 한다.
const STRIKE: f32 = 4.3;
/// 그 가운데 이만큼에 한 번만 친다.
const RARE: f32 = 4.0;

impl Weather {
    /// 번개가 비추는 밝기(0~1).
    pub fn flash(&self, time: f32) -> f32 {
        let turn = (time / STRIKE).floor();
        let age = time - turn * STRIKE;
        if !self.bolts || turn % RARE != 1.0 || age > 0.7 {
            return 0.0;
        }
        (age / 0.05).min(1.0) * (-(age - 0.05).max(0.0) * 6.5).exp()
    }

    /// 셰이더의 `Scene::air`.
    pub fn air(&self, flash: f32) -> [Vec4; 7] {
        let v = |c: [f32; 3], lit: f32, w: f32| (Vec3::from(c) + Vec3::new(0.30, 0.36, 0.50) * flash * lit).extend(w);
        [
            v(self.horizon, 0.7, self.cover),
            v(self.zenith, 0.3, self.stars),
            v(self.shade, 0.3, self.wind),
            v(self.crest, 1.0, self.rain),
            v(self.glow, 0.0, flash),
            self.disc.into(),
            self.rim.into(),
        ]
    }
}

/// 눈을 둘러싼 네 겹의 빗줄기와, 사람 둘레의 땅에서 튀는 물. 비가 없는 날씨에는 아무것도 넣지 않는다.
// shortcut: 빗줄기는 지붕 밑에 선 눈앞에도 내린다, 들어가는 집이 생기면 눈 위가 막혔는지 재어 거둔다
pub fn rain(out: &mut Vec<Instance>, world: &World, weather: &Weather, time: f32) {
    if weather.rain == 0.0 || crate::keep::dry(world) {
        return;
    }
    let splash = (Vec3::from(weather.tone.high) * 1.7 + Vec3::from(weather.tone.key) * 0.3).min(Vec3::ONE);
    let mut seen = vec![];
    for feet in world.players.iter().flatten().map(|p| p.pos) {
        const CELL: f32 = 1.3;
        const SIDE: i32 = 13;
        let home = (feet / CELL).floor().as_ivec3();
        for n in 0..SIDE * SIDE {
            let (x, z) = (home.x + n % SIDE - SIDE / 2, home.z + n / SIDE - SIDE / 2);
            let seed = (x.wrapping_mul(7919)).wrapping_add(z.wrapping_mul(104_729)) as u32;
            // 칸마다 제 때에 튀고, 튈 때마다 자리를 옮긴다.
            let life = time * 1.6 + random(seed) * 9.0;
            let (turn, p) = (life as u32, life.fract() * 1.6 / 0.32);
            let luck = |k: u32| random(seed.wrapping_add(turn.wrapping_mul(131)).wrapping_add(k));
            if p >= 1.0 || luck(1) > weather.rain || seen.contains(&(x, z)) {
                continue;
            }
            seen.push((x, z));
            let from = Vec3::new((x as f32 + luck(2)) * CELL, feet.y + 5.0, (z as f32 + luck(3)) * CELL);
            if let Some(ground) = world.level.ground_below(from) {
                let size = 0.12 + 0.12 * luck(4);
                fx::sprite(out, from - Vec3::Y * (ground.dist - size * 0.42), size, (splash, 0.7), (13, luck(5), p));
            }
        }
    }
    pour(out, if world.calm { 2 } else { 4 });
}

/// 눈을 둘러싼 빗줄기를 먼 것부터 `shells`겹.
pub fn pour(out: &mut Vec<Instance>, shells: usize) {
    // 자리는 셰이더가 눈에 맞춘다. 먼 겹부터 그린다.
    // 화면을 차분하게 두면 눈앞을 스치는 두 겹은 내리지 않는다.
    for (n, radius) in [34.0, 15.0, 6.5, 2.8].into_iter().enumerate().take(shells) {
        let shell = instance(Ball, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(7000.0), Vec4::new(radius, n as f32, 0.0, 0.5), GLOW);
        out.push(Instance { form: POUR, ..shell });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::level::Level;

    /// 잎이 `render::touches`가 받아 주는 0.3m를 넘지 않는 바람.
    const GALE: f32 = 1.65;

    #[test]
    fn every_preset_stays_in_bounds() {
        for (name, w) in PRESETS {
            assert!((0.0..=GALE).contains(&w.wind) && (0.0..=1.0).contains(&w.cover) && (0.0..=1.0).contains(&w.rain), "{name}");
            assert!(w.sun[1] > 0.1 && w.far > 0.0 && w.tone.density < 0.05, "{name}");
            // 검은 옷이 묻히지 않게 어느 날씨에도 윤곽의 빛이 있다.
            assert!(w.rim[..3].iter().sum::<f32>() > 0.8, "{name}");
        }
        assert!([Place::Hub, Place::Garden, Place::Clock, Place::Crystal, Place::Heart, Place::Rooms, Place::Shop, Place::Throne].into_iter().all(|p| of(p).is_none()));
        assert!(of(Place::Roof) == Some(&DUSK) && of(Place::Well) == Some(&WELL) && of(Place::Belfry) == Some(&FOG) && of(Place::Glass) == Some(&MOON) && of(Place::Keep) == Some(&STORM) && of(Place::Steeple) == Some(&DAWN) && of(Place::Summit) == Some(&CLEAR));
    }

    #[test]
    fn lightning_is_rare_and_shares_the_clock_of_the_sky() {
        assert!(include_str!("shader.wgsl").contains(&format!("const STRIKE = {STRIKE:?};")));
        let lit = (0..6000).filter(|n| STORM.flash(*n as f32 * 0.05) > 0.1).count();
        assert!((1..150).contains(&lit), "{lit}");
        assert!((0..6000).all(|n| DUSK.flash(n as f32 * 0.05) == 0.0));
    }

    /// 표가 비를 부를 때만 내리고, 넣는 수가 정해져 있다.
    #[test]
    fn rain_is_cheap() {
        let mut world = World::new(Level::of(Place::Roof));
        [0, 1].into_iter().for_each(|i| world.join(i));
        for (name, w) in PRESETS {
            let mut out = vec![];
            rain(&mut out, &world, w, 3.0);
            let drawn = if w.rain > 0.0 { 5..150 } else { 0..1 };
            assert!(drawn.contains(&out.len()) && out.iter().all(|i| i.model.is_finite()), "{name} {}", out.len());
        }
    }
}
