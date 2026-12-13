//! Rule 45 across forms: the CLI command and the MCP tool give the same completeness for the same query.
use super::{completeness_line_details, completeness_owner, completeness_stream, stdout_json, DoneAnswer};
use crate::done::{RuleOutcome, RuleVerdict};

/// One rule 45 verdict per CLI answer `<stem>.cli-<form>` whose MCP answer `<stem>.mcp-<form>` is in `answers`, on
/// the CLI answer: PASS when both give the same reasons' words in the same order (text: its completeness line; JSON:
/// its `completeness.reasons` details), so the same line and the same object. A pair where either gives no
/// completeness is left to the single-answer verdict.
pub fn judge_same_completeness(answers: &[DoneAnswer]) -> Vec<RuleVerdict> {
    answers
        .iter()
        .filter_map(|cli| {
            let (stem, form) = cli.id.split_once(".cli-")?;
            let mcp_id = format!("{stem}.mcp-{form}");
            let mcp = answers.iter().find(|answer| answer.id == mcp_id)?;
            let (cli_says, mcp_says) = (details(cli)?, details(mcp)?);
            let failure = (cli_says != mcp_says).then(|| {
                format!("reasons [{}] where {mcp_id} gives [{}]", cli_says.join("; "), mcp_says.join("; "))
            });
            Some(RuleVerdict {
                rule: 45,
                answer: cli.id.clone(),
                line: None,
                outcome: failure.map_or(RuleOutcome::Pass, RuleOutcome::Fail),
                owner: completeness_owner(cli, stdout_json(cli).is_some()).to_string(),
            })
        })
        .collect()
}

/// The words of each reason the answer gives, in order: its JSON object's details, or its first text completeness
/// line's; None when it gives no completeness.
fn details(answer: &DoneAnswer) -> Option<Vec<String>> {
    if let Some(value) = stdout_json(answer) {
        let reasons = value["completeness"]["reasons"].as_array()?;
        return Some(reasons.iter().map(|r| r["detail"].as_str().unwrap_or_default().to_string()).collect());
    }
    let (lines, _) = completeness_stream(answer);
    let found = lines.iter().find_map(|line| completeness_line_details(line))?;
    Some(found.into_iter().map(str::to_string).collect())
}
