// codechi:test zut
use super::invalid_input::invalid_input;
use std::io;

#[test]
fn zut_invalid_input() {
    let error = invalid_input("the base /x is the folder itself".to_owned());
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    assert_eq!(error.to_string(), "the base /x is the folder itself");
}
