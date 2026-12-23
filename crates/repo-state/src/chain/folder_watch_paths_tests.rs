use std::path::{Path, PathBuf};

use super::read_folder_lineage_tests::FolderVcs;
use super::{folder_watch_paths, FolderLineage};
use crate::{Layer, Revision, VcsError};

#[test]
fn folder_watch_paths_selects_by_layer_count() {
    let layer = Layer {
        branch: None,
        commit: Revision("h1".into()),
        base: None,
        changes: vec![],
    };
    let layers = |count| FolderLineage::Layers(vec![layer.clone(); count]);
    let head = Ok(vec![PathBuf::from("repo/HEAD")]);
    let both = Ok(vec![PathBuf::from("repo/HEAD"), PathBuf::from("repo/main")]);
    for (case, lineage, vcs, expected) in [
        ("flat", FolderLineage::Flat, FolderVcs::NoWatch, Ok(vec![])),
        ("unborn", FolderLineage::Unborn, FolderVcs::Head, head.clone()),
        ("empty", layers(0), FolderVcs::Head, head.clone()),
        ("one", layers(1), FolderVcs::Head, head),
        ("two", layers(2), FolderVcs::Lineage, both.clone()),
        ("three", layers(3), FolderVcs::Lineage, both),
        ("head error", layers(1), FolderVcs::WatchError, Err(VcsError::Unavailable)),
        ("lineage error", layers(2), FolderVcs::WatchError, Err(VcsError::Failed("refs".into()))),
    ] {
        assert_eq!(folder_watch_paths(&vcs, Path::new("repo"), &lineage), expected, "{case}");
    }
}
