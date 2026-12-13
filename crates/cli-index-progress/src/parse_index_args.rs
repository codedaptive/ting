//! The fork's optional path and boolean command switches.

use super::index_options::IndexOptions;

/// Parses one maintenance command, including grouped short flags and the end-of-options marker.
pub fn parse_index_args(command: &str, args: &[String]) -> Result<IndexOptions, String> {
    let mut options = IndexOptions::default();
    let mut positional = Vec::new();
    let mut ended = false;
    for arg in args {
        if !ended && arg == "--" {
            ended = true;
            continue;
        }
        if ended || !arg.starts_with('-') || arg == "-" {
            positional.push(arg.clone());
            continue;
        }
        parse_flags(command, arg, &mut options)?;
    }
    if positional.len() > 1 {
        return Err(format!("error: too many arguments for '{command}'. Expected 1 argument but got {}.", positional.len()));
    }
    options.path = positional.pop();
    Ok(options)
}

fn parse_flags(command: &str, arg: &str, options: &mut IndexOptions) -> Result<(), String> {
    let flags: Vec<String> = if arg.starts_with("--") {
        vec![arg.to_owned()]
    } else {
        arg[1..].chars().map(|c| format!("-{c}")).collect()
    };
    for flag in flags {
        if !flag_is_supported(command, &flag) {
            return Err(format!("error: unknown option '{flag}'"));
        }
        match flag.as_str() {
            "--force" | "-f" => options.force = true,
            "--quiet" | "-q" => options.quiet = true,
            "--verbose" | "-v" => options.verbose = true,
            "--yes" | "-y" => options.yes = true,
            _ => {},
        }
    }
    Ok(())
}

fn flag_is_supported(command: &str, flag: &str) -> bool {
    match flag {
        "--force" | "-f" => command != "sync",
        "--quiet" | "-q" => ["index", "sync"].contains(&command),
        "--verbose" | "-v" => ["init", "index"].contains(&command),
        "--yes" | "-y" | "--index" | "-i" => command == "init",
        _ => false,
    }
}
