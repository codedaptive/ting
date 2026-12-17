// codechi:test rit
//! One test per kernel language: its fixture against its golden; and the C and C++ torture files the `preParse`
//! blanking opens to the kernel.

use crate::golden_case::{assert_matches_golden, canon, extract_case, golden_path, CASES, PREPARSE_CASES};
use ::extract::extract_file;
use ::extract_base::KernelError;
use ::extract_base::KERNEL_LANGUAGES;
use ::shared::Language;

macro_rules! golden_tests {
    ($($name:ident => $language:expr),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let (_, fixture) = CASES.iter().find(|(l, _)| *l == $language).expect("a case for the language");
                assert_matches_golden($language, fixture);
            }
        )+
    };
}

golden_tests! {
    typescript => Language::Typescript,
    tsx => Language::Tsx,
    javascript => Language::Javascript,
    jsx => Language::Jsx,
    java => Language::Java,
    python => Language::Python,
    go => Language::Go,
    c => Language::C,
    cpp => Language::Cpp,
    rust => Language::Rust,
    csharp => Language::Csharp,
    ruby => Language::Ruby,
    php => Language::Php,
    swift => Language::Swift,
    kotlin => Language::Kotlin,
    r => Language::R,
    lua => Language::Lua,
    luau => Language::Luau,
    scala => Language::Scala,
    dart => Language::Dart,
}

#[test]
fn torture_c_extracts_after_preparse() {
    assert_matches_golden(Language::C, "torture.c");
}

#[test]
fn torture_cpp_extracts_after_preparse() {
    assert_matches_golden(Language::Cpp, "torture.cpp");
}

#[test]
fn torture_hpp_extracts_after_preparse() {
    assert_matches_golden(Language::Cpp, "torture.hpp");
}

/// The torture files in CRLF form extract too, as the fork's parity test checks them (`torture fixture CRLF
/// parity`): the blanking keeps `\r` where it keeps a line ending, so every node keeps its name, lines and start.
#[test]
fn torture_files_extract_with_crlf_line_endings() {
    let places = |r: &::shared::ExtractionResult| -> Vec<String> {
        r.nodes.iter().map(|n| format!("{:?} {} {}:{}-{}", n.kind, n.qualified_name, n.start_line, n.start_column, n.end_line)).collect()
    };
    for (language, fixture) in PREPARSE_CASES {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/extract/fixtures").join(fixture);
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

#[test]
fn every_kernel_language_has_a_case() {
    let cased: Vec<Language> = CASES.iter().map(|(l, _)| *l).collect();
    assert_eq!(cased, KERNEL_LANGUAGES.to_vec());
}

/// Rewrites every golden from the current extraction. Run on purpose only, after checking that a change in the
/// output is intended: `make zone-test-one DIR=crates/extract/tests/extract CARGO_TEST_ARGS="write_goldens -- --ignored"`.
#[test]
#[ignore]
fn write_goldens() {
    for (language, fixture) in CASES.into_iter().chain(PREPARSE_CASES) {
        let (fixture, result) = extract_case(language, fixture);
        let text = serde_json::to_string_pretty(&canon(&result)).expect("JSON") + "\n";
        std::fs::write(golden_path(&fixture), text).expect("write golden");
    }
}
