// codechi:test rit
#![cfg(unix)]

use ::host_lock::fault_log::RecordingFaultLog;

use super::ask_cli_command;
use super::call_tool_tests::scripted_server;
use super::ControlFailure;
use ::server_core::protocol::{CliCommandAnswer, CliCommandRequest};
use ::shared::test_repo::TempDir;
use serde_json::json;
use std::path::PathBuf;

mod integration {
    use super::*;

    #[test]
    fn zit_ask_cli_command_sends_one_cli_command_and_returns_its_answer() {
        let answer = CliCommandAnswer { stdout: "out\n".into(), stderr: "err\n".into(), exit_code: 2, ..Default::default() };
        let rows: [(&str, &'static str, Result<CliCommandAnswer, ControlFailure>); 3] = [
            (
                "an answer",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliCommand\",\"result\":{\"stdout\":\"out\\n\",\"stderr\":\"err\\n\",\"exitCode\":2}}\n",
                Ok(answer),
            ),
            (
                "not initialized",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliCommand\",\"error\":{\"code\":-32602,\"message\":\"m\",\"data\":{\"errorName\":\"notInitialized\"}}}\n",
                Err(ControlFailure::NotInitialized),
            ),
            (
                "not a command answer",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliCommand\",\"result\":{\"content\":[]}}\n",
                Err(ControlFailure::Failed("the Ting server's answer is not a command answer".into())),
            ),
        ];
        let request = CliCommandRequest {
            command: "callers".into(),
            args: vec!["main".into()],
            launch_dir: PathBuf::from("/launch"),
            start: PathBuf::from("/launch/sub"),
            start_is_root: false,
            folder: None,
            glyphs: json!(null),
            env: Default::default(),
            stdin: None,
        };
        for (name, reply, expected) in rows {
            let tmp = TempDir::new("ask-cli-command");
            let server = scripted_server(&tmp.path, reply);
            assert_eq!(ask_cli_command(&tmp.path, &RecordingFaultLog::default(), &request), expected, "{name}");
            let (hello, sent) = server.join().unwrap();
            assert_eq!(hello["control"], json!(1), "{name}");
            assert_eq!(
                sent,
                json!({"jsonrpc": "2.0", "id": "cliCommand", "method": "ccting/cliCommand", "params": {
                    "command": "callers", "args": ["main"], "launchDir": "/launch", "start": "/launch/sub", "startIsRoot": false,
                    "glyphs": null, "env": {}, "stdin": null
                }}),
                "{name}"
            );
        }
    }
}
