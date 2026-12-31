// codechi:test zut
use super::test_support::normalized;
use ::shared::Language;
#[test]
fn member_values_keep_only_the_receiver_shapes_the_resolver_knows() {
    assert_eq!(
        normalized(
            Language::Typescript,
            "use(this.callback);",
            "member_expression"
        ),
        ["this.callback"]
    );
    assert!(normalized(
        Language::Typescript,
        "use(other.callback);",
        "member_expression"
    )
    .is_empty());
    assert_eq!(
        normalized(
            Language::Go,
            "package p\nfunc f() { use(c.store.Fetch) }",
            "selector_expression"
        ),
        ["c.store.Fetch"]
    );
}
