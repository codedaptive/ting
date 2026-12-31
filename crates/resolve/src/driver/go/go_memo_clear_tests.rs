// codechi:test rit
use crate::driver::go::{is_go_locally_bound, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn clear_discards_package_and_scope_file_caches() {
    // Fork index.ts:791-828; name-matcher.ts:3408-3419.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nfunc f() {\n init := func() {}\n init()\n}\n");
    let mut memo = GoMemo::default();
    let mut r = uref("caller", "init", EdgeKind::Calls.into(), "mux.go", Language::Go, 4);
    r.column = 1;
    assert!(is_go_locally_bound(&r, &ctx, &memo));
    assert_eq!(memo.packages.lines(&ctx, "mux.go").unwrap()[0], "package chi");
    ctx.add_file("mux.go", "package newer\nfunc f() {\n other := func() {}\n init()\n}\n");
    memo.clear();
    assert!(!is_go_locally_bound(&r, &ctx, &memo));
    assert_eq!(memo.packages.lines(&ctx, "mux.go").unwrap()[0], "package newer");
}
