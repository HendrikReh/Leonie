//! No string payloads. Rebuild both the ring and the export from known
//! technical codes, even when a local file has been edited outside the game.
use super::storage::{contents, replace};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
    sync::Mutex,
};

#[derive(Clone, Copy)]
pub(super) enum Event {
    Launch,
    Protected,
    WriteFailed,
    Recovered,
}
const CODES: [&str; 4] = ["start", "protected", "write_failed", "retry_ok"];
const LIMIT: usize = 64;
static SERIAL: Mutex<()> = Mutex::new(());

fn events(path: &Path) -> io::Result<Vec<&'static str>> {
    if let Ok(meta) = fs::symlink_metadata(path)
        && meta.len() > 4096
    {
        return Ok(Vec::new());
    }
    let bytes = contents(path)?.unwrap_or_default();
    Ok(String::from_utf8_lossy(&bytes)
        .lines()
        .filter_map(|line| CODES.iter().copied().find(|code| *code == line))
        .take(LIMIT)
        .collect())
}

pub(super) fn note(folder: &Path, event: Event) {
    let Ok(_lock) = SERIAL.lock() else { return };
    let path = folder.join("technical.log");
    if let Ok(mut lines) = events(&path) {
        if lines.len() == LIMIT {
            lines.remove(0);
        }
        lines.push(CODES[event as usize]);
        let _ = replace(&path, lines.join("\n").as_bytes());
    }
}

pub(super) fn export(folder: &Path, confirmation: &str) -> io::Result<bool> {
    if confirmation != "ERWACHSEN EXPORT" {
        return Ok(false);
    }
    let lines = events(&folder.join("technical.log"))?;
    let mut body = String::from("Leonie – Speicherdiagnose V2\n");
    for code in CODES {
        let n = lines.iter().filter(|&&v| v == code).count();
        body.push_str(&format!("{code} {n}\n"));
    }
    let mut file = File::create_new(folder.join("Diagnose.txt"))?;
    file.write_all(body.as_bytes())?;
    file.sync_all()?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_and_allowlisted_only_after_adult_confirmation() {
        let folder = std::env::temp_dir().join(format!("leonie-log-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let log = folder.join("technical.log");
        let poison = "private.wav\nsettings.json\n{\"hearts\":13}\nID-112\nKeyW\n/Users/sample\nwrite_failed identifier";
        fs::write(&log, poison).unwrap();
        for _ in 0..70 {
            note(&folder, Event::Launch);
        }
        note(&folder, Event::WriteFailed);
        let text = fs::read_to_string(&log).unwrap();
        assert_eq!(text.lines().count(), 64);
        assert!(text.lines().all(|v| CODES.contains(&v)));
        fs::write(&log, format!("{poison}\n{text}")).unwrap();
        let dest = folder.join("Diagnose.txt");
        assert!(!export(&folder, "").unwrap() && !dest.exists());
        assert!(export(&folder, "ERWACHSEN EXPORT").unwrap());
        assert_eq!(
            fs::read_to_string(dest).unwrap(),
            "Leonie – Speicherdiagnose V2\nstart 63\nprotected 0\nwrite_failed 1\nretry_ok 0\n"
        );
        assert!(export(&folder, "ERWACHSEN EXPORT").is_err());
        fs::remove_dir_all(folder).unwrap();
    }
}
