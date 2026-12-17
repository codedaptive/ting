// codechi:test rit
use std::fs;
use std::path::{Path, PathBuf};

use shared::test_repo::{git, TempDir};
use source_files::{scan_directory_with_options, would_index, would_index_all, IndexAnswer, ScanConfig};
use IndexAnswer::{Excluded, Ignored, Indexed, Missing, NotAFile, NotSource, OutsideRoot};

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

fn check(root: &Path, config: &ScanConfig, rows: &[(PathBuf, IndexAnswer)]) {
    let scanned = scan_directory_with_options(root, config, None, None);
    for path in &scanned {
        assert_eq!(would_index(root, Path::new(path), config), Indexed, "scan returned {path}; scan: {scanned:?}");
    }
    let paths: Vec<_> = rows.iter().map(|(path, _)| path.clone()).collect();
    let batch = would_index_all(root, &paths, config);
    assert_eq!(batch.len(), rows.len(), "batch must return one answer per path");
    for ((path, expected), answer) in rows.iter().zip(batch) {
        let single = would_index(root, path, config);
        assert_eq!(single, *expected, "single: {}; scan: {scanned:?}", path.display());
        assert_eq!(answer, *expected, "batch: {}; scan: {scanned:?}", path.display());
        assert_eq!(answer, single, "batch and single: {}", path.display());
    }
}

fn configured() -> ScanConfig {
    ScanConfig {
        include: vec!["included/".into()],
        exclude: vec!["excluded/".into(), "included/secret/".into()],
        ..Default::default()
    }
}

#[test]
fn walk_root_reports_each_path_and_matches_its_scan() {
    let tree = TempDir::new("would-index-walk");
    let outside = TempDir::new("would-index-outside");
    let root = &tree.path;
    for rel in [
        "src/a.rs", "ignored.ts", "nested/hidden.ts", "node_modules/x.ts", ".ccting/x.ts", ".codegraph/x.ts",
        ".git/x.ts", "README.md", "a.move", "excluded/x.ts", "included/ok.ts", "included/secret/x.ts",
    ] {
        write(root, rel, "x");
    }
    write(root, ".gitignore", "ignored.ts\nincluded/\n");
    write(root, "nested/.gitignore", "hidden.ts\n");
    write(&outside.path, "outside.rs", "x");
    check(root, &configured(), &[
        ("src/a.rs".into(), Indexed),
        ("ignored.ts".into(), Ignored),
        ("nested/hidden.ts".into(), Ignored),
        ("node_modules/x.ts".into(), Ignored),
        (".ccting/x.ts".into(), Ignored),
        (".codegraph/x.ts".into(), Ignored),
        (".git/x.ts".into(), Ignored),
        ("README.md".into(), NotSource),
        ("a.move".into(), NotSource),
        ("excluded/x.ts".into(), Excluded),
        ("included/ok.ts".into(), Indexed),
        ("included/secret/x.ts".into(), Excluded),
        ("src".into(), NotAFile),
        (".".into(), NotAFile),
        ("missing.rs".into(), Missing),
        ("../outside.rs".into(), OutsideRoot),
        (outside.path.join("outside.rs"), OutsideRoot),
        (root.join("src/a.rs"), Indexed),
    ]);
}

#[test]
fn git_root_reports_tracked_untracked_and_excluded_paths() {
    let tree = TempDir::new("would-index-git");
    let root = &tree.path;
    for rel in ["nested/tracked.ts", "excluded/tracked.ts", "node_modules/x.ts"] {
        write(root, rel, "x");
    }
    git(root, &["init", "-q"]);
    git(root, &["add", "-f", "nested/tracked.ts", "excluded/tracked.ts", "node_modules/x.ts"]);
    git(root, &["commit", "-qm", "tracked files"]);
    for rel in ["ignored.ts", "nested/untracked.ts", "untracked.ts", "included/ok.ts", "included/secret/x.ts", "README.md", ".git/hooks/x.ts"] {
        write(root, rel, "x");
    }
    write(root, ".gitignore", "ignored.ts\nincluded/\n");
    write(root, "nested/.gitignore", "*.ts\n");
    check(root, &configured(), &[
        ("nested/tracked.ts".into(), Indexed),
        ("ignored.ts".into(), Ignored),
        ("nested/untracked.ts".into(), Ignored),
        ("untracked.ts".into(), Indexed),
        ("excluded/tracked.ts".into(), Excluded),
        ("included/ok.ts".into(), Indexed),
        ("included/secret/x.ts".into(), Excluded),
        ("node_modules/x.ts".into(), Ignored),
        ("README.md".into(), NotSource),
        (".git/hooks/x.ts".into(), Ignored),
    ]);
}

#[test]
fn git_root_index_folders_follow_the_scan() {
    let tree = TempDir::new("would-index-git-index-folders");
    let root = &tree.path;
    git(root, &["init", "-q"]);
    for rel in [".ccting/x.ts", ".ccting-wsl/x.ts", ".codegraph/x.ts", ".codegraph-wsl/x.ts", "src/a.rs"] {
        write(root, rel, "x");
    }
    write(root, ".ccting/.gitignore", "*\n");
    write(root, ".codegraph/.gitignore", "*\n");
    check(root, &ScanConfig::default(), &[
        (".ccting/x.ts".into(), Ignored),
        (".codegraph/x.ts".into(), Ignored),
        ("src/a.rs".into(), Indexed),
    ]);
}

#[cfg(unix)]
#[test]
fn walk_root_follows_file_and_directory_symlinks() {
    use std::os::unix::fs::symlink;

    let tree = TempDir::new("would-index-walk-symlinks");
    let outside = TempDir::new("would-index-walk-symlink-targets");
    write(&outside.path, "dir/a.rs", "x");
    write(&outside.path, "b.rs", "x");
    symlink(outside.path.join("dir"), tree.path.join("linkdir")).unwrap();
    symlink(outside.path.join("b.rs"), tree.path.join("link.rs")).unwrap();
    check(&tree.path, &ScanConfig::default(), &[
        ("linkdir/a.rs".into(), Indexed),
        ("link.rs".into(), Indexed),
    ]);
}

#[cfg(unix)]
#[test]
fn git_root_lists_tracked_symlinks_without_descending() {
    use std::os::unix::fs::symlink;

    let tree = TempDir::new("would-index-git-symlinks");
    let outside = TempDir::new("would-index-git-symlink-targets");
    write(&outside.path, "dir/a.rs", "x");
    write(&outside.path, "b.rs", "x");
    git(&tree.path, &["init", "-q"]);
    symlink(outside.path.join("dir"), tree.path.join("linkdir")).unwrap();
    symlink(outside.path.join("b.rs"), tree.path.join("link.rs")).unwrap();
    git(&tree.path, &["add", "linkdir", "link.rs"]);
    git(&tree.path, &["commit", "-qm", "symlinks"]);
    check(&tree.path, &ScanConfig::default(), &[
        ("linkdir/a.rs".into(), Ignored),
        ("link.rs".into(), Indexed),
    ]);
}

#[cfg(unix)]
#[test]
fn git_root_lists_tracked_paths_missing_from_disk() {
    use std::os::unix::fs::symlink;

    let tree = TempDir::new("would-index-git-metadata");
    let outside = TempDir::new("would-index-git-metadata-targets");
    let root = &tree.path;
    write(root, "gone.ts", "x");
    write(root, "skipped.ts", "x");
    fs::create_dir(outside.path.join("dir")).unwrap();
    symlink(outside.path.join("missing"), root.join("dangling.ts")).unwrap();
    symlink(outside.path.join("dir"), root.join("dirlink.ts")).unwrap();
    git(root, &["init", "-q"]);
    git(root, &["add", "gone.ts", "skipped.ts", "dangling.ts", "dirlink.ts"]);
    git(root, &["commit", "-qm", "tracked paths"]);
    git(root, &["update-index", "--skip-worktree", "skipped.ts"]);
    fs::remove_file(root.join("gone.ts")).unwrap();
    fs::remove_file(root.join("skipped.ts")).unwrap();
    check(root, &ScanConfig::default(), &[
        ("gone.ts".into(), Indexed),
        ("dangling.ts".into(), Indexed),
        ("dirlink.ts".into(), Indexed),
        ("skipped.ts".into(), Missing),
    ]);
}

#[cfg(unix)]
#[test]
fn walk_root_answers_missing_paths_and_folder_links_from_disk() {
    use std::os::unix::fs::symlink;

    let tree = TempDir::new("would-index-walk-metadata");
    let outside = TempDir::new("would-index-walk-metadata-targets");
    let root = &tree.path;
    fs::create_dir(outside.path.join("dir")).unwrap();
    symlink(outside.path.join("missing"), root.join("dangling.ts")).unwrap();
    symlink(outside.path.join("dir"), root.join("dirlink.ts")).unwrap();
    check(root, &ScanConfig::default(), &[
        ("gone.ts".into(), Missing),
        ("dangling.ts".into(), Missing),
        ("dirlink.ts".into(), NotAFile),
    ]);
}

#[test]
fn embedded_repos_follow_their_own_ignore_and_opt_in() {
    let tree = TempDir::new("would-index-embedded");
    let root = &tree.path;
    git(root, &["init", "-q"]);
    write(root, "embedded/src/real.ts", "x");
    write(root, "embedded/src/generated.ts", "x");
    write(root, "embedded/.gitignore", "src/generated.ts\n");
    git(&root.join("embedded"), &["init", "-q"]);
    check(root, &ScanConfig::default(), &[
        ("embedded/src/generated.ts".into(), Ignored),
        ("embedded/src/real.ts".into(), Indexed),
    ]);

    let opted = TempDir::new("would-index-embedded-opted");
    let root = &opted.path;
    git(root, &["init", "-q"]);
    write(root, "benchmark/repos/ref/ref.ts", "x");
    git(&root.join("benchmark/repos/ref"), &["init", "-q"]);
    git(&root.join("benchmark/repos/ref"), &["add", "ref.ts"]);
    git(&root.join("benchmark/repos/ref"), &["commit", "-qm", "embedded"]);
    git(root, &["add", "benchmark/repos/ref"]);
    write(root, ".gitignore", "benchmark/repos/\n");
    git(root, &["add", ".gitignore"]);
    git(root, &["commit", "-qm", "gitlink"]);
    check(root, &ScanConfig::default(), &[("benchmark/repos/ref/ref.ts".into(), Ignored)]);
    let config = ScanConfig { include_ignored: vec!["benchmark/repos/".into()], ..Default::default() };
    check(root, &config, &[("benchmark/repos/ref/ref.ts".into(), Indexed)]);

    let walk = TempDir::new("would-index-embedded-walk");
    let root = &walk.path;
    write(root, "embedded/src/real.ts", "x");
    write(root, "embedded/src/generated.ts", "x");
    write(root, "embedded/.gitignore", "src/generated.ts\n");
    git(&root.join("embedded"), &["init", "-q"]);
    check(root, &ScanConfig::default(), &[
        ("embedded/src/generated.ts".into(), Ignored),
        ("embedded/src/real.ts".into(), Indexed),
    ]);
}

#[cfg(unix)]
#[test]
fn symlinked_root_aliases_resolve_paths_with_missing_parents() {
    use std::os::unix::fs::symlink;

    let tree = TempDir::new("would-index-canonical-root");
    let aliases = TempDir::new("would-index-root-alias");
    let outside = TempDir::new("would-index-root-alias-targets");
    let canonical = tree.path.canonicalize().unwrap();
    let alias = aliases.path.join("alias");
    write(&canonical, "a.rs", "x");
    write(&outside.path, "b.rs", "x");
    write(&outside.path, "dir/a.rs", "x");
    symlink(&canonical, &alias).unwrap();
    symlink(outside.path.join("b.rs"), canonical.join("link.rs")).unwrap();
    symlink(outside.path.join("dir"), canonical.join("linkdir")).unwrap();
    let config = ScanConfig::default();
    for root in [&canonical, &alias] {
        let scanned = scan_directory_with_options(root, &config, None, None);
        for path in ["link.rs", "linkdir/a.rs"] {
            assert!(scanned.iter().any(|entry| entry == path), "{path} missing from scan: {scanned:?}");
        }
    }
    let rows = [
        ("existing via alias", &canonical, alias.join("a.rs")),
        ("missing via alias", &canonical, alias.join("missing_dir/a.rs")),
        ("missing via canonical", &alias, canonical.join("missing_dir/a.rs")),
        ("file via alias", &canonical, alias.join("link.rs")),
        ("file via canonical", &alias, canonical.join("link.rs")),
        ("directory via alias", &canonical, alias.join("linkdir/a.rs")),
        ("directory via canonical", &alias, canonical.join("linkdir/a.rs")),
    ];
    let actual: Vec<_> = rows.iter().map(|(name, root, path)| {
        (
            *name,
            would_index(root, path, &config),
            would_index_all(root, std::slice::from_ref(path), &config),
        )
    }).collect();
    assert_eq!(actual, vec![
        ("existing via alias", Indexed, vec![Indexed]),
        ("missing via alias", Missing, vec![Missing]),
        ("missing via canonical", Missing, vec![Missing]),
        ("file via alias", Indexed, vec![Indexed]),
        ("file via canonical", Indexed, vec![Indexed]),
        ("directory via alias", Indexed, vec![Indexed]),
        ("directory via canonical", Indexed, vec![Indexed]),
    ]);
}

#[test]
fn path_forms_and_canonical_root_aliases_reach_the_same_files() {
    let tree = TempDir::new("would-index-forms");
    let canonical = &tree.path;
    let raw = std::env::temp_dir().join(canonical.file_name().unwrap());
    write(canonical, "a.rs", "x");
    write(canonical, "sub/a.rs", "x");
    write(canonical, "src/a.rs", "x");
    write(canonical, "probe.rs", "x");
    if fs::metadata(canonical.join("PROBE.RS")).is_ok() {
        check(canonical, &ScanConfig::default(), &[("SRC/A.RS".into(), Indexed)]);
    }
    check(canonical, &ScanConfig::default(), &[
        ("a.rs".into(), Indexed),
        ("./a.rs".into(), Indexed),
        ("sub\\a.rs".into(), Indexed),
    ]);
    check(&raw, &ScanConfig::default(), &[
        ("a.rs".into(), Indexed),
        (canonical.join("a.rs"), Indexed),
    ]);
}
