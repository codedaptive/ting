//! Judges one scenario transcript's core-answer steps against the fork golden (ADR 0028).
use crate::core_entry::CoreEntry;
use crate::core_verdict::CoreVerdict;
use crate::judge_core_answer::judge_core_answer;
use crate::transcript_body::transcript_body;
use crate::verdict_judgement::VerdictJudgement;

/// How many entries a Different judgement names on each side before `+N more`.
const SHOWN: usize = 5;

/// One entry per `== core <title>` step of `golden`, in golden order, labelled `core <title>`: its answer (the lines
/// after its header up to the next `== ` line, in transcript_body) judged against the side's step with the same
/// header by judge_core_answer. Same is Equal; Differ is Different with the entries only the fork shows and only
/// the side shows (`name file:line`, `none` when a side has none of its own). A step with zero entries (core_entries)
/// on both sides is Different with `no entries` on both, whatever its text: it fails, since a step's answer carries
/// no exit line, so it never said none, and judge_core_answer judges it NoEntries. A side step whose answer is
/// `not run: <reason>` is NotRun; a step the side lacks is NotRun with the side's `scenario not run: <reason>`, else
/// Missing.
pub fn judge_scenario_core(golden: &str, side: &str) -> Vec<(String, VerdictJudgement)> {
    let side_steps = steps(side);
    let scenario_reason = transcript_body(side).find_map(|l| l.strip_prefix("scenario not run: "));
    steps(golden).into_iter()
        .filter_map(|(header, body)| Some((header, header.strip_prefix("core ")?, body)))
        .map(|(header, title, body)| {
            let judgement = match side_steps.iter().find(|(h, _)| *h == header) {
                Some((_, side_body)) => judge_step(&body, side_body),
                None => scenario_reason.map_or(VerdictJudgement::Missing, |r| VerdictJudgement::NotRun(r.into())),
            };
            (format!("core {title}"), judgement)
        })
        .collect()
}

/// Each `== <header>` step of `text` with its answer lines.
fn steps(text: &str) -> Vec<(&str, Vec<&str>)> {
    let mut out: Vec<(&str, Vec<&str>)> = Vec::new();
    for line in transcript_body(text) {
        match (line.strip_prefix("== "), out.last_mut()) {
            (Some(header), _) => out.push((header, Vec::new())),
            (None, Some((_, body))) => body.push(line),
            (None, None) => {}
        }
    }
    out
}

fn judge_step(golden: &[&str], side: &[&str]) -> VerdictJudgement {
    let text: Vec<&&str> = side.iter().filter(|l| !l.trim().is_empty()).collect();
    if let [only] = text.as_slice() {
        if let Some(reason) = only.strip_prefix("not run: ") {
            return VerdictJudgement::NotRun(reason.into());
        }
    }
    match judge_core_answer(&golden.join("\n"), &side.join("\n")) {
        CoreVerdict::Same => VerdictJudgement::Equal,
        CoreVerdict::NoEntries => {
            VerdictJudgement::Different { golden: "no entries".into(), side: "no entries".into() }
        }
        CoreVerdict::Differ { only_left, only_right } => {
            VerdictJudgement::Different { golden: short(&only_left), side: short(&only_right) }
        }
    }
}

/// `name file:line, ...`, at most SHOWN, then `+N more`.
fn short(entries: &[CoreEntry]) -> String {
    if entries.is_empty() {
        return "none".into();
    }
    let mut parts: Vec<String> =
        entries.iter().take(SHOWN).map(|e| format!("{} {}:{}", e.symbol, e.file, e.line)).collect();
    if entries.len() > SHOWN {
        parts.push(format!("+{} more", entries.len() - SHOWN));
    }
    parts.join(", ")
}
