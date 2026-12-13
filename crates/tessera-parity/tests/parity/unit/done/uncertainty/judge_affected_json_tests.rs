use crate::done::RuleOutcome;
use crate::done::uncertainty::judge_affected_json;

/// Rule 49: affected's marked entries are listed again in `"uncertainTests": ["<path>"]` beside `affectedTests`,
/// left out when no entry is marked.
fn zut_judge_affected_json() {
    for (case, body, want) in [
        ("marked", r#"{"affectedTests": ["a", "b"], "uncertainTests": ["b"]}"#, None),
        ("left out when none is marked", r#"{"affectedTests": ["a"]}"#, None),
        ("empty instead of left out", r#"{"affectedTests": ["a"], "uncertainTests": []}"#, Some("left out")),
        ("not in affectedTests", r#"{"affectedTests": ["a"], "uncertainTests": ["c"]}"#, Some("lists c")),
        ("not paths", r#"{"affectedTests": ["a"], "uncertainTests": [1]}"#, Some("not an array of paths")),
        ("no affectedTests", r#"{"basis": "graph-reachability"}"#, Some("not an affected JSON")),
    ] {
        let verdict = judge_affected_json("affected/q-json", &format!("{body}\n--- exit 0 ---\n"));
        assert_eq!((verdict.rule, verdict.answer.as_str()), (49, "affected/q-json"), "{case}");
        assert_eq!(verdict.owner, "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:31");
        match want {
            None => assert_eq!(verdict.outcome, RuleOutcome::Pass, "{case}"),
            Some(part) => assert!(matches!(&verdict.outcome, RuleOutcome::Fail(f) if f.contains(part)), "{case}: {verdict:?}"),
        }
    }
}

case_table! {
    zut_judge_affected_json,
}
