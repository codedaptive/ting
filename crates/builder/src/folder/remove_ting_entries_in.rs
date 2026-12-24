use std::io;
use std::path::{Path, PathBuf};

use store::location::{index_dir_in, remove_directory_in, DiskEntryRemoval, KeptReason, RemovalReport};

use super::TingRemoval;

pub(crate) fn remove_ting_entries_in(root: &Path, folder: Option<&str>) -> io::Result<TingRemoval> {
    ting_removal_of(&index_dir_in(root, folder), remove_directory_in(&DiskEntryRemoval, root, folder))
}

pub(super) fn ting_removal_of(dir: &Path, report: RemovalReport) -> io::Result<TingRemoval> {
    if let Some(failure) = report.failure {
        return Err(io::Error::new(
            failure.kind,
            format!(
                "{}: {}; not removed: {}",
                failure.message,
                name_in(dir, &failure.path),
                names_in(dir, &report.not_removed).join(", ")
            ),
        ));
    }
    let mut kept: Vec<_> = report
        .kept
        .into_iter()
        .filter(|entry| entry.reason != KeptReason::Lock)
        .map(|entry| (name_in(dir, &entry.path), entry.reason))
        .collect();
    kept.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(TingRemoval { kept, unlinked: names_in(dir, &report.unlinked) })
}

fn names_in(dir: &Path, paths: &[PathBuf]) -> Vec<String> {
    let mut names: Vec<_> = paths.iter().map(|path| name_in(dir, path)).collect();
    names.sort();
    names
}

fn name_in(dir: &Path, path: &Path) -> String {
    let named = match path.strip_prefix(dir) {
        Ok(relative) if !relative.as_os_str().is_empty() => relative,
        _ => path.file_name().map_or(path, Path::new),
    };
    named.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}
