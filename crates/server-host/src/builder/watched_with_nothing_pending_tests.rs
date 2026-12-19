// codechi:test zut
use super::watched_with_nothing_pending::watched_with_nothing_pending as decide;
use ::builder::BuilderFreshness;

fn freshness(watching: bool, degraded: Option<&str>, recovering: bool, pending: &[&str]) -> BuilderFreshness {
    BuilderFreshness {
        root: "/repo".into(),
        watching,
        degraded_reason: degraded.map(str::to_owned),
        recovering,
        pending_files: pending.iter().map(|path| path.to_string()).collect(),
    }
}

#[test]
fn watched_with_nothing_pending() {
    let rows: [(&str, Option<BuilderFreshness>, bool); 6] = [
        ("not held", None, false),
        ("watched, nothing pending", Some(freshness(true, None, false, &[])), true),
        ("not watching", Some(freshness(false, None, false, &[])), false),
        ("watcher degraded", Some(freshness(true, Some("too many files"), false, &[])), false),
        ("catch-up still owed", Some(freshness(true, None, true, &[])), false),
        ("a file changed, not synced", Some(freshness(true, None, false, &["src/a.rs"])), false),
    ];
    for (case, fresh, expected) in rows {
        assert_eq!(decide(fresh.as_ref()), expected, "{case}");
    }
}
