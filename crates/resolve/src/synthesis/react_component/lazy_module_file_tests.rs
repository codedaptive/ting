// codechi:test rit
use super::lazy_module_file::lazy_module_file;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;

// 4fdda779 frameworks/react.ts:474-483: by the loading file's own extensions, else TypeScript's.

#[test]
fn jsx_file_resolves_an_index_jsx() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.jsx", "");
    ctx.add_file("src/MainLayout/index.jsx", "export default function MainLayout() {}");
    let file = lazy_module_file("./MainLayout", "src/App.jsx", &ctx, &ProjectConfig::default());
    assert_eq!(file.as_deref(), Some("src/MainLayout/index.jsx"));
}

#[test]
fn tsx_file_resolves_a_sibling() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.tsx", "");
    ctx.add_file("src/Chart.tsx", "export default function Chart() {}");
    let file = lazy_module_file("./Chart", "src/App.tsx", &ctx, &ProjectConfig::default());
    assert_eq!(file.as_deref(), Some("src/Chart.tsx"));
}

#[test]
fn missing_module_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.tsx", "");
    assert_eq!(lazy_module_file("./Nowhere", "src/App.tsx", &ctx, &ProjectConfig::default()), None);
}
