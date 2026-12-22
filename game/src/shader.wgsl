struct Scene {
    view_proj: mat4x4f,
    sun_view_proj: mat4x4f,
    // w는 시각(초).
    eye: vec4f,
    sun: vec4f,
}
@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var shadow_map: texture_depth_2d;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;
@group(0) @binding(3) var pictures: texture_2d_array<f32>;
@group(0) @binding(4) var picture_sampler: sampler;
@group(0) @binding(5) var<storage, read> bones: array<mat4x4f>;

// `Instance.material` 값. render.rs와 같아야 한다.
const TERRAIN = 1u;
const SKY = 2u;
const GLOW = 3u;
const GRASS = 4u;
const CRYSTAL = 5u;
const WOOD = 6u;
const STONE = 7u;
const CLIFF = 8u;
const BUBBLE = 9u;

// 텍스처 번호. shapes.rs의 순서와 같아야 한다.
const GRASS_PICTURE = 1u;
const CLIFF_PICTURE = 2u;
const STONE_PICTURE = 3u;
const WOOD_PICTURE = 4u;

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

fn place(vertex: Vertex, in: Instance) -> vec3f {
    let bent = bend(vertex, in, vec4f(vertex.position, 1.0)).xyz;
    var world = (mat4x4f(in.m0, in.m1, in.m2, in.m3) * vec4f(bent, 1.0)).xyz;
    if (in.material == GRASS) {
        // 뿌리는 그대로 두고 끝만 흔든다. 바람이 길을 따라 물결친다.
        let gust = sin(scene.eye.w * 2.2 + world.x * 0.35 + world.z * 0.45) + 0.4 * sin(scene.eye.w * 5.1 + world.x * 2.0);
        world += vec3f(0.10, 0.0, 0.06) * gust * (vertex.position.y + 0.5);
    }
    return world;
}

@vertex
fn vs_shadow(vertex: Vertex, in: Instance) -> @builtin(position) vec4f {
    if (in.material == SKY || in.material == GLOW) {
        // 하늘과 빛나는 것은 그림자가 없다. 화면 밖으로 버린다.
        return vec4f(0.0, 0.0, -1.0, 1.0);
    }
    return scene.sun_view_proj * vec4f(place(vertex, in), 1.0);
}

@vertex
fn vs(vertex: Vertex, in: Instance) -> Varying {
    let model = mat4x4f(in.m0, in.m1, in.m2, in.m3);
    let world = place(vertex, in);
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
    return out;
}

const HORIZON = vec3f(0.80, 0.88, 0.86);
const ZENITH = vec3f(0.10, 0.36, 0.68);

fn sky(dir: vec3f) -> vec3f {
    let toward = max(dot(dir, scene.sun.xyz), 0.0);
    let glow = pow(toward, 24.0);
    let disc = smoothstep(0.9985, 0.9992, toward);
    // 구름 바다가 있는 아래쪽은 밝다.
    let height = smoothstep(-0.05, 0.6, dir.y);
    return mix(HORIZON, ZENITH, height) + vec3f(0.30, 0.22, 0.10) * glow + disc;
}

// 세 방향에서 비춘 텍스처를 면의 방향에 따라 섞는다. UV가 없는 도형에 쓴다.
struct Surface {
    world: vec3f,
    dx: vec3f,
    dy: vec3f,
    weight: vec3f,
}

fn wrap(s: Surface, layer: u32, size: f32) -> vec3f {
    let p = s.world / size;
    let dx = s.dx / size;
    let dy = s.dy / size;
    let x = textureSampleGrad(pictures, picture_sampler, vec2f(p.z, -p.y), layer, vec2f(dx.z, -dx.y), vec2f(dy.z, -dy.y)).rgb;
    let y = textureSampleGrad(pictures, picture_sampler, p.xz, layer, dx.xz, dy.xz).rgb;
    let z = textureSampleGrad(pictures, picture_sampler, vec2f(p.x, -p.y), layer, vec2f(dx.x, -dx.y), vec2f(dy.x, -dy.y)).rgb;
    return x * s.weight.x + y * s.weight.y + z * s.weight.z;
}

fn terrain(in: Varying, s: Surface) -> vec3f {
    let grass = in.color.rgb * wrap(s, GRASS_PICTURE, 5.0) * 1.12;
    if (in.normal.y > 0.7) {
        // 달리는 속도와 거리를 읽을 수 있는 옅은 바둑판무늬.
        let cell = floor(in.world.xz / 2.0);
        let odd = abs((cell.x + cell.y) % 2.0);
        return grass * (0.94 + 0.10 * odd);
    }
    // 풀이 절벽 위로 들쭉날쭉 늘어진다.
    let along = in.world.x + in.world.z;
    let drape = 0.32 + 0.12 * sin(along * 2.1) + 0.10 * abs(sin(along * 5.3));
    if (in.depth < drape) {
        return grass * 0.8;
    }
    // 풀 바로 아래는 그늘져 있다.
    return wrap(s, CLIFF_PICTURE, 5.0) * mix(0.55, 1.0, smoothstep(0.0, 0.5, in.depth - drape));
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
    return in.color.rgb * (0.62 + 0.45 * band) + vec3f(0.55, 0.85, 1.0) * edge * 0.7 + glint;
}

@fragment
fn fs(in: Varying) -> @location(0) vec4f {
    // 미분은 갈라지기 전에 구해야 한다.
    var s: Surface;
    s.world = in.world;
    s.dx = dpdx(in.world);
    s.dy = dpdy(in.world);
    let picture = textureSampleGrad(pictures, picture_sampler, in.uv, in.layer, dpdx(in.uv), dpdy(in.uv)).rgb;

    let view = normalize(in.world - scene.eye.xyz);
    if (in.material == SKY) {
        return vec4f(sky(view), 1.0);
    }
    let normal = normalize(in.normal);
    let facing = pow(abs(normal), vec3f(6.0));
    s.weight = facing / (facing.x + facing.y + facing.z);

    var base = in.color.rgb * picture;
    switch (in.material) {
        case TERRAIN: { base = terrain(in, s); }
        case WOOD: { base *= wrap(s, WOOD_PICTURE, 3.0) * 1.5; }
        case STONE: { base *= wrap(s, STONE_PICTURE, 5.0) * 1.3; }
        case CLIFF: { base *= wrap(s, CLIFF_PICTURE, 5.0); }
        default: {}
    }
    let direct = max(dot(normal, scene.sun.xyz), 0.0);
    let sun = direct * sunlight(in.world, normal);
    // 그림자 속은 하늘빛을 받아 푸르다.
    let ambient = mix(vec3f(0.30, 0.28, 0.34), vec3f(0.44, 0.52, 0.64), normal.y * 0.5 + 0.5);
    let rim = pow(1.0 - max(dot(normal, -view), 0.0), 3.0) * 0.12;
    var color = base * (ambient + vec3f(0.84, 0.74, 0.56) * sun) + rim;
    if (in.material == GLOW) {
        color = base * (0.85 + 0.3 * direct) + rim;
    } else if (in.material == CRYSTAL) {
        color = crystal(in, normal, view);
    }
    if (in.material == BUBBLE) {
        // 비누막은 가장자리일수록 진하고 무지갯빛이 흐른다.
        let edge = 1.0 - abs(dot(normal, view));
        let film = 0.5 + 0.5 * cos(6.283 * (edge * 1.6 + normal.y * 0.5 + scene.eye.w * 0.4 + vec3f(0.0, 0.33, 0.67)));
        let shine = pow(max(dot(reflect(view, normal), scene.sun.xyz), 0.0), 40.0);
        return vec4f(mix(base, film, 0.45) + 0.25 + shine, clamp(in.color.a + edge * edge * 0.75 + shine, 0.0, 1.0));
    }
    let far = distance(in.world, scene.eye.xyz);
    let fog = smoothstep(70.0, 320.0, far) * 0.9;
    return vec4f(mix(color, sky(vec3f(view.x, max(view.y, 0.0), view.z)), fog), in.color.a);
}
