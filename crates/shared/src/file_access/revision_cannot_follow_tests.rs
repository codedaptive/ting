// codechi:test zut
use crate::FileSourceError::Io;
use super::revision_cannot_follow::revision_cannot_follow;

#[test]
fn names_the_link() {
    assert_eq!(revision_cannot_follow("d/l"), Io("cannot follow the link d/l at the revision".into()));
}
