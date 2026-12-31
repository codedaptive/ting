// codechi:test zut
use super::spring_node::spring_node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_spring_node_stamps_the_given_time() {
    let node = spring_node("src/A.kt", 7, Language::Kotlin, NodeKind::Route, 1_234_567);
    assert_eq!(node.updated_at, 1_234_567);
}

// Fork java.ts:258-270,360-379: one line, columns from 0, no optional facts.
#[test]
fn zut_one_line_node_with_no_optional_facts() {
    let n = spring_node("src/A.kt", 7, Language::Kotlin, NodeKind::Route, 0);
    assert_eq!((n.id.as_str(), n.name.as_str(), n.qualified_name.as_str(), n.file_path.as_str()), ("", "", "", "src/A.kt"));
    assert_eq!((n.kind, n.language, n.start_line, n.end_line, n.start_column, n.end_column), (NodeKind::Route, Language::Kotlin, 7, 7, 0, 0));
    assert_eq!((n.docstring, n.signature, n.visibility, n.is_exported), (None, None, None, None));
    assert_eq!((n.is_async, n.is_static, n.is_abstract), (None, None, None));
    assert_eq!((n.decorators, n.type_parameters, n.return_type), (None, None, None));
}
