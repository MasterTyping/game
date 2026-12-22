//! 기본 도형을 여러 개씩 한꺼번에 그리는 렌더러.

use std::ops::Range;
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use wgpu::*;
use winit::window::Window;

use crate::shapes::{self, Vertex};

// `Instance::material` 값. 셰이더와 같아야 한다.
pub const PLAIN: u32 = 0;
pub const TERRAIN: u32 = 1;
pub const SKY: u32 = 2;
pub const GLOW: u32 = 3;

const DEPTH: TextureFormat = TextureFormat::Depth32Float;
const SAMPLES: u32 = 4;
// shortcut: 도형 수를 고정한다, 레벨이 이보다 커지면 버퍼를 늘린다
/// 이보다 좁은 화면에서는 가로 시야가 줄지 않게 세로 시야를 넓힌다.
const MIN_ASPECT: f32 = 1.1;
const FOV_Y: f32 = 55.0;
/// 분할 화면 사이의 간격(픽셀).
const DIVIDER: f32 = 6.0;
const MAX_INSTANCES: usize = 16384;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Instance {
    pub model: Mat4,
    pub color: Vec4,
    pub material: u32,
    /// `Shape`를 숫자로 바꾼 값. 셰이더는 쓰지 않는다.
    pub shape: u32,
    pub pad: [u32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    view_proj: Mat4,
    eye: Vec4,
}

pub struct Renderer {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    pipeline: RenderPipeline,
    /// 분할 화면마다 하나씩.
    scenes: [(Buffer, BindGroup); 2],
    vertices: Buffer,
    /// 도형마다 `vertices`에서 차지하는 범위.
    shapes: Vec<Range<u32>>,
    instances: Buffer,
    color: TextureView,
    depth: TextureView,
}

impl Renderer {
    pub fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window).expect("화면 표면을 만들 수 없습니다");
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .expect("사용할 수 있는 GPU가 없습니다");
        println!("GPU: {}", adapter.get_info().name);
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor::default()))
            .expect("GPU 장치를 열 수 없습니다");
        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("GPU가 이 창을 지원하지 않습니다");
        surface.configure(&device, &config);

        let shader = device.create_shader_module(include_wgsl!("shader.wgsl"));
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: None,
                compilation_options: Default::default(),
                buffers: &[
                    Some(VertexBufferLayout {
                        array_stride: size_of::<Vertex>() as u64,
                        step_mode: VertexStepMode::Vertex,
                        attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32x3, 8 => Float32x3],
                    }),
                    Some(VertexBufferLayout {
                    array_stride: size_of::<Instance>() as u64,
                    step_mode: VertexStepMode::Instance,
                    attributes: &vertex_attr_array![
                        2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4,
                        6 => Float32x4, 7 => Uint32
                    ],
                })],
            },
            primitive: PrimitiveState::default(),
            depth_stencil: Some(DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: MultisampleState { count: SAMPLES, ..Default::default() },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: None,
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: config.format,
                    blend: Some(BlendState::ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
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
        let (mesh, shapes) = shapes::build();
        let vertices = buffer(size_of_val(&mesh[..]), BufferUsages::VERTEX);
        queue.write_buffer(&vertices, 0, bytemuck::cast_slice(&mesh));
        let instances = buffer(size_of::<Instance>() * MAX_INSTANCES, BufferUsages::VERTEX);
        let scenes = std::array::from_fn(|_| {
            let scene = buffer(size_of::<Scene>(), BufferUsages::UNIFORM);
            let bind_group = device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[BindGroupEntry { binding: 0, resource: scene.as_entire_binding() }],
            });
            (scene, bind_group)
        });
        let (color, depth) = targets(&device, &config);
        Self { surface, device, queue, config, pipeline, scenes, vertices, shapes, instances, color, depth }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        // 최소화하면 크기가 0이 된다.
        if width == 0 || height == 0 {
            return;
        }
        (self.config.width, self.config.height) = (width, height);
        self.surface.configure(&self.device, &self.config);
        (self.color, self.depth) = targets(&self.device, &self.config);
    }

    /// 같은 도형이 이어져 있을수록 빠르다. 시점(눈, 바라보는 곳)마다 화면을 세로로 나눠 그린다. 그릴 수 없는 상태면 `false`.
    pub fn draw(&mut self, views: &[(Vec3, Vec3)], instances: &[Instance]) -> bool {
        let (frame, stale) = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(frame) => (frame, false),
            CurrentSurfaceTexture::Suboptimal(frame) => (frame, true),
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return false;
            }
            _ => return false,
        };

        let height = self.config.height as f32;
        let gaps = DIVIDER * (views.len() - 1) as f32;
        let width = ((self.config.width as f32 - gaps) / views.len() as f32).max(1.0);
        let aspect = width / height;
        let half = (FOV_Y / 2.0).to_radians().tan() * (MIN_ASPECT / aspect).max(1.0);
        let projection = glam::camera::rh::proj::directx::perspective(half.atan() * 2.0, aspect, 0.1, 8000.0);
        for (&(eye, target), (buffer, _)) in views.iter().zip(&self.scenes) {
            let view = glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Y);
            let scene = Scene { view_proj: projection * view, eye: eye.extend(1.0) };
            self.queue.write_buffer(buffer, 0, bytemuck::bytes_of(&scene));
        }
        self.queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(instances));

        let screen = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &self.color,
                    depth_slice: None,
                    resolve_target: Some(&screen),
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Discard }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            pass.set_vertex_buffer(1, self.instances.slice(..));
            for (i, (_, bind_group)) in self.scenes.iter().enumerate().take(views.len()) {
                pass.set_viewport(i as f32 * (width + DIVIDER), 0.0, width, height, 0.0, 1.0);
                pass.set_bind_group(0, bind_group, &[]);
                let mut start = 0;
                for run in instances.chunk_by(|a, b| a.shape == b.shape) {
                    let end = start + run.len() as u32;
                    pass.draw(self.shapes[run[0].shape as usize].clone(), start..end);
                    start = end;
                }
            }
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
        if stale {
            self.surface.configure(&self.device, &self.config);
        }
        true
    }
}

fn targets(device: &Device, config: &SurfaceConfiguration) -> (TextureView, TextureView) {
    let make = |format| {
        device
            .create_texture(&TextureDescriptor {
                label: None,
                size: Extent3d { width: config.width, height: config.height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: SAMPLES,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
            .create_view(&Default::default())
    };
    (make(config.format), make(DEPTH))
}
