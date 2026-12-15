use repo_state_candidates::{merge_candidates::merge_candidates, whole_tree_candidates::whole_tree_candidates};
use std::path::Path;
use shared_model::ScanConfig;
use source_data::SourceStat;

#[test]
fn merging_keeps_one_sorted_entry_per_path_with_its_index_history() {
    let stat = SourceStat {
        size: 10,
        modified_at: 100,
    };
    let candidates = merge_candidates(
        vec!["new.rs".into(), "a.rs".into(), "a.rs".into()],
        vec![
            ("gone.rs".into(), "old".into(), None, false),
            ("a.rs".into(), "hash".into(), Some(stat), true),
        ],
    );
    let paths: Vec<_> = candidates.iter().map(|c| (c.path.as_str(), c.in_scope)).collect();
    assert_eq!(paths, [("a.rs", true), ("gone.rs", false), ("new.rs", true)]);
    assert_eq!(candidates[0].tracked_stat, Some(stat));
    assert_eq!(candidates[0].tracked_hash.as_deref(), Some("hash"));
    assert!(candidates[0].never_parsed);
    assert_eq!(candidates[1].tracked_hash.as_deref(), Some("old"));
    assert!(candidates[2].tracked_hash.is_none() && !candidates[2].never_parsed);
}

#[test]
fn a_full_scan_counts_only_discovered_files_and_carries_no_stat_shortcuts() {
    let root = Path::new("/candidates");
    let mut sources = source_memory::MemorySource::default();
    sources.insert(root.join("a.rs"), "fn a() {}", 1);
    let tracked = vec![("gone.rs".into(), "old".into()), ("a.rs".into(), "hash".into())];
    let (items, checked) = whole_tree_candidates(&sources, root, tracked, &ScanConfig::default());
    assert_eq!(checked, 1);
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|c| c.tracked_stat.is_none() && !c.never_parsed));
}
