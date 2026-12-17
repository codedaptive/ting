// codechi:test zut
use std::path::Path;

use super::relative_path::relative_path;

#[test]
fn slash_separated_below_the_root_and_empty_otherwise() {
    let root = Path::new("/r/p");
    assert_eq!(relative_path(root, Path::new("/r/p/src/a.rs")), "src/a.rs");
    assert_eq!(relative_path(root, Path::new("/r/p")), "");
    assert_eq!(relative_path(root, Path::new("/r/other/a.rs")), "");
}
