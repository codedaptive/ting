// codechi:test zut
//! `index_c_macro_renames`: the fork's `RENAME_LINE` and `index` (c-macro-renames.ts:41-56) on hand-written files.

use std::collections::BTreeSet;

use super::index_c_macro_renames::index_c_macro_renames;

fn indexed(source: &str) -> BTreeSet<String> {
    index_c_macro_renames(source).into_iter().map(|(name, _)| name).collect()
}

#[test]
fn zut_renames_with_spacing_comments_and_crlf() {
    let source = "#define sds hisds\n  #  define\tT Real // why\r\n#define U V /* c */\n";
    assert_eq!(indexed(source), BTreeSet::from(["sds", "T", "U"].map(String::from)));
}

#[test]
fn zut_other_macros_and_defined_tests_rename_nothing() {
    let source = "#define MAX(a, b) a\n#define N 3\n#define FLAG\n#if defined(X)\nint define_x;\n#define A B C\n";
    assert!(indexed(source).is_empty());
}
