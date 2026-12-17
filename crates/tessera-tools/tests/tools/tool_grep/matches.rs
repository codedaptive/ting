use super::*;

pub(super) fn rit_text_groups_hits_under_symbols() {
    let repo = repo();
    let answer = text(&repo, &[], json!({"pattern":"Needle"}));
    assert!(
        answer.contains("alpha") && answer.contains("src/inside/a.ts") && answer.contains("L1:"),
        "{answer}"
    );
}

pub(super) fn rit_json_has_fork_key_order_and_strict_flag() {
    let repo = repo();
    let answer = text(
        &repo,
        &[],
        json!({"pattern":"Needle", "json":true, "strict":true}),
    );
    let value: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(value["totalHits"], 1);
    assert_eq!(value["strict"], true);
    assert!(value["groups"][0].get("questionableInDegree").is_none());
    let positions: Vec<_> = [
        "\"pattern\"",
        "\"filesSearched\"",
        "\"totalHits\"",
        "\"groups\"",
        "\"truncated\"",
        "\"saved\"",
        "\"strict\"",
    ]
    .iter()
    .map(|key| answer.find(key).unwrap())
    .collect();
    assert!(positions.windows(2).all(|w| w[0] < w[1]), "{answer}");
}

pub(super) fn rit_cross_file_exact_match_is_questionable_and_strict_drops_it() {
    let repo = IndexedRepo::new(
        "grep-questionable",
        &[
            (
                "target.ts",
                "export function target() { return 'special_marker'; }\n",
            ),
            ("caller.ts", "export function caller() { target(); }\n"),
        ],
    );
    let normal = text(&repo, &[], json!({"pattern":"special_marker"}));
    assert!(normal.contains("1 in-edges (1 questionable)"), "{normal}");
    let strict = text(
        &repo,
        &[],
        json!({"pattern":"special_marker", "strict":true}),
    );
    assert!(
        strict.contains("0 in-edges") && !strict.contains("questionable"),
        "{strict}"
    );
    let project = repo.project();
    let store = project.graph().store();
    let target = store
        .nodes_by_name("target")
        .unwrap()
        .into_iter()
        .next()
        .unwrap();
    let edges = store
        .edges_in(&target.id, &[::shared_model::EdgeKind::Calls])
        .unwrap();
    assert_eq!(edges.len(), 1);
    assert_eq!(
        edges[0].metadata.as_ref().unwrap()["resolvedBy"],
        "exact-match"
    );
}

pub(super) fn rit_json_answer_matches_the_complete_fork_text() {
    let repo = IndexedRepo::new("grep-json-golden", &[("a.ts", "// needle\n")]);
    let answer = text(&repo, &[], json!({"pattern":"needle", "json":true}));
    assert_eq!(
        answer,
        r#"{
  "pattern": "needle",
  "filesSearched": 1,
  "totalHits": 1,
  "groups": [
    {
      "symbol": null,
      "path": "a.ts",
      "inDegree": 0,
      "hits": [
        {
          "line": 1,
          "text": "// needle"
        }
      ]
    }
  ],
  "truncated": {
    "files": 0,
    "hits": 0
  },
  "saved": {
    "files": 1,
    "baselineChars": 10
  }
}"#.replace(
            "\n}",
            &format!(
                ",\n  \"indexState\": [\n    {{\n      \"folder\": {},\n      \"revision\": null,\n      \"writes\": 1\n    }}\n  ]\n}}",
                serde_json::to_string(repo.root().to_str().unwrap()).unwrap()
            ),
        )
    );
}
