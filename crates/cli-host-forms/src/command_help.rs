use ::cli_support_help::{command_help_row, commander_help_item, wrap_words, HELP_WIDTH};
use ::shared::PROGRAM_NAME;
use std::io::Write;

pub fn command_help(
    command: &str,
    options: &[(&str, &str)],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let term_width = options.iter().map(|(term, _)| term.chars().count()).max().unwrap_or(0);
    let options: String = options
        .iter()
        .map(|(term, description)| commander_help_item(term, term_width, description))
        .collect();
    let help = match command_help_row(command) {
        Some((term, description)) => format!(
            "Usage: {PROGRAM_NAME} {term}\n\n{}\n\nOptions:\n{options}",
            wrap_words(&description, HELP_WIDTH).join("\n")
        ),
        None => format!("Usage: {PROGRAM_NAME} {command} [options]\n\nOptions:\n{options}"),
    };
    match write!(out, "{help}") {
        Ok(()) => 0,
        Err(error) => {
            let _ = writeln!(err, "✗ {command} failed: {error}");
            1
        }
    }
}
