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
const BAND: u32 = 4;
const GAUGE: u32 = 5;
const MEDAL: u32 = 6;
const CURSOR: u32 = 7;
const RULE: u32 = 8;
const KEY: u32 = 9;
const GLOOM: u32 = 10;
const HAZE: u32 = 11;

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
}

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
    let grow = select(1.0, 0.0, quad.kind == GLYPH);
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

// 귀퉁이를 `r`만큼 동그랗게 파낸 네모의 바깥까지 거리.
fn notched(p: vec2f, half: vec2f, r: f32) -> f32 {
    let q = abs(p) - half;
    return max(max(q.x, q.y), r - length(q));
}

// 양 끝이 뾰족한 막대.
fn pointed(p: vec2f, half: vec2f, slope: f32) -> f32 {
    let q = abs(p);
    return max(q.y - half.y, (q.x + q.y * slope - half.x) / sqrt(1.0 + slope * slope));
}

fn diamond(p: vec2f, r: f32) -> f32 {
    return (abs(p.x) + abs(p.y) - r) * 0.7071;
}

// 닳은 금. 빛이 비스듬히 지나간다.
fn gilt(p: vec2f, tint: vec3f) -> vec3f {
    let sheen = 0.5 + 0.5 * sin((p.x + p.y * 1.7) / 37.0 + 1.0);
    let worn = blot(p / 5.0 + 90.0) * 0.6 + blot(p / 1.7 + 30.0) * 0.4;
    return mix(tint * 0.42, min(tint * 1.25, vec3f(1.0)), saturate(sheen * 0.55 + worn * 0.6));
}

// 결이 남은 검은 돌.
fn stone(p: vec2f, half: vec2f) -> vec3f {
    // 크기가 다르면 무늬도 다르다. 화면의 자리를 쓰면 움직일 때 무늬가 끓는다.
    let q = p + half * 3.0 + 400.0;
    // 비스듬히 읽어야 얼룩이 네모나게 끊기지 않는다.
    let slant = vec2f(q.x * 0.8 - q.y * 0.6, q.x * 0.6 + q.y * 0.8) + 4000.0;
    let cloud = blot(slant / 41.0) * 0.5 + blot(slant.yx / 13.0 + 40.0) * 0.3 + blot(slant / 3.1) * 0.2;
    let lit = 1.0 - smoothstep(0.0, 1.5, length(vec2f(p.x / half.x * 0.8, p.y / half.y + 0.9)));
    return mix(vec3f(0.036, 0.032, 0.042), vec3f(0.128, 0.108, 0.112), saturate(cloud * 0.55 + lit * 0.42));
}

// 셰이더로 그리는 틀. `width`는 한 단위의 픽셀 수, `color`는 물들이는 색(막대는 차 있는 색), `border`는 금테의 색이다.
fn frame(in: Varying) -> vec4f {
    let unit = in.width;
    let p = in.local / unit;
    let half = in.half_size / unit;
    let gold = gilt(p + half, in.border.rgb);
    var color = vec3f(0.0);
    var cover = 0.0;
    switch in.from_kind {
        case SLAB {
            let far = notched(p, half, 9.0);
            let stud = diamond(abs(p) - half + 7.0, 3.6);
            cover = saturate(0.5 - far * unit) * 0.985;
            color = stone(p, half) * mix(1.0, 0.42, smoothstep(-22.0, 0.0, far));
            color = mix(color, vec3f(0.01), ruled(far, -2.6, 1.6, unit));
            color = mix(color, gold, ruled(far, -1.0, 1.7, unit));
            color = mix(color, gold, 0.5 * ruled(notched(p, half - 5.0, 9.0), 0.0, 0.7, unit));
            let gem = saturate(0.5 - stud * unit);
            color = mix(color, mix(vec3f(0.02), gold * 1.15, saturate(0.5 - (stud + 1.0) * unit)), gem);
            cover = max(cover, gem);
        }
        case SLOT {
            let q = abs(p) - half;
            let far = max(q.x, q.y);
            let stud = diamond(q + 3.6, 5.2);
            // 틀 안쪽으로 그늘이 진다.
            cover = max(saturate((far + 5.0) * unit + 0.5), 0.7 * smoothstep(-20.0, -5.0, far)) * saturate(0.5 - far * unit);
            let lean = select(select(0.55, 1.25, p.x < 0.0), select(0.6, 1.35, p.y < 0.0), q.y > q.x);
            color = gold * lean * ruled(far, -2.6, 2.9, unit);
            let gem = saturate(0.5 - stud * unit);
            color = mix(color, mix(vec3f(0.02), gold * 1.2, saturate(0.5 - (stud + 1.1) * unit)), gem);
            cover = max(cover, gem);
        }
        case ROW {
            let far = max(abs(p.x) - half.x, abs(p.y) - half.y);
            cover = saturate(0.5 - far * unit) * 0.5;
            color = vec3f(0.115, 0.098, 0.104);
            let line = ruled(p.y, half.y - 0.6, 0.9, unit) * (1.0 - smoothstep(0.35, 1.0, abs(p.x) / half.x));
            color = mix(color, gold, line);
            cover = max(cover, line * 0.7);
        }
        case CHOSEN {
            let far = pointed(p, half, 0.5);
            let along = p.x / half.x * 0.5 + 0.5;
            color = mix(vec3f(0.47, 0.06, 0.055), vec3f(0.17, 0.035, 0.045), smoothstep(0.0, 0.9, along));
            color *= 0.72 + 0.34 * blot(p / vec2f(23.0, 3.0) + 60.0) + 0.24 * (1.0 - abs(p.y) / half.y);
            color = mix(color, gold, ruled(far, -0.9, 1.5, unit));
            cover = saturate(0.5 - far * unit) * 0.97;
        }
        case BAND {
            let side = abs(p.x) / half.x;
            let shown = 1.0 - smoothstep(0.5, 1.0, side);
            let high = abs(p.y) - half.y;
            cover = saturate(0.5 - high * unit) * shown * 0.95;
            color = mix(vec3f(0.022, 0.018, 0.026), vec3f(0.085, 0.06, 0.066), blot(p / vec2f(60.0, 9.0) + 50.0));
            let line = max(ruled(high, -3.6, 1.2, unit), saturate(0.5 - diamond(vec2f(p.x, high + 3.6), 3.6) * unit)) * shown;
            color = mix(color, gold, line);
            cover = max(cover, line);
        }
        case GAUGE {
            // 차 있는 정도는 `parts.x`다.
            let slope = min(1.0, 7.0 / half.y);
            let far = pointed(p, half, slope);
            let edge = p.x + half.x - half.x * 2.0 * in.parts.x;
            let round = sqrt(saturate(1.0 - pow(abs(p.y / half.y), 2.0)));
            let flow = blot(vec2f(p.x / 9.0, p.y / 2.5) + 80.0);
            var full = in.color.rgb * (0.42 + 0.5 * round + 0.28 * flow) + 0.22 * (1.0 - smoothstep(0.0, 0.55, abs(p.y / half.y + 0.45)));
            full += in.color.rgb * 0.7 * smoothstep(-7.0, 0.0, edge);
            color = mix(vec3f(0.035, 0.03, 0.038) * (0.6 + 0.9 * (p.y / half.y * 0.5 + 0.5)), full, saturate(0.5 - edge * unit) * step(0.0001, in.parts.x));
            color = mix(color, vec3f(0.01), ruled(far, -2.0, 1.2, unit));
            color = mix(color, gold, ruled(far, -0.8, 1.4, unit));
            cover = saturate(0.5 - far * unit) * 0.97;
        }
        case MEDAL {
            let far = length(p) - half.x + 2.0;
            let stud = min(diamond(vec2f(abs(p.x) - half.x + 3.6, p.y), 3.6), diamond(vec2f(p.x, abs(p.y) - half.y + 3.6), 3.6));
            color = stone(p, half) * (0.75 + 0.8 * saturate(-far / half.x));
            color = mix(color, vec3f(0.01), ruled(far, -3.0, 2.0, unit));
            color = mix(color, gold, ruled(far, -1.1, 2.2, unit));
            color = mix(color, gold, 0.45 * ruled(far, -5.4, 0.8, unit));
            let gem = saturate(0.5 - stud * unit);
            color = mix(color, gold * 1.2 * saturate(0.6 - stud), gem);
            cover = max(saturate(0.5 - far * unit) * 0.96, gem);
        }
        case CURSOR {
            let r = length(p);
            let far = r - half.x * 0.8;
            let spike = min(diamond(vec2f(abs(p.x) - half.x * 0.86, p.y * 1.8), half.x * 0.14), diamond(vec2f(abs(p.y) - half.y * 0.86, p.x * 1.8), half.x * 0.14));
            color = gold * 1.25;
            cover = max(ruled(far, 0.0, 1.6, unit), saturate(0.5 - spike * unit));
            // 불씨처럼 둘레가 달아오른다.
            let ember = 0.5 * exp(-abs(far) / 3.5) * saturate((half.x - r) / 4.0);
            color = mix(vec3f(0.95, 0.36, 0.1), color, cover);
            cover = max(cover, ember);
        }
        case RULE {
            let side = abs(p.x) / half.x;
            cover = max(ruled(p.y, 0.0, 1.1, unit) * (1.0 - smoothstep(0.2, 1.0, side)), saturate(0.5 - diamond(p, min(half.y, 4.0)) * unit));
            color = gold * 1.1;
        }
        case KEY {
            let q = abs(p) - half + 4.0;
            let far = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - 4.0;
            color = mix(vec3f(0.2, 0.175, 0.17), vec3f(0.07, 0.06, 0.068), p.y / half.y * 0.5 + 0.5);
            color = mix(color, vec3f(0.02), smoothstep(half.y - 3.4, half.y - 2.4, p.y));
            color = mix(color, gold, ruled(far, -0.7, 1.2, unit));
            cover = saturate(0.5 - far * unit) * 0.96;
        }
        case HAZE {
            let rim = saturate((half - abs(p)) / min(half, vec2f(120.0, 34.0)));
            let soft = rim * rim * (3.0 - 2.0 * rim);
            color = vec3f(0.02, 0.015, 0.024);
            cover = 0.8 * soft.x * soft.y;
        }
        default {
            // 가장자리로 갈수록 짙은 어둠
            color = vec3f(0.018, 0.013, 0.02);
            cover = mix(0.8, 1.12, smoothstep(0.2, 1.3, length(p / half)));
        }
    }
    if in.from_kind != GAUGE {
        color *= in.color.rgb;
    }
    let alpha = saturate(cover) * in.color.a;
    return vec4f(to_linear(vec4f(saturate(color), 1.0)).rgb * alpha, alpha);
}

// 한쪽이 뾰족한 동그란 표. `width`(라디안) 쪽을 가리킨다.
fn pin(in: Varying) -> vec4f {
    let to = vec2f(cos(in.width), sin(in.width));
    let p = vec2f(dot(in.local, to), abs(dot(in.local, vec2f(-to.y, to.x))));
    let tip = 1.45;
    let r = in.radius;
    let lean = vec2f(1.0 / tip, sqrt(1.0 - 1.0 / (tip * tip)));
    let far = min(length(p) - r, max(dot(p - vec2f(r * tip, 0.0), lean), r / tip - p.x));
    // 검은 테, 금테, 사람의 색을 차례로 두른다.
    var fill = mix(in.border, in.color, saturate(0.5 - far - r * 0.24));
    fill = mix(vec4f(0.52, 0.31, 0.09, 1.0), fill, max(saturate(0.5 - far - r * 0.14), smoothstep(r * 1.02, r * 1.2, p.x)));
    fill = mix(vec4f(0.003, 0.002, 0.004, 1.0), fill, saturate(0.5 - far - 1.3));
    let alpha = fill.a * saturate(0.5 - far);
    return vec4f(fill.rgb * alpha, alpha);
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
        let edge = abs(in.local) - in.half_size;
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
