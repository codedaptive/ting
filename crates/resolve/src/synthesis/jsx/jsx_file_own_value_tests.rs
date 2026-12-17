// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

use super::export_memo::ExportMemo;
use super::jsx_file::JsxFile;

#[test]
fn a_value_the_file_declares_is_read_once_per_name() {
    // 4fdda779 callback-synthesizer.ts:2617-2622: `ownValues` holds each name's answer, none included.
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.jsx", "const Chart = 1;");
    ctx.add_node(node("chart", NodeKind::Constant, "Chart", "Chart", "src/a.jsx", Language::Jsx, 1));
    let (cfg, exports) = (ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    assert_eq!(f.own_value_of("Chart").map(|own| own.declaration.id), Some("chart".into()));
    assert!(f.own_value_of("Other").is_none());
    assert_eq!(f.own_values.borrow().len(), 2);
}
