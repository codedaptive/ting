// codechi:test rit
use super::module_identity_of::module_identity_of;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn the_identity_of_the_nodes_file() {
    let at = |file: &str| {
        module_identity_of(&node(
            "n",
            NodeKind::Struct,
            "A",
            "A",
            file,
            Language::Swift,
            1,
        ))
    };
    assert_eq!(
        at("Sources/Kit/Deep/A.swift").as_deref(),
        Some("Sources/Kit")
    );
    assert_eq!(at("App/A.swift"), None);
}
