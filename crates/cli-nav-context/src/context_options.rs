//! `context_options`: the context command's `--format` and `--max-nodes`, validated before the project is
//! opened (`codegraph.ts:1640-1652` at `4fdda779`).

use cli_nav_support::{js_parse_int, NavArgs};

/// Whether `--format` asks for JSON (`markdown` when absent), and the `--max-nodes` limit as `parseInt` reads it.
/// Errs with the diagnostic for a format other than `markdown` or `json`, checked first, then for a max-nodes
/// value that does not read as at least 1.
pub(super) fn context_options(options: &NavArgs) -> Result<(bool, Option<usize>), String> {
    let format = options.options.get("--format").map_or("markdown", String::as_str);
    if format != "markdown" && format != "json" {
        return Err(format!("Unknown format \"{format}\" — use \"markdown\" or \"json\"."));
    }
    let max_nodes = match options.options.get("--max-nodes") {
        None => None,
        Some(text) => match js_parse_int(text) {
            // NaN fails `>= 1.0` too. The cast saturates, as a huge JavaScript limit never binds.
            parsed if parsed >= 1.0 => Some(parsed as usize),
            _ => return Err(format!("--max-nodes expects a positive integer, got \"{text}\".")),
        },
    };
    Ok((format == "json", max_nodes))
}
