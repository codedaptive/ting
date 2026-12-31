// codechi:test zit
use std::path::Path;
use std::sync::atomic::Ordering;

use super::counting_vcs_test_support::CountingVcs;
use super::index_test_support::write;
use super::with_framework_view::with_framework_view;
use super::DetectionContext;
use ::repo_state::git::temp_dir;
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
        assert_eq!(names, (vec!["swiftui".to_string()], false), "{row}");
        assert_eq!(vcs.reads.load(Ordering::Relaxed), 1, "{row}");
    }
}
