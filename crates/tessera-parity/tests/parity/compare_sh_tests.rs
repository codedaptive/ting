//! Compare's default reference is the fork MCP golden set; an explicit reference still wins.
use std::fs;

use crate::cleanup::{base_env, build_sandbox, run_sh};
use crate::fork_mcp::install_mcp_fakes;
use crate::test_dir::TestDir;

fn compare_sh_defaults_to_the_fork_mcp_set() {
    let root = TestDir::new("compare-default");
    let commit = build_sandbox(&root.path, &[]);
    install_mcp_fakes(&root.path);
    let left = root.path.join("crates/tessera-parity/tests/parity/golden/fork-mcp");
    let right = root.path.join("work/answers/tessera");
    fs::create_dir_all(&left).unwrap();
    fs::create_dir_all(root.path.join("crates/tessera-parity/tests/parity/golden/fork")).unwrap();
    fs::create_dir_all(&right).unwrap();
    let out = run_sh(&root.path.join("crates/tessera-parity/tests/parity/bin/compare.sh"), &[], &base_env(&root.path, &commit));
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert!(out.stdout.lines().any(|line| line == format!("left {}", left.canonicalize().unwrap().display())), "{}{}", out.stdout, out.stderr);
    assert!(out.stdout.lines().any(|line| line == format!("right {}", right.canonicalize().unwrap().display())), "{}{}", out.stdout, out.stderr);
}

fn compare_sh_explicit_left_wins_over_the_default() {
    let root = TestDir::new("compare-explicit");
    let commit = build_sandbox(&root.path, &[]);
    install_mcp_fakes(&root.path);
    let left = root.path.join("custom-left");
    let right = root.path.join("work/answers/tessera");
    fs::create_dir_all(root.path.join("crates/tessera-parity/tests/parity/golden/fork-mcp")).unwrap();
    fs::create_dir_all(&left).unwrap();
    fs::create_dir_all(&right).unwrap();
    let out = run_sh(&root.path.join("crates/tessera-parity/tests/parity/bin/compare.sh"), &[left.to_str().unwrap()], &base_env(&root.path, &commit));
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert!(out.stdout.lines().any(|line| line == format!("left {}", left.canonicalize().unwrap().display())), "{}{}", out.stdout, out.stderr);
    assert!(out.stdout.lines().any(|line| line == format!("right {}", right.canonicalize().unwrap().display())), "{}{}", out.stdout, out.stderr);
}

case_table! {
    compare_sh_defaults_to_the_fork_mcp_set,
    compare_sh_explicit_left_wins_over_the_default,
}
