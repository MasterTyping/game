// 장면을 바꾸는 동안 화면 전체에 한 번 덮어 그린다. 성문은 빛마다 따로 그린 그림을 깊이대로 파고들며 섞는다.
// 색은 선형이고 알파를 미리 곱해 돌려주므로, 알파 없이 더한 색은 열린 문틈으로 쏟아지는 빛이 된다.

struct Veil {
    // 화면의 크기, sRGB로 바꿔 적어야 하면 1, 시각(초)
    screen: vec4f,
    // 문을 보는 눈의 거리, 문짝이 안쪽으로 열린 각, 흔들린 만큼
    door: vec4f,
    // 문장이 켜진 정도, 빗장이 걸린 정도, 번개, 새 곳에서 쏟아지는 빛
    light: vec4f,
    // 문이 보이는 정도, 구름이 덮은 정도, 구름을 뚫고 나아간 거리, 가는 곳의 번호
    show: vec4f,
    // 문이 부딪친 뒤 흐른 초, 방 문을 지나느라 덮은 정도, 차분하면 1, 입자가 흩날리는 정도
    beat: vec4f,
    // 화면마다 왼쪽 위와 크기, 그 안에서 모여드는 곳
    rects: array<vec4f, 2>,
    focus: array<vec4f, 2>,
}

@group(0) @binding(0) var<uniform> veil: Veil;
// 문짝의 달빛과 횃불, 왼쪽 문틀의 둘, 오른쪽 문틀의 둘
@group(0) @binding(1) var art: texture_2d_array<f32>;
// 문짝, 왼쪽, 오른쪽의 깊이와 문장의 빛
@group(0) @binding(2) var form: texture_2d_array<f32>;
@group(0) @binding(3) var crests: texture_2d<f32>;
@group(0) @binding(4) var smooth_sampler: sampler;

const TAU = 6.2831853;
// 길이의 1은 `door.py`의 2.5m다. 그림의 위아래 절반과, 문틀 그림의 너비.
const HIGH = 1.24;
const WIDE = 2.5;
// 문짝의 앞면과, 깊이 그림이 담는 앞뒤의 절반
const LEAF = -0.30;
const REACH = 0.40;
// 문장의 반지름
const CREST = 0.170;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(vec2f(f32(i << 1u & 2u), f32(i & 2u)) * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
}

fn hash(p: vec2f) -> f32 {
    // 이웃한 칸에서 다르게 묶여 계산되면 이음매가 보이므로 정수로 섞는다.
    let q = vec2u(vec2i(floor(p * 10.0 + 0.5)));
    var h = q.x * 1597334677u ^ q.y * 3812015801u;
    h = (h ^ (h >> 15u)) * 2246822519u;
    h = (h ^ (h >> 13u)) * 3266489917u;
    return f32((h ^ (h >> 16u)) & 0xffffffu) / 16777216.0;
}

fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = p - i;
    let s = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), s.x), mix(hash(i + vec2f(0.0, 1.0)), hash(i + 1.0), s.x), s.y);
}

fn fbm(start: vec2f) -> f32 {
    var p = start;
    var sum = 0.0;
    var size = 0.5;
    for (var i = 0; i < 4; i++) {
        sum += noise(p) * size;
        p = vec2f(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6) + 17.3;
        size *= 0.5;
    }
    return sum / 0.94;
}

fn rainbow(x: f32) -> vec3f {
    return saturate(0.55 + 0.55 * cos(TAU * (x + vec3f(0.0, 0.67, 0.33))));
}

// 가는 곳의 밝은 빛, 짙은 바탕, 곁들이는 빛. 차례는 `Place`와 같다: 안뜰, 정원, 태엽 탑, 수정 온실, 심장, 층층 화단, 상점, 옥좌.
fn bright(place: i32) -> vec3f {
    var all = array(vec3f(0.52, 0.72, 1.0), vec3f(0.36, 0.95, 0.52), vec3f(1.0, 0.40, 0.10), vec3f(0.18, 0.72, 1.0), vec3f(0.66, 0.42, 1.0), vec3f(1.0, 0.50, 0.62), vec3f(1.0, 0.60, 0.20), vec3f(1.0, 0.78, 0.42));
    return all[place];
}

fn deep(place: i32) -> vec3f {
    var all = array(vec3f(0.018, 0.036, 0.085), vec3f(0.010, 0.058, 0.048), vec3f(0.060, 0.020, 0.010), vec3f(0.008, 0.046, 0.092), vec3f(0.036, 0.018, 0.088), vec3f(0.042, 0.040, 0.034), vec3f(0.062, 0.030, 0.012), vec3f(0.060, 0.034, 0.066));
    return all[place];
}

fn second(place: i32) -> vec3f {
    var all = array(vec3f(1.0, 0.80, 0.45), vec3f(0.75, 1.0, 0.62), vec3f(1.0, 0.74, 0.28), vec3f(0.62, 0.95, 1.0), vec3f(1.0, 0.55, 0.85), vec3f(0.60, 1.0, 0.60), vec3f(1.0, 0.84, 0.50), vec3f(0.80, 0.70, 1.0));
    return all[place];
}

// 문장의 자리마다 다른 색. `m`은 문장의 반지름이 1이다.
fn inlay(place: i32, m: vec2f) -> vec3f {
    if place == 4 {
        // 불, 물, 바람, 흙
        let side = select(select(vec3f(0.40, 1.0, 0.55), vec3f(1.0, 0.70, 0.25), m.x > 0.0), select(vec3f(0.20, 0.66, 1.0), vec3f(1.0, 0.36, 0.10), m.y > 0.0), abs(m.y) > abs(m.x));
        return mix(vec3f(0.85, 0.75, 1.0), side, smoothstep(0.16, 0.34, length(m)));
    }
    if place == 7 {
        return select(bright(7), rainbow((length(m - vec2f(0.0, -0.06)) - 0.45) * 1.7), m.y > -0.02 && length(m) > 0.42);
    }
    return mix(bright(place), second(place), smoothstep(-0.5, 0.8, m.y));
}

// ---- 흩날리는 것 ----

// 가운데에서 이쪽으로 쏟아지는 잎과 불티와 방울과 별. 알파를 미리 곱했다.
fn swarm(p: vec2f, place: i32, amount: f32) -> vec4f {
    var sum = vec4f(0.0);
    if amount <= 0.0 {
        return sum;
    }
    let time = veil.screen.w;
    let pixel = 2.0 / veil.screen.y;
    for (var i = 0; i < 7; i++) {
        let part = fract(f32(i) / 7.0 + time * 0.42);
        let run = floor(f32(i) / 7.0 + time * 0.42);
        // 다가올수록 커지고 빨라진다.
        let zoom = mix(7.5, 0.9, part * part);
        let turned = p + 0.10 * vec2f(sin(time * 1.3 + p.y * 3.0), cos(time * 1.1 + p.x * 2.6));
        let g = turned * zoom + vec2f(f32(i) * 7.7, run * 3.1 + f32(i) * 2.3);
        let id = floor(g) + vec2f(f32(i) * 31.0, run * 13.0);
        let pick = hash(id + 0.5);
        if pick > 0.42 {
            continue;
        }
        let spin = hash(id + 9.1) * TAU + time * (hash(id + 3.7) - 0.5) * 7.0;
        let q = fract(g) - 0.5 - (vec2f(hash(id + 1.3), hash(id + 5.9)) - 0.5) * 0.5;
        let size = 0.085 + 0.10 * hash(id + 7.7);
        let fade = smoothstep(0.0, 0.22, part) * smoothstep(1.0, 0.72, part) * amount;
        let edge = pixel * zoom * 1.2;
        let tint = mix(bright(place), second(place), hash(id + 2.2));
        let r = length(q);
        if place == 1 || place == 5 {
            // 잎과 꽃잎. 뒤집히며 날아 너비가 바뀐다.
            let l = vec2f(q.x * cos(spin) + q.y * sin(spin), q.y * cos(spin) - q.x * sin(spin));
            let flat = 0.30 + 0.55 * abs(sin(spin * 1.3 + pick * 9.0));
            let d = length(vec2f(l.x, l.y / flat) - vec2f(0.0, 0.0)) + abs(l.x) * 0.22 - size;
            let vein = smoothstep(0.0, edge * 2.0 + 0.004, abs(l.y)) * 0.35 + 0.65;
            let leaf = select(mix(vec3f(0.10, 0.34, 0.08), vec3f(0.55, 0.72, 0.20), hash(id + 4.4)), mix(vec3f(0.80, 0.26, 0.34), vec3f(1.0, 0.72, 0.70), hash(id + 4.4)), place == 5);
            let cover = smoothstep(edge, -edge, d) * fade;
            sum += (1.0 - sum.a) * vec4f(leaf * vein * (0.8 + 0.6 * flat), 1.0) * cover;
            sum += vec4f(tint * 0.05 * exp(-r * r * 90.0) * fade, 0.0);
        } else if place == 3 {
            // 테와 반짝임이 있는 방울
            let rim = smoothstep(edge + 0.012, 0.0, abs(r - size)) + smoothstep(size, size * 0.5, r) * 0.05;
            let spark = smoothstep(size * 0.32, 0.0, length(q - vec2f(-0.35, 0.40) * size));
            sum += vec4f((tint * rim * 0.75 + spark * vec3f(0.9, 1.0, 1.0)) * step(r, size + 0.05), 0.0) * fade;
        } else if place == 2 || place == 6 {
            // 꼬리를 끄는 불티
            let away = normalize(p + 0.0001);
            let l = vec2f(dot(q, away), dot(q, vec2f(-away.y, away.x)));
            let d = length(vec2f(max(l.x, 0.0) + max(-l.x, 0.0) * 0.30, l.y));
            let heat = 0.65 + 0.35 * sin(time * 13.0 + pick * 60.0);
            sum += vec4f((tint * exp(-d * d * 420.0 / (size * 6.0)) * 0.9 + vec3f(1.0, 0.85, 0.6) * exp(-d * d * 3200.0)) * heat * fade, 0.0);
        } else {
            // 네 갈래 별빛
            let twinkle = 0.55 + 0.45 * sin(time * (3.0 + pick * 6.0) + pick * 40.0);
            let l = abs(vec2f(q.x * cos(pick) + q.y * sin(pick), q.y * cos(pick) - q.x * sin(pick)));
            let ray = exp(-l.x * 90.0 - l.y * 14.0) + exp(-l.y * 90.0 - l.x * 14.0);
            let color = select(tint, rainbow(pick * 5.0 + 0.1), place == 7);
            sum += vec4f(color * (ray * 0.9 + exp(-r * r * 240.0) * 0.5) * twinkle * fade * smoothstep(0.5, 0.3, max(abs(q.x), abs(q.y))), 0.0);
        }
    }
    return sum;
}

// ---- 성문 ----

fn frame_form(p: vec2f) -> f32 {
    let right = p.x > 0.0;
    let uv = vec2f(select(p.x + WIDE, p.x, right) / WIDE, (HIGH - p.y) / (2.0 * HIGH));
    return textureSampleLevel(form, smooth_sampler, uv, select(1, 2, right), 0.0).r;
}

// 둘레 네 점이 모두 돌인지. 돌과 구멍이 섞인 값을 돌로 읽으면 무늬 둘레에 줄이 생긴다.
fn whole(p: vec2f) -> bool {
    let right = p.x > 0.0;
    let uv = vec2f(select(p.x + WIDE, p.x, right) / WIDE, (HIGH - p.y) / (2.0 * HIGH));
    return all(textureGather(0, form, smooth_sampler, uv, select(1, 2, right)) > vec4f(0.14));
}

fn leaf_form(p: vec2f) -> f32 {
    return textureSampleLevel(form, smooth_sampler, vec2f((p.x + 1.0) / 2.0, (HIGH - p.y) / (2.0 * HIGH)), 0, 0.0).r;
}

// 문틀의 돌 속인지. 문짝 바로 앞에 늘어진 갈래 무늬는 얇아서 뒤가 비어 있다.
fn in_stone(at: vec3f) -> bool {
    let h = frame_form(at.xy);
    let deep = (h * 2.0 - 1.0) * REACH - at.z;
    return h > 0.14 && deep >= 0.0 && (h > 0.23 || deep < 0.035) && (h > 0.45 || whole(at.xy));
}

struct Lit {
    moon: vec3f,
    torch: vec3f,
    crest: f32,
}

fn plate(uv: vec2f, first: i32, level: f32) -> Lit {
    return Lit(textureSampleLevel(art, smooth_sampler, uv, first, level).rgb, textureSampleLevel(art, smooth_sampler, uv, first + 1, level).rgb, textureSampleLevel(form, smooth_sampler, uv, first / 2, level).g);
}

fn torch_beat() -> f32 {
    let t = veil.screen.w;
    return 0.90 + 0.06 * sin(t * 9.0) * sin(t * 5.3 + 1.0) + 0.04 * sin(t * 15.0 + 2.0);
}

// 섞은 빛. `turned`는 문짝이 돌아서 달빛을 덜 받는 정도다.
fn blend(l: Lit, place: i32, turned: f32, leaf: bool) -> vec3f {
    let moon = l.moon * (vec3f(0.66, 0.90, 1.24) * mix(1.0, 0.45, turned) + vec3f(0.8, 1.1, 1.5) * veil.light.z);
    let warm = l.torch * torch_beat() * mix(0.62, 0.42, turned);
    // 문장의 빛은 색을 뺀 밝기라, 받는 면의 색을 달빛 그림에서 빌린다.
    let skin = mix(vec3f(1.0), l.moon / max(max(l.moon.r, max(l.moon.g, l.moon.b)), 0.02), 0.5);
    return moon + warm + bright(place) * skin * l.crest * veil.light.x * select(0.60, 1.10, leaf);
}

// 두 빗장. `x`와 `y`는 문짝 위의 자리이고, 밀려 나온 끝이 `tip`이다. 알파가 0이면 빗장이 없다.
fn bolts(p: vec2f) -> vec4f {
    var out = vec4f(0.0);
    let tip = mix(-0.055, 0.150, veil.light.y);
    for (var i = 0; i < 2; i++) {
        let y = p.y + 0.305 + f32(i) * 0.105;
        let way = select(1.0, -1.0, i == 1);
        let x = p.x * way;
        let r = 0.022;
        let end = max(max(x - tip, -0.24 - x), 0.0);
        let d = length(vec2f(end, y));
        // 양쪽 문짝에 박은 고리
        for (var k = -1; k <= 1; k++) {
            let c = select(select(-0.085, 0.105, k == 1), -0.19, k == -1);
            let q = abs(vec2f(x - c, y)) - vec2f(0.020, 0.036);
            let box = max(q.x, q.y);
            if box < 0.0 {
                let bevel = smoothstep(0.0, -0.010, box);
                let up = smoothstep(0.036, -0.036, -y);
                return vec4f(mix(vec3f(0.020, 0.018, 0.020), vec3f(0.11, 0.105, 0.115), bevel * (0.35 + 0.65 * up)), 1.0);
            }
        }
        if d < r {
            let up = y / r;
            let round = sqrt(max(1.0 - up * up, 0.0));
            let shine = pow(saturate(0.55 * up + 0.83 * round), 26.0);
            let grain = 0.8 + 0.4 * noise(vec2f(p.x * 60.0, p.y * 400.0));
            out = vec4f(vec3f(0.085, 0.080, 0.086) * (0.25 + round * 0.55 + up * 0.35) * grain + vec3f(0.45, 0.58, 0.75) * shine * 0.45 + vec3f(0.55, 0.26, 0.09) * pow(saturate(round * 0.8 - up * 0.5), 9.0) * 0.30, 1.0);
        } else if out.a == 0.0 {
            // 빗장이 드리우는 그늘
            out = max(out, vec4f(0.0, 0.0, 0.0, 0.55 * smoothstep(r + 0.022, r, length(vec2f(end, y + 0.012)))));
        }
    }
    return out;
}

// 문짝의 겉모습. `p`는 닫혔을 때의 자리다.
fn leaf_color(p: vec2f, level: f32, place: i32, turned: f32) -> vec3f {
    var color = blend(plate(vec2f((p.x + 1.0) / 2.0, (HIGH - p.y) / (2.0 * HIGH)), 0, level), place, turned, true);
    let bolt = bolts(p);
    color = mix(color, bolt.rgb * mix(1.0, 0.5, turned), bolt.a);
    let glow = veil.light.x;
    let m = p / CREST;
    let r = length(m);
    if r < 1.5 {
        // 타일의 가장자리를 넘어 옆의 문장을 읽지 않게 한다.
        let q = clamp(m * vec2f(0.5, -0.5) + 0.5, vec2f(0.012), vec2f(0.988));
        let tile = vec2f(f32(place % 4), f32(place / 4));
        let far = (textureSampleLevel(crests, smooth_sampler, (tile + q) / vec2f(4.0, 2.0), 0.0).r * 255.0 - 128.0) / 127.0 / 8.0;
        let edge = 1.2 * exp2(max(level, 0.0)) * 0.0022 / CREST;
        let inside = smoothstep(-edge, edge, far) * step(r, 1.0);
        let tint = inlay(place, m);
        // 꺼져 있으면 쇠판에 파인 홈이다.
        let plate = 1.0 - smoothstep(0.97, 1.03, r);
        color = mix(color, color * mix(1.0, 0.13, glow), plate);
        color = mix(color, color * 0.30 + vec3f(0.004), inside * (1.0 - glow));
        color *= 1.0 - 0.45 * plate * smoothstep(0.035, 0.0, abs(far)) * (1.0 - glow * 0.7);
        let pulse = 0.94 + 0.06 * sin(veil.screen.w * 2.2);
        let core = mix(tint, vec3f(1.0), 0.30 * smoothstep(0.02, 0.09, far));
        color += core * inside * glow * 1.25 * pulse;
        color += tint * plate * glow * 0.20 * exp(-max(-far, 0.0) * 30.0) * (1.0 - inside);
        // 구리 테를 도는 빛
        let rim = smoothstep(0.10, 0.0, abs(r - 1.20));
        let sweep = pow(0.5 + 0.5 * cos(atan2(m.y, m.x) - veil.screen.w * 1.7), 6.0);
        color += tint * rim * glow * (0.10 + 0.35 * sweep);
    }
    return color;
}

struct Hit {
    color: vec3f,
    // 0이면 아무것도 막지 않아 문 너머가 보인다.
    alpha: f32,
}

fn gate(p: vec2f, half_high: f32, place: i32) -> Hit {
    let eye = vec3f(veil.door.zw, veil.door.x);
    let ray = vec3f(p * half_high / 2.4142, -1.0);
    // 그림 한 점이 화면 한 점보다 얼마나 촘촘한지
    let pixel = 2.0 * half_high / 2.4142 / veil.screen.y;
    // 튀어나온 돌부터 문짝의 앞면까지 파고든다. 문을 지나간 다음에는 문틀이 뒤에 남는다.
    let front = min(eye.z - 0.02, 0.13);
    let back = LEAF - 0.06;
    if front > back {
        const STEPS = 16;
        var old = eye.z - front;
        let stride = (front - back) / f32(STEPS);
        for (var i = 0; i <= STEPS; i++) {
            let t = eye.z - front + stride * f32(i);
            let at = eye + ray * t;
            if abs(at.x) > WIDE || abs(at.y) > HIGH {
                // 가장자리 밖은 어둠이다. 다 닫힌 자리에서는 보이지 않는다.
                return Hit(vec3f(0.0), 1.0);
            }
            if in_stone(at) {
                var low = old;
                var high = t;
                for (var k = 0; k < 6; k++) {
                    let middle = (low + high) / 2.0;
                    let q = eye + ray * middle;
                    if in_stone(q) { high = middle; } else { low = middle; }
                }
                let q = eye + ray * high;
                let right = q.x > 0.0;
                let uv = vec2f(select(q.x + WIDE, q.x, right) / WIDE, (HIGH - q.y) / (2.0 * HIGH));
                let level = log2(max(614.0 * pixel * high, 0.5));
                var color = blend(plate(uv, select(2, 4, right), level), place, 0.0, false);
                // 깎아지른 안쪽 벽은 그림이 늘어나므로 어둡게 묻는다.
                let side = smoothstep(0.02, 0.10, abs((frame_form(q.xy) * 2.0 - 1.0) * REACH - q.z));
                color *= 1.0 - 0.75 * side;
                // 새 곳의 빛이 문설주의 안쪽부터 물들인다.
                let inner = smoothstep(0.08, -0.26, q.z) * veil.light.w;
                color += bright(place) * (0.05 + color * 1.5) * inner;
                // 문을 지나칠 때 코앞의 돌은 그늘이다.
                color *= smoothstep(0.05, 0.75, high);
                return Hit(color, 1.0);
            }
            old = t;
        }
    }
    // 문짝. 경첩은 바깥쪽 끝에 있고 안으로 열린다.
    let side = select(-1.0, 1.0, eye.x + ray.x * (eye.z - LEAF) > 0.0);
    let angle = veil.door.y;
    let along = vec3f(-side * cos(angle), 0.0, -sin(angle));
    let face = vec3f(-side * sin(angle), 0.0, cos(angle));
    let from_hinge = eye - vec3f(side, 0.0, LEAF);
    let start = vec3f(dot(from_hinge, along), eye.y, dot(from_hinge, face));
    let way = vec3f(dot(ray, along), ray.y, dot(ray, face));
    if way.z < -0.0001 && start.z > 0.0 {
        const THICK = 0.105;
        const STEPS = 9;
        let first = max((start.z - THICK) / -way.z, 0.0);
        let stride = (THICK + 0.022) / f32(STEPS) / -way.z;
        var old = first;
        for (var i = 0; i <= STEPS; i++) {
            let t = first + stride * f32(i);
            let q = start + way * t;
            let spot = vec2f(side * (1.0 - q.x), q.y);
            if q.x >= 0.0 && q.x <= 1.0 && abs(q.y) < HIGH {
                let h = leaf_form(spot);
                if h > 0.02 && q.z <= (h * 2.0 - 1.0) * REACH - LEAF {
                    var low = old;
                    var high = t;
                    for (var k = 0; k < 5; k++) {
                        let middle = (low + high) / 2.0;
                        let s = start + way * middle;
                        if s.z <= (leaf_form(vec2f(side * (1.0 - s.x), s.y)) * 2.0 - 1.0) * REACH - LEAF { high = middle; } else { low = middle; }
                    }
                    let s = start + way * high;
                    let at = vec2f(side * clamp(1.0 - s.x, 0.0, 1.0), s.y);
                    let turned = sin(angle);
                    let level = log2(max(768.0 * pixel * high, 0.5)) + 0.5 * log2(clamp(length(way) / -way.z, 1.0, 8.0));
                    var color = leaf_color(at, level, place, turned);
                    // 맞닿는 쪽부터 새 곳의 빛을 받는다.
                    let near = exp(-(1.0 - s.x) * mix(9.0, 1.6, turned));
                    color += bright(place) * (0.03 + color * 1.6) * near * veil.light.w * smoothstep(0.0, 0.12, angle);
                    return Hit(color, 1.0);
                }
            }
            old = t;
        }
    }
    return Hit(vec3f(0.0), 0.0);
}

fn pick(p: vec2f, half_high: f32, place: i32) -> vec4f {
    let hit = gate(p, half_high, place);
    return vec4f(min(hit.color, vec3f(1.5)), 1.0) * hit.alpha;
}

// 문이 부딪칠 때 이는 먼지와 튀는 불티. `p`는 닫힌 문 위의 자리다.
fn impact(p: vec2f) -> vec4f {
    let t = veil.beat.x;
    if t < 0.0 || t > 1.6 || veil.beat.z > 0.0 {
        return vec4f(0.0);
    }
    let spread = 0.10 + 0.55 * (1.0 - exp(-t * 3.2));
    let cloud = fbm(vec2f(p.x * 3.4 / (0.5 + spread), p.y * 2.6 - t * 0.35) + vec2f(0.0, t * 0.2));
    let seam = exp(-pow(abs(p.x) / spread, 2.0) * 2.2) + 0.9 * exp(-pow((p.y + 1.0) / (0.12 + spread * 0.7), 2.0));
    let dust = saturate(cloud * 1.5 - 0.42) * seam * smoothstep(0.0, 0.06, t) * exp(-t * 2.6) * 0.75;
    var out = vec4f(vec3f(0.34, 0.27, 0.21) * dust, dust);
    if t < 0.8 {
        for (var i = 0; i < 22; i++) {
            let id = vec2f(f32(i), 3.0);
            let turn = (hash(id) - 0.5) * 2.6 + select(0.0, 3.14159, i % 2 == 0);
            let speed = 0.5 + 1.5 * hash(id + 7.0);
            let from_y = (hash(id + 2.0) - 0.62) * 1.1;
            let v = vec2f(cos(turn), sin(turn)) * speed;
            let now = vec2f(0.0, from_y) + v * t * (1.0 - 0.35 * t) + vec2f(0.0, -1.5 * t * t);
            let dir = normalize(v + vec2f(0.0, -3.0 * t));
            let q = p - now;
            let l = vec2f(dot(q, dir), dot(q, vec2f(-dir.y, dir.x)));
            let d = length(vec2f(max(abs(l.x) - 0.016, 0.0), l.y));
            let heat = smoothstep(0.30 + 0.5 * hash(id + 5.0), 0.0, t);
            out += vec4f((vec3f(1.0, 0.86, 0.60) * exp(-d * d * 180000.0) + vec3f(1.0, 0.42, 0.10) * exp(-d * d * 9000.0) * 0.5) * heat, 0.0);
        }
    }
    return out;
}

// 열리는 문 너머에서 새어 나오는 빛줄기와 안개
fn beyond(p: vec2f, half_high: f32, place: i32) -> vec4f {
    let power = veil.light.w;
    if power <= 0.0 {
        return vec4f(0.0);
    }
    let time = veil.screen.w;
    let turn = atan2(p.y + 0.12, p.x);
    let r = length(p + vec2f(0.0, 0.12));
    let rays = 0.55 + 0.45 * smoothstep(0.30, 0.75, fbm(vec2f(turn * 5.0, time * 0.35)) * 0.6 + 0.4 * noise(vec2f(turn * 13.0, -time * 0.5)));
    let tint = bright(place);
    var light = tint * (0.55 * exp(-r * 1.1) * rays + 0.16) + vec3f(0.9, 0.95, 1.0) * 0.55 * exp(-r * r * 5.0);
    light *= power;
    let fog = fbm(vec2f(p.x * 1.5, p.y * 2.3 + time * 0.25) + fbm(p * 2.0 - time * 0.3)) * smoothstep(0.65, -1.0, p.y) * power;
    let mist = saturate(fog * 0.85);
    return vec4f(light + (tint * 0.35 + 0.18) * mist, mist);
}

// 시작 화면에서 뚫고 지나가는 구름. 여러 겹이 가운데에서 다가오며 커진다.
fn clouds(p: vec2f) -> vec4f {
    let cover = veil.show.y;
    if cover <= 0.0 {
        return vec4f(0.0);
    }
    var thick = 0.0;
    var lit = 0.0;
    var sum = 0.0;
    for (var i = 0; i < 4; i++) {
        let part = fract(f32(i) / 4.0 + veil.show.z);
        let run = floor(f32(i) / 4.0 + veil.show.z);
        let zoom = mix(4.2, 0.55, sqrt(part));
        let weight = sin(part * 3.14159);
        let q = p * zoom + vec2f(f32(i) * 13.1 + run * 5.7, f32(i) * 4.9 - run * 3.3);
        let puff = fbm(q + 0.6 * vec2f(noise(q * 1.7 + 4.0), noise(q * 1.7 + 9.0)));
        thick += puff * weight;
        // 위쪽 옆의 달빛을 받는 도톰한 면
        lit += saturate((puff - fbm(q + vec2f(0.22, 0.20))) * 2.6 + 0.42) * weight;
        sum += weight;
    }
    thick /= sum;
    lit /= sum;
    // 가장자리부터 밀려든다.
    let rim = smoothstep(0.1, 1.5, length(p)) * 0.35;
    let alpha = smoothstep(0.72, 0.42, 1.08 - cover * 1.05 - rim * (1.0 - cover) + (0.5 - thick) * 1.2);
    let color = mix(vec3f(0.030, 0.060, 0.115), vec3f(0.36, 0.50, 0.68), lit * lit * 1.1) * (0.75 + 0.5 * thick) + vec3f(0.30, 0.40, 0.55) * veil.light.z * thick;
    return vec4f(color * alpha, alpha);
}

// ---- 방 문 ----

// 층의 원소가 사방에서 말려들어 문을 덮고, 새 방의 사람에게서 걷힌다.
fn sweep(at: vec2f, place: i32) -> vec4f {
    let cover = veil.beat.y;
    if cover <= 0.0 {
        return vec4f(0.0);
    }
    let n = select(0, 1, veil.rects[1].z > 0.0 && all(at >= veil.rects[1].xy));
    let rect = veil.rects[n];
    let time = veil.screen.w;
    let high = min(rect.w, rect.z * 0.75);
    let q = (at - veil.focus[n].xy) * vec2f(1.0, -1.0) / high;
    let corner = max(veil.focus[n].xy - rect.xy, rect.xy + rect.zw - veil.focus[n].xy) / high;
    let r = length(q);
    // 소용돌이의 결. 나선을 따라 늘어진다.
    let turn = atan2(q.y, q.x) / TAU;
    let spin = turn + log(r + 0.08) * 0.42 - time * 0.22;
    let around = vec2f(cos(spin * TAU), sin(spin * TAU));
    let strand = fbm(around * 1.9 + vec2f(r * 1.6, time * 0.5));
    let fine = fbm(around * 6.5 + vec2f(-r * 2.4, time * 0.9));
    var alpha = cover;
    var line = 0.0;
    if veil.beat.z == 0.0 {
        let reach = mix(length(corner) + 0.55, -0.62, cover);
        let edge = r - reach + (strand - 0.5) * 0.85 + (fine - 0.5) * 0.26;
        alpha = smoothstep(-0.02, 0.16, edge);
        line = exp(-abs(edge - 0.06) * 11.0) * smoothstep(0.0, 0.12, cover);
    }
    // 옥좌의 층은 무지개가 감긴다.
    let tint = select(bright(place), rainbow(spin * 2.0 + r * 0.5), place == 7);
    var body = deep(place) * (0.75 + strand * 1.1) + tint * 0.17 * smoothstep(0.42, 0.80, strand * 0.65 + fine * 0.45);
    if place == 3 {
        // 물결에 어른거리는 빛
        let w = noise(q * 5.0 + time * 0.7) + noise(q * 5.0 * vec2f(-0.8, 1.1) - time * 0.6);
        body += second(3) * 0.16 * pow(saturate(1.0 - abs(w - 1.0) * 2.6), 5.0);
    } else if place == 2 {
        body += vec3f(0.9, 0.30, 0.06) * 0.35 * smoothstep(0.62, 0.86, fine * 0.6 + strand * 0.5);
    }
    let bits = swarm(q * 1.4, place, 1.0 - veil.beat.z);
    body = body * (1.0 - bits.a) + bits.rgb * 0.85;
    return vec4f(body * alpha + mix(tint, vec3f(1.0), 0.25) * line * (0.35 + 0.65 * fine), alpha);
}

fn over(top: vec4f, under: vec4f) -> vec4f {
    return top + under * (1.0 - saturate(top.a));
}

fn to_srgb(c: vec3f) -> vec3f {
    return select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308));
}

@fragment
fn fs(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let size = veil.screen.xy;
    let place = i32(veil.show.w);
    let p = (at.xy * 2.0 - size) * vec2f(1.0, -1.0) / size.y;
    var out = sweep(at.xy, place);
    let door = veil.show.x;
    if door > 0.0 {
        // 좁은 창에서는 문설주까지 보이게 조금 물러나고, 아주 넓은 창에서는 벽이 모자라지 않게 다가간다.
        let aspect = size.x / size.y;
        let half_high = min(clamp(1.35 / aspect, 1.0, 1.075), 2.44 / aspect);
        // 두 번 뽑아 색이 크게 다르면 돋을새김의 가장자리이므로 두 번 더 뽑아 계단을 지운다.
        let step = 2.0 / size.y;
        let a = pick(p + vec2f(-0.125, -0.375) * step, half_high, place);
        let b = pick(p + vec2f(0.125, 0.375) * step, half_high, place);
        var color = (a + b) / 2.0;
        let apart = abs(a - b);
        if max(max(apart.r, apart.g), max(apart.b, apart.a)) > 0.05 {
            color = (color + (pick(p + vec2f(0.375, -0.125) * step, half_high, place) + pick(p + vec2f(-0.375, 0.125) * step, half_high, place)) / 2.0) / 2.0;
        }
        let solid = color.a;
        if solid < 1.0 {
            color += beyond(p, half_high, place) * (1.0 - solid);
        }
        // 닫힌 문의 자리에서 본 좌표
        let near = p * half_high * (veil.door.x - LEAF) / 2.4142 + veil.door.zw;
        color = over(impact(near), color);
        // 문장의 빛무리와 문틈으로 새는 빛
        let r = length(near);
        let shut = smoothstep(0.35, 0.0, veil.door.y);
        color += vec4f(bright(place) * veil.light.x * shut * (0.10 * exp(-r * 3.4) + 0.16 * exp(-r * r * 26.0)), 0.0);
        let slit = exp(-abs(near.x) * mix(60.0, 7.0, saturate(veil.door.y * 3.0))) * smoothstep(0.86, 0.60, near.y);
        color += vec4f(mix(bright(place), vec3f(1.0), 0.45) * slit * veil.light.w * shut * 0.9, 0.0);
        color = over(swarm(p, place, veil.beat.w), color);
        // 네 귀퉁이를 조금 눌러 가운데로 눈을 모은다.
        let dim = 1.0 - 0.34 * smoothstep(0.75, 1.9, length(p * vec2f(0.85, 1.0))) * solid;
        color = vec4f(color.rgb * dim, color.a);
        out = over(color * door, out);
    }
    out = over(clouds(p), out);
    // 번개는 아직 덮이지 않은 성까지 한 번 부드럽게 비춘다.
    out += vec4f(vec3f(0.34, 0.42, 0.56) * veil.light.z * 0.5 * (1.0 - out.a), 0.0);
    let high = max(out.r, max(out.g, out.b));
    let soft = select(0.8 + 0.2 * (1.0 - exp((0.8 - high) / 0.2)), high, high < 0.8);
    var rgb = mix(min(out.rgb, vec3f(1.0)), out.rgb * soft / max(high, 0.001), 0.65);
    // 짙은 색의 띠가 지지 않게 흩뿌린다.
    rgb += (hash(at.xy + fract(veil.screen.w) * 61.0) - 0.5) / 400.0 * out.a;
    rgb = max(rgb, vec3f(0.0));
    if veil.screen.z > 0.0 {
        rgb = to_srgb(rgb);
    }
    return vec4f(rgb, saturate(out.a));
}
