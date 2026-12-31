// codechi:test rit
use crate::driver::go::{is_go_unknown_qualified, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn unknown_qualifier_is_not_an_import() {
    // Fork name-matcher.ts:3167-3170.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nimport \"net/http\"\ntype Mux struct { field clientv3.KV }\n");
    let mut r = uref("mux", "KV", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    r.column = 33;
    assert!(is_go_unknown_qualified(&r, &ctx, &GoMemo::default()));
}

#[test]
fn known_import_is_not_unknown() {
    // Fork name-matcher.ts:3167-3170.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nimport \"net/http\"\ntype Mux struct { h http.Handler }\n");
    let mut r = uref("mux", "Handler", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    r.column = 25;
    assert!(!is_go_unknown_qualified(&r, &ctx, &GoMemo::default()));
}
