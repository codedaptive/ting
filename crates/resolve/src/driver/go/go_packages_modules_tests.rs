// codechi:test rit
use super::GoPackages;
use ::resolve_base::context::MemoryContext;

#[test]
fn root_and_indexed_go_modules_are_discovered_but_ignored_directories_are_not() {
    // Fork index.ts:814-828.
    let mut ctx = MemoryContext::default();
    for (path, contents) in [("go.mod", "module example.com/root"), ("server/go.mod", "module example.com/server"), ("testdata/go.mod", "module example.com/test"), ("_examples/go.mod", "module example.com/examples"), ("hidden/.internal/go.mod", "module example.com/hidden"), ("unindexed/go.mod", "module example.com/unindexed")] {
        ctx.add_disk_file(path, contents);
    }
    for path in ["mux.go", "middleware/compress.go", "server/x.go", "server/y.go", "testdata/a.go", "_examples/main.go", "hidden/.internal/a.go"] {
        ctx.add_file(path, "package p");
    }
    ctx.add_file("unindexed/a.rs", "");
    let packages = GoPackages::default();
    let modules = packages.modules(&ctx);
    let mut found: Vec<_> = modules.iter().map(|m| (m.module_path.as_str(), m.root_dir.as_str())).collect();
    found.sort();
    assert_eq!(found, vec![("example.com/root", ""), ("example.com/server", "server")]);
}
