use std::sync::Arc;

use super::shared_key::shared_key;
use super::shared_reader::SharedReader;
use crate::test_dir::TestDir;
use crate::{OverlayBase, StoreError};

#[test]
fn canonical_paths_share_a_key_and_other_files_do_not() {
    let dir = TestDir::new("shared-key");
    std::fs::create_dir(dir.join("sub")).unwrap();
    let file = dir.join("index");
    let other = dir.join("other");
    assert!(matches!(shared_key(&file, None), Err(StoreError::NoIndex { path }) if path == file));
    std::fs::write(&file, []).unwrap();
    std::fs::write(&other, []).unwrap();
    let key = shared_key(&file, None).unwrap();
    assert_eq!(key, shared_key(&dir.join("sub/../index"), None).unwrap());
    assert_ne!(key, shared_key(&other, None).unwrap());
}

#[test]
fn below_identity_distinguishes_chains() {
    let dir = TestDir::new("below-key");
    let file = dir.join("index");
    std::fs::write(&file, []).unwrap();
    let below = || -> Arc<dyn OverlayBase> {
        Arc::new(SharedReader {
            handles: Vec::new(),
            next: Default::default(),
        })
    };
    let first = below();
    let second = below();
    let key = shared_key(&file, Some(&first)).unwrap();
    assert_eq!(key, shared_key(&file, Some(&Arc::clone(&first))).unwrap());
    assert_ne!(key, shared_key(&file, Some(&second)).unwrap());
}
