// codechi:test rit
use super::{is_go_qualifier_visible, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

/// Fork 4fdda779, src/resolution/name-matcher.ts:3224-3228,3235-3237,4194-4200.
#[test]
fn external_http_handler_cannot_name_a_project_type_in_another_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nimport \"net/http\"\ntype Mux struct { h http.Handler }\n");
    let r = uref("mux", "http.Handler", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    let candidate = node("handler", NodeKind::TypeAlias, "Handler", "Handler", "example/main.go", Language::Go, 1);
    assert!(!is_go_qualifier_visible(&candidate, &r, &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:4194-4202.
#[test]
fn external_context_cannot_name_a_method_even_in_the_same_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("stream.go", "package stream\nimport \"context\"\nfunc f(c context.Context) {}\n");
    let r = uref("caller", "context.Context", EdgeKind::References.into(), "stream.go", Language::Go, 3);
    let candidate = node("method", NodeKind::Method, "Context", "Stream::Context", "stream.go", Language::Go, 1);
    assert!(!is_go_qualifier_visible(&candidate, &r, &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3288-3296,4197-4200.
#[test]
fn project_qualifier_accepts_its_package_but_not_another() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/project\n");
    ctx.add_file("mux.go", "package project\nimport \"example.com/project/store\"\nvar m store.Manager\n");
    let r = uref("mux", "store.Manager", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    let own = node("own", NodeKind::Struct, "Manager", "Manager", "store/manager.go", Language::Go, 1);
    let other = node("other", NodeKind::Struct, "Manager", "Manager", "other/manager.go", Language::Go, 1);
    let memo = GoMemo::default();
    assert!(is_go_qualifier_visible(&own, &r, &ctx, &memo));
    assert!(!is_go_qualifier_visible(&other, &r, &ctx, &memo));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:3224-3228,3293-3296,4199-4200.
#[test]
fn bare_go_name_is_visible() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\ntype Mux struct { h Handler }\n");
    let r = uref("mux", "Handler", EdgeKind::References.into(), "mux.go", Language::Go, 2);
    let candidate = node("handler", NodeKind::TypeAlias, "Handler", "Handler", "handler.go", Language::Go, 1);
    assert!(is_go_qualifier_visible(&candidate, &r, &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:4199-4200.
#[test]
fn non_go_reference_does_not_trigger_go_visibility() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nimport \"net/http\"\nvar h http.Handler\n");
    let r = uref("mux", "http.Handler", EdgeKind::References.into(), "mux.go", Language::Typescript, 3);
    let candidate = node("handler", NodeKind::TypeAlias, "Handler", "Handler", "other/h.go", Language::Go, 1);
    assert!(is_go_qualifier_visible(&candidate, &r, &ctx, &GoMemo::default()));
}

/// Fork 4fdda779, src/resolution/name-matcher.ts:4199-4200.
#[test]
fn non_go_candidate_does_not_trigger_go_visibility() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nimport \"net/http\"\nvar h http.Handler\n");
    let r = uref("mux", "http.Handler", EdgeKind::References.into(), "mux.go", Language::Go, 3);
    let candidate = node("handler", NodeKind::TypeAlias, "Handler", "Handler", "other/h.ts", Language::Typescript, 1);
    assert!(is_go_qualifier_visible(&candidate, &r, &ctx, &GoMemo::default()));
}
