use crate::test_reads::{edge, node, FakeReads};
use resolve_context_memory::MemoryContext;
use serde_json::json;
use store::{GraphError, StoreError};
use tool_suspects_rank::{SuspectFlag, SuspectOptions};
use tool_suspects_store::find_suspects;

fn fixture() -> FakeReads {
    FakeReads {
        nodes: vec![
            node("caller1", "first", "function", "swift", "Sources/A/main.swift", 1),
            node("caller2", "second", "function", "swift", "Sources/A/main.swift", 2),
            node("target", "append", "method", "swift", "Sources/B/lib.swift", 10),
            node("other", "append", "method", "swift", "Sources/C/lib.swift", 20),
        ],
        edges: vec![
            edge(
                "caller1",
                "target",
                json!({"resolvedBy":"exact-match", "confidence":0.7}),
                11,
            ),
            edge(
                "caller2",
                "target",
                json!({"resolvedBy":"exact-match", "confidence":0.7}),
                12,
            ),
        ],
        ..Default::default()
    }
}

#[test]
fn unit_a_find_suspects_ranks_real_facts_from_fake_reads() {
    let reads = fixture();
    let context = MemoryContext::default();
    let suspects = find_suspects(&reads, &context, &SuspectOptions::default()).unwrap();
    assert_eq!(suspects.len(), 1);
    let suspect = &suspects[0];
    assert_eq!(suspect.target_id, "target");
    assert_eq!(
        suspect.flags,
        vec![
            SuspectFlag::StdCollision,
            SuspectFlag::MissingImport,
            SuspectFlag::SeveralDefinitions,
            SuspectFlag::LowConfidence
        ]
    );
    assert_eq!(suspect.score, 10);
    assert_eq!(suspect.edge_count, 2);
    assert_eq!(suspect.definitions, 2);
}

#[test]
fn unit_a_find_suspects_returns_fact_read_error() {
    let mut reads = fixture();
    reads.fail_name = true;
    let context = MemoryContext::default();
    assert!(matches!(find_suspects(&reads, &context, &SuspectOptions::default()),
        Err(StoreError::Graph(GraphError::Backend(message))) if message == (StoreError::NoIndex { path: "name-error".into() }).to_string()));
}
