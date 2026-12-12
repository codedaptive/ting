//! `seed_from_sibling`: copy a sibling worktree's index into a worktree that has none.

use std::io::ErrorKind;
use std::path::Path;

use host_lock::writer::WRITER_LOCK_FILE;
use store::location::{database_path_in, index_dir_in, is_initialized_in};
use store::Store;

use super::clean_up_seed_files::clean_up_seed_files;
use super::fenced_snapshot::fenced_snapshot;
use super::install_seed::install_seed;
use super::random_bytes::random_bytes;
use super::remove_dead_staging::remove_dead_staging;
use super::remove_staged::remove_staged;
use super::seed_files::SeedFiles;
use super::take_writer_lock::try_writer_lock_once;
use super::{nonce_hex, staging_name, OwnFile, SeedError, SeedResult};
use crate::folder::{index_folder, release_writer_lock_in};

/// Copy `source`'s index in `folder` into `target`'s index in the same folder (both worktree roots; SPEC rule 39: a
/// source with no index in that folder has none, never its index under another name) and say how, with the seed
/// nonce stamped into it (the fork's `seedFromSibling`, seed.ts:632-770). `folder` None is the default folder
/// (`index_folder`), and every lock the seed takes is that folder's. `source_store` is this builder's open writer on
/// the source when it holds the source's `writer.pid`; without it the seed takes that lock itself
/// (`fenced_snapshot`). `ccting.db` is copied, and the search sidecar's files with it from the same fenced snapshot
/// when none of them may be torn (`stage_search_sidecar`); otherwise the target gets no sidecar and its first open
/// rebuilds one. The target ends with those files, an empty WAL and a `.gitignore` (one already there, else the
/// standard one).
///
/// The copy is staged under `staging_name`, and installed under the target's `writer.pid`, never over a database
/// (`install_seed`). Staged copies a killed seeder left are removed first. Fails when the source has no database
/// (`NoSourceIndex`), the target has or gains an index (`TargetTaken`), the target's lock stays held
/// (`TargetLocked`), the source cannot be fenced (`SourceBusy`), or a file or store step fails.
///
/// A failed seed removes what it made and nothing else (`clean_up_seed_files`), under the target's lock: the one
/// the install held, or, for a seed that failed before it, the lock taken once more (one try; held elsewhere, the
/// `.gitignore` stays). Last, the data directory, if this seed created it and nothing else is left in it.
///
/// Must run as a builder job on the job runner, with `target` as the job's root and `source` in its `also_roots`.
/// The runner is the only thread of the builder that takes `writer.pid` (`open_job`), so the seed's read-then-try
/// of either lock (`try_writer_lock_once`) cannot race another take in this process. With `source_store` Some, the
/// caller keeps its hold on the source owned for the whole call, so its release and stop must wait for this job.
pub fn seed_from_sibling(
    target: &Path,
    source: &Path,
    source_store: Option<&Store>,
    folder: Option<&str>,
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
    // A plain (non-recursive) create fails with AlreadyExists when anyone else made it, so the answer holds even
    // against a concurrent seed.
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
        staged_search: Vec::new(),
        installed_search: Vec::new(),
        cleaned: false,
    };
    let seeded = copy_and_install(&mut files, &source_db, source, source_store, folder);
    if seeded.is_ok() {
        remove_staged(&files.staged);
        return seeded;
    }
    if !files.cleaned {
        clean_up_before_install(&mut files, folder);
    }
    if created {
        // Only an empty directory goes: anything another process put there stays.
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
) -> Result<SeedResult, SeedError> {
    remove_dead_staging(&files.dir);
    if crate::folder::write_target_gitignore(&files.dir)? {
        files.gitignore = OwnFile::read(&files.dir.join(".gitignore"));
    }
    let (method, staged_search) = fenced_snapshot(source, folder, source_db, &files.staged, source_store)?;
    files.staged_search = staged_search;
    let nonce = install_seed(files, folder)?;
    Ok(SeedResult { method, nonce })
}

/// A seed that failed before the install's lock takes the target's lock once for its cleanup (seed.ts:749-763):
/// held by another holder (this process's own hold included, `own_lock_verdict`), that holder may be installing an
/// index relying on the `.gitignore`, so it stays, and the seed releases no lock it did not take.
fn clean_up_before_install(files: &mut SeedFiles, folder: Option<&str>) {
    let locked = matches!(try_writer_lock_once(&files.target, folder), Some(Ok(())));
    clean_up_seed_files(files, locked);
    if locked {
        release_writer_lock_in(&files.target, folder, WRITER_LOCK_FILE);
    }
}
