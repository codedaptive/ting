use super::*;

#[test]
fn source_files_count_as_code_and_data_files_and_ignored_paths_as_data() {
    let rows = [
        ("nothing", Records::default(), (0, 0)),
        ("failed parses are code", Records { failed_parse: 3, ..Default::default() }, (3, 0)),
        (
            "no-extractor by extension",
            Records { no_extractor: map(&[("rs", 2), ("txt", 1), ("toml", 4)]), ..Default::default() },
            (2, 5),
        ),
        (
            "fallback by extension",
            Records { fallback_only: map(&[("swift", 1), ("md", 2)]), ..Default::default() },
            (1, 2),
        ),
        (
            "a parsed data kind is code",
            Records { no_extractor: map(&[("yaml", 1), ("json", 1)]), ..Default::default() },
            (1, 1),
        ),
        (
            "passed over code",
            Records { metadata: metadata(&[("not_indexed_passed_over", "2")]), ..Default::default() },
            (2, 0),
        ),
        (
            "passed over data",
            Records { metadata: metadata(&[("not_indexed_passed_over_data", "4")]), ..Default::default() },
            (0, 4),
        ),
        (
            "ignored data",
            Records { metadata: metadata(&[("not_indexed_ignored_data", "3")]), ..Default::default() },
            (0, 3),
        ),
        (
            "ignored paths key is not read",
            Records { metadata: metadata(&[("not_indexed_ignored_paths", "3")]), ..Default::default() },
            (0, 0),
        ),
        (
            "non-numeric, negative and empty add 0",
            Records {
                metadata: metadata(&[
                    ("not_indexed_passed_over", "x"),
                    ("not_indexed_passed_over_data", "-1"),
                    ("not_indexed_ignored_data", ""),
                ]),
                ..Default::default()
            },
            (0, 0),
        ),
        (
            "everything",
            Records {
                failed_parse: 1,
                no_extractor: map(&[("rs", 1), ("lock", 2)]),
                fallback_only: map(&[("swift", 3), ("json", 1)]),
                metadata: metadata(&[
                    ("not_indexed_passed_over", "2"),
                    ("not_indexed_passed_over_data", "4"),
                    ("not_indexed_ignored_data", "5"),
                ]),
                ..Default::default()
            },
            (7, 12),
        ),
    ];
    let mut failures = Vec::new();
    for (case, reads, (code, data)) in rows {
        let graph = reads.seed();
        match stored_not_indexed_counts(&graph, |key| graph.metadata(key), None) {
            Ok(actual) if actual == (NotIndexedCounts { code, data }) => {}
            other => failures.push(format!("{case}: expected ({code}, {data}), got {other:?}")),
        }
    }
    let failing = MemoryGraph::default();
    if !matches!(stored_not_indexed_counts(&failing, |_| Err(GraphError::ReadOnly), None), Err(GraphError::ReadOnly)) {
        failures.push("metadata error: the error was not returned".to_string());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
