struct Scene {
    view_proj: mat4x4f,
    sun_view_proj: mat4x4f,
    // w는 시각(초).
    eye: vec4f,
    // w가 1이면 시작 화면의 밤이고, 0과 그 아래는 방 바깥의 날씨다. `air`가 읽는다.
    sun: vec4f,
    // 이 화면의 왼쪽 위와 크기(픽셀).
    rect: vec4f,
    // 가려지면 안 되는 사람. w가 0이면 없고, 1보다 크면 벽이 가린 만큼 넓게 비운다.
    heroes: array<vec4f, 3>,
    // 방의 빛깔. render.rs의 `Scene`과 같다. w는 차례로 홍예가 시작하는 높이, 하늘이 막힌 정도, 창의 종류, 안개의 짙기다.
    low: vec4f,
    high: vec4f,
    key: vec4f,
    mist: vec4f,
    // 어둠에 잠기는 높이, 바닥의 물기, 촛불의 수, 촛불이 흔들리는 폭.
    misc: vec4f,
    panes: array<vec4f, 2>,
    lamps: array<vec4f, 28>,
    // 안개가 시작하는 거리, 창이 난 벽의 처음과 끝, 트인 곳에서 먼 것이 하늘빛에 다 잠기는 거리.
    haze: vec4f,
    // `skied()`인 층의 날씨. weather.rs의 `Weather::air`와 같다. 지평선과 구름이 덮은 정도, 천정과 별, 구름의 그늘과 바람,
    // 구름의 볕과 비, 해 둘레의 빛과 번개의 밝기, 해나 달의 얼굴과 종류, 사람의 윤곽에 두르는 빛이다.
    air: array<vec4f, 7>,
}
@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var shadow_map: texture_depth_2d;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;
@group(0) @binding(3) var pictures: texture_2d_array<f32>;
@group(0) @binding(4) var picture_sampler: sampler;
@group(0) @binding(5) var<storage, read> bones: array<mat4x4f>;

// `Instance.material` 값. render.rs와 같아야 한다.
const PLAIN = 0u;
const TERRAIN = 1u;
const SKY = 2u;
const GLOW = 3u;
const GRASS = 4u;
const CRYSTAL = 5u;
const WOOD = 6u;
const STONE = 7u;
const CLIFF = 8u;
const BRICK = 9u;
const BUBBLE = 10u;
const HERO = 11u;
const FLAME = 12u;
const ENERGY = 13u;
const SPIRIT = 14u;
const AURA = 15u;
const RIBBON = 16u;
const PILLAR = 17u;
const RUNE = 18u;
// GLOW의 form. 지도가 단색 판으로 놓은 물과 유리창에 결을 준다.
const RUNNING = 1u;
const GLAZED = 2u;
const BURNING = 3u;
// 방울만 지나는 유리벽.
const PANE = 12u;
// 납틀에 끼운 헌 유리.
const LEADED = 13u;
// PLAIN의 form. 단풍이 든 나무.
const BLOSSOM = 3u;
const CLEAR = 4u;
const EYES = 5u;
// BRICK의 form. render.rs와 같아야 한다.
const FAR = 1u;
// PLAIN의 form. 어느 벽 앞에서나 읽히게 제 빛을 조금 내는 동전과 값표.
const LUCENT = 6u;
// 사람 곁에 서도 비우지 않는 가게의 값표.
const PRICED = 7u;
// CRYSTAL의 form. 대시로 깨는 얼음.
const FROZEN = 1u;
// 골렘의 수정. 뒤가 비치고 빛 띠가 조각에 붙어 다닌다.
const FACET = 2u;
// 깨지지 않는 얼음. 깨라는 표시가 없다.
const SOLID = 3u;
// 눈에 가까워지면 빛나는 속까지 통째로 비우는 저장 등불.
const WHOLE = 8u;
// 저장 등불의 깃발. 등불과 함께 비우고, 기둥에서 먼 끝이 나부낀다.
const CLOTH = 12u;
// 발밑의 둥근 그늘. 가장자리로 갈수록 옅다.
const SOFT = 9u;
// 골렘의 돌. 구운 텍스처에 없는 잔결을 얹는다.
const HEWN = 13u;
// GLOW의 form. 눈을 둘러싼 빗줄기.
const POUR = 5u;
// 사진으로 뜬 모형, 알파로 오린 잎, 땅. render.rs의 `SCAN`, `LEAF`, `EARTH`다.
const SCAN = 14u;
const LEAF = 15u;
const SOIL = 16u;
// `SCAN`과 같지만 비에 젖지 않는 인물.
const DRY = 17u;
// 알파로 오린 그물. 잎과 달리 흔들리지도 비쳐 빛나지도 않는다.
const NET = 18u;
// `SCAN`과 같지만 멀리서 내려다보는 땅. 그림에 없는 잔결을 겹친다.
const VALE = 26u;
// 그을린 놋쇠로 부은 몸.
const CAST = 19u;
// `SCAN`과 같지만 눈앞에서도 비우지 않는 둥근 방의 벽과 디딤돌.
const KEPT = 20u;
const PLATE = 4u;
// GLOW의 form. 스스로 빛나는 인물의 몸과 살갗.
const BODY = 10u;
const FACE = 11u;
const SPRITE = 19u;
const FIN = 20u;
const HALL = 21u;
const TRAIL = 22u;
const BLAZE = 23u;
const VOLUME = 24u;
const STREAM = 25u;

// 원소 번호. forms.rs의 `code`와 같아야 한다. 0은 원소가 없다.
const EARTH = 1u;
const WIND = 2u;
const FIRE = 3u;
const WATER = 4u;
// 원소 대신 `tint`의 색을 쓴다.
const TINT = 5u;
// 부피와 활만 쓰는 일곱 빛깔.
const RAINBOW = 6u;

var<private> tint: vec3f;

// 텍스처 번호. shapes.rs의 순서와 같아야 한다.
const GRASS_PICTURE = 1u;
const CLIFF_PICTURE = 2u;
const STONE_PICTURE = 3u;
const WOOD_PICTURE = 4u;
const BRICK_PICTURE = 5u;
const PAINT_PICTURE = 6u;
// 텍스처 묶음의 맨 뒤에 풀, 절벽, 돌, 나무, 벽돌의 굴곡이 차례로 붙는다. render.rs와 같아야 한다.
const RELIEFS = 6u;
// 그 앞의 불과 먼지 장면을 담은 장의 수. shapes.rs와 같아야 한다.
const FILMS = 9u;
// 필름에서 먼지의 짙기, 먼지가 받는 빛, 튀는 물이 시작하는 장면. 열여섯 장씩이다. assets/dust.py와 같아야 한다.
const DUST = 96u;
const DUST_LIT = 112u;
const SPLASH = 128u;

struct Vertex {
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(8) color: vec3f,
    @location(9) uv: vec2f,
    @location(10) layer: u32,
    @location(11) joints: vec4u,
    @location(12) weights: vec4f,
}

struct Instance {
    @location(2) m0: vec4f,
    @location(3) m1: vec4f,
    @location(4) m2: vec4f,
    @location(5) m3: vec4f,
    @location(6) color: vec4f,
    @location(7) material: u32,
    // 첫 뼈의 자리 + 1. 0이면 뼈가 없다.
    @location(13) bones: u32,
    @location(14) form: u32,
}

struct Varying {
    // 깊이만 먼저 깔고 같은 자리에 색을 칠하므로, 파이프라인이 달라도 값이 같아야 한다.
    @invariant @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec4f,
    // 윗면에서 내려온 거리.
    @location(3) depth: f32,
    @location(4) @interpolate(flat) material: u32,
    @location(5) uv: vec2f,
    @location(6) @interpolate(flat) layer: u32,
    // 물체에 붙은 좌표(미터)와 방향. 움직여도 붓질이 미끄러지지 않는다.
    @location(7) local: vec3f,
    @location(8) side: vec3f,
    @location(9) @interpolate(flat) form: u32,
    // 뼈가 없는 것. 사람을 가리면 뚫어 보인다.
    @location(10) @interpolate(flat) still: u32,
    // 상자의 절반 크기(미터). 상자와 그늘과 물이 아니면 0이다.
    @location(11) @interpolate(flat) half: vec3f,
    // 상자의 가로축과 세로축이 세계에서 향하는 쪽.
    @location(12) @interpolate(flat) across: vec3f,
    @location(13) @interpolate(flat) rise: vec3f,
}

// 정점을 뼈에 맞춰 옮긴다. w가 0이면 방향만 돌린다.
fn bend(vertex: Vertex, in: Instance, v: vec4f) -> vec4f {
    if (in.bones == 0u) {
        return v;
    }
    var sum = vec4f(0.0);
    for (var i = 0; i < 4; i++) {
        sum += vertex.weights[i] * (bones[in.bones - 1u + vertex.joints[i]] * v);
    }
    return sum;
}

// 정점이 모두 귀퉁이에 있는 상자인지.
fn cubic(p: vec3f) -> bool {
    return all(abs(abs(p) - 0.5) < vec3f(0.0001));
}

fn place(vertex: Vertex, in: Instance) -> vec3f {
    var bent = bend(vertex, in, vec4f(vertex.position, 1.0)).xyz;
    if (in.material == FLAME) {
        // 꽃잎을 끝이 뾰족한 불꽃으로 오므린다.
        let up = clamp(bent.y + 0.5, 0.0, 1.0);
        bent.x *= 1.25 - 1.22 * pow(up, 1.7);
        // 끝은 뒤로 눕는다.
        bent.z += 0.22 * up * up;
    }
    var world = (mat4x4f(in.m0, in.m1, in.m2, in.m3) * vec4f(bent, 1.0)).xyz;
    if (in.material == GRASS && !cubic(vertex.position)) {
        // 울타리 속의 상자는 흔들리지 않는다. 뿌리는 그대로 두고 끝만 흔든다. 바람이 길을 따라 물결친다.
        let gust = sin(scene.eye.w * 2.2 + world.x * 0.35 + world.z * 0.45) + 0.4 * sin(scene.eye.w * 5.1 + world.x * 2.0);
        world += vec3f(0.10, 0.0, 0.06) * gust * (vertex.position.y + 0.5);
    }
    if (in.material == PLAIN && in.form == CLOTH) {
        world += normalize(in.m2.xyz) * sin(vertex.position.x * 5.0 - scene.eye.w * 5.0) * 0.10 * vertex.position.x;
    }
    if (in.material == PLAIN && in.form == LEAF) {
        // 가지는 원점에서 멀수록 크게 휘고, 잎은 저마다 잘게 떤다. render.rs의 `touches`가 0.3m까지 받아 준다.
        let wind = select(1.0, scene.air[2].w, skied());
        let time = scene.eye.w * sqrt(wind);
        let gust = sin(time * 1.5 + world.x * 0.35 + world.z * 0.45) + 0.4 * sin(time * 3.7 + world.x * 1.1);
        let loose = clamp(abs(world.y - in.m3.y) * 0.15, 0.0, 1.0) * wind;
        world += (vec3f(0.10, 0.0, 0.06) * gust + vec3f(0.012, 0.018, 0.012) * sin(time * 6.0 + dot(world, vec3f(3.1, 2.3, 2.7)))) * loose;
    }
    let tip = clamp(vertex.position.y + 0.5, 0.0, 1.0);
    if (in.material == FLAME) {
        // 뿌리는 그대로 두고 끝으로 갈수록 크게 일렁인다.
        let beat = scene.eye.w * 11.0 + f32(in.form >> 8u & 255u);
        world += vec3f(sin(beat), 0.6 * sin(beat * 1.7), cos(beat * 1.3)) * 0.07 * tip * tip;
    } else if (in.material == FIN) {
        let beat = scene.eye.w * 3.4 - vertex.position.y * 4.0 + f32(in.form >> 8u & 255u);
        // 바람의 목도리는 더 크게 나부낀다.
        let reach = select(0.07, 0.20, (in.form & 15u) == WIND);
        world += normalize(in.m2.xyz) * sin(beat) * reach * tip;
    } else if (in.material == AURA) {
        // 몸을 부풀리고, 위로 핥아 올라가는 혀를 만든다.
        let out = normalize((mat4x4f(in.m0, in.m1, in.m2, in.m3) * bend(vertex, in, vec4f(vertex.normal, 0.0))).xyz);
        let part = f32(in.form >> 16u) / 65535.0;
        let lick = noise(vertex.position * 5.0 - vec3f(0.0, part * 16.0, 0.0));
        let push = f32(in.form >> 8u & 255u) / 255.0 * 0.4;
        world += out * push * (0.45 + lick) + vec3f(0.0, push * lick * lick * 1.6, 0.0);
    }
    return world;
}

@vertex
fn vs_shadow(vertex: Vertex, in: Instance) -> @builtin(position) vec4f {
    if (in.material == SKY || in.material == GLOW || in.material == FLAME || in.material == ENERGY) {
        // 하늘과 빛나는 것은 그림자가 없다. 화면 밖으로 버린다.
        return vec4f(0.0, 0.0, -1.0, 1.0);
    }
    return scene.sun_view_proj * vec4f(place(vertex, in), 1.0);
}

struct Cut {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) layer: u32,
}

@vertex
fn vs_leaf(vertex: Vertex, in: Instance) -> Cut {
    return Cut(scene.sun_view_proj * vec4f(place(vertex, in), 1.0), vertex.uv, vertex.layer);
}

@fragment
fn fs_leaf(in: Cut) {
    if (cover(in.uv, in.layer, dpdx(in.uv), dpdy(in.uv)) < 0.5) {
        discard;
    }
}

// 잎이 화소를 덮는 정도. 줄인 그림에서는 알파가 옅어져 먼 나무가 앙상해지므로 그만큼 부풀린다.
fn cover(uv: vec2f, layer: u32, dx: vec2f, dy: vec2f) -> f32 {
    let mip = log2(1024.0 * max(max(length(dx), length(dy)), 1e-7));
    let alpha = textureSampleGrad(pictures, picture_sampler, uv, layer, dx, dy).a * (1.0 + 0.25 * max(mip, 0.0));
    return clamp((alpha - 0.333) / clamp(exp2(mip) * 0.5, 0.05, 0.5) + 0.5, 0.0, 1.0);
}

@vertex
fn vs(vertex: Vertex, in: Instance) -> Varying {
    let model = mat4x4f(in.m0, in.m1, in.m2, in.m3);
    var world = place(vertex, in);
    if (in.material == SPRITE) {
        let lens = transpose(scene.view_proj);
        // 튀는 물과 불(13, 14)은 바닥에 서 있어야 해서 돌리지 않는다.
        let roll = select(f32(in.form >> 8u & 255u) / 256.0 * TAU, 0.0, (in.form >> 4u & 15u) >= 12u);
        let p = vertex.position.xy * vec2f(length(in.m0.xyz), length(in.m1.xyz));
        world = in.m3.xyz + normalize(lens[0].xyz) * (p.x * cos(roll) - p.y * sin(roll))
            + normalize(lens[1].xyz) * (p.x * sin(roll) + p.y * cos(roll));
    }
    if (in.material == GLOW && in.form == POUR) {
        world = scene.eye.xyz + vertex.position * 2.0 * in.color.r;
    }
    var flat = vec3f(0.0);
    if (in.material == BLAZE) {
        // 카메라를 보는 판. m0은 불이 오르는 쪽, m1.y는 판의 크기, m2는 시계가 보는 쪽이거나 바늘의 반 길이다.
        let view = normalize(scene.eye.xyz - in.m3.xyz);
        let q = vertex.position.xy + vec2f(0.0, 0.2);
        if ((in.form >> 4u & 15u) == 1u) {
            let long = length(in.m2.xyz);
            let way = in.m2.xyz / long;
            // 바늘이 눈앞을 지나며 판이 뒤집히지 않게, 그때는 하늘 쪽으로 세운다.
            let side = cross(way, view);
            let up = normalize(side * side.y + (in.m0.xyz - way * dot(in.m0.xyz, way)) * 0.15);
            flat = vec3f(q.x * 2.0 * (long + 0.3), q.y * 2.2, long);
            world = in.m3.xyz + way * flat.x + up * flat.y;
        } else {
            let lens = transpose(scene.view_proj);
            let right = normalize(lens[0].xyz);
            let up = normalize(lens[1].xyz);
            let rise = normalize(vec2f(dot(in.m0.xyz, right), dot(in.m0.xyz, up)));
            // 시계는 납작해서 옆에서 보면 불도 좁아진다.
            let s = length(in.m0.xyz);
            let c = dot(in.m2.xyz, view) / s;
            flat = vec3f(q * vec2f(1.0, 1.1) * in.m1.y / s, sqrt(mix(0.2, 0.85, c * c)));
            world = in.m3.xyz + (right * (flat.x * rise.y + flat.y * rise.x) + up * (flat.y * rise.y - flat.x * rise.x)) * s;
            // 뒤의 불은 모자를 가리지 않게 물리고, 앞의 불은 테두리 앞으로 넘긴다.
            world += view * s * select(-0.4, 0.62, (in.form >> 4u & 15u) == 2u);
        }
    }
    var around = vec3f(0.0, 1.0, 0.0);
    if (in.material == STREAM) {
        // 관을 이차 베지에를 따라 휜다. m0~m2가 m3에서 잰 세 점이다.
        let t = vertex.position.y + 0.5;
        let way = normalize(mix(in.m1.xyz - in.m0.xyz, in.m2.xyz - in.m1.xyz, t));
        let right = normalize(cross(way, vec3f(0.0, 1.0, 0.0)));
        around = right * vertex.position.x + cross(right, way) * vertex.position.z;
        world = in.m3.xyz + mix(mix(in.m0.xyz, in.m1.xyz, t), mix(in.m1.xyz, in.m2.xyz, t), t) + around * in.color.b;
    }
    // 축마다 크기가 달라도 법선이 면에 수직이 되게 한다.
    let scale = vec3f(dot(in.m0, in.m0), dot(in.m1, in.m1), dot(in.m2, in.m2));
    var out: Varying;
    out.clip = scene.view_proj * vec4f(world, 1.0);
    out.world = world;
    out.normal = normalize((model * vec4f(bend(vertex, in, vec4f(vertex.normal, 0.0)).xyz / scale, 0.0)).xyz);
    if (in.material == PLAIN && in.form == CLOTH) {
        // 물결의 기울기만큼 눕혀야 주름이 빛을 받는다.
        out.normal = normalize(out.normal - normalize(in.m0.xyz) * cos(vertex.position.x * 5.0 - scene.eye.w * 5.0) * 0.5 * vertex.position.x * sign(dot(out.normal, in.m2.xyz)));
    }
    out.color = vec4f(in.color.rgb * vertex.color, in.color.a);
    if (in.material == PLAIN && in.form == SOIL) {
        // 정점의 빨강은 색이 아니라 진흙 길의 짙기다.
        out.color = vec4f(in.color.rgb, vertex.color.r);
    }
    out.depth = (0.5 - vertex.position.y) * sqrt(scale.y);
    out.material = in.material;
    // 땅은 UV를 쓰지 않으므로 그 자리에 정점의 초록, 맨바위가 드러난 정도를 싣는다. 색의 알파가 2면 바위도 흙도 아닌 고인 물이다.
    out.uv = select(vertex.uv, vec2f(vertex.color.g * (2.0 - in.color.a), in.color.a - 1.0), in.material == PLAIN && in.form == SOIL);
    out.layer = vertex.layer;
    out.local = vertex.position * sqrt(scale);
    out.side = vertex.normal / sqrt(scale);
    out.half = sqrt(scale) * select(0.0, 0.5, cubic(vertex.position) || in.material == PLAIN && in.form == SOFT || in.material == GLOW && in.form == RUNNING);
    out.across = in.m0.xyz / sqrt(scale.x);
    out.rise = in.m1.xyz / sqrt(scale.y);
    out.form = in.form;
    out.still = u32(in.bones == 0u);
    if (in.material == GRASS) {
        // 각진 덩어리를 둥근 잎 뭉치로 비춘다.
        out.normal = normalize(mix(out.normal, normalize((model * vec4f(vertex.position / scale, 0.0)).xyz + vec3f(0.0, 0.0001, 0.0)), 0.7));
    }
    if (in.material >= HERO) {
        // 옷과 빛의 무늬는 크기와 상관없이 도형 안의 자리로 그린다.
        out.local = vertex.position;
        out.side = vertex.normal;
        if (in.material == RUNE) {
            out.side = sqrt(scale);
        }
        if (in.material == VOLUME) {
            // 상자 안에서 본 눈의 자리. 앞면으로만 들어가고, 감아 도는 줄기만 뒷면도 쓴다.
            let gap = scene.eye.xyz - in.m3.xyz;
            let eye = vec3f(dot(gap, in.m0.xyz), dot(gap, in.m1.xyz), dot(gap, in.m2.xyz)) / scale;
            out.normal = eye;
            out.side = sqrt(scale);
            out.depth = dot(eye - vertex.normal * 0.5, vertex.normal);
            if (out.depth <= 0.0 && (in.form >> 4u & 15u) != 4u) {
                out.clip = vec4f(0.0, 0.0, -1.0, 1.0);
            }
        }
        // 상자의 한 면만 쓴다.
        if (((in.material == SPRITE || in.material == HALL || in.material == BLAZE) && vertex.normal.z < 0.5) || (in.material == RUNE && vertex.normal.y < 0.5)) {
            out.clip = vec4f(0.0, 0.0, -1.0, 1.0);
        }
        if (in.material == HALL) {
            // 문의 면에서 잰 눈의 자리(m)
            let gap = scene.eye.xyz - in.m3.xyz;
            out.local = vertex.position * sqrt(scale);
            out.normal = vec3f(dot(gap, in.m0.xyz), dot(gap, in.m1.xyz), dot(gap, in.m2.xyz)) / sqrt(scale);
        }
        if (in.material == BLAZE) {
            out.local = flat;
        }
        if (in.material == STREAM) {
            out.normal = around;
        }
    }
    return out;
}

const TAU = 6.2831853;

fn random(p: vec3f) -> f32 {
    let q = fract(p * vec3f(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yzx + 33.33);
    return fract((r.x + r.y) * r.z);
}

// 0~1의 부드러운 잡음.
fn noise(p: vec3f) -> f32 {
    let cell = floor(p) + 200.0;
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2f(0.0, 1.0);
    let low = mix(mix(random(cell), random(cell + e.yxx), u.x), mix(random(cell + e.xyx), random(cell + e.yyx), u.x), u.y);
    let high = mix(mix(random(cell + e.xxy), random(cell + e.yxy), u.x), mix(random(cell + e.xyy), random(cell + e.yyy), u.x), u.y);
    return mix(low, high, u.z);
}

fn srgb(r: f32, g: f32, b: f32) -> vec3f {
    return pow(vec3f(r, g, b) / 255.0, vec3f(2.2));
}

// 원소마다 어두운 곳(0)에서 가장 밝은 곳(1)까지의 색.
fn ramp(element: u32, at: f32) -> vec3f {
    var c = array(srgb(150.0, 90.0, 40.0), srgb(255.0, 190.0, 80.0), srgb(255.0, 228.0, 150.0), srgb(255.0, 252.0, 235.0));
    switch (element) {
        case EARTH: { c = array(srgb(38.0, 52.0, 14.0), srgb(62.0, 134.0, 36.0), srgb(222.0, 172.0, 50.0), srgb(255.0, 252.0, 206.0)); }
        case WIND: { c = array(srgb(20.0, 116.0, 112.0), srgb(76.0, 206.0, 176.0), srgb(176.0, 250.0, 224.0), srgb(250.0, 255.0, 250.0)); }
        case FIRE: { c = array(srgb(92.0, 12.0, 22.0), srgb(226.0, 40.0, 20.0), srgb(255.0, 122.0, 26.0), srgb(255.0, 236.0, 150.0)); }
        case WATER: { c = array(srgb(14.0, 44.0, 136.0), srgb(24.0, 116.0, 226.0), srgb(84.0, 208.0, 255.0), srgb(228.0, 250.0, 255.0)); }
        case TINT: { c = array(tint * 0.22, tint * 0.75, mix(tint, vec3f(1.0), 0.35), mix(tint, vec3f(1.0), 0.85)); }
        default: {}
    }
    let s = clamp(at, 0.0, 1.0) * 3.0;
    return mix(mix(mix(c[0], c[1], min(s, 1.0)), c[2], clamp(s - 1.0, 0.0, 1.0)), c[3], clamp(s - 2.0, 0.0, 1.0));
}

// 스킬과 연출의 빛. 검게 탄 바탕에서 짙은 제 빛깔로 달아오르고, 가장 뜨거운 데만 옅어진다.
fn dire(element: u32, at: f32) -> vec3f {
    // 원소가 없는 금빛은 길잡이로도 쓰여 덜 어둡다.
    var c = array(srgb(60.0, 34.0, 12.0), srgb(192.0, 120.0, 40.0), srgb(252.0, 198.0, 96.0), srgb(255.0, 244.0, 214.0));
    switch (element) {
        case EARTH: { c = array(srgb(26.0, 15.0, 7.0), srgb(128.0, 66.0, 20.0), srgb(226.0, 140.0, 46.0), srgb(255.0, 224.0, 168.0)); }
        case WIND: { c = array(srgb(10.0, 28.0, 30.0), srgb(36.0, 100.0, 98.0), srgb(118.0, 204.0, 186.0), srgb(226.0, 248.0, 240.0)); }
        case FIRE: { c = array(srgb(34.0, 6.0, 5.0), srgb(176.0, 32.0, 10.0), srgb(255.0, 108.0, 26.0), srgb(255.0, 224.0, 150.0)); }
        case WATER: { c = array(srgb(7.0, 18.0, 38.0), srgb(22.0, 74.0, 126.0), srgb(82.0, 164.0, 212.0), srgb(222.0, 242.0, 250.0)); }
        case TINT: { c = array(tint * tint * 0.12, tint * tint * 0.70, tint, mix(tint, vec3f(1.0), 0.60)); }
        default: {}
    }
    let s = clamp(at, 0.0, 1.0) * 3.0;
    return mix(mix(mix(c[0], c[1], min(s, 1.0)), c[2], clamp(s - 1.0, 0.0, 1.0)), c[3], clamp(s - 2.0, 0.0, 1.0));
}

// 머리카락과 천을 원소의 색으로 물들인다. 살과 눈, 흰 발톱은 그대로 둔다.
fn dressed(color: vec3f, element: u32, at: vec3f, normal: vec3f, face: f32, bright: f32) -> vec3f {
    if (element == 0u) {
        return color;
    }
    let c = sqrt(color);
    let high = max(c.r, max(c.g, c.b));
    let low = min(c.r, min(c.g, c.b));
    let span = max(high - low, 0.001);
    var hue = (c.r - c.g) / span + 4.0;
    if (high == c.r) {
        hue = ((c.g - c.b) / span + 6.0) % 6.0;
    } else if (high == c.g) {
        hue = (c.b - c.r) / span + 2.0;
    }
    let vivid = span / max(high, 0.001);
    let cool = smoothstep(1.55, 1.9, hue) * smoothstep(5.5, 5.1, hue) * smoothstep(0.06, 0.16, vivid);
    // 검은 두건은 색이 거의 없다.
    let dark = smoothstep(0.42, 0.26, high);
    let worn = max(cool, dark) * (1.0 - face);
    let light = dot(c, vec3f(0.30, 0.59, 0.11));
    var cloth = ramp(element, light * bright + vivid * 0.12);
    let grain = noise(at * 7.0);
    switch (element) {
        case EARTH: {
            // 짙은 바위에 금빛 금이 간다. 빛의 초록은 풀에 묻혀서 옷에는 쓰지 않는다.
            let seam = abs(noise(at * 6.0) - noise(at * 6.0 + 7.0));
            cloth = mix(srgb(44.0, 26.0, 22.0), srgb(128.0, 80.0, 52.0), light * bright);
            cloth = mix(cloth, srgb(255.0, 176.0, 40.0) * 1.5, smoothstep(0.055, 0.015, seam));
        }
        case WIND: {
            let band = 0.5 + 0.5 * sin((at.y * 2.0 + at.x) * 5.0 - scene.eye.w * 4.0 + grain * 3.0);
            cloth = mix(cloth, vec3f(0.92, 1.0, 0.97), pow(band, 4.0) * 0.5);
        }
        case WATER: {
            let web = abs(noise(at * 6.0 + vec3f(0.0, scene.eye.w * 0.8, 0.0)) - noise(at * 6.0 - vec3f(scene.eye.w * 0.7, 0.0, 3.0)));
            cloth += vec3f(0.25, 0.6, 0.8) * smoothstep(0.09, 0.0, web) * 0.55;
        }
        default: {}
    }
    return mix(color, cloth, worn * 0.92);
}

// 달의 방향. title.rs와 같아야 한다.
const MOON = vec3f(0.385, 0.315, -0.867);
const NIGHT_HORIZON = vec3f(0.014, 0.076, 0.150);
const NIGHT_ZENITH = vec3f(0.002, 0.006, 0.020);
const MIST = vec3f(0.022, 0.056, 0.096);
// 구름 바다의 높이(m).
const SEA = -25.0;

// `random`의 소수 계산은 넓은 하늘에서 칸의 경계가 어긋나 보여, 구름은 정수로 섞는다.
fn grid(cell: vec3i) -> f32 {
    var h = bitcast<u32>(cell.x) * 1597334677u ^ bitcast<u32>(cell.y) * 3812015801u ^ bitcast<u32>(cell.z) * 2798796415u;
    h = (h ^ (h >> 15u)) * 2246822519u;
    h = (h ^ (h >> 13u)) * 3266489917u;
    return f32((h ^ (h >> 16u)) >> 8u) / 16777216.0;
}

fn haze(p: vec3f) -> f32 {
    let c = vec3i(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2i(0, 1);
    let low = mix(mix(grid(c), grid(c + e.yxx), u.x), mix(grid(c + e.xyx), grid(c + e.yyx), u.x), u.y);
    let high = mix(mix(grid(c + e.xxy), grid(c + e.yxy), u.x), mix(grid(c + e.xyy), grid(c + e.yyy), u.x), u.y);
    return mix(low, high, u.z);
}

fn cloudy(p: vec3f) -> f32 {
    return haze(p) * 0.50 + haze(p * 2.07 + 11.0) * 0.27 + haze(p * 4.31 + 23.0) * 0.15 + haze(p * 9.10 + 37.0) * 0.08;
}

// 이번 번개. title.rs의 `storm`이 `bones`에 담아 보낸 것이며, `Mat4` 하나에 넷씩 들어 있다.
fn storm(i: u32) -> vec4f {
    return bones[i / 4u][i % 4u];
}

// 번개가 하늘과 성을 비추는 밝기.
fn flash() -> f32 {
    return bones[0][0].x;
}

// 줄기 하나의 빛. `spot`은 가장 가까운 자리까지의 거리와 그곳의 굵기, 밝기다.
fn channel(spot: vec3f, spread: f32) -> vec2f {
    // 한 픽셀보다 가는 줄기는 넓히는 대신 흐리게 그린다.
    let pixel = 1.04 / scene.rect.w;
    let drawn = max(spot.y, pixel * 0.7);
    let core = clamp((drawn - spot.x) / pixel + 0.5, 0.0, 1.0) * spot.y / drawn;
    return vec2f(core, spot.y / (spot.x + spot.y * 1.6) * smoothstep(spread, 0.0, spot.x)) * spot.z;
}

// 번개가 `dir.xy / -dir.z`인 자리에 내는 빛. x는 흰 심지, y는 둘레의 푸른 빛이다.
fn bolt(at: vec2f) -> vec2f {
    var light = vec2f(0.0);
    var spot = vec3f(1.0, 0.0, 0.0);
    var spread = 0.0;
    let many = u32(storm(0u).w);
    for (var n = 0u; n < many; n++) {
        // 여덟 마디씩 묶어, 빛이 닿지 않는 묶음은 건너뛴다. 반지름이 음수면 새 줄기다.
        let first = 10u + n * 10u;
        let bound = storm(first);
        if (bound.z < 0.0) {
            light += channel(spot, spread);
            spot = vec3f(1.0, 0.0, 0.0);
            spread = bound.w;
        }
        if (distance(at, bound.xy) > abs(bound.z)) {
            continue;
        }
        var a = storm(first + 1u);
        for (var i = 2u; i < 10u; i++) {
            let b = storm(first + i);
            let line = b.xy - a.xy;
            let t = clamp(dot(at - a.xy, line) / max(dot(line, line), 1e-9), 0.0, 1.0);
            let d = distance(at, a.xy + line * t);
            if (d < spot.x) {
                spot = vec3f(d, mix(a.zw, b.zw, t));
            }
            a = b;
        }
    }
    return light + channel(spot, spread);
}

// 별과 달과 구름이 없는 밤공기. 먼 것이 이 색에 잠긴다.
fn dusk(dir: vec3f) -> vec3f {
    let toward = max(dot(dir, normalize(MOON)), 0.0);
    let halo = vec3f(0.10, 0.15, 0.22) * pow(toward, 16.0);
    return mix(NIGHT_HORIZON, NIGHT_ZENITH, pow(smoothstep(0.0, 0.62, dir.y), 0.65)) + halo;
}

// 달빛에 드러난 구름 바다. 먼 켜부터 둥근 뭉치를 겹겹이 얹어 그린다.
fn cloud_sea(dir: vec3f) -> vec3f {
    let around = atan2(dir.x, -dir.z);
    let glint = exp(-pow((around - atan2(MOON.x, -MOON.z)) * 3.2, 2.0));
    let silver = mix(vec3f(0.060, 0.115, 0.185), vec3f(0.230, 0.310, 0.400), glint);
    var color = MIST;
    var far = 1260.0;
    for (var i = 0; i < 13; i++) {
        let n = f32(i);
        // 이 켜에서 본 가로와 높이(m)
        let x = around * far + scene.eye.w * (0.5 + n * 0.10) + n * 137.0;
        let y = dir.y * far + scene.eye.y - SEA;
        // 가장 높은 봉우리도 16m를 넘지 않는다.
        if (y < 16.0) {
            let wisp = cloudy(vec3f(x * 0.11, y * 0.13, n * 3.0 + scene.eye.w * 0.03)) - 0.5;
            let heap = haze(vec3f(x * 0.026, n, scene.eye.w * 0.02)) * 13.0 - 7.0;
            let fog = smoothstep(90.0, 1500.0, far);
            var body = mix(vec3f(0.005, 0.013, 0.030), silver, 0.12);
            color = mix(color, mix(body, MIST, fog), smoothstep(2.0, -3.0, y - heap));
            // 큰 뭉치 앞에 작은 뭉치가 얹힌다. 위가 달빛을 받고 아래로 갈수록 어둡다.
            for (var k = 0; k < 6; k++) {
                let wide = select(5.0, 10.0, k < 3);
                // 일그러뜨린 자리로 칸을 골라야 이웃 칸의 뭉치가 잘리지 않는다.
                let at = vec2f(x + wisp * wide * 0.9, y + wisp * wide * 0.7);
                let cell = i32(floor(at.x / wide)) + k % 3 - 1;
                let luck = grid(vec3i(cell, i, k / 3));
                let size = wide * (0.75 + 0.45 * fract(luck * 61.0));
                let middle = vec2f((f32(cell) + 0.25 + 0.5 * luck) * wide, heap + (fract(luck * 251.0) - 0.5) * wide * 0.6);
                let q = (at - middle) / size;
                let lit = smoothstep(-0.75, 0.95, q.y) * (0.75 + 1.1 * wisp);
                body = mix(vec3f(0.005, 0.013, 0.030), silver, clamp(lit, 0.0, 1.0));
                color = mix(color, mix(body, MIST, fog), smoothstep(1.0, 0.80, length(q)) * smoothstep(-0.9, -0.1, q.y));
            }
        }
        far *= 0.77;
    }
    return color * (1.0 + flash() * 0.8);
}

fn night(dir: vec3f) -> vec3f {
    let time = scene.eye.w;
    let shock = flash();
    if (dir.y < 0.0) {
        return cloud_sea(dir);
    }
    let moon = normalize(MOON);
    let toward = dot(dir, moon);
    let around = atan2(dir.x, -dir.z);
    let cell = floor(dir * 170.0);
    let luck = random(cell);
    let star = step(0.9955, luck) * smoothstep(0.40, 0.0, length(fract(dir * 170.0) - 0.5)) * (0.6 + 0.4 * sin(time * 1.7 + luck * 9000.0));
    var color = dusk(dir) + vec3f(0.55, 0.68, 0.90) * star * smoothstep(0.08, 0.35, dir.y);
    // 화면 가장자리에서 늘어나지 않도록 달은 화면 위의 거리로 그린다.
    let here = scene.view_proj * vec4f(scene.eye.xyz + dir, 1.0);
    let there = scene.view_proj * vec4f(scene.eye.xyz + moon, 1.0);
    let q = (here.xy / here.w - there.xy / there.w) * vec2f(scene.rect.z / scene.rect.w, 1.0) * 14.0;
    let spots = noise(vec3f(q * 1.6, 3.0)) * 0.55 + noise(vec3f(q * 4.5, 8.0)) * 0.30 + noise(vec3f(q * 11.0, 5.0)) * 0.15;
    let face = mix(vec3f(0.34, 0.41, 0.50), vec3f(0.86, 0.90, 0.92), smoothstep(0.28, 0.62, spots));
    color = mix(color, face, smoothstep(1.93, 1.88, length(q)));
    color += vec3f(0.30, 0.40, 0.52) * pow(max(toward, 0.0), 260.0) * 0.25;
    // 뭉쳐 흐르는 구름. 달에 가까운 가장자리가 은빛으로 빛난다.
    let flat = dir.xz / (dir.y + 0.22);
    let p = vec3f(flat * vec2f(1.15, 1.7) + vec2f(time * 0.010, 0.0), time * 0.014);
    let thick = cloudy(p + vec3f(cloudy(p * 0.7 + 5.0) * 0.9));
    let cover = smoothstep(0.44, 0.64, thick) * smoothstep(0.02, 0.16, dir.y);
    let near = pow(max(toward, 0.0), 22.0);
    let silver = vec3f(0.42, 0.54, 0.68) * near * smoothstep(0.74, 0.46, thick) + vec3f(0.010, 0.030, 0.054) * smoothstep(0.80, 0.50, thick);
    color = mix(color, vec3f(0.004, 0.009, 0.020) + silver + vec3f(0.03, 0.07, 0.12) * shock, cover * 0.90);
    if (shock > 0.002) {
        let at = dir.xy / max(-dir.z, 0.05);
        let light = bolt(at);
        let alive = storm(0u).y;
        let veil = storm(0u).z;
        // 구름이 두꺼운 곳과 위쪽에서는 줄기가 구름 속으로 숨는다.
        let hidden = 1.0 - veil * smoothstep(0.40, 0.56, thick + 0.10 * smoothstep(0.35, 0.95, at.y));
        color += (vec3f(2.3, 2.5, 3.0) * light.x + vec3f(0.30, 0.38, 1.05) * light.y) * hidden;
        // 줄기를 품은 구름은 안에서부터 밝아진다.
        let fall = mix(13.0, 6.0, storm(1u).z) * 3.0;
        var glow = 0.0;
        for (var i = 1u; i < 9u; i++) {
            glow += exp(-segment(at, storm(i).xy, storm(i + 1u).xy) * fall);
        }
        // 여덟 도막의 빛을 부드럽게 이어 꺾인 곳에 금이 가지 않는다.
        let inside = pow(glow, 1.0 / 3.0) * (0.12 + 1.5 * smoothstep(0.38, 0.64, thick)) * smoothstep(0.02, 0.22, dir.y);
        color += vec3f(0.15, 0.21, 0.42) * inside * alive * (0.6 + veil * 0.7) + vec3f(0.014, 0.045, 0.095) * shock * smoothstep(0.7, 0.0, dir.y);
    }
    // 겹겹이 물러난 산등성이. 가까울수록 짙고 발치는 안개에 잠긴다.
    for (var i = 0; i < 3; i++) {
        let n = f32(i);
        let x = around * (5.0 + n * 2.0) + n * 31.0;
        let rise = noise(vec3f(x, n, 0.5)) * 0.60 + noise(vec3f(x * 2.7, n, 3.5)) * 0.27 + noise(vec3f(x * 7.0, n, 6.5)) * 0.13;
        let open = 0.35 + 0.65 * smoothstep(0.10, 0.60, abs(around + 0.02));
        let top = (0.230 - n * 0.045) * rise * open;
        let inside = smoothstep(top + 0.0015, top - 0.0015, dir.y);
        let rock = mix(vec3f(0.013, 0.036, 0.066), vec3f(0.004, 0.009, 0.018), n / 2.0);
        color = mix(color, mix(MIST, rock, smoothstep(0.0, 0.055, dir.y)), inside);
    }
    return mix(MIST * (1.0 + shock * 0.8), color, smoothstep(0.0, 0.035, dir.y));
}

// 미리 그린 성에 일렁이는 횃불과 번개를 더한다. 그림은 투명도를 곱해 둔 색이다.
fn castle(in: Varying, dx: vec2f, dy: vec2f, view: vec3f) -> vec4f {
    let moonlit = textureSampleGrad(pictures, picture_sampler, in.uv, in.layer, dx, dy);
    let fire = textureSampleGrad(pictures, picture_sampler, in.uv, in.layer + 4u, dx, dy).rgb;
    let storm = textureSampleGrad(pictures, picture_sampler, in.uv, in.layer + 8u, dx, dy).rgb;
    // 판의 맨 끝은 텍스처가 반대편으로 이어져 읽힌다.
    if (moonlit.a < 0.02 || max(abs(in.local.x), abs(in.local.y)) > 31.4) {
        discard;
    }
    // 자리마다 따로 일렁인다.
    let beat = 0.72 + 0.56 * noise(vec3f(in.world.xy * 0.30, scene.eye.w * 3.4));
    // 안에서 켠 노란 창만 창마다 느리게 흔들린다.
    let lamp = smoothstep(0.10, 0.45, moonlit.r - moonlit.b * 1.6);
    let window = 1.0 + lamp * 0.9 * (noise(vec3f(floor(in.world.xy * 0.45), scene.eye.w * 1.3)) - 0.42);
    let color = moonlit.rgb * window + fire * beat + storm * flash() * 0.9;
    // 구름 바다에 가까울수록 그 뒤의 구름에 녹아 경계가 남지 않는다.
    let wisp = (cloudy(vec3f(in.world.x * 0.10 + scene.eye.w * 0.16, in.world.y * 0.16, scene.eye.w * 0.05)) - 0.5) * 14.0;
    // 그림의 왼쪽 끝에서 곧게 잘린 바위도 안개가 들쭉날쭉 가린다.
    let sunk = max(smoothstep(-10.0, -16.5, in.world.y + wisp), smoothstep(-22.0, -27.0, in.world.x + wisp * 0.6) * smoothstep(-2.0, -9.0, in.world.y));
    let open = mix(1.0 - moonlit.a, 1.0, sunk);
    var behind = vec3f(0.0);
    if (open > 0.002) {
        behind = night(view) * open;
    }
    return vec4f(color * (1.0 - sunk) + behind, 1.0);
}

// 층이 고른 날씨표(`scene.air`)를 따르는지.
fn skied() -> bool {
    return scene.sun.w < -3.5;
}

// 날씨표를 따르는 층의 안개. 낮은 데에 짙게 고이고 바람에 뭉쳐 흐르며, 아주 먼 것은 하늘빛에 잠긴다.
fn veiled(color: vec3f, at: vec3f, view: vec3f, far: f32) -> vec3f {
    let bank = clouds(at.xz / 420.0 + vec2f(at.y / 260.0, scene.eye.w * 0.0016 * scene.air[2].w), 2.0).r;
    let low = exp(-max(at.y - 6.0, 0.0) / 95.0);
    let near = 1.0 - exp(-scene.mist.w * max(far - scene.haze.x, 0.0) * mix(0.30, 1.0, low) * (0.45 + 1.1 * bank));
    let deep = smoothstep(scene.haze.w * 0.15, scene.haze.w, far) * 0.92;
    let end = sky(normalize(vec3f(view.x, 0.02, view.z)));
    // 해 쪽의 안개는 볕을 머금는다.
    let lit = scene.mist.rgb + scene.air[4].rgb * pow(max(dot(view, scene.sun.xyz), 0.0), 6.0) * 0.6;
    return mix(color, mix(lit, end, smoothstep(0.0, 0.7, far / scene.haze.w)), 1.0 - (1.0 - near) * (1.0 - deep));
}

// 하늘이 트인 곳에서 먼 것이 바래는 빛깔.
fn faded(color: vec3f, at: vec3f, view: vec3f, far: f32) -> vec3f {
    if (skied()) {
        return veiled(color, at, view, far);
    }
    let fog = smoothstep(scene.haze.w * 0.21875, scene.haze.w, far) * 0.9;
    return mix(color, sky(vec3f(view.x, max(view.y, 0.0), view.z)), fog);
}

// 방 바깥의 날씨. 뛰어오른 캐릭터와 톱날의 어두운 윤곽이 읽히게, 지평선 언저리는 폭풍 아래로 새는 빛으로 환하다.
struct Air {
    horizon: vec3f,
    zenith: vec3f,
    // 구름바다의 골과 봉우리
    valley: vec3f,
    crest: vec3f,
    // 빛이 오는 쪽과 그 빛깔
    light: vec3f,
    glow: vec3f,
}

// sun.w가 0이면 폭풍이 갠 저녁, -1이면 심장의 보랏빛 폭풍, -2면 번개 없는 심장, -3이면 옥좌의 새벽, -4면 층이 고른 날씨표다. `Sky`와 순서가 같다.
fn air() -> Air {
    if (skied()) {
        return Air(scene.air[0].rgb, scene.air[1].rgb, scene.air[2].rgb, scene.air[3].rgb, scene.sun.xyz, scene.air[4].rgb);
    }
    if (scene.sun.w < -2.5) {
        return Air(vec3f(0.56, 0.36, 0.42), vec3f(0.050, 0.060, 0.190), vec3f(0.115, 0.070, 0.170), vec3f(0.62, 0.42, 0.46),
            normalize(vec3f(-0.42, 0.07, -0.90)), vec3f(0.42, 0.24, 0.10));
    }
    if (scene.sun.w < -0.5) {
        return Air(vec3f(0.200, 0.128, 0.345), vec3f(0.014, 0.010, 0.056), vec3f(0.022, 0.014, 0.058), vec3f(0.320, 0.225, 0.450),
            normalize(vec3f(0.30, 0.16, -0.94)), vec3f(0.24, 0.10, 0.15));
    }
    return Air(vec3f(0.18, 0.31, 0.47), vec3f(0.025, 0.065, 0.150), vec3f(0.016, 0.040, 0.082), vec3f(0.255, 0.365, 0.500),
        normalize(vec3f(0.42, 0.20, -0.89)), vec3f(0.13, 0.18, 0.24));
}

// 닫힌 방의 어둠. 밑은 더 짙다.
fn gloom(dir: vec3f) -> vec3f {
    return scene.mist.rgb * mix(0.35, 1.0, smoothstep(-0.4, 0.2, dir.y));
}

// 하늘이 막힌 정도. 반쯤 트인 방에서도 지평선 밑은 어둠뿐이다.
fn shut(dir: vec3f) -> f32 {
    return select(0.0, mix(1.0, scene.high.w, smoothstep(0.0, 0.15, dir.y)), scene.high.w > 0.0);
}

// 물과 방울에 비치고, 먼 것이 바래 가는 빛깔.
fn sky(dir: vec3f) -> vec3f {
    if (scene.sun.w > 0.0) {
        return dusk(dir);
    }
    let closed = shut(dir);
    if (closed >= 1.0) {
        return gloom(dir);
    }
    let a = air();
    return mix(mix(a.horizon, a.zenith, smoothstep(-0.03, 0.46, dir.y)) + a.glow * pow(max(dot(dir, a.light), 0.0), 14.0) * 0.8, gloom(dir), closed);
}

// 빨강은 구름바다의 높이, 초록은 하늘에 뜬 구름의 두께, 파랑은 산줄기다. `level`은 읽을 밉의 단계다.
fn clouds(at: vec2f, level: f32) -> vec3f {
    return textureSampleLevel(pictures, picture_sampler, at, textureNumLayers(pictures) - 1u, level).rgb;
}

// 구름바다의 봉우리와 골의 차이(m). 가운데 높이는 시작 화면의 구름바다와 같다.
const SWELL = 15.0;

// `p`(m)에서 솟은 정도. 결이 다른 두 겹이 어긋나게 흘러 되풀이가 보이지 않는다.
fn swell(p: vec2f, level: f32) -> f32 {
    let t = scene.eye.w;
    let broad = clouds((p + vec2f(t * 1.1, t * 0.3)) / 310.0, level).r;
    let small = clouds(vec2f(p.x * 0.8 - p.y * 0.6, p.x * 0.6 + p.y * 0.8) / 97.0 - vec2f(t * 0.009, 0.0), level + 1.7).r;
    return broad * 0.72 + small * 0.28;
}

// 구름바다의 높이. 날씨표를 따르는 층에서는 방이 정한다.
fn sea_level() -> f32 {
    return select(SEA, scene.misc.x, skied());
}

// 눈 아래로 펼쳐진 구름바다. 높낮이를 따라가며 시선이 닿는 봉우리를 찾는다.
fn sea(dir: vec3f) -> vec3f {
    let a = air();
    let ahead = normalize(a.light.xz);
    let down = min(dir.y, -0.002);
    let top = (sea_level() + SWELL * 0.5 - scene.eye.y) / down;
    let deep = min(SWELL / -down, 170.0);
    // 화면의 점 하나가 덮는 넓이에 맞춰 흐린 그림을 읽는다.
    // 한 걸음보다 잔 물결은 건너뛰어 끊긴 줄무늬가 되므로 걸음에도 맞춘다.
    let level = max(max(log2(max(top, 1.0) * 0.0032 / sqrt(-down)), log2(deep * 0.12)), 0.0);
    var before = 0.0;
    var gap = 1.0;
    var far = top + deep;
    for (var i = 1; i <= 14; i++) {
        let along = f32(i) / 14.0;
        let p = scene.eye.xyz + dir * (top + deep * along);
        let over = (p.y - sea_level()) / SWELL + 0.5 - swell(p.xz, level);
        if (over < 0.0) {
            far = top + deep * mix(before, along, gap / (gap - over));
            break;
        }
        before = along;
        gap = over;
    }
    far = max(far, 0.0);
    let p = scene.eye.xz + dir.xz * far;
    // 걸음의 끝이 아니라 닿은 자리의 높이로 칠해야 등고선 같은 층이 지지 않는다.
    let high = swell(p, level);
    // 내려다보면 큰 물결만 남아 뿌옇다. 그만큼 잔 뭉게구름을 얹는다.
    let steep = smoothstep(0.20, 0.62, -dir.y);
    var puff = 0.0;
    if (steep > 0.0) {
        let at = p / 47.0 + vec2f(scene.eye.w * 0.006, high * 0.12);
        let near = p.yx / 19.0 + vec2f(high * 0.2, scene.eye.w * 0.009);
        let fine = clouds(at, level + 1.0).r * 0.7 + clouds(near, level + 2.0).r * 0.3;
        let lee = clouds(at + ahead * 0.05, level + 1.6).r * 0.7 + clouds(near + ahead.yx * 0.08, level + 2.4).r * 0.3;
        puff = ((fine - lee) * 2.4 + (fine - 0.5) * 0.40) * steep;
    }
    // 달을 보는 비탈은 밝고 등진 비탈과 골은 어둡다. 둘레보다 낮은 곳에도 그늘이 진다.
    let slope = (high - swell(p + ahead * 4.0, level + 1.0)) * 3.4 + (high - swell(p + ahead * 15.0, level + 2.0)) * 1.6;
    let open = high - swell(p, level + 5.0);
    let toward = pow(max(dot(normalize(dir.xz), ahead), 0.0), 5.0);
    let lit = smoothstep(0.0, 1.0, 0.08 + high * 0.50 + slope * 0.55 + open * 1.1 + puff);
    let color = mix(a.valley, a.crest, lit) + a.glow * toward * lit * lit * 0.8;
    let level_view = normalize(vec3f(dir.x, 0.0, dir.z));
    return mix(color, sky(level_view), 1.0 - exp(-far / 760.0));
}

// 구름바다에 잠긴 곳은 하늘이 그 자리에 그린 구름과 똑같이 칠해, 물가에 금이 가지 않는다.
fn sunken(color: vec3f, at: vec3f, view: vec3f) -> vec3f {
    if (scene.high.w > 0.0) {
        // 벽이 끝난 자리의 `outside`와 같은 빛깔이라야 구덩이의 바닥이 판처럼 보이지 않는다.
        return mix(color, gloom(view) * 0.4, smoothstep(scene.misc.x, scene.misc.x - 19.0, at.y));
    }
    if (scene.sun.w > 0.0 || at.y > sea_level() + SWELL || view.y >= 0.0) {
        return color;
    }
    let over = at.y - sea_level() - (swell(at.xz, 2.0) - 0.5) * SWELL;
    return mix(color, sea(view), smoothstep(7.0, -0.5, over));
}

// 방 바깥의 축대와 먼 성. 벽돌, 바위, 지붕, 불 켜진 창을 색으로 가린다. 달빛을 받고, 멀수록 하늘빛에 바랜다.
fn far_castle(in: Varying, s: Surface, flat: vec3f, view: vec3f) -> vec3f {
    let a = air();
    let color = max(in.color.rgb, vec3f(0.0));
    let far = distance(in.world, scene.eye.xyz);
    let haze = 1.0 - exp(-max(far - 25.0, 0.0) / 560.0);
    let mist = sky(normalize(vec3f(view.x, 0.0, view.z)));
    if (color.r > 0.97 && color.b < 0.3) {
        // 닫힌 방의 밑에서는 창만 번쩍이는 비석처럼 뜬다.
        if (scene.high.w >= 1.0) {
            return scene.low.rgb * 0.3;
        }
        // 창마다 다른 때에 촛불이 일렁인다.
        let beat = 0.90 + 0.10 * sin(scene.eye.w * 1.3 + dot(floor(in.world / 5.0), vec3f(3.1, 5.7, 1.9)));
        return mix(vec3f(1.0, 0.60, 0.22) * beat, mist, haze * 0.35);
    }
    var ground: Ground;
    if (color.b < color.r) {
        ground = relief(s, STONE_PICTURE, 5.0, 1.0, flat);
        ground.base = mix(color, vec3f(dot(color, vec3f(0.30, 0.59, 0.11))), 0.85) * wrap(s, STONE_PICTURE, 5.0) * 1.7;
    } else if (color.b < color.r * 1.7) {
        ground = cliff(s, flat);
        ground.base *= color * 3.4;
    } else {
        ground = Ground(color * 0.55, flat, 0.0, 0.0);
    }
    let normal = normalize(mix(ground.normal, flat, smoothstep(40.0, 160.0, far)));
    let moon = max(dot(normal, normalize(a.light + vec3f(-0.55, 0.45, 0.75))), 0.0);
    let up = normal.y * 0.5 + 0.5;
    let night = mix(vec3f(0.17, 0.18, 0.26), vec3f(0.30, 0.37, 0.50), up) + a.horizon * 0.35 + vec3f(0.62, 0.62, 0.66) * moon;
    let lit = ground.base * mix(night, mix(scene.low.rgb, scene.high.rgb, up), scene.high.w);
    return mix(lit, mist, haze);
}

// 번개 하나가 치고 사그라드는 시간의 간격(초)
const STRIKE = 4.3;

// 심장의 폭풍에 치는 번개. 하늘을 여섯으로 나눠 어느 쪽을 보아도 하나쯤 보인다. x는 심지, y는 둘레의 빛이다.
fn strike(dir: vec3f) -> vec2f {
    let turn = floor(scene.eye.w / STRIKE);
    let age = scene.eye.w - turn * STRIKE;
    if (age > 0.7) {
        return vec2f(0.0);
    }
    let around = atan2(dir.x, -dir.z) / TAU * 6.0;
    let part = floor(around);
    let seed = part * 7.0 + (turn % 97.0) * 13.0;
    let y = dir.y;
    var x = (around - part - mix(0.3, 0.7, random(vec3f(seed, 1.0, 2.0)))) * TAU / 6.0;
    // 굵은 굽이에 잔 꺾임을 얹는다.
    x += (noise(vec3f(y * 9.0, seed, 0.5)) - 0.5) * 0.17 + (noise(vec3f(y * 38.0, seed, 3.5)) - 0.5) * 0.045 + (noise(vec3f(y * 130.0, seed, 7.5)) - 0.5) * 0.013;
    var light = vec2f(0.0);
    for (var i = 0; i < 3; i++) {
        let n = f32(i);
        // 첫째는 줄기고, 나머지는 줄기에서 갈라져 비스듬히 내려가다 사라지는 가지다.
        let start = select(0.44 - n * 0.12, 0.60, i == 0);
        let side = select(-1.0, 1.0, random(vec3f(seed, n, 5.0)) > 0.5);
        let fall = max(start - y, 0.0);
        let bend = select(fall * (0.55 + 0.3 * n) + (noise(vec3f(y * 60.0, seed + n, 9.5)) - 0.5) * 0.05 * smoothstep(0.0, 0.05, fall), 0.0, i == 0);
        let long = select(smoothstep(0.17, 0.05, fall) * step(y, start), smoothstep(0.02, 0.05, y) * smoothstep(0.62, 0.40, y), i == 0);
        let d = abs(x + side * bend);
        let wide = select(0.0011, 0.0024, i == 0);
        light += vec2f(smoothstep(wide, wide * 0.3, d), wide * 2.0 / (d + wide * 2.0) * smoothstep(0.30, 0.0, d)) * long;
    }
    return light * smoothstep(0.0, 0.05, age) * exp(-max(age - 0.05, 0.0) * 6.5);
}

// 방 바깥. 어느 쪽을 보아도 이어지는 하늘과 산줄기와 구름바다다.
fn outside(dir: vec3f) -> vec3f {
    let closed = shut(dir);
    if (closed >= 1.0) {
        // 껍데기를 비껴 본 바깥은 방 안의 안개보다 어둡다.
        return gloom(dir) * 0.4;
    }
    if (dir.y < 0.0) {
        return sea(dir);
    }
    let a = air();
    let table = skied();
    let time = scene.eye.w * select(1.0, scene.air[2].w * scene.air[2].w * 2.0, table);
    let storm = scene.sun.w < -0.5 && scene.sun.w > -2.5 || table && scene.air[5].w == 0.0;
    let toward = max(dot(dir, a.light), 0.0);
    var color = sky(dir);
    let cell = floor(dir * 170.0);
    let luck = random(cell);
    let star = step(0.9955, luck) * smoothstep(0.40, 0.0, length(fract(dir * 170.0) - 0.5)) * (0.6 + 0.4 * sin(time * 1.7 + luck * 9000.0));
    // 해가 떠 있는 하늘에는 별이 없다.
    color += vec3f(0.50, 0.60, 0.78) * star * select(1.0, scene.air[1].w, table) * smoothstep(0.10, 0.40, dir.y);
    var disc = 0.0;
    if (!storm) {
        // 저녁에는 달, 새벽에는 막 떠오른 해다.
        let side = normalize(cross(a.light, vec3f(0.0, 1.0, 0.0)));
        let q = vec2f(dot(dir, side), dot(dir, cross(side, a.light))) * 24.0;
        let spots = clouds(q * 0.09 + 0.3, 2.0).g;
        var face = select(vec3f(0.95, 0.80, 0.58), mix(vec3f(0.46, 0.54, 0.62), vec3f(0.86, 0.90, 0.92), smoothstep(0.30, 0.62, spots)), scene.sun.w > -0.5);
        if (table) {
            face = scene.air[5].rgb * select(1.0, mix(0.62, 1.0, smoothstep(0.30, 0.62, spots)), scene.air[5].w > 1.5);
        }
        disc = smoothstep(1.03, 0.98, length(q)) * step(0.0, dot(dir, a.light));
        color = mix(color, face, disc);
        color += a.glow * pow(toward, 60.0) * 1.1;
    }
    if (scene.sun.w < -2.5 && scene.sun.w > -3.5) {
        // 해를 등진 비구름에 걸린 무지개의 일곱 빛깔
        let ring = (acos(clamp(dot(dir, normalize(vec3f(0.30, -0.10, -0.95))), -1.0, 1.0)) - 0.62) / 0.075;
        let bow = clamp(1.0 - abs(ring - vec3f(0.85, 0.50, 0.15)) * 2.2, vec3f(0.0), vec3f(1.0));
        color += bow * bow * 0.17 * smoothstep(0.02, 0.20, dir.y);
    }
    var shock = vec2f(0.0);
    if (storm && (scene.sun.w > -1.5 || table && scene.air[4].w > 0.0)) {
        shock = strike(dir);
        color += vec3f(0.80, 0.74, 1.0) * (shock.x + shock.y * 0.55);
    }
    // 머리 위로 흐르는 구름. 빛에 가까운 가장자리가 빛난다.
    let slant = dir.y + 0.16;
    let flat = dir.xz / slant;
    let blur = max(log2(1024.0 * 0.0009 * 0.30 / (slant * slant)), 0.0);
    let bend = clouds(flat * 0.11 + vec2f(time * 0.0011, 0.0), blur).rg - 0.5;
    let thick = clouds(flat * vec2f(0.38, 0.30) + bend * 0.10 + vec2f(time * 0.0030, time * 0.0007), blur + 0.6).g * 0.72
        + clouds(flat * 0.74 + vec2f(time * 0.0052, 0.0), blur + 1.6).g * 0.28;
    let edge = smoothstep(0.86, 0.42, thick);
    let cloud = mix(mix(a.valley, a.horizon, 0.18), select(a.horizon * 0.66, a.crest * 0.92, table), edge) + a.glow * (0.25 + 1.9 * pow(toward, 5.0)) * edge + vec3f(0.62, 0.50, 0.95) * shock.y * (0.3 + edge);
    // 표의 1이면 온통 덮이고 0이면 거의 없다.
    let sparse = select(0.0, 0.28 - 0.60 * scene.air[0].w, table);
    color = mix(color, cloud, smoothstep(0.40 + sparse, 0.62 + sparse, thick) * smoothstep(0.0, 0.13, dir.y) * (0.92 - 0.62 * disc));
    if (dir.y < 0.30) {
        // 한 바퀴를 정수로 나눠 읽어야 남쪽에 이음매가 없다. 산은 멀수록 옅고 발치는 안개에 잠긴다.
        let turn = atan2(dir.x, -dir.z) / TAU;
        // 짙은 안개에는 가장 먼 산줄기가 녹아 없다. 2km 밖까지 트인 데에는 산을 모형으로 다 둘렀으므로 하늘에 겹쳐 그리지 않는다.
        let open = scene.haze.w > 2000.0;
        let seen = select(select(1.0, exp(-scene.mist.w * 260.0), table), 0.0, open);
        for (var i = 0; i < 3; i++) {
            let n = f32(i);
            let peak = clouds(vec2f(turn * (2.0 + n) + n * 0.37, 0.13 + n * 0.31), 0.6).b;
            let top = 0.010 + (0.165 - n * 0.040) * peak * peak;
            let foot = smoothstep(0.0, 0.11 - n * 0.02, dir.y);
            // 능선의 어느 쪽 비탈인지에 따라 골이 비스듬히 흘러내린다. 높이로도 바뀌어야 커튼 주름처럼 서지 않는다.
            let round = 2.0 + n;
            let fall = max(top - dir.y, 0.0) * round / TAU;
            let side = clamp((peak - clouds(vec2f(turn * round + n * 0.37 + 0.010, 0.13 + n * 0.31), 2.0).b) * 7.0, -1.0, 1.0);
            let at = vec2f((turn * round + fall * side * 1.3) * 5.0 + n * 0.37, fall * 4.0 + n * 0.23);
            let gully = clouds(at, 1.4).b - clouds(at + vec2f(0.030, 0.012), 1.8).b;
            let rock = mix(a.horizon, a.valley, 0.46 + n * 0.20) + a.horizon * clamp(side * 0.05 + gully * 0.55, -0.11, 0.11);
            color = mix(color, mix(a.horizon, rock, foot), smoothstep(top + 0.0016, top - 0.0016, dir.y) * seen);
        }
        // 구름바다의 끝에 쌓인 뭉게구름. 물결과 산 사이의 금을 가린다.
        for (var i = 0; i < 2; i++) {
            let n = f32(i);
            let u = turn * (5.0 + n * 3.0) + time * 0.0003 * (1.0 + n);
            let heap = clouds(vec2f(u, 0.71 + n * 0.17), 1.2).r;
            let top = select(0.004 + (0.052 - n * 0.020) * heap, -1.0, open);
            let inner = clouds(vec2f(u, 0.71 + n * 0.17 + dir.y * 2.2), 1.0).r;
            let puff = mix(a.horizon * 0.80, a.crest * 1.08, clamp(dir.y / top * 0.5 + inner * 0.6 - 0.1, 0.0, 1.0)) + a.glow * pow(toward, 7.0) * 0.6;
            color = mix(color, mix(sky(normalize(vec3f(dir.x, 0.0, dir.z))), puff, smoothstep(0.0, 0.022, dir.y)), smoothstep(top + 0.002, top - 0.003, dir.y));
        }
    }
    // 하늘빛에는 이미 어둠이 섞여 있으므로 별과 달과 구름만 마저 가린다.
    return mix(mix(sky(normalize(vec3f(dir.x, 0.0, dir.z))), color, smoothstep(0.0, 0.012, dir.y)), gloom(dir), closed * closed);
}

// 세 방향에서 비춘 텍스처를 면의 방향에 따라 섞는다. UV가 없는 도형에 쓴다.
struct Surface {
    world: vec3f,
    dx: vec3f,
    dy: vec3f,
    weight: vec3f,
}

// 거의 보이지 않는 방향은 읽지 않는다. 반듯한 벽과 바닥은 한 번만 읽는다.
const FAINT = 0.02;

fn wrap(s: Surface, layer: u32, size: f32) -> vec3f {
    let p = s.world / size;
    let dx = s.dx / size;
    let dy = s.dy / size;
    var sum = vec3f(0.0);
    if (s.weight.x > FAINT) {
        sum += s.weight.x * textureSampleGrad(pictures, picture_sampler, vec2f(p.z, -p.y), layer, vec2f(dx.z, -dx.y), vec2f(dy.z, -dy.y)).rgb;
    }
    if (s.weight.y > FAINT) {
        sum += s.weight.y * textureSampleGrad(pictures, picture_sampler, p.xz, layer, dx.xz, dy.xz).rgb;
    }
    if (s.weight.z > FAINT) {
        sum += s.weight.z * textureSampleGrad(pictures, picture_sampler, vec2f(p.x, -p.y), layer, vec2f(dx.x, -dx.y), vec2f(dy.x, -dy.y)).rgb;
    }
    return sum;
}

// 재질의 색과, 굴곡을 따라 기운 법선. `mark`는 0(깊은 줄눈)~1(겉면)의 높이다.
struct Ground {
    base: vec3f,
    normal: vec3f,
    mark: f32,
    // 햇빛을 받아 반들거리는 정도.
    gloss: f32,
}

fn relief(s: Surface, picture: u32, size: f32, deep: f32, normal: vec3f) -> Ground {
    let layer = textureNumLayers(pictures) - RELIEFS + picture - GRASS_PICTURE;
    let p = s.world / size;
    let dx = s.dx / size;
    let dy = s.dy / size;
    var slope = vec3f(0.0);
    var mark = 0.0;
    if (s.weight.x > FAINT) {
        let r = textureSampleGrad(pictures, picture_sampler, vec2f(p.z, -p.y), layer, vec2f(dx.z, -dx.y), vec2f(dy.z, -dy.y)).rgb;
        slope += s.weight.x * vec3f(0.0, 1.0 - 2.0 * r.g, 2.0 * r.r - 1.0);
        mark += s.weight.x * r.b;
    }
    if (s.weight.y > FAINT) {
        let r = textureSampleGrad(pictures, picture_sampler, p.xz, layer, dx.xz, dy.xz).rgb;
        slope += s.weight.y * vec3f(2.0 * r.r - 1.0, 0.0, 2.0 * r.g - 1.0);
        mark += s.weight.y * r.b;
    }
    if (s.weight.z > FAINT) {
        let r = textureSampleGrad(pictures, picture_sampler, vec2f(p.x, -p.y), layer, vec2f(dx.x, -dx.y), vec2f(dy.x, -dy.y)).rgb;
        slope += s.weight.z * vec3f(2.0 * r.r - 1.0, 1.0 - 2.0 * r.g, 0.0);
        mark += s.weight.z * r.b;
    }
    slope -= normal * dot(slope, normal);
    return Ground(vec3f(1.0), normalize(normal - slope * deep), mark, 0.0);
}

// 넓은 얼룩. 같은 그림이 되풀이되는 것을 가린다.
fn stain(at: vec3f, size: f32) -> f32 {
    let p = at / size;
    return smoothstep(0.22, 0.78, noise(p) * 0.68 + noise(p * 3.7 + 5.0) * 0.32);
}

// 닳아서 둥글어진 모서리. 상자의 날카로운 모서리에서 법선을 바깥으로 눕히고, 깨진 정도를 돌려준다.
fn worn(in: Varying, normal: vec3f, height: f32) -> vec4f {
    let face = abs(in.side) * in.half;
    // 상자가 아닌 것은 모서리의 자리를 알 수 없다.
    if (max(face.x, max(face.y, face.z)) < 0.499) {
        return vec4f(normal, 0.0);
    }
    let gap = in.half - abs(in.local);
    // 돌마다 다르게 닳는다.
    let reach = 0.05 + 0.16 * noise(in.world * 1.7) + 0.07 * (1.0 - height);
    let bend = select(clamp(1.0 - gap / reach, vec3f(0.0), vec3f(1.0)), vec3f(0.0), face > vec3f(0.499));
    // 얇은 판자와 턱은 살짝만 깎는다.
    let thin = smoothstep(0.05, 0.3, min(in.half.x, min(in.half.y, in.half.z)));
    let out = sign(in.local) * bend * bend * 0.9 * thin;
    let round = normalize(normal + in.across * out.x + in.rise * out.y + cross(in.across, in.rise) * out.z);
    return vec4f(round, max(bend.x, max(bend.y, bend.z)) * thin);
}

// 성을 이루는 벽과 다듬은 돌.
fn masonry(in: Varying, s: Surface, normal: vec3f, layer: u32, size: f32, color: vec3f) -> Ground {
    var g = relief(s, layer, size, 1.0, normal);
    // 멀어질수록 줄눈과 돌마다의 빛깔을 눌러, 캐릭터 뒤의 벽이 잔잔해진다.
    let calm = 0.35 * smoothstep(14.0, 60.0, distance(s.world, scene.eye.xyz));
    let picture = mix(wrap(s, layer, size), vec3f(0.36), calm);
    g.normal = normalize(mix(g.normal, normal, calm));
    let broad = stain(s.world, 5.0);
    let wall = 1.0 - smoothstep(0.3, 0.7, abs(normal.y));
    // 바닥은 캐릭터보다 차분해야 하므로 벽보다 덜 얼룩지게 한다.
    let own = mix(vec3f(0.80, 0.80, 0.84), vec3f(1.16, 1.12, 1.02), stain(s.world + 17.0, 1.6));
    let weather = mix(vec3f(0.74, 0.76, 0.88), vec3f(1.10, 1.05, 0.98), broad);
    var base = color * picture * 1.34 * mix(vec3f(1.0), own * weather, (0.30 + 0.70 * wall) * (1.0 - 0.5 * calm));
    // 물체의 가운데에서 잰 높이와 윗면에서 잰 깊이를 더하면 발치까지의 높이가 나온다.
    let foot = in.depth + 2.0 * in.local.y;
    let ragged = (g.mark - 0.5) * 0.5 + (broad - 0.5) * 0.9;
    // 높은 벽은 바닥 밑으로 2m쯤 묻혀 있다. 얇은 턱과 난간은 통째로 젖지 않는다.
    let tall = min(3.8, (foot + in.depth) * 0.4);
    // 그을음은 크게 뭉치고, 빗물은 벽을 타고 길게 흘러내린다. 바닥과 천장에는 없고, 먼 벽의 빗물은 안개에 묻혀 셈하지 않는다.
    if (wall > 0.0) {
        let along = s.world.x + s.world.z;
        let soot = smoothstep(0.50, 0.78, noise(s.world * vec3f(0.13, 0.17, 0.13) + 31.0) + (g.mark - 0.5) * 0.10);
        var streak = 0.0;
        if (calm < 0.35) {
            let rain = noise(vec3f(along * 2.6, s.world.y * 0.14, 3.0)) * 0.7 + noise(vec3f(along * 8.0, s.world.y * 0.40, 9.0)) * 0.3;
            streak = smoothstep(0.52, 0.74, rain) * mix(0.35, 1.0, smoothstep(4.5, 0.0, in.depth)) * (1.0 - calm / 0.35);
        }
        base *= mix(vec3f(1.0), vec3f(0.42, 0.44, 0.52), wall * clamp(soot * 0.65 + streak * 0.50, 0.0, 0.80) * smoothstep(0.2, 0.7, tall));
    }
    // 상자가 아닌 것은 여러 토막을 이은 것이라, 토막마다 젖은 띠가 되풀이된다.
    let whole = step(0.0001, in.half.x);
    let damp = whole * wall * smoothstep(tall, 0.0, foot + ragged * min(tall, 2.0) * 0.6) * smoothstep(0.2, 0.7, tall);
    base *= mix(vec3f(1.0), vec3f(0.58, 0.62, 0.70), damp);
    // 이끼는 물이 고이는 틈과 위를 보는 모서리에 먼저 낀다.
    let seam = smoothstep(0.42, 0.16, picture.g) + smoothstep(0.05, 0.35, g.normal.y - normal.y);
    let moss = damp * smoothstep(0.35, 0.95, damp * 0.75 + seam * 0.5);
    base = mix(base, vec3f(0.085, 0.120, 0.030) * (0.4 + picture.g), moss * 0.75);
    // 벽의 윗모서리는 비바람에 바래고 닳았다.
    let top = whole * wall * smoothstep(0.45, 0.0, in.depth + ragged * 0.3) * smoothstep(0.2, 0.7, tall);
    g.base = mix(base, base * vec3f(1.28, 1.26, 1.20), top);
    // 줄눈은 깊어 어둡고, 닳은 모서리는 속살이 드러나 밝다.
    g.base *= mix(0.72, 1.06, smoothstep(0.05, 0.45, g.mark));
    let edge = worn(in, normal, g.mark);
    g.normal = normalize(g.normal + edge.xyz - normal);
    g.base *= 1.0 + 0.30 * smoothstep(0.35, 1.0, edge.w) * g.mark;
    // 젖은 발치와 닳은 돌은 조금 번들거린다.
    g.gloss = 0.10 + 0.22 * damp;
    return g;
}

fn wood(in: Varying, s: Surface, normal: vec3f) -> Ground {
    var g = relief(s, WOOD_PICTURE, 3.0, 1.3, normal);
    let broad = stain(s.world, 3.2);
    let own = mix(vec3f(0.80, 0.76, 0.74), vec3f(1.12, 1.10, 1.04), stain(s.world * vec3f(0.4, 1.0, 2.0) + 11.0, 1.1));
    let faded = mix(vec3f(0.88, 0.85, 0.86), vec3f(1.05, 1.05, 1.03), broad);
    g.base = in.color.rgb * wrap(s, WOOD_PICTURE, 3.0) * 1.5 * own * faded * mix(0.65, 1.05, smoothstep(0.0, 0.4, g.mark));
    g.normal = normalize(g.normal + worn(in, normal, 0.8).xyz - normal);
    g.gloss = 0.10 + 0.16 * broad;
    return g;
}

fn cliff(s: Surface, normal: vec3f) -> Ground {
    var g = relief(s, CLIFF_PICTURE, 5.0, 1.2, normal);
    let broad = stain(s.world, 4.5);
    g.base = wrap(s, CLIFF_PICTURE, 5.0) * mix(vec3f(0.52, 0.66, 0.92), vec3f(0.80, 0.92, 1.14), broad) * mix(0.55, 1.1, g.mark);
    g.gloss = 0.06;
    return g;
}

fn terrain(in: Varying, s: Surface, normal: vec3f) -> Ground {
    let blades = wrap(s, GRASS_PICTURE, 3.4);
    let fresh = in.color.rgb * blades * 1.12;
    // 넓은 바닥이 캐릭터보다 눈에 띄지 않게 채도를 낮춘다.
    let grass = mix(fresh, vec3f(dot(fresh, vec3f(0.30, 0.59, 0.11))), 0.12);
    if (normal.y > 0.7) {
        var g = relief(s, GRASS_PICTURE, 3.4, 0.9, normal);
        // 넓은 얼룩으로 마른 풀과 짙은 풀이 섞인다.
        let tone = mix(vec3f(0.68, 0.77, 0.80), vec3f(1.12, 1.03, 0.88), stain(s.world, 6.5));
        // 넓은 잔디밭은 십여 미터마다 이끼 낀 곳과 밟혀 바랜 곳으로 갈린다.
        let field = mix(vec3f(0.74, 0.86, 0.84), vec3f(1.20, 1.04, 0.80), stain(s.world + 90.0, 19.0));
        // 짙은 포기는 풀잎 모양을 따라 가장자리가 갈라진다.
        let clump = smoothstep(0.40, 0.62, stain(s.world + 40.0, 2.1) + (blades.g - 0.62) * 1.3);
        g.base = grass * tone * field * mix(vec3f(0.82, 0.90, 0.88), vec3f(1.05, 1.02, 0.99), clump);
        // 풀이 닳아 흙이 드러난 자리.
        let bare = smoothstep(0.60, 0.80, stain(s.world + 140.0, 5.5) + (0.5 - g.mark) * 0.35);
        let soil = wrap(s, CLIFF_PICTURE, 4.0) * vec3f(0.62, 0.66, 0.70) * (0.6 + 0.6 * g.mark);
        g.base = mix(g.base, soil, bare * 0.75);
        let edge = worn(in, normal, g.mark);
        g.normal = normalize(g.normal + edge.xyz - normal);
        g.gloss = 0.05;
        return g;
    }
    // 풀이 벽 위로 들쭉날쭉 늘어진다.
    let lump = stain(s.world * vec3f(1.0, 0.25, 1.0) + 25.0, 0.55);
    let drape = 0.10 + 0.34 * lump + (blades.g - 0.6) * 0.5;
    if (in.depth < drape) {
        // 늘어진 끝으로 갈수록 짙다.
        return Ground(grass * mix(0.95, 0.62, smoothstep(0.0, drape, in.depth)), normal, 0.0, 0.0);
    }
    // 풀 바로 아래는 그늘져 있다. 뜰을 받치는 성의 벽돌이다.
    var g = masonry(in, s, normal, STONE_PICTURE, 5.0, srgb(134.0, 140.0, 144.0));
    // 뿌리가 얽힌 흙과 바위가 벽돌 위로 드러난다. 얇은 단은 통째로 흙이다.
    let crust = min(0.75 + 0.9 * stain(s.world + 70.0, 1.4) + (g.mark - 0.5) * 0.35, in.half.y * 2.0 + 1.0);
    let bank = 1.0 - smoothstep(crust - 0.12, crust + 0.12, in.depth);
    if (bank > 0.0) {
        var soil = relief(s, CLIFF_PICTURE, 3.2, 1.1, normal);
        soil.base = wrap(s, CLIFF_PICTURE, 3.2) * vec3f(0.80, 0.82, 0.82) * (0.5 + 0.7 * soil.mark);
        g = Ground(mix(g.base, soil.base, bank), normalize(mix(g.normal, soil.normal, bank)), g.mark, g.gloss * (1.0 - bank));
    }
    g.base *= mix(0.45, 1.0, smoothstep(0.0, 0.5, in.depth - drape));
    return g;
}

// 무늬 없는 부품을 캐릭터 텍스처처럼 칠한다. 채도를 낮추고 붓질을 얹고, 아래와 가장자리를 짙게 한다.
fn painted(color: vec3f, s: Surface, normal: vec3f, view: vec3f) -> vec3f {
    let muted = mix(vec3f(dot(color, vec3f(0.30, 0.59, 0.11))), color, 0.95);
    let broad = wrap(s, PAINT_PICTURE, 2.6).r;
    let fine = wrap(s, PAINT_PICTURE, 0.9).r;
    let stroke = mix(1.0, broad * fine * 1.7, 0.60);
    // 어두운 획은 보랏빛으로, 밝은 획은 따뜻하게 물든다.
    let tint = mix(vec3f(0.90, 0.85, 0.99), vec3f(1.13, 1.08, 0.99), smoothstep(0.7, 1.1, stroke));
    let under = mix(0.62, 1.10, smoothstep(-0.8, 0.5, normal.y));
    let edge = 1.0 - 0.35 * pow(1.0 - abs(dot(normal, view)), 2.0);
    return muted * stroke * tint * under * edge;
}

// 덤불과 나뭇잎. 칸마다 기울기가 다른 잎 한 장을 두 겹으로 겹치고, 잎 사이는 짙게 비운다.
fn leaves(color: vec3f, s: Surface, normal: vec3f) -> Ground {
    var p = s.world.xz;
    if (s.weight.x > s.weight.y && s.weight.x > s.weight.z) {
        p = s.world.zy;
    } else if (s.weight.z > s.weight.y) {
        p = s.world.xy;
    }
    // 멀리서는 잎이 한 칸보다 작아져 반짝이므로 덩어리의 얼룩만 남긴다.
    let near = smoothstep(0.10, 0.03, max(length(s.dx), length(s.dy)));
    var tone = 0.62;
    var tilt = vec2f(0.0);
    for (var layer = 0; layer < 2; layer++) {
        // 겹마다 비스듬히 돌려 바둑판처럼 줄지어 보이지 않게 한다.
        let q = turned(p, 0.5 + f32(layer) * 1.1) * (4.2 - f32(layer)) + f32(layer) * 7.3;
        let cell = floor(q);
        let luck = random(vec3f(cell, f32(layer) + 3.0));
        let own = turned(fract(q) - 0.5, luck * 6.0);
        // 끝이 뾰족한 잎
        let wide = 0.34 * (1.0 - pow(abs(own.x) * 1.9, 2.0));
        let inside = smoothstep(0.0, 0.05, wide - abs(own.y));
        let vein = smoothstep(0.03, 0.0, abs(own.y)) * 0.12;
        tone = mix(tone, 0.80 + luck * 0.45 + own.x * 0.35 - vein, inside);
        tilt = mix(tilt, vec2f(luck - 0.5, fract(luck * 7.0) - 0.5) + own * 0.5, inside);
    }
    let broad = noise(s.world * 0.9) * 0.4 + 0.8;
    // 햇빛을 받는 잎은 노랗게, 그늘의 잎은 푸르게 기운다.
    let lit = mix(0.95, tone, near) * broad;
    let hue = mix(vec3f(0.80, 0.94, 1.10), vec3f(1.14, 1.05, 0.82), smoothstep(0.6, 1.25, lit));
    let under = mix(0.58, 1.12, smoothstep(-0.8, 0.6, normal.y));
    return Ground(color * lit * hue * under, normalize(normal + vec3f(tilt.x, 0.0, tilt.y) * 0.55 * near), 0.0, 0.05);
}

// 칸의 귀퉁이마다 다른 0~1. `random`은 끝자리의 오차로 0과 1이 뒤집혀, 기울기로 쓰면 물결이 칸의 경계에서 드물게 끊긴다.
fn dice(cell: vec3f) -> f32 {
    let p = vec3u(vec3i(cell));
    var h = (p.x * 0x8da6b343u) ^ (p.y * 0xd8163841u) ^ (p.z * 0xcb1ab31fu);
    h = (h ^ (h >> 13u)) * 0x5bd1e995u;
    return f32((h ^ (h >> 15u)) & 0xffffu) / 65535.0;
}

// `noise`의 높이(x)와, 그 높이가 x와 z로 기운 정도(y, z).
fn ripple(p: vec3f) -> vec3f {
    let cell = floor(p) + 200.0;
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2f(0.0, 1.0);
    let a = mix(dice(cell), dice(cell + e.xyx), u.y);
    let b = mix(dice(cell + e.yxx), dice(cell + e.yyx), u.y);
    let c = mix(dice(cell + e.xxy), dice(cell + e.xyy), u.y);
    let d = mix(dice(cell + e.yxy), dice(cell + e.yyy), u.y);
    let du = 6.0 * f * (1.0 - f);
    return vec3f(mix(mix(a, b, u.x), mix(c, d, u.x), u.z), mix(b - a, d - c, u.z) * du.x, mix(c - a, d - b, u.x) * du.z);
}

// 떨어지는 물과 고인 물. 떨어지는 면은 줄기가 아래로 흐르고, 고인 면은 물결이 둘레의 빛을 깨뜨려 비춘다.
fn water(in: Varying, normal: vec3f, view: vec3f) -> vec3f {
    let time = scene.eye.w;
    let p = in.world;
    let dark = in.color.rgb * vec3f(0.30, 0.52, 0.66);
    let foam = vec3f(0.84, 0.96, 0.98);
    if (abs(normal.y) < 0.5) {
        let across = p.x + p.z;
        let fall = p.y + time * 5.0;
        let broad = noise(vec3f(across * 3.4, fall * 0.40, 1.0));
        let fine = noise(vec3f(across * 13.0, fall * 0.75, 5.0));
        let streak = broad * 0.55 + fine * 0.45;
        var color = mix(dark, in.color.rgb * 1.15, smoothstep(0.25, 0.75, streak));
        color = mix(color, foam, smoothstep(0.62, 0.80, streak) * 0.65);
        // 넘어서는 턱에서는 하얗게 부서진다.
        return mix(color, foam, smoothstep(0.9, 0.0, in.depth + (fine - 0.5) * 0.7) * 0.75);
    }
    // 큰 물결 위에 잔물결을 얹는다. 먼 잔물결은 한 점보다 작아 반짝이므로 거둔다.
    let near = smoothstep(50.0, 12.0, distance(p, scene.eye.xyz));
    let broad = ripple(vec3f(p.x * 0.7, time * 0.30, p.z * 0.7 - time * 0.35));
    // 잔물결은 비스듬히 돌려 잡음의 네모난 칸이 드러나지 않게 한다.
    let q = turned(p.xz, 0.9) * 2.3 + broad.yz * 0.25 - time * vec2f(0.25, 0.5);
    let fine = ripple(vec3f(q.x, time * 0.7 + 9.0, q.y));
    var slope = broad.yz * 0.11 + turned(fine.yz, -0.9) * 0.10 * near;
    // 분수처럼 좁은 물에는 위의 두 물결이 한둘밖에 들지 않아 판으로 보인다. 그런 물에만 더 잘게 인다.
    let small = smoothstep(3.0, 2.0, in.half.x) * near;
    if (small > 0.0) {
        let tiny = turned(p.xz, 2.2) * 7.0 + fine.yz * 1.6 + broad.yz * 1.2 + time * vec2f(0.9, 0.4);
        slope += turned(ripple(vec3f(tiny.x, time * 1.1 + 31.0, tiny.y)).yz, -2.2) * 0.26 * small;
    }
    let up = normalize(vec3f(-slope.x, 1.0, -slope.y));
    let mirror = reflect(view, up);
    let edge = 0.04 + 0.96 * pow(1.0 - max(dot(-view, up), 0.0), 4.0);
    // 깊은 곳은 검게 가라앉고, 물마루는 빛을 머금는다.
    let wide = noise(vec3f(p.x * 0.30, time * 0.10 + 20.0, p.z * 0.30 - time * 0.12));
    var color = mix(dark * 0.55, in.color.rgb * 0.80, smoothstep(0.30, 0.80, wide * 0.55 + broad.x * 0.45));
    let crest = fine.x * 0.6 + broad.x * 0.4;
    color += in.color.rgb * smoothstep(0.55, 0.95, crest) * 0.45;
    // 거품은 물마루에만 짧은 조각으로 부서진다. 두 물결이 만나는 금을 따라가면 고리로 이어져 그린 무늬가 된다.
    let patchy = smoothstep(0.45, 0.80, wide) * smoothstep(0.52, 0.72, crest);
    if (patchy > 0.0) {
        color += foam * smoothstep(0.45, 0.80, noise(vec3f(q.x * 2.2, time * 0.8, q.y * 5.0))) * patchy * 0.30;
    }
    // 위에서 내려다보면 비치는 것이 없으므로, 빛 쪽으로 기운 비탈을 물빛과 상관없이 밝혀 결을 남긴다.
    color += vec3f(0.45, 0.78, 0.90) * min(scene.key.rgb, vec3f(1.0)) * smoothstep(-0.07 * small, 0.14, -dot(slope, scene.sun.xz)) * 0.12;
    color = mix(color, surrounds(vec3f(mirror.x, abs(mirror.y), mirror.z)), edge * 0.6);
    // 달빛과 촛불이 물결마다 부서져 맺힌다.
    let moon = pow(max(dot(mirror, scene.sun.xyz), 0.0), 160.0) + 0.07 * pow(max(dot(mirror, scene.sun.xyz), 0.0), 10.0);
    let flame = min(candles(p, up, mirror, 1.0).spark, vec3f(0.35)) * smoothstep(0.45, 0.70, fine.x);
    return color + min(scene.key.rgb, vec3f(1.0)) * moon * 0.5 + flame;
}

// 납줄로 이은 색유리. 조각마다 밝기가 다르고 위가 더 밝다.
fn glazed(in: Varying) -> vec3f {
    // 바닥에 깔린 유리는 위에서 본 자리로 나눈다.
    let q = select(vec2f(select(in.world.x, in.world.z, abs(in.normal.x) > 0.7), in.world.y), in.world.xz, abs(in.normal.y) > 0.7) * 1.25;
    let p = vec2f(q.x + q.y * 0.62, q.x - q.y * 0.62);
    let cell = floor(p);
    let luck = random(vec3f(cell, 2.0));
    let f = abs(fract(p) - 0.5);
    let lead = smoothstep(0.455, 0.485, max(f.x, f.y));
    let swirl = noise(in.world * 2.6 + luck * 9.0);
    var color = in.color.rgb * (0.50 + luck * 0.32 + swirl * 0.30);
    color = mix(color, in.color.rgb * vec3f(0.55, 0.62, 1.0), step(0.78, fract(luck * 5.0)) * 0.6);
    // 조각의 왼쪽 위에 맺힌 빛
    let e = fract(p);
    color += vec3f(0.16, 0.16, 0.14) * smoothstep(0.62, 0.95, e.x) * smoothstep(0.30, 0.05, e.y);
    return mix(color, vec3f(0.055, 0.045, 0.085), lead);
}

// 납틀에 끼운 헌 유리. 조각의 빛깔은 정점에 있다. 때는 넓은 얼룩과 빗물 자국 두 겹이고, 달을 마주 보면 유리가 달빛을 머금는다. a는 뒤를 가리는 정도다.
fn leaded(in: Varying, normal: vec3f, view: vec3f) -> vec4f {
    let broad = noise(in.world * 0.85 + 3.0);
    let streak = noise(in.world * vec3f(6.5, 0.9, 6.5));
    let fine = noise(in.world * 11.0);
    let grime = smoothstep(0.42, 0.88, broad * 0.62 + streak * 0.42);
    let toward = pow(max(dot(view, scene.sun.xyz), 0.0), 5.0);
    // 불어 만든 유리의 물결
    let ripple = noise(in.world * 3.4 + vec3f(0.0, view.y, 0.0) * 1.5);
    var color = in.color.rgb * (0.44 + 0.62 * toward + 0.34 * ripple) * (1.0 - 0.62 * grime) * (0.86 + 0.28 * fine);
    let bent = normalize(normal + (vec3f(ripple, noise(in.world * 3.4 + 7.0), broad) - 0.5) * 0.22);
    color += min(scene.key.rgb, vec3f(1.0)) * pow(max(dot(reflect(view, bent), scene.sun.xyz), 0.0), 90.0) * 0.35 * (1.0 - grime);
    return vec4f(color, mix(in.color.a, 1.0, grime * 0.8));
}

// 방울만 지나는 유리벽. 가운데는 거의 비어 너머가 또렷하고, 가장자리와 빗겨 흐르는 윤기로 유리임을 안다. a는 짙기다.
fn barrier(in: Varying, view: vec3f) -> vec4f {
    let gap = in.half.xy - abs(in.local.xy);
    let rim = smoothstep(0.35, 0.0, min(gap.x, gap.y));
    // 보는 쪽이 바뀌면 윤기가 유리를 따라 미끄러진다.
    let slide = fract((in.local.x * 0.8 + in.local.y * 0.6 + dot(view, in.across) * 5.0) / 7.0);
    let sheen = smoothstep(0.0, 0.05, slide) * smoothstep(0.20, 0.14, slide) + 0.6 * smoothstep(0.24, 0.26, slide) * smoothstep(0.31, 0.28, slide);
    let shine = sheen * (0.6 + 0.4 * noise(in.local * 0.8));
    return vec4f(mix(in.color.rgb, vec3f(0.80, 0.92, 1.0), shine * 0.7), 0.025 + 0.20 * rim * rim + 0.10 * shine);
}

// 금과 놋쇠처럼 노랗고 진한 색은 금속으로 본다.
fn metal(color: vec3f) -> f32 {
    let high = max(color.r, 0.001);
    return smoothstep(0.55, 0.85, 1.0 - color.b / high) * smoothstep(0.36, 0.48, color.g / high) * smoothstep(0.98, 0.85, color.g / high) * smoothstep(0.25, 0.5, high);
}

// `p`에서 `d`쪽을 보면 달빛이 드는 창이 있는지. 창틀과 살의 그림자까지 진다. 창의 자리는 `hall::mood`가 적고, `blur`(m)만큼 흐리게 읽는다.
fn panes(p: vec3f, d: vec3f, blur: f32) -> f32 {
    let kind = u32(scene.key.w);
    if (kind == 0u) {
        return 1.0;
    }
    let a = scene.panes[0];
    let b = scene.panes[1];
    if (kind == 2u) {
        let t = (a.z - p.y) / max(d.y, 0.01);
        if (d.y <= 0.0) {
            return 0.0;
        }
        let q = p.xz + d.xz * max(t, 0.0) - a.xy;
        let spoke = smoothstep(0.10, 0.35, abs(fract(atan2(q.y, q.x) / TAU * 12.0) - 0.5) * length(q) * 0.52);
        return smoothstep(a.w + 0.6, a.w - 0.6, length(q)) * mix(0.35, 1.0, spoke);
    }
    let east = kind == 3u;
    let t = select(a.x - p.z, a.x - p.x, east) / select(min(d.z, -0.001), max(d.x, 0.001), east);
    if (t < 0.0) {
        return 0.0;
    }
    let hit = p + d * t;
    let along = select(hit.x, hit.z, east);
    // 벽이 끝난 곳까지 창이 되풀이되면 방 밖의 허공에 빛줄기가 선다.
    if (along < scene.haze.y || along > scene.haze.z) {
        return 0.0;
    }
    let x = (fract((along - a.y) / a.z) - 0.5) * a.z;
    var y = hit.y;
    if (b.w > 0.0) {
        y -= floor((hit.y - b.x) / b.w) * b.w;
    }
    let soft = 0.03 + 0.015 * t + blur;
    let wide = a.w * (1.0 - pow(clamp((y - b.y) / (b.z - b.y), 0.0, 1.0), 1.6));
    let bars = smoothstep(0.03, 0.03 + soft, abs(x)) * smoothstep(0.02, 0.02 + soft, abs(fract(y / 1.1) - 0.5) * 1.1);
    return smoothstep(wide + soft, wide - soft, abs(x)) * smoothstep(b.x - soft, b.x + soft, y) * smoothstep(b.z + soft, b.z - soft, y) * bars
        * step(b.x, hit.y) * step(hit.y, scene.low.w);
}

// 가까운 촛불들이 비추는 빛. `lit`은 면에 고루 닿는 빛, `spark`는 번들거리는 면에 맺힌 불꽃이다.
struct Candles {
    lit: vec3f,
    spark: vec3f,
}

fn candles(at: vec3f, normal: vec3f, mirror: vec3f, gloss: f32) -> Candles {
    var sum = Candles(vec3f(0.0), vec3f(0.0));
    for (var i = 0u; i < u32(scene.misc.z); i++) {
        let place = scene.lamps[i * 2u];
        let to = place.xyz - at;
        let far = dot(to, to);
        let part = far / (place.w * place.w);
        if (part >= 1.0) {
            continue;
        }
        let glow = scene.lamps[i * 2u + 1u];
        let way = to / sqrt(far + 0.0001);
        let near = (1.0 - part * part) * (1.0 - part * part) / (far + 1.0);
        let light = glow.rgb * near * (1.0 - scene.misc.w + scene.misc.w * sin(scene.eye.w * 9.0 + glow.w));
        sum.lit += light * clamp((dot(normal, way) + 0.3) / 1.3, 0.0, 1.0);
        if (gloss > 0.2) {
            // 겨우 젖은 데서 뚝 끊기면 벽에 금가루가 앉은 듯하다.
            // 고인 물은 거울이라 불꽃이 제 크기로 작게 맺힌다. 넓게 번지면 땅에 불덩이가 굴러다니는 듯하다.
            let sharp = mix(90.0, 1400.0, smoothstep(0.80, 0.90, gloss));
            sum.spark += light * pow(max(dot(mirror, way), 0.0), sharp) * 6.0 * min((gloss - 0.2) * 12.0, 1.0);
        }
    }
    return sum;
}

// 1은 햇빛, 0은 그림자.
fn sunlight(world: vec3f, normal: vec3f) -> f32 {
    let p = scene.sun_view_proj * vec4f(world + normal * 0.08, 1.0);
    let uv = p.xy * vec2f(0.5, -0.5) + 0.5;
    var lit = 0.0;
    for (var x = -1; x <= 1; x++) {
        for (var y = -1; y <= 1; y++) {
            let offset = vec2f(f32(x), f32(y)) / vec2f(textureDimensions(shadow_map));
            lit += textureSampleCompareLevel(shadow_map, shadow_sampler, uv + offset, p.z);
        }
    }
    // 그림자를 그리는 범위의 가장자리에서 서서히 사라진다.
    let edge = max(abs(p.x), abs(p.y));
    return mix(lit / 9.0, 1.0, smoothstep(0.85, 1.0, edge));
}

fn crystal(in: Varying, normal: vec3f, view: vec3f) -> vec3f {
    let edge = pow(1.0 - abs(dot(normal, view)), 2.0);
    // 안에서 빛의 띠가 올라간다.
    let band = pow(0.5 + 0.5 * sin(in.world.y * 1.6 - scene.eye.w * 2.4 + in.world.x * 0.8), 6.0);
    let glint = pow(max(dot(reflect(view, normal), scene.sun.xyz), 0.0), 40.0);
    // 맑은 결정은 꺾여 들어온 둘레의 빛을 제 빛깔로 비추고, 속에 간 금이 보는 쪽에 따라 번득인다.
    let into = refract(view, normal, 0.65);
    let deep = in.local + into * 0.16;
    let flaw = shards(vec2f(deep.x + deep.z * 0.6, deep.y - deep.z * 0.4) * vec2f(5.0, 3.0));
    let tone = in.color.rgb / max(max(in.color.r, max(in.color.g, in.color.b)), 0.1);
    let through = surrounds(into + vec3f(0.0, (flaw.y - 0.5) * 0.9, 0.0)) * (0.35 + 0.9 * tone);
    let vein = smoothstep(0.05, 0.0, flaw.x) * (0.3 + 0.7 * pow(0.5 + 0.5 * sin(flaw.y * 40.0 + dot(view, vec3f(9.0, 5.0, 7.0))), 3.0));
    if (in.form == FACET) {
        let flow = pow(0.5 + 0.5 * sin(deep.y * 2.4 - scene.eye.w * 1.7 + deep.x), 8.0);
        // 금은 1cm라 멀리서는 화소보다 가늘어 점선으로 끊긴다. 그 전에 거둔다.
        let thin = smoothstep(9.0, 4.0, distance(in.world, scene.eye.xyz));
        // 속의 조각마다 밝기가 달라 깊이가 보이고, 면마다 둘레가 다르게 비친다.
        return in.color.rgb * (0.50 + 0.55 * flaw.y + 0.30 * flow) + through * 0.16 + in.color.rgb * vein * thin * 0.9
            + surrounds(reflect(view, normal)) * (0.10 + edge * 0.7) + glint * 0.9;
    }
    return in.color.rgb * (0.30 + 0.22 * band + 0.30 * flaw.y) + through * 0.42 + mix(tone, vec3f(1.0), 0.6) * vein * 0.45
        + surrounds(reflect(view, normal)) * edge * 0.9 + glint * 1.6;
}

// 점에서 가장 가까운 금까지의 거리와, 그 조각의 번호. 금은 곧은 토막으로 이어진다.
fn shards(p: vec2f) -> vec2f {
    let cell = floor(p);
    var near = vec2f(9.0);
    var luck = 0.0;
    for (var i = 0; i < 9; i++) {
        let c = cell + vec2f(f32(i % 3) - 1.0, f32(i / 3) - 1.0);
        let r = random(vec3f(c + 200.0, 7.0));
        let far = distance(p, c + vec2f(0.15 + 0.7 * r, 0.15 + 0.7 * fract(r * 57.0)));
        if (far < near.x) {
            near = vec2f(far, near.x);
            luck = r;
        } else {
            near.y = min(near.y, far);
        }
    }
    return vec2f(near.y - near.x, luck);
}

// 여기를 대시로 깨라는 표시. 부딪힌 자리에서 밝은 금이 뻗는다. 넓은 얼음에는 되풀이한다.
fn cracked(in: Varying, half: vec3f, lying: bool, ice: vec3f) -> vec3f {
    let count = max(round(half.xy / 4.5), vec2f(1.0));
    let pitch = half.xy * 2.0 / count;
    let grid = in.local.xy / pitch + 0.5 * count;
    var hit = (fract(grid) - 0.5) * pitch;
    var row = floor(grid.y);
    if (!lying && half.y > 2.6) {
        // 중간 단에서 만나는 높은 벽도 있어 위로 되풀이한다.
        let high = (in.local.y + half.y - 2.3) / 6.0 + 0.5;
        hit.y = (fract(high) - 0.5) * 6.0;
        row = floor(high);
    }
    // 얼음마다, 칸마다 다르게 깨진다. 얼음의 자리는 점마다 조금씩 어긋나므로 어림잡아 쓴다.
    let middle = in.world - in.across * in.local.x - in.rise * in.local.y - cross(in.across, in.rise) * in.local.z;
    let own = random(round(middle * 2.0 + 0.13) + vec3f(floor(grid.x) * 7.0, row * 5.0, 300.0));
    hit = turned(hit, own * TAU);
    let size = min(min(pitch.x, half.y * 2.0) * 0.42, 1.9) * (0.78 + 0.27 * fract(own * 37.0));
    let far = length(hit) / size;
    var crack = 0.0;
    for (var i = 0; i < 11; i++) {
        let luck = random(vec3f(f32(i) + 3.0, 5.0, 9.0 + own * 50.0));
        let turn = (f32(i) + luck * 0.8) * TAU / 11.0;
        let way = vec2f(cos(turn), sin(turn));
        let long = 0.40 + 0.60 * fract(luck * 17.0);
        // 뻗다가 두 번 꺾인다.
        let kink = (abs(fract(far * 1.6 + luck) - 0.5) - 0.25) * 0.34 * far;
        let off = abs(dot(hit / size, vec2f(-way.y, way.x)) + kink);
        let wide = 0.020 * max(1.0 - far / long, 0.0);
        crack = max(crack, smoothstep(wide + 0.010, wide, off) * step(0.0, dot(hit, way)) * step(far, long));
    }
    // 뻗은 금 사이를 거미줄처럼 잇는 짧은 금
    let slice = (atan2(hit.y, hit.x) / TAU + 0.5) * 11.0;
    for (var i = 1; i < 4; i++) {
        let web = f32(i) * 0.19 + 0.05 * (random(vec3f(floor(slice), f32(i), 3.0 + own * 50.0)) - 0.5) + 0.03 * abs(fract(slice) - 0.5);
        crack = max(crack, smoothstep(0.016, 0.006, abs(far - web)) * step(0.35, random(vec3f(floor(slice), f32(i), 8.0 + own * 50.0))) * 0.8);
    }
    let lit = ice + vec3f(0.12, 0.28, 0.36) * smoothstep(1.0, 0.0, far) * (0.8 + 0.2 * sin(scene.eye.w * 2.4));
    return mix(lit, vec3f(0.78, 0.96, 1.0), max(crack, smoothstep(0.08, 0.04, far)) * select(0.0, 1.0, abs(in.side.z) * half.z > 0.25));
}

// 얼음. 색 자리에는 크기의 절반이 들어 있다. 대시로 깨는 것(FROZEN)에만 깨라는 표시가 있다.
fn frozen(in: Varying, normal: vec3f, view: vec3f) -> vec3f {
    let half = in.color.rgb;
    let p = in.local.xy;
    let lying = abs(normal.y) > 0.5;
    // 속의 무늬는 보는 쪽에 따라 밀려 두께가 느껴진다.
    let into = in.world + (view - normal * dot(view, normal)) * 0.9;
    let cloud = noise(in.world * 0.45) * 0.6 + noise(into * 1.3) * 0.4;
    // 가로세로로 고른 칸이 보이지 않게 자리를 휘고 눕힌다.
    let seed = in.world.x * 0.73 + in.world.z * 0.68;
    let bent = vec2f(seed, select(in.world.y, in.world.z * 0.73 - in.world.x * 0.68, lying));
    let warp = vec2f(noise(in.world * 0.6), noise(in.world * 0.6 + 40.0)) * 0.7;
    let big = shards(bent * vec2f(0.42, 0.27) + warp);
    let inner = shards(bent * vec2f(0.9, 0.6) + warp * 1.7 + into.xy * 0.2 + 31.0);
    var color = mix(vec3f(0.018, 0.052, 0.088), vec3f(0.095, 0.195, 0.270), smoothstep(0.25, 0.8, cloud));
    color *= 0.86 + 0.28 * big.y;
    let some = smoothstep(0.42, 0.62, noise(in.world * 0.8 + 11.0));
    color += vec3f(0.24, 0.34, 0.38) * smoothstep(0.035, 0.0, big.x) * some;
    color += vec3f(0.06, 0.10, 0.12) * smoothstep(0.05, 0.0, inner.x) * (1.0 - some * 0.6);
    // 바닥과 벽에 닿는 가장자리에는 서리가 엉겨 있다.
    let edge = half.xy - abs(p);
    let rough = noise(in.world * 2.2) * 0.7 + noise(in.world * 7.0) * 0.3;
    let reach = min(0.9, min(half.x, half.y) * 0.45);
    // 나란한 얼음은 따로 깨지므로 옆 가장자리에도 서리를 남기되 좁게 둔다.
    var frost = smoothstep(reach, 0.0, min(edge.x * select(3.0, 1.0, lying), edge.y) + (rough - 0.5) * reach);
    if (abs(in.side.z) * half.z < 0.25) {
        frost = 0.6 + 0.3 * rough;
    }
    color = mix(color, vec3f(0.42, 0.54, 0.60) * (0.7 + 0.5 * rough), frost * 0.85);
    if (in.form == FROZEN) {
        color = cracked(in, half, lying, color);
    }
    let glint = pow(max(dot(reflect(view, normalize(normal + (vec3f(big.y, inner.y, some) - 0.5) * 0.5)), scene.sun.xyz), 0.0), 24.0);
    return color * (0.9 + 0.35 * max(dot(normal, scene.sun.xyz), 0.0)) + vec3f(0.25, 0.32, 0.36) * glint + vec3f(0.10, 0.16, 0.19) * pow(1.0 - abs(dot(normal, view)), 3.0);
}

fn progress(form: u32) -> f32 {
    return f32(form >> 16u) / 65535.0;
}

fn hero_color(in: Varying, color: vec3f, normal: vec3f) -> vec3f {
    // 동물은 얼굴에 가릴 살이 없다.
    let kid = (in.form >> 4u & 3u) == 0u;
    let p = in.local;
    // 받은 모형은 머리가 살짝 오른쪽에 있다.
    let face = f32(kid) * smoothstep(0.10, 0.085, abs(p.x - 0.03)) * smoothstep(0.735, 0.75, p.y) * smoothstep(0.89, 0.875, p.y) * smoothstep(0.0, -0.02, p.z);
    // 새는 바탕이 밝아서 그대로 물들이면 색이 뜬다.
    let bright = select(1.25, 0.72, (in.form >> 4u & 3u) == 2u);
    return dressed(color, in.form & 15u, p, normal, face, bright);
}

// 옷의 빛나는 곳과, 갈아입는 동안 몸을 훑고 올라가는 빛.
fn hero_light(in: Varying, lit: vec3f, normal: vec3f, view: vec3f) -> vec3f {
    let element = in.form & 15u;
    let edge = 1.0 - abs(dot(normal, view));
    var color = lit;
    if (element != 0u) {
        let rim = select(ramp(element, 0.62) * 0.75, srgb(255.0, 184.0, 72.0) * 1.1, element == EARTH);
        color += rim * pow(edge, 2.6);
    } else {
        // 검은 옷이 어두운 돌벽과 소품에 묻히지 않게 윤곽을 달빛처럼 두른다.
        // 멀리서 옆으로 볼 때는 몸이 작아 윤곽만으로는 모자라므로 더 굵고 밝게 두른다. 옷이 희게 뜨면 두 사람이 같아 보이므로 저마다의 빛깔(hud.rs의 `COLORS`)을 쓴다.
        // 산골 마을은 바위도 벽도 옷과 같은 잿빛이라 더 가까이에서부터 두른다.
        // 모형 성에서 거인으로 비친 짝(14째 자리)은 멀어도 커서 두르지 않는다.
        let far = select(smoothstep(select(11.0, 6.0, skied()), select(18.0, 13.0, skied()), distance(in.world, scene.eye.xyz)), 0.0, (in.form >> 13u & 1u) == 1u) * select(1.0, scene.air[6].w, skied());
        // 1P의 주황은 이 마을의 나무벽과 같은 빛깔이라 칼날 같은 은빛으로 바꾼다.
        let own = select(select(srgb(232.0, 161.0, 58.0), srgb(205.0, 222.0, 240.0), skied()), srgb(98.0, 180.0, 220.0), (in.form >> 12u & 1u) == 1u);
        let rim = select(vec3f(0.55, 0.68, 0.80) * 0.6, scene.air[6].rgb * (0.75 + 0.5 * normal.y), skied());
        color = color * (1.0 + 0.35 * far) + rim * pow(edge, 2.2) * (1.0 - far) + own * far * 1.8 * pow(edge, 1.6);
    }
    if (element == FIRE) {
        // 옷 솔기를 따라 달아오른 금이 간다.
        let vein = abs(noise(in.local * 6.5) - noise(in.local * 6.5 + 7.0));
        let beat = 0.65 + 0.35 * sin(scene.eye.w * 3.0 + in.local.y * 5.0);
        color += ramp(FIRE, 0.75) * smoothstep(0.05, 0.0, vein) * beat * smoothstep(0.45, 0.25, in.local.y) * 1.1;
    }
    let part = progress(in.form);
    if (part == 0.0) {
        return color;
    }
    let kind = in.form >> 4u & 3u;
    let tall = select(select(1.5, 1.8, kind == 2u), 1.25, kind == 1u);
    let height = (in.local.y + 0.5) / tall + (noise(in.local * 6.0) - 0.5) * 0.14;
    let after = part > 0.5;
    let sweep = select(smoothstep(0.08, 0.40, part), smoothstep(0.52, 0.80, part), after) * 1.3 - 0.12;
    let glowing = (height < sweep) != after;
    let light = in.form >> 8u & 15u;
    if (glowing) {
        // 몸이 숯처럼 검게 타고, 갈라진 금에서 원소의 빛이 샌다.
        let flow = noise(in.local * vec3f(5.0, 3.0, 5.0) - vec3f(0.0, part * 14.0, 0.0));
        let vein = abs(noise(in.local * 7.5) - noise(in.local * 7.5 + 7.0));
        let hot = smoothstep(0.075, 0.0, vein) * (0.7 + 0.8 * flow) + edge * edge * (0.35 + 0.7 * flow);
        color = lit * 0.10 + ember(dire(light, 0.66), hot * 1.15);
    }
    return mix(color, dire(light, 0.86) * 1.3, smoothstep(0.045, 0.0, abs(height - sweep)));
}

// 색은 알파를 미리 곱한 값이다. 알파가 작을수록 더해지는 빛에 가깝다.
fn beam(color: vec3f, strength: f32, cover: f32) -> vec4f {
    let s = clamp(strength, 0.0, 1.0);
    // 진한 심지는 밝기 1을 넘겨 빛이 번지게 한다.
    return vec4f(color * s * (1.0 + 0.9 * s * s), s * cover);
}

fn segment(p: vec2f, a: vec2f, b: vec2f) -> f32 {
    let along = b - a;
    return length(p - a - along * clamp(dot(p - a, along) / dot(along, along), 0.0, 1.0));
}

// 꼭짓점이 `count`개인 별을 이루는 선까지의 거리. `skip`칸 건너의 꼭짓점을 잇는다.
fn star(p: vec2f, count: f32, skip: f32, radius: f32) -> f32 {
    var near = 9.0;
    for (var i = 0.0; i < count; i += 1.0) {
        let a = i / count * TAU;
        let b = (i + skip) / count * TAU;
        near = min(near, segment(p, vec2f(cos(a), sin(a)) * radius, vec2f(cos(b), sin(b)) * radius));
    }
    return near;
}

fn turned(p: vec2f, by: f32) -> vec2f {
    return vec2f(p.x * cos(by) - p.y * sin(by), p.x * sin(by) + p.y * cos(by));
}

fn rune(q: vec2f, element: u32, part: f32) -> f32 {
    let far = length(q);
    let line = 0.016;
    var ink = smoothstep(line, 0.0, abs(far - 0.94)) + smoothstep(line * 0.7, 0.0, abs(far - 0.87)) + smoothstep(line, 0.0, abs(far - 0.60));
    // 두 고리 사이의 글자.
    let p = turned(q, part * 2.6);
    let slot = (atan2(p.y, p.x) / TAU + 0.5) * 18.0;
    let glyph = vec2f((fract(slot) - 0.5) * 0.26, far - 0.735);
    let kind = random(vec3f(floor(slot), 3.0, 1.0));
    var mark = min(abs(length(glyph) - 0.045), segment(glyph, vec2f(0.0, -0.075), vec2f(0.0, 0.075)));
    if (kind > 0.66) {
        mark = min(segment(glyph, vec2f(-0.05, -0.07), vec2f(0.05, 0.0)), segment(glyph, vec2f(0.05, 0.0), vec2f(-0.05, 0.07)));
    } else if (kind > 0.33) {
        mark = min(segment(glyph, vec2f(-0.05, -0.06), vec2f(0.05, -0.06)), segment(glyph, vec2f(0.0, -0.06), vec2f(0.0, 0.07)));
    }
    ink += smoothstep(line, 0.0, mark);
    // 가운데 별은 원소마다 다르다.
    let c = turned(q, -part * 3.4);
    var sign = 0.0;
    switch (element) {
        case EARTH: { sign = min(star(c, 8.0, 2.0, 0.58), star(c, 4.0, 1.0, 0.34)); }
        case WIND: {
            let arm = fract((atan2(c.y, c.x) / TAU + 0.5) * 3.0 + far * 1.9) - 0.5;
            sign = abs(arm) * far * 1.6 + max(far - 0.58, 0.0);
        }
        case FIRE: { sign = min(star(c, 6.0, 2.0, 0.58), star(turned(c, 0.52), 3.0, 1.0, 0.30)); }
        case WATER: { sign = min(abs(far - 0.42 - 0.07 * sin(atan2(c.y, c.x) * 6.0)), abs(far - 0.24 - 0.05 * sin(atan2(c.y, c.x) * 5.0 + 2.0))); }
        default: { sign = star(c, 5.0, 2.0, 0.58); }
    }
    ink += smoothstep(line * 1.1, 0.0, sign);
    return ink + smoothstep(1.0, 0.0, far) * 0.16 + smoothstep(0.09, 0.0, abs(far - 0.94)) * 0.3;
}

// 태워서 찍은 불의 한 무더기. 어디서 보아도 눈을 향해 서고, 밑동은 둥글게 스러져 잘린 데가 없다.
fn bonfire(q: vec2f, seed: f32, power: f32, dx: vec2f, dy: vec2f) -> vec4f {
    let uv = vec2f(0.5 + select(-q.x, q.x, seed > 0.5) * 0.36, 0.27 - q.y * 0.27);
    // 밑동은 뜨거워 밝고 끝은 식어 붉다.
    let strength = power * mix(1.7, 0.8, q.y * 0.5 + 0.5);
    let body = smoothstep(1.0, 0.45, length(vec2f(q.x, max(-q.y, 0.0) * 1.35))) * smoothstep(1.0, 0.55, q.y);
    return blaze(uv, 0u, 64u, seed, vec2f(dx.x, -dx.y) * vec2f(0.72, 0.54), vec2f(dy.x, -dy.y) * vec2f(0.72, 0.54), body * strength);
}

// 작은 그림. 0은 빛무리, 1은 불티, 2는 잎, 3은 깃털, 4는 불꽃, 5는 물방울, 7은 회오리, 8은 겨눈 자리의 낙인이다.
// 9는 터지는 방울, 10은 부딪친 섬광, 11은 먼지, 13은 튀는 물이다. 이 넷은 `part`를 따라 퍼진다. 14는 타는 불이다.
fn sprite(q: vec2f, kind: u32, element: u32, seed: f32, part: f32, strength: f32, dx: vec2f, dy: vec2f) -> vec4f {
    let far = length(q);
    let angle = atan2(q.y, q.x) / TAU + 0.5;
    switch (kind) {
        // 등불의 빛무리는 제 색 그대로 둔다.
        case 0u: { return beam(select(dire(element, 0.52), ramp(element, 0.42), element == TINT), pow(max(1.0 - far, 0.0), 2.0) * strength, 0.4); }
        case 1u: {
            // 떠다니며 꺼질 듯 깜박이는 불티.
            let own = tint.x * 17.0 + tint.z * 31.0 + seed * 40.0;
            let p = turned(q, own + scene.eye.w * 0.6) * vec2f(1.0, 1.9);
            let beat = 0.62 + 0.38 * sin(scene.eye.w * (7.0 + seed * 6.0) + own);
            let core = exp(-dot(p, p) * 70.0);
            let halo = pow(max(1.0 - far, 0.0), 3.0) * exp(-far * 3.0);
            return vec4f(dire(element, 0.60) * halo * 0.75 + mix(dire(element, 0.90), vec3f(1.0), 0.2) * core * 2.4, clamp(core + halo * 0.3, 0.0, 1.0)) * beat * min(strength, 1.0);
        }
        case 2u, 3u: {
            let y = q.y * 0.5 + 0.5;
            let wide = sin(pow(y, select(0.75, 1.3, kind == 3u)) * 3.1416) * select(0.42, 0.27, kind == 3u);
            var inside = smoothstep(wide, wide - 0.08, abs(q.x - q.y * q.y * 0.15));
            var color = mix(srgb(40.0, 42.0, 22.0), srgb(126.0, 108.0, 54.0), y);
            if (kind == 3u) {
                inside *= 1.0 - 0.6 * smoothstep(0.75, 0.95, fract((abs(q.x) * 1.6 - q.y) * 4.0));
                color = mix(srgb(46.0, 58.0, 60.0), srgb(168.0, 186.0, 182.0), y);
            }
            // 잎과 깃털은 빛이 아니라서 번지지 않는다.
            let s = clamp(inside * strength, 0.0, 1.0);
            return vec4f(color * (1.0 - 0.45 * smoothstep(0.05, 0.0, abs(q.x - q.y * q.y * 0.15))), 1.0) * s;
        }
        case 4u: { return bonfire(q, seed, strength * 0.42, dx, dy); }
        case 5u: {
            // 맑은 물은 속이 어둡고 가장자리와 맺힌 빛만 밝다.
            let p = vec2f(q.x, q.y + 0.25);
            let wide = 0.55 * sqrt(clamp(1.0 - max(q.y + 0.1, 0.0) / 0.95, 0.0, 1.0));
            let d = select(length(p) / 0.55, abs(q.x) / max(wide * (1.0 - max(q.y, 0.0) * 0.8), 0.01), q.y > -0.25);
            let inside = smoothstep(1.0, 0.88, d);
            let shine = smoothstep(0.16, 0.05, length(p - vec2f(-0.18, 0.12)));
            let low = smoothstep(0.30, 0.0, abs(length(p - vec2f(0.04, 0.0)) - 0.36)) * smoothstep(0.0, -0.3, p.y);
            let color = mix(vec3f(0.012, 0.050, 0.085), vec3f(0.16, 0.36, 0.46), d * d * d) + vec3f(0.10, 0.22, 0.28) * low + vec3f(0.85, 0.95, 1.0) * shine;
            return vec4f(color, 0.82) * inside * min(strength, 1.0);
        }
        case 8u: {
            // 겨눈 자리에 타는 낙인. 끊긴 두 겹의 고리가 엇갈려 돌고, 밝은 벽 앞에서도 읽히게 검은 연기가 받친다.
            let time = scene.eye.w;
            let bite = noise(vec3f(q * 5.0, time * 0.8));
            let outer = smoothstep(0.050, 0.018, abs(far - 0.80 - (bite - 0.5) * 0.05)) * smoothstep(0.10, 0.16, abs(fract(angle * 3.0 + time * 0.10) - 0.5));
            let inner = smoothstep(0.036, 0.012, abs(far - 0.56 - (bite - 0.5) * 0.04)) * smoothstep(0.16, 0.22, abs(fract(angle * 4.0 - time * 0.16) - 0.5));
            let claw = smoothstep(0.040, 0.010, abs(fract(angle * 3.0 + time * 0.10) - 0.5) * far * 2.0) * smoothstep(0.42, 0.52, far) * smoothstep(0.98, 0.86, far);
            let line = max(max(outer, inner), claw);
            let smoke = smoothstep(0.26, 0.0, abs(far - 0.70)) * 0.42;
            return vec4f(ember(dire(element, 0.70), line * (1.0 + 0.8 * bite) + smoke * 0.35), clamp(max(smoke, line), 0.0, 1.0)) * min(strength, 1.0);
        }
        case 9u: {
            // 찢어지는 막은 실처럼 끊기며 퍼지고, 물방울이 앞서 튄다.
            let out = 1.0 - pow(1.0 - part, 3.0);
            let torn = noise(vec3f(q / max(far, 0.01) * 3.5, seed * 60.0 + part * 1.5));
            let rim = abs(far - (0.30 + 0.50 * out) - (torn - 0.5) * 0.12);
            let film = smoothstep(0.10 * (1.0 - part) + 0.010, 0.0, rim) * smoothstep(part * 1.1, part * 1.1 + 0.22, torn + 0.05);
            let hue = 0.5 + 0.5 * cos(TAU * (angle * 2.0 + far * 1.5 + seed + vec3f(0.0, 0.33, 0.67)));
            let slot = floor(angle * 13.0);
            let luck = random(vec3f(slot, seed * 91.0, 2.0));
            let along = 0.25 + (0.35 + 0.35 * luck) * out;
            let across = (fract(angle * 13.0) - 0.5) / 13.0 * TAU * along;
            let bead = smoothstep((0.030 + 0.030 * luck) * (1.0 - part * 0.8), 0.0, length(vec2f(across, (far - along) * 0.7)));
            let flash = pow(max(1.0 - far * 1.8, 0.0), 2.0) * smoothstep(0.35, 0.0, part) * 0.7;
            return beam(mix(vec3f(0.52, 0.62, 0.66), hue, 0.16), (film * 0.9 + bead + flash) * strength, 0.35);
        }
        case 10u: {
            // 희게 타는 섬광에서 가는 불티가 저마다의 거리까지 튀며 식는다.
            var streaks = 0.0;
            for (var i = 0; i < 2; i++) {
                let many = select(17.0, 29.0, i == 1);
                // 곧은 살이 고르게 퍼지면 폭죽이 된다. 휘고, 짧게 끊기고, 반은 튀지 않는다.
                let slot = (angle + (noise(vec3f(q * 2.6, seed * 30.0 + f32(i))) - 0.5) * 0.16) * many + seed * 7.0;
                let luck = random(vec3f(floor(slot) + 60.0, seed * 77.0, f32(i)));
                let out = (0.25 + 0.75 * luck) * (1.0 - pow(1.0 - part, 2.5));
                let along = (far - out * (0.55 + 0.3 * luck)) / max(out * (0.45 - 0.3 * luck), 0.01);
                let across = abs(fract(slot) - 0.3 - 0.4 * luck) / many * TAU * far;
                streaks += smoothstep(0.016 * (1.2 - part), 0.0, across) * smoothstep(0.0, 0.9, along) * step(along, 1.0) * (1.0 - part) * step(0.5, fract(luck * 7.0));
            }
            let smoke = smoothstep(0.80, 0.15, far + (noise(vec3f(q * 2.4, seed * 20.0 + part * 1.5)) - 0.35) * 0.9) * smoothstep(0.0, 0.25, part) * 0.34;
            let core = pow(max(1.0 - far * 1.7, 0.0), 3.0) * smoothstep(0.35, 0.0, part) * 1.5;
            let light = (mix(tint * tint, vec3f(1.0, 0.62, 0.28), 0.45) * streaks * 3.2 + mix(tint, vec3f(1.0), 0.35) * core) * strength;
            return vec4f(light + vec3f(0.020, 0.018, 0.018) * smoke, clamp(streaks + core * 0.6 + smoke, 0.0, 1.0) * strength);
        }
        case 11u: {
            // 찍은 먼지의 가운데를 오려 저마다 다른 쪽으로 굴린다.
            let p = turned(q, seed * TAU + part * 0.5) * vec2f(select(-1.0, 1.0, seed > 0.5), 1.0);
            let uv = vec2f(0.52, 0.66) + p * 0.30;
            let at = 0.42 + part * 0.45;
            let thick = once(DUST, uv, at, dx * 0.6, dy * 0.6);
            let lit = clamp(once(DUST_LIT, uv, at, dx * 0.6, dy * 0.6) * 0.75 + 0.30 * q.y, 0.0, 1.0);
            let body = smoothstep(1.0, 0.35, far + (1.0 - thick) * 0.35) * thick;
            return vec4f(tint * dusty(lit), 1.0) * body * strength * 0.8;
        }
        case 13u: {
            let uv = vec2f(select(-q.x, q.x, seed > 0.5) * 0.5 + 0.5, 0.5 - q.y * 0.5);
            let body = once(SPLASH, uv, part, dx, dy);
            return vec4f(mix(vec3f(0.30, 0.52, 0.62), vec3f(1.0, 1.06, 1.10), body), 0.9) * body * strength;
        }
        case 14u: {
            // 흰빛이면 제 불빛이고, 빛깔을 주면 그 빛깔로 탄다.
            let fire = bonfire(q, seed, strength, dx, dy);
            let heat = dot(fire.rgb, vec3f(0.5, 0.35, 0.15));
            return select(vec4f(tint * heat * 1.6 + vec3f(max(heat - 0.9, 0.0) * 0.5), fire.a), fire, all(tint > vec3f(0.99)));
        }
        default: {
            let arm = fract(atan2(q.y, q.x) / TAU + far * 1.1 - seed) - 0.5;
            let band = smoothstep(0.15, 0.0, abs(arm)) * smoothstep(1.0, 0.7, far) * smoothstep(0.05, 0.3, far);
            let torn = smoothstep(0.30, 0.65, noise(vec3f(q * 4.0, seed * 30.0)));
            return beam(dire(element, 0.34 + band * 0.30 * torn), band * (0.25 + 0.75 * torn) * strength, 0.8);
        }
    }
}

// 몸을 감고 오르는 나선 띠. `part`는 머리가 올라간 높이다. 0이면 멈추지 않고 계속 돈다.
fn ribbon(p: vec3f, element: u32, strands: f32, part: f32, strength: f32) -> vec4f {
    let y = p.y + 0.5;
    let forever = part == 0.0;
    let wind = select(1.15, 0.45, forever);
    let clock = select(part * 1.7, scene.eye.w * 0.9, forever);
    let around = fract((atan2(p.z, p.x) / TAU - y * wind + clock) * strands) - 0.5;
    let off = around / strands / wind;
    var wide = 0.044;
    if (!forever) {
        // 머리는 둥글고 꼬리는 길게 가늘어진다.
        let along = (part * 1.75 - y) / 0.85;
        wide *= smoothstep(0.0, 0.10, along) * smoothstep(1.0, 0.25, along);
    }
    let grain = noise(vec3f(p.x * 7.0, p.y * 9.0 - clock * 6.0, p.z * 7.0));
    var tone = 0.0;
    var cover = 0.7;
    switch (element) {
        // 잎이 돋은 덩굴.
        case EARTH: { wide *= 0.45 + 0.85 * abs(sin((atan2(p.z, p.x) + y * 3.0) * 7.0)); cover = 0.95; tone = -0.15; }
        // 가는 바람 여러 가닥.
        case WIND: { wide *= 1.25; tone = 0.12 - 0.3 * smoothstep(0.1, 0.5, fract(abs(off) / max(wide, 0.001) * 2.2 + 0.2)); cover = 0.5; }
        case FIRE: { wide *= 0.55 + 1.2 * grain; tone = (grain - 0.5) * 0.7; cover = 0.55; }
        case WATER: { wide *= 0.95 + 0.4 * grain; tone = 0.45 * smoothstep(0.5, 0.95, abs(off) / max(wide, 0.001)) - 0.15; }
        default: { wide *= 0.6; }
    }
    if (wide < 0.001) {
        return vec4f(0.0);
    }
    let across = abs(off) / wide;
    var inside = smoothstep(1.0, 0.72, across);
    if (element == WIND) {
        inside *= 0.35 + 0.65 * smoothstep(0.42, 0.2, abs(fract(across * 1.5) - 0.5));
    }
    // 매끈한 띠가 아니라, 해진 연기 자락의 심에서만 불씨가 탄다.
    let torn = noise(vec3f(p.x * 11.0, p.y * 15.0 - clock * 9.0, p.z * 11.0)) * 0.6 + noise(vec3f(p.x * 27.0, p.y * 31.0 - clock * 15.0, p.z * 27.0)) * 0.4;
    inside *= smoothstep(0.30, 0.62, torn);
    let color = dire(element, 0.70 - across * 0.55 + tone * 0.7 + (torn - 0.5) * 0.7);
    let halo = smoothstep(3.4, 0.6, across) * smoothstep(0.28, 0.66, torn + 0.10);
    let ends = smoothstep(0.0, 0.08, y) * smoothstep(1.0, 0.9, y);
    let solid = beam(color, inside * strength * ends, cover);
    return solid + vec4f(vec3f(0.020, 0.018, 0.020) + dire(element, 0.30) * 0.35, 0.55) * halo * (1.0 - inside) * min(strength, 1.0) * ends;
}

// 휘두른 무기가 가르고 간 자취의 한 토막. x가 나아간 쪽, y가 무기의 끝이고 `part`는 지나간 지 얼마나 됐는지다.
fn slash(in: Varying, element: u32, part: f32, strength: f32) -> vec4f {
    if (abs(in.side.z) < 0.5) {
        return vec4f(0.0);
    }
    let v = in.local.y + 0.5;
    // 색의 x는 손 쪽이 좁은 정도이고 y는 상자를 넓힌 배수다. 이웃한 토막과 만나는 선에서 자른다.
    let x = in.local.x * in.color.y / max(1.0 - (1.0 - v) * in.color.x, 0.001);
    if (abs(x) > 0.5) {
        return vec4f(0.0);
    }
    // 원소가 없으면 흐린 쇳빛이다.
    tint = srgb(185.0, 198.0, 214.0);
    let age = clamp(part - (x - 0.5) / f32(in.form >> 8u & 255u), 0.0, 1.0);
    // 결은 휘두른 쪽으로 길게 누워 있다.
    let grain = noise(vec3f(v * 9.0, age * 3.5, 3.0)) * 0.6 + noise(vec3f(v * 26.0, age * 8.0, 9.0)) * 0.4;
    // 뒤로 갈수록 손 쪽부터 걷혀, 끝은 가는 한 줄만 남는다.
    let body = smoothstep(0.05 + age * 0.70, 1.0, v) * smoothstep(1.0, 0.94, v);
    let lip = smoothstep(0.70, 0.90, v) * smoothstep(1.0, 0.92, v);
    let fade = pow(1.0 - age, 1.6);
    let torn = smoothstep(0.24 + age * 0.35, 0.60 + age * 0.25, grain);
    var heat = 0.42 + lip * 0.30 - age * 0.35 + (grain - 0.5) * 0.5;
    var shown = body * (0.25 + 0.75 * torn) * 0.62 + lip * 0.30;
    var cover = 0.35;
    switch (element) {
        case FIRE: { let lick = noise(vec3f(v * 7.0, age * 9.0 - scene.eye.w * 6.0, 1.0)); shown = body * smoothstep(0.30 + age * 0.3, 0.62, lick * 0.6 + grain * 0.4) * 1.1 + lip * 0.35; heat += 0.12 + (lick - 0.5) * 0.7; cover = 0.55; }
        case WATER: { let fold = 0.5 + 0.5 * sin(v * 22.0 + grain * 7.0 + age * 5.0); shown = body * (0.35 + 0.45 * fold) + lip * 0.6; heat = 0.34 + 0.30 * fold * fold + lip * 0.35 - age * 0.2; cover = 0.6; }
        case WIND: { let strand = abs(fract(v * 4.0 + (grain - 0.5) * 0.8) - 0.5); shown = body * smoothstep(0.34, 0.12, strand) * 0.75 + lip * 0.35; cover = 0.25; }
        case EARTH: { let grit = noise(vec3f(v * 34.0, age * 30.0, 5.0)); shown = body * smoothstep(0.30, 0.56, grit * 0.6 + grain * 0.4) * 1.3 + lip * 0.5; heat = 0.34 + lip * 0.22 + smoothstep(0.62, 0.85, grit) * 0.35 - age * 0.15; cover = 0.9; }
        default: {}
    }
    // 날이 지나간 끝은 희게 단 심지로 남아, 띠가 아니라 두께가 있는 칼자국으로 보인다.
    let edge = exp(-pow((v - 0.93) / (0.030 + 0.05 * (1.0 - age)), 2.0)) * fade * strength;
    return beam(dire(element, heat), shown * fade * strength, cover) + vec4f(molten(hue_of(element), edge * 1.15), edge * 0.6);
}

// ---- 부피가 있는 힘. 상자 안을 눈에서부터 걸어 들어가며, 빛을 흩고 제 그늘을 지는 알갱이로 그린다.

// 0(빨강)에서 1(보라)까지 유리에 갈라진 빛. 이웃한 빛깔이 겹쳐 번지고 양 끝은 스러진다.
fn spectrum(at: f32) -> vec3f {
    let d = (vec3f(at) - vec3f(0.20, 0.47, 0.74)) / vec3f(0.24, 0.21, 0.20);
    return exp(-d * d) + vec3f(0.30, 0.0, 0.12) * exp(-pow((at - 0.96) / 0.10, 2.0));
}

// 달아오른 것이 내는 빛. 셀수록 붉은색, 주황, 노랑, 흰색의 차례로 탄다. 찍은 불도 같은 색으로 푼다.
fn burn(light: f32) -> vec3f {
    return (1.0 - exp(-light * vec3f(9.0, 2.2, 0.22))) * (1.0 + light);
}

// 검게 탄 것의 틈에서 비치는 `hot`빛 불씨. 약하면 핏빛으로 가라앉고, 셀수록 달아오르되 희게 바래지 않는다.
fn ember(hot: vec3f, heat: f32) -> vec3f {
    return (1.0 - exp(-heat * heat * (hot * hot * 1.7 + hot * 0.7))) * (0.75 + heat * 0.30);
}

const WARN = vec3f(1.0, 0.042, 0.010);

fn grainy(p: vec3f) -> f32 {
    return noise(p) * 0.62 + noise(p * 2.6 + 7.3) * 0.38;
}

// 햇빛과 하늘빛을 받는 먼지의 밝기. `lit`은 해가 닿는 정도다.
fn dusty(lit: f32) -> vec3f {
    if (scene.sun.w > 0.0) {
        return mix(vec3f(0.10, 0.13, 0.20), vec3f(0.42, 0.48, 0.60), lit);
    }
    if (skied()) {
        return mix(scene.low.rgb * 1.2, scene.high.rgb + scene.key.rgb * 0.32, lit);
    }
    return mix(vec3f(0.27, 0.30, 0.38), vec3f(1.22, 1.13, 1.00), lit);
}

struct Ray {
    base: vec3f,
    way: vec3f,
    far: f32,
    // 걸음마다 층이 지지 않게 처음 자리를 흩는다.
    start: f32,
    // 상자에 들어서기까지의 거리(m)
    lead: f32,
}

// 앞에서 뒤로 쌓은 색.
struct Pile {
    color: vec3f,
    open: f32,
    // 덮은 만큼 무게를 준 거리의 합.
    deep: f32,
}

// 부피를 뚫는 시선이 색을 만난 거리. 이 깊이로 앞에 선 몸에 가려진다.
var<private> reach: f32;

fn heap(pile: Pile, color: vec3f, cover: f32, t: f32) -> Pile {
    let add = cover * pile.open;
    return Pile(pile.color + color * add, pile.open - add, pile.deep + add * t);
}

fn piled(pile: Pile) -> vec4f {
    reach = pile.deep / max(1.0 - pile.open, 1e-4);
    return vec4f(pile.color, 1.0 - pile.open);
}

// 바닥에서 치솟는 회오리. 비어 있는 깔때기의 벽에 먼지와 물기가 감기고, 밑에서는 흙이 끌려 올라간다.
fn twister(ray: Ray, size: vec3f, style: u32, seed: f32) -> vec4f {
    let time = scene.eye.w + seed * 20.0;
    let wide = size.x * 0.5;
    let stride = ray.far / 30.0;
    let sun = normalize(scene.sun.xz);
    var pile = Pile(vec3f(0.0), 1.0, 0.0);
    for (var i = 0; i < 30; i++) {
        let t = (f32(i) + ray.start) * stride;
        let p = ray.base + ray.way * t;
        let y = p.y / size.y + 0.5;
        let sway = vec2f(sin(time * 1.7 + y * 3.6), cos(time * 1.4 + y * 3.0)) * 0.16 * wide * smoothstep(0.0, 0.4, y);
        let q = p.xz - sway;
        let r = length(q);
        let shell = wide * (0.17 + 0.62 * pow(y, 1.5) + 0.62 * exp(-y * 11.0));
        if (pile.open < 0.03) {
            break;
        }
        if (r > shell * 1.35) {
            continue;
        }
        // 가운데로 갈수록 빨리 돈다. 결은 도는 쪽으로 길게 눕는다.
        let around = atan2(q.y, q.x) - time * 6.0 + y * 5.0 - r / shell * 1.2;
        let ring = vec2f(cos(around), sin(around));
        let broad = noise(vec3f(ring * 1.5, y * 7.0 - time * 1.3));
        let fine = noise(vec3f(ring * 3.4, y * 21.0 - time * 2.6));
        let wisp = noise(vec3f(ring * 7.5, y * 52.0 - time * 4.1 + r * 4.0));
        let gust = broad * 0.50 + fine * 0.32 + wisp * 0.18;
        let wall = smoothstep(0.42, 0.0, abs(r / shell - 0.80)) + 0.10;
        let skirt = exp(-y * 13.0);
        let body = wall * (smoothstep(0.36, 0.72, gust) * 1.15 + skirt * smoothstep(0.25, 0.70, gust) * 2.2);
        let ends = smoothstep(1.0, 0.55, y + (broad - 0.5) * 0.7);
        if (body * ends <= 0.004) {
            continue;
        }
        // 해를 등진 쪽은 앞의 먼지에 가려 어둡다. 결의 골에도 그늘이 진다.
        let lit = clamp(0.42 + 0.46 * dot(q / max(r, 0.01), sun) + (gust - 0.5) * 1.5 + 0.12 * y, 0.0, 1.0);
        let soil = smoothstep(0.42, 0.02, y + (gust - 0.5) * 0.35);
        var color = mix(vec3f(0.62, 0.66, 0.66), vec3f(0.36, 0.265, 0.17), soil);
        color = mix(color, tint * 0.8, 0.22 * (1.0 - soil));
        if (style == WIND) {
            // 스킬의 회오리는 보스의 것보다 옅은 잿빛이고, 결의 마루에 바람빛이 돈다.
            color = mix(vec3f(0.34, 0.38, 0.39), vec3f(0.20, 0.155, 0.11), soil) + dire(WIND, 0.62) * smoothstep(0.52, 0.72, gust) * 0.55 * (1.0 - soil * 0.6);
        }
        if (style == TINT) {
            // 보스의 회오리는 재를 머금어 검고, 결의 마루만 차갑게 빛난다.
            color = mix(vec3f(0.17, 0.18, 0.20), vec3f(0.13, 0.095, 0.07), soil) + tint * tint * smoothstep(0.55, 0.75, gust) * 0.34 * (1.0 - soil);
        }
        pile = heap(pile, color * dusty(lit), 1.0 - exp(-body * ends * stride / wide * 9.0), t);
    }
    return piled(pile);
}

// 충격파의 가로지른 자리(-1과 1이 맞는 끝)와, 고리의 제 조각 안에 드는지. `bend`가 0이면 곧은 물결이다.
fn across(p: vec3f, bend: f32, half_wide: f32, slice: f32) -> vec2f {
    if (bend == 0.0) {
        return vec2f(p.x / half_wide, 1.0);
    }
    let q = vec2f(p.x + bend, p.z);
    return vec2f((length(q) - bend) / half_wide, step(abs(atan2(q.y, q.x)), slice));
}

// 넘실대는 물마루의 높이(미터). 앞은 가파르고 뒤는 완만하다.
fn crest(u: f32, at: vec3f, tall: f32) -> f32 {
    let time = scene.eye.w;
    let swell = noise(vec3f(at.xz * 0.95, time * 1.5)) * 0.66 + noise(vec3f(at.xz * 2.9, time * 2.6)) * 0.34;
    return tall * smoothstep(-1.10, 0.30, u) * smoothstep(1.02, 0.42, u) * (0.38 + 0.62 * swell);
}

// 바닥을 훑는 물결. 앞은 x다. 굽은 고리는 조각을 이어 붙인다. 물이 아니면 땅을 긁으며 구르는 먼지다.
fn surge(ray: Ray, size: vec3f, style: u32, bend: f32, world: vec3f, view: vec3f) -> vec4f {
    let time = scene.eye.w;
    let half_wide = size.x * 0.5 / 1.3;
    let slice = atan(size.z * 0.5 / (bend + size.x * 0.5)) * 1.004;
    let floor_at = -size.y * 0.5;
    let steps = select(20, 30, style == WATER);
    let stride = ray.far / f32(steps);
    var pile = Pile(vec3f(0.0), 1.0, 0.0);
    for (var i = 0; i < steps; i++) {
        let t = (f32(i) + ray.start) * stride;
        let p = ray.base + ray.way * t;
        let at = world + view * t;
        let u = across(p, bend, half_wide, slice);
        if (pile.open < 0.03) {
            break;
        }
        if (u.y == 0.0 || abs(u.x) > 1.25) {
            continue;
        }
        let ends = select(smoothstep(0.0, select(0.7, 0.25, style == WATER), size.z * 0.5 - abs(p.z)), 1.0, bend > 0.0);
        let y = p.y - floor_at;
        if (style == WATER) {
            let high = crest(u.x, at, size.y) * ends;
            if (y > high) {
                // 물마루에서 뜯겨 날리는 물방울과 물안개
                let near = smoothstep(0.55, 0.0, y - high) * smoothstep(0.30, 0.55, high / size.y);
                if (near > 0.0) {
                    let bead = smoothstep(0.76, 0.90, noise(at * 13.0 - vec3f(0.0, time * 7.0, 0.0)));
                    pile = heap(pile, vec3f(0.92, 0.97, 1.0), (bead * 0.65 + 0.05) * near, t);
                }
                continue;
            }
            // 물 겉에 닿았다. 얇은 마루는 빛이 비쳐 푸르고, 두꺼운 밑은 깊다. 부서진 마루와 앞 발치는 거품이다.
            let step_ = 0.10;
            let dx = (crest(u.x + step_, at, size.y) - high) / (step_ * half_wide);
            let rough = vec2f(noise(at * 4.3 + vec3f(time * 1.7, 0.0, 0.0)), noise(at * 4.3 + vec3f(9.0, time * 1.9, 0.0))) - 0.5;
            let n = normalize(vec3f(-dx * 0.7 + rough.x * 1.3, 1.0, rough.y * 1.3));
            let face = clamp(-dot(n, ray.way), 0.0, 1.0);
            let fresnel = 0.03 + 0.97 * pow(1.0 - face, 5.0);
            let thin = smoothstep(0.75, 0.0, high - y + (0.6 - high / size.y));
            let lace = grainy(vec3f(at.x * 3.4 - time * 0.6, y * 4.0 + time * 2.2, at.z * 3.4));
            let web = abs(noise(at * 5.0 + time * 0.5) - noise(at * 5.0 + 11.0 - time * 0.6));
            let churn = high / size.y * 0.95 - (high - y) * 0.9 + (lace - 0.5) * 1.5;
            let foot = smoothstep(0.62, 1.0, u.x + (lace - 0.5) * 0.9);
            let foam = clamp(smoothstep(0.55, 0.95, churn) + foot * 0.75 + smoothstep(0.05, 0.0, web) * 0.40 * thin, 0.0, 1.0);
            var color = mix(vec3f(0.004, 0.026, 0.046), vec3f(0.022, 0.150, 0.170), thin * 0.75 + 0.25 * face);
            color = mix(color, sky(vec3f(0.0, 0.55, 0.0) + reflect(view, vec3f(0.0, 1.0, 0.0)) * 0.6) * 0.8 + 0.04, fresnel);
            color += vec3f(1.2) * pow(max(dot(n, normalize(vec3f(0.35, 0.85, 0.2) - ray.way)), 0.0), 90.0);
            color = mix(color, vec3f(0.60, 0.68, 0.70) * (0.35 + 0.80 * lace), foam);
            pile = heap(pile, color, mix(0.86, 0.97, foam), t);
            break;
        }
        // 앞이 부풀어 구르며 말려 드는 먼지. 뒤로는 낮게 깔려 흩어진다.
        let up = y / size.y;
        let roll = vec3f(at.x, y, at.z) * 1.55 - vec3f(0.0, time * 1.5 + u.x * 1.1, 0.0);
        let broad = noise(roll);
        let fine = noise(roll * 2.7 + 5.0 - vec3f(0.0, time * 0.9, 0.0));
        let puff = broad * 0.50 + fine * 0.32 + noise(roll * 6.3 - vec3f(0.0, time * 2.0, 0.0)) * 0.18;
        let front = u.x - 0.15 + up * 0.25;
        let shape = 1.12 - up * 0.98 - select(front * front * 0.75, front * front * 1.9, front > 0.0);
        let thick = smoothstep(0.32, 0.80, shape + (puff - 0.5) * 3.2) * ends * smoothstep(1.0, 0.75, up);
        // 맨 앞에는 눌린 공기의 결이 비스듬히 서서 민다. 폭 어디에서나 뛰어넘을 높이가 보인다.
        let gust = noise(vec3f(at.x * 1.3, y * 7.0 + time * 2.2, at.z * 1.3)) * 0.6 + noise(vec3f(at.x * 4.0, y * 17.0 + time * 4.0, at.z * 4.0)) * 0.4;
        let lean = (u.x - 0.62 + up * 0.55) / 0.17;
        let blade = exp(-lean * lean) * smoothstep(0.50, 0.68, gust) * smoothstep(0.95, 0.55, up + (gust - 0.5) * 0.4) * ends * select(1.0, 0.0, style == RAINBOW);
        if (thick + blade <= 0.01) {
            continue;
        }
        let lit = clamp(0.08 + up * 0.45 + (puff - 0.5) * 3.4, 0.0, 1.0);
        var color = mix(vec3f(0.115, 0.100, 0.098), tint, 0.05) * dusty(lit * lit);
        // 먼지를 미는 압축된 공기는 속에서 옅게 빛난다.
        let core = pow(clamp(1.0 - abs(u.x - 0.25) - up * 1.1, 0.0, 1.0), 2.0);
        color += ember(tint, core * smoothstep(0.42, 0.70, puff) * 0.45);
        // 바람에 층층이 찢기며 앞으로 쏠리는 결
        let shear = smoothstep(0.56, 0.74, noise(vec3f(at.x * 0.8, y * 10.0 - u.x * 1.6, at.z * 0.8) + vec3f(0.0, time * 1.8, 0.0)));
        color += mix(tint, vec3f(1.0), 0.15) * shear * smoothstep(-0.7, 0.3, u.x) * (1.0 - up * 0.6) * 0.12;
        if (style == RAINBOW) {
            // 물안개에 갈라진 빛. 앞에서 뒤로 빛깔이 이어져 번진다.
            let hue = clamp(0.5 - u.x * 0.42 + (up - 0.3) * 0.35 + (broad - 0.5) * 0.2, 0.0, 1.0);
            let glint = pow(noise(at * 9.0 - vec3f(0.0, time * 3.0, 0.0)), 6.0) * 7.0;
            // 검은 연기 속에서 깨진 색유리처럼 결만 짙게 빛난다.
            let vein = smoothstep(0.10, 0.0, abs(fine - broad)) * smoothstep(0.25, 0.6, puff);
            color = dusty(lit) * vec3f(0.060, 0.056, 0.075) + pow(spectrum(hue), vec3f(1.4)) * (0.05 + 0.85 * vein) + 0.4 * glint * spectrum(fract(hue + 0.2));
        }
        let whole = thick + blade * 1.6;
        color = mix(color, mix(tint * tint, vec3f(1.0), 0.12) * 1.9, blade * 1.6 / whole);
        pile = heap(pile, color, 1.0 - exp(-whole * stride / half_wide * 5.5), t);
    }
    // 바닥에 닿는 폭 그대로 패고 달아오른 자리. 어디를 뛰어넘을지는 이 띠가 알린다.
    let down = (floor_at + 0.01 - ray.base.y) / min(ray.way.y, -0.001);
    if (ray.way.y < 0.0 && down <= ray.far + 0.02) {
        let u = across(ray.base + ray.way * down, bend, half_wide, slice);
        if (u.y > 0.0 && abs(u.x) < 1.0) {
            if (style == WATER) {
                let line = smoothstep(1.0, 0.95, abs(u.x)) * (0.30 + 0.70 * smoothstep(0.74, 0.92, abs(u.x)));
                pile = heap(pile, vec3f(0.80, 0.95, 1.05), line * 0.80, down);
            } else {
                var hot = WARN;
                if (style == RAINBOW) {
                    hot = mix(spectrum(0.5 - u.x * 0.5), vec3f(1.0), 0.08);
                }
                let mark = scorched((world + view * down).xz, (1.0 - abs(u.x)) * half_wide, select(0.6, 1.0, style == RAINBOW), 1.0, hot);
                pile = heap(pile, mark.rgb / max(mark.a, 0.01), mark.a, down);
            }
        }
    }
    return piled(pile);
}

// 위험한 것이 올 바닥. 테두리까지가 맞는 자리다. 돌이 검게 그을고, 갈라진 금 사이로 달아오른 속이 비친다.
// `inside`는 테두리에서 안으로 들어온 거리(m), `full`은 달아오른 정도, `strength`는 세기다.
fn scorched(at: vec2f, inside: f32, full: f32, strength: f32, hot: vec3f) -> vec4f {
    if (inside <= 0.0) {
        return vec4f(0.0);
    }
    let away = distance(at, scene.eye.xz);
    let near = 1.0 - smoothstep(30.0, 90.0, away);
    let warp = vec2f(noise(vec3f(at * 1.7, 3.0)), noise(vec3f(at * 1.7, 9.0))) * 0.6;
    let crack = shards(at * 1.35 + warp);
    let coal = noise(vec3f(at * 3.1, scene.eye.w * 0.9));
    let ash = noise(vec3f(at * 9.0, 6.0)) * 0.6 + noise(vec3f(at * 23.0, 2.0)) * 0.4;
    // 금은 가늘고, 숨 쉬듯 자리마다 달아올랐다 식는다.
    let line = smoothstep(0.050, 0.006, crack.x + (ash - 0.5) * 0.03) * near;
    let halo = exp(-crack.x * 9.0) * 0.16;
    // 검은 바닥에서도 곧 탈 자리가 읽히도록, 다 찰수록 금이 고르게 달고 속불이 번진다.
    let ripe = full * full;
    // 타들어 간 종이의 끝처럼 테두리가 탄다. 바깥은 맞는 자리에서 곧게 끊기고, 멀면 굵어져 이어진다.
    let wide = 0.040 + 0.0018 * away;
    let rim = smoothstep(0.0, 0.02, inside) * smoothstep(wide * 1.7, wide * 0.8, inside + (ash - 0.5) * 0.06);
    let spill = exp(-inside * 7.0) * 0.30 * (0.4 + coal);
    let heat = rim * (0.95 + 0.55 * coal) + spill + line * (0.30 + 0.5 * coal) + 0.13 * coal + (line * (0.15 + 1.9 * coal * coal + 0.45 * ripe) + halo * coal) * full + (exp(-crack.x * 6.0) * 0.42 + 0.16 * coal) * ripe;
    let char_ = vec3f(0.010, 0.009, 0.010) + vec3f(0.030, 0.026, 0.025) * ash * crack.y;
    let cover = clamp(max(rim, 0.80 + 0.16 * full + (ash - 0.5) * 0.14 + spill * 0.4), 0.0, 0.97);
    return vec4f(char_ * cover + ember(hot, heat), cover) * strength;
}

// x를 따라 뻗은 빛줄기. 공기 속의 먼지에 흩어져 보이고, 심지는 희게 타며 가장자리로 갈수록 옅다. 불의 빛줄기는 뿜어 나온 불길이다.
fn ray_of_light(ray: Ray, size: vec3f, style: u32, part: f32) -> vec4f {
    let dark = part > 0.5;
    let time = scene.eye.w;
    let radius = size.y * 0.5 / 1.7;
    let w = ray.way.yz;
    let t = clamp(-dot(ray.base.yz, w) / max(dot(w, w), 1e-5), 0.0, ray.far);
    reach = t;
    let p = ray.base + ray.way * t;
    let s = length(p.yz) / radius;
    let side = sign(ray.base.y * w.y - ray.base.z * w.x);
    let x = p.x;
    let ends = smoothstep(0.0, 0.3, size.x * 0.5 - abs(x));
    // 가는 빛은 멀리서도 이어지게 한 픽셀은 덮는다.
    let pixel = 1.04 / scene.rect.w * (ray.lead + t) / radius;
    if (style == FIRE) {
        let run = vec3f(x * 1.1 - time * 9.0, side * s * 1.5, time * 1.2);
        let lick = noise(run) * 0.55 + noise(run * 2.7 + 3.0) * 0.30 + noise(run * 6.1 + 8.0) * 0.15;
        let heat = clamp(1.18 - s * 0.88 + (lick - 0.5) * 1.5, 0.0, 1.0) * smoothstep(1.7, 1.0, s);
        let light = heat * heat * 0.85;
        // 불길 밖으로 밀려난 그을음
        let soot = smoothstep(0.35, 0.75, lick) * smoothstep(1.65, 0.9, s) * 0.22;
        let ember = smoothstep(0.86, 0.95, noise(vec3f(x * 7.0 - time * 20.0, side * s * 6.0, time * 3.0))) * smoothstep(1.7, 0.7, s);
        return vec4f(burn(light) * 1.05 + burn(0.9) * ember, max(1.0 - exp(-light * 6.0), soot)) * ends;
    }
    if (style == WATER && !dark) {
        // 세차게 뿜은 물. 속은 어둡게 비치고, 결을 따라 흰 거품이 찢기며, 둘레로 물안개가 날린다. `part`는 앞 토막들의 길이(32m에 1)다.
        let along = x + size.x * 0.5 + part * 32.0;
        let off = side * s;
        // 결은 줄기를 따라 길게 늘어나고 비스듬히 꼬인다. 격자에 나란하면 벽돌처럼 끊겨 보인다.
        let turn = along * 0.55 - time * 2.0;
        let q = turned(p.yz / radius, turn);
        let run = vec3f(along * 0.8 - time * 8.0 + q.x * 0.9, q.x * 1.3 - along * 0.35, q.y * 1.3 + along * 0.2);
        let swell = noise(run * 1.3) * 0.5 + noise(run.yzx * 2.9 + run * 0.7 + 5.0) * 0.32 + noise(run.zxy * 5.7 + run + 9.0) * 0.18;
        let rim = s / (0.52 + 0.62 * swell);
        let inside = smoothstep(1.0, 0.80, rim);
        let face = sqrt(max(1.0 - rim * rim, 0.0));
        let foam = smoothstep(0.46, 0.72, noise(vec3f(run.x * 1.4 + run.y * 0.8, run.y * 5.2 + run.x * 0.6, run.z * 5.2)) * 0.6 + swell * 0.4);
        let shine = (off + 0.30 + (swell - 0.5) * 0.7) * 7.0;
        let glint = exp(-shine * shine);
        let water = mix(vec3f(0.17, 0.32, 0.38), vec3f(0.012, 0.055, 0.085), face) + vec3f(0.50, 0.60, 0.64) * foam * 0.85 + vec3f(0.70, 0.82, 0.88) * glint * smoothstep(0.35, 0.7, swell) * 0.8;
        let spray = smoothstep(1.70, 0.7, s) * smoothstep(0.56, 0.80, noise(vec3f(run.x * 2.0 + run.z, run.y * 4.0, run.z * 4.0 - run.x)) ) * (1.0 - inside) * 0.45;
        // 겹친 토막의 끝은 서로에게 스민다.
        let ends = smoothstep(0.0, 0.4, size.x * 0.5 - abs(x));
        return vec4f(water * inside * 0.92 + vec3f(0.42, 0.50, 0.54) * spray, inside * 0.92 + spray) * ends;
    }
    let drift = noise(vec3f(x * 0.9 - time * 0.7, p.y * 2.2 - time * 0.25, p.z * 2.2)) * 0.6 + noise(vec3f(x * 3.1 - time * 1.1, p.y * 5.0, p.z * 5.0 + time * 0.4)) * 0.4;
    let core = exp(-s * s * 14.0 / (1.0 + pixel * pixel * 14.0));
    let body = exp(-s * s * 1.9);
    let halo = pow(clamp(1.0 - s / 1.7, 0.0, 1.0), 2.0);
    // 빛 속을 떠도는 티끌
    let mote = smoothstep(0.83, 0.93, noise(vec3f(x * 11.0 - time * 1.6, p.y * 11.0 - time * 0.8, p.z * 11.0))) * body;
    var color = mix(tint, vec3f(1.0, 0.72, 0.36), 0.25);
    if (style == RAINBOW) {
        // 심지는 희고, 가장자리로 갈수록 빛깔이 갈라진다.
        color = spectrum(clamp(0.5 + side * s * 0.36, 0.0, 1.0)) * 1.15;
    }
    if (dark) {
        // 저주받은 빛. 가는 심지만 희게 타고, 둘레로는 짙은 빛의 실이 꼬이며, 그 밖은 빛을 먹는 검은 연기가 감싼다.
        let twist = noise(vec3f(x * 1.6 - time * 6.0, side * s * 2.4 + sin(x * 2.2 - time * 5.0) * 0.8, time * 0.8)) * 0.6 + noise(vec3f(x * 4.6 - time * 11.0, side * s * 5.5, time * 1.4)) * 0.4;
        let thread = smoothstep(0.11, 0.0, abs(twist - 0.5)) * body;
        let needle = exp(-s * s * 60.0 / (1.0 + pixel * pixel * 60.0));
        let smoke = smoothstep(-0.10, 0.40, s) * smoothstep(1.7, 0.95, s + (twist - 0.5) * 1.1) * (0.45 + 0.55 * smoothstep(0.30, 0.65, drift));
        let hue = select(tint * tint, pow(spectrum(clamp(0.5 + side * s * 0.45 + (twist - 0.5) * 0.7, 0.0, 1.0)), vec3f(1.6)), style == RAINBOW);
        let glow = ember(hue, body * (0.10 + 0.50 * drift * drift) + thread * 0.95 + core * 0.75) + (mix(hue, vec3f(1.0), select(0.55, 0.88, style == RAINBOW)) * needle * (1.0 + 0.9 * drift)) + ember(hue, mote * 1.6);
        return vec4f(glow, clamp(max(smoke * 0.92, needle) + thread * 0.3, 0.0, 1.0)) * ends;
    }
    let light = color * (body * (0.15 + 1.35 * drift * drift) + halo * 0.35) + mix(color, vec3f(1.0), 0.75) * (core * (1.5 + 1.3 * drift) + mote * 1.8);
    return vec4f(light, clamp(core * 0.95 + body * (0.10 + 0.45 * drift) + halo * 0.06, 0.0, 1.0)) * ends;
}

// 곧게 이은 꺾은선. 정수마다 새 자리로 꺾인다.
fn jag(x: f32, seed: f32) -> f32 {
    let at = floor(x);
    return mix(random(vec3f(at + 300.0, seed, 5.0)), random(vec3f(at + 301.0, seed, 5.0)), fract(x)) - 0.5;
}

// x를 따라 내리꽂힌 번개. 머리카락처럼 가는 줄기가 꺾이며 갈라지고, 둘레의 공기가 푸르게 빛난다. 겉의 반지름까지가 맞는 굵기다.
// 줄기의 길만 바뀌고 밝기는 고르다. 화면이 번쩍이면 멀미가 난다.
// `part`가 0이면 내리친 번개, 0.5면 치기 전에 여기저기 맺히는 잔불꽃, 1이면 몸에서 새어 나와 끝이 스러지는 번개다.
fn lightning(ray: Ray, size: vec3f, part: f32) -> vec4f {
    let radius = size.y * 0.5 / 1.7;
    let w = ray.way.yz;
    let t = clamp(-dot(ray.base.yz, w) / max(dot(w, w), 1e-5), 0.0, ray.far);
    reach = t;
    let p = ray.base + ray.way * t;
    let across = length(p.yz) * sign(ray.base.y * w.y - ray.base.z * w.x);
    let s = abs(across) / radius;
    let x = p.x;
    let left = size.x * 0.5 - abs(x);
    let pinned = smoothstep(0.0, 0.8, left);
    let pixel = 1.04 / scene.rect.w * (ray.lead + t);
    // 흔들림이 적은 화면(-2)에서는 길도 가만히 둔다.
    let beat = select(floor(scene.eye.w * 11.0) % 64.0, 7.0, abs(scene.sun.w + 2.0) < 0.5);
    let live = part < 0.25;
    let leader = !live && part < 0.75;
    let fade = select(1.0, smoothstep(0.0, 0.7, 0.5 - x / size.x) * smoothstep(0.0, 0.15, 0.5 + x / size.x), !live && !leader);
    var core = 0.0;
    var glow = 0.0;
    // 굵은 줄기 하나와 가는 줄기 둘, 가지 둘. 맺히는 때에는 가지만 있다.
    for (var i = select(0, 3, leader); i < 5; i++) {
        let k = f32(i);
        let luck = beat * 7.0 + k * 13.0;
        var path = (jag(x * 1.3, luck) * 1.25 + jag(x * 4.1, luck + 3.0) * 0.55 + jag(x * 11.0, luck + 5.0) * 0.20) * radius * pinned * select(1.0, 1.7, i > 0);
        var thin = select(0.010, 0.022, i == 0);
        if (i > 2) {
            // 줄기에서 갈라져 나와 스러지는 가지
            let gone = fract(x * 0.31 + random(vec3f(luck, 2.0, 7.0)));
            path += (k * 2.0 - 7.0) * gone * radius * 1.9;
            thin *= (1.0 - gone) * smoothstep(0.0, 0.05, gone);
            // 잔불꽃은 자리를 옮겨 가며 셋에 하나만 튄다.
            thin *= select(1.0, step(0.62, random(vec3f(floor(x * 0.31 + random(vec3f(luck, 2.0, 7.0))), luck, 3.0))), leader);
        }
        let d = abs(across - path);
        thin *= fade;
        let drawn = max(thin, pixel * 0.75);
        core += clamp((drawn - d) / pixel + 0.5, 0.0, 1.0) * min(thin / drawn, 1.0) * select(0.75, 1.0, i == 0);
        glow += thin / (d + thin * 2.0 + 1e-4) * smoothstep(1.7 * radius, 0.0, d);
    }
    // 맞는 굵기를 알리는 껍질은 내리친 번개에만 있다.
    let sheath = select(0.0, exp(-s * s * 2.4) * (0.22 + 0.20 * noise(vec3f(x * 2.0, across * 5.0, scene.eye.w * 5.0))), live);
    let edge = select(0.0, smoothstep(0.80, 0.95, s) * smoothstep(1.10, 0.98, s) * 0.16, live);
    let air = mix(vec3f(0.36, 0.40, 1.0), tint * tint, 0.55);
    let light = vec3f(0.94, 0.90, 1.0) * core * 3.2 + air * (glow * 1.05 + sheath * 0.35 + edge * 1.6);
    return vec4f(light, clamp(core * 0.9 + glow * 0.22 + sheath * 1.7 + edge * 1.2, 0.0, 1.0)) * smoothstep(0.0, 0.10, left);
}

// 물방울의 겉까지의 거리. 앞(-z)이 둥글고 뒤로 꼬리가 가늘어진다.
fn droplet(q: vec3f, radius: f32, tail: f32) -> f32 {
    let time = scene.eye.w;
    let wobble = (noise(q * vec3f(1.5, 1.5, 0.9) / radius + vec3f(0.0, 0.0, -time * 5.0)) - 0.5) * 0.26 * radius
        + (noise(q * vec3f(4.0, 4.0, 2.0) / radius + vec3f(0.0, 0.0, -time * 9.0)) - 0.5) * 0.07 * radius;
    if (q.z <= 0.0) {
        return length(q) - radius + wobble;
    }
    return length(q.xy) - radius * pow(max(1.0 - q.z / tail, 0.0), 0.8) + wobble;
}

// 맑은 물이나 유리가 뒤집어 비추는 둘레의 빛. `dir`는 세상의 방향이다.
fn surrounds(dir: vec3f) -> vec3f {
    let ground = vec3f(0.10, 0.12, 0.15);
    return mix(ground, sky(vec3f(dir.x, max(dir.y, 0.0), dir.z)) * 1.25 + 0.05, smoothstep(-0.25, 0.15, dir.y));
}

// 날아가는 것. 앞은 -z다. `world`는 상자의 방향을 세상의 방향으로 돌린다.
fn missile(ray: Ray, size: vec3f, style: u32, seed: f32, part: f32, view: vec3f) -> vec4f {
    let time = scene.eye.w + seed * 9.0;
    let radius = size.x * 0.30;
    let head = vec3f(0.0, 0.0, size.x * 0.5 - size.z * 0.5);
    let tail = size.z - size.x * 0.5;
    if (style == WATER) {
        var t = 0.0;
        for (var i = 0; i < 28; i++) {
            let q = ray.base + ray.way * t - head;
            let d = droplet(q, radius, tail);
            if (d < 0.012 * radius) {
                reach = t;
                let e = vec2f(0.05 * radius, 0.0);
                let n = normalize(vec3f(droplet(q + e.xyy, radius, tail), droplet(q + e.yxy, radius, tail), droplet(q + e.yyx, radius, tail)) - d);
                let face = clamp(-dot(n, ray.way), 0.0, 1.0);
                let fresnel = 0.03 + 0.97 * pow(1.0 - face, 4.0);
                // 볼록한 물은 뒤의 풍경을 거꾸로 모아 비춘다.
                // 두꺼운 속은 붉은빛을 먹어 짙푸르고, 얇은 가장자리는 밝다. 어느 하늘 밑에서나 물로 읽혀야 한다.
                let through = surrounds(view - vec3f(0.0, n.y * 1.1, 0.0)) * vec3f(0.06, 0.20, 0.30) + mix(vec3f(0.03, 0.30, 0.46), vec3f(0.004, 0.055, 0.14), face * face);
                let mirror = surrounds(view + vec3f(0.0, 0.9 * n.y + 0.35, 0.0));
                var color = mix(through * mix(0.55, 1.25, face), mirror * 1.15, fresnel);
                color += vec3f(2.4) * smoothstep(0.955, 0.985, dot(n, normalize(vec3f(-0.25, 0.75, 0.0) - ray.way * 0.75)));
                color += vec3f(0.35, 0.60, 0.70) * smoothstep(0.55, 0.98, dot(n, normalize(vec3f(0.30, -0.60, 0.0) - ray.way * 0.6))) * 0.7;
                color += vec3f(0.14, 0.55, 0.75) * pow(1.0 - face, 2.0) * 0.8;
                return vec4f(color, mix(0.88, 0.97, fresnel));
            }
            t += max(d * 0.75, 0.01 * radius);
            if (t > ray.far) {
                break;
            }
        }
        return vec4f(0.0);
    }
    var body = tint;
    if (style != TINT) {
        body = ramp(style, 0.62) * 1.15;
    }
    let stride = ray.far / 22.0;
    var pile = Pile(vec3f(0.0), 1.0, 0.0);
    for (var i = 0; i < 22; i++) {
        let t = (f32(i) + ray.start) * stride;
        let q = (ray.base + ray.way * t - head) / radius;
        // 뒤로 갈수록 가늘게 끌린다.
        let back = max(q.z, 0.0) * radius / tail;
        let r = length(vec3f(q.xy / max(1.0 - back * 0.6, 0.1), min(q.z, 0.0)));
        if (pile.open < 0.03) {
            break;
        }
        if (r > 1.6 || back > 1.0) {
            continue;
        }
        let rush = vec3f(0.0, 0.0, -time * 6.0);
        // 속에 물건이 든 것은 가운데를 비워 그 모습이 보이게 한다.
        let hollow = part * smoothstep(0.75, 0.10, q.z);
        if (style == FIRE) {
            // 앞은 희게 타고, 뒤로 끌린 끝은 식어 그을음이 된다.
            let tongue = noise(q * vec3f(1.7, 1.7, 1.0) + rush) * 0.52 + noise(q * vec3f(3.9, 3.9, 2.2) + rush * 1.8) * 0.31 + noise(q * vec3f(8.5, 8.5, 5.0) + rush * 2.9) * 0.17;
            let heat = 1.22 - r * 0.86 - back * 0.95 + (tongue - 0.5) * 2.3;
            let thick = smoothstep(0.22, 0.85, heat) * (1.0 - hollow);
            let soot = smoothstep(0.45, 0.75, tongue) * smoothstep(1.5, 0.7, r) * smoothstep(0.25, 0.6, back) * smoothstep(1.0, 0.7, back);
            if (thick + soot <= 0.0) {
                continue;
            }
            let light = pow(clamp(heat - 0.18, 0.0, 1.3), 2.0) * 1.15;
            let whole = thick * 4.2 + soot * 0.9;
            pile = heap(pile, mix(vec3f(0.030, 0.024, 0.022), burn(light) * 1.1, thick * 4.2 / whole), 1.0 - exp(-whole * stride / radius), t);
            continue;
        }
        // 눌린 공기가 나사처럼 비틀리며 날아간다. 이랑은 빛깔을 띠고 골에는 말려든 흙먼지가 어둡다.
        let spin = atan2(q.y, q.x) - time * 9.0 + q.z * 2.6;
        let turn = vec3f(vec2f(cos(spin), sin(spin)) * length(q.xy), q.z * 0.40);
        let tongue = noise(turn * 2.2 + rush * 0.4) * 0.55 + noise(turn * vec3f(6.5, 6.5, 2.5) + rush) * 0.45;
        let ridge = pow(0.5 + 0.5 * cos(spin * 2.0 + (tongue - 0.5) * 9.0), 3.0) * smoothstep(0.25, 0.65, tongue);
        let shape = 1.18 - r * 0.84 - back * 0.70 + (tongue - 0.5) * 1.7;
        let thick = smoothstep(0.34, 0.80, shape) * (1.0 - hollow);
        if (thick <= 0.0) {
            continue;
        }
        let lit = clamp(0.30 + 0.5 * (tongue - 0.3) + 0.25 * q.y, 0.0, 1.0);
        let core = exp(-r * r * 2.2) * smoothstep(0.9, 0.0, back);
        // 앞은 공기가 부딪쳐 눌리는 자리라 더 밝다.
        let bow = smoothstep(0.55, 1.0, r) * smoothstep(0.1, -0.7, q.z);
        // 겉은 빛을 먹는 검은 연기고, 비틀린 이랑과 심지만 짙게 탄다.
        let glow = ember(body, ridge * 0.60 + bow * 0.30) + molten(body, core * (0.75 + ridge * 0.75));
        pile = heap(pile, mix(vec3f(0.050, 0.044, 0.050), body, 0.04) * dusty(lit) + glow, 1.0 - exp(-thick * stride / radius * (2.0 + 3.0 * ridge)), t);
    }
    return piled(pile);
}

// 몸을 감아 도는 바람 줄기. 앞면은 앞의 줄기만, 뒷면은 뒤의 줄기만 그려 몸이 그 사이에 낀다. 티끌과 물기가 실처럼 끌려 돈다.
fn swirl(ray: Ray, size: vec3f, style: u32, seed: f32, front: bool) -> vec4f {
    let a = ray.base / (size * 0.48);
    let d = ray.way / (size * 0.48);
    let b = dot(a, d);
    let c = dot(a, a) - 1.0;
    let root = b * b - dot(d, d) * c;
    if (root <= 0.0) {
        return vec4f(0.0);
    }
    reach = (-b + select(1.0, -1.0, front) * sqrt(root)) / dot(d, d);
    let q = a + d * reach;
    let time = scene.eye.w;
    let around = atan2(q.z, q.x) / TAU + 0.5;
    // 한 바퀴를 돌아도 이어지는 나선이다. 머리는 굵고 꼬리는 길게 가늘어진다.
    let helix = q.y * 1.35 + around + seed;
    let strand = floor(helix);
    // 줄기 번호와 각도를 함께 써야 한 바퀴의 이음매에서 끊기지 않는다.
    let along = fract((strand - around) * 1.37 + time * 1.3 + seed);
    let off = fract(helix) - 0.5 + 0.05 * sin(q.y * 9.0 + time * 6.0);
    let wide = 0.36 * pow(along, 1.3) * smoothstep(1.0, 0.85, along) * sqrt(max(1.0 - q.y * q.y, 0.0));
    if (abs(off) >= wide) {
        return vec4f(0.0);
    }
    // 줄기는 가는 실 여럿으로 풀린다. 결은 도는 쪽으로 길게 늘어난다.
    let streak = noise(vec3f(off * 34.0, along * 5.0 - time * 1.5, strand * 3.0 + seed * 40.0)) * 0.6 + noise(vec3f(off * 85.0, along * 9.0 - time * 2.0, 4.0 + strand)) * 0.4;
    let soft = pow(1.0 - abs(off) / max(wide, 1e-3), 1.5);
    let veil = soft * smoothstep(0.32, 0.78, streak + soft * 0.18) * along;
    var color = tint;
    if (style == RAINBOW) {
        color = spectrum(fract(around + q.y * 0.3 + off)) * 1.2;
    } else if (style != TINT) {
        color = ramp(style, 0.62);
    }
    if (style == FIRE) {
        return vec4f(burn(veil * veil * 1.5), veil * 0.5);
    }
    let light = mix(color, vec3f(0.86, 0.90, 0.92), 0.10) * (0.65 + 0.95 * streak);
    return vec4f(light, 0.62) * min(veil * 1.5, 1.0);
}

// 둥근 뭉치들을 부드럽게 이은 구름의 겉까지의 거리.
fn puffy(p: vec3f, size: vec3f, seed: f32) -> f32 {
    let time = scene.eye.w * 0.5 + seed * 30.0;
    let wide = size.x * 0.5;
    var near = length(p * vec3f(1.0, 1.7, 1.0)) - wide * 0.62;
    for (var i = 0.0; i < 9.0; i += 1.0) {
        let a = i / 9.0 * TAU + time * 0.25;
        let luck = fract(i * 0.618 + seed);
        let ball = vec3f(cos(a) * wide * 0.62, (luck - 0.55) * size.y * 0.28 + sin(time * 1.3 + i * 2.0) * 0.04, sin(a) * wide * 0.62);
        let d = length(p - ball) - wide * (0.21 + 0.12 * luck);
        let h = clamp(0.5 + 0.5 * (d - near) / 0.16, 0.0, 1.0);
        near = mix(d, near, h) - 0.16 * h * (1.0 - h);
    }
    return near;
}

// 비를 머금은 먹구름. 위는 하늘빛을 받고 밑은 검게 그늘진다. 속에서 번개가 `flash`만큼 비쳐 번진다.
fn cumulus(ray: Ray, size: vec3f, seed: f32, flash: f32) -> vec4f {
    let time = scene.eye.w;
    var pile = Pile(vec3f(0.0), 1.0, 0.0);
    var t = ray.start * 0.10;
    for (var i = 0; i < 40; i++) {
        let p = ray.base + ray.way * t;
        let d = puffy(p, size, seed);
        if (t > ray.far || pile.open < 0.03) {
            break;
        }
        if (d > 0.22) {
            t += max((d - 0.18) * 0.9, 0.05);
            continue;
        }
        let q = p * 2.1 + vec3f(time * 0.12, 0.0, seed * 9.0);
        let bulge = noise(q) * 0.55 + noise(q * 2.5 - time * 0.15) * 0.29 + noise(q * 6.0) * 0.16;
        let thick = smoothstep(0.02, -0.26, d + (0.5 - bulge) * 0.62);
        if (thick > 0.0) {
            // 해 쪽으로 한 걸음 나가 본 겉까지의 깊이로 그늘을 잰다.
            let shade = exp(min(puffy(p + vec3f(0.12, 0.34, 0.12), size, seed) + (0.5 - bulge) * 0.5, 0.0) * 4.2);
            let lit = clamp(shade * (0.55 + 0.6 * bulge), 0.0, 1.0);
            var color = mix(tint * 0.10 + 0.012, mix(tint, vec3f(0.70, 0.72, 0.80) * min(max(tint.x, max(tint.y, tint.z)) * 2.5, 1.0), 0.55), lit);
            // 밝은 자리는 천천히 흘러간다. 건너뛰면 번쩍여 보인다.
            let spot = p - vec3f(0.18 * size.x * sin(time * 0.43), -0.10, 0.2);
            color += vec3f(0.62, 0.70, 1.0) * flash * exp(-dot(spot, spot) * 1.6) * (0.5 + bulge) * 1.9;
            pile = heap(pile, color, 1.0 - exp(-thick * 0.10 * 13.0), t);
        }
        t += 0.10;
    }
    return piled(pile);
}

// 달아오른 `hue`빛. 셀수록 짙은 제 빛깔에서 이웃한 밝은 빛깔을 거쳐 희게 탄다. 흰빛을 그냥 섞으면 불이 분홍으로 바랜다.
fn molten(hue: vec3f, heat: f32) -> vec3f {
    let h = max(heat, 0.0);
    let x = h * h * 1.5;
    return (1.0 - exp(-x * (hue * hue * 4.8 + hue * 0.9 + 0.06))) * (0.55 + x * 0.75);
}

fn hue_of(style: u32) -> vec3f {
    return select(select(ramp(style, 0.55), vec3f(1.0, 0.25, 0.03), style == FIRE), tint, style == TINT);
}

// 한 번 터져 피었다 지는 덩어리. `part`를 따라 부풀며 속부터 비고, 식은 데는 제 그늘을 지는 연기가 된다. `hot`이 0이면 빛나지 않는 흙먼지다.
fn eruption(ray: Ray, size: vec3f, style: u32, seed: f32, part: f32, hot: f32) -> vec4f {
    let hue = hue_of(style);
    let front = 0.30 + 0.38 * (1.0 - pow(1.0 - part, 3.0));
    // 해가 드는 쪽으로 한 걸음 나가 본 두께와 견주어 그늘을 잰다.
    let sun = normalize(vec3f(0.35, 0.85, 0.25)) * 0.42;
    let drift = vec3f(seed * 37.0, seed * 11.0 - part * 1.1, seed * 23.0);
    let stride = ray.far / 24.0;
    var pile = Pile(vec3f(0.0), 1.0, 0.0);
    for (var i = 0; i < 24; i++) {
        if (pile.open < 0.03) {
            break;
        }
        let t = (f32(i) + ray.start) * stride;
        let q = (ray.base + ray.way * t) / (size * 0.5);
        let r = length(q);
        if (r > 1.0) {
            continue;
        }
        // 결은 바깥으로 밀려나며 늘어난다.
        let flow = q * (3.3 - 1.3 * part) + drift;
        let broad = noise(flow);
        let grain = broad * 0.54 + noise(flow * 2.7 + 5.0) * 0.30 + noise(flow * 6.4 + 9.0) * 0.16;
        let shape = front - r + (grain - 0.5) * 0.85;
        let torn = smoothstep(part * 1.15 - 0.42, part * 1.15 - 0.18, grain);
        let thick = smoothstep(0.0, 0.20, shape) * torn * smoothstep(1.0, 0.80, r);
        if (thick <= 0.0) {
            continue;
        }
        let lit = clamp(0.40 + (broad - noise(flow + sun)) * 2.6 + q.y * 0.30, 0.0, 1.0);
        let heat = hot * clamp(1.30 - part * 2.0 - r * 0.85 + (grain - 0.5) * 4.2, 0.0, 1.35);
        let ash = select(tint, vec3f(0.050, 0.044, 0.044) + hue * 0.03, hot > 0.0);
        // 식은 연기도 아직 타는 속의 빛을 받는다.
        let inner = hue * hue * hot * max(1.0 - part * 1.6, 0.0) * exp(-r * 2.6) * 3.0;
        let color = ash * (dusty(lit) + inner) + molten(hue, heat);
        pile = heap(pile, color, 1.0 - exp(-thick * stride / (size.x * 0.5) * (4.2 + heat * 5.0)), t);
    }
    return piled(pile) * smoothstep(1.0, 0.72, part);
}

// 바닥에서 고리로 서서 밀려 나가는 얇은 벽. 앞뒤의 벽이 함께 보이고, 비스듬히 보이는 데는 겹쳐 짙다.
fn shock(ray: Ray, size: vec3f, style: u32, seed: f32, part: f32) -> vec4f {
    let hue = hue_of(style);
    let radius = size.x * 0.5 * 0.93;
    let a = dot(ray.way.xz, ray.way.xz);
    let b = dot(ray.base.xz, ray.way.xz);
    let root = b * b - a * (dot(ray.base.xz, ray.base.xz) - radius * radius);
    if (root <= 0.0) {
        return vec4f(0.0);
    }
    var pile = Pile(vec3f(0.0), 1.0, 0.0);
    for (var i = 0; i < 2; i++) {
        let t = (-b + select(-1.0, 1.0, i == 1) * sqrt(root)) / max(a, 1e-4);
        let p = ray.base + ray.way * t;
        let y = p.y / size.y + 0.5;
        if (t < 0.0 || y < 0.0 || y > 1.0) {
            continue;
        }
        let way = p.xz / radius;
        let tongue = noise(vec3f(way * 5.0, seed * 40.0 + part * 1.5)) * 0.6 + noise(vec3f(way * 13.0, y * 2.0 - part * 5.0 + seed * 9.0)) * 0.4;
        let high = y / clamp(tongue * 1.5 - 0.12, 0.05, 1.0);
        let slant = min(1.0 / max(abs(dot(way, ray.way.xz)), 0.22), 4.0) * 0.42;
        let body = pow(clamp(1.0 - high, 0.0, 1.0), 1.6) * smoothstep(0.22, 0.60, tongue) * slant;
        let heat = body * 1.25 + smoothstep(0.16, 0.0, y) * 0.45 * smoothstep(0.30, 0.6, tongue);
        pile = heap(pile, molten(hue, min(heat, 1.3)), min(body * 0.9, 0.9), t);
    }
    return piled(pile) * pow(1.0 - part, 1.4);
}

// 가운데를 감아 도는 가는 빛의 활 셋. 저마다 다른 면에 누워, 앞의 것은 몸을 가리고 뒤의 것은 몸에 가린다. `part`가 0이면 계속 돌고, 아니면 퍼지며 꺼진다.
fn orbit(ray: Ray, size: vec3f, style: u32, seed: f32, part: f32) -> vec4f {
    let hue = hue_of(style);
    let time = scene.eye.w;
    let pixel = 1.04 / scene.rect.w * ray.lead / (size.x * 0.5);
    var sum = vec4f(0.0);
    var best = 0.0;
    for (var i = 0; i < 3; i++) {
        let k = f32(i);
        let lean = 0.45 + k * 0.62 + seed * 2.0;
        let round = k * 2.1 + seed * TAU + time * (0.35 + 0.2 * k);
        let n = vec3f(sin(lean) * cos(round), cos(lean), sin(lean) * sin(round));
        let t = -dot(ray.base, n) / select(dot(ray.way, n), 1e-4, abs(dot(ray.way, n)) < 1e-4);
        if (t < 0.0 || t > ray.far) {
            continue;
        }
        let p = (ray.base + ray.way * t) / (size.x * 0.5);
        let u = normalize(cross(n, vec3f(0.31, 0.17, 0.93)));
        let turn = fract(atan2(dot(p, cross(n, u)), dot(p, u)) / TAU + time * (0.85 - 0.22 * k) * select(1.0, -1.0, i == 1) + seed + k * 0.37);
        // 머리는 밝고 꼬리는 길게 가늘어진다.
        let along = select(turn, 1.0 - turn, i == 1);
        let tail = smoothstep(0.30, 0.97, along) * smoothstep(1.0, 0.975, along);
        let off = abs(length(p) - (0.60 + 0.12 * k + 0.20 * part));
        let wide = max(0.034 * tail, pixel * 0.9);
        let core = exp(-off * off / (wide * wide)) * tail * min(0.034 * tail / wide, 1.0);
        let halo = exp(-off * 17.0) * tail * tail * smoothstep(1.0, 0.86, length(p));
        let light = vec4f(molten(hue, core * 1.35) + hue * hue * halo * 0.8, clamp(core * 0.7 + halo * 0.10, 0.0, 1.0));
        sum += light;
        if (light.a > best) {
            best = light.a;
            reach = t;
        }
    }
    return sum * (1.0 - part) * (1.0 - part);
}

fn volume(in: Varying, style: u32, kind: u32, seed: f32, part: f32, strength: f32, view: vec3f) -> vec4f {
    let size = in.side;
    let eye = in.normal * size;
    let hit = in.local * size;
    let way = normalize(hit - eye);
    let front = in.depth > 0.0;
    // 뒷면에서 온 조각도 앞에서 들어간 것으로 센다.
    let safe = select(way, vec3f(1e-5), abs(way) < vec3f(1e-5));
    let gaps = (sign(safe) * size * 0.5 - hit) / safe;
    let grain = fract(52.9829 * fract(dot(floor(in.clip.xy), vec2f(0.06711, 0.00584))));
    let ray = Ray(hit, way, max(min(gaps.x, min(gaps.y, gaps.z)), 0.0), grain, length(hit - eye));
    var out = vec4f(0.0);
    switch (kind) {
        case 0u: { out = twister(ray, size, style, seed); }
        case 1u: { out = surge(ray, size, style, part * 32.0, in.world, view); }
        case 2u: { out = ray_of_light(ray, size, style, part); }
        case 3u: { out = missile(ray, size, style, seed, part, view); }
        case 4u: { out = swirl(ray, size, style, seed, front); }
        case 6u: { out = lightning(ray, size, part); }
        case 7u: { out = eruption(ray, size, style, seed, part, 1.0); }
        case 8u: { out = eruption(ray, size, style, seed, part, 0.0); }
        case 9u: { out = shock(ray, size, style, seed, part); }
        case 10u: { out = orbit(ray, size, style, seed, part); }
        default: { out = cumulus(ray, size, seed, part); }
    }
    return out * min(strength, 1.0);
}

// 위험한 것이 지나갈 바닥의 띠. 테두리까지가 맞는 자리이고, `part`만큼 갈라지며 달아오른다. 갈매기가 가는 쪽(x)으로 흐른다.
fn runway(p: vec2f, size: vec2f, part: f32, strength: f32, world: vec2f) -> vec4f {
    let inside = min(size.y * 0.5 - abs(p.y), size.x * 0.5 - abs(p.x));
    let along = p.x + size.x * 0.5;
    let full = smoothstep(0.35, -0.10, along - part * (size.x + 0.3));
    let front = smoothstep(0.45, 0.0, abs(along - part * (size.x + 0.3))) * step(part, 0.99);
    let arrow = fract((along + abs(p.y) * 0.55) / 1.9 - scene.eye.w * 1.7);
    let chevron = smoothstep(0.56, 0.66, arrow) * smoothstep(0.98, 0.88, arrow) * smoothstep(0.0, size.y * 0.22, inside) * step(1.2, size.y);
    let ground = scorched(world, inside * max(1.0, 0.9 / size.y), 0.15 + 0.85 * full, 1.0, tint);
    let coal = noise(vec3f(world * 5.0, scene.eye.w));
    let ink = chevron * (0.85 + 0.15 * full) * (0.65 + 0.6 * coal) + front * 0.55;
    return vec4f(ground.rgb + ember(tint, ink * 0.8), max(ground.a, ink * 0.75)) * min(strength * 1.15, 1.0);
}

// 물안개에 걸린 일곱 빛깔의 활. `tint`는 (시작, 끝, 안쪽 반지름)이고 각도는 한 바퀴를 1로 센다.
fn arc(q: vec2f, strength: f32) -> vec4f {
    let far = length(q);
    var at = atan2(q.y, q.x) / TAU;
    // 활은 반 바퀴를 조금 넘을 수 있으므로 -1/4 바퀴에서 끊는다.
    at = select(at, at + 1.0, at < -0.25);
    let across = (far - tint.z) / (1.0 - tint.z);
    let ends = smoothstep(0.0, 0.06, at - tint.x) * smoothstep(0.0, 0.06, tint.y - at);
    let mist = noise(vec3f(q * 5.0, scene.eye.w * 1.2)) * 0.55 + noise(vec3f(at * 90.0 - scene.eye.w * 7.0, across * 9.0, 2.0)) * 0.45;
    let light = spectrum(1.0 - across + (mist - 0.5) * 0.10) * (0.45 + 0.95 * mist);
    let body = smoothstep(-0.12, 0.25, across) * smoothstep(1.12, 0.75, across);
    let glint = pow(noise(vec3f(q * 26.0, scene.eye.w * 2.0)), 7.0) * 9.0;
    return vec4f(light * light * 1.05 + spectrum(across) * glint, 0.70 * (0.5 + 0.6 * mist)) * body * ends * min(strength, 1.0);
}

// 문 너머의 돌 복도. `p`는 문의 면 위의 자리, `eye`는 문에서 본 눈의 자리(m)다. 끝에서 문의 색으로 빛이 든다.
fn hall(p: vec2f, eye: vec3f) -> vec3f {
    const DEEP = 7.0;
    const WIDE = 1.25;
    const LOW = -1.86;
    const HIGH = 1.95;
    let ray = vec3f(p, 0.0) - eye;
    let way = ray / max(-ray.z, 0.02);
    // 벽, 바닥이나 천장, 끝 가운데 가장 먼저 닿는 곳까지의 깊이
    let side = select(WIDE + p.x, WIDE - p.x, way.x > 0.0) / max(abs(way.x), 0.0001);
    let flat = select(p.y - LOW, HIGH - p.y, way.y > 0.0) / max(abs(way.y), 0.0001);
    let deep = min(min(side, flat), DEEP);
    let at = p + way.xy * deep;
    let time = scene.eye.w;
    let glow = mix(tint, vec3f(1.0), 0.35);
    if (deep >= DEEP) {
        // 끝에 난 뾰족한 문으로 쏟아지는 빛
        let q = vec2f(abs(at.x) + 0.45, max(at.y + 0.1, 0.0));
        let arch = length(q) - 1.35;
        return glow * (2.6 * smoothstep(0.10, -0.10, arch) + 0.9 * exp(-max(arch, 0.0) * 3.0));
    }
    let wall = side < flat;
    // 벽은 엇갈린 벽돌, 바닥은 판석이다.
    let uv = select(vec2f(deep / 0.62, at.x / 0.42 + 0.5), vec2f(deep / 0.55, at.y / 0.27), wall);
    let shift = vec2f(uv.x + 0.5 * floor(uv.y), uv.y);
    let edge = abs(fract(shift) - 0.5);
    let soft = 0.03 + deep * 0.02;
    let joint = smoothstep(0.5, 0.5 - soft * 2.0, edge.x) * smoothstep(0.5, 0.5 - soft * 2.0, edge.y);
    let luck = random(vec3f(floor(shift), select(5.0, 2.0, wall)));
    var stone = mix(vec3f(0.10, 0.060, 0.042), vec3f(0.42, 0.27, 0.17), luck * 0.6 + 0.4 * noise(vec3f(at * 4.0, deep * 4.0))) * mix(0.35, 1.0, joint);
    // 1.75m마다 홍예의 갈비가 지난다.
    let rib = smoothstep(0.20, 0.12, abs(fract(deep / 1.75) - 0.5) * 1.75);
    stone *= 1.0 + 0.5 * rib;
    // 끝에서 드는 빛은 바닥을 길게 훑는다.
    let near = deep / DEEP;
    let sweep = select(0.7, 1.7 * exp(-at.x * at.x * 0.9), !wall && way.y < 0.0);
    var color = stone * (glow * (0.55 + 2.6 * near * near) * sweep + vec3f(1.0, 0.55, 0.24) * 0.22 * exp(-deep * 0.9));
    let mist = noise(vec3f(at * 0.9, deep * 0.7 - time * 0.35));
    return color + mix(tint, vec3f(1.0), 0.15) * (0.10 + near * (0.30 + 0.45 * mist));
}

// 시뮬레이션해 찍은 불과 먼지(assets/fire.jpg, dust.jpg)의 한 장면. 한 장에 네 칸, 한 칸에 색 채널마다 하나씩 열여섯 장면이 들어 있다.
fn film(scene_at: u32, uv: vec2f, dx: vec2f, dy: vec2f) -> f32 {
    let layer = textureNumLayers(pictures) - RELIEFS - FILMS + scene_at / 16u;
    let tile = vec2f(f32(scene_at / 4u % 2u), f32(scene_at / 8u % 2u));
    let c = textureSampleGrad(pictures, picture_sampler, (clamp(uv, vec2f(0.004), vec2f(0.996)) + tile) * 0.5, layer, dx * 0.5, dy * 0.5);
    // 알파는 색과 달리 풀리지 않은 채로 온다.
    return pow(select(vec4f(c.rgb, 0.0)[scene_at % 4u], pow(c.a, 2.2), scene_at % 4u == 3u), 1.25);
}

// 1초에 30장으로 되풀이해 트는 불. 밝기가 셀수록 필름처럼 붉은색, 주황, 노랑, 흰색의 차례로 탄다.
fn blaze(uv: vec2f, first: u32, count: u32, seed: f32, dx: vec2f, dy: vec2f, bright: f32) -> vec4f {
    if (any(uv < vec2f(0.0)) || any(uv > vec2f(1.0))) {
        return vec4f(0.0);
    }
    let t = scene.eye.w * 30.0 + seed * f32(count);
    let now = u32(t) % count;
    let light = mix(film(first + now, uv, dx, dy), film(first + (now + 1u) % count, uv, dx, dy), fract(t)) * bright;
    return vec4f(burn(light), 1.0 - exp(-light * 9.0));
}

// 땅을 친 자리에서 한 번 피었다 지는 장면. `part`를 따라 넘긴다.
fn once(first: u32, uv: vec2f, part: f32, dx: vec2f, dy: vec2f) -> f32 {
    let t = clamp(part, 0.0, 0.999) * 15.0;
    let now = first + u32(t);
    return mix(film(now, uv, dx, dy), film(now + 1u, uv, dx, dy), fract(t));
}

struct Glow {
    @location(0) color: vec4f,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fs_light(in: Varying) -> Glow {
    let color = shine(in);
    if (in.material != VOLUME) {
        return Glow(color, in.clip.z);
    }
    let at = scene.view_proj * vec4f(in.world + normalize(in.world - scene.eye.xyz) * reach, 1.0);
    return Glow(color, clamp(at.z / at.w, 0.0, 1.0));
}

// 얇은 상자의 앞면에 그리는 넓은 물. 4는 떨어지는 장막, 5는 덮고 흐르는 물, 6은 둥글게 고인 물이다. 7은 물길을 따라 휘는 자락으로, `seed`가 굽은 정도이고 `part`가 물이 달려온 길이다. 상자의 y를 거슬러 내려가고 `part`가 빠르기다.
fn cascade(in: Varying, kind: u32, seed: f32, part: f32, strength: f32, view: vec3f) -> vec4f {
    if (abs(in.side.z) < 0.5 || dot(in.normal, view) > 0.0) {
        return vec4f(0.0);
    }
    let p = in.local;
    let size = in.half.xy * 2.0;
    let q = vec2f(p.x * size.x + seed * 60.0, (0.5 - p.y) * size.y);
    let side = (0.5 - abs(p.x)) * size.x;
    let time = scene.eye.w;
    if (kind == 4u) {
        // 떨어질수록 빨라져 결이 길게 늘어난다.
        let run = sqrt(q.y + 0.6) * 3.4 - time * part * 9.0;
        let sway = noise(vec3f(q.x * 0.6, run * 0.30, 2.0)) - 0.5;
        let x = q.x + sway * 0.7;
        let thread = noise(vec3f(x * 3.2, run * 0.45, seed * 90.0)) * 0.6 + noise(vec3f(x * 9.0, run * 0.9, 7.0)) * 0.4;
        let body = smoothstep(0.34, 0.74, thread);
        let rag = noise(vec3f(run * 0.35, seed * 70.0, sign(p.x) * 3.0));
        // 밑으로 갈수록 물줄기가 풀려 가장자리가 헤진다.
        let loose = 0.25 + 0.6 * smoothstep(0.0, 12.0, q.y);
        let edge = smoothstep(rag * loose, rag * loose + 0.45, side);
        let foam = smoothstep(3.0, 0.0, size.y - q.y) * 0.5 + smoothstep(0.7, 0.0, q.y) * 0.4;
        let alpha = edge * (0.16 + 0.70 * body + foam * 0.4) * smoothstep(0.0, 1.0, size.y - q.y) * smoothstep(0.0, 0.25, q.y + rag * 0.2) * strength;
        let color = mix(tint * 0.45, vec3f(0.62, 0.76, 0.80), clamp(body * body * 0.75 + foam, 0.0, 1.0));
        return vec4f(color, 1.0) * clamp(alpha, 0.0, 1.0);
    }
    if (kind == 7u) {
        let bend = (seed - 0.5) * 0.5;
        let across = p.x * size.x;
        let along = -p.y * size.y / (1.0 + bend * across);
        // 자락끼리 1cm씩 겹쳐야 사이가 벌어지지 않는다.
        let half = 0.5 * size.y / (1.0 + abs(bend) * size.x * 0.5) - 0.01;
        if (abs(along) > half + 0.01) {
            return vec4f(0.0);
        }
        let run = part * 256.0 + half + along - time * 3.4;
        let x = across + (noise(vec3f(across * 0.5, run * 0.22, 4.0)) - 0.5) * 1.1;
        let ripple = noise(vec3f(x * 2.2, run * 0.55, 1.0)) * 0.45 + noise(vec3f(x * 5.6, run * 1.3, 9.0)) * 0.35 + noise(vec3f(x * 13.0, run * 3.2, 5.0)) * 0.2;
        // 줄어든 물은 마루부터가 아니라 얕은 데부터 끊긴다.
        let film = smoothstep(0.62 - 0.62 * strength, 0.92 - 0.62 * strength, ripple + 0.12);
        let crest = smoothstep(0.56, 0.80, ripple) * min(strength * 1.2, 1.0);
        let gleam = pow(1.0 - abs(dot(normalize(in.normal), view)), 3.0);
        let rag = smoothstep(0.0, 0.30, side - 0.12 * ripple);
        let color = tint * (0.34 + 0.50 * ripple) + vec3f(0.60, 0.66, 0.69) * (crest * 0.42 + gleam * 0.16);
        return vec4f(color, 1.0) * rag * film * clamp(0.40 + 0.75 * crest + 0.25 * gleam, 0.0, 0.94) * min(strength * 1.15, 1.0);
    }
    let run = q.y - time * part * 6.0;
    let sway = noise(vec3f(q.x * 0.35, run * 0.18, 4.0)) - 0.5;
    let x = q.x + sway * 1.6;
    let ripple = noise(vec3f(x * 1.7, run * 0.45, 1.0)) * 0.45 + noise(vec3f(x * 4.6, run * 1.4, 9.0)) * 0.35 + noise(vec3f(x * 11.0, run * 4.0, 5.0)) * 0.2;
    let crest = smoothstep(0.62, 0.86, ripple);
    // 가까운 둑에서는 물이 얕아 돌이 비친다.
    let rim = select(side, (1.0 - length(p.xy * 2.0)) * min(size.x, size.y) * 0.5, kind == 6u);
    let shore = noise(vec3f(in.world.xz * 0.9, 3.0)) * 0.7;
    let deep = smoothstep(shore * 0.4, shore + 0.5, rim);
    let lap = smoothstep(0.35, 0.0, abs(rim - shore - 0.25 - ripple * 0.2)) * 0.35;
    let gleam = pow(1.0 - abs(dot(normalize(in.normal), view)), 3.0) * 0.5;
    let color = tint * (0.30 + 0.5 * ripple) + vec3f(0.50, 0.66, 0.70) * (crest * 0.38 + lap + gleam * 0.3);
    return vec4f(color, 1.0) * deep * clamp(0.62 + 0.3 * crest + lap, 0.0, 0.95) * min(strength, 1.0);
}

fn shine(in: Varying) -> vec4f {
    tint = in.color.rgb;
    let element = in.form & 15u;
    let kind = in.form >> 4u & 15u;
    let seed = f32(in.form >> 8u & 255u) / 256.0;
    let part = progress(in.form);
    // 눈이 경고의 빛기둥을 지날 때 화면이 온통 물들지 않게 한다.
    // 바람기둥은 굵고 하얘서 더 멀리서부터 비운다.
    let gale = in.material == PILLAR && kind == 1u;
    let near = smoothstep(0.5, select(4.0, 9.0, gale), distance(in.world, scene.eye.xyz));
    let strength = in.color.a * near;
    let view = normalize(in.world - scene.eye.xyz);
    let p = in.local;
    let dx = dpdx(p.xy);
    let dy = dpdy(p.xy);
    if (in.material == SPRITE) {
        return sprite(p.xy * 2.0, kind, element, seed, part, strength, dx, dy);
    }
    if (in.material == BLAZE) {
        // 여기서 색의 w는 불의 높이다.
        let strength = in.color.a;
        if (kind == 1u) {
            // 제 크기의 불을 반 칸씩 겹쳐 이어 붙인다. 칸마다 다른 때의 장면이다.
            let size = vec2f(5.0, 2.1 * max(strength, 0.1));
            var fire = vec4f(0.0);
            for (var i = 0; i < 2; i++) {
                let x = p.x / size.x + 0.5 * f32(i);
                let uv = vec2f(fract(x), 0.905 - p.y / size.y);
                // 불길은 핏빛으로 깊고, 끝은 그을음에 덮인다.
                fire += (1.0 - fire.a) * vec4f(0.95, 0.66, 0.40, 1.0) * blaze(uv, 64u, 32u, fract(seed + floor(x) * 0.37 + f32(i) * 0.21), vec2f(dx.x, -dx.y) / size, vec2f(dy.x, -dy.y) / size, strength);
            }
            return fire * smoothstep(p.z + 0.3, p.z - 0.4, abs(p.x)) * near;
        }
        // 테두리 위로 솟는 길이만 세기를 따른다. 옆에서 본 시계는 납작하다.
        let size = vec2f(4.2 * p.z / 0.92, 4.2 * select(1.0, strength, p.y > 0.3));
        let y = select(p.y, 0.3 + (p.y - 0.3) / strength, p.y > 0.3);
        let fire = blaze(vec2f(p.x / size.x + 0.5, (3.0 - y) / 4.2), 0u, 64u, seed, vec2f(dx.x, -dx.y) / size, vec2f(dy.x, -dy.y) / size, 1.0);
        let e = length(p.xy / vec2f(p.z, 0.92));
        return fire * near * select(1.0, smoothstep(0.86, 1.04, e) * smoothstep(1.35, 1.1, e) * smoothstep(0.95, 0.5, p.y), kind == 2u);
    }
    if (in.material == VOLUME) {
        return volume(in, element, kind, seed, part, strength, view);
    }
    let facing = abs(dot(normalize(in.normal), view));
    let edge = 1.0 - facing;
    // 바람기둥 가까이에서는 가닥이 화면을 덮으므로 더 멀리서부터 옅어진다.
    let away = smoothstep(3.0, 16.0, distance(in.world, scene.eye.xyz));
    switch (in.material) {
        case AURA: {
            let flow = noise(p * vec3f(6.0, 3.5, 6.0) - vec3f(0.0, part * 18.0, 0.0));
            let fine = noise(p * vec3f(13.0, 7.0, 13.0) - vec3f(0.0, part * 30.0, 0.0));
            let lick = smoothstep(0.42, 0.75, flow * 0.7 + fine * 0.3 + edge * 0.35);
            return beam(dire(element, 0.26 + lick * 0.22 + fine * 0.22), (pow(edge, 1.5) * 0.8 + 0.04) * lick * strength, 0.85);
        }
        case RIBBON: { return ribbon(p, element, f32(kind), part, strength * select(1.0, away, part == 0.0)); }
        case PILLAR: {
            if (kind >= 4u) {
                return cascade(in, kind, seed, part, strength, view);
            }
            if (abs(in.side.y) > 0.5) {
                return vec4f(0.0);
            }
            let y = p.y + 0.5;
            let angle = atan2(p.z, p.x);
            if (kind == 1u) {
                // 끊기지 않고 치솟는 바람.
                let climb = vec3f(cos(angle - y * 2.5) * 3.2, y * 1.8 - scene.eye.w * 1.5, sin(angle - y * 2.5) * 3.2);
                let gust = noise(climb) * 0.6 + noise(climb * vec3f(3.0, 1.2, 3.0)) * 0.4;
                let veil = smoothstep(0.48, 0.80, gust);
                return beam(dire(element, 0.32 + veil * 0.42), (veil * 0.75 + 0.05) * (0.25 + facing) * smoothstep(0.0, 0.05, y) * smoothstep(1.0, 0.70, y) * strength * away, 0.35);
            }
            if (kind == 2u) {
                // 무언가 떨어질 길. 줄기가 아래로 쏟아진다. 테두리가 서면 유리 기둥으로 보이므로 옆으로 갈수록 스러진다.
                let fall = noise(vec3f(cos(angle) * 4.0, in.world.y * 0.7 + scene.eye.w * 7.0, sin(angle) * 4.0));
                return beam(ramp(element, 0.26 + fall * 0.16), (0.03 + 0.80 * smoothstep(0.45, 0.8, fall)) * pow(facing, 1.5) * smoothstep(0.0, 0.03, y) * smoothstep(1.0, 0.92, y) * strength, 0.5);
            }
            if (kind == 3u) {
                // 충격파 위로 타오르는 낮은 장막.
                let tongue = noise(vec3f(in.world.xz * 1.3, scene.eye.w * 3.0)) * 0.6 + noise(vec3f(in.world.xz * 3.4, scene.eye.w * 5.0)) * 0.4;
                let flame = smoothstep(tongue * 1.25, tongue * 0.55, y);
                return beam(ramp(element, 0.55 - y * 0.35), flame * (0.20 + 0.60 * pow(edge, 0.7)) * strength, 0.45);
            }
            // 놓인 무기의 빛기둥은 끝없이 오른다.
            let rise = select(part * 13.0, scene.eye.w * 1.6, part == 0.0);
            let streak = noise(vec3f(cos(angle) * 7.0, y * 2.5 - rise, sin(angle) * 7.0));
            // 먼지 낀 공기를 비추는 빛이다. 그 속으로 불티가 떠오른다.
            let body = pow(facing, 1.8) * (0.10 + 0.80 * smoothstep(0.42, 0.85, streak));
            let up = in.world.y * 5.0 - rise * 2.6;
            let mote = smoothstep(0.62, 0.74, noise(vec3f(cos(angle) * 11.0 + up * 0.7, up, sin(angle) * 11.0 - up * 0.5)) * 0.6 + noise(vec3f(cos(angle) * 23.0 - up, up * 2.1 + cos(angle) * 5.0, sin(angle) * 23.0 + up * 0.8)) * 0.4) * facing;
            let shown = pow(max(1.0 - y, 0.0), 1.3) * smoothstep(0.0, 0.10, y);
            return beam(dire(element, 0.36 + streak * 0.26), body * select(0.62, 1.15, element == 0u) * shown * strength, 0.30) + vec4f(ember(dire(element, 0.70), mote * 1.5), mote * 0.6) * shown * min(strength, 1.0);
        }
        case RUNE: {
            if (kind == 6u) {
                // 불의 고리에 달아오른 바닥. 한 토막씩 그린다. 색에는 (고리의 반지름, 토막의 반각, 맞는 반폭)이 온다.
                let q = p.xz * in.side.xz + vec2f(tint.x, 0.0);
                let off = (length(q) - tint.x) / tint.z;
                let coal = noise(vec3f(in.world.xz * 2.6, scene.eye.w * 1.3)) * 0.6 + noise(vec3f(in.world.xz * 7.0, scene.eye.w * 2.6)) * 0.4;
                // 바깥은 맞는 폭에서 또렷이 끊기고, 지나온 안쪽은 식으며 길게 스러진다.
                let hot = smoothstep(1.0, 0.75, off) * smoothstep(-2.6, 0.2, off);
                let heat = hot * hot * (0.08 + 1.0 * coal * coal);
                let color = 1.0 - exp(-heat * vec3f(3.6, 0.42, 0.03));
                return vec4f(color * (1.0 + heat * 0.6), 1.0 - exp(-hot * 5.0)) * step(abs(q.y), q.x * tan(tint.y)) * near;
            }
            let q = p.xz * 2.0;
            if (kind == 1u) {
                // 퍼져 나가는 고리.
                // 밀려나는 재먼지의 앞머리에서만 불씨가 탄다. 고르지 않게 찢기고 끊긴다.
                let far = length(q);
                let way = q / max(far, 1e-3);
                let front = 0.93 - noise(vec3f(way * 4.5, seed * 40.0 + part)) * 0.12;
                let grain = noise(vec3f(in.world.xz * 1.9, part * 2.5)) * 0.55 + noise(vec3f(in.world.xz * 6.0, 3.0 + part * 4.0)) * 0.45;
                let dust = smoothstep(front - 0.42, front - 0.05, far) * smoothstep(front + 0.05, front - 0.03, far) * smoothstep(0.34, 0.68, grain);
                let line = smoothstep(0.050, 0.0, abs(far - front)) * smoothstep(0.34, 0.62, noise(vec3f(way * 8.0, 2.0 + part * 1.5)));
                let glow = ember(dire(element, 0.62), line * (0.75 + 0.7 * grain) + dust * 0.22);
                return vec4f(vec3f(0.30, 0.27, 0.25) * dusty(grain) * dust * 0.55 + glow, clamp(dust * 0.55 + line * 0.5, 0.0, 1.0)) * min(strength, 1.0);
            }
            if (kind == 2u) {
                // 떨어질 자리. `part`만큼 차오르고, 다 차면 떨어진다.
                let far = length(q);
                let full = smoothstep(part * 0.92 + 0.10, part * 0.92 - 0.10, far + (noise(vec3f(in.world.xz * 2.2, 5.0)) - 0.5) * 0.12);
                let front = smoothstep(0.09, 0.0, abs(far - part * 0.92)) * step(0.01, part);
                let ground = scorched(in.world.xz, (1.0 - far) * in.side.x * 0.5, 0.15 + 0.85 * full, 1.0, tint);
                return vec4f(ground.rgb + ember(tint, front * step(far, 1.0) * 0.9), ground.a) * min(strength, 1.0);
            }
            if (kind == 3u) {
                // 바닥에 번지는 빛무리.
                let far = length(q);
                let mist = noise(vec3f(in.world.xz * 1.2, scene.eye.w * 0.5)) * 0.6 + noise(vec3f(in.world.xz * 3.4, scene.eye.w * 0.9)) * 0.4;
                return beam(dire(element, 0.44 + 0.2 * mist), pow(max(1.0 - far, 0.0), 1.6) * (0.55 + 0.95 * smoothstep(0.28, 0.75, mist)) * strength, 0.35);
            }
            if (kind == 8u) {
                return runway(p.xz * in.side.xz, in.side.xz, part, strength, in.world.xz);
            }
            if (kind == 9u) {
                return arc(q, strength);
            }
            if (kind == 12u) {
                // 무너질 땅. 판 전체가 굵게 갈라지고 틈으로 붉게 단 속이 비친다. 맞는 자리와 달리 테두리가 없고 조각이 크다.
                // 색에는 (고리의 반지름, 토막의 반각)이 온다. 반지름이 0이면 네모 그대로다.
                let c = p.xz * in.side.xz + vec2f(tint.x, 0.0);
                if (tint.x > 0.0 && abs(c.y) > c.x * tan(tint.y)) {
                    return vec4f(0.0);
                }
                let at = in.world.xz * 0.55;
                let crack = shards(at + (vec2f(noise(vec3f(at * 3.0, 3.0)), noise(vec3f(at * 3.0, 9.0))) - 0.5) * 0.45).x;
                // 먼 섬에서도 금이 보이게 멀수록 굵어진다.
                let wide = 0.055 + 0.0011 * distance(in.world, scene.eye.xyz);
                let coal = noise(vec3f(in.world.xz * 2.4, scene.eye.w * 0.9));
                let gap = smoothstep(wide * 1.5, wide * 0.8, crack);
                let halo = exp(-crack / wide * 0.9);
                if (tint.z > 0.0) {
                    // 너새의 지붕. 돌이 무게를 못 이겨 갈라질 뿐이라 빛나지 않고, 틈이 점점 벌어진다.
                    let open = wide * (0.25 + 1.35 * tint.z);
                    let split = smoothstep(open * 1.25, open * 0.75, crack);
                    let dust = exp(-crack / wide * 0.6) * 0.35 * tint.z;
                    return vec4f(vec3f(0.30, 0.28, 0.25) * dust * (1.0 - split) + vec3f(0.006), max(dust, split * 0.96)) * near;
                }
                let light = ember(WARN, halo * halo * 0.30 + gap * (0.35 + 1.9 * coal * coal));
                return vec4f(light + vec3f(0.012, 0.010, 0.010), clamp(0.86 + halo * 0.10 + gap, 0.0, 0.97)) * near;
            }
            if (kind == 13u) {
                // 불 밑에서 이글대는 숯. 씨앗이 있으면 둥글게 깔린다.
                let size = in.side.xz * 0.5;
                let e = select(min(size.x - abs(p.x) * in.side.x, size.y - abs(p.z) * in.side.z), size.x * (1.0 - length(q)), seed > 0.0);
                let breath = noise(vec3f(in.world.xz * 1.3, scene.eye.w * 0.9)) * 0.55 + noise(vec3f(in.world.xz * 4.3, scene.eye.w * 1.7)) * 0.45;
                // 재를 뒤집어쓴 숯덩이의 틈마다 속불이 붉게 비친다.
                let lump = noise(vec3f(in.world.xz * 7.0, 4.0)) * 0.6 + noise(vec3f(in.world.xz * 15.0, 8.0)) * 0.4;
                let heat = smoothstep(0.32, 0.72, breath) * (0.03 + 0.34 * pow(smoothstep(0.25, 0.75, lump), 2.0));
                return vec4f(vec3f(0.012, 0.009, 0.008) + burn(heat) * 0.95, 0.92) * smoothstep(0.02, 0.45, e + (breath - 0.5) * 0.3) * strength;
            }
            if (kind == 10u) {
                // 달아오르는 네모난 바닥
                let e = in.side.xz * 0.5 - abs(p.xz * in.side.xz);
                return scorched(in.world.xz, min(e.x, e.y), 0.1 + 0.9 * part, 1.0, tint) * min(strength, 1.0);
            }
            if (kind == 11u) {
                // 둥글게 휜 띠의 한 토막. 색에는 (반지름, 토막의 반각, 맞는 반폭)이 온다. `part`는 지나온 갈매기고 씨앗은 가는 쪽이다.
                let c = p.xz * in.side.xz + vec2f(tint.x, 0.0);
                if (abs(c.y) > c.x * tan(tint.y)) {
                    return vec4f(0.0);
                }
                let side = length(c) - tint.x;
                let inside = tint.z - abs(side);
                let ground = scorched(in.world.xz, inside, 0.7, 1.0, WARN);
                let along = atan2(c.y, c.x) * tint.x / 1.9 * select(1.0, -1.0, (in.form >> 8u & 1u) == 1u);
                let arrow = fract(part + along + abs(side) * 0.29 - scene.eye.w * 1.7);
                let chevron = smoothstep(0.56, 0.66, arrow) * smoothstep(0.98, 0.88, arrow) * smoothstep(0.0, tint.z * 0.4, inside) * step(0.001, seed);
                return vec4f(ground.rgb + ember(WARN, chevron * (0.30 + 0.40 * noise(vec3f(in.world.xz * 5.0, scene.eye.w)))), max(ground.a, chevron * 0.6)) * near;
            }
            // 돌바닥에 지져 새긴 진. 금마다 달아올랐다 식고, 군데군데 재에 묻혀 끊긴다.
            let ink = clamp(rune(q, element, part), 0.0, 1.0);
            let bite = noise(vec3f(in.world.xz * 2.3, 4.0)) * 0.6 + noise(vec3f(in.world.xz * 9.0, 8.0)) * 0.4;
            let coal = noise(vec3f(in.world.xz * 3.0, scene.eye.w * 1.5));
            let line = smoothstep(0.30, 0.95, ink) * smoothstep(0.30, 0.48, bite);
            let soot = smoothstep(1.0, 0.72, length(q) + (bite - 0.5) * 0.25) * (0.34 + 0.36 * bite);
            let glow = ember(dire(element, 0.64), line * (0.65 + 1.0 * coal) + soot * coal * 0.30);
            return vec4f(vec3f(0.010, 0.009, 0.010) * soot + glow, max(soot, line * 0.9)) * min(strength, 1.0);
        }
        case STREAM: {
            // 물길을 따라온 거리와 둘레. 결은 사람을 싣는 빠르기로 흐르고 나선으로 감긴다.
            let far = tint.x + (p.y + 0.5) * tint.y;
            let angle = atan2(p.z, p.x) + far * 0.24 - scene.eye.w * 0.5;
            let ring = vec2f(cos(angle), sin(angle));
            let time = scene.eye.w;
            let broad = noise(vec3f(ring.x * 2.8, far * 0.30 - time * 3.5, ring.y * 2.8));
            let fine = noise(vec3f(ring.x * 8.5, far * 0.55 - time * 6.6, ring.y * 8.5));
            let wisp = smoothstep(0.50, 0.80, broad * 0.62 + fine * 0.38);
            // 앞으로 달려 나가는 밝은 물결이 어디로 가는지 알린다. 앞은 둥근 촉처럼 또렷하고 뒤로 길게 흐려져, 멎은 그림에서도 앞뒤가 읽힌다.
            let crest = fract((far + edge * edge * 3.4 + broad * 0.7) / 13.0 - time * 1.05);
            let pulse = smoothstep(0.35, 0.96, crest) * smoothstep(1.0, 0.965, crest);
            let rim = pow(edge, 2.2);
            // 눈 가까이에서는 비워, 물길 속의 사람과 그 너머가 비친다.
            let clear = 0.22 + 0.78 * smoothstep(5.0, 17.0, distance(in.world, scene.eye.xyz));
            let light = wisp * (0.22 + 0.50 * pulse) + rim * (0.14 + 0.18 * broad) + pulse * pulse * (0.10 + 0.22 * fine);
            // 토막의 양 끝에서 비울 만큼
            let shown = mix(f32(in.form & 255u), f32(in.form >> 8u & 255u), p.y + 0.5) / 255.0;
            return beam(ramp(WIND, 0.34 + wisp * 0.30 + pulse * 0.25), light * strength * clear * shown, 0.22);
        }
        case TRAIL: {
            if (kind == 1u) {
                return slash(in, element, part, strength);
            }
            if (in.side.y < -0.9) {
                return vec4f(0.0);
            }
            let y = p.y + 0.5;
            let angle = atan2(p.z, p.x);
            let streak = noise(vec3f(cos(angle) * 2.6, y * 3.0 - scene.eye.w * 9.0 + seed * 50.0, sin(angle) * 2.6));
            let body = pow(facing, 1.2) * pow(1.0 - y, 1.1) * smoothstep(0.0, 0.08, y) * (0.30 + 0.95 * smoothstep(0.35, 0.75, streak));
            // 앞은 달아오르고, 끌린 끝은 식은 연기다.
            return beam(dire(element, 0.74 - y * 0.62 + (streak - 0.5) * 0.5), body * strength * (0.45 + 0.55 * streak), 0.75);
        }
        case FIN: {
            let y = p.y + 0.5;
            let ray = pow(0.5 + 0.5 * cos(p.x * 46.0 / (0.4 + y)), 3.0);
            let drift = noise(vec3f(p.xy * 5.0, scene.eye.w * 0.9));
            let shine = smoothstep(0.62, 0.85, drift);
            return beam(dire(element, 0.20 + y * 0.30 + ray * 0.18 + edge * 0.20 + shine * 0.22), 0.80 * strength, 0.90);
        }
        default: { return vec4f(1.0, 0.0, 1.0, 1.0); }
    }
}

// 어두운 껍질 사이로 뜨거운 금이 흐른다. 바탕의 색이 남아야 무엇이 위험한지 읽힌다.
fn energy(in: Varying, normal: vec3f, view: vec3f) -> vec3f {
    let time = scene.eye.w;
    let broad = noise(in.world * 1.5 - vec3f(0.0, time * 1.6, 0.0));
    let fine = noise(in.world * 3.7 + vec3f(time * 1.1, -time * 2.2, 0.0));
    let vein = smoothstep(0.10, 0.0, abs(broad - fine));
    let edge = 1.0 - abs(dot(normal, view));
    let hot = mix(in.color.rgb, vec3f(1.0), 0.45);
    return in.color.rgb * (0.50 + 0.80 * broad) + hot * vein * vein * 1.5 + in.color.rgb * edge * edge * 1.3;
}

// 정령의 몸. `form`에는 속빛, 가장자리 빛, 맑기, 윤기, 흐름의 세기(4비트씩)와 흐름의 종류(2비트), 저마다 다른 때(8비트)가 차례로 담긴다.
// 정점 색은 이미 두 빛깔로 칠해져 있으므로, 여기서는 수채화처럼 빛을 넓게 번지게 한다.
fn spirit(in: Varying, base: vec3f, o: Surface, normal: vec3f, view: vec3f, sun: f32) -> vec3f {
    let dial = vec4f(vec4u(in.form, in.form >> 4u, in.form >> 8u, in.form >> 12u) & vec4u(15u)) / 15.0;
    let glow = dial.x;
    let clear = dial.z;
    let flow = f32(in.form >> 16u & 15u) / 15.0;
    let seed = f32(in.form >> 22u & 255u) * 0.37;
    let time = scene.eye.w + seed;
    let p = in.local;
    let facing = max(dot(normal, -view), 0.0);
    let edge = 1.0 - facing;
    let high = max(max(base.r, max(base.g, base.b)), 0.02);
    // 제 빛깔을 띤 채 환해진 색. 그냥 흰색을 더하면 뿌옇게 뜬다.
    let bright = mix(base / high, vec3f(1.0), 0.35);

    let stroke = mix(0.86, 1.10, wrap(o, PAINT_PICTURE, 1.3).r);
    let up = smoothstep(-0.9, 0.8, normal.y * 0.8 + p.y * 0.7);
    var paint = base * stroke * mix(vec3f(0.66, 0.68, 0.90), vec3f(1.12, 1.07, 0.96), up);
    // 맑은 몸은 가운데가 깊고 가장자리로 빛이 샌다.
    paint *= mix(1.0, mix(1.30, 0.80, facing * facing), clear);

    let wide = smoothstep(-0.75, 1.0, dot(normal, scene.sun.xyz)) * 0.6 + sun * 0.4;
    let lit = mix(vec3f(0.50, 0.52, 0.66), vec3f(1.14, 1.10, 1.00), wide);
    var color = paint * mix(lit, vec3f(1.05), glow * 0.75) + base * glow * 0.30 * facing;
    // 해를 등진 쪽으로 스며 나오는 빛
    let through = pow(max(dot(view, scene.sun.xyz), 0.0), 2.0) * 0.5 + 0.35 * edge;
    color += bright * high * clear * through * (1.0 - 0.6 * sun) * 0.7;

    if (flow > 0.0) {
        switch (in.form >> 20u & 3u) {
            // 위로 핥아 오르는 불길
            case 0u: {
                let q = p * vec3f(4.5, 2.4, 4.5) - vec3f(0.0, time * 1.7, 0.0);
                let tongue = noise(q + noise(q * 1.7) * 1.4);
                color = mix(color, bright * 1.15, smoothstep(0.50, 0.80, tongue) * flow * 0.75);
                color *= 1.0 - 0.35 * flow * smoothstep(0.45, 0.20, tongue);
            }
            // 물속의 빛그물
            case 1u: {
                let web = abs(noise(p * 4.2 + vec3f(0.0, time * 0.45, 0.0)) - noise(p * 4.2 + vec3f(5.0, -time * 0.35, time * 0.25)));
                color += bright * high * pow(smoothstep(0.16, 0.0, web), 2.0) * flow * 0.45;
            }
            // 얼음과 보석 속에서 반짝이는 점과 훑고 가는 빛
            case 2u: {
                let cell = floor(p * 13.0);
                let luck = random(cell + 60.0);
                let dot_ = smoothstep(0.42, 0.05, length(fract(p * 13.0) - 0.5));
                color += bright * step(0.90, luck) * dot_ * pow(0.5 + 0.5 * sin(time * 2.2 + luck * 90.0), 6.0) * flow * 1.4;
                color += bright * pow(0.5 + 0.5 * sin((p.x + p.y * 1.4 + p.z * 0.6) * 5.0 - time * 1.3), 14.0) * flow * 0.30;
            }
            // 천천히 도는 연기
            default: {
                let q = p * 2.8 + vec3f(sin(time * 0.35), -time * 0.30, cos(time * 0.30));
                let cloud = noise(q + noise(q * 2.1 + 4.0) * 1.8);
                color = mix(color * (1.0 - 0.45 * flow), color + bright * high * 0.30, smoothstep(0.28, 0.72, cloud) * flow + 1.0 - flow);
            }
        }
    }
    // 젖은 몸에 맺힌 붓 자국 같은 빛
    let spark = max(dot(reflect(view, normal), scene.sun.xyz), 0.0);
    color += (vec3f(0.75) + bright * 0.25) * (smoothstep(0.955, 0.975, spark) * 0.65 + pow(spark, 9.0) * 0.16) * dial.w * smoothstep(0.02, 0.15, high);
    // 윤곽을 두르는 빛. 아래쪽은 바닥에 묻히게 옅다.
    color += mix(bright, vec3f(1.0), 0.25) * pow(edge, 2.6) * dial.y * mix(0.35, 0.95, normal.y * 0.5 + 0.5);
    return color;
}

// 눈과 사람 사이를 막은 벽을 사람 둘레만 점점이 비운다. 사람이 딛거나 내려다보는 바닥은 비우지 않는다.
// 눈앞을 스치는 벽과 소품은 통째로 비운다. 두 사람보다 높은 윗면도 비워야 창틀의 가로대만 허공에 남지 않는다.
fn opened(in: Varying) -> bool {
    var open = 0.0;
    // 촛불은 촛대와 함께 비워야 불꽃만 허공에 남지 않는다.
    let small = in.material == PLAIN && in.form != SOIL || in.material == GLOW || in.material == WOOD || in.material == BRICK && in.half.x == 0.0;
    let whole = in.form == WHOLE || in.material == PLAIN && in.form == CLOTH;
    let scan = in.material == PLAIN && (in.form == SCAN || in.form == LEAF || in.form == NET);
    let above = in.world.y > max(scene.heroes[0].y, scene.heroes[1].y) + 1.0;
    // 두 사람의 발밑에 깔린 발판과 새김돌은 아무것도 가리지 않는다. 비우면 속의 빛만 둥근 판으로 남는다.
    let feet = min(select(1e9, scene.heroes[0].y, scene.heroes[0].w != 0.0), select(1e9, scene.heroes[1].y, scene.heroes[1].w != 0.0));
    if (in.material == PLAIN && (in.form == PRICED || in.form == KEPT || in.form == LUCENT && in.world.y < feet - 0.35)) {
        return false;
    }
    if (whole || in.normal.y < 0.5 || in.world.y > scene.eye.y - 0.7 || (small && (in.form == LUCENT || above))) {
        var reach = select(2.0, 3.0, small);
        if (whole) {
            reach = 4.5;
        }
        // 사진으로 뜬 집과 나무는 카메라가 피하므로 눈에 닿을 때만 비운다.
        // 연출의 화면에서는 눈에 닿을 만큼 가까운 것만 비운다.
        let film = 1.0 + 0.75 * min(scene.heroes[0].w, min(scene.heroes[1].w, 0.0));
        open = smoothstep(select(reach + 2.0, 1.6, scan) * film, select(reach, 0.6, scan) * film, distance(in.world, scene.eye.xyz));
    }
    // 구덩이에 빠지면 눈이 축대 속으로 들어간다.
    if (in.material == BRICK && in.form == FAR) {
        open = smoothstep(9.0, 6.0, distance(in.world, scene.eye.xyz));
    }
    // 가는 등불은 사람을 가리지 않는다. 기둥만 비우면 지붕이 허공에 남는다.
    for (var i = select(0, 3, whole); i < 3; i++) {
        let hero = scene.heroes[i];
        let to = hero.xyz - scene.eye.xyz;
        let far = length(to);
        let way = in.world - scene.eye.xyz;
        let deep = dot(way, to) / far;
        // 저장 등불은 사람을 가릴 만큼 굵지 않다. 토막만 비우면 지붕이 허공에 남는다.
        if (whole || hero.w <= 0.0 || deep < 0.0 || deep > far - 0.6 || (in.normal.y > 0.5 && in.world.y < hero.y) || (scan && in.world.y < hero.y - 0.7 && scene.eye.y > hero.y)) {
            continue;
        }
        let wide = 1.0 + (hero.w - 1.0) * 1.6;
        open = max(open, smoothstep(2.4 * wide, 1.3 * wide, distance(way * (far / max(deep, 0.01)), to)));
    }
    let cell = vec2u(in.clip.xy) & vec2u(3u);
    let odd = cell.x ^ cell.y;
    let step = f32((odd & 1u) * 8u + (cell.y & 1u) * 4u + (odd >> 1u) * 2u + (cell.y >> 1u));
    return open > (step + 0.5) / 16.0;
}

fn emptied(in: Varying) -> bool {
    return in.still == 1u && (in.material <= BRICK && in.material != SKY && (in.material != GLOW || in.form == BURNING) || in.material <= BUBBLE && in.form == WHOLE) && opened(in);
}

// 비워질 수 있는 가까운 것의 깊이만 먼저 깐다. 색은 `fs_solid`가 남은 자리에만 칠한다.
@fragment
fn fs_carve(in: Varying) -> @builtin(sample_mask) u32 {
    let at = slopes(in);
    if (emptied(in)) {
        discard;
    }
    if (in.material == PLAIN && (in.form == LEAF || in.form == NET)) {
        // 덮인 만큼만 표본을 남겨 잎의 가장자리를 다듬는다. 한 번만 뽑을 때는 첫 표본이 절반에서 갈린다.
        let part = array(0u, 4u, 9u, 13u, 15u)[u32(cover(in.uv, in.layer, at.uv_dx, at.uv_dy) * 4.0 + 0.5)];
        if (part == 0u) {
            discard;
        }
        return part;
    }
    return 0xffffffffu;
}

// 불투명한 것. `discard`가 하나라도 있으면 애플의 GPU가 가려진 픽셀까지 모두 칠하므로 여기서는 쓰지 않는다.
@fragment
fn fs_solid(in: Varying) -> @location(0) vec4f {
    return paint(in, slopes(in));
}

@fragment
fn fs(in: Varying) -> @location(0) vec4f {
    let at = slopes(in);
    let view = normalize(in.world - scene.eye.xyz);
    if (in.material == GLOW && in.form == POUR) {
        // 보간하며 어긋난 끝자리가 줄기를 점선으로 끊지 않게 한다.
        return pour(view, round(in.color.r * 10.0) * 0.1, round(in.color.g));
    }
    if (emptied(in)) {
        discard;
    }
    if (in.material == SKY) {
        if (scene.sun.w > 0.0) {
            return vec4f(night(view), 1.0);
        }
        return vec4f(outside(view), 1.0);
    }
    if (in.material == GLOW && in.form == PLATE) {
        // 벽돌이 뭉개지지 않게 조금 더 큰 그림에서 읽는다.
        return castle(in, at.uv_dx * 0.6, at.uv_dy * 0.6, view);
    }
    if (in.material == HALL) {
        tint = in.color.rgb;
        // `props.py`의 문틀 안쪽(RADIUS, LEAN, SPRING)만 그린다.
        if (length(vec2f(abs(in.local.x) + 0.55, max(in.local.y - 0.15, 0.0))) > 1.76) {
            discard;
        }
        return vec4f(hall(in.local.xy, in.normal), 1.0);
    }
    return paint(in, at);
}

// 빗줄기 한 겹. 바람에 기운 축을 두른 반지름 `radius`(m)의 통에 줄기를 세로로 흘린다. 깊이는 통의 자리라 집 뒤로 가려진다.
fn pour(view: vec3f, radius: f32, layer: f32) -> vec4f {
    let up = normalize(vec3f(-0.20 * scene.air[2].w, 1.0, -0.08 * scene.air[2].w));
    let right = normalize(cross(up, vec3f(0.0, 0.0, 1.0)));
    let ahead = cross(right, up);
    let flat = vec2f(dot(view, right), dot(view, ahead));
    let wide = max(length(flat), 0.05);
    let count = floor(TAU * radius / (0.045 + 0.010 * radius));
    let turn = (atan2(flat.y, flat.x) / TAU + 0.5) * count;
    let column = floor(turn);
    let luck = random(vec3f(column, layer * 17.0, 3.0));
    let y = dot(view, up) / wide * radius;
    let tall = 3.2 + radius * 0.10;
    let fall = y / tall + scene.eye.w * (8.5 + 2.5 * luck) / tall + luck * 61.0;
    if (random(vec3f(column, floor(fall), layer + 31.0)) > scene.air[3].w * 0.62) {
        return vec4f(0.0);
    }
    // 한 화소보다 가는 줄기는 넓히는 대신 흐리게 그린다.
    let lens = length(vec3f(scene.view_proj[0].y, scene.view_proj[1].y, scene.view_proj[2].y));
    let pixel = 2.0 / (lens * scene.rect.w) * length(view) * radius / wide;
    let thick = 0.0035 + 0.002 * luck;
    let drawn = max(thick, pixel * 1.4);
    let across = abs(fract(turn) - 0.5) / count * TAU * radius;
    let along = fract(fall);
    let long = (0.09 + 0.07 * luck) * (1.0 + 0.25 * layer);
    let line = smoothstep(drawn, 0.0, across) * min(thick * 1.6 / drawn, 1.0) * smoothstep(0.0, long * 0.5, along) * smoothstep(long, long * 0.7, along);
    // 바로 위나 아래를 보면 줄기가 한 점에 몰린다.
    let cover = line * smoothstep(0.18, 0.50, wide) * mix(0.95, 0.45, layer / 3.0);
    if (cover < 0.004) {
        return vec4f(0.0);
    }
    let lamp = candles(scene.eye.xyz + view * radius, -view, view, 0.0).lit;
    return vec4f(min(scene.high.rgb * 2.2 + scene.air[3].rgb * 0.8 + lamp * 0.8, vec3f(1.0)), min(cover, 0.7));
}

// 사진에서 뜬 겉. `rough`는 0(물)~1(마른 흙)이고 `pool`은 고인 물이다.
struct Skin {
    base: vec3f,
    normal: vec3f,
    rough: f32,
    pool: f32,
    // 풀잎처럼 성긴 겉은 제 그늘에 빛을 삼킨다.
    sheen: f32,
}

// 세로축으로 비스듬히 돌린 자리. 두 크기의 그림이 같은 줄로 되풀이되지 않게 한다.
fn swung(s: Surface) -> Surface {
    let turn = mat3x3f(vec3f(0.809, 0.0, 0.588), vec3f(0.0, 1.0, 0.0), vec3f(-0.588, 0.0, 0.809));
    return Surface(turn * s.world, turn * s.dx, turn * s.dy, s.weight);
}

// 가까이에서는 `size`로, 멀리서는 `wide`배로 키워 읽는다. 빛깔과, 굴곡과, 높이가 나온다.
fn broad(s: Surface, picture: u32, size: f32, wide: f32, deep: f32, away: f32, flat: vec3f) -> Ground {
    var g = Ground(vec3f(0.0), vec3f(0.0), 0.0, 0.0);
    if (away < 1.0) {
        g = relief(s, picture, size, deep, flat);
        g.base = wrap(s, picture, size);
    }
    if (away > 0.0) {
        // 법선은 돌리지 않은 축에서 읽어야 기울기의 방향이 맞는다.
        let h = relief(s, picture, size * wide, deep, flat);
        g = Ground(mix(g.base, wrap(swung(s), picture, size * wide), away), normalize(mix(g.normal, h.normal, away)), mix(g.mark, h.mark, away), 0.0);
    }
    return g;
}

fn grey(color: vec3f) -> f32 {
    return dot(color, vec3f(0.30, 0.59, 0.11));
}

// 흩어진 깨진 돌 한 켜. `size`(m)의 칸마다 모난 조각 하나가 제멋대로 놓인다. xy는 기울기, z는 돌의 밝기, w는 돌의 가장자리를 1로 친 거리다.
fn shingle(p: vec2f, size: f32) -> vec4f {
    let q = p / size;
    let cell = floor(q);
    var best = 9.0;
    var tilt = vec2f(0.0);
    var hue = 0.0;
    for (var i = 0; i < 9; i++) {
        let c = cell + vec2f(f32(i % 3) - 1.0, f32(i / 3) - 1.0);
        let r = vec2f(grid(vec3i(vec2i(c), 3)), grid(vec3i(vec2i(c), 8)));
        let d = turned(q - c - r, r.x * 40.0);
        // 귀퉁이가 잘린 길쭉한 조각. 크기는 저마다 다르다.
        let wide = 0.22 + 0.34 * r.y * r.y;
        let far = max(max(abs(d.x) * 0.65, abs(d.y)), (abs(d.x + d.y * (r.y - 0.5) * 2.0) + abs(d.y)) * 0.62) / wide;
        if (far < best) {
            best = far;
            hue = fract(r.y * 91.0);
            tilt = (vec2f(fract(r.x * 37.0), fract(r.y * 53.0)) - 0.5) * 1.5;
        }
    }
    return vec4f(tilt, 0.55 + 0.75 * hue, best);
}

// 맨바위산. 200m에서는 기운 지층과 어두운 골이, 40m에서는 턱과 갈라진 금이, 2m에서는 사진의 결이 보인다.
fn crag(s: Surface, flat: vec3f, far: f32, bare: f32) -> Skin {
    // 크기가 서로 나누어떨어지지 않는 세 겹이라 같은 무늬가 줄지어 보이지 않는다.
    let fine = broad(s, CLIFF_PICTURE, 3.7, 3.3, 1.1, smoothstep(14.0, 60.0, far), flat);
    let large = relief(apart(s), CLIFF_PICTURE, 23.0, 2.0, flat);
    let huge = relief(s, CLIFF_PICTURE, 83.0, 2.2, flat);
    let away = smoothstep(60.0, 220.0, far);
    // 비스듬히 누워 크게 휘고, 바위 덩어리마다 어긋난 지층.
    let axis = vec3f(0.36, 1.0, -0.20);
    let fold = noise(s.world / 74.0) * 34.0 + noise(s.world / 9.0) * 1.5 + (large.mark - 0.5) * 5.0 + (huge.mark - 0.5) * 9.0;
    let raw = dot(s.world, axis) + fold;
    // 켜의 두께는 제각각이고, 몇 켜만 턱으로 드러난다.
    let high = raw + noise(vec3f(raw / 7.0, 3.0, 1.0)) * 7.5;
    let band = high / 6.1;
    let part = fract(band);
    let layer = i32(floor(band));
    let hue = grid(vec3i(layer, 5, 1));
    let blur = (abs(dot(s.dx, axis)) + abs(dot(s.dy, axis))) / 6.1;
    let shown = smoothstep(0.30, 0.62, noise(s.world / 27.0 + 40.0) + (grid(vec3i(layer, 9, 4)) - 0.5) * 0.7);
    let clear = smoothstep(0.7, 0.2, blur) * bare * shown * smoothstep(0.995, 0.90, flat.y);
    let ledge = smoothstep(0.62, 0.86, part) * smoothstep(1.0, 0.95, part);
    let under = smoothstep(0.20, 0.0, part) + smoothstep(0.975, 1.0, part);
    let thin = noise(vec3f(raw * 1.9, s.world.x * 0.07, s.world.z * 0.07));
    // 물이 깎아 내린 골. 세로로 길게 늘인 잡음의 마루를 따라 어둡게 흐르고, 밑에는 밝은 돌가루가 쌓인다.
    let bend = s.world + vec3f(noise(s.world / 37.0) * 26.0, 0.0, noise(s.world / 33.0 + 7.0) * 26.0);
    let run = 1.0 - abs(noise(vec3f(bend.x / 29.0, s.world.y / 170.0, bend.z / 29.0)) * 2.0 - 1.0);
    let rill = 1.0 - abs(noise(vec3f(bend.x / 8.3, s.world.y / 47.0, bend.z / 8.3) + 9.0) * 2.0 - 1.0);
    let steep = smoothstep(0.95, 0.72, flat.y);
    let gully = max(smoothstep(0.74, 0.97, run + (large.mark - 0.5) * 0.25), smoothstep(0.84, 1.0, rill) * 0.55) * steep * bare;

    var normal = normalize(fine.normal + (large.normal - flat) * mix(0.35, mix(0.85, 0.65, away), bare) + (huge.normal - flat) * bare * mix(0.65, 1.2, away));
    normal = normalize(normal + vec3f(0.0, ledge * 0.60 - under * 0.45, 0.0) * clear);
    // 차가운 회색 바위에 켜마다 누렇고 푸른 기가 옅게 돈다.
    let own = mix(vec3f(grey(fine.base)), fine.base, 0.08) * mix(0.55, 1.15, fine.mark);
    var base = own * mix(1.45, 2.25, stain(s.world + 40.0, 11.0)) * mix(1.0, mix(mix(0.70, 1.22, large.mark), 1.0, away * 0.75) * mix(0.78, 1.24, huge.mark), bare);
    base *= mix(vec3f(1.0), mix(vec3f(0.80, 0.85, 0.92), vec3f(1.14, 1.05, 0.93), hue) * mix(0.82, 1.14, thin), bare * smoothstep(0.7, 0.2, blur));
    base *= (1.0 - 0.66 * gully) * (1.0 - 0.45 * under * clear);
    // 깊은 금은 빛이 들지 않는다.
    base *= mix(1.0, mix(mix(0.40, 1.0, away * 0.75), 1.0, smoothstep(0.12, 0.40, large.mark)) * mix(0.68, 1.0, smoothstep(0.10, 0.38, huge.mark)), bare);
    // 턱에 마른 지의류와 돌가루가 앉는다.
    let lichen = smoothstep(0.55, 0.85, normal.y + (noise(s.world / 1.7) - 0.5) * 0.5) * mix(0.50, 0.30, bare);
    base = mix(base, mix(vec3f(0.092, 0.088, 0.052), vec3f(0.150, 0.144, 0.130), bare * noise(s.world / 13.0)) * (0.5 + fine.mark), lichen);
    return Skin(base, normal, mix(0.78, 0.62, gully), 0.0, mix(0.8, 0.35, away));
}

// 자리만 비켜 읽는다. 축은 그대로라 기울기의 방향이 맞는다.
fn apart(s: Surface) -> Surface {
    return Surface(s.world + vec3f(13.7, 5.3, 41.9), s.dx, s.dy, s.weight);
}

fn soil(in: Varying, s: Surface, flat: vec3f, far: f32) -> Skin {
    let away = smoothstep(25.0, 90.0, far);
    let blot = stain(s.world, 3.1);
    let field = stain(s.world + 90.0, 23.0);
    let path = in.color.a;
    // 맨바위산에서는 편편하고 움푹한 데에만 흙이 남는다. 길은 바위 위로도 난다.
    let bare = clamp(in.uv.x, 0.0, 1.0) * smoothstep(0.45, 0.10, path);
    let steep = 1.0 - flat.y + (blot - 0.5) * 0.16 + (field - 0.5) * 0.14;
    let rocky = smoothstep(0.20, 0.32, steep + bare * (0.10 + 0.26 * smoothstep(0.75, 0.35, field)));
    var out = Skin(vec3f(0.0), vec3f(0.0), 0.0, 0.0, 1.0);
    if (rocky < 1.0) {
        let g = broad(s, GRASS_PICTURE, 2.9, 6.0, 0.9, away, flat);
        // 버려진 땅의 마른 풀. 누렇고 성겨서 사이로 흙이 드러난다.
        let tuft = noise(s.world / 0.62) * 0.55 + noise(s.world / 0.21) * 0.45;
        let tone = mix(vec3f(0.172, 0.158, 0.108), vec3f(0.262, 0.226, 0.150), clamp(field * 0.75 + (blot - 0.5) * 0.5, 0.0, 1.0));
        let dead = mix(g.base, vec3f(grey(g.base)), 0.82) * tone * mix(0.50, 1.20, g.mark);
        let dust = mix(vec3f(0.100, 0.082, 0.064), vec3f(0.158, 0.134, 0.106), blot) * mix(0.50, 1.35, grey(g.base));
        let lush = mix(0.62, 0.36, bare) + (field - 0.5) * 0.35;
        let grass = smoothstep(-0.16, 0.16, lush - mix(tuft * 0.8 + g.mark * 0.2, 0.42, away));
        out = Skin(mix(dust, dead, grass), g.normal, 0.80, 0.0, mix(0.50, 0.35, grass));
        if (bare > 0.0) {
            // 바위 밑에 흘러내려 쌓인 돌무더기. 멀어지면 고른 회색으로 뭉갠다.
            let close = smoothstep(70.0, 25.0, far);
            var heap = vec3f(0.0, 0.0, 0.80);
            if (close > 0.0) {
                // 큰 돌은 잔돌 위에 얹혀 둘레에 그늘을 드리운다.
                let grit = shingle(s.world.zx + 31.0, 0.10);
                let block = shingle(s.world.xz, 0.36);
                var near = mix(vec3f(0.0, 0.0, 0.34), grit.yxz, smoothstep(1.05, 0.85, grit.w));
                near.z *= mix(0.35, 1.0, smoothstep(0.95, 1.55, block.w));
                near = mix(near, block.xyz * vec3f(1.0, 1.0, mix(1.15, 0.75, smoothstep(0.55, 1.0, block.w))), smoothstep(1.03, 0.95, block.w));
                heap = mix(heap, near, close);
            }
            let stones = vec3f(0.205, 0.200, 0.190) * heap.z * mix(0.72, 1.18, blot) * mix(0.65, 1.30, grey(g.base));
            let pile = bare * smoothstep(-0.10, 0.12, 0.66 - lush * 0.55 + (blot - 0.5) * 0.8 - tuft * 0.25);
            let turn = normalize(flat + vec3f(heap.x, 0.0, heap.y) * 0.80 * close + (g.normal - flat) * 0.4);
            out = Skin(mix(out.base, stones, pile), normalize(mix(out.normal, turn, pile)), mix(out.rough, 0.68, pile), 0.0, mix(out.sheen, 0.8, pile));
        }
        // 길의 가장자리는 풀포기 사이로 흙이 들쭉날쭉 스민다. 길에서 먼 풀밭에는 흙이 없다.
        let ragged = ((blot - 0.5) * 0.7 + (0.5 - g.mark) * 0.7) * min(4.0 * path * (1.0 - path) + 0.1, 1.0);
        let mud = smoothstep(0.38, 0.62, path + ragged) * step(0.02, path);
        if (mud > 0.0) {
            // 바위의 금이 비치지 않게 굴곡은 옅게 두고, 잔 부스러기는 풀밭의 그림에서 빌린다.
            let dirt = broad(s, CLIFF_PICTURE, 3.1, 6.0, 0.20, away, flat);
            let grit = mix(1.0, grey(dirt.base) * 7.5, 0.30) * mix(0.45, 1.45, grey(g.base));
            let base = mix(vec3f(0.125, 0.094, 0.067), vec3f(0.200, 0.158, 0.116), blot) * grit;
            let low = stain(s.world + 17.0, 2.4) + (0.5 - dirt.mark) * 0.12 + (0.5 - g.mark) * 0.10;
            let sunk = smoothstep(0.35, 0.66, low);
            let seep = smoothstep(0.72, 0.78, low) * smoothstep(0.955, 0.985, flat.y) * step(0.01, scene.misc.y);
            let pool = max(seep, clamp(in.uv.y, 0.0, 1.0));
            var still = flat;
            if (skied() && scene.air[3].w > 0.0 && pool > 0.0) {
                still = normalize(flat + drops(s.world.xz) * smoothstep(40.0, 8.0, far) * scene.air[3].w);
            }
            if (in.uv.y > 0.5) {
                // 높은 덮개의 틈에서 드문드문 떨어지는 물방울이 넓은 동그라미를 낸다.
                still = normalize(flat + drops(s.world.xz * 0.22) * 0.16);
            }
            let normal = normalize(mix(normalize(dirt.normal + (g.normal - flat) * 0.9), still, pool));
            out = Skin(mix(out.base, base * mix(1.0, 0.72, sunk), mud), normalize(mix(out.normal, normal, mud)), mix(out.rough, mix(0.75, 0.50, sunk), mud), pool * mud, mix(out.sheen, 0.60, mud));
        }
    }
    if (rocky > 0.0) {
        let rock = crag(s, flat, far, bare);
        out = Skin(mix(out.base, rock.base, rocky), normalize(mix(out.normal, rock.normal, rocky)), mix(out.rough, rock.rough, rocky), out.pool * (1.0 - rocky), mix(out.sheen, 1.0, rocky));
    }
    out.base *= in.color.rgb;
    return out;
}

// 웅덩이에 떨어진 빗방울이 퍼뜨리는 동그라미의 기울기.
fn drops(p: vec2f) -> vec3f {
    var sum = vec2f(0.0);
    for (var i = 0; i < 2; i++) {
        let q = p / 0.34 + f32(i) * 17.3;
        let cell = floor(q);
        let life = scene.eye.w * 1.4 + grid(vec3i(vec2i(cell), i)) * 9.0;
        let luck = vec2f(grid(vec3i(vec2i(cell), i32(floor(life)) + 60)), grid(vec3i(vec2i(cell), i32(floor(life)) + 7000)));
        let d = q - cell - 0.3 - 0.4 * luck;
        let far = length(d);
        let ring = (far - fract(life) * 0.42) * 26.0;
        sum += d / max(far, 0.01) * sin(ring) * exp(-ring * ring * 0.12) * (1.0 - fract(life)) * smoothstep(0.5, 0.35, max(abs(q.x - cell.x - 0.5), abs(q.y - cell.y - 0.5)));
    }
    return vec3f(sum.x, 0.0, sum.y) * 0.30;
}

// 사진으로 뜬 겉과 땅. 거칠기를 따라 빛나야 젖은 나무와 회벽과 돌이 저마다 다르게 보인다.
fn photo(in: Varying, s: Surface, at: Slopes, picture: vec3f, round: vec3f, view: vec3f) -> vec3f {
    let far = distance(in.world, scene.eye.xyz);
    // 잎과 홑겹의 벽은 뒤에서 보면 법선을 뒤집는다.
    let face = cross(at.world_dx, at.world_dy);
    let flat = select(round, -round, dot(face, view) * dot(face, round) > 0.0);
    let leaf = in.form == LEAF;
    var skin: Skin;
    if (in.form == SOIL) {
        skin = soil(in, s, flat, far);
    } else {
        // 접선은 정점에 담지 않고 화면의 미분에서 구한다. `hand`는 화면의 y가 아래로 자라는 것을 바로잡는다.
        let read = textureSampleGrad(pictures, picture_sampler, in.uv, in.layer + 1u, at.uv_dx, at.uv_dy).rgb;
        let m = read.xy * 2.0 - 1.0;
        let p = cross(at.world_dy, flat);
        let q = cross(flat, at.world_dx);
        let hand = sign(dot(at.world_dx, p));
        let t = (p * at.uv_dx.x + q * at.uv_dy.x) * hand;
        let b = (p * at.uv_dx.y + q * at.uv_dy.y) * hand;
        let k = inverseSqrt(max(max(dot(t, t), dot(b, b)), 1e-20));
        let normal = normalize((t * m.x - b * m.y) * k + flat * sqrt(max(1.0 - dot(m, m), 0.01)));
        skin = Skin(max(in.color.rgb, vec3f(0.0)) * picture * 1.15, normal, read.z, 0.0, select(1.0, 0.6, leaf));
        if (in.form == VALE) {
            // 바위는 세 방향에서 입혀 절벽에서도 늘어지지 않는다. 두 크기를 섞어 되풀이를 감춘다.
            let steep = smoothstep(0.86, 0.66, flat.y);
            // 하늘을 비추는 내에는 입히지 않는다.
            let dry = 1.0 - smoothstep(0.96, 0.98, flat.y) * smoothstep(1.15, 1.35, picture.b / max(picture.r, 0.001));
            let mean = vec2f(textureSampleLevel(pictures, picture_sampler, vec2f(0.5), CLIFF_PICTURE, 10.0).g, textureSampleLevel(pictures, picture_sampler, vec2f(0.5), GRASS_PICTURE, 10.0).g);
            let rock = relief(s, CLIFF_PICTURE, 13.0, 1.5, flat);
            let crag = wrap(s, CLIFF_PICTURE, 13.0).g / mean.x * wrap(s, CLIFF_PICTURE, 41.0).g / mean.x;
            let turf = wrap(s, GRASS_PICTURE, 7.0).g / mean.y * wrap(s, GRASS_PICTURE, 29.0).g / mean.y;
            skin.base *= mix(1.0, mix(mix(1.0, turf, 0.55), mix(1.0, crag, 0.70), steep), dry);
            skin.normal = normalize(mix(flat, rock.normal, steep));
        }
    }
    // 비는 위를 보는 면을 고루 적시고, 처마 밑은 얼룩으로만 젖는다.
    let damp = select(scene.misc.y, 0.0, in.form == DRY) * mix(0.25, 1.0, smoothstep(-0.1, 0.8, flat.y)) * mix(0.55, 1.0, stain(s.world, 2.7));
    var base = skin.base * mix(1.0, 0.70, damp * step(0.5, 1.0 - f32(leaf)));
    if (leaf) {
        // 어두운 밤에는 잎의 풀빛도 바랜다.
        base = mix(vec3f(grey(base)), base, mix(0.35, 1.0, smoothstep(0.10, 0.40, scene.high.g)));
    }
    var rough = mix(skin.rough, skin.rough * 0.50, damp);
    // 먼 곳의 잔결은 화소마다 켜졌다 꺼지므로 무디게 한다.
    // 인물의 매끈한 눈알에서는 해가 흰 점으로 부서지므로 더 무디게 둔다.
    rough = clamp(mix(rough, max(rough, 0.75), smoothstep(12.0, 60.0, far)), select(select(0.12, 0.45, in.form == DRY), 0.38, leaf), 1.0);
    rough = mix(rough, 0.05, skin.pool);
    base *= mix(1.0, 0.45, skin.pool) * select(1.0, 0.25, in.form == SOIL && in.uv.y > 0.5);
    let normal = skin.normal;
    var direct = dot(normal, scene.sun.xyz);
    if (in.form == VALE) {
        direct *= smoothstep(-0.05, 0.30, dot(flat, scene.sun.xyz));
    } else if (in.form == SOIL) {
        // 먼 산은 그림자 지도에 없다. 해를 등진 비탈의 잔 돌기가 눈처럼 번득이지 않게 큰 면으로 가린다.
        let away = smoothstep(30.0, 90.0, far);
        direct *= smoothstep(mix(-0.08, 0.05, away), mix(0.22, 0.50, away), dot(flat, scene.sun.xyz));
    }
    let facing = max(dot(normal, -view), 0.02);
    var lit = mix(scene.low.rgb, scene.high.rgb, normal.y * 0.5 + 0.5);
    var gleam = vec3f(0.0);
    if (direct > 0.0 || leaf) {
        let sun = sunlight(in.world, flat);
        lit += scene.key.rgb * max(direct, 0.0) * sun;
        if (leaf) {
            // 해를 등진 잎은 속이 비쳐 누렇게 밝고, 하늘빛도 앞뒤로 받는다.
            lit *= 1.35;
            lit += scene.key.rgb * vec3f(0.62, 0.70, 0.24) * max(-direct, 0.0) * sun;
        }
        let half = normalize(scene.sun.xyz - view);
        let tight = rough * rough * rough * rough;
        let spread = pow(max(dot(normal, half), 0.0), 2.0) * (tight - 1.0) + 1.0;
        let front = max(direct, 0.0);
        let sight = 0.5 / max(mix(2.0 * front * facing, front + facing, rough * rough), 0.05);
        let bounce = 0.04 + 0.96 * pow(1.0 - max(dot(half, -view), 0.0), 5.0);
        gleam = scene.key.rgb * min(tight / (spread * spread) * sight * bounce, 4.0) * front * sun * skin.sheen;
        if (in.form == SOIL) {
            // 낮은 해나 달을 마주 본 젖은 땅이 통째로 희게 타지 않게 누른다. 웅덩이만 번득인다.
            gleam = gleam / (1.0 + gleam * mix(3.5, 0.6, skin.pool));
        }
    }
    let mirror = reflect(view, normal);
    let gloss = (1.0 - rough) * (1.0 - rough);
    let candle = candles(in.world, normal, mirror, gloss);
    var color = base * (lit + candle.lit) + gleam + candle.spark * gloss * 0.35;
    // 하늘이 비친다. 거친 면일수록 옅고, 땅 쪽을 비추는 면에는 없다.
    // 웅덩이는 내려다봐도 하늘이 비쳐야 검은 얼룩이 아니라 물로 읽힌다.
    let least = mix(0.04, 0.22, skin.pool);
    let edge = least + (max(1.0 - rough, least) - least) * pow(1.0 - facing, 5.0);
    var above = sky(vec3f(mirror.x, max(mirror.y, 0.0), mirror.z)) * smoothstep(-0.25, 0.25, mirror.y);
    if (skin.pool > 0.0) {
        above = mix(above, outside(normalize(vec3f(mirror.x, max(mirror.y, 0.02), mirror.z))), skin.pool);
    }
    if (in.form == SOIL && in.uv.y > 0.5) {
        // 덮개의 틈으로 드는 푸른 저녁빛이 비친다. 널 사이로 들어 결이 졌다.
        let slats = noise(vec3f((in.world.xz + mirror.xz * 2.0) * vec2f(0.9, 0.35), 7.0));
        above = vec3f(0.36, 0.43, 0.50) * mix(0.35, 1.2, smoothstep(0.25, 0.75, slats));
        color += above * 0.12 + candle.spark * 0.8;
    }
    color += above * edge * mix(0.55 * skin.sheen, 1.0, skin.pool);
    if (in.form == DRY) {
        // 낮은 해를 바로 받은 밝은 살갗과 옷이 노랗게 타서 이목구비와 주름이 사라지지 않게, 밝은 데만 눌러 담는다.
        let peak = max(color.r, max(color.g, color.b));
        if (peak > 0.40) {
            color *= (0.40 + 0.53 * (1.0 - exp((0.40 - peak) / 0.90))) / peak;
        }
    }
    return sunken(faded(clamp(color, vec3f(0.0), vec3f(1.0)), in.world, view, far), in.world, view);
}

// 미분은 갈라지기 전에 구해야 한다.
struct Slopes {
    world_dx: vec3f,
    world_dy: vec3f,
    local_dx: vec3f,
    local_dy: vec3f,
    uv_dx: vec2f,
    uv_dy: vec2f,
}

fn slopes(in: Varying) -> Slopes {
    return Slopes(dpdx(in.world), dpdy(in.world), dpdx(in.local), dpdy(in.local), dpdx(in.uv), dpdy(in.uv));
}

fn paint(in: Varying, at: Slopes) -> vec4f {
    var s: Surface;
    s.world = in.world;
    s.dx = at.world_dx;
    s.dy = at.world_dy;
    let picture = textureSampleGrad(pictures, picture_sampler, in.uv, in.layer, at.uv_dx, at.uv_dy).rgb;

    var o: Surface;
    o.world = in.local;
    o.dx = at.local_dx;
    o.dy = at.local_dy;
    let side = pow(abs(normalize(in.side)), vec3f(6.0));
    o.weight = side / (side.x + side.y + side.z);

    let view = normalize(in.world - scene.eye.xyz);
    var normal = normalize(in.normal);
    let facing = pow(abs(normal), vec3f(6.0));
    s.weight = facing / (facing.x + facing.y + facing.z);

    if (in.material == BRICK && in.form == FAR) {
        return vec4f(sunken(far_castle(in, s, normal, view), in.world, view), 1.0);
    }
    if (in.material == PLAIN && (in.form == SCAN || in.form == LEAF || in.form == NET || in.form == SOIL || in.form == DRY || in.form == VALE || in.form == KEPT)) {
        return vec4f(photo(in, s, at, picture, normal, view), 1.0);
    }
    // 도형의 가장자리에서는 정점 색이 0 아래로 벗어나기도 한다. 그대로 두면 검은 점이 깜박인다.
    var base = max(in.color.rgb, vec3f(0.0)) * picture;
    // 그림자는 굴곡이 없는 면에서 읽어야 얼룩지지 않는다.
    let flat = normal;
    var ground = Ground(base, normal, 0.0, 0.0);
    var shine = 0.0;
    var rim_light = 0.12;
    var leaf = 0.0;
    switch (in.material) {
        case TERRAIN: { ground = terrain(in, s, normal); }
        case WOOD: { ground = wood(in, s, normal); }
        case STONE: { ground = masonry(in, s, normal, STONE_PICTURE, 5.0, in.color.rgb); }
        case BRICK: { ground = masonry(in, s, normal, BRICK_PICTURE, 3.0, in.color.rgb); }
        case CLIFF: {
            ground = cliff(s, normal);
            ground.base *= in.color.rgb;
        }
        case GRASS: { ground = leaves(base, s, normal); }
        case HERO: {
            ground.base = hero_color(in, base, normal) * 1.3;
            rim_light = 0.22;
        }
        case PLAIN: {
            // 짙은 잎의 초록. 밝은 초록 캐릭터는 윤곽 빛을 그대로 둔다.
            leaf = smoothstep(1.02, 1.25, base.g / max(max(base.r, base.b), 0.001)) * smoothstep(0.35, 0.22, base.g);
            if (in.layer == 0u) {
                shine = metal(base);
                if (in.form == CLEAR) {
                    // 흰 깃과 얼굴이 붓질의 보랏빛에 물들지 않게 맑게 칠한다.
                    base *= 1.25 * mix(vec3f(0.74, 0.86, 1.0), vec3f(1.06, 1.05, 1.02), smoothstep(-0.8, 0.5, normal.y));
                } else {
                    base = painted(base, o, normal, view);
                }
            } else {
                if (in.form == BLOSSOM) {
                    // 잎의 초록만 단풍으로 바꾸고 줄기는 그대로 둔다.
                    let green = smoothstep(0.0, 0.04, base.g - max(base.r, base.b) * 0.96);
                    base = mix(base, vec3f(1.55, 0.72, 0.32) * base.g, green);
                }
                if (in.form == HEWN) {
                    // 몸에 붙은 자리에서 읽어야 움직여도 결이 미끄러지지 않는다.
                    base *= mix(1.0, wrap(o, BRICK_PICTURE, 1.7).g * 2.4, 0.85);
                }
                // 어두운 캐릭터가 배경에 묻히지 않게 조금 밝힌다.
                base *= 1.3 * mix(0.80, 1.06, smoothstep(-0.8, 0.5, normal.y));
            }
            if (in.form == CAST) {
                // 옷과 살갗의 빛깔은 지우고 주름의 명암만 남긴다. 내민 데는 닳아 빛나고 나머지는 그을렸다.
                let tone = smoothstep(0.0, 0.50, grey(in.color.rgb * picture));
                let soot = smoothstep(0.25, 0.70, 0.45 * noise(in.local * 2.5) + 0.30 * noise(in.local * 9.0) + 0.25 * noise(in.local * 31.0));
                base = mix(vec3f(0.070, 0.046, 0.023), vec3f(0.42, 0.265, 0.10), tone) * mix(1.0, 0.45, soot);
                // 손이 닿지 않는 골에는 푸른 녹이 앉았다.
                base = mix(base, vec3f(0.066, 0.078, 0.056), 0.30 * soot * (1.0 - tone));
                // 부어 낸 살결은 잘게 거칠어 빛이 번들거리지 않고 부서진다.
                let grain = vec3f(noise(in.local * 90.0), noise(in.local * 90.0 + 7.3), noise(in.local * 90.0 + 19.1)) - 0.5;
                ground.normal = normalize(normal + grain * 0.22);
                shine = 0.34 - 0.30 * soot;
            }
            // 하늘을 등진 윤곽은 캐릭터처럼 밝게 선다.
            rim_light = 0.10 + 0.30 * smoothstep(-0.2, 0.7, normal.y);
            // 잎은 장마다 가장자리로 잡혀 서리가 내린 듯 허옇게 뜬다.
            rim_light *= (1.0 - 0.9 * leaf) * select(1.0, 0.6, in.form == CAST);
            ground.base = base;
            ground.gloss = (0.14 + 0.5 * shine) * (1.0 - leaf);
        }
        default: {}
    }
    let ground_like = in.material == TERRAIN || in.material == WOOD || in.material == STONE || in.material == BRICK || in.material == CLIFF;
    if (ground_like) {
        // 비스듬히 본 넓은 바닥이 뿌옇게 뜨지 않게 한다.
        rim_light = 0.03;
    } else if (in.material == GRASS) {
        // 법선을 둥글린 잎 뭉치는 밑면이 모두 가장자리로 잡힌다.
        rim_light = 0.0;
    }
    var wet = 0.0;
    if (in.material == STONE && flat.y > 0.7 && scene.misc.y > 0.0) {
        // 닳아 낮아진 돌에 물이 고인다. 디딜 끝이 흐려지지 않게 판의 가장자리는 말라 있다.
        let gap = in.half - abs(in.local);
        wet = scene.misc.y * smoothstep(0.50, 0.72, stain(in.world, 3.0) + (0.5 - ground.mark) * 0.35) * smoothstep(0.8, 1.6, min(gap.x, gap.z));
        ground.base *= mix(1.0, 0.55, wet);
        ground.normal = normalize(mix(ground.normal, flat, wet));
        ground.gloss = mix(ground.gloss, 0.45, wet);
    }
    base = ground.base;
    normal = ground.normal;
    let direct = max(dot(normal, scene.sun.xyz), 0.0);
    var sun = 0.0;
    var pane = 0.0;
    if (direct > 0.0) {
        // 달을 등진 면이 화면의 절반이라, 그림자와 창을 읽지 않고 넘어간다.
        sun = direct * sunlight(in.world, flat);
        pane = panes(in.world, scene.sun.xyz, 0.0);
    }
    // 폭풍 치는 저녁의 푸른 빛과 달빛. 캐릭터와 소품은 어두운 성에서 도드라지게 더 밝게 비춘다.
    let still = ground_like || in.material == GRASS;
    let up = normal.y * 0.5 + 0.5;
    var ambient = mix(scene.low.rgb, scene.high.rgb, up);
    var beam_color = scene.key.rgb * mix(0.16, 1.0, pane);
    if (still) {
        // 천장으로 갈수록 어둠에 묻힌다.
        ambient *= mix(1.0, 0.75, smoothstep(scene.low.w, scene.low.w + 6.0, in.world.y));
    } else {
        ambient = mix(ambient, mix(vec3f(0.19, 0.20, 0.28), vec3f(0.29, 0.37, 0.50), up), 0.5) * 1.35;
        // 달빛이 센 방에서도 사람과 소품이 하얗게 타지 않게 위를 막는다.
        beam_color = clamp(beam_color, vec3f(0.45), vec3f(1.3)) * 1.35;
    }
    var rim = pow(1.0 - abs(dot(normal, view)), 3.0) * rim_light;
    if (scene.sun.w > 0.0) {
        ambient = mix(vec3f(0.050, 0.060, 0.095), vec3f(0.090, 0.130, 0.205), normal.y * 0.5 + 0.5) * (1.0 + 2.2 * flash());
        beam_color = vec3f(0.40, 0.46, 0.60);
        rim *= 0.25;
    }
    // 물은 돌의 잔결을 덮는다. 잔결을 따라 비추면 이웃한 점마다 창이 켜졌다 꺼져 소금을 뿌린 듯 보인다.
    // 벽의 젖은 발치에 맺히는 촛불도 같다.
    let damp = select(0.0, ground.gloss - 0.1, in.material == STONE || in.material == BRICK);
    let calm = normalize(mix(normal, flat, 0.95 * min(max(wet, damp) * 10.0, 1.0)));
    let mirror = reflect(view, calm);
    var candle = Candles(vec3f(0.0), vec3f(0.0));
    if (in.material != GLOW && in.material != ENERGY && in.material != FLAME && in.material != BUBBLE) {
        candle = candles(in.world, normal, mirror, ground.gloss);
    }
    var color = base * (ambient + beam_color * sun + candle.lit) + rim;
    if (wet > 0.0) {
        // 젖은 돌에는 창과 촛불이 거꾸로 비친다.
        let edge = 0.04 + 0.96 * pow(1.0 - max(dot(-view, calm), 0.0), 5.0);
        color += (scene.key.rgb * select(0.0, panes(in.world, mirror, 0.5), scene.key.w > 0.0) * 0.8 + select(gloom(mirror), sky(mirror), skied())) * edge * wet;
    }
    color += candle.spark * ground.gloss * 0.5;
    if (ground.gloss > 0.0) {
        // 해의 넓은 윤기와, 금속에 비치는 하늘과 땅.
        let spark = pow(max(dot(mirror, scene.sun.xyz), 0.0), 18.0) * smoothstep(0.0, 0.2, sun);
        color += (base * 0.8 + 0.2) * spark * ground.gloss * 1.6;
        color *= 1.0 + shine * mix(-0.30, 0.35, smoothstep(-0.25, 0.45, mirror.y));
    }
    if (in.material == PLAIN && (in.form == LUCENT || in.form == PRICED)) {
        color += base * 0.7;
    } else if (in.material == PLAIN && in.form == CLOTH) {
        color += base * 0.25;
    }
    var cover = in.color.a;
    if (in.material == PLAIN && in.form == SOFT) {
        let out = length(in.local.xz) / max(in.half.x, 0.001);
        cover *= (1.0 - smoothstep(0.1, 1.0, out)) * step(0.5, flat.y);
        color = in.color.rgb;
    } else if (in.material == PLAIN && in.form == EYES) {
        // 색을 그대로 내보내야 흰자와 반짝임이 얼굴 그늘에 회색으로 죽지 않는다. 어두운 방에서는 조금만 낮춘다.
        color = max(in.color.rgb, vec3f(0.0)) * select(1.0, 0.75, scene.sun.w > 0.0);
    } else if (in.material == ENERGY) {
        color = energy(in, normal, view);
    } else if (in.material == SPIRIT) {
        color = spirit(in, base, o, normal, view, sun);
    } else if (in.material == HERO) {
        color = hero_light(in, clamp(color, vec3f(0.0), vec3f(1.0)), normal, view);
    } else if (in.material == FLAME) {
        let beat = noise(vec3f(in.local.xy * 4.0, 0.0) - vec3f(0.0, scene.eye.w * 5.0, f32(in.form >> 8u & 255u)));
        let up = in.local.y + 0.5;
        color = ramp(in.form & 15u, 1.02 - up * 0.62 - abs(in.local.x) * 0.9 + (beat - 0.5) * 0.3) * (1.45 - up * 0.5);
        // 깊이를 남기지 않으므로 뒷면까지 그리면 앞면과 뒤섞여 찢어져 보인다.
        cover = (1.0 - smoothstep(0.62, 1.0, up + (beat - 0.5) * 0.2)) * smoothstep(0.0, 0.25, -dot(normal, view));
    } else if (in.material == GLOW && in.form == RUNNING) {
        color = water(in, normal, view);
    } else if (in.material == GLOW && in.form == GLAZED) {
        color = glazed(in);
    } else if (in.material == GLOW && in.form == LEADED) {
        let glass = leaded(in, normal, view);
        color = glass.rgb;
        cover = glass.a;
    } else if (in.material == GLOW && in.form == PANE) {
        let glass = barrier(in, view);
        color = glass.rgb;
        // 유리막이 눈앞에 오면 화면을 뿌옇게 덮지 않게 걷힌다.
        cover = glass.a * smoothstep(1.0, 8.0, distance(in.world, scene.eye.xyz));
    } else if (in.material == GLOW) {
        // 흰 윤곽 빛을 그대로 더하면 그늘진 머리카락에 잿빛 줄이 선다. 몸에는 제 색으로 물들여 더한다.
        color = base * (0.85 + 0.3 * direct) + rim * select(vec3f(1.0), base * 2.0, in.form == BODY);
        // 유리막이 눈앞에 오면 화면을 뿌옇게 덮지 않게 걷힌다.
        if (cover < 0.5 && abs(flat.y) < 0.5) {
            cover *= smoothstep(1.0, 8.0, distance(in.world, scene.eye.xyz));
        }
    } else if (in.material == CRYSTAL) {
        if (in.form == FROZEN || in.form == SOLID) {
            color = frozen(in, normal, view);
        } else {
            color = crystal(in, normal, view);
            if (in.form == FACET) {
                // 비스듬한 면일수록 뒤가 덜 비친다.
                cover = clamp(0.80 + 0.4 * pow(1.0 - abs(dot(normal, view)), 2.0), 0.0, 1.0);
            }
        }
    }
    if (in.material < HERO && !(in.material == GLOW && in.form == BURNING)) {
        // 연출이 아닌 것은 번지지 않는다. 맞아서 하얗게 된 보스가 화면을 번쩍이게 하지 않는다.
        color = clamp(color, vec3f(0.0), vec3f(1.0));
    }
    if (in.material == BUBBLE) {
        // 비누막은 가장자리일수록 진하고 무지갯빛이 흐른다.
        let edge = 1.0 - abs(dot(normal, view));
        // 막의 두께가 흘러내리며 색 띠가 굽이친다.
        let thick = noise(normal * 2.3 + vec3f(0.0, scene.eye.w * 0.45, scene.eye.w * 0.2));
        let film = 0.5 + 0.5 * cos(TAU * (edge * 1.4 + normal.y * 0.35 + thick * 1.3 + scene.eye.w * 0.12 + vec3f(0.0, 0.33, 0.67)));
        // 해와, 반대쪽 안벽에 맺힌 작은 빛.
        let mirror = reflect(view, normal);
        let shine = pow(max(dot(mirror, scene.sun.xyz), 0.0), 60.0) * 1.8 + pow(max(dot(mirror, -scene.sun.xyz), 0.0), 24.0) * 0.35;
        let around = sky(vec3f(mirror.x, abs(mirror.y), mirror.z)) * edge * 0.30;
        // 무지개는 그을린 유리에 뜬 기름막처럼 가장자리에서만 옅게 돈다.
        let oily = mix(vec3f(dot(film, vec3f(0.33))), film, 0.45) * (0.20 + 0.55 * edge);
        return vec4f(mix(base * 0.75, oily, 0.45) + around * 1.3 + shine, clamp(in.color.a * 0.85 + edge * edge * edge * 0.80 + shine, 0.0, 1.0));
    }
    let far = distance(in.world, scene.eye.xyz);
    // 스스로 빛나는 것은 바래지 않는다. 심장의 보랏빛 하늘이 회색으로 뜨지 않게 한다.
    if (scene.high.w > 0.0) {
        // 사람과 눈 사이는 맑고, 그 너머의 기둥은 한 칸씩 안개에 잠긴다.
        let mist = (1.0 - exp(-scene.mist.w * max(far - scene.haze.x, 0.0))) * 0.85;
        color = mix(color, gloom(view), mist * select(1.0, 0.35, in.material == GLOW));
    } else if (in.material != GLOW) {
        color = faded(color, in.world, view, far);
    }
    color = sunken(color, in.world, view);
    // 불투명한 것은 섞지 않고 쓰므로 알파가 남는다. 1을 넘으면 post.wgsl이 구석의 그늘을 입히지 않는다.
    return vec4f(color, select(cover, 2.0, in.material == GLOW && in.form == FACE));
}

// 구석과 물체의 발치가 받는 그늘(a)과, 창에서 드는 빛줄기(rgb). 화면의 깊이만 보고 절반 크기로 그린다.
@group(0) @binding(6) var depths: texture_depth_multisampled_2d;

@vertex
fn vs_shade(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i << 1u & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0);
}

// 눈에서 본 자리(미터). z는 앞으로 잰 거리다.
fn seen(at: vec2f, lens: vec2f) -> vec3f {
    let p = clamp(at, scene.rect.xy, scene.rect.xy + scene.rect.zw - 1.0);
    // render.rs의 `view_proj`와 같은 앞뒤 면이다.
    let z = 0.1 * 8000.0 / (8000.0 - textureLoad(depths, vec2i(p), 0) * (8000.0 - 0.1));
    let q = (p + 0.5 - scene.rect.xy) / scene.rect.zw * 2.0 - 1.0;
    return vec3f(q * vec2f(1.0, -1.0) / lens * z, z);
}

// 그늘이 미치는 거리(미터).
const REACH = 0.9;
// 두 번에 한 번은 멀리 재어, 벽과 천장이 만나는 큰 구석도 어둡다.
const BROAD = 3.0;
const TAPS = 10;

// 눈에서 `here`까지 떠도는 먼지에 걸린 달빛. `jitter`는 칸마다 어긋난 0~1이다.
fn shafts(here: vec3f, rows: mat4x4f, jitter: f32) -> vec3f {
    if (scene.key.w == 0.0 || scene.high.w == 0.0) {
        return vec3f(0.0);
    }
    let ray = normalize(rows[0].xyz) * here.x + normalize(rows[1].xyz) * here.y + normalize(rows[3].xyz) * here.z;
    let far = min(length(ray), 40.0);
    let way = normalize(ray);
    var light = 0.0;
    for (var i = 0; i < 5; i++) {
        let t = (f32(i) + jitter) / 5.0 * far;
        light += panes(scene.eye.xyz + way * t, scene.sun.xyz, 0.0) * smoothstep(2.0, 6.0, t);
    }
    // 넓은 구멍의 빛은 줄기가 되지 않고 화면 전체를 뿌옇게 덮으므로 옅게 한다.
    let wide = select(1.0, min(1.0, 9.0 / scene.panes[0].w), scene.key.w == 2.0);
    return scene.key.rgb * min(light / 5.0 * far * 0.0035 * wide * wide, 0.35);
}

@fragment
fn fs_shade(@builtin(position) clip: vec4f) -> @location(0) vec4f {
    let rows = transpose(scene.view_proj);
    let lens = vec2f(length(rows[0].xyz), length(rows[1].xyz));
    let at = floor(clip.xy) * 2.0;
    let here = seen(at, lens);
    // 네 칸마다 되풀이되는 각도. post.wgsl이 네 칸을 섞어 지운다.
    let cell = vec2u(clip.xy) & vec2u(3u);
    let odd = cell.x ^ cell.y;
    let turn = f32((odd & 1u) * 8u + (cell.y & 1u) * 4u + (odd >> 1u) * 2u + (cell.y >> 1u)) / 16.0;
    let light = shafts(here, rows, turn);
    if (here.z > 60.0) {
        return vec4f(light, 1.0);
    }
    // 물체의 가장자리에서는 같은 면에 있는 쪽의 이웃으로 법선을 구한다.
    let right = seen(at + vec2f(2.0, 0.0), lens) - here;
    let left = here - seen(at - vec2f(2.0, 0.0), lens);
    let down = seen(at + vec2f(0.0, 2.0), lens) - here;
    let up = here - seen(at - vec2f(0.0, 2.0), lens);
    let across = select(left, right, abs(right.z) < abs(left.z));
    let along = select(up, down, abs(down.z) < abs(up.z));
    let normal = normalize(cross(across, along));
    var shade = 0.0;
    for (var i = 0; i < TAPS; i++) {
        let angle = turn * TAU + f32(i) * 2.4;
        let reach = select(REACH, BROAD, (i & 1) == 1);
        let far = clamp(reach * lens.y * scene.rect.w * 0.5 / here.z, 4.0, 160.0);
        let v = seen(at + vec2f(cos(angle), sin(angle)) * far * sqrt((f32(i) + 0.5) / f32(TAPS)), lens) - here;
        let gap = length(v) + 0.001;
        shade += max(dot(v, normal) / gap - 0.12, 0.0) * smoothstep(reach * 1.3, reach * 0.3, gap);
    }
    return vec4f(light, mix(1.0 - clamp(shade / f32(TAPS) * 4.2, 0.0, 0.85), 1.0, smoothstep(35.0, 60.0, here.z)));
}
