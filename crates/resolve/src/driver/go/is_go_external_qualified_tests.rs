// codechi:test rit
use super::{is_go_external_qualified, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

/// Fork 4fdda779, src/resolution/name-matcher.ts:3224-3228,3235-3237.
#[test]
fn external_import_qualifier_is_external() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nimport \"net/http\"\ntype Mux struct { h http.Handler }\n");
    let r = uref("mux", "http.Handler", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    assert!(is_go_external_qualified(&r, &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3224-3228,3235-3237.
#[test]
fn project_import_qualifier_is_not_external() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/project\n");
    ctx.add_file("mux.go", "package project\nimport \"example.com/project/store\"\nvar m store.Manager\n");
    let r = uref("mux", "store.Manager", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    assert!(!is_go_external_qualified(&r, &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3224-3228.
#[test]
fn bare_name_is_not_external() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\ntype Mux struct { h Handler }\n");
    let r = uref("mux", "Handler", EdgeKind::References.into(), "mux.go", Language::Go, 2);
    assert!(!is_go_external_qualified(&r, &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3224-3228.
#[test]
fn shadowing_variable_with_external_type_is_external() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nimport \"net/http\"\nfunc f(http *http.Client) { http.Do() }\n");
    let mut r = uref("caller", "http.Do", EdgeKind::Calls.into(), "mux.go", Language::Go, 3);
    // The `http` of `http.Do()` inside the body, where the parameter shadows the import: only `type_package` is set.
    r.column = 28;
    assert!(is_go_external_qualified(&r, &ctx, &GoMemo::default()));
}
