use std::io;

use super::directory_error::directory_error;
use ::shared::FileSourceError;

pub(super) fn link_error(error: io::Error, not_a_link: impl FnOnce() -> bool) -> FileSourceError {
    match error.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory => directory_error(error),
        _ if not_a_link() => FileSourceError::NotALink,
        _ => directory_error(error),
    }
}
