// codechi:test zut
use std::path::Path;

use super::layer_reader::LayerReader;
use super::{HeldVerdict, SparseNotRead};
use ::shared::git::canonical_path;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{FileRequest, FileSource};

pub(super) fn memory(top: &Path, files: &[(&str, &str)]) -> MemoryFileSource {
    let fixture = FileSourceFixture {
        files: files.iter().map(|(path, text)| (path.to_string(), text.as_bytes().to_vec())).collect(),
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    MemoryFileSource::from_fixture(top.parent().unwrap(), &fixture, None, false)
}

fn with_reader(test: impl FnOnce(LayerReader<'_>)) {
    let top = canonical_path(Path::new("/own-layer-zut/top"));
    let disk = memory(
        &top,
        &[
            ("top/in/a.rs", "disk a"),
            ("top/out/b.rs", "disk b"),
            ("top/unknown/c.rs", "disk c"),
            ("top/mixed/in/a.rs", "disk mixed"),
            ("top/mixed/out_stale.rs", "disk stale"),
            ("top/out_stale.rs", "disk stale"),
            ("beside/d.rs", "disk d"),
        ],
    );
    let commit = memory(
        &top,
        &[
            ("top/in/a.rs", "commit a"),
            ("top/out/b.rs", "commit b"),
            ("top/unknown/c.rs", "commit c"),
            ("top/mixed/out_added/committed.rs", "commit mixed"),
            ("top/deleted.rs", "commit deleted"),
            ("top/out_added/new.rs", "commit added"),
            ("beside/d.rs", "commit d"),
        ],
    );
    test(LayerReader {
        disk: &disk,
        commit: &commit,
        root: &top,
        held: &held,
        held_prefixes: &|_| None,
    });
}

#[test]
fn dir_state_uses_folder_membership_and_the_selected_layer() {
    use ::shared::DirState::{Dir, NotDir, NotRead};

    let top = canonical_path(Path::new("/own-layer-zut/top"));
    let disk = memory(&top, &[("top/in/file", "disk"), ("top/out_stale/child", "stale"), ("top/unknown/child", "disk")]);
    let commit = memory(&top, &[("top/out_added/child", "commit")]);
    let reader = LayerReader {
        disk: &disk,
        commit: &commit,
        root: &top,
        held: &|path| match path {
            "unknown/" => HeldVerdict::Unknown,
            path if path.starts_with("out") => HeldVerdict::NotHeld,
            _ => HeldVerdict::Held,
        },
        held_prefixes: &|_| None,
    };
    for (path, expected) in [
        ("in", Dir),
        ("in/file", NotDir),
        ("out_added", Dir),
        ("out_stale", NotDir),
        ("unknown", NotRead),
    ] {
        assert_eq!(reader.dir_state(&top.join(path)), expected, "{path}");
    }
}

fn held(path: &str) -> HeldVerdict {
    if path.starts_with("unknown") {
        HeldVerdict::Unknown
    } else if path.starts_with("out") || path.starts_with("mixed/out") {
        HeldVerdict::NotHeld
    } else {
        HeldVerdict::Held
    }
}

#[cfg(unix)]
#[test]
fn list_directory_and_unnamed_paths_merge_left_out_children() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use ::shared::EntryKind::{Directory, File, Symlink};
    use ::shared::FileSourceError;

    fn raw(bytes: &[u8]) -> OsString {
        OsString::from_vec(bytes.to_vec())
    }

    let base = canonical_path(Path::new("/own-layer-zut"));
    let top = base.join("top");
    let source = |files: &[&str], unnamed: &[(&[u8], ::shared::EntryKind)], links| {
        let fixture = FileSourceFixture {
            files: files.iter().map(|name| (name.to_string(), vec![])).collect(),
            links,
            dirs: vec![],
            others: vec![],
            unnamed: unnamed.iter().map(|(name, kind)| (raw(name), *kind)).collect(),
            unnamed_links: vec![],
        };
        MemoryFileSource::from_fixture(&base, &fixture, None, false)
    };
    let disk = source(
        &[
            "top/out/b.rs", "top/out/disk.held", "top/out_gone/disk.rs", "top/outfile/x.rs",
            "top/out_new/child.held", "top/out_named/child.held", "top/out_loop/child.held", "top/local/a.rs",
            "top/out_deep/deep/child.held",
        ],
        &[
            (b"top/out/\xffdisk.held", File), (b"top/out_new/\xffchild.held", File), (b"top/in\xff.rs", File),
            (b"top/out\xffstale.rs", File), (b"top/local/\xffb", File),
            (b"top/out/\xffdir.held", Directory), (b"top/out/\xffleftout", Directory),
        ],
        vec![],
    );
    let commit = source(
        &["top/out/b.rs", "top/out_nodisk/commit.rs", "top/outfile", "top/in_gone/x.rs"],
        &[(b"top/out/\xffa", File), (b"top/out/\xffz.rs", File), (b"top/out\xffnew.rs", File), (b"top/in\xffcommit.rs", File)],
        vec![("top/out_loop".into(), "out_loop".into()), ("top/out/disk.held".into(), "b.rs".into())],
    );
    let held_child = |path: &str| {
        if path.trim_end_matches('/').ends_with(".held") { HeldVerdict::Held } else { held(path) }
    };
    let prefixes = |rel: &str| {
        Some(["out/disk.held", "out_new/child.held", "out_named/child.held", "out_loop/child.held", "out_deep/deep/child.held"]
            .into_iter().filter(|p| rel.is_empty() || p.strip_prefix(rel).is_some_and(|s| s.starts_with('/')))
            .map(str::to_owned).collect())
    };
    let reader = LayerReader { disk: &disk, commit: &commit, root: &top, held: &held_child, held_prefixes: &prefixes };
    let rows = [
        (
            "out/",
            Ok((
                vec![("b.rs", File), ("disk.held", File)],
                vec!["\u{FFFD}a", "\u{FFFD}disk.held", "\u{FFFD}z.rs", "\u{FFFD}dir.held"],
                vec![raw(b"out/\xffa"), raw(b"out/\xffdisk.held"), raw(b"out/\xffz.rs"), raw(b"out/\xffdir.held")],
            )),
        ),
        (
            "out_new/",
            Ok((vec![("child.held", File)], vec!["\u{FFFD}child.held"], vec![raw(b"out_new/\xffchild.held")])),
        ),
        ("out_nodisk/", Ok((vec![("commit.rs", File)], vec![], vec![]))),
        ("out_named/", Ok((vec![("child.held", File)], vec![], vec![]))),
        ("out_deep/", Ok((vec![("deep", Directory)], vec![], vec![]))),
        ("out_deep/deep/", Ok((vec![("child.held", File)], vec![], vec![]))),
        ("in_gone/", Err(FileSourceError::NotFound)),
        ("out_missing/", Err(FileSourceError::NotFound)),
        ("out_gone/", Err(FileSourceError::NotFound)),
        ("outfile/", Err(FileSourceError::NotADirectory)),
        ("local/", Ok((vec![("a.rs", File)], vec!["\u{FFFD}b"], vec![raw(b"local/\xffb")]))),
        (
            "",
            Ok((
                vec![
                    ("local", Directory), ("out", Directory), ("out_deep", Directory), ("out_loop", Symlink),
                    ("out_named", Directory), ("out_new", Directory), ("out_nodisk", Directory), ("outfile", File),
                ],
                vec!["in\u{FFFD}.rs", "out\u{FFFD}new.rs"],
                vec![raw(b"in\xff.rs"), raw(b"out\xffnew.rs")],
            )),
        ),
    ];
    for (folder, expected) in rows {
        let path = top.join(folder);
        let listing = reader.list_directory(&path);
        let children = reader.unnamed_paths(&path);
        let (names, unnamed, paths) = match expected {
            Ok(values) => values,
            Err(error) => {
                assert_eq!(listing.unwrap_err(), error, "{path:?}");
                assert_eq!(children.unwrap_err(), error, "{path:?}");
                continue;
            }
        };
        assert!(listing.is_ok(), "{path:?}: listing should succeed");
        assert!(children.is_ok(), "{path:?}: unnamed paths should succeed");
        let listing = listing.unwrap();
        let children = children.unwrap();
        let entries: Vec<_> = listing.entries.iter().map(|e| (e.name.as_str(), e.kind)).collect();
        let listed: Vec<_> = listing.unnamed.into_iter().map(|u| u.lossy_name).collect();
        let (lossy, actual): (Vec<_>, Vec<_>) = children.into_iter().map(|(u, p)| (u.lossy_name, p)).unzip();
        assert_eq!(entries, names, "{path:?}");
        assert_eq!(listed, unnamed, "{path:?}");
        assert_eq!(lossy, unnamed, "{path:?}");
        assert_eq!(actual, paths.iter().map(|p| top.join(p)).collect::<Vec<_>>(), "{path:?}");
    }
    let cycle = top.join("out_loop");
    assert!(matches!(reader.list_directory(&cycle), Err(FileSourceError::Io(_))));
    assert!(matches!(reader.unnamed_paths(&cycle), Err(FileSourceError::Io(_))));
}

#[test]
fn read_files_takes_each_path_from_its_source_in_request_order() {
    with_reader(|reader| {
        let base = reader.root.parent().unwrap();
        let rows = [
            ("top/in/a.rs", Some("disk a")),
            ("top/out/b.rs", Some("commit b")),
            ("top/unknown/c.rs", None),
            ("beside/d.rs", Some("disk d")),
        ];
        let requests = rows.map(|(path, _)| FileRequest { path: base.join(path), size: None });
        let results = reader.read_files(&requests, 1024);
        assert_eq!(results.len(), 4);
        for ((path, expected), result) in rows.into_iter().zip(results) {
            if let Some(expected) = expected {
                let read = result.unwrap();
                assert_eq!(read.path, base.join(path));
                assert_eq!(read.bytes.as_deref(), Some(expected.as_bytes()), "{path}");
            } else {
                assert_eq!(result, Err(::shared::FileSourceError::from(SparseNotRead)), "{path}");
            }
        }
    });
}

#[test]
fn alias_root_routes_canonical_requests_to_the_commit() {
    let base = canonical_path(Path::new("/own-layer-zut"));
    let alias = base.join("alias");
    let fixture = FileSourceFixture {
        files: vec![],
        links: vec![("alias".into(), "top".into())],
        dirs: vec!["top".into()],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let disk = MemoryFileSource::from_fixture(&base, &fixture, None, false);
    let commit = memory(&alias, &[("alias/out/b.rs", "commit b")]);
    let reader = LayerReader {
        disk: &disk,
        commit: &commit,
        root: &alias,
        held: &|path| if path.starts_with("out/") { HeldVerdict::NotHeld } else { HeldVerdict::Held },
        held_prefixes: &|_| None,
    };
    let file = base.join("top/out/b.rs");
    let request = FileRequest { path: file.clone(), size: None };
    let reads = reader.read_files(&[request], 1024);
    let read = reads.first().and_then(|result| result.as_ref().ok());
    let rows = [
        ("canonical file", reader.canonicalize(&alias.join("out/b.rs")).ok() == Some(file.clone())),
        ("canonical root", reader.canonicalize(&alias).ok() == Some(base.join("top"))),
        ("missing file", reader.canonicalize(&alias.join("out/missing.rs")).is_err()),
        ("request path", read.is_some_and(|r| r.path == file)),
        ("commit bytes", read.is_some_and(|r| r.bytes.as_deref() == Some(b"commit b"))),
        ("commit size", reader.metadata(&file).is_ok_and(|meta| meta.size == 8)),
        (
            "trailing separator",
            matches!(
                reader.symlink_metadata(&base.join("top/out/b.rs/")),
                Err(::shared::FileSourceError::NotADirectory)
            ),
        ),
    ];
    for (label, matches) in rows {
        assert!(matches, "{label}");
    }
}

#[test]
fn held_parent_lists_when_left_out_child_probe_errors() {
    use std::sync::Mutex;
    use super::layer_reader_held_descendant_tests::RecordingSource;
    let root = canonical_path(Path::new("/probe-error/top"));
    let inner = memory(&root, &[("top/in/out/keep", "x"), ("top/in/visible", "x")]);
    let commit = memory(&root, &[]);
    let disk = RecordingSource { inner: &inner, calls: Mutex::new(vec![]), fail: Some(root.join("in/out/keep")), fail_list: false };
    let reader = LayerReader { disk: &disk, commit: &commit, root: &root,
        held: &|p| if p.starts_with("in/out") { HeldVerdict::NotHeld } else { HeldVerdict::Held },
        held_prefixes: &|_| Some(vec!["in/out/keep".into()]) };
    let listing = reader.list_directory(&root.join("in")).unwrap();
    assert_eq!(listing.entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), vec!["visible"]);
}

#[test]
fn unnamed_paths_returns_commit_not_found_when_fallback_listing_fails() {
    use std::sync::Mutex;
    use super::layer_reader_held_descendant_tests::RecordingSource;
    use ::shared::FileSourceError;

    let root = canonical_path(Path::new("/unnamed-list-error/top"));
    let inner = memory(&root, &[("top/out/child", "x")]);
    let commit = memory(&root, &[]);
    let disk = RecordingSource { inner: &inner, calls: Mutex::new(vec![]), fail: None, fail_list: true };
    let reader = LayerReader { disk: &disk, commit: &commit, root: &root,
        held: &|_| HeldVerdict::NotHeld, held_prefixes: &|_| None };
    let path = root.join("out");
    assert_eq!(reader.unnamed_paths(&path), Err(FileSourceError::NotFound));
    assert_eq!(*disk.calls.lock().unwrap(), vec![("unnamed", path.clone()), ("list", path)]);
}

#[test]
fn unnamed_paths_rejects_unknown_named_child_in_missing_commit_folder() {
    use std::sync::Mutex;
    use super::layer_reader_held_descendant_tests::RecordingSource;

    let root = canonical_path(Path::new("/unnamed-unknown-child/top"));
    let inner = memory(&root, &[("top/out/unknown.rs", "x")]);
    let commit = memory(&root, &[]);
    let disk = RecordingSource { inner: &inner, calls: Mutex::new(vec![]), fail: None, fail_list: false };
    let reader = LayerReader { disk: &disk, commit: &commit, root: &root,
        held: &|p| if p == "out/unknown.rs" { HeldVerdict::Unknown } else { HeldVerdict::NotHeld },
        held_prefixes: &|_| None };
    let path = root.join("out");
    assert_eq!(reader.unnamed_paths(&path), Err(SparseNotRead.into()));
    assert_eq!(*disk.calls.lock().unwrap(), vec![("unnamed", path.clone()), ("list", path)]);
}

#[test]
fn list_directory_joins_held_disk_names_and_left_out_commit_names() {
    with_reader(|reader| {
        let rows = [
            ("mixed", Some(vec!["in", "out_added"])),
            ("", None),
        ];
        for (folder, expected) in rows {
            let listing = reader.list_directory(&reader.root.join(folder));
            match expected {
                Some(names) => {
                    let listing = listing.unwrap();
                    assert_eq!(listing.entries.iter().map(|entry| entry.name.as_str()).collect::<Vec<_>>(), names, "{folder}");
                }
                None => assert!(matches!(listing, Err(error) if error == ::shared::FileSourceError::from(SparseNotRead)), "{folder}"),
            }
        }
    });
}

#[test]
fn canonicalize_rejects_unknown_membership() {
    with_reader(|reader| {
        for path in ["unknown/c.rs"] {
            assert_eq!(
                reader.canonicalize(&reader.root.join(path)),
                Err(::shared::FileSourceError::from(SparseNotRead)),
                "{path}"
            );
        }
    });
}
