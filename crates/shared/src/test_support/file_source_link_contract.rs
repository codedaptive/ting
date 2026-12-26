use std::path::PathBuf;

use crate::{EntryKind, FileSourceError};

use super::ContractSubject;

pub(super) fn check_links(subject: &ContractSubject) {
    use EntryKind::{Directory, File, Symlink};
    use FileSourceError::{NotADirectory, NotAFile, NotALink, NotFound};

    let root = &subject.root;
    let source = &subject.source;
    for (path, expected) in [
        ("link.txt", Ok((Symlink, Some(7)))),
        ("broken", Ok((Symlink, Some(7)))),
        ("dirlink", Ok((Symlink, Some(3)))),
        ("dir/sub/clink", Ok((Symlink, Some(4)))),
        ("dirlink/", Ok((Directory, None))),
        ("link.txt/", Err(NotADirectory)),
        ("fifo/x", Err(NotADirectory)),
        ("loop", Ok((Symlink, Some(4)))),
        ("dir", Ok((Directory, None))),
        ("ten.txt", Ok((File, Some(10)))),
        ("dirlink/b.rs", Ok((File, Some(9)))),
        ("missing.txt", Err(NotFound)),
        ("fifo", Err(NotAFile)),
    ] {
        match (source.symlink_metadata(&root.join(path)), expected) {
            (Ok(actual), Ok((kind, size))) => {
                assert_eq!(actual.kind, kind, "symlink_metadata kind: {path}");
                if let Some(size) = size {
                    assert_eq!(actual.size, size, "symlink_metadata size: {path}");
                }
                assert_eq!(actual.identity.is_some(), subject.has_identity, "symlink_metadata identity: {path}");
            }
            (actual, Err(error)) => assert_eq!(actual, Err(error), "symlink_metadata: {path}"),
            (actual, expected) => panic!("symlink_metadata: {path}: expected {expected:?}, got {actual:?}"),
        }
    }
    if subject.has_identity {
        let link = source.symlink_metadata(&root.join("link.txt")).unwrap();
        let target = source.metadata(&root.join("ten.txt")).unwrap();
        assert_ne!(link.identity, target.identity, "symlink_metadata: link identity differs from target");
    }
    for (path, expected) in [
        ("link.txt", Ok(PathBuf::from("ten.txt"))),
        ("broken", Ok(PathBuf::from("nowhere"))),
        ("dirlink", Ok(PathBuf::from("dir"))),
        ("dir/sub/clink", Ok(PathBuf::from("c.rs"))),
        ("loop", Ok(PathBuf::from("loop"))),
        ("ten.txt", Err(NotALink)),
        ("dir", Err(NotALink)),
        ("fifo", Err(NotALink)),
        ("missing.txt", Err(NotFound)),
    ] {
        assert_eq!(source.read_link(&root.join(path)), expected, "read_link: {path}");
    }
    for (path, target, kind, size) in [("dir/sub/clink", "dir/sub/c.rs", File, 1)] {
        assert_eq!(source.canonicalize(&root.join(path)), Ok(root.join(target)), "canonicalize: {path}");
        let metadata = source.metadata(&root.join(path)).unwrap();
        assert_eq!(metadata.kind, kind, "metadata kind: {path}");
        assert_eq!(metadata.size, size, "metadata size: {path}");
    }
    assert_eq!(source.canonicalize(&root.join("fifo/x")), Err(NotADirectory), "canonicalize: fifo/x");
}
