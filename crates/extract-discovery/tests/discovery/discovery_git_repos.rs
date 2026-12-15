//! Discovery through git across repo boundaries: the fork's `Git Submodules`, `Nested gitlink repos (#1031, #1033)`
//! and `Nested non-submodule git repos` cases in `__tests__/extraction.test.ts`.

use std::path::Path;

use ::source_files::build_scope_ignore;
use ::source_files_git::discover_embedded_repo_roots;
use ::shared_model::ScanConfig;

use crate::discovery_support::{git, include_ignored, make_repo, scan, temp_tree, write};

/// A repo at `dir` with one committed `<base>.ts`: the fork tests' gitlink `makeRepo`.
fn repo_with(dir: &Path, base: &str) {
    write(dir, &format!("{base}.ts"), &format!("export const {base} = 1;"));
    make_repo(dir);
}

#[test]
fn a_bare_gitlink_is_indexed_recursively_beside_an_active_submodule() {
    let t = temp_tree("gitlink");
    let root = t.root.join("root");
    repo_with(&t.root.join("_lib"), "lib");
    repo_with(&root, "app");
    repo_with(&root.join("embedded"), "inner");
    repo_with(&root.join("embedded/deep"), "deep");
    git(&root, &["add", "embedded"]);
    git(&root, &["commit", "-qm", "gitlink"]);
    crate::discovery_support::add_submodule(&root, &t.root.join("_lib"), "libs/lib");
    repo_with(&root.join("external/tool"), "tool");
    git(&root, &["add", "external/tool"]);
    git(&root, &["commit", "-qm", "more"]);
    let files = scan(&root, &ScanConfig::default());
    for expected in ["app.ts", "embedded/inner.ts", "embedded/deep/deep.ts", "libs/lib/lib.ts", "external/tool/tool.ts"] {
        assert!(files.contains(&expected.to_string()), "{expected} in {files:?}");
    }
}

#[test]
fn a_gitlink_in_a_default_ignored_or_gitignored_place_stays_out_unless_opted_in() {
    let t = temp_tree("gitlink-scope");
    let root = t.root.join("root");
    repo_with(&root, "app");
    repo_with(&root.join("vendor/pkg"), "dep");
    repo_with(&root.join("benchmark/repos/ref"), "ref");
    git(&root, &["add", "vendor/pkg", "benchmark/repos/ref"]);
    write(&root, ".gitignore", "benchmark/repos/\n");
    git(&root, &["add", ".gitignore"]);
    git(&root, &["commit", "-qm", "gitlinks"]);
    assert_eq!(scan(&root, &ScanConfig::default()), ["app.ts"]);
    assert!(discover_embedded_repo_roots(&root, &ScanConfig::default()).is_empty());
    let scope = build_scope_ignore(&root, &ScanConfig::default(), None);
    assert!(scope.ignores("benchmark/repos/") && scope.ignores("benchmark/repos/ref/ref.ts"));
    let opted = include_ignored(&["benchmark/repos/"]);
    assert_eq!(scan(&root, &opted), ["app.ts", "benchmark/repos/ref/ref.ts"]);
    assert!(discover_embedded_repo_roots(&root, &opted).contains(&"benchmark/repos/ref/".to_string()));
}

#[test]
fn an_uninitialized_submodule_is_left_alone() {
    let t = temp_tree("uninit");
    repo_with(&t.root.join("_lib"), "lib");
    repo_with(&t.root.join("super"), "app");
    crate::discovery_support::add_submodule(&t.root.join("super"), &t.root.join("_lib"), "libs/lib");
    git(&t.root.join("super"), &["commit", "-qm", "add submodule"]);
    let clone = t.root.join("clone");
    crate::discovery_support::local_checkout(&t.root.join("super"), &clone, &clone.join(".git"));
    assert_eq!(scan(&t.root.join("clone"), &ScanConfig::default()), ["app.ts"]);
}

#[test]
fn embedded_clones_are_indexed_under_their_own_gitignore() {
    let t = temp_tree("embedded");
    let root = t.root.join("root");
    write(&root, "CMakeLists.txt", "cmake_minimum_required(VERSION 3.10)\n");
    git(&t.root, &["init", "-q", "root"]);
    write(&root, "sub_repo1/src/one.ts", "x");
    make_repo(&root.join("sub_repo1"));
    write(&root, "sub_repo2/src/two.ts", "x");
    git(&root.join("sub_repo2"), &["init", "-q"]);
    write(&root, "sub_repo3/.gitignore", "src/generated.ts\n");
    write(&root, "sub_repo3/src/real.ts", "x");
    write(&root, "sub_repo3/src/generated.ts", "x");
    git(&root.join("sub_repo3"), &["init", "-q"]);
    assert_eq!(
        scan(&root, &ScanConfig::default()),
        ["sub_repo1/src/one.ts", "sub_repo2/src/two.ts", "sub_repo3/src/real.ts"]
    );
}
