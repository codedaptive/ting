// codechi:test zut
use super::watched_with_nothing_pending::watched_with_nothing_pending as decide;
use ::builder::BuilderFreshness;

fn freshness(watching: bool, degraded: Option<&str>, recovering: bool, pending: &[&str]) -> BuilderFreshness {
    BuilderFreshness {
        root: "/repo".into(),
        watching,
        caught_up: true,
        degraded_reason: degraded.map(str::to_owned),
        recovering,
        pending_files: pending.iter().map(|path| path.to_string()).collect(),
    }
}

#[test]
fn watched_with_nothing_pending() {
    let rows: [(&str, Option<BuilderFreshness>, bool); 4] = [
        ("not held", None, false),
        ("watched, nothing pending", Some(freshness(true, None, false, &[])), true),
        ("first catch-up still owed", Some(BuilderFreshness { caught_up: false, ..freshness(true, None, false, &[]) }), false),
        ("a file changed, not synced", Some(freshness(true, None, false, &["src/a.rs"])), false),
    ];
    for (case, fresh, expected) in rows {
        assert_eq!(decide(fresh.as_ref()), expected, "{case}");
    }
}
