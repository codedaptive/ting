// codechi:test zut
use std::collections::HashSet;
use std::path::Path;

use super::failing_file_source::FailingFileSource;
use super::pruned_scope::PrunedScope;
use crate::discover::{collect_included_files_with, count_unheld_ignored, ScanConfig, ScanSkipStats};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

const ROOT: &str = "/nonexistent-tessera-unreadable/root";

fn unreadable_tree(names: &[&str], unlistable: &str) -> FailingFileSource {
    let root = Path::new(ROOT);
    let fixture = FileSourceFixture {
        files: names.iter().map(|name| (name.to_string(), vec![])).collect(),
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    FailingFileSource {
        inner: MemoryFileSource::from_fixture(root, &fixture, None, true),
        unlistable: vec![root.join(unlistable)],
        unnamed_fails: false,
    }
}

fn held_set(held: &[&str]) -> HashSet<String> {
    held.iter().map(|path| path.to_string()).collect()
}

#[test]
fn zut_include_walk_and_ignored_count_an_unreadable_folder_once() {
    let root = Path::new(ROOT);
    let pruned = PrunedScope { named: ["gen/".to_owned()].into(), ..Default::default() };
    for (name, include, names, held, expected) in [
        (
            "include reaches the unreadable folder",
            "gen/sub/**",
            ["gen/sub/x.rs", "gen/a.json"].as_slice(),
            [].as_slice(),
            (1, 1, 1),
        ),
        ("no double count", "gen/**", &["gen/sub/x.rs"], &[], (1, 0, 0)),
        (
            "no double count beside a held file",
            "gen/sub/**",
            &["gen/sub/x.rs", "gen/a.json"],
            &["gen/sub/x.rs", "gen/a.json"],
            (1, 0, 0),
        ),
        ("shallow include does not reach below", "gen/*.rs", &["gen/sub/x.rs"], &[], (0, 1, 1)),
    ] {
        let files = unreadable_tree(names, "gen/sub");
        let config = ScanConfig { include: vec![include.into()], ..Default::default() };
        let mut stats = ScanSkipStats::default();
        let mut unnamed_held = HashSet::new();
        let mut held = held_set(held);
        let listed = collect_included_files_with(
            &files,
            root,
            &config,
            &pruned,
            &mut unnamed_held,
            &mut held,
            Some(&mut stats),
        );
        assert!(listed.is_empty(), "{name}");
        count_unheld_ignored(&files, root, &pruned.named, &held, &config, &mut unnamed_held, &mut stats);
        assert_eq!((stats.not_indexed_unnamed, stats.ignored_paths, stats.ignored_data), expected, "{name}");
    }
}

#[test]
fn zut_count_unheld_ignored_counts_an_unreadable_folder_by_include_reach() {
    for (name, unlistable, held, include, expected) in [
        (
            "unreadable folder an include reaches",
            "gen/sub",
            ["gen/sub/x.rs"].as_slice(),
            vec!["gen/sub/**".to_owned()],
            (1, 0, 0),
        ),
        (
            "unreadable folder no include reaches",
            "gen/sub",
            &["gen/sub/x.rs"],
            vec!["docs/*.md".to_owned()],
            (0, 1, 1),
        ),
    ] {
        let mut stats = ScanSkipStats::default();
        count_unheld_ignored(
            &unreadable_tree(&["gen/sub/x.rs"], unlistable),
            Path::new(ROOT),
            &["gen/".to_owned()].into(),
            &held_set(held),
            &ScanConfig { include, ..Default::default() },
            &mut HashSet::new(),
            &mut stats,
        );
        assert_eq!((stats.not_indexed_unnamed, stats.ignored_paths, stats.ignored_data), expected, "{name}");
    }
}
