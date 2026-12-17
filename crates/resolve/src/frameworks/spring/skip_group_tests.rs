// codechi:test zut
use super::skip_group::skip_group;

// Fork java.ts:591-624.
#[test]
fn zut_balanced_group_skips_nested_groups_and_quoted_closers() {
    assert_eq!(skip_group("(a, (b), \"x)\")tail", 0), Some(14));
    assert_eq!(skip_group("(a, (b)", 0), None);
}
