// codechi:test zit
use super::FindRelevantContextOptions;
use ::shared::NodeKind;

#[test]
fn unset_kinds_use_high_value_definitions_without_ordinary_imports_or_files() {
    let options = FindRelevantContextOptions::default();
    assert!(options.node_kinds.is_none());
    assert!(options.ordinary_node_kinds().contains(&NodeKind::Union));
    assert!(!options.ordinary_node_kinds().contains(&NodeKind::File));
    assert!(!options.ordinary_node_kinds().contains(&NodeKind::Import));
    assert!(!options.ordinary_node_kinds().contains(&NodeKind::Export));
}

#[test]
fn explicit_empty_kinds_remain_unrestricted_instead_of_using_defaults() {
    let options = FindRelevantContextOptions {
        node_kinds: Some(Vec::new()),
        ..Default::default()
    };
    assert!(options.ordinary_node_kinds().is_empty());
}

#[test]
fn explicit_kinds_are_returned_without_adding_default_definitions() {
    let options = FindRelevantContextOptions {
        node_kinds: Some(vec![NodeKind::Import]),
        ..Default::default()
    };
    assert_eq!(options.ordinary_node_kinds(), &[NodeKind::Import]);
}
