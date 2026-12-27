// codechi:test zut
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::sparse_vcs::SparseVcs;
use super::OwnLayerFileSource;
use ::shared::git::canonical_path;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{FileRequest, FileSource};
use ::vcs::VcsError;

fn sparse_vcs() -> SparseVcs {
    SparseVcs {
        top: canonical_path(Path::new("/own-layer-zut/top")),
        leaves_out: |_, path| {
            if path.starts_with("unknown") {
                Err(VcsError::Unavailable)
            } else {
                Ok(path.starts_with("out"))
            }
        },
    }
}

fn memory(top: &Path, files: &[(&str, &str)]) -> Arc<MemoryFileSource> {
    let fixture = FileSourceFixture {
        files: files.iter().map(|(path, text)| (path.to_string(), text.as_bytes().to_vec())).collect(),
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    Arc::new(MemoryFileSource::from_fixture(top.parent().unwrap(), &fixture, None, false))
}

fn own_layer(vcs: &SparseVcs) -> OwnLayerFileSource<'_> {
    let disk = memory(
        &vcs.top,
        &[
            ("top/in/a.rs", "disk a"),
            ("top/out/b.rs", "disk b"),
            ("top/unknown/c.rs", "disk c"),
            ("top/out_stale.rs", "disk stale"),
            ("beside/d.rs", "disk d"),
        ],
    );
    let commit = memory(
        &vcs.top,
        &[
            ("top/in/a.rs", "commit a"),
            ("top/out/b.rs", "commit b"),
            ("top/unknown/c.rs", "commit c"),
            ("top/deleted.rs", "commit deleted"),
            ("beside/d.rs", "commit d"),
        ],
    );
    OwnLayerFileSource::new(vcs, &vcs.top, disk, commit)
}

#[test]
fn read_files_takes_each_path_from_its_source_in_request_order() {
    let vcs = sparse_vcs();
    let base: PathBuf = vcs.top.parent().unwrap().into();
    let rows = [
        ("top/in/a.rs", "disk a"),
        ("top/out/b.rs", "commit b"),
        ("top/unknown/c.rs", "disk c"),
        ("beside/d.rs", "disk d"),
    ];
    let requests = rows.map(|(path, _)| FileRequest { path: base.join(path), size: None });
    let results = own_layer(&vcs).read_files(&requests, 1024);
    assert_eq!(results.len(), 4);
    for ((path, expected), result) in rows.into_iter().zip(results) {
        let read = result.unwrap();
        assert_eq!(read.path, base.join(path));
        assert_eq!(read.bytes.as_deref(), Some(expected.as_bytes()), "{path}");
    }
}

#[test]
fn list_directory_joins_held_disk_names_and_left_out_commit_names() {
    let vcs = sparse_vcs();
    let listing = own_layer(&vcs).list_directory(&vcs.top).unwrap();
    let names: Vec<&str> = listing.entries.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(names, ["in", "out", "unknown"]);
}
