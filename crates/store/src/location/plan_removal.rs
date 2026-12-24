use std::fs::FileType;
use std::path::Path;

use super::is_foreign_store_file_with_key::is_foreign_store_file_with_key;
use super::plan_rebuild_entries::plan_rebuild_entries;
use super::planned_entry::PlannedEntry;
use super::whole_listing::whole_listing;
use super::{
    ting_entry_of, KeptEntry, KeptReason, RemovalFailure, RemovalReport, TingEntry, DATABASE_FILENAME,
    INSTALL_KEY_FILE,
};

pub(super) fn plan_removal(
    dir: &Path,
    report: &mut RemovalReport,
) -> Result<(Vec<PlannedEntry>, bool), RemovalFailure> {
    let store_is_foreign = is_foreign_store_file_with_key(&dir.join(DATABASE_FILENAME), &dir.join(INSTALL_KEY_FILE));
    let mut planned = Vec::new();
    let mut store_is_kept = false;
    let mut rebuild_failure = None;
    for (entry, file_type) in whole_listing(dir)? {
        let path = entry.path();
        let kind = ting_entry_of(&entry.file_name());
        match judge(kind, file_type, store_is_foreign) {
            Ok(kind) if file_type.is_dir() => match plan_rebuild_entries(&path, file_type, &dir.join(INSTALL_KEY_FILE), report) {
                Ok((entries, rebuild_store_is_kept)) => {
                    store_is_kept |= rebuild_store_is_kept;
                    planned.extend(entries);
                }
                Err(failure) => {
                    rebuild_failure = Some(failure);
                    planned.push(PlannedEntry { kind, path, file_type });
                }
            },
            Ok(kind) => planned.push(PlannedEntry { kind, path, file_type }),
            Err(reason) => {
                store_is_kept |= matches!(kind, Some(TingEntry::Store | TingEntry::StoreSide));
                report.kept.push(KeptEntry { path, reason });
            }
        }
    }
    planned.sort_by_key(|entry| step_of(entry.kind));
    if let Some(failure) = rebuild_failure {
        report.not_removed.extend(planned.into_iter().map(|entry| entry.path));
        return Err(failure);
    }
    Ok((planned, store_is_kept))
}

fn judge(kind: Option<TingEntry>, file_type: FileType, store_is_foreign: bool) -> Result<TingEntry, KeptReason> {
    match kind {
        Some(TingEntry::Store | TingEntry::StoreSide | TingEntry::Key) if store_is_foreign => Err(KeptReason::Foreign),
        None | Some(TingEntry::Gitignore) if file_type.is_symlink() => Err(KeptReason::Link),
        Some(kind) if file_type.is_symlink() => Ok(kind),
        Some(TingEntry::ScratchFolder) if file_type.is_dir() => Ok(TingEntry::ScratchFolder),
        Some(TingEntry::ScratchFolder) => Err(KeptReason::Foreign),
        Some(TingEntry::Lock) if file_type.is_file() => Err(KeptReason::Lock),
        Some(kind) if file_type.is_file() => Ok(kind),
        _ => Err(KeptReason::Foreign),
    }
}

fn step_of(kind: TingEntry) -> u8 {
    match kind {
        TingEntry::File | TingEntry::Lock | TingEntry::Gitignore | TingEntry::ScratchFolder => 1,
        TingEntry::StoreSide => 2,
        TingEntry::Store => 3,
        TingEntry::Key => 4,
    }
}
