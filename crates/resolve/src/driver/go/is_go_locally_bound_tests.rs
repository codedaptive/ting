// codechi:test rit
use crate::driver::go::{is_go_locally_bound, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn local_declaration_is_visible_after_its_statement() {
    // Fork name-matcher.ts:3359-3372,3404-3406.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nfunc run() {\n init := func(t int) {}\n init(1)\n}\n");
    let mut r = uref("caller", "init", EdgeKind::Calls.into(), "mux.go", Language::Go, 4);
    r.column = 1;
    assert!(is_go_locally_bound(&r, &ctx, &GoMemo::default()));
}

#[test]
fn local_declaration_is_not_visible_before_its_statement() {
    // Fork name-matcher.ts:3359-3372,3404-3406.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nfunc run() {\n init(1)\n init := func(t int) {}\n}\n");
    let mut r = uref("caller", "init", EdgeKind::Calls.into(), "mux.go", Language::Go, 3);
    r.column = 1;
    assert!(!is_go_locally_bound(&r, &ctx, &GoMemo::default()));
}
