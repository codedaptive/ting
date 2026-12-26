// codechi:test zut
use std::collections::HashSet;
use super::pruned_scope::PrunedScope;
use std::path::Path;

use super::unnamed_fixture::{counts, unnamed_fixture};
use crate::discover::{collect_included_files_with, ScanConfig, ScanSkipStats};
use ::shared::EntryKind;

#[test]
fn collect_included_files_counts_unnamed_entries() {
    let scope = PrunedScope::default();
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let config = ScanConfig { include: vec!["gen/".into()], ..Default::default() };
    for (suffix, kind, target, expected) in [
        ("x.rs", EntryKind::File, None, (1, 0, 0, 0, 0)),
        ("x.bin", EntryKind::File, None, (0, 0, 0, 0, 0)),
        ("folder", EntryKind::Directory, None, (1, 0, 0, 0, 0)),
        ("dirlink", EntryKind::Symlink, Some("dir"), (1, 0, 0, 0, 0)),
        ("source.bin", EntryKind::Symlink, Some("main.rs"), (1, 0, 0, 0, 0)),
        ("data.rs", EntryKind::Symlink, Some("target.txt"), (0, 0, 0, 0, 0)),
        ("broken.rs", EntryKind::Symlink, Some("missing"), (0, 0, 0, 0, 0)),
        ("loop", EntryKind::Symlink, Some("cycle"), (0, 0, 0, 0, 0)),
    ] {
        let files = unnamed_fixture(root, suffix, kind, target);
        let mut stats = ScanSkipStats::default();
        let listed = collect_included_files_with(
            &files,
            root,
            &config,
            &scope,
            &mut HashSet::new(),
            &mut HashSet::new(),
            Some(&mut stats),
        );
        assert_eq!(listed, ["gen/keep.rs"], "{suffix}");
        assert_eq!(counts(stats), expected, "{suffix}");
    }
}

#[test]
fn zut_git_scope_shallow_include_leaves_unnamed_folder_ignored() {
    use super::unnamed_fixture::unnamed_tree;
    use crate::discover::{count_unheld_ignored, defaults_only_ignore, DefaultIgnore, ScopeIgnore};
    use ::shared::GitignoreRules;

    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let files = unnamed_tree(root, &[b"gen/\xff"], EntryKind::Directory, vec![]);
    let config = ScanConfig { include: vec!["gen/*.rs".into()], ..Default::default() };
    let scope = ScopeIgnore {
        root_matcher: DefaultIgnore {
            rules: GitignoreRules::from_lines(&["gen/"]),
            project_rules: Some(GitignoreRules::from_lines(&["gen/"])),
        },
        embedded: vec![],
        defaults: defaults_only_ignore(),
        exclude: None,
        include: Some(GitignoreRules::from_lines(&config.include)),
        include_roots: vec!["gen/".into()],
        git_ignored_dirs: HashSet::new(),
    };
    let mut stats = ScanSkipStats::default();
    let mut unnamed_held = HashSet::new();
    let mut held = HashSet::new();
    let listed = collect_included_files_with(
        &files,
        root,
        &config,
        &scope,
        &mut unnamed_held,
        &mut held,
        Some(&mut stats),
    );
    assert!(listed.is_empty());
    assert!(unnamed_held.is_empty());
    count_unheld_ignored(
        &files,
        root,
        &["gen/".to_owned()].into(),
        &held,
        &config,
        &mut unnamed_held,
        &mut stats,
    );
    assert_eq!(counts(stats), (0, 0, 0, 1, 1));
}
