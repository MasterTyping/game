//! 저장 파일. 어떤 경우에도 플레이어의 파일을 지우지 않는다.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use sim::World;
use sim::save::{Progress, Save};

pub struct Slot {
    path: PathBuf,
    /// 마지막으로 쓴 내용. 바뀐 것이 없으면 다시 쓰지 않는다.
    last: Option<Progress>,
}

impl Slot {
    /// 저장한 것이 있으면 `world`에 되살린다. 저장할 수 없는 PC면 `None`.
    pub fn open(world: &mut World) -> Option<Self> {
        Self::at(folder()?.join("save.json"), world)
    }

    fn at(path: PathBuf, world: &mut World) -> Option<Self> {
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Some(Self { path, last: None }),
            // 읽지 못한 파일을 새 기록으로 덮어쓰면 안 된다. 글이 아닌 것이 들어 있으면 망가진 파일이다.
            Err(e) if e.kind() != ErrorKind::InvalidData => {
                eprintln!("저장 파일을 읽을 수 없어 이번에는 저장하지 않습니다: {e}");
                return None;
            }
            Err(_) => String::new(),
        };
        let mut slot = Self { path, last: None };
        match serde_json::from_str::<Save>(&text) {
            Ok(save) if world.restore(&save) => slot.last = Some(save.progress),
            _ => {
                eprintln!("저장 파일이 맞지 않아 새로 시작합니다");
                if !slot.set_aside("broken") {
                    return None;
                }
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
        if let Err(e) = replace(&self.path, &text) {
            eprintln!("저장하지 못했습니다: {e}");
        }
        // 실패해도 1초마다 같은 오류를 되풀이하지 않게 기억해 둔다. 다음 변화 때 다시 쓴다.
        self.last = Some(save.progress);
    }

    /// 새로 시작한다. 지금까지의 기록은 이름만 바꿔 남겨 둔다.
    pub fn clear(&mut self) -> bool {
        let moved = self.set_aside("old");
        if moved {
            self.last = None;
        }
        moved
    }

    /// 앞서 치워 둔 것을 덮어쓰지 않게 빈 이름을 찾는다.
    fn set_aside(&self, why: &str) -> bool {
        let free = (1..).map(|n| self.path.with_file_name(format!("save.{why}{n}.json"))).find(|p| !p.exists());
        let moved = fs::rename(&self.path, free.expect("번호는 끝이 없다"));
        if let Err(e) = &moved {
            eprintln!("예전 저장 파일을 옮길 수 없습니다: {e}");
        }
        moved.is_ok()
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
            let mut world = World::new(Level::of(sim::castle::Place::Garden));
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
}
