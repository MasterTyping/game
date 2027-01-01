//! 저장 파일. 어떤 경우에도 플레이어의 파일을 지우지 않는다.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use sim::World;
use sim::save::{Progress, Save, Stamp, VERSION};

pub struct Slot {
    path: PathBuf,
    /// 마지막으로 쓴 내용. 바뀐 것이 없으면 다시 쓰지 않는다.
    last: Option<Progress>,
    /// 열면서 치워 둔 다른 판의 기록의 이름. 시작 화면에서 알린다.
    pub aside: Option<String>,
}

impl Slot {
    /// 저장한 것이 있으면 `world`에 되살린다. 저장할 수 없는 PC면 `None`.
    pub fn open(world: &mut World) -> Option<Self> {
        Self::at(folder()?.join("save.json"), world)
    }

    fn at(path: PathBuf, world: &mut World) -> Option<Self> {
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Some(Self { path, last: None, aside: None }),
            // 읽지 못한 파일을 새 기록으로 덮어쓰면 안 된다. 글이 아닌 것이 들어 있으면 망가진 파일이다.
            Err(e) if e.kind() != ErrorKind::InvalidData => {
                eprintln!("저장 파일을 읽을 수 없어 이번에는 저장하지 않습니다: {e}");
                return None;
            }
            Err(_) => String::new(),
        };
        let mut slot = Self { path, last: None, aside: None };
        if let Ok(Stamp { version }) = serde_json::from_str(&text)
            && version != VERSION
        {
            slot.aside = Some(slot.set_aside(&format!("v{version}-"))?);
            return Some(slot);
        }
        match serde_json::from_str::<Save>(&text) {
            Ok(save) if world.restore(&save) => slot.last = Some(save.progress),
            _ => {
                eprintln!("저장 파일이 맞지 않아 새로 시작합니다");
                slot.set_aside("broken")?;
            }
        }
        Some(slot)
    }

    pub fn is_empty(&self) -> bool {
        self.last.is_none()
    }

    /// 바뀐 것이 있을 때만 쓴다.
    pub fn write(&mut self, world: &World) {
        let save = world.save();
        if self.last.as_ref() == Some(&save.progress) {
            return;
        }
        let text = serde_json::to_string(&save).expect("저장 형식은 늘 글로 바꿀 수 있다");
        // 실패하면 1초 뒤와 끝낼 때 다시 쓴다.
        match replace(&self.path, &text) {
            Ok(()) => self.last = Some(save.progress),
            Err(e) => eprintln!("저장하지 못했습니다: {e}"),
        }
    }

    /// 새로 시작한다. 지금까지의 기록은 이름만 바꿔 남겨 둔다.
    pub fn clear(&mut self) -> bool {
        let moved = self.set_aside("old").is_some();
        if moved {
            self.last = None;
        }
        moved
    }

    /// 앞서 치워 둔 것을 덮어쓰지 않게 빈 이름을 찾는다. 옮긴 이름을 돌려주고, 옮기지 못하면 `None`이다.
    fn set_aside(&self, why: &str) -> Option<String> {
        let free = (1..).map(|n| format!("save.{why}{n}.json")).find(|n| !self.path.with_file_name(n).exists()).expect("번호는 끝이 없다");
        fs::rename(&self.path, self.path.with_file_name(&free)).inspect_err(|e| eprintln!("예전 저장 파일을 옮길 수 없습니다: {e}")).ok()?;
        Some(free)
    }
}

/// 쓰다가 꺼져도 예전 기록이 남게, 다 쓴 다음 이름을 바꾼다.
pub fn replace(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let draft = path.with_extension("tmp");
    let mut file = fs::File::create(&draft)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(draft, path)
}

// shortcut: 게임 제목이 정해지지 않아 임시 이름을 쓴다, 제목을 정하면 출시 전에 바꾼다
pub fn folder() -> Option<PathBuf> {
    let var = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) { var("APPDATA") } else { var("XDG_DATA_HOME").or_else(|| Some(var("HOME")?.join(".local/share"))) };
    Some(base?.join("wind-castle"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::level::Level;

    #[test]
    fn saves_survive_restart_reset_and_damage() {
        let folder = std::env::temp_dir().join(format!("wind-castle-test-{}", std::process::id()));
        let path = folder.join("save.json");
        let open = || {
            let mut world = World::new(Level::of(sim::castle::Place::Roof));
            (Slot::at(path.clone(), &mut world).unwrap(), world)
        };
        let (mut slot, mut world) = open();
        assert!(slot.is_empty());
        world.party.gain(40);
        slot.write(&world);
        let (mut slot, world) = open();
        assert_eq!((slot.is_empty(), world.party.level), (false, 2));

        // 새로 시작해도 예전 기록은 남는다.
        assert!(slot.clear());
        assert_eq!(open().1.party.level, 1);
        assert!(folder.join("save.old1.json").exists());

        // 쓰다 만 파일은 치워 두고, 글이 아닌 것도 마찬가지다.
        for (n, junk) in [&b"{\"version\":1,"[..], &[0xff, 0xfe, 0x00]].into_iter().enumerate() {
            fs::write(&path, junk).unwrap();
            assert!(open().0.is_empty());
            assert_eq!(fs::read(folder.join(format!("save.broken{}.json", n + 1))).unwrap(), junk);
        }
        fs::remove_dir_all(folder).unwrap();
    }

    /// 다시 만들기 전의 게임이 쓴 기록과 앞으로의 기록은 한 바이트도 바뀌지 않고 옆에 남고, 그 이름을 알린다. 옮길 수 없으면 덮어쓰지 않는다.
    #[test]
    fn other_versions_are_kept_aside() {
        let folder = std::env::temp_dir().join(format!("wind-castle-aside-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("save.json");
        let old = include_str!("../assets/save.v3.json");
        let newer = r#"{"version":5,"tomorrow":true}"#;
        for (text, name) in [(old, "save.v3-1.json"), (old, "save.v3-2.json"), (newer, "save.v5-1.json")] {
            fs::write(&path, text).unwrap();
            let mut world = World::new(Level::of(sim::castle::Place::Roof));
            let mut slot = Slot::at(path.clone(), &mut world).unwrap();
            assert!(slot.is_empty() && slot.aside.as_deref() == Some(name) && !path.exists());
            assert_eq!(fs::read_to_string(folder.join(name)).unwrap(), text);
            // 새 기록은 다음에 열 때 치우지 않는다.
            slot.write(&world);
            let again = Slot::at(path.clone(), &mut world).unwrap();
            assert!(!again.is_empty() && again.aside.is_none());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let allow = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).unwrap();
            fs::write(&path, old).unwrap();
            allow(0o555);
            let slot = Slot::at(path.clone(), &mut World::new(Level::of(sim::castle::Place::Roof)));
            allow(0o755);
            assert!(slot.is_none() && fs::read_to_string(&path).unwrap() == old);
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
