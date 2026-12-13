use super::*;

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
    check(
        root,
        &ScanConfig::default(),
        &[
            ("gone.ts".into(), Indexed),
            ("dangling.ts".into(), Indexed),
            ("dirlink.ts".into(), Indexed),
            ("skipped.ts".into(), Missing),
        ],
    );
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
    check(
        root,
        &ScanConfig::default(),
        &[
            ("embedded/src/generated.ts".into(), Ignored),
            ("embedded/src/real.ts".into(), Indexed),
        ],
    );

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
    check(
        root,
        &ScanConfig::default(),
        &[("benchmark/repos/ref/ref.ts".into(), Ignored)],
    );
    let config = ScanConfig {
        include_ignored: vec!["benchmark/repos/".into()],
        ..Default::default()
    };
    check(root, &config, &[("benchmark/repos/ref/ref.ts".into(), Indexed)]);

    let walk = TempDir::new("would-index-embedded-walk");
    let root = &walk.path;
    write(root, "embedded/src/real.ts", "x");
    write(root, "embedded/src/generated.ts", "x");
    write(root, "embedded/.gitignore", "src/generated.ts\n");
    git(&root.join("embedded"), &["init", "-q"]);
    check(
        root,
        &ScanConfig::default(),
        &[
            ("embedded/src/generated.ts".into(), Ignored),
            ("embedded/src/real.ts".into(), Indexed),
        ],
    );
}
