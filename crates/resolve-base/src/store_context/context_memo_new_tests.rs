// codechi:test zit

use super::context_memo::ContextMemo;
use super::MemoBounds;
use ::shared::DirState;

#[test]
fn each_memo_takes_its_bound() {
    let bounds = MemoBounds {
        nodes_by_name: 1,
        nodes_in_file: 2,
        nodes_by_qualified_name: 3,
        node_by_id: 4,
        file_text: 5,
        disk_probes: 6,
        supertypes: 7,
        all_files: false,
    };
    let mut memo = ContextMemo::new(&bounds);
    assert_eq!(memo.nodes_by_name.capacity, 1);
    assert_eq!(memo.nodes_by_lower_name.capacity, 1);
    assert_eq!(memo.nodes_in_file.capacity, 2);
    assert_eq!(memo.nodes_by_qualified_name.capacity, 3);
    assert_eq!(memo.node_by_id.capacity, 4);
    assert_eq!(memo.file_text.capacity, 5);
    assert_eq!(memo.file_lines.capacity, 5);
    let probes = [&memo.file_exists.capacity, &memo.is_directory.capacity, &memo.list_directories.capacity];
    assert!(probes.iter().all(|&&c| c == 6));
    assert_eq!(memo.is_directory.get("unread"), None);
    memo.is_directory.insert("unread", Some(DirState::NotRead));
    assert_eq!(memo.is_directory.get("unread"), Some(Some(DirState::NotRead)));
    assert_eq!(memo.supertype_nodes.capacity, 7);
    assert_eq!(memo.supertype_names.capacity, 7);
    assert!(!memo.keep_files);
    assert!(memo.files.is_none());
    assert!(memo.file_stems.is_none());
    assert!(memo.keep_names);
    assert_eq!(memo.name_misses, 0);
    assert!(memo.names.is_none());
}
