use crate::fixtures::{assert_matches_golden, extract_case, CASES, PREPARSE_CASES};
use extract_base::kernel_parse::extract_file;
use extract_base::KernelError;
use extract_base_records::KERNEL_LANGUAGES;
use shared_model::Language;

#[test]
fn every_kernel_language_matches_its_golden() {
    assert_eq!(CASES.map(|(language, _)| language).as_slice(), KERNEL_LANGUAGES);
    for (language, fixture) in CASES.into_iter().chain(PREPARSE_CASES) {
        assert_matches_golden(language, fixture);
    }
}

/// The torture files in CRLF form extract too, as the fork's parity test checks them (`torture fixture CRLF
/// parity`): the blanking keeps `\r` where it keeps a line ending, so every node keeps its name, lines and start.
#[test]
fn torture_files_extract_with_crlf_line_endings() {
    let places = |r: &::shared_model::ExtractionResult| -> Vec<String> {
        r.nodes.iter().map(|n| format!("{:?} {} {}:{}-{}", n.kind, n.qualified_name, n.start_line, n.start_column, n.end_line)).collect()
    };
    for (language, fixture) in PREPARSE_CASES {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extract-golden/tests/extract/fixtures").join(fixture);
        let crlf = std::fs::read_to_string(path).expect("fixture").replace("\r\n", "\n").replace('\n', "\r\n");
        let lf = extract_case(language, fixture).1;
        let result = extract_file(fixture, &crlf, language).unwrap_or_else(|e| panic!("{fixture} (crlf): {e}"));
        assert_eq!(places(&result), places(&lf), "{fixture}");
    }
}

/// A file with a real parse error still defers after the blanking (the fork's `files with parse errors defer`).
#[test]
fn a_broken_c_file_still_defers() {
    match extract_file("src/broken.c", "void f( {\n  return }} 12 (\n", Language::C) {
        Err(KernelError::Defer(message)) => assert!(message.starts_with("defer:"), "{message}"),
        other => panic!("expected a defer, got {:?}", other.map(|r| r.nodes.len())),
    }
}
