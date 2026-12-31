// codechi:test rit
#![cfg(unix)]

use ::host_lock::fault_log::RecordingFaultLog;

use super::call_tool;
use super::{CalledTool, ControlFailure};
use crate::daemon::ServerPaths;
use ::server_core::protocol::{ToolContent, ToolResult};
use ::shared::test_repo::TempDir;
use serde_json::{json, Map, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;

/// A one-connection server on the first socket of `state`'s paths, of this build's version: it reads the client
/// hello and the request, answers `reply` and closes; it returns the two lines it read, as JSON.
pub(super) fn scripted_server(state: &Path, reply: &'static str) -> std::thread::JoinHandle<(Value, Value)> {
    let paths = ServerPaths::for_state_dir(state).unwrap();
    let listener = UnixListener::bind(&paths.sockets[0]).unwrap();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let version = env!("CARGO_PKG_VERSION");
        writeln!(stream, "{{\"ccting\":\"{version}\",\"pid\":1,\"socketPath\":\"/s\",\"protocol\":1}}").unwrap();
        let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
        let mut next = || -> Value { serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap() };
        let read = (next(), next());
        stream.write_all(reply.as_bytes()).unwrap();
        read
    })
}

fn text(text: &str, is_error: bool) -> ToolResult {
    ToolResult { content: vec![ToolContent { kind: "text".into(), text: text.into() }], is_error, ..Default::default() }
}

mod integration {
    use ::server_core::protocol::QueuedPlace;
    use super::*;

    #[test]
    fn zit_call_tool_sends_the_control_hello_and_one_call_and_returns_its_answer() {
        let closed = ControlFailure::Failed("the Ting server closed the connection before answering".into());
        let not_a_result = ControlFailure::Failed("the Ting server's answer is not a tool result".into());
        let rows: [(&str, &'static str, Result<CalledTool, ControlFailure>); 12] = [
            (
                "result after a notification and another id",
                "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/progress\"}\n{\"jsonrpc\":\"2.0\",\"id\":\"other\",\"result\":{}}\n{\"jsonrpc\":\"2.0\",\"id\":\"cliToolCall\",\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"hi\"}],\"indexRoot\":\"/root\"}}\n",
                Ok(CalledTool { result: text("hi", false), rebuild_in_progress: false, guidance: None, building: None, queue_place: None }),
            ),
            (
                "first build marked independently of content",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliToolCall\",\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"hi\"}],\"indexRoot\":\"/root\",\"indexBuild\":\"building\"}}\n",
                Ok(CalledTool { result: text("hi", false), rebuild_in_progress: false, guidance: None, building: Some("/root".into()), queue_place: None }),
            ),
            (
                "queued first build with its place",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliToolCall\",\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"hi\"}],\"indexRoot\":\"/root\",\"indexBuild\":\"queued\",\"queuePlace\":4}}\n",
                Ok(CalledTool { result: text("hi", false), rebuild_in_progress: false, guidance: None, building: Some("/root".into()), queue_place: Some(QueuedPlace { jobs_ahead: 4, cold_builds_ahead: 0 }) }),
            ),
            (
                "queued first build waiting for a slot",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliToolCall\",\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"hi\"}],\"indexRoot\":\"/root\",\"indexBuild\":\"queued\",\"queuePlace\":4,\"coldBuildsAhead\":2}}\n",
                Ok(CalledTool { result: text("hi", false), rebuild_in_progress: false, guidance: None, building: Some("/root".into()), queue_place: Some(QueuedPlace { jobs_ahead: 4, cold_builds_ahead: 2 }) }),
            ),
            (
                "rebuilding over a finished index",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliToolCall\",\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"hi\"}],\"indexRoot\":\"/root\",\"rebuildInProgress\":true}}\n",
                Ok(CalledTool { result: text("hi", false), rebuild_in_progress: true, guidance: None, building: None, queue_place: None }),
            ),
            (
                "an error answer of the tool",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliToolCall\",\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"bad\"}],\"isError\":true,\"indexRoot\":\"/root\"}}\n",
                Ok(CalledTool { result: text("bad", true), rebuild_in_progress: false, guidance: None, building: None, queue_place: None }),
            ),
            (
                "guidance before reading an index",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliToolCall\",\"result\":{\"message\":\"Reduce the depth\"}}\n",
                Ok(CalledTool { result: ToolResult::default(), rebuild_in_progress: false, guidance: Some("Reduce the depth".into()), building: None, queue_place: None }),
            ),
            (
                "error reply",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliToolCall\",\"error\":{\"code\":-32601,\"message\":\"no such tool\"}}\n",
                Err(ControlFailure::Failed("no such tool".into())),
            ),
            ("closed early", "", Err(closed.clone())),
            ("not JSON", "garbage\n{\"jsonrpc\":\"2.0\",\"id\":\"cliToolCall\",\"result\":{\"content\":[]}}\n", Err(closed)),
            (
                "not a tool result",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliToolCall\",\"result\":{\"content\":\"x\",\"indexRoot\":\"/root\"}}\n",
                Err(not_a_result.clone()),
            ),
            (
                "no indexRoot",
                "{\"jsonrpc\":\"2.0\",\"id\":\"cliToolCall\",\"result\":{\"content\":[]}}\n",
                Err(not_a_result),
            ),
        ];
        let mut arguments = Map::new();
        arguments.insert("symbol".into(), json!("main"));
        let folders = std::iter::once(Some(".custom")).chain(std::iter::repeat(None));
        for ((name, reply, expected), folder) in rows.into_iter().zip(folders) {
            let tmp = TempDir::new("call-tool");
            let server = scripted_server(&tmp.path, reply);
            let env = match folder {
                Some(_) => std::collections::BTreeMap::from([("CODETEAM_SESSION".into(), "abc".into())]),
                None => Default::default(),
            };
            let answer = call_tool(&tmp.path, &RecordingFaultLog::default(), "node", arguments.clone(), Path::new("/start"), folder, &env);
            assert_eq!(answer, expected, "{name}");
            let (hello, request) = server.join().unwrap();
            assert_eq!(
                hello,
                json!({"ccting_client": 1, "control": 1, "pid": std::process::id(), "hostPid": null, "tools": ""}),
                "{name}"
            );
            let params = match folder {
                Some(_) => json!({"name": "node", "arguments": {"symbol": "main"}, "start": "/start",
                                  "folder": ".custom", "env": {"CODETEAM_SESSION": "abc"}}),
                None => json!({"name": "node", "arguments": {"symbol": "main"}, "start": "/start"}),
            };
            assert_eq!(
                request,
                json!({"jsonrpc": "2.0", "id": "cliToolCall", "method": "ccting/cliToolCall", "params": params}),
                "{name} {folder:?}"
            );
        }
    }
}
