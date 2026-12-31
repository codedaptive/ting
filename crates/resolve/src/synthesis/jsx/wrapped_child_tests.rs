// codechi:test rit
use std::cell::OnceCell;

use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

use super::export_memo::ExportMemo;
use super::imports_of::ImportsOf;
use super::jsx_file::JsxFile;
use super::wrapped_child::wrapped_child;

fn child(ctx: &MemoryContext, name: &str) -> Option<String> {
    let (cfg, exports, cell) = (ProjectConfig::default(), ExportMemo::default(), OnceCell::new());
    let f = JsxFile::new(ctx, &cfg, "src/a.jsx", &exports);
    wrapped_child(&f, name, ImportsOf { cell: &cell, language: Language::Jsx }).map(|n| n.id)
}

#[test]
fn a_component_the_file_declares_is_wrapped() {
    // 4fdda779 callback-synthesizer.ts:2241-2245: a component it declares binds the name.
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.jsx", "const Fancy = memo(Button);\nfunction Button() {}");
    ctx.add_node(node("button", NodeKind::Function, "Button", "Button", "src/a.jsx", Language::Jsx, 2));
    assert_eq!(child(&ctx, "Button"), Some("button".into()));
}

#[test]
fn a_name_the_file_does_not_bind_wraps_nothing() {
    // 4fdda779 callback-synthesizer.ts:2227-2231, 2244: bigbluebutton's `styled(Icon)` took no namesake.
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.jsx", "const Fancy = styled(Icon)``;");
    ctx.add_node(node("icon", NodeKind::Function, "Icon", "Icon", "src/Icon.jsx", Language::Jsx, 1));
    assert_eq!(child(&ctx, "Icon"), None);
}
