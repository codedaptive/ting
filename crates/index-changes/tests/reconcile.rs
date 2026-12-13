fn put(root: &std::path::Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

use ::repo_state_candidates::sync_candidate::SyncCandidate;
use index_changes::reconcile;

use shared::test_repo::TempDir;
use ::source_data::SourceStat;
use ::source_files_limits::stat_of;
use ::source_model::hash_content;

fn candidate(path: &str, hash: Option<String>, in_scope: bool) -> SyncCandidate {
    SyncCandidate { path: path.into(), tracked_hash: hash, tracked_stat: None, never_parsed: false, in_scope }
}

#[test]
fn verdicts_are_gathered_in_candidate_order_on_several_threads() {
    let root = TempDir::new("reconcile");
    for name in ["a.rs", "b.rs", "c.rs", "d.rs"] {
        put(&root, name, &format!("fn {}() {{}}\n", &name[..1]));
    }
    std::fs::create_dir_all(root.join("e.rs")).unwrap();
    let stale = Some(hash_content("old"));
    let candidates = [
        candidate("a.rs", None, true),
        candidate("b.rs", stale.clone(), true),
        candidate("c.rs", Some(hash_content("fn c() {}\n")), true),
        candidate("d.rs", None, true),
        candidate("e.rs", stale.clone(), true),
        candidate("gone.rs", stale, true),
    ];
    let plan = reconcile(&root, &candidates, 3, 2);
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
    let root = TempDir::new("reconcile-restat");
    put(&root, "a.rs", "fn a() {}\n");
    put(&root, "b.rs", "fn b() {}\n");
    let on_disk = |rel: &str| {
        let metadata = std::fs::metadata(root.join(rel)).unwrap();
        stat_of(&metadata, metadata.len())
    };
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
    let plan = reconcile(&root, &candidates, 2, 2);
    assert_eq!(plan.restat, vec![("a.rs".to_string(), on_disk("a.rs"))]);
    assert_eq!(plan.unchanged, 2, "a restat counts as unchanged");
    assert!(plan.added.is_empty() && plan.modified.is_empty() && plan.removed.is_empty());
    let [_, mut retry] = candidates;
    retry.never_parsed = true;
    assert_eq!(reconcile(&root, &[retry], 1, 1).modified, ["b.rs"]);
}

#[test]
fn rit_a_recorded_mtime_of_zero_is_never_trusted() {
    let root = TempDir::new("classify-path-zero-mtime");
    put(&root, "a.rs", "fn a() {}\n");
    let file = std::fs::File::options().write(true).open(root.join("a.rs")).unwrap();
    file.set_modified(std::time::UNIX_EPOCH).unwrap();
    let metadata = file.metadata().unwrap();
    let recorded = stat_of(&metadata, metadata.len());
    assert_eq!(recorded.modified_at, 0, "the file's own mtime is the epoch, so the stats are equal");
    let mut tracked = candidate("a.rs", Some("not-the-content-hash".into()), true);
    tracked.tracked_stat = Some(recorded);
    assert_eq!(reconcile(&root, &[tracked], 1, 1).modified, ["a.rs"]);
}
