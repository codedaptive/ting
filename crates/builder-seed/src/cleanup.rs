use crate::ownership::{still_own, OwnFile};
use crate::seed::SeedFiles;
use crate::snapshot::side_file;
use crate::staging::is_dead_staging;
use ccsrv_lock::lockfile::is_process_alive;
use std::path::Path;

/// What `cleanup_plan` decided. The staged copy and its side files always go; these two are decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedCleanup {
    /// Remove the empty WAL the seed wrote beside the database path.
    pub remove_wal: bool,
    /// Remove the `.gitignore` the seed wrote into the target's data directory.
    pub remove_gitignore: bool,
}

/// The fork's `removeOwnFiles` (seed.ts:694-702): the staged copy, its side files and its staged sidecar copies
/// always go; the WAL and the `.gitignore` as `cleanup_plan` decides, `locked` saying whether this seed holds the
/// target's writer lock. The sidecar files this seed installed go only while no database is at the target path,
/// as the WAL: a database there was installed by another process, which relies on the sidecar beside it.
pub(crate) fn clean_up_seed_files(files: &mut SeedFiles, locked: bool) {
    files.cleaned = true;
    remove_staged(&files.staged);
    let wal = side_file(&files.db, "-wal");
    let gitignore = files.dir.join(".gitignore");
    let database_present = files.db.exists();
    let plan = cleanup_plan(
        database_present,
        locked,
        owned(files.wal.as_ref(), &wal),
        owned(files.gitignore.as_ref(), &gitignore),
    );
    if plan.remove_wal {
        let _ = std::fs::remove_file(wal);
    }
    if plan.remove_gitignore {
        let _ = std::fs::remove_file(gitignore);
    }
    if !database_present {
        for installed in files.installed_search.drain(..) {
            let _ = std::fs::remove_file(installed);
        }
    }
}

/// Whether the file at `path` is still the one this seed wrote (`written`; None when it wrote none).
fn owned(written: Option<&OwnFile>, path: &Path) -> bool {
    written.is_some_and(|written| still_own(written, OwnFile::read(path).as_ref()))
}

/// The fork's `removeOwnFiles` (seed.ts:694-702). Nothing goes once a database is at the path (`database_present`):
/// another process installed one, and it relies on both files. The WAL goes while it is still the seed's own
/// (`wal_own`). The `.gitignore` goes while it is still the seed's own and the seed holds the target's writer lock
/// (`holds_target_lock`): a process holding that lock may be installing an index that relies on it.
pub fn cleanup_plan(
    database_present: bool,
    holds_target_lock: bool,
    wal_own: bool,
    gitignore_own: bool,
) -> SeedCleanup {
    SeedCleanup {
        remove_wal: !database_present && wal_own,
        remove_gitignore: !database_present && holds_target_lock && gitignore_own,
    }
}

/// Remove each file in `dir` that `is_dead_staging` names for this process (the fork's `removeDeadSeedStaging`,
/// seed.ts:356-371). A directory that cannot be listed, or a file gone meanwhile, is left to the next seed.
pub(crate) fn remove_dead_staging(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name.to_str().is_some_and(|name| is_dead_staging(name, std::process::id(), &is_process_alive)) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Remove `staged` and its `-journal`, `-wal` and `-shm`, each if present, and every `<staged>-search*` in its
/// folder (`stage_search_sidecar`'s copies). They carry this process's pid and a random tag (`staging_name`), so
/// they are never another seeder's.
pub(crate) fn remove_staged(staged: &Path) {
    for suffix in ["", "-journal", "-wal", "-shm"] {
        let _ = std::fs::remove_file(side_file(staged, suffix));
    }
    let (Some(dir), Some(name)) = (staged.parent(), staged.file_name().and_then(|name| name.to_str())) else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let prefix = format!("{name}-search");
    for entry in entries.flatten() {
        if entry.file_name().to_str().is_some_and(|entry_name| entry_name.starts_with(&prefix)) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}
