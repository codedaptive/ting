// codechi:test zut
use std::collections::{BTreeMap, BTreeSet};

use super::take_returning::take_returning;
use ::shared::{FileRecord, Language};
use ::watcher::ChangeSet;

fn record(path: &str, hash: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: hash.into(),
        language: Language::Rust,
        size: 12,
        modified_at: 34,
        indexed_at: 56,
        node_count: 1,
        errors: None,
        test_level: None,
        generated: None,
        reads_env: None,
    }
}

#[test]
fn base_equal_held_paths_leave_the_change_set_and_are_returned() {
    let layer = BTreeMap::from([("back.rs", "mine"), ("edited.rs", "mine"), ("gone.rs", "mine")]);
    let base = BTreeMap::from([("back.rs", "theirs"), ("edited.rs", "theirs"), ("gone.rs", "theirs")]);
    let disk = BTreeMap::from([("back.rs", "theirs"), ("edited.rs", "mine")]);
    let held: BTreeSet<String> =
        ["back.rs", "edited.rs", "gone.rs"].into_iter().map(String::from).collect();
    let mut changes = ChangeSet {
        added: vec!["new.rs".into()],
        changed: vec!["back.rs".into(), "edited.rs".into(), "other.rs".into()],
        removed: vec!["gone.rs".into()],
        full_rescan: false,
    };
    let returning = take_returning(
        &mut changes,
        &held,
        &mut |p| Ok(layer.get(p).map(|hash| record(p, hash))),
        &mut |p| Ok(base.get(p).map(|hash| hash.to_string())),
        &|p, hash, _| disk.get(p) == Some(&hash),
    )
    .unwrap();
    assert_eq!(returning, ["back.rs"]);
    assert_eq!(changes.added, ["new.rs"]);
    assert_eq!(changes.changed, ["edited.rs", "other.rs"]);
    assert_eq!(changes.removed, ["gone.rs"]);
}
