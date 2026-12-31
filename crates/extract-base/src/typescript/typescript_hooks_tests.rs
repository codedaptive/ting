// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:186-241: the hooks the TypeScript configuration wires.
use super::parse_tsjs::{first_of_kind, parse};
use super::TypeScriptExtractor;
use crate::tree_sitter::LanguageHooks;
use ::shared::{Language, NodeKind};

const TS: TypeScriptExtractor = TypeScriptExtractor { language: Language::Typescript };

#[test]
fn ambient_function_follows_the_declaration_rule() {
    let tree = parse("typescript", "declare function f(): void;");
    let signature = first_of_kind(tree.root_node(), "function_signature");
    assert!(TS.is_ambient_function(signature, "a.ts"));
    let tree = parse("typescript", "function f(): void; function f() {}");
    assert!(!TS.is_ambient_function(first_of_kind(tree.root_node(), "function_signature"), "a.ts"));
}

#[test]
fn fields_classify_by_value() {
    let tree = parse("typescript", "class A { f = () => 1; n = 1; }");
    let body = first_of_kind(tree.root_node(), "class_body");
    let kinds: Vec<_> = body.named_children(&mut body.walk()).map(|field| TS.classify_method(field)).collect();
    assert_eq!(kinds, [Some(NodeKind::Method), Some(NodeKind::Property)]);
}

#[test]
fn field_body_resolves_through_the_arrow() {
    let source = "class A { f = () => { go(); }; }";
    let tree = parse("typescript", source);
    let body = TS.resolve_body(first_of_kind(tree.root_node(), "public_field_definition"), "body");
    assert_eq!(body.map(|b| &source[b.byte_range()]), Some("{ go(); }"));
}

#[test]
fn pre_parse_and_re_export_stay_at_the_defaults() {
    let source = "export type * from './types';";
    assert_eq!(TS.pre_parse(source, "a.ts"), source);
    assert!(!TS.re_export_as_written(source));
}
