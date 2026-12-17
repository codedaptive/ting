// codechi:test zit
use crate::ExtractCancel;

#[test]
fn new_token_is_not_set() {
    assert!(!ExtractCancel::new().is_set());
}
