struct Scene {
    view_proj: mat4x4f,
    eye: vec4f,
}
@group(0) @binding(0) var<uniform> scene: Scene;

struct Vertex {
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(8) color: vec3f,
}

struct Instance {
    @location(2) m0: vec4f,
    @location(3) m1: vec4f,
    @location(4) m2: vec4f,
    @location(5) m3: vec4f,
    @location(6) color: vec4f,
    // 0은 단색, 1은 풀이 덮인 바위, 2는 하늘, 3은 빛나는 물체.
    @location(7) material: u32,
}

struct Varying {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec4f,
    // 윗면에서 내려온 거리.
    @location(3) depth: f32,
    @location(4) @interpolate(flat) material: u32,
}

@vertex
fn vs(vertex: Vertex, in: Instance) -> Varying {
    let model = mat4x4f(in.m0, in.m1, in.m2, in.m3);
    let world = model * vec4f(vertex.position, 1.0);
    // 축마다 크기가 달라도 법선이 면에 수직이 되게 한다.
    let scale = vec3f(dot(in.m0, in.m0), dot(in.m1, in.m1), dot(in.m2, in.m2));
    var out: Varying;
    out.clip = scene.view_proj * world;
    out.world = world.xyz;
    out.normal = normalize((model * vec4f(vertex.normal / scale, 0.0)).xyz);
    out.color = vec4f(in.color.rgb * vertex.color, in.color.a);
    out.depth = (0.5 - vertex.position.y) * sqrt(scale.y);
    out.material = in.material;
    return out;
}

const HORIZON = vec3f(0.80, 0.88, 0.86);
const ZENITH = vec3f(0.10, 0.36, 0.68);
const SUN = vec3f(0.42, 0.80, 0.43);

fn sky(dir: vec3f) -> vec3f {
    let glow = pow(max(dot(dir, normalize(SUN)), 0.0), 24.0);
    // 구름 바다가 있는 아래쪽은 밝다.
    let height = smoothstep(-0.05, 0.6, dir.y);
    return mix(HORIZON, ZENITH, height) + vec3f(0.30, 0.22, 0.10) * glow;
}

fn terrain(in: Varying) -> vec3f {
    if (in.normal.y > 0.7) {
        // 달리는 속도와 거리를 읽을 수 있는 옅은 바둑판무늬.
        let cell = floor(in.world.xz / 2.0);
        let odd = abs((cell.x + cell.y) % 2.0);
        return in.color.rgb * (0.92 + 0.13 * odd);
    }
    let wave = sin(in.world.x * 2.1) + sin(in.world.z * 1.7 + 1.0);
    if (in.depth < 0.35 + 0.10 * wave) {
        return in.color.rgb * 0.72;
    }
    let layer = fract(in.world.y * 0.45 + 0.08 * wave);
    return mix(vec3f(0.42, 0.27, 0.18), vec3f(0.55, 0.37, 0.24), step(0.5, layer));
}

@fragment
fn fs(in: Varying) -> @location(0) vec4f {
    let view = normalize(in.world - scene.eye.xyz);
    if (in.material == 2u) {
        return vec4f(sky(view), 1.0);
    }
    let normal = normalize(in.normal);
    var base = in.color.rgb;
    if (in.material == 1u) {
        base = terrain(in);
    }
    let sun = max(dot(normal, normalize(SUN)), 0.0);
    let ambient = mix(vec3f(0.30, 0.28, 0.34), vec3f(0.46, 0.52, 0.60), normal.y * 0.5 + 0.5);
    let rim = pow(1.0 - max(dot(normal, -view), 0.0), 3.0) * 0.12;
    var color = base * (ambient + vec3f(0.78, 0.70, 0.56) * sun) + rim;
    if (in.material == 3u) {
        color = base * (0.85 + 0.3 * sun) + rim;
    }
    let far = distance(in.world, scene.eye.xyz);
    let fog = smoothstep(70.0, 320.0, far) * 0.9;
    return vec4f(mix(color, sky(vec3f(view.x, max(view.y, 0.0), view.z)), fog), in.color.a);
}
