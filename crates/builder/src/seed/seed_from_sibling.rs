use std::io::ErrorKind;
use std::path::Path;

use host_lock::writer::WRITER_LOCK_FILE;
use store::location::{database_path_in, index_dir_in, is_initialized_in};
use store::Store;

use super::clean_up_seed_files::clean_up_seed_files;
use super::fenced_snapshot::fenced_snapshot;
use super::fill_staged_search_counts::fill_staged_search_counts;
use super::install_seed::install_seed;
use super::random_bytes::random_bytes;
use super::remove_dead_staging::remove_dead_staging;
use super::remove_staged::remove_staged;
use super::seed_files::SeedFiles;
use super::take_writer_lock::try_writer_lock_once;
use super::write_target_gitignore::write_target_gitignore;
use super::{nonce_hex, staging_name, SeedError, SeedResult};
use crate::folder::{index_folder, release_writer_lock_in};

pub fn seed_from_sibling(
    target: &Path,
    source: &Path,
    source_store: Option<&Store>,
    folder: Option<&str>,
) -> Result<SeedResult, SeedError> {
    seed_until_cancelled(target, source, source_store, folder, &|| Ok(()), &|| {})
}

pub(crate) fn seed_until_cancelled(
    target: &Path,
    source: &Path,
    source_store: Option<&Store>,
    folder: Option<&str>,
    check: &dyn Fn() -> Result<(), SeedError>,
    on_writer: &dyn Fn(),
) -> Result<SeedResult, SeedError> {
    let data_folder = index_folder(folder);
    let data_folder = data_folder.as_deref();
    let source_db = database_path_in(source, data_folder);
    if !source_db.is_file() {
        return Err(SeedError::NoSourceIndex(source.to_path_buf()));
    }
    if is_initialized_in(target, data_folder) {
        return Err(SeedError::TargetTaken(target.to_path_buf()));
    }
    let tag = nonce_hex(&random_bytes::<4>()?);
    let dir = index_dir_in(target, data_folder);

    let created = match std::fs::create_dir(&dir) {
        Ok(()) => true,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => false,
        Err(error) => return Err(error.into()),
    };
    let mut files = SeedFiles {
        target: target.to_path_buf(),
        staged: dir.join(staging_name(std::process::id(), &tag)),
        db: database_path_in(target, data_folder),
        dir,
        gitignore: None,
        wal: None,
        counts_filled: None,
        staged_search: Vec::new(),
        installed_search: Vec::new(),
        cleaned: false,
    };
    let seeded = copy_and_install(&mut files, &source_db, source, source_store, folder, check, on_writer);
    if seeded.is_ok() {
        remove_staged(&files.staged);
        return seeded;
    }
    if !files.cleaned {
        clean_up_before_install(&mut files, folder);
    }
    if created {

        let _ = std::fs::remove_dir(&files.dir);
    }
    seeded
}

fn copy_and_install(
    files: &mut SeedFiles,
    source_db: &Path,
    source: &Path,
    source_store: Option<&Store>,
    folder: Option<&str>,
    check: &dyn Fn() -> Result<(), SeedError>,
    on_writer: &dyn Fn(),
) -> Result<SeedResult, SeedError> {
    remove_dead_staging(&files.dir);

    files.gitignore = write_target_gitignore(&files.dir)?;
    let (method, staged_search) = fenced_snapshot(source, folder, source_db, &files.staged, source_store, check)?;
    files.staged_search = staged_search;
    check()?;
    files.counts_filled = fill_staged_search_counts(&files.staged)?;
    check()?;
    let nonce = install_seed(files, folder, on_writer)?;
    Ok(SeedResult { method, nonce })
}

fn clean_up_before_install(files: &mut SeedFiles, folder: Option<&str>) {
    let locked = matches!(try_writer_lock_once(&files.target, folder), Some(Ok(())));
    clean_up_seed_files(files, locked);
    if locked {
        release_writer_lock_in(&files.target, folder, WRITER_LOCK_FILE);
    }
}
