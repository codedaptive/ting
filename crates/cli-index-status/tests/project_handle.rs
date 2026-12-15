use cli_index_status::StatusCliCommand;
use cli_support_terminal::{GlyphChoice, ASCII_GLYPHS};
use tool_protocol::{CliCommand, CliCommandCall, CliCommandRequest};

#[test]
fn unavailable_folder_reports_the_opener_error() {
    let request: CliCommandRequest = serde_json::from_value(serde_json::json!({
        "command": "status", "args": [], "folder": "bad",
        "start": "/fixture", "launchDir": "/fixture",
        "glyphs": GlyphChoice::of(&ASCII_GLYPHS),
    })).unwrap();
    let answer = StatusCliCommand {
        mismatch: |_, _| None,
        read: |_, _, _, _| panic!("open failed"),
    }.answer(&CliCommandCall {
        request: &request,
        index_root: request.start.clone(),
        projects: std::sync::Arc::new(project_fake::Table::default()),
        fresh_sync: None,
    });
    assert_eq!(answer.exit_code, 1, "{answer:?}");
    assert!(answer.stderr.contains("unavailable: bad"), "{answer:?}");
    assert!(answer.stdout.is_empty());
}
