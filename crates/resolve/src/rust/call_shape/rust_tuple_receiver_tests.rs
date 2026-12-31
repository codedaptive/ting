// codechi:test zut
//! Tuples are parenthesized lists, not calls with multiple arguments.

use super::rust_tuple_receiver;

#[test]
fn u3_a_tuple_has_its_own_comma_not_a_callees_argument_comma() {
    for text in ["(self.ip(), self.port()).", "(v,)", "([1, 2], nested())"] {
        assert!(rust_tuple_receiver(text), "{text}");
    }
    for text in [
        "func(a, b).",
        "macro!(a, b).",
        "(func(a, b)).",
        "(one)",
        "(one, two",
        "call::<T>(a, b).",
    ] {
        assert!(!rust_tuple_receiver(text), "{text}");
    }
}
