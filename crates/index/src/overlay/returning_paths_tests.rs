// codechi:test zut
use std::collections::{BTreeMap, BTreeSet};

use super::returning_paths::returning_paths;
use ::shared::{FileRecord, Language};

#[test]
fn only_held_files_matching_base_content_return() {
    for (name, layer_hash, base_hash, disk_hash, expected) in [
        ("reverted", Some("h2"), Some("h1"), "h1", vec!["p.rs"]),
        ("still edited", Some("h2"), Some("h1"), "h2", vec![]),
        ("tombstone", None, Some("h1"), "h1", vec![]),
        ("layer only", Some("h2"), None, "h2", vec![]),
        ("already equal", Some("h1"), Some("h1"), "h1", vec!["p.rs"]),
        ("third content", Some("h2"), Some("h1"), "h3", vec![]),
    ] {
        let layer = BTreeMap::from([("p.rs", layer_hash)]);
        let base = BTreeMap::from([("p.rs", base_hash)]);
        let disk = BTreeMap::from([("p.rs", disk_hash)]);
        let actual = returning_paths(
            &BTreeSet::from(["p.rs".to_owned()]),
            &mut |p| {
                Ok(layer[p].map(|hash| FileRecord {
                    path: p.into(),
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
                }))
            },
            &mut |p| Ok(base[p].map(String::from)),
            &|p, hash, stat| {
                if hash == "h1" {
                    assert!(stat.is_none(), "{name}");
                    assert_ne!(disk[p], "h2", "{name}");
                } else {
                    assert_eq!(stat.map(|(s, indexed_at)| (s.size, s.modified_at, indexed_at)), Some((12, 34, 56)), "{name}");
                }
                disk[p] == hash
            },
        )
        .unwrap();
        assert_eq!(actual, expected, "{name}");
    }
}
