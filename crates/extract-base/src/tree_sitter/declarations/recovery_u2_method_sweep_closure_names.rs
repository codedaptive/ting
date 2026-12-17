// codechi:test rit
//! Recovery U2, method sweep: the name of a closure or lambda mapped as a function type. The pinned extractNameRaw
//! (f2b04c92 tree-sitter.ts:121-214) returns `<anonymous>` early only for `arrow_function`, `function_expression` and
//! `generator_function` (192-197); every other nameless node falls back to its first identifier-like named child
//! (199-211), and to `<anonymous>` only when it has none (213). So a Rust `closure_expression` or a Python `lambda`
//! whose body is a bare identifier is named by that identifier. With no identifier-like child, it stays anonymous,
//! mints no node and has its body walked under the enclosing owner (extractFunction 2339-2351).

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, refs_from};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;

fn rust_closures(source: &str) -> ExtractionResult {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["closure_expression"];
    extract_checked("src/test.rs", source, &native)
}

fn python_lambdas(source: &str) -> ExtractionResult {
    let mut native = Native::new("python", Language::Python);
    native.functions = &["lambda"];
    native.calls = &["call"];
    extract_checked("src/test.py", source, &native)
}

fn has_function(result: &ExtractionResult) -> bool {
    result.nodes.iter().any(|n| n.kind == NodeKind::Function)
}

// Expected (tree-sitter.ts:199-211, 2373): `|x| x` has no name field; its parameters are a `closure_parameters`
// node, so its first identifier child is the body `x`, which names the function.
#[test]
fn recovery_u2_a_rust_closure_is_named_by_its_identifier_body() {
    let result = rust_closures("const F: fn(u8) -> u8 = |x| x;");
    assert_eq!(kinds_named(&result, "x"), [NodeKind::Function]);
}

// Expected (tree-sitter.ts:199-211, 2373): a closure with no parameters, `|| y`, is named by its identifier body.
#[test]
fn recovery_u2_a_rust_closure_without_parameters_is_named_by_its_identifier_body() {
    let result = rust_closures("const G: fn() -> u8 = || y;");
    assert_eq!(kinds_named(&result, "y"), [NodeKind::Function]);
}

// Guard (tree-sitter.ts:213, 2339-2351): a closure whose body is no identifier (`x + 1`) has no identifier child, so
// it stays anonymous and mints no function.
#[test]
fn guard_recovery_u2_a_rust_closure_with_a_compound_body_stays_anonymous() {
    let result = rust_closures("const H: fn(u8) -> u8 = |x| x + 1;");
    assert!(!has_function(&result));
}

// Expected (tree-sitter.ts:199-211, 2373): `lambda: y` has no name field; its first identifier child is the body
// `y`, which names the function.
#[test]
fn recovery_u2_a_python_lambda_is_named_by_its_identifier_body() {
    let result = python_lambdas("f = lambda: y\n");
    assert_eq!(kinds_named(&result, "y"), [NodeKind::Function]);
}

// Expected (tree-sitter.ts:199-211, 2373): a lambda's parameters are a `lambda_parameters` node, not an identifier,
// so `lambda x: x` is named by its body `x`.
#[test]
fn recovery_u2_a_python_lambda_with_a_parameter_is_named_by_its_identifier_body() {
    let result = python_lambdas("f = lambda x: x\n");
    assert_eq!(kinds_named(&result, "x"), [NodeKind::Function]);
}

// Guard (tree-sitter.ts:213, 2339-2351): a lambda whose body is a call has no identifier child, so it stays anonymous,
// mints no function, and its body's call is the file's.
#[test]
fn guard_recovery_u2_a_python_lambda_with_a_call_body_stays_anonymous_and_its_call_is_the_files() {
    let result = python_lambdas("f = lambda: g()\n");
    assert!(!has_function(&result));
    assert_eq!(refs_from(&result, "test.py", EdgeKind::Calls), ["g"]);
}

// Guard (tree-sitter.ts:213): a Ruby stabby lambda's only named child is its block, so it has no identifier child and
// stays anonymous.
#[test]
fn guard_recovery_u2_a_ruby_stabby_lambda_stays_anonymous() {
    let mut native = Native::new("ruby", Language::Ruby);
    native.functions = &["lambda"];
    let result = extract_checked("src/test.rb", "f = -> { y }\n", &native);
    assert!(!has_function(&result));
}
