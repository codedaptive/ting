// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

use super::export_memo::ExportMemo;
use super::jsx_file::JsxFile;

#[test]
fn a_modules_export_is_read_once_for_the_pass() {
    // 4fdda779 callback-synthesizer.ts:2590-2602: `exports` is keyed by module and export, misses included.
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/Card.jsx", "export default function Card() {}");
    ctx.add_node(node("card-file", NodeKind::File, "Card.jsx", "Card.jsx", "src/Card.jsx", Language::Jsx, 1));
    ctx.add_node(node("card", NodeKind::Function, "Card", "Card", "src/Card.jsx", Language::Jsx, 1));
    let (cfg, exports) = (ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    assert_eq!(f.export_of("src/Card.jsx", "default").map(|n| n.id), Some("card".into()));
    assert_eq!(f.export_of("src/Card.jsx", "Other"), None);
    assert_eq!(exports.borrow().len(), 2);
}
