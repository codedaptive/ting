// codechi:test zit
use super::{GitHookName, DEFAULT_SYNC_HOOKS};

#[test]
fn file_names_of_the_default_hooks() {
    let names: Vec<&str> = DEFAULT_SYNC_HOOKS.iter().map(|h| h.as_str()).collect();
    assert_eq!(names, ["post-commit", "post-merge", "post-checkout"]);
    assert_eq!(GitHookName::PostMerge.as_str(), "post-merge");
}
