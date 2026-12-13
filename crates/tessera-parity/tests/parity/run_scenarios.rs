//! The scenario judging step, run by bin/judge-scenarios.sh through
//! `ccjin run --live tessera-parity-scenarios` (the check in jin.toml).
//!
//! Ignored so the plain test run never needs a harness run's files. PARITY_SCENARIOS_LEFT names the fork golden
//! scenarios folder and PARITY_SCENARIOS_RIGHT the other side's normalised scenarios folder; PARITY_SIDE names that
//! side in the output (default `tessera`). For each `<name>.txt` in LEFT, by name, it judges the golden verdicts
//! against RIGHT/<name>.txt (judge_scenario; an absent transcript leaves every verdict missing), then its `== core`
//! steps by their entries (judge_scenario_core, ADR 0028), in the same tally, and lists the side's steps not
//! run (steps_not_run). It prints one block per scenario and a total line, then fails when any verdict is
//! different or missing; verdicts not run alone pass. A LEFT folder with no `.txt` also fails the step: nothing was
//! compared (require_compared).

#[cfg(test)]
pub(crate) mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::judge_scenario::judge_scenario;
    use crate::judge_scenario_core::judge_scenario_core;
    use crate::require_compared::require_compared;
    use crate::steps_not_run::steps_not_run;
    use crate::verdict_judgement::VerdictJudgement;

    /// Equal, different, not run and missing verdicts, in that order.
    type Tally = [usize; 4];

    fn folder(var: &str) -> PathBuf {
        PathBuf::from(std::env::var(var).unwrap_or_else(|_| {
            panic!("{var} is not set: run bin/judge-scenarios.sh, not this test")
        }))
    }

    /// Prints one scenario's block and returns its tally.
    fn judge_one(golden_path: &Path, right: &Path, side_name: &str) -> Tally {
        let name = golden_path.file_stem().expect("a <name>.txt file").to_string_lossy();
        let golden = fs::read_to_string(golden_path).expect("the golden transcript");
        let side_path = right.join(format!("{name}.txt"));
        let side = fs::read_to_string(&side_path).ok();
        let mut judged = judge_scenario(&golden, side.as_deref().unwrap_or(""));
        judged.extend(judge_scenario_core(&golden, side.as_deref().unwrap_or("")));
        let mut tally = [0; 4];
        let mut lines = Vec::new();
        for (label, judgement) in &judged {
            match judgement {
                VerdictJudgement::Equal => tally[0] += 1,
                VerdictJudgement::Different { golden, side } => {
                    tally[1] += 1;
                    lines.push(format!("  different: {label}: fork {golden}, {side_name} {side}"));
                }
                VerdictJudgement::NotRun(reason) => {
                    tally[2] += 1;
                    lines.push(format!("  not run: {label}: {reason}"));
                }
                VerdictJudgement::Missing => {
                    tally[3] += 1;
                    lines.push(format!("  missing: {label}"));
                }
            }
        }
        println!("scenario {name}: {} equal, {} different, {} not run, {} missing",
            tally[0], tally[1], tally[2], tally[3]);
        if side.is_none() {
            println!("  no transcript at {}", side_path.display());
        }
        for line in lines {
            println!("{line}");
        }
        for (step, reason) in steps_not_run(side.as_deref().unwrap_or("")) {
            println!("  step not run: {step}: {reason}");
        }
        tally
    }

    harness_step!(harness_scenarios,
        "a harness step: bin/judge-scenarios.sh sets PARITY_SCENARIOS_LEFT and PARITY_SCENARIOS_RIGHT");

    fn drive_step() {
        let left = folder("PARITY_SCENARIOS_LEFT");
        let right = folder("PARITY_SCENARIOS_RIGHT");
        let side_name = std::env::var("PARITY_SIDE").unwrap_or_else(|_| "tessera".into());
        let mut goldens: Vec<PathBuf> = fs::read_dir(&left)
            .unwrap_or_else(|e| panic!("{}: {e}", left.display()))
            .map(|entry| entry.expect("a folder entry").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "txt"))
            .collect();
        goldens.sort();
        let mut total = [0; 4];
        for golden in &goldens {
            let tally = judge_one(golden, &right, &side_name);
            for (sum, n) in total.iter_mut().zip(tally) {
                *sum += n;
            }
        }
        let summary = format!("scenarios: {} equal, {} different, {} not run, {} missing",
            total[0], total[1], total[2], total[3]);
        println!("{summary}");
        require_compared(goldens.len(), &format!("no .txt scenario in {}", left.display()))
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(total[1] == 0 && total[3] == 0, "{summary}");
    }
}
