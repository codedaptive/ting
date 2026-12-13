use crate::done::RuleOutcome;
use crate::done::uncertainty::judge_help_note;

/// Rule 51: every tool's help that shows the number says, in one line, that it is a ranking of how the edge was
/// bound and not a probability.
fn zut_judge_help_note() {
    let help = |note: &str| format!("Usage: ccting impact [options] <symbol>\n\nAnalyze what code is affected\n{note}\n--- exit 0 ---\n");
    let note = "Confidence ranks how an edge was bound; it is not a probability.";
    let explore = "server crates/cli-nav/src/explore_commands/explore/explore_command.rs:20";
    let impact = "server crates/cli-nav/src/nav_commands/support/nav_command_help.rs:48";
    let affected = "server crates/cli-nav/src/explore_commands/affected/parse_affected_command.rs:23";
    let suspects = "server crates/cli-host/src/tool_forms/suspects/suspects_command.rs:17";
    for (case, id, text, want) in [
        ("impact with the note", "help/impact", help(note), Some((None, false, impact))),
        ("impact without it", "help/impact", help(""), Some((None, true, impact))),
        ("explore without it", "help/explore", help(""), Some((None, true, explore))),
        ("suspects without it", "help/suspects", help(""), Some((None, true, suspects))),
        ("suspects with the note", "help/suspects", help(note), Some((None, false, suspects))),
        ("affected shows no number: no note owed", "help/affected", help(""), Some((None, false, affected))),
        ("calling it a probability", "help/affected", help("the probability an edge is right"), Some((Some(4), true, affected))),
        ("a command not listed", "help/status", help(""), None),
        ("not a help answer", "impact/q", help(""), None),
    ] {
        let got = judge_help_note(id, &text);
        assert!(got.iter().all(|v| v.rule == 51 && v.answer == id), "{case}");
        let got = got.map(|v| (v.line, matches!(v.outcome, RuleOutcome::Fail(_)), v.owner));
        assert_eq!(got, want.map(|(line, fails, owner)| (line, fails, owner.to_string())), "{case}");
    }
}

case_table! {
    zut_judge_help_note,
}
