use std::fs::FileType;
use std::path::Path;

use super::is_foreign_store_file::is_foreign_store_file;
use super::planned_entry::PlannedEntry;
use super::whole_listing::whole_listing;
use super::{ting_entry_of, KeptEntry, KeptReason, RemovalFailure, RemovalReport, TingEntry, DATABASE_FILENAME};

pub(super) fn plan_removal(
    dir: &Path,
    report: &mut RemovalReport,
) -> Result<(Vec<PlannedEntry>, bool), RemovalFailure> {
    let store = dir.join(DATABASE_FILENAME);
    let store_is_foreign = std::fs::symlink_metadata(&store).is_ok_and(|metadata| metadata.is_file())
        && is_foreign_store_file(&store);
    let mut planned = Vec::new();
    let mut store_is_kept = false;
    for (entry, file_type) in whole_listing(dir)? {
        let path = entry.path();
        let kind = ting_entry_of(&entry.file_name());
        match judge(kind, file_type, store_is_foreign) {
            Ok(kind) => planned.push(PlannedEntry { kind, path, file_type }),
            Err(reason) => {
                store_is_kept |= matches!(kind, Some(TingEntry::Store | TingEntry::StoreSide));
                report.kept.push(KeptEntry { path, reason });
            }
        }
    }
    planned.sort_by_key(|entry| step_of(entry.kind));
    Ok((planned, store_is_kept))
}

fn judge(kind: Option<TingEntry>, file_type: FileType, store_is_foreign: bool) -> Result<TingEntry, KeptReason> {
    match kind {
        Some(TingEntry::Store | TingEntry::StoreSide | TingEntry::Key) if store_is_foreign => Err(KeptReason::Foreign),
        None | Some(TingEntry::Gitignore) if file_type.is_symlink() => Err(KeptReason::Link),
        Some(kind) if file_type.is_symlink() => Ok(kind),
        Some(TingEntry::Lock) if file_type.is_file() => Err(KeptReason::Lock),
        Some(kind) if file_type.is_file() => Ok(kind),
        _ => Err(KeptReason::Foreign),
    }
}

fn step_of(kind: TingEntry) -> u8 {
    match kind {
        TingEntry::File | TingEntry::Lock | TingEntry::Gitignore => 1,
        TingEntry::StoreSide => 2,
        TingEntry::Store => 3,
        TingEntry::Key => 4,
    }
}
