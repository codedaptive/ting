use std::fs::FileType;
use std::io;
use std::path::{Path, PathBuf};

use super::removal_plan::RemovalPlan;
use super::{index_dir_in, EntryRemover, KeptEntry, KeptReason, RemovalFailure, RemovalReport};

pub fn remove_directory_in(
    remover: &dyn EntryRemover,
    project_root: &Path,
    folder: Option<&str>,
) -> io::Result<RemovalReport> {
    let mut report = RemovalReport::default();
    let dir = index_dir_in(project_root, folder);
    let dir_type = match std::fs::symlink_metadata(&dir) {
        Ok(metadata) => metadata.file_type(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(report),
        Err(error) => return Err(error),
    };
    if dir_type.is_symlink() {
        remove_in_order(remover, vec![(dir, dir_type)], &mut report);
        return Ok(report);
    }
    if !dir_type.is_dir() {
        report.kept.push(KeptEntry { path: dir, reason: KeptReason::Foreign });
        return Ok(report);
    }

    let plan = RemovalPlan::of(&dir)?;
    report.kept = plan.kept;
    remove_in_order(remover, plan.removals, &mut report);
    if report.kept.is_empty() && report.failure.is_none() && !plan.has_lock {
        if let Err(error) = gone(remover.remove_dir(&dir)) {
            report.failure = Some(failure_at(&dir, &error));
            report.left.push(dir);
        }
    }
    Ok(report)
}

fn remove_in_order(
    remover: &dyn EntryRemover,
    removals: Vec<(PathBuf, FileType)>,
    report: &mut RemovalReport,
) {
    let mut pending = removals.into_iter();
    while let Some((path, file_type)) = pending.next() {
        if let Err(error) = remove_entry(remover, &path, file_type) {
            report.failure = Some(failure_at(&path, &error));
            report.left.push(path);
            report.left.extend(pending.map(|(path, _)| path));
            report.left.sort();
            break;
        }
        if file_type.is_symlink() {
            report.unlinked.push(path);
        }
    }
    report.unlinked.sort();
}

fn remove_entry(remover: &dyn EntryRemover, path: &Path, file_type: FileType) -> io::Result<()> {
    if is_directory_link(file_type) {
        gone(remover.remove_dir(path))
    } else {
        gone(remover.remove_file(path))
    }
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

fn gone(removed: io::Result<()>) -> io::Result<()> {
    match removed {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

fn failure_at(path: &Path, error: &io::Error) -> RemovalFailure {
    RemovalFailure { path: path.to_path_buf(), kind: error.kind(), message: error.to_string() }
}
