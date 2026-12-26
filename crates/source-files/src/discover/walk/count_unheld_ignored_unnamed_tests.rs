// codechi:test zut
use std::collections::HashSet;
use std::path::Path;

use super::pruned_scope::PrunedScope;
use super::unnamed_fixture::{counts, unnamed_fixture, unnamed_tree};
use crate::discover::{collect_included_files_with, count_unheld_ignored, ScanConfig, ScanSkipStats};
use crate::test_support::NoRepository;
use ::shared::EntryKind;

#[test]
fn count_unheld_ignored_counts_unnamed_entries() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let pruned = PrunedScope { named: ["gen/".to_owned()].into(), ..Default::default() };
    let config = ScanConfig { include: vec!["gen/".into()], ..Default::default() };
    for (suffix, kind, target, expected) in [
        ("x.rs", EntryKind::File, None, (0, 0, 0, 1, 1)),
        ("x.bin", EntryKind::File, None, (0, 0, 0, 1, 1)),
        ("folder", EntryKind::Directory, None, (0, 0, 0, 1, 1)),
        ("dirlink", EntryKind::Symlink, Some("dir"), (0, 0, 0, 1, 1)),
        ("source.bin", EntryKind::Symlink, Some("main.rs"), (0, 0, 0, 1, 1)),
        ("data.rs", EntryKind::Symlink, Some("target.txt"), (0, 0, 0, 1, 1)),
        ("broken.rs", EntryKind::Symlink, Some("missing"), (0, 0, 0, 0, 0)),
        ("loop", EntryKind::Symlink, Some("cycle"), (0, 0, 0, 0, 0)),
    ] {
        let files = unnamed_fixture(root, suffix, kind, target);
        let mut stats = ScanSkipStats::default();
        count_unheld_ignored(
            &files,
            root,
            &pruned.named,
            &["gen/keep.rs".to_owned()].into(),
            &config,
            &mut HashSet::new(),
            &mut stats,
        );
        assert_eq!(counts(stats), expected, "{suffix}");
    }
}

#[test]
fn included_and_pruned_folder_counts_unnamed_source_once() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let pruned = PrunedScope { named: ["gen/".to_owned()].into(), ..Default::default() };
    let config = ScanConfig { include: vec!["gen/".into()], ..Default::default() };
    let files = unnamed_fixture(root, "x.rs", EntryKind::File, None);
    let mut stats = ScanSkipStats::default();
    let mut unnamed_held = HashSet::new();
    let mut held = HashSet::new();
    let included = collect_included_files_with(
        &files,
        root,
        &config,
        &pruned,
        &mut unnamed_held,
        &mut held,
        Some(&mut stats),
    );
    assert_eq!(included, ["gen/keep.rs"]);
    held.extend(included);
    count_unheld_ignored(
        &files,
        root,
        &pruned.named,
        &held,
        &config,
        &mut unnamed_held,
        &mut stats,
    );
    assert_eq!(counts(stats), (1, 0, 0, 0, 0));
}

#[test]
fn zut_unnamed_folder_in_ignored_parent_counts_by_include_reach() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    for (include, folder, expected) in [
        ("gen/**", b"gen/\xff".as_slice(), (1, 0, 0, 0, 0)),
        ("gen/*.rs", b"gen/\xff", (0, 0, 0, 1, 1)),
        ("**/*.rs", b"gen/\xff", (1, 0, 0, 0, 0)),
        ("gen/sub", b"gen/sub/\xff", (1, 0, 0, 0, 0)),
    ] {
        let pruned = PrunedScope { named: ["gen/".to_owned()].into(), ..Default::default() };
        let config = ScanConfig { include: vec![include.into()], ..Default::default() };
        let files = unnamed_tree(
            root,
            &[folder],
            EntryKind::Directory,
            vec![(".gitignore".into(), b"gen/\n".to_vec())],
        );
        let mut stats = ScanSkipStats::default();
        let mut unnamed_held = HashSet::new();
        let mut held = HashSet::new();
        let listed = collect_included_files_with(
            &files,
            root,
            &config,
            &pruned,
            &mut unnamed_held,
            &mut held,
            Some(&mut stats),
        );
        assert!(listed.is_empty(), "{include}");
        count_unheld_ignored(&files, root, &pruned.named, &held, &config, &mut unnamed_held, &mut stats);
        assert_eq!(counts(stats), expected, "{include}");
    }
}

#[test]
fn zut_ignored_parent_counts_unnamed_source_beside_included_subfolder() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let pruned = PrunedScope { named: ["gen/".to_owned()].into(), ..Default::default() };
    let config = ScanConfig { include: vec!["gen/sub/**".into()], ..Default::default() };
    for (name, kind, expected) in [
        (b"gen/\xff.rs".as_slice(), EntryKind::File, (0, 0, 0, 1, 1)),
        (b"gen/sub/\xff", EntryKind::File, (0, 0, 0, 1, 1)),
        (b"gen/sub/\xff", EntryKind::Directory, (1, 0, 0, 0, 0)),
    ] {
        let files = unnamed_tree(
            root,
            &[name],
            kind,
            vec![(".gitignore".into(), b"gen/\n".to_vec()), ("gen/sub/keep.rs".into(), vec![])],
        );
        let mut stats = ScanSkipStats::default();
        let mut unnamed_held = HashSet::new();
        let mut held = HashSet::new();
        let listed = collect_included_files_with(
            &files,
            root,
            &config,
            &pruned,
            &mut unnamed_held,
            &mut held,
            Some(&mut stats),
        );
        assert_eq!(listed, ["gen/sub/keep.rs"], "{name:?} {kind:?}");
        held.extend(listed);
        count_unheld_ignored(
            &files,
            root,
            &pruned.named,
            &held,
            &config,
            &mut unnamed_held,
            &mut stats,
        );
        assert_eq!(counts(stats), expected, "{name:?} {kind:?}");
    }
}

#[test]
fn zut_unignored_unnamed_folder_counts_without_include_reach() {
    use crate::discover::build_scope_ignore_with;

    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let files = unnamed_tree(root, &[b"gen/\xff"], EntryKind::Directory, vec![]);
    let config = ScanConfig { include: vec!["gen/*.rs".into()], ..Default::default() };
    let scope = build_scope_ignore_with(&NoRepository, &files, root, &config, Some(&[]));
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
    count_unheld_ignored(
        &files,
        root,
        &Default::default(),
        &held,
        &config,
        &mut unnamed_held,
        &mut stats,
    );
    assert_eq!(counts(stats), (1, 0, 0, 0, 0));
}
