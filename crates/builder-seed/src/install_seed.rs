use crate::cleanup::clean_up_seed_files;
use crate::error::SeedError;
use crate::locks::take_writer_lock;
use crate::nonce::stamp_seed_nonce;
use crate::ownership::OwnFile;
use crate::seed::{write_target_gitignore, SeedFiles};
use crate::snapshot::side_file;
use builder_folder::release_writer_lock_in;
use host_lock::writer::WRITER_LOCK_FILE;
use search::search::corpus::search_sidecar_path;
use std::io::ErrorKind;
use std::path::Path;

/// SQLite's side files of a database.
const SIDE_SUFFIXES: [&str; 3] = ["-wal", "-shm", "-journal"];

/// Take the target's `writer.pid` in `folder` (`TargetLocked` when another holder keeps it), install, and return the
/// nonce (the fork's seedFromSibling, seed.ts:714-742). A failed install cleans up while still holding the lock.
pub(crate) fn install_seed(files: &mut SeedFiles, folder: Option<&str>) -> Result<String, SeedError> {
    if !take_writer_lock(&files.target, folder)? {
        return Err(SeedError::TargetLocked(files.target.clone()));
    }
    let installed = link_into_place(files);
    if installed.is_err() {
        clean_up_seed_files(files, true);
    }
    release_writer_lock_in(&files.target, folder, WRITER_LOCK_FILE);
    installed
}

/// Under the lock: never over a database, so two seeders of one worktree cannot both install and a reader never
/// sees a half-written file. The sidecar goes in before the database, so a reader that sees the database sees the
/// whole sidecar beside it.
fn link_into_place(files: &mut SeedFiles) -> Result<String, SeedError> {
    if files.db.exists() {
        return Err(SeedError::TargetTaken(files.target.clone()));
    }
    // Another seed's cleanup may have removed the `.gitignore` this one relied on.
    if let Some(own) = write_target_gitignore(&files.dir)? {
        files.gitignore = Some(own);
    }
    let nonce = stamp_seed_nonce(&files.staged)?;
    // No database yet, so any WAL, shm or journal here is left from an earlier one; SQLite would replay a stale WAL
    // into the new file.
    for suffix in SIDE_SUFFIXES {
        remove_if_present(&side_file(&files.db, suffix))?;
    }
    install_sidecar(files)?;
    let wal = side_file(&files.db, "-wal");
    std::fs::OpenOptions::new().write(true).create_new(true).open(&wal)?;
    files.wal = OwnFile::read(&wal);
    match std::fs::hard_link(&files.staged, &files.db) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            return Err(SeedError::TargetTaken(files.target.clone()));
        }
        // No hard links on this filesystem: the lock and the check above stand in for link's no-replace.
        Err(_) => std::fs::rename(&files.staged, &files.db)?,
    }
    // One name only: a database with a second link reads as shared to the copied-lock checks (`IndexIdentity`).
    let _ = std::fs::remove_file(&files.staged);
    Ok(nonce)
}

/// Remove every sidecar file an earlier index left in the target (each `.db` named from the sidecar's stem, and its
/// side files: a stale one would be read, or replayed, beside the new database), then link each staged sidecar copy
/// to its name, recording it in `installed_search`, and drop the staged name.
fn install_sidecar(files: &mut SeedFiles) -> Result<(), SeedError> {
    let sidecar = search_sidecar_path(&files.db);
    if let Some(stem) = sidecar.file_stem().and_then(|stem| stem.to_str()) {
        for entry in std::fs::read_dir(&files.dir)? {
            let path = entry?.path();
            let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
            let main = SIDE_SUFFIXES.iter().find_map(|suffix| name.strip_suffix(suffix)).unwrap_or(name);
            if name.starts_with(stem) && main.ends_with(".db") {
                remove_if_present(&path)?;
            }
        }
    }
    for (staged, name) in &files.staged_search {
        let installed = files.dir.join(name);
        match std::fs::hard_link(staged, &installed) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::AlreadyExists => return Err(error.into()),
            Err(_) => std::fs::rename(staged, &installed)?,
        }
        files.installed_search.push(installed);
        let _ = std::fs::remove_file(staged);
    }
    Ok(())
}

/// Remove `path`; absent is fine.
fn remove_if_present(path: &Path) -> Result<(), SeedError> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}
