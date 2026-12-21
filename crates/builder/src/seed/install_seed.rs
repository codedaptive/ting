//! `install_seed`: put the staged copy at the target's database path, under the target's writer lock.

use std::io::ErrorKind;
use std::path::Path;

use ::search::search::corpus::search_sidecar_path;
use host_lock::writer::WRITER_LOCK_FILE;

use super::clean_up_seed_files::clean_up_seed_files;
use super::restamp_seed_sidecar::restamp_seed_sidecar;
use super::seed_files::SeedFiles;
use super::side_file::side_file;
use super::take_writer_lock::take_writer_lock;
use super::write_target_gitignore::write_target_gitignore;
use super::{stamp_seed_nonce, OwnFile, SeedError};
use crate::folder::release_writer_lock_in;

/// SQLite's side files of a database.
const SIDE_SUFFIXES: [&str; 3] = ["-wal", "-shm", "-journal"];

/// Take the target's `writer.pid` in `folder` (`TargetLocked` when another holder keeps it), install, and return the
/// nonce (the fork's seedFromSibling, seed.ts:714-742). A failed install cleans up while still holding the lock.
pub(super) fn install_seed(files: &mut SeedFiles, folder: Option<&str>) -> Result<String, SeedError> {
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

fn link_into_place(files: &mut SeedFiles) -> Result<String, SeedError> {
    if files.db.exists() {
        return Err(SeedError::TargetTaken(files.target.clone()));
    }
    if let Some(own) = write_target_gitignore(&files.dir)? {
        files.gitignore = Some(own);
    }
    let nonce = stamp_seed_nonce(&files.staged)?;
    for suffix in SIDE_SUFFIXES {
        remove_if_present(&side_file(&files.db, suffix))?;
    }
    install_sidecar(files)?;
    restamp_seed_sidecar(files);
    let wal = side_file(&files.db, "-wal");
    std::fs::OpenOptions::new().write(true).create_new(true).open(&wal)?;
    files.wal = OwnFile::read(&wal);
    match std::fs::hard_link(&files.staged, &files.db) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            return Err(SeedError::TargetTaken(files.target.clone()));
        }
        Err(_) => std::fs::rename(&files.staged, &files.db)?,
    }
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
