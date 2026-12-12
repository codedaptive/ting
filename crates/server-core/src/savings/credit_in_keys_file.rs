use super::safe_session_key;
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

static KEYS_FILES: Mutex<()> = Mutex::new(());

pub fn credit_in_keys_file(state_dir: &Path, key: &str, files: &[(String, String)]) -> Vec<String> {
    let sessions = state_dir.join("sessions");
    let path = sessions.join(format!("{key}.keys"));
    let all = || files.iter().map(|pair| pair.0.clone()).collect();
    if safe_session_key(key).is_none() || sessions.is_symlink() {
        return all();
    }
    let _held = KEYS_FILES.lock().unwrap_or_else(|error| error.into_inner());
    let previous = match path.symlink_metadata() {
        Ok(meta) if meta.is_file() => match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(_) => return all(),
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let mut builder = fs::DirBuilder::new();
            #[cfg(unix)]
            std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
            let _ = builder.recursive(true).create(&sessions);
            prune_keys(&sessions);
            String::new()
        }
        _ => return all(),
    };
    let mut known: HashSet<_> = previous.lines().filter_map(|line| line.split_once(' ')).collect();
    let mut credited = Vec::new();
    let mut additions = String::new();
    for (path, hash) in files {
        if known.insert((hash.as_str(), path.as_str())) {
            credited.push(path.clone());
            additions.push_str(&format!("{hash} {path}\n"));
        }
    }
    if !additions.is_empty() {
        let mut options = OpenOptions::new();
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let _ = options.append(true).create(true).open(path)
            .and_then(|mut file| file.write_all(additions.as_bytes()));
    }
    credited
}

fn prune_keys(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if !entry.file_name().to_string_lossy().ends_with(".keys") {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let age = meta.modified().ok().and_then(|time| time.elapsed().ok());
        if meta.is_file() && age.is_some_and(|d| d > Duration::from_secs(30 * 86400)) {
            let _ = fs::remove_file(path);
        }
    }
}
