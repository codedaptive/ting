use crate::judge::{judge_root, TeardownVerdict};
use crate::merge::PROJECT_FLAG_SEEDED;
use crate::records::{list_registered_projects, RegisteredProject};
use crate::settle::{settle_project_if_unchanged, RecordSettlement, SettleOutcome};
use builder_folder::index_folder;
use builder_seed::read_seed_nonce;
use repo_state::Vcs;
use std::io;
use std::path::Path;
use store::location::remove_directory_in;

/// The roots one `sweep_worktrees` unregistered, and one message per root whose teardown or common-dir update
/// failed (that root stays registered for the next sweep).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SweepReport {
    /// The canonical roots this sweep unregistered, in registry order.
    pub torn: Vec<String>,
    /// One message per root whose teardown or common-dir update failed.
    pub failures: Vec<String>,
}

/// The fork's `sweepWorktrees`: each registered root in turn is judged; a gone one is torn down (`tear_down_root`,
/// with `release`), pinned or not, since a pin keeps a live project open, not a removed one; a live one whose record
/// should take a common dir gets it while the record is unchanged; any other root is left for the next sweep.
/// Never fails: each root's failure is one message in `failures`, and that root stays registered.
pub fn sweep_worktrees(state_dir: &Path, vcs: &dyn Vcs, release: &dyn Fn(&str) -> Result<(), String>) -> SweepReport {
    let mut report = SweepReport::default();
    for rec in list_registered_projects(state_dir) {
        match judge_root(vcs, &rec) {
            TeardownVerdict::Gone => match tear_down_root(state_dir, vcs, &rec, release) {
                Ok(true) => report.torn.push(rec.root),
                Ok(false) => {}
                Err(message) => report.failures.push(message),
            },
            TeardownVerdict::Live { common_dir: Some(dir) } => {
                let settled =
                    settle_project_if_unchanged(state_dir, &rec, || Ok(RecordSettlement::UpdateCommonDir(dir)));
                if let Err(error) = settled {
                    report.failures.push(format!("teardown of {} failed: {error}", rec.root));
                }
            }
            TeardownVerdict::Live { common_dir: None } | TeardownVerdict::Indeterminate => {}
        }
    }
    report
}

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

/// The settlement the judgement again under the record lock decides; deletes the index of a recorded seed first.
fn settle_again(vcs: &dyn Vcs, rec: &RegisteredProject) -> io::Result<RecordSettlement> {
    match judge_root(vcs, rec) {
        TeardownVerdict::Live { common_dir: Some(dir) } => Ok(RecordSettlement::UpdateCommonDir(dir)),
        TeardownVerdict::Live { common_dir: None } | TeardownVerdict::Indeterminate => Ok(RecordSettlement::Keep),
        TeardownVerdict::Gone => {
            let root = Path::new(&rec.root);
            // Only Ting's own seeded index, still the database it made: one the user built here since stays.
            if is_directory(root) && rec.flags & PROJECT_FLAG_SEEDED != 0 && is_recorded_seed(rec, root) {
                remove_directory_in(root, index_folder(None).as_deref())?;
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
