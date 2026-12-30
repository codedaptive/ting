// codechi:test rit
use super::count_bundle::count_bundle;
use super::index_test_support::empty_result as empty;
use super::{FileBundle, FileOutcome};
use ::shared::{ExtractionError, FileRecord, Language, Severity};

fn bundle(outcome: FileOutcome, errors: usize) -> FileBundle {
    let error = ExtractionError {
        message: "m".into(),
        file_path: None,
        line: None,
        column: None,
        severity: Severity::Warning,
        code: None,
    };
    FileBundle {
        path: "f".into(),
        outcome,
        nodes: Vec::new(),
        edges: Vec::new(),
        references: Vec::new(),
        record: None,
        errors: vec![error; errors],
        text: None,
    }
}

fn oversize(language: Language) -> FileBundle {
    let mut bundle = bundle(FileOutcome::Oversize, 1);
    bundle.errors[0].message = "File exceeds max size".into();
    bundle.errors[0].file_path = Some("f".into());
    bundle.errors[0].code = Some("size_exceeded".into());
    bundle.record = Some(FileRecord {
        path: "f".into(),
        content_hash: "hash".into(),
        language,
        size: 10_000_000,
        modified_at: 0,
        indexed_at: 0,
        node_count: 0,
        errors: Some(bundle.errors.clone()),
        test_level: None,
        generated: Some(false),
        reads_env: None,
    });
    bundle
}

#[test]
fn oversize_file_level_languages_count_as_indexed() {
    for language in [Language::Yaml, Language::Twig, Language::Properties] {
        let mut result = empty();
        let bundle = oversize(language);
        count_bundle(&mut result, &bundle);
        assert_eq!(result.files_indexed, 1);
        assert_eq!(result.files_skipped, 0);
        assert_eq!(result.errors, bundle.errors);
    }
}

#[test]
fn oversize_other_languages_count_as_skipped() {
    for language in [Language::C, Language::Rust] {
        let mut result = empty();
        let bundle = oversize(language);
        count_bundle(&mut result, &bundle);
        assert_eq!(result.files_indexed, 0);
        assert_eq!(result.files_skipped, 1);
        assert_eq!(result.errors, bundle.errors);
    }
}

#[test]
fn errored_and_empty_are_counted_and_their_diagnostics_are_appended() {
    let mut result = empty();
    let mut errored = bundle(FileOutcome::Errored, 1);
    errored.errors[0].message = "errored diagnostic".into();
    let mut empty_bundle = bundle(FileOutcome::Empty, 1);
    empty_bundle.errors[0].message = "empty diagnostic".into();

    count_bundle(&mut result, &errored);
    assert_eq!((result.files_indexed, result.files_unsupported, result.files_skipped, result.files_errored), (0, 0, 0, 1));
    count_bundle(&mut result, &empty_bundle);
    assert_eq!((result.files_indexed, result.files_unsupported, result.files_skipped, result.files_errored), (0, 0, 1, 1));
    assert_eq!(result.errors, vec![errored.errors[0].clone(), empty_bundle.errors[0].clone()]);
}

#[test]
fn each_outcome_lands_in_its_count_and_errors_are_kept_in_order() {
    let mut result = empty();
    for (outcome, errors) in [
        (FileOutcome::Indexed, 0),
        (FileOutcome::Oversize, 1),
        (FileOutcome::Unsupported, 1),
        (FileOutcome::Skipped, 0),
        (FileOutcome::Deferred, 1),
        (FileOutcome::Failed, 1),
        (FileOutcome::ReadError, 1),
    ] {
        let bundle = if matches!(outcome, FileOutcome::Oversize) {
            oversize(Language::C)
        } else {
            bundle(outcome, errors)
        };
        count_bundle(&mut result, &bundle);
    }
    assert_eq!(
        result.files_indexed, 1,
        "an oversize C file counts as skipped, not indexed"
    );
    assert_eq!(
        (result.files_unsupported, result.files_skipped, result.files_errored),
        (1, 2, 3)
    );
    assert_eq!(result.errors.len(), 5);
    assert_eq!(
        (result.nodes_created, result.edges_created),
        (0, 0),
        "row counts come from the store"
    );
}
