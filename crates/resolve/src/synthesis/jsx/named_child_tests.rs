// codechi:test rit
use std::cell::OnceCell;

use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

use super::export_memo::ExportMemo;
use super::imports_of::ImportsOf;
use super::jsx_file::JsxFile;
use super::named_child::named_child;

fn card(id: &str, kind: NodeKind, file: &str, language: Language) -> Node {
    node(id, kind, "Card", "Card", file, language, 1)
}

fn child(ctx: &MemoryContext, name: &str, candidates: Vec<Node>) -> Option<String> {
    let (cfg, exports, cell) = (ProjectConfig::default(), ExportMemo::default(), OnceCell::new());
    let f = JsxFile::new(ctx, &cfg, "src/a.jsx", &exports);
    named_child(&f, name, candidates, ImportsOf { cell: &cell, language: Language::Jsx }).map(|n| n.id)
}

#[test]
fn one_candidate_is_the_child_whatever_its_language() {
    // 4fdda779 callback-synthesizer.ts:2213.
    let swift = card("swift", NodeKind::Class, "ios/Card.swift", Language::Swift);
    assert_eq!(child(&MemoryContext::default(), "Card", vec![swift]), Some("swift".into()));
}

#[test]
fn of_several_the_imported_one_then_a_jsx_child_language() {
    // 4fdda779 callback-synthesizer.ts:2214-2219.
    let mut ctx = MemoryContext::default();
    let both = || vec![card("swift", NodeKind::Class, "ios/Card.swift", Language::Swift), card("tsx", NodeKind::Function, "src/x/Card.tsx", Language::Tsx)];
    assert_eq!(child(&ctx, "Card", both()), Some("tsx".into()));
    ctx.add_file("src/a.jsx", "import Card from './Card';");
    ctx.add_file("src/Card.jsx", "export default function Card() {}");
    let mut three = both();
    three.push(card("imported", NodeKind::Function, "src/Card.jsx", Language::Jsx));
    assert_eq!(child(&ctx, "Card", three), Some("imported".into()));
}

#[test]
fn with_none_a_default_import_of_a_modules_one_component() {
    // 4fdda779 callback-synthesizer.ts:2199-2211: `<RNCSegmentedControlNativeComponent>`; a named import is not.
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.jsx", "import Seg from './Seg';\nimport { Named } from './Seg';");
    ctx.add_file("src/Seg.js", "export default requireNativeComponent('RNCSeg');");
    ctx.add_node(node("rnc", NodeKind::Component, "RNCSeg", "RNCSeg", "src/Seg.js", Language::Javascript, 1));
    assert_eq!(child(&ctx, "Seg", vec![]), Some("rnc".into()));
    assert_eq!(child(&ctx, "Named", vec![]), None);
}
