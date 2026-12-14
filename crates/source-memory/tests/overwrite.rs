use source_api::SourceRead;
use source_memory::MemorySource;
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn open_tree_observes_edits_through_links() {
    let mut tree = MemorySource::default();
    let path = Path::new("/project/file");
    let alias = Path::new("/project/alias");
    tree.insert(path, "old", 10);
    tree.symlink(alias, path);
    let reader: &dyn SourceRead = &tree;
    assert_eq!(reader.read_unbounded_source(path).unwrap(), b"old");
    tree.overwrite(alias, "replaced", 20).unwrap();
    let read = reader.read_bounded_source(path).unwrap();
    assert_eq!((read.stat.size, read.stat.modified_at), (8, 20));
    assert_eq!(read.bytes.unwrap(), b"replaced");
    assert_eq!(reader.path_within_root(Path::new("/project"), "alias").unwrap(), path);
}

#[test]
fn edits_require_an_existing_file() {
    let mut tree = MemorySource::default();
    tree.insert("/project/file", "", 1);
    tree.symlink("/loop", "/loop");
    for (path, kind) in [
        ("/project", ErrorKind::InvalidInput),
        ("/bad\0path", ErrorKind::InvalidInput),
        ("/loop", ErrorKind::Other),
        ("/missing", ErrorKind::NotFound),
    ] {
        assert_eq!(tree.overwrite(Path::new(path), "new", 2).unwrap_err().kind(), kind);
    }
    assert!(tree.entry_missing(Path::new("/missing")));
}
