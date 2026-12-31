// codechi:test rit
//! Registered grep over indexes built by sync.
use super::indexed_repo::IndexedRepo;
use serde_json::{json, Value};
use ::server_core::anchor::RepoAnchor;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::cli::registry::tool_registry;

const FILES: &[(&str, &str)] = &[
    (
        "src/inside/a.ts",
        "export function alpha() { return 'Needle.foo'; }\n",
    ),
    (
        "src/outside/b.ts",
        "export function beta() { return 'needleXfoo'; }\n",
    ),
];

/// The repository the read-only tests here share, indexed once.
fn repo() -> &'static IndexedRepo {
    IndexedRepo::shared("grep", FILES)
}

fn call(repo: &IndexedRepo, focus: &[&str], args: Value) -> ToolResult {
    let Value::Object(args) = args else {
        panic!("not an object")
    };
    let call = ToolCall {
        project_path: repo.root().to_path_buf(),
        focus: focus.iter().map(|s| s.to_string()).collect(),
        args,
        anchor: RepoAnchor {
            launch_dir: repo.root().to_path_buf(),
            root: repo.root().to_path_buf(),
            common_dir: None,
        },
        projects: repo.projects.clone(),
    };
    tool_registry()
        .get("grep")
        .expect("grep registered")
        .call(&call)
        .unwrap()
}

fn text(repo: &IndexedRepo, focus: &[&str], args: Value) -> String {
    let result = call(repo, focus, args);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

#[test]
fn rit_text_groups_hits_under_symbols() {
    let repo = repo();
    let answer = text(&repo, &[], json!({"pattern":"Needle"}));
    assert!(
        answer.contains("alpha") && answer.contains("src/inside/a.ts") && answer.contains("L1:"),
        "{answer}"
    );
}

#[test]
fn rit_json_has_fork_key_order_and_strict_flag() {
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

#[test]
fn rit_cross_file_exact_match_is_questionable_and_strict_drops_it() {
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
        .edges_in(&target.id, &[::shared::EdgeKind::Calls])
        .unwrap();
    assert_eq!(edges.len(), 1);
    assert_eq!(
        edges[0].metadata.as_ref().unwrap()["resolvedBy"],
        "exact-match"
    );
}

#[test]
fn rit_json_answer_matches_the_complete_fork_text() {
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

#[test]
fn rit_ignore_case_and_fixed_are_forwarded() {
    let repo = repo();
    let answer = text(
        &repo,
        &[],
        json!({"pattern":"needle.foo", "ignore_case":true, "fixed":true, "json":true}),
    );
    let result: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(result["totalHits"], 1);
    assert_eq!(result["groups"][0]["path"], "src/inside/a.ts");
}

#[test]
fn rit_in_scope_and_unknown_prefix_guidance() {
    let repo = repo();
    let answer = text(
        &repo,
        &[],
        json!({"pattern":"needle", "ignore_case":true, "in":"src/inside", "json":true}),
    );
    let result: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(result["filesSearched"], 1);
    assert_eq!(result["groups"][0]["path"], "src/inside/a.ts");
    let answer = text(&repo, &[], json!({"pattern":"needle", "in":"missing"}));
    assert!(
        answer.contains("nothing indexed under")
            && answer.contains("Pass a repo-relative path prefix")
            && answer.contains("omit `in`"),
        "{answer}"
    );
}

#[test]
fn rit_focus_reports_outside_hits_and_repo_scope_lifts_it() {
    let repo = repo();
    let answer = text(&repo, &["src/inside"], json!({"pattern":"needleXfoo"}));
    assert!(
        answer.starts_with("No results inside this session's focus (")
            && answer.contains("scope: \"repo\""),
        "{answer}"
    );
    let answer = text(
        &repo,
        &["src/inside"],
        json!({"pattern":"needleXfoo", "scope":"repo"}),
    );
    assert!(answer.contains("src/outside/b.ts"), "{answer}");
}

#[test]
fn rit_zero_hits_explain_the_index_was_searched() {
    let repo = repo();
    let answer = text(&repo, &[], json!({"pattern":"neverfound"}));
    assert!(
        answer.starts_with("no hits for \"neverfound\" in 2 indexed files.")
            && answer.contains("All indexed code was searched"),
        "{answer}"
    );
}

#[test]
fn rit_invalid_inputs_are_success_shaped_guidance() {
    let repo = repo();
    assert_eq!(
        text(&repo, &[], json!({"pattern":null})),
        "grep needs a `pattern` string (a regex, or a literal with fixed: true)."
    );
    assert_eq!(
        text(&repo, &[], json!({"pattern":"x", "strict":"yes"})),
        "strict must be true or false."
    );
    assert_eq!(text(&repo, &[], json!({"pattern":"(", "ignore_case":true})), "invalid pattern \"(\": Invalid regular expression: /(/i: Unterminated group. Fix the regex, or pass fixed: true to search for it literally.");
}

#[test]
fn rit_edited_indexed_file_is_a_stale_unattributed_group() {
    let repo = IndexedRepo::new("grep-edited", FILES);
    std::fs::write(
        repo.root().join("src/inside/a.ts"),
        "export function changed() { return 'newneedle'; }\n",
    )
    .unwrap();
    let answer = text(&repo, &[], json!({"pattern":"newneedle", "json":true}));
    let result: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(result["groups"][0]["stale"], true);
    assert!(result["groups"][0]["symbol"].is_null());
    assert_eq!(result["groups"][0]["path"], "src/inside/a.ts");
}
