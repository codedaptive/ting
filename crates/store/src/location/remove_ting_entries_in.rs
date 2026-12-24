use std::fs::FileType;
use std::io;
use std::path::Path;

use super::foreign_stores::ForeignStores;
use super::plan_rebuild_entries::plan_rebuild_entries;
use super::planned_entry::PlannedEntry;
use super::whole_listing::whole_listing;
use super::{
    index_dir_in, ting_entry_of, EntryRemoval, KeptEntry, KeptReason, RemovalFailure, RemovalReport, TingEntry,
    GITIGNORE_CONTENT,
};

pub fn remove_ting_entries_in(removal: &dyn EntryRemoval, project_root: &Path, folder: Option<&str>) -> RemovalReport {
    let mut report = RemovalReport::default();
    report.failure = remove_index_dir(removal, &index_dir_in(project_root, folder), &mut report).err();
    report.kept.sort_by(|a, b| a.path.cmp(&b.path));
    report.unlinked.sort();
    report.not_removed.sort();
    report
}

fn remove_index_dir(
    removal: &dyn EntryRemoval,
    dir: &Path,
    report: &mut RemovalReport,
) -> Result<(), RemovalFailure> {
    let dir_type = match std::fs::symlink_metadata(dir) {
        Ok(metadata) => metadata.file_type(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(RemovalFailure::at(dir, &error)),
    };
    if dir_type.is_dir() {
        remove_planned(removal, &plan(dir, report)?, report)?;
    } else if !dir_type.is_symlink() {
        report.kept.push(KeptEntry { path: dir.to_path_buf(), reason: KeptReason::Foreign });
    }
    if report.kept.is_empty() {
        if let Err(failure) = remove_entry(removal, dir, dir_type, report) {
            report.not_removed.push(dir.to_path_buf());
            return Err(failure);
        }
    }
    Ok(())
}

fn plan(dir: &Path, report: &mut RemovalReport) -> Result<Vec<PlannedEntry>, RemovalFailure> {
    let foreign = ForeignStores::in_folder(dir)?;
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
        TingEntry::File | TingEntry::Lock | TingEntry::Gitignore | TingEntry::ScratchFolder => 1,
        TingEntry::StoreSide => 2,
        TingEntry::Store => 3,
        TingEntry::Key => 4,
    }
}

fn remove_planned(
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

fn remove_entry(
    removal: &dyn EntryRemoval,
    path: &Path,
    file_type: FileType,
    report: &mut RemovalReport,
) -> Result<(), RemovalFailure> {
    let removed = if file_type.is_dir() || is_directory_link(file_type) {
        removal.remove_dir(path)
    } else {
        removal.remove_file(path)
    };
    match removed {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(RemovalFailure::at(path, &error)),
        _ => {}
    }
    if file_type.is_symlink() {
        report.unlinked.push(path.to_path_buf());
    }
    Ok(())
}

#[cfg(windows)]
fn is_directory_link(file_type: FileType) -> bool {
    use std::os::windows::fs::FileTypeExt;
    file_type.is_symlink_dir()
}

#[cfg(not(windows))]
fn is_directory_link(_: FileType) -> bool {
    false
}
