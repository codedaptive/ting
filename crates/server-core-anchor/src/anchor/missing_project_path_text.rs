//! The exact answer to a tool call without a `projectPath` (spec item 6).

/// The required-projectPath answer. Agents and gates compare it byte for byte: do not reword. The server
/// instructions text (`server::instructions`) spells it out too; change both together.
pub const MISSING_PROJECT_PATH_TEXT: &str =
    "missing argument: root path to the code you wish to query";
