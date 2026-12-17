// codechi:test rit
//! Type names the project declares no owner of.

use super::is_undeclared_type_name::is_undeclared_type_name;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_capitalized_name_with_no_owner_of_the_family() {
    let ctx = context_of(vec![
        node(
            "1",
            NodeKind::Class,
            "Store",
            "Store",
            "a.swift",
            Language::Swift,
            1,
        ),
        node(
            "2",
            NodeKind::Enum,
            "Config",
            "Config",
            "a.swift",
            Language::Swift,
            5,
        ),
        node(
            "3",
            NodeKind::Class,
            "Other",
            "Other",
            "a.kt",
            Language::Kotlin,
            1,
        ),
    ]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "b.swift",
        Language::Swift,
        1,
    );
    assert!(!is_undeclared_type_name("Store", &r, &ctx));
    assert!(is_undeclared_type_name("JSONDecoder", &r, &ctx));
    assert!(is_undeclared_type_name("Config", &r, &ctx));
    assert!(is_undeclared_type_name("Other", &r, &ctx));
    assert!(!is_undeclared_type_name("store", &r, &ctx));
}
