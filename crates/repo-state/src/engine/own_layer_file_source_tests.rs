// codechi:test zut
use std::path::Path;
use std::sync::Arc;

use super::layer_reader_tests::memory;
use super::sparse_vcs::SparseVcs;
use super::OwnLayerFileSource;
use ::shared::git::canonical_path;
use ::shared::{FileRequest, FileSource};

#[test]
fn dir_state_forwards_unread_folder_membership() {
    let vcs = SparseVcs {
        top: canonical_path(Path::new("/own-layer-zut/top")),
        leaves_out: |_, path| {
            if path == "unknown/" { Err(crate::VcsError::Unavailable) } else { Ok(false) }
        },
    };
    let disk = memory(&vcs.top, &[("top/unknown/child", "disk")]);
    let commit = memory(&vcs.top, &[]);
    let source = OwnLayerFileSource::new(&vcs, &vcs.top, Arc::new(disk), Arc::new(commit));
    assert_eq!(source.dir_state(&vcs.top.join("unknown")), ::shared::DirState::NotRead);
}

#[test]
fn dir_state_unread_commit() {
    let outer_vcs = SparseVcs {
        top: canonical_path(Path::new("/own-layer-zut/top")),
        leaves_out: |_, path| Ok(path == "left-out/"),
    };
    let inner_vcs = SparseVcs {
        top: outer_vcs.top.clone(),
        leaves_out: |_, path| {
            if path == "left-out/" { Err(crate::VcsError::Unavailable) } else { Ok(false) }
        },
    };
    let inner = OwnLayerFileSource::new(
        &inner_vcs,
        &inner_vcs.top,
        Arc::new(memory(&inner_vcs.top, &[])),
        Arc::new(memory(&inner_vcs.top, &[])),
    );
    let source = OwnLayerFileSource::new(
        &outer_vcs,
        &outer_vcs.top,
        Arc::new(memory(&outer_vcs.top, &[("top/left-out/child", "disk")])),
        Arc::new(inner),
    );
    assert_eq!(source.dir_state(&outer_vcs.top.join("left-out")), ::shared::DirState::NotRead);
}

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
