struct Scene {
    view_proj: mat4x4f,
    eye: vec4f,
}
@group(0) @binding(0) var<uniform> scene: Scene;

struct Instance {
    @location(0) m0: vec4f,
    @location(1) m1: vec4f,
    @location(2) m2: vec4f,
    @location(3) m3: vec4f,
    @location(4) color: vec4f,
    // 1이면 속도감을 위한 바닥 격자를 그린다.
    @location(5) grid: f32,
}

struct Varying {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec4f,
    @location(3) grid: f32,
}

// 정점 버퍼 없이 번호만으로 정육면체를 만든다.
@vertex
fn vs(@builtin(vertex_index) index: u32, in: Instance) -> Varying {
    var corners = array(
        vec2f(-0.5, -0.5), vec2f(0.5, -0.5), vec2f(0.5, 0.5),
        vec2f(-0.5, -0.5), vec2f(0.5, 0.5), vec2f(-0.5, 0.5),
    );
    let face = index / 6u;
    let axis = face / 2u;
    let side = f32(face % 2u) * 2.0 - 1.0;
    let corner = corners[index % 6u];
    var local = vec3f(0.0);
    local[axis] = side * 0.5;
    local[(axis + 1u) % 3u] = corner.x;
    local[(axis + 2u) % 3u] = corner.y;

    let model = mat4x4f(in.m0, in.m1, in.m2, in.m3);
    let world = model * vec4f(local, 1.0);
    var out: Varying;
    out.clip = scene.view_proj * world;
    out.world = world.xyz;
    out.normal = normalize(model[axis].xyz) * side;
    out.color = in.color;
    out.grid = in.grid;
    return out;
}

const SKY = vec3f(0.55, 0.72, 0.88);

@fragment
fn fs(in: Varying) -> @location(0) vec4f {
    let sun = max(dot(in.normal, normalize(vec3f(0.4, 1.0, 0.3))), 0.0);
    var color = in.color.rgb * (0.4 + 0.6 * sun);
    let cell = in.world.xz / 2.0;
    let line = abs(fract(cell - 0.5) - 0.5) / fwidth(cell);
    let ink = (1.0 - min(min(line.x, line.y), 1.0)) * in.grid * step(0.7, in.normal.y);
    color *= 1.0 - 0.3 * ink;
    let fog = smoothstep(60.0, 220.0, distance(in.world, scene.eye.xyz));
    return vec4f(mix(color, SKY, fog), in.color.a);
}
