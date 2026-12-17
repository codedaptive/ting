// codechi:test zut
use crate::discover::GitDirKind;

#[test]
fn kinds_compare_by_value() {
    assert_eq!(GitDirKind::Embedded, GitDirKind::Embedded);
    assert_ne!(GitDirKind::Worktree, GitDirKind::None);
}
