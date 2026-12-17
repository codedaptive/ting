// codechi:test rit
use std::rc::Rc;

use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

use super::export_memo::ExportMemo;
use super::file_tags::FileTags;
use super::jsx_file::JsxFile;

fn at(id: &str, kind: NodeKind, (start, end): (u32, u32), (start_column, end_column): (u32, u32)) -> Node {
    let mut n = node(id, kind, id, id, "src/a.jsx", Language::Jsx, start);
    n.end_line = end;
    n.start_column = start_column;
    n.end_column = end_column;
    n
}

#[test]
fn functions_on_the_same_lines_share_one_reading() {
    // 4fdda779 callback-synthesizer.ts:2702-2722: every function of a minified bundle spans its one line.
    let (ctx, cfg, exports) = (MemoryContext::default(), ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    let nodes = [
        at("file", NodeKind::File, (1, 1), (0, 0)),
        at("a", NodeKind::Function, (1, 1), (0, 32)),
        at("twin", NodeKind::Function, (1, 1), (9, 20)),
    ];
    let text = "function A() { return <Card/>; }";
    let tags = FileTags::new(&f, &nodes, Some(text), text).expect("a file with parents");
    assert_eq!(tags.span_of(&nodes[1]).tags, [("Card".to_string(), 1)]);
    assert!(Rc::ptr_eq(&tags.span_of(&nodes[1]), &tags.span_of(&nodes[2])));
}

#[test]
fn a_value_reads_only_the_lines_it_owns() {
    // 4fdda779 callback-synthesizer.ts:2709-2719: a function holds line 2, so the value's reading blanks it.
    let (ctx, cfg, exports) = (MemoryContext::default(), ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    let nodes = [
        at("file", NodeKind::File, (1, 2), (0, 0)),
        at("x", NodeKind::Constant, (1, 2), (6, 32)),
        at("b", NodeKind::Function, (2, 2), (0, 32)),
    ];
    let text = "const X = <Card/>;\nfunction B() { return <List/>; }";
    let tags = FileTags::new(&f, &nodes, Some(text), text).expect("a file with parents");
    assert_eq!(tags.span_of(&nodes[1]).tags, [("Card".to_string(), 1)]);
    assert_eq!(tags.span_of(&nodes[2]).tags, [("List".to_string(), 2)]);
}
