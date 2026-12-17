// codechi:test zit
use super::index_phase::IndexPhase;

#[test]
fn scanning_label_is_scanning_files() {
    assert_eq!(IndexPhase::Scanning.label(), Some("Scanning files..."));
}

#[test]
fn parsing_label_is_parsing_code() {
    assert_eq!(IndexPhase::Parsing.label(), Some("Parsing code..."));
}

#[test]
fn storing_has_no_label() {
    assert_eq!(IndexPhase::Storing.label(), None);
}

#[test]
fn resolving_label_is_resolving_refs() {
    assert_eq!(IndexPhase::Resolving.label(), Some("Resolving refs..."));
}

#[test]
fn zut_linking_label_is_linking_dynamic_dispatch() {
    assert_eq!(IndexPhase::Linking.label(), Some("Linking dynamic dispatch..."));
}
