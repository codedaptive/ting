// codechi:test zit
use super::builder_client_test_support::{script, ANSWERING};
use super::BuilderClient;
use ::builder::EnsureOutcome;

mod integration {
    use super::*;

    #[test]
    fn a_ready_answer_is_held_for_a_restarted_builder() {
        let (options, _) = script(ANSWERING);
        let client = BuilderClient::start(options);
        assert_eq!(client.ensure("/x/r", Some("/x")), EnsureOutcome::Ready { root: "/x/r".into() });
        assert_eq!(client.shared.lock().held.get(&("/x/r".to_string(), None)), Some(&("/x/r".to_string(), None)));
    }

    #[test]
    fn untracked_outcomes_survive_the_builder_reply_without_tracking_a_root() {
        for (wire, expected) in [
            (serde_json::json!({"kind": "none", "worktree": "/x/w"}), None),
            (serde_json::json!({"kind": "none", "unbuilt": {"root": "/x/r"}}), None),
            (serde_json::json!({"kind": "none", "unbuilt": {"root": "/x/r", "unsafe": "your home directory"}}), None),
            (serde_json::json!({"kind": "failed", "message": "/x/b is gone"}),
                Some(EnsureOutcome::Failed { message: "/x/b is gone".into() })),
        ] {
            let reply = serde_json::json!({"id": 1, "ok": true, "result": wire});
            let program = format!(
                "printf '%s\\n' '{{\"op\":\"ready\",\"pid\":1}}'; read -r line; \
                 printf '%s\\n' '{reply}'; while read -r line; do :; done"
            );
            let (options, _) = script(&program);
            let client = BuilderClient::start(options);
            let outcome = client.ensure("/x/r", None);
            if let Some(expected) = expected {
                assert_eq!(outcome, expected);
            } else {
                assert_eq!(serde_json::to_value(outcome).unwrap(), wire);
            }
            assert!(client.shared.lock().held.is_empty());
            assert!(client.shared.lock().building.is_empty());
            client.stop();
        }
    }

    #[test]
    fn an_unreadable_answer_is_none() {
        let reply = r#"printf '{"op":"ready","pid":1}\n'; read -r line; printf '{"id":1,"ok":true,"result":{"kind":"odd"}}\n'; read -r line"#;
        let (options, logged) = script(reply);
        let client = BuilderClient::start(options);
        assert_eq!(client.ensure("/x/r", None), EnsureOutcome::NoIndex { worktree: None, unbuilt: None });
        assert!(logged.wait_for("ensure of /x/r failed: an unreadable answer", 1));
        assert!(client.shared.lock().held.is_empty());
    }
}
