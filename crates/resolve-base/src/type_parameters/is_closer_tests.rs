// codechi:test zut
//! Which bytes close a bracket group.

use super::is_closer::is_closer;

#[test]
fn angle_only_in_an_angle_list_and_never_an_arrow() {
    assert!(is_closer(b']', false, None) && is_closer(b')', false, None));
    assert!(!is_closer(b'>', false, None) && is_closer(b'>', true, Some(b'x')));
    assert!(!is_closer(b'>', true, Some(b'-')), "->");
    assert!(!is_closer(b'>', true, Some(b'=')), "=>");
}
