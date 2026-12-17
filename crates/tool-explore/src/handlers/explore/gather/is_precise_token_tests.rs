// codechi:test zut
use super::*;
#[test]
fn precise_identity_uses_code_shape_not_a_plain_lowercase_word() {
    assert!(!is_precise_token("process"));
    for token in ["Process", "doWork", "a_b", "Type::run", "a.b"] {
        assert!(is_precise_token(token));
    }
}
