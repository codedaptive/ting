// codechi:test zut
use std::path::{Path, PathBuf};

use super::graph_preparing_tree::graph_preparing_tree;

#[test]
fn graph_preparing_tree_is_the_preparing_file_name_with_tree_added() {
    for (preparing, tree) in [
        ("/state/graphs/preparing/7.db", "/state/graphs/preparing/7.db.tree"),
        ("/state/graphs/preparing/12.db", "/state/graphs/preparing/12.db.tree"),
    ] {
        assert_eq!(graph_preparing_tree(Path::new(preparing)), PathBuf::from(tree), "{preparing}");
    }
}
