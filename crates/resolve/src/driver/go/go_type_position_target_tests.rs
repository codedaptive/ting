// codechi:test rit
use crate::driver::go::{go_type_position_target, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn method_at_external_type_position_is_rejected() {
    // Fork name-matcher.ts:3190-3215.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nimport \"net/http\"\nfunc f(h http.Handler) {}\n");
    ctx.add_node(node("method", NodeKind::Method, "Handler", "M::Handler", "chain.go", Language::Go, 1));
    let mut r = uref("caller", "Handler", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    r.column = 14;
    let found = ResolvedRef::new(&r, "method", 0.8, ResolvedBy::ExactMatch);
    assert_eq!(go_type_position_target(found, &r, &ctx, &GoMemo::default()), None);
}

#[test]
fn bare_foreign_type_moves_to_own_package() {
    // Fork name-matcher.ts:3212-3214.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\ntype Mux struct { tree *node }\n");
    ctx.add_file("tree.go", "package chi\ntype node struct {}\n");
    ctx.add_file("other/node.go", "package other\ntype node struct {}\n");
    ctx.add_node(node("own", NodeKind::Struct, "node", "node", "tree.go", Language::Go, 2));
    ctx.add_node(node("other", NodeKind::Struct, "node", "node", "other/node.go", Language::Go, 2));
    let mut r = uref("mux", "node", EdgeKind::References.into(), "mux.go", Language::Go, 2);
    r.column = 24;
    let found = ResolvedRef::new(&r, "other", 0.8, ResolvedBy::ExactMatch);
    let mut expected = found.clone();
    expected.target_node_id = "own".into();
    assert_eq!(go_type_position_target(found, &r, &ctx, &GoMemo::default()), Some(expected));
}
