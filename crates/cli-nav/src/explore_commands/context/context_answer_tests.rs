// codechi:test rit
//! `context_answer`: the context text naming its index state (SPEC-ting-server rules 53, 54 and 56).

use super::context_answer::context_answer;
use ::store::{IndexCompletion, LayerId, LayerState, StateRead};

fn states() -> Vec<LayerState> {
    vec![LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: Some("abc".to_string()),
        writes: 4,
        completion: IndexCompletion::Complete,
        origin: None,
    }]
}

fn read(text: &str, stale: &[&str]) -> StateRead<(String, Vec<String>)> {
    read_from(IndexCompletion::Complete, text, stale)
}

/// `read` from an index whose last job ended as `completion`.
fn read_from(completion: IndexCompletion, text: &str, stale: &[&str]) -> StateRead<(String, Vec<String>)> {
    let stale = stale.iter().map(|path| (*path).to_string()).collect();
    let states = states().into_iter().map(|state| LayerState { completion, ..state }).collect();
    StateRead::Read { value: (text.to_string(), stale), states }
}

const JSON_TEXT: &str = "{\n  \"query\": \"q\",\n  \"stats\": {\n    \"nodeCount\": 1\n  }\n}";
const JSON_STATE: &str = "{\n  \"query\": \"q\",\n  \"stats\": {\n    \"nodeCount\": 1\n  },\n  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"abc\",\n      \"writes\": 4\n    }\n  ]\n}\n";
const JSON_STALE: &str = "{\n  \"query\": \"q\",\n  \"stats\": {\n    \"nodeCount\": 1\n  },\n  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"abc\",\n      \"writes\": 4\n    }\n  ],\n  \"staleFiles\": [\n    \"src/a.ts\",\n    \"src/b.ts\"\n  ]\n}\n";
const JSON_UNFINISHED: &str = "{\n  \"query\": \"q\",\n  \"stats\": {\n    \"nodeCount\": 1\n  },\n  \"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n        \"kind\": \"incomplete-index\",\n        \"detail\": \"the index's last build or sync did not finish in /repo, and a sync is finishing it\"\n      }\n    ]\n  },\n  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"abc\",\n      \"writes\": 4\n    }\n  ],\n  \"staleFiles\": [\n    \"src/a.ts\"\n  ]\n}\n";
const UNSETTLED_JSON: &str = "{\n  \"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n        \"kind\": \"cut-short\",\n        \"detail\": \"cut short by the index changing during all 3 reads\"\n      }\n    ]\n  },\n  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"abc\",\n      \"writes\": 4\n    }\n  ]\n}\n";

#[test]
fn zut_context_answer() {
    let rows: Vec<(&str, StateRead<(String, Vec<String>)>, bool, usize, &str)> = vec![
        ("markdown", read("## Code Context\n\nbody", &[]), false, 0, "## Code Context\n\nbody\n\nIndex: abc write 4\n"),
        ("markdown ending in a newline", read("body\n", &[]), false, 0, "body\n\nIndex: abc write 4\n"),
        ("markdown stale", read("body", &["src/a.ts", "src/b.ts"]), false, 0,
            "body\n\nStale: src/a.ts\nStale: src/b.ts\nIndex: abc write 4\n"),
        ("json", read(JSON_TEXT, &[]), true, 0, JSON_STATE),
        ("json stale", read(JSON_TEXT, &["src/a.ts", "src/b.ts"]), true, 0, JSON_STALE),
        ("markdown unfinished: the completeness line, then Stale, then Index",
            read_from(IndexCompletion::Incomplete, "body", &["src/a.ts"]), false, 0,
            "body\n\nMay be missing edges: the index's last build or sync did not finish in /repo, and a sync is finishing it\nStale: src/a.ts\nIndex: abc write 4\n"),
        ("markdown unfinished with one reference", read_from(IndexCompletion::Incomplete, "body", &[]), false, 1,
            "body\n\nMay be missing edges: the index's last build or sync did not finish in /repo, and a sync is finishing it: 1 reference waits for resolution\nIndex: abc write 4\n"),
        ("markdown unrecorded", read_from(IndexCompletion::Unrecorded, "body", &[]), false, 0,
            "body\n\nMay be missing edges: the index's last build or sync did not finish in /repo, and a sync is finishing it\nIndex: abc write 4\n"),
        ("json unfinished: completeness, then indexState, then staleFiles",
            read_from(IndexCompletion::Incomplete, JSON_TEXT, &["src/a.ts"]), true, 0, JSON_UNFINISHED),
        ("json unfinished with two references", read_from(IndexCompletion::Incomplete, JSON_TEXT, &[]), true, 2,
            "{\n  \"query\": \"q\",\n  \"stats\": {\n    \"nodeCount\": 1\n  },\n  \"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n        \"kind\": \"incomplete-index\",\n        \"detail\": \"the index's last build or sync did not finish in /repo, and a sync is finishing it: 2 references wait for resolution\"\n      }\n    ]\n  },\n  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"abc\",\n      \"writes\": 4\n    }\n  ]\n}\n"),
        ("unsettled markdown", StateRead::Unsettled { states: states() }, false, 0,
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: abc write 4\n"),
        ("unsettled json", StateRead::Unsettled { states: states() }, true, 0, UNSETTLED_JSON),
    ];
    for (name, read, json, waiting, expected) in rows {
        assert_eq!(context_answer(&read, json, waiting).as_deref(), Ok(expected), "{name}");
    }
}
