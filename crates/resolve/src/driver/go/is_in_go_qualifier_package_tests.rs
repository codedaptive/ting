// codechi:test rit
use super::{is_in_go_qualifier_package, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

/// Fork 4fdda779, src/resolution/name-matcher.ts:3288-3296.
#[test]
fn mapped_import_accepts_only_candidates_in_its_package_directory() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/project\n");
    ctx.add_file("mux.go", "package project\nimport \"example.com/project/store\"\nvar m store.Manager\n");
    let r = uref("mux", "store.Manager", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    let own = node("own", NodeKind::Struct, "Manager", "Manager", "store/manager.go", Language::Go, 1);
    let other = node("other", NodeKind::Struct, "Manager", "Manager", "other/manager.go", Language::Go, 1);
    let memo = GoMemo::default();
    assert!(is_in_go_qualifier_package(&own, &r, &ctx, &memo));
    assert!(!is_in_go_qualifier_package(&other, &r, &ctx, &memo));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3288-3292.
#[test]
fn method_call_through_import_named_qualifier_bypasses_package_check() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/project\n");
    ctx.add_file("mux.go", "package project\nimport \"example.com/project/store\"\nfunc f() { store.Run() }\n");
    let r = uref("caller", "store.Run", EdgeKind::Calls.into(), "mux.go", Language::Go, 3);
    let candidate = node("method", NodeKind::Method, "Run", "Worker::Run", "other/worker.go", Language::Go, 1);
    assert!(is_in_go_qualifier_package(&candidate, &r, &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3288-3292.
#[test]
fn method_function_reference_bypasses_package_check() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/project\n");
    ctx.add_file("mux.go", "package project\nimport \"example.com/project/store\"\nvar f = store.Run\n");
    let r = uref("caller", "store.Run", ReferenceKind::FunctionRef, "mux.go", Language::Go, 3);
    let candidate = node("method", NodeKind::Method, "Run", "Worker::Run", "other/worker.go", Language::Go, 1);
    assert!(is_in_go_qualifier_package(&candidate, &r, &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3293-3296.
#[test]
fn unmapped_import_does_not_restrict_package() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package project\nimport \"net/http\"\nvar h http.Handler\n");
    let r = uref("caller", "http.Handler", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    let candidate = node("handler", NodeKind::TypeAlias, "Handler", "Handler", "other/h.go", Language::Go, 1);
    assert!(is_in_go_qualifier_package(&candidate, &r, &ctx, &GoMemo::default()));
}
