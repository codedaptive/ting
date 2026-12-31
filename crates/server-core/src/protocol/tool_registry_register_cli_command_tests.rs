// codechi:test zit
use super::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest, ToolRegistry};
use crate::projects::{open_fake_project, OpenProjects};
use std::path::PathBuf;
use std::sync::Arc;

/// Answers with its label on stdout.
pub(super) struct Labelled(pub &'static str);

impl CliCommand for Labelled {
    fn answer(&self, _: &CliCommandCall<'_>) -> CliCommandAnswer {
        CliCommandAnswer { stdout: self.0.to_string(), ..CliCommandAnswer::default() }
    }
}

pub(super) fn answer_of(registry: &ToolRegistry, name: &str) -> Option<String> {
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
        status_registry: None,
        deadline: crate::deadline::Deadline::unbounded(),
        not_read_in_time: Vec::new(),
        request: &request,
        index_root: PathBuf::from("/r"),
        projects: Arc::new(OpenProjects::new(open_fake_project(), None)),
        layer_state: None,
        queue_place: None,
        index_built: None,
        rebuild_in_progress: false,
        fresh_sync: None,
        savings: None,
    };
    registry.cli_command(name).map(|command| command.answer(&call).stdout)
}

#[test]
fn zut_a_cli_command_is_registered_by_name_replaced_in_place_and_never_listed() {
    let mut registry = ToolRegistry::new();
    registry.register_cli_command("callers", Box::new(Labelled("first")));
    registry.register_cli_command("files", Box::new(Labelled("files")));
    registry.register_cli_command("callers", Box::new(Labelled("second")));
    assert_eq!(answer_of(&registry, "callers").as_deref(), Some("second"));
    assert_eq!(answer_of(&registry, "files").as_deref(), Some("files"));
    assert!(registry.definitions().is_empty());
}
