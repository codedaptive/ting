// codechi:test rit
use crate::driver::go::{go_ref_qualification, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn default_memos_do_not_share_imports_between_contexts() {
    // Fork name-matcher.ts:3100-3101,3125: qualification caches belong to a context.
    let mut first = MemoryContext::default();
    first.add_file("mux.go", "package chi\nimport \"net/http\"\ntype Mux struct { h http.Handler }\n");
    let mut second = MemoryContext::default();
    second.add_file("mux.go", "package chi\ntype Mux struct { h http.Handler }\n");
    let mut a = uref("mux", "Handler", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    a.column = 25;
    let mut b = a.clone();
    b.line = 2;
    assert_eq!(go_ref_qualification(&a, &first, &GoMemo::default()).imported.map(|i| i.source), Some("net/http".into()));
    assert!(go_ref_qualification(&b, &second, &GoMemo::default()).imported.is_none());
}
