// codechi:test zit
//! Test-only C++ local function-pointer call controls (recovery U3). A bare callee bound in the same enclosing symbol
//! from `&fn` emits one call per recorded target instead of the local. Pins are f2b04c92
//! src/extraction/tree-sitter.ts: the fan-out in extractCall (6496-6514), the binding pass in visitFunctionBody
//! (7567-7594) and recordCppFnPtrBinding (7285-7312).

use super::observe::extract_checked;
use super::recovery_u3_calls_fixture::{c_family, edges_in};
use ::shared::EdgeKind;
use ::shared::Language;

// Pinned (extractCall 6496-6514, recordCppFnPtrBinding 7285-7312): `k` bound from `&kernel_a<int>` and reassigned from
// `&ns::kernel_b` calls both targets in insertion order, template arguments stripped. `y` copied from a bare `g` is
// not an address-of binding, so `y()` keeps its own name.
#[test]
fn recovery_u3_cpp_local_function_pointer_call_fans_out_to_its_bound_targets() {
    let result = extract_checked(
        "src/test.cpp",
        "void f(bool c) { auto k = &kernel_a<int>; if (c) k = &ns::kernel_b; k(1); auto y = g; y(); }",
        &c_family("cpp", Language::Cpp),
    );
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["kernel_a", "ns::kernel_b", "y"]
    );
}

// Pinned (extractCall 6503, bindings are keyed by the calling symbol): a binding made in `f` does not reach a call to
// the same local name in `h`, which keeps its own name. Guard: the bare name is what is emitted today.
#[test]
fn guard_recovery_u3_cpp_function_pointer_binding_does_not_cross_symbols() {
    let result = extract_checked(
        "src/test.cpp",
        "void f() { auto k = &kernel_a; } void h() { k(2); }",
        &c_family("cpp", Language::Cpp),
    );
    assert_eq!(edges_in(&result, "h", EdgeKind::Calls), ["k"]);
}
