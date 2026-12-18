// codechi:test rit
use std::collections::HashSet;

use super::rust_file_module::rust_file_module;
use super::rust_globbed_items::rust_globbed_items;
use crate::rust::uses::rust_uses_of;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_glob_brings_in_what_its_module_passes_on() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let caller = rust_file_module("src/caller.rs", cx);
    let globs = rust_uses_of("src/caller.rs", cx).glob_paths.clone();
    let from = |_: &crate::rust::uses::RustUsePath| caller.clone();
    let lone = rust_globbed_items(&globs, &from, "lone", cx, &mut HashSet::new()).expect("followed");
    assert_eq!(lone.iter().map(|n| n.file_path.as_str()).collect::<Vec<_>>(), ["src/re.rs"]);
    let none = rust_globbed_items(&globs, &from, "secret", cx, &mut HashSet::new());
    assert_eq!(none.map(|v| v.len()), Some(0));
}
