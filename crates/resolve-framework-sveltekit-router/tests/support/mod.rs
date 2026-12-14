use ::resolve_context_memory::MemoryContext;
    use resolve_base_model::test_support::node;
use ::shared_model::{Language, NodeKind};

pub(super) fn add_page(ctx: &mut MemoryContext, file: &str, path: &str) {
    ctx.add_file(file, "");
    ctx.add_node(node(&format!("route:{file}:{path}:1"), NodeKind::Route, path, path, file, Language::Svelte, 1));
}

pub(super) fn project(source: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"devDependencies":{"@sveltejs/kit":"1"}}"#);
    ctx.add_file("src/routes/+page.server.js", source);
    add_page(&mut ctx, "src/routes/login/+page.svelte", "/login");
    add_page(&mut ctx, "src/routes/a/+page.svelte", "/a");
    add_page(&mut ctx, "src/routes/b/+page.svelte", "/b");
    ctx
}
