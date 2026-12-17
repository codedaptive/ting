// codechi:test zit
//! Tag nodes span their tag, in the file's language, with collision-safe ids.

use super::test_support::with_first;
use super::CfmlExtractor;
use ::kernel::ids::node_id;
use ::shared::{Language, NodeKind};

#[test]
fn zut_tag_node_spans_its_syntax_with_the_allocated_id() {
    let source = "<cfcomponent>\n<cffunction name=\"a\"><cfreturn 1>\n</cffunction>\n</cfcomponent>\n";
    let mut extractor = CfmlExtractor::new("m/S.cfc", source, Language::Cfscript, 7);
    let node = with_first(source, "cf_function_tag", |tag| extractor.tag_node(NodeKind::Method, "a", "S::a".into(), tag));
    assert_eq!(node.id, node_id("m/S.cfc", "method", "a", 2));
    assert_eq!((node.start_line, node.start_column, node.end_line, node.end_column), (2, 0, 3, 13));
    assert_eq!((node.kind, node.name.as_str(), node.qualified_name.as_str()), (NodeKind::Method, "a", "S::a"));
    assert_eq!((node.language, node.file_path.as_str(), node.updated_at), (Language::Cfscript, "m/S.cfc", 7));
}

#[test]
fn zut_a_second_tag_of_one_name_on_one_line_gets_a_column_suffix() {
    let source = "<cfinclude template=\"a.cfm\"><cfinclude template=\"a.cfm\">";
    let mut extractor = CfmlExtractor::new("p.cfm", source, Language::Cfml, 0);
    let first = with_first(source, "cf_selfclose_tag", |tag| extractor.tag_node(NodeKind::Import, "a.cfm", "a.cfm".into(), tag));
    let second = with_first(source, "program", |root| {
        let tag = root.named_child(1).unwrap();
        extractor.tag_node(NodeKind::Import, "a.cfm", "a.cfm".into(), tag)
    });
    assert_eq!(first.id, node_id("p.cfm", "import", "a.cfm", 1));
    assert_eq!(second.id, format!("{}:28", first.id));
}
