// codechi:test rit
use super::engine_test_support::put;
use super::reconcile::reconcile;
use ::repo_state::engine::sync_candidate::SyncCandidate;
use super::sync_plan::SyncPlan;
use ::source_files::{hash_content, stat_of, SourceStat};
use ::repo_state::git::temp_dir;

fn candidate(path: &str, hash: Option<String>, in_scope: bool) -> SyncCandidate {
    SyncCandidate { path: path.into(), tracked_hash: hash, tracked_stat: None, never_parsed: false, in_scope }
}

#[test]
fn rit_verdicts_are_gathered_in_candidate_order_on_several_threads() {
    let root = temp_dir("reconcile");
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
    let plan = reconcile(&root, &candidates, 3, 2, &|| false);
    let unreadable = plan.unreadable.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>();
    assert_eq!(unreadable, ["e.rs"]);
    let expected = SyncPlan {
        added: vec!["a.rs".into(), "d.rs".into()],
        modified: vec!["b.rs".into()],
        removed: vec!["gone.rs".into()],
        unchanged: 1,
        restat: Vec::new(),
        unreadable: plan.unreadable.clone(),
    };
    assert_eq!(plan, expected);
}

#[test]
fn rit_same_bytes_under_a_new_stat_are_unchanged_and_listed_for_a_stat_refresh() {
    let root = temp_dir("reconcile-restat");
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
            tracked_stat: Some((older, older.modified_at + 5_000)),
            never_parsed: false,
            in_scope: true,
        },
        SyncCandidate {
            path: "b.rs".into(),
            tracked_hash: Some(hash_content("fn b() {}\n")),
            tracked_stat: Some((on_disk("b.rs"), on_disk("b.rs").modified_at + 5_000)),
            never_parsed: false,
            in_scope: true,
        },
    ];
    let plan = reconcile(&root, &candidates, 2, 2, &|| false);
    assert_eq!(plan.restat, vec![("a.rs".to_string(), on_disk("a.rs"))]);
    assert_eq!(plan.unchanged, 2, "a restat counts as unchanged");
    assert!(plan.added.is_empty() && plan.modified.is_empty() && plan.removed.is_empty());
}

#[test]
fn rit_stop_keeps_only_the_first_verdict_with_one_worker_and_one_slot() {
    let root = temp_dir("reconcile-stop");
    let candidates = ["a.rs", "b.rs"].map(|path| candidate(path, Some("old".into()), false));
    let plan = reconcile(&root, &candidates, 1, 1, &|| true);
    assert_eq!(plan.removed, ["a.rs"]);
}
