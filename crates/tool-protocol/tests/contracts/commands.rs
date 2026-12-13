use super::{cli::minimal, projects::Table};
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
            projects: Arc::new(Table),
            fresh_sync: None,
        };
        let answer = command.answer(&call);
        assert_eq!((answer.stdout.as_str(), answer.exit_code), ("/repo", 0));
        call.index_root = "/closed".into();
        let answer = command.answer(&call);
        assert_eq!((answer.stderr.as_str(), answer.exit_code), ("closed", 1));
    }
}

#[test]
fn selection() {
    let mut request: CliCommandRequest = serde_json::from_value(minimal()).unwrap();
    assert!(!Command.picks_its_own_index());
    assert_eq!(Command.own_index_root(&request), None);
    assert!(Picker.picks_its_own_index());
    assert_eq!(Picker.own_index_root(&request), None);
    request.start_is_root = true;
    assert_eq!(Picker.own_index_root(&request), Some(request.start));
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
    assert!(gate.uncovered("blast", &nested, root, Some("other"), &Table));
    assert!(!gate.uncovered("blast", root, root, Some("other"), &Table));
    assert!(!gate.uncovered("blast", &nested, root, None, &Table));
    assert!(!gate.uncovered("node", &nested, root, Some("other"), &Table));
    assert!(!gate.uncovered("blast", &nested, Path::new("/"), Some("other"), &Table));
}
