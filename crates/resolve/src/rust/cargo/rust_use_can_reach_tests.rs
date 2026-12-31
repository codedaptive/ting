// codechi:test rit
use std::collections::BTreeSet;

use super::rust_crate_graph_of_tests::workspace;
use super::rust_project_crates_tests::lib_name_workspace;
use super::rust_use_can_reach::rust_use_can_reach;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn roots(r: &[&str]) -> BTreeSet<String> {
    r.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_use_reaches_the_crates_its_root_depends_on() {
    let ctx = workspace();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let call = uref("f", "spawn", ReferenceKind::Edge(EdgeKind::Calls), "app/tests/notify.rs", Language::Rust, 6);
    let helper = node("h", NodeKind::Function, "spawn", "spawn", "helper/src/task.rs", Language::Rust, 1);
    let example = node("e", NodeKind::Function, "spawn", "spawn", "examples/custom.rs", Language::Rust, 2);
    let thing = node("t", NodeKind::Struct, "Thing", "Thing", "types/src/lib.rs", Language::Rust, 1);
    assert!(rust_use_can_reach(&roots(&["helper"]), &helper, &call, cx));
    assert!(!rust_use_can_reach(&roots(&["helper"]), &example, &call, cx));
    assert!(rust_use_can_reach(&roots(&["facade"]), &thing, &call, cx));
    assert!(!rust_use_can_reach(&roots(&["crate"]), &helper, &call, cx));
    assert!(rust_use_can_reach(&roots(&["some_module"]), &example, &call, cx));
}

#[test]
fn a_crate_is_reached_by_its_lib_name_and_not_its_package_spelling() {
    let ctx = lib_name_workspace();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let call = uref("f", "ping", ReferenceKind::Edge(EdgeKind::Calls), "a/src/lib.rs", Language::Rust, 2);
    let ping = node("p", NodeKind::Function, "ping", "ping", "core/src/lib.rs", Language::Rust, 1);
    for (root, reaches) in [("other", true), ("axum_core", false), ("some_module", true)] {
        assert_eq!(rust_use_can_reach(&roots(&[root]), &ping, &call, cx), reaches, "{root}");
    }
}
