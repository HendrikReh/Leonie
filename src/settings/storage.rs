//! The R1 lock also excludes legacy writers during migration and play.
use super::{
    Profiles,
    diagnostics::{Event, note},
    migration::{directory, publish, root},
    record::{Data, IDS, Id, Record},
};
use std::{
    fs::{self, File, TryLockError},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Problem {
    Busy,
    Access,
    Unsupported,
    Damaged,
    Recovery,
    Backup,
}

impl From<io::Error> for Problem {
    fn from(_: io::Error) -> Self {
        Self::Access
    }
}
impl Problem {
    pub(super) fn message(self) -> &'static str {
        match self {
            Self::Busy => {
                "Spiel schon geöffnet. Dieses Fenster speichert nicht. Bitte schließe es."
            }
            Self::Access => {
                "Kein Zugriff auf den Spielstand. Speichern aus. Bitte prüft den Ordner."
            }
            Self::Unsupported => {
                "Andere Spielversion. Bitte mit der passenden Version öffnen. Speichern aus."
            }
            Self::Damaged => "Spielstand beschädigt. Speichern aus. Bitte Profilverwaltung öffnen.",
            Self::Recovery => {
                "Sicherung geladen. Speichern aus. Bitte mit einem Erwachsenen die Profilverwaltung öffnen."
            }
            Self::Backup => "Sicherung nicht lesbar. Speichern aus. Bitte prüft die Sicherung.",
        }
    }
}

pub(super) fn acquire(path: &Path) -> Result<File, Problem> {
    fs::create_dir_all(path.parent().unwrap()).map_err(|_| Problem::Access)?;
    let lock = path.with_extension("lock");
    if lock.is_symlink() {
        return Err(Problem::Access);
    }
    let file = File::options()
        .create(true)
        .append(true)
        .open(path.with_extension("lock"))
        .map_err(|_| Problem::Access)?;
    file.try_lock().map_err(|error| match error {
        TryLockError::WouldBlock => Problem::Busy,
        TryLockError::Error(_) => Problem::Access,
    })?;
    Ok(file)
}

pub(super) fn contents(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => fs::read(path).map(Some),
        Ok(_) => Err(io::Error::other("Keine reguläre Datei")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

pub(super) fn decode(bytes: &[u8]) -> Result<Profiles, Problem> {
    // Check the envelope before asking the V1 reader to interpret any fields.
    let json: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| Problem::Damaged)?;
    match json.get("version") {
        Some(version) if version == 1 => {}
        Some(_) => return Err(Problem::Unsupported),
        None => return Err(Problem::Damaged),
    }
    // Sparse V1 saves are valid. A version alone carries no profile data.
    if ![
        "slots",
        "progress",
        "preferences",
        "active",
        "hearts",
        "lumies",
        "islands",
        "bricks",
        "sand",
    ]
    .iter()
    .any(|key| json.get(key).is_some())
    {
        return Err(Problem::Damaged);
    }
    let p: Profiles = serde_json::from_slice(bytes).map_err(|_| Problem::Damaged)?;
    if p.active >= p.slots.len()
        || p.preferences
            .iter()
            .any(|prefs| !prefs.bindings.is_default())
    {
        return Err(Problem::Damaged);
    }
    // A JSON number may overflow an f32 and then serialize as null. Never
    // rotate a file that cannot survive a typed V1 round trip.
    let encoded = serde_json::to_vec(&p).map_err(|_| Problem::Damaged)?;
    serde_json::from_slice::<Profiles>(&encoded).map_err(|_| Problem::Damaged)?;
    Ok(p)
}

// Interrupted staging files are never reused or interpreted as valid saves.
pub(super) fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?;
    let temp = path.with_extension(format!("tmp-{}-{}", std::process::id(), stamp.as_nanos()));
    let mut file = File::create_new(&temp)?;
    let result = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        if fs::read(&temp)? != bytes {
            return Err(io::Error::other("Ungültige Kopie"));
        }
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

#[derive(Debug, Default)]
pub(super) struct Storage {
    pub(super) blocked: Option<Problem>,
    issues: [Option<Problem>; 3],
    workers: [Option<super::writer::Worker>; 3],
    // Drop last, after all per-record workers and their locks.
    legacy_lock: Option<File>,
}

pub(super) fn legacy(path: &Path) -> Result<(Profiles, Option<Problem>), Problem> {
    let parse = |file: &Path| contents(file)?.map(|b| decode(&b)).transpose();
    match parse(path) {
        Ok(Some(p)) => Ok((
            p,
            parse(&path.with_extension("bak"))
                .err()
                .map(|_| Problem::Backup),
        )),
        original @ (Ok(None) | Err(Problem::Damaged)) => {
            match parse(&path.with_extension("bak"))? {
                Some(p) => Ok((p, Some(Problem::Recovery))),
                None => Ok((Profiles::default(), original.err())),
            }
        }
        Err(e) => Err(e),
    }
}

pub(super) fn backups(dir: &Path) -> [PathBuf; 3] {
    [1, 2, 3].map(|i| dir.join(format!("backup-{i}.json")))
}

pub(super) fn generations(dir: &Path, id: Id) -> Result<Vec<(PathBuf, Record)>, Problem> {
    let mut records = Vec::new();
    for file in backups(dir) {
        if let Some(bytes) = contents(&file)? {
            match Record::parse(id, &bytes) {
                Ok(record) => records.push((file, record)),
                Err(Problem::Damaged) => (),
                Err(e) => return Err(e),
            }
        }
    }
    records.sort_by_key(|(_, record)| std::cmp::Reverse(record.revision));
    Ok(records)
}

pub(super) struct Unit {
    _lock: File,
    dir: PathBuf,
    primary: Vec<u8>,
    copies: [Option<Vec<u8>>; 3],
    pub(super) record: Record,
}

impl Unit {
    pub(super) fn diagnostic(&self, event: Event) {
        note(self.dir.parent().unwrap().parent().unwrap(), event);
    }
    pub(super) fn commit(&mut self, data: Data) -> Result<(), Problem> {
        let primary = self.dir.join("current.json");
        if !directory(&self.dir)? || contents(&primary)?.as_ref() != Some(&self.primary) {
            return Err(Problem::Access);
        }
        let paths = backups(&self.dir);
        for (path, expected) in paths.iter().zip(&self.copies) {
            if &contents(path)? != expected {
                return Err(Problem::Access);
            }
        }
        let record = Record {
            version: data.version(),
            revision: self
                .record
                .revision
                .checked_add(1)
                .ok_or(Problem::Damaged)?,
            data,
            ..self.record
        };
        let bytes = record.encode()?;
        // A retry after interruption writes the same backup slot. The primary
        // is the commit point and always has a verified predecessor on disk.
        let i = ((self.record.revision - 1) % 3) as usize;
        if self.copies[i].as_ref() != Some(&self.primary) {
            replace(&paths[i], &self.primary)?;
            self.copies[i] = Some(self.primary.clone());
        }
        replace(&primary, &bytes)?;
        self.primary = bytes;
        self.record = record;
        Ok(())
    }
}

impl Profiles {
    pub(super) fn open(path: PathBuf) -> Self {
        match acquire(&path) {
            Ok(lock) => {
                let p = Self::load_path(path, Some(lock));
                note(
                    p.path.parent().unwrap(),
                    if p.notice().is_some() {
                        Event::Protected
                    } else {
                        Event::Launch
                    },
                );
                p
            }
            Err(e) => {
                let mut p = Self::load_path(path, None);
                p.storage.blocked = Some(e);
                p
            }
        }
    }

    fn load_path(path: PathBuf, lock: Option<File>) -> Self {
        let mut p = Self::default();
        let mut init = || -> Result<(), Problem> {
            let root = root(&path);
            if !directory(&root)? {
                let (old, problem) = legacy(&path)?;
                p = old;
                if let Some(e) = problem {
                    return Err(e);
                }
                if lock.is_none() {
                    return Ok(());
                }
            }
            if lock.is_some() {
                publish(&path, &p, || Ok(()))?;
            }
            for (i, id) in IDS.into_iter().enumerate() {
                p.storage.issues[i] = p.open_unit(&root, id, i, lock.is_some()).err();
            }
            Ok(())
        };

        p.storage.blocked = init().err();
        p.path = path;
        p.storage.legacy_lock = lock;
        p
    }

    fn open_unit(&mut self, root: &Path, id: Id, i: usize, write: bool) -> Result<(), Problem> {
        let dir = root.join(id.name());
        let lock = if write {
            Some(acquire(&root.join(id.name()))?)
        } else {
            None
        };
        if write {
            super::manage::maintain(root, id, super::manage::now()?)?;
        }
        if !directory(&dir)? {
            return Err(Problem::Damaged);
        }
        let primary = contents(&dir.join("current.json"))?;
        let record = match primary.as_deref().map(|b| Record::parse(id, b)).transpose() {
            Ok(Some(record)) => record,
            Err(Problem::Damaged) | Ok(None) => {
                let (_, saved) = generations(&dir, id)?
                    .into_iter()
                    .next()
                    .ok_or(Problem::Damaged)?;
                self.install(id, saved.data);
                return Err(Problem::Recovery);
            }
            Err(e) => return Err(e),
        };
        self.install(id, record.data.clone());
        if let Some(lock) = lock {
            let mut copies: [Option<Vec<u8>>; 3] = Default::default();
            for (target, file) in copies.iter_mut().zip(backups(&dir)) {
                *target = contents(&file)?;
                if let Some(b) = target {
                    Record::parse(id, b).map_err(|_| Problem::Backup)?;
                }
            }
            let unit = Unit {
                dir,
                _lock: lock,
                primary: primary.unwrap(),
                copies,
                record,
            };
            self.storage.workers[i] = Some(super::writer::Worker::new(unit)?);
        }
        Ok(())
    }

    #[cfg(any(test, feature = "playtest"))]
    pub fn reload(&self) -> Self {
        self.storage.wait();
        Self::load_path(self.path.clone(), None)
    }

    pub fn notice(&self) -> Option<&'static str> {
        let s = &self.storage;
        if let Some(issue) = s.blocked.or(s.issues[self.active]) {
            return Some(issue.message());
        }
        if s.workers.iter().flatten().any(|w| w.failed()) {
            return Some("Noch nicht gespeichert. Bitte warte, wir versuchen es erneut.");
        }
        if s.issues[2].is_some() {
            return Some("Profilwahl nicht gespeichert. Bitte Profilverwaltung öffnen.");
        }
        None
    }
    pub fn save(&mut self) {
        for (id, worker) in IDS.into_iter().zip(&self.storage.workers) {
            if let Some(worker) = worker {
                worker.submit(self.snapshot(id));
            }
        }
    }
}

impl Storage {
    #[cfg(any(test, feature = "playtest"))]
    pub(super) fn wait(&self) {
        for w in self.workers.iter().flatten() {
            w.wait();
        }
    }
    pub(super) fn shutdown(&mut self) {
        for worker in self.workers.iter_mut().flatten() {
            worker.shutdown();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Progress;
    use bevy::math::{Vec3Swizzles, vec3};
    use std::{
        io::Read,
        process::{Command, Stdio},
        time::{Duration, Instant},
    };

    fn child_directory(pid: u32) -> PathBuf {
        std::env::temp_dir().join(format!("leonie-lock-child-{pid}"))
    }

    fn writer_child() {
        // Only this process chooses the path. Create it exclusively before
        // touching any files, even when invoked outside the parent test.
        let dir = child_directory(std::process::id());
        fs::create_dir(&dir).unwrap();
        fs::write(
            dir.join("settings.json"),
            include_bytes!("../../tests/fixtures/v1/recovery/writer-b.json"),
        )
        .unwrap();
        let mut p = Profiles::open(dir.join("settings.json"));
        assert!(p.notice().is_none());
        fs::write(dir.join("ready"), []).unwrap();
        let mut input = io::stdin();
        input.read_exact(&mut [0]).unwrap();
        p.active = 0;
        p.remember(Progress::Awake);
        p.storage.wait();
        assert!(p.notice().is_none());
        fs::write(dir.join("saved"), []).unwrap();
        input.read_exact(&mut [0]).unwrap();
    }

    #[test]
    fn two_processes_share_one_writer_and_recover_after_exit_or_kill() {
        if std::env::var("LEONIE_LOCK_TEST_CHILD").as_deref() == Ok("1") {
            return writer_child();
        }
        for forced in [false, true] {
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "settings::storage::tests::two_processes_share_one_writer_and_recover_after_exit_or_kill"])
                .env("LEONIE_LOCK_TEST_CHILD", "1")
                .stdin(Stdio::piped())
                .spawn()
                .unwrap();
            let dir = child_directory(child.id());
            let path = dir.join("settings.json");
            let wait = |name| {
                let start = Instant::now();
                while !dir.join(name).exists() {
                    assert!(
                        start.elapsed() < Duration::from_secs(60),
                        "waiting for {name}"
                    );
                    std::thread::sleep(Duration::from_millis(10));
                }
            };
            wait("ready");
            let mut b = Profiles::open(path.clone());
            assert_eq!(b.storage.blocked, Some(Problem::Busy));
            assert!(b.notice().unwrap().contains("schon geöffnet"));
            child.stdin.as_mut().unwrap().write_all(b"a").unwrap();
            wait("saved");
            let profile = root(&path).join("p01/current.json");
            let before = fs::read(&profile).unwrap();
            let backup = fs::read(profile.with_file_name("backup-1.json")).unwrap();
            b.preferences[1].tips = false;
            b.save();
            assert!(b.storage.workers.iter().all(Option::is_none));
            if forced {
                child.kill().unwrap();
            } else {
                child.stdin.as_mut().unwrap().write_all(b"b").unwrap();
            }
            assert_eq!(child.wait().unwrap().success(), !forced);
            b.save(); // A stale viewer must never upgrade itself.
            assert_eq!(fs::read(&profile).unwrap(), before);
            assert_eq!(
                fs::read(profile.with_file_name("backup-1.json")).unwrap(),
                backup
            );
            let mut next = Profiles::open(path.clone());
            assert!(next.notice().is_none());
            assert_eq!(next.progress, [Progress::Awake, Progress::Stone]);
            assert!(next.preferences[1].tips);
            next.active = 1;
            next.save();
            assert_eq!(next.reload().active, 1);
            fs::remove_dir_all(dir).unwrap();
        }
    }

    const FUTURE: &[u8] = include_bytes!("../../tests/fixtures/v1/recovery/future.json");
    const VALID: &[u8] = include_bytes!("../../tests/fixtures/v1/recovery/writer-a.json");
    const BROKEN: &[u8] = include_bytes!("../../tests/fixtures/v1/recovery/unreadable.bin.txt");

    #[test]
    fn protected_inputs_survive_option_changes_and_shutdown() {
        use crate::{
            Actions, Journey, Menu,
            controls::{MouseInput, Page, read_input},
            settings::drain_saves,
        };
        use bevy::prelude::*;
        let root = std::env::temp_dir().join(format!("leonie-read-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for backup in [false, true] {
            for (index, (bytes, problem)) in [
                (Some(FUTURE), Problem::Unsupported),
                (
                    Some(&br#"{"version":1024,"active":"new"}"#[..]),
                    Problem::Unsupported,
                ),
                (Some(BROKEN), Problem::Damaged),
                (Some(&br#"{"version":1}"#[..]), Problem::Damaged),
                (
                    Some(&br#"{"version":1,"sand":[{"cakes":[[2,1,1e100,0]]},{}]}"#[..]),
                    Problem::Damaged,
                ),
                (Some(&br#"{"version":1,"active":2}"#[..]), Problem::Damaged),
                (Some(&br#"{}"#[..]), Problem::Damaged),
                (None, Problem::Access),
            ]
            .into_iter()
            .enumerate()
            {
                let folder = root.join(format!("{backup}-{index}"));
                fs::create_dir(&folder).unwrap();
                let path = folder.join("settings.json");
                let bak = path.with_extension("bak");
                if let Some(data) = bytes {
                    fs::write(&path, data).unwrap();
                } else {
                    // A non-regular file is unreadable even for a privileged test runner.
                    fs::create_dir(&path).unwrap();
                }
                if backup {
                    fs::write(&bak, VALID).unwrap();
                }
                let p = Profiles::open(path.clone());
                let recover = backup && problem == Problem::Damaged;
                assert_eq!(
                    p.storage.blocked,
                    Some(if recover { Problem::Recovery } else { problem })
                );
                assert_eq!(p.resume().awake(), recover);
                assert!(p.notice().is_some());
                let mut app = App::new();
                app.insert_resource(p)
                    .init_resource::<Time<Real>>()
                    .init_resource::<Actions>()
                    .init_resource::<MouseInput>()
                    .init_resource::<Menu>()
                    .init_resource::<Journey>()
                    .init_resource::<ButtonInput<KeyCode>>()
                    .add_systems(PreUpdate, read_input)
                    .add_systems(Last, drain_saves);
                app.world_mut().resource_mut::<Menu>().open(Page::Options);
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::Enter);
                app.update();
                assert!(!app.world().resource::<Profiles>().aids().late);
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .reset_all();
                app.world_mut().write_message(AppExit::Success);
                app.update();
                assert!(!super::root(&path).exists());
                drop(app);
                if let Some(data) = bytes {
                    assert_eq!(fs::read(path).unwrap(), data);
                } else {
                    assert!(path.is_dir());
                }
                assert_eq!(contents(&bak).unwrap().as_deref(), backup.then_some(VALID));
            }
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn external_replacement_and_legacy_temp_survive() {
        let dir = std::env::temp_dir().join(format!("leonie-external-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.json");
        let temp = path.with_extension("tmp");
        let partial = include_bytes!("../../tests/fixtures/v1/recovery/interrupted.tmp");
        fs::write(&temp, partial).unwrap();
        let mut p = Profiles::open(path.clone());
        p.remember(Progress::Awake);
        p.storage.wait();
        let primary = root(&path).join("p01/current.json");
        let backup = primary.with_file_name("backup-1.json");
        let previous = fs::read(&backup).unwrap();
        let future = br#"{"version":4,"future":true}"#;
        fs::write(&primary, future).unwrap();
        p.preferences[0].tips = false;
        p.save();
        p.storage.wait();
        assert!(p.notice().is_some());
        drop(p);
        assert_eq!(fs::read(&primary).unwrap(), future);
        assert_eq!(fs::read(&backup).unwrap(), previous);
        assert_eq!(fs::read(&temp).unwrap(), partial);
        let fresh = Profiles::open(path);
        assert_eq!(fresh.storage.issues[0], Some(Problem::Unsupported));
        fs::remove_dir_all(dir).unwrap();
    }
    /// The version before the merge with the bathroom wrote this file. Everything in the
    /// new rooms stays where it is, and that version can still read what is saved here.
    #[test]
    fn things_in_the_new_rooms_survive_a_restart_as_v2() {
        let old = include_bytes!("../../tests/fixtures/v2/new-rooms.json");
        let dir = std::env::temp_dir().join(format!("leonie-rooms-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.json");
        let file = root(&path).join("p01/current.json");
        let p = Profiles::open(path.clone());
        p.storage.wait();
        drop(p);
        fs::write(&file, old).unwrap();
        let mut p = Profiles::open(path);
        assert_eq!(p.notice(), None);
        let mut game = p.resume();
        assert!(game.awake() && game.magic.hearts == 5 && game.lumies.saved == 1);
        let toy = |game: &crate::Journey, i: usize| game.friends.placed[i].unwrap();
        assert!(crate::home::parents(toy(&game, 3).xz()));
        assert!(crate::home::closet(toy(&game, 5).xz()));
        // Every part is still in its place, also the one on top of another.
        let Data::Player { bricks, .. } = Record::parse(Id::First, old).unwrap().data else {
            panic!("a player file");
        };
        assert!(bricks == Some(game.bricks.save(&game.friends)));
        // Another part in the bathroom, then the next start
        let read = |file: &Path| Record::parse(Id::First, &fs::read(file).unwrap()).unwrap();
        let before = serde_json::to_value(read(&file).data).unwrap();
        game.friends.placed[7] = Some(vec3(2., 0.01, 6.8));
        p.remember_bricks(&game);
        p.storage.wait();
        let saved = read(&file);
        assert_eq!(saved.version, 2);
        let mut after = serde_json::to_value(saved.data).unwrap();
        let toys = after["Player"]["bricks"]["toys"].as_array_mut().unwrap();
        assert_eq!(toys.pop().unwrap()[0], 7);
        assert_eq!(after, before);
        drop(p);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn bindings_survive_restart_and_only_custom_slots_use_v3() {
        use crate::bindings::Key;
        let dir = std::env::temp_dir().join(format!("leonie-bindings-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.json");
        let primary = root(&path).join("p01/current.json");
        let other = root(&path).join("p02/current.json");
        let mut p = Profiles::open(path.clone());
        let unchanged = fs::read(&other).unwrap();
        p.preferences[0].bindings.pad.swap(0, 2);
        p.preferences[0].bindings.keys[1] = Key::J;
        let custom = p.prefs();
        p.remember(Progress::Awake);
        p.storage.wait();
        drop(p);
        let mut p = Profiles::open(path.clone());
        assert_eq!(p.notice(), None);
        assert_eq!(p.prefs(), custom);
        assert_eq!(p.preferences[1], Default::default());
        let bytes = fs::read(&primary).unwrap();
        assert_eq!(Record::parse(Id::First, &bytes).unwrap().version, 3);
        let mut bad: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let keys = &mut bad["data"]["Player"]["preferences"]["bindings"]["keys"];
        keys[0] = keys[1].clone();
        assert_eq!(
            Record::parse(Id::First, &serde_json::to_vec(&bad).unwrap()).unwrap_err(),
            Problem::Damaged
        );
        p.preferences[0].bindings = Default::default();
        p.save();
        p.storage.wait();
        drop(p);
        let p = Profiles::open(path);
        assert_eq!(p.notice(), None);
        assert_eq!(p.prefs(), Default::default());
        assert!(p.resume().awake());
        assert_eq!(
            Record::parse(Id::First, &fs::read(primary).unwrap())
                .unwrap()
                .version,
            2
        );
        assert_eq!(fs::read(other).unwrap(), unchanged);
        drop(p);
        fs::remove_dir_all(dir).unwrap();
    }
}
