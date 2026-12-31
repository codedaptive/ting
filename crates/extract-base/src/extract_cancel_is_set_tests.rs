// codechi:test zut
use crate::ExtractCancel;

#[test]
fn default_token_is_not_set() {
    assert!(!ExtractCancel::default().is_set());
}
