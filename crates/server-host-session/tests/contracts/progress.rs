use super::writer::build_json;
use ::builder::InitAnswer;
use index_data::{IndexResult, IndexProgress};
use project_fake::open_fake_project;
use server_core::projects::OpenProjects;
use ::server_core_tools::protocol::ToolRegistry;
use ::watch_sync::WatchSyncError;
use serde_json::Value;
use server_host_builder::builder::{ProjectBuilder, ProjectEnsureOutcome};
use server_host_session::engine::Engine;
use server_host_session::protocol::serve_lines;
use server_host_session::protocol::Session;
use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

/// Send two progress reports before returning the build answer.
struct ProgressBuilder;

/// The reports `ProgressBuilder` hands on, as `IndexProgress` reads them off the wire.
const PROGRESS: [&str; 2] = [
    r#"{"phase":"scanning","current":1,"total":0,"currentFile":"a.py"}"#,
    r#"{"phase":"parsing","current":1,"total":2}"#,
];

/// The `ccting/indexWriteEvent` lines `PROGRESS` is sent as, written out by hand.
const PROGRESS_LINES: [&str; 2] = [
    r#"{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase":"scanning","current":1,"total":0,"currentFile":"a.py"}}}}"#,
    r#"{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase":"parsing","current":1,"total":2}}}}"#,
];

fn report(progress: &mut dyn FnMut(&IndexProgress)) {
    PROGRESS.iter().for_each(|line| progress(&serde_json::from_str(line).unwrap()));
}

impl ProjectBuilder for ProgressBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::None { worktree: None, unbuilt: None }
    }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
    fn init_with_progress(
        &self,
        _: &Path,
        _: Option<&str>,
        progress: &mut dyn FnMut(&IndexProgress),
    ) -> Option<Result<InitAnswer, WatchSyncError>> {
        report(progress);
        Some(Ok(InitAnswer::AlreadyInitialized { root: "/r".into() }))
    }
    fn index_with_progress(
        &self,
        _: &Path,
        _: Option<&str>,
        _: bool,
        progress: &mut dyn FnMut(&IndexProgress),
    ) -> Option<Result<IndexResult, WatchSyncError>> {
        report(progress);
        Some(Ok(serde_json::from_value(build_json()).unwrap()))
    }
}

/// A control session over an engine whose builder is `builder`.
fn builder_session(builder: Arc<dyn ProjectBuilder>) -> Session {
    let engine =
        Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)).with_builder(builder);
    Session::shared(None, &[], Arc::new(engine)).with_control_client(true)
}

#[test]
fn a_line_that_is_not_utf8_gets_a_parse_error_and_the_session_goes_on() {
    let session = Session::new(None, &[], ToolRegistry::new());
    let mut input = b"{\"jsonrpc\":\"2.0\",\"id\":1,\xff}\r\n".to_vec();
    input.extend_from_slice(b"{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}\r\n");
    let mut out = Vec::new();
    serve_lines(&session, Cursor::new(input), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let replies: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(replies.len(), 2, "{text}");
    assert_eq!(replies[0]["error"]["code"], Value::from(-32700));
    assert_eq!(replies[1]["id"], Value::from(2));
}

#[test]
fn each_event_line_is_written_before_the_reply_in_order() {
    let session = builder_session(Arc::new(ProgressBuilder));
    let input = r#"{"jsonrpc":"2.0","id":7,"method":"ccting/indexWrite","params":{"root":"/r","op":"init"}}"#;
    let mut out = Vec::new();
    serve_lines(&session, Cursor::new(input), &mut out).unwrap();
    let lines: Vec<Value> =
        String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let reply = serde_json::json!({"jsonrpc":"2.0","id":7,"result":{"routed":true,"result":{"outcome":"alreadyInitialized","root":"/r"}}});
    let mut expected: Vec<Value> = PROGRESS_LINES.iter().map(|l| serde_json::from_str(l).unwrap()).collect();
    expected.push(reply);
    assert_eq!(lines, expected);
}
