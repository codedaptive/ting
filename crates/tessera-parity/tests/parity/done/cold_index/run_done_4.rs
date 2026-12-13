//! Done 4's Rust step (the cold index): bin/done-4.sh runs it once on the run-records file it writes.
//!
//! Ignored so the plain test run never needs a drive's records. `PARITY_DONE_4_RUNS` names the run-records file
//! (read_run_records has its schema). Four runs are judged by judge_cold_index; a not-run file is NOT RUN with its
//! reason. The text render_done_4 makes is printed and written to `PARITY_DONE_4_VERDICT` when that is set. The last
//! line printed, `done-4: judged <r> runs, <p> PASS, <f> FAIL, <n> NOT RUN`, is the line the script takes as proof
//! the step ran. It panics on an input error before the summary (the file unreadable or not to the schema); after
//! writing and printing, it fails when the verdict is a FAIL.

#[cfg(test)]
pub(crate) mod entry {
    use std::fs;

    use crate::done::cold_index::{judge_cold_index, read_run_records, render_done_4, ColdIndexRuns};
    use crate::done::{fail_judged, RuleOutcome};

    harness_step!(harness_done_4,
        "a harness step: bin/done-4.sh runs it once");

    fn drive_step() {
        let path = std::env::var("PARITY_DONE_4_RUNS")
            .expect("PARITY_DONE_4_RUNS is not set: it names the run-records file bin/done-4.sh writes");
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let runs = read_run_records(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
        let outcome = match &runs {
            ColdIndexRuns::Ran(records) => judge_cold_index(records),
            ColdIndexRuns::NotRun(why) => RuleOutcome::NotRun(why.clone()),
        };
        let verdict = render_done_4(&runs, &outcome);
        print!("{verdict}");
        if let Ok(out) = std::env::var("PARITY_DONE_4_VERDICT") {
            fs::write(&out, &verdict).unwrap_or_else(|e| panic!("{out}: {e}"));
        }
        fail_judged("done-4", usize::from(matches!(outcome, RuleOutcome::Fail(_))));
    }
}
