use std::fs;
use std::path::Path;

use shared::test_repo::{git, TempDir};
use source_files_discovery::*;
use source_model::ScanConfig;

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

#[test]
fn walks_and_git_both_skip_index_folders_including_tracked_files_and_clones() {
    let tree = TempDir::new("index-folder-skip-git-clone");
    let root = &tree.path;
    for path in [
        ".ccting/tracked.ts",
        ".ccting/new.ts",
        ".ccting-wsl/tracked.ts",
        ".ccting-wsl/new.ts",
        ".codegraph/tracked.ts",
        ".codegraph/new.ts",
        ".codegraph-wsl/tracked.ts",
        ".codegraph-wsl/new.ts",
        ".idx/tracked.ts",
        ".idx/new.ts",
        ".idx/clone/inside.ts",
        "tracked.ts",
        "new.ts",
    ] {
        write(root, path, "x");
    }
    let config = ScanConfig {
        index_folder: ".idx".into(),
        ..ScanConfig::default()
    };
    let mut walked = scan_directory(root, &config);
    walked.sort();
    assert_eq!(walked, ["new.ts", "tracked.ts"]);
    let default_files = scan_directory(root, &ScanConfig::default());
    assert!(default_files.iter().any(|f| f == ".idx/tracked.ts"));

    git(root, &["init", "-q"]);
    git(&root.join(".idx/clone"), &["init", "-q"]);
    git(
        root,
        &[
            "add",
            "-f",
            ".ccting/tracked.ts",
            ".ccting-wsl/tracked.ts",
            ".codegraph/tracked.ts",
            ".codegraph-wsl/tracked.ts",
            ".idx/tracked.ts",
            "tracked.ts",
        ],
    );
    let mut files = scan_directory_with_options(root, &config, None, None);
    files.sort();
    assert_eq!(files, ["new.ts", "tracked.ts"]);
}
