// codechi:test zut
use super::watched_pending_files::watched_pending_files;
use ::builder::BuilderFreshness;

#[test]
fn watched_pending_files_requires_a_healthy_watch() {
    let fresh = |watching, degraded: Option<&str>, recovering, pending: &[&str]| {
        Some(BuilderFreshness {
            root: "/repo".into(),
            watching,
            caught_up: true,
            degraded_reason: degraded.map(str::to_owned),
            recovering,
            pending_files: pending.iter().map(|path| path.to_string()).collect(),
        })
    };
    let rows = [
        ("not held", None, None),
        (
            "watched",
            fresh(true, None, false, &["src/a.rs", "src/b.rs"]),
            Some(vec![String::from("src/a.rs"), String::from("src/b.rs")]),
        ),
        ("nothing pending", fresh(true, None, false, &[]), Some(vec![])),
        ("not watching", fresh(false, None, false, &["src/a.rs"]), None),
        ("degraded", fresh(true, Some("too many files"), false, &["src/a.rs"]), None),
        ("recovering", fresh(true, None, true, &["src/a.rs"]), None),
        (
            "first catch-up still owed",
            fresh(true, None, false, &["src/a.rs"]).map(|f| BuilderFreshness { caught_up: false, ..f }),
            None,
        ),
    ];
    for (case, freshness, expected) in rows {
        assert_eq!(watched_pending_files(freshness.as_ref()), expected, "{case}");
    }
}
