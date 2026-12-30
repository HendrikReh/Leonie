//! Offline profile administration. Never entered through a gameplay binding.
use super::{
    Profiles,
    migration::{directory, root},
    record::{IDS, Id, Record},
    storage::{Problem, acquire, backups, contents, generations, replace},
};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const DAY: u128 = 86_400_000_000_000;
const KEEP: u128 = 30 * DAY;

pub(super) fn now() -> Result<u128, Problem> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Problem::Access)?
        .as_nanos())
}
fn label(id: Id) -> &'static str {
    match id {
        Id::First => "Leonie",
        Id::Second => "Test",
        Id::Global => "Profilwahl",
    }
}

fn primary(folder: &Path, id: Id) -> Result<Record, Problem> {
    if !directory(folder)? {
        return Err(Problem::Damaged);
    }
    let bytes = contents(&folder.join("current.json"))?.ok_or(Problem::Damaged)?;
    Record::parse(id, &bytes)
}

// Never discard damaged bytes during repair. Unsupported or inaccessible data
// is a hard stop, even if an earlier readable generation exists.
fn repair(folder: &Path, id: Id) -> Result<(), Problem> {
    if !directory(folder)? {
        return Err(Problem::Damaged);
    }
    let old = primary(folder, id);
    if let Err(e) = &old
        && *e != Problem::Damaged
    {
        return Err(*e);
    }
    let good = generations(folder, id)?;
    let choice = match old {
        Ok(record) => record,
        Err(_) => good.into_iter().next().ok_or(Problem::Damaged)?.1,
    };
    for file in backups(folder)
        .into_iter()
        .chain([folder.join("current.json")])
    {
        if let Some(bytes) = contents(&file)?
            && Record::parse(id, &bytes).is_err()
        {
            let copy = folder.join(format!(
                "damaged-{}-{}",
                now()?,
                file.file_name().unwrap().to_string_lossy()
            ));
            let mut out = fs::File::create_new(copy)?;
            out.write_all(&bytes)?;
            out.sync_all()?;
            if file.ends_with("current.json") {
                continue;
            }
            fs::remove_file(file)?;
        }
    }
    replace(&folder.join("current.json"), &choice.encode()?)?;
    Ok(())
}

fn archive(root: &Path, id: Id, stamp: u128) -> PathBuf {
    root.join(format!("archive-{}-{stamp}", id.name()))
}
fn pending(root: &Path, id: Id) -> PathBuf {
    root.join(format!("incoming-{}", id.name()))
}

fn stamps(root: &Path, id: Id, kind: &str) -> Result<Vec<u128>, Problem> {
    let prefix = format!("{kind}-{}-", id.name());
    let mut list = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if entry.file_type()?.is_dir()
            && let Some(s) = entry
                .file_name()
                .to_str()
                .and_then(|n| n.strip_prefix(&prefix))
            && let Ok(stamp) = s.parse::<u128>()
            && s == stamp.to_string()
        {
            list.push(stamp);
        }
    }
    list.sort_unstable_by(|a, b| b.cmp(a));
    Ok(list)
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    stamp: u128,
    quarantine: bool,
}
impl Receipt {
    fn destination(&self, root: &Path, id: Id) -> PathBuf {
        if self.quarantine {
            root.join(format!("quarantine-{}-{}", id.name(), self.stamp))
        } else {
            archive(root, id, self.stamp)
        }
    }
    fn check(&self, folder: &Path, id: Id) -> Result<(), Problem> {
        match primary(folder, id) {
            Err(Problem::Damaged) if self.quarantine => (),
            Ok(_) if !self.quarantine => (),
            Ok(_) => return Err(Problem::Damaged),
            Err(e) => return Err(e),
        }
        // Never retire a future or inaccessible generation.
        generations(folder, id)?;
        Ok(())
    }
}

// An incoming directory becomes visible only after explicit confirmation and
// validation. The receipt travels with it, making both renames restartable.
fn finish(
    root: &Path,
    id: Id,
    after_archive: impl FnOnce() -> Result<(), Problem>,
) -> Result<(), Problem> {
    let next = pending(root, id);
    if !directory(&next)? {
        return Ok(());
    }
    primary(&next, id)?;
    let receipt: Receipt =
        serde_json::from_slice(&contents(&next.join("receipt"))?.ok_or(Problem::Damaged)?)
            .map_err(|_| Problem::Damaged)?;
    let live = root.join(id.name());
    let previous = receipt.destination(root, id);
    if !directory(&previous)? {
        receipt.check(&live, id)?;
        fs::rename(&live, &previous)?;
        after_archive()?;
    }
    if directory(&live)? {
        return Err(Problem::Damaged);
    }
    receipt.check(&previous, id)?;
    fs::rename(next, live)?;
    Ok(())
}

fn available(root: &Path, id: Id, at: u128) -> Result<Vec<u128>, Problem> {
    Ok(stamps(root, id, "archive")?
        .into_iter()
        .filter(|stamp| {
            *stamp <= at && at - *stamp < KEEP && primary(&archive(root, id, *stamp), id).is_ok()
        })
        .collect())
}

fn temporary(name: &str) -> bool {
    name.split_once(".tmp-").is_some_and(|(stem, suffix)| {
        matches!(
            stem,
            "current" | "backup-1" | "backup-2" | "backup-3" | "receipt"
        ) && suffix
            .split_once('-')
            .is_some_and(|(pid, t)| pid.parse::<u32>().is_ok() && t.parse::<u128>().is_ok())
    })
}

// Expiry is separate from loading the live record. Leave unidentified,
// damaged and unsupported originals intact for manual inspection.
fn expire(folder: &Path, id: Id) {
    let Ok(files) = fs::read_dir(folder) else {
        return;
    };
    for item in files.flatten() {
        if !item.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        let path = item.path();
        let name = item.file_name();
        let Some(name) = name.to_str() else { continue };
        let owned = match name {
            "current.json" | "backup-1.json" | "backup-2.json" | "backup-3.json" => contents(&path)
                .ok()
                .flatten()
                .is_some_and(|b| Record::parse(id, &b).is_ok()),
            "receipt" => contents(&path)
                .ok()
                .flatten()
                .is_some_and(|b| serde_json::from_slice::<Receipt>(&b).is_ok()),
            _ => temporary(name),
        };
        if owned {
            let _ = fs::remove_file(path);
        }
    }
    let _ = fs::remove_dir(folder); // succeeds only when empty
}

pub(super) fn maintain(root: &Path, id: Id, at: u128) -> Result<(), Problem> {
    if id == Id::Global {
        return Ok(());
    }
    finish(root, id, || Ok(()))?;
    for stamp in stamps(root, id, "archive").unwrap_or_default() {
        if at.saturating_sub(stamp) >= KEEP {
            expire(&archive(root, id, stamp), id);
        }
    }
    // Before publication, a prepared copy is redundant. No other administrator
    // can still be building it while this process holds the session lock.
    for stamp in stamps(root, id, "prepare").unwrap_or_default() {
        expire(&root.join(format!("prepare-{}-{stamp}", id.name())), id);
    }
    Ok(())
}

fn change(
    root: &Path,
    id: Id,
    restore: Option<u128>,
    at: u128,
    confirmation: &str,
    after_archive: impl FnOnce() -> Result<(), Problem>,
) -> Result<bool, Problem> {
    let verb = if restore.is_some() {
        "ZURÜCKHOLEN"
    } else {
        "LÖSCHEN"
    };
    if id == Id::Global || confirmation != format!("ERWACHSEN {verb} {}", label(id)) {
        return Ok(false);
    }
    let live = root.join(id.name());
    let current = match primary(&live, id) {
        Ok(r) => Some(r),
        Err(Problem::Damaged) if restore.is_some() => None,
        Err(e) => return Err(e),
    };
    let receipt = Receipt {
        stamp: at,
        quarantine: current.is_none(),
    };
    for file in backups(&live) {
        if let Some(b) = contents(&file)? {
            match Record::parse(id, &b) {
                Err(Problem::Damaged) if current.is_none() => (),
                result => {
                    result?;
                }
            }
        }
    }
    let mut record = if let Some(stamp) = restore {
        if stamp > at || at - stamp >= KEEP {
            return Err(Problem::Access);
        }
        primary(&archive(root, id, stamp), id)?
    } else {
        Record::initial(id, &Profiles::default())
    };
    record.revision = current
        .as_ref()
        .map_or(record.revision, |r| r.revision.max(record.revision))
        .checked_add(1)
        .ok_or(Problem::Damaged)?;
    let stage = root.join(format!("prepare-{}-{at}", id.name()));
    if directory(&pending(root, id))? || directory(&receipt.destination(root, id))? {
        return Err(Problem::Access);
    }
    fs::create_dir(&stage)?;
    replace(&stage.join("current.json"), &record.encode()?)?;
    replace(
        &stage.join("receipt"),
        &serde_json::to_vec(&receipt).map_err(|_| Problem::Damaged)?,
    )?;
    fs::rename(stage, pending(root, id))?;
    finish(root, id, after_archive)?;
    Ok(true)
}

fn ask(text: &str) -> Result<String, Problem> {
    println!("{text}");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_owned())
}

pub(super) fn menu(legacy: &Path) -> Result<(), Problem> {
    let _session = acquire(legacy)?;
    let root = root(legacy);
    if !directory(&root)? {
        println!(
            "Bitte zuerst das Spiel starten. Bei einer V1-Warnung die Anleitung zur Sicherung lesen."
        );
        return Ok(());
    }
    let question = "Profilverwaltung für Erwachsene – 1 Leonie, 2 Test, 3 Profilwahl, Eingabetaste zum Abbrechen";
    let id = match ask(question)?.as_str() {
        "1" => IDS[0],
        "2" => IDS[1],
        "3" => IDS[2],
        _ => return Ok(()),
    };
    let _owner = acquire(&root.join(id.name()))?;
    let at = now()?;
    maintain(&root, id, at)?;
    let folder = root.join(id.name());
    if !directory(&folder)? {
        return Err(Problem::Damaged);
    }
    match primary(&folder, id) {
        Ok(r) => println!("{} – aktueller Stand {}", label(id), r.revision),
        Err(Problem::Damaged) => println!("{} – Spielstand fehlt oder ist beschädigt.", label(id)),
        Err(e) => return Err(e),
    }
    let good = generations(&folder, id)?;
    for (_, r) in &good {
        println!("Lesbare Sicherung – Stand {}", r.revision)
    }
    match ask(
        "R Reparieren, L Profil löschen, A Aus Archiv zurückholen, Eingabetaste zum Abbrechen",
    )?
    .as_str()
    {
        "R" => {
            if ask(
                "Der aktuelle lesbare Stand bleibt. Bei Schäden wird die neueste lesbare Sicherung übernommen. Beschädigte Dateien werden aufbewahrt. Zum Bestätigen REPARIEREN eingeben.",
            )? == "REPARIEREN"
            {
                repair(&folder, id)?;
                println!("Reparatur abgeschlossen.");
            }
        }
        action @ ("A" | "L") if id != Id::Global => {
            let restore = if action == "A" {
                let list = available(&root, id, at)?;
                for (i, &stamp) in list.iter().enumerate() {
                    let r = primary(&archive(&root, id, stamp), id)?;
                    println!(
                        "{} – Stand {}, vor {} Tagen",
                        i + 1,
                        r.revision,
                        at.saturating_sub(stamp) / DAY
                    );
                }
                let index = ask("Nummer wählen oder mit Eingabetaste abbrechen.")?
                    .parse::<usize>()
                    .unwrap_or(0);
                let Some(&entry) = index.checked_sub(1).and_then(|i| list.get(i)) else {
                    return Ok(());
                };
                Some(entry)
            } else {
                None
            };
            let verb = if restore.is_some() {
                "ZURÜCKHOLEN"
            } else {
                "LÖSCHEN"
            };
            println!(
                "Fortschritt, Bauwerke und Einstellungen von {} werden ersetzt. Der bisherige lesbare Stand bleibt 30 Tage im Archiv. Beschädigte Originale werden getrennt aufbewahrt. Alte V1-Dateien und Stimmen bleiben erhalten.",
                label(id)
            );
            let confirmation = ask(&format!(
                "Nur für Erwachsene. Zum Bestätigen genau ERWACHSEN {verb} {} eingeben.",
                label(id)
            ))?;
            if change(&root, id, restore, now()?, &confirmation, || Ok(()))? {
                println!("Profil geändert.")
            } else {
                println!("Abgebrochen.")
            }
        }
        _ => (),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Progress, record::Data};

    fn setup(name: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("leonie-admin-{}-{name}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.json");
        let mut p = Profiles::open(path.clone());
        for i in 1..=5 {
            p.remember_garden(1 << (i - 1), 0, &Default::default());
            p.storage.wait();
        }
        drop(p);
        (dir, root(&path))
    }

    #[test]
    fn recover_newest_compatible_and_preserve_every_damaged_generation() {
        let id = Id::First;
        for bad in 0..=3 {
            let (dir, base) = setup(&format!("damage-{bad}"));
            let folder = base.join(id.name());
            let good = generations(&folder, id).unwrap();
            assert_eq!(
                good.iter().map(|(_, r)| r.revision).collect::<Vec<_>>(),
                [5, 4, 3]
            );
            fs::write(folder.join("current.json"), "broken primary").unwrap();
            for (file, _) in good.iter().take(bad) {
                fs::write(file, "broken copy").unwrap();
            }
            let p = Profiles::open(dir.join("settings.json"));
            assert!(p.notice().is_some());
            if bad < 3 {
                assert_eq!(p.snapshot(id), good[bad].1.data);
            }
            drop(p);
            let result = repair(&folder, id);
            if bad < 3 {
                result.unwrap();
                assert_eq!(primary(&folder, id).unwrap().revision, 5 - bad as u64);
                let mut bytes = fs::read_dir(&folder)
                    .unwrap()
                    .flatten()
                    .filter(|e| e.file_name().to_string_lossy().starts_with("damaged-"))
                    .map(|e| fs::read_to_string(e.path()).unwrap())
                    .collect::<Vec<_>>();
                bytes.sort();
                assert_eq!(bytes.len(), bad + 1);
                assert_eq!(bytes.last().unwrap(), "broken primary");
                assert!(Profiles::open(dir.join("settings.json")).notice().is_none());
            } else {
                assert_eq!(result, Err(Problem::Damaged));
                assert_eq!(
                    fs::read(folder.join("current.json")).unwrap(),
                    b"broken primary"
                );
            }
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn future_backup_and_primary_block_maintenance() {
        let (dir, base) = setup("future");
        let id = Id::First;
        let folder = base.join(id.name());
        let future = br#"{"version":900}"#;
        for file in [folder.join("current.json"), backups(&folder)[0].clone()] {
            let saved = fs::read(&file).unwrap();
            fs::write(&file, future).unwrap();
            assert_eq!(repair(&folder, id), Err(Problem::Unsupported));
            assert!(change(&base, id, None, DAY, "ERWACHSEN LÖSCHEN Leonie", || Ok(())).is_err());
            assert_eq!(fs::read(&file).unwrap(), future);
            fs::write(&file, saved).unwrap();
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn expired_damage_and_orphans_do_not_block_other_archives() {
        let (dir, base) = setup("orphans");
        let id = Id::First;
        let live = base.join("p01");
        fs::write(live.join("current.json"), "broken primary").unwrap();
        repair(&live, id).unwrap();
        fs::write(live.join(".DS_Store"), "unrelated").unwrap();
        fs::write(live.join("current.tmp-12-123"), "partial").unwrap();
        let stage = base.join("prepare-p01-17");
        fs::create_dir(&stage).unwrap();
        fs::copy(live.join("current.json"), stage.join("current.json")).unwrap();
        let delete = "ERWACHSEN LÖSCHEN Leonie";
        change(&base, id, None, DAY, delete, || Ok(())).unwrap();
        let old = archive(&base, id, DAY);
        fs::write(old.join("backup-2.json"), "damaged").unwrap();
        maintain(&base, id, DAY + KEEP).unwrap();
        assert!(!stage.exists());
        assert!(!old.join("current.tmp-12-123").exists());
        assert!(old.join(".DS_Store").exists());
        assert!(!old.join("current.json").exists());
        let next = DAY + KEEP + 1;
        change(&base, id, None, next, delete, || Ok(())).unwrap();
        assert_eq!(available(&base, id, next).unwrap(), [next]);
        assert!(
            change(
                &base,
                id,
                Some(next),
                next + 1,
                "ERWACHSEN ZURÜCKHOLEN Leonie",
                || Ok(())
            )
            .unwrap()
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn restore_even_if_the_fresh_live_record_is_missing_or_damaged() {
        for missing in [true, false] {
            let (dir, base) = setup(&format!("lost-{missing}"));
            let id = Id::First;
            let file = base.join("p01/current.json");
            let before = primary(&base.join("p01"), id).unwrap().data;
            change(&base, id, None, DAY, "ERWACHSEN LÖSCHEN Leonie", || Ok(())).unwrap();
            if missing {
                fs::remove_file(&file).unwrap()
            } else {
                fs::write(&file, b"broken").unwrap()
            }
            let at = DAY + 1;
            assert_eq!(
                change(
                    &base,
                    id,
                    Some(DAY),
                    at,
                    "ERWACHSEN ZURÜCKHOLEN Leonie",
                    || Err(Problem::Access)
                ),
                Err(Problem::Access)
            );
            maintain(&base, id, at).unwrap();
            assert_eq!(primary(&base.join("p01"), id).unwrap().data, before);
            let preserved = base
                .join(format!("quarantine-p01-{at}"))
                .join("current.json");
            if missing {
                assert!(!preserved.exists())
            } else {
                assert_eq!(fs::read(preserved).unwrap(), b"broken")
            }
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn incomplete_v2_never_rotates_over_good_data() {
        let (dir, base) = setup("shape");
        let live = base.join("p01/current.json");
        let original: serde_json::Value =
            serde_json::from_slice(&fs::read(&live).unwrap()).unwrap();
        for field in ["bricks", "island"] {
            let mut json = original.clone();
            let player = &mut json["data"]["Player"];
            if field == "bricks" {
                assert!(player.as_object_mut().unwrap().remove("bricks").is_some());
            } else {
                let island = player["island"].as_object_mut().unwrap();
                let bear = island.remove("bear").unwrap();
                island.insert("berr".into(), bear);
            }
            let bad = serde_json::to_vec(&json).unwrap();
            fs::write(&live, &bad).unwrap();
            let mut p = Profiles::open(dir.join("settings.json"));
            assert!(p.notice().unwrap().contains("Sicherung geladen"));
            p.save();
            drop(p);
            assert_eq!(fs::read(&live).unwrap(), bad);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn interrupted_rotation_before_publish_preserves_the_current_snapshot() {
        let (dir, base) = setup("replace");
        let id = Id::First;
        let folder = base.join(id.name());
        let file = folder.join("current.json");
        let previous = fs::read(&file).unwrap();
        let record = Record::parse(id, &previous).unwrap();
        let target = &backups(&folder)[((record.revision - 1) % 3) as usize];
        replace(target, &previous).unwrap();
        let partial = folder.join("current.tmp-30-102");
        fs::write(&partial, b"interrupted").unwrap();
        let mut p = Profiles::open(dir.join("settings.json"));
        assert_eq!(p.snapshot(id), record.data);
        p.preferences[0].tips = false;
        p.save();
        p.storage.wait();
        assert_eq!(fs::read(target).unwrap(), previous);
        assert_eq!(fs::read(partial).unwrap(), b"interrupted");
        assert_eq!(primary(&folder, id).unwrap().revision, record.revision + 1);
        assert_eq!(generations(&folder, id).unwrap().len(), 3);
        drop(p);
        fs::remove_file(file).unwrap();
        let recovered = Profiles::open(dir.join("settings.json"));
        assert!(recovered.notice().unwrap().contains("Sicherung geladen"));
        assert_eq!(recovered.snapshot(id), record.data);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cancel_interrupt_restore_and_expire_only_selected_profile() {
        let (dir, base) = setup("delete");
        let id = Id::First;
        let saved = primary(&base.join("p01"), id).unwrap().data;
        let second = base.join("p02/current.json");
        let unchanged = fs::read(&second).unwrap();
        for answer in ["", "ERWACHSEN LÖSCHEN Test", "JA"] {
            assert!(!change(&base, id, None, DAY, answer, || Ok(())).unwrap());
            assert_eq!(primary(&base.join("p01"), id).unwrap().data, saved);
        }
        assert_eq!(
            change(&base, id, None, DAY, "ERWACHSEN LÖSCHEN Leonie", || Err(
                Problem::Access
            )),
            Err(Problem::Access)
        );
        maintain(&base, id, DAY + 1).unwrap();
        maintain(&base, id, DAY + 1).unwrap();
        assert!(matches!(
            primary(&base.join("p01"), id).unwrap().data,
            Data::Player {
                checkpoint: Progress::Bedroom,
                ..
            }
        ));
        assert_eq!(primary(&archive(&base, id, DAY), id).unwrap().data, saved);
        assert!(
            change(
                &base,
                id,
                Some(DAY),
                DAY * 2,
                "ERWACHSEN ZURÜCKHOLEN Leonie",
                || Ok(())
            )
            .unwrap()
        );
        assert_eq!(primary(&base.join("p01"), id).unwrap().data, saved);
        maintain(&base, id, DAY + KEEP - 1).unwrap();
        assert!(archive(&base, id, DAY).exists());
        maintain(&base, id, DAY + KEEP).unwrap();
        assert!(!archive(&base, id, DAY).exists());
        assert!(archive(&base, id, 2 * DAY).exists());
        assert_eq!(fs::read(second).unwrap(), unchanged);
        fs::remove_dir_all(dir).unwrap();
    }
}
