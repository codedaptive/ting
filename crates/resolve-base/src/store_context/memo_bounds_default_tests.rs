// codechi:test zit
//! `MemoBounds::default`: the fork's sizes.

use super::MemoBounds;

#[test]
fn the_default_is_the_forks_cache_sizes() {
    let b = MemoBounds::default();
    assert_eq!(b.nodes_by_name, 5_000);
    assert_eq!(b.nodes_in_file, 5_000);
    assert_eq!(b.nodes_by_qualified_name, 5_000);
    assert_eq!(b.node_by_id, 20_000);
    assert_eq!(b.file_text, 1_000);
    assert_eq!(b.disk_probes, 5_000);
    assert_eq!(b.supertypes, 50_000);
    assert!(b.all_files);
}
