// codechi:test zut
use super::is_task_notification::is_task_notification;

#[test]
fn zut_complete_task_notification_envelopes_are_detected() {
    assert!(is_task_notification("<task-notification>trace AuthService login flow</task-notification>"));
    assert!(is_task_notification(" <task-notification>\n<task-id>abc</task-id>\n<summary>done</summary>\n</task-notification>\n"));
}

#[test]
fn zut_mentioning_task_notification_does_not_suppress_question() {
    for prompt in ["Why does <task-notification>trace</task-notification> trigger the hook?", "<task-notification>trace</task-notification> Explain this.", "<other-tag>trace AuthService</other-tag>", "trace AuthService login"] {
        assert!(!is_task_notification(prompt), "{prompt}");
    }
}

#[test]
fn zut_task_notification_accepts_javascript_bom_whitespace() {
    assert!(is_task_notification("\u{feff}<task-notification>done</task-notification>\u{feff}"));
    assert!(!is_task_notification("<task-notification>done</task-notification>\nquestion"));
}
