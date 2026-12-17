// codechi:test zit
use super::is_sink_warning::is_sink_warning;
use super::sink_warning::sink_warning;

#[test]
fn a_sidecar_warning_is_told_from_the_other_warnings_of_a_result() {
    assert!(is_sink_warning(&sink_warning("commit", "disk full")));
    assert!(is_sink_warning(&sink_warning("open", "search sidecar: a newer format")));
    assert!(!is_sink_warning("src/a.rs: could not be read"));
    assert!(!is_sink_warning(""));
}
