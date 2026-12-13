//! The Done 11 report in Markdown.
use super::{summary_line, XiuOutcome, XiuVerdict};

/// The longest answer the table shows, in characters.
const ANSWER_CHARS: usize = 200;

/// The title, `Run: <version>`, one table row per verdict in the order given, then the summary line. An answer is
/// cut to 200 characters, then `|` is escaped and line breaks become spaces so a row stays one table row; a PASS
/// row leaves the owner empty.
pub fn render_done_11(version: &str, verdicts: &[XiuVerdict]) -> String {
    let mut report = format!(
        "# Done 11: the Xiu contract (SPEC-ting-xiu.md)\n\nRun: {version}\n\n\
         | Requirement | Spec | Result | Answer | Owner |\n|---|---|---|---|---|\n"
    );
    for verdict in verdicts {
        let answer: String = verdict
            .answer
            .chars()
            .take(ANSWER_CHARS)
            .map(|c| match c {
                '\n' | '\r' => " ".to_string(),
                '|' => "\\|".to_string(),
                c => c.to_string(),
            })
            .collect();
        let owner = match verdict.outcome {
            XiuOutcome::Pass => String::new(),
            _ => verdict.owner.to_string(),
        };
        report.push_str(&format!(
            "| {} | {} | {} | {answer} | {owner} |\n",
            verdict.id, verdict.spec_line, verdict.outcome
        ));
    }
    report.push('\n');
    report.push_str(&summary_line(verdicts));
    report.push('\n');
    report
}
