//! `missing_symbols`: every branch of the fork's `getIndexHealth` per-file rule, one row each.

use shared_model::{missing_symbols, ExtractionError, FileRecord, Language, MissingSymbols, Severity};

fn error(severity: Severity, code: Option<&str>) -> ExtractionError {
    ExtractionError {
        message: "boom".to_owned(),
        file_path: None,
        line: None,
        column: None,
        severity,
        code: code.map(str::to_owned),
    }
}

fn file(language: Language, node_count: u32, errors: Option<Vec<ExtractionError>>) -> FileRecord {
    FileRecord {
        path: "src/a".to_owned(),
        content_hash: "h".to_owned(),
        language,
        size: 1,
        modified_at: 0,
        indexed_at: 0,
        node_count,
        errors,
        generated: Some(false),
    }
}

#[test]
fn each_file_gets_its_index_health_list() {
    use Language::{Properties, Twig, Typescript, Yaml};
    use MissingSymbols::{NeedsReindex, ParseErrors};
    use Severity::{Error, Warning};
    let grammar_load = || Some(vec![error(Error, Some("parser_error"))]);
    let rows: [(&str, FileRecord, Option<MissingSymbols>); 17] = [
        (
            "parser_error with nodes",
            file(Typescript, 3, grammar_load()),
            Some(NeedsReindex),
        ),
        (
            "parser_error without nodes",
            file(Typescript, 0, grammar_load()),
            Some(NeedsReindex),
        ),
        (
            "parser_error on a file-level language",
            file(Yaml, 0, grammar_load()),
            Some(NeedsReindex),
        ),
        ("yaml, no nodes, no errors", file(Yaml, 0, None), None),
        ("twig, no nodes, no errors", file(Twig, 0, None), None),
        ("properties, no nodes, no errors", file(Properties, 0, None), None),
        (
            "yaml, no nodes, a parse_error",
            file(Yaml, 0, Some(vec![error(Error, Some("parse_error"))])),
            None,
        ),
        (
            "twig, no nodes, an error",
            file(Twig, 0, Some(vec![error(Error, None)])),
            None,
        ),
        ("no nodes, errors None", file(Typescript, 0, None), Some(NeedsReindex)),
        (
            "no nodes, errors empty",
            file(Typescript, 0, Some(vec![])),
            Some(NeedsReindex),
        ),
        (
            "no nodes, kernel_cancelled at Error",
            file(Typescript, 0, Some(vec![error(Error, Some("kernel_cancelled"))])),
            Some(ParseErrors),
        ),
        (
            "no nodes, Error with no code",
            file(Typescript, 0, Some(vec![error(Error, None)])),
            Some(ParseErrors),
        ),
        (
            "no nodes, parse_error warning",
            file(Typescript, 0, Some(vec![error(Warning, Some("parse_error"))])),
            Some(ParseErrors),
        ),
        (
            "no nodes, only another warning",
            file(Typescript, 0, Some(vec![error(Warning, Some("unused"))])),
            None,
        ),
        (
            "nodes, parse_error warning",
            file(Typescript, 2, Some(vec![error(Warning, Some("parse_error"))])),
            Some(ParseErrors),
        ),
        (
            "nodes, kernel_cancelled at Error",
            file(Typescript, 2, Some(vec![error(Error, Some("kernel_cancelled"))])),
            None,
        ),
        ("nodes, no errors", file(Typescript, 2, None), None),
    ];
    for (name, record, expected) in rows {
        assert_eq!(missing_symbols(&record), expected, "{name}");
    }
}
