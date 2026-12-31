// codechi:test zut
use std::path::Path;

use super::sparse_context::sparse_context;
use crate::fake_vcs::FakeVcs;
use crate::VcsError;
use ::shared::git::canonical_path;

#[test]
fn sparse_context_distinguishes_plain_folders_failed_reads_and_subfolders() {
    let top = canonical_path(Path::new("/sparse-context-top"));
    let root = top.join("sub");
    for (case, answer, expected) in [
        ("plain", Err(VcsError::NotAWorkingCopy), Some((root.clone(), String::new()))),
        ("failed", Err(VcsError::Failed("top failed".into())), None),
        ("subfolder", Ok(top.clone()), Some((top, "sub/".into()))),
    ] {
        let vcs = FakeVcs {
            working_copy_root: Box::new(move |_| answer.clone()),
            ..Default::default()
        };
        assert_eq!(sparse_context(&vcs, &root), expected, "{case}");
        if expected.is_none() {
            assert!(vcs.calls.borrow().iter().all(|(method, _)| {
                !matches!(*method, "is_sparse" | "sparse_leaves_out")
            }), "{case}");
        }
    }
}
