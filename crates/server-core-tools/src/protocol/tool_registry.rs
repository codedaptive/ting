//! The tools and CLI commands a server answers.

use tool_protocol::{CliCommand, CliIndexGate, Tool};

/// The tools a session lists and calls, in registration order, one per name; the CLI-only commands the CLI's
/// control connection asks for (`ccting/cliCommand`), in registration order, one per name, never listed; and
/// the CLI index gate for `ccting/cliToolCall`, when one is set. The composition root fills it; the server only
/// reads it (`get`, `definitions`, `listed_definitions`, `cli_command`, `cli_index_gate`).
pub struct ToolRegistry {
    pub(super) tools: Vec<Box<dyn Tool>>,
    pub(super) cli_commands: Vec<(&'static str, Box<dyn CliCommand>)>,
    pub(super) cli_index_gate: Option<Box<dyn CliIndexGate>>,
}

impl Default for ToolRegistry {
    fn default() -> ToolRegistry {
        ToolRegistry::new()
    }
}

impl ToolRegistry {
    /// A registry with no tools, no CLI commands and no CLI index gate.
    pub fn new() -> ToolRegistry {
        ToolRegistry { tools: Vec::new(), cli_commands: Vec::new(), cli_index_gate: None }
    }

    /// Adds `tool` at the end; a tool whose name is already registered replaces that one in its place, so a
    /// name always means one tool and the listing order stays stable.
    pub fn register(&mut self, tool: Box<dyn Tool>) {
        match self.tools.iter().position(|t| t.name() == tool.name()) {
            Some(i) => self.tools[i] = tool,
            None => self.tools.push(tool),
        }
    }

    /// The tool registered under exactly `name`, if any.
    pub fn get(&self, name: &str) -> Option<&dyn Tool> {
        self.tools.iter().find(|t| t.name() == name).map(|t| t.as_ref())
    }

    /// The CLI command registered under exactly `name`, if any.
    pub fn cli_command(&self, name: &str) -> Option<&dyn CliCommand> {
        self.cli_commands.iter().find(|(n, _)| *n == name).map(|(_, c)| c.as_ref())
    }

    /// The names registered with `register_cli_command`, in registration order; a replaced name keeps its first
    /// place and is listed once.
    pub fn cli_command_names(&self) -> Vec<&'static str> {
        self.cli_commands.iter().map(|(name, _)| *name).collect()
    }

    /// Adds `command` under `name` at the end; a name already registered has its command replaced in place, so a
    /// name always means one command.
    pub fn register_cli_command(&mut self, name: &'static str, command: Box<dyn CliCommand>) {
        match self.cli_commands.iter().position(|(n, _)| *n == name) {
            Some(i) => self.cli_commands[i].1 = command,
            None => self.cli_commands.push((name, command)),
        }
    }

    /// The CLI index gate, when one is set.
    pub fn cli_index_gate(&self) -> Option<&dyn CliIndexGate> {
        self.cli_index_gate.as_deref()
    }

    /// Sets the gate every `ccting/cliToolCall` passes, replacing any gate set before.
    pub fn set_cli_index_gate(&mut self, gate: Box<dyn CliIndexGate>) {
        self.cli_index_gate = Some(gate);
    }
}
