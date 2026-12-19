use super::super::support::NavArgs;
use super::{callees_answer, callers_answer, impact_answer};
use ::cli_support::{Answered, Glyphs};
use ::tool_support::project::IndexedProject;
use std::{io::Write, path::Path};

pub(crate) fn graph_command(
    command: &str,
    project: &IndexedProject,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    files: &mut Vec<String>,
    out: &mut dyn Write,
) -> Result<Answered, String> {
    match command {
        "impact" => impact_answer(project, options, glyphs, out).map(Answered::from),
        "callers" => callers_answer(project, root, options, glyphs, files, out),
        _ => callees_answer(project, root, options, glyphs, out),
    }
}
