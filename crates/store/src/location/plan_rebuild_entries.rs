use std::fs::FileType;
use std::path::Path;

use super::foreign_stores::ForeignStores;
use super::planned_entry::PlannedEntry;
use super::whole_listing::whole_listing;
use super::{
    rebuild_entry_of, ting_entry_of, KeptEntry, KeptReason, RemovalFailure, RemovalReport, TingEntry,
};

pub(super) fn plan_rebuild_entries(
    folder: &Path,
    folder_type: FileType,
    report: &mut RemovalReport,
) -> Result<Vec<PlannedEntry>, RemovalFailure> {
    let foreign = ForeignStores::in_folder(folder, false)?;
    let kept_before = report.kept.len();
    let mut planned = Vec::new();
    for (entry, file_type) in whole_listing(folder)? {
        let path = entry.path();
        let name = entry.file_name();
        match ting_entry_of(&name).filter(|_| rebuild_entry_of(&name)) {
            _ if foreign.own(&name) => report.kept.push(KeptEntry { path, reason: KeptReason::Foreign }),
            Some(kind) if file_type.is_symlink() || file_type.is_file() => {
                planned.push(PlannedEntry { kind, path, file_type });
            }
            None if file_type.is_symlink() => report.kept.push(KeptEntry { path, reason: KeptReason::Link }),
            _ => report.kept.push(KeptEntry { path, reason: KeptReason::Foreign }),
        }
    }
    if report.kept.len() == kept_before {
        planned.push(PlannedEntry {
            kind: TingEntry::ScratchFolder,
            path: folder.to_path_buf(),
            file_type: folder_type,
        });
    }
    Ok(planned)
}
