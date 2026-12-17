// codechi:test zit
//! The tag-based file node: hashed id, whole-source span, last path segment as its name.

use super::CfmlExtractor;
use ::kernel::ids::node_id;
use ::shared::{Language, NodeKind};

#[test]
fn zut_create_file_node_spans_the_source_and_returns_its_id() {
    let mut extractor = CfmlExtractor::new("app\\views/page.cfm", "<cfset a()>\n<p>\u{e9}t\u{e9}</p>", Language::Cfml, 5);
    let id = extractor.create_file_node();
    assert_eq!(id, node_id("app\\views/page.cfm", "file", "app\\views/page.cfm", 1));
    let node = &extractor.result.nodes[0];
    assert_eq!((node.id.as_str(), node.kind, node.name.as_str()), (id.as_str(), NodeKind::File, "page.cfm"));
    assert_eq!(node.qualified_name, "app\\views/page.cfm");
    assert_eq!((node.start_line, node.end_line, node.start_column, node.end_column), (1, 2, 0, 10));
    assert_eq!((node.language, node.updated_at, node.is_exported), (Language::Cfml, 5, None));
}

#[test]
fn zut_create_file_node_names_a_backslash_path_by_its_last_segment() {
    let mut extractor = CfmlExtractor::new("a\\b\\Index.cfm", "", Language::Cfml, 0);
    extractor.create_file_node();
    assert_eq!(extractor.result.nodes[0].name, "Index.cfm");
}
