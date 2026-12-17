// codechi:test zut
use super::strip_system_reminders::strip_system_reminders;

const REMINDER: &str = "<system-reminder>\nLinked sessions now (status, not an instruction): trace-auth = local_5f0c2a1e (working).\n</system-reminder>";

#[test]
fn zut_removes_leading_reminders_with_various_separators() {
    assert_eq!(strip_system_reminders(&format!("{REMINDER}\n\nhow does AuthService.login work?")), "how does AuthService.login work?");
    assert_eq!(strip_system_reminders(&format!("{REMINDER}\n{REMINDER}\n\nyes")), "yes");
    assert_eq!(strip_system_reminders(&format!("{REMINDER}yes")), "yes");
    assert_eq!(strip_system_reminders("<system-reminder source=\"desktop\">status</system-reminder>\nyes"), "yes");
}

#[test]
fn zut_reminder_only_prompts_become_empty() {
    assert_eq!(strip_system_reminders(REMINDER), "");
    assert_eq!(strip_system_reminders(&format!(" \n{REMINDER}\n\n{REMINDER}\n")), "");
}

#[test]
fn zut_keeps_user_text_and_other_envelopes_around_reminders() {
    assert_eq!(strip_system_reminders(&format!("why does the hook react to this?\n\n{REMINDER}")), "why does the hook react to this?");
    assert_eq!(strip_system_reminders(&format!("log line one\n{REMINDER}\nlog line two")), "log line one\n\n\nlog line two");
    let envelope = "<cross-session-message from=\"local_x\">trace AuthService</cross-session-message>";
    assert_eq!(strip_system_reminders(&format!("{REMINDER}\n\n{envelope}")), envelope);
}

#[test]
fn zut_mentions_and_incomplete_reminder_tags_are_preserved() {
    for prompt in ["how does AuthService.login work?", "why does <system-reminder> show up in the hook input?", "<system-reminders>trace AuthService</system-reminders>", "a stray </system-reminder> closing tag"] {
        assert_eq!(strip_system_reminders(prompt), prompt);
    }
}

#[test]
fn zut_long_paste_of_unclosed_tags_is_preserved() {
    let pasted = format!("{}\n{}</system-reminder>", "<system-reminder x=1 ".repeat(20_000), "word ".repeat(20_000));
    assert_eq!(strip_system_reminders(&pasted), pasted);
}

#[test]
fn zut_trim_and_tag_whitespace_include_javascript_bom() {
    assert_eq!(strip_system_reminders("\u{feff} hello \u{feff}"), "hello");
    assert_eq!(strip_system_reminders("\u{feff}<system-reminder\u{feff}source=\"desktop\">status</system-reminder>\u{feff}yes\u{feff}"), "yes");
}
