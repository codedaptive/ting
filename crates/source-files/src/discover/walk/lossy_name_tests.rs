// codechi:test zut
use std::collections::HashSet;
use std::path::Path;

use super::unnamed_fixture::{counts, unnamed_fixture, unnamed_tree};
use crate::discover::{count_unheld_ignored, scan_directory_walk, ScanConfig, ScanSkipStats};
use crate::test_support::NoRepository;
use ::shared::EntryKind::{Directory, File, Symlink};

#[test]
fn zut_walk_matches_lossy_names_without_listing_them() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    for (name, kind, ignore, expected) in [
        (b"cmake-build-\xff".as_slice(), Directory, "", (0, 0, 0, 1, 1)),
        (b"bazel-\xff", Directory, "", (0, 0, 0, 1, 1)),
        (b"custom-\xff", Directory, "custom-*/", (0, 0, 0, 1, 1)),
        (b"custom-\xff", Directory, "other-*/", (1, 0, 0, 0, 0)),
        (b"\xff\xfe.rs", File, "\u{FFFD}\u{FFFD}.rs", (0, 0, 0, 1, 1)),
        (b"\xff.rs", File, "\u{FFFD}\u{FFFD}.rs", (1, 0, 0, 0, 0)),
    ] {
        let files = unnamed_tree(root, &[name], kind, vec![(".gitignore".into(), ignore.as_bytes().to_vec())]);
        let mut stats = ScanSkipStats::default();
        let listed = scan_directory_walk(&NoRepository, &files, root, &ScanConfig::default(), None, Some(&mut stats));
        assert!(listed.is_empty());
        assert_eq!(counts(stats), expected, "{name:?} {ignore}");
    }
}

#[test]
fn zut_pruned_lossy_twins_keep_separate_claims() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let files = unnamed_tree(root, &[b"\xff.rs", b"\xfe.rs"], File, vec![(".gitignore".into(), b"*.rs".to_vec())]);
    for (include, expected) in [(vec![], (0, 0, 0, 2, 2)), (vec!["\u{FFFD}.rs".into()], (2, 0, 0, 0, 0))] {
        let config = ScanConfig { include, ..Default::default() };
        let mut stats = ScanSkipStats::default();
        let listed = scan_directory_walk(&NoRepository, &files, root, &config, None, Some(&mut stats));
        assert!(listed.is_empty());
        assert_eq!(counts(stats), expected);
    }
}

#[test]
fn zut_named_and_unnamed_claims_do_not_hide_each_other() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let name = "gen/\u{FFFD}.rs".to_owned();
    let files = unnamed_tree(root, &[b"gen/\xff.rs"], File, vec![(name.clone(), vec![])]);
    for (held, mut unnamed) in [
        (HashSet::from([name]), HashSet::new()),
        (HashSet::new(), HashSet::from([("gen/".to_owned(), 0)])),
    ] {
        let mut stats = ScanSkipStats::default();
        count_unheld_ignored(&files, root, &["gen/".into()].into(), &held, &ScanConfig::default(), &mut unnamed, &mut stats);
        assert_eq!(counts(stats), (0, 0, 0, 1, 1));
    }
}

#[test]
fn zut_link_matches_own_name_but_classifies_target_extension() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let files = unnamed_fixture(root, "datalink.bin", Symlink, Some("main.rs"));
    for (exclude, expected) in [("*datalink.bin", (0, 0, 0, 1, 1)), ("*datalink.rs", (1, 0, 0, 0, 0))] {
        let config = ScanConfig { exclude: vec![exclude.into()], include: vec!["gen/*.bin".into()], ..Default::default() };
        let mut stats = ScanSkipStats::default();
        let listed = scan_directory_walk(&NoRepository, &files, root, &config, None, Some(&mut stats));
        assert_eq!(listed, ["gen/keep.rs"]);
        assert_eq!(counts(stats), expected, "{exclude}");
    }
}

#[test]
fn zut_include_matches_link_name_and_reaches_below_lossy_folder() {
    use super::pruned_scope::PrunedScope;
    use crate::discover::collect_included_files_with;

    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let scope = PrunedScope { named: ["gen/".into()].into(), ..Default::default() };
    for (suffix, kind, target, include, expected) in [
        ("datalink.bin", Symlink, Some("main.rs"), "gen/*datalink.bin", (1, 0, 0, 0, 0)),
        ("datalink.bin", Symlink, Some("main.rs"), "gen/*datalink.rs", (0, 0, 0, 0, 0)),
        ("folder", Directory, None, "gen/*folder/*.rs", (1, 0, 0, 0, 0)),
        ("folder", Directory, None, "gen/*other/*.rs", (0, 0, 0, 0, 0)),
    ] {
        let files = unnamed_fixture(root, suffix, kind, target);
        let config = ScanConfig { include: vec![include.into()], ..Default::default() };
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
        assert!(listed.is_empty());
        assert_eq!(counts(stats), expected, "{include}");
    }
}
