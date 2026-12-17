// codechi:test rit
use super::{extract_tree_sitter_with, parser_error_result, read_a_tree};
use crate::{swift::SwiftExtractor, ExtractCancel};
use ::shared::{ExtractionError, ExtractionResult, Language, Severity};

#[test]
fn read_a_tree_identifies_walks_with_a_parsed_tree() {
    let cases = [
        ("grammar not loaded", parser_error_result("a.swift", Language::Swift), false),
        ("budget timeout", ::source_files::parse_timeout_result("a.swift", 5), false),
        // Copies the shape returned by parse_units' private failed function.
        ("null tree", ExtractionResult {
            errors: vec![ExtractionError {
                message: "Parse error: Parser returned null tree".into(),
                file_path: Some("a.swift".into()),
                line: None,
                column: None,
                severity: Severity::Error,
                code: Some("parse_error".into()),
            }],
            ..ExtractionResult::default()
        }, false),
        ("parsed tree", extract_tree_sitter_with(
            "a.swift", "class A {}\n", &SwiftExtractor, &ExtractCancel::new(), 0, false, None,
        ).unwrap(), true),
    ];
    for (name, result, expected) in cases {
        assert_eq!(read_a_tree(&result), expected, "{name}");
    }
}
