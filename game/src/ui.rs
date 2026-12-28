//! 화면 위에 겹쳐 그리는 네모, 글자, 그림.
//!
//! 매 프레임 `Ui::new(화면 크기)`로 새로 만들어 그린 뒤 `quads`를 `Frame::ui`에 넘긴다.
//! 글자 모양은 프로그램에 하나뿐인 `ATLAS`에 쌓이고, 렌더러가 새로 생긴 것만 GPU에 올린다.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use ab_glyph::{Font, FontRef, ScaleFont, VariableFont};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, Vec4};
use sim::camera::Pose;

use crate::lang::tr;
use crate::render::{Rect, view_proj};

/// 글자 텍스처의 한 변(픽셀).
pub const ATLAS_SIZE: u32 = 4096;
/// 글자를 미리 그려 두는 크기. 조금 큰 것을 줄여 써야 또렷하다.
const BASES: [f32; 6] = [16.0, 24.0, 32.0, 48.0, 64.0, 96.0];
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
/// 셰이더가 그리는 틀. `from`이 `Style`, `width`가 한 단위의 픽셀 수다.
const FRAME: u32 = 1 << 17;
/// 한쪽이 뾰족한 동그란 표. `width`가 가리키는 각이다.
const PIN: u32 = 1 << 18;

/// `assets/skin.py`가 그린 아이콘이 놓인 칸의 수.
const ICONS: Vec2 = Vec2::splat(8.0);

// shortcut: 이 글꼴은 한글 11,172자 중 2,788자만 그려져 있고 나머지(펲, 갂 등)는 빈칸이다, 필요하면 글꼴을 바꾼다
static FONT: LazyLock<FontRef> = LazyLock::new(|| {
    FontRef::try_from_slice(include_bytes!("../assets/fonts/Hahmlet-Bold.ttf")).expect("글꼴을 읽을 수 없습니다")
});
/// 제목의 한글.
static BRUSH: LazyLock<FontRef> = LazyLock::new(|| {
    FontRef::try_from_slice(include_bytes!("../assets/fonts/YeonSung-Regular.ttf")).expect("글꼴을 읽을 수 없습니다")
});
/// 제목의 로마자와 숫자.
static GOTHIC: LazyLock<FontRef> = LazyLock::new(|| {
    let mut font = FontRef::try_from_slice(include_bytes!("../assets/fonts/GrenzeGotisch.ttf")).expect("글꼴을 읽을 수 없습니다");
    assert!(font.set_variation(b"wght", 600.0), "글꼴의 굵기를 바꿀 수 없습니다");
    font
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
    /// 얼굴이 바뀌기 전의 그림이거나 틀의 `Style`.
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

/// `ui.wgsl`의 상수와 순서가 같아야 한다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    /// 가장자리가 타고 찢긴 양피지. 잉크색 글자를 얹는다.
    Slab,
    /// 가운데가 뚫려 있어 초상화 위에 얹는다. 테두리는 여섯 단위다.
    Slot,
    /// 메뉴의 한 줄과, 고른 줄.
    Row,
    Chosen,
    /// 가방의 칸.
    Cell,
    Gauge,
    Medal,
    Cursor,
    /// 펜으로 그은 가는 줄. 뼈색이라 종이 위에서는 어둡게 물들여 쓴다.
    Rule,
    Key,
    /// 화면을 덮는 어둠.
    Gloom,
    /// 가장자리가 번지는 그늘. 밝은 배경에 바로 쓴 글자 밑에 깐다.
    Haze,
    /// 지도에 칠한 땅. 물감의 색으로 물들인다.
    Land,
    /// 연출의 띠. `Ui::bar`로 그린다.
    Bar,
    /// 두 끝이 말린 종이. `Ui::scroll`로 그린다.
    Scroll,
    /// 나뉜 화면 사이의 들보. 긴 쪽이 결이다.
    Seam,
    /// 꿰맨 가죽 조각. 밝은 글자를 얹는다.
    Tag,
    /// 지도에 찍은 잉크 방울.
    Blot,
}

/// `skin.png`에 있는 순서.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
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
    Home,
    Door,
    Earth,
    Wind,
    Fire,
    Water,
    SwordPlain,
    SwordFan,
    SwordEarth,
    SwordHopper,
    SwordStar,
    SwordWind,
    SwordFire,
    SwordWater,
    StaffPlain,
    StaffFan,
    StaffEarth,
    StaffHopper,
    StaffStar,
    StaffWind,
    StaffFire,
    StaffWater,
    Gear,
    Sound,
    Screen,
    Exit,
    Horn,
    Eye,
    Lens,
    Boots,
    Basket,
}

pub struct Ui {
    pub quads: Vec<Quad>,
    /// 화면 크기(픽셀).
    pub size: Vec2,
    /// 제목의 글꼴로 쓰는 중인지.
    title: bool,
}

impl Ui {
    pub fn new(size: Vec2) -> Self {
        Self { quads: Vec::new(), size, title: false }
    }

    /// `draw`가 쓰고 재는 글자를 모두 제목의 글꼴로 한다.
    pub fn titled<T>(&mut self, draw: impl FnOnce(&mut Self) -> T) -> T {
        let before = std::mem::replace(&mut self.title, true);
        let out = draw(self);
        self.title = before;
        out
    }

    pub fn rect(&mut self, at: Vec2, size: Vec2, color: Vec4, radius: f32) {
        self.push(at, size, color, Vec4::ZERO, 0.0, radius, SOLID);
    }

    pub fn panel(&mut self, at: Vec2, size: Vec2, fill: Vec4, border: Vec4, width: f32, radius: f32) {
        self.push(at, size, fill, border, width, radius, SOLID);
    }

    /// `radius`를 크게 주면 동그랗게 잘린다.
    pub fn picture(&mut self, picture: usize, at: Vec2, size: Vec2, radius: f32, tint: Vec4) {
        self.crop(picture, Vec4::new(0.0, 0.0, 1.0, 1.0), at, size, radius, tint);
    }

    /// 그림의 `part`(왼쪽, 위, 오른쪽, 아래. 0~1)만 그린다.
    pub fn crop(&mut self, picture: usize, part: Vec4, at: Vec2, size: Vec2, radius: f32, tint: Vec4) {
        // 픽셀에 맞추지 않으면 도트가 번진다.
        self.quads.push(Quad { at: at.round(), size: size.round(), uv: part, color: tint, border: Vec4::ZERO, radius, width: 0.0, kind: PICTURE + picture as u32, from: 0 });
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

    /// `angle`(라디안, 화면의 오른쪽이 0이고 아래로 돈다) 쪽이 뾰족한 놋쇠 메달. `radius`는 동그라미의 반지름이고 `border`는 테에 두르는 색이다.
    /// `fill`이 비치지 않으면(알파 0) 속이 뚫려, 먼저 그린 그림 위에 얹는다.
    pub fn pin(&mut self, middle: Vec2, radius: f32, angle: f32, fill: Vec4, border: Vec4) {
        let half = Vec2::splat(radius * 1.5);
        self.push(middle - half, half * 2.0, fill, border, angle, radius, PIN);
    }

    /// 셰이더가 그리는 틀. `unit`은 화면 배율로, 선이 이만큼 굵어진다.
    pub fn frame(&mut self, style: Style, at: Vec2, size: Vec2, unit: f32, tint: Vec4) {
        self.styled(style, at.round(), (at + size).round() - at.round(), unit, tint, 0.0);
    }

    /// 화면의 위나 아래에서 `high`만큼 들어온 연출의 띠.
    pub fn bar(&mut self, top: bool, high: f32, unit: f32) {
        // 결이 화면에 붙어 있지 않고 띠와 함께 밀려 들어오게 안쪽 끝에 맞춘다.
        let at = Vec2::new(0.0, if top { 0.0 } else { self.size.y - high });
        self.styled(Style::Bar, at, Vec2::new(self.size.x, high), unit, Vec4::ONE, if top { 1.0 } else { -1.0 });
    }

    /// `open`(0~1)만큼 풀린 두루마리. `size`는 다 풀렸을 때의 크기다.
    pub fn scroll(&mut self, at: Vec2, size: Vec2, open: f32, unit: f32, tint: Vec4) {
        self.styled(Style::Scroll, at.round(), size.round(), unit, tint, open);
    }

    pub fn icon(&mut self, icon: Icon, at: Vec2, size: f32, tint: Vec4) {
        let from = Vec2::new((icon as u32 % 8) as f32, (icon as u32 / 8) as f32);
        let uv = Vec4::from((from, from + 1.0)) / Vec4::from((ICONS, ICONS));
        self.quads.push(Quad { at: at.round(), size: Vec2::splat(size.round()), uv, color: tint, border: Vec4::ZERO, radius: 0.0, width: 0.0, kind: SKIN, from: 0 });
    }

    /// 무기 고리의 둥근 받침. `middle`은 한가운데다.
    pub fn medal(&mut self, middle: Vec2, size: f32, unit: f32, tint: Vec4) {
        self.styled(Style::Medal, middle - size / 2.0, Vec2::splat(size), unit, tint, 0.0);
    }

    /// 고른 것을 감싸는 붉은 붓 자국.
    pub fn cursor(&mut self, middle: Vec2, size: f32, unit: f32, tint: Vec4) {
        self.styled(Style::Cursor, middle - size / 2.0, Vec2::splat(size), unit, tint, 0.0);
    }

    /// `part`(0~1)만큼 찬 막대. `size`는 테두리를 포함한다.
    pub fn gauge(&mut self, at: Vec2, size: Vec2, part: f32, color: Vec4, unit: f32) {
        // 조금이라도 남았으면 테두리 안쪽으로 보인다.
        let least = 5.0 * unit / size.x.max(1.0);
        let part = if part > 0.0 { part.clamp(least.min(1.0), 1.0) } else { 0.0 };
        self.styled(Style::Gauge, at.round(), (at + size).round() - at.round(), unit, color, part);
    }

    fn styled(&mut self, style: Style, at: Vec2, size: Vec2, unit: f32, color: Vec4, part: f32) {
        if size.min_element() > 0.0 {
            self.quads.push(Quad { at, size, uv: Vec4::new(part, 0.0, 0.0, 0.0), color, border: Vec4::ZERO, radius: 0.0, width: unit, kind: FRAME, from: style as u32 });
        }
    }

    /// 버튼 그림. `at`은 왼쪽 위이고 `size`는 글자의 크기다. 그린 너비를 돌려준다.
    pub fn key(&mut self, name: &str, at: Vec2, size: f32, shown: f32) -> f32 {
        let wide = self.key_width(name, size);
        self.frame(Style::Key, at - Vec2::Y * size * 0.22, Vec2::new(wide, size * 1.62), size / 18.0, Vec4::ONE.with_w(shown));
        self.text(name, at + Vec2::new(wide / 2.0, 0.0), size, Vec4::new(0.16, 0.09, 0.05, shown), Align::Center);
        wide
    }

    pub fn key_width(&self, name: &str, size: f32) -> f32 {
        (self.width(name, size) + size * 0.8).max(size * 1.62)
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
        let text = tr(text);
        let width = self.width(text, size);
        let shift = match align {
            Align::Left => 0.0,
            Align::Center => width / 2.0,
            Align::Right => width,
        };
        self.line(text.chars(), at - Vec2::X * shift, size, color);
        width
    }

    /// 위에서 아래로 색이 바뀌는 금박 글자.
    pub fn gilded(&mut self, text: &str, at: Vec2, size: f32, (high, low): (Vec4, Vec4), align: Align) -> f32 {
        let first = self.quads.len();
        let width = self.text(text, at, size, high, align);
        for quad in &mut self.quads[first..] {
            (quad.border, quad.width) = (low, 1.0);
        }
        width
    }

    /// 첫 글자만 크고 붉게 쓴 제목. 다른 글자와 같은 줄에 앉힌다.
    pub fn initial(&mut self, text: &str, at: Vec2, size: f32, (first, rest): (Vec4, Vec4), align: Align) -> f32 {
        const BIG: f32 = 1.22;
        let text = tr(text);
        let (head, tail) = text.split_at(text.chars().next().map_or(0, char::len_utf8));
        let used = self.width(head, size * BIG);
        let width = used + self.width(tail, size);
        let left = at - Vec2::X * width * match align { Align::Left => 0.0, Align::Center => 0.5, Align::Right => 1.0 };
        self.line(head.chars(), left - Vec2::Y * FONT.ascent_unscaled() / em() * size * (BIG - 1.0), size * BIG, first);
        self.line(tail.chars(), left + Vec2::X * used, size, rest);
        width
    }

    /// `width`에 맞춰 줄을 바꿔 쓰고 줄 수를 돌려준다. 앞에서 `shown`글자까지만 보인다.
    pub fn wrapped(&mut self, text: &str, at: Vec2, width: f32, size: f32, color: Vec4, shown: usize) -> usize {
        let chars: Vec<char> = tr(text).chars().collect();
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
        self.fade_from(0, shown);
    }

    /// `first`번째로 그린 것부터만 흐린다.
    pub fn fade_from(&mut self, first: usize, shown: f32) {
        for quad in &mut self.quads[first..] {
            quad.color.w *= shown;
            quad.border.w *= shown;
        }
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        tr(text).chars().map(|c| advance(c, self.title)).sum::<f32>() * size
    }

    fn line(&mut self, chars: impl Iterator<Item = char>, at: Vec2, size: f32, color: Vec4) {
        let mut atlas = ATLAS.lock().unwrap();
        let level = BASES.iter().position(|&base| base >= size).unwrap_or(BASES.len() - 1);
        let baseline = at.y + FONT.ascent_unscaled() / em() * size;
        let mut x = at.x;
        for c in chars {
            if let Some((cell, base)) = atlas.glyph(c, level, self.title) {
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
            x += advance(c, self.title) * size;
        }
    }
}

/// 값표에 쓰는 글자를 나눌 줄의 수.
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

fn em() -> f32 {
    FONT.units_per_em().unwrap_or(1000.0)
}

/// 빈칸이거나 글꼴에 모양이 있는 글자인지.
#[cfg(test)]
pub fn drawable(c: char) -> bool {
    c.is_whitespace() || FONT.glyph_id(c).0 != 0 && FONT.outline(FONT.glyph_id(c)).is_some()
}

/// 글자를 쓸 글꼴과, 본문의 글자와 키를 맞추려고 크기에 곱할 값. 제목의 글꼴에 없는 글자는 본문의 글꼴로 쓴다.
fn face(c: char, title: bool) -> (&'static FontRef<'static>, f32) {
    let has = |font: &FontRef| font.glyph_id(c).0 != 0 && (c == ' ' || font.outline(font.glyph_id(c)).is_some());
    match title {
        true if c.is_ascii() && has(&GOTHIC) => (&GOTHIC, 1.26),
        true if has(&BRUSH) => (&BRUSH, 1.38),
        _ => (&FONT, 1.0),
    }
}

/// 크기가 1일 때 글자가 차지하는 너비.
fn advance(c: char, title: bool) -> f32 {
    let (font, zoom) = face(c, title);
    font.h_advance_unscaled(font.glyph_id(c)) / font.units_per_em().unwrap_or(1000.0) * zoom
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
        used += advance(c, false);
        if c == ' ' {
            space = Some(i);
        } else if used > width && i > start {
            let (end, next) = space.filter(|&s| s > start).map_or((i, i), |s| (s, s + 1));
            lines.push((start, end));
            (start, space) = (next, None);
            used = chars[start..=i].iter().copied().map(|c| advance(c, false)).sum();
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
    /// 본문과 제목의 크기마다 지금 채우는 줄의 다음 자리.
    pens: [[[u32; 2]; BASES.len()]; 2],
    /// 아직 쓰지 않은 첫 줄.
    free: u32,
    cells: HashMap<(char, usize, bool), Option<Cell>>,
    /// 올린 순서대로 쌓은 자리. 렌더러가 어디까지 보냈는지 센다.
    added: Vec<[u32; 4]>,
}

impl Atlas {
    fn new() -> Self {
        Self {
            pixels: vec![0; (ATLAS_SIZE * ATLAS_SIZE) as usize],
            pens: [[[ATLAS_SIZE, 0]; BASES.len()]; 2],
            free: 0,
            cells: HashMap::new(),
            added: Vec::new(),
        }
    }

    /// 글자 그림과 그 크기. 없으면 새로 그린다.
    // shortcut: 자리가 다 차면 비우지 않고 다른 크기를 늘려 쓴다, 흐린 글자가 보이면 오래된 것부터 지운다
    fn glyph(&mut self, c: char, level: usize, title: bool) -> Option<(Cell, f32)> {
        std::iter::once(level).chain((0..BASES.len()).rev()).find_map(|level| {
            let cell = match self.cells.get(&(c, level, title)) {
                Some(&cell) => cell,
                None => {
                    let cell = self.raster(c, level, title);
                    self.cells.insert((c, level, title), cell);
                    cell
                }
            };
            Some((cell?, BASES[level]))
        })
    }

    /// 빈칸처럼 모양이 없거나 자리가 없으면 `None`.
    fn raster(&mut self, c: char, level: usize, title: bool) -> Option<Cell> {
        // ab_glyph의 크기는 글자 너비가 아니라 줄 높이다.
        let (font, zoom) = face(c, title);
        let line = BASES[level] * zoom * font.height_unscaled() / font.units_per_em().unwrap_or(1000.0);
        let outline = font.outline_glyph(font.glyph_id(c).with_scale(line))?;
        let bounds = outline.px_bounds();
        // 줄여 그릴 때 옆 글자가 섞이지 않게 1픽셀씩 띄운다.
        let tall = if title { 1.7 } else { FONT.height_unscaled() / em() };
        let row = (BASES[level] * tall).ceil() as u32 + 2;
        let (width, height) = (bounds.width() as u32, (bounds.height() as u32).min(row - 1));
        let mut pen = self.pens[usize::from(title)][level];
        if pen[0] + width > ATLAS_SIZE {
            if self.free + row > ATLAS_SIZE {
                return None;
            }
            pen = [0, self.free];
            self.free += row;
        }
        let [left, top] = pen;
        self.pens[usize::from(title)][level] = [left + width + 1, top];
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
        let word = advance('가', false);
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

    /// 틀의 번호가 셰이더의 상수와 같아야 엉뚱한 틀이 그려지지 않는다.
    #[test]
    fn styles_match_the_shader() {
        let shader = include_str!("ui.wgsl");
        for style in [Style::Slab, Style::Slot, Style::Row, Style::Chosen, Style::Cell, Style::Gauge, Style::Medal, Style::Cursor, Style::Rule, Style::Key, Style::Gloom, Style::Haze, Style::Land, Style::Bar, Style::Scroll, Style::Seam, Style::Tag, Style::Blot] {
            let line = format!("const {}: u32 = {};", format!("{style:?}").to_uppercase(), style as u32);
            assert!(shader.contains(&line), "{line}");
        }
        for (name, kind) in [("FACE", FACE), ("FRAME", FRAME), ("PIN", PIN)] {
            assert!(shader.contains(&format!("const {name}: u32 = {kind};")), "{name}");
        }
    }

    #[test]
    fn gauge_fills_in_proportion() {
        let fill = |part| {
            let mut ui = Ui::new(Vec2::new(1280.0, 720.0));
            ui.gauge(Vec2::ZERO, Vec2::new(200.0, 18.0), part, Vec4::ONE, 1.0);
            ui.quads[0].uv.x
        };
        // 거의 비어도 조금은 보인다.
        assert_eq!([0.0, 0.001, 0.25, 0.5, 1.0, 1.5].map(fill), [0.0, 0.025, 0.25, 0.5, 1.0, 1.0]);
    }

    #[test]
    fn icons_fill_the_sheet_in_order() {
        let sheet = image::load_from_memory(include_bytes!("../assets/skin.png")).unwrap().into_rgba8();
        let cell = sheet.width() / ICONS.x as u32;
        assert_eq!(sheet.height(), cell * ICONS.y as u32);
        let drawn = |n: u32| (0..cell * cell).any(|i| sheet.get_pixel(n % 8 * cell + i % cell, n / 8 * cell + i / cell)[3] > 200);
        assert!((0..64).all(|n| drawn(n) == (n <= Icon::Basket as u32)));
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

    /// 제목의 글자는 저마다 제 글꼴에서 오고, 줄보다 높아 잘리지 않는다. 없는 글자는 본문의 글꼴로 쓴다.
    #[test]
    fn titles_use_their_own_letters() {
        let from = |c| face(c, true).0 as *const _;
        assert!(from('성') == &*BRUSH as *const _ && from('C') == &*GOTHIC as *const _ && from('갂') == &*FONT as *const _);
        for c in ('가'..='힣').chain('!'..='~') {
            let (font, zoom) = face(c, true);
            let Some(outline) = font.outline_glyph(font.glyph_id(c).with_scale(100.0 * zoom * font.height_unscaled() / font.units_per_em().unwrap())) else { continue };
            assert!(outline.px_bounds().height() <= 170.0, "{c} {}", outline.px_bounds().height());
        }
    }

    #[test]
    fn atlas_survives_every_syllable() {
        let mut atlas = Atlas::new();
        let drawn = |c: &char| FONT.outline(FONT.glyph_id(*c)).is_some();
        let syllables: Vec<char> = ('가'..='힣').filter(drawn).take(2350).collect();
        assert_eq!(syllables.len(), 2350);
        for level in [0, 1] {
            for &c in &syllables {
                assert_eq!(atlas.glyph(c, level, false).unwrap().1, BASES[level], "{c}");
            }
        }
        // 4K의 대화에 쓰는 크기도 이야기에 나오는 글자(600자쯤)보다 넉넉히 담는다. 자리가 모자라면 이미 있는 크기로 대신한다.
        let stretched = syllables.iter().filter(|&&c| atlas.glyph(c, 5, false).unwrap().1 < BASES[5]).count();
        assert!(syllables.len() - stretched > 900, "{stretched}");
        assert!(stretched > 0);
        assert!(atlas.added.iter().all(|[x, y, w, h]| x + w <= ATLAS_SIZE && y + h <= ATLAS_SIZE));
    }
}
