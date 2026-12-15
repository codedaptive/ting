use cli_host_forms::ask_tool_form;
use serde_json::json;
use std::{io::Write, path::Path};
use tool_refactor::render::render;

const HELP: &str = "ccting refactor-candidates [--unit <unit>...] [--all] [--json]";

/// Send the selected units to the open project and print the ranked changes.
pub fn command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    _: &cli_support_terminal::Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let mut run = || -> Result<(), String> {
        let mut words = args.iter().peekable();
        let (mut all, mut json, mut units) = (false, false, vec![]);
        while let Some(word) = words.next() {
            match word.as_str() {
                "--unit" => {
                    let n = units.len();
                    while words
                        .peek()
                        .is_some_and(|s| !s.starts_with('-') && !s.trim().is_empty())
                    {
                        units.push(words.next().unwrap());
                    }
                    if units.len() == n {
                        return Err("--unit needs a unit name".into());
                    }
                }
                "--all" => all = true,
                "--json" => json = true,
                "-h" | "--help" => return writeln!(out, "{HELP}").map_err(|e| e.to_string()),
                _ => return Err(format!("unknown argument {word}")),
            }
        }
        let args = json!({"units":units,"all":all});
        let response = ask_tool_form(server, "refactor_candidates", args.as_object().unwrap().clone(), cwd, err)?;
        let text = &response.content.first().ok_or("empty response")?.text;
        if response.is_error {
            return Err(text.clone());
        }
        let display = if json {
            text.clone()
        } else {
            serde_json::from_str(text).map(render).unwrap_or_else(|_| text.clone())
        };
        writeln!(out, "{display}").map_err(|e| e.to_string())
    };
    if let Err(message) = run() {
        let _ = writeln!(err, "{message}");
        1
    } else {
        0
    }
}
