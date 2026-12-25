use std::io;
use std::path::Path;

use crate::registry::{registered_project_of, settle_project_if_unchanged, RecordSettlement};
use ::store::location::{remove_ting_entries_in, DiskEntryRemoval, RemovalReport};

pub(super) fn remove_entries_and_record(
    state_dir: &Path,
    root: &Path,
    data_folder: Option<&str>,
) -> io::Result<RemovalReport> {
    let remove = || remove_ting_entries_in(&DiskEntryRemoval, root, data_folder);
    let Some(record) = registered_project_of(state_dir, root) else { return Ok(remove()) };
    let mut attempted = None;
    let settled = settle_project_if_unchanged(state_dir, &record, || {
        match &attempted.insert(remove()).failure {
            Some(failure) => Err(io::Error::new(failure.kind, failure.message.clone())),
            None => Ok(RecordSettlement::Remove),
        }
    });
    match attempted {
        Some(report) if report.failure.is_some() => Ok(report),
        Some(report) => settled.map(|_| report),
        None => settled.map(|_| remove()),
    }
}
