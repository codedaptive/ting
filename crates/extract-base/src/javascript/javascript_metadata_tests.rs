// codechi:test zit
// Fork 4fdda779 languages/javascript.ts:62-92: parameters-only signature, export by statement only, flags.
use super::JavaScriptExtractor;
use crate::tree_sitter::MetadataHooks;
use crate::typescript::parse_tsjs::{first_of_kind, parse};
use ::shared::Language;
use crate::tree_sitter::WalkSource;

const JS: JavaScriptExtractor = JavaScriptExtractor { language: Language::Jsx };

#[test]
fn signature_is_the_parameters_only() {
    let source = "export function greet(name) { return <div>{name}</div>; }";
    let tree = parse("javascript", source);
    assert_eq!(JS.signature(first_of_kind(tree.root_node(), "function_declaration"), &WalkSource::utf8(source)).as_deref(), Some("(name)"));
    let source = "class A { n = 1; }";
    let tree = parse("javascript", source);
    assert_eq!(JS.signature(first_of_kind(tree.root_node(), "field_definition"), &WalkSource::utf8(source)), None);
}

#[test]
fn exported_only_under_an_export_statement() {
    for (source, expected) in [("export const f = () => 1;", Some(true)), ("const f = () => 1;", Some(false))] {
        let tree = parse("javascript", source);
        assert_eq!(JS.is_exported(first_of_kind(tree.root_node(), "arrow_function"), &WalkSource::utf8(source)), expected, "{source}");
    }
}

#[test]
fn async_static_and_const_flags() {
    let tree = parse("javascript", "class A { static async m() {} n() {} }");
    let body = first_of_kind(tree.root_node(), "class_body");
    let flags: Vec<_> = body.named_children(&mut body.walk()).map(|m| (JS.is_async(m), JS.is_static(m))).collect();
    assert_eq!(flags, [(Some(true), Some(true)), (Some(false), Some(false))]);
    let tree = parse("javascript", "const a = 1; let b = 2;");
    assert!(JS.is_const(tree.root_node().named_child(0).unwrap()));
    assert!(!JS.is_const(tree.root_node().named_child(1).unwrap()));
}
