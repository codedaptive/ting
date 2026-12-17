use graph_data::{GraphError, StoreBatch};
use project_fake::record;
use project_fake::FakeProject;

use repo_state_freshness::PendingChangeCounts;
use ::shared_model::FileRecord;
use ::shared_model::Language;

use tool_status_facts::read_status_facts_with_measure;

/// Three files indexed at 4,000, 9,000 and 2,000: the latest is neither the first nor the last recorded.
fn three_files_indexed_at_different_times() -> [FileRecord; 3] {
    [
        FileRecord {
            indexed_at: 4_000,
            ..record("src/a.rs", Language::Rust, "", 1)
        },
        FileRecord {
            indexed_at: 9_000,
            ..record("src/b.rs", Language::Rust, "", 1)
        },
        FileRecord {
            indexed_at: 2_000,
            ..record("src/c.rs", Language::Rust, "", 1)
        },
    ]
}

/// The measurement the owner gives for these counts, handed over without a worker.
fn measured(added: usize, modified: usize, removed: usize) -> Result<Option<PendingChangeCounts>, GraphError> {
    Ok(Some(PendingChangeCounts {
        added,
        modified,
        removed,
    }))
}

#[test]
fn rit_reads_the_counts_by_name_the_size_and_the_latest_indexing() {
    let files = [
        ("src/a.rs", Language::Rust, 3),
        ("src/b.rs", Language::Rust, 2),
        ("tool.py", Language::Python, 1),
    ];
    let mut nodes = Vec::new();
    let mut records = Vec::new();
    for (path, language, count) in files {
        records.push(record(path, language, "", count));
        for i in 0..count {
            let kind = if i == 0 { "file" } else { "function" };
            nodes.push(project_fake::node(&format!("{path}#{i}"), path, kind, language.as_str(), path, i + 1));
        }
    }
    let project = project_fake::FakeProject::seeded("/project", &StoreBatch {
        files: &records, nodes: &nodes, ..Default::default()
    }, 1, true).unwrap();
    let facts = read_status_facts_with_measure(&project, |_, _, _| measured(0, 0, 3)).unwrap();
    assert_eq!((facts.files, facts.nodes, facts.edges), (3, 6, 0));
    assert!(facts.db_bytes > 0);
    assert_eq!(facts.last_indexed_ms, Some(1_000));
    assert_eq!(
        facts.changes,
        Some(PendingChangeCounts {
            added: 0,
            modified: 0,
            removed: 3
        })
    );
    assert!(facts.search_sidecar);
    assert_eq!(facts.pending_references, 0);
    assert_eq!(
        facts.nodes_by_kind,
        [("file".to_string(), 3), ("function".to_string(), 3)]
    );
    assert_eq!(
        facts.files_by_language,
        [("python".to_string(), 1), ("rust".to_string(), 2)]
    );
}

#[test]
fn rit_an_empty_index_has_no_latest_time_and_no_sidecar_says_so() {
    let project = FakeProject::new("/project");
    let facts = read_status_facts_with_measure(&project, |_, _, _| Ok(None)).unwrap();
    assert_eq!((facts.files, facts.last_indexed_ms), (0, None));
    assert!(!facts.search_sidecar);
    assert!(facts.nodes_by_kind.is_empty() && facts.files_by_language.is_empty());
}

/// On an empty index, injected `measured(0, 0, 0)` reaches `StatusFacts::changes` as counts, not unknown.
/// The owner-backed empty-index test is in `crates/tessera/tests/tools/tool_status_changes.rs`.
#[test]
fn rit_tools_status_changes_an_empty_index_keeps_an_injected_zero_measurement_in_the_facts() {
    let project = FakeProject::new("/project");
    let facts = read_status_facts_with_measure(&project, |_, _, _| measured(0, 0, 0)).unwrap();
    assert_eq!(facts.changes, Some(PendingChangeCounts::default()));
}

#[test]
fn rit_tools_status_changes_an_undecodable_file_hash_leaves_the_count_unknown_and_keeps_the_latest_time() {
    let records = three_files_indexed_at_different_times();
    let project = FakeProject::with_rows("/project", &StoreBatch {
        files: &records, ..Default::default()
    }).unwrap();
    let facts = read_status_facts_with_measure(&project, |_, _, _| {
        Err(GraphError::InvalidRow("undecodable content_hash".into()))
    })
        .expect("a failed measurement is not a failed status");
    assert_eq!(
        (facts.files, facts.last_indexed_ms, facts.changes),
        (3, Some(9_000), None)
    );
}
