// codechi:test zut
use super::normalize_index_path::normalize_index_path;
use std::path::Path;

#[test]
fn zut_normalizes_index_paths() {
    let root = Path::new("/project");
    for (input, expected) in [
        ("src/util.ts", "src/util.ts"),
        ("./src/util.ts", "src/util.ts"),
        ("/project/src/util.ts", "src/util.ts"),
        ("src/dir/../util.ts", "src/util.ts"),
        (r"src\util.ts", "src/util.ts"),
        ("  \t  ", ""),
        ("  ./src/util.ts  ", "src/util.ts"),
    ] {
        assert_eq!(normalize_index_path(input, root), expected, "{input:?}");
    }
}
