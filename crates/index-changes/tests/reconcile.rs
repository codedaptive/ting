use source_memory::MemorySource;
use source_api::SourceRead;
use std::path::Path;
use ::repo_state_candidates::sync_candidate::SyncCandidate;
use index_changes::reconcile;

use ::source_data::SourceStat;
use ::source_model::hash_content;

fn candidate(path: &str, hash: Option<String>, in_scope: bool) -> SyncCandidate {
    SyncCandidate { path: path.into(), tracked_hash: hash, tracked_stat: None, never_parsed: false, in_scope }
}

#[test]
fn verdicts_are_gathered_in_candidate_order_on_several_threads() {
    let root = Path::new("/tree");
    let mut sources = MemorySource::default();
    for name in ["a.rs", "b.rs", "c.rs", "d.rs"] {
        sources.insert(root.join(name), format!("fn {}() {{}}\n", &name[..1]), 10);
    }
    sources.insert(root.join("e.rs/child"), "", 1);
    let stale = Some(hash_content("old"));
    let candidates = [
        candidate("a.rs", None, true),
        candidate("b.rs", stale.clone(), true),
        candidate("c.rs", Some(hash_content("fn c() {}\n")), true),
        candidate("d.rs", None, true),
        candidate("e.rs", stale.clone(), true),
        candidate("gone.rs", stale, true),
        candidate("absent", None, true),
    ];
    let plan = reconcile(&sources, root, &candidates, 3, 2);
    let unreadable = plan.unreadable.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>();
    assert_eq!(unreadable, ["e.rs"]);

    assert_eq!(plan.added, ["a.rs", "d.rs"]);
    assert_eq!(plan.modified, ["b.rs"]);
    assert_eq!(plan.removed, ["gone.rs"]);
    assert_eq!(plan.unchanged, 1);
    assert!(plan.restat.is_empty());
}

#[test]
fn matching_bytes_refresh_changed_stats_but_retry_cancelled_parses() {
    let root = Path::new("/tree");
    let mut sources = MemorySource::default();
    sources.insert(root.join("a.rs"), "fn a() {}\n", 1001);
    sources.insert(root.join("b.rs"), "fn b() {}\n", 1001);
    let on_disk = |rel: &str| sources.stat(&root.join(rel)).unwrap();
    let older = SourceStat { modified_at: on_disk("a.rs").modified_at - 1_000, ..on_disk("a.rs") };
    let candidates = [
        SyncCandidate {
            path: "a.rs".into(),
            tracked_hash: Some(hash_content("fn a() {}\n")),
            tracked_stat: Some(older),
            never_parsed: false,
            in_scope: true,
        },
        SyncCandidate {
            path: "b.rs".into(),
            tracked_hash: Some(hash_content("fn b() {}\n")),
            tracked_stat: Some(on_disk("b.rs")),
            never_parsed: false,
            in_scope: true,
        },
    ];
    let plan = reconcile(&sources, root, &candidates, 2, 2);
    assert_eq!(plan.restat, vec![("a.rs".to_string(), on_disk("a.rs"))]);
    assert_eq!(plan.unchanged, 2, "a restat counts as unchanged");
    assert!(plan.added.is_empty() && plan.modified.is_empty() && plan.removed.is_empty());
    let [_, mut retry] = candidates;
    retry.never_parsed = true;
    assert_eq!(reconcile(&sources, root, &[retry], 1, 1).modified, ["b.rs"]);
}

#[test]
fn rit_a_recorded_mtime_of_zero_is_never_trusted() {
    let root = Path::new("/tree");
    let mut sources = MemorySource::default();
    sources.insert(root.join("a.rs"), "changed", 0);
    let recorded = sources.stat(&root.join("a.rs")).unwrap();
    assert_eq!(recorded.modified_at, 0, "the file's own mtime is the epoch, so the stats are equal");
    let mut tracked = candidate("a.rs", Some("not-the-content-hash".into()), true);
    tracked.tracked_stat = Some(recorded);
    assert_eq!(reconcile(&sources, root, &[tracked], 1, 1).modified, ["a.rs"]);
}

#[test]
fn scope_and_empty_inputs() {
    use index_changes::ScopeVerdict::{self, *};
    let sources = MemorySource::default();
    let root = Path::new("/tree");
    let overrides = [(".extra".into(), shared_model::Language::Rust)].into();
    let verdict = |name| ScopeVerdict::of(&sources, name, root, Some(&overrides), |s| s == "skip.zzz");
    assert_eq!(verdict("skip.zzz"), Ignored);
    assert_eq!(verdict("other.zzz"), NotIndexable);
    assert_eq!(verdict("a.rs"), InScope);
    assert_eq!(verdict("a.extra"), InScope);
    assert_eq!(reconcile(&sources, root, &[], 1, 1), Default::default());
    let excluded = [candidate("skip.zzz", Some("old".into()), false)];
    assert_eq!(reconcile(&sources, root, &excluded, 1, 1).removed, ["skip.zzz"]);
}
