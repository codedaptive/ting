use super::nav_asks_for_json::nav_asks_for_json;
use super::cycles::answer_cycles;
use super::listing::files_command;
use super::nav_command_form;
use super::signed_answer;
use super::support::{nav_error, parse_nav_args, warn_rebuild_in_progress};
use ::server_core::savings::SavingsSession;
use ::cli_support::{Answered, GlyphChoice, Glyphs};
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
use ::tool_support::project::with_indexed_project;
use std::io::Write;

pub struct NavCliCommand;

impl CliCommand for NavCliCommand {
    fn asks_for_json(&self, request: &CliCommandRequest) -> bool {
        nav_asks_for_json(&request.command, &request.args)
    }

    fn gives_completeness(&self, request: &CliCommandRequest) -> bool {
        matches!(request.command.as_str(), "callers" | "impact")
    }

    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let request = call.request;
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let answered = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
            Ok(choice) => answer_command(
                call,
                &choice.glyphs(),
                call.savings.as_ref().map(|s| s as &dyn SavingsSession),
                &mut out,
                &mut err,
            ),
            Err(error) => {
                let _ = writeln!(err, "{} failed: the request's glyphs are not a glyph choice: {error}", request.command);
                Answered::from(1)
            }
        };
        answered.into_cli_answer(&out, &err)
    }
}

fn answer_command(
    call: &CliCommandCall<'_>,
    glyphs: &Glyphs,
    savings: Option<&dyn SavingsSession>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Answered {
    let command = call.request.command.as_str();
    let root = &call.index_root;
    let Some((declarations, positional_limit, failure)) = nav_command_form(command) else {
        let _ = writeln!(err, "{command} is not a navigation command");
        return Answered::from(1);
    };
    let options = match parse_nav_args(command, &call.request.args, declarations, positional_limit) {
        Ok(options) => options,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return Answered::from(1);
        }
    };
    let answered = call.projects.open_in(root, call.request.folder.as_deref()).and_then(|handle| {
        with_indexed_project(handle.as_ref(), |project| {
            warn_rebuild_in_progress(call.rebuild_in_progress, glyphs, err)?;
            match command {
                "files" => files_command(project, &options, glyphs, out, err).map(Answered::from),
                "cycles" => answer_cycles(project, &options, glyphs, out).map(Answered::from),
                _ => signed_answer(command, project, root, &options, glyphs, savings, out, err),
            }
        })
        .unwrap_or_else(|| Err(format!("the project at {} is not an indexed project", root.display())))
    });
    match answered {
        Ok(status) => status,
        Err(error) => nav_error(glyphs, err, &format!("{failure}: {error}")).into(),
    }
}
