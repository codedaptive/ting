// codechi:test rit
use std::cell::OnceCell;

use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

use super::export_memo::ExportMemo;
use super::imports_of::ImportsOf;
use super::jsx_child::jsx_child;
use super::jsx_file::JsxFile;

fn child(ctx: &MemoryContext, name: &str) -> Option<String> {
    let (cfg, exports, cell) = (ProjectConfig::default(), ExportMemo::default(), OnceCell::new());
    let f = JsxFile::new(ctx, &cfg, "src/a.jsx", &exports);
    jsx_child(&f, name, ImportsOf { cell: &cell, language: Language::Jsx }).map(|n| n.id)
}

fn add(ctx: &mut MemoryContext, id: &str, kind: NodeKind, name: &str, file: &str) {
    ctx.add_node(node(id, kind, name, name, file, Language::Jsx, 1));
}

#[test]
fn a_value_the_file_declares_comes_first() {
    // 4fdda779 callback-synthesizer.ts:2183-2184: mantis's `RegisterPage` of another app lost to the file's value.
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.jsx", "const Chart = 1;\nfunction A() { return <Chart/>; }");
    add(&mut ctx, "elsewhere", NodeKind::Function, "Chart", "src/Chart.jsx");
    add(&mut ctx, "value", NodeKind::Constant, "Chart", "src/a.jsx");
    assert_eq!(child(&ctx, "Chart"), Some("value".into()));
}

#[test]
fn a_component_of_the_file_beats_a_namesake() {
    // 4fdda779 callback-synthesizer.ts:2187-2189.
    let mut ctx = MemoryContext::default();
    add(&mut ctx, "elsewhere", NodeKind::Function, "Card", "src/Card.jsx");
    add(&mut ctx, "local", NodeKind::Function, "Card", "src/a.jsx");
    assert_eq!(child(&ctx, "Card"), Some("local".into()));
}

#[test]
fn a_package_import_renders_no_project_node() {
    // 4fdda779 callback-synthesizer.ts:2190: SigNoz's antd `<Button>`.
    let mut ctx = MemoryContext::default();
    ctx.add_file("package.json", r#"{"dependencies":{"antd":"5.0.0"}}"#);
    ctx.add_file("src/a.jsx", "import { Button } from 'antd';");
    add(&mut ctx, "button", NodeKind::Function, "Button", "src/Button.jsx");
    assert_eq!(child(&ctx, "Button"), None);
}

#[test]
fn a_project_module_exporting_no_component_leaves_namesakes_out() {
    // 4fdda779 callback-synthesizer.ts:2191-2197: `export default () => …` names no node, nor does a namesake.
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.jsx", "import Card from './Card';");
    ctx.add_file("src/Card.jsx", "export default () => null;");
    add(&mut ctx, "card-file", NodeKind::File, "Card.jsx", "src/Card.jsx");
    add(&mut ctx, "namesake", NodeKind::Function, "Card", "src/other/Card.jsx");
    assert_eq!(child(&ctx, "Card"), None);
}
