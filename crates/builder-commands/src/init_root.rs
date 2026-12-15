use crate::await_explicit_build::await_explicit_build;
use crate::claim::{claim_init_root, take_writer_in, InitClaim};
use crate::init_wait::{await_init, init_initialized};
use builder_folder::{index_folder, release_writer_lock_in};
use builder_holds::{HoldKey, ServiceShared};
use builder_protocol::{InitAnswer, REBUILD_IN_PROGRESS_MESSAGE};
use host_lock::writer::WRITER_LOCK_FILE;
use index_project::discard_project_index;
use shared_paths::canonical_path;
use std::io::ErrorKind;
use std::path::Path;
use store_location::{create_directory_in, database_path_in, has_schemaless_db_in};
use watch_sync_errors::WatchSyncError;

/// Builds the index of `root` (canonical) in the index folder `folder` (None: the default folder; the key, the lock
/// files, the data folder and the build below are all that folder's) and answers `Built` with the build's answer,
/// whether or not the build succeeded, and `schemaless_rebuilt` from `ready_root`, or `AlreadyInitialized` when the
/// root has an index: that is checked first, so an indexed root is never put into `building` and an `ensure`
/// meanwhile answers as for any indexed root. Otherwise the root is claimed (`claim_init_root`), so from then on no
/// `ensure` can queue a cold build of it. A root whose work is under way here (`building`) is waited for
/// (`await_init`, which pushes an explicit build's progress from then on to request `request`) and then answered
/// by whether it has an index. A root another process's rebuild holds is
/// `LockUnavailable` with `REBUILD_IN_PROGRESS_MESSAGE`.
/// Right after the claim, before anything in the data folder is read or changed, `writer.pid` is taken
/// (`take_writer_in`, mode `init`; taking it makes the data folder when there is none), so the discard of a database
/// left without its schema happens under it. A live writer of another process refuses `init` with nothing touched:
/// its refusal (`LockUnavailable`) is the answer, and the key leaves `building` and that is announced. Then the
/// claimed root is readied (`ready_root`); any answer it gives frees `writer.pid` (when it is this process's), takes
/// the key out of `building` and announces it. Then the build is an explicit one (`await_explicit_build`) with the key
/// already in `building` and `writer.pid` already this process's: it holds it through the build and the `errors.log`
/// step, and frees it, and pushes the build's kept progress reports to request `request` while it runs. An answer
/// given before a build is waited for pushes no progress. No cold-build admission runs, as the builder takes any root
/// it is asked for (spec rule 40), the server having refused an unsafe root before asking unless `--force` overrode
/// it (cli-index run_init.rs:37, as the fork does). The root is not held afterwards; the next `ensure` holds it.
pub fn init_root(
    shared: &ServiceShared,
    root: &str,
    folder: Option<&str>,
    request: u64,
) -> Result<InitAnswer<resolve_store_results::StoreResolution>, WatchSyncError> {
    let root = canonical_path(Path::new(root));
    let key = HoldKey::of(&root, folder);
    if init_initialized(&root, &key) {
        return Ok(InitAnswer::AlreadyInitialized { root: key.root });
    }
    match claim_init_root(shared, &root, &key) {
        InitClaim::UnderWay => return await_init(shared, shared.lock(), &root, key, request),
        InitClaim::RebuildHeld => return Err(WatchSyncError::LockUnavailable(REBUILD_IN_PROGRESS_MESSAGE.into())),
        InitClaim::Claimed => {}
    }
    if let Err(refusal) = take_writer_in(&root, key.folder.as_deref(), "init") {
        return unclaim(shared, &key, Err(refusal));
    }
    let schemaless_rebuilt = match ready_root(shared, &root, &key) {
        Ok(discarded) => discarded,
        Err(answer) => {
            release_writer_lock_in(&root, key.folder.as_deref(), WRITER_LOCK_FILE);
            return unclaim(shared, &key, answer);
        }
    };
    let result = await_explicit_build(shared, &root, key, false, false, request)?;
    Ok(InitAnswer::Built { build: result, schemaless_rebuilt })
}

/// Takes the claimed `key` out of `building`, announces it, and answers `answer`.
fn unclaim(
    shared: &ServiceShared,
    key: &HoldKey,
    answer: Result<InitAnswer<resolve_store_results::StoreResolution>, WatchSyncError>,
) -> Result<InitAnswer<resolve_store_results::StoreResolution>, WatchSyncError> {
    shared.lock().building.remove(key);
    shared.notify();
    answer
}

/// Readies the claimed `root` (its key `key`, whose folder every path below is in), with its `writer.pid` held, for
/// its build, answering whether it discarded a database file left without its schema (`init_root`'s
/// `schemaless_rebuilt`), or gives the answer `init` ends with instead (`Err`):
/// `AlreadyInitialized` when the root has an index (checked again under the claim, for one made meanwhile). A
/// database file that is neither an index nor left without its schema (`has_schemaless_db`: zero-length or no
/// schema) is `Failed`, naming its path, with nothing touched: no folder made (the file's folder is there already),
/// nothing discarded. Otherwise the data folder and its gitignore are made (`create_directory_in`, whose
/// `AlreadyExists` for an index made meanwhile is `AlreadyInitialized` too; the folder itself may already be there,
/// made by taking `writer.pid`), and a database file left without its schema (by an interrupted init) is discarded, so
/// the root builds as a new one. Unlike the fork, which adds its schema in place, this deletes and rebuilds the file,
/// because the Kit's open keeps a table already there under one of our names without checking its layout
/// (persistence_kit sqlite.rs:660-661, 2090-2104). The fork's warning line is kept (4fdda779
/// src/bin/codegraph.ts:771-773); its probe is src/directory.ts:221-229. That discard is
/// init's own, not `--force`'s: docs/SPEC-ting-server.md rule 40 has `--force` discard
/// nothing. A failed make or discard is `Failed`.
fn ready_root(shared: &ServiceShared, root: &Path, key: &HoldKey) -> Result<bool, Result<InitAnswer<resolve_store_results::StoreResolution>, WatchSyncError>> {
    let already = || Err(Ok(InitAnswer::AlreadyInitialized { root: key.root.clone() }));
    if init_initialized(root, key) {
        return already();
    }
    let data_folder = index_folder(key.folder.as_deref());
    let data_folder = data_folder.as_deref();
    let db_path = database_path_in(root, data_folder);
    if db_path.is_file() && !has_schemaless_db_in(root, data_folder) {
        if init_initialized(root, key) {
            return already();
        }
        return Err(Err(WatchSyncError::Failed(format!(
            "{} is not a Ting index; init left it untouched",
            db_path.display()
        ))));
    }
    let key = &key.root;
    match create_directory_in(root, data_folder) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return already(),
        Err(e) => return Err(Err(WatchSyncError::Failed(format!("could not create the index folder of {key}: {e}")))),
        Ok(()) => {}
    }
    if !db_path.is_file() {
        return Ok(false);
    }
    match discard_project_index(&db_path) {
        Ok(Some(warning)) => shared.log(&format!("{key}: {warning}")),
        Ok(None) => {}
        Err(e) => return Err(Err(WatchSyncError::Failed(format!("could not discard the database of {key}: {e}")))),
    }
    Ok(true)
}
