// codechi:test zut
use super::{CliCommand, CliCommandAnswer, CliCommandCall};

struct Command;

impl CliCommand for Command {
    fn answer(&self, _: &CliCommandCall<'_>) -> CliCommandAnswer {
        unreachable!()
    }
}

#[test]
fn commands_omit_completeness_by_default() {
    let request = serde_json::from_value(serde_json::json!({
        "command": "status", "args": [], "launchDir": "/repo", "start": "/repo"
    })).unwrap();
    assert!(!Command.gives_completeness(&request));
}

#[test]
fn commands_use_the_builder_by_default() {
    assert!(!Command.answers_without_builder());
}
