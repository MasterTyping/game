//! 소리 크기와 화면 설정. 저장 파일과 따로 두어 새로 시작해도 남는다.

use sim::Choice;

use crate::lang::LANGS;
use crate::pads::Binds;
use crate::save;

/// 소리 크기의 단계 수.
pub const STEPS: i32 = 10;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// 0은 끔, `STEPS`는 가장 크게.
    pub music: i32,
    pub effects: i32,
    pub full: bool,
    /// 흔들림이 적은 화면.
    pub calm: bool,
    /// `LANGS`의 번호. 파일에는 차례가 바뀌어도 남도록 코드로 적는다.
    pub lang: usize,
    pub graphics: Graphics,
    /// 컨트롤러의 버튼. 모든 컨트롤러가 함께 쓴다.
    pub pad: Binds,
}

/// 렌더러가 따르는 설정.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Graphics {
    /// `SHADOWS`의 번호. 0은 그림자가 없다.
    pub shadow: i32,
    /// 3D 장면을 그리는 크기. `DETAILS`의 번호다.
    pub detail: i32,
    /// 계단 현상 줄이기.
    pub smooth: bool,
    pub glow: bool,
    /// 구석의 그늘.
    pub shade: bool,
    pub sync: bool,
}

/// 그림자 지도의 한 변(픽셀).
pub const SHADOWS: [u32; 4] = [1, 1024, 2048, 4096];
/// 창의 크기에 대한 백분율.
pub const DETAILS: [u32; 3] = [50, 75, 100];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Knob {
    Shadow,
    Detail,
    Smooth,
    Glow,
    Shade,
    Sync,
}

impl Default for Graphics {
    fn default() -> Self {
        Self { shadow: 2, detail: 2, smooth: true, glow: true, shade: true, sync: true }
    }
}

impl Graphics {
    pub fn change(&mut self, knob: Knob, by: i32) {
        match knob {
            Knob::Shadow => self.shadow = (self.shadow + by).rem_euclid(SHADOWS.len() as i32),
            Knob::Detail => self.detail = (self.detail + by).rem_euclid(DETAILS.len() as i32),
            Knob::Smooth => self.smooth = !self.smooth,
            Knob::Glow => self.glow = !self.glow,
            Knob::Shade => self.shade = !self.shade,
            Knob::Sync => self.sync = !self.sync,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self { music: 6, effects: 8, full: false, calm: false, lang: 0, graphics: Graphics::default(), pad: Binds::default() }
    }
}

impl Settings {
    /// 없거나 읽을 수 없는 값은 처음 값으로 둔다.
    pub fn load() -> Self {
        let text = save::folder().and_then(|f| std::fs::read_to_string(f.join("settings.json")).ok());
        Self::parse(&text.unwrap_or_default())
    }

    fn parse(text: &str) -> Self {
        let saved: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
        let first = Self::default();
        let level = |name: &str, or: i32, top: i32| saved[name].as_i64().map_or(or, |v| v.clamp(0, top as i64) as i32);
        let on = |name: &str, or: bool| saved[name].as_bool().unwrap_or(or);
        let g = first.graphics;
        let graphics = Graphics {
            shadow: level("shadow", g.shadow, SHADOWS.len() as i32 - 1),
            detail: level("detail", g.detail, DETAILS.len() as i32 - 1),
            smooth: on("smooth", g.smooth),
            glow: on("glow", g.glow),
            shade: on("shade", g.shade),
            sync: on("sync", g.sync),
        };
        let lang = LANGS.iter().position(|l| saved["lang"] == l.code).unwrap_or(first.lang);
        Self { music: level("music", first.music, STEPS), effects: level("effects", first.effects, STEPS), full: on("full", first.full), calm: on("calm", first.calm), lang, graphics, pad: Binds::load(&saved["pad"]) }
    }

    pub fn store(&self) {
        if let Some(folder) = save::folder()
            && let Err(e) = save::replace(&folder.join("settings.json"), &self.text())
        {
            eprintln!("설정을 저장하지 못했습니다: {e}");
        }
    }

    fn text(&self) -> String {
        let g = &self.graphics;
        serde_json::json!({
            "music": self.music, "effects": self.effects, "full": self.full, "calm": self.calm, "lang": LANGS[self.lang].code,
            "shadow": g.shadow, "detail": g.detail, "smooth": g.smooth, "glow": g.glow, "shade": g.shade, "sync": g.sync,
            "pad": self.pad.save(),
        })
        .to_string()
    }

    pub fn change(&mut self, choice: Choice, by: i32) {
        // 버튼으로만 키울 때도 끝에서 끔으로 돌아온다. 줄일 때는 넘어가면 갑자기 커지므로 끔에서 멈춘다.
        let turn = |v: i32| (v + by).max(0) % (STEPS + 1);
        match choice {
            Choice::Music => self.music = turn(self.music),
            Choice::Effects => self.effects = turn(self.effects),
            Choice::Screen => self.full = !self.full,
            Choice::Calm => self.calm = !self.calm,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_down_never_gets_loud() {
        let mut s = Settings { music: 0, effects: STEPS, ..Settings::default() };
        s.change(Choice::Music, -1);
        s.change(Choice::Effects, 1);
        assert_eq!((s.music, s.effects), (0, 0));
    }

    #[test]
    fn odd_settings_fall_back() {
        assert_eq!(Settings::parse(""), Settings::default());
        assert_eq!(Settings::parse("[1, 2"), Settings::default());
        let odd = Settings::parse(r#"{"music": 999, "effects": "loud", "full": true, "calm": true, "lang": "??"}"#);
        assert_eq!(odd, Settings { music: STEPS, effects: 8, full: true, calm: true, ..Settings::default() });
        assert_eq!(Settings::parse(r#"{"shadow": 9, "detail": -4}"#).graphics, Graphics { shadow: 3, detail: 0, ..Graphics::default() });
    }

    #[test]
    fn graphics_survive_restart() {
        let mut s = Settings { lang: LANGS.len() - 1, ..Settings::default() };
        for knob in [Knob::Shadow, Knob::Detail, Knob::Smooth, Knob::Glow, Knob::Shade, Knob::Sync] {
            s.graphics.change(knob, 1);
        }
        assert_eq!(s.graphics, Graphics { shadow: 3, detail: 0, smooth: false, glow: false, shade: false, sync: false });
        assert_eq!(Settings::parse(&s.text()), s);
    }
}
