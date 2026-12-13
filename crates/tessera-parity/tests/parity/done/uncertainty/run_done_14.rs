//! The Done 14 check's Rust step (SPEC-ting-server rules 49 to 51): bin/done-14.sh runs it once as
//! `ccjin run --live tessera-parity-done-14` (jin.toml) on its answers.
//!
//! Ignored so the plain test run never needs a harness run's answers. `PARITY_DONE_ANSWERS` names the folder of raw
//! answers, `<tool>/<name>.txt` in lib.sh's capture form, each judged as `<tool>/<name>` (kind_of_answer; a tool part
//! forms.tsv does not use is skipped), and `confidences.txt`, every distinct confidence the clone's index records,
//! one per line. `PARITY_DONE_DOCS` names the judged commit's docs/lanes/resolve.md, which bin/done-14.sh extracts,
//! or the caller's own file. Every answer is judged on the rules its kind carries: explore on 49, 50 (against suspects) and 51's wording; impact and affected text on 49 and
//! 51's wording, and on 50 against the JSON answer of the same query (`<id>-json`) when there is one; impact JSON on
//! 49, 50 and 51's wording; affected JSON on 49; each help on 51; the document on 51, against the index's values (a
//! missing or empty confidences.txt leaves that verdict NOT RUN). A suspects answer that is not
//! a suspects JSON object is a rule 50 FAIL, and explore is then not judged against it. It prints
//! render_verdicts(14, ..) and writes it to `PARITY_DONE_REPORT` when that is set. It panics on an input error before
//! the summary (an unset variable, an unreadable file, no answers); after writing and printing, it fails when any
//! verdict is a FAIL.

#[cfg(test)]
pub(crate) mod entry {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::Path;

    use crate::done::uncertainty::*;
    use crate::done::{fail_judged, render_verdicts, RuleOutcome, RuleVerdict};

    /// Every answer under `dir`, by id `<tool>/<name>`.
    fn read_answers(dir: &Path) -> BTreeMap<String, String> {
        let read_dir = |dir: &Path| fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        let mut answers = BTreeMap::new();
        for tool in read_dir(dir).map(|entry| entry.unwrap_or_else(|e| panic!("{}: {e}", dir.display())).path()) {
            if !tool.is_dir() {
                continue;
            }
            for path in read_dir(&tool).map(|entry| entry.unwrap_or_else(|e| panic!("{}: {e}", tool.display())).path()) {
                let (Some(name), Some("txt")) = (path.file_stem(), path.extension().and_then(|e| e.to_str())) else {
                    continue;
                };
                let id = format!("{}/{}", tool.file_name().unwrap_or_default().to_string_lossy(), name.to_string_lossy());
                answers.insert(id, fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
            }
        }
        answers
    }

    /// The verdicts on one answer of `kind`.
    fn judge(id: &str, kind: AnswerKind, text: &str, answers: &BTreeMap<String, String>, suspects: Option<&SuspectEdges>) -> Vec<RuleVerdict> {
        let mut verdicts = judge_text_marks(id, kind, text);
        let json_form = answers.get(&format!("{id}-json"));
        match kind {
            AnswerKind::ExploreText => verdicts.extend(suspects.map(|s| judge_explore_agreement(id, text, s))),
            AnswerKind::ImpactMcpText | AnswerKind::ImpactCliText => {
                verdicts.extend(json_form.map(|json| judge_impact_forms(id, kind, text, json)));
            }
            AnswerKind::AffectedText => verdicts.extend(json_form.map(|json| judge_affected_forms(id, text, json))),
            AnswerKind::ImpactJson => {
                verdicts.extend(judge_impact_json(id, text));
                verdicts.push(judge_impact_agreement(id, text, suspects));
            }
            AnswerKind::AffectedJson => return vec![judge_affected_json(id, text)],
            AnswerKind::Help => return judge_help_note(id, text).into_iter().collect(),
            AnswerKind::Suspects => {
                let outcome = match suspects {
                    Some(_) => RuleOutcome::Pass,
                    None => RuleOutcome::Fail("not a suspects JSON object".into()),
                };
                let owner = answer_owner(kind).to_string();
                return vec![RuleVerdict { rule: 50, answer: id.to_string(), line: None, outcome, owner }];
            }
        }
        verdicts.push(judge_probability_words(id, kind, text));
        verdicts
    }

    harness_step!(harness_done_14,
        "a harness step: bin/done-14.sh runs it once");

    fn drive_step() {
        let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
        let dir = var("PARITY_DONE_ANSWERS");
        let answers = read_answers(Path::new(&dir));
        assert!(!answers.is_empty(), "PARITY_DONE_ANSWERS holds no answers");
        let docs = var("PARITY_DONE_DOCS");
        let doc = fs::read_to_string(&docs).unwrap_or_else(|e| panic!("{docs}: {e}"));
        let kinds: Vec<(&str, AnswerKind, &str)> = answers
            .iter()
            .filter_map(|(id, text)| Some((id.as_str(), kind_of_answer(id, text)?, text.as_str())))
            .collect();
        let suspects = kinds
            .iter()
            .find(|(_, kind, _)| *kind == AnswerKind::Suspects)
            .and_then(|(_, _, text)| read_suspect_edges(text));
        let mut verdicts: Vec<RuleVerdict> = kinds
            .iter()
            .flat_map(|(id, kind, text)| judge(id, *kind, text, &answers, suspects.as_ref()))
            .collect();
        let confidences = fs::read_to_string(Path::new(&dir).join("confidences.txt")).unwrap_or_default();
        let recorded: Vec<&str> = confidences.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        verdicts.push(judge_confidence_doc(&doc, &recorded));
        let report = render_verdicts(14, &verdicts);
        print!("{report}");
        if let Ok(path) = std::env::var("PARITY_DONE_REPORT") {
            fs::write(&path, &report).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        fail_judged("done-14", verdicts.iter().filter(|v| matches!(v.outcome, RuleOutcome::Fail(_))).count());
    }
}
