use cli_host_manifest::content_digest;
use std::io::{self, Read};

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
