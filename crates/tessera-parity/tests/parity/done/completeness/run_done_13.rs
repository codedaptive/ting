//! The Done 13 check's Rust step (SPEC-ting-server rules 45 to 48): bin/done-13.sh runs it once as
//! `ccjin run --live tessera-parity-done-13` on its answers.
//!
//! Ignored so the plain test run never needs a harness run's answers. `PARITY_DONE_ANSWERS` names the folder of raw
//! answers, `<tool>/<id>.txt` for each row of done/completeness/forms.tsv, in lib.sh's capture form. It judges every
//! answer (judge_done_13), prints the verdicts (render_verdicts), whose last line `done-13: judged <a> answers, <p>
//! PASS, <f> FAIL, <n> NOT RUN` the script takes as proof the step ran, and writes them to `PARITY_DONE_REPORT` when
//! that is set. It panics on an input error before the summary (no folder, a missing answer, a forms.tsv row it
//! cannot read); after writing and printing, it fails when any verdict is a FAIL.

#[cfg(test)]
pub(crate) mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::done::completeness::{judge_done_13, read_done_answer};
    use crate::done::{fail_judged, render_verdicts, RuleOutcome};

    harness_step!(harness_done_13,
        "a harness step: bin/done-13.sh runs it once");

    fn drive_step() {
        let answers = PathBuf::from(
            std::env::var("PARITY_DONE_ANSWERS").expect("PARITY_DONE_ANSWERS is not set: it names the answers folder"),
        );
        let forms = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/done/completeness/forms.tsv");
        let rows = fs::read_to_string(&forms).unwrap_or_else(|e| panic!("{}: {e}", forms.display()));
        let read: Vec<_> = rows
            .lines()
            .filter(|row| !row.trim().is_empty() && !row.starts_with('#'))
            .map(|row| {
                let id = row.split('\t').nth(1).unwrap_or_else(|| panic!("forms.tsv row has no answer id: {row}"));
                let path = answers.join(format!("{id}.txt"));
                let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                read_done_answer(row, &text).unwrap_or_else(|e| panic!("{}: {e}", forms.display()))
            })
            .collect();
        let verdicts = judge_done_13(&read);
        let report = render_verdicts(13, &verdicts);
        print!("{report}");
        if let Ok(path) = std::env::var("PARITY_DONE_REPORT") {
            fs::write(&path, &report).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        fail_judged("done-13", verdicts.iter().filter(|v| matches!(v.outcome, RuleOutcome::Fail(_))).count());
    }
}
