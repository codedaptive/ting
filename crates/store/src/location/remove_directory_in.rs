use std::io;
use std::path::Path;

use super::plan_removal::plan_removal;
use super::remove_entry::remove_entry;
use super::remove_planned::remove_planned;
use super::{index_dir_in, EntryRemoval, KeptEntry, KeptReason, RemovalFailure, RemovalReport};

pub fn remove_directory_in(removal: &dyn EntryRemoval, project_root: &Path, folder: Option<&str>) -> RemovalReport {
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
        let (planned, store_is_kept) = plan_removal(dir, report)?;
        remove_planned(removal, &planned, store_is_kept, report)?;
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
