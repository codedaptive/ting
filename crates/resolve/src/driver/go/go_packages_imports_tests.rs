// codechi:test rit
use super::GoPackages;
use ::resolve_base::context::MemoryContext;

#[test]
fn reads_file_imports_and_returns_empty_for_unreadable_files() {
    // Fork import-resolver.ts:2326-2375; index.ts:1241-1250.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("mux.go", "package chi\nimport m \"github.com/go-chi/chi/v5/middleware\"\n");
    let packages = GoPackages::default();
    let imports = packages.imports(&ctx, "mux.go");
    let found: Vec<_> = imports.iter().map(|i| (i.local_name.as_str(), i.source.as_str())).collect();
    assert_eq!(found, vec![("m", "github.com/go-chi/chi/v5/middleware")]);
    assert!(packages.imports(&ctx, "missing.go").is_empty());
}
