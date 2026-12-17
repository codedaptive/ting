// codechi:test zit
//! `cpp_stack_constructions` on native C++ declarations (f2b04c92 tree-sitter.ts:6644-6735, #1035, #1839).

use super::cpp_stack_constructions::cpp_stack_constructions;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

/// Whether the body's first declaration instantiates, and its constructor arities.
fn constructions(declaration: &str) -> (bool, Vec<usize>) {
    let source = format!("void f() {{ {declaration} }}");
    let mut found = (false, Vec::new());
    with_syntax("cpp", &source, |root| {
        let body = find(root, "compound_statement").expect("body");
        found = cpp_stack_constructions(find(body, "declaration").expect("declaration"), &WalkSource::utf8(&source));
    });
    found
}

// Pinned (tree-sitter.ts:6694-6701): `(args)` and `{args}` construct with their argument count.
#[test]
fn initialized_declarator_constructs_with_its_argument_count() {
    assert_eq!(constructions("Calculator calc(0);"), (true, vec![1]));
    assert_eq!(constructions("Widget w{1, 2};"), (true, vec![2]));
    assert_eq!(constructions("ns::Widget w(1, 2);"), (true, vec![2]));
}

// Pinned (tree-sitter.ts:6689-6693): a bare declarator is default construction, which instantiates nothing.
#[test]
fn bare_declarator_is_default_construction() {
    assert_eq!(constructions("Widget w;"), (false, vec![0]));
    assert_eq!(constructions("Widget a, b{1};"), (true, vec![0, 1]));
}

// Pinned (tree-sitter.ts:6674-6682): a primitive type constructs no class.
#[test]
fn primitive_type_constructs_nothing() {
    assert_eq!(constructions("int x(0);"), (false, vec![]));
}

// Pinned (tree-sitter.ts:6688): `extern T x;` declares and constructs nothing.
#[test]
fn extern_declaration_constructs_nothing() {
    assert_eq!(constructions("extern Widget w;"), (false, vec![]));
}

// Pinned (tree-sitter.ts:6694-6696): pointer and function declarators construct nothing (`T c();`).
#[test]
fn pointer_and_function_declarators_construct_nothing() {
    assert_eq!(constructions("Widget* p{};"), (false, vec![]));
    assert_eq!(constructions("Widget c();"), (false, vec![]));
}

// Pinned (tree-sitter.ts:6702-6724): an object array's braces hold elements, each with its own arity, and an
// unfilled bound adds one default construction.
#[test]
fn object_array_elements_each_construct() {
    assert_eq!(constructions("Widget ws[3] = {{1}, {2, 3}};"), (true, vec![1, 2, 0]));
    assert_eq!(constructions("Widget ws[2] = {1, {2, 3}};"), (true, vec![1, 2]));
    assert_eq!(constructions("Widget ws[2];"), (false, vec![0]));
}

// Pinned (tree-sitter.ts:6713-6722): a braced multidimensional array recurses per bracket; an unbraced one needs
// type information and records no element.
#[test]
fn multidimensional_arrays_recurse_only_when_braced() {
    assert_eq!(constructions("Widget g[2][2] = {{1}, {}};"), (true, vec![1, 0, 0]));
    assert_eq!(constructions("Widget g[2][2] = {1, 2, 3, 4};"), (true, vec![]));
}
