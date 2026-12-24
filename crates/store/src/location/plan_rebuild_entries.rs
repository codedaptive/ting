use std::fs::FileType;
use std::path::Path;

use super::is_foreign_store_file_with_key::is_foreign_store_file_with_key;
use super::planned_entry::PlannedEntry;
use super::whole_listing::whole_listing;
use super::{
    rebuild_entry_of, ting_entry_of, KeptEntry, KeptReason, RemovalFailure, RemovalReport, TingEntry,
    DATABASE_FILENAME,
};

pub(super) fn plan_rebuild_entries(
    folder: &Path,
    folder_type: FileType,
    key_file: &Path,
    report: &mut RemovalReport,
) -> Result<(Vec<PlannedEntry>, bool), RemovalFailure> {
    let store_is_foreign = is_foreign_store_file_with_key(&folder.join(DATABASE_FILENAME), key_file);
    let kept_before = report.kept.len();
    let mut planned = Vec::new();
    let mut store_is_kept = false;
    for (entry, file_type) in whole_listing(folder)? {
        let path = entry.path();
        let name = entry.file_name();
        let is_store = matches!(ting_entry_of(&name), Some(TingEntry::Store | TingEntry::StoreSide));
        let reason = match rebuild_entry_of(&name) {
            true if is_store && store_is_foreign => KeptReason::Foreign,
            true if file_type.is_symlink() || file_type.is_file() => {
                planned.push(PlannedEntry { kind: TingEntry::File, path, file_type });
                continue;
            }
            false if file_type.is_symlink() => KeptReason::Link,
            _ => KeptReason::Foreign,
        };
        store_is_kept |= is_store;
        report.kept.push(KeptEntry { path, reason });
    }
    if report.kept.len() == kept_before {
        planned.push(PlannedEntry {
            kind: TingEntry::ScratchFolder,
            path: folder.to_path_buf(),
            file_type: folder_type,
        });
    }
    Ok((planned, store_is_kept))
}
