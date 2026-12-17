// codechi:test zit
use super::assemble_index_build_facts::assemble_index_build_facts;
use super::IndexState;

#[test]
fn zut_no_index_or_stamps_has_no_build_facts() {
    let facts = assemble_index_build_facts(None, None, None, None, 28);
    assert_eq!(facts.state, None);
    assert_eq!(facts.built_with_version, None);
    assert_eq!(facts.built_with_extraction_version, None);
    assert!(!facts.stale);
}

#[test]
fn zut_index_without_extraction_stamp_is_stale() {
    let facts = assemble_index_build_facts(None, None, None, Some(5_000), 28);
    assert_eq!(facts.built_with_extraction_version, None);
    assert!(facts.stale);
}

#[test]
fn zut_older_extraction_stamp_is_stale_and_stamps_are_returned() {
    let facts = assemble_index_build_facts(None, Some(" 0.1.0-custom "), Some("27"), Some(5_000), 28);
    assert_eq!(facts.built_with_version.as_deref(), Some(" 0.1.0-custom "));
    assert_eq!(facts.built_with_extraction_version, Some(27));
    assert!(facts.stale);
}

#[test]
fn zut_equal_extraction_stamp_is_not_stale() {
    let facts = assemble_index_build_facts(None, None, Some("28"), Some(5_000), 28);
    assert_eq!(facts.built_with_extraction_version, Some(28));
    assert!(!facts.stale);
}

#[test]
fn zut_newer_extraction_stamp_is_not_stale() {
    let facts = assemble_index_build_facts(None, None, Some("29"), Some(5_000), 28);
    assert_eq!(facts.built_with_extraction_version, Some(29));
    assert!(!facts.stale);
}

#[test]
fn zut_extraction_stamp_without_index_is_not_stale() {
    let facts = assemble_index_build_facts(None, None, Some("1"), None, 28);
    assert_eq!(facts.built_with_extraction_version, Some(1));
    assert!(!facts.stale);
}

#[test]
fn zut_state_names_are_case_sensitive() {
    for (input, expected) in [
        ("indexing", Some(IndexState::Indexing)),
        ("complete", Some(IndexState::Complete)),
        ("partial", Some(IndexState::Partial)),
        ("failed", Some(IndexState::Failed)),
        ("Complete", None),
        ("unknown", None),
    ] {
        let facts = assemble_index_build_facts(Some(input), None, None, None, 28);
        assert_eq!(facts.state, expected, "state {input:?}");
    }
}

#[test]
fn zut_extraction_stamp_accepts_whitespace_sign_and_leading_digits() {
    for (input, expected) in [(" 28abc", Some(28)), ("\t+29tail", Some(29)), (" -12x", Some(-12))] {
        let facts = assemble_index_build_facts(None, None, Some(input), Some(5_000), 28);
        assert_eq!(facts.built_with_extraction_version, expected, "stamp {input:?}");
    }
}

#[test]
fn zut_extraction_stamp_without_digits_is_absent_and_stale() {
    for input in ["", "  +", "abc28"] {
        let facts = assemble_index_build_facts(None, None, Some(input), Some(5_000), 28);
        assert_eq!(facts.built_with_extraction_version, None, "stamp {input:?}");
        assert!(facts.stale, "stamp {input:?}");
    }
}
