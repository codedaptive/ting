// codechi:test rit
use std::collections::HashSet;

use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Edge, Language, Node, NodeKind};

use super::export_memo::ExportMemo;
use super::jsx_file::JsxFile;
use super::wrapper_edges::wrapper_edges;

fn file(wrapper_kind: NodeKind) -> (MemoryContext, Vec<Node>) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.jsx", "const Fancy = memo(Button);\nfunction Button() {}");
    let mut fancy = node("fancy", wrapper_kind, "Fancy", "Fancy", "src/a.jsx", Language::Jsx, 1);
    fancy.end_line = 1;
    fancy.start_column = 6;
    let mut button = node("button", NodeKind::Function, "Button", "Button", "src/a.jsx", Language::Jsx, 2);
    button.end_line = 2;
    for n in [&fancy, &button] {
        ctx.add_node(n.clone());
    }
    (ctx, vec![fancy, button])
}

fn edges(ctx: &MemoryContext, in_file: &[Node], runs: usize) -> Vec<Edge> {
    let (cfg, exports) = (ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(ctx, &cfg, "src/a.jsx", &exports);
    let (mut edges, mut seen) = (Vec::new(), HashSet::new());
    for _ in 0..runs {
        wrapper_edges(&f, in_file, &mut edges, &mut seen);
    }
    edges
}

#[test]
fn a_wrapper_component_renders_what_it_wraps_once() {
    // 4fdda779 callback-synthesizer.ts:2629-2645: `memo(Button)`, `wrapped: true`, once per pair.
    let (ctx, in_file) = file(NodeKind::Component);
    let found: Vec<(String, String, Option<u32>)> =
        edges(&ctx, &in_file, 2).into_iter().map(|e| (e.source, e.target, e.line)).collect();
    assert_eq!(found, [("fancy".to_string(), "button".to_string(), Some(1))]);
    let metadata = edges(&ctx, &in_file, 1).remove(0).metadata.unwrap_or_default();
    assert_eq!(metadata.get("wrapped"), Some(&serde_json::Value::Bool(true)));
    assert_eq!(metadata.get("via"), Some(&serde_json::Value::from("Button")));
}

#[test]
fn only_a_component_is_a_wrapper() {
    // 4fdda779 callback-synthesizer.ts:2632: `wrapper.kind !== 'component'` is skipped.
    let (ctx, in_file) = file(NodeKind::Function);
    assert_eq!(edges(&ctx, &in_file, 1), vec![]);
}
