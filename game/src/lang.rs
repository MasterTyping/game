//! 화면에 나오는 글의 언어.
//!
//! 코드에 적힌 한국어가 그대로 번역의 열쇠다. `Ui`와 값표가 그리기 직전에 찾으므로 규칙(`sim`)은 언어를 모른다.
//! 언어를 더하려면 `assets/lang/en.json`처럼 `{"한국어": "번역"}`을 적은 파일을 두고 `LANGS`에 한 줄을 넣는다.
//! 빈 파일(`{}`)로 시작하면 `cargo test -p game lang`이 옮길 글을 모두 알려 준다.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;

pub struct Lang {
    /// 설정 파일에 적는 이름.
    pub code: &'static str,
    /// 그 언어로 적은 이름.
    pub name: &'static str,
    /// 번역 파일들. 층을 짓는 사람마다 제 파일에 적어 서로 부딪히지 않는다. 같은 글은 한 곳에만 적는다.
    texts: &'static [&'static str],
}

/// 첫 번째는 코드에 적힌 언어라서 번역이 없다.
// shortcut: 모든 언어가 나눔스퀘어라운드 하나를 쓴다, 일본어나 중국어처럼 없는 글자가 있으면 언어마다 글꼴을 둔다
pub const LANGS: &[Lang] = &[
    Lang { code: "ko", name: "한국어", texts: &[] }, // 번역 안 함
    Lang { code: "en", name: "English", texts: &[
        include_str!("../assets/lang/en.json"),
        include_str!("../assets/lang/en/garden.json"),
        include_str!("../assets/lang/en/clock.json"),
        include_str!("../assets/lang/en/crystal.json"),
        include_str!("../assets/lang/en/heart.json"),
        include_str!("../assets/lang/en/throne.json"),
        include_str!("../assets/lang/en/hub.json"),
        include_str!("../assets/lang/en/shops.json"),
        include_str!("../assets/lang/en/belfry.json"), include_str!("../assets/lang/en/roof.json"),
        include_str!("../assets/lang/en/glass.json"),
        include_str!("../assets/lang/en/keep.json"),
        include_str!("../assets/lang/en/steeple.json"),
        include_str!("../assets/lang/en/summit.json"),
    ] },
];

// 글은 모두 창을 다루는 스레드에서 그린다. 스레드마다 두어야 시험끼리 언어를 바꾸지 않는다.
thread_local!(static NOW: Cell<usize> = const { Cell::new(0) });
static TEXTS: LazyLock<Vec<HashMap<String, String>>> = LazyLock::new(|| LANGS.iter().map(|l| l.texts.iter().flat_map(|t| serde_json::from_str::<HashMap<_, _>>(t).expect("번역 파일을 읽을 수 없습니다")).collect()).collect());

/// `LANGS`의 번호로 언어를 바꾼다.
pub fn set(lang: usize) {
    NOW.set(lang);
}

/// 지금 언어로 옮긴 글. 번역이 없으면 그대로 돌려준다.
pub fn tr(text: &str) -> &str {
    match NOW.get() {
        0 => text,
        lang => TEXTS[lang].get(text).map_or(text, String::as_str),
    }
}

/// 옮긴 글의 `{0}`, `{1}`에 값을 넣는다. 언어마다 순서가 다를 수 있어 `format!`을 쓰지 않는다. 값도 옮길 수 있으면 옮긴다.
pub fn fill(text: &str, parts: &[&dyn Display]) -> String {
    put(tr(text), parts)
}

fn put(text: &str, parts: &[&dyn Display]) -> String {
    parts.iter().enumerate().fold(text.to_owned(), |text, (i, part)| text.replace(&format!("{{{i}}}"), tr(&part.to_string())))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use super::*;

    /// 개발자가 보는 글이 있는 줄. 게임이 멈출 때의 자세한 까닭도 여기에 든다. 다른 줄은 끝에 `// 번역 안 함`을 붙인다.
    const HIDDEN: [&str; 8] = ["reason = ", "expect(", "panic!(", "unreachable!(", "assert", "println!(", "eprintln!(", "// 번역 안 함"];

    fn korean(text: &str) -> bool {
        text.chars().any(|c| ('가'..='힣').contains(&c))
    }

    /// 한 줄에 있는 문자열과 그 앞의 코드.
    fn strings(line: &str) -> Vec<(String, String)> {
        let (mut out, mut code, mut chars) = (vec![], String::new(), line.chars().peekable());
        while let Some(c) = chars.next() {
            if c == '/' && chars.peek() == Some(&'/') {
                break;
            }
            if c != '"' || code.ends_with('\'') {
                code.push(c);
                continue;
            }
            let mut text = String::new();
            while let Some(c) = chars.next().filter(|&c| c != '"') {
                text.push(match c {
                    '\\' => match chars.next() {
                        Some('n') => '\n',
                        Some(c @ ('"' | '\\')) => c,
                        other => panic!("모르는 이스케이프 {other:?}: {line}"),
                    },
                    c => c,
                });
            }
            out.push((code.clone(), text));
        }
        out
    }

    /// 코드에 적힌, 화면에 나오는 한국어 전부.
    fn written() -> BTreeSet<String> {
        fn visit(folder: &Path, out: &mut BTreeSet<String>) {
            for path in std::fs::read_dir(folder).unwrap().map(|e| e.unwrap().path()) {
                if path.is_dir() {
                    visit(&path, out);
                    continue;
                }
                // 통째로 시험인 파일의 글은 화면에 나오지 않는다.
                if ["solo.rs", "alone.rs", "spoils.rs", "belfry/tests.rs", "glass/tests.rs", "keep/tests.rs", "steeple/tests.rs", "summit/tests.rs"].iter().any(|t| path.ends_with(t)) {
                    continue;
                }
                let code = std::fs::read_to_string(&path).unwrap_or_default();
                let code = code.split("mod tests {").next().unwrap();
                for line in code.lines().filter(|l| korean(l) && !HIDDEN.iter().any(|h| l.contains(h))) {
                    for (before, text) in strings(line).into_iter().filter(|(_, text)| korean(text)) {
                        assert!(!before.ends_with("format!("), "{path:?}: 화면에 나오는 글은 `format!` 대신 `lang::fill`로 채운다: {text}");
                        out.insert(text);
                    }
                }
            }
        }
        let mut out = BTreeSet::new();
        let game = Path::new(env!("CARGO_MANIFEST_DIR"));
        visit(&game.join("src"), &mut out);
        visit(&game.join("../sim/src"), &mut out);
        out
    }

    fn slots(text: &str) -> BTreeSet<usize> {
        (0..10).filter(|i| text.contains(&format!("{{{i}}}"))).collect()
    }

    /// 번역 파일의 잘못을 모은다.
    fn faults(written: &BTreeSet<String>, texts: &HashMap<String, String>) -> Vec<String> {
        let missing = written.iter().filter(|w| !texts.contains_key(*w)).map(|w| format!("옮기지 않았다: {}: \"\",", serde_json::json!(w)));
        let stale = texts.keys().filter(|k| !written.contains(*k)).map(|k| format!("코드에 없는 글이다: {k}"));
        let odd = texts.iter().filter(|(k, v)| v.trim().is_empty() || slots(k) != slots(v)).map(|(k, v)| format!("비었거나 넣을 값이 다르다: {k} -> {v}"));
        let blank = texts.values().flat_map(|v| v.chars().filter(|&c| !crate::ui::drawable(c)).map(move |c| format!("글꼴에 없는 글자 {c:?}: {v}")));
        missing.chain(stale).chain(odd).chain(blank).collect()
    }

    #[test]
    fn every_language_covers_every_text() {
        let written = written();
        assert!(written.len() > 400, "{}", written.len());
        for (lang, texts) in LANGS.iter().zip(TEXTS.iter()).skip(1) {
            let faults = faults(&written, texts);
            assert!(faults.is_empty(), "{} {}건\n{}", lang.code, faults.len(), faults.join("\n"));
            let counts = lang.texts.iter().map(|t| serde_json::from_str::<HashMap<String, String>>(t).unwrap().len());
            assert_eq!(counts.sum::<usize>(), texts.len(), "{}: 두 파일에 같은 글이 있다", lang.code);
        }
    }

    /// 가장 긴 대사도 대화 상자의 세 줄에 든다. 글의 쓰임을 모르므로 모두 대사로 보고 잰다.
    #[test]
    fn every_line_fits_the_talk_box() {
        for lang in 0..LANGS.len() {
            set(lang);
            let mut ui = crate::ui::Ui::new(glam::Vec2::new(1280.0, 720.0));
            for text in written().iter().filter(|t| !t.contains('\n')) {
                assert!(ui.wrapped(text, glam::Vec2::ZERO, 750.0, 28.0, glam::Vec4::ONE, 0) <= 3, "{}", tr(text));
            }
        }
    }

    #[test]
    fn faults_are_found() {
        let written = BTreeSet::from(["흙".to_owned(), "약점 {0}".to_owned()]);
        let texts = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        assert!(faults(&written, &texts(&[("흙", "Earth"), ("약점 {0}", "Weak to {0}")])).is_empty());
        for bad in [&[("흙", "Earth")][..], &[("흙", ""), ("약점 {0}", "{0}")], &[("흙", "Earth"), ("약점 {0}", "Weak")], &[("흙", "Earth"), ("약점 {0}", "{0}"), ("물", "Water")], &[("흙", "\u{10ffff}"), ("약점 {0}", "{0}")]] {
            assert_eq!(faults(&written, &texts(bad)).len(), 1, "{bad:?}");
        }
    }

    #[test]
    fn values_go_where_the_language_puts_them() {
        assert_eq!(put("{0}: {1}에서 배운다", &[&"대시", &"수정 온실"]), "대시: 수정 온실에서 배운다");
        assert_eq!(put("Learn {1} for {0}", &[&"Dash", &3]), "Learn 3 for Dash");
    }
}
