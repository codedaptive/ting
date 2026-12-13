//! Each drive script starts its Rust step as its own ccjin check (jin.toml), so the step leaves a receipt:
//! run-harness.sh runs tessera-parity-normalise, compare.sh tessera-parity-compare, judge-scenarios.sh
//! tessera-parity-scenarios, lang-harness.sh tessera-parity-lang, scorecard-harness.sh tessera-parity-score, and each
//! done script its done check (tessera-parity-done-4, 6, 7, 9, 11, 13, 14 and 15), each with `ccjin run --live`. The
//! sandbox's fake ccjin logs each call to `<root>/ccjin.log`. A command check whose filter matches no test still exits
//! 0, so each script also fails when its step printed no summary line. scorecard-harness.sh needs labels and examples in
//! its sandbox, so its tests are in scorecard_harness_sh_tests.rs. The done scripts start their step through
//! bin/rust-step.sh, which holds their ccjin call, their summary-line guard and their exit rule (0 PASS, 4 a FAIL, 6
//! something NOT RUN, 1 the step broke) and is proven here for each of the eight done check ids, tessera-parity-done-4,
//! 6, 7, 9, 11, 13, 14 and 15. done-4.sh is run here too: with TESSERA_BIN a copy of the stripped /usr/bin/true and a
//! fork with no dist/, its fork runs fail but it still writes its records and runs its step. The other done scripts'
//! drives need a live server, so those scripts are proven by their own runs, not here.
use std::fs;

use crate::cleanup::{base_env, build_sandbox, run_sh, set_var, ShRun, FORK_COMMIT};
use crate::test_dir::TestDir;

// lang-harness.sh's exit when every sample is skipped; its Rust step still runs.
const ALL_SKIPPED_EXIT: i32 = 6;

/// Runs `name` with `args` (`<left>` and `<right>` stand for two empty folders, `<log>` for `<root>/step.log`; an
/// empty string is no argument) in a fresh sandbox, with TESSERA_BIN a copy of the stripped `/usr/bin/true` (done-4.sh
/// refuses anything but a release build) and `extra` set in its environment; the sandbox is returned so its ccjin.log
/// can be read.
fn run_script(name: &str, args: &str, extra: &[(&str, &str)]) -> (TestDir, ShRun) {
    let root = TestDir::new("check-ids");
    let commit = build_sandbox(&root.path, &[]);
    let (left, right) = (root.path.join("left"), root.path.join("right"));
    fs::create_dir_all(&left).unwrap();
    fs::create_dir_all(&right).unwrap();
    fs::create_dir_all(root.path.join("work/fork")).unwrap();
    fs::write(root.path.join("work/fork/.parity-built"), FORK_COMMIT).unwrap();
    let (left, right) = (left.display().to_string(), right.display().to_string());
    let log = root.path.join("step.log").display().to_string();
    let args: Vec<&str> = args
        .split_whitespace()
        .map(|arg| match arg {
            "<left>" => left.as_str(),
            "<right>" => right.as_str(),
            "<log>" => log.as_str(),
            other => other,
        })
        .collect();
    let bin = root.path.join("tessera-true");
    fs::copy("/usr/bin/true", &bin).unwrap();
    let mut env = base_env(&root.path, &commit);
    set_var(&mut env, "TESSERA_BIN", &bin.display().to_string());
    for (key, value) in extra {
        set_var(&mut env, key, value);
    }
    let out = run_sh(&root.path.join("crates/tessera-parity/tests/parity/bin").join(name), &args, &env);
    (root, out)
}

fn each_drive_script_runs_its_rust_step_as_its_own_ccjin_check() {
    // (script, its arguments, its exit, the call the fake ccjin must log). The sandbox's LANG_TEST_DIR names a folder
    // that does not exist, so lang-harness.sh fork skips every sample and exits 6.
    let cases = [
        ("run-harness.sh", "tessera --only-queries", 0, "run --live tessera-parity-normalise\n"),
        ("compare.sh", "<left> <right>", 0, "run --live tessera-parity-compare\n"),
        ("judge-scenarios.sh", "<left> <right>", 0, "run --live tessera-parity-scenarios\n"),
        ("lang-harness.sh", "fork", ALL_SKIPPED_EXIT, "run --live tessera-parity-lang\n"),
        ("done-4.sh", "", 0, "run --live tessera-parity-done-4\n"),
        ("rust-step.sh", "done-4 tessera-parity-done-4 <log>", 0, "run --live tessera-parity-done-4\n"),
        ("rust-step.sh", "done-6 tessera-parity-done-6 <log>", 0, "run --live tessera-parity-done-6\n"),
        ("rust-step.sh", "done-7 tessera-parity-done-7 <log>", 0, "run --live tessera-parity-done-7\n"),
        ("rust-step.sh", "done-9 tessera-parity-done-9 <log>", 0, "run --live tessera-parity-done-9\n"),
        ("rust-step.sh", "done-11 tessera-parity-done-11 <log>", 0, "run --live tessera-parity-done-11\n"),
        ("rust-step.sh", "done-13 tessera-parity-done-13 <log>", 0, "run --live tessera-parity-done-13\n"),
        ("rust-step.sh", "done-14 tessera-parity-done-14 <log>", 0, "run --live tessera-parity-done-14\n"),
        ("rust-step.sh", "done-15 tessera-parity-done-15 <log>", 0, "run --live tessera-parity-done-15\n"),
    ];
    for (name, args, code, expected) in cases {
        let (root, out) = run_script(name, args, &[]);
        assert_eq!(out.code, code, "{name}: {}{}", out.stdout, out.stderr);
        let log = fs::read_to_string(root.path.join("ccjin.log")).unwrap_or_default();
        assert_eq!(log, expected, "{name}");
    }
}

fn a_drive_script_whose_step_printed_no_summary_fails() {
    // (script, its arguments, what its stderr must name). FAKE_NO_SUMMARY makes each step exit 0 with no summary line.
    let cases = [
        ("run-harness.sh", "tessera --only-queries", "the normalise step did not run"),
        ("compare.sh", "<left> <right>", "the compare step did not run"),
        ("judge-scenarios.sh", "<left> <right>", "the scenarios step did not run"),
        ("lang-harness.sh", "fork", "the Rust step did not run"),
        ("done-4.sh", "", "done-4: the Rust step did not run"),
        ("rust-step.sh", "done-4 tessera-parity-done-4 <log>", "done-4: the Rust step did not run"),
        ("rust-step.sh", "done-6 tessera-parity-done-6 <log>", "done-6: the Rust step did not run"),
        ("rust-step.sh", "done-7 tessera-parity-done-7 <log>", "done-7: the Rust step did not run"),
        ("rust-step.sh", "done-9 tessera-parity-done-9 <log>", "done-9: the Rust step did not run"),
        ("rust-step.sh", "done-11 tessera-parity-done-11 <log>", "done-11: the Rust step did not run"),
        ("rust-step.sh", "done-13 tessera-parity-done-13 <log>", "done-13: the Rust step did not run"),
        ("rust-step.sh", "done-14 tessera-parity-done-14 <log>", "done-14: the Rust step did not run"),
        ("rust-step.sh", "done-15 tessera-parity-done-15 <log>", "done-15: the Rust step did not run"),
    ];
    for (name, args, message) in cases {
        let (_root, out) = run_script(name, args, &[("FAKE_NO_SUMMARY", "1")]);
        assert_eq!(out.code, 1, "{name}: {}{}", out.stdout, out.stderr);
        assert!(out.stderr.contains(message), "{name}: {}", out.stderr);
    }
}

fn rust_step_exits_with_the_judged_code_and_prints_the_summary() {
    // (check, the fake's mode, rust-step's exit, the summary it must print). A FAIL exits 4 even though the step's
    // check failed (it panics after its summary); something NOT RUN with no FAIL exits 6.
    let cases = [
        ("done-4", "FAKE_JUDGED_FAIL", 4, "done-4: judged 4 runs, 0 PASS, 1 FAIL, 0 NOT RUN\n"),
        ("done-4", "FAKE_NOT_RUN", 6, "done-4: judged 0 runs, 0 PASS, 0 FAIL, 1 NOT RUN\n"),
        ("done-6", "FAKE_JUDGED_FAIL", 4, "done-6: judged 1 assertions, 1 failed\n"),
        ("done-7", "FAKE_JUDGED_FAIL", 4, "done-7: judged 1 answers, 0 PASS, 1 FAIL, 0 NOT RUN\n"),
        ("done-7", "FAKE_NOT_RUN", 6, "done-7: judged 1 answers, 0 PASS, 0 FAIL, 1 NOT RUN\n"),
        ("done-11", "FAKE_JUDGED_FAIL", 4, "done-11: judged 1 requirements plus 0 diagnostic: 0 PASS, 1 FAIL, 0 by review\n"),
        ("done-13", "FAKE_JUDGED_FAIL", 4, "done-13: judged 1 answers, 0 PASS, 1 FAIL, 0 NOT RUN\n"),
        ("done-13", "FAKE_NOT_RUN", 6, "done-13: judged 1 answers, 0 PASS, 0 FAIL, 1 NOT RUN\n"),
    ];
    for (check, mode, code, summary) in cases {
        let args = format!("{check} tessera-parity-{check} <log>");
        let (_root, out) = run_script("rust-step.sh", &args, &[(mode, "1")]);
        assert_eq!(out.code, code, "{check} {mode}: {}{}", out.stdout, out.stderr);
        assert_eq!(out.stdout, summary, "{check} {mode}");
    }
}

case_table! {
    each_drive_script_runs_its_rust_step_as_its_own_ccjin_check,
    a_drive_script_whose_step_printed_no_summary_fails,
    rust_step_exits_with_the_judged_code_and_prints_the_summary,
}
