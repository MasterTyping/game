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
// 틀과 아이콘. `skin.py`가 네 배로 키워 다듬은 것이다.
@group(0) @binding(4) var skin: texture_2d_array<f32>;

// `ui.rs`의 값과 같아야 한다. SKIN부터는 `pictures`의 층 번호를 더한 값이다.
const GLYPH: u32 = 1;
const SKIN: u32 = 2;
const FACE: u32 = 65536;
const PARCHMENT: u32 = 131072;
const PIN: u32 = 262144;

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
        // 양피지의 색은 sRGB에서 섞는다.
        out.border = select(out.border, quad.border, quad.kind == PARCHMENT);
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

// 가장자리가 찢기고 그을린 양피지. 다른 틀과 어울리게 한 칸은 `width` 픽셀이다.
fn parchment(in: Varying) -> vec4f {
    let p = (in.local + in.half_size) / in.width;
    let last = in.half_size * 2.0 / in.width;
    // 크기가 다르면 얼룩도 다르다. 자리를 쓰면 움직일 때 무늬가 끓는다.
    let q = p + last * 3.0;
    let rim = min(p, last - p);
    let side = select(vec2f(0.0), vec2f(57.0), p > last / 2.0);
    let torn = vec2f(blot(vec2f(q.y / 7.0, side.x)), blot(vec2f(q.x / 7.0, side.y + 21.0))) * 2.2 + vec2f(blot(vec2f(q.y / 2.6, side.x + 9.0)), blot(vec2f(q.x / 2.6, side.y + 33.0))) - 0.7;
    let inside = rim - max(torn, vec2f(0.0));
    // 귀퉁이는 닳아서 둥글다.
    let edge = min(min(inside.x, inside.y), (inside.x + inside.y - 2.0) * 0.7);
    let cover = saturate(edge * in.width + 0.5);
    if cover <= 0.0 {
        return vec4f(0.0);
    }
    // 섬유의 결
    let grain = blot(q * vec2f(1.1, 3.7)) * 0.6 + blot(q * vec2f(5.3, 1.7) + 70.0) * 0.4;
    // 비스듬히 읽어야 얼룩이 네모나게 끊기지 않는다.
    let slant = vec2f(q.x * 0.8 - q.y * 0.6, q.x * 0.6 + q.y * 0.8) + 4000.0;
    let stain = blot(slant / 23.0) * 0.55 + blot(slant.yx / 10.0 + 40.0) * 0.3 + blot(slant / 4.0) * 0.15;
    let shade = stain + (grain - 0.5) * 0.16;
    var color = mix(vec3f(0.86, 0.72, 0.47), vec3f(0.97, 0.89, 0.70), smoothstep(0.15, 0.7, shade));
    let burn = 1.0 - smoothstep(1.0, 9.0, edge + (stain - 0.5) * 7.0 + grain);
    color = mix(color, vec3f(0.70, 0.47, 0.24), burn * 0.75);
    let ruled = min(rim.x, rim.y);
    // 펜으로 그은 줄. 잉크가 군데군데 옅다.
    let line = saturate((0.45 - abs(ruled - 4.5)) * in.width + 0.5) * smoothstep(5.0, 6.5, max(rim.x, rim.y));
    color = mix(color, in.border.rgb, in.border.a * line * (0.55 + 0.45 * grain));
    color = mix(vec3f(0.25, 0.13, 0.07), color, smoothstep(0.2, 2.4, edge));
    let alpha = in.color.a * cover;
    return vec4f(to_linear(vec4f(color, 1.0)).rgb * in.color.rgb * alpha, alpha);
}

// 한쪽이 뾰족한 동그란 표. `width`(라디안) 쪽을 가리킨다.
fn pin(in: Varying) -> vec4f {
    let to = vec2f(cos(in.width), sin(in.width));
    let p = vec2f(dot(in.local, to), abs(dot(in.local, vec2f(-to.y, to.x))));
    let tip = 1.45;
    let r = in.radius;
    let lean = vec2f(1.0 / tip, sqrt(1.0 - 1.0 / (tip * tip)));
    let far = min(length(p) - r, max(dot(p - vec2f(r * tip, 0.0), lean), r / tip - p.x));
    let fill = mix(in.border, in.color, saturate(0.5 - far - r * 0.13));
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
        if in.kind == PARCHMENT {
            fill = parchment(in);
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
