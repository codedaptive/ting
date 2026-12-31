// codechi:test rit
//! `dispatch_type_declaration`: the callable, class-like and alias rungs of the declaration ladder in source priority
//! (f2b04c92 tree-sitter.ts:1666-1775). Fixtures parse cleanly as their own grammar.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::test_context::with_context;
use crate::tree_sitter::test_support::Config;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::LanguageExtractor;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::WalkerOptions;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;

fn extract(path: &str, source: &str, native: &Native) -> ExtractionResult {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&native.grammar()).expect("grammar");
    assert!(!parser.parse(source, None).expect("tree").root_node().has_error(), "fixture parse: {source}");
    extract_tree_sitter(path, source, native)
}

fn kinds(result: &ExtractionResult, name: &str) -> Vec<NodeKind> {
    result.nodes.iter().filter(|n| n.name == name).map(|n| n.kind).collect()
}

fn calls_from<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
    let ids: Vec<&str> = result.nodes.iter().filter(|n| n.name == owner).map(|n| n.id.as_str()).collect();
    result
        .unresolved_references
        .iter()
        .filter(|r| ids.contains(&r.from_node_id.as_str()) && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| r.reference_name.as_str())
        .collect()
}

fn python(methods: &'static [&'static str], classes: &'static [&'static str]) -> Native {
    let mut native = Native::new("python", Language::Python);
    native.functions = &["function_definition"];
    native.methods = methods;
    native.classes = classes;
    native
}

// tree-sitter.ts:1666-1775: a node no callable, class-like or alias rung lists is declined.
#[test]
fn a_node_no_rung_lists_is_declined() {
    let declined = with_context("const LIMIT: u8 = 1;", &Config::default(), |ctx, root| {
        ctx.dispatch_type_declaration(root.named_child(0).unwrap()).is_none()
    });
    assert!(declined);
}

// tree-sitter.ts:1668-1676: a function type the method types list is a Method inside a class, a Function outside.
#[test]
fn a_function_type_is_a_method_only_inside_a_class() {
    let source = "def f():\n    pass\n\nclass A:\n    def m(self):\n        pass\n";
    let result = extract("src/a.py", source, &python(&["function_definition"], &["class_definition"]));
    assert_eq!((kinds(&result, "f"), kinds(&result, "m")), (vec![NodeKind::Function], vec![NodeKind::Method]));
}

// tree-sitter.ts:1683: the class rung comes before the method rung, so a node both list is a class.
#[test]
fn the_class_rung_precedes_the_method_rung() {
    let native = python(&["class_definition"], &["class_definition"]);
    let result = extract("src/a.py", "class A:\n    pass\n", &native);
    assert_eq!(kinds(&result, "A"), [NodeKind::Class]);
}

struct Ambient;
impl LanguageHooks for Ambient {
    fn is_ambient_function(&self, _node: Node, _file_path: &str) -> bool {
        true
    }
}

// tree-sitter.ts:1679-1682: a `function_signature` the hook calls ambient is a Function; without it, nothing.
#[test]
fn an_ambient_function_signature_is_a_function_only_when_the_hook_says_so() {
    let source = "declare function f(): void;";
    let mut ambient = Native::new("typescript", Language::Typescript);
    ambient.hooks = Box::new(Ambient);
    let declared = extract("src/a.d.ts", source, &ambient);
    let plain = extract("src/a.ts", source, &Native::new("typescript", Language::Typescript));
    assert_eq!((kinds(&declared, "f"), kinds(&plain, "f")), (vec![NodeKind::Function], vec![]));
}

// tree-sitter.ts:2689-2692: a named class expression is a class; an anonymous one in a class-expression language is
// passed over.
#[test]
fn only_a_named_class_expression_is_a_class() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.classes = &["class"];
    let named = extract("src/a.js", "const X = class A {};", &native);
    let anonymous = extract("src/b.js", "register(class { run() {} });", &native);
    let classes = anonymous.nodes.iter().filter(|n| n.kind == NodeKind::Class).count();
    assert_eq!((kinds(&named, "A"), classes), (vec![NodeKind::Class], 0));
}

fn dart_extensions() -> WalkerOptions {
    WalkerOptions { extra_class_types: &["extension_declaration"], ..WalkerOptions::default() }
}

// tree-sitter.ts:1703-1706: an extra class type is a Class.
#[test]
fn an_extra_class_type_is_a_class() {
    let mut native = Native::new("dart", Language::Dart);
    native.calls = &[];
    native.walker_options = dart_extensions;
    let result = extract("src/a.dart", "extension ReportX on Report {}\n", &native);
    assert_eq!(kinds(&result, "ReportX"), [NodeKind::Class]);
}

struct NotAMethod;
impl LanguageHooks for NotAMethod {
    fn classify_method(&self, _node: Node) -> Option<NodeKind> {
        None
    }
}

// tree-sitter.ts:1720-1723: a method type classified as no method mints nothing, and its children are still walked
// under the class.
#[test]
fn a_declined_method_mints_nothing_and_its_children_walk_under_the_class() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.classes = &["class_declaration"];
    native.methods = &["public_field_definition"];
    native.hooks = Box::new(NotAMethod);
    let result = extract("src/a.ts", "class A { x = make(); }", &native);
    assert_eq!((kinds(&result, "x"), calls_from(&result, "A")), (vec![], vec!["make"]));
}

// tree-sitter.ts:1711-1715: a TS method signature is a method where a type declares it, and nothing in an object
// type literal.
#[test]
fn a_ts_method_signature_is_a_method_only_inside_a_type() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.interfaces = &["interface_declaration"];
    native.methods = &["method_signature"];
    let result = extract("src/a.ts", "interface I { m(): void }\ntype T = { n(): void };", &native);
    assert_eq!((kinds(&result, "m"), kinds(&result, "n")), (vec![NodeKind::Method], vec![]));
}

// tree-sitter.ts:1750-1758: the interface rung comes before the struct rung, so a node both list is an interface.
#[test]
fn the_interface_rung_precedes_the_struct_rung() {
    let mut native = Native::new("rust", Language::Rust);
    native.interfaces = &["struct_item"];
    native.structs = &["struct_item"];
    let result = extract("src/a.rs", "struct S { a: u8 }", &native);
    assert_eq!(kinds(&result, "S"), [NodeKind::Interface]);
}

fn rust_traits() -> WalkerOptions {
    WalkerOptions { interface_kind: Some(NodeKind::Trait), ..WalkerOptions::default() }
}

// tree-sitter.ts:1750-1752, 2883: an interface type takes the configured interface kind.
#[test]
fn an_interface_type_takes_the_configured_interface_kind() {
    let mut native = Native::new("rust", Language::Rust);
    native.interfaces = &["trait_item"];
    native.walker_options = rust_traits;
    let result = extract("src/a.rs", "trait T {}", &native);
    assert_eq!(kinds(&result, "T"), [NodeKind::Trait]);
}

// tree-sitter.ts:1755-1766: struct, union and enum types each take their own kind.
#[test]
fn struct_union_and_enum_types_take_their_kinds() {
    let mut native = Native::new("c", Language::C);
    native.structs = &["struct_specifier"];
    native.unions = &["union_specifier"];
    native.enums = &["enum_specifier"];
    let result = extract("src/a.c", "struct S { int a; };\nunion U { int b; };\nenum E { A };\n", &native);
    assert_eq!(
        [kinds(&result, "S"), kinds(&result, "U"), kinds(&result, "E")],
        [vec![NodeKind::Struct], vec![NodeKind::Union], vec![NodeKind::Enum]]
    );
}
