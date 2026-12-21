// codechi:test zut
use super::classify_candidate::classify_candidate;
use super::classify_discovered_path::classify_discovered_path;
use super::path_change::PathChange;
use super::sync_candidate::SyncCandidate;
use crate::temp_dir;
use ::source_files::stat_of;

#[test]
fn uncached_candidates_match_discovered_paths() {
    let root = temp_dir("candidate-no-memo");
    std::fs::write(root.join("a.rs"), "abc").unwrap();
    let metadata = std::fs::metadata(root.join("a.rs")).unwrap();
    let stat = stat_of(&metadata, 3);
    let stamp = Some((stat, stat.modified_at + 1000));
    for (hash, in_scope, recorded, expected) in [
        (None, true, None, PathChange::Added),
        (Some("old"), true, None, PathChange::Modified),
        (Some("old"), true, stamp, PathChange::Unchanged),
        (Some("old"), false, stamp, PathChange::Removed),
        (None, false, None, PathChange::Absent),
    ] {
        let candidate = SyncCandidate {
            path: "a.rs".into(), tracked_hash: hash.map(String::from), tracked_stat: None,
            never_parsed: false, in_scope,
        };
        let stamps = recorded.into_iter().map(|s| (candidate.path.clone(), s)).collect();
        let change = classify_candidate(&root, &candidate, &stamps, None).0;
        assert_eq!(change, expected);
        assert_eq!(change, classify_discovered_path(&root, "a.rs", hash, recorded, in_scope));
    }
}
