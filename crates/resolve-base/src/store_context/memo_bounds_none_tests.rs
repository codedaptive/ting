// codechi:test zit
//! `MemoBounds::none`: every memo off.

use super::MemoBounds;

#[test]
fn none_turns_every_memo_off() {
    let b = MemoBounds::none();
    let sizes = [
        b.nodes_by_name,
        b.nodes_in_file,
        b.nodes_by_qualified_name,
        b.node_by_id,
        b.file_text,
        b.disk_probes,
        b.supertypes,
    ];
    assert!(sizes.iter().all(|&s| s == 0));
    assert!(!b.all_files);
}
