// codechi:test rit
use super::merge_candidates::merge_candidates;
use super::sync_candidate::SyncCandidate;
use ::source_files::SourceStat;

type Tracked = Option<(SourceStat, i64)>;

fn stat(size: u64, modified_at: i64) -> (SourceStat, i64) {
    (SourceStat { size, modified_at }, modified_at + 5_000)
}

fn candidate(path: &str, tracked: Option<(&str, Tracked)>, in_scope: bool) -> SyncCandidate {
    SyncCandidate {
        path: path.into(),
        tracked_hash: tracked.map(|(hash, _)| hash.to_string()),
        tracked_stat: tracked.and_then(|(_, stat)| stat),
        never_parsed: false,
        in_scope,
    }
}

fn tracked(path: &str, hash: &str, stat: Tracked) -> (String, String, Tracked, bool) {
    (path.into(), hash.into(), stat, false)
}

#[test]
fn discovered_paths_are_in_scope_and_tracked_only_ones_are_not_sorted_by_path_with_their_stat() {
    let paths = vec!["c.rs".to_string(), "a.rs".to_string()];
    let records = vec![
        tracked("gone.rs", "hg", None),
        tracked("a.rs", "ha", Some(stat(10, 100))),
        tracked("b.rs", "hb", Some(stat(20, 200))),
    ];
    assert_eq!(
        merge_candidates(paths, records),
        vec![
            candidate("a.rs", Some(("ha", Some(stat(10, 100)))), true),
            candidate("b.rs", Some(("hb", Some(stat(20, 200)))), false),
            candidate("c.rs", None, true),
            candidate("gone.rs", Some(("hg", None)), false),
        ]
    );
}

#[test]
fn a_path_listed_twice_is_one_candidate_carrying_its_record() {
    let paths = vec!["a.rs".to_string(), "a.rs".to_string()];
    let records = vec![tracked("a.rs", "ha", Some(stat(10, 100)))];
    assert_eq!(merge_candidates(paths, records), vec![candidate("a.rs", Some(("ha", Some(stat(10, 100)))), true)]);
}

#[test]
fn nothing_discovered_or_tracked_is_no_candidate() {
    assert!(merge_candidates(Vec::new(), Vec::new()).is_empty());
}
