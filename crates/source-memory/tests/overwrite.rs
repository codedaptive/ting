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

#[test]
fn linked_roots_and_removals() {
    let mut tree = MemorySource::default();
    let root = Path::new("/alias");
    let target = Path::new("/tree/src/lib.rs");
    tree.insert(target, "text", 1);
    tree.symlink(root, "/tree");
    tree.symlink("/tree/away", "/other");
    tree.insert("/other/lib.rs", "outside", 2);
    assert_eq!(tree.path_within_root(root, "."), Some("/tree".into()));
    assert_eq!(tree.path_within_root(root, "src/lib.rs").as_deref(), Some(target));
    assert_eq!(tree.read_unbounded_source(&root.join("src/lib.rs")).unwrap(), b"text");
    assert_eq!(tree.path_within_root(root, "away/lib.rs"), None);
    assert!(tree.remove(root));
    assert!(tree.stat(target).is_ok());
    assert!(!tree.remove(Path::new("/tree/src")));
    assert!(tree.remove(target));
    assert!(tree.entry_missing(target));
    assert!(!tree.remove(target));
}
