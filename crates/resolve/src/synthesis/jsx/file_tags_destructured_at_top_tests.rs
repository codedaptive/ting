// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

use super::export_memo::ExportMemo;
use super::file_tags::FileTags;
use super::jsx_file::JsxFile;

const CODE: &str = "const { Title } = Typography;\nfunction A() { const { Inner } = p; return <Title/>; }";

#[test]
fn a_name_the_file_destructures_at_its_top_and_no_other() {
    // 4fdda779 callback-synthesizer.ts:2724-2738: refine's `const { Title, Text } = Typography`.
    let (ctx, cfg, exports) = (MemoryContext::default(), ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    let nodes = [node("a", NodeKind::Function, "A", "A", "src/a.jsx", Language::Jsx, 2)];
    let tags = FileTags::new(&f, &nodes, Some(CODE), CODE).expect("a file with parents");
    assert!(tags.destructured_at_top("Title"));
    assert!(!tags.destructured_at_top("Inner"));
    assert_eq!(tags.top_binds.borrow().len(), 2);
}

#[test]
fn a_file_without_code_destructures_nothing() {
    // 4fdda779 callback-synthesizer.ts:2725-2726, 2734: read only off code.
    let (ctx, cfg, exports) = (MemoryContext::default(), ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    let nodes = [node("a", NodeKind::Function, "A", "A", "src/a.jsx", Language::Jsx, 2)];
    let tags = FileTags::new(&f, &nodes, None, CODE).expect("a file with parents");
    assert!(!tags.destructured_at_top("Title"));
}
