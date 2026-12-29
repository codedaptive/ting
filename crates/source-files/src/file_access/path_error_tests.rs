// codechi:test zut
use std::io::{Error, ErrorKind};

use super::path_error;
use ::shared::FileSourceError;

#[test]
fn path_error_maps_io_errors() {
    for (error, expected) in [
        (Error::from(ErrorKind::NotFound), FileSourceError::NotFound),
        (
            Error::from(ErrorKind::NotADirectory),
            FileSourceError::NotADirectory,
        ),
        (
            Error::new(ErrorKind::PermissionDenied, "msg"),
            FileSourceError::Io("msg".to_owned()),
        ),
    ] {
        let kind = error.kind();
        assert_eq!(path_error::path_error(error), expected, "{kind:?}");
    }
}
