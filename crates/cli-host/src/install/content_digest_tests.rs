// codechi:test zut
use super::content_digest::content_digest;
use std::io::{self, Read};

#[test]
fn zut_fnv1a_known_vectors() {
    for (bytes, expected) in [
        (&b""[..], "fnv1a64:cbf29ce484222325"),
        (&b"a"[..], "fnv1a64:af63dc4c8601ec8c"),
        (&b"foobar"[..], "fnv1a64:85944171f73967e8"),
    ] {
        assert_eq!(content_digest(&mut &bytes[..]).unwrap(), expected);
    }
}

#[test]
fn zut_reader_error_is_returned() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "reader failed"))
        }
    }
    assert_eq!(content_digest(&mut Broken).unwrap_err().kind(), io::ErrorKind::PermissionDenied);
}
