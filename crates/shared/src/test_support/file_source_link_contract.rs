use std::path::PathBuf;

use crate::{EntryKind, FileSourceError};

use super::{ContractSubject, FileSourceFixture};

#[derive(Clone, Copy)]
enum Applies {
    Everywhere,
    FollowsLinks,
    NeedsFifo,
}

impl Applies {
    fn runs_on(self, is_commit: bool) -> bool {
        !is_commit || matches!(self, Applies::Everywhere)
    }
}

pub fn file_source_commit_link_contract(build: impl FnOnce(&FileSourceFixture) -> ContractSubject) {
    check_links(&build(&FileSourceFixture::contract()), true);
}

pub(super) fn check_links(subject: &ContractSubject, is_commit: bool) {
    use Applies::{Everywhere, FollowsLinks, NeedsFifo};
    use EntryKind::{Directory, File, Symlink};
    use FileSourceError::{NotADirectory, NotAFile, NotALink, NotFound};

    let root = &subject.root;
    let source = &subject.source;
    for (path, _, expected) in [
        ("link.txt", Everywhere, Ok((Symlink, Some(7)))),
        ("broken", Everywhere, Ok((Symlink, Some(7)))),
        ("dirlink", Everywhere, Ok((Symlink, Some(3)))),
        ("dir/sub/clink", Everywhere, Ok((Symlink, Some(4)))),
        ("dirlink/", FollowsLinks, Ok((Directory, None))),
        ("link.txt/", FollowsLinks, Err(NotADirectory)),
        ("fifo/x", NeedsFifo, Err(NotADirectory)),
        ("loop", Everywhere, Ok((Symlink, Some(4)))),
        ("dir", Everywhere, Ok((Directory, None))),
        ("ten.txt", Everywhere, Ok((File, Some(10)))),
        ("dirlink/b.rs", FollowsLinks, Ok((File, Some(9)))),
        ("missing.txt", Everywhere, Err(NotFound)),
        ("fifo", NeedsFifo, Err(NotAFile)),
    ].into_iter().filter(|row| row.1.runs_on(is_commit)) {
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
    for (path, _, expected) in [
        ("link.txt", Everywhere, Ok(PathBuf::from("ten.txt"))),
        ("broken", Everywhere, Ok(PathBuf::from("nowhere"))),
        ("dirlink", Everywhere, Ok(PathBuf::from("dir"))),
        ("dir/sub/clink", Everywhere, Ok(PathBuf::from("c.rs"))),
        ("loop", Everywhere, Ok(PathBuf::from("loop"))),
        ("ten.txt", Everywhere, Err(NotALink)),
        ("dir", Everywhere, Err(NotALink)),
        ("fifo", NeedsFifo, Err(NotALink)),
        ("missing.txt", Everywhere, Err(NotFound)),
    ].into_iter().filter(|row| row.1.runs_on(is_commit)) {
        assert_eq!(source.read_link(&root.join(path)), expected, "read_link: {path}");
    }
    for (path, _, target, kind, size) in [
        ("dir/sub/clink", FollowsLinks, "dir/sub/c.rs", File, 1),
    ].into_iter().filter(|row| row.1.runs_on(is_commit)) {
        assert_eq!(source.canonicalize(&root.join(path)), Ok(root.join(target)), "canonicalize: {path}");
        let metadata = source.metadata(&root.join(path)).unwrap();
        assert_eq!(metadata.kind, kind, "metadata kind: {path}");
        assert_eq!(metadata.size, size, "metadata size: {path}");
    }
    if NeedsFifo.runs_on(is_commit) {
        assert_eq!(source.canonicalize(&root.join("fifo/x")), Err(NotADirectory), "canonicalize: fifo/x");
    }
}
