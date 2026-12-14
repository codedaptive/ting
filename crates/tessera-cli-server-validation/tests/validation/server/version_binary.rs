//! The binary's version spellings end to end, ported from the fork's `__tests__/cli-version.test.ts` at 4fdda779:
//! `version`, `-v`, `-version`, `--version` and `-V` print the package version and build commit; the
//! four flag spellings ignore what follows them (`src/bin/codegraph.ts:170-173`, commander's `.version()` at
//! :225); and `index -v` reads `-v` as the subcommand's verbose flag, not the version (test lines 58-79). The
//! fork's `--help` and `help` cases (test lines 41-56) belong to another work order.

use crate::process_slot::process_slot;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A fresh temp dir outside any git repository, unique per test, removed on drop.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let raw = std::env::temp_dir().join(format!(
            "ccting-cli-version-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&raw).unwrap();
        Self(std::fs::canonicalize(raw).unwrap())
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        crate::process::stop(&self.0.join("state"), std::time::UNIX_EPOCH);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs the binary with `args`, its state dir inside `dir`, `CCTING_NO_DAEMON` unset (set, it adds a stderr
/// line, server spec rule 42) and no colour.
fn run(dir: &TempDir, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
        .args(args)
        .current_dir(&dir.0)
        .stdin(Stdio::null())
        .env("HOME", &dir.0)
        .env("XDG_STATE_HOME", dir.0.join("xdg-state"))
        .env("XDG_CONFIG_HOME", dir.0.join("xdg-config"))
        .env("XDG_CACHE_HOME", dir.0.join("xdg-cache"))
        .env("XDG_DATA_HOME", dir.0.join("xdg-data"))
        .env("XDG_RUNTIME_DIR", dir.0.join("xdg-runtime"))
        .env("CCTING_STATE_DIR", dir.0.join("state"))
        .env_remove("CCTING_NO_DAEMON")
        .env("NO_COLOR", "1")
        .env_remove("CCTING_DIR")
        .output()
        .unwrap()
}

/// Asserts the version and build commit, an empty stderr, and exit 0.
fn assert_prints_version(dir: &TempDir, args: &[&str]) {
    let out = run(dir, args);
    let stdout = String::from_utf8(out.stdout).unwrap();
    let prefix = format!("{} (", env!("CARGO_PKG_VERSION"));
    assert!(stdout.starts_with(&prefix) && stdout.ends_with(")\n"), "{args:?}: {stdout:?}");
    let commit = &stdout[prefix.len()..stdout.len() - 2];
    assert!(commit == "unknown" || (commit.len() == 12 && commit.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))), "{args:?}: {commit}");
    // The binary is built from this checkout, so its commit must be HEAD's; a git that cannot say fails the test
    // rather than letting a build stamped `unknown` pass.
    let git = Command::new("git")
        .args(["rev-parse", "--short=12", "HEAD"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("HOME", &dir.0)
        .env("XDG_CONFIG_HOME", dir.0.join("xdg-config"))
        .env("XDG_CACHE_HOME", dir.0.join("xdg-cache"))
        .env("XDG_DATA_HOME", dir.0.join("xdg-data"))
        .env("XDG_RUNTIME_DIR", dir.0.join("xdg-runtime"))
        .env("XDG_STATE_HOME", dir.0.join("xdg-state"))
        .output()
        .expect("git rev-parse could not be run");
    assert!(git.status.success(), "git rev-parse --short=12 HEAD failed: {}", String::from_utf8_lossy(&git.stderr));
    assert_eq!(commit, String::from_utf8(git.stdout).unwrap().trim(), "{args:?}");
    assert_eq!(String::from_utf8_lossy(&out.stderr), "", "{args:?}: stderr");
    assert_eq!(out.status.code(), Some(0), "{args:?}: exit code");
}

/// Every spelling prints the package version and build commit.
pub(crate) fn validation_every_version_spelling_prints_the_package_version_and_commit() {
    let _slot = process_slot(false);
    let dir = TempDir::new();
    for spelling in ["version", "-v", "-version", "--version", "-V"] {
        assert_prints_version(&dir, &[spelling]);
    }
}

/// Fork codegraph.ts:170-173 and commander's `.version()` (:225): a version flag ignores the arguments after it.
pub(crate) fn validation_version_flags_ignore_trailing_arguments() {
    let _slot = process_slot(false);
    let dir = TempDir::new();
    for flag in ["-v", "-version", "--version", "-V"] {
        for trailing in [&["extra"][..], &["--bogus"], &["-h"], &["extra", "--bogus", "-h"]] {
            let args: Vec<&str> = std::iter::once(flag).chain(trailing.iter().copied()).collect();
            assert_prints_version(&dir, &args);
        }
    }
}

/// Fork test lines 58-79: a trailing `-v` is `index`'s verbose flag, so the command reaches "not initialized".
pub(crate) fn validation_index_trailing_v_is_verbose_not_the_version() {
    let _slot = process_slot(false);
    let dir = TempDir::new();
    let target = TempDir::new();
    let out = run(&dir, &["index", "-v", target.0.to_str().unwrap()]);
    let combined = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_ne!(combined.trim(), env!("CARGO_PKG_VERSION"), "{combined}");
    assert!(combined.contains("not initialized"), "{combined}");
}
