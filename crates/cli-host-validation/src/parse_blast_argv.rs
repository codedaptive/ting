//! `parse_blast_argv`: the `<program> blast` argument parser (fork blast/index.ts `parseBlastArgv`, plus `-p|--path`).

use super::blast_cli_args::BlastCliArgs;

/// The flags that take a value, long and short.
const VALUE_FLAGS: [&str; 8] = ["--base", "-b", "--depth", "-d", "--format", "-f", "--path", "-p"];

/// The one switch.
const STRICT: &str = "--strict";

/// Reads `--base|-b`, `--depth|-d`, `--format|-f` and `--path|-p`, each also as `flag=value` (split at the first
/// `=`), and the switch `--strict`. A repeated flag keeps its last value; unknown tokens are ignored. A flag with no
/// value (the last token, an empty `flag=`, or followed by a known flag or switch, which is not taken) sets `error`
/// and stops; so does `--strict=<x>`. Any other non-empty next token is the value, so `--depth -1` gives depth `-1`.
pub fn parse_blast_argv(args: &[String]) -> BlastCliArgs {
    let mut parsed = BlastCliArgs::default();
    let mut index = 0;
    while let Some(token) = args.get(index) {
        index += 1;
        let flag = flag_part(token);
        if flag == STRICT {
            if flag != token {
                parsed.error = Some(format!("✗ {flag} takes no value"));
                return parsed;
            }
            parsed.strict = true;
            continue;
        }
        if !VALUE_FLAGS.contains(&flag) {
            continue;
        }
        let value = if flag != token {
            Some(&token[flag.len() + 1..])
        } else {
            let next = args.get(index).filter(|next| !is_known_flag(next));
            index += usize::from(next.is_some());
            next.map(String::as_str)
        };
        match value {
            Some(value) if !value.is_empty() => *slot(&mut parsed, flag) = Some(value.to_string()),
            _ => {
                parsed.error = Some(format!("✗ {flag} needs a value"));
                return parsed;
            }
        }
    }
    parsed
}

/// `token` up to its first `=`, or all of it when it has none.
fn flag_part(token: &str) -> &str {
    token.split_once('=').map_or(token, |(flag, _)| flag)
}

/// Whether `token` is a flag or the switch this parser reads, so it cannot be another flag's value.
fn is_known_flag(token: &str) -> bool {
    let flag = flag_part(token);
    flag == STRICT || VALUE_FLAGS.contains(&flag)
}

/// The field a value flag sets.
fn slot<'a>(parsed: &'a mut BlastCliArgs, flag: &str) -> &'a mut Option<String> {
    match flag {
        "--base" | "-b" => &mut parsed.base,
        "--depth" | "-d" => &mut parsed.depth,
        "--format" | "-f" => &mut parsed.format,
        _ => &mut parsed.path,
    }
}
