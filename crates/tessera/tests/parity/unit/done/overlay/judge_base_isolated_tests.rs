// codechi:test zut
use crate::done::overlay::judge_base_isolated;

#[test]
fn zut_judge_base_isolated() {
    let mut failed = Vec::new();
    for (case, answer, pass, evidence) in [
        ("no hits", "{\"results\": []}\n--- exit 0 ---\n", true, "names no node `added`"),
        ("another name", "{\"results\":[{\"node\":{\"name\":\"added_later\"}}]}\n--- exit 0 ---\n", true,
            "names no node `added`"),
        ("empty bare array", "[]\n--- exit 0 ---\n", true, "names no node `added`"),
        ("hit after another",
            "{\"results\":[{\"node\":{\"name\":\"f1\"}},{\"node\":{\"name\":\"added\"}}]}\n--- exit 0 ---\n", false,
            "names the worktree's `added`"),
        ("hit in a bare array", "[{\"node\":{\"name\":\"added\"}}]\n--- exit 0 ---\n", false,
            "names the worktree's `added`"),
        ("non-0 exit", "{\"results\":[]}\n--- stderr ---\nboom\n--- exit 75 ---\n", false, "--- exit 75 ---"),
        ("not JSON", "No results\n--- exit 0 ---\n", false, "stdout is not JSON"),
        ("an object with no results array", "{\"message\": \"x\"}\n--- exit 0 ---\n", false,
            "has no `results` array"),
    ] {
        if std::panic::catch_unwind(|| {
            let got = judge_base_isolated(answer);
            assert_eq!(
                (got.id.as_str(), got.pass, got.owner.as_str(), got.site.as_str()),
                ("6b4", pass, "sync", "crates/index/src/overlay/build_overlay.rs:42"),
                "{case}"
            );
            assert!(got.evidence.contains(evidence), "{case}: {}", got.evidence);
        }).is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
