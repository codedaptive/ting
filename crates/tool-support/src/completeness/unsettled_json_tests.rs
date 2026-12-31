// codechi:test rit
use ::store::{IndexCompletion, LayerId, LayerState};

use super::*;

fn state(path: &str, revision: &str, writes: u64) -> LayerState {
    LayerState {
        layer: LayerId::new(path),
        recorded_revision: Some(revision.to_string()),
        writes,
        completion: IndexCompletion::Complete,
        origin: None,
    }
}

fn incomplete_state(path: &str, revision: &str, writes: u64) -> LayerState {
    LayerState { completion: IndexCompletion::Incomplete, ..state(path, revision, writes) }
}

const COMPLETENESS: &str = r#"{
  "completeness": {
    "complete": false,
    "reasons": [
      {
        "kind": "cut-short",
        "detail": "cut short by the index changing during all 3 reads"
      }
    ]
  },"#;

const INCOMPLETE_COMPLETENESS: &str = r#"{
  "completeness": {
    "complete": false,
    "reasons": [
      {
        "kind": "cut-short",
        "detail": "cut short by the index changing during all 3 reads"
      },
      {
        "kind": "incomplete-index",
        "detail": "the index's last build or sync did not finish in /repo, and a sync is finishing it"
      }
    ]
  },"#;

#[test]
fn unsettled_json_is_the_cut_short_completeness_and_the_index_state() {
    let rows = [
        ("no layers", vec![], COMPLETENESS, "\n  \"indexState\": []\n}"),
        (
            "one layer",
            vec![state("/repo/.ccting/ccting.db", "rev", 5)],
            COMPLETENESS,
            r#"
  "indexState": [
    {
      "folder": "/repo",
      "revision": "rev",
      "writes": 5
    }
  ]
}"#,
        ),
        (
            "two layers",
            vec![state("/wt/.ccting/ccting.db", "top", 3), state("/main/.ccting/ccting.db", "base", 7)],
            COMPLETENESS,
            r#"
  "indexState": [
    {
      "folder": "/wt",
      "revision": "top",
      "writes": 3
    },
    {
      "folder": "/main",
      "revision": "base",
      "writes": 7
    }
  ]
}"#,
        ),
        (
            "one incomplete layer",
            vec![incomplete_state("/repo/.ccting/ccting.db", "rev", 5)],
            INCOMPLETE_COMPLETENESS,
            r#"
  "indexState": [
    {
      "folder": "/repo",
      "revision": "rev",
      "writes": 5
    }
  ]
}"#,
        ),
    ];
    for (name, states, completeness, index_state) in rows {
        assert_eq!(unsettled_json(&states), format!("{completeness}{index_state}"), "{name}");
    }
}
