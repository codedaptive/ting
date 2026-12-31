// codechi:test rit
use super::GoPackages;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn context(source: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module github.com/go-chi/chi/v5");
    ctx.add_file("mux.go", source);
    ctx.add_file("middleware/compress.go", "package middleware");
    ctx.add_node(node("middleware", NodeKind::Struct, "Handler", "Handler", "middleware/compress.go", Language::Go, 1));
    ctx
}

#[test]
fn no_dot_import_uses_own_package_even_when_another_has_the_name() {
    // Fork name-matcher.ts:26777-26782.
    let ctx = context("package chi\n");
    assert_eq!(GoPackages::default().bare_type_dir(&ctx, "Handler", "mux.go"), Some(".".into()));
}

#[test]
fn dot_imported_project_type_is_used_unless_own_package_declares_it() {
    // Fork name-matcher.ts:26780-26782.
    let mut ctx = context("package chi\nimport . \"github.com/go-chi/chi/v5/middleware\"\n");
    assert_eq!(GoPackages::default().bare_type_dir(&ctx, "Handler", "mux.go"), Some("middleware".into()));
    ctx.add_node(node("own", NodeKind::TypeAlias, "Handler", "Handler", "mux.go", Language::Go, 2));
    assert_eq!(GoPackages::default().bare_type_dir(&ctx, "Handler", "mux.go"), Some(".".into()));
}

#[test]
fn external_dot_import_makes_unknown_exported_names_indeterminate() {
    // Fork name-matcher.ts:26759,26783-26790.
    let ctx = context("package chi\nimport . \"example.com/external\"\nfunc f() { type Local int }\n// type Ghost int\n");
    let packages = GoPackages::default();
    assert_eq!(packages.bare_type_dir(&ctx, "External", "mux.go"), None);
    assert_eq!(packages.bare_type_dir(&ctx, "Ghost", "mux.go"), None);
    assert_eq!(packages.bare_type_dir(&ctx, "private", "mux.go"), Some(".".into()));
    assert_eq!(packages.bare_type_dir(&ctx, "Local", "mux.go"), Some(".".into()));
}

#[test]
fn relative_or_internal_dot_import_does_not_mark_outside() {
    // Fork name-matcher.ts:26758-26759,26783.
    let ctx = context("package chi\nimport . \"example.com/unknown/internal/pkg\"\n");
    assert_eq!(GoPackages::default().bare_type_dir(&ctx, "Missing", "mux.go"), Some(".".into()));
}
