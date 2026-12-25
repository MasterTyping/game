//! 3D 장면을 화면에 옮기는 마지막 단계. 밝은 빛을 번지게 한다.

use glam::Vec2;
use wgpu::*;

/// 밝기 1을 넘는 빛을 담는 형식.
pub const HDR: TextureFormat = TextureFormat::Rgba16Float;
/// 그늘을 담는 형식.
pub const SHADE: TextureFormat = TextureFormat::Rgba16Float;
/// 번짐이 퍼지는 단계 수. 하나마다 두 배 넓게 번진다.
const LEVELS: u32 = 6;

pub struct Post {
    first: RenderPipeline,
    down: RenderPipeline,
    up: RenderPipeline,
    last: RenderPipeline,
    sampler: Sampler,
}

/// 창의 크기에 맞춰 만드는 것.
pub struct Glow {
    /// 여러 번 겹쳐 뽑은 장면을 모으는 곳.
    pub scene: TextureView,
    /// 구석의 그늘. 화면의 절반 크기다.
    pub shade: TextureView,
    /// 절반씩 작아지는 그림들.
    steps: Vec<TextureView>,
    first: BindGroup,
    /// `steps`를 읽어 다음 단계로 줄이는 것과, 앞 단계로 키우는 것.
    down: Vec<BindGroup>,
    up: Vec<BindGroup>,
    last: BindGroup,
}

impl Post {
    pub fn new(device: &Device, format: TextureFormat) -> Self {
        let shader = device.create_shader_module(include_wgsl!("post.wgsl"));
        let pipeline = |fragment, format, blend| device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some(fragment),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState { format, blend, write_mask: ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let one = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
        Self {
            first: pipeline("fs_first", HDR, None),
            down: pipeline("fs_down", HDR, None),
            up: pipeline("fs_up", HDR, Some(BlendState { color: one, alpha: one })),
            last: pipeline("fs_last", format, None),
            sampler: device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() }),
        }
    }

    pub fn glow(&self, device: &Device, width: u32, height: u32) -> Glow {
        let make = |step: u32, format| {
            let texture = device.create_texture(&TextureDescriptor {
                label: None,
                size: Extent3d { width: (width >> step).max(1), height: (height >> step).max(1), depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            texture.create_view(&Default::default())
        };
        let group = |pipeline: &RenderPipeline, source: &TextureView, extra: &[&TextureView]| {
            let mut entries = vec![
                BindGroupEntry { binding: 0, resource: BindingResource::TextureView(source) },
                BindGroupEntry { binding: 1, resource: BindingResource::Sampler(&self.sampler) },
            ];
            entries.extend((2..).zip(extra).map(|(binding, view)| BindGroupEntry { binding, resource: BindingResource::TextureView(view) }));
            device.create_bind_group(&BindGroupDescriptor { label: None, layout: &pipeline.get_bind_group_layout(0), entries: &entries })
        };
        let scene = make(0, HDR);
        let shade = make(1, SHADE);
        let steps: Vec<_> = (1..=LEVELS).map(|step| make(step, HDR)).collect();
        Glow {
            first: group(&self.first, &scene, &[]),
            down: steps[..steps.len() - 1].iter().map(|s| group(&self.down, s, &[])).collect(),
            up: steps[1..].iter().map(|s| group(&self.up, s, &[])).collect(),
            last: group(&self.last, &scene, &[&steps[0], &shade]),
            scene,
            shade,
            steps,
        }
    }

    /// `rects`는 분할 화면마다 왼쪽 위와 크기다. 그 사이의 틈은 검게 둔다.
    pub fn draw(&self, encoder: &mut CommandEncoder, glow: &Glow, screen: &TextureView, rects: &[(Vec2, Vec2)], size: Vec2, spread: bool) {
        let mut pass = |view: &TextureView, load, pipeline: &RenderPipeline, group: &BindGroup, rects: &[[u32; 4]]| {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations { load, store: StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            if rects.is_empty() {
                pass.draw(0..3, 0..1);
            }
            for &[x, y, width, height] in rects {
                pass.set_scissor_rect(x, y, width, height);
                pass.draw(0..3, 0..1);
            }
        };
        let clear = LoadOp::Clear(Color::BLACK);
        if spread {
            pass(&glow.steps[0], clear, &self.first, &glow.first, &[]);
            for (group, view) in glow.down.iter().zip(&glow.steps[1..]) {
                pass(view, clear, &self.down, group, &[]);
            }
            for (group, view) in glow.up.iter().zip(&glow.steps).rev() {
                pass(view, LoadOp::Load, &self.up, group, &[]);
            }
        }
        let inside: Vec<_> = rects.iter().filter_map(|&rect| inside(rect, size)).collect();
        pass(screen, clear, &self.last, &glow.last, &inside);
    }
}

/// 화면 안에 걸친 픽셀.
pub fn inside((at, wide): (Vec2, Vec2), size: Vec2) -> Option<[u32; 4]> {
    let (low, high) = (at.floor().clamp(Vec2::ZERO, size), (at + wide).ceil().clamp(Vec2::ZERO, size));
    low.cmplt(high).all().then_some([low.x as u32, low.y as u32, (high.x - low.x) as u32, (high.y - low.y) as u32])
}
