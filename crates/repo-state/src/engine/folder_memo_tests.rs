// codechi:test zut
use std::sync::Arc;

use super::content_memo::ContentMemo;
use super::folder_memo::FolderMemo;
use crate::temp_dir;

#[test]
fn replaces_and_evicts_the_least_recently_used_of_32_folders() {
    let folders = FolderMemo::default();
    let roots: Vec<_> = (0..33).map(|i| temp_dir(&format!("memo-{i}"))).collect();
    let mut saved = Vec::new();
    for root in &roots[..32] {
        folders.replace(root, ContentMemo::default());
        saved.push(folders.get(root));
    }
    assert!(Arc::ptr_eq(&saved[0], &folders.get(&roots[0].join("."))));
    folders.replace(&roots[2], ContentMemo::default());
    folders.replace(&roots[32], ContentMemo::default());
    for (index, retained) in [(0, true), (1, false), (2, false), (3, true), (31, true)] {
        assert_eq!(Arc::ptr_eq(&saved[index], &folders.get(&roots[index])), retained, "{index}");
    }
}
