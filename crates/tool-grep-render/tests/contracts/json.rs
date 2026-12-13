use crate::fixtures::{group, result};
use serde_json::{json, Value};
use tool_grep_index::result::{GrepGroup, GrepHit, GrepSaved};
use tool_grep_render::grep_result_json;

#[test]
fn optional_fields_follow_the_search_and_the_group() {
    let mut r = result("x", 7, vec![group("a", "f", "L1-L2", 1, &[(2, "hit")])], false);
    let plain: Value = serde_json::from_str(&grep_result_json(&r)).unwrap();
    for key in ["strict", "saved"] {
        assert!(plain.get(key).is_none());
    }
    let g = &plain["groups"][0];
    assert!(g.get("stale").is_none() && g.get("questionableInDegree").is_none());
    assert_eq!(g["symbol"]["id"], "a#f");
    assert_eq!(g["hits"], json!([{"line":2,"text":"hit"}]));
    r.strict = true;
    r.groups[0].stale = true;
    r.groups[0].questionable_in_degree = Some(1);
    r.saved = Some(GrepSaved {
        files: 1,
        baseline_chars: 100,
    });
    r.truncated.hits = 3;
    let marked: Value = serde_json::from_str(&grep_result_json(&r)).unwrap();
    let keys = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    assert_eq!(
        keys(&marked),
        [
            "pattern",
            "filesSearched",
            "totalHits",
            "groups",
            "truncated",
            "saved",
            "strict"
        ]
    );
    let g = &marked["groups"][0];
    assert_eq!(
        keys(g),
        ["symbol", "path", "inDegree", "hits", "questionableInDegree", "stale"]
    );
    assert_eq!(keys(&g["symbol"]), ["id", "name", "kind", "path", "span"]);
    assert_eq!(keys(&g["hits"][0]), ["line", "text"]);
    assert_eq!(keys(&marked["saved"]), ["files", "baselineChars"]);
    assert_eq!(keys(&marked["truncated"]), ["files", "hits"]);
    assert_eq!(marked["strict"], true);
    assert_eq!(marked["groups"][0]["stale"], true);
    assert_eq!(marked["groups"][0]["questionableInDegree"], 1);
    assert_eq!(marked["saved"], json!({"files":1,"baselineChars":100}));
    assert_eq!(marked["truncated"], json!({"files":0,"hits":3}));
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
