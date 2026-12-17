use crate::{newly_credited, Credits};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const CURRENT: &str = "savings.jsonl";
const PREVIOUS: &str = "savings.jsonl.1";
const LOG_BYTES: u64 = 16 * 1024 * 1024;
const MAX_AGE: Duration = Duration::from_secs(30 * 24 * 3600);
static LOG: Mutex<()> = Mutex::new(());

fn linked(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    meta.is_symlink()
}

fn open(path: &Path, read: bool, append: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let file = options.read(read).append(append).create(append).open(path)?;
    let meta = file.metadata()?;
    if linked(&meta) || !meta.is_file() {
        return Err(io::Error::other("invalid savings file"));
    }
    Ok(file)
}

pub(super) fn append(state: &Path, line: &[u8]) -> io::Result<()> {
    let _guard = LOG.lock().unwrap_or_else(|e| e.into_inner());
    fs::create_dir_all(state)?;
    let path = state.join(CURRENT);
    let mut log = open(&path, false, true)?;
    if log.metadata()?.len() + line.len() as u64 > LOG_BYTES {
        drop(log);
        fs::rename(&path, state.join(PREVIOUS))?;
        log = open(&path, false, true)?;
    }
    log.write_all(line)
}

fn stale(meta: &fs::Metadata) -> bool {
    meta.modified().ok().and_then(|m| m.elapsed().ok()).is_some_and(|age| age > MAX_AGE)
}

fn expire(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|s| s != "keys") {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_file() && !linked(&meta) && stale(&meta) {
            let Ok(file) = open(&path, true, true) else { continue };
            if file.try_lock().is_ok() && file.metadata().is_ok_and(|m| stale(&m)) {
                let _ = fs::remove_file(path);
            }
        }
    }
}

fn keys(dir: &Path, key: &str) -> io::Result<File> {
    fs::create_dir_all(dir)?;
    if linked(&dir.symlink_metadata()?) {
        return Err(io::Error::other("linked session directory"));
    }
    let file = open(&dir.join(format!("{key}.keys")), true, true)?;
    file.lock()?;
    if stale(&file.metadata()?) {
        file.set_len(0)?;
    }
    Ok(file)
}

pub(super) fn credit(state: &Path, key: &str, files: &[(String, String)]) -> Vec<String> {
    if files.is_empty() {
        return vec![];
    }
    let dir = state.join("sessions");
    let mut seen = Credits::new();
    let Ok(mut file) = keys(&dir, key) else { return newly_credited(&mut seen, files) };
    if file.metadata().is_ok_and(|m| m.len() == 0) {
        expire(&dir);
    }
    for line in BufReader::new(&file).lines().map_while(Result::ok) {
        if let Ok(pair) = serde_json::from_str::<(String, String)>(&line) {
            seen.insert(pair);
        }
    }
    let mut paths = Vec::new();
    for pair in files {
        if seen.insert(pair.clone()) {
            paths.push(pair.0.clone());
            let _ = writeln!(file, "{}", serde_json::json!(pair));
        }
    }
    paths
}

/// Open both generations without creating state or following links.
pub(super) fn records(state: &Path, mut visit: impl FnMut(super::Record)) -> io::Result<()> {
    let mut generations = Vec::new();
    let guard = LOG.lock().unwrap_or_else(|e| e.into_inner());
    for name in [PREVIOUS, CURRENT] {
        let file = match open(&state.join(name), true, false) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        let len = file.metadata()?.len();
        generations.push(file.take(len));
    }
    // Keep a fixed view of each generation without holding the writer lock across callbacks.
    drop(guard);
    for file in generations {
        for line in BufReader::new(file).split(b'\n') {
            if let Ok(record) = serde_json::from_slice(&line?) {
                visit(record);
            }
        }
    }
    Ok(())
}
