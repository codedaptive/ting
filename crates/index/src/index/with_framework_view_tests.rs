// codechi:test zit
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use super::counting_vcs_test_support::CountingVcs;
use super::index_test_support::write;
use super::with_framework_view::with_framework_view;
use super::DetectionContext;
use ::repo_state::git::{temp_dir, ChangedPath, Revision, SiblingWorkingCopy, VcsError, WorkingCopyFiles};
use ::repo_state::SparseNotRead;
use ::shared::git::{default_vcs, Vcs};
use ::shared::test_repo::git;
use ::shared::FileSourceError;

#[test]
fn zit_with_framework_view_reads_left_out_files_from_head_and_the_rest_from_disk() {
    let plain = temp_dir("framework-view-plain");
    write(&plain, "outside/App.swift", "import UIKit\n");

    let sparse = temp_dir("framework-view-sparse");
    write(&sparse, "inside/App.swift", "import Vapor\n");
    write(&sparse, "outside/App.swift", "import SwiftUI\n");
    git(&sparse, &["init", "-q", "-b", "main"]);
    git(&sparse, &["add", "."]);
    git(&sparse, &["commit", "-q", "-m", "base"]);
    git(&sparse, &["sparse-checkout", "set", "--cone", "inside"]);
    assert!(!sparse.join("outside/App.swift").exists());
    write(&sparse, "inside/App.swift", "import Edited\n");
    let committed = default_vcs().revision(&sparse).unwrap().0;
    let head = Some(committed.as_str());

    let tree = sparse.join("scratch/tree");
    write(&tree, "App.swift", "import SwiftUI\n");

    type Text = Result<Option<&'static str>, FileSourceError>;
    let missing = Err(FileSourceError::NotFound);
    #[rustfmt::skip]
    let rows: [(&str, &Path, bool, &str, bool, Option<&str>, Text); 5] = [
        ("no repository", &plain, false, "outside/App.swift", false, None, Ok(Some("import UIKit\n"))),
        ("held", &sparse, false, "inside/App.swift", false, head, Ok(Some("import Edited\n"))),
        ("left out", &sparse, false, "outside/App.swift", true, head, Ok(Some("import SwiftUI\n"))),
        ("untracked root in sparse copy, commit tree", &tree, true, "App.swift", false, None, Ok(Some("import SwiftUI\n"))),
        ("untracked root in sparse copy, working copy", &tree, false, "App.swift", true, head, missing),
    ];
    for (row, root, commit_tree, path, left_out, head, text) in rows {
        with_framework_view(&default_vcs(), root, commit_tree, &[path.to_string()], |view| {
            assert_eq!((view.is_left_out)(path), left_out, "{row}");
            assert_eq!(view.head.as_deref(), head, "{row}");
            let read = view.files.read_file(&view.folder.join(path), 1024).map(|read| read.bytes);
            assert_eq!(read, text.map(|text| text.map(|text| text.as_bytes().to_vec())), "{row}");
        })
        .unwrap();
    }
}

#[test]
fn zit_with_framework_view_batches_left_out_framework_reads() {
    for (row, count) in [("three left-out files", 3), ("thirty left-out files", 30)] {
        let root = temp_dir("framework-view-batch");
        let mut paths = vec!["inside/Held.swift".to_string()];
        write(&root, &paths[0], "struct Held {}\n");
        for n in 0..count {
            let path = format!("outside/File{n:02}.swift");
            write(&root, &path, if n == count - 1 { "import SwiftUI\n" } else { "struct Plain {}\n" });
            paths.push(path);
        }
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "base"]);
        git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
        assert!(!root.join(&paths[1]).exists(), "{row}");
        let vcs = CountingVcs::default();
        let names = with_framework_view(&vcs, &root, false, &paths, |view| {
            DetectionContext::new(view.folder, &paths, view.files).framework_names()
        })
        .unwrap();
        assert_eq!(names, vec!["swiftui".to_string()], "{row}");
        assert_eq!(vcs.reads.load(Ordering::Relaxed), 1, "{row}");
    }
}

struct TopNotRead;

impl Vcs for TopNotRead {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Failed("denied".into())) }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { Err(VcsError::Unavailable) }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { Err(VcsError::Unavailable) }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { Err(VcsError::Unavailable) }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { Err(VcsError::Unavailable) }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { Err(VcsError::Unavailable) }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { Err(VcsError::Unavailable) }
}

#[test]
fn zut_with_framework_view_reads_no_working_copy_whose_top_is_not_read() {
    let root = temp_dir("framework-view-top-not-read");
    for (row, commit_tree, expected, reads) in
        [("working copy", false, Err(SparseNotRead), 0), ("commit tree", true, Ok(()), 1)]
    {
        let read = Cell::new(0);
        let answer = with_framework_view(&TopNotRead, &root, commit_tree, &["App.swift".to_string()], |_| {
            read.set(read.get() + 1);
        });
        assert_eq!(answer, expected, "{row}");
        assert_eq!(read.get(), reads, "{row}");
    }
}
