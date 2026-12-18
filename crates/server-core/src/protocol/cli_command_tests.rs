// codechi:test zut
use super::{CliCommand, CliCommandAnswer, CliCommandCall};

struct Command;

impl CliCommand for Command {
    fn answer(&self, _: &CliCommandCall<'_>) -> CliCommandAnswer {
        unreachable!()
    }
}

#[test]
fn commands_use_the_builder_by_default() {
    assert!(!Command.answers_without_builder());
}
