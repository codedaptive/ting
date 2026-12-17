// codechi:test zit
use super::SeedError;
use std::io::{Error, ErrorKind};

#[test]
fn an_io_error_becomes_io_carrying_its_message() {
    match SeedError::from(Error::new(ErrorKind::Other, "disk full on target")) {
        SeedError::Io(message) => assert!(message.contains("disk full on target"), "{message}"),
        other => panic!("expected Io, got {other:?}"),
    }
}
