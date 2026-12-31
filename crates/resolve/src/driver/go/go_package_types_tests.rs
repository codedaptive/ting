// codechi:test rit
use super::go_package_types;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

#[test]
fn selects_only_go_type_declarations_in_exact_package() {
    // Fork name-matcher.ts:25847-25849,25881,25984-25988.
    let ctx = context_of(vec![
        node("root", NodeKind::Struct, "Handler", "Handler", "mux.go", Language::Go, 1),
        node("example", NodeKind::TypeAlias, "Handler", "Handler", "_examples/custom-handler/main.go", Language::Go, 10),
        node("interface", NodeKind::Interface, "Handler", "Handler", "middleware/a.go", Language::Go, 1),
        node("alias", NodeKind::TypeAlias, "Handler", "Handler", "middleware/b.go", Language::Go, 1),
        node("method", NodeKind::Method, "Handler", "X.Handler", "middleware/b.go", Language::Go, 1),
        node("other", NodeKind::Struct, "Handler", "Handler", "middleware/nested/c.go", Language::Go, 1),
        node("wrong_language", NodeKind::Struct, "Handler", "Handler", "middleware/a.rs", Language::Rust, 1),
        node("wrong_name", NodeKind::Struct, "Other", "Other", "middleware/b.go", Language::Go, 1),
    ]);
    let ids: Vec<_> = go_package_types(&ctx, "Handler", "middleware").into_iter().map(|n| n.id).collect();
    assert_eq!(ids, vec!["interface", "alias"]);
    let ids: Vec<_> = go_package_types(&ctx, "Handler", ".").into_iter().map(|n| n.id).collect();
    assert_eq!(ids, vec!["root"]);
}
