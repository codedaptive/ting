//! Rule 51 on a CLI help text: it says what the confidence number is.
use super::probability_claim;
use crate::done::{RuleOutcome, RuleVerdict};
use crate::transcript_body::transcript_body;

/// Each helped command, whether its answers show the confidence number, and where its help text is written
/// (develop 7e76bcbf). explore shows `[low confidence <n>]` and impact's JSON `confidence` (rule 49); suspects' JSON
/// edges carry `confidence`; affected's answers mark entries only, never with the number. suspects has a help of
/// its own, `SUSPECTS_HELP`.
const HELPS: [(&str, bool, &str); 4] = [
    ("explore", true, "server crates/cli-nav/src/explore_commands/explore/explore_command.rs:20"),
    ("impact", true, "server crates/cli-nav/src/nav_commands/support/nav_command_help.rs:48"),
    ("affected", false, "server crates/cli-nav/src/explore_commands/affected/parse_affected_command.rs:23"),
    ("suspects", true, "server crates/cli-host/src/tool_forms/suspects/suspects_command.rs:17"),
];

/// One rule 51 verdict on the help answer `id` (`help/<command>`; SPEC-ting-server rule 51): the help of a
/// command whose answers show the number has a line that says the number ranks how an edge was bound (`rank` and
/// `bound`) and `not a probability`; no help calls it a probability otherwise (probability_claim). None for a
/// command HELPS does not list.
pub fn judge_help_note(id: &str, text: &str) -> Option<RuleVerdict> {
    let command = id.strip_prefix("help/")?;
    let (_, shows_number, owner) = HELPS.iter().find(|(name, _, _)| *name == command)?;
    let noted = transcript_body(text).any(|line| {
        let line = line.to_lowercase();
        line.contains("rank") && line.contains("bound") && line.contains("not a probability")
    });
    let (line, outcome) = match probability_claim(text) {
        Some(line) => (Some(line), RuleOutcome::Fail("the help calls the confidence number a probability".to_string())),
        None if *shows_number && !noted => (
            None,
            RuleOutcome::Fail("no line says the confidence number ranks how an edge was bound and is not a probability".into()),
        ),
        None => (None, RuleOutcome::Pass),
    };
    Some(RuleVerdict { rule: 51, answer: id.to_string(), line, outcome, owner: owner.to_string() })
}
