// codechi:test zit
//! Recovery U2, dispatch sweep: the pinned C/C++ function-like macro rung (f2b04c92 tree-sitter.ts:1596-1604). A
//! `preproc_function_def` is a constant named by its `name` field and signed by the directive's trimmed text; an
//! object-like `#define` is not this rung and mints nothing on its own.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, nodes_named};
use ::shared::Language;
use ::shared::NodeKind;

// Guard (tree-sitter.ts:1596-1604): a C function-like macro is a constant carrying the directive as its signature.
#[test]
fn guard_recovery_u2_a_c_function_like_macro_is_a_constant_signed_by_its_directive() {
    let native = Native::new("c", Language::C);
    let result = extract_checked("src/test.c", "#define TRACE(x) log(x)\n", &native);
    assert_eq!(
        nodes_named(&result, "TRACE"),
        [(NodeKind::Constant, Some("#define TRACE(x) log(x)"))]
    );
}

// Guard (tree-sitter.ts:1596-1604): the rung is the same for C++.
#[test]
fn guard_recovery_u2_a_cpp_function_like_macro_is_a_constant_signed_by_its_directive() {
    let native = Native::new("cpp", Language::Cpp);
    let result = extract_checked("src/test.cpp", "#define TRACE(x) log(x)\n", &native);
    assert_eq!(
        nodes_named(&result, "TRACE"),
        [(NodeKind::Constant, Some("#define TRACE(x) log(x)"))]
    );
}

// Guard (tree-sitter.ts:1596, 2036-2044): an object-like macro is a `preproc_def`, not this rung, and with nothing
// mapped for it the walk mints no node by its name.
#[test]
fn guard_recovery_u2_an_object_like_c_macro_is_not_a_constant() {
    let native = Native::new("c", Language::C);
    let result = extract_checked("src/test.c", "#define LIMIT 4\n", &native);
    assert!(kinds_named(&result, "LIMIT").is_empty());
}
