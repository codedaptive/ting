//! `tear_down_root`: release, judge again under the record lock, and unregister one root judged gone (fork 4fdda779
//! teardown.ts `tearDown` and `isRecordedSeed`).
//! Proved by the zit_ tests in crates/tessera/tests/sync/builder_teardown.rs.

use std::io;
use std::path::Path;

use repo_state::Vcs;

use super::{
    judge_root, settle_project_if_unchanged, RecordSettlement, RegisteredProject, SettleOutcome, TeardownVerdict,
    PROJECT_FLAG_SEEDED,
};
use crate::folder::{index_folder, remove_ting_entries_in};
use crate::seed::read_seed_nonce;

/// The fork's `tearDown` for `rec`, the record as the sweep read it before judging the root. `release(root)` runs
/// first; its error is `Err("could not release <root>: <message>")` and nothing else happens. Then, under the
/// record lock and only while the record is still `rec`, the root is judged again: live with a common dir to take
/// updates the record, live or indeterminate keeps it, and gone removes the record and its layer record, after
/// deleting the root's index folder when the root is still a folder (lstat), the record is SEEDED, and the database
/// there holds the record's seed nonce. That index is the default folder's: a record carries no folder, so an index
/// seeded under a named folder is not removed here. True when this call unregistered the root. A failed settle or
/// deletion leaves the record and is `Err("could not tear down <root>: <error>")`, so the next sweep tries again.
pub fn tear_down_root(
    state_dir: &Path,
    vcs: &dyn Vcs,
    rec: &RegisteredProject,
    release: &dyn Fn(&str) -> Result<(), String>,
) -> Result<bool, String> {
    release(&rec.root).map_err(|message| format!("could not release {}: {message}", rec.root))?;
    let outcome = settle_project_if_unchanged(state_dir, rec, || settle_again(vcs, rec))
        .map_err(|error| format!("could not tear down {}: {error}", rec.root))?;
    Ok(outcome == SettleOutcome::Removed)
}

fn settle_again(vcs: &dyn Vcs, rec: &RegisteredProject) -> io::Result<RecordSettlement> {
    match judge_root(vcs, rec) {
        TeardownVerdict::Live { common_dir: Some(dir) } => Ok(RecordSettlement::UpdateCommonDir(dir)),
        TeardownVerdict::Live { common_dir: None } | TeardownVerdict::Indeterminate => Ok(RecordSettlement::Keep),
        TeardownVerdict::Gone => {
            let root = Path::new(&rec.root);
            if is_directory(root) && rec.flags & PROJECT_FLAG_SEEDED != 0 && is_recorded_seed(rec, root) {
                remove_ting_entries_in(root, index_folder(None).as_deref())?;
            }
            Ok(RecordSettlement::Remove)
        }
    }
}

/// The fork's `isRecordedSeed`: the record carries a seed nonce and the root's database in the default folder holds
/// the same one.
fn is_recorded_seed(rec: &RegisteredProject, root: &Path) -> bool {
    rec.seed_nonce.as_ref().is_some_and(|nonce| read_seed_nonce(root, None).as_ref() == Some(nonce))
}

/// The root itself is a folder, not a link to one (lstat).
fn is_directory(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
}
