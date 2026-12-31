// codechi:test zut
use super::may_define_cpp_macro_methods;

#[test]
fn passes_a_function_like_define_writing_a_qualified_body() {
    assert!(may_define_cpp_macro_methods(b"#define A(C) inline int C::f() const { return 0; }\n"));
    assert!(may_define_cpp_macro_methods(b"  # define A(C, F) \\\n  int C::F() const \\\n  { return 0; }\n"));
    assert!(may_define_cpp_macro_methods(b"int x;\r\n#define A(C) \\\r\n void C::g() {}\r\n"));
}

#[test]
fn fails_what_cannot_define_one() {
    assert!(!may_define_cpp_macro_methods(b"int x;\n"));
    assert!(!may_define_cpp_macro_methods(b"#define A inline int C::f() {}\n"));
    assert!(!may_define_cpp_macro_methods(b"#define A(x) x::y\n#define B(x) { x }\n"));
    assert!(!may_define_cpp_macro_methods(b"int y; #define A(C) int C::f() {}\n"));
}
