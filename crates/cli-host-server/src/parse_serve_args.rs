//! The option syntax of `serve`.

use super::serve_options::ServeOptions;

/// `args` (after `serve`) read into `ServeOptions`: `-p <path>`, `--path <path>` / `--path=<path>` (the last
/// one wins), `--mcp`, `--focus <dir>` / `--focus=<dir>` (repeatable, in order) and `--no-watch`. The value of
/// an option is the next argument whatever it looks like. Refused with the fork's (commander's) error text: an
/// unknown option, a positional argument (`serve` takes none), and an option missing its value.
pub fn parse_serve_args(args: &[String]) -> Result<ServeOptions, String> {
    let mut options = ServeOptions::default();
    let mut rest = args.iter();
    // Counted, not refused at once: an unknown option anywhere is reported first, as commander does.
    let mut positionals = 0;
    while let Some(arg) = rest.next() {
        if let Some(value) = arg.strip_prefix("--path=") {
            options.path = Some(value.to_string());
        } else if let Some(value) = arg.strip_prefix("--focus=") {
            options.focus.push(value.to_string());
        } else {
            match arg.as_str() {
                "--mcp" => options.mcp = true,
                "--no-watch" => options.no_watch = true,
                "-p" | "--path" => options.path = Some(value_of(rest.next(), PATH_OPTION)?),
                "--focus" => options.focus.push(value_of(rest.next(), FOCUS_OPTION)?),
                other if other.starts_with('-') => {
                    return Err(format!("error: unknown option '{other}'"))
                }
                _ => positionals += 1,
            }
        }
    }
    if positionals > 0 {
        return Err(format!(
            "error: too many arguments for 'serve'. Expected 0 arguments but got {positionals}."
        ));
    }
    Ok(options)
}

/// The flag spellings commander names in its missing-value error.
const PATH_OPTION: &str = "-p, --path <path>";
const FOCUS_OPTION: &str = "--focus <dir>";

fn value_of(next: Option<&String>, option: &str) -> Result<String, String> {
    next.cloned()
        .ok_or_else(|| format!("error: option '{option}' argument missing"))
}
