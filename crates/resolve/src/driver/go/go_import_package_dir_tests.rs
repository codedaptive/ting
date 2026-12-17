// codechi:test rit
use super::{go_import_package_dir, GoPackages};
use ::resolve_base::context::MemoryContext;

#[test]
fn distinguishes_missing_external_and_project_imports() {
    // Fork name-matcher.ts:25856-25860.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module github.com/go-chi/chi/v5");
    ctx.add_file("mux.go", "package chi\nimport (\n m \"github.com/go-chi/chi/v5/middleware\"\n \"net/http\"\n)\n");
    let packages = GoPackages::default();
    assert_eq!(go_import_package_dir(&ctx, &packages, "missing", "mux.go"), None);
    assert_eq!(go_import_package_dir(&ctx, &packages, "http", "mux.go"), Some(None));
    assert_eq!(go_import_package_dir(&ctx, &packages, "m", "mux.go"), Some(Some("middleware".into())));
}
