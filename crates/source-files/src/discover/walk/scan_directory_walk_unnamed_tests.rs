// codechi:test zut
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

use super::failing_file_source::FailingFileSource;
use super::unnamed_fixture::{counts, unnamed_fixture, unnamed_tree};
use crate::discover::{scan_directory_walk, ScanConfig, ScanSkipStats};
use crate::test_support::NoRepository;
use ::shared::EntryKind;

#[test]
fn zut_scan_directory_walk_counts_unnamed_entries_without_listing_them() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    for (suffix, kind, target, expected) in [
        ("x.rs", EntryKind::File, None, Some((1, 0, 0, 0, 0))),
        ("x.bin", EntryKind::File, None, Some((0, 0, 1, 0, 0))),
        ("x.ps1", EntryKind::File, None, Some((0, 1, 0, 0, 0))),
        ("plain", EntryKind::File, None, Some((0, 0, 0, 0, 0))),
        ("fifo", EntryKind::Other, None, Some((0, 0, 0, 0, 0))),
        ("fifolink", EntryKind::Symlink, Some("fifo"), Some((0, 0, 0, 0, 0))),
        ("folder", EntryKind::Directory, None, Some((1, 0, 0, 0, 0))),
        ("folder", EntryKind::Directory, None, None),
        ("dirlink", EntryKind::Symlink, Some("dir"), Some((1, 0, 0, 0, 0))),
        ("source.bin", EntryKind::Symlink, Some("main.rs"), Some((1, 0, 0, 0, 0))),
        ("data.rs", EntryKind::Symlink, Some("target.txt"), Some((0, 0, 1, 0, 0))),
        ("broken.rs", EntryKind::Symlink, Some("missing"), Some((0, 0, 0, 0, 0))),
        ("loop", EntryKind::Symlink, Some("cycle"), Some((0, 0, 0, 0, 0))),
    ] {
        let files = unnamed_fixture(root, suffix, kind, target);
        let mut stats = expected.map(|_| ScanSkipStats::default());
        let listing = scan_directory_walk(&NoRepository, &files, root, &ScanConfig::default(), None, stats.as_mut());
        assert_eq!(listing, ["gen/keep.rs"], "{suffix} {expected:?}");
        if suffix == "x.ps1" {
            assert_eq!(stats.as_ref().unwrap().unsupported_by_extension.get(".ps1"), Some(&1));
        }
        assert_eq!(stats.map(counts), expected, "{suffix}");
    }
}

#[test]
fn zut_scan_directory_walk_unnamed_python_scripts() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let script = b"#!/usr/bin/env python3\nprint('hi')\n".to_vec();
    let mut oversized = script.clone();
    oversized.resize(1_048_577, b'x');
    let rows = [
        ("script", script.clone(), false, false, (1, 0, 0, 0, 0)),
        ("plain", b"plain text\n".to_vec(), false, false, (0, 0, 0, 0, 0)),
        ("oversized", oversized, false, false, (0, 0, 0, 0, 0)),
        ("failed unnamed read", script.clone(), false, true, (0, 0, 0, 0, 0)),
        ("included script", script, true, false, (1, 0, 0, 0, 0)),
        ("included plain", b"plain text\n".to_vec(), true, false, (0, 0, 0, 1, 1)),
    ];
    let mut outcomes = Vec::new();
    for (name, body, ignored, fails, expected) in rows {
        let mut named = vec![("target".into(), body), ("root/gen/keep.rs".into(), vec![])];
        if ignored {
            named.push(("root/.gitignore".into(), b"gen/\n".to_vec()));
        }
        let fixture = FileSourceFixture {
            files: named,
            links: vec![],
            dirs: vec![],
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![(OsString::from_vec(b"root/gen/\xffrun".to_vec()), "../../target".into())],
        };
        let files = FailingFileSource {
            inner: MemoryFileSource::from_fixture(root.parent().unwrap(), &fixture, None, true),
            unlistable: vec![],
            unnamed_fails: fails,
        };
        let config = ScanConfig {
            include: if ignored { vec!["gen/**".into()] } else { vec![] },
            ..Default::default()
        };
        let mut stats = ScanSkipStats::default();
        let listing = scan_directory_walk(&NoRepository, &files, root, &config, None, Some(&mut stats));
        assert_eq!(listing, ["gen/keep.rs"], "{name}");
        outcomes.push((name, counts(stats), expected));
    }
    let failures: Vec<_> = outcomes.into_iter().filter(|(_, actual, expected)| actual != expected).collect();
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn zut_unnamed_template_json_depends_on_theme_marker() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    for (named, expected, json) in [
        (vec![("layout/theme.liquid".into(), vec![])], (1, 0, 0, 0, 0), None),
        (vec![], (0, 0, 1, 0, 0), Some(1)),
    ] {
        let files = unnamed_tree(root, &[b"templates/\xff.json"], EntryKind::File, named);
        let mut stats = ScanSkipStats::default();
        let listed = scan_directory_walk(&NoRepository, &files, root, &ScanConfig::default(), None, Some(&mut stats));
        assert!(listed.iter().all(|path| path == "layout/theme.liquid"));
        assert_eq!(stats.unsupported_by_extension.get(".json").copied(), json);
        assert_eq!(counts(stats), expected);
    }
}

#[test]
fn zut_unnamed_folder_matches_parent_ignore() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let files = unnamed_tree(root, &[b"\xff"], EntryKind::Directory, vec![(".gitignore".into(), b"*/\n".to_vec())]);
    let mut stats = ScanSkipStats::default();
    let listed = scan_directory_walk(&NoRepository, &files, root, &ScanConfig::default(), None, Some(&mut stats));
    assert!(listed.is_empty());
    assert_eq!(counts(stats), (0, 0, 0, 1, 1));
}

#[test]
fn zut_walk_and_include_claim_each_unnamed_entry_once() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let config = ScanConfig { include: vec!["gen/**".into()], ..Default::default() };
    for (names, kind, expected) in [
        (vec![b"gen/\xff".as_slice()], EntryKind::Directory, (1, 0, 0, 0, 0)),
        (vec![b"gen/\xff.rs", b"gen/\xfe.rs"], EntryKind::File, (2, 0, 0, 0, 0)),
    ] {
        let files = unnamed_tree(root, &names, kind, vec![]);
        let mut stats = ScanSkipStats::default();
        let listed = scan_directory_walk(&NoRepository, &files, root, &config, None, Some(&mut stats));
        assert!(listed.is_empty(), "{kind:?}");
        assert_eq!(counts(stats), expected, "{kind:?}");
    }
}

#[test]
fn zut_unnamed_files_follow_named_claims_across_walks() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    for (ignore, include, path, held, expected) in [
        ("*.rs", "gen/**", b"gen/\xff.rs".as_slice(), vec![], (1, 0, 0, 0, 0)),
        ("gen/", "gen/sub/**", b"gen/sub/\xff.bin", vec!["gen/sub/keep.rs"], (0, 0, 0, 1, 1)),
        ("gen/", "gen/**", b"gen/\xff.rs", vec![], (1, 0, 0, 0, 0)),
        ("", "", b"gen/x.\xff", vec![], (0, 0, 1, 0, 0)),
    ] {
        let mut named = vec![(".gitignore".into(), ignore.as_bytes().to_vec())];
        named.extend(held.iter().map(|name| (name.to_string(), vec![])));
        let files = unnamed_tree(root, &[path], EntryKind::File, named);
        let mut config = ScanConfig::default();
        if !include.is_empty() {
            config.include.push(include.into());
        }
        let mut stats = ScanSkipStats::default();
        let listed = scan_directory_walk(&NoRepository, &files, root, &config, None, Some(&mut stats));
        assert_eq!(listed, held, "{ignore} {include} {path:?}");
        assert_eq!(counts(stats), expected, "{ignore} {include} {path:?}");
    }
}

#[test]
fn zut_directly_ignored_folder_reached_by_include_counts_not_indexed() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let files = unnamed_tree(
        root,
        &[b"gen/\xff"],
        EntryKind::Directory,
        vec![(".gitignore".into(), b"gen/*/\n".to_vec())],
    );
    let config = ScanConfig { include: vec!["gen/**".into()], ..Default::default() };
    let mut stats = ScanSkipStats::default();
    let listed = scan_directory_walk(&NoRepository, &files, root, &config, None, Some(&mut stats));
    assert!(listed.is_empty());
    assert_eq!(counts(stats), (1, 0, 0, 0, 0));
}

#[test]
fn zut_unreadable_extension_counts_data_without_a_shown_key() {
    let root = Path::new("/nonexistent-tessera-unnamed/root");
    let files = unnamed_tree(root, &[b"x.\xff"], EntryKind::File, vec![]);
    let mut stats = ScanSkipStats::default();
    let listed = scan_directory_walk(&NoRepository, &files, root, &ScanConfig::default(), None, Some(&mut stats));
    assert!(listed.is_empty());
    assert!(stats.unsupported_by_extension.is_empty());
    assert_eq!(counts(stats), (0, 0, 1, 0, 0));
}
