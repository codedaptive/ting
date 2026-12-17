// codechi:test zut
//! Which bytes open a bracket group.

use super::is_opener::is_opener;

#[test]
fn angle_only_in_an_angle_list() {
    assert!(is_opener(b'[', false) && is_opener(b'(', false));
    assert!(!is_opener(b'<', false) && is_opener(b'<', true));
    assert!(!is_opener(b'x', true));
}
