use ccvcslib::{ChangeKind, ChangedPath, Changes, ChangesSince, Revision, Vcs, VcsError};
use std::path::Path;

pub(super) fn history(vcs: &impl Vcs, dir: &Path, first: &Revision, next: &Revision) {
    assert_eq!(vcs.revision(dir).as_ref(), Ok(next));
    assert_eq!(vcs.resolve_revision(dir, "HEAD"), Ok(Some(next.clone())));
    for name in ["missing", "--all"] {
        assert_eq!(vcs.resolve_revision(dir, name), Ok(None));
    }
    assert_eq!(vcs.common_ancestor(dir, &first.0), Ok(Some(first.clone())));
    assert_eq!(vcs.common_ancestor(dir, "--all"), Ok(None));
    assert!(matches!(vcs.common_ancestor(dir, "missing"), Err(VcsError::Failed(_))));
    let option = Revision("--all".into());
    let head = Revision("HEAD".into());
    assert!(matches!(vcs.changed_between(dir, &option, next), Err(VcsError::Failed(_))));
    assert!(matches!(vcs.changed_between(dir, first, &head), Err(VcsError::Failed(_))));
    assert!(matches!(vcs.file_at_revision(dir, &head, "new.ts"), Err(VcsError::Failed(_))));
    assert_eq!(vcs.file_at_revision(dir, next, "--all"), Ok(None));
    let added = ChangedPath { path: "new.ts".into(), kind: ChangeKind::Added };
    assert_eq!(vcs.changed_between(dir, first, next), Ok(vec![added.clone()]));
    assert_eq!(vcs.changed_between(dir, next, next), Ok(vec![]));
    assert_eq!(vcs.file_at_revision(dir, first, "new.ts"), Ok(None));
    assert_eq!(vcs.file_at_revision(dir, next, "new.ts"), Ok(Some("new\n".into())));
    let entries = vcs.files_at_revision(dir, next).unwrap();
    assert_eq!(entries.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(),
        ["README.md", "new.ts", "src/deep/sub/leaf.ts"]);
    for basis in [ChangesSince::LastRevision, ChangesSince::Revision(first.clone())] {
        let changes = vcs.changes(dir, &basis).unwrap().expect("second commit");
        assert_eq!(changes.paths, [added.clone()]);
        assert!(changes.patch.unwrap().contains("+++ b/new.ts"));
    }
    assert_eq!(vcs.changes(dir, &ChangesSince::Revision(next.clone())),
        Ok(Some(Changes { paths: vec![], patch: Some(String::new()) })));
    assert!(matches!(vcs.changes(dir, &ChangesSince::Revision(option)), Err(VcsError::Failed(_))));
    assert!(matches!(vcs.files_at_revision(dir, &head), Err(VcsError::Failed(_))));
    assert_eq!(vcs.revision_distance(dir, first, next), Ok(1));
    assert_eq!(vcs.revision_distance(dir, next, first), Ok(1));
    assert_eq!(vcs.revision_distance(dir, next, next), Ok(0));
    assert!(matches!(vcs.revision_distance(dir, &head, next), Err(VcsError::Failed(_))));
}
