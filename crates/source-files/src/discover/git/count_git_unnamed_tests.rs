use std::collections::HashSet;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::{count_git_unnamed, git_unnamed_entry};
use crate::discover::{build_scope_ignore_with, ScanConfig, ScanSkipStats};
use crate::test_support::NoRepository;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::EntryKind::{Directory, File};

#[test]
fn zut_count_git_unnamed_uses_raw_listing_keys_and_prunes_ignored_names() {
    let root = Path::new("/repo");
    let fixture = FileSourceFixture {
        unnamed: vec![
            (OsStr::from_bytes(b"gen/\xfe.rs").into(), File),
            (OsStr::from_bytes(b"gen/\xff.rs").into(), File),
            (OsStr::from_bytes(b"\xff.bin").into(), File),
            (OsStr::from_bytes(b"\xffdir").into(), Directory),
        ],
        ..FileSourceFixture::contract()
    };
    let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
    let source = b"gen/\xff.rs".as_slice();
    let pair = vec![source, b"gen/\xfe.rs"];
    for (case, names, folder, exclude, held, expected, dropped) in [
        ("source", vec![source], false, "", None, (1, 0, 0, 0), vec![]),
        ("data", vec![b"\xff.bin".as_slice()], false, "", None, (0, 1, 0, 0), vec![]),
        ("same lossy name", pair.clone(), false, "", None, (2, 0, 0, 0), vec![]),
        ("directory", vec![b"\xffdir".as_slice()], true, "", None, (1, 0, 0, 0), vec![]),
        ("ignored", vec![source], false, "gen/�.rs", None, (0, 0, 1, 1), vec![]),
        ("included", vec![source], false, "", Some(1), (0, 0, 0, 0), vec![]),
        ("held pruned key", vec![source], false, "*.rs", Some(1), (0, 0, 0, 0), vec![]),
        ("ignored ancestor", pair, false, "gen/", None, (0, 0, 0, 0), vec!["gen/"]),
        ("git only", vec![b"gen/\xfa.rs".as_slice(), b"gen/\xfb.rs"], false, "", Some(0), (2, 0, 0, 0), vec![]),
    ] {
        let mut config = ScanConfig::default();
        if !exclude.is_empty() {
            config.exclude.push(exclude.into());
        }
        let scope = build_scope_ignore_with(&NoRepository, &files, root, &config, Some(&[]));
        let unnamed: Vec<_> = names
            .iter()
            .map(|name| git_unnamed_entry(root, "", Path::new(OsStr::from_bytes(name)), folder).unwrap())
            .collect();
        let mut keys: HashSet<_> = held.into_iter().map(|i| ("gen/".to_string(), i)).collect();
        let mut stats = ScanSkipStats::default();
        let parents = count_git_unnamed(&files, root, &config, &scope, &unnamed, &mut keys, &mut stats);
        assert_eq!(parents.into_iter().collect::<Vec<_>>(), dropped, "{case}");
        assert_eq!(
            (stats.not_indexed_unnamed, stats.passed_over_data, stats.ignored_paths, stats.ignored_data),
            expected,
            "{case}"
        );
    }
}
