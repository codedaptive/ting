//! Throwaway trees and git repos for the discovery tests, built per test under the system temp folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Once;

use ::source_files::scan_directory;
use ::source_model::ScanConfig;
use ::shared::test_support::TempDir;

static GIT_ENV: Once = Once::new();

/// A temp folder removed on drop.
pub struct TempTree {
    pub root: PathBuf,
    // Keep the canonical root alive until the fixture drops, including during unwinding.
    _owner: TempDir,
}

/// A fresh empty folder with a canonical path, so it matches paths reported by git.
/// Once per process, points git's global config at the null device and disables system config, so settings
/// from those files do not affect the fixtures.
pub fn temp_tree(name: &str) -> TempTree {
    GIT_ENV.call_once(|| {
        // The null device stays valid when fixtures overlap or unwind, without allocating a config file.
        std::env::set_var("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" });
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    });
    let owner = TempDir::new(&format!("discovery-{name}"));
    TempTree { root: owner.path.clone(), _owner: owner }
}

/// Writes `body` to `root/rel`, creating its folders.
pub fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// Runs git in `cwd` with a test identity and local-path submodules allowed; panics when it fails.
pub fn git(cwd: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.email=t@t", "-c", "user.name=t", "-c", "protocol.file.allow=always", "-c", "init.defaultBranch=main"])
        .args(args)
        .current_dir(cwd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} in {}", cwd.display());
}

/// `git init`, add everything, commit (empty allowed): the fork tests' `makeRepo`.
pub fn make_repo(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "init", "--allow-empty"]);
}

/// `scan_directory` with `config`, sorted.
pub fn scan(root: &Path, config: &ScanConfig) -> Vec<String> {
    let mut files = scan_directory(root, config);
    files.sort();
    files
}

/// A config with only `include_ignored`.
pub fn include_ignored(patterns: &[&str]) -> ScanConfig {
    ScanConfig { include_ignored: patterns.iter().map(|p| p.to_string()).collect(), ..Default::default() }
}

use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn a_peer_unwinding_leaves_the_surviving_fixture_and_its_scan_intact() {
    let survivor = temp_tree("survivor");
    write(&survivor.root, "app.ts", "export const app = 1;");
    make_repo(&survivor.root);
    let mut peer_root = None;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let peer = temp_tree("peer");
        peer_root = Some(peer.root.clone());
        write(&peer.root, "peer.ts", "export {};");
        panic!("the peer fails while holding its fixture");
    }));
    assert!(outcome.is_err());
    let peer_root = peer_root.expect("the peer took its fixture before it panicked");
    assert!(!peer_root.exists(), "{} survived the peer's unwind", peer_root.display());
    assert_eq!(scan(&survivor.root, &ScanConfig::default()), ["app.ts"]);
}

/// Check out the upstream commit from a shared local object store.
/// Git's clone transport would launch a shell even for these local fixtures.
pub fn local_checkout(upstream: &Path, checkout: &Path, git_dir: &Path) {
    fs::create_dir_all(checkout).unwrap();
    if git_dir == checkout.join(".git") {
        git(checkout, &["init", "-q"]);
    } else {
        fs::create_dir_all(git_dir.parent().unwrap()).unwrap();
        git(checkout, &["init", "-q", "--separate-git-dir", git_dir.to_str().unwrap()]);
        git(checkout, &["config", "core.worktree", checkout.to_str().unwrap()]);
    }
    let objects = upstream.join(".git/objects");
    write(git_dir, "objects/info/alternates", &format!("{}\n", objects.display()));
    let head = fs::read_to_string(upstream.join(".git/refs/heads/main")).unwrap();
    git(checkout, &["reset", "--hard", "-q", head.trim()]);
}

/// Install a checked-out submodule, including its gitlink and local registration.
pub fn add_submodule(root: &Path, upstream: &Path, rel: &str) {
    let modules = root.join(".git/modules").join(rel);
    let checkout = root.join(rel);
    local_checkout(upstream, &checkout, &modules);
    let url = upstream.to_str().unwrap();
    git(root, &["config", "-f", ".gitmodules", &format!("submodule.{rel}.path"), rel]);
    git(root, &["config", "-f", ".gitmodules", &format!("submodule.{rel}.url"), url]);
    git(root, &["config", &format!("submodule.{rel}.url"), url]);
    git(root, &["config", &format!("submodule.{rel}.active"), "true"]);
    git(root, &["add", ".gitmodules", rel]);
}
