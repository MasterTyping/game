//! 장면을 바꾸는 연출. 층과 상점은 성문이 닫혔다 열리고, 방 문에서는 층의 원소가 화면을 휩쓴다.
//!
//! 성문은 `assets/door.py`로 조각해 미리 그린 그림이고, 여닫는 일과 빛은 `door.wgsl`이 화면 위에 한 번 덮어 그린다.

use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, Vec4};
use sim::DT;
use sim::camera::{Pose, smooth};
use sim::castle::Place;
use sim::shop::Curtain;
use wgpu::*;

use crate::render::{Rect, upload};
use crate::ui::project;

/// 셰이더의 `Veil`과 같다. 무엇인지는 거기에 적혀 있다.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Veil {
    screen: Vec4,
    door: Vec4,
    light: Vec4,
    show: Vec4,
    beat: Vec4,
    rects: [Vec4; 2],
    focus: [Vec4; 2],
}

impl Veil {
    /// 뒤의 장면이 하나도 비치지 않는지.
    pub fn opaque(&self) -> bool {
        self.show.x == 1.0 && self.door.y == 0.0 || self.show.y == 1.0 || self.beat.y == 1.0
    }

    /// 문이나 놀이를 가린 구름의 짙기.
    pub fn cloudy(&self) -> f32 {
        self.show.y
    }

    /// 횃불과 안개는 규칙이 멈춰도 움직이므로 시각을 따로 준다.
    pub fn at(mut self, time: f32) -> Self {
        // 오래 켜 두어도 무늬가 뭉개지지 않게 되감는다.
        self.screen.w = time % 600.0;
        self
    }
}

/// 다 닫힌 문을 보는 눈의 거리와, 문턱을 넘은 자리. 셰이더의 렌즈와 맞아야 한다.
const FAR: f32 = 2.4142;
const THROUGH: f32 = -0.2;
/// 문짝이 활짝 열린 각. 이만큼 열고 문턱에 서면 문이 화면에 남지 않는다.
const WIDE: f32 = 1.83;

/// 시작을 누른 뒤 성으로 날아가다가 구름 속에서 문 앞에 닿는 틱과, 구름이 다 걷히는 틱.
pub const FLIGHT: u32 = 74;
pub const LANDED: u32 = 98;
/// 날아가는 동안 번개가 한 번 치는 틱. 누르기 바로 전의 번개와 1초는 떨어진다.
pub const STRIKE: u32 = 60;

/// `from`에서 `to`까지 0에서 1로 부드럽게 간다.
fn ramp(t: f32, from: u32, to: u32) -> f32 {
    smooth(((t - from as f32) / (to - from) as f32).clamp(0.0, 1.0))
}

/// 층을 옮기는 성문. `t`는 두 틱 사이의 위치다.
pub fn gate(c: &Curtain, t: f32, calm: bool) -> Veil {
    let now = c.before as f32 + (c.ticks - c.before) as f32 * t;
    let b = c.beats;
    let opening = ((now - b.open as f32) / (b.done - b.open) as f32).clamp(0.0, 1.0);
    let crest = ramp(now, b.swap + 2, b.swap + (b.open - b.swap) / 2 + 2) * (1.0 - ramp(now, b.open + 8, b.done));
    if calm {
        let shown = ramp(now, 0, b.shut) * (1.0 - ramp(now, b.open, b.done));
        return Veil { door: Vec4::new(FAR, 0.0, 0.0, 0.0), light: Vec4::new(crest, 1.0, 0.0, 0.0), show: Vec4::new(shown, 0.0, 0.0, place(c.to)), beat: Vec4::new(-1.0, 0.0, 1.0, 0.0), ..Veil::default() };
    }
    let closing = (now / b.shut as f32).min(1.0);
    // 묵직한 문은 천천히 움직이기 시작해 점점 빨라지다가 부딪친다. 열릴 때는 부드럽게 서고, 문이 비켜난 다음 앞으로 나아간다.
    let angle = WIDE * if opening > 0.0 { smooth(opening.powf(0.85).min(1.0)) } else { 1.0 - closing.powf(2.4) };
    let pushed = smooth(((opening - 0.22) / 0.78).max(0.0));
    let eye = if opening > 0.0 { FAR + (THROUGH - FAR) * pushed } else { THROUGH + (FAR - THROUGH) * smooth((closing * 1.12).min(1.0)) };
    let since = |tick: u32| (now - tick as f32) * DT;
    let jolt = |s: f32, much: f32| if s > 0.0 { much * (-s * 11.0).exp() * (s * 62.0).sin() } else { 0.0 };
    let bolted = ramp(now, b.shut + 3, b.shut + 11) * (1.0 - ramp(now, b.open - 10, b.open - 1));
    let shake = Vec2::new(jolt(since(b.shut), 0.006), jolt(since(b.shut), 0.020) + jolt(since(b.shut + 10), 0.004));
    // 열리기 바로 전에 문틈으로 먼저 샌다.
    let spill = ramp(now, b.open - 14, b.open + 6) * (1.0 - smooth(((opening - 0.12) / 0.88).max(0.0)));
    let bits = smooth((opening / 0.18).min(1.0)) * (1.0 - smooth(((opening - 0.55) / 0.45).max(0.0)));
    Veil {
        door: Vec4::new(eye, angle, shake.x, shake.y),
        light: Vec4::new(crest, bolted, 0.0, spill),
        show: Vec4::new(1.0, 0.0, 0.0, place(c.to)),
        beat: Vec4::new(since(b.shut), 0.0, 0.0, bits),
        ..Veil::default()
    }
}

/// 가는 곳의 이름이 보이는 정도.
pub fn named(c: &Curtain, t: f32) -> f32 {
    let now = c.before as f32 + (c.ticks - c.before) as f32 * t;
    ramp(now, c.beats.swap + 6, c.beats.swap + 18) * (1.0 - ramp(now, c.beats.open + 2, c.beats.open + 14))
}

/// 시작 화면에서 성으로 날아간다. `under`는 이미 이어받은 문이고, 구름은 문 앞에서 걷힌다.
pub fn flight(now: f32, to: Place, under: Option<Veil>, calm: bool) -> Veil {
    let still = Veil { door: Vec4::new(FAR, 0.0, 0.0, 0.0), light: Vec4::new(0.0, 1.0, 0.0, 0.0), show: Vec4::new(0.0, 0.0, 0.0, place(to)), beat: Vec4::new(-1.0, 0.0, f32::from(calm), 0.0), ..Veil::default() };
    let mut veil = under.unwrap_or(still);
    // 이어받은 문은 닫히는 소리 없이 이미 닫혀 있었다.
    veil.beat.x = -1.0;
    if calm {
        veil.show.x = if under.is_some() { veil.show.x } else { ramp(now, 0, FLIGHT - 8) };
        return veil;
    }
    let covered = FLIGHT - 3;
    if under.is_none() {
        veil.show.x = f32::from(now >= covered as f32);
        // 문이 아직 구름 속에 있을 때부터 빗장이 걸려 있다.
        veil.light.y = 1.0;
    }
    if now < LANDED as f32 {
        veil.door.x = FAR + 0.22 * (1.0 - ramp(now, covered, LANDED));
        veil.door.z = 0.0;
        veil.door.w = 0.0;
        veil.light.y = 1.0;
    }
    let s = now * DT;
    let fast = FLIGHT as f32 * DT;
    // 점점 빨라지다가 문 앞에서 스르르 멎는다.
    let gone = if s < fast { 0.55 * s * s } else { 0.55 * fast * fast + 1.1 * fast * 0.5 * (1.0 - (-(s - fast) / 0.5).exp()) };
    veil.show.y = ramp(now, 48, covered) * (1.0 - ramp(now, FLIGHT, LANDED));
    veil.show.z = gone;
    let flash = (now - STRIKE as f32) * DT;
    veil.light.z = if flash > 0.0 { (flash / 0.07).min(1.0) * (-(flash - 0.07).max(0.0) * 5.0).exp() } else { 0.0 };
    veil
}

/// 화면마다 자리와, 그 화면의 사람이 보이는 곳. 함께 보는 화면에서는 둘의 사이고, 사람이 막 나간 화면에서는 가운데다.
pub fn focus(views: &[(Pose, Rect)], people: &[Vec3]) -> Vec<(Rect, Vec2)> {
    views.iter().enumerate().map(|(n, &(pose, rect))| {
        let mine = if views.len() == 1 { people } else { people.get(n..=n).unwrap_or_default() };
        let spots: Vec<Vec2> = mine.iter().filter_map(|&at| project(pose, rect, at)).collect();
        (rect, if spots.is_empty() { rect.0 + rect.1 / 2.0 } else { spots.iter().sum::<Vec2>() / spots.len() as f32 })
    }).collect()
}

/// 방 문. `views`는 화면마다 자리와, 그 안에서 모여들 곳이다.
pub fn sweep(cover: f32, at: Place, views: &[(Rect, Vec2)], calm: bool) -> Veil {
    let mut veil = Veil { show: Vec4::new(0.0, 0.0, 0.0, place(at)), beat: Vec4::new(-1.0, smooth(cover), f32::from(calm), 0.0), ..Veil::default() };
    for (n, &((low, size), focus)) in views.iter().enumerate() {
        veil.rects[n] = Vec4::new(low.x, low.y, size.x, size.y);
        veil.focus[n] = focus.clamp(low, low + size).extend(0.0).extend(0.0);
    }
    veil
}

fn place(place: Place) -> f32 {
    place as u32 as f32
}

/// 문짝, 왼쪽 문틀, 오른쪽 문틀의 달빛과 횃불. 셰이더의 순서와 같다.
const ART: [&[u8]; 6] = [
    include_bytes!("../assets/door/leaf_moon.jpg"),
    include_bytes!("../assets/door/leaf_torch.jpg"),
    include_bytes!("../assets/door/left_moon.jpg"),
    include_bytes!("../assets/door/left_torch.jpg"),
    include_bytes!("../assets/door/right_moon.jpg"),
    include_bytes!("../assets/door/right_torch.jpg"),
];
const FORM: [&[u8]; 3] = [include_bytes!("../assets/door/leaf_form.png"), include_bytes!("../assets/door/left_form.png"), include_bytes!("../assets/door/right_form.png")];
const CRESTS: &[u8] = include_bytes!("../assets/door/crests.png");

pub struct Doors {
    pipeline: RenderPipeline,
    group: BindGroup,
    veil: Buffer,
}

impl Doors {
    pub fn new(device: &Device, queue: &Queue, format: TextureFormat) -> Self {
        let shader = device.create_shader_module(include_wgsl!("door.wgsl"));
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState { format, blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        // 그림마다 따로 풀어 켜는 시간을 줄인다.
        let read = |all: &[&'static [u8]]| -> Vec<image::RgbaImage> {
            let jobs: Vec<_> = all.iter().map(|&bytes| std::thread::spawn(move || image::load_from_memory(bytes).expect("문의 그림을 읽을 수 없습니다").into_rgba8())).collect();
            jobs.into_iter().map(|job| job.join().expect("문의 그림을 읽을 수 없습니다")).collect()
        };
        let art = upload(device, queue, read(&ART), TextureFormat::Rgba8UnormSrgb);
        let form = upload(device, queue, read(&FORM), TextureFormat::Rgba8Unorm);
        let crests = image::load_from_memory(CRESTS).expect("문장을 읽을 수 없습니다").into_luma8();
        let size = Extent3d { width: crests.width(), height: crests.height(), depth_or_array_layers: 1 };
        let crest = device.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        queue.write_texture(crest.as_image_copy(), &crests, TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size.width), rows_per_image: None }, size);
        let sampler = device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::Linear, ..Default::default() });
        let veil = device.create_buffer(&BufferDescriptor { label: None, size: size_of::<Veil>() as u64, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry { binding: 0, resource: veil.as_entire_binding() },
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&art) },
                BindGroupEntry { binding: 2, resource: BindingResource::TextureView(&form) },
                BindGroupEntry { binding: 3, resource: BindingResource::TextureView(&crest.create_view(&Default::default())) },
                BindGroupEntry { binding: 4, resource: BindingResource::Sampler(&sampler) },
            ],
        });
        Self { pipeline, group, veil }
    }

    /// `encode`는 화면 형식이 sRGB로 바꿔 주지 않으면 1이다.
    pub fn draw(&self, queue: &Queue, pass: &mut RenderPass, veil: &Veil, size: Vec2, encode: f32) {
        queue.write_buffer(&self.veil, 0, bytemuck::bytes_of(&Veil { screen: Vec4::new(size.x, size.y, encode, veil.screen.w), ..*veil }));
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::World;
    use sim::level::Level;

    /// 문이 화면 밖에서 들어와 화면 밖으로 나가고, 다 덮인 동안에만 장면이 바뀌며, 튀지 않는다.
    #[test]
    fn doors_come_and_go_without_a_jump() {
        for place in [Place::Garden, Place::Shop] {
            let mut w = World::new(Level::of(Place::Hub));
            w.join(0);
            w.depart(place, 0);
            let mut old: Option<Veil> = None;
            let mut frames = 0;
            while let Some(c) = w.curtain() {
                for t in [0.0, 0.5, 1.0] {
                    let v = gate(&c, t, false);
                    let (eye, angle) = (v.door.x, v.door.y);
                    assert!(old.is_some_and(|o| (o.door.x - eye).abs() < 0.12 && (o.door.y - angle).abs() < 0.10) || old.is_none() && eye == THROUGH && angle == WIDE, "{} {v:?}", c.ticks);
                    if c.ticks > c.beats.shut && c.ticks <= c.beats.open {
                        assert_eq!((eye, angle), (FAR, 0.0), "{}", c.ticks);
                    }
                    assert_eq!(gate(&c, t, true).door, Vec4::new(FAR, 0.0, 0.0, 0.0));
                    old = Some(v);
                    frames += 1;
                }
                w.step(Default::default());
            }
            let last = old.unwrap();
            assert!(frames > 200 && w.place() == place && (last.door.x - THROUGH).abs() < 0.01 && (last.door.y - WIDE).abs() < 0.01 && last.light.w < 0.01, "{last:?}");
        }
    }

    /// 2P가 나가도 그 화면은 다 닫힐 때까지 남는다.
    #[test]
    fn a_view_whose_player_left_closes_on_its_middle() {
        let pose = Pose::new(Vec3::new(0.0, 4.0, 10.0), Vec3::ZERO);
        let views = [0.0, 640.0].map(|x| (pose, (Vec2::new(x, 0.0), Vec2::new(640.0, 720.0))));
        let spots = focus(&views, &[Vec3::X]);
        assert!(spots[0].1.x > 330.0, "{spots:?}");
        assert_eq!(spots[1].1, Vec2::new(960.0, 360.0));
    }

    /// 날아가는 동안 번개는 한 번만 부드럽게 번쩍이고, 차분하게 두면 번쩍이지도 다가가지도 않는다.
    #[test]
    fn the_flight_flashes_once_and_calm_never_does() {
        let glow: Vec<f32> = (0..LANDED * 4).map(|n| flight(n as f32 / 4.0, Place::Garden, None, false).light.z).collect();
        let peak = (0..glow.len()).max_by(|&a, &b| glow[a].total_cmp(&glow[b])).unwrap();
        assert!(glow[peak] > 0.9 && glow[..peak].is_sorted() && glow[peak..].iter().rev().is_sorted());
        // 문이 나타날 때는 구름이 다 덮고 있다.
        assert!(flight((FLIGHT - 3) as f32, Place::Garden, None, false).show.y == 1.0 && flight(LANDED as f32, Place::Garden, None, false).show.y == 0.0);
        for n in 0..LANDED {
            let v = flight(n as f32, Place::Garden, None, true);
            assert!(v.light.z == 0.0 && v.show.y == 0.0 && v.door.x == FAR);
        }
    }
}
