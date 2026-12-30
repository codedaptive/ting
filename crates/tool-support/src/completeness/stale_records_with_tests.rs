// codechi:test zut
use super::stale_records_with::stale_records_in;
use crate::folder::{sparse_head_test_support::SparseHead, SparseTop};
use crate::project::test_project::file_record;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use std::path::Path;

#[test]
fn only_stale_held_records_inside_the_root_are_listed() {
    let root = Path::new("/stale-records");
    let files = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false);
    let vcs = SparseHead { root: root.to_path_buf(), ..Default::default() };
    let top = SparseTop::Under { top: root.to_path_buf(), prefix: String::new(), left_out: Some(Default::default()) };
    for (path, expected) in [
        ("held/gone.rs", vec!["held/gone.rs"]),
        ("left/gone.rs", vec![]),
        ("../gone.rs", vec![]),
    ] {
        let records = [file_record(path, Language::Rust, 1)];
        assert_eq!(stale_records_in(&vcs, &files, root, &top, &records), expected, "{path}");
    }
}
