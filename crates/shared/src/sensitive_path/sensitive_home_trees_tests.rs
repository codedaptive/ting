// codechi:test zit
//! Home trees exist lexically even when the sensitive folders do not.

use super::sensitive_home_trees::sensitive_home_trees;

#[test]
fn absent_home_has_no_trees() {
    assert!(sensitive_home_trees(None).is_empty());
}
