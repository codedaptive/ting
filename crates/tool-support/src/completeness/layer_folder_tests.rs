// codechi:test zut
use std::path::Path;

use super::layer_folder::layer_folder;

#[test]
fn layer_folder_is_the_grandparent_else_the_parent_else_the_path() {
    let rows = [
        ("grandparent", "/wt/.ccting/ccting.db", "/wt"),
        ("parent when there is no grandparent", "/ccting.db", "/"),
        ("the path itself when there is no parent", "/", "/"),
    ];
    for (name, path, expected) in rows {
        assert_eq!(layer_folder(Path::new(path)), Path::new(expected), "{name}");
    }
}
