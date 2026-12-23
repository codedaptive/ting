// codechi:test rit
#![cfg(unix)]

use ::host_lock::fault_log::RecordingFaultLog;

use super::call_tool_tests::scripted_server;
use super::request_project_register;
use super::ControlFailure;
use ::shared::test_repo::TempDir;
use serde_json::json;

mod integration {
    use super::*;

    #[test]
    fn zit_request_project_register_sends_one_project_register_and_returns_the_message() {
        let rows = [
            (
                "a message",
                "{\"jsonrpc\":\"2.0\",\"id\":\"projectRegister\",\"result\":{\"message\":\"x\"}}\n",
                Ok("x".to_string()),
            ),
            (
                "a refusal",
                "{\"jsonrpc\":\"2.0\",\"id\":\"projectRegister\",\"error\":{\"code\":-32603,\"message\":\"the base /wt is the folder itself\"}}\n",
                Err(ControlFailure::Failed("the base /wt is the folder itself".into())),
            ),
            (
                "not an answer",
                "{\"jsonrpc\":\"2.0\",\"id\":\"projectRegister\",\"result\":{\"content\":[]}}\n",
                Err(ControlFailure::Failed("the Ting server's answer is not a registration answer".into())),
            ),
        ];
        for (name, reply, expected) in rows {
            let tmp = TempDir::new("request-project-register");
            let server = scripted_server(&tmp.path, reply);
            let got = request_project_register(&tmp.path, &RecordingFaultLog::default());
            assert_eq!(got, expected, "{name}");
            let (hello, sent) = server.join().unwrap();
            assert_eq!(hello["control"], json!(1), "{name}");
            assert_eq!(
                sent,
                json!({"jsonrpc": "2.0", "id": "projectRegister", "method": "ccting/projectRegister",
                    "params": {}}),
                "{name}"
            );
        }
    }
}
