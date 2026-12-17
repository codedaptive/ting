// codechi:test zut
use super::blank_string_literals::blank_string_literals;

#[test]
fn every_string_is_emptied_escapes_included() {
    assert_eq!(
        blank_string_literals(r#"@available(*, message: "use class Foo {") struct A {"#),
        r#"@available(*, message: "") struct A {"#
    );
    assert_eq!(blank_string_literals(r#"f("a \" b", "c")"#), r#"f("", "")"#);
    assert_eq!(blank_string_literals("struct A {"), "struct A {");
}
