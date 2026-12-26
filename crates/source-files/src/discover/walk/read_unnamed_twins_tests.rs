// codechi:test zut
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use super::failing_file_source::FailingFileSource;
use super::read_unnamed_twins::read_unnamed_twins;
use super::unnamed_fixture::unnamed_tree;
use ::shared::{EntryKind, FileSource};

#[test]
fn zut_read_unnamed_twins_pairs_raw_paths_or_none_when_the_read_fails() {
    let root = Path::new("/p");
    let dir = Path::new("/p/gen");
    let tree = || unnamed_tree(root, &[b"gen/\xfftool"], EntryKind::File, vec![]);
    let plain: &dyn FileSource = &tree();
    let failing: &dyn FileSource =
        &FailingFileSource { inner: tree(), unlistable: vec![], unnamed_fails: true };
    let raw = PathBuf::from(OsString::from_vec(b"/p/gen/\xfftool".to_vec()));
    for (name, files, expected) in [("plain", plain, Some(raw)), ("failing", failing, None)] {
        let entries = files.list_directory(dir).unwrap().unnamed;
        let twins: Vec<_> = read_unnamed_twins(files, root, dir, &entries)
            .into_iter()
            .map(|item| (item.key, item.classification, item.raw))
            .collect();
        assert_eq!(twins, [(("gen/".to_string(), 0), Some("gen/\u{FFFD}0".to_string()), expected)], "{name}");
    }
}
