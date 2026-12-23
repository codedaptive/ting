#[cfg(test)]
mod entry {
    use std::fs;
    use std::path::PathBuf;

    use crate::done::lineage::{judge_lineage_run, read_lineage_run};
    use crate::done::{fail_judged, render_verdicts, RuleOutcome};

    #[test]
    #[ignore = "a harness step: bin/done-16.sh runs it once"]
    fn harness_done_16() {
        let answers = std::env::var("PARITY_DONE_ANSWERS").expect("PARITY_DONE_ANSWERS is not set");
        let mut dirs: Vec<PathBuf> = fs::read_dir(&answers)
            .unwrap_or_else(|e| panic!("{answers}: {e}"))
            .map(|entry| entry.unwrap_or_else(|e| panic!("{answers}: {e}")).path())
            .filter(|path| path.is_dir())
            .collect();
        dirs.sort();
        let mut verdicts = Vec::new();
        for dir in dirs {
            let run = read_lineage_run(&dir).unwrap_or_else(|e| panic!("{e}"));
            verdicts.extend(judge_lineage_run(&run, include_str!("expected-differences.tsv")));
        }
        let report = render_verdicts(16, &verdicts);
        print!("{report}");
        if let Ok(path) = std::env::var("PARITY_DONE_REPORT") {
            fs::write(&path, report).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        fail_judged("done-16", verdicts.iter().filter(|v| matches!(v.outcome, RuleOutcome::Fail(_))).count());
    }
}
