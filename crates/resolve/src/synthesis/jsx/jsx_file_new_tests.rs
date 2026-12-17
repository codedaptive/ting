// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;

use super::export_memo::ExportMemo;
use super::jsx_file::JsxFile;

#[test]
fn a_new_file_has_read_nothing_yet() {
    // 4fdda779 callback-synthesizer.ts:2618-2622: the file's own values are read on first use.
    let (ctx, cfg, exports) = (MemoryContext::default(), ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    assert_eq!(f.file, "src/a.jsx");
    assert!(f.mappings.get().is_none());
    assert!(f.own_values.borrow().is_empty());
}
