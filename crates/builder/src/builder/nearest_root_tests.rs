// codechi:test zit
use std::path::Path;

use super::nearest_root::nearest_root;
use crate::registry::child_branch;
use ::repo_state::git::temp_dir;
use ::store::location::database_path;

fn index_file(root: &Path) {
    let file = database_path(root);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, []).unwrap();
}

#[test]
fn nearest_root_uses_the_closest_index_or_layered_checkout_otherwise_the_path() {
    for (name, layered, indexed, expected) in [
        ("index", false, Some("root"), "root"),
        ("layer", true, None, "root"),
        ("index-in-layer", true, Some("root/child"), "root/child"),
        ("none", false, None, "root/child"),
    ] {
        let dir = temp_dir(name);
        let child = dir.join("root/child");
        std::fs::create_dir_all(&child).unwrap();
        if layered {
            child_branch(&dir.join("root"));
        }
        if let Some(indexed) = indexed {
            index_file(&dir.join(indexed));
        }
        assert_eq!(nearest_root(&child, None), dir.join(expected), "{name}");
    }
}
