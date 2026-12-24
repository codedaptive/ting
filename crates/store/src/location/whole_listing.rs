use std::fs::{DirEntry, FileType};
use std::io;
use std::path::Path;

use super::RemovalFailure;

pub(super) fn whole_listing(folder: &Path) -> Result<Vec<(DirEntry, FileType)>, RemovalFailure> {
    let mut listing = std::fs::read_dir(folder)
        .and_then(|entries| {
            entries
                .map(|entry| entry.and_then(|entry| entry.file_type().map(|file_type| (entry, file_type))))
                .collect::<io::Result<Vec<_>>>()
        })
        .map_err(|error| RemovalFailure::at(folder, &error))?;
    listing.sort_by_cached_key(|(entry, _)| entry.path());
    Ok(listing)
}
