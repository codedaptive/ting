// codechi:test zut
//! Containment compares strings with a separator boundary.

use std::path::MAIN_SEPARATOR_STR;

use super::is_same_or_under::is_same_or_under;

/// The row spelled with this platform's separator.
fn native(path: &str) -> String {
    path.replace('/', MAIN_SEPARATOR_STR)
}

fn under(child: &str, parent: &str) -> bool {
    is_same_or_under(&native(child), &native(parent))
}

#[test]
fn distinguishes_descendants_from_sibling_prefixes() {
    assert!(under("/home/.ssh", "/home/.ssh"));
    assert!(under("/home/.ssh/key", "/home/.ssh"));
    assert!(!under("/home/.ssh-other", "/home/.ssh"));
    assert!(!under("/home/.SSH", "/home/.ssh"));
}

#[test]
fn preserves_an_existing_trailing_separator() {
    assert!(under("/project", "/"));
    assert!(under("/home/.ssh/key", "/home/.ssh/"));
    assert!(!under("/home/.ssh-other/key", "/home/.ssh/"));
}
