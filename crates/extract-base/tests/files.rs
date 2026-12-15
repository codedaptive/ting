use ::shared_model::NodeKind;
use ::source_model::js::js_view;
use extract_base::markup::*;
use shared_model::{EdgeKind, Language, ReferenceKind};

fn node(path: &str, text: &str) -> ::shared_model::Node {
    markup_file_node(path, &js_view(&text.encode_utf16().collect::<Vec<u16>>()), Language::Xml, 7)
}

#[test]
fn the_fork_s_hashed_id_and_the_path_s_last_segment() {
    // Ids and columns from the fork's MyBatisExtractor at f2b04c92, run on the same text and path.
    let n = node("lastline.xml", "<project>\n  <name>\u{e9}t\u{e9}</name></project>");
    assert_eq!(n.id, "file:b2522e2e65666fc771ef180278264ed7");
    assert_eq!((n.kind, n.language), (NodeKind::File, Language::Xml));
    assert_eq!(
        (n.name.as_str(), n.qualified_name.as_str(), n.file_path.as_str()),
        ("lastline.xml", "lastline.xml", "lastline.xml")
    );
    assert_eq!((n.start_line, n.end_line, n.start_column, n.end_column), (1, 2, 0, 28));
    assert_eq!((n.docstring, n.signature, n.updated_at), (None, None, 7));
    assert_eq!(node("src/main/resources/A.xml", "").name, "A.xml");
}

#[test]
fn a_trailing_newline_ends_on_an_empty_last_line() {
    let n = node("a.xml", "<a/>\n");
    assert_eq!((n.end_line, n.end_column), (2, 0));
    let n = node("a.xml", "");
    assert_eq!((n.end_line, n.end_column), (1, 0));
}

#[test]
fn the_end_column_counts_utf16_units() {
    assert_eq!(node("a.xml", "x\n\u{1F600}\r").end_column, 3);
}

#[test]
fn a_path_ending_in_a_slash_is_its_own_name() {
    assert_eq!(node("dir/", "").name, "dir/");
}

#[test]
fn carries_the_language_it_is_given() {
    // The fork's LiquidExtractor hashes the same `generateNodeId(path, 'file', path, 1)`, so the id does not
    // depend on the language.
    let n = markup_file_node("lastline.xml", b"", Language::Liquid, 7);
    assert_eq!(
        (n.id.as_str(), n.language, n.is_exported),
        ("file:b2522e2e65666fc771ef180278264ed7", Language::Liquid, None)
    );
}
#[test]
fn is_a_bare_contains_edge() {
    let edge = contains_edge("file:a.vue", "component:1");
    assert_eq!(
        (edge.source.as_str(), edge.target.as_str(), edge.kind),
        ("file:a.vue", "component:1", EdgeKind::Contains)
    );
    assert_eq!(
        (edge.line, edge.column, edge.metadata, edge.provenance),
        (None, None, None, None)
    );
}
#[test]
fn carries_no_file_language_or_candidates() {
    let r = bare_ref("file:1", "snippets/card.liquid".into(), EdgeKind::References, 3, 2);
    assert_eq!(
        (r.from_node_id.as_str(), r.reference_name.as_str()),
        ("file:1", "snippets/card.liquid")
    );
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::References));
    assert_eq!((r.line, r.column), (3, 2));
    assert_eq!((r.file_path, r.language, r.candidates, r.row_id), (None, None, None, None));
}

#[test]
fn a_markup_symbol_starts_at_the_origin_without_metadata() {
    let n = markup_node("id".into(), NodeKind::Class, "A", "m.A".into(), "m.vue", Language::Vue, 42);
    assert_eq!((n.id.as_str(), n.name.as_str(), n.qualified_name.as_str()), ("id", "A", "m.A"));
    assert_eq!((n.kind, n.file_path.as_str(), n.language, n.updated_at), (NodeKind::Class, "m.vue", Language::Vue, 42));
    assert_eq!((n.start_line, n.start_column, n.end_line, n.end_column), (1, 0, 1, 0));
    assert_eq!((n.docstring, n.signature, n.visibility, n.is_exported), (None, None, None, None));
    assert_eq!((n.is_async, n.is_static, n.is_abstract), (None, None, None));
    assert_eq!((n.decorators, n.type_parameters, n.return_type), (None, None, None));
}

#[test]
fn a_timed_walk_records_elapsed_time_and_a_file_stamp() {
    use extract_base::tree_sitter::{extract_tree_sitter_timed, read_a_tree};
    use std::time::{SystemTime, UNIX_EPOCH};
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
    let mut result = extract_tree_sitter_timed(
        "a.rs", "fn f() {}", &extract_probes::RustFunctions, &extract_base_context::ExtractCancel::new(),
    ).unwrap();
    let end = now_ms();
    assert!(result.duration_ms.is_finite() && result.duration_ms >= 0.0);
    assert!(read_a_tree(&result));
    assert!((start..=end).contains(&result.nodes[0].updated_at));
    result.nodes.retain(|n| n.kind != NodeKind::File);
    assert!(!result.nodes.is_empty());
    assert!(!read_a_tree(&result));
}
