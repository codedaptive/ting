#[cfg(test)]
mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::done::lineage::storage::{
        judge_storage, read_storage, render_storage_report, search_files_of, storage_record,
    };
    use crate::done::lineage::{judge_lineage_runs, read_lineage_run, render_lineage_report};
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
        let storage: Vec<_> = dirs
            .iter()
            .map(|dir| read_storage(&dir.join("storage"), search_files_of).unwrap_or_else(|e| panic!("{e}")))
            .collect();
        let pairs: Vec<_> = runs.iter().zip(storage.iter().map(Vec::as_slice)).collect();
        let mut verdicts = judge_lineage_runs(&runs);
        for &(run, steps) in &pairs {
            verdicts.extend(judge_storage(run, steps));
        }
        let mut report = render_verdicts(16, &verdicts);
        for &(run, steps) in &pairs {
            for step in steps {
                report.push_str(&format!("storage {}/{}: {}\n", run.name, step.step, storage_record(step)));
            }
        }
        print!("{report}");
        if let Ok(path) = std::env::var("PARITY_DONE_REPORT") {
            fs::write(&path, report).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        if let Ok(dir) = std::env::var("PARITY_LINEAGE_REPORTS") {
            for layout in ["plain", "sparse", "given"] {
                if runs.iter().any(|run| run.fact("layout") == layout) {
                    let path = Path::new(&dir).join(format!("REPORT-lineage-{layout}.md"));
                    let mut text = render_lineage_report(layout, &runs, &verdicts);
                    text.push_str(&render_storage_report(layout, &pairs));
                    fs::write(&path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                }
            }
        }
        fail_judged("done-16", verdicts.iter().filter(|v| matches!(v.outcome, RuleOutcome::Fail(_))).count());
    }
}
