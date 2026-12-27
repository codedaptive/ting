// codechi:test zit
use std::path::Path;

use super::index_test_support::write;
use super::with_framework_view::with_framework_view;
use ::repo_state::git::temp_dir;
use ::shared::git::{default_vcs, Vcs};
use ::shared::test_repo::git;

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

    let rows: [(&str, &Path, &str, bool, Option<&str>, &str); 3] = [
        ("no repository", &plain, "outside/App.swift", false, None, "import UIKit\n"),
        ("held", &sparse, "inside/App.swift", false, head, "import Edited\n"),
        ("left out", &sparse, "outside/App.swift", true, head, "import SwiftUI\n"),
    ];
    for (row, root, path, left_out, head, text) in rows {
        with_framework_view(root, |view| {
            assert_eq!((view.is_left_out)(path), left_out, "{row}");
            assert_eq!(view.head.as_deref(), head, "{row}");
            let read = view.files.read_file(&view.folder.join(path), 1024).unwrap();
            assert_eq!(read.bytes.as_deref(), Some(text.as_bytes()), "{row}");
        });
    }
}
