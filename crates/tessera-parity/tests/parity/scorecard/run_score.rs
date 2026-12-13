//! The scorecard's Rust step: bin/scorecard-harness.sh runs it once as
//! `ccjin run --live tessera-parity-score` (jin.toml) on its answers.
//!
//! Ignored so the plain test run never needs a harness run's answers. `PARITY_SCORE_ANSWERS` names a folder holding
//! `tessera/<example>/` and `fork/<example>/` answer sets (`<answer>/<id>.txt`; a missing folder is an empty set).
//! The labels are every `*.tsv` under `scorecard/labels/`, in name order, each named after its example. It scores
//! both sides, sums each, renders the whole SCORECARD text (render_scorecard_text) with `PARITY_SCORE_RUN` (default
//! `Run: unknown`) and `PARITY_SCORE_COMMIT` (default `unknown`), prints it and writes it to `PARITY_SCORECARD` when
//! that is set, then prints `scorecard: scored <n> examples`, the line the script takes as proof the step ran. There
//! is no pass mark: it fails only on an input error.

#[cfg(test)]
pub(crate) mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::answer_set::AnswerSet;
    use crate::load_answer_set::load_answer_set;
    use crate::scorecard::LabelSet;
    use crate::scorecard::read_labels;
    use crate::scorecard::render_scorecard_text;
    use crate::scorecard::score_example;
    use crate::scorecard::SideTotals;
    use crate::scorecard::sum_scores;

    /// Every labels file, in name order; panics on one that does not parse or is not named after its example.
    fn read_all_labels() -> Vec<LabelSet> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/scorecard/labels");
        let entries = fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        let mut paths: Vec<PathBuf> = entries
            .map(|entry| entry.unwrap_or_else(|e| panic!("{}: {e}", dir.display())).path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "tsv"))
            .collect();
        paths.sort();
        paths
            .iter()
            .map(|path| {
                let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                let labels = read_labels(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned());
                assert_eq!(stem.as_deref(), Some(labels.example.as_str()), "{}: example name", path.display());
                labels
            })
            .collect()
    }

    /// One side's scores on every example, summed.
    fn score_side(answers: &Path, side: &str, labels: &[LabelSet]) -> SideTotals {
        let scores: Vec<_> = labels
            .iter()
            .map(|example| {
                let dir = answers.join(side).join(&example.example);
                let set = if dir.exists() {
                    load_answer_set(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
                } else {
                    AnswerSet::new()
                };
                score_example(example, &set)
            })
            .collect();
        sum_scores(&scores)
    }

    harness_step!(harness_score,
        "a harness step: bin/scorecard-harness.sh runs it once, and it writes the whole SCORECARD text");

    fn drive_step() {
        let answers = PathBuf::from(
            std::env::var("PARITY_SCORE_ANSWERS").expect("PARITY_SCORE_ANSWERS is not set: it names the answers folder"),
        );
        let labels = read_all_labels();
        let run = std::env::var("PARITY_SCORE_RUN").unwrap_or_else(|_| "Run: unknown".into());
        let commit = std::env::var("PARITY_SCORE_COMMIT").unwrap_or_else(|_| "unknown".into());
        let card = render_scorecard_text(
            &run,
            &commit,
            &score_side(&answers, "tessera", &labels),
            &score_side(&answers, "fork", &labels),
        );
        println!("{card}");
        if let Ok(path) = std::env::var("PARITY_SCORECARD") {
            fs::write(&path, &card).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        println!("scorecard: scored {} examples", labels.len());
    }
}
