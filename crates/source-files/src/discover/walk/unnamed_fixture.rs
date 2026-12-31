use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::EntryKind;
use crate::discover::ScanSkipStats;

pub(super) fn counts(s: ScanSkipStats) -> (usize, usize, usize, usize, usize) {
    (s.not_indexed_unnamed, s.passed_over_code, s.passed_over_data, s.ignored_paths, s.ignored_data)
}

pub(super) fn unnamed_tree(
    root: &Path,
    names: &[&[u8]],
    kind: EntryKind,
    files: Vec<(String, Vec<u8>)>,
) -> MemoryFileSource {
    let fixture = FileSourceFixture {
        files,
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: names.iter().map(|name| (OsString::from_vec(name.to_vec()), kind)).collect(),
        unnamed_links: vec![],
    };
    MemoryFileSource::from_fixture(root, &fixture, None, true)
}

pub(super) fn unnamed_fixture(root: &Path, suffix: &str, kind: EntryKind, target: Option<&str>) -> MemoryFileSource {
    let name = OsString::from_vec([b"root/gen/\xff".as_slice(), suffix.as_bytes()].concat());
    let mut fixture = FileSourceFixture {
        files: vec![
            ("root/gen/keep.rs".into(), vec![]),
            ("main.rs".into(), vec![]),
            ("target.txt".into(), vec![]),
            ("dir/inside.rs".into(), vec![]),
        ],
        links: vec![("cycle".into(), "cycle".into())],
        dirs: vec![],
        others: vec!["fifo".into()],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    if kind == EntryKind::Directory {
        fixture.unnamed.push((Path::new(&name).join("inside.rs").into_os_string(), EntryKind::File));
    }
    match target {
        Some(target) => fixture.unnamed_links.push((name, format!("../../{target}"))),
        None => fixture.unnamed.push((name, kind)),
    }
    MemoryFileSource::from_fixture(root.parent().unwrap(), &fixture, None, true)
}
