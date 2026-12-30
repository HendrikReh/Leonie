//! V1 is an import source. Publish the entire set in one same-volume rename.
use super::{
    Profiles,
    record::{IDS, Record},
    storage::{Problem, contents, replace},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn root(legacy: &Path) -> PathBuf {
    legacy.with_file_name("Profiles-v2")
}

pub(super) fn directory(path: &Path) -> Result<bool, Problem> {
    match fs::symlink_metadata(path) {
        Ok(info) if info.is_dir() => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        _ => Err(Problem::Access),
    }
}

// The caller holds the legacy lock. Fault injection models losing the process
// after any individual durable step, without cleanup handlers.
pub(super) fn publish(
    legacy: &Path,
    p: &Profiles,
    mut step: impl FnMut() -> Result<(), Problem>,
) -> Result<(), Problem> {
    let dir = root(legacy);
    let marker = legacy.with_file_name("profiles-v2.ready");
    if !directory(&dir)? {
        if contents(&marker)?.is_some() {
            return Err(Problem::Damaged);
        }
        let staging = legacy.with_file_name("Profiles-v2.pending");
        if !directory(&staging)? {
            fs::create_dir(&staging)?;
        }
        step()?;
        for id in IDS {
            let folder = staging.join(id.name());
            if !directory(&folder)? {
                fs::create_dir(&folder)?;
            }
            step()?;
            let path = folder.join("current.json");
            let bytes = Record::initial(id, p).encode()?;
            // A retry only reuses an identical, verified staging file.
            if contents(&path)?.is_none() {
                replace(&path, &bytes)?;
            }
            if contents(&path)?.as_ref() != Some(&bytes) {
                return Err(Problem::Damaged);
            }
            step()?;
        }
        fs::rename(staging, &dir)?;
        step()?;
    }
    if contents(&marker)?.is_none() {
        replace(&marker, b"2\n")?;
    }
    step()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::storage::decode;
    #[test]
    fn migration_survives_every_interruption_and_two_relaunches() {
        for (case, input) in [
            &include_bytes!("../../tests/fixtures/v1/minimal.json")[..],
            &include_bytes!("../../tests/fixtures/v1/combined.json")[..],
        ]
        .into_iter()
        .enumerate()
        {
            for fail in 1..=9 {
                let folder = std::env::temp_dir().join(format!(
                    "leonie-upgrade-{}-{case}-{fail}",
                    std::process::id()
                ));
                fs::create_dir(&folder).unwrap();
                let path = folder.join("settings.json");
                fs::write(&path, input).unwrap();
                fs::write(path.with_extension("bak"), input).unwrap();
                let p = decode(input).unwrap();
                let mut n = 0;
                let result = publish(&path, &p, || {
                    n += 1;
                    if n == fail {
                        Err(Problem::Access)
                    } else {
                        Ok(())
                    }
                });
                assert_eq!(result, Err(Problem::Access));
                assert_eq!(root(&path).exists(), fail >= 8);
                for _ in 0..2 {
                    publish(&path, &p, || Ok(())).unwrap();
                    for id in IDS {
                        let bytes =
                            fs::read(root(&path).join(id.name()).join("current.json")).unwrap();
                        let r = Record::parse(id, &bytes).unwrap();
                        assert_eq!(r.data, p.snapshot(id));
                        assert_eq!(r.revision, 1);
                    }
                    assert_eq!(fs::read(&path).unwrap(), input);
                    assert_eq!(fs::read(path.with_extension("bak")).unwrap(), input);
                }
                fs::remove_dir_all(folder).unwrap();
            }
        }
    }
}
