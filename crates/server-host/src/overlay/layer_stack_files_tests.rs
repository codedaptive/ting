// codechi:test zut
use std::path::{Path, PathBuf};

#[test]
fn layer_stack_files_names_root_then_bases_in_order() {
    let root = Path::new("/project");
    let bases = vec![PathBuf::from("/middle"), PathBuf::from("/base")];
    let cases = [
        (None, vec!["/project/.ccting/ccting.db", "/middle/.ccting/ccting.db", "/base/.ccting/ccting.db"]),
        (Some(".ccting-alt"), vec!["/project/.ccting-alt/ccting.db", "/middle/.ccting-alt/ccting.db", "/base/.ccting-alt/ccting.db"]),
    ];
    for (key, expected) in cases {
        let expected: Vec<PathBuf> = expected.into_iter().map(PathBuf::from).collect();
        assert_eq!(super::layer_stack_files(root, &bases, key), expected, "{key:?}");
    }
}
