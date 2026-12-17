// codechi:test zut
use super::use_tree_words::use_tree_words;

#[test]
fn the_root_identifiers_and_globbed_modules_of_a_tree() {
    let (root, idents, globs) = use_tree_words(" ::crate::sync::{watch as w, *}");
    assert_eq!(root, "crate");
    assert_eq!(idents, ["crate", "sync", "watch", "as", "w"]);
    assert_eq!(globs, ["sync"]);
    let (root, _, globs) = use_tree_words("super::*");
    assert_eq!((root.as_str(), globs), ("super", vec!["super".to_string()]));
    assert_eq!(use_tree_words("{a, b}").0, "");
}
