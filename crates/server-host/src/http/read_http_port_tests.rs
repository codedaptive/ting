// codechi:test rit
use super::read_http_port;
use ::shared::test_repo::TempDir;
use std::io::ErrorKind;

#[test]
fn the_record_is_a_nonzero_decimal_port_or_absent() {
    let tmp = TempDir::new("http-port-read");
    let file = tmp.path.join("http-port");
    assert_eq!(read_http_port(&file).unwrap(), None);
    for (record, expected) in [
        ("4321", Ok(Some(4321))),
        (" 4321\n", Ok(Some(4321))),
        ("65535", Ok(Some(65535))),
        ("0", Err(ErrorKind::InvalidData)),
        ("65536", Err(ErrorKind::InvalidData)),
        ("port", Err(ErrorKind::InvalidData)),
        ("", Err(ErrorKind::InvalidData)),
    ] {
        std::fs::write(&file, record).unwrap();
        assert_eq!(read_http_port(&file).map_err(|e| e.kind()), expected, "{record:?}");
    }
}
