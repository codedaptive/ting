// codechi:test zut
use crate::done::lineage::{fresh_job_lines, LineageRun};

#[test]
fn zut_fresh_job_lines() {
    let mut failed = Vec::new();
    for (case, facts, want) in [
        ("no fresh_job facts", vec![("fresh_root", "/w/x")], vec![]),
        (
            "a trailing slash on the root",
            vec![("fresh_job", "2026-12-24T10:00:01Z job start open /w/x/")],
            vec![("open", "/w/x", "2026-12-24T10:00:01Z job start open /w/x/")],
        ),
        (
            "an end line and another fact are skipped",
            vec![
                ("fresh_job", "2026-12-24T10:00:02Z job end open /w/x ok"),
                ("ninth_job", "2026-12-24T10:00:03Z job start open /w/x"),
            ],
            vec![],
        ),
        (
            "two lines in order",
            vec![
                ("fresh_job", "2026-12-24T10:00:04Z job start sync /w/y"),
                ("fresh_job", "2026-12-24T10:00:05Z job start open /w/x"),
            ],
            vec![
                ("sync", "/w/y", "2026-12-24T10:00:04Z job start sync /w/y"),
                ("open", "/w/x", "2026-12-24T10:00:05Z job start open /w/x"),
            ],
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
        if std::panic::catch_unwind(|| assert_eq!(fresh_job_lines(&run), want, "{case}")).is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
