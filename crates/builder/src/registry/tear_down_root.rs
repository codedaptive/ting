use std::io;
use std::path::Path;

use repo_state::Vcs;

use super::{
    judge_root, settle_project_if_unchanged, RecordSettlement, RegisteredProject, SettleOutcome, TeardownVerdict,
    PROJECT_FLAG_SEEDED,
};
use crate::folder::{index_folder, remove_ting_entries_in};
use crate::seed::read_seed_nonce;
use store::location::{database_path_in, index_dir_in, is_foreign_store_file};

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

fn is_recorded_seed(rec: &RegisteredProject, root: &Path) -> bool {
    let folder = index_folder(None);
    let database = database_path_in(root, folder.as_deref());
    rec.seed_nonce.as_ref().is_some_and(|nonce| {
        !index_dir_in(root, folder.as_deref()).is_symlink()
            && !database.is_symlink()
            && !is_foreign_store_file(&database)
            && read_seed_nonce(root, None).as_ref() == Some(nonce)
    })
}

fn is_directory(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
}
