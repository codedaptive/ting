//! Where Tessera prints each kind of answer's entries, for a verdict's owner.
use super::AnswerKind;

/// `<zone> <file>:<line>` of the product line that prints this kind's entry lines (develop 7e76bcbf): explore's
/// Relationships line, impact's and affected's entry with its `[reached only through uncertain edges]`, impact's
/// JSON entry with `uncertainPath`, affected's JSON `uncertainTests`, suspects' JSON edge, and the CLI help table.
pub fn answer_owner(kind: AnswerKind) -> &'static str {
    match kind {
        AnswerKind::ExploreText => "tools crates/tool-explore/src/handlers/explore/build_explore_relationships.rs:19",
        AnswerKind::ImpactMcpText => "tools crates/tool-nav/src/handlers/impact/format_focused_impact.rs:48",
        AnswerKind::ImpactCliText => "server crates/cli-nav/src/nav_commands/graph/print_impact_text.rs:66",
        AnswerKind::ImpactJson => "tools crates/tool-nav/src/handlers/impact/impact_json.rs:82",
        AnswerKind::AffectedText => "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:128",
        AnswerKind::AffectedJson => "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:31",
        AnswerKind::Suspects => "tools crates/tool-suspects/src/suspects/suspects_to_json.rs:34",
        AnswerKind::Help => "server crates/cli-support/src/program_help.rs:142",
    }
}
