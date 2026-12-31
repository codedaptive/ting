// codechi:test zut
use super::parse_href_expression;

// Fork frameworks/expo-router.ts:369-400.
#[test]
fn zut_literal_expression() {
    assert_eq!(parse_href_expression("'/x'").unwrap().path, "/x");
}

// Fork frameworks/expo-router.ts:369-374.
#[test]
fn zut_typescript_cast_does_not_change_destination() {
    assert_eq!(parse_href_expression("'/x' as any").unwrap().path, "/x");
}

// Fork frameworks/expo-router.ts:377-393.
#[test]
fn zut_ternary_produces_both_arms_in_order() {
    let href = parse_href_expression("cond ? '/a' : '/b'").unwrap();
    assert_eq!(href.path, "/a");
    assert_eq!(href.alternates.iter().map(|a| a.path.as_str()).collect::<Vec<_>>(), ["/b"]);
}

// Fork frameworks/expo-router.ts:350-367,377-393.
#[test]
fn zut_nested_ternary_flattens_all_three_arms_in_order() {
    let href = parse_href_expression("a ? b ? '/x' : '/y' : '/z'").unwrap();
    assert_eq!(href.path, "/x");
    assert_eq!(href.alternates.iter().map(|a| a.path.as_str()).collect::<Vec<_>>(), ["/y", "/z"]);
}

// Fork frameworks/expo-router.ts:395-397.
#[test]
fn zut_object_pathname_is_destination() {
    assert_eq!(parse_href_expression("{ pathname: '/p' }").unwrap().path, "/p");
}

// Fork frameworks/expo-router.ts:398-399.
#[test]
fn zut_identifier_is_not_a_literal() {
    assert!(parse_href_expression("href").is_none());
}
