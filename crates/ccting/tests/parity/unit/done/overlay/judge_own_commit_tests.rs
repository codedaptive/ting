// codechi:test zut
use crate::done::overlay::judge_own_commit;

#[test]
fn zut_judge_own_commit() {
    let own = r#"{"results":[],"indexState":[{"folder":"/w/wt","revision":"1111111111111111111111111111111111111111","writes":1},{"folder":"main","revision":"2222222222222222222222222222222222222222","writes":2}]}
--- exit 0 ---
"#;
    let base_first = r#"{"results":[],"indexState":[{"folder":"main","revision":"2222222222222222222222222222222222222222","writes":2},{"folder":"/w/wt","revision":"1111111111111111111111111111111111111111","writes":1}]}
--- exit 0 ---
"#;
    let null = r#"{"results":[],"indexState":[{"folder":"/w/wt","revision":null,"writes":1}]}
--- exit 0 ---
"#;
    let text = "f1\nIndex: 1111111111111111111111111111111111111111 write 1\nIndex: 2222222222222222222222222222222222222222 write 2\n--- exit 0 ---\n";
    let text_base_first = "f1\nIndex: 2222222222222222222222222222222222222222 write 2\nIndex: 1111111111111111111111111111111111111111 write 1\n--- exit 0 ---\n";
    let stateless = "{\"results\":[]}\n--- exit 0 ---\n";
    let refused = "--- stderr ---\nboom\n--- exit 1 ---\n";
    let mut failed = Vec::new();
    for (case, worktree, pass, evidence) in [
        ("json and text at head", vec![own, text], true,
            "2 worktree answers judged against HEAD 1111111111111111111111111111111111111111; failing: []"),
        ("json names the base first", vec![own, base_first], false,
            "2 worktree answers judged against HEAD 1111111111111111111111111111111111111111; failing: [q2 (revision 2222222222222222222222222222222222222222)]"),
        ("text names the base first", vec![text_base_first], false,
            "1 worktree answers judged against HEAD 1111111111111111111111111111111111111111; failing: [q1 (revision 2222222222222222222222222222222222222222)]"),
        ("no state", vec![stateless, null, own], false,
            "3 worktree answers judged against HEAD 1111111111111111111111111111111111111111; failing: [q1 (no state); q2 (no state)]"),
        ("a non-0 exit is not judged", vec![refused, own], true,
            "1 worktree answers judged against HEAD 1111111111111111111111111111111111111111; failing: []"),
        ("none judged", vec![refused], false,
            "0 worktree answers judged against HEAD 1111111111111111111111111111111111111111; failing: []"),
    ] {
        if std::panic::catch_unwind(|| {
            let rows: Vec<(String, String, String)> = ["q1", "q2", "q3"]
                .into_iter()
                .zip(&worktree)
                .map(|(name, answer)| (name.to_string(), answer.to_string(), base_first.to_string()))
                .collect();
            let got = judge_own_commit(&rows, "1111111111111111111111111111111111111111");
            assert_eq!(
                (got.id.as_str(), got.pass, got.evidence.as_str(), got.owner.as_str(), got.site.as_str()),
                ("6b3", pass, evidence, "tools", "crates/tool-support/src/completeness/index_state_json.rs:18"),
                "{case}"
            );
        }).is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
