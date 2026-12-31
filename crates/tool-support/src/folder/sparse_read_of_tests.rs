// codechi:test zut
use super::sparse_head_test_support::SparseHead;
use super::{sparse_read_of, SparseRead, SparseTop, Unread};
use std::path::PathBuf;

#[test]
fn sparse_read_of_maps_membership_and_folder_kind() {
    let root = PathBuf::from("/sparse-read");
    let vcs = SparseHead { root: root.clone(), ..Default::default() };
    let top = SparseTop::Under { top: root, prefix: String::new(), left_out: Some(Default::default()) };
    for (name, path, layered, expected) in [
        ("held flat", "held/a.rs", false, SparseRead::Disk),
        ("held layered", "held/a.rs", true, SparseRead::Disk),
        ("left flat", "left/a.rs", false, SparseRead::Unread(Unread::LeftOut)),
        ("left layered", "left/a.rs", true, SparseRead::View(Unread::LeftOut)),
        ("unknown flat", "faulty/a.rs", false, SparseRead::Unread(Unread::Unknown)),
        ("unknown layered", "faulty/a.rs", true, SparseRead::View(Unread::Unknown)),
    ] {
        assert_eq!(sparse_read_of(&vcs, &top, path, layered), expected, "{name}");
    }
}
