// codechi:test zut
use super::rust_is_primitive_type;

#[test]
fn primitives_do_not_include_std_structs_or_user_types() {
    for name in ["str", "u8", "usize", "i128", "f64", "bool", "char"] {
        assert!(rust_is_primitive_type(name));
    }
    for name in ["String", "Thing", "Self", "T"] {
        assert!(!rust_is_primitive_type(name));
    }
}
