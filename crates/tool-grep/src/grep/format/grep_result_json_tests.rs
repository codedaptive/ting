// codechi:test rit
use super::format_grep_result_tests::{group, result};
use super::grep_result_json::grep_result_json;
use crate::grep::result::GrepGroup;
use crate::grep::result::GrepHit;
use crate::grep::result::GrepSaved;
use ::tool_support::text_search::GrepTruncated;

// Goldens below were generated with Node's JSON.stringify(o, null, 2).
const EMPTY_RESULT: &str = r#"{
  "pattern": "x",
  "filesSearched": 7,
  "totalHits": 0,
  "groups": [],
  "truncated": {
    "files": 0,
    "hits": 0
  }
}"#;

#[test]
fn group_omits_false_stale_and_absent_questionable_degree() {
    let mut g = group("x", "f", "L1-L2", 0, &[(2, "hit")]);
    g.symbol = None;
    assert_eq!(
        grep_result_json(&result("x", 7, vec![g], false)),
        r#"{
  "pattern": "x",
  "filesSearched": 7,
  "totalHits": 1,
  "groups": [
    {
      "symbol": null,
      "path": "x",
      "inDegree": 0,
      "hits": [
        {
          "line": 2,
          "text": "hit"
        }
      ]
    }
  ],
  "truncated": {
    "files": 0,
    "hits": 0
  }
}"#
    );
}

#[test]
fn group_writes_stale_last_after_questionable_degree() {
    let mut g = group("x", "f", "L1-L2", 0, &[(7, "found")]);
    g.questionable_in_degree = Some(0);
    g.stale = true;
    assert_eq!(
        grep_result_json(&result("x", 7, vec![g], false)),
        r#"{
  "pattern": "x",
  "filesSearched": 7,
  "totalHits": 1,
  "groups": [
    {
      "symbol": {
        "id": "x#f",
        "name": "f",
        "kind": "method",
        "path": "x",
        "span": "L1-L2"
      },
      "path": "x",
      "inDegree": 0,
      "hits": [
        {
          "line": 7,
          "text": "found"
        }
      ],
      "questionableInDegree": 0,
      "stale": true
    }
  ],
  "truncated": {
    "files": 0,
    "hits": 0
  }
}"#
    );
}

#[test]
fn false_strict_is_omitted() {
    assert_eq!(
        grep_result_json(&result("x", 7, vec![], false)),
        EMPTY_RESULT
    );
}

#[test]
fn true_strict_is_last() {
    let mut r = result("x", 7, vec![], true);
    r.saved = Some(GrepSaved {
        files: 2,
        baseline_chars: 123,
    });
    assert_eq!(
        grep_result_json(&r),
        r#"{
  "pattern": "x",
  "filesSearched": 7,
  "totalHits": 0,
  "groups": [],
  "truncated": {
    "files": 0,
    "hits": 0
  },
  "saved": {
    "files": 2,
    "baselineChars": 123
  },
  "strict": true
}"#
    );
}

#[test]
fn absent_saved_is_omitted() {
    assert_eq!(
        grep_result_json(&result("x", 7, vec![], false)),
        EMPTY_RESULT
    );
}

#[test]
fn saved_has_files_then_baseline_chars() {
    let mut r = result("x", 7, vec![], false);
    r.saved = Some(GrepSaved {
        files: 2,
        baseline_chars: 123,
    });
    assert_eq!(
        grep_result_json(&r),
        r#"{
  "pattern": "x",
  "filesSearched": 7,
  "totalHits": 0,
  "groups": [],
  "truncated": {
    "files": 0,
    "hits": 0
  },
  "saved": {
    "files": 2,
    "baselineChars": 123
  }
}"#
    );
}

#[test]
fn symbol_has_fork_field_order() {
    assert_eq!(
        grep_result_json(&result(
            "x",
            7,
            vec![group("x", "f", "L1-L2", 0, &[])],
            false
        )),
        r#"{
  "pattern": "x",
  "filesSearched": 7,
  "totalHits": 0,
  "groups": [
    {
      "symbol": {
        "id": "x#f",
        "name": "f",
        "kind": "method",
        "path": "x",
        "span": "L1-L2"
      },
      "path": "x",
      "inDegree": 0,
      "hits": []
    }
  ],
  "truncated": {
    "files": 0,
    "hits": 0
  }
}"#
    );
}

#[test]
fn hit_has_line_then_text() {
    let mut g = group("x", "f", "L1-L2", 0, &[(7, "found")]);
    g.symbol = None;
    assert_eq!(
        grep_result_json(&result("x", 7, vec![g], false)),
        r#"{
  "pattern": "x",
  "filesSearched": 7,
  "totalHits": 1,
  "groups": [
    {
      "symbol": null,
      "path": "x",
      "inDegree": 0,
      "hits": [
        {
          "line": 7,
          "text": "found"
        }
      ]
    }
  ],
  "truncated": {
    "files": 0,
    "hits": 0
  }
}"#
    );
}

#[test]
fn truncated_has_files_then_hits() {
    let mut r = result("x", 7, vec![], false);
    r.truncated = GrepTruncated { files: 2, hits: 3 };
    assert_eq!(
        grep_result_json(&r),
        r#"{
  "pattern": "x",
  "filesSearched": 7,
  "totalHits": 0,
  "groups": [],
  "truncated": {
    "files": 2,
    "hits": 3
  }
}"#
    );
}

#[test]
fn cut_surrogate_uses_node_json_stringify_escaping() {
    let r = result(
        "x",
        1,
        vec![GrepGroup {
            symbol: None,
            path: "a".into(),
            in_degree: 0,
            hits: vec![GrepHit {
                line: 1,
                text: "a\"\n\t\u{1}".into(),
                cut_surrogate: Some(0xd83d),
            }],
            questionable_in_degree: None,
            stale: false,
        }],
        false,
    );
    // Captured from Node JSON.stringify(o, null, 2).
    assert_eq!(
        grep_result_json(&r),
        r#"{
  "pattern": "x",
  "filesSearched": 1,
  "totalHits": 1,
  "groups": [
    {
      "symbol": null,
      "path": "a",
      "inDegree": 0,
      "hits": [
        {
          "line": 1,
          "text": "a\"\n\t\u0001\ud83d"
        }
      ]
    }
  ],
  "truncated": {
    "files": 0,
    "hits": 0
  }
}"#
    );
}

#[test]
fn outbox_json_fork_golden_prefix() {
    let path =
        "packages/kits/ConvergenceKit/Sources/ConvergenceKitCloudKit/Engine/ApplyInbound.swift";
    let mut first = group(
        path,
        "CloudKitStateActor.applyInbound",
        "L31-L370",
        63,
        &[
            (69, "_ = try? await OutboxStore.deleteMatchingParked("),
            (120, "_ = try? await OutboxStore.deleteMatchingParked("),
            (174, "_ = try? await OutboxStore.deleteMatchingParked("),
        ],
    );
    first.questionable_in_degree = Some(12);
    let mut r = result("OutboxStore", 87, vec![first], false);
    r.saved = Some(GrepSaved {
        files: 11,
        baseline_chars: 274446,
    });
    let golden = include_str!("../../../../tessera/tests/parity/golden/fork/grep/outbox-json.txt");
    let first_group = golden.split("    },\n    {").next().unwrap();
    let expected = format!("{}    }}\n  ],\n  \"truncated\": {{\n    \"files\": 0,\n    \"hits\": 0\n  }},\n  \"saved\": {{\n    \"files\": 11,\n    \"baselineChars\": 274446\n  }}\n}}", first_group.replacen("\"totalHits\": 51", "\"totalHits\": 3", 1));
    assert_eq!(grep_result_json(&r), expected);
}
