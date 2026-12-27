// codechi:test zit
use crate::process_slot::process_slot;
use ::shared::test_support::TempDir;
use std::process::{Command, Stdio};

enum Want {
    Help,
    Refused(&'static str),
    Builder,
}

fn has_ready_event(stdout: &str) -> bool {
    stdout.lines().any(|line| {
        serde_json::from_str::<serde_json::Value>(line)
            .is_ok_and(|value| value.get("op").is_some_and(|op| op == "ready"))
    })
}

#[test]
fn zit_builder_argument_handling() {
    let _slot = process_slot(false);
    let rows: &[(&str, &[&str], Want)] = &[
        ("long help", &["builder", "--help"], Want::Help),
        ("short help", &["builder", "-h"], Want::Help),
        ("help builder", &["help", "builder"], Want::Help),
        ("unknown option", &["builder", "--bogus"], Want::Refused("error: unknown option '--bogus'\n")),
        ("positional", &["builder", "extra"], Want::Refused("error: unknown option 'extra'\n")),
        ("trailing color", &["builder", "--color"], Want::Builder),
        ("trailing no color", &["builder", "--no-color"], Want::Builder),
        ("leading color", &["--color", "builder"], Want::Builder),
        ("leading no color", &["--no-color", "builder"], Want::Builder),
    ];
    let usage = format!("Usage: {} builder [options]", ::shared::PROGRAM_NAME);
    let mut failures = Vec::new();
    for (case, args, want) in rows {
        let temp = TempDir::new("builder-args");
        let state = temp.join("state");
        let output = Command::new(env!("CARGO_BIN_EXE_ccting"))
            .args(*args)
            .env("CCTING_STATE_DIR", &state)
            .env("HOME", &temp.path)
            .env("XDG_STATE_HOME", &temp.path)
            .env("CCTING_BUILDER_EXIT_GRACE_MS", "0")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let code = output.status.code();
        let ready = has_ready_event(&stdout);
        let started = ready || state.exists() || state.join("builder.pid").exists();
        let good = match want {
            Want::Help => code == Some(0) && stdout.starts_with(&usage) && !started,
            Want::Refused(expected) => code == Some(1) && stderr == *expected && !started,
            Want::Builder => code == Some(0) && ready,
        };
        if !good {
            failures.push(format!(
                "{case}: exit {code:?}, ready {ready}, state folder {}, stdout {stdout:?}, stderr {stderr:?}",
                state.exists()
            ));
        }
    }
    assert!(failures.is_empty(), "builder argument assertions:\n{}", failures.join("\n"));
}
