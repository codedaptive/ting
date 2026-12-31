// codechi:test zut
use super::markup_node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn sets_the_given_fields_and_leaves_the_rest_unset() {
    let node = markup_node("method:1".into(), NodeKind::Method, "go", "A::go".into(), "a.vue", Language::Vue, 7);
    assert_eq!((node.id.as_str(), node.name.as_str(), node.qualified_name.as_str()), ("method:1", "go", "A::go"));
    assert_eq!((node.file_path.as_str(), node.language, node.updated_at), ("a.vue", Language::Vue, 7));
    assert_eq!((node.start_line, node.end_line, node.start_column, node.end_column), (1, 1, 0, 0));
    assert_eq!(node.is_exported, None);
    assert_eq!(node.signature, None);
}
