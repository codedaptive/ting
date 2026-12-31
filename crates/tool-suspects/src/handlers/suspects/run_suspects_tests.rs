// codechi:test rit
use super::{run_suspects, SuspectsArgs, SuspectsFormat};
use crate::suspects::test_reads::{edge, node, FakeReads};
use resolve_base::context::MemoryContext;
use serde_json::json;

fn fixture() -> FakeReads {
    FakeReads {
        nodes: vec![
            node("caller1", "first", "function", "swift", "Sources/A/main.swift", 1),
            node("caller2", "second", "function", "swift", "Sources/A/main.swift", 2),
            node("target", "append", "method", "swift", "Sources/B/lib.swift", 10),
            node("other", "append", "method", "swift", "Sources/C/lib.swift", 20),
            node("lower", "work", "function", "swift", "Sources/A/main.swift", 30),
        ],
        edges: vec![
            edge("caller1", "lower", json!({"resolvedBy":"fuzzy", "confidence":0.9}), 9),
            edge("caller1", "target", json!({"resolvedBy":"exact-match", "confidence":0.7}), 11),
            edge("caller2", "target", json!({"resolvedBy":"exact-match", "confidence":0.7}), 12),
        ],
        ..Default::default()
    }
}

#[test]
fn unit_b_options_and_format_shape_the_report() {
    let args = |limit, max_edges_per_target, format| SuspectsArgs { project_path: None, limit, max_edges_per_target, format };
    for (name, reads, args, targets, report) in [
        ("limit keeps only the highest-ranked target", fixture(), args(Some(1), 5, SuspectsFormat::Text), 1,
            "1 suspect targets (2 call edges)\n1. [score 10] Q::append  Sources/B/lib.swift:10  2 call(s)  std-collision, missing-import, several-definitions, low-confidence  defs=2\n    first  Sources/A/main.swift:11  -  exact-match 0.7\n    second  Sources/A/main.swift:12  -  exact-match 0.7"),
        ("zero edges per target keeps the edge count", fixture(), args(Some(1), 0, SuspectsFormat::Text), 1,
            "1 suspect targets (2 call edges)\n1. [score 10] Q::append  Sources/B/lib.swift:10  2 call(s)  std-collision, missing-import, several-definitions, low-confidence  defs=2"),
        ("json format is the versioned object", FakeReads::default(), args(None, 5, SuspectsFormat::Json), 0,
            "{\n  \"version\": 1,\n  \"suspects\": []\n}"),
    ] {
        let (suspects, text) = run_suspects(&reads, &MemoryContext::default(), &args).unwrap();
        assert_eq!(suspects.len(), targets, "{name}");
        assert_eq!(text, report, "{name}");
    }
}
