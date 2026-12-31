// codechi:test zut
use super::test_support::normalized;
use ::shared::Language;
#[test]
fn wrappers_normalize_values_but_not_calls_or_pointer_dereferences() {
    assert_eq!(
        normalized(
            Language::C,
            "void f() { use(&callback); }",
            "pointer_expression"
        ),
        ["callback"]
    );
    assert!(normalized(
        Language::C,
        "void f() { use(*callback); }",
        "pointer_expression"
    )
    .is_empty());
    assert!(normalized(Language::Typescript, "use(callback());", "call_expression").is_empty());
    assert_eq!(
        normalized(
            Language::Csharp,
            "class C { void M() { Use(callback); } }",
            "argument"
        ),
        ["callback"]
    );
}
