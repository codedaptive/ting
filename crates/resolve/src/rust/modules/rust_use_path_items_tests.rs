// codechi:test rit
use std::collections::HashSet;

use super::rust_file_module::rust_file_module;
use super::rust_use_path_items::rust_use_path_items;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;
use ::shared::NodeKind;

fn segs(path: &str) -> Vec<String> {
    path.split("::").map(String::from).collect()
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_path_names_its_modules_item_or_its_enums_variant() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let caller = rust_file_module("src/caller.rs", cx);
    let items = |p: &str| rust_use_path_items(&segs(p), &caller, cx, &mut HashSet::new());
    let take = items("crate::util::take").expect("followed");
    assert_eq!(take.iter().map(|n| n.file_path.as_str()).collect::<Vec<_>>(), ["src/util.rs"]);
    let fast = items("crate::models::Mode::Fast").expect("variant");
    assert_eq!(fast.iter().map(|n| (n.kind, n.qualified_name.as_str())).collect::<Vec<_>>(), [(NodeKind::EnumMember, "Mode::Fast")]);
    assert_eq!(items("std::fs::read").map(|v| v.len()), Some(0));
    assert_eq!(items("crate::nothing::x"), None);
    assert_eq!(items("take"), None);
}
