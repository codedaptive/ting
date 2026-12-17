// codechi:test rit
use super::*;
use ::shared::Language;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_reading_source_preserves_cr_and_rejects_missing_or_outside_paths() {
    let fixture = TestProject::new("source-read", &[("deleted.ts", Language::Typescript, 1)], false);
    let project = fixture.open();
    std::fs::write(fixture.root().join("a.ts"), "  a\r\n\tb\r\n").unwrap();
    let snapshot = read_explore_file(&project, "a.ts").unwrap();
    assert_eq!(snapshot.text, "  a\r\n\tb\r\n");
    assert!(!snapshot.fingerprint.is_empty());
    assert!(!snapshot.stale);
    assert!(read_explore_file(&project, "missing.ts").is_err());
    assert!(read_explore_file(&project, "../a.ts").is_err());
    // An indexed file gone from disk (rule 55): no source, listed stale.
    let gone = read_explore_file(&project, "deleted.ts").unwrap();
    assert_eq!((gone.text.as_str(), gone.stale), ("", true));
}
