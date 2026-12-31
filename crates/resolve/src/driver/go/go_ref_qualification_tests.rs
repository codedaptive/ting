// codechi:test rit
use crate::driver::go::{go_ref_qualification, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn utf16_column_selects_the_written_import() {
    // Fork name-matcher.ts:3096-3146; reference columns are UTF-16 units.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nimport \"net/http\"\n// 😀 http.Handler\n");
    let mut r = uref("caller", "Handler", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    r.column = 11;
    let q = go_ref_qualification(&r, &ctx, &GoMemo::default());
    assert_eq!(q.written.as_deref(), Some("http"));
    assert_eq!(q.imported.map(|i| (i.local_name, i.source)), Some(("http".into(), "net/http".into())));
    assert!(q.type_package.is_none());
}

#[test]
fn local_shadow_of_import_is_not_an_import_qualifier() {
    // Fork name-matcher.ts:3128-3144.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nimport \"net/http\"\nfunc f(http *Other) { http.Serve() }\n");
    let mut r = uref("caller", "http.Serve", EdgeKind::Calls.into(), "mux.go", Language::Go, 3);
    r.column = 22;
    let q = go_ref_qualification(&r, &ctx, &GoMemo::default());
    assert!(q.written.is_none());
    assert!(q.imported.is_none());
    assert!(q.type_package.is_none());
}
