// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;

use super::export_memo::ExportMemo;
use super::jsx_file::JsxFile;

#[test]
fn the_files_imports_are_read_once() {
    // 4fdda779 callback-synthesizer.ts:2089: `ctx.getImportMappings(file, language)`.
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.jsx", "import Card from './Card';\nimport { List as L } from './List';");
    let (cfg, exports) = (ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    let read: Vec<(&str, bool)> = f.mappings().iter().map(|m| (m.local_name.as_str(), m.is_default)).collect();
    assert_eq!(read, [("Card", true), ("L", false)]);
    assert_eq!(f.mappings()[1].exported_name, "List");
    assert!(std::ptr::eq(f.mappings(), f.mappings()));
}

#[test]
fn a_file_that_cannot_be_read_imports_nothing() {
    let (ctx, cfg, exports) = (MemoryContext::default(), ProjectConfig::default(), ExportMemo::default());
    assert!(JsxFile::new(&ctx, &cfg, "src/missing.jsx", &exports).mappings().is_empty());
}
