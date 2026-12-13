//! Keep evidence beside mismatches so reports can be read without the raw run.
//!
//! Rows whose reference answer came from the fork's CLI goldens are listed under `## CLI to CLI` and marked `(cli)`
//! in their difference heading, so a reader knows which side of the fork each comparison used. With no such rows the
//! section is left out. Judged differences (the failures) come with their evidence; better and reported ones are
//! listed apart with their reasons, so a reader sees what passed and why.
use crate::difference::Difference;
use crate::parity_outcome::ParityOutcome;
use crate::tally_tools::tally_tools;

pub fn render_parity_report(outcome: &ParityOutcome, date: &str, commit: &str, corpus: Option<&str>) -> String {
    let mut report = format!("# Parity report {date}\n\nTessera commit: {commit}\n");
    if let Some(corpus) = corpus { report.push_str(&format!("Corpus commit: {corpus}\n")); }
    report.push_str("\n## Per tool\n\n| tool | compared | equal | different | known | better | reported | skipped | unresolved |\n|---|---|---|---|---|---|---|---|---|\n");
    for t in tally_tools(outcome) {
        report.push_str(&format!("| {} | {} | {} | {} | {} | {} | {} | {} | {} |\n", t.tool, t.compared, t.equal,
            t.different, t.known, t.better, t.reported, t.skipped, t.k28));
    }
    if !outcome.cli.is_empty() {
        report.push_str(&format!("\n## CLI to CLI ({})\n\n", outcome.cli.len()));
        for key in &outcome.cli { report.push_str(&format!("- {key}\n")); }
    }
    report.push_str(&format!("\n## Judged differences ({})\n\n", outcome.differences.len()));
    for (diff, tag) in &outcome.differences {
        judged(&mut report, outcome, diff, *tag);
    }
    for (title, list) in [("Better", &outcome.better), ("Reported, not judged", &outcome.reported)] {
        report.push_str(&format!("## {title} ({})\n\n", list.len()));
        for (diff, reason) in list { report.push_str(&format!("- {}: {reason}\n", diff.key())); }
        if !list.is_empty() { report.push('\n'); }
    }
    report.push_str(&format!("## Skipped ({})\n\n", outcome.skipped.len()));
    for (key, reason) in &outcome.skipped { report.push_str(&format!("- {key}: {reason}\n")); }
    report
}

/// One judged difference: its heading, both differing lines and the first 3 lines of each answer.
fn judged(report: &mut String, outcome: &ParityOutcome, diff: &Difference, tag: Option<&str>) {
    let key = diff.key();
    let kind = match diff {
        Difference::Differs { line, .. } => format!("DIFFERS line {line}"),
        Difference::MissingLeft { .. } => "MISSING LEFT".into(),
        Difference::MissingRight { .. } => "MISSING RIGHT".into(),
    };
    let source = if outcome.cli.contains(key) { " (cli)" } else { "" };
    report.push_str(&format!("### {key}{source} {kind}"));
    if let Some(tag) = tag { report.push_str(&format!(" [{tag}]")); }
    report.push_str("\n\n");
    if let Difference::Differs { left, right, .. } = diff {
        report.push_str(&format!("- left:  {left:?}\n- right: {right:?}\n\n"));
    }
    for (label, answers) in [("Left", &outcome.left), ("Right", &outcome.right)] {
        report.push_str(&format!("{label}, first 3 lines:\n\n```\n"));
        if let Some(text) = answers.get(key) {
            for line in text.lines().take(3) { report.push_str(line); report.push('\n'); }
        }
        report.push_str("```\n\n");
    }
}
