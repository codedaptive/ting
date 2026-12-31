// codechi:test rit
//! `dispatch_variable`: the variable-declaration rung (f2b04c92 tree-sitter.ts:1808-1848): file-level variables, a
//! Ruby class-scope constant, and a C/C++ type defined in the declaration's type. Fixtures parse cleanly as their own
//! grammar.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::test_context::with_context;
use crate::tree_sitter::test_support::Config;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::DispatchOutcome;
use crate::tree_sitter::LanguageExtractor;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;

fn extract(path: &str, source: &str, native: &Native) -> ExtractionResult {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&native.grammar()).expect("grammar");
    assert!(!parser.parse(source, None).expect("tree").root_node().has_error(), "fixture parse: {source}");
    extract_tree_sitter(path, source, native)
}

fn kinds(result: &ExtractionResult, name: &str) -> Vec<NodeKind> {
    result.nodes.iter().filter(|n| n.name == name).map(|n| n.kind).collect()
}

fn ruby_class(source: &str) -> ExtractionResult {
    let mut native = Native::new("ruby", Language::Ruby);
    native.classes = &["class"];
    native.variables = &["assignment"];
    extract("src/a.rb", source, &native)
}

fn c_declarations(source: &str) -> ExtractionResult {
    let mut native = Native::new("c", Language::C);
    native.structs = &["struct_specifier"];
    native.variables = &["declaration"];
    native.name = "declarator";
    extract("src/test.c", source, &native)
}

// tree-sitter.ts:1817: a node of no variable type is not this rung's.
#[test]
fn a_node_of_no_variable_type_is_declined() {
    let declined = with_context("const LIMIT: u8 = 1;", &Config::default(), |ctx, root| {
        ctx.dispatch_variable(root.named_child(0).unwrap()).is_none()
    });
    assert!(declined);
}

// tree-sitter.ts:1817-1848: a file-level variable is extracted, then only the capture scan runs.
#[test]
fn a_file_level_variable_is_extracted_and_stops_after_capture() {
    let config = Config { variables: &["const_item"], ..Config::default() };
    let (stopped, extracted) = with_context("const LIMIT: u8 = 1;", &config, |ctx, root| {
        let outcome = ctx.dispatch_variable(root.named_child(0).unwrap());
        (
            matches!(outcome, Some(DispatchOutcome::StopAfterCapture { .. })),
            ctx.result.nodes.iter().any(|n| n.name == "LIMIT"),
        )
    });
    assert_eq!((stopped, extracted), (true, true));
}

// tree-sitter.ts:1817-1822, 2284-2288: a Ruby assignment to a constant in a class body is extracted in the class.
#[test]
fn a_ruby_class_scope_constant_is_extracted_in_its_class() {
    let result = ruby_class("class Q\n  LIMIT = 1\nend\n");
    let limit = result.nodes.iter().find(|n| n.name == "LIMIT").map(|n| n.qualified_name.as_str());
    assert_eq!(limit, Some("Q::LIMIT"));
}

// tree-sitter.ts:1817-1822, 2284-2288: a class-body assignment to a plain local is not a variable of the class.
#[test]
fn a_ruby_class_scope_local_assignment_is_declined() {
    assert!(kinds(&ruby_class("class Q\n  limit = 1\nend\n"), "limit").is_empty());
}

// tree-sitter.ts:2284-2288: another language's class-body assignment has no `constant` left side, whatever its case.
#[test]
fn a_python_class_scope_assignment_is_declined() {
    let mut native = Native::new("python", Language::Python);
    native.classes = &["class_definition"];
    native.variables = &["assignment"];
    let result = extract("src/a.py", "class A:\n    LIMIT = 1\n", &native);
    assert!(kinds(&result, "LIMIT").is_empty());
}

// tree-sitter.ts:1019-1022, 1832-1835: in C a struct defined in a declaration's type is a definition, and the
// variable keeps its own node beside it.
#[test]
fn a_c_struct_defined_in_a_declaration_is_visited_beside_its_variable() {
    let result = c_declarations("struct Foo { int a; } foo = { 1 };");
    assert_eq!((kinds(&result, "Foo"), kinds(&result, "foo")), (vec![NodeKind::Struct], vec![NodeKind::Variable]));
}

// tree-sitter.ts:1833, c-cpp.ts:47: a bodiless specifier in the type is a reference, not a definition.
#[test]
fn a_bodiless_struct_in_a_declaration_defines_nothing() {
    assert!(kinds(&c_declarations("struct Foo foo;"), "Foo").is_empty());
}
