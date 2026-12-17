// codechi:test rit
use super::index_health;
use shared::{ExtractionError, FileRecord, IndexHealth, Language, Severity};

fn file(path: &str, language: Language, node_count: u32, errors: Option<Vec<ExtractionError>>) -> FileRecord {
    FileRecord {
        path: path.into(), content_hash: "hash".into(), language, size: 1,
        modified_at: 0, indexed_at: 1, node_count, errors, test_level: None, generated: None,
    }
}

fn error(severity: Severity, code: &str) -> ExtractionError {
    ExtractionError { message: "failure".into(), file_path: None, line: None, column: None,
        severity, code: Some(code.into()) }
}

macro_rules! health_test {
    ($name:ident, $file:expr, $needs:expr, $parse:expr) => {
        #[test]
        fn $name() {
            // fork index.ts:2992-3013, queries.ts:4426, grammars.ts:841-843, 911-913
            assert_eq!(index_health(&[$file]), IndexHealth { needs_reindex: $needs, parse_errors: $parse });
        }
    };
}

health_test!(zut_parser_error_with_nodes, file("a", Language::Rust, 3, Some(vec![error(Severity::Warning, "parser_error")])), vec!["a".into()], vec![]);
health_test!(zut_zero_nodes_no_errors, file("a", Language::Rust, 0, None), vec!["a".into()], vec![]);
health_test!(zut_zero_nodes_empty_errors, file("a", Language::Rust, 0, Some(vec![])), vec!["a".into()], vec![]);
health_test!(zut_zero_nodes_yaml, file("a", Language::Yaml, 0, None), vec![], vec![]);
health_test!(zut_zero_nodes_twig, file("a", Language::Twig, 0, None), vec![], vec![]);
health_test!(zut_zero_nodes_properties, file("a", Language::Properties, 0, None), vec![], vec![]);
health_test!(zut_zero_nodes_xml, file("a", Language::Xml, 0, None), vec!["a".into()], vec![]);
health_test!(zut_zero_nodes_error_severity, file("a", Language::Rust, 0, Some(vec![error(Severity::Error, "other")])), vec![], vec!["a".into()]);
health_test!(zut_zero_nodes_warning_only, file("a", Language::Rust, 0, Some(vec![error(Severity::Warning, "other")])), vec![], vec![]);
health_test!(zut_nodes_with_parse_error_warning, file("a", Language::Rust, 3, Some(vec![error(Severity::Warning, "parse_error")])), vec![], vec!["a".into()]);
health_test!(zut_nodes_with_other_error, file("a", Language::Rust, 3, Some(vec![error(Severity::Error, "other")])), vec![], vec![]);
health_test!(zut_healthy_file, file("a", Language::Rust, 3, None), vec![], vec![]);

#[test]
fn zut_zero_nodes_kernel_cancelled_is_a_parse_error() {
    // fork 4fdda779 src/index.ts:3000-3006: a zero-node row with an error at Severity::Error or with the
    // parse_error code is a parse error.
    assert_eq!(index_health(&[file("a", Language::Rust, 0, Some(vec![error(Severity::Error, "kernel_cancelled")]))]),
        IndexHealth { needs_reindex: vec![], parse_errors: vec!["a".into()] });
}

#[test]
fn zut_sorts_both_output_lists_by_path() {
    // fork index.ts:2992-3013, queries.ts:4426
    let files = [
        file("z", Language::Rust, 0, None),
        file("y", Language::Rust, 0, Some(vec![error(Severity::Error, "other")])),
        file("b", Language::Rust, 0, Some(vec![error(Severity::Warning, "parse_error")])),
        file("a", Language::Rust, 0, None),
    ];
    assert_eq!(index_health(&files), IndexHealth {
        needs_reindex: vec!["a".into(), "z".into()],
        parse_errors: vec!["b".into(), "y".into()],
    });
}
