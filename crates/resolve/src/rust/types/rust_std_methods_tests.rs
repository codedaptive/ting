// codechi:test zut
//! Sibling unit tests of `rust_std_methods`: what std itself answers on an owner. `wrapper = true` asks only what precedes
//! deref, so a bare `NonNull` is no deref wrapper at all (it is not `Deref`), while `NonNull`'s own `as_ref`/`as_mut` are
//! std's methods. `Box` lends `as_mut`; `Rc` does not. Lending is the receiver rules' concern, not this list's.

use super::rust_std_methods::rust_std_methods;

#[test]
fn nonnull_answers_as_ref_and_as_mut_as_its_own_std_methods() {
    assert!(rust_std_methods("NonNull", "as_ref", false));
    assert!(rust_std_methods("NonNull", "as_mut", false));
}

/// Enhanced control: a bare `NonNull` is not a `Deref` wrapper, so none of its methods is answered through deref.
#[test]
fn bare_nonnull_is_no_deref_wrapper_for_any_method() {
    for method in ["as_ref", "as_mut", "deref", "deref_mut", "clone"] {
        assert!(
            !rust_std_methods("NonNull", method, true),
            "{method} through NonNull"
        );
    }
}

#[test]
fn box_wraps_its_pointee_as_mut_and_rc_does_not() {
    assert!(rust_std_methods("Box", "as_mut", true));
    assert!(!rust_std_methods("Rc", "as_mut", true));
    assert!(rust_std_methods("Rc", "clone", true));
}
