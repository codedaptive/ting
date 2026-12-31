use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::path::Path;

use super::{modified_millis, read_cap};
use ::shared::FileRead;

pub(crate) fn read_bounded_with(
    path: &Path,
    limit: u64,
    open: impl FnOnce(&Path) -> io::Result<File>,
) -> io::Result<FileRead> {
    let result = |metadata: &Metadata, size, bytes| FileRead {
        path: path.to_path_buf(),
        size,
        modified_at: modified_millis(metadata),
        bytes,
    };
    let initial = regular_file(fs::metadata(path)?)?;
    if initial.len() > limit {
        return Ok(result(&initial, initial.len(), None));
    }
    let file = open(path)?;
    let opened = regular_file(file.metadata()?)?;
    if opened.len() > limit {
        return Ok(result(&opened, opened.len(), None));
    }
    let mut bytes = Vec::with_capacity(usize::try_from(opened.len()).unwrap_or(0));
    (&file).take(read_cap(limit)).read_to_end(&mut bytes)?;
    let after = file.metadata()?;
    let read = u64::try_from(bytes.len()).map_err(io::Error::other)?;
    if read > limit || after.len() > limit {
        return Ok(result(&after, read.max(after.len()), None));
    }
    Ok(result(&after, after.len(), Some(bytes)))
}

fn regular_file(metadata: Metadata) -> io::Result<Metadata> {
    if metadata.is_file() {
        Ok(metadata)
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidInput, "Source path is not a regular file"))
    }
}
