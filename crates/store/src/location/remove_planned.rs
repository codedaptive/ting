use std::fs::FileType;
use std::path::Path;

use super::planned_entry::PlannedEntry;
use super::remove_entry::remove_entry;
use super::{
    ting_entry_of, EntryRemoval, KeptEntry, KeptReason, RemovalFailure, RemovalReport, TingEntry, GITIGNORE_CONTENT,
};

pub(super) fn remove_planned(
    removal: &dyn EntryRemoval,
    planned: &[PlannedEntry],
    report: &mut RemovalReport,
) -> Result<(), RemovalFailure> {
    for (index, PlannedEntry { kind, path, file_type }) in planned.iter().enumerate() {
        let removed = match kind {
            TingEntry::Key if holds_a_store(report) => {
                report.kept.push(KeptEntry { path: path.clone(), reason: KeptReason::KeyHeld });
                Ok(())
            }
            TingEntry::Gitignore => remove_gitignore(removal, path, *file_type, report),
            _ => remove_entry(removal, path, *file_type, report),
        };
        if let Err(failure) = removed {
            report.not_removed.extend(planned[index..].iter().map(|entry| entry.path.clone()));
            return Err(failure);
        }
    }
    Ok(())
}

fn holds_a_store(report: &RemovalReport) -> bool {
    report.kept.iter().any(|entry| {
        entry.path.file_name().map(ting_entry_of).is_some_and(|kind| {
            matches!(kind, Some(TingEntry::Store | TingEntry::StoreSide))
        })
    })
}

fn remove_gitignore(
    removal: &dyn EntryRemoval,
    path: &Path,
    file_type: FileType,
    report: &mut RemovalReport,
) -> Result<(), RemovalFailure> {
    let content = std::fs::read(path).map_err(|error| RemovalFailure::at(path, &error))?;
    if content == GITIGNORE_CONTENT.as_bytes() {
        return remove_entry(removal, path, file_type, report);
    }
    report.kept.push(KeptEntry { path: path.to_path_buf(), reason: KeptReason::EditedGitignore });
    Ok(())
}
