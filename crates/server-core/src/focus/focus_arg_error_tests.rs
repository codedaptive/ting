// codechi:test zut
use super::FocusArgError;

#[test]
fn carries_its_message() {
    let e = FocusArgError("--focus /x is an absolute path".into());
    assert_eq!(e.0, "--focus /x is an absolute path");
    assert_eq!(e.clone(), e);
}
