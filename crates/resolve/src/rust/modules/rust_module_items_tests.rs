// codechi:test rit
use std::collections::HashSet;

use super::rust_crate_root_module::rust_crate_root_module;
use super::rust_file_module::rust_file_module;
use super::rust_module_items::rust_module_items;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_name_is_declared_used_or_globbed_into_a_module() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let items = |m, name: &str| -> Option<Vec<(String, String)>> {
        let found = rust_module_items(m, name, cx, &mut HashSet::new(), false)?;
        Some(found.into_iter().map(|n| (n.name, n.file_path)).collect())
    };
    let root = rust_crate_root_module("src/lib.rs", cx).expect("root");
    assert_eq!(items(&root, "root_take"), Some(vec![("take".into(), "src/util.rs".into())]));
    let re = rust_file_module("src/re.rs", cx);
    assert_eq!(items(&re, "lone"), Some(vec![("lone".into(), "src/re.rs".into())]));
    assert_eq!(items(&re, "take"), Some(vec![("take".into(), "src/util.rs".into())]));
    assert_eq!(items(&re, "nothing"), Some(vec![]));
}
