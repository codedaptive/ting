use super::*;

#[test]
fn rit_short_reply_after_reminders_is_silent() {
    let root = Path::new("/work");
    assert_eq!(hook(root, "yes"), "");
    assert_eq!(hook(root, &format!("{}yes", reminders())), "");
}

#[test]
fn rit_explores_what_the_user_typed_not_the_reminders() {
    let root = Path::new("/work");
    let output = hook(root, &format!("{}how does submitOrder reach transition?", reminders()));
    assert!(output.contains(HIGH), "{output}");
    assert!(output.contains("**Exploration: how does submitOrder reach transition?**"), "{output}");
    assert!(!output.contains("Linked sessions"), "{output}");
    assert!(!output.contains("trace-order-flow"), "{output}");
}

#[test]
fn rit_prose_naming_indexed_symbols_after_reminders_gets_medium() {
    let root = Path::new("/work");
    let output = hook(root, &format!("{LINKED}\n\nstate machine"));
    assert!(output.contains(MEDIUM), "{output}");
    assert!(output.contains("OrderStateMachine"), "{output}");
    assert!(!output.contains(HIGH), "{output}");
}

#[test]
fn rit_envelopes_behind_reminders_are_silent() {
    let root = Path::new("/work");
    for (label, envelope) in [
        ("a message from another session", "<cross-session-message from=\"local_9a8b7c6d-1e2f-4a3b-9c8d-7e6f5a4b3c2d\" name=\"trace-order-flow\">\nI traced how OrderStateMachine.submitOrder() reaches transition(). Ready for review.\n</cross-session-message>"),
        ("a task notification", "<task-notification>\n<task-id>b7d3k2</task-id>\n<status>completed</status>\n<summary>Background command \"trace submitOrder flow\" completed (exit code 0)</summary>\n</task-notification>"),
        ("a subagent hand-back", "<agent-message from=\"agent-7f3e\">\n[Subagent hand-back] submitOrder() calls transition() on OrderStateMachine.\n</agent-message>"),
    ] {
        assert_eq!(hook(root, &format!("{LINKED}\n\n{envelope}")), "", "{label} behind the linked reminder");
        assert_eq!(hook(root, &format!("{}{envelope}", reminders())), "", "{label} behind both reminders");
    }
}
