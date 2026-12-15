//! The graph commands, each answered through the public tools APIs.

use tool_protocol::ProjectHandle;
use cli_nav_support::NavArgs;
use super::callees_answer::callees_answer;
use super::callers_answer::callers_answer;
use super::impact_answer::impact_answer;
use ::cli_support_terminal::Glyphs;
use std::{io::Write, path::Path};

/// `impact` is `impact_answer` (the MCP tool's handler), `callers` is `callers_answer` and
/// `callees` is `callees_answer` (each read in one state of the index, ending with its state
/// lines); `answer_command` and `signed_answer` route every other command elsewhere, so any word
/// but `impact` and `callers` is answered as `callees`. Store errors are fatal.
pub fn graph_command(
    command: &str,
    project: &dyn ProjectHandle,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<i32, String> {
    match command {
        "impact" => impact_answer(project, options, glyphs, out),
        "callers" => callers_answer(project, root, options, glyphs, out),
        _ => callees_answer(project, root, options, glyphs, out),
    }
}
