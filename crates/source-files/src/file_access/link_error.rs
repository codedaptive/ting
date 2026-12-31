use std::io;

use super::path_error::path_error;
use ::shared::FileSourceError;

pub(super) fn link_error(error: io::Error, not_a_link: impl FnOnce() -> bool) -> FileSourceError {
    match error.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => path_error(error),
        _ if not_a_link() => FileSourceError::NotALink,
        _ => path_error(error),
    }
}
