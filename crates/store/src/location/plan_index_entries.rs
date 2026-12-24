use std::fs::FileType;
use std::path::Path;

use super::foreign_stores::ForeignStores;
use super::plan_rebuild_entries::plan_rebuild_entries;
use super::planned_entry::PlannedEntry;
use super::whole_listing::whole_listing;
use super::{ting_entry_of, KeptEntry, KeptReason, RemovalFailure, RemovalReport, TingEntry};

pub(super) fn plan_index_entries(
    dir: &Path,
    report: &mut RemovalReport,
) -> Result<Vec<PlannedEntry>, RemovalFailure> {
    let foreign = ForeignStores::in_folder(dir, false)?;
    let mut planned = Vec::new();
    let mut rebuild_failure = None;
    for (entry, file_type) in whole_listing(dir)? {
        let path = entry.path();
        let name = entry.file_name();
        match judge(ting_entry_of(&name), file_type) {
            _ if foreign.own(&name) => report.kept.push(KeptEntry { path, reason: KeptReason::Foreign }),
            Ok(kind) if file_type.is_dir() => match plan_rebuild_entries(&path, file_type, report) {
                Ok(entries) => planned.extend(entries),
                Err(failure) => {
                    rebuild_failure = Some(failure);
                    planned.push(PlannedEntry { kind, path, file_type });
                }
            },
            Ok(kind) => planned.push(PlannedEntry { kind, path, file_type }),
            Err(reason) => report.kept.push(KeptEntry { path, reason }),
        }
    }
    planned.sort_by_key(|entry| step_of(entry.kind));
    if let Some(failure) = rebuild_failure {
        report.not_removed.extend(planned.into_iter().map(|entry| entry.path));
        return Err(failure);
    }
    Ok(planned)
}

fn judge(kind: Option<TingEntry>, file_type: FileType) -> Result<TingEntry, KeptReason> {
    match kind {
        None | Some(TingEntry::Gitignore) if file_type.is_symlink() => Err(KeptReason::Link),
        Some(kind) if file_type.is_symlink() => Ok(kind),
        Some(TingEntry::ScratchFolder) if file_type.is_dir() => Ok(TingEntry::ScratchFolder),
        None | Some(TingEntry::ScratchFolder) => Err(KeptReason::Foreign),
        Some(TingEntry::Lock) if file_type.is_file() => Err(KeptReason::Lock),
        Some(kind) if file_type.is_file() => Ok(kind),
        Some(_) => Err(KeptReason::Foreign),
    }
}

fn step_of(kind: TingEntry) -> u8 {
    match kind {
        TingEntry::File | TingEntry::Lock | TingEntry::Gitignore => 1,
        TingEntry::StoreSide => 2,
        TingEntry::Store => 3,
        TingEntry::ScratchFolder => 4,
        TingEntry::Key => 5,
    }
}
