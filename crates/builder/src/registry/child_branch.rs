use std::path::Path;

use ::shared::test_repo::git;

pub(crate) fn child_branch(root: &Path) {
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "ccvcslib.trunk", "main"],
        &["add", "-A"],
        &["commit", "-q", "--allow-empty", "-m", "base"],
        &["checkout", "-q", "-b", "child"],
        &["config", "branch.child.ccvcslibparent", "main"],
    ] {
        git(root, args);
    }
}
