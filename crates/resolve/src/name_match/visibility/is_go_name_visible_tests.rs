// codechi:test rit
use super::is_go_name_visible::is_go_name_visible;
use crate::driver::go::GoMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

/// Fork name-matcher.ts:4141: cross-directory visibility requires ASCII uppercase.
#[test]
fn zut_go_route_package_gate_cross_directory_export() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "f", EdgeKind::Calls.into(), "b/use.go", Language::Go, 1);
    for (name, expected) in [("Foo", true), ("foo", false), ("Éclair", false)] {
        let n = node(name, NodeKind::Function, name, name, "a/decl.go", Language::Go, 1);
        assert_eq!(is_go_name_visible(&n, &r, &ctx, &GoMemo::default()), expected, "{name}");
    }
}

/// Fork name-matcher.ts:4142: same-file, member and dotted references bypass clause checks.
#[test]
fn zut_go_route_package_gate_same_file_members_and_dotted_reference() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a/decl.go", "package a\n");
    ctx.add_file("a/use.go", "package a_test\n");
    let r = uref("caller", "foo", EdgeKind::Calls.into(), "a/use.go", Language::Go, 1);
    let same = node("same", NodeKind::Function, "foo", "foo", "a/use.go", Language::Go, 1);
    assert!(is_go_name_visible(&same, &r, &ctx, &GoMemo::default()));
    for kind in [NodeKind::Method, NodeKind::Property, NodeKind::Field, NodeKind::EnumMember] {
        let n = node("member", kind, "foo", "foo", "a/decl.go", Language::Go, 1);
        assert!(is_go_name_visible(&n, &r, &ctx, &GoMemo::default()), "{kind:?}");
    }
    let n = node("func", NodeKind::Function, "foo", "foo", "a/decl.go", Language::Go, 1);
    let dotted = uref("caller", "x.foo", EdgeKind::Calls.into(), "a/use.go", Language::Go, 1);
    assert!(is_go_name_visible(&n, &dotted, &ctx, &GoMemo::default()));
    assert!(!is_go_name_visible(&n, &r, &ctx, &GoMemo::default()));
}

/// Fork name-matcher.ts:4143-4145: equal or unknown package clauses remain visible.
#[test]
fn zut_go_route_package_gate_equal_unknown_and_different_clauses() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a/decl.go", "package a\n");
    ctx.add_file("a/equal.go", "package a\n");
    ctx.add_file("a/no_clause.go", "// no package clause\n");
    ctx.add_file("a/different.go", "package a_test\n");
    let n = node("foo", NodeKind::Function, "foo", "foo", "a/decl.go", Language::Go, 1);
    for (file, expected) in [("a/equal.go", true), ("a/no_clause.go", true), ("a/missing.go", true), ("a/different.go", false)] {
        let r = uref("caller", "foo", EdgeKind::Calls.into(), file, Language::Go, 1);
        assert_eq!(is_go_name_visible(&n, &r, &ctx, &GoMemo::default()), expected, "{file}");
    }
    let missing = node("missing", NodeKind::Function, "foo", "foo", "a/missing.go", Language::Go, 1);
    let r = uref("caller", "foo", EdgeKind::Calls.into(), "a/different.go", Language::Go, 1);
    assert!(is_go_name_visible(&missing, &r, &ctx, &GoMemo::default()));
}

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4146: different clauses require an exported name and an own-directory dot import.
    #[test]
    fn zit_go_route_package_gate_different_clauses_own_dot_import() {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("go.mod", "module example.com/app\n");
        ctx.add_file("a/decl.go", "package a\n");
        ctx.add_file("a/dot_test.go", "package a_test\nimport . \"example.com/app/a\"\n");
        ctx.add_file("a/plain_test.go", "package a_test\n");
        for (name, file, expected) in [("Foo", "a/dot_test.go", true), ("Foo", "a/plain_test.go", false), ("foo", "a/dot_test.go", false)] {
            let n = node(name, NodeKind::Function, name, name, "a/decl.go", Language::Go, 1);
            let r = uref("caller", name, EdgeKind::Calls.into(), file, Language::Go, 1);
            assert_eq!(is_go_name_visible(&n, &r, &ctx, &GoMemo::default()), expected, "{name} {file}");
        }
    }
}
