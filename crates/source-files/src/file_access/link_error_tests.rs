// codechi:test zut
use std::cell::Cell;
use std::io::{Error, ErrorKind};

use super::link_error;
use ::shared::FileSourceError;

#[test]
fn link_error_maps_io_errors() {
    for (kind, not_a_link, expected, should_call) in [
        (ErrorKind::InvalidInput, true, FileSourceError::NotALink, true),
        (ErrorKind::Other, true, FileSourceError::NotALink, true),
        (ErrorKind::PermissionDenied, true, FileSourceError::NotALink, true),
        (
            ErrorKind::PermissionDenied,
            false,
            FileSourceError::Io("msg".to_owned()),
            true,
        ),
        (ErrorKind::NotFound, true, FileSourceError::NotFound, false),
        (ErrorKind::NotADirectory, true, FileSourceError::NotADirectory, false),
    ] {
        let called = Cell::new(false);
        let result = link_error::link_error(Error::new(kind, "msg"), || {
            called.set(true);
            not_a_link
        });
        assert_eq!(result, expected, "{kind:?}, not_a_link={not_a_link}");
        assert_eq!(called.get(), should_call, "{kind:?}, not_a_link={not_a_link}");
    }
    assert_eq!(
        link_error::link_error(Error::from_raw_os_error(4390), || true),
        FileSourceError::NotALink,
        "windows ERROR_NOT_A_REPARSE_POINT"
    );
}
