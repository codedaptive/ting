use super::cold_context_tests::file;
use super::ColdContext;
use crate::context::ResolutionContext;
use std::path::Path;
#[test]
fn indexes_sorted_unique_files_stems_and_ancestors() {
    let files = [
        file("z/A.rs", None),
        file("b/c/a.rs", None),
        file("z/A.rs", None),
    ];
    let ctx = ColdContext::new(Path::new("."), &[], &files, &[], &[]);
    assert_eq!(ctx.get_all_files(), ["b/c/a.rs", "z/A.rs"]);
    assert_eq!(ctx.indexed_files_by_stem("A"), ["b/c/a.rs", "z/A.rs"]);
    for dir in ["", "b", "b/c", "z"] {
        assert!(ctx.files.indexed_dirs.contains(dir), "{dir}");
        assert!(ctx.is_directory(dir));
    }
}
