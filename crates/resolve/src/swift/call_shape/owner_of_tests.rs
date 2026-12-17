// codechi:test rit
use super::owner_of::owner_of;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn the_last_name_of_the_owner_or_none() {
    let at = |q: &str| node("1", NodeKind::Method, "m", q, "A.swift", Language::Swift, 1);
    assert_eq!(owner_of(&at("Outer::Inner::m")), Some("Inner"));
    assert_eq!(owner_of(&at("Kit.Tool::m")), Some("Tool"));
    assert_eq!(owner_of(&at("m")), None);
}
