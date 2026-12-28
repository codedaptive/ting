// codechi:test zit
use std::path::Path;

use super::index_test_support::write;
use super::with_framework_view::with_framework_view;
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
        with_framework_view(root, commit_tree, |view| {
            assert_eq!((view.is_left_out)(path), left_out, "{row}");
            assert_eq!(view.head.as_deref(), head, "{row}");
            let read = view.files.read_file(&view.folder.join(path), 1024).map(|read| read.bytes);
            assert_eq!(read, text.map(|text| text.map(|text| text.as_bytes().to_vec())), "{row}");
        });
    }
}
