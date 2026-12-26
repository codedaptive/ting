use std::io;

use super::disk_file_source::directory_error;
use ::shared::FileSourceError;

pub(super) fn link_error(error: io::Error, not_a_link: impl FnOnce() -> bool) -> FileSourceError {
    match error.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => directory_error(error),
        _ if not_a_link() => FileSourceError::NotALink,
        _ => directory_error(error),
    }
}
