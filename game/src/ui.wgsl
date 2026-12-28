// 화면 위에 겹쳐 그리는 네모, 글자, 그림.

struct Screen {
    size: vec2f,
    // 화면 형식이 sRGB로 바꿔 주지 않으면 1.
    encode: f32,
    pad: f32,
}

@group(0) @binding(0) var<uniform> screen: Screen;
@group(0) @binding(1) var glyphs: texture_2d<f32>;
@group(0) @binding(2) var pictures: texture_2d_array<f32>;
@group(0) @binding(3) var smooth_sampler: sampler;
// 아이콘. `skin.py`가 그린다.
@group(0) @binding(4) var skin: texture_2d_array<f32>;
// 사진: 나무, 가죽으로 쓰는 바위, 그 바위의 굴곡(빨강과 초록이 기울기).
@group(0) @binding(5) var photos: texture_2d_array<f32>;

// `ui.rs`의 값과 같아야 한다. SKIN부터는 `pictures`의 층 번호를 더한 값이다.
const GLYPH: u32 = 1;
const SKIN: u32 = 2;
const FACE: u32 = 65536;
const FRAME: u32 = 131072;
const PIN: u32 = 262144;

// `ui.rs`의 `Style`과 순서가 같아야 한다.
const SLAB: u32 = 0;
const SLOT: u32 = 1;
const ROW: u32 = 2;
const CHOSEN: u32 = 3;
const CELL: u32 = 4;
const GAUGE: u32 = 5;
const MEDAL: u32 = 6;
const CURSOR: u32 = 7;
const RULE: u32 = 8;
const KEY: u32 = 9;
const GLOOM: u32 = 10;
const HAZE: u32 = 11;
const LAND: u32 = 12;
const BAR: u32 = 13;
const SCROLL: u32 = 14;
const SEAM: u32 = 15;
const TAG: u32 = 16;
const BLOT: u32 = 17;

struct Quad {
    @location(0) at: vec2f,
    @location(1) size: vec2f,
    @location(2) uv: vec4f,
    @location(3) color: vec4f,
    @location(4) border: vec4f,
    @location(5) radius: f32,
    @location(6) width: f32,
    @location(7) kind: u32,
    @location(8) from_kind: u32,
}

struct Varying {
    @builtin(position) position: vec4f,
    // 네모 가운데에서 잰 픽셀 거리.
    @location(0) local: vec2f,
    @location(1) uv: vec2f,
    @location(2) @interpolate(flat) half_size: vec2f,
    @location(3) @interpolate(flat) color: vec4f,
    @location(4) @interpolate(flat) border: vec4f,
    @location(5) @interpolate(flat) radius: f32,
    @location(6) @interpolate(flat) width: f32,
    @location(7) @interpolate(flat) kind: u32,
    // 화면 1픽셀이 덮는 그림 픽셀 수.
    @location(8) @interpolate(flat) texel: vec2f,
    // 얼굴에만 쓴다. 눈썹, 눈, 입이 바뀐 정도와 눈을 감은 정도, 그리고 두 눈의 자리.
    @location(9) @interpolate(flat) parts: vec4f,
    @location(10) @interpolate(flat) eyes: vec4f,
    @location(11) @interpolate(flat) from_kind: u32,
    // 그늘을 드리우려고 네모의 바깥까지 넓혀 그린 픽셀.
    @location(12) @interpolate(flat) grow: f32,
}

// 바깥에 드리우는 그늘의 폭(단위).
const CAST: f32 = 16.0;

fn to_linear(c: vec4f) -> vec4f {
    let rgb = select(pow((c.rgb + 0.055) / 1.055, vec3f(2.4)), c.rgb / 12.92, c.rgb <= vec3f(0.04045));
    return vec4f(rgb, c.a);
}

fn to_srgb(c: vec3f) -> vec3f {
    return select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308));
}

@vertex
fn vs(@builtin(vertex_index) i: u32, quad: Quad) -> Varying {
    let corner = vec2f(f32(i & 1), f32(i >> 1));
    // 픽셀에 걸친 가장자리도 부드럽게 칠하도록 1픽셀 넓게 그린다. 글자는 옆 글자가 비칠 수 있어 넓히지 않는다.
    var grow = select(1.0, 0.0, quad.kind == GLYPH);
    if quad.kind == FRAME && (quad.from_kind == SLAB || quad.from_kind >= BAR && quad.from_kind <= TAG) {
        grow = CAST * quad.width;
    } else if quad.kind == PIN {
        grow = quad.radius * 0.4;
    }
    let inside = corner * (quad.size + 2.0 * grow) - grow;
    let ndc = (quad.at + inside) / screen.size * 2.0 - 1.0;
    var out: Varying;
    out.position = vec4f(ndc.x, -ndc.y, 0.0, 1.0);
    out.half_size = quad.size / 2.0;
    out.local = inside - out.half_size;
    out.uv = mix(quad.uv.xy, quad.uv.zw, inside / quad.size);
    out.color = to_linear(quad.color);
    out.border = to_linear(quad.border);
    out.radius = min(quad.radius, min(out.half_size.x, out.half_size.y));
    out.width = quad.width;
    out.kind = quad.kind;
    out.texel = (quad.uv.zw - quad.uv.xy) * vec2f(textureDimensions(pictures)) / quad.size;
    out.parts = quad.uv;
    out.eyes = quad.border;
    out.from_kind = quad.from_kind;
    out.grow = grow;
    if quad.kind >= FACE {
        // 틀의 색은 sRGB에서 섞는다.
        out.color = select(out.color, quad.color, quad.kind == FRAME);
        out.border = select(out.border, quad.border, quad.kind == FRAME);
        out.uv = inside / quad.size;
        out.texel = vec2f(textureDimensions(pictures)) / quad.size;
    }
    return out;
}

// 화면 1픽셀이 덮는 넓이만큼 그림 픽셀을 섞는다. 정수배로 키우면 한 픽셀만 걸려 도트가 그대로 나오고,
// 다른 배율에서는 경계에 걸친 픽셀만 섞여 도트 크기가 들쭉날쭉해 보이지 않는다.
fn picture(uv: vec2f, texel: vec2f, layer: u32) -> vec4f {
    let low = uv * vec2f(textureDimensions(pictures)) - texel / 2.0;
    let high = low + texel;
    let first = vec2i(floor(low));
    let last = vec2i(ceil(high));
    var sum = vec4f(0.0);
    for (var y = first.y; y < last.y; y++) {
        for (var x = first.x; x < last.x; x++) {
            let c = textureLoad(pictures, vec2i(x, y), layer, 0);
            let cover = min(high, vec2f(vec2i(x, y) + 1)) - max(low, vec2f(vec2i(x, y)));
            sum += vec4f(c.rgb * c.a, c.a) * cover.x * cover.y;
        }
    }
    return sum / (texel.x * texel.y);
}

// 눈을 `shut`만큼 감는다. 눈을 위아래로 눌러 가늘게 하고 빈 곳은 눈가의 살로 채운다.
fn blink(uv: vec2f, eye: vec2f, apart: f32, lid: f32, shut: f32) -> vec2f {
    // 윗눈꺼풀이 더 많이 움직이도록 눈의 조금 아래로 모은다.
    let away = uv - eye - vec2f(0.0, 0.05 * apart);
    let reach = apart * select(0.15, lid, away.y < 0.0);
    if abs(away.y) >= reach {
        return uv;
    }
    let open = 1.0 - shut * (1.0 - smoothstep(0.26, 0.42, abs(away.x) / apart));
    let y = sign(away.y) * reach * min(abs(away.y) / reach / open, 1.0);
    return vec2f(uv.x, uv.y - away.y + y);
}

fn face(in: Varying) -> vec4f {
    // 어깨는 두고 머리만 움직인다.
    let head = 1.0 - smoothstep(0.55, 0.95, in.uv.y);
    let arm = in.uv - vec2f(0.5, 0.85);
    var uv = in.uv - head * (vec2f(0.0, in.radius) + in.width * vec2f(-arm.y, arm.x));
    let apart = distance(in.eyes.xy, in.eyes.zw);
    let line = mix(in.eyes.y, in.eyes.w, (uv.x - in.eyes.x) / (in.eyes.z - in.eyes.x));
    let below = (uv.y - line) / apart;
    var turn = mix(in.parts.x, in.parts.y, smoothstep(-0.28, -0.14, below));
    turn = mix(turn, in.parts.z, smoothstep(0.2, 0.45, below));
    uv = blink(blink(uv, in.eyes.xy, apart, in.color.a, in.parts.w), in.eyes.zw, apart, in.color.a, in.parts.w);
    let rim = in.texel / 2.0 / vec2f(textureDimensions(pictures));
    uv = clamp(uv, rim, 1.0 - rim);
    return mix(picture(uv, in.texel, in.from_kind - SKIN), picture(uv, in.texel, in.kind - FACE - SKIN), turn);
}

fn hash(p: vec2f) -> f32 {
    // 이웃한 칸끼리 닮으면 얼룩이 마름모로 끊겨 보인다.
    var v = vec2u(bitcast<u32>(i32(p.x)), bitcast<u32>(i32(p.y))) * 1664525u + 1013904223u;
    v.x += v.y * 1664525u;
    v.y += v.x * 1664525u;
    v ^= v >> vec2u(16u);
    v.x += v.y * 1664525u;
    v.y += v.x * 1664525u;
    v ^= v >> vec2u(16u);
    return f32(v.x & 0xffffffu) / 16777215.0;
}

// 0~1의 얼룩.
fn blot(p: vec2f) -> f32 {
    let i = floor(p);
    let f = p - i;
    let s = f * f * (3.0 - 2.0 * f);
    let top = mix(hash(i), hash(i + vec2f(1.0, 0.0)), s.x);
    return mix(top, mix(hash(i + vec2f(0.0, 1.0)), hash(i + 1.0), s.x), s.y);
}

// `far`에서 `at`만큼 떨어진 굵기 `wide`의 선. 1단위는 `width`픽셀이고, 1픽셀보다 가늘어지지 않는다.
fn ruled(far: f32, at: f32, wide: f32, unit: f32) -> f32 {
    return saturate((wide / 2.0 - abs(far - at)) * unit + 0.5) * min(1.0, wide * unit + 0.35);
}

fn diamond(p: vec2f, r: f32) -> f32 {
    return (abs(p.x) + abs(p.y) - r) * 0.7071;
}

// 잉크, 바랜 물감, 양피지의 색.
const INK: vec3f = vec3f(0.135, 0.078, 0.042);
const DYE: vec3f = vec3f(0.42, 0.095, 0.055);

fn boxed(p: vec2f, half: vec2f) -> f32 {
    let q = abs(p) - half;
    return max(q.x, q.y);
}

// 펜으로 그어 굵기가 고르지 않은 선.
fn penned(far: f32, at: f32, wide: f32, p: vec2f, unit: f32) -> f32 {
    return ruled(far, at, wide * (0.65 + 0.7 * blot(p / 9.0 + 20.0)), unit) * (0.7 + 0.3 * blot(p / 2.3 + 70.0));
}

// 뜯겨 나간 종이의 바깥까지 거리. 가장 깊이 뜯긴 자리는 `deep`단위 안쪽이다.
fn torn(p: vec2f, half: vec2f, deep: f32) -> f32 {
    // 크기가 다르면 뜯긴 모양도 다르다. 화면의 자리를 쓰면 움직일 때 무늬가 끓는다.
    let q = p + half * 3.0 + 400.0;
    let rip = blot(q / 23.0) * 0.5 + blot(q / 7.0 + 31.0) * 0.32 + blot(q / 2.3 + 57.0) * 0.18;
    let r = deep * 1.6;
    let c = abs(p) - half + r;
    return length(max(c, vec2f(0.0))) + min(max(c.x, c.y), 0.0) - r + deep * rip;
}

// 왼쪽 위에서 드는 따뜻한 빛. 화면의 y는 아래로 간다.
const LIGHT: vec3f = vec3f(-0.44, -0.62, 0.65);

// `size`단위를 한 장으로 이어 붙인 사진. 갈래 안에서도 읽게 기울기를 셈해 넘긴다.
fn photo(p: vec2f, size: vec2f, layer: i32, unit: f32) -> vec3f {
    let step = 1.0 / (size * unit);
    return textureSampleGrad(photos, smooth_sampler, fract(p / size), layer, vec2f(step.x, 0.0), vec2f(0.0, step.y)).rgb;
}

// 울퉁불퉁한 면이 받는 빛. 고른 면이 1이다.
fn crumpled(p: vec2f, size: f32, unit: f32, deep: f32) -> f32 {
    let slope = photo(p, vec2f(size), 2, unit).rg * 2.0 - 1.0;
    return 1.0 + deep * dot(slope, vec2f(0.55, -0.84));
}

// 손때 묻은 놋쇠. 둘레의 어둠과 위의 불빛이 굽은 면에 비친다.
fn brass(normal: vec3f, p: vec2f, unit: f32) -> vec3f {
    let up = dot(reflect(vec3f(0.0, 0.0, -1.0), normal), vec3f(-0.42, -0.86, 0.28));
    var color = mix(vec3f(0.085, 0.050, 0.030), vec3f(0.60, 0.425, 0.205), smoothstep(-0.45, 0.60, up));
    color += vec3f(0.42, 0.37, 0.25) * smoothstep(0.55, 0.98, up) + vec3f(0.13, 0.075, 0.04) * smoothstep(0.45, 0.95, -up);
    // 긁힌 데는 밝고 녹이 앉은 데는 어둡고 푸르스름하다.
    let worn = photo(p + 131.0, vec2f(120.0), 1, unit).g;
    let scratch = blot(vec2f(p.x * 0.35 + p.y * 0.2, (p.y * 0.9 - p.x * 0.5) * 2.2) + 300.0);
    color *= 0.62 + 0.75 * worn + 0.24 * scratch;
    return mix(color, vec3f(0.135, 0.135, 0.095), 0.55 * smoothstep(0.56, 0.80, blot(p / 5.5 + 61.0)));
}

// 얼룩지고 결이 남은 양피지. `far`는 `torn`이고, 가장자리로 갈수록 `burn`단위에 걸쳐 그을린다.
fn parchment(p: vec2f, half: vec2f, far: f32, burn: f32, unit: f32) -> vec3f {
    let q = p + half * 3.0 + 400.0;
    // 비스듬히 읽어야 얼룩이 네모나게 끊기지 않는다.
    let slant = vec2f(q.x * 0.8 - q.y * 0.6, q.x * 0.6 + q.y * 0.8) + 4000.0;
    let cloud = blot(slant / 67.0) * 0.5 + blot(slant.yx / 23.0 + 40.0) * 0.32 + blot(slant / 7.0) * 0.18;
    var color = mix(vec3f(0.60, 0.485, 0.325), vec3f(0.775, 0.68, 0.50), smoothstep(0.18, 0.72, cloud));
    // 눌린 섬유는 두 갈래로 눕고, 몇 가닥은 짙다.
    let fibre = blot(vec2f(slant.x / 11.0, slant.y / 0.75)) * 0.5 + blot(vec2f(q.x / 0.8, q.y / 8.0) + 90.0) * 0.5;
    color *= 0.90 + 0.19 * fibre - 0.13 * smoothstep(0.80, 0.95, blot(vec2f(slant.y / 14.0 + 7.0, slant.x / 0.9)));
    // 구겨졌다 펴진 자리가 비스듬한 빛을 받는다.
    color *= clamp(crumpled(q, 330.0, unit, 0.34) * 0.6 + crumpled(q.yx + 57.0, 120.0, unit, 0.22) * 0.4, 0.72, 1.16);
    // 오래된 물 얼룩의 가장자리와, 점점이 핀 곰팡이
    let ring = blot(slant / 91.0 + 11.0) + 0.12 * blot(slant / 9.0) - 0.62;
    color *= 1.0 - 0.15 * smoothstep(-0.012, 0.012, ring) * (1.0 - smoothstep(0.012, 0.16, ring));
    color = mix(color, vec3f(0.40, 0.255, 0.13), 0.34 * smoothstep(0.66, 0.84, blot(slant / 2.9 + 210.0) * 0.6 + blot(q / 1.3 + 77.0) * 0.4) * smoothstep(0.45, 0.75, blot(q / 41.0 + 17.0)));
    // 손을 탄 가장자리는 고르지 않게 때가 배고, 군데군데만 그을렸다.
    let near = far + (blot(q / 15.0 + 13.0) - 0.5) * burn * 0.8;
    color = mix(color, color * vec3f(0.66, 0.53, 0.40), smoothstep(-burn, -burn * 0.15, near));
    let char = smoothstep(0.50, 0.78, blot(q / 38.0 + 5.0));
    return mix(color, mix(color * vec3f(0.56, 0.46, 0.38), vec3f(0.070, 0.042, 0.028), char), smoothstep(-burn * mix(0.16, 0.38, char), -0.4, near) * 0.9);
}

// 들뜬 가장자리. 빛을 보는 쪽은 밝은 테가 서고 반대쪽은 말려 어둡다.
fn curled(color: vec3f, far: f32, wide: f32) -> vec3f {
    let slope = vec2f(dpdx(far), dpdy(far));
    let lit = dot(slope / max(length(slope), 0.0001), LIGHT.xy);
    let lip = smoothstep(-wide, -0.6, far);
    return color * (1.0 - 0.40 * lip * max(-lit, 0.0)) + vec3f(0.30, 0.235, 0.15) * max(lit, 0.0) * smoothstep(-wide * 0.55, -0.9, far);
}

// 두 번째 테의 그늘. 물건이 떠 있는 만큼 아래로 비켜 번진다.
fn shadowed(far: f32, wide: f32) -> f32 {
    let near = 1.0 - smoothstep(-2.0, wide, far);
    return 0.62 * near * near;
}

// 셰이더로 그리는 틀. `width`는 한 단위의 픽셀 수, `color`는 물들이는 색(막대는 차 있는 색)이다.
fn frame(in: Varying) -> vec4f {
    let unit = in.width;
    let p = in.local / unit;
    let half = in.half_size / unit;
    let small = min(half.x, half.y);
    var color = vec3f(0.0);
    var cover = 0.0;
    switch in.from_kind {
        case SLAB {
            let deep = min(7.0, small * 0.22);
            let far = torn(p, half, deep);
            let paper = saturate(0.5 - far * unit);
            color = curled(parchment(p, half, far, min(17.0, small * 0.42), unit), far, 5.0) * paper;
            // 밑의 장면에 얹힌 그늘
            cover = max(paper, shadowed(boxed(p - vec2f(2.0, 5.0), half - deep), 13.0));
        }
        case SLOT {
            let far = boxed(p, half);
            // 그림을 붙인 종이의 테두리와, 안쪽으로 지는 그늘
            cover = max(saturate((far + 5.0) * unit + 0.5), 0.6 * smoothstep(-24.0, -5.0, far)) * saturate(0.5 - far * unit);
            color = parchment(p, half, -9.0, 9.0, unit) * saturate((far + 5.0) * unit + 0.5);
            color = mix(color, INK, max(penned(far, -4.9, 1.3, p, unit), penned(far, -0.7, 1.4, p, unit)));
        }
        case ROW {
            // 줄마다 밑에 그은 가는 잉크 선
            let line = penned(p.y, half.y - 0.6, 0.9, p, unit) * (1.0 - smoothstep(0.75, 1.0, abs(p.x) / half.x));
            color = INK;
            cover = line * 0.5;
        }
        case CHOSEN {
            // 마른 붓으로 한 번 그은 붉은 물감
            let bristle = blot(vec2f(p.x / 46.0, p.y / 1.7) + 60.0);
            let end = abs(p.x) - half.x + 2.0 + 16.0 * bristle * bristle;
            let side = abs(p.y) - half.y + 0.5 + 2.2 * blot(vec2f(p.x / 11.0, sign(p.y) * 9.0) + 33.0);
            cover = saturate(0.5 - max(end, side) * unit) * (0.9 + 0.1 * bristle);
            color = DYE * (0.68 + 0.42 * bristle + 0.22 * blot(p / 13.0 + 5.0));
        }
        case CELL {
            // 물건을 놓는 칸. 귀퉁이에서 선이 서로 지나친다.
            let q = abs(p) - half + 4.0;
            let far = max(q.x, q.y);
            let inside = saturate(0.5 - far * unit);
            let cross = max(penned(q.x, 0.0, 1.2, p, unit), penned(q.y, 0.0, 1.2, p.yx, unit)) * saturate(0.5 - (far - 3.6) * unit);
            let line = max(cross, 0.55 * ruled(far, -3.0, 0.6, unit) * inside);
            color = INK;
            cover = max(line, inside * (0.10 + 0.16 * smoothstep(-12.0, 0.0, far)));
        }
        case GAUGE {
            // 차 있는 정도는 `parts.x`다.
            let far = boxed(p, half) + 0.6 * blot(p / 6.0 + 44.0);
            let edge = p.x + half.x - half.x * 2.0 * in.parts.x + 1.6 * blot(vec2f(p.y / 2.0, 7.0));
            let wash = 0.74 + 0.36 * blot(p / vec2f(19.0, 5.0) + 80.0);
            let high = p.y / half.y;
            // 아래쪽 그늘은 펜으로 그은 빗금이다.
            let hatch = smoothstep(0.62, 0.8, abs(fract((p.x + p.y) / 4.2) * 2.0 - 1.0)) * smoothstep(-0.1, 0.8, high) * 0.4;
            var full = in.color.rgb * wash * (1.0 - hatch);
            full = mix(full, in.color.rgb * 0.45, smoothstep(-3.0, -0.4, edge));
            color = mix(vec3f(0.105, 0.072, 0.045) * (0.85 + 0.3 * wash), full, saturate(0.5 - edge * unit) * step(0.0001, in.parts.x));
            color = mix(color, INK * 0.5, ruled(far, -1.7, 1.2, unit));
            // 유리관처럼 위쪽에 빛이 맺히고, 쇠테가 두른다.
            color += vec3f(0.17, 0.13, 0.10) * smoothstep(0.34, 0.0, abs(high + 0.46)) * saturate(0.5 - edge * unit) * step(0.0001, in.parts.x);
            let side = normalize(vec3f(0.0, sign(p.y) * 0.75, 0.62));
            color = mix(color, brass(side, p, unit), ruled(far, -0.7, 1.7, unit));
            cover = saturate(0.5 - far * unit);
        }
        case MEDAL {
            let rough = 1.6 * blot(p / 5.0 + 25.0);
            let far = length(p) - half.x + rough;
            color = curled(parchment(p, half, far, min(9.0, half.x * 0.4), unit), far, 3.5);
            color = mix(color, INK, max(penned(length(p), half.x - 5.2, 1.3, p, unit), 0.7 * ruled(length(p), half.x - 7.6, 0.6, unit)));
            cover = saturate(0.5 - far * unit);
        }
        case CURSOR {
            // 붓으로 두른 붉은 고리
            let turn = atan2(p.y, p.x);
            let far = length(p) - half.x * 0.8;
            let press = 1.2 + 2.6 * blot(vec2f(turn * 1.4 + 9.0, 3.0));
            cover = saturate((press / 2.0 - abs(far + 0.8 * sin(turn * 2.0 + 0.7))) * unit + 0.5) * (0.82 + 0.18 * blot(p / 2.0 + 12.0));
            color = vec3f(0.62, 0.13, 0.07);
        }
        case RULE {
            let side = abs(p.x) / half.x;
            let bead = min(diamond(p, min(half.y, 3.4)), length(vec2f(abs(p.x) - 9.0, p.y)) - 1.1);
            cover = max(penned(p.y, 0.0, 1.3, p, unit) * (1.0 - smoothstep(0.45, 1.0, side)) * step(13.0, abs(p.x)), saturate(0.5 - bead * unit));
            color = vec3f(0.80, 0.69, 0.48);
        }
        case KEY {
            let q = abs(p) - half + 3.0;
            let far = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - 3.0;
            color = vec3f(0.84, 0.755, 0.57) * (0.94 + 0.1 * blot(p / 5.0 + 15.0));
            // 눌리는 두께
            color = mix(color, vec3f(0.44, 0.34, 0.21), smoothstep(half.y - 3.4, half.y - 2.8, p.y));
            color = mix(color, INK, ruled(far, -0.7, 1.3, unit));
            cover = saturate(0.5 - far * unit);
        }
        case HAZE {
            let rim = saturate((half - abs(p)) / min(half, vec2f(120.0, 34.0)));
            let soft = rim * rim * (3.0 - 2.0 * rim);
            color = vec3f(0.028, 0.019, 0.013);
            cover = 0.8 * soft.x * soft.y;
        }
        case LAND {
            // 지도의 땅. 물감은 가장자리에 고이고, 안에는 펜으로 그은 등고선이 있다.
            let q = p + half * 3.0 + 400.0;
            let far = boxed(p, half) + 1.3 * blot(q / 8.0);
            let pool = smoothstep(-7.0, -0.5, far);
            let high = blot(q / 27.0) * 0.7 + blot(q / 10.0 + 17.0) * 0.3;
            let step = abs(fract(high * 7.0) - 0.5) / max(fwidth(high * 7.0), 0.001);
            let line = max(penned(far, -0.8, 1.5, p, unit), 0.32 * saturate(1.0 - step));
            color = mix(vec3f(1.0) * (0.86 + 0.26 * blot(q / 17.0 + 5.0) - 0.22 * pool), INK, line);
            cover = saturate(0.5 - far * unit) * max(0.5 + 0.3 * pool, line);
        }
        case BAR {
            // 연출의 띠. 그을린 들보의 안쪽 모서리만 빛을 받고, 장면 위로 그늘이 진다. `parts.x`가 안쪽의 방향이다.
            let far = p.y * in.parts.x - half.y + 0.9 * blot(vec2f(p.x / 13.0, 3.0)) + 0.5 * blot(vec2f(p.x / 2.6, 8.0));
            let body = saturate(0.5 - far * unit);
            let grain = photo(vec2f(p.x + 40.0, far * 1.6 + 107.0), vec2f(1000.0, 500.0), 0, unit);
            color = grain * grain * vec3f(0.105, 0.080, 0.064) * mix(0.55, 1.0, smoothstep(-46.0, -3.0, far));
            let lip = smoothstep(-4.2, -1.4, far);
            color += grain * vec3f(0.20, 0.145, 0.095) * lip * select(0.55, 1.0, in.parts.x < 0.0) * (0.45 + 0.75 * blot(vec2f(p.x / 31.0, 1.0)));
            color *= body;
            cover = max(body, shadowed(far, CAST - 1.0));
        }
        case SCROLL {
            // 두 끝이 말린 종이. `parts.x`만큼 아래로 풀렸다.
            let r = 7.5;
            let top = -half.y + r;
            let end = mix(top + 2.2 * r, half.y - r, in.parts.x);
            let rough = 2.2 * blot(vec2f(p.y / 9.0, sign(p.x) * 4.0 + 20.0)) + 1.2 * blot(vec2f(p.y / 2.6, sign(p.x) * 6.0 + 44.0));
            let side = abs(p.x) - half.x + 8.0 + rough;
            let sheet = max(side, max(top - p.y, p.y - end));
            let paper = saturate(0.5 - sheet * unit);
            color = curled(parchment(p, half, side, 12.0, unit), side, 4.0);
            // 위의 말이는 종이에 그늘을 드리우고, 아래의 말이로 넘어가는 자리는 밝아졌다 어두워진다.
            color *= 1.0 - 0.52 * exp(-max(p.y - top - r, 0.0) / 6.0) - 0.30 * exp(-max(end - r - p.y, 0.0) / 3.0);
            color *= 1.0 + 0.10 * exp(-abs(end - r - 9.0 - p.y) / 6.0);
            color *= paper;
            cover = paper;
            for (var i = 0; i < 2; i++) {
                let y = select(top, end, i == 1);
                let t = (p.y - y) / r;
                let long = abs(p.x) - half.x + 3.0 + 1.6 * blot(vec2f(t * 2.0 + 9.0, sign(p.x) * 5.0 + f32(i) * 7.0 + 30.0));
                let roll = saturate(0.5 - max(abs(t) * r - r, long) * unit);
                let normal = vec3f(0.0, t, sqrt(max(1.0 - t * t, 0.0)));
                let lit = max(dot(normal, LIGHT), 0.0);
                // 겹겹이 말린 종이의 결과, 끝에서 보이는 어두운 속
                let wound = blot(vec2f(p.x / 90.0, t * 5.0 + f32(i) * 20.0) + 50.0) * 0.6 + blot(vec2f(p.x / 7.0, t * 3.0) + 80.0) * 0.4;
                var tube = vec3f(0.80, 0.68, 0.475) * (0.20 + 1.02 * lit) * (0.74 + 0.42 * wound);
                tube *= 1.0 - 0.62 * smoothstep(-7.0, -0.5, long);
                color = mix(color, tube, roll);
                cover = max(cover, roll);
            }
            let whole = max(abs(p.x - 2.0) - half.x + 6.0, max(top - r - p.y + 5.0, p.y - 5.0 - end - r));
            cover = max(cover, shadowed(whole, 14.0));
        }
        case SEAM {
            // 화면 사이의 묵은 들보. 긴 쪽이 결이다.
            let q = select(p, p.yx, half.y > half.x);
            let wide = min(half.x, half.y);
            let across = q.y / wide;
            let far = abs(q.y) - wide + 0.5 * blot(vec2f(q.x / 6.0, sign(q.y) * 3.0 + 12.0));
            let body = saturate(0.5 - far * unit);
            // 널 한 장의 속만 쓴다.
            let grain = photo(vec2f(q.x, across * 13.0 + 71.0 + 8.0), vec2f(310.0, 330.0), 0, unit);
            let lit = 0.62 - 0.62 * across * select(1.0, 0.8, half.y > half.x) - 0.35 * smoothstep(0.55, 1.0, abs(across));
            color = grain * grain * vec3f(0.44, 0.335, 0.25) * max(lit, 0.12) * (0.75 + 0.5 * blot(vec2f(q.x / 40.0, 5.0)));
            // 못 자국 대신 드문드문 감은 삼끈
            let turn = abs(fract(q.x / 170.0 + 0.5) - 0.5) * 170.0;
            let rope = saturate(8.5 - turn) * saturate(0.5 - (abs(q.y) - wide - 1.2) * unit);
            let strand = 0.5 + 0.5 * cos((q.x + across * 1.6) * 6.2832 / 3.4);
            color = mix(color * body, vec3f(0.46, 0.365, 0.235) * (0.25 + 0.80 * strand) * max(0.95 - 0.55 * across - 0.45 * across * across, 0.1), rope);
            cover = max(max(body, rope), shadowed(abs(q.y - 1.0) - wide, 9.0) * 0.9);
        }
        case TAG {
            // 꿰맨 가죽 조각
            let c = abs(p) - half + 4.0;
            let far = length(max(c, vec2f(0.0))) + min(max(c.x, c.y), 0.0) - 4.0 + 0.7 * blot(p / 5.0 + half.x + 70.0);
            let body = saturate(0.5 - far * unit);
            let hide = photo(p + half.x * 3.0, vec2f(230.0), 1, unit);
            color = hide * vec3f(0.50, 0.42, 0.37) * crumpled(p, 90.0, unit, 0.5) * (1.12 - 0.35 * (p.y / half.y));
            let seam = ruled(far, -3.0, 0.9, unit) * smoothstep(0.30, 0.38, abs(fract((p.x + p.y) / 4.4) - 0.5));
            color = mix(curled(color, far, 3.0), vec3f(0.60, 0.50, 0.34), seam * 0.75) * body;
            cover = max(body, shadowed(boxed(p - vec2f(1.0, 2.5), half - 2.0), 8.0));
        }
        case BLOT {
            // 종이에 스민 잉크 방울. 가장자리에 물감이 고이고 밖으로 번진다.
            let far = length(p) - half.x + half.x * 0.22 * blot(p / half.x * 1.7 + 33.0);
            let soak = max(half.x * 0.16, 0.7 / unit);
            color = vec3f(1.0) * (0.80 + 0.30 * blot(p / half.x + 12.0) - 0.42 * smoothstep(-soak * 1.6, -soak * 0.3, far));
            cover = 1.0 - smoothstep(-soak, soak * 0.35, far);
        }
        default {
            // 가장자리로 갈수록 짙은 어둠
            color = vec3f(0.024, 0.016, 0.011);
            cover = mix(0.8, 1.12, smoothstep(0.2, 1.3, length(p / half)));
        }
    }
    if in.from_kind != GAUGE {
        color *= in.color.rgb;
    }
    let alpha = saturate(cover) * in.color.a;
    return vec4f(to_linear(vec4f(saturate(color), 1.0)).rgb * alpha, alpha);
}

// 한쪽이 뾰족한 놋쇠 메달. `width`(라디안) 쪽을 가리킨다. 테 안에는 사람의 색을 칠보로 두르고, 속은 비우면(`color.a`가 0) 밑의 초상화가 보인다.
fn pin(in: Varying) -> vec4f {
    let to = vec2f(cos(in.width), sin(in.width));
    let r = in.radius;
    let far = pointed(in.local, to, r);
    let round = length(in.local);
    let out = in.local / max(round, 0.001);
    // 무늬는 어느 크기에서나 25단위의 메달에 새긴 것이다.
    let unit = r / 25.0;
    let p = in.local / unit;
    // 테는 둥근 쇠막대이고, 뾰족한 데는 가운데가 솟은 두 면이다.
    let bow = clamp((round / r - 0.935) / 0.075, -1.0, 1.0);
    var normal = normalize(vec3f(out * bow * 0.85, 0.62));
    let ridge = dot(in.local, vec2f(-to.y, to.x));
    let beak = smoothstep(r * 1.0, r * 1.04, round);
    normal = normalize(mix(normal, vec3f(vec2f(-to.y, to.x) * clamp(ridge / unit, -1.0, 1.0) * 0.55, 0.8), beak));
    var color = to_linear(vec4f(brass(normal, p, unit), 1.0)).rgb;
    color *= smoothstep(0.0, -1.6 * unit, far) * 0.75 + 0.25;
    // 칠보는 오목한 홈에 고여 위쪽이 어둡고 아래쪽에 빛이 맺힌다.
    let groove = saturate((0.875 * r - round) + 0.5);
    let sheen = dot(out, vec2f(0.42, 0.86));
    let enamel = in.border.rgb * (0.52 + 0.42 * sheen + 0.35 * blot(p / 3.0 + 90.0)) + vec3f(0.28) * smoothstep(0.86, 1.0, sheen);
    color = mix(color, enamel, groove);
    color *= 1.0 - 0.7 * saturate(1.0 - abs(round - 0.875 * r) / (0.8 * unit));
    // 속. 테가 드리운 그늘은 비어 있어도 남는다.
    let well = saturate((0.755 * r - round) + 0.5);
    let shade = smoothstep(0.42 * r, 0.76 * r, length(in.local + vec2f(0.05, 0.10) * r)) * 0.72;
    let floor = in.color.rgb * (0.72 + 0.5 * photo(p, vec2f(150.0), 1, unit).g + 0.10 * blot(p / 2.0));
    let inner = vec4f(floor * (1.0 - shade), 1.0) * in.color.a + vec4f(0.0, 0.0, 0.0, shade) * (1.0 - in.color.a);
    let body = saturate(0.5 - far);
    let whole = mix(vec4f(color, 1.0), inner, well) * body * max(in.border.a, in.color.a);
    // 메달이 장면에서 떠 있는 그늘
    let below = 1.0 - smoothstep(-0.25 * r, 0.34 * r, pointed(in.local - vec2f(0.05, 0.15) * r, to, r));
    return whole + vec4f(0.0, 0.0, 0.0, 0.62 * below * below * in.border.a) * (1.0 - body);
}

fn pointed(local: vec2f, to: vec2f, r: f32) -> f32 {
    let p = vec2f(dot(local, to), abs(dot(local, vec2f(-to.y, to.x))));
    let tip = 1.45;
    let lean = vec2f(1.0 / tip, sqrt(1.0 - 1.0 / (tip * tip)));
    return min(length(p) - r, max(dot(p - vec2f(r * tip, 0.0), lean), r / tip - p.x));
}

@fragment
fn fs(in: Varying) -> @location(0) vec4f {
    // 텍스처는 분기 밖에서 읽어야 한다.
    let glyph = textureSample(glyphs, smooth_sampler, in.uv).r;

    let raw = textureSample(skin, smooth_sampler, in.uv, 0);
    let art = vec4f(raw.rgb * raw.a, raw.a);

    var fill = vec4f(in.color.rgb * in.color.a, in.color.a);
    if in.kind >= FACE {
        if in.kind == FRAME {
            fill = frame(in);
        } else if in.kind == PIN {
            fill = pin(in);
        } else {
            fill = face(in);
        }
        let edge = abs(in.local) - in.half_size - in.grow + 1.0;
        fill *= saturate(0.5 - max(edge.x, edge.y));
        if screen.encode > 0.0 && fill.a > 0.0 {
            fill = vec4f(to_srgb(fill.rgb / fill.a) * fill.a, fill.a);
        }
        return fill;
    }
    if in.kind == GLYPH {
        // 금박을 입힌 글자는 아래로 갈수록 `border`의 색이 된다.
        if in.width > 0.0 {
            let low = smoothstep(-0.7, 0.8, in.local.y / in.half_size.y);
            fill = vec4f(mix(in.color.rgb, in.border.rgb, low) * in.color.a, in.color.a);
        }
        fill *= glyph;
    } else if in.kind >= SKIN {
        if in.kind == SKIN {
            fill *= art;
        } else {
            fill *= picture(in.uv, in.texel, in.kind - SKIN);
        }
    }
    if in.kind != GLYPH {
        let q = abs(in.local) - in.half_size + in.radius;
        let distance = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - in.radius;
        let border = vec4f(in.border.rgb * in.border.a, in.border.a);
        if in.width > 0.0 {
            fill = mix(border, fill, saturate(0.5 - distance - in.width));
        }
        fill *= saturate(0.5 - distance);
    }
    if screen.encode > 0.0 && fill.a > 0.0 {
        fill = vec4f(to_srgb(fill.rgb / fill.a) * fill.a, fill.a);
    }
    return fill;
}
