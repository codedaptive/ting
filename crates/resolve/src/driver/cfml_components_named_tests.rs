// codechi:test rit
//! `cfml_components_named`: CFML and CFScript classes and interfaces only.

use super::cfml_components_named::cfml_components_named;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{Language, NodeKind};

#[test]
fn zut_cfml_components_named() {
    let ctx = context_of(vec![
        node("class", NodeKind::Class, "User", "a/User.cfc::User", "a/User.cfc", Language::Cfml, 1),
        node("java", NodeKind::Class, "User", "User", "b/User.java", Language::Java, 1),
        node("method", NodeKind::Method, "User", "Svc::User", "c/Svc.cfc", Language::Cfml, 1),
        node("interface", NodeKind::Interface, "User", "d/User.cfc::User", "d/User.cfc", Language::Cfscript, 1),
        node("other", NodeKind::Class, "Users", "e/Users.cfc::Users", "e/Users.cfc", Language::Cfml, 1),
    ]);
    let ids: Vec<String> = cfml_components_named("User", &ctx).into_iter().map(|n| n.id).collect();
    assert_eq!(ids, ["class", "interface"]);
}
