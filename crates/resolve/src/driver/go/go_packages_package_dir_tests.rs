// codechi:test rit
use super::GoPackages;
use ::resolve_base::context::MemoryContext;

#[test]
fn maps_imports_using_longest_module_and_callers_own_ignored_module() {
    // Fork index.ts:814-828,1241-1250; go-module.ts:58-81.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module github.com/go-chi/chi/v5");
    ctx.add_disk_file("server/go.mod", "module github.com/go-chi/chi/v5/server");
    ctx.add_disk_file("_examples/go.mod", "module example.com/sample");
    ctx.add_file("mux.go", "package chi");
    ctx.add_file("server/a.go", "package server");
    ctx.add_file("_examples/custom-handler/main.go", "package main");
    let packages = GoPackages::default();
    assert_eq!(packages.package_dir(&ctx, "github.com/go-chi/chi/v5", "mux.go"), Some(".".into()));
    assert_eq!(packages.package_dir(&ctx, "github.com/go-chi/chi/v5/middleware", "mux.go"), Some("middleware".into()));
    assert_eq!(packages.package_dir(&ctx, "github.com/go-chi/chi/v5/server/x", "mux.go"), Some("server/x".into()));
    assert_eq!(packages.package_dir(&ctx, "example.com/sample/x", "_examples/custom-handler/main.go"), Some("_examples/x".into()));
    assert_eq!(packages.package_dir(&ctx, "example.com/sample/x", "mux.go"), None);
    assert_eq!(packages.package_dir(&ctx, "net/http", "mux.go"), None);
}
