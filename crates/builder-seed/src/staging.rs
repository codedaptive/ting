use crate::locks::wal_verdict;
use crate::snapshot::{clone_or_copy, side_file, wal_len};
use search::search::corpus::search_sidecar_path;
use std::path::{Path, PathBuf};
use store::location::DATABASE_FILENAME;

/// `ccting.db.seed-<pid>-<tag>.tmp` (the fork's `codegraph.db.seed-<pid>-<hex>.tmp`, seed.ts:684): the seeding
/// process's id, so a later seed can tell a dead seeder's copy from a live one's, and a random hex `tag` (4 random
/// bytes), so two seeds in one process share a name only by chance.
pub fn staging_name(pid: u32, tag: &str) -> String {
    format!("{DATABASE_FILENAME}.seed-{pid}-{tag}.tmp")
}

/// The staged copy itself (no suffix) and SQLite's side files of it.
const STAGING_SUFFIXES: [&str; 4] = ["", "-journal", "-wal", "-shm"];

/// The pid in a name `staging_name` makes, in one of its SQLite side files (`-journal`, `-wal`, `-shm`), or in one
/// of its staged sidecar copies (`-search` and the rest of a sidecar file's name, ending `.db`:
/// `stage_search_sidecar`); None for any other name, a tag that is not lowercase hex, or a pid that is not a `u32`
/// (the fork's `SEED_STAGING_NAME`, seed.ts:353).
pub fn staging_pid(name: &str) -> Option<u32> {
    let rest = name.strip_prefix(DATABASE_FILENAME)?.strip_prefix(".seed-")?;
    let (pid, rest) = rest.split_once('-')?;
    let (tag, suffix) = rest.split_once(".tmp")?;
    let hex_tag = !tag.is_empty() && tag.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    let digits = !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit());
    let sidecar = suffix.strip_prefix("-search").is_some_and(|rest| rest.ends_with(".db"));
    if !hex_tag || !digits || !(STAGING_SUFFIXES.contains(&suffix) || sidecar) {
        return None;
    }
    pid.parse().ok()
}

/// True when `name` is a staging file (`staging_pid`) whose seeder is neither this process (`own_pid`) nor alive.
/// A copy whose seeder lives may be in progress and is kept (the fork's `removeDeadSeedStaging`, seed.ts:356-371).
/// Pid 0 is never taken as dead (the fork removes it): no seeder runs as it, so the name is not one a seed made.
pub fn is_dead_staging(name: &str, own_pid: u32, alive: &dyn Fn(u32) -> bool) -> bool {
    staging_pid(name).is_some_and(|pid| pid != 0 && pid != own_pid && !alive(pid))
}

/// Copy each file of the search sidecar beside `source_db` (every `.db` in its folder whose name starts with the
/// sidecar's stem: `search_sidecar_path`'s file, its delta and its base generations) to `<staged>-search<rest>`,
/// where the source is named `<stem><rest>`, and return each copy with the file name it is installed under. Called
/// inside the fence right after the database's copy, so the sidecar is the same snapshot.
///
/// All or nothing: a file whose `-wal` is not absent or empty before and after its copy (`wal_verdict`), or whose
/// copy fails, may be torn, so every copy staged so far is removed and nothing is returned. The seed then goes on
/// without a sidecar, which the target's first open rebuilds. This is what refuses an in-process source whose live
/// search writer holds WAL frames. No sidecar at the source stages nothing.
pub(crate) fn stage_search_sidecar(source_db: &Path, staged: &Path) -> Vec<(PathBuf, String)> {
    let sidecar = search_sidecar_path(source_db);
    let Some(stem) = sidecar.file_stem().and_then(|stem| stem.to_str()) else {
        return Vec::new();
    };
    let mut copies: Vec<(PathBuf, String)> = Vec::new();
    for name in sidecar_files(source_db, stem) {
        let source = source_db.with_file_name(&name);
        let copy = side_file(staged, &format!("-search{}", &name[stem.len()..]));
        let before = wal_len(&source);
        let copied = clone_or_copy(&source, &copy).is_ok();
        copies.push((copy, name));
        if !copied || wal_verdict(before, wal_len(&source)).is_err() {
            for (copy, _) in &copies {
                let _ = std::fs::remove_file(copy);
            }
            return Vec::new();
        }
    }
    copies
}

/// The names of the sidecar's database files in `db`'s folder, sorted; their `-wal`, `-shm` and `-journal` do not
/// end in `.db`. An unreadable folder has none.
fn sidecar_files(db: &Path, stem: &str) -> Vec<String> {
    let Some(Ok(entries)) = db.parent().map(std::fs::read_dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.starts_with(stem) && name.ends_with(".db"))
        .collect();
    names.sort();
    names
}
