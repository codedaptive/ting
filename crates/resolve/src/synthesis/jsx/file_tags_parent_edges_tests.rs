// codechi:test rit
use std::collections::HashSet;

use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

use super::export_memo::ExportMemo;
use super::file_tags::FileTags;
use super::jsx_file::JsxFile;

const TEXT: &str = "function A() { return <><Card/><Card/><List<Item>/></>; }";

fn edges_of(parent: &Node, runs: usize) -> Vec<(String, String, Option<u32>)> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.jsx", TEXT);
    for name in ["Card", "Item"] {
        ctx.add_node(node(name, NodeKind::Function, name, name, &format!("src/{name}.jsx"), Language::Jsx, 1));
    }
    let (cfg, exports) = (ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    let nodes = [parent.clone()];
    let Some(tags) = FileTags::new(&f, &nodes, Some(TEXT), TEXT) else {
        return Vec::new();
    };
    let (mut edges, mut seen) = (Vec::new(), HashSet::new());
    for _ in 0..runs {
        tags.parent_edges(parent, &mut edges, &mut seen);
    }
    edges.into_iter().map(|e| (e.source, e.target, e.line)).collect()
}

fn parent(start: u32) -> Node {
    let mut n = node("a", NodeKind::Function, "A", "A", "src/a.jsx", Language::Jsx, start);
    n.end_line = start;
    n
}

#[test]
fn one_edge_per_child_and_none_for_a_type_argument() {
    // 4fdda779 callback-synthesizer.ts:2745-2791: `<List<Item>` names `Item` only as a type argument; `List` is no
    // node; a pair is pushed once.
    assert_eq!(edges_of(&parent(1), 2), [("a".to_string(), "Card".to_string(), Some(1))]);
}

#[test]
fn a_parent_without_lines_renders_nothing() {
    // 4fdda779 callback-synthesizer.ts:2740: `if (!parent.startLine || !parent.endLine) continue`.
    assert!(edges_of(&parent(0), 1).is_empty());
}
