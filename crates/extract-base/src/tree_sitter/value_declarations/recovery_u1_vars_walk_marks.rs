// codechi:test rit
//! Recovery U1, variable initializer walks: a walk under a created symbol marks its initializer walked, so the
//! declaration's function-ref scan does not hand the same function to the file again, and the owner pushed for the
//! walk is popped before the next statement. Each case is asserted through the entry point with its own grammar.

use super::native_fixture::Native;
use super::observe::{extract_checked, refs_from};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;

fn fn_refs_from<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
    let ids: Vec<&str> = result.nodes.iter().filter(|n| n.name == owner).map(|n| n.id.as_str()).collect();
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::FunctionRef && ids.contains(&r.from_node_id.as_str()))
        .map(|r| r.reference_name.as_str())
        .collect()
}

// tree-sitter.ts:4097-4101 with 1848 and 1143-1146: the created variable's walk takes the callback and marks the
// initializer walked, so the declaration scan skips it and the file gets no second reference.
#[test]
fn guard_recovery_u1_js_walked_initializer_callback_belongs_to_the_variable_only() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.functions = &["function_declaration"];
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "function cb() {}\nconst cfg = register(cb);\n", &native);
    assert_eq!(fn_refs_from(&result, "cfg"), ["cb"]);
    assert!(fn_refs_from(&result, "test.js").is_empty());
}

// tree-sitter.ts:4098-4100: the variable is popped after its walk, so a later top-level call is the file's.
#[test]
fn guard_recovery_u1_js_variable_owner_is_popped_before_the_next_statement() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "const a = f();\nh();\n", &native);
    assert_eq!(refs_from(&result, "a", EdgeKind::Calls), ["f"]);
    assert_eq!(refs_from(&result, "test.js", EdgeKind::Calls), ["h"]);
}

// tree-sitter.ts:4146-4150 with 1848 and 1143-1146: the assigned name owns the right side's callback and marks it
// walked, so the file gets none.
#[test]
fn recovery_u1_python_walked_right_side_callback_belongs_to_the_assigned_name_only() {
    let mut native = Native::new("python", Language::Python);
    native.functions = &["function_definition"];
    native.variables = &["assignment"];
    native.calls = &["call"];
    let result = extract_checked("src/app.py", "def cb():\n    pass\n\n\nx = register(cb)\n", &native);
    assert!(fn_refs_from(&result, "app.py").is_empty());
    assert_eq!(fn_refs_from(&result, "x"), ["cb"]);
}

// tree-sitter.ts:4146-4149: a tuple target pushes no owner and pops none, so the file still owns the next tuple's
// right side.
#[test]
fn recovery_u1_python_tuple_target_leaves_the_file_owning_the_next_tuple_right_side() {
    let mut native = Native::new("python", Language::Python);
    native.variables = &["assignment"];
    native.calls = &["call"];
    let result = extract_checked("src/app.py", "a, b = f(), g()\nc, d = k(), m()\n", &native);
    assert_eq!(refs_from(&result, "app.py", EdgeKind::Calls), ["f", "g", "k", "m"]);
}

// tree-sitter.ts:4187-4191 with 1848 and 1143-1146: the spec's variable owns its value's callback and marks the value
// walked, so the file gets none.
#[test]
fn recovery_u1_go_walked_spec_value_callback_belongs_to_the_variable_only() {
    let mut native = Native::new("go", Language::Go);
    native.functions = &["function_declaration"];
    native.variables = &["var_declaration"];
    let result = extract_checked("src/app.go", "package p\n\nfunc cb() {}\n\nvar h = register(cb)\n", &native);
    assert!(fn_refs_from(&result, "app.go").is_empty());
    assert_eq!(fn_refs_from(&result, "h"), ["cb"]);
}

// tree-sitter.ts:4188-4190: each spec's variable is popped after its walk, so the next declaration owns only its own
// call.
#[test]
fn recovery_u1_go_spec_owner_is_popped_before_the_next_declaration() {
    let mut native = Native::new("go", Language::Go);
    native.variables = &["var_declaration"];
    let result = extract_checked("src/app.go", "package p\n\nvar a = f()\nvar b = g()\n", &native);
    assert_eq!(refs_from(&result, "a", EdgeKind::Calls), ["f"]);
    assert_eq!(refs_from(&result, "b", EdgeKind::Calls), ["g"]);
}

// tree-sitter.ts:4342-4348 with 1848 and 1143-1146: the declared static owns its initializer's callback and marks the
// initializer walked, so the file gets none.
#[test]
fn guard_recovery_u1_rust_walked_static_initializer_callback_belongs_to_the_static_only() {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    native.variables = &["static_item"];
    let result = extract_checked("src/app.rs", "fn cb() {}\nstatic S: i32 = register(cb);\n", &native);
    assert_eq!(fn_refs_from(&result, "S"), ["cb"]);
    assert!(fn_refs_from(&result, "app.rs").is_empty());
}

// tree-sitter.ts:4345-4347: the declared const is popped after its walk, so the next const owns only its own call.
#[test]
fn guard_recovery_u1_rust_declared_owner_is_popped_before_the_next_const() {
    let mut native = Native::new("rust", Language::Rust);
    native.variables = &["const_item"];
    let result = extract_checked("src/app.rs", "const A: i32 = f();\nconst B: i32 = g();\n", &native);
    assert_eq!(refs_from(&result, "A", EdgeKind::Calls), ["f"]);
    assert_eq!(refs_from(&result, "B", EdgeKind::Calls), ["g"]);
}
