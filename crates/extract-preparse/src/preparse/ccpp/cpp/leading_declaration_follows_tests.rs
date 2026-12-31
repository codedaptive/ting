// codechi:test zut
use super::leading_declaration_follows;

fn check(code: &str) -> bool {
    leading_declaration_follows(code.as_bytes(), 0)
}

#[test]
fn keywords_attributes_constructors_and_declarations_follow() {
    for code in [
        "static int x;",
        "[[nodiscard]] int f();",
        "Any::Impl_::Impl_(",
        "Any::~Any(",
        "absl::string_view name() const",
        "ns::Type<T>* name;",
        "const T& x = y;",
        "Foo const* p;",
        "Ptr<T> Make(int n);",
        "Foo operator==(",
        "std::string ::ns::f(",
    ] {
        assert!(check(code), "{code}");
    }
}

#[test]
fn a_name_alone_does_not() {
    for code in ["value = 0;", "Open(int x);", "const n = 1;", "A::B(", "Foo::Bar::Foo(", "x + y;"] {
        assert!(!check(code), "{code}");
    }
}
