use super::cold_context_tests::file;
use super::ColdContext;
use std::collections::HashSet;
use std::path::Path;
#[test]
fn declared_paths_use_only_last_level() {
    let files = [
        file("tests/a.rs", Some("zut")),
        file("b.rs", None),
        file("tests/a.rs", None),
        file("b.rs", Some("zit")),
    ];
    let ctx = ColdContext::new(Path::new("."), &[], &files, &[], &[]);
    assert_eq!(
        ctx.declared_test_paths(),
        &HashSet::from([String::from("b.rs")])
    );
}
