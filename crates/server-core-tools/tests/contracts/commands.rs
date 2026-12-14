use project_fake::Table;
use server_core_tools::protocol::ToolRegistry;
use tool_protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
use std::path::PathBuf;
use std::sync::Arc;

/// Answers with its label on stdout.
struct Labelled(pub &'static str);

impl CliCommand for Labelled {
    fn answer(&self, _: &CliCommandCall<'_>) -> CliCommandAnswer {
        CliCommandAnswer { stdout: self.0.to_string(), ..CliCommandAnswer::default() }
    }
}

/// The stdout of the command `registry` holds under `name`, or None.
fn answer_of(registry: &ToolRegistry, name: &str) -> Option<String> {
    let request = CliCommandRequest {
        command: name.into(),
        args: Vec::new(),
        launch_dir: PathBuf::from("/l"),
        start: PathBuf::from("/l"),
        start_is_root: false,
        folder: None,
        glyphs: serde_json::Value::Null,
        env: Default::default(),
        stdin: None,
    };
    let call = CliCommandCall {
        request: &request,
        index_root: PathBuf::from("/r"),
        projects: Arc::new(Table::default()),
        fresh_sync: None,
    };
    registry.cli_command(name).map(|command| {
        tool_protocol::contracts::cli_command(command, &request, false, None);
        command.answer(&call).stdout
    })
}

#[test]
fn a_cli_command_is_registered_by_name_replaced_in_place_and_never_listed() {
    let mut registry = ToolRegistry::new();
    registry.register_cli_command("callers", Box::new(Labelled("first")));
    registry.register_cli_command("files", Box::new(Labelled("files")));
    registry.register_cli_command("callers", Box::new(Labelled("second")));
    assert_eq!(answer_of(&registry, "callers").as_deref(), Some("second"));
    assert_eq!(answer_of(&registry, "files").as_deref(), Some("files"));
    assert_eq!(registry.cli_command_names(), ["callers", "files"]);
    assert!(registry.definitions().is_empty());
}
