// codechi:test zit
//! Recovery U2, dispatch: the pinned dispatcher descends into an unmapped wrapper to reach mapped declarations, and
//! reaches a declaration nested in a function body. A C declaration inside a function body is not a file-scope
//! variable (hasFunctionAncestor), so only the file-scope declaration is minted.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named};
use ::shared::Language;
use ::shared::NodeKind;

// Guard, covered (tree-sitter.ts:2036-2044): an unmapped module wrapper is descended into, so the function it holds
// is extracted.
#[test]
fn recovery_u2_dispatch_descends_into_an_unmapped_wrapper() {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    let result = extract_checked("src/test.rs", "mod m { fn f() {} }", &native);
    assert_eq!(kinds_named(&result, "f"), [NodeKind::Function]);
}

// Guard, covered (tree-sitter.ts:7655-7661): a named function declared inside another function's body is extracted
// as a Function.
#[test]
fn recovery_u2_dispatch_reaches_a_declaration_nested_in_a_function_body() {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    let result = extract_checked("src/test.rs", "fn outer() { fn inner() {} }", &native);
    assert_eq!(kinds_named(&result, "inner"), [NodeKind::Function]);
}

// Expected (tree-sitter.ts:341-348, 4230-4241): with function_definition unmapped the dispatcher reaches the local
// declaration itself, and the function-ancestor check alone keeps it from being a variable, while the file-scope one
// is. Asserted as a pair: the file-scope declaration is a positive control for the local's absence.
#[test]
fn recovery_u2_a_c_declaration_inside_a_function_body_mints_no_variable() {
    let mut native = Native::new("c", Language::C);
    native.variables = &["declaration"];
    let result = extract_checked("src/test.c", "int g = 1; void f(void) { int local = 2; }", &native);
    assert_eq!(
        (kinds_named(&result, "g"), kinds_named(&result, "local")),
        (vec![NodeKind::Variable], vec![])
    );
}
