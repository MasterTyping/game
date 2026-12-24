//! 화면 위에 겹쳐 그리는 네모, 글자, 그림.
//!
//! 매 프레임 `Ui::new(화면 크기)`로 새로 만들어 그린 뒤 `quads`를 `Frame::ui`에 넘긴다.
//! 글자 모양은 프로그램에 하나뿐인 `ATLAS`에 쌓이고, 렌더러가 새로 생긴 것만 GPU에 올린다.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use ab_glyph::{Font, FontRef, ScaleFont};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, Vec4};
use sim::camera::Pose;

use crate::render::{Rect, view_proj};

/// 글자 텍스처의 한 변(픽셀).
pub const ATLAS_SIZE: u32 = 2048;
/// 글자를 미리 그려 두는 크기. 조금 큰 것을 줄여 써야 또렷하다.
const BASES: [f32; 5] = [16.0, 24.0, 32.0, 48.0, 64.0];
/// `wrapped`의 줄 간격. 글자 크기에 곱한다.
pub const LINE: f32 = 1.4;

// `Quad::kind` 값. 셰이더와 같아야 한다. PICTURE부터는 그림 번호를 더한 값이다.
const SOLID: u32 = 0;
const GLYPH: u32 = 1;
/// 렌더러가 그림 묶음의 맨 앞에 넣는다.
const SKIN: u32 = 2;
const PICTURE: u32 = 3;
/// `kind`에 더하면 표정이 바뀌는 얼굴이다. `Quad`의 다른 값을 `Ui::face`대로 쓴다.
const FACE: u32 = 1 << 16;
/// 셰이더가 그리는 양피지. `width`는 도트의 크기이고 `border`는 안쪽에 그은 줄의 색이다.
const PARCHMENT: u32 = 1 << 17;
/// 한쪽이 뾰족한 동그란 표. `width`가 가리키는 각이다.
const PIN: u32 = 1 << 18;

// `assets/skin.py`와 같아야 한다.
/// 틀 텍스처의 한 변과 한 칸(픽셀).
const SKIN_SIZE: f32 = 256.0;
const CELL: f32 = 32.0;
/// 틀에서 늘어나지 않는 귀퉁이.
const CORNER: f32 = 12.0;
/// 막대 틀이 있는 칸과 테두리 두께.
const GAUGE: f32 = 5.0;
const GAUGE_EDGE: f32 = 2.0;

// shortcut: 이 글꼴은 한글 11,172자 중 2,788자만 그려져 있고 나머지(펲, 갂 등)는 빈칸이다, 필요하면 글꼴을 바꾼다
static FONT: LazyLock<FontRef> = LazyLock::new(|| {
    FontRef::try_from_slice(include_bytes!("../assets/fonts/Hahmlet-Bold.ttf")).expect("글꼴을 읽을 수 없습니다")
});
static ATLAS: LazyLock<Mutex<Atlas>> = LazyLock::new(|| Mutex::new(Atlas::new()));

/// 색은 sRGB 값 그대로(0~1) 적는다. 길이는 픽셀이다.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Quad {
    pub at: Vec2,
    pub size: Vec2,
    /// 텍스처에서 왼쪽 위와 오른쪽 아래.
    pub uv: Vec4,
    pub color: Vec4,
    pub border: Vec4,
    pub radius: f32,
    pub width: f32,
    pub kind: u32,
    /// 얼굴이 바뀌기 전의 그림. 얼굴이 아니면 쓰지 않는다.
    pub from: u32,
}

/// 표정이 바뀌는 한순간.
#[derive(Clone, Copy, Debug)]
pub struct Change {
    /// 눈썹, 눈, 입이 새 표정으로 넘어간 정도(0~1).
    pub parts: [f32; 3],
    /// 눈을 감은 정도(0~1).
    pub blink: f32,
    /// 고개를 숙인 거리와 기울인 각(라디안). 거리는 그림 크기가 1이다.
    pub nod: f32,
    pub tilt: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// `skin.png`의 첫 줄에 있는 순서.
#[derive(Clone, Copy)]
pub enum Skin {
    /// 어두운 글자를 쓰는 양피지. `Scroll`과 함께 그림이 아니라 셰이더로 그린다.
    Paper,
    /// 밝은 글자를 얹는 그을린 양피지.
    Scroll,
    /// 가운데가 뚫려 있어 초상화 위에 얹는다.
    Slot,
    Plate,
    Chosen,
}

/// `skin.png`의 셋째 줄부터 있는 순서.
#[derive(Clone, Copy)]
pub enum Icon {
    Heart,
    Coin,
    Key,
    Star,
    Clock,
    Flag,
    Foe,
    Berry,
    Power,
    Vigor,
    Breath,
    Arrow,
    Home,
    Door,
    WandPlain,
    WandFan,
    WandEarth,
    WandHopper,
    WandStar,
    WandWind,
    WandFire,
    WandWater,
    Gear,
    Sound,
    Screen,
    Exit,
}

pub struct Ui {
    pub quads: Vec<Quad>,
    /// 화면 크기(픽셀).
    pub size: Vec2,
}

impl Ui {
    pub fn new(size: Vec2) -> Self {
        Self { quads: Vec::new(), size }
    }

    pub fn rect(&mut self, at: Vec2, size: Vec2, color: Vec4, radius: f32) {
        self.push(at, size, color, Vec4::ZERO, 0.0, radius, SOLID);
    }

    pub fn panel(&mut self, at: Vec2, size: Vec2, fill: Vec4, border: Vec4, width: f32, radius: f32) {
        self.push(at, size, fill, border, width, radius, SOLID);
    }

    /// `radius`를 크게 주면 동그랗게 잘린다.
    pub fn picture(&mut self, picture: usize, at: Vec2, size: Vec2, radius: f32, tint: Vec4) {
        // 픽셀에 맞추지 않으면 도트가 번진다.
        self.push(at.round(), size.round(), tint, Vec4::ZERO, 0.0, radius, PICTURE + picture as u32);
    }

    /// `from`에서 `to`로 표정이 바뀌는 네모난 얼굴. `eyes`는 그림에서 두 눈의 자리(0~1)와 눈꺼풀의 높이다.
    pub fn face(&mut self, [from, to]: [usize; 2], at: Vec2, size: Vec2, (eyes, lid): ([f32; 4], f32), change: Change) {
        let [brow, eye, mouth] = change.parts;
        self.quads.push(Quad {
            at: at.round(),
            size: size.round(),
            uv: Vec4::new(brow, eye, mouth, change.blink),
            color: Vec4::splat(lid),
            border: eyes.into(),
            radius: change.nod,
            width: change.tilt,
            kind: FACE + PICTURE + to as u32,
            from: PICTURE + from as u32,
        });
    }

    /// `angle`(라디안, 화면의 오른쪽이 0이고 아래로 돈다) 쪽이 뾰족한 동그란 표. `radius`는 동그라미의 반지름이다.
    pub fn pin(&mut self, middle: Vec2, radius: f32, angle: f32, fill: Vec4, border: Vec4) {
        let half = Vec2::splat(radius * 1.5);
        self.push(middle - half, half * 2.0, fill, border, angle, radius, PIN);
    }

    /// 귀퉁이는 그대로 두고 가운데만 늘린 틀. `scale`은 도트 하나의 화면 픽셀 수이고 정수로 반올림한다.
    pub fn frame(&mut self, skin: Skin, at: Vec2, size: Vec2, scale: f32, tint: Vec4) {
        let (paper, line) = match skin {
            Skin::Paper => (Vec4::ONE, Vec4::new(0.42, 0.22, 0.1, 0.55)),
            Skin::Scroll => (Vec4::new(0.36, 0.25, 0.2, 1.0), Vec4::new(1.0, 0.79, 0.16, 0.6)),
            _ => {
                let art = Vec2::new(skin as u32 as f32 * CELL, 0.0);
                return self.sliced(art, Vec2::splat(CELL), Vec2::splat(CORNER), at, size, scale, tint);
            }
        };
        self.push(at.round(), (at + size).round() - at.round(), paper * tint, line, whole(scale), 0.0, PARCHMENT);
    }

    /// `size`가 16의 배수일 때 가장 또렷하다.
    pub fn icon(&mut self, icon: Icon, at: Vec2, size: f32, tint: Vec4) {
        let n = icon as u32;
        let art = Vec2::new((n % 8) as f32, (2 + n / 8) as f32) * CELL;
        self.skin(art, art + CELL / 2.0, at.round(), Vec2::splat(size.round()), tint);
    }

    /// 무기 고리의 둥근 받침. `middle`은 한가운데다.
    pub fn medal(&mut self, middle: Vec2, size: f32, tint: Vec4) {
        let art = Vec2::new(0.0, 6.0) * CELL;
        self.skin(art, art + CELL, middle - size / 2.0, Vec2::splat(size), tint);
    }

    /// 고른 것을 감싸는 금빛 커서. 그림이 받침보다 반만큼 더 크다.
    pub fn cursor(&mut self, middle: Vec2, size: f32, tint: Vec4) {
        let art = Vec2::new(1.0, 6.0) * CELL;
        self.skin(art, art + CELL * 1.5, middle - size / 2.0, Vec2::splat(size), tint);
    }

    /// 제목을 얹는 리본. 높이는 `scale`의 32배다.
    pub fn ribbon(&mut self, at: Vec2, width: f32, scale: f32) {
        let size = Vec2::new(width, CELL * whole(scale));
        self.sliced(Vec2::new(0.0, CELL), Vec2::new(CELL * 3.0, CELL), Vec2::new(CELL, 0.0), at, size, scale, Vec4::ONE);
    }

    /// `part`(0~1)만큼 찬 막대. `size`는 테두리를 포함한다.
    pub fn gauge(&mut self, at: Vec2, size: Vec2, part: f32, color: Vec4, scale: f32) {
        let art = Vec2::new(GAUGE * CELL, 0.0);
        self.sliced(art, Vec2::splat(CELL), Vec2::splat(CORNER), at, size, scale, Vec4::ONE);
        let dot = whole(scale);
        let edge = GAUGE_EDGE * dot;
        let (at, inner) = (at.round() + edge, (at + size).round() - at.round() - edge * 2.0);
        if part > 0.0 && inner.min_element() > 0.0 {
            // 조금이라도 남았으면 도트 하나는 보인다.
            let width = (inner.x * part.min(1.0)).round().max(dot.min(inner.x));
            self.rect(at, Vec2::new(width, inner.y), color, 0.0);
            self.rect(at, Vec2::new(width, dot.min(inner.y)), Vec4::new(1.0, 1.0, 1.0, 0.45), 0.0);
        }
    }

    /// 틀 텍스처의 `art`에서 시작하는 `area`를 아홉 조각으로 나눠 그린다.
    #[allow(clippy::too_many_arguments)]
    fn sliced(&mut self, art: Vec2, area: Vec2, corner: Vec2, at: Vec2, size: Vec2, scale: f32, tint: Vec4) {
        let (start, end) = (at.round(), (at + size).round());
        let scale = whole(scale);
        let columns = spans(end.x - start.x, area.x, corner.x, scale);
        for [y, bottom, v, v_end] in spans(end.y - start.y, area.y, corner.y, scale) {
            for [x, right, u, u_end] in columns {
                let (from, to) = (art + Vec2::new(u, v), art + Vec2::new(u_end, v_end));
                self.skin(from, to, start + Vec2::new(x, y), Vec2::new(right - x, bottom - y), tint);
            }
        }
    }

    /// 틀 텍스처의 `from`부터 `to`까지를 그린다.
    fn skin(&mut self, from: Vec2, to: Vec2, at: Vec2, size: Vec2, color: Vec4) {
        if size.min_element() > 0.0 {
            let uv = Vec4::new(from.x, from.y, to.x, to.y) / SKIN_SIZE;
            self.quads.push(Quad { at, size, uv, color, border: Vec4::ZERO, radius: 0.0, width: 0.0, kind: SKIN, from: 0 });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push(&mut self, at: Vec2, size: Vec2, color: Vec4, border: Vec4, width: f32, radius: f32, kind: u32) {
        // 빈 체력 막대처럼 크기가 없는 것은 점으로도 남지 않게 한다.
        if size.min_element() > 0.0 {
            let uv = Vec4::new(0.0, 0.0, 1.0, 1.0);
            self.quads.push(Quad { at, size, uv, color, border, radius, width, kind, from: 0 });
        }
    }

    /// 한 줄을 쓰고 너비를 돌려준다. `at`은 줄의 위쪽이고 `align`에 따라 왼쪽 끝, 가운데, 오른쪽 끝이다.
    pub fn text(&mut self, text: &str, at: Vec2, size: f32, color: Vec4, align: Align) -> f32 {
        let width = self.width(text, size);
        let shift = match align {
            Align::Left => 0.0,
            Align::Center => width / 2.0,
            Align::Right => width,
        };
        self.line(text.chars(), at - Vec2::X * shift, size, color);
        width
    }

    /// `width`에 맞춰 줄을 바꿔 쓰고 줄 수를 돌려준다. 앞에서 `shown`글자까지만 보인다.
    pub fn wrapped(&mut self, text: &str, at: Vec2, width: f32, size: f32, color: Vec4, shown: usize) -> usize {
        let chars: Vec<char> = text.chars().collect();
        // 다 쓴 모습으로 줄을 나눠야 쓰는 도중에 단어가 다음 줄로 튀지 않는다.
        let lines = wrap(&chars, width / size);
        for (i, &(start, end)) in lines.iter().enumerate() {
            let visible = &chars[start..end.min(shown).max(start)];
            self.line(visible.iter().copied(), at + Vec2::Y * (i as f32 * LINE * size), size, color);
        }
        lines.len()
    }

    /// 지금까지 그린 것을 모두 `shown`만큼만 비치게 한다. 표정이 바뀌는 얼굴은 다룰 수 없다.
    pub fn fade(&mut self, shown: f32) {
        for quad in &mut self.quads {
            quad.color.w *= shown;
            quad.border.w *= shown;
        }
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        text.chars().map(advance).sum::<f32>() * size
    }

    fn line(&mut self, chars: impl Iterator<Item = char>, at: Vec2, size: f32, color: Vec4) {
        let mut atlas = ATLAS.lock().unwrap();
        let level = BASES.iter().position(|&base| base >= size).unwrap_or(BASES.len() - 1);
        let baseline = at.y + FONT.ascent_unscaled() / em() * size;
        let mut x = at.x;
        for c in chars {
            if let Some((cell, base)) = atlas.glyph(c, level) {
                let scale = size / base;
                let [left, top, width, height] = cell.rect.map(|v| v as f32);
                self.quads.push(Quad {
                    // 픽셀에 맞춰야 획이 번지지 않는다.
                    at: Vec2::new(x, baseline).round() + cell.offset * scale,
                    size: Vec2::new(width, height) * scale,
                    uv: Vec4::new(left, top, left + width, top + height) / ATLAS_SIZE as f32,
                    color,
                    border: Vec4::ZERO,
                    radius: 0.0,
                    width: 0.0,
                    kind: GLYPH,
                    from: 0,
                });
            }
            x += advance(c) * size;
        }
    }
}

/// 안내판에 쓰는 글자를 나눌 줄의 수.
pub const DOTS: f32 = 36.0;

/// 글자를 네모로 나눈다. 이어진 점을 [왼쪽, 위, 너비, 높이]로 묶고 전체 너비와 함께 돌려준다.
pub fn dotted(text: &str) -> (Vec<[f32; 4]>, f32) {
    let font = FONT.as_scaled(DOTS * 1.12);
    let mut runs: Vec<[f32; 4]> = vec![];
    let mut left = 0.0f32;
    for c in text.chars() {
        let glyph = font.scaled_glyph(c);
        let step = font.h_advance(glyph.id);
        if let Some(shape) = font.outline_glyph(glyph) {
            let bounds = shape.px_bounds();
            let (x, y) = (left.round() + bounds.min.x, bounds.min.y + font.ascent() - DOTS / 13.0);
            // 글꼴은 위에서 아래로, 줄마다 왼쪽부터 칠한다.
            shape.draw(|column, row, cover| {
                if cover < 0.45 {
                    return;
                }
                let (x, y) = (x + column as f32, y + row as f32);
                match runs.last_mut() {
                    Some([start, line, length, _]) if *line == y && *start + *length == x => *length += 1.0,
                    _ => runs.push([x, y, 1.0, 1.0]),
                }
            });
        }
        left += step;
    }
    // 바로 윗줄과 자리와 너비가 같으면 한 네모로 합친다. 세로획이 많은 한글은 크게 준다.
    let mut boxes: Vec<[f32; 4]> = vec![];
    for run in runs {
        match boxes.iter_mut().find(|b| b[0] == run[0] && b[2] == run[2] && b[1] + b[3] == run[1]) {
            Some(above) => above[3] += 1.0,
            None => boxes.push(run),
        }
    }
    (boxes, left)
}

/// 도트 크기가 고르도록 정수로 맞춘 배율. 글자는 그대로 줄어들므로 크게 올리면 그림이 글자를 덮는다.
pub fn whole(scale: f32) -> f32 {
    (scale + 0.25).floor().max(1.0)
}

/// 길이를 양 끝과 가운데로 나눈 [시작, 끝, 그림 시작, 그림 끝].
fn spans(length: f32, art: f32, corner: f32, scale: f32) -> [[f32; 4]; 3] {
    // 좁으면 줄이지 않고 안쪽을 잘라 내야 겹치지 않으면서 도트 크기가 같다.
    let first = (corner * scale).min((length / 2.0).floor());
    let last = (corner * scale).min(length - first);
    [
        [0.0, first, 0.0, first / scale],
        [first, length - last, corner, art - corner],
        [length - last, length, art - last / scale, art],
    ]
}

fn em() -> f32 {
    FONT.units_per_em().unwrap_or(1000.0)
}

/// 크기가 1일 때 글자가 차지하는 너비.
fn advance(c: char) -> f32 {
    FONT.h_advance_unscaled(FONT.glyph_id(c)) / em()
}

/// 줄마다 첫 글자와 끝 글자 다음의 자리. 띄어쓰기에서 나누고, 한 단어가 줄보다 길면 글자에서 나눈다.
fn wrap(chars: &[char], width: f32) -> Vec<(usize, usize)> {
    let mut lines = Vec::new();
    let (mut start, mut space, mut used) = (0, None, 0.0);
    for (i, &c) in chars.iter().enumerate() {
        if c == '\n' {
            lines.push((start, i));
            (start, space, used) = (i + 1, None, 0.0);
            continue;
        }
        used += advance(c);
        if c == ' ' {
            space = Some(i);
        } else if used > width && i > start {
            let (end, next) = space.filter(|&s| s > start).map_or((i, i), |s| (s, s + 1));
            lines.push((start, end));
            (start, space) = (next, None);
            used = chars[start..=i].iter().copied().map(advance).sum();
        }
    }
    lines.push((start, chars.len()));
    lines
}

/// 텍스처에 올라간 글자 하나.
#[derive(Clone, Copy)]
struct Cell {
    /// 왼쪽, 위, 너비, 높이.
    rect: [u32; 4],
    /// 글자를 쓰는 자리에서 그림의 왼쪽 위까지.
    offset: Vec2,
}

struct Atlas {
    pixels: Vec<u8>,
    /// 크기마다 지금 채우는 줄의 다음 자리.
    pens: [[u32; 2]; BASES.len()],
    /// 아직 쓰지 않은 첫 줄.
    free: u32,
    cells: HashMap<(char, usize), Option<Cell>>,
    /// 올린 순서대로 쌓은 자리. 렌더러가 어디까지 보냈는지 센다.
    added: Vec<[u32; 4]>,
}

impl Atlas {
    fn new() -> Self {
        Self {
            pixels: vec![0; (ATLAS_SIZE * ATLAS_SIZE) as usize],
            pens: [[ATLAS_SIZE, 0]; BASES.len()],
            free: 0,
            cells: HashMap::new(),
            added: Vec::new(),
        }
    }

    /// 글자 그림과 그 크기. 없으면 새로 그린다.
    // shortcut: 자리가 다 차면 비우지 않고 다른 크기를 늘려 쓴다, 흐린 글자가 보이면 오래된 것부터 지운다
    fn glyph(&mut self, c: char, level: usize) -> Option<(Cell, f32)> {
        std::iter::once(level).chain(0..BASES.len()).find_map(|level| {
            let cell = match self.cells.get(&(c, level)) {
                Some(&cell) => cell,
                None => {
                    let cell = self.raster(c, level);
                    self.cells.insert((c, level), cell);
                    cell
                }
            };
            Some((cell?, BASES[level]))
        })
    }

    /// 빈칸처럼 모양이 없거나 자리가 없으면 `None`.
    fn raster(&mut self, c: char, level: usize) -> Option<Cell> {
        // ab_glyph의 크기는 글자 너비가 아니라 줄 높이다.
        let line = BASES[level] * FONT.height_unscaled() / em();
        let outline = FONT.outline_glyph(FONT.glyph_id(c).with_scale(line))?;
        let bounds = outline.px_bounds();
        // 줄여 그릴 때 옆 글자가 섞이지 않게 1픽셀씩 띄운다.
        let row = line.ceil() as u32 + 2;
        let (width, height) = (bounds.width() as u32, (bounds.height() as u32).min(row - 1));
        let mut pen = self.pens[level];
        if pen[0] + width > ATLAS_SIZE {
            if self.free + row > ATLAS_SIZE {
                return None;
            }
            pen = [0, self.free];
            self.free += row;
        }
        let [left, top] = pen;
        self.pens[level] = [left + width + 1, top];
        outline.draw(|x, y, cover| {
            if x < width && y < height {
                self.pixels[((top + y) * ATLAS_SIZE + left + x) as usize] = (cover * 255.0).round() as u8;
            }
        });
        let rect = [left, top, width, height];
        self.added.push(rect);
        Some(Cell { rect, offset: Vec2::new(bounds.min.x, bounds.min.y) })
    }
}

/// `sent`번째부터 새로 생긴 글자의 자리와 첫 픽셀부터의 데이터를 넘기고, 지금까지의 개수를 돌려준다.
pub fn new_glyphs(sent: usize, mut send: impl FnMut([u32; 4], &[u8])) -> usize {
    let atlas = ATLAS.lock().unwrap();
    for &rect in &atlas.added[sent..] {
        send(rect, &atlas.pixels[(rect[1] * ATLAS_SIZE + rect[0]) as usize..]);
    }
    atlas.added.len()
}

/// 월드의 점이 분할 화면 하나에서 보이는 픽셀. 카메라 뒤에 있으면 `None`.
pub fn project(pose: Pose, (view_at, view_size): Rect, point: Vec3) -> Option<Vec2> {
    let clip = view_proj(pose, view_size) * point.extend(1.0);
    // 가까운 면보다 앞에 있거나 카메라 뒤에 있으면 z가 음수다.
    (clip.z >= 0.0).then(|| view_at + (Vec2::new(clip.x, -clip.y) / clip.w + 1.0) / 2.0 * view_size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str, width: f32) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        wrap(&chars, width).into_iter().map(|(start, end)| chars[start..end].iter().collect()).collect()
    }

    #[test]
    fn wraps_at_spaces_then_characters() {
        let word = advance('가');
        assert_eq!(lines("바람의 정원에 온 걸 환영해", word * 5.0), ["바람의", "정원에 온", "걸 환영해"]);
        assert_eq!(lines("아 가나다라마바사", word * 3.5), ["아", "가나다", "라마바", "사"]);
        assert_eq!(lines("하나\n\n둘", 100.0), ["하나", "", "둘"]);
        // 한 글자도 못 넣는 너비에서도 끝난다.
        assert_eq!(lines("가나", 0.0), ["가", "나"]);
    }

    #[test]
    fn typing_does_not_move_letters() {
        let text = "비눗방울을 불면 떠오르는 발판이 생겨. 둘이 함께 올라가 보자!";
        let draw = |shown| {
            let mut ui = Ui::new(Vec2::new(1280.0, 720.0));
            let count = ui.wrapped(text, Vec2::new(10.0, 20.0), 200.0, 24.0, Vec4::ONE, shown);
            (ui.quads, count)
        };
        let (full, count) = draw(usize::MAX);
        assert!(count > 2);
        for shown in 0..=text.chars().count() {
            let (quads, same) = draw(shown);
            assert_eq!(same, count);
            assert_eq!(quads, full[..quads.len()]);
        }
    }

    #[test]
    fn frame_covers_its_box_once() {
        for size in [Vec2::new(300.0, 90.4), Vec2::new(31.0, 200.0), Vec2::new(5.0, 7.0), Vec2::new(48.0, 48.0)] {
            for scale in [1.0, 2.0, 2.6] {
                let at = Vec2::new(10.3, 20.7);
                let mut ui = Ui::new(Vec2::new(1280.0, 720.0));
                ui.frame(Skin::Chosen, at, size, scale, Vec4::ONE);
                let (start, end) = (at.round(), (at + size).round());
                // 픽셀마다 정확히 한 조각이 덮으면 틈도 겹침도 없다.
                for y in start.y as i32 - 1..=end.y as i32 {
                    for x in start.x as i32 - 1..=end.x as i32 {
                        let p = Vec2::new(x as f32, y as f32) + 0.5;
                        let count = ui.quads.iter().filter(|q| p.cmpgt(q.at).all() && p.cmplt(q.at + q.size).all()).count();
                        let inside = p.cmpgt(start).all() && p.cmplt(end).all();
                        assert_eq!(count, usize::from(inside), "{size} {scale} {p}");
                    }
                }
                for q in &ui.quads {
                    let [left, top, right, bottom] = (q.uv * SKIN_SIZE).to_array();
                    assert!(left >= CELL * 4.0 && right <= CELL * 5.0 && top >= 0.0 && bottom <= CELL, "{}", q.uv);
                }
                // 귀퉁이의 도트는 크기에 상관없이 `scale`배다.
                let first = ui.quads[0];
                let art = (first.uv.z - first.uv.x) * SKIN_SIZE;
                assert!((first.size.x - art * whole(scale)).abs() < 0.01);
            }
        }
    }

    #[test]
    fn gauge_fills_in_proportion() {
        let fill = |part| {
            let mut ui = Ui::new(Vec2::new(1280.0, 720.0));
            ui.gauge(Vec2::ZERO, Vec2::new(208.0, 20.0), part, Vec4::ONE, 2.0);
            ui.quads.iter().find(|q| q.kind == SOLID).map_or(0.0, |q| q.size.x)
        };
        assert_eq!([0.0, 0.001, 0.25, 0.5, 1.0, 1.5].map(fill), [0.0, 2.0, 50.0, 100.0, 200.0, 200.0]);
    }

    #[test]
    fn projects_to_view() {
        let (eye, target) = (Vec3::new(3.0, 4.0, 10.0), Vec3::new(1.0, 2.0, 0.0));
        let (at, size) = (Vec2::new(643.0, 0.0), Vec2::new(637.0, 720.0));
        let center = project(Pose::new(eye, target), (at, size), target).unwrap();
        assert!((center - (at + size / 2.0)).length() < 0.01, "{center}");
        assert!(project(Pose::new(eye, target), (at, size), target + Vec3::Y).unwrap().y < center.y);
        assert_eq!(project(Pose::new(eye, target), (at, size), eye + (eye - target)), None);
    }

    #[test]
    fn atlas_survives_every_syllable() {
        let mut atlas = Atlas::new();
        let drawn = |c: &char| FONT.outline(FONT.glyph_id(*c)).is_some();
        let syllables: Vec<char> = ('가'..='힣').filter(drawn).take(2350).collect();
        assert_eq!(syllables.len(), 2350);
        for level in [0, 1] {
            for &c in &syllables {
                assert_eq!(atlas.glyph(c, level).unwrap().1, BASES[level], "{c}");
            }
        }
        // 자리가 모자라면 이미 있는 크기로 대신한다.
        let stretched = syllables.iter().filter(|&&c| atlas.glyph(c, 4).unwrap().1 < BASES[4]).count();
        assert!(stretched > 0);
        assert!(atlas.added.iter().all(|[x, y, w, h]| x + w <= ATLAS_SIZE && y + h <= ATLAS_SIZE));
    }
}
