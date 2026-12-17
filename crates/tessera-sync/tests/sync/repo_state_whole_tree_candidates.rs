use ::index_build::engine_test_support::put;
use ::repo_state_candidates::sync_candidate::SyncCandidate;
use ::repo_state_candidates::whole_tree_candidates::whole_tree_candidates;
use ::shared_model::ScanConfig;
use shared::test_support::TempDir;

fn candidate(path: &str, tracked_hash: Option<&str>, in_scope: bool) -> SyncCandidate {
    SyncCandidate { path: path.into(), tracked_hash: tracked_hash.map(str::to_string), tracked_stat: None, never_parsed: false, in_scope }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_discovered_files_are_in_scope_and_tracked_files_discovery_drops_are_not", move || {
        let root = TempDir::new("whole-tree-candidates");
        put(&root, "b.rs", "fn b() {}\n");
        put(&root, "a.rs", "fn a() {}\n");
        put(&root, "skip/c.rs", "fn c() {}\n");
        let tracked = vec![("a.rs".to_string(), "ha".to_string()), ("gone.rs".to_string(), "hg".to_string())];
        let scan = ScanConfig { exclude: vec!["skip/".into()], ..ScanConfig::default() };
        let (candidates, files_checked) = whole_tree_candidates(&source_files::DiskSource, &root, tracked, &scan);
        assert_eq!(files_checked, 2);
        assert_eq!(
            candidates,
            vec![candidate("a.rs", Some("ha"), true), candidate("b.rs", None, true), candidate("gone.rs", Some("hg"), false)]
        );
    });
}
