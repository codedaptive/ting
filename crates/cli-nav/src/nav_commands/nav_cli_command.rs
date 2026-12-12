use super::cycles::answer_cycles;
use super::listing::files_command;
use super::nav_command_form;
use super::signed_answer;
use super::support::{nav_error, parse_nav_args, warn_rebuild_in_progress};
use ::server_core::savings::SavingsSession;
use ::cli_support::{GlyphChoice, Glyphs};
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use ::tool_support::project::with_indexed_project;
use std::io::Write;
use std::path::Path;

pub struct NavCliCommand;

impl CliCommand for NavCliCommand {
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let request = call.request;
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
            Ok(choice) => answer_command(
                &request.command,
                &request.args,
                &call.index_root,
                request.folder.as_deref(),
                &call.projects,
                &choice.glyphs(),
                call.savings.as_ref().map(|s| s as &dyn SavingsSession),
                &mut out,
                &mut err,
            ),
            Err(error) => {
                let _ = writeln!(err, "{} failed: the request's glyphs are not a glyph choice: {error}", request.command);
                1
            }
        };
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

fn answer_command(
    command: &str,
    args: &[String],
    root: &Path,
    folder: Option<&str>,
    projects: &OpenProjects,
    glyphs: &Glyphs,
    savings: Option<&dyn SavingsSession>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let Some((declarations, positional_limit, failure)) = nav_command_form(command) else {
        let _ = writeln!(err, "{command} is not a navigation command");
        return 1;
    };
    let options = match parse_nav_args(command, args, declarations, positional_limit) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    let answered = projects.open_in(root, folder).and_then(|handle| {
        with_indexed_project(handle.as_ref(), |project| {
            warn_rebuild_in_progress(root, folder, glyphs, err)?;
            match command {
                "files" => files_command(project, &options, glyphs, out, err),
                "cycles" => answer_cycles(project, &options, glyphs, out),
                _ => signed_answer(command, project, root, &options, glyphs, savings, out, err),
            }
        })
        .unwrap_or_else(|| Err(format!("the project at {} is not an indexed project", root.display())))
    });
    match answered {
        Ok(status) => status,
        Err(error) => nav_error(glyphs, err, &format!("{failure}: {error}")),
    }
}
