#[cfg(test)]
mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::done::lineage::{judge_lineage_run, read_lineage_run, render_lineage_report};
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
        let runs: Vec<_> = dirs.iter().map(|dir| read_lineage_run(dir).unwrap_or_else(|e| panic!("{e}"))).collect();
        let table = include_str!("expected-differences.tsv");
        let verdicts: Vec<_> = runs.iter().flat_map(|run| judge_lineage_run(run, table)).collect();
        let report = render_verdicts(16, &verdicts);
        print!("{report}");
        if let Ok(path) = std::env::var("PARITY_DONE_REPORT") {
            fs::write(&path, report).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        if let Ok(dir) = std::env::var("PARITY_LINEAGE_REPORTS") {
            for layout in ["plain", "sparse"] {
                if runs.iter().any(|run| run.fact("layout") == layout) {
                    let path = Path::new(&dir).join(format!("REPORT-lineage-{layout}.md"));
                    fs::write(&path, render_lineage_report(layout, &runs, &verdicts))
                        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                }
            }
        }
        fail_judged("done-16", verdicts.iter().filter(|v| matches!(v.outcome, RuleOutcome::Fail(_))).count());
    }
}
