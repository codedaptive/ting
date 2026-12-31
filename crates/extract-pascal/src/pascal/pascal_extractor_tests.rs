// codechi:test rit
use super::{pascal_grammar, PascalExtractor};
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks};
use ::shared::{Language, Visibility};
use ::extract_base::tree_sitter::WalkSource;

fn parse(source: &str) -> ::tree_sitter::Tree {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&pascal_grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    assert!(!tree.root_node().has_error());
    tree
}

fn find<'a>(node: ::tree_sitter::Node<'a>, kind: &str, text: &str, source: &str) -> Option<::tree_sitter::Node<'a>> {
    if node.kind() == kind && node.utf8_text(source.as_bytes()).unwrap().contains(text) {
        return Some(node);
    }
    let mut cursor = node.walk();
    let found = node.children(&mut cursor).find_map(|child| find(child, kind, text, source));
    found
}

#[test]
fn configuration_matches_the_fork() {
    let e = PascalExtractor::default();
    assert_eq!(e.language(), Language::Pascal);
    assert_eq!(e.function_types(), ["declProc"]);
    assert_eq!(e.class_types(), ["declClass"]);
    assert_eq!(e.method_types(), ["declProc"]);
    assert_eq!(e.interface_types(), ["declIntf"]);
    assert!(e.struct_types().is_empty());
    assert_eq!(e.enum_types(), ["declEnum"]);
    assert_eq!(e.type_alias_types(), ["declType"]);
    assert_eq!(e.import_types(), ["declUses"]);
    assert_eq!(e.call_types(), ["exprCall"]);
    assert_eq!(e.variable_types(), ["declField", "declConst"]);
    assert_eq!((e.name_field(), e.body_field(), e.params_field(), e.return_field()), ("name", "body", "args", "type"));
    assert!(e.options().signature_as_written);
}

#[test]
#[ignore = "reads fixtures from disk"]
fn preparse_hook_blanks_delphi_parameter_attributes() {
    let source = "unit U; interface procedure P(const [ref] A: Integer); implementation end.";
    let expected = "unit U; interface procedure P(const       A: Integer); implementation end.";
    assert_eq!(PascalExtractor::default().pre_parse(source, "U.pas"), expected);
}

#[test]
#[ignore = "reads fixtures from disk"]
fn return_type_is_bare_identifier_and_procedures_have_none() {
    let source = include_str!("../../fixtures/class.pas");
    let tree = parse(source);
    let e = PascalExtractor::default();
    let make = find(tree.root_node(), "declProc", "Create", source).unwrap();
    let hidden = find(tree.root_node(), "declProc", "Hidden", source).unwrap();
    assert_eq!(e.return_type(make, &WalkSource::utf8(source)).as_deref(), Some("TObj"));
    assert_eq!(e.return_type(hidden, &WalkSource::utf8(source)), None);
    // The hook reads the supplied source, then applies the JS identifier regexp.
    let invalid = source.replacen("TObj; static", "1Obj; static", 1);
    assert_eq!(e.return_type(make, &WalkSource::utf8(&invalid)), None);
    let underscore = source.replacen("TObj; static", "_Obj; static", 1);
    assert_eq!(e.return_type(make, &WalkSource::utf8(&underscore)).as_deref(), Some("_Obj"));
    let trimmed = source.replacen("TObj; static", " Obj; static", 1);
    assert_eq!(e.return_type(make, &WalkSource::utf8(&trimmed)).as_deref(), Some("Obj"));
    let punctuation = source.replacen("TObj; static", "T-oj; static", 1);
    assert_eq!(e.return_type(make, &WalkSource::utf8(&punctuation)), None);
}

#[test]
#[ignore = "reads fixtures from disk"]
fn signature_contains_args_and_return_or_is_absent() {
    let source = "unit U; interface function F(A: Integer): TObj; procedure P; implementation end.";
    let tree = parse(source);
    let e = PascalExtractor::default();
    let f = find(tree.root_node(), "declProc", "function F", source).unwrap();
    let p = find(tree.root_node(), "declProc", "procedure P", source).unwrap();
    assert_eq!(e.signature(f, &WalkSource::utf8(source)).as_deref(), Some("(A: Integer): TObj"));
    assert_eq!(e.signature(p, &WalkSource::utf8(source)), None);
}

#[test]
#[ignore = "reads fixtures from disk"]
fn enclosing_visibility_sections_are_reported() {
    let source = include_str!("../../fixtures/class.pas");
    let tree = parse(source);
    let e = PascalExtractor::default();
    for (kind, name, expected) in [("declField", "FName", Visibility::Private), ("declProc", "Hidden", Visibility::Protected), ("declProc", "Create", Visibility::Public), ("declProc", "Show", Visibility::Public)] {
        assert_eq!(e.visibility(find(tree.root_node(), kind, name, source).unwrap()), Some(expected));
    }
    assert_eq!(e.visibility(tree.root_node()), None);
}

#[test]
#[ignore = "reads fixtures from disk"]
fn is_exported_is_false() {
    let source = include_str!("../../fixtures/class.pas");
    let tree = parse(source);
    let node = find(tree.root_node(), "declProc", "Create", source).unwrap();
    assert_eq!(PascalExtractor::default().is_exported(node, &WalkSource::utf8(source)), Some(false));
}

#[test]
#[ignore = "reads fixtures from disk"]
fn class_keyword_marks_static_routines() {
    let source = include_str!("../../fixtures/class.pas");
    let tree = parse(source);
    let e = PascalExtractor::default();
    assert_eq!(e.is_static(find(tree.root_node(), "declProc", "Create", source).unwrap()), Some(true));
    assert_eq!(e.is_static(find(tree.root_node(), "declProc", "Hidden", source).unwrap()), Some(false));
}

#[test]
#[ignore = "reads fixtures from disk"]
fn only_decl_const_is_const() {
    let source = include_str!("../../fixtures/program.pas");
    let tree = parse(source);
    let e = PascalExtractor::default();
    assert!(e.is_const(find(tree.root_node(), "declConst", "MaxCount", source).unwrap()));
    assert!(!e.is_const(find(tree.root_node(), "declVar", "Counter", source).unwrap()));
}
