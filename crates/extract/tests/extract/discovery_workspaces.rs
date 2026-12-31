// codechi:test rit
//! Multi-repo workspaces and the `.gitignore`-respect default: the fork's `__tests__/multi-repo-workspace.test.ts`.

use std::path::Path;

use ::source_files::build_scope_ignore;
use ::source_files::discover_embedded_repo_roots;
use ::source_files::find_unindexed_ignored_repos;
use ::source_files::include_ignored_pattern_for;
use ::source_files::ScanConfig;

use crate::discovery_support::{git, include_ignored, make_repo, scan, temp_tree, write};

fn repos(ws: &Path, dirs: &[&str]) {
    for dir in dirs {
        write(ws, &format!("{dir}/src/x.ts"), "x");
        make_repo(&ws.join(dir));
    }
}

#[test]
fn a_gitignored_folder_of_clones_stays_out_by_default() {
    let t = temp_tree("ws-default");
    repos(&t.root, &[".repos/lib-a", "resource/ref"]);
    write(&t.root, ".gitignore", "/.repos/\n/resource/\n");
    write(&t.root, "app.ts", "x");
    make_repo(&t.root);
    let none = ScanConfig::default();
    assert_eq!(scan(&t.root, &none), ["app.ts"]);
    assert!(discover_embedded_repo_roots(&t.root, &none).is_empty());
    let scope = build_scope_ignore(&t.root, &none, None);
    assert!(scope.ignores("resource/") && scope.ignores("resource/ref/src/x.ts"));
    let mut hinted = find_unindexed_ignored_repos(&t.root, &none);
    hinted.sort();
    assert_eq!(hinted, [".repos/lib-a/", "resource/ref/"]);
    assert_eq!(include_ignored_pattern_for(&hinted[0]), "/.repos/lib-a/");
}

#[test]
fn include_ignored_opts_in_a_folder_or_single_child_repos() {
    let t = temp_tree("ws-optin");
    repos(&t.root, &["packages/proj-a", "repos/a", "repos/b", "scratch/throwaway"]);
    write(&t.root, ".gitignore", "/packages/\n/repos/\n/scratch/\n");
    write(&t.root, "tools.ts", "x");
    make_repo(&t.root);
    let config = include_ignored(&["packages/", "repos/a/"]);
    assert_eq!(scan(&t.root, &config), ["packages/proj-a/src/x.ts", "repos/a/src/x.ts", "tools.ts"]);
    let mut roots = discover_embedded_repo_roots(&t.root, &config);
    roots.sort();
    assert_eq!(roots, ["packages/proj-a/", "repos/a/"]);
    let mut hinted = find_unindexed_ignored_repos(&t.root, &config);
    hinted.sort();
    assert_eq!(hinted, ["repos/b/", "scratch/throwaway/"]);
}

#[test]
fn opted_in_repos_answer_to_their_own_rules_and_node_modules_never_comes_back() {
    let t = temp_tree("ws-scope");
    write(&t.root, "packages/proj-a/src/auth.ts", "x");
    write(&t.root, "packages/proj-a/.gitignore", "build/\n");
    make_repo(&t.root.join("packages/proj-a"));
    write(&t.root, "packages/proj-a/node_modules/inner/src/evil2.ts", "x");
    make_repo(&t.root.join("packages/proj-a/node_modules/inner"));
    write(&t.root, "node_modules/git-dep/src/evil.ts", "x");
    make_repo(&t.root.join("node_modules/git-dep"));
    write(&t.root, ".gitignore", "/packages/\nnode_modules\n");
    make_repo(&t.root);
    let config = include_ignored(&["packages/"]);
    assert_eq!(scan(&t.root, &config), ["packages/proj-a/src/auth.ts"]);
    let scope = build_scope_ignore(&t.root, &config, None);
    assert!(!scope.ignores("packages/proj-a/src/auth.ts"));
    assert!(scope.ignores("packages/proj-a/build/out.ts"));
    assert!(scope.ignores("packages/stray.ts"));
    assert!(!scope.ignores("packages/"));
    assert!(scope.ignores("node_modules/dep/index.ts"));
    assert!(!scope.ignores("src/app.ts"));
}

#[test]
fn untracked_clones_index_by_default_and_worktrees_never_do() {
    let t = temp_tree("ws-worktrees");
    write(&t.root, "src/app.ts", "x");
    write(&t.root, ".gitignore", ".claude/\nvendored/\n");
    make_repo(&t.root);
    git(&t.root, &["worktree", "add", "-q", ".claude/worktrees/feature", "-b", "feature"]);
    write(&t.root, "vendored/lib.ts", "x");
    make_repo(&t.root.join("vendored"));
    write(&t.root, "vendor-src/lib/src/util.ts", "x");
    git(&t.root.join("vendor-src/lib"), &["init", "-q"]);
    let config = include_ignored(&[".claude/", "vendored/"]);
    assert_eq!(scan(&t.root, &config), ["src/app.ts", "vendor-src/lib/src/util.ts", "vendored/lib.ts"]);
}

#[test]
fn a_submodule_worktree_is_skipped_and_the_submodule_kept() {
    let t = temp_tree("ws-subwt");
    let (up, ws) = (t.root.join("upstream"), t.root.join("ws"));
    write(&up, "lib.ts", "x");
    make_repo(&up);
    write(&ws, "src/app.ts", "x");
    write(&ws, ".gitignore", ".worktrees/\n");
    git(&t.root, &["init", "-q", "ws"]);
    git(&ws, &["submodule", "add", "-q", &up.to_string_lossy(), "common"]);
    git(&ws, &["commit", "-qm", "add submodule"]);
    git(&ws.join("common"), &["worktree", "add", "-q", "../.worktrees/common-feature", "-b", "feature"]);
    assert_eq!(scan(&ws, &include_ignored(&[".worktrees/"])), ["common/lib.ts", "src/app.ts"]);
}

#[test]
fn a_plain_folder_of_repos_is_walked_and_the_search_depth_is_capped() {
    let t = temp_tree("ws-plain");
    write(&t.root, "plain/proj-a/src/auth.ts", "x");
    write(&t.root, "plain/proj-a/build/out.ts", "x");
    write(&t.root, "plain/proj-a/.gitignore", "build/\n");
    write(&t.root, "plain/proj-b/src/billing.ts", "x");
    make_repo(&t.root.join("plain/proj-a"));
    make_repo(&t.root.join("plain/proj-b"));
    assert_eq!(scan(&t.root.join("plain"), &ScanConfig::default()), ["proj-a/src/auth.ts", "proj-b/src/billing.ts"]);
    let ws = t.root.join("deep");
    repos(&ws, &["pkgs/a/b/c/d/e"]);
    write(&ws, "main.ts", "x");
    write(&ws, ".gitignore", "/pkgs/\n");
    make_repo(&ws);
    assert_eq!(scan(&ws, &include_ignored(&["pkgs/"])), ["main.ts"]);
}

#[test]
fn a_root_its_enclosing_repo_ignores_is_walked() {
    let t = temp_tree("ws-936");
    write(&t.root, "child/src/a.ts", "x");
    write(&t.root, ".gitignore", "/child/\n");
    make_repo(&t.root);
    let child = t.root.join("child");
    let scope = build_scope_ignore(&child, &ScanConfig::default(), None);
    assert!(!scope.ignores("src/a.ts"));
    assert!(discover_embedded_repo_roots(&child, &ScanConfig::default()).is_empty());
    assert_eq!(scan(&child, &ScanConfig::default()), ["src/a.ts"]);
}
