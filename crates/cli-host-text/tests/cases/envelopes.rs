use cli_host_text::{is_agent_message, is_cross_session_message, is_task_notification};

#[test]
fn only_a_complete_host_envelope_suppresses_the_prompt() {
    let cases: &[(&str, fn(&str) -> bool)] = &[
        ("agent-message", is_agent_message),
        ("cross-session-message", is_cross_session_message),
        ("task-notification", is_task_notification),
    ];
    for &(tag, detects) in cases {
        let body = "trace AuthService.login\nthen TokenStore.save";
        let full = format!("<{tag}>{body}</{tag}>");
        assert!(detects(&format!("\u{feff} {full}\n")), "{tag}");
        if tag != "task-notification" {
            assert!(detects(&format!("<{tag}\u{feff}from=\"x\">{body}</{tag}>")), "{tag}");
        }
        for prompt in [
            format!("why {full}"), format!("{full} explain"), format!("<{tag}s>{body}</{tag}s>"),
            format!("<{tag}>{body}"), format!("\u{85}{full}"), body.to_string(),
        ] {
            assert!(!detects(&prompt), "{prompt}");
        }
    }
}
