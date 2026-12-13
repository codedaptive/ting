//! `read_bounded_with`: pre-stat, open, and bound a source read with a supplied opener for deterministic tests.

use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::path::Path;

use super::stat_of;
use source_data::{BoundedSource, MAX_SOURCE_FILE_SIZE_BYTES};

/// Checks the path before calling `open`, then checks the handle and reads at most the limit plus one byte.
/// The supplied opener is a test seam for changes between the path check and open; callers choose its blocking
/// behavior. Non-regular paths or handles return `InvalidInput`; an oversize pre-stat skips the opener.
/// After reading, the handle is re-statted and oversize results contain no bytes.
pub fn read_bounded_with(path: &Path, open: impl FnOnce(&Path) -> io::Result<File>) -> io::Result<BoundedSource> {
    let initial = regular_file(fs::metadata(path)?)?;
    if initial.len() > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(BoundedSource {
            stat: stat_of(&initial, initial.len()),
            bytes: None,
        });
    }
    let file = open(path)?;
    let opened = regular_file(file.metadata()?)?;
    if opened.len() > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(BoundedSource {
            stat: stat_of(&opened, opened.len()),
            bytes: None,
        });
    }
    let mut bytes = Vec::with_capacity(opened.len() as usize);
    (&file).take(MAX_SOURCE_FILE_SIZE_BYTES + 1).read_to_end(&mut bytes)?;
    let after = file.metadata()?;
    let read = bytes.len() as u64;
    if read > MAX_SOURCE_FILE_SIZE_BYTES || after.len() > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(BoundedSource {
            stat: stat_of(&after, read.max(after.len())),
            bytes: None,
        });
    }
    Ok(BoundedSource {
        stat: stat_of(&after, after.len()),
        bytes: Some(bytes),
    })
}

pub(super) fn regular_file(metadata: Metadata) -> io::Result<Metadata> {
    if metadata.is_file() {
        Ok(metadata)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Source path is not a regular file",
        ))
    }
}
