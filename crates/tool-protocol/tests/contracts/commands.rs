use super::cli::minimal;
use tool_protocol::contracts;
use project_fake::Table;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tool_protocol::{
    CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest, CliIndexGate, Projects,
};

struct Command;

impl CliCommand for Command {
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        match call
            .projects
            .open_in(&call.index_root, call.request.folder.as_deref())
        {
            Ok(project) => CliCommandAnswer {
                stdout: project.root().display().to_string(),
                ..Default::default()
            },
            Err(stderr) => CliCommandAnswer {
                stderr,
                exit_code: 1,
                ..Default::default()
            },
        }
    }
}

struct Picker;

impl CliCommand for Picker {
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        Command.answer(call)
    }

    fn picks_its_own_index(&self) -> bool {
        true
    }

    fn own_index_root(&self, request: &CliCommandRequest) -> Option<PathBuf> {
        request.start_is_root.then(|| request.start.clone())
    }
}

#[test]
fn answers() {
    let request = serde_json::from_value(minimal()).unwrap();
    for command in [&Command as &dyn CliCommand, &Picker] {
        let mut call = CliCommandCall {
            request: &request,
            index_root: "/repo".into(),
            projects: Arc::new(Table::at("/repo", None)),
            fresh_sync: None,
        };
        let answer = command.answer(&call);
        assert_eq!((answer.stdout.as_str(), answer.exit_code), ("/repo", 0));
        call.index_root = "/closed".into();
        let answer = command.answer(&call);
        assert_eq!(answer.exit_code, 1);
        assert_eq!(answer.stderr, call.projects.open(&call.index_root).err().unwrap());
    }
}

#[test]
fn selection() {
    let mut request: CliCommandRequest = serde_json::from_value(minimal()).unwrap();
    contracts::cli_command(&Command, &request, false, None);
    contracts::cli_command(&Picker, &request, true, None);
    request.start_is_root = true;
    contracts::cli_command(&Picker, &request, true, Some(&request.start));
}

struct Gate;

impl CliIndexGate for Gate {
    fn uncovered(
        &self,
        tool: &str,
        start: &Path,
        root: &Path,
        folder: Option<&str>,
        projects: &dyn Projects,
    ) -> bool {
        tool == "blast"
            && start == root.join("nested")
            && folder == Some("other")
            && projects.open_in(root, folder).is_ok()
    }
}

#[test]
fn gate() {
    let gate: &dyn CliIndexGate = &Gate;
    let root = Path::new("/repo");
    let nested = root.join("nested");
    contracts::cli_index_gate(gate, &Table::at(root, Some("other")), root, &[
        ("blast", &nested, Some("other"), true),
        ("blast", root, Some("other"), false),
        ("blast", &nested, None, false),
        ("node", &nested, Some("other"), false),
    ]);
    contracts::cli_index_gate(gate, &Table::at(root, Some("other")), Path::new("/"), &[("blast", &nested, Some("other"), false)]);
}
