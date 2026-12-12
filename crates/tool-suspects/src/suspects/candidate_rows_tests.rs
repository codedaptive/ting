// codechi:test rit
use super::{candidate_rows, CandidateRow};
use super::test_reads::{edge, node, FakeReads};
use serde_json::json;
use shared::EdgeKind;
use store::StoreError;

fn fixture() -> FakeReads {
    FakeReads { nodes: vec![
        node("caller", "call", "function", "swift", "Sources/A/main.swift", 3),
        node("target", "append", "method", "swift", "Sources/B/lib.swift", 17),
        node("local", "local", "function", "swift", "Sources/A/main.swift", 8),
    ], ..Default::default() }
}

#[test]
fn unit_a_candidates_apply_predicate_and_inner_join() {
    let mut reads = fixture();
    reads.edges = vec![
        edge("caller", "target", json!({"resolvedBy":"exact-match"}), 1),
        edge("caller", "local", json!({"resolvedBy":"exact-match"}), 2),
        edge("caller", "local", json!({"resolvedBy":"fuzzy"}), 3),
        edge("caller", "target", json!({"resolvedBy":"instance-method", "confidence":0.85}), 4),
        edge("caller", "target", json!({"resolvedBy":"instance-method", "confidence":0.9}), 5),
        edge("caller", "target", json!({}), 6),
        edge("missing", "target", json!({"resolvedBy":"fuzzy"}), 7),
        edge("caller", "missing", json!({"resolvedBy":"fuzzy"}), 8),
    ];
    let mut non_call = edge("caller", "target", json!({"resolvedBy":"fuzzy"}), 9);
    non_call.kind = EdgeKind::Imports;
    reads.edges.push(non_call);
    for (line, target, metadata) in [
        (10, "target", json!({"resolvedBy":"fuzzy", "typeQualified":true})),
        (11, "target", json!({"resolvedBy":"exact-match", "typeQualified":true})),
        (12, "local", json!({"resolvedBy":"exact-match", "typeQualified":true})),
        (13, "target", json!({"resolvedBy":"instance-method", "confidence":0.85, "typeQualified":true})),
        (14, "target", json!({"resolvedBy":"instance-method", "confidence":0.9, "typeQualified":true})),
        (15, "target", json!({"resolvedBy":"fuzzy"})),
        (16, "target", json!({"resolvedBy":"fuzzy", "typeQualified":false})),
    ] {
        let mut reference = edge("caller", target, metadata, line);
        reference.kind = EdgeKind::References;
        reads.edges.push(reference);
    }
    let lines: Vec<_> = candidate_rows(&reads).unwrap().iter().map(|r| r.line).collect();
    assert_eq!(lines, vec![Some(1), Some(3), Some(4), Some(10), Some(11), Some(13)]);
}

#[test]
fn unit_a_candidate_fields_come_from_endpoints_and_metadata() {
    let mut reads = fixture();
    reads.edges.push(edge("caller", "target", json!({"resolvedBy":"exact-match", "refName":"items.append", "confidence":0.7}), 42));
    assert_eq!(candidate_rows(&reads).unwrap(), vec![CandidateRow {
        caller_id: "caller".into(), caller_name: "call".into(), caller_file: "Sources/A/main.swift".into(),
        caller_language: "swift".into(), line: Some(42), ref_name: Some("items.append".into()),
        resolved_by: "exact-match".into(), confidence: 0.7, target_id: "target".into(),
        target_name: "append".into(), target_qualified_name: "Q::append".into(), target_kind: "method".into(),
        target_file: "Sources/B/lib.swift".into(), target_line: 17, target_language: "swift".into(),
    }]);
}

#[test]
fn unit_a_candidate_ref_name_json_coercion() {
    let mut reads = fixture();
    for metadata in [json!({"resolvedBy":"fuzzy"}), json!({"resolvedBy":"fuzzy", "refName":null}),
        json!({"resolvedBy":"fuzzy", "refName":"x"}), json!({"resolvedBy":"fuzzy", "refName":false}),
        json!({"resolvedBy":"fuzzy", "refName":12}), json!({"resolvedBy":"fuzzy", "refName":[1,"x"]}),
        json!({"resolvedBy":"fuzzy", "refName":{"a":1}})] {
        reads.edges.push(edge("caller", "target", metadata, 1));
    }
    let refs: Vec<_> = candidate_rows(&reads).unwrap().into_iter().map(|r| r.ref_name).collect();
    assert_eq!(refs, vec![None, None, Some("x".into()), Some("false".into()), Some("12".into()), Some("[1,\"x\"]".into()), Some("{\"a\":1}".into())]);
}

#[test]
fn unit_a_candidate_order_is_edge_read_order() {
    let mut reads = fixture();
    reads.edges = vec![edge("caller", "target", json!({"resolvedBy":"fuzzy"}), 3),
        edge("caller", "target", json!({"resolvedBy":"fuzzy"}), 1),
        edge("caller", "target", json!({"resolvedBy":"fuzzy"}), 2)];
    let lines: Vec<_> = candidate_rows(&reads).unwrap().into_iter().map(|r| r.line).collect();
    assert_eq!(lines, vec![Some(3), Some(1), Some(2)]);
}

#[test]
fn unit_a_candidate_read_errors_are_returned() {
    let mut reads = fixture();
    reads.fail_edges = true;
    assert!(matches!(candidate_rows(&reads), Err(StoreError::InvalidPath { path }) if path == std::path::Path::new("edge-error")));
    reads.fail_edges = false;
    reads.fail_ids = true;
    reads.edges.push(edge("caller", "target", json!({"resolvedBy":"fuzzy"}), 1));
    assert!(matches!(candidate_rows(&reads), Err(StoreError::ReadOnly)));
}
