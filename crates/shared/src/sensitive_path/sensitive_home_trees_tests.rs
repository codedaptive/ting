// codechi:test zit
//! Home trees exist lexically even when the sensitive folders do not.

use super::fold_path_case::fold_path_case;
use super::sensitive_home_trees::sensitive_home_trees;
use crate::test_support::TempDir;

#[test]
fn absent_home_has_no_trees() {
    assert!(sensitive_home_trees(None).is_empty());
}

#[test]
fn missing_home_still_supplies_all_four_lexical_trees() {
    let dir = TempDir::new("sensitive-home-trees");
    let home = dir.join("missing-home");
    let trees = sensitive_home_trees(Some(&home));
    assert_eq!(trees.len(), 4);
    for name in [".ssh", ".gnupg", ".aws", ".config"] {
        assert!(trees.contains(&fold_path_case(&home.join(name).to_string_lossy())));
    }
}
