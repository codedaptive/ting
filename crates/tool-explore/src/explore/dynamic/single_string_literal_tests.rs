// codechi:test zut
use super::*;
#[test]
fn keys_require_one_matching_quoted_literal() {
    assert_eq!(
        single_string_literal("self, 'handle_' + kind")
            .unwrap()
            .as_deref(),
        Some("handle_")
    );
    assert_eq!(single_string_literal("'one' + 'two'").unwrap(), None);
    assert_eq!(single_string_literal("'mismatch\"").unwrap(), None);
    assert_eq!(single_string_literal("runtime").unwrap(), None);
}
