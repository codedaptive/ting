// codechi:test zit
use super::index_phase::IndexPhase;

#[test]
fn scanning_progress_name_is_scanning() {
    assert_eq!(IndexPhase::Scanning.progress_name(), "scanning");
}

#[test]
fn parsing_progress_name_is_parsing() {
    assert_eq!(IndexPhase::Parsing.progress_name(), "parsing");
}

#[test]
fn storing_progress_name_is_storing() {
    assert_eq!(IndexPhase::Storing.progress_name(), "storing");
}

#[test]
fn resolving_progress_name_is_resolving() {
    assert_eq!(IndexPhase::Resolving.progress_name(), "resolving");
}

#[test]
fn zut_linking_progress_name_is_linking() {
    assert_eq!(IndexPhase::Linking.progress_name(), "linking");
}
