use graph_data::health::*;
use shared_model::{ExtractionError, FileRecord, Language, Severity};

fn file(path: &str, nodes: u32, codes: &[&str]) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: String::new(),
        language: Language::Rust,
        size: 0,
        modified_at: 0,
        indexed_at: 0,
        node_count: nodes,
        errors: Some(
            codes
                .iter()
                .map(|code| ExtractionError {
                    message: String::new(),
                    severity: Severity::Warning,
                    code: Some((*code).into()),
                    file_path: None,
                    line: None,
                    column: None,
                })
                .collect(),
        ),
        generated: None,
    }
}

fn categories(f: &FileRecord) -> [bool; 3] {
    [is_no_extractor(f), is_fallback_only(f), is_size_exceeded(f)]
}

#[test]
fn higher_priority_diagnostics_win() {
    let all = ["size_exceeded", "fallback_only", "no_extractor"];
    assert_eq!(categories(&file("f", 0, &all)), [true, false, false]);
    assert_eq!(categories(&file("f", 0, &all[..2])), [false, true, false]);
    assert_eq!(categories(&file("f", 0, &all[..1])), [false, false, true]);
    for code in all {
        for failure in ["parse_error", "parser_error"] {
            assert_eq!(categories(&file("f", 0, &[code, failure])), [false; 3]);
        }
    }
}

#[test]
fn only_fallback_can_keep_nodes() {
    for code in ["no_extractor", "size_exceeded"] {
        assert_eq!(categories(&file("f", 1, &[code])), [false; 3]);
    }
    assert_eq!(categories(&file("f", 1, &["fallback_only", "no_extractor"])), [false, true, false]);
    assert_eq!(categories(&file("f", 1, &["fallback_only", "parse_error"])), [false; 3]);
}

#[test]
fn unrelated_or_absent_diagnostics_do_not_count() {
    let mut f = file("f", 0, &["other"]);
    assert_eq!(categories(&f), [false; 3]);
    f.errors = Some(vec![]);
    assert_eq!(categories(&f), [false; 3]);
    f.errors = None;
    assert_eq!(categories(&f), [false; 3]);
}

#[test]
fn extension_uses_the_last_filename_component() {
    for path in ["", "dir.rs/file", "dir.rs/", ".env", "x.", ".", ".."] {
        assert_eq!(extension_key(path), None, "{path}");
    }
    assert_eq!(extension_key(".env.Test.RS").as_deref(), Some("rs"));
    assert_eq!(extension_key("name.ÉX").as_deref(), Some("Éx"));
}

#[test]
fn extension_tally_counts_each_record() {
    assert!(tally_by_extension([]).is_empty());
    let files = ["one.C", "two.c", ".env", "x.RS", "LICENSE"].map(|path| file(path, 0, &[]));
    assert_eq!(tally_by_extension(&files), [("c".into(), 2), ("rs".into(), 1)].into());
}
