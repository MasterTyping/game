//! 기본 도형을 여러 개씩 한꺼번에 그리는 렌더러.

use std::cell::Cell;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use sim::camera::{LENS, Pose};
use wgpu::*;
use winit::window::Window;

use crate::door::{Doors, Veil};
use crate::post::{self, Glow, HDR, Post, SHADE};
use crate::settings::{DETAILS, Graphics, SHADOWS};
use crate::shapes::{self, Meshes, Shape, Vertex};
use crate::ui::{self, ATLAS_SIZE, Quad};

// `Instance::material` 값. 셰이더와 같아야 한다.
pub const PLAIN: u32 = 0;
pub const TERRAIN: u32 = 1;
pub const SKY: u32 = 2;
pub const GLOW: u32 = 3;
/// 바람에 흔들린다.
pub const GRASS: u32 = 4;
/// `GLOW`의 `Instance::form`: 흐르는 물과 색유리.
pub const RUNNING: u32 = 1;
pub const GLAZED: u32 = 2;
/// `PLAIN`의 `Instance::form`: 초록 잎이 단풍으로 물든 나무.
pub const BLOSSOM: u32 = 3;
/// `PLAIN`의 `Instance::form`: 붓질 없이 맑게 칠한 정령의 몸.
pub const CLEAR: u32 = 4;
/// `PLAIN`의 `Instance::form`: 그늘에 묻히지 않는 정령의 눈.
pub const EYES: u32 = 5;
/// `BRICK`의 `Instance::form`: 방 바깥의 축대와 먼 성. 색으로 벽돌과 바위와 지붕과 불 켜진 창을 가린다.
pub const FAR: u32 = 1;
/// `PLAIN`의 `Instance::form`: 제 빛을 조금 내는 동전과 팻말.
pub const LUCENT: u32 = 6;
/// CRYSTAL의 `form`. 면의 빛깔을 살리고, 빛의 띠가 움직이는 몸에 붙어 다닌다.
pub const FACET: u32 = 2;
/// `PLAIN`의 `Instance::form`: 안내판. 지나온 것은 눈에 가까워지면 통째로 사라진다.
pub const BOARD: u32 = 7;
/// 눈에 가까워지면 윗면과 빛나는 속까지 통째로 사라지는 저장 등불.
pub const WHOLE: u32 = 8;
/// 발밑의 둥근 그늘.
pub const SOFT: u32 = 9;
/// 시작 화면의 성을 그린 판. `GLOW`와 함께 쓴다.
pub const PLATE: u32 = 4;
pub const CRYSTAL: u32 = 5;
/// `CRYSTAL`의 `Instance::form`: 대시로 깨는 얼음. 색 자리에 크기의 절반을 담는다.
pub const FROZEN: u32 = 1;
pub const WOOD: u32 = 6;
pub const STONE: u32 = 7;
pub const CLIFF: u32 = 8;
/// 층마다 다른 색의 성벽. 윗면은 판석이다.
pub const BRICK: u32 = 9;
pub const BUBBLE: u32 = 10;
/// 원소의 옷을 입는 캐릭터. `Instance::form`에 옷과 연출의 진행을 담는다.
pub const HERO: u32 = 11;
pub const FLAME: u32 = 12;
/// 이글거리는 힘. 보스의 공격처럼 닿으면 위험한 것에 쓴다.
pub const ENERGY: u32 = 13;
/// 기본 적의 몸. `Instance::form`은 `critters::Coat`가 만든다.
pub const SPIRIT: u32 = 14;
// 여기부터는 빛이다. 깊이를 적지 않고 앞뒤 면을 모두 그린다. 색의 w는 세기다.
/// 몸을 부풀린 껍질.
pub const AURA: u32 = 15;
pub const RIBBON: u32 = 16;
pub const PILLAR: u32 = 17;
/// 윗면에 그리는 마법진.
pub const RUNE: u32 = 18;
/// 늘 카메라를 보는 작은 그림.
pub const SPRITE: u32 = 19;
/// 얇고 비치는 것. 물의 지느러미와 바람의 목도리다.
pub const FIN: u32 = 20;
/// 문 너머의 복도. 상자의 앞면(+z)에 그린다.
pub const HALL: u32 = 21;
/// 날아가는 것의 꼬리. 원뿔의 뾰족한 끝이 뒤다.
pub const TRAIL: u32 = 22;
/// 타오르는 불. 카메라를 보는 판이고, 행렬에 담는 것은 셰이더의 `vs`에 적혀 있다. 색의 w는 불의 높이다.
pub const BLAZE: u32 = 23;
/// 상자 안에 부피로 그리는 힘. `fx::Bulk`가 종류다.
pub const VOLUME: u32 = 24;

/// 해가 있는 방향과, 밤에 성을 비스듬히 비추는 빛의 방향.
const SUN: Vec3 = Vec3::new(0.42, 0.80, 0.43);
const NIGHT: Vec3 = Vec3::new(0.66, 0.58, 0.48);
/// 그림자를 그리는 범위의 절반(m). 넓을수록 흐려진다.
const SHADOW_REACH: f32 = 50.0;

const DEPTH: TextureFormat = TextureFormat::Depth32Float;
// shortcut: 도형 수를 고정한다, 레벨이 이보다 커지면 버퍼를 늘린다
/// 이보다 좁은 화면에서는 가로 시야가 줄지 않게 세로 시야를 넓힌다.
const MIN_ASPECT: f32 = 1.1;
/// 위아래로 나눈 납작한 화면에서는 몸이 작아지지 않게 세로 시야를 이 비율에 맞춰 좁힌다.
const MAX_ASPECT: f32 = 2.2;
/// 분할 화면 사이의 간격(픽셀).
const DIVIDER: f32 = 6.0;
/// 화면과 그림자마다 보이는 것을 따로 담으므로, 방에 놓인 것보다 여러 배로 잡는다.
const MAX_INSTANCES: usize = 131072;
/// 반지름이 바라보는 곳까지 거리의 이 비율보다 작은 것은 그림자를 만들지 않는다. 0.6m면 30m까지다.
const SHADOW_SPECK: f32 = 0.02;
/// 반지름이 거리의 이 비율보다 작거나 지름이 이 픽셀보다 작은 소품과 풀꽃은 그리지 않는다.
const SPECK: f32 = 0.004;
const SPECK_PIXELS: f32 = 8.0;
pub const MAX_BONES: usize = 2048;
// shortcut: 넘치는 화면 요소는 그리지 않는다, 글자가 잘리면 버퍼를 늘린다
const MAX_QUADS: usize = 8192;
/// 화면 요소로 쓰는 그림의 한 변(픽셀).
const PICTURE_SIZE: u32 = 384;
/// 풀, 절벽, 돌, 나무, 벽돌의 굴곡과 하늘의 구름. 셰이더의 텍스처 번호와 순서가 같아야 하고, 구름은 맨 끝이다.
const RELIEFS: [&[u8]; 6] = [
    include_bytes!("../assets/textures/grass_relief.jpg"),
    include_bytes!("../assets/textures/cliff_relief.jpg"),
    include_bytes!("../assets/textures/stone_relief.jpg"),
    include_bytes!("../assets/textures/wood_relief.jpg"),
    include_bytes!("../assets/textures/brick_relief.jpg"),
    include_bytes!("../assets/textures/clouds.png"),
];
/// 틀과 아이콘. 제 텍스처에서 읽고, 그림 묶음의 맨 앞에도 번호를 맞추려고 넣는다.
const SKIN: &[u8] = include_bytes!("../assets/skin.png");

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Instance {
    pub model: Mat4,
    pub color: Vec4,
    pub material: u32,
    /// `Frame::bones`에서 이 도형의 첫 뼈가 있는 자리 + 1. 0이면 뼈가 없다.
    pub bones: u32,
    /// `HERO`부터의 재질이 쓰는 값. `forms::pack`이 만든다.
    pub form: u32,
    /// `Shape`를 숫자로 바꾼 값. 셰이더는 쓰지 않는다.
    pub shape: u32,
}

impl Instance {
    /// 그리는 순서. 불투명한 것은 도형끼리 모으고, 반투명한 것과 빛은 넣은 순서대로 뒤에 그린다. 문의 복도는 앞의 방울을 덮지 않게 반투명한 것과 함께 그린다.
    pub fn order(&self) -> (u32, u32) {
        if self.material >= AURA && self.material != HALL { (2, 0) } else if self.color.w < 1.0 || self.material == HALL { (1, 0) } else { (0, self.shape) }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    view_proj: Mat4,
    sun_view_proj: Mat4,
    /// w는 시각(초).
    eye: Vec4,
    /// w는 `Sky`의 번호.
    sun: Vec4,
    /// 이 화면의 왼쪽 위와 크기(픽셀).
    rect: Vec4,
    /// 이 화면에서 가려지면 안 되는 사람. w가 0이면 없다.
    heroes: [Vec4; 2],
}

/// 왼쪽 위와 크기(픽셀).
pub type Rect = (Vec2, Vec2);

/// 방 바깥의 날씨. 값은 셰이더의 `scene.sun.w`이고, 하늘과 안개와 구름바다가 함께 바뀐다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sky {
    /// 시작 화면의 폭풍 치는 밤
    Night = 1,
    /// 달이 뜬 푸른 저녁
    Evening = 0,
    /// 심장의 보랏빛 폭풍
    Violet = -1,
    /// 화면을 차분하게 둔 심장. 번개가 치지 않는다.
    Hush = -2,
    /// 옥좌의 새벽
    Dawn = -3,
}

/// 한 번에 그릴 것.
pub struct Frame {
    /// 화면마다 눈과 바라보는 곳, 왼쪽 위와 크기(픽셀).
    pub views: Vec<(Pose, Rect)>,
    /// 그 위에 겹쳐 그리는 작은 화면.
    pub inset: Option<(Pose, Rect)>,
    /// 두 사람의 자리. 앞을 가린 벽을 뚫어 보인다. w가 0이면 없고, 1보다 크면 그만큼 넓게 뚫는다.
    pub heroes: [Vec4; 2],
    /// 같은 도형이 이어져 있을수록 빠르고, 반투명한 것은 맨 뒤에 있어야 한다.
    pub instances: Vec<Instance>,
    pub bones: Vec<Mat4>,
    /// 3D 위에 차례대로 겹쳐 그린다.
    pub ui: Vec<Quad>,
    /// 장면을 바꾸는 동안 화면을 덮는 것과, 그 밑에 깔리는 `ui`의 수.
    pub veil: Option<Veil>,
    pub under: usize,
    /// 시각(초).
    pub time: f32,
    /// 방 바깥의 날씨.
    pub sky: Sky,
}

/// 분할 화면 하나가 쓰는 것.
struct View {
    scene: Buffer,
    shadow: TextureView,
    shadow_group: BindGroup,
    main_group: BindGroup,
    clear_group: BindGroup,
    light_group: BindGroup,
    /// 깊이를 읽으므로 창의 크기가 바뀌면 다시 만든다.
    shade_group: BindGroup,
}

/// 3D 장면을 그리는 파이프라인.
struct Passes {
    main: RenderPipeline,
    clear: RenderPipeline,
    light: RenderPipeline,
    shadow: RenderPipeline,
    shade: RenderPipeline,
}

/// 모든 화면이 함께 읽는 텍스처.
struct Art {
    textures: TextureView,
    picture_sampler: Sampler,
    shadow_sampler: Sampler,
}

pub struct Renderer {
    /// 그림 파일로 저장할 때는 창이 없다.
    surface: Option<Surface<'static>>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    graphics: Graphics,
    shader: ShaderModule,
    passes: Passes,
    art: Art,
    /// 마지막은 작은 화면의 것이다.
    views: [View; 3],
    vertices: Buffer,
    indices: Buffer,
    /// 도형마다 `indices`에서 차지하는 범위.
    shapes: Vec<Range<u32>>,
    /// 도형마다 감싼 공의 가운데와 반지름.
    spheres: Vec<Vec4>,
    instances: Buffer,
    bones: Buffer,
    color: TextureView,
    depth: TextureView,
    post: Post,
    glow: Glow,
    ui_pipeline: RenderPipeline,
    ui_group: BindGroup,
    ui_screen: Buffer,
    quads: Buffer,
    doors: Doors,
    glyphs: Texture,
    /// GPU에 올린 글자 수.
    glyphs_sent: Cell<usize>,
    /// 화면이나 GPU를 잃어 새로 만들어야 한다.
    pub lost: bool,
}

impl Renderer {
    /// 창이 없으면 `capture`로만 그린다. `pictures`는 `Ui::picture`에서 번호로 쓸 PNG들이다.
    pub fn new(window: Option<Arc<Window>>, width: u32, height: u32, pictures: &[&[u8]], graphics: Graphics) -> Self {
        let instance = wgpu::Instance::new(InstanceDescriptor::new_without_display_handle());
        let surface = window.map(|w| instance.create_surface(w).expect("화면 표면을 만들 수 없습니다"));
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: surface.as_ref(),
            ..Default::default()
        }))
        .expect("사용할 수 있는 GPU가 없습니다");
        println!("GPU: {}", adapter.get_info().name);
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor::default()))
            .expect("GPU 장치를 열 수 없습니다");
        let (width, height) = (width.max(1), height.max(1));
        let config = match &surface {
            Some(surface) => {
                let mut config =
                    surface.get_default_config(&adapter, width, height).expect("GPU가 이 창을 지원하지 않습니다");
                config.present_mode = present(graphics);
                surface.configure(&device, &config);
                config
            }
            None => SurfaceConfiguration {
                usage: TextureUsages::RENDER_ATTACHMENT,
                format: TextureFormat::Rgba8UnormSrgb,
                color_space: Default::default(),
                width,
                height,
                present_mode: PresentMode::Fifo,
                desired_maximum_frame_latency: 2,
                alpha_mode: Default::default(),
                view_formats: vec![],
            },
        };

        let shader = device.create_shader_module(include_wgsl!("shader.wgsl"));
        let passes = passes(&device, &shader, graphics);
        let buffer = |size: usize, usage| {
            device.create_buffer(&BufferDescriptor {
                label: None,
                size: size as u64,
                usage: usage | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let Meshes { vertices: mesh, ranges: shapes, mut textures } = shapes::build();
        let spheres = shapes.iter().map(|r| sphere(&mesh[r.start as usize..r.end as usize])).collect();
        let (mesh, order) = weld(&mesh, &shapes);
        let vertices = buffer(size_of_val(&mesh[..]), BufferUsages::VERTEX);
        queue.write_buffer(&vertices, 0, bytemuck::cast_slice(&mesh));
        let indices = buffer(size_of_val(&order[..]), BufferUsages::INDEX);
        queue.write_buffer(&indices, 0, bytemuck::cast_slice(&order));
        let instances = buffer(size_of::<Instance>() * MAX_INSTANCES, BufferUsages::VERTEX);
        let bones = buffer(size_of::<Mat4>() * MAX_BONES, BufferUsages::STORAGE);
        textures.extend(RELIEFS.map(|bytes| image::load_from_memory(bytes).expect("텍스처를 읽을 수 없습니다").into_rgba8()));
        let textures = upload(&device, &queue, textures, TextureFormat::Rgba8UnormSrgb);
        let picture_sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            // 비스듬히 보는 바닥이 뭉개지지 않게 한다.
            anisotropy_clamp: 8,
            ..Default::default()
        });
        let shadow_sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            compare: Some(CompareFunction::LessEqual),
            ..Default::default()
        });
        let post = Post::new(&device, config.format);
        let Targets { color, depth, glow } = targets(&device, &post, &config, graphics);
        let art = Art { textures, picture_sampler, shadow_sampler };
        let views = views(&device, &passes, &art, &bones, &depth, graphics);

        let ui_shader = device.create_shader_module(include_wgsl!("ui.wgsl"));
        let ui_pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState {
                module: &ui_shader,
                entry_point: None,
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: size_of::<Quad>() as u64,
                    step_mode: VertexStepMode::Instance,
                    attributes: &vertex_attr_array![
                        0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4,
                        5 => Float32, 6 => Float32, 7 => Uint32, 8 => Uint32
                    ],
                })],
            },
            primitive: PrimitiveState { topology: PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &ui_shader,
                entry_point: None,
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: config.format,
                    blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let quads = buffer(size_of::<Quad>() * MAX_QUADS, BufferUsages::VERTEX);
        let ui_screen = buffer(size_of::<Vec4>(), BufferUsages::UNIFORM);
        let glyphs = device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width: ATLAS_SIZE, height: ATLAS_SIZE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let pictures = std::iter::once(&SKIN)
            .chain(pictures)
            .map(|png| {
                let picture = image::load_from_memory(png).expect("그림을 읽을 수 없습니다");
                // 머그샷은 이미 이 크기다. 맨 앞의 틀은 번호를 맞추는 자리일 뿐, `skin`에서 읽는다.
                picture.resize_exact(PICTURE_SIZE, PICTURE_SIZE, image::imageops::FilterType::Nearest).into_rgba8()
            })
            .collect();
        let pictures = upload(&device, &queue, pictures, TextureFormat::Rgba8UnormSrgb);
        let ui_sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            ..Default::default()
        });
        let skin = image::load_from_memory(SKIN).expect("틀 그림을 읽을 수 없습니다").into_rgba8();
        let skin = upload(&device, &queue, vec![skin], TextureFormat::Rgba8UnormSrgb);
        let ui_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &ui_pipeline.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry { binding: 0, resource: ui_screen.as_entire_binding() },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&glyphs.create_view(&Default::default())),
                },
                BindGroupEntry { binding: 2, resource: BindingResource::TextureView(&pictures) },
                BindGroupEntry { binding: 3, resource: BindingResource::Sampler(&ui_sampler) },
                BindGroupEntry { binding: 4, resource: BindingResource::TextureView(&skin) },
            ],
        });
        let doors = Doors::new(&device, &queue, config.format);
        Self {
            lost: false,
            surface,
            device,
            queue,
            config,
            graphics,
            shader,
            passes,
            art,
            views,
            vertices,
            indices,
            shapes,
            spheres,
            instances,
            bones,
            color,
            depth,
            post,
            glow,
            ui_pipeline,
            ui_group,
            ui_screen,
            quads,
            doors,
            glyphs,
            glyphs_sent: Cell::new(0),
        }
    }

    /// 그리는 화면의 크기(픽셀). `Ui`는 이 크기로 만든다.
    pub fn size(&self) -> Vec2 {
        Vec2::new(self.config.width as f32, self.config.height as f32)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        // 최소화하면 크기가 0이 된다.
        if width == 0 || height == 0 {
            return;
        }
        (self.config.width, self.config.height) = (width, height);
        if let Some(surface) = &self.surface {
            surface.configure(&self.device, &self.config);
        }
        Targets { color: self.color, depth: self.depth, glow: self.glow } = targets(&self.device, &self.post, &self.config, self.graphics);
        for view in &mut self.views {
            view.shade_group = shade_group(&self.device, &self.passes.shade, &view.scene, &self.depth);
        }
    }

    /// 바뀐 설정을 따른다.
    pub fn follow(&mut self, graphics: Graphics) {
        // 겹쳐 뽑는 수는 파이프라인에 박혀 있다.
        if graphics.smooth != self.graphics.smooth {
            self.passes = passes(&self.device, &self.shader, graphics);
        }
        self.graphics = graphics;
        self.config.present_mode = present(graphics);
        // 새로 만든 그림은 검게 시작하므로, 끈 빛 번짐이 남지 않는다.
        self.resize(self.config.width, self.config.height);
        self.views = views(&self.device, &self.passes, &self.art, &self.bones, &self.depth, graphics);
    }

    /// 창에 그린다. 그릴 수 없는 상태면 `false`.
    pub fn draw(&mut self, scene: &Frame) -> bool {
        let Some(surface) = &self.surface else { return false };
        let (frame, stale) = match surface.get_current_texture() {
            CurrentSurfaceTexture::Success(frame) => (frame, false),
            CurrentSurfaceTexture::Suboptimal(frame) => (frame, true),
            CurrentSurfaceTexture::Outdated => {
                surface.configure(&self.device, &self.config);
                return false;
            }
            // GPU를 잃으면 `Lost`가 아니라 `Validation`으로 온다.
            CurrentSurfaceTexture::Lost | CurrentSurfaceTexture::Validation => {
                self.lost = true;
                return false;
            }
            _ => return false,
        };
        let commands = self.render(&frame.texture.create_view(&Default::default()), scene);
        self.queue.submit([commands.finish()]);
        self.queue.present(frame);
        if stale {
            surface.configure(&self.device, &self.config);
        }
        true
    }

    /// 창 없이 그린 그림을 돌려준다.
    pub fn capture(&self, frame: &Frame) -> image::RgbaImage {
        let (width, height) = (self.config.width, self.config.height);
        let size = Extent3d { width, height, depth_or_array_layers: 1 };
        let texture = self.device.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: self.config.format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        // GPU는 한 줄을 256바이트 단위로 맞춰 내보낸다.
        let row = (width * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&BufferDescriptor {
            label: None,
            size: u64::from(row * height),
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut commands = self.render(&texture.create_view(&Default::default()), frame);
        commands.copy_texture_to_buffer(
            texture.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buffer,
                layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            size,
        );
        self.queue.submit([commands.finish()]);
        buffer.map_async(MapMode::Read, .., |result| result.expect("그림을 읽을 수 없습니다"));
        self.device.poll(PollType::wait_indefinitely()).expect("GPU가 응답하지 않습니다");
        let data = buffer.get_mapped_range(..).expect("그림을 읽을 수 없습니다");
        let pixels = data.chunks(row as usize).flat_map(|line| &line[..width as usize * 4]).copied().collect();
        image::RgbaImage::from_raw(width, height, pixels).expect("그림 크기가 맞지 않습니다")
    }

    /// 확인용. 창 없이 `times`번 그리고, 명령을 보내서 GPU가 다 그릴 때까지 걸린 시간(ms)의 가운데 값을 돌려준다.
    pub fn bench(&self, frame: &Frame, times: usize) -> f32 {
        let screen = target(&self.device, self.config.width, self.config.height, 1, self.config.format, TextureUsages::RENDER_ATTACHMENT);
        let mut took: Vec<f32> = (0..times).map(|_| {
            let start = std::time::Instant::now();
            self.queue.submit([self.render(&screen, frame).finish()]);
            self.device.poll(PollType::wait_indefinitely()).expect("GPU가 응답하지 않습니다");
            start.elapsed().as_secs_f32() * 1000.0
        }).collect();
        took.sort_by(f32::total_cmp);
        took[times / 2]
    }

    fn render(&self, screen: &TextureView, frame: &Frame) -> CommandEncoder {
        let Frame { views, inset, heroes, instances, bones, ui, veil, under, time, sky } = frame;
        self.queue.write_buffer(&self.bones, 0, bytemuck::cast_slice(&bones[..bones.len().min(MAX_BONES)]));
        // 3D 장면은 설정에 따라 창보다 작게 그린 뒤 `post`에서 늘린다.
        let inner = inner(&self.config, self.graphics);
        let shrink = inner / self.size();
        let shrunk = |(at, size): Rect| (at * shrink, size * shrink);
        let mut shots: Vec<_> = self.views.iter().zip(views.iter().map(|&(view, rect)| (view, shrunk(rect)))).collect();
        let main = shots.len();
        shots.extend(inset.map(|(view, rect)| (&self.views[2], (view, shrunk(rect)))));
        let sun = if *sky == Sky::Night { NIGHT } else { SUN }.normalize();
        let shadow_size = SHADOWS[self.graphics.shadow as usize];
        for (n, &(View { scene: buffer, .. }, (pose, (at, size)))) in shots.iter().enumerate() {
            // 나눠 볼 때는 제 사람만, 함께 보면 둘 다다.
            let own = |i: usize| if n < main && (main == 1 || i == n) { heroes[i] } else { Vec4::ZERO };
            let scene = Scene {
                view_proj: view_proj(pose, size),
                sun_view_proj: sun_view(sun, shadow_size, pose),
                eye: pose.eye.extend(*time),
                sun: sun.extend(*sky as i32 as f32),
                rect: Vec4::new(at.x, at.y, size.x, size.y),
                heroes: std::array::from_fn(own),
            };
            self.queue.write_buffer(buffer, 0, bytemuck::bytes_of(&scene));
        }
        let solid = instances.partition_point(|i| i.order().0 == 0);
        let lights = instances.partition_point(|i| i.order().0 < 2);
        let around: Vec<Vec4> = instances.iter().map(|i| reach(self.spheres[i.shape as usize], i)).collect();
        let mut seen = vec![];
        // 화면마다 불투명한 것, 반투명한 것, 빛의 차례다. 넘치면 뒤에 담는 그림자부터 빠진다.
        let lists: Vec<_> = shots
            .iter()
            .map(|&(_, (pose, (_, size)))| {
                let lens = view_proj(pose, size);
                // 좁은 렌즈에서는 먼 것도 크게 보인다.
                let speck = (SPECK / half(LENS)).max(SPECK_PIXELS / size.y) * half(pose.lens);
                // 안내판의 글자는 작은 도형을 모은 것이라 획이 빠지면 안 된다.
                let small = |i: &Instance| i.shape >= Shape::OakTree as u32 || i.shape == Shape::Bush as u32 || i.shape == Shape::Flower as u32;
                let large = |i: &Instance, at: Vec3, reach: f32| !small(i) || reach > at.distance(pose.eye) * speck;
                [0..solid, solid..lights, lights..instances.len()].map(|range| pick(&mut seen, (instances, &around), range, lens, large))
            })
            .collect();
        let shadows: Vec<_> = shots
            .iter()
            .map(|&(_, (pose, _))| {
                if self.graphics.shadow == 0 {
                    // 빈 그림자 지도는 모두 햇빛이다.
                    return vec![];
                }
                let casts = |i: &Instance, at: Vec3, reach: f32| !matches!(i.material, SKY | GLOW | FLAME | ENERGY) && reach > at.distance(pose.target) * SHADOW_SPECK;
                pick(&mut seen, (instances, &around), 0..solid, sun_view(sun, shadow_size, pose), casts)
            })
            .collect();
        self.queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&seen));

        let mut encoder = self.device.create_command_encoder(&Default::default());
        for (&(view, _), draws) in shots.iter().zip(&shadows) {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &view.shadow,
                    depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.passes.shadow);
            pass.set_bind_group(0, &view.shadow_group, &[]);
            self.draw_shapes(&mut pass, draws);
        }
        // 작은 화면은 깊이를 지우고 그 위에 다시 그린다.
        for (first, shots, lists) in [(true, &shots[..main], &lists[..main]), (false, &shots[main..], &lists[main..])] {
            if shots.is_empty() {
                continue;
            }
            let last = !first || inset.is_none();
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &self.color,
                    depth_slice: None,
                    resolve_target: (last && self.graphics.smooth).then_some(&self.glow.scene),
                    ops: Operations {
                        load: if first { LoadOp::Clear(Color::BLACK) } else { LoadOp::Load },
                        store: if last && self.graphics.smooth { StoreOp::Discard } else { StoreOp::Store },
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            for (&(view, (_, (at, size))), [solid, clear, light]) in shots.iter().zip(lists) {
                pass.set_viewport(at.x, at.y, size.x, size.y, 0.0, 1.0);
                pass.set_pipeline(&self.passes.main);
                pass.set_bind_group(0, &view.main_group, &[]);
                self.draw_shapes(&mut pass, solid);
                pass.set_pipeline(&self.passes.clear);
                pass.set_bind_group(0, &view.clear_group, &[]);
                self.draw_shapes(&mut pass, clear);
                pass.set_pipeline(&self.passes.light);
                pass.set_bind_group(0, &view.light_group, &[]);
                self.draw_shapes(&mut pass, light);
            }
            drop(pass);
            // 작은 화면이 깊이를 지우기 전에 큰 화면의 그늘을 먼저 그린다.
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &self.glow.shade,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations { load: if first { LoadOp::Clear(Color::WHITE) } else { LoadOp::Load }, store: StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.passes.shade);
            let half = (inner / 2.0).floor().max(Vec2::ONE);
            for &(view, (_, (at, size))) in shots.iter().filter(|_| self.graphics.shade) {
                if let Some([x, y, width, height]) = post::inside((at / 2.0, size / 2.0), half) {
                    pass.set_bind_group(0, &view.shade_group, &[]);
                    pass.set_scissor_rect(x, y, width, height);
                    pass.draw(0..3, 0..1);
                }
            }
        }
        let rects: Vec<Rect> = views.iter().map(|v| v.1).collect();
        self.post.draw(&mut encoder, &self.glow, screen, &rects, self.size(), self.graphics.glow);
        self.draw_ui(&mut encoder, screen, &ui[..ui.len().min(MAX_QUADS)], (veil.as_ref(), *under));
        encoder
    }

    fn draw_ui(&self, encoder: &mut CommandEncoder, screen: &TextureView, quads: &[Quad], (veil, under): (Option<&Veil>, usize)) {
        self.glyphs_sent.set(ui::new_glyphs(self.glyphs_sent.get(), |[x, y, width, height], pixels| {
            self.queue.write_texture(
                TexelCopyTextureInfo { origin: Origin3d { x, y, z: 0 }, ..self.glyphs.as_image_copy() },
                pixels,
                TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(ATLAS_SIZE), rows_per_image: None },
                Extent3d { width, height, depth_or_array_layers: 1 },
            );
        }));
        let format = self.config.format;
        let encode = f32::from(u8::from(format == format.remove_srgb_suffix()));
        self.queue.write_buffer(&self.ui_screen, 0, bytemuck::bytes_of(&self.size().extend(encode).extend(0.0)));
        self.queue.write_buffer(&self.quads, 0, bytemuck::cast_slice(quads));
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(RenderPassColorAttachment {
                view: screen,
                depth_slice: None,
                resolve_target: None,
                ops: Operations { load: LoadOp::Load, store: StoreOp::Store },
            })],
            ..Default::default()
        });
        let lay = |pass: &mut RenderPass, range: Range<usize>| {
            pass.set_pipeline(&self.ui_pipeline);
            pass.set_bind_group(0, &self.ui_group, &[]);
            pass.set_vertex_buffer(0, self.quads.slice(..));
            pass.draw(0..4, range.start as u32..range.end as u32);
        };
        let under = if veil.is_some() { under.min(quads.len()) } else { quads.len() };
        lay(&mut pass, 0..under);
        if let Some(veil) = veil {
            self.doors.draw(&self.queue, &mut pass, veil, self.size(), encode);
            lay(&mut pass, under..quads.len());
        }
    }

    fn draw_shapes(&self, pass: &mut RenderPass, draws: &[Draw]) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_vertex_buffer(1, self.instances.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        for (shape, range) in draws {
            pass.draw_indexed(self.shapes[*shape as usize].clone(), 0, range.clone());
        }
    }
}

/// 한 번에 그리는 도형 하나와, 인스턴스 버퍼에서 이어진 범위.
type Draw = (u32, Range<u32>);

/// `range`에서 `lens`에 비치고 `keep`이 남기는 것을 `seen`에 차례 그대로 옮겨 담는다. `keep`은 감싼 공의 가운데와 반지름도 받는다.
fn pick(seen: &mut Vec<Instance>, (instances, around): (&[Instance], &[Vec4]), range: Range<usize>, lens: Mat4, keep: impl Fn(&Instance, Vec3, f32) -> bool) -> Vec<Draw> {
    let planes = planes(lens);
    let mut draws: Vec<Draw> = vec![];
    for (i, ball) in instances[range.clone()].iter().zip(&around[range]) {
        let (middle, reach) = (ball.truncate(), ball.w);
        if seen.len() == MAX_INSTANCES || !keep(i, middle, reach) || !planes.iter().all(|p| p.dot(middle.extend(1.0)) > -reach) {
            continue;
        }
        let at = seen.len() as u32;
        match draws.last_mut() {
            Some((shape, range)) if *shape == i.shape => range.end = at + 1,
            _ => draws.push((i.shape, at..at + 1)),
        }
        seen.push(*i);
    }
    draws
}

/// 도형 안에서 똑같은 정점을 하나로 모은다. 모으지 않으면 세모마다 꼭짓점 셋을 모두 새로 셈한다. `ranges`는 그대로 쓰며, 도형이 놓인 차례와 달라도 된다.
fn weld(mesh: &[Vertex], ranges: &[Range<u32>]) -> (Vec<Vertex>, Vec<u32>) {
    let (mut kept, mut order) = (vec![], vec![0; mesh.len()]);
    for range in ranges {
        let mut seen = HashMap::new();
        let range = range.start as usize..range.end as usize;
        for (v, slot) in mesh[range.clone()].iter().zip(&mut order[range]) {
            *slot = *seen.entry(bytemuck::cast::<_, [u8; size_of::<Vertex>()]>(*v)).or_insert_with(|| {
                kept.push(*v);
                kept.len() as u32 - 1
            });
        }
    }
    (kept, order)
}

/// 점들을 감싼 공.
fn sphere(vertices: &[Vertex]) -> Vec4 {
    let points = || vertices.iter().map(|v| v.position);
    let (low, high) = points().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), p| (low.min(p), high.max(p)));
    let middle = low.midpoint(high);
    middle.extend(points().map(|p| p.distance(middle)).fold(0.0, f32::max))
}

/// 놓인 도형을 감싼 공. 넉넉하게 잡아 보이는 것을 버리지 않는다.
fn reach(sphere: Vec4, i: &Instance) -> Vec4 {
    let size = (0..3).map(|n| i.model.col(n).truncate().length_squared()).fold(0.0, f32::max).sqrt();
    // 팔다리를 뻗으면 서 있는 모형보다 커진다.
    let bound = if i.bones > 0 { 2.0 } else { 1.0 };
    // 째깍은 몸이 화면 밖에 있어도 뻗은 바늘이 보일 수 있다.
    let needle = if matches!(i.shape, s if s == Shape::JekkakNib as u32) { sim::clock::LASH + 1.0 } else { 0.0 };
    // 셰이더가 흔들거나 부풀리는 만큼
    let sway = match i.material {
        AURA | BLAZE => 1.3,
        GRASS | FLAME | FIN | SPRITE => 0.3,
        _ => 0.0,
    };
    i.model.transform_point3(sphere.truncate()).extend(sphere.w * size * bound + sway + needle)
}

/// 화면에 담기는 공간을 두른 여섯 면. 안쪽이 양수다.
fn planes(lens: Mat4) -> [Vec4; 6] {
    let [x, y, z, w] = [0, 1, 2, 3].map(|i| lens.row(i));
    [w + x, w - x, w + y, w - y, z, w - z].map(|p| p / p.truncate().length())
}

/// 두 화면을 가르는 모양. `open`은 0이면 앞 화면만, 1이면 반반이다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Split {
    pub open: f32,
    /// 위아래로 나눈다.
    pub stacked: bool,
}

/// 화면마다 왼쪽 위와 크기(픽셀). 거의 닫힌 둘째 화면은 없는 것으로 친다.
pub fn view_rects(screen: Vec2, split: Split) -> Vec<Rect> {
    let axis = if split.stacked { Vec2::Y } else { Vec2::X };
    let long = screen.dot(axis);
    let second = (long - DIVIDER) / 2.0 * split.open;
    if second < long * 0.03 {
        return vec![(Vec2::ZERO, screen)];
    }
    let first = long - DIVIDER - second;
    let wide = |part: f32| screen + axis * (part - long);
    vec![(Vec2::ZERO, wide(first)), (axis * (first + DIVIDER), wide(second))]
}

/// 위아래로 나눈 화면의 렌즈.
pub fn flatten(pose: Pose, size: Vec2) -> Pose {
    let narrow = (MAX_ASPECT * size.y / size.x).min(1.0);
    Pose { lens: (half(pose.lens) * narrow).atan().to_degrees() * 2.0, ..pose }
}

/// 세로 시야 절반의 기울기.
pub fn half(lens: f32) -> f32 {
    (lens / 2.0).to_radians().tan()
}

/// 멀리서 열리는 문을 비추는 작은 창의 왼쪽 위와 크기(픽셀). `part`만큼 가운데에서 벌어진다.
pub fn window_rect(screen: Vec2, part: f32, stacked: bool) -> Rect {
    let k = (screen.x / 1280.0).min(screen.y / 720.0);
    let full = Vec2::new(400.0, 225.0) * k;
    // 위쪽 가운데의 지도 바로 밑이다. 위아래로 나눈 화면에서는 사람을 가리지 않게 1P의 상태판 밑에 둔다.
    let middle = if stacked { Vec2::new(12.0 * k, 130.0 * k) + full / 2.0 } else { Vec2::new(screen.x / 2.0, 142.0 * k + full.y / 2.0) };
    let size = (full * Vec2::new(1.0, part)).max(Vec2::ONE);
    (middle - size / 2.0, size)
}

/// `size` 크기의 화면에 월드를 비추는 행렬.
pub fn view_proj(Pose { eye, target, lens }: Pose, size: Vec2) -> Mat4 {
    let aspect = size.x / size.y;
    let half = half(lens) * (MIN_ASPECT / aspect).max(1.0);
    let projection = glam::camera::rh::proj::directx::perspective(half.atan() * 2.0, aspect, 0.1, 8000.0);
    projection * glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Y)
}

/// 해에서 내려다본 시점. 카메라 앞쪽을 담는다.
fn sun_view(sun: Vec3, shadow_size: u32, Pose { eye, target, .. }: Pose) -> Mat4 {
    let ahead = ((target - eye) * Vec3::new(1.0, 0.0, 1.0)).normalize_or_zero();
    let view = glam::camera::rh::view::look_at_mat4(sun, Vec3::ZERO, Vec3::Y);
    // 그림자 픽셀 단위로만 움직여 가장자리가 떨리지 않게 한다.
    let texel = SHADOW_REACH * 2.0 / shadow_size as f32;
    let center = view.transform_point3(target + ahead * SHADOW_REACH * 0.7);
    let (x, y) = ((center.x / texel).round() * texel, (center.y / texel).round() * texel);
    let reach = SHADOW_REACH;
    let depth = -center.z;
    glam::camera::rh::proj::directx::orthographic(x - reach, x + reach, y - reach, y + reach, depth - 120.0, depth + 120.0)
        * view
}

/// 크기가 같은 네모난 텍스처를 작은 크기까지 줄여 가며 한 묶음으로 올린다.
pub fn upload(device: &Device, queue: &Queue, textures: Vec<image::RgbaImage>, format: TextureFormat) -> TextureView {
    let side = textures[0].width();
    let levels = side.ilog2() + 1;
    let texture = device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d { width: side, height: side, depth_or_array_layers: textures.len() as u32 },
        mip_level_count: levels,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    for (layer, mut picture) in textures.into_iter().enumerate() {
        for mip_level in 0..levels {
            let size = side >> mip_level;
            if mip_level > 0 {
                picture = image::imageops::resize(&picture, size, size, image::imageops::FilterType::Triangle);
            }
            queue.write_texture(
                TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level,
                    origin: Origin3d { x: 0, y: 0, z: layer as u32 },
                    aspect: TextureAspect::All,
                },
                &picture,
                TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size * 4), rows_per_image: None },
                Extent3d { width: size, height: size, depth_or_array_layers: 1 },
            );
        }
    }
    texture.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() })
}

fn passes(device: &Device, shader: &ShaderModule, graphics: Graphics) -> Passes {
    let samples = samples(graphics);
    // 한 번만 뽑은 깊이는 형식이 달라 셰이더의 선언도 바꿔야 한다. `textureLoad`의 0은 두 형식에서 모두 맞다.
    let shade_shader = if graphics.smooth {
        shader.clone()
    } else {
        let source = include_str!("shader.wgsl").replace("texture_depth_multisampled_2d", "texture_depth_2d");
        device.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl(source.into()) })
    };
    let vertex_buffers = [
        Some(VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![
                0 => Float32x3, 1 => Float32x3, 8 => Float32x3, 9 => Float32x2, 10 => Uint32,
                11 => Uint8x4, 12 => Unorm8x4
            ],
        }),
        Some(VertexBufferLayout {
            array_stride: size_of::<Instance>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &vertex_attr_array![
                2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4,
                6 => Float32x4, 7 => Uint32, 13 => Uint32, 14 => Uint32
            ],
        }),
    ];
    let shadow = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: VertexState {
            module: shader,
            entry_point: Some("vs_shadow"),
            compilation_options: Default::default(),
            buffers: &vertex_buffers,
        },
        primitive: PrimitiveState::default(),
        depth_stencil: Some(DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(CompareFunction::Less),
            stencil: Default::default(),
            // 면이 자기 그림자에 얼룩지지 않게 민다.
            bias: DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 },
        }),
        multisample: Default::default(),
        fragment: None,
        multiview_mask: None,
        cache: None,
    });
    let scene_pipeline = |fragment, primitive, depth_write, blend| device.create_render_pipeline(&RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: VertexState {
            module: shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &vertex_buffers,
        },
        primitive,
        depth_stencil: Some(DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(depth_write),
            depth_compare: Some(CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: MultisampleState { count: samples, ..Default::default() },
        fragment: Some(FragmentState {
            module: shader,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets: &[Some(ColorTargetState {
                format: HDR,
                blend: Some(blend),
                write_mask: ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let main = scene_pipeline("fs", PrimitiveState::default(), true, BlendState::ALPHA_BLENDING);
    // 비눗방울 뒤의 옷과 빛이 지워지지 않게 깊이를 남기지 않는다.
    let clear = scene_pipeline("fs", PrimitiveState::default(), false, BlendState::ALPHA_BLENDING);
    // 알파를 미리 곱한 색이라 빛나는 것과 가리는 것을 한 번에 그린다.
    let light = scene_pipeline("fs_light", PrimitiveState::default(), false, BlendState::PREMULTIPLIED_ALPHA_BLENDING);
    let shade = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: VertexState { module: &shade_shader, entry_point: Some("vs_shade"), compilation_options: Default::default(), buffers: &[] },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(FragmentState {
            module: &shade_shader,
            entry_point: Some("fs_shade"),
            compilation_options: Default::default(),
            targets: &[Some(SHADE.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    Passes { main, clear, light, shadow, shade }
}

fn views(device: &Device, passes: &Passes, art: &Art, bones: &Buffer, depth: &TextureView, graphics: Graphics) -> [View; 3] {
    let shadow_size = SHADOWS[graphics.shadow as usize];
    std::array::from_fn(|_| {
        let scene = device.create_buffer(&BufferDescriptor { label: None, size: size_of::<Scene>() as u64, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let shadow = target(device, shadow_size, shadow_size, 1, DEPTH, usage);
        let shadow_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &passes.shadow.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry { binding: 0, resource: scene.as_entire_binding() },
                BindGroupEntry { binding: 5, resource: bones.as_entire_binding() },
            ],
        });
        let main_group = |pipeline: &RenderPipeline| device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry { binding: 0, resource: scene.as_entire_binding() },
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&shadow) },
                BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&art.shadow_sampler) },
                BindGroupEntry { binding: 3, resource: BindingResource::TextureView(&art.textures) },
                BindGroupEntry { binding: 4, resource: BindingResource::Sampler(&art.picture_sampler) },
                BindGroupEntry { binding: 5, resource: bones.as_entire_binding() },
            ],
        });
        let light_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &passes.light.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry { binding: 0, resource: scene.as_entire_binding() },
                BindGroupEntry { binding: 3, resource: BindingResource::TextureView(&art.textures) },
                BindGroupEntry { binding: 4, resource: BindingResource::Sampler(&art.picture_sampler) },
                BindGroupEntry { binding: 5, resource: bones.as_entire_binding() },
            ],
        });
        let clear_group = main_group(&passes.clear);
        let main_group = main_group(&passes.main);
        let shade_group = shade_group(device, &passes.shade, &scene, depth);
        View { scene, shadow, shadow_group, main_group, clear_group, light_group, shade_group }
    })
}

/// 3D 장면을 그리는 크기(픽셀).
fn inner(config: &SurfaceConfiguration, graphics: Graphics) -> Vec2 {
    let part = DETAILS[graphics.detail as usize];
    Vec2::from([config.width, config.height].map(|n| (n * part / 100).max(1) as f32))
}

fn samples(graphics: Graphics) -> u32 {
    if graphics.smooth { 4 } else { 1 }
}

fn present(graphics: Graphics) -> PresentMode {
    if graphics.sync { PresentMode::Fifo } else { PresentMode::AutoNoVsync }
}

/// 창의 크기에 맞춰 만드는 것.
struct Targets {
    color: TextureView,
    depth: TextureView,
    glow: Glow,
}

fn targets(device: &Device, post: &Post, config: &SurfaceConfiguration, graphics: Graphics) -> Targets {
    let size = inner(config, graphics).as_uvec2();
    let make = |format, usage| target(device, size.x, size.y, samples(graphics), format, TextureUsages::RENDER_ATTACHMENT | usage);
    let glow = post.glow(device, size.x, size.y);
    // 겹쳐 뽑지 않으면 모을 것도 없어 장면에 바로 그린다.
    let color = if graphics.smooth { make(HDR, TextureUsages::empty()) } else { glow.scene.clone() };
    Targets { color, depth: make(DEPTH, TextureUsages::TEXTURE_BINDING), glow }
}

fn shade_group(device: &Device, pipeline: &RenderPipeline, scene: &Buffer, depth: &TextureView) -> BindGroup {
    device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            BindGroupEntry { binding: 0, resource: scene.as_entire_binding() },
            BindGroupEntry { binding: 6, resource: BindingResource::TextureView(depth) },
        ],
    })
}

fn target(
    device: &Device,
    width: u32,
    height: u32,
    sample_count: u32,
    format: TextureFormat,
    usage: TextureUsages,
) -> TextureView {
    device
        .create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count,
            dimension: TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screens_share_the_window_evenly() {
        let screen = Vec2::new(1280.0, 720.0);
        let rects = |open, stacked| view_rects(screen, Split { open, stacked });
        assert_eq!(rects(0.0, false), [(Vec2::ZERO, screen)]);
        assert_eq!(rects(1.0, false), [(Vec2::ZERO, Vec2::new(637.0, 720.0)), (Vec2::new(643.0, 0.0), Vec2::new(637.0, 720.0))]);
        assert_eq!(rects(1.0, true), [(Vec2::ZERO, Vec2::new(1280.0, 357.0)), (Vec2::new(0.0, 363.0), Vec2::new(1280.0, 357.0))]);
    }

    /// 가르는 선이 움직이는 동안에도 두 화면이 창을 꼭 채우고, 렌즈는 튀지 않는다.
    #[test]
    fn the_divider_slides_without_a_jump() {
        let screen = Vec2::new(1280.0, 720.0);
        let pose = Pose::new(Vec3::ZERO, Vec3::NEG_Z);
        for stacked in [false, true] {
            let (mut old, mut lens) = (0.0, LENS);
            for n in 0..=100 {
                let rects = view_rects(screen, Split { open: n as f32 / 100.0, stacked });
                let (at, size) = rects.last().copied().unwrap();
                assert!((at + size).distance(screen) < 0.01);
                let part = if rects.len() == 1 { 0.0 } else { size.dot(if stacked { Vec2::Y } else { Vec2::X }) / screen.dot(if stacked { Vec2::Y } else { Vec2::X }) };
                assert!((part - old).abs() < 0.05, "{n}");
                let now = flatten(pose, rects[0].1).lens;
                assert!((now - lens).abs() < 1.0, "{n} {now} {lens}");
                (old, lens) = (part, now);
            }
        }
    }

    /// 모은 정점을 다시 펼치면 처음의 모형이고, 꼭짓점을 셈하는 횟수는 크게 준다.
    #[test]
    fn welding_keeps_every_shape() {
        let Meshes { vertices, ranges, .. } = shapes::build();
        let (kept, order) = weld(&vertices, &ranges);
        assert!(vertices.iter().zip(&order).all(|(v, &n)| bytemuck::bytes_of(v) == bytemuck::bytes_of(&kept[n as usize])));
        assert!(order.len() == vertices.len() && kept.len() * 2 < vertices.len(), "{} {}", kept.len(), vertices.len());
    }

    /// 화면 밖의 것만 빠지고, 남은 것은 차례를 지키며 같은 도형끼리 이어진다.
    #[test]
    fn only_what_is_seen_is_drawn_in_order() {
        let ball = |shape: Shape, x: f32, z: f32| Instance { model: Mat4::from_translation(Vec3::new(x, 0.0, z)), color: Vec4::ONE, material: PLAIN, bones: 0, form: 0, shape: shape as u32 };
        let all = [ball(Shape::Box, 0.0, -5.0), ball(Shape::Box, 90.0, -5.0), ball(Shape::Box, 1.0, -5.0), ball(Shape::Ball, 0.0, 9.0), ball(Shape::Ball, -1.0, -5.0), ball(Shape::Box, 0.0, -8.0)];
        let around: Vec<Vec4> = all.iter().map(|i| reach(Vec4::new(0.0, 0.0, 0.0, 0.9), i)).collect();
        let lens = view_proj(Pose::new(Vec3::ZERO, Vec3::NEG_Z), Vec2::splat(100.0));
        let mut seen = vec![];
        let draws = pick(&mut seen, (&all, &around), 0..all.len(), lens, |_, _, _| true);
        assert_eq!(draws, [(Shape::Box as u32, 0..2), (Shape::Ball as u32, 2..3), (Shape::Box as u32, 3..4)]);
        assert_eq!(seen.iter().map(|i| i.model.w_axis.x).collect::<Vec<_>>(), [0.0, 1.0, -1.0, 0.0]);
    }
}
