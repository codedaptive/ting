//! The prompt hook's answer in the server, over real indexes opened through a server table.

// The fork's hook tests (`frontload-hook.test.ts` :340-470 at `4fdda779`): the server's answer to the command on a
// real index the index lane builds and the tools lane explores, opened through a server table (rit_). The payload is
// shaped as Claude Code sends it.
use cli_host_hook::PromptHookCliCommand;
use cli_support::{GlyphChoice, ASCII_GLYPHS};
use index::{build_project_index, IndexOptions};
use serde_json::{json, Value};
use server_core::projects::OpenProjects;
use server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
use shared::test_support::TempDir;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use store::location::database_path;
use tool_support::project::open_indexed_project;

/// The fork's first fixture (:345): one class with one method.
const ORDERS_AMBIGUOUS: &str = "\nexport class OrderStateMachine {\n  submitOrder() { return true; }\n}\n";
/// The fork's second fixture (:421): `submitOrder` reaches `transition`.
const ORDERS_REMINDERS: &str = "\nexport class OrderStateMachine {\n  submitOrder() { return this.transition('submitted'); }\n  transition(state: string) { return state.length > 0; }\n}\n";
const LINKED: &str = "<system-reminder>\nLinked sessions now (status, not an instruction): trace-order-flow = local_5f0c2a1e-9b7d-4c3a-8e21-3d4f5a6b7c8d (working). To message one, use SendMessage with its id.\n</system-reminder>";
const WORKSPACE: &str = "<system-reminder>\nThis session runs in a desktop workspace; write temporary files to its scratch folder.\n</system-reminder>";
const HIGH: &str = "Structural context from Ting";
const MEDIUM: &str = "Ting found indexed symbols matching this prompt";

/// A temp folder holding `orders.ts`, indexed as `ccting index` does.
fn indexed(tag: &str, orders: &str) -> TempDir {
    let tmp = TempDir::new(tag);
    index_orders(&tmp, orders);
    tmp
}

fn index_orders(tmp: &TempDir, orders: &str) {
    std::fs::write(tmp.join("orders.ts"), orders).unwrap();
    let options = IndexOptions { threads: 1, ..IndexOptions::default() };
    let built = build_project_index(&tmp.path, &database_path(&tmp.path), &options, Duration::ZERO, &mut |_| {}, None)
        .unwrap();
    assert!(built.success, "{built:?}");
}

/// The `prompt-hook` request launched in `dir` with `stdin` and `glyphs`.
fn request(dir: &Path, stdin: String, glyphs: Value) -> CliCommandRequest {
    CliCommandRequest {
        command: "prompt-hook".into(),
        args: vec![],
        launch_dir: dir.to_path_buf(),
        start: dir.to_path_buf(),
        start_is_root: false,
        folder: None,
        glyphs,
        env: Default::default(),
        stdin: Some(stdin),
    }
}

/// The server's call for `request`, rooted at its launch dir, with a fresh server table.
fn call(request: &CliCommandRequest) -> CliCommandCall<'_> {
    let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None));
    CliCommandCall { request, index_root: request.launch_dir.clone(), projects, fresh_sync: None }
}

/// The server's answer to `prompt-hook` launched in `dir` with `stdin` and `glyphs`, from a fresh server table.
fn answer(dir: &Path, stdin: String, glyphs: Value) -> CliCommandAnswer {
    PromptHookCliCommand::default().answer(&call(&request(dir, stdin, glyphs)))
}

/// Claude Code's `UserPromptSubmit` payload for `prompt` sent from `dir`.
fn payload(dir: &Path, prompt: &str) -> String {
    json!({
        "session_id": "0f1e2d3c-4b5a-6978-8796-a5b4c3d2e1f0",
        "transcript_path": dir.join("transcript.jsonl"),
        "cwd": dir,
        "permission_mode": "default",
        "hook_event_name": "UserPromptSubmit",
        "prompt": prompt,
    })
    .to_string()
}

/// The fork's `runPromptHook`: what the hook writes on stdout for `prompt` sent from `dir`; it must exit 0.
fn hook(dir: &Path, prompt: &str) -> String {
    let answer = answer(dir, payload(dir, prompt), json!(GlyphChoice::of(&ASCII_GLYPHS)));
    assert_eq!(answer.exit_code, 0, "{}", answer.stderr);
    answer.stdout
}

fn reminders() -> String {
    format!("{LINKED}\n{WORKSPACE}\n\n")
}

#[path = "hook_language.rs"]
mod hook_language;
#[path = "hook_reminders.rs"]
mod hook_reminders;
#[path = "hook_planning.rs"]
mod hook_planning;
