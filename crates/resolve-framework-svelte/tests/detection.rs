use resolve_base_model::context::MemoryContext;
use resolve_framework_api::FrameworkResolver;
use resolve_framework_svelte::SvelteFramework;

#[test]
fn invalid_package_json_falls_back_to_indexed_files() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", "{");
    assert!(!SvelteFramework.detect(&ctx).unwrap());
    ctx.add_file("src/App.svelte", "");
    assert!(SvelteFramework.detect(&ctx).unwrap());
}
