//! Exact-name matching: eligibility filters, the single-candidate confidences, ranking and the ceiling.

use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_exact::match_by_exact_name;
use resolve_go_memo::GoMemo;
use resolve_name_memo::ExactNameMemo;

#[test]
fn go_unexported_foreign_node_yields_to_same_package_node() {
    let mut ctx = ::resolve_context_memory::MemoryContext::default();
    ctx.add_file("mux.go", "package chi\n\nfunc route() { var n node; _ = n }\n");
    ctx.add_file("tree.go", "package chi\n\ntype node struct{}\n");
    ctx.add_file("_examples/custom-handler/main.go", "package main\n\ntype node struct{}\n");
    ctx.add_node(node(
        "foreign", NodeKind::Struct, "node", "main::node", "_examples/custom-handler/main.go", Language::Go, 3,
    ));
    ctx.add_node(node("own", NodeKind::Struct, "node", "chi::node", "tree.go", Language::Go, 3));
    let r = uref("caller", "node", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    assert_eq!(
        match_by_exact_name(&r, &ctx, &[], &ExactNameMemo::default(), &GoMemo::default()).map(|m| m.target_node_id),
        Some("own".into())
    );
}
