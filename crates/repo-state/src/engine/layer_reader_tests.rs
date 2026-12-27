// codechi:test zut
use std::path::Path;

use super::layer_reader::LayerReader;
use super::HeldVerdict;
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
            ("top/deleted.rs", "commit deleted"),
            ("top/out_added/new.rs", "commit added"),
            ("beside/d.rs", "commit d"),
        ],
    );
    test(LayerReader {
        disk: &disk,
        commit: &commit,
        root: &top,
        held: &|path| {
            if path.starts_with("unknown") {
                HeldVerdict::Unknown
            } else if path.starts_with("out") {
                HeldVerdict::NotHeld
            } else {
                HeldVerdict::Held
            }
        },
    });
}

#[test]
fn read_files_takes_each_path_from_its_source_in_request_order() {
    with_reader(|reader| {
        let base = reader.root.parent().unwrap();
        let rows = [
            ("top/in/a.rs", "disk a"),
            ("top/out/b.rs", "commit b"),
            ("top/unknown/c.rs", "disk c"),
            ("beside/d.rs", "disk d"),
        ];
        let requests = rows.map(|(path, _)| FileRequest { path: base.join(path), size: None });
        let results = reader.read_files(&requests, 1024);
        assert_eq!(results.len(), 4);
        for ((path, expected), result) in rows.into_iter().zip(results) {
            let read = result.unwrap();
            assert_eq!(read.path, base.join(path));
            assert_eq!(read.bytes.as_deref(), Some(expected.as_bytes()), "{path}");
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
fn list_directory_joins_held_disk_names_and_left_out_commit_names() {
    with_reader(|reader| {
        let listing = reader.list_directory(reader.root).unwrap();
        let names: Vec<&str> = listing.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, ["in", "out", "out_added", "unknown"]);
    });
}
