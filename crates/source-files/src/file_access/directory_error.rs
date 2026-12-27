use std::io;

use super::path_error::path_error;
use ::shared::FileSourceError;

pub(super) fn directory_error(error: io::Error) -> FileSourceError {
    match error.kind() {
        io::ErrorKind::NotADirectory => FileSourceError::NotADirectory,
        _ => path_error(error),
    }
}
