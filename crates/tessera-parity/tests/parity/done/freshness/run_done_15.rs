//! Done 15's Rust step: bin/done-15.sh runs it once as `ccjin run --live tessera-parity-done-15` (jin.toml) on
//! its answers.
//!
//! Ignored so the plain test run never needs a harness run's answers. `PARITY_DONE_ANSWERS` names the answers folder:
//! the settled clone's answers as `<tool>/<id>.txt` with `facts.tsv` (`head`), and each case under `case/<case>/`.
//! Every query answer is judged by judge_query_answer, in path order, then the four cases by their judges (the
//! edit-while-query case by two: rule 55's judge_edit_while_query, then rule 54's judge_edit_one_state); the
//! verdicts are rendered by render_verdicts(15, ..), printed, and written to `PARITY_DONE_REPORT` when that is set.
//! The last line printed, `done-15: judged <a> answers, <p> PASS, <f> FAIL, <n> NOT RUN`, is the line the script takes
//! as proof the step ran. It panics on an input error before the summary (no answers folder, no `head`, a file it
//! cannot read); after writing and printing, it fails when any verdict is a FAIL.

#[cfg(test)]
pub(crate) mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::done::freshness::{
        judge_branch_switch, judge_copied_in, judge_cut_short, judge_edit_one_state, judge_edit_while_query,
        judge_query_answer, read_case_files, CaseFiles,
    };
    use crate::done::{fail_judged, render_verdicts, RuleOutcome, RuleVerdict};

    /// The cases, each with its judges, in the order the script runs them.
    const CASES: [(&str, fn(&CaseFiles) -> Vec<RuleVerdict>); 5] = [
        ("edit-while-query", judge_edit_while_query),
        ("edit-while-query", judge_edit_one_state),
        ("branch-switch", judge_branch_switch),
        ("copied-in", judge_copied_in),
        ("cut-short", judge_cut_short),
    ];

    /// Every `<tool>/<id>.txt` under `answers` but the cases, as (`<tool>/<id>`, path), in path order.
    fn query_answers(answers: &Path) -> Vec<(String, PathBuf)> {
        let list = |dir: &Path| -> Vec<PathBuf> {
            let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
            let mut paths: Vec<PathBuf> =
                entries.map(|entry| entry.unwrap_or_else(|e| panic!("{}: {e}", dir.display())).path()).collect();
            paths.sort();
            paths
        };
        let tools = list(answers).into_iter().filter(|path| path.is_dir() && !path.ends_with("case"));
        tools
            .flat_map(|tool| list(&tool))
            .filter(|path| path.extension().is_some_and(|ext| ext == "txt"))
            .map(|path| {
                let tool = path.parent().and_then(Path::file_name).map(|name| name.to_string_lossy().into_owned());
                let id = path.file_stem().map(|stem| stem.to_string_lossy().into_owned());
                (format!("{}/{}", tool.unwrap_or_default(), id.unwrap_or_default()), path)
            })
            .collect()
    }

    /// The settled clone's HEAD, from the `head` line of `<answers>/facts.tsv`.
    fn head(answers: &Path) -> String {
        let path = answers.join("facts.tsv");
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        text.lines()
            .find_map(|line| line.strip_prefix("head\t"))
            .unwrap_or_else(|| panic!("{}: no `head` line", path.display()))
            .to_string()
    }

    harness_step!(harness_done_15,
        "a harness step: bin/done-15.sh runs it once");

    fn drive_step() {
        let answers = PathBuf::from(
            std::env::var("PARITY_DONE_ANSWERS").expect("PARITY_DONE_ANSWERS is not set: it names the answers folder"),
        );
        let head = head(&answers);
        let mut verdicts: Vec<RuleVerdict> = query_answers(&answers)
            .iter()
            .flat_map(|(answer, path)| {
                let raw = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                judge_query_answer(answer, &raw, &head)
            })
            .collect();
        for (case, judge) in CASES {
            let files = read_case_files(&answers, case).unwrap_or_else(|e| panic!("{e}"));
            verdicts.extend(judge(&files));
        }
        let report = render_verdicts(15, &verdicts);
        print!("{report}");
        if let Ok(path) = std::env::var("PARITY_DONE_REPORT") {
            fs::write(&path, &report).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        fail_judged("done-15", verdicts.iter().filter(|v| matches!(v.outcome, RuleOutcome::Fail(_))).count());
    }
}
