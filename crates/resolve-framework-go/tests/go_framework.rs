use resolve_framework_api::FrameworkResolver;
use ::resolve_base_model::context::MemoryContext;
use resolve_framework_go::GoFramework;

#[test]
fn extract_exposes_go_routes() {
    let result = GoFramework.extract("main.go", "r.Get(\"/hello\", handler)");
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(result.nodes[0].id, "route:main.go:1:GET:/hello");
    assert_eq!(result.references.len(), 1);
    assert_eq!(result.references[0].reference_name, "handler");
}

#[test]
fn go_mod_detects_without_indexed_go_files() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/m\n");
    assert_eq!(GoFramework.detect(&ctx), Ok(true));
}

#[test]
fn empty_go_mod_without_go_files_does_not_detect() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "");
    assert_eq!(GoFramework.detect(&ctx), Ok(false));
}

#[test]
fn indexed_go_file_detects_without_go_mod() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("cmd/server/main.go", "package main");
    assert_eq!(GoFramework.detect(&ctx), Ok(true));
}
