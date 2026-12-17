// codechi:test rit
use super::GoPackages;
use ::resolve_base::context::MemoryContext;

#[test]
fn walks_to_nearest_module_and_stops_at_root() {
    // Fork index.ts:791-805.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module github.com/go-chi/chi/v5\n");
    ctx.add_disk_file("server/go.mod", "module example.com/server\n");
    let packages = GoPackages::default();
    let nested = packages.nearest_module(&ctx, "server/x/y").unwrap();
    assert_eq!((nested.module_path.as_str(), nested.root_dir.as_str()), ("example.com/server", "server"));
    let root = packages.nearest_module(&ctx, "middleware").unwrap();
    assert_eq!((root.module_path.as_str(), root.root_dir.as_str()), ("github.com/go-chi/chi/v5", ""));
    assert!(GoPackages::default().nearest_module(&MemoryContext::default(), "x/y").is_none());
}
