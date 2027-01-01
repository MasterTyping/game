//! 기본 도형을 여러 개씩 한꺼번에 그리는 렌더러.

use std::cell::Cell;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use std::thread::JoinHandle;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use sim::camera::{LENS, Pose};
use wgpu::*;
use winit::window::Window;

use crate::door::{Doors, Veil};
use crate::hall::{Lamp, Mood};
use crate::post::{self, Glow, HDR, Post, SHADE};
use crate::settings::{DETAILS, Graphics, SHADOWS};
use crate::shapes::{self, COMMON, Meshes, PACKS, ROOF, SHELL, Shape, Vertex};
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
/// `GLOW`의 `Instance::form`: 1보다 밝은 색이 번져 나오는 촛불.
pub const BURNING: u32 = 3;
/// `GLOW`의 `Instance::form`: 방울만 지나는 유리벽. 가운데는 비우고 가장자리와 윤기만 남긴다.
pub const PANE: u32 = 12;
/// `GLOW`의 `Instance::form`: 납틀에 끼운 헌 유리. 조각의 빛깔은 정점에 있고, 색의 rgb는 받는 달빛, a는 뒤를 가리는 정도다.
pub const LEADED: u32 = 13;
/// `PLAIN`의 `Instance::form`: 초록 잎이 단풍으로 물든 나무.
pub const BLOSSOM: u32 = 3;
/// `PLAIN`의 `Instance::form`: 붓질 없이 맑게 칠한 정령의 몸.
pub const CLEAR: u32 = 4;
/// `PLAIN`의 `Instance::form`: 그늘에 묻히지 않는 정령의 눈.
pub const EYES: u32 = 5;
/// `BRICK`의 `Instance::form`: 방 바깥의 축대와 먼 성. 색으로 벽돌과 바위와 지붕과 불 켜진 창을 가린다.
pub const FAR: u32 = 1;
/// `PLAIN`의 `Instance::form`: 제 빛을 조금 내는 동전과 값표.
pub const LUCENT: u32 = 6;
/// `PLAIN`의 `Instance::form`: `LUCENT`와 같지만 눈앞에서도 비우지 않는 값표와 무기.
pub const PRICED: u32 = 7;
/// CRYSTAL의 `form`. 뒤가 비치는 결정이다. 빛의 띠가 움직이는 몸에 붙어 다니고, 색이 1을 넘는 만큼 속에서 빛난다.
pub const FACET: u32 = 2;
/// 눈에 가까워지면 윗면과 빛나는 속까지 통째로 사라지는 저장 등불.
pub const WHOLE: u32 = 8;
/// `PLAIN`의 `Instance::form`: 저장 등불과 함께 비워지는 깃발.
pub const CLOTH: u32 = 12;
/// 발밑의 둥근 그늘.
pub const SOFT: u32 = 9;
/// `PLAIN`의 `Instance::form`: 구운 텍스처에 없는 잔결을 얹은 골렘의 돌.
pub const HEWN: u32 = 13;
/// `GLOW`의 `Instance::form`: 눈을 둘러싼 빗줄기 한 겹. 색에는 (반지름, 겹의 번호)가 온다. `weather::rain`이 넣는다.
pub const POUR: u32 = 5;
/// `PLAIN`의 `Instance::form`: 사진으로 뜬 모형. 바탕 바로 다음 층의 빨강과 초록이 법선, 파랑이 거칠기다(`shapes::load`).
pub const SCAN: u32 = 14;
/// `PLAIN`의 `Instance::form`: `SCAN`과 같지만 바탕의 알파로 오려 내고 바람에 흔들리는 잎.
pub const LEAF: u32 = 15;
/// `PLAIN`의 `Instance::form`: 비탈이면 바위, 평평하면 젖은 풀인 땅. 정점 색의 빨강이 1이면 진흙 길이고 0이면 풀이며, 초록이 1이면 턱과 금과 돌무더기가 드러난 맨바위산이다. 색의 알파가 2면 다 고인 물이다. 셰이더의 이름은 `SOIL`이다.
pub const EARTH: u32 = 16;
/// `PLAIN`의 `Instance::form`: `SCAN`과 같지만 비에 젖지 않는 인물.
pub const DRY: u32 = 17;
/// `PLAIN`의 `Instance::form`: `SCAN`과 같지만 바탕의 알파로 오려 내는 그물. `LEAF`와 달리 흔들리지도 비쳐 빛나지도 않는다.
pub const NET: u32 = 18;
/// `PLAIN`의 `Instance::form`: `SCAN`과 같지만 백 미터 밖에서 보는 땅. 그림 한 장이 수백 미터를 덮으므로 바위와 풀의 잔결을 겹쳐 입힌다.
pub const VALE: u32 = 26;
/// `PLAIN`의 `Instance::form`: 그을린 놋쇠로 부은 몸. 그림의 빛깔은 버리고 주름의 명암만 쓴다.
pub const CAST: u32 = 19;
/// `PLAIN`의 `Instance::form`: `SCAN`과 같지만 눈앞에서도 비우지 않는 것. 둥근 방 안에서는 벽도 디딤돌도 사람을 가리지 않는다.
pub const KEPT: u32 = 20;
/// `STONE`의 `Instance::form`: 그림자를 드리우지 않는 바깥벽. 달빛이 창으로 드는 자리는 셰이더의 `panes`가 정한다.
pub const UNCAST: u32 = 10;
/// 시작 화면의 성을 그린 판. `GLOW`와 함께 쓴다.
pub const PLATE: u32 = 4;
/// `GLOW`의 `Instance::form`: 스스로 빛나는 인물의 몸, 그리고 구석의 그늘이 얼룩지지 않는 살갗.
pub const BODY: u32 = 10;
pub const FACE: u32 = 11;
pub const CRYSTAL: u32 = 5;
/// `CRYSTAL`의 `Instance::form`: 대시로 깨는 얼음. 색 자리에 크기의 절반을 담는다.
pub const FROZEN: u32 = 1;
/// `CRYSTAL`의 `Instance::form`: 깨지지 않는 얼음. `FROZEN`에서 깨라는 표시만 뺐다.
pub const SOLID: u32 = 3;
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
/// 휘어 흐르는 바람길의 한 토막. 행렬의 세 열은 `m3`에서 잰 이차 베지에의 세 점이고, 색에는 (처음부터의 거리, 토막의 길이, 반지름)이 온다.
pub const STREAM: u32 = 25;

/// 시작 화면의 성을 비스듬히 비추는 빛의 방향.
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
/// 화면마다 비추는 촛불의 수와, 날고 터지는 것이 비추는 빛의 수. 셰이더의 `Scene::lamps`는 둘을 더한 것의 두 배다.
const LAMPS: usize = 10;
const FLARES: usize = 4;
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
/// 화면 요소의 재질로 쓰는 사진. 차례는 `ui.wgsl`의 `photos`와 같다.
const PHOTOS: [&[u8]; 3] = [
    include_bytes!("../assets/textures/wood.jpg"),
    include_bytes!("../assets/textures/cliff.jpg"),
    include_bytes!("../assets/textures/cliff_relief.jpg"),
];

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
    heroes: [Vec4; 3],
    // `hall::Mood`. w는 차례로 홍예가 시작하는 높이, 하늘이 막힌 정도, 창의 종류, 안개의 짙기다.
    low: Vec4,
    high: Vec4,
    key: Vec4,
    mist: Vec4,
    /// 어둠에 잠기는 높이, 바닥의 물기, 촛불의 수, 촛불이 흔들리는 폭.
    misc: Vec4,
    /// 벽의 창은 (벽의 자리, 첫 기둥, 칸의 길이, 반폭)과 (턱, 홍예가 시작하는 높이, 끝, 되풀이되는 간격이나 0). 둥근 구멍은 (x, z, 높이, 반지름).
    panes: [Vec4; 2],
    /// 자리와 닿는 거리, 빛깔과 흔들리는 때.
    lamps: [[Vec4; 2]; LAMPS + FLARES],
    /// 안개가 시작하는 거리, 창이 난 벽의 처음과 끝, 트인 곳에서 먼 것이 하늘빛에 다 잠기는 거리.
    haze: Vec4,
    /// `Weather::air`. 날씨표를 따르지 않는 층에서는 0이고 읽지 않는다.
    air: [Vec4; 7],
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
    /// 층이 고른 `weather::Weather`. 해나 달은 `Mood::sun`에 떠 있다.
    Weather = -4,
}

/// 한 번에 그릴 것.
pub struct Frame {
    /// 화면마다 눈과 바라보는 곳, 왼쪽 위와 크기(픽셀).
    pub views: Vec<(Pose, Rect)>,
    /// 두 사람의 자리. 앞을 가린 벽을 뚫어 보인다. w가 0이면 없고, 1보다 크면 그만큼 넓게 뚫는다.
    pub heroes: [Vec4; 3],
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
    pub mood: Mood,
    pub lamps: Vec<Lamp>,
}

/// 분할 화면 하나가 쓰는 것.
struct View {
    scene: Buffer,
    shadow: TextureView,
    shadow_group: BindGroup,
    leaf_group: BindGroup,
    main_group: BindGroup,
    light_group: BindGroup,
    /// 깊이를 읽으므로 창의 크기가 바뀌면 다시 만든다.
    shade_group: BindGroup,
}

/// 3D 장면을 그리는 파이프라인.
struct Passes {
    /// 비워질 수 있는 가까운 것의 깊이만 까는 것과, 그 자리에 색을 칠하는 것.
    carve: RenderPipeline,
    fill: RenderPipeline,
    /// 불투명한 것. `closed`는 속이 닫힌 도형의 뒷면을 버린다.
    solid: RenderPipeline,
    closed: RenderPipeline,
    /// 하늘과, 가장자리가 비치거나 셰이더가 모양을 오려 내는 것.
    main: RenderPipeline,
    clear: RenderPipeline,
    light: RenderPipeline,
    shadow: RenderPipeline,
    /// 알파로 오려 낸 잎의 그림자.
    leaf: RenderPipeline,
    shade: RenderPipeline,
}

/// 모든 화면이 함께 읽는 텍스처.
struct Art {
    textures: TextureView,
    picture_sampler: Sampler,
    shadow_sampler: Sampler,
}

/// 부를 때만 올리는 모형 한 묶음(`shapes::PACKS`)의 정점과 텍스처. 화면마다 제 텍스처를 묶은 `main_group`이 따로 있다.
struct Pack {
    vertices: Buffer,
    indices: Buffer,
    ranges: Vec<Range<u32>>,
    textures: TextureView,
    groups: [BindGroup; 2],
}

enum Slot {
    Away,
    /// 놀이를 멈추지 않게 따로 떼어 읽는 중이다.
    Coming(JoinHandle<Cargo>),
    Here(Pack),
}

/// GPU에 다 올려 두어, 그리는 쪽에서는 잇기만 하면 되는 묶음.
struct Cargo {
    vertices: Buffer,
    indices: Buffer,
    ranges: Vec<Range<u32>>,
    spheres: Vec<Vec4>,
    hulls: Vec<Hull>,
    textures: TextureView,
}

fn cargo(n: usize, device: &Device, queue: &Queue) -> Cargo {
    let Meshes { vertices: mesh, ranges, mut textures } = shapes::pack(n);
    // 안개는 텍스처 묶음의 맨 끝 장에서 구름을 읽는다. 없으면 인물에게만 다른 안개가 낀다.
    textures.push(image::load_from_memory(RELIEFS[RELIEFS.len() - 1]).expect("텍스처를 읽을 수 없습니다").into_rgba8());
    let (vertices, order) = weld(&mesh, &ranges);
    let part = |r: &Range<u32>| &mesh[r.start as usize..r.end as usize];
    let buffer = |bytes: &[u8], usage| {
        let buffer = device.create_buffer(&BufferDescriptor { label: None, size: bytes.len() as u64, usage: usage | BufferUsages::COPY_DST, mapped_at_creation: false });
        queue.write_buffer(&buffer, 0, bytes);
        buffer
    };
    Cargo {
        spheres: ranges.iter().map(|r| sphere(part(r))).collect(),
        hulls: ranges.iter().map(|r| hull(part(r))).collect(),
        vertices: buffer(bytemuck::cast_slice(&vertices), BufferUsages::VERTEX),
        indices: buffer(bytemuck::cast_slice(&order), BufferUsages::INDEX),
        textures: hang(device, queue, textures.len(), textures.into_iter().map(halves), TextureFormat::Rgba8UnormSrgb),
        ranges,
    }
}

/// 아직 올리지 않은 도형을 감싼 공. 어느 화면에도 걸리지 않아 그리는 목록에 들지 않는다.
const ABSENT: Vec4 = Vec4::new(0.0, 0.0, 0.0, f32::NEG_INFINITY);

pub struct Renderer {
    /// 그림 파일로 저장할 때는 창이 없다.
    surface: Option<Surface<'static>>,
    /// 다른 모니터로 옮기면 밀도가 달라진다.
    window: Option<Arc<Window>>,
    density: f32,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    graphics: Graphics,
    shader: ShaderModule,
    passes: Passes,
    art: Art,
    views: [View; 2],
    vertices: Buffer,
    indices: Buffer,
    /// 도형마다 `indices`에서 차지하는 범위.
    shapes: Vec<Range<u32>>,
    /// 도형마다 감싼 공의 가운데와 반지름.
    spheres: Vec<Vec4>,
    hulls: Vec<Hull>,
    packs: [Slot; PACKS.len()],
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
        let surface = window.clone().map(|w| instance.create_surface(w).expect("화면 표면을 만들 수 없습니다"));
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: surface.as_ref(),
            ..Default::default()
        }))
        .expect("사용할 수 있는 GPU가 없습니다");
        println!("GPU: {}", adapter.get_info().name);
        // shortcut: 모든 층의 모형을 한 버퍼에 담아 기본 한도(256MB)를 넘는다, 그래픽 메모리가 모자라면 층마다 나눠 올린다
        // 머그샷이 기본 한도(256장)를 넘는다.
        let required_limits = Limits { max_buffer_size: adapter.limits().max_buffer_size, max_texture_array_layers: adapter.limits().max_texture_array_layers, ..Limits::default() };
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor { required_limits, ..Default::default() }))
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
        assert_eq!(shapes.len(), COMMON, "늘 올리는 도형은 묶음의 도형보다 앞에 있어야 합니다");
        let packed = (0..PACKS.len()).map(shapes::size).sum();
        let spheres = shapes.iter().map(|r| sphere(&mesh[r.start as usize..r.end as usize])).chain(std::iter::repeat_n(ABSENT, packed)).collect();
        let hulls = shapes.iter().map(|r| hull(&mesh[r.start as usize..r.end as usize])).chain(std::iter::repeat_n(((Vec3::ZERO, Vec3::ZERO), false), packed)).collect();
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
        let Targets { color, depth, glow } = targets(&device, &post, &config, graphics, density(window.as_ref()));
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
        // 가늘게 쓰므로 반으로 줄여도 넉넉하다. 셰이더가 sRGB에서 칠하므로 값을 그대로 읽는다.
        let photos = PHOTOS.map(|jpg| image::load_from_memory(jpg).expect("재질 사진을 읽을 수 없습니다").resize_exact(512, 512, image::imageops::FilterType::Triangle).into_rgba8());
        let photos = upload(&device, &queue, photos.into(), TextureFormat::Rgba8Unorm);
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
                BindGroupEntry { binding: 5, resource: BindingResource::TextureView(&photos) },
            ],
        });
        let doors = Doors::new(&device, &queue, config.format);
        Self {
            lost: false,
            density: density(window.as_ref()),
            window,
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
            hulls,
            packs: [const { Slot::Away }; PACKS.len()],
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
        self.density = density(self.window.as_ref());
        if let Some(surface) = &self.surface {
            surface.configure(&self.device, &self.config);
        }
        Targets { color: self.color, depth: self.depth, glow: self.glow } = targets(&self.device, &self.post, &self.config, self.graphics, self.density);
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
        for n in 0..self.packs.len() {
            let Slot::Here(pack) = &self.packs[n] else { continue };
            let groups = self.groups(&pack.textures);
            if let Slot::Here(pack) = &mut self.packs[n] {
                pack.groups = groups;
            }
        }
    }

    /// 묶음의 텍스처를 화면마다의 `main_group`처럼 묶는다.
    fn groups(&self, textures: &TextureView) -> [BindGroup; 2] {
        self.views.each_ref().map(|v| main_group(&self.device, &self.passes, &self.art, textures, (&v.scene, &v.shadow, &self.bones)))
    }

    /// `wanted`인 묶음만 올려 두고 나머지는 내린다. 다 읽을 때까지 그 도형은 그리지 않는다. `wait`이면 다 읽을 때까지 멈춰 기다린다. 그릴 수 있게 된 묶음을 돌려준다.
    pub fn fetch(&mut self, wanted: [bool; PACKS.len()], wait: bool) -> [bool; PACKS.len()] {
        for (n, wanted) in wanted.into_iter().enumerate() {
            if !wanted && !matches!(self.packs[n], Slot::Away) {
                self.packs[n] = Slot::Away;
                let first = (0..n).map(shapes::size).sum::<usize>() + COMMON;
                self.spheres[first..first + shapes::size(n)].fill(ABSENT);
            } else if wanted && matches!(self.packs[n], Slot::Away) {
                self.packs[n] = Slot::Coming(std::thread::spawn({
                    let (device, queue) = (self.device.clone(), self.queue.clone());
                    move || cargo(n, &device, &queue)
                }));
            }
        }
        for n in 0..self.packs.len() {
            if !matches!(&self.packs[n], Slot::Coming(job) if wait || job.is_finished()) {
                continue;
            }
            let Slot::Coming(job) = std::mem::replace(&mut self.packs[n], Slot::Away) else { continue };
            let Cargo { vertices, indices, ranges, spheres, hulls, textures } = job.join().expect("모형을 읽을 수 없습니다");
            let first = (0..n).map(shapes::size).sum::<usize>() + COMMON;
            self.spheres[first..first + spheres.len()].copy_from_slice(&spheres);
            self.hulls[first..first + hulls.len()].copy_from_slice(&hulls);
            self.packs[n] = Slot::Here(Pack { vertices, indices, ranges, groups: self.groups(&textures), textures });
        }
        self.packs.each_ref().map(|slot| matches!(slot, Slot::Here(_)))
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
        let Frame { views, heroes, instances, bones, ui, veil, under, time, sky, mood, lamps } = frame;
        self.queue.write_buffer(&self.bones, 0, bytemuck::cast_slice(&bones[..bones.len().min(MAX_BONES)]));
        // 3D 장면은 설정에 따라 창보다 작게 그린 뒤 `post`에서 늘린다.
        let inner = inner(&self.config, self.graphics, self.density);
        let shrink = inner / self.size();
        let shrunk = |(at, size): Rect| (at * shrink, size * shrink);
        let shots: Vec<_> = self.views.iter().zip(views.iter().map(|&(view, rect)| (view, shrunk(rect)))).collect();
        let sun = if *sky == Sky::Night { NIGHT } else { mood.sun }.normalize();
        let shadow_size = SHADOWS[self.graphics.shadow as usize];
        // 나눠 볼 때는 제 사람만, 함께 보면 둘 다다.
        let own = |n: usize| -> [Vec4; 3] { std::array::from_fn(|i| if shots.len() == 1 || i == n || i == 2 { heroes[i] } else { Vec4::ZERO }) };
        // 날씨가 있는 새 층에서는 기술의 빛이 돌을 네온빛으로 물들이지 않게 빛깔과 세기를 누른다.
        let calm = |l: Lamp| if mood.weather.is_some() { Lamp { color: l.color.lerp(Vec3::splat(l.color.element_sum() / 3.0), 0.8) * 0.3, ..l } } else { l };
        let flares: Vec<Lamp> = instances.iter().filter_map(crate::fx::lamp).map(calm).collect();
        for (n, &(View { scene: buffer, .. }, (pose, (at, size)))) in shots.iter().enumerate() {
            // 셰이더는 앞에서부터 센 만큼만 읽는다. 촛불과 자리를 다투지 않아 터질 때마다 촛불이 꺼지지 않는다.
            let mut lit = [[Vec4::ZERO; 2]; LAMPS + FLARES];
            let lens = view_proj(pose, size);
            let near = nearest::<LAMPS>(lamps, pose.target, lens).into_iter().chain(nearest::<FLARES>(&flares, pose.target, lens));
            let count = near.filter(|l| l[0].w > 0.0).zip(&mut lit).map(|(l, slot)| *slot = l).count();
            let scene = Scene {
                view_proj: lens,
                sun_view_proj: sun_view(sun, shadow_size, pose),
                eye: pose.eye.extend(*time),
                sun: sun.extend(*sky as i32 as f32),
                rect: Vec4::new(at.x, at.y, size.x, size.y),
                heroes: own(n),
                low: mood.low.extend(mood.spring),
                high: mood.high.extend(mood.shut),
                key: mood.key.extend(mood.kind as f32),
                mist: mood.mist.extend(mood.density),
                misc: Vec4::new(mood.pit, mood.wet, count as f32, mood.flicker),
                panes: mood.window,
                lamps: lit,
                // 멀리서 옆으로 보는 화면에서도 눈과 사람 사이에는 안개가 없다.
                haze: Vec4::new((pose.eye.distance(pose.target) + 6.0).max(12.0), mood.ends.x, mood.ends.y, mood.far),
                air: mood.weather.map_or([Vec4::ZERO; 7], |w| w.air(mood.flash)),
            };
            self.queue.write_buffer(buffer, 0, bytemuck::bytes_of(&scene));
        }
        let solid = instances.partition_point(|i| i.order().0 == 0);
        let lights = instances.partition_point(|i| i.order().0 < 2);
        let around: Vec<Vec4> = instances.iter().map(|i| reach(self.spheres[i.shape as usize], i)).collect();
        let mut seen = vec![];
        // 화면마다 비워질 수 있는 가까운 것, 나머지 불투명한 것, 하늘처럼 따로 그리는 것, 반투명한 것, 빛의 차례다. 넘치면 뒤에 담는 그림자부터 빠진다.
        let lists: Vec<_> = shots
            .iter()
            .enumerate()
            .map(|(n, &(_, (pose, (_, size))))| {
                let own = own(n);
                let lens = view_proj(pose, size);
                // 좁은 렌즈에서는 먼 것도 크게 보인다.
                let speck = (SPECK / half(LENS)).max(SPECK_PIXELS / size.y) * half(pose.lens);
                // 값표의 글자는 작은 도형을 모은 것이라 획이 빠지면 안 된다.
                let small = |i: &Instance| (Shape::OakTree as u32..COMMON as u32).contains(&i.shape) || i.shape == Shape::Bush as u32 || i.shape == Shape::Flower as u32;
                let large = |i: &Instance, at: Vec3, reach: f32| faces(i, pose.eye) && (!small(i) || reach > at.distance(pose.eye) * speck);
                let gaps = gaps(pose.eye, own);
                let mut lists: [Vec<usize>; 5] = Default::default();
                let shown = visible((instances, &around), 0..instances.len(), lens, large);
                // 먼 마을은 세모가 픽셀만큼 작고 서로 가려, 깊이부터 깔아야 같은 데를 여러 번 칠하지 않는다.
                let village = shown.iter().any(|&n| afar(instances[n].shape));
                for n in shown {
                    let list = if n >= lights { 4 } else if n >= solid { 3 } else if village && backdrop(instances[n].shape) { Kind::Near as usize } else { self.kind(&instances[n], around[n], &gaps) as usize };
                    lists[list].push(n);
                }
                // 껍데기는 거꾸로 그린다. 벽의 판보다 그 앞의 창과 기둥이 먼저 서야 가려진 곳을 두 번 칠하지 않는다.
                let shell = lists[1].partition_point(|&n| instances[n].shape < Shape::HallSheet as u32);
                lists[1][shell..].reverse();
                lists.map(|list| gather(&mut seen, (instances, &self.hulls), list))
            })
            .collect();
        let shadows: Vec<_> = shots
            .iter()
            .map(|&(_, (pose, _))| {
                if self.graphics.shadow == 0 {
                    // 빈 그림자 지도는 모두 햇빛이다.
                    return [vec![], vec![]];
                }
                let large = |i: &Instance, at: Vec3, reach: f32| casts(i) && reach > at.distance(pose.target) * SHADOW_SPECK;
                let (cut, whole): (Vec<_>, Vec<_>) = visible((instances, &around), 0..solid, sun_view(sun, shadow_size, pose), large).into_iter().partition(|&n| leafy(&instances[n]));
                [whole, cut].map(|list| gather(&mut seen, (instances, &self.hulls), list))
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
            for (pipeline, group, draws) in [(&self.passes.shadow, &view.shadow_group, &draws[0]), (&self.passes.leaf, &view.leaf_group, &draws[1])] {
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, group, &[]);
                self.draw_shapes(&mut pass, draws, None);
            }
        }
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &self.color,
                depth_slice: None,
                resolve_target: self.graphics.smooth.then_some(&self.glow.scene),
                ops: Operations {
                    load: LoadOp::Clear(Color::BLACK),
                    store: if self.graphics.smooth { StoreOp::Discard } else { StoreOp::Store },
                },
            })],
            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: &self.depth,
                depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        for (n, (&(view, (_, (at, size))), [near, solid, odd, clear, light])) in shots.iter().zip(&lists).enumerate() {
            pass.set_viewport(at.x, at.y, size.x, size.y, 0.0, 1.0);
            for pipeline in [&self.passes.carve, &self.passes.fill] {
                pass.set_pipeline(pipeline);
                self.draw_shapes(&mut pass, near, Some(n));
            }
            for (pipeline, closed) in [(&self.passes.closed, true), (&self.passes.solid, false)] {
                pass.set_pipeline(pipeline);
                self.draw_shapes(&mut pass, solid.iter().filter(|d| d.closed == closed), Some(n));
            }
            pass.set_pipeline(&self.passes.main);
            self.draw_shapes(&mut pass, odd, Some(n));
            pass.set_pipeline(&self.passes.clear);
            self.draw_shapes(&mut pass, clear, Some(n));
            pass.set_pipeline(&self.passes.light);
            pass.set_bind_group(0, &view.light_group, &[]);
            self.draw_shapes(&mut pass, light, None);
        }
        drop(pass);
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &self.glow.shade,
                depth_slice: None,
                resolve_target: None,
                ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store },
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
        drop(pass);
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

    /// 불투명한 `i`를 어느 파이프라인으로 그릴지. `gaps`는 셰이더가 벽을 비울 수 있는 자리다.
    fn kind(&self, i: &Instance, ball: Vec4, gaps: &Gaps) -> Kind {
        let odd = matches!(i.material, SKY | BUBBLE | FLAME) || i.material == GLOW && i.form == PLATE || i.material == PLAIN && i.form == SOFT || i.material == CRYSTAL && i.form == FACET;
        if odd {
            Kind::Odd
        } else if leafy(i) || near(i, self.hulls[i.shape as usize], ball, gaps) {
            Kind::Near
        } else {
            Kind::Solid
        }
    }

    /// `view`는 텍스처를 읽는 차례에서 몇 번째 화면인지다. 묶음의 도형은 제 버퍼와 텍스처로 바꿔 끼우고 그린다.
    fn draw_shapes<'a>(&self, pass: &mut RenderPass, draws: impl IntoIterator<Item = &'a Draw>, view: Option<usize>) {
        pass.set_vertex_buffer(1, self.instances.slice(..));
        let mut last = None;
        for Draw { shape, range, .. } in draws {
            let packed = shapes::packed(*shape);
            let (vertices, indices, part, groups) = match packed.map(|(pack, n)| (&self.packs[pack], n)) {
                None => (&self.vertices, &self.indices, &self.shapes[*shape as usize], None),
                Some((Slot::Here(p), n)) => (&p.vertices, &p.indices, &p.ranges[n], Some(&p.groups)),
                Some(_) => continue,
            };
            let from = Some(packed.map(|p| p.0));
            if last != from {
                last = from;
                pass.set_vertex_buffer(0, vertices.slice(..));
                pass.set_index_buffer(indices.slice(..), IndexFormat::Uint32);
                if let Some(view) = view {
                    pass.set_bind_group(0, groups.map_or(&self.views[view].main_group, |g| &g[view]), &[]);
                }
            }
            pass.draw_indexed(part.clone(), 0, range.clone());
        }
    }
}

/// 한 번에 그리는 도형 하나와, 인스턴스 버퍼에서 이어진 범위.
#[derive(PartialEq, Debug)]
struct Draw {
    shape: u32,
    /// 뒷면을 버려도 되는 것.
    closed: bool,
    range: Range<u32>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    /// 비워질 수 있을 만큼 가까운 것과, 깊이를 깔 때 오려 내는 잎
    Near,
    Solid,
    /// 하늘과, 셰이더가 비치게 하거나 오려 내는 것
    Odd,
}

/// 창밖에 멀리 보이는 집.
fn afar(shape: u32) -> bool {
    (Shape::VilHouseFar as u32..=Shape::VilStableFar as u32).contains(&shape)
}

/// 먼 마을과, 그 둘레의 바위와 땅과 성.
fn backdrop(shape: u32) -> bool {
    use Shape::*;
    afar(shape) || [VilBoulder, VilYard, VilCastleCrag, CastleSouth, CastleNorth, CastleNave].iter().any(|s| *s as u32 == shape)
}

/// 알파로 오려 내는 것.
fn leafy(i: &Instance) -> bool {
    i.material == PLAIN && matches!(i.form, LEAF | NET)
}

/// 셰이더의 `opened`가 벽을 비울 수 있는 자리.
struct Gaps {
    /// 아래의 공을 모두 감싼 공. 멀리 있는 대부분을 한 번에 거른다.
    all: Vec4,
    /// 첫 번째는 눈의 둘레이고, 나머지는 눈에서 사람까지 벌어지는 원뿔이다.
    balls: Vec<Vec4>,
}

fn gaps<const N: usize>(eye: Vec3, heroes: [Vec4; N]) -> Gaps {
    const STEPS: usize = 8;
    let mut balls = vec![eye.extend(5.0)];
    for hero in heroes.into_iter().filter(|h| h.w > 0.0) {
        let (to, wide) = (hero.truncate() - eye, 2.4 * (1.0 + (hero.w - 1.0) * 1.6).max(0.0));
        balls.extend((1..=STEPS).map(|n| {
            let (end, half) = (n as f32 / STEPS as f32, 0.5 / STEPS as f32);
            (eye + to * (end - half)).extend(wide * end + to.length() * half)
        }));
    }
    let all = balls.iter().map(|b| b.truncate().distance(eye) + b.w).fold(0.0, f32::max);
    Gaps { all: eye.extend(all), balls }
}

/// 비워질 수 있는지. 껍데기는 뒤에서 보이지 않으므로 비울 일이 없다.
fn near(i: &Instance, hull: Hull, ball: Vec4, gaps: &Gaps) -> bool {
    i.bones == 0 && !SHELL.contains(&i.shape) && !crate::roof::WHOLLY.iter().any(|s| *s as u32 == i.shape) && touches(hull.0, i, ball, gaps)
}

/// 놓인 도형을 감싼 상자가 `gaps` 가운데 하나에 닿는지. 넉넉하게 잡는다.
fn touches((low, high): (Vec3, Vec3), i: &Instance, ball: Vec4, gaps: &Gaps) -> bool {
    // 저장 등불과 축대는 더 멀리서부터 비운다.
    let wide = if i.form == WHOLE || i.form == CLOTH || i.material == BRICK && i.form == FAR { 4.5 } else { 0.0 };
    if gaps.all.truncate().distance_squared(ball.truncate()) > (gaps.all.w + 0.3 + wide + ball.w).powi(2) {
        return false;
    }
    // 0.3은 바람에 흔들리는 잎의 몫이다.
    let mut close = gaps.balls.iter().enumerate().map(|(n, gap)| (gap.truncate(), gap.w + 0.3 + if n == 0 { wide } else { 0.0 }))
        .filter(|&(at, reach)| at.distance_squared(ball.truncate()) <= (ball.w + reach).powi(2)).peekable();
    if close.peek().is_none() {
        return false;
    }
    let axes = [i.model.x_axis, i.model.y_axis, i.model.z_axis].map(Vec4::truncate);
    let long = Vec3::from(axes.map(Vec3::length)).max(Vec3::splat(0.00001));
    let [x, y, z] = [0, 1, 2].map(|k| axes[k] / long[k]);
    // 축이 비스듬하면 상자로 잴 수 없다.
    if x.dot(y).abs().max(y.dot(z).abs()).max(z.dot(x).abs()) > 0.001 {
        return true;
    }
    close.any(|(at, reach)| {
        let from = at - i.model.w_axis.truncate();
        let at = Vec3::new(from.dot(x), from.dot(y), from.dot(z));
        // 납작하게 눌린 축은 방향을 몰라 거리가 0으로 나온다. 닿은 쪽으로 틀리므로 괜찮다.
        at.distance_squared(at.clamp(low * long, high * long)) <= reach * reach
    })
}

/// 도형의 둘레와, 속이 닫혀 바깥에서는 뒷면이 보이지 않는지.
type Hull = ((Vec3, Vec3), bool);

fn hull(vertices: &[Vertex]) -> Hull {
    let points = || vertices.iter().map(|v| v.position);
    let around = points().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), p| (low.min(p), high.max(p)));
    // 같은 자리의 꼭짓점은 법선이 달라도 하나로 본다. 0을 더해 -0을 0으로 바꾼다.
    let mut ids = HashMap::new();
    let corners: Vec<usize> = points().map(|p| { let next = ids.len(); *ids.entry((p + 0.0).to_array().map(f32::to_bits)).or_insert(next) }).collect();
    // 떨어진 조각마다 부피를 재야 뒤집힌 조각을 찾는다.
    let mut roots: Vec<usize> = (0..ids.len()).collect();
    fn root(roots: &mut [usize], mut n: usize) -> usize {
        while roots[n] != n {
            roots[n] = roots[roots[n]];
            n = roots[n];
        }
        n
    }
    let mut edges: HashMap<(usize, usize), i32> = HashMap::new();
    for face in corners.chunks_exact(3) {
        for (a, b) in [(face[0], face[1]), (face[1], face[2]), (face[2], face[0])] {
            if a != b {
                *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
            }
            let (a, b) = (root(&mut roots, a), root(&mut roots, b));
            roots[a] = b;
        }
    }
    let mut volumes: HashMap<usize, f32> = HashMap::new();
    let middle = around.0.midpoint(around.1);
    for (face, v) in corners.chunks_exact(3).zip(vertices.chunks_exact(3)) {
        let [a, b, c] = [0, 1, 2].map(|n| v[n].position - middle);
        *volumes.entry(root(&mut roots, face[0])).or_default() += a.dot(b.cross(c));
    }
    (around, edges.values().all(|&n| n == 0) && volumes.values().all(|&v| v > 0.0))
}

/// 성의 껍데기는 안쪽에서만 보인다. 천장의 원점은 꼭대기다.
fn faces(i: &Instance, eye: Vec3) -> bool {
    let at = i.model.w_axis.truncate();
    if ROOF.contains(&i.shape) {
        eye.y < at.y
    } else {
        let front = (eye - at).dot(i.model.z_axis.truncate().normalize_or_zero());
        // 연출의 눈이 벽에 붙으면 바로 곁의 기둥이 화면을 막는다. 판은 그대로 두어 벽에 구멍이 나지 않는다.
        let beside = i.shape != Shape::HallSheet as u32 && front < 1.6 && (eye - at).with_y(0.0).length() < 4.0;
        // 문을 등 뒤에서 보면 문틀은 비워지는데 빛의 막과 글자만 남아 사람을 가린다.
        let door = i.material == HALL || i.shape == Shape::Runes as u32;
        // 벽에 건 장미창도 벽 뒤로 물러난 눈을 가리지 않게 앞에서만 보인다. 틀은 벽에서 0.6m쯤 나온다.
        let rose = i.shape == Shape::Rose as u32 || i.shape == Shape::RoseGlass as u32;
        (!rose || front > 1.0) && (!(SHELL.contains(&i.shape) || door) || front > 0.0 && (door || !beside))
    }
}

/// 그림자를 드리우는 것. 껍데기와 벽의 장식은 창으로 드는 달빛을 막지 않는다.
fn casts(i: &Instance) -> bool {
    let wall = SHELL.contains(&i.shape) || (Shape::Lancet as u32..=Shape::Arcade as u32).contains(&i.shape) || i.material == STONE && i.form == UNCAST;
    let shadeless = crate::roof::SHADELESS.iter().any(|s| *s as u32 == i.shape);
    !wall && !shadeless && !matches!(i.material, SKY | GLOW | FLAME | ENERGY)
}

/// 화면에 빛이 닿는 것 가운데 `at`에서 가까운 촛불들. 다음 것과 자리를 바꿀 때 튀지 않게 끝의 것은 서서히 꺼진다.
/// 화면을 벗어나는 것은 그만큼 먼 것으로 쳐, 눈을 돌릴 때 나머지의 밝기가 한 번에 바뀌지 않는다.
fn nearest<const N: usize>(lamps: &[Lamp], at: Vec3, lens: Mat4) -> [[Vec4; 2]; N] {
    let planes = planes(lens);
    let shown = |l: &Lamp| (planes.iter().map(|p| p.dot(l.at.extend(1.0))).fold(f32::INFINITY, f32::min) / l.radius + 1.0).min(1.0);
    let mut near: Vec<(f32, &Lamp)> = lamps.iter().map(|l| (shown(l), l)).filter(|(part, _)| *part > 0.0).map(|(part, l)| (l.at.distance(at) / part, l)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let end = near.get(N).map_or(f32::INFINITY, |l| l.0);
    std::array::from_fn(|n| {
        near.get(n).map_or([Vec4::ZERO; 2], |&(far, l)| {
            let dim = ((1.0 - far / end) / 0.2).clamp(0.0, 1.0);
            [l.at.extend(l.radius), (l.color * dim * dim * (3.0 - 2.0 * dim)).extend(l.seed)]
        })
    })
}

/// `range`에서 `lens`에 비치고 `keep`이 남기는 것의 번호. `keep`은 감싼 공의 가운데와 반지름도 받는다.
fn visible((instances, around): (&[Instance], &[Vec4]), range: Range<usize>, lens: Mat4, keep: impl Fn(&Instance, Vec3, f32) -> bool) -> Vec<usize> {
    let planes = planes(lens);
    range.filter(|&n| {
        let (middle, reach) = (around[n].truncate(), around[n].w);
        keep(&instances[n], middle, reach) && planes.iter().all(|p| p.dot(middle.extend(1.0)) > -reach)
    }).collect()
}

/// `list`의 것을 `seen`에 차례 그대로 옮겨 담는다. 자리가 없으면 나머지는 그리지 않는다.
fn gather(seen: &mut Vec<Instance>, (instances, hulls): (&[Instance], &[Hull]), list: Vec<usize>) -> Vec<Draw> {
    let mut draws: Vec<Draw> = vec![];
    for i in list.into_iter().map(|n| &instances[n]).take(MAX_INSTANCES - seen.len()) {
        let at = seen.len() as u32;
        // 뒤집어 놓거나 뼈로 움직이는 것은 앞뒤를 알 수 없다.
        let closed = (hulls[i.shape as usize].1 || SHELL.contains(&i.shape)) && i.bones == 0 && i.model.determinant() > 0.0;
        match draws.last_mut() {
            Some(d) if (d.shape, d.closed) == (i.shape, closed) => d.range.end = at + 1,
            _ => draws.push(Draw { shape: i.shape, closed, range: at..at + 1 }),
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
    if i.material == STREAM {
        let far = (0..3).map(|n| i.model.col(n).truncate().length()).fold(0.0, f32::max);
        return i.model.w_axis.truncate().extend(far + i.color.z);
    }
    let size = (0..3).map(|n| i.model.col(n).truncate().length_squared()).fold(0.0, f32::max).sqrt();
    // 팔다리를 뻗으면 서 있는 모형보다 커진다.
    let bound = if i.bones > 0 { 2.0 } else { 1.0 };
    // 째깍은 몸이 화면 밖에 있어도 뻗은 바늘이 보일 수 있다.
    let needle = if matches!(i.shape, s if s == Shape::JekkakNib as u32) { sim::clock::LASH + 1.0 } else { 0.0 };
    // 셰이더가 흔들거나 부풀리는 만큼
    let sway = match i.material {
        AURA | BLAZE => 1.3,
        GRASS | FLAME | FIN | SPRITE => 0.3,
        PLAIN if i.form == LEAF => 0.3,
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

/// `size` 크기의 화면에 월드를 비추는 행렬.
pub fn view_proj(pose: Pose, size: Vec2) -> Mat4 {
    let Pose { eye, target, lens, .. } = pose;
    let aspect = size.x / size.y;
    let half = half(lens) * (MIN_ASPECT / aspect).max(1.0);
    let projection = glam::camera::rh::proj::directx::perspective(half.atan() * 2.0, aspect, 0.1, 8000.0);
    projection * glam::camera::rh::view::look_at_mat4(eye, target, pose.up())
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
    hang(device, queue, textures.len(), textures.into_iter().map(halves), format)
}

/// 제 크기부터 한 점이 될 때까지 반씩 줄인 그림들.
fn halves(picture: image::RgbaImage) -> Vec<image::RgbaImage> {
    let side = picture.width();
    let mut levels = vec![picture];
    for level in 1..=side.ilog2() {
        levels.push(image::imageops::resize(&levels[level as usize - 1], side >> level, side >> level, image::imageops::FilterType::Triangle));
    }
    levels
}

/// 다 줄여 둔 그림 `count`장을 한 묶음으로 올린다.
fn hang(device: &Device, queue: &Queue, count: usize, layers: impl Iterator<Item = Vec<image::RgbaImage>>, format: TextureFormat) -> TextureView {
    let mut layers = layers.peekable();
    let side = layers.peek().expect("그림이 없습니다")[0].width();
    let texture = device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d { width: side, height: side, depth_or_array_layers: count as u32 },
        mip_level_count: side.ilog2() + 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    for (layer, levels) in layers.enumerate() {
        for (mip_level, picture) in levels.iter().enumerate() {
            let size = picture.width();
            queue.write_texture(
                TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: mip_level as u32,
                    origin: Origin3d { x: 0, y: 0, z: layer as u32 },
                    aspect: TextureAspect::All,
                },
                picture,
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
    let shadow = |vertex, fragment: Option<&str>| device.create_render_pipeline(&RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: VertexState {
            module: shader,
            entry_point: Some(vertex),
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
        fragment: fragment.map(|entry| FragmentState { module: shader, entry_point: Some(entry), compilation_options: Default::default(), targets: &[] }),
        multiview_mask: None,
        cache: None,
    });
    let (shadow, leaf) = (shadow("vs_shadow", None), shadow("vs_leaf", Some("fs_leaf")));
    // 묶음 하나를 여러 파이프라인이 함께 쓰려면 배치를 직접 적어야 한다.
    let entry = |binding, ty| BindGroupLayoutEntry { binding, visibility: ShaderStages::VERTEX_FRAGMENT, ty, count: None };
    let data = |ty| BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
    let picture = |sample_type, view_dimension| BindingType::Texture { sample_type, view_dimension, multisampled: false };
    let group = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            entry(0, data(BufferBindingType::Uniform)),
            entry(1, picture(TextureSampleType::Depth, TextureViewDimension::D2)),
            entry(2, BindingType::Sampler(SamplerBindingType::Comparison)),
            entry(3, picture(TextureSampleType::Float { filterable: true }, TextureViewDimension::D2Array)),
            entry(4, BindingType::Sampler(SamplerBindingType::Filtering)),
            entry(5, data(BufferBindingType::Storage { read_only: true })),
        ],
    });
    let shared = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&group)], immediate_size: 0 });
    let scene_pipeline = |fragment, cull_mode, (depth_write, depth_compare), blend: Option<BlendState>, write_mask| device.create_render_pipeline(&RenderPipelineDescriptor {
        label: None,
        layout: (fragment != "fs_light").then_some(&shared),
        vertex: VertexState {
            module: shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &vertex_buffers,
        },
        primitive: PrimitiveState { cull_mode, ..Default::default() },
        depth_stencil: Some(DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(depth_write),
            depth_compare: Some(depth_compare),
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
                blend,
                write_mask,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let (all, near) = (ColorWrites::ALL, CompareFunction::Less);
    let carve = scene_pipeline("fs_carve", None, (true, near), None, ColorWrites::empty());
    let fill = scene_pipeline("fs_solid", None, (false, CompareFunction::Equal), None, all);
    let solid = scene_pipeline("fs_solid", None, (true, near), None, all);
    let closed = scene_pipeline("fs_solid", Some(Face::Back), (true, near), None, all);
    let main = scene_pipeline("fs", None, (true, near), Some(BlendState::ALPHA_BLENDING), all);
    // 비눗방울 뒤의 옷과 빛이 지워지지 않게 깊이를 남기지 않는다.
    let clear = scene_pipeline("fs", None, (false, near), Some(BlendState::ALPHA_BLENDING), all);
    // 알파를 미리 곱한 색이라 빛나는 것과 가리는 것을 한 번에 그린다.
    let light = scene_pipeline("fs_light", None, (false, near), Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING), all);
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
    Passes { carve, fill, solid, closed, main, clear, light, shadow, leaf, shade }
}

fn views(device: &Device, passes: &Passes, art: &Art, bones: &Buffer, depth: &TextureView, graphics: Graphics) -> [View; 2] {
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
        // 그림자 지도에 그리는 동안에는 그 지도가 든 `main_group`을 쓸 수 없다.
        let [leaf_group, light_group] = [&passes.leaf, &passes.light].map(|pipeline| device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry { binding: 0, resource: scene.as_entire_binding() },
                BindGroupEntry { binding: 3, resource: BindingResource::TextureView(&art.textures) },
                BindGroupEntry { binding: 4, resource: BindingResource::Sampler(&art.picture_sampler) },
                BindGroupEntry { binding: 5, resource: bones.as_entire_binding() },
            ],
        }));
        let main_group = main_group(device, passes, art, &art.textures, (&scene, &shadow, bones));
        let shade_group = shade_group(device, &passes.shade, &scene, depth);
        View { scene, shadow, shadow_group, leaf_group, main_group, light_group, shade_group }
    })
}

/// 색을 칠하는 파이프라인이 읽는 것. 텍스처만 묶음마다 다르다.
fn main_group(device: &Device, passes: &Passes, art: &Art, textures: &TextureView, (scene, shadow, bones): (&Buffer, &TextureView, &Buffer)) -> BindGroup {
    device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &passes.main.get_bind_group_layout(0),
        entries: &[
            BindGroupEntry { binding: 0, resource: scene.as_entire_binding() },
            BindGroupEntry { binding: 1, resource: BindingResource::TextureView(shadow) },
            BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&art.shadow_sampler) },
            BindGroupEntry { binding: 3, resource: BindingResource::TextureView(textures) },
            BindGroupEntry { binding: 4, resource: BindingResource::Sampler(&art.picture_sampler) },
            BindGroupEntry { binding: 5, resource: bones.as_entire_binding() },
        ],
    })
}

/// 3D 장면을 그리는 크기(픽셀).
fn inner(config: &SurfaceConfiguration, graphics: Graphics, density: f32) -> Vec2 {
    let part = DETAILS[graphics.detail as usize] as f32 / 100.0 * (DENSEST / density).min(1.0);
    Vec2::from([config.width, config.height].map(|n| (n as f32 * part + 0.001).floor().max(1.0)))
}

/// 3D 장면을 그리는 가장 촘촘한 밀도. 화면의 한 점에 픽셀이 둘씩인 맥에서 모두 그리면 두 배 가까이 느린데, 눈으로는 거의 가릴 수 없다. 글자와 메뉴는 늘 화면의 픽셀대로 그린다.
const DENSEST: f32 = 1.5;

/// 화면의 한 점을 이루는 픽셀 수.
fn density(window: Option<&Arc<Window>>) -> f32 {
    window.filter(|_| cfg!(target_os = "macos")).map_or(1.0, |w| w.scale_factor() as f32)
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

fn targets(device: &Device, post: &Post, config: &SurfaceConfiguration, graphics: Graphics, density: f32) -> Targets {
    let size = inner(config, graphics, density).as_uvec2();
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

    /// 눈을 조금 돌려도 화면 안의 촛불은 밝기가 튀지 않는다.
    #[test]
    fn candles_fade_as_the_view_turns() {
        let lamps: Vec<Lamp> = (0..40).map(|n| Lamp { at: Vec3::new((n % 20) as f32 * 7.0 - 60.0, 2.0, if n < 20 { -6.0 } else { 6.0 }), radius: 10.0, color: Vec3::ONE, seed: n as f32 }).collect();
        let see = |turn: f32| {
            let pose = Pose::new(Vec3::new(0.0, 5.0, 0.0), Vec3::new(turn.cos(), 0.0, turn.sin()));
            let lens = view_proj(pose, Vec2::new(640.0, 720.0));
            let list = nearest::<LAMPS>(&lamps, pose.eye + Vec3::X * 0.1, lens);
            let inside = |l: &Lamp| planes(lens).iter().all(|p| p.dot(l.at.extend(1.0)) > 0.0);
            lamps.iter().map(|l| inside(l).then(|| list.iter().find(|s| s[1].w == l.seed && s[0].w > 0.0).map_or(0.0, |s| s[1].x))).collect::<Vec<_>>()
        };
        let mut old = see(0.0);
        for n in 1..=1500 {
            let now = see(n as f32 * std::f32::consts::TAU / 1500.0);
            for (a, b) in old.iter().zip(&now) {
                if let (Some(a), Some(b)) = (a, b) {
                    assert!((a - b).abs() < 0.12, "{n}: {a} {b}");
                }
            }
            old = now;
        }
    }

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
        let hulls = vec![((Vec3::splat(-0.5), Vec3::splat(0.5)), true); Shape::Ball as usize + Shape::Box as usize + 1];
        let draws = gather(&mut seen, (&all, &hulls), visible((&all, &around), 0..all.len(), lens, |_, _, _| true));
        let drawn = |shape: Shape, range| Draw { shape: shape as u32, closed: true, range };
        assert_eq!(draws, [drawn(Shape::Box, 0..2), drawn(Shape::Ball, 2..3), drawn(Shape::Box, 3..4)]);
        assert_eq!(seen.iter().map(|i| i.model.w_axis.x).collect::<Vec<_>>(), [0.0, 1.0, -1.0, 0.0]);
    }
    /// 성의 껍데기는 안쪽에서만 보이고, 사람 둘레를 비우거나 그림자를 드리우지 않는다.
    #[test]
    fn the_shell_is_seen_only_from_inside() {
        let hulls = vec![((Vec3::splat(-0.5), Vec3::splat(0.5)), false); Shape::WellPaving as usize + 1];
        for shape in (0..=Shape::HallSpandrel as u32).filter(|s| SHELL.contains(s)) {
            let i = Instance { model: Mat4::from_translation(Vec3::Y * 10.0), color: Vec4::ONE, material: STONE, bones: 0, form: 0, shape };
            assert!(gather(&mut vec![], (&[i], &hulls), vec![0])[0].closed && !casts(&i));
            let roof = ROOF.contains(&shape);
            assert_eq!([Vec3::new(0.0, 2.0, 5.0), Vec3::new(0.0, 2.0, -5.0), Vec3::new(0.0, 20.0, 5.0)].map(|eye| faces(&i, eye)), [true, roof, !roof], "{shape}");
            assert!(!near(&i, ((Vec3::splat(-0.5), Vec3::splat(0.5)), false), Vec3::Y.extend(20.0), &gaps(Vec3::Y * 10.0, [Vec4::ZERO; 2])));
        }
        assert!(faces(&Instance { shape: Shape::Bookcase as u32, ..Instance::zeroed() }, Vec3::NEG_Z));
        let runes = Instance { shape: Shape::Runes as u32, model: Mat4::IDENTITY, ..Instance::zeroed() };
        assert_eq!([Vec3::Z, Vec3::NEG_Z].map(|eye| faces(&runes, eye)), [true, false], "문의 글자는 등 뒤에서 보이지 않는다");
        let rose = Instance { model: Mat4::IDENTITY, shape: Shape::Rose as u32, ..Instance::zeroed() };
        assert_eq!([5.0, 0.5, -5.0].map(|z| faces(&rose, Vec3::Z * z)), [true, false, false]);
    }

    /// 뒷면을 버려도 되는 것은 속이 닫힌 도형뿐이다.
    #[test]
    fn only_closed_shapes_lose_their_backs() {
        let Meshes { vertices, ranges, .. } = shapes::build();
        let hulls: Vec<Hull> = ranges.iter().map(|r| hull(&vertices[r.start as usize..r.end as usize])).collect();
        assert!(hulls[Shape::Box as usize].1);
        let mesh = &vertices[ranges[Shape::Box as usize].start as usize..ranges[Shape::Box as usize].end as usize];
        // 한 면이 빠지거나 안팎이 뒤집히면 닫힌 것이 아니다.
        assert!(!hull(&mesh[3..]).1);
        let inside_out: Vec<Vertex> = mesh.chunks_exact(3).flat_map(|t| [t[0], t[2], t[1]]).collect();
        assert!(!hull(&inside_out).1);
    }

    /// 셰이더의 `opened`가 비울 수 있는 점은 모두 가까운 것으로 가린다. 놓치면 벽이 사람을 가린다.
    #[test]
    fn whatever_may_open_is_near() {
        let eye = Vec3::new(3.0, 6.0, -2.0);
        let unit = (Vec3::splat(-0.5), Vec3::splat(0.5));
        let mut hits = 0;
        for n in 0..20000u32 {
            let r = |k: u32| (((n * 31 + k).wrapping_mul(2654435761) >> 8) % 10000) as f32 / 10000.0;
            let hero = (eye + Vec3::new(r(1) - 0.5, r(2) - 0.8, r(3) - 0.5) * 24.0).extend(1.0 + r(4));
            let model = Mat4::from_translation(eye + Vec3::new(r(5) - 0.5, r(6) - 0.5, r(7) - 0.5) * 50.0)
                * Mat4::from_rotation_y(r(8) * 6.0) * Mat4::from_rotation_x(r(9)) * Mat4::from_scale(Vec3::new(r(10) * 30.0, 0.2 + r(11) * 4.0, 0.2 + r(12) * 2.0));
            let form = [0, WHOLE][n as usize % 2];
            let i = Instance { model, color: Vec4::ONE, material: PLAIN, bones: 0, form, shape: 0 };
            let at = model.transform_point3(Vec3::new(r(13), r(14), r(15)) - 0.5);
            let (to, way) = (hero.truncate() - eye, at - eye);
            let (far, wide) = (to.length(), 1.0 + (hero.w - 1.0) * 1.6);
            let deep = way.dot(to) / far;
            let by_eye = way.length() < if form == WHOLE { 6.5 } else { 5.0 };
            let by_hero = form != WHOLE && deep > 0.0 && deep < far - 0.6 && (way * (far / deep.max(0.01))).distance(to) < 2.4 * wide;
            if by_eye || by_hero {
                hits += 1;
                let ball = reach(Vec3::ZERO.extend(0.75f32.sqrt()), &i);
                assert!(touches(unit, &i, ball, &gaps(eye, [hero, Vec4::ZERO])), "{n}");
            }
        }
        assert!(hits > 500, "{hits}");
    }

    /// 사진으로 뜬 것도 셰이더와 번호가 같고, 비워지는 자리가 다른 소품과 같다. 잎은 어디서나 먼저 오려 낸 뒤 칠한다.
    #[test]
    fn scans_open_like_any_prop() {
        let shader = include_str!("shader.wgsl");
        for (name, form) in [("SCAN", SCAN), ("LEAF", LEAF), ("SOIL", EARTH), ("DRY", DRY), ("NET", NET), ("VALE", VALE), ("KEPT", KEPT), ("POUR", POUR)] {
            assert!(shader.contains(&format!("const {name} = {form}u;")), "{name}");
        }
        let hull = ((Vec3::splat(-0.5), Vec3::splat(0.5)), true);
        let gaps = gaps(Vec3::ZERO, [Vec3::new(0.0, 0.0, -12.0).extend(1.0), Vec4::ZERO]);
        let mut hits = 0;
        for n in 0..60 {
            let see = |form| {
                let i = Instance { model: Mat4::from_translation(Vec3::new(n as f32 * 0.2, 0.0, -8.0)), color: Vec4::ONE, material: PLAIN, bones: 0, form, shape: Shape::Box as u32 };
                assert!(casts(&i) && leafy(&i) == matches!(form, LEAF | NET));
                near(&i, hull, reach(Vec3::ZERO.extend(0.87), &i), &gaps)
            };
            hits += u32::from(see(0));
            assert!([SCAN, EARTH, DRY, NET, VALE].iter().all(|&form| see(form) == see(0)) && (see(LEAF) || !see(0)), "{n}");
        }
        assert!((5..55).contains(&hits), "{hits}");
    }

    /// 촘촘한 화면에서도 3D는 한 점에 1.5픽셀까지만 그리고, 설정에서 낮춘 만큼은 그대로 더 낮아진다.
    #[test]
    fn dense_screens_do_not_draw_every_pixel() {
        let config = |width, height| SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: TextureFormat::Rgba8UnormSrgb,
            color_space: Default::default(),
            width,
            height,
            present_mode: PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: Default::default(),
            view_formats: vec![],
        };
        let at = |detail, density| inner(&config(3456, 2234), Graphics { detail, ..Graphics::default() }, density);
        assert_eq!(at(2, 1.0), Vec2::new(3456.0, 2234.0));
        assert_eq!(at(2, 2.0), Vec2::new(2592.0, 1675.0));
        assert_eq!(at(0, 2.0), Vec2::new(1296.0, 837.0));
    }
}
