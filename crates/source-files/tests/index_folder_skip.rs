// codechi:test rit
use std::fs;
use std::path::Path;

use shared::test_repo::{git, TempDir};
use source_files::{
    discover_embedded_repo_roots, scan_directory, scan_directory_with_options, ScanConfig, ScanSkipStats,
};

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

#[test]
fn walk_skips_the_configured_index_folder_and_the_ccting_and_codegraph_folders() {
    let tree = TempDir::new("index-folder-skip-walk");
    for path in [".idx/a.ts", ".ccting/d.ts", ".ccting-wsl/e.ts", ".codegraph/b.ts", ".codegraph-wsl/c.ts", "keep.ts"] {
        write(&tree.path, path, "x");
    }
    let cases: &[(&str, &[&str])] = &[
        (".idx", &["keep.ts"]),
        (".ccting", &[".idx/a.ts", "keep.ts"]),
    ];
    for (folder, expected) in cases {
        let config = ScanConfig { index_folder: (*folder).into(), ..ScanConfig::default() };
        let mut files = scan_directory(&tree.path, &config);
        files.sort();
        assert_eq!(files, *expected, "index folder {folder}");
    }
}

#[test]
fn git_skips_index_folders_without_counting_them_as_ignored() {
    let mut actual = Vec::new();
    for (name, ignore) in [
        ("untracked", "build/\n"),
        ("gitignored", "build/\n.ccting/\n.codegraph/\n"),
    ] {
        let tree = TempDir::new(&format!("index-folder-skip-git-{name}"));
        let root = &tree.path;
        git(root, &["init", "-q"]);
        write(root, ".gitignore", ignore);
        for path in [
            "build/out.ts",
            "keep.ts",
            ".ccting/ccting.db",
            ".ccting/ccting.db-wal",
            ".ccting/ccting.db-shm",
            ".ccting-wsl/c.ts",
            ".codegraph/ccting.db",
            ".codegraph/ccting.db-wal",
            ".codegraph/ccting.db-shm",
            ".codegraph-wsl/c.ts",
            ".idx/c.ts",
        ] {
            write(root, path, "x");
        }
        let config = ScanConfig { index_folder: ".idx".into(), ..ScanConfig::default() };
        let mut stats = ScanSkipStats::default();
        let mut files = scan_directory_with_options(root, &config, None, Some(&mut stats));
        files.sort();
        actual.push((name, files, stats.ignored_paths, stats.unsupported_by_extension));
    }
    assert_eq!(
        actual,
        [
            ("untracked", vec!["keep.ts".to_string()], 1, std::collections::HashMap::from([])),
            ("gitignored", vec!["keep.ts".to_string()], 1, std::collections::HashMap::from([])),
        ]
    );
}

#[test]
fn git_ignored_tally_skips_the_configured_index_folder() {
    let tree = TempDir::new("index-folder-skip-git");
    let root = &tree.path;
    git(root, &["init", "-q"]);
    write(root, ".gitignore", "build/\n");
    write(root, ".idx/.gitignore", "*\n");
    write(root, ".idx/index.db", "x");
    write(root, "build/out.ts", "x");
    write(root, "keep.ts", "x");
    // `build/` counts 1. Under another folder name, `.idx/` is an ordinary folder whose own `*` ignores its two
    // entries but not itself, so each entry counts: 1 + 2.
    for (folder, expected) in [(".idx", 1), (".ccting", 3)] {
        let config = ScanConfig { index_folder: folder.into(), ..ScanConfig::default() };
        let mut stats = ScanSkipStats::default();
        let files = scan_directory_with_options(root, &config, None, Some(&mut stats));
        assert!(files.iter().any(|path| path == "keep.ts"), "index folder {folder}: {files:?}");
        assert_eq!(stats.ignored_paths, expected, "index folder {folder}");
    }
}

#[test]
fn git_scan_skips_tracked_and_untracked_index_folder_files_and_clones() {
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
    let config = ScanConfig { index_folder: ".idx".into(), ..ScanConfig::default() };
    let mut files = scan_directory_with_options(root, &config, None, None);
    files.sort();
    assert_eq!(files, ["new.ts", "tracked.ts"]);
}

#[test]
fn git_scan_recurses_into_an_untracked_clone() {
    let tree = TempDir::new("index-folder-skip-git-recurse");
    let root = &tree.path;
    for path in ["tracked.ts", "new.ts", "sub/src/two.ts"] {
        write(root, path, "x");
    }
    git(&root.join("sub"), &["init", "-q"]);
    git(root, &["init", "-q"]);
    git(root, &["add", "tracked.ts"]);
    let config = ScanConfig { index_folder: ".ccting".into(), ..ScanConfig::default() };
    let mut files = scan_directory(root, &config);
    files.sort();
    assert_eq!(files, ["new.ts", "sub/src/two.ts", "tracked.ts"]);
    assert_eq!(discover_embedded_repo_roots(root, &config), ["sub/"]);
}
