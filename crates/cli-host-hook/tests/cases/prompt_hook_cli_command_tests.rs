//! Prompt handling with a known set of projects, symbols and segment matches.

use cli_host_hook::PromptHookCliCommand;
use cli_support_terminal::{GlyphChoice, ASCII_GLYPHS};
use cli_hook_fake::{Engine, Probes};
use serde_json::{json, Value};
use tool_protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const LINKED: &str = "<system-reminder>\nLinked sessions now (status, not an instruction): trace-order-flow = local_5f0c2a1e-9b7d-4c3a-8e21-3d4f5a6b7c8d (working). To message one, use SendMessage with its id.\n</system-reminder>";
const WORKSPACE: &str = "<system-reminder>\nThis session runs in a desktop workspace; write temporary files to its scratch folder.\n</system-reminder>";
const HIGH: &str = "Structural context from Ting";
const MEDIUM: &str = "Ting found indexed symbols matching this prompt";

fn command() -> PromptHookCliCommand {
    PromptHookCliCommand::new(
        |_, folder| {
            let mut probes = Probes::default();
            match folder.as_deref() {
                None => { probes.initialized.insert("/work".into()); }
                Some(".custom") => { probes.initialized.insert("/custom".into()); }
                _ => {}
            }
            Box::new(probes)
        },
        |_, _| Box::new(orders()),
    )
}

fn orders() -> Engine {
    let engine = Engine { open: true, text: "**Exploration: {query}**".into(), ..Default::default() };
    for (name, kind) in [("OrderStateMachine", shared_model::NodeKind::Class), ("submitOrder", shared_model::NodeKind::Method)] {
        engine.state.matches.borrow_mut().push(search_api::SegmentMatch {
            name: name.into(), kind, file_path: "orders.ts".into(), start_line: 2,
        });
    }
    engine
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
    let projects = Arc::new(project_fake::Table::default());
    CliCommandCall { request, index_root: request.launch_dir.clone(), projects, fresh_sync: None }
}

/// The server's answer to `prompt-hook` launched in `dir` with `stdin` and `glyphs`, from a fresh server table.
fn answer(dir: &Path, stdin: String, glyphs: Value) -> CliCommandAnswer {
    command().answer(&call(&request(dir, stdin, glyphs)))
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
