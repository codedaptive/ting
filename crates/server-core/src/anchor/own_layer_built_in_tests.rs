// codechi:test zit
use super::own_layer_built_in;
use ::shared::test_repo::{git, TempDir};
use std::path::Path;

pub(super) fn layered(root: &Path) {
    std::fs::write(root.join("base.rs"), "pub fn base() {}\n").unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "ccvcslib.trunk", "main"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "main"]);
    git(root, &["checkout", "-q", "-b", "b1"]);
    git(root, &["config", "branch.b1.ccvcslibparent", "main"]);
}

#[test]
fn zit_own_layer_built_in_answers_only_for_a_layered_folder() {
    let state = TempDir::new("own-layer-built-in-state");
    for (case, is_layered, expected) in [("not layered", false, None), ("layered, nothing built", true, Some(false))] {
        let tmp = TempDir::new("own-layer-built-in");
        let root = std::fs::canonicalize(&tmp.path).unwrap();
        if is_layered {
            layered(&root);
        }
        assert_eq!(own_layer_built_in(&state.path, &root, None), expected, "{case}");
    }
}
