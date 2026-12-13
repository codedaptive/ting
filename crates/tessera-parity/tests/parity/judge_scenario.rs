//! Judges one scenario transcript's yes/no verdicts against the fork golden.
use crate::transcript_body::transcript_body;
use crate::verdict_judgement::VerdictJudgement;

/// What the side's first `<label>: yes|no` or `<label>: not run: <reason>` line says after the label.
fn side_answer<'a>(side: &'a str, label: &str) -> Option<&'a str> {
    transcript_body(side).find_map(|line| {
        let rest = line.strip_prefix(label)?.strip_prefix(": ")?;
        (matches!(rest, "yes" | "no") || rest.starts_with("not run: ")).then_some(rest)
    })
}

/// One entry per golden verdict line, in golden order: the label and its judgement against `side`.
/// A label the side never answers is not run when the side gives a `scenario not run: <reason>` line, else missing.
pub fn judge_scenario(golden: &str, side: &str) -> Vec<(String, VerdictJudgement)> {
    let scenario_reason = transcript_body(side).find_map(|l| l.strip_prefix("scenario not run: "));
    transcript_body(golden)
        .filter_map(|line| line.rsplit_once(": ").filter(|(_, v)| matches!(*v, "yes" | "no")))
        .map(|(label, verdict)| {
            let judgement = match side_answer(side, label) {
                Some(answer) if answer == verdict => VerdictJudgement::Equal,
                Some(answer) => match answer.strip_prefix("not run: ") {
                    Some(reason) => VerdictJudgement::NotRun(reason.into()),
                    None => VerdictJudgement::Different { golden: verdict.into(), side: answer.into() },
                },
                None => scenario_reason.map_or(VerdictJudgement::Missing, |r| VerdictJudgement::NotRun(r.into())),
            };
            (label.to_string(), judgement)
        })
        .collect()
}
