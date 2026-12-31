// codechi:test zut
use super::include_walk_fixture::with_walk_lending_stats;
use super::pruned_scope::PrunedScope;
use crate::discover::{ScanConfig, ScanSkipStats};

#[test]
fn count_unreadable_holds_and_counts_reachable_ignored_folders_once() {
    for (name, include, named, dir, calls, expected_count, expected_held) in [
        ("reachable", "gen/sub/**", Some("gen/"), "gen/sub", 1, 1, true),
        ("already held", "gen/sub/**", Some("gen/"), "gen/sub", 2, 1, true),
        ("shallow include", "gen/*.ts", Some("gen/"), "gen/sub", 1, 0, false),
        ("not ignored", "gen/sub/**", None, "gen/sub", 1, 0, false),
    ] {
        let config = ScanConfig { include: vec![include.into()], ..Default::default() };
        let scope = PrunedScope { named: named.into_iter().map(String::from).collect(), ..Default::default() };
        let mut stats = ScanSkipStats::default();
        with_walk_lending_stats(config, scope, Some(&mut stats), |walk| {
            let path = walk.root.join(dir);
            for _ in 0..calls {
                walk.count_unreadable(&path);
            }
            assert_eq!(walk.held.contains("gen/sub/"), expected_held, "{name}");
        });
        assert_eq!(stats.not_indexed_unnamed, expected_count, "{name}");
    }
}
