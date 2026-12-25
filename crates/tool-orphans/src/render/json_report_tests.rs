// codechi:test rit
use crate::render::{json_report, JSON_EVIDENCE_CAP};
use crate::report::{Excluded, GuessEdge, GuessedEntry, MentionEvidence, OrphanEntry, OrphansOutput, OrphansReport, UnresolvedEvidence};
use store::{IndexCompletion, LayerId, LayerState};
use tool_support::completeness::{Completeness, CompletenessReason, ReasonKind};

fn entry() -> OrphanEntry {
    OrphanEntry { id: "x".into(), name: "unused".into(), kind: "function".into(), path: "src/x.rs".into(), span: "L1-L3".into(), external_conformances: None }
}

fn output() -> OrphansOutput {
    OrphansOutput { basis: "main...HEAD".into(), merge_base: "123456789".into(), report: OrphansReport { added: 1, orphans: vec![], guessed: vec![], excluded: Excluded { test: 0, implementation: 0, constructor: 0, entry: 0 }, pre_image_unread: 0, search_unread: 0, unresolved_refs: 0 }, completeness: Completeness::default(), index_state: vec![], stale_files: vec![] }
}

#[test]
fn base_json_golden() {
    let out = OrphansOutput { basis: "df3fc8295...HEAD".into(), merge_base: "df3fc82950efc58845d02ebd864e6bc5e9772db9".into(), report: OrphansReport { added: 46, orphans: vec![], guessed: vec![], excluded: Excluded { test: 27, implementation: 0, constructor: 0, entry: 0 }, pre_image_unread: 0, search_unread: 0, unresolved_refs: 0 }, completeness: Completeness::default(), index_state: vec![], stale_files: vec![] };
    assert_eq!(json_report(&out), "{\n  \"basis\": \"df3fc8295...HEAD\",\n  \"mergeBase\": \"df3fc82950efc58845d02ebd864e6bc5e9772db9\",\n  \"added\": 46,\n  \"orphans\": [],\n  \"guessed\": [],\n  \"excluded\": {\n    \"test\": 27,\n    \"implementation\": 0,\n    \"constructor\": 0,\n    \"entry\": 0\n  },\n  \"preImageUnread\": 0,\n  \"searchUnread\": 0,\n  \"completeness\": {\n    \"complete\": true,\n    \"reasons\": []\n  }\n}");
}

#[test]
fn stale_files_follow_index_state_and_are_left_out_when_empty() {
    let state = LayerState { layer: LayerId::new("/repo/.ccting/ccting.db"), recorded_revision: Some("rev".into()), writes: 2, completion: IndexCompletion::Complete, origin: None };
    let head = "{\n  \"basis\": \"main...HEAD\",\n  \"mergeBase\": \"123456789\",\n  \"added\": 1,\n  \"orphans\": [],\n  \"guessed\": [],\n  \"excluded\": {\n    \"test\": 0,\n    \"implementation\": 0,\n    \"constructor\": 0,\n    \"entry\": 0\n  },\n  \"preImageUnread\": 0,\n  \"searchUnread\": 0,\n  \"completeness\": {\n    \"complete\": true,\n    \"reasons\": []\n  }";
    let index = ",\n  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"rev\",\n      \"writes\": 2\n    }\n  ]";
    let rows: [(&str, Vec<String>, Vec<LayerState>, String); 4] = [
        ("neither", vec![], vec![], format!("{head}\n}}")),
        ("index state only", vec![], vec![state.clone()], format!("{head}{index}\n}}")),
        ("stale files only", vec!["src/a.rs".into()], vec![], format!("{head},\n  \"staleFiles\": [\n    \"src/a.rs\"\n  ]\n}}")),
        ("stale files after index state", vec!["src/a.rs".into(), "src/b.rs".into()], vec![state], format!("{head}{index},\n  \"staleFiles\": [\n    \"src/a.rs\",\n    \"src/b.rs\"\n  ]\n}}")),
    ];
    for (label, stale_files, index_state, expected) in rows {
        let out = OrphansOutput { stale_files, index_state, ..output() };
        assert_eq!(json_report(&out), expected, "{label}");
    }
}

#[test]
fn json_uses_fork_key_order_optional_conformances_js_numbers_and_completeness_last() {
    let mut out = output();
    out.report.orphans.push(entry());
    let mut with_conformance = entry();
    with_conformance.external_conformances = Some(vec!["Display".into()]);
    let edge = GuessEdge { source: "s".into(), source_name: "caller".into(), source_path: "a.rs".into(), line: 2, kind: "calls".into(), type_qualified: false, resolved_by: None, confidence: None };
    let mut one = edge.clone(); one.resolved_by = Some("exact-match".into()); one.confidence = Some(1.0);
    let mut fractional = edge.clone(); fractional.confidence = Some(0.4);
    out.completeness = Completeness { reasons: vec![CompletenessReason { kind: ReasonKind::NotIndexed, detail: "1 file not in the index".into() }], data_files: 0 };
    out.report.guessed.push(GuessedEntry { entry: with_conformance, edges: vec![edge, one, fractional], unresolved: vec![], mentions: vec![], edge_count: 3, unresolved_count: 0, mention_count: 0 });
    assert_eq!(json_report(&out), r#"{
  "basis": "main...HEAD",
  "mergeBase": "123456789",
  "added": 1,
  "orphans": [
    {
      "id": "x",
      "name": "unused",
      "kind": "function",
      "path": "src/x.rs",
      "span": "L1-L3"
    }
  ],
  "guessed": [
    {
      "id": "x",
      "name": "unused",
      "kind": "function",
      "path": "src/x.rs",
      "span": "L1-L3",
      "externalConformances": [
        "Display"
      ],
      "edges": [
        {
          "source": "s",
          "sourceName": "caller",
          "sourcePath": "a.rs",
          "line": 2,
          "kind": "calls",
          "resolvedBy": null,
          "confidence": null
        },
        {
          "source": "s",
          "sourceName": "caller",
          "sourcePath": "a.rs",
          "line": 2,
          "kind": "calls",
          "resolvedBy": "exact-match",
          "confidence": 1
        },
        {
          "source": "s",
          "sourceName": "caller",
          "sourcePath": "a.rs",
          "line": 2,
          "kind": "calls",
          "resolvedBy": null,
          "confidence": 0.4
        }
      ],
      "unresolved": [],
      "mentions": [],
      "edgeCount": 3,
      "unresolvedCount": 0,
      "mentionCount": 0
    }
  ],
  "excluded": {
    "test": 0,
    "implementation": 0,
    "constructor": 0,
    "entry": 0
  },
  "preImageUnread": 0,
  "searchUnread": 0,
  "completeness": {
    "complete": false,
    "reasons": [
      {
        "kind": "not-indexed",
        "detail": "1 file not in the index"
      }
    ]
  }
}"#);
}

#[test]
fn each_evidence_list_caps_at_twenty_but_counts_remain_full() {
    assert_eq!(JSON_EVIDENCE_CAP, 20);
    let mut out = output();
    out.report.guessed.push(GuessedEntry {
        entry: entry(),
        edges: (1..=25).map(|line| GuessEdge { source: "s".into(), source_name: "caller".into(), source_path: "a.rs".into(), line, kind: "calls".into(), type_qualified: false, resolved_by: None, confidence: None }).collect(),
        unresolved: (1..=25).map(|line| UnresolvedEvidence { name: "x".into(), kind: "call".into(), path: "u.rs".into(), line }).collect(),
        mentions: (1..=25).map(|line| MentionEvidence { path: "m.rs".into(), line }).collect(),
        edge_count: 25, unresolved_count: 25, mention_count: 25,
    });
    let parsed: serde_json::Value = serde_json::from_str(&json_report(&out)).unwrap();
    let guessed = &parsed["guessed"][0];
    for name in ["edges", "unresolved", "mentions"] {
        let items = guessed[name].as_array().unwrap();
        assert_eq!(items.len(), 20);
        assert_eq!(items[0]["line"], 1);
        assert_eq!(items[19]["line"], 20);
    }
    assert_eq!(guessed["edgeCount"], 25);
    assert_eq!(guessed["unresolvedCount"], 25);
    assert_eq!(guessed["mentionCount"], 25);
}
