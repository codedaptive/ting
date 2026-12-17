// codechi:test rit
use std::path::Path;

use super::folder_is_sparse::folder_is_sparse;
use super::folder_sparseness::FolderSparseness;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::VcsError;

#[test]
fn folder_is_sparse_maps_each_answer_to_its_sparseness() {
    // (row, the vcs answer, the expected sparseness)
    let rows: [(&str, fn() -> Result<bool, VcsError>, FolderSparseness); 5] = [
        ("not sparse is whole", || Ok(false), FolderSparseness::Whole),
        ("no working copy is whole", || Err(VcsError::NotAWorkingCopy), FolderSparseness::Whole),
        ("sparse is sparse", || Ok(true), FolderSparseness::Sparse),
        ("git failed is unknown", || Err(VcsError::Failed("git failed".into())), FolderSparseness::Unknown),
        ("unavailable is unknown", || Err(VcsError::Unavailable), FolderSparseness::Unknown),
    ];
    for (row, answer, expected) in rows {
        let vcs = FakeVcs { is_sparse: Box::new(move |_| answer()), ..FakeVcs::default() };
        assert_eq!(folder_is_sparse(&vcs, Path::new("/layer")), expected, "{row}");
        assert_eq!(*vcs.calls.borrow(), vec![("is_sparse", Path::new("/layer").to_path_buf())], "{row}");
    }
}
