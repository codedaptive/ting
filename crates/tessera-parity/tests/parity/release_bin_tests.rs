//! Counted runs refuse a TESSERA_BIN that is not a release build (parity-counted-run-hygiene U2, 6dfdbd46;
//! require_release_bin in bin/lib.sh): with PARITY_BURNDOWN set, `run-harness.sh tessera` and `compare.sh` exit 3
//! before anything is made, for a shell-script fake, an unstripped binary (this test binary, built with its local
//! symbols) and an unset TESSERA_BIN; `lang-harness.sh tessera` does the same with no switch; the fork side is never
//! gated; a copy of the system's stripped `/usr/bin/true` passes all three.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::cleanup::{base_env, build_sandbox, run_sh, set_var, ShRun, FORK_COMMIT};
use crate::test_dir::TestDir;

const REFUSAL: &str = "a counted run needs a release TESSERA_BIN";

/// The sandbox and its environment, with PARITY_BURNDOWN set when `counted` and TESSERA_BIN set to `bin` when given.
fn sandbox(root: &Path, counted: bool, bin: Option<&Path>) -> Vec<(String, String)> {
    let commit = build_sandbox(root, &[]);
    fs::create_dir_all(root.join("work/fork")).unwrap();
    fs::write(root.join("work/fork/.parity-built"), FORK_COMMIT).unwrap();
    let mut env = base_env(root, &commit);
    if counted {
        set_var(&mut env, "PARITY_BURNDOWN", &root.join("burndown.tsv").display().to_string());
        set_var(&mut env, "TESSERA_COMMIT", "0000000");
    }
    if let Some(bin) = bin {
        set_var(&mut env, "TESSERA_BIN", &bin.display().to_string());
    }
    env
}

fn script(root: &Path, name: &str, args: &[&str], env: &[(String, String)]) -> ShRun {
    run_sh(&root.join("crates/tessera-parity/tests/parity/bin").join(name), args, env)
}

/// A `#!/bin/sh` file that is executable but no binary at all.
fn shell_fake(root: &Path) -> PathBuf {
    let path = root.join("fake-tessera");
    fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// A copy of `/usr/bin/true`, which ships stripped of local symbols.
fn stripped(root: &Path) -> PathBuf {
    let path = root.join("true-copy");
    fs::copy("/usr/bin/true", &path).unwrap();
    path
}

/// The refused cases: a shell-script fake, this unstripped test binary, and no TESSERA_BIN.
fn refused_bins(root: &Path) -> Vec<(&'static str, Option<PathBuf>)> {
    vec![
        ("shell-script fake", Some(shell_fake(root))),
        ("unstripped binary", Some(std::env::current_exe().unwrap())),
        ("unset", None),
    ]
}

fn assert_refused(root: &Path, who: &str, case: &str, out: &ShRun) {
    assert_eq!(out.code, 3, "{who}, {case}: {}{}", out.stdout, out.stderr);
    assert!(out.stderr.contains(&format!("{who}: {REFUSAL}")), "{who}, {case}: {}", out.stderr);
    assert!(out.stderr.contains("target/release/ccting"), "{who}, {case}: {}", out.stderr);
    assert!(!root.join("work/runs").exists(), "{who}, {case}: a run folder was made");
    assert!(!root.join("ccjin.log").exists(), "{who}, {case}: the Rust step ran");
}

fn a_counted_tessera_run_harness_refuses_a_non_release_bin_before_making_a_run() {
    let holder = TestDir::new("release-bins-harness");
    for (case, bin) in refused_bins(&holder.path) {
        let root = TestDir::new("release-run-harness");
        let env = sandbox(&root.path, true, bin.as_deref());
        let out = script(&root.path, "run-harness.sh", &["tessera", "--only-queries"], &env);
        assert_refused(&root.path, "run-harness", case, &out);
    }
}

fn a_counted_compare_refuses_a_non_release_bin_before_comparing() {
    let holder = TestDir::new("release-bins-compare");
    for (case, bin) in refused_bins(&holder.path) {
        let root = TestDir::new("release-compare");
        let env = sandbox(&root.path, true, bin.as_deref());
        let (left, right) = (root.path.join("left"), root.path.join("right"));
        fs::create_dir_all(&left).unwrap();
        fs::create_dir_all(&right).unwrap();
        let out = script(&root.path, "compare.sh", &[left.to_str().unwrap(), right.to_str().unwrap()], &env);
        assert_refused(&root.path, "compare", case, &out);
    }
}

fn lang_harness_tessera_refuses_a_non_release_bin_with_no_switch() {
    let holder = TestDir::new("release-bins-lang");
    for (case, bin) in refused_bins(&holder.path) {
        let root = TestDir::new("release-lang");
        let env = sandbox(&root.path, false, bin.as_deref());
        let out = script(&root.path, "lang-harness.sh", &["tessera"], &env);
        assert_refused(&root.path, "lang-harness", case, &out);
    }
}

fn the_fork_side_is_never_gated() {
    let root = TestDir::new("release-fork");
    let env = sandbox(&root.path, true, None);
    let out = script(&root.path, "run-harness.sh", &["fork", "--only-queries"], &env);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert!(!out.stderr.contains(REFUSAL), "{}", out.stderr);
}

fn a_stripped_binary_passes_all_three_gates() {
    let root = TestDir::new("release-stripped-harness");
    let bin = stripped(&root.path);
    let env = sandbox(&root.path, true, Some(&bin));
    let out = script(&root.path, "run-harness.sh", &["tessera", "--only-queries"], &env);
    assert_eq!(out.code, 0, "run-harness: {}{}", out.stdout, out.stderr);
    assert!(root.path.join("work/runs/tessera").exists(), "run-harness made no run");

    let root = TestDir::new("release-stripped-compare");
    let bin = stripped(&root.path);
    let env = sandbox(&root.path, true, Some(&bin));
    let (left, right) = (root.path.join("left"), root.path.join("right"));
    fs::create_dir_all(&left).unwrap();
    fs::create_dir_all(&right).unwrap();
    let out = script(&root.path, "compare.sh", &[left.to_str().unwrap(), right.to_str().unwrap()], &env);
    assert_eq!(out.code, 0, "compare: {}{}", out.stdout, out.stderr);
    assert_eq!(fs::read_to_string(root.path.join("ccjin.log")).unwrap(), "run --live tessera-parity-compare\n");

    let root = TestDir::new("release-stripped-lang");
    let bin = stripped(&root.path);
    let env = sandbox(&root.path, false, Some(&bin));
    let out = script(&root.path, "lang-harness.sh", &["tessera"], &env);
    assert!(!out.stderr.contains(REFUSAL), "lang-harness: {}", out.stderr);
    assert!(root.path.join("work/runs").exists(), "lang-harness made no run: {}{}", out.stdout, out.stderr);
}

case_table! {
    a_counted_tessera_run_harness_refuses_a_non_release_bin_before_making_a_run,
    a_counted_compare_refuses_a_non_release_bin_before_comparing,
    lang_harness_tessera_refuses_a_non_release_bin_with_no_switch,
    the_fork_side_is_never_gated,
    a_stripped_binary_passes_all_three_gates,
}
