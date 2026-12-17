// codechi:test rit
use super::GoPackages;
use ::resolve_base::context::MemoryContext;

fn context(source: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module github.com/go-chi/chi/v5");
    ctx.add_file("mux.go", source);
    ctx
}

#[test]
fn project_dot_imports_give_directories_in_import_order() {
    // Fork name-matcher.ts:26754-26757.
    let ctx = context("package chi\nimport . \"github.com/go-chi/chi/v5/middleware\"\nimport (\n . \"github.com/go-chi/chi/v5\"\n)\n");
    let dots = GoPackages::default().dot_imports(&ctx, "mux.go");
    assert_eq!(dots.dirs, vec!["middleware".to_string(), ".".to_string()]);
    assert!(!dots.outside);
}

#[test]
fn only_an_external_path_marks_outside() {
    // Fork name-matcher.ts:26758-26759.
    let ctx = context("import . \"./local\"\nimport . \"example.com/x/internal/y\"\n");
    assert!(!GoPackages::default().dot_imports(&ctx, "mux.go").outside);
    let ctx = context("import . \"github.com/onsi/gomega\"\n");
    let dots = GoPackages::default().dot_imports(&ctx, "mux.go");
    assert!(dots.outside);
    assert!(dots.dirs.is_empty());
}

#[test]
fn reading_stops_at_the_first_other_declaration() {
    // Fork name-matcher.ts:26752-26753.
    let ctx = context("package chi\nfunc f() {}\nimport . \"github.com/onsi/gomega\"\n");
    assert!(!GoPackages::default().dot_imports(&ctx, "mux.go").outside);
}

#[test]
fn an_unreadable_file_dot_imports_nothing() {
    // Fork name-matcher.ts:26751.
    let dots = GoPackages::default().dot_imports(&MemoryContext::default(), "missing.go");
    assert!(dots.dirs.is_empty() && !dots.outside);
}
