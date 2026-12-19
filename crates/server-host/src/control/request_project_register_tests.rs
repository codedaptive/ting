// codechi:test rit
#![cfg(unix)]

use ::host_lock::fault_log::RecordingFaultLog;

use super::call_tool_tests::scripted_server;
use super::request_project_register;
use super::ControlFailure;
use ::builder::registry::{ProjectKind, RegisteredProject};
use ::shared::test_repo::TempDir;
use serde_json::json;
use std::path::Path;

mod integration {
    use super::*;

    #[test]
    fn zit_request_project_register_sends_one_project_register_and_returns_the_record() {
        let record = RegisteredProject {
            root: "/wt".into(),
            common_dir: Some("/repo/.git".into()),
            flags: 0,
            registered_at: "2026-12-03T00:00:00Z".into(),
            seed_nonce: None,
        };
        let rows: [(&str, &'static str, Result<RegisteredProject, ControlFailure>); 3] = [
            (
                "a record",
                "{\"jsonrpc\":\"2.0\",\"id\":\"projectRegister\",\"result\":{\"root\":\"/wt\",\"commonDir\":\"/repo/.git\",\"flags\":0,\"registeredAt\":\"2026-12-03T00:00:00Z\"}}\n",
                Ok(record),
            ),
            (
                "a refusal",
                "{\"jsonrpc\":\"2.0\",\"id\":\"projectRegister\",\"error\":{\"code\":-32603,\"message\":\"the base /wt is the folder itself\"}}\n",
                Err(ControlFailure::Failed("the base /wt is the folder itself".into())),
            ),
            (
                "not a record",
                "{\"jsonrpc\":\"2.0\",\"id\":\"projectRegister\",\"result\":{\"content\":[]}}\n",
                Err(ControlFailure::Failed("the Ting server's answer is not a registration record".into())),
            ),
        ];
        for (name, reply, expected) in rows {
            let tmp = TempDir::new("request-project-register");
            let server = scripted_server(&tmp.path, reply);
            let got = request_project_register(&tmp.path, &RecordingFaultLog::default(), Path::new("/wt"), "/repo", ProjectKind::Overlay, None);
            assert_eq!(got, expected, "{name}");
            let (hello, sent) = server.join().unwrap();
            assert_eq!(hello["control"], json!(1), "{name}");
            assert_eq!(
                sent,
                json!({"jsonrpc": "2.0", "id": "projectRegister", "method": "ccting/projectRegister",
                    "params": {"root": "/wt", "base": "/repo", "kind": "overlay"}}),
                "{name}"
            );
        }
    }
}
