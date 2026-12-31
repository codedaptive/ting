use std::io;

use ::shared::FileSourceError;

pub(super) fn path_error(error: io::Error) -> FileSourceError {
    match error.kind() {
        io::ErrorKind::NotFound => FileSourceError::NotFound,
        io::ErrorKind::NotADirectory => FileSourceError::NotADirectory,
        _ => FileSourceError::Io(error.to_string()),
    }
}
