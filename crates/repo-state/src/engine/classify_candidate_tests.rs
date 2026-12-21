// codechi:test zut
use std::collections::HashMap;
use std::time::{Duration, SystemTime};

use super::classify_candidate::classify_candidate;
use super::content_memo::ContentMemo;
use super::disk_content_hash::DiskContent;
use super::path_change::PathChange;
use super::sync_candidate::SyncCandidate;
use crate::temp_dir;
use ::source_files::{hash_content, stat_of, SourceStat};

#[test]
fn uncached_candidates_classify_by_row_and_disk() {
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
        assert_eq!(classify_candidate(&root, &candidate, &stamps, None).0, expected);
    }
}

#[test]
fn a_trusted_memo_entry_answers_without_reading_the_file() {
    let root = temp_dir("candidate-memo-hit");
    let file = root.join("a.rs");
    std::fs::write(&file, "fn disk() {}\n").unwrap();
    std::fs::File::options().write(true).open(&file).unwrap()
        .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1)).unwrap();
    let remembered = hash_content("fn memo() {}\n");
    let candidate = SyncCandidate {
        path: "a.rs".into(), tracked_hash: Some(remembered.clone()), tracked_stat: None,
        never_parsed: false, in_scope: true,
    };
    let entry = |hashed_at| DiskContent {
        stat: SourceStat { size: 13, modified_at: 1000 },
        hashed_at,
        hash: Some(remembered.clone()),
    };
    for (memo, expected) in [
        (None, PathChange::Modified),
        (Some(entry(2000)), PathChange::Unchanged),
        (Some(entry(1500)), PathChange::Modified),
    ] {
        let memo = memo.map(|e| ContentMemo(HashMap::from([("a.rs".to_owned(), e)])));
        let change = classify_candidate(&root, &candidate, &HashMap::new(), memo.as_ref()).0;
        assert_eq!(change, expected, "{:?}", memo.as_ref().map(|m| m.0["a.rs"].hashed_at));
    }
}
