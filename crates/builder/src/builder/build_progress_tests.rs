// codechi:test rit
use super::BuildProgress;
use ::index::IndexPhase;

fn progress(phase: IndexPhase, current: usize, total: usize, file: Option<&str>) -> BuildProgress {
    BuildProgress { phase, current, total, current_file: file.map(str::to_string) }
}

#[test]
fn a_report_is_written_and_read_with_its_phase_name_and_its_file_only_when_there_is_one() {
    let rows = [
        (progress(IndexPhase::Scanning, 1, 0, Some("src/a.rs")), r#"{"phase":"scanning","current":1,"total":0,"currentFile":"src/a.rs"}"#),
        (progress(IndexPhase::Parsing, 12, 40, Some("src/a.rs")), r#"{"phase":"parsing","current":12,"total":40,"currentFile":"src/a.rs"}"#),
        (progress(IndexPhase::Storing, 3, 40, None), r#"{"phase":"storing","current":3,"total":40}"#),
        (progress(IndexPhase::Resolving, 0, 9, None), r#"{"phase":"resolving","current":0,"total":9}"#),
        (progress(IndexPhase::Linking, 2, 2, None), r#"{"phase":"linking","current":2,"total":2}"#),
    ];
    for (report, line) in rows {
        assert_eq!(serde_json::to_string(&report).unwrap(), line, "{line}");
        assert_eq!(serde_json::from_str::<BuildProgress>(line).unwrap(), report, "{line}");
    }
}

#[test]
fn a_phase_with_no_progress_name_does_not_read() {
    for line in [
        r#"{"phase":"indexing","current":1,"total":2}"#,
        r#"{"phase":"Parsing","current":1,"total":2}"#,
        r#"{"phase":"","current":1,"total":2}"#,
    ] {
        assert!(serde_json::from_str::<BuildProgress>(line).is_err(), "{line}");
    }
}
