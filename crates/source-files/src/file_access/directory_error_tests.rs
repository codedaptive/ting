// codechi:test zut
use std::io::{Error, ErrorKind};

use super::directory_error;
use ::shared::FileSourceError;

#[test]
fn directory_error_maps_io_errors() {
    for (error, expected) in [
        (
            Error::from(ErrorKind::NotADirectory),
            FileSourceError::NotADirectory,
        ),
        (Error::from(ErrorKind::NotFound), FileSourceError::NotFound),
        (
            Error::new(ErrorKind::PermissionDenied, "msg"),
            FileSourceError::Io("msg".to_owned()),
        ),
    ] {
        let kind = error.kind();
        assert_eq!(directory_error::directory_error(error), expected, "{kind:?}");
    }
}
