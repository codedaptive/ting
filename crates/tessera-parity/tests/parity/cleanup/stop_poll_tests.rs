//! Post-signal polling in tool/stop_owned.mjs. Inside a post-signal window, and only after a TERM or KILL attempt,
//! a lookup whose final failure is process_snapshot's branded unmatched row is "not yet observed": the stop sleeps up to
//! 40 ms between polls, starting none after the 750 ms window, under one 20 s budget. An owned observation clears the kept error; the end
//! of the post-KILL window rethrows the first error of the last unbroken branded run; budget exhaustion and any other
//! error still end the stop at once; pre-signal checks never get the opt-in, so a branded pre-KILL check fails closed.
//!
//! `fixtures/stop_poll_process_runner.mjs` runs copies of the real stop_owned, process_identity, process_snapshot,
//! stop_budget and safe_path files with mocked OS calls (scripted ps rows and signal-0 answers; TERM and KILL are recorded,
//! never sent) on a logical clock, so these tests do not prove physical process exit. In a full window, 40 ms sleeps put
//! poll starts at 0 through 720 ms: 19 polls. The reported error's identity is its brand tag: the runner numbers each
//! branded error as process_snapshot brands it and
//! records the object stop_owned's top-level catch reads. Darwin-shaped rows restrict this module to macOS.
//!
//! Sequence notation: role letter (s server, b builder) and lookup result; `TERM:s` and `KILL:s` are recorded signals;
//! `x*n` is n adjacent repeats. Options per lookup: F none, T post-signal, TU post-signal with `unobservedOnUnmatchedRow`.
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::test_dir::TestDir;

/// One stop run's printed facts, one `key=value` line each.
struct PollRun {
    stdout: String,
}

impl PollRun {
    fn get(&self, key: &str) -> Option<&str> {
        let prefix = format!("{key}=");
        self.stdout
            .lines()
            .find_map(|line| line.strip_prefix(prefix.as_str()))
    }

    /// Every listed fact has exactly the expected value.
    fn expect(&self, facts: &[(&str, &str)]) {
        for (key, want) in facts {
            assert_eq!(
                self.get(key),
                Some(*want),
                "fact {key} differs; runner output:\n{}",
                self.stdout
            );
        }
    }

    /// The stop's one failure line names `field=want`.
    fn expect_line_field(&self, field: &str, want: &str) {
        let prefix = format!("{field}=");
        let found = self
            .get("stop_line")
            .unwrap_or("")
            .split_whitespace()
            .find_map(|word| word.strip_prefix(prefix.as_str()));
        assert_eq!(
            found,
            Some(want),
            "the stop line does not name {field}={want}: {:?}",
            self.get("stop_line")
        );
    }
}

fn run_case(label: &str, case: &str) -> PollRun {
    let dir = TestDir::new(label);
    // safe_path refuses linked components, so the root is given without the temp folder's link.
    let root = fs::canonicalize(&dir.path).unwrap();
    for sub in ["state", "home"] {
        fs::create_dir_all(root.join(sub)).unwrap();
    }
    let parity = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    super::install_stop::install_stop(&root);
    let output = Command::new("node")
        .arg(parity.join("cleanup/fixtures/stop_poll_process_runner.mjs"))
        .arg(&root)
        .arg(case)
        .output()
        .unwrap_or_else(|error| panic!("could not start node for {case}: {error}"));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success() && stdout.contains("sequence="),
        "the stop poll runner did not finish case {case}: {stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    PollRun { stdout }
}

/// The script was followed exactly: no unplanned ps or probe call, no scripted call left unused inside a lookup, and
/// every scripted lookup ran.
fn assert_script_followed(run: &PollRun) {
    run.expect(&[("unplanned", "0"), ("leftover", "0"), ("steps_unused", "0")]);
}

const PREFIX: &str = "s:owned,b:owned,s:owned,TERM:s";

#[path = "poll_recovery.rs"]
mod recovery;
#[path = "poll_failure.rs"]
mod failure;
