// codechi:test zut
//! Root-relative alias candidates are re-rooted only when they initially escape.

use std::path::Path;

use super::root_relative_candidate::root_relative_candidate;

#[test]
fn zut_root_relative_candidate_preserves_in_root_input() {
    assert_eq!(root_relative_candidate("src/../lib", Some(Path::new("/tmp/repo"))).as_deref(), Some("src/../lib"));
    assert_eq!(root_relative_candidate("src/../lib", None).as_deref(), Some("src/../lib"));
}

#[test]
fn zut_root_relative_candidate_reenters_the_root() {
    assert_eq!(
        root_relative_candidate("../repo/packages/b/logger", Some(Path::new("/tmp/repo"))).as_deref(),
        Some("packages/b/logger")
    );
}

#[test]
fn zut_root_relative_candidate_can_return_the_root_itself() {
    assert_eq!(root_relative_candidate("../repo", Some(Path::new("/tmp/repo"))).as_deref(), Some(""));
}

#[test]
fn zut_root_relative_candidate_rejects_a_real_escape() {
    assert_eq!(root_relative_candidate("../other/logger", Some(Path::new("/tmp/repo"))), None);
}

#[test]
fn zut_root_relative_candidate_rejects_an_escape_without_root() {
    assert_eq!(root_relative_candidate("../repo/packages/b/logger", None), None);
}
