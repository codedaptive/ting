use crate::done::uncertainty::{answer_owner, AnswerKind};

/// The owners are the develop source's lines that print each shape (read at develop 7e76bcbf).
fn zut_answer_owner() {
    for (kind, want) in [
        (AnswerKind::ExploreText, "tools crates/tool-explore/src/handlers/explore/build_explore_relationships.rs:19"),
        (AnswerKind::ImpactMcpText, "tools crates/tool-nav/src/handlers/impact/format_focused_impact.rs:48"),
        (AnswerKind::ImpactCliText, "server crates/cli-nav/src/nav_commands/graph/print_impact_text.rs:66"),
        (AnswerKind::ImpactJson, "tools crates/tool-nav/src/handlers/impact/impact_json.rs:82"),
        (AnswerKind::AffectedText, "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:128"),
        (AnswerKind::AffectedJson, "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:31"),
        (AnswerKind::Suspects, "tools crates/tool-suspects/src/suspects/suspects_to_json.rs:34"),
        (AnswerKind::Help, "server crates/cli-support/src/program_help.rs:142"),
    ] {
        assert_eq!(answer_owner(kind), want, "{kind:?}");
    }
}

case_table! {
    zut_answer_owner,
}
