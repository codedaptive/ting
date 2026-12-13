//! The language-sample run's Rust step, run by bin/lang-harness.sh through
//! `ccjin run --live tessera-parity-lang` (the check in jin.toml).
//!
//! Ignored so the plain test run never needs a harness run's files. `PARITY_OUTCOMES` names the run's outcome
//! file: one line per language, tab-separated `language`, `state`, `indexed_as`, `raw`, `out`, `subst`, `left`
//! (`-` when there is none). For an answered language it normalises `raw` into `out` (with the `subst`
//! substitutions) and judges the set (judge_lang_run) from its status answer: `status/json`, else the MCP
//! `status/text`. answered_set_verdict then checks correct/<language>.tsv when there is one, one form per fact
//! (split_unchecked_correct); a fact whose forms the run's own `<out>/skipped.tsv` all names is printed as NOT CHECKED
//! and fails the language with "correctness not checked" (answered_verdict). When `left` names a reference set
//! it compares the two folders with compare_answer_dirs, which reads both skipped.tsv files and excuses the known
//! differences (known-differences.tsv, ADR 0001), judges the core answers (ADR 0029, for languages ADR 0028) and moves
//! a judged difference to better when the language's correctness facts show Tessera right where the fork is not
//! (split_better). It prints one line per finding, one per language and the summary, and fails when any language
//! failed; only judged differences count against a language.

#[cfg(test)]
pub(crate) mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::answer_key::AnswerKey;
    use crate::answered_set_verdict::answered_set_verdict;
    use crate::compare_answer_dirs::compare_answer_dirs;
    use crate::correct_answer::CorrectAnswer;
    use crate::judge_lang_run::judge_lang_run;
    use crate::known_difference::KnownDifference;
    use crate::lang_outcome::LangOutcome;
    use crate::lang_summary::lang_summary;
    use crate::load_answer_set::load_answer_set;
    use crate::normalise_answer_dir::normalise_answer_dir;
    use crate::read_correct_answers::read_correct_answers;
    use crate::read_known_differences::read_known_differences;
    use crate::side_substitutions::side_substitutions;
    use crate::skipped_from::skipped_from;
    use crate::split_better::split_better;

    fn parity_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity")
    }

    /// Compares `out` with the reference set `left`, printing each known, better (split_better with the language's
    /// correctness `facts`) and reported difference with its reason, each judged difference (with its unresolved tag on
    /// the heading) and skip; returns the number of judged differences. No CLI reference fills the left set's
    /// skipped rows: the language CLI goldens are at an older fork pin than the MCP set.
    fn compare(lang: &str, left: &str, out: &str, known: &[KnownDifference], facts: &[CorrectAnswer])
        -> Result<usize, String> {
        let outcome = compare_answer_dirs(Path::new(left), Path::new(out), known, lang, None)?;
        let (judged, better) = split_better(outcome.differences, facts, &outcome.left, &outcome.right);
        for (label, list) in [("KNOWN", &outcome.known), ("BETTER", &better), ("REPORTED", &outcome.reported)] {
            for (d, reason) in list {
                println!("  {lang}: {label} ({reason}) {d}");
            }
        }
        for (d, tag) in &judged {
            let text = d.to_string();
            match (tag, text.split_once('\n')) {
                (Some(tag), Some((heading, detail))) => println!("  {lang}: {heading} [{tag}]\n{detail}"),
                _ => println!("  {lang}: {text}"),
            }
        }
        for (key, reason) in &outcome.skipped {
            println!("  {lang}: SKIPPED {key} ({reason})");
        }
        Ok(judged.len())
    }

    /// One answered language: normalise, judge, check the correct answers, compare. Prints each finding.
    fn answered(f: &[&str], known: &[KnownDifference]) -> Result<LangOutcome, String> {
        let (lang, indexed_as, raw, out, subst, left) = (f[0], f[2], f[3], f[4], f[5], f[6]);
        let side = std::env::var("PARITY_SIDE").unwrap_or_else(|_| "fork".into());
        let subst_text = fs::read_to_string(subst).map_err(|e| format!("{subst}: {e}"))?;
        let subs = side_substitutions(&subst_text, &side)?;
        normalise_answer_dir(Path::new(raw), Path::new(out), &subs)
            .map_err(|e| format!("normalise {raw}: {e}"))?;
        let set = load_answer_set(Path::new(out)).map_err(|e| format!("{out}: {e}"))?;
        let status = ["json", "text"]
            .iter()
            .find_map(|query| set.get(&AnswerKey::new("status", query)))
            .map(String::as_str);
        let outcome = judge_lang_run("answered", status, indexed_as);
        if outcome != LangOutcome::Passed {
            return Ok(outcome);
        }
        let correct = parity_dir().join(format!("correct/{lang}.tsv"));
        let correct = if correct.exists() {
            Some((
                read_correct_answers(&fs::read_to_string(&correct).map_err(|e| e.to_string())?)?,
                skipped_from(Path::new(out))?,
            ))
        } else {
            None
        };
        let facts = correct.as_ref().map(|(facts, _)| facts.clone()).unwrap_or_default();
        answered_set_verdict(lang, correct, &set, || {
            if left != "-" {
                compare(lang, left, out, known, &facts)
            } else {
                Ok(0)
            }
        })
    }

    harness_step!(harness_lang,
        "a harness step: bin/lang-harness.sh sets PARITY_OUTCOMES");

    fn drive_step() {
        let path = std::env::var("PARITY_OUTCOMES")
            .expect("PARITY_OUTCOMES is not set: run bin/lang-harness.sh");
        let known_text =
            fs::read_to_string(parity_dir().join("known-differences.tsv")).expect("the known-differences list");
        let known = read_known_differences(&known_text).expect("a well-formed known-differences list");
        let mut outcomes = Vec::new();
        for line in fs::read_to_string(&path)
            .expect("the outcome file")
            .lines()
            .filter(|l| !l.is_empty())
        {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 7, "outcome line '{line}': want 7 fields");
            let outcome = match f[1] {
                "answered" => answered(&f, &known).unwrap_or_else(LangOutcome::Failed),
                state => judge_lang_run(state, None, f[2]),
            };
            println!("lang {}: {outcome}", f[0]);
            outcomes.push(outcome);
        }
        let summary = lang_summary(&outcomes);
        println!("{summary}");
        assert!(
            !outcomes.iter().any(|o| matches!(o, LangOutcome::Failed(_))),
            "{summary}"
        );
    }
}
