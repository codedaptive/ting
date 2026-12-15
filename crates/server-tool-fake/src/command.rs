use std::path::{Path, PathBuf};
use tool_protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliIndexGate};

/// Identify a registration by its label, or report the request and the server-selected root.
pub struct RequestProbe(pub Option<&'static str>);

impl CliCommand for RequestProbe {
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let request = call.request;
        let stdout = match self.0 {
            Some(label) => label.to_owned(),
            None => format!("{} {:?} {}\n", request.command, request.args, call.index_root.display()),
        };
        CliCommandAnswer {
            stdout,
            stderr: format!("fresh sync: {}\n", call.fresh_sync.is_some()),
            exit_code: 3,
        }
    }
}

/// Finds one start uncovered, for the one data folder the call names.
pub struct UncoveredAt(pub PathBuf, pub Option<&'static str>);

impl CliIndexGate for UncoveredAt {
    fn uncovered(&self, tool: &str, start: &Path, _: &Path, folder: Option<&str>, _: &dyn tool_protocol::Projects) -> bool {
        tool == "explore" && start == self.0 && folder == self.1
    }
}
