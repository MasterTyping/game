// 3D 장면을 화면에 옮기며 밝은 빛이 번지게 한다. 밝기 1을 넘는 것만 번지므로 배경의 색은 그대로다.
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var smooth_sampler: sampler;
@group(0) @binding(2) var glow: texture_2d<f32>;
// a는 구석의 그늘이고 1이면 그늘이 없다. rgb는 창에서 드는 빛줄기다.
@group(0) @binding(3) var shade: texture_2d<f32>;

struct Varying {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
}

// 화면을 덮는 삼각형 하나.
@vertex
fn vs(@builtin(vertex_index) i: u32) -> Varying {
    let uv = vec2f(f32(i << 1u & 2u), f32(i & 2u));
    return Varying(vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), uv);
}

fn tap(uv: vec2f, x: f32, y: f32) -> vec3f {
    return textureSampleLevel(source, smooth_sampler, uv + vec2f(x, y) / vec2f(textureDimensions(source)), 0.0).rgb;
}

const START = 1.15;

// 번질 빛만 남긴다. 아주 밝은 점 하나가 깜박이지 않게 밝을수록 가볍게 센다.
fn bright(c: vec3f) -> vec4f {
    let safe = clamp(c, vec3f(0.0), vec3f(12.0));
    let high = max(safe.r, max(safe.g, safe.b));
    let weight = 1.0 / (1.0 + high);
    return vec4f(safe * max(high - START, 0.0) / max(high, 0.001), 1.0) * weight;
}

@fragment
fn fs_first(in: Varying) -> @location(0) vec4f {
    let sum = bright(tap(in.uv, -1.0, -1.0)) + bright(tap(in.uv, 1.0, -1.0)) + bright(tap(in.uv, -1.0, 1.0)) + bright(tap(in.uv, 1.0, 1.0));
    return vec4f(sum.rgb / sum.w, 1.0);
}

@fragment
fn fs_down(in: Varying) -> @location(0) vec4f {
    let near = tap(in.uv, -1.0, -1.0) + tap(in.uv, 1.0, -1.0) + tap(in.uv, -1.0, 1.0) + tap(in.uv, 1.0, 1.0);
    return vec4f(near / 8.0 + tap(in.uv, 0.0, 0.0) / 2.0, 1.0);
}

// 작은 그림을 부드럽게 키워 한 단계 큰 그림에 더한다.
@fragment
fn fs_up(in: Varying) -> @location(0) vec4f {
    let corners = tap(in.uv, -1.0, -1.0) + tap(in.uv, 1.0, -1.0) + tap(in.uv, -1.0, 1.0) + tap(in.uv, 1.0, 1.0);
    let sides = tap(in.uv, -1.0, 0.0) + tap(in.uv, 1.0, 0.0) + tap(in.uv, 0.0, -1.0) + tap(in.uv, 0.0, 1.0);
    return vec4f((corners + sides * 2.0 + tap(in.uv, 0.0, 0.0) * 4.0) / 16.0, 1.0);
}

const KNEE = 0.85;

fn soft(x: f32) -> f32 {
    return select(KNEE + (1.0 - KNEE) * (1.0 - exp((KNEE - x) / (1.0 - KNEE))), x, x < KNEE);
}

@fragment
fn fs_last(in: Varying) -> @location(0) vec4f {
    let pixel = textureSampleLevel(source, smooth_sampler, in.uv, 0.0);
    let scene = pixel.rgb;
    // 점무늬가 네 칸마다 되풀이되므로 네 칸을 고르게 섞는다.
    let size = vec2f(textureDimensions(shade));
    let corner = round(in.uv * size);
    var air = vec4f(0.0);
    for (var i = 0u; i < 4u; i++) {
        air += textureSampleLevel(shade, smooth_sampler, (corner + vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0) / size, 0.0) / 4.0;
    }
    // 빛나는 것에는 그늘이 지지 않는다.
    var open = mix(air.a, 1.0, smoothstep(0.9, 1.2, max(scene.r, max(scene.g, scene.b))));
    // 앞머리가 드리우는 거친 그늘은 매끈한 살갗에 잿빛 얼룩으로 보인다. 살갗은 알파로 알린다.
    open = mix(open, 1.0, clamp(pixel.a - 1.0, 0.0, 1.0));
    let c = scene * mix(vec3f(0.30, 0.26, 0.40), vec3f(1.0), open) + air.rgb + textureSampleLevel(glow, smooth_sampler, in.uv, 0.0).rgb * 0.30;
    // 어깨 아래의 색은 그대로 두고, 그 위만 부드럽게 눌러 담는다. 밝아도 원소의 색이 남게 비율을 섞어 지킨다.
    let high = max(c.r, max(c.g, c.b));
    return vec4f(mix(vec3f(soft(c.r), soft(c.g), soft(c.b)), c * soft(high) / max(high, 0.001), 0.65), 1.0);
}
