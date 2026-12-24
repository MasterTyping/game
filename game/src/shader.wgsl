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
    heroes: array<vec4f, 2>,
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
// PLAIN의 form. 단풍이 든 나무.
const BLOSSOM = 3u;
const CLEAR = 4u;
const EYES = 5u;
// BRICK의 form. render.rs와 같아야 한다.
const FAR = 1u;
// PLAIN의 form. 어느 벽 앞에서나 읽히게 제 빛을 조금 내는 동전과 팻말.
const LUCENT = 6u;
// CRYSTAL의 form. 대시로 깨는 얼음.
const FROZEN = 1u;
// 골렘의 수정. 빛 띠가 조각에 붙어 다닌다.
const FACET = 2u;
const BOARD = 7u;
// 눈에 가까워지면 빛나는 속까지 통째로 비우는 저장 등불.
const WHOLE = 8u;
// 발밑의 둥근 그늘. 가장자리로 갈수록 옅다.
const SOFT = 9u;
const PLATE = 4u;
const SPRITE = 19u;
const FIN = 20u;
const HALL = 21u;
const TRAIL = 22u;
const BLAZE = 23u;
const VOLUME = 24u;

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
// 그 앞의 불 장면을 담은 장의 수. shapes.rs와 같아야 한다.
const FILMS = 6u;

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
    @builtin(position) clip: vec4f,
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
    // 상자의 절반 크기(미터). 상자가 아니면 0이다.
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

@vertex
fn vs(vertex: Vertex, in: Instance) -> Varying {
    let model = mat4x4f(in.m0, in.m1, in.m2, in.m3);
    var world = place(vertex, in);
    if (in.material == SPRITE) {
        let lens = transpose(scene.view_proj);
        let roll = f32(in.form >> 8u & 255u) / 256.0 * TAU;
        let p = vertex.position.xy * vec2f(length(in.m0.xyz), length(in.m1.xyz));
        world = in.m3.xyz + normalize(lens[0].xyz) * (p.x * cos(roll) - p.y * sin(roll))
            + normalize(lens[1].xyz) * (p.x * sin(roll) + p.y * cos(roll));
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
    // 축마다 크기가 달라도 법선이 면에 수직이 되게 한다.
    let scale = vec3f(dot(in.m0, in.m0), dot(in.m1, in.m1), dot(in.m2, in.m2));
    var out: Varying;
    out.clip = scene.view_proj * vec4f(world, 1.0);
    out.world = world;
    out.normal = normalize((model * vec4f(bend(vertex, in, vec4f(vertex.normal, 0.0)).xyz / scale, 0.0)).xyz);
    out.color = vec4f(in.color.rgb * vertex.color, in.color.a);
    out.depth = (0.5 - vertex.position.y) * sqrt(scale.y);
    out.material = in.material;
    out.uv = vertex.uv;
    out.layer = vertex.layer;
    out.local = vertex.position * sqrt(scale);
    out.side = vertex.normal / sqrt(scale);
    out.half = sqrt(scale) * select(0.0, 0.5, cubic(vertex.position) || in.material == PLAIN && in.form == SOFT);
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

// sun.w가 0이면 폭풍이 갠 저녁, -1이면 심장의 보랏빛 폭풍, -2면 번개 없는 심장, -3이면 옥좌의 새벽이다. `Sky`와 순서가 같다.
fn air() -> Air {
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

// 물과 방울에 비치고, 먼 것이 바래 가는 빛깔.
fn sky(dir: vec3f) -> vec3f {
    if (scene.sun.w > 0.0) {
        return dusk(dir);
    }
    let a = air();
    return mix(a.horizon, a.zenith, smoothstep(-0.03, 0.46, dir.y)) + a.glow * pow(max(dot(dir, a.light), 0.0), 14.0) * 0.8;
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

// 눈 아래로 펼쳐진 구름바다. 높낮이를 따라가며 시선이 닿는 봉우리를 찾는다.
fn sea(dir: vec3f) -> vec3f {
    let a = air();
    let ahead = normalize(a.light.xz);
    let down = min(dir.y, -0.002);
    let top = (SEA + SWELL * 0.5 - scene.eye.y) / down;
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
        let over = (p.y - SEA) / SWELL + 0.5 - swell(p.xz, level);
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
    if (scene.sun.w > 0.0 || at.y > SEA + SWELL || view.y >= 0.0) {
        return color;
    }
    let over = at.y - SEA - (swell(at.xz, 2.0) - 0.5) * SWELL;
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
        // 창마다 다른 때에 촛불이 일렁인다.
        let beat = 0.90 + 0.10 * sin(scene.eye.w * 1.3 + dot(floor(in.world / 5.0), vec3f(3.1, 5.7, 1.9)));
        return mix(vec3f(1.0, 0.60, 0.22) * beat, mist, haze * 0.35);
    }
    var ground: Ground;
    if (color.b < color.r) {
        ground = relief(s, BRICK_PICTURE, 5.6, 1.0, flat);
        ground.base = color * wrap(s, BRICK_PICTURE, 5.6) * 1.7;
    } else if (color.b < color.r * 1.7) {
        ground = cliff(s, flat);
        ground.base *= color * 3.4;
    } else {
        ground = Ground(color * 0.55, flat, 0.0, 0.0);
    }
    let normal = normalize(mix(ground.normal, flat, smoothstep(40.0, 160.0, far)));
    let moon = max(dot(normal, normalize(a.light + vec3f(-0.55, 0.45, 0.75))), 0.0);
    let lit = ground.base * (mix(vec3f(0.17, 0.18, 0.26), vec3f(0.30, 0.37, 0.50), normal.y * 0.5 + 0.5) + a.horizon * 0.35 + vec3f(0.62, 0.62, 0.66) * moon);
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
    if (dir.y < 0.0) {
        return sea(dir);
    }
    let a = air();
    let time = scene.eye.w;
    let storm = scene.sun.w < -0.5 && scene.sun.w > -2.5;
    let toward = max(dot(dir, a.light), 0.0);
    var color = sky(dir);
    let cell = floor(dir * 170.0);
    let luck = random(cell);
    let star = step(0.9955, luck) * smoothstep(0.40, 0.0, length(fract(dir * 170.0) - 0.5)) * (0.6 + 0.4 * sin(time * 1.7 + luck * 9000.0));
    color += vec3f(0.50, 0.60, 0.78) * star * smoothstep(0.10, 0.40, dir.y);
    var disc = 0.0;
    if (!storm) {
        // 저녁에는 달, 새벽에는 막 떠오른 해다.
        let side = normalize(cross(a.light, vec3f(0.0, 1.0, 0.0)));
        let q = vec2f(dot(dir, side), dot(dir, cross(side, a.light))) * 24.0;
        let spots = clouds(q * 0.09 + 0.3, 2.0).g;
        let face = select(vec3f(0.95, 0.80, 0.58), mix(vec3f(0.46, 0.54, 0.62), vec3f(0.86, 0.90, 0.92), smoothstep(0.30, 0.62, spots)), scene.sun.w > -0.5);
        disc = smoothstep(1.03, 0.98, length(q)) * step(0.0, dot(dir, a.light));
        color = mix(color, face, disc);
        color += a.glow * pow(toward, 60.0) * 1.1;
    }
    if (scene.sun.w < -2.5) {
        // 해를 등진 비구름에 걸린 무지개의 일곱 빛깔
        let ring = (acos(clamp(dot(dir, normalize(vec3f(0.30, -0.10, -0.95))), -1.0, 1.0)) - 0.62) / 0.075;
        let bow = clamp(1.0 - abs(ring - vec3f(0.85, 0.50, 0.15)) * 2.2, vec3f(0.0), vec3f(1.0));
        color += bow * bow * 0.17 * smoothstep(0.02, 0.20, dir.y);
    }
    var shock = vec2f(0.0);
    if (storm && scene.sun.w > -1.5) {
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
    let cloud = mix(mix(a.valley, a.horizon, 0.18), a.horizon * 0.66, edge) + a.glow * (0.25 + 1.9 * pow(toward, 5.0)) * edge + vec3f(0.62, 0.50, 0.95) * shock.y * (0.3 + edge);
    color = mix(color, cloud, smoothstep(0.40, 0.62, thick) * smoothstep(0.0, 0.13, dir.y) * (0.92 - 0.62 * disc));
    if (dir.y < 0.30) {
        // 한 바퀴를 정수로 나눠 읽어야 남쪽에 이음매가 없다. 산은 멀수록 옅고 발치는 안개에 잠긴다.
        let turn = atan2(dir.x, -dir.z) / TAU;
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
            color = mix(color, mix(a.horizon, rock, foot), smoothstep(top + 0.0016, top - 0.0016, dir.y));
        }
        // 구름바다의 끝에 쌓인 뭉게구름. 물결과 산 사이의 금을 가린다.
        for (var i = 0; i < 2; i++) {
            let n = f32(i);
            let u = turn * (5.0 + n * 3.0) + time * 0.0003 * (1.0 + n);
            let heap = clouds(vec2f(u, 0.71 + n * 0.17), 1.2).r;
            let top = 0.004 + (0.052 - n * 0.020) * heap;
            let inner = clouds(vec2f(u, 0.71 + n * 0.17 + dir.y * 2.2), 1.0).r;
            let puff = mix(a.horizon * 0.80, a.crest * 1.08, clamp(dir.y / top * 0.5 + inner * 0.6 - 0.1, 0.0, 1.0)) + a.glow * pow(toward, 7.0) * 0.6;
            color = mix(color, mix(sky(normalize(vec3f(dir.x, 0.0, dir.z))), puff, smoothstep(0.0, 0.022, dir.y)), smoothstep(top + 0.002, top - 0.003, dir.y));
        }
    }
    return mix(sky(normalize(vec3f(dir.x, 0.0, dir.z))), color, smoothstep(0.0, 0.012, dir.y));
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

// 성을 이루는 벽돌과 다듬은 돌.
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
    // 그을음은 크게 뭉치고, 빗물은 벽을 타고 길게 흘러내린다.
    let along = s.world.x + s.world.z;
    let soot = smoothstep(0.50, 0.78, noise(s.world * vec3f(0.13, 0.17, 0.13) + 31.0) + (g.mark - 0.5) * 0.10);
    let rain = noise(vec3f(along * 2.6, s.world.y * 0.14, 3.0)) * 0.7 + noise(vec3f(along * 8.0, s.world.y * 0.40, 9.0)) * 0.3;
    let streak = smoothstep(0.52, 0.74, rain) * mix(0.35, 1.0, smoothstep(4.5, 0.0, in.depth));
    base *= mix(vec3f(1.0), vec3f(0.42, 0.44, 0.52), wall * clamp(soot * 0.65 + streak * 0.50, 0.0, 0.80) * smoothstep(0.2, 0.7, tall));
    let damp = wall * smoothstep(tall, 0.0, foot + ragged * min(tall, 2.0) * 0.6) * smoothstep(0.2, 0.7, tall);
    base *= mix(vec3f(1.0), vec3f(0.58, 0.62, 0.70), damp);
    // 이끼는 물이 고이는 틈과 위를 보는 모서리에 먼저 낀다.
    let seam = smoothstep(0.42, 0.16, picture.g) + smoothstep(0.05, 0.35, g.normal.y - normal.y);
    let moss = damp * smoothstep(0.35, 0.95, damp * 0.75 + seam * 0.5);
    base = mix(base, vec3f(0.085, 0.120, 0.030) * (0.4 + picture.g), moss * 0.75);
    // 벽의 윗모서리는 비바람에 바래고 닳았다.
    let top = wall * smoothstep(0.45, 0.0, in.depth + ragged * 0.3) * smoothstep(0.2, 0.7, tall);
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
    var g = masonry(in, s, normal, BRICK_PICTURE, 5.6, srgb(214.0, 152.0, 94.0));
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

// 떨어지는 물과 고인 물. 떨어지는 면은 줄기가 아래로 흐르고, 고인 면은 빛그물이 일렁인다.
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
    let drift = vec3f(p.x * 0.9, time * 0.35, p.z * 0.9 - time * 0.5);
    let web = abs(noise(drift * vec3f(1.6, 1.0, 1.6)) - noise(drift * vec3f(1.6, -1.0, 1.6) + 9.0));
    let glint = pow(1.0 - abs(dot(normal, view)), 3.0);
    var color = mix(dark * 1.25, in.color.rgb, noise(drift * 0.6));
    color += foam * smoothstep(0.035, 0.0, web) * 0.13;
    return mix(color, sky(reflect(view, vec3f(0.0, 1.0, 0.0))), glint * 0.5);
}

// 납줄로 이은 색유리. 조각마다 밝기가 다르고 위가 더 밝다.
fn glazed(in: Varying) -> vec3f {
    let q = vec2f(select(in.world.z, in.world.x, abs(in.side.z) > 0.5 || abs(in.side.y) > 0.5), in.world.y) * 1.25;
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

// 금과 놋쇠처럼 노랗고 진한 색은 금속으로 본다.
fn metal(color: vec3f) -> f32 {
    let high = max(color.r, 0.001);
    return smoothstep(0.55, 0.85, 1.0 - color.b / high) * smoothstep(0.36, 0.48, color.g / high) * smoothstep(0.98, 0.85, color.g / high) * smoothstep(0.25, 0.5, high);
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
    if (in.form == FACET) {
        let flow = pow(0.5 + 0.5 * sin(in.local.y * 2.4 - scene.eye.w * 1.7 + in.local.x), 8.0);
        return in.color.rgb * (0.86 + 0.34 * flow + 0.5 * glint) + vec3f(0.25, 0.65, 1.0) * edge * edge * 0.35 + glint * 0.25;
    }
    return in.color.rgb * (0.62 + 0.45 * band) + vec3f(0.55, 0.85, 1.0) * edge * 0.7 + glint;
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

// 대시로 깨는 얼음. 색 자리에는 크기의 절반이 들어 있다.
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
    // 여기를 대시로 깨라는 표시. 부딪힌 자리에서 밝은 금이 뻗는다. 넓은 얼음에는 되풀이한다.
    let count = max(round(half.xy / 4.5), vec2f(1.0));
    let pitch = half.xy * 2.0 / count;
    var hit = (fract(in.local.xy / pitch + 0.5 * count) - 0.5) * pitch;
    if (!lying && half.y > 2.6) {
        // 중간 단에서 만나는 높은 벽도 있어 위로 되풀이한다.
        hit.y = (fract((p.y + half.y - 2.3) / 6.0 + 0.5) - 0.5) * 6.0;
    }
    let size = min(min(pitch.x, half.y * 2.0) * 0.42, 1.9);
    let far = length(hit) / size;
    var crack = 0.0;
    for (var i = 0; i < 11; i++) {
        let luck = random(vec3f(f32(i) + 3.0, 5.0, 9.0));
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
        let web = f32(i) * 0.19 + 0.05 * (random(vec3f(floor(slice), f32(i), 3.0)) - 0.5) + 0.03 * abs(fract(slice) - 0.5);
        crack = max(crack, smoothstep(0.016, 0.006, abs(far - web)) * step(0.35, random(vec3f(floor(slice), f32(i), 8.0))) * 0.8);
    }
    color += vec3f(0.12, 0.28, 0.36) * smoothstep(1.0, 0.0, far) * (0.8 + 0.2 * sin(scene.eye.w * 2.4));
    color = mix(color, vec3f(0.78, 0.96, 1.0), max(crack, smoothstep(0.08, 0.04, far)) * select(0.0, 1.0, abs(in.side.z) * half.z > 0.25));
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
    // 앞머리는 얼굴보다 앞에 있어 함께 물든다.
    let face = f32(kid) * smoothstep(0.125, 0.105, abs(p.x)) * smoothstep(0.65, 0.67, p.y) * smoothstep(0.86, 0.84, p.y) * smoothstep(-0.01, -0.04, p.z) * smoothstep(-0.120, -0.108, p.z);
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
        // 멀리서 옆으로 볼 때는 몸이 작아 윤곽만으로는 모자라므로 더 굵고 밝게 두른다.
        let far = smoothstep(11.0, 18.0, distance(in.world, scene.eye.xyz));
        color += vec3f(0.55, 0.68, 0.80) * (0.6 * pow(edge, 2.2) + far * (0.75 * pow(edge, 1.3) + 0.05));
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
    let tall = select(1.25, 1.8, (in.form >> 4u & 3u) != 1u);
    let height = (in.local.y + 0.5) / tall + (noise(in.local * 6.0) - 0.5) * 0.14;
    let after = part > 0.5;
    let sweep = select(smoothstep(0.08, 0.40, part), smoothstep(0.52, 0.80, part), after) * 1.3 - 0.12;
    let glowing = (height < sweep) != after;
    let light = in.form >> 8u & 15u;
    if (glowing) {
        let flow = noise(in.local * vec3f(5.0, 3.0, 5.0) - vec3f(0.0, part * 22.0, 0.0));
        color = ramp(light, 0.98 - edge * 0.95 + (flow - 0.5) * 0.35) * 1.25;
    }
    return mix(color, ramp(light, 1.0), smoothstep(0.075, 0.0, abs(height - sweep)));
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

// 작은 그림. 0은 빛무리, 1은 반짝임, 2는 잎, 3은 깃털, 4는 불꽃, 5는 물방울, 7은 회오리다.
// 9는 터지는 방울, 10은 부딪친 섬광, 11은 먼지다. 이 셋은 `part`를 따라 퍼진다.
fn sprite(q: vec2f, kind: u32, element: u32, seed: f32, part: f32, strength: f32) -> vec4f {
    let far = length(q);
    let angle = atan2(q.y, q.x) / TAU + 0.5;
    switch (kind) {
        case 0u: { return beam(ramp(element, 0.42), pow(max(1.0 - far, 0.0), 2.0) * strength, 0.4); }
        case 1u: {
            let rays = max(0.0, 1.0 - far) * (0.05 / (abs(q.x) * abs(q.y) * 6.0 + 0.05));
            return beam(ramp(element, 0.70 + rays * 0.3), (rays * 0.9 + smoothstep(0.28, 0.0, far)) * strength, 0.5);
        }
        case 2u, 3u: {
            let y = q.y * 0.5 + 0.5;
            let wide = sin(pow(y, select(0.75, 1.3, kind == 3u)) * 3.1416) * select(0.42, 0.27, kind == 3u);
            var inside = smoothstep(wide, wide - 0.08, abs(q.x - q.y * q.y * 0.15));
            var color = mix(srgb(92.0, 140.0, 40.0), srgb(206.0, 214.0, 90.0), y);
            if (kind == 3u) {
                inside *= 1.0 - 0.6 * smoothstep(0.75, 0.95, fract((abs(q.x) * 1.6 - q.y) * 4.0));
                color = ramp(WIND, 0.62 + y * 0.4);
            }
            // 잎과 깃털은 빛이 아니라서 번지지 않는다.
            let s = clamp(inside * strength, 0.0, 1.0);
            return vec4f(color * (1.0 - 0.45 * smoothstep(0.05, 0.0, abs(q.x - q.y * q.y * 0.15))), 1.0) * s;
        }
        case 4u: {
            let y = q.y * 0.5 + 0.5;
            let bend = (noise(vec3f(q.x * 2.0, y * 3.0 - strength * 5.0, seed * 50.0)) - 0.5) * 0.7 * y;
            let wide = 1.0 * sqrt(max(y, 0.0)) * pow(1.0 - y, 1.2) * (0.75 + 0.5 * sin(y * 11.0 + seed * 40.0) * y);
            let inside = smoothstep(wide, wide * 0.35, abs(q.x + bend));
            return beam(ramp(FIRE, 0.38 + inside * 0.45 - y * 0.40), inside * strength * smoothstep(0.0, 0.10, y), 0.7);
        }
        case 5u: {
            let p = vec2f(q.x, q.y + 0.25);
            let wide = 0.55 * sqrt(clamp(1.0 - max(q.y + 0.1, 0.0) / 0.95, 0.0, 1.0));
            let d = select(length(p) / 0.55, abs(q.x) / max(wide * (1.0 - max(q.y, 0.0) * 0.8), 0.01), q.y > -0.25);
            let inside = smoothstep(1.0, 0.88, d);
            let shine = smoothstep(0.16, 0.05, length(p - vec2f(-0.18, 0.12)));
            return beam(ramp(WATER, 0.40 + d * d * 0.35 + shine), inside * strength, 0.8);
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
            return beam(mix(vec3f(0.80, 0.96, 1.0), hue, 0.40), (film * 0.9 + bead + flash) * strength, 0.35);
        }
        case 10u: {
            let slot = floor(angle * 8.0);
            let luck = random(vec3f(slot, seed * 77.0, 5.0));
            let reach = (0.40 + 0.60 * luck) * (0.45 + 0.55 * sqrt(part));
            let along = far / reach;
            let across = abs(fract(angle * 8.0) - 0.35 - 0.3 * luck) * 2.0;
            // 가운데가 비며 바늘이 바깥으로 빠져나간다.
            let spike = smoothstep((1.0 - along) * 0.62, 0.0, across) * smoothstep(part * 1.1 - 0.25, part * 1.1 + 0.15, along) * step(along, 1.0);
            let core = pow(max(1.0 - far * 2.2, 0.0), 2.0) * smoothstep(0.5, 0.0, part) * 1.6;
            return beam(ramp(element, 0.36 + 0.35 * (1.0 - part) + core * 0.4), (spike + core) * strength, 0.35);
        }
        case 11u: {
            let rolling = turned(q, seed * TAU + part * 0.8);
            let puff = noise(vec3f(rolling * 2.2, seed * 40.0)) * 0.65 + noise(vec3f(rolling * 5.0, seed * 40.0 + part)) * 0.35;
            // 가장자리부터 뜯기며 사라진다.
            let body = smoothstep(0.0, 0.22, 1.0 - far - (1.0 - puff) * 0.55 - part * 0.40);
            let lit = 0.62 + 0.45 * smoothstep(-0.7, 0.8, q.y + (puff - 0.5) * 1.4);
            return vec4f(tint * lit, 1.0) * body * strength * 0.85;
        }
        default: {
            let arm = fract(atan2(q.y, q.x) / TAU + far * 1.1 - seed) - 0.5;
            let band = smoothstep(0.15, 0.0, abs(arm)) * smoothstep(1.0, 0.7, far) * smoothstep(0.05, 0.3, far);
            return beam(ramp(element, 0.45 + band * 0.35), band * strength, 0.7);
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
    var color = ramp(element, 0.82 - across * 0.5 + tone);
    if (element == EARTH) {
        color = mix(srgb(86.0, 146.0, 40.0), srgb(238.0, 214.0, 96.0), 1.0 - across);
    }
    let halo = smoothstep(2.6, 0.8, across) * 0.16;
    let ends = smoothstep(0.0, 0.08, y) * smoothstep(1.0, 0.9, y);
    let solid = beam(color, inside * strength * ends, cover);
    return solid + beam(ramp(element, 0.5), halo * (1.0 - inside) * strength * ends, 0.0);
}

// ---- 부피가 있는 힘. 상자 안을 눈에서부터 걸어 들어가며 그린다. 색은 몇 단계로 끊어 칠한다.

// 0~1을 `steps`단계로 끊는다. 경계만 살짝 번진다.
fn cel(x: f32, steps: f32) -> f32 {
    let s = clamp(x, 0.0, 1.0) * steps;
    return (floor(s) + smoothstep(0.32, 0.68, fract(s))) / steps;
}

fn rainbow(at: f32) -> vec3f {
    let c = clamp(abs(fract(at + vec3f(0.0, 0.667, 0.333)) * 6.0 - 3.0) - 1.0, vec3f(0.0), vec3f(1.0));
    return pow(mix(vec3f(1.0), c, 0.78), vec3f(1.6));
}

// `at`은 어두운 곳에서 밝은 곳까지다. 무지개는 `hue`를 따라 빛깔이 바뀐다.
fn paint(style: u32, at: f32, hue: f32) -> vec3f {
    if (style == RAINBOW) {
        return mix(rainbow(hue) * (0.35 + 0.8 * at), vec3f(1.0), smoothstep(0.72, 1.0, at));
    }
    if (style == TINT) {
        // 옅은 빛깔도 씻겨 나가지 않게 짙게 물들이고, 가장 뜨거운 속만 희게 둔다.
        let deep = pow(tint, vec3f(1.7));
        return mix(mix(deep * 0.30, deep * 1.05, smoothstep(0.10, 0.60, at)), mix(tint, vec3f(1.0), 0.55), smoothstep(0.72, 1.0, at));
    }
    return ramp(style, at);
}

struct Ray {
    base: vec3f,
    way: vec3f,
    far: f32,
    // 걸음마다 층이 지지 않게 처음 자리를 흩는다.
    start: f32,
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

// 바닥에서 치솟는 회오리. 밑에서는 흙먼지를 끌어올린다.
fn twister(ray: Ray, size: vec3f, style: u32, seed: f32) -> vec4f {
    let time = scene.eye.w + seed * 20.0;
    let wide = size.x * 0.5;
    let stride = ray.far / 30.0;
    var pile = Pile(vec3f(0.0), 1.0, 0.0);
    for (var i = 0; i < 30; i++) {
        let t = (f32(i) + ray.start) * stride;
        let p = ray.base + ray.way * t;
        let y = p.y / size.y + 0.5;
        let sway = vec2f(sin(time * 2.3 + y * 3.6), cos(time * 1.9 + y * 3.0)) * 0.13 * wide * smoothstep(0.0, 0.3, y);
        let q = p.xz - sway;
        let r = length(q);
        let shell = wide * (0.20 + 0.60 * pow(y, 1.2) + 0.46 * exp(-y * 16.0));
        if (pile.open < 0.03) {
            break;
        }
        if (r > shell * 1.25) {
            continue;
        }
        let around = atan2(q.y, q.x) - time * 8.0 + y * 6.5;
        let ring = vec2f(cos(around), sin(around));
        // 넓은 띠가 감아 오르고, 그 위로 가는 결이 빠르게 지난다.
        let band = noise(vec3f(ring * 1.25, y * 6.5 - time * 1.1));
        let fine = noise(vec3f(ring * 3.0, y * 26.0 - time * 2.4));
        let gust = band * 0.68 + fine * 0.32;
        let wall = smoothstep(0.34, 0.0, abs(r / shell - 0.86));
        let body = wall * (0.07 + smoothstep(0.44, 0.58, gust) + 0.7 * exp(-y * 9.0) * band);
        let ends = smoothstep(1.0, 0.72, y + (band - 0.5) * 0.45);
        if (body * ends <= 0.0) {
            continue;
        }
        // 해를 받는 쪽과 등진 쪽, 띠의 마루와 골을 세 단계로 나눈다.
        let lit = cel(0.36 + 0.34 * dot(q / max(r, 0.01), normalize(scene.sun.xz)) + (gust - 0.52) * 2.4, 3.0);
        var color = paint(style, 0.16 + 0.80 * lit, y);
        color = mix(srgb(126.0, 98.0, 64.0) * (0.45 + 0.85 * lit), color, smoothstep(0.04, 0.34, y + (gust - 0.5) * 0.3));
        pile = heap(pile, color, 1.0 - exp(-body * ends * stride / wide * 9.0), t);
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
    let swell = noise(vec3f(at.xz * 0.95, time * 1.5)) * 0.7 + noise(vec3f(at.xz * 2.9, time * 2.6)) * 0.3;
    return tall * smoothstep(-1.10, 0.30, u) * smoothstep(1.02, 0.42, u) * (0.45 + 0.52 * swell);
}

// 바닥을 훑는 물결. 앞은 x다. 굽은 고리는 조각을 이어 붙인다.
fn surge(ray: Ray, size: vec3f, style: u32, bend: f32, world: vec3f, view: vec3f) -> vec4f {
    let time = scene.eye.w;
    let half_wide = size.x * 0.5 / 1.3;
    let slice = atan(size.z * 0.5 / (bend + size.x * 0.5)) * 1.004;
    let floor_at = -size.y * 0.5;
    let stride = ray.far / 32.0;
    var pile = Pile(vec3f(0.0), 1.0, 0.0);
    for (var i = 0; i < 32; i++) {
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
        let ends = select(smoothstep(0.0, 0.25, size.z * 0.5 - abs(p.z)), 1.0, bend > 0.0);
        let y = p.y - floor_at;
        if (style == WATER) {
            let high = crest(u.x, at, size.y) * ends;
            if (y > high) {
                // 물마루에서 튀는 물보라
                let spray = smoothstep(0.80, 0.90, noise(at * 8.0 - vec3f(0.0, time * 6.0, 0.0))) * smoothstep(0.45, 0.0, y - high) * step(0.35 * size.y, high);
                pile = heap(pile, vec3f(1.1), spray * 0.5, t);
                continue;
            }
            // 물 겉에 닿았다. 마루는 거품이고, 앞 비탈로 줄무늬가 흘러내린다.
            let slope = (crest(u.x + 0.12, at, size.y) - high) / (0.12 * half_wide);
            let veins = noise(vec3f(at.x * 3.0, y * 5.0 + time * 3.0, at.z * 3.0));
            let foam = smoothstep(0.60, 0.68, high / size.y * 0.60 + veins * 0.58 - (high - y) * 1.2);
            let foot = smoothstep(0.90, 0.98, u.x + (veins - 0.5) * 0.30);
            let lit = cel(0.30 + 0.45 * y / size.y + 0.20 * veins + 0.14 * clamp(-slope, -1.0, 1.0), 4.0);
            pile = heap(pile, mix(ramp(WATER, 0.18 + 0.72 * lit), vec3f(1.05), max(foam, foot)), 0.93, t);
            break;
        }
        // 앞으로 쏠려 핥아 오르는 혀. 겉은 어둡고 성기며, 속으로 갈수록 희게 탄다.
        let rush = vec3f(0.0, time * 3.8 + u.x * 0.6, 0.0);
        let tongue = noise(at * vec3f(2.1, 1.3, 2.1) - rush) * 0.60 + noise(at * vec3f(5.2, 2.8, 5.2) - rush * 1.7) * 0.40;
        let up = y / size.y;
        let lean = u.x - 0.45 * up;
        // 위로 갈수록 결이 크게 갈라져 혀가 따로따로 선다.
        let heat = 1.28 - up * 0.95 - lean * lean * 0.95 + (tongue - 0.5) * (1.5 + 2.4 * up);
        let cover = smoothstep(0.40, 1.05, heat) * ends * smoothstep(1.0, 0.80, up);
        if (cover <= 0.0) {
            continue;
        }
        let color = paint(style, 0.20 + 0.84 * cel((heat - 0.42) * 1.15, 4.0), dot(at.xz, vec2f(0.10, 0.10)) - y * 0.45 - time * 0.25) * 1.2;
        pile = heap(pile, color, 1.0 - exp(-cover * stride / half_wide * 5.0), t);
    }
    // 바닥에 닿는 폭 그대로 빛나는 테두리. 어디를 뛰어넘을지는 이 띠가 알린다.
    let down = (floor_at + 0.01 - ray.base.y) / min(ray.way.y, -0.001);
    if (ray.way.y < 0.0 && down <= ray.far + 0.02) {
        let u = across(ray.base + ray.way * down, bend, half_wide, slice);
        let line = smoothstep(1.0, 0.95, abs(u.x)) * (0.40 + 0.60 * smoothstep(0.72, 0.94, abs(u.x))) * u.y;
        pile = heap(pile, paint(style, 0.55, dot(world.xz, vec2f(0.10))) * 1.15, line * 0.85, down);
    }
    return piled(pile);
}

// x를 따라 뻗은 빛줄기. 흰 심지와 빛깔 있는 겉, 바깥의 번짐이다. 겉까지가 맞는 굵기다.
fn ray_of_light(ray: Ray, size: vec3f, style: u32) -> vec4f {
    let time = scene.eye.w;
    let radius = size.y * 0.5 / 1.7;
    let w = ray.way.yz;
    let t = clamp(-dot(ray.base.yz, w) / max(dot(w, w), 1e-5), 0.0, ray.far);
    reach = t;
    let p = ray.base + ray.way * t;
    let s = length(p.yz) / radius;
    let side = sign(ray.base.y * w.y - ray.base.z * w.x);
    let x = p.x;
    let flow = noise(vec3f(x * 0.8 - time * 13.0, side * s * 2.0, time * 2.0)) * 0.6 + noise(vec3f(x * 2.6 - time * 24.0, side * s * 4.0, 7.0)) * 0.4;
    let edge = s + (flow - 0.5) * 0.30;
    let core = smoothstep(0.60, 0.46, edge);
    let body = smoothstep(1.02, 0.92, edge);
    // 겉을 감고 달리는 두 가닥
    let coil = smoothstep(0.80, 0.95, sin(x * 2.4 - time * 22.0 + side * s * 1.9)) * body * (1.0 - core);
    let halo = pow(clamp(1.0 - (s - 0.85) / 0.85, 0.0, 1.0), 2.4) * (1.0 - body) * 0.55;
    let ends = smoothstep(0.0, 0.3, size.x * 0.5 - abs(x));
    let color = mix(paint(style, 0.42 + 0.22 * cel(flow, 3.0), x * 0.05), vec3f(1.0), max(core, coil * 0.7)) * (1.0 + 0.7 * core);
    let glow = paint(style, 0.45, x * 0.05) * halo;
    return vec4f(color * body + glow, body * 0.92 + halo * 0.25) * ends;
}

// 물방울의 겉까지의 거리. 앞(-z)이 둥글고 뒤로 꼬리가 가늘어진다.
fn droplet(q: vec3f, radius: f32, tail: f32) -> f32 {
    let time = scene.eye.w;
    let wobble = (noise(q * vec3f(1.5, 1.5, 0.9) / radius + vec3f(0.0, 0.0, -time * 5.0)) - 0.5) * 0.22 * radius;
    if (q.z <= 0.0) {
        return length(q) - radius + wobble;
    }
    return length(q.xy) - radius * pow(max(1.0 - q.z / tail, 0.0), 0.8) + wobble;
}

// 날아가는 것. 앞은 -z다.
fn missile(ray: Ray, size: vec3f, style: u32, seed: f32, part: f32) -> vec4f {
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
                let face = max(dot(n, -ray.way), 0.0);
                // 물은 가장자리가 밝고 속이 깊다. 위에서 받은 빛이 두 점으로 맺힌다.
                let lit = cel(0.18 + 0.75 * pow(1.0 - face, 1.4) + 0.30 * max(-n.y, 0.0), 4.0);
                let shine = smoothstep(0.90, 0.93, dot(n, normalize(vec3f(-0.25, 0.75, 0.0) - ray.way * 0.75)));
                let back = smoothstep(0.93, 0.96, dot(n, normalize(vec3f(0.35, -0.55, 0.0) - ray.way * 0.8)));
                return vec4f(ramp(WATER, 0.30 + 0.62 * lit) + shine * 1.3 + back * 0.6, 0.94);
            }
            t += max(d * 0.75, 0.01 * radius);
            if (t > ray.far) {
                break;
            }
        }
        return vec4f(0.0);
    }
    let stride = ray.far / 22.0;
    var pile = Pile(vec3f(0.0), 1.0, 0.0);
    for (var i = 0; i < 22; i++) {
        let t = (f32(i) + ray.start) * stride;
        let q = (ray.base + ray.way * t - head) / radius;
        // 뒤로 갈수록 가늘게 끌린다.
        let back = max(q.z, 0.0) * radius / tail;
        let r = length(vec3f(q.xy / max(1.0 - back * 0.75, 0.1), min(q.z, 0.0)));
        if (pile.open < 0.03) {
            break;
        }
        if (r > 1.6 || back > 1.0) {
            continue;
        }
        let rush = vec3f(0.0, 0.0, -time * 7.0);
        let spin = atan2(q.y, q.x) - time * 9.0 + q.z * 1.4;
        let turn = vec3f(vec2f(cos(spin), sin(spin)) * length(q.xy), q.z);
        let tongue = noise(turn * vec3f(1.5, 1.5, 0.7) + rush) * 0.6 + noise(turn * vec3f(3.4, 3.4, 1.5) + rush * 1.6) * 0.4;
        // 속에 물건이 든 것은 가운데를 비워 그 모습이 보이게 한다.
        let hollow = part * smoothstep(0.75, 0.10, q.z);
        let heat = 1.30 - r * 0.80 - back * 0.85 + (tongue - 0.5) * 2.0;
        let cover = smoothstep(0.36, 0.95, heat) * (1.0 - hollow);
        if (cover <= 0.0) {
            continue;
        }
        let color = paint(style, 0.16 + 0.84 * cel((heat - 0.42) * 0.95, 4.0), q.z * 0.12 + 0.1 * q.y) * 1.25;
        pile = heap(pile, color, 1.0 - exp(-cover * stride / radius * 3.6), t);
    }
    return piled(pile);
}

// 몸을 감아 도는 바람 줄기. 앞면은 앞의 줄기만, 뒷면은 뒤의 줄기만 그려 몸이 그 사이에 낀다.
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
    let off = abs(fract(helix) - 0.5 + 0.05 * sin(q.y * 9.0 + time * 6.0));
    let wide = 0.17 * pow(along, 1.6) * smoothstep(1.0, 0.94, along) * sqrt(max(1.0 - q.y * q.y, 0.0));
    let body = smoothstep(wide, wide * 0.72, off) * smoothstep(0.012, 0.04, wide);
    let core = smoothstep(wide * 0.50, wide * 0.34, off) * smoothstep(0.03, 0.07, wide);
    return vec4f(paint(style, 0.36 + 0.50 * core, around + q.y * 0.3), 0.70) * body * along;
}

// 둥근 뭉치들을 부드럽게 이은 구름의 겉까지의 거리.
fn puffy(p: vec3f, size: vec3f, seed: f32) -> f32 {
    let time = scene.eye.w * 0.5 + seed * 30.0;
    let wide = size.x * 0.5;
    var near = length(p * vec3f(1.0, 1.7, 1.0)) - wide * 0.62;
    for (var i = 0.0; i < 9.0; i += 1.0) {
        let a = i / 9.0 * TAU + time * 0.25;
        let luck = random(vec3f(i, seed, 4.0));
        let ball = vec3f(cos(a) * wide * 0.62, (luck - 0.55) * size.y * 0.28 + sin(time * 1.3 + i * 2.0) * 0.04, sin(a) * wide * 0.62);
        let d = length(p - ball) - wide * (0.21 + 0.12 * luck);
        let h = clamp(0.5 + 0.5 * (d - near) / 0.16, 0.0, 1.0);
        near = mix(d, near, h) - 0.16 * h * (1.0 - h);
    }
    return near + (noise(p * 3.2 + time * 0.4) - 0.5) * 0.10;
}

// 뭉게뭉게한 먹구름. 속에서 번개가 `flash`만큼 비친다.
fn cumulus(ray: Ray, size: vec3f, seed: f32, flash: f32) -> vec4f {
    var t = 0.0;
    for (var i = 0; i < 34; i++) {
        let p = ray.base + ray.way * t;
        let d = puffy(p, size, seed);
        if (d < 0.02) {
            reach = t;
            let e = vec2f(0.09, 0.0);
            let n = normalize(vec3f(puffy(p + e.xyy, size, seed), puffy(p + e.yxy, size, seed), puffy(p + e.yyx, size, seed)) - d);
            let edge = 1.0 - max(dot(n, -ray.way), 0.0);
            let lit = cel(0.45 + 0.55 * n.y + 0.16 * n.x, 4.0);
            let inside = smoothstep(0.45, 0.75, noise(p * 1.3 + scene.eye.w)) * flash;
            let color = mix(tint * 0.30, mix(tint, vec3f(1.0), 0.18), lit) + vec3f(0.42, 0.36, 0.62) * pow(edge, 4.0) * 0.25 + vec3f(1.0, 0.92, 0.65) * inside * 1.6;
            return vec4f(color, 1.0);
        }
        t += max(d * 0.85, 0.02);
        if (t > ray.far) {
            break;
        }
    }
    return vec4f(0.0);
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
    let ray = Ray(hit, way, max(min(gaps.x, min(gaps.y, gaps.z)), 0.0), grain);
    var out = vec4f(0.0);
    switch (kind) {
        case 0u: { out = twister(ray, size, style, seed); }
        case 1u: { out = surge(ray, size, style, part * 32.0, in.world, view); }
        case 2u: { out = ray_of_light(ray, size, style); }
        case 3u: { out = missile(ray, size, style, seed, part); }
        case 4u: { out = swirl(ray, size, style, seed, front); }
        default: { out = cumulus(ray, size, seed, part); }
    }
    return out * min(strength, 1.0);
}

// 위험한 것이 지나갈 바닥의 띠. 테두리까지가 맞는 자리이고, `part`만큼 차오르며 갈매기가 가는 쪽(x)으로 흐른다.
fn runway(p: vec2f, size: vec2f, part: f32, strength: f32) -> vec4f {
    let inside = min(size.y * 0.5 - abs(p.y), size.x * 0.5 - abs(p.x));
    let thin = min(0.10, size.y * 0.12);
    let line = smoothstep(thin, thin * 0.6, inside);
    let along = p.x + size.x * 0.5;
    let full = smoothstep(0.25, 0.0, along - part * (size.x + 0.3));
    let front = smoothstep(0.45, 0.0, abs(along - part * (size.x + 0.3))) * step(part, 0.99);
    let arrow = fract((along + abs(p.y) * 0.55) / 1.9 - scene.eye.w * 1.7);
    let chevron = smoothstep(0.62, 0.68, arrow) * smoothstep(0.96, 0.90, arrow) * smoothstep(0.0, size.y * 0.22, inside) * step(1.2, size.y);
    let heat = noise(vec3f(p * 1.6, scene.eye.w * 1.4));
    let glow = exp(-inside * 4.0) * 0.45;
    let ink = line * 0.95 + glow + (0.16 + 0.14 * heat) * (0.45 + 0.75 * full) + chevron * (0.20 + 0.35 * full) + front * 0.35;
    return beam(ramp(TINT, 0.33 + 0.14 * max(line, max(front, chevron * full))), ink * strength, 0.62);
}

// 일곱 빛깔의 활. `tint`는 (시작, 끝, 안쪽 반지름)이고 각도는 한 바퀴를 1로 센다.
fn arc(q: vec2f, strength: f32) -> vec4f {
    let far = length(q);
    var at = atan2(q.y, q.x) / TAU;
    // 활은 반 바퀴를 조금 넘을 수 있으므로 -1/4 바퀴에서 끊는다.
    at = select(at, at + 1.0, at < -0.25);
    let across = (far - tint.z) / (1.0 - tint.z);
    let ends = smoothstep(0.0, 0.03, at - tint.x) * smoothstep(0.0, 0.03, tint.y - at);
    let flow = noise(vec3f(q * 7.0, scene.eye.w * 3.0)) * 0.6 + noise(vec3f(at * 60.0 - scene.eye.w * 9.0, across * 6.0, 2.0)) * 0.4;
    let body = smoothstep(0.0, 0.14, across + (flow - 0.5) * 0.12) * smoothstep(1.0, 0.86, across + (flow - 0.5) * 0.12);
    let glint = smoothstep(0.66, 0.80, flow);
    return beam(mix(rainbow(0.80 * (1.0 - across)), vec3f(1.0), glint * 0.65), body * ends * (0.62 + 0.38 * flow + glint * 0.3) * strength, 0.60);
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

// 태워서 찍은 불(assets/fire.jpg)의 한 장면. 한 장에 네 칸, 한 칸에 색 채널마다 하나씩 열여섯 장면이 들어 있다.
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
    let color = 1.0 - exp(-light * vec3f(9.0, 2.2, 0.22));
    return vec4f(color * (1.0 + light), 1.0 - exp(-light * 9.0));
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
        return sprite(p.xy * 2.0, kind, element, seed, part, strength);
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
                fire += (1.0 - fire.a) * blaze(uv, 64u, 32u, fract(seed + floor(x) * 0.37 + f32(i) * 0.21), vec2f(dx.x, -dx.y) / size, vec2f(dy.x, -dy.y) / size, strength);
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
            return beam(ramp(element, 0.30 + lick * 0.2 + fine * 0.2), (pow(edge, 1.5) * 0.9 + 0.05) * lick * strength, 0.55);
        }
        case RIBBON: { return ribbon(p, element, f32(kind), part, strength * select(1.0, away, part == 0.0)); }
        case PILLAR: {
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
                return beam(ramp(element, 0.35 + veil * 0.55), (veil * 0.75 + 0.05) * (0.25 + facing) * smoothstep(0.0, 0.05, y) * smoothstep(1.0, 0.70, y) * strength * away, 0.35);
            }
            if (kind == 2u) {
                // 무언가 떨어질 길. 줄기가 아래로 쏟아진다.
                let fall = noise(vec3f(cos(angle) * 4.0, in.world.y * 0.7 + scene.eye.w * 7.0, sin(angle) * 4.0));
                return beam(ramp(element, 0.26 + fall * 0.16), (0.12 + 0.55 * smoothstep(0.45, 0.8, fall) + pow(edge, 3.0) * 0.6) * strength, 0.5);
            }
            if (kind == 3u) {
                // 충격파 위로 타오르는 낮은 장막.
                let tongue = noise(vec3f(in.world.xz * 1.3, scene.eye.w * 3.0)) * 0.6 + noise(vec3f(in.world.xz * 3.4, scene.eye.w * 5.0)) * 0.4;
                let flame = smoothstep(tongue * 1.25, tongue * 0.55, y);
                return beam(ramp(element, 0.55 - y * 0.35), flame * (0.20 + 0.60 * pow(edge, 0.7)) * strength, 0.45);
            }
            // 놓인 대롱의 빛기둥은 끝없이 오른다.
            let rise = select(part * 13.0, scene.eye.w * 1.6, part == 0.0);
            let streak = noise(vec3f(cos(angle) * 7.0, y * 2.5 - rise, sin(angle) * 7.0));
            let body = pow(facing, 1.6) * (0.35 + 0.9 * smoothstep(0.45, 0.85, streak));
            return beam(ramp(element, 0.30 + streak * 0.35), body * pow(1.0 - y, 1.3) * smoothstep(0.0, 0.04, y) * strength, 0.45);
        }
        case RUNE: {
            if (kind == 6u) {
                // 불의 고리에 달아오른 바닥. 한 토막씩 그린다. 색에는 (고리의 반지름, 토막의 반각, 맞는 반폭)이 온다.
                let q = p.xz * in.side.xz + vec2f(tint.x, 0.0);
                let off = (length(q) - tint.x) / tint.z;
                let coal = noise(vec3f(in.world.xz * 2.6, scene.eye.w * 1.3)) * 0.6 + noise(vec3f(in.world.xz * 7.0, scene.eye.w * 2.6)) * 0.4;
                // 바깥은 맞는 폭에서 또렷이 끊기고, 지나온 안쪽은 식으며 길게 스러진다.
                let hot = smoothstep(1.0, 0.75, off) * smoothstep(-2.6, 0.2, off);
                let heat = hot * hot * (0.35 + 1.1 * coal);
                let color = 1.0 - exp(-heat * vec3f(3.6, 0.42, 0.03));
                return vec4f(color * (1.0 + heat * 0.6), 1.0 - exp(-hot * 2.6)) * step(abs(q.y), q.x * tan(tint.y)) * near;
            }
            let q = p.xz * 2.0;
            if (kind == 1u) {
                // 퍼져 나가는 고리.
                let far = length(q);
                let teeth = noise(vec3f(normalize(q) * 6.0, part * 6.0)) * 0.18;
                let ring = smoothstep(0.55 + teeth, 0.93, far) * smoothstep(1.0, 0.95, far);
                return beam(ramp(element, 0.25 + ring * 0.25), ring * strength, 0.55);
            }
            if (kind == 2u) {
                // 떨어질 자리. `part`만큼 차오르고, 다 차면 떨어진다.
                let far = length(q);
                let rim = smoothstep(0.80, 0.86, far) * smoothstep(1.0, 0.95, far);
                let full = smoothstep(part * 0.82 + 0.02, part * 0.82 - 0.02, far);
                let front = smoothstep(0.07, 0.0, abs(far - part * 0.82));
                let turn = (atan2(q.y, q.x) / TAU + 0.5) * 12.0 + scene.eye.w * 0.8;
                let dash = smoothstep(0.30, 0.22, abs(fract(turn) - 0.5)) * smoothstep(0.66, 0.70, far) * smoothstep(0.78, 0.74, far);
                return beam(ramp(element, 0.36 + front * 0.4), (rim * 0.95 + full * 0.42 + front * 0.6 + dash * 0.7) * strength, 0.75);
            }
            if (kind == 3u) {
                // 바닥에 번지는 빛무리.
                let far = length(q);
                return beam(ramp(element, 0.40), pow(max(1.0 - far, 0.0), 1.6) * strength, 0.2);
            }
            if (kind == 8u) {
                return runway(p.xz * in.side.xz, in.side.xz, part, strength);
            }
            if (kind == 9u) {
                return arc(q, strength);
            }
            let ink = rune(q, element, part);
            return beam(ramp(element, 0.36 + min(ink, 1.0) * 0.36), ink * strength, 0.6);
        }
        case TRAIL: {
            if (in.side.y < -0.9) {
                return vec4f(0.0);
            }
            let y = p.y + 0.5;
            let angle = atan2(p.z, p.x);
            let streak = noise(vec3f(cos(angle) * 2.6, y * 3.0 - scene.eye.w * 9.0 + seed * 50.0, sin(angle) * 2.6));
            let body = pow(facing, 1.2) * pow(1.0 - y, 1.1) * smoothstep(0.0, 0.08, y) * (0.30 + 0.95 * smoothstep(0.35, 0.75, streak));
            return beam(ramp(element, 0.72 - y * 0.45 + (streak - 0.5) * 0.4), body * strength, 0.4);
        }
        case FIN: {
            let y = p.y + 0.5;
            let ray = pow(0.5 + 0.5 * cos(p.x * 46.0 / (0.4 + y)), 3.0);
            let drift = noise(vec3f(p.xy * 5.0, scene.eye.w * 0.9));
            let shine = smoothstep(0.62, 0.85, drift);
            return beam(ramp(element, 0.22 + y * 0.40 + ray * 0.18 + edge * 0.25 + shine * 0.35), 0.85 * strength, 0.80);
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
// 눈앞을 스치는 벽과 안내판과 소품은 통째로 비운다. 두 사람보다 높은 윗면도 비워야 창틀의 가로대만 허공에 남지 않는다.
fn opened(in: Varying) -> bool {
    var open = 0.0;
    let small = in.material == PLAIN || in.material == WOOD;
    let board = in.material == PLAIN && in.form == BOARD;
    let whole = in.form == WHOLE;
    let above = in.world.y > max(scene.heroes[0].y, scene.heroes[1].y) + 1.0;
    if (board || whole || in.normal.y < 0.5 || in.world.y > scene.eye.y - 0.7 || (small && (in.form == LUCENT || above))) {
        var reach = select(2.0, 3.0, small);
        if (board) {
            reach = 7.5;
        } else if (whole) {
            reach = 4.5;
        }
        // 연출의 화면에서는 눈에 닿을 만큼 가까운 것만 비운다.
        let film = 1.0 + 0.75 * min(scene.heroes[0].w, min(scene.heroes[1].w, 0.0));
        open = smoothstep((reach + 2.0) * film, reach * film, distance(in.world, scene.eye.xyz));
    }
    // 구덩이에 빠지면 눈이 축대 속으로 들어간다.
    if (in.material == BRICK && in.form == FAR) {
        open = smoothstep(9.0, 6.0, distance(in.world, scene.eye.xyz));
    }
    for (var i = 0; i < 2; i++) {
        let hero = scene.heroes[i];
        let to = hero.xyz - scene.eye.xyz;
        let far = length(to);
        let way = in.world - scene.eye.xyz;
        let deep = dot(way, to) / far;
        if (hero.w <= 0.0 || deep < 0.0 || deep > far - 0.6 || (in.normal.y > 0.5 && in.world.y < hero.y)) {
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

@fragment
fn fs(in: Varying) -> @location(0) vec4f {
    // 미분은 갈라지기 전에 구해야 한다.
    var s: Surface;
    s.world = in.world;
    s.dx = dpdx(in.world);
    s.dy = dpdy(in.world);
    let picture = textureSampleGrad(pictures, picture_sampler, in.uv, in.layer, dpdx(in.uv), dpdy(in.uv)).rgb;

    var o: Surface;
    o.world = in.local;
    o.dx = dpdx(in.local);
    o.dy = dpdy(in.local);
    let side = pow(abs(normalize(in.side)), vec3f(6.0));
    o.weight = side / (side.x + side.y + side.z);

    let view = normalize(in.world - scene.eye.xyz);
    if (in.still == 1u && (in.material <= BRICK && in.material != SKY && in.material != GLOW || in.material <= BUBBLE && in.form == WHOLE) && opened(in)) {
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
        return castle(in, dpdx(in.uv) * 0.6, dpdy(in.uv) * 0.6, view);
    }
    if (in.material == HALL) {
        tint = in.color.rgb;
        // `props.py`의 문틀 안쪽(RADIUS, LEAN, SPRING)만 그린다.
        if (length(vec2f(abs(in.local.x) + 0.55, max(in.local.y - 0.15, 0.0))) > 1.76) {
            discard;
        }
        return vec4f(hall(in.local.xy, in.normal), 1.0);
    }
    var normal = normalize(in.normal);
    let facing = pow(abs(normal), vec3f(6.0));
    s.weight = facing / (facing.x + facing.y + facing.z);

    if (in.material == BRICK && in.form == FAR) {
        return vec4f(sunken(far_castle(in, s, normal, view), in.world, view), 1.0);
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
        case BRICK: {
            if (abs(normal.y) > 0.5) {
                // 벽돌벽의 머리에는 빛바랜 판석을 얹는다.
                let gray = dot(in.color.rgb, vec3f(0.30, 0.59, 0.11)) * vec3f(1.25, 1.12, 1.0);
                ground = masonry(in, s, normal, STONE_PICTURE, 5.0, mix(gray, in.color.rgb, 0.35));
            } else {
                ground = masonry(in, s, normal, BRICK_PICTURE, 5.6, in.color.rgb);
            }
        }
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
                // 어두운 캐릭터가 배경에 묻히지 않게 조금 밝힌다.
                base *= 1.3 * mix(0.80, 1.06, smoothstep(-0.8, 0.5, normal.y));
            }
            // 하늘을 등진 윤곽은 캐릭터처럼 밝게 선다.
            rim_light = 0.10 + 0.30 * smoothstep(-0.2, 0.7, normal.y);
            // 잎은 장마다 가장자리로 잡혀 서리가 내린 듯 허옇게 뜬다.
            rim_light *= 1.0 - 0.9 * leaf;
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
    base = ground.base;
    normal = ground.normal;
    let direct = max(dot(normal, scene.sun.xyz), 0.0);
    let sun = direct * sunlight(in.world, flat);
    // 폭풍 치는 저녁의 푸른 빛과 달빛. 캐릭터와 소품은 어두운 성에서 도드라지게 더 밝게 비춘다.
    let lift = select(1.35, 1.0, ground_like || in.material == GRASS);
    var ambient = mix(vec3f(0.19, 0.20, 0.28), vec3f(0.29, 0.37, 0.50), normal.y * 0.5 + 0.5) * lift;
    var beam_color = vec3f(0.62, 0.62, 0.62) * lift;
    if (in.material == BRICK && abs(flat.y) < 0.5) {
        // 벽에 고루 감도는 온기. 불빛이 고인 자리는 벽등마다 `gothic::lamp`가 놓는다.
        let warmth = noise(in.world * vec3f(0.10, 0.12, 0.10) + 60.0);
        ambient += vec3f(0.38, 0.23, 0.09) * (0.50 + 0.35 * warmth);
    }
    var rim = pow(1.0 - max(dot(normal, -view), 0.0), 3.0) * rim_light;
    if (scene.sun.w > 0.0) {
        ambient = mix(vec3f(0.050, 0.060, 0.095), vec3f(0.090, 0.130, 0.205), normal.y * 0.5 + 0.5) * (1.0 + 2.2 * flash());
        beam_color = vec3f(0.40, 0.46, 0.60);
        rim *= 0.25;
    }
    var color = base * (ambient + beam_color * sun) + rim;
    if (ground.gloss > 0.0) {
        let mirror = reflect(view, normal);
        // 해의 넓은 윤기와, 금속에 비치는 하늘과 땅.
        let spark = pow(max(dot(mirror, scene.sun.xyz), 0.0), 18.0) * smoothstep(0.0, 0.2, sun);
        color += (base * 0.8 + 0.2) * spark * ground.gloss * 1.6;
        color *= 1.0 + shine * mix(-0.30, 0.35, smoothstep(-0.25, 0.45, mirror.y));
    }
    if (in.material == PLAIN && (in.form == LUCENT || in.form == BOARD)) {
        color += base * 0.7;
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
    } else if (in.material == GLOW) {
        color = base * (0.85 + 0.3 * direct) + rim;
        // 유리막이 눈앞에 오면 화면을 뿌옇게 덮지 않게 걷힌다.
        if (cover < 0.5 && abs(flat.y) < 0.5) {
            cover *= smoothstep(1.0, 8.0, distance(in.world, scene.eye.xyz));
        }
    } else if (in.material == CRYSTAL) {
        if (in.form == FROZEN) {
            color = frozen(in, normal, view);
        } else {
            color = crystal(in, normal, view);
        }
    }
    if (in.material < HERO) {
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
        return vec4f(mix(base, film, 0.50) + 0.18 + around + shine, clamp(in.color.a + edge * edge * edge * 0.85 + shine, 0.0, 1.0));
    }
    let far = distance(in.world, scene.eye.xyz);
    // 스스로 빛나는 것은 바래지 않는다. 심장의 보랏빛 하늘이 회색으로 뜨지 않게 한다.
    let fog = select(smoothstep(70.0, 320.0, far) * 0.9, 0.0, in.material == GLOW);
    color = mix(color, sky(vec3f(view.x, max(view.y, 0.0), view.z)), fog);
    color = sunken(color, in.world, view);
    return vec4f(color, cover);
}

// 구석과 물체의 발치가 받는 그늘. 화면의 깊이만 보고 절반 크기로 그린다.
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
const TAPS = 10;

@fragment
fn fs_shade(@builtin(position) clip: vec4f) -> @location(0) f32 {
    let rows = transpose(scene.view_proj);
    let lens = vec2f(length(rows[0].xyz), length(rows[1].xyz));
    let at = floor(clip.xy) * 2.0;
    let here = seen(at, lens);
    if (here.z > 60.0) {
        return 1.0;
    }
    // 물체의 가장자리에서는 같은 면에 있는 쪽의 이웃으로 법선을 구한다.
    let right = seen(at + vec2f(2.0, 0.0), lens) - here;
    let left = here - seen(at - vec2f(2.0, 0.0), lens);
    let down = seen(at + vec2f(0.0, 2.0), lens) - here;
    let up = here - seen(at - vec2f(0.0, 2.0), lens);
    let across = select(left, right, abs(right.z) < abs(left.z));
    let along = select(up, down, abs(down.z) < abs(up.z));
    let normal = normalize(cross(across, along));
    let far = clamp(REACH * lens.y * scene.rect.w * 0.5 / here.z, 4.0, 160.0);
    // 네 칸마다 되풀이되는 각도. post.wgsl이 네 칸을 섞어 지운다.
    let cell = vec2u(clip.xy) & vec2u(3u);
    let odd = cell.x ^ cell.y;
    let turn = f32((odd & 1u) * 8u + (cell.y & 1u) * 4u + (odd >> 1u) * 2u + (cell.y >> 1u)) / 16.0 * TAU;
    var shade = 0.0;
    for (var i = 0; i < TAPS; i++) {
        let angle = turn + f32(i) * 2.4;
        let v = seen(at + vec2f(cos(angle), sin(angle)) * far * sqrt((f32(i) + 0.5) / f32(TAPS)), lens) - here;
        let gap = length(v) + 0.001;
        shade += max(dot(v, normal) / gap - 0.12, 0.0) * smoothstep(REACH * 1.3, REACH * 0.3, gap);
    }
    return mix(1.0 - clamp(shade / f32(TAPS) * 4.2, 0.0, 0.85), 1.0, smoothstep(35.0, 60.0, here.z));
}
