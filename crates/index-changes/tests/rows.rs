use graph_api::{FileReads, FileWrites, IndexLayer};
use graph_data::{GraphError, StoreBatch};
use graph_memory::MemoryGraph;
use index_changes::{heal_zero_node_rows, never_parsed, refresh_stats};
use shared_model::{ExtractionError, FileRecord, Language, Severity};
use source_data::SourceStat;

fn file(path: &str, error: Option<&str>) -> FileRecord {
    let errors = error.map(|code| vec![ExtractionError {
        message: "error".into(), file_path: Some(path.into()), line: None, column: None,
        severity: Severity::Error, code: Some(code.into()),
    }]);
    FileRecord {
        path: path.into(), content_hash: "old".into(), language: Language::Rust, size: 1,
        modified_at: 1, indexed_at: 9, node_count: 0, errors, generated: Some(false),
    }
}

#[test]
fn only_transient_errors_force_a_parse() {
    assert!(!never_parsed(&file("a", None)));
    for code in ["parser_error", "kernel_cancelled", "parse_error"] {
        assert_eq!(never_parsed(&file("a", Some(code))), code != "parse_error");
    }
}

#[test]
fn heal_marks_once_and_preserves_intentional_empty_rows() {
    let graph = MemoryGraph::default();
    let files = [
        file("a", None), file("b", None), file("c", Some("parse_error")),
        FileRecord { node_count: 1, ..file("d", None) },
        FileRecord { language: shared_model::FILE_LEVEL_LANGUAGES[0], ..file("e", None) },
    ];
    graph.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
    let failed = heal_zero_node_rows(&graph, &mut || Err(GraphError::ReadOnly));
    assert_eq!(failed, Err(GraphError::ReadOnly));
    let mut calls = 0;
    let healed = heal_zero_node_rows(&graph, &mut || {
        calls += 1;
        assert_eq!(graph.all_files()?.len(), 5);
        Ok(())
    }).unwrap();
    assert_eq!(calls, 1);
    assert_eq!(healed, ["a", "b"]);
    assert_eq!(graph.all_files().unwrap(), files[2..]);
    assert!(heal_zero_node_rows(&graph, &mut || panic!()).unwrap().is_empty());
}

#[test]
fn stat_refresh_preserves_every_other_field() {
    let graph = MemoryGraph::default();
    let mut row = file("a", Some("parse_error"));
    let stat = SourceStat { size: 42, modified_at: 33 };
    for entries in [vec![], vec![("missing".into(), stat)]] {
        assert_eq!(refresh_stats(&graph, &entries).unwrap(), 0);
        assert_eq!(graph.revision().unwrap(), 0);
    }
    graph.write_batch(&StoreBatch { files: &[row.clone()], ..Default::default() }).unwrap();
    assert_eq!(refresh_stats(&graph, &[("a".into(), stat)]).unwrap(), 1);
    row.size = 42;
    row.modified_at = 33;
    assert_eq!(graph.file_by_path("a").unwrap(), Some(row));
}
