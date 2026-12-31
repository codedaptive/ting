// codechi:test zut
use super::binding_property::binding_property;

// The fork's `^(?:([A-Za-z_$][\w$]*)|(["'])([^"']*)\2)\s*(?::\s*([\s\S]+?))?\s*(?:=(?![=>])[\s\S]*)?$`,
// 4fdda779 frameworks/react.ts:1910-1913: key, and the pattern it binds (the key when there is no `:`).

#[test]
fn shorthand_binds_its_key() {
    assert_eq!(binding_property("Page"), Some(("Page", "Page")));
    assert_eq!(binding_property("Page = Fallback"), Some(("Page", "Page")));
}

#[test]
fn renamed_property() {
    assert_eq!(binding_property("default: Home"), Some(("default", "Home")));
}

#[test]
fn quoted_key() {
    assert_eq!(binding_property("'default': Home"), Some(("default", "Home")));
}

#[test]
fn renamed_with_default_binds_the_lazy_value() {
    assert_eq!(binding_property("default: Home = X"), Some(("default", "Home")));
}

#[test]
fn mismatched_quotes_are_no_property() {
    assert_eq!(binding_property("'a\": b"), None);
}

#[test]
fn member_expression_is_no_property() {
    assert_eq!(binding_property("a.b"), None);
}
