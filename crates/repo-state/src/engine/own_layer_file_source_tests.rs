// codechi:test zut
use std::path::Path;
use std::sync::Arc;

use super::layer_reader_tests::memory;
use super::sparse_vcs::SparseVcs;
use super::OwnLayerFileSource;
use ::shared::git::canonical_path;
use ::shared::{FileRequest, FileSource};

#[test]
fn read_files_uses_the_folders_sparse_verdict() {
    let vcs = SparseVcs {
        top: canonical_path(Path::new("/own-layer-zut/top")),
        leaves_out: |_, path| Ok(path == "left-out.rs"),
    };
    let disk = memory(&vcs.top, &[("top/left-out.rs", "stale"), ("top/held.rs", "edited")]);
    let commit = memory(&vcs.top, &[("top/left-out.rs", "saved"), ("top/held.rs", "old")]);
    let source = OwnLayerFileSource::new(&vcs, &vcs.top, Arc::new(disk), Arc::new(commit));
    let requests = ["left-out.rs", "held.rs"].map(|path| FileRequest {
        path: vcs.top.join(path),
        size: None,
    });
    let results = source.read_files(&requests, 1024);
    assert_eq!(results.len(), 2);
    for (result, expected) in results.into_iter().zip(["saved", "edited"]) {
        assert_eq!(result.unwrap().bytes.as_deref(), Some(expected.as_bytes()));
    }
}
