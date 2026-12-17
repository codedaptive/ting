// codechi:test rit
use super::expand_context_tests::{edge, n};
use super::*;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::graph::graph::traversal::Subgraph;
#[test]
fn assemble_and_format_without_a_store_or_disk_substitute() {
    let mut sub = Subgraph::default();
    let mut a = n("PaymentService", NodeKind::Class);
    a.signature = Some("pub struct PaymentService".into());
    sub.insert(a);
    sub.insert(n("processPayment", NodeKind::Method));
    sub.insert(n("finish", NodeKind::Function));
    sub.roots = vec!["PaymentService".into(), "finish".into()];
    sub.edges = vec![
        edge("PaymentService", "processPayment", EdgeKind::Calls),
        edge("processPayment", "finish", EdgeKind::Calls),
    ];
    let c = build_task_context(
        "PaymentService finish",
        sub,
        &BuildContextOptions::default(),
        &mut |_| Ok(Some("first\nsecond".into())),
    )
    .unwrap();
    assert_eq!(c.stats.node_count, 3);
    assert_eq!(c.stats.file_count, 3);
    assert_eq!(c.stats.total_code_size, 36);
    assert!(c
        .summary
        .starts_with("Found 3 relevant code symbols across 3 files."));
    let md = format_context_as_markdown(&c, &|_| false);
    assert!(md.contains("## Code Context\n"));
    assert!(md.contains("### Entry Points"));
    assert!(md.contains("### Related Symbols"));
    assert!(md.contains("```rust\nfirst\nsecond\n```"));
    let callpaths = build_call_paths_section(&c.subgraph);
    assert!(callpaths.contains("PaymentService → processPayment → finish"));
    let json: serde_json::Value =
        serde_json::from_str(&format_context_as_json(&c).unwrap()).unwrap();
    assert_eq!(json["query"], "PaymentService finish");
    assert_eq!(json["entryPoints"][0]["name"], "PaymentService");
    assert!(json["nodes"][0].get("updatedAt").is_none());
    assert!(json["edges"][0].get("metadata").is_none());
}
#[test]
fn source_errors_propagate_and_code_can_be_disabled_or_bounded() {
    let mut sub = Subgraph::default();
    sub.insert(n("a", NodeKind::Function));
    sub.roots = vec!["a".into()];
    assert!(
        build_task_context("a", sub.clone(), &Default::default(), &mut |_| Err(
            "disk failure".into()
        ))
        .is_err()
    );
    let no = build_task_context(
        "a",
        sub.clone(),
        &BuildContextOptions {
            include_code: false,
            ..Default::default()
        },
        &mut |_| panic!("must not read"),
    )
    .unwrap();
    assert!(no.code_blocks.is_empty());
    let cut = build_task_context(
        "a",
        sub,
        &BuildContextOptions {
            max_code_block_size: 3,
            ..Default::default()
        },
        &mut |_| Ok(Some("abcdef".into())),
    )
    .unwrap();
    assert_eq!(cut.code_blocks[0].content, "abc\n... (truncated) ...");
}
