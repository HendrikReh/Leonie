use std::{
    env, fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

// The app for download knows no checkout, so it refuses LEONIE_DATA_DIR and contains
// no path of the Mac it was built on. Its tests start it with a HOME of their own.
const CHECKOUT: &str = if option_env!("LEONIE_PACKAGE").is_some() {
    ""
} else {
    env!("CARGO_MANIFEST_DIR")
};

fn refused() -> io::Error {
    io::Error::other("Bitte einen eigenen, sicheren Testordner unter target verwenden.")
}

// The family directory may not exist yet, or some of its parents may be aliases.
fn resolved(path: &Path) -> io::Result<PathBuf> {
    match path.canonicalize() {
        Ok(real) => Ok(real),
        Err(e) if e.kind() == io::ErrorKind::NotFound && !path.is_symlink() => {
            Ok(resolved(path.parent().ok_or_else(refused)?)?
                .join(path.file_name().ok_or_else(refused)?))
        }
        Err(e) => Err(e),
    }
}

pub(super) fn directory() -> io::Result<PathBuf> {
    let home = env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(refused)?;
    let family = home.join("Library/Application Support/Leonie/Prototype-0.1");
    let requested = env::var_os("LEONIE_DATA_DIR");
    if !cfg!(any(feature = "playtest", feature = "content-dev")) && requested.is_none() {
        return Ok(family);
    }
    let family = resolved(&family)?;
    let target = Path::new(CHECKOUT).canonicalize()?.join("target");
    let path = if let Some(dir) = requested {
        PathBuf::from(dir).canonicalize()?
    } else {
        let root = target.join("playtest");
        if resolved(&root)? != root || root.starts_with(&family) {
            return Err(refused());
        }
        fs::create_dir_all(&root)?;
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_err(io::Error::other)?;
        let dir = root.join(format!("run.{}-{}", std::process::id(), stamp.as_nanos()));
        fs::create_dir(&dir)?;
        dir
    };
    let allowed = [
        "playtest",
        "interactive",
        "benchmark",
        "reports",
        "fixtures",
    ]
    .iter()
    .map(|name| target.join(name))
    .any(|base| path != base && path.starts_with(base));
    if !allowed || path.starts_with(&family) || family.starts_with(&path) || path.to_str().is_none()
    {
        return Err(refused());
    }
    for entry in fs::read_dir(&path)? {
        let entry = entry?;
        if entry.file_type()?.is_symlink()
            || entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case("Stimmen")
        {
            return Err(refused());
        }
        #[cfg(unix)]
        if entry.file_type()?.is_file()
            && std::os::unix::fs::MetadataExt::nlink(&entry.metadata()?) > 1
        {
            return Err(refused());
        }
    }
    if let Ok(area) = env::var("LEONIE_RUNDEN_TEST")
        && !matches!(area.as_str(), "room" | "home" | "garden" | "house")
    {
        return Err(refused());
    }
    if let Ok(views) = env::var("LEONIE_VIEWS")
        && views
            .split(';')
            .any(|view| view.split('@').next().unwrap_or("").contains('/'))
    {
        return Err(refused());
    }
    println!("Testordner: {}", path.display());
    Ok(path)
}
