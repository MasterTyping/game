//! 기본 도형을 여러 개씩 한꺼번에 그리는 렌더러.

use std::cell::Cell;
use std::ops::Range;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use wgpu::*;
use winit::window::Window;

use crate::post::{self, Glow, HDR, Post, SHADE};
use crate::shapes::{self, Meshes, Shape, TEXTURE_SIZE, Vertex};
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
/// `PLAIN`의 `Instance::form`: 초록 잎이 분홍 꽃으로 핀 나무.
pub const BLOSSOM: u32 = 3;
pub const CRYSTAL: u32 = 5;
pub const WOOD: u32 = 6;
pub const STONE: u32 = 7;
pub const CLIFF: u32 = 8;
pub const BUBBLE: u32 = 9;
/// 원소의 옷을 입는 캐릭터. `Instance::form`에 옷과 연출의 진행을 담는다.
pub const HERO: u32 = 10;
pub const FLAME: u32 = 11;
/// 이글거리는 힘. 보스의 공격처럼 닿으면 위험한 것에 쓴다.
pub const ENERGY: u32 = 12;
/// 기본 적의 몸. `Instance::form`은 `critters::Coat`가 만든다.
pub const SPIRIT: u32 = 13;
// 여기부터는 빛이다. 깊이를 적지 않고 앞뒤 면을 모두 그린다. 색의 w는 세기다.
/// 몸을 부풀린 껍질.
pub const AURA: u32 = 14;
pub const RIBBON: u32 = 15;
pub const PILLAR: u32 = 16;
/// 윗면에 그리는 마법진.
pub const RUNE: u32 = 17;
/// 늘 카메라를 보는 작은 그림.
pub const SPRITE: u32 = 18;
/// 얇고 비치는 것. 물의 지느러미와 바람의 목도리다.
pub const FIN: u32 = 19;
/// 문 안의 소용돌이. 상자의 앞면(+z)에 그린다.
pub const VORTEX: u32 = 20;
/// 날아가는 것의 꼬리. 원뿔의 뾰족한 끝이 뒤다.
pub const TRAIL: u32 = 21;

/// 해가 있는 방향.
const SUN: Vec3 = Vec3::new(0.42, 0.80, 0.43);
const SHADOW_SIZE: u32 = 2048;
/// 그림자를 그리는 범위의 절반(m). 넓을수록 흐려진다.
const SHADOW_REACH: f32 = 50.0;

const DEPTH: TextureFormat = TextureFormat::Depth32Float;
const SAMPLES: u32 = 4;
// shortcut: 도형 수를 고정한다, 레벨이 이보다 커지면 버퍼를 늘린다
/// 이보다 좁은 화면에서는 가로 시야가 줄지 않게 세로 시야를 넓힌다.
const MIN_ASPECT: f32 = 1.1;
const FOV_Y: f32 = 55.0;
/// 분할 화면 사이의 간격(픽셀).
const DIVIDER: f32 = 6.0;
/// 화면과 그림자마다 보이는 것을 따로 담으므로, 방에 놓인 것보다 여러 배로 잡는다.
const MAX_INSTANCES: usize = 131072;
/// 이보다 작은 것(반지름 m)은 해에서 볼 때 이 거리(m) 너머에서 그림자를 만들지 않는다.
const SHADOW_SMALL: f32 = 0.6;
const SHADOW_NEAR: f32 = 30.0;
/// 반지름이 거리의 이 비율보다 작은 소품과 풀꽃은 그리지 않는다. 세로 1080픽셀에서 지름 8픽셀쯤이다.
const SPECK: f32 = 0.004;
pub const MAX_BONES: usize = 2048;
// shortcut: 넘치는 화면 요소는 그리지 않는다, 글자가 잘리면 버퍼를 늘린다
const MAX_QUADS: usize = 8192;
/// 화면 요소로 쓰는 그림의 한 변(픽셀).
const PICTURE_SIZE: u32 = 384;
/// 풀, 절벽, 돌, 나무의 굴곡. 셰이더의 텍스처 번호와 순서가 같아야 한다.
const RELIEFS: [&[u8]; 4] = [
    include_bytes!("../assets/textures/grass_relief.jpg"),
    include_bytes!("../assets/textures/cliff_relief.jpg"),
    include_bytes!("../assets/textures/stone_relief.jpg"),
    include_bytes!("../assets/textures/wood_relief.jpg"),
];
/// 틀과 아이콘. 그림 묶음의 맨 앞에 넣는다.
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
    /// 그리는 순서. 불투명한 것은 도형끼리 모으고, 반투명한 것과 빛은 넣은 순서대로 뒤에 그린다. 문의 소용돌이는 앞의 방울을 덮지 않게 반투명한 것과 함께 그린다.
    pub fn order(&self) -> (u32, u32) {
        if self.material >= AURA && self.material != VORTEX { (2, 0) } else if self.color.w < 1.0 || self.material == VORTEX { (1, 0) } else { (0, self.shape) }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    view_proj: Mat4,
    sun_view_proj: Mat4,
    /// w는 시각(초).
    eye: Vec4,
    sun: Vec4,
    /// 이 화면의 왼쪽 위와 크기(픽셀).
    rect: Vec4,
}

/// 한 번에 그릴 것.
pub struct Frame {
    /// 화면마다 눈과 바라보는 곳. 화면을 세로로 나눠 그린다.
    pub views: Vec<(Vec3, Vec3)>,
    /// 두 화면이 하나로 합쳐진 정도. 1이면 첫 화면이 전체를 덮는다.
    pub joined: f32,
    /// 그 위에 겹쳐 그리는 작은 화면의 눈과 바라보는 곳, 왼쪽 위와 크기(픽셀).
    pub inset: Option<((Vec3, Vec3), (Vec2, Vec2))>,
    /// 같은 도형이 이어져 있을수록 빠르고, 반투명한 것은 맨 뒤에 있어야 한다.
    pub instances: Vec<Instance>,
    pub bones: Vec<Mat4>,
    /// 3D 위에 차례대로 겹쳐 그린다.
    pub ui: Vec<Quad>,
    /// 시각(초).
    pub time: f32,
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

pub struct Renderer {
    /// 그림 파일로 저장할 때는 창이 없다.
    surface: Option<Surface<'static>>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    pipeline: RenderPipeline,
    clear_pipeline: RenderPipeline,
    light_pipeline: RenderPipeline,
    shadow_pipeline: RenderPipeline,
    shade_pipeline: RenderPipeline,
    /// 마지막은 작은 화면의 것이다.
    views: [View; 3],
    vertices: Buffer,
    /// 도형마다 `vertices`에서 차지하는 범위.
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
    glyphs: Texture,
    /// GPU에 올린 글자 수.
    glyphs_sent: Cell<usize>,
    /// 화면이나 GPU를 잃어 새로 만들어야 한다.
    pub lost: bool,
}

impl Renderer {
    /// 창이 없으면 `capture`로만 그린다. `pictures`는 `Ui::picture`에서 번호로 쓸 PNG들이다.
    pub fn new(window: Option<Arc<Window>>, width: u32, height: u32, pictures: &[&[u8]]) -> Self {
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
                let config =
                    surface.get_default_config(&adapter, width, height).expect("GPU가 이 창을 지원하지 않습니다");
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
        let shadow_pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState {
                module: &shader,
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
                module: &shader,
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
            multisample: MultisampleState { count: SAMPLES, ..Default::default() },
            fragment: Some(FragmentState {
                module: &shader,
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
        let pipeline = scene_pipeline("fs", PrimitiveState::default(), true, BlendState::ALPHA_BLENDING);
        // 비눗방울 뒤의 옷과 빛이 지워지지 않게 깊이를 남기지 않는다.
        let clear_pipeline = scene_pipeline("fs", PrimitiveState::default(), false, BlendState::ALPHA_BLENDING);
        // 알파를 미리 곱한 색이라 빛나는 것과 가리는 것을 한 번에 그린다.
        let light_pipeline = scene_pipeline("fs_light", PrimitiveState::default(), false, BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let shade_pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState { module: &shader, entry_point: Some("vs_shade"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_shade"),
                compilation_options: Default::default(),
                targets: &[Some(SHADE.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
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
        let vertices = buffer(size_of_val(&mesh[..]), BufferUsages::VERTEX);
        queue.write_buffer(&vertices, 0, bytemuck::cast_slice(&mesh));
        let instances = buffer(size_of::<Instance>() * MAX_INSTANCES, BufferUsages::VERTEX);
        let bones = buffer(size_of::<Mat4>() * MAX_BONES, BufferUsages::STORAGE);
        textures.extend(RELIEFS.map(|bytes| image::load_from_memory(bytes).expect("텍스처를 읽을 수 없습니다").into_rgba8()));
        let textures = upload(&device, &queue, textures, TEXTURE_SIZE);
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
        let (color, depth) = targets(&device, &config);
        let views = std::array::from_fn(|_| {
            let scene = buffer(size_of::<Scene>(), BufferUsages::UNIFORM);
            let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
            let shadow = target(&device, SHADOW_SIZE, SHADOW_SIZE, 1, DEPTH, usage);
            let shadow_group = device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &shadow_pipeline.get_bind_group_layout(0),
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
                    BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&shadow_sampler) },
                    BindGroupEntry { binding: 3, resource: BindingResource::TextureView(&textures) },
                    BindGroupEntry { binding: 4, resource: BindingResource::Sampler(&picture_sampler) },
                    BindGroupEntry { binding: 5, resource: bones.as_entire_binding() },
                ],
            });
            let light_group = device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &light_pipeline.get_bind_group_layout(0),
                entries: &[
                    BindGroupEntry { binding: 0, resource: scene.as_entire_binding() },
                    BindGroupEntry { binding: 5, resource: bones.as_entire_binding() },
                ],
            });
            let clear_group = main_group(&clear_pipeline);
            let main_group = main_group(&pipeline);
            let shade_group = shade_group(&device, &shade_pipeline, &scene, &depth);
            View { scene, shadow, shadow_group, main_group, clear_group, light_group, shade_group }
        });
        let post = Post::new(&device, config.format);
        let glow = post.glow(&device, config.width, config.height);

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
                // 머그샷은 이미 이 크기이고, 화면 틀의 도트는 번지지 않게 키워야 한다.
                picture.resize_exact(PICTURE_SIZE, PICTURE_SIZE, image::imageops::FilterType::Nearest).into_rgba8()
            })
            .collect();
        let pictures = upload(&device, &queue, pictures, PICTURE_SIZE);
        let ui_sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            ..Default::default()
        });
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
            ],
        });
        Self {
            lost: false,
            surface,
            device,
            queue,
            config,
            pipeline,
            clear_pipeline,
            light_pipeline,
            shadow_pipeline,
            shade_pipeline,
            views,
            vertices,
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
        (self.color, self.depth) = targets(&self.device, &self.config);
        for view in &mut self.views {
            view.shade_group = shade_group(&self.device, &self.shade_pipeline, &view.scene, &self.depth);
        }
        self.glow = self.post.glow(&self.device, width, height);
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

    fn render(&self, screen: &TextureView, frame: &Frame) -> CommandEncoder {
        let Frame { views, joined, inset, instances, bones, ui, time } = frame;
        self.queue.write_buffer(&self.bones, 0, bytemuck::cast_slice(&bones[..bones.len().min(MAX_BONES)]));
        let rects = view_rects(self.size(), views.len(), *joined);
        let mut shots: Vec<_> = self.views.iter().zip(views.iter().copied().zip(rects.iter().copied())).collect();
        let main = shots.len();
        shots.extend(inset.map(|inset| (&self.views[2], inset)));
        for &(View { scene: buffer, .. }, ((eye, target), (at, size))) in &shots {
            let scene = Scene {
                view_proj: view_proj(eye, target, size),
                sun_view_proj: sun_view(eye, target),
                eye: eye.extend(*time),
                sun: SUN.normalize().extend(0.0),
                rect: Vec4::new(at.x, at.y, size.x, size.y),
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
            .map(|&(_, ((eye, target), (_, size)))| {
                let lens = view_proj(eye, target, size);
                // 안내판의 글자는 작은 도형을 모은 것이라 획이 빠지면 안 된다.
                let small = |i: &Instance| i.shape >= Shape::OakTree as u32 || i.shape == Shape::Bush as u32 || i.shape == Shape::Flower as u32;
                let large = |i: &Instance, at: Vec3, reach: f32| !small(i) || reach > at.distance(eye) * SPECK;
                [0..solid, solid..lights, lights..instances.len()].map(|range| pick(&mut seen, (instances, &around), range, lens, large))
            })
            .collect();
        let shadows: Vec<_> = shots
            .iter()
            .map(|&(_, ((eye, target), _))| {
                let casts = |i: &Instance, at: Vec3, reach: f32| !matches!(i.material, SKY | GLOW | FLAME | ENERGY) && (reach > SHADOW_SMALL || at.distance(target) < SHADOW_NEAR);
                pick(&mut seen, (instances, &around), 0..solid, sun_view(eye, target), casts)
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
            pass.set_pipeline(&self.shadow_pipeline);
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
                    resolve_target: last.then_some(&self.glow.scene),
                    ops: Operations {
                        load: if first { LoadOp::Clear(Color::BLACK) } else { LoadOp::Load },
                        store: if last { StoreOp::Discard } else { StoreOp::Store },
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
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &view.main_group, &[]);
                self.draw_shapes(&mut pass, solid);
                pass.set_pipeline(&self.clear_pipeline);
                pass.set_bind_group(0, &view.clear_group, &[]);
                self.draw_shapes(&mut pass, clear);
                pass.set_pipeline(&self.light_pipeline);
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
            pass.set_pipeline(&self.shade_pipeline);
            let half = (self.size() / 2.0).floor().max(Vec2::ONE);
            for &(view, (_, (at, size))) in shots {
                if let Some([x, y, width, height]) = post::inside((at / 2.0, size / 2.0), half) {
                    pass.set_bind_group(0, &view.shade_group, &[]);
                    pass.set_scissor_rect(x, y, width, height);
                    pass.draw(0..3, 0..1);
                }
            }
        }
        self.post.draw(&mut encoder, &self.glow, screen, &rects, self.size());
        self.draw_ui(&mut encoder, screen, &ui[..ui.len().min(MAX_QUADS)]);
        encoder
    }

    fn draw_ui(&self, encoder: &mut CommandEncoder, screen: &TextureView, quads: &[Quad]) {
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
        pass.set_pipeline(&self.ui_pipeline);
        pass.set_bind_group(0, &self.ui_group, &[]);
        pass.set_vertex_buffer(0, self.quads.slice(..));
        pass.draw(0..4, 0..quads.len() as u32);
    }

    fn draw_shapes(&self, pass: &mut RenderPass, draws: &[Draw]) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_vertex_buffer(1, self.instances.slice(..));
        for (shape, range) in draws {
            pass.draw(self.shapes[*shape as usize].clone(), range.clone());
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
    // 째깍은 몸이 화면 밖에 있어도 뻗은 혀가 보일 수 있다.
    let tongue = if i.shape == Shape::Toad as u32 { sim::clock::LASH + 1.0 } else { 0.0 };
    // 셰이더가 흔들거나 부풀리는 만큼
    let sway = match i.material {
        AURA => 1.3,
        GRASS | FLAME | FIN | SPRITE => 0.3,
        _ => 0.0,
    };
    i.model.transform_point3(sphere.truncate()).extend(sphere.w * size * bound + sway + tongue)
}

/// 화면에 담기는 공간을 두른 여섯 면. 안쪽이 양수다.
fn planes(lens: Mat4) -> [Vec4; 6] {
    let [x, y, z, w] = [0, 1, 2, 3].map(|i| lens.row(i));
    [w + x, w - x, w + y, w - y, z, w - z].map(|p| p / p.truncate().length())
}

/// 분할 화면마다 왼쪽 위와 크기(픽셀). 합쳐질 때는 왼쪽이 넓어지며 오른쪽을 화면 밖으로 밀어낸다.
pub fn view_rects(screen: Vec2, count: usize, joined: f32) -> Vec<(Vec2, Vec2)> {
    let gaps = DIVIDER * count.saturating_sub(1) as f32;
    let width = ((screen.x - gaps) / count as f32).max(1.0);
    let pushed = if count > 1 { (width + DIVIDER) * joined } else { 0.0 };
    let rect = |i: usize| {
        let (x, grown) = if i == 0 { (0.0, pushed) } else { (i as f32 * (width + DIVIDER) + pushed, 0.0) };
        (Vec2::new(x, 0.0), Vec2::new(width + grown, screen.y))
    };
    (0..count).map(rect).collect()
}

/// 멀리서 열리는 문을 비추는 작은 창의 왼쪽 위와 크기(픽셀). `part`만큼 가운데에서 벌어진다.
pub fn window_rect(screen: Vec2, part: f32) -> (Vec2, Vec2) {
    let k = (screen.x / 1280.0).min(screen.y / 720.0);
    let full = Vec2::new(400.0, 225.0) * k;
    // 위쪽 가운데의 지도 바로 밑이다.
    let middle = Vec2::new(screen.x / 2.0, 142.0 * k + full.y / 2.0);
    let size = (full * Vec2::new(1.0, part)).max(Vec2::ONE);
    (middle - size / 2.0, size)
}

/// `size` 크기의 화면에 월드를 비추는 행렬.
pub fn view_proj(eye: Vec3, target: Vec3, size: Vec2) -> Mat4 {
    let aspect = size.x / size.y;
    let half = (FOV_Y / 2.0).to_radians().tan() * (MIN_ASPECT / aspect).max(1.0);
    let projection = glam::camera::rh::proj::directx::perspective(half.atan() * 2.0, aspect, 0.1, 8000.0);
    projection * glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Y)
}

/// 해에서 내려다본 시점. 카메라 앞쪽을 담는다.
fn sun_view(eye: Vec3, target: Vec3) -> Mat4 {
    let ahead = ((target - eye) * Vec3::new(1.0, 0.0, 1.0)).normalize_or_zero();
    let view = glam::camera::rh::view::look_at_mat4(SUN.normalize(), Vec3::ZERO, Vec3::Y);
    // 그림자 픽셀 단위로만 움직여 가장자리가 떨리지 않게 한다.
    let texel = SHADOW_REACH * 2.0 / SHADOW_SIZE as f32;
    let center = view.transform_point3(target + ahead * SHADOW_REACH * 0.7);
    let (x, y) = ((center.x / texel).round() * texel, (center.y / texel).round() * texel);
    let reach = SHADOW_REACH;
    let depth = -center.z;
    glam::camera::rh::proj::directx::orthographic(x - reach, x + reach, y - reach, y + reach, depth - 120.0, depth + 120.0)
        * view
}

/// 텍스처를 작은 크기까지 줄여 가며 한 묶음으로 올린다.
fn upload(device: &Device, queue: &Queue, textures: Vec<image::RgbaImage>, side: u32) -> TextureView {
    let levels = side.ilog2() + 1;
    let texture = device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d { width: side, height: side, depth_or_array_layers: textures.len() as u32 },
        mip_level_count: levels,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8UnormSrgb,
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

fn targets(device: &Device, config: &SurfaceConfiguration) -> (TextureView, TextureView) {
    let make = |format, usage| target(device, config.width, config.height, SAMPLES, format, TextureUsages::RENDER_ATTACHMENT | usage);
    (make(HDR, TextureUsages::empty()), make(DEPTH, TextureUsages::TEXTURE_BINDING))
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
    fn divider_slides_off_the_right_edge() {
        let screen = Vec2::new(1280.0, 720.0);
        [0.0, 1.0].iter().for_each(|&joined| assert_eq!(view_rects(screen, 1, joined), [(Vec2::ZERO, screen)]));
        assert_eq!(view_rects(screen, 2, 0.0), [(Vec2::ZERO, Vec2::new(637.0, 720.0)), (Vec2::new(643.0, 0.0), Vec2::new(637.0, 720.0))]);
        let [left, right] = view_rects(screen, 2, 1.0)[..] else { unreachable!() };
        assert!(left == (Vec2::ZERO, screen) && right.0.x >= screen.x);
    }

    /// 화면 밖의 것만 빠지고, 남은 것은 차례를 지키며 같은 도형끼리 이어진다.
    #[test]
    fn only_what_is_seen_is_drawn_in_order() {
        let ball = |shape: Shape, x: f32, z: f32| Instance { model: Mat4::from_translation(Vec3::new(x, 0.0, z)), color: Vec4::ONE, material: PLAIN, bones: 0, form: 0, shape: shape as u32 };
        let all = [ball(Shape::Box, 0.0, -5.0), ball(Shape::Box, 90.0, -5.0), ball(Shape::Box, 1.0, -5.0), ball(Shape::Ball, 0.0, 9.0), ball(Shape::Ball, -1.0, -5.0), ball(Shape::Box, 0.0, -8.0)];
        let around: Vec<Vec4> = all.iter().map(|i| reach(Vec4::new(0.0, 0.0, 0.0, 0.9), i)).collect();
        let lens = view_proj(Vec3::ZERO, Vec3::NEG_Z, Vec2::splat(100.0));
        let mut seen = vec![];
        let draws = pick(&mut seen, (&all, &around), 0..all.len(), lens, |_, _, _| true);
        assert_eq!(draws, [(Shape::Box as u32, 0..2), (Shape::Ball as u32, 2..3), (Shape::Box as u32, 3..4)]);
        assert_eq!(seen.iter().map(|i| i.model.w_axis.x).collect::<Vec<_>>(), [0.0, 1.0, -1.0, 0.0]);
    }
}
