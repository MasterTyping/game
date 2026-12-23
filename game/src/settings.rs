//! 소리 크기와 화면 설정. 저장 파일과 따로 두어 새로 시작해도 남는다.

use sim::Choice;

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
}

impl Default for Settings {
    fn default() -> Self {
        Self { music: 6, effects: 8, full: false, calm: false }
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
        let level = |name: &str, or: i32| saved[name].as_i64().map_or(or, |v| v.clamp(0, STEPS as i64) as i32);
        let on = |name: &str| saved[name].as_bool().unwrap_or(false);
        Self { music: level("music", first.music), effects: level("effects", first.effects), full: on("full"), calm: on("calm") }
    }

    pub fn store(&self) {
        let text = serde_json::json!({ "music": self.music, "effects": self.effects, "full": self.full, "calm": self.calm }).to_string();
        if let Some(folder) = save::folder()
            && let Err(e) = save::replace(&folder.join("settings.json"), &text)
        {
            eprintln!("설정을 저장하지 못했습니다: {e}");
        }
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
        let mut s = Settings { music: 0, effects: STEPS, full: false, calm: false };
        s.change(Choice::Music, -1);
        s.change(Choice::Effects, 1);
        assert_eq!((s.music, s.effects), (0, 0));
    }

    #[test]
    fn odd_settings_fall_back() {
        assert_eq!(Settings::parse(""), Settings::default());
        assert_eq!(Settings::parse("[1, 2"), Settings::default());
        let odd = Settings::parse(r#"{"music": 999, "effects": "loud", "full": true, "calm": true}"#);
        assert_eq!(odd, Settings { music: STEPS, effects: 8, full: true, calm: true });
    }
}
