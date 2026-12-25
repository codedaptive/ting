// codechi:test rit
use ::server_core::protocol::ToolResult;
use ::store::{IndexCompletion, LayerId, LayerState, StateRead};

use super::*;
use crate::completeness::Completeness;

fn state(revision: Option<&str>, writes: u64, completion: IndexCompletion) -> LayerState {
    LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: revision.map(str::to_string),
        writes,
        completion,
        origin: None,
    }
}

fn answer(body: &str, tail: &str, completeness: Option<Completeness>) -> OneStateAnswer {
    OneStateAnswer::Answer { body: body.to_string(), tail: tail.to_string(), completeness, used: Vec::new() }
}

const INDEX_STATE: &str = r#"  "indexState": [
    {
      "folder": "/repo",
      "revision": "rev",
      "writes": 2
    }
  ]"#;

#[test]
fn one_state_json_adds_the_state_keys_before_the_objects_last_brace() {
    let complete = || vec![state(Some("rev"), 2, IndexCompletion::Complete)];
    let rows = [
        (
            "failed answer as it is",
            StateRead::Read { value: OneStateAnswer::Failed(ToolResult::text("as it was")), states: complete() },
            vec![],
            "as it was".to_string(),
        ),
        (
            "empty body is a guidance object",
            StateRead::Read { value: answer("", "No symbol named run", None), states: complete() },
            vec![],
            format!("{{\n  \"message\": \"No symbol named run\",\n{INDEX_STATE}\n}}"),
        ),
        (
            "empty body with a stale file and no completeness",
            StateRead::Read { value: answer("", "No symbol named run", None), states: complete() },
            vec!["src/a.rs"],
            format!(
                "{{\n  \"message\": \"No symbol named run\",\n{INDEX_STATE},\n  \"staleFiles\": [\n    \"src/a.rs\"\n  ]\n}}"
            ),
        ),
        (
            "indexState only",
            StateRead::Read { value: answer("{\n  \"a\": 1\n}", "", None), states: complete() },
            vec![],
            format!("{{\n  \"a\": 1,\n{INDEX_STATE}\n}}"),
        ),
        (
            "staleFiles last",
            StateRead::Read { value: answer("{\n  \"a\": 1\n}", "", None), states: complete() },
            vec!["src/a.rs"],
            format!("{{\n  \"a\": 1,\n{INDEX_STATE},\n  \"staleFiles\": [\n    \"src/a.rs\"\n  ]\n}}"),
        ),
        (
            "what followed the brace, then the tail",
            StateRead::Read { value: answer("{\n  \"a\": 1\n}\n", "tail", None), states: complete() },
            vec![],
            format!("{{\n  \"a\": 1,\n{INDEX_STATE}\n}}\ntail"),
        ),
        (
            "empty object has no leading comma",
            StateRead::Read { value: answer("{}", "", None), states: complete() },
            vec![],
            format!("{{\n{INDEX_STATE}\n}}"),
        ),
        (
            "completeness before indexState, with add_state's reasons",
            StateRead::Read {
                value: answer("{\n  \"a\": 1\n}", "", Some(Completeness::default())),
                states: vec![state(None, 0, IndexCompletion::Unrecorded)],
            },
            vec!["src/a.rs"],
            r#"{
  "a": 1,
  "completeness": {
    "complete": false,
    "reasons": [
      {
        "kind": "stale",
        "detail": "1 file differs on disk from the index: src/a.rs"
      },
      {
        "kind": "incomplete-index",
        "detail": "the index's last build or sync did not finish in /repo, and a sync is finishing it"
      }
    ]
  },
  "indexState": [
    {
      "folder": "/repo",
      "revision": null,
      "writes": 0
    }
  ],
  "staleFiles": [
    "src/a.rs"
  ]
}"#
            .to_string(),
        ),
        (
            "no completeness from an unfinished layer gives incomplete-index alone",
            StateRead::Read {
                value: answer("{\n  \"a\": 1\n}", "", None),
                states: vec![state(None, 0, IndexCompletion::Unrecorded)],
            },
            vec!["src/a.rs"],
            r#"{
  "a": 1,
  "completeness": {
    "complete": false,
    "reasons": [
      {
        "kind": "incomplete-index",
        "detail": "the index's last build or sync did not finish in /repo, and a sync is finishing it"
      }
    ]
  },
  "indexState": [
    {
      "folder": "/repo",
      "revision": null,
      "writes": 0
    }
  ],
  "staleFiles": [
    "src/a.rs"
  ]
}"#
            .to_string(),
        ),
        (
            "unsettled",
            StateRead::Unsettled { states: vec![state(Some("rev"), 5, IndexCompletion::Complete)] },
            vec![],
            r#"{
  "completeness": {
    "complete": false,
    "reasons": [
      {
        "kind": "cut-short",
        "detail": "cut short by the index changing during all 3 reads"
      }
    ]
  },
  "indexState": [
    {
      "folder": "/repo",
      "revision": "rev",
      "writes": 5
    }
  ]
}"#
            .to_string(),
        ),
    ];
    for (name, outcome, stale, expected) in rows {
        let stale: Vec<String> = stale.into_iter().map(str::to_string).collect();
        assert_eq!(one_state_json(outcome, &stale).content[0].text, expected, "{name}");
    }
}
