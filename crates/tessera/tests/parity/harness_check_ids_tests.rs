// codechi:test zit
use std::fs;

use crate::cleanup::{base_env, build_sandbox, run_sh, set_var, ShRun, FORK_COMMIT};
use crate::test_dir::TestDir;

// lang-harness.sh's exit when every sample is skipped; its Rust step still runs.
const ALL_SKIPPED_EXIT: i32 = 6;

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
    let out = run_sh(&root.path.join("crates/tessera/tests/parity/bin").join(name), &args, &env);
    (root, out)
}

#[test]
fn each_drive_script_runs_its_rust_step_through_make() {
    let cases = [
        ("run-harness.sh", "tessera --only-queries", 0, "run_normalise.rs", "run_normalise::entry::harness_normalise"),
        ("compare.sh", "<left> <right>", 0, "run_compare.rs", "run_compare::entry::harness_compare"),
        ("judge-scenarios.sh", "<left> <right>", 0, "run_scenarios.rs", "run_scenarios::entry::harness_scenarios"),
        ("lang-harness.sh", "fork", ALL_SKIPPED_EXIT, "run_lang.rs", "run_lang::entry::harness_lang"),
        ("done-4.sh", "", 0, "done/cold_index/run_done_4.rs", "done::cold_index::run_done_4::entry::harness_done_4"),
        ("rust-step.sh", "done-4 tessera-parity-done-4 <log>", 0, "done/cold_index/run_done_4.rs", "done::cold_index::run_done_4::entry::harness_done_4"),
        ("rust-step.sh", "done-6 tessera-parity-done-6 <log>", 0, "done/overlay/run_done_6.rs", "done::overlay::run_done_6::entry::harness_done_6"),
        ("rust-step.sh", "done-7 tessera-parity-done-7 <log>", 0, "done/served/run_done_7.rs", "done::served::run_done_7::entry::harness_done_7"),
        ("rust-step.sh", "done-9 tessera-parity-done-9 <log>", 0, "done/vcs/run_done_9.rs", "done::vcs::run_done_9::entry::harness_done_9"),
        ("rust-step.sh", "done-11 tessera-parity-done-11 <log>", 0, "done/xiu/run_done_11.rs", "done::xiu::run_done_11::entry::harness_done_11"),
        ("rust-step.sh", "done-13 tessera-parity-done-13 <log>", 0, "done/completeness/run_done_13.rs", "done::completeness::run_done_13::entry::harness_done_13"),
        ("rust-step.sh", "done-14 tessera-parity-done-14 <log>", 0, "done/uncertainty/run_done_14.rs", "done::uncertainty::run_done_14::entry::harness_done_14"),
        ("rust-step.sh", "done-15 tessera-parity-done-15 <log>", 0, "done/freshness/run_done_15.rs", "done::freshness::run_done_15::entry::harness_done_15"),
        ("rust-step.sh", "done-16 tessera-parity-done-16 <log>", 0, "done/lineage/run_done_16.rs", "done::lineage::run_done_16::entry::harness_done_16"),
    ];
    for (name, args, code, file, path) in cases {
        let expected = format!("zone-test-one ZONE_TEST_ONE_FLAGS= ZONE_JOB_WAIT=0 DIR=crates/tessera/tests/parity/{file} GROUP=integration CLASS=dev CARGO_TEST_ARGS={path} -- --ignored --exact --nocapture\n");
        let (root, out) = run_script(name, args, &[]);
        assert_eq!(out.code, code, "{name}: {}{}", out.stdout, out.stderr);
        let log = fs::read_to_string(root.path.join("make.log")).unwrap_or_default();
        assert_eq!(log, expected, "{name}");
    }
}

#[test]
fn a_drive_script_whose_step_printed_no_summary_fails() {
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
        ("rust-step.sh", "done-16 tessera-parity-done-16 <log>", "done-16: the Rust step did not run"),
    ];
    for (name, args, message) in cases {
        let (_root, out) = run_script(name, args, &[("FAKE_NO_SUMMARY", "1")]);
        assert_eq!(out.code, 1, "{name}: {}{}", out.stdout, out.stderr);
        assert!(out.stderr.contains(message), "{name}: {}", out.stderr);
    }
}

#[test]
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
        ("done-16", "FAKE_JUDGED_FAIL", 4, "done-16: judged 1 answers, 0 PASS, 1 FAIL, 0 NOT RUN\n"),
        ("done-16", "FAKE_NOT_RUN", 6, "done-16: judged 1 answers, 0 PASS, 0 FAIL, 1 NOT RUN\n"),
    ];
    for (check, mode, code, summary) in cases {
        let args = format!("{check} tessera-parity-{check} <log>");
        let (_root, out) = run_script("rust-step.sh", &args, &[(mode, "1")]);
        assert_eq!(out.code, code, "{check} {mode}: {}{}", out.stdout, out.stderr);
        assert_eq!(out.stdout, summary, "{check} {mode}");
    }
}
