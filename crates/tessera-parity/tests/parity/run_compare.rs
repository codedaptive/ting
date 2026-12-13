//! The recorded comparison step, invoked by bin/compare.sh through `ccjin run --live tessera-parity-compare` (the
//! check in jin.toml).
//!
//! PARITY_LEFT and PARITY_RIGHT name the reference and candidate answer sets. PARITY_LANGUAGE defaults to corpus for
//! the known-differences list. Each side's skipped.tsv can explain a missing answer; an absent skip file means an empty
//! list.
//! Optional PARITY_LEFT_CLI (unset or empty means none) names the fork's CLI goldens: a row the right set answers and
//! the left set does not, that is a row the left set skips or a row of a CLI-only tool (`cli_only.tsv`), is compared
//! with that set's answer instead (CLI to CLI). Any other missing left answer stays a difference (MCP to MCP).
//! `compare_answer_dirs` loads the sets and skips, excuses known differences (ADR 0001), judges the core answers (ADR
//! 0029: a difference outside the core four, or the same core entries in other wording, is reported, not judged)
//! and tags eligible judged differences unresolved. The corpus's correctness facts, correct/corpus.tsv when it
//! exists, are checked on the right set (each failure fails the step) and move a judged difference to better when
//! Tessera's answer shows a fact for it that the fork's does not (split_better).
//! Optional PARITY_REPORT and PARITY_BURNDOWN retain evidence and tallies.
//! Ignored in ordinary tests because it needs real answer sets; any judged difference still fails the step, and so
//! does a pair of empty answer sets (nothing was compared, require_compared).

#[cfg(test)]
pub(crate) mod entry {
    use std::path::{Path, PathBuf};

    use crate::append_burndown::append_burndown;
    use crate::burndown_row::burndown_row;
    use crate::check_correct_answers::check_correct_answers;
    use crate::compare_answer_dirs::compare_answer_dirs;
    use crate::core_entry::CoreEntry;
    use crate::core_tool::core_tool;
    use crate::core_verdict::CoreVerdict;
    use crate::correct_answer::CorrectAnswer;
    use crate::difference::Difference;
    use crate::judge_core_answer::judge_core_answer;
    use crate::parity_outcome::ParityOutcome;
    use crate::read_correct_answers::read_correct_answers;
    use crate::read_known_differences::read_known_differences;
    use crate::render_parity_report::render_parity_report;
    use crate::require_compared::require_compared;
    use crate::split_better::split_better;
    use crate::tally_tools::tally_tools;

    /// How many entries a judged core difference lists per side before `+N more`.
    const SHOWN: usize = 10;

    fn write_artifacts(outcome: &ParityOutcome) {
        let report = std::env::var_os("PARITY_REPORT");
        let burndown = std::env::var_os("PARITY_BURNDOWN");
        if report.is_none() && burndown.is_none() {
            return;
        }
        let date = std::process::Command::new("date").args(["-u", "+%Y-%m-%d"])
            .output().expect("UTC date");
        assert!(date.status.success(), "UTC date failed");
        let date = String::from_utf8(date.stdout).expect("UTC date is UTF-8");
        let commit = std::env::var("TESSERA_COMMIT").unwrap_or_else(|_| "unknown".into());
        if let Some(path) = report {
            std::fs::write(path, render_parity_report(outcome, date.trim(), &commit,
                std::env::var("CORPUS_COMMIT").ok().as_deref())).expect("write PARITY_REPORT");
        }
        if let Some(path) = burndown {
            append_burndown(Path::new(&path), &burndown_row(&tally_tools(outcome), date.trim(), &commit))
                .expect("append PARITY_BURNDOWN");
        }
    }

    /// correct/corpus.tsv's facts; none when the file is absent.
    fn corpus_facts() -> Vec<CorrectAnswer> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/correct/corpus.tsv");
        if !path.exists() {
            return Vec::new();
        }
        read_correct_answers(&std::fs::read_to_string(&path).expect("correct/corpus.tsv"))
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// A judged difference, its unresolved tag on the heading; a core one whose texts differ is followed by the entries
    /// only one side shows, or by `no entries in either answer`.
    fn print_judged(outcome: &ParityOutcome, diff: &Difference, tag: Option<&str>) {
        let text = diff.to_string();
        match (tag, text.split_once('\n')) {
            (Some(tag), Some((heading, detail))) => println!("{heading} [{tag}]\n{detail}"),
            _ => println!("{text}"),
        }
        let Difference::Differs { key, .. } = diff else { return };
        if core_tool(key).is_none() {
            return;
        }
        match judge_core_answer(&outcome.left[key], &outcome.right[key]) {
            CoreVerdict::Differ { only_left, only_right } => {
                print_entries("left", &only_left);
                print_entries("right", &only_right);
            }
            CoreVerdict::NoEntries => println!("  no entries in either answer"),
            CoreVerdict::Same => {}
        }
    }

    fn print_entries(side: &str, entries: &[CoreEntry]) {
        for e in entries.iter().take(SHOWN) {
            println!("  only {side}: {} {}:{}", e.symbol, e.file, e.line);
        }
        if entries.len() > SHOWN {
            println!("  only {side}: +{} more", entries.len() - SHOWN);
        }
    }

    harness_step!(harness_compare,
        "a harness step: bin/compare.sh sets PARITY_LEFT and PARITY_RIGHT");

    fn drive_step() {
        let left = PathBuf::from(std::env::var("PARITY_LEFT").unwrap_or_else(|_| {
            panic!("PARITY_LEFT is not set: run bin/compare.sh, not this test")
        }));
        let right = PathBuf::from(std::env::var("PARITY_RIGHT").unwrap_or_else(|_| {
            panic!("PARITY_RIGHT is not set: run bin/compare.sh, not this test")
        }));
        let language = std::env::var("PARITY_LANGUAGE").unwrap_or_else(|_| "corpus".into());
        let list = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/known-differences.tsv");
        let known = read_known_differences(&std::fs::read_to_string(&list).expect("the known-differences list"))
            .expect("a well-formed known-differences list");
        let left_cli = std::env::var_os("PARITY_LEFT_CLI").filter(|dir| !dir.is_empty()).map(PathBuf::from);
        let mut outcome = compare_answer_dirs(&left, &right, &known, &language, left_cli.as_deref())
            .unwrap_or_else(|e| panic!("{e}"));
        let facts = corpus_facts();
        let failures = check_correct_answers(&facts, &outcome.right);
        let (judged, better) = split_better(std::mem::take(&mut outcome.differences), &facts,
            &outcome.left, &outcome.right);
        (outcome.differences, outcome.better) = (judged, better);
        for failure in &failures {
            println!("{failure}");
        }
        for (label, list) in [("KNOWN", &outcome.known), ("BETTER", &outcome.better), ("REPORTED", &outcome.reported)] {
            for (diff, reason) in list {
                println!("{label} ({reason}) {diff}");
            }
        }
        for (diff, tag) in &outcome.differences {
            print_judged(&outcome, diff, *tag);
        }
        for (key, reason) in &outcome.skipped {
            println!("SKIPPED {key} ({reason})");
        }
        println!("parity: {} left, {} right, {} differences, {} known, {} skipped, {} unresolved, {} better, {} reported",
            outcome.left.len(), outcome.right.len(), outcome.differences.len(), outcome.known.len(),
            outcome.skipped.len(), outcome.differences.iter().filter(|(_, tag)| tag.is_some()).count(),
            outcome.better.len(), outcome.reported.len());
        write_artifacts(&outcome);
        require_compared(outcome.left.len() + outcome.right.len(),
            &format!("no answers in either set ({} and {})", left.display(), right.display()))
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(outcome.differences.is_empty() && failures.is_empty(),
            "{} differences, {} correctness failures (listed above)", outcome.differences.len(), failures.len());
    }
}
