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
const PLAIN = 0u;
const TERRAIN = 1u;
const SKY = 2u;
const GLOW = 3u;
const GRASS = 4u;
const CRYSTAL = 5u;
const WOOD = 6u;
const STONE = 7u;
const CLIFF = 8u;
const BUBBLE = 9u;
const HERO = 10u;
const FLAME = 11u;
const AURA = 12u;
const RIBBON = 13u;
const PILLAR = 14u;
const RUNE = 15u;
const SPRITE = 16u;
const FIN = 17u;

// 원소 번호. forms.rs의 `code`와 같아야 한다. 0은 원소가 없다.
const EARTH = 1u;
const WIND = 2u;
const FIRE = 3u;
const WATER = 4u;

// 텍스처 번호. shapes.rs의 순서와 같아야 한다.
const GRASS_PICTURE = 1u;
const CLIFF_PICTURE = 2u;
const STONE_PICTURE = 3u;
const WOOD_PICTURE = 4u;
const PAINT_PICTURE = 5u;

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
    var bent = bend(vertex, in, vec4f(vertex.position, 1.0)).xyz;
    if (in.material == FLAME) {
        // 꽃잎을 끝이 뾰족한 불꽃으로 오므린다.
        let up = clamp(bent.y + 0.5, 0.0, 1.0);
        bent.x *= 1.25 - 1.22 * pow(up, 1.7);
        // 끝은 뒤로 눕는다.
        bent.z += 0.22 * up * up;
    }
    var world = (mat4x4f(in.m0, in.m1, in.m2, in.m3) * vec4f(bent, 1.0)).xyz;
    if (in.material == GRASS) {
        // 뿌리는 그대로 두고 끝만 흔든다. 바람이 길을 따라 물결친다.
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
    if (in.material == SKY || in.material == GLOW || in.material == FLAME) {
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
    out.form = in.form;
    if (in.material >= HERO) {
        // 옷과 빛의 무늬는 크기와 상관없이 도형 안의 자리로 그린다.
        out.local = vertex.position;
        out.side = vertex.normal;
        // 상자의 한 면만 쓴다.
        if ((in.material == SPRITE && vertex.normal.z < 0.5) || (in.material == RUNE && vertex.normal.y < 0.5)) {
            out.clip = vec4f(0.0, 0.0, -1.0, 1.0);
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
        // 넓은 얼룩으로 마른 풀과 짙은 풀이 섞인다.
        let patch_tone = wrap(s, PAINT_PICTURE, 23.0).r;
        let tone = mix(vec3f(0.66, 0.74, 0.80), vec3f(1.12, 1.03, 0.86), smoothstep(0.62, 0.92, patch_tone));
        return grass * tone * (0.97 + 0.05 * odd);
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

// 무늬 없는 부품을 캐릭터 텍스처처럼 칠한다. 채도를 낮추고 붓질을 얹고, 아래와 가장자리를 짙게 한다.
fn painted(color: vec3f, s: Surface, normal: vec3f, view: vec3f) -> vec3f {
    let muted = mix(vec3f(dot(color, vec3f(0.30, 0.59, 0.11))), color, 0.95);
    let broad = wrap(s, PAINT_PICTURE, 2.6).r;
    let fine = wrap(s, PAINT_PICTURE, 0.9).r;
    let stroke = mix(1.0, broad * fine * 1.7, 0.40);
    // 어두운 획은 보랏빛으로, 밝은 획은 따뜻하게 물든다.
    let tint = mix(vec3f(0.93, 0.89, 0.98), vec3f(1.10, 1.07, 1.0), smoothstep(0.8, 1.05, stroke));
    let under = mix(0.72, 1.06, smoothstep(-0.8, 0.5, normal.y));
    let edge = 1.0 - 0.35 * pow(1.0 - abs(dot(normal, view)), 2.0);
    return muted * stroke * tint * under * edge;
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

fn progress(form: u32) -> f32 {
    return f32(form >> 16u) / 65535.0;
}

fn hero_color(in: Varying, color: vec3f, normal: vec3f) -> vec3f {
    // 동물은 얼굴에 가릴 살이 없다.
    let kid = (in.form >> 4u & 3u) == 0u;
    let p = in.local;
    let face = f32(kid) * smoothstep(0.27, 0.21, abs(p.x)) * smoothstep(0.34, 0.38, p.y) * smoothstep(0.72, 0.66, p.y) * smoothstep(-0.10, -0.16, p.z);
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
        color = ramp(light, 0.98 - edge * 0.95 + (flow - 0.5) * 0.35);
    }
    return mix(color, ramp(light, 1.0), smoothstep(0.075, 0.0, abs(height - sweep)));
}

// 색은 알파를 미리 곱한 값이다. 알파가 작을수록 더해지는 빛에 가깝다.
fn beam(color: vec3f, strength: f32, cover: f32) -> vec4f {
    let s = clamp(strength, 0.0, 1.0);
    return vec4f(color * s, s * cover);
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
fn sprite(q: vec2f, kind: u32, element: u32, seed: f32, strength: f32) -> vec4f {
    let far = length(q);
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
            return beam(color * (1.0 - 0.45 * smoothstep(0.05, 0.0, abs(q.x - q.y * q.y * 0.15))), inside * strength, 1.0);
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

@fragment
fn fs_light(in: Varying) -> @location(0) vec4f {
    let element = in.form & 15u;
    let kind = in.form >> 4u & 15u;
    let seed = f32(in.form >> 8u & 255u) / 256.0;
    let part = progress(in.form);
    let strength = in.color.a;
    let view = normalize(in.world - scene.eye.xyz);
    let p = in.local;
    if (in.material == SPRITE) {
        return sprite(p.xy * 2.0, kind, element, seed, strength);
    }
    let facing = abs(dot(normalize(in.normal), view));
    let edge = 1.0 - facing;
    switch (in.material) {
        case AURA: {
            let flow = noise(p * vec3f(6.0, 3.5, 6.0) - vec3f(0.0, part * 18.0, 0.0));
            let fine = noise(p * vec3f(13.0, 7.0, 13.0) - vec3f(0.0, part * 30.0, 0.0));
            let lick = smoothstep(0.42, 0.75, flow * 0.7 + fine * 0.3 + edge * 0.35);
            return beam(ramp(element, 0.30 + lick * 0.2 + fine * 0.2), (pow(edge, 1.5) * 0.9 + 0.05) * lick * strength, 0.55);
        }
        case RIBBON: { return ribbon(p, element, f32(kind), part, strength); }
        case PILLAR: {
            if (abs(in.side.y) > 0.5) {
                return vec4f(0.0);
            }
            let y = p.y + 0.5;
            let angle = atan2(p.z, p.x);
            // 놓인 대롱의 빛기둥은 끝없이 오른다.
            let rise = select(part * 13.0, scene.eye.w * 1.6, part == 0.0);
            let streak = noise(vec3f(cos(angle) * 7.0, y * 2.5 - rise, sin(angle) * 7.0));
            let body = pow(facing, 1.6) * (0.35 + 0.9 * smoothstep(0.45, 0.85, streak));
            return beam(ramp(element, 0.30 + streak * 0.35), body * pow(1.0 - y, 1.3) * smoothstep(0.0, 0.04, y) * strength, 0.45);
        }
        case RUNE: {
            let q = p.xz * 2.0;
            if (kind == 1u) {
                // 퍼져 나가는 고리.
                let far = length(q);
                let teeth = noise(vec3f(normalize(q) * 6.0, part * 6.0)) * 0.18;
                let ring = smoothstep(0.55 + teeth, 0.93, far) * smoothstep(1.0, 0.95, far);
                return beam(ramp(element, 0.3 + ring * 0.4), ring * strength, 0.55);
            }
            let ink = rune(q, element, part);
            return beam(ramp(element, 0.36 + min(ink, 1.0) * 0.36), ink * strength, 0.6);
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
        case HERO: { base = hero_color(in, base, normal) * 1.3; }
        case PLAIN: {
            if (in.layer == 0u) {
                base = painted(base, o, normal, view);
            } else {
                // 어두운 캐릭터가 배경에 묻히지 않게 조금 밝힌다.
                base *= 1.3;
            }
        }
        default: {}
    }
    let direct = max(dot(normal, scene.sun.xyz), 0.0);
    let sun = direct * sunlight(in.world, normal);
    // 그림자 속은 하늘빛을 받아 푸르다.
    let ambient = mix(vec3f(0.30, 0.28, 0.34), vec3f(0.44, 0.52, 0.64), normal.y * 0.5 + 0.5);
    let rim = pow(1.0 - max(dot(normal, -view), 0.0), 3.0) * 0.12;
    var color = base * (ambient + vec3f(0.84, 0.74, 0.56) * sun) + rim;
    var cover = in.color.a;
    if (in.material == HERO) {
        color = hero_light(in, color, normal, view);
    } else if (in.material == FLAME) {
        let beat = noise(vec3f(in.local.xy * 4.0, 0.0) - vec3f(0.0, scene.eye.w * 5.0, f32(in.form >> 8u & 255u)));
        let up = in.local.y + 0.5;
        color = ramp(in.form & 15u, 1.02 - up * 0.62 - abs(in.local.x) * 0.9 + (beat - 0.5) * 0.3);
        // 깊이를 남기지 않으므로 뒷면까지 그리면 앞면과 뒤섞여 찢어져 보인다.
        cover = (1.0 - smoothstep(0.62, 1.0, up + (beat - 0.5) * 0.2)) * smoothstep(0.0, 0.25, -dot(normal, view));
    } else if (in.material == GLOW) {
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
    return vec4f(mix(color, sky(vec3f(view.x, max(view.y, 0.0), view.z)), fog), cover);
}
