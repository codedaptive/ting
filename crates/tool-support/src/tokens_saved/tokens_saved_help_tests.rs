// codechi:test rit
use super::TOKENS_SAVED_HELP;

#[test]
fn tokens_saved_help_names_the_line_the_estimate_the_switch_and_the_log() {
    let rows = [
        ("[ccting] saved ≈ N tokens (estimate)", true),
        ("characters / 4", true),
        ("savings_line", true),
        ("CCTING_TOKENS_SAVED", true),
        ("savings.jsonl", true),
        ("tell the user", false),
        ("🌱", false),
    ];
    for (token, present) in rows {
        assert_eq!(TOKENS_SAVED_HELP.contains(token), present, "{token}");
    }
}
