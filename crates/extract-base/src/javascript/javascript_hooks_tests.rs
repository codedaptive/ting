// codechi:test zit
// Fork 4fdda779 languages/javascript.ts:12, 21-60, 93-102 (#808): field names, kinds and bodies; imports.
use super::JavaScriptExtractor;
use crate::tree_sitter::LanguageHooks;
use crate::typescript::parse_tsjs::{first_of_kind, parse};
use ::shared::{Language, NodeKind};
use crate::tree_sitter::WalkSource;

const JS: JavaScriptExtractor = JavaScriptExtractor { language: Language::Javascript };

#[test]
fn field_name_is_the_property_field() {
    let source = "class A { handler = () => 1; }";
    let tree = parse("javascript", source);
    assert_eq!(JS.resolve_name(first_of_kind(tree.root_node(), "field_definition"), &WalkSource::utf8(source)).as_deref(), Some("handler"));
    assert_eq!(JS.resolve_name(first_of_kind(tree.root_node(), "class_declaration"), &WalkSource::utf8(source)), None);
}

#[test]
fn fields_classify_and_resolve_bodies() {
    let source = "class A { f = throttle(() => { go(); }); n = 1; }";
    let tree = parse("javascript", source);
    let body = first_of_kind(tree.root_node(), "class_body");
    let fields: Vec<_> = body.named_children(&mut body.walk()).collect();
    assert_eq!(fields.iter().map(|f| JS.classify_method(*f)).collect::<Vec<_>>(), [Some(NodeKind::Method), Some(NodeKind::Property)]);
    assert_eq!(JS.resolve_body(fields[0], "body").map(|b| &source[b.byte_range()]), Some("{ go(); }"));
    assert!(JS.resolve_body(fields[1], "body").is_none());
}
