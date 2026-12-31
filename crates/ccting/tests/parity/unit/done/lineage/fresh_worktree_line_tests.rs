// codechi:test zut
use crate::done::lineage::{fresh_worktree_line, LineageRun};

#[test]
fn zut_fresh_worktree_line() {
    let mut failed = Vec::new();
    for (case, facts, want) in [
        ("no fresh worktree fact", vec![("shape_levels", "3")], ""),
        (
            "not run",
            vec![("fresh_worktree", "not run: level 9 is past the depth ceiling of 8")],
            "\nFresh worktree: not run: level 9 is past the depth ceiling of 8.\n",
        ),
        (
            "cut and ready",
            vec![
                ("fresh_worktree", "cut"),
                ("fresh_root", "/w/run/levels/3-fresh"),
                ("fresh_parent", "lineage-request"),
                ("fresh_commit", "c0ffee"),
                ("fresh_first_call_exit", "75"),
                ("fresh_first_call_note", "queued"),
                ("seconds_fresh_ready", "4"),
                ("fresh_job", "2026-12-24T10:00:00Z job start sync /w/run/levels/2-request"),
                ("fresh_job", "2026-12-24T10:00:01Z job start open /w/run/levels/3-fresh/"),
                ("fresh_job", "2026-12-24T10:00:02Z job start watch-sync /w/run/levels/3-fresh"),
            ],
            "\nFresh worktree: 3-fresh cut from lineage-request at c0ffee; first call exit 75 (queued); ready in 4 s; first job open.\n",
        ),
        (
            "cut, no job for the folder",
            vec![
                ("fresh_worktree", "cut"),
                ("fresh_root", "/w/run/levels/3-fresh"),
                ("fresh_parent", "lineage-request"),
                ("fresh_commit", "c0ffee"),
                ("fresh_first_call_exit", "75"),
                ("fresh_first_call_note", "building"),
                ("seconds_fresh_ready", "12"),
                ("fresh_job", "2026-12-24T10:00:00Z job start open /w/run/levels/2-request"),
            ],
            "\nFresh worktree: 3-fresh cut from lineage-request at c0ffee; first call exit 75 (building); ready in 12 s; no job.\n",
        ),
        (
            "ready exit 0",
            vec![
                ("fresh_worktree", "cut"),
                ("fresh_root", "/w/run/levels/3-fresh"),
                ("fresh_parent", "lineage-request"),
                ("fresh_commit", "c0ffee"),
                ("fresh_first_call_exit", "75"),
                ("fresh_first_call_note", "queued"),
                ("fresh_ready_exit", "0"),
                ("seconds_fresh_ready", "4"),
            ],
            "\nFresh worktree: 3-fresh cut from lineage-request at c0ffee; first call exit 75 (queued); ready in 4 s; no job.\n",
        ),
        (
            "query failed",
            vec![
                ("fresh_worktree", "cut"),
                ("fresh_root", "/w/run/levels/3-fresh"),
                ("fresh_parent", "lineage-request"),
                ("fresh_commit", "c0ffee"),
                ("fresh_first_call_exit", "1"),
                ("fresh_first_call_note", "none"),
                ("fresh_ready_exit", "1"),
            ],
            "\nFresh worktree: 3-fresh cut from lineage-request at c0ffee; first call exit 1 (none); query exit 1, answer in fresh-worktree/probe.txt; no job.\n",
        ),
    ] {
        let run = LineageRun {
            name: "r".into(),
            facts: facts.into_iter().map(|(key, value)| (key.into(), value.into())).collect(),
            steps: vec![],
            guidance: vec![],
            ninth: vec![],
            parent_moves: vec![],
        };
        if std::panic::catch_unwind(|| assert_eq!(fresh_worktree_line(&run), want, "{case}")).is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
