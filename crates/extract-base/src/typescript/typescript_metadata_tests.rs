// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:244-296 and extraction.test.ts:470: signature, visibility, flags.
use super::parse_tsjs::{first_of_kind, parse};
use super::TypeScriptExtractor;
use crate::tree_sitter::MetadataHooks;
use ::shared::{Language, Visibility};
use crate::tree_sitter::WalkSource;

const TS: TypeScriptExtractor = TypeScriptExtractor { language: Language::Typescript };

#[test]
fn signature_joins_parameters_and_return_type() {
    for (source, expected) in [
        ("function f(amount: number): Promise<Receipt> {}", Some("(amount: number): Promise<Receipt>")),
        ("function f(a) {}", Some("(a)")),
    ] {
        let tree = parse("typescript", source);
        assert_eq!(TS.signature(first_of_kind(tree.root_node(), "function_declaration"), &WalkSource::utf8(source)).as_deref(), expected);
    }
    let source = "class A { n = 1; }";
    let tree = parse("typescript", source);
    assert_eq!(TS.signature(first_of_kind(tree.root_node(), "public_field_definition"), &WalkSource::utf8(source)), None);
}

#[test]
fn visibility_from_accessibility_modifier() {
    for (source, expected) in [
        ("class A { public m() {} }", Some(Visibility::Public)),
        ("class A { private m() {} }", Some(Visibility::Private)),
        ("class A { protected m() {} }", Some(Visibility::Protected)),
        ("class A { m() {} }", None),
    ] {
        let tree = parse("typescript", source);
        assert_eq!(TS.visibility_in(first_of_kind(tree.root_node(), "method_definition"), &WalkSource::utf8(source)), expected, "{source}");
    }
}

#[test]
fn exported_by_statement_or_ambient_body() {
    for (source, expected) in [
        ("export interface X {}", Some(true)),
        ("declare global { interface X {} }", Some(true)),
        ("interface X {}", Some(false)),
    ] {
        let tree = parse("typescript", source);
        assert_eq!(TS.is_exported(first_of_kind(tree.root_node(), "interface_declaration"), &WalkSource::utf8(source)), expected, "{source}");
    }
}

#[test]
fn async_static_and_const_flags() {
    let tree = parse("typescript", "class A { static async m() {} n() {} }");
    let body = first_of_kind(tree.root_node(), "class_body");
    let flags: Vec<_> = body.named_children(&mut body.walk()).map(|m| (TS.is_async(m), TS.is_static(m))).collect();
    assert_eq!(flags, [(Some(true), Some(true)), (Some(false), Some(false))]);
    let tree = parse("typescript", "const a = 1;");
    assert!(TS.is_const(tree.root_node().named_child(0).unwrap()));
}
