//! Temporary checkouts with a fixed Git identity and isolated configuration.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub use super::test_support::TempDir;

/// Runs git in `cwd` with a fixed identity and no signing, so a commit never depends on the developer's config.
/// Git runs cut off from the global and system config and the XDG config home, and the repository-redirecting
/// variables are removed so an inherited GIT_DIR cannot point it elsewhere. A repository it inits gets a repo-local
/// `core.excludesFile` naming an empty file in its git dir, so the machine's excludes file is shielded from every git
/// that reads the repo, the product's own git children included (they inherit the test process's environment, not
/// this one).
pub fn git(cwd: &Path, args: &[&str]) {
    let status = shielded_git(cwd)
        .args(args)
        .stdout(Stdio::null())
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?} failed in {}", cwd.display());
    if args.first() == Some(&"init") {
        shield_excludes(&init_target(cwd, &args[1..]));
    }
}

/// A git command in `cwd` with the fixed identity, no global or system config, no XDG config home and no
/// redirecting variables.
fn shielded_git(cwd: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .current_dir(cwd)
        .env(
            "GIT_CONFIG_GLOBAL",
            "/nonexistent/tessera-test-repo-gitconfig",
        )
        .env("GIT_CONFIG_NOSYSTEM", "1")
        // git reads `$XDG_CONFIG_HOME/git/ignore` as the excludes file when core.excludesFile is unset.
        .env("XDG_CONFIG_HOME", "/nonexistent/tessera-test-repo-xdg")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    command
}

/// The directory a `git init` with these arguments (after `init`) creates the repository in: its directory
/// argument resolved against `cwd`, else `cwd`. The options that take a separate value are skipped with it.
fn init_target(cwd: &Path, init_args: &[&str]) -> PathBuf {
    let mut rest = init_args.iter();
    while let Some(arg) = rest.next() {
        match *arg {
            "-b" | "--initial-branch" | "--template" | "--separate-git-dir" | "--object-format"
            | "--ref-format" => {
                rest.next();
            }
            flag if flag.starts_with('-') => {}
            dir => return cwd.join(dir),
        }
    }
    cwd.to_path_buf()
}

/// Sets the repo-local `core.excludesFile` of the repository at `repo` to an empty file in its git dir. A repo-local
/// key outranks the global one, which the git children of the code under test still read.
fn shield_excludes(repo: &Path) {
    let output = shielded_git(repo)
        .args(["rev-parse", "--absolute-git-dir"])
        .output()
        .expect("git runs");
    assert!(output.status.success(), "no git dir at {}", repo.display());
    let git_dir = PathBuf::from(
        String::from_utf8(output.stdout)
            .expect("utf-8 git dir")
            .trim(),
    );
    let excludes = git_dir.join("test-repo-excludes");
    std::fs::write(&excludes, "").expect("write excludes file");
    git(
        repo,
        &[
            "config",
            "core.excludesFile",
            excludes.to_str().expect("utf-8 path"),
        ],
    );
}

/// A git repository at `dir` with one commit holding `src/deep/sub/leaf.ts` and `README.md`, and a repo-local
/// `core.excludesFile` naming an empty file in its git dir (see [`git`]).
pub fn init_repo(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir.join("src/deep/sub")).expect("mkdir");
    std::fs::write(dir.join("README.md"), "# fixture\n").expect("write");
    std::fs::write(dir.join("src/deep/sub/leaf.ts"), "export const leaf = 1;\n").expect("write");
    git(dir, &["init", "-q"]);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "init"]);
    dir.to_path_buf()
}

/// A linked worktree of `repo` at `at`, on a new branch named after the directory.
pub fn add_worktree(repo: &Path, at: &Path) {
    let branch = at
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("wt")
        .to_string();
    git(
        repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            &branch,
            at.to_str().expect("utf-8 path"),
        ],
    );
}

/// `git <args>` in `cwd`, its stdout trimmed; panics when git fails.
pub fn git_out(cwd: &Path, args: &[&str]) -> String {
    let out = shielded_git(cwd).args(args).output().expect("git runs");
    assert!(out.status.success(), "git {args:?} failed in {}", cwd.display());
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Stages everything in `repo`, commits it as `message`, and returns the new revision id.
pub fn commit_all(repo: &Path, message: &str) -> String {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "-m", message]);
    git_out(repo, &["rev-parse", "HEAD"])
}
