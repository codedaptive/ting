// codechi:test zut
use super::frameworks_named::frameworks_named;

#[test]
fn names_are_selected_in_registry_order_and_unknown_names_are_dropped() {
    let names: Vec<String> = vec!["vapor".into(), "unknown".into(), "rust".into(), "swiftui".into()];
    let frameworks = frameworks_named(&names);
    // Registry order (rust, then swiftui and vapor), not the order named; "unknown" is dropped.
    assert_eq!(frameworks.iter().map(|f| f.name()).collect::<Vec<_>>(), ["rust", "swiftui", "vapor"]);
}
