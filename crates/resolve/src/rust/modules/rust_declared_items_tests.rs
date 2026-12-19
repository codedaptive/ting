// codechi:test rit
use super::rust_declared_items::rust_declared_items;
use super::rust_file_module::rust_file_module;
use super::rust_submodule::rust_submodule;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn items_a_module_declares_at_its_own_level() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let util = rust_file_module("src/util.rs", cx);
    let names = |m, name: &str, public| -> Vec<String> {
        rust_declared_items(m, name, cx, public).into_iter().map(|n| n.file_path).collect()
    };
    assert_eq!(names(&util, "take", false), ["src/util.rs"]);
    assert_eq!(names(&util, "private_helper", false), ["src/util.rs"]);
    assert!(names(&util, "private_helper", true).is_empty());
    assert!(names(&util, "deep", false).is_empty(), "an inline module's item is the module's");
    let inner = rust_submodule(&util, "inner", cx, 0).expect("inner");
    assert_eq!(names(&inner, "deep", false), ["src/util.rs"]);
}
